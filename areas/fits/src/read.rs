//! What people type for a fit: points in many notations, the name of a curve, a formula with letters.
use crate::curves;
use quod_area::{fold, unit};
use quod_expr::Expr;

pub fn num(e: &Expr) -> Option<f64> {
    quod_area::draw::num(e)
}
pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![s(k), v])
}
/// `(1, 2)`, `[1, 2]`, `{1, 2}` and `c(1, 2)` without what is around all of it.
fn bare(t: &str) -> &str {
    let t = t.trim();
    let u = t.strip_prefix("c(").map_or(t, |_| &t[1..]);
    let (b, mut depth) = (u.as_bytes(), 0i32);
    if !matches!((b.first(), b.last()), (Some(b'('), Some(b')')) | (Some(b'['), Some(b']')) | (Some(b'{'), Some(b'}'))) || b.len() < 2 { return t }
    for (k, c) in b.iter().enumerate() {
        match c { b'(' | b'[' | b'{' => depth += 1, b')' | b']' | b'}' => depth -= 1, _ => {} }
        if depth == 0 && k + 1 < b.len() { return t }
    }
    u[1..u.len() - 1].trim()
}
fn cell(t: &str) -> Option<Expr> {
    unit::exact(t.trim().trim_start_matches('+')).filter(|x| x.as_rat().is_some())
}
/// 1, 2 and 5; 1 2 5; {1, 2, 5}
fn numbers(t: &str) -> Option<Vec<Expr>> {
    let t = bare(t).replace(", and ", ", ").replace(" and ", ", ");
    let t = t.trim().trim_end_matches([',', ';']);
    if t.contains([',', ';']) { t.split([',', ';']).map(cell).collect() } else { t.split_whitespace().map(cell).collect() }
}
/// At this sign outside of brackets.
fn split<'t>(t: &'t str, at: &dyn Fn(char) -> bool) -> Vec<&'t str> {
    let (mut v, mut from, mut depth) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c { '(' | '[' | '{' => depth += 1, ')' | ']' | '}' => depth -= 1, _ => {} }
        if depth == 0 && at(c) { v.push(&t[from..k]); from = k + c.len_utf8(); }
    }
    v.push(&t[from..]);
    v.into_iter().map(str::trim).filter(|p| !p.is_empty()).collect()
}
fn point(x: &Expr, y: &Expr) -> Expr {
    Expr::list(vec![x.clone(), y.clone()])
}
fn zip(x: Vec<Expr>, y: Vec<Expr>) -> Option<Expr> {
    (x.len() == y.len() && x.len() > 1).then(|| Expr::list(x.iter().zip(&y).map(|(x, y)| point(x, y)).collect()))
}
fn couples(v: Vec<Vec<Expr>>) -> Option<Expr> {
    (v.len() > 1 && v.iter().all(|p| p.len() == 2)).then(|| Expr::list(v.into_iter().map(Expr::list).collect()))
}
/// x1 = 1, y1 = 10, x2 = 3, y2 = 20
fn numbered(t: &str) -> Option<Expr> {
    let clean = t.replace(['=', ',', ';'], " ").replace(" and ", " ");
    let w: Vec<&str> = clean.split_whitespace().collect();
    if w.len() < 8 || w.len() % 4 != 0 { return None }
    let of = |axis: &str, k: usize| w.chunks(2).find(|p| p[0].strip_prefix(axis).is_some_and(|n| n == k.to_string())).and_then(|p| cell(p[1]));
    zip((1..=w.len() / 4).map(|k| of("x", k)).collect::<Option<_>>()?, (1..=w.len() / 4).map(|k| of("y", k)).collect::<Option<_>>()?)
}
/// Two lists with their names: `x 1 2 3 y 2 4 6`, `x = {1, 2}, y = {3, 4}`, `y = 3, 4 for x = 1, 2`.
fn named(t: &str) -> Option<Expr> {
    let word = |c: char| c.is_alphabetic();
    let at = |w: &str| t.match_indices(w).map(|m| m.0).find(|k| !t[..*k].ends_with(word) && !t[k + 1..].starts_with(word));
    let (x, y) = (at("x")?, at("y")?);
    let part = |from: usize, to: usize| {
        let p = t.get(from + 1..to)?.trim().trim_start_matches(['=', ':', ' ']);
        let p = ["values", "are ", "is "].iter().find_map(|w| p.strip_prefix(w)).unwrap_or(p);
        let p = p.trim().trim_end_matches([',', ';']).trim_end();
        let p = ["and", "for", "with", "at", "when", "on", "against", "versus"].iter().find_map(|w| p.strip_suffix(w)).unwrap_or(p);
        numbers(p.trim().trim_end_matches([',', ';']))
    };
    let before = t[..x.min(y)].trim();
    if !before.is_empty() { return None }
    if x < y { zip(part(x, y)?, part(y, t.len())?) } else { zip(part(x, t.len())?, part(y, x)?) }
}
/// The points of a question. Values alone, 3, 5, 8, 9, stay a list: they are taken at 1, 2, 3, ..., and the answer says so.
pub fn points(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('−', "-").replace("->", ":");
    let t = t.trim().trim_start_matches("the points ").trim_start_matches("points ").trim_start_matches("data ").trim_start_matches([':', ' ']);
    if let Some(e) = numbered(t).or_else(|| named(t)) { return Some(e) }
    let all = bare(t);
    // Two numbers are one point and no two
    if all != t && !all.contains(['(', '[', '{']) { return numbers(all).filter(|v| v.len() > 2).map(Expr::list) }
    let t = all;
    if t.contains(['(', '[', '{']) {
        let clean = t.replace(" and ", " , ").replace(" then ", " , ");
        let parts = split(&clean, &|c| matches!(c, ',' | ';' | '\n'));
        // (1,2) (3,4) without a sign between them
        let parts: Vec<&str> = parts.iter().flat_map(|p| { let mut v = vec![]; let mut from = 0; for (k, c) in p.char_indices() { if matches!(c, ')' | ']' | '}') { v.push(p[from..=k].trim()); from = k + 1; } } if !p[from..].trim().is_empty() { v.push(p[from..].trim()); } v }).collect();
        if !parts.iter().all(|p| p.starts_with(['(', '[', '{']) || p.starts_with("c(")) { return None }
        let v: Vec<Vec<Expr>> = parts.iter().map(|p| numbers(p)).collect::<Option<_>>()?;
        if let [x, y] = &v[..] { if x.len() != 2 { return zip(x.clone(), y.clone()) } }
        return couples(v);
    }
    // 1:2, 2:4
    if t.contains(':') { return couples(split(t, &|c| matches!(c, ',' | ';' | '\n')).iter().map(|p| { let (a, b) = p.split_once(':')?; Some(vec![cell(a)?, cell(b)?]) }).collect::<Option<_>>()?) }
    for by in ['\n', ';'] {
        let rows = split(t, &|c| c == by);
        if rows.len() > 1 {
            let v: Vec<Vec<Expr>> = rows.iter().map(|p| numbers(p)).collect::<Option<_>>()?;
            if let [x, y] = &v[..] { if x.len() != 2 { return zip(x.clone(), y.clone()) } }
            return couples(v);
        }
    }
    // 1, 2, 3 and 2, 4, 7
    if let Some((a, b)) = [" and ", " against ", " with "].iter().find_map(|w| t.split_once(w)) {
        if let (Some(x), Some(y)) = (numbers(a), numbers(b)) { if y.len() > 1 { return zip(x, y) } }
    }
    // 1 2, 2 4, 3 8
    let rows = split(t, &|c| c == ',');
    if rows.len() > 1 && rows.iter().all(|p| p.split_whitespace().count() == 2) { return couples(rows.iter().map(|p| numbers(p)).collect::<Option<_>>()?) }
    numbers(t).filter(|v| v.len() > 2).map(Expr::list)
}
pub fn is_points(e: &Expr) -> bool {
    e.head_name() == Some("TimeSeries") || e.is_list() && e.len() > 1 && {
        let one = |k: usize| e.at(k);
        (0..e.len()).all(|k| one(k).is_some_and(|p| quod_area::draw::point(&p).is_some())) || e.len() > 2 && (0..e.len()).all(|k| one(k).is_some_and(|x| num(&x).is_some()))
    }
}
fn shown(x: &Expr) -> String {
    num(x).map_or_else(|| x.to_string(), |v| v.to_string())
}
pub fn said_points(e: &Expr) -> String {
    if !e.is_list() { return e.to_string() }
    let v: Vec<String> = (0..e.len()).filter_map(|k| e.at(k)).map(|p| if p.is_list() { format!("({}, {})", p.at(0).map_or(String::new(), |x| shown(&x)), p.at(1).map_or(String::new(), |x| shown(&x))) } else { shown(&p) }).collect();
    if v.len() > 12 { format!("{}, ... ({} points)", v[..8].join(", "), v.len()) } else { v.join(", ") }
}

