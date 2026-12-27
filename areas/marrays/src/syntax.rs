//! The notation: a program as lines of statements. Every statement knows its line, so that whatever stops can say where.

#[derive(Clone, Debug, PartialEq)]
pub enum E {
    Num(f64),
    /// `'text'` and `"text"`
    Text(String, bool),
    Name(String),
    /// `:` alone in brackets
    All,
    /// `end` in brackets
    End,
    Range(Box<E>, Option<Box<E>>, Box<E>),
    Bin(&'static str, Box<E>, Box<E>),
    Un(&'static str, Box<E>),
    /// `'` and `.'`
    Turn(Box<E>),
    /// `f(1, 2)` and `a(3)` look the same; names decide when it runs.
    Call(Box<E>, Vec<E>),
    /// `c{2}`
    Inside(Box<E>, Vec<E>),
    Field(Box<E>, String),
    /// `s.(name)`
    Named(Box<E>, Box<E>),
    Matrix(Vec<Vec<E>>),
    Cells(Vec<Vec<E>>),
    /// `@(x) x + 1`
    Lambda(Vec<String>, Box<E>),
    /// `@sin`
    Handle(String),
}
#[derive(Clone, Debug, PartialEq)]
pub enum S {
    /// The value, and whether it is shown.
    Expr(E, bool),
    Set(Vec<Option<E>>, E, bool),
    /// `hold on`, `close all`: words without brackets.
    Command(String, Vec<String>),
    If(Vec<(E, Vec<Line>)>, Vec<Line>),
    For(E, E, Vec<Line>),
    While(E, Vec<Line>),
    /// `do ... until c`, which only Octave has.
    Until(Vec<Line>, E),
    Switch(E, Vec<(E, Vec<Line>)>, Vec<Line>),
    Try(Vec<Line>, Option<String>, Vec<Line>),
    Break,
    Continue,
    Return,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub at: usize,
    pub what: S,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Fun {
    pub name: String,
    pub takes: Vec<String>,
    pub gives: Vec<String>,
    pub body: Vec<Line>,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Program {
    pub main: Vec<Line>,
    pub funs: Vec<Fun>,
}
/// A line and what is wrong there.
#[derive(Clone, Debug, PartialEq)]
pub struct Bad(pub usize, pub String);

#[derive(Clone, Debug, PartialEq)]
enum T {
    Num(f64),
    Text(String, bool),
    Name(String),
    Op(&'static str),
    /// A line break outside brackets, or `;` or `,` between statements, are `Op`. This is the line break.
    Break,
}
/// A token, its line, whether a space stands before and behind it.
struct Tok {
    t: T,
    at: usize,
    before: bool,
    after: bool,
}
const OPS: [&str; 39] = [".*", "./", ".\\", ".^", ".'", "==", "~=", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-=", "*=", "/=", "+", "-", "*", "/", "\\", "^", "=", "<", ">", "&", "|", "~", "!", "(", ")", "[", "]", "{", "}", ",", ";"];
const KEYS: [&str; 22] = ["do", "until", "if", "elseif", "else", "end", "for", "while", "switch", "case", "otherwise", "try", "catch", "break", "continue", "return", "function", "global", "persistent", "parfor", "classdef", "endfunction"];
/// Commands with words behind them.
const COMMANDS: [&str; 15] = ["title", "xlabel", "ylabel", "legend", "hold", "close", "clear", "clc", "format", "grid", "figure", "axis", "clf", "more", "warning"];

fn lex(t: &str) -> Result<Vec<Tok>, Bad> {
    let mut v: Vec<Tok> = vec![];
    let (mut line, mut block) = (0usize, 0usize);
    // The brackets that are open, to know what a space and a quote mean
    let mut open: Vec<char> = vec![];
    for raw in t.lines() {
        line += 1;
        let s: Vec<char> = raw.chars().collect();
        let bare = raw.trim();
        if matches!(bare, "%{" | "#{") { block += 1; continue }
        if block > 0 { if matches!(bare, "%}" | "#}") { block -= 1 } continue }
        let (mut k, mut space, mut joined) = (0, true, false);
        while k < s.len() {
            let c = s[k];
            if c.is_whitespace() { space = true; if let Some(l) = v.last_mut() { l.after = true } k += 1; continue }
            if c == '%' || c == '#' { break }
            if s[k..].starts_with(&['.', '.', '.']) { joined = true; break }
            let start = k;
            let tight = !space && v.last().is_some_and(|l| l.at == line && match &l.t { T::Num(_) | T::Name(_) | T::Text(..) => true, T::Op(o) => matches!(*o, ")" | "]" | "}" | "'" | ".'"), T::Break => false });
            let t = if c.is_ascii_digit() || c == '.' && s.get(k + 1).is_some_and(char::is_ascii_digit) {
                while k < s.len() && s[k].is_ascii_digit() { k += 1 }
                if k < s.len() && s[k] == '.' && !matches!(s.get(k + 1), Some('*' | '/' | '^' | '\\' | '\'')) { k += 1; while k < s.len() && s[k].is_ascii_digit() { k += 1 } }
                if matches!(s.get(k), Some('e' | 'E' | 'd' | 'D')) {
                    let j = k + 1 + matches!(s.get(k + 1), Some('+' | '-')) as usize;
                    if s.get(j).is_some_and(char::is_ascii_digit) { k = j; while k < s.len() && s[k].is_ascii_digit() { k += 1 } }
                }
                let n: String = s[start..k].iter().collect::<String>().replace(['d', 'D'], "e");
                if matches!(s.get(k), Some('i' | 'j')) && !s.get(k + 1).is_some_and(|c| c.is_alphanumeric()) { return Err(Bad(line, format!("Complex numbers such as {n}i are not here yet"))) }
                if s.get(k).is_some_and(|c| c.is_alphabetic() || *c == '_') { return Err(Bad(line, format!("{n} and a letter behind it: is a * missing?"))) }
                T::Num(n.parse().map_err(|_| Bad(line, format!("{n} is no number")))?)
            } else if c.is_alphabetic() || c == '_' {
                while k < s.len() && (s[k].is_alphanumeric() || s[k] == '_') { k += 1 }
                let n: String = s[start..k].iter().collect();
                // hold on, close all: words up to the end of the statement
                let mut j = k;
                while s.get(j).is_some_and(|c| c.is_whitespace()) { j += 1 }
                if open.is_empty() && COMMANDS.contains(&&n[..]) && v.last().is_none_or(|l| matches!(l.t, T::Break | T::Op(";" | ","))) && s.get(j).is_some_and(|c| c.is_alphabetic() || *c == '\'') {
                    v.push(Tok { t: T::Name(n), at: line, before: space, after: true });
                    let stop = (j..s.len()).find(|k| matches!(s[*k], ';' | ',' | '%')).unwrap_or(s.len());
                    v.extend(s[j..stop].split(|c| c.is_whitespace()).filter(|w| !w.is_empty()).map(|w| Tok { t: T::Text(w.iter().filter(|c| **c != '\'').collect(), false), at: line, before: true, after: true }));
                    k = stop;
                    continue;
                }
                // Octave says what each end closes
                T::Name(if matches!(&n[..], "endif" | "endwhile" | "endfor" | "endswitch" | "end_try_catch") { "end".into() } else { n })
            } else if c == '\'' && tight {
                k += 1;
                T::Op("'")
            } else if c == '\'' || c == '"' {
                let mut w = String::new();
                k += 1;
                loop {
                    match s.get(k) {
                        Some(x) if *x == c => { k += 1; if s.get(k) == Some(&c) { w.push(c); k += 1 } else { break } }
                        Some(x) => { w.push(*x); k += 1 }
                        None => return Err(Bad(line, "A text begins here and does not end in the same line".into())),
                    }
                }
                T::Text(w, c == '"')
            } else if c == '@' || c == ':' || c == '.' {
                k += 1;
                match c { '@' => T::Op("@"), ':' => T::Op(":"), _ => match OPS.iter().find(|o| { let o: Vec<char> = o.chars().collect(); s[start..].starts_with(&o) }) { Some(o) => { k = start + o.len(); T::Op(o) } None => T::Op(".") } }
            } else {
                match OPS.iter().find(|o| { let o: Vec<char> = o.chars().collect(); s[start..].starts_with(&o) }) {
                    Some(o) => { k += o.len(); T::Op(o) }
                    None => return Err(Bad(line, format!("The sign {c} has no meaning here"))),
                }
            };
            match t {
                T::Op("(") => open.push('('),
                T::Op("[") => open.push('['),
                T::Op("{") => open.push('{'),
                T::Op(")" | "]" | "}") => { open.pop(); }
                _ => {}
            }
            v.push(Tok { t, at: line, before: space, after: false });
            space = false;
        }
        if let Some(l) = v.last_mut() { l.after = true }
        // Inside brackets a new line begins a new row
        if !joined { v.push(Tok { t: if matches!(open.last(), Some('[' | '{')) { T::Op(";") } else { T::Break }, at: line, before: false, after: false }) }
    }
    if block > 0 { return Err(Bad(line, "A comment begins with %{ and does not end".into())) }
    Ok(v)
}

struct P {
    v: Vec<Tok>,
    k: usize,
    /// Inside `[ ]` and `{ }` a space separates.
    spaces: bool,
    /// `end` is a number inside the brackets of an index.
    index: usize,
    deep: usize,
}
const DEEP: usize = 60;
type Q<X> = Result<X, Bad>;

pub fn program(t: &str) -> Q<Program> {
    if t.len() > 200_000 { return Err(Bad(1, "The program is longer than 200,000 letters".into())) }
    let mut p = P { v: lex(t)?, k: 0, spaces: false, index: 0, deep: 0 };
    let mut out = Program::default();
    loop {
        p.breaks();
        if p.k >= p.v.len() { return Ok(out) }
        if p.word("function") { let f = p.function()?; if out.funs.iter().any(|g| g.name == f.name) { return p.bad(&format!("The function {} is there twice", f.name)) } out.funs.push(f) } else { let l = p.statement()?; out.main.push(l) }
    }
}
impl P {
    fn line(&self) -> usize { self.v.get(self.k).or(self.v.last()).map_or(1, |t| t.at) }
    fn bad<X>(&self, s: &str) -> Q<X> { Err(Bad(self.line(), s.into())) }
    fn see(&self) -> Option<&T> { self.v.get(self.k).map(|t| &t.t) }
    fn op(&self) -> &'static str { if let Some(T::Op(o)) = self.see() { o } else { "" } }
    fn word(&self, w: &str) -> bool { matches!(self.see(), Some(T::Name(n)) if n == w) }
    fn take(&mut self, o: &str) -> bool { let yes = self.op() == o; self.k += yes as usize; yes }
    fn want(&mut self, o: &str) -> Q<()> { if self.take(o) { Ok(()) } else { self.bad(&format!("A {o} is missing before {}", self.shown())) } }
    fn shown(&self) -> String {
        match self.see() { None | Some(T::Break) => "the end of the line".into(), Some(T::Num(x)) => format!("{x}"), Some(T::Text(t, _)) => format!("'{t}'"), Some(T::Name(n)) => n.clone(), Some(T::Op(o)) => o.to_string() }
    }
    fn breaks(&mut self) { while matches!(self.see(), Some(T::Break | T::Op(";" | ","))) { self.k += 1 } }
    fn name(&mut self) -> Q<String> {
        match self.see() { Some(T::Name(n)) if !KEYS.contains(&&n[..]) => { let n = n.clone(); self.k += 1; Ok(n) } _ => self.bad(&format!("A name is missing before {}", self.shown())) }
    }
    fn names(&mut self, end: &str) -> Q<Vec<String>> {
        let mut v = vec![];
        while !self.take(end) {
            if !v.is_empty() { self.take(","); }
            // ~ stands for a value that nobody needs
            if self.take("~") { v.push("~".into()) } else { v.push(self.name()?) }
        }
        Ok(v)
    }
    fn function(&mut self) -> Q<Fun> {
        self.k += 1;
        let mut gives = vec![];
        if self.take("[") { gives = self.names("]")?; self.want("=")? } else if matches!(self.v.get(self.k + 1).map(|t| &t.t), Some(T::Op("="))) { gives = vec![self.name()?]; self.k += 1 }
        let name = self.name()?;
        let takes = if self.take("(") { self.names(")")? } else { vec![] };
        let mut body = vec![];
        loop {
            self.breaks();
            if self.word("end") || self.word("endfunction") { self.k += 1; break }
            // A file of functions may leave out the last end
            if self.k >= self.v.len() || self.word("function") { break }
            body.push(self.statement()?);
        }
        Ok(Fun { name, takes, gives, body })
    }
    /// Statements up to one of these words, which stays.
    fn block(&mut self, ends: &[&str]) -> Q<Vec<Line>> {
        self.deep += 1;
        if self.deep > DEEP { return self.bad("Too many things inside one another") }
        let start = self.line();
        let mut v = vec![];
        loop {
            self.breaks();
            if self.k >= self.v.len() { return Err(Bad(start, "This block has no end".into())) }
            if ends.iter().any(|e| self.word(e)) { self.deep -= 1; return Ok(v) }
            v.push(self.statement()?);
        }
    }
    /// The end of a statement, and whether its value is shown.
    fn shows(&mut self) -> Q<bool> {
        if self.k >= self.v.len() || matches!(self.see(), Some(T::Break)) { self.k += 1; return Ok(true) }
        if self.take(";") { return Ok(false) }
        if self.take(",") { return Ok(true) }
        self.bad(&format!("{} does not belong here", self.shown()))
    }
    fn statement(&mut self) -> Q<Line> {
        let at = self.line();
        let key = if let Some(T::Name(n)) = self.see() { n.clone() } else { String::new() };
        let what = match &key[..] {
            "if" => {
                let (mut arms, mut other) = (vec![], vec![]);
                loop {
                    self.k += 1;
                    let c = self.expr()?;
                    arms.push((c, self.block(&["elseif", "else", "end"])?));
                    if self.word("elseif") { continue }
                    if self.word("else") { self.k += 1; other = self.block(&["end"])? }
                    self.k += 1;
                    break S::If(arms, other);
                }
            }
            "for" | "parfor" => {
                self.k += 1;
                let bracket = self.op() == "(" && { // for (k = 1:3)
                    let mut d = 0; let mut j = self.k; let mut set = false;
                    while let Some(t) = self.v.get(j) { match t.t { T::Op("(") => d += 1, T::Op(")") => { d -= 1; if d == 0 { break } } T::Op("=") if d == 1 => set = true, T::Break => break, _ => {} } j += 1 }
                    set
                };
                if bracket { self.k += 1 }
                let n = E::Name(self.name()?);
                self.want("=")?;
                let v = self.expr()?;
                if bracket { self.want(")")? }
                let b = self.block(&["end"])?;
                self.k += 1;
                S::For(n, v, b)
            }
            "while" => { self.k += 1; let c = self.expr()?; let b = self.block(&["end"])?; self.k += 1; S::While(c, b) }
            "do" => { self.k += 1; let b = self.block(&["until"])?; self.k += 1; S::Until(b, self.expr()?) }
            "switch" => {
                self.k += 1;
                let x = self.expr()?;
                self.breaks();
                let (mut arms, mut other) = (vec![], vec![]);
                while self.word("case") { self.k += 1; let c = self.expr()?; arms.push((c, self.block(&["case", "otherwise", "end"])?)) }
                if self.word("otherwise") { self.k += 1; other = self.block(&["end"])? }
                if !self.word("end") { return self.bad("A switch has only case, otherwise and end") }
                self.k += 1;
                S::Switch(x, arms, other)
            }
            "try" => {
                self.k += 1;
                let a = self.block(&["catch", "end"])?;
                let (mut n, mut b) = (None, vec![]);
                if self.word("catch") {
                    let l = self.line();
                    self.k += 1;
                    if self.line() == l && matches!(self.see(), Some(T::Name(_))) { n = Some(self.name()?) }
                    b = self.block(&["end"])?;
                }
                self.k += 1;
                S::Try(a, n, b)
            }
            "break" => { self.k += 1; S::Break }
            "continue" => { self.k += 1; S::Continue }
            "return" => { self.k += 1; S::Return }
            "global" | "persistent" | "classdef" => return self.bad(&format!("{key} is not here yet")),
            "function" => return self.bad("A function cannot stand inside something else"),
            "end" => return self.bad("This end closes nothing"),
            "else" | "elseif" | "case" | "otherwise" | "catch" | "until" => return self.bad(&format!("{key} without its beginning")),
            c if COMMANDS.contains(&c) && !matches!(self.v.get(self.k + 1).map(|t| &t.t), Some(T::Op("(" | "="))) => {
                self.k += 1;
                let mut w = vec![];
                while let Some(T::Text(t, _)) = self.see() { w.push(t.clone()); self.k += 1 }
                S::Command(key, w)
            }
            _ => return self.simple().map(|what| Line { at, what }),
        };
        Ok(Line { at, what })
    }
    /// A value, or something that gets one.
    fn simple(&mut self) -> Q<S> {
        // [a, b] = f(x): look whether = follows the bracket
        if self.op() == "[" {
            let (mut d, mut j) = (0, self.k);
            while let Some(t) = self.v.get(j) { match t.t { T::Op("[" | "(" | "{") => d += 1, T::Op("]" | ")" | "}") => { d -= 1; if d == 0 { break } } T::Break => break, _ => {} } j += 1 }
            if matches!(self.v.get(j + 1).map(|t| &t.t), Some(T::Op("="))) {
                self.k += 1;
                let mut to = vec![];
                while !self.take("]") {
                    if !to.is_empty() { self.take(","); }
                    if self.take("~") || self.take("!") { to.push(None) } else { self.spaces = true; let e = self.postfix(); self.spaces = false; to.push(Some(e?)) }
                }
                self.want("=")?;
                let v = self.expr()?;
                return Ok(S::Set(to, v, self.shows()?));
            }
        }
        let e = self.expr()?;
        let more = self.op();
        if let Some(o) = [("+=", "+"), ("-=", "-"), ("*=", "*"), ("/=", "/")].iter().find(|o| o.0 == more) {
            self.k += 1;
            let r = self.expr()?;
            return Ok(S::Set(vec![Some(e.clone())], E::Bin(o.1, Box::new(e), Box::new(r)), self.shows()?));
        }
        if matches!(more, "++" | "--") {
            self.k += 1;
            return Ok(S::Set(vec![Some(e.clone())], E::Bin(if more == "++" { "+" } else { "-" }, Box::new(e), Box::new(E::Num(1.0))), self.shows()?));
        }
        if self.take("=") {
            if !matches!(e, E::Name(_) | E::Call(..) | E::Inside(..) | E::Field(..) | E::Named(..)) { return self.bad("Only a name or a part of it can get a value") }
            let v = self.expr()?;
            if self.op() == "=" { return self.bad("One = in a line; == compares") }
            return Ok(S::Set(vec![Some(e)], v, self.shows()?));
        }
        Ok(S::Expr(e, self.shows()?))
    }
    pub fn expr(&mut self) -> Q<E> {
        self.deep += 1;
        if self.deep > DEEP { return self.bad("Too many things inside one another") }
        let e = self.level(0);
        self.deep -= 1;
        e
    }
    /// In `[1 -2]` the minus belongs to the 2: a space before it and none behind.
    fn splits(&self) -> bool {
        self.spaces && self.v.get(self.k).is_some_and(|t| t.before && !t.after && matches!(t.t, T::Op("+" | "-")))
    }
    fn level(&mut self, n: usize) -> Q<E> {
        const LEVELS: [&[&str]; 9] = [&["||"], &["&&"], &["|"], &["&"], &["==", "~=", "!=", "<=", ">=", "<", ">"], &[":"], &["+", "-"], &["*", "/", "\\", ".*", "./", ".\\"], &[]];
        if n == 8 { return self.unary() }
        let mut a = self.level(n + 1)?;
        if n == 5 {
            // a:b and a:step:b
            if self.op() != ":" || self.ranged() { return Ok(a) }
            self.k += 1;
            let b = self.level(6)?;
            if self.op() != ":" || self.ranged() { return Ok(E::Range(Box::new(a), None, Box::new(b))) }
            self.k += 1;
            let c = self.level(6)?;
            return Ok(E::Range(Box::new(a), Some(Box::new(b)), Box::new(c)));
        }
        while let Some(o) = LEVELS[n].iter().find(|o| **o == self.op()).filter(|_| !self.splits()) {
            self.k += 1;
            let b = self.level(n + 1)?;
            a = E::Bin(if *o == "!=" { "~=" } else { o }, Box::new(a), Box::new(b));
        }
        Ok(a)
    }
    /// A : before a closing bracket or comma is no range.
    fn ranged(&self) -> bool { matches!(self.v.get(self.k + 1).map(|t| &t.t), None | Some(T::Break | T::Op(")" | "," | "]"))) }
    fn unary(&mut self) -> Q<E> {
        let o = match self.op() { "-" => "-", "+" => "+", "~" | "!" => "~", "++" => "+", "--" => { self.k += 1; return self.unary() } _ => return self.power() };
        self.k += 1;
        self.deep += 1;
        if self.deep > DEEP { return self.bad("Too many things inside one another") }
        let e = self.unary()?;
        self.deep -= 1;
        Ok(E::Un(o, Box::new(e)))
    }
    fn power(&mut self) -> Q<E> {
        let mut a = self.postfix()?;
        while matches!(self.op(), "^" | ".^") {
            let o = if self.op() == "^" { "^" } else { ".^" };
            self.k += 1;
            // 2^-1: signs bind to the exponent
            let mut signs = vec![];
            while let Some(s) = ["-", "+", "~"].into_iter().find(|s| *s == self.op()) { signs.push(s); self.k += 1 }
            let mut b = self.postfix()?;
            for s in signs.into_iter().rev() { b = E::Un(s, Box::new(b)) }
            a = E::Bin(o, Box::new(a), Box::new(b));
        }
        Ok(a)
    }
    fn postfix(&mut self) -> Q<E> {
        let mut e = self.atom()?;
        let bare = matches!(e, E::Name(_) | E::Inside(..) | E::Call(..) | E::Field(..) | E::Named(..));
        let mut bare = bare;
        loop {
            // In a matrix [a (1)] is two things
            let apart = self.spaces && self.v.get(self.k).is_some_and(|t| t.before);
            match self.op() {
                "(" if !apart && bare => { self.k += 1; let a = self.arguments(")")?; e = E::Call(Box::new(e), a) }
                "{" if !apart && bare => { self.k += 1; let a = self.arguments("}")?; e = E::Inside(Box::new(e), a) }
                "." if !apart && bare => {
                    self.k += 1;
                    if self.take("(") { let was = std::mem::replace(&mut self.spaces, false); let n = self.expr()?; self.spaces = was; self.want(")")?; e = E::Named(Box::new(e), Box::new(n)) } else { let n = match self.see() { Some(T::Name(n)) => n.clone(), _ => return self.bad("A name is missing behind the point") }; self.k += 1; e = E::Field(Box::new(e), n) }
                }
                "'" | ".'" => { self.k += 1; e = E::Turn(Box::new(e)); bare = false }
                "(" if !apart && matches!(e, E::Matrix(_)) => { self.k += 1; let a = self.arguments(")")?; e = E::Call(Box::new(e), a) }
                "(" if !apart => return self.bad("Brackets behind brackets have no meaning: give the first value a name"),
                _ => return Ok(e),
            }
        }
    }
    fn arguments(&mut self, end: &str) -> Q<Vec<E>> {
        let was = std::mem::replace(&mut self.spaces, false);
        self.index += 1;
        let mut v = vec![];
        loop {
            while matches!(self.see(), Some(T::Break)) { self.k += 1 }
            if self.take(end) { break }
            if !v.is_empty() { self.want(",")?; while matches!(self.see(), Some(T::Break)) { self.k += 1 } }
            if self.op() == ":" && self.ranged() || end == "}" && self.op() == ":" { self.k += 1; v.push(E::All) } else { v.push(self.expr()?) }
        }
        self.index -= 1;
        self.spaces = was;
        Ok(v)
    }
    fn rows(&mut self, end: &str) -> Q<Vec<Vec<E>>> {
        let was = std::mem::replace(&mut self.spaces, true);
        let (mut rows, mut row) = (vec![], vec![]);
        loop {
            if self.k >= self.v.len() { return self.bad(&format!("A {end} is missing")) }
            if self.take(end) { break }
            if self.take(";") { if !row.is_empty() { rows.push(std::mem::take(&mut row)) } continue }
            if self.take(",") { continue }
            if matches!(self.see(), Some(T::Break)) { self.k += 1; continue }
            row.push(self.expr()?);
        }
        if !row.is_empty() { rows.push(row) }
        self.spaces = was;
        Ok(rows)
    }
    fn atom(&mut self) -> Q<E> {
        let e = match self.see() {
            Some(T::Num(x)) => E::Num(*x),
            Some(T::Text(t, two)) => E::Text(t.clone(), *two),
            Some(T::Name(n)) if n == "end" => if self.index > 0 { E::End } else { return self.bad("end stands here for nothing") },
            Some(T::Name(n)) if KEYS.contains(&&n[..]) => return self.bad(&format!("{n} does not belong here")),
            Some(T::Name(n)) => E::Name(n.clone()),
            Some(T::Op("(")) => {
                self.k += 1;
                let was = std::mem::replace(&mut self.spaces, false);
                let e = self.expr()?;
                self.spaces = was;
                self.want(")")?;
                return Ok(e);
            }
            Some(T::Op("[")) => { self.k += 1; return Ok(E::Matrix(self.rows("]")?)) }
            Some(T::Op("{")) => { self.k += 1; return Ok(E::Cells(self.rows("}")?)) }
            Some(T::Op("@")) => {
                self.k += 1;
                if !self.take("(") { return Ok(E::Handle(self.name()?)) }
                let a = self.names(")")?;
                let was = std::mem::replace(&mut self.spaces, false);
                let index = std::mem::replace(&mut self.index, 0);
                let b = self.expr()?;
                self.index = index;
                self.spaces = was;
                return Ok(E::Lambda(a, Box::new(b)));
            }
            _ => return self.bad(&format!("A value is missing before {}", self.shown())),
        };
        self.k += 1;
        Ok(e)
    }
}
