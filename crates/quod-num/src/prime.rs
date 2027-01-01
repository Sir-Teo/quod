//! Primality and factorization.
//!
//! Below 3.3e24 `is_prime` is a deterministic test. Above that it is Baillie-PSW (strong
//! probable-prime tests and a strong Lucas test): no counterexample is known, but it is not a
//! proof. `certify` proves primality with Pocklington's theorem when n - 1 factors far enough.
//! Factoring runs trial division, perfect powers, Fermat's method, Pollard's rho (Brent),
//! Pollard's p - 1 and the elliptic curve method under a work budget, and says when a
//! composite part could not be split.
pub use crate::counting::{nth_prime, prime_count, primes_between};
use crate::{work, Int};
use std::cell::RefCell;

const SMALL: [u64; 13] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41];

// ---------- modular arithmetic ----------
/// Arithmetic modulo a fixed odd n.
trait Ring {
    type E: Clone + PartialEq;
    fn n(&self) -> &Int;
    fn of(&self, x: &Int) -> Self::E;
    fn mul(&self, a: &Self::E, b: &Self::E) -> Self::E;
    fn add(&self, a: &Self::E, b: &Self::E) -> Self::E;
    fn sub(&self, a: &Self::E, b: &Self::E) -> Self::E;
    /// a / 2
    fn half(&self, a: &Self::E) -> Self::E;
    /// A representative times a unit, good enough for gcd with n.
    fn raw(&self, a: &Self::E) -> Int;
    /// Work units charged per multiplication.
    fn cost(&self) -> u64;
    fn one(&self) -> Self::E {
        self.of(&Int::ONE)
    }
    fn zero(&self) -> Self::E {
        self.of(&Int::ZERO)
    }
    fn small(&self, k: i64) -> Self::E {
        self.of(&Int::from(k).div_floor(self.n()).1)
    }
    fn pow(&self, a: &Self::E, e: &Int) -> Self::E {
        let mut r = self.one();
        for i in (0..e.bits()).rev() {
            r = self.mul(&r, &r);
            if e.bit(i) {
                r = self.mul(&r, a);
            }
        }
        r
    }
}
const W: usize = 16;
type L = [u64; W];
/// Montgomery arithmetic for moduli of up to 1024 bits.
struct Mont {
    n: L,
    ni: Int,
    k: usize,
    inv: u64,
    r2: L,
}
impl Mont {
    fn new(n: &Int) -> Option<Mont> {
        let v = n.limbs();
        if v.len() > W || n.is_even() {
            return None;
        }
        let k = v.len();
        let mut l = [0; W];
        l[..k].copy_from_slice(&v);
        let mut inv = 1u64;
        for _ in 0..6 {
            inv = inv.wrapping_mul(2u64.wrapping_sub(v[0].wrapping_mul(inv)));
        }
        let r2 = Int::ONE.shl(128 * k).div_floor(n).1;
        let mut m = Mont { n: l, ni: n.clone(), k, inv: inv.wrapping_neg(), r2: [0; W] };
        m.r2 = m.limbs(&r2);
        Some(m)
    }
    fn limbs(&self, x: &Int) -> L {
        let mut l = [0; W];
        let v = x.limbs();
        l[..v.len()].copy_from_slice(&v);
        l
    }
    fn ge_n(&self, a: &[u64]) -> bool {
        for i in (0..self.k).rev() {
            if a[i] != self.n[i] {
                return a[i] > self.n[i];
            }
        }
        true
    }
    fn sub_n(&self, a: &mut [u64]) -> bool {
        let mut borrow = false;
        for i in 0..self.k {
            let (d, b1) = a[i].overflowing_sub(self.n[i]);
            let (d, b2) = d.overflowing_sub(borrow as u64);
            a[i] = d;
            borrow = b1 | b2;
        }
        borrow
    }
}
impl Ring for Mont {
    type E = L;
    fn n(&self) -> &Int {
        &self.ni
    }
    fn of(&self, x: &Int) -> L {
        let x = if x >= &self.ni || x.is_neg() { x.div_floor(&self.ni).1 } else { x.clone() };
        self.mul(&self.limbs(&x), &self.r2)
    }
    fn mul(&self, a: &L, b: &L) -> L {
        let (k, n) = (self.k, &self.n);
        let mut t = [0u64; W + 2];
        for &bi in &b[..k] {
            let mut c = 0u64;
            for j in 0..k {
                let s = t[j] as u128 + a[j] as u128 * bi as u128 + c as u128;
                t[j] = s as u64;
                c = (s >> 64) as u64;
            }
            let s = t[k] as u128 + c as u128;
            t[k] = s as u64;
            t[k + 1] = (s >> 64) as u64;
            let m = t[0].wrapping_mul(self.inv);
            let s = t[0] as u128 + m as u128 * n[0] as u128;
            let mut c = (s >> 64) as u64;
            for j in 1..k {
                let s = t[j] as u128 + m as u128 * n[j] as u128 + c as u128;
                t[j - 1] = s as u64;
                c = (s >> 64) as u64;
            }
            let s = t[k] as u128 + c as u128;
            t[k - 1] = s as u64;
            t[k] = t[k + 1] + (s >> 64) as u64;
        }
        let mut r = [0; W];
        r[..k].copy_from_slice(&t[..k]);
        if t[k] != 0 || self.ge_n(&r) {
            self.sub_n(&mut r);
        }
        r
    }
    fn add(&self, a: &L, b: &L) -> L {
        let mut r = [0; W];
        let mut c = false;
        for i in 0..self.k {
            let (s, c1) = a[i].overflowing_add(b[i]);
            let (s, c2) = s.overflowing_add(c as u64);
            r[i] = s;
            c = c1 | c2;
        }
        if c || self.ge_n(&r) {
            self.sub_n(&mut r);
        }
        r
    }
    fn sub(&self, a: &L, b: &L) -> L {
        let mut r = [0; W];
        let mut borrow = false;
        for i in 0..self.k {
            let (d, b1) = a[i].overflowing_sub(b[i]);
            let (d, b2) = d.overflowing_sub(borrow as u64);
            r[i] = d;
            borrow = b1 | b2;
        }
        if borrow {
            let mut c = false;
            for i in 0..self.k {
                let (s, c1) = r[i].overflowing_add(self.n[i]);
                let (s, c2) = s.overflowing_add(c as u64);
                r[i] = s;
                c = c1 | c2;
            }
        }
        r
    }
    fn half(&self, a: &L) -> L {
        let mut r = *a;
        let mut top = 0u64;
        if r[0] & 1 == 1 {
            let mut c = false;
            for i in 0..self.k {
                let (s, c1) = r[i].overflowing_add(self.n[i]);
                let (s, c2) = s.overflowing_add(c as u64);
                r[i] = s;
                c = c1 | c2;
            }
            top = c as u64;
        }
        for i in 0..self.k {
            let hi = if i + 1 < self.k { r[i + 1] } else { top };
            r[i] = (r[i] >> 1) | (hi << 63);
        }
        r
    }
    fn raw(&self, a: &L) -> Int {
        Int::from_limbs(a[..self.k].to_vec())
    }
    fn cost(&self) -> u64 {
        (self.k * self.k) as u64
    }
}
/// Plain arithmetic for moduli too large for `Mont`.
struct Plain(Int);
impl Ring for Plain {
    type E = Int;
    fn n(&self) -> &Int {
        &self.0
    }
    fn of(&self, x: &Int) -> Int {
        x.div_floor(&self.0).1
    }
    fn mul(&self, a: &Int, b: &Int) -> Int {
        (a * b).divrem(&self.0).1
    }
    fn add(&self, a: &Int, b: &Int) -> Int {
        let s = a + b;
        if s >= self.0 { s - &self.0 } else { s }
    }
    fn sub(&self, a: &Int, b: &Int) -> Int {
        let d = a - b;
        if d.is_neg() { d + &self.0 } else { d }
    }
    fn half(&self, a: &Int) -> Int {
        if a.is_even() { a.shr(1) } else { (a + &self.0).shr(1) }
    }
    fn raw(&self, a: &Int) -> Int {
        a.clone()
    }
    fn cost(&self) -> u64 {
        let k = self.0.bits() as u64 / 64 + 1;
        3 * k * k
    }
}
/// Run `f` with the fastest arithmetic available modulo the odd number n.
macro_rules! ring {
    ($n:expr, $f:ident $(, $a:expr)*) => {
        match Mont::new($n) {
            Some(m) => $f(&m $(, $a)*),
            None => $f(&Plain($n.clone()) $(, $a)*),
        }
    };
}

