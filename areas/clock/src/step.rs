//! Steps of months, weeks and working days, lists of days, and days counted by their kind.
use crate::count::quantity;
use crate::day::*;
use crate::feast;
use crate::format::universal;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
/// What a step is counted in: months, or seconds, or days of a kind.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Unit {
    Months(i64),
    Seconds(i64),
    Kind(Kind),
}
/// The units by name, from the longest to the shortest, with the unit of a quantity that stands for them.
const UNITS: &[(&str, Unit, &str)] = &[
    ("millennium", Unit::Months(12000), "years"), ("century", Unit::Months(1200), "years"), ("decade", Unit::Months(120), "years"), ("year", Unit::Months(12), "years"), ("quarter", Unit::Months(3), "months"), ("month", Unit::Months(1), "months"),
    ("fortnight", Unit::Seconds(14 * DAY), "weeks"), ("week", Unit::Seconds(7 * DAY), "weeks"), ("day", Unit::Seconds(DAY), "days"), ("hour", Unit::Seconds(3600), "h"), ("minute", Unit::Seconds(60), "min"), ("second", Unit::Seconds(1), "s"),
];
/// Place in [`UNITS`], or a kind of day.
fn unit(t: &str) -> Option<(usize, Unit)> {
    let low = fold(t);
    let one = match low.as_str() { "centuries" => "century", "millennia" => "millennium", "yr" | "a" => "year", "mo" => "month", "wk" => "week", "d" => "day", "h" | "hr" => "hour", "min" => "minute", "s" | "sec" => "second", l => l.strip_suffix('s').unwrap_or(l) };
    UNITS.iter().position(|u| u.0 == one).map(|k| (k, UNITS[k].1)).or_else(|| Kind::of(t).filter(|k| *k != Kind::Any).map(|k| (usize::MAX, Unit::Kind(k))))
}
/// `{2, "Week"}`, `"Month"`, `3`, `Quantity[3, "Months"]`, or a list of such steps.
fn steps(e: &Expr) -> Option<Vec<(Rat, Unit)>> {
    if let Some(n) = e.as_i64() {
        return Some(vec![(Rat::from(n), Unit::Seconds(DAY))]);
    }
    if let Some(t) = e.as_str() {
        return Some(vec![(Rat::from(1), unit(t)?.1)]);
    }
    if let Some([n, u]) = e.args_of("Quantity") {
        return Some(vec![(n.as_rat()?, unit(u.as_str()?)?.1)]);
    }
    if !e.is_list() || e.is_empty() {
        return None;
    }
    if let (2, Some(n), Some(u)) = (e.len(), e.at(0)?.as_rat(), e.at(1)?.as_str()) {
        return Some(vec![(n, unit(u)?.1)]);
    }
    (0..e.len()).map(|k| e.at(k).filter(|x| x.as_i64().is_none()).and_then(|x| steps(&x))).collect::<Option<Vec<_>>>().map(|v| v.concat())
}
const STEP: &str = "A step is a whole number of days, a length of time, or a number with the name of a unit in braces, such as 2 and \"Month\". The units are Year, Quarter, Month, Week, Day, Hour, Minute, Second and BusinessDay, and a day of the week";
/// A moment so much later. Months are counted first, and the last day of a month stands for one that it does not have.
fn step(cx: &mut Cx, t: i64, by: &[(Rat, Unit)], times: i64) -> R<i64> {
    let mut by = by.to_vec();
    by.sort_by_key(|b| match b.1 { Unit::Months(_) => 0, Unit::Seconds(_) => 1, Unit::Kind(_) => 2 });
    let (mut t, mut whole) = (t, 0i128);
    let bad = |cx: &Cx, x: &Rat| cx.refuse(No::Input, say!("Count in a whole number of these steps, not {x}", x = Expr::rat(x.clone())));
    for (n, u) in &by {
        let k = (n * &Rat::from(times)).to_f64();
        if k.abs() > 1e14 {
            return cx.refuse(No::Unsupported, "This leads out of the years 1 to 9999, which is as far as dates go here");
        }
        match u {
            Unit::Months(m) => {
                let x = n * &Rat::from(m * times);
                let Some(x) = Expr::rat(x).as_i64() else { return bad(cx, n).map(|_: i64| 0) };
                whole += x as i128;
                continue;
            }
            Unit::Seconds(s) => {
                let x = n * &Rat::from(*s);
                let Some(x) = Expr::rat(&x * &Rat::from(times)).as_i64() else { return bad(cx, n).map(|_: i64| 0) };
                t = after(cx, t, whole as i64)? + x;
                whole = 0;
            }
            Unit::Kind(kind) => {
                let Some(k) = Expr::rat(n.clone()).as_i64().and_then(|k| k.checked_mul(times)).filter(|k| k.abs() <= 400_000) else { return bad(cx, n).map(|_: i64| 0) };
                t = after(cx, t, whole as i64)?;
                whole = 0;
                let s = t.rem_euclid(DAY);
                t = go(cx, t.div_euclid(DAY), k, *kind, None)? * DAY + s;
            }
        }
    }
    let t = after(cx, t, whole as i64)?;
    within(cx, t.div_euclid(DAY))?;
    Ok(t)
}
fn after(cx: &Cx, t: i64, k: i64) -> R<i64> {
    if k == 0 {
        return Ok(t);
    }
    let n = within(cx, t.div_euclid(DAY))?;
    if k.abs() > 130_000 { cx.refuse(No::Unsupported, "This leads out of the years 1 to 9999, which is as far as dates go here") } else { Ok(within(cx, months(n, k))? * DAY + t.rem_euclid(DAY)) }
}
pub fn date_plus(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, s) = get(&a[0]);
    let by = match steps(&a[1]) {
        Some(v) => v,
        // Every other length of time
        None if a[1].args_of("Quantity").is_some() => match crate::count::seconds(cx, &a[1]) {
            Ok(s) => vec![(Rat::from(s), Unit::Seconds(1))],
            Err(_) => return cx.refuse(No::Input, "Only a length of time can be added to a day, such as 3 days or 2 months"),
        },
        None => return cx.refuse(No::Input, STEP),
    };
    let t0 = n * DAY + s.unwrap_or(0);
    if let (Some(_), true) = (zone(&a[0]), by.iter().any(|b| matches!(b.1, Unit::Seconds(x) if x < DAY))) {
        // Hours go by the moment, and not by what the clocks show
        let z = Expr::str(zone(&a[0]).unwrap_or(""));
        let Some(u) = universal(cx, &a[0])? else { return cx.refuse(No::Input, STEP) };
        let p = crate::zone::place(cx, &z)?;
        let u = step(cx, u, &by, 1)?;
        return done(moment_in(p.local(u), Some(p.key())));
    }
    let t = step(cx, t0, &by, 1)?;
    if by.iter().any(|b| matches!(b.1, Unit::Months(_))) && date(t.div_euclid(DAY))[2] < date(n)[2] && by.len() == 1 {
        cx.note("The month in which this ends has no such day, so it is its last one");
    }
    done(if let Some(z) = zone(&a[0]) { moment_in(t, Some(z)) } else if s.is_none() && t % DAY == 0 { day(t / DAY) } else { moment(t) })
}
pub fn date_difference(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (zone(&a[0]).is_some(), zone(&a[1]).is_some());
    if x != y {
        return cx.refuse(No::Input, "One of the two has a time zone and the other has none. Write the zone of both");
    }
    let t = |e: &Expr| { let (n, s) = get(e); n * DAY + s.unwrap_or(0) };
    let (t0, t1) = if x { (universal(cx, &a[0])?.unwrap_or(0), universal(cx, &a[1])?.unwrap_or(0)) } else { (t(&a[0]), t(&a[1])) };
    if a[2].is_sym("Automatic") {
        return done(quantity(Rat::frac(t1 - t0, DAY), "d"));
    }
    let names: Vec<String> = if a[2].is_list() { a[2].args().iter().filter_map(|u| u.as_str().map(String::from)).collect() } else { a[2].as_str().map(String::from).into_iter().collect() };
    let mut us: Vec<(usize, Unit)> = names.iter().filter_map(|u| unit(u)).collect();
    if us.is_empty() || us.len() != names.len() || names.len() != if a[2].is_list() { a[2].len() } else { 1 } {
        return cx.refuse(No::Input, "The distance is given in Year, Quarter, Month, Week, Day, Hour, Minute, Second or BusinessDay, or in a list of these units");
    }
    us.sort_by_key(|u| u.0);
    us.dedup();
    if let [(_, Unit::Kind(k))] = us[..] {
        let (x, y) = (t0.div_euclid(DAY), t1.div_euclid(DAY));
        told(cx, k);
        cx.note("The first day is not counted, and the last one is");
        return done(Expr::from(if y >= x { tally(cx, x + 1, y, k, None)? } else { -tally(cx, y, x - 1, k, None)? }));
    }
    if us.iter().any(|u| matches!(u.1, Unit::Kind(_))) {
        return cx.refuse(No::Input, "Days of a kind cannot stand with other units in one list");
    }
    let (from, to, sign) = if t1 < t0 { (t1, t0, -1i64) } else { (t0, t1, 1) };
    // Months as often as they fit, then what is shorter; the last unit takes the rest
    let back = |k: i64| months(from.div_euclid(DAY), k) * DAY + from.rem_euclid(DAY);
    let (mut out, mut gone, mut at) = (vec![], 0i64, from);
    for (k, (place, u)) in us.iter().enumerate() {
        let last = k + 1 == us.len();
        let name = if us.len() == 1 || !matches!(UNITS[*place].0, "quarter" | "fortnight" | "decade" | "century" | "millennium") { UNITS[*place].2 } else { "" };
        if name.is_empty() {
            return cx.refuse(No::Input, "In a list the units are Year, Month, Week, Day, Hour, Minute and Second");
        }
        let n = match u {
            Unit::Months(m) => {
                let most = (date(to.div_euclid(DAY))[0] - date(at.div_euclid(DAY))[0]) * 12 / m + 12 / m + 1;
                let n = (0..=most).rev().find(|n| back(gone + n * m) <= to).unwrap_or(0);
                let (a, b) = (back(gone + n * m), back(gone + (n + 1) * m));
                gone += n * m;
                at = a;
                let part = if last { Rat::frac(to - a, b - a) } else { Rat::from(0) };
                if last && to > a && us.len() == 1 {
                    cx.note(say!("{n} whole ones, and {r} of the {all} days of the next", n, r = Expr::rat(Rat::frac(to - a, DAY)), all = Expr::rat(Rat::frac(b - a, DAY))));
                }
                // A quarter is three months, and so on
                let many = match UNITS[*place].0 { "quarter" => 3, "decade" => 10, "century" => 100, "millennium" => 1000, _ => 1 };
                &(&Rat::from(n) + &part) * &Rat::from(many)
            }
            Unit::Seconds(s) => {
                let n = (to - at) / s;
                let all = if last { Rat::frac(to - at, *s) } else { Rat::from(n) };
                at += n * s;
                if UNITS[*place].0 == "fortnight" { &all * &Rat::from(2) } else { all }
            }
            Unit::Kind(_) => Rat::from(0),
        };
        let name = if n == Rat::from(1) { name.strip_suffix('s').filter(|t| t.len() > 2).unwrap_or(name) } else { name };
        out.push(quantity(&n * &Rat::from(sign), name));
    }
    if us.len() == 1 && matches!(UNITS[us[0].0].0, "quarter" | "decade" | "century" | "millennium" | "fortnight") {
        cx.note(say!("Said in {u}", u = UNITS[us[0].0].2));
    }
    done(if a[2].is_list() && out.len() > 1 { Expr::list(out) } else { out.remove(0) })
}
/// A distance in two units or more, in words.
pub fn in_units(cx: &mut Cx, a: &[Expr]) -> R {
    date_difference(cx, a)
}
/// `months and days`, `weeks and days`, `years, months and days`
pub fn read_units(t: &str) -> Option<Expr> {
    let low = fold(t).replace(" and ", ",");
    let v: Vec<&str> = low.split(',').map(str::trim).filter(|w| !w.is_empty()).collect();
    let good = |w: &&str| UNITS.iter().any(|u| w.strip_suffix('s') == Some(u.0)) && !matches!(*w, "quarters" | "fortnights" | "decades" | "centuries");
    (v.len() > 1 && v.iter().all(|w| good(w))).then(|| Expr::list(v.iter().map(|w| { let w = &w[..w.len() - 1]; Expr::str(w[..1].to_uppercase() + &w[1..]) }).collect()))
}
pub fn is_units(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && e.args().len() == e.len() && e.args().iter().all(|u| u.as_str().and_then(unit).is_some_and(|u| u.0 < UNITS.len()))
}
pub fn date_range(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, s), (y, e)) = (get(&a[0]), get(&a[1]));
    let (from, to) = (x * DAY + s.unwrap_or(0), y * DAY + e.unwrap_or(if s.is_some() { DAY - 1 } else { 0 }));
    let by = steps(&a[2]).or_else(|| Some(vec![(Rat::from(crate::count::seconds(cx, &a[2]).ok().filter(|_| a[2].args_of("Quantity").is_some())?), Unit::Seconds(1))]));
    let Some(by) = by else { return cx.refuse(No::Input, STEP) };
    let zero = by.iter().all(|b| b.0 == Rat::from(0));
    let timed = s.is_some() || by.iter().any(|b| matches!(b.1, Unit::Seconds(u) if (&b.0 * &Rat::from(u)).to_f64() % DAY as f64 != 0.0));
    let first = if zero { from } else { step(cx, from, &by, 1)? };
    if zero || first == from {
        return cx.refuse(No::Input, "The step is not 0: it is a number of days, or a unit such as \"Week\", \"Month\", \"Quarter\" or \"Year\"");
    }
    let up = first > from;
    let mut v = vec![];
    // Days of a kind begin with the first of them
    let begin = match by[..] { [(_, Unit::Kind(k))] if !kind_is(from.div_euclid(DAY), k) => 1, _ => 0 };
    for k in begin.. {
        let t = match step(cx, from, &by, k) { Ok(t) => t, Err(e) => if v.is_empty() { return Err(e) } else { break } };
        if if up { t > to } else { t < to } {
            break;
        }
        if v.len() >= 5000 {
            return cx.refuse(No::Unsupported, "These are more than 5000 days. Take a longer step");
        }
        cx.spend(300)?;
        v.push(if timed { moment(t) } else { day(t.div_euclid(DAY)) });
        if to.div_euclid(DAY) >= number(9999, 12, 1) && t.div_euclid(DAY) >= number(9999, 1, 1) && up && step(cx, from, &by, k + 1).is_err() {
            break;
        }
    }
    done(Expr::list(v))
}

