use crate::{forward_binops, Int};
use std::cmp::Ordering;
use std::fmt;
use std::ops::*;

/// Exact rational number in lowest terms with a positive denominator.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Rat {
    n: Int,
    d: Int,
}
impl Rat {
    pub fn new(n: Int, d: Int) -> Rat {
        assert!(!d.is_zero(), "zero denominator");
        if d.is_one() {
            return Rat { n, d };
        }
        let g = n.gcd(&d);
        let (n, d) = if g.is_one() { (n, d) } else { (&n / &g, &d / &g) };
        if d.is_neg() { Rat { n: -n, d: -d } } else { Rat { n, d } }
    }
    /// n / 10^k in lowest terms, without a general gcd.
    pub fn decimal(mut n: Int, mut k: u64) -> Rat {
        let mut d = Int::from(10).pow(k);
        let five = Int::from(5);
        let twos = (0..).find(|&i| n.is_zero() || n.bit(i)).unwrap().min(k as usize);
        n = n.shr(twos);
        d = d.shr(twos);
        while k > 0 && !n.is_zero() {
            let (q, r) = n.divrem(&five);
            if !r.is_zero() {
                break;
            }
            n = q;
            d = &d / &five;
            k -= 1;
        }
        if n.is_zero() {
            return Rat::zero();
        }
        Rat { n, d }
    }
    pub fn frac(a: i64, b: i64) -> Rat {
        Rat::new(Int::from(a), Int::from(b))
    }
    pub fn zero() -> Rat {
        Rat::from(0)
    }
    pub fn one() -> Rat {
        Rat::from(1)
    }
    pub fn num(&self) -> &Int {
        &self.n
    }
    pub fn den(&self) -> &Int {
        &self.d
    }
    pub fn is_zero(&self) -> bool {
        self.n.is_zero()
    }
    pub fn is_one(&self) -> bool {
        self.n.is_one() && self.d.is_one()
    }
    pub fn is_int(&self) -> bool {
        self.d.is_one()
    }
    pub fn is_neg(&self) -> bool {
        self.n.is_neg()
    }
    pub fn abs(&self) -> Rat {
        Rat { n: self.n.abs(), d: self.d.clone() }
    }
    pub fn recip(&self) -> Rat {
        Rat::new(self.d.clone(), self.n.clone())
    }
    pub fn floor(&self) -> Int {
        self.n.div_floor(&self.d).0
    }
    pub fn to_i64(&self) -> Option<i64> {
        if self.is_int() { self.n.to_i64() } else { None }
    }
    pub fn pow(&self, e: i64) -> Rat {
        let p = Rat { n: self.n.pow(e.unsigned_abs()), d: self.d.pow(e.unsigned_abs()) };
        if e < 0 { p.recip() } else { p }
    }
    pub fn to_f64(&self) -> f64 {
        if let (Some(a), Some(b)) = (self.n.to_i64(), self.d.to_i64()) {
            if a.unsigned_abs() < 1 << 53 && b < 1 << 53 {
                return a as f64 / b as f64;
            }
        }
        // Scale so the integer quotient has 64+ bits, then undo the scale.
        let sh = 66 + self.d.bits() as i64 - self.n.bits() as i64;
        let q = if sh >= 0 { self.n.shl(sh as usize) / self.d.clone() } else { &self.n / &self.d.shl(-sh as usize) };
        let v = q.to_f64();
        if sh.abs() < 1000 { v * 2f64.powi(-sh as i32) } else { v * 2f64.powi((-sh / 2) as i32) * 2f64.powi((-sh - -sh / 2) as i32) }
    }
    /// The exact value of a finite float.
    pub fn from_f64(x: f64) -> Option<Rat> {
        if !x.is_finite() {
            return None;
        }
        let b = x.abs().to_bits();
        let (e, m) = ((b >> 52) as i64, b & ((1 << 52) - 1));
        let (m, e) = if e == 0 { (m, -1074) } else { (m | 1 << 52, e - 1075) };
        let m = if x < 0.0 { -Int::from(m) } else { Int::from(m) };
        Some(if e >= 0 { Rat::from(m.shl(e as usize)) } else { Rat::new(m, Int::ONE.shl(-e as usize)) })
    }
    /// Parses "12", "-3/4" or "1.25".
    pub fn parse(s: &str) -> Option<Rat> {
        if let Some((a, b)) = s.split_once('/') {
            let d = Int::parse(b)?;
            return if d.is_zero() { None } else { Some(Rat::new(Int::parse(a)?, d)) };
        }
        match s.split_once('.') {
            None => Int::parse(s).map(Rat::from),
            Some((a, b)) => {
                Some(Rat::new(Int::parse(&format!("{a}{b}"))?, Int::from(10i64).pow(b.len() as u64)))
            }
        }
    }
}
impl From<Int> for Rat {
    fn from(n: Int) -> Rat {
        Rat { n, d: Int::ONE }
    }
}
impl From<i64> for Rat {
    fn from(n: i64) -> Rat {
        Rat { n: Int::from(n), d: Int::ONE }
    }
}
impl fmt::Display for Rat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.is_int() { write!(f, "{}", self.n) } else { write!(f, "{}/{}", self.n, self.d) }
    }
}
impl fmt::Debug for Rat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self}")
    }
}
impl Ord for Rat {
    fn cmp(&self, o: &Rat) -> Ordering {
        if self.d == o.d { self.n.cmp(&o.n) } else { (&self.n * &o.d).cmp(&(&o.n * &self.d)) }
    }
}
impl PartialOrd for Rat {
    fn partial_cmp(&self, o: &Rat) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Add<&Rat> for &Rat {
    type Output = Rat;
    fn add(self, o: &Rat) -> Rat {
        if self.is_int() && o.is_int() {
            return Rat::from(&self.n + &o.n);
        }
        Rat::new(&self.n * &o.d + &o.n * &self.d, &self.d * &o.d)
    }
}
impl Sub<&Rat> for &Rat {
    type Output = Rat;
    fn sub(self, o: &Rat) -> Rat {
        self + &-o
    }
}
impl Mul<&Rat> for &Rat {
    type Output = Rat;
    fn mul(self, o: &Rat) -> Rat {
        Rat::new(&self.n * &o.n, &self.d * &o.d)
    }
}
impl Div<&Rat> for &Rat {
    type Output = Rat;
    fn div(self, o: &Rat) -> Rat {
        Rat::new(&self.n * &o.d, &self.d * &o.n)
    }
}
impl Neg for &Rat {
    type Output = Rat;
    fn neg(self) -> Rat {
        Rat { n: -&self.n, d: self.d.clone() }
    }
}
impl Neg for Rat {
    type Output = Rat;
    fn neg(self) -> Rat {
        -&self
    }
}
forward_binops!(Rat: Add add, Sub sub, Mul mul, Div div);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basics() {
        assert_eq!(Rat::frac(1, 3) + Rat::frac(1, 6), Rat::frac(1, 2));
        assert_eq!(Rat::frac(3, -6), Rat::frac(-1, 2));
        assert_eq!(Rat::from_f64(0.1).unwrap().to_f64(), 0.1);
        assert_eq!(Rat::parse("1.25").unwrap(), Rat::frac(5, 4));
        assert_eq!(Rat::frac(-7, 2).floor(), Int::from(-4));
        assert_eq!(Rat::decimal(Int::from(-1250), 4), Rat::frac(-1, 8));
        assert_eq!(Rat::decimal(Int::from(3), 1), Rat::frac(3, 10));
        assert_eq!(Rat::new(Int::from(10).pow(300), Int::from(10).pow(299) * Int::from(3)).to_f64(), 10.0 / 3.0);
    }
}
