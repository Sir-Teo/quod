//! What people type for values in the course of time: plain lists, lists with gaps, values with a year, a month or a day
//! before them, points of a time and a value. And one form for all of them inside this area.
use quod_area::series::{Clock, Series};
use quod_area::{fold, unit, say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(a: &str, b: Expr) -> Expr {
    Expr::call("Rule", vec![s(a), b])
}
pub fn num(e: &Expr) -> Option<f64> {
    quod_area::draw::num(e)
}
/// A number as an exact one. 0.9 of the machine is the 9/10 that somebody typed.
pub fn exact(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| unit::exact(&e.as_real()?.to_string())?.as_rat())
}
pub fn missing() -> Expr {
    Expr::call("Missing", vec![])
}
fn is_missing(e: &Expr) -> bool {
    e.head_name() == Some("Missing")
}

// ---------- values ----------
const GAPS: &[&str] = &["?", "-", "_", "--", "x", "na", "n/a", "nan", "missing", "none", "gap", "null", "no value", "no data", "*"];
const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
const DAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
/// Words that may stand before the values and say nothing about how they are to be read.
const BEFORE: &[&str] = &["the", "these", "this", "following", "my", "our", "values", "value", "data", "series", "time", "numbers", "list", "figures", "readings", "monthly", "weekly", "daily", "quarterly", "yearly", "annual", "hourly", "sales", "visitors", "temperatures", "measurements", "of", "for", "with", "are", "were", ":"];

