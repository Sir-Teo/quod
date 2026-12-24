//! Questions about dates and times of day.
use crate::date::*;
use crate::num::{count, eq, group, plural, r, show, Num};
use crate::text::{duration, span_unit, Clock, Span, When, Q, NO_TODAY};
use crate::{Intent, LifeAnswer, Out, Value};
use quod_num::Rat;

pub(crate) const INTENTS: &[Intent] = &[moon, clock_style, leap, tally, trip, latest_start, age, thirteenth, week, clock_range, clock_shift, between, shift, day_counts, today, when, weekday, span_sum, span_convert];
const CALENDAR: &str = "Uses today's Gregorian calendar for every year, even before it was adopted";

fn ans(title: &str, read: impl Into<String>) -> LifeAnswer {
    LifeAnswer::new(title, read)
}
const COUNTED: &str = "Counted on the calendar, day by day";
fn dated(a: LifeAnswer, d: Date) -> LifeAnswer {
    let mut a = a.words(d.long());
    a.reason = COUNTED.into();
    a.value = Value::Date(d);
    a.exact = Some(d.iso());
    calendar(a, &[d])
}
/// Notes for days before the Gregorian calendar was in use.
fn calendar(mut a: LifeAnswer, ds: &[Date]) -> LifeAnswer {
    let old: Vec<&Date> = ds.iter().filter(|d| d.iso() .as_str() < "1582-10-15").collect();
    if let Some(d) = old.first() {
        a.notes.push(CALENDAR.into());
        let (y, m, k) = d.julian();
        if y > 0 {
            a.notes.push(format!("The Julian calendar, used in Europe at the time, called {d} the {k} {} {y}", MONTHS[m as usize - 1]));
        }
    }
    a
}
fn whole(mut a: LifeAnswer, n: i64, unit: &str) -> LifeAnswer {
    a = a.rat(&r(n)).words(count(n, unit));
    a.reason = COUNTED.into();
    a
}
#[derive(Clone, Copy, PartialEq)]
enum Side {
    /// The next one, today included
    Next,
    /// The most recent one, today included
    Past,
}
fn need(today: Option<Date>) -> Result<Date, String> {
    today.ok_or_else(|| NO_TODAY.to_string())
}
/// Turns a written date into a real one, using today where the year or week is missing.
fn resolve(w: &When, side: Side, today: Option<Date>) -> Result<Date, String> {
    let pick = |f: &dyn Fn(i32) -> Option<Date>| -> Result<Date, String> {
        let t = need(today)?;
        // Leap days can be eight years apart
        let years: Vec<i32> = if side == Side::Next { (t.year()..t.year() + 9).collect() } else { (t.year() - 8..=t.year()).rev().collect() };
        years.into_iter().filter_map(f).find(|d| if side == Side::Next { *d >= t } else { *d <= t }).ok_or_else(|| "I can't find that day in the years I handle".into())
    };
    match w {
        When::Fixed(d) => Ok(*d),
        When::Bad(e) => Err(e.clone()),
        When::Yearless(m, d) => pick(&|y| Date::new(y, *m, *d).ok()),
        When::Holiday(h) => pick(&|y| holiday(h, y).and_then(|h| h.date)),
        When::Weekday(k, word) => {
            let t = need(today)?;
            let ahead = (*k + 7 - t.weekday()) as i64 % 7;
            match (*word, side) {
                ("last", _) | ("", Side::Past) => t.add_days(if ahead == 0 { -7 } else { ahead - 7 }),
                ("next", _) => t.add_days(if ahead == 0 { 7 } else { ahead }),
                _ => t.add_days(ahead),
            }
        }
    }
}
/// What "next Friday" could also mean.
fn weekday_note(q: &mut Q, w: &When, d: Date) {
    if let When::Weekday(k, "next") = w {
        if let Ok(e) = d.add_days(7) {
            q.notes.push(format!("“Next {}” was read as the first one after today, {d}; some people mean the one after that, {e}", WEEKDAYS[*k]));
        }
    }
}
fn moon(q: &mut Q) -> Out {
    let name = MOON_DAYS.iter().find(|m| q.find(m).is_some())?;
    if !(q.has(&["until", "when", "till", "date", "day", "days", "weeks", "long"]) || q.len() < 4) {
        return None;
    }
    q.mark(0, q.len());
    Some(Err(format!("The date of {} follows the Moon or a local announcement, and I carry no table for it, so I won't guess", name.split(' ').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>().join(" "))))
}

