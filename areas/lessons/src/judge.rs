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
    // 7 × 24 = 168, x = 5, about 31.4
    let t = t.rsplit_once('=').map_or(t, |x| x.1).trim();
    let t = ["about ", "approximately ", "approx. ", "approx ", "ca. ", "it is ", "≈", "~"].iter().fold(t, |t, w| t.strip_prefix(w).unwrap_or(t));
    let t = t.strip_prefix(['€', '$', '£']).filter(|_| units.contains(&"€")).unwrap_or(t).trim();
    // The longest one that fits: cm² ends with no other, but "per cent" ends with cent
    let u = units.iter().filter(|u| t.ends_with(**u)).max_by_key(|u| u.len());
    u.map_or(t, |u| t[..t.len() - u.len()].trim())
}
/// 3, -3.5, 3,5, 1,200, 7/8, 1 3/4
fn number(t: &str) -> Option<Rat> {
    numbers(t).into_iter().next()
}
/// A comma or a point before three figures says two things, 1,250 and 1.250, and a gap is one in 1 250: both are given, first the one of English.
fn numbers(t: &str) -> Vec<Rat> {
    let groups = |c: char| t.trim().trim_start_matches(['-', '+', ' ']).split(c).enumerate().all(|(k, g)| g.bytes().all(|b| b.is_ascii_digit()) && if k == 0 { (1..4).contains(&g.len()) && !g.starts_with('0') } else { g.len() == 3 });
    let many = |c: char| (t.contains(c) && groups(c)).then(|| t.replace(c, "")).and_then(|t| plain_number(&t));
    let one = plain_number(t);
    let both = if t.contains(',') { [many(','), one] } else if t.contains(' ') { [one, many(' ')] } else { [one, many('.')] };
    both.into_iter().flatten().collect()
}
fn plain_number(t: &str) -> Option<Rat> {
    let t = t.trim();
    if t.len() > 24 { return None }
    let (sign, t) = match t.strip_prefix('-') { Some(r) => (-1, r.trim()), None => (1, t.strip_prefix('+').unwrap_or(t).trim()) };
    let digits = |t: &str| (!t.is_empty() && t.len() < 16 && t.bytes().all(|b| b.is_ascii_digit())).then(|| t.parse::<i64>().ok()).flatten();
    let over = |t: &str| -> Option<Rat> { let (a, b) = t.split_once('/')?; let b = digits(b.trim()).filter(|b| *b != 0)?; Some(Rat::new(digits(a.trim())?.into(), b.into())) };
    let one = |t: &str| -> Option<Rat> {
        if let Some(n) = digits(t) { return Some(Rat::from(n)) }
        let (a, b) = t.split_once(['.', ','])?;
        let whole = if a.is_empty() { 0 } else { digits(a)? };
        // A calculator gives 0.3333333333333333, of which nine places are enough
        if !b.bytes().all(|c| c.is_ascii_digit()) { return None }
        let b = &b[..b.len().min(9)];
        let part = digits(b)?;
        Some(&Rat::from(whole) + &Rat::new(part.into(), 10i64.pow(b.len() as u32).into()))
    };
    let v = if let Some(r) = over(t) { r } else if let Some((w, f)) = t.split_once(' ') { &Rat::from(digits(w.trim())?) + &over(f.trim())? } else { one(t)? };
    Some(&v * &Rat::from(sign))
}
/// Several numbers: 2 and 3; x = 2 or x = 3; ±7; {-3, -2}. A comma may stand between two numbers and inside of one: all that
/// can be meant is given.
fn several(t: &str) -> Vec<Vec<Rat>> {
    let t = t.trim_matches(['{', '}', '(', ')', ' ']);
    let b = bare(t, &[]);
    if let Some(n) = ["±", "+-", "+/-"].iter().find_map(|w| b.strip_prefix(w)) { return number(n).map(|n| vec![&n * &Rat::from(-1), n]).into_iter().collect() }
    let apart = [" or ", " and ", " & ", ", ", "|"].iter().fold(t.to_string(), |t, w| t.replace(w, ";"));
    let list = |by: &str| -> Option<Vec<Rat>> { let v = apart.split(|c| by.contains(c)).map(str::trim).filter(|p| !p.is_empty()).map(|p| number(bare(p, &[]))).collect::<Option<Vec<_>>>()?; (!v.is_empty()).then_some(v) };
    let mut all: Vec<_> = [list(",;"), list(";")].into_iter().flatten().collect();
    // -0,5,2 is -0.5 and 2
    let parts: Vec<_> = apart.split(',').collect();
    all.extend((1..parts.len()).filter_map(|k| Some(vec![number(bare(&parts[..k].join(","), &[]))?, number(bare(&parts[k..].join(","), &[]))?])));
    all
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
/// 10π and √2 are exact, and still no rounded number.
fn exact(t: &str) -> Option<f64> {
    if let Some(n) = ["√", "sqrt"].iter().find_map(|w| t.strip_prefix(w)) { return number(n.trim_matches(['(', ')', ' '])).map(|n| n.to_f64().sqrt()) }
    let n = ["π", "pi"].iter().find_map(|w| t.strip_suffix(w))?.trim_end_matches(['*', '×', '·', ' ']);
    number(if n.is_empty() { "1" } else { n }).map(|n| n.to_f64() * std::f64::consts::PI)
}
/// The same length, time or amount in another unit than the one of the task, as the number that is meant.
fn converted(t: &str, unit: &str) -> Option<Rat> {
    let q = quod_area::unit::read(t)?;
    let (n, from, to) = (q.args_of("Quantity")?[0].as_rat()?, quod_area::unit::of(&q)?, quod_area::unit::unit(unit)?);
    (from.dim == to.dim && from.zero.is_zero() && to.zero.is_zero() && from.coin == to.coin).then_some(())?;
    Some(&(&n * &from.factor) / &to.factor)
}
/// All that the typed answer can mean; nothing if it cannot be read.
fn read(kind: char, typed: &str, answer: &str, units: &[&str]) -> Vec<Said> {
    let t = plain(typed);
    let one = |v: Option<Said>| v.into_iter().collect();
    match kind {
        'n' | 'f' | 'd' => {
            let b = bare(&t, units);
            if matches!(b, "none" | "no" | "no solution" | "no real solution" | "zero") { return vec![Said::Numbers(vec![Rat::from(0)])] }
            // A part of something: 25 %, 1 in 4, 3 out of 8, 3 of 8, 5/8 of the pizza
            if kind == 'f' {
                if let Some(p) = ["%", "percent", "per cent"].iter().find_map(|w| b.strip_suffix(w)) { return numbers(p).into_iter().map(|n| Said::Numbers(vec![&n * &Rat::frac(1, 100)])).collect() }
                let whole = b.replace(" out of ", "/").replace(" in ", "/");
                let whole = match whole.split_once(" of ") { Some((a, b)) if b.starts_with(|c: char| c.is_ascii_digit()) => format!("{a}/{b}"), Some((a, _)) => a.to_string(), None => whole };
                return numbers(&whole).into_iter().map(|n| Said::Numbers(vec![n])).collect();
            }
            numbers(b).into_iter().map(|n| Said::Numbers(vec![n])).collect()
        }
        'r' => several(&t).into_iter().map(|mut v| { v.sort(); v.dedup(); Said::Numbers(v) }).collect(),
        'q' => {
            let t = ["remainder", "rem.", "rem", "rest", "r.", "r"].iter().fold(["with ", "and "].iter().fold(t, |t, w| t.replace(w, "")), |t, w| t.replace(w, ","));
            let v = t.split(',').map(|p| number(p.trim_matches([' ', ':']))).collect::<Option<Vec<_>>>().unwrap_or_default();
            // 7.6 and 7 3/5 say the same in another way: how to write it is told, and nothing is marked
            one(match v.len() { 2 => Some(Said::Numbers(v)), 1 if v[0].is_int() => Some(Said::Numbers(vec![v[0].clone(), Rat::from(0)])), _ => None })
        }
        'o' => several(&t).into_iter().filter(|v| v.len() == 2).map(Said::Numbers).collect(),
        'e' | 'p' => {
            let b = t.split_once('=').filter(|(a, _)| a.trim() == "y" || a.trim() == "f(x)").map_or(&*t, |x| x.1).trim();
            one(formula(b, &letters(answer)).map(Said::Formula))
        }
        _ => one(Some(Said::Words(["it is ", "it's ", "on ", "the ", "a "].iter().fold(&*t, |t, w| t.strip_prefix(w).unwrap_or(t)).trim_matches('"').into()))),
    }
}
/// Is one of the readings this one?
fn meets(cx: &mut Cx, all: &[Said], b: &Said) -> R<bool> {
    for a in all { if same(cx, a, b)? { return Ok(true) } }
    Ok(false)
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
        'f' => "Write a fraction, such as 3/4".into(),
        _ if t.units.is_empty() => "Write one number, such as 7, 3/4 or 2.5".into(),
        _ => format!("Write one number. It is meant in {}", t.units[0]),
    };
    let all = read(t.kind, typed, answer, &t.units);
    let want = read(t.kind, answer, answer, &t.units).into_iter().next();
    let right = match &want { Some(w) if t.kind != 'd' => meets(cx, &all, w)?, _ => false };
    for (wrong, say) in t.slips.iter().filter(|_| !right) {
        let slip = read(t.kind, wrong, answer, &t.units);
        let hit = match slip.first() { Some(b) if !all.is_empty() => meets(cx, &all, b)?, _ => plain(typed).replace(' ', "") == plain(wrong).replace(' ', "") };
        if hit { return Ok((Mark::Wrong, format!("Not yet. {say}"))) }
    }
    let (small, chance) = (plain(typed), t.text.contains("chance"));
    let percent = small.contains('%') || small.contains("percent") || small.contains("per cent");
    if let (Some(Said::Numbers(a)), 'n' | 'd') = (&want, t.kind) {
        let a = &a[0];
        // 3000 m where km are meant, a quarter where percent are
        let near = |x: f64| (x - a.to_f64()).abs() * 10f64.powi(places) <= if t.kind == 'd' { 0.6 } else { 0.0 };
        if let Some(u) = t.units.first() {
            if all.is_empty() && converted(&small, u).is_some_and(|x| near(x.to_f64())) { return Ok((Mark::Nearly, format!("The value is right. It is meant in {u}."))) }
            if *u == "%" && !percent && all.iter().any(|s| matches!(s, Said::Numbers(v) if &v[0] * &Rat::from(100) == *a)) { return Ok((Mark::Nearly, "The share is right. In percent it is a hundred times as much.".into())) }
        }
        if t.kind == 'd' && exact(bare(&small, &t.units)).is_some_and(near) { return Ok((Mark::Nearly, format!("That is exact. Now round it to {places} {}.", if places == 1 { "place" } else { "places" }))) }
    }
    let Some(said) = all.first() else { return Ok((Mark::Unread, format!("This cannot be read here, so it is not marked. {}", how()))) };
    if let Said::Words(w) = said {
        let known = answer.split('|').any(|a| a == w || w.strip_prefix(a).is_some_and(|r| r.starts_with([',', ' '])));
        let other = DAYS.contains(&&**w) || matches!(&**w, "yes" | "no");
        return Ok(if known { (Mark::Right, "Right.".into()) } else if other { (Mark::Wrong, "Not yet.".into()) } else { (Mark::Unread, format!("This word is not known here, so it is not marked. {}", how())) });
    }
    if t.kind == 'd' {
        let (Said::Numbers(v), Some(a)) = (said, number(answer)) else { return Ok((Mark::Unread, how())) };
        let off = all.iter().filter_map(|s| match s { Said::Numbers(v) => Some((v[0].to_f64() - a.to_f64()).abs()), _ => None }).fold((v[0].to_f64() - a.to_f64()).abs(), f64::min) * 10f64.powi(places);
        return Ok(if off <= 0.6 { (Mark::Right, "Right.".into()) } else if off <= 10.0 { (Mark::Nearly, format!("Close. Round it to {places} {}, and use 3.1416 if there is a π in it.", if places == 1 { "place" } else { "places" })) } else { (Mark::Wrong, "Not yet.".into()) });
    }
    let Some(want) = want else { return Ok((Mark::Unread, how())) };
    if let ('f', true, Said::Numbers(v), Said::Numbers(a)) = (t.kind, percent || small.contains(['.', ',']), said, &want) {
        // 33 % and 0.33 for a third
        if v != a && (v[0].to_f64() - a[0].to_f64()).abs() < 0.0051 { return Ok((Mark::Nearly, "Rounded, that is right. As a fraction it is exact: write it that way.".into())) }
    }
    if right {
        let typed = small;
        // A chance is told in percent and as 0.25 as well
        if t.kind == 'f' && percent && !chance { return Ok((Mark::Nearly, "The value is right. Write it as a fraction.".into())) }
        if t.kind == 'f' && !chance && !typed.contains('/') && typed.contains(['.', ',']) { return Ok((Mark::Nearly, "The value is right. Write it as a fraction.".into())) }
        if t.kind == 'f' && typed.rsplit_once('/').is_some_and(|(a, b)| {
            let end = a.rsplit(' ').find(|p| !p.is_empty()).unwrap_or("").trim_start_matches('-');
            match (number(end), number(bare(b, &t.units))) { (Some(a), Some(b)) => (&a / &b).den().to_i64() != b.num().to_i64(), _ => false }
        }) { return Ok((Mark::Nearly, "The value is right. The fraction can still be simplified.".into())) }
        if t.kind == 'e' && matches!((&want, said), (Said::Formula(w), Said::Formula(e)) if w.head_name() == Some("Power") && !e.args_of("Power").is_some_and(|p| p[1].as_rat().is_some())) { return Ok((Mark::Nearly, "That is the same, but not one power yet.".into())) }
        if t.kind == 'p' && !typed.contains('(') { return Ok((Mark::Nearly, "That is the same, but still a sum. Write it as a product of brackets.".into())) }
        if t.kind == 'p' && !matches!(said, Said::Formula(e) if matches!(e.head_name(), Some("Times" | "Power"))) { return Ok((Mark::Nearly, "That is the same, but no product yet.".into())) }
        return Ok((Mark::Right, "Right.".into()));
    }
    if let (Said::Numbers(v), Said::Numbers(w), 'r') = (said, &want, t.kind) {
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
    let b = bare(&t, &[]);
    let read = match b.strip_suffix('%') { Some(p) if answer.as_rat().is_some() => numbers(p).into_iter().map(|n| &n * &Rat::frac(1, 100)).collect(), _ => numbers(b) };
    let said = read.iter().find(|n| answer.as_rat().as_ref() == Some(*n)).or(read.first()).cloned().map(Expr::from).or_else(|| formula(b, &letters(&answer.to_string())));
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
