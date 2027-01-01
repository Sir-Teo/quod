//! A day as text, and the parts of it by name.
use crate::day::*;
use crate::zone;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;

/// The forms with a name, and what they are made of.
const FORMS: &[(&str, &str)] = &[
    ("Date", "DayNameShort| |DayShort| |MonthNameShort| |Year"), ("DateShort", "DayNameShort| |DayShort| |MonthNameShort| |Year"), ("DateLong", "DayName|, |DayShort| |MonthName| |Year"),
    ("DateTime", "DayNameShort| |DayShort| |MonthNameShort| |Year| |Time"), ("DateTimeShort", "DayNameShort| |DayShort| |MonthNameShort| |Year| |Hour|:|Minute"), ("Time", "Hour|:|Minute|:|Second"), ("TimeShort", "Hour|:|Minute"),
    ("ISODate", "Year|-|Month|-|Day"), ("ISODateTime", "Year|-|Month|-|Day|T|Hour|:|Minute|:|Second"), ("ISOWeekDate", "ISOWeekYear|-W|Week|-|ISOWeekDay"), ("ISOOrdinalDate", "Year|-|DayOfYear"),
    ("ISOWeek", "ISOWeekYear|-W|Week"), ("MonthYear", "MonthName| |Year"), ("YearMonth", "Year|-|Month"),
];
/// One part of a day: as text, and as a number where it is one.
fn part(e: &Expr, name: &str) -> Option<(String, Option<i64>)> {
    let (n, s) = get(e);
    let ([y, m, d], s) = (date(n), s.unwrap_or(0));
    let (h, w, [wy, wk]) = (s / 3600, weekday(n), week(n));
    let first = number(y, 1, 1);
    let (month, name_of) = (MONTHS[m as usize - 1], WEEKDAYS[w as usize]);
    let num = |x: i64, wide: usize| Some((format!("{x:0wide$}"), Some(x)));
    let text = |t: &str| Some((t.to_string(), None));
    match name {
        "Year" => num(y, 4),
        "YearShort" => num(y % 100, 2).map(|x| (x.0, Some(y % 100))),
        "Quarter" => num((m + 2) / 3, 1),
        "QuarterName" => Some((format!("Quarter {}", (m + 2) / 3), None)),
        "QuarterNameShort" => Some((format!("Q{}", (m + 2) / 3), None)),
        "Month" => num(m, 2),
        "MonthShort" => num(m, 1),
        "MonthName" => text(month),
        "MonthNameShort" => text(&month[..3]),
        "MonthNameInitial" => text(&month[..1]),
        "Day" => num(d, 2),
        "DayShort" => num(d, 1),
        "DayName" | "Weekday" => text(name_of),
        "DayNameShort" => text(&name_of[..3]),
        "DayNameInitial" => text(&name_of[..1]),
        "DayOfYear" | "ISOYearDay" => num(n - first + 1, 3),
        "Week" | "ISOWeek" | "ISOWeekNumber" => num(wk, 2),
        "WeekShort" => num(wk, 1),
        "ISOWeekYear" => num(wy, 4),
        "ISOWeekDay" => num(w + 1, 1),
        "DaysInMonth" => num(days(y, m), 1),
        "DaysInYear" => num(365 + leap(y) as i64, 1),
        "Hour" | "Hour24" => num(h, 2),
        "HourShort" | "Hour24Short" => num(h, 1),
        "Hour12" => num((h + 11) % 12 + 1, 2),
        "Hour12Short" => num((h + 11) % 12 + 1, 1),
        "AMPM" => text(if h < 12 { "AM" } else { "PM" }),
        "AMPMLowerCase" => text(if h < 12 { "am" } else { "pm" }),
        "Minute" => num(s / 60 % 60, 2),
        "MinuteShort" => num(s / 60 % 60, 1),
        "Second" => num(s % 60, 2),
        "SecondShort" => num(s % 60, 1),
        "Millisecond" => num(0, 3),
        "Era" => text("CE"),
        "TimeZone" | "TimeZoneName" => zone(e).and_then(text),
        "CalendarType" => text("Gregorian"),
        _ => None,
    }
}
const PARTS: &str = "Year, Quarter, Month, MonthName, Week, Day, DayName, DayOfYear, Hour, Minute and Second, each also with Short behind it where that is different";
/// The day in the form that a list of parts and texts gives.
fn written(cx: &mut Cx, e: &Expr, parts: &[&str]) -> String {
    let mut out = String::new();
    for p in parts {
        if let Some((t, _)) = part(e, p) {
            out += &t;
        } else if let Some((_, f)) = FORMS.iter().find(|f| f.0 == *p) {
            out += &written(cx, e, &f.split('|').collect::<Vec<_>>());
        } else {
            // A word such as Mnth is most likely a slip
            if p.len() > 3 && p.starts_with(|c: char| c.is_ascii_uppercase()) && p.chars().all(|c| c.is_ascii_alphanumeric()) {
                cx.note(say!("{p} is no part of a date that is known here, so it stands as it was written", p = p.to_string()));
            }
            out += p;
        }
    }
    out
}
pub fn date_string(cx: &mut Cx, a: &[Expr]) -> R {
    let timed = get(&a[0]).1.is_some();
    let t = if a[1].is_sym("Automatic") {
        written(cx, &a[0], &[if timed { "DateTime" } else { "Date" }])
    } else if let Some(f) = a[1].as_str() {
        if part(&a[0], f).is_none() && !FORMS.iter().any(|x| x.0 == f) {
            return cx.refuse(No::Input, say!("{f} is no form of a date that is known here. There are {all}, and a list of parts and texts in braces, such as \"Day\", \"/\", \"Month\", \"/\", \"Year\". The parts are {parts}", f = f.to_string(), all = FORMS.iter().map(|f| f.0).collect::<Vec<_>>().join(", "), parts = PARTS));
        }
        written(cx, &a[0], &[f])
    } else {
        let Some(v) = a[1].is_list().then(|| a[1].args().iter().map(Expr::as_str).collect::<Option<Vec<_>>>()).flatten() else {
            return cx.refuse(No::Input, "The form is a name such as \"ISODate\", or a list of parts and texts in braces, such as \"Day\", \"/\", \"Month\", \"/\", \"Year\"");
        };
        written(cx, &a[0], &v)
    };
    Ok(Out::Done(Expr::str(t)))
}
pub fn date_value(cx: &mut Cx, a: &[Expr]) -> R {
    let one = |cx: &mut Cx, p: &Expr| match p.as_str().and_then(|p| part(&a[0], p)) {
        Some((_, Some(n))) => Ok(Expr::from(n)),
        Some((t, None)) => Ok(Expr::str(t)),
        None => cx.refuse(No::Input, say!("{p} is no part of a date that is known here. There are {all}", p, all = PARTS)),
    };
    if !a[1].is_list() {
        return one(cx, &a[1]).map(Out::Done);
    }
    let v: Vec<Expr> = a[1].args().iter().map(|p| one(cx, p)).collect::<R<_>>()?;
    Ok(Out::Done(Expr::list(v)))
}