// ---------- calendars ----------
fn year_num(q: &mut Q) -> Option<i32> {
    let i = q.nums().into_iter().find(|&i| q.t[i].raw.bytes().all(|b| b.is_ascii_digit()) && !q.t[i].pct && q.t[i].cur.is_none())?;
    q.mark(i, 1);
    q.val(i).to_i64().and_then(|y| i32::try_from(y).ok())
}
fn good_year(y: i32) -> Result<i32, String> {
    if (1..=9999).contains(&y) { Ok(y) } else { Err(format!("I handle years 1 to 9999, and {y} is outside that range")) }
}
fn this_year(q: &mut Q) -> Option<Result<i32, String>> {
    if q.takes(&["next year"]) {
        return Some(need(q.today).map(|t| t.year() + 1));
    }
    if q.takes(&["last year"]) {
        return Some(need(q.today).map(|t| t.year() - 1));
    }
    if q.takes(&["this year", "the year", "year"]) {
        return Some(need(q.today).map(|t| t.year()));
    }
    None
}
fn leap(q: &mut Q) -> Out {
    if q.has(&["leap day"]) || !q.takes(&["leap years", "leap year"]) {
        return None;
    }
    q.claim("a question about leap years");
    q.takes(&["or not"]);
    q.allow(&["and", "between", "there", "number", "after"]);
    let rule = |y: i32| match () {
        _ if y % 400 == 0 => format!("{y} is divisible by 400, so it is a leap year"),
        _ if y % 100 == 0 => format!("{y} is divisible by 100 but not by 400, so it is not a leap year"),
        _ if y % 4 == 0 => format!("{y} is divisible by 4 and not by 100, so it is a leap year"),
        _ => format!("{y} is not divisible by 4, so it is not a leap year"),
    };
    let next = q.takes(&["next"]);
    let list: Vec<i32> = std::iter::from_fn(|| year_num(q)).collect();
    Some((|| {
        let y = match (list.as_slice(), next) {
            ([a, b], false) => {
                let (a, b) = (good_year(*a.min(b))?, good_year(*a.max(b))?);
                let n = leap_years_between(a, b);
                let mut x = whole(ans("Leap years", format!("the number of leap years from {a} to {b}, both included")), n as i64, "leap year");
                x = x.step("Every 4th year, except centuries not divisible by 400", format!("count up to {b} minus count up to {}: {} - {} = {n}", a - 1, leap_years_between(1, b), leap_years_between(1, a - 1)));
                if n > 0 && n <= 40 {
                    x = x.note(format!("They are {}", crate::num::join(&(a..=b).filter(|y| is_leap(*y)).map(|y| y.to_string()).collect::<Vec<_>>())));
                }
                return Ok(x);
            }
            (v, true) if v.len() < 2 => {
                let from = match v { [y] => good_year(*y)?, _ => need(q.today)?.year() };
                let y = (from + 1..=9999).find(|y| is_leap(*y)).ok_or("That is past the year 9999")?;
                return Ok(ans("Next leap year", format!("the first leap year after {from}")).rat(&r(y as i64)).words(y.to_string()).step("Check", rule(y)));
            }
            ([y], false) => good_year(*y)?,
            ([], false) => match this_year(q) { Some(y) => y?, None => need(q.today)?.year() },
            _ => return Err("Ask about one year, or about the years between two years".into()),
        };
        Ok(ans("Leap year", format!("whether {y} is a leap year")).words(if is_leap(y) { "Yes" } else { "No" }).step("Rule", rule(y)).note(format!("{y} has {} days", 365 + is_leap(y) as i32)))
    })())
}
fn ymd(a: Date, b: Date) -> String {
    let (y, m, d) = a.until(b);
    let v: Vec<String> = [(y, "year"), (m, "month"), (d, "day")].iter().filter(|p| p.0 > 0).map(|p| count(p.0, p.1)).collect();
    if v.is_empty() { "0 days".into() } else { crate::num::join(&v) }
}
fn age(q: &mut Q) -> Out {
    if !(q.has(&["born", "birthday", "birth", "birthdate", "dob"]) && q.has(&["old", "age", "aged"])) {
        return None;
    }
    q.claim("a question about someone's age");
    q.allow(&["old", "age", "aged", "born", "birthday", "birth", "date", "birthdate", "dob", "someone", "somebody", "person", "person's", "am", "today", "now", "turn", "currently", "right", "years", "in", "my", "day", ","]);
    let in_days = q.takes(&["how many days", "days"]);
    let ds = q.dates();
    let years: Vec<i32> = std::iter::from_fn(|| year_num(q)).collect();
    Some((|| {
        let (born, on) = match (ds.as_slice(), years.as_slice()) {
            ([a], []) => (resolve(a, Side::Past, q.today)?, need(q.today)?),
            ([a, b], []) => {
                let (a, b) = (resolve(a, Side::Past, q.today)?, resolve(b, Side::Next, q.today)?);
                (a.min(b), a.max(b))
            }
            ([a], [y]) => {
                // Age during a whole year
                let (a, y) = (resolve(a, Side::Past, q.today)?, good_year(*y)?);
                let n = y - a.year();
                if n < 0 {
                    return Err(format!("{y} is before the birth date {a}"));
                }
                let x = ans("Age", format!("the age in {y} of someone born on {a}"));
                return Ok(x.rat(&r(n as i64)).words(format!("{n}, from the birthday in {y} on")).step("Subtract the years", format!("{y} - {} = {n}", a.year())).note(format!("Before the birthday that year, the age is {}", (n - 1).max(0))));
            }
            ([], [y]) | ([], [y, _]) => {
                let born = good_year(*y)?;
                let on = match years.get(1) { Some(y) => good_year(*y)?, None => need(q.today)?.year() };
                if years.len() == 1 && born > on {
                    return Err(format!("{born} is after {on}, so there is no age yet"));
                }
                let (born, on) = (born.min(on), born.max(on));
                let n = on - born;
                return Ok(ans("Age", format!("the age in {on} of someone born in {born}, with the birthday unknown")).words(if n == 0 { "0".into() } else { format!("{} or {n}", n - 1) }).step("Subtract the years", format!("{on} - {born} = {n}")).note(format!("{n} if the birthday has passed in {on}, {} if not", (n - 1).max(0))));
            }
            _ => return Err("Tell me the date of birth, for example born on 12 May 1990".into()),
        };
        if born > on {
            return Err(format!("{born} is after {on}, so there is no age yet"));
        }
        let (y, m, d) = born.until(on);
        let a = ans("Age", format!("the age on {on} of someone born on {born}"));
        let n = on.number() - born.number();
        let a = if in_days { a.rat(&r(n)).words(format!("{} old", count(n, "day"))) } else { a.rat(&r(y)).words(format!("{} old", count(y, "year"))) };
        let mut a = a.step("Full years, then full months, then days", format!("{}, {}, {}", count(y, "year"), count(m, "month"), count(d, "day"))).step("In days", count(on.number() - born.number(), "day"));
        a.notes.push(format!("Born on a {}", born.weekday_name()));
        if (born.month(), born.day()) == (2, 29) {
            a.notes.push("Someone born on 29 February is counted here as turning a year older on 28 February in years without a leap day; some countries use 1 March".into());
        }
        Ok(calendar(a, &[born]))
    })())
}
/// "how many Mondays in 2027", "weekdays in January 2027", "months between January 2020 and March 2021"
fn tally(q: &mut Q) -> Out {
    if !q.has(&["how many", "number of"]) {
        return None;
    }
    if q.has(&["years between", "years are there between", "years are between", "years from"]) && q.nums().len() == 2 {
        let (a, b) = (year_num(q)?, year_num(q)?);
        q.allow(&["years", "between", "and", "from", "to", "number"]);
        q.claim("the years between two years");
        let (Ok(a), Ok(b)) = (good_year(a), good_year(b)) else { return None };
        let n = (b - a).abs() as i64;
        return Some(Ok(whole(ans("Years between", format!("from {a} to {b}")), n, "year").step("Subtract", format!("{} - {}", a.max(b), a.min(b))).alt("Counting both the first and the last year", count(n + 1, "year"))));
    }
    if q.takes(&["months"]) && q.has(&["between", "from"]) {
        let (m, y) = month_and_year(q)?;
        let (n, z) = month_and_year(q)?;
        q.allow(&["between", "and", "from", "to", "until", "number", "full"]);
        q.claim("months between two months");
        let (Some(y), Some(z)) = (y, z) else { return Some(Err("I need the year of both months".into())) };
        let k = (z as i64 * 12 + n as i64) - (y as i64 * 12 + m as i64);
        let x = whole(ans("Months between", format!("from {} {y} to {} {z}", MONTHS[m as usize - 1], MONTHS[n as usize - 1])), k.abs(), "month");
        return Some(Ok(x.step("12 months a year", format!("{} years apart × 12, then {} to {}", (z - y).abs(), MONTHS[m as usize - 1], MONTHS[n as usize - 1])).alt("Counting both the first and the last month", count(k.abs() + 1, "month"))));
    }
    let day = WEEKDAYS.iter().position(|w| q.takes(&[&format!("{}s", w.to_lowercase())]));
    let kind = if day.is_some() { 'd' } else if q.takes(&["weekdays", "working days", "business days", "work days"]) { 'w' } else if q.takes(&["weekend days"]) { 'e' } else { return None };
    let ds = q.dates();
    let whole_span = if !ds.is_empty() { None } else if let Some((m, y)) = month_and_year(q) { Some((Some(m), y.map(good_year).unwrap_or_else(|| need(q.today).map(|t| t.year())))) } else { match year_num(q) { Some(y) => Some((None, good_year(y))), None => Some((None, this_year(q)?)) } };
    q.claim("counting days of the week");
    q.allow(&["number", "there", "between", "and", "from", "to"]);
    // Two plain dates of weekdays belong to the question about the time between them
    if whole_span.is_none() && (ds.len() != 2 || kind == 'w') {
        return None;
    }
    Some((|| {
        let (a, b, name) = match whole_span {
            Some((Some(m), y)) => { let y = y?; (Date::new(y, m, 1)?, Date::new(y, m, days_in_month(y, m))?, format!("{} {y}", MONTHS[m as usize - 1])) }
            Some((None, y)) => { let y = y?; (Date::new(y, 1, 1)?, Date::new(y, 12, 31)?, y.to_string()) }
            None => { let (a, b) = (resolve(&ds[0], Side::Next, q.today)?, resolve(&ds[1], Side::Next, q.today)?); let (a, b) = (a.min(b), a.max(b)); (a, b, format!("the days from {a} to {b}, both included")) }
        };
        let days = b.number() - a.number() + 1;
        // Days a, a+1, ... whose weekday is w: the first is at distance (w - weekday(a)) mod 7
        let on = |w: usize| { let d = (w as i64 - a.weekday() as i64).rem_euclid(7); if d >= days { 0 } else { (days - 1 - d) / 7 + 1 } };
        let (n, what) = match (kind, day) { (_, Some(w)) => (on(w), WEEKDAYS[w]), ('w', _) => ((0..5).map(on).sum(), "weekday"), _ => (on(5) + on(6), "weekend day") };
        let x = whole(ans("Counting days of the week", format!("the {what}s in {name}")), n, what);
        let x = x.step("Total days", count(days, "day")).step("The first day is a", a.weekday_name());
        Ok(if kind == 'w' { x.note("Public holidays are counted, because they differ from place to place") } else { x })
    })())
}
/// "13:00 in 12 hour time", "5 pm in 24 hour time"
fn clock_style(q: &mut Q) -> Out {
    let to12 = q.takes(&["12 hour time", "12 hour clock", "12 hour format", "am pm", "am or pm"]);
    let to24 = q.takes(&["24 hour time", "24 hour clock", "24 hour format", "military time", "24 hours time"]);
    if to12 == to24 {
        return None;
    }
    let (i, c) = (0..q.len()).find_map(|i| q.clock_at(i).map(|c| (i, c)))?;
    q.mark(i, c.2);
    q.allow(&["convert", "change", "write", "into", "time"]);
    if c.1 == Clock::Bare && to24 {
        return Some(Err("I need am or pm to write this in 24-hour time".into()));
    }
    q.claim("writing a time of day another way");
    let kind = if to12 { Clock::Said } else { Clock::Day24 };
    let mut a = ans("Time of day", format!("{} in {}-hour time", clock(c.0, c.1), if to12 { 12 } else { 24 })).words(clock(c.0, kind));
    a.value = Value::Clock { seconds: c.0.rem_euclid(86400), day: 0 };
    Some(Ok(a))
}
/// "a train leaves at 9:15 am and arrives at 1:45 pm, how long is the trip"
fn trip(q: &mut Q) -> Out {
    let leave = (0..q.len()).find(|&i| matches!(q.raw(i), "leaves" | "leave" | "departs" | "depart" | "left" | "starts" | "start" | "started" | "begins"))?;
    let arrive = (leave..q.len()).find(|&i| matches!(q.raw(i), "arrives" | "arrive" | "arrived" | "ends" | "end" | "ended" | "finishes" | "finish" | "gets"))?;
    let skip = |q: &Q, i: usize| (i + 1..i + 5).find_map(|k| q.clock_at(k).map(|c| (k, c)));
    let (i, a) = skip(q, leave)?;
    let (j, b) = skip(q, arrive)?;
    if a.1 == Clock::Bare || b.1 == Clock::Bare || i > arrive {
        return None;
    }
    q.mark(i, a.2);
    q.mark(j, b.2);
    if !q.nums().is_empty() || !q.has(&["how long", "duration", "how many hours", "length"]) {
        return None;
    }
    q.claim("the length of a trip");
    q.allow(&["leaves", "leave", "departs", "depart", "left", "starts", "start", "started", "begins", "arrives", "arrive", "arrived", "ends", "end", "ended", "finishes", "finish", "gets", "and", "long", "trip", "journey", "flight", "train", "bus", "plane", "movie", "film", "meeting", "class", "take", "takes", "duration", "ride", "last", "lasts", "there", "hours", "length"]);
    let d = (b.0 - a.0).rem_euclid(86400);
    let d = if d == 0 { 86400 } else { d };
    let mut x = ans("Time between two times", format!("from {} to {}", clock(a.0, a.1), clock(b.0, b.1))).words(duration(&r(d)));
    x.value = Value::Duration(r(d));
    x = x.step("As decimal hours", format!("{} hours", eq(&(r(d) / r(3600)))));
    if b.0 <= a.0 { x = x.note("The end is on the next day"); }
    Some(Ok(x.assume("both times are in the same time zone")))
}
/// "it takes 45 minutes and I need to arrive at 9am: when should I leave"
fn latest_start(q: &mut Q) -> Out {
    if !q.has(&["when should i leave", "when should i start", "what time should i leave", "what time should i start", "when do i need to leave", "when must i leave", "when do i have to leave", "when should we leave", "what time do i need to leave"]) {
        return None;
    }
    let sp = q.span_if(|s| s.seconds().is_some())?.seconds()?;
    let (i, c) = (0..q.len()).find_map(|i| q.clock_at(i).map(|c| (i, c)))?;
    q.mark(i, c.2);
    q.claim("the latest time to leave");
    q.allow(&["when", "what", "time", "leave", "start", "takes", "take", "and", "arrive", "there", "must", "by", "trip", "drive", "drive", "walk", "long", "commute", "journey", "ride", "go", "work", "finish", "done", "ready", "meeting"]);
    let d = sp.to_i64().filter(|d| *d < 1 << 40)?;
    let t = c.0 - d;
    let mut a = ans("Latest time to leave", format!("{} before {}", duration(&sp), clock(c.0, c.1))).words(clock(t, c.1));
    a.value = Value::Clock { seconds: t.rem_euclid(86400), day: t.div_euclid(86400) };
    if t < 0 { a = a.note("On the day before"); }
    Some(Ok(a.note("Leaves no time to spare")))
}
fn thirteenth(q: &mut Q) -> Out {
    let next = q.takes(&["next friday the 13", "next friday 13"]);
    if !(next || q.takes(&["friday the 13", "friday the 13ths", "fridays the 13", "friday 13"])) {
        return None;
    }
    q.claim("a question about Friday the 13th");
    q.allow(&["s", "occur", "happen", "fall", "date", "next"]);
    let hits = |y: i32| (1..=12u8).filter_map(|m| Date::new(y, m, 13).ok()).filter(|d| d.weekday() == 4).collect::<Vec<_>>();
    let y = year_num(q).map(good_year).or_else(|| this_year(q));
    Some((|| match y {
        Some(y) => {
            let y = y?;
            let v = hits(y);
            let a = whole(ans("Friday the 13th", format!("the Fridays that fall on the 13th in {y}")), v.len() as i64, "Friday the 13th");
            Ok(a.words(crate::num::join(&v.iter().map(|d| d.to_string()).collect::<Vec<_>>())).note(format!("{} in {y}; every year has between one and three", v.len())))
        }
        None => {
            let t = need(q.today)?;
            let d = (t.year()..t.year() + 2).flat_map(hits).find(|d| *d >= t).ok_or("That is past the year 9999")?;
            Ok(dated(ans("Next Friday the 13th", format!("the first Friday the 13th on or after {t}")), d).note(format!("That is {} away", count(d.number() - t.number(), "day"))))
        }
    })())
}
fn week(q: &mut Q) -> Out {
    if !q.takes(&["iso week number", "iso week", "week number", "calendar week", "what week of the year", "which week of the year", "week of the year", "week of year", "what week", "which week"]) {
        return None;
    }
    q.claim("a question about the week number");
    q.allow(&["date", "number", "iso", "year"]);
    let ds = q.dates();
    Some((|| {
        let d = match ds.as_slice() {
            [] => need(q.today)?,
            [d] => resolve(d, Side::Next, q.today)?,
            _ => return Err("Ask for the week of one date at a time".into()),
        };
        let (y, w) = d.iso_week();
        let mut a = ans("Week number", format!("the ISO 8601 week containing {}", d.long())).rat(&r(w)).words(format!("Week {w} of {y}"));
        a = a.note("ISO weeks start on Monday, and week 1 is the one containing the year's first Thursday");
        if y != d.year() {
            a = a.note(format!("The week belongs to {y} because its Thursday falls in {y}"));
        }
        // Common in the United States: weeks start on Sunday and 1 January is always in week 1
        let jan1 = Date::new(d.year(), 1, 1)?;
        let us = (d.day_of_year() - 1 + (jan1.weekday() as i64 + 1) % 7) / 7 + 1;
        Ok(a.alt("Weeks starting on Sunday, with 1 January always in week 1 (common in the United States)", format!("Week {us} of {}", d.year())).step("ISO form", format!("{y}-W{w:02}-{}", d.weekday() + 1)))
    })())
}
const COUNT_WORDS: &[&str] = &["left", "there", "remain", "remaining", "go", "away", "far", "passed", "elapsed", "gone", "number", "date", "dates", "exactly", "still", "count", "difference", "time", "has", "until", "it", "been", "and", "between", "next", "since", "ago", "long", "my", "birthday", "exam", "wedding", "holiday", "vacation", "trip", "day", "s"];
/// Resolves two dates that may lack a year.
fn pair(q: &mut Q, a: &When, b: &When) -> Result<(Date, Date), String> {
    let loose = |w: &When| matches!(w, When::Yearless(..) | When::Holiday(_));
    let in_year = |w: &When, y: i32| match w {
        When::Yearless(m, d) => Date::new(y, *m, *d),
        When::Holiday(h) => holiday(h, y).and_then(|h| h.date).ok_or_else(|| "That day does not occur in the year I tried".into()),
        w => resolve(w, Side::Next, None),
    };
    let (da, db) = match (loose(a), loose(b)) {
        (true, true) => {
            let t = match q.today {
                Some(t) => t,
                None => {
                    // Without a year, only a span that never meets 29 February has one answer
                    let span = |y: i32| -> Result<i64, String> {
                        let (x, z) = (in_year(a, y)?, in_year(b, y)?);
                        let z = if z < x { in_year(b, y + 1)? } else { z };
                        Ok(z.number() - x.number())
                    };
                    let v: Vec<i64> = (2023..2028).map(span).collect::<Result<_, _>>()?;
                    if v.windows(2).any(|w| w[0] != w[1]) {
                        return Err("The answer depends on the year, so please include it".into());
                    }
                    Date::new(2025, 1, 1)?
                }
            };
            let x = in_year(a, t.year())?;
            let z = in_year(b, t.year())?;
            (x, if z < x { in_year(b, t.year() + 1)? } else { z })
        }
        (true, false) => {
            let z = resolve(b, Side::Next, q.today)?;
            let x = in_year(a, z.year())?;
            (if x > z { in_year(a, z.year() - 1)? } else { x }, z)
        }
        (false, true) => {
            let x = resolve(a, Side::Next, q.today)?;
            let z = in_year(b, x.year())?;
            (x, if z < x { in_year(b, x.year() + 1)? } else { z })
        }
        _ if matches!((a, b), (When::Weekday(..), When::Weekday(..))) => {
            // From one weekday forward to the other; without today's date any week does
            let x = resolve(a, Side::Next, q.today.or(Date::new(2024, 1, 1).ok()))?;
            (x, resolve(b, Side::Next, Some(x))?)
        }
        _ => (resolve(a, Side::Next, q.today)?, resolve(b, Side::Next, q.today)?),
    };
    if loose(a) || loose(b) {
        q.notes.push(format!("Years were not given in full; this uses {da} and {db}"));
    }
    Ok((da, db))
}
fn between(q: &mut Q) -> Out {
    let work = q.takes(&["business days", "working days", "work days", "workdays", "weekdays", "week days", "trading days"]);
    let unit = if work { "day" } else {
        ["days", "nights", "sleeps", "weeks", "months", "years", "hours", "minutes", "seconds"].iter().find(|u| {
            // "3 weeks" is a length, not a request for weeks
            let i = q.find(u);
            i.is_some_and(|i| i == 0 || !q.is_num(i - 1))
        }).map_or("", |u| *u)
    };
    let long = q.has(&["how long", "time between", "time until", "time since", "difference between", "countdown to", "how far away", "how far off", "how far", "countdown"]);
    let mut p = q.clone();
    let until = p.takes(&["until", "till", "til", "before", "up to"]);
    let since = p.takes(&["since", "ago"]);
    let bare = unit.is_empty() && !long && !work;
    let ds = p.dates();
    if ds.is_empty() || ds.len() > 2 || (bare && !(until || since || ds.len() == 2)) {
        return None;
    }
    if bare && !until && !since && !p.has(&["-", "to", "and"]) {
        return None;
    }
    if ds.len() == 1 && !(until || since || q.has(&["to", "left", "away", "till", "far", "countdown"])) {
        return None;
    }
    // "3 weeks before christmas" is a shift
    if (0..q.len()).any(|i| q.span_at(i).is_some()) {
        return None;
    }
    p.claim("the time between two dates");
    p.takes(&["countdown to", "countdown"]);
    if !unit.is_empty() {
        p.takes(&[unit]);
    }
    p.allow(COUNT_WORDS);
    p.allow(&["-", "inclusive", "including"]);
    let both = q.has(&["inclusive", "including"]);
    *q = p;
    Some((|| {
        let (mut a, mut b);
        let mut turned = "";
        match ds.as_slice() {
            [d] if since => {
                b = need(q.today)?;
                a = resolve(d, Side::Past, q.today)?;
                weekday_note(q, d, a);
            }
            [d] => {
                a = need(q.today)?;
                b = resolve(d, Side::Next, q.today)?;
                weekday_note(q, d, b);
            }
            [x, y] => (a, b) = pair(q, x, y)?,
            _ => return Err("I need two dates".into()),
        }
        if a > b {
            if ds.len() == 1 {
                q.notes.push(if since { format!("{a} is still to come") } else { format!("{b} has already passed") });
                turned = if since { "from now" } else { "ago" };
            }
            (a, b) = (b, a);
        }
        let n = b.number() - a.number();
        let read = format!("the time from {} to {}", a.long(), b.long());
        let sub = format!("day number {} - day number {} = {n}", group(&b.number().to_string()), group(&a.number().to_string()));
        if work {
            let k = weekdays_between(a, b);
            let mut x = whole(ans("Weekdays between dates", format!("Monday-to-Friday days {}", &read[9..])), k, "weekday");
            let incl = weekdays_between(a, b.add_days(1)?);
            if both {
                x = whole(x, incl, "weekday");
            }
            return Ok(x.step("Calendar days", count(n, "day")).step("Of these, Monday to Friday", k.to_string()).note("Counts the first day but not the last").note("Public holidays are not removed, because they differ from place to place").alt("Counting both the first and the last day", count(incl, "weekday")));
        }
        let turn = |mut x: LifeAnswer| {
            if !turned.is_empty() {
                x.result = format!("{} {turned}", x.result);
            }
            x
        };
        let mut x = ans("Time between dates", read);
        let total = r(n + both as i64);
        x = match unit {
            "weeks" => {
                let y = x.rat(&(&total / r(7)));
                y.words(if n % 7 == 0 { count(n / 7, "week") } else { format!("{} and {}", count(n / 7, "week"), count(n % 7, "day")) })
            }
            "months" | "years" => {
                let (y, m, d) = a.until(b);
                let k = if unit == "years" { y } else { 12 * y + m };
                let left = if unit == "years" { ymd(a, b) } else { crate::num::join(&[(k, "month"), (d, "day")].iter().filter(|p| p.0 > 0).map(|p| count(p.0, p.1)).collect::<Vec<_>>()) };
                x.rat(&r(k)).words(if left.is_empty() { count(0, "day") } else { left })
            }
            "hours" | "minutes" | "seconds" => {
                let k = match unit { "hours" => 24, "minutes" => 1440, _ => 86400 };
                x.rat(&(&total * r(k))).words(count(n * k, &unit[..unit.len() - 1])).note("Counted from midnight to midnight, because no time of day was given; clock changes are ignored")
            }
            "nights" | "sleeps" => whole(x, n, &unit[..unit.len() - 1]),
            _ => whole(x, n + both as i64, "day"),
        };
        x = x.step("Count days on one long calendar", sub);
        x = x.step("In years, months and days", ymd(a, b)).step("In weeks", if n % 7 == 0 { count(n / 7, "week") } else { format!("{} and {}", count(n / 7, "week"), count(n % 7, "day")) });
        if matches!(unit, "days" | "") {
            x = if both { x.note("Counts both the first and the last day") } else { x.note("Counts the last day but not the first").alt("Counting both the first and the last day", count(n + 1, "day")) };
        }
        if matches!(unit, "months" | "years") {
            x = x.note("Full months run from a day to the same day of a later month");
        }
        Ok(calendar(turn(x), &[a, b]))
    })())
}
fn shift(q: &mut Q) -> Out {
    // Business days are taken before ordinary lengths
    let work = q.before(&["business days", "working days", "work days", "weekdays", "business day", "working day"]);
    let sp = match &work {
        Some(n) => Span { days: n.clone(), ..Span::zero() },
        None => q.span()?,
    };
    if !sp.secs.is_zero() || q.has(&["between", "since", "rate", "convert"]) {
        return None;
    }
    let mut ds = q.dates();
    let has_date = !ds.is_empty();
    let wants = q.has(&["date", "day", "weekday"]);
    let bare = q.has(&["ago"]);
    let ago = q.takes(&["ago", "earlier", "before", "prior to", "subtract", "minus", "-", "back"]);
    let on = q.takes(&["after", "from", "later", "past", "add", "plus", "+", "hence", "in", "following"]);
    if ds.is_empty() {
        if !(wants || bare) || !(ago || on) {
            return None;
        }
        ds = vec![match q.today { Some(t) => When::Fixed(t), None => When::Bad(NO_TODAY.into()) }];
    }
    if ds.len() != 1 || !(ago || on) {
        return None;
    }
    q.claim("a date a given time from another date");
    q.allow(&["date", "day", "days", "week", "weekday", "fall", "falls", "be", "from", "to", "later", "date?", "on", "after", "land", "lands", "deadline", "due", "add", "in"]);
    Some((|| {
        let d = resolve(&ds[0], Side::Next, q.today)?;
        if has_date && matches!(ds[0], When::Yearless(..) | When::Holiday(_)) {
            q.notes.push(format!("No year was given; this starts from {d}"));
        }
        weekday_note(q, &ds[0], d);
        let sign = if ago { -1 } else { 1 };
        let whole = |x: &Rat| x.to_i64().ok_or("I need whole days, weeks, months or years to move a date");
        let (n, m) = (sign * whole(&sp.days)?, sign * whole(&sp.months)?);
        let dir = if ago { "before" } else { "after" };
        if work.is_some() {
            let e = add_weekdays(d, n)?;
            return Ok(dated(ans("Weekday arithmetic", format!("{} {dir} {}", count(n.abs(), "weekday"), d.long())), e).step("Skip Saturdays and Sundays", format!("{} calendar days", (e.number() - d.number()).abs())).note("Public holidays are not skipped, because they differ from place to place"));
        }
        let (mid, cut) = d.add_months(m)?;
        let e = mid.add_days(n)?;
        let mut a = dated(ans("Date arithmetic", format!("{} {dir} {}", sp.words(), d.long())), e);
        if m != 0 {
            a = a.step(format!("Move {}", count(m.abs(), "month")), mid.to_string());
        }
        if n != 0 {
            a = a.step(format!("Move {}", count(n.abs(), "day")), e.to_string());
        }
        if cut {
            let over = mid.add_days(d.day() as i64 - mid.day() as i64 + n)?;
            a = a.note(format!("There is no day {} in that month, so its last day is used", d.day())).alt("Carrying the extra days into the next month", over.long());
        }
        if let Some(t) = q.today.filter(|t| *t != d && *t != e) {
            let k = e.number() - t.number();
            a = a.note(format!("That is {} {}", count(k.abs(), "day"), if k > 0 { "from today" } else { "before today" }));
        }
        Ok(a)
    })())
}
fn month_and_year(q: &mut Q) -> Option<(u8, Option<i32>)> {
    let i = (0..q.len()).find(|&i| MONTHS.iter().any(|m| m.to_lowercase() == q.raw(i) || q.raw(i).len() == 3 && m.to_lowercase().starts_with(q.raw(i))))?;
    let m = MONTHS.iter().position(|m| m.to_lowercase().starts_with(q.raw(i)))? as u8 + 1;
    q.mark(i, 1);
    Some((m, year_num(q)))
}
fn day_counts(q: &mut Q) -> Out {
    q.allow(&["there", "number", "total"]);
    if q.takes(&["days left", "days remaining", "days are left", "days remain"]) {
        q.takes(&["left"]);
        let y = this_year(q)?;
        q.claim("the days left in the year");
        return Some(y.and_then(|_| need(q.today)).map(|t| {
            let n = Date::at(t.year(), 12, 31).number() - t.number();
            whole(ans("Days left in the year", format!("the days after {t} in {}", t.year())), n, "day").alt("Counting today as well", count(n + 1, "day")).step("Days in the year minus the day of the year", format!("{} - {} = {n}", 365 + is_leap(t.year()) as i64, t.day_of_year()))
        }));
    }
    if q.takes(&["day of the year", "day of year", "day number", "ordinal date"]) {
        q.claim("the position of a day in its year");
        q.allow(&["day", "date"]);
        let ds = q.dates();
        return Some((|| {
            let d = match ds.as_slice() { [d] => resolve(d, Side::Next, q.today)?, [] => need(q.today)?, _ => return Err("Ask about one date at a time".into()) };
            let n = d.day_of_year();
            Ok(ans("Day of the year", format!("the position of {d} in its year")).rat(&r(n)).words(format!("Day {n} of {}", d.year())).note(format!("{} left in the year after it", count(365 + is_leap(d.year()) as i64 - n, "day"))))
        })());
    }
    if let Some(i) = (0..q.len()).find(|&i| q.is_num(i) && q.t[i].ord && q.at(i + 1, "day of") > 0) {
        let n = q.val(i).to_i64()?;
        q.mark(i, 3);
        let y = year_num(q).map(good_year).or_else(|| this_year(q))?;
        q.claim("a numbered day of a year");
        return Some(y.and_then(|y| {
            if n < 1 || n > 365 + is_leap(y) as i64 {
                return Err(format!("{y} has {} days", 365 + is_leap(y) as i64));
            }
            Ok(dated(ans("Day of the year", format!("day number {n} of {y}")), Date::new(y, 1, 1)?.add_days(n - 1)?))
        }));
    }
    let i = q.take(&["days in", "days are in", "days does", "days are there in", "length of", "days"])?;
    if i > 0 && q.t[i - 1].num.is_some() {
        return None;
    }
    if q.today.is_none() && q.has(&["this", "next", "last"]) {
        return None;
    }
    if let Some((m, y)) = month_and_year(q) {
        q.claim("the length of a month");
        return Some((|| {
            let y = match y { Some(y) => Some(good_year(y)?), None => None };
            let name = MONTHS[m as usize - 1];
            let n = days_in_month(y.unwrap_or(2023), m) as i64;
            let a = whole(ans("Days in a month", y.map_or(name.to_string(), |y| format!("{name} {y}"))), n, "day");
            Ok(match y {
                None if m == 2 => a.words("28 days, or 29 in a leap year"),
                Some(y) if m == 2 => a.note(format!("{y} is {}a leap year", if is_leap(y) { "" } else { "not " })),
                _ => a,
            })
        })());
    }
    let y = match year_num(q) { Some(y) => good_year(y), None => q.takes(&["leap year"]).then_some(Ok(2024)).or_else(|| this_year(q).filter(|_| q.today.is_some()))? };
    q.claim("the length of a year");
    Some(y.map(|y| whole(ans("Days in a year", format!("the year {y}")), 365 + is_leap(y) as i64, "day").note(format!("{y} is {}a leap year", if is_leap(y) { "" } else { "not " }))))
}
fn when(q: &mut Q) -> Out {
    if !q.takes(&["when", "date", "what day", "which day"]) {
        return None;
    }
    const TALK: &[&str] = &["day", "date", "fall", "falls", "week", "this", "year", "celebrated", "next"];
    let next = q.has(&["next year"]);
    let mut p = q.clone();
    p.allow(&["day", "date", "week", "this"]);
    if let [w @ When::Weekday(..)] = p.dates().as_slice() {
        *q = p;
        q.claim("the date of a weekday");
        return Some(resolve(w, Side::Next, q.today).map(|d| {
            weekday_note(q, w, d);
            dated(ans("Date of a weekday", format!("the {} meant", d.weekday_name())), d)
        }));
    }
    let i = (0..q.len()).find(|&i| HOLIDAYS.iter().any(|h| q.at(i, h) > 0))?;
    let (w, n) = q.date_at(i)?;
    q.mark(i, n);
    q.allow(TALK);
    let named = HOLIDAYS.iter().find(|h| q.t[i..i + n].iter().map(|t| t.raw.as_str()).collect::<Vec<_>>().join(" ").starts_with(**h))?;
    q.claim("the date of a holiday");
    Some((|| {
        let mut d = resolve(&w, Side::Next, q.today)?;
        if next {
            d = resolve(&crate::text::holiday_date(named, need(q.today)?.year() as i64 + 1), Side::Next, q.today)?;
        }
        let h = holiday(named, d.year()).ok_or("I don't know that holiday")?;
        let mut a = dated(ans("Date of a holiday", format!("{} {}", h.name, d.year())), d);
        if !h.rule.is_empty() {
            a = a.note(format!("Rule used: {}", h.rule));
        }
        if named.starts_with("easter") {
            a = a.alt("Orthodox Easter", orthodox_easter(d.year()).long());
        }
        if named.starts_with("thanksgiving") {
            a = a.alt("Canada", holiday("canadian thanksgiving", d.year()).and_then(|h| h.date).map_or(String::new(), |d| d.long()));
        }
        if let Some(t) = q.today.filter(|t| *t < d) {
            a = a.note(format!("That is {} away", count(d.number() - t.number(), "day")));
        }
        Ok(a)
    })())
}
fn weekday(q: &mut Q) -> Out {
    let asks = q.takes(&["day of the week", "day of week", "weekday", "what day", "which day", "what dayof", "day"]) | q.has(&["was", "is", "will"]);
    let ds = q.dates();
    if !asks || ds.is_empty() || ds.len() > 2 {
        return None;
    }
    let said = match ds.as_slice() { [_, When::Weekday(k, "")] => Some(*k), [_] => None, _ => return None };
    if said.is_none() && !(0..q.len()).any(|i| q.used[i] && matches!(q.t[i].raw.as_str(), "day" | "weekday")) {
        return None;
    }
    q.claim("the weekday of a date");
    q.allow(&["day", "week", "fall", "falls", "born", "date", "on", "happen", "land"]);
    Some((|| {
        let d = resolve(&ds[0], Side::Next, q.today)?;
        if matches!(ds[0], When::Yearless(..) | When::Holiday(_)) {
            q.notes.push(format!("No year was given; this is the next one, in {}", d.year()));
        }
        let mut a = ans("Day of the week", format!("the weekday of {d}")).words(d.weekday_name());
        a.value = Value::Date(d);
        if let Some(k) = said {
            a = ans("Day of the week", format!("whether {d} is a {}", WEEKDAYS[k])).words(if k == d.weekday() { "Yes".to_string() } else { format!("No, it is a {}", d.weekday_name()) });
        }
        let n = d.number();
        Ok(calendar(a.step("Monday 1 January of year 1 is day 0; count days and divide by 7", format!("{} = 7 × {} + {}", group(&n.to_string()), group(&(n / 7).to_string()), n % 7)).step("A remainder of 0 is Monday, 1 is Tuesday, and so on", d.weekday_name()), &[d]))
    })())
}
fn today(q: &mut Q) -> Out {
    if !(q.takes(&["todays date", "date today", "what is the date", "whats the date", "what day is it today", "what day is it", "what day is today", "what is today", "current date"]) || q.takes(&["tomorrows date", "yesterdays date"])) {
        return None;
    }
    let shift = (0..q.len()).find_map(|i| match q.t[i].raw.as_str() { "tomorrows" | "tomorrow" => Some(1), "yesterdays" | "yesterday" => Some(-1), _ => None }).unwrap_or(0);
    q.allow(&["today", "now", "tomorrow", "yesterday", "date", "day"]);
    if (0..q.len()).any(|i| q.date_at(i).is_some()) {
        return None;
    }
    q.claim("today's date");
    Some(need(q.today).and_then(|t| Ok(dated(ans("Date", match shift { 1 => "tomorrow's date", -1 => "yesterday's date", _ => "today's date" }), t.add_days(shift)?))))
}

