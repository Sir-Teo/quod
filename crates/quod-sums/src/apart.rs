//! Partial fractions over the rationals (parameters allowed) and Hurwitz-zeta values.
use crate::rf::{con, Ctx, RF};
use crate::rsolve::solve_rf;
use crate::util::{self, add, div, mul, n as int, powi, sqrt, sub, sym};
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{factor, Poly};

/// num(v)/q(v)^power with deg num < deg q; `num` lowest coefficient first.
#[derive(Clone, Debug)]
pub struct Piece {
    pub q: Poly,
    pub power: u32,
    pub num: Vec<RF>,
}
impl Piece {
    /// For a linear q: c/(v + a)^power as (a, c).
    pub fn linear(&self, v: usize) -> Option<(RF, RF)> {
        if self.q.degree(v) != 1 {
            return None;
        }
        let c = self.q.coeffs(v);
        let l: RF = c[1].clone().into();
        Some((RF::new(c[0].clone(), c[1].clone()), self.num[0].div(&l.powi(self.power as i64)?)?))
    }
}
/// r = polynomial part (coefficients lowest first) + pieces.
pub fn apart(r: &RF, v: usize) -> Option<(Vec<RF>, Vec<Piece>)> {
    let (dn, dd) = (r.n.degree(v) as usize, r.d.degree(v) as usize);
    let dc: Vec<RF> = r.d.coeffs(v).into_iter().map(RF::from).collect();
    let mut nc: Vec<RF> = r.n.coeffs(v).into_iter().map(RF::from).collect();
    // long division
    let mut quo = vec![];
    if dn >= dd {
        quo = vec![RF::from(0); dn - dd + 1];
        for i in (0..=dn - dd).rev() {
            let c = nc[i + dd].div(&dc[dd])?;
            for j in 0..=dd {
                nc[i + j] = nc[i + j].sub(&c.mul(&dc[j]));
            }
            quo[i] = c;
        }
        nc.truncate(dd);
    }
    if dd == 0 {
        return Some((quo, vec![]));
    }
    if dd > 24 {
        return None;
    }
    nc.resize(dd, RF::from(0));
    let fs: Vec<(Poly, u32)> = factor(&r.d).1.into_iter().filter(|f| f.0.has_var(v)).collect();
    // Unknown numerators: coefficient comparison gives a square system.
    let mut cols: Vec<Vec<Poly>> = vec![];
    let mut keys = vec![];
    for (i, (q, e)) in fs.iter().enumerate() {
        for j in 1..=*e {
            let rest = r.d.div_exact(&q.pow(j))?;
            for t in 0..q.degree(v) {
                let mut c = rest.mul(&Poly::var_pow(v, t)).coeffs(v);
                c.resize(dd, Poly::zero());
                cols.push(c);
                keys.push((i, j, t as usize));
            }
        }
    }
    let m = (0..dd).map(|row| cols.iter().map(|c| RF::from(c[row].clone())).chain([nc[row].clone()]).collect()).collect();
    let x = solve_rf(m)?;
    let mut out: Vec<Piece> = vec![];
    for (k, x) in keys.iter().zip(x) {
        if k.2 == 0 {
            out.push(Piece { q: fs[k.0].0.clone(), power: k.1, num: vec![] });
        }
        out.last_mut().unwrap().num.push(x);
    }
    out.retain(|p| p.num.iter().any(|c| !c.is_zero()));
    Some((quo, out))
}