// ---------- by the names that people have for forms ----------

const CALLED: &[(&str, &str)] = &[
    ("iso|iso 8601|iso8601|yyyy-mm-dd|international|ansi", "Year|-|Month|-|Day"), ("us|american|usa|mm/dd/yyyy|month day year|united states", "Month|/|Day|/|Year"), ("uk|british|european|dd/mm/yyyy|english|day month year", "Day|/|Month|/|Year"),
    ("german|dd.mm.yyyy|swiss|austrian", "Day|.|Month|.|Year"), ("dutch|dd-mm-yyyy|dashed", "Day|-|Month|-|Year"), ("yyyy/mm/dd|japanese", "Year|/|Month|/|Day"), ("yyyymmdd|iso basic|compact", "Year|Month|Day"), ("mm-dd-yyyy", "Month|-|Day|-|Year"),
    ("mm/dd/yy", "Month|/|Day|/|YearShort"), ("dd/mm/yy", "Day|/|Month|/|YearShort"), ("long", "DayName|, |DayShort| |MonthName| |Year"), ("iso week|week date|iso week date", "ISOWeekDate"), ("ordinal|iso ordinal|julian day of year", "ISOOrdinalDate"),
];
/// `iso format`, `dd/mm/yyyy`, `words`
pub fn read_form(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["an ", "a ", "the "].iter().find_map(|p| t.strip_prefix(p)).unwrap_or(&t);
    let t = [" date format", " date style", " format", " style", " notation", " date"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(t);
    (t == "words" || t == "full words" || CALLED.iter().any(|c| c.0.split('|').any(|n| n == t))).then(|| Expr::str(t))
}
pub fn is_form(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_form(t).is_some())
}
const SMALL: [&str; 20] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
fn cardinal(n: i64) -> String {
    match n { 0..=19 => SMALL[n as usize].into(), _ => TENS[(n / 10) as usize].to_string() + &if n % 10 == 0 { String::new() } else { format!("-{}", SMALL[(n % 10) as usize]) } }
}
fn ordinal(n: i64) -> String {
    let t = cardinal(n);
    let (head, last) = t.rsplit_once('-').map_or((String::new(), t.as_str()), |(a, b)| (format!("{a}-"), b));
    head + &match last { "one" => "first".into(), "two" => "second".into(), "three" => "third".into(), "five" => "fifth".into(), "eight" => "eighth".into(), "nine" => "ninth".into(), "twelve" => "twelfth".into(), l if l.ends_with('y') => format!("{}ieth", &l[..l.len() - 1]), l => format!("{l}th") }
}
/// "nineteen ninety-nine", "two thousand and seven", "twenty twenty-seven"
fn year_words(y: i64) -> String {
    match (y / 1000, y / 100 % 10, y % 100) {
        (0, 0, r) => cardinal(r),
        (t, 0, r) if t > 0 => format!("{} thousand{}", cardinal(t), match r { 0 => String::new(), r => format!(" and {}", cardinal(r)) }),
        (_, _, 0) => format!("{} hundred", cardinal(y / 100)),
        (_, _, r @ 1..=9) => format!("{} oh {}", cardinal(y / 100), cardinal(r)),
        (_, _, r) => format!("{} {}", cardinal(y / 100), cardinal(r)),
    }
}
pub fn date_as(cx: &mut Cx, a: &[Expr]) -> R {
    let form = a[1].as_str().and_then(read_form);
    let form = form.as_ref().and_then(Expr::as_str).unwrap_or("iso");
    if form.ends_with("words") {
        let [y, m, d] = date(get(&a[0]).0);
        return Ok(Out::Done(Expr::str(format!("the {} of {}, {}", ordinal(d), MONTHS[m as usize - 1], year_words(y)))));
    }
    let f = CALLED.iter().find(|c| c.0.split('|').any(|n| n == form)).map_or("ISODate", |c| c.1);
    let t = written(cx, &a[0], &f.split('|').collect::<Vec<_>>());
    Ok(Out::Done(Expr::str(t)))
}
/// Is there such a day? With the reason if not.
pub fn valid(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    Ok(Out::Done(Expr::str(match read_day(t) {
        Some(d) if matches!(d.args(), [v] if v.is_list()) => { cx.note(say!("It is {d}", d)); "yes" }
        Some(d) if matches!(d.args(), [v] if v.as_str().is_some()) && crate::other::is(t) => { cx.value(&d)?; "yes" }
        _ => { let why = fault(t); if why.pattern.contains("no such day") || why.pattern.contains("mistaken") { cx.note(why); "no" } else { return cx.refuse(No::Input, why) } }
    })))
}
pub fn quarter(cx: &mut Cx, a: &[Expr]) -> R {
    let [y, m, _] = date(get(&a[0]).0);
    let q = (m + 2) / 3;
    cx.note(say!("From {a} to {b} {y}", a = MONTHS[3 * q as usize - 3], b = MONTHS[3 * q as usize - 1], y));
    Ok(Out::Done(Expr::from(q)))
}
/// The moment of a value on the clocks of a place as universal time.
pub fn universal(cx: &mut Cx, e: &Expr) -> R<Option<i64>> {
    let (Some(z), (n, Some(s))) = (zone(e).map(Expr::str), get(e)) else { return Ok(None) };
    let p = zone::place(cx, &z)?;
    zone::sourced(cx, date(n)[0])?;
    crate::world::moment_of(cx, &p, n * DAY + s).map(Some)
}
