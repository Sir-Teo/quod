//! The gamma function and its relatives, and the zeta functions.
use crate::hyper::{pfq, touches_int, u_star};
use crate::Mag;
use crate::ball::*;
use crate::{exhausted, prec, Complex};
use quod_num::{Int, Rat};

type C = Complex;

/// B_2k as a ball.
fn bern(k: usize) -> Real {
    bernoulli(k).as_ref().and_then(|b| b.get(k - 1)).map_or(Real::unknown(), |(n, d)| Real::ratio(n, d))
}
/// z (z+1) ... (z+n-1)
fn rising(z: &C, n: i64) -> C {
    // (z+k)(z+k+1) = z^2 + (2k+1) z + k(k+1) saves half of the full products.
    let (z2, mut r, mut k) = (z.sqr(), C::one(), 0);
    while k + 1 < n && !exhausted() {
        r = &r * &(&z2 + &z.mul_i(2 * k + 1)).add_i(k * (k + 1));
        k += 2;
    }
    if k < n && !exhausted() { &r * &z.add_i(k) } else { r }
}
/// How far to shift z to the right so that Stirling's series reaches the working precision.
fn shift(z: &C) -> i64 {
    let (x, y) = z.to_f64();
    let want = 0.17 * prec() as f64 + 4.0;
    let eff = |x: f64| x.hypot(y) * ((1.0 + x / x.hypot(y)) / 2.0).sqrt();
    if x > want || !x.is_finite() || !y.is_finite() {
        return 0;
    }
    let mut n = (-x).ceil().max(0.0);
    while x + n < 0.5 || eff(x + n) < want {
        n += 1.0 + (want / 64.0).floor();
    }
    n as i64
}
/// log Gamma(z) - ((z - 1/2) log z - z + log(2 pi)/2) = sum B_2k / (2k (2k-1) z^(2k-1)).
/// After n terms the error is at most the next term times sec(arg(z)/2)^(2n) (DLMF 5.11(ii)).
fn stirling(z: &C) -> C {
    let p = prec() as f64;
    let real = z.is_real();
    if !z.re.is_pos() {
        return C::unknown();
    }
    // sec^2(arg/2) = 2|z| / (|z| + Re z)
    let sec2 = if real { Mag::pow2(0) } else { z.abs_up().shl(1).div((&z.abs() + &z.re).abs_low()) };
    let zi = z.inv();
    let zi2 = zi.sqr();
    let (mut s, mut pw, mut sec, mut best) = (C::zero(), zi, sec2, Mag::INF);
    for k in 1usize.. {
        let kk = 2 * k as i64;
        let t = pw.scale(&bern(k)).div_i(kk * (kk - 1));
        let e = t.abs_up().mul(sec);
        if e.log2() < -p || e > best.shl(3) || exhausted() {
            return s.plus_error_like(e, real);
        }
        best = best.min(e);
        s = &s + &t;
        pw = &pw * &zi2;
        sec = sec.mul(sec2);
    }
    s
}
/// log Gamma for Re z large enough (no shift).
fn lgamma_far(z: &C) -> C {
    let half = C::frac(1, 2);
    let l = pi().mul_2k(1).ln().mul_2k(-1);
    let m = &(&(z - &half) * &z.ln()) - z;
    &(&m + &C::real(l)) + &stirling(z)
}
fn gamma_right(z: &C, inverse: bool) -> C {
    if !z.is_finite() {
        return C::unknown();
    }
    let n = shift(z);
    let zn = z.add_i(n);
    // The logarithm needs log2 |log Gamma| extra bits.
    let e = (zn.abs_up().log2().max(0.0) * 1.1) as usize + 8;
    let g = with_prec(prec() + e, || lgamma_far(&zn));
    let r = rising(z, n);
    if inverse { &r * &(-g).exp() } else { &g.exp() / &r }
}
/// 1/Gamma(z), entire: fine at and around the poles of Gamma.
pub fn rgamma(z: &C) -> C {
    if z.is_real() && z.re.as_int().is_some_and(|n| n.signum() <= 0) {
        return C::zero();
    }
    if z.re.to_f64() >= 0.5 {
        return gamma_right(z, true);
    }
    // 1/Gamma(z) = sin(pi z) Gamma(1 - z) / pi
    let s = z.sin_cos_pi().0;
    &(&s * &gamma_right(&(&C::one() - z), false)) / &C::real(pi())
}
pub fn gamma(z: &C) -> C {
    if let Some(n) = z.as_i64().filter(|n| (1..=300).contains(n)) {
        return C::real(Real::int(&Int::factorial(n as u64 - 1)));
    }
    if z.re.to_f64() >= 0.5 { gamma_right(z, false) } else { rgamma(z).inv() }
}
/// Gamma of a rational number with a small denominator, for high precision: with s in [1, 2),
/// Gamma(s) = N^s e^-N sum_k N^k / (s (s+1) ... (s+k)) + Gamma(s, N), and Gamma(s, N) <= (N+1) e^-N.
pub fn gamma_rational(r: &Rat) -> C {
    let (Some(b), Some(m)) = (r.den().to_i64().filter(|b| *b < 1 << 20), (r.floor() - Int::ONE).to_i64().filter(|m| m.abs() < 1 << 20)) else {
        return gamma(&C::real(Real::rat(r)));
    };
    let s = r - &Rat::from(m);
    let Some(a) = s.num().to_i64() else { return C::unknown() };
    let g = with_prec(prec() + 24, || {
        let n = (prec() as f64 * 0.6932) as i64 + 16;
        let kmax = 4 * n;
        let [p, q, t] = split_sum(1, kmax, &|k| (Int::from(n * b), Int::from(a + k * b)));
        let sum = (&t / &q).add_i(1).plus_error(p.abs_up().div(q.abs_low())).mul_i(b).div_i(a);
        let nr = Real::from(n);
        let e = Real::from(-n).exp();
        let g = &(&(&nr.ln() * &Real::rat(&s)).exp() * &e) * &sum;
        g.plus_error(nr.add_i(1).abs_up().mul(e.abs_up()))
    });
    // Gamma(r) = Gamma(s) (s)_m, or Gamma(s) / (r)_{-m}
    let step = |x: i64, n: i64| if n == 0 { Real::one() } else {
        let [p, _, _] = split_sum(0, n, &|k| (Int::from(x + k * b), Int::ONE));
        &p / &Real::from(b).powi(n)
    };
    let Some(ar) = r.num().to_i64() else { return C::unknown() };
    C::real(if m >= 0 { &g * &step(a, m) } else { &g / &step(ar, -m) })
}
/// Principal log Gamma: analytic off the negative axis, where it is continuous from above.
pub fn lgamma(z: &C) -> C {
    if z.is_real() && z.re.is_pos() || z.re.to_f64() >= 0.5 {
        let n = shift(z);
        let zn = z.add_i(n);
        let f = lgamma_far(&zn);
        if n == 0 {
            return f;
        }
        let l = rising(z, n).ln();
        if z.is_real() {
            return &f - &l;
        }
        // The sum of the arguments differs from the argument of the product by a multiple of 2 pi.
        let (x, y) = z.to_f64();
        let sum: f64 = (0..n).map(|k| y.atan2(x + k as f64)).sum();
        let turns = (sum - l.im.to_f64()) / std::f64::consts::TAU;
        if (turns - turns.round()).abs() > 0.01 {
            return C::unknown();
        }
        return &(&f - &l) - &C::new(Real::zero(), pi().mul_i(2 * turns.round() as i64));
    }
    match z.im.sign() {
        None => C::unknown(),
        Some(-1) => lgamma(&z.conj()).conj(),
        _ => {
            // For Im z >= 0: sin(pi z) = (i/2) e^(-i pi z) (1 - e^(2 pi i z)), and the last factor
            // has positive real part, so its principal logarithm is the analytic one.
            let ipz = z.scale(&pi()).mul_im();
            let q = if z.im.to_f64() > 0.1 {
                &C::one() - &ipz.mul_2k(1).exp()
            } else {
                // The same, -2i sin(pi z) e^(i pi z), without cancellation near integers.
                let (s, c) = z.sin_cos_pi();
                -(&s * &(&c + &s.mul_im())).mul_im().mul_2k(1)
            };
            let ls = &(&-ipz + &C::new(-ln2(), pi().mul_2k(-1))) + &q.ln();
            &(&C::real(pi().ln()) - &ls) - &lgamma(&(&C::one() - z))
        }
    }
}
/// digamma(z) = log z - 1/(2z) - sum B_2k / (2k z^2k). The Euler-Maclaurin remainder
/// int |B_2n| / |z+t|^(2n+1) dt is at most (pi/2) |B_2n| |z|^(-2n) when Re z >= 0, that is
/// pi n times the last term used.
pub fn digamma(z: &C) -> C {
    if !z.is_finite() {
        return C::unknown();
    }
    if z.re.to_f64() < 0.5 {
        // digamma(z) = digamma(1 - z) - pi cot(pi z)
        let (s, c) = z.sin_cos_pi();
        return &digamma(&(&C::one() - z)) - &(&c / &s).scale(&pi());
    }
    let p = prec() as f64;
    let real = z.is_real();
    let (x, y) = z.to_f64();
    let want = 0.17 * p + 4.0;
    let n = if x.hypot(y) >= want { 0 } else { (want - x).ceil().max(0.0) as i64 };
    // sum 1/(z + k) as one fraction
    let (mut a, mut b) = (C::zero(), C::one());
    for k in 0..n {
        let w = z.add_i(k);
        a = &(&a * &w) + &b;
        b = &b * &w;
        if exhausted() {
            return C::unknown();
        }
    }
    let z = &z.add_i(n);
    if !z.re.is_pos() {
        return C::unknown();
    }
    let mut s = &(&z.ln() - &z.mul_2k(1).inv()) - &(&a / &b);
    let zi2 = z.sqr().inv();
    let mut pw = zi2.clone();
    let mut best = Mag::INF;
    for k in 1usize.. {
        let t = pw.scale(&bern(k)).div_i(2 * k as i64);
        s = &s - &t;
        let e = t.abs_up().mul(Mag::from_f64(3.1416 * k as f64));
        if e.log2() < -p || e > best.shl(3) || exhausted() {
            return s.plus_error_like(e, real);
        }
        best = best.min(e);
        pw = &pw * &zi2;
    }
    s
}
/// The m-th derivative of digamma, m >= 1: (-1)^(m+1) m! zeta(m + 1, z).
pub fn polygamma(m: i64, z: &C) -> C {
    let v = &C::real(Real::int(&Int::factorial(m as u64))) * &hurwitz(&C::from(m + 1), z);
    if m % 2 == 0 { -v } else { v }
}
/// Gamma(a) Gamma(b) / Gamma(a + b)
pub fn beta(a: &C, b: &C) -> C {
    &(&gamma(a) * &gamma(b)) * &rgamma(&(a + b))
}

