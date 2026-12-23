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
    if vars.len() == 1 {
        if let Some(a) = univariate(f, cons, &vars[0], max)? {
            return Ok(a);
        }
    }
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
        a.certificate.known.push((crate::radical::to_expr(&m), m.clone()));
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
    let (t, stmt) = if vars.contains(f) && !max {
        // the objective is a variable: project onto it directly
        let others: Vec<Expr> = vars.iter().filter(|v| *v != f).cloned().collect();
        (f.clone(), if others.is_empty() { cons.clone() } else { Expr::call("Exists", vec![Expr::list(others), cons.clone()]) })
    } else {
        let obj = if max { crate::ex::neg(f) } else { f.clone() };
        let body = crate::ex::and(vec![cons.clone(), Expr::call("Equal", vec![t.clone(), obj])]);
        (t, Expr::call("Exists", vec![Expr::list(vars.to_vec()), body]))
    };
    if max && vars.contains(f) {
        // highest value of x = minus the lowest value of -x: reflect and reuse
        let y = Expr::sym("\u{1}reflected");
        let c2 = cons.subst_raw(f, &crate::ex::neg(&y));
        let vs: Vec<Expr> = vars.iter().map(|v| if v == f { y.clone() } else { v.clone() }).collect();
        return Ok(match extent(&y, &c2, &vs, false)? {
            Extent::Value(v, at) => Extent::Value(v.neg(), at),
            e => e,
        });
    }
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

