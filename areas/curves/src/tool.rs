//! What the files of this area share.
use quod_area::draw::num;
use quod_area::{Cx, No, Out, R};
use quod_expr::Expr;

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn s(t: impl AsRef<str>) -> Expr {
    Expr::str(t.as_ref())
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn call(h: &str, v: Vec<Expr>) -> Expr {
    Expr::call(h, v)
}
pub fn rule(k: impl AsRef<str>, v: Expr) -> Expr {
    call("Rule", vec![s(k), v])
}
/// A formula of this area. A test reads every one of them.
pub fn read(t: &str) -> Expr {
    quod_expr::parse(t).unwrap_or_else(|_| panic!("{t} cannot be read"))
}
/// The same with values for its letters.
pub fn with(e: &Expr, v: &[(&str, &Expr)]) -> Expr {
    e.rebuild_with(&|t| v.iter().find(|(n, _)| t.is_sym(n)).map(|x| x.1.clone()), &mut |t| t)
}
pub fn ask(cx: &mut Cx, t: &str, v: &[(&str, &Expr)]) -> R<Expr> {
    cx.value(&with(&read(t), v))
}
/// A number as a machine number, or a sentence.
pub fn float(cx: &mut Cx, e: &Expr) -> R<f64> {
    if let Some(x) = num(e) { return Ok(x) }
    let v = cx.value(&call("N", vec![e.clone()]))?;
    match num(&v).filter(|x| x.is_finite()) { Some(x) => Ok(x), None => cx.refuse(No::Input, "A number is needed here") }
}
/// A name as people type it: small letters, no article, no hyphens, no accents.
pub fn plain(t: &str) -> String {
    let t = t.trim().trim_end_matches(['?', '.']).to_lowercase().replace(['-', '\u{2013}'], " ").replace(['\'', '\u{2019}'], "").replace(['é', 'è'], "e").replace('ö', "o").replace('ç', "c").replace('ü', "u").replace("sierpiński", "sierpinski");
    let t = ["the ", "a ", "an "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t).trim().to_string();
    t
}
/// A size with its unit: the number and the unit.
pub fn size(e: &Expr) -> (Expr, String) {
    match e.args_of("Quantity") { Some([n, u]) => (n.clone(), u.as_str().unwrap_or("").to_string()), _ => (e.clone(), String::new()) }
}
/// A length, an area or a volume in the unit of the size it was made from.
pub fn sized(v: Expr, unit: &str, k: i64) -> Expr {
    quod_area::unit::quantity(v, &if unit.is_empty() || k == 1 { unit.to_string() } else { format!("{unit}^{k}") })
}
/// Does it have a letter that is no number, such as n or a?
pub fn has_letter(e: &Expr) -> bool {
    match e.as_sym() { Some(_) => !["Pi", "E", "I", "GoldenRatio", "EulerGamma", "Degree", "Infinity"].iter().any(|n| e.is_sym(n)), None => e.args().iter().any(has_letter) }
}
/// Facts that begin with this word, such as `{"curve" -> "cardioid", ...}`, or the call for them.
pub fn is_told(e: &Expr, call: &str, word: &str) -> bool {
    e.args_of(call).is_some() || e.is_list() && e.args().first().and_then(|r| r.args_of("Rule")).is_some_and(|r| r[0].as_str() == Some(word))
}
