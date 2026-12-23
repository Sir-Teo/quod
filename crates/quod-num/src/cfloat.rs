//! Complex machine numbers.
use std::ops::*;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct C64 {
    pub re: f64,
    pub im: f64,
}
pub const fn c64(re: f64, im: f64) -> C64 {
    C64 { re, im }
}
impl C64 {
    /// e^(i t)
    pub fn cis(t: f64) -> C64 {
        c64(t.cos(), t.sin())
    }
    pub fn scale(self, k: f64) -> C64 {
        c64(self.re * k, self.im * k)
    }
    pub fn sqrt(self) -> C64 {
        if self.re == 0.0 && self.im == 0.0 {
            return self;
        }
        let m = ((self.re.abs() + self.re.hypot(self.im)) * 0.5).sqrt();
        if self.re >= 0.0 { c64(m, self.im / (2.0 * m)) } else { c64(self.im.abs() / (2.0 * m), m.copysign(self.im)) }
    }
}
impl std::fmt::Display for C64 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.im == 0.0 {
            write!(f, "{}", self.re)
        } else {
            write!(f, "{} {} {} i", self.re, if self.im < 0.0 { '-' } else { '+' }, self.im.abs())
        }
    }
}
impl From<f64> for C64 {
    fn from(x: f64) -> C64 {
        c64(x, 0.0)
    }
}
impl Add for C64 {
    type Output = C64;
    #[inline]
    fn add(self, o: C64) -> C64 {
        c64(self.re + o.re, self.im + o.im)
    }
}
impl Sub for C64 {
    type Output = C64;
    #[inline]
    fn sub(self, o: C64) -> C64 {
        c64(self.re - o.re, self.im - o.im)
    }
}
impl Mul for C64 {
    type Output = C64;
    #[inline]
    fn mul(self, o: C64) -> C64 {
        c64(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}
impl Div for C64 {
    type Output = C64;
    /// Smith's algorithm, safe from needless overflow.
    fn div(self, o: C64) -> C64 {
        if o.re.abs() >= o.im.abs() {
            let r = o.im / o.re;
            let d = o.re + o.im * r;
            c64((self.re + self.im * r) / d, (self.im - self.re * r) / d)
        } else {
            let r = o.re / o.im;
            let d = o.re * r + o.im;
            c64((self.re * r + self.im) / d, (self.im * r - self.re) / d)
        }
    }
}
impl Neg for C64 {
    type Output = C64;
    fn neg(self) -> C64 {
        c64(-self.re, -self.im)
    }
}
impl AddAssign for C64 {
    #[inline]
    fn add_assign(&mut self, o: C64) {
        *self = *self + o
    }
}
impl SubAssign for C64 {
    #[inline]
    fn sub_assign(&mut self, o: C64) {
        *self = *self - o
    }
}
