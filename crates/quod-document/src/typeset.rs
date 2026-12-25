//! Text to markup: results, prose with inline formulas, and a reader for the common part
//! of TeX mathematics. All output is escaped here, so notebooks from strangers are safe to
//! show: a text cell cannot carry markup or scripts of its own.
use crate::json::Json;
use quod_expr::{parse, to_mathml, to_tex};

pub fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            c => o.push(c),
        }
    }
    o
}
/// Longest run of digits that belongs to a decimal number.
fn long_decimal(t: &str) -> bool {
    t.split(|c: char| !c.is_ascii_digit() && c != '.').any(|w| w.contains('.') && w.len() > 16)
}
/// A plain decimal such as -3.14 or 2.5*^-7.
fn number(t: &str) -> bool {
    let t = t.strip_prefix('-').unwrap_or(t);
    let (m, e) = t.split_once("*^").unwrap_or((t, "0"));
    let e = e.strip_prefix('-').unwrap_or(e);
    m.starts_with(|c: char| c.is_ascii_digit()) && m.chars().all(|c| c.is_ascii_digit() || c == '.') && m.matches('.').count() < 2 && !e.is_empty() && e.chars().all(|c| c.is_ascii_digit())
}
/// MathML for a saved result, or None when it is better shown as text.
pub fn mathml(t: &str) -> Option<String> {
    if number(t) {
        // Kept digit for digit: reading a long decimal back would round it.
        let (m, e) = t.split_once("*^").unwrap_or((t, ""));
        let (sign, m) = m.strip_prefix('-').map_or(("", m), |m| ("<mo form=\"prefix\">−</mo>", m));
        let e = if e.is_empty() { String::new() } else { format!("<mo>×</mo><msup><mn>10</mn><mn>{}</mn></msup>", e.replace('-', "−")) };
        return Some(wrap(&format!("<mrow>{sign}<mn>{m}</mn>{e}</mrow>"), true));
    }
    if long_decimal(t) || t.len() > 20_000 {
        return None;
    }
    parse(t).ok().map(|e| to_mathml(&e))
}
/// TeX for a saved result.
pub fn tex(t: &str) -> Option<String> {
    if number(t) {
        let (m, e) = t.split_once("*^").unwrap_or((t, ""));
        return Some(if e.is_empty() { m.into() } else { format!("{m}\\times 10^{{{e}}}") });
    }
    if long_decimal(t) || t.len() > 20_000 {
        return None;
    }
    parse(t).ok().map(|e| to_tex(&e))
}
/// {text, mathml, tex, lines}, as the engine writes an expression.
pub fn expr(t: impl AsRef<str>) -> Json {
    let t = t.as_ref();
    let opt = |v: Option<String>| v.map_or(Json::Null, Json::Str);
    Json::obj(vec![("text", Json::s(t)), ("mathml", opt(mathml(t))), ("tex", opt(tex(t))), ("lines", Json::Arr(vec![]))])
}
fn wrap(body: &str, block: bool) -> String {
    format!("<math xmlns=\"http://www.w3.org/1998/Math/MathML\"{}>{body}</math>", if block { " display=\"block\"" } else { "" })
}

