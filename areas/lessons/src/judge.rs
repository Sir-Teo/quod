//! Is a typed answer right? A slip that is common gets its own sentence. What cannot be read is never called wrong.
use crate::sheets::Task;
use quod_area::{Cx, R};
use quod_expr::{parse_math, Expr};
use quod_num::Rat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Right,
    /// The value is right, and something about it is not finished.
    Nearly,
    Wrong,
    Unread,
    Empty,
}
/// What an answer says, by the kind of the task.
#[derive(Clone, Debug, PartialEq)]
enum Said {
    /// In a fixed order, or as a set that was put in order.
    Numbers(Vec<Rat>),
    Words(String),
    Formula(Expr),
}
const DAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];

/// Small letters, one kind of minus sign, fractions such as ½ written out.
fn plain(t: &str) -> String {
    let t = t.trim().trim_end_matches(['.', '!']).trim().to_lowercase();
    let mut out = String::new();
    for c in t.chars() {
        let half = [('½', "1/2"), ('¼', "1/4"), ('¾', "3/4"), ('⅓', "1/3"), ('⅔', "2/3"), ('⅛', "1/8"), ('⅜', "3/8"), ('⅝', "5/8"), ('⅞', "7/8"), ('⅕', "1/5"), ('⅖', "2/5"), ('⅗', "3/5"), ('⅘', "4/5"), ('⅙', "1/6"), ('⅚', "5/6")].iter().find(|h| h.0 == c);
        match (half, c) {
            (Some((_, f)), _) => { if out.ends_with(|c: char| c.is_ascii_digit()) { out.push(' ') } out += f }
            (_, '−' | '–') => out.push('-'),
            (_, '\u{a0}' | '\u{202f}') => out.push(' '),
            (_, '⁄') => out.push('/'),
            _ => out.push(c),
        }
    }
    out.replace("minus ", "-")
}
/// Without what stands in front, `x =`, and behind, the unit.
fn bare<'a>(t: &'a str, units: &[&str]) -> &'a str {
    let t = t.trim();
    let t = t.split_once('=').filter(|(a, _)| a.trim().chars().count() < 6).map_or(t, |x| x.1).trim();
    let t = t.strip_prefix(['€', '$', '£']).filter(|_| units.contains(&"€")).unwrap_or(t).trim();
    // The longest one that fits: cm² ends with no other, but "per cent" ends with cent
    let u = units.iter().filter(|u| t.ends_with(**u)).max_by_key(|u| u.len());
    u.map_or(t, |u| t[..t.len() - u.len()].trim())
}
/// 3, -3.5, 3,5, 1,200, 7/8, 1 3/4
fn number(t: &str) -> Option<Rat> {
    let t = t.trim();
    if t.len() > 24 { return None }
    let (sign, t) = match t.strip_prefix('-') { Some(r) => (-1, r.trim()), None => (1, t.strip_prefix('+').unwrap_or(t).trim()) };
    let digits = |t: &str| (!t.is_empty() && t.len() < 16 && t.bytes().all(|b| b.is_ascii_digit())).then(|| t.parse::<i64>().ok()).flatten();
    let over = |t: &str| -> Option<Rat> { let (a, b) = t.split_once('/')?; let b = digits(b.trim()).filter(|b| *b != 0)?; Some(Rat::new(digits(a.trim())?.into(), b.into())) };
    let one = |t: &str| -> Option<Rat> {
        if let Some(n) = digits(t) { return Some(Rat::from(n)) }
        let groups = t.split(',').collect::<Vec<_>>();
        if groups.len() > 1 && groups[0].len() < 4 && !groups[0].starts_with('0') && groups[1..].iter().all(|g| g.len() == 3) { return digits(&groups.concat()).map(Rat::from) }
        let (a, b) = t.split_once(['.', ','])?;
        let whole = if a.is_empty() { 0 } else { digits(a)? };
        let part = digits(b).filter(|_| b.len() < 9)?;
        Some(&Rat::from(whole) + &Rat::new(part.into(), 10i64.pow(b.len() as u32).into()))
    };
    let v = if let Some(r) = over(t) { r } else if let Some((w, f)) = t.split_once(' ') { &Rat::from(digits(w.trim())?) + &over(f.trim())? } else { one(t)? };
    Some(&v * &Rat::from(sign))
}
/// Several numbers: 2 and 3; x = 2 or x = 3; ±7; {-3, -2}
fn several(t: &str) -> Option<Vec<Rat>> {
    let t = t.trim_matches(['{', '}', '(', ')', ' ']);
    if let Some(n) = bare(t, &[]).strip_prefix('±') { let n = number(n)?; return Some(vec![&n * &Rat::from(-1), n]) }
    let t = [" or ", " and ", ";", "|"].iter().fold(t.to_string(), |t, w| t.replace(w, ", "));
    // 3,5 alone may be one number with a decimal comma, but here several numbers are asked for
    t.split(',').map(str::trim).filter(|p| !p.is_empty()).map(|p| number(bare(p, &[]))).collect()
}
/// Only letters of the answer, digits and signs: nothing that somebody types here can start a program.
fn formula(t: &str, letters: &str) -> Option<Expr> {
    let small = t.chars().all(|c| c.is_ascii_digit() || letters.contains(c) || "+-*/^(). ·×²³⁴⁵⁶⁷⁸⁹⁰¹".contains(c));
    if t.is_empty() || t.len() > 80 || !small { return None }
    let e = parse_math(&t.replace(['·', '×'], "*")).ok()?;
    // (x+1)^999 would take a while
    let tame = !e.any(&mut |p| p.args_of("Power").is_some_and(|p| p.get(1).and_then(|n| n.as_rat()).is_none_or(|n| n.to_f64().abs() > 20.0)));
    tame.then_some(e)
}
fn letters(t: &str) -> String {
    t.chars().filter(|c| c.is_ascii_alphabetic()).collect()
}
fn read(kind: char, typed: &str, answer: &str, units: &[&str]) -> Option<Said> {
    let t = plain(typed);
    match kind {
        'n' | 'f' | 'd' => {
            let b = bare(&t, units);
            if b == "none" || b == "no solution" || b == "zero" { return Some(Said::Numbers(vec![Rat::from(0)])) }
            number(b).map(|n| Said::Numbers(vec![n]))
        }
        'r' => { let mut v = several(&t)?; v.sort(); v.dedup(); (!v.is_empty()).then_some(Said::Numbers(v)) }
        'q' => {
            let t = ["remainder", "rem.", "rem", "rest", "r"].iter().fold(t, |t, w| t.replace(w, ","));
            let v = t.split(',').map(|p| number(p.trim_matches([' ', ':']))).collect::<Option<Vec<_>>>()?;
            match v.len() { 2 => Some(Said::Numbers(v)), 1 => Some(Said::Numbers(vec![v[0].clone(), Rat::from(0)])), _ => None }
        }
        'o' => several(&t).filter(|v| v.len() == 2).map(Said::Numbers),
        'e' | 'p' => {
            let b = t.split_once('=').filter(|(a, _)| a.trim() == "y" || a.trim() == "f(x)").map_or(&*t, |x| x.1).trim();
            formula(b, &letters(answer)).map(Said::Formula)
        }
        _ => Some(Said::Words(t.trim_start_matches("on ").trim_matches('"').into())),
    }
}
fn same(cx: &mut Cx, a: &Said, b: &Said) -> R<bool> {
    Ok(match (a, b) {
        (Said::Formula(a), Said::Formula(b)) => {
            let apart = Expr::call("Expand", vec![Expr::call("Subtract", vec![a.clone(), b.clone()])]);
            cx.quietly(&apart, 1_000_000)?.is_some_and(|d| d.as_rat().is_some_and(|r| r.is_zero()))
        }
        (a, b) => a == b,
    })
}
/// The mark, and what is said to it. The way to the answer is not in it.
pub fn judge(cx: &mut Cx, t: &Task, typed: &str) -> R<(Mark, String)> {
    if typed.trim().is_empty() { return Ok((Mark::Empty, String::new())) }
    let (answer, places) = t.answer.split_once(';').map_or((t.answer, 0), |(a, p)| (a.trim(), p.trim().parse::<i32>().unwrap_or(0)));
    let how = || match t.kind {
        'r' => "Write the numbers with a comma between them".into(),
        'q' => "Write it as: 3 remainder 2".into(),
        'o' => "Write it as (1, 2)".into(),
        'e' | 'p' => format!("Write a formula with {}", letters(answer).chars().next().map_or(String::new(), String::from)),
        'w' => "Write one word".into(),
        _ if t.units.is_empty() => "Write one number, such as 7, 3/4 or 2.5".into(),
        _ => format!("Write one number. It is meant in {}", t.units[0]),
    };
    let said = read(t.kind, typed, answer, &t.units);
    for (wrong, say) in &t.slips {
        let slip = read(t.kind, wrong, answer, &t.units);
        let hit = match (&said, &slip) { (Some(a), Some(b)) => same(cx, a, b)?, _ => plain(typed).replace(' ', "") == plain(wrong).replace(' ', "") };
        if hit { return Ok((Mark::Wrong, format!("Not yet. {say}"))) }
    }
    let Some(said) = said else { return Ok((Mark::Unread, format!("This cannot be read here, so it is not marked. {}", how()))) };
    if let Said::Words(w) = &said {
        let known = answer.split('|').any(|a| a == w || w.strip_prefix(a).is_some_and(|r| r.starts_with([',', ' '])));
        let other = DAYS.contains(&&**w) || matches!(&**w, "yes" | "no");
        return Ok(if known { (Mark::Right, "Right.".into()) } else if other { (Mark::Wrong, "Not yet.".into()) } else { (Mark::Unread, format!("This word is not known here, so it is not marked. {}", how())) });
    }
    if t.kind == 'd' {
        let (Said::Numbers(v), Some(a)) = (&said, number(answer)) else { return Ok((Mark::Unread, how())) };
        let off = (v[0].to_f64() - a.to_f64()).abs() * 10f64.powi(places);
        return Ok(if off <= 0.6 { (Mark::Right, "Right.".into()) } else if off <= 10.0 { (Mark::Nearly, format!("Close. Round it to {places} {}, and use 3.1416 if there is a π in it.", if places == 1 { "place" } else { "places" })) } else { (Mark::Wrong, "Not yet.".into()) });
    }
    let Some(want) = read(t.kind, answer, answer, &t.units) else { return Ok((Mark::Unread, how())) };
    if same(cx, &said, &want)? {
        let typed = plain(typed);
        if t.kind == 'f' && !typed.contains('/') && typed.contains(['.', ',']) { return Ok((Mark::Nearly, "The value is right. Write it as a fraction.".into())) }
        if t.kind == 'f' && typed.rsplit_once('/').is_some_and(|(a, b)| {
            let end = a.rsplit(' ').find(|p| !p.is_empty()).unwrap_or("").trim_start_matches('-');
            match (number(end), number(bare(b, &t.units))) { (Some(a), Some(b)) => (&a / &b).den().to_i64() != b.num().to_i64(), _ => false }
        }) { return Ok((Mark::Nearly, "The value is right. The fraction can still be simplified.".into())) }
        if t.kind == 'p' && !typed.contains('(') { return Ok((Mark::Nearly, "That is the same, but still a sum. Write it as a product of brackets.".into())) }
        if t.kind == 'p' && !matches!(&said, Said::Formula(e) if matches!(e.head_name(), Some("Times" | "Power"))) { return Ok((Mark::Nearly, "That is the same, but no product yet.".into())) }
        return Ok((Mark::Right, "Right.".into()));
    }
    if let (Said::Numbers(v), Said::Numbers(w), 'r') = (&said, &want, t.kind) {
        if v.iter().all(|x| w.contains(x)) { return Ok((Mark::Nearly, "That is right, and there is another solution.".into())) }
        if w.iter().all(|x| v.contains(x)) { return Ok((Mark::Wrong, "Not yet. One of these is no solution: put each into the equation.".into())) }
    }
    Ok((Mark::Wrong, "Not yet.".into()))
}
/// The same for a task of one's own, whose answer is a number, a word or a formula.
pub fn own(cx: &mut Cx, answer: &Expr, typed: &str) -> R<(Mark, String)> {
    if typed.trim().is_empty() { return Ok((Mark::Empty, String::new())) }
    let t = plain(typed);
    let done = |b: bool| if b { (Mark::Right, "Right.".into()) } else { (Mark::Wrong, "Not yet.".into()) };
    if let Some(a) = answer.as_str() { return Ok(done(plain(a) == t)) }
    let said = number(bare(&t, &[])).map(Expr::from).or_else(|| formula(t.split_once('=').map_or(&*t, |x| x.1).trim(), &letters(&answer.to_string())));
    let Some(said) = said else { return Ok((Mark::Unread, "This cannot be read here, so it is not marked. Write a number or a formula".into())) };
    // An answer such as 3.5 or Pi is met by a rounded one as well
    let near = |x: &Expr| x.as_real().or_else(|| x.as_rat().map(|r| r.to_f64()));
    if let (Some(a), Some(b)) = (near(answer), near(&said)) { return Ok(done((a - b).abs() <= 1e-9 * a.abs().max(1.0))) }
    Ok(done(same(cx, &Said::Formula(said), &Said::Formula(answer.clone()))?))
}
/// The answer as a person writes it.
pub fn written(t: &Task) -> String {
    let a = t.answer.split([';', '|']).next().unwrap_or("").trim().replace('-', "\u{2212}");
    let unit = t.units.first().map_or(String::new(), |u| if matches!(*u, "%") { " %".into() } else { format!(" {u}") });
    match t.kind {
        'r' => a.split(',').map(|x| format!("x = {x}")).collect::<Vec<_>>().join(" or "),
        'q' => a.replacen(',', " remainder ", 1),
        'o' => format!("({})", a.replacen(',', ", ", 1)),
        'e' | 'p' => a.replace("^7", "⁷").replace("2 x", "2x"),
        // A decimal number is what most of these tasks speak about
        'n' => decimal(&a).unwrap_or(a) + &unit,
        _ => a + &unit,
    }
}
/// 7/10 as 0.7, where that ends.
fn decimal(a: &str) -> Option<String> {
    let (p, q) = a.split_once('/')?;
    let (p, q): (i64, i64) = (p.parse().ok()?, q.parse().ok()?);
    (1000 % q == 0).then(|| (p as f64 / q as f64).to_string())
}
/// The numbers of the answer, in the order of the sheet.
fn value(t: &Task) -> Vec<Rat> {
    t.answer.split(';').next().unwrap_or("").split(',').filter_map(|p| number(&plain(p))).collect()
}
/// Is this value of the engine the answer of the sheet?
pub fn agrees(cx: &mut Cx, t: &Task, v: &Expr) -> R<bool> {
    let list = || if v.is_list() { v.args().iter().map(Expr::as_rat).collect::<Option<Vec<_>>>() } else { v.as_rat().map(|r| vec![r]) };
    Ok(match t.kind {
        'w' => v.is_sym(if t.answer == "no" { "False" } else { "True" }),
        'e' | 'p' => match formula(t.answer, &letters(t.answer)) { Some(a) => same(cx, &Said::Formula(a), &Said::Formula(v.clone()))?, None => false },
        'd' => {
            let places = t.answer.split_once(';').and_then(|p| p.1.trim().parse::<i32>().ok()).unwrap_or(0);
            let x = cx.value(&Expr::call("N", vec![v.clone()]))?.as_real();
            x.zip(value(t).first()).is_some_and(|(x, a)| (x - a.to_f64()).abs() * 10f64.powi(places) <= 0.5)
        }
        'r' => list().is_some_and(|mut l| { l.sort(); l == value(t) }),
        _ => list().is_some_and(|l| l == value(t)),
    })
}
