//! What administrators type: the rights of files, and times for tasks that repeat.
use crate::{list, rule};
use quod_area::{Cx, No, Out, R};
use quod_expr::Expr;

const WHO: [&str; 3] = ["owner", "group", "others"];
/// `755` or `rwxr-xr-x`, also with the sign for the kind of file in front: as three digits in base 8.
fn rights(t: &str) -> Option<[u32; 3]> {
    let t = t.trim();
    let d = if t.len() == 4 { t.strip_prefix('0').unwrap_or("") } else { t };
    if d.len() == 3 && d.chars().all(|c| c.is_digit(8)) {
        return d.chars().map(|c| c.to_digit(8)).collect::<Option<Vec<_>>>()?.try_into().ok();
    }
    let t = if t.len() == 10 && t.starts_with(['-', 'd', 'l']) { &t[1..] } else { t };
    if t.len() != 9 || !t.is_ascii() { return None }
    let part = |p: &[u8]| p.iter().zip([(b'r', 4), (b'w', 2), (b'x', 1)]).map(|(c, (l, n))| if *c == l { Some(n) } else { (*c == b'-').then_some(0) }).sum::<Option<u32>>();
    t.as_bytes().chunks(3).map(part).collect::<Option<Vec<_>>>()?.try_into().ok()
}
fn letters(r: [u32; 3]) -> String {
    r.iter().flat_map(|d| [(4, 'r'), (2, 'w'), (1, 'x')].map(|(n, c)| if d & n != 0 { c } else { '-' })).collect()
}
pub fn read(t: &str) -> Option<Expr> {
    rights(t).map(|r| Expr::str(&r.map(|d| d.to_string()).join("")))
}
pub fn is_rights(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| rights(t).is_some())
}
pub fn read_letters(t: &str) -> Option<Expr> {
    rights(t).filter(|_| t.contains(['r', 'w', 'x', '-'])).map(|r| Expr::str(&letters(r)))
}
pub fn is_letters(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_letters(t).is_some())
}
pub fn digits(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(read(a[0].as_str().unwrap_or("")).unwrap_or(a[0].clone())))
}
pub fn said(e: &Expr) -> String {
    e.as_str().and_then(rights).map_or(String::new(), |r| format!("{} ({})", r.map(|d| d.to_string()).join(""), letters(r)))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let r = a[0].as_str().and_then(rights).unwrap_or([0; 3]);
    let may = |d: u32| { let v: Vec<&str> = [(4, "read"), (2, "write"), (1, "run")].iter().filter(|x| d & x.0 != 0).map(|x| x.1).collect(); if v.is_empty() { "nothing".to_string() } else { v.join(", ") } };
    if r[2] & 2 != 0 { cx.note("Everybody on this computer may change it, which is seldom wanted") }
    cx.note("Read counts 4, write 2 and run 1. For a folder, run means to go into it");
    let mut v = vec![rule("in digits", Expr::str(&r.map(|d| d.to_string()).join(""))), rule("in letters", Expr::str(&letters(r)))];
    v.extend(WHO.iter().zip(r).map(|(w, d)| rule(w, Expr::str(&may(d)))));
    Ok(Out::Done(list(v)))
}

// ---------- cron ----------

