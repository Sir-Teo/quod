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
    /// `n/d` in lowest terms already, which the caller has to know: finding it out is most of the work for long numbers.
    pub fn coprime(n: Int, d: Int) -> Rat {
        debug_assert!(!d.is_zero() && (d.bits() > 128 || n.gcd(&d).is_one()), "a common divisor");
        if d.is_neg() { Rat { n: -n, d: -d } } else { Rat { n, d } }
    }
    /// `new`, charged to the meter as it goes. `None` when the budget is gone: see `Int::try_mul`.
    pub fn try_new(n: Int, d: Int) -> Option<Rat> {
        if n.to_i64().is_some() && d.to_i64().is_some() {
            return Some(Rat::new(n, d));
        }
        let g = n.try_gcd(&d)?;
        let (n, d) = (n.over(&g)?, d.over(&g)?);
        Some(if d.is_neg() { Rat { n: -n, d: -d } } else { Rat { n, d } })
    }
    pub fn try_add(&self, o: &Rat) -> Option<Rat> {
        if self.is_int() && o.is_int() {
            return crate::work::spend(self.n.bits().max(o.n.bits()) as u64 / 64).then(|| self + o);
        }
        // Both are in lowest terms, so only a common factor of the denominators can cancel. It is often small.
        let g = self.d.try_gcd(&o.d)?;
        let (a, b) = (self.d.over(&g)?, o.d.over(&g)?);
        let n = self.n.try_mul(&b)? + o.n.try_mul(&a)?;
        let h = n.try_gcd(&g)?;
        Some(Rat { n: n.over(&h)?, d: a.try_mul(&o.d.over(&h)?)? })
    }
    pub fn try_mul(&self, o: &Rat) -> Option<Rat> {
        let (g, h) = (self.n.try_gcd(&o.d)?, o.n.try_gcd(&self.d)?);
        Some(Rat { n: self.n.over(&g)?.try_mul(&o.n.over(&h)?)?, d: self.d.over(&h)?.try_mul(&o.d.over(&g)?)? })
    }
    /// Not for a negative power of 0.
    pub fn try_pow(&self, e: i64) -> Option<Rat> {
        let (n, d) = (self.n.try_pow(e.unsigned_abs())?, self.d.try_pow(e.unsigned_abs())?);
        if e >= 0 {
            return Some(Rat { n, d });
        }
        assert!(!n.is_zero(), "zero denominator");
        Some(if n.is_neg() { Rat { n: -d, d: -n } } else { Rat { n: d, d: n } })
    }
    /// n 2^e in lowest terms, without a gcd.
    pub fn dyadic(n: Int, e: i64) -> Rat {
        if e >= 0 || n.is_zero() {
            return Rat::from(n.shl(e.max(0) as usize));
        }
        let twos = n.twos().min(-e as usize);
        Rat { n: n.shr(twos), d: Int::ONE.shl(-e as usize - twos) }
    }
    /// n / 10^k in lowest terms, without a general gcd.
    pub fn decimal(mut n: Int, mut k: u64) -> Rat {
        let mut d = Int::from(10).pow(k);
        let five = Int::from(5);
        let twos = n.twos().min(k as usize);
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
        // The value lies between 2^(k-1) and 2^(k+1).
        let k = self.n.bits() as i64 - self.d.bits() as i64;
        let sign = if self.is_neg() { -1.0 } else { 1.0 };
        if self.is_zero() || k < -1080 {
            return 0.0;
        }
        if k > 1030 {
            return sign * f64::INFINITY;
        }
        // The quotient in units of 2^w, with at least two bits more than fit into the result, and whether it is cut short.
        let w = (k - 56).max(-1076);
        let (q, r) = if w <= 0 { self.n.abs().shl(-w as usize).divrem(&self.d) } else { self.n.abs().divrem(&self.d.shl(w as usize)) };
        let q = q.to_u64().unwrap_or(0);
        // Round once, half to even, at the last bit the result has.
        let e = (w + 64 - q.leading_zeros() as i64 - 53).max(-1074);
        let (m, rest, half) = (q >> (e - w), q & ((1 << (e - w)) - 1), 1u64 << (e - w - 1));
        let up = rest > half || rest == half && (!r.is_zero() || m & 1 == 1);
        let m = sign * (m + up as u64) as f64;
        let two = |e: i64| f64::from_bits(((e + 1023) as u64) << 52);
        if e >= -1000 { if e > 1023 { m * f64::INFINITY } else { m * two(e) } } else { m * two(-1000) * two(e + 1000) }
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
    #[test]
    fn powers_of_two() {
        for n in [0, 1, -1, 12, -40, i64::MIN, i64::MAX] {
            for e in [-200, -64, -3, -1, 0, 1, 70] {
                let two = |k: i64| Int::from(2).pow(k as u64);
                let r = if e < 0 { Rat::new(Int::from(n), two(-e)) } else { Rat::from(Int::from(n) * two(e)) };
                assert_eq!(Rat::dyadic(Int::from(n), e), r, "{n} {e}");
            }
        }
    }
    #[test]
    fn metered_forms_agree() {
        let v: Vec<Rat> = [(1, 1), (-3, 7), (5, 6), (-8, 1)].map(|(a, b)| Rat::frac(a, b).pow(13)).into_iter().chain([Rat::zero(), Rat::frac(-3, 4).pow(300), Rat::frac(9, 2).pow(-200)]).collect();
        for a in &v {
            for b in &v {
                assert_eq!((a.try_add(b).unwrap(), a.try_mul(b).unwrap()), (a + b, a * b));
            }
            for e in [-3, -2, 0, 1, 5].into_iter().filter(|e| *e >= 0 || !a.is_zero()) {
                assert_eq!(a.try_pow(e).unwrap(), a.pow(e));
            }
        }
    }
    /// Correct rounding, also beside a tie and among the smallest numbers.
    #[test]
    fn to_the_nearest_float() {
        let mut g = 88172645463325252u64;
        let mut r = |n: u64| {
            g ^= g << 13;
            g ^= g >> 7;
            g ^= g << 17;
            g % n
        };
        for i in 0..20_000 {
            // A float, the next one, and points at, just below and just above the middle.
            let b = if i % 4 == 0 { r(1 << 53) } else { r(0x7FEF_FFFF_FFFF_FFFF) };
            let (lo, hi) = (f64::from_bits(b), f64::from_bits(b + 1));
            let (l, h) = (Rat::from_f64(lo).unwrap(), Rat::from_f64(hi).unwrap());
            let mid = (&l + &h) * Rat::frac(1, 2);
            let tiny = (&h - &l) * Rat::new(Int::ONE, Int::from(3) * Int::ONE.shl(r(300) as usize));
            assert_eq!((&mid + &tiny).to_f64(), hi, "{lo:e}");
            assert_eq!((&mid - &tiny).to_f64(), lo, "{lo:e}");
            assert_eq!((-&mid).to_f64(), if b % 2 == 0 { -lo } else { -hi }, "{lo:e}");
            assert_eq!(l.to_f64(), lo);
        }
        assert_eq!(Rat::from(10).pow(400).to_f64(), f64::INFINITY);
        assert_eq!(Rat::from(10).pow(-400).to_f64(), 0.0);
        assert_eq!(Rat::from_f64(f64::MAX).unwrap().to_f64(), f64::MAX);
    }
}
