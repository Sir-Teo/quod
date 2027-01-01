//! Precedence-climbing parser for two dialects that share one grammar:
//! strict Wolfram-style input, and "math" input as a student would type it.
use crate::Expr;
use quod_num::{Int, Rat};

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub msg: String,
    pub pos: usize,
}
type R<T> = Result<T, ParseError>;

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(Expr),
    Str(String),
    Id(String),
    /// name, number of blanks, optional head, optional flag
    Pat(String, usize, String, bool),
    Slot(Expr),
    /// Subscript digits
    Sub(i64),
    Op(&'static str),
    Eof,
}

const OPS: &[&str] = &[
    "===", "=!=", "//.", "@@@", "!!", "->", ":>", ":=", "==", "!=", "<=", ">=", "&&", "||", "//", "/.", "/;", "/@", "@@",
    "++", "--", "+=", "-=", "*=", "/=", "<>", "[[", "[", "]", "{", "}", "(", ")", "+", "-", "*", "/", "^", "=", "<",
    ">", "!", "&", "|", ",", ";", "@", "?", "'", ".", ":", "_",
];
/// Operators that only programs have, tried before `OPS`. Longer ones first.
const CODE: &[&str] = &["^:=", "//=", "//@", "<->", "|->", "...", "..", "=.", "^=", "/:", "<|", "|>", ";;", "@*", "/*", "**", "~~", "~", "::"];