// ---------- kinds of days ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Any,
    /// Monday to Friday
    Weekday,
    /// The same without the holidays of a country
    Working,
    Weekend,
    On(i64),
    First,
    Last,
}
impl Kind {
    pub fn of(t: &str) -> Option<Kind> {
        let low = fold(t.trim());
        let one = low.strip_suffix('s').unwrap_or(&low);
        Some(match one {
            "day" | "all" | "calendar day" | "date" => Kind::Any,
            "weekday" | "week day" => Kind::Weekday,
            "businessday" | "business day" | "working day" | "workday" | "work day" | "workingday" => Kind::Working,
            "weekend" | "weekendday" | "weekend day" => Kind::Weekend,
            "beginningofmonth" | "first day of the month" => Kind::First,
            "endofmonth" | "last day of the month" => Kind::Last,
            _ => Kind::On(WEEKDAYS.iter().position(|w| w.to_lowercase() == one)? as i64),
        })
    }
    fn name(self) -> &'static str {
        match self { Kind::Any => "Day", Kind::Weekday => "Weekday", Kind::Working => "BusinessDay", Kind::Weekend => "Weekend", Kind::First => "BeginningOfMonth", Kind::Last => "EndOfMonth", Kind::On(w) => WEEKDAYS[w as usize] }
    }
}
fn kind_is(n: i64, k: Kind) -> bool {
    match k { Kind::Any => true, Kind::Weekday | Kind::Working => weekday(n) < 5, Kind::Weekend => weekday(n) > 4, Kind::On(w) => weekday(n) == w, Kind::First => date(n)[2] == 1, Kind::Last => date(n + 1)[2] == 1 }
}
/// `fridays`, `working days`
pub fn read_kind(t: &str) -> Option<Expr> {
    Kind::of(t).map(|k| Expr::str(k.name()))
}
pub fn is_kind(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| Kind::of(t).is_some())
}
fn kind(cx: &Cx, e: &Expr) -> R<Kind> {
    match e.as_str().and_then(Kind::of) { Some(k) => Ok(k), None => cx.refuse(No::Input, "A kind of day is \"Weekday\", \"Weekend\", \"BusinessDay\", \"EndOfMonth\", \"BeginningOfMonth\" or a day of the week") }
}
fn told(cx: &mut Cx, k: Kind) {
    if k == Kind::Working {
        cx.note("Monday to Friday. Holidays are not left out, because no country is named");
    }
}
/// The holidays of a country that are left out, if one is named.
fn free(cx: &mut Cx, e: &Expr, k: Kind) -> R<Option<&'static feast::Land>> {
    if e.as_str() == Some("None") || e.is_sym("None") || e.is_sym("Automatic") {
        told(cx, k);
        return Ok(None);
    }
    if k != Kind::Working {
        return cx.refuse(No::Input, "Holidays of a country matter only for working days: \"BusinessDay\"");
    }
    let Some(t) = e.as_str() else { return cx.refuse(No::Input, "A country is named in quotes, such as \"Germany\"") };
    let l = crate::almanac::land(cx, t)?;
    cx.note(say!("Saturdays, Sundays and the public holidays of {l} are left out", l = l.name));
    source(cx, l.law, "which days are holidays");
    Ok(Some(l))
}
/// Is a day of the kind, with the holidays of a country?
fn fits(cx: &mut Cx, n: i64, k: Kind, l: Option<&'static feast::Land>) -> R<bool> {
    let Some(l) = l.filter(|_| k == Kind::Working && weekday(n) < 5) else { return Ok(kind_is(n, k)) };
    crate::almanac::covered(cx, date(n)[0])?;
    cx.spend(3000)?;
    Ok(!l.year(date(n)[0]).iter().any(|d| d.2 == n))
}
/// So many days of a kind from a day on, which is not counted itself.
fn go(cx: &mut Cx, n: i64, k: i64, kind: Kind, l: Option<&'static feast::Land>) -> R<i64> {
    let (mut n, mut left, way) = (n, k.abs(), k.signum());
    if l.is_none() && kind == Kind::Any {
        return within(cx, n + k);
    }
    // Whole weeks at once
    let per = match kind { Kind::Weekday | Kind::Working if l.is_none() => 5, Kind::Weekend => 2, Kind::On(_) => 1, _ => 0 };
    if per > 0 && left > per {
        let w = (left - 1) / per;
        n += 7 * w * way;
        left -= w * per;
    }
    while left > 0 {
        n = within(cx, n + way)?;
        cx.spend(50)?;
        left -= fits(cx, n, kind, l)? as i64;
    }
    Ok(n)
}
/// Days of a kind from `a` to `b`, both counted.
fn tally(cx: &mut Cx, a: i64, b: i64, kind: Kind, l: Option<&'static feast::Land>) -> R<i64> {
    if b < a {
        return Ok(0);
    }
    if kind == Kind::Any {
        return Ok(b - a + 1);
    }
    let (mut n, mut all) = (a, 0);
    let per = match kind { Kind::Weekday | Kind::Working if l.is_none() => 5, Kind::Weekend => 2, Kind::On(_) => 1, _ => 0 };
    if per > 0 {
        let w = (b - a + 1) / 7;
        (n, all) = (a + 7 * w, w * per);
    }
    while n <= b {
        cx.spend(50)?;
        all += fits(cx, n, kind, l)? as i64;
        n += 1;
    }
    Ok(all)
}
pub fn day_range(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y, k) = (get(&a[0]).0, get(&a[1]).0, kind(cx, &a[2])?);
    let l = free(cx, &a[3], k)?;
    list(cx, x, y, k, l)
}
fn list(cx: &mut Cx, x: i64, y: i64, k: Kind, l: Option<&'static feast::Land>) -> R {
    let mut v = vec![];
    for n in x..=y {
        cx.spend(50)?;
        if fits(cx, n, k, l)? {
            v.push(n);
        }
        if v.len() > 5000 {
            return cx.refuse(No::Unsupported, "These are more than 5000 days. Take a shorter time");
        }
    }
    done(Expr::list(v.into_iter().map(day).collect()))
}
pub fn day_count(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y, k) = (get(&a[0]).0, get(&a[1]).0, kind(cx, &a[2])?);
    let l = free(cx, &a[3], k)?;
    if y < x {
        return cx.refuse(No::Input, "The second day lies before the first one");
    }
    let n = tally(cx, x + 1, y, k, l)?;
    let first = fits(cx, x, k, l)? as i64;
    cx.note(if first > 0 { say!("The first day is not counted, and the last one is. With both it is {n}", n = n + 1) } else { "The first day is not of this kind, so it makes no difference whether it is counted".into() });
    done(Expr::from(n))
}
pub fn day_match(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (get(&a[0]).0, kind(cx, &a[1])?);
    let l = free(cx, &a[2], k)?;
    let yes = fits(cx, n, k, l)?;
    cx.note(say!("It is a {w}", w = WEEKDAYS[weekday(n) as usize]));
    done(Expr::bool(yes))
}
pub fn business_day(cx: &mut Cx, a: &[Expr]) -> R {
    day_match(cx, &[a[0].clone(), Expr::str("BusinessDay"), a[1].clone()])
}
pub fn day_plus(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (get(&a[0]).0, kind(cx, &a[2])?);
    let Some(by) = a[1].as_i64().filter(|n| n.abs() <= 400_000) else { return cx.refuse(No::Unsupported, "At most 400000 days of a kind can be counted off here") };
    let l = free(cx, &a[3], k)?;
    cx.note("The first day itself is not counted");
    let n = go(cx, n, by, k, l)?;
    done(day(n))
}
pub fn day_round(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (get(&a[0]).0, kind(cx, &a[1])?);
    let l = free(cx, &a[3], k)?;
    if fits(cx, n, k, l)? {
        cx.note("The day is one of this kind already");
        return done(day(n));
    }
    let way = match a[2].as_str().map(fold).as_deref() { Some("next" | "following") => 1, Some("previous" | "preceding") => -1, Some("nearest") => 0, _ => return cx.refuse(No::Input, "Rounding goes to the \"Next\", the \"Previous\" or the \"Nearest\" such day") };
    if way != 0 {
        let n = go(cx, n, way, k, l)?;
        return done(day(n));
    }
    let (x, y) = (go(cx, n, -1, k, l)?, go(cx, n, 1, k, l)?);
    if n - x == y - n {
        cx.note(say!("{d} is as near", d = day(x)));
    }
    done(day(if n - x < y - n { x } else { y }))
}

