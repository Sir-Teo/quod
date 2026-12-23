//! The front door: questions about expressions in, graded numbers out. Each function first
//! computes fast and then tries to prove, and reports whichever it achieved.
use crate::cert::{self, BallMat};
use crate::iv::Iv;
use crate::lp::{self, Outcome, Problem, Rel, Row};
use crate::prog::Program;
use crate::{bad, dense::Mat, global, ode, opt, quad, roots, vode};
use crate::{Kind, Status, R};
use quod_expr::{Expr, Node};
use quod_num::Rat;

/// Enclose a constant expression such as `Sqrt[2]/3`.
pub fn constant(e: &Expr) -> R<Iv> {
    let v = Program::compile(std::slice::from_ref(e), &[])?.eval_iv(&[])[0];
    if v.is_empty() || !v.is_bounded() {
        return bad(format!("`{e}` is not a real number."));
    }
    Ok(v)
}
/// A matrix of constant expressions, every entry enclosed.
pub fn matrix(rows: &[Vec<Expr>]) -> R<BallMat> {
    let c = rows.first().map_or(0, |r| r.len());
    if rows.iter().any(|r| r.len() != c) {
        return bad("The rows of the matrix have different lengths.");
    }
    BallMat::from_iv(rows.len(), c, &rows.iter().flatten().map(constant).collect::<R<Vec<_>>>()?)
}
/// Solve A x = b with proven bounds.
pub fn linear_solve(a: &[Vec<Expr>], b: &[Expr]) -> R<cert::Enclosed<Vec<Iv>>> {
    cert::solve(&matrix(a)?, &b.iter().map(constant).collect::<R<Vec<_>>>()?)
}

/// A number with, when possible, proven bounds.
#[derive(Clone, Debug)]
pub struct Value {
    pub value: f64,
    /// Proven limits (then the status is `Enclosed`).
    pub bounds: Option<Iv>,
    /// Estimated absolute error when there are no proven limits.
    pub error: f64,
    pub status: Status,
}
/// Numerical integral of `e` over x from a to b (constant expressions; `Infinity` allowed).
pub fn integrate(e: &Expr, x: &Expr, a: &Expr, b: &Expr) -> R<Value> {
    let p = Program::compile(std::slice::from_ref(e), std::slice::from_ref(x))?;
    let end = |e: &Expr| -> R<Iv> {
        if e.is_sym("Infinity") {
            return Ok(Iv::from(f64::INFINITY));
        }
        if e.args_of("Times").is_some_and(|a| a.len() == 2 && a[0].is_int(-1) && a[1].is_sym("Infinity")) {
            return Ok(Iv::from(f64::NEG_INFINITY));
        }
        constant(e)
    };
    let (a, b) = (end(a)?, end(b)?);
    let inf = !(a.is_bounded() && b.is_bounded());
    // Proof first: it is fast for smooth functions and cannot be fooled.
    let far = |v: Iv| if v.is_bounded() { v } else { Iv::from(v.lo().clamp(-1000.0, 1000.0)) };
    let core = quad::enclose(&p, far(a), far(b), 1e-13, 400).ok();
    if let Some(r) = core.as_ref().filter(|r| !inf && r.value.width() <= (1e-6 * r.value.mag()).max(1e-13)) {
        return Ok(Value { value: r.value.mid(), bounds: Some(r.value), error: r.value.rad(), status: r.status.clone() });
    }
    let (l, h) = (if a.is_bounded() { a.mid() } else { a.lo() }, if b.is_bounded() { b.mid() } else { b.lo() });
    let f = |t: f64| p.eval1(&[t]);
    let Some(core) = core else {
        let r = quad::integrate(&f, l, h, 1e-12, 1e-14)?;
        return Ok(Value { value: r.value, bounds: None, error: r.error, status: Status::estimate(r.status.why + " A spike narrower than the sampling could be missed.") });
    };
    // Sampling can step over a narrow spike; the unfinished proof knows where to look.
    let (l, h, sign) = if l > h { (h, l, -1.0) } else { (l, h, 1.0) };
    let mut cuts = core.cuts;
    cuts.extend([l, h]);
    cuts.sort_by(f64::total_cmp);
    let (mut v, mut e, mut evals) = (0.0, 0.0, 0);
    for c in cuts.windows(2).filter(|c| c[0] < c[1]) {
        let q = quad::integrate(&f, c[0], c[1], 1e-12, 1e-14)?;
        (v, e, evals) = (v + q.value, e + q.error, evals + q.evals);
        if evals > 300_000 {
            return crate::no(Kind::Budget, "The function varies too wildly to integrate within the work limit.");
        }
    }
    v *= sign;
    let b = core.value;
    if inf {
        return Ok(Value { value: v, bounds: None, error: e, status: Status::estimate(format!("Rules of different accuracy agree; the estimated error is {e:.0e}. An infinite range can be sampled but not proved.")) });
    }
    if v + e < b.lo() || v - e > b.hi() {
        return crate::no(Kind::NotConverged, "Sampling the function disagrees with its proved limits, so it varies too wildly to integrate this way.");
    }
    Ok(Value { value: v, bounds: None, error: e, status: Status::estimate(format!("The estimated error is {e:.0e}; proved only that the value lies between {:.6e} and {:.6e}.", b.lo(), b.hi())) })
}

