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

/// The value of a name in `{"FaceValue" -> 1000, ...}` or `{FaceValue -> 1000}`.
fn named(l: &Expr, name: &str) -> Option<f64> {
    let v = l.args_of("List")?.iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(name) || r[0].is_sym(name)).map(|r| &r[1])?;
    match v.args_of("Quantity") { Some([x, u]) if u.as_str() == Some("%") => Some(x.as_rat()?.to_f64() / 100.0), _ => v.as_rat().map(|r| r.to_f64()).or(v.as_real()).or_else(|| Some(price(v)?.0.to_f64())) }
}
fn need(cx: &Cx, l: &Expr, name: &'static str) -> R<f64> {
    match named(l, name).filter(|x| x.is_finite()) { Some(x) => Ok(x), None => cx.refuse(No::Input, say!("The value of {name} is missing", name)) }
}
pub fn named_bond(cx: &mut Cx, a: &[Expr]) -> R {
    let (face, coupon, years) = (need(cx, &a[0], "FaceValue")?, need(cx, &a[0], "Coupon")?, need(cx, &a[0], "Maturity")?);
    let (step, y, from) = (named(&a[0], "CouponInterval").unwrap_or(1.0), need(cx, &a[1], "InterestRate")?, named(&a[1], "Settlement").unwrap_or(0.0));
    let n = (years - from) / step;
    if step <= 0.0 || step > 1.0 || y <= -1.0 || !(0.5..=1200.0).contains(&n) || (n - n.round()).abs() > 1e-9 {
        return cx.refuse(No::Input, "Between settlement and maturity there has to be a whole number of coupon intervals, from 1 to 1200 of them");
    }
    let v = (1..=n.round() as i32).map(|k| face * coupon * step / (1.0 + y * step).powi(k)).sum::<f64>() + face / (1.0 + y * step).powi(n.round() as i32);
    cx.note("On a day when a coupon has just been paid, with the yield counted in the same steps as the coupons");
    Ok(Out::Done(Expr::real(v)))
}
pub fn named_option(cx: &mut Cx, a: &[Expr]) -> R {
    let kind: Vec<&str> = a[0].args().iter().filter_map(Expr::as_str).collect();
    let put = match kind[..] { ["European", "Call"] | ["Call"] => false, ["European", "Put"] | ["Put"] => true, _ => return cx.refuse(No::Unsupported, "Only the European call and put have a formula here") };
    let (k, t) = (need(cx, &a[1], "StrikePrice")?, need(cx, &a[1], "Expiration")?);
    let (s, r, v, d) = (need(cx, &a[2], "CurrentPrice")?, need(cx, &a[2], "InterestRate")?, need(cx, &a[2], "Volatility")?, named(&a[2], "Dividend").unwrap_or(0.0));
    if [s, k, t, v].iter().any(|x| *x <= 0.0) { return cx.refuse(No::Input, "The prices, the time and the volatility have to be above 0") }
    let x = ((s / k).ln() + (r - d + v * v / 2.0) * t) / (v * t.sqrt());
    let sign = if put { -1.0 } else { 1.0 };
    let mut cdf = |x: f64| -> R<f64> {
        let e = Expr::call("N", vec![Expr::call("Erfc", vec![Expr::real(-x / std::f64::consts::SQRT_2)])]);
        match cx.value(&e)?.as_real() { Some(p) => Ok(p / 2.0), None => cx.refuse(No::Undefined, "These values give no finite amount") }
    };
    let (p, q) = (cdf(sign * x)?, cdf(sign * (x - v * t.sqrt()))?);
    cx.note("Black and Scholes: a European option, with a rate that is added at every moment and a volatility that stays the same");
    Ok(Out::Done(Expr::real(sign * (s * (-d * t).exp() * p - k * (-r * t).exp() * q))))
}
