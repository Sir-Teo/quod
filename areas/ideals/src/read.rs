//! Equations and formulas as people type them, several in a row.
use crate::system::items;
use quod_expr::{parse_math, Expr};

/// A formula in school notation; a longer word that is no function is a word of the question.
fn formula(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['.', '?', ',']).replace(['²'], "^2").replace(['³'], "^3").replace('−', "-");
    if t.is_empty() || t.contains(['<', '>']) { return None }
    let e = parse_math(&t).ok()?;
    let e = e.rebuild(&|_| false, &mut |t| apart(&t).unwrap_or(t));
    let odd = |t: &Expr| t.as_sym().is_some_and(|s| s.name().chars().count() > 1 && !s.name().starts_with(char::is_uppercase) && !GREEK.contains(&s.name())) || t.as_str().is_some() || t.is_list();
    (!e.any(&mut |t| odd(t))).then_some(e)
}
/// ab stands for a b, unless it is a word.
fn apart(e: &Expr) -> Option<Expr> {
    const WORDS: &[&str] = &["in", "of", "is", "at", "to", "or", "as", "by", "an", "be", "do", "if", "it", "on", "so", "up", "us", "we", "me", "my", "no", "the", "and", "for", "are", "can", "you", "how", "has", "but", "not", "all", "any", "its", "pi", "mod", "tau", "phi"];
    let n = e.as_sym()?.name().to_string();
    ((2..=3).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_lowercase()) && !WORDS.contains(&n.as_str())).then(|| Expr::call("Times", n.chars().map(|c| Expr::sym(&c.to_string())).collect()))
}
const GREEK: &[&str] = &["theta", "phi", "lambda", "tau", "alpha", "beta"];
/// Letters, numbers and functions of them, and no statement, text or thing.
pub fn plain(e: &Expr) -> bool {
    const HEADS: &[&str] = &["Plus", "Times", "Power", "Subtract", "Divide", "Minus", "Sin", "Cos", "Tan", "Cot", "Sec", "Csc", "Sinh", "Cosh", "Tanh", "Sqrt", "Exp"];
    if e.as_sym().is_some() { return !matches!(e.as_sym().map(|s| s.name()), Some("True" | "False" | "Infinity" | "Indeterminate" | "Automatic" | "None" | "All" | "I")) }
    if e.as_rat().is_some() { return true }
    e.head_name().is_some_and(|h| HEADS.contains(&h)) && !e.args().is_empty() && e.args().iter().all(plain)
}
fn is_equation(e: &Expr) -> bool {
    e.args_of("Equal").is_some_and(|a| a.len() == 2 && a.iter().all(plain))
}
/// What one pair of round brackets holds that goes around everything: (x^2, y), and not (x + y)(x - y)
fn round(t: &str) -> Option<&str> {
    let inside = t.strip_prefix('(')?.strip_suffix(')')?;
    let mut depth = 0;
    inside.chars().all(|c| { match c { '(' => depth += 1, ')' => depth -= 1, _ => {} } depth >= 0 }).then_some(inside)
}
/// Pieces at the commas and at "and" that stand outside of brackets.
fn split(t: &str) -> Vec<String> {
    let t = t.trim().trim_end_matches(['.', '?']);
    let t = t.strip_prefix(['{', '[']).and_then(|t| t.strip_suffix(['}', ']'])).or(round(t)).unwrap_or(t).replace(" and ", ",").replace(';', ",").replace(" & ", ",").replace('\n', ",");
    let (mut v, mut from, mut depth) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c { '(' | '{' | '[' => depth += 1, ')' | '}' | ']' => depth -= 1, ',' if depth == 0 => { v.push(t[from..k].trim().to_string()); from = k + 1 } _ => {} }
    }
    v.push(t[from..].trim().to_string());
    v.retain(|p| !p.is_empty());
    v
}
fn cut<'t>(t: &'t str, words: &[&str]) -> &'t str {
    let mut t = t.trim();
    while let Some(r) = words.iter().find_map(|w| t.get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w)).and(t.get(w.len()..)).filter(|r| r.starts_with(' '))) { t = r.trim_start() }
    t
}
/// x^2 + y^2 - 1, x - y; also with equations between them
pub fn polynomials(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "ideal", "polynomials", "polynomial", "generated", "by", "equations", "system", "of"]);
    let e = Expr::list(split(t).iter().map(|p| formula(p)).collect::<Option<Vec<_>>>()?);
    are_polynomials(&e).then_some(e)
}
pub fn are_polynomials(e: &Expr) -> bool {
    e.is_list() && (1..=12).contains(&e.args().len()) && e.args().iter().all(|p| plain(p) || is_equation(p)) && !e.variables().is_empty()
}
/// x + y = 5 and x y = 6, or one equation; a letter that only gets its number is left to those who put numbers in.
pub fn given(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "equations", "equation", "that", "we", "know", "have", "numbers", "two", "satisfy"]);
    let e = Expr::list(split(t).iter().map(|p| if p.contains('=') { formula(p) } else { None }).collect::<Option<Vec<_>>>()?);
    is_given(&e).then_some(e)
}
pub fn is_given(e: &Expr) -> bool {
    let e = Expr::list(items(e));
    let bare = |q: &Expr| q.args_of("Equal").is_some_and(|a| a[0].as_sym().is_some() && a[1].variables().is_empty() || a[1].as_sym().is_some() && a[0].variables().is_empty());
    (1..=12).contains(&e.args().len()) && e.args().iter().all(is_equation) && !e.variables().is_empty() && !e.args().iter().all(bare)
}
/// A formula and not a letter alone: for letters there is Solve.
pub fn wanted(t: &str) -> Option<Expr> {
    let e = formula(cut(t, &["the", "value", "values", "of", "expression", "number"]))?;
    is_wanted(&e).then_some(e)
}
pub fn is_wanted(e: &Expr) -> bool {
    plain(e) && !e.variables().is_empty() && e.as_sym().is_none()
}
pub fn polynomial(t: &str) -> Option<Expr> {
    formula(cut(t, &["the", "polynomial"])).filter(|e| plain(e) && !e.variables().is_empty())
}
/// The same or a number: 1 lies in some ideals
pub fn constant(t: &str) -> Option<Expr> {
    formula(cut(t, &["the", "polynomial"])).filter(plain)
}
pub const ORDERS: [(&str, &str); 3] = [("Lexicographic", "lex|lexicographic|lexicographical"), ("DegreeLexicographic", "grlex|deglex|graded lex|graded lexicographic|degree lexicographic"), ("DegreeReverseLexicographic", "grevlex|degrevlex|graded reverse lex|graded reverse lexicographic|degree reverse lexicographic")];
/// The order in which the terms are written, by one of its names
pub fn order(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim());
    ORDERS.iter().find(|o| o.1.split('|').any(|n| n == t.trim_end_matches(" order"))).map(|o| Expr::str(o.0))
}
pub fn are_letters(e: &Expr) -> bool {
    items(e).iter().all(|x| x.as_sym().is_some() && !x.variables().is_empty()) && !items(e).is_empty()
}
/// t; x and y
pub fn letters(t: &str) -> Option<Expr> {
    let mut v = split(t).iter().map(|p| formula(p)).collect::<Option<Vec<_>>>()?;
    Some(if v.len() == 1 { v.remove(0) } else { Expr::list(v) }).filter(are_letters)
}
/// (4, 6); 4 and 6: whole numbers that make an ideal
pub fn numbers(t: &str) -> Option<Expr> {
    let v = split(cut(t, &["the", "ideal", "numbers", "generated", "by"])).iter().map(|p| p.replace('−', "-").parse::<i64>().ok()).collect::<Option<Vec<_>>>()?;
    Some(Expr::ints(v)).filter(are_numbers)
}
pub fn are_numbers(e: &Expr) -> bool {
    e.is_list() && (1..=20).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).is_some_and(|x| x.as_int().is_some()))
}
/// x + y and x y; with names, s = x + y and p = x y
pub fn formulas(t: &str) -> Option<Expr> {
    let e = Expr::list(split(cut(t, &["the", "sum", "terms", "of"])).iter().map(|p| formula(p)).collect::<Option<Vec<_>>>()?);
    are_formulas(&e).then_some(e)
}
pub fn are_formulas(e: &Expr) -> bool {
    e.is_list() && (1..=6).contains(&e.args().len()) && e.args().iter().all(|p| plain(named(p).map_or(p, |n| n.1)) && !p.variables().is_empty())
}
/// s = x + y as the name and the formula
pub fn named(e: &Expr) -> Option<(&Expr, &Expr)> {
    match e.args_of("Equal") { Some([s, f]) if s.as_sym().is_some() && !f.contains(s) => Some((s, f)), _ => None }
}
/// x = t^2, y = t^3; (cos t, sin t); x(t) = t^2, y(t) = t^3
pub fn moving(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "parametric", "parametrised", "parametrized", "curve", "surface", "equations", "equation", "point", "given", "by", "with", "r(t)", "="]);
    let low = ["(t)", "(u,v)", "(u, v)", "(θ)", "(theta)", "(s)"].iter().fold(t.to_string(), |s, p| ["x", "y", "z"].iter().fold(s, |s, x| s.replace(&format!("{x}{p} ="), &format!("{x} =")).replace(&format!("{x}{p}="), &format!("{x} ="))));
    let bare = low.trim().strip_prefix(['(', '<']).and_then(|t| t.strip_suffix([')', '>'])).filter(|i| split(i).len() > 1 && !i.contains('=')).unwrap_or(&low);
    let e = Expr::list(split(bare).iter().map(|p| formula(p)).collect::<Option<Vec<_>>>()?);
    is_moving(&e).then_some(e)
}
pub fn is_moving(e: &Expr) -> bool {
    e.is_list() && e.args().iter().all(|p| plain(p) || is_equation(p)) && crate::curve::parts(e).is_some()
}
pub fn said(e: &Expr) -> String {
    let one = |e: &Expr| e.args_of("Equal").map_or_else(|| e.to_string(), |a| format!("{} = {}", a[0], a[1]));
    items(e).iter().map(one).collect::<Vec<_>>().join(", ")
}
