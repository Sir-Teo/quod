//! Proven bounds for the solution of y' = f(t, y): an interval Taylor method with mean-value
//! form and QR factors against the wrapping effect (Lohner 1987; Nedialkov, Jackson & Corliss
//! 1999). A Picard iteration first proves that the solution exists over the step and stays in
//! a box; the Taylor remainder is then bounded over that box.
use crate::cert::{self, BallMat};
use crate::dense::*;
use crate::iv::Iv;
use crate::prog::{Dual, Program, Scalar};
use crate::taylor::Series;
use crate::{bad, no, Kind, Status, R};

#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Taylor order.
    pub order: usize,
    /// Truncation error allowed per step, relative to the size of the solution.
    pub tol: f64,
    pub max_steps: usize,
    /// Give up once the bounds are wider than this, relative to 1 + |y|.
    pub max_width: f64,
}
impl Default for Options {
    fn default() -> Self {
        Options { order: 18, tol: 1e-15, max_steps: 5000, max_width: 0.1 }
    }
}
/// Bounds for every component at each requested time that could be reached.
#[derive(Clone, Debug)]
pub struct Tube {
    pub t: Vec<f64>,
    pub y: Vec<Vec<Iv>>,
    /// Did the proof reach the last requested time?
    pub complete: bool,
    pub steps: usize,
    pub status: Status,
}

/// Taylor coefficients of y with time as an extra, exactly known variable.
fn series<S: Scalar>(p: &Program, t: S, y: &[S], order: usize) -> Vec<Vec<S>> {
    let mut c: Vec<Vec<S>> = y.iter().map(|v| vec![*v]).collect();
    let mut s = Series::new(p);
    for k in 0..order {
        s.step(k, |i| if i > 0 { c[i - 1][k] } else { [t, S::num(1.0), S::num(0.0)][k.min(2)] });
        for (i, c) in c.iter_mut().enumerate() {
            c.push(s.out(i, k).div(S::num((k + 1) as f64)));
        }
    }
    c
}
fn usable(v: &Iv) -> bool {
    v.is_ok() && !v.is_empty() && v.is_bounded()
}
fn mat_vec(m: &[Vec<Iv>], v: &[Iv]) -> Vec<Iv> {
    m.iter().map(|r| r.iter().zip(v).fold(Iv::ZERO, |s, (a, b)| s.add(a.mul(*b)))).collect()
}

