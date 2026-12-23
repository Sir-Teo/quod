//! Deciding how far an antiderivative can be trusted. Proofs come from `quod-check`;
//! everything else is numerical evidence and is labelled so.
use crate::num::{self, C};
use crate::ops::*;
use quod_expr::Expr;

/// How strongly F' = f has been established.
#[derive(Clone, Debug, PartialEq)]
pub enum Proof {
    /// `quod-check` differentiated the answer itself and proved it equal to the integrand.
    Proved,
    /// `quod-check` proved the derivative equal to the integrand, but this crate supplied the
    /// derivative, using the defining derivatives of the special or inverse functions involved.
    ProvedWithDefinitions,
    /// F' = f at this many sample points, to about nine digits. Evidence, not a proof.
    Checked { points: usize },
}
impl Proof {
    pub fn is_proof(&self) -> bool {
        !matches!(self, Proof::Checked { .. })
    }
}
pub type Env = Vec<(Expr, f64)>;

/// Sample points where f is real and finite (or merely finite if it is never real).
pub fn samples(f: &Expr, x: &Expr) -> Vec<Env> {
    let ps: Vec<Expr> = f.variables().into_iter().filter(|v| v != x).collect();
    let sets: Vec<Vec<f64>> = if ps.is_empty() {
        vec![vec![]]
    } else {
        // positive parameters first, then mixed signs
        const P: [f64; 7] = [1.37, 0.81, 2.13, 0.59, 1.71, 2.9, 0.43];
        vec![
            (0..ps.len()).map(|k| P[k % 7]).collect(),
            (0..ps.len()).map(|k| P[(k + 3) % 7] + 0.2).collect(),
            (0..ps.len()).map(|k| if k % 2 == 0 { -P[(k + 1) % 7] } else { P[(k + 2) % 7] }).collect(),
            (0..ps.len()).map(|k| if k % 2 == 1 { -P[(k + 4) % 7] } else { P[(k + 5) % 7] }).collect(),
            (0..ps.len()).map(|k| -P[(k + 2) % 7]).collect(),
        ]
    };
    const XS: [f64; 34] = [
        0.317, 0.713, -0.417, 1.379, -0.853, 2.213, 0.091, 3.417, -1.291, 0.531, 5.237, -2.337, 0.877, 1.713, -3.719, 7.391, 11.27, -0.177, 0.973,
        -5.831, 1.093, 2.791, 4.371, -0.619, 0.0231, 17.93, -9.417, 1.553, 0.411, 6.113, 23.71, 0.239, -1.817, 0.647,
    ];
    let (mut real, mut any) = (vec![], vec![]);
    for v in &sets {
        for x0 in XS {
            let mut env: Env = ps.iter().cloned().zip(v.iter().copied()).collect();
            env.push((x.clone(), x0));
            if let Some(w) = num::eval(f, &env).filter(|w| w.finite() && w.abs() < 1e12) {
                if w.is_real() {
                    real.push(env)
                } else {
                    any.push(env)
                }
            }
        }
    }
    if ps.is_empty() && real.len() < 12 {
        // real only on short intervals: look closer
        for k in 0..240 {
            let env = vec![(x.clone(), -3.9871 + 0.033_37 * k as f64)];
            if num::eval(f, &env).is_some_and(|w| w.finite() && w.is_real() && w.abs() < 1e12) {
                real.push(env);
            }
            if real.len() >= 30 {
                break;
            }
        }
    }
    if real.len() >= 4 { real } else { any }
}
/// Regions tried, in order, when F' = f only on part of the line.
fn regions(x: &Expr, f: &Expr) -> Vec<Expr> {
    let g = |a: &Expr, b: Expr| Expr::call("Greater", vec![a.clone(), b]);
    let l = |a: &Expr, b: Expr| Expr::call("Less", vec![a.clone(), b]);
    let mut v = vec![g(x, i(0)), l(x, i(0)), g(x, i(1)), l(x, i(1)), g(x, i(-1)), l(x, i(-1))];
    v.push(Expr::call("Less", vec![i(-1), x.clone(), i(1)]));
    f.any(&mut |t| {
        if matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot")) && t.contains(x) {
            for h in ["Sin", "Cos", "Tan"] {
                let u = crate::ops::f(h, &t.args()[0]);
                for e in [g(&u, i(0)), l(&u, i(0))] {
                    if !v.contains(&e) {
                        v.push(e);
                    }
                }
            }
        }
        false
    });
    v
}
fn holds(r: &Expr, env: &Env) -> bool {
    let a = r.args();
    let v: Vec<Option<f64>> = a.iter().map(|t| num::real(t, env)).collect();
    let up = r.head_name() == Some("Less");
    v.windows(2).all(|w| matches!((w[0], w[1]), (Some(p), Some(q)) if if up { p < q } else { p > q }))
}
fn close(a: C, b: C, scale: f64) -> bool {
    a.sub(b).abs() <= 1e-7 * (a.abs() + b.abs()) + 1e-9 * scale
}
/// Largest intermediate term, a guard against judging cancellation noise.
fn magnitude(e: &Expr, env: &Env) -> f64 {
    e.args_of("Plus").map_or(0.0, |a| a.iter().filter_map(|t| num::eval(t, env)).map(|v| v.abs()).fold(0.0, f64::max))
}
/// Numerical comparison of d = F' with f. Some((points, region)).
pub fn agree(d: &Expr, f: &Expr, x: &Expr, pts: &[Env]) -> Option<(usize, Option<Expr>)> {
    let mut res: Vec<(&Env, bool)> = vec![];
    for p in pts {
        let Some(b) = num::eval(f, p).filter(|v| v.finite()) else { continue };
        match num::eval(d, p) {
            Some(a) if a.finite() => {
                let big = magnitude(d, p);
                if big > 1e8 * (1.0 + b.abs()) {
                    continue; // hopeless cancellation says nothing either way
                }
                res.push((p, close(a, b, big)))
            }
            _ => {}
        }
    }
    let good = res.iter().filter(|r| r.1).count();
    if good == res.len() {
        return if good >= 6 { Some((good, None)) } else { None };
    }
    if good < 6 {
        return None;
    }
    let mut rs = regions(x, f);
    // conditions on the sign of a parameter are possible too
    for v in f.variables().into_iter().filter(|v| v != x) {
        rs.push(Expr::call("Greater", vec![v.clone(), i(0)]));
        rs.push(Expr::call("Less", vec![v, i(0)]));
    }
    rs.into_iter().find(|r| res.iter().all(|(p, ok)| holds(r, p) == *ok)).map(|r| (good, Some(r)))
}
/// Check a claimed antiderivative. None means it must not be shown.
pub fn check(big: &Expr, x: &Expr, f: &Expr, f_checker: &Expr, pts: &[Env]) -> Option<(Proof, Option<Expr>)> {
    let d = diff(big, x)?;
    let numeric = agree(&d, f, x, pts);
    if let Some((_, Some(_))) | None = numeric {
        // A disagreement anywhere rules out a proof, so do not spend time on one.
        return numeric.map(|(points, r)| (Proof::Checked { points }, r));
    }
    // The checker has no budget of its own; nested radicals are what makes it slow.
    if crate::clutter(big) + f.leaves() < 420 {
        let special = has(big, SPECIAL) || has(big, &["RootSum"]);
        if !special && quod_check::prove_derivative(big, x, f_checker) {
            return Some((Proof::Proved, None));
        }
        if quod_check::prove_equal(&d, f) {
            return Some((Proof::ProvedWithDefinitions, None));
        }
    }
    numeric.map(|(points, r)| (Proof::Checked { points }, r))
}
/// Finite jumps of F inside intervals where f is continuous, found by sampling.
pub fn jumps(big: &Expr, x: &Expr, f: &Expr, env: &Env) -> Vec<f64> {
    let at = |e: &Expr, v: f64| {
        let mut p = env.clone();
        match p.iter_mut().find(|t| t.0 == *x) {
            Some(t) => t.1 = v,
            None => p.push((x.clone(), v)),
        }
        num::eval(e, &p).filter(|w| w.finite())
    };
    let real = |v: &C| v.is_real();
    let mut out: Vec<f64> = vec![];
    let n = 700;
    let h = 14.0 / n as f64;
    let mut last: Option<(f64, C)> = None;
    for k in 0..=n {
        let v = -7.0 + 0.00137 + h * k as f64;
        let cur = at(big, v);
        if let (Some((u, a)), Some(b)) = (last, cur) {
            let (fa, fb, fm) = (at(f, u), at(f, v), at(f, (u + v) / 2.0));
            if let (Some(p), Some(q), Some(r)) = (fa, fb, fm) {
                let m = p.abs().max(q.abs()).max(r.abs());
                let step = b.sub(a);
                if real(&p) && real(&q) && real(&r) && m < 1e3 && step.abs() > 0.2 + 6.0 * m * h {
                    // bisect to confirm that the step does not shrink
                    let (mut l, mut a2, mut r2, mut b2) = (u, a, v, b);
                    let mut ok = true;
                    for _ in 0..30 {
                        let mid = (l + r2) / 2.0;
                        let Some(w) = at(big, mid) else { ok = false; break };
                        if w.sub(a2).abs() > b2.sub(w).abs() { (r2, b2) = (mid, w) } else { (l, a2) = (mid, w) }
                    }
                    // rounding noise shows on each side of the step as well
                    let wobble = |s: f64| match (at(big, l + s), at(big, l + 2.0 * s)) {
                        (Some(p), Some(q)) => p.sub(q).abs(),
                        _ => 0.0,
                    };
                    let noise = wobble(1e-5).max(wobble(-1e-5));
                    if ok && b2.sub(a2).abs() > 20.0 * noise && b2.sub(a2).abs() > 0.1 && at(f, (l + r2) / 2.0).is_some_and(|w| w.abs() < 1e4) {
                        out.push((l + r2) / 2.0);
                    }
                }
            }
        }
        last = cur.map(|c| (v, c));
        if out.len() >= 6 {
            break;
        }
    }
    out
}
