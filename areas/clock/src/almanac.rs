//! Calendars, weeks and holidays.
use crate::calendar::*;
use crate::count::rule;
use crate::day::{date, day, get, leap, month, number, weekday, within, year, MONTHS};
use crate::feast::{self, Feast, Land, Told};
use quod_area::{fold, say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
fn text(t: String) -> R {
    done(Expr::str(t))
}
/// "14 Tevet 5787"
fn named([y, m, d]: [i64; 3], names: &[&str], era: &str) -> String {
    format!("{d} {} {y}{era}", names[m as usize - 1])
}
const EVENING: &str = "The day begins in the evening before";
const TABLES: &str = "By the reckoned tables. The months of the Islamic calendar begin when the new Moon has been seen, so the day can differ by one or two, and from country to country";

pub fn hebrew_date(cx: &mut Cx, a: &[Expr]) -> R {
    let (y, m, d) = hebrew(get(&a[0]).0);
    if y < 1 {
        return cx.refuse(No::Undefined, "The Jewish calendar has no such year");
    }
    cx.note(EVENING);
    text(format!("{d} {m} {y}"))
}
pub fn islamic_date(cx: &mut Cx, a: &[Expr]) -> R {
    let v = islamic(get(&a[0]).0);
    if v[0] < 1 {
        return cx.refuse(No::Undefined, "The Islamic calendar begins on 16 July 622 of the Julian calendar");
    }
    cx.note(TABLES);
    text(named(v, &ISLAMIC, " AH"))
}
pub fn julian_day(cx: &mut Cx, a: &[Expr]) -> R {
    let v = julian(get(&a[0]).0);
    let apart = get(&a[0]).0 - number(v[0].max(1), v[1], v[2].min(28)) - (v[2] - v[2].min(28));
    if v[0] < 1 {
        return cx.refuse(No::Unsupported, "This leads before the year 1");
    }
    cx.note(say!("The Julian calendar is {d} days behind here. Catholic countries left it in October 1582, others later: Britain in 1752, Russia in 1918", d = apart));
    text(named(v, &MONTHS, ""))
}
pub fn maya_date(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("The long count, the day of the 260 and the day of the 365, by the correlation 584283");
    match maya(get(&a[0]).0) { Some(t) => text(t), None => cx.refuse(No::Undefined, "This is before the count began") }
}
pub fn french_date(cx: &mut Cx, a: &[Expr]) -> R {
    match french(get(&a[0]).0) {
        Some([y, m, d]) => text(if m == 13 { format!("day {d} of the Sansculottides, year {y}") } else { named([y, m, d], &FRENCH, "") }),
        None => cx.refuse(No::Undefined, "This calendar was in force from 22 September 1792 to 31 December 1805"),
    }
}
fn chinese_date(cx: &mut Cx, n: i64) -> R {
    cx.spend(3_000_000)?;
    let Some((y, m, twice, d)) = chinese(n) else { return cx.refuse(No::Unsupported, "The Chinese calendar is worked out here for the years 1901 to 2099") };
    cx.rests_on(Basis::Machine);
    cx.note("Worked out from the new Moon and the place of the Sun, in the time of China");
    let (e, z) = animal(y);
    text(format!("day {d} of {}month {m} in the year of the {e} {z}", if twice { "the second " } else { "" }))
}
/// A year of ours lies in two years of a calendar that begins at another time.
pub fn year_in(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    let mut one = |m, d| convert(cx, &[day(number(y, m, d)), a[1].clone()]).map(|v| match v { Out::Done(e) => e, _ => day(number(y, m, d)) });
    let v = vec![rule("on 1 January", one(1, 1)?), rule("on 31 December", one(12, 31)?)];
    done(Expr::list(v))
}
/// What a calendar is called, for the sentence about those that are not known.
const CALENDARS: &str = "Hebrew, Islamic, Persian, Chinese, Indian, Julian, Coptic, Ethiopian, Buddhist, Japanese, Minguo, Maya and French Republican";
pub fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(&a[0]).0;
    let name = fold(a[1].as_str().unwrap_or(""));
    let [y, m, d] = date(n);
    match name.as_str() {
        "hebrew" | "jewish" => hebrew_date(cx, a),
        "islamic" | "muslim" | "hijri" | "arabic" => islamic_date(cx, a),
        "julian" | "old style" => julian_day(cx, a),
        "maya" | "mayan" => maya_date(cx, a),
        "french republican" | "french revolutionary" | "republican" => french_date(cx, a),
        "chinese" | "lunar" => chinese_date(cx, n),
        "persian" | "iranian" | "jalali" | "solar hijri" => match persian(n) {
            Some(v) => { cx.note("The year begins at the spring equinox"); text(named(v, &PERSIAN, "")) }
            None => cx.refuse(No::Unsupported, "The Persian calendar has its present form since March 1925, and it is worked out here to March 2124"),
        },
        "indian" | "saka" | "indian national" => {
            if n < number(1957, 3, 22) {
                return cx.refuse(No::Undefined, "The national calendar of India is in use since 22 March 1957");
            }
            text(named(saka(n), &SAKA, " Saka"))
        }
        "coptic" | "ethiopian" | "ethiopic" => {
            let (names, from) = if name == "coptic" { COPTIC } else { ETHIOPIAN };
            let v = coptic(n, from);
            if v[0] < 1 { cx.refuse(No::Undefined, "This is before the first year of this calendar") } else { text(named(v, &names, "")) }
        }
        "buddhist" | "thai" => if n < number(1941, 1, 1) { cx.refuse(No::Unsupported, "The Thai calendar has its present form since 1941") } else { cx.note("As in Thailand; in Sri Lanka and Burma the year begins at another time"); text(named([y + 543, m, d], &MONTHS, " BE")) },
        "minguo" | "roc" | "taiwanese" => if y < 1912 { cx.refuse(No::Undefined, "This calendar begins in 1912") } else { text(named([y - 1911, m, d], &MONTHS, " Minguo")) },
        "japanese" => {
            const ERAS: [(i64, i64, i64, &str); 5] = [(2019, 5, 1, "Reiwa"), (1989, 1, 8, "Heisei"), (1926, 12, 25, "Showa"), (1912, 7, 30, "Taisho"), (1868, 10, 23, "Meiji")];
            match ERAS.iter().find(|e| n >= number(e.0, e.1, e.2)).filter(|_| y >= 1873) {
                Some(e) => text(format!("{d} {} {} {}", MONTHS[m as usize - 1], e.3, y - e.0 + 1)),
                None => cx.refuse(No::Unsupported, "Japan has counted days as in Europe since 1873"),
            }
        }
        "gregorian" => Ok(Out::Done(a[0].clone())),
        _ => cx.refuse(No::Input, say!("I know no calendar called {c}. There are the {all} ones", c = a[1], all = CALENDARS)),
    }
}
pub fn chinese_new_year(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    if !CHINESE.contains(&y) {
        return cx.refuse(No::Unsupported, "The Chinese calendar is worked out here for the years 1901 to 2099");
    }
    cx.spend(3_000_000)?;
    cx.rests_on(Basis::Machine);
    let (e, z) = animal(y);
    cx.note("Worked out from the new Moon and the place of the Sun, in the time of China");
    done(Expr::list(vec![rule("year of the", Expr::str(format!("{e} {z}"))), rule("begins", day(chinese_year(y))), rule("ends", day(chinese_year(y + 1) - 1))]))
}

