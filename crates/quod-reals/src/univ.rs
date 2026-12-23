//! One variable: the real line cut at every real root of every polynomial in the statement.
//! Between and at the roots every sign is constant, so one sample per cell decides the whole
//! cell, and the answer is a finite union of points and intervals with exact endpoints.
use crate::budget::{spend, Res};
use crate::ex;
use crate::radical::to_expr as alg_expr;
use crate::ralg::RealAlg;
use crate::zpoly::ZPoly;
use quod_expr::Expr;
use quod_num::{Int, Rat};
use quod_poly::Poly;

/// Integer polynomial with the same sign as the rational one (scaled by a positive number).
pub fn zpoly_signed(cs: &[Rat]) -> ZPoly {
    let l = cs.iter().fold(Int::ONE, |l, c| l.lcm(c.den()));
    let z = ZPoly::new(cs.iter().map(|c| &(c.num() * &l) / c.den()).collect());
    let g = z.content();
    if g.is_zero() || g.is_one() { z } else { ZPoly(z.0.iter().map(|c| c / &g).collect()) }
}
pub fn zpoly_of(p: &Poly, v: usize) -> Option<ZPoly> {
    p.univariate(v).map(|cs| zpoly_signed(&cs))
}
/// The rational with the smallest denominator (then numerator) strictly between a < b.
pub fn simplest_between(a: &Rat, b: &Rat) -> Rat {
    if a.is_neg() && !b.is_neg() && !b.is_zero() {
        return Rat::zero();
    }
    if !b.is_neg() && !b.is_zero() {
        // 0 <= a < b
        let fl = a.floor();
        let next = Rat::from(&fl + &Int::ONE);
        if &next < b {
            return next;
        }
        let f = Rat::from(fl);
        let lo = (b - &f).recip();
        if *a == f {
            // (f, b): f + 1/k with k > 1/(b - f)
            return &f + &Rat::from(&lo.floor() + &Int::ONE).recip();
        }
        let hi = (a - &f).recip();
        return &f + &simplest_between(&lo, &hi).recip();
    }
    -simplest_between(&-b, &-a)
}
/// A simple rational strictly between two algebraic numbers (either side may be infinite).
pub fn sample_between(lo: Option<&RealAlg>, hi: Option<&RealAlg>) -> Rat {
    match (lo, hi) {
        (None, None) => Rat::zero(),
        (Some(a), None) => {
            if a.sign() < 0 {
                return Rat::zero();
            }
            Rat::from(&a.floor() + &Int::ONE)
        }
        (None, Some(b)) => {
            if b.sign() > 0 {
                return Rat::zero();
            }
            let c = b.ceil();
            Rat::from(&c - &Int::ONE)
        }
        (Some(a), Some(b)) => {
            let mut bits = 4;
            loop {
                let (_, ah) = a.bounds(bits);
                let (bl, _) = b.bounds(bits);
                if ah < bl {
                    let (al, _) = a.interval();
                    let (_, bh) = b.interval();
                    let _ = (al, bh);
                    return simplest_between(&ah, &bl);
                }
                if let (Some(x), Some(y)) = (a.as_rat(), b.as_rat()) {
                    return simplest_between(x, y);
                }
                if let Some(x) = a.as_rat() {
                    if *x < bl {
                        return simplest_between(x, &bl);
                    }
                }
                if let Some(y) = b.as_rat() {
                    if ah < *y {
                        return simplest_between(&ah, y);
                    }
                }
                bits += 8;
            }
        }
    }
}

