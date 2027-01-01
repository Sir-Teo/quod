//! A deliberately plain differentiator, separate from the engine's.
use crate::{names, prover};
use quod_expr::{Expr, Node};
use quod_num::Rat;
use std::collections::{BTreeMap, HashMap};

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
/// The sum with equal products put together, so that a derivative taken again and again does not grow threefold with each
/// step. Only laws that hold for all numbers are used: products of sums multiplied out, factors reordered, numbers
/// multiplied, and b^m b^n = b^(m + n) for whole m and n of the same sign. What a function is applied to is left alone.
/// `None`: more than a few thousand products.
pub(crate) fn gathered(e: &Expr) -> Option<Expr> {
    const MOST: usize = 4000;
    // A number and, in order, (factor above or below the line, power)
    type Product = (Vec<((usize, bool), i64)>, Rat);
    fn products(e: &Expr, ids: &mut (HashMap<Expr, usize>, Vec<Expr>)) -> Option<Vec<Product>> {
        if let Some(r) = e.as_rat().filter(|_| matches!(e.node(), Node::Int(_) | Node::Rat(_))) {
            return Some(vec![(vec![], r.clone())]);
        }
        match (e.head_name(), e.args()) {
            (Some("Plus"), a) => {
                let mut all = vec![];
                for t in a {
                    all.extend(products(t, ids)?);
                    if all.len() > MOST {
                        return None;
                    }
                }
                Some(all)
            }
            (Some("Times"), a) => {
                let mut all: Vec<Product> = vec![(vec![], Rat::one())];
                for t in a {
                    let by = products(t, ids)?;
                    if all.len() * by.len() > MOST || !quod_num::work::spend(16 * (all.len() * by.len()) as u64) {
                        return None;
                    }
                    all = all.iter().flat_map(|(f, c)| by.iter().map(move |(g, d)| {
                        let mut f = f.clone();
                        for (k, n) in g {
                            match f.binary_search_by_key(k, |x| x.0) {
                                Ok(i) => f[i].1 += n,
                                Err(i) => f.insert(i, (*k, *n)),
                            }
                        }
                        (f, c * d)
                    })).collect();
                }
                Some(all)
            }
            (head, a) => {
                let (b, n) = match (head, a) {
                    (Some("Power"), [b, n]) => n.as_i64().filter(|n| *n != 0 && n.abs() < 1 << 20).map_or((e, 1), |n| (b, n)),
                    _ => (e, 1),
                };
                let id = match ids.0.get(b) {
                    Some(id) => *id,
                    None => {
                        ids.1.push(b.clone());
                        ids.0.insert(b.clone(), ids.1.len() - 1);
                        ids.1.len() - 1
                    }
                };
                Some(vec![(vec![((id, n < 0), n)], Rat::one())])
            }
        }
    }
    let mut ids = Default::default();
    let mut all: BTreeMap<Vec<((usize, bool), i64)>, Rat> = BTreeMap::new();
    for (f, c) in products(e, &mut ids)? {
        let s = all.entry(f).or_insert_with(Rat::zero);
        *s = &*s + &c;
    }
    Some(sum(all.into_iter().map(|(f, c)| {
        let v = f.into_iter().map(|((i, _), n)| if n == 1 { ids.1[i].clone() } else { pow(&ids.1[i], n) });
        // One that cancels stays, as 0 times it: the checker looks whether it means anything.
        let all: Vec<Expr> = std::iter::once(Expr::rat(c.clone())).chain(v).collect();
        if c.is_zero() && all.len() > 1 { Expr::call("Times", all) } else { prod(all) }
    }).collect()))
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

#[cfg(test)]
mod tests {
    use super::*;
    /// Derivatives of high order, gathered after each step and not, are equal for the checker.
    #[test]
    fn gathering_changes_no_value() {
        let x = Expr::sym("x");
        for t in ["Exp[Sin[x]] Log[x + 1]", "(x^2 + 1)^(-2) Sin[3 x] (x + Cos[x])", "x^5 E^(-x^2)", "x^x + ArcTan[x]/x", "Sqrt[x^2 + 2] (a x + 1)^3", "7", "x - x + 0/x"] {
            let f = quod_expr::parse(t).unwrap();
            let (mut plain, mut small) = (f.clone(), f.clone());
            for n in 0..4 {
                assert!(crate::equal(&plain, &small).is_some(), "{t}, {n}: {plain} against {small}");
                plain = go(&plain, &x).unwrap();
                small = gathered(&go(&small, &x).unwrap()).unwrap();
            }
        }
        let e = quod_expr::parse("x y - y x + 2 (x + y) (x - y) + x^2/x").unwrap();
        assert_eq!(gathered(&e).unwrap().to_string().matches("x").count(), 4, "{}", gathered(&e).unwrap());
    }
}
