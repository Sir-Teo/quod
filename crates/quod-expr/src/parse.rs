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
    Op(&'static str),
    Eof,
}

const OPS: &[&str] = &[
    "===", "=!=", "//.", "@@@", "->", ":>", ":=", "==", "!=", "<=", ">=", "&&", "||", "//", "/.", "/;", "/@", "@@",
    "++", "--", "+=", "-=", "*=", "/=", "<>", "[[", "[", "]", "{", "}", "(", ")", "+", "-", "*", "/", "^", "=", "<",
    ">", "!", "&", "|", ",", ";", "@", "?", "'", ".", ":", "_",
];

struct Lexer<'a> {
    s: &'a [char],
    i: usize,
    math: bool,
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
        while self.peek(0).is_alphanumeric() || self.peek(0) == '$' || (self.peek(0) == '`') {
            if superscript(self.peek(0)).is_some() {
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
        let opt = n == 1 && head.is_empty() && self.peek(0) == '.' && !self.peek(1).is_ascii_digit();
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
                    out.push(match self.peek(0) {
                        'n' => '\n',
                        't' => '\t',
                        x => x,
                    });
                } else {
                    out.push(self.peek(0));
                }
                self.i += 1;
            }
            self.i += 1;
            return Ok(Tok::Str(out));
        }
        if c == '#' {
            self.i += 1;
            let seq = self.peek(0) == '#';
            if seq {
                self.i += 1;
            }
            let mut n = 0i64;
            let mut any = false;
            while let Some(d) = self.peek(0).to_digit(10) {
                n = n * 10 + d as i64;
                any = true;
                self.i += 1;
            }
            let n = Expr::from(if any { n } else { 1 });
            return Ok(Tok::Slot(Expr::call(if seq { "SlotSequence" } else { "Slot" }, vec![n])));
        }
        let uni = match c {
            'π' => Some(Tok::Id("Pi".into())),
            '∞' => Some(Tok::Id("Infinity".into())),
            '√' => Some(Tok::Id("Sqrt".into())),
            '×' | '·' | '⋅' | '∙' => Some(Tok::Op("*")),
            '÷' => Some(Tok::Op("/")),
            '−' | '–' => Some(Tok::Op("-")),
            '≤' => Some(Tok::Op("<=")),
            '≥' => Some(Tok::Op(">=")),
            '≠' => Some(Tok::Op("!=")),
            '→' => Some(Tok::Op("->")),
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
        if c == '_' && !self.math {
            return Ok(self.blanks(String::new()));
        }
        if c.is_alphabetic() || c == '$' {
            let id = self.ident();
            if self.peek(0) == '_' && !self.math {
                return Ok(self.blanks(id));
            }
            return Ok(Tok::Id(id));
        }
        for op in OPS {
            let o: Vec<char> = op.chars().collect();
            if self.s[self.i..].starts_with(&o) {
                if self.math && matches!(*op, "[[" | "." | ":" | "//" | "++" | "--" | "&") {
                    continue;
                }
                // x/.5 is a division, not a replacement
                if *op == "/." && self.peek(2).is_ascii_digit() {
                    continue;
                }
                self.i += o.len();
                return Ok(Tok::Op(op));
            }
        }
        self.err(format!("I don't recognize the character “{c}”"))
    }
    fn number(&mut self) -> R<Tok> {
        let st = self.i;
        while self.peek(0).is_ascii_digit() {
            self.i += 1;
        }
        let mut real = false;
        if self.peek(0) == '.' && self.peek(1) != '.' {
            real = true;
            self.i += 1;
            while self.peek(0).is_ascii_digit() {
                self.i += 1;
            }
        }
        let mut t: String = self.s[st..self.i].iter().collect();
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
        // Typed decimals such as 0.1 are exact in math mode: a student means one tenth.
        Ok(Tok::Num(if real && !self.math { Expr::real(r.to_f64()) } else { Expr::rat(r) }))
    }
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

pub(crate) const FUNCS: &[(&str, &str)] = &[
    ("sin", "Sin"), ("cos", "Cos"), ("tan", "Tan"), ("sec", "Sec"), ("csc", "Csc"), ("cot", "Cot"),
    ("arcsin", "ArcSin"), ("asin", "ArcSin"), ("arccos", "ArcCos"), ("acos", "ArcCos"), ("arctan", "ArcTan"),
    ("atan", "ArcTan"), ("sinh", "Sinh"), ("cosh", "Cosh"), ("tanh", "Tanh"), ("arcsinh", "ArcSinh"),
    ("asinh", "ArcSinh"), ("arccosh", "ArcCosh"), ("acosh", "ArcCosh"), ("arctanh", "ArcTanh"), ("atanh", "ArcTanh"),
    ("ln", "Log"), ("log", "Log"), ("exp", "Exp"), ("sqrt", "Sqrt"), ("cbrt", "Cbrt"), ("abs", "Abs"),
    ("sign", "Sign"), ("sgn", "Sign"), ("floor", "Floor"), ("ceil", "Ceiling"), ("ceiling", "Ceiling"),
    ("round", "Round"), ("gamma", "Gamma"), ("erf", "Erf"), ("gcd", "GCD"), ("lcm", "LCM"), ("max", "Max"),
    ("min", "Min"), ("factorial", "Factorial"), ("binomial", "Binomial"), ("mod", "Mod"), ("det", "Det"),
    ("inverse", "Inverse"), ("transpose", "Transpose"), ("rank", "MatrixRank"), ("trace", "Tr"),
    ("eigenvalues", "Eigenvalues"), ("eigenvectors", "Eigenvectors"), ("rref", "RowReduce"),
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
    FUNCS.iter().find(|(a, b)| *a == s || *b == s).map(|x| x.1)
}

