//! What the values of a pasted table are: numbers, dates, True and False, or text. A column is one of them as a whole, and
//! wherever there is a choice (1,234 or 1.234, March or April, a heading or a value) the table says how it was taken.
//! What cannot be settled stays text: a wrong number is worse than none.
use crate::csv::{Between, Row};
use quod_area::tables::{Column, Table};
use quod_area::{fold, say, unit, Cx, No, Say, R};
use quod_expr::Expr;
use quod_num::Int;
use std::collections::HashSet;

/// What somebody has said about a table, so that nothing has to be guessed.
#[derive(Clone, Copy, Default)]
pub struct Told {
    pub header: Option<bool>,
    pub decimal: Option<char>,
    pub day_first: Option<bool>,
}
/// A value that has a kind already, from a spreadsheet file or JSON.
#[derive(Clone, Debug)]
pub enum Cell {
    Gap,
    Text(String),
    Int(i64),
    Real(f64),
    Truth(bool),
    Date(Vec<i64>),
}

// ---------- one value ----------
/// Words for "no value". They count as such only between numbers and dates: NA is also Namibia.
const NOTHING: &[&str] = &["na", "n/a", "#n/a", "nan", "null", "nil", "none", "-", "--", "–", "—", "?", "...", "#value!", "#div/0!", "#ref!", "#name?", "#num!", "#null!", "missing", "unknown"];
fn nothing(t: &str) -> bool {
    t.len() < 9 && NOTHING.contains(&t.to_lowercase().as_str())
}
enum Num {
    Whole(i64),
    Big(Int),
    Real(f64),
}
impl Num {
    fn expr(&self) -> Expr {
        match self { Num::Whole(n) => Expr::from(*n), Num::Big(n) => Expr::int(n.clone()), Num::Real(x) => Expr::real(*x) }
    }
}
/// A unit that a column may have. One letter can stand for many things: (C) is hardly ever coulomb, (M) not always million.
fn known(u: &str) -> bool {
    let u = u.trim();
    (u.chars().count() > 1 || "mgshlLWVNJ$€£%".contains(u)) && !u.chars().any(char::is_whitespace) && !matches!(u, "no" | "a" | "at" | "as" | "am" | "pm") && unit::unit(u).is_some()
}
/// The sign, the digits and the unit of `-1,234.50 €`; "" if there are no digits first or behind a sign for money.
fn pieces(t: &str) -> Option<(bool, &str, &str)> {
    // (1,234.50) is a loss in the books
    let (t, mut minus) = match t.strip_prefix('(').and_then(|t| t.strip_suffix(')')) { Some(i) if i.starts_with(|c: char| c.is_ascii_digit() || "$€£".contains(c)) => (i, true), _ => (t, false) };
    let mut signed = |t: &mut &str| if let Some(r) = t.strip_prefix(['-', '−']) { (*t, minus) = (r.trim_start(), true) } else if let Some(r) = t.strip_prefix('+') { *t = r };
    let mut t = t;
    signed(&mut t);
    let coin = t.chars().next().filter(|c| "$€£".contains(*c));
    if let Some(c) = coin {
        t = t[c.len_utf8()..].trim_start();
        signed(&mut t);
    }
    if !t.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',')) {
        return None;
    }
    let part = |k: usize, c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '\'' | '’' | ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}') || matches!(c, 'e' | 'E') && t[k + 1..].trim_start_matches(['+', '-']).starts_with(|c: char| c.is_ascii_digit()) || matches!(c, '+' | '-') && t[..k].ends_with(['e', 'E']);
    let end = t.char_indices().find(|(k, c)| !part(*k, *c)).map_or(t.len(), |x| x.0);
    let (d, rest) = (t[..end].trim_end(), t[end..].trim());
    match (coin, rest) { (Some(c), "") => Some((minus, d, match c { '€' => "EUR", '£' => "GBP", _ => "$" })), (None, r) => Some((minus, d, r)), _ => None }
}
fn digits(t: &str) -> bool {
    !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit())
}
/// What a comma or a point in this number says about all the others: `Some(true)` if the comma is the decimal sign.
fn comma(d: &str) -> Option<bool> {
    match (d.rfind(','), d.rfind('.')) {
        (Some(c), Some(p)) => Some(c > p),
        // 1,234 can be both, 0,123 and 1,5 and 1234,567 cannot
        (Some(c), None) => {
            let (a, b) = (&d[..c], &d[c + 1..]);
            if a.contains(',') { Some(false) } else if b.len() != 3 || a.len() > 3 || a.starts_with('0') || a.is_empty() { Some(true) } else { None }
        }
        (None, Some(p)) => if d[..p].contains('.') { Some(true) } else if d.len() - p != 4 || p > 3 || p == 0 || d.starts_with('0') { Some(false) } else { None },
        _ => None,
    }
}
/// The number that these digits are, with this sign before the decimals.
fn number(minus: bool, d: &str, point: char) -> Option<Num> {
    let (d, exp) = match d.find(['e', 'E']) { Some(k) => (&d[..k], Some(&d[k + 1..])), None => (d, None) };
    let (whole, part) = d.split_once(point).map_or((d, None), |(a, b)| (a, Some(b)));
    if part.is_some_and(|p| !p.is_empty() && !digits(p)) || whole.is_empty() && part.is_none_or(str::is_empty) {
        return None;
    }
    let mut plain = String::with_capacity(d.len() + 8);
    if minus {
        plain.push('-');
    }
    match whole.chars().find(|c| !c.is_ascii_digit()) {
        None => plain += whole,
        // Groups of three, and in India of two before the last three
        Some(sep) => {
            let v: Vec<&str> = whole.split(sep).collect();
            let (first, last, inner) = (v[0], v[v.len() - 1], &v[1..v.len() - 1]);
            if sep == point || !v.iter().all(|g| digits(g)) || last.len() != 3 || first.len() > 3 || !(inner.iter().all(|g| g.len() == 3) || sep == ',' && first.len() < 3 && inner.iter().all(|g| g.len() == 2)) {
                return None;
            }
            v.iter().for_each(|g| plain += g);
        }
    }
    // 2E10 may be the name of a gene or a room; 2.0E10, 2E+10 and -2E10 are numbers
    if exp.is_some_and(|e| !minus && part.is_none() && !e.starts_with(['+', '-'])) {
        return None;
    }
    if part.is_none() && exp.is_none() {
        return match plain.parse::<i64>() { Ok(n) => Some(Num::Whole(n)), Err(_) if plain.len() < 200 => Int::parse(&plain).map(Num::Big), Err(_) => None };
    }
    if whole.is_empty() {
        plain.push('0');
    }
    if let Some(p) = part.filter(|p| !p.is_empty()) {
        plain.push('.');
        plain += p;
    }
    if let Some(e) = exp {
        plain.push('e');
        plain += e;
    }
    plain.parse::<f64>().ok().filter(|x| x.is_finite()).map(Num::Real)
}
const MONTHS: &[&str] = &["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
pub fn days(y: i64, m: i64) -> i64 {
    match m { 2 => 28 + (y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)) as i64, 4 | 6 | 9 | 11 => 30, _ => 31 }
}
fn day(y: i64, m: i64, d: i64) -> Option<Vec<i64>> {
    ((1..=9999).contains(&y) && (1..=12).contains(&m) && (1..=days(y, m)).contains(&d)).then(|| vec![y, m, d])
}
enum Day {
    Is(Vec<i64>),
    /// 3/4/2024: the first number, the second, the year and the time.
    Two(i64, i64, i64, Vec<i64>),
}
fn date(t: &str) -> Option<Day> {
    if t.len() > 40 || !t.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    // The time, if there is one
    let (d, clock) = match t.find(':') {
        None => (t, vec![]),
        Some(k) => {
            let cut = t[..k].rfind([' ', 'T', ',', '\u{a0}', '\u{202f}'])?;
            (t[..cut].trim_end_matches([',', ' ']), time(t[cut..].trim_start_matches(['T', ' ', ',', '\u{a0}', '\u{202f}']))?)
        }
    };
    let whole = |t: &str| if digits(t) && t.len() < 5 { t.parse::<i64>().ok() } else { None };
    let with = |v: Vec<i64>| Day::Is([v, clock.clone()].concat());
    for sep in ['-', '/', '.'] {
        let p: Vec<&str> = d.split(sep).collect();
        let [a, b, c] = p[..] else { continue };
        if let (Some(x), Some(y), Some(z)) = (whole(a), whole(b), whole(c)) {
            return if a.len() == 4 { day(x, y, z).map(with) } else if c.len() != 4 || a.len() > 2 || b.len() > 2 { None } else if sep == '.' { day(z, y, x).map(with) } else { Some(Day::Two(x, y, z, clock)) };
        }
    }
    // 3 Mar 2024, Mar 3, 2024, 03-Mar-2024
    let v: Vec<&str> = d.split([' ', '-', ',', '.', '/']).filter(|w| !w.is_empty()).collect();
    let [a, b, c] = v[..] else { return None };
    let month = |w: &str| { let w = w.to_lowercase(); if w.len() < 3 { None } else { MONTHS.iter().position(|m| m.starts_with(&w) || w == "sept" && *m == "september").map(|k| k as i64 + 1) } };
    let nth = |w: &str| whole(w.trim_end_matches(|c: char| c.is_ascii_lowercase())).filter(|n| *n < 32);
    if c.len() != 4 {
        return None;
    }
    let y = whole(c)?;
    match (month(a), month(b)) { (Some(m), None) => day(y, m, nth(b)?), (None, Some(m)) => day(y, m, nth(a)?), _ => None }.map(with)
}
/// Hours, minutes and seconds. A zone or parts of a second have no place in a date here, so such a value stays text.
fn time(t: &str) -> Option<Vec<i64>> {
    let low = t.to_lowercase();
    let (t, late) = [("am", 0), ("pm", 12)].iter().find_map(|(w, h)| Some((low.strip_suffix(w)?.trim(), Some(*h)))).unwrap_or((low.as_str(), None));
    let v = t.split(':').map(|p| if digits(p) && p.len() < 3 { p.parse().ok() } else { None }).collect::<Option<Vec<i64>>>()?;
    let (h, m, s) = match v[..] { [h, m] => (h, m, 0), [h, m, s] => (h, m, s), _ => return None };
    let h = match late { None => h, Some(_) if !(1..=12).contains(&h) => return None, Some(l) => h % 12 + l };
    (h < 24 && m < 60 && s < 60).then(|| vec![h, m, s])
}
pub fn date_object(v: Vec<i64>) -> Expr {
    Expr::call("DateObject", vec![Expr::ints(v)])
}
/// How a sentence shows a value.
pub fn shown(t: &str) -> String {
    let s: String = t.chars().take(30).map(|c| if c.is_control() { ' ' } else { c }).collect();
    if s.len() < t.len() { s + "..." } else { s }
}

