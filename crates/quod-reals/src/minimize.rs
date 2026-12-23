//! Exact global Minimize and Maximize for polynomial, rational and radical objectives under
//! polynomial constraints. The objective value t is put first in a cylindrical decomposition
//! of {t == f(x), constraints}; the lowest cell of t above which some point is feasible gives
//! the minimum (a single point: attained) or the infimum (an open interval: not attained).
use crate::answer::*;
use crate::budget::{unsupported, Res};
use crate::cad;
use crate::ex;
use crate::formula::{rational_function, translate};
use crate::radical::to_expr;
use crate::ralg::RealAlg;
use crate::reduce::prepare;
use crate::univ::{cells, zpoly_signed};
use quod_expr::Expr;
use quod_num::Rat;

/// Minimize[{f, constraints}, vars]. `constraints` may be True.
pub fn minimize(f: &Expr, constraints: &Expr, vars: &[Expr]) -> Answer {
    guarded(|| optimize(f, &ex::unchain(constraints), vars, false).unwrap_or_else(Answer::from_refusal))
}
/// Maximize[{f, constraints}, vars].
pub fn maximize(f: &Expr, constraints: &Expr, vars: &[Expr]) -> Answer {
    guarded(|| optimize(f, &ex::unchain(constraints), vars, true).unwrap_or_else(Answer::from_refusal))
}
/// The range of an objective at the low end: no feasible point, unbounded, or the exact
/// minimum or infimum (with whether it is attained).
pub enum Extent {
    Infeasible,
    Unbounded,
    Value(RealAlg, bool),
}
fn value_symbol() -> Expr {
    Expr::sym("\u{1}value")
}
fn optimize(f: &Expr, cons: &Expr, vars: &[Expr], max: bool) -> Res<Answer> {
    let tc = translate(cons, vars)?;
    if !tc.integers.is_empty() {
        return unsupported("Minimize and Maximize work over the reals here; integer conditions such as Element[x, Integers] are not supported.");
    }
    if vars.len() == 1 {
        if let Some((e, w, seen)) = univariate(f, cons, &vars[0], max)? {
            let w = w.map(|p| vec![(vars[0].clone(), p)]);
            let how = "it is the best value among the critical points and feasible endpoints, and no open end or pole does better";
            return Ok(answer(f, cons, max, e, w, seen, tc.notes, how));
        }
    }
    let t = value_symbol();
    let e = extent(f, cons, vars, max)?;
    // a feasible point where the objective has the wanted value
    let at = |v: Expr| -> Res<Assignment> {
        let obj = Expr::call("Equal", vec![v, f.clone()]);
        let closed = Expr::call("Exists", vec![Expr::list(vars.to_vec()), ex::and(vec![cons.clone(), obj])]);
        let q = prepare(&closed, &[])?;
        let Some(w) = cad::solve(&q.problem)?.witness else { return unsupported("Internal error: no feasible point was found in a feasible cell.") };
        Ok(vars.iter().map(|v| (v.clone(), q.problem.vars().iter().position(|n| n == v).and_then(|i| w.get(i).cloned()).unwrap_or_else(|| RealAlg::int(0)))).collect())
    };
    let w = match &e {
        Extent::Infeasible => None,
        Extent::Value(v, true) => Some(at(crate::radical::exact_expr(v))?),
        _ => {
            // any feasible point
            let closed = Expr::call("Exists", vec![Expr::list(vars.to_vec()), ex::and(vec![cons.clone(), Expr::call("Equal", vec![f.clone(), f.clone()])])]);
            let all = crate::reduce::reduce(&closed, &[]);
            all.witness.map(|w| vars.iter().map(|v| (v.clone(), w.iter().find(|(n, _)| n == v).map_or(RealAlg::int(0), |(_, x)| x.clone()))).collect())
        }
    };
    // sample points for the certificate: none of them may do better
    let mut seed = 1u64;
    let mut coord = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        RealAlg::rat(Rat::frac((seed >> 33) as i64 % 65 - 32, 8))
    };
    let seen = (0..24).map(|_| vars.iter().map(|v| (v.clone(), coord())).collect()).collect();
    debug_assert!(!vars.contains(&t));
    let how = format!("the possible objective values were cut into finitely many pieces, and none {} it can be reached", if max { "above" } else { "below" });
    Ok(answer(f, cons, max, e, w, seen, tc.notes, &how))
}
#[allow(clippy::too_many_arguments)]
fn answer(f: &Expr, cons: &Expr, max: bool, e: Extent, w: Option<Assignment>, seen: Vec<Assignment>, notes: Vec<String>, how: &str) -> Answer {
    let mut cert = Certificate { method: "the exact set of values of the objective".into(), ..Default::default() };
    let simple = !crate::verify::has_quantifier(cons);
    let inf = |pos: bool| if pos { Expr::sym("Infinity") } else { Expr::call("Times", vec![Expr::from(-1), Expr::sym("Infinity")]) };
    let word = if max { "maximum" } else { "minimum" };
    if simple {
        for asg in seen {
            let better = match &e {
                Extent::Infeasible => Expr::bool(true),
                Extent::Unbounded => break,
                Extent::Value(m, _) => Expr::call(if max { "Greater" } else { "Less" }, vec![f.clone(), crate::radical::exact_expr(m)]),
            };
            cert.facts.push((ex::and(vec![cons.clone(), better]), asg, false));
        }
        if let Some(w) = &w {
            cert.facts.push((ex::and(vec![cons.clone(), Expr::call("Equal", vec![f.clone(), f.clone()])]), w.clone(), true));
        }
    }
    let flag = |s: &str, b: bool| (s.to_string(), Expr::bool(b));
    let (result, reason, extra) = match &e {
        Extent::Infeasible => (vec![inf(!max), Expr::list(vec![])], "No point satisfies the constraints, so there is nothing to optimize.".to_string(), vec![flag("feasible", false)]),
        Extent::Unbounded => (
            vec![inf(max), Expr::list(vec![])],
            format!("The objective is unbounded {}: it takes values beyond any number while the constraints hold.", if max { "above" } else { "below" }),
            vec![flag("attained", false), flag("bounded", false)],
        ),
        Extent::Value(m, true) => {
            let w = w.as_ref().expect("an attained value has a point");
            cert.known.push((to_expr(m), m.clone()));
            cert.values.push((f.clone(), w.clone(), m.clone()));
            (vec![to_expr(m), rules(w)], format!("The {word} is attained: {how}."), vec![flag("attained", true)])
        }
        Extent::Value(m, false) => {
            let name = if max { "supremum" } else { "infimum" };
            cert.known.push((to_expr(m), m.clone()));
            (
                vec![to_expr(m), Expr::list(vec![])],
                format!("The objective gets arbitrarily close to this value but never reaches it, so it is the {name} but there is no {word} point."),
                vec![flag("attained", false), (name.into(), to_expr(m))],
            )
        }
    };
    let mut a = Answer::exact(Expr::list(result), reason, cert);
    a.read_as = notes;
    a.witness = w;
    a.extra = extra;
    a
}
/// The lowest (or, with `max`, highest) value of `f` under the constraints.
pub fn extent(f: &Expr, cons: &Expr, vars: &[Expr], max: bool) -> Res<Extent> {
    if max {
        // highest value of f = minus the lowest value of -f
        let y = Expr::sym("\u{1}reflected");
        let r = if vars.contains(f) {
            let vs: Vec<Expr> = vars.iter().map(|v| if v == f { y.clone() } else { v.clone() }).collect();
            extent(&y, &cons.subst_raw(f, &ex::neg(&y)), &vs, false)?
        } else {
            extent(&ex::neg(f), cons, vars, false)?
        };
        return Ok(match r {
            Extent::Value(v, at) => Extent::Value(v.neg(), at),
            e => e,
        });
    }
    let (t, stmt) = if vars.contains(f) {
        // the objective is a variable: project onto it directly
        let others: Vec<Expr> = vars.iter().filter(|v| *v != f).cloned().collect();
        (f.clone(), if others.is_empty() { cons.clone() } else { Expr::call("Exists", vec![Expr::list(others), cons.clone()]) })
    } else {
        let t = value_symbol();
        let body = ex::and(vec![cons.clone(), Expr::call("Equal", vec![t.clone(), f.clone()])]);
        (t, Expr::call("Exists", vec![Expr::list(vars.to_vec()), body]))
    };
    let p = prepare(&stmt, std::slice::from_ref(&t))?;
    if p.problem.nfree() == 0 {
        return Ok(if cad::solve(&p.problem)?.formula.is_sym("True") { Extent::Unbounded } else { Extent::Infeasible });
    }
    if p.problem.nfree() != 1 || p.problem.vars()[0] != t {
        return unsupported("The objective or constraints contain symbols that are not variables; parametric optimization is not supported yet.");
    }
    let out = cad::solve(&p.problem)?;
    let mut prev: Option<RealAlg> = None;
    for l in &out.leaves {
        let v = l.vals[0].clone();
        if l.truth {
            return Ok(if l.sections[0] { Extent::Value(v, true) } else { prev.map_or(Extent::Unbounded, |p| Extent::Value(p, false)) });
        }
        if l.sections[0] {
            prev = Some(v);
        }
    }
    Ok(Extent::Infeasible)
}

