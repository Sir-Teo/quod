//! Bonds, options and living on savings. Whoever acts on such a figure can lose money, so these wait for a reader from the
//! field: `lib.rs` marks them so.
use crate::ask::price;
use crate::past::round;
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn numbers<const N: usize>(cx: &Cx, a: &[Expr]) -> R<[f64; N]> {
    let one = |e: &Expr| match e.args_of("Quantity") { Some([v, u]) if u.as_str() == Some("%") => Some(v.as_rat()?.to_f64() / 100.0), _ => Some(price(e)?.0.to_f64()) };
    let v: Option<Vec<f64>> = a.iter().take(N).map(one).collect();
    match v.and_then(|v| v.try_into().ok()) { Some(v) => Ok(v), None => cx.refuse(No::Input, "This needs numbers written out") }
}
fn cents(cx: &Cx, x: f64, like: &Expr) -> R<Expr> {
    match Rat::from_f64(x) { Some(r) => Ok(quantity(Expr::rat(round(&r, 2)), &price(like).map_or(String::new(), |p| p.1))), None => cx.refuse(No::Undefined, "These values give no finite amount") }
}
fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn bond(cx: &mut Cx, a: &[Expr]) -> R {
    let [coupon, years, y, face, per] = numbers::<5>(cx, a)?;
    let n = years * per;
    if !(1.0..=1200.0).contains(&n) || n.fract() != 0.0 || !(1.0..=12.0).contains(&per) || per.fract() != 0.0 { return cx.refuse(No::Input, "The time has to hold a whole number of payments, from 1 to 1200 of them") }
    let (c, i) = (face * coupon / per, y / per);
    let v = (1..=n as i32).map(|k| c / (1.0 + i).powi(k)).sum::<f64>() + face / (1.0 + i).powi(n as i32);
    cx.note(say!("On a day when a coupon has just been paid, with {p} a year and the yield counted in the same steps", p = Expr::from(per as i64)));
    Ok(Out::Done(cents(cx, v, &a[3])?))
}
pub fn option(cx: &mut Cx, a: &[Expr]) -> R {
    let [s, k, t, r, v] = numbers::<5>(cx, a)?;
    if [s, k, t, v].iter().any(|x| *x <= 0.0) { return cx.refuse(No::Input, "The prices, the time and the volatility have to be above 0") }
    let d = ((s / k).ln() + (r + v * v / 2.0) * t) / (v * t.sqrt());
    let mut cdf = |x: f64| -> R<f64> {
        let e = Expr::call("N", vec![Expr::call("Erfc", vec![Expr::real(-x / std::f64::consts::SQRT_2)])]);
        match cx.value(&e)?.as_real() { Some(p) => Ok(p / 2.0), None => cx.refuse(No::Undefined, "These values give no finite amount") }
    };
    let (p, q) = (cdf(d)?, cdf(d - v * t.sqrt())?);
    let call = s * p - k * (-r * t).exp() * q;
    let put = call - s + k * (-r * t).exp();
    cx.note("Black and Scholes: a European option on a share without dividends, with a rate that is added at every moment and a volatility that stays the same");
    Ok(Out::Done(Expr::list(vec![rule("call", cents(cx, call, &a[0])?), rule("put", cents(cx, put, &a[0])?)])))
}
pub fn savings(cx: &mut Cx, a: &[Expr]) -> R {
    let [x, r, y] = numbers::<3>(cx, a)?;
    if x <= 0.0 || !(1.0..=200.0).contains(&y) || y.fract() != 0.0 { return cx.refuse(No::Input, "This needs savings above 0 and a whole number of years, up to 200") }
    let each = if r == 0.0 { x / y } else { x * r / (1.0 - (1.0 + r).powi(-(y as i32))) };
    cx.note("One payment at the end of every year, the same each time, until nothing is left. Prices rise and returns change, and both are not in it");
    Ok(Out::Done(Expr::list(vec![rule("a year", cents(cx, each, &a[0])?), rule("a month", cents(cx, each / 12.0, &a[0])?)])))
}
