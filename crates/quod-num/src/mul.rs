//! Products of long numbers, given as limbs from the lowest up.
//!
//! * by the school, for the shorter factor below [`KARATSUBA`] limbs;
//! * Karatsuba's three products of halves instead of four, in a workspace that is laid out once;
//! * from [`transform_wins`] on by number-theoretic transforms modulo three primes just below 2^62. A coefficient of the
//!   product of two rows of `n` limbs is below n 2^128, so its remainders modulo the three determine it as long as n is
//!   below 2^57: the product is exact, no rounding is involved.
use std::sync::OnceLock;

/// From so many limbs on in the shorter factor, halves are multiplied.
const KARATSUBA: usize = 28;

/// r += a y, for as many limbs as `a` has; what is carried out of them is given back.
#[inline]
fn add_row(r: &mut [u64], a: &[u64], y: u64) -> u64 {
    let mut c = 0u64;
    for (r, &x) in r.iter_mut().zip(a) {
        let t = x as u128 * y as u128 + *r as u128 + c as u128;
        *r = t as u64;
        c = (t >> 64) as u64;
    }
    c
}
/// Writes a b by the school method; `r` has as many limbs as both together, and what was in it is lost.
pub(crate) fn school(r: &mut [u64], a: &[u64], b: &[u64]) {
    r[..a.len()].fill(0);
    for (j, &y) in b.iter().enumerate() {
        r[j + a.len()] = add_row(&mut r[j..j + a.len()], a, y);
    }
}
/// Writes a^2: every product of two different limbs is needed twice and worked out once.
fn school_square(r: &mut [u64], a: &[u64]) {
    let n = a.len();
    r[..2 * n].fill(0);
    for i in 0..n.saturating_sub(1) {
        r[i + n] = add_row(&mut r[2 * i + 1..i + n], &a[i + 1..], a[i]);
    }
    let (mut c, mut top) = (0u64, 0u64);
    for (pair, &x) in r[..2 * n].chunks_exact_mut(2).zip(a) {
        let s = x as u128 * x as u128;
        let (lo, hi) = (pair[0] << 1 | top, pair[1] << 1 | pair[0] >> 63);
        top = pair[1] >> 63;
        let t = lo as u128 + (s as u64) as u128 + c as u128;
        pair[0] = t as u64;
        let t = hi as u128 + (s >> 64) + (t >> 64);
        pair[1] = t as u64;
        c = (t >> 64) as u64;
    }
}
/// Divides t, which has 2 n + 1 limbs and is below m^2, by B^n modulo m: leaves the least remainder in the limbs from n on.
/// `inverse` is -1 / m modulo B.
pub(crate) fn montgomery(t: &mut [u64], m: &[u64], inverse: u64) {
    let n = m.len();
    // What is carried into limb i + n
    let mut over = 0u64;
    for i in 0..n {
        let y = t[i].wrapping_mul(inverse);
        let c = add_row(&mut t[i..i + n], m, y);
        let (s, c1) = t[i + n].overflowing_add(c);
        let (s, c2) = s.overflowing_add(over);
        t[i + n] = s;
        over = (c1 | c2) as u64;
    }
    t[2 * n] += over;
    let high = &mut t[n..];
    if high[n] > 0 || high[..n].iter().rev().ge(m.iter().rev()) {
        sub_at(high, m);
    }
}
/// r += a, and the carry goes on as far as it has to; what is carried out of `r` is given back.
fn add_at(r: &mut [u64], a: &[u64]) -> bool {
    let mut c = false;
    let (low, high) = r.split_at_mut(a.len());
    for (r, &x) in low.iter_mut().zip(a) {
        let (s, c1) = r.overflowing_add(x);
        let (s, c2) = s.overflowing_add(c as u64);
        (*r, c) = (s, c1 | c2);
    }
    for r in high {
        if !c {
            break;
        }
        (*r, c) = r.overflowing_add(1);
    }
    c
}
/// r -= a, likewise.
fn sub_at(r: &mut [u64], a: &[u64]) -> bool {
    let mut c = false;
    let (low, high) = r.split_at_mut(a.len());
    for (r, &x) in low.iter_mut().zip(a) {
        let (s, c1) = r.overflowing_sub(x);
        let (s, c2) = s.overflowing_sub(c as u64);
        (*r, c) = (s, c1 | c2);
    }
    for r in high {
        if !c {
            break;
        }
        (*r, c) = r.overflowing_sub(1);
    }
    c
}
/// Writes |a - b| and says whether b was the larger. `b` is not longer than `a`.
fn distance(r: &mut [u64], a: &[u64], b: &[u64]) -> bool {
    let less = a[b.len()..].iter().all(|x| *x == 0) && a[..b.len()].iter().rev().lt(b.iter().rev());
    if less {
        r[..b.len()].copy_from_slice(b);
        r[b.len()..].fill(0);
        sub_at(r, &a[..b.len()]);
    } else {
        r.copy_from_slice(a);
        sub_at(r, b);
    }
    less
}
/// Limbs of workspace for `karatsuba` with factors of `n` limbs.
fn workspace(n: usize) -> usize {
    2 * n + 128
}
/// Writes a b, where both have `n` limbs and `r` has 2 n. `None` for `b` stands for a square.
fn karatsuba(r: &mut [u64], a: &[u64], b: Option<&[u64]>, tmp: &mut [u64]) {
    let n = a.len();
    if n < KARATSUBA {
        return match b { Some(b) => school(r, a, b), None => school_square(r, a) };
    }
    // a = a1 B^h + a0, and a0 is the longer half or as long
    let h = n.div_ceil(2);
    let (a0, a1) = a.split_at(h);
    let halves = b.map(|b| b.split_at(h));
    // (a0 - a1) (b1 - b0) + a0 b0 + a1 b1 = a0 b1 + a1 b0
    let (mid, rest) = tmp.split_at_mut(2 * h);
    let (x, y) = r[..2 * h].split_at_mut(h);
    let less = distance(x, a0, a1);
    let minus = match halves {
        Some((b0, b1)) => {
            let less_b = distance(y, b0, b1);
            karatsuba(mid, x, Some(y), rest);
            less == less_b
        }
        None => {
            karatsuba(mid, x, None, rest);
            true
        }
    };
    let (low, high) = r.split_at_mut(2 * h);
    karatsuba(low, a0, halves.map(|b| b.0), rest);
    karatsuba(high, a1, halves.map(|b| b.1), rest);
    // The sum of the three, with the limb above it
    let sum = &mut rest[..2 * h + 1];
    sum[..2 * h].copy_from_slice(low);
    sum[2 * h] = 0;
    add_at(sum, high);
    if minus { sub_at(sum, mid) } else { add_at(sum, mid) };
    let used = sum.len() - sum.iter().rev().take_while(|x| **x == 0).count();
    add_at(&mut r[h..], &sum[..used]);
}
/// Is the transform the quicker way for factors of so many limbs?
fn transform_wins(long: usize, short: usize) -> bool {
    short >= 256 && transform_cost(long, short) < halves_cost(long, short)
}
/// Units of work: one is about one multiplication of two limbs.
fn halves_cost(long: usize, short: usize) -> f64 {
    let (n, m) = (long as f64, short as f64);
    if short < KARATSUBA { n * m } else { n / m * (KARATSUBA * KARATSUBA) as f64 * (m / KARATSUBA as f64).powf(1.585) }
}
fn transform_cost(long: usize, short: usize) -> f64 {
    let n = length(long + short) as f64;
    9.0 * n * n.log2()
}
pub(crate) fn cost(long: u64, short: u64) -> u64 {
    let (l, s) = (long.max(1) as usize, short.max(1) as usize);
    if transform_wins(l, s) { transform_cost(l, s) as u64 } else { halves_cost(l, s) as u64 }
}
/// Writes a b; `r` has as many limbs as both together.
pub(crate) fn product(r: &mut [u64], a: &[u64], b: &[u64]) {
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let square = std::ptr::eq(a, b);
    let m = b.len();
    if m < KARATSUBA {
        return if square { school_square(r, a) } else { school(r, a, b) };
    }
    if transform_wins(a.len(), m) {
        return transformed(r, a, (!square).then_some(b));
    }
    let mut tmp = vec![0; workspace(m)];
    if a.len() == m {
        return karatsuba(r, a, (!square).then_some(b), &mut tmp);
    }
    // The longer factor in pieces as long as the other
    r.fill(0);
    let mut part = vec![0; 2 * m];
    for (k, piece) in a.chunks(m).enumerate() {
        let part = &mut part[..piece.len() + m];
        if piece.len() == m { karatsuba(part, piece, Some(b), &mut tmp) } else { product(part, piece, b) }
        add_at(&mut r[k * m..], part);
    }
}

