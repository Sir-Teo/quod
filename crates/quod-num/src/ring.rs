//! What coefficients have in common, so that one polynomial algorithm serves all of them.
use crate::{Int, Rat};

/// A commutative ring with exact elements. The ring is a value, because the modulus belongs to it and not to its elements.
/// Sums of products go through an accumulator that may be wider or lazier than an element; that is where the speed is.
///
/// Every operation is right for every argument. The algorithm that uses the ring charges the meter for its own loops.
/// An operation that is itself a computation, such as a product in Q\[t\]/(m), may charge for its work too. If it is
/// stopped, what it returns means nothing: every algorithm that multiplies or divides in a ring returns an `Option` and
/// looks at `work::stopped()` before it gives an answer. Numbers with errors, such as `RealBall`, are not a ring in this
/// sense: `is_zero` has no answer for them.
pub trait Ring: Clone {
    type C: Clone + PartialEq + std::fmt::Debug;
    type Acc: Clone + Default;
    fn zero(&self) -> Self::C;
    fn one(&self) -> Self::C;
    fn from_int(&self, n: &Int) -> Self::C;
    fn is_zero(&self, a: &Self::C) -> bool;
    fn neg(&self, a: &Self::C) -> Self::C;
    fn add(&self, a: &Self::C, b: &Self::C) -> Self::C;
    fn mul(&self, a: &Self::C, b: &Self::C) -> Self::C;
    /// `a / b` when that is in the ring.
    fn div(&self, a: &Self::C, b: &Self::C) -> Option<Self::C>;
    /// Could the accumulator hold a sum of `n` products of numbers of these sizes?
    fn fits(&self, n: usize, a_bits: u32, b_bits: u32) -> bool {
        let _ = (n, a_bits, b_bits);
        true
    }
    /// Size of an element for `fits`; 0 where it does not matter.
    fn bits(&self, a: &Self::C) -> u32 {
        let _ = a;
        0
    }
    fn mul_add(&self, acc: &mut Self::Acc, a: &Self::C, b: &Self::C);
    fn finish(&self, acc: Self::Acc) -> Self::C;
    fn sub(&self, a: &Self::C, b: &Self::C) -> Self::C {
        self.add(a, &self.neg(b))
    }
}
/// Whole numbers of any size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Integers;
/// Whole numbers in machine words, with 128-bit accumulators. For speed only: an algorithm asks `fits` first and uses
/// `Integers` where it says no. Adding up a product of larger numbers is a mistake in the algorithm and panics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmallInts;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rationals;
/// Remainders modulo a prime below 2^63. Elements are in `0..p`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zp {
    p: u64,
}

