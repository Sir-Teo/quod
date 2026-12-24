//! What a reader hands over, and the small tools they all use.
use crate::page::*;
use quod_engine::arith::{canon, i, s};
use quod_engine::{numeric, simplify as sp, units};
use quod_expr::Expr;

/// What the cards that take longer are about.
#[derive(Clone, Debug)]
pub enum Subject {
    /// A function of one variable
    Function(Expr, Expr),
    /// A picture to draw, in the words of quod-graphics
    Picture(Expr),
    /// A number, for its other forms
    Number(Expr),
    /// A formula, for its other forms
    Formula(Expr),
}
pub struct Found {
    pub reading: Reading,
    pub answer: Option<Answer>,
    pub cards: Vec<Card>,
    pub subjects: Vec<Subject>,
    /// Questions that may be worth asking next. They are tried before they are shown.
    pub related: Vec<String>,
    pub code: Option<String>,
}
pub type Reply = Option<Result<Found, String>>;

impl Found {
    pub fn new(area: &'static str, read_as: impl Into<String>) -> Found {
        Found { reading: Reading { area, text: crate::page::plain(&read_as.into()), ..Default::default() }, answer: None, cards: vec![], subjects: vec![], related: vec![], code: None }
    }
    /// An answer worked out exactly with a standard formula or definition.
    pub fn exact(area: &'static str, read_as: impl Into<String>, title: &str, v: &Expr, reason: &str) -> Found {
        let v = neat(v);
        Found::new(area, read_as).answer(title, vec![Piece::from(&v)], Grade::EXACT, reason).value(&v)
    }
    pub fn answer(mut self, title: &str, lines: Vec<Piece>, grade: Grade, reason: impl Into<String>) -> Found {
        self.answer = Some(Answer { title: title.into(), lines, value: None, decimal: None, unit: None, grade, reason: reason.into(), conditions: vec![] });
        self
    }
    /// The value behind the headline, and its decimal form if that says more.
    pub fn value(mut self, v: &Expr) -> Found {
        if let Some(a) = &mut self.answer {
            a.value = Some(v.clone());
            a.decimal = decimal(v, 10);
        }
        self
    }
    /// The unit goes after the result, as in "25π cm²".
    pub fn unit(mut self, u: &str) -> Found {
        if let (Some(a), false) = (&mut self.answer, u.is_empty()) {
            a.unit = Some(u.into());
        }
        self
    }
    pub fn when(mut self, c: impl IntoIterator<Item = Piece>) -> Found {
        if let Some(a) = &mut self.answer {
            a.conditions.extend(c);
        }
        self
    }
    pub fn math(mut self, e: &Expr) -> Found {
        self.reading.math = Some(e.clone());
        self
    }
    /// How the text was taken where it could mean something else.
    pub fn as_usual(mut self, t: impl Into<String>) -> Found {
        self.reading.conventions.push(t.into());
        self
    }
    pub fn or(mut self, text: impl Into<String>, query: impl Into<String>) -> Found {
        self.reading.others.push(Link::new(text, query));
        self
    }
    pub fn card(mut self, id: &'static str, title: &str, body: Body) -> Found {
        self.cards.push(Card::new(id, title, body));
        self
    }
    pub fn steps(self, v: Vec<Step>) -> Found {
        if v.is_empty() { self } else { self.card("steps", "Working", Body::Steps(v)) }
    }
    pub fn note(mut self, t: impl Into<String>) -> Found {
        match self.cards.iter_mut().find_map(|c| if let Body::Notes(v) = &mut c.body { Some(v) } else { None }) {
            Some(v) => v.push(t.into()),
            None => self.cards.push(Card::new("notes", "Good to know", Body::Notes(vec![t.into()]))),
        }
        self
    }
    pub fn rows(self, id: &'static str, title: &str, v: Vec<Row>) -> Found {
        if v.is_empty() { self } else { self.card(id, title, Body::Rows(v)) }
    }
    pub fn table(self, title: &str, head: &[&str], rows: Vec<Vec<String>>) -> Found {
        self.card("table", title, Body::Table { head: head.iter().map(|h| h.to_string()).collect(), rows })
    }
    pub fn about(mut self, s: Subject) -> Found {
        self.subjects.push(s);
        self
    }
    pub fn ask_next<S: Into<String>>(mut self, v: impl IntoIterator<Item = S>) -> Found {
        self.related.extend(v.into_iter().map(Into::into));
        self
    }
    pub fn code(mut self, t: impl Into<String>) -> Found {
        self.code = Some(t.into());
        self
    }
}
impl Row {
    pub fn new(label: impl Into<String>, value: impl Into<Piece>, grade: Grade) -> Row {
        Row { label: label.into(), value: value.into(), grade, query: None }
    }
    pub fn ask(mut self, q: impl Into<String>) -> Row {
        self.query = Some(q.into());
        self
    }
}