struct Lexer<'a> {
    s: &'a [char],
    i: usize,
    math: bool,
    /// Brackets still open
    open: i32,
}
impl Lexer<'_> {
    fn err<T>(&self, m: impl Into<String>) -> R<T> {
        Err(ParseError { msg: m.into(), pos: self.i })
    }
    fn peek(&self, k: usize) -> char {
        *self.s.get(self.i + k).unwrap_or(&'\0')
    }
    fn ident(&mut self) -> String {
        let st = self.i;
        while self.peek(0).is_alphanumeric() || !self.math && matches!(self.peek(0), '$' | '`') {
            if superscript(self.peek(0)).is_some() || self.math && (subscript(self.peek(0)).is_some() || self.peek(0) == 'π') {
                break;
            }
            self.i += 1;
        }
        self.s[st..self.i].iter().collect()
    }
    fn blanks(&mut self, name: String) -> Tok {
        let mut n = 0;
        while self.peek(0) == '_' {
            n += 1;
            self.i += 1;
        }
        let head = if self.peek(0).is_alphabetic() { self.ident() } else { String::new() };
        let opt = n == 1 && head.is_empty() && self.peek(0) == '.' && self.peek(1) != '.' && !self.peek(1).is_ascii_digit();
        if opt {
            self.i += 1;
        }
        Tok::Pat(name, n, head, opt)
    }
    fn next(&mut self) -> R<(Tok, usize, bool)> {
        let start = self.i;
        loop {
            if self.peek(0).is_whitespace() {
                self.i += 1;
            } else if self.peek(0) == '(' && self.peek(1) == '*' && !self.math {
                let mut depth = 0;
                loop {
                    if self.i >= self.s.len() {
                        return self.err("This comment is never closed");
                    }
                    if self.peek(0) == '(' && self.peek(1) == '*' {
                        depth += 1;
                        self.i += 2;
                    } else if self.peek(0) == '*' && self.peek(1) == ')' {
                        depth -= 1;
                        self.i += 2;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        self.i += 1;
                    }
                }
            } else {
                break;
            }
        }
        let space = self.i > start;
        let pos = self.i;
        Ok((self.token()?, pos, space))
    }
    fn token(&mut self) -> R<Tok> {
        let c = self.peek(0);
        if self.i >= self.s.len() {
            return Ok(Tok::Eof);
        }
        if c.is_ascii_digit() || (c == '.' && self.peek(1).is_ascii_digit()) {
            return self.number();
        }
        if c == '"' {
            self.i += 1;
            let mut out = String::new();
            while self.peek(0) != '"' {
                if self.i >= self.s.len() {
                    return self.err("This string is never closed");
                }
                if self.peek(0) == '\\' {
                    self.i += 1;
                    self.escape(&mut out)?;
                } else {
                    out.push(self.peek(0));
                    self.i += 1;
                }
            }
            self.i += 1;
            return Ok(Tok::Str(out));
        }
        // % is the last result, %% the one before it, %3 the third
        if c == '%' && !self.math {
            let before = self.s[..self.i].iter().rev().find(|c| !c.is_whitespace());
            if before.is_some_and(|c| c.is_alphanumeric() || matches!(c, ')' | ']' | '}' | '%' | '\'' | '"')) {
                return self.err("It is not clear what this is a percentage of. 5% of 80 and 80 plus 5% are understood, and 5 mod 3 is a remainder");
            }
            let n = (0..).take_while(|k| self.peek(*k) == '%').count();
            self.i += n;
            let from = self.i;
            while self.peek(0).is_ascii_digit() {
                self.i += 1;
            }
            let digits: String = self.s[from..self.i].iter().collect();
            let k = match digits.parse::<i64>() {
                Ok(k) if n == 1 && k > 0 => Some(k),
                Err(_) if digits.is_empty() => (n > 1).then_some(-(n as i64)),
                _ => return self.err("Write % for the last result, %% for the one before it, or %3 for the third"),
            };
            return Ok(Tok::Slot(Expr::call("Out", k.into_iter().map(Expr::from).collect())));
        }
        if c == '#' {
            self.i += 1;
            let seq = self.peek(0) == '#';
            if seq {
                self.i += 1;
            } else if !self.math && self.peek(0).is_alphabetic() {
                // #name is the value of the key "name"
                return Ok(Tok::Slot(Expr::call("Slot", vec![Expr::str(self.ident())])));
            }
            let mut n = 0i64;
            let mut any = false;
            while let Some(d) = self.peek(0).to_digit(10) {
                n = n.saturating_mul(10).saturating_add(d as i64);
                if n > 1_000_000 {
                    return self.err("There is no slot with so high a number");
                }
                any = true;
                self.i += 1;
            }
            let n = Expr::from(if any { n } else { 1 });
            return Ok(Tok::Slot(Expr::call(if seq { "SlotSequence" } else { "Slot" }, vec![n])));
        }
        let uni = match c {
            'π' => Some(Tok::Id("Pi".into())),
            '∞' => Some(Tok::Id("Infinity".into())),
            '√' => Some(Tok::Id("√".into())),
            '×' | '·' | '⋅' | '∙' => Some(Tok::Op("*")),
            '÷' => Some(Tok::Op("/")),
            '−' | '–' => Some(Tok::Op("-")),
            '≤' => Some(Tok::Op("<=")),
            '≥' => Some(Tok::Op(">=")),
            '≠' => Some(Tok::Op("!=")),
            '→' => Some(Tok::Op("->")),
            _ if self.math => None,
            'ⅇ' => Some(Tok::Id("E".into())),
            'ⅈ' => Some(Tok::Id("I".into())),
            '°' => Some(Tok::Id("Degree".into())),
            '⧴' => Some(Tok::Op(":>")),
            '↦' => Some(Tok::Op("|->")),
            '⩵' => Some(Tok::Op("==")),
            '∧' => Some(Tok::Op("&&")),
            '∨' => Some(Tok::Op("||")),
            '¬' => Some(Tok::Op("!")),
            '∈' => Some(Tok::Op("∈")),
            '\u{F3D2}' => Some(Tok::Op("\u{F3D2}")),
            '\u{F3D3}' => Some(Tok::Op("\u{F3D3}")),
            '⟨' => Some(Tok::Op("<|")),
            '⟩' => Some(Tok::Op("|>")),
            _ => None,
        };
        if let Some(t) = uni {
            self.i += 1;
            return Ok(t);
        }
        if superscript(c).is_some() {
            let mut t = String::new();
            while let Some(d) = superscript(self.peek(0)) {
                t.push(d);
                self.i += 1;
            }
            let n = Int::parse(&t).ok_or(ParseError { msg: "Unreadable exponent".into(), pos: self.i })?;
            return Ok(Tok::Pat(String::new(), 0, n.to_string(), false)); // superscript literal
        }
        if subscript(c).is_some() && self.math {
            // log₂8 is log_2 8
            let mut n = 0i64;
            while let Some(d) = subscript(self.peek(0)) {
                n = n.saturating_mul(10).saturating_add(d);
                self.i += 1;
            }
            return Ok(Tok::Sub(n));
        }
        if c == '_' && !self.math {
            return Ok(self.blanks(String::new()));
        }
        if c == '\\' && self.peek(1) == '[' && !self.math {
            return self.named();
        }
        if c.is_alphabetic() || c == '$' && !self.math {
            let id = self.ident();
            if self.peek(0) == '_' && !self.math {
                return Ok(self.blanks(id));
            }
            return Ok(Tok::Id(id));
        }
        let code = if self.math { &[] } else { CODE };
        for op in code.iter().chain(OPS) {
            // Each token is held against all of them, so nothing is allocated for it.
            if op.chars().enumerate().all(|(k, c)| self.s.get(self.i + k) == Some(&c)) {
                if self.math && matches!(*op, "[[" | "." | ":" | "//" | "++" | "--" | "&" | "||") {
                    continue;
                }
                // x/.5 is a division, not a replacement
                if matches!(*op, "/." | "=.") && self.peek(2).is_ascii_digit() {
                    continue;
                }
                self.i += op.chars().count();
                self.open += match *op {
                    "(" | "[" | "{" => 1,
                    ")" | "]" | "}" => -1,
                    _ => 0,
                };
                return Ok(Tok::Op(op));
            }
        }
        self.err(format!("I don't recognize the character “{c}”"))
    }
    /// What follows a backslash in a string.
    fn escape(&mut self, out: &mut String) -> R<()> {
        let c = self.peek(0);
        let digits = |k: usize, n: usize, base: u32| {
            let t: String = (k..k + n).map(|j| self.peek(j)).collect();
            u32::from_str_radix(&t, base).ok().filter(|_| t.chars().all(|c| c.is_digit(base))).and_then(char::from_u32)
        };
        let (n, x) = match c {
            'n' => (1, Some('\n')),
            't' => (1, Some('\t')),
            'r' => (1, Some('\r')),
            'b' => (1, Some('\u{8}')),
            'f' => (1, Some('\u{c}')),
            // The line goes on after a break.
            '\n' => {
                self.i += 1;
                return Ok(());
            }
            ':' => (5, digits(1, 4, 16)),
            '.' => (3, digits(1, 2, 16)),
            '|' => (7, digits(1, 6, 16)),
            '0'..='7' if digits(0, 3, 8).is_some() => (3, digits(0, 3, 8)),
            '[' => {
                let (c, n) = self.character()?;
                out.push(c);
                self.i += n;
                return Ok(());
            }
            // `\"` and `\\`. A letter would lose its backslash, and "\d" in a regular expression would mean a d.
            c if !c.is_alphanumeric() => (1, Some(c)),
            _ => (1, None),
        };
        let Some(x) = x else { return self.err(format!("\\{c} is not a character. Write \\\\ for a backslash")) };
        out.push(x);
        self.i += n;
        Ok(())
    }
    /// `[Alpha]` of `\[Alpha]`: the character, and how much was read.
    fn character(&self) -> R<(char, usize)> {
        let name: String = self.s[self.i + 1..].iter().take_while(|c| c.is_ascii_alphanumeric()).collect();
        let n = name.len() + 2;
        match CHARACTERS.iter().find(|c| c.0 == name) {
            Some((_, c)) if self.peek(n - 1) == ']' => Ok((*c, n)),
            _ => self.err(format!("I don't know the character “\\[{name}]”")),
        }
    }
    /// `\[Name]` outside a string: read as the character it stands for.
    fn named(&mut self) -> R<Tok> {
        self.i += 1;
        let (c, n) = self.character()?;
        self.i -= 1;
        // One character in place of the name, so that it can be part of a longer one such as \[Alpha]1.
        let rest: Vec<char> = std::iter::once(c).chain(self.s[self.i + 1 + n..].iter().take_while(|c| c.is_alphanumeric() || **c == '$').copied()).collect();
        let mut inner = Lexer { s: &rest, i: 0, math: false, open: 0 };
        let t = inner.token()?;
        self.i += n + inner.i;
        if let Tok::Id(name) = &t {
            if self.peek(0) == '_' {
                return Ok(self.blanks(name.clone()));
            }
        }
        Ok(t)
    }
    fn number(&mut self) -> R<Tok> {
        let st = self.i;
        while self.peek(0).is_ascii_digit() {
            self.i += 1;
        }
        if !self.math && self.peek(0) == '^' && self.peek(1) == '^' {
            return self.based(st);
        }
        let mut t: String = self.s[st..self.i].iter().collect();
        if self.math && t.len() > 1 && t.starts_with('0') {
            return self.err(format!("“{t}” starts with a zero. If it is part of a date, a time or a code, I can't compute with it"));
        }
        // 1,000,000 and 1 000 000, where nothing else could be meant
        if self.math && (1..=3).contains(&t.len()) && (st == 0 || !matches!(self.s[st - 1], '^' | '_' | '.')) {
            if let Some(sep) = [',', ' '].into_iter().find(|c| *c == self.peek(0) && (*c == ' ' || self.open == 0)) {
                while self.peek(0) == sep && (1..4).all(|k| self.peek(k).is_ascii_digit()) && !self.peek(4).is_ascii_digit() {
                    t.extend((1..4).map(|k| self.peek(k)));
                    self.i += 4;
                }
            }
        }
        let mut real = false;
        let whole = self.i;
        if self.peek(0) == '.' && self.peek(1) != '.' {
            real = true;
            self.i += 1;
            while self.peek(0).is_ascii_digit() {
                self.i += 1;
            }
        }
        t.extend(&self.s[whole..self.i]);
        // 1.5` is a machine number, 1.5`20 one with 20 digits
        let mut digits = None;
        if !self.math && self.peek(0) == '`' {
            self.i += 1;
            if self.peek(0) == '`' {
                return self.err("Write 1.5`20 for a number with 20 digits. The form with two marks is not supported");
            }
            let n: String = self.s[self.i..].iter().take_while(|c| c.is_ascii_digit()).collect();
            self.i += n.len();
            if !n.is_empty() {
                digits = n.parse::<u32>().ok().filter(|n| (1..=1_000_000).contains(n));
                if digits.is_none() {
                    return self.err("A number can have 1 to 1000000 digits");
                }
            }
            real = true;
        }
        let mut exp = 0i64;
        let sci = if self.peek(0) == '*' && self.peek(1) == '^' {
            2
        } else if self.math && matches!(self.peek(0), 'e' | 'E') && (self.peek(1).is_ascii_digit() || (self.peek(1) == '-' && self.peek(2).is_ascii_digit())) {
            1
        } else {
            0
        };
        if sci > 0 {
            self.i += sci;
            let es = self.i;
            if self.peek(0) == '-' {
                self.i += 1;
            }
            while self.peek(0).is_ascii_digit() {
                self.i += 1;
            }
            let e: String = self.s[es..self.i].iter().collect();
            exp = match e.parse::<i64>() {
                Ok(x) if x.abs() < 100_000 => x,
                _ => return self.err("Unreadable exponent"),
            };
        }
        if t.starts_with('.') {
            t.insert(0, '0');
        }
        let r = Rat::parse(t.trim_end_matches('.')).ok_or(ParseError { msg: "Unreadable number".into(), pos: st })?;
        let r = r * Rat::from(10).pow(exp);
        if let Some(n) = digits {
            return Ok(Tok::Num(Expr::dec(r, n)));
        }
        // Typed decimals such as 0.1 are exact in math mode: a student means one tenth.
        if !real || self.math {
            return Ok(Tok::Num(Expr::rat(r)));
        }
        let x = r.to_f64();
        // More digits than a machine number holds are kept. 1.5*^400 fits into none, but it is a number with as many digits.
        let digits = t.trim_start_matches(['0', '.']).bytes().filter(|b| *b != b'.').count();
        Ok(Tok::Num(if r.is_zero() || x.is_normal() && digits <= 17 { Expr::real(x) } else { Expr::dec(r, digits.clamp(15, 1 << 20) as u32) }))
    }
    /// 16^^ff
    fn based(&mut self, st: usize) -> R<Tok> {
        let base: String = self.s[st..self.i].iter().collect();
        let Some(b) = base.parse::<u32>().ok().filter(|b| (2..=36).contains(b)) else { return self.err("The base of a number has to be from 2 to 36") };
        self.i += 2;
        let from = self.i;
        while self.peek(0).is_ascii_alphanumeric() {
            self.i += 1;
        }
        let digits: Option<Vec<u32>> = self.s[from..self.i].iter().map(|c| c.to_digit(b)).collect();
        match digits {
            // Horner's rule takes time in the square of the length; nobody types this many digits.
            Some(v) if !v.is_empty() && v.len() <= 100_000 => Ok(Tok::Num(Expr::int(v.iter().fold(Int::from(0), |n, d| n * Int::from(b as i64) + Int::from(*d as i64))))),
            _ => self.err(format!("This is not a number in base {b}")),
        }
    }
}
/// Characters with a name, as in `\[Alpha]`.
const CHARACTERS: &[(&str, char)] = &[
    ("Alpha", 'α'), ("Beta", 'β'), ("Gamma", 'γ'), ("Delta", 'δ'), ("Epsilon", 'ϵ'), ("CurlyEpsilon", 'ε'), ("Zeta", 'ζ'), ("Eta", 'η'), ("Theta", 'θ'), ("Iota", 'ι'),
    ("Kappa", 'κ'), ("Lambda", 'λ'), ("Mu", 'μ'), ("Nu", 'ν'), ("Xi", 'ξ'), ("Omicron", 'ο'), ("Pi", 'π'), ("Rho", 'ρ'), ("Sigma", 'σ'), ("Tau", 'τ'), ("Upsilon", 'υ'),
    ("Phi", 'ϕ'), ("CurlyPhi", 'φ'), ("Chi", 'χ'), ("Psi", 'ψ'), ("Omega", 'ω'), ("CapitalGamma", 'Γ'), ("CapitalDelta", 'Δ'), ("CapitalTheta", 'Θ'), ("CapitalLambda", 'Λ'),
    ("CapitalXi", 'Ξ'), ("CapitalPi", 'Π'), ("CapitalSigma", 'Σ'), ("CapitalPhi", 'Φ'), ("CapitalPsi", 'Ψ'), ("CapitalOmega", 'Ω'), ("Infinity", '∞'), ("Degree", '°'),
    ("ExponentialE", 'ⅇ'), ("ImaginaryI", 'ⅈ'), ("Rule", '→'), ("RuleDelayed", '⧴'), ("Function", '↦'), ("Equal", '⩵'), ("NotEqual", '≠'), ("LessEqual", '≤'), ("GreaterEqual", '≥'),
    ("And", '∧'), ("Or", '∨'), ("Not", '¬'), ("Element", '∈'), ("Distributed", '\u{F3D2}'), ("Conditioned", '\u{F3D3}'), ("Times", '×'), ("Divide", '÷'), ("Minus", '−'), ("CenterDot", '·'), ("LeftAssociation", '⟨'), ("RightAssociation", '⟩'),
    ("Dash", '–'), ("LongDash", '—'), ("Ellipsis", '…'), ("Euro", '€'), ("Sterling", '£'), ("Copyright", '©'), ("Section", '§'), ("NewLine", '\n'), ("Tab", '\t'), ("Null", '\u{0}'),
];
/// A text with the characters that `\[Alpha]` and the like name. Nothing if it has none that is known, or names them inside quotes.
pub fn characters(text: &str) -> Option<String> {
    let (mut out, mut rest, mut some) = (String::new(), text, false);
    while let Some(k) = rest.find("\\[") {
        let before = &rest[..k];
        out += before;
        rest = &rest[k..];
        let named = rest.find(']').and_then(|n| Some((n, CHARACTERS.iter().find(|c| c.0 == &rest[2..n] && !c.1.is_control())?.1)));
        match named.filter(|_| out.matches('"').count() % 2 == 0) {
            Some((n, c)) => { out.push(c); rest = &rest[n + 1..]; some = true }
            None => { out += "\\["; rest = &rest[2..] }
        }
    }
    some.then(|| out + rest)
}
fn superscript(c: char) -> Option<char> {
    Some(match c {
        '⁰' => '0',
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '⁴'..='⁹' => char::from_digit(c as u32 - '⁰' as u32, 10)?,
        '⁻' => '-',
        _ => return None,
    })
}

fn subscript(c: char) -> Option<i64> {
    ('₀'..='₉').contains(&c).then(|| c as i64 - '₀' as i64)
}

