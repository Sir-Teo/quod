//! Markdown from HTML: headings, paragraphs, bold and italics, links, pictures, code, quotes and lists. Everything else in
//! angle brackets has no counterpart and is taken away, and the page says so.

/// `(Markdown, the tags without a counterpart)`.
pub fn markdown(html: &str) -> (String, Vec<String>) {
    let (mut out, mut lost, mut lists, mut links) = (String::new(), vec![], Vec::<Option<u32>>::new(), vec![]);
    let (mut rest, mut code, mut quote) = (html, false, 0usize);
    // A new block: an empty line before it, with the marks of the quotes around it
    let block = |out: &mut String, lines: usize, quote: usize| {
        let t = out.trim_end_matches([' ', '\n', '>']).len();
        out.truncate(t);
        if t > 0 {
            (0..lines).for_each(|k| { out.push('\n'); if quote > 0 && k + 1 < lines { out.push('>') } });
        }
        out.push_str(&"> ".repeat(quote));
    };
    while !rest.is_empty() {
        let end = rest.find('<').unwrap_or(rest.len());
        let text = plain(&rest[..end]);
        if code {
            out.push_str(&text);
        } else {
            // Spaces and line breaks in the source are one space, and none at the beginning of a line
            for c in text.chars() {
                let space = c.is_whitespace() && c != '\u{a0}';
                if !space { out.push(c) } else if !out.is_empty() && !out.ends_with([' ', '\n']) { out.push(' ') }
            }
        }
        rest = &rest[end..];
        let Some(close) = rest.find('>') else {
            out.push_str(rest);
            break;
        };
        let (tag, after) = (&rest[1..close], &rest[close + 1..]);
        if let Some(r) = rest.strip_prefix("<!--") {
            rest = r.split_once("-->").map_or("", |x| x.1);
            continue;
        }
        rest = after;
        let (shut, tag) = tag.strip_prefix('/').map_or((false, tag), |t| (true, t));
        let name = tag.split([' ', '\n', '\t', '/']).next().unwrap_or("").to_lowercase();
        match &name[..] {
            "b" | "strong" => out.push_str("**"),
            "i" | "em" => out.push('*'),
            "s" | "del" => out.push_str("~~"),
            "code" if !code => out.push('`'),
            "code" => {}
            "pre" => {
                if shut { let t = out.trim_end().len(); out.truncate(t); out.push('\n') } else { block(&mut out, 2, quote) }
                out.push_str("```\n");
                code = !shut;
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                block(&mut out, 2, quote);
                if !shut { out.push_str(&"#".repeat(name[1..].parse().unwrap_or(1))); out.push(' ') }
            }
            "p" | "div" | "section" | "article" | "body" | "html" | "main" => block(&mut out, 2, quote),
            "br" => { out.push_str("  \n"); out.push_str(&"> ".repeat(quote)) }
            "hr" => { block(&mut out, 2, quote); out.push_str("---"); block(&mut out, 2, quote) }
            "blockquote" => {
                if shut { quote = quote.saturating_sub(1) } else { quote += 1 }
                block(&mut out, 2, if shut { quote } else { quote - 1 });
                if !shut { out.push_str("> ") }
            }
            "ul" | "ol" => {
                if shut { lists.pop(); } else { lists.push((name == "ol").then_some(0)) }
                block(&mut out, if lists.len() > usize::from(!shut) { 1 } else { 2 }, quote);
            }
            "li" if !shut => {
                block(&mut out, if lists.is_empty() { 2 } else { 1 }, quote);
                out.push_str(&"  ".repeat(lists.len().saturating_sub(1)));
                match lists.last_mut() { Some(Some(n)) => { *n += 1; out.push_str(&format!("{n}. ")) } _ => out.push_str("- ") }
            }
            "li" => {}
            "a" if shut => if let Some(Some(to)) = links.pop() { out.push_str(&format!("]({to})")) },
            "a" => { let to = value(tag, "href"); if to.is_some() { out.push('[') } links.push(to) }
            "img" => out.push_str(&format!("![{}]({})", value(tag, "alt").unwrap_or_default(), value(tag, "src").unwrap_or_default())),
            // What stands in these is no text of the page
            "script" | "style" | "head" if !shut => { let end = format!("</{name}"); rest = rest.to_ascii_lowercase().find(&end).map_or("", |k| &rest[k..]); }
            "script" | "style" | "head" | "!doctype" => {}
            _ => if !shut && !lost.contains(&name) { lost.push(name) },
        }
    }
    (out.trim().to_string(), lost)
}
/// `href="..."` in a tag.
fn value(tag: &str, key: &str) -> Option<String> {
    let at = tag.to_ascii_lowercase().find(&format!(" {key}="))? + key.len() + 2;
    let t = &tag[at..];
    let v = match t.chars().next()? { q @ ('"' | '\'') => t[1..].split(q).next()?, _ => t.split([' ', '\n']).next()? };
    Some(plain(v))
}
fn plain(t: &str) -> String {
    [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"), ("&nbsp;", "\u{a0}"), ("&amp;", "&")].iter().fold(t.to_string(), |t, (a, b)| t.replace(a, b))
}

#[cfg(test)]
mod tests {
    use super::markdown;
    #[test]
    fn pages_become_text() {
        for (a, b) in [
            ("<b>hello</b>", "**hello**"), ("<h1>Title</h1><p>Some <em>soft</em>\n   words &amp; more</p><p>Next</p>", "# Title\n\nSome *soft* words & more\n\nNext"),
            ("<ul><li>one</li><li>two <ol><li>a</li><li>b</li></ol></li></ul><p>end</p>", "- one\n- two\n  1. a\n  2. b\n\nend"), ("<a href=\"https://a.org/\">A</a> <img src=x.png alt='a dog'>", "[A](https://a.org/) ![a dog](x.png)"),
            ("<pre><code>let a = 1;\n  b</code></pre>", "```\nlet a = 1;\n  b\n```"), ("<blockquote><p>said</p></blockquote>x", "> said\n\nx"), ("<script>if (a<b) {}</script>a<br>b <!-- <p> -->c", "a  \nb c"),
        ] {
            assert_eq!(markdown(a).0, b, "{a}");
        }
        assert_eq!(markdown("<table><tr><td>1</td></tr></table>").1, ["table", "tr", "td"]);
    }
}
