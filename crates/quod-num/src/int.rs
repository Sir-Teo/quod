use crate::{div, euclid, mul};
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::*;
use std::sync::Arc;

/// Arbitrary-precision integer. `Big` is used only when the value does not fit in an `i64`,
/// so equality and hashing can be structural.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Int(Repr);

#[derive(Clone, PartialEq, Eq, Hash)]
enum Repr {
    Small(i64),
    Big(Arc<Big>), // one word, cheap to clone
}
use Repr::*;

/// Numbers of up to this many limbs live in the shared cell itself, so making one costs a single allocation.
const SHORT: usize = 7;
/// Results of up to this many limbs are worked out on the stack.
const STACK: usize = 16;
/// Sign and little-endian magnitude without leading zeros; at least two limbs unless the single one exceeds an `i64`.
enum Big {
    Short { neg: bool, len: u8, limbs: [u64; SHORT] },
    Long(bool, Vec<u64>),
}
impl Big {
    fn neg(&self) -> bool {
        match self {
            Big::Short { neg, .. } | Big::Long(neg, _) => *neg,
        }
    }
    fn mag(&self) -> &[u64] {
        match self {
            Big::Short { len, limbs, .. } => &limbs[..*len as usize],
            Big::Long(_, v) => v,
        }
    }
}
impl PartialEq for Big {
    fn eq(&self, o: &Big) -> bool {
        self.neg() == o.neg() && self.mag() == o.mag()
    }
}
impl Eq for Big {}
impl Hash for Big {
    fn hash<H: Hasher>(&self, h: &mut H) {
        (self.neg(), self.mag()).hash(h)
    }
}

// ---------- magnitude arithmetic ----------
fn trim(v: &mut Vec<u64>) {
    while v.last() == Some(&0) {
        v.pop();
    }
}
fn mcmp(a: &[u64], b: &[u64]) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
}
/// Writes a + b; `r` has one limb more than the longer of them.
fn add_to(r: &mut [u64], a: &[u64], b: &[u64]) {
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut c = 0u128;
    for i in 0..a.len() {
        let s = a[i] as u128 + *b.get(i).unwrap_or(&0) as u128 + c;
        r[i] = s as u64;
        c = s >> 64;
    }
    r[a.len()] = c as u64;
}
/// Writes a - b, which must not be negative; `r` is as long as `a`.
fn sub_to(r: &mut [u64], a: &[u64], b: &[u64]) {
    let mut borrow = false;
    for i in 0..a.len() {
        let (d, b1) = a[i].overflowing_sub(*b.get(i).unwrap_or(&0));
        let (d, b2) = d.overflowing_sub(borrow as u64);
        r[i] = d;
        borrow = b1 | b2;
    }
    debug_assert!(!borrow);
}
fn trimmed(a: &[u64]) -> &[u64] {
    let mut n = a.len();
    while n > 0 && a[n - 1] == 0 {
        n -= 1;
    }
    &a[..n]
}
fn mmul(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut r = vec![0; a.len() + b.len()];
    mul::product(&mut r, a, b);
    r
}
/// Writes a * 2^n into zeros; `r` has n / 64 + 1 limbs more than `a`.
fn shl_to(r: &mut [u64], a: &[u64], n: usize) {
    let (w, b) = (n / 64, n % 64);
    if b == 0 {
        r[w..w + a.len()].copy_from_slice(a);
    } else {
        let mut c = 0;
        for (i, &x) in a.iter().enumerate() {
            r[w + i] = (x << b) | c;
            c = x >> (64 - b);
        }
        r[w + a.len()] = c;
    }
}
/// Writes a / 2^n; `r` has n / 64 limbs fewer than `a`, and at least one.
fn shr_to(r: &mut [u64], a: &[u64], n: usize) {
    let (w, b) = (n / 64, n % 64);
    let a = &a[w..];
    for i in 0..a.len() {
        r[i] = if b == 0 { a[i] } else { (a[i] >> b) | (a.get(i + 1).unwrap_or(&0) << (64 - b)) };
    }
}
// ---------- public API ----------
impl Default for Int {
    fn default() -> Int {
        Int::ZERO
    }
}
/// About a tenth of a second. Operations that take longer are cut in pieces where they can be interrupted.
const LONG: u64 = 1 << 26;
/// Quotients and divisors of fewer limbs are divided by the school method.
const HALVES: usize = 80;
/// From so many limbs on a reciprocal is the quicker way, even for a single quotient.
const RECIPROCAL: usize = 8000;
/// `*` or `try_mul`.
pub(crate) type Product = fn(&Int, &Int) -> Option<Int>;
/// Quotient and remainder of numbers that are not negative. `b` begins with a one, and the quotient is not longer than it.
fn halve(a: Int, b: &Int, mul: Product) -> Option<(Int, Int)> {
    let long = a.len().saturating_sub(b.len());
    if long < HALVES {
        return Some(a.divrem(b));
    }
    // Divided by the first digits of b, then corrected for the others.
    let step = |a: &Int, at: usize, k: usize, b: &Int, top: &Int, low: &Int| {
        let high = a.shr(at + k);
        let rest = a.low(at + k);
        let (mut q, r) = halve(high, top, mul)?;
        let mut r = r.shl(at + k) + rest - mul(&q, low)?.shl(at);
        while r.is_neg() {
            q = q - Int::ONE;
            r = r + b.shl(at);
        }
        Some((q, r))
    };
    if b.len() > long + 2 {
        // A short quotient depends on as many of the first digits, and one word more leaves an error of one at most
        let k = (b.len() - long - 1) * 64;
        return step(&a, 0, k, b, &b.shr(k), &b.low(k));
    }
    let k = long / 2 * 64;
    let (top, low) = (b.shr(k), b.low(k));
    let (q, r) = step(&a, k, k, b, &top, &low)?;
    let (p, r) = step(&r, 0, k, b, &top, &low)?;
    Some((q.shl(k) + p, r))
}
/// A divisor with its reciprocal, so that dividing by it takes two products.
pub(crate) struct Divisor {
    b: Int,
    bits: usize,
    /// The most bits that a quotient may have
    long: usize,
    /// 2^(bits + long) / b, up to a few units
    v: Int,
}
impl Divisor {
    /// For b > 0 and quotients of up to `long` bits, which are not fewer than b has.
    pub(crate) fn new(b: &Int, long: usize, mul: Product) -> Option<Divisor> {
        let bits = b.bits();
        Some(Divisor { bits, long, v: Divisor::reciprocal(&b.shl(long - bits), long, mul)?, b: b.clone() })
    }
    /// 2^(2 n) / b for a number of n bits.
    fn reciprocal(b: &Int, n: usize, mul: Product) -> Option<Int> {
        if n < HALVES * 64 {
            return Some(Int::ONE.shl(2 * n).divrem(b).0);
        }
        // Newton's step doubles the digits of the reciprocal of the first half: v + v (2^2n - b v) / 2^2n
        let h = n / 2 + 8;
        let v = Divisor::reciprocal(&b.shr(n - h), h, mul)?;
        let rest = Int::ONE.shl(n + h) - mul(b, &v)?;
        let more = mul(&v, &rest.shr(n - h))?.shr(3 * h - n);
        Some(v.shl(n - h) + more)
    }
    /// Quotient and remainder of 0 <= a < 2^(bits + long).
    pub(crate) fn divide(&self, a: &Int, mul: Product) -> Option<(Int, Int)> {
        if a < &self.b {
            return Some((Int::ZERO, a.clone()));
        }
        let mut q = mul(&a.shr(self.bits - 2), &self.v)?.shr(self.long + 2);
        let mut r = a - &mul(&q, &self.b)?;
        while r.is_neg() {
            (q, r) = (q - Int::ONE, r + &self.b);
        }
        while r >= self.b {
            (q, r) = (q + Int::ONE, r - &self.b);
        }
        Some((q, r))
    }
}
impl Int {
    pub const ZERO: Int = Int(Small(0));
    pub const ONE: Int = Int(Small(1));

