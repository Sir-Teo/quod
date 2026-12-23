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

/// Quantities whose sign may switch the formula: arguments of Abs, Log and roots. Periodic
/// ones are left out, since the ordinary sample points see all their signs.
fn switches(f: &Expr, x: &Expr) -> Vec<Expr> {
    let mut v: Vec<Expr> = vec![];
    f.any(&mut |t| {
        let b = match t.args_of("Power") {
            Some([b, k]) if k.as_rat().is_none_or(|k| !k.is_int()) => b,
            _ => match (t.head_name(), t.args()) {
                (Some("Abs" | "Sign" | "Log"), [b]) => b,
                _ => return false,
            },
        };
        for u in b.args_of("Times").map_or(vec![b.clone()], |a| a.to_vec()) {
            let u = u.base_exp().0;
            if u.contains(x) && !has(&u, &["Sin", "Cos", "Tan", "Cot", "Sec", "Csc"]) && v.len() < 8 && !v.contains(&u) {
                v.push(u);
            }
        }
        false
    });
    v
}
fn put(env: &Env, x: &Expr, v: f64) -> Env {
    env.iter().filter(|p| p.0 != *x).cloned().chain([(x.clone(), v)]).collect()
}
/// Zeros of b, simple or double, on a grid that reaches from 0.01 to 10^300 on both sides,
/// fine up to 10^6.
fn thresholds(b: &Expr, x: &Expr, env: &Env) -> Vec<f64> {
    let at = |v: f64| num::real(b, &put(env, x, v)).map(f64::abs);
    let step = |k: i32| if k <= 70 { 0.01 * 1.3f64.powi(k) } else { 1e6 * 1e3f64.powi(k - 70) };
    let grid: Vec<f64> = (0..=168).rev().map(|k| -step(k)).chain([0.0]).chain((0..=168).map(step)).collect();
    let val: Vec<Option<f64>> = grid.iter().map(|&v| at(v)).collect();
    let mut out = vec![];
    for k in 1..grid.len() - 1 {
        let Some(m) = val[k] else { continue };
        if val[k - 1].is_some_and(|v| v < m) || val[k + 1].is_some_and(|v| v < m) {
            continue;
        }
        // |b| has a local minimum here: is it zero?
        let (mut l, mut r) = (grid[k - 1], grid[k + 1]);
        for _ in 0..90 {
            let (p, q) = (l + (r - l) / 3.0, r - (r - l) / 3.0);
            match (at(p), at(q)) {
                (Some(u), Some(v)) if u <= v => r = q,
                (Some(_), Some(_)) | (None, _) => l = p,
                (_, None) => r = q,
            }
        }
        let t = (l + r) / 2.0;
        let around = [val[k - 1], val[k + 1]].iter().flatten().fold(m, |a, b| a.max(*b));
        if at(t).is_none_or(|v| v <= 1e-7 * (around + 1e-300)) && out.len() < 8 {
            out.push(t);
        }
    }
    out
}
/// Sample points, first those where f is real and finite, then those where it is complex. If f
/// is (almost) never real, all are in the first list. Every interval between the zeros of
/// `switches` gets points of its own, so that a formula valid only on one side is noticed.
pub fn samples(f: &Expr, x: &Expr) -> (Vec<Env>, Vec<Env>) {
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
    let bs = switches(f, x);
    // values are kept moderate unless the integrand is huge everywhere
    let top = if XS.iter().filter(|v| num::eval(f, &put(&ps.iter().cloned().zip(sets[0].iter().copied()).collect(), x, **v)).is_some_and(|w| w.abs() < 1e12)).count() < 4 { 1e200 } else { 1e12 };
    let (mut real, mut any) = (vec![], vec![]);
    let mut take = |env: Env, top: f64| {
        let Some(w) = num::eval(f, &env).filter(|w| w.finite() && w.abs() < top) else { return };
        if w.is_real() { real.push(env) } else { any.push(env) }
    };
    for v in &sets {
        let env: Env = ps.iter().cloned().zip(v.iter().copied()).collect();
        for x0 in XS {
            take(put(&env, x, x0), top);
        }
        let mut ts: Vec<f64> = bs.iter().flat_map(|b| thresholds(b, x, &env)).collect();
        ts.sort_by(f64::total_cmp);
        ts.dedup_by(|a, b| (*a - *b).abs() <= 1e-9 * (1.0 + b.abs()));
        ts.truncate(24);
        for (k, &t) in ts.iter().enumerate() {
            let lo = if k == 0 { t - 1.3 - 0.37 * t.abs() } else { ts[k - 1] };
            let hi = ts.get(k + 1).copied().unwrap_or(t + 1.3 + 0.37 * t.abs());
            for s in [0.13, 0.57] {
                take(put(&env, x, t - s * (t - lo)), 1e200);
                take(put(&env, x, t + s * (hi - t)), 1e200);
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
    if real.len() >= 4 { (real, any) } else { (any, vec![]) }
}
/// Regions tried, in order, when F' = f only on part of the line.
fn regions(x: &Expr, f: &Expr, env: &Env) -> Vec<Expr> {
    let g = |a: &Expr, b: Expr| Expr::call("Greater", vec![a.clone(), b]);
    let l = |a: &Expr, b: Expr| Expr::call("Less", vec![a.clone(), b]);
    let mut v = vec![g(x, i(0)), l(x, i(0)), g(x, i(1)), l(x, i(1)), g(x, i(-1)), l(x, i(-1))];
    v.push(Expr::call("Less", vec![i(-1), x.clone(), i(1)]));
    let bs = switches(f, x);
    let single = f.variables().len() == 1;
    for b in &bs {
        // zeros that are simple fractions can be named
        let mut last: Option<Expr> = None;
        for t in thresholds(b, x, env).into_iter().filter(|_| single) {
            // as it stands or rounded to six digits
            let short = 10f64.powf(t.abs().max(1e-300).log10().floor() - 5.0);
            let names = [t, (t / short).round() * short].into_iter().flat_map(|t| (1..=12).map(move |d| q((t * d as f64).round() as i64, d)));
            let Some(r) = names.filter(|r| (r.as_rat().unwrap().to_f64() - t).abs() < 1e-5 * (1.0 + t.abs())).find(|r| canon(&subst(b, x, r)).is_int(0)) else { continue };
            v.push(g(x, r.clone()));
            v.push(l(x, r.clone()));
            if let Some(p) = last.replace(r.clone()) {
                v.push(Expr::call("Less", vec![p, x.clone(), r]));
            }
        }
    }
    for b in bs.into_iter().filter(|b| b != x) {
        v.push(g(&b, i(0)));
        v.push(l(&b, i(0)));
    }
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
/// Does d = f at this point? None if rounding errors hide it.
fn same(d: &Expr, f: &Expr, p: &Env) -> Option<bool> {
    let (b, eb) = num::eval_err(f, p).filter(|v| v.0.finite())?;
    let (a, ea) = num::eval_err(d, p).filter(|v| v.0.finite())?;
    let (size, err) = (a.abs() + b.abs(), 50.0 * (ea + eb));
    let ok = a.sub(b).abs() <= 1e-9 * size + err;
    // agreement within a large rounding error says nothing
    if ok && err > 1e-5 * size && err > 1e-12 { None } else { Some(ok) }
}
/// Points that all agree say nothing about an interval between zeros of `switches` where none
/// of them lies. Ok(region) names the part that was seen, Err: it has no short name.
fn seen_part(d: &Expr, f: &Expr, x: &Expr, pts: &[Env]) -> Result<Option<Expr>, ()> {
    if f.variables().len() != 1 {
        return Ok(None);
    }
    let env = vec![];
    let seen: Vec<&Env> = pts.iter().filter(|p| same(d, f, p) == Some(true)).collect();
    let mut ts: Vec<f64> = switches(f, x).iter().flat_map(|b| thresholds(b, x, &env)).collect();
    ts.sort_by(f64::total_cmp);
    ts.dedup_by(|a, b| (*a - *b).abs() <= 1e-6 * (1e-6 + b.abs()));
    let mut unseen: Vec<Env> = vec![];
    for k in 0..=ts.len() {
        let l = if k == 0 { f64::NEG_INFINITY } else { ts[k - 1] };
        let r = ts.get(k).copied().unwrap_or(f64::INFINITY);
        if seen.iter().any(|p| l < p[0].1 && p[0].1 < r) {
            continue;
        }
        let m = if l.is_finite() && r.is_finite() { (l + r) / 2.0 } else if l.is_finite() { l + l.abs() + 1.0 } else if r.is_finite() { r - r.abs() - 1.0 } else { 0.0 };
        let p = put(&env, x, m);
        // complex values were looked at by `agree`
        if num::eval(f, &p).is_none_or(|v| !v.finite() || v.is_real()) {
            unseen.push(p);
        }
    }
    if unseen.is_empty() {
        return Ok(None);
    }
    regions(x, f, &env).into_iter().find(|r| seen.iter().all(|p| holds(r, p)) && unseen.iter().all(|p| !holds(r, p))).map(Some).ok_or(())
}
/// What the points say about d = f.
enum Seen {
    /// This many points agree, on this region if not everywhere.
    Agree(usize, Option<Expr>),
    Differ,
    /// Rounding errors hide the answer at every point.
    Nothing,
}
/// Numerical comparison of d = F' with f at real points `pts` and at points `odd` where f is
/// complex. The points agree exactly when they lie in the region returned.
fn agree(d: &Expr, f: &Expr, x: &Expr, pts: &[Env], odd: &[Env]) -> Seen {
    let test = |p: &Env| same(d, f, p);
    let res: Vec<(&Env, bool)> = pts.iter().filter_map(|p| Some((p, test(p)?))).collect();
    // on a branch cut the comparison settles nothing, so do not claim it
    let odd: Vec<(&Env, bool)> = odd.iter().map(|p| (p, test(p) == Some(true))).collect();
    let good = res.iter().filter(|r| r.1).count();
    if good < 6 {
        return if good == res.len() { Seen::Nothing } else { Seen::Differ };
    }
    let whole = good == res.len();
    if whole && odd.iter().all(|r| r.1) {
        return Seen::Agree(good, None);
    }
    let mut rs = regions(x, f, res[0].0);
    // conditions on the sign of a parameter are possible too
    for v in f.variables().into_iter().filter(|v| v != x) {
        rs.push(Expr::call("Greater", vec![v.clone(), i(0)]));
        rs.push(Expr::call("Less", vec![v, i(0)]));
    }
    let fits = |r: &Expr| res.iter().all(|(p, ok)| holds(r, p) == *ok) && odd.iter().all(|(p, ok)| *ok || !holds(r, p));
    let region = rs.iter().find(|r| fits(r)).cloned();
    // where f is complex the branches may differ; that is a condition too
    let region = region.or_else(|| whole.then(|| Expr::call("Element", vec![f.clone(), s("Reals")])));
    region.map_or(Seen::Differ, |r| Seen::Agree(good, Some(r)))
}
/// Check a claimed antiderivative. None means it must not be shown.
pub fn check(big: &Expr, x: &Expr, f: &Expr, f_checker: &Expr, (pts, odd): (&[Env], &[Env])) -> Option<(Proof, Option<Expr>)> {
    let d = diff(big, x)?;
    if d.is_int(0) && quod_check::prove_zero(f_checker) {
        return Some((Proof::Proved, None));
    }
    let seen = agree(&d, f, x, pts, odd);
    // A disagreement where f is real rules out a proof, so do not spend time on one.
    // The checker has no budget of its own; nested radicals are what makes it slow.
    let real_ok = match &seen {
        Seen::Differ => return None,
        Seen::Agree(_, Some(_)) => matches!(agree(&d, f, x, pts, &[]), Seen::Agree(_, None)),
        _ => true,
    };
    if real_ok && crate::clutter(big) + f.leaves() < 420 {
        let special = has(big, SPECIAL) || has(big, &["RootSum"]);
        if !special && quod_check::prove_derivative(big, x, f_checker) {
            return Some((Proof::Proved, None));
        }
        if quod_check::prove_equal(&d, f) {
            return Some((Proof::ProvedWithDefinitions, None));
        }
    }
    match seen {
        Seen::Agree(points, None) => Some((Proof::Checked { points }, seen_part(&d, f, x, pts).ok()?)),
        Seen::Agree(points, region) => Some((Proof::Checked { points }, region)),
        _ => None,
    }
}
/// Finite jumps of F inside intervals where f is continuous, found by sampling between -7 and
/// 7 and at the zeros of arguments of roots, logarithms and absolute values.
/// Values of special functions are not known here, so for those the list is empty.
pub fn jumps(big: &Expr, x: &Expr, f: &Expr, env: &Env) -> Vec<f64> {
    if has(big, SPECIAL) || has(big, &["RootSum"]) {
        return vec![];
    }
    let at = |e: &Expr, v: f64| num::eval(e, &put(env, x, v)).filter(|w| w.finite());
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
                        // the formula may be undefined exactly at the jump
                        let Some(w) = at(big, mid).or_else(|| at(big, l + 0.4871 * (r2 - l))) else { ok = r2 - l < 1e-6; break };
                        if w.sub(a2).abs() > b2.sub(w).abs() { (r2, b2) = (mid, w) } else { (l, a2) = (mid, w) }
                    }
                    // compare a little off the step: right at it rounding errors blow up
                    let near = |v: f64| num::eval_err(big, &put(env, x, v));
                    let seen = |d: f64| -> Option<bool> {
                        let (p, q, p2, q2) = (near(l - d)?, near(r2 + d)?, near(l - 2.0 * d)?, near(r2 + 2.0 * d)?);
                        let gap = q.0.sub(p.0).abs();
                        let noise = p.0.sub(p2.0).abs().max(q.0.sub(q2.0).abs());
                        (100.0 * (p.1 + q.1) < 0.5 * gap.max(0.1)).then_some(gap > 0.1 && gap > 10.0 * noise)
                    };
                    let steps = [1e-5, 1e-4, 1e-3].into_iter().find_map(seen) == Some(true);
                    if ok && steps && at(f, (l + r2) / 2.0).is_none_or(|w| w.abs() < 1e4) {
                        out.push((l + r2) / 2.0);
                    }
                }
            }
        }
        last = cur.map(|c| (v, c));
        if out.len() >= 40 {
            break;
        }
    }
    let mut far: Vec<f64> = switches(f, x).iter().chain(&switches(big, x)).flat_map(|b| thresholds(b, x, env)).filter(|t| out.iter().all(|o| (o - t).abs() > 1e-4 * (1.0 + t.abs()))).collect();
    far.sort_by(f64::total_cmp);
    far.dedup_by(|a, b| (*a - *b).abs() <= 1e-6 * b.abs());
    for t in far {
        // the step at two distances, and the largest change that f explains
        let step = |h: f64| -> Option<(f64, f64)> {
            let v = |e: &Expr, s: f64| at(e, t + s * h).filter(real).map(|w| w.re);
            Some(((v(big, 1.0)? - v(big, -1.0)?).abs(), 2.0 * h * v(f, 1.0)?.abs().max(v(f, -1.0)?.abs())))
        };
        let h = 1e-4 * t.abs().max(1.0);
        if let (Some((s1, c1)), Some((s2, c2))) = (step(h), step(h / 30.0)) {
            if s1 > 0.01 + 3.0 * c1 && s2 > 0.7 * s1 && s2 > 3.0 * c2 {
                out.push(t);
            }
        }
    }
    out
}
