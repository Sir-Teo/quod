//! Days and times of day: counting, and reading them as people type them. What can be read in two ways, or is no day, becomes
//! `DateObject["03/04/2026"]`, which `DateObject` refuses with the reason.
use crate::feast;
use quod_area::{fold, say, Cx, Entry, No, Out, Say, R};
use quod_expr::Expr;

pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
pub const DAY: i64 = 86400;
/// The last day of the year 9999.
const LAST: i64 = 3_652_058;
pub fn leap(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}
pub fn days(y: i64, m: i64) -> i64 {
    match m { 2 => 28 + leap(y) as i64, 4 | 6 | 9 | 11 => 30, _ => 31 }
}
/// Days since the first of January of the year 1, which is day 0 and a Monday, in the calendar of today.
pub fn number(y: i64, m: i64, d: i64) -> i64 {
    // Years begin in March here, so that the leap day comes last
    let y = y - (m < 3) as i64;
    let (era, of) = (y.div_euclid(400), y.rem_euclid(400));
    era * 146_097 + of * 365 + of / 4 - of / 100 + (153 * ((m + 9) % 12) + 2) / 5 + d - 1 - 306
}
pub fn date(n: i64) -> [i64; 3] {
    let (era, day) = ((n + 306).div_euclid(146_097), (n + 306).rem_euclid(146_097));
    let of = (day - day / 1460 + day / 36524 - day / 146_096) / 365;
    let day = day - (365 * of + of / 4 - of / 100);
    let k = (5 * day + 2) / 153;
    let m = if k < 10 { k + 3 } else { k - 9 };
    [of + era * 400 + (m < 3) as i64, m, day - (153 * k + 2) / 5 + 1]
}
/// 0 for Monday to 6 for Sunday.
pub fn weekday(n: i64) -> i64 {
    n.rem_euclid(7)
}
/// Year and number of the week by ISO 8601: it belongs to the year in which its Thursday lies.
pub fn week(n: i64) -> [i64; 2] {
    let thursday = n - weekday(n) + 3;
    let y = date(thursday)[0];
    [y, (thursday - number(y, 1, 1)) / 7 + 1]
}
/// The same day so many months later, or the last of the month if it has no such day.
pub fn months(n: i64, k: i64) -> i64 {
    let [y, m, d] = date(n);
    let (y, m) = ((y * 12 + m - 1 + k).div_euclid(12), (m - 1 + k).rem_euclid(12) + 1);
    number(y, m, d.min(days(y, m)))
}
/// Full years, months and days from one day to a later one.
pub fn span(a: i64, b: i64) -> [i64; 3] {
    let ([y, m, _], [z, n, _]) = (date(a), date(b));
    let k = (z - y) * 12 + n - m;
    let k = k - (months(a, k) > b) as i64;
    [k / 12, k % 12, b - months(a, k)]
}

// ---------- as values ----------

