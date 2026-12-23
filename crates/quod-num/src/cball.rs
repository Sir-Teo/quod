//! Complex balls: a rectangle given by two real balls. An imaginary part that is exactly zero
//! stays exactly zero, so real arguments cost no more than real arithmetic.
use crate::mag::Mag;
use crate::rball::*;
use crate::{forward_binops, Int, Rat};
use std::ops::*;

#[derive(Clone, Debug)]
pub struct ComplexBall {
    pub re: RealBall,
    pub im: RealBall,
}
impl From<i64> for ComplexBall {
    fn from(n: i64) -> ComplexBall {
        ComplexBall::real(RealBall::from(n))
    }
}
impl From<RealBall> for ComplexBall {
    fn from(x: RealBall) -> ComplexBall {
        ComplexBall::real(x)
    }
}
impl ComplexBall {
    pub fn new(re: RealBall, im: RealBall) -> ComplexBall {
        ComplexBall { re, im }
    }
    pub fn real(re: RealBall) -> ComplexBall {
        ComplexBall { re, im: RealBall::zero() }
    }
    pub fn rat(re: &Rat, im: &Rat) -> ComplexBall {
        ComplexBall { re: RealBall::rat(re), im: RealBall::rat(im) }
    }
    pub fn frac(a: i64, b: i64) -> ComplexBall {
        ComplexBall::real(RealBall::frac(a, b))
    }
    pub fn zero() -> ComplexBall {
        ComplexBall::from(0)
    }
    pub fn one() -> ComplexBall {
        ComplexBall::from(1)
    }
    pub fn i() -> ComplexBall {
        ComplexBall { re: RealBall::zero(), im: RealBall::one() }
    }
    pub fn unknown() -> ComplexBall {
        ComplexBall { re: RealBall::unknown(), im: RealBall::unknown() }
    }
    pub fn is_real(&self) -> bool {
        self.im.is_zero()
    }
    /// Keep the real part, for values known to be real.
    pub fn realify(self) -> ComplexBall {
        ComplexBall::real(self.re)
    }
    pub fn real_if(self, c: bool) -> ComplexBall {
        if c { self.realify() } else { self }
    }
    pub fn is_zero(&self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }
    pub fn is_finite(&self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
    pub fn is_exact(&self) -> bool {
        self.re.is_exact() && self.im.is_exact()
    }
    pub fn contains_zero(&self) -> bool {
        self.re.contains_zero() && self.im.contains_zero()
    }
    pub fn overlaps(&self, o: &ComplexBall) -> bool {
        self.re.overlaps(&o.re) && self.im.overlaps(&o.im)
    }
    /// The exact integer value, if this is one.
    pub fn as_i64(&self) -> Option<i64> {
        if self.is_real() { self.re.as_i64() } else { None }
    }
    pub fn mid(&self) -> ComplexBall {
        ComplexBall { re: self.re.mid(), im: self.im.mid() }
    }
    pub fn to_f64(&self) -> (f64, f64) {
        (self.re.to_f64(), self.im.to_f64())
    }
    pub fn abs_up(&self) -> Mag {
        if self.is_real() {
            return self.re.abs_up();
        }
        let (a, b) = (self.re.abs_up(), self.im.abs_up());
        a.mul(a).add(b.mul(b)).sqrt().min(a.add(b))
    }
    pub fn abs_low(&self) -> Mag {
        if self.is_real() {
            return self.re.abs_low();
        }
        self.norm().sqrt().abs_low().max(self.re.abs_low()).max(self.im.abs_low())
    }
    /// The larger of the two radii.
    pub fn radius(&self) -> Mag {
        self.re.radius().max(self.im.radius())
    }
    /// |z|^2
    pub fn norm(&self) -> RealBall {
        &self.re.sqr() + &self.im.sqr()
    }
    pub fn abs(&self) -> RealBall {
        match () {
            _ if self.is_real() => self.re.abs(),
            _ if self.re.is_zero() => self.im.abs(),
            _ => self.norm().sqrt_nonneg(),
        }
    }
    /// Add an error of modulus at most `r`.
    pub fn plus_error(&self, r: Mag) -> ComplexBall {
        ComplexBall { re: self.re.plus_error(r), im: self.im.plus_error(r) }
    }
    /// Add an error of modulus at most `r`, real when `real` holds.
    pub fn plus_error_like(&self, r: Mag, real: bool) -> ComplexBall {
        if real { ComplexBall { re: self.re.plus_error(r), im: self.im.clone() } } else { self.plus_error(r) }
    }
    pub fn conj(&self) -> ComplexBall {
        ComplexBall { re: self.re.clone(), im: -&self.im }
    }
    /// i * z
    pub fn mul_im(&self) -> ComplexBall {
        ComplexBall { re: -&self.im, im: self.re.clone() }
    }
    pub fn mul_i(&self, k: i64) -> ComplexBall {
        ComplexBall { re: self.re.mul_i(k), im: if self.is_real() { RealBall::zero() } else { self.im.mul_i(k) } }
    }
    pub fn div_i(&self, k: i64) -> ComplexBall {
        ComplexBall { re: self.re.div_i(k), im: if self.is_real() { RealBall::zero() } else { self.im.div_i(k) } }
    }
    pub fn mul_2k(&self, k: i64) -> ComplexBall {
        ComplexBall { re: self.re.mul_2k(k), im: self.im.mul_2k(k) }
    }
    pub fn add_i(&self, k: i64) -> ComplexBall {
        ComplexBall { re: self.re.add_i(k), im: self.im.clone() }
    }
    pub fn scale(&self, k: &RealBall) -> ComplexBall {
        ComplexBall { re: &self.re * k, im: &self.im * k }
    }
    pub fn sqr(&self) -> ComplexBall {
        if self.is_real() {
            return ComplexBall::real(self.re.sqr());
        }
        ComplexBall { re: &self.re.sqr() - &self.im.sqr(), im: (&self.re * &self.im).mul_2k(1) }
    }
    pub fn inv(&self) -> ComplexBall {
        &ComplexBall::one() / self
    }
    pub fn powi(&self, n: i64) -> ComplexBall {
        if self.is_real() {
            return ComplexBall::real(self.re.powi(n));
        }
        let (mut r, e) = (ComplexBall::one(), n.unsigned_abs());
        for i in (0..64 - e.leading_zeros()).rev() {
            r = r.sqr();
            if e >> i & 1 == 1 {
                r = &r * self;
            }
        }
        if n < 0 { r.inv() } else { r }
    }
    /// Principal square root (cut on the negative axis, continuous from above).
    pub fn sqrt(&self) -> ComplexBall {
        if self.is_real() {
            return match self.re.sign() {
                Some(-1) => ComplexBall::new(RealBall::zero(), (-&self.re).sqrt()),
                Some(_) => ComplexBall::real(self.re.sqrt()),
                None => ComplexBall::zero().plus_error(self.abs_up().sqrt()),
            };
        }
        if self.contains_zero() {
            return ComplexBall::zero().plus_error(self.abs_up().sqrt());
        }
        let m = self.abs();
        if self.re.to_f64() >= 0.0 && !self.re.is_neg() {
            let t = (&m + &self.re).mul_2k(-1).sqrt();
            return ComplexBall { im: (&self.im / &t).mul_2k(-1), re: t };
        }
        let t = (&m - &self.re).mul_2k(-1).sqrt();
        match self.im.sign() {
            Some(s) if s >= 0 => ComplexBall { re: (&self.im / &t).mul_2k(-1), im: t },
            Some(_) => ComplexBall { re: -(&self.im / &t).mul_2k(-1), im: -t },
            None => ComplexBall::unknown(),
        }
    }
    pub fn exp(&self) -> ComplexBall {
        let m = self.re.exp();
        if self.is_real() {
            return ComplexBall::real(m);
        }
        let (s, c) = self.im.sin_cos();
        ComplexBall { re: &m * &c, im: &m * &s }
    }
    /// Principal logarithm; the imaginary part of log(-1) is +pi.
    pub fn ln(&self) -> ComplexBall {
        if self.is_real() && self.re.is_pos() {
            return ComplexBall::real(self.re.ln());
        }
        let l = if self.is_real() { self.re.abs().ln() } else { self.norm().ln().mul_2k(-1) };
        ComplexBall { re: l, im: RealBall::atan2(&self.im, &self.re) }
    }
    /// Principal power, with cheap paths for integers and half-integers. 0^w needs Re w > 0.
    pub fn pow(&self, w: &ComplexBall) -> ComplexBall {
        if let Some(n) = w.as_i64() {
            return self.powi(n);
        }
        if self.is_zero() {
            return if w.re.is_pos() { ComplexBall::zero() } else { ComplexBall::unknown() };
        }
        if let Some(n) = w.mul_2k(1).as_i64() {
            return &self.sqrt() * &self.powi(n.div_euclid(2));
        }
        (w * &self.ln()).exp()
    }
    pub fn sin_cos(&self) -> (ComplexBall, ComplexBall) {
        let (s, c) = self.re.sin_cos();
        if self.is_real() {
            return (ComplexBall::real(s), ComplexBall::real(c));
        }
        let (sh, ch) = sinh_cosh(&self.im);
        (ComplexBall { re: &s * &ch, im: &c * &sh }, ComplexBall { re: &c * &ch, im: -(&s * &sh) })
    }
    pub fn sin(&self) -> ComplexBall {
        self.sin_cos().0
    }
    pub fn cos(&self) -> ComplexBall {
        self.sin_cos().1
    }
    /// (sin(pi z), cos(pi z)), exact at integers and half-integers.
    pub fn sin_cos_pi(&self) -> (ComplexBall, ComplexBall) {
        // Reduce by a half-integer k/2 before multiplying by pi.
        let t = self.re.mul_2k(1);
        let Some(k) = t.mid_floor() else { return (ComplexBall::unknown(), ComplexBall::unknown()) };
        // floor(t + 1/2) leaves |t - k| <= 1/2.
        let up = (&t.mid().mul_2k(1) - &RealBall::int(&k.shl(1))).to_f64() >= 1.0;
        let k = if up { k + Int::ONE } else { k };
        let x = ComplexBall { re: (&t - &with_prec(prec().max(k.bits()), || RealBall::int(&k))).mul_2k(-1), im: self.im.clone() };
        let (s, c) = if x.is_zero() { (ComplexBall::zero(), ComplexBall::one()) } else { x.scale(&pi()).sin_cos() };
        match k.div_floor(&4.into()).1.to_i64() {
            Some(0) => (s, c),
            Some(1) => (c, -s),
            Some(2) => (-s, -c),
            _ => (-c, s),
        }
    }
}
/// sinh and cosh without cancellation near zero.
pub fn sinh_cosh(x: &RealBall) -> (RealBall, RealBall) {
    if x.is_zero() {
        return (RealBall::zero(), RealBall::one());
    }
    let extra = (-x.log2_f64()).clamp(0.0, prec() as f64) as usize;
    with_prec(prec() + extra + 4, || {
        let e = x.exp();
        let f = e.inv();
        ((&e - &f).mul_2k(-1), (&e + &f).mul_2k(-1))
    })
}
impl Add<&ComplexBall> for &ComplexBall {
    type Output = ComplexBall;
    fn add(self, o: &ComplexBall) -> ComplexBall {
        ComplexBall { re: &self.re + &o.re, im: &self.im + &o.im }
    }
}
impl Sub<&ComplexBall> for &ComplexBall {
    type Output = ComplexBall;
    fn sub(self, o: &ComplexBall) -> ComplexBall {
        ComplexBall { re: &self.re - &o.re, im: &self.im - &o.im }
    }
}
impl Mul<&ComplexBall> for &ComplexBall {
    type Output = ComplexBall;
    fn mul(self, o: &ComplexBall) -> ComplexBall {
        match (self.is_real(), o.is_real()) {
            (true, true) => ComplexBall::real(&self.re * &o.re),
            (true, false) => o.scale(&self.re),
            (false, true) => self.scale(&o.re),
            _ => ComplexBall {
                re: &(&self.re * &o.re) - &(&self.im * &o.im),
                im: &(&self.re * &o.im) + &(&self.im * &o.re),
            },
        }
    }
}
impl Div<&ComplexBall> for &ComplexBall {
    type Output = ComplexBall;
    fn div(self, o: &ComplexBall) -> ComplexBall {
        if o.is_real() {
            return ComplexBall { re: &self.re / &o.re, im: if self.is_real() { RealBall::zero() } else { &self.im / &o.re } };
        }
        if o.re.is_zero() {
            // z / (iy) = -i z / y
            return ComplexBall { re: &self.im / &o.im, im: -(&self.re / &o.im) };
        }
        let (n, d) = (self * &o.conj(), o.norm());
        ComplexBall { re: &n.re / &d, im: &n.im / &d }
    }
}
impl Neg for &ComplexBall {
    type Output = ComplexBall;
    fn neg(self) -> ComplexBall {
        ComplexBall { re: -&self.re, im: -&self.im }
    }
}
impl Neg for ComplexBall {
    type Output = ComplexBall;
    fn neg(self) -> ComplexBall {
        -&self
    }
}
forward_binops!(ComplexBall: Add add, Sub sub, Mul mul, Div div);
