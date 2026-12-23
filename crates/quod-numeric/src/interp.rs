//! Interpolation: cubic splines and Chebyshev series (Trefethen, Approximation Theory and
//! Approximation Practice).
use crate::dense::*;
use crate::{bad, no, Kind, Status, R};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ends {
    /// No bending at the ends.
    Natural,
    /// Given slopes at the ends.
    Clamped(f64, f64),
    /// The first and last two pieces are one cubic: exact for cubics, the usual default.
    NotAKnot,
}
/// A smooth piecewise cubic through given points.
#[derive(Clone, Debug)]
pub struct Spline {
    x: Vec<f64>,
    /// Coefficients of (t - x_i)^k on piece i.
    c: Vec<[f64; 4]>,
}
impl Spline {
    /// `x` must increase strictly.
    pub fn new(x: &[f64], y: &[f64], ends: Ends) -> R<Spline> {
        let n = x.len();
        if n != y.len() || n < 2 {
            return bad("A spline needs at least two points, with as many heights as positions.");
        }
        crate::finite(x, "The list of positions")?;
        crate::finite(y, "The list of heights")?;
        if x.windows(2).any(|w| !(w[0] < w[1])) {
            return bad("The positions must be in strictly increasing order, without repeats.");
        }
        let h: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
        let s: Vec<f64> = (0..n - 1).map(|i| (y[i + 1] - y[i]) / h[i]).collect();
        let ends = if ends == Ends::NotAKnot && n < 4 { None } else { Some(ends) };
        // Unknown slopes d_i solve a (nearly) tridiagonal system.
        let d = match ends {
            None if n == 2 => vec![s[0]; 2],
            None => {
                // One parabola through three points
                let a = (s[1] - s[0]) / (h[0] + h[1]);
                vec![s[0] - a * h[0], s[0] + a * h[0], s[1] + a * h[1]]
            }
            Some(e) => {
                let (mut lo, mut di, mut up, mut r) = (vec![0.0; n], vec![1.0; n], vec![0.0; n], vec![0.0; n]);
                for i in 1..n - 1 {
                    (lo[i], di[i], up[i]) = (h[i], 2.0 * (h[i - 1] + h[i]), h[i - 1]);
                    r[i] = 3.0 * (h[i] * s[i - 1] + h[i - 1] * s[i]);
                }
                let m = n - 1;
                match e {
                    Ends::Natural => {
                        (di[0], up[0], r[0]) = (2.0, 1.0, 3.0 * s[0]);
                        (di[m], lo[m], r[m]) = (2.0, 1.0, 3.0 * s[m - 1]);
                    }
                    Ends::Clamped(a, b) => (r[0], r[m]) = (a, b),
                    Ends::NotAKnot => {
                        let w = h[0] + h[1];
                        (di[0], up[0]) = (h[1], w);
                        r[0] = ((h[0] + 2.0 * w) * h[1] * s[0] + h[0] * h[0] * s[1]) / w;
                        let w = h[m - 1] + h[m - 2];
                        (di[m], lo[m]) = (h[m - 2], w);
                        r[m] = (h[m - 1] * h[m - 1] * s[m - 2] + (2.0 * w + h[m - 1]) * h[m - 2] * s[m - 1]) / w;
                    }
                }
                for i in 1..n {
                    let f = lo[i] / di[i - 1];
                    di[i] -= f * up[i - 1];
                    r[i] -= f * r[i - 1];
                }
                for i in (0..n).rev() {
                    r[i] = (r[i] - if i + 1 < n { up[i] * r[i + 1] } else { 0.0 }) / di[i];
                }
                r
            }
        };
        let c = (0..n - 1)
            .map(|i| {
                let t = (d[i] + d[i + 1] - 2.0 * s[i]) / h[i];
                [y[i], d[i], (s[i] - d[i]) / h[i] - t, t / h[i]]
            })
            .collect::<Vec<_>>();
        if !c.iter().flatten().all(|v| v.is_finite()) {
            return no(Kind::Undefined, "The points are too close together or too large for ordinary decimals.");
        }
        Ok(Spline { x: x.to_vec(), c })
    }
    pub fn range(&self) -> (f64, f64) {
        (self.x[0], self.x[self.x.len() - 1])
    }
    fn piece(&self, t: f64) -> Option<usize> {
        let (a, b) = self.range();
        (t >= a && t <= b).then(|| self.x.partition_point(|x| *x <= t).clamp(1, self.c.len()) - 1)
    }
    /// Value of the k-th derivative (k <= 3); None outside the data, where a spline knows nothing.
    pub fn derivative(&self, t: f64, k: usize) -> Option<f64> {
        let i = self.piece(t)?;
        let (c, u) = (&self.c[i], t - self.x[i]);
        Some(match k {
            0 => ((c[3] * u + c[2]) * u + c[1]) * u + c[0],
            1 => (3.0 * c[3] * u + 2.0 * c[2]) * u + c[1],
            2 => 6.0 * c[3] * u + 2.0 * c[2],
            3 => 6.0 * c[3],
            _ => 0.0,
        })
    }
    pub fn eval(&self, t: f64) -> Option<f64> {
        self.derivative(t, 0)
    }
    /// Integral of the spline over [a, b] inside the data range.
    pub fn integral(&self, a: f64, b: f64) -> Option<f64> {
        if a > b {
            return self.integral(b, a).map(|v| -v);
        }
        let (p, q) = (self.piece(a)?, self.piece(b)?);
        let prim = |i: usize, u: f64| {
            let c = &self.c[i];
            (((c[3] / 4.0 * u + c[2] / 3.0) * u + c[1] / 2.0) * u + c[0]) * u
        };
        Some(
            (p..=q)
                .map(|i| {
                    let l = if i == p { a } else { self.x[i] };
                    let r = if i == q { b } else { self.x[i + 1] };
                    prim(i, r - self.x[i]) - prim(i, l - self.x[i])
                })
                .sum(),
        )
    }
    /// Polynomial pieces: (start, end, coefficients of powers of t - start).
    pub fn pieces(&self) -> impl Iterator<Item = (f64, f64, [f64; 4])> + '_ {
        self.c.iter().enumerate().map(|(i, c)| (self.x[i], self.x[i + 1], *c))
    }
}

