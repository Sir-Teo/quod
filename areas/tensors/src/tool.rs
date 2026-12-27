//! Asking the kernel, and saying things.
use quod_area::draw::num;
use quod_area::{Basis, Cx, No, Out, R};
use quod_expr::Expr;

pub fn done(v: Expr) -> R {
    Ok(Out::Done(v))
}
pub fn call(name: &str, a: &[&Expr]) -> Expr {
    Expr::call(name, a.iter().map(|x| (*x).clone()).collect())
}
/// The parts of a list.
pub fn part(e: &Expr) -> Vec<Expr> {
    (0..e.len()).filter_map(|k| e.at(k)).collect()
}
pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
/// Figures with a sentence above them.
pub fn findings(name: &str, a: &[Expr], says: String, rest: Vec<(&str, Expr)>) -> R {
    let v = [("Says", s(says))].into_iter().chain(rest).map(|(k, v)| rule(k, v)).collect();
    done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(name, a.to_vec())]), Expr::list(v)]))
}
/// The expression `text` with these for its names. Names of two small letters are used for that, `ff`, so none is a constant.
pub fn put(text: &str, with: &[(&str, &Expr)]) -> Expr {
    let e = quod_expr::parse(text).unwrap_or_else(|_| panic!("{text} cannot be read"));
    e.rebuild_with(&|t| t.as_sym().and_then(|s| with.iter().find(|w| w.0 == s.name())).map(|w| w.1.clone()), &mut |t| t)
}
/// The value of this, in silence, because notes about the letters of a step belong to nobody.
pub fn ask(cx: &mut Cx, text: &str, with: &[(&str, &Expr)]) -> R<Expr> {
    let e = put(text, with);
    if let Some(v) = cx.quietly(&e, 40_000_000)? { return Ok(v) }
    match cx.attempt(&e, 40_000_000)? { Ok(e) => Ok(e), Err(why) => cx.refuse(No::Unsupported, why) }
}
/// Every entry by itself, because a list in which the letter is missing has the derivative 0 and no list of zeros.
pub fn slope(cx: &mut Cx, f: &Expr, x: &Expr) -> R<Expr> {
    if f.is_list() { return Ok(Expr::list(part(f).iter().map(|e| slope(cx, e, x)).collect::<R<_>>()?)) }
    if !f.contains(x) { return Ok(Expr::from(0)) }
    ask(cx, "D[ff, xx]", &[("ff", f), ("xx", x)])
}
pub fn zero(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r.is_zero()) || e.as_real() == Some(0.0)
}
pub fn value(cx: &mut Cx, e: &Expr) -> Option<f64> {
    num(e).or_else(|| num(&cx.quietly(&call("N", &[e]), 3_000_000).ok()??))
}
/// Is there a machine number in it? Then the answer is no better than one.
pub fn rough(cx: &mut Cx, e: &Expr) {
    if e.any(&mut |t| t.as_real().is_some()) { cx.rests_on(Basis::Machine); }
}
/// Radians as degrees: exactly where that is a plain number, else as a decimal.
pub fn degrees(cx: &mut Cx, a: &Expr) -> R<Option<Expr>> {
    let d = ask(cx, "Simplify[180 aa / Pi]", &[("aa", a)])?;
    if d.as_rat().is_some() { return Ok(Some(d)) }
    Ok(value(cx, a).map(|x| { cx.rests_on(Basis::Machine); let x = x.to_degrees(); Expr::real(if (x - x.round()).abs() < 1e-12 * x.abs().max(1.0) { x.round() } else { x }) }))
}
pub fn unit_deg(d: Expr) -> Expr {
    Expr::call("Quantity", vec![d, Expr::str("deg")])
}
/// 53.13, for a sentence
pub fn short(cx: &mut Cx, d: &Expr) -> String {
    value(cx, d).map_or(d.to_string(), quod_area::forms::figure)
}
