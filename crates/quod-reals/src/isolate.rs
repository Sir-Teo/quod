//! Real root isolation by Descartes' rule of signs with bisection (Vincent, Collins & Akritas
//! 1976; the subdivision form of Krandick & Rouillier/Zimmermann 2004).
use crate::budget::{spend, Res};
use crate::zpoly::ZPoly;
use quod_num::{Int, Rat};

/// An isolated real root: either exact, or the only root in the open interval, where the
/// polynomial is nonzero at both ends.
#[derive(Clone, Debug, PartialEq)]
pub enum Iso {
    Exact(Rat),
    Open(Rat, Rat),
}
impl Iso {
    pub fn lo(&self) -> &Rat {
        match self {
            Iso::Exact(r) | Iso::Open(r, _) => r,
        }
    }
    pub fn hi(&self) -> &Rat {
        match self {
            Iso::Exact(r) | Iso::Open(_, r) => r,
        }
    }
}
fn dy(c: &Int, j: usize) -> Rat {
    Rat::new(c.clone(), Int::ONE.shl(j))
}
/// Roots of q in (0, 1), as dyadic intervals (c / 2^j, (c + 1) / 2^j) or exact dyadic points.
fn vca(q: &ZPoly, out: &mut Vec<Iso>) -> Res<()> {
    let mut stack = vec![(q.clone(), 0usize, Int::ZERO)];
    while let Some((r, j, c)) = stack.pop() {
        spend(r.0.len() as u64 * 4)?;
        let t = r.reverse().shift1()?;
        match t.sign_changes() {
            0 => {}
            1 => out.push(Iso::Open(dy(&c, j), dy(&(&c + &Int::ONE), j))),
            _ => {
                let left = r.halve(1);
                let mut right = left.shift1()?;
                let c2 = c.shl(1);
                if right.0[0].is_zero() {
                    out.push(Iso::Exact(dy(&(&c2 + &Int::ONE), j + 1)));
                    right = ZPoly(right.0[1..].to_vec());
                }
                stack.push((right, j + 1, &c2 + &Int::ONE));
                stack.push((left, j + 1, c2));
            }
        }
    }
    Ok(())
}
/// Sign of p just to the right of a simple root r (or just left, with `right` false).
fn side_sign(p: &ZPoly, r: &Rat, right: bool) -> i32 {
    let s = p.deriv().sign_at(r);
    if right { s } else { -s }
}
/// Make both ends of an isolating interval non-roots, keeping exactly one root inside.
/// With `zero`, 0 is a root of the original polynomial (p has had the factor x removed), so
/// it may not be an end either.
fn fix_ends(p: &ZPoly, iv: Iso, zero: bool) -> Res<Iso> {
    let Iso::Open(mut lo, mut hi) = iv else { return Ok(iv) };
    loop {
        spend(p.0.len() as u64 * 2)?;
        let (sl, sh) = (p.sign_at(&lo), p.sign_at(&hi));
        if sl != 0 && sh != 0 && !(zero && (lo.is_zero() || hi.is_zero())) {
            return Ok(Iso::Open(lo, hi));
        }
        let m = (&lo + &hi) * Rat::frac(1, 2);
        let sm = p.sign_at(&m);
        if sm == 0 {
            return Ok(Iso::Exact(m));
        }
        let sl = if sl == 0 { side_sign(p, &lo, true) } else { sl };
        if sl != sm {
            hi = m;
        } else {
            lo = m;
        }
    }
}
/// Real roots of a squarefree polynomial in increasing order.
pub fn real_roots_sqf(p: &ZPoly) -> Res<Vec<Iso>> {
    let mut p = p.prim();
    let mut out = vec![];
    if p.deg() == 0 {
        return Ok(out);
    }
    let zero = p.0[0].is_zero();
    if zero {
        p = ZPoly(p.0[1..].to_vec());
    }
    let k = p.root_bound_log2();
    let scale = Rat::from(Int::ONE.shl(k));
    let mut neg = vec![];
    if p.deg() > 0 {
        vca(&p.reflect().dilate(k), &mut neg)?;
    }
    let mut pos = vec![];
    if p.deg() > 0 {
        vca(&p.dilate(k), &mut pos)?;
    }
    let map = |iv: &Iso, sgn: bool| -> Iso {
        let f = |r: &Rat| if sgn { -(r * &scale) } else { r * &scale };
        match iv {
            Iso::Exact(r) => Iso::Exact(f(r)),
            Iso::Open(a, b) if sgn => Iso::Open(f(b), f(a)),
            Iso::Open(a, b) => Iso::Open(f(a), f(b)),
        }
    };
    let mut all: Vec<Iso> = neg.iter().map(|i| map(i, true)).collect();
    if zero {
        all.push(Iso::Exact(Rat::zero()));
    }
    all.extend(pos.iter().map(|i| map(i, false)));
    for iv in all {
        out.push(fix_ends(&p, iv, zero)?);
    }
    out.sort_by(|a, b| a.lo().cmp(b.lo()));
    Ok(out)
}
/// Halve an isolating interval of a squarefree p (sign of p at `lo` given). Returns the new
/// interval, or an exact root if the midpoint is one.
pub fn bisect(p: &ZPoly, lo: &Rat, hi: &Rat, slo: i32) -> Iso {
    let m = (lo + hi) * Rat::frac(1, 2);
    let s = p.sign_at(&m);
    if s == 0 {
        Iso::Exact(m)
    } else if s == slo {
        Iso::Open(m, hi.clone())
    } else {
        Iso::Open(lo.clone(), m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolates() {
        // (x^2 - 2)(x - 1/2)(x + 3) x
        let p = ZPoly::from_i64(&[-2, 0, 1]).mul(&ZPoly::from_i64(&[-1, 2])).mul(&ZPoly::from_i64(&[3, 1])).mul(&ZPoly::x());
        let r = real_roots_sqf(&p).unwrap();
        assert_eq!(r.len(), 5);
        assert_eq!(r[2], Iso::Exact(Rat::zero()));
        let h = Rat::frac(1, 2);
        assert!(r.iter().any(|i| *i == Iso::Exact(h.clone()) || i.lo() < &h && &h < i.hi()));
        // Wilkinson-like: 20 roots
        let w = (1..=20).fold(ZPoly::from_i64(&[1]), |a, k| a.mul(&ZPoly::from_i64(&[-k, 1])));
        assert_eq!(real_roots_sqf(&w).unwrap().len(), 20);
        // Mignotte polynomial x^7 - 2(50x - 1)^2 has two very close roots near 1/50
        let m = ZPoly::from_i64(&[0, 0, 0, 0, 0, 0, 0, 1]).sub(&ZPoly::from_i64(&[-1, 50]).pow(2).scale(&Int::from(2)));
        assert_eq!(real_roots_sqf(&m).unwrap().len(), 3);
    }
}
