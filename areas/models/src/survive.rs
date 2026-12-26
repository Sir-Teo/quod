//! How long until it happens, where some rows only say "not yet": curves by Kaplan and Meier, the log-rank test, and tables of
//! counts with their odds ratio.
use crate::{data::*, model::*};
use quod_area::draw::Picture;
use quod_area::forms::{chance, figure};
use quod_area::tables::{Column, Table};
use quod_area::{say, tails, Basis, Cx, No, Out, R};
use quod_expr::Expr;

/// A time, and whether the event happened then.
type Times = Vec<(f64, bool)>;
pub struct Curve {
    pub name: String,
    pub data: Times,
    /// Where it falls: time, how many were left, how many events, the share afterwards, its error on the scale of ln(-ln S)
    pub falls: Vec<(f64, usize, usize, f64, f64)>,
}
fn curve(name: String, mut data: Times) -> Curve {
    data.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut falls, mut s, mut g, mut k) = (vec![], 1.0, 0.0, 0);
    while k < data.len() {
        let t = data[k].0;
        let left = data.len() - k;
        let (mut d, mut m) = (0, 0);
        while k < data.len() && data[k].0 == t { d += usize::from(data[k].1); m += 1; k += 1 }
        debug_assert!(m > 0);
        if d > 0 {
            s *= 1.0 - d as f64 / left as f64;
            if d < left { g += d as f64 / (left as f64 * (left - d) as f64) }
            falls.push((t, left, d, if d == left { 0.0 } else { s }, g.sqrt()));
        }
    }
    Curve { name, data, falls }
}
impl Curve {
    /// The share that is left after `t`, and its 95% range by ln(-ln S), which never leaves 0 to 1.
    pub fn at(&self, t: f64) -> (f64, Option<(f64, f64)>) {
        match self.falls.iter().rev().find(|f| f.0 <= t) { None => (1.0, None), Some(f) => (f.3, range(f.3, f.4)) }
    }
    pub fn median(&self) -> Option<f64> {
        let k = self.falls.iter().position(|f| f.3 <= 0.5 + 1e-12)?;
        // Exactly a half over a stretch: its middle, as most programs give it
        Some(if (self.falls[k].3 - 0.5).abs() < 1e-12 { self.falls.get(k + 1).map_or(self.falls[k].0, |n| (self.falls[k].0 + n.0) / 2.0) } else { self.falls[k].0 })
    }
    fn events(&self) -> usize { self.data.iter().filter(|d| d.1).count() }
    fn last(&self) -> f64 { self.data.last().map_or(0.0, |d| d.0) }
}
fn range(s: f64, g: f64) -> Option<(f64, f64)> {
    if s <= 0.0 || s >= 1.0 { return None }
    let w = (tails::normal_place(0.025) * g / s.ln()).abs();
    Some((s.powf(w.exp()), s.powf((-w).exp())))
}
/// The curves of a call: a table with the names of its columns, or times that were typed.
pub fn curves(cx: &mut Cx, a: &[Expr]) -> R<(Vec<Curve>, String)> {
    let Some(t) = Table::of(&a[0]) else {
        let v: Vec<(String, Times)> = a[0].args().iter().filter_map(|r| r.args_of("Rule")).map(|r| (r[0].as_str().unwrap_or("").to_string(), r[1].args().iter().filter_map(|p| Some((num(p.args().first()?)?, p.args().get(1)?.is_int(1)))).collect())).collect();
        return checked(cx, v).map(|c| (c, String::new()));
    };
    let [time, event, by] = [1, 2, 3].map(|k| a.get(k).and_then(Expr::as_str).unwrap_or("").to_string());
    let need: Vec<&str> = [&time, &event, &by].into_iter().filter(|n| !n.is_empty()).map(|n| &n[..]).collect();
    let rows = whole(cx, &t, &need)?;
    let c = t.need(cx, &time)?;
    let Some(v) = c.numbers() else { return cx.refuse(No::Input, say!("{time} is no column of numbers, so it cannot be the time", time)) };
    let e = if event.is_empty() { cx.note("No column says whether the event happened, so every row counts as an event"); vec![true; rows.len()] } else { events(cx, &t, &event, &rows)? };
    let names = if by.is_empty() { vec![String::new()] } else { groups(t.need(cx, &by)?, &rows) };
    if names.len() > 12 { return cx.refuse(No::Unsupported, say!("{by} has {n} groups. Up to 12 curves are drawn", by, n = names.len())) }
    let mut all: Vec<(String, Times)> = names.iter().map(|n| (n.clone(), vec![])).collect();
    for (k, r) in rows.iter().enumerate() {
        let g = if by.is_empty() { 0 } else { let g = t.need(cx, &by)?.at(*r).map(|x| group(&x)).unwrap_or_default(); names.iter().position(|n| *n == g).unwrap_or(0) };
        all[g].1.push((v[*r], e[k]));
    }
    checked(cx, all).map(|x| (x, c.unit.clone()))
}
fn checked(cx: &mut Cx, v: Vec<(String, Times)>) -> R<Vec<Curve>> {
    if v.iter().any(|g| g.1.is_empty()) { return cx.refuse(No::Input, "Give the times until the event, with a + where it had not happened yet: 6, 6, 6+, 7, 10+") }
    if v.iter().flat_map(|g| &g.1).any(|t| t.0 < 0.0) { return cx.refuse(No::Input, "A time cannot be below 0") }
    if !v.iter().flat_map(|g| &g.1).any(|t| t.1) { return cx.refuse(No::Undefined, "The event did not happen in any row, so there is no curve yet") }
    cx.spend(v.iter().map(|g| 60 * g.1.len() as u64).sum())?;
    cx.rests_on(Basis::Machine);
    Ok(v.into_iter().map(|g| curve(g.0, g.1)).collect())
}
fn with(x: f64, u: &str) -> String { if u.is_empty() { figure(x) } else { format!("{} {u}", figure(x)) } }
/// chi², degrees of freedom, and for each group the events that were seen and those that equal curves would give.
fn rank(v: &[Curve]) -> Option<(f64, f64, Vec<(usize, f64)>)> {
    let mut times: Vec<f64> = v.iter().flat_map(|c| c.falls.iter().map(|f| f.0)).collect();
    times.sort_by(f64::total_cmp);
    times.dedup();
    let g = v.len();
    let mut at = vec![0usize; g];
    let (mut seen, mut due, mut cov) = (vec![0usize; g], vec![0.0; g], vec![vec![0.0; g]; g]);
    for t in times {
        let mut left = vec![0.0; g];
        let mut d = vec![0usize; g];
        for (k, c) in v.iter().enumerate() {
            while at[k] < c.data.len() && c.data[at[k]].0 < t { at[k] += 1 }
            left[k] = (c.data.len() - at[k]) as f64;
            d[k] = c.data[at[k]..].iter().take_while(|x| x.0 == t).filter(|x| x.1).count();
            seen[k] += d[k];
        }
        let (n, all) = (left.iter().sum::<f64>(), d.iter().sum::<usize>() as f64);
        for i in 0..g { due[i] += all * left[i] / n }
        if n > 1.0 { let f = all * (n - all) / (n - 1.0); for i in 0..g { for j in 0..g { cov[i][j] += f * left[i] / n * (if i == j { 1.0 } else { 0.0 } - left[j] / n) } } }
    }
    // One group follows from the others
    let m = g - 1;
    let z: Vec<f64> = (0..m).map(|k| seen[k] as f64 - due[k]).collect();
    let mut a: Vec<Vec<f64>> = (0..m).map(|i| cov[i][..m].iter().copied().chain([z[i]]).collect()).collect();
    for k in 0..m {
        let p = (k..m).max_by(|x, y| a[*x][k].abs().total_cmp(&a[*y][k].abs()))?;
        a.swap(k, p);
        if a[k][k].abs() < 1e-12 { return None }
        let row = a[k].clone();
        for (i, r) in a.iter_mut().enumerate() { if i != k { let f = r[k] / row[k]; r.iter_mut().zip(&row).for_each(|(x, y)| *x -= f * y) } }
    }
    Some(((0..m).map(|k| z[k] * a[k][m] / a[k][k]).sum(), m as f64, seen.into_iter().zip(due).collect()))
}
fn title(c: &Curve) -> String { if c.name.is_empty() { "all".into() } else { c.name.clone() } }
fn small(p: f64) -> String { if p < 0.001 { "p < 0.001".into() } else { format!("p = {}", chance(p)) } }
pub fn survival(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u) = curves(cx, a)?;
    let mut rows = vec![];
    let half = |c: &Curve| c.median().map_or("not reached: more than half are left at the end".to_string(), |m| with(m, &u));
    let mut says = match &v[..] { [c] => match c.median() { Some(m) => format!("Half of them are left after {}", with(m, &u)), None => format!("More than half are left at the end, after {}: {}", with(c.last(), &u), percent(c.at(f64::MAX).0)) }, _ => format!("Half are left after: {}", v.iter().map(|c| format!("{} {}", title(c), c.median().map_or("not reached".into(), |m| with(m, &u)))).collect::<Vec<_>>().join("; ")) };
    let test = if v.len() > 1 { rank(&v) } else { None };
    if let Some((x, d, _)) = &test {
        let p = tails::chi(*x, *d);
        says += &format!(". {} (log-rank test, {})", if p < 0.05 { "The curves differ by more than chance explains" } else { "The difference is no larger than chance easily explains" }, small(p));
        rows.extend([rule("ChiSquared", Expr::real(*x)), rule("DegreesOfFreedom", Expr::real(*d)), rule("P", Expr::real(p))]);
    }
    for c in &v {
        let t = title(c);
        rows.push(rule(&format!("{t}: half are left after"), s(half(c))));
        rows.push(rule(&format!("{t}: events"), s(format!("{} of {}", c.events(), c.data.len()))));
    }
    if v.iter().any(|c| c.data.iter().any(|d| !d.1)) { cx.note("A row without the event counts as long as it was watched. That is right only if people do not leave because the event is near") }
    if let Some(l) = v.iter().map(|c| c.falls.last().map_or(0, |f| f.1)).min().filter(|l| *l < 5) { cx.note(say!("At the end only {l} left in a group, so the last steps are uncertain", l = if l == 1 { "1 is".to_string() } else { format!("{l} are") })) }
    rows.push(rule("N", Expr::from(v.iter().map(|c| c.data.len()).sum::<usize>() as i64)));
    rows.push(rule("Curves", Expr::list(v.iter().map(|c| rule(&title(c), Expr::list(c.falls.iter().map(|f| Expr::list(vec![Expr::real(f.0), Expr::real(f.3)])).collect()))).collect())));
    rows.push(rule("Names", Expr::list(vec![rule("ChiSquared", s("log-rank χ²")), rule("Curves", s("")), rule("N", s("rows used"))])));
    rows.insert(0, rule("Says", s(says)));
    Ok(Out::Done(Expr::call("FittedModel", vec![Expr::call("Hold", vec![Expr::call("SurvivalModelFit", a.to_vec())]), Expr::list(rows)])))
}
fn open(cx: &mut Cx, m: &Expr) -> R<(Vec<Curve>, String)> {
    match call_of(m).filter(|c| c.head_name() == Some("SurvivalModelFit")).cloned() { Some(c) => curves(cx, c.args()), None => cx.refuse(No::Input, "This asks for survival curves: SurvivalModelFit") }
}
/// The share that is left after a time, for each group.
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u) = open(cx, &a[0])?;
    let Some(t) = num(&a[1]).filter(|t| *t >= 0.0) else { return cx.refuse(No::Input, "Name a time, as in 12") };
    let mut rows = vec![];
    let mut says = vec![];
    for c in &v {
        let who = if c.name.is_empty() { String::new() } else { format!(" of {}", c.name) };
        if t > c.last() { cx.note(say!("The rows{who} end at {l}. What comes after that is not known", who = who.clone(), l = with(c.last(), &u))); says.push(format!("not known for {}", title(c))); continue }
        let (x, r) = c.at(t);
        says.push(format!("{}{who}", percent(x)));
        rows.push(rule(&title(c), Expr::real(x)));
        if let Some(r) = r { rows.push(rule(&format!("{}, 95% range", title(c)), s(format!("{} to {}", percent(r.0), percent(r.1))))) }
    }
    if rows.is_empty() { return cx.refuse(No::Undefined, say!("No group was watched as long as {t}", t = with(t, &u))) }
    cx.rests_on(Basis::Machine);
    rows.insert(0, rule("Says", s(format!("After {} the event has not happened yet for {}", with(t, &u), says.join(", ")))));
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call("SurvivalAt", a.to_vec())]), Expr::list(rows)])))
}
pub fn logrank(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, _) = curves(cx, a)?;
    if v.len() < 2 { return cx.refuse(No::Input, "This test compares two groups or more. Name the column with the groups, or give two lists of times") }
    let Some((x, d, e)) = rank(&v) else { return cx.refuse(No::Undefined, "These groups never stand side by side at an event, so they cannot be compared") };
    let p = tails::chi(x, d);
    let mut rows = vec![rule("Says", s(format!("{} ({})", if p < 0.05 { "The times differ by more than chance explains" } else { "The times differ by no more than chance easily explains" }, small(p)))), rule("ChiSquared", Expr::real(x)), rule("DegreesOfFreedom", Expr::real(d)), rule("P", Expr::real(p))];
    for (c, (o, e)) in v.iter().zip(&e) { rows.push(rule(&format!("{}: events seen, and expected if all were alike", title(c)), s(format!("{o} and {}", figure(*e))))) }
    rows.push(rule("Names", Expr::list(vec![rule("ChiSquared", s("χ²"))])));
    cx.note("The test sees best a difference that goes the same way all the time. Curves that cross can differ without its noticing");
    Ok(Out::Done(Expr::call("TestResult", vec![Expr::call("Hold", vec![Expr::call("LogRankTest", a.to_vec())]), Expr::list(rows)])))
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u) = open(cx, &a[0])?;
    let end = v.iter().map(Curve::last).fold(0.0, f64::max).max(1e-12);
    let mut d = Picture::new([-0.02 * end, 1.22 * end], [-0.04, 1.08]).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true));
    let mut all = vec![];
    for (k, c) in v.iter().enumerate() {
        let colour = quod_area::draw::COLOURS[6 + k % 8];
        let (mut p, mut s) = (vec![[0.0, 1.0]], 1.0);
        for f in &c.falls { p.push([f.0, s]); p.push([f.0, f.3]); s = f.3 }
        p.push([c.last(), s]);
        d = d.line(p, colour, 2.5);
        // A small stroke for each that was watched only so long
        for t in c.data.iter().filter(|t| !t.1).take(500) { let y = c.at(t.0).0; d = d.line([[t.0, y - 0.018], [t.0, y + 0.018]], colour, 1.5) }
        if v.len() > 1 { d = d.text([c.last() + 0.015 * end, s], title(c), colour, 1) }
        all.push(format!("{}: {} are left after {}", title(c), percent(s), with(c.last(), &u)));
    }
    Ok(Out::Done(d.say(say!("The share for which the event has not happened yet, falling with time, one line for each group; small strokes mark those who were watched only so long. {all}", all = all.join("; "))).done()))
}
/// The steps of the curves as a table.
pub fn steps(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u) = open(cx, &a[0])?;
    let all: Vec<(&Curve, &(f64, usize, usize, f64, f64))> = v.iter().flat_map(|c| c.falls.iter().map(move |f| (c, f))).collect();
    let col = |n: &str, u: &str, g: &dyn Fn(&(f64, usize, usize, f64, f64)) -> f64| Column::floats(n, u, all.iter().map(|x| g(x.1)).collect());
    let mut c = vec![];
    if v.len() > 1 { c.push(Column::of(cx, "group", &Expr::list(all.iter().map(|x| s(title(x.0))).collect()))?) }
    c.extend([col("time", &u, &|f| f.0), col("left before", "", &|f| f.1 as f64), col("events", "", &|f| f.2 as f64), col("share left", "", &|f| f.3), col("from", "", &|f| range(f.3, f.4).map_or(f64::NAN, |r| r.0)), col("to", "", &|f| range(f.3, f.4).map_or(f64::NAN, |r| r.1))]);
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
// ---------- two groups by counts ----------
/// {{20, 100}, {10, 100}}: so many of so many, the second is the one compared with.
pub fn odds(cx: &mut Cx, a: &[Expr]) -> R { ratio(cx, a, true) }
pub fn risk(cx: &mut Cx, a: &[Expr]) -> R { ratio(cx, a, false) }
/// Both figures, and the one that was asked for first.
fn ratio(cx: &mut Cx, a: &[Expr], odds: bool) -> R {
    let v: Vec<f64> = a[0].args().iter().flat_map(|p| p.args().iter().filter_map(num)).collect();
    let [x, n, y, m] = v[..] else { return cx.refuse(No::Input, "Give two shares, as in 20 of 100 and 10 of 100") };
    let (a1, b1, c1, d1) = (x, n - x, y, m - y);
    if x + y == 0.0 || b1 + d1 == 0.0 { return cx.refuse(No::Undefined, "It happened to nobody or to everybody in both groups, so there is nothing to compare") }
    let gap = [a1, b1, c1, d1].contains(&0.0);
    let k = if gap { 0.5 } else { 0.0 };
    if gap { cx.note("One of the four counts is 0. A half is added to each, as is usual, because the ratio would be 0 or infinite") }
    let (p, q, r, t) = (a1 + k, b1 + k, c1 + k, d1 + k);
    let z = tails::normal_place(0.025);
    let (or, eo) = ((p * t / (q * r)).ln(), (1.0 / p + 1.0 / q + 1.0 / r + 1.0 / t).sqrt());
    let (rr, er) = ((p / (p + q) / (r / (r + t))).ln(), (1.0 / p - 1.0 / (p + q) + 1.0 / r - 1.0 / (r + t)).sqrt());
    let g = |l: f64, e: f64| format!("{} to {}", figure((l - z * e).exp()), figure((l + z * e).exp()));
    if cx.explains() { cx.step("OddsStep", s(format!("{} to {} and {} to {}", figure(a1), figure(b1), figure(c1), figure(d1))), s(format!("({} × {}) / ({} × {}) = {}", figure(p), figure(t), figure(q), figure(r), figure(or.exp())))) }
    let (name, l, e) = if odds { ("odds ratio", or, eo) } else { ("relative risk", rr, er) };
    let clear = (l / e).abs() > z;
    let says = format!("{name} {}, 95%: {}. {}", figure(l.exp()), g(l, e), if clear { "1 is not in the range, so the groups differ by more than chance easily explains" } else { "1 is in the range, so the groups may be alike" });
    let diff = x / n - y / m;
    let mut rows = vec![rule("Says", s(says)), rule("odds ratio", Expr::real(or.exp())), rule("95% range of the odds ratio", s(g(or, eo))), rule("ratio of the shares (relative risk)", Expr::real(rr.exp())), rule("95% range of the relative risk", s(g(rr, er))), rule("shares", s(format!("{} and {}", percent(x / n), percent(y / m)))), rule("difference of the shares", s(format!("{} percentage points", figure((1e6 * diff).round() / 1e4))))];
    if diff != 0.0 { rows.push(rule("one more or less for every", Expr::real(1.0 / diff.abs()))) }
    cx.note("The odds ratio divides odds and the relative risk divides shares. The odds ratio lies further from 1, and only for rare things are they nearly the same");
    cx.note("These are figures about the two groups. They say nothing about one person, and no cause is shown by them");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(if odds { "OddsRatio" } else { "RelativeRisk" }, a.to_vec())]), Expr::list(rows)])))
}
// ---------- every group with every other ----------
/// Tukey's test in the form of Kramer for groups of any size.
pub fn tukey(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u) = if let Some(t) = Table::of(&a[0]) {
        let [y, by] = [1, 2].map(|k| a.get(k).and_then(Expr::as_str).unwrap_or("").to_string());
        let rows = whole(cx, &t, &[&y, &by])?;
        let c = t.need(cx, &y)?;
        let Some(x) = c.numbers() else { return cx.refuse(No::Input, say!("{y} is no column of numbers", y)) };
        let b = t.need(cx, &by)?;
        let names = groups(b, &rows);
        let mut v: Vec<(String, Vec<f64>)> = names.iter().map(|n| (n.clone(), vec![])).collect();
        if names.len() < rows.len() { for r in &rows { if let Some(k) = b.at(*r).and_then(|g| names.iter().position(|n| *n == group(&g))) { v[k].1.push(x[*r]) } } }
        (v, c.unit.clone())
    } else {
        (a[0].args().iter().enumerate().map(|(k, g)| { let (n, g) = g.args_of("Rule").map_or((None, g), |r| (r[0].as_str().map(String::from), &r[1])); (n.unwrap_or_else(|| format!("group {}", k + 1)), (0..g.len()).filter_map(|k| num(&g.at(k)?)).collect()) }).collect(), String::new())
    };
    if v.len() < 3 { return cx.refuse(No::Input, "This test is for three groups or more. For two there is the t test") }
    if v.len() > 20 { return cx.refuse(No::Unsupported, "Up to 20 groups are compared") }
    if v.iter().any(|g| g.1.len() < 2) { return cx.refuse(No::Input, "Each group needs two values or more") }
    let m: Vec<f64> = v.iter().map(|g| g.1.iter().sum::<f64>() / g.1.len() as f64).collect();
    let n: usize = v.iter().map(|g| g.1.len()).sum();
    let free = (n - v.len()) as f64;
    let spread = v.iter().zip(&m).map(|(g, m)| g.1.iter().map(|x| (x - m).powi(2)).sum::<f64>()).sum::<f64>() / free;
    if spread == 0.0 { return cx.refuse(No::Undefined, "Nothing scatters within the groups, so there is no measure for a difference") }
    cx.spend((v.len() * v.len()) as u64 * 400_000)?;
    let q = crate::solve::range_place(0.05, v.len(), free);
    let mut rows = vec![];
    let mut clear = vec![];
    for i in 0..v.len() {
        for j in 0..i {
            let d = m[i] - m[j];
            let e = (spread / 2.0 * (1.0 / v[i].1.len() as f64 + 1.0 / v[j].1.len() as f64)).sqrt();
            let p = crate::solve::range(d.abs() / e, v.len(), free);
            if p < 0.05 { clear.push(format!("{} and {}", v[j].0, v[i].0)) }
            rows.push(rule(&format!("{} - {}", v[i].0, v[j].0), s(format!("{} (95%: {} to {}), {}", with(d, &u), figure(d - q * e), figure(d + q * e), small(p)))));
        }
    }
    let says = if clear.is_empty() { "No two groups differ by more than chance easily explains".to_string() } else { format!("These differ by more than chance easily explains: {}", clear.join("; ")) };
    rows.insert(0, rule("Says", s(says)));
    rows.push(rule("critical range at 5%", Expr::real(q)));
    rows.push(rule("degrees of freedom within the groups", Expr::real(free)));
    cx.note("All pairs are tested together, so that the chance of even one false alarm is 5%. The test supposes that the values scatter alike in all groups");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::call("TestResult", vec![Expr::call("Hold", vec![Expr::call("TukeyTest", a.to_vec())]), Expr::list(rows)])))
}
pub fn studentized(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(q), Some(k), Some(v)) = (num(&a[0]), a[1].as_i64().filter(|k| (2..=100).contains(k)), num(&a[2]).filter(|v| *v >= 2.0)) else { return cx.refuse(No::Input, "The range is above 0, for 2 to 100 groups and 2 degrees of freedom or more") };
    cx.rests_on(Basis::Machine);
    if q > 1000.0 { return cx.refuse(No::Unsupported, "Ranges above 1000 standard errors are not worked out; the chance is next to nothing") }
    cx.spend(400_000)?;
    Ok(Out::Done(Expr::real(crate::solve::range(q, k as usize, v))))
}
