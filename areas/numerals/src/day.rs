//! A date and a time of day as they are said.
use crate::write::{ordinal, spell, text};
use quod_area::{Cx, No, R};
use quod_expr::Expr;
use quod_num::Int;

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
fn say(n: i64) -> String {
    spell(&Int::from(n), true, false).unwrap_or_default()
}
/// nineteen ninety-nine, nineteen oh five, nineteen hundred, two thousand and four
fn year(y: i64) -> String {
    let (c, r) = (y / 100, y % 100);
    match r {
        _ if !(1100..2000).contains(&y) => say(y),
        0 => format!("{} hundred", say(c)),
        1..=9 => format!("{} oh {}", say(c), say(r)),
        _ => format!("{} {}", say(c), say(r)),
    }
}
pub fn in_words(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    if t.contains(':') {
        return clock(cx, t);
    }
    let v: Vec<i64> = t.split(['-', '/', '.']).filter_map(|p| p.parse().ok()).collect();
    let [x, y, z] = v[..] else { return cx.refuse(No::Input, "A date such as 2024-12-24 is needed") };
    let (d, m, y) = match t {
        _ if x > 31 => (z, y, x),
        _ if t.contains('/') && x <= 12 && y <= 12 && x != y => return cx.refuse(No::Input, "Some countries write the month first and some the day. Write the date as 2024-12-24, year first, to say which is which"),
        _ if y > 12 => (y, x, z),
        _ => (x, y, z),
    };
    if y < 100 {
        return cx.refuse(No::Input, "Write the year with all its digits, for example 2024-12-24");
    }
    let days = match m { 2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29, 2 => 28, 4 | 6 | 9 | 11 => 30, 1..=12 => 31, _ => 0 };
    if d < 1 || d > days {
        return cx.refuse(No::Undefined, "There is no such day in the calendar");
    }
    if y >= 2010 && y < 2100 {
        cx.note("The year is also said in two parts, such as twenty twenty-four");
    }
    text(format!("the {} of {} {}", ordinal(&Int::from(d), true).unwrap_or_default(), MONTHS[(m - 1) as usize], year(y)))
}
fn clock(cx: &mut Cx, t: &str) -> R {
    let mut v = t.split([':', ' ']);
    let mut n = || v.next().and_then(|p| p.parse::<i64>().ok()).unwrap_or(99);
    let (mut h, m) = (n(), n());
    let half = v.next();
    if h > if half.is_some() { 12 } else { 23 } || m > 59 || half.is_some() && h == 0 {
        return cx.refuse(No::Undefined, "There is no such time of day");
    }
    match half { Some("am") => h %= 12, Some(_) => h = h % 12 + 12, None => {} }
    let part = match h { 0..=11 => "in the morning", 12..=17 => "in the afternoon", 18..=20 => "in the evening", _ => "at night" };
    let hour = |h: i64| match h % 24 { 0 => "midnight".into(), 12 if m == 0 || m > 30 => "noon".into(), k => format!("{} {part}", say((k + 11) % 12 + 1)) };
    let of = |m: i64| match m { 15 => "quarter".into(), 30 => "half".into(), 1 => "one minute".into(), m if m % 5 == 0 => say(m), m => format!("{} minutes", say(m)) };
    let said = match m { 0 => hour(h), 1..=30 => format!("{} past {}", of(m), hour(h)), _ => format!("{} to {}", of(60 - m), hour(h + 1)) };
    let read = say(if half.is_some() { (h + 11) % 12 + 1 } else { h });
    text(match m { 0 => format!("{read} o'clock, or {said}"), 1..=9 => format!("{read} oh {}, or {said}", say(m)), _ => format!("{read} {}, or {said}", say(m)) })
}
