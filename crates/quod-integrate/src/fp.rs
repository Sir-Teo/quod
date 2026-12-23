//! Arithmetic modulo a prime just below 2^62 (Montgomery form), roots, and rational
//! reconstruction. All linear algebra in this crate runs here first.
use quod_num::{prime, Int, Rat};

#[derive(Clone, Copy)]
pub struct Fp {
    pub p: u64,
    ninv: u64,
    r2: u64,
    pub one: u64,
}
impl Fp {
    pub fn new(p: u64) -> Fp {
        let mut inv = 1u64;
        for _ in 0..6 {
            inv = inv.wrapping_mul(2u64.wrapping_sub(p.wrapping_mul(inv)));
        }
        let one = ((1u128 << 64) % p as u128) as u64;
        let r2 = (one as u128 * one as u128 % p as u128) as u64;
        Fp { p, ninv: inv.wrapping_neg(), r2, one }
    }
    /// The k-th prime = 1 mod 840 below 2^61, so roots of order 2, 3, 4, 5, 6, 7, 8 exist.
    pub fn nth(k: &mut u64) -> Fp {
        loop {
            *k += 1;
            let m = (1u64 << 61) / 840 - *k;
            // one factor each of 3, 5, 7 and three of 2: keeps root extraction trivial
            if m % 2 == 0 || m % 3 == 0 || m % 5 == 0 || m % 7 == 0 {
                continue;
            }
            let p = 840 * m + 1;
            if [11u64, 13, 17, 19, 23, 29, 31, 37].iter().all(|q| p % q != 0) && prime::is_prime(&Int::from(p)).expect("always known below 2^64") {
                return Fp::new(p);
            }
        }
    }
    #[inline]
    pub fn mul(&self, a: u64, b: u64) -> u64 {
        let t = a as u128 * b as u128;
        let m = (t as u64).wrapping_mul(self.ninv);
        let r = ((t + m as u128 * self.p as u128) >> 64) as u64;
        if r >= self.p { r - self.p } else { r }
    }
    #[inline]
    pub fn add(&self, a: u64, b: u64) -> u64 {
        let r = a + b;
        if r >= self.p { r - self.p } else { r }
    }
    #[inline]
    pub fn sub(&self, a: u64, b: u64) -> u64 {
        if a >= b { a - b } else { a + self.p - b }
    }
    pub fn neg(&self, a: u64) -> u64 {
        if a == 0 { 0 } else { self.p - a }
    }
    pub fn from(&self, a: u64) -> u64 {
        self.mul(a % self.p, self.r2)
    }
    pub fn int(&self, a: &Int) -> u64 {
        let (_, r) = a.div_floor(&Int::from(self.p));
        self.from(r.to_u64().unwrap_or(0))
    }
    pub fn rat(&self, a: &Rat) -> Option<u64> {
        let d = self.int(a.den());
        if d == 0 { None } else { Some(self.mul(self.int(a.num()), self.inv(d))) }
    }
    pub fn plain(&self, a: u64) -> u64 {
        self.mul(a, 1)
    }
    pub fn pow(&self, mut a: u64, mut e: u64) -> u64 {
        let mut r = self.one;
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
    /// Some l-th root for prime l in {2, 3, 5, 7}.
    fn root_prime(&self, a: u64, l: u64) -> Option<u64> {
        if a == 0 {
            return Some(0);
        }
        if self.pow(a, (self.p - 1) / l) != self.one {
            return None;
        }
        let (mut t, mut s) = (self.p - 1, 0u32);
        while t % l == 0 {
            t /= l;
            s += 1;
        }
        // x = a^alpha with l*alpha = 1 + k t, then fix up inside the l-Sylow subgroup
        let k = (1..=l).find(|k| (1 + k * (t % l)) % l == 0)?;
        let alpha = ((k as u128 * t as u128 + 1) / l as u128) as u64;
        let x = self.pow(a, alpha);
        let g = (2..200u64).map(|z| self.from(z)).find(|&z| self.pow(z, (self.p - 1) / l) != self.one)?;
        let g = self.pow(g, t);
        let mut z = self.one;
        for _ in 0..l.pow(s) {
            let y = self.mul(x, z);
            if self.pow(y, l) == a {
                return Some(y);
            }
            z = self.mul(z, g);
        }
        None
    }
    /// Some m-th root (m a product of 2, 3, 5, 7), or None. For m = 4, 8, ... both signs of
    /// the inner roots are tried.
    pub fn root(&self, a: u64, m: u32) -> Option<u64> {
        if m == 1 {
            return Some(a);
        }
        let l = [2u32, 3, 5, 7].into_iter().find(|l| m % l == 0)?;
        let z = self.unity(l)?;
        let mut r = self.root_prime(a, l as u64)?;
        for _ in 0..l {
            if let Some(y) = self.root(r, m / l) {
                return Some(y);
            }
            r = self.mul(r, z);
        }
        None
    }
    /// A primitive m-th root of unity.
    pub fn unity(&self, m: u32) -> Option<u64> {
        if (self.p - 1) % m as u64 != 0 {
            return None;
        }
        (2..500u64).map(|z| self.pow(self.from(z), (self.p - 1) / m as u64)).find(|&w| {
            [2u32, 3, 5, 7].iter().all(|l| m % l != 0 || self.pow(w, (m / l) as u64) != self.one)
        })
    }
}

/// Small deterministic generator; quality needs are modest.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn elem(&mut self, f: &Fp) -> u64 {
        1 + self.next() % (f.p - 1)
    }
}

/// n/d with |n|, d <= sqrt(m/2) and n = r d mod m (Wang's algorithm).
pub fn reconstruct(r: &Int, m: &Int) -> Option<Rat> {
    let bound = (m / &Int::from(2)).root(2);
    let (mut a, mut b) = (m.clone(), r.clone());
    let (mut s, mut t) = (Int::ZERO, Int::ONE);
    while b > bound {
        let (q, rem) = a.divrem(&b);
        (a, b) = (b, rem);
        let n = &s - &(&q * &t);
        (s, t) = (t, n);
    }
    if t.is_zero() || t.abs() > bound || !b.gcd(&t).is_one() {
        return None;
    }
    Some(Rat::new(b, t))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_and_roots() {
        let f = Fp::nth(&mut 0);
        let a = f.from(123456789);
        assert_eq!(f.plain(f.mul(a, f.inv(a))), 1);
        for m in [2, 3, 4, 5, 6, 7, 8, 12] {
            let y = f.pow(f.from(97), m as u64);
            let r = f.root(y, m).unwrap();
            assert_eq!(f.pow(r, m as u64), y);
            assert_eq!(f.pow(f.unity(m).unwrap(), m as u64), f.one);
        }
        let m = Int::from(f.p);
        let v = f.plain(f.rat(&Rat::frac(-355, 113)).unwrap());
        assert_eq!(reconstruct(&Int::from(v), &m), Some(Rat::frac(-355, 113)));
    }
}
