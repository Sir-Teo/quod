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
/// 0.001 per hour, 2 a year, 0.001/h
pub fn rate(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim());
    let (n, u) = t.split_once(" per ").or_else(|| t.split_once(" a ")).or_else(|| t.split_once(" an ")).or_else(|| t.rsplit_once('/'))?;
    let u = match u.trim() { "hour" | "h" | "hr" => "h", "day" | "d" => "d", "week" => "wk", "year" | "yr" => "yr", "minute" | "min" => "min", "second" | "s" => "s", _ => return None };
    let n = n.trim().trim_end_matches(" failures").trim_end_matches(" failure");
    Some(Expr::call("Quantity", vec![Expr::rat(unit::exact(n)?.as_rat()?), s(format!("1/{u}"))])).filter(is_rate)
}
pub fn is_rate(e: &Expr) -> bool {
    let time = |u: &str| unit::unit(u).is_some_and(|x| unit::unit("s").is_some_and(|y| x.dim == y.dim));
    matches!(e.args_of("Quantity"), Some([n, u]) if num(n).is_some_and(|n| n > 0.0) && u.as_str().and_then(|u| u.strip_prefix("1/")).is_some_and(time))
}
pub fn at_rate(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some([n, u]), Some([t, _]), Some(own)) = (a[0].args_of("Quantity"), a[1].args_of("Quantity"), unit::of(&a[1])) else { return cx.refuse(No::Input, "This takes a rate such as 0.001 per hour, and a time") };
    let (Some(n), Some(t), Some(per)) = (exact(n), exact(t).filter(|t| !t.is_neg()), u.as_str().and_then(|u| unit::unit(u.strip_prefix("1/")?))) else { return cx.refuse(No::Input, "This takes a rate such as 0.001 per hour, and a time that is not below 0") };
    if a.iter().any(|e| e.any(&mut |t| t.as_real().is_some())) { cx.rests_on(Basis::Machine) }
    cx.note("It holds while the rate of failures stays the same, and not when things wear out");
    let x = &(&n * &t) * &(&own.factor * &per.factor.recip());
    Ok(Out::Done(cx.value(&Expr::call("Exp", vec![Expr::rat(-&x)]))?))
}
/// E^x below the smallest machine number, with the digits that x leaves.
fn tiny(x: f64) -> Expr {
    let x = x * std::f64::consts::LOG10_E;
    let digits = 14 - x.abs().log10().ceil() as i64;
    let front = (10f64.powf(x - x.floor()) * 10f64.powi(digits as i32 - 1)).round() as i64;
    Expr::dec(&Rat::from(front) * &Rat::from(10).pow(x.floor() as i64 - digits + 1), digits as u32)
}
pub fn weibull(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = num(&a[1]).filter(|k| *k > 0.0) else { return cx.refuse(No::Input, "The shape is a number above 0") };
    let x = ratio(cx, &a[0], &a[2])?;
    cx.note(if k < 1.0 { "With a shape below 1 things fail less and less often as they get older" } else if k > 1.0 { "With a shape above 1 things fail more and more often as they get older" } else { "With a shape of 1 the age makes no difference" });
    cx.rests_on(Basis::Machine);
    let x = x.powf(k);
    if x > 1e9 { return cx.refuse(No::Unsupported, "The chance is smaller than 10^-400000000: nothing works for so long") }
    Ok(Out::Done(if x < 600.0 { Expr::real((-x).exp()) } else { tiny(-x) }))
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
/// Nothing went wrong in n cases: so large a share of faults would still leave no trace that often.
pub fn no_fault(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| (1..=1_000_000_000_000).contains(n)) else { return cx.refuse(No::Input, "This takes how many were looked at, a whole number from 1 on") };
    let sure = certain(cx, &a[1])?;
    let most = -((1.0 - sure).ln() / n as f64).exp_m1();
    cx.note("This holds if every piece has the same chance to be bad, and if the pieces were picked by chance. For a lot of known size ask for its sample size");
    if n >= 30 && (sure - 0.95).abs() < 1e-9 { cx.note(say!("The rule of three says nearly the same: 3 divided by {n}", n)) }
    cx.rests_on(Basis::Machine);
    let says = format!("No fault among {n} does not mean that there is none. With {} certainty at most {} are bad, about 1 in {}", percent(sure), percent(most), figure((1.0 / most).floor()));
    Ok(Out::Done(findings("FaultFreeLimit", a, vec![rule("Says", s(says)), rule("at most", real(most))])))
}
/// What is missing to all of the time, in a day, a week, a month and a year.
pub fn downtime(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(up) = exact(&a[0]).filter(|x| !x.is_neg() && *x <= Rat::one()) else { return cx.refuse(No::Input, "An availability is from 0% to 100%") };
    if a[0].as_real().is_some() { cx.rests_on(Basis::Machine) }
    let down = &Rat::one() - &up;
    let text = |days: i64| {
        let x = (&down * &Rat::from(86_400 * days)).to_f64();
        let (d, h, m) = ((x / 86400.0).floor(), (x % 86400.0 / 3600.0).floor(), (x % 3600.0 / 60.0).floor());
        let whole = |n: f64, w: &str| format!("{n} {w}{}", if n == 1.0 { "" } else { "s" });
        // 59 minutes and 59.7 seconds are an hour and not 60 minutes
        if x < 60.0 { format!("{} seconds", figure(x)) } else if x.round() < 3600.0 { let r = x.round(); format!("{} {}", whole((r / 60.0).floor(), "minute"), whole(r % 60.0, "second")) } else if (x / 60.0).round() < 1440.0 { let r = (x / 60.0).round(); format!("{} {}", whole((r / 60.0).floor(), "hour"), whole(r % 60.0, "minute")) } else { let r = if m >= 30.0 { h + 1.0 } else { h }; if r == 24.0 { whole(d + 1.0, "day") } else { format!("{} {}", whole(d, "day"), whole(r, "hour")) } }
    };
    cx.note("For a year of 365 days and a month of 30 days. What counts as down, and whether planned work does, stands in the contract");
    Ok(Out::Done(findings("DowntimeOf", a, vec![
        rule("Says", s(format!("{} of the time is {} in a year", percent(down.to_f64()), text(365)))), rule("in a day", s(text(1))), rule("in a week", s(text(7))), rule("in a month", s(text(30))), rule("in a year", s(text(365))),
        rule("hours in a year", Expr::rat(&down * &Rat::from(8760))),
    ])))
}
/// Defects in a million chances for one.
pub fn per_million(cx: &mut Cx, a: &[Expr]) -> R {
    let [Some(d), Some(n), Some(k)] = [0, 1, 2].map(|i| a[i].as_i64().filter(|x| *x >= (i > 0) as i64)) else { return cx.refuse(No::Input, "This takes whole numbers: how many defects, how many units, and how many chances for a defect each unit has") };
    let all = &Rat::from(n) * &Rat::from(k);
    let r = &Rat::from(d) * &all.recip();
    if r > Rat::one() { return cx.refuse(No::Input, "There are more defects than chances for one") }
    if k == 1 { cx.note("Each unit counts as one chance for a defect. If it has several, say so: with 5 opportunities each") }
    Ok(Out::Done(Expr::rat(&r * &Rat::from(1_000_000))))
}
/// The sigma level: how many standard deviations the limit is away that so many defects lie beyond, and the same with the 1.5
/// that the usual tables add for a slow drift of the process.
pub fn sigma_level(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(p) = num(&a[0]).filter(|p| *p > 0.0 && *p < 1.0) else { return cx.refuse(No::Input, "Where no defect was found the level is not known. It is only high enough for none to turn up among so many, so look at more pieces") };
    let z = tails::normal_place(p);
    cx.supposes("normal", vec![])?;
    cx.note("Tables of Six Sigma add 1.5, because a process is said to drift by so much in the long run. It is a convention and no measurement, so always say which of the two you mean");
    cx.rests_on(Basis::Machine);
    let says = format!("{} sigma in the usual tables, which add 1.5 for a drift, and {} sigma without it", figure(z + 1.5), figure(z));
    Ok(Out::Done(findings("SigmaLevel", a, vec![rule("Says", s(says)), rule("with 1.5 added", real(z + 1.5)), rule("without it", real(z)), rule("defects in a million", real(p * 1e6))])))
}
