//! Initial value problems y' = f(t, y).
//!
//! Dormand-Prince 5(4) with dense output and events for ordinary problems, Radau IIA of order 5
//! for stiff ones, switching automatically in both directions. The formulas are those of Hairer,
//! Norsett & Wanner, Solving Ordinary Differential Equations I (II.4-6) and II (IV.8).
//! [`solve_checked`] integrates twice and reports how long the two runs agree.
use crate::dense::*;
use crate::eig::schur_real;
use crate::{bad, no, Kind, Status, R};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Start explicit; change over when the problem turns out to be stiff, and back.
    Auto,
    DormandPrince,
    Radau,
}
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub rtol: f64,
    pub atol: f64,
    pub max_steps: usize,
    /// Largest step, e.g. to resolve short pulses.
    pub h_max: f64,
    pub method: Method,
}
impl Default for Options {
    fn default() -> Self {
        Options { rtol: 1e-8, atol: 1e-10, max_steps: 100_000, h_max: f64::INFINITY, method: Method::Auto }
    }
}
/// Something to watch for: the zeros of g(t, y).
pub struct Event<'a> {
    pub g: &'a dyn Fn(f64, &[f64]) -> f64,
    /// +1: only when g rises through zero, -1: only when it falls, 0: both.
    pub direction: i8,
    /// Stop the integration at the first hit.
    pub terminal: bool,
}
#[derive(Clone, Debug)]
pub struct Hit {
    pub event: usize,
    pub t: f64,
    pub y: Vec<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Reached,
    /// A terminal event fired.
    Event(usize),
    /// Steps shrank to nothing: the solution seems to blow up or stop existing here.
    BlowUp,
    StepLimit,
}
/// One step: y(t0 + s h) = sum c[k] s^k for 0 <= s <= 1.
#[derive(Clone, Debug)]
struct Seg {
    t0: f64,
    h: f64,
    c: Vec<Vec<f64>>,
}
impl Seg {
    fn at(&self, t: f64) -> Vec<f64> {
        let s = (t - self.t0) / self.h;
        (0..self.c[0].len()).map(|i| self.c.iter().rev().fold(0.0, |a, c| a * s + c[i])).collect()
    }
}
#[derive(Clone, Debug)]
pub struct Solution {
    /// Accepted time points and the values there.
    pub t: Vec<f64>,
    pub y: Vec<Vec<f64>>,
    segs: Vec<Seg>,
    pub hits: Vec<Hit>,
    pub end: End,
    /// Times at which the solver changed method (to stiff, back, ...).
    pub switches: Vec<f64>,
    pub evals: usize,
    pub rejected: usize,
    pub status: Status,
}
impl Solution {
    /// Value anywhere in the range covered (4th order interpolation); None outside it.
    pub fn at(&self, t: f64) -> Option<Vec<f64>> {
        let (a, b) = (self.t[0], *self.t.last().unwrap());
        if !(t >= a.min(b) && t <= a.max(b)) {
            return None;
        }
        let i = self.index(t);
        if self.t.get(i) == Some(&t) || self.segs.is_empty() {
            return Some(self.y[i].clone());
        }
        Some(self.segs[i.max(1) - 1].at(t))
    }
    pub fn t_end(&self) -> f64 {
        *self.t.last().unwrap()
    }
    /// The steps: start, length, and the solution and its slope at a fraction 0..1 of the step.
    pub(crate) fn steps(&self) -> impl Iterator<Item = (f64, f64, impl Fn(f64) -> (Vec<f64>, Vec<f64>) + '_)> {
        self.segs.iter().zip(&self.t[1..]).map(|(g, end)| {
            let at = move |s: f64| {
                let slope = (0..g.c[0].len()).map(|i| (1..g.c.len()).rev().fold(0.0, |a, k| a * s + k as f64 * g.c[k][i]) / g.h).collect();
                (g.at(g.t0 + s * g.h), slope)
            };
            (g.t0, end - g.t0, at)
        })
    }
    /// For every time point, the largest size each unknown has reached by then.
    pub(crate) fn sizes(&self) -> Vec<Vec<f64>> {
        let mut m = vec![0.0f64; self.y[0].len()];
        let grow = |y: &Vec<f64>| {
            m.iter_mut().zip(y).for_each(|(m, y)| *m = m.max(y.abs()));
            m.clone()
        };
        self.y.iter().map(grow).collect()
    }
    /// Index of the first time point at or after t.
    pub(crate) fn index(&self, t: f64) -> usize {
        let up = self.t_end() >= self.t[0];
        self.t.partition_point(|x| if up { *x < t } else { *x > t }).min(self.t.len() - 1)
    }
    pub fn y_end(&self) -> &[f64] {
        self.y.last().unwrap()
    }
}