fn numbers(e: &Expr) -> Option<Vec<i64>> {
    let [v, ..] = e.args() else { return None };
    if v.is_list() { (0..v.len()).map(|k| v.at(k)?.as_i64()).collect() } else { None }
}
fn is_date(v: &[i64]) -> bool {
    matches!(v, [y, m, d, clock @ ..] if (1..=9999).contains(y) && (1..=12).contains(m) && (1..=days(*y, *m)).contains(d) && (clock.is_empty() || is_clock(clock)))
}
fn is_clock(v: &[i64]) -> bool {
    matches!(v, [h, m, s] if (0..24).contains(h) && (0..60).contains(m) && (0..60).contains(s))
}
/// By the calendar in force today, as far back as it is carried.
pub fn is_day(e: &Expr) -> bool {
    e.args().len() == 1 && numbers(e).is_some_and(|v| is_date(&v)) || matches!(e.args(), [t] if t.as_str().is_some())
}
/// Where the clock hangs that shows this moment: `DateObject[{2027, 7, 5, 10, 0, 0}, TimeZone -> "Europe/Paris"]`.
pub fn zone(e: &Expr) -> Option<&str> {
    let [_, r] = e.args_of("DateObject")? else { return None };
    r.args_of("Rule").filter(|r| r[0].is_sym("TimeZone"))?[1].as_str()
}
/// A day as it is written in calls: a `DateObject`, {2027, 5, 4}, {2027, 5} for the first of May, {2027}, or a text that is one
/// day and no other.
pub fn is_written(e: &Expr) -> bool {
    e.head_name() == Some("DateObject") && is_day(e) || made_of(e).is_some()
}
/// The same, or a moment on the clocks of a place.
pub fn is_moment(e: &Expr) -> bool {
    is_written(e) || zone(e).is_some() && numbers(e).is_some_and(|v| v.len() == 6 && is_date(&v))
}
/// The `DateObject` that a list or a text stands for.
pub fn made_of(e: &Expr) -> Option<Expr> {
    if let Some(t) = e.as_str() {
        return read_day(t).filter(|d| numbers(d).is_some());
    }
    if !e.is_list() || !matches!(e.len(), 1 | 2 | 3 | 5 | 6) {
        return None;
    }
    let mut v = (0..e.len()).map(|k| e.at(k)?.as_i64()).collect::<Option<Vec<_>>>()?;
    match v.len() { 1 => v.extend([1, 1]), 2 => v.push(1), 5 => v.push(0), _ => {} }
    is_date(&v).then(|| made("DateObject", v))
}
pub fn is_time(e: &Expr) -> bool {
    numbers(e).is_some_and(|v| is_clock(&v))
}
/// The day of a `DateObject`, and the seconds since midnight if it has a time.
pub fn get(e: &Expr) -> (i64, Option<i64>) {
    match numbers(e).as_deref() {
        Some([y, m, d]) => (number(*y, *m, *d), None),
        Some([y, m, d, h, min, s]) => (number(*y, *m, *d), Some(h * 3600 + min * 60 + s)),
        _ => (0, None),
    }
}
/// Seconds since midnight of a `TimeObject`.
pub fn clock(e: &Expr) -> i64 {
    numbers(e).map_or(0, |v| v.iter().fold(0, |s, x| s * 60 + x))
}
pub fn day(n: i64) -> Expr {
    Expr::call("DateObject", vec![Expr::ints(date(n).to_vec())])
}
/// A moment from seconds since the beginning of day 0.
pub fn moment(t: i64) -> Expr {
    let s = t.rem_euclid(DAY);
    Expr::call("DateObject", vec![Expr::ints([&date(t.div_euclid(DAY))[..], &[s / 3600, s / 60 % 60, s % 60]].concat())])
}
pub fn time(s: i64) -> Expr {
    let s = s.rem_euclid(DAY);
    Expr::call("TimeObject", vec![Expr::ints(vec![s / 3600, s / 60 % 60, s % 60])])
}
/// A moment on the clocks of a place, or without one.
pub fn moment_in(t: i64, zone: Option<&str>) -> Expr {
    let e = moment(t);
    match zone { None => e, Some(z) => Expr::call("DateObject", vec![e.args()[0].clone(), Expr::call("Rule", vec![Expr::sym("TimeZone"), Expr::str(z)])]) }
}
/// A result that has to lie in the years that can be written.
pub fn within(cx: &Cx, n: i64) -> R<i64> {
    if (0..=LAST).contains(&n) { Ok(n) } else { cx.refuse(No::Unsupported, "This leads out of the years 1 to 9999, which is as far as dates go here") }
}
/// What says so: the law of a country, a bulletin.
pub fn source(cx: &mut Cx, name: &str, claim: &str) {
    cx.source(std::sync::Arc::new(quod_expr::Source::new(name, claim)));
}
/// The day on which somebody asks.
pub fn today() -> Expr {
    Expr::call("DateObject", vec![Expr::str("Today")])
}
pub fn year(cx: &Cx, e: &Expr) -> R<i64> {
    let y = if e.head_name() == Some("DateObject") { numbers(e).map(|v| v[0]) } else { e.as_i64() };
    match y.filter(|y| (1..=9999).contains(y)) { Some(y) => Ok(y), None => cx.refuse(No::Input, "Dates go from the year 1 to the year 9999 here") }
}
/// `3:00 pm`, and noon and midnight by name: nobody is sure what 12 pm is.
pub fn said(s: i64) -> String {
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    let half = match (h, m, s) { (0, 0, 0) => "midnight", (12, 0, 0) => "noon", (0..=11, ..) => "am", _ => "pm" };
    format!("{}:{m:02}{} {half}", (h + 11) % 12 + 1, if s > 0 { format!(":{s:02}") } else { String::new() })
}
/// `15:00`
pub fn plain(s: i64) -> String {
    format!("{:02}:{:02}{}", s / 3600, s / 60 % 60, if s % 60 > 0 { format!(":{:02}", s % 60) } else { String::new() })
}
pub fn short_day(e: &Expr) -> String {
    if let Some(t) = e.args().first().and_then(Expr::as_str) {
        return t.to_lowercase();
    }
    let (n, s) = get(e);
    let [y, m, d] = date(n);
    format!("{}, {d} {} {y}{}", WEEKDAYS[weekday(n) as usize], MONTHS[m as usize - 1], s.map_or(String::new(), |s| format!(", {}", said(s)))) + &zone(e).map_or(String::new(), |z| format!(", in {}", z.rsplit('/').next().unwrap_or(z).replace('_', " ")))
}
pub fn short_time(e: &Expr) -> String {
    said(clock(e))
}

