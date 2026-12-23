//! Bessel functions J, Y, I, K and Airy functions.
//!
//! Small arguments use the power series (DLMF 10.2.2, 10.8.1, 10.25.2, 10.31.1); large ones the
//! Hankel expansions through `u_star`, whose error bound is proved there. The left half-plane is
//! reached with the continuation formulas DLMF 10.11 and 10.34.
use crate::gamma::{gamma, harmonic, rgamma};
use crate::hyper::{pfq, touches_int, u_star};
use crate::mag::Mag;
use crate::real::*;
use crate::{exhausted, prec, Complex, Real};

type C = Complex;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    J,
    Y,
    I,
    K,
}
use Kind::*;

/// (cos(pi nu), sin(pi nu)) as e^(i s pi nu).
fn turn(nu: &C, s: i64) -> C {
    let (sn, cs) = nu.sin_cos_pi();
    &cs + &sn.mul_im().mul_i(s)
}
fn u(nu: &C, z: &C) -> Option<C> {
    u_star(&(nu + &C::frac(1, 2)), &nu.mul_2k(1).add_i(1), &z.mul_2k(1))
}
/// Large |z| with Re z >= 0.
fn far(kind: Kind, nu: &C, z: &C) -> Option<C> {
    let real = z.is_real() && nu.is_real();
    // sqrt(pi / (2 z))
    let front = &C::real(pi().mul_2k(-1).sqrt()) / &z.sqrt();
    match kind {
        K => Some(&(&front * &(-z).exp()) * &u(nu, z)?),
        I => {
            // e^z/sqrt(2 pi z) U*(-2z) + e^(-+ i pi nu) K(z) / (+- i pi), sign opposite to Im z
            let s = if z.im.is_neg() { 1 } else { -1 };
            let grow = &(&front * &z.exp()) * &u(nu, &-z)?;
            let fade = &far(K, nu, z)? * &turn(nu, -s);
            Some((&grow - &fade.mul_im().mul_i(s)).scale(&pi().inv()).real_if(real))
        }
        J | Y => {
            // H1, H2 = sqrt(2/(pi z)) e^(+-i(z - nu pi/2 - pi/4)) U*(-+ 2 i z)
            let w = &(z - &nu.scale(&pi()).mul_2k(-1)) - &C::real(pi().mul_2k(-2));
            let iw = w.mul_im();
            let up = &iw.exp() * &u(nu, &-z.mul_im())?;
            let dn = if real { up.conj() } else { &(-iw).exp() * &u(nu, &z.mul_im())? };
            let f = front.scale(&pi().inv()); // sqrt(2/(pi z)) / 2
            Some((&if kind == J { &up + &dn } else { -(&up - &dn).mul_im() } * &f).real_if(real))
        }
    }
}
/// (z/2)^nu / Gamma(nu + 1) 0F1(; nu + 1; s z^2 / 4)
fn first(nu: &C, z: &C, s: i64) -> C {
    if let Some(n) = nu.as_i64().filter(|n| *n < 0) {
        let v = first(&C::from(-n), z, s);
        return if s < 0 && n % 2 != 0 { -v } else { v };
    }
    if z.is_zero() {
        return if nu.is_zero() { C::one() } else if nu.re.is_pos() { C::zero() } else { C::unknown() };
    }
    let n1 = nu.add_i(1);
    let q = z.sqr().mul_2k(-2).mul_i(s);
    // Keep the plain series here: `far` has already been tried.
    &(&z.mul_2k(-1).pow(nu) * &rgamma(&n1)) * &pfq(&[], &[n1], &q)
}
/// The logarithmic series for integer order n >= 0: K_n for s = 1, Y_n for s = -1.
fn second_int(n: i64, z: &C, s: i64) -> C {
    if n > 100_000 {
        return C::unknown();
    }
    let p = prec() as f64;
    let q = z.sqr().mul_2k(-2);
    let h = z.mul_2k(-1);
    // sum_{k<n} (n-k-1)!/k! (-s q)^k
    let mut fin = C::zero();
    if n > 0 {
        let mut t = C::real(Real::int(&quod_num::Int::factorial(n as u64 - 1)));
        let m = q.mul_i(-s);
        for k in 0..n {
            fin = &fin + &t;
            if k + 1 < n {
                t = &(&t * &m) / &C::from((k + 1) * (n - k - 1));
            }
            if exhausted() {
                return C::unknown();
            }
        }
        fin = &fin * &h.powi(-n);
    }
    // sum (psi(k+1) + psi(n+k+1)) (s q)^k / (k! (n+k)!)
    let m = q.mul_i(s);
    let mut t = &h.powi(n) / &C::real(Real::int(&quod_num::Int::factorial(n as u64)));
    let mut psi = &harmonic(n) - &euler_gamma().mul_2k(1);
    let (mut sum, mut k) = (C::zero(), 0i64);
    loop {
        let v = t.scale(&psi);
        if k >= 2 {
            // The digamma sum grows by less than a factor 2 per step.
            let c = m.abs_up().shl(1).div(Real::from((k + 1) * (n + k + 1)).abs_low());
            let l = v.abs_up();
            if c < Mag::pow2(-1) && l.log2() < (sum.abs_up().log2() - p).max(sum.radius().log2() - 4.0) {
                sum = sum.plus_error_like(l.shl(1), z.is_real());
                break;
            }
        }
        sum = &sum + &v;
        k += 1;
        t = &(&t * &m) / &C::from(k * (n + k));
        psi = &psi + &(&Real::frac(1, k) + &Real::frac(1, n + k));
        if exhausted() || !sum.is_finite() {
            return C::unknown();
        }
    }
    let l = &h.ln() * &first(&C::from(n), z, s);
    if s > 0 {
        let v = &sum.mul_2k(-1) - &l;
        &fin.mul_2k(-1) + &if n % 2 == 0 { v } else { -v }
    } else {
        (&(&l.mul_2k(1) - &fin) - &sum).scale(&pi().inv())
    }
}
/// Bessel function of order nu, principal branch in z.
pub fn bessel(kind: Kind, nu: &C, z: &C) -> C {
    let real = nu.is_real() && z.is_real() && (z.re.is_pos() || matches!(kind, J | I) && nu.as_i64().is_some());
    if let Some(v) = bessel_far(kind, nu, z) {
        return v.real_if(real);
    }
    match kind {
        J => first(nu, z, -1),
        I => first(nu, z, 1),
        Y | K => {
            if let Some(n) = nu.as_i64() {
                let v = second_int(n.abs(), z, if kind == K { 1 } else { -1 });
                return if kind == Y && n < 0 && n % 2 != 0 { -v } else { v };
            }
            if touches_int(nu) {
                return C::unknown();
            }
            let (sn, cs) = nu.sin_cos_pi();
            let s = if kind == K { 1 } else { -1 };
            let (a, b) = (first(nu, z, s), first(&-nu, z, s));
            if kind == K {
                (&(&b - &a) / &sn).scale(&pi().mul_2k(-1))
            } else {
                &(&(&a * &cs) - &b) / &sn
            }
        }
    }
    .real_if(real)
}
fn bessel_far(kind: Kind, nu: &C, z: &C) -> Option<C> {
    if (z.abs_low().log2() + 1.0).exp2() * 1.4427 < prec() as f64 * 0.9 {
        return None;
    }
    if !z.re.is_neg() {
        return if z.re.contains_zero() && !z.re.is_zero() { None } else { far(kind, nu, z) };
    }
    // z = w e^(i s pi) with Re w > 0
    let s = if z.im.is_neg() { -1 } else { 1 };
    if z.im.sign().is_none() {
        return None;
    }
    let w = &-z;
    Some(match kind {
        J | I => &turn(nu, s) * &far(kind, nu, w)?,
        Y => {
            let c = nu.sin_cos_pi().1;
            &(&turn(nu, -s) * &far(Y, nu, w)?) + &(&far(J, nu, w)? * &c).mul_im().mul_i(2 * s)
        }
        K => &(&turn(nu, -s) * &far(K, nu, w)?) - &far(I, nu, w)?.scale(&pi()).mul_im().mul_i(s),
    })
}

