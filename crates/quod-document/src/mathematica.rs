//! Mathematica files: notebooks (.nb) and packages (.wl, .m).
//!
//! A .nb file is one expression, `Notebook[{Cell[...], ...}]`, whose mathematics is stored
//! as typesetting boxes. The boxes are turned back into input text. What has no text form,
//! such as pictures and interactive panels, is left out and reported.
use crate::code;
use crate::model::*;

enum T {
    Str(String),
    Atom(String),
    List(Vec<T>),
    Call(String, Vec<T>),
    Rule(Box<T>, Box<T>),
    Other,
}
struct Rd<'a> {
    s: &'a [char],
    i: usize,
    depth: usize,
}
/// Named characters that matter in input, as the characters this module works with.
const NAMED: &[(&str, &str)] = &[
    ("Integral", "∫"), ("DifferentialD", "ⅆ"), ("Sum", "∑"), ("Product", "∏"), ("ExponentialE", "ⅇ"), ("ImaginaryI", "ⅈ"), ("ImaginaryJ", "ⅈ"), ("Pi", "π"), ("Infinity", "∞"), ("Degree", "°"),
    ("Rule", "→"), ("RuleDelayed", "⧴"), ("Equal", "⩵"), ("LongEqual", "⩵"), ("NotEqual", "≠"), ("LessEqual", "≤"), ("LessSlantEqual", "≤"), ("GreaterEqual", "≥"), ("GreaterSlantEqual", "≥"),
    ("Times", "×"), ("Cross", "⨯"), ("LeftFloor", "⌊"), ("RightFloor", "⌋"), ("LeftCeiling", "⌈"), ("RightCeiling", "⌉"), ("LeftBracketingBar", "❲"), ("RightBracketingBar", "❳"), ("LeftDoubleBracketingBar", "⟬"), ("RightDoubleBracketingBar", "⟭"),
    ("Transpose", "ᵀ"), ("CenterDot", "·"), ("Divide", "÷"), ("Minus", "-"), ("And", "∧"), ("Or", "∨"), ("Not", "¬"), ("Function", "↦"), ("PartialD", "∂"), ("Prime", "′"), ("DoublePrime", "″"),
    ("InvisibleSpace", ""), ("InvisibleTimes", " "), ("InvisibleApplication", "@"), ("InvisibleComma", ","), ("VeryThinSpace", " "), ("ThinSpace", " "), ("MediumSpace", " "), ("ThickSpace", " "),
    ("NegativeThinSpace", ""), ("NegativeMediumSpace", ""), ("NonBreakingSpace", " "), ("SpaceIndicator", " "), ("NoBreak", ""), ("Null", ""), ("AlignmentMarker", ""),
    ("IndentingNewLine", "\n"), ("NewLine", "\n"), ("LineSeparator", "\n"), ("ParagraphSeparator", "\n"), ("Continuation", ""),
    ("LeftDoubleBracket", "[["), ("RightDoubleBracket", "]]"), ("LeftAssociation", "<|"), ("RightAssociation", "|>"),
    ("Alpha", "α"), ("Beta", "β"), ("Gamma", "γ"), ("Delta", "δ"), ("Epsilon", "ϵ"), ("CurlyEpsilon", "ε"), ("Zeta", "ζ"), ("Eta", "η"), ("Theta", "θ"), ("Iota", "ι"), ("Kappa", "κ"), ("Lambda", "λ"),
    ("Mu", "μ"), ("Nu", "ν"), ("Xi", "ξ"), ("Omicron", "ο"), ("Rho", "ρ"), ("Sigma", "σ"), ("Tau", "τ"), ("Upsilon", "υ"), ("Phi", "ϕ"), ("CurlyPhi", "φ"), ("Chi", "χ"), ("Psi", "ψ"), ("Omega", "ω"),
    ("CapitalGamma", "Γ"), ("CapitalDelta", "Δ"), ("CapitalTheta", "Θ"), ("CapitalLambda", "Λ"), ("CapitalPi", "Π"), ("CapitalSigma", "Σ"), ("CapitalPhi", "Φ"), ("CapitalPsi", "Ψ"), ("CapitalOmega", "Ω"),
    ("Dash", "–"), ("LongDash", "—"), ("Ellipsis", "…"), ("Bullet", "•"), ("OpenCurlyQuote", "‘"), ("CloseCurlyQuote", "’"), ("OpenCurlyDoubleQuote", "“"), ("CloseCurlyDoubleQuote", "”"),
    ("Element", "∈"), ("PlusMinus", "±"), ("RightArrow", "→"), ("EAcute", "é"), ("EGrave", "è"), ("OAcute", "ó"), ("ODoubleDot", "ö"), ("UDoubleDot", "ü"), ("ADoubleDot", "ä"), ("AAcute", "á"), ("IAcute", "í"), ("NTilde", "ñ"), ("CCedilla", "ç"),
];
/// Mathematica's private code points for the same characters.
fn private(c: char) -> &'static str {
    match c as u32 {
        0xf74b | 0xf74c => "ⅆ",
        0xf74d => "ⅇ",
        0xf74e | 0xf74f => "ⅈ",
        0xf431 | 0xf7d9 => "⩵",
        0xf522 => "→",
        0xf51f => "⧴",
        0xf4a1 => "↦",
        0xf3a3 => "\n",
        0xf76d => "@",
        0xf765 => ",",
        _ => "",
    }
}
impl Rd<'_> {
    fn at(&self, k: usize) -> char {
        self.s.get(self.i + k).copied().unwrap_or('\0')
    }
    fn err<T>(&self, m: &str) -> Result<T, String> {
        let line = 1 + self.s[..self.i.min(self.s.len())].iter().filter(|c| **c == '\n').count();
        Err(format!("This Mathematica file can't be read: {m} (line {line})"))
    }
    fn ws(&mut self) {
        loop {
            if self.at(0).is_whitespace() || self.at(0) == '\\' && self.at(1) == '\n' {
                self.i += 1;
            } else if self.at(0) == '(' && self.at(1) == '*' {
                let mut d = 0;
                while self.i < self.s.len() {
                    match (self.at(0), self.at(1)) {
                        ('(', '*') => (d, self.i) = (d + 1, self.i + 2),
                        ('*', ')') => (d, self.i) = (d - 1, self.i + 2),
                        _ => self.i += 1,
                    }
                    if d == 0 {
                        break;
                    }
                }
            } else {
                return;
            }
        }
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut o = String::new();
        loop {
            let c = self.at(0);
            if self.i >= self.s.len() {
                return self.err("a string is never closed");
            }
            self.i += 1;
            match c {
                '"' => return Ok(o),
                '\\' => {
                    let e = self.at(0);
                    self.i += 1;
                    match e {
                        'n' => o.push('\n'),
                        't' => o.push('\t'),
                        '<' | '>' => {}
                        '\n' => {
                            while matches!(self.at(0), ' ' | '\t') {
                                self.i += 1;
                            }
                        }
                        '[' => {
                            let st = self.i;
                            while self.at(0).is_ascii_alphanumeric() {
                                self.i += 1;
                            }
                            let n: String = self.s[st..self.i].iter().collect();
                            if self.at(0) == ']' {
                                self.i += 1;
                            }
                            match NAMED.iter().find(|x| x.0 == n) {
                                Some(x) => o.push_str(x.1),
                                None => o.push_str(&format!("\\[{n}]")),
                            }
                        }
                        ':' => {
                            let h: String = (0..4).map(|k| self.at(k)).collect();
                            self.i += 4;
                            push(&mut o, u32::from_str_radix(&h, 16).ok().and_then(char::from_u32).unwrap_or('\u{fffd}'));
                        }
                        '\0' => {}
                        c => {
                            // \( \) \* start and end typesetting inside a string
                            if !matches!(c, '(' | ')' | '*' | '!') {
                                o.push(c);
                            } else {
                                o.push('\\');
                                o.push(c);
                            }
                        }
                    }
                }
                c => push(&mut o, c),
            }
        }
    }
    fn expr(&mut self) -> Result<T, String> {
        self.depth += 1;
        if self.depth > 400 {
            return self.err("it is nested too deeply");
        }
        let mut l = self.term()?;
        loop {
            self.ws();
            match (self.at(0), self.at(1)) {
                ('-', '>') | (':', '>') => {
                    self.i += 2;
                    l = T::Rule(Box::new(l), Box::new(self.expr()?));
                }
                ('+' | '-' | '*' | '/' | '^' | '|' | '&' | '@' | '=' | '<' | '>' | '.' | '?' | ';' | '~' | '!' | ':' | '#' | '\'', _) => {
                    // Options hold arbitrary code. Its shape does not matter here.
                    self.i += 1;
                    self.ws();
                    if !matches!(self.at(0), ',' | ']' | '}' | ')' | '\0' | '+' | '-' | '*' | '/' | '^' | '|' | '&' | '@' | '=' | '<' | '>' | '.' | '?' | ';' | '~' | '!' | ':' | '#' | '\'') {
                        self.term()?;
                    }
                    l = T::Other;
                }
                _ => break,
            }
        }
        self.depth -= 1;
        Ok(l)
    }
    fn items(&mut self, close: char) -> Result<Vec<T>, String> {
        let mut v = vec![];
        loop {
            self.ws();
            if self.at(0) == close {
                self.i += 1;
                return Ok(v);
            }
            if self.at(0) == ',' {
                self.i += 1;
                continue;
            }
            if self.i >= self.s.len() {
                return self.err("it ends too early");
            }
            v.push(self.expr()?);
            self.ws();
            if self.at(0) != ',' && self.at(0) != close {
                return self.err("expected a comma");
            }
        }
    }
    fn term(&mut self) -> Result<T, String> {
        self.ws();
        let c = self.at(0);
        let mut t = match c {
            '"' => T::Str(self.string()?),
            '{' => {
                self.i += 1;
                T::List(self.items('}')?)
            }
            '(' => {
                self.i += 1;
                self.items(')')?;
                T::Other
            }
            '-' | '+' | '!' | '#' | '&' | '.' | '*' => {
                self.i += 1;
                if c == '-' && self.at(0).is_ascii_digit() {
                    match self.term()? {
                        T::Atom(a) => T::Atom(format!("-{a}")),
                        t => t,
                    }
                } else {
                    T::Other
                }
            }
            '<' if self.at(1) == '|' => {
                self.i += 2;
                while self.i < self.s.len() && !(self.at(0) == '|' && self.at(1) == '>') {
                    if self.at(0) == ',' {
                        self.i += 1;
                    } else {
                        self.expr()?;
                        self.ws();
                    }
                }
                self.i += 2;
                T::Other
            }
            c if c.is_alphanumeric() || c == '$' || c == '`' || c == '_' => {
                let st = self.i;
                while self.at(0).is_alphanumeric() || matches!(self.at(0), '$' | '`' | '_' | '.') || (self.at(0) == '*' && self.at(1) == '^') || (self.at(0) == '^' && self.at(1).is_ascii_digit()) {
                    self.i += 1;
                }
                T::Atom(self.s[st..self.i].iter().collect())
            }
            _ => return self.err(&format!("unexpected “{c}”")),
        };
        loop {
            self.ws();
            if self.at(0) != '[' {
                return Ok(t);
            }
            self.i += 1;
            let a = self.items(']')?;
            t = match t {
                T::Atom(h) => T::Call(h.rsplit('`').next().unwrap_or("").to_string(), a),
                _ => T::Other,
            };
        }
    }
}
fn push(o: &mut String, c: char) {
    if ('\u{e000}'..='\u{f8ff}').contains(&c) { o.push_str(private(c)) } else { o.push(c) }
}