/// The constant term of the tail sum: sum_{j>=0} 1/(q+j)^m for m >= 2, and -digamma(q)
/// for m = 1 (differences of these are what convergent sums need).
/// Values at q with denominator 1, 2, 3, 4, 6 use Gauss's digamma theorem and the known
/// values of the Hurwitz zeta function.
pub fn tail(ctx: &Ctx, m: u32, q: &RF) -> Option<Expr> {
    let pi = sym("Pi");
    let one = Rat::one();
    if let Some(q) = q.constant() {
        // move q into (0, 1]
        let w = -((-&q).floor()) - quod_num::Int::ONE;
        let w = w.to_i64().filter(|w| w.abs() < 5000)?;
        let base = &q - &Rat::from(w);
        let mut fix = Rat::zero();
        for i in 0..w.abs() {
            let x = if w > 0 { &base + &Rat::from(i) } else { &q + &Rat::from(i) };
            if x.is_zero() {
                return None;
            }
            fix = fix + x.pow(-(m as i64));
        }
        // tail(q) = tail(base) -+ skipped terms
        let fix = Expr::rat(if w > 0 { -fix } else { fix });
        let log = |k: i64| util::call("Log", &[&int(k)]);
        let r = |a: i64, b: i64| Expr::frac(a, b);
        let g = sym("EulerGamma");
        let key = (base.num().to_i64()?, base.den().to_i64()?);
        let v = match (m, key) {
            (1, (1, 1)) => g,
            (1, (1, 2)) => add(&g, &mul(&int(2), &log(2))),
            (1, (p @ (1 | 2), 3)) => {
                let c = div(&pi, &mul(&int(2), &sqrt(&int(3))));
                util::sum(vec![g, mul(&int(if p == 1 { 1 } else { -1 }), &c), mul(&r(3, 2), &log(3))])
            }
            (1, (p @ (1 | 3), 4)) => util::sum(vec![g, mul(&r(if p == 1 { 1 } else { -1 }, 2), &pi), mul(&int(3), &log(2))]),
            (1, (p @ (1 | 5), 6)) => {
                let c = mul(&r(if p == 1 { 1 } else { -1 }, 2), &mul(&sqrt(&int(3)), &pi));
                util::sum(vec![g, c, mul(&int(2), &log(2)), mul(&r(3, 2), &log(3))])
            }
            (m, (1, 1)) => zeta(m as i64),
            (m, (1, 2)) => mul(&Expr::rat(Rat::from(2).pow(m as i64) - one), &zeta(m as i64)),
            (2, (p @ (1 | 3), 4)) => add(&powi(&pi, 2), &mul(&int(if p == 1 { 8 } else { -8 }), &sym("Catalan"))),
            (1, _) => util::neg(&util::call("PolyGamma", &[&int(0), &Expr::rat(base)])),
            (m, _) => util::call("Zeta", &[&int(m as i64), &Expr::rat(base)]),
        };
        return Some(add(&v, &fix));
    }
    let q = ctx.expr(q);
    Some(if m == 1 { util::neg(&util::call("PolyGamma", &[&int(0), &q])) } else { util::call("Zeta", &[&int(m as i64), &q]) })
}
/// Zeta(m), with Euler's value for even m.
pub fn zeta(m: i64) -> Expr {
    if m % 2 != 0 || m > 30 {
        return util::call("Zeta", &[&int(m)]);
    }
    // |B_m| (2 Pi)^m / (2 m!)
    let mut b = vec![Rat::one()];
    for i in 1..=m {
        let s = (0..i).fold(Rat::zero(), |s, j| s + Rat::from(util::binomial(i + 1, j)) * &b[j as usize]);
        b.push(-s / Rat::from(i + 1));
    }
    let c = b[m as usize].abs() * Rat::from(2).pow(m - 1) / Rat::from(quod_num::Int::factorial(m as u64));
    mul(&Expr::rat(c), &powi(&sym("Pi"), m))
}
/// sum over k >= lo of num/(k^2 + b k + c), when the numerator is a multiple of nothing odd:
/// only the even part has an elementary value. Returns None otherwise.
pub fn quadratic_tail(ctx: &Ctx, p: &Piece, v: usize, lo: i64) -> Option<Expr> {
    if p.power != 1 || p.q.degree(v) != 2 {
        return None;
    }
    let c = p.q.coeffs(v);
    let l: RF = c[2].clone().into();
    let b = RF::from(c[1].clone()).div(&l)?.constant()?;
    let c0 = RF::from(c[0].clone()).div(&l)?;
    let h = &b / &Rat::from(2); // centre: k + h
    let (n0, n1) = (p.num[0].div(&l)?, p.num[1].div(&l)?);
    if n0.sub(&n1.mul(&h.clone().into())) != n0 && !n1.is_zero() || !n1.is_zero() {
        return None;
    }
    let half = !h.is_int();
    if !(&h * &Rat::from(2)).is_int() {
        return None;
    }
    // w = c0 - h^2: sum of 1/((k+h)^2 + w)
    let w = c0.sub(&(&h * &h).into());
    let neg = w.constant().map_or(w.n.lead().is_some_and(|x| x.1.is_neg()), |c| c.is_neg());
    // every function below is even in a, so any square root will do
    let a = crate::sums::root_of(&ctx.expr(&if neg { w.neg() } else { w.clone() })).0;
    let pa = mul(&sym("Pi"), &a);
    // full sums from the centre: j = 0, 1, ... (half) or 1, 2, ... (whole)
    let full = match (half, neg) {
        (true, false) => div(&mul(&sym("Pi"), &util::call("Tanh", &[&pa])), &mul(&int(2), &a)),
        (true, true) => div(&mul(&sym("Pi"), &util::call("Tan", &[&pa])), &mul(&int(2), &a)),
        (false, false) => div(&sub(&mul(&pa, &util::call("Coth", &[&pa])), &int(1)), &mul(&int(2), &powi(&a, 2))),
        (false, true) => div(&sub(&int(1), &mul(&pa, &util::call("Cot", &[&pa]))), &mul(&int(2), &powi(&a, 2))),
    };
    // the sum starts at x = lo + h; the full sum starts at 1/2 or 1
    let start = if half { Rat::frac(1, 2) } else { Rat::one() };
    let x0 = &Rat::from(lo) + &h;
    let d = (&x0 - &start).to_i64()?;
    if d.abs() > 400 {
        return None;
    }
    let term = |x: &Rat| RF::from(1).div(&RF::from(x * x).add(&w));
    let mut fix = RF::from(0);
    for i in 0..d.abs() {
        let x = if d > 0 { &start + &Rat::from(i) } else { &x0 + &Rat::from(i) };
        fix = if d > 0 { fix.sub(&term(&x)?) } else { fix.add(&term(&x)?) };
    }
    let _ = con;
    Some(mul(&ctx.expr(&n0), &util::expand(&add(&full, &ctx.expr(&fix)))))
}