/// When a value was: a number, or a day of the calendar.
#[derive(Clone, PartialEq)]
enum When {
    /// Of what kind, and which: the months of a year are counted on into the next one.
    Place(&'static str, i64, i64),
    Day([i64; 3]),
}
fn when(t: &str) -> Option<When> {
    let t = fold(t.trim());
    let t = t.trim_matches(['(', ')']).trim();
    let short = |all: &[&str]| all.iter().position(|m| t.trim_end_matches('.') == *m || t.len() >= 3 && m.starts_with(t.trim_end_matches('.'))).map(|k| k as i64 + 1);
    if t.chars().next()?.is_alphabetic() {
        if let Some(m) = short(&MONTHS) { return Some(When::Place("month", m, 12)) }
        if let Some(d) = short(&DAYS) { return Some(When::Place("day of the week", d, 7)) }
        if let Some(q) = t.strip_prefix('q').and_then(|q| q.trim().parse::<i64>().ok()).filter(|q| (1..=4).contains(q)) { return Some(When::Place("quarter", q, 4)) }
        for w in ["day", "week", "month", "year", "hour", "minute", "period", "quarter", "step", "round"] {
            if let Some(n) = t.strip_prefix(w).and_then(|r| r.trim().parse::<i64>().ok()) { return Some(When::Place(w, n, 0)) }
        }
        return None;
    }
    let part: Vec<&str> = t.split('-').collect();
    if let [y, m, d] = part[..] {
        let v = [y.parse().ok()?, m.parse().ok()?, d.parse().ok()?];
        let long = [31, if v[0] % 4 == 0 && (v[0] % 100 != 0 || v[0] % 400 == 0) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        return (y.len() == 4 && (1..=12).contains(&v[1]) && (1..=long[v[1] as usize - 1]).contains(&v[2])).then_some(When::Day(v));
    }
    t.parse::<i64>().ok().filter(|y| t.len() == 4 && (1000..3000).contains(y)).map(|y| When::Place("year", y, 0))
}
/// One value: a number, a quantity or a gap.
fn one(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches('.');
    if GAPS.contains(&&*fold(t)) { return Some(missing()) }
    let t = t.replace('−', "-");
    unit::exact(&t).filter(|x| num(x).is_some()).or_else(|| unit::read(&t))
}
fn kept(times: Expr, v: Vec<Expr>) -> Option<Expr> {
    let u = v.iter().find_map(|x| x.args_of("Quantity")).and_then(|q| q[1].as_str()).unwrap_or("").to_string();
    // The unit of the last value is that of all: 12, 15, 18 kg
    let bare = |x: &Expr| x.args_of("Quantity").is_none() && !is_missing(x);
    let behind = !u.is_empty() && v.last().is_some_and(|x| !bare(x)) && v[..v.len() - 1].iter().all(|x| bare(x) || is_missing(x));
    let v = v.iter().map(|x| match x.args_of("Quantity") { Some(q) => (q[1].as_str() == Some(&u)).then(|| q[0].clone()), None if bare(x) && !u.is_empty() && !behind => None, None => Some(x.clone()) }).collect::<Option<Vec<_>>>()?;
    if v.iter().filter(|x| !is_missing(x)).count() < 2 { return None }
    Some(Expr::call("TimeSeries", vec![times, Expr::list(v), Expr::list(if u.is_empty() { vec![] } else { vec![rule("unit", s(u))] })]))
}
pub fn data(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.len() > 200_000 || !t.contains(|c: char| c.is_ascii_digit()) { return None }
    let mut t = t;
    while let Some((w, r)) = t.split_once(char::is_whitespace) {
        if !BEFORE.contains(&&*fold(w).trim_end_matches(':')) { break }
        t = r.trim_start();
    }
    // (0, 3), (2, 5), (3, 8): a time and a value each
    let inner = match t.as_bytes() { [b'{', b'{', .., b'}', b'}'] | [b'[', b'[', .., b']', b']'] | [b'[', b'(', .., b')', b']'] | [b'{', b'(', .., b')', b'}'] => &t[1..t.len() - 1], _ => t };
    if inner.starts_with(['(', '{', '[']) && inner[1..].contains(['(', '{', '[']) {
        let parts: Vec<&str> = inner.split([')', '}', ']']).map(|p| p.trim().trim_start_matches([',', ';']).trim()).filter(|p| !p.is_empty()).collect();
        let pairs = parts.iter().map(|p| { let (a, b) = p.strip_prefix(['(', '{', '['])?.split_once([',', ';'])?; Some((unit::exact(a.trim())?, one(b)?)) }).collect::<Option<Vec<_>>>()?;
        if pairs.windows(2).any(|w| num(&w[0].0) >= num(&w[1].0)) { return None }
        let (a, b): (Vec<Expr>, Vec<Expr>) = pairs.into_iter().unzip();
        return kept(Expr::list(a), b);
    }
    let t = t.strip_prefix("c(").map_or(t, |_| &t[1..]);
    let t = match t.as_bytes() { [b'(', .., b')'] | [b'[', .., b']'] | [b'{', .., b'}'] => t[1..t.len() - 1].trim(), _ => t };
    let t = t.replace(", and ", ", ").replace(" and ", ", ");
    let parts: Vec<&str> = if t.contains([',', ';', '\n']) { t.trim_end_matches([',', ';', '\n']).split([',', ';', '\n']).map(str::trim).collect() } else { t.split_whitespace().collect() };
    // "the next value of 5, 7": nobody begins or ends with a gap that he does not name
    if parts.first().is_some_and(|p| p.is_empty()) || parts.last().is_some_and(|p| p.is_empty()) { return None }
    // Between spaces alone these are signs: 5 - 3, 4 x 6
    if parts.len() < 2 || !t.contains([',', ';', '\n']) && parts.iter().any(|p| matches!(*p, "-" | "--" | "x" | "*" | "_")) { return None }
    // A name of a time before each value
    let named: Option<Vec<(When, Expr)>> = parts.iter().map(|p| {
        let (a, b) = p.split_once([':', '=']).or_else(|| p.rsplit_once(char::is_whitespace))?;
        Some((when(a)?, one(b)?))
    }).collect();
    if let Some(n) = named {
        let v: Vec<Expr> = n.iter().map(|x| x.1.clone()).collect();
        if n.iter().all(|x| matches!(x.0, When::Day(_))) {
            let days: Vec<[i64; 3]> = n.iter().filter_map(|x| match x.0 { When::Day(d) => Some(d), _ => None }).collect();
            if days.windows(2).any(|w| w[0] >= w[1]) { return None }
            return kept(Expr::list(days.into_iter().map(|d| Expr::call("DateObject", vec![Expr::ints(d.to_vec())])).collect()), v);
        }
        let (mut at, mut kind, mut add) = (vec![], "", 0);
        for (w, _) in &n {
            let When::Place(k, x, round) = w else { return None };
            if !kind.is_empty() && kind != *k { return None }
            kind = k;
            if at.last().is_some_and(|l| x + add <= *l) { add += round }
            if at.last().is_some_and(|l| x + add <= *l) { return None }
            at.push(x + add);
        }
        return kept(Expr::ints(at), v);
    }
    let v: Vec<Expr> = parts.iter().map(|p| if p.is_empty() { Some(missing()) } else { one(p) }).collect::<Option<_>>()?;
    if v.iter().all(|x| num(x).is_some()) { return Some(Expr::list(v)) }
    kept(Expr::list(vec![s("every"), Expr::from(1), Expr::from(1)]), v)
}
/// Numbers only, one after the other.
pub fn plain(t: &str) -> Option<Expr> {
    data(t).filter(is_plain)
}
pub fn is_plain(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| num(&x).is_some()))
}
/// With times, gaps or units.
pub fn timed(t: &str) -> Option<Expr> {
    data(t).filter(is_timed)
}
pub fn is_timed(e: &Expr) -> bool {
    is_data(e) && !is_plain(e)
}
pub fn is_data(e: &Expr) -> bool {
    e.args_of("TimeSeries").is_some_and(|a| a.len() == 3 && a[1].len() > 1) || e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| num(&x).is_some() || is_missing(&x)))
}
pub fn said(e: &Expr) -> String {
    let show = |x: &Expr| if is_missing(x) { "missing".into() } else if x.as_int().is_some() { x.to_string() } else { num(x).map_or(x.to_string(), |v| v.to_string()) };
    let (v, u, t) = match e.args_of("TimeSeries") { Some([t, v, about]) => (v.clone(), quod_area::forms::said(about, "unit").and_then(Expr::as_str).unwrap_or("").to_string(), Some(t)), _ => (e.clone(), String::new(), None) };
    let every = t.is_none_or(|t| t.at(0).is_some_and(|w| w.as_str() == Some("every")));
    let at = |k: usize| -> String {
        let x = v.at(k).map_or(String::new(), |x| show(&x));
        match t.filter(|_| !every).and_then(|t| t.at(k)) {
            Some(d) => format!("{}: {x}", d.args_of("DateObject").and_then(|d| d.first()).map_or_else(|| show(&d), |d| (0..d.len()).filter_map(|k| d.at(k)?.as_i64()).map(|n| format!("{n:02}")).collect::<Vec<_>>().join("-"))),
            None => x,
        }
    };
    let n = v.len();
    let l = (0..if n > 14 { 9 } else { n }).map(at).collect::<Vec<_>>().join(", ");
    format!("{l}{}{}", if n > 14 { format!(", ... ({n} values)") } else { String::new() }, if u.is_empty() { u } else { format!(" ({u})") })
}

