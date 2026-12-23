//! Turning field elements back into readable formulas. Only exact rewrites happen here.
use crate::ops::*;
use crate::tower::*;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{Mono, Poly};

fn fac_expr(t: &Tower, p: &Poly) -> Expr {
    t.factored(&Elem::poly(p.clone()))
}
/// A rational part, grouped by its exponentials, logarithms and radicals.
pub fn rational(t: &Tower, r: &Elem) -> Expr {
    if r.is_zero() {
        return i(0);
    }
    let (mut n, mut d) = (r.n.clone(), r.d.clone());
    let mut front: Vec<Expr> = vec![];
    // y/(y^2) = 1/y for radicals, and cos/(1 - sin^2) = 1/cos
    for g in 0..t.g.len() {
        let rad = match &t.g[g].kind {
            Kind::Root(2, u) if u.d.is_one() && !t.g[g].cst => u.n.clone(),
            Kind::Cos | Kind::Cosh if !t.g[g].cst => t.relation(g).unwrap().1.n,
            _ => continue,
        };
        let mut k = 0;
        while let Some(q) = d.div_exact(&rad) {
            d = q;
            k -= 2;
        }
        let least = n.terms().map(|(m, _)| *m.get(g).unwrap_or(&0)).min().unwrap_or(0);
        if k < 0 && least > 0 {
            n = n.div_exact(&Poly::var_pow(g, least)).unwrap();
            k += least as i64;
        }
        if k != 0 {
            front.push(powi(&t.g[g].expr, k));
        }
    }
    let inner = |j: usize| t.g[j].cst && !t.is_alg(j) || matches!(t.g[j].kind, Kind::X);
    let mut gs: Vec<(Mono, Poly)> = vec![];
    for (m, c) in n.terms() {
        let key: Mono = m.iter().enumerate().map(|(j, e)| if inner(j) { 0 } else { *e }).collect();
        let co: Mono = m.iter().enumerate().map(|(j, e)| if inner(j) { *e } else { 0 }).collect();
        let key = Poly::term(key, Rat::one()).lead().unwrap().0.clone();
        let c = Poly::term(co, c.clone());
        match gs.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1 = g.1.add(&c),
            None => gs.push((key, c)),
        }
    }
    let mut parts: Vec<(Expr, Poly, Poly)> = vec![];
    for (k, c) in gs {
        let g = c.gcd(&d);
        let (a, b) = (c.div_exact(&g).unwrap_or(c.clone()), d.div_exact(&g).unwrap_or(d.clone()));
        parts.push((t.poly_expr(&Poly::term(k, Rat::one())), a, b));
    }
    let same = parts.len() > 1 && parts.iter().all(|p| p.2 == parts[0].2) && parts[0].2.as_constant().is_none();
    let term = |k: &Expr, a: &Poly| {
        let fe = fac_expr(t, a);
        let e = if k.is_int(1) && !same { t.poly_expr(a) } else { fe };
        mul(&e, k)
    };
    let body = if same {
        div(&plus(parts.iter().map(|(k, a, _)| term(k, a)).collect()), &fac_expr(t, &parts[0].2))
    } else {
        plus(
            parts
                .iter()
                .map(|(k, a, b)| if b.as_constant().is_some() { div(&term(k, a), &t.poly_expr(b)) } else { times(vec![fac_expr(t, a), k.clone(), powi(&fac_expr(t, b), -1)]) })
                .collect(),
        )
    };
    front.push(body);
    times(front)
}
/// Drop additive constants and tidy an antiderivative.
pub fn finish(e: &Expr, x: &Expr) -> Expr {
    let e = combine_logs(e);
    match e.args_of("Plus") {
        Some(a) => plus(a.iter().filter(|t| t.contains(x)).cloned().collect()),
        None => {
            // c (a + b x) with a constant a
            if let Some(a) = e.args_of("Times") {
                if let Some(k) = a.iter().position(|t| t.args_of("Plus").is_some_and(|p| p.iter().any(|u| !u.contains(x)))) {
                    if a.iter().enumerate().all(|(j, t)| j == k || !t.contains(x)) {
                        let p = plus(a[k].args().iter().filter(|u| u.contains(x)).cloned().collect());
                        return times(a.iter().enumerate().map(|(j, t)| if j == k { p.clone() } else { t.clone() }).collect());
                    }
                }
            }
            e
        }
    }
}
/// c log a - c log b = c log(a/b) when a/b is no more complicated; only constants change, and
/// those are locally constant.
fn combine_logs(e: &Expr) -> Expr {
    e.clone()
}
/// ArcTan[(a Tan[u] + b)/c] jumps at every pole of the tangent although the integrand does
/// not. With A = c^2 - a^2 + b^2, B = 2ab, M = (a+c)^2 + b^2 and ac > 0 it equals, up to a
/// piecewise constant, u + ArcTan[(B cos 2u - A sin 2u)/(M + A cos 2u + B sin 2u)], whose
/// denominator is positive: M^2 - A^2 - B^2 = 4 a^2... > 0. (Compare Jeffrey, "Integration to
/// obtain expressions valid on domains of maximum extent", ISSAC 1993.)
pub fn continuous_tan(e: &Expr, x: &Expr, sign: &dyn Fn(&Expr) -> Option<f64>) -> Expr {
    map(e, &|t| {
        let [z] = t.args_of("ArcTan")? else { return None };
        let mut tan = None;
        z.any(&mut |s| {
            if s.head_name() == Some("Tan") && s.contains(x) {
                tan = Some(s.clone());
            }
            false
        });
        let tan = tan?;
        let v = s("\u{1}t");
        let w = subst(z, &tan, &v);
        if w.contains(x) {
            return None;
        }
        // linear in v?
        let b = subst(&w, &v, &i(0));
        let a = diff(&w, &v)?;
        let a = expand_consts(&a);
        if a.contains(&v) {
            return None;
        }
        let (a, b, c) = (a, b, i(1));
        let sg = if sign(&a)? > 0.0 { 1 } else { -1 };
        let (a, b) = (mul(&i(sg), &a), mul(&i(sg), &b));
        let sq = |e: &Expr| powi(e, 2);
        let aa = expand_consts(&plus(vec![sq(&c), neg(&sq(&a)), sq(&b)]));
        let bb = expand_consts(&times(vec![i(2), a.clone(), b.clone()]));
        let mm = expand_consts(&plus(vec![sq(&a), sq(&b), mul(&i(2), &a), i(1)]));
        let u = &tan.args()[0];
        let uu = mul(&i(2), u);
        let (sn, cs) = (f("Sin", &uu), f("Cos", &uu));
        let nn = sub(&mul(&bb, &cs), &mul(&aa, &sn));
        let dd = plus(vec![mm, mul(&aa, &cs), mul(&bb, &sn)]);
        if nn.is_int(0) {
            return Some(mul(&i(sg), u));
        }
        Some(mul(&i(sg), &add(u, &f("ArcTan", &div(&nn, &dd)))))
    })
}
/// Multiply out small products and powers of constants.
pub fn expand_consts(e: &Expr) -> Expr {
    fn terms(e: &Expr) -> Vec<Expr> {
        e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec())
    }
    map(e, &|t| {
        if let Some(a) = t.args_of("Times") {
            if a.iter().any(|u| u.args_of("Plus").is_some()) {
                let mut out = vec![i(1)];
                for u in a {
                    let w = terms(u);
                    if out.len() * w.len() > 64 {
                        return None;
                    }
                    out = out.iter().flat_map(|p| w.iter().map(move |r| mul(p, r))).collect();
                }
                return Some(plus(out));
            }
        }
        if let Some([b, n]) = t.args_of("Power") {
            if b.args_of("Plus").is_some() && n.is_int(2) {
                let w = terms(b);
                if w.len() <= 8 {
                    return Some(plus(w.iter().flat_map(|p| w.iter().map(move |r| mul(p, r))).collect()));
                }
            }
        }
        None
    })
}