// ---------- stretches of time by name ----------

/// `march 2027`, `2027`, `the third quarter of 2027`, `this month`: first and last day, or a text that needs to know today.
pub fn read_stretch(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace(',', " ");
    let low = low.strip_prefix("the ").unwrap_or(&low);
    if ["this", "next", "last"].iter().any(|w| low.strip_prefix(w).is_some_and(|r| matches!(r, " month" | " year" | " quarter" | " week"))) {
        return Some(Expr::str(low));
    }
    let pair = |a: i64, b: i64| Some(Expr::list(vec![day(a), day(b)]));
    let year = |t: &str| t.strip_prefix("the year ").or_else(|| t.strip_prefix("year ")).unwrap_or(t).parse::<i64>().ok().filter(|y| (1000..=9999).contains(y));
    if let Some(y) = year(low) {
        return pair(number(y, 1, 1), number(y, 12, 31));
    }
    let years = low.strip_prefix("between ").and_then(|t| t.split_once(" and ")).or_else(|| low.strip_prefix("from ").unwrap_or(low).split_once(" to "));
    if let Some((a, b)) = years.and_then(|(a, b)| Some((year(a)?, year(b)?))).filter(|(a, b)| a <= b) {
        return pair(number(a, 1, 1), number(b, 12, 31));
    }
    for (a, b) in [("between ", " and "), ("from ", " to "), ("from ", " until ")] {
        if let Some((x, y)) = low.strip_prefix(a).and_then(|t| t.split_once(b)) {
            let one = |t: &str| read_day(t).filter(|d| made_of(&d.args()[0]).is_some());
            let (x, y) = (one(x)?, one(y)?);
            return pair(get(&x).0, get(&y).0);
        }
    }
    let (head, y) = low.rsplit_once(' ')?;
    let (head, y) = (head.strip_suffix(" of").unwrap_or(head), year(y)?);
    if let Some(m) = month(head) {
        return pair(number(y, m, 1), number(y, m, days(y, m)));
    }
    const PARTS: [(&str, i64, i64); 10] = [("first quarter", 1, 3), ("second quarter", 4, 6), ("third quarter", 7, 9), ("fourth quarter", 10, 12), ("q1", 1, 3), ("q2", 4, 6), ("q3", 7, 9), ("q4", 10, 12), ("first half", 1, 6), ("second half", 7, 12)];
    let (_, a, b) = PARTS.iter().find(|p| p.0 == head)?;
    pair(number(y, *a, 1), number(y, *b, days(y, *b)))
}
pub fn is_stretch(e: &Expr) -> bool {
    matches!(e.as_str(), Some(t) if read_stretch(t).is_some()) || e.is_list() && matches!(e.args(), [a, b] if is_written(a) && is_written(b))
}
pub fn said_stretch(e: &Expr) -> String {
    if let Some(t) = e.as_str() {
        return t.into();
    }
    let [a, b] = e.args() else { return e.to_string() };
    let (x, y) = (get(a).0, get(b).0);
    let ([y0, m0, d0], [y1, m1, d1]) = (date(x), date(y));
    if y0 == y1 && d0 == 1 && d1 == days(y1, m1) {
        match (m0, m1) { (1, 12) => return y0.to_string(), _ if m0 == m1 => return format!("{} {y0}", MONTHS[m0 as usize - 1]), _ => {} }
    }
    format!("{d0} {} {y0} to {d1} {} {y1}", MONTHS[m0 as usize - 1], MONTHS[m1 as usize - 1])
}
fn stretch(cx: &mut Cx, e: &Expr) -> R<(i64, i64)> {
    let v = match e.as_str() { Some(t) => read_stretch(t), None => Some(e.clone()) };
    if let Some([a, b]) = v.as_ref().filter(|v| v.is_list()).map(|v| v.args()) {
        let one = |e: &Expr| get(&made_of(e).unwrap_or_else(|| e.clone())).0;
        let (a, b) = (one(a), one(b));
        return if b < a { cx.refuse(No::Input, "The second day lies before the first one") } else { Ok((a, b)) };
    }
    let (which, what) = e.as_str().unwrap_or("").split_once(' ').unwrap_or(("", ""));
    let now = cx.value(&today())?;
    let n = get(&now).0;
    let by = match which { "next" => 1, "last" => -1, _ => 0 };
    let [y, m, _] = date(n);
    let (a, b) = match what {
        "week" => { let a = n - weekday(n) + 7 * by; (a, a + 6) }
        "month" => { let a = months(number(y, m, 1), by); (a, months(a, 1) - 1) }
        "quarter" => { let a = months(number(y, (m - 1) / 3 * 3 + 1, 1), 3 * by); (a, months(a, 3) - 1) }
        _ => { let a = number((y + by).max(1), 1, 1); (a, months(a, 12) - 1) }
    };
    cx.note(say!("From {a} to {b}", a = day(a), b = day(b)));
    Ok((within(cx, a)?, within(cx, b)?))
}
pub fn days_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, (x, y)) = (kind(cx, &a[0])?, stretch(cx, &a[1])?);
    let l = free(cx, &a[2], k)?;
    let r = list(cx, x, y, k, l)?;
    if let Out::Done(v) = &r {
        cx.note(say!("There are {n} of them", n = v.len() as i64));
    }
    Ok(r)
}
pub fn how_many(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, (x, y)) = (kind(cx, &a[0])?, stretch(cx, &a[1])?);
    let l = free(cx, &a[2], k)?;
    let n = tally(cx, x, y, k, l)?;
    done(Expr::from(n))
}
/// `first`, `3rd`, `last`, `second to last`
pub fn read_which(t: &str) -> Option<Expr> {
    const WORDS: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    let t = fold(t.trim());
    let k = match t.as_str() {
        "last" | "final" => -1,
        "second last" | "second to last" | "last but one" | "penultimate" | "next to last" => -2,
        "third last" | "third to last" => -3,
        w => WORDS.iter().position(|x| *x == w).map(|k| k as i64 + 1).or_else(|| ["st", "nd", "rd", "th"].iter().find_map(|e| w.strip_suffix(e)).and_then(|n| n.parse().ok()).filter(|n| (1..=3_660_000).contains(n)))?,
    };
    Some(Expr::from(k))
}
pub fn said_which(e: &Expr) -> String {
    match e.as_i64() { Some(-1) => "last".into(), Some(-2) => "second to last".into(), Some(-3) => "third to last".into(), Some(n) => format!("{n}{}", match (n % 100, n % 10) { (11..=13, _) => "th", (_, 1) => "st", (_, 2) => "nd", (_, 3) => "rd", _ => "th" }), None => e.to_string() }
}
pub fn nth_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, (x, y)) = (kind(cx, &a[1])?, stretch(cx, &a[2])?);
    let l = free(cx, &a[3], k)?;
    let Some(which) = a[0].as_i64().filter(|n| *n != 0 && n.abs() < 4_000_000) else { return cx.refuse(No::Input, "Which one is 1 for the first, 2 for the second, and -1 for the last") };
    let all = tally(cx, x, y, k, l)?;
    if which.abs() > all {
        return cx.refuse(No::Undefined, say!("There are only {all} of them in this time", all));
    }
    let n = if which > 0 { go(cx, x - 1, which, k, l)? } else { go(cx, y + 1, which, k, l)? };
    done(day(n))
}
/// The years of so many that have 53 numbered weeks.
pub fn long_years(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(x), Some(y)) = (a[0].as_i64(), a[1].as_i64()) else { return cx.refuse(No::Input, "This needs two years") };
    if x < 1 || y > 9999 || y < x || y - x > 2000 {
        return cx.refuse(No::Input, "This needs two years from 1 to 9999, the earlier one first, at most 2000 apart");
    }
    cx.note("By ISO 8601: those that begin on a Thursday, and leap years that begin on a Wednesday");
    done(Expr::ints((x..=y).filter(|y| week(number(*y, 12, 28))[1] == 53).collect()))
}
pub fn fridays(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = stretch(cx, &a[0])?;
    let first = date(x);
    let n = (date(y)[0] - first[0]) * 12 + date(y)[1] - first[1];
    if n > 12_000 {
        return cx.refuse(No::Unsupported, "At most 1000 years are looked through here");
    }
    done(Expr::list((0..=n).map(|k| months(number(first[0], first[1], 1), k) + 12).filter(|d| (x..=y).contains(d) && weekday(*d) == 4).map(day).collect()))
}

