//! Local minimisation: Nelder-Mead, BFGS with bounds, Levenberg-Marquardt, and a multi-start
//! search. (Nocedal & Wright, Numerical Optimization; Gao & Han 2012 for the simplex
//! coefficients.) None of these can prove that a minimum is global, and the results say so;
//! [`crate::global`] can.
use crate::cert::{self, BallMat};
use crate::dense::*;
use crate::iv::Iv;
use crate::prog::Program;
use crate::roots::{certify_with, Certified};
use crate::{bad, no, Kind, Status, R};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Lower points may exist elsewhere.
    Local,
    /// Best of many starting points; likely but not proven to be the lowest.
    BestFound,
    /// Proven lowest.
    Global,
}
#[derive(Clone, Debug)]
pub struct Min {
    pub x: Vec<f64>,
    pub value: f64,
    pub iterations: usize,
    pub scope: Scope,
    pub status: Status,
}
type Fun<'a> = &'a dyn Fn(&[f64]) -> f64;
type FunGrad<'a> = &'a dyn Fn(&[f64]) -> (f64, Vec<f64>);

/// Bounds for each variable; use infinities for "none".
pub type Bounds<'a> = &'a [(f64, f64)];
fn check_bounds(n: usize, b: Bounds) -> R<()> {
    if !b.is_empty() && b.len() != n {
        return bad(format!("There are {} ranges for {n} variables.", b.len()));
    }
    if b.iter().any(|(l, h)| !(l <= h)) {
        return bad("A range has its lower end above its upper end.");
    }
    Ok(())
}
fn clip(x: &mut [f64], b: Bounds) {
    x.iter_mut().zip(b).for_each(|(x, (l, h))| *x = x.max(*l).min(*h));
}
fn unbounded<T>() -> R<T> {
    no(Kind::NoAnswer, "The function keeps falling without limit, so it has no minimum here.")
}
fn runaway<T>() -> R<T> {
    no(Kind::NoAnswer, "The search ran off towards infinity while the function kept falling, so no minimum was found that way.")
}

/// Derivative-free simplex search; copes with noise and corners in a few dimensions.
pub fn nelder_mead(f: Fun, x0: &[f64], b: Bounds, max_evals: usize) -> R<Min> {
    crate::finite(x0, "The starting point")?;
    let n = x0.len();
    check_bounds(n, b)?;
    if n == 0 {
        return bad("There is no variable to change.");
    }
    let val = |x: &[f64]| {
        let v = f(x);
        if v.is_nan() { f64::INFINITY } else { v }
    };
    let mut start = x0.to_vec();
    clip(&mut start, b);
    let f0 = val(&start);
    if f0 == f64::INFINITY {
        return no(Kind::Undefined, "The function has no value at the starting point.");
    }
    // Dimension-dependent coefficients keep the simplex from collapsing.
    let d = n as f64;
    let (al, be, ga, de) = (1.0, 1.0 + 2.0 / d.max(2.0), 0.75 - 0.5 / d.max(2.0), 1.0 - 1.0 / d.max(2.0));
    let (mut best, mut evals) = ((f0, start), 1);
    let mut size = 0.1;
    // Restarting from the best point guards against a degenerate simplex.
    for round in 0..8 {
        let before = best.0;
        let mut s: Vec<(f64, Vec<f64>)> = vec![best.clone()];
        for i in 0..n {
            let mut x = best.1.clone();
            let d = if x[i] != 0.0 { size * x[i].abs().max(1e-3) } else { size };
            x[i] += d;
            clip(&mut x, b);
            if x[i] == best.1[i] {
                x[i] -= d;
                clip(&mut x, b);
            }
            s.push((val(&x), x));
            evals += 1;
        }
        while evals < max_evals {
            crate::go_on()?;
            s.sort_by(|a, b| a.0.total_cmp(&b.0));
            if s[0].0 == f64::NEG_INFINITY || s[0].0 < -1e300 {
                return unbounded();
            }
            let spread = (0..n).map(|j| s.iter().map(|p| (p.1[j] - s[0].1[j]).abs()).fold(0.0, f64::max) / (1e-8 + s[0].1[j].abs())).fold(0.0, f64::max);
            if spread < 1e-12 || (s[n].0 - s[0].0).abs() <= 1e-16 * s[0].0.abs() && spread < 1e-6 {
                break;
            }
            let c: Vec<f64> = (0..n).map(|j| s[..n].iter().map(|p| p.1[j]).sum::<f64>() / d).collect();
            let worst = s[n].clone();
            let mut at = |t: f64| {
                let mut x: Vec<f64> = c.iter().zip(&worst.1).map(|(c, w)| c + t * (c - w)).collect();
                clip(&mut x, b);
                evals += 1;
                (val(&x), x)
            };
            let r = at(al);
            let new = if r.0 < s[0].0 {
                let e = at(be);
                Some(if e.0 < r.0 { e } else { r })
            } else if r.0 < s[n - 1].0 {
                Some(r)
            } else {
                let k = if r.0 < worst.0 { at(ga) } else { at(-ga) };
                (k.0 < worst.0.min(r.0)).then_some(k)
            };
            match new {
                Some(p) => s[n] = p,
                None => {
                    let b0 = s[0].1.clone();
                    for p in &mut s[1..] {
                        p.1.iter_mut().zip(&b0).for_each(|(x, b)| *x = b + de * (*x - b));
                        p.0 = val(&p.1);
                    }
                    evals += n;
                }
            }
        }
        s.sort_by(|a, b| a.0.total_cmp(&b.0));
        best = s.swap_remove(0);
        if evals >= max_evals {
            return no(Kind::NotConverged, format!("The simplex search did not settle within {max_evals} evaluations; the best value so far was {} .", best.0));
        }
        if round > 0 && before - best.0 <= 1e-14 * best.0.abs().max(1e-14) {
            break;
        }
        size = 0.02;
    }
    Ok(Min { x: best.1, value: best.0, iterations: evals, scope: Scope::Local, status: Status::estimate("The search shrank onto a low point without using slopes; it may be only a local minimum.") })
}

