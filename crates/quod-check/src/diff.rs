//! A deliberately plain differentiator, separate from the engine's.
use crate::{names, prover};
use quod_expr::{Expr, Node};

fn c(h: &str, a: &[&Expr]) -> Expr {
    Expr::call(h, a.iter().map(|x| (*x).clone()).collect())
}
fn mul(a: Expr, b: Expr) -> Expr {
    prod(vec![a, b])
}
// Sums and products stay flat, so a long sum does not become a deep tree.
fn prod(v: Vec<Expr>) -> Expr {
    if v.iter().any(|t| t.is_int(0)) {
        return Expr::from(0);
    }
    let mut v: Vec<Expr> = v.into_iter().filter(|t| !t.is_int(1)).collect();
    match v.len() {
        0 => Expr::from(1),
        1 => v.pop().unwrap(),
        _ => Expr::call("Times", v),
    }
}
fn sum(v: Vec<Expr>) -> Expr {
    let mut v: Vec<Expr> = v.into_iter().filter(|t| !t.is_int(0)).collect();
    match v.len() {
        0 => Expr::from(0),
        1 => v.pop().unwrap(),
        _ => Expr::call("Plus", v),
    }
}
fn pow(a: &Expr, n: i64) -> Expr {
    Expr::call("Power", vec![a.clone(), Expr::from(n)])
}
fn neg(a: Expr) -> Expr {
    mul(Expr::from(-1), a)
}
/// d e / d x as an unsimplified expression. `x` must be a symbol that can vary. The result
/// equals the derivative wherever both exist, on branch cuts included.
///
/// None if a rule is missing: that covers every built-in function not in the table below, and
/// `|u|` unless `u` is known to be real. Only functions the user has not defined get a formal
/// derivative such as `f'[x]`.
pub fn diff(e: &Expr, x: &Expr) -> Option<Expr> {
    if !names::variable(x) || !prover::small(e) {
        return None;
    }
    go(e, x)
}
fn go(e: &Expr, x: &Expr) -> Option<Expr> {
    if e == x {
        return Some(Expr::from(1));
    }
    if !e.contains(x) {
        return if names::meaningful(e) { Some(Expr::from(0)) } else { None };
    }
    let Node::Fn(h, a) = e.node() else { return None };
    let one = || Expr::from(1);
    let name = h.as_sym().map_or("", |s| s.name());
    let chain = |outer: Expr| Some(mul(outer, go(&a[0], x)?));
    // u^2 + 1, 1 - u^2
    let (sq1, sq2) = (|u: &Expr| sum(vec![one(), pow(u, 2)]), |u: &Expr| sum(vec![one(), neg(pow(u, 2))]));
    let root = |u: Expr| pow(&c("Sqrt", &[&u]), -1);
    match (name, &a[..]) {
        ("List", _) => Some(Expr::list(a.iter().map(|t| go(t, x)).collect::<Option<_>>()?)),
        ("Plus", _) => Some(sum(a.iter().map(|t| go(t, x)).collect::<Option<_>>()?)),
        ("Subtract", [u, v]) => Some(sum(vec![go(u, x)?, neg(go(v, x)?)])),
        ("Minus", [u]) => Some(neg(go(u, x)?)),
        ("Divide", [u, v]) => go(&mul(u.clone(), pow(v, -1)), x),
        ("Times", _) => {
            let mut s = vec![];
            for i in 0..a.len() {
                let mut t = a.to_vec();
                t[i] = go(&a[i], x)?;
                s.push(prod(t));
            }
            Some(sum(s))
        }
        ("Power", [b, n]) => {
            if !n.contains(x) {
                let m = sum(vec![n.clone(), Expr::from(-1)]);
                let m = n.as_rat().map_or(m, |r| Expr::rat(r - quod_num::Rat::one()));
                return Some(prod(vec![n.clone(), c("Power", &[b, &m]), go(b, x)?]));
            }
            let lb = if b.is_sym("E") { one() } else { c("Log", &[b]) };
            // (b^n)' = b^n (n' log b + n b'/b)
            let t = sum(vec![mul(go(n, x)?, lb), prod(vec![n.clone(), go(b, x)?, pow(b, -1)])]);
            Some(mul(e.clone(), t))
        }
        ("Sqrt", [u]) => chain(mul(Expr::frac(1, 2), root(u.clone()))),
        ("Exp", [_]) => chain(e.clone()),
        ("Log", [u]) => chain(pow(u, -1)),
        ("Log", [b, u]) => go(&mul(c("Log", &[u]), pow(&c("Log", &[b]), -1)), x),
        ("Sin", [u]) => chain(c("Cos", &[u])),
        ("Cos", [u]) => chain(neg(c("Sin", &[u]))),
        ("Tan", [u]) => chain(pow(&c("Cos", &[u]), -2)),
        ("Cot", [u]) => chain(neg(pow(&c("Sin", &[u]), -2))),
        ("Sec", [u]) => chain(mul(c("Sec", &[u]), c("Tan", &[u]))),
        ("Csc", [u]) => chain(neg(mul(c("Csc", &[u]), c("Cot", &[u])))),
        ("ArcTan", [u]) => chain(pow(&sq1(u), -1)),
        ("ArcCot", [u]) => chain(neg(pow(&sq1(u), -1))),
        ("ArcSin", [u]) => chain(root(sq2(u))),
        ("ArcCos", [u]) => chain(neg(root(sq2(u)))),
        ("Sinh", [u]) => chain(c("Cosh", &[u])),
        ("Cosh", [u]) => chain(c("Sinh", &[u])),
        ("Tanh", [u]) => chain(pow(&c("Cosh", &[u]), -2)),
        ("Coth", [u]) => chain(neg(pow(&c("Sinh", &[u]), -2))),
        ("Sech", [u]) => chain(neg(mul(c("Sech", &[u]), c("Tanh", &[u])))),
        ("Csch", [u]) => chain(neg(mul(c("Csch", &[u]), c("Coth", &[u])))),
        ("ArcSinh", [u]) => chain(root(sq1(u))),
        // Two roots, not Sqrt[u^2 - 1]: the sign differs for u < -1
        ("ArcCosh", [u]) => chain(mul(root(sum(vec![u.clone(), Expr::from(-1)])), root(sum(vec![u.clone(), one()])))),
        ("ArcTanh" | "ArcCoth", [u]) => chain(pow(&sq2(u), -1)),
        ("Erf" | "Erfc" | "Erfi", [u]) => {
            let q = pow(u, 2);
            let g = c("Exp", &[&if name == "Erfi" { q } else { neg(q) }]);
            let k = Expr::from(if name == "Erfc" { -2 } else { 2 });
            chain(prod(vec![k, root(Expr::sym("Pi")), g]))
        }
        // |u|' = u u'/|u| needs a real u
        ("Abs", [u]) if prover::known_real(u) => chain(mul(u.clone(), pow(e, -1))),
        ("Integrate", [f, v]) if v == x => Some(f.clone()),
        (_, [u]) => {
            // A function of the user's: f'(u) u'
            let (f, k) = names::formal_head(h)?;
            chain(Expr::apply(Expr::apply(Expr::call("Derivative", vec![Expr::from(k + 1)]), vec![f]), vec![u.clone()]))
        }
        _ => None,
    }
}