/// The values with their times. Of a plain list the first one has the time 1.
pub struct Data {
    pub t: Vec<f64>,
    /// No number in a gap.
    pub v: Vec<f64>,
    pub unit: String,
    pub dated: bool,
    /// Between two times, if that is always the same.
    pub step: Option<f64>,
}
impl Data {
    /// Those that are there.
    pub fn there(&self) -> Vec<[f64; 2]> {
        self.t.iter().zip(&self.v).filter(|x| !x.1.is_nan()).map(|(t, v)| [*t, *v]).collect()
    }
    pub fn gaps(&self) -> usize {
        self.v.iter().filter(|v| v.is_nan()).count()
    }
    pub fn time(&self, t: f64) -> Expr {
        if self.dated { let (y, m, d) = quod_area::series::civil(t.round() as i64); Expr::call("DateObject", vec![Expr::ints(vec![y, m, d])]) } else { real(t) }
    }
    pub fn time_text(&self, t: f64) -> String {
        if self.dated { let (y, m, d) = quod_area::series::civil(t.round() as i64); format!("{y}-{m:02}-{d:02}") } else if t.fract() == 0.0 { format!("{t}") } else { quod_area::forms::figure(t) }
    }
    pub fn times(&self, t: impl Iterator<Item = f64>) -> Expr {
        Expr::list(t.map(|t| self.time(t)).collect())
    }
    /// "12.5 kg"
    pub fn show(&self, x: f64) -> String {
        let f = quod_area::forms::figure(x);
        if self.unit.is_empty() { f } else { format!("{f} {}", self.unit) }
    }
    pub fn with_unit(&self, x: f64) -> Expr {
        if self.unit.is_empty() { real(x) } else { Expr::call("Quantity", vec![real(x), s(&*self.unit)]) }
    }
    pub fn a_step(&self) -> &'static str {
        if self.dated { "day" } else { "step" }
    }
}
pub fn real(x: f64) -> Expr {
    if x.fract() == 0.0 && x.abs() < 1e15 { Expr::from(x as i64) } else { Expr::real(x) }
}
pub fn open(cx: &mut Cx, e: &Expr, least: usize) -> R<Data> {
    let n = if e.is_list() { e.len() } else { e.args().get(1).map_or(0, Expr::len) };
    cx.spend(60 * n as u64)?;
    let d = if e.is_list() {
        let v = (0..n).filter_map(|k| e.at(k)).map(|x| num(&x).unwrap_or(f64::NAN)).collect();
        Data { t: (1..=n).map(|k| k as f64).collect(), v, unit: String::new(), dated: false, step: Some(1.0) }
    } else {
        let Some(t) = Series::of(e) else { return cx.refuse(No::Input, "This series has values that are no numbers") };
        Data { t: t.times, v: t.values, unit: t.unit, dated: t.clock == Clock::Date, step: t.step }
    };
    let have = n - d.gaps();
    if have < least { return cx.refuse(No::Input, say!("This needs at least {least} values, and there are {have}", least, have)) }
    if d.v.iter().any(|v| v.is_infinite()) { return cx.refuse(No::Input, "One of the values is infinite") }
    Ok(d)
}
/// Says how many values are missing.
pub fn mind(cx: &mut Cx, d: &Data) {
    let gaps = d.gaps();
    if gaps > 0 { cx.note(say!("{gaps} of {n} values are missing. They are left out and not taken for 0", gaps, n = d.v.len())) }
}
/// Steps of one length and no gap, for what counts places.
pub fn even(cx: &mut Cx, d: &Data) -> R<()> {
    if d.gaps() > 0 { return cx.refuse(No::Input, "This needs a value at every step, and some are missing. FillGaps puts values between their neighbours into the gaps, if you want that") }
    if d.step.is_none() { return cx.refuse(No::Input, "This needs steps that are all equally long, and these times are not evenly spaced") }
    Ok(())
}

