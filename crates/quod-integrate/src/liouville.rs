//! Proofs that an integral is not elementary. Nothing here is a guess: every "yes" is a
//! theorem of Liouville type plus a finite linear system whose inconsistency is certified by
//! a nonzero minor modulo a prime (a minor that is nonzero mod p is nonzero over Q).
//!
//! * Exponentials: for rational r_i, u_i with distinct nonconstant u_i,
//!   int sum r_i e^(u_i) is elementary iff every R' + u_i' R = r_i has a rational solution
//!   (Liouville 1835; Rosenlicht, Amer. Math. Monthly 79, 1972). Sines and cosines are the
//!   case of imaginary u_i. With one logarithm or arctangent L on top the same holds with R
//!   a polynomial in L (Risch 1969; Bronstein, Symbolic Integration I, ch. 5).
//! * Logarithms: int sum a_j L^j is elementary iff d/dL of the integrand has an
//!   antiderivative in C(x)[L].
//! * Curves y^2 = p(x): a differential without residues is elementary iff it is exact.
//! * Binomials x^m (a + b x^n)^p: Chebyshev's theorem of 1853.
use crate::linear::*;
use crate::ops::*;
use crate::tower::*;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{Mono, Poly};

fn rational_in_x(t: &Tower, e: &Elem) -> bool {
    (1..t.g.len()).all(|i| t.g[i].cst || !e.has(i))
}
/// Every constant is a root of a rational number (roots of different primes and i are
/// linearly disjoint, Besicovitch 1940), except at most one known transcendental.
fn numeric_constants(t: &Tower, on: &[bool]) -> bool {
    let mut n = 0;
    for i in 0..on.len() {
        if on[i] && t.g[i].cst && t.is_alg(i) && !matches!(&t.g[i].kind, Kind::Root(_, r) if r.as_rat().is_some()) {
            return false;
        }
        if on[i] && t.g[i].cst && !t.is_alg(i) {
            let e = &t.g[i].expr;
            if !(e.is_sym("Pi") || e.is_sym("E") || e.args_of("Log").is_some_and(|a| a[0].as_int().is_some())) {
                return false;
            }
            n += 1;
        }
    }
    n <= 1
}
/// No rational combination of these functions is zero, so that exponentials with these
/// logarithmic derivatives are algebraically independent (Ax 1971 in this simple case).
fn independent(t: &Tower, us: &[Elem]) -> R<bool> {
    let d = us.iter().fold(Poly::one(), |a, u| a.mul(&u.d));
    let mut rows: Vec<Vec<(Mono, Rat)>> = vec![];
    for u in us {
        let v = t.mul(u, &Elem::poly(d.clone()))?;
        let Some(c) = v.d.as_constant() else { return Ok(false) };
        let mut row: Vec<(Mono, Rat)> = v.n.terms().map(|(m, k)| (m.clone(), k / &c)).collect();
        for r in &rows {
            let (m, k) = &r[0];
            let Some(j) = row.iter().position(|q| q.0 == *m) else { continue };
            let f = &row[j].1 / k;
            for (m, k) in r {
                let w = -(&f * k);
                match row.iter_mut().find(|q| q.0 == *m) {
                    Some(q) => q.1 = &q.1 + &w,
                    None => row.push((m.clone(), w)),
                }
            }
            row.retain(|q| !q.1.is_zero());
        }
        if row.is_empty() {
            return Ok(false);
        }
        rows.push(row);
    }
    Ok(true)
}
/// x^k for k <= top and x^i/p^e for the factors of den.
fn partial_basis(den: &Poly, top: i64) -> Vec<Elem> {
    let mut out: Vec<Elem> = (0..=top.max(-1)).map(|k| Elem::poly(Poly::var_pow(0, k as u32))).collect();
    for (p, e) in quod_poly::factor(den).1 {
        for k in 1..=e {
            for i in 0..p.degree(0) {
                out.push(Elem { n: Poly::var_pow(0, i), d: p.pow(k) });
            }
        }
    }
    out
}
fn inconsistent(t: &Tower, f: &Elem, basis: Vec<Elem>, on: &[bool]) -> R<bool> {
    let k0: Vec<usize> = (0..on.len()).filter(|&i| on[i] && t.g[i].cst && t.is_alg(i)).collect();
    let ab = alg_basis(t, &k0);
    if basis.len() * ab.len() > 500 || basis.is_empty() {
        return Ok(false);
    }
    let mut cols = vec![];
    for k in 0..basis.len() {
        for a in &ab {
            cols.push(Col { base: Base::Cand(k), alg: a.clone() });
        }
    }
    let cands: Vec<Cand> = basis.into_iter().map(|e| Cand { expr: i(0), dk: Dk::D(e), own: vec![], special: false }).collect();
    let den = Poly::one();
    let p = Problem { t, f, den: &den, cands: &cands, cols, on: on.to_vec() };
    let mut none = false;
    let r = p.solve(&mut none)?;
    Ok(r.is_none() && none)
}
/// A reason why int f dx is not elementary, or None if this module cannot tell.
pub fn prove(t: &Tower, f: &Elem) -> R<Option<String>> {
    let on = t.support(&[f]);
    if f.is_zero() || !numeric_constants(t, &on) {
        return Ok(None);
    }
    let live: Vec<usize> = (1..on.len()).filter(|&i| on[i] && !t.g[i].cst).collect();
    let mut roots = vec![];
    let (mut exps, mut pairs, mut prims) = (vec![], vec![], vec![]);
    for &i in &live {
        match &t.g[i].kind {
            Kind::Root(..) => roots.push(i),
            Kind::Exp(None, k) if rational_in_x(t, k) => exps.push(i),
            Kind::Exp(Some(b), k) if b.as_rat().is_some() && rational_in_x(t, k) => exps.push(i),
            Kind::Exp(..) => return tall_exponential(t, f, &live, i),
            Kind::Sin(k) if rational_in_x(t, k) => pairs.push(i),
            Kind::Cos => {}
            // the argument itself must be rational: log(e^x) has a rational derivative too,
            // but is not transcendental over C(x)
            Kind::Log(a) | Kind::Prim("ArcTan" | "ArcTanh" | "ArcCot", a) if rational_in_x(t, a) => prims.push(i),
            _ => return Ok(None),
        }
    }
    if !roots.is_empty() {
        return if roots.len() == 1 && live.len() == 1 { curve(t, f, roots[0], &on) } else { Ok(None) };
    }
    let imag = (0..on.len()).find(|&i| on[i] && t.imag_at() == Some(i));
    let mut us = [vec![], vec![]];
    for &i in exps.iter().chain(&pairs) {
        let osc = matches!(t.g[i].kind, Kind::Sin(_));
        let u = t.div(&t.g[i].d, &Elem::var(if osc { i + 1 } else { i }))?;
        if u.is_zero() || (1..u.d.nvars()).any(|j| u.has(j) && !t.g[j].cst) || imag.is_some_and(|j| u.has(j)) {
            return Ok(None);
        }
        us[osc as usize].push(u);
    }
    if !independent(t, &us[0])? || !independent(t, &us[1])? {
        return Ok(None);
    }
    if prims.len() > 1 || (exps.is_empty() && pairs.is_empty() && prims.is_empty()) {
        return Ok(None);
    }
    // The denominator may only involve x and monomials in the exponentials.
    let mc = f.d.monomial_content();
    let mut mono: Mono = vec![0; t.g.len()];
    for &i in &exps {
        mono[i] = mc.get(i).copied().unwrap_or(0);
    }
    let Some(dx) = f.d.div_exact(&Poly::term(mono.clone(), Rat::one())) else { return Ok(None) };
    if (1..dx.nvars()).any(|i| dx.has_var(i)) {
        return Ok(None);
    }
    // Average over the angles: the part of f without exponentials or oscillation.
    let mut f0 = Poly::zero();
    'term: for (m, c) in f.n.terms() {
        if exps.iter().any(|&i| *m.get(i).unwrap_or(&0) != mono[i]) {
            continue;
        }
        let (mut m, mut c) = (m.clone(), c.clone());
        m.resize(t.g.len(), 0);
        for &i in &pairs {
            let (a, b) = (m[i] as i64, m[i + 1] as i64);
            if a % 2 == 1 || b % 2 == 1 {
                continue 'term;
            }
            let dfac = |n: i64| (1..=n).rev().step_by(2).fold(Rat::one(), |r, k| r * Rat::from(k));
            c = c * dfac(a - 1) * dfac(b - 1) / dfac(a + b);
            m[i] = 0;
            m[i + 1] = 0;
        }
        f0 = f0.add(&Poly::term(m, c));
    }
    let f0 = t.make(f0, f.d.clone())?;
    let f1 = t.sub(f, &f0)?;
    let nl = prims.first().map_or(0, |&l| f.n.degree(l));
    let top = f.n.degree(0) as i64 - dx.degree(0) as i64 + 1;
    let coef = partial_basis(&dx, top.max(0));
    if !f1.is_zero() {
        // characters: exponent patterns of the exponentials times harmonics of each angle
        let mut pats: Vec<Vec<i64>> = vec![];
        for (m, _) in f1.n.terms() {
            let p: Vec<i64> = exps.iter().map(|&i| *m.get(i).unwrap_or(&0) as i64 - f1.d.monomial_content().get(i).copied().unwrap_or(0) as i64).collect();
            if !pats.contains(&p) {
                pats.push(p);
            }
        }
        let mut chars: Vec<(Elem, bool)> = vec![];
        for p in pats {
            let mut e = Elem::int(1);
            for (&i, &k) in exps.iter().zip(&p) {
                e = t.mul(&e, &t.powi(&Elem::var(i), k)?)?;
            }
            chars.push((e, p.iter().any(|k| *k != 0)));
        }
        for &i in &pairs {
            let hi = f1.n.terms().map(|(m, _)| m.get(i).unwrap_or(&0) + m.get(i + 1).unwrap_or(&0)).max().unwrap_or(0);
            let (s1, c1) = (Elem::var(i), Elem::var(i + 1));
            let mut hs = vec![(Elem::int(1), false)];
            let mut sc = (Elem::int(0), Elem::int(1));
            for _ in 0..hi {
                sc = (t.add(&t.mul(&sc.0, &c1)?, &t.mul(&sc.1, &s1)?)?, t.sub(&t.mul(&sc.1, &c1)?, &t.mul(&sc.0, &s1)?)?);
                hs.push((sc.0.clone(), true));
                hs.push((sc.1.clone(), true));
            }
            let mut next = vec![];
            for (a, x) in &chars {
                for (b, y) in &hs {
                    next.push((t.mul(a, b)?, *x || *y));
                }
            }
            chars = next;
        }
        let mut basis = vec![];
        for (e, moving) in chars.iter().filter(|c| c.1) {
            debug_assert!(moving);
            for c in &coef {
                for j in 0..=nl {
                    let l = prims.first().map_or(Elem::int(1), |&l| Elem::poly(Poly::var_pow(l, j)));
                    basis.push(t.mul(&t.mul(e, c)?, &l)?);
                }
            }
        }
        if inconsistent(t, &f1, basis, &on)? {
            let what = if pairs.is_empty() { "exponential" } else if exps.is_empty() { "oscillating" } else { "exponential and oscillating" };
            return Ok(Some(format!(
                "By Liouville's theorem an elementary antiderivative of the {what} part would have to be the same kind of function with rational coefficients, and the equations for those coefficients have no solution."
            )));
        }
    }
    if let (Some(&l), true) = (prims.first(), f0.n.degree(prims.first().copied().unwrap_or(0)) > 0) {
        let g = t.make(f0.n.derivative(l), f0.d.clone())?;
        let mut basis = vec![];
        for (k, c) in coef.iter().enumerate() {
            for j in 0..=nl {
                if k != 0 || j != 0 {
                    basis.push(t.mul(c, &Elem::poly(Poly::var_pow(l, j)))?);
                }
            }
        }
        if inconsistent(t, &g, basis, &on)? {
            return Ok(Some(format!(
                "By the Liouville-Risch theorem the coefficients of the powers of {} in an elementary antiderivative would have to be rational functions, and the equations for them have no solution.",
                t.g[l].expr
            )));
        }
    }
    Ok(None)
}
/// int r e^u where u' has degree q >= 1 in a logarithm L and r has degree < q in L: if R had
/// degree d then R' + u'R would have degree d + q > deg r, a contradiction (x^x is typical).
fn tall_exponential(t: &Tower, f: &Elem, live: &[usize], th: usize) -> R<Option<String>> {
    let Some(&l) = live.iter().find(|&&i| matches!(&t.g[i].kind, Kind::Log(a) if rational_in_x(t, a))) else { return Ok(None) };
    if live.iter().any(|&i| i != l && i != th) {
        return Ok(None);
    }
    let u = t.div(&t.g[th].d, &Elem::var(th))?;
    if u.has(th) || u.d.has_var(l) || f.d.has_var(l) || u.n.degree(l) == 0 {
        return Ok(None);
    }
    let e0 = f.d.monomial_content().get(th).copied().unwrap_or(0);
    let Some(rest) = f.d.div_exact(&Poly::var_pow(th, e0)) else { return Ok(None) };
    if rest.has_var(th) {
        return Ok(None);
    }
    for (e, c) in f.n.coeffs(th).iter().enumerate() {
        if e as u32 != e0 && !c.is_zero() && c.degree(l) < u.n.degree(l) {
            return Ok(Some(format!(
                "By Liouville's theorem an elementary antiderivative would be R {} with R rational in x and {}, but differentiating that always leaves a higher power of {} than the integrand has.",
                t.g[th].expr, t.g[l].expr, t.g[l].expr
            )));
        }
    }
    Ok(None)
}
/// f = A + C y on y^2 = p(x), deg p >= 3 squarefree.
fn curve(t: &Tower, f: &Elem, y: usize, on: &[bool]) -> R<Option<String>> {
    let Kind::Root(2, r) = &t.g[y].kind else { return Ok(None) };
    let Some(p) = r.n.univariate(0).filter(|_| r.d.is_one()) else { return Ok(None) };
    let n = p.len() - 1;
    if r.n.gcd(&r.n.derivative(0)).as_constant().is_none() {
        return Ok(None);
    }
    if !(3..=12).contains(&n) || (0..on.len()).any(|i| on[i] && t.g[i].cst && !t.is_alg(i)) {
        return Ok(None);
    }
    let cs = f.n.coeffs(y);
    let Some(c) = cs.get(1) else { return Ok(None) };
    let g1 = t.make(c.mul(&Poly::var(y)), f.d.clone())?;
    if (1..g1.d.nvars()).any(|i| g1.d.has_var(i)) {
        return Ok(None);
    }
    let genus = (n - 1) / 2;
    let hmax = if n % 2 == 1 { 2 * genus - 1 } else { 2 * genus };
    let k0: Vec<usize> = (0..on.len()).filter(|&i| on[i] && t.g[i].cst && t.is_alg(i)).collect();
    let ab = alg_basis(t, &k0);
    let ye = Elem::var(y);
    let yi = t.inv(&ye)?;
    let mut cands = vec![];
    let top = (g1.n.degree(0) as i64 - g1.d.degree(0) as i64 + 2).max(0);
    for b in partial_basis(&g1.d, top) {
        cands.push(Dk::D(t.mul(&b, &ye)?));
    }
    let nb = cands.len();
    for k in 0..=hmax {
        cands.push(Dk::E(t.mul(&Elem::poly(Poly::var_pow(0, k as u32)), &yi)?));
    }
    let cands: Vec<Cand> = cands.into_iter().map(|dk| Cand { expr: i(0), dk, own: vec![], special: false }).collect();
    if cands.len() * ab.len() > 300 {
        return Ok(None);
    }
    let mut cols = vec![];
    for k in 0..cands.len() {
        for a in &ab {
            cols.push(Col { base: Base::Cand(k), alg: a.clone() });
        }
    }
    let den = Poly::one();
    let pb = Problem { t, f: &g1, den: &den, cands: &cands, cols, on: on.to_vec() };
    let mut none = false;
    let Some(sol) = pb.solve(&mut none)? else { return Ok(None) };
    let mut h = vec![Elem::int(0); hmax + 1];
    let mut back = Elem::int(0);
    for (j, c) in sol {
        let col = &pb.cols[j];
        let c = t.mul(&c, &t.make(Poly::term(col.alg.clone(), Rat::one()), Poly::one())?)?;
        let Base::Cand(k) = col.base else { continue };
        let v = match &cands[k].dk {
            Dk::D(e) => t.d(e)?,
            Dk::E(e) => e.clone(),
            _ => continue,
        };
        back = t.add(&back, &t.mul(&c, &v)?)?;
        if k >= nb {
            h[k - nb] = t.add(&h[k - nb], &c)?;
        }
    }
    // The decomposition is checked exactly before anything is concluded from it.
    if !t.sub(&back, &g1)?.is_zero() || h.iter().all(|c| c.is_zero()) {
        return Ok(None);
    }
    if n % 2 == 0 {
        // residue at infinity: sum h_k s_(k-g), (p/(l x^n))^(-1/2) = sum s_m x^-m
        let l = &p[n];
        let q: Vec<Rat> = (0..=genus).map(|m| &p[n - m] / l).collect();
        let mut sr: Vec<Rat> = vec![Rat::one()];
        for m in 1..=genus {
            // S^2 Q = 1 and 2 Q S' + Q' S = 0 give m s_m = -sum_{k>=1} (m - k/2) q_k s_(m-k)
            let mut v = Rat::zero();
            for k in 1..=m {
                v = v - (Rat::from(m as i64) - Rat::frac(k as i64, 2)) * &q[k] * &sr[m - k];
            }
            sr.push(v / Rat::from(m as i64));
        }
        let mut res = Elem::int(0);
        for k in genus..=hmax {
            res = t.add(&res, &h[k].scale(&sr[k - genus]))?;
        }
        if !res.is_zero() {
            return Ok(None);
        }
    }
    Ok(Some(format!(
        "On the curve y^2 = {} (genus {genus}) the integrand differs from an exact derivative by a differential that has no residues and is not itself exact; by Liouville's theorem such an integral is never elementary.",
        t.poly_expr(&r.n)
    )))
}
/// f = c x^m (a1 x^n1 + a2 x^n2)^p as (c, m, p, (a1, n1), (a2, n2)), all but c rational.
#[allow(clippy::type_complexity)]
pub fn binomial_form(f: &Expr, x: &Expr) -> Option<(Expr, Rat, Rat, (Rat, Rat), (Rat, Rat))> {
    let fs = f.args_of("Times").map_or(vec![f.clone()], |v| v.to_vec());
    let (mut m, mut bin, mut c) = (Rat::zero(), None, vec![]);
    for u in &fs {
        if !u.contains(x) {
            c.push(u.clone());
            continue;
        }
        let (b, e) = u.base_exp();
        let e = e.as_rat()?;
        if b == *x {
            m = m + e;
        } else if bin.is_none() {
            bin = Some((b, e));
        } else {
            return None;
        }
    }
    let (b, p) = bin?;
    let [u, v] = b.args_of("Plus")? else { return None };
    let term = |t: &Expr| -> Option<(Rat, Rat)> {
        let (mut e, mut k) = (Rat::zero(), Rat::one());
        for w in t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec()) {
            let (b, n) = w.base_exp();
            if b == *x {
                e = e + n.as_rat()?;
            } else {
                k = k * w.as_rat()?;
            }
        }
        Some((k, e))
    };
    let (t1, t2) = (term(u)?, term(v)?);
    if t1.1 == t2.1 { None } else { Some((times(c), m, p, t1, t2)) }
}
/// Chebyshev: int x^m (a + b x^n)^p dx with rational m, n, p is elementary iff p, (m+1)/n or
/// (m+1)/n + p is an integer.
pub fn chebyshev(f: &Expr, x: &Expr) -> Option<String> {
    let (c, m, p, (_, n1), (_, n2)) = binomial_form(f, x)?;
    // a constant factor that is zero in disguise would make the integral trivial
    let env: Vec<(Expr, f64)> = c.variables().into_iter().enumerate().map(|(k, v)| (v, 0.7312 + 0.613 * k as f64)).collect();
    if !crate::num::eval(&c, &env).is_some_and(|v| v.finite() && v.abs() > 1e-9) {
        return None;
    }
    // pull x^(n1 p) out: x^(m + n1 p) (a + b x^(n2-n1))^p
    let m = m + &n1 * &p;
    let k = (m + Rat::one()) / (n2 - n1);
    if p.is_int() || k.is_int() || (&k + &p).is_int() {
        return None;
    }
    Some(format!(
        "Chebyshev's theorem: x^m (a + b x^n)^p has an elementary antiderivative only when p, (m+1)/n or (m+1)/n + p is a whole number; here they are {p}, {k} and {}.",
        &k + &p
    ))
}
