//! Complex algebraic numbers: every root of a polynomial with rational coefficients, each held
//! as an irreducible polynomial plus a disk proven to contain exactly that root. Disks come
//! from approximate roots (Weierstrass-Durand-Kerner) and are proven with exact rational
//! arithmetic by the inclusion theorem: for approximations z_i of all n roots of a monic p,
//! the disks |z - z_i| <= n |p(z_i) / prod_{j != i} (z_i - z_j)| contain every root, and a disk
//! disjoint from the others holds exactly one (Braess-Hadeler; Carstensen, "Inclusion of the
//! roots of a polynomial based on Gerschgorin's theorem", 1991).
use crate::answer::*;
use crate::budget::{spend, unsupported, Res};
use crate::ex;
use crate::ralg::RealAlg;
use crate::zpoly::{factor, ZPoly};
use quod_expr::Expr;
use quod_num::{Int, Rat};

/// Gaussian rational.
#[derive(Clone, Debug, PartialEq)]
pub struct Cq(pub Rat, pub Rat);
impl Cq {
    fn add(&self, o: &Cq) -> Cq {
        Cq(&self.0 + &o.0, &self.1 + &o.1)
    }
    fn sub(&self, o: &Cq) -> Cq {
        Cq(&self.0 - &o.0, &self.1 - &o.1)
    }
    fn mul(&self, o: &Cq) -> Cq {
        Cq(&(&self.0 * &o.0) - &(&self.1 * &o.1), &(&self.0 * &o.1) + &(&self.1 * &o.0))
    }
    fn norm2(&self) -> Rat {
        &(&self.0 * &self.0) + &(&self.1 * &self.1)
    }
}
/// A root of an irreducible polynomial, inside a proven disk |z - center| <= sqrt(r2).
#[derive(Clone, Debug)]
pub struct ComplexRoot {
    pub minpoly: ZPoly,
    pub center: Cq,
    /// Squared radius.
    pub r2: Rat,
    /// The exact value when the root is real.
    pub real: Option<RealAlg>,
}
fn rat_of(x: f64) -> Rat {
    Rat::from_f64(x).unwrap_or_else(Rat::zero)
}
fn horner(p: &ZPoly, z: &Cq) -> Cq {
    let mut acc = Cq(Rat::zero(), Rat::zero());
    for c in p.0.iter().rev() {
        acc = acc.mul(z).add(&Cq(Rat::from(c.clone()), Rat::zero()));
    }
    acc
}
/// Round a rational to about `bits` bits after the point (keeps numbers small).
fn round(x: &Rat, bits: usize) -> Rat {
    let s = Int::from(1u64).shl(bits);
    let n = (x * &Rat::from(s.clone())).floor();
    &Rat::from(n) / &Rat::from(s)
}
/// Approximations of all roots of a squarefree polynomial, in f64.
fn approx_roots(p: &ZPoly) -> Res<Vec<(f64, f64)>> {
    let n = p.deg();
    let lc = p.lc().to_f64();
    let c: Vec<f64> = p.0.iter().map(|x| x.to_f64() / lc).collect();
    if c.iter().any(|x| !x.is_finite()) {
        return unsupported("The coefficients are too large for the root finder.");
    }
    let bound = 1.0 + c[..n].iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let mut z: Vec<(f64, f64)> = (0..n).map(|k| {
        let a = 2.0 * std::f64::consts::PI * (k as f64) / (n as f64) + 0.4;
        (bound * 0.9 * a.cos(), bound * 0.9 * a.sin())
    }).collect();
    let ev = |x: (f64, f64)| -> (f64, f64) {
        let mut acc = (0.0, 0.0);
        for k in (0..=n).rev() {
            acc = (acc.0 * x.0 - acc.1 * x.1 + c[k], acc.0 * x.1 + acc.1 * x.0);
        }
        acc
    };
    for _ in 0..500 {
        spend(n as u64 * n as u64 * 4)?;
        let mut delta = 0.0f64;
        for i in 0..n {
            let mut den = (1.0, 0.0);
            for j in 0..n {
                if i != j {
                    let d = (z[i].0 - z[j].0, z[i].1 - z[j].1);
                    den = (den.0 * d.0 - den.1 * d.1, den.0 * d.1 + den.1 * d.0);
                }
            }
            let num = ev(z[i]);
            let dd = den.0 * den.0 + den.1 * den.1;
            if dd == 0.0 {
                z[i].0 += 1e-3;
                continue;
            }
            let w = ((num.0 * den.0 + num.1 * den.1) / dd, (num.1 * den.0 - num.0 * den.1) / dd);
            z[i] = (z[i].0 - w.0, z[i].1 - w.1);
            delta = delta.max(w.0.abs() + w.1.abs());
        }
        if delta < 1e-15 * bound {
            break;
        }
    }
    Ok(z)
}
/// Proven disks for all roots of a squarefree p from approximations, or None if they overlap.
fn disks(p: &ZPoly, z: &[Cq]) -> Option<Vec<Rat>> {
    let n = z.len();
    let lc = Cq(Rat::from(p.lc()), Rat::zero());
    let mut r2 = vec![];
    for i in 0..n {
        let mut den = lc.clone();
        for j in 0..n {
            if i != j {
                den = den.mul(&z[i].sub(&z[j]));
            }
        }
        let d2 = den.norm2();
        if d2.is_zero() {
            return None;
        }
        let num2 = horner(p, &z[i]).norm2();
        // radius^2 = n^2 |p(z)|^2 / |den|^2
        r2.push(&(&Rat::from(Int::from((n * n) as u64)) * &num2) / &d2);
    }
    // pairwise disjoint: |zi - zj| > ri + rj  <=  |zi - zj|^2 > 2 (ri^2 + rj^2) is enough
    for i in 0..n {
        for j in i + 1..n {
            let d2 = z[i].sub(&z[j]).norm2();
            if d2 <= Rat::from(Int::from(2u64)) * (&r2[i] + &r2[j]) {
                return None;
            }
        }
    }
    Some(r2)
}
/// Newton refinement in exact Gaussian rationals, keeping `bits` bits.
fn newton(p: &ZPoly, z: &Cq, bits: usize) -> Cq {
    let dp = p.deriv();
    let f = horner(p, z);
    let d = horner(&dp, z);
    let n2 = d.norm2();
    if n2.is_zero() {
        return z.clone();
    }
    // f / d = f * conj(d) / |d|^2
    let q = f.mul(&Cq(d.0.clone(), -&d.1));
    let w = Cq(&q.0 / &n2, &q.1 / &n2);
    let r = z.sub(&w);
    Cq(round(&r.0, bits), round(&r.1, bits))
}
/// All complex roots of a squarefree irreducible polynomial with proven disks of radius below
/// 2^-bits.
fn roots_irreducible(p: &ZPoly, bits: usize) -> Res<Vec<ComplexRoot>> {
    let reals = RealAlg::roots(p)?;
    let n = p.deg();
    let za = approx_roots(p)?;
    let mut z: Vec<Cq> = za.iter().map(|&(a, b)| Cq(rat_of(a), rat_of(b))).collect();
    let mut prec = 60;
    let target = Rat::from(Int::from(1u64)) / Rat::from(Int::from(1u64).shl(2 * bits));
    for _ in 0..40 {
        spend((n * n * prec) as u64)?;
        if let Some(r2) = disks(p, &z) {
            if r2.iter().all(|r| *r < target) {
                // disks meeting the real line: as many as real roots means each holds one real
                // root (every real root lies in a disk that meets the line); match them in order
                let mut out: Vec<ComplexRoot> = z.into_iter().zip(r2).map(|(c, r)| ComplexRoot { minpoly: p.clone(), center: c, r2: r, real: None }).collect();
                let mut on: Vec<usize> = (0..out.len()).filter(|&i| &out[i].center.1 * &out[i].center.1 <= out[i].r2).collect();
                if on.len() != reals.len() {
                    prec = (prec * 2).min(bits * 2 + 64);
                    z = out.iter().map(|w| newton(p, &w.center, prec)).collect();
                    continue;
                }
                on.sort_by(|&i, &j| out[i].center.0.cmp(&out[j].center.0));
                for (k, &i) in on.iter().enumerate() {
                    out[i].real = Some(reals[k].0.clone());
                    out[i].center.1 = Rat::zero();
                }
                return Ok(out);
            }
        }
        prec = (prec * 2).min(bits * 2 + 64);
        z = z.iter().map(|w| newton(p, w, prec)).collect();
    }
    unsupported("Could not separate the complex roots within the limits.")
}
/// Every complex root of p (with multiplicity), sorted as Root objects are: real roots
/// increasing, then the others by real part, then imaginary part.
pub fn complex_roots(cs: &[Rat], bits: usize) -> Res<Vec<(ComplexRoot, u32)>> {
    let p = crate::univ::zpoly_signed(cs);
    if p.deg() == 0 {
        return Ok(vec![]);
    }
    let (_, fs) = factor(&p)?;
    let mut out = vec![];
    for (f, m) in fs {
        for r in roots_irreducible(&f, bits)? {
            out.push((r, m));
        }
    }
    out.sort_by(|a, b| {
        use std::cmp::Ordering::*;
        match (&a.0.real, &b.0.real) {
            (Some(x), Some(y)) => x.cmp(y),
            (Some(_), None) => Less,
            (None, Some(_)) => Greater,
            _ => a.0.center.0.cmp(&b.0.center.0).then(a.0.center.1.cmp(&b.0.center.1)),
        }
    });
    Ok(out)
}
impl ComplexRoot {
    /// A closed form: radicals for real roots and roots of quadratics, else a Root object.
    pub fn to_expr(&self, index: usize, whole: &ZPoly) -> Expr {
        if let Some(r) = &self.real {
            return crate::radical::to_expr(r);
        }
        let p = &self.minpoly;
        if p.deg() == 2 {
            let (a, b, c) = (Rat::from(p.0[2].clone()), Rat::from(p.0[1].clone()), Rat::from(p.0[0].clone()));
            let disc = &(&Rat::from(4) * &(&a * &c)) - &(&b * &b);
            let re = -&(&b / &(&Rat::from(2) * &a));
            let im = ex::mul(vec![ex::num(&Rat::from(1) / &(&Rat::from(2) * &a).abs()), ex::sqrt_rat(&disc)]);
            let s = if self.center.1.is_neg() { -1 } else { 1 };
            return ex::add(vec![ex::num(re), ex::mul(vec![Expr::from(s), Expr::sym("I"), im])]);
        }
        crate::radical::root_object(whole, index + 1)
    }
    /// Digits: real and imaginary parts to `n` significant digits, each correct up to the
    /// last digit shown (the disk is refined first).
    pub fn digits(&self, n: usize) -> Res<(String, String, Rat)> {
        let bits = (n as f64 * 3.33) as usize + 16;
        let mut z = self.center.clone();
        let mut prec = 64;
        loop {
            spend(1000)?;
            prec = (prec * 2).min(bits * 2 + 64);
            z = newton(&self.minpoly, &z, prec);
            if prec >= bits * 2 {
                break;
            }
        }
        // a proven radius from the theorem needs all roots: recompute them at this precision
        let all = roots_irreducible(&self.minpoly, bits)?;
        let me = all.into_iter().min_by(|a, b| a.center.sub(&z).norm2().cmp(&b.center.sub(&z).norm2())).unwrap();
        let f = |x: &Rat| -> String { crate::ralg::RealAlg::rat(x.clone()).digits(n) };
        Ok((f(&me.center.0), f(&me.center.1), me.r2))
    }
    pub fn approx(&self) -> (f64, f64) {
        (self.center.0.to_f64(), self.center.1.to_f64())
    }
}
/// Reduce over the complexes: one polynomial equation in one variable (possibly with
/// conditions x != a).
pub fn reduce_complex(e: &Expr, vars: &[Expr]) -> Answer {
    match inner(e, vars) {
        Ok(a) => a,
        Err(r) => Answer::from_refusal(r),
    }
}
fn inner(e: &Expr, vars: &[Expr]) -> Res<Answer> {
    if vars.len() != 1 {
        return unsupported("Over the complexes only one polynomial equation in one variable is solved.");
    }
    let x = &vars[0];
    let (lhs, rhs) = match e.args_of("Equal") {
        Some([a, b]) => (a.clone(), b.clone()),
        _ => return unsupported("Over the complexes only a single polynomial equation is solved."),
    };
    let cs = crate::formula::univariate_coeffs(&ex::sub(&lhs, &rhs), x)?;
    if cs.iter().all(|c| c.is_zero()) {
        let mut a = Answer::refused("");
        a.status = Status::Exact;
        a.result = Expr::bool(true);
        a.reason = "Both sides are the same polynomial, so every complex number is a solution.".into();
        return Ok(a);
    }
    let p = crate::univ::zpoly_signed(&cs);
    let rs = complex_roots(&cs, 40)?;
    let mut alts = vec![];
    let cert = Certificate { method: "factoring, exact real roots, and proven disks for the others".into(), ..Default::default() };
    let pf = p.squarefree_part()?;
    for (seen, (r, _)) in rs.iter().enumerate() {
        let ex_ = r.to_expr(seen, &pf);
        alts.push(Expr::call("Equal", vec![x.clone(), ex_]));
    }
    let mut a = Answer::refused("");
    a.status = Status::Exact;
    a.result = ex::or(alts);
    a.reason = format!(
        "A polynomial of degree {} has exactly that many complex roots counted with multiplicity; each listed root is exact (a formula or a Root object pinned down by a proven disk).",
        p.deg()
    );
    a.certificate = cert;
    a.certificate.statement = Some(e.clone());
    Ok(a)
}
