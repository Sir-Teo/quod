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