// ---------- the curve ----------
pub fn curve(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('-', " ");
    let mut t = t.as_str();
    for w in ["a ", "an ", "the "] { t = t.strip_prefix(w).unwrap_or(t) }
    for w in [" curve", " function", " model", " law", " equation", " growth curve", " trendline", " trend line", " trend", " polynomial"] { t = t.strip_suffix(w).unwrap_or(t) }
    if let Some(c) = curves::find(t) { return Some(s(c.name)) }
    // degree 4, 4th degree, order 3
    let t = t.trim_start_matches("polynomial ").trim_start_matches("of ").trim_end_matches(" polynomial");
    let w: Vec<&str> = t.split_whitespace().collect();
    let n = match w[..] { ["degree" | "order", n] => n, [n, "degree" | "order"] => n.trim_end_matches("th").trim_end_matches("rd").trim_end_matches("nd").trim_end_matches("st"), _ => return None };
    let n: usize = n.parse().ok()?;
    match n { 1..=3 => Some(s(["line", "parabola", "cubic"][n - 1])), 4..=9 => Some(s(format!("degree {n}"))), _ => None }
}
pub fn is_curve(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| curves::find(t).is_some_and(|c| c.name == t) || matches!(curves::degree(t), Some(4..=9)))
}
/// Text without the letters of a function: `y = a exp(-k t)`, `y1 ~ a x1^2 + b`. The right side alone is kept.
pub fn formula(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = t.strip_prefix("the curve ").or(t.strip_prefix("the formula ")).or(t.strip_prefix("the function ")).or(t.strip_prefix("the model ")).unwrap_or(t);
    let right = match t.split_once(['~', '=']) {
        Some((l, r)) => {
            let l = l.trim();
            let l = l.split_once('(').filter(|p| p.1.ends_with(')')).map_or(l, |p| p.0);
            if l.is_empty() || l.len() > 2 || !l.starts_with(char::is_alphabetic) { return None }
            r
        }
        None => t,
    };
    let e = quod_expr::parse_math(right.trim()).ok()?;
    // As Desmos writes them: x1 is x
    let e = e.rebuild_with(&|e| (e.as_sym()?.name() == "x1").then(|| Expr::sym("x")), &mut |t| t);
    is_formula(&e).then_some(e)
}
/// `y = 2x + 1`: a curve that is settled, with no letter but that of its axis.
pub fn settled(t: &str) -> Option<Expr> {
    let t = t.trim();
    let right = match t.split_once('=') { Some((l, r)) if matches!(l.trim(), "y" | "f(x)" | "y(x)" | "f(t)" | "y(t)") => r, Some(_) => return None, None => t };
    quod_expr::parse_math(right.trim()).ok().filter(is_settled)
}
pub fn is_settled(e: &Expr) -> bool {
    !e.is_list() && e.as_str().is_none() && matches!(&letters(e)[..], [x] if x == "x" || x == "t")
}
/// 1, 1, 2 or {1, 1, 2}
pub fn weights(t: &str) -> Option<Expr> {
    numbers(&fold(t.trim())).map(Expr::list).filter(is_weights)
}
pub fn is_weights(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && (0..e.len()).all(|k| e.at(k).and_then(|x| num(&x)).is_some_and(|x| x >= 0.0))
}
pub fn letters(e: &Expr) -> Vec<String> {
    let mut v = vec![];
    e.any(&mut |t| { if let Some(s) = t.as_sym() { let n = s.name(); if !quod_expr::is_constant_sym(s) && n.chars().count() <= 4 && (n.chars().count() == 1 || n.starts_with(char::is_lowercase)) && !v.iter().any(|x| x == n) { v.push(n.to_string()) } } false });
    v
}
/// The letter that is the x of the data, and the others.
pub fn roles(e: &Expr) -> Option<(String, Vec<String>)> {
    let all = letters(e);
    let x = ["x", "t", "s", "n", "z"].iter().find(|x| all.iter().any(|a| a == *x))?.to_string();
    let rest = all.into_iter().filter(|a| *a != x).collect::<Vec<_>>();
    (!rest.is_empty()).then_some((x, rest))
}
pub fn is_formula(e: &Expr) -> bool {
    const F: &[&str] = &["Plus", "Times", "Power", "Sqrt", "Log", "Exp", "Sin", "Cos", "Tan", "ArcTan", "Sinh", "Cosh", "Tanh", "Abs", "Erf"];
    let odd = |t: &Expr| t.is_list() || t.as_str().is_some() || t.head_name().is_some_and(|h| !t.args().is_empty() && !F.contains(&h));
    !e.any(&mut |t| odd(t)) && roles(e).is_some()
}
pub fn number(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = ["x = ", "x=", "y = ", "y=", "t = ", "t="].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    cell(t)
}
