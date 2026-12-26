//! Single values and rows of them: rounding, misses, means, agreement, limits, instruments, tolerances.
use crate::{read::*, spread::*};
use quod_area::draw::Picture;
use quod_area::forms::{chance, figure};
use quod_area::{say, tails, unit, Basis, Cx, No, Out, R};
use quod_expr::Expr;

fn row(k: &str, t: impl Into<String>) -> Expr { rule(k, s(t)) }
fn hidden(k: &str) -> Expr { rule("Names", Expr::list(vec![rule(k, s(""))])) }
fn number(cx: &mut Cx, e: &Expr) -> R<f64> { Ok(open(cx, e)?.v) }
fn with(t: String, u: &str) -> String { if u.is_empty() { t } else { format!("{t} {u}") } }

/// 3.14159 ± 0.0234 is 3.142 ± 0.023, in short 3.142(23).
pub fn round(cx: &mut Cx, a: &[Expr]) -> R {
    let v = open(cx, &a[0])?;
    if v.e == 0.0 { return cx.refuse(No::Input, "An error of 0 says nothing about where to round") }
    let t = pm(v.v, v.e, &v.unit);
    let place = 1 - v.e.log10().floor() as i32;
    let mut rows = vec![row("Says", t.clone()), rule("result", around(v.v, v.e, &v.unit)), hidden("result")];
    let one = { let k = 10f64.powi(place - 1); (v.e * k).round() / k };
    let coarse = if place > 1 { format!("{:.*} ± {:.*}", (place - 1) as usize, v.v, (place - 1) as usize, one) } else { format!("{} ± {}", figure4(v.v, v.e * 10.0), figure(one)) };
    if (0..15).contains(&place) { let digits = (v.e * 10f64.powi(place)).round(); if place > 0 { rows.push(row("in short", with(format!("{:.*}({digits:.0})", place as usize, v.v), &v.unit))) } }
    rows.push(row("with one figure of the error", if v.unit.is_empty() { coarse } else { format!("({coarse}) {}", v.unit) }));
    if v.v != 0.0 { rows.push(row("relative uncertainty", percent((v.e / v.v).abs()))) }
    cx.note("The error is given with two figures at most, and the value to the same place (JCGM 100, 7.2.6). Keep more figures while you still calculate");
    findings("RoundMeasurement", a, rows)
}
pub fn miss(cx: &mut Cx, a: &[Expr]) -> R {
    let t = open(cx, &a[1])?;
    let m = { let m = open(cx, &a[0])?; same_unit(cx, &t, &m)? };
    let d = m.v - t.v;
    // 9.8 - 9.81 without the last digits of the machine
    let p = 10f64.powf(13.0 - m.v.abs().max(t.v.abs()).max(1e-290).log10().ceil());
    let d = (d * p).round() / p;
    let way = if d > 0.0 { "too large" } else { "too small" };
    if cx.explains() { cx.step("GapStep", s(format!("{} - {}", figure(m.v), figure(t.v))), s(with(figure(d), &t.unit))); if t.v != 0.0 { cx.step("OfTrueValueStep", s(format!("{} / {}", figure(d.abs()), figure(t.v.abs()))), s(percent((d / t.v).abs()))) } }
    let mut rows = vec![];
    if d == 0.0 { rows.push(row("Says", "The two values are equal: there is no error")) }
    else if t.v == 0.0 { rows.push(row("Says", format!("{} {way}. A percent error compares with the true value, which cannot be 0", with(figure(d.abs()), &t.unit)))) }
    else { rows.push(row("Says", format!("{} {way}, which is {} of the true value", with(figure(d.abs()), &t.unit), percent((d / t.v).abs())))) }
    rows.push(rule("absolute error", unit::quantity(Expr::real(d.abs()), &t.unit)));
    if t.v != 0.0 { rows.push(rule("relative error", Expr::real((d / t.v).abs()))); rows.push(rule("percent error", unit::quantity(Expr::real(100.0 * (d / t.v).abs()), "%"))) }
    cx.note(say!("{m} is taken as the measured value and {t} as the true one", m = with(figure(m.v), &m.unit), t = with(figure(t.v), &t.unit)));
    if unit::unit(&t.unit).is_some_and(|u| !u.zero.is_zero()) { cx.note("A percentage of a temperature depends on where its scale begins; the difference is what counts here") }
    cx.rests_on(Basis::Machine);
    findings("MeasurementError", a, rows)
}
struct Row { n: usize, mean: f64, sd: f64, u: f64, unit: String, v: Vec<f64> }
fn row_of(cx: &mut Cx, e: &Expr) -> R<Row> {
    let mut v = vec![];
    let mut u = String::new();
    for k in 0..e.len() { cx.spend(5)?; if let Some(x) = e.at(k) { u = unit_of(&x).to_string(); v.push(number(cx, &x)?) } }
    let n = v.len();
    if n < 2 { return cx.refuse(No::Input, "One value alone does not show how much the values scatter. Give two or more") }
    let mean = v.iter().sum::<f64>() / n as f64;
    let mean = mean + v.iter().map(|x| x - mean).sum::<f64>() / n as f64;
    let sd = (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt();
    cx.rests_on(Basis::Machine);
    Ok(Row { n, mean, sd, u: sd / (n as f64).sqrt(), unit: u, v })
}
pub fn mean_around(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row_of(cx, &a[0])?;
    Ok(Out::Done(around(r.mean, r.u, &r.unit)))
}
pub fn repeated(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row_of(cx, &a[0])?;
    let p = num(&a[1]).unwrap_or(0.95);
    let t = tails::t_place((1.0 - p) / 2.0, (r.n - 1) as f64);
    if cx.explains() {
        cx.step("MeanStep", s(format!("the sum of {} values / {}", r.n, r.n)), s(with(figure(r.mean), &r.unit)));
        cx.step("ScatterStep", s(format!("√(sum of (x - mean)² / {})", r.n - 1)), s(with(figure(r.sd), &r.unit)));
        cx.step("MeanErrorStep", s(format!("{} / √{}", figure(r.sd), r.n)), s(with(small(r.u, ""), &r.unit)));
    }
    let mut rows = vec![row("Says", pm(r.mean, r.u, &r.unit)), rule("mean", around(r.mean, r.u, &r.unit)), rule("standard deviation of one value", unit::quantity(Expr::real(r.sd), &r.unit)), rule("standard error of the mean", unit::quantity(Expr::real(r.u), &r.unit)), rule("values", Expr::from(r.n as i64))];
    if r.u > 0.0 {
        rows.push(row(&format!("{} confidence interval", percent(p)), format!("{} to {}{}", figure4(r.mean - t * r.u, r.u), figure4(r.mean + t * r.u, r.u), if r.unit.is_empty() { String::new() } else { format!(" {}", r.unit) })));
        rows.push(rule("factor for it", Expr::real(t)));
        cx.note("The error is the standard deviation divided by the root of the number of values. It covers chance only: a scale that is always 2 g wrong stays wrong however often you weigh");
        if r.n < 10 { cx.note(say!("With only {n} values the error itself is uncertain by about {p}", n = r.n, p = percent(1.0 / (2.0 * (r.n - 1) as f64).sqrt()))) }
    } else { cx.note("All values are equal, so they do not show how large the error is. The steps of the instrument set a limit: divide one step by √12") }
    findings("RepeatedMeasurement", a, rows)
}
pub fn repeated_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row_of(cx, &a[0])?;
    if r.sd == 0.0 { return cx.refuse(No::Undefined, "All values are equal, so there is nothing to see") }
    let (lo, hi) = r.v.iter().fold((f64::MAX, f64::MIN), |m, x| (m.0.min(*x), m.1.max(*x)));
    let w = (hi - lo) * 0.12;
    let n = r.n as f64;
    let mut p = Picture::new([lo - w, hi + w], [-1.4, n + 0.4]).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true));
    p = p.area([[r.mean - r.u, -1.0], [r.mean + r.u, -1.0], [r.mean + r.u, n], [r.mean - r.u, n]], "tint1").line([[r.mean, -1.0], [r.mean, n]], "series1", 2.0);
    for (k, x) in r.v.iter().take(400).enumerate() { p = p.line([[*x, k as f64 + 0.15], [*x, k as f64 + 0.85]], "ink", 3.0) }
    Ok(Out::Done(p.say(say!("{n} values one above the other, their mean {m} as a line, and one standard error on both sides of it as a band", n = r.n, m = figure4(r.mean, r.u))).done()))
}
fn all(cx: &mut Cx, e: &Expr) -> R<Vec<Value>> {
    let mut v: Vec<Value> = vec![];
    for x in e.args() { let x = open(cx, x)?; let x = if let Some(f) = v.first() { let f = f.clone(); same_unit(cx, &f, &x)? } else { x }; v.push(x) }
    Ok(v)
}
/// The mean with the weights 1/u², and whether the values fit each other at all.
pub fn combine(cx: &mut Cx, a: &[Expr]) -> R {
    let v = all(cx, &a[0])?;
    if v.iter().any(|x| x.e == 0.0) { return cx.refuse(No::Input, "A value without an error would count infinitely much here. Give each value its ±") }
    let w: f64 = v.iter().map(|x| 1.0 / (x.e * x.e)).sum();
    let m = v.iter().map(|x| x.v / (x.e * x.e)).sum::<f64>() / w;
    let (e, u) = (1.0 / w.sqrt(), v[0].unit.clone());
    let chi: f64 = v.iter().map(|x| ((x.v - m) / x.e).powi(2)).sum();
    let free = (v.len() - 1) as f64;
    let (p, birge) = (tails::chi(chi, free), (chi / free).sqrt());
    if cx.explains() {
        cx.step("WeightStep", s("1/u² for each value"), s(v.iter().map(|x| figure(1.0 / (x.e * x.e))).collect::<Vec<_>>().join(", ")));
        cx.step("WeightedMeanStep", s("sum of weight × value / sum of weights"), s(with(figure(m), &u)));
        cx.step("WeightedErrorStep", s(format!("1/√{}", figure(w))), s(small(e, &u)));
    }
    let mut rows = vec![row("Says", pm(m, e, &u)), rule("weighted mean", around(m, e, &u)), rule("chi squared", Expr::real(chi)), rule("degrees of freedom", Expr::real(free)), rule("p-value", Expr::real(p))];
    if birge > 1.0 { rows.push(row("error widened to fit the scatter", pm(m, e * birge, &u))) }
    cx.note("A value counts by 1/(its error)²: half the error counts four times as much");
    if p < 0.05 { cx.note(say!("The values lie further apart than their errors allow: by chance that happens in {p} of such cases. Look for the reason before you take their mean; at the least use the wider error", p = percent(p))) }
    findings("CombineMeasurements", a, rows)
}
struct Pair { a: Value, b: Value, d: f64, u: f64, from: Vec<(String, f64)> }
fn pair(cx: &mut Cx, a: &[Expr]) -> R<Pair> {
    let v = all(cx, &Expr::list(a.to_vec()))?;
    if v.iter().all(|x| x.e == 0.0) { return cx.refuse(No::Input, "Without a ± on either of them nothing can be said: two values nearly always differ a little. Give the error, as in 5.2 ± 0.1") }
    let (d, u, from) = apart(&v[0], &v[1]);
    if u == 0.0 { return cx.refuse(No::Undefined, "Both come from the same measurement, so there is nothing to compare") }
    cx.rests_on(Basis::Machine);
    Ok(Pair { a: v[0].clone(), b: v[1].clone(), d, u, from })
}
pub fn agree(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pair(cx, a)?;
    let z = (p.d / p.u).abs();
    // The digits of the machine do not decide at the border
    let z = (z * 1e9).round() / 1e9;
    let exact = p.a.e == 0.0 || p.b.e == 0.0;
    let u = &p.a.unit;
    if cx.explains() {
        cx.step("GapStep", s(format!("{} - {}", figure(p.a.v), figure(p.b.v))), s(with(figure4(p.d, p.u), u)));
        cx.step("GapErrorStep", s(format!("√(({})² + ({})²)", small(p.a.e, ""), small(p.b.e, ""))), s(small(p.u, u)));
        cx.step("GapInErrorsStep", s(format!("{} / {}", figure4(p.d.abs(), p.u), small(p.u, ""))), s(figure(z)));
    }
    let what = format!("the difference {} is {} times its error {}", with(figure4(p.d.abs(), p.u), u), figure((z * 100.0).round() / 100.0), small(p.u, u));
    let says = if z <= 2.0 { format!("They agree: {what}, and up to 2 is usual") } else if z <= 3.0 { format!("Doubtful: {what}. Up to 2 is usual, above 3 is not chance") } else { format!("They do not agree: {what}") };
    let odds = 2.0 * tails::normal(z);
    let rows = vec![row("Says", says), rule("difference", from_all(p.d, p.u, &p.from, u)), rule("difference divided by its error", Expr::real(z)), row("chance of a difference this large if both measure the same", chance(odds))];
    cx.note(if exact { "Each ± is taken as one standard uncertainty. The value without a ± is taken as exact" } else { "Each ± is taken as one standard uncertainty, and the two as independent. Limits that are never passed have to be divided by √3 first" });
    if z <= 2.0 { cx.note("To agree is no proof that both are right: large errors agree with much") }
    findings("MeasurementsAgree", a, rows)
}
pub fn agree_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pair(cx, a)?;
    let v = [&p.a, &p.b];
    let lo = v.iter().map(|x| x.v - 3.0 * x.e).fold(f64::MAX, f64::min);
    let hi = v.iter().map(|x| x.v + 3.0 * x.e).fold(f64::MIN, f64::max);
    let w = (hi - lo) * 0.08;
    let mut d = Picture::new([lo - w, hi + w], [0.3, 2.9]).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true));
    for (k, x) in v.iter().enumerate() {
        let (y, c) = (2.0 - k as f64, ["series1", "series2"][k]);
        // 2 errors thin, 1 error thick
        if x.e > 0.0 { d = d.line([[x.v - 2.0 * x.e, y], [x.v + 2.0 * x.e, y]], c, 1.5).line([[x.v - x.e, y], [x.v + x.e, y]], c, 6.0) } else { d = d.line([[x.v, 0.6], [x.v, 2.4]], c, 2.0) }
        d = d.line([[x.v, y - 0.12], [x.v, y + 0.12]], c, 3.0).text([x.v, y + 0.25], pm(x.v, x.e, &x.unit), "ink", 0);
    }
    Ok(Out::Done(d.say(say!("{a} above {b}. Each thick bar reaches one error to both sides, each thin one two errors", a = pm(p.a.v, p.a.e, &p.a.unit), b = pm(p.b.v, p.b.e, &p.b.unit))).done()))
}
fn factor(df: &Expr, p: f64) -> f64 {
    match num(df) { Some(df) => tails::t_place((1.0 - p) / 2.0, df), None => tails::normal_place((1.0 - p) / 2.0) }
}
pub fn coverage(cx: &mut Cx, a: &[Expr]) -> R {
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::real(factor(&a[1], num(&a[0]).unwrap_or(0.95)))))
}
pub fn expanded(cx: &mut Cx, a: &[Expr]) -> R {
    let v = open(cx, &a[0])?;
    // 5.2 ± 0.1 brings its value along; a bare number is the standard uncertainty itself
    let (at, u) = if v.e > 0.0 { (Some(v.v), v.e) } else { (None, v.v) };
    if u <= 0.0 { return cx.refuse(No::Input, "A standard uncertainty is above 0") }
    let p = num(&a[1]).unwrap_or(0.95);
    let k = factor(&a[2], p);
    let big = k * u;
    if cx.explains() { cx.step("CoverageStep", s(format!("{} × {}", figure((k * 1000.0).round() / 1000.0), small(u, ""))), s(small(big, &v.unit))) }
    let mut rows = vec![row("Says", match at { Some(x) => format!("{} with {} confidence", pm(x, big, &v.unit), percent(p)), None => format!("U = {} for {} confidence", small(big, &v.unit), percent(p)) }), rule("expanded uncertainty", unit::quantity(Expr::real(big), &v.unit)), rule("coverage factor", Expr::real(k)), rule("standard uncertainty", unit::quantity(Expr::real(u), &v.unit))];
    if a[2].is_sym("Infinity") { cx.note("The factor is that of a bell curve. If the uncertainty comes from few repeated measurements, name its degrees of freedom, one less than there are values: the factor is then larger") } else { rows.push(rule("degrees of freedom", a[2].clone())) }
    findings("ExpandedUncertainty", a, rows)
}
/// Between standard and expanded uncertainty by a factor that is given, as certificates state it
pub fn by_factor(cx: &mut Cx, a: &[Expr], up: bool) -> R {
    let u = open(cx, &a[0])?;
    let u = if u.e > 0.0 { Value { v: u.e, ..u } } else { u };
    let k = num(&a[1]).unwrap_or(0.0);
    if u.v <= 0.0 || k <= 0.0 || !k.is_finite() { return cx.refuse(No::Input, "An uncertainty and its coverage factor k are above 0") }
    let (to, sign, label) = if up { (u.v * k, "×", "expanded uncertainty") } else { (u.v / k, "/", "standard uncertainty") };
    if cx.explains() { cx.step("CoverageStep", s(format!("{} {sign} {}", small(u.v, ""), figure(k))), s(small(to, &u.unit))) }
    cx.rests_on(Basis::Machine);
    if up { cx.note("For a bell curve k = 2 stands for about 95% of the values. From few measurements the same k covers less") }
    findings(if up { "ExpandedByFactor" } else { "StandardFromExpanded" }, a, vec![row("Says", format!("{label} {}", small(to, &u.unit))), rule(label, unit::quantity(Expr::real(to), &u.unit)), rule("coverage factor", a[1].clone())])
}
pub fn relative(cx: &mut Cx, a: &[Expr]) -> R {
    let v = open(cx, &a[0])?;
    if v.v == 0.0 { return cx.refuse(No::Undefined, "A relative uncertainty is divided by the value, and this one is 0. Give the uncertainty itself") }
    if scale(cx, &v.unit)?.1 != 0.0 { return cx.refuse(No::Input, "Degrees Celsius and Fahrenheit begin at a zero of their own, so a percentage of them means nothing. Write the temperature in K") }
    let r = (v.e / v.v).abs();
    cx.rests_on(Basis::Machine);
    if cx.explains() { cx.step("OfTrueValueStep", s(format!("{} / {}", figure(v.e), figure(v.v.abs()))), s(percent(r))) }
    findings("RelativeUncertainty", a, vec![row("Says", percent(r)), rule("relative uncertainty", Expr::real(r)), hidden("relative uncertainty"), row("of", pm(v.v, v.e, &v.unit))])
}
/// The error of a mean where only the scatter and the number of values are told
pub fn of_mean(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, n) = (open(cx, &a[0])?, num(&a[1]).unwrap_or(0.0));
    if d.v <= 0.0 || n < 2.0 { return cx.refuse(No::Input, "Give a standard deviation above 0 and at least 2 measurements") }
    let u = d.v / n.sqrt();
    cx.rests_on(Basis::Machine);
    if cx.explains() { cx.step("MeanErrorStep", s(format!("{} / √{}", figure(d.v), figure(n))), s(small(u, &d.unit))) }
    if n < 10.0 { cx.note("The standard deviation of so few values is itself uncertain. For an interval take a factor of t, as ExpandedUncertainty does") }
    cx.note("This holds for independent measurements. What is wrong with the instrument itself stays the same however often one measures");
    findings("MeanUncertainty", a, vec![row("Says", format!("standard uncertainty of the mean {}", small(u, &d.unit))), rule("standard uncertainty of the mean", unit::quantity(Expr::real(u), &d.unit)), rule("measurements", a[1].clone())])
}
/// Welch and Satterthwaite: {{u, degrees of freedom}, ...}
pub fn effective(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = vec![];
    for p in a[0].args() {
        let Some([u, df]) = p.is_list().then(|| p.args()) else { return cx.refuse(No::Input, "Give {{uncertainty, degrees of freedom}, ...}, as in {{0.25, 9}, {0.57, 4}, {0.82, 14}}") };
        let (u, df) = (number(cx, u)?, if df.is_sym("Infinity") { f64::INFINITY } else { number(cx, df)? });
        if u < 0.0 || df < 1.0 { return cx.refuse(No::Input, "Uncertainties are not below 0, and degrees of freedom not below 1") }
        v.push((u, df));
    }
    let c = v.iter().map(|x| x.0 * x.0).sum::<f64>().sqrt();
    let under: f64 = v.iter().map(|x| x.0.powi(4) / x.1).sum();
    cx.rests_on(Basis::Machine);
    if c == 0.0 { return cx.refuse(No::Undefined, "All uncertainties are 0") }
    Ok(Out::Done(if under == 0.0 { Expr::sym("Infinity") } else { Expr::real(c.powi(4) / under) }))
}
/// Half the width of the limits, and what is known about the values between them (JCGM 100, 4.3.7 to 4.3.9).
pub fn limit(cx: &mut Cx, a: &[Expr]) -> R {
    let v = open(cx, &a[0])?;
    let (at, w) = if v.e > 0.0 { (Some(v.v), v.e) } else { (None, v.v) };
    if w <= 0.0 { return cx.refuse(No::Input, "Limits need a width above 0") }
    let shape = a[1].as_str().unwrap_or("rectangle");
    let (by, root, why) = match shape { "triangle" => (6f64, "√6", "values near the middle are more likely, up to 0 at the limits"), "arcsine" => (2.0, "√2", "the value swings between the limits like a sine and is mostly near them"), _ => (3.0, "√3", "every value between the limits is equally likely, and none beyond them occurs") };
    let u = w / by.sqrt();
    if cx.explains() { cx.step("LimitStep", s(format!("{} / {root}", figure(w))), s(small(u, &v.unit))) }
    cx.note(say!("Taken as so: {why}", why = why.to_string()));
    if shape == "rectangle" { cx.note("A limit is no standard error: the ± that calculations with errors want is the smaller figure here. Say “triangular” if values near the middle are more likely") }
    cx.rests_on(Basis::Machine);
    let mut rows = vec![row("Says", match at { Some(x) => format!("{}, as a standard uncertainty", pm(x, u, &v.unit)), None => format!("standard uncertainty {}", small(u, &v.unit)) }), rule("standard uncertainty", unit::quantity(Expr::real(u), &v.unit)), row("limit", format!("± {}", with(figure(w), &v.unit)))];
    if let Some(x) = at { rows.push(rule("result", around(x, u, &v.unit))); rows.push(hidden("result")) }
    findings("LimitUncertainty", a, rows)
}
/// One step of a display or a ruler: a rectangle as wide as the step.
pub fn resolution(cx: &mut Cx, a: &[Expr]) -> R {
    let v = open(cx, &a[0])?;
    if v.v <= 0.0 { return cx.refuse(No::Input, "A step is above 0") }
    let u = v.v / 12f64.sqrt();
    if cx.explains() { cx.step("LimitStep", s(format!("{} / √12", figure(v.v))), s(small(u, &v.unit))) }
    cx.note("The true value can lie anywhere within half a step to each side, all places equally likely. A ruler is read at both ends, so its step counts twice there: add two of these by their squares");
    cx.rests_on(Basis::Machine);
    findings("ResolutionUncertainty", a, vec![row("Says", format!("standard uncertainty {}", small(u, &v.unit))), rule("standard uncertainty", unit::quantity(Expr::real(u), &v.unit)), row("limit", format!("± {}, half a step", with(figure(v.v / 2.0), &v.unit)))])
}
/// `± (2% of the reading + 1% of the range + 3 digits)`
pub fn accuracy(cx: &mut Cx, a: &[Expr]) -> R {
    let v = open(cx, &a[0])?;
    let p = 100.0 * open(cx, &a[1])?.v / if unit_of(&a[1]) == "%" { 100.0 } else { 1.0 };
    if !(p > 0.0 && p <= 100.0) { return cx.refuse(No::Input, "The accuracy is a percentage above 0, as in 2%") }
    let full = if a.len() < 3 { None } else { let f = open(cx, &a[2])?; let f = if f.unit.is_empty() { Value { unit: v.unit.clone(), ..f } } else { f }; Some(same_unit(cx, &v, &f)?.v) };
    if full.is_some_and(|f| f < v.v.abs()) { return cx.refuse(No::Input, "The reading is larger than the full scale. The full scale is the largest value the instrument can show") }
    let of = full.unwrap_or(v.v).abs();
    let e = of * p / 100.0;
    if e == 0.0 { return cx.refuse(No::Undefined, "A percentage of a reading of 0 is 0. Real instruments then give some digits besides: use the full scale") }
    if cx.explains() { cx.step("PercentOfStep", s(format!("{} of {}", percent(p / 100.0), with(figure(of), &v.unit))), s(with(figure(e), &v.unit))) }
    let whole = |e: f64| if v.unit.is_empty() { format!("{} ± {}", figure4(v.v, e), figure(e)) } else { format!("({} ± {}) {}", figure4(v.v, e), figure(e), v.unit) };
    let mut rows = vec![row("Says", whole(e)), rule("limit of error", unit::quantity(Expr::real(e), &v.unit)), row("percent of the reading", percent(e / v.v.abs().max(1e-300))), rule("as a standard uncertainty (limit / √3)", unit::quantity(Expr::real(e / 3f64.sqrt()), &v.unit))];
    if v.v == 0.0 { rows.remove(2); }
    cx.note(if full.is_some() { "The percentage is of the full scale, so the error is the same for every reading, and small readings are poor. Choose the smallest range that still holds the value" } else { "The percentage is taken of the reading. Many data sheets mean the full scale, which gives a larger error: then name it, as in “2% of full scale 100 V”" });
    cx.rests_on(Basis::Machine);
    findings("InstrumentAccuracy", a, rows)
}
pub fn chain(cx: &mut Cx, a: &[Expr]) -> R {
    let v = all(cx, &a[0])?;
    let (sum, worst, square) = v.iter().fold((0.0, 0.0, 0.0), |t, x| (t.0 + x.v, t.1 + x.e, t.2 + x.e * x.e));
    let (u, luck, n) = (v[0].unit.clone(), square.sqrt(), v.len());
    let t = |e: f64| if u.is_empty() { format!("{} ± {}", figure4(sum, e), figure4(e, e)) } else { format!("({} ± {}) {u}", figure4(sum, e), figure4(e, e)) };
    if cx.explains() { cx.step("WorstCaseStep", s(v.iter().take(8).map(|x| figure(x.e)).collect::<Vec<_>>().join(" + ") + if n > 8 { " + ..." } else { "" }), s(with(figure(worst), &u))); cx.step("RootOfSquaresStep", s(format!("√({}{})", v.iter().take(8).map(|x| format!("{}²", figure(x.e))).collect::<Vec<_>>().join(" + "), if n > 8 { " + ..." } else { "" })), s(small(luck, &u))) }
    let clean = |x: f64| (x * 1e12).round() / 1e12;
    let rows = vec![row("Says", format!("{} at worst; {} is seldom passed", t(clean(worst)), t(luck))), rule("sum", unit::quantity(Expr::real(clean(sum)), &u)), rule("worst case", unit::quantity(Expr::real(clean(worst)), &u)), rule("root of the sum of squares", unit::quantity(Expr::real(luck), &u)), rule("parts", Expr::from(n as i64))];
    cx.note("At worst all parts are off to the same side, and the tolerances add up. That is what holds without exception");
    cx.note("The smaller figure is right only if the parts vary by chance, independently, and about the middle of their tolerance. Parts of one batch often do not");
    cx.rests_on(Basis::Machine);
    findings("ToleranceStack", a, rows)
}
pub fn together(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut sum, mut plain, mut u, mut v) = (0.0, 0.0, String::new(), vec![]);
    for (k, x) in a[0].args().iter().enumerate() {
        let x = open(cx, x)?;
        let x = if k == 0 { u = x.unit.clone(); x } else { let f = Value { v: 0.0, e: 0.0, unit: u.clone(), ..x.clone() }; same_unit(cx, &f, &x)? };
        if x.v < 0.0 { return cx.refuse(No::Input, "An uncertainty is not below 0") }
        sum += x.v * x.v; plain += x.v; v.push(x.v);
    }
    let c = sum.sqrt();
    if cx.explains() { cx.step("RootOfSquaresStep", s(format!("√({})", v.iter().map(|x| format!("{}²", figure(*x))).collect::<Vec<_>>().join(" + "))), s(with(figure(c), &u))) }
    cx.note("Independent errors add by their squares, because they seldom all go to the same side. Errors with one cause, such as one wrong ruler, add up plainly");
    cx.rests_on(Basis::Machine);
    findings("CombineUncertainties", a, vec![row("Says", small(c, &u)), rule("combined", unit::quantity(Expr::real(c), &u)), rule("if they all have the same cause", unit::quantity(Expr::real((plain * 1e12).round() / 1e12), &u))])
}
/// How often to measure until the mean is known so well.
pub fn needed(cx: &mut Cx, a: &[Expr]) -> R {
    let sd = open(cx, &a[0])?;
    let want = { let w = open(cx, &a[1])?; same_unit(cx, &sd, &w)?.v };
    if sd.v <= 0.0 || want <= 0.0 { return cx.refuse(No::Input, "Both the scatter of one value and the error that is wanted are above 0") }
    let n = (sd.v / want).powi(2);
    if n > 1e12 { return cx.refuse(No::Unsupported, "That would be more than a million million measurements") }
    cx.rests_on(Basis::Machine);
    let n = ((n * (1.0 - 1e-12)).ceil() as i64).max(2);
    if cx.explains() { cx.step("ReadingsStep", s(format!("({} / {})²", figure(sd.v), figure(want))), Expr::real((sd.v / want).powi(2))) }
    cx.note("The error of a mean falls with the root of the number of values: half the error takes four times as many. It never falls below what is wrong with the instrument itself");
    findings("MeasurementsNeeded", a, vec![row("Says", format!("{n} measurements")), rule("measurements", Expr::from(n)), rule("Names", Expr::list(vec![rule("measurements", s(""))])), row("error of the mean then", small(sd.v / (n as f64).sqrt(), &sd.unit))])
}
/// Words that people mix up. The wording follows JCGM 200:2012 and JCGM 100:2008.
const WORDS: &[(&str, &[&str], &str)] = &[
    ("accuracy and precision", &["accuracy and precision", "accuracy vs precision", "precision vs accuracy", "precision and accuracy", "accurate and precise", "precise and accurate", "accuracy versus precision", "precision versus accuracy", "accuracy", "precision", "measurement accuracy", "measurement precision"], "Accuracy is how close a measured value is to the true one. Precision is how close repeated measurements are to each other. A watch that is always five minutes late is precise and not accurate."),
    ("random and systematic error", &["random and systematic error", "random and systematic errors", "systematic and random error", "systematic and random errors", "random error", "systematic error", "random vs systematic error", "systematic vs random error", "bias"], "A random error changes from one measurement to the next, and a mean of many makes it smaller. A systematic error is the same each time, such as a scale that shows 2 g too much. No number of repetitions shows it; another instrument does."),
    ("standard uncertainty", &["standard uncertainty", "measurement uncertainty", "uncertainty of measurement", "uncertainty of a measurement", "combined standard uncertainty"], "The standard uncertainty is the error of a measured value given as one standard deviation. If the errors follow a bell curve, about two of three values lie within it, and about 95 of 100 within twice as much."),
    ("expanded uncertainty", &["expanded uncertainty", "coverage factor", "k=2", "k = 2"], "The expanded uncertainty is the standard uncertainty times a coverage factor k, so that most values lie within it: with k = 2 about 95% for a bell curve."),
    ("type A and type B uncertainty", &["type a and type b uncertainty", "type a uncertainty", "type b uncertainty", "type a and b uncertainty", "type a vs type b uncertainty", "type a evaluation", "type b evaluation"], "A type A uncertainty is found from the scatter of repeated measurements. A type B uncertainty is found in any other way: a data sheet, a certificate, the steps of a ruler, experience. Neither is better, and both are added by their squares."),
    ("absolute and relative error", &["absolute and relative error", "relative and absolute error", "absolute vs relative error", "absolute error", "relative error", "percent error", "percentage error", "absolute uncertainty", "relative uncertainty", "fractional uncertainty"], "The absolute error is the difference between the measured and the true value and has their unit. The relative error is that difference divided by the true value; times 100 it is the percent error."),
    ("tolerance", &["tolerance", "tolerance and uncertainty", "tolerance vs uncertainty"], "A tolerance is what is allowed: the limits between which a part has to be. An uncertainty is what is not known about a measured value. To test a tolerance, the uncertainty should be clearly smaller, often a tenth or a quarter of it."),
    ("error and uncertainty", &["error and uncertainty", "error vs uncertainty", "uncertainty and error", "uncertainty vs error"], "An error is the difference between a measured value and the true one, which nobody knows exactly. The uncertainty says how large that difference may well be."),
    ("plus or minus", &["±", "+-", "+/-", "plus or minus", "plus minus", "± sign", "plus-minus sign", "error bar", "error bars"], "The number behind ± says how far the value may be off. In science it is mostly one standard deviation: about two of three values lie within it. In a data sheet or on a drawing it is mostly a limit that is never passed. The two differ, so look for a remark."),
    ("limits and the root of 3", &["divide by the square root of 3", "dividing by the square root of 3", "divide by root 3", "rectangular distribution", "uniform distribution of an error"], "If only limits ± a are known and every value between them is equally likely, the standard deviation of these values is a/√3. So a limit is divided by √3 before it is put together with standard uncertainties."),
    ("repeating a measurement", &["repeating a measurement", "repeated measurement", "repeated measurements", "halve the error", "averaging measurements"], "The error of a mean falls with the root of the number of measurements: four times as many halve it, a hundred times as many make it a tenth. What is wrong with the instrument itself stays."),
    ("one reading", &["one reading", "a single reading", "single reading", "one measurement", "single measurement"], "One value alone shows no scatter: the standard deviation divides by the number of values minus 1, which is 0 here. Measure several times and give all values, or take the uncertainty from the smallest step of the instrument, as in “uncertainty from a resolution of 1 mm”."),
    ("propagation of errors", &["propagation of errors", "propagation of error", "error propagation", "uncertainty propagation", "propagation of uncertainty", "gaussian error propagation"], "Errors go through a formula by its slopes: each error is multiplied by how much the result changes with that value, and the products are added by their squares. For sums the absolute errors are added this way, for products the relative ones."),
];
/// For the index: a text without one of these is none of this kind.
pub fn terms(f: &mut dyn FnMut(&str)) {
    WORDS.iter().flat_map(|w| w.1).for_each(|w| f(w))
}
pub fn term(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim());
    let t = t.trim_end_matches('?').trim().trim_start_matches("the ").trim_start_matches("an ").trim_start_matches("a ");
    // "a random error and a systematic one" is "random and systematic error"
    let set = |t: &str| { let mut v: Vec<String> = t.split([' ', ',']).map(|w| w.strip_suffix('s').filter(|r| r.len() > 3).unwrap_or(w).to_string()).filter(|w| !["", "a", "an", "the", "one", "and", "or", "vs", "versus"].contains(&&w[..])).collect(); v.sort(); v.dedup(); v };
    let own = set(t);
    WORDS.iter().find(|w| w.1.contains(&t)).or_else(|| WORDS.iter().find(|w| own.len() > 1 && w.1.iter().any(|a| set(a) == own))).map(|w| s(w.0))
}
pub fn is_term(e: &Expr) -> bool { e.as_str().is_some_and(|t| WORDS.iter().any(|w| w.0 == t)) }
pub fn is_told(e: &Expr) -> bool { is_term(e.args_of("MeasuringTerm").and_then(|a| a.first()).unwrap_or(e)) || e.as_str().is_some_and(|t| WORDS.iter().any(|w| w.2 == t)) }
pub fn explain(_: &mut Cx, a: &[Expr]) -> R { Ok(Out::Done(WORDS.iter().find(|w| a[0].as_str() == Some(w.0)).map_or(Expr::sym("None"), |w| s(w.2)))) }