    fn from_mag(neg: bool, mut m: Vec<u64>) -> Int {
        trim(&mut m);
        if m.len() <= SHORT { Int::from_slice(neg, &m) } else { Int(Big(Arc::new(Big::Long(neg, m)))) }
    }
    fn from_slice(neg: bool, m: &[u64]) -> Int {
        let m = trimmed(m);
        match m.len() {
            0 => Int(Small(0)),
            1 if !neg && m[0] <= i64::MAX as u64 => Int(Small(m[0] as i64)),
            1 if neg && m[0] <= 1 << 63 => Int(Small((m[0] as i64).wrapping_neg())),
            len if len <= SHORT => {
                let mut limbs = [0; SHORT];
                limbs[..len].copy_from_slice(m);
                Int(Big(Arc::new(Big::Short { neg, len: len as u8, limbs })))
            }
            _ => Int(Big(Arc::new(Big::Long(neg, m.to_vec())))),
        }
    }
    /// The number whose `n` limbs `f` writes over zeros.
    fn build(neg: bool, n: usize, f: impl FnOnce(&mut [u64])) -> Int {
        if n <= STACK {
            let mut r = [0; STACK];
            f(&mut r[..n]);
            Int::from_slice(neg, &r[..n])
        } else {
            let mut v = vec![0; n];
            f(&mut v);
            Int::from_mag(neg, v)
        }
    }
    fn parts<'a>(&'a self, buf: &'a mut [u64; 1]) -> (bool, &'a [u64]) {
        match &self.0 {
            Small(0) => (false, &[]),
            Small(x) => {
                buf[0] = x.unsigned_abs();
                (*x < 0, &buf[..])
            }
            Big(b) => (b.neg(), b.mag()),
        }
    }
    /// Little-endian limbs of the magnitude.
    pub(crate) fn limbs(&self) -> Vec<u64> {
        let mut b = [0];
        self.parts(&mut b).1.to_vec()
    }
    pub(crate) fn from_limbs(m: Vec<u64>) -> Int {
        Int::from_mag(false, m)
    }
    /// The sum of parts\[i\] 2^(64 width i). Every part must be shorter than `width` limbs.
    pub fn joined(parts: &[Int], width: usize) -> Int {
        let side = |neg: bool| {
            let mut v = vec![0; if parts.iter().any(|p| p.is_neg() == neg) { parts.len() * width } else { 0 }];
            for (p, to) in parts.iter().zip(v.chunks_mut(width)).filter(|x| x.0.is_neg() == neg) {
                let mut b = [0];
                let m = p.parts(&mut b).1;
                to[..m.len()].copy_from_slice(m);
            }
            Int::from_mag(false, v)
        };
        side(false) - side(true)
    }
    /// The first `n` parts from -2^(64 width - 1) to 2^(64 width - 1) of which `joined` makes this number.
    pub fn split(&self, width: usize, n: usize) -> Vec<Int> {
        let mut b = [0];
        let (neg, m) = self.parts(&mut b);
        let mut up = false;
        (0..n).map(|i| {
            let (from, to) = ((i * width).min(m.len()), ((i + 1) * width).min(m.len()));
            let mut d = m[from..to].to_vec();
            d.resize(width, 0);
            let add = |d: &mut Vec<u64>| d.iter_mut().fold(true, |c, x| { let (y, o) = x.overflowing_add(c as u64); *x = y; o });
            let over = up && add(&mut d);
            up = over || d[width - 1] >> 63 == 1;
            if up {
                d.iter_mut().for_each(|x| *x = !*x);
                add(&mut d);
            }
            Int::from_slice(neg != up, &d)
        }).collect()
    }
    /// Whether it is below 0, and the limbs of the magnitude, lowest first and without zeros at the end.
    pub fn with_limbs<T>(&self, f: impl FnOnce(bool, &[u64]) -> T) -> T {
        let mut b = [0];
        let (neg, m) = self.parts(&mut b);
        f(neg, m)
    }
    /// d0 + r0 (d1 + r1 (d2 + ...)) for the digits d and the radices r, all of them below 2^32.
    pub fn of_mixed_radix(digits: &[u64], radices: &[u64]) -> Int {
        let mut v: Vec<u64> = Vec::with_capacity(digits.len() / 2 + 2);
        let start = digits.len() / 2 * 2;
        if let Some(d) = digits.get(start) {
            v.push(*d);
        }
        // Two digits at a time make one limb.
        for i in (0..start).step_by(2).rev() {
            let (by, mut carry) = ((radices[i] * radices[i + 1]) as u128, (digits[i] + radices[i] * digits[i + 1]) as u128);
            for x in &mut v {
                carry += *x as u128 * by;
                *x = carry as u64;
                carry >>= 64;
            }
            if carry > 0 {
                v.push(carry as u64);
            }
        }
        Int::from_mag(false, v)
    }
    /// Sign byte (1 = negative) followed by the little-endian magnitude without leading zeros. Stable across versions.
    pub fn to_le_bytes(&self) -> Vec<u8> {
        let mut b = [0];
        let (neg, m) = self.parts(&mut b);
        let mut v = vec![neg as u8];
        m.iter().for_each(|w| v.extend(w.to_le_bytes()));
        while v.len() > 1 && v.last() == Some(&0) {
            v.pop();
        }
        v
    }
    pub fn from_le_bytes(b: &[u8]) -> Option<Int> {
        let (s, m) = b.split_first()?;
        let m = m.chunks(8).map(|c| c.iter().rev().fold(0u64, |a, x| a << 8 | *x as u64)).collect();
        if *s > 1 { None } else { Some(Int::from_mag(*s == 1, m)) }
    }
    pub fn is_zero(&self) -> bool {
        matches!(self.0, Small(0))
    }
    pub fn is_one(&self) -> bool {
        matches!(self.0, Small(1))
    }
    pub fn is_neg(&self) -> bool {
        match &self.0 {
            Small(x) => *x < 0,
            Big(b) => b.neg(),
        }
    }
    pub fn is_even(&self) -> bool {
        match &self.0 {
            Small(x) => x & 1 == 0,
            Big(b) => b.mag()[0] & 1 == 0,
        }
    }
    /// How often 2 divides the number; 0 for 0.
    pub fn twos(&self) -> usize {
        let mut b = [0];
        let m = self.parts(&mut b).1;
        m.iter().position(|w| *w != 0).map_or(0, |i| 64 * i + m[i].trailing_zeros() as usize)
    }
    pub fn signum(&self) -> i32 {
        if self.is_zero() { 0 } else if self.is_neg() { -1 } else { 1 }
    }
    pub fn abs(&self) -> Int {
        if self.is_neg() { -self } else { self.clone() }
    }
    pub fn to_i64(&self) -> Option<i64> {
        match self.0 {
            Small(x) => Some(x),
            _ => None,
        }
    }
    pub fn to_u64(&self) -> Option<u64> {
        match &self.0 {
            Small(x) if *x >= 0 => Some(*x as u64),
            Big(b) if !b.neg() && b.mag().len() == 1 => Some(b.mag()[0]),
            _ => None,
        }
    }
    /// Units of work for a product of numbers with this many bits. Operations on `Int` always finish and are always right,
    /// so whoever multiplies numbers of unknown size charges this first, and does not start if it is refused.
    pub fn mul_cost(a: u64, b: u64) -> u64 {
        mul::cost(a.max(b) / 64 + 1, a.min(b) / 64 + 1)
    }
    /// Number of bits in the magnitude.
    pub fn bits(&self) -> usize {
        let mut b = [0];
        let m = self.parts(&mut b).1;
        m.last().map_or(0, |t| m.len() * 64 - t.leading_zeros() as usize)
    }
    pub fn to_f64(&self) -> f64 {
        if let Small(x) = self.0 {
            return x as f64;
        }
        let bits = self.bits();
        if bits > 1100 {
            return if self.is_neg() { f64::NEG_INFINITY } else { f64::INFINITY };
        }
        // Keep 64 leading bits with a sticky bit so the final rounding is correct.
        let sh = bits - 64;
        let a = self.abs();
        let top = a.shr(sh);
        let sticky = top.shl(sh) != a;
        let mut t = top.to_u64().unwrap();
        if sticky {
            t |= 1;
        }
        let v = t as f64 * 2f64.powi(sh as i32);
        if self.is_neg() { -v } else { v }
    }
    /// Quotient truncated toward zero, and remainder with the sign of `self`.
    pub fn divrem(&self, o: &Int) -> (Int, Int) {
        if let (Small(a), Small(b)) = (&self.0, &o.0) {
            if let (Some(q), Some(r)) = (a.checked_div(*b), a.checked_rem(*b)) {
                return (Int(Small(q)), Int(Small(r)));
            }
        }
        if Int::is_long(self.len(), o.len()) {
            let mul = |a: &Int, b: &Int| {
                crate::work::spend(Int::mul_cost(a.bits() as u64, b.bits() as u64));
                Some(a * b)
            };
            return self.divide(o, mul).expect("nothing stops it");
        }
        let (mut x, mut y) = ([0], [0]);
        let (na, a) = self.parts(&mut x);
        let (nb, b) = o.parts(&mut y);
        if a.len() * b.len() > 4096 {
            crate::work::spend((a.len().saturating_sub(b.len()) * b.len() / 3) as u64);
        }
        assert!(!b.is_empty(), "division by zero");
        if mcmp(a, b) == Ordering::Less {
            return (Int::ZERO, self.clone());
        }
        if let [d] = b {
            let mut r = 0;
            let q = Int::build(na != nb, a.len(), |q| {
                q.copy_from_slice(a);
                r = div::Small::new(*d).divide(q);
            });
            return (q, Int::from_slice(na, &[r]));
        }
        let s = b[b.len() - 1].leading_zeros() as usize;
        let (n, mut r) = (b.len(), Int::ZERO);
        let mut long = |u: &mut [u64], v: &mut [u64]| {
            shl_to(u, a, s);
            shl_to(v, b, s);
            let q = Int::build(na != nb, a.len() - n + 1, |q| div::school(q, u, &v[..n]));
            r = Int::build(na, n, |t| shr_to(t, &u[..n], s));
            q
        };
        let q = if a.len() < STACK { long(&mut [0; STACK][..a.len() + 1], &mut [0; STACK][..n + 1]) } else { long(&mut vec![0; a.len() + 1], &mut vec![0; n + 1]) };
        (q, r)
    }
    /// Quotient rounded toward negative infinity; the remainder has the sign of `o`.
    pub fn div_floor(&self, o: &Int) -> (Int, Int) {
        let (q, r) = self.divrem(o);
        if !r.is_zero() && r.is_neg() != o.is_neg() { (q - Int::ONE, r + o) } else { (q, r) }
    }
    pub fn shl(&self, n: usize) -> Int {
        let mut b = [0];
        let (neg, m) = self.parts(&mut b);
        if m.is_empty() {
            return Int::ZERO;
        }
        Int::build(neg, m.len() + n / 64 + 1, |r| shl_to(r, m, n))
    }
    /// Shift the magnitude right (rounds toward zero).
    pub fn shr(&self, n: usize) -> Int {
        let mut b = [0];
        let (neg, m) = self.parts(&mut b);
        let w = n / 64;
        if w >= m.len() { Int::ZERO } else { Int::build(neg, m.len() - w, |r| shr_to(r, m, n)) }
    }
    pub fn pow(&self, mut e: u64) -> Int {
        let (mut b, mut r) = (self.clone(), Int::ONE);
        while e > 0 {
            if e & 1 == 1 {
                r = &r * &b;
            }
            e >>= 1;
            if e > 0 {
                b = &b * &b;
            }
        }
        r
    }
    pub fn gcd(&self, o: &Int) -> Int {
        euclid::gcd(self, o, |_| true, |a, b| Some(a.divrem(b)), |a, b| Some(a * b)).expect("nothing stops it")
    }
    pub fn lcm(&self, o: &Int) -> Int {
        if self.is_zero() || o.is_zero() {
            return Int::ZERO;
        }
        (self / &self.gcd(o) * o).abs()
    }
    /// Returns (g, s, t) with g = gcd(a, b) = s*a + t*b.
    pub fn xgcd(&self, o: &Int) -> (Int, Int, Int) {
        euclid::extended(self, o, |_| true, |a, b| Some(a.divrem(b)), |a, b| Some(a * b)).expect("nothing stops it")
    }
    /// `xgcd`, or `None` when the budget is gone.
    pub fn try_xgcd(&self, o: &Int) -> Option<(Int, Int, Int)> {
        euclid::extended(self, o, crate::work::spend, Int::try_divrem, Int::try_mul)
    }
    /// The number that the bits from number n on make, of which there are at most 128.
    pub(crate) fn shr_u128(&self, n: usize) -> u128 {
        let mut b = [0];
        let m = self.parts(&mut b).1;
        let at = |i: usize| m.get(n / 64 + i).copied().unwrap_or(0) as u128;
        let (low, s) = (at(0) | at(1) << 64, n % 64);
        if s == 0 { low } else { low >> s | at(2) << (128 - s) }
    }
    /// The last n bits of the magnitude, with the sign.
    pub(crate) fn low(&self, n: usize) -> Int {
        let mut b = [0];
        let (neg, m) = self.parts(&mut b);
        if n >= m.len() * 64 {
            return self.clone();
        }
        Int::build(neg, n / 64 + 1, |r| {
            r.copy_from_slice(&m[..n / 64 + 1]);
            r[n / 64] &= (1 << (n % 64)) - 1;
        })
    }
    /// p x + q y in one go, for |p| and |q| below 2^62.
    pub(crate) fn combined(p: i64, x: &Int, q: i64, y: &Int) -> Int {
        let (mut bx, mut by) = ([0], [0]);
        let ((nx, x), (ny, y)) = (x.parts(&mut bx), y.parts(&mut by));
        let (p, q) = (if nx { -p } else { p } as i128, if ny { -q } else { q } as i128);
        let n = x.len().max(y.len()) + 1;
        let mut neg = false;
        let r = |r: &mut [u64]| {
            let mut over = 0i128;
            for (k, r) in r.iter_mut().enumerate() {
                over += p * x.get(k).copied().unwrap_or(0) as i128 + q * y.get(k).copied().unwrap_or(0) as i128;
                *r = over as u64;
                over >>= 64;
            }
            neg = over < 0;
            if neg {
                let mut c = true;
                for r in r.iter_mut() {
                    (*r, c) = (!*r).overflowing_add(c as u64);
                }
            }
        };
        let m = Int::build(false, n, r);
        if neg { -m } else { m }
    }
    /// Floor of the k-th root of a non-negative integer.
    pub fn root(&self, k: u64) -> Int {
        self.newton(k, |n, x, k| Some(n / &x.pow(k - 1))).expect("nothing stops it")
    }
    /// `root`, or `None` when the budget is gone.
    pub fn try_root(&self, k: u64) -> Option<Int> {
        self.newton(k, |n, x, k| Some(n.try_divrem(&x.try_pow(k - 1)?)?.0))
    }
    /// Newton iteration from above. `quot(n, x, k)` is n / x^(k-1).
    fn newton(&self, k: u64, quot: fn(&Int, &Int, u64) -> Option<Int>) -> Option<Int> {
        assert!(!self.is_neg() && k > 0);
        if self.is_zero() || k == 1 {
            return Some(self.clone());
        }
        if k as usize >= self.bits() {
            return Some(Int::ONE);
        }
        let len = self.bits() / k as usize;
        // The first half of the digits comes from the root of the first half of the number.
        let half = len / 2;
        let mut x = if half >= 24 {
            (self.shr(half * k as usize).newton(k, quot)? + Int::ONE).shl(half)
        } else if self.bits() < 1000 {
            // Rounded up by more than the error of a machine number with this exponent
            let r = self.to_f64().powf(1.0 / k as f64);
            Int::from((r * (1.0 + 1e-13)) as i64 + 1)
        } else {
            Int::ONE.shl(len + 1)
        };
        // Numbers not below the root stay so, and the first whose power is not too large is the root.
        loop {
            let y = (&x * &Int::from(k - 1) + quot(self, &x, k)?) / Int::from(k);
            if y >= x {
                return Some(x);
            }
            x = y;
            if k == 2 && &x * &x <= *self {
                return Some(x);
            }
        }
    }
    /// The product, charged to the meter as it goes. `None` when the budget is gone. Use the `try_` functions wherever a
    /// person decides how large the numbers are: the others cannot be interrupted.
    pub fn try_mul(&self, o: &Int) -> Option<Int> {
        if let (Small(_), Small(_)) = (&self.0, &o.0) {
            return Some(self * o);
        }
        let (n, m) = (self.bits(), o.bits());
        let cost = Int::mul_cost(n as u64, m as u64);
        if cost < LONG {
            return crate::work::spend(cost).then(|| self * o);
        }
        if n < m {
            return o.try_mul(self);
        }
        // In halves, so that the clock is looked at in between.
        let k = n / 128 * 64;
        let half = |x: &Int| {
            let hi = x.abs().shr(k);
            let lo = x.abs() - hi.shl(k);
            (hi, lo)
        };
        let ((a, b), (c, d)) = (half(self), half(o));
        let r = if c.is_zero() {
            a.try_mul(&d)?.shl(k) + b.try_mul(&d)?
        } else {
            let (hi, lo) = (a.try_mul(&c)?, b.try_mul(&d)?);
            let mid = (a + b).try_mul(&(c + d))? - &hi - &lo;
            (hi.shl(k) + mid).shl(k) + lo
        };
        Some(if self.is_neg() != o.is_neg() { -r } else { r })
    }
    /// `pow`, or `None` when the budget does not allow it.
    pub fn try_pow(&self, mut e: u64) -> Option<Int> {
        let (mut b, mut r) = (self.clone(), Int::ONE);
        while e > 0 {
            if e & 1 == 1 {
                r = r.try_mul(&b)?;
            }
            e >>= 1;
            if e > 0 {
                b = b.try_mul(&b)?;
            }
        }
        Some(r)
    }
    /// `gcd`, or `None` when the budget does not allow it.
    pub fn try_gcd(&self, o: &Int) -> Option<Int> {
        euclid::gcd(self, o, crate::work::spend, Int::try_divrem, Int::try_mul)
    }
    /// `divrem`, or `None` when the budget is gone.
    pub fn try_divrem(&self, o: &Int) -> Option<(Int, Int)> {
        let r = if Int::is_long(self.len(), o.len()) { self.divide(o, Int::try_mul)? } else { self.divrem(o) };
        crate::work::spend(1 + self.len() as u64 / 8).then_some(r)
    }
    pub(crate) fn len(&self) -> usize {
        self.bits().div_ceil(64)
    }
    /// From here on the quotient is found in halves.
    fn is_long(a: usize, b: usize) -> bool {
        b >= HALVES && a >= b + HALVES
    }
    /// Division as fast as multiplication, but for a factor (Burnikel and Ziegler).
    fn divide(&self, o: &Int, mul: Product) -> Option<(Int, Int)> {
        // The divisor has to begin with a one.
        let s = (64 - o.bits() % 64) % 64;
        let (a, b) = (self.abs().shl(s), o.abs().shl(s));
        let mut one = [0];
        let (a, n) = (a.parts(&mut one).1, b.len());
        let ready = if n >= RECIPROCAL || a.len() > 4 * n && n >= 4 * HALVES { Some(Divisor::new(&b, n * 64, mul)?) } else { None };
        let (mut q, mut r) = (vec![0; a.len().next_multiple_of(n)], Int::ZERO);
        for (part, q) in a.chunks(n).zip(q.chunks_mut(n)).rev() {
            let part = r.shl(n * 64) + Int::from_slice(false, part);
            // A quotient that is short beside the divisor is found from first digits
            let (d, rest) = match &ready { Some(b) if part.len() > n + n / 2 => b.divide(&part, mul)?, _ => halve(part, &b, mul)? };
            let mut one = [0];
            let d = d.parts(&mut one).1;
            q[..d.len()].copy_from_slice(d);
            r = rest;
        }
        let r = r.shr(s);
        Some((Int::from_slice(self.is_neg() != o.is_neg(), &q), if self.is_neg() { -r } else { r }))
    }
    /// The quotient by a divisor.
    pub(crate) fn over(&self, g: &Int) -> Option<Int> {
        if g.is_one() { Some(self.clone()) } else { Some(self.try_divrem(g)?.0) }
    }
    /// The remainder of self^e modulo m between 0 and m, for e >= 0. It cannot be interrupted: see `try_modpow`.
    pub fn modpow(&self, e: &Int, m: &Int) -> Int {
        self.power_modulo(e, m, |_| true).expect("nothing stops it")
    }
    /// `modpow`, or `None` when the budget is gone.
    pub fn try_modpow(&self, e: &Int, m: &Int) -> Option<Int> {
        self.power_modulo(e, m, crate::work::spend)
    }
    fn power_modulo(&self, e: &Int, m: &Int, go: fn(u64) -> bool) -> Option<Int> {
        let b = self.div_floor(m).1;
        let n = m.len();
        // The sign of a negative modulus is that of the remainder: the plain way has it from the division
        if n < 2 || m.is_neg() || e.bits() < 4 {
            return Int::by_windows(&b, e, Int::ONE.div_floor(m).1, |a, b| go(8 + 3 * (n * n) as u64).then(|| (a * b).div_floor(m).1));
        }
        if m.is_even() || n > 150 {
            let once = 3 * mul::cost(n as u64, n as u64) + 8;
            let by = if n > 20 { Some(Divisor::new(m, m.bits(), |a, b| Some(a * b))?) } else { None };
            return Int::by_windows(&b, e, Int::ONE, |x, y| {
                let p = go(once).then(|| x * y)?;
                Some(match &by { Some(d) => d.divide(&p, |a, b| Some(a * b))?.1, None => p.divrem(m).1 })
            });
        }
        // Montgomery: x stands for x B^n, and a product is divided by B^n from below, limb by limb, without a remainder
        let words = |x: &Int| { let mut v = x.limbs(); v.resize(n, 0); v };
        let m = words(m);
        let mut inverse = 1u64;
        for _ in 0..6 {
            inverse = inverse.wrapping_mul(2u64.wrapping_sub(m[0].wrapping_mul(inverse)));
        }
        let whole = Int::from_limbs(m.clone());
        let form = |x: &Int| words(&x.shl(64 * n).divrem(&whole).1);
        let reduced = |mut t: Vec<u64>| {
            mul::montgomery(&mut t, &m, inverse.wrapping_neg());
            t.drain(..n);
            t.truncate(n);
            t
        };
        let r = Int::by_windows(&form(&b), e, form(&Int::ONE), |x, y| {
            go(8 + 2 * (n * n) as u64).then_some(())?;
            let mut t = vec![0; 2 * n + 1];
            mul::product(&mut t[..2 * n], x, if std::ptr::eq(x, y) { x } else { y });
            Some(reduced(t))
        })?;
        let mut t = r;
        t.resize(2 * n + 1, 0);
        Some(Int::from_limbs(reduced(t)))
    }
    /// b^e by squares, with the powers of b up to the 2^k-th made before: a product for every k bits of e, not for every second.
    fn by_windows<T: Clone>(b: &T, e: &Int, one: T, mul: impl Fn(&T, &T) -> Option<T>) -> Option<T> {
        let bits = e.bits();
        let k = match bits { 0..=16 => 1, 17..=80 => 2, 81..=240 => 3, 241..=700 => 4, 701..=2000 => 5, _ => 6 };
        let mut powers = vec![one, b.clone()];
        while powers.len() < 1 << k.min(bits) {
            powers.push(mul(&powers[powers.len() - 1], b)?);
        }
        let digit = |i: usize| (0..k).rev().fold(0, |d, j| d << 1 | e.bit(i * k + j) as usize);
        let mut places = (0..bits.div_ceil(k)).rev();
        let mut r = powers[places.next().map_or(0, digit)].clone();
        for i in places {
            for _ in 0..k {
                r = mul(&r, &r)?;
            }
            let d = digit(i);
            if d > 0 {
                r = mul(&r, &powers[d])?;
            }
        }
        Some(r)
    }
    pub fn bit(&self, i: usize) -> bool {
        let mut b = [0];
        let m = self.parts(&mut b).1;
        m.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1)
    }
    pub fn parse(s: &str) -> Option<Int> {
        let (neg, d) = s.strip_prefix('-').map_or((false, s), |r| (true, r));
        if d.is_empty() || !d.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        // Cut at powers of ten that serve for every half of that length
        fn go(d: &str, fives: &[Int]) -> Int {
            if d.len() <= 18 {
                return Int::from(d.parse::<i64>().unwrap());
            }
            let Some((five, fives)) = fives.split_last() else { unreachable!("the shortest is 18") };
            let lo = 18 << fives.len();
            if d.len() <= lo {
                return go(d, fives);
            }
            let (a, b) = d.split_at(d.len() - lo);
            (go(a, fives) * five).shl(lo) + go(b, fives)
        }
        let mut fives = vec![Int::from(5).pow(18)];
        while 36 << (fives.len() - 1) < d.len() {
            fives.push(fives[fives.len() - 1].pow(2));
        }
        let v = go(d, &fives);
        Some(if neg { -v } else { v })
    }
    /// The number in decimal, or if it has many more than `most` digits its first ones, at least `most`. Writing all digits
    /// takes time that grows with the square of their number, and what is shown to a person is cut anyway.
    pub fn leading_text(&self, most: usize) -> String {
        let digits = (self.bits() as f64 * std::f64::consts::LOG10_2) as usize;
        if digits < most.saturating_mul(2).max(1000) {
            return self.to_string();
        }
        // The number is divided by 10^d, which is known to lie between lo 2^e and hi 2^e.
        let d = digits - most - 2;
        let size = most * 10 / 3 + 200;
        let (mut lo, mut hi, mut e) = (Int::ONE, Int::ONE, 0);
        for k in (0..usize::BITS - d.leading_zeros()).rev() {
            let ten = Int::from(if d >> k & 1 == 1 { 10 } else { 1 });
            (lo, hi, e) = (&(&lo * &lo) * &ten, &(&hi * &hi) * &ten, 2 * e);
            let s = hi.bits().saturating_sub(size);
            if s > 0 {
                (lo, hi, e) = (lo.shr(s), hi.shr(s) + Int::ONE, e + s);
            }
        }
        let x = self.abs();
        let top = x.shr(e);
        let (low, q) = (&top / &hi, &(&top + &Int::ONE) / &lo);
        // The two differ when the number is next to a multiple of 10^d, as a power of ten is.
        let q = if low == q || x >= &q * &Int::from(10).pow(d as u64) { q } else { low };
        format!("{}{q}", if self.is_neg() { "-" } else { "" })
    }
    pub fn factorial(n: u64) -> Int {
        // In a scope without limits there is always an answer
        Int::try_factorial(n).unwrap_or_else(|| {
            fn halves(a: u64, b: u64) -> Int {
                if b - a < 4 { (a..=b).fold(Int::ONE, |p, x| p * Int::from(x)) } else { halves(a, (a + b) / 2) * halves((a + b) / 2 + 1, b) }
            }
            halves(1, n.max(1))
        })
    }
    /// n!, or `None` when the budget is gone.
    pub fn try_factorial(n: u64) -> Option<Int> {
        crate::counting::factorial(n)
    }
    /// n over k, or `None` when the budget is gone. 0 for k > n; n must not be negative.
    pub fn try_binomial(n: &Int, k: u64) -> Option<Int> {
        assert!(!n.is_neg());
        if *n < Int::from(k) { Some(Int::ZERO) } else { crate::counting::binomial(n, k) }
    }
}

