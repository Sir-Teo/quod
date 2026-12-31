//! Dense univariate polynomials modulo primes below 2^31, lowest degree first, trimmed.
use crate::Poly;
use quod_num::{prime, work, Int};
use std::cell::RefCell;

pub type P = Vec<u64>;

/// A prime with a precomputed reciprocal (Barrett reduction).
#[derive(Clone, Copy, Debug)]
pub struct Fp {
    pub p: u64,
    inv: u64,
}
thread_local! {
    static PRIMES: RefCell<Vec<u64>> = const { RefCell::new(vec![]) };
}
/// The i-th prime counting down from 2^31.
pub fn big_prime(i: usize) -> Fp {
    PRIMES.with(|c| {
        let mut v = c.borrow_mut();
        while v.len() <= i {
            let mut q = v.last().map_or((1u64 << 31) - 1, |x| x - 2);
            while !prime::is_prime(&Int::from(q)).expect("always known below 2^64") {
                q -= 2;
            }
            v.push(q);
        }
        Fp::new(v[i])
    })
}
pub fn trim(a: &mut P) {
    while a.last() == Some(&0) {
        a.pop();
    }
}
impl Fp {
    pub fn new(p: u64) -> Fp {
        Fp { p, inv: u64::MAX / p }
    }
    #[inline]
    pub fn red(&self, x: u64) -> u64 {
        let q = ((x as u128 * self.inv as u128) >> 64) as u64;
        let r = x - q * self.p;
        let r = if r >= self.p { r - self.p } else { r };
        if r >= self.p { r - self.p } else { r }
    }
    #[inline]
    pub fn mul(&self, a: u64, b: u64) -> u64 {
        self.red(a * b)
    }
    #[inline]
    pub fn add(&self, a: u64, b: u64) -> u64 {
        let s = a + b;
        if s >= self.p { s - self.p } else { s }
    }
    #[inline]
    pub fn sub(&self, a: u64, b: u64) -> u64 {
        if a >= b { a - b } else { a + self.p - b }
    }
    pub fn pow(&self, mut a: u64, mut e: u64) -> u64 {
        let mut r = 1;
        while e > 0 {
            if e & 1 == 1 {
                r = self.mul(r, a);
            }
            a = self.mul(a, a);
            e >>= 1;
        }
        r
    }
    pub fn inv(&self, a: u64) -> u64 {
        self.pow(a, self.p - 2)
    }
    pub fn int(&self, n: &Int) -> u64 {
        if let Some(x) = n.to_i64() {
            return x.rem_euclid(self.p as i64) as u64;
        }
        n.with_limbs(|neg, m| {
            // Half a limb at a time: what is left stays below 2^31
            let r = m.iter().rev().fold(0, |r, x| self.red(self.red(r << 32 | x >> 32) << 32 | x & 0xffff_ffff));
            if neg { self.sub(0, r) } else { r }
        })
    }
    pub fn poly(&self, a: &[Int]) -> P {
        let mut r: P = a.iter().map(|c| self.int(c)).collect();
        trim(&mut r);
        r
    }
    pub fn padd(&self, a: &P, b: &P) -> P {
        let mut r: P = (0..a.len().max(b.len())).map(|i| self.add(*a.get(i).unwrap_or(&0), *b.get(i).unwrap_or(&0))).collect();
        trim(&mut r);
        r
    }
    pub fn psub(&self, a: &P, b: &P) -> P {
        let mut r: P = (0..a.len().max(b.len())).map(|i| self.sub(*a.get(i).unwrap_or(&0), *b.get(i).unwrap_or(&0))).collect();
        trim(&mut r);
        r
    }
    pub fn scale(&self, a: &P, k: u64) -> P {
        let mut r: P = a.iter().map(|&x| self.mul(x, k)).collect();
        trim(&mut r);
        r
    }
    pub fn pmul(&self, a: &P, b: &P) -> P {
        if a.is_empty() || b.is_empty() {
            return vec![];
        }
        let big = self.p * self.p * 2; // products stay below 2^62, so sums fit
        let mut r = vec![0u64; a.len() + b.len() - 1];
        for (k, out) in r.iter_mut().enumerate() {
            let (lo, hi) = (k.saturating_sub(b.len() - 1), k.min(a.len() - 1));
            let mut acc = 0u64;
            for i in lo..=hi {
                acc += a[i] * b[k - i];
                if acc >= big {
                    acc -= big;
                }
            }
            *out = self.red(acc);
        }
        trim(&mut r);
        r
    }
    /// x := x + c y without reduction: every entry of x stays below 2 p^2, a sum that `red` takes. Entries of y and c are
    /// below p.
    #[inline]
    pub fn add_to(&self, x: &mut [u64], y: &[u64], c: u64) {
        let big = self.p * self.p * 2;
        for (x, &y) in x.iter_mut().zip(y) {
            let t = *x + c * y;
            *x = if t >= big { t - big } else { t };
        }
    }
    /// What is left of `r` modulo `b`, in place; `out` gets the coefficients of the quotient, highest first.
    fn reduce(&self, r: &mut P, b: &[u64], mut out: impl FnMut(u64)) {
        let top = b.len() - 1;
        let inv = if b[top] == 1 { 1 } else { self.inv(b[top]) };
        for i in (0..(r.len() + 1).saturating_sub(b.len())).rev() {
            let c = self.mul(self.red(r[i + top]), inv);
            out(c);
            if c != 0 {
                let n = self.p - c;
                self.add_to(&mut r[i..i + top], &b[..top], n);
            }
        }
        r.truncate(top);
        r.iter_mut().for_each(|x| *x = self.red(*x));
        trim(r);
    }
    pub fn divrem(&self, a: &P, b: &P) -> (P, P) {
        let (mut r, mut q) = (a.clone(), vec![]);
        self.reduce(&mut r, b, |c| q.push(c));
        q.reverse();
        trim(&mut q);
        (q, r)
    }
    pub fn rem(&self, a: &P, b: &P) -> P {
        let mut r = a.clone();
        self.reduce(&mut r, b, |_| ());
        r
    }
    pub fn monic(&self, a: &P) -> P {
        match a.last() {
            Some(&l) if l != 1 => self.scale(a, self.inv(l)),
            _ => a.clone(),
        }
    }
    pub fn gcd(&self, a: &P, b: &P) -> P {
        let (mut a, mut b) = (a.clone(), b.clone());
        while !b.is_empty() {
            let r = self.rem(&a, &b);
            a = std::mem::replace(&mut b, r);
        }
        self.monic(&a)
    }
    pub fn deriv(&self, a: &P) -> P {
        let mut d: P = a.iter().enumerate().skip(1).map(|(i, &c)| self.mul(c, i as u64 % self.p)).collect();
        trim(&mut d);
        d
    }
    /// (s, t) with s a + t b = 1 for coprime a, b.
    pub fn bezout(&self, a: &P, b: &P) -> (P, P) {
        let (mut r0, mut r1) = (a.clone(), b.clone());
        let (mut s0, mut s1, mut t0, mut t1): (P, P, P, P) = (vec![1], vec![], vec![], vec![1]);
        while !r1.is_empty() {
            let (q, r) = self.divrem(&r0, &r1);
            (r0, r1) = (r1, r);
            let s = self.psub(&s0, &self.pmul(&q, &s1));
            (s0, s1) = (s1, s);
            let t = self.psub(&t0, &self.pmul(&q, &t1));
            (t0, t1) = (t1, t);
        }
        let k = self.inv(r0[0]);
        (self.scale(&s0, k), self.scale(&t0, k))
    }
    pub fn eval(&self, a: &[u64], x: u64) -> u64 {
        a.iter().rev().fold(0, |r, &c| self.red(r * x + c))
    }
    /// Resultant of the polynomials given by `a` and `b` regarded as having the degrees of the
    /// untrimmed slices (so vanishing leading coefficients are accounted for).
    pub fn resultant(&self, a: &[u64], b: &[u64]) -> u64 {
        let (mut m, mut n) = (a.len() - 1, b.len() - 1);
        let (mut a, mut b) = (a.to_vec(), b.to_vec());
        let mut res = 1u64;
        trim(&mut a);
        trim(&mut b);
        if a.is_empty() || b.is_empty() {
            return if m == 0 && n == 0 { 1 } else if a.is_empty() && n == 0 || b.is_empty() && m == 0 { u64::from(m + n == 0) } else { 0 };
        }
        let (da, db) = (a.len() - 1, b.len() - 1);
        if da < m && db < n {
            return 0;
        }
        // Lowering the formal degree of a by k multiplies by (lc b)^k (with a sign), and conversely.
        if da < m {
            res = self.pow(b[db], (m - da) as u64);
            if (m - da) * n % 2 == 1 {
                res = self.sub(0, res);
            }
            m = da;
        } else if db < n {
            res = self.pow(a[da], (n - db) as u64);
            n = db;
        }
        loop {
            if m < n {
                std::mem::swap(&mut a, &mut b);
                std::mem::swap(&mut m, &mut n);
                if m * n % 2 == 1 {
                    res = self.sub(0, res);
                }
            }
            if n == 0 {
                return self.mul(res, self.pow(b[0], m as u64));
            }
            let r = self.rem(&a, &b);
            if r.is_empty() {
                return 0;
            }
            let d = r.len() - 1;
            // res(a, b) = (-1)^{mn} lc(b)^{m-d} res(b, r)
            res = self.mul(res, self.pow(b[n], (m - d) as u64));
            if m * n % 2 == 1 {
                res = self.sub(0, res);
            }
            a = std::mem::replace(&mut b, r);
            (m, n) = (n, d);
        }
    }
    /// Coefficients of the polynomial of degree < n through (0, v0), (1, v1), ...
    pub fn interpolate(&self, v: &[u64]) -> P {
        // Newton divided differences at 0, 1, 2, ...
        let n = v.len();
        let mut d = v.to_vec();
        for j in 1..n {
            let inv = self.inv(j as u64);
            for i in (j..n).rev() {
                d[i] = self.mul(self.sub(d[i], d[i - 1]), inv);
            }
        }
        let mut r = vec![0u64; n];
        for i in (0..n).rev() {
            // r = r * (x - i) + d[i]
            let k = self.sub(0, i as u64 % self.p);
            for j in (0..n).rev() {
                let up = if j > 0 { r[j - 1] } else { 0 };
                r[j] = self.red(r[j] * k + up);
            }
            r[0] = self.add(r[0], d[i]);
        }
        r
    }
    /// a b modulo f
    fn mulmod(&self, a: &P, b: &P, f: &P) -> P {
        let mut r = self.pmul(a, b);
        self.reduce(&mut r, f, |_| ());
        r
    }
    fn powmod(&self, a: &P, e: u64, f: &P) -> Option<P> {
        let mut r = vec![1];
        for i in (0..64 - e.leading_zeros()).rev() {
            work::spend(3 * (r.len() * f.len()) as u64 + 8).then_some(())?;
            r = self.mulmod(&r, &r, f);
            if e >> i & 1 == 1 {
                r = self.mulmod(&r, a, f);
            }
        }
        Some(r)
    }
    /// The powers 1, x^p, x^(2p), ... modulo f, one row for each: h^p is h(x^p), a product of these rows with the
    /// coefficients of h, instead of a power to be computed for every h.
    fn frobenius(&self, f: &P) -> Option<Vec<P>> {
        let n = f.len() - 1;
        let step = self.powmod(&vec![0, 1], self.p, f)?;
        let mut rows = vec![vec![1]];
        while rows.len() < n {
            work::spend(3 * (n * step.len()) as u64 + 8).then_some(())?;
            rows.push(self.mulmod(rows.last()?, &step, f));
        }
        Some(rows)
    }
    fn raised(&self, h: &P, rows: &[P]) -> Option<P> {
        work::spend((h.len() * rows.len()) as u64 + 8).then_some(())?;
        let mut r = vec![0; rows.len()];
        for (&c, row) in h.iter().zip(rows).filter(|(c, _)| **c != 0) {
            self.add_to(&mut r, row, c);
        }
        r.iter_mut().for_each(|x| *x = self.red(*x));
        trim(&mut r);
        Some(r)
    }
    /// The monic squarefree f as product of polynomials whose irreducible factors have the same degree: (product, degree).
    /// `None`: the budget is gone.
    pub fn distinct_degree(&self, f: &P) -> Option<Vec<(P, usize)>> {
        let mut out = vec![];
        let (x, rows) = (vec![0, 1], if f.len() > 2 { self.frobenius(f)? } else { vec![] });
        let (mut f, mut h, mut d) = (f.clone(), x.clone(), 1);
        while f.len() > 2 * d {
            h = self.rem(&self.raised(&h, &rows)?, &f);
            let g = self.gcd(&f, &self.psub(&h, &x));
            work::spend((f.len() * f.len()) as u64).then_some(())?;
            if g.len() > 1 {
                f = self.divrem(&f, &g).0;
                h = self.rem(&h, &f);
                out.push((g, d));
            }
            d += 1;
        }
        if f.len() > 1 {
            let d = f.len() - 1;
            out.push((self.monic(&f), d));
        }
        Some(out)
    }
    /// The irreducible factors, all of degree d, of the monic g (Cantor and Zassenhaus 1981), for odd p.
    pub fn equal_degree(&self, g: &P, d: usize, out: &mut Vec<P>) -> Option<()> {
        if g.len() - 1 == d {
            out.push(g.clone());
            return Some(());
        }
        let rows = if d > 1 { self.frobenius(g)? } else { vec![] };
        self.split(g, d, &rows, out)
    }
    fn split(&self, g: &P, d: usize, rows: &[P], out: &mut Vec<P>) -> Option<()> {
        if g.len() - 1 == d {
            out.push(g.clone());
            return Some(());
        }
        let mut seed = 0x9E3779B97F4A7C15u64 ^ (g.len() as u64);
        loop {
            let mut r: P = (0..g.len() - 1)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    seed % self.p
                })
                .collect();
            trim(&mut r);
            if r.len() < 2 {
                continue;
            }
            // (p^d - 1)/2 = (1 + p + ... + p^(d-1)) (p - 1)/2
            let (mut norm, mut next) = (r.clone(), r);
            for _ in 1..d {
                next = self.rem(&self.raised(&next, rows)?, g);
                norm = self.mulmod(&norm, &next, g);
                work::spend(3 * (g.len() * g.len()) as u64).then_some(())?;
            }
            let h = self.gcd(g, &self.psub(&self.powmod(&norm, (self.p - 1) / 2, g)?, &vec![1]));
            if h.len() > 1 && h.len() < g.len() {
                self.split(&h, d, rows, out)?;
                return self.split(&self.divrem(g, &h).0, d, rows, out);
            }
        }
    }
}
/// Garner-style accumulation of residues: value modulo the product of the primes seen.
pub struct Crt {
    pub m: Int,
    pub v: Vec<Int>,
}
impl Crt {
    pub fn new(n: usize) -> Crt {
        Crt { m: Int::ONE, v: vec![Int::ZERO; n] }
    }
    /// Fold in residues modulo a new prime. Returns true if nothing changed.
    pub fn push(&mut self, f: &Fp, r: &[u64]) -> bool {
        let inv = f.inv(f.int(&self.m));
        let mut same = true;
        let next = &self.m * &Int::from(f.p);
        for (v, &x) in self.v.iter_mut().zip(r) {
            let t = f.mul(f.sub(x, f.int(v)), inv);
            if t != 0 {
                same = false;
                // keep symmetric residues so small values settle immediately
                let t = if t > f.p / 2 { Int::from(t as i64 - f.p as i64) } else { Int::from(t) };
                *v = &*v + &(&self.m * &t);
            }
        }
        self.m = next;
        same
    }
}
/// True only if a specialization proves gcd(a, b) has degree 0 in `v`.
pub fn coprime_image(a: &Poly, b: &Poly, v: usize) -> bool {
    let q = Fp::new(1_073_741_789);
    let point = |i: usize| q.pow(7, 1000 + 37 * i as u64);
    let image = |f: &Poly| -> Option<P> {
        let mut out = vec![0u64; f.degree(v) as usize + 1];
        for (m, c) in f.terms() {
            let d = q.int(c.den());
            if d == 0 {
                return None;
            }
            let mut k = if d == 1 { q.int(c.num()) } else { q.mul(q.int(c.num()), q.inv(d)) };
            for (i, &e) in m.iter().enumerate() {
                if i != v && e > 0 {
                    k = q.mul(k, q.pow(point(i), e as u64));
                }
            }
            let e = *m.get(v).unwrap_or(&0) as usize;
            out[e] = q.add(out[e], k);
        }
        // The leading coefficient must survive for the degree bound to hold.
        if *out.last().unwrap() == 0 { None } else { Some(out) }
    };
    let (Some(mut x), Some(mut y)) = (image(a), image(b)) else { return false };
    while !y.is_empty() {
        // One step takes time with the product of the two lengths.
        if !work::spend(4 * (x.len().saturating_sub(y.len()) + 1) as u64 * y.len() as u64) {
            return false;
        }
        let r = q.rem(&x, &y);
        (x, y) = (y, r);
    }
    x.len() == 1
}

