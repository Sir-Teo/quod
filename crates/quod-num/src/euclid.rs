//! Common divisors of long integers.
//!
//! Lehmer's method: some sixty of Euclid's divisions are found from the first digits of both numbers alone and then done at
//! once. For long numbers the same with the first half of the digits instead of the first two words, by recursion, so that
//! the work is that of a few long products times the number of halvings.
//!
//! Every step takes a pair of numbers to another by a matrix of whole numbers with determinant 1 or -1, and that keeps the
//! common divisors, whether or not the step is the one that Euclid would have made. Therefore nothing is assumed about
//! quotients that were found from first digits: a pair that comes out negative or in the wrong order is turned round.
use crate::int::Product;
use crate::Int;

/// Where more limbs than this have to go, half of them go first.
const HALVES: usize = 60;
/// Numbers of fewer limbs are taken as they are, word by word: without and with the matrix.
const LONG: usize = 4000;
const LONG_TRACKED: usize = 800;

/// The matrix that takes the pair at the start to the pair of now, row by row.
type Matrix = [Int; 4];
pub(crate) struct Pair {
    pub a: Int,
    pub b: Int,
    pub by: Option<Matrix>,
}
/// Up to 31 bits of the quotients that belong to two numbers of which x and y are the first 62 bits.
fn first_digits(mut x: i64, mut y: i64) -> [i64; 4] {
    let (mut p, mut q, mut r, mut s) = (1i64, 0i64, 0i64, 1i64);
    while y != 0 {
        let k = x / y;
        let t = x - k * y;
        let (Some(u), Some(v)) = (r.checked_mul(k).map(|m| p - m), s.checked_mul(k).map(|m| q - m)) else { break };
        // The digits that were cut off can change x and y by less than one each: is the quotient still the same?
        let error = u.abs().max(v.abs());
        if error >= 1 << 31 || t < error || y - t < error + r.abs().max(s.abs()) {
            break;
        }
        (p, q, r, s) = (r, s, u, v);
        (x, y) = (y, t);
    }
    [p, q, r, s]
}
impl Pair {
    pub fn new(a: &Int, b: &Int, tracked: bool) -> Pair {
        let mut r = Pair { a: a.clone(), b: b.clone(), by: tracked.then(|| [Int::ONE, Int::ZERO, Int::ZERO, Int::ONE]) };
        r.tidy();
        r
    }
    /// Both not negative, and the larger first.
    fn tidy(&mut self) {
        if self.a.is_neg() {
            self.a = -&self.a;
            if let Some([p, q, ..]) = &mut self.by { (*p, *q) = (-&*p, -&*q) }
        }
        if self.b.is_neg() {
            self.b = -&self.b;
            if let Some([.., r, s]) = &mut self.by { (*r, *s) = (-&*r, -&*s) }
        }
        if self.a < self.b {
            std::mem::swap(&mut self.a, &mut self.b);
            if let Some([p, q, r, s]) = &mut self.by {
                std::mem::swap(p, r);
                std::mem::swap(q, s);
            }
        }
    }
    /// One of Euclid's divisions.
    fn divide(&mut self, go: fn(u64) -> bool, div: fn(&Int, &Int) -> Option<(Int, Int)>, mul: Product) -> Option<()> {
        let (n, m) = (self.a.len() as u64, self.b.len() as u64);
        go(8 + m.min(64) * (1 + n - m)).then_some(())?;
        let (q, rest) = div(&self.a, &self.b)?;
        self.a = std::mem::replace(&mut self.b, rest);
        if let Some([p, q2, r, s]) = &mut self.by {
            let (u, v) = (&*p - &mul(&q, r)?, &*q2 - &mul(&q, s)?);
            *p = std::mem::replace(r, u);
            *q2 = std::mem::replace(s, v);
        }
        Some(())
    }
    /// Divisions found from the first two words. False if there are none to be had that way.
    fn words(&mut self, go: fn(u64) -> bool) -> Option<bool> {
        let bits = self.a.bits();
        go(24 + 4 * (bits / 64) as u64 * if self.by.is_some() { 2 } else { 1 }).then_some(())?;
        // The first 124 bits
        let top = |x: &Int| x.shr_u128(bits.saturating_sub(124));
        let (x, y) = (top(&self.a) as i128, top(&self.b) as i128);
        let short = 124.min(bits).saturating_sub(62);
        let [p, q, r, s] = first_digits((x >> short) as i64, (y >> short) as i64);
        if q == 0 {
            return Some(false);
        }
        // What these make of the 124 bits, some 93, and again. The two products may be longer than their sum
        let on = |p: i64, q: i64| (p as i128).wrapping_mul(x).wrapping_add((q as i128).wrapping_mul(y)).max(0) as u128;
        let (x, y) = (on(p, q), on(r, s));
        let [k, l, m, n] = if y == 0 || y > x { [1, 0, 0, 1] } else {
            let short = (128 - x.leading_zeros()).saturating_sub(62);
            first_digits((x >> short) as i64, (y >> short) as i64)
        };
        let by = [k * p + l * r, k * q + l * s, m * p + n * r, m * q + n * s];
        let both = |x: &Int, y: &Int| (Int::combined(by[0], x, by[1], y), Int::combined(by[2], x, by[3], y));
        (self.a, self.b) = both(&self.a, &self.b);
        if let Some(m) = &mut self.by {
            let ((p, r), (q, s)) = (both(&m[0], &m[2]), both(&m[1], &m[3]));
            *m = [p, q, r, s];
        }
        self.tidy();
        Some(true)
    }
    /// Until b has at most `stop` bits, or some sixty fewer.
    pub fn reduce(&mut self, stop: usize, go: fn(u64) -> bool, div: fn(&Int, &Int) -> Option<(Int, Int)>, mul: Product) -> Option<()> {
        while !self.b.is_zero() && self.b.bits() > stop {
            let n = self.a.bits();
            // So many bits have to go, and twice as many of the first ones say how
            let much = n - stop;
            let short = 2 * much + 640 < n;
            let much = if short { much } else { much.div_ceil(2) };
            if much < if short { 640 } else { HALVES * 32 } {
                if n < 128 || !self.words(go)? {
                    self.divide(go, div, mul)?;
                }
                continue;
            }
            let cut = n.saturating_sub(2 * much);
            let mut first = Pair { a: self.a.shr(cut), b: self.b.shr(cut), by: Some([Int::ONE, Int::ZERO, Int::ZERO, Int::ONE]) };
            if first.b.bits() > much {
                first.reduce(much, go, div, mul)?;
                let m = first.by.expect("it was asked for");
                let times = |x: &Int, y: &Int| Some((mul(&m[0], x)? + mul(&m[1], y)?, mul(&m[2], x)? + mul(&m[3], y)?));
                (self.a, self.b) = times(&self.a, &self.b)?;
                if let Some([p, q, r, s]) = &mut self.by {
                    ((*p, *r), (*q, *s)) = (times(p, r)?, times(q, s)?);
                }
                self.tidy();
            }
            // Where nothing came of it, and to get beyond the place where the first digits end
            if self.a.bits() + 8 > n && !self.b.is_zero() {
                self.divide(go, div, mul)?;
            }
        }
        Some(())
    }
}
/// The greatest common divisor; `go` says whether there is budget left.
pub(crate) fn gcd(a: &Int, b: &Int, go: fn(u64) -> bool, div: fn(&Int, &Int) -> Option<(Int, Int)>, mul: Product) -> Option<Int> {
    // A power of two is no work, and the denominators of decimals are full of twos
    let (i, j) = (a.twos(), b.twos());
    if !a.is_zero() && !b.is_zero() && (i + 1 == a.bits() || j + 1 == b.bits()) {
        return Some(Int::ONE.shl(i.min(j)));
    }
    let mut p = Pair::new(a, b, false);
    while p.b.len() > LONG {
        // The matrix is needed for a third of the length only, and then the numbers are a third shorter
        let n = p.a.bits();
        if p.b.bits() < n / 3 * 2 { p.divide(go, div, mul)? } else { p.reduce(n / 3 * 2, go, div, mul)? }
    }
    while p.b.to_u64().is_none() {
        if !p.words(go)? {
            p.divide(go, div, mul)?;
        }
    }
    let mut x = p.b.to_u64().expect("the loop ends there");
    if x == 0 {
        return Some(p.a);
    }
    let mut y = p.a.to_u64().unwrap_or_else(|| p.a.divrem(&p.b).1.to_u64().expect("smaller than b"));
    while y != 0 {
        (x, y) = (y, x % y);
    }
    Some(Int::from(x))
}
/// (g, s, t) with g = s a + t b, where s and t are those that Euclid finds: the least there are.
pub(crate) fn extended(a: &Int, b: &Int, go: fn(u64) -> bool, div: fn(&Int, &Int) -> Option<(Int, Int)>, mul: Product) -> Option<(Int, Int, Int)> {
    if b.is_zero() {
        return Some((a.abs(), if a.is_neg() { -Int::ONE } else { Int::ONE }, Int::ZERO));
    }
    let mut p = Pair::new(a, b, true);
    if p.a.len() > LONG_TRACKED {
        p.reduce(0, go, div, mul)?;
    }
    while !p.b.is_zero() {
        if p.a.bits() < 128 || !p.words(go)? {
            p.divide(go, div, mul)?;
        }
    }
    let (g, [mut s, ..]) = (p.a, p.by.expect("it was asked for"));
    // s is known up to multiples of m = |b| / g, and Euclid's is the one between -m/2 and m/2
    let m = div(&b.abs(), &g)?.0;
    s = div(&s, &m)?.1;
    // Euclid sees |a|: there the only case in which both m/2 and -m/2 are whole is m = 2, and he takes 1
    let twice = s.shl(1);
    if twice.abs() > m {
        s = if s.is_neg() { s + &m } else { s - &m };
    } else if twice.abs() == m && s.is_neg() != a.is_neg() {
        s = -s;
    }
    let t = div(&(&g - &mul(&s, a)?), b)?.0;
    Some((g, s, t))
}