pub fn animal_years(cx: &mut Cx, a: &[Expr]) -> R {
    let (name, n) = (fold(a[0].as_str().unwrap_or("")), get(&a[1]).0);
    if !(0..12).any(|k| animal(2020 + k).1 == name) {
        return cx.refuse(No::Input, say!("There is no such animal in the calendar. There are {all}", all = (0..12).map(|k| animal(2020 + k).1).collect::<Vec<_>>().join(", ")));
    }
    let y = date(n)[0];
    if !(1902..=2050).contains(&y) {
        return cx.refuse(No::Unsupported, "The Chinese calendar is worked out here for the years 1901 to 2099");
    }
    cx.spend(3_000_000)?;
    cx.rests_on(Basis::Machine);
    let v: Vec<Expr> = (y - 1..=y + 38).filter(|y| animal(*y).1 == name).map(|y| (animal(y).0, chinese_year(y), chinese_year(y + 1))).filter(|x| x.2 > n).take(3).map(|(e, from, _)| rule(e, day(from))).collect();
    done(Expr::list(v))
}

// ---------- weeks and sheets ----------

pub fn iso_week(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(&a[0]).0;
    let [y, w] = crate::day::week(n);
    cx.note(say!("Week {w} of {y} by ISO 8601: weeks begin on Monday, and the first has the first Thursday of the year", w, y));
    if y != date(n)[0] {
        cx.note(say!("The week belongs to {y}, because its Thursday lies there", y));
    }
    done(Expr::from(w))
}
pub fn week_dates(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    let first = number(y, 1, 4) - weekday(number(y, 1, 4));
    let w = a[1].as_i64().filter(|w| (1..=53).contains(w) && crate::day::week(first + 7 * (w - 1)) == [y, *w]);
    let Some(w) = w else { return cx.refuse(No::Input, say!("{y} has {n} weeks", y, n = if crate::day::week(first + 364)[0] == y { 53i64 } else { 52 })) };
    let n = within(cx, first + 7 * (w - 1) + 6)? - 6;
    if n < 0 {
        return cx.refuse(No::Unsupported, "This leads before the year 1");
    }
    done(Expr::list(vec![rule("Monday", day(n)), rule("Sunday", day(n + 6))]))
}
pub fn friday_the_thirteenth(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    done(Expr::list((1..=12).map(|m| number(y, m, 13)).filter(|n| weekday(*n) == 4).map(day).collect()))
}