const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/// The least and the largest number of each of the five fields.
const RANGE: [(u32, u32); 5] = [(0, 59), (0, 23), (1, 31), (1, 12), (0, 7)];
enum Piece { All(u32), Span(u32, u32, u32), One(u32) }
fn value(t: &str, field: usize) -> Option<u32> {
    let name = |v: &[&str], first: u32| v.iter().position(|n| t.len() == 3 && n.get(..3).is_some_and(|n| n.eq_ignore_ascii_case(t))).map(|k| k as u32 + first);
    let n = t.parse().ok().or_else(|| match field { 3 => name(&MONTHS, 1), 4 => name(&DAYS, 0), _ => None })?;
    (RANGE[field].0..=RANGE[field].1).contains(&n).then_some(n)
}
fn pieces(t: &str, field: usize) -> Option<Vec<Piece>> {
    t.split(',').map(|p| {
        let (p, step) = match p.split_once('/') { Some((p, s)) => (p, s.parse().ok().filter(|s| *s > 0 && *s <= RANGE[field].1)?), None => (p, 1) };
        if p == "*" { return Some(Piece::All(step)) }
        match p.split_once('-') {
            Some((a, b)) => { let (a, b) = (value(a, field)?, value(b, field)?); (a <= b).then_some(Piece::Span(a, b, step)) }
            None if step == 1 => value(p, field).map(Piece::One),
            None => value(p, field).map(|a| Piece::Span(a, if field == 4 { 6 } else { RANGE[field].1 }, step)),
        }
    }).collect()
}
fn fields(t: &str) -> Option<Vec<Vec<Piece>>> {
    let t = t.trim().to_lowercase();
    let t = match t.as_str() { "@hourly" => "0 * * * *", "@daily" | "@midnight" => "0 0 * * *", "@weekly" => "0 0 * * 0", "@monthly" => "0 0 1 * *", "@yearly" | "@annually" => "0 0 1 1 *", _ => &t };
    let v: Vec<&str> = t.split_whitespace().collect();
    if v.len() != 5 { return None }
    v.iter().enumerate().map(|(i, f)| pieces(f, i)).collect()
}
pub fn schedule(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['"', '\u{201c}', '\u{201d}', '\'', '`']);
    fields(t).map(|_| Expr::str(&t.split_whitespace().collect::<Vec<_>>().join(" ")))
}
pub fn is_schedule(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| fields(t).is_some())
}
fn joined(v: Vec<String>) -> String {
    match v.split_last() { Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")), Some((last, _)) => last.clone(), None => String::new() }
}
fn spoken(p: &[Piece], unit: &str, show: &dyn Fn(u32) -> String) -> String {
    joined(p.iter().map(|p| match p {
        Piece::All(1) => format!("every {unit}"),
        Piece::All(n) => format!("every {n}{} {unit}", ["th", "st", "nd", "rd"][if (11..=13).contains(&(n % 100)) || n % 10 > 3 { 0 } else { (n % 10) as usize }]),
        Piece::Span(a, b, 1) => format!("{} to {}", show(*a), show(*b)),
        Piece::Span(a, b, n) => format!("every {n}{} {unit} from {} to {}", ["th", "st", "nd", "rd"][if (11..=13).contains(&(n % 100)) || n % 10 > 3 { 0 } else { (n % 10) as usize }], show(*a), show(*b)),
        Piece::One(n) => show(*n),
    }).collect())
}
fn all(p: &[Piece]) -> bool {
    matches!(p, [Piece::All(1)])
}
pub fn cron(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(f) = a[0].as_str().and_then(fields) else { return cx.refuse(No::Input, "This takes five fields: minute, hour, day, month and day of the week") };
    let num = |n: u32| n.to_string();
    let mut s = match (&f[0][..], &f[1][..]) {
        ([Piece::One(m)], h) if h.iter().all(|p| matches!(p, Piece::One(_))) => format!("at {}", joined(h.iter().map(|p| if let Piece::One(h) = p { format!("{h:02}:{m:02}") } else { String::new() }).collect())),
        (m, h) => {
            let m = match m { [Piece::All(1)] => "every minute".to_string(), [Piece::All(n)] if 60 % n == 0 => format!("every {n} minutes"), _ => format!("at minute {}", spoken(m, "minute", &num)) };
            match h { [Piece::All(1)] if !matches!(f[0][..], [Piece::All(_)]) => format!("{m} of every hour"), [Piece::All(1)] => m, [Piece::All(n)] if 24 % n == 0 => format!("{m}, in every {n}{} hour from 0", ["th", "st", "nd", "rd"][if *n > 3 { 0 } else { *n as usize }]), _ => format!("{m}, in hour {}", spoken(h, "hour", &num)) }
        }
    };
    let day = |n: u32| DAYS[(n % 7) as usize].to_string();
    let (d, w) = ((!all(&f[2])).then(|| format!("on day {} of the month", spoken(&f[2], "day", &num))), (!all(&f[4])).then(|| format!("on {}", spoken(&f[4], "day of the week", &day))));
    match (d, w) {
        (Some(d), Some(w)) => {
            // If either field begins with a star the two have to hold together, otherwise one is enough
            let both = matches!(f[2][0], Piece::All(_)) || matches!(f[4][0], Piece::All(_));
            s += &format!(", {d} {} {w}", if both { "and only" } else { "and also" });
            if !both { cx.note("With a day of the month and a day of the week the task runs when either of them fits") }
        }
        (d, w) => if let Some(x) = d.or(w) { s += &format!(", {x}") },
    }
    if !all(&f[3]) { s += &format!(", in {}", spoken(&f[3], "month", &|n| MONTHS[n as usize - 1].to_string())) }
    cx.note("By the clock of the computer that runs it");
    Ok(Out::Done(Expr::str(&s)))
}

// ---------- gates ----------

pub const GATES: &[&str] = &["and", "or", "not", "nand", "nor", "xor", "xnor"];
pub fn gate_table(_: &mut Cx, a: &[Expr]) -> R {
    let gate = a[0].as_str().unwrap_or("");
    let row = |v: &[i64]| list(v.iter().map(|x| Expr::from(*x)).collect());
    let head = |v: &[&str]| list(v.iter().map(|x| Expr::str(*x)).collect());
    if gate == "not" {
        return Ok(Out::Done(list(vec![head(&["A", "out"]), row(&[0, 1]), row(&[1, 0])])));
    }
    let on = |a: i64, b: i64| match gate { "and" => a & b, "or" => a | b, "nand" => 1 - (a & b), "nor" => 1 - (a | b), "xor" => a ^ b, _ => 1 - (a ^ b) };
    Ok(Out::Done(list([head(&["A", "B", "out"])].into_iter().chain([(0, 0), (0, 1), (1, 0), (1, 1)].map(|(a, b)| row(&[a, b, on(a, b)]))).collect())))
}