// ---------- time of day ----------
fn clock(s: i64, kind: Clock) -> String {
    let t = s.rem_euclid(86400);
    let (h, m, sec) = (t / 3600, t / 60 % 60, t % 60);
    let tail = if sec > 0 { format!(":{sec:02}") } else { String::new() };
    match kind {
        Clock::Day24 => format!("{h:02}:{m:02}{tail}"),
        _ => format!("{}:{m:02}{tail}{}", (h + 11) % 12 + 1, if kind == Clock::Bare { "" } else if h < 12 { " am" } else { " pm" }),
    }
}
/// An hour written alone, as in "9 to 5".
fn bare_hour(q: &Q, i: usize) -> Option<(i64, Clock, usize)> {
    let v = q.is_num(i).then(|| q.val(i).to_i64())?.filter(|h| (1..=12).contains(h))?;
    let t = &q.t[i];
    (!t.pct && !t.ord && t.cur.is_none() && t.raw.len() <= 2 && span_unit(q.raw(i + 1)).is_none()).then_some((v * 3600, Clock::Bare, 1))
}
fn clock_range(q: &mut Q) -> Out {
    // A break first, so that its minutes are not mistaken for anything else
    let rest = q.has(&["break", "lunch", "unpaid"]).then(|| q.span_if(|s| s.seconds().is_some())).flatten();
    if rest.is_some() {
        q.allow(&["break", "lunch", "unpaid", "minus", "less", "-", "with", "and", "taking", "take"]);
    }
    if (0..q.len()).any(|i| q.span_at(i).is_some()) {
        return None;
    }
    const JOIN: &[&str] = &["to", "until", "till", "til", "-", "and", "through"];
    let time_talk = q.has(&["hours", "how long", "time", "shift", "work", "working", "worked", "minutes", "open", "duration"]);
    let found = (0..q.len()).find_map(|i| {
        let a = q.clock_at(i).or_else(|| bare_hour(q, i))?;
        let j = i + a.2;
        if !JOIN.contains(&q.raw(j)) {
            return None;
        }
        let b = q.clock_at(j + 1).or_else(|| bare_hour(q, j + 1))?;
        let loose = a.1 == Clock::Bare && b.1 == Clock::Bare && a.2 == 1 && b.2 == 1;
        // "9 to 5" alone could be anything; it needs a word about time
        (!loose || time_talk).then_some((i, a, b, a.2 + b.2 + 1))
    });
    let (i, a, b, n) = found?;
    let dash = q.raw(i + a.2) == "-";
    q.mark(i, n);
    q.claim("the time between two times of day");
    q.allow(&["hours", "hour", "minutes", "long", "between", "time", "shift", "work", "working", "worked", "open", "duration", "job", "total", "elapsed", "difference", "long?", "exactly", "am", "or", "day", "same", "sleep", "slept", "train", "bus", "flight", "trip", "leaves", "arrives"]);
    let day = q.takes(&["next day", "the next day", "overnight", "next morning", "the next morning"]);
    let day24 = a.1 == Clock::Day24 || b.1 == Clock::Day24;
    let half = 43200;
    let wrap = |x: i64, m: i64| if x.rem_euclid(m) == 0 { m } else { x.rem_euclid(m) };
    let (start, end, len, other);
    if day24 || (a.1 == Clock::Said && b.1 == Clock::Said) {
        (start, end, len, other) = (a.0, b.0, wrap(b.0 - a.0, 86400), None);
    } else {
        // Take the shorter reading and offer the longer one
        let d = wrap(b.0 - a.0, half);
        let (s, e) = match (a.1, b.1) {
            (Clock::Said, _) => (a.0, a.0 + d),
            (_, Clock::Said) => (b.0 - d, b.0),
            _ => (a.0 % half, a.0 % half + d),
        };
        (start, end, len, other) = (s, e, d, Some(d + half));
    }
    let kind = if day24 { Clock::Day24 } else { Clock::Said };
    let off = rest.as_ref().and_then(|s| s.seconds()).unwrap_or_else(|| r(0));
    let net = r(len) - &off;
    if net.is_neg() {
        return Some(Err("The break is longer than the time itself".into()));
    }
    let crosses = start.rem_euclid(86400) + len > 86400 || (start.rem_euclid(86400) + len == 86400 && end.rem_euclid(86400) != 0);
    let mut x = ans("Time between two times", format!("from {} to {}{}", clock(start, kind), clock(end, kind), if off.is_zero() { String::new() } else { format!(", less a break of {}", duration(&off)) }));
    x = x.rat(&(&net / r(3600))).words(duration(&net));
    x.value = Value::Duration(net.clone());
    x.decimal = None;
    x.exact = None;
    x.expr = None;
    x = x.step("Time from start to end", duration(&r(len)));
    if !off.is_zero() {
        x = x.step("Take off the break", duration(&net));
    }
    let hrs = &net / r(3600);
    x = x.step("As decimal hours", format!("{} hours", eq(&hrs))).step("In minutes", show(&(&net / r(60))));
    if crosses || day {
        x = x.note("The end is on the next day");
    }
    if let Some(o) = other {
        x = x.note("am or pm was not given for both times, so the shorter reading was used").alt("The other half of the day", duration(&(r(o) - &off)));
    }
    // "5 pm - 9:30 am" is a night to one and a subtraction to another
    if dash && other.is_none() && !day && b.0 < a.0 && off.is_zero() {
        x = x.alt("If both times are on the same day", duration(&r(a.0 - b.0)));
    }
    if len == 86400 {
        x = x.note("Both times are the same, so this is a full day");
    }
    Some(Ok(x))
}
fn clock_shift(q: &mut Q) -> Out {
    let sp = q.span_if(|s| s.seconds().is_some())?;
    let found = (0..q.len()).find_map(|i| q.clock_at(i).map(|c| (i, c)));
    let now = found.is_none() && !sp.secs.is_zero() && q.has(&["what time", "from now", "ago"]);
    if now {
        q.mark(0, q.len());
        return Some(Err("I would need to know the time right now. Give me a starting time, for example 3 hours after 2:15 pm".into()));
    }
    let (i, c) = found?;
    q.mark(i, c.2);
    // Travel questions have a speed or a distance as well
    if !q.nums().is_empty() {
        return None;
    }
    let back = q.takes(&["before", "earlier", "minus", "-", "subtract", "ago", "prior to"]);
    if q.has(&["12 hour time", "24 hour time", "hour time", "hour clock", "hour format"]) {
        return None;
    }
    let on = q.takes(&["after", "later", "plus", "+", "add", "past", "from", "later than", "lasts", "takes", "work", "long", "in", "for"]);
    if !(back || on) {
        return None;
    }
    q.claim("a time of day a given time from another");
    q.allow(&["time", "start", "starts", "started", "begin", "begins", "finish", "end", "ends", "work", "later", "movie", "film", "meeting", "long", "over", "and", "from", "to", "lasts", "am", "hour", "clock", "shift", "after", "done", "for"]);
    let d = sp.seconds()?;
    let Some(d) = d.to_i64().filter(|d| *d < 1 << 40) else { return Some(Err("I can only move a clock by a whole number of seconds".into())) };
    let t = if back { c.0 - d } else { c.0 + d };
    let day = t.div_euclid(86400);
    let (dir, kind) = (if back { "before" } else { "after" }, c.1);
    let mut a = ans("Clock arithmetic", format!("{} {dir} {}", duration(&r(d)), clock(c.0, kind))).words(clock(t, kind));
    a.value = Value::Clock { seconds: t.rem_euclid(86400), day };
    if kind == Clock::Bare {
        a = a.note("am or pm was not given, so the answer has none either");
    } else if day != 0 {
        a = a.note(match day { 1 => "On the next day".into(), -1 => "On the day before".into(), k if k > 0 => format!("{k} days later"), k => format!("{} days earlier", -k) });
    }
    Some(Ok(a.step("Work in minutes after midnight", format!("{} {} {} = {}", show(&(r(c.0) / r(60))), if back { "-" } else { "+" }, show(&(r(d) / r(60))), show(&(r(t) / r(60)))))))
}

