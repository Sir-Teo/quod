//! Formulas as sheets have them. A minus in front binds before a power there: =-2^2 is 4, which Quod writes as (-2)^2.
use crate::value::{number, Fault, FAULTS, V};
use quod_area::{say, Say};
use quod_expr::Expr;

/// A cell by row and column from 0, and whether each stays the same when the formula is copied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub row: usize,
    pub col: usize,
    pub fix: [bool; 2],
}
#[derive(Clone, Debug, PartialEq)]
pub enum F {
    Const(Lit),
    Cell(Cell),
    /// From here to there; a whole column goes to `ROWS`, a whole row to `COLS`.
    Range(Cell, Cell),
    Neg(Box<F>),
    Percent(Box<F>),
    Two(Op, Box<F>, Box<F>),
    Call(String, Vec<F>),
    Array(Vec<Vec<F>>),
    /// An argument that was left empty: IF(A1, , 2)
    Nothing,
}
#[derive(Clone, Debug)]
pub struct Lit(pub V);
impl PartialEq for Lit {
    fn eq(&self, o: &Lit) -> bool {
        self.0.typed() == o.0.typed()
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Join,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
pub const ROWS: usize = 1 << 20;
pub const COLS: usize = 1 << 14;
/// How deep brackets may go, for the stack of a browser.
const DEEP: usize = 60;

pub fn letters(mut c: usize) -> String {
    let mut s = vec![];
    loop {
        s.push(b'A' + (c % 26) as u8);
        if c < 26 { break }
        c = c / 26 - 1;
    }
    s.iter().rev().map(|b| *b as char).collect()
}
pub fn name(row: usize, col: usize) -> String {
    format!("{}{}", letters(col), row + 1)
}
impl Cell {
    pub fn show(&self) -> String {
        let d = |b: bool| if b { "$" } else { "" };
        format!("{}{}{}{}", d(self.fix[1]), letters(self.col), d(self.fix[0]), self.row + 1)
    }
}
fn column(t: &str) -> Option<usize> {
    if t.is_empty() || t.len() > 3 || !t.bytes().all(|b| b.is_ascii_alphabetic()) { return None }
    let n = t.bytes().fold(0, |n, b| n * 26 + (b.to_ascii_uppercase() - b'A') as usize + 1);
    (n <= COLS).then(|| n - 1)
}
/// `B7`, `$B$7`
pub fn cell(t: &str) -> Option<Cell> {
    let (fc, u) = t.strip_prefix('$').map_or((false, t), |u| (true, u));
    let k = u.find(|c: char| !c.is_ascii_alphabetic())?;
    let (fr, r) = u[k..].strip_prefix('$').map_or((false, &u[k..]), |r| (true, r));
    if r.is_empty() || r.len() > 7 || r.starts_with('0') || !r.bytes().all(|b| b.is_ascii_digit()) { return None }
    let row: usize = r.parse().ok().filter(|r| (1..=ROWS).contains(r))?;
    Some(Cell { row: row - 1, col: column(&u[..k])?, fix: [fr, fc] })
}
/// `A1:B7`, `A:A`, `3:4`, in any order of the corners.
pub fn range(a: &str, b: &str) -> Option<(Cell, Cell)> {
    if let (Some(a), Some(b)) = (cell(a), cell(b)) {
        // Each corner takes the sign that keeps it with its row or column
        let (r, c) = (a.row <= b.row, a.col <= b.col);
        let at = |low: bool| { let (y, x) = (if r == low { a } else { b }, if c == low { a } else { b }); Cell { row: y.row, col: x.col, fix: [y.fix[0], x.fix[1]] } };
        return Some((at(true), at(false)));
    }
    let bare = |t: &str| t.strip_prefix('$').map_or((false, t.to_string()), |u| (true, u.to_string()));
    let ((fa, a), (fb, b)) = (bare(a), bare(b));
    if let (Some(x), Some(y)) = (column(&a), column(&b)) {
        return Some((Cell { row: 0, col: x.min(y), fix: [true, fa] }, Cell { row: ROWS - 1, col: x.max(y), fix: [true, fb] }));
    }
    let row = |t: &str| t.parse::<usize>().ok().filter(|r| (1..=ROWS).contains(r)).map(|r| r - 1);
    let (x, y) = (row(&a)?, row(&b)?);
    Some((Cell { row: x.min(y), col: 0, fix: [fa, true] }, Cell { row: x.max(y), col: COLS - 1, fix: [fb, true] }))
}

struct Reader<'a> {
    t: &'a str,
    at: usize,
    deep: usize,
}
type P<T> = Result<T, Say>;
/// A formula with or without the = in front.
pub fn formula(t: &str) -> P<F> {
    if t.len() > 8192 { return Err(say!("This formula is longer than 8192 signs")) }
    let clean: String = t.trim().chars().map(|c| match c { '\u{201c}' | '\u{201d}' => '"', '\u{2212}' => '-', '\u{d7}' => '*', '\u{f7}' => '/', '\u{2264}' | '\u{2265}' | '\u{2260}' => c, c if c.is_whitespace() => ' ', c => c }).collect::<String>().replace('\u{2264}', "<=").replace('\u{2265}', ">=").replace('\u{2260}', "<>");
    let t = clean.strip_prefix('=').unwrap_or(&clean);
    let mut r = Reader { t, at: 0, deep: 0 };
    let f = r.compare()?;
    r.space();
    if r.at < t.len() { return Err(r.odd()) }
    Ok(f)
}
impl<'a> Reader<'a> {
    fn odd(&self) -> Say {
        let rest: String = self.t[self.at..].chars().take(12).collect();
        if rest.is_empty() { say!("The formula ends too early: a bracket or a value is missing") } else { say!("The formula is not clear from here on: {rest}", rest = Expr::str(rest)) }
    }
    fn space(&mut self) {
        self.at += self.t[self.at..].len() - self.t[self.at..].trim_start().len();
    }
    fn eat(&mut self, s: &str) -> bool {
        self.space();
        let ok = self.t[self.at..].starts_with(s);
        if ok { self.at += s.len() }
        ok
    }
    fn two(op: Op, a: F, b: F) -> F {
        F::Two(op, Box::new(a), Box::new(b))
    }
    /// One level of signs with the same rank, from left to right.
    fn level(&mut self, signs: &[(&str, Op)], next: fn(&mut Self) -> P<F>) -> P<F> {
        let mut a = next(self)?;
        while let Some(op) = signs.iter().find(|s| self.eat(s.0)).map(|s| s.1) {
            let b = next(self)?;
            a = Self::two(op, a, b);
        }
        Ok(a)
    }
    fn compare(&mut self) -> P<F> {
        self.deep += 1;
        if self.deep > DEEP { return Err(say!("The brackets of this formula go deeper than {n}", n = DEEP as i64)) }
        let f = self.level(&[("<=", Op::Le), (">=", Op::Ge), ("<>", Op::Ne), ("=", Op::Eq), ("<", Op::Lt), (">", Op::Gt)], |r| r.level(&[("&", Op::Join)], |r| r.level(&[("+", Op::Add), ("-", Op::Sub)], |r| r.level(&[("*", Op::Mul), ("/", Op::Div)], |r| r.level(&[("^", Op::Pow)], Self::signed)))));
        self.deep -= 1;
        f
    }
    fn signed(&mut self) -> P<F> {
        let mut turned = false;
        let mut signs = 0;
        loop {
            if self.eat("-") { turned = !turned; signs += 1 } else if !self.eat("+") { break }
        }
        let mut f = self.atom()?;
        while self.eat("%") { f = F::Percent(Box::new(f)) }
        if signs > 0 && !turned { f = F::Neg(Box::new(F::Neg(Box::new(f)))) } else if turned { f = F::Neg(Box::new(f)) }
        Ok(f)
    }
    fn atom(&mut self) -> P<F> {
        self.space();
        let rest = &self.t[self.at..];
        let Some(c) = rest.chars().next() else { return Err(self.odd()) };
        match c {
            '(' => {
                self.at += 1;
                let f = self.compare()?;
                if self.eat(")") { Ok(f) } else { Err(self.odd()) }
            }
            '{' => {
                self.at += 1;
                let mut rows = vec![vec![]];
                loop {
                    let f = self.signed()?;
                    let f = match f { F::Neg(x) => match *x { F::Const(Lit(V::Num(n, l))) => F::Const(Lit(V::Num(n.neg(), l))), _ => return Err(self.odd()) }, F::Const(_) => f, _ => return Err(self.odd()) };
                    rows.last_mut().unwrap_or(&mut vec![]).push(f);
                    if self.eat(",") { continue }
                    if self.eat(";") { rows.push(vec![]); continue }
                    if self.eat("}") { break }
                    return Err(self.odd());
                }
                if rows.iter().any(|r| r.len() != rows[0].len()) { return Err(say!("The rows between {b} have different lengths", b = Expr::str("{ }"))) }
                Ok(F::Array(rows))
            }
            '"' => {
                let (mut s, mut k, b) = (String::new(), 1, rest.as_bytes());
                loop {
                    let Some(n) = rest[k..].find('"') else { return Err(say!("A text begins with {q} and does not end", q = Expr::str("\""))) };
                    s.push_str(&rest[k..k + n]);
                    k += n + 1;
                    if b.get(k) != Some(&b'"') { break }
                    s.push('"');
                    k += 1;
                }
                self.at += k;
                Ok(F::Const(Lit(V::Text(s))))
            }
            '#' => match FAULTS.into_iter().find(|f| rest.starts_with(f.sign())) { Some(f) => { self.at += f.sign().len(); Ok(F::Const(Lit(V::Fault(f)))) } None => Err(self.odd()) },
            _ => self.word(rest),
        }
    }
    fn word(&mut self, rest: &str) -> P<F> {
        let n = rest.find(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '_' | '$'))).unwrap_or(rest.len());
        let w = &rest[..n];
        if w.is_empty() { return Err(self.odd()) }
        if rest[n..].starts_with('!') || w.starts_with('\'') {
            return Err(say!("The formula speaks of another sheet, {w}, and only one sheet is kept here", w = Expr::str(w)));
        }
        if rest[n..].starts_with(':') {
            let m = rest[n + 1..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '$')).map_or(rest.len(), |m| n + 1 + m);
            if let Some((a, b)) = range(w, &rest[n + 1..m]) {
                self.at += m;
                return Ok(F::Range(a, b));
            }
            return Err(self.odd());
        }
        if w.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
            // 1.5E-3 goes on behind its sign
            let mut n = n;
            if w.ends_with(['e', 'E']) && rest[n..].starts_with(['+', '-']) && w[..w.len() - 1].parse::<f64>().is_ok() { n += 1 + rest[n + 1..].find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len() - n - 1) }
            return match number(&rest[..n]) { Some(v) => { self.at += n; Ok(F::Const(Lit(v))) } None => Err(self.odd()) };
        }
        if rest[n..].trim_start().starts_with('(') {
            self.at += n;
            self.eat("(");
            let mut a = vec![];
            if self.eat(")") { return Ok(F::Call(called(w), a)) }
            loop {
                self.space();
                a.push(if self.t[self.at..].starts_with([',', ';', ')']) { F::Nothing } else { self.compare()? });
                if self.eat(")") { break }
                if !self.eat(",") && !self.eat(";") { return Err(self.odd()) }
            }
            return Ok(F::Call(called(w), a));
        }
        if let Some(c) = cell(w) {
            self.at += n;
            return Ok(F::Cell(c));
        }
        match &called(w)[..] {
            "TRUE" => { self.at += n; Ok(F::Const(Lit(V::Bool(true)))) }
            "FALSE" => { self.at += n; Ok(F::Const(Lit(V::Bool(false)))) }
            _ => Err(say!("{w} is no cell and no function. A text stands between quotes", w = Expr::str(w))),
        }
    }
}