// ---------- a column ----------
/// The first row counts from here in what people read.
struct Place {
    first: usize,
}
fn listed(v: Vec<Num>) -> Expr {
    let whole: Option<Vec<i64>> = v.iter().map(|n| if let Num::Whole(n) = n { Some(*n) } else { None }).collect();
    if let Some(v) = whole {
        return Expr::ints(v);
    }
    // A whole number that the machine cannot hold beside others with decimals keeps all of its digits
    if v.iter().all(|n| match n { Num::Real(_) => true, Num::Whole(n) => n.unsigned_abs() < 1 << 53, Num::Big(_) => false }) {
        return Expr::reals(v.iter().map(|n| match n { Num::Whole(n) => *n as f64, Num::Real(x) => *x, Num::Big(_) => 0.0 }).collect());
    }
    Expr::list(v.iter().map(Num::expr).collect())
}
/// One column of a text, and what there is to say about it.
fn column(name: &str, given: &str, cells: &[&str], told: Told, whole: Option<bool>, sep: Between, at: &Place, notes: &mut Vec<Say>) -> Column {
    let there = || cells.iter().enumerate().filter(|c| !c.1.is_empty());
    let count = there().count();
    let gaps = |also: bool| -> Vec<usize> { (0..cells.len()).filter(|k| cells[*k].is_empty() || also && nothing(cells[*k])).collect() };
    let made = |kind, unit: &str, values, gaps| Column { name: name.into(), kind, unit: unit.into(), values, gaps };
    let text = || made("text", "", Expr::list(cells.iter().map(|c| Expr::str(*c)).collect()), gaps(false));
    // 007 is a code: as a number it would lose what makes it one. So would a telephone number
    if let Some((_, c)) = there().find(|(_, c)| c.len() > 1 && c.starts_with('0') && digits(c) || c.len() > 8 && c.starts_with('+') && c[1..].bytes().all(|b| b.is_ascii_digit() || b == b' ')) {
        if there().filter(|c| c.1.contains(|c: char| c.is_ascii_digit())).count() == count {
            notes.push(say!("{name} is kept as text, because {c} is not only a number", name, c = shown(c)));
        }
        return text();
    }
    let parts: Vec<Option<(bool, &str, &str)>> = cells.iter().map(|c| pieces(c)).collect();
    let signs: Vec<&str> = parts.iter().flatten().filter(|p| p.2.is_empty() || p.2 == "%" || known(p.2)).map(|p| p.1).collect();
    let (yes, no) = signs.iter().filter_map(|d| comma(d)).fold((0, 0), |(y, n), c| if c { (y + 1, n) } else { (y, n + 1) });
    let point = told.decimal.unwrap_or(if yes > 0 && no == 0 || yes + no == 0 && whole == Some(true) { ',' } else { '.' });
    // Numbers, all in one unit; a plain 0 needs none
    let mut u = parts.iter().flatten().map(|p| p.2).find(|u| !u.is_empty()).unwrap_or("");
    if !u.is_empty() && !known(u) {
        u = "";
    }
    // Under "weight (kg)" a 60 and a "71 kg" are the same kind of thing
    let read = |k: usize| parts[k].filter(|p| p.2 == u || p.2.is_empty() && (p.1 == "0" || !u.is_empty() && u == given)).and_then(|(minus, d, _)| number(minus, d, point));
    let numbers: Vec<Option<Num>> = (0..cells.len()).map(|k| if cells[k].is_empty() { None } else { read(k) }).collect();
    let n = numbers.iter().flatten().count();
    let none = there().filter(|c| nothing(c.1)).count();
    if n > 0 && n + none == count {
        if let Some((k, c)) = there().find(|c| nothing(c.1)) {
            notes.push(say!("In {name} “{c}” in row {k} is taken as no value", name, c = *c, k = k + at.first));
        }
        // The sign that could be read in two ways
        let doubt = signs.iter().find(|d| comma(d).is_none() && (d.contains(',') || sep == Between::Sign(';') && d.contains('.')));
        if let Some(d) = doubt.filter(|_| told.decimal.is_none() && yes + no == 0) {
            let v = number(false, d, point).map_or(String::new(), |v| v.expr().to_string());
            notes.push(say!("In {name} {d} is read as {v}. If that is wrong, write “{how}” above the table", name, d = d.to_string(), v, how = if point == ',' { "decimal point" } else { "decimal comma" }));
        } else if yes > 0 && point == ',' && told.decimal.is_none() {
            notes.push(say!("In {name} the comma is the decimal sign: {d}", name, d = signs.iter().find(|d| comma(d) == Some(true)).unwrap_or(&"").to_string()));
        }
        if let Some(c) = there().find(|c| c.1.starts_with('(')) {
            notes.push(say!("In {name} brackets are read as a minus sign, as in book-keeping: {c}", name, c = shown(c.1)));
        }
        let u = match u { "€" => "EUR", "£" => "GBP", u => u };
        return made("number", u, listed(numbers.into_iter().map(|n| n.unwrap_or(Num::Whole(0))).collect()), gaps(true));
    }
    // 7:30 under "hours" is a time that was worked, and no time of day
    let worked = ["hours", "hrs", "duration"].iter().any(|w| fold(name).split(' ').any(|x| x == *w)) || given == "h";
    let spans: Vec<Option<f64>> = cells.iter().map(|c| { let (h, m) = c.split_once(':')?; (digits(h) && digits(m) && m.len() == 2).then(|| Some(h.parse::<f64>().ok()? + m.parse::<f64>().ok().filter(|m| *m < 60.0)? / 60.0))? }).collect();
    if worked && count > 0 && spans.iter().flatten().count() + none == count {
        if let Some((k, c)) = there().find(|(k, _)| spans[*k].is_some()) {
            notes.push(say!("In {name} {c} is read as {v} hours", name, c = *c, v = format!("{}", (spans[k].unwrap_or(0.0) * 100.0).round() / 100.0)));
        }
        return made("number", "h", Expr::reals(spans.iter().map(|x| x.unwrap_or(0.0)).collect()), gaps(true));
    }
    // Dates
    let dates: Vec<Option<Day>> = cells.iter().map(|c| date(c)).collect();
    let d = dates.iter().flatten().count();
    if d > 0 && d + none == count {
        let two = || dates.iter().flatten().filter_map(|d| if let Day::Two(a, b, y, t) = d { Some((*a, *b, *y, t)) } else { None });
        let (day_first, month_first) = (two().any(|t| t.0 > 12), two().any(|t| t.1 > 12));
        let same = two().all(|t| t.0 == t.1);
        let order = told.day_first.or(if day_first != month_first { Some(day_first) } else { same.then_some(true) });
        let one = |d: &Option<Day>| match d {
            None => Some(Expr::sym("False")),
            Some(Day::Is(v)) => Some(date_object(v.clone())),
            Some(Day::Two(a, b, y, t)) => { let (d, m) = if order? { (*a, *b) } else { (*b, *a) }; day(*y, m, d).map(|v| date_object([v, t.clone()].concat())) }
        };
        if let Some(v) = dates.iter().map(one).collect::<Option<Vec<_>>>() {
            if two().next().is_some() && !same {
                notes.push(say!("In {name} the {what} comes first in the dates", name, what = if order == Some(true) { "day" } else { "month" }));
            }
            return made("date", "", Expr::list(v), gaps(true));
        }
        let first = there().find(|(k, _)| matches!(dates[*k], Some(Day::Two(a, b, ..)) if a != b)).map_or("", |c| c.1);
        notes.push(if day_first && month_first { say!("In {name} some dates begin with the day and others with the month, so they stay text", name) } else { say!("{first} in {name} can be read with the day or the month first, so these dates stay text. Write “day first” or “month first” above the table", first, name) });
        return text();
    }
    let truth = |c: &str| match c.to_ascii_lowercase().as_str() { "true" => Some(true), "false" => Some(false), _ => None };
    let t = there().filter(|c| truth(c.1).is_some()).count();
    if t > 0 && t + none == count {
        return made("truth", "", Expr::list(cells.iter().map(|c| Expr::bool(truth(c).unwrap_or(false))).collect()), gaps(true));
    }
    let mut coins: Vec<&str> = parts.iter().flatten().map(|p| p.2).filter(|u| ["$", "EUR", "GBP", "USD", "€", "£", "CHF", "JPY"].contains(u)).collect();
    coins.sort();
    coins.dedup();
    if coins.len() > 1 && parts.iter().flatten().count() + none == count {
        notes.push(say!("{name} is text, because it has amounts in {coins}, and these cannot be added without a rate", name, coins = coins.join(" and ")));
        return text();
    }
    // Nearly all are numbers: somebody will want to know which are not
    if n > 2 && 4 * (count - n) <= count {
        let odd = there().find(|(k, c)| numbers[*k].is_none() && !nothing(c)).or_else(|| there().find(|(k, _)| numbers[*k].is_none()));
        if let Some((k, c)) = odd {
            notes.push(say!("{name} is text, because {n} of its {all} values are no numbers, such as “{c}” in row {k}", name, n = count - n, all = count, c = shown(c), k = k + at.first));
        }
    }
    text()
}