pub(crate) const FUNCS: &[(&str, &str)] = &[
    ("sin", "Sin"), ("cos", "Cos"), ("tan", "Tan"), ("sec", "Sec"), ("csc", "Csc"), ("cot", "Cot"),
    ("arcsin", "ArcSin"), ("asin", "ArcSin"), ("arccos", "ArcCos"), ("acos", "ArcCos"), ("arctan", "ArcTan"),
    ("atan", "ArcTan"), ("sinh", "Sinh"), ("cosh", "Cosh"), ("tanh", "Tanh"), ("arcsinh", "ArcSinh"),
    ("asinh", "ArcSinh"), ("arccosh", "ArcCosh"), ("acosh", "ArcCosh"), ("arctanh", "ArcTanh"), ("atanh", "ArcTanh"),
    ("ln", "Log"), ("log", "Log"), ("exp", "Exp"), ("sqrt", "Sqrt"), ("cbrt", "Cbrt"), ("surd", "Surd"), ("abs", "Abs"),
    ("sign", "Sign"), ("sgn", "Sign"), ("floor", "Floor"), ("ceil", "Ceiling"), ("ceiling", "Ceiling"),
    ("round", "Round"), ("gamma", "Gamma"), ("erf", "Erf"), ("gcd", "GCD"), ("lcm", "LCM"), ("max", "Max"),
    ("min", "Min"), ("factorial", "Factorial"), ("binomial", "Binomial"), ("mod", "Mod"), ("det", "Det"),
    ("inverse", "Inverse"), ("transpose", "Transpose"), ("rank", "MatrixRank"), ("trace", "Tr"),
    ("eigenvalues", "Eigenvalues"), ("eigenvectors", "Eigenvectors"), ("rref", "RowReduce"),
    ("√", "Sqrt"),
];
const NAMES: &[(&str, &str)] = &[
    ("pi", "Pi"), ("e", "E"), ("i", "I"), ("infinity", "Infinity"), ("inf", "Infinity"), ("oo", "Infinity"),
    ("π", "Pi"),
];
const GREEK: &[&str] = &[
    "alpha", "beta", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi", "rho",
    "sigma", "tau", "phi", "chi", "psi", "omega",
];
fn func(s: &str) -> Option<&'static str> {
    let lo = s.to_ascii_lowercase();
    FUNCS.iter().find(|(a, b)| *a == lo || *b == s).map(|x| x.1)
}

// ---------- letters written side by side ----------
//
// School notation runs letters together: xy, abc, 2pir, sinx. English does too. The rule:
//   * a function name may touch a short argument and short factors before it: sinx, xlnx, sinxcosx;
//   * two letters are a product unless they are a word, a unit after a number, or contain "o";
//   * three letters are a product only in the shape algebra gives them: in alphabetical order
//     (abc, bxy, nRT) without e, i, o or a later a, or one of a few formulas (mgh, lwh);
//   * longer runs never are, except consecutive letters (abcd) and pi with its factors (2pirh);
//   * words that are also common products (by in ax + by = c) count as products only when no
//     space joins them to a neighbour.
// Everything else is refused by name, so prose never becomes a product of variables.

/// Functions that may touch their argument, longest first.
const GLUE: &[&str] = &["arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "sqrt", "sin", "cos", "tan", "sec", "csc", "cot", "exp", "log", "ln"];
/// Words the shape rules would let through.
const WORDS: &[&str] = &[
    "is", "in", "it", "if", "he", "me", "we", "us", "up", "hi", "vs", "ex", "ed", "id", "eh", "ah", "uh", "ha", "pm", "uk", "mr", "dr",
    "abs", "act", "add", "ads", "aft", "alt", "amp", "ans", "ant", "any", "apr", "apt", "art", "aux", "btu", "btw", "bus", "but", "buy", "cry", "cut", "cuz", "dry", "flu", "fly", "fry", "ghz",
    "gnu", "gps", "gut", "guy", "hrs", "hut", "mps", "mrs", "pry", "yrs", "pic", "pig", "pin", "pint", "pip", "pit", "pity", "pix",
    // containing a function name
    "blog", "blogs", "clog", "cost", "costs", "cosy", "cots", "coty", "exps", "flog", "logs", "mutant", "scots", "scott", "scotty", "sect", "secs", "secy", "sink", "sins", "sinus", "slog", "stand",
    "tang", "tank", "tans",
];
/// Words that school algebra also uses as products.
const EITHER: &[&str] = &["am", "an", "as", "at", "be", "by", "my"];
/// Units, when they follow a number or a space.
const UNITS: &[&str] = &[
    "cm", "mm", "km", "nm", "ft", "yd", "mi", "kg", "mg", "lb", "oz", "ml", "cl", "dl", "hr", "ms", "kw", "kj", "hz", "mb", "gb", "kb", "tb", "lbs", "min", "sec", "feet", "foot", "inch", "inches",
    "mile", "miles", "yards", "meters", "metres", "grams", "pounds", "seconds", "minutes", "hours", "days", "liters", "litres", "newtons", "joules", "watts", "volts",
];

fn first_glued(s: &str) -> Option<(usize, &'static str)> {
    GLUE.iter().filter_map(|f| s.find(f).map(|k| (k, *f))).min_by_key(|(k, f)| (*k, std::cmp::Reverse(f.len())))
}
/// Split sinxcosx at its functions into sin, x, cos, x.
fn at_functions(s: &str) -> Option<Vec<&str>> {
    let (k, f) = first_glued(s)?;
    let (a, b) = (&s[..k], &s[k + f.len()..]);
    let near = |t: &str| GREEK.contains(&t) || t == "pi" || product(t).is_some_and(|p| p.len() < 3) && !EITHER.contains(&t);
    // sin ax, but not s in "scotch" or g in "sing"
    let fine_a = a.is_empty() || near(a) && (a.len() < 2 || !a.contains(['a', 'e', 'i', 'o', 'u']));
    let fine_b = near(b) && (b.len() == 1 && !"eig".contains(b) || b.ends_with(['x', 'y', 'z', 't']) || !b.is_ascii() || GREEK.contains(&b) || b == "pi");
    // asinx might be a sin x or arcsin x
    if WORDS.contains(&s) || !fine_a || a == "a" && matches!(f, "sin" | "cos" | "tan" | "sinh" | "cosh" | "tanh") {
        return None;
    }
    let mut out = if a.is_empty() { vec![f] } else { vec![a, f] };
    if fine_b {
        out.push(b);
    } else if !b.is_empty() {
        out.extend(at_functions(b)?);
    }
    Some(out)
}
/// The parts of a run that contains a function: xsinx, sin2x, and log2 as a base when an operand follows.
fn spell(s: &str, follows: bool) -> Option<Vec<Tok>> {
    let ids = |v: Vec<&str>| v.into_iter().map(|t| Tok::Id(t.into())).collect::<Vec<_>>();
    let Some(k) = s.find(|c: char| c.is_ascii_digit()) else { return at_functions(s).map(ids) };
    let (h, rest) = s.split_at(k);
    let (d, tail) = rest.split_at(rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len()));
    let h = if GLUE.contains(&h) { vec![h] } else { at_functions(h)? };
    let f = h.last().filter(|f| GLUE.contains(f))?;
    let log = *f == "log";
    let mut out = ids(h);
    if follows && tail.is_empty() {
        if !log {
            return None;
        }
        out.push(Tok::Op("_"));
    }
    out.push(Tok::Num(Expr::int(Int::parse(d)?)));
    if !tail.is_empty() {
        if log {
            return None;
        }
        out.extend(spell(tail, follows).unwrap_or_else(|| ids(vec![tail])));
    }
    Some(out)
}
/// The factors of a run of letters without functions, if it can be a product.
fn product(s: &str) -> Option<Vec<&str>> {
    let lo = s.to_ascii_lowercase();
    let n = s.chars().count();
    let vowel = |c: char| "aeiou".contains(c);
    // Capital E and I next to other letters are quantities, not constants
    if WORDS.contains(&lo.as_str()) || lo.contains('o') || n > 1 && s.contains(['E', 'I']) || !s.chars().all(|c| c.is_ascii_alphabetic() || ('α'..='ω').contains(&c)) {
        return None;
    }
    let letters = |t: &'_ str| t.char_indices().map(|(k, c)| (k, k + c.len_utf8())).collect::<Vec<_>>();
    if let Some((a, b)) = s.split_once("pi") {
        let fine = !b.contains(vowel) && !a.contains(vowel) && match (a.len(), b.len()) {
            (0 | 1, 0) | (0, 1) => true,
            (0, 2) => b.starts_with('r') || b.ends_with(['x', 'y', 't', 'n']) && b[..1] != b[1..],
            (1, 1) => "nkm".contains(a) && "xt".contains(b),
            _ => false,
        };
        return fine.then(|| {
            let mut f: Vec<&str> = letters(a).into_iter().map(|(p, q)| &a[p..q]).collect();
            f.push("pi");
            f.extend(letters(b).into_iter().map(|(p, q)| &b[p..q]));
            f
        });
    }
    let ch: Vec<char> = lo.chars().collect();
    let fine = match n {
        0 => false,
        1 | 2 => true,
        3 => ch.windows(2).all(|w| w[0] < w[1]) && !ch.contains(&'e') && !ch.contains(&'i') || ["mgh", "lwh", "lbh"].contains(&lo.as_str()),
        _ => ch.windows(2).all(|w| w[1] as u32 == w[0] as u32 + 1),
    };
    fine.then(|| letters(s).into_iter().map(|(p, q)| &s[p..q]).collect())
}
fn no_such_word(w: &str) -> String {
    let n = w.chars().count();
    let hint = if (2..=4).contains(&n) && w.contains(['x', 'y', 'z']) && !WORDS.contains(&w) && !w.contains('o') && w.chars().all(|c| c.is_alphabetic()) {
        format!("If you mean a product, write {}", w.chars().map(|c| c.to_string()).collect::<Vec<_>>().join("*"))
    } else {
        "Try rephrasing, or use Wolfram-style input such as Integrate[x^2, x]".into()
    };
    format!("I don't know what “{w}” means here. {hint}")
}

struct Parser {
    toks: Vec<(Tok, usize, bool)>,
    i: usize,
    math: bool,
    /// The caller knows words that this file does not and judges them itself
    loose: bool,
    depth: usize,
}

const TIMES: u32 = 400;