/// BFGS with simple bounds: variables pressed against a bound are held there, the rest move
/// along quasi-Newton directions with an Armijo-Wolfe line search.
pub fn bfgs(fg: FunGrad, x0: &[f64], b: Bounds, max_iter: usize) -> R<Min> {
    crate::finite(x0, "The starting point")?;
    let n = x0.len();
    check_bounds(n, b)?;
    if n == 0 {
        return bad("There is no variable to change.");
    }
    let mut x = x0.to_vec();
    clip(&mut x, b);
    let (mut f, mut g) = fg(&x);
    if !f.is_finite() || !g.iter().all(|v| v.is_finite()) {
        return no(Kind::Undefined, "The function or its slope has no value at the starting point.");
    }
    let mut h = Mat::eye(n);
    let mut fresh = true;
    let held = |x: &[f64], g: &[f64]| -> Vec<bool> {
        (0..n).map(|i| !b.is_empty() && ((x[i] <= b[i].0 && g[i] > 0.0) || (x[i] >= b[i].1 && g[i] < 0.0))).collect()
    };
    let mut fix = held(&x, &g);
    let mut small = 0;
    for it in 0..max_iter {
        crate::go_on()?;
        let free = |g: &[f64], fix: &[bool]| -> Vec<f64> { g.iter().zip(fix).map(|(g, f)| if *f { 0.0 } else { *g }).collect() };
        let gf = free(&g, &fix);
        let gn = gf.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let sx = x.iter().fold(1.0f64, |m, v| m.max(v.abs()));
        let done = |x: Vec<f64>, f: f64, it: usize| {
            Ok(Min { x, value: f, iterations: it, scope: Scope::Local, status: Status::estimate(format!("The slope has shrunk to {gn:.0e}; this is probably a local minimum, but it was not proved.")) })
        };
        if gn * sx <= 1e-14 * f.abs().max(1e-6) || small >= 3 {
            return done(x, f, it);
        }
        let mut d: Vec<f64> = h.mul_vec(&gf).iter().zip(&fix).map(|(v, f)| if *f { 0.0 } else { -v }).collect();
        let mut slope = dot(&d, &gf);
        if !(slope < 0.0) {
            h = Mat::eye(n);
            fresh = true;
            d = gf.iter().map(|v| -v).collect();
            slope = -dot(&gf, &gf);
        }
        // Line search by bracketing: Armijo above, curvature below.
        let (mut lo, mut hi) = (0.0, f64::INFINITY);
        let mut a = if fresh { (1.0 / norm(&d)).min(1.0) } else { 1.0 };
        let mut got = None;
        for _ in 0..80 {
            let mut y: Vec<f64> = x.iter().zip(&d).map(|(x, d)| x + a * d).collect();
            clip(&mut y, b);
            let (fy, gy) = fg(&y);
            let ok = fy.is_finite() && gy.iter().all(|v| v.is_finite());
            if fy == f64::NEG_INFINITY || fy < -1e300 {
                return unbounded();
            }
            let gain = if b.is_empty() { a * slope } else { dot(&gf, &y.iter().zip(&x).map(|(a, b)| a - b).collect::<Vec<_>>()) };
            // Near the bottom, differences of f are pure rounding noise.
            let noise = 4.0 * f64::EPSILON * f.abs();
            if !ok || fy > f + 1e-4 * gain + noise {
                hi = a;
            } else {
                let more = dot(&gy, &d) < 0.9 * slope && hi > 1e300;
                let more = more || (dot(&gy, &d) < 0.9 * slope && a < 0.99 * hi);
                got = Some((y, fy, gy));
                if !more || a > 1e12 {
                    break;
                }
                lo = a;
            }
            a = if hi.is_finite() { 0.5 * (lo + hi) } else { 2.0 * a };
            if hi - lo <= 1e-14 * hi {
                break;
            }
        }
        let Some((y, fy, gy)) = got else {
            if !fresh {
                h = Mat::eye(n);
                fresh = true;
                continue;
            }
            if gn <= 1e-5 * (1.0 + f.abs()) {
                return done(x, f, it);
            }
            return no(Kind::NotConverged, "No downhill step could be found although the slope is not zero; the function may have a corner or a jump there.");
        };
        if y.iter().any(|v| v.abs() > 1e100) {
            return if fy < -1e90 { unbounded() } else { runaway() };
        }
        let s: Vec<f64> = y.iter().zip(&x).map(|(a, b)| a - b).collect();
        let q: Vec<f64> = gy.iter().zip(&g).map(|(a, b)| a - b).collect();
        let fall = f - fy;
        let move_ = s.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        small = if fall <= 1e-15 * f.abs().max(1e-300) && move_ <= 1e-9 * sx { small + 1 } else { 0 };
        (x, f, g) = (y, fy, gy);
        let nf = held(&x, &g);
        if nf != fix {
            h = Mat::eye(n);
            fresh = true;
            fix = nf;
            continue;
        }
        let sq = dot(&s, &q);
        if sq > 1e-12 * norm(&s) * norm(&q) {
            if fresh {
                h = Mat::eye(n).scale(sq / dot(&q, &q));
                fresh = false;
            }
            let hq = h.mul_vec(&q);
            let c = (1.0 + dot(&q, &hq) / sq) / sq;
            for i in 0..n {
                for j in 0..n {
                    h[(i, j)] += c * s[i] * s[j] - (hq[i] * s[j] + s[i] * hq[j]) / sq;
                }
            }
        }
    }
    no(Kind::NotConverged, format!("The minimiser did not settle within {max_iter} steps; the lowest value so far was {f}."))
}