// ---------- the names ----------
fn year(t: &str) -> Option<i64> {
    t.parse::<i64>().ok().filter(|y| t.len() == 4 && (1500..2200).contains(y))
}
/// Is the first row made of names? `below` are the values under it, by column.
fn headed(first: &[&str], below: &[Vec<&str>]) -> bool {
    let plain = |t: &str| pieces(t).is_some_and(|p| (p.2.is_empty() || known(p.2)) && (number(p.0, p.1, '.').is_some() || number(p.0, p.1, ',').is_some())) || date(t).is_some() || matches!(t.to_ascii_lowercase().as_str(), "true" | "false");
    // 2019, 2020, 2021 are names; Anna, 1990 above Ben, 1985 is not
    let years: Vec<i64> = first.iter().filter_map(|t| year(t)).collect();
    let row = years.len() > 1 && years.windows(2).all(|w| w[1] > w[0]) && years.windows(2).all(|w| w[1] - w[0] == years[1] - years[0]);
    let name = |k: usize| !plain(first[k]) || year(first[k]).is_some() && (row || !below[k].iter().any(|t| year(t).is_some()));
    if !(0..first.len()).all(name) || first.iter().filter(|t| t.is_empty()).count() > 1 {
        return false;
    }
    // A name that stands below again is a value. Words above numbers are names; words above words most likely as well
    (0..first.len()).any(|k| !first[k].is_empty() && below[k].iter().any(|t| plain(t))) || !(0..first.len()).any(|k| below[k].contains(&first[k]))
}
/// The names as they stand, each one once, and the unit behind one of them: "mass (kg)".
fn names(first: Vec<String>) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let ranges = first.iter().any(|n| n.to_lowercase().contains("max"));
    first.into_iter().enumerate().map(|(k, n)| {
        let n = n.split_whitespace().collect::<Vec<_>>().join(" ");
        let cut = n.strip_suffix([')', ']']).and_then(|t| t.rfind(['(', '[']).map(|k| (t[..k].trim().to_string(), t[k + 1..].trim().to_string())));
        let (n, u) = match cut { Some((a, u)) if !a.is_empty() && known(&u) && !(u == "min" && ranges) => (a, u), _ => (n, String::new()) };
        let n = if n.is_empty() { format!("column {}", k + 1) } else { n };
        let mut new = n.clone();
        let mut j = 2;
        while !seen.insert(new.clone()) {
            new = format!("{n} ({j})");
            j += 1;
        }
        (new, match u.as_str() { "€" => "EUR".into(), "£" => "GBP".into(), _ => u })
    }).collect()
}