/// Enclose the solution of y' = f(t, y), y(t0) in `y0`, at the increasing (or decreasing) `times`.
///
/// `p` has the variables t, y1..yn in this order and n outputs.
pub fn enclose(p: &Program, t0: f64, y0: &[Iv], times: &[f64], o: &Options) -> R<Tube> {
    let n = y0.len();
    if p.n_vars() != n + 1 || p.n_outputs() != n || n == 0 {
        return bad("The number of equations, unknowns and starting values must match.");
    }
    if n > 12 {
        return no(Kind::Budget, "The verified solver handles at most 12 unknowns.");
    }
    if !(t0.is_finite() && times.iter().all(|t| t.is_finite())) || times.is_empty() || !y0.iter().all(usable) {
        return bad("The starting state and the times must be ordinary numbers.");
    }
    let dir = if times[0] >= t0 { 1.0 } else { -1.0 };
    if times.windows(2).any(|w| (w[1] - w[0]) * dir < 0.0) {
        return bad("The requested times must all go in one direction.");
    }
    let order = o.order.clamp(3, 40);
    let p = &p.lowered()?;
    let mut out = Tube { t: vec![], y: vec![], complete: false, steps: 0, status: Status::enclosed("") };
    let mut t = t0;
    let mut x: Vec<Iv> = y0.to_vec();
    let mut xm: Vec<f64> = x.iter().map(|v| v.mid()).collect();
    let mut c = Mat::eye(n);
    let mut r: Vec<Iv> = x.iter().zip(&xm).map(|(v, m)| v.sub(Iv::from(*m))).collect();
    let mut h = 0.0;
    let stop = |out: &mut Tube, t: f64, why: &str| {
        out.status = Status::enclosed(format!("The bounds are proved only up to t = {t}: {why}"));
    };
    for &goal in times {
        while t != goal {
            crate::go_on()?;
            out.steps += 1;
            if out.steps > o.max_steps {
                stop(&mut out, t, "the step limit was reached.");
                return finish(out);
            }
            let pt: Vec<Iv> = xm.iter().map(|m| Iv::from(*m)).collect();
            let cm = series(p, Iv::from(t), &pt, order - 1);
            if !cm.iter().flatten().all(usable) {
                stop(&mut out, t, "the equation is not smooth (or not defined) there.");
                return finish(out);
            }
            let size = x.iter().fold(0.0f64, |m, v| m.max(v.mag())).max(1e-3);
            if h == 0.0 {
                // Radius-of-convergence style first guess from the last two coefficients.
                let g = |k: usize| cm.iter().map(|c| c[k].mag()).fold(0.0, f64::max);
                let e = |k: usize| (o.tol * size / g(k).max(1e-300)).powf(1.0 / k as f64);
                h = e(order - 1).min(e(order - 2)).min((goal - t).abs());
            }
            // Find a step on which existence can be proved and the remainder is small.
            let mut tries = 0;
            let (tn, hh, rem) = loop {
                tries += 1;
                if tries > 60 || h < 1e-13 * (1.0 + t.abs()) {
                    stop(&mut out, t, "no further step could be proved safe; the solution may blow up nearby or the equation is too stiff.");
                    return finish(out);
                }
                let mut tn = t + dir * h;
                if (tn - goal) * dir >= -1e-3 * h {
                    tn = goal;
                }
                let hh = Iv::from(tn).sub(Iv::from(t));
                let span = Iv::ZERO.hull(&hh);
                let tt = Iv::from(t).hull(&Iv::from(tn));
                let f = |b: &[Iv]| -> Vec<Iv> {
                    let mut v = vec![tt];
                    v.extend_from_slice(b);
                    p.eval_iv(&v)
                };
                let picard = |b: &[Iv]| -> Option<Vec<Iv>> {
                    let v: Vec<Iv> = f(b).iter().zip(&x).map(|(f, x)| x.add(span.mul(*f))).collect();
                    v.iter().all(usable).then_some(v)
                };
                let widen = |v: &[Iv]| -> Vec<Iv> { v.iter().map(|v| v.add(Iv::new(-1.0, 1.0).scale(0.1 * v.width() + 1e-12 * v.mag() + 1e-300))).collect() };
                let mut b = picard(&x).map(|v| widen(&v));
                let mut found = None;
                for _ in 0..6 {
                    let Some(bb) = &b else { break };
                    let Some(nb) = picard(bb) else { break };
                    if nb.iter().zip(bb).all(|(a, b)| a.subset(b)) {
                        found = Some(picard(&nb).unwrap_or(nb));
                        break;
                    }
                    b = Some(widen(&nb.iter().zip(bb).map(|(a, b)| a.hull(b)).collect::<Vec<_>>()));
                }
                let Some(b) = found else {
                    h *= 0.5;
                    continue;
                };
                let cb = series(p, tt, &b, order);
                let rem: Vec<Iv> = cb.iter().map(|c| c[order].mul(hh.powi(order as i32))).collect();
                if !rem.iter().all(usable) {
                    h *= 0.5;
                    continue;
                }
                let err = rem.iter().fold(0.0f64, |m, r| m.max(r.width())) / (o.tol * size);
                let fac = 0.9 * err.max(1e-30).powf(-1.0 / order as f64);
                if err > 1.0 && tries < 40 && h > 1e-9 * (1.0 + t.abs()) {
                    h *= fac.clamp(0.1, 0.95);
                    continue;
                }
                if tn != goal || fac < 1.0 {
                    h *= fac.clamp(0.3, 2.0);
                }
                break (tn, hh, rem);
            };
            // Point part: Horner over the exact expansion at the centre, plus the remainder.
            let pp: Vec<Iv> = cm.iter().zip(&rem).map(|(c, r)| c[..order].iter().rev().fold(Iv::ZERO, |a, c| a.mul(hh).add(*c)).add(*r)).collect();
            // Jacobian of the Taylor polynomial over the whole current box.
            let mut jac = vec![vec![Iv::ZERO; n]; n];
            for j in 0..n {
                let d: Vec<Dual<Iv>> = x.iter().enumerate().map(|(i, v)| Dual { v: *v, d: if i == j { Iv::ONE } else { Iv::ZERO } }).collect();
                let s = series(p, Dual { v: Iv::from(t), d: Iv::ZERO }, &d, order - 1);
                for i in 0..n {
                    jac[i][j] = s[i].iter().rev().fold(Iv::ZERO, |a, c| a.mul(hh).add(c.d));
                }
            }
            if !jac.iter().flatten().chain(&pp).all(usable) {
                stop(&mut out, t, "the equation is not smooth there.");
                return finish(out);
            }
            // y(tn) = xm' + z + (J C) r
            let jc: Vec<Vec<Iv>> = (0..n).map(|i| (0..n).map(|j| (0..n).fold(Iv::ZERO, |s, k| s.add(jac[i][k].scale(c[(k, j)])))).collect()).collect();
            let xn: Vec<f64> = pp.iter().map(|v| v.mid()).collect();
            let z: Vec<Iv> = pp.iter().zip(&xn).map(|(p, m)| p.sub(Iv::from(*m))).collect();
            let direct: Vec<Iv> = mat_vec(&jc, &r).iter().zip(&pp).map(|(a, b)| a.add(*b)).collect();
            // New frame: orthogonal factor of mid(J C) with the longest edges first.
            let mut ix: Vec<usize> = (0..n).collect();
            let edge: Vec<f64> = (0..n).map(|j| r[j].width() * (0..n).map(|i| jc[i][j].mid().powi(2)).sum::<f64>().sqrt()).collect();
            ix.sort_by(|a, b| edge[*b].total_cmp(&edge[*a]));
            let q = Mat::from_fn(n, n, |i, j| jc[i][ix[j]].mid()).qr(false)?.q();
            let qi = cert::inverse(&BallMat::exact(&q))?.value;
            let qi: Vec<Vec<Iv>> = (0..n).map(|i| (0..n).map(|j| qi.get(i, j)).collect()).collect();
            let m: Vec<Vec<Iv>> = (0..n).map(|i| (0..n).map(|j| (0..n).fold(Iv::ZERO, |s, k| s.add(qi[i][k].mul(jc[k][j])))).collect()).collect();
            r = mat_vec(&m, &r).iter().zip(mat_vec(&qi, &z)).map(|(a, b)| a.add(b)).collect();
            c = q;
            x = (0..n)
                .map(|i| {
                    let v = (0..n).fold(Iv::from(xn[i]), |s, j| s.add(r[j].scale(c[(i, j)])));
                    v.meet(&direct[i])
                })
                .collect();
            if !x.iter().all(usable) {
                return no(Kind::NotConverged, "The bounds became inconsistent, which should not happen; no result is given.");
            }
            xm = xn;
            t = tn;
            if x.iter().any(|v| v.width() > o.max_width * (1.0 + v.mag())) {
                stop(&mut out, t, "after that the bounds grow too wide to be useful.");
                return finish(out);
            }
        }
        out.t.push(t);
        out.y.push(x.clone());
    }
    out.complete = true;
    let w = x.iter().fold(0.0f64, |m, v| m.max(v.width()));
    out.status = Status::enclosed(format!("The exact solution was proved to exist and to stay inside these bounds (width {w:.0e} at the end)."));
    Ok(out)
}
fn finish(t: Tube) -> R<Tube> {
    if t.t.is_empty() { no(Kind::NotConverged, t.status.why) } else { Ok(t) }
}