/// What the conversion had to leave out.
#[derive(Default)]
struct Lost {
    pictures: usize,
    boxes: Vec<String>,
}
const SIGNS: &[(&str, &str)] = &[("∫", "Integrate"), ("∑", "Sum"), ("∏", "Product")];
/// Boxes that stand for a function of their contents.
const TEMPLATES: &[&str] = &["Abs", "Binomial", "Ceiling", "Conjugate", "Cross", "Floor", "Inverse", "Norm", "Transpose"];
/// The text of a token as Quod reads it. `1.5`` is a machine number, 2.5`20. has 20 digits.
fn token(s: &str) -> String {
    if let Some((n, p)) = s.trim().split_once('`').filter(|x| x.0.starts_with(|c: char| c.is_ascii_digit()) && x.0.chars().all(|c| c.is_ascii_digit() || c == '.')) {
        let digits = p.trim_end_matches('.').split('.').next().and_then(|p| p.parse::<u32>().ok());
        if p.is_empty() || p.starts_with("*^") {
            return format!("{n}{p}");
        }
        if let Some(d) = digits.filter(|_| p.chars().all(|c| c.is_ascii_digit() || c == '.')) {
            return format!("N[{}, {}]", code::exact(n), d.max(1));
        }
    }
    let mut o = String::new();
    for c in s.chars() {
        o.push_str(match c {
            'ⅆ' => "d",
            'ⅇ' => "E",
            'ⅈ' => "I",
            '⩵' => "==",
            '⧴' => ":>",
            '∧' => "&&",
            '∨' => "||",
            '¬' => "!",
            '′' => "'",
            '″' => "''",
            '\u{2062}' => " ",
            '\u{2061}' => "@",
            '\u{2063}' => ",",
            '〚' => "[[",
            '〛' => "]]",
            '\u{a0}' => " ",
            '°' => " Degree",
            '⌊' => "Floor[",
            '⌈' => "Ceiling[",
            '❲' => "Abs[",
            '⟬' => "Norm[",
            '⌋' | '⌉' | '❳' | '⟭' => "]",
            c => {
                o.push(c);
                continue;
            }
        });
    }
    o
}
/// Put brackets around anything that is not a single name, number, call or bracket.
fn atom(s: &str) -> String {
    let t = s.trim();
    let word = !t.is_empty() && t.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '$');
    // f[...] or (...) or {...} whose last bracket closes the first
    let whole = || {
        let st = t.find(['(', '[', '{'])?;
        if !t[..st].chars().all(|c| c.is_alphanumeric()) {
            return None;
        }
        let mut d = 0i32;
        for (i, c) in t.char_indices() {
            d += matches!(c, '(' | '[' | '{') as i32 - matches!(c, ')' | ']' | '}') as i32;
            if d == 0 && i > st {
                return Some(i + c.len_utf8() == t.len());
            }
        }
        None
    };
    if word || t.len() == 1 || whole() == Some(true) { t.into() } else { format!("({t})") }
}
fn glue(o: &mut String, t: &str) {
    if let (Some(a), Some(b)) = (o.chars().last(), t.chars().next()) {
        // Two boxes side by side are a product unless something stands between them
        if (a.is_alphanumeric() && b.is_alphanumeric()) && !(a.is_ascii_digit() && b.is_ascii_digit()) {
            o.push(' ');
        }
    }
    o.push_str(t);
}
fn flat<'a>(v: &'a [T], out: &mut Vec<&'a T>) {
    for t in v {
        match t {
            T::Call(h, a) if h == "RowBox" => match a.first() {
                Some(T::List(v)) => flat(v, out),
                _ => out.push(t),
            },
            _ => out.push(t),
        }
    }
}
fn is_token(t: &T, s: &str) -> bool {
    matches!(t, T::Str(x) if x.trim() == s)
}
impl Lost {
    fn row(&mut self, v: &[&T]) -> String {
        let mut o = String::new();
        let mut k = 0;
        while k < v.len() {
            if let T::Call(h, a) = v[k] {
                if let ("SubscriptBox", [T::Str(d), x, ..]) = (h.as_str(), &a[..]) {
                    if d.trim() == "∂" && k + 1 < v.len() {
                        let f = self.row(&v[k + 1..]);
                        glue(&mut o, &format!("D[{}, {}]", f.trim(), self.text(x)));
                        return o;
                    }
                }
            }
            // Integral, sum or product sign, with or without limits
            let (sign, lims) = match v[k] {
                T::Str(s) => (s.trim(), vec![]),
                T::Call(h, a) if matches!(h.as_str(), "SubsuperscriptBox" | "UnderoverscriptBox") && a.len() >= 3 => (if let T::Str(s) = &a[0] { s.trim() } else { "" }, a[1..3].iter().collect()),
                _ => ("", vec![]),
            };
            if let Some((_, head)) = SIGNS.iter().find(|s| s.0 == sign) {
                let lims: Vec<String> = lims.into_iter().map(|b| self.text(b)).collect();
                if *head == "Integrate" {
                    let mut rest = vec![];
                    for t in &v[k + 1..] {
                        match t {
                            T::Call(h, a) if h == "RowBox" => match a.first() {
                                Some(T::List(v)) => flat(v, &mut rest),
                                _ => rest.push(t),
                            },
                            _ => rest.push(t),
                        }
                    }
                    let spec = |x: String| if let [a, b] = &lims[..] { format!("{{{x}, {}, {}}}", a.trim(), b.trim()) } else { x };
                    // The d x may stand in the numerator, as in dx/x
                    if let Some(T::Call(h, a)) = rest.first() {
                        if let ("FractionBox", [num, den, ..]) = (h.as_str(), &a[..]) {
                            let mut top = vec![];
                            flat(std::slice::from_ref(num), &mut top);
                            if let [f @ .., d, x] = &top[..] {
                                if is_token(d, "ⅆ") {
                                    let f = self.row(f);
                                    let f = if f.trim().is_empty() { "1".into() } else { atom(&f) };
                                    let (den, x) = (atom(&self.text(den)), self.text(x));
                                    glue(&mut o, &format!("Integrate[{f}/{den}, {}]", spec(x)));
                                    let after = self.row(&rest[1..]);
                                    glue(&mut o, &after);
                                    return o;
                                }
                            }
                        }
                    }
                    let (mut open, mut end) = (1, None);
                    for (j, t) in rest.iter().enumerate() {
                        let s = match t {
                            T::Str(s) => s.trim(),
                            T::Call(_, a) => match a.first() {
                                Some(T::Str(s)) => s.trim(),
                                _ => "",
                            },
                            _ => "",
                        };
                        open += (s == "∫") as i32 - (s == "ⅆ") as i32;
                        if open == 0 {
                            end = Some(j);
                            break;
                        }
                    }
                    if let Some(j) = end.filter(|j| j + 1 < rest.len()) {
                        let body = self.row(&rest[..j]);
                        let x = self.text(rest[j + 1]);
                        glue(&mut o, &format!("Integrate[{}, {}]", if body.trim().is_empty() { "1" } else { body.trim() }, spec(x)));
                        let after = self.row(&rest[j + 2..]);
                        glue(&mut o, &after);
                        return o;
                    }
                } else if let [lo, hi] = &lims[..] {
                    if let Some((x, a)) = lo.split_once('=') {
                        let body = self.row(&v[k + 1..]);
                        glue(&mut o, &format!("{head}[{}, {{{}, {}, {}}}]", body.trim(), x.trim(), a.trim_start_matches('=').trim(), hi.trim()));
                        return o;
                    }
                }
            }
            let t = self.text(v[k]);
            glue(&mut o, &t);
            k += 1;
        }
        o
    }
    fn text(&mut self, t: &T) -> String {
        let (h, a) = match t {
            T::Str(s) => {
                // A quoted string inside a box keeps its own quotes
                return if s.starts_with('"') { s.clone() } else { token(s) };
            }
            T::Atom(s) => return s.clone(),
            T::List(v) => return v.iter().map(|x| self.text(x)).filter(|s| !s.trim().is_empty()).collect::<Vec<_>>().join("\n"),
            T::Call(h, a) => (h.as_str(), &a[..]),
            _ => return String::new(),
        };
        match (h, a) {
            ("RowBox", [T::List(v), ..]) => {
                let v: Vec<&T> = v.iter().collect();
                self.row(&v)
            }
            ("BoxData" | "StyleBox" | "TagBox" | "FormBox" | "InterpretationBox" | "FrameBox" | "PanelBox" | "AdjustmentBox" | "TooltipBox" | "ButtonBox" | "PaneBox" | "ItemBox" | "OutputFormData" | "Cell", [x, ..]) => self.text(x),
            ("SuperscriptBox", [x, y, ..]) => {
                let b = self.text(x);
                if let T::Str(p) = y {
                    let p = token(p);
                    if !p.trim().is_empty() && p.trim().chars().all(|c| c == '\'') {
                        return b + p.trim();
                    }
                }
                if let T::Call(h, a) = y {
                    // f with a small (3) is the third derivative, not a power
                    if h == "TagBox" && matches!(a.get(1), Some(T::Atom(d)) if d == "Derivative") {
                        let n = self.text(&a[0]);
                        let n = n.trim();
                        return format!("Derivative[{}][{b}]", n.strip_prefix('(').and_then(|n| n.strip_suffix(')')).unwrap_or(n));
                    }
                }
                if is_token(y, "ᵀ") {
                    return format!("Transpose[{b}]");
                }
                format!("{}^{}", atom(&b), atom(&self.text(y)))
            }
            ("FractionBox", [x, y, ..]) => format!("({}/{})", atom(&self.text(x)), atom(&self.text(y))),
            ("SqrtBox", [x, ..]) => format!("Sqrt[{}]", self.text(x)),
            ("RadicalBox", [x, n, ..]) => format!("{}^(1/{})", atom(&self.text(x)), atom(&self.text(n))),
            ("SubscriptBox", [x, y, ..]) => format!("Subscript[{}, {}]", self.text(x), self.text(y)),
            ("SubsuperscriptBox", [x, y, z, ..]) => format!("Subscript[{}, {}]^{}", self.text(x), self.text(y), atom(&self.text(z))),
            ("GridBox", [T::List(rows), ..]) => {
                let rows: Vec<String> = rows.iter().map(|r| match r {
                    T::List(v) => format!("{{{}}}", v.iter().map(|x| self.text(x)).collect::<Vec<_>>().join(", ")),
                    x => self.text(x),
                }).collect();
                format!("{{{}}}", rows.join(", "))
            }
            _ if h.starts_with("Graphics") || h.starts_with("Dynamic") || h == "RasterBox" => {
                self.pictures += 1;
                String::new()
            }
            ("TemplateBox", [T::List(v), T::Str(f), ..]) if TEMPLATES.contains(&f.as_str()) => format!("{f}[{}]", v.iter().map(|x| self.text(x)).collect::<Vec<_>>().join(", ")),
            _ => {
                if !self.boxes.iter().any(|b| b == h) {
                    self.boxes.push(h.into());
                }
                // An empty box: what is around it must not be run as if nothing were missing
                "□".into()
            }
        }
    }
    /// Prose with bold, italic and formulas kept.
    fn prose(&mut self, t: &T) -> String {
        match t {
            T::Str(s) => s.replace(['❲', '❳'], "|").replace(['⟬', '⟭'], "‖"),
            T::List(v) => v.iter().map(|x| self.prose(x)).collect(),
            T::Call(h, a) => match (h.as_str(), &a[..]) {
                ("TextData", [x, ..]) => self.prose(x),
                ("BoxData", [x, ..]) => format!("`{}`", self.text(x).trim()),
                ("Cell", [x, ..]) => self.prose(x),
                ("StyleBox", [x, o @ ..]) => {
                    let s = self.prose(x);
                    let has = |k: &str, v: &str| o.iter().any(|r| matches!(r, T::Rule(a, b) if matches!(&**a, T::Atom(n) if n == k) && matches!(&**b, T::Str(w) if w == v)));
                    let m = if has("FontWeight", "Bold") { "**" } else if has("FontSlant", "Italic") { "*" } else { "" };
                    let (l, r) = (s.len() - s.trim_start().len(), s.trim_end().len());
                    if m.is_empty() || s.trim().is_empty() { s } else { format!("{}{m}{}{m}{}", &s[..l], s.trim(), &s[r..]) }
                }
                ("ButtonBox" | "TagBox", [x, ..]) => self.prose(x),
                _ => self.text(t),
            },
            _ => String::new(),
        }
    }
}
fn level(style: &str) -> Option<u8> {
    Some(match style {
        "Title" => 1,
        "Subtitle" | "Chapter" | "Section" => 2,
        "Subsubtitle" | "Subchapter" | "Subsection" => 3,
        "Subsubsection" => 4,
        "Subsubsubsection" => 5,
        _ => return None,
    })
}
/// Read a Mathematica notebook. Returns what could not be carried over.
pub fn read_nb(src: &str) -> Result<(Notebook, Vec<String>), String> {
    let cs: Vec<char> = src.chars().collect();
    let mut r = Rd { s: &cs, i: 0, depth: 0 };
    r.ws();
    let T::Call(h, a) = r.expr()? else { return r.err("it does not start with Notebook[...]") };
    let (true, Some(T::List(cells))) = (h == "Notebook", a.first()) else { return r.err("it does not start with Notebook[{...}]") };
    let mut n = Notebook { mode: Mode::Sequential, ..Notebook::default() };
    let mut lost = Lost::default();
    let mut unread = 0;
    group(cells, &mut n, &mut lost);
    for c in n.cells.iter().filter(|c| c.kind == Kind::Code) {
        unread += code::statements(&c.source).is_err() as usize;
    }
    let mut notes = vec![];
    let s = |n: usize| if n == 1 { "" } else { "s" };
    if lost.pictures > 0 {
        notes.push(format!("{} picture{} or interactive panel{} left out; run the cells to draw them again", lost.pictures, s(lost.pictures), s(lost.pictures)));
    }
    if !lost.boxes.is_empty() {
        notes.push(format!("Some typesetting has no text form here; an empty box □ marks where it was: {}", lost.boxes.join(", ")));
    }
    if unread > 0 {
        notes.push(format!("{unread} code cell{} use{} notation that Quod can't read yet; the text is kept", s(unread), if unread == 1 { "s" } else { "" }));
    }
    Ok((n, notes))
}
fn group(cells: &[T], n: &mut Notebook, lost: &mut Lost) {
    for c in cells {
        let T::Call(h, a) = c else { continue };
        if h != "Cell" {
            continue;
        }
        if let Some(T::Call(g, v)) = a.first() {
            if g == "CellGroupData" {
                if let Some(T::List(v)) = v.first() {
                    group(v, n, lost);
                }
                continue;
            }
        }
        let Some(body) = a.first() else { continue };
        let style = a.get(1).and_then(|s| if let T::Str(s) = s { Some(s.as_str()) } else { None }).unwrap_or("Text");
        let label = a.iter().find_map(|r| match r {
            T::Rule(k, v) if matches!(&**k, T::Atom(k) if k == "CellLabel") => match &**v {
                T::Str(l) => l.split(['[', ']']).nth(1)?.parse::<u32>().ok(),
                _ => None,
            },
            _ => None,
        });
        match style {
            "Input" | "Code" | "InitializationCell" => {
                let before = lost.pictures;
                let mut t = lost.text(body);
                if lost.pictures > before && !t.trim().is_empty() {
                    t = format!("□ {t}"); // a picture was part of this formula
                }
                if !t.trim().is_empty() {
                    n.push(Kind::Code, tidy_code(&t)).label = label;
                }
            }
            "Output" => {
                let before = lost.pictures;
                let t = lost.text(body);
                let Some(c) = n.cells.last_mut().filter(|c| c.kind == Kind::Code) else { continue };
                if !t.trim().is_empty() && lost.pictures == before {
                    c.outputs.push(Output { result: Some(tidy_code(&t)), reason: "Computed by Mathematica and not checked by Quod. Run the cell to replace it".into(), ..Output::default() });
                }
            }
            "Print" | "Message" | "MSG" | "Echo" => {}
            _ => {
                let t = lost.prose(body);
                let t = t.trim_matches('\n');
                if t.trim().is_empty() {
                    continue;
                }
                match level(style) {
                    Some(l) => {
                        n.push(Kind::Heading(l), t.replace('\n', " "));
                    }
                    None => {
                        let t = if style.starts_with("Item") && !style.contains("Paragraph") { format!("- {t}") } else { t.to_string() };
                        match n.cells.last_mut() {
                            Some(p) if t.starts_with("- ") && p.kind == Kind::Text && p.source.starts_with("- ") => p.source = format!("{}\n{t}", p.source),
                            _ => {
                                n.push(Kind::Text, t);
                            }
                        }
                    }
                }
            }
        }
    }
}
fn tidy_code(t: &str) -> String {
    let v: Vec<&str> = t.split('\n').map(|l| l.trim_end()).collect();
    v.join("\n").trim().to_string()
}