/// One variable, rational objective, constraints without roots: compare the values at
/// critical points and feasible endpoints with the limits at open ends and poles.
fn univariate(f: &Expr, cons: &Expr, x: &Expr, max: bool) -> Res<Option<Answer>> {
    use crate::formula::translate;
    use crate::univ::{cells, zpoly_signed};
    let tf = translate(&Expr::call("Equal", vec![Expr::sym("\u{1}t"), f.clone()]), &[x.clone(), Expr::sym("\u{1}t")])?;
    let tc = translate(cons, std::slice::from_ref(x))?;
    if tf.names.len() != 2 || tc.names.len() > 1 || tc.f.has_quantifier() || tf.f.has_quantifier() {
        return Ok(None);
    }
    // t == N/D was cleared to t D - N == 0 with D != 0 as a domain condition
    let atoms: Vec<&quod_poly::Poly> = {
        let mut v = vec![];
        tf.f.atoms(&mut v);
        v
    };
    let Some(eq) = atoms.iter().find(|p| p.degree(1) == 1) else { return Ok(None) };
    let cs = eq.coeffs(1);
    let (d, n) = (cs[1].univariate(0), cs[0].univariate(0).map(|v| v.iter().map(|c| -c).collect::<Vec<Rat>>()));
    let (Some(d), Some(mut n)) = (d, n) else { return Ok(None) };
    if max {
        n = n.iter().map(|c| -c).collect();
    }
    if d.iter().all(|c| c.is_zero()) {
        return Ok(None);
    }
    let nz = zpoly_signed(&n);
    let dz = zpoly_signed(&d);
    // critical points: N' D - N D'
    let crit = nz.deriv().mul(&dz).sub(&nz.mul(&dz.deriv()));
    let mut cut: Vec<crate::zpoly::ZPoly> = vec![dz.clone()];
    if !crit.is_zero() {
        cut.push(crit.clone());
    }
    let mut catoms = vec![];
    tc.f.atoms(&mut catoms);
    for p in &catoms {
        if let Some(u) = p.univariate(0) {
            let z = zpoly_signed(&u);
            if !z.is_zero() {
                cut.push(z);
            }
        } else if p.as_constant().is_none() {
            return Ok(None);
        }
    }
    let (_, cl) = cells(&cut)?;
    let ok = |pt: &RealAlg| -> Res<bool> {
        if pt.sign_of(&dz) == 0 {
            return Ok(false);
        }
        Ok(tc.f.eval3(&mut |p| p.as_constant().map(|c| c.num().signum()).or_else(|| p.univariate(0).map(|u| pt.sign_of(&zpoly_signed(&u))))).unwrap_or(false))
    };
    let val = |pt: &RealAlg| -> Res<RealAlg> { pt.eval_poly(&n)?.div(&pt.eval_poly(&d)?) };
    // candidate: (value or -infinity, attained, point)
    let mut best: Option<(Option<RealAlg>, bool, RealAlg)> = None;
    let consider = |v: Option<RealAlg>, att: bool, pt: RealAlg, best: &mut Option<(Option<RealAlg>, bool, RealAlg)>| {
        let better = match (&*best, &v) {
            (None, _) => true,
            (Some((None, _, _)), _) => false,
            (Some(_), None) => true,
            (Some((Some(b), batt, _)), Some(v)) => v < b || (v == b && att && !batt),
        };
        if better {
            *best = Some((v, att, pt));
        }
    };
    let k = cl.len();
    for (i, c) in cl.iter().enumerate() {
        if !ok(&c.sample)? {
            continue;
        }
        if let Some(p) = &c.point {
            consider(Some(val(p)?), true, p.clone(), &mut best);
            continue;
        }
        // an open interval: f is monotone here; look at both ends
        for (end, dir) in [(if i > 0 { cl[i - 1].point.clone() } else { None }, -1i32), (if i + 1 < k { cl[i + 1].point.clone() } else { None }, 1)] {
            match end {
                Some(e) => {
                    if e.sign_of(&dz) != 0 {
                        consider(Some(val(&e)?), false, c.sample.clone(), &mut best);
                    } else {
                        // a pole: the sign of the limit is sign N(e) * sign D on this side
                        let sn = e.sign_of(&nz);
                        let sd = c.sample.sign_of(&dz);
                        if sn * sd < 0 || sn == 0 {
                            if sn == 0 {
                                return Ok(None);
                            }
                            consider(None, false, c.sample.clone(), &mut best);
                        }
                    }
                }
                None => {
                    // x -> +-infinity
                    let (dn, dd) = (nz.deg() as i64, dz.deg() as i64);
                    let s = nz.lc().signum() * dz.lc().signum() * if dir < 0 && (dn - dd) % 2 != 0 { -1 } else { 1 };
                    if nz.is_zero() {
                        consider(Some(RealAlg::int(0)), false, c.sample.clone(), &mut best);
                    } else if dn > dd {
                        if s < 0 {
                            consider(None, false, c.sample.clone(), &mut best);
                        }
                    } else if dn == dd {
                        consider(Some(RealAlg::rat(&Rat::from(nz.lc()) / &Rat::from(dz.lc()))), false, c.sample.clone(), &mut best);
                    } else {
                        consider(Some(RealAlg::int(0)), false, c.sample.clone(), &mut best);
                    }
                }
            }
        }
    }
    let sgn = |v: &RealAlg| if max { v.neg() } else { v.clone() };
    let word = if max { "maximum" } else { "minimum" };
    let mut a = Answer::refused("");
    a.status = Status::Exact;
    a.certificate.method = "critical points, feasible endpoints and limits".into();
    a.certificate.root_counts.push((crit.to_rats(), RealAlg::roots(&crit).map(|r| r.len()).unwrap_or(0)));
    match best {
        None => {
            a.result = Expr::list(vec![inf(!max), Expr::list(vec![])]);
            a.reason = "No point satisfies the constraints, so there is nothing to optimize.".into();
            a.extra.push(("feasible".into(), Expr::bool(false)));
        }
        Some((None, _, pt)) => {
            a.result = Expr::list(vec![inf(max), Expr::list(vec![])]);
            a.reason = format!("The objective is unbounded {}: it takes values beyond any number while the constraints hold.", if max { "above" } else { "below" });
            a.extra.push(("attained".into(), Expr::bool(false)));
            a.extra.push(("bounded".into(), Expr::bool(false)));
            a.witness = Some(vec![(x.clone(), pt)]);
        }
        Some((Some(v), true, pt)) => {
            let m = sgn(&v);
            a.result = Expr::list(vec![crate::radical::to_expr(&m), rules(&vec![(x.clone(), pt.clone())])]);
            a.reason = format!("The {word} is attained: it is the best value among the critical points and feasible endpoints, and no open end or pole does better.");
            a.extra.push(("attained".into(), Expr::bool(true)));
            a.certificate.known.push((crate::radical::to_expr(&m), m.clone()));
            a.certificate.known.push((crate::radical::to_expr(&pt), pt.clone()));
            a.certificate.values.push((f.clone(), vec![(x.clone(), pt.clone())], m));
            a.witness = Some(vec![(x.clone(), pt)]);
        }
        Some((Some(v), false, pt)) => {
            let m = sgn(&v);
            a.result = Expr::list(vec![crate::radical::to_expr(&m), Expr::list(vec![])]);
            a.reason = format!("The objective gets arbitrarily close to this value but never reaches it, so it is the {} but there is no {word} point.", if max { "supremum" } else { "infimum" });
            a.extra.push(("attained".into(), Expr::bool(false)));
            a.extra.push((if max { "supremum" } else { "infimum" }.into(), crate::radical::to_expr(&m)));
            a.witness = Some(vec![(x.clone(), pt)]);
        }
    }
    Ok(Some(a))
}
