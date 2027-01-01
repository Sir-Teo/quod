//! Values in the course of time as Rust sees them. `TimeSeries[times, values, about]` is what is saved and printed; nobody
//! outside this file has to know that form.
//!
//! `times` is a list of numbers, of times such as `Quantity[3, "s"]` or of dates, one for each value and growing, or
//! `{"every", start, step}`. From a number the step is a number above 0, and from a date a time or one of the words Day,
//! Week, Month, Quarter and Year, which go by the calendar. `Missing[]` among the values is a gap. `about` has rules:
//! `"unit"` of the values, `"clock"`, the unit of times that are no dates, and `"zone"`.
use crate::{forms::said, say, tables, tables::Column, unit, Cx, No, Out, R};
use quod_expr::{Data, Expr};

/// The steps that go by the calendar.
pub const STEPS: &[&str] = &["Day", "Week", "Month", "Quarter", "Year"];

/// When the values are.
#[derive(Clone, Debug, PartialEq)]
pub enum Clock {
    /// Plain numbers, in this unit or without one.
    Number(String),
    /// Days since the beginning of 1970, as plots of dates have them too.
    Date,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub clock: Clock,
    pub times: Vec<f64>,
    /// Between two values, if it is always the same: 1/8000 for sound. Months are not equally long, so they have none.
    pub step: Option<f64>,
    /// In the unit of the series, and no number, `NaN`, in a gap.
    pub values: Vec<f64>,
    /// Of the values, `""` if they are plain numbers.
    pub unit: String,
}
impl Series {
    /// A series, or nothing if this is none. All values as numbers of the machine.
    pub fn of(e: &Expr) -> Option<Series> {
        let [t, v, about] = e.args_of("TimeSeries")? else { return None };
        let word = |k| said(about, k).and_then(Expr::as_str).unwrap_or("").to_string();
        let values = floats(v)?;
        let (mut times, mut step) = (vec![], None);
        if let Some((start, by)) = every(t) {
            let first = moment(start)?;
            match by.as_str() {
                Some(w) => for k in 0..values.len() { times.push(on(first, w, k)?) },
                None => {
                    let s = if dated(start) { unit::base(by).and_then(|b| tables::number(&b.0))? / 86400.0 } else { tables::number(by)? };
                    step = Some(s);
                    times.extend((0..values.len()).map(|k| first + k as f64 * s));
                }
            }
            if matches!(by.as_str(), Some("Day")) { step = Some(1.0) }
            if matches!(by.as_str(), Some("Week")) { step = Some(7.0) }
        } else if t.as_packed().is_some() {
            times = floats(t)?;
        } else {
            for k in 0..t.len() { times.push(moment(&t.at(k)?)?) }
        }
        let clock = if every(t).map_or_else(|| t.at(0).is_some_and(|x| dated(&x)), |s| dated(s.0)) { Clock::Date } else { Clock::Number(word("clock")) };
        if step.is_none() && times.len() > 1 {
            let s = (times[times.len() - 1] - times[0]) / (times.len() - 1) as f64;
            if times.iter().enumerate().all(|(k, t)| (t - times[0] - k as f64 * s).abs() <= 1e-9 * s.abs()) { step = Some(s) }
        }
        Some(Series { clock, times, step, values, unit: word("unit") })
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
    /// The same moments with other values, as after a filter. `unit` is that of the new values.
    pub fn with(e: &Expr, values: Vec<f64>, unit: &str) -> Expr {
        let gap = values.iter().any(|x| x.is_nan());
        let v = if gap { Expr::list(values.into_iter().map(|x| if x.is_nan() { Expr::call("Missing", vec![]) } else { Expr::real(x) }).collect()) } else { Expr::reals(values) };
        let a = e.args();
        let mut about: Vec<Expr> = a[2].args().iter().filter(|r| r.args().first().and_then(Expr::as_str) != Some("unit")).cloned().collect();
        if !unit.is_empty() { about.push(Expr::call("Rule", vec![Expr::str("unit"), Expr::str(unit)])) }
        Expr::call("TimeSeries", vec![a[0].clone(), v, Expr::list(about)])
    }
}
fn floats(v: &Expr) -> Option<Vec<f64>> {
    match v.as_packed().map(|p| p.data()) {
        Some(Data::F64(v)) => Some(v.clone()),
        Some(Data::I64(v)) => Some(v.iter().map(|x| *x as f64).collect()),
        _ => (0..v.len()).map(|k| { let x = v.at(k)?; if x.head_name() == Some("Missing") { Some(f64::NAN) } else { tables::number(&x) } }).collect(),
    }
}
fn every(t: &Expr) -> Option<(&Expr, &Expr)> {
    match t.args() { [w, start, step] if w.as_str() == Some("every") => Some((start, step)), _ => None }
}
fn dated(e: &Expr) -> bool {
    e.head_name() == Some("DateObject")
}
fn parts(e: &Expr) -> Option<Vec<i64>> {
    let [v, ..] = e.args_of("DateObject")? else { return None };
    (0..v.len()).map(|k| v.at(k)?.as_i64()).collect::<Option<Vec<_>>>().filter(|v| matches!(v[..], [_, m, d] | [_, m, d, ..] if (1..=12).contains(&m) && (1..=31).contains(&d) && matches!(v.len(), 3 | 6)))
}
fn moment(e: &Expr) -> Option<f64> {
    if !dated(e) { return tables::number(e) }
    let v = parts(e)?;
    let clock = if v.len() == 6 { (v[3] * 3600 + v[4] * 60 + v[5]) as f64 / 86400.0 } else { 0.0 };
    Some(day(v[0], v[1], v[2]) as f64 + clock)
}
/// Step `k` of the calendar from this day on. A month without a 31st takes its last day.
fn on(first: f64, step: &str, k: usize) -> Option<f64> {
    let (n, k) = (first.floor() as i64, i64::try_from(k).ok()?);
    let months = match step { "Day" => return Some(first + k as f64), "Week" => return Some(first + 7.0 * k as f64), "Month" => 1, "Quarter" => 3, "Year" => 12, _ => return None };
    let (y, m, d) = civil(n);
    let m = m + months * k;
    Some(((day(y, m, 1) + d - 1).min(day(y, m + 1, 1) - 1)) as f64 + first.fract())
}
/// Days since the beginning of 1970 by the calendar in force today. `m` may be any number of months.
pub fn day(y: i64, m: i64, d: i64) -> i64 {
    let (y, m) = (y + (m - 3).div_euclid(12), (m - 3).rem_euclid(12));
    365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * m + 2) / 5 + d - 719_469
}
/// Year, month and day of such a number.
pub fn civil(n: i64) -> (i64, i64, i64) {
    let n = n + 719_468;
    let (era, e) = (n.div_euclid(146_097), n.rem_euclid(146_097));
    let y = (e - e / 1460 + e / 36_524 - e / 146_096) / 365;
    let d = e - (365 * y + y / 4 - y / 100);
    let m = (5 * d + 2) / 153;
    (era * 400 + y + i64::from(m > 9), if m > 9 { m - 9 } else { m + 3 }, d - (153 * m + 2) / 5 + 1)
}
fn date(t: f64) -> Expr {
    let s = (t * 86400.0).round() as i64;
    let ((y, m, d), s) = (civil(s.div_euclid(86400)), s.rem_euclid(86400));
    Expr::call("DateObject", vec![Expr::ints(if s == 0 { vec![y, m, d] } else { vec![y, m, d, s / 3600, s / 60 % 60, s % 60] })])
}

