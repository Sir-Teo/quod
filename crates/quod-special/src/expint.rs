//! Error functions and exponential, logarithmic, sine and cosine integrals.
use crate::gamma::gamma_upper;
use crate::hyper::{pfq, u_star};
use crate::real::*;
use crate::{Complex, Real};

type C = Complex;

fn sqrt_pi() -> C {
    C::real(pi().sqrt())
}
/// erf by its series 2z/sqrt(pi) e^(-z^2) 1F1(1; 3/2; z^2) (or the alternating form off-axis).
fn erf_series(z: &C) -> C {
    let z2 = z.sqr();
    let f = if z2.re.is_neg() {
        pfq(&[C::frac(1, 2)], &[C::frac(3, 2)], &-&z2)
    } else {
        &(-&z2).exp() * &pfq(&[C::one()], &[C::frac(3, 2)], &z2)
    };
    &(&z.mul_2k(1) * &f) / &sqrt_pi()
}
/// erfc for Re z >= 0 from e^(-z^2)/(z sqrt(pi)) U*(1/2, 1/2, z^2).
fn erfc_far(z: &C) -> Option<C> {
    let z2 = z.sqr();
    let u = u_star(&C::frac(1, 2), &C::frac(1, 2), &z2)?;
    Some(&(&(-z2).exp() * &u) / &(z * &sqrt_pi()))
}
pub fn erfc(z: &C) -> C {
    if z.re.is_neg() {
        return &C::from(2) - &erfc(&-z);
    }
    erfc_far(z).unwrap_or_else(|| &C::one() - &erf_series(z)).real_if(z.is_real())
}
pub fn erf(z: &C) -> C {
    if z.re.is_neg() {
        return -erf(&-z);
    }
    if z.re.is_pos() {
        if let Some(v) = erfc_far(z) {
            return (&C::one() - &v).real_if(z.is_real());
        }
    }
    erf_series(z).real_if(z.is_real())
}
/// erfi(z) = -i erf(i z)
pub fn erfi(z: &C) -> C {
    if z.is_real() {
        let x = z.re.abs();
        if x.log2_f64() * 2.0 > (crate::prec() as f64 * 0.7).log2() {
            // Real part of the asymptotic form; the constant +-i drops out.
            if let Some(v) = erfc_far(&z.mul_im()) {
                return C::real(-v.im);
            }
        }
        let v = &z.mul_2k(1) * &pfq(&[C::frac(1, 2)], &[C::frac(3, 2)], &z.sqr());
        return &v / &sqrt_pi();
    }
    -erf(&z.mul_im()).mul_im()
}
/// FresnelC(z) + i FresnelS(z) = (1+i)/2 erf(sqrt(pi)/2 (1-i) z); returns (C, S).
pub fn fresnel(z: &C) -> (C, C) {
    let k = pi().sqrt().mul_2k(-1);
    let w = C::new(k.clone(), -k);
    let half = C::new(Real::frac(1, 2), Real::frac(1, 2));
    let a = &half * &erf(&(&w * z));
    if z.is_real() {
        return (C::real(a.re), C::real(a.im));
    }
    // C - i S is the same with i replaced by -i.
    let b = &half.conj() * &erf(&(&w.conj() * z));
    ((&a + &b).mul_2k(-1), -(&a - &b).mul_im().mul_2k(-1))
}

