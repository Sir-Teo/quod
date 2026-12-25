//! The table of events and its days. The language reads it as a table of facts; the lists here need all of its rows.
use quod_area::{flate, fold, pack, Cx, No, Pack, Say, R};
use quod_expr::{Expr, Source};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

pub static EVENTS: Pack = pack!("events.pack");

pub struct Event {
    pub key: &'static str,
    /// The first day and, if it was longer, the last one, as they stand in the table.
    pub days: &'static str,
    pub place: &'static str,
    pub sort: &'static str,
    pub result: &'static str,
    pub about: &'static str,
    /// What it was a part of, with bars between.
    pub part: &'static str,
    pub note: &'static str,
}
/// The rows, the best known first: three lengths, the head, the marks, and the rest compressed (crates/quod-data).
pub fn all() -> &'static [Event] {
    static ALL: OnceLock<Vec<Event>> = OnceLock::new();
    ALL.get_or_init(|| {
        let b = EVENTS.bytes();
        let n = |k: usize| u32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]) as usize;
        let (long, head, marks) = (n(12), n(16), n(20));
        let text = flate::inflate(&b[24 + head + marks..], long - head).ok().and_then(|t| String::from_utf8(t).ok()).unwrap_or_default();
        String::leak(text).lines().filter_map(|l| match l.split('\t').collect::<Vec<&'static str>>()[..] {
            [key, _, days, place, sort, result, about, part, note, ..] => Some(Event { key, days, place, sort, result, about, part, note }),
            _ => None,
        }).collect()
    })
}
/// The event that a value of the table stands for.
pub fn event(cx: &Cx, e: &Expr) -> R<&'static Event> {
    static BY: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    let by = BY.get_or_init(|| all().iter().enumerate().map(|(k, e)| (e.key, k)).collect());
    match e.args().get(1).and_then(Expr::as_str).and_then(|k| by.get(k)) {
        Some(k) => Ok(&all()[*k]),
        None => cx.refuse(No::Input, "This is no event of the table"),
    }
}
pub fn cite(cx: &mut Cx) {
    let mut s = Source::new("Wikipedia, dates and descriptions of its articles, 3 December 2026", "events chosen by the number of languages with an article; the best known were compared with a list by hand");
    (s.licence, s.retrieved) = ("CC BY-SA 4.0".into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}
pub fn rule(a: impl Into<String>, b: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(a.into()), b])
}
pub fn note(cx: &mut Cx, t: impl Into<String>) {
    cx.note(Say::raw(t.into()));
}

// ---------- days ----------

pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/// A day as far as it is known: 0 for a month or day that is not. Years before the first are -1 for 1 BC.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct When {
    pub y: i64,
    pub m: i64,
    pub d: i64,
}
/// `14 October 1066`, `April 1564`, `about 1450`, `15 March 44 BC`; and with the day by our calendar behind it where the
/// Julian one was still in use after 1582, `27 June 1709 old style (8 July 1709)`. The last one is whether it is "about".
pub fn when(t: &str) -> Option<(When, Option<When>, bool)> {
    let (about, t) = t.strip_prefix("about ").map_or((false, t), |t| (true, t));
    if let Some((a, b)) = t.split_once(" old style (") {
        return Some((when(a)?.0, Some(when(b.trim_end_matches(')'))?.0), about));
    }
    let (t, before) = t.strip_suffix(" BC").map_or((t, false), |t| (t, true));
    let w: Vec<&str> = t.split(' ').collect();
    let month = |m: &str| MONTHS.iter().position(|n| *n == m).map(|k| k as i64 + 1);
    let (y, m, d) = match w[..] {
        [y] => (y, 0, 0),
        [m, y] => (y, month(m)?, 0),
        [d, m, y] => (y, month(m)?, d.parse().ok()?),
        _ => return None,
    };
    let y: i64 = y.parse().ok()?;
    Some((When { y: if before { -y } else { y }, m, d }, None, about))
}
/// A day by the calendar that it is counted in: ours after 1582, whatever people wrote then.
pub struct Span {
    pub from: When,
    pub to: When,
    pub about: bool,
    pub one: bool,
}
impl Event {
    pub fn ends(&self) -> (&'static str, &'static str) {
        self.days.split_once(" to ").unwrap_or((self.days, self.days))
    }
    pub fn span(&self) -> Span {
        let (a, b) = self.ends();
        let get = |t| when(t).map_or((When { y: 0, m: 0, d: 0 }, false), |(w, x, a)| (x.unwrap_or(w), a));
        let ((from, p), (to, q)) = (get(a), get(b));
        Span { from, to, about: p || q, one: a == b }
    }
}
/// Full years from one day to another: the least and the most that the dates allow. There was no year 0.
pub fn years(a: When, b: When) -> (i64, i64) {
    let n = b.y - a.y - (a.y < 0 && b.y > 0) as i64;
    let open = a.m == 0 || b.m == 0 || a.m == b.m && (a.d == 0 || b.d == 0);
    if open { ((n - 1).max(0), n) } else { let n = n - ((b.m, b.d) < (a.m, a.d)) as i64; (n, n) }
}
/// Days from one to the next, by the Gregorian calendar; one by the Julian is given with its own rule.
pub fn count(w: When) -> i64 {
    let (y, m, d) = (w.y + (w.y < 0) as i64, w.m.max(1), w.d.max(1));
    let y = y - (m < 3) as i64;
    let leap = if (w.y, w.m, w.d) < (1582, 10, 15) { -2 } else { y.div_euclid(400) - y.div_euclid(100) };
    365 * y + y.div_euclid(4) + leap + (153 * ((m + 9) % 12) + 2) / 5 + d
}
/// A place on a line of years, for pictures and for the order.
pub fn place(w: When) -> f64 {
    (w.y + (w.y < 0) as i64) as f64 + (w.m.max(1) - 1) as f64 / 12.0 + w.d as f64 / 372.0
}
pub fn year(y: i64) -> String {
    if y < 0 { format!("{} BC", -y) } else { y.to_string() }
}
pub fn show(w: When) -> String {
    match (w.m, w.d) {
        (0, _) => year(w.y),
        (m, 0) => format!("{} {}", MONTHS[m as usize - 1], year(w.y)),
        (m, d) => format!("{d} {} {}", MONTHS[m as usize - 1], year(w.y)),
    }
}
/// `116 years, 4 months and 25 days` from the parts that are known, or `about 80 years`.
pub fn length(s: &Span) -> String {
    let (a, b) = (s.from, s.to);
    let n = |k: i64, one: &str| if k == 1 { format!("1 {one}") } else { format!("{k} {one}s") };
    if s.about { return format!("about {}", n(years(When { m: 0, d: 0, ..a }, When { m: 0, d: 0, ..b }).1.max(1), "year")) }
    if a.m == 0 || b.m == 0 {
        return match years(a, b).1 { 0 => "less than a year".into(), k => format!("about {}", n(k, "year")) };
    }
    if a.d == 0 || b.d == 0 {
        let k = 12 * (b.y - a.y - (a.y < 0 && b.y > 0) as i64) + b.m - a.m;
        return if k < 1 { "less than a month".into() } else if k < 24 { format!("about {}", n(k, "month")) } else { format!("about {} and {}", n(k / 12, "year"), n(k % 12, "month")) };
    }
    let days = count(b) - count(a) + 1;
    if days < 100 { return n(days, "day") }
    let mut k = 12 * (b.y - a.y - (a.y < 0 && b.y > 0) as i64) + b.m - a.m - (b.d < a.d) as i64;
    k = k.max(0);
    let v: Vec<String> = [(k / 12, "year"), (k % 12, "month")].into_iter().filter(|x| x.0 > 0).map(|(k, u)| n(k, u)).collect();
    format!("{} ({} days)", v.join(" and "), days)
}
/// `56 or 57`, `57`, for years between two moments.
pub fn between(a: When, b: When) -> Expr {
    match years(a, b) {
        (x, y) if x == y => Expr::from(y),
        (x, y) => Expr::str(format!("{x} or {y}")),
    }
}

// ---------- as they are typed ----------