/// Remainders modulo a prime P = k 2^44 + 1 below 2^62, in Montgomery's form. Sums may be left between P and 4 P until
/// they are needed: that is what the two spare bits are for.
struct Field<const P: u64>;
/// Twiddle factors that are kept; for longer rows the others are products of two of them.
const KEPT: usize = 1 << 11;
struct Roots {
    /// `on[b]` is the product of g[i] over the bits i of b, where g[0]^2 = -1 and g[i + 1]^2 = g[i]. Part number b of a
    /// transform is a remainder modulo x^len - on[b]^2, which is (x^(len/2) - on[b]) (x^(len/2) + on[b]), and those are
    /// the parts 2 b and 2 b + 1 of the next level. `back` has the inverses.
    on: Vec<u64>,
    back: Vec<u64>,
    g: [u64; 40],
    g_back: [u64; 40],
}
impl<const P: u64> Field<P> {
    /// P p' = 1 modulo 2^64, because (k 2^44)^2 is a multiple of it.
    const INVERSE: u64 = 2u64.wrapping_sub(P);
    const ONE: u64 = ((1u128 << 64) % P as u128) as u64;
    const SQUARE: u64 = ((Self::ONE as u128 * Self::ONE as u128) % P as u128) as u64;
    /// a b / 2^64, below 2 P. The product of a and b has to be below 2^64 P.
    #[inline(always)]
    fn mul(a: u64, b: u64) -> u64 {
        let t = a as u128 * b as u128;
        let m = (t as u64).wrapping_mul(Self::INVERSE);
        ((t >> 64) as u64).wrapping_add(P).wrapping_sub((m as u128 * P as u128 >> 64) as u64)
    }
    #[inline(always)]
    fn below(a: u64, m: u64) -> u64 {
        a.min(a.wrapping_sub(m))
    }
    /// The representative below P of a number below 4 P.
    #[inline(always)]
    fn least(a: u64) -> u64 {
        Self::below(Self::below(a, 2 * P), P)
    }
    fn pow(mut b: u64, mut e: u64) -> u64 {
        let mut r = Self::ONE;
        while e > 0 {
            if e & 1 == 1 {
                r = Self::least(Self::mul(r, b));
            }
            b = Self::least(Self::mul(b, b));
            e >>= 1;
        }
        r
    }
    fn make() -> Roots {
        // The least number that is no square generates the group of order 2^44
        let root = (2..).map(|x| Self::mul(x, Self::SQUARE)).map(Self::least).find(|x| Self::pow(*x, (P - 1) / 2) != Self::ONE).expect("half of all numbers");
        let mut r = Roots { on: vec![Self::ONE], back: vec![Self::ONE], g: [0; 40], g_back: [0; 40] };
        for i in 0..40 {
            r.g[i] = Self::pow(root, (P - 1) >> (i + 2));
            r.g_back[i] = Self::pow(r.g[i], P - 2);
        }
        for i in 0..KEPT.trailing_zeros() as usize {
            for b in 0..1 << i {
                r.on.push(Self::least(Self::mul(r.on[b], r.g[i])));
                r.back.push(Self::least(Self::mul(r.back[b], r.g_back[i])));
            }
        }
        r
    }
    #[inline(always)]
    fn twiddle(kept: &[u64], g: &[u64; 40], b: usize) -> u64 {
        if b < KEPT {
            return kept[b];
        }
        let (mut w, mut rest, mut i) = (kept[b % KEPT], b / KEPT, KEPT.trailing_zeros() as usize);
        while rest > 0 {
            if rest & 1 == 1 {
                w = Self::least(Self::mul(w, g[i]));
            }
            (rest, i) = (rest >> 1, i + 1);
        }
        w
    }
    /// From the remainder modulo x^n - on[b]^2, with coefficients below 4 P, to the values at its n roots, below 4 P.
    fn forth(a: &mut [u64], b: usize, t: &Roots) {
        let w = |b| Self::twiddle(&t.on, &t.g, b);
        let n = a.len();
        match n {
            0 | 1 => {}
            2 => {
                let (u, v) = (Self::below(a[0], 2 * P), Self::mul(a[1], w(b)));
                (a[0], a[1]) = (u + v, u + 2 * P - v);
            }
            4 => Self::forth_four(a, w(b), w(2 * b), t.on[1]),
            // Two levels at once, and then one quarter after the other, so that each soon fits in the cache nearest by
            _ => {
                let q = n / 4;
                let (w1, w2) = (w(b), w(2 * b));
                let w3 = Self::least(Self::mul(w2, t.on[1]));
                let (x, y) = a.split_at_mut(2 * q);
                let ((x0, x1), (y0, y1)) = (x.split_at_mut(q), y.split_at_mut(q));
                for (((x0, x1), y0), y1) in x0.iter_mut().zip(x1).zip(y0).zip(y1) {
                    let (u0, u1) = (Self::below(*x0, 2 * P), Self::below(*x1, 2 * P));
                    let (v0, v1) = (Self::mul(*y0, w1), Self::mul(*y1, w1));
                    let (s0, s1) = (Self::below(u0 + v0, 2 * P), Self::mul(u1 + v1, w2));
                    let (d0, d1) = (Self::below(u0 + 2 * P - v0, 2 * P), Self::mul(u1 + 2 * P - v1, w3));
                    (*x0, *x1, *y0, *y1) = (s0 + s1, s0 + 2 * P - s1, d0 + d1, d0 + 2 * P - d1);
                }
                a.chunks_exact_mut(q).enumerate().for_each(|(k, a)| Self::forth(a, 4 * b + k, t));
            }
        }
    }
    #[inline(always)]
    fn forth_four(a: &mut [u64], w1: u64, w2: u64, i: u64) {
        let (u0, u1) = (Self::below(a[0], 2 * P), Self::below(a[1], 2 * P));
        let (v0, v1) = (Self::mul(a[2], w1), Self::mul(a[3], w1));
        let (s0, s1) = (Self::below(u0 + v0, 2 * P), Self::mul(u1 + v1, w2));
        let (d0, d1) = (Self::below(u0 + 2 * P - v0, 2 * P), Self::mul(Self::mul(u1 + 2 * P - v1, w2), i));
        (a[0], a[1], a[2], a[3]) = (s0 + s1, s0 + 2 * P - s1, d0 + d1, d0 + 2 * P - d1);
    }
    /// The way back, times n. Goes in with numbers below 2 P and comes out with such.
    fn back(a: &mut [u64], b: usize, t: &Roots) {
        let w = |b| Self::twiddle(&t.back, &t.g_back, b);
        let n = a.len();
        if n < 2 {
            return;
        }
        if n == 2 {
            let (x, y) = (a[0], a[1]);
            (a[0], a[1]) = (Self::below(x + y, 2 * P), Self::mul(x + 2 * P - y, w(b)));
            return;
        }
        let q = n / 4;
        if q > 1 {
            a.chunks_exact_mut(q).enumerate().for_each(|(k, a)| Self::back(a, 4 * b + k, t));
        }
        let (w1, w2) = (w(b), w(2 * b));
        let w3 = Self::least(Self::mul(w2, t.back[1]));
        let (x, y) = a.split_at_mut(2 * q);
        let ((x0, x1), (y0, y1)) = (x.split_at_mut(q), y.split_at_mut(q));
        for (((x0, x1), y0), y1) in x0.iter_mut().zip(x1).zip(y0).zip(y1) {
            let (s0, d0) = (Self::below(*x0 + *x1, 2 * P), Self::mul(*x0 + 2 * P - *x1, w2));
            let (s1, d1) = (Self::below(*y0 + *y1, 2 * P), Self::mul(*y0 + 2 * P - *y1, w3));
            (*x0, *x1) = (Self::below(s0 + s1, 2 * P), Self::below(d0 + d1, 2 * P));
            (*y0, *y1) = (Self::mul(s0 + 2 * P - s1, w1), Self::mul(d0 + 2 * P - d1, w1));
        }
    }
    /// The coefficients of a(x) b(x) modulo P, not in Montgomery's form. Their number is `length` of the limbs of the
    /// product: 2^k, or 2^k and half as many. The first 2^k values are those at the roots of x^(2^k) - 1, the others
    /// those at the roots of x^(2^(k-1)) - i.
    fn convolve(a: &[u64], b: Option<&[u64]>, n: usize, t: &Roots) -> Vec<u64> {
        let whole = if n.is_power_of_two() { n } else { n / 3 * 2 };
        let half = n - whole;
        let there = |a: &[u64]| {
            // 4 P is a little less than 2^64
            let load = |x: &u64| Self::below(*x, 4 * P);
            let mut v = Vec::with_capacity(n);
            v.extend(a.iter().map(load));
            v.resize(n, 0);
            if half > 0 {
                let (front, last) = v.split_at_mut(whole);
                let i = t.on[1];
                let mut tail = vec![0; half];
                for (k, tail) in tail.iter_mut().enumerate() {
                    // x^half = i and x^whole = -1
                    let (x, y, z) = (Self::least(front[k]), Self::mul(front[k + half], i), Self::least(last[k]));
                    *tail = Self::below(x + y, 2 * P) + P - z;
                }
                for (f, l) in front.iter_mut().zip(last.iter()) {
                    *f = Self::least(*f) + Self::least(*l);
                }
                last.copy_from_slice(&tail);
                Self::forth(last, 2, t);
            }
            Self::forth(&mut v[..whole], 0, t);
            v
        };
        let mut x = there(a);
        match b.map(there) {
            Some(y) => x.iter_mut().zip(y).for_each(|(x, y)| *x = Self::mul(Self::least(*x), y)),
            None => x.iter_mut().for_each(|x| { let y = Self::least(*x); *x = Self::mul(y, y) }),
        }
        // Each product has lost a factor 2^64, and the way back brings one of the length
        let scale = |n: usize| {
            let m = Self::pow(Self::mul(n as u64 % P, Self::SQUARE), P - 2);
            Self::least(Self::mul(m, Self::SQUARE))
        };
        let (front, last) = x.split_at_mut(whole);
        Self::back(front, 0, t);
        let s = scale(whole);
        // Out of Montgomery's form: a plain number times a plain factor 2^64 s
        front.iter_mut().for_each(|x| *x = Self::least(Self::mul(*x, s)));
        if half > 0 {
            Self::back(last, 2, t);
            let (s, i) = (scale(half), t.on[1]);
            // f = g + (x^whole - 1) q, and x^whole = -1 where the other remainder h is known: q = (g - h) / 2
            let two = Self::least(Self::pow(Self::mul(2, Self::SQUARE), P - 2));
            for k in 0..half {
                let h = Self::least(Self::mul(last[k], s));
                let g = Self::least(front[k] + Self::mul(front[k + half], i));
                let q = Self::least(Self::mul(g + P - h, two));
                last[k] = q;
                front[k] = Self::below(front[k] + P - q, P);
            }
        }
        x
    }
}
/// The least length that is offered from n on: 2^k or 3 2^k.
fn length(n: usize) -> usize {
    let p = n.next_power_of_two();
    if p >= 8 && n <= p / 4 * 3 { p / 4 * 3 } else { p.max(4) }
}
const P1: u64 = 262111 << 44 | 1;
const P2: u64 = 262105 << 44 | 1;
const P3: u64 = 262101 << 44 | 1;
/// Writes a b, or a^2.
fn transformed(r: &mut [u64], a: &[u64], b: Option<&[u64]>) {
    static ROOTS: OnceLock<(Roots, Roots, Roots)> = OnceLock::new();
    let t = ROOTS.get_or_init(|| (Field::<P1>::make(), Field::<P2>::make(), Field::<P3>::make()));
    let n = length(r.len());
    let x = Field::<P1>::convolve(a, b, n, &t.0);
    let y = Field::<P2>::convolve(a, b, n, &t.1);
    let z = Field::<P3>::convolve(a, b, n, &t.2);
    // Garner: the coefficient is x + P1 (u + P2 v)
    type F2 = Field<P2>;
    type F3 = Field<P3>;
    let f2 = |x: u64| F2::least(F2::mul(x % P2, F2::SQUARE));
    let f3 = |x: u64| F3::least(F3::mul(x % P3, F3::SQUARE));
    let (one_in_two, one_in_three) = (F2::pow(f2(P1), P2 - 2), F3::pow(f3(P1), P3 - 2));
    let two_in_three = F3::pow(f3(P2), P3 - 2);
    let both = P1 as u128 * P2 as u128;
    let (low, high) = (both as u64, (both >> 64) as u64);
    // What goes on into the next limb: three limbs less one
    let mut carry = 0u128;
    for (k, r) in r.iter_mut().enumerate() {
        let (x, y, z) = (x[k], y[k], z[k]);
        // P1 > P2 > P3, and all three are close to each other
        let u = F2::least(F2::mul(y + P2 - F2::below(x, P2), one_in_two));
        let v = F3::least(F3::mul(z + P3 - F3::below(x, P3), one_in_three));
        let v = F3::least(F3::mul(v + P3 - F3::below(u, P3), two_in_three));
        let first = x as u128 + P1 as u128 * u as u128;
        let (m0, m1) = (low as u128 * v as u128, high as u128 * v as u128);
        let s0 = (first as u64) as u128 + (m0 as u64) as u128 + (carry as u64) as u128;
        *r = s0 as u64;
        carry = (first >> 64) + (m0 >> 64) + (carry >> 64) + (s0 >> 64) + m1;
    }
    debug_assert_eq!(carry, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn limbs(s: &mut u64, n: usize) -> Vec<u64> {
        let kind = { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; *s % 4 };
        (0..n).map(|_| {
            *s ^= *s << 13;
            *s ^= *s >> 7;
            *s ^= *s << 17;
            match (kind, *s >> 61) {
                (0, _) => u64::MAX,
                (1, 0..=4) => 0,
                (2, 0..=1) => u64::MAX,
                (2, 2) => 4 * P2 + (*s & 1),
                _ => s.wrapping_mul(0x9E37_79B9_7F4A_7C15),
            }
        }).collect()
    }
    /// All ways give the product that the school gives, for lengths around every boundary and for the largest limbs.
    #[test]
    fn all_ways_agree() {
        let mut s = 0x1234_5678_9ABC_DEF1;
        let mut lengths = vec![];
        for n in [1, 2, 3, 5, 8, 27, 28, 29, 31, 33, 55, 56, 57, 63, 64, 65, 95, 96, 97, 127, 128, 129, 191, 192, 193, 256, 300, 384, 385, 500, 700] {
            for m in [1, 2, 7, 27, 28, 30, 64, 100, 255, 256, 257, n / 2, n - 1, n] {
                if m > 0 && m <= n {
                    lengths.push((n, m));
                }
            }
        }
        for (n, m) in lengths {
            let (a, b) = (limbs(&mut s, n), limbs(&mut s, m));
            let mut right = vec![7; n + m];
            school(&mut right, &a, &b);
            let mut r = vec![7; n + m];
            transformed(&mut r, &a, Some(&b));
            assert_eq!(r, right, "transform {n} {m}");
            r.fill(7);
            product(&mut r, &b, &a);
            assert_eq!(r, right, "product {n} {m}");
            if n == m {
                r.fill(7);
                karatsuba(&mut r, &a, Some(&b), &mut vec![9; workspace(n)]);
                assert_eq!(r, right, "halves {n}");
                school(&mut right, &a, &a);
                for way in 0..4 {
                    r.fill(7);
                    match way {
                        0 => school_square(&mut r, &a),
                        1 => karatsuba(&mut r, &a, None, &mut vec![9; workspace(n)]),
                        2 => transformed(&mut r, &a, None),
                        _ => product(&mut r, &a, &a),
                    }
                    assert_eq!(r, right, "square {way} {n}");
                }
            }
        }
    }
    /// Long transforms, with twiddle factors that are put together, against Karatsuba's way.
    #[test]
    fn long_products_agree() {
        let mut s = 0xDEAD_BEEF_1234_5677;
        for n in [3000, 6144, 8193, 12289, 20000] {
            let (a, b) = (limbs(&mut s, n), limbs(&mut s, n));
            let (mut right, mut r) = (vec![7; 2 * n], vec![7; 2 * n]);
            karatsuba(&mut right, &a, Some(&b), &mut vec![0; workspace(n)]);
            transformed(&mut r, &a, Some(&b));
            assert!(r == right, "{n}");
        }
    }
    #[test]
    fn primes_are_prime() {
        for p in [P1, P2, P3] {
            assert!(p < 1 << 62 && p % (1 << 44) == 1 && crate::prime::is_prime(&crate::Int::from(p)) == Some(true));
        }
    }
}