/// Which Airy function: Ai, Ai', Bi, Bi'.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Airy {
    Ai,
    AiPrime,
    Bi,
    BiPrime,
}
/// Ai or Ai' for |arg z| <= 2 pi/3 and large |z| (DLMF 9.7.5, 9.7.6 as K of order 1/3, 2/3).
fn ai_near(z: &C, prime: bool) -> Option<C> {
    let r = z.sqrt();
    let zeta = (&(z * &r).mul_2k(1) / &C::from(3)).clone();
    let e = &(-&zeta).exp() / &C::real(pi().sqrt().mul_2k(1));
    let q = r.sqrt();
    Some(if prime { -(&(&e * &q) * &u(&C::frac(2, 3), &zeta)?) } else { &(&e / &q) * &u(&C::frac(1, 3), &zeta)? })
}
fn airy_far(k: Airy, z: &C) -> Option<C> {
    if z.abs_low().log2() * 1.5 + 0.41 + 0.529 < (prec() as f64 * 0.9).log2() {
        return None;
    }
    let real = z.is_real();
    // w = e^(2 pi i / 3)
    let w = C::new(Real::frac(-1, 2), Real::from(3).sqrt().mul_2k(-1));
    let v = w.conj();
    match k {
        Airy::Ai | Airy::AiPrime => {
            let p = k == Airy::AiPrime;
            // |arg z| <= 2 pi/3 exactly when Re z >= -|z|/2
            if !z.re.is_neg() || (&z.re.mul_2k(1) + &z.abs()).is_pos() {
                return ai_near(z, p).map(|x| x.real_if(real));
            }
            // Ai(z) = -w Ai(w z) - v Ai(v z); differentiate for Ai'.
            let (a, b) = (ai_near(&(&w * z), p)?, ai_near(&(&v * z), p)?);
            let (f, g) = if p { (&v, &w) } else { (&w, &v) };
            Some((-&(&(f * &a) + &(g * &b))).real_if(real))
        }
        _ => {
            // Bi(z) = e^(i pi/6) Ai(w z) + e^(-i pi/6) Ai(v z)
            let p = k == Airy::BiPrime;
            let g = |x: &C| airy_far(if p { Airy::AiPrime } else { Airy::Ai }, x);
            let c = C::new(Real::from(3).sqrt().mul_2k(-1), Real::frac(1, 2));
            let (a, b) = (g(&(&w * z))?, g(&(&v * z))?);
            // Differentiating multiplies by w and v.
            let (f, h) = if p { (&c * &w, &c.conj() * &v) } else { (c.clone(), c.conj()) };
            Some((&(&f * &a) + &(&h * &b)).real_if(real))
        }
    }
}
pub fn airy(k: Airy, z: &C) -> C {
    if let Some(v) = airy_far(k, z) {
        return v;
    }
    let third = Real::frac(1, 3);
    let g = gamma(&C::frac(1, 3)).re;
    let c3 = (&Real::from(3).ln() * &third).exp(); // 3^(1/3)
    let sq3 = Real::from(3).sqrt();
    // Ai(0) = 1/(3^(2/3) Gamma(2/3)) = 3^(-1/6) Gamma(1/3) / (2 pi); -Ai'(0) = 1/(3^(1/3) Gamma(1/3))
    let a0 = &(&g / &(&c3 * &c3)) * &(&sq3 / &pi().mul_2k(1));
    let a1 = (&c3 * &g).inv();
    let q = z.powi(3).div_i(9);
    let f = |n: i64| f01_series(n, &q);
    let (x, y) = match k {
        Airy::Ai | Airy::Bi => (f(2), z * &f(4)),
        _ => (&z.sqr().mul_2k(-1) * &f(5), f(1)),
    };
    let (x, y) = (x.scale(&a0), y.scale(&a1));
    if matches!(k, Airy::Ai | Airy::AiPrime) { &x - &y } else { (&x + &y).scale(&sq3) }
}
fn f01_series(n: i64, q: &C) -> C {
    if q.is_zero() { C::one() } else { pfq(&[], &[C::frac(n, 3)], q) }
}
