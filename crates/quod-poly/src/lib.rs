//! Exact polynomial algebra over the rationals: arithmetic, GCD, factorization, Gröbner bases.
#![forbid(unsafe_code)]
mod factor;
pub mod groebner;
pub mod modp;
pub mod whole;
pub mod convert;
pub mod dense;
pub mod finite;
pub mod linear;
pub mod sparse;
pub use factor::{factor, factor_full, factor_whole, squarefree};
pub use groebner::{groebner, Basis, Order};

use quod_num::{work, Int, Integers, Rat, Ring, SmallInts};
use sparse::{Key, Layout, Sparse};
use std::collections::BTreeMap;

/// Exponents of variables 0, 1, 2, ... with trailing zeros removed, so polynomials in
/// different numbers of variables mix freely. The derived order is lexicographic.
pub type Mono = Vec<u32>;

/// Sparse multivariate polynomial with rational coefficients.
#[derive(Clone, PartialEq, Eq, Debug, Default, Hash)]
pub struct Poly {
    t: BTreeMap<Mono, Rat>,
}
pub fn mono_mul(a: &Mono, b: &Mono) -> Mono {
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut r = a.clone();
    for (x, y) in r.iter_mut().zip(b) {
        *x += y;
    }
    r
}
pub fn mono_div(a: &Mono, b: &Mono) -> Option<Mono> {
    if b.len() > a.len() {
        return None;
    }
    let mut r = a.clone();
    for (x, y) in r.iter_mut().zip(b) {
        *x = x.checked_sub(*y)?;
    }
    trim(&mut r);
    Some(r)
}
fn trim(m: &mut Mono) {
    while m.last() == Some(&0) {
        m.pop();
    }
}
/// What one product of a term of `a` and one of `b`, and adding it, costs at most.
fn pair(a: &Poly, b: &Poly) -> u64 {
    let words = |p: &Poly, f: fn(&Rat) -> &Int| p.terms().map(|(_, c)| f(c).bits()).max().unwrap_or(0) as u64 / 64;
    let (n, m, d, e) = (words(a, Rat::num), words(b, Rat::num), words(a, Rat::den), words(b, Rat::den));
    // Lowest terms cost a gcd, quadratic in the size, when there is a denominator.
    32 + n * m + d * e + if d + e > 0 { 40 * (n + m + d + e).pow(2) } else { 0 }
}
impl Poly {
    pub fn zero() -> Poly {
        Poly::default()
    }
    pub fn one() -> Poly {
        Poly::constant(Rat::one())
    }
    pub fn constant(c: Rat) -> Poly {
        Poly::term(vec![], c)
    }
    pub fn term(mut m: Mono, c: Rat) -> Poly {
        trim(&mut m);
        let mut t = BTreeMap::new();
        if !c.is_zero() {
            t.insert(m, c);
        }
        Poly { t }
    }
    pub fn var(i: usize) -> Poly {
        Poly::var_pow(i, 1)
    }
    pub fn var_pow(i: usize, e: u32) -> Poly {
        let mut m = vec![0; i + 1];
        m[i] = e;
        Poly::term(m, Rat::one())
    }
    pub fn terms(&self) -> impl DoubleEndedIterator<Item = (&Mono, &Rat)> {
        self.t.iter()
    }
    pub fn len(&self) -> usize {
        self.t.len()
    }
    pub fn is_empty(&self) -> bool {
        self.t.is_empty()
    }
    pub fn is_zero(&self) -> bool {
        self.t.is_empty()
    }
    pub fn as_constant(&self) -> Option<Rat> {
        match self.t.len() {
            0 => Some(Rat::zero()),
            1 => self.t.get(&vec![]).cloned(),
            _ => None,
        }
    }
    pub fn is_one(&self) -> bool {
        self.as_constant().is_some_and(|c| c.is_one())
    }
    /// Leading term in lexicographic order.
    pub fn lead(&self) -> Option<(&Mono, &Rat)> {
        self.t.iter().next_back()
    }
    pub fn nvars(&self) -> usize {
        self.t.keys().map(|m| m.len()).max().unwrap_or(0)
    }
    pub fn degree(&self, v: usize) -> u32 {
        self.t.keys().map(|m| *m.get(v).unwrap_or(&0)).max().unwrap_or(0)
    }
    pub fn has_var(&self, v: usize) -> bool {
        self.degree(v) > 0
    }
    fn add_term(&mut self, m: Mono, c: Rat) {
        use std::collections::btree_map::Entry;
        match self.t.entry(m) {
            Entry::Vacant(e) => {
                if !c.is_zero() {
                    e.insert(c);
                }
            }
            Entry::Occupied(mut e) => {
                let s = e.get() + &c;
                if s.is_zero() {
                    e.remove();
                } else {
                    e.insert(s);
                }
            }
        }
    }
    /// `add` that uses the larger one again, for sums of many.
    pub fn plus(self, o: Poly) -> Poly {
        let (mut r, small) = if self.len() >= o.len() { (self, o) } else { (o, self) };
        for (m, c) in small.t {
            r.add_term(m, c);
        }
        r
    }
    pub fn add(&self, o: &Poly) -> Poly {
        let (big, small) = if self.len() >= o.len() { (self, o) } else { (o, self) };
        let mut r = big.clone();
        for (m, c) in &small.t {
            r.add_term(m.clone(), c.clone());
        }
        r
    }
    pub fn neg(&self) -> Poly {
        self.scale(&Rat::from(-1))
    }
    pub fn sub(&self, o: &Poly) -> Poly {
        let mut r = self.clone();
        for (m, c) in &o.t {
            r.add_term(m.clone(), -c);
        }
        r
    }
    pub fn scale(&self, k: &Rat) -> Poly {
        if k.is_zero() {
            return Poly::zero();
        }
        Poly { t: self.t.iter().map(|(m, c)| (m.clone(), c * k)).collect() }
    }
    pub fn mul_term(&self, m: &Mono, k: &Rat) -> Poly {
        Poly { t: self.t.iter().map(|(n, c)| (mono_mul(n, m), c * k)).collect() }
    }
    pub fn mul(&self, o: &Poly) -> Poly {
        self.product(o, false).expect("nothing stops it")
    }
    /// The product, or `None` when the budget is gone. Use the `try_` functions wherever a person decides how large the
    /// polynomials are: the others cannot be interrupted.
    pub fn try_mul(&self, o: &Poly) -> Option<Poly> {
        self.product(o, true)
    }
    fn product(&self, o: &Poly, stop: bool) -> Option<Poly> {
        if let Some(c) = o.as_constant() {
            return Some(self.scale(&c));
        }
        if let Some(c) = self.as_constant() {
            return Some(o.scale(&c));
        }
        if self.len().min(o.len()) > 3 && self.len() * o.len() > 100 {
            if let Some(r) = self.packed(o, stop) {
                return r;
            }
        }
        let one = pair(self, o);
        let mut r = Poly::zero();
        for (m, c) in &self.t {
            for (n, d) in &o.t {
                if !work::spend(one) && stop {
                    return None;
                }
                r.add_term(mono_mul(m, n), c * d);
            }
        }
        Some(r)
    }
    /// The product with packed monomials and whole coefficients. The outer `None`: the monomials do not fit into 128 bits.
    fn packed(&self, o: &Poly, stop: bool) -> Option<Option<Poly>> {
        type Whole = Vec<(Mono, Int)>;
        fn go<K: Key, R: Ring<C = Int>>(ring: R, l: Layout, a: Whole, b: Whole, c: &Rat) -> Option<Poly> {
            let r = Sparse::<K, R>::new(ring.clone(), l, a).mul(&Sparse::new(ring, l, b))?;
            let term = |(k, x): &(K, Int)| {
                let mut m = l.unpack(*k);
                trim(&mut m);
                (m, if c.is_one() { x.clone().into() } else { &Rat::from(x.clone()) * c })
            };
            Some(Poly { t: r.terms().iter().map(term).collect() })
        }
        let total = |p: &Poly| p.t.keys().map(|m| m.iter().map(|x| *x as u64).sum::<u64>()).max().unwrap_or(0);
        let (n, d) = (self.nvars().max(o.nvars()), u32::try_from(total(self) + total(o)).ok()?);
        let (ca, cb) = (self.content(), o.content());
        let whole = |p: &Poly, c: &Rat| -> Whole { p.t.iter().map(|(m, k)| (m.clone(), if c.is_one() { k.num().clone() } else { (k / c).num().clone() })).collect() };
        let (a, b, c) = (whole(self, &ca), whole(o, &cb), &ca * &cb);
        let bits = |v: &Whole| v.iter().map(|t| SmallInts.bits(&t.1)).max().unwrap_or(0);
        let small = SmallInts.fits(a.len().min(b.len()), bits(&a), bits(&b));
        let r = match (Layout::new::<u64>(n, d), small) {
            (Some(l), true) => go::<u64, _>(SmallInts, l, a, b, &c),
            (Some(l), false) => go::<u64, _>(Integers, l, a, b, &c),
            (None, true) => go::<u128, _>(SmallInts, Layout::new::<u128>(n, d)?, a, b, &c),
            (None, false) => go::<u128, _>(Integers, Layout::new::<u128>(n, d)?, a, b, &c),
        };
        // Whoever cannot be stopped goes the slow way, which does not ask.
        if r.is_none() && !stop { None } else { Some(r) }
    }
    pub fn pow(&self, mut e: u32) -> Poly {
        let (mut b, mut r) = (self.clone(), Poly::one());
        while e > 0 {
            if e & 1 == 1 {
                r = r.mul(&b);
            }
            e >>= 1;
            if e > 0 {
                b = b.mul(&b);
            }
        }
        r
    }
    /// Coefficients as polynomials in the other variables, lowest degree first.
    pub fn coeffs(&self, v: usize) -> Vec<Poly> {
        let mut out = vec![Poly::zero(); self.degree(v) as usize + 1];
        for (m, c) in &self.t {
            let mut n = m.clone();
            let e = if v < n.len() { std::mem::replace(&mut n[v], 0) } else { 0 };
            trim(&mut n);
            out[e as usize].t.insert(n, c.clone());
        }
        out
    }
    pub fn from_coeffs(cs: &[Poly], v: usize) -> Poly {
        let mut r = Poly::zero();
        for (i, c) in cs.iter().enumerate() {
            r = r.add(&c.mul(&Poly::var_pow(v, i as u32)));
        }
        r
    }
    pub fn lc(&self, v: usize) -> Poly {
        self.coeffs(v).pop().unwrap()
    }
    pub fn derivative(&self, v: usize) -> Poly {
        let mut r = Poly::zero();
        for (m, c) in &self.t {
            let e = *m.get(v).unwrap_or(&0);
            if e > 0 {
                let mut n = m.clone();
                n[v] -= 1;
                trim(&mut n);
                r.add_term(n, c * &Rat::from(e as i64));
            }
        }
        r
    }
    /// Replace variable `v` by a polynomial.
    pub fn subst(&self, v: usize, q: &Poly) -> Poly {
        self.coeffs(v).iter().rev().fold(Poly::zero(), |acc, c| acc.mul(q).add(c))
    }
    /// Exact quotient, or None if `o` does not divide `self`.
    pub fn div_exact(&self, o: &Poly) -> Option<Poly> {
        self.quotient(o, false)
    }
    /// `div_exact`; also `None` when the budget is gone.
    pub fn try_div(&self, o: &Poly) -> Option<Poly> {
        self.quotient(o, true)
    }
    fn quotient(&self, o: &Poly, stop: bool) -> Option<Poly> {
        if let Some(c) = o.as_constant() {
            return if c.is_zero() { None } else { Some(self.scale(&c.recip())) };
        }
        let (lm, lc) = o.lead()?;
        let one = pair(self, o);
        let (mut r, mut q) = (self.clone(), Poly::zero());
        while let Some((m, c)) = r.lead() {
            let (m, c) = (mono_div(m, lm)?, c / lc);
            for (n, d) in &o.t {
                if !work::spend(one) && stop {
                    return None;
                }
                r.add_term(mono_mul(n, &m), -(d * &c));
            }
            q.t.insert(m, c);
        }
        Some(q)
    }
    /// Positive rational c such that self/c has coprime integer coefficients.
    pub fn content(&self) -> Rat {
        let (mut g, mut l) = (Int::ZERO, Int::ONE);
        for c in self.t.values() {
            g = g.gcd(c.num());
            l = l.lcm(c.den());
        }
        if g.is_zero() { Rat::one() } else { Rat::new(g, l) }
    }
    /// Integer-primitive associate with a positive leading coefficient, and the unit removed.
    pub fn primitive(&self) -> (Rat, Poly) {
        let mut c = self.content();
        if self.lead().is_some_and(|(_, k)| k.is_neg()) {
            c = -c;
        }
        (c.clone(), self.scale(&c.recip()))
    }
    /// Greatest monomial dividing every term.
    pub fn monomial_content(&self) -> Mono {
        let mut it = self.t.keys();
        let Some(mut g) = it.next().cloned() else { return vec![] };
        for m in it {
            g.truncate(m.len());
            for (x, y) in g.iter_mut().zip(m) {
                *x = (*x).min(*y);
            }
        }
        trim(&mut g);
        g
    }
    /// The second of `primitive`, or `None` when the budget is gone.
    fn try_primitive(&self) -> Option<Poly> {
        let (mut g, mut l) = (Int::ZERO, Int::ONE);
        for c in self.t.values() {
            g = g.try_gcd(c.num())?;
            l = (&l / &l.try_gcd(c.den())?).try_mul(c.den())?;
        }
        let Some((_, lead)) = self.lead() else { return Some(Poly::zero()) };
        let c = Rat::try_new(if lead.is_neg() { -l } else { l }, g)?;
        let t = self.t.iter().map(|(m, k)| Some((m.clone(), k.try_mul(&c)?)));
        Some(Poly { t: t.collect::<Option<_>>()? })
    }
    fn content_in(&self, v: usize) -> Option<Poly> {
        let mut g = Poly::zero();
        for c in self.coeffs(v).iter().rev() {
            g = g.try_gcd(c)?;
            if g.is_one() {
                break;
            }
        }
        Some(g)
    }
    /// Pseudo-remainder with respect to variable `v`.
    fn prem(&self, o: &Poly, v: usize) -> Option<Poly> {
        let d = o.degree(v);
        let lc = o.lc(v);
        let mut r = self.clone();
        while !r.is_zero() && r.degree(v) >= d {
            let k = r.degree(v) - d;
            let rl = r.lc(v);
            r = r.try_mul(&lc)?.sub(&o.try_mul(&rl)?.try_mul(&Poly::var_pow(v, k))?);
        }
        Some(r)
    }
    /// Greatest common divisor, integer-primitive with positive leading coefficient. When the budget runs out it is 1,
    /// which is a common divisor too.
    pub fn gcd(&self, o: &Poly) -> Poly {
        self.try_gcd(o).unwrap_or_else(Poly::one)
    }
    /// `gcd`, or `None` when the budget is gone.
    pub fn try_gcd(&self, o: &Poly) -> Option<Poly> {
        if !work::spend(8 * (self.len() + o.len()) as u64) {
            return None;
        }
        if self.is_zero() {
            return o.try_primitive();
        }
        if o.is_zero() || self == o {
            return self.try_primitive();
        }
        if self.as_constant().is_some() || o.as_constant().is_some() {
            return Some(Poly::one());
        }
        let n = self.nvars().max(o.nvars());
        // A variable in only one operand cannot occur in the gcd.
        for v in 0..n {
            match (self.has_var(v), o.has_var(v)) {
                (true, false) => return self.content_in(v)?.try_gcd(o),
                (false, true) => return self.try_gcd(&o.content_in(v)?),
                _ => {}
            }
        }
        let mut vars = (0..n).filter(|&v| self.has_var(v));
        if let (Some(v), None) = (vars.next(), vars.next()) {
            let (a, b) = (self.whole(v)?, o.whole(v)?);
            return whole::gcd(&a, &b).map(|g| Poly::of_whole(&g, v));
        }
        let v = (0..n).filter(|&v| self.has_var(v)).min_by_key(|&v| self.degree(v).min(o.degree(v))).unwrap();
        let (ca, cb) = (self.content_in(v)?, o.content_in(v)?);
        let mut a = self.try_div(&ca)?.try_primitive()?;
        let mut b = o.try_div(&cb)?.try_primitive()?;
        let c = ca.try_gcd(&cb)?;
        // A modular image usually shows immediately that the primitive parts are coprime.
        if modp::coprime_image(&a, &b, v) {
            return Some(c);
        }
        if let Some(g) = a.guess_gcd(&b) {
            return g.try_mul(&c)?.try_primitive();
        }
        if a.degree(v) < b.degree(v) {
            std::mem::swap(&mut a, &mut b);
        }
        while !b.is_zero() {
            if b.degree(v) == 0 {
                return Some(c);
            }
            let r = a.prem(&b, v)?;
            a = b;
            b = if r.is_zero() { r } else { r.try_div(&r.content_in(v)?)?.try_primitive()? };
        }
        a.try_mul(&c)?.try_primitive()
    }
    /// The value at `x` for the variable `v`. Whole coefficients stay whole.
    fn at(&self, v: usize, x: &Int) -> Option<Poly> {
        let mut powers = vec![Int::ONE];
        let mut r = Poly::zero();
        for (m, c) in &self.t {
            let e = m.get(v).copied().unwrap_or(0) as usize;
            while powers.len() <= e {
                powers.push(powers.last()?.try_mul(x)?);
            }
            let mut n = m.clone();
            if e > 0 {
                n[v] = 0;
                trim(&mut n);
            }
            r.add_term(n, Rat::from(c.num().try_mul(&powers[e])?));
        }
        Some(r)
    }
    /// The greatest common divisor of polynomials with whole coefficients, from that of their values at a large number
    /// (Char, Geddes and Gonnet 1989). The number is so large that a candidate dividing both is the greatest one. `None`: no
    /// luck, or the numbers would get too long.
    fn guess_gcd(&self, o: &Poly) -> Option<Poly> {
        let gcd = |a: &Int, b: &Int| a.try_gcd(b);
        let (a, b) = (self.content(), o.content());
        let c = gcd(a.num(), b.num())?;
        let (a, b) = (self.scale(&a.recip()), o.scale(&b.recip()));
        let Some(v) = (0..a.nvars().max(b.nvars())).rev().find(|v| a.has_var(*v) || b.has_var(*v)) else { return Some(Poly::constant(c.into())) };
        let height = |p: &Poly| p.t.values().map(|c| c.num().abs()).max().unwrap_or(Int::ONE);
        let mut x = height(&a).min(height(&b)).shl(1) + Int::from(29);
        let d = a.degree(v).max(b.degree(v)) as usize;
        for _ in 0..4 {
            if x.bits() * (d + 1) > 30_000 {
                return None;
            }
            let h = a.at(v, &x)?.guess_gcd(&b.at(v, &x)?)?;
            let g = h.unfold(v, &x, d)?;
            let g = g.try_primitive()?;
            if a.try_div(&g).is_some() && b.try_div(&g).is_some() {
                return Some(g.scale(&c.into()));
            }
            x = &(&x * &Int::from(73794)) / &Int::from(27011);
        }
        None
    }
    /// The polynomial in `v` whose value at `v = x` is this one: the digits of its whole coefficients in base `x`, from -x/2
    /// to x/2, are the coefficients. `None` if its degree is above `d`.
    fn unfold(mut self, v: usize, x: &Int, d: usize) -> Option<Poly> {
        let (half, mut g, mut k) = (x.shr(1), Poly::zero(), 0);
        while !self.is_zero() {
            let mut up = Poly::zero();
            for (m, c) in &self.t {
                let (mut q, mut r) = c.num().div_floor(x);
                if r > half {
                    (q, r) = (q + Int::ONE, r - x);
                }
                let mut n = m.clone();
                n.resize(n.len().max(v + 1), 0);
                n[v] = k;
                trim(&mut n);
                g.add_term(n, r.into());
                up.add_term(m.clone(), q.into());
            }
            if !work::spend(16 * self.len() as u64) || k as usize > d {
                return None;
            }
            (self, k) = (up, k + 1);
        }
        Some(g)
    }
    /// Dense univariate coefficients, if only variable `v` occurs.
    pub fn univariate(&self, v: usize) -> Option<Vec<Rat>> {
        self.coeffs(v).iter().map(|c| c.as_constant()).collect()
    }
    pub fn from_univariate(cs: &[Rat], v: usize) -> Poly {
        let mut r = Poly::zero();
        for (i, c) in cs.iter().enumerate() {
            let mut m = vec![0; v + 1];
            m[v] = i as u32;
            trim(&mut m);
            r.add_term(m, c.clone());
        }
        r
    }
    /// The primitive whole coefficients of a polynomial in `v` alone.
    fn whole(&self, v: usize) -> Option<whole::Z> {
        let mut r = vec![Int::ZERO; self.degree(v) as usize + 1];
        for (m, c) in self.try_primitive()?.t {
            r[m.get(v).copied().unwrap_or(0) as usize] = c.num().clone();
        }
        Some(r)
    }
    fn of_whole(a: &[Int], v: usize) -> Poly {
        let term = |(i, c): (usize, &Int)| {
            let mut m = vec![0; if i > 0 { v + 1 } else { 0 }];
            m.last_mut().into_iter().for_each(|e| *e = i as u32);
            (m, c.clone().into())
        };
        Poly { t: a.iter().enumerate().filter(|x| !x.1.is_zero()).map(term).collect() }
    }
    /// Univariate division with remainder over the rationals (variable `v` only).
    pub fn divrem_uni(&self, o: &Poly, v: usize) -> (Poly, Poly) {
        let d = o.degree(v);
        let lc = o.lc(v).as_constant().expect("univariate divisor");
        let (mut q, mut r) = (Poly::zero(), self.clone());
        while !r.is_zero() && r.degree(v) >= d {
            let k = r.degree(v) - d;
            let t = r.lc(v).scale(&lc.recip()).mul(&Poly::var_pow(v, k));
            r = r.sub(&o.mul(&t));
            q = q.add(&t);
            if d == 0 {
                break;
            }
        }
        (q, r)
    }
    /// Univariate (s, t) with s*self + t*o = 1 for coprime inputs.
    pub fn bezout_uni(&self, o: &Poly, v: usize) -> Option<(Poly, Poly)> {
        let (mut r0, mut r1) = (self.clone(), o.clone());
        let (mut s0, mut s1, mut t0, mut t1) = (Poly::one(), Poly::zero(), Poly::zero(), Poly::one());
        while !r1.is_zero() {
            let (q, r) = r0.divrem_uni(&r1, v);
            (r0, r1) = (r1, r);
            let s = s0.sub(&q.mul(&s1));
            (s0, s1) = (s1, s);
            let t = t0.sub(&q.mul(&t1));
            (t0, t1) = (t1, t);
        }
        let k = r0.as_constant()?.recip();
        Some((s0.scale(&k), t0.scale(&k)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn x() -> Poly {
        Poly::var(0)
    }
    fn y() -> Poly {
        Poly::var(1)
    }
    fn k(n: i64) -> Poly {
        Poly::constant(Rat::from(n))
    }
    fn check(f: &Poly, expect: usize) {
        let (c, fs) = factor(f);
        let back = fs.iter().fold(Poly::constant(c), |a, (p, e)| a.mul(&p.pow(*e)));
        assert_eq!(&back, f);
        assert_eq!(fs.len(), expect, "{fs:?}");
    }
    #[test]
    fn gcd_multivariate() {
        let g = x().mul(&y()).add(&k(3));
        let a = g.mul(&x().sub(&y())).mul(&g);
        let b = g.mul(&x().add(&y().pow(2)));
        assert_eq!(a.gcd(&b), g);
        assert_eq!(work::limited(100, || a.try_gcd(&b)).0, None);
        assert!(work::limited(100, || a.gcd(&b)).0.is_one());
        assert_eq!((a.try_mul(&b), a.try_div(&g)), (Some(a.mul(&b)), a.div_exact(&g)));
        assert!(x().add(&k(1)).gcd(&y()).is_one());
    }
    #[test]
    fn factoring() {
        check(&x().pow(2).sub(&k(1)), 2);
        check(&x().pow(12).sub(&k(1)), 6);
        check(&x().pow(4).add(&k(1)), 1); // splits modulo every prime, irreducible over Z
        check(&x().pow(4).add(&k(4)), 2);
        check(&x().pow(5).sub(&x()).sub(&k(1)), 1);
        check(&x().scale(&Rat::from(6)).add(&k(3)).mul(&x().scale(&Rat::from(2)).sub(&k(5))).pow(3), 2);
        check(&x().pow(105).sub(&k(1)), 8);
        // Swinnerton-Dyer: minimal polynomial of sqrt2 + sqrt3 + sqrt5
        let sd = [576, 0, -960, 0, 352, 0, -40, 0, 1].map(Rat::from);
        check(&Poly::from_univariate(&sd, 0), 1);
    }
    #[test]
    fn factoring_multivariate() {
        check(&x().pow(2).sub(&y().pow(2)), 2);
        check(&x().pow(3).add(&y().pow(3)), 2);
        let z = Poly::var(2);
        let f = x().add(&y()).add(&z).mul(&x().mul(&y()).sub(&z)).mul(&x().add(&k(2))).mul(&y());
        check(&f, 4);
        check(&x().pow(2).add(&y().pow(2)).add(&k(1)), 1);
    }
    #[test]
    fn groebner_basis() {
        // x^2+y^2=25, x+y=7 -> y in {3,4}
        let g = groebner(&[x().pow(2).add(&y().pow(2)).sub(&k(25)), x().add(&y()).sub(&k(7))], 2000).unwrap();
        let last = g.iter().find(|p| !p.has_var(0)).unwrap();
        assert_eq!(factor(last).1.len(), 2);
    }
}
