//! Lines of arithmetic as a language reads them: what goes first, and which sign means what.
use crate::lang::L::{self, *};
use quod_area::{say, Say};

#[derive(Clone, Debug, PartialEq)]
pub enum Ast {
    /// As it was typed, without what says the kind.
    Num(String),
    Name(String),
    Call(String, Vec<Ast>),
    One(Op, Box<Ast>),
    Two(Op, Box<Ast>, Box<Ast>),
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op { Add, Sub, Mul, Div, Floor, Mod, Pow, And, Or, Xor, Not, Left, Right, Percent }
use Op::*;

/// The operators of a language with how tightly they hold; the larger number goes first. Powers stand apart: `Pow` groups
/// from the right, but in MATLAB and Excel from the left.
fn two(l: L) -> &'static [(&'static str, Op, u8)] {
    match l {
        Python | NumPy => &[("**", Pow, 20), ("//", Floor, 10), ("*", Mul, 10), ("/", Div, 10), ("%", Mod, 10), ("+", Add, 9), ("-", Sub, 9), ("<<", Left, 8), (">>", Right, 8), ("&", And, 7), ("^", Xor, 6), ("|", Or, 5)],
        JavaScript | Php => &[("**", Pow, 20), ("*", Mul, 10), ("/", Div, 10), ("%", Mod, 10), ("+", Add, 9), ("-", Sub, 9), ("<<", Left, 8), (">>", Right, 8), ("&", And, 7), ("^", Xor, 6), ("|", Or, 5)],
        Ruby | Perl => &[("**", Pow, 20), ("*", Mul, 10), ("/", Div, 10), ("%", Mod, 10), ("+", Add, 9), ("-", Sub, 9), ("<<", Left, 8), (">>", Right, 8), ("&", And, 7), ("^", Xor, 5), ("|", Or, 5)],
        C | Cpp | Java | Rust => &[("*", Mul, 10), ("/", Div, 10), ("%", Mod, 10), ("+", Add, 9), ("-", Sub, 9), ("<<", Left, 8), (">>", Right, 8), ("&", And, 7), ("^", Xor, 6), ("|", Or, 5)],
        Go => &[("*", Mul, 10), ("/", Div, 10), ("%", Mod, 10), ("<<", Left, 10), (">>", Right, 10), ("&", And, 10), ("+", Add, 9), ("-", Sub, 9), ("^", Xor, 9), ("|", Or, 9)],
        Excel => &[("^", Pow, 20), ("*", Mul, 10), ("/", Div, 10), ("+", Add, 9), ("-", Sub, 9)],
        Matlab => &[(".^", Pow, 20), ("**", Pow, 20), ("^", Pow, 20), (".*", Mul, 10), ("./", Div, 10), ("*", Mul, 10), ("/", Div, 10), ("+", Add, 9), ("-", Sub, 9)],
        R => &[("%/%", Floor, 11), ("%%", Mod, 11), ("**", Pow, 20), ("^", Pow, 20), ("*", Mul, 10), ("/", Div, 10), ("+", Add, 9), ("-", Sub, 9)],
        Julia => &[("^", Pow, 20), ("÷", Floor, 10), ("*", Mul, 10), ("/", Div, 10), ("%", Mod, 10), ("&", And, 10), ("<<", Left, 12), (">>", Right, 12), ("+", Add, 9), ("-", Sub, 9), ("|", Or, 9), ("⊻", Xor, 9)],
        Fortran => &[("**", Pow, 20), ("*", Mul, 10), ("/", Div, 10), ("+", Add, 9), ("-", Sub, 9)],
        Bash => &[],
    }
}
#[derive(Clone, Debug, PartialEq)]
enum Token { Num(String), Name(String), Sign(&'static str), Open, Close, Comma, Dot }
type T<X> = Result<X, Say>;

fn tokens(t: &str, l: L) -> T<Vec<Token>> {
    let mut out = vec![];
    let mut rest = t.trim().trim_end_matches(';').trim();
    if l == Excel { rest = rest.strip_prefix('=').unwrap_or(rest) }
    let name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    while let Some(c) = rest.chars().next() {
        if c.is_whitespace() { rest = &rest[c.len_utf8()..]; continue }
        if c.is_ascii_digit() || c == '.' && rest[1..].starts_with(|c: char| c.is_ascii_digit()) {
            let b = rest.as_bytes();
            let digits = |mut k: usize| { while k < b.len() && (b[k].is_ascii_digit() || b[k] == b'_' && b.get(k + 1).is_some_and(u8::is_ascii_digit)) { k += 1 } k };
            let hex = b[0] == b'0' && matches!(b.get(1), Some(b'x' | b'X' | b'b' | b'B' | b'o'));
            let mut k = if hex { 2 + rest[2..].bytes().take_while(u8::is_ascii_hexdigit).count() } else { digits(0) };
            if hex {
                let base = match b[1] { b'x' | b'X' => 16, b'o' => 8, _ => 2 };
                let v = u64::from_str_radix(&rest[2..k], base).map_err(|_| "This number cannot be read")?;
                if matches!(l, Excel | R | Matlab | Fortran) { return Err(say!("Numbers such as {t} are not read in this language", t = rest[..k].to_string())) }
                out.push(Token::Num(v.to_string()));
                rest = &rest[k..];
                continue;
            }
            if k > 1 && b[0] == b'0' && !matches!(l, R | Matlab | Excel | Fortran | Julia) && !b[..k].iter().all(|c| *c == b'0') && b.get(k) != Some(&b'.') {
                return Err(if matches!(l, Python | NumPy | Rust) && l != Rust { "A whole number may not begin with 0 there".into() } else { "A 0 in front makes a number of base 8 in many languages. Write it without the 0".into() });
            }
            // 2.sin would be a call, 2. and 2.5 are numbers
            if b.get(k) == Some(&b'.') && !matches!(b.get(k + 1), Some(c) if c.is_ascii_alphabetic() && !matches!(c, b'e' | b'E' | b'd' | b'f') || matches!(c, b'*' | b'/' | b'^') && l == Matlab) { k = digits(k + 1) }
            let mut n = rest[..k].replace('_', "");
            if matches!(b.get(k), Some(b'e' | b'E')) || l == Fortran && matches!(b.get(k), Some(b'd' | b'D')) {
                let from = k + 1 + matches!(b.get(k + 1), Some(b'+' | b'-')) as usize;
                let to = digits(from);
                if to > from { n = format!("{n}e{}", &rest[k + 1..to]); k = to }
            }
            // What says the kind: 1.0f, 2L, 3.0_f64
            let kind = rest[k..].chars().take_while(|c| name(*c)).collect::<String>();
            match (l, kind.as_str()) {
                (_, "") => {}
                (C | Cpp | Java, "f" | "F" | "d" | "D") if kind.eq_ignore_ascii_case("f") => return Err("Numbers of the short kind float are not worked out here, only double".into()),
                (Java, "d" | "D") | (Rust, "f64" | "_f64") => if !n.contains(['.', 'e']) { n += ".0" },
                (Rust, "i32" | "_i32") => {}
                (R, "L") => return Err("Whole numbers with an L are not worked out here, only the usual numbers of R".into()),
                _ => return Err(say!("{t} is no number that can be read here", t = format!("{}{kind}", &rest[..k]))),
            }
            out.push(Token::Num(n));
            rest = &rest[k + kind.len()..];
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' || c == '$' && matches!(l, Php | Perl | JavaScript) || c == '%' && false {
            let mut k = 1;
            loop {
                k += rest[k..].bytes().take_while(|b| name(*b as char)).count();
                let dot = if rest[k..].starts_with("::") { 2 } else if rest[k..].starts_with('.') { 1 } else { 0 };
                if dot > 0 && rest[k + dot..].starts_with(|c: char| c.is_ascii_alphabetic()) { k += dot } else { break }
            }
            out.push(Token::Name(rest[..k].trim_start_matches('$').into()));
            rest = &rest[k..];
            continue;
        }
        if let Some(o) = two(l).iter().map(|o| o.0).chain(["~", "%"]).filter(|o| rest.starts_with(o)).max_by_key(|o| o.len()) {
            if rest.starts_with("//") && matches!(l, C | Cpp | Java | JavaScript | Go | Rust | Php) { return Err(say!("In {l} the signs // begin a comment, and nothing behind them counts", l = crate::lang::name(l))) }
            if rest.starts_with("**") && matches!(l, C | Cpp | Java | Go | Rust) { return Err(say!("{l} has no **: a power is a call of a function, {f}", l = crate::lang::name(l), f = match l { Go => "math.Pow(x, y)", Java => "Math.pow(x, y)", Rust => "x.powf(y)", _ => "pow(x, y)" })) }
            if rest.starts_with("//") && l == Perl { return Err("In Perl a // b is a, unless a is not defined".into()) }
            if rest.starts_with("//") && l == Julia { return Err("In Julia 1//2 is an exact fraction, which is not worked out here".into()) }
            if rest.starts_with(">>>") { return Err("The sign >>> is not worked out here".into()) }
            out.push(Token::Sign(o));
            rest = &rest[o.len()..];
            continue;
        }
        out.push(match c { '(' => Token::Open, ')' => Token::Close, ',' => Token::Comma, ';' if l == Excel => Token::Comma, '.' => Token::Dot, _ => return Err(say!("The sign {c} is not read in {l}", c = c.to_string(), l = crate::lang::name(l))) });
        rest = &rest[c.len_utf8()..];
    }
    if out.len() > 2000 { return Err("This line is too long".into()) }
    Ok(out)
}
/// `raised`: was the part read last a power without brackets around it?
struct Reader { t: Vec<Token>, at: usize, l: L, deep: usize, raised: bool }
impl Reader {
    fn sign(&self) -> Option<&'static str> {
        match self.t.get(self.at) { Some(Token::Sign(s)) => Some(s), _ => None }
    }
    fn eat(&mut self, t: Token) -> bool {
        let yes = self.t.get(self.at) == Some(&t);
        self.at += yes as usize;
        yes
    }
    fn args(&mut self) -> T<Vec<Ast>> {
        let mut v = vec![];
        if self.eat(Token::Close) { return Ok(v) }
        loop {
            v.push(self.sum(0)?);
            if self.eat(Token::Close) { return Ok(v) }
            if !self.eat(Token::Comma) { return Err("A bracket is not closed".into()) }
        }
    }
    fn sum(&mut self, least: u8) -> T<Ast> {
        self.deep += 1;
        if self.deep > 200 { return Err("This line has too many brackets inside each other".into()) }
        let mut a = self.minus()?;
        while let Some((_, op, k)) = self.sign().and_then(|s| two(self.l).iter().find(|o| o.0 == s)).filter(|o| o.2 >= least && o.1 != Pow) {
            self.at += 1;
            let b = self.sum(k + 1)?;
            a = Ast::Two(*op, Box::new(a), Box::new(b));
        }
        self.deep -= 1;
        Ok(a)
    }
    /// A sign in front, which holds more loosely than a power everywhere but in Excel.
    fn minus(&mut self) -> T<Ast> {
        if self.l == Excel { return self.power() }
        // Ruby alone turns the bits before it takes a power: ~2 ** 2 is 9
        let op = match self.sign() { Some("-") => Sub, Some("+") => Add, Some("~") if self.l != Ruby => Not, Some("^") if self.l == Go => Not, _ => return self.power() };
        if op == Not && matches!(self.l, R | Matlab | Fortran) { return Err("The sign ~ is not read here".into()) }
        self.at += 1;
        self.deep += 1;
        if self.deep > 200 { return Err("This line has too many signs in front of each other".into()) }
        let x = self.minus()?;
        self.deep -= 1;
        if self.l == JavaScript && self.raised { return Err("JavaScript does not take a minus in front of a power without brackets: write (-2)**2 or -(2**2)".into()) }
        Ok(Ast::One(op, Box::new(x)))
    }
    fn power(&mut self) -> T<Ast> {
        let l = self.l;
        // In Excel the minus belongs to the number: -2^2 is 4, but -(2^2) is -4
        let mut minus = 0;
        while l == Excel && matches!(self.sign(), Some("-" | "+")) { minus += usize::from(self.sign() == Some("-")); self.at += 1 }
        if minus > 200 { return Err("This line has too many signs in front of each other".into()) }
        let turned = l == Ruby && self.sign() == Some("~");
        self.at += turned as usize;
        let mut a = (0..minus).fold(self.whole()?, |a, _| Ast::One(Sub, Box::new(a)));
        if turned { a = Ast::One(Not, Box::new(a)) }
        let mut raised = false;
        while self.sign().is_some_and(|s| two(l).iter().any(|o| o.0 == s && o.1 == Pow)) {
            self.at += 1;
            let left = matches!(l, Matlab | Excel);
            // Behind the sign of a power a minus belongs to the exponent
            let n = if self.sign().is_some_and(|s| s != "~" || l != Ruby) { let s = self.sign(); self.at += 1; let x = if left { self.whole()? } else { self.power()? }; if l == JavaScript && self.raised { return Err("JavaScript does not take a sign in front of a power without brackets: write 2**(-(3**2))".into()) } match s { Some("-") => Ast::One(Sub, Box::new(x)), Some("+") => x, Some("~") if !matches!(l, R | Matlab | Fortran | Excel) => Ast::One(Not, Box::new(x)), _ => return Err("Two signs stand beside each other that do not go together".into()) } } else if left { self.whole()? } else { self.power()? };
            a = Ast::Two(Pow, Box::new(a), Box::new(n));
            raised = true;
        }
        self.raised = raised;
        Ok(a)
    }
    fn whole(&mut self) -> T<Ast> {
        let mut a = match self.t.get(self.at).cloned() {
            Some(Token::Num(n)) => { self.at += 1; Ast::Num(n) }
            Some(Token::Name(n)) => { self.at += 1; if self.eat(Token::Open) { Ast::Call(n, self.args()?) } else { Ast::Name(n) } }
            Some(Token::Open) => { self.at += 1; let a = self.sum(0)?; if !self.eat(Token::Close) { return Err("A bracket is not closed".into()) } a }
            _ => return Err("Something is missing in this line".into()),
        };
        loop {
            if self.eat(Token::Dot) {
                // x.sin() in Rust and Ruby
                let Some(Token::Name(n)) = self.t.get(self.at).cloned() else { return Err("Something is missing behind a point".into()) };
                self.at += 1;
                let mut v = vec![a];
                if self.eat(Token::Open) { v.extend(self.args()?) }
                a = Ast::Call(n, v);
            } else if self.l == Excel && self.sign() == Some("%") { self.at += 1; a = Ast::One(Percent, Box::new(a)) } else { return Ok(a) }
        }
    }
}
pub fn parse(t: &str, l: L) -> T<Ast> {
    if l == Bash { return Err("Lines of the shell are not read here".into()) }
    let mut r = Reader { t: tokens(t, l)?, at: 0, l, deep: 0, raised: false };
    let a = r.sum(0)?;
    if r.at < r.t.len() { return Err("Behind the end of the formula stands something that does not belong to it".into()) }
    Ok(a)
}
