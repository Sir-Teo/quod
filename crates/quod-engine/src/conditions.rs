//! Where an expression has a real value, in a form worth showing.
use crate::arith::*;
use crate::{numeric, simplify as sp, solve};
use quod_expr::Expr;

/// Requirements for every part of e to be a real number: u != 0, u > 0, u >= 0.
fn domain(e: &Expr, out: &mut Vec<Expr>) {
    let mut push = |c: Expr| {
        if !out.contains(&c) {
            out.push(c);
        }
    };
    let mut branches = vec![];
    e.visit(&mut |t| {
        let zero = i(0);
        if let Some(v) = crate::cases::regions(t) {
            branches.extend(v);
            return false;
        }
        match (t.head_name(), t.args()) {
            (Some("Power"), [b, n]) if !b.is_number() => {
                if let Some(r) = n.as_rat() {
                    if r.den().is_even() {
                        push(Expr::call(if r.is_neg() { "Greater" } else { "GreaterEqual" }, vec![b.clone(), zero]));
                    } else if r.is_neg() {
                        push(Expr::call("Unequal", vec![b.clone(), zero]));
                    }
                }
            }
            (Some("Log"), [u]) => push(Expr::call("Greater", vec![u.clone(), zero])),
            (Some("ArcSin" | "ArcCos"), [u]) => push(Expr::call("LessEqual", vec![i(-1), u.clone(), i(1)])),
            (Some("Tan" | "Sec"), [u]) => push(Expr::call("Unequal", vec![f("Cos", u), zero])),
            (Some("Cot" | "Csc"), [u]) => push(Expr::call("Unequal", vec![f("Sin", u), zero])),
            _ => {}
        }
        true
    });
    // What a branch needs matters only where it is the one that counts.
    for (v, when) in branches {
        let mut inner = vec![];
        domain(&v, &mut inner);
        for c in inner.iter().flat_map(tidy_condition) {
            crate::cases::within(&c, &when).into_iter().filter(|c| !out.contains(c)).collect::<Vec<_>>().into_iter().for_each(|c| out.push(c));
        }
    }
}
/// Rewrite a requirement in solved form; None when it always holds.
pub fn tidy_condition(c: &Expr) -> Vec<Expr> {
    let vs = c.variables();
    if vs.is_empty() {
        return vec![];
    }
    let keep = vec![c.clone()];
    if matches!(c.head_name(), Some("Or" | "And" | "Not" | "Element")) {
        return keep;
    }
    if c.head_name() == Some("Unequal") {
        // `a != 1` is about a - 1. Its left side alone would say `a != 0`.
        let u = &if c.args().len() == 2 && !c.args()[1].is_int(0) { sub(&c.args()[0], &c.args()[1]) } else { c.args()[0].clone() };
        // A product is nonzero when each factor is
        let g = sp::factor(u);
        if let Some(fs) = g.args_of("Times") {
            return fs.iter().filter(|t| !t.is_number()).flat_map(|t| tidy_condition(&Expr::call("Unequal", vec![t.base_exp().0, i(0)]))).collect();
        }
        let u = &g.base_exp().0;
        if let Some([v]) = u.args_of("Abs") {
            return tidy_condition(&Expr::call("Unequal", vec![v.clone(), i(0)]));
        }
        if u.base_exp().0.is_sym("E") {
            return vec![];
        }
        if vs.len() == 1 {
            if let Some(r) = solve::exactly(u, &vs[0]) {
                if r.complete && !r.approx {
                    let real: Vec<&Expr> = r.roots.iter().filter(|r| numeric::real(r).is_some()).collect();
                    return real.into_iter().map(|r| Expr::call("Unequal", vec![vs[0].clone(), r.clone()])).collect();
                }
            }
        }
        // A sum of a positive number and even powers never vanishes
        if positive(u) {
            return vec![];
        }
        return vec![Expr::call("Unequal", vec![u.clone(), i(0)])];
    }
    if vs.len() == 1 && c.args().len() == 2 {
        if let Some(r) = solve::inequality(c, &vs[0]) {
            return if r.is_sym("True") { vec![] } else { vec![r] };
        }
    }
    if c.args().len() == 2 && positive(&c.args()[0]) {
        return vec![];
    }
    keep
}
/// Obviously positive for real variables.
pub fn positive(e: &Expr) -> bool {
    if let Some(s) = numeric::sign_real(e) {
        return s > 0;
    }
    let nonneg = |t: &Expr| {
        positive(t) || t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec()).iter().all(|u| {
            let (b, n) = u.base_exp();
            positive(&b) || n.as_i64().is_some_and(|n| n % 2 == 0 && n > 0) || u.head_name() == Some("Abs")
        })
    };
    match (e.head_name(), e.args()) {
        (Some("Power"), [b, _]) if b.is_sym("E") => true,
        (Some("Power"), [b, _]) => positive(b),
        (Some("Cosh"), _) => true,
        (Some("Plus"), a) => a.iter().all(nonneg) && a.iter().any(positive),
        (Some("Times"), a) => a.iter().all(positive),
        _ => false,
    }
}
pub fn conditions(es: &[&Expr]) -> Vec<Expr> {
    let mut raw = vec![];
    for e in es {
        domain(e, &mut raw);
    }
    let mut out: Vec<Expr> = vec![];
    for c in raw {
        for t in tidy_condition(&c) {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    // u > 0 already implies u >= 0 and u != 0
    let strict: Vec<Expr> = out.iter().filter(|c| c.head_name() == Some("Greater")).cloned().collect();
    out.retain(|c| {
        !strict.iter().any(|t| {
            matches!(c.head_name(), Some("GreaterEqual" | "Unequal")) && c.args()[0] == t.args()[0] && {
                let (a, b) = (numeric::real(&c.args()[1]), numeric::real(&t.args()[1]));
                a.zip(b).is_some_and(|(a, b)| a <= b)
            }
        })
    });
    out
}