/// k^-s for k = 1..n; only primes need an exponential. Calls `f` with each value.
pub fn powers(s: &C, n: usize, mut f: impl FnMut(usize, &C)) -> bool {
    if let Some(m) = s.as_i64().filter(|m| m.unsigned_abs() < 100_000) {
        for k in 1..=n {
            // Exact power below, one division.
            let q = Real::from(k as i64).powi(m.abs());
            f(k, &C::real(if m > 0 { q.inv() } else { q }));
            if exhausted() {
                return false;
            }
        }
        return true;
    }
    let mut lp = vec![0usize; n + 1];
    let mut v: Vec<C> = Vec::with_capacity(n / 2 + 1);
    v.push(C::zero());
    for k in 1..=n {
        let x = if k == 1 {
            C::one()
        } else if lp[k] == 0 {
            (k * k..=n).step_by(k).for_each(|j| if lp[j] == 0 { lp[j] = k });
            (-(s * &C::real(Real::from(k as i64).ln()))).exp()
        } else {
            &v[lp[k]] * &v[k / lp[k]]
        };
        f(k, &x);
        // Cofactors never exceed n/2.
        if k <= n / 2 {
            v.push(x);
        }
        if exhausted() {
            return false;
        }
    }
    true
}
/// Hurwitz zeta(s, a) = sum (a + k)^-s, continued to all s != 1, by Euler-Maclaurin summation.
///
/// With w = a + N, x = Re w > 0 and T the last Bernoulli term used (index M), the remainder
/// int B_2M(t)/(2M)! (s)_2M (w+t)^(-s-2M) dt is at most
///   |w^-s| |T| |s+2M-1|/(Re s+2M-1) (|w|/x)^(Re s+2M-1) e^(2 |Im s| |arg w|).
/// Compare Johansson, "Rigorous high-precision computation of the Hurwitz zeta function" (2014).
pub fn hurwitz(s: &C, a: &C) -> C {
    let p = prec() as f64;
    let real = s.is_real() && a.is_real() && (a.re.is_pos() || s.as_i64().is_some());
    let (sig, tau) = s.to_f64();
    let (ax, ay) = a.to_f64();
    if !(sig.abs() + tau.abs() + ay.abs() < 1e7) || ax < -1e7 {
        return C::unknown();
    }
    let mut n = (0.12 * p + 2.0 + 0.3 * tau.abs() + 0.2 * (-sig).max(0.0)).max(2.0 * ay.abs()) - ax.min(0.0).floor();
    if sig > 1.5 && ax >= 0.0 {
        n = n.min((p / sig).exp2() + 3.0);
    }
    if ax > n {
        n = 0.0;
    }
    let mut n = n as i64;
    let mut done = 0i64;
    let mut sum = C::zero();
    let is_one = a.as_i64() == Some(1);
    for _ in 0..6 {
        if is_one {
            sum = C::zero();
            if !powers(s, n as usize, |_, v| sum = &sum + v) {
                return C::unknown();
            }
        } else {
            for k in done..n {
                sum = &sum + &a.add_i(k).pow(&-s);
                if exhausted() {
                    return C::unknown();
                }
            }
        }
        done = n;
        let w = a.add_i(n);
        if let Some(t) = em_tail(s, &w, real, sum.abs_up().log2()) {
            return &sum + &t;
        }
        n = 2 * n + 10;
    }
    C::unknown()
}
fn em_tail(s: &C, w: &C, real: bool, scale: f64) -> Option<C> {
    let p = prec() as f64;
    if !w.re.is_pos() {
        return None;
    }
    let ws = w.pow(&-s);
    let wi = w.inv();
    let wi2 = wi.sqr();
    let turn = if real { Mag::pow2(0) } else {
        let arg = w.im.abs_up().div(w.re.abs_low());
        Mag::pow2(0).add(s.im.abs_up().mul(arg).shl(1).expm1())
    };
    let skew = if w.is_real() { Mag::pow2(0) } else { w.abs_up().div(w.re.abs_low()) };
    let head = &(w / &s.add_i(-1)) + &C::frac(1, 2);
    let (mut acc, mut u) = (head, (s * &wi).mul_2k(-1)); // u = (s)_{2k-1} / ((2k)! w^(2k-1))
    let wl = ws.abs_up().log2();
    let mut best = Mag::INF;
    for k in 1i64.. {
        let t = u.scale(&bern(k as usize));
        acc = &acc + &t;
        let low = s.re.add_i(2 * k - 1);
        if exhausted() || !t.is_finite() {
            return None;
        }
        if low.is_pos() {
            let e = t.abs_up().mul(s.add_i(2 * k - 1).abs_up().div(low.abs_low())).mul(turn);
            let e = if w.is_real() { e } else { e.mul(skew.pow(low.abs_up().f64().ceil() as u64 + 1)) };
            if e.log2() < -p + (scale - wl).max(acc.abs_up().log2()) || e.is_zero() {
                return Some(&ws * &acc.plus_error_like(e, real));
            }
            if e > best.shl(6) {
                return None;
            }
            best = best.min(e);
        }
        u = &(&(&u * &s.add_i(2 * k - 1)) * &s.add_i(2 * k)) * &wi2;
        u = u.div_i((2 * k + 1) * (2 * k + 2));
    }
    None
}
/// Riemann zeta.
pub fn zeta(s: &C) -> C {
    if s.as_i64() == Some(3) {
        return C::real(zeta3());
    }
    if let Some(n) = s.as_i64() {
        if n > 0 && n % 2 == 0 && n < 400 {
            // |B_n| (2 pi)^n / (2 n!)
            let v = &(&bern(n as usize / 2).abs() * &pi().mul_2k(1).powi(n)) / &Real::int(&Int::factorial(n as u64));
            return C::real(v.mul_2k(-1));
        }
        if n <= 0 && n > -4000 {
            return C::real(match n {
                0 => Real::frac(-1, 2),
                _ if n % 2 == 0 => Real::zero(),
                _ => bern((1 - n) as usize / 2).div_i(n - 1),
            });
        }
    }
    let low = s.re.abs_low();
    if s.re.is_pos() && low.log2() > (prec() as f64 + 8.0).log2() {
        // The rest of the sum is below 2^(1 - Re s).
        return C::one().plus_error_like(Mag::pow2(1 - low.f64().min(1e15) as i64), s.is_real());
    }
    if s.re.to_f64() < 0.0 {
        // 2 (2 pi)^(s-1) sin(pi s/2) Gamma(1-s) zeta(1-s)
        let t = &C::one() - s;
        let f = (-(&t * &C::real(pi().mul_2k(1).ln()))).exp().mul_2k(1);
        return &(&f * &s.mul_2k(-1).sin_cos_pi().0) * &(&gamma(&t) * &zeta(&t));
    }
    hurwitz(s, &C::one())
}
/// Dirichlet eta: (1 - 2^(1-s)) zeta(s).
pub fn eta(s: &C) -> C {
    if s.as_i64() == Some(1) {
        return C::real(ln2());
    }
    let f = &C::one() - &C::from(2).pow(&(&C::one() - s));
    &f * &zeta(s)
}
/// Dirichlet beta: 4^-s (zeta(s, 1/4) - zeta(s, 3/4)).
pub fn dirichlet_beta(s: &C) -> C {
    match s.as_i64() {
        Some(1) => return C::real(pi().mul_2k(-2)),
        Some(2) => return C::real(catalan()),
        _ => {}
    }
    if s.re.to_f64() < -4.0 {
        // beta(1 - t) = (2/pi)^t sin(pi t/2) Gamma(t) beta(t)
        let t = &C::one() - s;
        let f = (&t * &C::real(&ln2() - &pi().ln())).exp();
        return &(&f * &t.mul_2k(-1).sin_cos_pi().0) * &(&gamma(&t) * &dirichlet_beta(&t));
    }
    &C::from(4).pow(&-s) * &(&hurwitz(s, &C::frac(1, 4)) - &hurwitz(s, &C::frac(3, 4)))
}

