//! A line in the notation of a program, as a tree: calls with several values, rows in brackets, ranges with colons, conditions in
//! braces. Sentences are not read here: two words side by side end it, and nothing is said about the text.

/// What stands in a line. Brackets that were typed stay in the tree, so that [`T::text`] gives back what was typed.
#[derive(Clone, Debug, PartialEq)]
pub enum T {
    Num(String),
    Name(String),
    Text(String),
    /// `(a)` is a bracket, `(a, b)` a point or a group
    Group(Vec<T>),
    /// `[1, 2; 3, 4]`, and whether blanks stand between the values
    Rows(Vec<Vec<T>>, bool),
    Braces(Vec<T>),
    Call(String, Vec<T>),
    /// `f.diff(x)`, `a.T`
    Method(Box<T>, String, Option<Vec<T>>),
    /// `a[0]`, `a{2}`
    Index(Box<T>, Vec<T>),
    /// The sign as it was typed, with the blanks around it
    Two(String, Box<T>, Box<T>),
    Sign(String, Box<T>),
    Behind(Box<T>, String),
    /// `0 < x < 3`
    Chain(Vec<T>, Vec<String>),
    /// `a:b` and `a:step:b`, or `a..b`
    Range(Vec<T>, bool),
    /// `y = 2x {0 < x < 3}`
    Where(Box<T>, Vec<T>),
    Makes(Vec<String>, Box<T>),
    /// `i^2 for i in 1:5`
    Each(Box<T>, String, Box<T>),
    /// `:` alone
    All,
    /// `1:`, `:3` and `::-1` of Python: the first place, the one behind the last, the step
    Cut(Vec<Option<T>>),
}
/// A statement: what gets a name or is a function, and the rest.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Value(Vec<T>),
    Set(String, T),
    Function(String, Vec<String>, T),
}
#[derive(Clone, Debug, PartialEq)]
enum K { Num(String), Name(String), Text(String), Op(&'static str), Line }
#[derive(Clone, Debug)]
struct Tok { k: K, before: bool, after: bool }

const OPS: [&str; 57] = ["...", ".**", "**", ".*", "./", ".^", ".\\", ".'", "==", "!=", "~=", "<>", "<=", ">=", ":=", "->", "&&", "||", "..", "//", "<", ">", "=", "^", "*", "/", "\\", "+", "-", "(", ")", "[", "]", "{", "}", ",", ";", ":", "&", "|", "~", "!", "@", "%", "'", "$", "\u{2264}", "\u{2265}", "\u{2212}", "\u{b7}", "\u{d7}", "\u{f7}", "\u{2260}", "\u{2192}", ".(", ".", "?"];
/// Words that say a percentage is meant where a program would begin a comment.
const SHARE: &str = "of|off|discount|tax|taxes|vat|gst|per|pa|p|a|an|interest|increase|increased|decrease|decreased|more|less|tip|service|growth|yearly|annual|annually|monthly|weekly|daily|from|in|on|by|and|or|to|the|with|for|at|loss|profit|markup|margin|commission|fee|rate|compounded|compound|solution|alcohol|extra|reduction|rebate|surcharge|down|up|is|was|then|inflation|deposit|when|if|what|how|chance|probability|humidity|slope|grade";

/// The text without what stands behind a comment sign, and whether there was one. `x = 3 % three`, `x = 3 # three`.
pub fn bare(t: &str) -> (String, bool) {
    let mut cut = false;
    // /* as Maxima and C have it */
    let mut whole = t.to_string();
    while let Some((a, b)) = whole.find("/*").and_then(|a| Some((a, whole[a..].find("*/")? + a + 2))) { whole.replace_range(a..b, ""); cut = true }
    let t = &whole;
    let one = |l: &str, cut: &mut bool| -> String {
        let mut quote = None;
        for (k, c) in l.char_indices() {
            let before = l[..k].trim_end();
            match (quote, c) {
                (Some(q), _) => if c == q { quote = None },
                (None, '"') => quote = Some(c),
                (None, '\'') if !before.ends_with(|c: char| c.is_alphanumeric() || matches!(c, ')' | ']' | '}' | '\'')) => quote = Some(c),
                (None, '%' | '#') => {
                    let rest = l[k + 1..].trim();
                    let word: String = rest.chars().take_while(|c| c.is_alphabetic()).collect::<String>().to_lowercase();
                    let blank = l[..k].ends_with([' ', ';', '\t']) || k == 0;
                    // Behind a value with a name, or on a line that is a statement already
                    let named = before.ends_with(';') || before.is_empty() || before.split_once('=').is_some_and(|(n, v)| !v.trim().is_empty() && !v.starts_with('=') && n.trim().chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '(' | ')')) && !n.contains(' '.to_string().repeat(2).as_str()));
                    // Behind a whole call: abs(3 - 4i) % modulus
                    let call = before.ends_with([')', ']']) && before.find(['(', '[']).is_some_and(|k| before[..k].chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '.'))) && !rest.contains(char::is_numeric);
                    let named = named || call;
                    let says = word.chars().count() > 1 && !SHARE.split('|').any(|w| w == word) && !rest.contains(['=', '*', '/', '^']);
                    if blank && named && says { *cut = true; return before.to_string() }
                }
                _ => {}
            }
        }
        l.to_string()
    };
    let v: Vec<String> = t.lines().map(|l| one(l, &mut cut)).collect();
    (v.join("\n").trim().to_string(), cut)
}
fn lex(t: &str) -> Option<Vec<Tok>> {
    let c: Vec<char> = t.chars().collect();
    let (mut v, mut k): (Vec<Tok>, usize) = (vec![], 0);
    let blank = |k: usize| k >= c.len() || c[k] == ' ' || c[k] == '\t' || c[k] == '\n';
    while k < c.len() {
        let before = k == 0 || blank(k - 1);
        let x = c[k];
        let (kind, n) = if x == '\n' { (K::Line, k + 1) } else if x == ' ' || x == '\t' || x == '\r' { k += 1; continue } else if x.is_ascii_digit() || x == '.' && c.get(k + 1).is_some_and(char::is_ascii_digit) {
            let mut j = k;
            while c.get(j).is_some_and(char::is_ascii_digit) { j += 1 }
            // 2.*x is a sign of its own, and 0..1 a range
            if c.get(j) == Some(&'.') && !c.get(j + 1).is_some_and(|d| matches!(d, '*' | '/' | '^' | '\\' | '\'' | '.') || d.is_alphabetic()) { j += 1; while c.get(j).is_some_and(char::is_ascii_digit) { j += 1 } }
            if c.get(j).is_some_and(|e| matches!(e, 'e' | 'E')) {
                let s = j + 1 + c.get(j + 1).is_some_and(|s| matches!(s, '+' | '-')) as usize;
                if c.get(s).is_some_and(char::is_ascii_digit) { j = s; while c.get(j).is_some_and(char::is_ascii_digit) { j += 1 } }
            }
            (K::Num(c[k..j].iter().collect()), j)
        } else if x.is_alphabetic() || x == '_' || x == '%' && matches!(c.get(k + 1), Some('p' | 'e' | 'i')) && !c.get(k + 2 + (c.get(k + 1) == Some(&'p')) as usize).is_some_and(|d| d.is_alphanumeric()) && (c.get(k + 1) != Some(&'p') || c.get(k + 2) == Some(&'i')) {
            let mut j = k + 1;
            while c.get(j).is_some_and(|d| d.is_alphanumeric() || *d == '_') { j += 1 }
            (K::Name(c[k..j].iter().collect()), j)
        } else {
            let value = v.last().is_some_and(|t: &Tok| matches!(&t.k, K::Num(_) | K::Name(_) | K::Op(")" | "]" | "}" | "'" | ".'"))) && !before;
            if x == '"' || x == '\'' && !value {
                let j = (k + 1..c.len()).find(|j| c[*j] == x)?;
                (K::Text(c[k + 1..j].iter().collect()), j + 1)
            } else {
                let o = OPS.iter().find(|o| o.chars().enumerate().all(|(j, d)| c.get(k + j) == Some(&d)))?;
                let n = o.chars().count();
                match *o { ".(" => { v.push(Tok { k: K::Op("("), before: false, after: false }); k += 2; continue } o => (K::Op(match o { "\u{2264}" => "<=", "\u{2265}" => ">=", "\u{2212}" => "-", "\u{b7}" | "\u{d7}" => "*", "\u{f7}" => "/", "\u{2260}" => "!=", "\u{2192}" => "->", o => o }), k + n) }
            }
        };
        v.push(Tok { k: kind, before, after: blank(n) });
        k = n;
    }
    Some(v)
}
struct P { t: Vec<Tok>, k: usize, rows: bool, depth: usize }
type O<X> = Option<X>;
/// Functions that stand before their value without brackets: sin x.
const BARE: [&str; 9] = ["sin", "cos", "tan", "sqrt", "ln", "log", "exp", "abs", "sec"];
impl P {
    fn op(&self) -> &'static str { match self.t.get(self.k) { Some(Tok { k: K::Op(o), .. }) => o, _ => "" } }
    fn eat(&mut self, o: &str) -> bool { let y = self.op() == o; self.k += y as usize; y }
    fn need(&mut self, o: &str) -> O<()> { self.eat(o).then_some(()) }
    fn name(&self) -> &str { match self.t.get(self.k) { Some(Tok { k: K::Name(n), .. }) => n, _ => "" } }
    fn word(&mut self, w: &str) -> bool { let y = self.name() == w; self.k += y as usize; y }
    /// Is the sign here one between two values? In rows `[1 -2]` are two numbers and `[1 - 2]` is one.
    fn between(&self) -> bool { !self.rows || !self.t.get(self.k).is_some_and(|t| t.before && !t.after) }
    fn sign(&mut self, all: &[&str]) -> O<&'static str> {
        let o = self.op();
        if o.is_empty() || !all.contains(&o) || !self.between() { return None }
        self.k += 1;
        Some(o)
    }
    fn free<X>(&mut self, rows: bool, f: impl FnOnce(&mut P) -> O<X>) -> O<X> {
        self.depth += 1;
        if self.depth > 60 { return None }
        let old = std::mem::replace(&mut self.rows, rows);
        let r = f(self);
        self.rows = old;
        self.depth -= 1;
        r
    }
    fn expr(&mut self) -> O<T> {
        // lambda x: x^2, @(x) x^2, x -> x^2
        let k = self.k;
        let args = if self.word("lambda") { let v = self.names()?; self.need(":")?; Some(v) } else if self.op() == "@" && self.t.get(k + 1).is_some_and(|t| t.k == K::Op("(")) { self.k += 2; let v = self.names()?; self.need(")")?; Some(v) } else if matches!(self.t.get(k + 1), Some(t) if t.k == K::Op("->")) && !self.name().is_empty() && self.name().chars().count() == 1 { let v = vec![self.name().to_string()]; self.k += 2; Some(v) } else { None };
        if let Some(v) = args { return Some(T::Makes(v, Box::new(self.expr()?))) }
        if self.eat("@") { let n = self.name().to_string(); self.k += 1; return (!n.is_empty()).then(|| T::Makes(vec!["x".into()], Box::new(T::Call(n, vec![T::Name("x".into())])))) }
        let mut a = self.or()?;
        while self.op() == "{" && !self.rows {
            self.k += 1;
            let v = self.free(false, |p| p.list("}"))?;
            a = T::Where(Box::new(a), v);
        }
        if self.word("for") {
            let n = self.name().to_string();
            self.k += 1;
            if n.is_empty() || !self.word("in") { return None }
            let mut over = self.free(false, P::range)?;
            // for n in range(1, 8) if n % 2 == 1
            if self.word("if") { let c = self.free(false, P::or)?; over = T::Call(THOSE.into(), vec![T::Name(n.clone()), over, c]) }
            a = T::Each(Box::new(a), n, Box::new(over));
        }
        Some(a)
    }
    fn names(&mut self) -> O<Vec<String>> {
        let mut v = vec![];
        loop {
            let n = self.name().to_string();
            if n.is_empty() { return v.is_empty().then_some(v) }
            v.push(n);
            self.k += 1;
            if !self.eat(",") { return Some(v) }
        }
    }
    fn two(&mut self, all: &[&str], f: fn(&mut P) -> O<T>) -> O<T> {
        let mut a = f(self)?;
        while let Some(o) = self.sign(all) { let b = f(self)?; a = T::Two(o.into(), a.into(), b.into()) }
        Some(a)
    }
    fn or(&mut self) -> O<T> { self.two(&["|", "||"], P::and) }
    fn and(&mut self) -> O<T> { self.two(&["&", "&&"], P::chain) }
    fn chain(&mut self) -> O<T> {
        let mut v = vec![self.range()?];
        let mut o = vec![];
        while let Some(s) = self.sign(&["==", "=", "!=", "~=", "<>", "<=", ">=", "<", ">"]) { o.push(s.to_string()); v.push(self.range()?) }
        if o.is_empty() { v.pop() } else { Some(T::Chain(v, o)) }
    }
    fn range(&mut self) -> O<T> {
        let a = self.sum()?;
        if self.eat("..") { return Some(T::Range(vec![a, self.sum()?], true)) }
        // A colon behind a condition belongs to the piece, and one at the end is that of Maple
        let more = |p: &P| p.op() == ":" && p.k + 1 < p.t.len() && !matches!(p.t[p.k + 1].k, K::Line | K::Op("," | ")" | "]" | "}"));
        if !more(self) { return Some(a) }
        let mut v = vec![a];
        while more(self) && v.len() < 3 { self.k += 1; v.push(self.sum()?) }
        Some(T::Range(v, false))
    }
    fn sum(&mut self) -> O<T> { self.two(&["+", "-"], P::product) }
    fn product(&mut self) -> O<T> {
        let mut a = self.unary()?;
        loop {
            // `A . B` of Maxima and `A @ B` of Python are products of matrices
            let apart = self.t.get(self.k).is_some_and(|t| t.before && t.after);
            if let Some(o) = self.sign(if apart { &["*", "/", ".*", "./", "\\", ".\\", "//", "%", ".", "@"] } else { &["*", "/", ".*", "./", "\\", ".\\", "//", "%"] }) { let b = self.unary()?; a = T::Two(o.into(), a.into(), b.into()); continue }
            // 2x, 2(x + 1), (x + 1)(x - 2), x y: a product without a sign. Two words side by side are a sentence
            let Some(t) = self.t.get(self.k).filter(|t| !(self.rows && t.before)) else { break };
            let short = |t: &T| matches!(t, T::Num(_) | T::Group(_) | T::Call(..)) || matches!(t, T::Name(n) if n.chars().count() == 1) || matches!(t, T::Two(..) | T::Behind(..));
            let blank = t.before;
            let starts = match &t.k { K::Name(n) => short(&a) && (!blank || n.chars().count() == 1 || BARE.contains(&n.as_str()) || self.t.get(self.k + 1).is_some_and(|t| t.k == K::Op("(") && !t.before) || n == "pi") && !matches!(n.as_str(), "for" | "in" | "if"), K::Op("(") => short(&a), _ => false };
            if !starts { break }
            let b = self.power()?;
            a = T::Two(if blank { " " } else { "" }.into(), a.into(), b.into());
        }
        Some(a)
    }
    fn unary(&mut self) -> O<T> {
        for o in ["-", "+", "~", "!"] { if self.eat(o) { let a = if matches!(o, "~" | "!") { self.chain() } else { self.unary() }?; return Some(T::Sign(o.into(), a.into())) } }
        if self.word("not") { return Some(T::Sign("!".into(), self.chain()?.into())) }
        self.power()
    }
    fn power(&mut self) -> O<T> {
        let a = self.behind()?;
        if let Some(o) = self.sign(&["^", "**", ".^", ".**"]) {
            let b = if matches!(self.op(), "-" | "+") { let s = self.op(); self.k += 1; T::Sign(s.into(), self.power()?.into()) } else { self.power()? };
            return Some(T::Two(o.into(), a.into(), b.into()));
        }
        Some(a)
    }
    fn behind(&mut self) -> O<T> {
        let mut a = self.atom()?;
        loop {
            let Some(t) = self.t.get(self.k) else { break };
            let near = !t.before;
            match t.k {
                K::Op(o @ ("'" | ".'")) if near => { self.k += 1; a = T::Behind(a.into(), o.into()) }
                K::Op("!") if near => { self.k += 1; a = T::Behind(a.into(), "!".into()) }
                K::Op("[") if near && !self.rows => { self.k += 1; let v = self.free(false, |p| p.list("]"))?; a = T::Index(a.into(), v) }
                K::Op("{") if near && matches!(&a, T::Name(n) if n.chars().count() == 1 && n.starts_with(|c: char| c.is_uppercase())) => { self.k += 1; let v = self.free(false, |p| p.list("}"))?; a = T::Index(a.into(), v) }
                K::Op(".") if near => {
                    let n = match self.t.get(self.k + 1) { Some(Tok { k: K::Name(n), before: false, .. }) => n.clone(), _ => return None };
                    self.k += 2;
                    let args = if self.op() == "(" && self.t.get(self.k).is_some_and(|t| !t.before) { self.k += 1; Some(self.free(false, |p| p.list(")"))?) } else { None };
                    // np.mean is mean
                    a = match a { T::Name(m) if MODULES.contains(&m.as_str()) => match args { Some(v) => T::Call(if matches!(m.as_str(), "np" | "numpy") { format!("np.{n}") } else { n }, v), None => T::Name(n) }, a => T::Method(a.into(), n, args) };
                }
                K::Op("(") if near && matches!(a, T::Index(..) | T::Rows(..) | T::Group(_)) && !matches!(&a, T::Group(v) if v.len() == 1 && !matches!(v[0], T::Makes(..))) => { self.k += 1; let v = self.free(false, |p| p.list(")"))?; a = T::Index(a.into(), v) }
                _ => break,
            }
        }
        Some(a)
    }
    fn atom(&mut self) -> O<T> {
        let t = self.t.get(self.k)?.clone();
        self.k += 1;
        match t.k {
            K::Num(n) => Some(T::Num(n)),
            K::Text(s) => Some(T::Text(s)),
            K::Name(n) => {
                if self.op() == "(" && !self.t[self.k].before { self.k += 1; return Some(T::Call(n, self.free(false, |p| p.list(")"))?)) }
                let next = self.t.get(self.k).is_some_and(|t| t.before && matches!(t.k, K::Num(_) | K::Name(_)));
                if BARE.contains(&n.as_str()) && next && !self.rows { let a = self.power()?; return Some(T::Call(n, vec![a])) }
                Some(T::Name(n))
            }
            K::Op("(") => self.free(false, |p| p.list(")")).filter(|v| !v.is_empty()).map(T::Group),
            K::Op("{") => self.free(false, |p| p.list("}")).map(T::Braces),
            K::Op("[") => {
                let (mut rows, mut spaced) = (vec![vec![]], false);
                self.free(true, |p| loop {
                    while p.t.get(p.k).is_some_and(|t| t.k == K::Line) { p.k += 1; if !rows.last()?.is_empty() { rows.push(vec![]) } }
                    if p.eat("]") { break Some(()) }
                    if p.eat(";") { rows.push(vec![]); continue }
                    if rows.last()?.last().is_some() && !p.eat(",") { if !p.t.get(p.k)?.before { break None } spaced = true }
                    let a = p.expr()?;
                    rows.last_mut()?.push(a);
                })?;
                if rows.len() > 1 && rows.last().is_some_and(Vec::is_empty) { rows.pop(); }
                Some(T::Rows(rows, spaced))
            }
            K::Op(":") => { self.k -= 1; None }
            _ => None,
        }
    }
    /// Values between commas up to the bracket, and `x = 0..1` or `a: b` among them.
    fn list(&mut self, end: &str) -> O<Vec<T>> {
        let mut v = vec![];
        loop {
            while self.t.get(self.k).is_some_and(|t| t.k == K::Line) { self.k += 1 }
            if self.eat(end) { return Some(v) }
            if !v.is_empty() { self.need(",")?; while self.t.get(self.k).is_some_and(|t| t.k == K::Line) { self.k += 1 } }
            if self.op() == ":" && self.t.get(self.k + 1).is_some_and(|t| matches!(t.k, K::Op("," | ")"))) { self.k += 1; v.push(T::All); continue }
            if let Some(c) = self.cut(end) { v.push(c); continue }
            v.push(self.expr()?);
        }
    }
    /// A slice in which something is left out.
    fn cut(&mut self, end: &str) -> Option<T> {
        if end != "]" { return None }
        let (from, mut v) = (self.k, vec![None]);
        while !matches!(self.op(), "," | "]") {
            if self.eat(":") { v.push(None); continue }
            match self.sum() { Some(x) if v.last().is_some_and(Option::is_none) => *v.last_mut()? = Some(x), _ => { self.k = from; return None } }
        }
        // With both ends it is a range like any other
        if !matches!(v.len(), 2 | 3) || v.iter().all(Option::is_some) { self.k = from; return None }
        Some(T::Cut(v))
    }
}
/// The name of those values of a list for which a condition holds; nobody can type it.
pub const THOSE: &str = "\u{2016}those";
/// Powers that stand above the line: with a sign and brackets.
fn raised(t: &str) -> String {
    const UP: [char; 11] = ['\u{2070}', '\u{b9}', '\u{b2}', '\u{b3}', '\u{2074}', '\u{2075}', '\u{2076}', '\u{2077}', '\u{2078}', '\u{2079}', '\u{207b}'];
    let (mut o, mut on) = (String::new(), false);
    for c in t.chars() {
        match UP.iter().position(|u| *u == c) {
            Some(k) => { if !on { o += "^(" } on = true; if k == 10 { o.push('-') } else { o += &k.to_string() } }
            None => { if on { o.push(')') } on = false; o.push(c) }
        }
    }
    if on { o.push(')') }
    o
}
const MODULES: [&str; 11] = ["np", "numpy", "math", "Math", "sp", "sympy", "sym", "scipy", "statistics", "plt", "st"];