// ---------- primality ----------
/// Bit `i` is next, and each costs `muls` products: pays for 32 of them at a time. A single test of a number with thousands of
/// digits takes seconds, so it has to be possible to stop in the middle.
/// Numbers of one word are always decided; that takes no time.
fn go_on<R: Ring>(r: &R, i: usize, first: bool, muls: u64) -> bool {
    !first && i % 32 != 31 || r.n().bits() <= 64 || work::spend((i as u64 % 32 + 1) * muls * r.cost())
}
/// `None` when the meter stops it, as for all tests here.
fn strong_probable_prime<R: Ring>(r: &R, base: u64) -> Option<bool> {
    let n1 = r.n() - &Int::ONE;
    let s = (0..).find(|&i| n1.bit(i)).unwrap();
    let (one, minus, b, e) = (r.one(), r.small(-1), r.small(base as i64), n1.shr(s));
    let (mut x, top) = (one.clone(), e.bits() - 1);
    for i in (0..=top).rev() {
        go_on(r, i, i == top, 1).then_some(())?;
        x = r.mul(&x, &x);
        if e.bit(i) {
            x = r.mul(&x, &b);
        }
    }
    if x == one || x == minus {
        return Some(true);
    }
    for i in (1..s).rev() {
        go_on(r, i, i + 1 == s, 1).then_some(())?;
        x = r.mul(&x, &x);
        if x == minus {
            return Some(true);
        }
    }
    Some(false)
}
/// Jacobi symbol (a/n) for odd positive n.
fn jacobi(a: &Int, n: &Int) -> i32 {
    let (mut a, mut n, mut t) = (a.div_floor(n).1, n.clone(), 1);
    while !a.is_zero() {
        while a.is_even() {
            a = a.shr(1);
            let r = n.divrem(&Int::from(8)).1.to_i64().unwrap();
            if r == 3 || r == 5 {
                t = -t;
            }
        }
        std::mem::swap(&mut a, &mut n);
        if a.divrem(&Int::from(4)).1.to_i64() == Some(3) && n.divrem(&Int::from(4)).1.to_i64() == Some(3) {
            t = -t;
        }
        a = a.divrem(&n).1;
    }
    if n.is_one() { t } else { 0 }
}
/// Strong Lucas probable-prime test with Selfridge's parameters (P = 1).
fn strong_lucas<R: Ring>(r: &R) -> Option<bool> {
    let n = r.n();
    let mut d = 5i64;
    loop {
        match jacobi(&Int::from(d), n) {
            -1 => break,
            0 if Int::from(d.abs()) != *n => return Some(false),
            _ => {}
        }
        d = if d > 0 { -d - 2 } else { -d + 2 };
        if d.abs() > 1000 {
            return Some(false); // only perfect squares get here, and they are rejected earlier
        }
    }
    let (dd, q) = (r.small(d), r.small((1 - d) / 4));
    let m = n + &Int::ONE;
    let s = (0..).find(|&i| m.bit(i)).unwrap();
    let e = m.shr(s);
    let (mut u, mut v, mut qk) = (r.one(), r.one(), q.clone());
    let below = e.bits() - 1;
    for i in (0..below).rev() {
        go_on(r, i, i + 1 == below, 4).then_some(())?;
        u = r.mul(&u, &v);
        v = r.sub(&r.mul(&v, &v), &r.add(&qk, &qk));
        qk = r.mul(&qk, &qk);
        if e.bit(i) {
            (u, v) = (r.half(&r.add(&u, &v)), r.half(&r.add(&r.mul(&dd, &u), &v)));
            qk = r.mul(&qk, &q);
        }
    }
    let zero = r.zero();
    if u == zero || v == zero {
        return Some(true);
    }
    for i in (1..s).rev() {
        go_on(r, i, i + 1 == s, 4).then_some(())?;
        v = r.sub(&r.mul(&v, &v), &r.add(&qk, &qk));
        if v == zero {
            return Some(true);
        }
        qk = r.mul(&qk, &qk);
    }
    Some(false)
}
fn probable<R: Ring>(r: &R, all: bool) -> Option<bool> {
    // The other bases prove nothing above the range of `is_provable_range`, and of a number this long each takes seconds
    for b in &SMALL[..if r.n().bits() > 512 { 1 } else { SMALL.len() }] {
        if !strong_probable_prime(r, *b)? {
            return Some(false);
        }
    }
    if !all {
        return Some(true);
    }
    strong_lucas(r)
}
/// Below this bound the 13 bases 2..41 decide primality (Sorenson and Webster).
pub fn is_provable_range(n: &Int) -> bool {
    *n < Int::parse("3317044064679887385961981").unwrap()
}
/// Deterministic below 3.3e24; Baillie-PSW above. `Some(false)` is always a proof. `None` when the meter ran out before it
/// was known, which cannot happen below 2^64.
pub fn is_prime(n: &Int) -> Option<bool> {
    if let Some(n) = n.to_u64() {
        return Some(word_is_prime(n));
    }
    if *n < Int::from(2) {
        return Some(false);
    }
    for p in SMALL {
        let p = Int::from(p);
        if *n == p {
            return Some(true);
        }
        if n.divrem(&p).1.is_zero() {
            return Some(false);
        }
    }
    if *n < Int::from(41 * 41) {
        return Some(true);
    }
    let big = !is_provable_range(n);
    if big {
        let r = n.root(2);
        if &r * &r == *n {
            return Some(false);
        }
    }
    ring!(n, probable, big)
}
thread_local! {
    static BELOW: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(vec![]) };
}
/// The i-th prime number counting down from 2^31, beginning with 2^31 - 1: for calculations modulo many primes.
pub fn below_2_31(i: usize) -> u64 {
    BELOW.with(|c| {
        let mut v = c.borrow_mut();
        while v.len() <= i {
            let mut q = v.last().map_or((1 << 31) - 1, |x| x - 2);
            while !word_is_prime(q) {
                q -= 2;
            }
            v.push(q);
        }
        v[i]
    })
}
/// Miller's test with bases that leave no composite number of one word: 2, 3, 5 and 7 up to 3 215 031 751, with 11 and 13 up
/// to 3 474 749 660 383, and the first twelve primes beyond that (Jaeschke 1993; Sorenson and Webster 2015).
fn word_is_prime(n: u64) -> bool {
    for p in SMALL {
        if n <= p || n % p == 0 {
            return n == p;
        }
    }
    if n < 41 * 41 {
        return true;
    }
    // Montgomery's products: a b / 2^64 modulo n
    let inverse = (0..5).fold(n.wrapping_mul(3) ^ 2, |x, _| x.wrapping_mul(2u64.wrapping_sub(n.wrapping_mul(x))));
    let mul = |a: u64, b: u64| {
        let t = a as u128 * b as u128;
        let m = (t as u64).wrapping_mul(inverse) as u128 * n as u128;
        let (r, below) = ((t >> 64) as u64).overflowing_sub((m >> 64) as u64);
        if below { r.wrapping_add(n) } else { r }
    };
    let one = (u64::MAX % n + 1) % n;
    let square = ((1u128 << 64) % n as u128 * ((1u128 << 64) % n as u128) % n as u128) as u64;
    let (twos, minus) = ((n - 1).trailing_zeros(), n - one);
    let odd = (n - 1) >> twos;
    let many = if n < 3_215_031_751 { 4 } else if n < 3_474_749_660_383 { 6 } else { 12 };
    SMALL[..many].iter().all(|b| {
        let (b, mut x) = (mul(*b, square), one);
        for i in (0..64 - odd.leading_zeros()).rev() {
            x = mul(x, x);
            if odd >> i & 1 == 1 {
                x = mul(x, b);
            }
        }
        x == one || (0..twos).any(|_| { let last = x == minus; x = mul(x, x); last })
    })
}
/// Some(true) when n is proved prime, Some(false) when proved composite, None when neither
/// could be done within the default work budget.
pub fn certify(n: &Int) -> Option<bool> {
    work::limited(EFFORT, || certify_at(n, 0)).0
}
fn certify_at(n: &Int, depth: u32) -> Option<bool> {
    if !is_prime(n)? {
        return Some(false);
    }
    if is_provable_range(n) {
        return Some(true);
    }
    if depth > 8 || work::stopped() {
        return None;
    }
    // Pocklington: if F | n - 1, F > sqrt(n), and for each prime q | F some a has
    // a^(n-1) = 1 and gcd(a^((n-1)/q) - 1, n) = 1 (mod n), then n is prime.
    let n1 = n - &Int::ONE;
    let (parts, _) = factor_parts(&n1, EFFORT / 4);
    let mut f = Int::ONE;
    let mut qs = vec![];
    for (q, k) in parts {
        if certify_at(&q, depth + 1) == Some(true) {
            f = f * q.pow(k as u64);
            qs.push(q);
        }
    }
    if &f * &f <= *n {
        return None;
    }
    fn witness<R: Ring>(r: &R, qs: &[Int]) -> Option<bool> {
        let n1 = r.n() - &Int::ONE;
        let one = r.one();
        'q: for q in qs {
            for a in 2..200 {
                let x = r.small(a);
                if r.pow(&x, &n1) != one {
                    return Some(false);
                }
                let y = r.pow(&x, &(&n1 / q));
                if r.raw(&r.sub(&y, &one)).gcd(r.n()).is_one() {
                    continue 'q;
                }
            }
            return None;
        }
        Some(true)
    }
    ring!(n, witness, &qs)
}

