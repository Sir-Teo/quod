//! Machine-precision values for plotting and quadrature.
//!
//! Plain floating-point formulas watch their own cancellation; when their error estimate is poor,
//! or no quick formula applies, the rigorous evaluator is used at low precision instead.
use crate::{eval_with_budget, info, Arg};
use quod_num::Rat;
use std::f64::consts::{LN_2, PI};

/// A floating-point value with an estimate (not a proof) of its absolute error.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fast {
    pub value: f64,
    pub error: f64,
}
const EPS: f64 = 2.3e-16;
const GAMMA: f64 = 0.577_215_664_901_532_9;

/// Relative error `r` in units of rounding.
fn ok(v: f64, r: f64) -> Option<Fast> {
    Some(Fast { value: v, error: v.abs() * EPS * r })
}
/// Sum of a hypergeometric series with an error estimate from its largest terms.
fn series(a: &[f64], b: &[f64], z: f64) -> Option<Fast> {
    let (mut t, mut s, mut abs) = (1.0f64, 1.0f64, 1.0f64);
    for k in 0..500 {
        let k = k as f64;
        t *= a.iter().fold(z / (k + 1.0), |p, x| p * (x + k));
        t /= b.iter().fold(1.0, |p, x| p * (x + k));
        s += t;
        abs += t.abs() * (1.0 + 0.1 * k);
        if t.abs() <= 1e-17 * s.abs() && k > a.iter().chain(b).fold(0.0, |m, x| x.abs().max(m)) || t == 0.0 {
            return Some(Fast { value: s, error: EPS * 4.0 * abs });
        }
        if !s.is_finite() {
            return None;
        }
    }
    None
}
impl Fast {
    fn times(self, k: f64) -> Fast {
        let v = self.value * k;
        Fast { value: v, error: self.error * k.abs() + v.abs() * 4.0 * EPS }
    }
    fn plus(self, k: f64) -> Fast {
        let v = self.value + k;
        Fast { value: v, error: self.error + (k.abs() + v.abs()) * 2.0 * EPS }
    }
}
fn stirling(x: f64) -> f64 {
    const C: [f64; 7] = [1.0 / 12.0, -1.0 / 360.0, 1.0 / 1260.0, -1.0 / 1680.0, 1.0 / 1188.0, -691.0 / 360360.0, 1.0 / 156.0];
    C.iter().rev().fold(0.0, |s, c| s / (x * x) + c) / x
}
fn gamma(x: f64) -> Option<Fast> {
    if x == x.floor() && x > 0.0 && x < 23.0 {
        return ok((1..x as u64).fold(1.0, |p, k| p * k as f64), 0.0);
    }
    if x < 0.5 {
        let s = sin_pi(x);
        return if s == 0.0 { None } else { ok(PI / (s * gamma(1.0 - x)?.value), 40.0) };
    }
    if x > 171.6 {
        return None;
    }
    let (mut y, mut d) = (x, 1.0);
    while y < 13.0 {
        d *= y;
        y += 1.0;
    }
    // Two half powers avoid overflow.
    let h = y.powf(y / 2.0 - 0.25);
    ok(h * (-y).exp() * h * (2.0 * PI).sqrt() * stirling(y).exp() / d, 30.0)
}
/// sin(pi x) with exact reduction.
fn sin_pi(x: f64) -> f64 {
    let r = x - 2.0 * (x / 2.0).round();
    if r.abs() <= 0.5 { (PI * r).sin() } else { (PI * (r.signum() - r)).sin() }
}
fn lgamma(x: f64) -> Option<Fast> {
    if x <= 0.0 {
        return None;
    }
    let (mut y, mut d) = (x, 1.0);
    while y < 13.0 {
        d *= y;
        y += 1.0;
    }
    let (a, b) = ((y - 0.5) * y.ln() - y + 0.5 * (2.0 * PI).ln() + stirling(y), f64::ln(d));
    Some(Fast { value: a - b, error: EPS * 4.0 * (y * y.ln() + b.abs()) })
}
fn digamma(x: f64) -> Option<Fast> {
    if x < 0.5 {
        let (s, c) = (sin_pi(x), sin_pi(x + 0.5));
        let (a, b) = (digamma(1.0 - x)?, PI * c / s);
        return if s == 0.0 { None } else { Some(Fast { value: a.value - b, error: a.error + b.abs() * 20.0 * EPS }) };
    }
    let (mut y, mut s) = (x, 0.0);
    while y < 13.0 {
        s += 1.0 / y;
        y += 1.0;
    }
    const C: [f64; 7] = [1.0 / 12.0, -1.0 / 120.0, 1.0 / 252.0, -1.0 / 240.0, 1.0 / 132.0, -691.0 / 32760.0, 1.0 / 12.0];
    let t = C.iter().rev().fold(0.0, |s, c| s / (y * y) + c) / (y * y);
    Some(Fast { value: y.ln() - 0.5 / y - t - s, error: 20.0 * EPS * (1.0 + s + y.ln()) })
}
/// e^z z^-a-free asymptotic sum of z^a U(a, b, z) for z > 0.
fn u_star(a: f64, a1: f64, z: f64) -> Option<Fast> {
    let (mut t, mut s) = (1.0f64, 1.0f64);
    for k in 0..200 {
        let k = k as f64;
        let n = -t * (a + k) * (a1 + k) / ((k + 1.0) * z);
        if n.abs() >= t.abs() && k > a1.abs() {
            return None;
        }
        t = n;
        s += t;
        if t.abs() < 1e-17 {
            return ok(s, 8.0);
        }
    }
    None
}
fn erfc_pos(x: f64) -> Option<Fast> {
    if x < 1.0 {
        return Some(erf(x)?.times(-1.0).plus(1.0));
    }
    // Continued fraction (DLMF 7.9.1), evaluated from the bottom.
    let n = 20 + (400.0 / (x * x)) as i32;
    let f = (1..=n).rev().fold(0.0, |f, k| k as f64 / 2.0 / (x + f));
    // e^(-x^2) with the rounding error of x^2 put back
    let h = (x * 4096.0).round() / 4096.0;
    ok((-h * h).exp() * (-(x - h) * (x + h)).exp() / PI.sqrt() / (x + f), 30.0)
}
fn erf(x: f64) -> Option<Fast> {
    if x.abs() > 1.5 {
        return Some(erfc_pos(x.abs())?.times(-1.0).plus(1.0).times(x.signum()));
    }
    Some(series(&[1.0], &[1.5], x * x)?.times(2.0 * x * (-x * x).exp() / PI.sqrt()))
}
fn ei(x: f64) -> Option<Fast> {
    if x < -1.0 {
        // -E1(-x) by its continued fraction
        let y = -x;
        let n = 20 + (300.0 / y) as i32;
        let f = (1..=n).rev().fold(0.0, |f, k| { let k = k as f64; k / (1.0 + k / (y + f)) });
        return ok(-(x.exp()) / (y + f), 30.0);
    }
    if x > 40.0 {
        // All terms positive, so the smallest one measures the error.
        let (mut t, mut s) = (1.0, 1.0);
        for k in 1..60 {
            t *= k as f64 / x;
            s += t;
            if t < 1e-17 {
                break;
            }
        }
        return Some(Fast { value: x.exp() / x * s, error: x.exp() / x * (t + x * EPS * 2.0) });
    }
    Some(series(&[1.0, 1.0], &[2.0, 2.0], x)?.times(x).plus(GAMMA + x.abs().ln()))
}
/// Hankel sums (P, Q) with J = c (P cos w - Q sin w), Y = c (P sin w + Q cos w).
fn hankel(nu: f64, x: f64) -> Option<(f64, f64, f64)> {
    let m = 4.0 * nu * nu;
    let (mut t, mut p, mut q) = (1.0f64, 1.0f64, 0.0f64);
    for k in 1..100 {
        let kf = k as f64;
        let n = t * (m - (2.0 * kf - 1.0).powi(2)) / (kf * 8.0 * x);
        if n.abs() >= t.abs() && kf > nu.abs() {
            return None;
        }
        t = n;
        match k % 4 {
            1 => q += t,
            2 => p -= t,
            3 => q -= t,
            _ => p += t,
        }
        if t.abs() < 1e-17 {
            // cos(x - nu pi/2 - pi/4): the phase costs x * eps
            return Some((p, q, x - (nu / 2.0 + 0.25) * PI));
        }
    }
    None
}
fn bessel(kind: char, nu: f64, x: f64) -> Option<Fast> {
    let int = nu == nu.floor();
    if x < 0.0 && !int || matches!(kind, 'Y' | 'K') && x <= 0.0 {
        return None;
    }
    if int && nu < 0.0 {
        let s = if matches!(kind, 'J' | 'Y') && nu % 2.0 != 0.0 { -1.0 } else { 1.0 };
        return Some(bessel(kind, -nu, x)?.times(s));
    }
    let ax = x.abs();
    let flip = if x < 0.0 && nu % 2.0 != 0.0 { -1.0 } else { 1.0 };
    match kind {
        'J' | 'Y' => {
            if let Some((p, q, w)) = hankel(nu, ax) {
                let c = (2.0 / (PI * ax)).sqrt();
                let (s, k) = w.sin_cos();
                let v = if kind == 'J' { p * k - q * s } else { p * s + q * k };
                return Some(Fast { value: c * v * flip, error: c * EPS * (8.0 + ax + nu.abs()) });
            }
        }
        'K' => return u_star(nu + 0.5, 0.5 - nu, 2.0 * x).map(|s| s.times((PI / (2.0 * x)).sqrt() * (-x).exp())),
        _ => {}
    }
    if kind == 'Y' || nu.abs() > 100.0 {
        return None;
    }
    let g = gamma(nu + 1.0)?;
    let s = if kind == 'J' { -1.0 } else { 1.0 };
    let f = series(&[], &[nu + 1.0], s * x * x / 4.0)?;
    let mut r = f.times((ax / 2.0).powf(nu) / g.value * flip);
    r.error += r.value.abs() * 30.0 * EPS;
    Some(r)
}
fn agm(mut a: f64, mut b: f64) -> (f64, f64) {
    let (mut s, mut w) = (0.0, 1.0);
    for _ in 0..40 {
        let c = (a - b) / 2.0;
        s += w * c * c;
        w *= 2.0;
        (a, b) = ((a + b) / 2.0, (a * b).sqrt());
        if c.abs() <= 1e-17 * a {
            break;
        }
    }
    (a, s)
}
fn zeta(s: f64) -> Option<Fast> {
    if s < 0.0 {
        let t = 1.0 - s;
        let g = gamma(t)?;
        return Some(zeta(t)?.times(2.0 * (2.0 * PI).powf(-t) * sin_pi(s / 2.0) * g.value).widen(40.0));
    }
    if (s - 1.0).abs() < 1e-3 {
        return None;
    }
    if s > 60.0 {
        return ok(1.0 + (-s * LN_2).exp(), 2.0);
    }
    // Euler-Maclaurin with N = 12
    const B: [f64; 8] = [
        1.0 / 12.0, -1.0 / 720.0, 1.0 / 30240.0, -1.0 / 1209600.0, 1.0 / 47900160.0, -691.0 / 1307674368000.0,
        1.0 / 74724249600.0, -3617.0 / 10670622842880000.0,
    ];
    let n = 12.0f64;
    let p = n.powf(-s);
    let mut v = (1..12).map(|k| (k as f64).powf(-s)).sum::<f64>() + p * (n / (s - 1.0) + 0.5);
    let mut u = s / n * p;
    for (k, b) in B.iter().enumerate() {
        v += b * u;
        let k = 2.0 * k as f64 + 1.0;
        u *= (s + k) * (s + k + 1.0) / (n * n);
    }
    Some(Fast { value: v, error: EPS * 30.0 * (1.0 + v.abs() + 1.0 / (s - 1.0).abs()) })
}
impl Fast {
    fn widen(self, r: f64) -> Fast {
        Fast { value: self.value, error: self.error + self.value.abs() * r * EPS }
    }
}
fn lambert(k: f64, z: f64) -> Option<Fast> {
    let lo = -1.0 / std::f64::consts::E;
    if z < lo + 1e-6 || k == -1.0 && z >= 0.0 || k != 0.0 && k != -1.0 {
        return None;
    }
    let mut w = if k == 0.0 {
        if z < 3.0 { z.ln_1p() * 0.8 } else { let l = z.ln(); l - l.ln() }
    } else {
        let l = (-z).ln();
        if z < -0.25 { -1.0 - (2.0 * (z - lo) * std::f64::consts::E).sqrt() } else { l - (-l).ln() }
    };
    for _ in 0..60 {
        let g = w - z * (-w).exp();
        let w1 = w + 1.0;
        let d = g / (w1 - (w + 2.0) * g / (2.0 * w1));
        w -= d;
        if d.abs() <= 4.0 * EPS * w.abs() {
            break;
        }
    }
    if (k == 0.0) != (w > -1.0) { None } else { ok(w, 10.0 + 10.0 / (1.0 + w).abs()) }
}
fn quick(name: &str, a: &[f64]) -> Option<Fast> {
    match (name, a) {
        ("Gamma", [x]) => gamma(*x),
        ("Factorial", [x]) => gamma(x + 1.0).map(|v| v.widen(4.0 + 4.0 * x.abs())),
        ("LogGamma", [x]) => lgamma(*x),
        ("PolyGamma", [x]) => digamma(*x),
        ("Beta", [x, y]) if *x > 0.0 && *y > 0.0 && x + y < 170.0 => Some(gamma(*x)?.times(gamma(*y)?.value / gamma(x + y)?.value).widen(90.0)),
        ("Erf", [x]) => erf(*x),
        ("Erfc", [x]) => if *x < 0.0 { Some(erfc_pos(-x)?.times(-1.0).plus(2.0)) } else { erfc_pos(*x) },
        ("Erfi", [x]) if x.abs() < 5.0 => Some(series(&[0.5], &[1.5], x * x)?.times(2.0 * x / PI.sqrt())),
        ("ExpIntegralEi", [x]) if *x != 0.0 => ei(*x),
        ("LogIntegral", [x]) if *x > 0.0 && *x != 1.0 => ei(x.ln()).map(|v| v.widen(4.0)),
        ("SinIntegral", [x]) => Some(series(&[0.5], &[1.5, 1.5], -x * x / 4.0)?.times(*x)),
        ("CosIntegral", [x]) if *x > 0.0 => {
            let q = -x * x / 4.0;
            Some(series(&[1.0, 1.0], &[2.0, 2.0, 1.5], q)?.times(q).plus(GAMMA + x.ln()))
        }
        ("Zeta", [s]) => zeta(*s),
        ("BesselJ", [n, x]) => bessel('J', *n, *x),
        ("BesselY", [n, x]) => bessel('Y', *n, *x),
        ("BesselI", [n, x]) => bessel('I', *n, *x),
        ("BesselK", [n, x]) => bessel('K', *n, *x),
        ("AiryAi", [x]) if *x > 4.0 => {
            let t = 2.0 / 3.0 * x * x.sqrt();
            Some(u_star(5.0 / 6.0, 1.0 / 6.0, 2.0 * t)?.times((-t).exp() / (2.0 * PI.sqrt() * x.sqrt().sqrt())).widen(4.0 * t))
        }
        ("AiryAi" | "AiryBi", [x]) if x.abs() < 3.0 => {
            let q = x * x * x / 9.0;
            let u = series(&[], &[2.0 / 3.0], q)?.times(0.355_028_053_887_817_24);
            let v = series(&[], &[4.0 / 3.0], q)?.times(0.258_819_403_792_806_8 * x);
            let k = if name == "AiryAi" { (1.0, -1.0) } else { (3f64.sqrt(), 1.0) };
            Some(Fast { value: (u.value + k.1 * v.value) * k.0, error: (u.error + v.error) * k.0 })
        }
        ("Hypergeometric0F1", [b, z]) if *b > 0.0 => series(&[], &[*b], *z),
        ("Hypergeometric1F1", [a, b, z]) if *b > 0.0 => {
            if *z < 0.0 { Some(series(&[b - a], &[*b], -z)?.times(z.exp())) } else { series(&[*a], &[*b], *z) }
        }
        ("Hypergeometric2F1", [a, b, c, z]) if *c > 0.0 && z.abs() < 0.8 => series(&[*a, *b], &[*c], *z),
        ("EllipticK", [m]) if *m < 1.0 => ok(PI / 2.0 / agm(1.0, (1.0 - m).sqrt()).0, 10.0 + 1.0 / (1.0 - m)),
        ("EllipticE", [m]) if *m < 0.99 => {
            let (g, s) = agm(1.0, (1.0 - m).sqrt());
            let v = PI / 2.0 / g * (1.0 - m / 2.0 - s);
            Some(Fast { value: v, error: EPS * 20.0 * (1.0 + m.abs()) * (1.0 + PI / 2.0 / g) })
        }
        ("ProductLog", [z]) => lambert(0.0, *z),
        ("ProductLog", [k, z]) => lambert(*k, *z),
        ("PolyLog", [s, z]) if z.abs() <= 0.5 && *s >= 0.0 => {
            let (mut t, mut v) = (1.0, 0.0);
            for k in 1..60 {
                t *= z;
                v += t * (k as f64).powf(-s);
            }
            Some(Fast { value: v, error: EPS * 20.0 * z.abs() })
        }
        _ => None,
    }
}
/// A real function at real floating-point arguments, for plots and quadrature. The error is an
/// estimate. `None` where the function is undefined, not real, or out of range.
pub fn fast(name: &str, args: &[f64]) -> Option<Fast> {
    let f = info(name)?;
    if !f.arity.contains(&args.len()) || args.iter().any(|x| !x.is_finite()) {
        return None;
    }
    if let Some(v) = quick(f.name, args) {
        // Below 1e-290 the formula may have underflowed.
        if v.value.is_finite() && v.value.abs() > 1e-290 && v.error <= 1e-12 * v.value.abs() {
            return Some(v);
        }
    }
    let q: Vec<Arg> = args.iter().map(|x| Rat::from_f64(*x).map(Arg::Exact)).collect::<Option<_>>()?;
    let v = eval_with_budget(f.name, &q, 16, 40_000_000).ok()?;
    let x = v.re.to_f64();
    // The smallest float is added because tiny values are rounded to a multiple of it.
    let e = if v.re.is_zero() { 0.0 } else { x.abs() * EPS + 5e-324 };
    if !v.is_real() || !x.is_finite() { None } else { Some(Fast { value: x, error: e }) }
}