/// A cell of the real line.
#[derive(Clone, Debug)]
pub struct Cell1 {
    /// `Some(r)` for the point r; `None` for the open interval between the neighbouring roots.
    pub point: Option<RealAlg>,
    pub sample: RealAlg,
}
/// Cut the line at the real roots of the given polynomials (each nonzero).
pub fn cells(ps: &[ZPoly]) -> Res<(Vec<RealAlg>, Vec<Cell1>)> {
    let mut roots: Vec<RealAlg> = vec![];
    let mut seen: Vec<ZPoly> = vec![];
    for p in ps {
        if p.deg() == 0 {
            continue;
        }
        let (_, fs) = crate::zpoly::factor(p)?;
        for (f, _) in fs {
            if seen.contains(&f) {
                continue;
            }
            seen.push(f.clone());
            for (r, _) in RealAlg::roots(&f)? {
                roots.push(r);
            }
        }
    }
    roots.sort();
    roots.dedup();
    let mut out = vec![];
    for i in 0..=roots.len() {
        spend(8)?;
        let lo = if i == 0 { None } else { Some(&roots[i - 1]) };
        let hi = roots.get(i);
        out.push(Cell1 { point: None, sample: RealAlg::rat(sample_between(lo, hi)) });
        if let Some(r) = hi {
            out.push(Cell1 { point: Some(r.clone()), sample: r.clone() });
        }
    }
    Ok((roots, out))
}

/// One piece of a solution set on the line.
#[derive(Clone, Debug)]
pub enum Piece {
    Point(RealAlg),
    /// Lower and upper ends, each with whether it is included; `None` is infinite.
    Interval(Option<(RealAlg, bool)>, Option<(RealAlg, bool)>),
}
/// Merge consecutive true cells into points and intervals.
pub fn pieces(cells: &[Cell1], truth: &[bool]) -> Vec<Piece> {
    let mut out = vec![];
    let mut i = 0;
    while i < cells.len() {
        if !truth[i] {
            i += 1;
            continue;
        }
        let mut j = i;
        while j + 1 < cells.len() && truth[j + 1] {
            j += 1;
        }
        if i == j && cells[i].point.is_some() {
            out.push(Piece::Point(cells[i].point.clone().unwrap()));
        } else {
            let lo = match &cells[i].point {
                Some(r) => Some((r.clone(), true)),
                None => (i > 0).then(|| (cells[i - 1].point.clone().unwrap(), false)),
            };
            let hi = match &cells[j].point {
                Some(r) => Some((r.clone(), true)),
                None => (j + 1 < cells.len()).then(|| (cells[j + 1].point.clone().unwrap(), false)),
            };
            out.push(Piece::Interval(lo, hi));
        }
        i = j + 1;
    }
    out
}
/// The pieces as a Wolfram-style condition on x.
pub fn pieces_expr(x: &Expr, ps: &[Piece]) -> Expr {
    let lt = |closed: bool| if closed { "LessEqual" } else { "Less" };
    let v: Vec<Expr> = ps
        .iter()
        .map(|p| match p {
            Piece::Point(r) => ex::call("Equal", vec![x.clone(), alg_expr(r)]),
            Piece::Interval(None, None) => Expr::bool(true),
            Piece::Interval(Some((a, c)), None) => ex::call(if *c { "GreaterEqual" } else { "Greater" }, vec![x.clone(), alg_expr(a)]),
            Piece::Interval(None, Some((b, c))) => ex::call(lt(*c), vec![x.clone(), alg_expr(b)]),
            Piece::Interval(Some((a, ca)), Some((b, cb))) => {
                if ca == cb {
                    ex::call(lt(*ca), vec![alg_expr(a), x.clone(), alg_expr(b)])
                } else {
                    ex::call("Inequality", vec![alg_expr(a), Expr::sym(lt(*ca)), x.clone(), Expr::sym(lt(*cb)), alg_expr(b)])
                }
            }
        })
        .collect();
    ex::or(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simplest() {
        assert_eq!(simplest_between(&Rat::frac(1, 3), &Rat::frac(1, 2)), Rat::frac(2, 5));
        assert_eq!(simplest_between(&Rat::frac(-7, 2), &Rat::from(-3)), Rat::frac(-10, 3));
        assert_eq!(simplest_between(&Rat::from(1), &Rat::from(2)), Rat::frac(3, 2));
        assert_eq!(simplest_between(&Rat::from(-1), &Rat::from(5)), Rat::zero());
        assert_eq!(simplest_between(&Rat::frac(31, 10), &Rat::frac(32, 10)), Rat::frac(19, 6));
    }
}
