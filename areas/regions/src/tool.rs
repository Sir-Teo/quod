//! Asking the kernel, and lists of points with their unit.
use quod_area::draw::num;
use quod_area::{say, unit, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

pub type Q = [Rat; 2];
pub fn done(v: Expr) -> R {
    Ok(Out::Done(v))
}
pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn call(h: &str, v: Vec<Expr>) -> Expr {
    Expr::call(h, v)
}
/// The elements, also of a list that is kept packed.
pub fn part(e: &Expr) -> Vec<Expr> {
    if e.is_list() { (0..e.len()).filter_map(|k| e.at(k)).collect() } else { vec![] }
}
/// The value of `text` with these for its names, which have two small letters so that none is a constant.
pub fn ask(cx: &mut Cx, text: &str, with: &[(&str, &Expr)]) -> R<Expr> {
    let e = quod_expr::parse(text).unwrap_or_else(|_| panic!("{text} cannot be read"));
    cx.value(&e.rebuild_with(&|t| t.as_sym().and_then(|s| with.iter().find(|w| w.0 == s.name())).map(|w| w.1.clone()), &mut |t| t))
}
/// A constant as a machine number.
pub fn value(cx: &mut Cx, e: &Expr) -> Option<f64> {
    num(e).or_else(|| num(&cx.quietly(&call("N", vec![e.clone()]), 3_000_000).ok()??)).filter(|x| x.is_finite())
}
/// `Sqrt[r]`, exactly.
pub fn root(cx: &mut Cx, r: &Rat) -> R<Expr> {
    cx.value(&call("Sqrt", vec![Expr::rat(r.clone())]))
}
pub fn rough(cx: &mut Cx, on: bool) {
    if on { cx.rests_on(Basis::Machine) }
}
/// A number that came from machine numbers is given back as one.
pub fn back(r: Rat, rough: bool) -> Expr {
    if rough { Expr::real(r.to_f64()) } else { Expr::rat(r) }
}

/// Points with two or three coordinates as fractions, all in the unit of the first one. A machine number is taken at its exact
/// value, so that no decision about these points is a matter of rounding; the result is called a machine number all the same.
pub struct Spots {
    pub p: Vec<Vec<Rat>>,
    pub unit: String,
    pub rough: bool,
    /// Something like Sqrt[2] had to be rounded: a point on a border can come to lie beside it
    pub rounded: bool,
}
impl Spots {
    pub fn flat(&self) -> Vec<Q> {
        self.p.iter().map(|p| [p[0].clone(), p[1].clone()]).collect()
    }
    /// A length, an area (2) or a volume (3) in the unit of these points.
    pub fn with(&self, v: Expr, power: u32) -> Expr {
        unit::quantity(v, &match (self.unit.as_str(), power) { ("", _) => String::new(), (u, 1) => u.into(), (u, k) => format!("{u}^{k}") })
    }
    pub fn point(&self, p: &[Rat]) -> Expr {
        list(p.iter().map(|x| self.with(back(x.clone(), self.rough), 1)).collect())
    }
    /// As a point among these: the same unit and as many coordinates.
    pub fn also(&mut self, cx: &mut Cx, e: &Expr) -> R<Vec<Rat>> {
        let mut o = spots(cx, &list(vec![e.clone()]))?;
        let p = o.p.remove(0);
        if p.len() != self.p[0].len() { return cx.refuse(No::Input, "Some of these points have two coordinates and others three") }
        self.rough |= o.rough;
        self.rounded |= o.rounded;
        if o.unit == self.unit { return Ok(p) }
        let k = factor(cx, &o.unit, &self.unit)?;
        Ok(p.iter().map(|x| x * &k).collect())
    }
}
fn factor(cx: &Cx, from: &str, to: &str) -> R<Rat> {
    if from.is_empty() || to.is_empty() { return cx.refuse(No::Input, "Some of these coordinates have a unit and others have none") }
    match (unit::unit(from), unit::unit(to)) {
        (Some(a), Some(b)) if a.dim == b.dim && a.root == 1 && b.root == 1 && a.pi == b.pi => Ok(&a.factor / &b.factor),
        _ => cx.refuse(No::Input, say!("{from} and {to} cannot stand in one plan", from, to)),
    }
}
/// `{{0, 0}, {30, 0}}` or the same with lengths.
pub fn spots(cx: &mut Cx, e: &Expr) -> R<Spots> {
    let mut out = Spots { p: vec![], unit: String::new(), rough: false, rounded: false };
    cx.spend(200 * e.len() as u64)?;
    let mut first = true;
    for q in part(e) {
        let mut p = vec![];
        for x in part(&q) {
            let (v, u) = match x.args_of("Quantity") { Some([v, u]) => (v.clone(), u.as_str().unwrap_or("").to_string()), _ => (x.clone(), String::new()) };
            let r = match v.as_rat() {
                Some(r) => r,
                None => {
                    out.rough = true;
                    out.rounded |= v.as_real().is_none();
                    match value(cx, &v).and_then(Rat::from_f64) { Some(r) => r, None => return cx.refuse(No::Input, say!("{this} is not a number that a point can have", this = v.to_string())) }
                }
            };
            if first { out.unit = u.clone(); first = false }
            p.push(if u == out.unit { r } else { &r * &factor(cx, &u, &out.unit)? });
        }
        if out.p.first().is_some_and(|q| q.len() != p.len()) || !(2..=3).contains(&p.len()) { return cx.refuse(No::Input, "Every point needs two coordinates, or every one needs three") }
        out.p.push(p);
    }
    if out.p.is_empty() { return cx.refuse(No::Input, "There is no point in this list") }
    Ok(out)
}
/// Points in a plane.
pub fn plane(cx: &mut Cx, e: &Expr) -> R<Spots> {
    let v = spots(cx, e)?;
    if v.p[0].len() == 2 { Ok(v) } else { cx.refuse(No::Input, "This is about points in a plane, with two coordinates each") }
}
/// 12.5, and 1,234.5 without the comma: a number in a sentence or beside a point.
pub fn short(x: f64) -> String {
    quod_area::forms::figure(x)
}
