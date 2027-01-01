//! What stands under a root. Said aloud, a root ends nowhere: "square root of x^2 + 9" can be the root of the whole sum or of its first
//! part, and only the person who asked knows. And behind a number `m^2` is a unit: the side of a square of 50 m^2 is 7.07 m.
use crate::found::{neat, short, Found, Reply};
use crate::page::*;
use crate::words::fits;
use quod_area::unit;
use quod_engine::units;
use quod_expr::Expr;
use quod_num::Rat;

const ROOTS: &[(&str, &str, i64)] = &[
    ("(what) (is) (find|calculate|compute|work-out) (the) square-root|squareroot of *", "sqrt", 2),
    ("(what) (is) (find|calculate|compute|work-out) (the) cube|cubic|third|3rd root of *", "cbrt", 3),
    ("(what) (is) (find|calculate|compute|work-out) (the) cuberoot of *", "cbrt", 3),
    ("(what) (is) (find|calculate|compute|work-out) (the) fourth|4th root of *", "root4", 4),
    ("(what) (is) (find|calculate|compute|work-out) (the) root of *", "sqrt", 2),
    ("(what) (is) (find|calculate|compute|work-out) (the) sqrt of *", "sqrt", 2),
];
fn under(t: &str) -> Option<(&str, &'static str, i64, bool)> {
    let t = t.trim_end_matches(['?', '.', ' ', '=']);
    for (p, f, n) in ROOTS { if let Some(c) = fits(t, p).first() { return Some((c[0].trim(), f, *n, true)) } }
    // sqrt(50 m^2)
    for (f, n) in [("sqrt", 2), ("cbrt", 3), ("√", 2), ("∛", 3)] {
        let Some(r) = t.strip_prefix(f).map(str::trim_start) else { continue };
        if r.starts_with('(') && whole(r) { return Some((&r[1..r.len() - 1], if n == 2 { "sqrt" } else { "cbrt" }, n, false)) }
    }
    None
}
/// Is this one bracket from its first sign to its last?
fn whole(t: &str) -> bool {
    let mut d = 0;
    t.ends_with(')') && t.char_indices().all(|(k, c)| { d += (c == '(') as i32 - (c == ')') as i32; d > 0 || k + 1 == t.len() })
}
/// The first part and the rest behind a sign that is in no bracket
fn cut(t: &str) -> Option<(&str, char, &str)> {
    let (mut d, b) = (0, t.as_bytes());
    for (k, c) in t.char_indices() {
        d += matches!(c, '(' | '[' | '{') as i32 - matches!(c, ')' | ']' | '}') as i32;
        let spaced = k > 0 && b[k - 1] == b' ' && b.get(k + 1) == Some(&b' ');
        let alone = d == 0 && k > 0 && match c { '+' => true, '-' | '*' | '/' | 'x' | '×' | '·' => spaced || c == '×' || c == '·', _ => false };
        if alone {
            let (x, y) = (t[..k].trim(), t[k + c.len_utf8()..].trim());
            return (!x.is_empty() && !y.is_empty()).then_some((x, match c { 'x' | '×' | '·' => '*', c => c }, y));
        }
    }
    None
}
/// A page that asks back, with both readings as links.
pub(super) fn unclear(t: &str) -> Option<Page> {
    if t.len() > 120 || t.contains(['=', '<', '>', '\n', ';']) { return None }
    // How the answer is wanted is no part of the sum
    let t = [" exactly", " simplified", " step by step", " in simplest form", " as a decimal"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(t).trim_end_matches([',', ' ', '-']);
    let (r, f, _, spoken) = under(t)?;
    let (a, sign, b) = if spoken { cut(r)? } else { return None };
    // Both parts have to be formulas: "square root of 16 - step by step" is none
    let math = |t: &str| { let t = t.replace(" x ", " * "); t.split(|c: char| !c.is_alphabetic()).all(|w| w.chars().count() < 2 || matches!(w, "pi" | "sin" | "cos" | "tan" | "ln" | "log" | "exp" | "sqrt")) && crate::words::math(&t).is_some() };
    if !math(a) || !math(b) || united(r).is_some() { return None }
    let write = |x: &str| if f == "root4" { format!("({x})^(1/4)") } else { format!("{f}({x})") };
    let b = b.replace(" x ", " * ").replace(" × ", " * ");
    let (all, first) = (write(&format!("{a} {sign} {b}")), format!("{} {sign} {b}", write(a)));
    // Root 4 * 9 is another thing, but 0 and 1 may come out alike
    let value = |t: &str| crate::words::math(t).and_then(|e| quod_engine::numeric::real(&e));
    if value(&all).zip(value(&first)).is_some_and(|(x, y)| (x - y).abs() < 1e-12) { return None }
    Some(Page { problem: Some(Problem { message: format!("Does the root go over all of it, or only over {a}? Write {all} or {first}."), word: None, nearest: vec![Link::new(all.clone(), all), Link::new(first.clone(), first)] }), ..Page::of(t) })
}
/// "50 m^2" and "2 * 9.81 m/s^2 * 10 m": numbers with units and signs between them, and no letter that is something else. The value
/// and its unit.
fn united(t: &str) -> Option<(Rat, String)> {
    const WORDS: &[(&str, &str)] = &[("square metres", "m^2"), ("square meters", "m^2"), ("square metre", "m^2"), ("square meter", "m^2"), ("cubic metres", "m^3"), ("cubic meters", "m^3"), ("cubic metre", "m^3"), ("cubic meter", "m^3"), ("square centimetres", "cm^2"), ("square centimeters", "cm^2"), ("cubic centimetres", "cm^3"), ("cubic centimeters", "cm^3"), ("square kilometres", "km^2"), ("square kilometers", "km^2"), ("square feet", "ft^2"), ("square foot", "ft^2"), ("cubic feet", "ft^3"), ("square inches", "in^2"), ("cubic inches", "in^3"), ("square miles", "mi^2"), ("square yards", "yd^2")];
    let t = WORDS.iter().fold(t.replace('²', "^2").replace('³', "^3"), |t, (a, b)| t.replace(a, b));
    let t = t.trim();
    if t.len() > 100 || !t.contains(|c: char| c.is_ascii_alphabetic()) { return None }
    // One amount
    if let Some((n, u)) = t.split_once(' ') {
        if let (Some(n), true) = (Rat::parse(n), unit::unit(u).is_some() && !u.contains(' ')) { return Some((n, u.into())) }
    }
    // A calculation: each name of a unit stands behind a number and a space, or behind another unit
    let w: Vec<&str> = t.split(' ').collect();
    let sign = |x: &str| matches!(x, "+" | "-" | "*" | "/" | "x" | "×");
    let bare = |x: &str| x.trim_matches(['(', ')']).to_string();
    for (k, x) in w.iter().enumerate() {
        let x = bare(x);
        if sign(&x) || Rat::parse(&x).is_some() { continue }
        if k == 0 || Rat::parse(&bare(w[k - 1])).is_none() || w[k - 1].ends_with(')') || unit::unit(&x).is_none() { return None }
    }
    let t = t.replace(" x ", " * ").replace('×', "*");
    // 10 m / 9.81 m/s^2 divides by all that stands behind the line
    let t = match t.split_once(" / ") { Some((a, b)) if !b.starts_with('(') && !b.contains(" / ") && !b.contains([' ']) => format!("{a} / ({b})"), Some((a, b)) if !b.starts_with('(') && !b.contains(" / ") && b.split(' ').count() == 2 => format!("{a} / ({b})"), _ => t };
    let c = units::calculate(&t)?.ok()?;
    Some((c.value, c.unit))
}
/// m^2/s^2 with half of every power
fn rooted(u: &str, n: i64) -> Option<String> {
    let mut out = String::new();
    for (k, p) in u.split_inclusive(['*', '/']).enumerate() {
        let (p, sign) = match p.chars().last() { Some(c @ ('*' | '/')) => (&p[..p.len() - 1], Some(c)), _ => (p, None) };
        let (b, e) = p.trim().split_once('^').map_or((p.trim(), 1), |(b, e)| (b, e.trim_matches(['(', ')']).parse::<i64>().unwrap_or(1)));
        if b == "1" && k == 0 { out.push('1') } else {
            if e % n != 0 { return None }
            out += &if e == n { b.to_string() } else { format!("{b}^{}", e / n) };
        }
        out.extend(sign);
    }
    Some(out)
}
pub(super) fn read(t: &str) -> Reply {
    if t.len() > 160 || t.contains(['\n', '=', '"', '[']) { return None }
    let (r, f, n, _) = under(t)?;
    let r = if whole(r) { &r[1..r.len() - 1] } else { r };
    // "in cm" behind it
    let (r, into) = match r.rsplit_once(" in ") { Some((a, b)) if unit::unit(b).is_some() => (a, Some(b)), _ => (r, None) };
    let (mut v, u) = united(r)?;
    if v.is_neg() { return None }
    let mut w = rooted(&u, n)?;
    if let Some(b) = into {
        let (from, to) = (unit::unit(&w)?, unit::unit(b)?);
        if from.dim != to.dim || !to.zero.is_zero() || from.pi != to.pi || from.root != to.root { return Some(Err(format!("The {} of {r} is in {w}, and {b} measures something else", if n == 2 { "root" } else { "cube root" }))) }
        let k = &from.factor / &to.factor;
        v = (0..n).fold(v, |v, _| &v * &k);
        w = b.to_string();
    }
    let x = neat(&Expr::call("Power", vec![Expr::rat(v.clone()), Expr::frac(1, n)]));
    let name = match n { 2 => "square root", 3 => "cube root", _ => "fourth root" };
    let d = short(&x, 10);
    let line = format!("{} {w}", if x.as_rat().is_some() { d.clone() } else { x.to_string() });
    let mut a = Found::new("units", format!("the {name} of {r}")).answer("Result", vec![line.as_str().into()], Grade::EXACT, "Worked out exactly, the number and its unit").value(&x);
    if let Some(a) = a.answer.as_mut() { (a.decimal, a.value) = ((x.as_rat().is_none()).then(|| format!("{d} {w}")), Some(Expr::call("Quantity", vec![x.clone(), Expr::str(&w)]))) }
    // A letter with a power is one too
    let letters: Vec<&str> = u.split(['*', '/', '^', '2', '3']).filter(|x| !x.is_empty()).collect();
    if letters.iter().all(|x| x.chars().count() == 1) {
        let other = format!("maths: {}", if f == "root4" { format!("({r})^(1/4)") } else { format!("{f}({r})") });
        a = a.as_usual(format!("{} {} here. With letters it is another question", letters.join(" and "), if letters.len() == 1 { "is a unit" } else { "are units" })).or(format!("the {name} with letters"), other);
    }
    Some(Ok(a.code(format!("Quantity[{v}, \"{u}\"]^(1/{n})"))))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String { read(t).map_or("none".into(), |r| r.map_or_else(|m| m, |f| f.answer.expect("an answer").lines[0].text.clone())) }
    #[test]
    fn a_unit_has_a_root() {
        for (q, a) in [
            ("square root of 50 m^2", "5*Sqrt[2] m"), ("square root of 25 cm^2", "5 cm"), ("cube root of 27 m^3", "3 m"), ("sqrt(50 m^2)", "5*Sqrt[2] m"), ("what is the square root of 49 square feet?", "7 ft"), ("sqrt(9 m^2 + 16 m^2)", "5 m"),
            ("sqrt(2 * 10 m / 9.81 m/s^2)", "20*Sqrt[545]/327 s"), ("sqrt(2 * 50 J / 4 kg)", "5 m/s"), ("third root of 8 cubic metres", "2 m"), ("sqrt(6.25 km²)", "2.5 km"), ("square root of 16 m^2 in cm", "400 cm"), ("the square root of 2 m^2 in cm", "100*Sqrt[2] cm"),
            // Letters, and units of which no root means anything
            ("sqrt(16m^2)", "none"), ("sqrt(x^2)", "none"), ("square root of 50", "none"), ("sqrt(4 m)", "none"), ("sqrt(9 m^2 + 16 n^2)", "none"), ("sqrt(3 kg)", "none"), ("square root of a b", "none"),
        ] { assert_eq!(say(q), a, "{q}") }
    }
    #[test]
    fn where_a_root_ends_is_asked() {
        for q in ["square root of x^2 + 9", "square root of 16 + 9", "root of a + b", "square root of 2 x 8", "cube root of 8 * 27", "what is the square root of 100 - 36?", "square root of 36 / 4", "square root of 12 * 3 exactly"] { assert!(unclear(q).is_some_and(|p| p.problem.is_some_and(|p| p.nearest.len() == 2)), "{q}") }
        for q in ["square root of 144", "square root of (x^2 + 9)", "sqrt(16) + 9", "sqrt(x^2 + 9)", "square root of 81 plus 1", "square root of 2 to 30 digits", "square root of 9 m^2 + 16 m^2", "root of x^2 - 4 = 0", "square root of 1 * 1", "square root of 2 in base 7", "square root of x^2"] { assert!(unclear(q).is_none(), "{q}") }
    }
}
