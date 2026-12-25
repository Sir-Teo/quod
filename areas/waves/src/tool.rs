//! Numbers, units and small readers that the files of this area share.
use quod_area::unit::{self, number, quantity};
use quod_area::{Cx, No, Out, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

pub const C: f64 = 299_792_458.0;

pub fn done(v: Expr) -> R {
    Ok(Out::Done(v))
}
pub fn text(t: impl Into<String>) -> Expr {
    Expr::str(t.into())
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
/// To so many digits that count.
pub fn digits(v: f64, n: usize) -> Expr {
    number(&format!("{:.*e}", n - 1, v)).map_or(Expr::real(v), Expr::rat)
}
pub fn of(v: f64, n: usize, u: &str) -> Expr {
    quantity(digits(v, n), u)
}
/// In the largest of some units in which the number is not below 1, else in the last.
pub fn near(v: f64, n: usize, units: &[(&str, f64)]) -> Expr {
    let last = units.last().map_or(("", 1.0), |u| *u);
    let (u, f) = units.iter().copied().find(|u| v.abs() >= u.1 * 0.999_999).unwrap_or(last);
    of(v / f, n, u)
}
pub fn length(m: f64, n: usize) -> Expr {
    near(m, n, &[("km", 1e3), ("m", 1.0), ("cm", 1e-2), ("mm", 1e-3), ("µm", 1e-6), ("nm", 1e-9), ("pm", 1e-12)])
}
pub fn hertz(f: f64, n: usize) -> Expr {
    near(f, n, &[("EHz", 1e18), ("PHz", 1e15), ("THz", 1e12), ("GHz", 1e9), ("MHz", 1e6), ("kHz", 1e3), ("Hz", 1.0)])
}
/// An angle in radians, shown in degrees.
pub fn degrees(a: f64, n: usize) -> Expr {
    of(a.to_degrees(), n, "deg")
}
pub fn percent(share: f64, n: usize) -> Expr {
    of(share * 100.0, n, "%")
}
/// A quantity in base units; a plain number stands for itself.
pub fn si(cx: &Cx, e: &Expr) -> R<f64> {
    let x = match e.args_of("Quantity") {
        Some([v, _]) => unit::of(e).and_then(|u| Some(quod_area::draw::num(v)? * u.factor.to_f64() * std::f64::consts::PI.powi(u.pi) + u.zero.to_f64())),
        _ => quod_area::draw::num(e),
    };
    match x.filter(|x| x.is_finite()) { Some(x) => Ok(x), None => cx.refuse(No::Input, "This needs a number written out, with its unit") }
}
pub fn above(cx: &Cx, e: &Expr) -> R<f64> {
    let x = si(cx, e)?;
    if x > 0.0 { Ok(x) } else { cx.refuse(No::Input, "This has to be more than 0") }
}
/// A quantity of the same kind as this unit.
pub fn is(e: &Expr, like: &str) -> bool {
    unit::is(e) && unit::of(e).map(|u| u.dim) == unit::unit(like).map(|u| u.dim)
}
/// Small letters, without an article in front.
pub fn low(t: &str) -> String {
    let t = quod_area::fold(t.trim().trim_end_matches('?').trim());
    ["the ", "a ", "an "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t).trim().to_string()
}
pub fn source(cx: &mut Cx, title: &str, detail: String, licence: &str) {
    let mut s = Source::new(title, detail);
    (s.licence, s.retrieved) = (licence.into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}