/// `3 parts of 10 ± 0.1 mm and 2 parts of 5 ± 0.05 mm`, `10 ± 0.1 three times`, or a plain list.
pub fn parts(t: &str) -> Option<Expr> {
    let t = signs(t);
    let mut v = vec![];
    for p in split(&t, &[", and ", ", ", "; ", " and ", " + ", " plus "]) {
        let small = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
        let count = |w: &str| w.parse::<usize>().ok().or_else(|| small.iter().position(|x| *x == w).map(|k| k + 1));
        let mut w = p.split(' ');
        let first = w.next()?;
        let next = w.next().unwrap_or("");
        let named = |w: &str| ["part", "parts", "piece", "pieces", "plates", "plate", "discs", "blocks", "spacers", "washers", "components", "x", "×", "times", "of", "tiles", "bricks", "layers"].contains(&w);
        let (n, r) = if let Some(n) = count(&first.to_lowercase()).filter(|_| named(next)) { let r: Vec<&str> = p.split(' ').skip(1).skip_while(|w| named(w) || *w == "each" || *w == "with").collect(); (n, r.join(" ")) } else if let Some(r) = p.strip_suffix(" times") { let (r, k) = r.rsplit_once(' ')?; (count(k)?, r.to_string()) } else { (1, p.to_string()) };
        if n == 0 || n > 200 { return None }
        let x = measured(r.trim_end_matches(" each").trim_end_matches(" long").trim_end_matches(" thick"))?;
        v.extend(std::iter::repeat_n(x, n));
    }
    // 3 parts 10 ± 0.1 and 5 ± 0.1 mm: the unit of the last
    let u = unit_of(v.last()?).to_string();
    if !u.is_empty() { for x in &mut v { if unit_of(x).is_empty() { *x = unit::quantity(x.clone(), &u) } } }
    Some(Expr::list(v)).filter(is_several)
}
/// The uncertainties alone: `0.3, 0.4 and 1.2 mm`
pub fn sizes(t: &str) -> Option<Expr> {
    let t = signs(t);
    readings(&t.replace("± ", "")).filter(is_readings)
}
