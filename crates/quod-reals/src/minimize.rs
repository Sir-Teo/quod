//! Exact global Minimize and Maximize for polynomial, rational and radical objectives under
//! polynomial constraints. The objective value t is put first in a cylindrical decomposition
//! of {t == f(x), constraints}; the lowest cell of t above which some point is feasible gives
//! the minimum (a single point: attained) or the infimum (an open interval: not attained).
use crate::answer::*;
use crate::budget::{unsupported, Res};
use crate::cad;
use crate::ralg::RealAlg;
use crate::reduce::prepare;
use quod_expr::Expr;
use quod_num::Rat;

/// Minimize[{f, constraints}, vars]. `constraints` may be True.
pub fn minimize(f: &Expr, constraints: &Expr, vars: &[Expr]) -> Answer {
    optimize(f, constraints, vars, false)
}
/// Maximize[{f, constraints}, vars].
pub fn maximize(f: &Expr, constraints: &Expr, vars: &[Expr]) -> Answer {
    optimize(f, constraints, vars, true)
}
fn optimize(f: &Expr, cons: &Expr, vars: &[Expr], max: bool) -> Answer {
    match inner(f, cons, vars, max) {
        Ok(a) => a,
        Err(r) => Answer::from_refusal(r),
    }
}
fn inner(f: &Expr, cons: &Expr, vars: &[Expr], max: bool) -> Res<Answer> {
    let t = Expr::sym("\u{1}value");
    let obj = if max { crate::ex::neg(f) } else { f.clone() };
    let body = crate::ex::and(vec![cons.clone(), Expr::call("Equal", vec![t.clone(), obj])]);
    let stmt = Expr::call("Exists", vec![Expr::list(vars.to_vec()), body.clone()]);
    let p = prepare(&stmt, std::slice::from_ref(&t))?;
    if p.problem.free != 1 {
        return unsupported("The objective or constraints contain symbols that are not variables; parametric optimization is not supported yet.");
    }
    if !p.t.integers.is_empty() {
        return unsupported("Optimization over the integers is not supported here.");
    }
    if p.problem.names.first() != Some(&t) {
        return unsupported("Internal error: the objective value is not the first variable.");
    }
    let out = cad::solve(&p.problem)?;
    let names = p.problem.names.clone();
    // the cells of t in order, each with whether something above it is feasible
    struct TCell {
        section: bool,
        value: RealAlg,
        feasible: Option<usize>,
    }
    let mut cells: Vec<TCell> = vec![];
    for (i, l) in out.leaves.iter().enumerate() {
        if l.depth == 0 || l.sections.is_empty() {
            return unsupported("Internal error: an unexpected cell.");
        }
        let v = l.point.reals()?[0].clone();
        let sec = l.sections[0];
        let new = cells.last().is_none_or(|c| c.value != v || c.section != sec);
        if new {
            cells.push(TCell { section: sec, value: v, feasible: None });
        }
        let c = cells.last_mut().unwrap();
        if l.truth && c.feasible.is_none() {
            c.feasible = Some(i);
        }
    }
    let sgn = |v: &RealAlg| if max { v.neg() } else { v.clone() };
    let word = if max { "maximum" } else { "minimum" };
    let mut cert = Certificate { statement: Some(stmt.clone()), method: "cylindrical algebraic decomposition with the objective value first".into(), ..Default::default() };
    for l in &out.leaves {
        let r = l.point.reals()?;
        cert.cells.push((names[..r.len()].iter().cloned().zip(r).collect(), l.truth));
    }
    let Some(k) = cells.iter().position(|c| c.feasible.is_some()) else {
        let mut a = Answer::refused("");
        a.status = Status::Exact;
        a.result = Expr::list(vec![inf(!max), Expr::list(vec![])]);
        a.reason = "No point satisfies the constraints, so there is nothing to optimize.".into();
        a.certificate = cert;
        a.extra.push(("feasible".into(), Expr::bool(false)));
        return Ok(a);
    };
    let c = &cells[k];
    let leaf = &out.leaves[c.feasible.unwrap()];
    let mut a = Answer::refused("");
    a.status = Status::Exact;
    a.certificate = cert;
    a.read_as = p.t.notes.clone();
    // a feasible point with objective value in the cell of the leaf: a witness of a closed problem
    let point = |l: &cad::Leaf, sec: bool| -> Res<Assignment> {
        let v = l.point.reals()?[0].clone();
        let pin = if sec {
            match v.as_rat() {
                Some(r) => Expr::call("Equal", vec![t.clone(), Expr::rat(r.clone())]),
                None => {
                    let (lo, hi) = v.interval();
                    let mp = crate::formula::poly_expr(&quod_poly::Poly::from_univariate(&v.minpoly().to_rats(), 0), std::slice::from_ref(&t));
                    crate::ex::and(vec![Expr::call("Equal", vec![mp, Expr::from(0)]), Expr::call("Less", vec![Expr::rat(lo), t.clone(), Expr::rat(hi)])])
                }
            }
        } else {
            Expr::call("Equal", vec![t.clone(), Expr::rat(v.as_rat().cloned().unwrap_or_else(Rat::zero))])
        };
        let mut all = vec![t.clone()];
        all.extend(vars.iter().cloned());
        let closed = Expr::call("Exists", vec![Expr::list(all.clone()), crate::ex::and(vec![pin, body.clone()])]);
        let q = prepare(&closed, &[])?;
        let o = cad::solve(&q.problem)?;
        let Some(w) = o.witness else { return unsupported("Internal error: no feasible point was found in a feasible cell.") };
        let r = w.reals()?;
        let mut asg: Assignment = vec![];
        for v in vars {
            let val = q.problem.names.iter().position(|n| n == v).and_then(|i| r.get(i).cloned()).unwrap_or_else(|| RealAlg::int(0));
            asg.push((v.clone(), val));
        }
        Ok(asg)
    };
    if c.section {
        let m = sgn(&c.value);
        let asg = point(leaf, true)?;
        a.result = Expr::list(vec![crate::radical::to_expr(&m), rules(&asg)]);
        a.reason = format!("The {word} is attained; every point in the decomposition was checked, and none does better.");
        a.extra.push(("attained".into(), Expr::bool(true)));
        a.certificate.values.push((f.clone(), asg.clone(), m));
        a.witness = Some(asg);
    } else if k == 0 {
        a.result = Expr::list(vec![inf(max), Expr::list(vec![])]);
        a.reason = format!("The objective is unbounded {}: it takes values beyond any number while the constraints hold.", if max { "above" } else { "below" });
        a.extra.push(("attained".into(), Expr::bool(false)));
        a.extra.push(("bounded".into(), Expr::bool(false)));
        a.witness = Some(point(leaf, false)?);
    } else {
        let m = sgn(&cells[k - 1].value);
        a.result = Expr::list(vec![crate::radical::to_expr(&m), Expr::list(vec![])]);
        a.reason = format!("The objective gets arbitrarily close to this value but never reaches it, so it is the {} but there is no {word} point.", if max { "supremum" } else { "infimum" });
        a.extra.push(("attained".into(), Expr::bool(false)));
        a.extra.push((if max { "supremum" } else { "infimum" }.into(), crate::radical::to_expr(&m)));
        a.witness = Some(point(leaf, false)?);
    }
    Ok(a)
}
fn inf(pos: bool) -> Expr {
    if pos {
        Expr::sym("Infinity")
    } else {
        Expr::call("DirectedInfinity", vec![Expr::from(-1)])
    }
}