#[derive(Clone, Debug)]
pub struct FoundRoot {
    pub x: Vec<f64>,
    /// Box proven to contain exactly one root.
    pub bounds: Option<Vec<Iv>>,
    pub status: Status,
}
/// Root of equations (or expressions meant to be zero) near a starting point.
pub fn find_root(eqs: &[Expr], vars: &[Expr], start: &[f64]) -> R<FoundRoot> {
    let p = Program::compile(eqs, vars)?;
    let r = roots::find(&p, start)?;
    Ok(match roots::certify(&p, &r.x) {
        Ok(c) => FoundRoot {
            x: c.x.iter().map(|v| v.mid()).collect(),
            bounds: Some(c.x),
            status: Status::enclosed("Proved: exactly one root lies inside these limits. Other roots may exist elsewhere."),
        },
        Err(_) => FoundRoot { x: r.x, bounds: None, status: Status::estimate(format!("{} It could not be proved to be a genuine root.", r.status.why)) },
    })
}
/// All roots inside given ranges, with a proof that none is missing when possible.
pub fn all_roots(eqs: &[Expr], vars: &[Expr], ranges: &[(f64, f64)]) -> R<roots::AllRoots> {
    let p = Program::compile(eqs, vars)?;
    let b = boxed(vars, ranges)?;
    let mut r = roots::all_roots(&p, &b, 40_000 / vars.len().max(1))?;
    real_only(&p, &b, &mut r.status);
    Ok(r)
}
/// Say so when part of the range was skipped because a step there has no real value, as in
/// Abs[Sqrt[x]] for negative x: with complex numbers the answer could differ.
fn real_only(p: &Program, b: &[Iv], s: &mut Status) {
    if p.eval_iv(b).iter().any(|v| !v.is_ok()) {
        s.why.push_str(" Only points where every step gives a real number were considered.");
    }
}
fn boxed(vars: &[Expr], ranges: &[(f64, f64)]) -> R<Vec<Iv>> {
    if vars.len() != ranges.len() {
        return bad(format!("There are {} ranges for {} variables.", ranges.len(), vars.len()));
    }
    if ranges.iter().any(|(a, b)| !(a <= b)) {
        return bad("A range has its lower end above its upper end.");
    }
    Ok(ranges.iter().map(|(a, b)| Iv::new(*a, *b)).collect())
}

