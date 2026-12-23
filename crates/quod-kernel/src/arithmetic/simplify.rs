//! Quotients of polynomials in lowest terms, and antiderivatives of polynomials.
use super::arith;
use crate::prov::Basis::*;
use crate::{Cx, Found, Kind, Stop};
use quod_expr::{sym, Expr};
use quod_num::Rat;
use quod_poly::convert::{self, from_poly, to_poly, Gens};
use quod_poly::Poly;

/// Numerator and denominator.
fn quotient(e: &Expr, g: &mut Gens) -> Option<(Poly, Poly)> {
    if e.depth() > convert::DEEPEST {
        return None;
    }
    match (e.head_sym(), e.args()) {
        (Some(sym::TIMES), a) => a.iter().try_fold((Poly::one(), Poly::one()), |(n, d), x| {
            let (p, q) = quotient(x, g)?;
            Some((convert::mul(&n, &p)?, convert::mul(&d, &q)?))
        }),
        (Some(sym::PLUS), a) => a.iter().try_fold((Poly::zero(), Poly::one()), |(n, d), x| {
            let (p, q) = quotient(x, g)?;
            Some((convert::mul(&n, &q)?.add(&convert::mul(&p, &d)?), convert::mul(&d, &q)?))
        }),
        (Some(sym::POWER), [b, k]) if k.as_i64().is_some_and(|k| (-50..0).contains(&k)) => {
            let (p, q) = quotient(b, g)?;
            let k = -k.as_i64()? as u32;
            Some((convert::pow(&q, k)?, convert::pow(&p, k)?))
        }
        _ => Some((to_poly(e, g)?, Poly::one())),
    }
}
pub(super) fn simplify(_: &mut Cx, a: &[Expr]) -> Result<Found, Stop> {
    let mut g = Gens::default();
    let Some((n, d)) = quotient(&a[0], &mut g).filter(|q| !q.1.is_zero()) else { return Ok(Found::Nothing) };
    let c = n.gcd(&d);
    let (Some(n), Some(d)) = (n.div_exact(&c), d.div_exact(&c)) else { return Ok(Found::Nothing) };
    let mut cx = Cx::bare();
    let tidy = |cx: &mut Cx, e: Expr| -> Result<Expr, Stop> { if let Some(v) = e.args_if(sym::PLUS) { arith::plus(cx, v) } else { Ok(e) } };
    let (n, d) = (tidy(&mut cx, from_poly(&n, &g))?, tidy(&mut cx, from_poly(&d, &g))?);
    let d = arith::power(&mut cx, &d, &Expr::from(-1))?.unwrap_or_else(|| Expr::fn2(sym::POWER, d, Expr::from(-1)));
    let v = arith::times(&mut cx, &[n, d])?;
    if v.leaves() >= a[0].leaves() {
        return Ok(Found::Nothing);
    }
    Ok(match quod_check::equal(&a[0], &v) {
        Some(p) => Found::Proved(v, p),
        None => Found::Weak(v, Unchecked),
    })
}
pub(super) fn integrate(cx: &mut Cx, a: &[Expr]) -> Result<Found, Stop> {
    let (f, x) = (&a[0], &a[1]);
    if x.as_sym().is_none_or(quod_expr::is_constant_sym) {
        return cx.refuse(Kind::Input, format!("{x} is not a variable"));
    }
    let mut g = Gens::default();
    let i = g.index(x);
    let Some(p) = to_poly(f, &mut g) else { return Ok(Found::Nothing) };
    if g.all()[1..].iter().any(|e| e.contains(x)) {
        return Ok(Found::Nothing);
    }
    let up = p.terms().fold(Poly::zero(), |s, (m, c)| {
        let k = m.get(i).copied().unwrap_or(0) + 1;
        let mut m = m.clone();
        m.resize(m.len().max(i + 1), 0);
        m[i] = k;
        s.add(&Poly::term(m, c / &Rat::from(k as i64)))
    });
    let v = from_poly(&up, &g);
    let v = if let Some(t) = v.args_if(sym::PLUS) { arith::plus(cx, t)? } else { v };
    Ok(match quod_check::derivative(&v, x, f) {
        Some(p) => Found::Proved(v, p),
        None => Found::Weak(v, Unchecked),
    })
}