/// The statements of a text, if all of it is notation. Declarations such as `syms x` and `from sympy import *` say nothing and are
/// left out; the second value tells whether there were any.
pub fn read(t: &str) -> Option<(Vec<Line>, bool)> {
    if t.len() > 2000 { return None }
    let t = &raised(t);
    let mut declared = false;
    // One statement after the other: at a line end and a semicolon outside of brackets
    let (mut parts, mut depth, mut quote, mut from) = (vec![], 0i32, None, 0);
    for (k, c) in t.char_indices() {
        match (quote, c) {
            (Some(q), _) => if c == q { quote = None },
            (None, '"') => quote = Some(c),
            (None, '\'') if !t[..k].ends_with(|c: char| c.is_alphanumeric() || matches!(c, ')' | ']' | '}' | '\'' | '.')) => quote = Some(c),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth -= 1,
            (None, ';' | '\n') if depth == 0 => { parts.push(&t[from..k]); from = k + 1 }
            // f := x -> x^2: f(3), as Maple has it
            (None, ':') if depth == 0 && t[..k].contains(":=") && t[k..].starts_with(": ") => { parts.push(&t[from..k]); from = k + 1 }
            _ => {}
        }
    }
    if depth != 0 || quote.is_some() { return None }
    parts.push(&t[from..]);
    let mut out = vec![];
    for p in parts.into_iter().map(str::trim).filter(|p| !p.is_empty()) {
        let w: Vec<&str> = p.split_whitespace().collect();
        let says = matches!(w[0], "syms" | "import" | "from" | "clear" | "clc" | "close" | "format") && (w.len() > 1 || matches!(w[0], "clear" | "clc")) && !p.contains(" to ") && !(w[0] == "from" && !p.contains(" import ")) || ["symbols(", "Symbol(", "var('", "var(\""].iter().any(|s| p.contains(s)) && !p.contains(|c: char| matches!(c, '+' | '*' | '^')) || p.starts_with("with(");
        if says { declared = true; continue }
        out.push(line(p)?);
    }
    (!out.is_empty()).then_some((out, declared))
}
fn line(t: &str) -> Option<Line> {
    let p = P { t: lex(t)?, k: 0, rows: false, depth: 0 };
    let is = |k: usize, o: &str| matches!(p.t.get(k), Some(Tok { k: K::Op(x), .. }) if *x == o);
    let whole = |from: usize| -> Option<T> { let mut q = P { t: p.t[from..].to_vec(), k: 0, rows: false, depth: 0 }; let a = q.expr()?; (q.k == q.t.len()).then_some(a) };
    if let Some(Tok { k: K::Name(n), .. }) = p.t.first() {
        if is(1, "=") || is(1, ":=") { if let Some(v) = whole(2).filter(|v| !matches!(v, T::Chain(_, o) if o.iter().any(|o| o == "="))) { return Some(match v { T::Makes(a, b) => Line::Function(n.clone(), a, *b), v => Line::Set(n.clone(), v) }) } }
        // f(x) = ..., f(x, y) := ...
        if is(1, "(") {
            let close = (2..p.t.len()).find(|k| is(*k, ")"))?;
            let names: Vec<String> = p.t[2..close].iter().filter_map(|t| if let K::Name(n) = &t.k { Some(n.clone()) } else { None }).collect();
            if (is(close + 1, "=") || is(close + 1, ":=")) && close == 2 * names.len() + 1 && !names.is_empty() { if let Some(v) = whole(close + 2).filter(|v| !matches!(v, T::Chain(..))) { return Some(Line::Function(n.clone(), names, v)) } }
        }
    }
    let mut q = P { t: p.t, k: 0, rows: false, depth: 0 };
    let mut v = vec![q.expr()?];
    while q.eat(",") { v.push(q.expr()?) }
    (q.k == q.t.len()).then_some(Line::Value(v))
}
impl T {
    /// In school notation, as it was typed: `x**2` is `x^2`, and values that belong to single places lose their points.
    pub fn text(&self) -> String {
        let list = |v: &[T]| v.iter().map(T::text).collect::<Vec<_>>().join(", ");
        match self {
            T::Num(n) => n.clone(),
            T::Name(n) => match n.as_str() { "oo" | "inf" | "Inf" | "infinity" | "infty" => "Infinity".into(), "Pi" | "%pi" => "pi".into(), "%e" => "e".into(), "%i" => "i".into(), n => n.into() },
            T::Text(s) => format!("\"{s}\""),
            T::Group(v) => format!("({})", list(v)),
            T::Rows(r, _) if r.len() > 1 => format!("{{{}}}", r.iter().map(|r| format!("{{{}}}", list(r))).collect::<Vec<_>>().join(", ")),
            T::Rows(r, _) => format!("{{{}}}", list(&r[0])),
            T::Braces(v) => format!("{{{}}}", list(v)),
            T::Call(n, v) => format!("{n}({})", list(v)),
            T::Method(a, n, v) => format!("{}.{n}{}", a.text(), v.as_ref().map_or(String::new(), |v| format!("({})", list(v)))),
            T::Index(a, v) => format!("{}[{}]", a.text(), list(v)),
            T::Two(o, a, b) => { let o = match o.as_str() { "**" | ".^" | ".**" => "^", ".*" => "*", "./" => "/", o => o }; if matches!(o, "+" | "-" | "%" | "//" | "&" | "|" | "&&" | "||" | "\\" | "." | "@") { format!("{} {o} {}", a.text(), b.text()) } else { format!("{}{o}{}", a.text(), b.text()) } }
            T::Sign(o, a) => format!("{o}{}", a.text()),
            T::Behind(a, o) => format!("{}{o}", a.text()),
            T::Chain(v, o) => v.iter().zip(o.iter().map(String::as_str).chain([""])).map(|(a, o)| if o.is_empty() { a.text() } else { format!("{} {} ", a.text(), match o { "==" => "=", "~=" | "<>" => "!=", o => o }) }).collect(),
            T::Range(v, dots) => v.iter().map(T::text).collect::<Vec<_>>().join(if *dots { ".." } else { ":" }),
            T::Where(a, v) => format!("{} {{{}}}", a.text(), list(v)),
            T::Makes(a, b) => format!("{} -> {}", a.join(", "), b.text()),
            T::Each(a, n, l) => format!("{} for {n} in {}", a.text(), l.text()),
            T::All => ":".into(),
            T::Cut(v) => v.iter().map(|p| p.as_ref().map_or(String::new(), T::text)).collect::<Vec<_>>().join(":"),
        }
    }
    pub fn below(&self) -> Vec<&T> {
        match self {
            T::Num(_) | T::Name(_) | T::Text(_) | T::All => vec![],
            T::Group(v) | T::Braces(v) | T::Call(_, v) | T::Chain(v, _) | T::Range(v, _) => v.iter().collect(),
            T::Rows(r, _) => r.iter().flatten().collect(),
            T::Cut(v) => v.iter().flatten().collect(),
            T::Method(a, _, v) => std::iter::once(&**a).chain(v.iter().flatten()).collect(),
            T::Index(a, v) | T::Where(a, v) => std::iter::once(&**a).chain(v).collect(),
            T::Two(_, a, b) | T::Each(a, _, b) => vec![a, b],
            T::Sign(_, a) | T::Behind(a, _) | T::Makes(_, a) => vec![a],
        }
    }
    pub fn any(&self, f: &dyn Fn(&T) -> bool) -> bool { f(self) || self.below().into_iter().any(|t| t.any(f)) }
}