impl Op {
    fn sign(self) -> (&'static str, u8) {
        match self { Op::Pow => ("^", 5), Op::Mul => ("*", 4), Op::Div => ("/", 4), Op::Add => ("+", 3), Op::Sub => ("-", 3), Op::Join => ("&", 2), Op::Eq => ("=", 1), Op::Ne => ("<>", 1), Op::Lt => ("<", 1), Op::Le => ("<=", 1), Op::Gt => (">", 1), Op::Ge => (">=", 1) }
    }
}
impl F {
    /// Written again, with the cells as `at` names them. `plain` puts brackets where Quod would read something else.
    pub fn write(&self, at: &dyn Fn(&Cell) -> String, plain: bool) -> String {
        let w = |f: &F| f.write(at, plain);
        let bound = |f: &F, low: bool| match f { F::Two(..) if low => format!("({})", w(f)), _ => w(f) };
        match self {
            F::Const(Lit(V::Text(t))) => format!("\"{}\"", t.replace('"', "\"\"")),
            F::Const(Lit(v)) => v.typed(),
            F::Cell(c) => at(c),
            F::Range(a, b) if a.row == 0 && b.row == ROWS - 1 => { let t = |c: &Cell| at(c).trim_end_matches(|x: char| x.is_ascii_digit() || x == '$').to_string(); format!("{}:{}", t(a), t(b)) }
            F::Range(a, b) if a.col == 0 && b.col == COLS - 1 => { let t = |c: &Cell| format!("{}{}", if c.fix[0] { "$" } else { "" }, c.row + 1); format!("{}:{}", t(a), t(b)) }
            F::Range(a, b) => format!("{}:{}", at(a), at(b)),
            F::Neg(f) => format!("-{}", bound(f, true)),
            F::Percent(f) => format!("{}%", if matches!(**f, F::Neg(_)) { format!("({})", w(f)) } else { bound(f, true) }),
            F::Two(op, a, b) => {
                let (s, n) = op.sign();
                let rank = |f: &F| match f { F::Two(o, ..) => o.sign().1, _ => 9 };
                let left = if plain && *op == Op::Pow && matches!(**a, F::Neg(_) | F::Two(..)) { format!("({})", w(a)) } else { bound(a, rank(a) < n) };
                format!("{left}{s}{}", bound(b, rank(b) <= n))
            }
            F::Call(n, a) => format!("{n}({})", a.iter().map(w).collect::<Vec<_>>().join(", ")),
            F::Array(r) => format!("{{{}}}", r.iter().map(|r| r.iter().map(w).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join("; ")),
            F::Nothing => String::new(),
        }
    }
    pub fn each(&self, f: &mut dyn FnMut(&F)) {
        f(self);
        match self {
            F::Neg(a) | F::Percent(a) => a.each(f),
            F::Two(_, a, b) => { a.each(f); b.each(f) }
            F::Call(_, v) => v.iter().for_each(|x| x.each(f)),
            _ => {}
        }
    }
    /// The same formula copied so many rows down and columns to the right; a cell that would leave the sheet is a fault.
    pub fn moved(&self, down: i64, right: i64) -> F {
        let go = |c: &Cell| {
            let on = |n: usize, by: i64, fix: bool, most: usize| if fix { Some(n) } else { usize::try_from(n as i64 + by).ok().filter(|n| *n < most) };
            Some(Cell { row: on(c.row, down, c.fix[0], ROWS)?, col: on(c.col, right, c.fix[1], COLS)?, fix: c.fix })
        };
        let gone = F::Const(Lit(V::Fault(Fault::Place)));
        let b = |f: &F| Box::new(f.moved(down, right));
        match self {
            F::Cell(c) => go(c).map_or(gone, F::Cell),
            F::Range(x, y) => go(x).zip(go(y)).map_or(gone, |(x, y)| F::Range(x, y)),
            F::Neg(f) => F::Neg(b(f)),
            F::Percent(f) => F::Percent(b(f)),
            F::Two(o, x, y) => F::Two(*o, b(x), b(y)),
            F::Call(n, a) => F::Call(n.clone(), a.iter().map(|f| f.moved(down, right)).collect()),
            f => f.clone(),
        }
    }
    /// With the sign that files put before the names of newer functions.
    pub fn filed(&self) -> F {
        let b = |f: &F| Box::new(f.filed());
        match self {
            F::Neg(f) => F::Neg(b(f)),
            F::Percent(f) => F::Percent(b(f)),
            F::Two(o, x, y) => F::Two(*o, b(x), b(y)),
            F::Call(n, a) => F::Call(if NEWER.contains(&n.as_str()) { format!("_xlfn.{n}") } else { n.clone() }, a.iter().map(F::filed).collect()),
            f => f.clone(),
        }
    }
    pub fn text(&self) -> String {
        format!("={}", self.write(&Cell::show, false))
    }
}
/// Names that came after the first form of the files, which carry a sign there; other programs know them only with it.
const NEWER: &[&str] = &["CONCAT", "IFS", "MAXIFS", "MINIFS", "SWITCH", "TEXTJOIN", "XLOOKUP", "IFNA", "XOR", "DAYS", "ISOWEEKNUM", "STDEV.S", "STDEV.P", "VAR.S", "VAR.P", "RANK.EQ", "MODE.SNGL", "PERCENTILE.INC", "QUARTILE.INC", "FORECAST.LINEAR", "CEILING.MATH", "FLOOR.MATH"];
fn called(name: &str) -> String {
    let n = name.to_uppercase();
    n.strip_prefix("_XLFN.").map(String::from).unwrap_or(n)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn again(t: &str) -> String {
        formula(t).map_or_else(|e| e.pattern.to_string(), |f| f.text())
    }
    #[test]
    fn formulas_are_read_and_written() {
        for t in ["=SUM(A1:A9)", "=IF(A1>5, \"yes\", \"no\")", "=$A1+B$2*C3^2", "=(A1+B1)*2", "=A1-(B1-C1)", "=A1/(B1*C1)", "=SUM(A:A)", "=-2^2", "=5%/12", "=\"a\"\"b\"&C1", "=INDEX({1, 2; 3, 4}, 2, 1)", "=A1>=3", "=IF(A1, , 2)", "=2^3^2"] {
            assert_eq!(again(t), t);
        }
        assert_eq!(formula("=-2^2").unwrap().write(&Cell::show, true), "(-2)^2");
        assert_eq!(again("=sum(b3:a1; 2)"), "=SUM(A1:B3, 2)");
        assert_eq!([name(0, 0), name(9, 26), name(0, 701), name(0, 702)], ["A1", "AA10", "ZZ1", "AAA1"]);
        for t in ["=SUM(", "=A1+", "=foo", "=1 2", "=Data!A1", "=\"x", ""] { assert!(formula(t).is_err(), "{t}") }
        assert_eq!(formula("=A1+$B$1+C$1").unwrap().moved(2, 1).text(), "=B3+$B$1+D$1");
        assert_eq!(formula("=_xlfn.IFS(A1, -XOR(B1, 2))").unwrap().filed().text(), "=_xlfn.IFS(A1, -_xlfn.XOR(B1, 2))");
        assert_eq!(formula("=A1").unwrap().moved(-1, 0).text(), "=#REF!");
        assert!(formula(&format!("={}1{}", "(".repeat(100), ")".repeat(100))).is_err());
    }
}
