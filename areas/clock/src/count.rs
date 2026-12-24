//! Points in time, the distances between them, and times of day.
use crate::day::*;
use crate::feast;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn quantity(n: Rat, unit: &str) -> Expr {
    Expr::call("Quantity", vec![Expr::rat(n), Expr::str(unit)])
}
fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
/// Seconds as hours, or as minutes where hours have no end behind the point; the note says it in both.
pub fn hours(cx: &mut Cx, s: i64) -> Expr {
    cx.note(say!("That is {t}", t = crate::zone::length(s)));
    if s % 36 == 0 { quantity(Rat::frac(s, 3600), "h") } else { quantity(Rat::frac(s, 60), "min") }
}
/// A length of time in whole seconds.
fn seconds(cx: &mut Cx, q: &Expr) -> R<i64> {
    let v = cx.value(&Expr::call("ConvertTo", vec![q.clone(), Expr::str("s")]))?;
    let n = v.args_of("Quantity").and_then(|a| a[0].as_rat().or_else(|| a[0].as_real().filter(|x| x.abs() < 1e15).and_then(|x| Some(Rat::from_f64(x)?)))).filter(|r| r.to_f64().abs() < 1e15);
    match n { Some(r) => Ok(r.to_f64().round() as i64), None => cx.refuse(No::Input, "This needs a length of time as a number, such as 90 minutes, and less than some million years") }
}

