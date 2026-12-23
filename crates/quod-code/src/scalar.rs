//! The kinds of number a program can run over.
use crate::func::{is_half, ln, LOG};
use crate::Numeric;
use quod_num::{c64, ComplexBall, Iv, Rat, RealBall, C64};

/// The arithmetic a program needs. `None` always means: no value here, or this kind of number cannot tell.
pub trait Scalar: Clone {
    fn rat(r: &Rat) -> Option<Self>;
    fn real(x: f64) -> Option<Self>;
    fn add(&self, o: &Self) -> Self;
    fn mul(&self, o: &Self) -> Self;
    /// `None` where it is not defined.
    fn recip(&self) -> Option<Self>;
    /// The principal power; `None` for `0^0`.
    fn pow(&self, o: &Self) -> Option<Self>;
    fn call(f: &dyn Numeric, x: &[Self]) -> Option<Self>;
    /// Is this a value? Machine numbers overflow and intervals become empty; a program stops using them there.
    fn is_value(&self) -> bool {
        true
    }
    /// Certainly zero.
    fn is_zero(&self) -> bool {
        false
    }
    /// Is `self < o`? `None`: it cannot be told, as with intervals that overlap.
    fn less(&self, o: &Self) -> Option<bool>;
    /// Something that covers both, for a comparison that could not be decided.
    fn either(&self, _: &Self) -> Option<Self> {
        None
    }
    /// `n` is not 0.
    fn powi(&self, n: i32) -> Option<Self> {
        let (mut b, mut e, mut r) = (self.clone(), n.unsigned_abs(), None::<Self>);
        while e > 0 {
            if e & 1 == 1 {
                r = Some(r.map_or_else(|| b.clone(), |r| r.mul(&b)));
            }
            e >>= 1;
            if e > 0 {
                b = b.mul(&b);
            }
        }
        if n < 0 { r?.recip() } else { r }
    }
}
impl Scalar for f64 {
    fn rat(r: &Rat) -> Option<f64> {
        Some(r.to_f64())
    }
    fn real(x: f64) -> Option<f64> {
        Some(x)
    }
    fn add(&self, o: &f64) -> f64 {
        self + o
    }
    fn mul(&self, o: &f64) -> f64 {
        self * o
    }
    fn recip(&self) -> Option<f64> {
        (*self != 0.0).then(|| 1.0 / self)
    }
    fn pow(&self, o: &f64) -> Option<f64> {
        (*self != 0.0 || *o != 0.0).then(|| if *o == 0.5 && *self >= 0.0 { self.sqrt() } else { self.powf(*o) })
    }
    fn call(f: &dyn Numeric, x: &[f64]) -> Option<f64> {
        Some(f.real(x))
    }
    fn is_value(&self) -> bool {
        self.is_finite()
    }
    fn is_zero(&self) -> bool {
        *self == 0.0
    }
    fn less(&self, o: &f64) -> Option<bool> {
        self.partial_cmp(o).map(|c| c.is_lt())
    }
}
impl Scalar for Iv {
    fn rat(r: &Rat) -> Option<Iv> {
        Some(Iv::rat(r))
    }
    fn real(x: f64) -> Option<Iv> {
        Some(Iv::from(x))
    }
    fn add(&self, o: &Iv) -> Iv {
        Iv::add(*self, *o)
    }
    fn mul(&self, o: &Iv) -> Iv {
        Iv::mul(*self, *o)
    }
    fn recip(&self) -> Option<Iv> {
        (!self.has_zero()).then(|| self.inv())
    }
    fn pow(&self, o: &Iv) -> Option<Iv> {
        Some(Iv::pow(*self, *o))
    }
    fn powi(&self, n: i32) -> Option<Iv> {
        Some(Iv::powi(*self, n))
    }
    fn call(f: &dyn Numeric, x: &[Iv]) -> Option<Iv> {
        f.iv(x)
    }
    fn is_value(&self) -> bool {
        self.is_ok()
    }
    fn is_zero(&self) -> bool {
        self.lo() == 0.0 && self.hi() == 0.0
    }
    fn less(&self, o: &Iv) -> Option<bool> {
        if self.hi() < o.lo() { Some(true) } else if self.lo() >= o.hi() { Some(false) } else { None }
    }
    fn either(&self, o: &Iv) -> Option<Iv> {
        Some(self.hull(o))
    }
}
impl Scalar for C64 {
    fn rat(r: &Rat) -> Option<C64> {
        Some(r.to_f64().into())
    }
    fn real(x: f64) -> Option<C64> {
        Some(x.into())
    }
    fn add(&self, o: &C64) -> C64 {
        *self + *o
    }
    fn mul(&self, o: &C64) -> C64 {
        *self * *o
    }
    fn recip(&self) -> Option<C64> {
        (!self.is_zero()).then(|| c64(1.0, 0.0) / *self)
    }
    fn pow(&self, o: &C64) -> Option<C64> {
        if self.is_zero() {
            return (o.re > 0.0).then(|| c64(0.0, 0.0));
        }
        if self.im == 0.0 && o.im == 0.0 && (self.re > 0.0 || o.re.fract() == 0.0) {
            return Some(self.re.powf(o.re).into());
        }
        let w = *o * ln(*self);
        Some(C64::cis(w.im).scale(w.re.exp()))
    }
    fn call(f: &dyn Numeric, x: &[C64]) -> Option<C64> {
        f.complex(x)
    }
    fn is_value(&self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
    fn is_zero(&self) -> bool {
        self.re == 0.0 && self.im == 0.0
    }
    fn less(&self, o: &C64) -> Option<bool> {
        if self.im == 0.0 && o.im == 0.0 { self.re.less(&o.re) } else { None }
    }
}
impl Scalar for RealBall {
    fn rat(r: &Rat) -> Option<Self> {
        Some(RealBall::rat(r))
    }
    fn real(x: f64) -> Option<Self> {
        Some(RealBall::f64(x))
    }
    fn add(&self, o: &Self) -> Self {
        self + o
    }
    fn mul(&self, o: &Self) -> Self {
        self * o
    }
    fn recip(&self) -> Option<Self> {
        (!self.contains_zero()).then(|| self.inv())
    }
    fn pow(&self, o: &Self) -> Option<Self> {
        if let Some(n) = o.as_i64() {
            return (n != 0 || !self.contains_zero()).then(|| RealBall::powi(self, n));
        }
        if is_half(o) {
            return Some(self.sqrt());
        }
        if self.is_zero() && o.is_pos() {
            return Some(RealBall::zero());
        }
        self.is_pos().then(|| (o * &self.ln()).exp())
    }
    fn powi(&self, n: i32) -> Option<Self> {
        (n > 0 || !self.contains_zero()).then(|| RealBall::powi(self, n as i64))
    }
    fn call(f: &dyn Numeric, x: &[Self]) -> Option<Self> {
        f.ball(x)
    }
    fn is_value(&self) -> bool {
        self.is_finite()
    }
    fn is_zero(&self) -> bool {
        RealBall::is_zero(self)
    }
    fn less(&self, o: &Self) -> Option<bool> {
        (o - self).sign().map(|s| s > 0)
    }
    fn either(&self, o: &Self) -> Option<Self> {
        let ((a, b), (c, d)) = (self.bounds()?, o.bounds()?);
        Some(RealBall::interval(&a.min(c), &b.max(d)))
    }
}
impl Scalar for ComplexBall {
    fn rat(r: &Rat) -> Option<Self> {
        Some(RealBall::rat(r).into())
    }
    fn real(x: f64) -> Option<Self> {
        Some(RealBall::f64(x).into())
    }
    fn add(&self, o: &Self) -> Self {
        self + o
    }
    fn mul(&self, o: &Self) -> Self {
        self * o
    }
    fn recip(&self) -> Option<Self> {
        (!self.contains_zero()).then(|| self.inv())
    }
    fn pow(&self, o: &Self) -> Option<Self> {
        (!o.contains_zero() || !self.contains_zero()).then(|| ComplexBall::pow(self, o))
    }
    fn call(f: &dyn Numeric, x: &[Self]) -> Option<Self> {
        f.complex_ball(x)
    }
    fn is_value(&self) -> bool {
        self.is_finite()
    }
    fn is_zero(&self) -> bool {
        ComplexBall::is_zero(self)
    }
    fn less(&self, o: &Self) -> Option<bool> {
        if self.is_real() && o.is_real() { self.re.less(&o.re) } else { None }
    }
}
/// A value with its derivative in one direction, over any other scalar.
#[derive(Clone, Debug, PartialEq)]
pub struct Dual<S>(pub S, pub S);
impl<S: Scalar> Scalar for Dual<S> {
    fn rat(r: &Rat) -> Option<Self> {
        Some(Dual(S::rat(r)?, S::rat(&Rat::zero())?))
    }
    fn real(x: f64) -> Option<Self> {
        Some(Dual(S::real(x)?, S::rat(&Rat::zero())?))
    }
    fn add(&self, o: &Self) -> Self {
        Dual(self.0.add(&o.0), self.1.add(&o.1))
    }
    fn mul(&self, o: &Self) -> Self {
        Dual(self.0.mul(&o.0), self.0.mul(&o.1).add(&self.1.mul(&o.0)))
    }
    fn recip(&self) -> Option<Self> {
        let r = self.0.recip()?;
        let d = S::rat(&Rat::from(-1))?.mul(&r).mul(&r);
        Some(Dual(r, d.mul(&self.1)))
    }
    /// `d(a^b) = b a^(b-1) da + a^b Log[a] db`.
    fn pow(&self, o: &Self) -> Option<Self> {
        let y = self.0.pow(&o.0)?;
        let mut d = S::rat(&Rat::zero())?;
        if !self.1.is_zero() {
            let b = o.0.add(&S::rat(&Rat::from(-1))?);
            // For b = 1 the power is 1 also where a = 0.
            d = o.0.mul(&if b.is_zero() { S::rat(&Rat::from(1))? } else { self.0.pow(&b)? }).mul(&self.1);
        }
        if !o.1.is_zero() {
            d = d.add(&y.mul(&S::call(&LOG, std::slice::from_ref(&self.0))?).mul(&o.1));
        }
        Some(Dual(y, d))
    }
    fn call(f: &dyn Numeric, x: &[Self]) -> Option<Self> {
        let at: Vec<S> = x.iter().map(|d| d.0.clone()).collect();
        let y = S::call(f, &at)?;
        let mut d = S::rat(&Rat::zero())?;
        for (k, x) in x.iter().enumerate() {
            // An argument that does not move needs no derivative: `BesselJ[n, x]` has none in `n`.
            if !x.1.is_zero() {
                d = d.add(&f.partial(k)?.run(&at)?.pop()?.mul(&x.1));
            }
        }
        Some(Dual(y, d))
    }
    fn is_value(&self) -> bool {
        self.0.is_value() && self.1.is_value()
    }
    fn is_zero(&self) -> bool {
        self.0.is_zero() && self.1.is_zero()
    }
    /// Where both sides are equal and move, a function made of cases may have a corner: no derivative.
    fn less(&self, o: &Self) -> Option<bool> {
        let r = self.0.less(&o.0)?;
        if !r && o.0.less(&self.0) != Some(true) && !(self.1.is_zero() && o.1.is_zero()) {
            return None;
        }
        Some(r)
    }
}
