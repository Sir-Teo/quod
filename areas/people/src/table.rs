//! The table of people and its dates. The language reads it as a table of facts; the lists here need all of its rows.
use quod_area::{flate, fold, pack, say, Cx, No, Pack, Say, R};
use quod_expr::{Expr, Source};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

pub static PEOPLE: Pack = pack!("people.pack");
/// The day on which the tables were made.
pub const MADE: [i64; 3] = [2026, 12, 25];
const WIKIDATA: &str = "Wikidata, people chosen by the number of languages with an article, December 2026";

pub struct Person {
    pub key: &'static str,
    pub born: &'static str,
    pub died: &'static str,
    pub from: &'static str,
    pub job: &'static str,
    pub about: &'static str,
}
/// The rows, the best known first: three lengths, the head, the marks, and the rest compressed (crates/quod-data).
pub fn all() -> &'static [Person] {
    static ALL: OnceLock<Vec<Person>> = OnceLock::new();
    ALL.get_or_init(|| {
        let b = PEOPLE.bytes();
        let n = |k: usize| u32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]) as usize;
        let (long, head, marks) = (n(12), n(16), n(20));
        let text = flate::inflate(&b[24 + head + marks..], long - head).ok().and_then(|t| String::from_utf8(t).ok()).unwrap_or_default();
        String::leak(text).lines().filter_map(|l| match l.split('\t').collect::<Vec<&'static str>>()[..] {
            [key, _, born, died, from, _, job, about, ..] => Some(Person { key, born, died, from, job, about }),
            _ => None,
        }).collect()
    })
}
pub fn at(key: &str) -> Option<&'static Person> {
    static BY: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    BY.get_or_init(|| all().iter().enumerate().map(|(k, p)| (p.key, k)).collect()).get(key).map(|k| &all()[*k])
}
/// The person that a value of the table stands for.
pub fn person(cx: &Cx, e: &Expr) -> R<&'static Person> {
    match e.args().get(1).and_then(Expr::as_str).and_then(at) {
        Some(p) => Ok(p),
        None => cx.refuse(No::Input, "This is nobody in the table of people"),
    }
}
pub fn cite(cx: &mut Cx, name: &str) {
    let mut s = Source::new(name, "");
    (s.licence, s.retrieved) = ("CC0 1.0".into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}
pub fn wikidata(cx: &mut Cx) {
    cite(cx, WIKIDATA);
}
pub fn rule(a: impl Into<String>, b: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(a.into()), b])
}

// ---------- dates ----------

pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/// A day as far as it is known: 0 for a month or day that is not. Years before the first are -1 for 1 BC.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct When {
    pub y: i64,
    pub m: i64,
    pub d: i64,
}
/// `7 November 1867`, `April 1564`, `about 1450`, `15 March 44 BC`. Behind a day of the Julian calendar after 1582 stands
/// the same day by ours, `25 December 1642 old style (4 January 1643)`: both, in this order.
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
/// Two dates by one calendar, if one of them is known in both.
pub fn alike(a: &str, b: &str) -> Option<(When, When, bool)> {
    let ((a, x, p), (b, y, q)) = (when(a)?, when(b)?);
    Some(match (x, y) {
        (Some(x), None) => (x, b, p || q),
        (None, Some(y)) if a.y > 1582 => (a, y, p || q),
        _ => (a, b, p || q),
    })
}
/// Full years from one day to another: the least and the most that the dates allow. There was no year 0.
pub fn years(a: When, b: When) -> (i64, i64) {
    let n = b.y - a.y - (a.y < 0 && b.y > 0) as i64;
    let open = a.m == 0 || b.m == 0 || a.m == b.m && (a.d == 0 || b.d == 0);
    if open { (n - 1, n) } else { let n = n - ((b.m, b.d) < (a.m, a.d)) as i64; (n, n) }
}
/// Days from one to the next, by the calendar that begins its years in March. What is not known counts as the middle.
pub fn count(w: When) -> i64 {
    let (y, m, d) = (w.y + (w.y < 0) as i64, if w.m == 0 { 7 } else { w.m }, if w.d == 0 { 15 } else { w.d });
    let y = y - (m < 3) as i64;
    365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * ((m + 9) % 12) + 2) / 5 + d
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
/// The year of a date, with "about" if it is one.
pub fn only_year(t: &str) -> String {
    when(t).map_or(String::new(), |(w, _, about)| format!("{}{}", if about { "about " } else { "" }, year(w.y)))
}