/// Lowest value of `e` over a finite box, proven global when the search closes.
pub fn minimize_in(e: &Expr, vars: &[Expr], ranges: &[(f64, f64)]) -> R<global::GlobalMin> {
    let p = Program::compile(std::slice::from_ref(e), vars)?;
    let b = boxed(vars, ranges)?;
    let mut r = global::minimize(&p, &b, 1e-9, 20_000 / vars.len().max(1))?;
    real_only(&p, &b, &mut r.status);
    Ok(r)
}
#[derive(Clone, Debug)]
pub struct LocalMin {
    pub min: opt::Min,
    /// Proof that this is a genuine critical point, with its type.
    pub proof: Option<opt::Critical>,
}
/// Local minimum of `e` near a starting point.
pub fn minimize_from(e: &Expr, vars: &[Expr], start: &[f64]) -> R<LocalMin> {
    let p = Program::compile(std::slice::from_ref(e), vars)?;
    if start.len() != vars.len() {
        return bad(format!("There are {} starting values for {} variables.", start.len(), vars.len()));
    }
    let smooth = p.differentiable().is_ok();
    let mut from = start.to_vec();
    let mut tries = 0;
    let (mut min, proof) = loop {
        tries += 1;
        let first = if smooth { opt::bfgs(&|x| p.grad(x), &from, &[], 2000) } else { bad("") };
        let min = match first {
            Ok(m) => m,
            Err(r) if r.kind == Kind::NoAnswer => return Err(r),
            Err(_) => opt::nelder_mead(&|x| p.eval1(x), &from, &[], 20_000 * vars.len().max(1))?,
        };
        let proof = if smooth { opt::certify_critical(&p, &min.x).ok() } else { None };
        if proof.as_ref().is_some_and(|c| c.nature == opt::Nature::Minimum) {
            break (min, proof);
        }
        // A vanishing slope can also mean a saddle or an inflection: look around for lower ground.
        match lower_nearby(&p, &min.x, min.value, smooth) {
            Some(x) if tries < 20 => from = x,
            Some(_) => return crate::no(Kind::NotConverged, "Every place where the slope vanished still had lower points next to it, so no minimum was found."),
            None => break (min, proof),
        }
    };
    if let Some(c) = &proof {
        match c.nature {
            opt::Nature::Minimum => min.status = Status::enclosed(format!("{} Lower points may exist elsewhere.", c.status.why)),
            opt::Nature::Saddle | opt::Nature::Maximum => min.status = Status::enclosed(c.status.why.clone()),
            opt::Nature::Unclear => {}
        }
    }
    Ok(LocalMin { min, proof })
}
/// A clearly lower point within a few percent of x, along the axes and curvature directions.
fn lower_nearby(p: &Program, x: &[f64], f: f64, smooth: bool) -> Option<Vec<f64>> {
    let n = x.len();
    let mut dirs: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect()).collect();
    if smooth {
        if let Ok(e) = crate::eig::eig_sym(&p.hessian(x)) {
            dirs.extend((0..n).map(|k| e.vectors.col(k)));
        }
    }
    let size = 1.0 + x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    for h in [1e-2, 1e-3, 1e-4] {
        for d in &dirs {
            for s in [h * size, -h * size] {
                let y: Vec<f64> = x.iter().zip(d).map(|(x, d)| x + s * d).collect();
                if p.eval1(&y) < f - 1e-13 * (1.0 + f.abs()) {
                    return Some(y);
                }
            }
        }
    }
    None
}
/// Fit `model` (an expression in `xs` and `params`) to rows of data (x1, .., xk, y).
pub fn fit(model: &Expr, xs: &[Expr], params: &[Expr], data: &[Vec<f64>], start: &[f64]) -> R<opt::Fit> {
    let vars: Vec<Expr> = params.iter().chain(xs).cloned().collect();
    let p = Program::compile(std::slice::from_ref(model), &vars)?;
    p.differentiable()?;
    if start.len() != params.len() {
        return bad(format!("There are {} starting values for {} parameters.", start.len(), params.len()));
    }
    if data.iter().any(|r| r.len() != xs.len() + 1 || !r.iter().all(|v| v.is_finite())) {
        return bad(format!("Every data row needs {} ordinary numbers.", xs.len() + 1));
    }
    let k = params.len();
    let rj = |q: &[f64]| {
        let mut j = Mat::zeros(data.len(), k);
        let r = data
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let z: Vec<f64> = q.iter().chain(&d[..xs.len()]).copied().collect();
                let (v, g) = p.grad(&z);
                j.row_mut(i).copy_from_slice(&g[..k]);
                v - d[xs.len()]
            })
            .collect();
        (r, j)
    };
    opt::levenberg_marquardt(&rj, start, 500)
}

