//! How the kinds of this area are typed and said.
use crate::base::*;
use quod_area::{fold, unit};
use quod_expr::Expr;

pub fn text_said(e: &Expr) -> String {
    let t = e.as_str().unwrap_or("").trim();
    match t.lines().count() { 0 | 1 => shown(t), n => format!("a table of {n} lines") }
}
pub fn statistic(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    crate::words::STATISTICS.iter().find(|x| x.0 == t).map(|x| s(x.1))
}
pub fn is_pairs(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| !l.is_empty() && l.iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str().is_some() && exactly(r[1].args_of("Quantity").map_or(&r[1], |q| &q[0])).is_some())))
}
/// `paris 3, rome 4 and paris 5`, also with a colon or an equals sign between.
pub fn pairs(t: &str) -> Option<Expr> {
    let v: Option<Vec<Expr>> = t.replace(" and ", ", ").split([',', ';']).filter(|p| !p.trim().is_empty()).map(|p| {
        let (n, x) = p.trim().rsplit_once([' ', ':', '='])?;
        let n = n.trim().trim_end_matches([':', '=']).trim();
        let x = unit::typed(x.trim()).filter(|_| n.contains(char::is_alphabetic))?;
        Some(Expr::call("Rule", vec![s(n), x]))
    }).collect();
    v.filter(|v| v.len() > 1).map(list)
}
pub fn said(e: &Expr) -> String {
    let v: Vec<String> = e.args().iter().filter_map(|r| r.args_of("Rule")).take(8).map(|r| format!("{} {}", word(&r[0]), word(&r[1]))).collect();
    v.join(", ") + if e.len() > 8 { ", ..." } else { "" }
}