impl Parser {
    fn tok(&self) -> &Tok {
        &self.toks[self.i].0
    }
    fn err<T>(&self, m: impl Into<String>) -> R<T> {
        Err(ParseError { msg: m.into(), pos: self.toks[self.i].1 })
    }
    fn adv(&mut self) -> Tok {
        let t = self.toks[self.i].0.clone();
        if self.i + 1 < self.toks.len() {
            self.i += 1;
        }
        t
    }
    fn is(&self, o: &str) -> bool {
        matches!(self.tok(), Tok::Op(x) if *x == o)
    }
    fn eat(&mut self, o: &str) -> bool {
        let r = self.is(o);
        if r {
            self.adv();
        }
        r
    }
    fn expect(&mut self, o: &str) -> R<()> {
        if self.eat(o) { Ok(()) } else { self.err(format!("Expected “{o}” here")) }
    }
    fn starts_operand(&self) -> bool {
        match self.tok() {
            Tok::Num(_) | Tok::Str(_) | Tok::Id(_) | Tok::Slot(_) => true,
            Tok::Pat(_, n, _, _) => *n > 0,
            Tok::Op(o) => matches!(*o, "(" | "{" | "<|"),
            Tok::Sub(_) | Tok::Eof => false,
        }
    }
    /// Could an expression begin here, also one with an operator in front?
    fn starts_expr(&self) -> bool {
        self.starts_operand() || matches!(self.tok(), Tok::Op("-" | "+" | "!" | "!!" | "++" | "--"))
    }
    /// The rest of `l ;; r ;; step`, after the first `;;`.
    fn span(&mut self, l: Expr) -> R<Expr> {
        let mut a = vec![l, if self.starts_expr() { self.expr(306)? } else { Expr::sym("All") }];
        if self.is(";;") {
            self.adv();
            a.push(self.expr(306)?);
        }
        Ok(Expr::call("Span", a))
    }
    /// Is this token written against the one before it?
    fn glued(&self) -> bool {
        !self.toks[self.i].2
    }
    fn num_at(&self, k: usize) -> bool {
        matches!(self.toks.get(k), Some((Tok::Num(_), ..)))
    }
    /// Two operands side by side multiply, unless both are numbers.
    fn beside(&self) -> R<()> {
        let k = self.i;
        if !self.math || k == 0 || !self.num_at(k) {
            return Ok(());
        }
        if self.num_at(k - 1) {
            return self.err("Two numbers stand side by side here. Put an operator or a comma between them");
        }
        if k > 1 && self.num_at(k - 2) && self.toks[k - 1].0 == Tok::Id("x".into()) && self.toks[k - 1].2 {
            return self.err("If x is a times sign here, write * instead");
        }
        Ok(())
    }
    fn expr(&mut self, min: u32) -> R<Expr> {
        self.depth += 1;
        if self.depth > 400 {
            return self.err("This input is nested too deeply");
        }
        let r = self.expr_inner(min);
        self.depth -= 1;
        r
    }
    fn expr_inner(&mut self, min: u32) -> R<Expr> {
        let l = self.prefix()?;
        self.climb(l, min)
    }
    /// Extend l with every operator that binds at least as tightly as min.
    fn climb(&mut self, mut l: Expr, min: u32) -> R<Expr> {
        loop {
            let c = |h: &str, a: Vec<Expr>| Expr::call(h, a);
            // (operator, left precedence, right precedence, head)
            let op = match self.tok() {
                Tok::Op(o) => *o,
                Tok::Pat(_, 0, n, _) => {
                    // superscript exponent
                    let e = Expr::int(Int::parse(n).unwrap());
                    self.adv();
                    l = c("Power", vec![l, e]);
                    continue;
                }
                _ if self.starts_operand() => {
                    if min > TIMES {
                        break;
                    }
                    self.beside()?;
                    let r = self.expr(TIMES + 1)?;
                    l = times(l, r);
                    continue;
                }
                _ => break,
            };
            match op {
                "(" | "{" | "<|" => {
                    if min > TIMES {
                        break;
                    }
                    let r = self.expr(TIMES + 1)?;
                    l = times(l, r);
                }
                "[[" => {
                    self.adv();
                    let mut a = vec![l];
                    a.extend(self.args("]")?);
                    self.expect("]")?;
                    l = c("Part", a);
                }
                "[" => {
                    self.adv();
                    let a = self.args("]")?;
                    l = Expr::apply(l, a);
                }
                "!" => {
                    if min > 610 {
                        break;
                    }
                    self.adv();
                    l = c("Factorial", vec![l]);
                }
                "!!" => {
                    if min > 610 {
                        break;
                    }
                    self.adv();
                    l = c("Factorial2", vec![l]);
                }
                "'" if self.math && l.is_number() => return self.err("A prime marks the derivative of a function, as in y'. A number has none"),
                "'" => {
                    self.adv();
                    l = match l.node() {
                        crate::Node::Fn(h, a) if h.head_name() == Some("Derivative") && a.len() == 1 => {
                            let n = h.args()[0].as_i64().unwrap_or(0) + 1;
                            Expr::apply(c("Derivative", vec![Expr::from(n)]), a.to_vec())
                        }
                        _ => Expr::apply(c("Derivative", vec![Expr::from(1)]), vec![l]),
                    };
                    // y'(0) is a value of y', not a product
                    if self.math && self.is("(") && self.glued() {
                        self.adv();
                        l = Expr::apply(l, self.args(")")?);
                    }
                }
                "&" => {
                    if min > 90 {
                        break;
                    }
                    self.adv();
                    l = c("Function", vec![l]);
                }
                "++" | "--" => {
                    self.adv();
                    l = c(if op == "++" { "Increment" } else { "Decrement" }, vec![l]);
                }
                ".." | "..." => {
                    if min > 170 {
                        break;
                    }
                    self.adv();
                    l = c(if op == ".." { "Repeated" } else { "RepeatedNull" }, vec![l]);
                }
                "=." => {
                    if min > 40 {
                        break;
                    }
                    self.adv();
                    l = c("Unset", vec![l]);
                }
                ";;" => {
                    if min > 305 {
                        break;
                    }
                    self.adv();
                    l = self.span(l)?;
                }
                "/:" => {
                    if min > 40 {
                        break;
                    }
                    self.adv();
                    let k = self.i;
                    let r = self.expr(40)?;
                    l = match (r.head_name(), r.args()) {
                        (Some("Set"), [a, b]) => c("TagSet", vec![l, a.clone(), b.clone()]),
                        (Some("SetDelayed"), [a, b]) => c("TagSetDelayed", vec![l, a.clone(), b.clone()]),
                        (Some("Unset"), [a]) => c("TagUnset", vec![l, a.clone()]),
                        _ => {
                            self.i = k;
                            return self.err("After “/:” comes a definition, as in g /: f[g[x_]] := x");
                        }
                    };
                }
                "~" => {
                    if min > 630 {
                        break;
                    }
                    self.adv();
                    let f = self.expr(631)?;
                    self.expect("~")?;
                    let r = self.expr(631)?;
                    l = Expr::apply(f, vec![l, r]);
                }
                "::" => {
                    self.adv();
                    let t = match self.adv() {
                        Tok::Id(s) | Tok::Str(s) => s,
                        _ => {
                            self.i -= 1;
                            return self.err("After “::” comes the name of a message");
                        }
                    };
                    l = c("MessageName", vec![l, Expr::str(t)]);
                }
                "?" if !self.math => {
                    if min > 680 {
                        break;
                    }
                    self.adv();
                    // x_?f[y] is (x_?f)[y]: the test ends before a bracket.
                    let f = self.prefix()?;
                    l = c("PatternTest", vec![l, f]);
                }
                ";" => {
                    if min > 10 {
                        break;
                    }
                    self.adv();
                    let ends = matches!(self.tok(), Tok::Eof) || [")", "]", "}", ",", "|>", ";"].iter().any(|t| self.is(t));
                    l = chain("CompoundExpression", l, if ends { Expr::sym("Null") } else { self.expr(11)? });
                }
                "+" | "-" => {
                    if min > 310 {
                        break;
                    }
                    self.adv();
                    let r = self.expr(311)?;
                    l = chain("Plus", l, if op == "-" { negate(r) } else { r });
                }
                "*" | "/" => {
                    if min > TIMES {
                        break;
                    }
                    self.adv();
                    let r = self.expr(TIMES + 1)?;
                    l = if op == "*" { times(l, r) } else { divide(l, r) };
                }
                "^" => {
                    if min > 590 {
                        break;
                    }
                    self.adv();
                    let k = self.i;
                    let r = self.expr(590)?;
                    if self.math {
                        self.clear_exponent(&l, k)?;
                    }
                    l = c("Power", vec![l, r]);
                }
                "==" | "!=" | "<" | ">" | "<=" | ">=" | "===" | "=!=" | "=" if min <= 290 && (op != "=" || self.math) => {
                    // The whole chain at once, such as 0 < x < 1 or 0 < x <= y == 1. What stands in brackets is no part of it:
                    // (a == b) == c compares a truth value.
                    let mut done: Vec<Expr> = vec![];
                    let mut last = "";
                    while let Tok::Op(op @ ("==" | "!=" | "<" | ">" | "<=" | ">=" | "===" | "=!=" | "=")) = *self.tok() {
                        if op == "=" && !self.math {
                            break;
                        }
                        self.adv();
                        let r = self.expr(291)?;
                        let h = match op {
                            "==" | "=" => "Equal",
                            "!=" => "Unequal",
                            "<" => "Less",
                            ">" => "Greater",
                            "<=" => "LessEqual",
                            ">=" => "GreaterEqual",
                            "===" => "SameQ",
                            _ => "UnsameQ",
                        };
                        if h == last {
                            l.push(r);
                        } else if last.is_empty() || h.ends_with('Q') || last.ends_with('Q') {
                            l = c(h, vec![l, r]);
                        } else {
                            let mid = l.args().last().unwrap().clone();
                            done.push(std::mem::replace(&mut l, c(h, vec![mid, r])));
                        }
                        last = h;
                    }
                    if !done.is_empty() {
                        done.push(l);
                        l = c("And", done);
                    }
                }
                _ => {
                    let (lp, rp, h) = match op {
                        "=" => (40, 40, "Set"),
                        ":=" => (40, 40, "SetDelayed"),
                        "^=" => (40, 40, "UpSet"),
                        "^:=" => (40, 40, "UpSetDelayed"),
                        "|->" => (90, 90, "Function"),
                        "<->" => (125, 126, "TwoWayRule"),
                        "~~" => (135, 136, "StringExpression"),
                        "∈" => (250, 251, "Element"),
                        // The sign of Mathematica, which has no other character
                        "\u{F3D2}" => (250, 251, "Distributed"),
                        "\u{F3D3}" => (200, 201, "Conditioned"),
                        "**" => (510, 511, "NonCommutativeMultiply"),
                        "//@" => (620, 620, "MapAll"),
                        "/*" => (642, 643, "RightComposition"),
                        "@*" => (645, 646, "Composition"),
                        "+=" => (100, 100, "AddTo"),
                        "-=" => (100, 100, "SubtractFrom"),
                        "*=" => (100, 100, "TimesBy"),
                        "/=" => (100, 100, "DivideBy"),
                        "//=" => (100, 100, "ApplyTo"),
                        "//" => (70, 71, "//"),
                        "/." => (110, 111, "ReplaceAll"),
                        "//." => (110, 111, "ReplaceRepeated"),
                        "->" => (120, 120, "Rule"),
                        ":>" => (120, 120, "RuleDelayed"),
                        "/;" => (130, 131, "Condition"),
                        ":" => (150, 151, "Pattern"),
                        "|" if !self.math => (160, 161, "Alternatives"),
                        "||" => (215, 216, "Or"),
                        "&&" => (220, 221, "And"),
                        "." => (490, 491, "Dot"),
                        "<>" => (600, 601, "StringJoin"),
                        "/@" => (620, 620, "Map"),
                        "@@" => (620, 620, "Apply"),
                        "@@@" => (620, 620, "MapApply"),
                        "@" => (640, 640, "@"),
                        "?" => (680, 681, "PatternTest"),
                        _ => break,
                    };
                    if min > lp {
                        break;
                    }
                    self.adv();
                    let r = self.expr(rp)?;
                    l = match h {
                        // x_:5 is a default value, x:p a name for p
                        "Pattern" if l.as_sym().is_none() => c("Optional", vec![l, r]),
                        "StringExpression" | "NonCommutativeMultiply" | "RightComposition" | "Composition" => chain(h, l, r),
                        "//" => Expr::apply(r, vec![l]),
                        "@" => Expr::apply(l, vec![r]),
                        "Or" | "And" | "Alternatives" | "Dot" | "StringJoin" => chain(h, l, r),
                        _ => c(h, vec![l, r]),
                    };
                }
            }
        }
        Ok(l)
    }
    /// e^2x and x^1/2 are written for two different things; ask rather than choose.
    fn clear_exponent(&self, base: &Expr, k: usize) -> R<()> {
        let k = k + matches!(self.toks[k].0, Tok::Op("-")) as usize;
        if self.i != k + 1 || !self.num_at(k) || !self.glued() {
            return Ok(());
        }
        let Tok::Num(n) = &self.toks[k].0 else { return Ok(()) };
        match self.tok() {
            Tok::Id(v) if base.is_number() || base.is_sym("E") => {
                let b = if base.is_sym("E") { "e".into() } else { base.to_string() };
                self.err(format!("“{b}^{n}{v}” can be read two ways. Write {b}^({n}{v}) or {b}^{n}*{v}"))
            }
            Tok::Op("/") if n.is_int(1) && self.num_at(self.i + 1) && !self.toks[self.i + 1].2 => self.err("Put brackets around a fraction in an exponent, as in x^(1/2)"),
            _ => Ok(()),
        }
    }
    fn args(&mut self, close: &str) -> R<Vec<Expr>> {
        let mut a = vec![];
        if self.eat(close) {
            return Ok(a);
        }
        loop {
            a.push(self.expr(0)?);
            if self.eat(close) {
                return Ok(a);
            }
            if !self.eat(",") {
                return self.err(format!("Expected “,” or “{close}” here"));
            }
        }
    }
    fn prefix(&mut self) -> R<Expr> {
        let t = self.adv();
        Ok(match t {
            Tok::Num(e) => e,
            Tok::Str(s) => Expr::str(s),
            Tok::Slot(e) => e,
            Tok::Pat(name, n, head, opt) if n > 0 => {
                let h = ["", "Blank", "BlankSequence", "BlankNullSequence"][n.min(3)];
                let b = Expr::call(h, if head.is_empty() { vec![] } else { vec![Expr::sym(&head)] });
                let p = if name.is_empty() { b } else { Expr::call("Pattern", vec![Expr::sym(&name), b]) };
                if opt { Expr::call("Optional", vec![p]) } else { p }
            }
            Tok::Pat(..) => {
                self.i -= 1;
                return self.err("An exponent needs something to its left");
            }
            Tok::Id(s) => return self.name(s),
            Tok::Sub(_) => {
                self.i -= 1;
                return self.err("A subscript needs a letter to its left");
            }
            Tok::Op("(") => {
                let e = self.expr(0)?;
                if self.is(",") && self.math {
                    self.adv();
                    let mut a = vec![e];
                    a.extend(self.args(")")?);
                    return Ok(Expr::list(a));
                }
                self.expect(")")?;
                e
            }
            Tok::Op("{") => Expr::list(self.args("}")?),
            Tok::Op("<|") => Expr::call("Association", self.args("|>")?),
            Tok::Op(";;") => self.span(Expr::from(1))?,
            Tok::Op(o @ ("++" | "--")) => Expr::call(if o == "++" { "PreIncrement" } else { "PreDecrement" }, vec![self.expr(660)?]),
            Tok::Op("[") if self.math => Expr::list(self.args("]")?),
            Tok::Op("|") if self.math => {
                let e = self.expr(0)?;
                self.expect("|")?;
                // Around a vector the bars are its length, not the size of each part
                fn vector(e: &Expr) -> bool {
                    e.args_of("List").is_some() || ["Plus", "Times"].iter().any(|h| e.args_of(h).is_some_and(|a| a.iter().any(vector)))
                }
                Expr::call(if vector(&e) { "Norm" } else { "Abs" }, vec![e])
            }
            Tok::Op("-") => {
                // Binds looser than ^ and juxtaposition-free products: -x^2 is -(x^2).
                let e = self.expr(480)?;
                negate(e)
            }
            Tok::Op("+") => self.expr(480)?,
            Tok::Op("!") if !self.math => Expr::call("Not", vec![self.expr(230)?]),
            Tok::Op("!!") if !self.math => Expr::call("Not", vec![Expr::call("Not", vec![self.expr(230)?])]),
            Tok::Eof => return self.err("The input ends too early"),
            Tok::Op(o) => {
                self.i -= 1;
                return self.err(format!("“{o}” can't start an expression"));
            }
        })
    }
    fn name(&mut self, s: String) -> R<Expr> {
        if !self.math {
            return Ok(Expr::sym(&s));
        }
        let at = self.i - 1;
        let paren = self.is("(");
        if self.is("[") {
            return Ok(Expr::sym(func(&s).unwrap_or(&s)));
        }
        let lo = s.to_ascii_lowercase();
        let follows = self.starts_operand() || self.is("^") || self.is("|");
        let after_number = at > 0 && self.num_at(at - 1);
        // 5 min, 30 sec, 3kg; also kg after any other factor
        let unit = !self.loose && UNITS.contains(&lo.as_str()) && if func(&s).is_some() { after_number && !follows } else { after_number || self.joined(at) };
        if unit {
            self.i = at;
            return self.err(format!("“{s}” looks like a unit. I convert units, as in 5 miles to km, but can't use them inside a formula. If you mean a product, put * between the letters"));
        }
        if let Some(f) = func(&s) {
            return self.math_call(f, &s);
        }
        if let Some((_, n)) = NAMES.iter().find(|(a, _)| *a == s || *a == lo && lo.len() > 1 && !self.loose) {
            return Ok(Expr::sym(n));
        }
        let mut ch = s.chars();
        let (first, n) = (ch.next().unwrap(), s.chars().count());
        if n == 1 {
            return self.letter(s);
        }
        if GREEK.contains(&lo.as_str()) || crate::is_constant(&s) {
            return Ok(Expr::sym(&s));
        }
        if self.loose {
            return self.any_word(s);
        }
        if paren && first.is_uppercase() && n > 3 && ch.any(|c| c.is_lowercase()) {
            self.adv();
            let a = self.args(")")?;
            return Ok(Expr::call(&s, a));
        }
        if let Some(p) = spell(&s, self.starts_operand()) {
            // One factor, so that 1/xsinx divides by all of it
            let end = self.toks.len() - self.i;
            self.respell(at, p);
            self.i = at;
            let mut e = self.expr(TIMES + 1)?;
            while self.toks.len() - self.i > end {
                e = times(e, self.expr(TIMES + 1)?);
            }
            return Ok(e);
        }
        if s.contains(|c: char| c.is_ascii_digit()) {
            if s[first.len_utf8()..].chars().all(|c| c.is_ascii_digit()) {
                return Ok(Expr::sym(&s));
            }
            self.i = at;
            return self.err(format!("I can't tell what “{s}” means. Write powers with ^, as in x^2, and put brackets around the argument of a function, as in sin(2x)"));
        }
        if matches!(lo.as_str(), "dx" | "dy" | "dt" | "du" | "dz") {
            self.i = at;
            return self.err(format!("“{s}” belongs to an integral or a derivative, as in integrate x^2 dx or dy/dx = 2x"));
        }
        // Alone, or joined to something by a space, by and at are words
        let beside = self.joined(at) || self.starts_operand() && !self.glued() || at == 0 && *self.tok() == Tok::Eof;
        let Some(p) = product(&s).filter(|_| !(EITHER.contains(&lo.as_str()) && beside)) else {
            self.i = at;
            if n < 4 && s.contains(['E', 'I']) {
                return self.err(format!("In “{s}”, E would be 2.718... and I the imaginary unit. For quantities, use other letters"));
            }
            return self.err(no_such_word(&s));
        };
        // An exponent belongs to the last letter only: ax^2 is a x^2
        let mut f: Vec<Expr> = p.iter().map(|h| Expr::sym(NAMES.iter().find(|(a, _)| a == h).map_or(h, |x| x.1))).collect();
        let last = f.pop().unwrap();
        f.push(self.climb(last, 590)?);
        Ok(Expr::call("Times", f))
    }
    /// Capitals name something, also a function; two to four small letters are a product.
    fn any_word(&mut self, s: String) -> R<Expr> {
        if self.is("(") && s.starts_with(char::is_uppercase) {
            self.adv();
            let a = self.args(")")?;
            return Ok(Expr::call(&s, a));
        }
        if !(2..=4).contains(&s.len()) || !s.chars().all(|c| c.is_ascii_lowercase()) {
            return Ok(Expr::sym(&s));
        }
        let (mut f, mut rest) = (vec![], s.as_str());
        while !rest.is_empty() {
            let (h, t) = rest.strip_prefix("pi").map_or_else(|| rest.split_at(1), |t| ("pi", t));
            f.push(Expr::sym(NAMES.iter().find(|(a, _)| *a == h).map_or(h, |x| x.1)));
            rest = t;
        }
        Ok(Expr::call("Times", f))
    }
    /// Is token k multiplied by an operand that a space separates from it?
    fn joined(&self, k: usize) -> bool {
        self.toks[k].2 && k > 0 && matches!(&self.toks[k - 1].0, Tok::Num(_) | Tok::Id(_) | Tok::Pat(..) | Tok::Sub(_) | Tok::Op(")" | "}" | "]" | "!" | "'" | "|"))
    }
    fn respell(&mut self, k: usize, new: Vec<Tok>) {
        let (_, pos, space) = self.toks[k];
        self.toks.splice(k..=k, new.into_iter().enumerate().map(|(j, t)| (t, pos, space && j == 0)));
    }
    /// Split sinxcosx here, so that the argument of the sine can end inside it.
    fn unglue(&mut self) {
        if let Tok::Id(s) = self.tok() {
            let next = matches!(self.toks[self.i + 1].0, Tok::Num(_) | Tok::Id(_) | Tok::Op("("));
            if let Some(t) = spell(s, next).filter(|_| func(s).is_none()) {
                self.respell(self.i, t);
            }
        }
    }
    fn letter(&mut self, s: String) -> R<Expr> {
        // x_1 and x₁
        if self.glued() {
            let sub = match (self.tok().clone(), self.toks.get(self.i + 1)) {
                (Tok::Sub(n), _) => Some((1, n.to_string())),
                (Tok::Op("_"), Some((Tok::Num(n), _, false))) => Some((2, n.to_string())),
                (Tok::Op("_"), Some((Tok::Id(n), _, false))) if n.len() == 1 => Some((2, n.clone())),
                _ => None,
            };
            if let Some((k, n)) = sub {
                self.i += k;
                return Ok(Expr::sym(&format!("{s}{n}")));
            }
        }
        if !self.is("(") || !self.glued() {
            return Ok(Expr::sym(&s));
        }
        if matches!(s.as_str(), "f" | "g" | "h") {
            self.adv();
            return Ok(Expr::call(&s, self.args(")")?));
        }
        if self.loose {
            return Ok(Expr::sym(&s));
        }
        // y(x) is a value of the function y, while a(x + 1) is a product
        if let [_, (Tok::Id(x), ..), (Tok::Op(")"), ..), ..] = &self.toks[self.i..] {
            if matches!(x.as_str(), "x" | "t") && *x != s {
                let x = Expr::sym(x);
                self.i += 3;
                return Ok(Expr::call(&s, vec![x]));
            }
        }
        if s == "y" && self.num_at(self.i + 1) && matches!(self.toks.get(self.i + 2), Some((Tok::Op(")"), ..))) {
            return self.err("y(…) here is a value of the function y. Give the differential equation too, as in y' = y, y(0) = 1, or write y*(…) for a product");
        }
        // C(5, 2)
        let mut depth = 0;
        let comma = self.toks[self.i..].iter().take_while(|t| {
            depth += match t.0 {
                Tok::Op("(" | "{" | "[") => 1,
                Tok::Op(")" | "}" | "]") => -1,
                _ => 0,
            };
            depth > 0
        });
        if comma.filter(|t| t.0 == Tok::Op(",")).count() == 0 {
            return Ok(Expr::sym(&s));
        }
        let k = self.i;
        self.adv();
        let a = self.args(")")?;
        if s == "C" && a.len() == 2 {
            return Ok(Expr::call("Binomial", a));
        }
        self.i = k;
        self.err(format!("I don't know the function “{s}”. For combinations write C(5, 2) or 5 choose 2"))
    }
    /// sin(x), sin x, sin^2 x, sin^-1(x), log_2(x)
    fn math_call(&mut self, f: &'static str, typed: &str) -> R<Expr> {
        let mut power = None;
        let mut base = None;
        if self.eat("_") {
            base = Some(self.prefix()?);
        } else if let Tok::Sub(n) = *self.tok() {
            self.adv();
            base = Some(Expr::from(n));
        }
        if let Tok::Pat(_, 0, n, _) = self.tok().clone() {
            self.adv();
            power = Some(Expr::int(Int::parse(&n).unwrap()));
        } else if self.eat("^") {
            power = Some(if self.eat("-") { negate(self.prefix()?) } else { self.prefix()? });
        }
        let mut a = if self.eat("(") {
            self.args(")")?
        } else if self.starts_operand() || self.is("-") || self.is("|") || (self.is("[") && self.math) {
            // Without parentheses the argument is the following product, stopping at the next function.
            let neg = self.eat("-");
            self.unglue();
            let mut e = self.expr(TIMES + 1)?;
            loop {
                self.unglue();
                if !self.starts_operand() || matches!(self.tok(), Tok::Id(s) if func(s).is_some()) {
                    break;
                }
                if self.is("(") {
                    // sin 2(x+1), but sin x (x+1) ends at the space
                    if !self.glued() {
                        break;
                    }
                    if self.loose {
                        break;
                    }
                    if !e.is_number() {
                        return self.err(format!("Put brackets around the argument of {typed}, as in {typed}(x)"));
                    }
                }
                self.beside()?;
                e = times(e, self.expr(TIMES + 1)?);
            }
            // sin pi/6 is meant as a whole; sin x/2 and sqrt 2/2 could go either way
            if self.is("/") && self.glued() && self.num_at(self.i + 1) && !self.toks[self.i + 1].2 && typed != "√" {
                let circular = matches!(f, "Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot") && e.contains(&Expr::sym("Pi")) || f.starts_with("Arc");
                if circular && e.variables().is_empty() {
                    self.adv();
                    e = divide(e, self.prefix()?);
                } else if !self.loose {
                    return self.err(format!("I can't tell where the argument of {typed} ends. Write {typed}(a/b) or {typed}(a)/b"));
                }
            }
            vec![if neg { negate(e) } else { e }]
        } else {
            return self.err(format!("{typed} needs an argument, for example {typed}(x)"));
        };
        if let Some(b) = base {
            a.insert(0, b);
        }
        let mut name = f;
        if power.as_ref().is_some_and(|p| p.is_int(-1)) {
            if let Some(inv) = match f {
                "Sin" => Some("ArcSin"),
                "Cos" => Some("ArcCos"),
                "Tan" => Some("ArcTan"),
                "Sinh" => Some("ArcSinh"),
                "Cosh" => Some("ArcCosh"),
                "Tanh" => Some("ArcTanh"),
                _ => None,
            } {
                name = inv;
                power = None;
            }
        }
        let e = Expr::call(name, a);
        Ok(match power {
            Some(p) => Expr::call("Power", vec![e, p]),
            None => e,
        })
    }
}
fn negate(e: Expr) -> Expr {
    if let Some(r) = e.as_rat() {
        return Expr::rat(-r);
    }
    if let crate::Node::Real(x) = e.node() {
        return Expr::real(-x);
    }
    Expr::call("Times", vec![Expr::from(-1), e])
}
/// `a + b` and `c` make `a + b + c`.
fn chain(h: &str, mut l: Expr, r: Expr) -> Expr {
    if l.args_of(h).is_some() {
        l.push(r);
        return l;
    }
    Expr::call(h, vec![l, r])
}
fn times(l: Expr, r: Expr) -> Expr {
    chain("Times", l, r)
}
fn divide(l: Expr, r: Expr) -> Expr {
    times(l, Expr::call("Power", vec![r, Expr::from(-1)]))
}

