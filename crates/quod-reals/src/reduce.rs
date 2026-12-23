//! Reduce, Resolve, FindInstance and When: exact answers for polynomial statements over the
//! reals, chosen among the decision methods by the shape of the statement.
use crate::answer::*;
use crate::budget::Res;
use crate::cad::{self, Problem};
use crate::formula::{remap_f, translate, Translated, VarKind, F};
use crate::ralg::RealAlg;
use quod_expr::Expr;

/// A statement ready for elimination: closed numbers first, then the free variables
/// (parameters before the requested ones), then the bound ones in order.
pub struct Prepared {
    pub t: Translated,
    pub problem: Problem,
    /// The point that made a closed part of the statement false, if one was found.
    pub refuted: Option<Assignment>,
    /// Pieces of space looked at to settle the closed parts.
    pub settled: usize,
}
pub fn prepare(e: &Expr, vars: &[Expr]) -> Res<Prepared> {
    let mut t = translate(e, vars)?;
    // closed quantified parts are separate questions: answering them first keeps their
    // variables out of the rest
    let (mut refuted, mut settled) = (None, 0);
    if matches!(t.f, F::And(_) | F::Or(_)) {
        t.f = settle(t.f.clone(), &t, &mut refuted, &mut settled)?;
    }
    let problem = problem(&t, t.f.clone(), vars.len())?;
    Ok(Prepared { t, problem, refuted, settled })
}
fn settle(f: F, t: &Translated, refuted: &mut Option<Assignment>, cells: &mut usize) -> Res<F> {
    let mut each = |v: Vec<F>, r: &mut Option<Assignment>| v.into_iter().map(|g| settle(g, t, r, cells)).collect::<Res<Vec<F>>>();
    Ok(match f {
        F::And(v) => F::and(each(v, refuted)?),
        F::Or(v) => F::or(each(v, refuted)?),
        F::Qu(..) if f.free_vars().iter().all(|&v| matches!(t.kinds[v], VarKind::Const(_))) => {
            let p = problem(t, f, 0)?;
            let o = cad::solve(&p)?;
            *cells += o.cells;
            let yes = o.formula.is_sym("True");
            if let (false, Some(w), None) = (yes, o.witness, &refuted) {
                *refuted = Some(named(&p, &w));
            }
            if yes { F::T } else { F::Fa }
        }
        f => f,
    })
}
/// Values of the first variables proper, without the helpers for roots.
fn named(p: &Problem, w: &[RealAlg]) -> Assignment {
    p.vars().iter().cloned().zip(w.iter().cloned()).filter(|(n, _)| n.as_sym().is_some()).collect()
}
fn problem(t: &Translated, f: F, nreq: usize) -> Res<Problem> {
    let same = |a: usize, b: usize| match (&t.kinds[a], &t.kinds[b]) {
        (VarKind::Aux, VarKind::Aux) => true,
        (VarKind::User, VarKind::User) => t.names[a] == t.names[b],
        _ => false,
    };
    let (pre, m) = f.prenex(&same);
    let used = m.vars();
    let mut order = vec![];
    let mut consts = vec![];
    for &v in &used {
        if let VarKind::Const(x) = &t.kinds[v] {
            order.push(v);
            consts.push(x.clone());
        }
    }
    let nc = consts.len();
    let bound = |v: &usize| pre.iter().any(|(_, x)| x == v);
    order.extend(used.iter().copied().filter(|v| *v >= nreq && !bound(v) && !matches!(t.kinds[*v], VarKind::Const(_))));
    if order[nc..].iter().any(|&v| matches!(t.kinds[v], VarKind::Aux)) {
        return crate::budget::unsupported("Internal error: a helper variable was left free.");
    }
    // requested variables that occur (absent ones are unconstrained)
    order.extend((0..nreq).filter(|v| used.contains(v)));
    let free = order.len();
    let mut quants = vec![];
    for (q, x) in &pre {
        if used.contains(x) {
            order.push(*x);
            quants.push(*q);
        }
    }
    let mut perm = vec![0; t.names.len()];
    for (i, &v) in order.iter().enumerate() {
        perm[v] = i;
    }
    let names = order.iter().map(|&v| t.names[v].clone()).collect();
    Ok(Problem { n: order.len(), consts, free, quants, matrix: remap_f(&m, &perm), names })
}

