//! The front door: questions about expressions in, graded numbers out. Each function first
//! computes fast and then tries to prove, and reports whichever it achieved.
use crate::audit::audit;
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
    if v.is_empty() {
        return bad(format!("`{e}` has no value among the real numbers."));
    }
    if !v.is_bounded() {
        return bad(format!("`{e}` is undefined, or a step in it is too large for ordinary decimals (about 10^308)."));
    }
    if !v.is_ok() {
        return bad(format!("`{e}` sits too close to a jump or to the edge of where it exists to tell its value in ordinary decimals."));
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
    /// Estimated absolute error of `value`; at most half the distance between proven limits.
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
    if a.is_bounded() && b.is_bounded() {
        return finite_integral(&p, a, b);
    }
    if a.lo() == b.lo() {
        return bad("Both limits are the same infinity, which is not a range.");
    }
    if a.lo() > b.lo() {
        let v = infinite_integral(&p, e, x, b, a)?;
        return Ok(Value { value: -v.value, ..v });
    }
    infinite_integral(&p, e, x, a, b)
}
/// Sin[x]/x and the like up to infinity: the areas between the zeros of the wave take turns in sign and become smaller, so
/// their sum settles although the area under the absolute value may have no end. `None`: it is no wave of one length, or it
/// is not certain to fade.
pub fn fading_wave(e: &Expr, x: &Expr, a: &Expr, b: &Expr) -> Option<R<Value>> {
    let far = |e: &Expr| e.is_sym("Infinity") || e.args_of("Times").is_some_and(|a| a.len() == 2 && a[0].is_int(-1) && a[1].is_sym("Infinity"));
    let back = e.subst_raw(x, &Expr::call("Times", vec![Expr::from(-1), x.clone()]));
    match (far(a), far(b)) {
        (false, true) if b.is_sym("Infinity") => tail_of_wave(e, x, constant(a).ok()?),
        (true, false) if !a.is_sym("Infinity") => tail_of_wave(&back, x, constant(b).ok()?.neg()),
        (true, true) if b.is_sym("Infinity") && !a.is_sym("Infinity") => {
            let (r, l) = (tail_of_wave(e, x, Iv::from(0.0))?, tail_of_wave(&back, x, Iv::from(0.0))?);
            Some(r.and_then(|r| Ok(sum_of(&[r, l?]))))
        }
        _ => None,
    }
}
fn sum_of(v: &[Value]) -> Value {
    let error = v.iter().map(|v| v.error).sum::<f64>();
    let why = format!("The pieces between the zeros of the wave take turns in sign and fade; their sum has an estimated error of {error:.0e}.");
    Value { value: v.iter().map(|v| v.value).sum(), bounds: None, error, status: Status::estimate(why) }
}
fn tail_of_wave(e: &Expr, x: &Expr, a: Iv) -> Option<R<Value>> {
    // One length for all waves in it, and the place of one zero
    let (mut length, mut zero, mut one) = (None, 0.0, true);
    e.visit(&mut |t| {
        if let (Some(h @ ("Sin" | "Cos")), [u]) = (t.head_name(), t.args()) {
            if u.contains(x) {
                let line = Program::compile(std::slice::from_ref(u), std::slice::from_ref(x)).ok().and_then(|p| {
                    let [c, d, far] = [0.0, 1.0, 1e3].map(|t| p.eval1(&[t]));
                    let w = d - c;
                    ((c + 1e3 * w - far).abs() <= 1e-12 * (c.abs() + 1e3 * w.abs()) && w != 0.0 && w.is_finite()).then_some((c, w))
                });
                match (line, length) {
                    (Some((c, w)), None) => (length, zero) = (Some(std::f64::consts::PI / w.abs()), (if h == "Cos" { std::f64::consts::FRAC_PI_2 } else { 0.0 } - c) / w),
                    (Some((_, w)), Some(l)) if (std::f64::consts::PI / w.abs() - l).abs() <= 1e-12 * l => {}
                    _ => one = false,
                }
            }
        }
        true
    });
    let length = length.filter(|_| one && a.is_bounded())?;
    let p = Program::compile(std::slice::from_ref(e), std::slice::from_ref(x)).ok()?;
    // Half a wave on, every part of it has changed its sign: Sin[x]/x + 1/x^2 has a part that adds up in silence
    let turned = e.rebuild_with(&|t| matches!(t.head_name(), Some("Sin" | "Cos")).then(|| if t.contains(x) { Expr::call("Times", vec![Expr::from(-1), t.clone()]) } else { t.clone() }), &mut |t| t);
    let other = Program::compile(&[turned], std::slice::from_ref(x)).ok()?;
    let odd = (1..24).map(|k| a.mid().abs() + length * k as f64 * 0.77).all(|t| {
        let (u, v) = (p.eval1(&[t]), other.eval1(&[t]));
        (u + v).abs() <= 1e-9 * (u.abs() + v.abs())
    });
    if !odd {
        return None;
    }
    // Eight waves on, where the middle of the graph has come to an end as a rule
    let from = zero + length * (((a.mid().abs() - zero) / length).ceil() + 16.0);
    // From there on its bounds go down from octave to octave, and to nothing: no bump hides further out
    let mut size = f64::INFINITY;
    let mut start = 0.0;
    for k in 0..400 {
        let s = p.eval_iv(&[Iv::new(from * 2f64.powi(k), from * 2f64.powi(k + 1))])[0].mag();
        if !(s <= size) {
            return None;
        }
        size = s;
        if k == 0 {
            start = s;
        }
    }
    if size > 0.05 * start {
        return None;
    }
    Some((|| {
        let head = finite_integral(&p, a, Iv::from(from))?;
        let mut sums = vec![0.0];
        let (mut error, mut last) = (head.error, 0.0f64);
        for k in 0..48 {
            let q = finite_integral(&p, Iv::from(from + k as f64 * length), Iv::from(from + (k + 1) as f64 * length))?;
            // Pieces of nothing but rounding have no sign: (Sin[x]-x Cos[x])/x^2 ends at 0 at every zero
            let none = 1e-12 * start * length;
            if k > 0 && q.value.abs() > none && (q.value * last > 0.0 || q.value.abs() > last.abs()) {
                return crate::no(Kind::NotConverged, "The waves do not fade evenly, so their sum cannot be told from the first of them.");
            }
            (last, error) = (q.value, error + q.error);
            sums.push(sums[k] + q.value);
        }
        // Euler's transformation: the means of neighbours, of these again, and so on
        let mut before = sums[sums.len() - 1];
        while sums.len() > 1 {
            before = sums[sums.len() - 1];
            sums = sums.windows(2).map(|w| (w[0] + w[1]) / 2.0).collect();
        }
        let value = head.value + sums[0];
        let error = (error + 4.0 * (sums[0] - before).abs()).max(4.0 * f64::EPSILON * (head.value.abs() + value.abs()));
        Ok(sum_of(&[Value { value, bounds: None, error, status: Status::estimate("") }]))
    })())
}
/// At least one end infinite, a < b: an ordinary middle part, and tails on a logarithmic scale,
/// x = +-e^s, where a bump far out cannot hide.
fn infinite_integral(p: &Program, e: &Expr, x: &Expr, a: Iv, b: Iv) -> R<Value> {
    let far = |other: Iv| 1000.0 + if other.is_bounded() { 2.0 * other.mag() } else { 0.0 };
    let l = if a.is_bounded() { a } else { Iv::from(-far(b)) };
    let h = if b.is_bounded() { b } else { Iv::from(far(a)) };
    let mut parts = vec![finite_integral(p, l, h)?];
    for (end, from, sign) in [(b, h, 1.0), (a, l.neg(), -1.0)] {
        if end.is_bounded() {
            continue;
        }
        let up = Expr::call("Exp", vec![x.clone()]);
        let at = if sign > 0.0 { up.clone() } else { Expr::call("Minus", vec![up.clone()]) };
        let g = Program::compile(&[Expr::call("Times", vec![e.subst_raw(x, &at), up])], std::slice::from_ref(x))?;
        // Overflow turns 1/x^2 into a silent zero; intervals notice.
        let size = |s: f64| g.eval_iv(&[Iv::from(s)])[0].mag();
        // Powers of a huge x overflow, so settle for a shorter reach (never below 10^10) if needed.
        let mut tail = finite_integral(&g, from.ln(), Iv::from(100.0));
        let mut last = 100.0;
        for shorter in [50.0, 25.0] {
            if tail.is_err() && !size(last).is_finite() && from.hi() < 1e9 {
                last = shorter;
                tail = finite_integral(&g, from.ln(), Iv::from(last));
            }
        }
        parts.push(tail?);
        // Beyond that the function is only sampled.
        let f = |s: f64| g.eval1(&[s]);
        let sum: f64 = parts.iter().map(|p| p.value.abs()).sum();
        let faded = (0..=8).all(|k| size(last + k as f64 * 0.5) <= (1e-30 * sum).max(1e-300));
        if !faded {
            // The rest beyond the last sample is guessed from the size there.
            let Some(top) = [690.0, 340.0, 170.0].into_iter().filter(|t| size(*t).is_finite()).min_by(|a, b| (a * size(*a)).total_cmp(&(b * size(*b)))) else {
                return crate::no(Kind::NotConverged, "The function grows too large to be followed towards infinity.");
            };
            let q = quad::integrate(&f, last, top, 1e-10, 1e-14)?;
            parts.push(Value { value: q.value, bounds: None, error: q.error + 2.0 * top * size(top), status: q.status });
        }
    }
    let value: f64 = parts.iter().map(|p| p.value).sum();
    let error = parts.iter().map(|p| p.error).sum::<f64>().max(f64::EPSILON * value.abs()).max(f64::MIN_POSITIVE);
    if !(error <= 1e-6 * (value.abs() + 1e-3)) {
        return crate::no(Kind::NotConverged, "The integral did not settle: it may be infinite, or the function may fade away too slowly.");
    }
    Ok(Value { value, bounds: None, error, status: Status::estimate(format!("The pieces of the range add up with an estimated error of {error:.0e}. An infinite range can be sampled but not proved.")) })
}
fn finite_integral(p: &Program, a: Iv, b: Iv) -> R<Value> {
    // Proof first: it is fast for smooth functions and cannot be fooled.
    let core = quad::enclose(p, a, b, 1e-13, 400).ok();
    if let Some(r) = core.as_ref().filter(|r| r.value.width() <= (1e-6 * r.value.mag()).max(1e-13)) {
        let proved = Value { value: r.value.mid(), bounds: Some(r.value), error: r.value.rad(), status: r.status.clone() };
        if r.value.width() > 1e-6 * r.value.mag() {
            // Tiny: the limits are tight but may miss every digit, which sampling can supply.
            if let Some(s) = sampled_integral(p, a, b, core).ok().filter(|s| s.error < 0.1 * proved.error) {
                return Ok(Value { value: s.value, error: s.error, ..proved });
            }
        }
        return Ok(proved);
    }
    sampled_integral(p, a, b, core)
}
fn sampled_integral(p: &Program, a: Iv, b: Iv, core: Option<quad::Enclosure>) -> R<Value> {
    let (l, h) = (a.mid(), b.mid());
    let f = |t: f64| p.eval1(&[t]);
    // How far each computed value may be from the true one.
    let noise = |t: f64| Some(p.eval_iv(&[Iv::from(t)])[0]).filter(|v| v.is_bounded()).map_or(f64::INFINITY, |v| v.rad());
    // An absolute goal of 1e-14 is no goal for a tiny integral, so that one is lowered to fit.
    let integrate = |l: f64, h: f64| -> R<quad::Integral> {
        let mut q = quad::integrate_noisy(&f, Some(&noise), l, h, 1e-12, 1e-14)?;
        for _ in 0..4 {
            let goal = 1e-12 * q.value.abs();
            if q.value == 0.0 || q.error <= 1e4 * goal || goal > 1e-15 {
                break;
            }
            match quad::integrate_noisy(&f, Some(&noise), l, h, 1e-12, goal) {
                Ok(r) if r.error < q.error => q = r,
                _ => break,
            }
        }
        Ok(q)
    };
    // The ends themselves are only known to so many digits.
    let ends: f64 = [(a, b), (b, a)]
        .iter()
        .filter(|(a, _)| a.width() > 0.0)
        .map(|(a, b)| {
            let m = p.eval_iv(&[*a])[0].mag();
            // Next to a singular end, the value a little further in has to do.
            a.width() * if m.is_finite() { m } else { f(a.mid() + 1e-15 * (b.mid() - a.mid())).abs() }
        })
        .sum();
    let Some(core) = core else {
        let r = integrate(l, h)?;
        return Ok(Value { value: r.value, bounds: None, error: r.error + ends, status: Status::estimate(r.status.why + " A spike narrower than the sampling could be missed.") });
    };
    // Sampling can step over a narrow spike; the unfinished proof knows where to look.
    let (l, h, sign) = if l > h { (h, l, -1.0) } else { (l, h, 1.0) };
    let mut cuts = core.cuts;
    cuts.extend([l, h]);
    cuts.sort_by(f64::total_cmp);
    let (mut v, mut e, mut evals) = (0.0, 0.0, 0);
    for c in cuts.windows(2).filter(|c| c[0] < c[1]) {
        crate::go_on()?;
        let q = integrate(c[0], c[1])?;
        (v, e, evals) = (v + q.value, e + q.error, evals + q.evals);
        if evals > 150_000 {
            return crate::no(Kind::Budget, "The function varies too wildly to integrate within the work limit.");
        }
    }
    v *= sign;
    e += ends;
    let b = core.value;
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
        crate::go_on()?;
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
    if proof.as_ref().is_none_or(|c| c.nature == opt::Nature::Unclear) {
        unproved_minimum(&|x| p.eval1(x), start, &mut min)?;
    }
    if let Some(c) = &proof {
        // The search knows the place to half the digits only, the proof to nearly all.
        if sure_digits(&c.at.x) >= 12 {
            min.x = c.at.x.iter().map(|v| if v.contains(0.0) { 0.0 } else { v.mid() }).collect();
            min.value = c.value.mid();
        }
        match c.nature {
            opt::Nature::Minimum => min.status = Status::enclosed(format!("{} Lower points may exist elsewhere.", c.status.why)),
            opt::Nature::Saddle | opt::Nature::Maximum => min.status = Status::enclosed(c.status.why.clone()),
            opt::Nature::Unclear => {}
        }
    }
    Ok(LocalMin { min, proof })
}
/// How many digits of every one of these numbers their limits leave no doubt about, at most 15.
pub fn sure_digits(v: &[Iv]) -> usize {
    let one = |v: &Iv| if v.width() <= 1e-15 * v.mag().max(1e-6) { 15.0 } else { -(v.width() / v.mag()).log10() };
    v.iter().map(one).fold(15.0, f64::min).max(0.0) as usize
}
/// Second thoughts about a low point without proof: a search also stops where the function falls
/// ever more slowly towards infinity, plunges into a pole, or is simply flat.
fn unproved_minimum(f: &dyn Fn(&[f64]) -> f64, start: &[f64], min: &mut opt::Min) -> R<()> {
    let with = |x: &[f64], i: usize, v: f64| -> f64 {
        let mut y = x.to_vec();
        y[i] = v;
        f(&y)
    };
    if min.value < -1e8 * (1.0 + f(start).abs()) {
        return crate::no(Kind::NoAnswer, format!("The value plunges to {:.0e} next to a place where the function breaks, so there seems to be no minimum here.", min.value));
    }
    for (i, s) in start.iter().enumerate() {
        let x = min.x[i];
        // An exact zero often sits just below the last step.
        if x != 0.0 && x.abs() < 1e-12 {
            let v = with(&min.x, i, 0.0);
            if v <= min.value {
                (min.x[i], min.value) = (0.0, v);
                continue;
            }
        }
        let falls = |k: f64| {
            let (a, b) = (with(&min.x, i, x * k), with(&min.x, i, x * k * k));
            a < min.value && b <= a
        };
        if x.abs() > 10.0 * (1.0 + s.abs()) && falls(2.0) {
            return crate::no(Kind::NoAnswer, "The function keeps falling, ever more slowly, however far the search goes, so no minimum was found that way.");
        }
        if x != 0.0 && x.abs() < 1e-9 && falls(0.5) && !with(&min.x, i, 0.0).is_finite() {
            return crate::no(Kind::NoAnswer, "The function keeps falling right up to a point where it stops existing, so it has no minimum here.");
        }
    }
    let flat = (0..start.len()).all(|i| {
        let x = min.x[i];
        [1e-2, 1e-4].iter().all(|h| [x + h * (1.0 + x.abs()), x - h * (1.0 + x.abs())].iter().all(|v| with(&min.x, i, *v) == min.value))
    });
    if flat {
        min.status = Status::estimate("The function looks perfectly flat around this point, so nothing nearby is lower, but the real minimum may be somewhere else.");
    }
    Ok(())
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
/// Fit `model` (an expression in `xs` and `params`) to rows of data (x1, .., xk, y). Where it can be proved that the sum of
/// squares has a lowest point next to what was found, the parameters are those of that point.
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
    let mut f = opt::levenberg_marquardt(&rj, start, 500)?;
    if data.len() <= 100 && k <= 6 {
        if let Some(at) = lowest_squares(model, xs, params, data, &f.params).filter(|at| sure_digits(at) >= 12) {
            f.params = at.iter().map(|v| if v.contains(0.0) { 0.0 } else { v.mid() }).collect();
            f.status = Status::enclosed(format!("Proved: the sum of the squares is lowest here among all values nearby. {}", f.status.why));
        }
    }
    Ok(f)
}
fn lowest_squares(model: &Expr, xs: &[Expr], params: &[Expr], data: &[Vec<f64>], at: &[f64]) -> Option<Vec<Iv>> {
    let squares = data.iter().map(|d| {
        let v: Vec<Expr> = d.iter().map(|v| Rat::from_f64(*v).map(Expr::rat)).collect::<Option<_>>()?;
        let miss = Expr::call("Plus", vec![xs.iter().zip(&v).fold(model.clone(), |m, (x, v)| m.subst_raw(x, v)), Expr::call("Times", vec![Expr::from(-1), v[xs.len()].clone()])]);
        Some(Expr::call("Power", vec![miss, Expr::from(2)]))
    }).collect::<Option<Vec<_>>>()?;
    let p = Program::compile(&[Expr::call("Plus", squares)], params).ok()?;
    let c = opt::certify_critical(&p, at).ok()?;
    (c.nature == opt::Nature::Minimum).then_some(c.at.x)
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
    let mut run = ode_program(&p, t0, &start, t1, &ode::Options::default())?;
    let tube = if prove && p.differentiable().is_ok() && t1 != t0 {
        let times: Vec<f64> = (1..=10).map(|k| if k == 10 { t1 } else { t0 + (t1 - t0) * k as f64 / 10.0 }).collect();
        vode::enclose(&p, t0, &y0, &times, &vode::Options { max_steps: 1500, ..Default::default() }).ok()
    } else {
        None
    };
    // Proof beats agreement: where the two part, the run is wrong.
    if let Some(tube) = &tube {
        let sizes = run.solution.sizes();
        for (t, bounds) in tube.t.iter().zip(&tube.y) {
            let Some(y) = run.solution.at(*t) else { break };
            let inside = y.iter().zip(bounds).zip(&sizes[run.solution.index(*t)]).all(|((y, b), s)| {
                let slack = run.agreement * s + ode::Options::default().atol;
                *y >= b.lo() - slack && *y <= b.hi() + slack
            });
            if !inside && (run.trusted_until - t) * (t1 - t0) >= 0.0 {
                run.trusted_until = t0;
                run.status.why = format!("At t = {t} the solver's numbers lie outside the proved limits, so only the proved limits can be used.");
                break;
            }
        }
    }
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
    let mut near: Vec<(f64, f64)> = vec![];
    // Pulses that either run stepped over are pointed out to both, a few times if need be.
    let (mut run, found) = loop {
        crate::go_on()?;
        let (run, loose) = ode::solve_checked_near(&f, jac, t0, y0, t1, &[], o, &near)?;
        let found = audit(p, &run.solution, run.agreement, o.atol);
        let mut missed = audit(p, &loose, run.agreement, o.atol).missed;
        missed.extend(&found.missed);
        if missed.is_empty() || near.len() > 400 {
            break (run, found);
        }
        near.append(&mut missed);
    };
    let mut distrust = |t: Option<f64>, why: &dyn Fn(f64) -> String| {
        if let Some(t) = t.filter(|t| (run.trusted_until - t) * (t1 - t0) >= 0.0) {
            run.trusted_until = t;
            run.status.why = why(t);
        }
    };
    let first = found.missed.iter().map(|m| m.0).min_by(|a, b| ((a - b) * (t1 - t0)).total_cmp(&0.0));
    distrust(first, &|t| format!("Near t = {t:.6} the equation has bursts too short for the solver to follow, so nothing after that can be trusted."));
    distrust(found.branch, &|t| format!("Near t = {t:.6} the slope reacts infinitely sharply to the solution, so other solutions may branch off there; this is only one of them."));
    distrust(found.broken, &|t| format!("The formula has no value near t = {t:.6}, so the starting values say nothing certain about what comes after that."));
    Ok(run)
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
    match e.node() {
        Node::Int(_) | Node::Rat(_) => return konst(e.as_rat().unwrap()),
        Node::Dec(r, _) => return konst(r.clone()),
        // A float written as 0.1 means one tenth.
        Node::Real(x) if x.is_finite() => return konst(crate::prog::decimal(*x).ok_or(()).or_else(|_| err(e))?),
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
                Some(k) if k.abs() <= 64 && f.0.iter().all(|v| v.is_zero()) && !(k <= 0 && f.1.is_zero()) => konst(f.1.pow(k)),
                _ => err(e),
            }
        }
        _ => err(e),
    }
}
#[derive(Clone, Debug)]
pub struct LpAnswer {
    pub solved: lp::Solved,
    /// The value is a limit that can be approached but, because of a strict inequality, not
    /// reached (proved). Then `x` is the limit point, which itself breaks a condition.
    pub not_attained: bool,
    /// Shadow prices, one per elementary condition in the order given: how much the best value
    /// changes per unit added to the right-hand side, for small changes. Empty unless there is a
    /// best value and no whole-number requirement.
    pub prices: Vec<(String, Rat)>,
}
/// Where an elementary condition ended up.
enum Place {
    Row(usize),
    /// (variable, coefficient, limit, is it an upper limit)
    Limit(usize, Rat, Rat, bool),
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
    // Strict conditions as a.x < b, apart from those that whole numbers turn into ordinary ones.
    let mut strict: Vec<(Vec<Rat>, Rat)> = vec![];
    let mut places: Vec<(String, Place)> = vec![];
    let mut push = |l: &Expr, op: &str, r: &Expr| -> R<()> {
        let (f, g) = (linear_form(l, vars)?, linear_form(r, vars)?);
        let mut a: Vec<Rat> = f.0.iter().zip(&g.0).map(|(x, y)| x - y).collect();
        let mut b = &g.1 - &f.1;
        let (mut rel, sign) = match op {
            "LessEqual" | "Less" => (Rel::Le, "<"),
            "GreaterEqual" | "Greater" => (Rel::Ge, ">"),
            "Equal" => (Rel::Eq, "=="),
            _ => return bad(format!("`{op}` is not a condition a linear program can use.")),
        };
        let mut used: Vec<usize> = (0..n).filter(|j| !a[*j].is_zero()).collect();
        if matches!(op, "Less" | "Greater") {
            if rel == Rel::Ge {
                a.iter_mut().for_each(|v| *v = -&*v);
                (b, rel) = (-b, Rel::Le);
            }
            if used.is_empty() {
                // No variable: simply true or false.
                b = Rat::from(if b.num().signum() > 0 { 0 } else { -1 });
            } else if !used.iter().all(|j| p.integer[*j]) {
                strict.push((a.clone(), b.clone()));
            }
        }
        if !used.is_empty() && used.iter().all(|j| p.integer[*j]) {
            // The left side only takes multiples of g, so the right side may as well be one.
            let den = used.iter().fold(quod_num::Int::ONE, |d, j| d.lcm(a[*j].den()));
            let num = used.iter().fold(quod_num::Int::ZERO, |d, j| d.gcd((&a[*j] * &Rat::from(den.clone())).num()));
            let g = Rat::new(num, den);
            let q = &b / &g;
            let up = Rat::from(-(-&q).floor());
            b = &g * &match rel {
                Rel::Le if op != "LessEqual" => &up - &Rat::one(),
                Rel::Le => Rat::from(q.floor()),
                Rel::Ge => up,
                Rel::Eq if up == q => q,
                // Never equal: ask for the impossible 0 <= -1.
                Rel::Eq => {
                    a.iter_mut().for_each(|v| *v = Rat::zero());
                    used.clear();
                    rel = Rel::Le;
                    -Rat::one() / &g
                }
            };
        }
        let text = format!("{l} {sign}{} {r}", if matches!(op, "LessEqual" | "GreaterEqual") { "=" } else { "" });
        // A condition on a single variable is a limit, which keeps the problem small.
        if let ([j], true) = (&used[..], rel != Rel::Eq) {
            let v = &b / &a[*j];
            let is_upper = (rel == Rel::Le) != a[*j].is_neg();
            let s = if is_upper { &mut p.upper[*j] } else { &mut p.lower[*j] };
            let tighter = s.as_ref().is_none_or(|s| if is_upper { v < *s } else { v > *s });
            // Prices refer to the condition as written.
            let k = if op == "Greater" { -&a[*j] } else { a[*j].clone() };
            places.push((text, Place::Limit(*j, k, v.clone(), is_upper)));
            if tighter {
                *s = Some(v);
            }
        } else {
            places.push((text, Place::Row(p.rows.len())));
            // A strict lower limit was turned round above; keep the sign of its price.
            if op == "Greater" {
                p.rows.push(Row { a: a.iter().map(|v| -v).collect(), rel: Rel::Ge, b: -b });
            } else {
                p.rows.push(Row { a, rel, b });
            }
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
    let settled = |outcome: Outcome, why: &str| lp::Solved { outcome, pivots: 0, work: 0, status: Status::exact(why) };
    // Is there a point with room to spare in every strict condition (and equal to `goal`)?
    let room = |p: &Problem, goal: Option<&Rat>| -> R<Option<Vec<Rat>>> {
        let mut q = p.clone();
        q.maximize = true;
        q.rows.iter_mut().for_each(|r| r.a.push(Rat::zero()));
        if let Some(v) = goal {
            q.rows.push(Row { a: p.c.iter().cloned().chain([Rat::zero()]).collect(), rel: Rel::Eq, b: v.clone() });
        }
        q.rows.extend(strict.iter().map(|(a, b)| Row { a: a.iter().cloned().chain([Rat::one()]).collect(), rel: Rel::Le, b: b.clone() }));
        q.c = (0..=n).map(|j| Rat::from((j == n) as i64)).collect();
        q.lower.push(Some(Rat::zero()));
        q.upper.push(Some(Rat::one()));
        q.integer.push(false);
        Ok(match lp::solve(&q, lp::WORK)?.outcome {
            Outcome::Optimal { mut x, value, .. } if !value.is_zero() => {
                x.pop();
                Some(x)
            }
            _ => None,
        })
    };
    let mut solved = lp::solve(&p, lp::WORK)?;
    if !strict.is_empty() && !matches!(solved.outcome, Outcome::Infeasible { .. }) && room(&p, None)?.is_none() {
        solved = settled(Outcome::Infeasible { proof: vec![] }, "Proved: the strict conditions leave no room at all, so nothing satisfies them all.");
    }
    let (mut not_attained, mut prices) = (false, vec![]);
    if let Outcome::Optimal { x, value, dual, .. } = &mut solved.outcome {
        if !strict.is_empty() {
            if let Some(y) = room(&p, Some(value))? {
                *x = y;
            } else {
                // With the whole numbers held fixed, points with room lie next to the limit point.
                let mut q = p.clone();
                for j in (0..n).filter(|j| p.integer[*j]) {
                    (q.lower[j], q.upper[j]) = (Some(x[j].clone()), Some(x[j].clone()));
                }
                if p.integer.contains(&true) && room(&q, None)?.is_none() {
                    return crate::no(Kind::NoAnswer, "This mixture of whole numbers and strict inequalities cannot be settled by this method.");
                }
                not_attained = true;
                solved.status.why = "Proved as a limit: the value can be approached as closely as you like, but a strict inequality keeps it from being reached.".into();
            }
        }
        if !p.integer.contains(&true) {
            // What each variable is still worth after the rows have been paid for.
            let left: Vec<Rat> = (0..n).map(|j| p.rows.iter().zip(dual.iter()).fold(p.c[j].clone(), |s, (r, y)| &s - &(&r.a[j] * y))).collect();
            let mut paid = vec![false; n];
            prices = places
                .into_iter()
                .map(|(text, at)| {
                    let v = match at {
                        Place::Row(i) => dual[i].clone(),
                        Place::Limit(j, k, v, up) => {
                            let active = if up { &p.upper[j] } else { &p.lower[j] };
                            let binds = !left[j].is_zero() && (left[j].is_neg() != maximize) == up && active.as_ref() == Some(&v) && !paid[j];
                            paid[j] |= binds;
                            if binds { &left[j] / &k } else { Rat::zero() }
                        }
                    };
                    (text, v)
                })
                .collect();
        }
        *value = &*value + &c0;
    }
    Ok(LpAnswer { solved, not_attained, prices })
}