// ---------- the functions of the form ----------
pub(crate) fn formed(e: &Expr) -> bool {
    let [t, v, about] = e.args() else { return false };
    let step = |start: &Expr, by: &Expr| match by.as_str() {
        Some(w) => dated(start) && STEPS.contains(&w),
        None if dated(start) => unit::base(by).is_some_and(|b| Some(b.1) == unit::unit("s").map(|s| s.dim) && tables::number(&b.0).is_some_and(|x| x > 0.0)),
        None => tables::number(by).is_some_and(|x| x > 0.0),
    };
    let named = |k| said(about, k).is_none_or(|u| u.as_str().is_some_and(|u| unit::unit(u).is_some()));
    if !(t.is_list() && v.is_list() && crate::forms::rules(about) && named("unit") && named("clock")) { return false }
    if let Some((start, by)) = every(t) { return moment(start).is_some() && step(start, by) }
    // Letters may stand there while somebody still types; numbers and dates have to grow
    let at: Vec<Option<f64>> = (0..t.len()).map(|k| moment(&t.at(k)?)).collect();
    t.len() == v.len() && at.windows(2).all(|w| !matches!((w[0], w[1]), (Some(a), Some(b)) if a >= b))
}
/// `TimeSeries[{{time, value}, ...}]` and `TimeSeries[values, {start, step}]`
pub(crate) fn make(cx: &mut Cx, a: &[Expr]) -> R {
    let rule = |k: &str, u: &str| Expr::call("Rule", vec![Expr::str(k), Expr::str(u)]);
    let n = a[0].len();
    if n == 0 { return cx.refuse(No::Input, "A series needs values, such as TimeSeries[{3, 5, 4}]") }
    cx.spend(40 * n as u64)?;
    let pair = |x: &Expr| x.is_list() && x.len() == 2;
    let (mut about, times, values);
    if (0..n).all(|k| a[0].at(k).is_some_and(|x| pair(&x))) {
        if !a[1].is_empty() { return cx.refuse(No::Input, "These values have their times beside them, so a start and a step are too much") }
        let col = |j: usize| (0..n).filter_map(|k| a[0].at(k)?.at(j)).collect::<Vec<_>>();
        let (t, v) = (col(0), Column::of(cx, "values", &Expr::list(col(1)))?);
        let mut all: Vec<(f64, usize)> = vec![];
        let when = Column::of(cx, "times", &Expr::list(t.clone()))?;
        for (k, x) in t.iter().enumerate() {
            let at = if dated(x) { moment(x) } else if when.kind == "number" && !when.missing(k) { when.numbers().and_then(|v| v.get(k).copied()) } else { None };
            let Some(at) = at else { return cx.refuse(No::Input, crate::say!("{t} is no time. Write numbers, times such as 3 s or dates", t = x.text(40).0.to_string())) };
            all.push((at, k));
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(w) = all.windows(2).find(|w| w[0].0 == w[1].0) { return cx.refuse(No::Input, crate::say!("Two values have the same time {t}", t = t[w[0].1].text(40).0.to_string())) }
        about = if when.unit.is_empty() { vec![] } else { vec![rule("clock", &when.unit)] };
        times = Expr::list(all.iter().filter_map(|x| if when.kind == "number" { when.values.at(x.1) } else { Some(t[x.1].clone()) }).collect());
        let l = v.list();
        values = (Expr::list(all.iter().filter_map(|x| if v.missing(x.1) { l.at(x.1) } else { v.values.at(x.1) }).collect()), v);
    } else {
        let v = Column::of(cx, "values", &a[0])?;
        let (start, step) = match a[1].len() { 0 => (Expr::from(0), Expr::from(1)), 2 => (a[1].at(0).unwrap(), a[1].at(1).unwrap()), _ => return cx.refuse(No::Input, "Say where the times begin and how far apart they are, such as {0, 1}") };
        // From 0 on in steps of 2 seconds: both in the unit of the step
        about = vec![];
        let (start, step) = match step.args_of("Quantity") {
            Some([m, u]) if !dated(&start) => {
                let u = u.as_str().unwrap_or("");
                let from = if start.args_of("Quantity").is_some() { cx.value(&Expr::call("Part", vec![Expr::call("ConvertTo", vec![start, Expr::str(u)]), Expr::from(1)]))? } else { start };
                about.push(rule("clock", u));
                (from, m.clone())
            }
            _ => (start, step),
        };
        times = Expr::list(vec![Expr::str("every"), start, step]);
        let gaps = v.gaps.is_empty();
        values = (if gaps { v.values.clone() } else { let l = v.list(); Expr::list((0..n).filter_map(|k| if v.missing(k) { l.at(k) } else { v.values.at(k) }).collect()) }, v);
    }
    if values.1.kind != "number" { return cx.refuse(No::Input, "The values of a series are numbers or quantities") }
    if !values.1.unit.is_empty() { about.push(rule("unit", &values.1.unit)) }
    let e = Expr::call("TimeSeries", vec![times, values.0, Expr::list(about)]);
    if formed(&e) { Ok(Out::Done(e)) } else { cx.refuse(No::Input, "These are no times of a series. From a number the step is a number above 0; from a date it is a time or one of the words Day, Week, Month, Quarter and Year") }
}
pub(crate) fn kept(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20 * (a[0].len() + a[1].len()) as u64)?;
    let e = Expr::call("TimeSeries", a.to_vec());
    if formed(&e) { Ok(Out::Done(e)) } else { cx.refuse(No::Input, "This is no series. It needs equally many times and values, each time later than the one before, and units that there are, as in TimeSeries[{0, 1, 2}, {3, 5, 4}, {\"unit\" -> \"m\"}]") }
}
/// All times and all values, as people write them.
fn both(cx: &mut Cx, e: &Expr) -> R<(Vec<Expr>, Vec<Expr>)> {
    let (Some(s), [t, v, about]) = (Series::of(e), e.args()) else { return cx.refuse(No::Input, "This series has values that are no numbers") };
    cx.spend(20 * s.len() as u64)?;
    let mut times = vec![];
    for k in 0..s.len() {
        times.push(match (&s.clock, every(t)) {
            (Clock::Date, _) => date(s.times[k]),
            (Clock::Number(u), Some((start, step))) => unit::quantity(cx.value(&Expr::call("Plus", vec![start.clone(), Expr::call("Times", vec![Expr::from(k as i64), step.clone()])]))?, u),
            (Clock::Number(u), None) => unit::quantity(t.at(k).unwrap(), u),
        });
    }
    let u = said(about, "unit").and_then(Expr::as_str).unwrap_or("");
    Ok((times, (0..v.len()).filter_map(|k| v.at(k)).map(|x| if x.head_name() == Some("Missing") { x } else { unit::quantity(x, u) }).collect()))
}
pub(crate) fn pairs(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, v) = both(cx, &a[0])?;
    Ok(Out::Done(Expr::list(t.into_iter().zip(v).map(|(t, v)| Expr::list(vec![t, v])).collect())))
}
pub(crate) fn times(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::list(both(cx, &a[0])?.0)))
}
pub(crate) fn values(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::list(both(cx, &a[0])?.1)))
}
/// The value at a time. Between two values it is taken from the straight line, which is said.
pub(crate) fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, v) = both(cx, &a[0])?;
    cx.spend(20 * t.len() as u64)?;
    // Numbers, days or lengths of time from the first moment
    let since = |cx: &mut Cx, x: &Expr| -> R<Option<quod_num::Rat>> {
        let d = cx.value(&Expr::call("Subtract", vec![x.clone(), t[0].clone()]))?;
        Ok(match d.args_of("Quantity") { Some([n, u]) => match unit::unit(u.as_str().unwrap_or("")) { Some(u) if u.pi == 0 => n.as_rat().map(|n| &n * &u.factor), _ => None }, _ => d.as_rat() })
    };
    let Some(x) = since(cx, &a[1])? else { return cx.refuse(No::Input, say!("{x} is no time of this series", x = a[1])) };
    let mut all = vec![];
    for k in &t { match since(cx, k)? { Some(r) => all.push(r), None => return cx.refuse(No::Unsupported, "The times of this series cannot be compared with one another") } }
    let k = all.partition_point(|r| *r < x);
    let gap = |e: &Expr| e.args_of("Missing").is_some();
    if k < all.len() && all[k] == x { return if gap(&v[k]) { cx.refuse(No::Undefined, "There is a gap in the series at this time") } else { Ok(Out::Done(v[k].clone())) } }
    if k == 0 || k == all.len() { return cx.refuse(No::Undefined, "The series begins and ends elsewhere, and nothing is known of this time") }
    if gap(&v[k - 1]) || gap(&v[k]) { return cx.refuse(No::Undefined, "There is a gap in the series around this time") }
    cx.note("There is no value at this time. This is the one on the straight line between its neighbours");
    let share = Expr::rat(&(&x - &all[k - 1]) / &(&all[k] - &all[k - 1]));
    let step = Expr::call("Times", vec![share, Expr::call("Subtract", vec![v[k].clone(), v[k - 1].clone()])]);
    Ok(Out::Done(cx.value(&Expr::call("Plus", vec![v[k - 1].clone(), step]))?))
}
pub(crate) fn long(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1)?;
    Ok(Out::Done(Expr::from(a[0].args()[1].len() as i64)))
}
pub(crate) fn text(e: &Expr) -> String {
    let [_, v, _] = e.args() else { return e.to_string() };
    format!("a series of {} values", v.len())
}
/// The call for the library of pictures: dates below if the series has some.
pub(crate) fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(s) = Series::of(&a[0]) else { return cx.refuse(No::Input, "This series has values that are no numbers") };
    cx.spend(20 * s.len() as u64)?;
    let gaps = s.values.iter().filter(|x| x.is_nan()).count();
    if gaps == s.len() { return cx.refuse(No::Input, "There is no value in this series") }
    if gaps > 0 { cx.note(crate::say!("{gaps} of {n} values are missing and left out", gaps, n = s.len())) }
    let d = s.clock == Clock::Date;
    let l = Expr::list(s.times.iter().zip(&s.values).filter(|x| !x.1.is_nan()).map(|(t, v)| Expr::list(vec![if d { date(*t) } else { Expr::real(*t) }, Expr::real(*v)])).collect());
    Ok(Out::Done(Expr::call(if d { "DateListPlot" } else { "ListLinePlot" }, vec![l])))
}