// ---------- splitting ----------
fn rho64(n: u64) -> u64 {
    fn gcd(mut a: u64, mut b: u64) -> u64 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }
    let mulmod = |a: u64, b: u64| (a as u128 * b as u128 % n as u128) as u64;
    for c in 1.. {
        let f = |x: u64| ((mulmod(x, x) as u128 + c as u128) % n as u128) as u64;
        let (mut x, mut y, mut d) = (2, 2, 1);
        while d == 1 {
            // Batch the gcds.
            let (sx, sy) = (x, y);
            let mut q = 1u64;
            for _ in 0..128 {
                x = f(x);
                y = f(f(y));
                let nq = mulmod(q, x.abs_diff(y));
                if nq == 0 {
                    q = 0;
                    break;
                }
                q = nq;
            }
            d = gcd(q, n);
            if d == n || q == 0 {
                (x, y, d) = (sx, sy, 1);
                while d == 1 {
                    x = f(x);
                    y = f(f(y));
                    d = gcd(x.abs_diff(y), n);
                }
            }
        }
        if d != n {
            return d;
        }
    }
    unreachable!()
}
/// A proper divisor from a nontrivial gcd.
fn proper(g: Int, n: &Int) -> Option<Int> {
    if g.is_one() || g == *n || g.is_zero() { None } else { Some(g) }
}
/// Fermat's method: finds factors close to the square root.
fn fermat(n: &Int, steps: u32) -> Option<Int> {
    let mut a = n.root(2);
    if &a * &a < *n {
        a = a + Int::ONE;
    }
    for _ in 0..steps {
        let b2 = &a * &a - n;
        let b = b2.root(2);
        if &b * &b == b2 {
            return proper(&a - &b, n);
        }
        a = a + Int::ONE;
    }
    None
}
/// Pollard's rho with Brent's cycle finding.
fn rho<R: Ring>(r: &R, c: i64, iters: u64) -> Option<Int> {
    let n = r.n();
    let cm = r.small(c);
    let f = |y: &R::E| r.add(&r.mul(y, y), &cm);
    let (mut y, mut q) = (r.small(2), r.one());
    let (mut x, mut ys) = (y.clone(), y.clone());
    let (mut g, mut len, mut done) = (Int::ONE, 1u64, 0u64);
    while g.is_one() {
        x = y.clone();
        for _ in 0..len {
            y = f(&y);
        }
        let mut k = 0;
        while k < len && g.is_one() {
            ys = y.clone();
            let m = 128.min(len - k);
            for _ in 0..m {
                y = f(&y);
                q = r.mul(&q, &r.sub(&x, &y));
            }
            g = r.raw(&q).gcd(n);
            k += m;
            done += 2 * m;
            if g.is_one() && (done > iters || !work::spend(2 * m * r.cost())) {
                return None;
            }
        }
        len *= 2;
    }
    if g == *n {
        loop {
            ys = f(&ys);
            g = r.raw(&r.sub(&x, &ys)).gcd(n);
            if !g.is_one() {
                break;
            }
        }
    }
    proper(g, n)
}
thread_local!(static SIEVE: RefCell<(u64, Vec<u64>)> = const { RefCell::new((0, vec![])) });
/// Bit table of the odd primes below `m`, shared between calls.
fn with_sieve<T>(m: u64, f: impl FnOnce(&dyn Fn(u64) -> bool) -> T) -> T {
    SIEVE.with(|s| {
        let mut s = s.borrow_mut();
        if s.0 < m {
            let m = m.max(1 << 16);
            let mut bits = vec![!0u64; (m / 128 + 1) as usize];
            bits[0] &= !1; // 1 is not prime
            let mut p = 3;
            while p * p < m {
                if bits[(p / 128) as usize] >> (p / 2 % 64) & 1 == 1 {
                    let mut j = p * p;
                    while j < m {
                        bits[(j / 128) as usize] &= !(1 << (j / 2 % 64));
                        j += 2 * p;
                    }
                }
                p += 2;
            }
            *s = (m, bits);
        }
        let bits = &s.1;
        f(&|x: u64| x == 2 || (x & 1 == 1 && bits[(x / 128) as usize] >> (x / 2 % 64) & 1 == 1))
    })
}
pub(crate) fn primes_upto(m: u64) -> Vec<u64> {
    with_sieve(m + 1, |is| (2..=m).filter(|&x| is(x)).collect())
}
/// Pollard's p - 1 with a simple second stage.
fn pm1<R: Ring>(r: &R, b1: u64, b2: u64) -> Option<Int> {
    let n = r.n();
    let ps = primes_upto(b2);
    let one = r.one();
    let mut a = r.small(3);
    for (j, &p) in ps.iter().take_while(|&&p| p <= b1).enumerate() {
        let mut q = p;
        while q <= b1 / p {
            q *= p;
        }
        a = r.pow(&a, &Int::from(q));
        if j % 256 == 255 && !work::spend(256 * 20 * r.cost()) {
            return None;
        }
    }
    let g = r.raw(&r.sub(&a, &one)).gcd(n);
    if !g.is_one() {
        return proper(g, n);
    }
    // Stage 2: a^q for primes b1 < q <= b2, stepping by prime gaps.
    let start = ps.partition_point(|&p| p <= b1);
    let Some(&p0) = ps.get(start) else { return None };
    let mut steps: Vec<R::E> = vec![];
    let a2 = r.mul(&a, &a);
    let mut t = a2.clone();
    for _ in 0..200 {
        steps.push(t.clone());
        t = r.mul(&t, &a2);
    }
    let (mut b, mut acc, mut last) = (r.pow(&a, &Int::from(p0)), one.clone(), p0);
    for (j, &p) in ps[start..].iter().enumerate() {
        let gap = (p - last) as usize;
        if gap > 0 {
            b = match steps.get(gap / 2 - 1) {
                Some(s) => r.mul(&b, s),
                None => r.pow(&a, &Int::from(p)),
            };
        }
        last = p;
        acc = r.mul(&acc, &r.sub(&b, &one));
        if j % 1024 == 1023 && !work::spend(1024 * 2 * r.cost()) {
            break;
        }
    }
    proper(r.raw(&acc).gcd(n), n)
}
type Pt<E> = (E, E);
fn xdbl<R: Ring>(r: &R, p: &Pt<R::E>, a24: &R::E) -> Pt<R::E> {
    let (s, d) = (r.add(&p.0, &p.1), r.sub(&p.0, &p.1));
    let (ss, dd) = (r.mul(&s, &s), r.mul(&d, &d));
    let t = r.sub(&ss, &dd);
    (r.mul(&ss, &dd), r.mul(&t, &r.add(&dd, &r.mul(a24, &t))))
}
/// P + Q from P, Q and P - Q.
fn xadd<R: Ring>(r: &R, p: &Pt<R::E>, q: &Pt<R::E>, d: &Pt<R::E>) -> Pt<R::E> {
    let u = r.mul(&r.sub(&p.0, &p.1), &r.add(&q.0, &q.1));
    let v = r.mul(&r.add(&p.0, &p.1), &r.sub(&q.0, &q.1));
    let (s, t) = (r.add(&u, &v), r.sub(&u, &v));
    (r.mul(&d.1, &r.mul(&s, &s)), r.mul(&d.0, &r.mul(&t, &t)))
}
fn ladder<R: Ring>(r: &R, p: &Pt<R::E>, k: u64, a24: &R::E) -> Pt<R::E> {
    if k == 1 {
        return p.clone();
    }
    let (mut r0, mut r1) = (p.clone(), xdbl(r, p, a24));
    for i in (0..63 - k.leading_zeros()).rev() {
        if k >> i & 1 == 1 {
            r0 = xadd(r, &r1, &r0, p);
            r1 = xdbl(r, &r1, a24);
        } else {
            r1 = xadd(r, &r0, &r1, p);
            r0 = xdbl(r, &r0, a24);
        }
    }
    r0
}
/// One elliptic curve (Montgomery form, Suyama's parametrization) with both stages.
fn ecm_curve<R: Ring>(r: &R, sigma: i64, b1: u64, b2: u64) -> Option<Int> {
    let n = r.n();
    let md = |x: Int| x.div_floor(n).1;
    let s = Int::from(sigma);
    let u = md(&s * &s - Int::from(5));
    let v = md(&s * &Int::from(4));
    let (u3, v3) = (md(u.pow(3)), md(v.pow(3)));
    let num = md(md((&v - &u).pow(3)) * (&u * &Int::from(3) + &v));
    let den = md(Int::from(16) * &u3 * &v);
    let (g, inv, _) = den.xgcd(n);
    if !g.is_one() {
        return proper(g, n);
    }
    let a24 = r.of(&md(num * inv));
    let mut q = (r.of(&u3), r.of(&v3));
    for (j, p) in primes_upto(b1).into_iter().enumerate() {
        let mut k = p;
        while k <= b1 / p {
            k *= p;
        }
        q = ladder(r, &q, k, &a24);
        if j % 64 == 63 && !work::spend(64 * 11 * 12 * r.cost()) {
            return None;
        }
    }
    let g = r.raw(&q.1).gcd(n);
    if !g.is_one() {
        return proper(g, n);
    }
    // Stage 2: one prime q in (b1, b2] each, as q = m D +- j with gcd(j, D) = 1.
    const D: u64 = 210;
    let q2 = xdbl(r, &q, &a24);
    let mut odd = vec![q.clone(), xadd(r, &q2, &q, &q)]; // 1Q, 3Q, 5Q, ...
    while odd.len() < (D / 4) as usize {
        let k = odd.len();
        let nx = xadd(r, &odd[k - 1], &q2, &odd[k - 2]);
        odd.push(nx);
    }
    let base: Vec<(u64, Pt<R::E>)> = odd.into_iter().enumerate().map(|(i, p)| (2 * i as u64 + 1, p)).filter(|(j, _)| j % 3 != 0 && j % 5 != 0 && j % 7 != 0).collect();
    let dq = ladder(r, &q, D, &a24);
    let m0 = (b1 / D).max(2);
    let (mut prev, mut cur) = (ladder(r, &q, (m0 - 1) * D, &a24), ladder(r, &q, m0 * D, &a24));
    let mut acc = r.one();
    with_sieve(b2 + D, |is| {
        let mut m = m0;
        while m * D <= b2 + D {
            for (j, p) in &base {
                let (lo, hi) = (m * D - j, m * D + j);
                if (lo > b1 && lo <= b2 && is(lo)) || (hi > b1 && hi <= b2 && is(hi)) {
                    acc = r.mul(&acc, &r.sub(&r.mul(&cur.0, &p.1), &r.mul(&p.0, &cur.1)));
                }
            }
            let nx = xadd(r, &cur, &dq, &prev);
            prev = std::mem::replace(&mut cur, nx);
            m += 1;
            if !work::spend(base.len() as u64 * 3 * r.cost()) {
                break;
            }
        }
    });
    proper(r.raw(&acc).gcd(n), n)
}
/// A proper divisor of the odd composite n (not a perfect power), or None within the budget.
fn split<R: Ring>(r: &R) -> Option<Int> {
    let n = r.n();
    if let Some(d) = fermat(n, 64) {
        return Some(d);
    }
    for c in 1..=2 {
        if let Some(d) = rho(r, c, 1 << 19) {
            return Some(d);
        }
    }
    if work::stopped() {
        return None;
    }
    if let Some(d) = pm1(r, 100_000, 5_000_000) {
        return Some(d);
    }
    // Curve counts that usually find factors of about 15, 20, 25 and 30 digits.
    let mut sigma = 7;
    for (b1, curves) in [(2000, 25), (11_000, 90), (50_000, 300), (250_000, 900)] {
        for _ in 0..curves {
            if work::stopped() {
                return None;
            }
            if let Some(d) = ecm_curve(r, sigma, b1, 50 * b1) {
                return Some(d);
            }
            sigma += 1;
        }
    }
    None
}
/// Default work for `factor`: a fraction of a second.
pub const EFFORT: u64 = 40_000_000;