// ---------- a table ----------
/// More columns than anybody has, and few enough to be named.
const WIDE: usize = 16_384;
/// A table from the rows of a text.
pub fn table(cx: &mut Cx, mut rows: Vec<Row>, sep: Between, told: Told) -> R<Table> {
    let mut notes = vec![];
    let empty = |r: &Row| r.iter().all(|c| c.trim().is_empty());
    let mut line = 1;
    let above = rows.iter().take_while(|r| empty(r)).count();
    rows.drain(..above);
    line += above;
    // One line with an empty one behind it is a title
    if rows.len() > 3 && rows[0].iter().filter(|c| !c.trim().is_empty()).count() == 1 && empty(&rows[1]) {
        notes.push(say!("The first line is taken as a title: {t}", t = shown(rows[0].iter().find(|c| !c.trim().is_empty()).map_or("", |c| c.trim()))));
        rows.drain(..2);
        line += 2;
    }
    while rows.last().is_some_and(empty) {
        rows.pop();
    }
    let blank = rows.iter().filter(|r| empty(r)).count();
    if blank > 0 {
        notes.push(say!("Empty lines are left out, {n} of them", n = blank));
        rows.retain(|r| !empty(r));
    }
    if rows.is_empty() {
        return cx.refuse(No::Input, "There is no table in this text");
    }
    let wide = rows[0].len();
    let long = rows.iter().map(Vec::len).max().unwrap_or(0);
    if long > WIDE {
        return cx.refuse(No::Unsupported, say!("This table has {n} columns, and at most {m} can be read", n = long, m = WIDE));
    }
    if let Some(k) = rows.iter().position(|r| r.len() > wide && r[wide..].iter().any(|c| !c.trim().is_empty())) {
        return cx.refuse(No::Input, say!("The rows are not equally long: the first has {a} values and row {k} has {b}. Perhaps a value has {sep} in it and needs quotes, or a line above the table does not belong to it", a = wide, b = rows[k].len(), k = k + 1, sep = sep.name()));
    }
    let short = rows.iter().filter(|r| r.len() < wide).count();
    if short > 0 {
        notes.push(say!("Of the rows {n} are shorter than the first. What is missing at their end is taken as no value", n = short));
    }
    let places = rows.len() as u64 * wide as u64;
    cx.spend(200 * places)?;
    let _room = cx.room(64 * places)?;
    let first: Vec<&str> = rows[0].iter().map(|c| c.trim()).collect();
    let below: Vec<Vec<&str>> = (0..wide).map(|k| rows[1..].iter().map(|r| r.get(k).map_or("", |c| c.trim())).collect()).collect();
    let head = told.header.unwrap_or_else(|| rows.len() > 1 && headed(&first, &below));
    if told.header.is_none() && !head {
        notes.push(say!("The first row holds values, so the columns have no names of their own"));
    } else if told.header.is_none() && !(0..wide).any(|k| below[k].iter().any(|t| pieces(t).is_some() || date(t).is_some())) {
        notes.push(say!("The first row is taken as the names of the columns"));
    }
    let named = names(if head { first.iter().map(|t| t.to_string()).collect() } else { vec![String::new(); wide] });
    // A comma that is a decimal sign in one column is one in the others
    let sample = || below.iter().flat_map(|c| c.iter().take(1000)).filter_map(|c| pieces(c)).filter(|p| p.2.is_empty() || known(p.2)).filter_map(|p| comma(p.1));
    let whole = match (sample().any(|c| c), sample().any(|c| !c)) { (true, false) => Some(true), (false, true) => Some(false), _ => None };
    let place = Place { first: line + head as usize };
    let mut columns = vec![];
    for (k, (name, u)) in named.into_iter().enumerate() {
        let cells: Vec<&str> = if head { below[k].clone() } else { std::iter::once(first[k]).chain(below[k].iter().copied()).collect() };
        columns.push(with_unit(column(&name, &u, &cells, told, whole, sep, &place, &mut notes), u));
    }
    done(cx, columns, notes)
}
/// The unit of the heading, if the values are numbers without one.
fn with_unit(mut c: Column, u: String) -> Column {
    if c.kind == "number" && (c.unit.is_empty() || c.unit == u) {
        c.unit = u;
    } else if !u.is_empty() {
        c.name = format!("{} ({u})", c.name);
    }
    c
}
/// So many remarks are helpful.
const REMARKS: usize = 6;
fn done(cx: &mut Cx, columns: Vec<Column>, notes: Vec<Say>) -> R<Table> {
    let more = notes.len().saturating_sub(REMARKS);
    notes.into_iter().take(REMARKS).for_each(|n| cx.note(n));
    if more > 0 {
        cx.note(say!("There are {more} more remarks of this kind", more));
    }
    Ok(Table::new(columns))
}
/// A table from values whose kind is known. A column that mixes kinds becomes text and says so.
pub fn table_of(cx: &mut Cx, mut rows: Vec<Vec<Cell>>, header: Option<bool>) -> R<Table> {
    let gap = |c: &Cell| matches!(c, Cell::Gap);
    rows.retain(|r| !r.iter().all(gap));
    let wide = rows.iter().map(|r| r.len() - r.iter().rev().take_while(|c| gap(c)).count()).max().unwrap_or(0);
    if wide == 0 {
        return cx.refuse(No::Input, "There is no table here, only empty places");
    }
    if wide > WIDE {
        return cx.refuse(No::Unsupported, say!("This table has {n} columns, and at most {m} can be read", n = wide, m = WIDE));
    }
    let places = rows.len() as u64 * wide as u64;
    cx.spend(200 * places)?;
    let _room = cx.room(100 * places)?;
    let mut notes = vec![];
    let text = |c: &Cell| match c {
        Cell::Gap => String::new(),
        Cell::Text(t) => t.clone(),
        Cell::Int(n) => n.to_string(),
        Cell::Real(x) => format!("{x}"),
        Cell::Truth(b) => if *b { "True".into() } else { "False".into() },
        Cell::Date(v) => iso(v),
    };
    // Names are texts, or years above numbers that are none
    let is_name = |c: &Cell| matches!(c, Cell::Text(_) | Cell::Gap) || matches!(c, Cell::Int(n) if (1500..2200).contains(n));
    let head = header.unwrap_or_else(|| rows.len() > 1 && rows[0].iter().all(is_name) && rows[0].iter().filter(|c| gap(c)).count() < 2 && rows[0].iter().any(|c| matches!(c, Cell::Text(_))) && {
        let years = rows[0].iter().filter(|c| matches!(c, Cell::Int(_))).count();
        years == 0 || years > 1
    });
    if header.is_none() && !head {
        notes.push(say!("The first row holds values, so the columns have no names of their own"));
    }
    let mut first = if head { rows.remove(0) } else { vec![] };
    first.resize(wide, Cell::Gap);
    let rows = rows;
    let mut columns = vec![];
    for (k, (name, u)) in names(first.iter().map(text).collect()).into_iter().enumerate() {
        let cells: Vec<&Cell> = rows.iter().map(|r| r.get(k).unwrap_or(&Cell::Gap)).collect();
        let gaps: Vec<usize> = (0..cells.len()).filter(|j| gap(cells[*j])).collect();
        let all = |f: fn(&Cell) -> bool| cells.iter().all(|c| gap(c) || f(c)) && gaps.len() < cells.len();
        let (kind, values) = if all(|c| matches!(c, Cell::Int(_) | Cell::Real(_))) {
            ("number", listed(cells.iter().map(|c| match c { Cell::Int(n) => Num::Whole(*n), Cell::Real(x) => Num::Real(*x), _ => Num::Whole(0) }).collect()))
        } else if all(|c| matches!(c, Cell::Truth(_))) {
            ("truth", Expr::list(cells.iter().map(|c| Expr::bool(matches!(c, Cell::Truth(true)))).collect()))
        } else if all(|c| matches!(c, Cell::Date(_))) {
            ("date", Expr::list(cells.iter().map(|c| if let Cell::Date(v) = c { date_object(v.clone()) } else { Expr::sym("False") }).collect()))
        } else {
            if gaps.len() < cells.len() && !all(|c| matches!(c, Cell::Text(_))) {
                notes.push(say!("{name} holds things of different kinds, so all of it is read as text", name));
            }
            ("text", Expr::list(cells.iter().map(|c| Expr::str(text(c))).collect()))
        };
        columns.push(with_unit(Column { name, kind, unit: String::new(), values, gaps }, u));
    }
    done(cx, columns, notes)
}
/// 2026-12-31, or with a time 2026-12-31 15:30:00.
pub fn iso(v: &[i64]) -> String {
    match v { [y, m, d] => format!("{y:04}-{m:02}-{d:02}"), [y, m, d, h, i, s] => format!("{y:04}-{m:02}-{d:02} {h:02}:{i:02}:{s:02}"), _ => String::new() }
}
/// The numbers of a date.
pub fn parts(e: &Expr) -> Option<Vec<i64>> {
    let [v] = e.args_of("DateObject")? else { return None };
    (0..v.len()).map(|k| v.at(k)?.as_i64()).collect()
}
/// A day that is written as in ISO 8601, and nothing else: a text in JSON or a spreadsheet is a text, unless it cannot be
/// taken for anything but a date.
pub fn iso_day(t: &str) -> Option<Vec<i64>> {
    let b = t.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    match date(t)? { Day::Is(v) => Some(v), Day::Two(..) => None }
}
/// The name of a column with its unit, as it goes into a file and is read again from there: "mass (kg)".
pub fn heading(c: &Column) -> String {
    if c.unit.is_empty() { c.name.clone() } else { format!("{} ({})", c.name, c.unit) }
}
/// Days since 1 January 1970, in the calendar of today.
pub fn day_number(v: &[i64]) -> i64 {
    let y = v[0] - (v[1] < 3) as i64;
    let (era, m) = (y.div_euclid(400), (v[1] + 9) % 12);
    let of_era = y.rem_euclid(400);
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + (153 * m + 2) / 5 + v[2] - 1 - 719_468
}
/// The day with this number.
pub fn day_of(n: i64) -> Vec<i64> {
    let z = n + 719_468;
    let (era, of) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let y = (of - of / 1460 + of / 36_524 - of / 146_096) / 365;
    let d = of - (365 * y + y / 4 - y / 100);
    let m = (5 * d + 2) / 153;
    let month = if m < 10 { m + 3 } else { m - 9 };
    vec![y + era * 400 + (month < 3) as i64, month, d - (153 * m + 2) / 5 + 1]
}
