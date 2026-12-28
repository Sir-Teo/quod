//! Markup. Text from anywhere, also from our own entries, becomes markup in one place, here: `text`, `attr` and what is made
//! of them escape it. What a page is built of besides are pieces that are written in this program (`&'static str`) and what the
//! program's own writers of formulas and pictures give, which escape the same way.

#[derive(Default, Clone)]
pub struct Html(String);

fn escape(t: &str, out: &mut String) {
    for c in t.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            '\n' => out.push('\n'),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
}
impl Html {
    pub fn new() -> Html {
        Html::default()
    }
    pub fn put(&mut self, markup: &'static str) -> &mut Html {
        self.0.push_str(markup);
        self
    }
    pub fn text(&mut self, t: &str) -> &mut Html {
        escape(t, &mut self.0);
        self
    }
    /// ` name="value"`, inside a tag that `put` has opened.
    pub fn attr(&mut self, name: &'static str, value: &str) -> &mut Html {
        self.0.push(' ');
        self.put(name).put("=\"").text(value).put("\"")
    }
    pub fn add(&mut self, other: &Html) -> &mut Html {
        self.0.push_str(&other.0);
        self
    }
    /// A page stays light: pictures that alone are too much leave it, such as a map of the world, and then the later ones,
    /// from the last on, until it has at most so many bytes. The first of the others stays. If that is not enough, long workings
    /// leave it in the same way.
    pub fn light(&mut self, most: usize) {
        const RUN: &str = "<p class=\"dim\">Run it to see the picture.</p>";
        const PICTURES: [(&str, &str); 3] = [("<div class=\"drawing\"><svg", "</svg></div>"), ("<div><svg", "</svg></div>"), ("<img class=\"graph\"", ">")];
        for (start, end) in PICTURES {
            let mut at = 0;
            while let Some(from) = self.0[at..].find(start).map(|k| k + at) {
                let Some(to) = self.0[from..].find(end) else { return };
                if to > most * 3 / 4 {
                    self.0.replace_range(from..from + to + end.len(), RUN);
                }
                at = from + 1;
            }
        }
        while self.0.len() > most && PICTURES.iter().map(|p| self.0.matches(p.0).count()).sum::<usize>() > 1 {
            let Some((from, end)) = PICTURES.iter().filter_map(|p| Some((self.0.rfind(p.0)?, p.1))).max() else { return };
            let Some(to) = self.0[from..].find(end) else { return };
            self.0.replace_range(from..from + to + end.len(), RUN);
        }
        const WORKING: (&str, &str) = ("<details class=\"more\"><summary>", "</ol></details>");
        let mut end = self.0.len();
        while self.0.len() > most {
            let Some(from) = self.0[..end].rfind(WORKING.0) else { return };
            let to = self.0[from..].find(WORKING.1).map_or(0, |k| k + WORKING.1.len());
            if to > 8_000 { self.0.replace_range(from..from + to, "<p class=\"dim\">Run it to see the working.</p>") }
            end = from;
        }
    }
    /// A formula as MathML or a picture as SVG, made by this program.
    pub fn drawn(&mut self, markup: &str) -> &mut Html {
        self.0.push_str(markup);
        self
    }
    pub fn link(&mut self, to: &str, text: &str) -> &mut Html {
        self.put("<a").attr("href", to).put(">").text(text).put("</a>")
    }
    pub fn code(&mut self, t: &str) -> &mut Html {
        self.put("<code>").text(t).put("</code>")
    }
    /// A part of a page as the answers have them: what it is at the side, the part itself beside it.
    pub fn part(&mut self, id: &'static str, title: &str, body: &Html) -> &mut Html {
        if body.is_empty() {
            return self;
        }
        self.put("<section class=\"part\"").attr("id", id).put("><header><h2>").text(title).put("</h2></header><div class=\"body\">").add(body).put("</div></section>\n")
    }
    /// A long list behind one line: its name, and a few words about what is in it.
    pub fn fold(&mut self, id: Option<&str>, title: &str, line: &str, open: bool, body: &Html) -> &mut Html {
        self.put("<details class=\"fold\"");
        if let Some(id) = id {
            self.attr("id", id);
        }
        self.put(if open { " open><summary><h3>" } else { "><summary><h3>" }).text(title).put("</h3> <span>").text(line).put("</span></summary>").add(body).put("</details>\n")
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    /// A sentence of an answer: 2*Pi as 2π, x^2 with the 2 set higher. The same as `prose` in web/cards.js.
    pub fn prose(&mut self, t: &str) -> &mut Html {
        let c: Vec<char> = human(t).chars().collect();
        let mut k = 0;
        let mut plain = String::new();
        while k < c.len() {
            let before = k > 0 && !c[k - 1].is_whitespace();
            let end = match c[k] {
                '^' if before && c.get(k + 1) == Some(&'(') => close(&c, k + 1).map(|e| (k + 2, e, e + 1)),
                '^' if before => {
                    let from = k + 1 + (c.get(k + 1) == Some(&'−')) as usize;
                    let mut e = (from..c.len()).find(|j| !(c[*j].is_alphanumeric() || c[*j] == '.')).unwrap_or(c.len());
                    e -= (e > from && c[e - 1] == '.') as usize;
                    (e > from).then_some((k + 1, e, e))
                }
                '_' if before && c.get(k + 1).is_some_and(|x| x.is_alphanumeric()) && c.get(k + 2).is_none_or(|x| !x.is_alphanumeric()) => Some((k + 1, k + 2, k + 2)),
                _ => None,
            };
            match end {
                Some((a, b, next)) => {
                    let inner: String = c[a..b].iter().collect();
                    self.text(&plain);
                    plain.clear();
                    let up = c[k] == '^';
                    self.put(if up { "<sup>" } else { "<sub>" }).text(&inner).put(if up { "</sup>" } else { "</sub>" });
                    k = next;
                }
                None => {
                    plain.push(c[k]);
                    k += 1;
                }
            }
        }
        self.text(&plain)
    }
    /// Words with calls of the language in them, `Sort[l] puts the elements in order`: the calls are set as code. So is what
    /// stands between « and », where no brackets give it away.
    pub fn words(&mut self, t: &str) -> &mut Html {
        if let Some((a, (code, b))) = t.split_once('«').and_then(|(a, b)| Some((a, b.split_once('»')?))) {
            return self.words(a).code(code).words(b);
        }
        let mut rest = t;
        while let Some((a, b)) = call_in(rest) {
            self.text(&rest[..a]).code(&rest[a..b]);
            rest = &rest[b..];
        }
        self.text(rest)
    }
}
fn close(c: &[char], open: usize) -> Option<usize> {
    let mut depth = 0;
    (open..c.len()).find(|k| { depth += (c[*k] == '(') as i32 - (c[*k] == ')') as i32; depth == 0 })
}
/// Where the first call `Name[...]` of a text stands.
pub fn call_in(t: &str) -> Option<(usize, usize)> {
    let b = t.as_bytes();
    t.match_indices('[').find_map(|(k, _)| {
        let a = b[..k].iter().rposition(|c| !c.is_ascii_alphanumeric() && *c != b'$').map_or(0, |p| p + 1);
        if a == k || !(b[a].is_ascii_uppercase() || b[a] == b'$' || k - a == 1) {
            return None;
        }
        let mut depth = 0;
        let mut quoted = false;
        let end = (k..b.len()).find(|j| {
            quoted ^= b[*j] == b'"';
            depth += (!quoted && b[*j] == b'[') as i32 - (!quoted && b[*j] == b']') as i32;
            depth == 0
        })?;
        Some((a, end + 1))
    })
}
/// Words of a program as people write them.
pub fn human(t: &str) -> String {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let mut s = String::with_capacity(t.len());
    let c: Vec<char> = t.chars().collect();
    let mut k = 0;
    while k < c.len() {
        if c[k].is_ascii_alphabetic() && !word(k.checked_sub(1).map(|j| c[j])) {
            let e = (k..c.len()).find(|j| !(c[*j].is_ascii_alphanumeric() || c[*j] == '_')).unwrap_or(c.len());
            let w: String = c[k..e].iter().collect();
            s.push_str(match w.as_str() { "Pi" => "π", "Infinity" | "infinity" => "∞", "E" if c.get(e) == Some(&'^') => "e", w => w });
            k = e;
        } else {
            s.push(c[k]);
            k += 1;
        }
    }
    // Derivative[1][x][t] is written x′(t)
    while let Some((at, end, new)) = s.match_indices("Derivative[").find_map(|(at, w)| {
        let (n, rest) = s[at + w.len()..].split_once("][")?;
        let (f, rest) = rest.split_once("][")?;
        let (x, rest) = rest.split_once(']')?;
        let word = |w: &str| !w.is_empty() && w.chars().all(char::is_alphanumeric);
        Some((at, s.len() - rest.len(), format!("{f}{}({x})", "′".repeat(n.parse().ok().filter(|n| *n < 5)?)))).filter(|_| word(f) && word(x))
    }) {
        s.replace_range(at..end, &new);
    }
    // The innermost calls first
    while let Some(b) = s.find(']') {
        let Some(a) = s[..b].rfind('[') else { break };
        let at = s[..a].rfind(|c: char| !c.is_ascii_alphanumeric()).map_or(0, |p| p + s[p..].chars().next().map_or(1, char::len_utf8));
        let (f, x) = (&s[at..a], &s[a + 1..b]);
        if f.is_empty() || x.contains('[') {
            break;
        }
        let plain = x.chars().all(|c| c.is_alphanumeric() || c == '.');
        let new = match f {
            "Abs" => format!("|{x}|"),
            "Sqrt" if plain => format!("√{x}"),
            "Sqrt" => format!("√({x})"),
            "Log" => format!("ln({x})"),
            _ if f.len() > 1 && f[1..].chars().all(|c| c.is_ascii_lowercase()) => format!("{}({x})", f.to_lowercase()),
            _ => format!("{f}({x})"),
        };
        s.replace_range(at..=b, &new);
    }
    let c: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut k = 0;
    while k < c.len() {
        let (last, next) = (out.chars().last(), c.get(k + 1).copied());
        let (add, step) = match (c[k], next) {
            ('*', Some(n)) if last.is_some_and(|l| l.is_ascii_digit()) && (n.is_alphabetic() || matches!(n, '√' | '(')) => ("", 1),
            ('*', Some(' ')) if last == Some(' ') => ("×", 1),
            ('*', _) => ("·", 1),
            ('<', Some('=')) => ("≤", 2),
            ('>', Some('=')) => ("≥", 2),
            ('!', Some('=')) => ("≠", 2),
            ('-', Some('>')) => ("→", 2),
            ('=', Some('=')) => ("=", 2),
            ('-', Some(' ')) if last == Some(' ') => ("−", 1),
            ('-', Some(n)) if last.is_none_or(|l| l.is_whitespace() || "(,=^[{/|".contains(l)) && (n.is_ascii_digit() || ".√π∞(|".contains(n) || n.is_ascii_lowercase() && !c.get(k + 2).is_some_and(|m| m.is_alphanumeric())) => ("−", 1),
            _ => ("", 0),
        };
        if step == 0 {
            out.push(c[k]);
            k += 1;
        } else {
            out.push_str(add);
            k += step;
        }
    }
    out
}
/// The same words for a place that has no code.
pub fn bare(t: &str) -> String {
    t.replace(['«', '»'], "")
}
/// A text as a part of an address, as `encodeURIComponent` writes it.
pub fn encoded(t: &str) -> String {
    t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
/// `the first letter` as `The first letter.` A letter that stands for a number, as in `a / b` or `x is a number`, stays small.
pub fn sentence(t: &str) -> String {
    let mut c = t.chars();
    let first = c.next().map(String::from).unwrap_or_default();
    let word: String = c.clone().take_while(|c| c.is_alphabetic()).collect();
    let next = c.as_str()[word.len()..].trim_start().chars().next();
    let big = !word.is_empty() || first == "a" && next.is_some_and(char::is_alphabetic);
    let end = if t.ends_with(['.', '?', '!', '…']) || t.is_empty() { "" } else { "." };
    format!("{}{}{end}", if big { first.to_uppercase() } else { first }, c.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prose(t: &str) -> String {
        Html::new().prose(t).as_str().into()
    }
    #[test]
    fn text_never_becomes_markup() {
        let evil = "<img src=x onerror=\"a('b')\">&amp;\u{0}";
        let mut h = Html::new();
        h.text(evil).put("<a").attr("href", evil).put(">").code(evil).put("</a>").prose(evil).words(evil).link(evil, evil);
        assert_eq!(h.as_str().matches('<').count(), 6, "{}", h.as_str());
        assert!(!h.as_str().contains("onerror=\""));
    }
    #[test]
    fn formulas_in_sentences() {
        assert_eq!(prose("x^2 - 2*Pi <= Sqrt[a + b]"), "x<sup>2</sup> − 2π ≤ √(a + b)");
        assert_eq!(prose("4.5 * 10^(-4) and x^-1"), "4.5 × 10<sup>−4</sup> and x<sup>−1</sup>");
        assert_eq!(prose("Log[x] + Abs[y]"), "ln(x) + |y|");
        assert_eq!(prose("a well-known 5-3 case_1"), "a well-known 5-3 case<sub>1</sub>");
    }
    #[test]
    fn calls_in_words() {
        let mut h = Html::new();
        h.words("Sort[l] puts f[x, {1}] in «a < b» order");
        assert_eq!(h.as_str(), "<code>Sort[l]</code> puts <code>f[x, {1}]</code> in <code>a &lt; b</code> order");
        assert_eq!(sentence("a line"), "A line.");
        assert_eq!(sentence("x is a number"), "x is a number.");
        assert_eq!(sentence("a / b"), "a / b.");
        assert_eq!(encoded("a b/ü"), "a%20b%2F%C3%BC");
    }
}
