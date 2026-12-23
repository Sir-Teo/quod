//! Polynomials in one variable over any ring, lowest power first. The one home for what `quod-reals` calls `ZPoly` and
//! `modp`, `quod-integrate` calls `Fp` and this crate calls `modp`.
use quod_num::{work, Ring};

#[derive(Clone, Debug, PartialEq)]
pub struct UPoly<R: Ring> {
    pub ring: R,
    c: Vec<R::C>,
}
/// `x`, unless the budget ran out: an operation of the ring may have been stopped halfway.
fn done<T>(x: T) -> Option<T> {
    (!work::stopped()).then_some(x)
}
impl<R: Ring> UPoly<R> {
    pub fn new(ring: R, mut c: Vec<R::C>) -> UPoly<R> {
        while c.last().is_some_and(|x| ring.is_zero(x)) {
            c.pop();
        }
        UPoly { ring, c }
    }
    pub fn coeffs(&self) -> &[R::C] {
        &self.c
    }
    /// `None` for the zero polynomial.
    pub fn degree(&self) -> Option<usize> {
        self.c.len().checked_sub(1)
    }
    pub fn is_zero(&self) -> bool {
        self.c.is_empty()
    }
    pub fn add(&self, o: &Self) -> Self {
        let z = self.ring.zero();
        let n = self.c.len().max(o.c.len());
        UPoly::new(self.ring.clone(), (0..n).map(|i| self.ring.add(self.c.get(i).unwrap_or(&z), o.c.get(i).unwrap_or(&z))).collect())
    }
    pub fn mul(&self, o: &Self) -> Option<Self> {
        if self.is_zero() || o.is_zero() {
            return Some(UPoly::new(self.ring.clone(), vec![]));
        }
        let (n, m) = (self.c.len(), o.c.len());
        let c = (0..n + m - 1).map(|k| {
            let (lo, hi) = (k.saturating_sub(m - 1), k.min(n - 1));
            let mut acc = R::Acc::default();
            (lo..=hi).for_each(|i| self.ring.mul_add(&mut acc, &self.c[i], &o.c[k - i]));
            work::spend((hi - lo + 1) as u64).then(|| self.ring.finish(acc))
        });
        done(UPoly::new(self.ring.clone(), c.collect::<Option<_>>()?))
    }
    /// Quotient and remainder; `None` if a division in the ring fails or the budget ran out.
    pub fn divrem(&self, d: &Self) -> Option<(Self, Self)> {
        let (r, n) = (&self.ring, d.c.len());
        let lead = d.c.last()?;
        let mut a = self.c.clone();
        let mut q = vec![r.zero(); (a.len() + 1).saturating_sub(n)];
        for k in (0..q.len()).rev() {
            let t = r.div(&a[k + n - 1], lead)?;
            for i in 0..n {
                a[k + i] = r.sub(&a[k + i], &r.mul(&t, &d.c[i]));
            }
            q[k] = t;
            work::spend(n as u64).then_some(())?;
        }
        done((UPoly::new(r.clone(), q), UPoly::new(r.clone(), a)))
    }
    /// Greatest common divisor over a field, with leading coefficient 1.
    pub fn gcd(&self, o: &Self) -> Option<Self> {
        let (mut a, mut b) = (self.clone(), o.clone());
        while !b.is_zero() {
            let r = a.divrem(&b)?.1;
            (a, b) = (b, r);
        }
        let Some(l) = a.c.last().cloned() else { return Some(a) };
        let c = a.c.iter().map(|x| a.ring.div(x, &l)).collect::<Option<_>>()?;
        done(UPoly::new(a.ring.clone(), c))
    }
    /// The value at `x`; `None` when the budget ran out.
    pub fn eval(&self, x: &R::C) -> Option<R::C> {
        let step = |s: R::C, c| work::spend(1).then(|| self.ring.add(&self.ring.mul(&s, x), c));
        done(self.c.iter().rev().try_fold(self.ring.zero(), step)?)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use quod_num::{Int, Integers, Rat, Rationals, Zp};
    #[test]
    fn one_code_many_rings() {
        let z = |v: &[i64]| UPoly::new(Integers, v.iter().map(|x| Int::from(*x)).collect());
        let p = z(&[-1, 0, 1]).mul(&z(&[2, 3])).unwrap();
        assert_eq!(p.divrem(&z(&[-1, 1])).unwrap(), (z(&[2, 5, 3]), z(&[])));
        assert!(z(&[1, 1]).divrem(&z(&[1, 2])).is_none());
        let q = |v: &[i64]| UPoly::new(Rationals, v.iter().map(|x| Rat::from(*x)).collect());
        assert_eq!(q(&[-1, 0, 1]).gcd(&q(&[1, 2, 1])).unwrap(), q(&[1, 1]));
        let f = Zp::new(7).unwrap();
        let m = |v: &[u64]| UPoly::new(f, v.to_vec());
        assert_eq!(m(&[6, 0, 1]).gcd(&m(&[1, 2, 1])).unwrap(), m(&[1, 1]));
        assert_eq!(m(&[6, 0, 1]).eval(&3), Some(1));
    }
}