// ---------- prose ----------
/// A small part of Markdown: paragraphs, lists, quotes, fenced code, **bold**, *italic*,
/// `code`, [links](https://...) and formulas between dollar signs.
pub fn prose(src: &str) -> String {
    let mut o = String::new();
    let mut lines = src.lines().peekable();
    while let Some(l) = lines.next() {
        let t = l.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(f) = t.strip_prefix("```") {
            let _ = f;
            let mut b = String::new();
            for l in lines.by_ref().take_while(|l| l.trim() != "```") {
                b.push_str(l);
                b.push('\n');
            }
            o.push_str(&format!("<pre>{}</pre>", escape(b.trim_end())));
            continue;
        }
        if t.starts_with("$$") {
            let mut b = t[2..].to_string();
            while !b.contains("$$") {
                match lines.next() {
                    Some(l) => {
                        b.push(' ');
                        b.push_str(l);
                    }
                    None => break,
                }
            }
            let (f, rest) = b.split_once("$$").unwrap_or((&b, ""));
            o.push_str(&format!("<p class=\"formula\">{}</p>", formula(f, true)));
            if !rest.trim().is_empty() {
                o.push_str(&format!("<p>{}</p>", inline(rest.trim())));
            }
            continue;
        }
        let bullet = |l: &str| -> Option<(bool, String)> {
            let t = l.trim_start();
            if let Some(r) = t.strip_prefix("- ").or(t.strip_prefix("* ")) {
                return Some((false, r.into()));
            }
            let k = t.find(|c: char| !c.is_ascii_digit())?;
            (k > 0).then(|| t[k..].strip_prefix(". ")).flatten().map(|r| (true, r.into()))
        };
        if let Some((num, first)) = bullet(l) {
            let tag = if num { "ol" } else { "ul" };
            let mut items = vec![first];
            while let Some(n) = lines.peek() {
                match bullet(n) {
                    Some((m, r)) if m == num => items.push(r),
                    None if n.starts_with("  ") && !n.trim().is_empty() => {
                        let last = items.last_mut().unwrap();
                        last.push(' ');
                        last.push_str(n.trim());
                    }
                    _ => break,
                }
                lines.next();
            }
            o.push_str(&format!("<{tag}>{}</{tag}>", items.iter().map(|i| format!("<li>{}</li>", inline(i))).collect::<String>()));
            continue;
        }
        let quoted = t.starts_with("> ");
        let mut b = t.trim_start_matches("> ").to_string();
        while let Some(n) = lines.peek().map(|n| n.trim()) {
            if n.is_empty() || n.starts_with("```") || n.starts_with("$$") || bullet(n).is_some() || (n.starts_with("> ") != quoted) {
                break;
            }
            b.push('\n');
            b.push_str(n.trim_start_matches("> "));
            lines.next();
        }
        let p = inline(&b).replace("  \n", "<br>").replace('\n', " ");
        o.push_str(&if quoted { format!("<blockquote><p>{p}</p></blockquote>") } else { format!("<p>{p}</p>") });
    }
    o
}
fn formula(t: &str, block: bool) -> String {
    match tex_mathml(t) {
        Ok(m) => wrap(&m, block),
        Err(_) => format!("<code>{}</code>", escape(t.trim())),
    }
}
/// Where `mark` closes a span that starts at the beginning of t. The span may not begin or
/// end with a space, so "2 * 3 * 4" and "$5 and $6" stay as typed.
fn close(t: &str, mark: &str) -> Option<usize> {
    if t.starts_with(char::is_whitespace) || t.starts_with(mark) {
        return None;
    }
    let mut at = 0;
    while let Some(k) = t[at..].find(mark) {
        let k = at + k;
        let after = t[k + mark.len()..].chars().next();
        if !t[..k].ends_with(char::is_whitespace) && !(mark == "$" && after.is_some_and(|c| c.is_ascii_digit())) && !t[..k].ends_with('\\') {
            return Some(k);
        }
        at = k + mark.len();
    }
    None
}
pub fn inline(src: &str) -> String {
    inline_at(src, 0)
}
fn inline_at(src: &str, depth: u8) -> String {
    let mut o = String::new();
    let mut t = src;
    while let Some(c) = t.chars().next() {
        let rest = &t[c.len_utf8()..];
        if depth < 8 {
            if c == '\\' && rest.starts_with(['$', '*', '`', '_', '[', '\\', '#']) {
                o.push_str(&escape(&rest[..1]));
                t = &rest[1..];
                continue;
            }
            if c == '$' {
                if let Some(k) = close(rest, "$") {
                    o.push_str(&formula(&rest[..k], false));
                    t = &rest[k + 1..];
                    continue;
                }
            }
            if c == '`' {
                if let Some(k) = rest.find('`').filter(|k| *k > 0) {
                    o.push_str(&format!("<code>{}</code>", escape(&rest[..k])));
                    t = &rest[k + 1..];
                    continue;
                }
            }
            if let Some(r) = t.strip_prefix("**") {
                if let Some(k) = close(r, "**") {
                    o.push_str(&format!("<strong>{}</strong>", inline_at(&r[..k], depth + 1)));
                    t = &r[k + 2..];
                    continue;
                }
            }
            if c == '*' {
                if let Some(k) = close(rest, "*") {
                    o.push_str(&format!("<em>{}</em>", inline_at(&rest[..k], depth + 1)));
                    t = &rest[k + 1..];
                    continue;
                }
            }
            if c == '[' {
                if let Some((label, r)) = rest.split_once("](") {
                    if let Some((url, r)) = r.split_once(')') {
                        // Only addresses that cannot run anything
                        if !label.contains('\n') && ["https://", "http://", "mailto:", "#"].iter().any(|p| url.starts_with(p)) {
                            o.push_str(&format!("<a href=\"{}\" rel=\"noopener noreferrer\">{}</a>", escape(url), inline_at(label, depth + 1)));
                            t = r;
                            continue;
                        }
                    }
                }
            }
        }
        o.push_str(&escape(&t[..c.len_utf8()]));
        t = rest;
    }
    o
}

