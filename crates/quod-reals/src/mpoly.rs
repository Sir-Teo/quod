//! Multivariate helpers over quod-poly: resultants and discriminants by fraction-free
//! elimination of the Sylvester matrix (Bareiss 1968), and the polynomials a projection needs.
use crate::budget::{spend, Res};
use quod_poly::Poly;

pub fn deg(p: &Poly, v: usize) -> usize {
    p.degree(v) as usize
}
/// Highest variable index occurring, if any.
pub fn level(p: &Poly) -> Option<usize> {
    (0..p.nvars()).rev().find(|&v| p.has_var(v))
}
fn cost(p: &Poly) -> u64 {
    p.len() as u64 + 1
}
/// Determinant by Bareiss elimination; every division is exact.
pub fn det(mut m: Vec<Vec<Poly>>) -> Res<Poly> {
    let n = m.len();
    if n == 0 {
        return Ok(Poly::one());
    }
    let mut neg = false;
    let mut prev = Poly::one();
    for k in 0..n - 1 {
        if m[k][k].is_zero() {
            match (k + 1..n).find(|&i| !m[i][k].is_zero()) {
                Some(i) => {
                    m.swap(i, k);
                    neg = !neg;
                }
                None => return Ok(Poly::zero()),
            }
        }
        for i in k + 1..n {
            for j in k + 1..n {
                spend(cost(&m[k][k]) * cost(&m[i][j]) + cost(&m[i][k]) * cost(&m[k][j]))?;
                let t = m[k][k].mul(&m[i][j]).sub(&m[i][k].mul(&m[k][j]));
                m[i][j] = t.div_exact(&prev).expect("Bareiss division is exact");
            }
        }
        prev = m[k][k].clone();
    }
    let d = m[n - 1][n - 1].clone();
    Ok(if neg { d.neg() } else { d })
}
/// Resultant with respect to variable v.
pub fn resultant(f: &Poly, g: &Poly, v: usize) -> Res<Poly> {
    let (m, n) = (deg(f, v), deg(g, v));
    if f.is_zero() || g.is_zero() {
        return Ok(Poly::zero());
    }
    if m == 0 {
        return Ok(f.pow(n as u32));
    }
    if n == 0 {
        return Ok(g.pow(m as u32));
    }
    let (fc, gc) = (f.coeffs(v), g.coeffs(v));
    let size = m + n;
    let mut s = vec![vec![Poly::zero(); size]; size];
    for i in 0..n {
        for (j, c) in fc.iter().rev().enumerate() {
            s[i][i + j] = c.clone();
        }
    }
    for i in 0..m {
        for (j, c) in gc.iter().rev().enumerate() {
            s[n + i][i + j] = c.clone();
        }
    }
    det(s)
}
pub fn discriminant(f: &Poly, v: usize) -> Res<Poly> {
    let n = deg(f, v);
    if n < 2 {
        return Ok(Poly::one());
    }
    let r = resultant(f, &f.derivative(v), v)?;
    let r = r.div_exact(&f.lc(v)).expect("the leading coefficient divides");
    Ok(if (n * (n - 1) / 2) % 2 == 1 { r.neg() } else { r })
}
/// Lowest nonzero coefficient in v.
pub fn tcoeff(f: &Poly, v: usize) -> Poly {
    f.coeffs(v).into_iter().find(|c| !c.is_zero()).unwrap_or_else(Poly::zero)
}
/// Normalize: primitive integer coefficients, positive leading coefficient.
pub fn norm(p: &Poly) -> Poly {
    p.primitive().1
}
/// The sign of the constant and the normalized factors of a nonzero p, with multiplicities.
pub fn factor(p: &Poly) -> Res<(i32, Vec<(Poly, u32)>)> {
    let sign = p.lead().map_or(0, |(_, c)| c.num().signum());
    let vars: Vec<usize> = (0..p.nvars()).filter(|&v| p.has_var(v)).collect();
    let fs = match vars[..] {
        [] => vec![],
        // the budgeted integer routine
        [v] => {
            let z = crate::zpoly::ZPoly::from_rats(&p.univariate(v).unwrap());
            crate::zpoly::factor(&z)?.1.into_iter().map(|(f, k)| (norm(&Poly::from_univariate(&f.to_rats(), v)), k)).collect()
        }
        _ => {
            check_size(p)?;
            quod_poly::factor(p).1.into_iter().map(|(f, k)| (norm(&f), k)).collect()
        }
    };
    // normalized factors lead with positive coefficients, so the constant has p's sign
    Ok((sign, fs))
}
/// Refuse polynomials whose factorization (which has no budget of its own) could take long.
fn check_size(p: &Poly) -> Res<()> {
    let vars = (0..p.nvars()).filter(|&v| p.has_var(v)).count();
    let total: u64 = (0..p.nvars()).map(|v| p.degree(v).max(1) as u64).product::<u64>();
    if vars > 1 && (p.len() > 4000 || total > 100_000) {
        return crate::budget::unsupported("The polynomials involved are too large to factor within the limits.");
    }
    // The search goes through one variable, whose degree is a product of all the degrees, and the time was measured to grow
    // with its fourth power; beyond 400 it gives up by itself
    let v: Vec<u64> = (0..p.nvars()).map(|v| p.degree(v) as u64).filter(|d| *d > 0).collect();
    let d = v.iter().max().map_or(1, |d| d + 1);
    let top = v.iter().enumerate().fold(0u64, |a, (k, e)| a.saturating_add(e.saturating_mul(d.saturating_pow(k as u32))));
    spend(cost(p) * 16 + if p.len() > 1 { top.min(400).pow(4) / 8 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The search for factors cannot be stopped, so it is refused when the allowance does not cover it
    #[test]
    fn a_long_search_is_not_begun() {
        let p = x().add(&y()).pow(16).add(&x().mul(&y())).add(&k(1));
        assert!(crate::budget::with_budget(100_000_000, || factor(&p)).is_err());
        let q = x().add(&y()).mul(&x().sub(&y()));
        assert_eq!(crate::budget::with_budget(1_000_000, || factor(&q)).unwrap().1.len(), 2);
    }
    use quod_num::Rat;
    fn x() -> Poly {
        Poly::var(0)
    }
    fn y() -> Poly {
        Poly::var(1)
    }
    fn k(n: i64) -> Poly {
        Poly::constant(Rat::from(n))
    }
    #[test]
    fn resultants() {
        // res_y(x^2 + y^2 - 1, y - x) = 2x^2 - 1
        let r = resultant(&x().pow(2).add(&y().pow(2)).sub(&k(1)), &y().sub(&x()), 1).unwrap();
        assert_eq!(norm(&r), x().pow(2).scale(&Rat::from(2)).sub(&k(1)));
        // disc_y(y^2 + x) = -4x
        assert_eq!(discriminant(&y().pow(2).add(&x()), 1).unwrap(), x().scale(&Rat::from(-4)));
        // disc of a cubic y^3 + x y + 1: -4x^3 - 27
        let d = discriminant(&y().pow(3).add(&x().mul(&y())).add(&k(1)), 1).unwrap();
        assert_eq!(d, x().pow(3).scale(&Rat::from(-4)).sub(&k(27)));
    }
}
