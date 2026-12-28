//! Is a process good enough for what is asked, and is the gauge good enough to tell? The spread in the short run and that of
//! all values are told apart: the first is what the process could do, the second what it did.
use crate::{chart, read::*};
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::{say, tails, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn limits_of(cx: &mut Cx, e: &Expr) -> R<[f64; 2]> {
    match ends(e) { Some(l) if l[0] < l[1] => Ok(l), _ => cx.refuse(No::Input, "Say the limits as {9.9, 10.1}, the lower one first, or \"none\" for a side without one") }
}
/// Cp and Cpk: how often three sigma fit between the mean and the limits.
fn index([lo, hi]: [f64; 2], m: f64, sd: f64) -> (Option<f64>, f64) {
    ((lo.is_finite() && hi.is_finite()).then(|| (hi - lo) / (6.0 * sd)), ((hi - m) / (3.0 * sd)).min((m - lo) / (3.0 * sd)))
}
fn outside([lo, hi]: [f64; 2], m: f64, sd: f64) -> f64 {
    let part = |z: f64| if z.is_finite() { tails::normal(z) } else { 0.0 };
    part((hi - m) / sd) + part((m - lo) / sd)
}
// 1.33 is how people write four thirds
fn verdict(k: f64) -> &'static str {
    if k < 0.0 { "even the mean lies outside the limits" } else if k < 1.0 { "the process scatters beyond the nearer limit" } else if k < 1.325 { "it just fits, with little room for a shift" } else { "there is room between the process and the limits" }
}
fn many(p: f64) -> String {
    if p >= 1e-3 { percent(p) } else if p >= 1e-9 { format!("{} in a million", figure(p * 1e6)) } else { "less than 1 in a thousand million".into() }
}
pub fn from_figures(cx: &mut Cx, a: &[Expr]) -> R {
    let l = limits_of(cx, &a[2])?;
    let (Some(m), Some(sd)) = (num(&a[0]), num(&a[1]).filter(|d| *d > 0.0)) else { return cx.refuse(No::Input, "This takes a mean and a standard deviation above 0") };
    let ((cp, cpk), p) = (index(l, m, sd), outside(l, m, sd));
    cx.supposes("normal", vec![])?;
    cx.note("A capability means something only for a stable process. Whether it is stable shows a control chart and not this figure");
    cx.rests_on(Basis::Machine);
    let mut rows = vec![rule("Says", s(format!("Cpk = {}: {}", figure(cpk), verdict(cpk))))];
    if let Some(c) = cp { rows.push(rule("Cp", real(c))) } else { cx.note("With a single limit there is no Cp, because it needs the distance between two. Cpk goes by the one limit there is") }
    rows.push(rule("Cpk", real(cpk)));
    rows.push(rule("outside the limits", s(many(p))));
    rows.push(rule("share outside", real(p)));
    rows.push(rule("Names", Expr::list(vec![rule("Cp", s("Cp, if the mean were in the middle")), rule("share outside", s(""))])));
    Ok(Out::Done(findings("CapabilityIndex", a, rows)))
}
/// Cp alone, which needs no mean.
pub fn room(cx: &mut Cx, a: &[Expr]) -> R {
    let [lo, hi] = limits_of(cx, &a[0])?;
    let Some(sd) = num(&a[1]).filter(|d| *d > 0.0) else { return cx.refuse(No::Input, "This takes a standard deviation above 0") };
    if !(lo.is_finite() && hi.is_finite()) { return cx.refuse(No::Input, "Cp needs a lower and an upper limit. With a single one there is only Cpk, which needs the mean as well") }
    cx.note("Cp says only whether the spread would fit. It does not see where the mean lies: with the mean near a limit many pieces are bad all the same. Give the mean too, and Cpk says that");
    // The distance as it was typed: 4.2 / 6 is no 0.7000000001
    match (exact(&a[0].at(0).unwrap_or(Expr::from(0))), exact(&a[0].at(1).unwrap_or(Expr::from(0))), exact(&a[1])) {
        (Some(l), Some(h), Some(d)) => Ok(Out::Done(Expr::rat(&(&h - &l) / &(&Rat::from(6) * &d)))),
        _ => { cx.rests_on(Basis::Machine); Ok(Out::Done(real((hi - lo) / (6.0 * sd)))) }
    }
}
/// What a Cpk says by itself, without the limits it came from.
pub fn meaning(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(c) = num(&a[0]).filter(|c| (-3.0..=5.0).contains(c)) else { return cx.refuse(No::Input, "A Cpk is a number from -3 to 5, mostly between 0.5 and 2") };
    let one = quod_area::tails::normal(3.0 * c);
    cx.supposes("normal", vec![])?;
    cx.note("That many are outside in the long run, if the process is stable. A Cpk from few values can be far off");
    cx.note("Far out no process follows a bell curve exactly, so take a few in a million as very few, and not as a count");
    cx.rests_on(Basis::Machine);
    let says = format!("{}: the nearer limit is {} sigma from the mean, and beyond it lie {}", capital(verdict(c)), figure(3.0 * c), many(one));
    Ok(Out::Done(findings("CapabilityMeaning", a, vec![rule("Says", s(says)), rule("outside at the nearer limit", s(many(one))), rule("outside, if both limits are as near", s(many((2.0 * one).min(1.0))))])))
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |x| x.to_uppercase().chain(c).collect())
}
/// The values, all in one, and the spread in the short run.
fn spreads(cx: &mut Cx, e: &Expr) -> R<(Vec<f64>, f64, f64, f64, &'static str)> {
    let two = is_groups(e);
    let mut v = vec![];
    let mut inside = (0.0, 0.0);
    if two {
        for k in 0..e.len() { let g = floats(cx, &e.at(k).unwrap_or_else(|| Expr::list(vec![])))?; let m = g.iter().sum::<f64>() / g.len() as f64; inside.0 += g.iter().map(|x| (x - m).powi(2)).sum::<f64>(); inside.1 += g.len() as f64 - 1.0; v.extend(g) }
    } else { v = floats(cx, e)? }
    if v.len() < 5 { return cx.refuse(No::Input, "This needs at least 5 values, and is rough with fewer than about 50") }
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    let short = if two { (inside.0 / inside.1).sqrt() } else { chart::short(cx, &v)?.1 };
    if sd == 0.0 || short == 0.0 { return cx.refuse(No::Undefined, "The values do not scatter at all, so there is nothing to compare the limits with") }
    Ok((v, m, sd, short, if two { "inside the groups" } else { "from value to value" }))
}
pub fn capability(cx: &mut Cx, a: &[Expr]) -> R {
    let l = limits_of(cx, &a[1])?;
    let (v, m, sd, short, how) = spreads(cx, &a[0])?;
    let n = v.len() as f64;
    let ((cp, cpk), (pp, ppk)) = (index(l, m, short), index(l, m, sd));
    let p = outside(l, m, sd);
    let bad = v.iter().filter(|x| **x < l[0] || **x > l[1]).count();
    let part = tails::normal_place(0.025) * (1.0 / (9.0 * n) + ppk * ppk / (2.0 * (n - 1.0))).sqrt();
    let c = if is_groups(&a[0]) { None } else { Some((m - 3.0 * short, m + 3.0 * short)) };
    let wild: Vec<String> = c.map_or(vec![], |(lo, hi)| v.iter().enumerate().filter(|(_, x)| **x < lo || **x > hi).map(|(k, _)| (k + 1).to_string()).collect());
    let mut says = format!("Ppk = {}: {}", figure(ppk), verdict(ppk));
    if !wild.is_empty() { says = format!("The process is not stable (value {} stands out), so no capability can be promised. {says}", wild.join(", ")) }
    cx.note(say!("Cp and Cpk go by the spread in the short run, {how}: what the process could do if nothing shifted. Pp and Ppk go by the spread of all values: what it did", how));
    if sd > 1.2 * short { cx.note("All values together scatter clearly more than neighbours do: something shifts in the course of time. That is the first thing to look for") }
    if n < 50.0 { cx.note(say!("From {n} values Ppk is only known to lie between {lo} and {hi} (95%)", n = v.len(), lo = figure(ppk - part), hi = figure(ppk + part))) }
    cx.supposes("normal", vec![])?;
    cx.rests_on(Basis::Machine);
    let mut rows = vec![rule("Says", s(says))];
    if let Some(c) = cp { rows.push(rule("Cp", real(c))) }
    rows.push(rule("Cpk", real(cpk)));
    if let Some(c) = pp { rows.push(rule("Pp", real(c))) }
    rows.extend([rule("Ppk", real(ppk)), rule("Interval", Expr::list(vec![real(ppk - part), real(ppk + part)])), rule("mean", real(m)), rule("spread in the short run", real(short)), rule("spread of all values", real(sd)), rule("outside the limits, expected", s(many(p))), rule("outside the limits, seen", s(format!("{bad} of {}", v.len()))),
        rule("Names", Expr::list(vec![rule("Interval", s("95% interval of Ppk"))]))]);
    Ok(Out::Done(findings("ProcessCapability", a, rows)))
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let l = limits_of(cx, &a[1])?;
    let (v, m, sd, short, _) = spreads(cx, &a[0])?;
    let n = v.len() as f64;
    let (lo, hi) = v.iter().chain(l.iter().filter(|x| x.is_finite())).fold((m - 3.5 * sd, m + 3.5 * sd), |b, x| (b.0.min(*x), b.1.max(*x)));
    let (least, most) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |b, x| (b.0.min(*x), b.1.max(*x)));
    let k = (n.sqrt().ceil() as usize).clamp(4, 25);
    let w = (most - least) / k as f64;
    let mut bars = vec![0.0; k];
    for x in &v { bars[(((x - least) / w) as usize).min(k - 1)] += 1.0 / (n * w) }
    let bell = |x: f64, d: f64| (-0.5 * ((x - m) / d).powi(2)).exp() / (d * (2.0 * std::f64::consts::PI).sqrt());
    let top = bars.iter().copied().fold(bell(m, sd).max(bell(m, short)), f64::max);
    let mut p = Picture::new([lo - 0.04 * (hi - lo), hi + 0.04 * (hi - lo)], [-0.13 * top, 1.18 * top]).option("stretch", Expr::bool(true));
    for (j, b) in bars.iter().enumerate() { let x = least + j as f64 * w; p = p.area([[x, 0.0], [x + 0.94 * w, 0.0], [x + 0.94 * w, *b], [x, *b]], "faint") }
    let curve = |d: f64| (0..=120).map(move |j| lo + (hi - lo) * j as f64 / 120.0).map(move |x| [x, bell(x, d)]);
    p = p.line(curve(sd), "series1", 2.0).line(curve(short), "series3", 1.5).line([[lo, 0.0], [hi, 0.0]], "dim", 1.0).text([m, -0.09 * top], figure(m), "dim", 0);
    for x in l.into_iter().filter(|x| x.is_finite()) { p = p.line([[x, 0.0], [x, 1.06 * top]], "series2", 2.0).text([x, 1.09 * top], figure(x), "series2", 0) }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(p.say(say!("The values as bars between their limits, with two bell curves: the wider one has the spread of all values, the other one that in the short run. The mean is {m}", m = figure(m))).done()))
}

