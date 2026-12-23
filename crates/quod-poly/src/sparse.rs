//! Polynomials in several variables with each monomial packed into a machine word or a few.
//!
//! The top field holds the total degree, so comparing keys compares monomials in graded lexicographic order, and
//! multiplying monomials is one addition. A field cannot overflow, because its width is chosen from the degree of the
//! result before a product starts (Monagan and Pearce 2007).
use quod_num::{work, Ring};
use std::hash::Hash;

/// A packed monomial.
pub trait Key: Copy + Ord + Hash + Default + std::fmt::Debug {
    const BITS: u32;
    fn plus(self, o: Self) -> Self;
    /// `None` when `o` does not divide it.
    fn minus(self, o: Self, l: &Layout) -> Option<Self>;
    fn push(self, bits: u32, x: u32) -> Self;
    fn field(self, at: u32, bits: u32) -> u32;
    fn hash64(self) -> u64;
}
macro_rules! word_key {
    ($t:ty) => {
        impl Key for $t {
            const BITS: u32 = <$t>::BITS;
            #[inline]
            fn plus(self, o: Self) -> Self {
                self + o
            }
            fn minus(self, o: Self, l: &Layout) -> Option<Self> {
                (0..=l.vars).all(|i| self.field(i * l.bits, l.bits) >= o.field(i * l.bits, l.bits)).then(|| self - o)
            }
            fn push(self, bits: u32, x: u32) -> Self {
                self << bits | x as $t
            }
            fn field(self, at: u32, bits: u32) -> u32 {
                (self >> at & ((1 as $t) << bits) - 1) as u32
            }
            #[inline]
            fn hash64(self) -> u64 {
                ((self ^ self >> (Self::BITS / 2)) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            }
        }
    };
}
word_key!(u64);
word_key!(u128);

/// `vars` fields of `bits` bits under a field for the total degree.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Layout {
    pub vars: u32,
    pub bits: u32,
}
impl Layout {
    /// Room for total degree `degree`, if `K` is wide enough.
    pub fn new<K: Key>(vars: usize, degree: u32) -> Option<Layout> {
        let l = Layout { vars: vars as u32, bits: (u32::BITS - degree.leading_zeros()).clamp(1, 31) };
        (degree < 1 << 31 && (l.vars + 1) * l.bits <= K::BITS).then_some(l)
    }
    /// The exponents must fit; `Sparse::new` makes sure of that.
    pub fn pack<K: Key>(&self, m: &[u32]) -> K {
        (0..self.vars as usize).fold(K::default().push(1, m.iter().sum()), |w, i| w.push(self.bits, m.get(i).copied().unwrap_or(0)))
    }
    pub fn unpack<K: Key>(&self, k: K) -> Vec<u32> {
        (0..self.vars).rev().map(|i| k.field(i * self.bits, self.bits)).collect()
    }
    pub fn degree<K: Key>(&self, k: K) -> u32 {
        k.field(self.vars * self.bits, self.bits)
    }
}
/// Terms in decreasing order, no zero coefficients.
#[derive(Clone, Debug, PartialEq)]
pub struct Sparse<K: Key, R: Ring> {
    pub ring: R,
    pub layout: Layout,
    terms: Vec<(K, R::C)>,
}
impl<K: Key, R: Ring> Sparse<K, R> {
    pub fn new(ring: R, layout: Layout, it: impl IntoIterator<Item = (Vec<u32>, R::C)>) -> Sparse<K, R> {
        let fits = |m: &[u32]| m.len() <= layout.vars as usize && m.iter().map(|x| *x as u64).sum::<u64>() < 1 << layout.bits;
        let mut t: Vec<(K, R::C)> = it.into_iter().map(|(m, c)| {
            assert!(fits(&m), "the layout is too narrow for this polynomial");
            (layout.pack(&m), c)
        }).collect();
        t.sort_by(|a, b| b.0.cmp(&a.0));
        let mut terms: Vec<(K, R::C)> = Vec::with_capacity(t.len());
        for (k, c) in t {
            match terms.last_mut() {
                Some(l) if l.0 == k => l.1 = ring.add(&l.1, &c),
                _ => terms.push((k, c)),
            }
        }
        terms.retain(|t| !ring.is_zero(&t.1));
        Sparse { ring, layout, terms }
    }
    pub fn terms(&self) -> &[(K, R::C)] {
        &self.terms
    }
    pub fn degree(&self) -> u32 {
        self.terms.first().map_or(0, |t| self.layout.degree(t.0))
    }
    /// Product, or `None` when the budget ran out. The layout must have room for the degree of the result.
    pub fn mul(&self, o: &Self) -> Option<Self> {
        assert_eq!(self.layout, o.layout);
        assert!((self.degree() as u64 + o.degree() as u64) < 1 << self.layout.bits, "the layout is too narrow for this product");
        let r = &self.ring;
        let bits = |p: &Self| p.terms.iter().map(|t| r.bits(&t.1)).max().unwrap_or(0);
        assert!(r.fits(self.terms.len().min(o.terms.len()).max(1), bits(self), bits(o)), "these coefficients need another ring");
        // Open addressing, at most half full. A slot is empty while `used` says so.
        let mut cap = (self.terms.len().max(o.terms.len()) * 4).next_power_of_two().max(16);
        let mut tab: Vec<(K, bool, R::Acc)> = vec![Default::default(); cap];
        let (mut n, mut _room) = (0, None);
        let slot = |tab: &[(K, bool, R::Acc)], k: K| {
            let mut i = (k.hash64() >> (64 - tab.len().trailing_zeros())) as usize;
            while tab[i].1 && tab[i].0 != k {
                i = (i + 1) & (tab.len() - 1);
            }
            i
        };
        for (ma, ca) in &self.terms {
            if !work::spend(4 * o.terms.len() as u64) {
                return None;
            }
            if (n + o.terms.len()) * 2 > cap {
                cap = ((n + o.terms.len()) * 4).next_power_of_two();
                _room = Some(work::reserve((cap * std::mem::size_of::<(K, bool, R::Acc)>()) as u64)?);
                for x in std::mem::replace(&mut tab, vec![Default::default(); cap]).into_iter().filter(|x| x.1) {
                    let i = slot(&tab, x.0);
                    tab[i] = x;
                }
            }
            for (mb, cb) in &o.terms {
                let k = ma.plus(*mb);
                let i = slot(&tab, k);
                let t = &mut tab[i];
                if !t.1 {
                    (t.0, t.1) = (k, true);
                    n += 1;
                }
                r.mul_add(&mut t.2, ca, cb);
            }
        }
        let mut terms: Vec<(K, R::C)> = tab.into_iter().filter(|x| x.1).map(|x| (x.0, r.finish(x.2))).filter(|t| !r.is_zero(&t.1)).collect();
        terms.sort_unstable_by_key(|t| std::cmp::Reverse(t.0));
        // An operation of the ring may have been stopped halfway.
        (!work::stopped()).then(|| Sparse { ring: r.clone(), layout: self.layout, terms })
    }
    pub fn add(&self, o: &Self) -> Self {
        assert_eq!(self.layout, o.layout);
        let (a, b, r) = (&self.terms, &o.terms, &self.ring);
        let (mut i, mut j, mut terms) = (0, 0, Vec::with_capacity(a.len() + b.len()));
        while i < a.len() || j < b.len() {
            if j == b.len() || (i < a.len() && a[i].0 > b[j].0) {
                terms.push(a[i].clone());
                i += 1;
            } else if i == a.len() || a[i].0 < b[j].0 {
                terms.push(b[j].clone());
                j += 1;
            } else {
                let c = r.add(&a[i].1, &b[j].1);
                if !r.is_zero(&c) {
                    terms.push((a[i].0, c));
                }
                (i, j) = (i + 1, j + 1);
            }
        }
        Sparse { ring: r.clone(), layout: self.layout, terms }
    }
    /// The image under a map of coefficients, for instance reduction modulo a prime.
    pub fn map<S: Ring>(&self, ring: S, f: impl Fn(&R::C) -> S::C) -> Sparse<K, S> {
        let terms = self.terms.iter().map(|(k, c)| (*k, f(c))).filter(|t| !ring.is_zero(&t.1)).collect();
        Sparse { ring, layout: self.layout, terms }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_num::{Int, Integers, SmallInts, Zp};
    fn power<K: Key>(n: u32, deg: u32) -> Sparse<K, SmallInts> {
        let l = Layout::new::<K>(4, deg).unwrap();
        let v = |i: usize| (0..4).map(|k| (k == i) as u32).collect::<Vec<_>>();
        let s = Sparse::new(SmallInts, l, (0..5).map(|i| (v(i), Int::from(1))));
        (1..n).fold(s.clone(), |p, _| p.mul(&s).unwrap())
    }
    #[test]
    fn rings_and_keys_agree() {
        let (a, b) = (power::<u64>(6, 24), power::<u128>(6, 24));
        let (p, q) = (a.mul(&a).unwrap(), b.mul(&b).unwrap());
        assert_eq!(p.terms().len(), 1820); // binomial(16, 4)
        assert!(p.terms().iter().zip(q.terms()).all(|(x, y)| x.1 == y.1 && p.layout.unpack(x.0) == q.layout.unpack(y.0)));
        let big = a.map(Integers, |c| c.shl(100));
        assert_eq!(big.mul(&big).unwrap(), p.map(Integers, |c| c.shl(200)));
        let z = Zp::new(1_000_003).unwrap();
        let red = |c: &Int| z.from_int(c);
        assert_eq!(a.map(z, red).mul(&a.map(z, red)).unwrap(), p.map(z, red));
        assert_eq!(p.add(&p.map(SmallInts, |c| -c)).terms().len(), 0);
        assert!(work::limited(1000, || p.mul(&p).is_none()).0);
        assert!(p.terms()[0].0.minus(a.terms()[0].0, &p.layout).is_some() && a.terms()[0].0.minus(p.terms()[0].0, &p.layout).is_none());
    }
    #[test]
    #[ignore]
    fn speed() {
        let a = power::<u64>(12, 24);
        let t = std::time::Instant::now();
        let n = a.mul(&a).unwrap().terms().len();
        println!("(1+x+y+z+t)^12 squared: {n} terms in {:?}", t.elapsed());
    }
}