pub fn date_list(_: &mut Cx, a: &[Expr]) -> R {
    let (n, s) = get(&a[0]);
    let s = s.unwrap_or(0);
    done(Expr::ints([&date(n)[..], &[s / 3600, s / 60 % 60, s % 60]].concat()))
}
pub fn date_range(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, to) = (get(&a[0]).0, get(&a[1]).0);
    // Days, or months
    let (days, by) = match (&a[2], a[2].as_str().map(fold).as_deref()) {
        (e, None) if e.as_i64().is_some() => (e.as_i64().unwrap_or(0), 0),
        (e, None) if e.args_of("Quantity").is_some() => {
            let s = seconds(cx, e)?;
            (if s % DAY == 0 { s / DAY } else { 0 }, 0)
        }
        (_, Some("day")) => (1, 0),
        (_, Some("week")) => (7, 0),
        (_, Some("month")) => (0, 1),
        (_, Some("quarter")) => (0, 3),
        (_, Some("year")) => (0, 12),
        _ => (0, 0),
    };
    if days == 0 && by == 0 || days.abs() > 4_000_000 {
        return cx.refuse(No::Input, "The step is a number of whole days that is not 0, or \"Week\", \"Month\", \"Quarter\" or \"Year\"");
    }
    let step = if by > 0 { by * 28 } else { days };
    let many = (to - from) / step;
    if many > 5000 {
        return cx.refuse(No::Unsupported, "These are more than 5000 days. Take a longer step");
    }
    cx.spend(100 * many.max(0) as u64)?;
    let at = |k: i64| if by > 0 { months(from, by * k) } else { from + days * k };
    done(Expr::list((0..).map(at).take_while(|n| if step > 0 { *n <= to } else { *n >= to }).map(day).collect()))
}
pub fn next_date(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(200_000)?;
    let (what, after) = (a[0].as_str().unwrap_or(""), get(&a[1]).0);
    let low = fold(what);
    if let Some(w) = WEEKDAYS.iter().position(|w| w.to_lowercase() == low) {
        let n = within(cx, feast::from(after + 1, w as i64))?;
        cx.note(say!("The first {w} after {d}. Some people mean the one a week later", w = WEEKDAYS[w], d = a[1]));
        return done(day(n));
    }
    if matches!(low.as_str(), "friday the 13th" | "friday the thirteenth" | "friday 13th") {
        let n = (after + 1..).find(|n| weekday(*n) == 4 && date(*n)[2] == 13).unwrap_or(after);
        return done(day(within(cx, n)?));
    }
    if matches!(low.as_str(), "weekday" | "working day" | "business day") {
        cx.note("Holidays are not looked at");
        let n = (after + 1..).find(|n| weekday(*n) < 5).unwrap_or(after);
        return done(day(within(cx, n)?));
    }
    let Some(f) = feast::find(what) else {
        return cx.refuse(No::Input, if feast::LOCAL.contains(&low.as_str()) { say!("The day of {what} is set by local calendars, and there is no table of it here", what) } else { say!("I know no day called {what}. A day of the week or a holiday can stand here", what) });
    };
    let y = date(after)[0];
    let Some(n) = (y..=(y + 9).min(9999)).flat_map(|y| f.days(y)).filter(|n| *n >= after).min() else {
        return cx.refuse(No::Unsupported, say!("There is no table for {what} in these years", what = f.1));
    };
    crate::almanac::told(cx, f);
    let left = n - after;
    cx.note(match left { 0 => "That is the same day".into(), 1 => "One day from then".into(), _ => say!("{left} days from {d}", left, d = a[1]) });
    done(day(within(cx, n)?))
}
pub fn days_until(cx: &mut Cx, a: &[Expr]) -> R {
    let from = get(&a[1]).0;
    let Out::Done(next) = next_date(cx, a)? else { return Ok(Out::Same) };
    cx.note(say!("The next one is on {n}", n = next));
    done(quantity(Rat::from(get(&next).0 - from), "days"))
}
/// `Sunday`, `sun`
pub fn read_weekday(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    WEEKDAYS.iter().find(|w| w.to_lowercase() == t || t.len() == 3 && w.to_lowercase().starts_with(&t)).map(|w| Expr::str(*w))
}
/// 0 for Monday.
fn the_weekday(e: &Expr) -> Option<i64> {
    WEEKDAYS.iter().position(|w| e.as_str() == Some(w)).map(|k| k as i64)
}
pub fn is_weekday(e: &Expr) -> bool {
    the_weekday(e).is_some()
}
pub fn weekday_before(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, n) = (the_weekday(&a[0]).unwrap_or(0), get(&a[1]).0);
    done(day(feast::from(within(cx, n - 7)?, w)))
}
pub fn nth_weekday(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(k), Some(w), Some(m), y) = (a[0].as_i64().filter(|k| *k == -1 || (1..=5).contains(k)), the_weekday(&a[1]), a[2].as_i64().filter(|m| (1..=12).contains(m)), year(cx, &a[3])?) else { return cx.refuse(No::Input, "Which one goes from 1 to 5, or is -1 for the last, and the month goes from 1 to 12") };
    let n = feast::nth(y, m, w, k);
    if date(n)[1] != m {
        return cx.refuse(No::Undefined, say!("{m} {y} has only four {w}s", m = MONTHS[m as usize - 1], y, w = WEEKDAYS[w as usize]));
    }
    done(day(n))
}
pub fn friday_before(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = (0..get(&a[0]).0).rev().find(|n| weekday(*n) == 4 && date(*n)[2] == 13) else { return cx.refuse(No::Unsupported, "This leads before the year 1") };
    done(day(n))
}
pub fn day_of_year(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(&a[0]).0;
    let y = date(n)[0];
    let (k, all) = (n - number(y, 1, 1) + 1, 365 + crate::day::leap(y) as i64);
    cx.note(match all - k { 0 => say!("The last day of {y}", y), 1 => say!("One day of {y} is left after it", y), left => say!("{left} days of {y} are left after it", left, y) });
    done(Expr::from(k))
}
pub fn weeks_in_year(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    let first = number(y, 1, 4) - weekday(number(y, 1, 4));
    let numbered = if crate::day::week(first + 364)[0] == y { 53i64 } else { 52 };
    let rest = 1 + crate::day::leap(y) as i64;
    done(Expr::list(vec![rule("numbered weeks (ISO 8601)", Expr::from(numbered)), rule("its length", Expr::str(format!("52 weeks and {rest} day{}", if rest == 1 { "" } else { "s" })))]))
}
/// What the clock of the program shows, or one part of it.
pub fn current(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, s) = get(&a[1]);
    let ([y, m, d], s) = (date(n), s.unwrap_or(0));
    done(match fold(a[0].as_str().unwrap_or("")).as_str() {
        "now" => return Ok(Out::Done(a[1].clone())),
        "day" | "date" | "today" => day(n),
        "year" => Expr::from(y),
        "month" => Expr::ints(vec![y, m]),
        "week" => day(n - weekday(n)),
        "weekday" => Expr::str(WEEKDAYS[weekday(n) as usize]),
        "hour" => Expr::ints(vec![y, m, d, s / 3600]),
        "minute" => Expr::ints(vec![y, m, d, s / 3600, s / 60 % 60]),
        _ => return cx.refuse(No::Input, "This is one of \"Now\", \"Day\", \"Week\", \"Month\", \"Year\", \"Weekday\", \"Hour\" and \"Minute\""),
    })
}
/// Seconds since day 0, taking a day without a time as its beginning.
fn instant(cx: &mut Cx, e: &Expr) -> i64 {
    let (n, s) = get(e);
    if s.is_none() {
        cx.note("At the beginning of the day, midnight in universal time (UTC)");
    } else {
        cx.note("The time is taken as universal time (UTC)");
    }
    n * DAY + s.unwrap_or(0)
}
pub fn unix_time(cx: &mut Cx, a: &[Expr]) -> R {
    done(Expr::from(instant(cx, &a[0]) - number(1970, 1, 1) * DAY))
}
pub fn absolute_time(cx: &mut Cx, a: &[Expr]) -> R {
    done(Expr::from(instant(cx, &a[0]) - number(1900, 1, 1) * DAY))
}
pub fn from_unix(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_i64().and_then(|t| t.checked_add(number(1970, 1, 1) * DAY)).filter(|t| (0..number(10000, 1, 1) * DAY).contains(t));
    match t {
        Some(t) => { cx.note("In universal time (UTC)"); done(moment(t)) }
        None => cx.refuse(No::Unsupported, "This leads out of the years 1 to 9999. If the number has 13 digits it counts milliseconds: leave out the last three"),
    }
}
pub fn excel_date(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_rat().map(|r| r.to_f64()).or(a[0].as_real()).filter(|x| (1.0..2_958_466.0).contains(x));
    let Some(t) = t else { return cx.refuse(No::Input, "A spreadsheet counts days from 1, which is 1 January 1900, to 2958465, which is the end of the year 9999") };
    let (n, s) = (t.floor() as i64, ((t - t.floor()) * 86400.0).round() as i64);
    if n == 60 {
        return cx.refuse(No::Undefined, "60 is 29 February 1900 in Excel, a day that never was: the year 1900 had no leap day");
    }
    cx.note("Excel for Windows and other spreadsheets count this way. Old files of Excel for the Mac count from 1904 and are 1462 days behind");
    let n = number(1899, 12, 30) + n + (n < 60) as i64;
    done(if s == 0 { day(n) } else { moment(n * DAY + s) })
}
pub fn julian_date(cx: &mut Cx, a: &[Expr]) -> R {
    let t = instant(cx, &a[0]);
    done(Expr::rat(&Rat::frac(t, DAY) + &Rat::frac(3_442_851, 2)))
}
/// The days from which clocks were one second further behind: IERS Bulletin C, up to number 72.
const LEAPS: [(i64, i64); 28] = [(1972, 1), (1972, 7), (1973, 1), (1974, 1), (1975, 1), (1976, 1), (1977, 1), (1978, 1), (1979, 1), (1980, 1), (1981, 7), (1982, 7), (1983, 7), (1985, 7), (1988, 1), (1990, 1), (1991, 1), (1992, 7), (1993, 7), (1994, 7), (1996, 1), (1997, 7), (1999, 1), (2006, 1), (2009, 1), (2012, 7), (2015, 7), (2017, 1)];
pub fn leap_seconds(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(&a[0]).0;
    if n < number(1972, 1, 1) || n >= number(2027, 7, 1) {
        return cx.refuse(No::Unsupported, "Leap seconds began in 1972, and they are announced only half a year ahead: this list ends in June 2027");
    }
    source(cx, "IERS Bulletin C 72", "when leap seconds were put in");
    cx.note("Atomic time less universal time (TAI - UTC). Ten of these seconds were there at the start in 1972, the others are leap seconds since");
    done(Expr::from(9 + LEAPS.iter().filter(|(y, m)| number(*y, *m, 1) <= n).count() as i64))
}