// ---------- with the signs of arithmetic ----------

/// `-DateObject[...]`, which stands where one day is taken from another.
pub fn is_less(e: &Expr) -> bool {
    matches!(e.args_of("Times"), Some([m, d]) if m.as_i64() == Some(-1) && d.head_name() == Some("DateObject") && is_day(d))
}
pub fn minus(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([_, d]) = a[1].args_of("Times") else { return Ok(Out::Same) };
    date_difference(cx, &[d.clone(), a[0].clone(), Expr::sym("Automatic")])
}
fn before(a: &[Expr]) -> std::cmp::Ordering {
    let t = |e: &Expr| { let (n, s) = get(e); n * DAY + s.unwrap_or(0) };
    t(&a[0]).cmp(&t(&a[1]))
}
pub fn earlier(_: &mut Cx, a: &[Expr]) -> R {
    done(Expr::bool(before(a).is_lt()))
}
pub fn later(_: &mut Cx, a: &[Expr]) -> R {
    done(Expr::bool(before(a).is_gt()))
}
pub fn not_later(_: &mut Cx, a: &[Expr]) -> R {
    done(Expr::bool(before(a).is_le()))
}
pub fn not_earlier(_: &mut Cx, a: &[Expr]) -> R {
    done(Expr::bool(before(a).is_ge()))
}
