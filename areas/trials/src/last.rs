//! How long things last: chances to survive, parts that depend on each other, and what can be said after a test.
use crate::read::*;
use quod_area::forms::figure;
use quod_area::{say, tails, unit, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// A time as a number: of a quantity in the unit it was given in.
fn time(e: &Expr) -> Option<(f64, String)> {
    match e.args_of("Quantity") { Some([v, u]) => Some((num(v)?, u.as_str()?.to_string())), _ => Some((num(e)?, String::new())) }
}
fn text(x: f64, u: &str) -> String {
    if u.is_empty() { figure(x) } else { format!("{} {u}", figure(x)) }
}
/// Hours are hours and plain numbers are plain numbers, but both together are a mistake.
fn ratio(cx: &mut Cx, a: &Expr, b: &Expr) -> R<f64> {
    let x = match (a.args_of("Quantity"), b.args_of("Quantity")) {
        (None, None) => num(a).zip(num(b)).map(|(a, b)| a / b),
        (Some(_), Some(_)) => unit::base(a).zip(unit::base(b)).filter(|(a, b)| a.1 == b.1).and_then(|(a, b)| Some(num(&cx.value(&a.0).ok()?)? / num(&cx.value(&b.0).ok()?)?)),
        _ => None,
    };
    match x { Some(x) if x >= 0.0 && x.is_finite() => Ok(x), _ => cx.refuse(No::Input, "Give both times with a unit or both without, and none below 0") }
}
pub fn weibull(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = num(&a[1]).filter(|k| *k > 0.0) else { return cx.refuse(No::Input, "The shape is a number above 0") };
    let x = ratio(cx, &a[0], &a[2])?;
    cx.note(if k < 1.0 { "With a shape below 1 things fail less and less often as they get older" } else if k > 1.0 { "With a shape above 1 things fail more and more often as they get older" } else { "With a shape of 1 the age makes no difference" });
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::real((-x.powf(k)).exp())))
}
pub fn weibull_life(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(p), Some(k), Some((scale, u))) = (num(&a[2]).filter(|p| *p > 0.0 && *p < 1.0), num(&a[0]).filter(|k| *k > 0.0), time(&a[1]).filter(|t| t.0 > 0.0)) else { return cx.refuse(No::Input, "This takes a share between 0 and 1, a shape above 0 and a time above 0") };
    cx.note(say!("After about {t} {p} have failed and the others still work", t = text(scale * (-(-p).ln_1p()).powf(1.0 / k), &u), p = percent(p)));
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(unit::quantity(Expr::real(scale * (-(-p).ln_1p()).powf(1.0 / k)), &u)))
}
fn parts(cx: &mut Cx, e: &Expr) -> R<Vec<Rat>> {
    cx.spend(300 * e.len() as u64)?;
    if e.any(&mut |t| t.as_real().is_some()) { cx.rests_on(Basis::Machine) }
    match (0..e.len()).map(|k| exact(&e.at(k)?).filter(|r| !r.is_neg() && *r <= Rat::one())).collect::<Option<Vec<_>>>() { Some(v) if !v.is_empty() && v.len() <= 60 => Ok(v), _ => cx.refuse(No::Input, "Give 1 to 60 parts, each with its chance to work, from 0 to 1") }
}
const APART: &str = "This holds if the parts fail independently of each other. Something that hits all of them at once, such as heat or a power cut, makes a system much less safe than this";
pub fn chain(cx: &mut Cx, a: &[Expr]) -> R {
    let v = parts(cx, &a[0])?;
    cx.note(APART);
    Ok(Out::Done(Expr::rat(v.iter().fold(Rat::one(), |a, b| &a * b))))
}
pub fn spare(cx: &mut Cx, a: &[Expr]) -> R {
    let v = parts(cx, &a[0])?;
    cx.note(APART);
    Ok(Out::Done(Expr::rat(&Rat::one() - &v.iter().fold(Rat::one(), |a, b| &a * &(&Rat::one() - b)))))
}
pub fn some_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(k), Some(n)) = (whole(&a[0]), whole(&a[1]).filter(|n| (1..=60).contains(n))) else { return cx.refuse(No::Input, "This is for 1 to 60 equal parts") };
    let Some(r) = exact(&a[2]).filter(|r| !r.is_neg() && *r <= Rat::one()) else { return cx.refuse(No::Input, "The chance of a part to work is from 0 to 1") };
    if k < 1 || k > n { return cx.refuse(No::Input, say!("Of {n} parts 1 to {n} can be needed", n)) }
    if a[2].as_real().is_some() { cx.rests_on(Basis::Machine) }
    cx.note(APART);
    let (mut sum, mut ways) = (Rat::zero(), Rat::one());
    let q = &Rat::one() - &r;
    for j in 0..=n {
        if j >= k { sum = &sum + &(&(&ways * &r.pow(j as i64)) * &if j == n { Rat::one() } else { q.pow((n - j) as i64) }) }
        ways = &ways * &Rat::frac((n - j) as i64, j as i64 + 1);
    }
    Ok(Out::Done(Expr::rat(sum)))
}
fn certain(cx: &mut Cx, e: &Expr) -> R<f64> {
    match num(e).filter(|x| (0.5..1.0).contains(x)) { Some(x) => Ok(x), None => cx.refuse(No::Input, "How sure it is to be is a share from 50% to below 100%") }
}
/// The place above which the share `p` of a chi-square curve lies.
fn chi_place(p: f64, df: f64) -> f64 {
    tails::place(|x| tails::chi(x, df), p, 0.0, df + 40.0 * (2.0 * df).sqrt() + 100.0)
}
/// From a test that ran so long in all, with failures that come independently at the same rate.
pub fn mtbf(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((t, u)), Some(r)) = (time(&a[0]).filter(|t| t.0 > 0.0), whole(&a[1]).filter(|r| *r <= 10_000)) else { return cx.refuse(No::Input, "This takes the hours of all devices together and how many failures there were") };
    let sure = certain(cx, &a[2])?;
    let out = 1.0 - sure;
    cx.note("The hours of all devices count together: 10 of them for 100 hours are 1,000 hours. This holds while things fail by chance and at the same rate, not when they wear out");
    cx.note("A mean time between failures is no promised life: after that time only about 37% still work without a failure");
    cx.rests_on(Basis::Machine);
    if r == 0 {
        let low = 2.0 * t / chi_place(out, 2.0);
        return Ok(Out::Done(findings("MTBFEstimate", a, vec![rule("Says", s(format!("Without a failure only a lower limit can be told: with {} certainty the mean time between failures is at least {}", percent(sure), text(low, &u)))), rule("Low", unit::quantity(real(low), &u)), rule("Names", Expr::list(vec![rule("Low", s("at least"))]))])));
    }
    let (low, high) = (2.0 * t / chi_place(out / 2.0, 2.0 * (r as f64 + 1.0)), 2.0 * t / chi_place(1.0 - out / 2.0, 2.0 * r as f64));
    let best = t / r as f64;
    Ok(Out::Done(findings("MTBFEstimate", a, vec![rule("Says", s(format!("About {}, and with {} certainty between {} and {}", text(best, &u), percent(sure), figure(low), text(high, &u)))), rule("Estimate", unit::quantity(real(best), &u)), rule("Interval", Expr::list(vec![real(low), real(high)])),
        rule("Names", Expr::list(vec![rule("Estimate", s("mean time between failures")), rule("Interval", s("interval"))]))])))
}
/// How long to test in all, to show a mean time between failures.
fn up_to(k: usize) -> String {
    match k { 0 => "without a failure".into(), 1 => "with at most 1 failure".into(), k => format!("with at most {k} failures") }
}
pub fn test_time(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((m, u)), Some(r)) = (time(&a[0]).filter(|t| t.0 > 0.0), whole(&a[1]).filter(|r| *r <= 1000)) else { return cx.refuse(No::Input, "This takes the mean time to be shown and how many failures are allowed") };
    let sure = certain(cx, &a[2])?;
    let t = m * chi_place(1.0 - sure, 2.0 * (r as f64 + 1.0)) / 2.0;
    cx.note(say!("About {t} of all devices together, {r}. It holds while things fail by chance and at the same rate", t = text(t, &u), r = up_to(r)));
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(unit::quantity(Expr::real(t), &u)))
}
/// How many have to pass without a failure, to show that this share passes.
pub fn units(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(r), Some(f)) = (num(&a[0]).filter(|r| *r > 0.0 && *r < 1.0), whole(&a[2]).filter(|f| *f <= 100)) else { return cx.refuse(No::Input, "The share that has to work is between 0 and 1, and at most 100 failures are allowed") };
    let sure = certain(cx, &a[1])?;
    let out = 1.0 - sure;
    // The chance of so few failures in n, if only this share works
    let slips = |n: f64| (0..=f).map(|k| (tails::ln_choose(n, k as f64) + k as f64 * (1.0 - r).ln() + (n - k as f64) * r.ln()).exp()).sum::<f64>();
    let mut hi = f as f64 + 1.0;
    let mut lo = f as f64;
    cx.spend(20_000)?;
    while slips(hi) > out + 1e-12 { lo = hi; hi *= 2.0; if hi > 1e9 { return cx.refuse(No::Unsupported, "This would take more than a thousand million of them") } }
    while hi - lo > 1.0 { let m = ((lo + hi) / 2.0).floor(); if slips(m) > out + 1e-12 { lo = m } else { hi = m } }
    cx.note(say!("If only {r} worked, a test of {n} {f} would happen in no more than {out} of all cases", r = percent(r), n = hi as i64, f = up_to(f), out = percent(out)));
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::from(hi as i64)))
}