/// Digits that are written without cutting the number in halves.
const CHUNK: usize = 304;
/// A power of ten that a number is cut in two at.
struct Cut {
    k: usize,
    /// 5^k: the 2^k is a shift
    five: Int,
    ready: Option<Divisor>,
}
/// Append x < 10^(CHUNK 2^n), where the n `cuts` are at 10^(CHUNK 2^k), with all zeros in front if `full`.
fn write_halves(x: &Int, cuts: &[Cut], full: bool, out: &mut String) {
    if let Some((t, cuts)) = cuts.split_last() {
        let high = x.shr(t.k);
        let (q, r) = match &t.ready { Some(d) => d.divide(&high, |a, b| Some(a * b)).expect("nothing stops it"), None => high.divrem(&t.five) };
        let r = r.shl(t.k) + x.low(t.k);
        let first = !full && q.is_zero();
        if !first {
            write_halves(&q, cuts, full, out);
        }
        return write_halves(&r, cuts, !first, out);
    }
    let mut b = [0];
    let mut m = x.parts(&mut b).1.to_vec();
    let mut chunks = vec![];
    let ten = div::Small::new(10_000_000_000_000_000_000);
    while !m.is_empty() {
        chunks.push(ten.divide(&mut m));
        trim(&mut m);
    }
    let s: String = chunks.iter().rev().enumerate().map(|(i, c)| if i == 0 { c.to_string() } else { format!("{c:019}") }).collect();
    if full {
        out.push_str(&"0".repeat(CHUNK - s.len()));
    }
    out.push_str(&s);
}
impl fmt::Display for Int {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.0 {
            Small(x) => f.pad_integral(*x >= 0, "", &x.unsigned_abs().to_string()),
            Big(b) => {
                let x = self.abs();
                // The powers of ten at which the number is cut in halves again and again.
                let mut cuts = vec![Cut { k: CHUNK, five: Int::from(5).pow(CHUNK as u64), ready: None }];
                while let Some(t) = cuts.last().filter(|t| 2 * (t.five.bits() + t.k) <= x.bits() + 1) {
                    let (k, five) = (2 * t.k, &t.five * &t.five);
                    let ready = if five.len() < 2 * HALVES { None } else { Divisor::new(&five, five.bits() + k, |a, b| Some(a * b)) };
                    cuts.push(Cut { k, five, ready });
                }
                let mut s = String::new();
                write_halves(&x, &cuts, false, &mut s);
                f.pad_integral(!b.neg(), "", &s)
            }
        }
    }
}
impl fmt::Debug for Int {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self}")
    }
}
macro_rules! from_small { ($($t:ty),*) => {$(impl From<$t> for Int { fn from(x: $t) -> Int { Int(Small(x as i64)) } })*} }
from_small!(i64, i32, u32, u8);
impl From<u64> for Int {
    fn from(x: u64) -> Int {
        Int::from_slice(false, &[x])
    }
}
impl From<usize> for Int {
    fn from(x: usize) -> Int {
        Int::from(x as u64)
    }
}
impl Ord for Int {
    fn cmp(&self, o: &Int) -> Ordering {
        if let (Small(a), Small(b)) = (&self.0, &o.0) {
            return a.cmp(b);
        }
        let (mut x, mut y) = ([0], [0]);
        let (na, a) = self.parts(&mut x);
        let (nb, b) = o.parts(&mut y);
        match (na, nb) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => mcmp(a, b),
            (true, true) => mcmp(b, a),
        }
    }
}
impl PartialOrd for Int {
    fn partial_cmp(&self, o: &Int) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
fn add_signed(a: &Int, b: &Int, flip: bool) -> Int {
    let (mut x, mut y) = ([0], [0]);
    let (na, ma) = a.parts(&mut x);
    let (nb, mb) = b.parts(&mut y);
    let nb = nb != flip;
    if na == nb {
        Int::build(na, ma.len().max(mb.len()) + 1, |r| add_to(r, ma, mb))
    } else if mcmp(ma, mb) != Ordering::Less {
        Int::build(na, ma.len(), |r| sub_to(r, ma, mb))
    } else {
        Int::build(nb, mb.len(), |r| sub_to(r, mb, ma))
    }
}
impl<'a> Add<&'a Int> for &Int {
    type Output = Int;
    fn add(self, o: &Int) -> Int {
        if let (Small(a), Small(b)) = (&self.0, &o.0) {
            if let Some(c) = a.checked_add(*b) {
                return Int(Small(c));
            }
        }
        add_signed(self, o, false)
    }
}
impl<'a> Sub<&'a Int> for &Int {
    type Output = Int;
    fn sub(self, o: &Int) -> Int {
        if let (Small(a), Small(b)) = (&self.0, &o.0) {
            if let Some(c) = a.checked_sub(*b) {
                return Int(Small(c));
            }
        }
        add_signed(self, o, true)
    }
}
impl<'a> Mul<&'a Int> for &Int {
    type Output = Int;
    fn mul(self, o: &Int) -> Int {
        if let (Small(a), Small(b)) = (&self.0, &o.0) {
            if let Some(c) = a.checked_mul(*b) {
                return Int(Small(c));
            }
        }
        let (mut x, mut y) = ([0], [0]);
        let (na, a) = self.parts(&mut x);
        let (nb, b) = o.parts(&mut y);
        if a.len() * b.len() > 4096 {
            crate::work::spend(mul::cost(a.len().max(b.len()) as u64, a.len().min(b.len()) as u64) / 8);
        }
        let n = a.len() + b.len();
        if n <= STACK { Int::build(na != nb, n, |r| mul::school(r, a, b)) } else { Int::from_mag(na != nb, mmul(a, b)) }
    }
}
impl<'a> Div<&'a Int> for &Int {
    type Output = Int;
    fn div(self, o: &Int) -> Int {
        self.divrem(o).0
    }
}
impl<'a> Rem<&'a Int> for &Int {
    type Output = Int;
    fn rem(self, o: &Int) -> Int {
        self.divrem(o).1
    }
}
impl Neg for &Int {
    type Output = Int;
    fn neg(self) -> Int {
        match &self.0 {
            Small(x) if *x != i64::MIN => Int(Small(-x)),
            _ => {
                let mut b = [0];
                let (n, m) = self.parts(&mut b);
                Int::from_slice(!n, m)
            }
        }
    }
}
impl Neg for Int {
    type Output = Int;
    fn neg(self) -> Int {
        -&self
    }
}
#[macro_export]
macro_rules! forward_binops { ($T:ty: $($Tr:ident $f:ident),*) => {$(
    impl std::ops::$Tr<$T> for $T { type Output = $T; fn $f(self, o: $T) -> $T { std::ops::$Tr::$f(&self, &o) } }
    impl std::ops::$Tr<&$T> for $T { type Output = $T; fn $f(self, o: &$T) -> $T { std::ops::$Tr::$f(&self, o) } }
    impl std::ops::$Tr<$T> for &$T { type Output = $T; fn $f(self, o: $T) -> $T { std::ops::$Tr::$f(self, &o) } }
)*} }
forward_binops!(Int: Add add, Sub sub, Mul mul, Div div, Rem rem);

#[cfg(test)]
mod tests {
    use super::*;
    fn rng(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }
    fn random(s: &mut u64, limbs: usize) -> Int {
        let v = (0..limbs)
            .map(|_| match rng(s) % 5 {
                0 => 0,
                1 => u64::MAX,
                _ => rng(s),
            })
            .collect();
        Int::from_mag(rng(s) & 1 == 1, v)
    }
    fn school(a: &[u64], b: &[u64]) -> Vec<u64> {
        let mut r = vec![0; a.len() + b.len()];
        mul::school(&mut r, a, b);
        r
    }
    #[test]
    fn division_identity() {
        let mut s = 88172645463325252;
        for i in 0..4000 {
            let (la, lb) = (1 + i % 9, 1 + (i / 9) % 5);
            let (a, b) = (random(&mut s, la), random(&mut s, lb));
            if b.is_zero() {
                continue;
            }
            let (q, r) = a.divrem(&b);
            assert_eq!(&(&q * &b) + &r, a);
            assert!(r.abs() < b.abs());
        }
    }
    #[test]
    fn gcd_is_euclids() {
        let euclid = |a: &Int, b: &Int| {
            let (mut a, mut b) = (a.abs(), b.abs());
            while !b.is_zero() {
                (a, b) = (b.clone(), a.divrem(&b).1);
            }
            a
        };
        let mut s = 987654321;
        for i in 0..3000 {
            let (a, b, c) = (random(&mut s, 1 + i % 12), random(&mut s, 1 + i / 12 % 9), random(&mut s, 1 + i % 5));
            for (a, b) in [(&a * &c, &b * &c), (a.clone(), b.clone()), (&a * &c + Int::ONE, a.clone()), (&a * &a, &a * &(&a + &Int::ONE))] {
                assert_eq!(a.gcd(&b), euclid(&a, &b), "{a} {b}");
            }
        }
        // Neighbours in Fibonacci's row need the most divisions
        let (mut a, mut b) = (Int::ONE, Int::ONE);
        for _ in 0..5000 {
            (a, b) = (&a + &b, a);
        }
        assert_eq!((&a * &b).gcd(&(&b * &b)), b);
        assert!(a.gcd(&b).is_one() && a.gcd(&Int::ZERO) == a && Int::ZERO.gcd(&-a.clone()) == a);
    }
    /// The factors against those that Euclid's own divisions give, and long numbers against what they were made from.
    #[test]
    fn factors_of_the_divisor() {
        let euclid = |a: &Int, b: &Int| {
            let ((mut r0, mut r1), (mut s0, mut s1)) = ((a.clone(), b.clone()), (Int::ONE, Int::ZERO));
            while !r1.is_zero() {
                let (q, r) = r0.divrem(&r1);
                (r0, r1) = (r1, r);
                let s = &s0 - &(&q * &s1);
                (s0, s1) = (s1, s);
            }
            let t = if b.is_zero() { Int::ZERO } else { &(&r0 - &(&s0 * a)) / b };
            if r0.is_neg() { (-r0, -s0, -t) } else { (r0, s0, t) }
        };
        for a in -12..=12 {
            for b in -12..=12 {
                let (a, b) = (Int::from(a), Int::from(b));
                assert_eq!(a.xgcd(&b), euclid(&a, &b), "{a} {b}");
            }
        }
        let mut s = 24681357;
        for i in 0..2000 {
            let (a, b, c) = (random(&mut s, 1 + i % 12), random(&mut s, 1 + i / 12 % 9), random(&mut s, i % 5));
            for (a, b) in [(&a * &c, &b * &c), (a.clone(), b.clone()), (&a * &b, b.clone()), (b.clone(), &a * &b), (&b + &b, &a * &b)] {
                assert_eq!(a.xgcd(&b), euclid(&a, &b), "{a} {b}");
            }
        }
        for n in [300, 790, 1100, 2000, 4100, 6500] {
            let (a, b, c) = (random(&mut s, n), random(&mut s, n - n / 7), random(&mut s, n / 5));
            let (g, x, y) = a.try_xgcd(&b).unwrap();
            assert_eq!(&x * &a + &y * &b, g);
            assert!(x.abs() <= b.abs() && y.abs() <= a.abs() && (&a % &g).is_zero() && (&b % &g).is_zero());
            assert_eq!((a.gcd(&b), (&a * &c).gcd(&(&b * &c))), (g.clone(), &g * &c.abs()));
        }
    }
    /// Powers modulo m against squares and products one bit after the other.
    #[test]
    fn powers_modulo() {
        let plain = |b: &Int, e: &Int, m: &Int| {
            let (mut b, mut r) = (b.div_floor(m).1, Int::ONE.div_floor(m).1);
            for i in 0..e.bits() {
                if e.bit(i) {
                    r = (&r * &b).div_floor(m).1;
                }
                b = (&b * &b).div_floor(m).1;
            }
            r
        };
        let mut s = 1357924680;
        for n in [1, 1, 2, 2, 3, 5, 9, 17, 21, 30, 40, 149, 150, 151, 170] {
            for bits in [0, 1, 3, 4, 5, 63, 64, 90, 300, 710] {
                let (b, m) = (random(&mut s, n + 1), random(&mut s, n));
                let e = random(&mut s, bits / 64 + 1).abs().low(bits);
                for m in [m.clone(), &m + &Int::ONE, -&m, Int::ONE.shl(64 * n) - Int::ONE, Int::ONE.shl(64 * n)] {
                    if m.is_zero() || n > 100 && bits > 300 {
                        continue;
                    }
                    let r = b.modpow(&e, &m);
                    assert_eq!(r, plain(&b, &e, &m), "{b} {e} {m}");
                    assert_eq!(b.try_modpow(&e, &m), Some(r));
                }
            }
        }
        let long = Int::from(3).pow(3000);
        assert!(crate::work::limited(1000, || Int::from(2).try_modpow(&long, &long).is_none()).0);
    }
    #[test]
    fn metered_forms_agree() {
        let mut s = 12345678987;
        for (la, lb) in [(1, 1), (3, 1), (7, 5), (40, 90), (300, 2)] {
            let (a, b) = (random(&mut s, la), random(&mut s, lb));
            assert_eq!(a.try_mul(&b).unwrap(), &a * &b);
            assert_eq!(a.try_gcd(&b).unwrap(), a.gcd(&b));
            assert_eq!(a.try_divrem(&b).unwrap(), a.divrem(&b));
            assert_eq!(a.try_pow(5).unwrap(), a.pow(5));
            assert_eq!(a.abs().try_root(3).unwrap(), a.abs().root(3));
        }
        // Long enough to be cut in pieces, both ways.
        let a = Int::from(3).pow(12_000_000);
        let b = Int::from(-7).pow(5_400_001);
        assert_eq!(a.try_mul(&b).unwrap(), &a * &b);
        assert!(Int::mul_cost(a.bits() as u64, b.bits() as u64) > LONG);
        let c = b.shr(9_000_000);
        assert_eq!(a.try_mul(&c).unwrap(), &a * &c);
        for (la, lb) in [(20_000, 5_000), (160, 80), (159, 80), (170, 81), (400, 200), (1000, 150), (999, 500), (1000, 900), (3000, 2900), (5000, 1000), (3000, 330), (17_000, 8_100)] {
            let (mut a, b) = (random(&mut s, la), random(&mut s, lb));
            for k in 0..4 {
                let (q, r) = a.try_divrem(&b).unwrap();
                assert_eq!(a.divrem(&b), (q.clone(), r.clone()));
                assert!(&q * &b + &r == a && r.abs() < b.abs() && (r.is_zero() || r.is_neg() == a.is_neg()), "{la} {lb}");
                // Next to a multiple, where the quotient of the first digits is wrong.
                a = &q * &b + Int::from(k - 1);
            }
        }
        let a = a.shr(17_000_000);
        for k in [2, 3, 7, 50] {
            let r = a.abs().root(k);
            assert!(r.pow(k) <= a.abs() && (&r + &Int::ONE).pow(k) > a.abs());
        }
    }
    /// The boundaries between the inline, short, stack and long forms.
    #[test]
    fn forms_agree() {
        assert_eq!(std::mem::size_of::<Int>(), 16);
        let mut s = 987654321;
        for la in 0..20 {
            for lb in 0..20 {
                let (a, b) = (random(&mut s, la), random(&mut s, lb));
                let (sum, dif, pro) = (&a + &b, &a - &b, &a * &b);
                assert_eq!((&sum - &b, &dif + &b), (a.clone(), a.clone()));
                assert_eq!(&sum * &dif, &a * &a - &b * &b);
                assert_eq!(pro, Int::from_mag(a.is_neg() != b.is_neg(), school(&a.limbs(), &b.limbs())));
                if !b.is_zero() {
                    assert_eq!(pro.divrem(&b), (a.clone(), Int::ZERO));
                    let (q, r) = a.divrem(&b);
                    assert_eq!((&(&q * &b) + &r, r.abs() < b.abs()), (a.clone(), true));
                }
                for n in [0, 1, 63, 64, 65, 200, 700, 1000] {
                    assert_eq!(a.shl(n), &a * &Int::from(2).pow(n as u64));
                    assert_eq!(a.shr(n), &a / &Int::from(2).pow(n as u64));
                    assert_eq!(a.shl(n).shr(n), a);
                }
                assert_eq!((-&a) + &a, Int::ZERO);
                // Equal numbers are equal and hash alike whatever way they were made.
                let h = |x: &Int| std::hash::BuildHasher::hash_one(&std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default(), x);
                assert_eq!(h(&(&sum - &b)), h(&a));
                assert_eq!(Int::from_le_bytes(&a.to_le_bytes()), Some(a.clone()));
                assert_eq!(Int::parse(&a.to_string()), Some(a));
            }
        }
    }
    #[test]
    fn first_digits() {
        let mut s = 31;
        let mut v: Vec<Int> = (0..60).map(|k| random(&mut s, 50 + 7 * k)).collect();
        for k in [1000, 1001, 5000] {
            let t = Int::from(10).pow(k);
            v.extend([&t - &Int::ONE, &t + &Int::ONE, -&t, &t * &Int::from(7), t]);
        }
        for x in v {
            let all = x.to_string();
            for most in [1, 20, 300] {
                let t = x.leading_text(most);
                assert!(all.starts_with(&t) && (t == all || t.len() >= most), "{all}: {t}");
            }
        }
    }
    #[test]
    fn text_roundtrip_and_roots() {
        let f = Int::factorial(1000);
        let s = f.to_string();
        assert_eq!(s.len(), 2568);
        assert_eq!(Int::parse(&s).unwrap(), f);
        for n in [17, 18, 19, 36, 37, 72, 1000, 4607, 4608, 4609, 30_000] {
            let digits: String = (0..n).map(|k| char::from(b'1' + (k * k % 9) as u8)).collect();
            let x = Int::parse(&digits).unwrap();
            assert_eq!((&x % &Int::from(97)).to_i64(), Some(digits.bytes().fold(0, |r, d| (10 * r + (d - b'0') as i64) % 97)));
            assert_eq!(x.to_string(), digits);
        }
        // Around the places where numbers are cut in halves.
        for k in [303, 304, 305, 607, 608, 609, 1216, 1217, 5000, 9727, 9728, 9729, 20_000, 77_824] {
            let t = Int::from(10).pow(k);
            assert_eq!(t.to_string(), format!("1{}", "0".repeat(k as usize)));
            assert_eq!((-(&t - &Int::ONE)).to_string(), format!("-{}", "9".repeat(k as usize)));
            assert_eq!((&t + &Int::from(7)).to_string(), format!("1{}7", "0".repeat(k as usize - 1)));
        }
        assert_eq!(Int::parse("-9223372036854775808").unwrap(), Int::from(i64::MIN));
        let r = (&f * &f).root(2);
        assert_eq!(r, f);
        assert_eq!((Int::from(3).pow(400) - Int::ONE).root(4), Int::from(3).pow(100) - Int::ONE);
    }
    #[test]
    fn numbers_in_parts() {
        let half = Int::ONE.shl(127);
        for parts in [vec![Int::ZERO, half.clone() - Int::ONE, Int::ZERO - half.clone() + Int::ONE, Int::from(-1i64)], vec![Int::from(-1i64); 5], vec![Int::from(-3i64), Int::ONE], vec![Int::ZERO; 3]] {
            let x = Int::joined(&parts, 2);
            let plain = parts.iter().rev().fold(Int::ZERO, |a, p| a.shl(128) + p.clone());
            assert_eq!(x, plain);
            assert_eq!(x.split(2, parts.len()), parts);
        }
    }
    #[test]
    fn mixed_radix() {
        let (r, mut all) = ([4_294_967_291u64, 3, 2_147_483_647, 10, 4_294_967_291, 4_294_967_279, 7], Int::ONE);
        for n in 0..=r.len() {
            let top: Vec<u64> = r[..n].iter().map(|x| x - 1).collect();
            assert_eq!(Int::of_mixed_radix(&top, &r[..n]), all.clone() - Int::ONE);
            all = all * Int::from(r.get(n).copied().unwrap_or(1));
        }
        assert_eq!(Int::of_mixed_radix(&[1, 2, 5], &[3, 10, 7]), Int::from(1 + 3 * (2 + 10 * 5)));
    }
    #[test]
    fn roots_are_floors() {
        let mut seed = 9u64;
        for i in 0..3000usize {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let (k, words) = ([2, 2, 2, 3, 5, 17][i % 6], i / 6 % 9);
            let r = (0..words).fold(Int::from(seed >> (i % 60)), |a, j| a.shl(64) + Int::from(seed.rotate_left(7 * j as u32)));
            for n in [r.clone(), r.pow(k), (&r.pow(k) - &Int::ONE).abs(), r.pow(k) + Int::ONE] {
                let x = n.root(k);
                assert!(x.pow(k) <= n && (&x + &Int::ONE).pow(k) > n, "{n:?} {k}");
                assert_eq!(n.try_root(k), Some(x));
            }
        }
    }
}