/// Prime factors of |n| as (prime, exponent), and the composite parts that could not be split
/// within `units` of work. n = 0 gives ([(0, 1)], []).
pub fn factor_parts(n: &Int, units: u64) -> (Vec<(Int, u32)>, Vec<(Int, u32)>) {
    let mut n = n.abs();
    if n.is_zero() {
        return (vec![(Int::ZERO, 1)], vec![]);
    }
    let (mut out, mut left): (Vec<(Int, u32)>, Vec<(Int, u32)>) = (vec![], vec![]);
    let push = |v: &mut Vec<(Int, u32)>, p: Int, k: u32| match v.iter_mut().find(|(q, _)| *q == p) {
        Some(e) => e.1 += k,
        None => v.push((p, k)),
    };
    let mut p = 2u64;
    while p < 4096 && !n.is_one() {
        let pi = Int::from(p);
        loop {
            let (q, r) = n.divrem(&pi);
            if !r.is_zero() {
                break;
            }
            push(&mut out, pi.clone(), 1);
            n = q;
        }
        p += if p == 2 { 1 } else { 2 };
    }
    work::limited(units, || {
        let mut stack = vec![(n, 1u32)];
        while let Some((m, k)) = stack.pop() {
            if m.is_one() {
                continue;
            }
            if is_prime(&m) == Some(true) {
                push(&mut out, m, k);
                continue;
            }
            // Perfect powers; trial division leaves no factor below 4096, so the root is large.
            if let Some((r, e)) = (2..=m.bits() as u64 / 12).filter(|&e| (2..e).all(|f| e % f != 0)).find_map(|e| {
                let r = m.root(e);
                (r.pow(e) == m).then_some((r, e as u32))
            }) {
                stack.push((r, k * e));
                continue;
            }
            let d = match m.to_u64() {
                Some(v) => Some(Int::from(rho64(v))),
                None => ring!(&m, split),
            };
            match d {
                Some(d) => {
                    stack.push((&m / &d, k));
                    stack.push((d, k));
                }
                None => push(&mut left, m, k),
            }
        }
    });
    out.sort();
    left.sort();
    // Leftovers may share factors with each other or with the primes found.
    (out, left)
}
/// Prime factorization of |n| as (prime, exponent) pairs. The flag is false when a composite
/// part could not be split within the default budget; that part then appears as if it were a
/// factor, so callers must not call it prime.
pub fn factor(n: &Int) -> (Vec<(Int, u32)>, bool) {
    factor_with(n, EFFORT)
}
/// `factor` with a chosen budget.
pub fn factor_with(n: &Int, units: u64) -> (Vec<(Int, u32)>, bool) {
    let (mut out, left) = factor_parts(n, units);
    let done = left.is_empty();
    out.extend(left);
    out.sort();
    (out, done)
}
/// The first prime above `n`, or `None` when the meter runs out first.
pub fn next_prime(n: &Int) -> Option<Int> {
    let mut m = n + &Int::ONE;
    while !is_prime(&m)? {
        m = m + Int::ONE;
    }
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn is_prime(n: &Int) -> bool {
        super::is_prime(n).unwrap()
    }
    fn int(s: &str) -> Int {
        Int::parse(s).unwrap()
    }
    #[test]
    fn one_word_primes() {
        assert_eq!([0, 1, 2].map(below_2_31), [2_147_483_647, 2_147_483_629, 2_147_483_587]);
        let mut sieve = vec![true; 200_000];
        for i in 2..450 {
            (i * i..200_000).step_by(i).for_each(|j| sieve[j] = false);
        }
        for (n, prime) in sieve.iter().enumerate().skip(2) {
            assert_eq!(word_is_prime(n as u64), *prime, "{n}");
        }
        assert!(!word_is_prime(0) && !word_is_prime(1));
        // Strong pseudoprimes to the bases 2 to 7, to 13 and to 31, and Carmichael numbers
        for n in [3_215_031_751, 3_474_749_660_383, 341_550_071_728_321, 3_825_123_056_546_413_051, 1_122_004_669_633, 9_746_347_772_161, u64::MAX] {
            assert!(!word_is_prime(n), "{n}");
        }
        for n in [18_446_744_073_709_551_557, 9_223_372_036_854_775_783, 4_294_967_291, 4_294_967_311, 1_000_000_007, 999_999_999_989] {
            assert!(word_is_prime(n), "{n}");
        }
        let mut seed = 3u64;
        for i in 0..3000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let n = Int::from(seed >> (i % 40) | 1);
            if n > Int::from(41 * 41) && SMALL.iter().all(|p| !n.divrem(&Int::from(*p)).1.is_zero()) {
                assert_eq!(Some(word_is_prime(n.to_u64().unwrap())), ring!(&n, probable, false), "{n:?}");
            }
        }
    }
    #[test]
    fn primes() {
        let count = (0..10000i64).filter(|&n| is_prime(&Int::from(n))).count();
        assert_eq!(count, 1229);
        assert!(is_prime(&(Int::ONE.shl(127) - Int::ONE)));
        assert!(!is_prime(&Int::from(3215031751i64))); // strong pseudoprime to 2, 3, 5, 7
        // Strong pseudoprime to all 13 bases below 41; Baillie-PSW rejects it.
        assert!(!is_prime(&int("3317044064679887385961981")));
        assert!(!is_prime(&int("318665857834031151167461")));
        assert!(is_prime(&(Int::from(10).pow(300) + Int::from(331))));
        assert!(!is_prime(&(Int::ONE.shl(257) - Int::ONE)));
        assert!(is_prime(&(Int::ONE.shl(521) - Int::ONE)));
        assert!(!is_prime(&(Int::ONE.shl(1279) + Int::ONE)));
        assert!(is_prime(&(Int::ONE.shl(1279) - Int::ONE)), "plain arithmetic above 1024 bits");
        // Lucas pseudoprimes and Carmichael numbers
        for c in ["5459", "5777", "10877", "561", "41041", "825265", "321197185"] {
            assert!(!is_prime(&int(c)), "{c}");
        }
    }
    #[test]
    fn a_small_budget_is_no_answer() {
        let n = Int::from(10).pow(1000) + Int::from(453);
        let t = crate::Busy::start();
        assert_eq!(work::limited(1000, || super::is_prime(&n)).0, None);
        assert_eq!(work::limited(1000, || next_prime(&n)).0, None);
        assert!(t.took().as_millis() < 100);
        assert_eq!(work::limited(1, || super::is_prime(&int("18446744073709551557"))).0, Some(true));
        assert_eq!(next_prime(&Int::from(100)), Some(Int::from(101)));
        // It stops in the middle of a test and not after it.
        let whole = work::within(work::Limits::default(), || super::is_prime(&(Int::from(2).pow(2203) - Int::ONE)));
        let part = work::within(work::Limits { units: Some(whole.units / 50), ..Default::default() }, || super::is_prime(&(Int::from(2).pow(2203) - Int::ONE)));
        assert!(whole.value == Some(true) && part.value.is_none() && part.units < whole.units / 25, "{} {}", whole.units, part.units);
    }
    #[test]
    fn certificates() {
        assert_eq!(certify(&(Int::ONE.shl(127) - Int::ONE)), Some(true));
        assert_eq!(certify(&int("374550598501810936581776630096313181393")).unwrap_or(true), true);
        assert_eq!(certify(&int("3317044064679887385961981")), Some(false));
    }
    fn check(n: &Int, units: u64) -> bool {
        let (f, ok) = factor_with(n, units);
        assert_eq!(f.iter().fold(Int::ONE, |a, (p, k)| a * p.pow(*k as u64)), n.abs());
        if ok {
            assert!(f.iter().all(|(p, _)| is_prime(p)), "{n}");
        }
        ok
    }
    #[test]
    fn factoring() {
        for n in ["600851475143", "18446744073709551615", "100000000006900000000117", "1000000016000000063", "-360", "1"] {
            assert!(check(&int(n), EFFORT), "{n}");
        }
        // close factors (Fermat), a 13-digit factor (rho), squares and cubes of large primes
        let p = int("1000000000000037");
        assert!(check(&(&p * &int("1000000000000091")), EFFORT));
        assert!(check(&(Int::ONE.shl(101) - Int::ONE), EFFORT));
        assert!(check(&(p.pow(3) * Int::from(12)), EFFORT));
        assert_eq!(factor(&(p.pow(3))).0, vec![(p.clone(), 3)]);
        // 20-digit factors (ECM)
        assert!(check(&(Int::ONE.shl(137) - Int::ONE), 20 * EFFORT));
        // A tiny budget leaves the 30-digit semiprime composite, and says so.
        let hard = int("241573142393627673576957439049") * int("45994811347886846310221728895223034301839");
        assert!(!check(&hard, EFFORT / 100));
    }
    #[test]
    fn jacobi_symbol() {
        assert_eq!(jacobi(&Int::from(1001), &Int::from(9907)), -1);
        assert_eq!(jacobi(&Int::from(19), &Int::from(45)), 1);
        assert_eq!(jacobi(&Int::from(-5), &Int::from(21)), 1);
    }
}
