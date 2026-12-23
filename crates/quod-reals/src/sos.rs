//! Sum-of-squares certificates for univariate polynomials with rational coefficients:
//! p = sum w_i s_i^2 with rational w_i > 0 and rational polynomials s_i, verified by exact
//! expansion. Method: p = g^2 q (even multiplicities split off); q > 0 is written as
//! lc (A^2 + B^2) + (eps T + r) where A + iB approximates prod (x - z_k) over the roots in the
//! upper half plane, T = sum x^(2k), and the small remainder eps T + r is absorbed into
//! squares (x^(k+1) +- x^k)^2 term by term (Chevillard, Harrison, Joldes, Lauter, "Efficient
//! and accurate computation of upper bounds of approximation errors", 2011).
use crate::answer::*;
use crate::budget::{spend, unsupported, Res};
use crate::ralg::RealAlg;
use crate::zpoly::ZPoly;
use quod_expr::Expr;
use quod_num::Rat;

type Q = Vec<Rat>;
fn trim(mut a: Q) -> Q {
    while a.last().is_some_and(|c| c.is_zero()) {
        a.pop();
    }
    a
}
fn qadd(a: &Q, b: &Q) -> Q {
    let n = a.len().max(b.len());
    trim((0..n).map(|i| &a.get(i).cloned().unwrap_or_else(Rat::zero) + &b.get(i).cloned().unwrap_or_else(Rat::zero)).collect())
}
fn qscale(a: &Q, k: &Rat) -> Q {
    trim(a.iter().map(|c| c * k).collect())
}
fn qmul(a: &Q, b: &Q) -> Q {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut r = vec![Rat::zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            r[i + j] = &r[i + j] + &(x * y);
        }
    }
    trim(r)
}
/// A certificate p = sum w_i s_i^2.
#[derive(Clone, Debug)]
pub struct Sos {
    pub terms: Vec<(Rat, Q)>,
}
impl Sos {
    pub fn expand(&self) -> Q {
        self.terms.iter().fold(vec![], |acc, (w, s)| qadd(&acc, &qscale(&qmul(s, s), w)))
    }
    pub fn to_expr(&self, x: &Expr) -> Expr {
        crate::ex::add(self.terms.iter().map(|(w, s)| crate::ex::mul(vec![crate::ex::num(w.clone()), crate::ex::pow(&crate::ex::poly(s, x), Expr::from(2))])).collect())
    }
}
/// Exact re-check: the squares add up to p and every weight is positive.
pub fn check(p: &[Rat], s: &Sos) -> bool {
    s.terms.iter().all(|(w, _)| !w.is_neg() && !w.is_zero()) && s.expand() == trim(p.to_vec())
}
fn round(x: f64, bits: i32) -> Rat {
    let s = (2f64).powi(bits);
    Rat::from_f64((x * s).round() / s).unwrap_or_else(Rat::zero)
}
/// eps T + r as squares, if every even coefficient stays non-negative.
fn absorb(r: &Q, deg: usize) -> Option<Vec<(Rat, Q)>> {
    let mut even: Vec<Rat> = (0..=deg / 2).map(|k| r.get(2 * k).cloned().unwrap_or_else(Rat::zero)).collect();
    let mut out = vec![];
    for k in 0..deg / 2 {
        let c = r.get(2 * k + 1).cloned().unwrap_or_else(Rat::zero);
        if c.is_zero() {
            continue;
        }
        // c x^(2k+1) = |c|/2 (x^(k+1) + s x^k)^2 - |c|/2 x^(2k+2) - |c|/2 x^(2k)
        let h = &c.abs() / &Rat::from(2);
        let mut s = vec![Rat::zero(); k + 2];
        s[k + 1] = Rat::one();
        s[k] = if c.is_neg() { -Rat::one() } else { Rat::one() };
        out.push((h.clone(), s));
        even[k] = &even[k] - &h;
        even[k + 1] = &even[k + 1] - &h;
    }
    if r.len() > deg + 1 || r.iter().enumerate().any(|(i, c)| i % 2 == 1 && i > deg && !c.is_zero()) {
        return None;
    }
    for (k, e) in even.iter().enumerate() {
        if e.is_neg() {
            return None;
        }
        if !e.is_zero() {
            let mut s = vec![Rat::zero(); k + 1];
            s[k] = Rat::one();
            out.push((e.clone(), s));
        }
    }
    Some(out)
}
/// A certificate for a polynomial positive on the whole line (no real roots, positive lead).
fn positive(q: &Q) -> Res<Option<Sos>> {
    let n = q.len() - 1;
    if n == 0 {
        return Ok(Some(Sos { terms: vec![(q[0].clone(), vec![Rat::one()])] }));
    }
    if n == 2 {
        // a (x + b/(2a))^2 + (c - b^2/(4a))
        let (c, b, a) = (&q[0], &q[1], &q[2]);
        let h = b / &(&Rat::from(2) * a);
        let rest = c - &(&(b * b) / &(&Rat::from(4) * a));
        let mut terms = vec![(a.clone(), vec![h, Rat::one()])];
        if !rest.is_zero() {
            terms.push((rest, vec![Rat::one()]));
        }
        return Ok(Some(Sos { terms }));
    }
    if q.iter().enumerate().all(|(i, c)| if i % 2 == 1 { c.is_zero() } else { !c.is_neg() }) {
        let terms = q.iter().enumerate().filter(|(i, c)| i % 2 == 0 && !c.is_zero()).map(|(i, c)| {
            let mut s = vec![Rat::zero(); i / 2 + 1];
            s[i / 2] = Rat::one();
            (c.clone(), s)
        }).collect();
        return Ok(Some(Sos { terms }));
    }
    let t: Q = (0..=n).map(|i| if i % 2 == 0 { Rat::one() } else { Rat::zero() }).collect();
    let qmin = {
        // a lower bound on q over the line would be ideal; use the size of q's coefficients
        let m = q.iter().fold(0f64, |m, c| m.max(c.to_f64().abs()));
        m.max(1e-300)
    };
    for e in 1..40 {
        let eps = Rat::from_f64(qmin * (2f64).powi(-(e * 2))).unwrap_or_else(Rat::zero);
        let qe = qadd(q, &qscale(&t, &-&eps));
        let ze = ZPoly::from_rats(&qe);
        if qe.len() != q.len() || qe.last().unwrap().is_neg() {
            continue;
        }
        if crate::zpoly::sturm_count(&crate::zpoly::sturm(&ze), None, None) != 0 {
            continue;
        }
        let lc = qe.last().unwrap().clone();
        let monic: Vec<Rat> = qe.iter().map(|c| c / &lc).collect();
        let zp = crate::zpoly::ZPoly::from_rats(&monic);
        let roots = approx(&zp)?;
        let upper: Vec<(f64, f64)> = roots.into_iter().filter(|z| z.1 > 0.0).collect();
        if upper.len() * 2 != n {
            continue;
        }
        // prod (x - z_k) in f64 complex
        let mut pr: Vec<(f64, f64)> = vec![(1.0, 0.0)];
        for z in &upper {
            let mut nx = vec![(0.0, 0.0); pr.len() + 1];
            for (i, c) in pr.iter().enumerate() {
                nx[i + 1].0 += c.0;
                nx[i + 1].1 += c.1;
                nx[i].0 -= c.0 * z.0 - c.1 * z.1;
                nx[i].1 -= c.0 * z.1 + c.1 * z.0;
            }
            pr = nx;
        }
        for bits in [20, 30, 40, 52] {
            spend((n * n * 20) as u64)?;
            let a: Q = trim(pr.iter().map(|c| round(c.0, bits)).collect());
            let b: Q = trim(pr.iter().map(|c| round(c.1, bits)).collect());
            let main = qscale(&qadd(&qmul(&a, &a), &qmul(&b, &b)), &lc);
            let r = qadd(q, &qscale(&main, &-Rat::one()));
            // r = eps T + (qe - main)
            if let Some(mut sq) = absorb(&r, n) {
                let mut terms = vec![(lc.clone(), a), (lc.clone(), b)];
                terms.retain(|(_, s)| !s.is_empty());
                terms.append(&mut sq);
                // merge equal squares
                let mut merged: Vec<(Rat, Q)> = vec![];
                for (w, p) in terms {
                    match merged.iter_mut().find(|(_, s)| *s == p) {
                        Some(m) => m.0 = &m.0 + &w,
                        None => merged.push((w, p)),
                    }
                }
                let s = Sos { terms: merged };
                if check(q, &s) {
                    return Ok(Some(s));
                }
            }
        }
    }
    Ok(None)
}
fn approx(p: &ZPoly) -> Res<Vec<(f64, f64)>> {
    let cs = p.to_rats();
    let rs = crate::complex::complex_roots(&cs, 30)?;
    Ok(rs.iter().map(|(r, _)| r.approx()).collect())
}
/// Outcome of a nonnegativity question for a polynomial in one variable.
pub enum Nonneg {
    /// p >= 0 everywhere, with an exact certificate.
    Yes(Sos),
    /// p is negative at this point.
    No(Rat),
}
/// Decide p >= 0 on the whole line and return a certificate either way.
pub fn nonneg(p: &[Rat]) -> Res<Nonneg> {
    let p = trim(p.to_vec());
    if p.is_empty() {
        return Ok(Nonneg::Yes(Sos { terms: vec![] }));
    }
    let zp = crate::univ::zpoly_signed(&p);
    let scale = &p[p.len() - 1] / &Rat::from(zp.lc());
    // a point where p < 0, from the exact real roots
    let roots = RealAlg::roots(&zp)?;
    let rv: Vec<RealAlg> = roots.iter().map(|(r, _)| r.clone()).collect();
    let pts: Vec<Rat> = (0..=rv.len()).map(|i| crate::univ::sample_between(if i > 0 { rv.get(i - 1) } else { None }, rv.get(i))).collect();
    for x in pts {
        let v = &zp.eval(&x) * &scale;
        if v.is_neg() {
            return Ok(Nonneg::No(x));
        }
    }
    // p = g^2 q with q free of real roots
    let (_, fs) = crate::zpoly::factor(&zp)?;
    let mut g: Q = vec![Rat::one()];
    let mut q: Q = vec![Rat::one()];
    for (f, m) in fs {
        let fr = f.to_rats();
        for _ in 0..m / 2 {
            g = qmul(&g, &fr);
        }
        if m % 2 == 1 {
            q = qmul(&q, &fr);
        }
    }
    // the constant that makes p = g^2 q exact
    let k = p.last().unwrap() / qmul(&qmul(&g, &g), &q).last().unwrap();
    q = qscale(&q, &k);
    if k.is_neg() {
        return unsupported("Internal error: sign analysis disagrees.");
    }
    let Some(s) = positive(&q)? else { return unsupported("The polynomial is nonnegative (proved by its real roots), but no rational sum of squares was found within the limits.") };
    let terms = s.terms.into_iter().map(|(w, t)| (w, qmul(&t, &g))).collect();
    let s = Sos { terms };
    if !check(&p, &s) {
        return unsupported("Internal error: the sum of squares does not add up.");
    }
    Ok(Nonneg::Yes(s))
}
/// An Answer for "is p >= 0 for all real x": True with the squares, or False with a point.
pub fn prove_nonneg(e: &Expr, x: &Expr) -> Answer {
    let run = || -> Res<Answer> {
        let cs = crate::formula::univariate_coeffs(e, x)?;
        let mut a = Answer::refused("");
        a.status = Status::Exact;
        match nonneg(&cs)? {
            Nonneg::Yes(s) => {
                a.result = Expr::bool(true);
                a.reason = "It is a sum of squares of polynomials with positive weights, and the identity was checked exactly.".into();
                a.certificate.identities.push((e.clone(), s.to_expr(x)));
                a.certificate.method = "sum of squares".into();
                a.extra.push(("squares".into(), s.to_expr(x)));
            }
            Nonneg::No(pt) => {
                a.result = Expr::bool(false);
                a.reason = "It is negative at the point shown.".into();
                a.counterexample = Some(vec![(x.clone(), RealAlg::rat(pt))]);
                a.certificate.method = "a point where it is negative".into();
            }
        }
        Ok(a)
    };
    guarded(|| run().unwrap_or_else(Answer::from_refusal))
}
