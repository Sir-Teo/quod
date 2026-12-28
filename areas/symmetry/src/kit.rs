//! Short words that the files of this area share.
use quod_area::tables::{Column, Table};
use quod_area::{Cx, Out, R};
use quod_expr::Expr;

pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn int(n: i64) -> Expr {
    Expr::from(n)
}
pub fn call(h: &str, a: Vec<Expr>) -> Expr {
    Expr::call(h, a)
}
pub fn text(t: impl Into<String>) -> Expr {
    Expr::str(t.into())
}
pub fn rule(k: &str, v: Expr) -> Expr {
    call("Rule", vec![text(k), v])
}
/// The setting `k -> v` of a call.
pub fn set(k: &str, v: Expr) -> Expr {
    call("Rule", vec![Expr::sym(k), v])
}
pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn truth(b: bool) -> R {
    done(Expr::bool(b))
}
pub fn many(n: usize, one: &str) -> String {
    match (n, one.strip_suffix("is")) { (1, _) => format!("1 {one}"), (_, Some(o)) => format!("{n} {o}es"), _ => format!("{n} {one}s") }
}
/// a, b and c
pub fn joined(v: &[String]) -> String {
    match v { [] => String::new(), [a] => a.clone(), [a @ .., b] => format!("{} and {b}", a.join(", ")) }
}
pub fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}
/// Several figures of one thing, with the sentence that answers the question on top.
pub fn findings(name: &str, a: &[Expr], says: String, rest: Vec<(&str, Expr)>) -> R {
    let v = [("Says", text(says))].into_iter().chain(rest).map(|(k, v)| rule(k, v)).collect();
    done(call("Findings", vec![call("Hold", vec![call(name, a.to_vec())]), list(v)]))
}
pub fn table(cx: &mut Cx, c: Vec<(&str, Vec<Expr>)>) -> R {
    let c = c.into_iter().map(|(n, v)| Column::of(cx, n, &list(v))).collect::<R<Vec<_>>>()?;
    done(Table::new(c).expr(cx)?)
}
pub fn texts<S: AsRef<str>>(v: impl IntoIterator<Item = S>) -> Vec<Expr> {
    v.into_iter().map(|t| text(t.as_ref())).collect()
}
/// The words of a question in small letters, without the little ones in front.
pub fn plain(t: &str) -> String {
    let t = t.trim().trim_end_matches(['?', '.', '!']).to_lowercase();
    let mut w: Vec<&str> = t.split_whitespace().collect();
    while w.len() > 1 && ["a", "an", "the", "this", "my", "that"].contains(&w[0]) { w.remove(0); }
    w.join(" ")
}