// ---------- small things ----------
fn whole(t: &str, words: &[&str]) -> Option<Expr> {
    let t = fold(t.trim());
    let mut w: Vec<&str> = t.split_whitespace().filter(|w| !words.contains(w)).collect();
    if w.len() != 1 { return None }
    let n = match w.pop()? { "one" => "1", "two" => "2", "three" => "3", "four" => "4", "five" => "5", "six" => "6", "seven" => "7", "ten" => "10", "twelve" => "12", x => x };
    n.trim_end_matches("-day").parse::<i64>().ok().map(Expr::from)
}
const STEPS: &[&str] = &["the", "next", "last", "a", "of", "values", "value", "steps", "step", "points", "point", "months", "month", "days", "day", "weeks", "week", "years", "year", "quarters", "quarter", "hours", "hour", "periods", "period", "terms", "ahead", "entries", "size", "length", "=", "minutes"];
pub fn width(t: &str) -> Option<Expr> {
    whole(t, STEPS).filter(is_width)
}
pub fn is_width(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (1..=1_000_000).contains(&n))
}
pub fn season(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    Some(Expr::from(match t.as_str() { "quarterly" | "quarter" | "quarters" => 4, "monthly" | "month" | "months" => 12, "weekly" | "day of the week" | "weekday" | "days of the week" => 7, "hourly" | "hour of the day" => 24, _ => return width(&t).filter(is_season) }))
}
pub fn is_season(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (2..=10_000).contains(&n))
}
/// One of some words, each with other names for it.
fn among(t: &str, all: &[(&'static str, &[&str])]) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_start_matches("the ").trim_start_matches("a ").trim_end_matches(" method").trim_end_matches(" rule").trim();
    all.iter().find(|(n, o)| *n == t || o.contains(&t)).map(|x| s(x.0))
}
pub const RULES: &[(&str, &[&str])] = &[
    ("line", &["trend line", "linear trend", "linear", "straight line", "trend", "regression", "linear regression", "least squares"]),
    ("last value", &["last", "naive", "random walk", "same as last time", "persistence"]),
    ("mean", &["average", "overall average", "overall mean"]),
    ("drift", &["random walk with drift", "average step", "drift from the last value"]),
    ("smoothing", &["exponential smoothing", "simple exponential smoothing", "single exponential smoothing", "ses"]),
    ("smoothing with trend", &["holt", "holt's", "holt linear", "double exponential smoothing", "double smoothing", "holt's linear trend"]),
    ("last season", &["seasonal naive", "naive seasonal", "same as last season", "season", "seasonal"]),
];
pub fn method(t: &str) -> Option<Expr> {
    among(t, RULES)
}
pub fn is_method(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| RULES.iter().any(|r| r.0 == t))
}
pub const PLACES: &[(&str, &[&str])] = &[("behind", &["trailing", "past", "backward", "backwards"]), ("centred", &["centered", "center", "centre", "middle"])];
pub fn place(t: &str) -> Option<Expr> {
    among(t, PLACES)
}
pub fn is_place(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| PLACES.iter().any(|r| r.0 == t))
}
pub const JOINS: &[(&str, &[&str])] = &[("adding", &["additive", "additively", "add", "sum"]), ("multiplying", &["multiplicative", "multiplicatively", "product", "ratio", "ratio to moving average"])];
pub fn join(t: &str) -> Option<Expr> {
    among(t, JOINS)
}
pub fn is_join(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| JOINS.iter().any(|r| r.0 == t))
}
pub const FILLS: &[(&str, &[&str])] = &[("line", &["linear", "interpolation", "linear interpolation", "straight line"]), ("last value", &["last", "previous", "previous value", "forward fill", "ffill", "carry forward"]), ("mean", &["average"])];
pub fn fill(t: &str) -> Option<Expr> {
    among(t, FILLS)
}
pub fn is_fill(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| FILLS.iter().any(|r| r.0 == t))
}
/// 95%, 0.8: how sure a range is to be.
pub fn sure(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["confidence", "interval", "range", "level", "prediction", "sure"].iter().fold(t, |t, w| t.replace(w, " "));
    let t = t.trim();
    let r = match t.strip_suffix('%').or(t.strip_suffix("percent")) { Some(n) => &unit::exact(n.trim())?.as_rat()? / &Rat::from(100), None => unit::exact(t)?.as_rat()? };
    Some(Expr::rat(r)).filter(is_sure)
}
pub fn is_sure(e: &Expr) -> bool {
    num(e).is_some_and(|x| (0.5..=0.999).contains(&x))
}
pub fn percent(x: f64) -> String {
    format!("{}%", quod_area::forms::figure((x * 1e8).round() / 1e6))
}
pub fn said_share(e: &Expr) -> String {
    num(e).map_or(e.to_string(), percent)
}
pub fn said_word(e: &Expr) -> String {
    e.as_str().unwrap_or("").into()
}
