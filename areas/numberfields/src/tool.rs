//! Asking the kernel, and saying things.
use quod_area::{Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{prime, Int, Rat};

pub fn done(v: Expr) -> R {
    Ok(Out::Done(v))
}
pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn i(n: i64) -> Int {
    Int::from(n)
}
/// Figures with a sentence above them.
pub fn findings(name: &str, a: &[Expr], says: String, rest: Vec<(&str, Expr)>) -> R {
    let v = [("Says", s(says))].into_iter().chain(rest).map(|(k, v)| Expr::call("Rule", vec![s(k), v])).collect();
    done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(name, a.to_vec())]), Expr::list(v)]))
}
/// The value of a text with these for its names, in silence.
pub fn ask(cx: &mut Cx, text: &str, with: &[(&str, &Expr)]) -> R<Expr> {
    let e = quod_expr::parse(text).unwrap_or_else(|_| panic!("{text} cannot be read"));
    let e = e.rebuild_with(&|t| t.as_sym().and_then(|s| with.iter().find(|w| w.0 == s.name())).map(|w| w.1.clone()), &mut |t| t);
    if let Some(v) = cx.quietly(&e, 60_000_000)? { return Ok(v) }
    match cx.attempt(&e, 60_000_000)? { Ok(e) => Ok(e), Err(why) => cx.refuse(No::Unsupported, why) }
}
/// The primes of n with their exponents, or a refusal if it cannot be taken apart here.
pub fn primes(cx: &mut Cx, n: &Int) -> R<Vec<(Int, u32)>> {
    cx.spend(2_000_000)?;
    let (f, whole) = prime::factor(&n.abs());
    if whole { Ok(f) } else { cx.refuse(No::Unsupported, "A number in it could not be taken apart into primes with the work that one question is given") }
}
/// n = d f^2 with nothing square left in d, which keeps the sign.
pub fn squarefree(cx: &mut Cx, n: &Int) -> R<(Int, Int)> {
    let (mut d, mut f) = (i(n.signum() as i64), Int::ONE);
    for (p, e) in primes(cx, n)? {
        if e % 2 == 1 { d = &d * &p }
        f = &f * &p.pow(e as u64 / 2);
    }
    Ok((d, f))
}
pub fn root(n: &Int) -> Option<Int> {
    if n.is_neg() { return None }
    let r = n.root(2);
    (&(&r * &r) == n).then_some(r)
}
/// The square root of a fraction, if it is one.
pub fn rational_root(x: &Rat) -> Option<Rat> {
    Some(Rat::new(root(x.num())?, root(x.den())?))
}
pub fn rem(a: &Int, m: &Int) -> Int {
    a.div_floor(m).1
}
/// "a, b and c"
pub fn listed(v: &[String]) -> String {
    match v { [] => String::new(), [a] => a.clone(), [r @ .., l] => format!("{} and {l}", r.join(", ")) }
}
/// c x as a term behind others: " - 3 x", " + x"; nothing for 0.
pub fn term(c: &Int, x: &str) -> String {
    if c.is_zero() { return String::new() }
    let a = c.abs();
    format!(" {} {}", if c.is_neg() { "-" } else { "+" }, if x.is_empty() { a.to_string() } else if a.is_one() { x.into() } else { format!("{a} {x}") })
}
/// The same at the beginning: "-3 x + 4".
pub fn terms(v: &[(Int, &str)]) -> String {
    let t: String = v.iter().map(|(c, x)| term(c, x)).collect();
    match t.strip_prefix(" + ") { Some(r) => r.into(), None => t.strip_prefix(" - ").map_or("0".into(), |r| format!("-{r}")) }
}