/// f(x) = sum c_k T_k(u) with u in [-1, 1] mapped from [a, b].
#[derive(Clone, Debug)]
pub struct Cheb {
    pub a: f64,
    pub b: f64,
    pub c: Vec<f64>,
    pub status: Status,
}
impl Cheb {
    /// Interpolate at n + 1 Chebyshev points, doubling n until the coefficients die out.
    pub fn fit(f: &dyn Fn(f64) -> f64, a: f64, b: f64, tol: f64) -> R<Cheb> {
        if !(a < b && a.is_finite() && b.is_finite()) {
            return bad("The range must be finite with its lower end first.");
        }
        let mut n = 16;
        while n <= 1 << 16 {
            let v: Vec<f64> = (0..=n).map(|k| f(0.5 * (a + b) + 0.5 * (b - a) * (std::f64::consts::PI * k as f64 / n as f64).cos())).collect();
            if !v.iter().all(|x| x.is_finite()) {
                return no(Kind::Undefined, "The function has no finite value somewhere in this range.");
            }
            // Cosine transform through an even extension
            let ext: Vec<C64> = (0..2 * n).map(|k| c64(v[if k <= n { k } else { 2 * n - k }], 0.0)).collect();
            let y = crate::fft::fft(&ext);
            let mut c: Vec<f64> = (0..=n).map(|k| y[k].re / n as f64 * if k == 0 || k == n { 0.5 } else { 1.0 }).collect();
            let top = c.iter().fold(0.0f64, |m, x| m.max(x.abs()));
            let tail = c[n - n / 8..].iter().fold(0.0f64, |m, x| m.max(x.abs()));
            if tail <= tol.max(4.0 * f64::EPSILON) * top || top == 0.0 {
                while c.len() > 1 && c.last().unwrap().abs() <= f64::EPSILON * top {
                    c.pop();
                }
                let status = Status::estimate(format!("The coefficients have died out: the last ones are about {:.0e} of the largest, which is the expected error.", if top > 0.0 { (tail / top).max(1e-16) } else { 0.0 }));
                return Ok(Cheb { a, b, c, status });
            }
            n *= 2;
        }
        no(Kind::NotConverged, "The function is not smooth enough on this range for a polynomial of reasonable size.")
    }
    pub fn eval(&self, x: f64) -> f64 {
        let u = ((x - self.a) - (self.b - x)) / (self.b - self.a);
        let (mut p, mut q) = (0.0, 0.0);
        for c in self.c[1..].iter().rev() {
            (p, q) = (2.0 * u * p - q + c, p);
        }
        u * p - q + self.c[0]
    }
    pub fn derivative(&self) -> Cheb {
        let n = self.c.len();
        let mut d = vec![0.0; n + 1];
        for k in (1..n).rev() {
            d[k - 1] = d[k + 1] + 2.0 * k as f64 * self.c[k];
        }
        d[0] *= 0.5;
        d.truncate((n - 1).max(1));
        let s = 2.0 / (self.b - self.a);
        Cheb { c: d.iter().map(|x| x * s).collect(), ..self.clone() }
    }
    /// Integral over the whole range.
    pub fn integral(&self) -> f64 {
        self.c.iter().enumerate().step_by(2).map(|(k, c)| 2.0 * c / (1.0 - (k * k) as f64)).sum::<f64>() * 0.5 * (self.b - self.a)
    }
    /// Real roots in the range: eigenvalues of the colleague matrix (degree up to 200). These are
    /// estimates: where the curve only touches zero, or nearly does, a root may be shown to half
    /// the usual number of digits, or shown although the curve just misses zero.
    pub fn roots(&self) -> R<Vec<f64>> {
        let mut c = self.c.clone();
        while c.len() > 1 && c[c.len() - 1] == 0.0 {
            c.pop();
        }
        let n = c.len() - 1;
        if n == 0 {
            return if c[0] == 0.0 { no(Kind::NoAnswer, "The function is zero everywhere on the range.") } else { Ok(vec![]) };
        }
        if n > 200 {
            return no(Kind::Budget, "The polynomial has too high a degree for this root finder.");
        }
        let m = Mat::from_fn(n, n, |i, j| {
            let base = if i == 0 { (j == 1) as u8 as f64 } else if i.abs_diff(j) == 1 { 0.5 } else { 0.0 };
            base - if i == n - 1 { c[j] / (if n == 1 { 1.0 } else { 2.0 } * c[n]) } else { 0.0 }
        });
        let d = self.derivative();
        let mut r: Vec<f64> = crate::eig::eig(&m)?
            .values
            .iter()
            .filter(|z| z.im.abs() < 1e-7 && z.re.abs() <= 1.0 + 1e-9)
            .map(|z| {
                let x = 0.5 * (self.a + self.b) + 0.5 * (self.b - self.a) * z.re.clamp(-1.0, 1.0);
                let s = self.eval(x) / d.eval(x);
                if s.is_finite() && s.abs() < 1e-6 * (self.b - self.a) { (x - s).clamp(self.a, self.b) } else { x }
            })
            .collect();
        r.sort_by(|a, b| a.total_cmp(b));
        // A double root splits into two that differ by rounding only.
        r.dedup_by(|b, a| *b - *a < 1e-7 * (self.b - self.a) && {
            *a = 0.5 * (*a + *b);
            true
        });
        Ok(r)
    }
}