#[derive(Clone, Debug)]
pub struct OdeAnswer {
    pub run: ode::Checked,
    /// Proven bounds along the way, as far as they could be pushed.
    pub tube: Option<vode::Tube>,
}
/// Solve y_i' = rhs_i(t, y) from y(t0) = y0 to t1. With `prove`, also enclose the solution at
/// 10 evenly spaced times (small, non-stiff systems).
pub fn ode(rhs: &[Expr], t: &Expr, ys: &[Expr], t0: f64, y0: &[Expr], t1: f64, prove: bool) -> R<OdeAnswer> {
    if rhs.len() != ys.len() || y0.len() != ys.len() {
        return bad("The number of equations, unknowns and starting values must match.");
    }
    let vars: Vec<Expr> = std::iter::once(t.clone()).chain(ys.iter().cloned()).collect();
    let p = Program::compile(rhs, &vars)?;
    let y0: Vec<Iv> = y0.iter().map(constant).collect::<R<_>>()?;
    let start: Vec<f64> = y0.iter().map(|v| v.mid()).collect();
    let run = ode_program(&p, t0, &start, t1, &ode::Options::default())?;
    let tube = if prove && p.differentiable().is_ok() && t1 != t0 {
        let times: Vec<f64> = (1..=10).map(|k| if k == 10 { t1 } else { t0 + (t1 - t0) * k as f64 / 10.0 }).collect();
        vode::enclose(&p, t0, &y0, &times, &vode::Options { max_steps: 1500, ..Default::default() }).ok()
    } else {
        None
    };
    Ok(OdeAnswer { run, tube })
}
/// [`ode::solve_checked`] for a compiled right-hand side in the variables t, y1..yn, with
/// exact derivatives for the stiff solver.
pub fn ode_program(p: &Program, t0: f64, y0: &[f64], t1: f64, o: &ode::Options) -> R<ode::Checked> {
    let n = y0.len();
    if p.n_vars() != n + 1 || p.n_outputs() != n {
        return bad("The number of equations, unknowns and starting values must match.");
    }
    let join = |t: f64, y: &[f64]| -> Vec<f64> { std::iter::once(t).chain(y.iter().copied()).collect() };
    let f = |t: f64, y: &[f64], d: &mut [f64]| p.eval_into(&join(t, y), d);
    let jac = |t: f64, y: &[f64]| {
        let j = p.jacobian(&join(t, y)).1;
        Mat::from_fn(n, n, |i, k| j[(i, k + 1)])
    };
    let jac: Option<&dyn Fn(f64, &[f64]) -> Mat> = if p.differentiable().is_ok() { Some(&jac) } else { None };
    ode::solve_checked(&f, jac, t0, y0, t1, &[], o)
}