type Rhs<'a> = &'a dyn Fn(f64, &[f64], &mut [f64]);
type Jac<'a> = &'a dyn Fn(f64, &[f64]) -> Mat;

struct Sys<'a> {
    f: Rhs<'a>,
    jac: Option<Jac<'a>>,
    n: usize,
    evals: usize,
}
impl Sys<'_> {
    fn eval(&mut self, t: f64, y: &[f64]) -> Vec<f64> {
        let mut d = vec![f64::NAN; self.n];
        (self.f)(t, y, &mut d);
        self.evals += 1;
        d
    }
    fn jacobian(&mut self, t: f64, y: &[f64], f0: &[f64], atol: f64) -> Mat {
        if let Some(j) = self.jac {
            let m = j(t, y);
            if m.data().iter().all(|x| x.is_finite()) {
                return m;
            }
        }
        let mut m = Mat::zeros(self.n, self.n);
        let mut z = y.to_vec();
        for j in 0..self.n {
            let d = f64::EPSILON.sqrt() * y[j].abs().max(atol.max(1e-10)).copysign(if f0[j] < 0.0 { -1.0 } else { 1.0 });
            z[j] = y[j] + d;
            let h = z[j] - y[j];
            let f1 = self.eval(t, &z);
            z[j] = y[j];
            (0..self.n).for_each(|i| m[(i, j)] = (f1[i] - f0[i]) / h);
        }
        m
    }
}
fn all_finite(v: &[f64]) -> bool {
    v.iter().all(|x| x.is_finite())
}
fn rms(v: &[f64], sc: &[f64]) -> f64 {
    (v.iter().zip(sc).map(|(x, s)| (x / s).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
}
fn scale(o: &Options, a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| o.atol + o.rtol * x.abs().max(y.abs())).collect()
}

const A: [&[f64]; 6] = [
    &[1.0 / 5.0],
    &[3.0 / 40.0, 9.0 / 40.0],
    &[44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0],
    &[19372.0 / 6561.0, -25360.0 / 2187.0, 64448.0 / 6561.0, -212.0 / 729.0],
    &[9017.0 / 3168.0, -355.0 / 33.0, 46732.0 / 5247.0, 49.0 / 176.0, -5103.0 / 18656.0],
    &[35.0 / 384.0, 0.0, 500.0 / 1113.0, 125.0 / 192.0, -2187.0 / 6784.0, 11.0 / 84.0],
];
const C: [f64; 6] = [0.2, 0.3, 0.8, 8.0 / 9.0, 1.0, 1.0];
const E: [f64; 7] = [71.0 / 57600.0, 0.0, -71.0 / 16695.0, 71.0 / 1920.0, -17253.0 / 339200.0, 22.0 / 525.0, -1.0 / 40.0];
const D: [f64; 7] = [
    -12715105075.0 / 11282082432.0, 0.0, 87487479700.0 / 32700410799.0, -10690763975.0 / 1880347072.0,
    701980252875.0 / 199316789632.0, -1453857185.0 / 822651844.0, 69997945.0 / 29380423.0,
];
/// One Dormand-Prince step: (stages, y1, the argument of stage 6).
fn dp_step(s: &mut Sys, t: f64, y: &[f64], k1: &[f64], h: f64) -> (Vec<Vec<f64>>, Vec<f64>, Vec<f64>) {
    let mut k = vec![k1.to_vec()];
    let (mut z, mut y6) = (y.to_vec(), vec![]);
    for (i, a) in A.iter().enumerate() {
        z = (0..y.len()).map(|j| y[j] + h * a.iter().zip(&k).map(|(a, k)| a * k[j]).sum::<f64>()).collect();
        if i == 4 {
            y6 = z.clone();
        }
        let f = s.eval(t + C[i] * h, &z);
        k.push(f);
    }
    (k, z, y6)
}
fn first_step(s: &mut Sys, o: &Options, t: f64, y: &[f64], f0: &[f64], dir: f64, span: f64) -> f64 {
    let sc = scale(o, y, y);
    let (d0, d1) = (rms(y, &sc), rms(f0, &sc));
    let h0 = if d0 < 1e-5 || d1 < 1e-5 { 1e-6 } else { 0.01 * d0 / d1 }.min(span);
    let y1: Vec<f64> = y.iter().zip(f0).map(|(y, f)| y + dir * h0 * f).collect();
    let f1 = s.eval(t + dir * h0, &y1);
    let df: Vec<f64> = f1.iter().zip(f0).map(|(a, b)| a - b).collect();
    let d2 = rms(&df, &sc) / h0;
    let m = d1.max(d2);
    let h1 = if !m.is_finite() { h0 * 1e-3 } else if m <= 1e-15 { (h0 * 1e-3).max(1e-6) } else { (0.01 / m).powf(0.2) };
    // A value that is almost 0 makes h0 so small that the clock could not tell the step from none
    (100.0 * h0).max(1e-10 * t.abs()).min(h1.max(1e-13 * t.abs())).min(span).min(o.h_max)
}

/// Radau IIA with the linear algebra split into one real and one complex system.
struct Radau {
    jac: Mat,
    fresh: bool,
    lu: Option<(f64, Lu<f64>, Lu<C64>)>,
    /// Previous accepted step and its error, for step prediction.
    old: Option<(f64, f64)>,
    last: Option<Seg>,
    calm: usize,
}
const TI: [[f64; 3]; 3] = [
    [4.178_718_591_551_904, 0.327_682_820_761_062_37, 0.523_376_445_499_449_5],
    [-4.178_718_591_551_904, -0.327_682_820_761_062_37, 0.476_623_554_500_550_44],
    [0.502_872_634_945_786_8, -2.571_926_949_855_605, 0.596_039_204_828_224_9],
];
const T: [[f64; 3]; 3] = [
    [0.094_438_762_488_975_24, -0.141_255_295_020_954_2, 0.030_029_194_105_147_42],
    [0.250_213_122_965_333_3, 0.204_129_352_293_799_94, -0.382_942_112_757_261_9],
    [1.0, 1.0, 0.0],
];
struct Consts {
    c: [f64; 3],
    e: [f64; 3],
    real: f64,
    cplx: C64,
    p: [[f64; 3]; 3],
}
fn consts() -> Consts {
    let s6 = 6f64.sqrt();
    let (a, b) = (3f64.cbrt(), 9f64.cbrt());
    Consts {
        c: [(4.0 - s6) / 10.0, (4.0 + s6) / 10.0, 1.0],
        e: [(-13.0 - 7.0 * s6) / 3.0, (-13.0 + 7.0 * s6) / 3.0, -1.0 / 3.0],
        real: 3.0 + b - a,
        cplx: c64(3.0 + 0.5 * (a - b), -0.5 * (3f64.powf(5.0 / 6.0) + 3f64.powf(7.0 / 6.0))),
        p: [
            [13.0 / 3.0 + 7.0 * s6 / 3.0, -23.0 / 3.0 - 22.0 * s6 / 3.0, 10.0 / 3.0 + 5.0 * s6],
            [13.0 / 3.0 - 7.0 * s6 / 3.0, -23.0 / 3.0 + 22.0 * s6 / 3.0, 10.0 / 3.0 - 5.0 * s6],
            [1.0 / 3.0, -8.0 / 3.0, 10.0 / 3.0],
        ],
    }
}
enum Step {
    Ok { seg: Seg, y: Vec<f64>, f: Vec<f64>, next: f64 },
    /// Try again with this step.
    Retry(f64),
}
impl Radau {
    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, s: &mut Sys, o: &Options, k: &Consts, t: f64, y: &[f64], f0: &[f64], h: f64, rejected: bool) -> Step {
        let n = y.len();
        if self.lu.as_ref().is_none_or(|l| l.0 != h) {
            let r = Mat::from_fn(n, n, |i, j| if i == j { k.real / h } else { 0.0 } - self.jac[(i, j)]).lu();
            let c = CMat::from_fn(n, n, |i, j| if i == j { k.cplx.scale(1.0 / h) } else { c64(0.0, 0.0) } - c64(self.jac[(i, j)], 0.0)).lu();
            match (r, c) {
                (Ok(r), Ok(c)) if !r.is_singular() && !c.is_singular() => self.lu = Some((h, r, c)),
                _ => return Step::Retry(h * 0.5),
            }
        }
        let (_, lr, lc) = self.lu.as_ref().unwrap();
        let sc = scale(o, y, y);
        let mut z = [vec![0.0; n], vec![0.0; n], vec![0.0; n]];
        if let Some(l) = &self.last {
            for (z, c) in z.iter_mut().zip(k.c) {
                *z = l.at(t + c * h).iter().zip(y).map(|(a, b)| a - b).collect();
            }
        }
        let mix = |m: &[[f64; 3]; 3], v: &[Vec<f64>; 3]| -> [Vec<f64>; 3] {
            std::array::from_fn(|i| (0..n).map(|j| (0..3).map(|l| m[i][l] * v[l][j]).sum()).collect())
        };
        let mut w = mix(&TI, &z);
        let tol = (10.0 * f64::EPSILON / o.rtol).max(o.rtol.sqrt().min(0.03));
        let (mut old, mut rate, mut done, mut its) = (None, None, false, 0);
        for it in 0..7 {
            its = it + 1;
            let f: [Vec<f64>; 3] = std::array::from_fn(|i| {
                let yi: Vec<f64> = y.iter().zip(&z[i]).map(|(a, b)| a + b).collect();
                s.eval(t + k.c[i] * h, &yi)
            });
            if !f.iter().all(|f| all_finite(f)) {
                return Step::Retry(h * 0.25);
            }
            let g = mix(&TI, &f);
            let dr = lr.solve_vec(&(0..n).map(|j| g[0][j] - k.real / h * w[0][j]).collect::<Vec<_>>());
            let mc = k.cplx.scale(1.0 / h);
            let dc = lc.solve_vec(&(0..n).map(|j| c64(g[1][j], g[2][j]) - mc * c64(w[1][j], w[2][j])).collect::<Vec<_>>());
            let ss: f64 = (0..n).map(|j| (dr[j] / sc[j]).powi(2) + (dc[j].re / sc[j]).powi(2) + (dc[j].im / sc[j]).powi(2)).sum();
            let dn = (ss / (3 * n) as f64).sqrt();
            if let Some(o) = old {
                let r: f64 = dn / o;
                rate = Some(r);
                if r >= 1.0 || r.powi(7 - it) / (1.0 - r) * dn > tol {
                    break;
                }
            }
            if !dn.is_finite() {
                break;
            }
            for j in 0..n {
                w[0][j] += dr[j];
                w[1][j] += dc[j].re;
                w[2][j] += dc[j].im;
            }
            z = mix(&T, &w);
            if dn == 0.0 || rate.is_some_and(|r| r / (1.0 - r) * dn < tol) {
                done = true;
                break;
            }
            old = Some(dn);
        }
        if !done {
            if self.fresh {
                self.lu = None;
                return Step::Retry(h * 0.5);
            }
            self.jac = s.jacobian(t, y, f0, o.atol);
            self.fresh = true;
            self.lu = None;
            return Step::Retry(h);
        }
        let y1: Vec<f64> = y.iter().zip(&z[2]).map(|(a, b)| a + b).collect();
        let ze: Vec<f64> = (0..n).map(|j| (0..3).map(|i| k.e[i] * z[i][j]).sum::<f64>() / h).collect();
        let sc = scale(o, y, &y1);
        let est = |f: &[f64]| lr.solve_vec(&f.iter().zip(&ze).map(|(a, b)| a + b).collect::<Vec<_>>());
        let mut e = est(f0);
        let mut en = rms(&e, &sc);
        if rejected && en > 1.0 {
            let ye: Vec<f64> = y.iter().zip(&e).map(|(a, b)| a + b).collect();
            e = est(&s.eval(t, &ye));
            en = rms(&e, &sc);
        }
        let safety = 0.9 * 15.0 / (14.0 + its as f64);
        let mult = match self.old {
            Some((ho, eo)) if en > 0.0 => ((h / ho).abs() * (eo / en).powf(0.25)).min(1.0),
            _ => 1.0,
        };
        let fac = if en == 0.0 { 10.0 } else { mult * en.powf(-0.25) };
        if !(en <= 1.0) {
            self.lu = None;
            return Step::Retry(h * if fac.is_finite() { (safety * fac).clamp(0.2, 0.9) } else { 0.2 });
        }
        let f1 = s.eval(t + h, &y1);
        if !all_finite(&f1) {
            return Step::Retry(h * 0.25);
        }
        let mut fac = (safety * fac).clamp(0.2, 10.0);
        let c: Vec<Vec<f64>> = std::iter::once(y.to_vec())
            .chain((0..3).map(|q| (0..n).map(|j| (0..3).map(|i| k.p[i][q] * z[i][j]).sum()).collect()))
            .collect();
        let seg = Seg { t0: t, h, c };
        self.old = Some((h, en.max(1e-10)));
        self.last = Some(seg.clone());
        // An explicit method would cope again once h |J| stays small.
        self.calm = if h.abs() * self.jac.norm_inf() < 1.0 { self.calm + 1 } else { 0 };
        if its > 2 && rate.is_some_and(|r| r > 1e-3) {
            self.jac = s.jacobian(t + h, &y1, &f1, o.atol);
            self.fresh = true;
            self.lu = None;
        } else {
            self.fresh = false;
            if fac < 1.2 {
                fac = fac.min(1.0);
                if fac > 0.99 {
                    fac = 1.0;
                }
            }
        }
        Step::Ok { seg, y: y1, f: f1, next: h * fac }
    }
}