fn numbers(e: &Expr) -> Option<Vec<i64>> {
    e.is_list().then(|| (0..e.len()).map(|k| e.at(k)?.as_i64()).collect::<Option<Vec<_>>>())?
}
/// A moment of the area people: `{1862}`, `{1776, 7, 4}`, `{-44}`.
pub fn moment(e: &Expr) -> When {
    let v = numbers(e).or(e.as_i64().map(|y| vec![y])).unwrap_or_default();
    When { y: v.first().copied().unwrap_or(0), m: v.get(1).copied().unwrap_or(0), d: v.get(2).copied().unwrap_or(0) }
}
/// The day on which somebody asks, or another one that was given.
pub fn on(cx: &mut Cx, e: &Expr) -> R<When> {
    match cx.value(e)?.args().first().and_then(numbers).as_deref() {
        Some([y, m, d, ..]) => Ok(When { y: *y, m: *m, d: *d }),
        _ => cx.refuse(No::Input, "Give a day, such as 1 May 2027"),
    }
}
/// A day or a month of one year, as the area people reads and writes them. A bare year is a [`read_time`].
pub fn read_day(t: &str) -> Option<Expr> {
    let t = fold(t).replace([',', '?'], " ").replace(" of ", " ");
    let w: Vec<&str> = t.split_whitespace().filter(|w| *w != "the").collect();
    let (w, before) = match w.split_last()? { (&("bc" | "bce"), w) => (w.to_vec(), true), (&("ad" | "ce"), w) => (w.to_vec(), false), _ => (w, false) };
    let month = |m: &str| MONTHS.iter().position(|n| { let n = n.to_lowercase(); n == m || m.len() >= 3 && n[..3] == *m.trim_end_matches('.') }).map(|k| k as i64 + 1);
    let day = |d: &str| ["st", "nd", "rd", "th"].iter().find_map(|e| d.strip_suffix(e)).unwrap_or(d).parse::<i64>().ok().filter(|d| (1..=31).contains(d));
    let (y, m, d) = match w[..] {
        // `november 11` is a day, not the year 11
        [m, y] => (number(y).filter(|y| *y > 31)?, month(m)?, None),
        [a, b, y] => match month(a) { Some(m) => (number(y)?, m, Some(day(b)?)), None => (number(y)?, month(b)?, Some(day(a)?)) },
        [one] => match one.split('-').collect::<Vec<_>>()[..] { [y, m, d] if y.len() == 4 => (number(y)?, m.parse().ok()?, Some(d.parse().ok()?)), _ => return None },
        _ => return None,
    };
    let e = Expr::ints([Some(if before { -y } else { y }), Some(m), d].into_iter().flatten().collect());
    is_day(&e).then_some(e)
}
pub fn is_day(e: &Expr) -> bool {
    let long = |y: i64, m: i64| match m { 2 => 28 + (y % 4 == 0 && (y % 100 != 0 || y % 400 == 0 || y < 1583)) as i64, 4 | 6 | 9 | 11 => 30, _ => 31 };
    matches!(numbers(e).as_deref(), Some([y, m, d @ ..]) if *y != 0 && y.abs() < 3000 && (1..=12).contains(m) && match d { [] => true, [d] => (1..=long(*y, *m)).contains(d), _ => false })
}
pub fn said_day(e: &Expr) -> String {
    show(moment(e))
}
fn number(t: &str) -> Option<i64> {
    t.parse().ok().filter(|n| (1..=2999).contains(n))
}
const ORDER: [&str; 21] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth", "thirteenth", "fourteenth", "fifteenth", "sixteenth", "seventeenth", "eighteenth", "nineteenth", "twentieth", "twenty first"];
/// `19th`, `nineteenth`
fn order(t: &str) -> Option<i64> {
    ["st", "nd", "rd", "th"].iter().find_map(|e| t.strip_suffix(e)?.parse().ok()).filter(|n| (1..=40).contains(n)).or_else(|| ORDER.iter().position(|o| *o == t).map(|k| k as i64 + 1))
}
/// A year, a decade, a century or a span of years as its first and its last year: `1789`, `the 1960s`, `19th century`,
/// `5th century bc`, `1914 to 1945`, `500 bc to 400 bc`.
pub fn read_time(t: &str) -> Option<Expr> {
    let t = fold(t).replace(['\u{2013}', '\u{2014}'], "-").replace("-first", " first").replace("-century", " century");
    let t = t.trim().trim_end_matches('?').trim();
    let t = t.strip_prefix("the ").unwrap_or(t);
    let t = t.strip_prefix("year ").or(t.strip_prefix("years ")).unwrap_or(t);
    let (t, before) = [" bc", " bce"].iter().find_map(|e| t.strip_suffix(e)).map_or((t.strip_suffix(" ad").or(t.strip_suffix(" ce")).unwrap_or(t), false), |t| (t, true));
    let made = |a: i64, b: i64| (a != 0 && b != 0 && a <= b).then(|| Expr::ints(vec![a, b]));
    if let Some(c) = t.strip_suffix(" century").and_then(order) {
        return if before { made(-100 * c, -100 * c + 99) } else { made(100 * c - 99, 100 * c) };
    }
    if let Some(y) = t.strip_suffix("'s").or(t.strip_suffix('s')).and_then(number).filter(|y| y % 10 == 0 && *y > 99) {
        let n = if y % 100 == 0 { 99 } else { 9 };
        return if before { made(-y - n, -y) } else { made(y, y + n) };
    }
    if let Some(y) = number(t) { return made(if before { -y } else { y }, if before { -y } else { y }) }
    let t = t.strip_prefix("from ").or(t.strip_prefix("between ")).unwrap_or(t);
    let (a, b) = [" to ", " until ", " and ", " - ", "-"].iter().find_map(|w| t.split_once(w))?;
    let (a, early) = a.trim().strip_suffix(" bc").map_or((a.trim(), before), |a| (a, true));
    let (a, b) = (number(a)?, number(b.trim())?);
    // 1939-45
    let b = if b < 100 && a > 999 && !early { a - a % 100 + b } else { b };
    made(if early { -a } else { a }, if before { -b } else { b })
}
pub fn is_time(e: &Expr) -> bool {
    matches!(numbers(e).as_deref(), Some([a, b]) if *a != 0 && *b != 0 && a <= b && a.abs() < 5000 && b.abs() < 5000)
}
pub fn time(e: &Expr) -> [i64; 2] {
    numbers(e).and_then(|v| v.try_into().ok()).unwrap_or([0, 0])
}
pub fn said_time(e: &Expr) -> String {
    match time(e) {
        [a, b] if a == b => year(a),
        [a, b] if a > 0 && a % 100 == 1 && b == a + 99 => format!("the {} century", nth(b / 100)),
        [a, b] if a < 0 && a % 100 == 0 && b == a + 99 => format!("the {} century BC", nth(-a / 100)),
        [a, b] => format!("{} to {}", year(a), year(b)),
    }
}
pub fn nth(n: i64) -> String {
    let e = match (n % 10, n % 100) { (_, 11..=13) => "th", (1, _) => "st", (2, _) => "nd", (3, _) => "rd", _ => "th" };
    format!("{n}{e}")
}
const SORTS: &[(&str, &str)] = &[("battle", "battles|battle|sieges|siege"), ("war", "wars|war|conflicts|conflict"), ("revolution", "revolutions|revolution|coups"), ("treaty", "treaties|treaty|peace treaties|agreements"), ("state", "empires|empire|states|dynasties|dynasty|kingdoms|former countries|historical countries"), ("disaster", "disasters|disaster|catastrophes|catastrophe|earthquakes"), ("age", "ages|eras|periods|historical periods"), ("all", "events|event|historical events|historic events|important events|major events|main events|history|everything")];
pub fn read_sort(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["the ", "famous ", "important ", "major ", "big ", "great ", "main ", "biggest ", "most important "].iter().fold(t.as_str(), |t, w| t.strip_prefix(w).unwrap_or(t));
    SORTS.iter().find(|s| s.1.split('|').any(|n| n == t)).map(|s| Expr::str(s.0))
}
pub fn is_sort(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SORTS.iter().any(|s| s.0 == t))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_row_can_be_read() {
        let bad: Vec<_> = all().iter().filter(|e| { let (a, b) = e.ends(); when(a).is_none() || when(b).is_none() || { let s = e.span(); s.from > s.to && s.from.y != s.to.y } }).map(|e| e.key).collect();
        assert!(all().len() > 1000 && bad.is_empty(), "{bad:?}");
        assert!(all().iter().all(|e| SORTS.iter().any(|s| s.0 == e.sort) || e.sort == "event"));
    }
    #[test]
    fn times_as_they_are_typed() {
        for (t, a, b) in [("1789", 1789, 1789), ("the 1960s", 1960, 1969), ("the 1800s", 1800, 1899), ("19th century", 1801, 1900), ("the fifth century bc", -500, -401), ("1914 to 1945", 1914, 1945), ("1939-45", 1939, 1945), ("500 bc to 400 bc", -500, -400), ("50 bc to 20", -50, 20), ("44 BC", -44, -44)] {
            assert_eq!(read_time(t).map(|e| time(&e)), Some([a, b]), "{t}");
        }
        assert!(["1945 to 1939", "a century", "0", "1965s", "9 november"].iter().all(|t| read_time(t).is_none()));
        assert_eq!(said_time(&Expr::ints(vec![1801, 1900])), "the 19th century");
    }
    #[test]
    fn days_as_they_are_typed() {
        for t in ["11 november 1918", "November 11, 1918", "nov 11th 1918", "1918-11-11", "the 11th of november 1918"] {
            assert_eq!(read_day(t).map(|e| said_day(&e)).as_deref(), Some("11 November 1918"), "{t}");
        }
        assert_eq!(read_day("march 44 bc").map(|e| said_day(&e)).as_deref(), Some("March 44 BC"));
        assert!(["1918", "11 november", "31 june 1900", "may", "november 11"].iter().all(|t| read_day(t).is_none()));
    }
    #[test]
    fn lengths() {
        let l = |t: &'static str| { let e = Event { key: "", days: t, place: "", sort: "", result: "", about: "", part: "", note: "" }; length(&e.span()) };
        assert_eq!(l("1 July 1863 to 3 July 1863"), "3 days");
        assert_eq!(l("1 September 1939 to 2 September 1945"), "6 years (2194 days)");
        assert_eq!(l("264 BC to 241 BC"), "about 23 years");
        assert_eq!(l("27 BC to 476"), "about 502 years");
        assert_eq!(l("about 1350 to about 1600"), "about 250 years");
        // The calendar changed between the two days: the 4th of October 1582 was followed by the 15th
        assert_eq!(l("4 October 1582 to 15 October 1582"), "2 days");
    }
}
