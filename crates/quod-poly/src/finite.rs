//! Finite fields and polynomials over them: which are irreducible, the first of a degree, and factoring. The prime field is
//! the case of degree 1, so there is one code for all.
use crate::dense::UPoly;
use quod_num::{prime, work, Int, Ring, Zp};
use std::sync::Arc;

/// GF(p^k) as polynomials below degree k modulo an irreducible one. Elements are lowest power first, without zeros at the end.
#[derive(Clone, Debug, PartialEq)]
pub struct Galois {
    p: Zp,
    m: Arc<Vec<u64>>,
}
type G = UPoly<Galois>;

impl Galois {
    /// `None` unless `p` is a prime below 2^63.
    pub fn prime(p: u64) -> Option<Galois> {
        Some(Galois { p: Zp::new(p)?, m: Arc::new(vec![0, 1]) })
    }
    /// The field with this modulus, lowest power first. `None` if it is not irreducible, or the budget ran out.
    pub fn new(p: u64, m: &[u64]) -> Option<Galois> {
        let base = Galois::prime(p)?;
        let f = base.poly(m);
        let lead = *f.coeffs().last()?.first()?;
        irreducible(&f)?.then_some(())?;
        let m = (0..f.coeffs().len()).map(|k| base.p.div(&f.coeffs()[k].first().copied().unwrap_or(0), &lead)).collect::<Option<_>>()?;
        Some(Galois { m: Arc::new(m), ..base })
    }
    /// The field with p^k elements by the first irreducible polynomial of degree k, in the order of the numbers that its
    /// coefficients write down, the highest power first: for 2 and 8 the one that AES uses.
    pub fn first(p: u64, k: usize) -> Option<Galois> {
        let base = Galois::prime(p)?;
        if k < 2 {
            return (k == 1).then_some(base);
        }
        let mut c = vec![0u64; k];
        loop {
            // The next number; without a constant term x would be a factor.
            let at = c.iter().position(|x| *x + 1 < p)?;
            c[..at].fill(0);
            c[at] += 1;
            if c[0] == 0 {
                continue;
            }
            let f = base.poly(&c.iter().copied().chain([1]).collect::<Vec<_>>());
            if irreducible(&f)? {
                return Some(Galois { m: Arc::new(c.into_iter().chain([1]).collect()), ..base });
            }
        }
    }
    fn poly(&self, c: &[u64]) -> G {
        UPoly::new(self.clone(), c.iter().map(|x| self.element(&[*x])).collect())
    }
    pub fn characteristic(&self) -> u64 {
        self.p.modulus()
    }
    pub fn degree(&self) -> usize {
        self.m.len() - 1
    }
    pub fn modulus(&self) -> &[u64] {
        &self.m
    }
    pub fn size(&self) -> Int {
        Int::from(self.characteristic()).pow(self.degree() as u64)
    }
    /// The element with these coefficients, of any length and size.
    pub fn element(&self, c: &[u64]) -> Vec<u64> {
        let (p, k) = (self.characteristic(), self.degree());
        let mut c: Vec<u64> = c.iter().map(|x| x % p).collect();
        for i in (k..c.len()).rev() {
            let t = std::mem::take(&mut c[i]);
            if t != 0 {
                for j in 0..k {
                    c[i - k + j] = self.p.sub(&c[i - k + j], &self.p.mul(&t, &self.m[j]));
                }
            }
        }
        while c.last() == Some(&0) {
            c.pop();
        }
        c
    }
    /// Element number `n` in the order of the numbers that the coefficients write down, `n` below the size.
    pub fn nth(&self, mut n: u64) -> Vec<u64> {
        let p = self.characteristic();
        let mut c = vec![];
        while n > 0 {
            c.push(n % p);
            n /= p;
        }
        self.element(&c)
    }
    pub fn pow(&self, a: &[u64], e: &Int) -> Vec<u64> {
        let mut r = self.one();
        for i in (0..e.bits()).rev() {
            r = self.mul(&r, &r);
            if e.bit(i) {
                r = self.mul(&r, &a.to_vec());
            }
        }
        r
    }
    /// The smallest n > 0 with a^n = 1. `None` for 0, and where p^k - 1 could not be factored.
    pub fn order(&self, a: &Vec<u64>) -> Option<Int> {
        if a.is_empty() {
            return None;
        }
        let mut n = &self.size() - &Int::ONE;
        let (f, whole) = prime::factor(&n);
        whole.then_some(())?;
        for (q, _) in f {
            loop {
                let (m, r) = n.divrem(&q);
                if !r.is_zero() || self.pow(a, &m) != self.one() {
                    break;
                }
                n = m;
            }
        }
        (!work::stopped()).then_some(n)
    }
}
impl Ring for Galois {
    type C = Vec<u64>;
    type Acc = Vec<u64>;
    fn zero(&self) -> Vec<u64> {
        vec![]
    }
    fn one(&self) -> Vec<u64> {
        vec![1]
    }
    fn from_int(&self, n: &Int) -> Vec<u64> {
        self.element(&[self.p.from_int(n)])
    }
    fn is_zero(&self, a: &Vec<u64>) -> bool {
        a.is_empty()
    }
    fn neg(&self, a: &Vec<u64>) -> Vec<u64> {
        a.iter().map(|x| self.p.neg(x)).collect()
    }
    fn add(&self, a: &Vec<u64>, b: &Vec<u64>) -> Vec<u64> {
        let at = |v: &[u64], k: usize| v.get(k).copied().unwrap_or(0);
        let mut c: Vec<u64> = (0..a.len().max(b.len())).map(|k| self.p.add(&at(a, k), &at(b, k))).collect();
        while c.last() == Some(&0) {
            c.pop();
        }
        c
    }
    fn mul(&self, a: &Vec<u64>, b: &Vec<u64>) -> Vec<u64> {
        if a.is_empty() || b.is_empty() || !work::spend((2 * a.len() * b.len()) as u64) {
            return vec![];
        }
        let mut c = vec![0; a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                c[i + j] = self.p.add(&c[i + j], &self.p.mul(x, y));
            }
        }
        self.element(&c)
    }
    fn div(&self, a: &Vec<u64>, b: &Vec<u64>) -> Option<Vec<u64>> {
        if b.is_empty() {
            return None;
        }
        // b^(q-2) is 1/b
        Some(self.mul(a, &if b.len() == 1 { vec![self.p.div(&1, &b[0])?] } else { self.pow(b, &(&self.size() - &Int::from(2))) }))
    }
    fn mul_add(&self, acc: &mut Vec<u64>, a: &Vec<u64>, b: &Vec<u64>) {
        *acc = self.add(acc, &self.mul(a, b));
    }
    fn finish(&self, acc: Vec<u64>) -> Vec<u64> {
        acc
    }
}