#[cfg(test)]
mod tests {
    use super::*;
    fn random(seed: &mut u64, n: usize, p: u64) -> P {
        let mut r: P = (0..n)
            .map(|_| {
                *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (*seed >> 20) % p
            })
            .collect();
        trim(&mut r);
        r
    }
    fn slow(f: &Fp, a: &P, b: &P) -> P {
        let mut r = vec![0u64; a.len() + b.len()];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                r[i + j] = ((r[i + j] as u128 + *x as u128 * *y as u128) % f.p as u128) as u64;
            }
        }
        trim(&mut r);
        r
    }
    #[test]
    fn products_and_quotients() {
        let mut seed = 5;
        for p in [3, 101, 1_073_741_789, (1 << 31) - 1] {
            let f = Fp::new(p);
            assert_eq!(f.red(u64::MAX), u64::MAX % p);
            for n in [Int::from(-7i64), Int::from(i64::MIN), Int::from(3i64).pow(90), -Int::from(7i64).pow(300)] {
                assert_eq!(f.int(&n), n.div_floor(&Int::from(p)).1.to_u64().unwrap());
            }
            for n in 1..40 {
                let (a, b) = (random(&mut seed, 60, p), random(&mut seed, n, p));
                assert_eq!(f.pmul(&a, &b), slow(&f, &a, &b));
                if b.is_empty() {
                    continue;
                }
                let (q, r) = f.divrem(&a, &b);
                assert!(r.len() < b.len());
                assert_eq!(f.rem(&a, &b), r);
                assert_eq!(f.padd(&slow(&f, &q, &b), &r), a);
            }
        }
    }
    #[test]
    fn factors_of_products() {
        let mut seed = 11;
        for f in [Fp::new(13), Fp::new(10_007), big_prime(3)] {
            for n in 2..30 {
                let g = f.monic(&random(&mut seed, n, f.p));
                if g.len() < 2 || f.gcd(&g, &f.deriv(&g)).len() != 1 {
                    continue;
                }
                let mut parts = vec![];
                for (h, d) in f.distinct_degree(&g).unwrap() {
                    let old = parts.len();
                    f.equal_degree(&h, d, &mut parts).unwrap();
                    for q in &parts[old..] {
                        // x^(p^d) = x modulo an irreducible factor of degree d, and for no smaller d
                        let mut x = f.rem(&vec![0, 1], q);
                        for k in 1..=d {
                            x = f.powmod(&x, f.p, q).unwrap();
                            assert_eq!(x == f.rem(&vec![0, 1], q), k % d == 0, "{q:?}");
                        }
                        assert_eq!(q.len() - 1, d);
                    }
                }
                assert_eq!(parts.iter().fold(vec![1], |a, b| slow(&f, &a, b)), g);
            }
        }
    }
}
