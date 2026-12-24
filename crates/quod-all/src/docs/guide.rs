//! Guides are texts in docs/guides, written in a small part of Markdown (docs/AREAS.md says which). A name that has a page
//! gets its link and its sentence from there, and the answers of examples are worked out, so that a guide cannot be wrong
//! about them.
use super::html::Html;

#[derive(Clone, PartialEq, Debug)]
pub enum Block {
    Heading(String),
    Text(String),
    /// Names with their sentences.
    Names(Vec<String>),
    Items(Vec<String>),
    Example { text: String, refused: bool },
}
pub struct Guide {
    pub name: String,
    pub group: String,
    pub title: String,
    pub summary: String,
    pub blocks: Vec<Block>,
}
/// Files that belong together by the lines of `order.txt`: group, name.
pub fn order(text: &str) -> Vec<(String, String)> {
    let mut group = String::new();
    let mut v = vec![];
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match l.strip_prefix("# ") { Some(g) => group = g.into(), None => v.push((group.clone(), l.to_string())) }
    }
    v
}
pub fn read(name: &str, group: &str, text: &str, is_name: &dyn Fn(&str) -> bool) -> Result<Guide, String> {
    let mut lines = text.lines().peekable();
    let title = lines.next().and_then(|l| l.strip_prefix("# ")).ok_or("the first line is not \"# Title\"")?.trim().to_string();
    let mut blocks = vec![];
    while let Some(l) = lines.next() {
        if l.trim().is_empty() {
            continue;
        }
        if let Some(h) = l.strip_prefix("## ") {
            blocks.push(Block::Heading(h.trim().into()));
        } else if let Some(kind) = l.strip_prefix("```") {
            let (kind, refused) = kind.split_once(' ').map_or((kind, false), |(k, r)| (k, r.trim() == "refused"));
            if !matches!(kind.trim(), "quod" | "ask") {
                return Err(format!("an example begins with ```quod or ```ask, not {l}"));
            }
            let v: Vec<&str> = lines.by_ref().take_while(|l| !l.starts_with("```")).collect();
            blocks.push(Block::Example { text: v.join("\n").trim().into(), refused });
        } else if l.starts_with("- ") {
            let mut v = vec![l[2..].trim().to_string()];
            while let Some(l) = lines.next_if(|l| l.starts_with("- ") || l.starts_with("  ") && !l.trim().is_empty()) {
                match l.strip_prefix("- ") { Some(i) => v.push(i.trim().into()), None => _ = v.last_mut().map(|x| *x += &format!(" {}", l.trim())) }
            }
            // A list may mix both; each stretch of names becomes a table of its own
            for i in v {
                match (blocks.last_mut(), is_name(&i)) {
                    (Some(Block::Names(n)), true) => n.push(i),
                    (Some(Block::Items(n)), false) => n.push(i),
                    (_, true) => blocks.push(Block::Names(vec![i])),
                    (_, false) => blocks.push(Block::Items(vec![i])),
                }
            }
        } else {
            let mut t = l.trim().to_string();
            while let Some(l) = lines.next_if(|l| !l.trim().is_empty() && !l.starts_with("```") && !l.starts_with("## ") && !l.starts_with("- ")) {
                t += &format!(" {}", l.trim());
            }
            blocks.push(Block::Text(t));
        }
    }
    let summary = match blocks.first() { Some(Block::Text(t)) => t.clone(), _ => return Err("behind the title comes a paragraph that says what the guide is about".into()) };
    blocks.remove(0);
    Ok(Guide { name: name.into(), group: group.into(), title, summary, blocks })
}
/// A paragraph: `code`, **bold**, *slanted*, [words](Name), [words](guide:x), [words](tutorial:x), [words](https://...). `to` finds the
/// address of a target, and what it does not know is told to `bad`.
pub fn inline(h: &mut Html, t: &str, to: &dyn Fn(&str) -> Option<String>, bad: &mut dyn FnMut(String)) {
    let mut rest = t;
    while !rest.is_empty() {
        let Some(k) = rest.find(['`', '*', '[']) else { break };
        h.text(&rest[..k]);
        rest = &rest[k..];
        if let Some((c, r)) = rest.strip_prefix('`').and_then(|r| r.split_once('`')) {
            match to(c) { Some(a) => _ = h.put("<a class=\"name\"").attr("href", &a).put(">").code(c).put("</a>"), None => _ = h.code(c) }
            rest = r;
        } else if let Some((b, r)) = rest.strip_prefix("**").and_then(|r| r.split_once("**")) {
            h.put("<strong>").text(b).put("</strong>");
            rest = r;
        } else if let Some((b, r)) = rest.strip_prefix('*').and_then(|r| r.split_once('*')).filter(|p| !p.0.is_empty() && !p.0.starts_with(' ') && !p.0.ends_with(' ')) {
            h.put("<em>").text(b).put("</em>");
            rest = r;
        } else if let Some((w, (a, r))) = rest.strip_prefix('[').and_then(|r| r.split_once("](")).filter(|p| !p.0.contains(['[', ']'])).and_then(|(w, r)| Some((w, r.split_once(')')?))) {
            match to(a).or(a.starts_with("https://").then(|| a.to_string())) {
                Some(a) => _ = h.link(&a, &w.replace('`', "")),
                None => { bad(format!("a link leads to {a}, which is not there")); h.text(w); }
            }
            rest = r;
        } else {
            h.text(&rest[..1]);
            rest = &rest[1..];
        }
    }
    h.text(rest);
}
/// The same for a text of a notebook, which has formulas between dollar signs and *slanted* words as well.
pub fn formulas(h: &mut Html, t: &str, to: &dyn Fn(&str) -> Option<String>, bad: &mut dyn FnMut(String)) {
    for (k, part) in t.split('$').enumerate() {
        if k % 2 == 1 {
            let plain = [("\\cdots", "⋯"), ("\\cdot", "·"), ("\\pi", "π"), ("\\", "")].iter().fold(part.to_string(), |t, (a, b)| t.replace(a, b));
            h.put("<span class=\"math\">").prose(&plain).put("</span>");
        } else {
            inline(h, part, to, bad);
        }
    }
}
/// The same without its signs, for the search.
pub fn plain(t: &str) -> String {
    let mut h = Html::new();
    inline(&mut h, t, &|_| None, &mut |_| ());
    let mut inside = false;
    let t: String = h.as_str().chars().filter(|c| { let was = inside; inside = (inside || *c == '<') && *c != '>'; !(was || *c == '<') }).collect();
    t.replace("&quot;", "\"").replace("&#39;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_guide_is_read() {
        let g = read("x", "g", "# Title\n\nWhat it is\nabout.\n\n## Part\nUse `Sort` or **this**.\n\n- Sort\n- Reverse\n- something else\n  that goes on\n\n```quod\na = 1\na + 1\n```\n```ask refused\nweather\n```\n", &|n| ["Sort", "Reverse"].contains(&n)).unwrap();
        assert_eq!((g.title.as_str(), g.summary.as_str()), ("Title", "What it is about."));
        let e = |t: &str, refused| Block::Example { text: t.into(), refused };
        assert_eq!(g.blocks, [Block::Heading("Part".into()), Block::Text("Use `Sort` or **this**.".into()), Block::Names(vec!["Sort".into(), "Reverse".into()]), Block::Items(vec!["something else that goes on".into()]), e("a = 1\na + 1", false), e("weather", true)]);
        assert!(read("x", "g", "Title", &|_| false).is_err());
    }
    #[test]
    fn links_and_faults() {
        let (mut h, mut bad) = (Html::new(), vec![]);
        inline(&mut h, "a `Sort` [b](guide:x) [c](nowhere) [d](https://e.org) 2 * 3 <i>", &|t| (t == "Sort" || t == "guide:x").then(|| format!("{}.html", t.replace(':', "/"))), &mut |b| bad.push(b));
        assert_eq!(h.as_str(), "a <a class=\"name\" href=\"Sort.html\"><code>Sort</code></a> <a href=\"guide/x.html\">b</a> c <a href=\"https://e.org\">d</a> 2 * 3 &lt;i&gt;");
        assert_eq!(bad.len(), 1);
        assert_eq!(plain("a `Sort` & [b](x)"), "a Sort & b");
    }
}
