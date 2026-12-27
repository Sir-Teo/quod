//! What people type: points in many notations, points with a class, counts of classes, the names of methods.
use crate::base::{joined, place, rule, s, DISTANCES};
use crate::forest::METHODS;
use crate::linked::LINKAGES;
use quod_area::{draw::num, fold, unit};
use quod_expr::Expr;

pub fn cell(t: &str) -> Option<Expr> {
    unit::exact(t.trim().trim_start_matches('+')).filter(|x| x.as_rat().is_some())
}
/// 1, 2 and 5; 1 2 5
pub fn numbers(t: &str) -> Option<Vec<Expr>> {
    row(t, cell)
}
/// The same where one may be missing: 1, ?, 5
fn loose(t: &str) -> Option<Expr> {
    if matches!(fold(t.trim()).as_str(), "?" | "na" | "n/a" | "nan" | "missing") { Some(Expr::call("Missing", vec![])) } else { cell(t) }
}
fn gaps(t: &str) -> Option<Vec<Expr>> {
    row(t, loose).filter(|v| v.iter().filter(|x| num(x).is_some()).count() > 1)
}
fn row(t: &str, cell: fn(&str) -> Option<Expr>) -> Option<Vec<Expr>> {
    let t = t.trim().trim_end_matches([',', ';', '.']).replace(", and ", ", ").replace(" and ", ", ");
    let v: Vec<Expr> = if t.contains([',', ';']) { t.split([',', ';']).map(cell).collect::<Option<_>>()? } else { t.split_whitespace().map(cell).collect::<Option<_>>()? };
    (!v.is_empty()).then_some(v)
}
fn open(c: char) -> bool { matches!(c, '(' | '[' | '{') }
fn close(c: char) -> bool { matches!(c, ')' | ']' | '}') }
/// The brackets of a text and what stands before each of them: `red: (1, 2)`, `(1, 2) red`.
fn brackets(t: &str) -> Option<(Vec<(String, Vec<Expr>)>, String)> {
    let (mut v, mut rest) = (vec![], t);
    while let Some(k) = rest.find(open) {
        let end = k + rest[k..].find(close)?;
        let inside = &rest[k + 1..end];
        if inside.contains(open) { return None }
        v.push((rest[..k].to_string(), row(inside, loose)?));
        rest = &rest[end + 1..];
    }
    Some((v, rest.to_string()))
}
fn tidy(t: &str) -> String {
    fold(t.trim()).replace('−', "-")
}
/// {{1, 2}, {3, 4}} without the outer pair.
fn bare(t: &str) -> &str {
    let t = t.trim();
    let inner = t.strip_prefix(open).and_then(|u| u.strip_suffix(close));
    match inner { Some(u) if u.trim_start().starts_with(open) && u.trim_end().ends_with(close) => u.trim(), _ => t }
}
fn sign(t: &str) -> bool {
    matches!(t.trim(), "" | "," | ";" | "and" | ", and")
}
/// `(1, 1), (2, 1), (4, 3)`; `1, 2, 9, 10` are points on a line.
pub fn points(t: &str) -> Option<Expr> {
    // Not folded: Ann stays Ann
    let t = t.trim().replace('−', "-");
    let t = ["the points ", "points ", "the numbers ", "numbers ", "the values ", "values ", "data ", "the data "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let t = bare(t.trim_start_matches(':'));
    if t.contains(open) {
        let (v, end) = brackets(t)?;
        // {1, 2, 9} alone
        if let ([(b, v)], true) = (&v[..], end.trim().is_empty()) { if b.trim().is_empty() && v.len() > 2 { return Some(Expr::list(v.clone())) } }
        let named = v.iter().all(|p| !name(&p.0).is_empty());
        if !sign(&end) || !named && !v.iter().all(|p| sign(&p.0)) { return None }
        let d = v[0].1.len();
        if v.len() < 2 || named && v.iter().any(|p| p.1.len() != d) { return None }
        return Some(Expr::list(v.into_iter().map(|(b, p)| if named { rule(&name(&b), Expr::list(p)) } else { Expr::list(p) }).collect()));
    }
    gaps(t).filter(|v| v.len() > 2).map(Expr::list)
}
/// Centres to start from: points, or two and even one number.
pub fn starts(t: &str) -> Option<Expr> {
    points(t).or_else(|| numbers(bare(&tidy(t))).map(Expr::list))
}
pub fn is_starts(e: &Expr) -> bool {
    crate::base::is_points(e) || is_point(e)
}
/// Whole groups: {1, 2, 3} and {10, 12}; {(1, 1), (2, 1)}, {(5, 5)}
pub fn grouped(t: &str) -> Option<Expr> {
    let t = tidy(t);
    let (mut deep, mut from, mut v, mut between) = (0, 0, vec![], 0);
    for (k, c) in t.char_indices() {
        if open(c) { if deep == 0 { if !sign(&t[between..k]) { return None } from = k + 1 } deep += 1 }
        if close(c) { deep -= 1; if deep < 0 { return None } if deep == 0 { v.push(&t[from..k]); between = k + 1 } }
    }
    if deep != 0 || !t[between..].trim().is_empty() || v.len() < 2 { return None }
    let e = Expr::list(v.into_iter().map(|g| if g.contains(open) { Some(Expr::list(brackets(g).filter(|(v, end)| sign(end) && v.iter().all(|p| sign(&p.0)))?.0.into_iter().map(|p| Expr::list(p.1)).collect())) } else { numbers(g).map(Expr::list) }).collect::<Option<_>>()?);
    is_grouped(&e).then_some(e)
}
pub fn is_grouped(e: &Expr) -> bool {
    // Numbers in all groups, or points with equally many numbers
    let wide = |p: &Expr| if p.is_list() { is_point(p).then(|| p.len()) } else { num(p).map(|_| 0) };
    let all: Option<Vec<usize>> = (0..if e.is_list() { e.len() } else { 0 }).filter_map(|k| e.at(k)).flat_map(|g| if g.is_list() && !g.is_empty() { (0..g.len()).map(|k| wide(&g.at(k)?)).collect() } else { vec![None] }).collect();
    all.is_some_and(|v| !v.is_empty() && v.iter().all(|w| *w == v[0]))
}
pub fn said_grouped(e: &Expr) -> String {
    joined(&(0..e.len()).filter_map(|k| e.at(k)).map(|g| format!("{{{}}}", said_points(&g))).collect::<Vec<_>>())
}
/// `, B =` or `and Anna:`: the name of the point that follows.
fn name(t: &str) -> String {
    let t = t.trim().trim_start_matches([',', ';']).trim();
    let t = t.strip_prefix("and ").unwrap_or(t).trim_end_matches([':', '=', ' ']).trim();
    if t.chars().count() <= 20 && t.chars().any(char::is_alphabetic) && !t.contains(',') { t.into() } else { String::new() }
}
pub fn said_points(e: &Expr) -> String {
    let p = |e: &Expr| if e.is_list() { (0..e.len()).map(|k| num(&e.at(k)?)).collect::<Option<Vec<_>>>().map_or(e.to_string(), |v| place(&v)) } else { num(e).map_or(e.to_string(), |x| place(&[x])) };
    if !e.is_list() { return "the table".into() }
    let v: Vec<String> = (0..e.len().min(9)).filter_map(|k| e.at(k)).map(|e| match e.args_of("Rule") { Some([n, q]) => format!("{} {}", n.as_str().unwrap_or(""), p(q)), _ => p(&e) }).collect();
    if e.len() > 9 { format!("{}, ... ({} points)", v[..6].join(", "), e.len()) } else { v.join(", ") }
}
/// One point: (1, 2, 3), 1 2 3, or a number.
pub fn point(t: &str) -> Option<Expr> {
    let t = tidy(t);
    let t = ["the point ", "point ", "the vector ", "vector ", "the new point ", "new point "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t).trim();
    let t = t.strip_prefix(open).map_or(Some(t), |u| u.strip_suffix(close))?;
    if t.contains(|c| open(c) || close(c)) { return None }
    numbers(t).map(Expr::list)
}
pub fn said_point(e: &Expr) -> String {
    let v: Vec<String> = (0..e.len()).filter_map(|k| e.at(k)).map(|x| num(&x).map_or_else(|| x.to_string(), |n| place(&[n]))).collect();
    if v.len() == 1 { v[0].clone() } else { format!("({})", v.join(", ")) }
}
pub fn said_two(e: &Expr) -> String {
    (0..2).filter_map(|k| e.at(k)).map(|p| said_point(&p)).collect::<Vec<_>>().join(" and ")
}
pub fn said_labelled(e: &Expr) -> String {
    if !is_labelled(e) { return "the table".into() }
    let v: Vec<String> = (0..e.len().min(9)).filter_map(|k| { let p = e.at(k)?; Some(format!("{} {}", said_point(&p.at(0)?), p.at(1)?.as_str()?)) }).collect();
    if e.len() > 9 { format!("{}, ... ({} points)", v[..6].join(", "), e.len()) } else { v.join(", ") }
}
pub fn is_point(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && (0..e.len()).all(|k| e.at(k).is_some_and(|x| !x.is_list() && x.args_of("Rule").is_none() && x.as_str().is_none()))
}
/// `(1, 1) and (4, 5)`, `(1, 1), (4, 5)`: two points at once.
pub fn two(t: &str) -> Option<Expr> {
    let t = tidy(t);
    let t = ["the points ", "points ", "the vectors ", "vectors "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let (v, end) = brackets(t)?;
    let joint = |t: &str| { let t = t.trim(); sign(t) || t == "to" || t == "from" || name(t).chars().count() == 1 };
    match &v[..] { [a, b] if a.1.iter().chain(&b.1).all(|x| num(x).is_some()) && end.trim().is_empty() && joint(&a.0) && joint(&b.0) => Some(Expr::list(vec![Expr::list(a.1.clone()), Expr::list(b.1.clone())])), _ => None }
}
pub fn is_two(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && (0..2).all(|k| e.at(k).is_some_and(|p| is_point(&p)))
}
/// Points with a class: `(1, 1) red, (5, 5) blue`, `red: (1, 1), (2, 2); blue: (5, 5)`.
pub fn labelled(t: &str) -> Option<Expr> {
    let t = t.trim().replace('−', "-");
    if !t.contains(open) {
        // On a line: 1 red, 2 red, 4 blue
        let v = t.trim_end_matches('.').replace(" and ", ", ").split(',').map(str::trim).filter(|p| !p.is_empty()).map(|p| { let (n, c) = p.split_once(' ')?; let c = c.trim(); (c.chars().count() <= 20 && c.chars().all(|c| c.is_alphabetic() || c == ' ')).then(|| Some(Expr::list(vec![Expr::list(vec![cell(n)?]), s(c)])))? }).collect::<Option<Vec<_>>>()?;
        return (v.len() > 1).then(|| Expr::list(v))
    }
    let (v, end) = brackets(&t)?;
    if v.len() < 2 || v.iter().any(|p| p.1.len() != v[0].1.len()) { return None }
    let first = name(&v[0].0);
    let mut out = vec![];
    if first.is_empty() {
        if !v[0].0.trim().is_empty() { return None }
        // The class stands behind each point
        for (k, p) in v.iter().enumerate() {
            let c = v.get(k + 1).map_or(&end, |n| &n.0).trim().trim_end_matches([',', ';', '.']).trim();
            let c = c.trim_start_matches([':', '=', '-', '>']).trim_start_matches("is ").trim_start_matches("in class ").trim();
            let c = c.strip_suffix(" and").unwrap_or(c).trim_end_matches(',');
            if c.is_empty() || c.chars().count() > 20 || c.contains([',', ';']) { return None }
            out.push((c.to_string(), p.1.clone()));
        }
    } else {
        if !end.trim().trim_end_matches('.').is_empty() { return None }
        let mut now = first;
        for p in &v { if !sign(&p.0) { now = name(&p.0); if now.is_empty() { return None } } out.push((now.clone(), p.1.clone())); }
    }
    Some(Expr::list(out.into_iter().map(|(c, p)| Expr::list(vec![Expr::list(p), s(c)])).collect()))
}
pub fn is_labelled(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|p| p.is_list() && p.len() == 2 && p.at(0).is_some_and(|q| is_point(&q)) && p.at(1).is_some_and(|c| c.as_str().is_some())))
}
fn find(list: &[(&str, &str, &str)], t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_start_matches("the ").trim_end_matches(" distance").trim_end_matches(" metric");
    list.iter().find(|d| d.1.split('|').any(|w| w == t)).map(|d| s(d.0))
}
pub fn distance(t: &str) -> Option<Expr> {
    find(DISTANCES, t)
}
pub fn linkage(t: &str) -> Option<Expr> {
    find(LINKAGES, t)
}
pub fn method(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["a ", "the ", "an "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    METHODS.iter().find(|m| m.1.split('|').any(|w| w == t.trim_end_matches('s') || w == t)).map(|m| s(m.0))
}
/// How many groups: 3, three.
pub fn whole(t: &str) -> Option<Expr> {
    const WORDS: [&str; 12] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    let t = fold(t.trim());
    WORDS.iter().position(|w| *w == t).map(|k| Expr::from(k as i64 + 1)).or_else(|| if t.len() < 6 && t.bytes().all(|b| b.is_ascii_digit()) { t.parse::<i64>().ok().map(Expr::from) } else { None })
}
/// tp = 50, fp = 10, fn = 5, tn = 35; 50 true positives, 10 false positives, 5 false negatives
pub fn confusion(t: &str) -> Option<Expr> {
    let mut t = format!(" {} ", tidy(t)).replace(['=', ':', ',', ';', '(', ')'], " ").replace(" and ", " ");
    for (a, b) in [("true positives", "tp"), ("false positives", "fp"), ("false negatives", "fn"), ("true negatives", "tn"), ("true positive", "tp"), ("false positive", "fp"), ("false negative", "fn"), ("true negative", "tn")] { t = t.replace(a, b) }
    let w: Vec<&str> = t.split_whitespace().collect();
    if w.len() < 6 || w.len() > 8 || w.len() % 2 > 0 { return None }
    let mut v: Vec<(&str, Expr)> = vec![];
    for p in w.chunks(2) {
        let (k, n) = if p[0].bytes().all(|b| b.is_ascii_digit()) { (p[1], p[0]) } else { (p[0], p[1]) };
        if !["tp", "fp", "fn", "tn"].contains(&k) || v.iter().any(|x| x.0 == k) { return None }
        v.push((k, Expr::from(n.parse::<i64>().ok()?)));
    }
    let e = Expr::list(["tp", "fp", "fn", "tn"].iter().filter_map(|k| v.iter().find(|x| x.0 == *k)).map(|(k, n)| rule(k, n.clone())).collect());
    is_confusion(&e).then_some(e)
}
pub fn is_confusion(e: &Expr) -> bool {
    let has = |k: &str| quod_area::forms::said(e, k).and_then(Expr::as_i64).is_some_and(|x| x >= 0);
    has("tp") && has("fp") && has("fn") && (has("tn") || quod_area::forms::said(e, "tn").is_none())
}
pub fn said_confusion(e: &Expr) -> String {
    e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} = {}", r[0].as_str().unwrap_or(""), r[1])).collect::<Vec<_>>().join(", ")
}
/// 9 yes and 5 no; 9, 5; 9+ 5-
pub fn counts(t: &str) -> Option<Expr> {
    let t = tidy(t).replace(" and ", ", ").replace([':', '='], " ");
    let t = t.trim().trim_start_matches(open).trim_end_matches(close);
    let one = |p: &str| {
        // 9+ and 5- are nine of one class and five of the other; -5 is no count
        let w: Vec<&str> = p.split_whitespace().map(|x| x.strip_suffix(['+', '-']).unwrap_or(x)).collect();
        // 9 yes 5 no
        if w.len() > 3 && w.len() % 2 == 0 && w.chunks(2).all(|c| c[0].parse::<i64>().is_ok() && c[1].parse::<f64>().is_err()) { return w.chunks(2).map(|c| c[0].parse::<i64>().ok().map(Expr::from)).collect() }
        let n: Vec<i64> = w.iter().filter_map(|x| x.parse().ok()).collect();
        if let ([n], true) = (&n[..], w.len() <= 3) { Some(vec![Expr::from(*n)]) } else if n.len() == w.len() { Some(n.into_iter().map(Expr::from).collect()) } else { None }
    };
    let v: Vec<Expr> = t.split([',', '/']).filter(|p| !p.trim().is_empty()).map(one).collect::<Option<Vec<_>>>()?.into_iter().flatten().collect();
    Some(Expr::list(v)).filter(|e| e.len() > 1 && is_counts(e))
}
/// Counts with the names of what was counted, so that no other question is meant: 9 yes, 5 no.
pub fn named_counts(t: &str) -> Option<Expr> {
    counts(t).filter(|v| t.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty() && *w != "and").count() >= v.len())
}
pub fn is_counts(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && (0..e.len()).all(|k| e.at(k).and_then(|x| x.as_i64()).is_some_and(|x| x >= 0))
}
/// 0.8, 80 %, 4/5
pub fn share(t: &str) -> Option<Expr> {
    let t = tidy(t);
    if let Some(p) = t.strip_suffix('%').or_else(|| t.strip_suffix("percent")) { return cell(p).and_then(|x| Some(Expr::rat(&x.as_rat()? * &quod_num::Rat::new(1.into(), 100.into())))) }
    t.split_once('/').map_or_else(|| cell(&t), |(a, b)| Some(Expr::rat(&cell(a)?.as_rat()? / &cell(b)?.as_rat().filter(|b| !b.is_zero())?)))
}
/// Labels one after the other: `0, 1, 1, 0`, `cat, dog, dog`.
pub fn labels(t: &str) -> Option<Expr> {
    let t = tidy(t);
    let t = t.trim().trim_start_matches(open).trim_end_matches(close);
    let v: Vec<&str> = if t.contains(',') { t.split(',').map(str::trim).collect() } else { t.split_whitespace().collect() };
    if v.len() < 2 || v.iter().any(|w| w.is_empty() || w.contains(|c: char| c.is_whitespace() || open(c) || close(c)) || ["and", "with", "vs", "the", "to"].contains(w)) { return None }
    Some(Expr::list(v.into_iter().map(|w| cell(w).unwrap_or_else(|| s(w))).collect()))
}
pub fn is_labels(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| x.as_str().is_some() || num(&x).is_some()))
}
pub fn said_labels(e: &Expr) -> String {
    let v: Vec<String> = (0..e.len()).filter_map(|k| e.at(k)).map(|x| x.as_str().map_or_else(|| x.to_string(), String::from)).collect();
    if v.len() > 12 { format!("{} labels", v.len()) } else if v.len() < 3 { joined(&v) } else { v.join(", ") }
}