// ---------- values ----------
/// An exact constant or formula in its simplest usual form. Typed decimals stay exact numbers.
pub fn neat(e: &Expr) -> Expr {
    let e = canon(&undecimal(e));
    let s = sp::simplify(&e);
    if s.leaves() <= e.leaves() { s } else { e }
}
/// 2.5 as the exact 5/2
pub fn undecimal(e: &Expr) -> Expr {
    sp::map(e, &|t| if let quod_expr::Node::Dec(r, _) = t.node() { Some(Expr::rat(r.clone())) } else { None })
}
/// Short decimal digits, only where they add something to the exact form.
pub fn decimal(v: &Expr, digits: usize) -> Option<String> {
    if v.as_i64().is_some() || v.as_int().is_some() || !v.variables().is_empty() || v.is_list() || v.head_name().is_some_and(|h| matches!(h, "Equal" | "And" | "Or" | "Rule")) {
        return None;
    }
    if v.as_int().is_some() {
        return None;
    }
    Some(short(v, digits)).filter(|d| !d.is_empty() && *d != v.to_string())
}
/// A real constant to so many significant digits, without trailing zeros. Empty if it has none.
pub fn short(v: &Expr, digits: usize) -> String {
    if let Some(n) = v.as_int().filter(|n| n.to_string().len() < 22) {
        return n.to_string();
    }
    let Some(d) = quod_bridge::reply::decimals(v, digits) else {
        return quod_special::decimal_expr(v, digits).map(|d| d.to_expr().map_or(d.to_string(), |e| plain(&e.to_string()))).unwrap_or_default();
    };
    plain(&d.to_string())
}
/// Whether `digits` digits are all there are.
pub fn all_digits(r: &quod_num::Rat, digits: usize) -> bool {
    crate::numbers::finite(r) && crate::numbers::plain(r).chars().filter(char::is_ascii_digit).collect::<String>().trim_matches('0').len() <= digits
}
/// 1.2500*10^3 as 1250, 1.20*^-9 as 1.2 × 10^-9
fn plain(t: &str) -> String {
    let (m, e) = match t.find("*^").map(|k| (k, 2)).or(t.find("*10^").map(|k| (k, 4))).or(t.find('e').map(|k| (k, 1))) {
        Some((k, n)) => (&t[..k], t[k + n..].trim_matches(['(', ')']).parse::<i32>().unwrap_or(0)),
        None => (t, 0),
    };
    let m = m.split('`').next().unwrap_or(m);
    let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m };
    if e == 0 { m.into() } else { format!("{m} × 10^{e}") }
}
/// 7 is prime, x^2 is not negative: a call as an expression
pub fn call(h: &str, a: &[&Expr]) -> Expr {
    Expr::call(h, a.iter().map(|e| (*e).clone()).collect())
}
pub fn equals(a: &Expr, b: &Expr) -> Expr {
    call("Equal", &[a, b])
}
pub fn half() -> Expr {
    Expr::frac(1, 2)
}
pub fn pi() -> Expr {
    s("Pi")
}
pub fn point(p: &[Expr]) -> String {
    format!("({})", p.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(", "))
}
/// Can this be shown to be positive?
pub fn is_positive(e: &Expr) -> bool {
    numeric::sign_real(e) == Some(1)
}
pub fn is_negative(e: &Expr) -> bool {
    numeric::sign_real(e) == Some(-1)
}

// ---------- measures ----------
/// A number with an optional unit of length: 5, sqrt(2), 5 cm, 5 feet 7 inches.
#[derive(Clone, Debug, PartialEq)]
pub struct Length {
    pub v: Expr,
    pub unit: String,
}
pub fn length(t: &str) -> Option<Length> {
    let t = t.trim().trim_end_matches('.');
    if let Some(v) = crate::words::constant(t) {
        return Some(Length { v: canon(&undecimal(&v)), unit: String::new() });
    }
    let k = t.rfind(|c: char| c.is_ascii_digit() || c == ')')? + 1;
    let v = crate::words::constant(&t[..k])?;
    let u = t[k..].trim();
    let c = units::convert(&quod_num::Rat::one(), u, "m")?.ok()?;
    Some(Length { v: canon(&undecimal(&v)), unit: c.from })
}
/// Bring lengths to one unit, that of the first one that has any.
pub fn together(ls: &[Length]) -> Option<(Vec<Expr>, String)> {
    let Some(unit) = ls.iter().map(|l| l.unit.clone()).find(|u| !u.is_empty()) else { return Some((ls.iter().map(|l| l.v.clone()).collect(), String::new())) };
    let v = ls.iter().map(|l| {
        if l.unit == unit {
            return Some(l.v.clone());
        }
        // A bare number beside 5 cm: nobody can say what it measures
        if l.unit.is_empty() {
            return None;
        }
        let c = units::convert(&quod_num::Rat::one(), &l.unit, &unit)?.ok()?;
        Some(canon(&quod_engine::arith::mul(&l.v, &Expr::rat(c.value))))
    });
    Some((v.collect::<Option<_>>()?, unit))
}
/// cm² for an area, cm³ for a volume
pub fn unit_power(u: &str, n: u32) -> String {
    match (u, n) {
        ("", _) => String::new(),
        (u, 2) => format!("{u}²"),
        (u, 3) => format!("{u}³"),
        (u, _) => u.into(),
    }
}
/// An angle as an exact number of radians: 30 degrees, pi/6, 0.5 radians. A bare number is degrees.
pub fn angle(t: &str) -> Option<Expr> {
    let t = t.trim().replace('°', " degrees");
    for (w, deg) in [("degrees", true), ("degree", true), ("deg", true), ("radians", false), ("rad", false)] {
        if let Some(n) = t.strip_suffix(w) {
            let v = undecimal(&crate::words::constant(n)?);
            return Some(if deg { from_degrees(&v) } else { canon(&v) });
        }
    }
    let v = undecimal(&crate::words::constant(&t)?);
    Some(if v.contains(&pi()) { canon(&v) } else { from_degrees(&v) })
}
pub fn from_degrees(v: &Expr) -> Expr {
    canon(&Expr::call("Times", vec![v.clone(), pi(), Expr::frac(1, 180)]))
}
/// Radians as words in degrees: exact where that is short, else rounded and marked as such.
pub fn degrees(v: &Expr) -> String {
    let d = neat(&Expr::call("Times", vec![v.clone(), i(180), Expr::call("Power", vec![pi(), i(-1)])]));
    if d.as_rat().is_some_and(|r| all_digits(&r, 10)) { format!("{}°", short(&d, 10)) } else { format!("≈ {}°", short(&d, 8)) }
}