// ---------- as they are typed ----------

/// 3, 3rd
fn day(t: &str) -> Option<i64> {
    let t = ["st", "nd", "rd", "th"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(t);
    t.parse().ok().filter(|d| (1..=31).contains(d))
}
fn month(t: &str) -> Option<i64> {
    let t = t.trim_end_matches('.');
    (t.len() > 2).then(|| MONTHS.iter().position(|m| { let m = m.to_lowercase(); m == t || t == &m[..3] || t == "sept" && m == "september" })).flatten().map(|k| k as i64 + 1)
}
/// The numbers of a year, a month or a day: `1862`, `march 1862`, `4 july 1776`, `july 4, 1776`, `1776-07-04`, `44 bc`.
fn moment(t: &str) -> Option<Vec<i64>> {
    let t = fold(t).replace(',', " ");
    let t = t.trim().trim_end_matches('?').trim().trim_start_matches("the year ");
    let (t, before) = t.strip_suffix(" bc").or(t.strip_suffix(" bce")).map_or((t.strip_suffix(" ad").unwrap_or(t), false), |t| (t, true));
    let y = |t: &str| t.parse::<i64>().ok().filter(|y| (1..=2999).contains(y) && t.len() < 5).map(|y| if before { -y } else { y });
    let w: Vec<&str> = t.split(|c: char| c.is_whitespace() || c == '-').filter(|w| !w.is_empty() && *w != "of").collect();
    let v = match w[..] {
        [a] => vec![y(a)?],
        // "april 23" is a day without a year
        [a, b] if before || b.len() > 2 => vec![y(b)?, month(a)?],
        [a, b, c] if a.len() == 4 && y(a).is_some() => vec![y(a)?, b.parse().ok()?, day(c)?],
        [a, b, c] => vec![y(c)?, month(a).or(month(b))?, day(b).or(day(a))?],
        _ => return None,
    };
    is_moment_of(&v).then_some(v)
}
/// From one moment to another: `1939 to 1945`, `1939-1945`, `the 1990s`, `world war 2`.
pub fn read_span(t: &str) -> Option<Expr> {
    let t = fold(t).replace('\u{2013}', "-").replace("second world war", "world war 2").replace("first world war", "world war 1");
    let t = t.trim().trim_end_matches('?').trim();
    let t = t.strip_prefix("the ").unwrap_or(t);
    let list = |a: Vec<i64>, b: Vec<i64>| Expr::list(vec![Expr::ints(a), Expr::ints(b)]);
    let hit = match t {
        "world war 2" | "world war ii" | "world war two" | "ww2" | "wwii" | "ww ii" | "ww 2" => list(vec![1939, 9, 1], vec![1945, 9, 2]),
        "world war 1" | "world war i" | "world war one" | "ww1" | "wwi" | "ww i" | "ww 1" | "great war" => list(vec![1914, 7, 28], vec![1918, 11, 11]),
        _ => match t.strip_suffix("'s").or(t.strip_suffix('s')).and_then(|y| y.parse::<i64>().ok()) {
            Some(y) if y % 10 == 0 && (10..3000).contains(&y) => list(vec![y], vec![y + if y % 100 == 0 { 99 } else { 9 }]),
            _ => {
                let t = t.strip_prefix("from ").or(t.strip_prefix("between ")).unwrap_or(t);
                let (a, b) = [" to ", " until ", " and "].iter().find_map(|w| t.split_once(w)).or_else(|| t.split_once('-').filter(|(a, b)| a.trim().len() == 4 && b.trim().len() == 4))?;
                list(moment(a)?, moment(b)?)
            }
        }
    };
    is_span(&hit).then_some(hit)
}
fn ends(e: &Expr) -> Option<[Vec<i64>; 2]> {
    let [a, b] = e.args() else { return None };
    Some([numbers(a)?, numbers(b)?])
}
pub fn is_span(e: &Expr) -> bool {
    ends(e).is_some_and(|[a, b]| is_moment_of(&a) && is_moment_of(&b) && a <= b)
}
pub fn span(e: &Expr) -> [When; 2] {
    ends(e).unwrap_or_default().map(|v| get(&Expr::ints(v)))
}
pub fn said_span(e: &Expr) -> String {
    let [a, b] = span(e);
    if a.y == 0 { String::new() } else { format!("{} to {}", show(a), show(b)) }
}
fn is_moment_of(v: &[i64]) -> bool {
    let long = |y: i64, m: i64| match m { 2 => 28 + (y % 4 == 0 && (y % 100 != 0 || y % 400 == 0 || y < 1583)) as i64, 4 | 6 | 9 | 11 => 30, _ => 31 };
    match *v {
        [y] => y != 0 && y.abs() < 3000,
        [y, m] => y != 0 && y.abs() < 3000 && (1..=12).contains(&m),
        [y, m, d] => y != 0 && y.abs() < 3000 && (1..=12).contains(&m) && (1..=long(y, m)).contains(&d),
        _ => false,
    }
}
fn numbers(e: &Expr) -> Option<Vec<i64>> {
    e.is_list().then(|| e.args().iter().map(Expr::as_i64).collect::<Option<Vec<_>>>())?
}
pub fn read_moment(t: &str) -> Option<Expr> {
    moment(t).map(Expr::ints)
}
/// `{0}` stands for no moment, where one may be left out.
pub fn is_moment(e: &Expr) -> bool {
    e.as_i64().is_some_and(|y| is_moment_of(&[y])) ||
        numbers(e).is_some_and(|v| is_moment_of(&v) || v == [0])
}
pub fn get(e: &Expr) -> When {
    let v = numbers(e).or(e.as_i64().map(|y| vec![y])).unwrap_or_default();
    When { y: v.first().copied().unwrap_or(0), m: v.get(1).copied().unwrap_or(0), d: v.get(2).copied().unwrap_or(0) }
}
pub fn said_moment(e: &Expr) -> String {
    let w = get(e);
    if w.y == 0 { String::new() } else { show(w) }
}
/// A day that comes every year: `14 march`, `march 14th`, `the 14th of march`.
pub fn read_birthday(t: &str) -> Option<Expr> {
    let t = fold(t);
    let w: Vec<&str> = t.trim().trim_end_matches('?').split_whitespace().filter(|w| !["the", "of"].contains(w)).collect();
    let known = match w.join(" ").trim_end_matches(" day") { "christmas" => Some((12, 25)), "christmas eve" => Some((12, 24)), "new year's" | "new years" | "new year" => Some((1, 1)), "new year's eve" | "new years eve" => Some((12, 31)), "valentine's" | "valentines" => Some((2, 14)), "halloween" => Some((10, 31)), "leap" => Some((2, 29)), _ => None };
    if let Some((m, d)) = known { return Some(Expr::ints(vec![m, d])) }
    let [a, b] = w[..] else { return None };
    let (m, d) = month(a).and_then(|m| Some((m, day(b)?))).or_else(|| Some((month(b)?, day(a)?)))?;
    is_moment_of(&[2000, m, d]).then(|| Expr::ints(vec![m, d]))
}
pub fn is_birthday(e: &Expr) -> bool {
    matches!(numbers(e).as_deref(), Some([m, d]) if is_moment_of(&[2000, *m, *d]))
}
pub fn said_birthday(e: &Expr) -> String {
    numbers(e).filter(|v| v.len() == 2).map_or(String::new(), |v| format!("{} {}", v[1], MONTHS[v[0].clamp(1, 12) as usize - 1]))
}
/// The day on which somebody asks, or another one that was given.
pub fn on(cx: &mut Cx, e: &Expr) -> R<When> {
    match cx.value(e)?.args().first().and_then(numbers).as_deref() {
        Some([y, m, d, ..]) => Ok(When { y: *y, m: *m, d: *d }),
        _ => cx.refuse(No::Input, "Give a day, such as 1 May 2027"),
    }
}
/// The first of many, and a word on the others.
pub fn cut<T>(cx: &mut Cx, v: &mut Vec<T>, n: usize) {
    if v.len() > n {
        let of: Say = say!("{all} in the table; these {n} are written about in the most languages", all = v.len() as i64, n = n as i64);
        cx.note(of);
        v.truncate(n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_as_they_are_kept_and_typed() {
        for t in ["7 November 1867", "April 1564", "1564", "15 March 44 BC"] {
            assert_eq!(show(when(t).unwrap().0), t);
        }
        let (old, new, _) = when("25 December 1642 old style (4 January 1643)").unwrap();
        assert_eq!((show(old), show(new.unwrap())), ("25 December 1642".into(), "4 January 1643".into()));
        for t in ["4 july 1776", "July 4, 1776", "july 4th 1776", "1776-07-04", "the 4th of july 1776"] {
            assert_eq!(moment(t.trim_start_matches("the ")).unwrap(), [1776, 7, 4], "{t}");
        }
        assert!(moment("april 23").is_none() && moment("april 23 bc").is_some() && moment("31 june 1900").is_none() && moment("march").is_none() && moment("0").is_none());
        assert_eq!(moment("44 BC").unwrap(), [-44]);
        assert_eq!(["the 1990s", "1939-1945", "from 1939 to 1945", "WWII"].map(|t| said_span(&read_span(t).unwrap())), ["1990 to 1999", "1939 to 1945", "1939 to 1945", "1 September 1939 to 2 September 1945"]);
        assert!(["1945 to 1939", "1990", "a to b", "1995s"].iter().all(|t| read_span(t).is_none()));
        assert!(read_birthday("30 february").is_none() && read_birthday("29 february").is_some());
    }
    #[test]
    fn ages() {
        let age = |a: &str, b: &str| alike(a, b).map(|(a, b, _)| years(a, b)).unwrap();
        assert_eq!(age("27 January 1756", "5 December 1791"), (35, 35));
        assert_eq!(age("14 March 1879", "14 March 1955"), (76, 76));
        assert_eq!(age("14 March 1879", "13 March 1955"), (75, 75));
        assert_eq!(age("April 1564", "23 April 1616"), (51, 52));
        // Augustus, 23 September 63 BC to 19 August 14
        assert_eq!(age("23 September 63 BC", "19 August 14"), (75, 75));
        assert_eq!(age("25 December 1642 old style (4 January 1643)", "20 March 1727 old style (31 March 1727)"), (84, 84));
    }
    #[test]
    fn every_row_can_be_read() {
        let bad: Vec<_> = all().iter().filter(|p| [p.born, p.died].iter().any(|t| !t.is_empty() && when(t).is_none())).map(|p| p.key).collect();
        assert!(all().len() > 4000 && bad.is_empty(), "{bad:?}");
        // John I of France was king for the five days of his life
        let upside: Vec<_> = all().iter().filter(|p| alike(p.born, p.died).is_some_and(|(a, b, _)| years(a, b).1 < 1 || years(a, b).0 > 122)).map(|p| p.key).collect();
        assert_eq!(upside, ["John I of France"]);
    }
}