/// Does this line end in an operator that wants something after it? The `&` of a function, `x++` and `x--` stand behind what they
/// belong to and want nothing.
fn goes_on(l: &str) -> bool {
    let l = l.trim_end();
    let function = l.ends_with('&') && !l.ends_with("&&");
    !function && !["++", "--"].iter().any(|o| l.ends_with(o)) && (l.ends_with([',', '+', '-', '*', '/', '^', '=', '&', '|', '<', '>', '@', '~', '(', '[', '{']) || l.ends_with("/;"))
}
/// Read a package or script. Special comments such as `(* ::Section:: *)` mark cells;
/// otherwise a blank line between complete statements starts a new one.
pub fn read_wl(src: &str) -> Result<(Notebook, Vec<String>), String> {
    let mut n = Notebook { mode: Mode::Sequential, ..Notebook::default() };
    let mut code: Vec<&str> = vec![];
    let ls: Vec<&str> = src.lines().map(|l| l.trim_end()).collect();
    let flush = |code: &mut Vec<&str>, n: &mut Notebook| {
        let t = code.join("\n").trim_matches('\n').to_string();
        code.clear();
        if t.trim().is_empty() {
            return;
        }
        let inner = t.trim().strip_prefix("(*").and_then(|x| x.strip_suffix("*)")).filter(|x| !x.contains("*)") && !x.contains("(*"));
        match inner {
            Some(c) => n.push(Kind::Text, c.trim()),
            None => n.push(Kind::Code, t),
        };
    };
    let mut k = 0;
    while k < ls.len() {
        let l = ls[k].trim();
        k += 1;
        if let Some(m) = l.strip_prefix("(* ::").and_then(|m| m.strip_suffix(":: *)")) {
            flush(&mut code, &mut n);
            let style = m.split("::").next().unwrap_or("");
            let mut body = vec![];
            if style != "Package" {
                while k < ls.len() && ls[k].starts_with("(*") && ls[k].ends_with("*)") && !ls[k].starts_with("(* ::") && ls[k].len() >= 4 {
                    body.push(&ls[k][2..ls[k].len() - 2]);
                    k += 1;
                }
            }
            let t = body.join("\n");
            if !t.trim().is_empty() {
                match (style, level(style)) {
                    (_, Some(l)) => n.push(Kind::Heading(l), t.trim()),
                    ("Input" | "Code", _) => n.push(Kind::Code, t),
                    _ => n.push(Kind::Text, t),
                };
            }
            continue;
        }
        if l.is_empty() && !code.is_empty() && code::bracket_error(&code.join("\n")).is_none() && !code.last().is_some_and(|l| goes_on(l)) {
            flush(&mut code, &mut n);
            continue;
        }
        code.push(ls[k - 1]);
    }
    flush(&mut code, &mut n);
    let bad = n.cells.iter().filter(|c| c.kind == Kind::Code && code::statements(&c.source).is_err()).count();
    let notes = if bad > 0 { vec![format!("{bad} code cell{} can't be read by Quod yet; the text is kept", if bad == 1 { "" } else { "s" })] } else { vec![] };
    Ok((n, notes))
}
/// Write a package that Mathematica opens as cells. Plain-English cells become comments.
pub fn write_wl(n: &Notebook) -> String {
    let mut o = String::from("(* ::Package:: *)\n");
    let comment = |t: &str| t.split('\n').map(|l| format!("(*{}*)\n", l.replace("*)", "* )").replace("(*", "( *"))).collect::<String>();
    if !n.title.is_empty() && !n.cells.iter().any(|c| c.kind == Kind::Heading(1)) {
        o.push_str(&format!("\n(* ::Title:: *)\n{}", comment(&n.title)));
    }
    for c in &n.cells {
        o.push('\n');
        match &c.kind {
            Kind::Heading(l) => {
                let s = ["Title", "Section", "Subsection", "Subsubsection", "Subsubsubsection", "Subsubsubsection"][(*l as usize).clamp(1, 6) - 1];
                o.push_str(&format!("(* ::{s}:: *)\n{}", comment(&c.source)));
            }
            Kind::Code => o.push_str(&format!("{}\n", c.source)),
            Kind::Slider => match code::slider(&c.source) {
                Ok(s) => o.push_str(&format!("{} = {}; (* {} *)\n", s.name, code::exact(&s.value), c.source.replace("*)", "* )"))),
                Err(_) => o.push_str(&comment(&c.source)),
            },
            _ => o.push_str(&format!("(* ::Text:: *)\n{}", comment(&c.source))),
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    fn one(boxes: &str) -> String {
        let (n, notes) = read_nb(&format!("(* Content-type: application/vnd.wolfram.mathematica *)\nNotebook[{{Cell[BoxData[{boxes}], \"Input\", CellLabel->\"In[3]:=\", CellChangeTimes->{{{{3.7*^9, 3.8*^9}}, 3.9`*^9}}]}}, WindowSize->{{808, 755}}, StyleDefinitions->\"Default.nb\"]")).unwrap();
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(n.cells[0].label, Some(3));
        n.cells[0].source.clone()
    }
    #[test]
    fn boxes_to_input() {
        for (b, t) in [
            (r#"RowBox[{RowBox[{"f", "[", "x_", "]"}], ":=", SuperscriptBox["x", "2"]}]"#, "f[x_]:=x^2"),
            (r#"RowBox[{"\[Integral]", RowBox[{RowBox[{SuperscriptBox["x", "2"], " ", RowBox[{"Sin", "[", "x", "]"}]}], RowBox[{"\[DifferentialD]", "x"}]}]}]"#, "Integrate[x^2 Sin[x], x]"),
            (r#"RowBox[{SubsuperscriptBox["\[Integral]", "0", "\[Infinity]"], RowBox[{SuperscriptBox["\[ExponentialE]", RowBox[{"-", SuperscriptBox["x", "2"]}]], RowBox[{"\[DifferentialD]", "x"}]}]}]"#, "Integrate[E^(-x^2), {x, 0, ∞}]"),
            (r#"RowBox[{UnderoverscriptBox["\[Sum]", RowBox[{"k", "=", "1"}], "n"], FractionBox["1", SuperscriptBox["k", "2"]]}]"#, "Sum[(1/(k^2)), {k, 1, n}]"),
            (r#"FractionBox[RowBox[{"a", "+", "b"}], SqrtBox["c"]]"#, "((a+b)/Sqrt[c])"),
            (r#"RowBox[{"(", GridBox[{{"1", "2"}, {"3", "4"}}], ")"}]"#, "({{1, 2}, {3, 4}})"),
            (r#"RowBox[{RowBox[{"(", RowBox[{"x", "+", "1"}], ")"}], "^", "3"}]"#, "(x+1)^3"),
            (r#"RowBox[{"2", "x", " ", RadicalBox["y", "3"]}]"#, "2 x y^(1/3)"),
            (r#"RowBox[{RowBox[{SuperscriptBox["y", "\[Prime]"], "[", "x", "]"}], "\[Equal]", RowBox[{"y", "[", "x", "]"}]}]"#, "y'[x]==y[x]"),
            (r#"RowBox[{"\[Integral]", FractionBox[RowBox[{"\[DifferentialD]", "x"}], "x"]}]"#, "Integrate[1/x, x]"),
            (r#"RowBox[{SubscriptBox["\[PartialD]", RowBox[{"{", RowBox[{"x", ",", "2"}], "}"}]], SuperscriptBox["x", "3"]}]"#, "D[x^3, {x,2}]"),
            (r#"RowBox[{SuperscriptBox["f", TagBox[RowBox[{"(", "3", ")"}], Derivative], MultilineFunction->None], "[", "x", "]"}]"#, "Derivative[3][f][x]"),
            (r#"RowBox[{SuperscriptBox["f", "\[Prime]\[Prime]", MultilineFunction->None], "[", "x", "]"}]"#, "f''[x]"),
            (r#"RowBox[{TemplateBox[{RowBox[{"x", "+", "1"}]}, "Abs"], "+", RowBox[{"\[LeftFloor]", "y", "\[RightFloor]"}], "+", TemplateBox[{"n", "k"}, "Binomial"]}]"#, "Abs[x+1]+Floor[y]+Binomial[n, k]"),
            (r#"RowBox[{"1.5`", "+", "2.5`20.", "+", "1.23`*^-5"}]"#, "1.5+N[25/10, 20]+1.23*^-5"),
            (r#"{RowBox[{RowBox[{"a", "=", "3"}], ";"}], "\[IndentingNewLine]", RowBox[{"a", "+", "\"\<text\>\""}]}"#, "a=3;\na+\"text\""),
            (r#"RowBox[{"Plot", "[", RowBox[{RowBox[{"Sin", "[", "x", "]"}], ",", RowBox[{"{", RowBox[{"x", ",", "0", ",", RowBox[{"2", "\[Pi]"}]}], "}"}]}], "]"}]"#, "Plot[Sin[x],{x,0,2 π}]"),
        ] {
            assert_eq!(one(b), t);
            assert!(code::statements(&one(b)).is_ok(), "{t}");
        }
    }
    /// What can't be carried over must not leave different mathematics behind.
    #[test]
    fn gaps_do_not_run() {
        for b in [r#"RowBox[{UnderscriptBox["\[Sum]", "k"], "k"}]"#, r#"RowBox[{"a", "+", TemplateBox[{"x"}, "Strange"]}]"#, r#"RowBox[{"a", "\[Cross]", "b"}]"#, r#"RowBox[{"f", "[", GraphicsBox[{}], "]"}]"#] {
            let (n, _) = read_nb(&format!("Notebook[{{Cell[BoxData[{b}], \"Input\"]}}]")).unwrap();
            assert!(code::statements(&n.cells[0].source).is_err(), "{}", n.cells[0].source);
        }
    }
    #[test]
    fn a_whole_notebook() {
        let src = include_str!("../tests/data/sample.nb");
        let (n, notes) = read_nb(src).unwrap();
        let kinds: Vec<&str> = n.cells.iter().map(|c| c.kind.name()).collect();
        assert_eq!(kinds, ["heading", "text", "heading", "code", "code", "text"]);
        assert_eq!(n.cells[0].source, "Projectile motion");
        assert_eq!(n.cells[1].source, "The height is `h==v t-((g t^2)/2)`, with **no drag**. See α.");
        assert_eq!(n.cells[3].outputs[0].result.as_deref(), Some("t v-((g t^2)/2)"));
        assert_eq!(n.cells[5].source, "- one\n- two");
        assert_eq!(notes.len(), 1); // the plot
        assert_eq!(n.mode, Mode::Sequential);
    }
    #[test]
    fn damaged_files_are_errors() {
        let src = include_str!("../tests/data/sample.nb");
        for k in (1..src.len()).step_by(37).filter(|k| src.is_char_boundary(*k)) {
            let _ = read_nb(&src[..k]);
        }
        for s in ["", "Notebook", "Notebook[]", "Notebook[{Cell[", "42", "Notebook[{\"\\[", "[[["] {
            assert!(read_nb(s).is_err(), "{s}");
        }
        assert!(read_nb(&"Cell[".repeat(100_000)).is_err());
    }
    #[test]
    fn packages() {
        let src = "(* ::Package:: *)\n\n(* ::Title:: *)\n(*My package*)\n\n(* ::Text:: *)\n(*Two*)\n(*lines*)\n\n(* ::Input:: *)\n(*f[2]*)\n\n(* a remark *)\n\nf[x_] := Module[{y},\n  y = x;\n\n  y^2]\n\ng = 1;\nh = 2\n";
        let (n, notes) = read_wl(src).unwrap();
        assert!(notes.is_empty());
        let v: Vec<(&str, &str)> = n.cells.iter().map(|c| (c.kind.name(), c.source.as_str())).collect();
        assert_eq!(v, [("heading", "My package"), ("text", "Two\nlines"), ("code", "f[2]"), ("text", "a remark"), ("code", "f[x_] := Module[{y},\n  y = x;\n\n  y^2]"), ("code", "g = 1;\nh = 2")]);
        // Writing and reading again keeps the cells
        let (m, _) = read_wl(&write_wl(&n)).unwrap();
        assert_eq!(m, n);
    }
    #[test]
    fn a_function_ends_its_cell() {
        let cells = |t: &str| read_wl(t).unwrap().0.cells.iter().map(|c| c.source.clone()).collect::<Vec<_>>();
        assert_eq!(cells("square = #^2 &\n\nsquare[3]\n"), ["square = #^2 &", "square[3]"]);
        assert_eq!(cells("n++\n\nn--\n\nn"), ["n++", "n--", "n"]);
        // These want something after them
        for t in ["a = b &&\n\nc", "a = b +\n\nc", "f /@\n\n{1, 2}", "f[x_] := x /;\n\nx > 0", "a ->\n\n3"] {
            assert_eq!(cells(t).len(), 1, "{t}");
        }
        let nb = "Notebook[{Cell[BoxData[RowBox[{\"f\", \"=\", RowBox[{SuperscriptBox[\"#\", \"2\"], \"&\"}]}]], \"Input\"], Cell[BoxData[RowBox[{\"f\", \"[\", \"3\", \"]\"}]], \"Input\"]}]";
        assert_eq!(read_nb(nb).unwrap().0.cells.len(), 2);
    }
}
