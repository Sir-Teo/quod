//! Wires and cables. A mistake here can start a fire or kill, so every entry that uses this waits for an electrician.
use crate::read::{above, list, rule};
use quod_area::unit::quantity;
use quod_area::{Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// The resistance of a metre with a cross-section of 1 mm², in ohm at 20 °C.
fn metal_ohms(e: &Expr) -> Rat {
    // IEC 60889 has 28.264 nΩ m for hard-drawn aluminium
    if e.as_str() == Some("aluminium") { Rat::frac(28264, 1_000_000) } else { Rat::frac(1, 58) }
}
pub fn metal(t: &str) -> Option<Expr> {
    match t.trim().to_lowercase().as_str() { "copper" | "cu" => Some(Expr::str("copper")), "aluminium" | "aluminum" => Some(Expr::str("aluminium")), _ => None }
}
pub fn is_metal(e: &Expr) -> bool {
    matches!(e.as_str(), Some("copper" | "aluminium"))
}
fn ohms(cx: &Cx, length: &Expr, area: &Expr, metal: &Expr) -> R<Rat> {
    Ok(&(&above(cx, length, "m")? * &above(cx, area, "mm^2")?.recip()) * &metal_ohms(metal))
}
pub fn resistance(cx: &mut Cx, a: &[Expr]) -> R {
    let r = ohms(cx, &a[0], &a[1], &a[2])?;
    cx.note("At 20 °C and for one way. For every degree more it has 0.4 % more");
    Ok(Out::Done(quantity(Expr::rat(r), "ohm")))
}
pub fn drop(cx: &mut Cx, a: &[Expr]) -> R {
    let r = &ohms(cx, &a[0], &a[1], &Expr::str("copper"))? * &Rat::from(2);
    let u = &r * &above(cx, &a[2], "A")?;
    // 50 degrees more, by 0.393 % each
    let hot = &(&(&u * &Rat::frac(11965, 10000)) * &Rat::from(10)) + &Rat::frac(1, 2);
    cx.note("Direct current, or one phase with a load that only warms up, in copper. The length is one way and counts twice. A cable at 70 °C loses a fifth more. Whether a cable may carry this current is another question");
    Ok(Out::Done(list(vec![rule("voltage drop at 20 °C", quantity(Expr::rat(u), "V")), rule("with a hot cable", quantity(Expr::rat(&Rat::from(hot.floor()) * &Rat::frac(1, 10)), "V"))])))
}
/// `12 awg`, `awg 24`, `2/0 awg`: 0 is 1/0, -1 is 2/0.
pub fn gauge(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    let n = low.strip_prefix("awg").or_else(|| low.strip_suffix("awg")).or_else(|| low.strip_suffix("gauge"))?.trim();
    let n = match n.strip_suffix("/0") { Some(k) => 1 - k.parse::<i64>().ok()?, None => n.parse().ok()? };
    (-3..=40).contains(&n).then(|| Expr::from(n))
}
pub fn is_gauge(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (-3..=40).contains(&n))
}
pub fn said_gauge(e: &Expr) -> String {
    match e.as_i64() { Some(n) if n < 1 => format!("{}/0 AWG", 1 - n), _ => format!("{e} AWG") }
}
pub fn gauge_size(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64() else { return cx.refuse(No::Input, "The gauge has to be a number from 4/0 to 40") };
    let d = 0.127 * 92f64.powf((36 - n) as f64 / 39.0);
    // Three digits, as tables have them
    let round = |x: f64| { let k = 10f64.powi(2 - x.log10().floor() as i32); Rat::from_f64((x * k).round()).map(|r| &r * &Rat::from(10).pow(-(k.log10().round() as i64))).unwrap_or_else(Rat::zero) };
    cx.note("Of the bare metal of one solid wire, rounded to three digits. It does not say how much current it may carry");
    Ok(Out::Done(list(vec![rule("diameter", quantity(Expr::rat(round(d)), "mm")), rule("cross-section", quantity(Expr::rat(round(std::f64::consts::PI / 4.0 * d * d)), "mm^2"))])))
}
