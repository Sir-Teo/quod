//! Reduce, Resolve, FindInstance and When: exact answers for polynomial statements over the
//! reals, chosen among the decision methods by the shape of the statement.
use crate::answer::*;
use crate::budget::{Refusal, Res};
use crate::cad::{self, Problem};
use crate::formula::{remap_f, translate, Translated, VarKind, F, Q};
use crate::ralg::RealAlg;
use quod_expr::Expr;

/// A statement ready for elimination: free variables first (parameters, then the requested
/// variables), then the bound ones in order.
pub struct Prepared {
    pub t: Translated,
    pub problem: Problem,
    /// For each CAD index, the translated index.
    pub order: Vec<usize>,
    /// Number of requested variables among the free ones (they come last among the free).
    pub requested: usize,
}
pub fn prepare(e: &Expr, vars: &[Expr]) -> Res<Prepared> {
    let t = translate(e, vars)?;
    let (pre, m) = t.f.clone().prenex();
    let bound: Vec<usize> = pre.iter().map(|(_, x)| *x).collect();
    let used = m.vars();
    let nreq = vars.len();
    let mut free: Vec<usize> = used.iter().copied().filter(|v| !bound.contains(v) && *v >= nreq).collect();
    for v in &free {
        if !matches!(t.kinds[*v], VarKind::User) {
            return crate::budget::unsupported("Internal error: a helper variable was left free.");
        }
    }
    free.sort();
    let params = free.len();
    // requested variables that occur (absent ones are unconstrained)
    free.extend((0..nreq).filter(|v| used.contains(v)));
    let nfree = free.len();
    let mut order = free;
    let mut quants = vec![];
    for (q, x) in &pre {
        if used.contains(x) {
            order.push(*x);
            quants.push(*q);
        }
    }
    let mut perm = vec![usize::MAX; t.names.len()];
    for (i, &v) in order.iter().enumerate() {
        perm[v] = i;
    }
    for p in perm.iter_mut() {
        if *p == usize::MAX {
            *p = 0;
        }
    }
    let matrix = remap_f(&m, &perm);
    let names: Vec<Expr> = order.iter().map(|&v| t.names[v].clone()).collect();
    let problem = Problem { n: order.len(), free: nfree, quants, matrix, names };
    Ok(Prepared { t, problem, order, requested: nfree - params })
}

fn exact(result: Expr, reason: String, cert: Certificate) -> Answer {
    Answer { result, status: Status::Exact, reason, read_as: vec![], witness: None, counterexample: None, certificate: cert, extra: vec![] }
}
fn assignment(names: &[Expr], vals: Vec<RealAlg>) -> Assignment {
    names.iter().cloned().zip(vals).collect()
}
fn run(e: &Expr, vars: &[Expr]) -> Res<(Prepared, cad::Outcome)> {
    let p = prepare(e, vars)?;
    if !p.t.integers.is_empty() {
        return Err(Refusal { kind: crate::budget::Kind::Unsupported, reason: "integer".into(), hint: None });
    }
    let out = cad::solve(&p.problem)?;
    Ok((p, out))
}

/// Reduce[statement, vars] over the reals: an equivalent condition, solved for the variables
/// in order (parameters, if any, are described first).
pub fn reduce(e: &Expr, vars: &[Expr]) -> Answer {
    guarded(|| reduce_entry(e, vars))
}
fn reduce_entry(e: &Expr, vars: &[Expr]) -> Answer {
    match reduce_inner(e, vars) {
        Ok(a) => a,
        Err(r) if r.reason == "integer" => crate::integers::reduce_integers(e, vars),
        Err(r) => Answer::from_refusal(r),
    }
}
fn describe(p: &Prepared, out: &cad::Outcome) -> String {
    let n = p.problem.n;
    if n == 0 {
        return "The statement has no variables left, so it was evaluated directly.".into();
    }
    if n == 1 {
        let k = out.projection.first().map_or(0, |l| l.len());
        return format!(
            "Every polynomial in it changes sign only at its real roots, so the line was cut at the roots of {} polynomial{} and each piece was tested exactly.",
            k,
            if k == 1 { "" } else { "s" }
        );
    }
    format!(
        "Space was cut into {} pieces on which every polynomial in the statement keeps one sign (a cylindrical decomposition), and each piece was tested exactly.",
        out.cells
    )
}
fn reduce_inner(e: &Expr, vars: &[Expr]) -> Res<Answer> {
    let (p, out) = run(e, vars)?;
    let mut cert = Certificate { statement: Some(e.clone()), method: "cylindrical algebraic decomposition".into(), known: cad::known_values(), ..Default::default() };
    for l in &out.leaves {
        let mut r = l.point.reals()?;
        while r.len() < p.problem.free {
            r.push(RealAlg::int(0));
        }
        cert.cells.push((assignment(&p.problem.names, r), l.truth));
    }
    if p.problem.n >= 1 {
        for f in &out.projection[0] {
            if let Some(cs) = f.univariate(0) {
                let k = RealAlg::roots_of(&cs)?.len();
                cert.root_counts.push((cs, k));
            }
        }
    }
    let mut a = exact(out.formula.clone(), describe(&p, &out), cert);
    a.read_as = p.t.notes.clone();
    a.read_as.insert(0, crate::formula::to_expr(&p.t.f, &p.t.names).to_string());
    if let Some(w) = &out.witness {
        let names: Vec<Expr> = p.problem.names[..w.coords.len()].to_vec();
        let pt = assignment(&names, w.reals()?);
        if out.formula.is_sym("True") {
            a.witness = Some(pt);
        } else {
            a.counterexample = Some(pt);
        }
    }
    if p.problem.free > 0 {
        let pick = |t: bool| out.leaves.iter().filter(|l| l.truth == t).min_by_key(|l| l.point.field.deg() * 1000 + l.point.coords.iter().map(|c| c.len()).sum::<usize>());
        let user: Vec<usize> = (0..p.problem.free).collect();
        let names: Vec<Expr> = user.iter().map(|&i| p.problem.names[i].clone()).collect();
        let full = |l: &cad::Leaf| -> Res<Assignment> {
            let mut r = l.point.reals()?;
            while r.len() < names.len() {
                r.push(RealAlg::int(0));
            }
            Ok(assignment(&names, r))
        };
        if let Some(l) = pick(true) {
            a.witness = Some(full(l)?);
        }
        if let Some(l) = pick(false) {
            a.counterexample = Some(full(l)?);
        }
    }
    Ok(a)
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
    guarded(|| reduce_in_entry(e, vars, dom))
}
fn reduce_in_entry(e: &Expr, vars: &[Expr], dom: Domain) -> Answer {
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
    let mut a = reduce(e, vars);
    if a.status != Status::Exact {
        return a;
    }
    match a.witness.clone() {
        Some(w) => {
            a.result = rules(&w);
            a.reason = "A point where the statement is true, found exactly from the decomposition.".into();
        }
        None => {
            a.result = Expr::list(vec![]);
            a.reason = "The statement is never true; the decomposition shows this exactly.".into();
        }
    }
    a
}
pub fn is_closed(p: &Problem) -> bool {
    p.free == 0
}
pub fn quantifiers(p: &Problem) -> &[Q] {
    &p.quants
}
pub fn matrix(p: &Problem) -> &F {
    &p.matrix
}