/// Least-squares fit by Levenberg-Marquardt: minimise sum r_i(p)^2.
#[derive(Clone, Debug)]
pub struct Fit {
    pub params: Vec<f64>,
    /// Standard error of each parameter (None when there are no spare data points or the
    /// parameters are not determined by the data).
    pub std_errors: Option<Vec<f64>>,
    pub sum_sq: f64,
    pub iterations: usize,
    pub status: Status,
}
pub fn levenberg_marquardt(rj: &dyn Fn(&[f64]) -> (Vec<f64>, Mat), p0: &[f64], max_iter: usize) -> R<Fit> {
    crate::finite(p0, "The starting parameters")?;
    let n = p0.len();
    let mut p = p0.to_vec();
    let (mut r, mut j) = rj(&p);
    let m = r.len();
    if n == 0 || m < n {
        return bad(format!("There are {n} parameters but only {m} data points, so the fit is not determined."));
    }
    let ss = |r: &[f64]| r.iter().map(|x| x * x).sum::<f64>();
    if !ss(&r).is_finite() {
        return no(Kind::Undefined, "The model has no value at the starting parameters, or one too large to square.");
    }
    let (mut s, mut mu, mut up) = (ss(&r), 1e-3f64, 2.0);
    for it in 0..max_iter {
        crate::go_on()?;
        if !j.data().iter().all(|v| v.is_finite()) {
            return no(Kind::Undefined, "The slope of the model is undefined on the way to the best fit.");
        }
        let col: Vec<f64> = (0..n).map(|k| norm(&j.col(k))).collect();
        let g: Vec<f64> = (0..n).map(|k| (0..m).map(|i| j[(i, k)] * r[i]).sum()).collect();
        // Cosine of the angle between residual and model directions: zero at a stationary fit.
        let cos = (0..n).map(|k| if col[k] > 0.0 && s > 0.0 { g[k].abs() / col[k] / s.sqrt() } else { 0.0 }).fold(0.0, f64::max);
        let mut finished = s == 0.0 || cos < 1e-13;
        while !finished {
            // Augmented system avoids squaring the condition number.
            let d: Vec<f64> = col.iter().map(|c| (mu.sqrt() * c).max(1e-300)).collect();
            let a = Mat::from_fn(m + n, n, |i, k| if i < m { j[(i, k)] } else if i - m == k { d[k] } else { 0.0 });
            let b: Vec<f64> = (0..m + n).map(|i| if i < m { -r[i] } else { 0.0 }).collect();
            let h = a.least_squares(&b)?.x;
            let q: Vec<f64> = p.iter().zip(&h).map(|(a, b)| a + b).collect();
            let rel = h.iter().zip(&p).map(|(h, p)| h.abs() / (p.abs() + 1e-12)).fold(0.0, f64::max);
            let (r2, j2) = rj(&q);
            let s2 = ss(&r2);
            if s2.is_finite() && s2 <= s {
                let lin: Vec<f64> = j.mul_vec(&h).iter().zip(&r).map(|(a, b)| a + b).collect();
                let rho = (s - s2) / (s - ss(&lin)).max(f64::MIN_POSITIVE);
                mu = (mu * (1.0 - (2.0 * rho - 1.0).powi(3)).max(1.0 / 3.0)).max(1e-20);
                up = 2.0;
                let flat = s - s2 <= 1e-16 * s && rel < 1e-8;
                (p, r, j, s) = (q, r2, j2, s2);
                finished = flat || rel < 1e-15;
                break;
            }
            mu *= up;
            up *= 2.0;
            if rel < 1e-15 || mu > 1e200 {
                finished = true;
            }
        }
        if finished {
            // Undamped steps squeeze out the last digits.
            for _ in 0..3 {
                let neg: Vec<f64> = r.iter().map(|v| -v).collect();
                let Ok(d) = j.least_squares(&neg) else { break };
                let q: Vec<f64> = p.iter().zip(&d.x).map(|(a, b)| a + b).collect();
                let (r2, j2) = rj(&q);
                let s2 = ss(&r2);
                if d.rank < n || q == p || !(s2 <= s * (1.0 + 1e-14)) || !j2.data().iter().all(|v| v.is_finite()) {
                    break;
                }
                (p, r, j, s) = (q, r2, j2, s2);
            }
            // Covariance sigma^2 (J^T J)^-1 from the triangular factor.
            let qr = j.qr(true)?;
            let det = qr.rank() == n;
            let std_errors = if m > n && det {
                let ri = qr.r().inverse().ok();
                ri.map(|ri| {
                    let v = s / (m - n) as f64;
                    let mut e = vec![0.0; n];
                    (0..n).for_each(|k| e[qr.perm[k]] = (v * dot(ri.row(k), ri.row(k))).sqrt());
                    e
                })
            } else {
                None
            };
            let why = if det { "Best fit near the starting values; other starting values might lead to a different fit." } else { "The data do not determine all parameters: different values fit equally well." };
            return Ok(Fit { params: p, std_errors, sum_sq: s, iterations: it, status: Status::estimate(why) });
        }
    }
    no(Kind::NotConverged, "The fit did not settle within the allowed number of steps; try other starting values.")
}