/// z * 2F2(1, 1; 2, 2; z) = sum z^k / (k k!)
fn ein_sum(z: &C) -> C {
    z * &pfq(&[C::one(), C::one()], &[C::from(2), C::from(2)], z)
}
/// log z with the real value log|z| on the negative axis, as Ei requires there.
fn ln_ei(z: &C) -> C {
    if z.is_real() { C::real(z.re.abs().ln()) } else { z.ln() }
}
/// Exponential integral Ei, real on the whole real axis.
pub fn ei(z: &C) -> C {
    let real = z.is_real();
    let m = -z;
    // Ei(z) = -E1(-z) + (log z - log(-z)) off the axis; the bracket is +-i pi and drops out for real z.
    if let Some(u) = u_star(&C::one(), &C::one(), &m) {
        let v = &(&z.exp() * &u) / z;
        if real {
            return v.realify();
        }
        return match z.im.sign() {
            Some(s) if s != 0 => &v + &C::new(Real::zero(), pi().mul_i(s as i64)),
            _ => C::unknown(),
        };
    }
    &(&ln_ei(z) + &C::real(euler_gamma())) + &ein_sum(z)
}
pub fn li(z: &C) -> C {
    if z.is_zero() {
        return C::zero();
    }
    ei(&z.ln())
}
/// Generalized exponential integral E_n(z) = z^(n-1) Gamma(1-n, z).
pub fn expint_e(n: &C, z: &C) -> C {
    &z.pow(&n.add_i(-1)) * &gamma_upper(&(&C::one() - n), z)
}
/// E1(iz) and E1(-iz) from the asymptotic series, for Re z > 0.
fn e1_pair(z: &C) -> Option<(C, C)> {
    if !z.re.is_pos() {
        return None;
    }
    let one = C::one();
    let f = |w: &C| Some(&(&(-w).exp() * &u_star(&one, &one, w)?) / w);
    let w = z.mul_im();
    let a = f(&w)?;
    let b = if z.is_real() { a.conj() } else { f(&-w)? };
    Some((a, b))
}
/// Sine integral.
pub fn si(z: &C) -> C {
    if z.re.is_neg() {
        return -si(&-z);
    }
    let real = z.is_real();
    if let Some((a, b)) = e1_pair(z) {
        // pi/2 + (E1(iz) - E1(-iz)) / (2i)
        return (&C::real(pi().mul_2k(-1)) - &(&a - &b).mul_im().mul_2k(-1)).real_if(real);
    }
    let q = -z.sqr().mul_2k(-2);
    z * &pfq(&[C::frac(1, 2)], &[C::frac(3, 2), C::frac(3, 2)], &q)
}
/// gamma + log z + sum_{k>=1} (s z^2)^k / (2k (2k)!), with s = -1 for Ci and +1 for Chi.
fn ci_series(z: &C, s: i64) -> C {
    let q = z.sqr().mul_2k(-2).mul_i(s);
    let l = &z.ln() + &C::real(euler_gamma());
    let f = pfq(&[C::one(), C::one()], &[C::from(2), C::from(2), C::frac(3, 2)], &q);
    &l + &(&q * &f)
}
/// Cosine integral, principal branch.
pub fn ci(z: &C) -> C {
    if z.re.is_neg() {
        // Ci(z) = Ci(-z) + log z - log(-z), a jump of +-i pi
        let s = match z.im.sign() {
            Some(s) => if s >= 0 { 1 } else { -1 },
            None => return C::unknown(),
        };
        return &ci(&-z) + &C::new(Real::zero(), pi().mul_i(s));
    }
    if let Some((a, b)) = e1_pair(z) {
        return -(&a + &b).mul_2k(-1).real_if(z.is_real());
    }
    ci_series(z, -1)
}
pub fn shi(z: &C) -> C {
    if z.abs_up().log2() > 3.0 {
        // (Ei(z) - Ei(-z)) / 2 on the axis, -i Si(i z) elsewhere
        return if z.is_real() { (&ei(z) - &ei(&-z)).mul_2k(-1) } else { -si(&z.mul_im()).mul_im() };
    }
    let q = z.sqr().mul_2k(-2);
    z * &pfq(&[C::frac(1, 2)], &[C::frac(3, 2), C::frac(3, 2)], &q)
}
pub fn chi(z: &C) -> C {
    if z.is_real() && z.re.is_pos() && z.abs_up().log2() > 3.0 {
        return (&ei(z) + &ei(&-z)).mul_2k(-1);
    }
    if !z.is_real() && z.abs_up().log2() > 3.0 {
        // Both sides are gamma + log plus the same entire function.
        let w = z.mul_im();
        let v = &ci(&w) + &(&z.ln() - &w.ln());
        if v.is_finite() {
            return v;
        }
    }
    ci_series(z, 1)
}