// ---------- holidays ----------

pub fn easter(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    if y < 1583 {
        cx.note("Reckoned as today. Before 1583 all churches went by the Julian calendar");
    }
    let (n, east) = (feast::easter(y), feast::orthodox(y));
    if y >= 1583 {
        cx.note(if n == east { "Most eastern churches keep the same day in this year".into() } else { say!("Most eastern churches keep Easter on {d}", d = day(east)) });
    }
    done(day(n))
}
pub fn orthodox_easter(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    cx.note("In the calendar of today. The Orthodox churches reckon it by the Julian one; that of Finland keeps the western day");
    done(day(within(cx, feast::orthodox(y))?))
}
/// What has to be said about a feast beside its day.
pub fn told(cx: &mut Cx, f: &Feast) {
    match f.3 {
        Told::Plain => {}
        Told::Evening => cx.note(say!("{f} begins at sunset on the evening before", f = f.1)),
        Told::Moon => cx.note(TABLES),
        Told::Usa => cx.note("In the United States; other countries can have another day of this name"),
        Told::Britain => cx.note("In the United Kingdom"),
        Told::Also(t) => cx.note(t),
    }
    if f.2.starts_with(['c', 'd', 'q']) {
        cx.rests_on(Basis::Machine);
    }
}
pub fn holiday(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1_500_000)?;
    let (name, y) = (a[0].as_str().unwrap_or(""), year(cx, &a[1])?);
    let Some(f) = feast::find(name) else {
        return cx.refuse(No::Input, if feast::LOCAL.contains(&fold(name).as_str()) { say!("The day of {name} is set by local calendars, and there is no table of it here", name) } else { say!("I know no holiday called {name}", name) });
    };
    let v = f.days(y);
    match v[..] {
        [] if y < f.since() => return cx.refuse(No::Unsupported, say!("The rule for {f} is known here from {s} on. Before that it was kept on another day, or not at all", f = f.1, s = f.since())),
        [] if f.2 == "d" => if let Some((n, Some(m))) = crate::calendar::diwali(y) {
            return cx.refuse(No::Unsupported, say!("The calendars of India do not agree on Diwali in {y}: it is {a} or {b}", y, a = day(n), b = day(m)));
        },
        _ => {}
    }
    told(cx, f);
    match v[..] {
        [] if f.2 == "2-29" => cx.refuse(No::Undefined, say!("{y} is no leap year, so it has no 29 February", y)),
        [] if f.2.starts_with(['c', 'p', 'd', 'q']) => cx.refuse(No::Unsupported, say!("There is no table for {f} in {y}", f = f.1, y)),
        [] if f.2 == "s" => cx.refuse(No::Undefined, "The national calendar of India is in use since 22 March 1957"),
        [] => cx.refuse(No::Undefined, say!("{f} does not fall in {y}", f = f.1, y)),
        [n] => done(day(within(cx, n)?)),
        [n, ref rest @ ..] => {
            rest.iter().for_each(|m| cx.note(say!("It comes twice in this year, the second time on {d}", d = day(*m))));
            done(day(n))
        }
    }
}
pub fn land(cx: &mut Cx, name: &str) -> R<&'static Land> {
    match feast::land(name) {
        Some(l) => Ok(l),
        None => cx.refuse(No::Unsupported, say!("The holidays of {name} are not here yet. There are those of {all}", name, all = feast::LANDS.iter().map(|l| l.name).collect::<Vec<_>>().join(", "))),
    }
}
/// The laws are followed for some years; before and after it is not known how they were or will be.
pub fn covered(cx: &mut Cx, y: i64) -> R<()> {
    if feast::YEARS.contains(&y) { Ok(()) } else { cx.refuse(No::Unsupported, say!("Public holidays are here for the years {a} to {b}, by the laws of 2026", a = *feast::YEARS.start(), b = *feast::YEARS.end())) }
}
pub fn public_holidays(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, y) = (land(cx, a[0].as_str().unwrap_or(""))?, year(cx, &a[1])?);
    covered(cx, y)?;
    cx.spend(20_000)?;
    crate::day::source(cx, l.law, "which days are holidays");
    cx.note(say!("In {l}, by {law}, as it stands in 2026. {but}", l = l.name, law = l.law, but = l.but));
    let mut v = vec![];
    for (name, n, off) in l.year(y) {
        if date(n)[0] == y {
            v.push((n, rule(name, day(n))));
        }
        if off != n && date(off)[0] == y {
            v.push((off, rule(format!("day off for {name}"), day(off))));
        }
    }
    v.sort_by_key(|x| x.0);
    done(Expr::list(v.into_iter().map(|x| x.1).collect()))
}
pub fn is_holiday(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, n) = (land(cx, a[1].as_str().unwrap_or(""))?, get(&a[0]).0);
    covered(cx, date(n)[0])?;
    crate::day::source(cx, l.law, "which days are holidays");
    cx.note(say!("In {l}, by {law}, as it stands in 2026. {but}", l = l.name, law = l.law, but = l.but));
    let found = l.year(date(n)[0]).into_iter().find(|d| d.1 == n || d.2 == n);
    done(Expr::str(match found {
        Some((name, on, _)) if on == n => format!("yes, {name}"),
        Some((name, ..)) => format!("yes, the day off for {name}"),
        None => "no".to_string(),
    }))
}
pub fn ramadan(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    let h = islamic(number(y, 1, 1))[0];
    let v: Vec<i64> = (h..h + 3).filter(|h| date(from_islamic(*h, 9, 1))[0] == y).collect();
    if y < 622 || v.is_empty() {
        return cx.refuse(No::Undefined, say!("No Ramadan begins in {y}", y));
    }
    cx.note(TABLES);
    done(Expr::list(v.into_iter().flat_map(|h| [rule("first day", day(from_islamic(h, 9, 1))), rule("last day", day(from_islamic(h, 10, 1) - 1))]).collect()))
}
pub fn passover(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    cx.note("Passover begins at sunset on this evening. The first full day is the next one, and there are seven of them, or eight outside Israel");
    done(day(within(cx, from_hebrew(y + 3760, "Nisan", 14))?))
}
pub fn advent(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    let last = feast::from(number(y, 12, 18), 6);
    done(Expr::list((0..4).rev().map(|k| day(last - 7 * k)).collect()))
}
pub fn leap_year(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    done(Expr::bool(leap(y)))
}
/// The name of a month, for a question.
pub fn read_month(t: &str) -> Option<Expr> {
    month(&fold(t.trim())).map(Expr::from)
}