/// Coefficients of an expression that is linear in `vars`, plus its constant part.
pub fn linear_form(e: &Expr, vars: &[Expr]) -> R<(Vec<Rat>, Rat)> {
    let n = vars.len();
    fn err<T>(e: &Expr) -> R<T> {
        bad(format!("`{e}` is not linear with exact (whole or fractional) coefficients."))
    }
    if let Some(i) = vars.iter().position(|v| v == e) {
        return Ok(((0..n).map(|k| Rat::from((k == i) as i64)).collect(), Rat::zero()));
    }
    let konst = |r: Rat| Ok((vec![Rat::zero(); n], r));
    match &**e {
        Node::Int(_) | Node::Rat(_) => return konst(e.as_rat().unwrap()),
        Node::Dec(r, _) => return konst(r.clone()),
        // A float written as 0.1 means one tenth.
        Node::Real(x) if x.is_finite() => return konst(Rat::parse(&format!("{x}")).ok_or(()).or_else(|_| err(e))?),
        _ => {}
    }
    let add = |a: (Vec<Rat>, Rat), b: (Vec<Rat>, Rat)| (a.0.iter().zip(&b.0).map(|(x, y)| x + y).collect(), &a.1 + &b.1);
    let mul = |a: &(Vec<Rat>, Rat), k: &Rat| (a.0.iter().map(|x| x * k).collect::<Vec<_>>(), &a.1 * k);
    let a = e.args();
    match (e.head_name(), a.len()) {
        (Some("Plus"), _) => a.iter().try_fold((vec![Rat::zero(); n], Rat::zero()), |s, t| Ok(add(s, linear_form(t, vars)?))),
        (Some("Times"), _) => {
            let mut acc = (vec![Rat::zero(); n], Rat::one());
            for t in a {
                let f = linear_form(t, vars)?;
                acc = if f.0.iter().all(|v| v.is_zero()) {
                    mul(&acc, &f.1)
                } else if acc.0.iter().all(|v| v.is_zero()) {
                    mul(&f, &acc.1)
                } else {
                    return err(e);
                };
            }
            Ok(acc)
        }
        (Some("Power"), 2) => {
            let f = linear_form(&a[0], vars)?;
            match a[1].as_i64() {
                Some(1) => Ok(f),
                Some(k) if k.abs() <= 64 && f.0.iter().all(|v| v.is_zero()) && !(k < 0 && f.1.is_zero()) => konst(f.1.pow(k)),
                _ => err(e),
            }
        }
        _ => err(e),
    }
}
#[derive(Clone, Debug)]
pub struct LpAnswer {
    pub solved: lp::Solved,
    /// A strict inequality is tight at the optimum: the value is approached, not reached.
    pub not_attained: bool,
}
/// Maximise or minimise a linear expression subject to `LessEqual`, `GreaterEqual`, `Equal`
/// (or strict) conditions. Variables may take any real value unless a condition says otherwise.
pub fn linear_program(objective: &Expr, maximize: bool, conditions: &[Expr], vars: &[Expr], integers: &[Expr]) -> R<LpAnswer> {
    let (c, c0) = linear_form(objective, vars)?;
    let n = vars.len();
    let mut p = Problem { maximize, c, rows: vec![], lower: vec![None; n], upper: vec![None; n], integer: vars.iter().map(|v| integers.contains(v)).collect() };
    if integers.iter().any(|v| !vars.contains(v)) {
        return bad("Only the variables of the problem can be required to be whole numbers.");
    }
    let mut strict: Vec<(Vec<Rat>, Rat)> = vec![];
    let mut push = |l: &Expr, op: &str, r: &Expr| -> R<()> {
        let (f, g) = (linear_form(l, vars)?, linear_form(r, vars)?);
        let a: Vec<Rat> = f.0.iter().zip(&g.0).map(|(x, y)| x - y).collect();
        let b = &g.1 - &f.1;
        let rel = match op {
            "LessEqual" | "Less" => Rel::Le,
            "GreaterEqual" | "Greater" => Rel::Ge,
            "Equal" => Rel::Eq,
            _ => return bad(format!("`{op}` is not a condition a linear program can use.")),
        };
        if matches!(op, "Less" | "Greater") {
            strict.push((a.clone(), b.clone()));
        }
        // A condition on a single variable is a limit, which keeps the problem small.
        let used: Vec<usize> = (0..n).filter(|j| !a[*j].is_zero()).collect();
        if let ([j], true) = (&used[..], rel != Rel::Eq) {
            let v = &b / &a[*j];
            let is_upper = (rel == Rel::Le) != a[*j].is_neg();
            let s = if is_upper { &mut p.upper[*j] } else { &mut p.lower[*j] };
            let tighter = s.as_ref().is_none_or(|s| if is_upper { v < *s } else { v > *s });
            if tighter {
                *s = Some(v);
            }
        } else {
            p.rows.push(Row { a, rel, b });
        }
        Ok(())
    };
    fn walk(e: &Expr, push: &mut dyn FnMut(&Expr, &str, &Expr) -> R<()>) -> R<()> {
        let a = e.args();
        match e.head_name() {
            Some("And" | "List") => a.iter().try_for_each(|x| walk(x, push)),
            Some("Inequality") if a.len() % 2 == 1 => a
                .windows(3)
                .step_by(2)
                .try_for_each(|w| push(&w[0], w[1].as_sym().map_or("?", |s| s.name()), &w[2])),
            Some(op) if a.len() >= 2 => a.windows(2).try_for_each(|w| push(&w[0], op, &w[1])),
            _ => bad(format!("`{e}` is not a condition a linear program can use.")),
        }
    }
    for e in conditions {
        walk(e, &mut push)?;
    }
    let mut solved = lp::solve(&p, lp::WORK)?;
    let mut not_attained = false;
    if let Outcome::Optimal { x, value, .. } = &mut solved.outcome {
        *value = &*value + &c0;
        let at = |a: &[Rat]| a.iter().zip(x.iter()).fold(Rat::zero(), |s, (a, x)| &s + &(a * x));
        not_attained = strict.iter().any(|(a, b)| at(a) == *b);
        if not_attained {
            solved.status.why = "Proved as a limit: the value can be approached as closely as you like, but a strict inequality may keep it from being reached.".into();
        }
    }
    Ok(LpAnswer { solved, not_attained })
}
