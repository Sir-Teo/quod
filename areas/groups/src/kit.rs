//! Short words that the files of this area share.
use quod_area::{Out, R};
use quod_expr::Expr;

pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn int(n: i64) -> Expr {
    Expr::from(n)
}
pub fn ints(v: &[i64]) -> Expr {
    list(v.iter().map(|x| int(*x)).collect())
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
pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn truth(b: bool) -> R {
    done(Expr::bool(b))
}
pub fn many(n: i64, one: &str) -> String {
    match (n, one.strip_suffix("ss")) { (1, _) => format!("1 {one}"), (_, Some(_)) => format!("{n} {one}es"), _ => format!("{n} {one}s") }
}
/// a, b and c
pub fn joined(v: &[String]) -> String {
    match v { [] => String::new(), [a] => a.clone(), [a @ .., b] => format!("{} and {b}", a.join(", ")) }
}
/// Several figures of one thing, with the sentence that answers the question on top.
pub fn findings(name: &str, a: &[Expr], says: String, rest: Vec<(&str, Expr)>) -> R {
    let v = [("Says", text(says))].into_iter().chain(rest).map(|(k, v)| rule(k, v)).collect();
    done(call("Findings", vec![call("Hold", vec![call(name, a.to_vec())]), list(v)]))
}