// ---------- distances ----------

/// The country of an option, if one is named.
fn land(cx: &mut Cx, e: &Expr) -> R<Option<&'static feast::Land>> {
    let t = e.as_str().unwrap_or("");
    if t == "None" {
        cx.note("Only Saturdays and Sundays are left out, no holidays. Name a country to leave out its holidays too");
        return Ok(None);
    }
    let l = crate::almanac::land(cx, t)?;
    cx.note(say!("Saturdays, Sundays and the public holidays of {l} are left out", l = l.name));
    crate::day::source(cx, l.law, "which days are holidays");
    Ok(Some(l))
}
/// Working days from `a` to `b`, both counted. The years have been looked at.
fn between(cx: &mut Cx, a: i64, b: i64, land: Option<&feast::Land>) -> R<i64> {
    // Working days before day n
    let f = |n: i64| n.div_euclid(7) * 5 + n.rem_euclid(7).min(5);
    let all = f(b + 1) - f(a);
    let Some(l) = land.filter(|_| b >= a) else { return Ok(all) };
    let mut free: Vec<i64> = vec![];
    for y in date(a)[0]..=date(b)[0] {
        crate::almanac::covered(cx, y)?;
        free.extend(l.year(y).iter().map(|d| d.2).filter(|n| (a..=b).contains(n) && weekday(*n) < 5));
    }
    free.sort_unstable();
    free.dedup();
    Ok(all - free.len() as i64)
}
pub fn working_days(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (get(&a[0]).0, get(&a[1]).0);
    if y < x {
        return cx.refuse(No::Input, "The second day lies before the first one");
    }
    let l = land(cx, &a[2])?;
    let n = between(cx, x, y, l)?;
    let last = between(cx, y, y, l)?;
    cx.note(say!("The first and the last day are both counted, if they are working days. Without the last day it is {n}", n = n - last));
    done(Expr::from(n))
}
pub fn add_working_days(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut n, many) = (get(&a[0]).0, a[1].as_i64().filter(|n| n.abs() <= 20_000));
    let Some(many) = many else { return cx.refuse(No::Unsupported, "At most 20000 working days can be counted off here") };
    cx.spend(200 * many.unsigned_abs())?;
    let l = land(cx, &a[2])?;
    let (mut left, mut year, mut free) = (many.abs(), 0, vec![]);
    while left > 0 {
        n = within(cx, n + many.signum())?;
        if let Some(l) = l.filter(|_| date(n)[0] != year) {
            year = date(n)[0];
            crate::almanac::covered(cx, year)?;
            cx.spend(20_000)?;
            free = l.year(year).iter().map(|d| d.2).collect::<Vec<_>>();
        }
        left -= (weekday(n) < 5 && !free.contains(&n)) as i64;
    }
    cx.note("The first day itself is not counted");
    done(day(n))
}
pub fn age_on(cx: &mut Cx, a: &[Expr]) -> R {
    let (born, on) = (get(&a[0]).0, get(&a[1]).0);
    if on < born {
        return cx.refuse(No::Input, "This day lies before the birth");
    }
    let [mut y, mut m, mut d] = span(born, on);
    let [this, month, last] = date(on);
    if date(born)[1..] == [2, 29] {
        cx.note("Born on 29 February: in years without this day the birthday is counted on 1 March, as the laws of England and Germany do. Some others, such as that of New Zealand, take 28 February");
        // The end of a year of life is the end of the day before the birthday
        if !leap(this) && m == 0 {
            if (month, last) == (2, 28) { (y, m, d) = (y - 1, 11, 30) } else { d -= 1 }
        }
    }
    done(Expr::list([("years", y), ("months", m), ("days", d), ("days in all", on - born)].map(|(n, v)| rule(n, Expr::from(v))).to_vec()))
}
pub fn round_birthdays(cx: &mut Cx, a: &[Expr]) -> R {
    let born = get(&a[0]).0;
    let billion = |k: i64| born + k * 1_000_000_000 / DAY;
    let mut v = vec![("1000 weeks", born + 7000), ("10000 days", born + 10_000), ("one billion seconds", billion(1)), ("2000 weeks", born + 14_000), ("15000 days", born + 15_000), ("20000 days", born + 20_000), ("3000 weeks", born + 21_000), ("two billion seconds", billion(2)), ("25000 days", born + 25_000), ("4000 weeks", born + 28_000), ("30000 days", born + 30_000)];
    v.sort_by_key(|x| x.1);
    within(cx, born + 30_000)?;
    cx.note("The day of the birth counts from midnight; a billion seconds are about 31 years and 8 months");
    done(Expr::list(v.into_iter().map(|(n, d)| rule(n, day(d))).collect()))
}
pub fn same_weekday(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(&a[0]).0;
    let [y, m, d] = date(n);
    let v: Vec<i64> = (y + 1..=(y + 100).min(9999)).filter(|z| d <= days(*z, m) && weekday(number(*z, m, d)) == weekday(n)).take(8).collect();
    cx.note(say!("Years in which the {d} {m} is a {w}", d, m = MONTHS[m as usize - 1], w = WEEKDAYS[weekday(n) as usize]));
    done(Expr::ints(v))
}

