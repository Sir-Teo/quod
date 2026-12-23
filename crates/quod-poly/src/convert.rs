//! Between expressions and polynomials. Whatever is not a polynomial operation becomes a generator, so
//! `Sin[x]^2 + 2 Sin[x]` is a polynomial in `Sin[x]`.
use crate::Poly;
use quod_expr::{sym, Expr, Node};
use quod_num::{work, Rat};

/// The generators, in order of variables 0, 1, 2...
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gens(Vec<Expr>);
impl Gens {
    pub fn all(&self) -> &[Expr] {
        &self.0
    }
    pub fn index(&mut self, e: &Expr) -> usize {
        self.0.iter().position(|g| g == e).unwrap_or_else(|| {
            self.0.push(e.clone());
            self.0.len() - 1
        })
    }
}
/// Expressions nested deeper than this are not converted.
pub const DEEPEST: u32 = 2000;

/// The product, unless the budget runs out first.
pub fn mul(a: &Poly, b: &Poly) -> Option<Poly> {
    work::spend((a.len() as u64).saturating_mul(b.len() as u64).saturating_mul(64)).then(|| a.mul(b))
}
/// The power, unless the budget runs out first.
pub fn pow(a: &Poly, mut n: u32) -> Option<Poly> {
    let (mut b, mut r) = (a.clone(), Poly::one());
    while n > 0 {
        if n & 1 == 1 {
            r = mul(&r, &b)?;
        }
        n >>= 1;
        if n > 0 {
            b = mul(&b, &b)?;
        }
    }
    Some(r)
}
/// `None` for machine numbers, which are not exact, and when the budget runs out.
pub fn to_poly(e: &Expr, g: &mut Gens) -> Option<Poly> {
    if e.depth() > DEEPEST || !work::spend(20) {
        return None;
    }
    if let Some(r) = e.as_rat() {
        return Some(Poly::constant(r));
    }
    match e.node() {
        Node::Real(_) | Node::Dec(..) | Node::Str(_) => return None,
        Node::Fn(h, a) if e.leaf_dyn().is_none() => match (h.as_sym(), a) {
            (Some(sym::PLUS), _) => return a.iter().try_fold(Poly::zero(), |s, x| Some(s.add(&to_poly(x, g)?))),
            (Some(sym::TIMES), _) => return a.iter().try_fold(Poly::one(), |s, x| mul(&s, &to_poly(x, g)?)),
            (Some(sym::POWER), [b, n]) => {
                if let Some(n) = n.as_i64().filter(|n| (0..=10_000).contains(n)) {
                    return pow(&to_poly(b, g)?, n as u32);
                }
            }
            _ => {}
        },
        _ => {}
    }
    Some(Poly::var(g.index(e)))
}
pub fn from_poly(p: &Poly, g: &Gens) -> Expr {
    let term = |(m, c): (&crate::Mono, &Rat)| {
        let mut f: Vec<Expr> = vec![];
        if *c != Rat::from(1) || m.is_empty() {
            f.push(Expr::rat(c.clone()));
        }
        f.extend(m.iter().zip(&g.0).filter(|(n, _)| **n > 0).map(|(n, x)| if *n == 1 { x.clone() } else { Expr::fn2(sym::POWER, x.clone(), Expr::from(*n as i64)) }));
        if f.len() == 1 { f.remove(0) } else { Expr::of(sym::TIMES, f) }
    };
    let mut t: Vec<Expr> = p.terms().map(term).collect();
    match t.len() {
        0 => Expr::from(0),
        1 => t.remove(0),
        _ => Expr::of(sym::PLUS, t),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generators() {
        let e = quod_expr::parse("(Sin[x]+y)^2-y^2").unwrap();
        let mut g = Gens::default();
        let e = e.rebuild(&|_| false, &mut |t| match t.args_of("Subtract") {
            Some([a, b]) => Expr::of(sym::PLUS, vec![a.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), b.clone())]),
            _ => t,
        });
        let p = to_poly(&e, &mut g).unwrap();
        assert_eq!((g.all().len(), p.len()), (2, 2));
        assert!(to_poly(&Expr::real(0.5), &mut g).is_none());
        assert_eq!(to_poly(&from_poly(&p, &g), &mut g).unwrap(), p);
    }
}