// ---------- as they are typed ----------

fn made(head: &str, v: Vec<i64>) -> Expr {
    Expr::call(head, vec![Expr::ints(v)])
}
fn whole(t: &str) -> Option<i64> {
    if t.is_empty() || t.len() > 4 || !t.bytes().all(|b| b.is_ascii_digit()) { None } else { t.parse().ok() }
}
/// `march`, `mar`, `sept`
pub fn month(t: &str) -> Option<i64> {
    let t = t.strip_suffix('.').unwrap_or(t);
    MONTHS.iter().position(|m| m.eq_ignore_ascii_case(t) || t.len() == 3 && m.to_lowercase().starts_with(t) || t == "sept" && *m == "September").map(|k| k as i64 + 1)
}
/// What a text of the form of a date says: year, month, day, and `Err` for one that is no day or that has two readings.
enum Typed {
    Day([i64; 3]),
    Odd,
}
fn parts(t: &str) -> Option<Typed> {
    use Typed::*;
    let of = |y: i64, m: i64, d: i64| if is_date(&[y, m, d]) { Day([y, m, d]) } else { Odd };
    let cut = |c: char| -> Option<[&str; 3]> { t.split(c).collect::<Vec<_>>().try_into().ok() };
    if let Some([a, b, c]) = cut('-').or_else(|| cut('/')).or_else(|| cut('.')) {
        let (x, y, z) = (whole(a)?, whole(b)?, whole(c)?);
        return match (a.len(), c.len()) {
            (4, 1..=2) => Some(of(x, y, z)),
            // Points are written where the day comes first. With other signs it is the day first or the month first
            (1..=2, 4) if t.contains('.') || x > 12 || x == y => Some(of(z, y, x)),
            (1..=2, 4) if y > 12 => Some(of(z, x, y)),
            (1..=2, 4) => Some(Odd),
            _ => None,
        };
    }
    let mut v: Vec<&str> = t.split_whitespace().filter(|w| *w != "of" && *w != "the").collect();
    // "Thursday 24 December 2026": a wrong weekday is a sign that something is mistaken
    let named = WEEKDAYS.iter().position(|w| v.first().is_some_and(|x| w.eq_ignore_ascii_case(x) || x.len() == 3 && w.to_lowercase().starts_with(x)));
    if named.is_some() {
        v.remove(0);
    }
    let nth = |t: &str| whole(["st", "nd", "rd", "th"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(t)).filter(|d| *d < 100);
    let (a, b, y) = match v[..] {
        [a, b] => (a, b, None),
        [a, b, y] if y.len() == 4 => (a, b, Some(whole(y)?)),
        _ => return None,
    };
    let (m, d) = month(a).zip(nth(b)).or(month(b).zip(nth(a)))?;
    let Some(y) = y else { return Some(Odd) };
    Some(match of(y, m, d) { Day([y, m, d]) if named.is_some_and(|w| w as i64 != weekday(number(y, m, d))) => Odd, x => x })
}
pub fn read_day(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace(',', " ");
    let low = low.strip_prefix("on ").unwrap_or(&low).trim();
    if let Some(n) = ["Today", "Tomorrow", "Yesterday", "Now"].iter().find(|n| n.eq_ignore_ascii_case(low)) {
        return Some(Expr::call("DateObject", vec![Expr::str(*n)]));
    }
    // "3 March 2026 at 3 pm", "2026-03-03 15:00", "2026-03-03T15:00"
    let (head, tail) = match low.split_once(" at ") {
        Some((a, b)) => (a, Some(read_time(b)?)),
        None => {
            let cuts = low.match_indices([' ', 't']).filter(|(k, _)| low[..*k].len() >= 8 && low[*k + 1..].contains([':', 'm']));
            cuts.filter_map(|(k, _)| Some((&low[..k], Some(read_time(&low[k + 1..])?)))).next().unwrap_or((low, None))
        }
    };
    let day = match parts(head) {
        Some(Typed::Day(d)) => d,
        Some(Typed::Odd) => return Some(Expr::call("DateObject", vec![Expr::str(t.trim())])),
        // "15 Nisan 5787", in a calendar of its own: what day that is, `DateObject` says with a note
        None if tail.is_none() && crate::other::is(head) => return Some(Expr::call("DateObject", vec![Expr::str(t.trim())])),
        None => {
            // "christmas 2026"
            let (name, y) = head.rsplit_once(' ')?;
            date(feast::named(name, whole(y).filter(|k| y.len() == 4 && *k > 0)?)?)
        }
    };
    let time = tail.as_ref().map(numbers).unwrap_or_default().unwrap_or_default();
    Some(made("DateObject", [&day[..], &time].concat()))
}
pub fn read_time(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace("a.m.", "am").replace("p.m.", "pm").replace("a.m", "am").replace("p.m", "pm");
    let made = |v: Vec<i64>| Some(made("TimeObject", v)).filter(is_time);
    match t.as_str() { "noon" | "midday" | "12 noon" | "12:00 noon" => return made(vec![12, 0, 0]), "midnight" | "0 h" | "0h" | "12 midnight" | "12:00 midnight" => return made(vec![0, 0, 0]), _ => {} }
    const WORDS: [&str; 12] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    let (body, half) = match (t.strip_suffix("am"), t.strip_suffix("pm")) { (Some(b), _) => (b, Some(0)), (_, Some(b)) => (b, Some(12)), _ => (&t[..], None) };
    let body = body.trim_end();
    let hour = |t: &str| whole(t).filter(|_| t.len() < 3).or_else(|| WORDS.iter().position(|w| *w == t).map(|k| k as i64 + 1));
    // "half past four", "quarter to 3", "20 past 7"
    let said = body.split_once(" past ").map(|x| (x, 1)).or_else(|| body.split_once(" to ").map(|x| (x, -1)));
    let (h, m, s) = if let Some(((m, h), way)) = said {
        let m = match m.strip_prefix("a ").unwrap_or(m) { "half" if way > 0 => 30, "quarter" => 15, m => whole(m).filter(|m| *m < 60)? };
        let h = hour(h).filter(|h| (1..=12).contains(h))?;
        if way > 0 { (h, m, 0) } else { ((h + 10) % 12 + 1, 60 - m, 0) }
    } else if let Some(h) = body.strip_suffix(" o'clock").or_else(|| body.strip_suffix(" oclock")) {
        (hour(h)?, 0, 0)
    } else {
        // 7.30 is a time only with am or pm behind it
        let v = body.split(|c| c == ':' || c == '.' && half.is_some()).map(|p| whole(p).filter(|_| p.len() < 3)).collect::<Option<Vec<_>>>()?;
        match v[..] { [h] if half.is_some() => (h, 0, 0), [h, m] if body.split([':', '.']).nth(1).is_some_and(|m| m.len() == 2) => (h, m, 0), [h, m, s] => (h, m, s), _ => return None }
    };
    // 12 am is midnight and 12 pm is noon
    let h = match half { Some(p) if (1..=12).contains(&h) => h % 12 + p, Some(_) => return None, None => h };
    made(vec![h, m, s])
}
/// Why a text is no day.
/// Is this written like a day: with a number, and a month or the signs of one?
pub fn dated(t: &str) -> bool {
    let low = fold(t.trim()).replace(',', " ");
    let digits = |w: &str| w.bytes().any(|b| b.is_ascii_digit());
    low.len() < 60 && digits(&low) && (low.split([' ', '-']).any(|w| month(w).is_some()) && low.split_whitespace().all(|w| digits(w) || month(w).is_some() || ["of", "the"].contains(&w) || WEEKDAYS.iter().any(|d| d.to_lowercase() == w))
        || ['-', '/', '.'].iter().any(|c| low.matches(*c).count() == 2) && low.bytes().all(|b| b.is_ascii_digit() || b"-/.".contains(&b)))
}
pub fn fault(t: &str) -> Say {
    let low = fold(t).replace(',', " ");
    if ["today", "tomorrow", "yesterday", "now"].contains(&low.as_str()) {
        return "There is no clock here. Write the date, such as 24 December 2026".into();
    }
    let v: Vec<i64> = low.split(['/', '-']).filter_map(|p| whole(p.trim())).collect();
    if let Some([a, b, _]) = <[i64; 3]>::try_from(v.clone()).ok().filter(|[a, b, y]| *y > 99 && (1..=12).contains(a) && (1..=12).contains(b)) {
        return say!("{t} can be {a} {n} or {b} {m}. Write the name of the month", t, a, b, m = MONTHS[a as usize - 1], n = MONTHS[b as usize - 1]);
    }
    // 2027-06-31
    if let (1..=9999, 1..=12, false) = (v.first().copied().unwrap_or(0), v.get(1).copied().unwrap_or(0), v.len() != 3 || v[0] < 100) {
        return say!("There is no such day: {m} {y} has {n} days", m = MONTHS[v[1] as usize - 1], y = v[0], n = days(v[0], v[1]));
    }
    let words: Vec<&str> = low.split([' ', '/', '-', '.']).filter(|w| !w.is_empty()).collect();
    let (y, m) = (words.iter().find_map(|w| whole(w).filter(|y| *y > 99)), words.iter().find_map(|w| month(w)));
    match (y, m) {
        (None, Some(_)) => say!("Write the year as well, such as {t} 2026", t),
        (Some(y), Some(m)) if words.iter().any(|w| WEEKDAYS.iter().any(|d| d.to_lowercase().starts_with(w) && w.len() > 2)) => {
            let d = words.iter().find_map(|w| w.trim_end_matches(char::is_alphabetic).parse::<i64>().ok()).filter(|d| (1..=days(y, m)).contains(d));
            d.map_or_else(|| say!("{t} is no day of the calendar", t), |d| say!("{d} {m} {y} is a {w}. Look which of the two is mistaken", d, m = MONTHS[m as usize - 1], y, w = WEEKDAYS[weekday(number(y, m, d)) as usize]))
        }
        (Some(y), Some(m)) => say!("There is no such day: {m} {y} has {n} days", m = MONTHS[m as usize - 1], y, n = days(y, m)),
        _ => say!("{t} is no day of the calendar. Write it as 2026-12-24 or 24 December 2026", t),
    }
}

pub const VALUE: Entry = Entry::value("DateObject", "a day, or a moment: DateObject[{2026, 12, 31}]").read(read_day).formed(is_day).short(short_day)
    .samples(&[("2026-12-31", "DateObject[{2026, 12, 31}]"), ("3 March 2027", "DateObject[{2027, 3, 3}]"), ("May 4, 1990", "DateObject[{1990, 5, 4}]"), ("2024-02-29 15:30", "DateObject[{2024, 2, 29, 15, 30, 0}]")]);
pub fn object(cx: &mut Cx, a: &[Expr]) -> R {
    // `DateObject[{2027, 5, 4}, TimeObject[{15, 30, 0}]]`, and the same with a list for the time
    let mut first = a[0].clone();
    if !a[1].is_sym("Automatic") {
        let t = Some(&a[1]).filter(|t| t.head_name() == Some("TimeObject") && is_time(t)).cloned().or_else(|| {
            let v = (0..a[1].len()).map(|k| a[1].at(k)?.as_i64()).collect::<Option<Vec<_>>>().filter(|v| a[1].is_list() && (1..4).contains(&v.len()))?;
            Some(made("TimeObject", v.into_iter().chain([0, 0]).take(3).collect())).filter(is_time)
        });
        let (Some(t), Some(d)) = (t, made_of(&a[0]).filter(|d| get(d).1.is_none())) else {
            return cx.refuse(No::Input, "A day and a time of day are written DateObject[{2026, 12, 31}, TimeObject[{15, 30, 0}]]");
        };
        first = moment(get(&d).0 * DAY + clock(&t)).args()[0].clone();
    }
    let e = Expr::call("DateObject", vec![first.clone()]);
    let day = match first.as_str() {
        None if is_day(&e) => e,
        None => return match numbers(&e).as_deref() {
            Some([y, m, d, ..]) if (1..=9999).contains(y) && (1..=12).contains(m) && !(1..=days(*y, *m)).contains(d) => cx.refuse(No::Input, say!("There is no such day: {m} {y} has {n} days", m = MONTHS[*m as usize - 1], y, n = days(*y, *m))),
            _ => cx.refuse(No::Input, "A day is written DateObject[{2026, 12, 31}], with a time DateObject[{2026, 12, 31, 15, 30, 0}], in the years 1 to 9999"),
        },
        Some(t) => match read_day(t) {
            Some(d) if numbers(&d).is_some() => d,
            Some(d) => {
                let r = match d.args()[0].as_str() {
                    Some("Now") => named(cx, "$Now", 0, t),
                    Some("Today") => named(cx, "$Today", 0, t),
                    Some("Tomorrow") => named(cx, "$Today", 1, t),
                    Some("Yesterday") => named(cx, "$Today", -1, t),
                    _ => match yearless(t) { Some((m, d)) => coming(cx, m, d, t), None => crate::other::object(cx, t).unwrap_or_else(|| cx.refuse(No::Input, fault(t))) },
                }?;
                match r { Out::Done(d) => d, r => return Ok(r) }
            }
            _ => return cx.refuse(No::Input, fault(t)),
        },
    };
    if a[2].is_sym("Automatic") {
        return Ok(if a[1].is_sym("Automatic") && day.args()[0] == a[0] { Out::Same } else { Out::Done(day) });
    }
    // A number is a distance from universal time in hours, as elsewhere
    let place = match a[2].as_rat() { Some(h) => Expr::str(crate::zone::ahead((h.to_f64() * 3600.0).round() as i64)), None => a[2].clone() };
    if place.as_str().is_none() {
        return cx.refuse(No::Input, "A time zone is a place, such as TimeZone -> \"Europe/Paris\", or a number of hours ahead of universal time");
    }
    let (Some(s), p) = (get(&day).1, crate::zone::place(cx, &place)?) else {
        return cx.refuse(No::Input, "A day alone has no time zone. Write the time as well: DateObject[{2026, 12, 31, 15, 30, 0}, TimeZone -> \"Europe/Paris\"]");
    };
    let out = moment_in(get(&day).0 * DAY + s, Some(p.key()));
    Ok(if out.args()[0] == a[0] && zone(&out) == a[2].as_str() { Out::Same } else { Out::Done(out) })
}
/// Month and day of `21 june`.
fn yearless(t: &str) -> Option<(i64, i64)> {
    let low = fold(t).replace(',', " ");
    let v: Vec<&str> = low.split_whitespace().filter(|w| *w != "of" && *w != "the" && *w != "on").collect();
    let nth = |t: &str| whole(["st", "nd", "rd", "th"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(t)).filter(|d| (1..=31).contains(d));
    let [a, b] = v[..] else { return None };
    month(a).zip(nth(b)).or(month(b).zip(nth(a)))
}
/// The next day of this name, from today on. Which year is meant is said, because it was not.
fn coming(cx: &mut Cx, m: i64, d: i64, t: &str) -> R {
    if d > days(2000, m) {
        return cx.refuse(No::Input, say!("There is no such day: {m} has {n} days", m = MONTHS[m as usize - 1], n = days(2000, m)));
    }
    let now = cx.value(&Expr::sym("$Today"))?;
    if now.head_name() != Some("DateObject") || numbers(&now).is_none() {
        return cx.refuse(No::Input, fault(t));
    }
    let today = get(&now).0;
    let y = date(today)[0];
    // A 29 February comes within eight years
    let Some(n) = (y..y + 9).filter(|y| d <= days(*y, m)).map(|y| number(y, m, d)).find(|n| *n >= today) else { return cx.refuse(No::Input, fault(t)) };
    cx.note(say!("No year was given, so this is for the next one: {d}", d = day(within(cx, n)?)));
    Ok(Out::Done(day(n)))
}
/// The program around this one knows what day it is and gives it a name in the session.
fn named(cx: &mut Cx, name: &str, by: i64, t: &str) -> R {
    let v = cx.value(&Expr::sym(name))?;
    if v.head_name() != Some("DateObject") || numbers(&v).is_none() {
        return cx.refuse(No::Input, fault(t));
    }
    let (n, s) = get(&v);
    cx.note(match s { None => say!("Today is {d}", d = v), Some(_) => say!("Asked on {d}, in universal time (UTC)", d = v) });
    Ok(Out::Done(if s.is_some() { v } else { day(within(cx, n + by)?) }))
}
pub fn time_object(cx: &mut Cx, a: &[Expr]) -> R {
    let e = Expr::call("TimeObject", a.to_vec());
    match a[0].as_str().map(read_time) {
        None if is_time(&e) => Ok(Out::Same),
        Some(Some(t)) => Ok(Out::Done(t)),
        _ => cx.refuse(No::Input, "A time of day is written TimeObject[{15, 30, 0}]: hours from 0 to 23, minutes and seconds from 0 to 59"),
    }
}
