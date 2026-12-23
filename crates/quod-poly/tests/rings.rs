//! A ring whose operations are computations themselves: the numbers a + b*Sqrt[2], as polynomials modulo t^2 - 2.
//! The algorithms must not return an answer when one of those operations was stopped halfway.
use quod_num::{Int, Rat, Rationals, Ring, work};
use quod_poly::dense::UPoly;
use std::sync::Arc;

type Q = UPoly<Rationals>;
fn q(v: &[i64]) -> Q {
    UPoly::new(Rationals, v.iter().map(|x| Rat::from(*x)).collect())
}
#[derive(Clone, Debug, PartialEq)]
struct Extension(Arc<Q>);
impl Extension {
    /// Zero stands for "stopped", which is a wrong number unless the caller looks at the meter.
    fn or_zero(p: Option<Q>) -> Q {
        p.unwrap_or(q(&[]))
    }
}
impl Ring for Extension {
    type C = Q;
    type Acc = Option<Q>;
    fn zero(&self) -> Q {
        q(&[])
    }
    fn one(&self) -> Q {
        q(&[1])
    }
    fn from_int(&self, n: &Int) -> Q {
        UPoly::new(Rationals, vec![Rat::from(n.clone())])
    }
    fn is_zero(&self, a: &Q) -> bool {
        a.is_zero()
    }
    fn neg(&self, a: &Q) -> Q {
        UPoly::new(Rationals, a.coeffs().iter().map(|c| -c).collect())
    }
    fn add(&self, a: &Q, b: &Q) -> Q {
        a.add(b)
    }
    fn mul(&self, a: &Q, b: &Q) -> Q {
        Self::or_zero(a.mul(b).and_then(|p| p.divrem(&self.0)).map(|x| x.1))
    }
    fn div(&self, a: &Q, b: &Q) -> Option<Q> {
        // (a + b t)^-1 = (a - b t) / (a^2 - 2 b^2)
        let at = |k: usize| b.coeffs().get(k).cloned().unwrap_or(Rat::zero());
        let n = &(&at(0) * &at(0)) - &(&Rat::from(2) * &(&at(1) * &at(1)));
        (!n.is_zero()).then(|| self.mul(a, &UPoly::new(Rationals, vec![&at(0) / &n, &-&at(1) / &n])))
    }
    fn mul_add(&self, acc: &mut Option<Q>, a: &Q, b: &Q) {
        let p = self.mul(a, b);
        *acc = Some(acc.as_ref().map_or(p.clone(), |x| x.add(&p)));
    }
    fn finish(&self, acc: Option<Q>) -> Q {
        Self::or_zero(acc)
    }
}

#[test]
fn a_stopped_ring_operation_is_never_an_answer() {
    let r = Extension(Arc::new(q(&[-2, 0, 1])));
    let p = |v: &[&[i64]]| UPoly::new(r.clone(), v.iter().map(|c| q(c)).collect());
    let (a, b) = (p(&[&[-2], &[], &[1]]), p(&[&[], &[0, 1], &[1]]));
    let root = q(&[0, 1]);
    // x^2 - 2 and x^2 + Sqrt[2] x share the factor x + Sqrt[2].
    let gcd = a.gcd(&b).unwrap();
    assert_eq!(gcd, p(&[&[0, 1], &[1]]));
    assert_eq!(a.eval(&root).unwrap(), q(&[]));
    let (product, value) = (a.mul(&b).unwrap(), b.eval(&root).unwrap());
    let (mut stopped, mut finished) = (0, 0);
    for units in 0..200 {
        let ((g, m, v), why) = work::limited(units, || (a.gcd(&b), a.mul(&b), b.eval(&root)));
        assert!(g.is_none_or(|g| g == gcd) && m.is_none_or(|m| m == product) && v.as_ref().is_none_or(|v| *v == value));
        assert_eq!(why.is_some(), v.is_none(), "the last one says whether there was enough: {units}");
        if why.is_some() { stopped += 1 } else { finished += 1 }
    }
    assert!(stopped > 10 && finished > 10, "{stopped} {finished}");
}
/// The packed product, and gcds from values at a large number, against what they have to be.
#[test]
fn products_and_gcds() {
    use quod_num::Rat;
    use quod_poly::Poly;
    let mut s = 7u64;
    let mut next = |n: u64| {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 33) % n
    };
    let mut poly = |terms: usize, vars: u64, deg: u64, size: i64| {
        (0..terms).fold(Poly::zero(), |p, _| {
            let m = (0..vars).map(|_| next(deg + 1) as u32).collect();
            p.plus(Poly::term(m, Rat::frac(next(2 * size as u64) as i64 - size, 1 + next(4) as i64)))
        })
    };
    for k in 0..60 {
        let (vars, deg, size) = (1 + k % 5, [2, 3, 40, 100_000][k as usize % 4], [5, 1 << 20, 1 << 61][k as usize % 3]);
        let (a, b, c) = (poly(14, vars, deg, size), poly(12, vars, deg, size), poly(13, vars, deg, size));
        // Small enough to go term by term, and too long for that.
        let slow = a.terms().fold(Poly::zero(), |s, (m, x)| s.plus(b.mul_term(m, x)));
        assert_eq!(a.mul(&b), slow);
        assert_eq!(a.add(&c).mul(&b), slow.add(&c.mul(&b)));
        if deg <= 3 {
            let (a, b, g) = (poly(4, vars, 2, 9), poly(4, vars, 2, 9), poly(3, vars, 2, 9));
            if a.is_zero() || b.is_zero() || g.is_zero() {
                continue;
            }
            let h = a.mul(&g).gcd(&b.mul(&g));
            assert!(h.div_exact(&g).is_some() && a.mul(&g).div_exact(&h).is_some() && b.mul(&g).div_exact(&h).is_some());
            assert!(a.mul(&g).div_exact(&h).unwrap().gcd(&b.mul(&g).div_exact(&h).unwrap()).is_one());
        }
    }
}