macro_rules! by_operators {
    ($t:ty) => {
        fn is_zero(&self, a: &$t) -> bool {
            a.is_zero()
        }
        fn neg(&self, a: &$t) -> $t {
            -a
        }
        fn add(&self, a: &$t, b: &$t) -> $t {
            a + b
        }
        fn mul(&self, a: &$t, b: &$t) -> $t {
            a * b
        }
    };
}
fn exact(a: &Int, b: &Int) -> Option<Int> {
    if b.is_zero() {
        return None;
    }
    let (q, r) = a.divrem(b);
    r.is_zero().then_some(q)
}
impl Ring for Integers {
    type C = Int;
    type Acc = Int;
    by_operators!(Int);
    fn zero(&self) -> Int {
        Int::ZERO
    }
    fn one(&self) -> Int {
        Int::ONE
    }
    fn from_int(&self, n: &Int) -> Int {
        n.clone()
    }
    fn div(&self, a: &Int, b: &Int) -> Option<Int> {
        exact(a, b)
    }
    fn mul_add(&self, acc: &mut Int, a: &Int, b: &Int) {
        *acc = &*acc + &(a * b);
    }
    fn finish(&self, acc: Int) -> Int {
        acc
    }
}
impl Ring for SmallInts {
    type C = Int;
    type Acc = i128;
    by_operators!(Int);
    fn zero(&self) -> Int {
        Int::ZERO
    }
    fn one(&self) -> Int {
        Int::ONE
    }
    fn from_int(&self, n: &Int) -> Int {
        n.clone()
    }
    fn div(&self, a: &Int, b: &Int) -> Option<Int> {
        exact(a, b)
    }
    fn bits(&self, a: &Int) -> u32 {
        a.to_i64().map_or(200, |x| 64 - x.unsigned_abs().leading_zeros())
    }
    fn fits(&self, n: usize, a: u32, b: u32) -> bool {
        a + b + (usize::BITS - n.leading_zeros()) < 127
    }
    #[inline]
    fn mul_add(&self, acc: &mut i128, a: &Int, b: &Int) {
        let word = |x: &Int| x.to_i64().expect("numbers too large for this ring; ask `fits` first") as i128;
        *acc = acc.checked_add(word(a) * word(b)).expect("too many numbers for this ring; ask `fits` first");
    }
    fn finish(&self, acc: i128) -> Int {
        if let Ok(x) = i64::try_from(acc) {
            return Int::from(x);
        }
        let m = acc.unsigned_abs();
        let m = &Int::from((m >> 64) as u64).shl(64) + &Int::from(m as u64);
        if acc < 0 { -m } else { m }
    }
}
impl Ring for Rationals {
    type C = Rat;
    type Acc = Option<Rat>;
    by_operators!(Rat);
    fn zero(&self) -> Rat {
        Rat::zero()
    }
    fn one(&self) -> Rat {
        Rat::from(1)
    }
    fn from_int(&self, n: &Int) -> Rat {
        Rat::from(n.clone())
    }
    fn div(&self, a: &Rat, b: &Rat) -> Option<Rat> {
        (!b.is_zero()).then(|| a / b)
    }
    fn mul_add(&self, acc: &mut Option<Rat>, a: &Rat, b: &Rat) {
        let p = a * b;
        *acc = Some(acc.as_ref().map_or(p.clone(), |x| x + &p));
    }
    fn finish(&self, acc: Option<Rat>) -> Rat {
        acc.unwrap_or_else(Rat::zero)
    }
}
impl Zp {
    /// `None` unless `p` is a prime below 2^63.
    pub fn new(p: u64) -> Option<Zp> {
        (p < 1 << 63 && crate::prime::is_prime(&Int::from(p)) == Some(true)).then_some(Zp { p })
    }
    pub fn modulus(&self) -> u64 {
        self.p
    }
    pub fn pow(&self, a: u64, mut e: u64) -> u64 {
        let (mut b, mut r) = (a, 1 % self.p);
        while e > 0 {
            if e & 1 == 1 {
                r = self.mul(&r, &b);
            }
            b = self.mul(&b, &b);
            e >>= 1;
        }
        r
    }
}
impl Ring for Zp {
    type C = u64;
    /// Low and high word of a lazily reduced sum.
    type Acc = u128;
    fn zero(&self) -> u64 {
        0
    }
    fn one(&self) -> u64 {
        1 % self.p
    }
    fn from_int(&self, n: &Int) -> u64 {
        let r = n.divrem(&Int::from(self.p)).1;
        let r = if r.is_neg() { &r + &Int::from(self.p) } else { r };
        r.to_u64().unwrap_or(0)
    }
    fn is_zero(&self, a: &u64) -> bool {
        *a == 0
    }
    fn neg(&self, a: &u64) -> u64 {
        if *a == 0 { 0 } else { self.p - a }
    }
    #[inline]
    fn add(&self, a: &u64, b: &u64) -> u64 {
        let s = a + b;
        if s >= self.p { s - self.p } else { s }
    }
    #[inline]
    fn mul(&self, a: &u64, b: &u64) -> u64 {
        (*a as u128 * *b as u128 % self.p as u128) as u64
    }
    fn div(&self, a: &u64, b: &u64) -> Option<u64> {
        (*b != 0).then(|| self.mul(a, &self.pow(*b, self.p - 2)))
    }
    #[inline]
    fn mul_add(&self, acc: &mut u128, a: &u64, b: &u64) {
        // Products are below 2^126, so one conditional subtraction keeps the sum below 2^127.
        *acc += *a as u128 * *b as u128;
        let k = (self.p as u128 * self.p as u128) << 1;
        if *acc >= k {
            *acc -= k;
        }
    }
    fn finish(&self, acc: u128) -> u64 {
        (acc % self.p as u128) as u64
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lazy_sums_agree() {
        for p in [2, 3, 97, (1 << 31) - 1, (1 << 61) - 1, 9_223_372_036_854_775_783] {
            let r = Zp::new(p).unwrap();
            let (mut lazy, mut plain) = (0u128, 0u64);
            for k in 0..1000u64 {
                let (a, b) = (p - 1 - k % p, (k * k + 7) % p);
                r.mul_add(&mut lazy, &a, &b);
                plain = r.add(&plain, &r.mul(&a, &b));
            }
            assert_eq!(r.finish(lazy), plain);
            assert_eq!(r.div(&(5 % p), &(1 % p)), Some(5 % p));
            assert_eq!(r.from_int(&Int::from(-1i64)), p - 1);
        }
        assert!(Zp::new(15).is_none());
        let mut a = 0i128;
        SmallInts.mul_add(&mut a, &Int::from(i64::MIN), &Int::from(i64::MAX));
        assert_eq!(SmallInts.finish(a), &Int::from(i64::MIN) * &Int::from(i64::MAX));
    }
    #[test]
    #[should_panic(expected = "ask `fits` first")]
    fn small_numbers_only() {
        SmallInts.mul_add(&mut 0, &Int::ONE.shl(70), &Int::from(3));
    }
}
