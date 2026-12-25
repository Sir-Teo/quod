//! Numbers, units and small readers that the files of this area share. All constants are CODATA 2022.
use quod_area::unit::{self, number, quantity};
use quod_area::{Cx, No, Out, R};
use quod_expr::{Expr, Source};
use quod_num::Rat;
use std::sync::Arc;

pub const C: f64 = 299_792_458.0;
pub const H: f64 = 6.626_070_15e-34;
pub const HBAR: f64 = H / std::f64::consts::TAU;
pub const EV: f64 = 1.602_176_634e-19;
pub const K: f64 = 1.380_649e-23;
pub const G: f64 = 6.674_30e-11;
pub const AVOGADRO: f64 = 6.022_140_76e23;
/// The atomic mass unit in MeV.
pub const U_MEV: f64 = 931.494_103_72;
pub const YEAR: f64 = 31_557_600.0;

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
/// `value ± error` in a unit, both exactly as they were printed.
pub fn around(v: Rat, e: Rat, u: &str) -> Expr {
    quantity(Expr::call("Around", vec![Expr::rat(v), Expr::rat(e)]), u)
}
/// In the largest of some units in which the number is not below 1, else in the last.
pub fn near(v: f64, n: usize, units: &[(&str, f64)]) -> Expr {
    let last = units.last().map_or(("", 1.0), |u| *u);
    let (u, f) = units.iter().copied().find(|u| v.abs() >= u.1 * 0.999_999).unwrap_or(last);
    of(v / f, n, u)
}
pub fn energy(j: f64, n: usize) -> Expr {
    let e = j / EV;
    if (0.1..1.0).contains(&e.abs()) { return of(e, n, "eV") }
    near(e, n, &[("TeV", 1e12), ("GeV", 1e9), ("MeV", 1e6), ("keV", 1e3), ("eV", 1.0), ("meV", 1e-3), ("µeV", 1e-6), ("neV", 1e-9)])
}
pub fn length(m: f64, n: usize) -> Expr {
    near(m, n, &[("km", 1e3), ("m", 1.0), ("cm", 1e-2), ("mm", 1e-3), ("µm", 1e-6), ("nm", 1e-9), ("pm", 1e-12), ("fm", 1e-15)])
}
pub fn time(s: f64, n: usize) -> Expr {
    near(s, n, &[("yr", YEAR), ("d", 86400.0), ("h", 3600.0), ("min", 60.0), ("s", 1.0), ("ms", 1e-3), ("µs", 1e-6), ("ns", 1e-9), ("ps", 1e-12), ("fs", 1e-15), ("as", 1e-18)])
}
pub fn percent(share: f64) -> Expr {
    of(share * 100.0, 4, "%")
}
/// A quantity in base units.
pub fn base(e: &Expr) -> Option<f64> {
    let [v, _] = e.args_of("Quantity")? else { return None };
    let u = unit::of(e)?;
    let x = quod_area::draw::num(v)? * u.factor.to_f64() * std::f64::consts::PI.powi(u.pi) + u.zero.to_f64();
    Some(x).filter(|x| x.is_finite())
}
pub fn si(cx: &Cx, e: &Expr) -> R<f64> {
    match base(e) { Some(x) => Ok(x), None => cx.refuse(No::Input, "This needs a number written out, with its unit") }
}
/// The same where 0 and less make no sense.
pub fn above(cx: &Cx, e: &Expr) -> R<f64> {
    let x = si(cx, e)?;
    if x > 0.0 { Ok(x) } else { cx.refuse(No::Input, "This has to be more than 0") }
}
pub fn plain(cx: &Cx, e: &Expr) -> R<f64> {
    match quod_area::draw::num(e) { Some(x) => Ok(x), None => cx.refuse(No::Input, "This needs a number written out") }
}
/// Is it a quantity of this kind and more than 0?
pub fn is(e: &Expr, like: &str) -> bool {
    unit::is(e) && base(e).is_some_and(|x| x > 0.0) && unit::of(e).map(|u| u.dim) == unit::unit(like).map(|u| u.dim)
}
pub fn unit_of(e: &Expr) -> &str {
    e.args_of("Quantity").and_then(|a| a[1].as_str()).unwrap_or("")
}
pub fn source(cx: &mut Cx, who: &str, what: String, licence: &str) {
    let mut s = Source::new(who, what);
    (s.licence, s.retrieved) = (licence.into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}
/// Small letters, without an article in front.
pub fn low(t: &str) -> String {
    let t = quod_area::fold(t.trim().trim_end_matches('?').trim());
    ["the ", "a ", "an "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t).trim().to_string()
}
/// The call that shows everything about one thing, or what it gives: a list that begins with this.
pub fn is_facts(e: &Expr, call: &str, first: &str) -> bool {
    e.args_of(call).is_some_and(|a| a.len() == 1) || e.args_of("List").and_then(|l| l.first()?.args_of("Rule")?[0].as_str()).is_some_and(|t| t == first)
}