/// Integrate from (t0, y0) to t1 (either direction).
pub fn solve(f: Rhs, jac: Option<Jac>, t0: f64, y0: &[f64], t1: f64, events: &[Event], o: &Options) -> R<Solution> {
    solve_near(f, jac, t0, y0, t1, events, o, &[])
}
#[allow(clippy::too_many_arguments)]
fn solve_near(f: Rhs, jac: Option<Jac>, t0: f64, y0: &[f64], t1: f64, events: &[Event], o: &Options, near: &[(f64, f64)]) -> R<Solution> {
    if y0.is_empty() {
        return bad("There is no unknown to solve for.");
    }
    crate::finite(y0, "The initial state")?;
    crate::finite(&[t0, t1], "The time range")?;
    if !(o.rtol >= 1e-14 && o.rtol < 1.0 && o.atol >= 0.0 && o.atol.is_finite() && o.h_max > 0.0) {
        return bad("The relative tolerance must lie between 1e-14 and 1.");
    }
    let mut o = *o;
    o.atol = o.atol.max(1e-300);
    let o = &o;
    let mut s = Sys { f, jac, n: y0.len(), evals: 0 };
    let k = consts();
    let (mut t, mut y) = (t0, y0.to_vec());
    let mut fy = s.eval(t, &y);
    if !all_finite(&fy) {
        return no(Kind::Undefined, "The equation is not defined at the starting point.");
    }
    let mut sol = Solution {
        t: vec![t],
        y: vec![y.clone()],
        segs: vec![],
        hits: vec![],
        end: End::Reached,
        switches: vec![],
        evals: 0,
        rejected: 0,
        status: Status::estimate(""),
    };
    let dir = if t1 >= t0 { 1.0 } else { -1.0 };
    let span = (t1 - t0).abs();
    if span > 0.0 && span < 16.0 * f64::EPSILON * t0.abs() {
        return no(Kind::Budget, "The time range is too short to tell its ends apart in ordinary decimals; start the clock at 0 instead.");
    }
    let mut stiff = o.method == Method::Radau;
    let new_radau = |s: &mut Sys, t: f64, y: &[f64], f: &[f64]| Radau {
        jac: s.jacobian(t, y, f, o.atol),
        fresh: true,
        lu: None,
        old: None,
        last: None,
        calm: 0,
    };
    let mut radau = if stiff { Some(new_radau(&mut s, t, &y, &fy)) } else { None };
    let mut h = if span > 0.0 { first_step(&mut s, o, t, &y, &fy, dir, span) * dir } else { 0.0 };
    // Steps below this get nowhere; near t = 0 the scale is the first step, not the range.
    let least = h.abs().min(span * 1e-6);
    let (mut err_old, mut rejected, mut stiff_hits, mut soft_hits, mut steps) = (1e-4f64, false, 0, 0, 0);
    let mut g_old: Vec<f64> = events.iter().map(|e| (e.g)(t, &y)).collect();
    while t != t1 && span > 0.0 {
        crate::go_on()?;
        steps += 1;
        if steps > o.max_steps {
            sol.end = End::StepLimit;
            break;
        }
        if h.abs() < 16.0 * f64::EPSILON * t.abs().max(least) || !h.is_finite() {
            sol.end = End::BlowUp;
            break;
        }
        h = h.clamp(-o.h_max, o.h_max);
        for (c, w) in near {
            // Distance to the critical zone, then small steps through it.
            let (to, past) = ((c - t) * dir - 2.0 * w, (t - c) * dir - 2.0 * w);
            if past < 0.0 {
                h = h.clamp(-to.max(0.25 * w), to.max(0.25 * w));
            }
        }
        let last = (t + h * 1.0001 - t1) * dir >= 0.0;
        if last {
            h = t1 - t;
        }
        let step = if stiff {
            radau.as_mut().unwrap().step(&mut s, o, &k, t, &y, &fy, h, rejected)
        } else {
            let (ks, y1, y6) = dp_step(&mut s, t, &y, &fy, h);
            if !all_finite(&y1) || !ks.iter().all(|k| all_finite(k)) {
                Step::Retry(h * 0.2)
            } else {
                let e: Vec<f64> = (0..y.len()).map(|j| h * E.iter().zip(&ks).map(|(e, k)| e * k[j]).sum::<f64>()).collect();
                let en = rms(&e, &scale(o, &y, &y1));
                if en > 1.0 {
                    Step::Retry(h * (0.9 * en.powf(-0.2)).max(0.2))
                } else {
                    // Stiffness: h times the estimated dominant eigenvalue sits on the stability boundary.
                    let num: f64 = ks[6].iter().zip(&ks[5]).map(|(a, b)| (a - b).powi(2)).sum();
                    let den: f64 = y1.iter().zip(&y6).map(|(a, b)| (a - b).powi(2)).sum();
                    if den > 0.0 && h.abs() * (num / den).sqrt() > 3.25 {
                        stiff_hits += 1;
                        soft_hits = 0;
                    } else {
                        soft_hits += 1;
                        if soft_hits >= 6 {
                            stiff_hits = 0;
                        }
                    }
                    let fac = if en == 0.0 { 10.0 } else { 0.9 * en.powf(-0.14) * err_old.powf(0.08) };
                    err_old = en.max(1e-4);
                    let fac = fac.clamp(0.2, if rejected { 1.0 } else { 10.0 });
                    let n = y.len();
                    let mut c = vec![y.clone(), vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]];
                    for j in 0..n {
                        let r2 = y1[j] - y[j];
                        let r3 = h * ks[0][j] - r2;
                        let r4 = r2 - h * ks[6][j] - r3;
                        let r5 = h * D.iter().zip(&ks).map(|(d, k)| d * k[j]).sum::<f64>();
                        (c[1][j], c[2][j], c[3][j], c[4][j]) = (r2 + r3, r4 + r5 - r3, -r4 - 2.0 * r5, r5);
                    }
                    Step::Ok { seg: Seg { t0: t, h, c }, f: ks.into_iter().nth(6).unwrap(), y: y1, next: h * fac }
                }
            }
        };
        let (seg, y1, f1, next) = match step {
            Step::Retry(nh) => {
                sol.rejected += 1;
                rejected = true;
                h = nh;
                continue;
            }
            Step::Ok { seg, y, f, next } => (seg, y, f, next),
        };
        rejected = false;
        let mut tn = if last { t1 } else { t + h };
        let mut yn = y1;
        // Events: look for sign changes on a few sub-intervals, then polish.
        let mut stop = None;
        let mut found: Vec<Hit> = vec![];
        for (i, e) in events.iter().enumerate() {
            let mut a = (t, g_old[i]);
            for q in 1..=8 {
                let tq = if q == 8 { tn } else { t + h * q as f64 / 8.0 };
                let gq = (e.g)(tq, &if q == 8 { yn.clone() } else { seg.at(tq) });
                let up = a.1 < 0.0 && gq >= 0.0;
                let dn = a.1 > 0.0 && gq <= 0.0;
                if (up && e.direction >= 0) || (dn && e.direction <= 0) {
                    let (mut lo, mut hi) = (a.0, tq);
                    for _ in 0..60 {
                        let m = 0.5 * (lo + hi);
                        if m == lo || m == hi {
                            break;
                        }
                        if ((e.g)(m, &seg.at(m)) >= 0.0) == up { hi = m } else { lo = m }
                    }
                    let (mut te, mut ye) = (hi, seg.at(hi));
                    if !stiff {
                        // Newton-like correction with true steps instead of the interpolant.
                        for _ in 0..3 {
                            let g = (e.g)(te, &ye);
                            let d = 1e-6 * h;
                            let slope = ((e.g)(te + d, &seg.at(te + d)) - (e.g)(te - d, &seg.at(te - d))) / (2.0 * d);
                            let t2 = te - g / slope;
                            if !t2.is_finite() || (t2 - t) * dir <= 0.0 || (t2 - te).abs() > 0.01 * h.abs() {
                                break;
                            }
                            let y2 = dp_step(&mut s, t, &y, &fy, t2 - t).1;
                            if !all_finite(&y2) {
                                break;
                            }
                            (te, ye) = (t2, y2);
                        }
                    }
                    found.push(Hit { event: i, t: te, y: ye });
                }
                a = (tq, gq);
            }
            g_old[i] = a.1;
        }
        found.sort_by(|a, b| (a.t * dir).total_cmp(&(b.t * dir)));
        for f in found {
            let term = events[f.event].terminal;
            if term {
                (tn, yn) = (f.t, f.y.clone());
                stop = Some(f.event);
            }
            sol.hits.push(f);
            if term {
                break;
            }
        }
        sol.t.push(tn);
        sol.y.push(yn.clone());
        sol.segs.push(seg);
        if let Some(i) = stop {
            sol.end = End::Event(i);
            break;
        }
        (t, y, fy, h) = (tn, yn, f1, next);
        if o.method == Method::Auto {
            // Every 25 steps look at the true spectrum: rounding can hide stiffness from the
            // cheap test above when tolerances are tight.
            if !stiff && stiff_hits < 15 && sol.t.len() % 25 == 0 && y.len() <= 50 {
                let j = s.jacobian(t, &y, &fy, o.atol);
                if let Ok(e) = schur_real(&j).map(|(m, _)| (0..y.len()).fold(0.0f64, |l, i| l.min(m[(i, i)]))) {
                    // h was the step just proposed; a real negative rate at the stability limit
                    if e * h.abs() < -2.0 {
                        stiff_hits = 15;
                    }
                }
            }
            if !stiff && stiff_hits >= 15 {
                stiff = true;
                radau = Some(new_radau(&mut s, t, &y, &fy));
                sol.switches.push(t);
            } else if stiff && radau.as_ref().unwrap().calm > 40 {
                stiff = false;
                (stiff_hits, soft_hits, err_old) = (0, 0, 1e-4);
                sol.switches.push(t);
            }
        }
    }
    sol.evals = s.evals;
    let t = sol.t_end();
    sol.status = Status::estimate(match sol.end {
        End::Reached => format!("Stepped so that each step's estimated error stays below {:.0e} relative; the total error is usually a little larger.", o.rtol),
        End::Event(_) => format!("Stopped at an event at t = {t}."),
        End::BlowUp if sol.y_end().iter().any(|y| y.abs() > 1e290) => format!("Near t = {t} the solution grows past 10^308, the largest number ordinary decimals can hold; it may go on or blow up there."),
        End::BlowUp => format!("The steps shrank to nothing near t = {t}: the solution seems to blow up or cease to exist there."),
        End::StepLimit => format!("The step limit was reached at t = {t}, so the rest is missing."),
    });
    Ok(sol)
}