// ---------- gauges ----------
/// Every part is measured by every person several times. The differences are split up by an analysis of variance.
pub fn gauge(cx: &mut Cx, a: &[Expr]) -> R {
    let mut y: Vec<Vec<Vec<f64>>> = vec![];
    for i in 0..a[0].len() {
        let part = a[0].at(i).unwrap_or_else(|| Expr::list(vec![]));
        let mut l = vec![];
        for j in 0..part.len() { l.push(floats(cx, &part.at(j).unwrap_or_else(|| Expr::list(vec![])))?) }
        y.push(l);
    }
    let (p, o) = (y.len(), y.first().map_or(0, Vec::len));
    let r = y.first().and_then(|x| x.first()).map_or(0, Vec::len);
    if p < 2 || o < 2 || r < 2 || y.iter().any(|x| x.len() != o || x.iter().any(|x| x.len() != r)) { return cx.refuse(No::Input, "Give a list for each part, in it a list for each person, and in that the repeated measurements: {{{5.1, 5.2}, {5.0, 5.1}}, {{6.0, 6.1}, {6.2, 6.0}}}. It takes at least 2 of each, and the same number everywhere") }
    let (pf, of, rf) = (p as f64, o as f64, r as f64);
    let cell: Vec<Vec<f64>> = y.iter().map(|x| x.iter().map(|v| v.iter().sum::<f64>() / rf).collect()).collect();
    let part: Vec<f64> = cell.iter().map(|c| c.iter().sum::<f64>() / of).collect();
    let person: Vec<f64> = (0..o).map(|j| cell.iter().map(|c| c[j]).sum::<f64>() / pf).collect();
    let all = part.iter().sum::<f64>() / pf;
    let ms_part = of * rf * part.iter().map(|x| (x - all).powi(2)).sum::<f64>() / (pf - 1.0);
    let ms_person = pf * rf * person.iter().map(|x| (x - all).powi(2)).sum::<f64>() / (of - 1.0);
    let ms_both = rf * (0..p).flat_map(|i| (0..o).map(move |j| (i, j))).map(|(i, j)| (cell[i][j] - part[i] - person[j] + all).powi(2)).sum::<f64>() / ((pf - 1.0) * (of - 1.0));
    let ms_rest = y.iter().zip(&cell).flat_map(|(y, c)| y.iter().zip(c)).map(|(v, m)| v.iter().map(|x| (x - m).powi(2)).sum::<f64>()).sum::<f64>() / (pf * of * (rf - 1.0));
    // A share of the variance cannot be below 0; if it comes out so, there is nothing to see
    let again = ms_rest;
    let both = ((ms_both - ms_rest) / rf).max(0.0);
    let people = ((ms_person - ms_both) / (pf * rf)).max(0.0);
    let parts = ((ms_part - ms_both) / (of * rf)).max(0.0);
    let gauge = again + people + both;
    let total = gauge + parts;
    if total == 0.0 { return cx.refuse(No::Undefined, "All measurements are equal, so there is nothing to split up") }
    let share = (gauge / total).sqrt();
    let kinds = (1.41 * (parts / gauge).sqrt()).floor().max(1.0);
    cx.note("Repeating: the same person measures the same part again. Reproducing: another person does it, with what a person does differently on some parts only");
    if p < 5 || o < 3 { cx.note("With few parts and people such a study is rough. Usual are 10 parts, 3 people and 2 or 3 repeats") }
    cx.note("The parts have to be as different as the process makes them. If they are too much alike, every gauge looks bad");
    cx.rests_on(Basis::Machine);
    let sd = |x: f64| real(x.sqrt());
    let says = format!("The measuring makes up {} of the whole spread and {} of the variance", percent(share), percent(gauge / total));
    let mut rows = vec![rule("Says", s(says)), rule("spread of repeating", sd(again)), rule("spread of reproducing", sd(people + both)), rule("spread of measuring", sd(gauge)), rule("spread of the parts", sd(parts)), rule("share of the whole spread", s(percent(share)))];
    if gauge > 0.0 { rows.push(rule("groups of parts it can tell apart", real(kinds))) }
    if a[1].as_str() != Some("none") { let Some(t) = num(&a[1]).filter(|t| *t > 0.0) else { return cx.refuse(No::Input, "The tolerance is the distance between the two limits, above 0") }; rows.push(rule("six times the spread of measuring, of the tolerance", s(percent(6.0 * gauge.sqrt() / t)))) }
    Ok(Out::Done(findings("GaugeStudy", a, rows)))
}
pub fn is_study(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| is_groups(&x)))
}