// ---------- lengths of time ----------
fn span_sum(q: &mut Q) -> Out {
    let mut total = Span::zero();
    let (mut parts, mut k, mut i) = (vec![], 0, 0);
    let mut sign = 1;
    let mut times = None;
    while i < q.len() {
        if let Some((s, n)) = q.span_at(i) {
            q.mark(i, n);
            total.months = total.months + &s.months * r(sign);
            total.days = total.days + &s.days * r(sign);
            total.secs = total.secs + &s.secs * r(sign);
            parts.push(format!("{}{}", if sign < 0 { "- " } else if k > 0 { "+ " } else { "" }, if s.months.is_zero() && s.days.is_zero() { duration(&s.secs) } else { s.words() }));
            k += 1;
            i += n;
            continue;
        }
        match q.raw(i) {
            "+" | "plus" | "and" | "add" | "," => sign = 1,
            "-" | "minus" | "subtract" | "less" => sign = -1,
            "*" | "times" | "x" => times = Some(true),
            // 10 / 2 h is no length of time
            "/" if k == 0 => return None,
            "/" => times = Some(false),
            _ => {
                i += 1;
                continue;
            }
        }
        q.mark(i, 1);
        i += 1;
    }
    if k == 0 || (k == 1) != (times.is_some() && q.nums().len() == 1) || !total.months.is_zero() {
        return None;
    }
    q.allow(&["total", "sum", "together", "time", "added", "add", "altogether"]);
    q.claim("adding up lengths of time");
    let mut s = total.seconds()?;
    let mut read = parts.join(" ");
    if let Some(up) = times {
        let n = q.number()?;
        if k != 1 || n.is_zero() {
            return None;
        }
        read = format!("{read} {} {}", if up { "×" } else { "÷" }, show(&n));
        s = if up { s * n } else { s / n };
    }
    let days = total.secs.is_zero();
    let mut a = ans("Adding times", read).words(if days && (&s / r(86400)).is_int() { plural(&(&s / r(86400)), "day") } else { duration(&s) });
    a.value = Value::Duration(s.clone());
    Some(Ok(a.step("In minutes", format!("{} minutes", show(&(&s / r(60))))).step("As decimal hours", format!("{} hours", eq(&(&s / r(3600)))))))
}
fn span_convert(q: &mut Q) -> Out {
    // The span is the part with a number (or "a"); what is left names the unit wanted
    let i = (0..q.len()).find(|&i| q.span_at(i).is_some())?;
    let (sp, n) = q.span_at(i)?;
    q.mark(i, n);
    q.allow(&["convert", "into", "there", "equal", "equals", "=", "same", "make", "makes", "up", "number", "minutes?", "change", "express", "or", "long", "exactly", "total"]);
    let mut want: Vec<(&'static str, Rat)> = vec![];
    for (name, secs) in [("year", 0i64), ("month", 0), ("week", 604_800), ("day", 86400), ("hour", 3600), ("minute", 60), ("second", 1)] {
        for i in 0..q.len() {
            if q.raw(i) == name || q.raw(i) == format!("{name}s") {
                q.mark(i, 1);
                want.push((name, r(secs)));
            }
        }
    }
    if want.is_empty() {
        return None;
    }
    q.allow(&["and", ","]);
    q.claim("converting a length of time");
    let read = format!("{} in {}", if sp.secs.is_zero() || !(sp.months.is_zero() && sp.days.is_zero()) { sp.words() } else { duration(&sp.secs) }, crate::num::join(&want.iter().map(|w| format!("{}s", w.0)).collect::<Vec<_>>()));
    let calendar = |w: &(&str, Rat)| w.1.is_zero();
    // Months and years against each other are exact; against days they need a convention
    if sp.months_only() && want.len() == 1 && calendar(&want[0]) {
        let v = &sp.months / r(if want[0].0 == "year" { 12 } else { 1 });
        return Some(Ok(ans("Converting time", read).rat(&v).words(plural(&v, want[0].0)).step("12 months make a year", format!("{} months", show(&sp.months)))));
    }
    if want.len() > 1 {
        if want.iter().any(calendar) {
            return Some(Err("A month or a year has no fixed number of days, so I can't split a length of time into them without knowing the dates".into()));
        }
        let mut left = sp.seconds()?;
        let read2 = read.clone();
        want.sort_by(|a, b| b.1.cmp(&a.1));
        let last = want.len() - 1;
        let v: Vec<String> = want.iter().enumerate().map(|(k, (name, s))| {
            let c = if k == last { &left / s } else { Rat::from((&left / s).floor()) };
            left = &left - &c * s;
            plural(&if k == last && !c.is_int() { crate::num::round_to(&c, 4) } else { c }, name)
        }).collect();
        let mut a = ans("Converting time", read2).words(crate::num::join(&v));
        a.value = Value::Duration(sp.seconds()?);
        return Some(Ok(a));
    }
    let (name, per) = &want[0];
    let average = Rat::frac(146_097, 400); // mean Gregorian year in days
    let to = |year: &Rat| -> Rat {
        let days = &sp.months * year / r(12) + &sp.days;
        let secs = days * r(86400) + &sp.secs;
        match *name { "year" => secs / (year * r(86400)), "month" => secs / (year * r(7200)), _ => secs / per }
    };
    let fixed = sp.months.is_zero() && !per.is_zero();
    let v = to(&r(365));
    let mut a = ans("Converting time", read);
    if fixed {
        a = a.rat(&v);
        let shown = a.result.clone();
        let s = sp.seconds()?;
        // 200 days are 28 weeks and 4 days
        let rest = &s / r(86400) - Rat::from(v.floor()) * r(7);
        a = a.words(if v.is_int() { plural(&v, name) } else if *name == "week" && rest.is_int() && v > r(1) { format!("{} and {}", plural(&Rat::from(v.floor()), name), plural(&rest, "day")) } else { format!("{shown} {name}s") });
        return Some(Ok(a.step("In seconds", group(&show(&s))).step(format!("Divide by the seconds in {} {name}", if *name == "hour" { "an" } else { "a" }), format!("{} / {} {}", show(&s), show(per), eq(&v)))));
    }
    let leap = to(&r(366));
    let mean = to(&average);
    let say = |v: &Rat| format!("{} {name}s", group(&crate::num::sig(v, 10)));
    let use_mean = sp.months > r(12) || !(&sp.months / r(12)).is_int() || per.is_zero();
    a = a.number(&Num::exact(if use_mean { mean.clone() } else { v.clone() }));
    a = a.words(if use_mean { say(&mean) } else { say(&v) });
    a = if use_mean { a.note("Uses the average length of a calendar year, 365.2425 days, and a twelfth of it for a month") } else { a.note("Uses an ordinary year of 365 days") };
    Some(Ok(a.alt("With every year 365 days", say(&v)).alt("In a leap year of 366 days", say(&leap)).alt("With the average year of 365.2425 days", say(&mean)).estimate("Years and months differ in length, so this rests on the length stated in the note")))
}