fn one(r: &Galois) -> G {
    UPoly::new(r.clone(), vec![vec![1]])
}
fn letter(r: &Galois) -> G {
    UPoly::new(r.clone(), vec![vec![], vec![1]])
}
fn minus(a: &G, b: &G) -> G {
    a.add(&UPoly::new(b.ring.clone(), b.coeffs().iter().map(|c| b.ring.neg(c)).collect()))
}
fn quotient(a: &G, b: &G) -> Option<G> {
    a.divrem(b).map(|x| x.0)
}
fn powmod(a: &G, e: &Int, f: &G) -> Option<G> {
    let mut r = one(&f.ring).divrem(f)?.1;
    for i in (0..e.bits()).rev() {
        r = r.mul(&r)?.divrem(f)?.1;
        if e.bit(i) {
            r = r.mul(a)?.divrem(f)?.1;
        }
    }
    Some(r)
}
fn degree(f: &G) -> usize {
    f.degree().unwrap_or(0)
}
/// Is there no way to write it as a product? A factor of degree d divides x^(q^d) - x. `None`: the budget ran out.
pub fn irreducible(f: &G) -> Option<bool> {
    let (n, x) = (degree(f), letter(&f.ring));
    if n == 0 {
        return Some(false);
    }
    let mut h = x.divrem(f)?.1;
    for _ in 0..n / 2 {
        h = powmod(&h, &f.ring.size(), f)?;
        if degree(&f.gcd(&minus(&h, &x))?) > 0 {
            return Some(false);
        }
    }
    Some(true)
}
/// The leading coefficient and the irreducible factors with leading coefficient 1, each with how often it occurs, the small
/// ones first. `None` for 0, or if the budget ran out.
pub fn factor(f: &G) -> Option<(Vec<u64>, Vec<(G, usize)>)> {
    let lead = f.coeffs().last()?.clone();
    let mut out = vec![];
    for (g, n) in squarefree(&f.gcd(&UPoly::new(f.ring.clone(), vec![]))?)? {
        let mut v = vec![];
        by_degree(g, &mut v)?;
        out.extend(v.into_iter().map(|g| (g, n)));
    }
    let key = |g: &G| (degree(g), g.coeffs().iter().rev().map(|c| (c.len(), c.iter().rev().copied().collect::<Vec<_>>())).collect::<Vec<_>>());
    out.sort_by_cached_key(|g| key(&g.0));
    Some((lead, out))
}
fn squarefree(f: &G) -> Option<Vec<(G, usize)>> {
    let (r, mut out) = (&f.ring, vec![]);
    if degree(f) == 0 {
        return Some(out);
    }
    let slope = UPoly::new(r.clone(), f.coeffs().iter().enumerate().skip(1).map(|(k, c)| r.mul(c, &r.from_int(&Int::from(k as u64)))).collect());
    let mut c = f.gcd(&slope)?;
    let mut w = quotient(f, &c)?;
    let mut i = 1;
    while degree(&w) > 0 {
        let y = w.gcd(&c)?;
        let z = quotient(&w, &y)?;
        if degree(&z) > 0 {
            out.push((z, i));
        }
        (c, w, i) = (quotient(&c, &y)?, y, i + 1);
    }
    if degree(&c) > 0 {
        // Its derivative is 0, so it is the p-th power of a polynomial, and a^(q/p) is the p-th root of a coefficient.
        let p = usize::try_from(r.characteristic()).ok()?;
        let e = r.size().divrem(&Int::from(p as u64)).0;
        let root = UPoly::new(r.clone(), c.coeffs().iter().step_by(p).map(|a| r.pow(a, &e)).collect());
        out.extend(squarefree(&root)?.into_iter().map(|(g, n)| (g, n * p)));
    }
    Some(out)
}
fn by_degree(mut f: G, out: &mut Vec<G>) -> Option<()> {
    let (x, q, mut d) = (letter(&f.ring), f.ring.size(), 1);
    let mut h = x.divrem(&f)?.1;
    while degree(&f) >= 2 * d {
        h = powmod(&h, &q, &f)?;
        let g = f.gcd(&minus(&h, &x))?;
        if degree(&g) > 0 {
            f = quotient(&f, &g)?;
            h = h.divrem(&f)?.1;
            split(g, d, &mut 0x9E37_79B9_7F4A_7C15, out)?;
        }
        d += 1;
    }
    if degree(&f) > 0 {
        out.push(f);
    }
    Some(())
}
/// Takes a product of different irreducible polynomials of degree d apart, by the way of Cantor and Zassenhaus.
fn split(g: G, d: usize, seed: &mut u64, out: &mut Vec<G>) -> Option<()> {
    let (r, n) = (g.ring.clone(), degree(&g));
    if n == d {
        out.push(g);
        return Some(());
    }
    let mut next = || {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    };
    loop {
        let a = UPoly::new(r.clone(), (0..n).map(|_| r.element(&(0..r.degree()).map(|_| next()).collect::<Vec<_>>())).collect());
        let t = if r.characteristic() == 2 {
            // Squares are of no use here; the sum of a, a^2, a^4 ... is 0 or 1 modulo each factor.
            let (mut s, mut b) = (a.clone(), a);
            for _ in 1..r.degree() * d {
                b = b.mul(&b)?.divrem(&g)?.1;
                s = s.add(&b);
            }
            s
        } else {
            minus(&powmod(&a, &(&r.size().pow(d as u64) - &Int::ONE).shr(1), &g)?, &one(&r))
        };
        let h = g.gcd(&t)?;
        if degree(&h) > 0 && degree(&h) < n {
            let rest = quotient(&g, &h)?;
            split(h, d, seed, out)?;
            return split(rest, d, seed, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn all(r: &Galois) -> Vec<Vec<u64>> {
        (0..r.size().to_u64().unwrap()).map(|n| r.nth(n)).collect()
    }
    #[test]
    fn small_fields_keep_the_rules() {
        for (p, k) in [(2, 1), (2, 2), (2, 3), (2, 4), (3, 1), (3, 2), (5, 2), (7, 1)] {
            let r = Galois::first(p, k).unwrap();
            let v = all(&r);
            assert_eq!(v.len(), p.pow(k as u32) as usize);
            for a in &v {
                assert_eq!(r.add(a, &r.neg(a)), r.zero());
                if !a.is_empty() {
                    assert_eq!(r.mul(a, &r.div(&r.one(), a).unwrap()), r.one());
                    // Lagrange: the order divides the number of elements that are not 0.
                    assert!((&r.size() - &Int::ONE).divrem(&r.order(a).unwrap()).1.is_zero());
                }
                for b in &v {
                    assert_eq!(r.mul(a, b), r.mul(b, a));
                    assert!(a.is_empty() || b.is_empty() || !r.mul(a, b).is_empty());
                    for c in v.iter().take(5) {
                        assert_eq!(r.mul(a, &r.add(b, c)), r.add(&r.mul(a, b), &r.mul(a, c)));
                        assert_eq!(r.mul(a, &r.mul(b, c)), r.mul(&r.mul(a, b), c));
                    }
                }
            }
        }
    }
    #[test]
    fn known_moduli() {
        // FIPS 197, section 4.2: AES uses x^8 + x^4 + x^3 + x + 1, and {57} . {83} = {c1}
        let aes = Galois::first(2, 8).unwrap();
        assert_eq!(aes.modulus(), [1, 1, 0, 1, 1, 0, 0, 0, 1]);
        assert_eq!(aes.mul(&aes.nth(0x57), &aes.nth(0x83)), aes.nth(0xc1));
        assert!(Galois::new(5, &[1, 0, 0, 0, 1]).is_none() && Galois::prime(9).is_none() && Galois::first(3, 0).is_none());
        assert_eq!(Galois::new(3, &[2, 0, 2]).unwrap().modulus(), [1, 0, 1]);
    }
    #[test]
    fn factors_are_irreducible_and_make_the_whole() {
        for (p, k, top) in [(2, 1, 6), (3, 1, 4), (2, 2, 3), (5, 1, 3), (3, 2, 2)] {
            let r = Galois::first(p, k).unwrap();
            let v = all(&r);
            let q = v.len();
            let mut whole = vec![0; top + 1];
            for n in 0..q.pow(top as u32 + 1) {
                let f = UPoly::new(r.clone(), (0..=top).map(|j| v[n / q.pow(j as u32) % q].clone()).collect());
                let Some(d) = f.degree() else { continue };
                let (lead, v) = factor(&f).unwrap();
                let mut g = UPoly::new(r.clone(), vec![lead]);
                for (h, e) in &v {
                    assert!(irreducible(h).unwrap());
                    (0..*e).for_each(|_| g = g.mul(h).unwrap());
                }
                assert_eq!(f, g);
                assert_eq!(irreducible(&f), Some(v.len() == 1 && v[0].1 == 1));
                whole[d] += (v.len() == 1 && v[0].1 == 1) as usize;
            }
            // Gauss: q^n is the sum of d N(d) over the divisors d of n, for the N(d) with leading coefficient 1.
            for n in 1..=top {
                let sum: usize = (1..=n).filter(|d| n % d == 0).map(|d| d * whole[d] / (q - 1)).sum();
                assert_eq!(sum, q.pow(n as u32), "p {p} k {k} n {n}");
            }
        }
    }
}