/// Points of the Halton sequence (deterministic, evenly spread).
fn halton(mut i: usize, base: usize) -> f64 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= base as f64;
        r += f * (i % base) as f64;
        i /= base;
    }
    r
}
/// Run a local search from many evenly spread points of a finite box and keep the best.
pub fn multi_start(fg: FunGrad, b: Bounds, starts: usize) -> R<Min> {
    let n = b.len();
    check_bounds(n, b)?;
    if n == 0 || n > 25 || b.iter().any(|(l, h)| !(l.is_finite() && h.is_finite())) {
        return bad("The search needs a finite range for each of 1 to 25 variables.");
    }
    const P: [usize; 25] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97];
    // Sample widely, then polish the most promising points.
    let mut pts: Vec<(f64, Vec<f64>)> = (1..=starts.max(1) * 20)
        .map(|i| {
            let x: Vec<f64> = (0..n).map(|k| b[k].0 + (b[k].1 - b[k].0) * halton(i, P[k])).collect();
            (fg(&x).0, x)
        })
        .filter(|p| p.0.is_finite())
        .collect();
    if pts.is_empty() {
        return no(Kind::Undefined, "The function has no value at any of the sampled points.");
    }
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best: Option<Min> = None;
    let (mut runs, mut same) = (0, 0);
    // Half from the lowest samples, half spread over the rest.
    let k = starts.max(1).min(pts.len());
    let pick: Vec<usize> = (0..k).map(|i| if i % 2 == 0 { i / 2 } else { i * (pts.len() - 1) / k.max(1) }).collect();
    for i in pick {
        let p = &pts[i];
        let m = match bfgs(fg, &p.1, b, 500) {
            Ok(m) => m,
            Err(_) => match nelder_mead(&|x| fg(x).0, &p.1, b, 4000 * n) {
                Ok(m) => m,
                Err(_) => Min { x: p.1.clone(), value: p.0, iterations: 0, scope: Scope::Local, status: Status::estimate("") },
            },
        };
        runs += 1;
        match &best {
            Some(o) if m.value >= o.value - 1e-9 * (1.0 + o.value.abs()) => {
                same += (m.value <= o.value + 1e-9 * (1.0 + o.value.abs())) as usize;
                if m.value < o.value {
                    best = Some(m);
                }
            }
            _ => {
                same = 1;
                best = Some(m);
            }
        }
    }
    let mut m = best.unwrap();
    m.scope = Scope::BestFound;
    m.status = Status::estimate(format!("Best of {runs} searches from different places ({same} of them ended this low). That is good evidence, not proof, that it is the lowest."));
    Ok(m)
}