// ---------- TeX ----------
const SYMBOLS: &[(&str, &str)] = &[
    ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ϵ"), ("varepsilon", "ε"), ("zeta", "ζ"), ("eta", "η"), ("theta", "θ"),
    ("iota", "ι"), ("kappa", "κ"), ("lambda", "λ"), ("mu", "μ"), ("nu", "ν"), ("xi", "ξ"), ("pi", "π"), ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"),
    ("upsilon", "υ"), ("phi", "ϕ"), ("varphi", "φ"), ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"), ("Gamma", "Γ"), ("Delta", "Δ"), ("Theta", "Θ"),
    ("Lambda", "Λ"), ("Xi", "Ξ"), ("Pi", "Π"), ("Sigma", "Σ"), ("Phi", "Φ"), ("Psi", "Ψ"), ("Omega", "Ω"), ("infty", "∞"), ("partial", "∂"),
    ("nabla", "∇"), ("ell", "ℓ"), ("hbar", "ℏ"), ("emptyset", "∅"), ("Re", "ℜ"), ("Im", "ℑ"), ("dots", "…"), ("ldots", "…"), ("cdots", "⋯"), ("degree", "°"),
];
const OPERATORS: &[(&str, &str)] = &[
    ("cdot", "⋅"), ("times", "×"), ("div", "÷"), ("pm", "±"), ("mp", "∓"), ("le", "≤"), ("leq", "≤"), ("ge", "≥"), ("geq", "≥"), ("ne", "≠"), ("neq", "≠"),
    ("approx", "≈"), ("equiv", "≡"), ("sim", "∼"), ("propto", "∝"), ("to", "→"), ("rightarrow", "→"), ("Rightarrow", "⇒"), ("implies", "⇒"), ("iff", "⇔"),
    ("leftarrow", "←"), ("mapsto", "↦"), ("in", "∈"), ("notin", "∉"), ("subset", "⊂"), ("subseteq", "⊆"), ("cup", "∪"), ("cap", "∩"), ("wedge", "∧"),
    ("vee", "∨"), ("neg", "¬"), ("forall", "∀"), ("exists", "∃"), ("mid", "∣"), ("circ", "∘"), ("ast", "∗"), ("otimes", "⊗"), ("oplus", "⊕"), ("ll", "≪"),
    ("gg", "≫"), ("{", "{"), ("}", "}"), ("|", "‖"), ("langle", "⟨"), ("rangle", "⟩"), ("lfloor", "⌊"), ("rfloor", "⌋"), ("lceil", "⌈"), ("rceil", "⌉"),
];
const BIG: &[(&str, &str)] = &[("sum", "∑"), ("prod", "∏"), ("int", "∫"), ("iint", "∬"), ("oint", "∮"), ("bigcup", "⋃"), ("bigcap", "⋂")];
const NAMES: &[&str] = &[
    "sin", "cos", "tan", "sec", "csc", "cot", "sinh", "cosh", "tanh", "arcsin", "arccos", "arctan", "ln", "log", "exp", "lim", "max", "min", "sup", "inf", "det", "gcd", "deg", "dim", "ker", "Pr",
];
struct Tex<'a> {
    s: &'a str,
    depth: u8,
}
/// The common part of TeX's mathematics as MathML. Unknown commands are an error, so the
/// caller can show the source instead of something that only looks right.
pub fn tex_mathml(src: &str) -> Result<String, String> {
    let mut p = Tex { s: src.trim(), depth: 0 };
    let m = p.row(None)?;
    if p.s.is_empty() { Ok(m) } else { Err(format!("Unexpected “{}”", p.s.chars().next().unwrap_or(' '))) }
}
impl<'a> Tex<'a> {
    fn command(&mut self) -> &'a str {
        let r = &self.s[1..];
        let n = r.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(r.len());
        let n = if n == 0 { r.chars().next().map_or(0, |c| c.len_utf8()) } else { n };
        self.s = &r[n..];
        &r[..n]
    }
    fn row(&mut self, end: Option<&str>) -> Result<String, String> {
        self.depth += 1;
        if self.depth > 40 {
            return Err("This formula is nested too deeply".into());
        }
        let mut o = String::from("<mrow>");
        loop {
            self.s = self.s.trim_start();
            if self.s.is_empty() || self.s.starts_with('}') || self.s.starts_with("\\right") && !self.s.starts_with("\\rightarrow") || self.s.starts_with(['&']) || self.s.starts_with("\\\\") || self.s.starts_with("\\end") {
                break;
            }
            if end.is_some_and(|e| self.s.starts_with(e)) {
                break;
            }
            let (a, big) = self.atom()?;
            o.push_str(&self.scripts(a, big)?);
        }
        self.depth -= 1;
        Ok(o + "</mrow>")
    }
    fn scripts(&mut self, base: String, big: bool) -> Result<String, String> {
        let (mut lo, mut hi) = (None, None);
        loop {
            self.s = self.s.trim_start();
            if let Some(r) = self.s.strip_prefix('_').filter(|_| lo.is_none()) {
                self.s = r.trim_start();
                lo = Some(self.group()?);
            } else if let Some(r) = self.s.strip_prefix('^').filter(|_| hi.is_none()) {
                self.s = r.trim_start();
                hi = Some(self.group()?);
            } else if self.s.starts_with('\'') && hi.is_none() {
                let n = self.s.len() - self.s.trim_start_matches('\'').len();
                self.s = &self.s[n..];
                hi = Some(format!("<mo>{}</mo>", "′".repeat(n)));
            } else {
                break;
            }
        }
        let (sub, sup, both) = if big { ("munder", "mover", "munderover") } else { ("msub", "msup", "msubsup") };
        Ok(match (lo, hi) {
            (None, None) => base,
            (Some(l), None) => format!("<{sub}>{base}{l}</{sub}>"),
            (None, Some(h)) => format!("<{sup}>{base}{h}</{sup}>"),
            (Some(l), Some(h)) => format!("<{both}>{base}{l}{h}</{both}>"),
        })
    }
    fn group(&mut self) -> Result<String, String> {
        self.s = self.s.trim_start();
        if self.s.is_empty() {
            return Err("Something is missing here".into());
        }
        // As in TeX, an argument without braces is a single digit: \\frac12 is one half
        if self.s.starts_with(|c: char| c.is_ascii_digit()) {
            let d = &self.s[..1];
            self.s = &self.s[1..];
            return Ok(format!("<mn>{d}</mn>"));
        }
        Ok(self.atom()?.0)
    }
    /// Raw text in braces.
    fn raw(&mut self) -> Result<&'a str, String> {
        let r = self.s.trim_start().strip_prefix('{').ok_or("Expected {")?;
        let k = r.find('}').ok_or("A brace is never closed")?;
        self.s = &r[k + 1..];
        Ok(&r[..k])
    }
    fn fence(&mut self) -> Result<String, String> {
        self.s = self.s.trim_start();
        let c = self.s.chars().next().ok_or("Something is missing here")?;
        if c == '\\' {
            let n = self.command();
            return OPERATORS.iter().find(|o| o.0 == n).map(|o| o.1.to_string()).ok_or_else(|| format!("Unknown delimiter \\{n}"));
        }
        self.s = &self.s[c.len_utf8()..];
        Ok(if c == '.' { String::new() } else { escape(&c.to_string()) })
    }
    /// One atom, and whether its limits go above and below.
    fn atom(&mut self) -> Result<(String, bool), String> {
        let c = self.s.chars().next().ok_or("Something is missing here")?;
        if c == '{' {
            self.s = &self.s[1..];
            let m = self.row(None)?;
            self.s = self.s.strip_prefix('}').ok_or("A brace is never closed")?;
            return Ok((m, false));
        }
        if c == '\\' {
            let n = self.command();
            if let Some(x) = SYMBOLS.iter().find(|x| x.0 == n) {
                return Ok((format!("<mi>{}</mi>", x.1), false));
            }
            if let Some(x) = OPERATORS.iter().find(|x| x.0 == n) {
                return Ok((format!("<mo>{}</mo>", x.1), false));
            }
            if let Some(x) = BIG.iter().find(|x| x.0 == n) {
                return Ok((format!("<mo>{}</mo>", x.1), !n.ends_with("int")));
            }
            if NAMES.contains(&n) {
                return Ok((format!("<mi>{n}</mi>"), n == "lim"));
            }
            return Ok((match n {
                "frac" | "dfrac" | "tfrac" => {
                    let (a, b) = (self.group()?, self.group()?);
                    format!("<mfrac>{a}{b}</mfrac>")
                }
                "binom" => {
                    let (a, b) = (self.group()?, self.group()?);
                    format!("<mrow><mo>(</mo><mfrac linethickness=\"0\">{a}{b}</mfrac><mo>)</mo></mrow>")
                }
                "sqrt" => {
                    self.s = self.s.trim_start();
                    if let Some(r) = self.s.strip_prefix('[') {
                        self.s = r;
                        let k = self.row(Some("]"))?;
                        self.s = self.s.strip_prefix(']').ok_or("A bracket is never closed")?;
                        let a = self.group()?;
                        format!("<mroot>{a}{k}</mroot>")
                    } else {
                        format!("<msqrt>{}</msqrt>", self.group()?)
                    }
                }
                "left" => {
                    let a = self.fence()?;
                    let m = self.row(None)?;
                    self.s = self.s.strip_prefix("\\right").ok_or("\\left has no \\right")?;
                    let b = self.fence()?;
                    format!("<mrow><mo fence=\"true\" stretchy=\"true\">{a}</mo>{m}<mo fence=\"true\" stretchy=\"true\">{b}</mo></mrow>")
                }
                "text" | "textrm" | "mbox" => format!("<mtext>{}</mtext>", escape(self.raw()?).replace(' ', "\u{a0}")),
                "mathrm" | "operatorname" => format!("<mi mathvariant=\"normal\">{}</mi>", escape(self.raw()?)),
                "mathbf" | "boldsymbol" => format!("<mrow style=\"font-weight:bold\">{}</mrow>", self.group()?),
                "mathbb" => {
                    let l = self.raw()?;
                    format!("<mi>{}</mi>", match l { "R" => "ℝ", "N" => "ℕ", "Z" => "ℤ", "Q" => "ℚ", "C" => "ℂ", _ => return Err(format!("Unknown letter {l}")) })
                }
                "vec" => format!("<mover>{}<mo>→</mo></mover>", self.group()?),
                "bar" | "overline" => format!("<mover>{}<mo>¯</mo></mover>", self.group()?),
                "hat" => format!("<mover>{}<mo>^</mo></mover>", self.group()?),
                "dot" => format!("<mover>{}<mo>˙</mo></mover>", self.group()?),
                "begin" => return self.matrix(),
                "," | ":" | ";" | " " => "<mspace width=\"0.2em\"/>".into(),
                "!" | "displaystyle" | "limits" | "big" | "Big" | "bigl" | "bigr" => String::new(),
                "quad" | "qquad" => "<mspace width=\"1em\"/>".into(),
                "$" | "%" | "#" | "&" | "_" => format!("<mo>{}</mo>", escape(n)),
                _ => return Err(format!("Unknown command \\{n}")),
            }, false));
        }
        self.s = &self.s[c.len_utf8()..];
        if c.is_ascii_digit() {
            let r = self.s;
            let n = r.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(r.len());
            // A full stop at the end of a sentence is not part of the number
            let n = if r[..n].ends_with('.') { n - 1 } else { n };
            self.s = &r[n..];
            return Ok((format!("<mn>{c}{}</mn>", &r[..n]), false));
        }
        if c.is_alphabetic() || c == '∞' {
            return Ok((format!("<mi>{c}</mi>"), false));
        }
        if matches!(c, '^' | '_' | '~' | '#' | '%' | '$') {
            return Err(format!("Unexpected “{c}”"));
        }
        Ok((format!("<mo>{}</mo>", if c == '-' { "−".into() } else { escape(&c.to_string()) }), false))
    }
    fn matrix(&mut self) -> Result<(String, bool), String> {
        let env = self.raw()?;
        let (a, b) = match env {
            "pmatrix" => ("(", ")"),
            "bmatrix" => ("[", "]"),
            "vmatrix" => ("|", "|"),
            "cases" => ("{", ""),
            "matrix" | "aligned" | "align" | "align*" => ("", ""),
            _ => return Err(format!("Unknown environment {env}")),
        };
        let mut o = format!("<mrow><mo fence=\"true\" stretchy=\"true\">{a}</mo><mtable>");
        let mut row = String::new();
        loop {
            row.push_str(&format!("<mtd>{}</mtd>", self.row(None)?));
            if let Some(r) = self.s.strip_prefix('&') {
                self.s = r;
                continue;
            }
            o.push_str(&format!("<mtr>{}</mtr>", std::mem::take(&mut row)));
            if let Some(r) = self.s.strip_prefix("\\\\") {
                self.s = r;
                continue;
            }
            self.s = self.s.strip_prefix("\\end").ok_or("\\begin has no \\end")?;
            if self.raw()? != env {
                return Err("\\begin and \\end do not match".into());
            }
            return Ok((o + &format!("</mtable><mo fence=\"true\" stretchy=\"true\">{b}</mo></mrow>"), false));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_decimals_keep_every_digit() {
        let d = "3.14159265358979323846264338327950288";
        assert!(mathml(d).unwrap().contains(d));
        assert_eq!(tex(d).unwrap(), d);
        assert!(mathml(&format!("{{{d}, 1}}")).is_none());
        assert!(mathml("-2.5*^-7").unwrap().contains("<mn>−7</mn>"));
        assert!(mathml("x^2/3").unwrap().contains("mfrac"));
    }
    #[test]
    fn markdown() {
        assert_eq!(prose("a **b** *c* `d<`"), "<p>a <strong>b</strong> <em>c</em> <code>d&lt;</code></p>");
        assert_eq!(prose("- one\n- two\n\n1. x"), "<ul><li>one</li><li>two</li></ul><ol><li>x</li></ol>");
        assert!(prose("Euler: $e^{i\\pi}$.").contains("<msup><mi>e</mi>"));
        assert_eq!(prose("It costs $5 or $6 and 2 * 3 * 4"), "<p>It costs $5 or $6 and 2 * 3 * 4</p>");
        assert!(prose("$$\\frac12$$").contains("formula"));
    }
    #[test]
    fn nothing_can_be_smuggled_in() {
        for t in ["<script>alert(1)</script>", "[x](javascript:alert(1))", "[a](https://x\"onmouseover=alert(1))", "`<b>`", "$\\text{<img src=x>}$", "$<x$", "```\n<b>\n```"] {
            let h = prose(t);
            assert!(!h.contains("<script") && !h.contains("<img") && !h.contains("<b>") && !h.contains("href=\"java") && !h.contains("\"onmouse"), "{h}");
        }
    }
    #[test]
    fn tex_subset() {
        assert_eq!(tex_mathml("x_1^2").unwrap(), "<mrow><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup></mrow>");
        assert!(tex_mathml("\\sum_{k=1}^n \\frac{1}{k^2}").unwrap().contains("munderover"));
        assert!(tex_mathml("\\int_0^1 f\\,dx").unwrap().contains("msubsup"));
        assert!(tex_mathml("\\begin{pmatrix}1&2\\\\3&4\\end{pmatrix}").unwrap().matches("<mtr>").count() == 2);
        assert!(tex_mathml("\\left(\\sqrt[3]{x}\\right)").unwrap().contains("mroot"));
        for t in ["\\foo", "{", "x^", "\\frac1", "\\left(x", "\\begin{pmatrix}1", "}", "\\", "x^^2", "a&b"] {
            assert!(tex_mathml(t).is_err(), "{t}");
        }
        assert!(tex_mathml(&"{".repeat(100_000)).is_err());
    }
}