/// One variable, rational objective, constraints without roots: compare the values at
/// critical points and feasible endpoints with the limits at open ends and poles. Also
/// returns a feasible point (the best one if it exists) and every point looked at.
fn univariate(f: &Expr, cons: &Expr, x: &Expr, max: bool) -> Res<Option<(Extent, Option<RealAlg>, Vec<Assignment>)>> {
    let Ok(rf) = rational_function(f, x) else { return Ok(None) };
    let tc = translate(cons, std::slice::from_ref(x))?;
    if tc.names.len() > 1 || tc.f.has_quantifier() {
        return Ok(None);
    }
    let (mut n, d) = (rf.num, rf.den);
    if max {
        n = n.iter().map(|c| -c).collect();
    }
    let (nz, dz) = (zpoly_signed(&n), zpoly_signed(&d));
    // critical points: N' D - N D'
    let crit = nz.deriv().mul(&dz).sub(&nz.mul(&dz.deriv()));
    let holes: Vec<_> = rf.nonzero.iter().map(|c| zpoly_signed(c)).collect();
    let mut cut = holes.clone();
    cut.push(dz.clone());
    if !crit.is_zero() {
        cut.push(crit.clone());
    }
    let mut catoms = vec![];
    tc.f.atoms(&mut catoms);
    cut.extend(catoms.iter().filter_map(|p| p.univariate(0)).map(|u| zpoly_signed(&u)).filter(|z| !z.is_zero()));
    let (_, cl) = cells(&cut)?;
    let ok = |pt: &RealAlg| -> bool {
        pt.sign_of(&dz) != 0
            && holes.iter().all(|h| pt.sign_of(h) != 0)
            && tc.f.eval3(&mut |p| p.as_constant().map(|c| c.num().signum()).or_else(|| p.univariate(0).map(|u| pt.sign_of(&zpoly_signed(&u))))).unwrap_or(false)
    };
    let val = |pt: &RealAlg| -> Res<RealAlg> { pt.eval_poly(&n)?.div(&pt.eval_poly(&d)?) };
    // (value or -infinity, attained, point)
    let mut best: Option<(Option<RealAlg>, bool, RealAlg)> = None;
    let mut consider = |v: Option<RealAlg>, att: bool, pt: &RealAlg| {
        let better = match (&best, &v) {
            (None, _) => true,
            (Some((None, _, _)), _) => false,
            (Some(_), None) => true,
            (Some((Some(b), batt, _)), Some(v)) => v < b || (v == b && att && !batt),
        };
        if better {
            best = Some((v, att, pt.clone()));
        }
    };
    for (i, c) in cl.iter().enumerate() {
        if !ok(&c.sample) {
            continue;
        }
        if c.point.is_some() || crit.is_zero() {
            consider(Some(val(&c.sample)?), true, &c.sample);
            continue;
        }
        // an open interval: f is strictly monotone here; look at both ends
        let ends = [(i.checked_sub(1).and_then(|j| cl[j].point.as_ref()), -1), (cl.get(i + 1).and_then(|c| c.point.as_ref()), 1)];
        for (end, dir) in ends {
            let v = match end {
                Some(e) if e.sign_of(&dz) != 0 => Some(val(e)?),
                // a pole: N and D have no common root, so f goes to an infinity whose sign is
                // that of N(e) times D on this side
                Some(e) if e.sign_of(&nz) * c.sample.sign_of(&dz) < 0 => None,
                Some(_) => continue,
                None => {
                    // x -> +-infinity
                    let (dn, dd) = (nz.deg() as i64, dz.deg() as i64);
                    let s = nz.lc().signum() * dz.lc().signum() * if dir < 0 && (dn - dd) % 2 != 0 { -1 } else { 1 };
                    if dn > dd {
                        if s > 0 {
                            continue;
                        }
                        None
                    } else if dn == dd {
                        Some(RealAlg::rat(n.last().unwrap() / d.last().unwrap()))
                    } else {
                        Some(RealAlg::int(0))
                    }
                }
            };
            consider(v, false, &c.sample);
        }
    }
    let seen = cl.iter().map(|c| vec![(x.clone(), c.sample.clone())]).collect();
    let sgn = |v: RealAlg| if max { v.neg() } else { v };
    Ok(Some(match best {
        None => (Extent::Infeasible, None, seen),
        Some((None, _, pt)) => (Extent::Unbounded, Some(pt), seen),
        Some((Some(v), att, pt)) => (Extent::Value(sgn(v), att), Some(pt), seen),
    }))
}