struct Parser {
    toks: Vec<(Tok, usize, bool)>,
    i: usize,
    math: bool,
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
            Tok::Op(o) => matches!(*o, "(" | "{"),
            Tok::Eof => false,
        }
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
        let mut l = self.prefix()?;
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
                    let r = self.expr(TIMES + 1)?;
                    l = times(l, r);
                    continue;
                }
                _ => break,
            };
            match op {
                "(" | "{" => {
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
                "'" => {
                    self.adv();
                    l = match &*l {
                        crate::Node::Fn(h, a) if h.head_name() == Some("Derivative") && a.len() == 1 => {
                            let n = h.args()[0].as_i64().unwrap_or(0) + 1;
                            Expr::apply(c("Derivative", vec![Expr::from(n)]), a.clone())
                        }
                        _ => Expr::apply(c("Derivative", vec![Expr::from(1)]), vec![l]),
                    };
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
                ";" => {
                    if min > 10 {
                        break;
                    }
                    self.adv();
                    let mut a = l.args_of("CompoundExpression").map_or(vec![l.clone()], |v| v.to_vec());
                    let ends = matches!(self.tok(), Tok::Eof) || self.is(")") || self.is("]") || self.is("}") || self.is(",");
                    a.push(if ends { Expr::sym("Null") } else { self.expr(11)? });
                    l = c("CompoundExpression", a);
                }
                "+" | "-" => {
                    if min > 310 {
                        break;
                    }
                    self.adv();
                    let r = self.expr(311)?;
                    let r = if op == "-" { negate(r) } else { r };
                    let mut a = match l.args_of("Plus") {
                        Some(v) => v.to_vec(),
                        _ => vec![l],
                    };
                    a.push(r);
                    l = c("Plus", a);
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
                    let r = self.expr(590)?;
                    l = c("Power", vec![l, r]);
                }
                "==" | "!=" | "<" | ">" | "<=" | ">=" | "===" | "=!=" => {
                    if min > 290 {
                        break;
                    }
                    self.adv();
                    let r = self.expr(291)?;
                    let h = match op {
                        "==" => "Equal",
                        "!=" => "Unequal",
                        "<" => "Less",
                        ">" => "Greater",
                        "<=" => "LessEqual",
                        ">=" => "GreaterEqual",
                        "===" => "SameQ",
                        _ => "UnsameQ",
                    };
                    // Chains such as 0 < x < 1
                    l = match (l.head_name(), h) {
                        (Some(k), _) if k == h && l.args().len() >= 2 => {
                            let mut a = l.args().to_vec();
                            a.push(r);
                            c(h, a)
                        }
                        (Some("Less" | "LessEqual" | "Greater" | "GreaterEqual"), "Less" | "LessEqual" | "Greater" | "GreaterEqual") => {
                            let mid = l.args().last().unwrap().clone();
                            c("And", vec![l, c(h, vec![mid, r])])
                        }
                        _ => c(h, vec![l, r]),
                    };
                }
                "=" if self.math => {
                    if min > 290 {
                        break;
                    }
                    self.adv();
                    let r = self.expr(291)?;
                    l = c("Equal", vec![l, r]);
                }
                _ => {
                    let (lp, rp, h) = match op {
                        "=" => (40, 40, "Set"),
                        ":=" => (40, 40, "SetDelayed"),
                        "+=" => (100, 100, "AddTo"),
                        "-=" => (100, 100, "SubtractFrom"),
                        "*=" => (100, 100, "TimesBy"),
                        "/=" => (100, 100, "DivideBy"),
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
                        "//" => Expr::apply(r, vec![l]),
                        "@" => Expr::apply(l, vec![r]),
                        "Or" | "And" | "Alternatives" | "Dot" | "StringJoin" if l.head_name() == Some(h) => {
                            let mut a = l.args().to_vec();
                            a.push(r);
                            c(h, a)
                        }
                        _ => c(h, vec![l, r]),
                    };
                }
            }
        }
        Ok(l)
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
            Tok::Op("[") if self.math => Expr::list(self.args("]")?),
            Tok::Op("|") if self.math => {
                let e = self.expr(0)?;
                self.expect("|")?;
                Expr::call("Abs", vec![e])
            }
            Tok::Op("-") => {
                // Binds looser than ^ and juxtaposition-free products: -x^2 is -(x^2).
                let e = self.expr(480)?;
                negate(e)
            }
            Tok::Op("+") => self.expr(480)?,
            Tok::Op("!") => Expr::call("Not", vec![self.expr(230)?]),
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
        let paren = self.is("(");
        if self.is("[") {
            return Ok(Expr::sym(func(&s).unwrap_or(&s)));
        }
        if let Some(f) = func(&s) {
            return self.math_call(f, &s);
        }
        if let Some((_, n)) = NAMES.iter().find(|(a, _)| *a == s) {
            return Ok(Expr::sym(n));
        }
        let first = s.chars().next().unwrap();
        if paren && (matches!(s.as_str(), "f" | "g" | "h") || (first.is_uppercase() && s.len() > 1)) {
            self.adv();
            let a = self.args(")")?;
            return Ok(Expr::call(&s, a));
        }
        let n = s.chars().count();
        if (2..=4).contains(&n) && s.chars().all(|c| c.is_ascii_lowercase()) && !GREEK.contains(&s.as_str()) {
            // "xy" means x times y. "xe" and "2pir" also resolve sensibly.
            let mut f = vec![];
            let mut rest = s.as_str();
            while !rest.is_empty() {
                let (h, t) = if let Some(t) = rest.strip_prefix("pi") { ("pi", t) } else { rest.split_at(1) };
                f.push(Expr::sym(NAMES.iter().find(|(a, _)| *a == h).map_or(h, |x| x.1)));
                rest = t;
            }
            return Ok(Expr::call("Times", f));
        }
        Ok(Expr::sym(&s))
    }
    /// sin(x), sin x, sin^2 x, sin^-1(x), log_2(x)
    fn math_call(&mut self, f: &'static str, typed: &str) -> R<Expr> {
        let mut power = None;
        let mut base = None;
        if self.eat("_") {
            base = Some(self.prefix()?);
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
            let mut e = self.expr(TIMES + 1)?;
            while self.starts_operand() && !matches!(self.tok(), Tok::Id(s) if func(s).is_some()) && !self.is("(") {
                e = times(e, self.expr(TIMES + 1)?);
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
    if let crate::Node::Real(x) = &*e {
        return Expr::real(-x);
    }
    Expr::call("Times", vec![Expr::from(-1), e])
}
fn times(l: Expr, r: Expr) -> Expr {
    let mut a = l.args_of("Times").map_or(vec![l.clone()], |v| v.to_vec());
    a.push(r);
    Expr::call("Times", a)
}
fn divide(l: Expr, r: Expr) -> Expr {
    times(l, Expr::call("Power", vec![r, Expr::from(-1)]))
}

fn run(src: &str, math: bool) -> R<Expr> {
    let chars: Vec<char> = src.chars().collect();
    let mut lx = Lexer { s: &chars, i: 0, math };
    let mut toks = vec![];
    loop {
        let t = lx.next()?;
        let end = t.0 == Tok::Eof;
        toks.push(t);
        if end {
            break;
        }
    }
    let mut p = Parser { toks, i: 0, math, depth: 0 };
    if *p.tok() == Tok::Eof {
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
    run(src, false)
}
/// Parse everyday notation such as `sin^2 x + 2xy`.
pub fn parse_math(src: &str) -> R<Expr> {
    run(src, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w(s: &str) -> String {
        full(&parse(s).unwrap())
    }
    fn m(s: &str) -> String {
        full(&parse_math(s).unwrap())
    }
    fn full(e: &Expr) -> String {
        match &**e {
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
    }
    #[test]
    fn student_syntax() {
        assert_eq!(m("sin^2 x + cos^2(x)"), "Plus[Power[Sin[x],2],Power[Cos[x],2]]");
        assert_eq!(m("2xy"), "Times[2,Times[x,y]]");
        assert_eq!(m("sin 2x cos x"), "Times[Sin[Times[2,x]],Cos[x]]");
        assert_eq!(m("e^(2x)"), "Power[E,Times[2,x]]");
        assert_eq!(m("|x-1|"), "Abs[Plus[x,-1]]");
        assert_eq!(m("x² = 4"), "Equal[Power[x,2],4]");
        assert_eq!(m("x(x+1)"), "Times[x,Plus[x,1]]");
        assert_eq!(m("sin^-1(x)"), "ArcSin[x]");
        assert_eq!(m("√(2)"), "Sqrt[2]");
        assert_eq!(m("0.1"), "1/10");
        assert_eq!(m("log_2(8)"), "Log[2,8]");
    }
    #[test]
    fn errors_are_reported_not_panicked() {
        for s in ["", "(", "1+", ")", "f[", "\"abc", "x y z ]", "²", "sin", "{1,", "@", "1..2", "|x"] {
            let _ = parse(s);
            assert!(parse_math(s).is_err() || s == "1..2", "{s}");
        }
        assert!(parse(&"(".repeat(5000)).is_err());
    }
}
