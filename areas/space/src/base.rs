//! What all files here need: rows of the tables, names, numbers, days.
use quod_area::unit::{exact, quantity};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

/// The rows of a table without its first line, which names the source.
pub fn rows(t: &'static str) -> impl Iterator<Item = [&'static str; 12]> + Clone {
    t.lines().skip(1).map(|l| { let mut c = l.split('\t'); std::array::from_fn(|_| c.next().unwrap_or("")) })
}
pub fn plain(t: &str) -> String {
    let t = fold(t).replace(['\'', '\u{2019}'], "").replace(['-', '\u{2013}', '.', ',', '/', '(', ')', '"', '?'], " ");
    let w: Vec<&str> = t.split_whitespace().collect();
    if w.len() > 1 && w[0] == "the" { w[1..].join(" ") } else { w.join(" ") }
}
pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn text(t: impl AsRef<str>) -> Expr {
    Expr::str(t.as_ref())
}
pub fn rule(k: impl AsRef<str>, v: Expr) -> Expr {
    Expr::call("Rule", vec![text(k), v])
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
/// A figure of a table with its unit.
pub fn sized(t: &str, unit: &str) -> Expr {
    quantity(exact(t).unwrap_or(Expr::null()), unit)
}
/// Rounded to so many digits that count, because the tables give no more.
pub fn round(x: f64, digits: i32) -> Expr {
    if x == 0.0 || !x.is_finite() { return Expr::from(0) }
    let p = digits - 1 - x.abs().log10().floor() as i32;
    let t = if p <= 0 { format!("{:.0}{}", (x * 10f64.powi(p)).round(), "0".repeat(-p as usize)) } else { format!("{x:.*}", p as usize) };
    exact(&t).unwrap_or(Expr::null())
}
pub fn about(x: f64, digits: i32, unit: &str) -> Expr {
    quantity(round(x, digits), unit)
}
pub fn source(cx: &mut Cx, who: &str, what: &str, licence: &str) {
    let mut s = Source::new(who, what);
    (s.licence, s.retrieved) = (licence.into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}
pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub fn day_text([y, m, d]: [i64; 3]) -> String {
    format!("{d} {} {y}", MONTHS[(m as usize + 11) % 12])
}
/// `1969-07-16` of a table.
pub fn day_of(t: &str) -> Option<[i64; 3]> {
    let mut p = t.split('-').map(|x| x.parse().ok());
    Some([p.next()??, p.next()??, p.next()??])
}
pub fn date(d: [i64; 3]) -> Expr {
    Expr::call("DateObject", vec![Expr::ints(d.to_vec())])
}
/// The first three numbers of a date that came as an argument.
pub fn given(cx: &Cx, e: &Expr) -> R<[i64; 3]> {
    match e.args_of("DateObject").and_then(|a| a.first()).map(|l| l.args().iter().filter_map(Expr::as_i64).collect::<Vec<_>>()).unwrap_or_default()[..] {
        [y, m, d, ..] => Ok([y, m, d]),
        _ => cx.refuse(No::Input, "This needs a day, such as 24 december 2026"),
    }
}
/// The Julian day of midnight in universal time, and back.
pub fn julian([y, m, d]: [i64; 3]) -> f64 {
    let (y, m) = if m > 2 { (y, m) } else { (y - 1, m + 12) };
    let b = 2 - y.div_euclid(100) + y.div_euclid(400);
    (365.25 * (y + 4716) as f64).floor() + (30.6001 * (m + 1) as f64).floor() + (d + b) as f64 - 1524.5
}
pub fn civil(jd: f64) -> [i64; 3] {
    let z = (jd + 0.5).floor() as i64;
    let a = ((z as f64 - 1867216.25) / 36524.25).floor() as i64;
    let b = z + 1 + a - a.div_euclid(4) + 1524;
    let c = ((b as f64 - 122.1) / 365.25).floor() as i64;
    let d = (365.25 * c as f64).floor() as i64;
    let e = ((b - d) as f64 / 30.6001).floor() as i64;
    let m = if e < 14 { e - 1 } else { e - 13 };
    [if m > 2 { c - 4716 } else { c - 4715 }, m, b - d - (30.6001 * e as f64).floor() as i64]
}
pub fn year(cx: &Cx, e: &Expr, from: i64, to: i64) -> R<i64> {
    let y = e.as_i64().or_else(|| given(cx, e).ok().map(|d| d[0]));
    match y.filter(|y| (from..=to).contains(y)) {
        Some(y) => Ok(y),
        None => cx.refuse(No::Input, say!("This needs a year from {from} to {to}", from, to)),
    }
}
/// How many were asked for, between 1 and `most`.
pub fn count(cx: &Cx, e: &Expr, most: usize) -> R<usize> {
    match e.as_i64().and_then(|n| usize::try_from(n).ok()).filter(|n| (1..=most).contains(n)) {
        Some(n) => Ok(n),
        None => cx.refuse(No::Input, say!("Ask for 1 to {most} of them", most = most as i64)),
    }
}
pub fn float(e: &Expr) -> Option<f64> {
    quod_area::draw::num(e)
}
/// The size of a quantity in metres, seconds, kelvin and so on.
pub fn si(e: &Expr) -> Option<f64> {
    let u = quod_area::unit::of(e)?;
    Some(float(e.args().first()?)? * u.factor.to_f64() * std::f64::consts::PI.powi(u.pi) + u.zero.to_f64())
}