/// Reduce[statement, vars] over the reals: an equivalent condition, solved for the variables
/// in order (parameters, if any, are described first).
pub fn reduce(e: &Expr, vars: &[Expr]) -> Answer {
    let e = crate::ex::unchain(e);
    guarded(|| inner(&e, vars).unwrap_or_else(Answer::from_refusal))
}
fn describe(p: &Prepared, out: &cad::Outcome) -> String {
    let n = p.problem.n - p.problem.consts.len();
    if n == 0 && p.settled == 0 {
        return "The statement has no variables left, so it was evaluated directly.".into();
    }
    if n == 1 && !out.first.is_empty() {
        let k = out.first.len();
        return format!(
            "Every polynomial in it changes sign only at its real roots, so the line was cut at the roots of {} polynomial{} and each piece was tested exactly.",
            k,
            if k == 1 { "" } else { "s" }
        );
    }
    format!(
        "Space was cut into {} pieces on which every polynomial in the statement keeps one sign (a cylindrical decomposition), and each piece was tested exactly.",
        out.cells + p.settled
    )
}
fn inner(e: &Expr, vars: &[Expr]) -> Res<Answer> {
    let p = prepare(e, vars)?;
    if !p.t.integers.is_empty() {
        return Ok(crate::integers::reduce_integers(e, vars));
    }
    let out = cad::solve(&p.problem)?;
    let mut cert = Certificate { statement: Some(e.clone()), method: "cylindrical algebraic decomposition".into(), known: out.known.clone(), ..Default::default() };
    // the truth in a cell does not depend on the coordinates left out
    let names = &p.problem.vars()[..p.problem.nfree()];
    let point = |l: &cad::Leaf| -> Assignment { names.iter().cloned().zip(l.vals.iter().cloned().chain(std::iter::repeat(RealAlg::int(0)))).collect() };
    cert.cells = out.leaves.iter().map(|l| (point(l), l.truth)).collect();
    for f in &out.first {
        if let Some(cs) = f.univariate(0) {
            let k = RealAlg::roots_of(&cs)?.len();
            cert.root_counts.push((cs, k));
        }
    }
    cert.facts = samples(e, &cert.cells, &out.formula);
    let mut a = Answer::exact(out.formula.clone(), describe(&p, &out), cert);
    a.read_as = p.t.notes.clone();
    a.read_as.insert(0, e.to_string());
    if let Some(w) = &out.witness {
        let pt = named(&p.problem, w);
        if out.formula.is_sym("True") {
            a.witness = Some(pt);
        } else {
            a.counterexample = Some(pt);
        }
    }
    if out.formula.is_sym("False") && matches!(e.head_name(), Some("ForAll")) {
        a.counterexample = a.counterexample.or(p.refuted);
    }
    // the simplest point of each kind
    let mut by_size: Vec<&cad::Leaf> = out.leaves.iter().collect();
    by_size.sort_by_key(|l| l.vals.iter().map(|v| v.degree()).sum::<usize>());
    if let Some(l) = by_size.iter().find(|l| l.truth) {
        a.witness = Some(point(l));
    }
    let mut no: Vec<Assignment> = by_size.iter().filter(|l| !l.truth).take(24).map(|l| point(l)).collect();
    if !no.is_empty() {
        // a point where the statement is false says more than one where it is undefined
        let k = no.iter().position(|pt| crate::budget::trial(crate::budget::left() / 64, || crate::verify::eval_bool(e, pt)).is_some_and(|r| r == Ok(Some(false))));
        a.counterexample = Some(no.swap_remove(k.unwrap_or(0)));
    }
    Ok(a)
}
/// Points at which a quantified statement must not go against its verdict: where ForAll was
/// found true its body must not be false anywhere, and where Exists was found false its body
/// must not be true anywhere. The points are a fixed pseudo-random spread.
fn samples(e: &Expr, cells: &[(Assignment, bool)], result: &Expr) -> Vec<(Expr, Assignment, bool)> {
    let Some((all, bound, body)) = crate::verify::leading_body(e) else { return vec![] };
    let goal = if all { Expr::call("Not", vec![body]) } else { body };
    let mut out = vec![];
    let closed = [(vec![], all)];
    let bases: Vec<&Assignment> = if result.is_sym(if all { "True" } else { "False" }) && cells.is_empty() { closed.iter().map(|c| &c.0).collect() } else { cells.iter().filter(|(pt, t)| *t == all && pt.iter().all(|(_, v)| v.is_rational())).map(|c| &c.0).collect() };
    let mut seed = 20u64;
    for k in 0..if bases.is_empty() { 0 } else { 48 } {
        let mut pt = bases[k % bases.len()].clone();
        for x in &bound {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            pt.push((x.clone(), RealAlg::rat(quod_num::Rat::frac((seed >> 33) as i64 % 33 - 16, 4))));
        }
        out.push((goal.clone(), pt, false));
    }
    out
}
/// The domain of the variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain {
    Reals,
    Integers,
    Complexes,
}
/// Reduce[statement, vars, domain].
pub fn reduce_in(e: &Expr, vars: &[Expr], dom: Domain) -> Answer {
    match dom {
        Domain::Reals => reduce(e, vars),
        Domain::Integers => crate::integers::reduce_over_integers(e, vars),
        Domain::Complexes => crate::complex::reduce_complex(e, vars),
    }
}
/// Resolve[statement]: eliminate the quantifiers, keeping every free symbol.
pub fn resolve(e: &Expr) -> Answer {
    reduce(e, &[])
}
/// When[statement]: the exact condition on the variables under which the statement is true,
/// with a point inside the condition and a counterexample outside it.
pub fn when(e: &Expr) -> Answer {
    let mut a = reduce(e, &[]);
    if a.status == Status::Exact {
        a.reason = match (&a.witness, &a.counterexample) {
            (Some(_), Some(_)) => format!("{} The statement holds exactly when the condition holds; a counterexample is shown.", a.reason),
            (Some(_), None) => format!("{} The statement holds for every value.", a.reason),
            (None, Some(_)) => format!("{} The statement holds for no value.", a.reason),
            _ => a.reason,
        };
    }
    a
}
/// FindInstance[statement, vars]: one exact point where the statement holds.
pub fn find_instance(e: &Expr, vars: &[Expr]) -> Answer {
    let e = &crate::ex::unchain(e);
    let mut a = reduce(e, vars);
    if a.status != Status::Exact {
        return a;
    }
    match a.witness.clone() {
        Some(mut w) => {
            for v in vars {
                if !w.iter().any(|(n, _)| n == v) {
                    w.push((v.clone(), RealAlg::int(0)));
                }
            }
            a.result = Expr::list(vec![rules(&w)]);
            a.reason = "A point where the statement is true, found exactly from the decomposition.".into();
            a.witness = Some(w);
        }
        None if a.result.is_sym("False") => {
            a.result = Expr::list(vec![]);
            a.reason = "The statement is never true; the decomposition shows this exactly.".into();
        }
        None => return Answer::refused(format!("The solutions are {}, but no single point was picked out of them.", a.result)),
    }
    // the cells described the condition, not this list
    let cells = std::mem::take(&mut a.certificate.cells);
    if !crate::verify::has_quantifier(e) {
        a.certificate.facts = cells.into_iter().map(|(pt, t)| (e.clone(), pt, t)).collect();
    }
    a
}