/// 2 1/2 is two and a half.
fn mixed_numbers(t: &mut Vec<(Tok, usize, bool)>) {
    let mut k = 0;
    while k + 3 < t.len() {
        if let [(Tok::Num(w), ..), (Tok::Num(a), _, true), (Tok::Op("/"), _, false), (Tok::Num(b), _, false)] = &t[k..k + 4] {
            let lone = k == 0 || !matches!(t[k - 1].0, Tok::Op("^" | "/" | "_") | Tok::Num(_));
            if let (true, Some(w), Some(a), Some(b)) = (lone, w.as_int(), a.as_int(), b.as_int()) {
                if a < b && !a.is_zero() {
                    t[k].0 = Tok::Num(Expr::rat(Rat::from(w.clone()) + Rat::new(a.clone(), b.clone())));
                    t.drain(k + 1..k + 4);
                }
            }
        }
        k += 1;
    }
}
fn run(src: &str, math: bool, loose: bool) -> R<Expr> {
    let chars: Vec<char> = src.chars().collect();
    let mut lx = Lexer { s: &chars, i: 0, math, open: 0 };
    let mut toks = vec![];
    loop {
        let t = lx.next()?;
        let end = t.0 == Tok::Eof;
        toks.push(t);
        if end {
            break;
        }
    }
    if math {
        mixed_numbers(&mut toks);
    }
    let mut p = Parser { toks, i: 0, math, loose, depth: 0 };
    if *p.tok() == Tok::Eof {
        // Nothing but a comment: there is nothing to do, and nothing wrong.
        if !math && !src.trim().is_empty() {
            return Ok(Expr::null());
        }
        return p.err("Type something to compute");
    }
    let e = p.expr(0)?;
    if *p.tok() != Tok::Eof {
        return p.err("I can't make sense of the input from here on");
    }
    Ok(e)
}
/// Parse Wolfram-style input such as `Integrate[x^2 Sin[x], x]`.
pub fn parse(src: &str) -> R<Expr> {
    // `?name` asks what a name means.
    if let Some(n) = src.trim().strip_prefix('?').map(|n| n.trim_start_matches('?').trim()) {
        if !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || matches!(c, '$' | '`' | '*' | '@')) {
            let n = if n.contains(['*', '@', '`']) { Expr::str(n) } else { Expr::sym(n) };
            return Ok(Expr::call("Information", vec![n]));
        }
    }
    // `<<file` reads a file. Its name goes on to the end, or to a semicolon there.
    if let Some(n) = src.trim().strip_prefix("<<").map(|n| n.trim_end_matches(';').trim().trim_matches('"')) {
        if !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || "$`./\\-_~:".contains(c)) {
            return Ok(Expr::call("Get", vec![Expr::str(n)]));
        }
    }
    run(src, false, false)
}
/// Most lines that are tried as the beginning of one expression. It keeps the reading of a file with a mistake short.
const LINES: usize = 2000;
/// Parse a program, in which every line that ends an expression ends one: the contents of a file.
pub fn parse_all(src: &str) -> R<Vec<Expr>> {
    Ok(parse_lines(src)?.into_iter().map(|x| x.1).collect())
}
/// As [`parse_all`], with the place in the text where each of them begins.
pub fn parse_lines(src: &str) -> R<Vec<(usize, Expr)>> {
    let mut out = vec![];
    let (mut from, mut lines, mut start) = (0, 0, 0);
    // Brackets that are open, comments that are open, and whether a text is.
    let (mut open, mut notes, mut text) = (0i32, 0i32, false);
    let mut failed: Option<ParseError> = None;
    for line in src.split_inclusive('\n') {
        if start == 0 && line.starts_with("#!") {
            // Which program runs the script
            (from, start) = (line.len(), line.len());
            continue;
        }
        let mut it = line.chars().peekable();
        while let Some(c) = it.next() {
            match (c, it.peek()) {
                ('\\', _) if text => drop(it.next()),
                ('"', _) if notes == 0 => text = !text,
                _ if text => {}
                ('(', Some('*')) => {
                    notes += 1;
                    it.next();
                }
                ('*', Some(')')) if notes > 0 => {
                    notes -= 1;
                    it.next();
                }
                _ if notes > 0 => {}
                ('(' | '[' | '{', _) => open += 1,
                (')' | ']' | '}', _) => open -= 1,
                _ => {}
            }
        }
        lines += 1;
        start += line.len();
        let part = &src[from..start];
        if open > 0 || notes > 0 || text {
            continue;
        }
        if blank(part) {
            (from, lines) = (start, 0);
            continue;
        }
        match parse(part) {
            Ok(e) => {
                out.push((from + part.len() - part.trim_start().len(), e));
                (from, lines, failed) = (start, 0, None);
            }
            // The next line may go on with it.
            Err(e) if lines < LINES && open == 0 => failed = Some(failed.unwrap_or(ParseError { pos: from + e.pos, ..e })),
            Err(e) => return Err(ParseError { pos: from + e.pos, ..e }),
        }
    }
    match failed {
        Some(e) => Err(e),
        None if !blank(&src[from..]) => Err(ParseError { msg: "Something that was opened is never closed".into(), pos: from }),
        None => Ok(out),
    }
}
/// Nothing but space and comments?
fn blank(s: &str) -> bool {
    let (mut notes, mut it) = (0, s.chars().peekable());
    while let Some(c) = it.next() {
        match (c, it.peek()) {
            ('(', Some('*')) => {
                notes += 1;
                it.next();
            }
            ('*', Some(')')) if notes > 0 => {
                notes -= 1;
                it.next();
            }
            _ if notes > 0 || c.is_whitespace() => {}
            _ => return false,
        }
    }
    true
}
/// A line of Python or MATLAB would be read as a product of letters, or fail with a word about one sign. The number of the line,
/// and how the same thing is said here.
pub fn foreign(src: &str) -> Option<(usize, &'static str)> {
    const KNOWN: &[&str] = &["numpy", "scipy", "sympy", "math", "cmath", "matplotlib", "pandas", "random", "statistics", "itertools", "np", "plt", "pd"];
    let known = |m: &str| KNOWN.contains(&m.split('.').next().unwrap_or(m).trim_end_matches(','));
    let word = |c: char| c.is_alphanumeric() || c == '_';
    // Of what stands in quotes nothing is meant
    let bare = |l: &str| l.split('"').step_by(2).collect::<Vec<_>>().join("\"\"");
    src.lines().enumerate().find_map(|(k, l)| {
        let l = &bare(l.trim());
        let w: Vec<&str> = l.split_whitespace().collect();
        // np.linspace(0, 1, 5), but not the product a.(b)
        let calls = || l.match_indices('.').any(|(i, _)| {
            let name = l[i + 1..].trim_start_matches(word);
            known(l[..i].rsplit(|c| !word(c)).next().unwrap_or("")) && name.starts_with('(') && name.len() < l.len() - i - 1
        });
        // A\b, but not the signs of TeX: 2\pi and a \cdot b
        let solves = || l.trim_end_matches(';').rsplit_once('\\').is_some_and(|(a, b)| a.ends_with(word) && b.len() == 1 && b.starts_with(word));
        let given = || l.split_once('=').filter(|p| p.0.trim().chars().all(word)).map_or("", |p| p.1).trim().trim_end_matches(';');
        let why = match w[..] {
            ["import", m, ..] | ["from", m, "import", ..] if known(m) => "This line is Python, and a cell speaks the Wolfram Language. What such a library does is built in here, so the line can go: Mean[data], Plot[Sin[x], {x, 0, 6}]",
            ["def", ..] if l.ends_with(':') => "This is Python, and a cell speaks the Wolfram Language. A function is written as f[x_] := x^2 + 1 there",
            ["for", _, "in", ..] if l.ends_with(':') => "This is Python, and a cell speaks the Wolfram Language. A loop is written as Do[..., {i, 10}] there, and a list as Table[i^2, {i, 10}]",
            _ if calls() => "This is Python, and a cell speaks the Wolfram Language. Its functions are built in and take square brackets: Range[0, 1, 0.25], Sin[x], Mean[data], ListPlot[data]",
            _ if l.starts_with("print(") => "Print[x] shows a value, and x alone does the same at the end of a cell",
            _ if given().starts_with('[') && given().ends_with(']') => "A list is written as {1, 2, 3} here, and a matrix as {{1, 2}, {3, 4}}",
            _ if solves() => "A\\b of MATLAB is LinearSolve[A, b] here",
            _ => return None,
        };
        Some((k, why))
    })
}
/// Parse everyday notation such as `sin^2 x + 2xy`.
pub fn parse_math(src: &str) -> R<Expr> {
    run(src, true, false)
}
/// Everyday notation for a caller with words of its own, such as a reader of written working. Unknown words come back as
/// symbols and calls, and sqrt 3/2 as (sqrt 3)/2, so the caller has to refuse what it doesn't know. Never show a
/// person the value of this without doing so.
pub fn parse_words(src: &str) -> R<Expr> {
    run(src, true, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines_of_other_languages() {
        for t in ["import numpy as np", "def f(x):", "for i in range(5):", "x = 1\ny = np.linspace(0, 1, 5)", "print(x)", "A = [1 2; 3 4]", "v = [1, 2]", "y = A\\b;"] {
            assert!(foreign(t).is_some(), "{t}");
        }
        assert_eq!(foreign("x = 1\nprint(x)").unwrap().0, 1);
        for t in ["2\\pi", "a \\cdot b", "[1, 2, 3]", "a.b", "np.(a + b)", "f[x_] := x", "s = \"print(x), np.sin(2)\"", "math", "m[[1]] = [", "x = {1, 2}", "import"] {
            assert_eq!(foreign(t), None, "{t}");
        }
    }
    fn w(s: &str) -> String {
        full(&parse(s).unwrap())
    }
    fn m(s: &str) -> String {
        full(&parse_math(s).unwrap())
    }
    fn full(e: &Expr) -> String {
        match e.node() {
            crate::Node::Fn(h, a) => format!("{}[{}]", full(h), a.iter().map(full).collect::<Vec<_>>().join(",")),
            _ => e.to_string(),
        }
    }
    #[test]
    fn wolfram_syntax() {
        assert_eq!(w("a+b*c^2"), "Plus[a,Times[b,Power[c,2]]]");
        assert_eq!(w("-x^2"), "Times[-1,Power[x,2]]");
        assert_eq!(w("f[x_, y_Integer] := x"), "SetDelayed[f[Pattern[x,Blank[]],Pattern[y,Blank[Integer]]],x]");
        assert_eq!(w("#^2 & /@ {1,2}"), "Map[Function[Power[Slot[1],2]],List[1,2]]");
        assert_eq!(w("x /. x -> 3"), "ReplaceAll[x,Rule[x,3]]");
        assert_eq!(w("2^3^2"), "Power[2,Power[3,2]]");
        assert_eq!(w("m[[1,2]]"), "Part[m,1,2]");
        assert_eq!(w("a; b;"), "CompoundExpression[a,b,Null]");
        assert_eq!(w("Sin@x // f"), "f[Sin[x]]");
        assert_eq!(w("0 < x < 1"), "Less[0,x,1]");
        assert_eq!(w("f''[x]"), "Derivative[2][f][x]");
        assert_eq!(w("f[g[x]]"), "f[g[x]]");
        assert_eq!(w("!!a"), "Not[Not[a]]");
    }
    #[test]
    fn words_of_the_caller() {
        let p = |s: &str| full(&parse_words(s).unwrap());
        assert_eq!(p("Deriv((x^2),Main)"), "Deriv[Power[x,2],Main]");
        assert_eq!(p("sqrt 3/2"), "Times[Sqrt[3],Power[2,-1]]");
        assert_eq!(p("LHS"), "LHS");
        assert_eq!(p("P(1)"), "Times[P,1]");
        assert!(parse_math("Deriv((x^2),Main)").is_err() && parse_math("sqrt 3/2").is_err() && parse_math("LHS").is_err());
    }
    #[test]
    fn student_syntax() {
        assert_eq!(m("sin^2 x + cos^2(x)"), "Plus[Power[Sin[x],2],Power[Cos[x],2]]");
        assert_eq!(m("2xy"), "Times[2,Times[x,y]]");
        assert_eq!(m("sin 2x cos x"), "Times[Sin[Times[2,x]],Cos[x]]");
        assert_eq!(m("e^(2x)"), "Power[E,Times[2,x]]");
        assert_eq!(m("|x-1|"), "Abs[Plus[x,-1]]");
        assert_eq!(m("|(3,4)|"), "Norm[List[3,4]]");
        assert_eq!(m("|(x,1)-(2,y)|").split('[').next(), Some("Norm"));
        assert_eq!(m("|Max[{x,1}]|").split('[').next(), Some("Abs"));
        assert_eq!(m("x² = 4"), "Equal[Power[x,2],4]");
        assert_eq!(m("x(x+1)"), "Times[x,Plus[x,1]]");
        assert_eq!(m("sin^-1(x)"), "ArcSin[x]");
        assert_eq!(m("√(2)"), "Sqrt[2]");
        assert_eq!(m("0.1"), "1/10");
        assert_eq!(m("log_2(8)"), "Log[2,8]");
    }
    #[test]
    fn letters_side_by_side() {
        for (q, want) in [
            ("ax^2+bx+c", "Plus[Times[a,Power[x,2]],Times[b,x],c]"),
            ("2ab^2", "Times[2,Times[a,Power[b,2]]]"),
            ("(xy)^2", "Power[Times[x,y],2]"),
            ("xe^x", "Times[x,Power[E,x]]"),
            ("e^kt", "Power[E,Times[k,t]]"),
            ("1/ab^2", "Times[1,Power[Times[a,Power[b,2]],-1]]"),
            ("2pirh", "Times[2,Times[Pi,r,h]]"),
            ("xsinx", "Times[x,Sin[x]]"),
            ("sinx cosx", "Times[Sin[x],Cos[x]]"),
            ("sinxcosx", "Times[Sin[x],Cos[x]]"),
            ("1/xsinx", "Times[1,Power[Times[x,Sin[x]],-1]]"),
            ("sin 2xcos x", "Times[Sin[Times[2,x]],Cos[x]]"),
            ("sin2x", "Sin[Times[2,x]]"),
            ("sin2xcos3x", "Times[Sin[Times[2,x]],Cos[Times[3,x]]]"),
            ("log2(8)", "Log[2,8]"),
            ("log₂8", "Log[2,8]"),
            ("ln2", "Log[2]"),
            ("ax + by = c", "Equal[Plus[Times[a,x],Times[b,y]],c]"),
            ("PV = nRT", "Equal[Times[P,V],Times[n,R,T]]"),
            ("x_1 + x2", "Plus[x1,x2]"),
            ("y(x)", "y[x]"),
            ("C(5,2)", "Binomial[5,2]"),
            ("sin pi/6", "Sin[Times[Pi,Power[6,-1]]]"),
            ("√2/2", "Times[Sqrt[2],Power[2,-1]]"),
            ("3!!", "Factorial2[3]"),
            ("1,000,000 + 10 000", "Plus[1000000,10000]"),
            ("gcd(12,180)", "GCD[12,180]"),
            ("2 1/2", "5/2"),
        ] {
            assert_eq!(m(q), want, "{q}");
        }
        // Words, units and ambiguous spellings are refused by name
        for q in [
            "is", "show", "in", "ten", "the x", "x is 2", "2x show", "cost", "since", "stand", "asinx", "x at 3", "2 by 3", "5 kg", "3 cm + 2", "5 min", "C3H8", "x2y", "plot3d(x)", "2 3", "1 2 3",
            "5 x 3", "e^2x", "x^1/2", "sin x/2", "sqrt 2/2", "sin x(x+1)", "2025-01-01", "0x1F", "$5", "y(0)", "P(5,2)", "dx", "V = IR", "balance H2", "sin2(x)", "log2x", "foo(x)", "hello",
        ] {
            assert!(parse_math(q).is_err(), "{q} was read as {}", m(q));
        }
        assert!(parse_math("2x show").unwrap_err().msg.contains("“show”"));
    }
    #[test]
    fn chains_and_brackets() {
        for (q, want) in [
            ("(1===2)===False", "SameQ[SameQ[1,2],False]"),
            ("(a==b)==c", "Equal[Equal[a,b],c]"),
            ("a==b==c", "Equal[a,b,c]"),
            ("(a<b)<c", "Less[Less[a,b],c]"),
            ("a<b<=c<d", "And[Less[a,b],LessEqual[b,c],Less[c,d]]"),
            ("0==x<1", "And[Equal[0,x],Less[x,1]]"),
            ("a===b==c", "Equal[SameQ[a,b],c]"),
            ("(* only a comment *)", "Null"),
            ("a-b-c;d;", "CompoundExpression[Plus[a,Times[-1,b],Times[-1,c]],d,Null]"),
        ] {
            assert_eq!(w(q), want, "{q}");
        }
        assert_eq!(m("0 < x <= 3 = y"), "And[Less[0,x],LessEqual[x,3],Equal[3,y]]");
        assert!(parse("#99999999999999999999").is_err());
    }
    /// The forms that only programs have, and the traps between them.
    #[test]
    fn program_syntax() {
        for (q, want) in [
            ("x_:5", "Optional[Pattern[x,Blank[]],5]"),
            ("x_Integer:5", "Optional[Pattern[x,Blank[Integer]],5]"),
            ("x:_:5", "Optional[Pattern[x,Blank[]],5]"),
            ("x:a|b", "Pattern[x,Alternatives[a,b]]"),
            ("x_.+y_.", "Plus[Optional[Pattern[x,Blank[]]],Optional[Pattern[y,Blank[]]]]"),
            ("{x..,x_..,_...}", "List[Repeated[x],Repeated[Pattern[x,Blank[]]],RepeatedNull[Blank[]]]"),
            ("{1..,1.5..,2...}", "List[Repeated[1],Repeated[1.5],RepeatedNull[2]]"),
            ("a|b..", "Alternatives[a,Repeated[b]]"),
            ("x_/;x>1", "Condition[Pattern[x,Blank[]],Greater[x,1]]"),
            ("x=.", "Unset[x]"),
            ("f[1]=.;2", "CompoundExpression[Unset[f[1]],2]"),
            ("x=.5", "Set[x,0.5]"),
            ("x==.5", "Equal[x,0.5]"),
            ("f[g[x_]]^=x", "UpSet[f[g[Pattern[x,Blank[]]]],x]"),
            ("f[g[x_]]^:=x", "UpSetDelayed[f[g[Pattern[x,Blank[]]]],x]"),
            ("g/:f[g[x]]=1;2", "CompoundExpression[TagSet[g,f[g[x]],1],2]"),
            ("g/:a+g:=b=c", "TagSetDelayed[g,Plus[a,g],Set[b,c]]"),
            ("g/:f[g]=.", "TagUnset[g,f[g]]"),
            ("<|a->1,b:>2|>", "Association[Rule[a,1],RuleDelayed[b,2]]"),
            ("<||>", "Association[]"),
            ("<|a->b||c|>", "Association[Rule[a,Or[b,c]]]"),
            ("{<|1->2|>,3}", "List[Association[Rule[1,2]],3]"),
            ("x[[1;;3]]", "Part[x,Span[1,3]]"),
            ("x[[;;]]", "Part[x,Span[1,All]]"),
            ("x[[;;3]]", "Part[x,Span[1,3]]"),
            ("x[[2;;]]", "Part[x,Span[2,All]]"),
            ("x[[2;;-1;;2]]", "Part[x,Span[2,-1,2]]"),
            ("x[[;;;;2,1]]", "Part[x,Span[1,All,2],1]"),
            ("1;;n+1", "Span[1,Plus[n,1]]"),
            ("f@@@x", "MapApply[f,x]"),
            ("f/@g/@x", "Map[f,Map[g,x]]"),
            ("f//@x", "MapAll[f,x]"),
            ("a//.b->c", "ReplaceRepeated[a,Rule[b,c]]"),
            ("a//f//g", "g[f[a]]"),
            ("x//#+1&", "Function[Plus[Slot[1],1]][x]"),
            ("a=!=b", "UnsameQ[a,b]"),
            ("a=!b", "Set[a,Not[b]]"),
            ("i++ + ++i", "Plus[Increment[i],PreIncrement[i]]"),
            ("a--b", "Times[Decrement[a],b]"),
            ("--a[[1]]", "PreDecrement[Part[a,1]]"),
            ("f@x++", "f[Increment[x]]"),
            ("x+=y+2", "AddTo[x,Plus[y,2]]"),
            ("#name+#2+##+##3", "Plus[Slot[\"name\"],Slot[2],SlotSequence[1],SlotSequence[3]]"),
            ("a~f~b~g~c", "g[f[a,b],c]"),
            ("{1,2}~Join~{3}", "Join[List[1,2],List[3]]"),
            ("a~~b~~c", "StringExpression[a,b,c]"),
            ("f@*g@*h@x", "Composition[f,g,h][x]"),
            ("f/*g", "RightComposition[f,g]"),
            ("x|->x^2", "Function[x,Power[x,2]]"),
            ("{x,y}|->x+y", "Function[List[x,y],Plus[x,y]]"),
            ("f::usage", "MessageName[f,\"usage\"]"),
            ("_?EvenQ", "PatternTest[Blank[],EvenQ]"),
            ("x_?(#>2&)", "PatternTest[Pattern[x,Blank[]],Function[Greater[Slot[1],2]]]"),
            ("x_?f[y]", "PatternTest[Pattern[x,Blank[]],f][y]"),
            ("x_h?q", "PatternTest[Pattern[x,Blank[h]],q]"),
            ("a;;b;c", "CompoundExpression[Span[a,b],c]"),
            ("a; ;b", "CompoundExpression[a,Null,b]"),
            ("16^^ff+2^^101", "Plus[255,5]"),
            ("1.5`+1", "Plus[1.5,1]"),
            ("a (* (* nested *) \"x *) b", "Times[a,b]"),
            ("\\[Alpha]1+\\[Pi]", "Plus[α1,Pi]"),
            ("\\[Alpha]_", "Pattern[α,Blank[]]"),
            ("a\\[Rule]b", "Rule[a,b]"),
            ("x\\[Element]Reals", "Element[x,Reals]"),
            ("a<-b", "Less[a,Times[-1,b]]"),
            ("a<->b", "TwoWayRule[a,b]"),
            ("a**b**c", "NonCommutativeMultiply[a,b,c]"),
        ] {
            assert_eq!(w(q), want, "{q}");
        }
        assert_eq!(parse("\"a\\\"b\\\\n\\tc\\:03b1\\.41\\[Beta]\"").unwrap().as_str(), Some("a\"b\\n\tcαAβ"));
        assert!(matches!(parse("1.5`20").unwrap().node(), crate::Node::Dec(_, 20)));
        for s in ["x_:", "1;;2;;", "<|1", "g/:x", "a~f", "\\[Nonsense]", "\"\\:zz\"", "1^^2", "2^^12", "f::", "++", "1.5``3", "|>", ".."] {
            assert!(parse(s).is_err(), "{s}");
        }
    }
    /// What is printed can be read again.
    #[test]
    fn program_syntax_prints() {
        for q in [
            "f[x_:5,y_.,z:{a_,b_}:3,w:_Integer|_Real]", "{x..,(a|b)..,x_...,1..}", "x_?EvenQ/;x>2", "x_?(#>2&)", "(a+b)?q", "a=(b=.)", "f[g[x_]]^:=(a;b)", "g/:f[g]=h=2", "x+=y*=2", "a-=1;b/=2",
            "<|a->1,\"b\":><||>|>", "x[[1;;-1;;2]]", "i++ + ++i", "(++i)++", "(-i)++", "#name[#]+##2&", "(a:>b)->c", "x_.^n_.", "(x_:1)..", "a=b:_", "(a;;b).c", "Optional[x_Integer]", "Optional[a,2]", "Pattern[x+1,_]", "(x=2)=.",
            "TagSet[a+b,c,d]", "2^-x_.", "PatternTest[_,f[x]]", "Slot[\"a b\"]", "Slot[\"a_b\"]", "Repeated[x_,3]", "Repeated[Optional[x_]]", "a:>(b:=c)", "(f&)?g",
        ] {
            let e = parse(q).unwrap();
            assert_eq!(parse(&e.to_string()).map(|e| full(&e)), Ok(full(&e)), "{q} is printed as {e}");
        }
    }
    /// Long input takes time in proportion to its length.
    #[test]
    fn long_input() {
        let t = quod_num::Busy::start();
        for op in ["+", "*", ";", "<", "&&"] {
            let s = vec!["x"; 200_000].join(op);
            assert_eq!(parse(&s).unwrap().len(), 200_000, "{op}");
        }
        assert!(t.took().as_secs() < 20, "{:?}", t.took());
    }
    #[test]
    fn errors_are_reported_not_panicked() {
        for s in [r#""\d""#, r#""\w+""#, r#""\:12""#] {
            assert!(parse(s).unwrap_err().msg.contains("Write \\\\ for a backslash"), "{s}");
        }
        assert_eq!(parse(r#""\\d\"""#).unwrap().as_str(), Some(r#"\d""#));
        for s in ["", "(", "1+", ")", "f[", "\"abc", "x y z ]", "²", "sin", "{1,", "@", "1..2", "|x"] {
            let _ = parse(s);
            assert!(parse_math(s).is_err() || s == "1..2", "{s}");
        }
        assert!(parse(&"(".repeat(5000)).is_err());
    }
}