/// A solution cross-checked against a run with a hundred times tighter tolerance.
#[derive(Clone, Debug)]
pub struct Checked {
    /// The tighter run.
    pub solution: Solution,
    /// Difference between the two runs at the end, one entry per unknown (absolute).
    pub end_error: Vec<f64>,
    /// The largest of these relative to the size its unknown reached along the way.
    pub end_difference: f64,
    /// Up to here the runs agree to `agreement` (relative to the size each unknown has reached by then).
    pub trusted_until: f64,
    pub agreement: f64,
    pub status: Status,
}
/// Solve twice and compare; the honest way to report digits, especially for chaotic systems.
pub fn solve_checked(f: Rhs, jac: Option<Jac>, t0: f64, y0: &[f64], t1: f64, events: &[Event], o: &Options) -> R<Checked> {
    Ok(solve_checked_near(f, jac, t0, y0, t1, events, o, &[])?.0)
}
/// The same with small steps around the given (time, width) pairs, so that no pulse there is missed;
/// the looser run comes along.
#[allow(clippy::too_many_arguments)]
pub(crate) fn solve_checked_near(f: Rhs, jac: Option<Jac>, t0: f64, y0: &[f64], t1: f64, events: &[Event], o: &Options, near: &[(f64, f64)]) -> R<(Checked, Solution)> {
    let a = solve_near(f, jac, t0, y0, t1, events, o, near)?;
    let tight = Options { rtol: (o.rtol * 0.01).max(1e-14), atol: o.atol * 0.01, ..*o };
    let b = solve_near(f, jac, t0, y0, t1, events, &tight, near)?;
    let agreement = (o.rtol * 1e4).clamp(1e-6, 1e-3);
    // Each unknown is judged by its own size, down to where the solver was not asked to look.
    // Size so far, not at the end: an error may not hide behind growth it caused itself.
    let sizes = b.sizes();
    let error = |t: f64| -> Option<Vec<f64>> {
        let (p, q) = (a.at(t)?, b.at(t)?);
        Some(p.iter().zip(&q).map(|(x, y)| (x - y).abs()).collect())
    };
    let relative = |e: &[f64], t: f64| e.iter().zip(&sizes[b.index(t)]).fold(0.0f64, |m, (e, s)| m.max(e / s.max(o.atol / agreement).max(f64::MIN_POSITIVE)));
    let end = b.t_end();
    let mut times = a.t.clone();
    if error(end).is_some() {
        times.retain(|t| (end - t) * (t1 - t0) > 0.0);
        times.push(end);
    }
    let fine: Vec<bool> = times.iter().map(|t| error(*t).is_some_and(|e| relative(&e, *t) <= agreement)).collect();
    // On a nearly vertical stretch the runs differ for a moment by being a hair early or late.
    // That is harmless if they then agree again for good; runs that parted for real do not.
    const FOR_GOOD: usize = 20;
    let (mut trusted, mut spells, mut i) = (t0, 0, 0);
    while i < times.len() {
        if fine[i] {
            trusted = times[i];
            i += 1;
            continue;
        }
        match (i..times.len().saturating_sub(FOR_GOOD)).find(|k| fine[*k..*k + FOR_GOOD].iter().all(|v| *v)) {
            Some(k) => (spells, i) = (spells + 1, k),
            None => break,
        }
    }
    let end_error = error(end).unwrap_or(vec![f64::INFINITY; y0.len()]);
    let end_difference = relative(&end_error, end);
    let mut why = if trusted == end {
        let worst = end_error.iter().fold(0.0f64, |m, e| m.max(*e));
        let worst = if worst == 0.0 { "nothing at all".into() } else { format!("at most {worst:.0e}") };
        let spells = if spells > 0 { " (apart from brief moments where it changes almost vertically)" } else { "" };
        format!("Solved twice with different accuracy; the two runs stay together all the way{spells} and differ by {worst} at the end.")
    } else if a.end == b.end && (a.t_end() - end).abs() <= 1e-3 * (end - t0).abs() && b.end != End::Reached {
        "Solved twice with different accuracy; both runs stop at the same place.".to_string()
    } else {
        format!("Solved twice with different accuracy; the runs agree to {agreement:.0e} only up to t = {trusted:.4}. Beyond that the digits are not trustworthy (tiny errors grow).")
    };
    if b.end != End::Reached {
        why = format!("{} {why}", b.status.why);
    }
    Ok((Checked { solution: b, end_error, end_difference, trusted_until: trusted, agreement, status: Status::estimate(why) }, a))
}