/// What the second derivatives say about a point where the slope vanishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nature {
    Minimum,
    Maximum,
    Saddle,
    /// The second derivatives do not settle it.
    Unclear,
}
#[derive(Clone, Debug)]
pub struct Critical {
    /// The exact critical point lies in this box and is the only one near it.
    pub at: Certified,
    pub value: Iv,
    pub nature: Nature,
    pub status: Status,
}
/// Prove that a critical point exists next to x and classify it by the enclosed Hessian.
pub fn certify_critical(p: &Program, x: &[f64]) -> R<Critical> {
    p.differentiable()?;
    if p.n_vars() != x.len() || p.n_outputs() != 1 {
        return bad("This needs one function and one value for each of its variables.");
    }
    crate::finite(x, "The point")?;
    let fj = |x: &[Iv]| (p.grad_iv(x).1, p.hessian_iv(x));
    let Some(at) = certify_with(&fj, x) else {
        return no(Kind::NotConverged, "No proof was possible: the slope may not vanish here, or the function is flat or has a corner.");
    };
    let n = x.len();
    let h = p.hessian_iv(&at.x);
    let sym: Vec<Iv> = (0..n * n).map(|k| h[k / n][k % n].hull(&h[k % n][k / n])).collect();
    let e = cert::eig_sym(&BallMat::from_iv(n, n, &sym)?)?;
    let (pos, neg) = (e.values.iter().filter(|v| v.lo() > 0.0).count(), e.values.iter().filter(|v| v.hi() < 0.0).count());
    let nature = if pos == n {
        Nature::Minimum
    } else if neg == n {
        Nature::Maximum
    } else if pos > 0 && neg > 0 {
        Nature::Saddle
    } else {
        Nature::Unclear
    };
    let value = p.eval_iv(&at.x)[0];
    let why = match nature {
        Nature::Minimum => "Proved: the slope is zero at exactly one point in this box and the function curves upward in every direction, so it is a local minimum.",
        Nature::Maximum => "Proved: the slope is zero at exactly one point in this box and the function curves downward in every direction, so it is a local maximum.",
        Nature::Saddle => "Proved: the slope is zero here, but the function rises in some directions and falls in others, so it is a saddle point.",
        Nature::Unclear => "Proved: the slope is zero at exactly one point in this box; its type could not be settled.",
    };
    Ok(Critical { at, value, nature, status: Status::enclosed(why) })
}