/// The range of an objective at the low end: no feasible point, unbounded, or the exact
/// minimum or infimum (with whether it is attained).
pub enum Extent {
    Infeasible,
    Unbounded,
    Value(RealAlg, bool),
}
/// The lowest (or, with `max`, highest) value of `f` under the constraints.
pub fn extent(f: &Expr, cons: &Expr, vars: &[Expr], max: bool) -> Res<Extent> {
    let t = Expr::sym("\u{1}value");
    let obj = if max { crate::ex::neg(f) } else { f.clone() };
    let body = crate::ex::and(vec![cons.clone(), Expr::call("Equal", vec![t.clone(), obj])]);
    let stmt = Expr::call("Exists", vec![Expr::list(vars.to_vec()), body]);
    let p = prepare(&stmt, std::slice::from_ref(&t))?;
    if p.problem.free != 1 {
        return unsupported("The constraints contain symbols that are not variables.");
    }
    let out = cad::solve(&p.problem)?;
    let mut prev: Option<RealAlg> = None;
    for l in &out.leaves {
        let v = l.point.reals()?[0].clone();
        let sec = l.sections.first().copied().unwrap_or(false);
        if l.truth {
            let s = |v: RealAlg| if max { v.neg() } else { v };
            return Ok(if sec {
                Extent::Value(s(v), true)
            } else {
                match prev {
                    Some(p) => Extent::Value(s(p), false),
                    None => Extent::Unbounded,
                }
            });
        }
        if sec {
            prev = Some(v);
        }
    }
    Ok(Extent::Infeasible)
}
