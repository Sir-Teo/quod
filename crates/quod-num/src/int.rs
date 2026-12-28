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
fn madd(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut r = vec![0; a.len().max(b.len()) + 1];
    add_to(&mut r, a, b);
    trim(&mut r);
    r
}
/// Requires a >= b.
fn msub(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut r = vec![0; a.len()];
    sub_to(&mut r, a, b);
    trim(&mut r);
    r
}
fn mmul_school(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut r = vec![0u64; a.len() + b.len()];
    mul_to(&mut r, a, b);
    trim(&mut r);
    r
}
/// Writes a * b by the school method into zeros.
fn mul_to(r: &mut [u64], a: &[u64], b: &[u64]) {
    for (i, &x) in a.iter().enumerate() {
        let mut c = 0u128;
        for (j, &y) in b.iter().enumerate() {
            let t = x as u128 * y as u128 + r[i + j] as u128 + c;
            r[i + j] = t as u64;
            c = t >> 64;
        }
        r[i + b.len()] = c as u64;
    }
}
fn madd_shifted(r: &mut [u64], a: &[u64], sh: usize) {
    let mut c = 0u128;
    let mut i = 0;
    while i < a.len() || c > 0 {
        let s = r[sh + i] as u128 + *a.get(i).unwrap_or(&0) as u128 + c;
        r[sh + i] = s as u64;
        c = s >> 64;
        i += 1;
    }
}
fn trimmed(a: &[u64]) -> &[u64] {
    let mut n = a.len();
    while n > 0 && a[n - 1] == 0 {
        n -= 1;
    }
    &a[..n]
}
fn mmul(a: &[u64], b: &[u64]) -> Vec<u64> {
    let (a, b) = (trimmed(a), trimmed(b));
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    if b.is_empty() {
        return vec![];
    }
    if b.len() < 32 {
        return mmul_school(a, b);
    }
    if a.len() >= 2 * b.len() {
        // Unbalanced: slice the longer operand.
        let mut r = vec![0u64; a.len() + b.len() + 1];
        for (i, chunk) in a.chunks(b.len()).enumerate() {
            madd_shifted(&mut r, &mmul(chunk, b), i * b.len());
        }
        trim(&mut r);
        return r;
    }
    // Karatsuba
    let h = a.len().div_ceil(2);
    let (a0, a1) = a.split_at(h);
    let (b0, b1) = b.split_at(h.min(b.len()));
    let z0 = mmul(a0, b0);
    let z2 = mmul(a1, b1);
    let mid = mmul(&madd(a0, a1), &madd(b0, b1));
    let mid = msub(&msub(&mid, &z0), &z2);
    let mut r = vec![0u64; a.len() + b.len() + 1];
    madd_shifted(&mut r, &z0, 0);
    madd_shifted(&mut r, &mid, h);
    madd_shifted(&mut r, &z2, 2 * h);
    trim(&mut r);
    r
}
fn mdiv_small(a: &[u64], d: u64) -> (Vec<u64>, u64) {
    let mut q = vec![0; a.len()];
    let r = div_small_to(&mut q, a, d);
    trim(&mut q);
    (q, r)
}
/// Writes a / d and returns the remainder.
fn div_small_to(q: &mut [u64], a: &[u64], d: u64) -> u64 {
    let mut r = 0u128;
    for i in (0..a.len()).rev() {
        let cur = (r << 64) | a[i] as u128;
        q[i] = (cur / d as u128) as u64;
        r = cur % d as u128;
    }
    r as u64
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
/// Knuth's Algorithm D. The top bit of `v` is set and `u` has a spare limb. Leaves the remainder in `u`.
fn knuth(q: &mut [u64], u: &mut [u64], v: &[u64]) {
    let n = v.len();
    let m = u.len() - n - 1;
    let (v1, v2) = (v[n - 1] as u128, v[n - 2] as u128);
    for j in (0..=m).rev() {
        let num = ((u[j + n] as u128) << 64) | u[j + n - 1] as u128;
        let (mut qh, mut rh) = (num / v1, num % v1);
        while qh >> 64 != 0 || qh * v2 > ((rh << 64) | u[j + n - 2] as u128) {
            qh -= 1;
            rh += v1;
            if rh >> 64 != 0 {
                break;
            }
        }
        let (mut borrow, mut carry) = (0i128, 0u128);
        for i in 0..n {
            let p = qh * v[i] as u128 + carry;
            carry = p >> 64;
            let t = u[i + j] as i128 - borrow - (p as u64) as i128;
            u[i + j] = t as u64;
            borrow = (t < 0) as i128;
        }
        let t = u[j + n] as i128 - borrow - carry as i128;
        u[j + n] = t as u64;
        if t < 0 {
            qh -= 1;
            let mut c = 0u128;
            for i in 0..n {
                let s = u[i + j] as u128 + v[i] as u128 + c;
                u[i + j] = s as u64;
                c = s >> 64;
            }
            u[j + n] = u[j + n].wrapping_add(c as u64);
        }
        q[j] = qh as u64;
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
/// `*` or `try_mul`.
type Product = fn(&Int, &Int) -> Option<Int>;
/// Quotient and remainder of numbers that are not negative. `b` begins with a one, and the quotient is not longer than it.
fn halve(a: Int, b: &Int, mul: Product) -> Option<(Int, Int)> {
    let long = a.len().saturating_sub(b.len());
    if long < HALVES {
        return Some(a.divrem(b));
    }
    let k = long / 2 * 64;
    let top = b.shr(k);
    let low = b - &top.shl(k);
    // Divided by the first digits of b, then corrected for the others.
    let step = |a: &Int, at: usize| {
        let high = a.shr(at + k);
        let rest = a - &high.shl(at + k);
        let (mut q, r) = halve(high, &top, mul)?;
        let mut r = r.shl(at + k) + rest - mul(&q, &low)?.shl(at);
        while r.is_neg() {
            q = q - Int::ONE;
            r = r + b.shl(at);
        }
        Some((q, r))
    };
    let (q, r) = step(&a, k)?;
    let (p, r) = step(&r, 0)?;
    Some((q.shl(k) + p, r))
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
        let (n, m) = (a.max(b) / 64 + 1, a.min(b) / 64 + 1);
        let square = if m < 32 { (m * m) as f64 } else { 1024.0 * (m as f64 / 32.0).powf(1.585) };
        (square * (n as f64 / m as f64)) as u64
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
            let q = Int::build(na != nb, a.len(), |q| r = div_small_to(q, a, *d));
            return (q, Int::from_slice(na, &[r]));
        }
        let s = b[b.len() - 1].leading_zeros() as usize;
        let (n, mut r) = (b.len(), Int::ZERO);
        let mut long = |u: &mut [u64], v: &mut [u64]| {
            shl_to(u, a, s);
            shl_to(v, b, s);
            let q = Int::build(na != nb, a.len() - n + 1, |q| knuth(q, u, &v[..n]));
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
        self.gcd_while(o, |_| true).expect("nothing stops it")
    }
    /// Lehmer's method: about thirty of Euclid's divisions are found from the first digits of both numbers alone, and then
    /// done at once.
    fn gcd_while(&self, o: &Int, go: fn(u64) -> bool) -> Option<Int> {
        let (mut a, mut b) = (self.abs(), o.abs());
        if a < b {
            std::mem::swap(&mut a, &mut b);
        }
        while b.to_u64().is_none() {
            let cost = b.bits() as u64 / 64;
            // Each of the two new numbers takes two long products per digit
            if !go(16 + 12 * cost) {
                return None;
            }
            let down = a.bits() as usize - 62;
            let top = |x: &Int| x.shr(down).to_i64().expect("62 digits");
            // a is now p a + q b, and b is r a + s b
            let ((mut x, mut y), (mut p, mut q, mut r, mut s)) = ((top(&a), top(&b)), (1i64, 0i64, 0i64, 1i64));
            // Both ways of rounding must lead to the same quotient
            while y + r != 0 && y + s != 0 && (x + p) / (y + r) == (x + q) / (y + s) {
                let k = (x + p) / (y + r);
                (p, q, r, s) = (r, s, p - k * r, q - k * s);
                (x, y) = (y, x - k * y);
            }
            (a, b) = if q == 0 {
                let rest = if go(cost * (1 + a.len() as u64 - b.len() as u64)) { a.divrem(&b).1 } else { return None };
                (b, rest)
            } else {
                let (u, v) = (a.limbs(), b.limbs());
                let both = |p: i64, q: i64| {
                    let mut over = 0i128;
                    Int::from_limbs((0..u.len()).map(|k| {
                        over += p as i128 * u[k] as i128 + q as i128 * v.get(k).copied().unwrap_or(0) as i128;
                        let digit = over as u64;
                        over >>= 64;
                        digit
                    }).collect())
                };
                (both(p, q), both(r, s))
            };
        }
        let mut x = b.to_u64().expect("the loop ends there");
        if x == 0 {
            return Some(a);
        }
        let mut y = a.to_u64().unwrap_or_else(|| a.divrem(&b).1.to_u64().expect("smaller than b"));
        while y != 0 {
            (x, y) = (y, x % y);
        }
        Some(Int::from(x))
    }
    pub fn lcm(&self, o: &Int) -> Int {
        if self.is_zero() || o.is_zero() {
            return Int::ZERO;
        }
        (self / &self.gcd(o) * o).abs()
    }
    /// Returns (g, s, t) with g = gcd(a, b) = s*a + t*b.
    pub fn xgcd(&self, o: &Int) -> (Int, Int, Int) {
        self.xgcd_while(o, |_| true).expect("nothing stops it")
    }
    /// `xgcd`, or `None` when the budget is gone.
    pub fn try_xgcd(&self, o: &Int) -> Option<(Int, Int, Int)> {
        self.xgcd_while(o, crate::work::spend)
    }
    fn xgcd_while(&self, o: &Int, go: fn(u64) -> bool) -> Option<(Int, Int, Int)> {
        let (mut r0, mut r1) = (self.clone(), o.clone());
        let (mut s0, mut s1) = (Int::ONE, Int::ZERO);
        while !r1.is_zero() {
            if !go(8 + (r1.bits() + s1.bits()) as u64 / 64) {
                return None;
            }
            let (q, r) = r0.divrem(&r1);
            r0 = std::mem::replace(&mut r1, r);
            let s = &s0 - &(&q * &s1);
            s0 = std::mem::replace(&mut s1, s);
        }
        // The other factor follows from the first.
        let t = if o.is_zero() { Int::ZERO } else { (&r0 - &(&s0 * self)) / o.clone() };
        Some(if r0.is_neg() { (-r0, -s0, -t) } else { (r0, s0, t) })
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
        let mut x = if half < 32 { Int::ONE.shl(len + 1) } else { (self.shr(half * k as usize).newton(k, quot)? + Int::ONE).shl(half) };
        loop {
            let y = (&x * &Int::from(k - 1) + quot(self, &x, k)?) / Int::from(k);
            if y >= x {
                return Some(x);
            }
            x = y;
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
        self.gcd_while(o, crate::work::spend)
    }
    /// `divrem`, or `None` when the budget is gone.
    pub fn try_divrem(&self, o: &Int) -> Option<(Int, Int)> {
        let r = if Int::is_long(self.len(), o.len()) { self.divide(o, Int::try_mul)? } else { self.divrem(o) };
        crate::work::spend(1 + self.len() as u64 / 8).then_some(r)
    }
    fn len(&self) -> usize {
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
        let (mut q, mut r) = (vec![0; a.len().next_multiple_of(n)], Int::ZERO);
        for (part, q) in a.chunks(n).zip(q.chunks_mut(n)).rev() {
            let (d, rest) = halve(r.shl(n * 64) + Int::from_slice(false, part), &b, mul)?;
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
    pub fn modpow(&self, e: &Int, m: &Int) -> Int {
        let mut b = self.div_floor(m).1;
        let mut r = Int::ONE.div_floor(m).1;
        for i in 0..e.bits() {
            if e.bit(i) {
                r = (&r * &b).div_floor(m).1;
            }
            b = (&b * &b).div_floor(m).1;
        }
        r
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
        // Divide and conquer keeps very long literals fast.
        fn go(d: &str) -> Int {
            if d.len() <= 18 {
                return Int::from(d.parse::<i64>().unwrap());
            }
            let lo = d.len() / 2;
            let (a, b) = d.split_at(d.len() - lo);
            go(a) * Int::from(10i64).pow(lo as u64) + go(b)
        }
        let v = go(d);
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
        fn prod(a: u64, b: u64) -> Int {
            if a > b {
                Int::ONE
            } else if b - a < 4 {
                (a..=b).fold(Int::ONE, |p, x| p * Int::from(x))
            } else {
                let m = a + (b - a) / 2;
                prod(a, m) * prod(m + 1, b)
            }
        }
        prod(2, n)
    }
}

/// Digits that are written without cutting the number in halves.
const CHUNK: usize = 304;
/// Append x < 10^(CHUNK 2^n), where `tens` are the n powers 10^(CHUNK 2^k), with all zeros in front if `full`.
fn write_halves(x: &Int, tens: &[Int], full: bool, out: &mut String) {
    if let Some((t, tens)) = tens.split_last() {
        let (q, r) = x.divrem(t);
        let first = !full && q.is_zero();
        if !first {
            write_halves(&q, tens, full, out);
        }
        return write_halves(&r, tens, !first, out);
    }
    let mut b = [0];
    let mut m = x.parts(&mut b).1.to_vec();
    let mut chunks = vec![];
    while !m.is_empty() {
        let (q, r) = mdiv_small(&m, 10_000_000_000_000_000_000);
        chunks.push(r);
        m = q;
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
                let mut tens = vec![Int::from(10).pow(CHUNK as u64)];
                while let Some(t) = tens.last().filter(|t| 2 * t.bits() <= x.bits() + 1) {
                    tens.push(t * t);
                }
                let mut s = String::new();
                write_halves(&x, &tens, false, &mut s);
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
            crate::work::spend((a.len() * b.len() / 8) as u64);
        }
        let n = a.len() + b.len();
        if n <= STACK { Int::build(na != nb, n, |r| mul_to(r, a, b)) } else { Int::from_mag(na != nb, mmul(a, b)) }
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
        let a = Int::from(3).pow(1_600_000);
        let b = Int::from(-7).pow(700_001);
        assert_eq!(a.try_mul(&b).unwrap(), &a * &b);
        assert!(Int::mul_cost(a.bits() as u64, b.bits() as u64) > 1 << 26);
        let c = b.shr(1_100_000);
        assert_eq!(a.try_mul(&c).unwrap(), &a * &c);
        for (la, lb) in [(20_000, 5_000), (160, 80), (159, 80), (170, 81), (400, 200), (1000, 150), (999, 500), (1000, 900)] {
            let (mut a, b) = (random(&mut s, la), random(&mut s, lb));
            for k in 0..4 {
                let (q, r) = a.try_divrem(&b).unwrap();
                assert_eq!(a.divrem(&b), (q.clone(), r.clone()));
                assert!(&q * &b + &r == a && r.abs() < b.abs() && (r.is_zero() || r.is_neg() == a.is_neg()), "{la} {lb}");
                // Next to a multiple, where the quotient of the first digits is wrong.
                a = &q * &b + Int::from(k - 1);
            }
        }
        for k in [2, 3, 7, 50] {
            let r = a.abs().root(k);
            assert!(r.pow(k) <= a.abs() && (&r + &Int::ONE).pow(k) > a.abs());
        }
        let few = |f: &dyn Fn() -> bool| crate::work::limited(1000, f);
        assert!(few(&|| a.try_mul(&b).is_none()).0 && few(&|| a.try_gcd(&b).is_none()).0 && few(&|| a.abs().try_root(2).is_none()).0);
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
                assert_eq!(pro, Int::from_mag(a.is_neg() != b.is_neg(), mmul_school(&a.limbs(), &b.limbs())));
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
    fn karatsuba_matches_schoolbook() {
        let mut s = 1234567;
        for (la, lb) in [(32, 32), (33, 40), (70, 70), (200, 35), (129, 128)] {
            let a: Vec<u64> = (0..la).map(|_| rng(&mut s)).collect();
            let b: Vec<u64> = (0..lb).map(|_| if rng(&mut s) % 4 == 0 { 0 } else { rng(&mut s) }).collect();
            assert_eq!(mmul(&a, &b), mmul_school(&a, &b));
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
        // Around the places where numbers are cut in halves.
        for k in [303, 304, 305, 607, 608, 609, 1216, 1217, 5000, 20_000] {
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
}
