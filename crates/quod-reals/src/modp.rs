//! Dense univariate polynomials modulo primes below 2^31, lowest degree first, trimmed.
use quod_num::{prime, Int};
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
            while !prime::is_prime(&Int::from(q)) {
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
        n.div_floor(&Int::from(self.p)).1.to_u64().unwrap_or(0)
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
    pub fn divrem(&self, a: &P, b: &P) -> (P, P) {
        let mut r = a.clone();
        if a.len() < b.len() {
            return (vec![], r);
        }
        let inv = self.inv(b[b.len() - 1]);
        let mut q = vec![0; a.len() - b.len() + 1];
        for i in (0..q.len()).rev() {
            let c = self.mul(r[i + b.len() - 1], inv);
            q[i] = c;
            if c != 0 {
                let n = self.p - c;
                for (j, &y) in b.iter().enumerate() {
                    r[i + j] = self.red(r[i + j] + n * y);
                }
            }
        }
        trim(&mut q);
        trim(&mut r);
        (q, r)
    }
    pub fn rem(&self, a: &P, b: &P) -> P {
        self.divrem(a, b).1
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
    /// Inverse of a modulo m, unless they share a factor.
    pub fn inv_mod(&self, a: &P, m: &P) -> Option<P> {
        let (mut r0, mut r1) = (m.clone(), self.rem(a, m));
        let (mut t0, mut t1): (P, P) = (vec![], vec![1]);
        while !r1.is_empty() {
            let (q, r) = self.divrem(&r0, &r1);
            (r0, r1) = (r1, r);
            let t = self.psub(&t0, &self.pmul(&q, &t1));
            (t0, t1) = (t1, t);
        }
        if r0.len() != 1 { None } else { Some(self.rem(&self.scale(&t0, self.inv(r0[0])), m)) }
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
    fn powmod(&self, a: &P, e: &Int, f: &P) -> P {
        let mut r = vec![1];
        for i in (0..e.bits()).rev() {
            r = self.rem(&self.pmul(&r, &r), f);
            if e.bit(i) {
                r = self.rem(&self.pmul(&r, a), f);
            }
        }
        r
    }
    /// Distinct-degree factorization of a monic squarefree polynomial: (product, degree).
    pub fn distinct_degree(&self, f: &P) -> Vec<(P, usize)> {
        let mut out = vec![];
        let mut f = f.clone();
        let x: P = vec![0, 1];
        let mut h = self.rem(&x, &f);
        let mut d = 1;
        let e = Int::from(self.p);
        while f.len() > 2 * d {
            h = self.powmod(&h, &e, &f);
            let g = self.gcd(&f, &self.psub(&h, &x));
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
        out
    }
    /// Split a product of irreducibles of equal degree d (Cantor-Zassenhaus, odd p).
    pub fn equal_degree(&self, g: &P, d: usize, out: &mut Vec<P>) {
        if g.len() - 1 == d {
            out.push(g.clone());
            return;
        }
        let e = (Int::from(self.p).pow(d as u64) - Int::ONE).shr(1);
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
            let h = self.gcd(g, &self.psub(&self.powmod(&r, &e, g), &vec![1]));
            if h.len() > 1 && h.len() < g.len() {
                self.equal_degree(&h, d, out);
                self.equal_degree(&self.divrem(g, &h).0, d, out);
                return;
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