// ---------- times of day ----------

pub fn clock_add(cx: &mut Cx, a: &[Expr]) -> R {
    let t = clock(&a[0]) + seconds(cx, &a[1])?;
    match t.div_euclid(DAY) { 0 => {}, 1 => cx.note("That is on the next day"), k => cx.note(say!("That is {k} days later", k)) }
    done(time(t))
}
pub fn clock_difference(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, to, pause) = (clock(&a[0]), clock(&a[1]), seconds(cx, &a[2])?);
    let s = (to - from).rem_euclid(DAY);
    if to < from {
        cx.note(say!("The end is taken to be on the next day, at {t}{more}", t = said(to), more = if to < DAY / 2 && to + DAY / 2 > from { format!(". If it is in the afternoon, write {}", said(to + DAY / 2)) } else { String::new() }));
        cx.note(say!("On one and the same day the two times are {d} apart", d = crate::zone::length(from - to)));
    }
    if pause > s {
        return cx.refuse(No::Input, "The break is longer than the whole time");
    }
    done(hours(cx, s - pause))
}
/// 25/3 is no decimal: what does not end is rounded to four places.
fn places(cx: &mut Cx, h: Rat) -> R {
    let r = (h.to_f64() * 1e4).round() as i64;
    if &h * &Rat::from(10_000) != Rat::from(r) {
        cx.note("Rounded to four places");
    }
    done(Expr::rat(Rat::frac(r, 10_000)))
}
pub fn decimal_time(cx: &mut Cx, a: &[Expr]) -> R {
    places(cx, Rat::frac(clock(&a[0]), 3600))
}
pub fn decimal_hours(cx: &mut Cx, a: &[Expr]) -> R {
    let s = seconds(cx, &a[0])?;
    places(cx, Rat::frac(s, 3600))
}
pub fn hours_minutes(cx: &mut Cx, a: &[Expr]) -> R {
    let s = seconds(cx, &a[0])?;
    done(Expr::str(crate::zone::length(s)))
}
pub fn twelve(_: &mut Cx, a: &[Expr]) -> R {
    done(Expr::str(said(clock(&a[0]))))
}
pub fn twenty_four(_: &mut Cx, a: &[Expr]) -> R {
    done(Expr::str(plain(clock(&a[0]))))
}
/// `9:00-12:30, 13:15-17:45`
pub fn read_shifts(t: &str) -> Option<Expr> {
    let one = |t: &str| {
        let (a, b) = [" to ", "-", "\u{2013}"].iter().find_map(|s| t.split_once(s))?;
        Some(Expr::list(vec![read_time(a)?, read_time(b)?]))
    };
    t.split([',', ';']).flat_map(|t| t.split(" and ")).map(str::trim).filter(|t| !t.is_empty()).map(one).collect::<Option<Vec<_>>>().filter(|v| !v.is_empty()).map(Expr::list)
}
pub fn is_shifts(e: &Expr) -> bool {
    let time = |e: &Expr| e.head_name() == Some("TimeObject") && is_time(e);
    e.is_list() && !e.is_empty() && e.args().len() == e.len() && e.args().iter().all(|p| p.is_list() && matches!(p.args(), [a, b] if time(a) && time(b)))
}
pub fn work_time(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v: Vec<(i64, i64)> = vec![];
    for p in a[0].args() {
        let (from, to) = (clock(&p.args()[0]), clock(&p.args()[1]));
        let to = if to <= from { cx.note(say!("{a} to {b} is taken to go over midnight", a = said(from), b = said(to))); to + DAY } else { to };
        v.push((from, to));
    }
    let sum = v.iter().map(|x| x.1 - x.0).sum();
    v.sort_unstable();
    if v.windows(2).any(|w| w[1].0 < w[0].1) {
        cx.note("Two of these times overlap, unless they are on different days; every one is counted in full");
    }
    done(hours(cx, sum))
}
pub fn clock_hands(cx: &mut Cx, a: &[Expr]) -> R {
    let s = clock(&a[0]) % (DAY / 2);
    // The minute hand makes 6 degrees a minute, the hour hand half a degree
    let x = Rat::frac(s % 3600, 10);
    let y = Rat::frac(s, 120);
    let d = if x > y { &x - &y } else { &y - &x };
    let d = if d > Rat::from(180) { &Rat::from(360) - &d } else { d };
    cx.note("The smaller of the two angles. The hour hand moves on between the hours, half a degree every minute");
    done(quantity(d, "deg"))
}
/// Whole days of a step, which is a number of days or a length of time.
pub fn date_plus(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, s) = get(&a[0]);
    let by = match a[1].as_i64() {
        Some(k) => k.checked_mul(DAY),
        None if a[1].args_of("Quantity").is_some() => Some(seconds(cx, &a[1])?),
        None => None,
    };
    let Some(by) = by.filter(|b| b.abs() < 1 << 50) else { return cx.refuse(No::Input, "Add a whole number of days, or a length of time such as 3 weeks") };
    let t = n * DAY + s.unwrap_or(0) + by;
    within(cx, t.div_euclid(DAY))?;
    done(if s.is_none() && by % DAY == 0 { day(t / DAY) } else { moment(t) })
}
pub fn date_difference(_: &mut Cx, a: &[Expr]) -> R {
    let t = |e: &Expr| { let (n, s) = get(e); n * DAY + s.unwrap_or(0) };
    done(quantity(Rat::frac(t(&a[1]) - t(&a[0]), DAY), "d"))
}
pub fn day_name(_: &mut Cx, a: &[Expr]) -> R {
    done(Expr::str(WEEKDAYS[weekday(get(&a[0]).0) as usize]))
}