/// Upper incomplete gamma Gamma(a, z), principal branch.
pub fn gamma_upper(a: &C, z: &C) -> C {
    if z.is_zero() {
        return if a.re.is_pos() { gamma(a) } else { C::unknown() };
    }
    let real = a.is_real() && z.is_real() && (z.re.is_pos() || a.as_i64().is_some_and(|n| n > 0));
    // e^-z z^a U(1, 1+a, z)
    if let Some(u) = u_star(&C::one(), &a.add_i(1), z) {
        return (&(&(-z).exp() * &z.pow(&a.add_i(-1))) * &u).real_if(real);
    }
    if let Some(n) = a.as_i64().filter(|n| *n <= 0) {
        return gamma_upper_neg(-n, z).real_if(real);
    }
    if touches_int(a) && !a.is_exact() && a.re.to_f64() < 0.5 {
        return C::unknown();
    }
    (&gamma(a) - &gamma_lower(a, z)).real_if(real)
}
/// Lower incomplete gamma z^a/a e^-z 1F1(1; a+1; z).
pub fn gamma_lower(a: &C, z: &C) -> C {
    if z.is_zero() {
        return C::zero();
    }
    let f = &z.pow(a) / a;
    if z.re.is_neg() {
        return &f * &pfq(&[a.clone()], &[a.add_i(1)], &-z);
    }
    &(&f * &(-z).exp()) * &pfq(&[C::one()], &[a.add_i(1)], z)
}
/// Gamma(-n, z) for n >= 0 (DLMF 8.4.15).
fn gamma_upper_neg(n: i64, z: &C) -> C {
    // (-1)^n/n! (digamma(n+1) - log z) - z^-n sum_{k != n} (-z)^k / (k! (k-n))
    if n > 100_000 {
        return C::unknown();
    }
    let f = Real::int(&Int::factorial(n as u64));
    let h = harmonic(n);
    let m = -z;
    let (mut t, mut s) = (C::one(), C::zero());
    for k in 0..n {
        s = &s + &t.div_i(k - n);
        t = &(&t * &m) / &C::from(k + 1);
    }
    // Beyond k = n: (-z)^(n+1)/(n+1)! sum_j (-z)^j (1)_j / ((n+2)_j (j+1)), and 1/(j+1) = (1)_j/(2)_j.
    let t = &(&t * &m) / &C::from(n + 1);
    s = &s + &(&t * &pfq(&[C::one(), C::one()], &[C::from(n + 2), C::from(2)], &m));
    let l = &C::real(&h - &euler_gamma()) - &z.ln();
    let l = (&l / &C::real(f)).mul_i(if n % 2 == 0 { 1 } else { -1 });
    &l - &(&z.powi(-n) * &s)
}
/// 1 + 1/2 + ... + 1/n
pub fn harmonic(n: i64) -> Real {
    if n > 64 + prec() as i64 {
        return &digamma(&C::from(n + 1)).re + &euler_gamma();
    }
    (1..=n).fold(Real::zero(), |s, k| &s + &Real::frac(1, k))
}
