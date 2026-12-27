//! Averages that move along, changes from value to value, and gaps.
use crate::{draw::*, read::*};
use quod_area::forms::figure;
use quod_area::tables::{Column, Table};
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

fn window(cx: &Cx, e: &Expr, n: usize) -> R<usize> {
    match e.as_i64().and_then(|k| usize::try_from(k).ok()) { Some(k) if k >= 1 && k <= n => Ok(k), _ => cx.refuse(No::Input, say!("There are {n} values, so the window is from 1 to {n} long", n)) }
}
/// The average of the last `k` steps at every time, or of those around it, and how many values went into it.
fn averages(cx: &mut Cx, d: &Data, k: usize, centred: bool) -> R<Vec<(f64, usize)>> {
    let n = d.t.len();
    // Times without one step are measured by the shortest distance
    let step = d.step.unwrap_or_else(|| d.t.windows(2).map(|w| w[1] - w[0]).fold(f64::INFINITY, f64::min));
    let (long, e) = (k as f64 * step, 1e-9 * step);
    if d.t[n - 1] - d.t[0] + step < long - e { return cx.refuse(No::Input, "The window is longer than the whole series") }
    if d.step.is_none() { cx.note(say!("These times are not evenly spaced. The window is a length of time, {long}{u}, and holds as many values as fall into it", long = figure(long), u = if d.dated { " days" } else { "" })) }
    cx.spend((n * k.min(n) * 4) as u64)?;
    // A centred window of even length has half of the outermost values on both sides
    let half = if centred && k.is_multiple_of(2) && d.step.is_some() { 0.5 } else { 1.0 };
    let (back, on) = if !centred { (long - step, 0.0) } else if half < 1.0 { (0.5 * long, 0.5 * long) } else { (0.5 * (long - step), 0.5 * (long - step)) };
    Ok((0..n).map(|j| {
        let (from, to) = (d.t[j] - back, d.t[j] + on);
        if from < d.t[0] - e || to > d.t[n - 1] + e { return (f64::NAN, 0) }
        let (mut sum, mut weight, mut many) = (0.0, 0.0, 0);
        for i in d.t.partition_point(|t| *t < from - e)..d.t.partition_point(|t| *t <= to + e) {
            if d.v[i].is_nan() { continue }
            let w = if half < 1.0 && ((d.t[i] - from).abs() <= e || (d.t[i] - to).abs() <= e) { 0.5 } else { 1.0 };
            sum += w * d.v[i];
            weight += w;
            many += 1;
        }
        (if many > 0 { sum / weight } else { f64::NAN }, many)
    }).collect())
}
fn moved(cx: &mut Cx, a: &[Expr]) -> R<(Data, Vec<(f64, usize)>)> {
    let d = open(cx, &a[0], 2)?;
    let (k, centred) = (window(cx, &a[1], d.v.len())?, a[2].as_str() == Some("centred"));
    let m = averages(cx, &d, k, centred)?;
    cx.rests_on(Basis::Machine);
    Ok((d, m))
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, m) = moved(cx, a)?;
    mind(cx, &d);
    let centred = a[2].as_str() == Some("centred");
    cx.note(if centred { "Each average stands in the middle of its window. At both ends there is none, because the window would reach out of the series" } else { "Each average is of the value beside it and those before it. The first ones are missing, because their window would begin before the series" });
    if d.gaps() > 0 { cx.note("The last column says how many values an average has. The fewer, the less it says") }
    let even = centred && a[1].as_i64().is_some_and(|k| k % 2 == 0);
    if even { cx.note("The window has an even length, so the outermost value on both sides counts half") }
    let time = Column::of(cx, "time", &d.times(d.t.iter().copied()))?;
    let mut c = vec![time, Column::floats("value", &d.unit, d.v.clone()), Column::floats("average", &d.unit, m.iter().map(|m| m.0).collect())];
    if d.gaps() > 0 || d.step.is_none() { c.push(Column { name: "values in it".into(), kind: "number", unit: String::new(), values: Expr::ints(m.iter().map(|m| m.1 as i64).collect()), gaps: vec![] }) }
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, m) = moved(cx, a)?;
    let m = track(&d, &m.iter().map(|m| m.0).collect::<Vec<_>>());
    let f = Frame::new([d.t[0], d.t[d.t.len() - 1]], d.v.iter().copied(), &|t| d.time_text(t)).line(&track(&d, &d.v), "dim", 1.0).dots(&track(&d, &d.v), "dim").line(&m, "series1", 2.5).name(0, "moving average", "series1");
    Ok(Out::Done(f.p.say(say!("The values in grey and their moving average over {k} steps as a thick line", k = a[1].clone())).done()))
}
/// From each value to the next, over a gap too.
pub fn changes(cx: &mut Cx, a: &[Expr]) -> R {
    let d = open(cx, &a[0], 2)?;
    let k = a[1].as_i64().and_then(|k| usize::try_from(k).ok()).unwrap_or(1);
    if k >= d.v.len() { return cx.refuse(No::Input, say!("There are {n} values, so none is {k} steps before another", n = d.v.len(), k)) }
    mind(cx, &d);
    let before = |j: usize| if j < k { f64::NAN } else { d.v[j - k] };
    let step: Vec<f64> = (0..d.v.len()).map(|j| d.v[j] - before(j)).collect();
    let part: Vec<f64> = (0..d.v.len()).map(|j| if before(j) > 0.0 { 100.0 * step[j] / before(j) } else { f64::NAN }).collect();
    if d.v.iter().any(|v| *v <= 0.0) { cx.note("From a value of 0 or below no change in percent can be told") }
    if d.step.is_none() { cx.note("These times are not evenly spaced: some of the changes took longer than others") }
    let time = Column::of(cx, "time", &d.times(d.t.iter().copied()))?;
    cx.rests_on(Basis::Machine);
    let c = vec![time, Column::floats("value", &d.unit, d.v.clone()), Column::floats("change", &d.unit, step), Column::floats("change in percent", "", part)];
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
/// The values with a guess in every gap that has one, and in words where the guesses come from.
fn guesses(cx: &mut Cx, a: &[Expr]) -> R<(Data, Vec<f64>, &'static str)> {
    let d = open(cx, &a[0], 2)?;
    let q = d.there();
    let (gaps, mean) = (d.gaps(), q.iter().map(|q| q[1]).sum::<f64>() / q.len() as f64);
    let way = a[1].as_str().unwrap_or("line");
    let v: Vec<f64> = d.t.iter().zip(&d.v).map(|(t, v)| {
        if !v.is_nan() { return *v }
        let k = q.partition_point(|q| q[0] < *t);
        match way {
            "mean" => mean,
            "last value" => if k > 0 { q[k - 1][1] } else { f64::NAN },
            _ => if k > 0 && k < q.len() { q[k - 1][1] + (q[k][1] - q[k - 1][1]) * (t - q[k - 1][0]) / (q[k][0] - q[k - 1][0]) } else { f64::NAN },
        }
    }).collect();
    let left = v.iter().filter(|x| x.is_nan()).count();
    let how = match way { "mean" => "the average of all the others", "last value" => "the same as the value before", _ => "on the straight line between its neighbours" };
    if gaps == 0 { cx.note("There is no gap in these values, so nothing was filled") } else {
        cx.note(say!("{n} put in, {how}. What is put in is a guess and no measurement: whatever is worked out from it looks more certain than it is", n = if gaps - left == 1 { "1 value was".to_string() } else { format!("{} values were", gaps - left) }, how = format!("each {how}")));
    }
    if left > 0 { cx.note(say!("{left} at an end stay empty, because there is no value on that side", left)) }
    if way == "mean" && gaps > 0 { cx.note("The average in every gap makes the values look calmer than they are") }
    cx.rests_on(Basis::Machine);
    Ok((d, v, how))
}
pub fn guess(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, v, how) = guesses(cx, a)?;
    let new: Vec<usize> = (0..v.len()).filter(|k| d.v[*k].is_nan() && !v[*k].is_nan()).collect();
    let [first, ..] = new[..] else { return cx.refuse(No::Input, "There is no gap between these values. Write a question mark where one is missing: 10, ?, 20") };
    let says = if new.len() == 1 { format!("A guess for the gap is {}, {how}", d.show(v[first])) } else { format!("Guesses for the gaps, each {how}: {}", new.iter().take(12).map(|k| d.show(v[*k])).collect::<Vec<_>>().join(", ")) };
    let rows = std::iter::once(rule("Says", s(says))).chain(new.iter().take(100).map(|k| rule(&format!("{} {}", if d.dated { "on" } else { "at" }, d.time_text(d.t[*k])), d.with_unit(v[*k])))).collect();
    crate::trend::result("Findings", "GapGuess", a, rows)
}
pub fn fill(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, v, _) = guesses(cx, a)?;
    let left = v.iter().filter(|x| x.is_nan()).count();
    let times = if a[0].is_list() { Expr::list(vec![s("every"), Expr::from(1), Expr::from(1)]) } else { a[0].args()[0].clone() };
    let v: Vec<Expr> = v.into_iter().map(|x| if x.is_nan() { missing() } else { real(x) }).collect();
    if a[0].is_list() && left == 0 { return Ok(Out::Done(Expr::list(v))) }
    Ok(Out::Done(Expr::call("TimeSeries", vec![times, Expr::list(v), if a[0].is_list() { Expr::list(vec![]) } else { a[0].args()[2].clone() }])))
}
/// The values from one time to another.
pub fn cut(cx: &mut Cx, a: &[Expr]) -> R {
    let d = open(cx, &a[0], 1)?;
    let (Some(from), Some(to), 2) = (a[1].at(0), a[1].at(1), a[1].len()) else { return cx.refuse(No::Input, "Say from when to when, such as {2, 5}") };
    let at = |e: &Expr| match e.args_of("DateObject").and_then(|v| v.first()) {
        Some(p) if d.dated => Some(quod_area::series::day(p.at(0)?.as_i64()?, p.at(1).and_then(|m| m.as_i64()).unwrap_or(1), p.at(2).and_then(|m| m.as_i64()).unwrap_or(1)) as f64),
        _ if d.dated => None,
        _ => num(e),
    };
    let (Some(from), Some(to)) = (at(&from), at(&to)) else { return cx.refuse(No::Input, if d.dated { "The times of this series are dates, so the two ends have to be dates as well" } else { "The two ends are numbers, as the times of this series are" }) };
    let keep: Vec<usize> = (0..d.t.len()).filter(|k| (from..=to).contains(&d.t[*k])).collect();
    if keep.is_empty() { return cx.refuse(No::Undefined, "There is no value between these two times") }
    let v = if a[0].is_list() { a[0].clone() } else { a[0].args()[1].clone() };
    let about = if a[0].is_list() { Expr::list(vec![]) } else { a[0].args()[2].clone() };
    Ok(Out::Done(Expr::call("TimeSeries", vec![d.times(keep.iter().map(|k| d.t[*k])), Expr::list(keep.iter().filter_map(|k| v.at(*k)).collect()), about])))
}
