//! Candidates that are not elementary: error functions, exponential, sine and cosine
//! integrals, Fresnel integrals, polylogarithms, elliptic integrals, incomplete gamma. Each is
//! scaled so that its derivative already lies in the integrand's field.
use crate::linear::{Cand, Dk};
use crate::num;
use crate::ops::*;
use crate::pmint::at;
use crate::tower::*;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::Poly;

type Out<'a> = &'a mut dyn FnMut(Cand);
fn put(out: Out, expr: Expr, d: Elem) {
    if !d.is_zero() {
        out(Cand { expr, dk: Dk::E(d), own: vec![], special: true });
    }
}
fn neg_val(t: &Tower, e: &Elem) -> bool {
    let ex = t.expr(e);
    let empty = vec![];
    t.samples.iter().chain(std::iter::once(&empty)).find_map(|p| num::real(&ex, p)).is_some_and(|v| v < 0.0)
}
/// Constant c with g | (numerator of u - c), if any.
fn residue_const(t: &Tower, u: &Elem, g: &Poly) -> Option<Elem> {
    let v = (0..t.g.len()).find(|&i| !t.g[i].cst && g.has_var(i))?;
    if g.degree(v) == 1 {
        let c = g.coeffs(v);
        let r = t.div(&Elem::poly(c[0].clone()), &Elem::poly(c[1].clone())).ok()?.neg();
        let (n, d) = (at(t, &u.n, v, &r).ok()?, at(t, &u.d, v, &r).ok()?);
        if d.is_zero() {
            return None;
        }
        return t.div(&n, &d).ok().filter(|c| t.is_const(c));
    }
    // u = c + g * w, u polynomial in v
    let (un, gu) = (u.n.univariate(v)?, g.univariate(v)?);
    u.d.as_constant()?;
    let r = Poly::from_univariate(&un, v).divrem_uni(&Poly::from_univariate(&gu, v), v).1;
    r.as_constant().map(|c| Elem::rat(c / u.d.as_constant().unwrap()))
}
/// u = a v^2 + b v + c in some generator v (a square root counts as v when v^2 appears).
fn quadratics(t: &Tower, u: &Elem, on: &[bool]) -> Vec<(Elem, Expr, Elem, Elem, Elem)> {
    let mut out = vec![];
    for v in 0..t.g.len() {
        if t.g[v].cst || on.get(v) != Some(&true) {
            continue;
        }
        if let Kind::Root(2, r) = &t.g[v].kind {
            // u linear in the radicand: u = a r + c
            if let (Ok(du), Ok(dr)) = (t.d(u), t.d(r)) {
                if let Ok(a) = t.div(&du, &dr) {
                    if t.is_const(&a) && !a.is_zero() {
                        if let Some(c) = t.mul(&a, r).and_then(|w| t.sub(u, &w)).ok().filter(|c| t.is_const(c)) {
                            out.push((Elem::var(v), t.g[v].expr.clone(), a, Elem::int(0), c));
                        }
                    }
                }
            }
            continue;
        }
        if t.is_alg(v) || u.n.degree(v) != 2 || u.d.has_var(v) {
            continue;
        }
        let di = match t.make(Poly::one(), u.d.clone()) {
            Ok(d) => d,
            _ => continue,
        };
        let cs: Vec<Elem> = u.n.coeffs(v).iter().filter_map(|c| t.mul(&Elem::poly(c.clone()), &di).ok()).collect();
        if cs.len() == 3 && cs.iter().all(|c| t.is_const(c)) {
            out.push((Elem::var(v), t.g[v].expr.clone(), cs[2].clone(), cs[1].clone(), cs[0].clone()));
        }
    }
    out
}
pub fn candidates(t: &mut Tower, fe: &Elem, on: &[bool], facs: &[Poly], out: Out) -> R<()> {
    exponentials(t, fe, on, facs, out)?;
    trig(t, fe, on, facs, out)?;
    logs(t, fe, on, facs, out)?;
    polylogs(t, fe, on, facs, out)?;
    elliptic(t, fe, on, out)
}
/// Exponent vectors (over all e^... generators) present in the integrand.
fn characters(t: &Tower, fe: &Elem, on: &[bool]) -> Vec<(Elem, Elem)> {
    let ex: Vec<usize> = (0..on.len()).filter(|&i| on[i] && !t.g[i].cst && matches!(t.g[i].kind, Kind::Exp(..))).collect();
    let mut seen: Vec<Vec<i64>> = vec![];
    if ex.is_empty() {
        return vec![];
    }
    let md: Vec<i64> = ex.iter().map(|&i| fe.d.monomial_content().get(i).copied().unwrap_or(0) as i64).collect();
    for (m, _) in fe.n.terms() {
        let k: Vec<i64> = ex.iter().zip(&md).map(|(&i, d)| *m.get(i).unwrap_or(&0) as i64 - d).collect();
        if k.iter().any(|e| *e != 0) && !seen.contains(&k) {
            seen.push(k);
        }
    }
    let mut out = vec![];
    for k in seen {
        let r = (|| -> R<(Elem, Elem)> {
            let (mut u, mut th) = (Elem::int(0), Elem::int(1));
            for (&i, &e) in ex.iter().zip(&k) {
                if e != 0 {
                    let Kind::Exp(None, key) = &t.g[i].kind else { return Err(Stop::Unsupported) };
                    u = t.add(&u, &key.scale(&Rat::frac(e, t.g[i].l)))?;
                    th = t.mul(&th, &t.powi(&Elem::var(i), e)?)?;
                }
            }
            Ok((u, th))
        })();
        if let Ok(p) = r {
            out.push(p);
        }
    }
    out
}
fn exponentials(t: &mut Tower, fe: &Elem, on: &[bool], facs: &[Poly], out: Out) -> R<()> {
    let mut poles: Vec<Poly> = facs.to_vec();
    poles.truncate(8);
    for (u, th) in characters(t, fe, on).into_iter().take(6) {
        let ue = t.expr(&u);
        let du = t.d(&u)?;
        let mut cs = vec![];
        for g in &poles {
            if let Some(c) = residue_const(t, &u, g) {
                if !cs.contains(&c) {
                    cs.push(c);
                }
            }
        }
        if u.d.as_constant().is_none() && !cs.iter().any(|c: &Elem| c.is_zero()) {
            cs.push(Elem::int(0));
        }
        for c in cs {
            // e^c Ei(u - c): derivative u' e^u/(u - c)
            let v = t.sub(&u, &c)?;
            if v.is_zero() {
                continue;
            }
            let ce = t.expr(&c);
            let e = mul(&exp(&ce), &f("ExpIntegralEi", &expr_sub(t, &v, &ue, &ce)));
            put(out, e, t.div(&t.mul(&du, &th)?, &v)?);
        }
        for (v, ve, a, b, c) in quadratics(t, &u, on) {
            // a v^2 + b v + c = a (v + b/2a)^2 + c - b^2/4a
            let h = t.div(&b, &a)?.scale(&Rat::frac(1, 2));
            let k = t.sub(&c, &t.mul(&t.mul(&h, &h)?, &a)?)?;
            let neg_a = neg_val(t, &a);
            let am = t.expr(&if neg_a { a.neg() } else { a.clone() });
            let r = sqrt(&am);
            let arg = add(&mul(&r, &ve), &crate::pretty::expand_consts(&mul(&r, &t.expr(&h))));
            let e = times(vec![q(1, 2), sqrt(&s("Pi")), powi(&r, -1), exp(&t.expr(&k)), f(if neg_a { "Erf" } else { "Erfi" }, &arg)]);
            put(out, e, t.mul(&t.d(&v)?, &th)?);
        }
        // x^m e^(a x^n) for n >= 3: -x^(m+1)/n (-a x^n)^(-s) Gamma[s, -a x^n], s = (m+1)/n
        if let (Some(c), None) = (u.n.univariate(0).filter(|_| u.d.as_constant().is_some()), u.as_rat()) {
            let n = c.len() - 1;
            if (3..=8).contains(&n) && c[..n].iter().all(|k| k.is_zero()) {
                let z = neg(&ue);
                for m in 0..n - 1 {
                    let sh = Expr::frac(m as i64 + 1, n as i64);
                    let e = times(vec![q(-1, n as i64), powi(&t.x, m as i64 + 1), pow(&z, &neg(&sh)), Expr::call("Gamma", vec![sh, z.clone()])]);
                    put(out, e, t.mul(&Elem::poly(Poly::var_pow(0, m as u32)), &th)?);
                }
            }
        }
        // a x^2 + b/x^2 and the like: u - c a perfect square for c = +-2 sqrt(ab)
        if let Some((a, b)) = laurent_pair(&u) {
            let sg = if a.is_neg() { -1 } else { 1 };
            let (a, b) = (a.abs(), &b * &Rat::from(sg));
            if !b.is_neg() {
                let (ra, rb) = (t.pow_rat(&Elem::rat(a), &Rat::frac(1, 2))?, t.pow_rat(&Elem::rat(b), &Rat::frac(1, 2))?);
                let xi = t.inv(&Elem::var(0))?;
                for s2 in [1i64, -1] {
                    let v = t.add(&t.mul(&ra, &Elem::var(0))?, &t.mul(&rb, &xi)?.scale(&Rat::from(s2)))?;
                    let k = t.mul(&ra, &rb)?.scale(&Rat::from(-2 * s2 * sg));
                    let e = times(vec![q(1, 2), sqrt(&s("Pi")), exp(&t.expr(&k)), f(if sg < 0 { "Erf" } else { "Erfi" }, &t.expr(&v))]);
                    put(out, e, t.mul(&t.d(&v)?, &th)?);
                }
            }
        }
    }
    Ok(())
}
fn expr_sub(t: &Tower, v: &Elem, ue: &Expr, ce: &Expr) -> Expr {
    if ce.is_int(0) { ue.clone() } else { t.factored(v) }
}
fn laurent_pair(u: &Elem) -> Option<(Rat, Rat)> {
    // (a x^4 + b)/(d x^2)
    let d = u.d.univariate(0)?;
    let n = u.n.univariate(0)?;
    if d.len() != 3 || !d[0].is_zero() || !d[1].is_zero() || n.len() != 5 || [1, 2, 3].iter().any(|&k: &usize| !n[k].is_zero()) || n[0].is_zero() {
        return None;
    }
    Some((&n[4] / &d[2], &n[0] / &d[2]))
}
fn trig(t: &mut Tower, fe: &Elem, on: &[bool], facs: &[Poly], out: Out) -> R<()> {
    // (angle, its sine, its cosine) for harmonics and for sums of two angles
    let mut angles: Vec<(Elem, Elem, Elem)> = vec![];
    let mut first: Vec<(Elem, Elem, Elem)> = vec![];
    for i in 0..on.len() {
        let Kind::Sin(key) = t.g[i].kind.clone() else { continue };
        if !on[i] || t.g[i].cst {
            continue;
        }
        let base = key.scale(&Rat::frac(1, t.g[i].l));
        let top = fe.n.terms().map(|(m, _)| m.get(i).unwrap_or(&0) + m.get(i + 1).unwrap_or(&0)).max().unwrap_or(0).min(6);
        let (s1, c1) = (Elem::var(i), Elem::var(i + 1));
        let mut sc = (Elem::int(0), Elem::int(1));
        for k in 1..=top as i64 {
            sc = (
                t.add(&t.mul(&sc.0, &c1)?, &t.mul(&sc.1, &s1)?)?,
                t.sub(&t.mul(&sc.1, &c1)?, &t.mul(&sc.0, &s1)?)?,
            );
            angles.push((base.scale(&Rat::from(k)), sc.0.clone(), sc.1.clone()));
            if k == 1 {
                first.push(angles.last().unwrap().clone());
            }
        }
    }
    for j in 0..first.len().min(3) {
        for k in 0..j {
            for sg in [1i64, -1] {
                let ((u, s1, c1), (v, s2, c2)) = (first[j].clone(), first[k].clone());
                let s2 = s2.scale(&Rat::from(sg));
                let w = t.add(&u, &v.scale(&Rat::from(sg)))?;
                let sn = t.add(&t.mul(&s1, &c2)?, &t.mul(&c1, &s2)?)?;
                angles.push((w, sn, t.sub(&t.mul(&c1, &c2)?, &t.mul(&s1, &s2)?)?));
            }
        }
    }
    for (u, sn, cn) in angles {
        let sc = (sn, cn);
        let ue = t.expr(&u);
        let du = t.d(&u)?;
        let mut cs = vec![];
        for g in facs.iter().take(8) {
            if let Some(c) = residue_const(t, &u, g) {
                if !cs.contains(&c) {
                    cs.push(c);
                }
            }
        }
        if u.d.as_constant().is_none() && !cs.iter().any(|c: &Elem| c.is_zero()) {
            cs.push(Elem::int(0));
        }
        for c in cs {
            let v = t.sub(&u, &c)?;
            let ce = t.expr(&c);
            let ve = expr_sub(t, &v, &ue, &ce);
            let (si, ci) = (f("SinIntegral", &ve), f("CosIntegral", &ve));
            let l = t.div(&du, &v)?;
            let (s0, c0) = if c.is_zero() { (i_(0), i_(1)) } else { (f("Sin", &ce), f("Cos", &ce)) };
            put(out, add(&mul(&c0, &si), &mul(&s0, &ci)), t.mul(&l, &sc.0)?);
            put(out, sub(&mul(&c0, &ci), &mul(&s0, &si)), t.mul(&l, &sc.1)?);
        }
        for (v, ve, a, b, c) in quadratics(t, &u, on) {
            // u = a w^2 + k0, w = v + b/2a; Fresnel argument w sqrt(2|a|/Pi)
            let h = t.div(&b, &a)?.scale(&Rat::frac(1, 2));
            let k0 = t.sub(&c, &t.mul(&t.mul(&h, &h)?, &a)?)?;
            let neg_a = neg_val(t, &a);
            let am = t.expr(&if neg_a { a.neg() } else { a.clone() });
            let r = mul(&sqrt(&mul(&i_(2), &am)), &pow(&s("Pi"), &q(-1, 2)));
            let arg = mul(&r, &add(&ve, &t.expr(&h)));
            let (fs, fc) = (f("FresnelS", &arg), f("FresnelC", &arg));
            let fs = if neg_a { neg(&fs) } else { fs };
            let ke = t.expr(&k0);
            let (s0, c0) = if k0.is_zero() { (i_(0), i_(1)) } else { (f("Sin", &ke), f("Cos", &ke)) };
            let dv = t.d(&v)?;
            let ri = powi(&r, -1);
            put(out, mul(&ri, &add(&mul(&c0, &fs), &mul(&s0, &fc))), t.mul(&dv, &sc.0)?);
            put(out, mul(&ri, &sub(&mul(&c0, &fc), &mul(&s0, &fs))), t.mul(&dv, &sc.1)?);
        }
    }
    Ok(())
}

fn i_(n: i64) -> Expr {
    i(n)
}
/// u^k/log(u): the exponential integral in disguise.
fn logs(t: &mut Tower, fe: &Elem, on: &[bool], facs: &[Poly], out: Out) -> R<()> {
    for i in 0..on.len() {
        let Kind::Log(u) = t.g[i].kind.clone() else { continue };
        if !on[i] || t.g[i].cst {
            continue;
        }
        for g in facs {
            // factor L - c
            if g.degree(i) != 1 {
                continue;
            }
            let cs = g.coeffs(i);
            let Ok(c) = t.div(&Elem::poly(cs[0].clone()), &Elem::poly(cs[1].clone())) else { continue };
            if !t.is_const(&c) {
                continue;
            }
            let c = c.neg();
            let dl = t.d(&Elem::var(i))?;
            let v = t.sub(&Elem::var(i), &c)?;
            let base = t.div(&dl, &v)?;
            let ub = t.pow_rat(&u, &Rat::one())?;
            // u may itself be a square of a radical: allow half powers when a root of u exists
            let half = t.radicals().iter().any(|&r| matches!(&t.g[r].kind, Kind::Root(2, a) if *a == u));
            let hi = fe.n.degree(0) as i64 + 2;
            let ks: Vec<Rat> = (-4..=hi.min(8)).filter(|k| *k != 0).map(Rat::from).chain(if half { vec![Rat::frac(1, 2), Rat::frac(3, 2), Rat::frac(-1, 2)] } else { vec![] }).collect();
            for k in ks {
                let p = if k.is_int() { t.powi(&ub, k.to_i64().unwrap())? } else { t.pow_rat(&u, &k)? };
                let ce = t.expr(&c);
                let e = if k.is_one() && c.is_zero() {
                    f("LogIntegral", &t.expr(&u))
                } else {
                    let ke = Expr::rat(k.clone());
                    mul(&exp(&mul(&ke, &ce)), &f("ExpIntegralEi", &mul(&ke, &t.expr(&v))))
                };
                put(out, e, t.mul(&base, &p)?);
            }
        }
    }
    Ok(())
}
/// Pairs (l, E) with E = e^l, and the integrals of l^n E l'/(E - c).
fn polylogs(t: &mut Tower, fe: &Elem, on: &[bool], facs: &[Poly], out: Out) -> R<()> {
    let li = |n: i64, z: &Expr| {
        if n == 1 { neg(&log(&sub(&i(1), z))) } else { Expr::call("PolyLog", vec![i(n), z.clone()]) }
    };
    // c as an element with an expression
    fn emit(t: &Tower, out: Out, li: &dyn Fn(i64, &Expr) -> Expr, l: &Elem, le: &Expr, e: &Elem, ee: &Expr, c: &Elem, top: u32, own: &[usize]) -> R<()> {
        let z = if c.as_rat().is_some_and(|r| r.is_one()) { ee.clone() } else { div(ee, &t.expr(c)) };
        let dl = t.d(l)?;
        let w = t.div(&t.mul(&dl, e)?, &t.sub(e, c)?)?;
        for n in 1..=top {
            let mut ex = vec![];
            let mut k = Rat::one();
            for j in 0..=n {
                ex.push(times(vec![Expr::rat(-&k), powi(le, (n - j) as i64), li(j as i64 + 1, &z)]));
                k = k * Rat::from(-((n - j) as i64));
            }
            let d = t.mul(&t.powi(l, n as i64)?, &w)?;
            if !d.is_zero() {
                out(Cand { expr: plus(ex), dk: Dk::E(d), own: own.to_vec(), special: true });
            }
        }
        Ok(())
    }
    for i in 0..on.len() {
        if !on[i] || t.g[i].cst {
            continue;
        }
        match t.g[i].kind.clone() {
            Kind::Log(u) => {
                let top = fe.n.degree(i).min(4);
                let (l, le, ue) = (Elem::var(i), t.g[i].expr.clone(), t.expr(&u));
                for g in facs {
                    for (c, own) in roots_of(t, g, &u)? {
                        if c.is_zero() || t.is_zero_diff(&u, &c) {
                            continue;
                        }
                        // For c > 0 prefer the dilogarithm that stays real for u > 0
                        if top == 1 && c.as_rat().is_some_and(|r| !r.is_neg()) {
                            let ce = t.expr(&c);
                            let z = sub(&s1(), &div(&ue, &ce));
                            let e = neg(&add(&Expr::call("PolyLog", vec![i_(2), z.clone()]), &i_(0)));
                            let lc = log(&ce);
                            let e = if lc.is_int(0) { e } else { add(&e, &mul(&lc, &log(&sub(&ue, &ce)))) };
                            let w = t.div(&t.d(&u)?, &t.sub(&u, &c)?)?;
                            out(Cand { expr: e, dk: Dk::E(t.mul(&l, &w)?), own, special: true });
                        } else {
                            emit(t, out, &li, &l, &le, &u, &ue, &c, top, &own)?;
                        }
                    }
                }
            }
            Kind::Exp(None, key) => {
                let base = key.scale(&Rat::frac(1, t.g[i].l));
                let top = t.weight(fe, &base).min(4);
                if top == 0 {
                    continue;
                }
                let (e, ee, le) = (Elem::var(i), t.g[i].expr.clone(), t.expr(&base));
                for g in facs {
                    for (c, own) in roots_of(t, g, &e)? {
                        if !c.is_zero() {
                            emit(t, out, &li, &base, &le, &e, &ee, &c, top, &own)?;
                        }
                    }
                }
            }
            Kind::Sin(key) => {
                let base = key.scale(&Rat::frac(1, t.g[i].l));
                let top = t.weight(fe, &base).min(4);
                let touched = facs.iter().any(|g| g.has_var(i));
                if top == 0 || !touched {
                    continue;
                }
                let j = t.imag();
                let ie = Elem::var(j);
                let e = t.add(&Elem::var(i + 1), &t.mul(&ie, &Elem::var(i))?)?;
                let l = t.mul(&ie, &base)?;
                let le = t.expr(&l);
                let ee = exp(&le);
                let e2 = t.mul(&e, &e)?;
                let l2 = l.scale(&Rat::from(2));
                let le2 = t.expr(&l2);
                for c in [Elem::int(1), Elem::int(-1)] {
                    emit(t, out, &li, &l2, &le2, &e2, &exp(&le2), &c, top, &[j])?;
                }
                // 1 +- sin, 1 +- cos, sin, cos vanish where E is a fourth root of 1
                for c in [Elem::int(1), Elem::int(-1), ie.clone(), ie.neg()] {
                    emit(t, out, &li, &l, &le, &e, &ee, &c, top, &[j])?;
                }
            }
            Kind::Prim(h @ ("ArcTan" | "ArcTanh"), u) if fe.n.degree(i) == 1 => {
                // atan(u)/u
                let ue = t.expr(&u);
                let j = if h == "ArcTan" { s("I") } else { i_(1) };
                let li2 = |z: Expr| Expr::call("PolyLog", vec![i_(2), z]);
                let (p, m) = (li2(mul(&j, &ue)), li2(neg(&mul(&j, &ue))));
                let e = times(vec![q(1, 2), powi(&j, -1), sub(&p, &m)]);
                let d = t.mul(&Elem::var(i), &t.div(&t.d(&u)?, &u)?)?;
                put(out, e, d);
            }
            _ => {}
        }
    }
    Ok(())
}
fn s1() -> Expr {
    i(1)
}
/// Constants c such that the factor g divides (numerator of) e - c, splitting quadratics.
fn roots_of(t: &mut Tower, g: &Poly, e: &Elem) -> R<Vec<(Elem, Vec<usize>)>> {
    let vs: Vec<usize> = (0..t.g.len()).filter(|&i| !t.g[i].cst && g.has_var(i)).collect();
    let [v] = vs[..] else { return Ok(vec![]) };
    let mut rs: Vec<(Elem, Vec<usize>)> = vec![];
    let cs: Vec<Elem> = g.coeffs(v).iter().map(|c| t.make(c.clone(), Poly::one())).collect::<R<_>>()?;
    if cs.len() == 2 {
        rs.push((t.div(&cs[0], &cs[1])?.neg(), vec![]));
    } else if cs.len() == 3 {
        let disc = t.sub(&t.mul(&cs[1], &cs[1])?, &t.mul(&cs[0], &cs[2])?.scale(&Rat::from(4)))?;
        let Ok(r) = t.pow_rat(&disc, &Rat::frac(1, 2)) else { return Ok(vec![]) };
        let own: Vec<usize> = (0..t.g.len()).filter(|&i| t.g[i].cst && t.is_alg(i) && r.has(i)).collect();
        for sg in [1, -1] {
            let z = t.div(&t.sub(&r.scale(&Rat::from(sg)), &cs[1])?, &cs[2].scale(&Rat::from(2)))?;
            rs.push((z, own.clone()));
        }
    }
    let mut out = vec![];
    for (r, own) in rs {
        let (Ok(n), Ok(d)) = (at(t, &e.n, v, &r), at(t, &e.d, v, &r)) else { continue };
        if !d.is_zero() {
            let c = t.div(&n, &d)?;
            if t.is_const(&c) {
                out.push((c, own));
            }
        }
    }
    Ok(out)
}
impl Tower {
    fn is_zero_diff(&self, a: &Elem, b: &Elem) -> bool {
        self.sub(a, b).map_or(true, |d| d.is_zero())
    }
    /// Degree of the integrand in x when `l` is a constant multiple of x + const.
    fn weight(&self, fe: &Elem, l: &Elem) -> u32 {
        match self.d(l) {
            Ok(d) if self.is_const(&d) => fe.n.degree(0),
            _ => 0,
        }
    }
}
/// Legendre forms for y^2 = quartic or cubic in x of even type, and for y^2 = a + b sin, cos.
fn elliptic(t: &mut Tower, fe: &Elem, on: &[bool], out: Out) -> R<()> {
    for y in t.radicals() {
        if on.get(y) != Some(&true) || !fe.has(y) {
            continue;
        }
        let Kind::Root(2, r) = t.g[y].kind.clone() else { continue };
        let ye = Elem::var(y);
        let yi = t.inv(&ye)?;
        let sy = crate::pmint::root_sign(t, y);
        let out: Out = &mut |c: Cand| out(Cand { expr: mul(&i(sy), &c.expr), ..c });
        let vs: Vec<usize> = (0..t.g.len()).filter(|&i| !t.g[i].cst && r.n.has_var(i)).collect();
        let cs = |v: usize| -> R<Vec<Elem>> { r.n.coeffs(v).iter().map(|c| t.make(c.clone(), r.d.clone())).collect() };
        if let [v] = vs[..] {
            let c = cs(v)?;
            match t.g[v].kind.clone() {
                Kind::X | Kind::Exp(..) | Kind::Log(_) | Kind::Prim(..) if c.len() == 5 && c[1].is_zero() && c[3].is_zero() => {
                    // C (1 - a v^2)(1 - b v^2): a, b roots of s^2 + (c2/C) s + c4/C
                    let k = c[0].clone();
                    if k.is_zero() {
                        continue;
                    }
                    let (p, m) = (t.div(&c[2], &k)?, t.div(&c[4], &k)?);
                    let disc = t.sub(&t.mul(&p, &p)?, &m.scale(&Rat::from(4)))?;
                    if neg_val(t, &disc) || neg_val(t, &k) {
                        continue;
                    }
                    let r = t.pow_rat(&disc, &Rat::frac(1, 2))?;
                    let h = Rat::frac(1, 2);
                    let (a, b) = (t.sub(&r, &p)?.scale(&h), t.sub(&r.neg(), &p)?.scale(&h));
                    // a >= b; need a > 0 so that sin(phi) = sqrt(a) v is real
                    if neg_val(t, &a) || a.is_zero() {
                        continue;
                    }
                    let own: Vec<usize> = (0..t.g.len()).filter(|&i| t.g[i].cst && t.is_alg(i) && r.has(i)).collect();
                    let cost = |e: &Elem| t.expr(e).leaves();
                    let (a, b) = if !neg_val(t, &b) && !b.is_zero() && cost(&b) < cost(&a) { (b, a) } else { (a, b) };
                    let ra = sqrt(&t.expr(&a));
                    let phi = f("ArcSin", &mul(&ra, &t.g[v].expr));
                    let mm = t.expr(&t.div(&b, &a)?);
                    let rk = sqrt(&t.expr(&k));
                    let dv = t.g[v].d.clone();
                    // F: 1/(sqrt a) ... with dF = sqrt(a) v'/sqrt((1-av^2)(1-bv^2)) = sqrt(aC) v'/y
                    let d = t.mul(&dv, &yi)?;
                    let sc = powi(&mul(&ra, &rk), -1);
                    out(Cand { expr: mul(&sc, &Expr::call("EllipticF", vec![phi.clone(), mm.clone()])), dk: Dk::E(d.clone()), own: own.clone(), special: true });
                    let v2 = Elem::poly(Poly::var_pow(v, 2));
                    let e = t.mul(&d, &t.sub(&Elem::int(1), &t.mul(&b, &v2)?)?)?;
                    out(Cand { expr: mul(&sc, &Expr::call("EllipticE", vec![phi, mm])), dk: Dk::E(e), own, special: true });
                }
                Kind::Sin(_) if c.len() <= 3 => {
                    let du = t.div(&t.g[v].d, &Elem::var(v + 1))?;
                    let ang = t.g[v].expr.args()[0].clone();
                    legendre(t, out, &c, &du, &ang, &ye, &yi, true)?;
                }
                Kind::Cos if c.len() == 2 => {
                    let du = t.div(&t.g[v].d, &Elem::var(v - 1))?.neg();
                    let ang = t.g[v].expr.args()[0].clone();
                    legendre(t, out, &c, &du, &ang, &ye, &yi, false)?;
                }
                _ => {}
            }
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn legendre(t: &Tower, out: Out, c: &[Elem], du: &Elem, ang: &Expr, y: &Elem, yi: &Elem, sine: bool) -> R<()> {
    let half = Rat::frac(1, 2);
    let (phi, m, k, sc) = if c.len() == 3 && c[1].is_zero() {
        // C (1 - m sin^2 u)
        (ang.clone(), t.div(&c[2], &c[0])?.neg(), c[0].clone(), Elem::int(1))
    } else if c.len() == 2 {
        // a + b cos u = (a + b)(1 - 2b/(a+b) sin^2(u/2)); sin u = cos(u - Pi/2)
        let (mut a, mut b) = (c[0].clone(), c[1].clone());
        let mut sh = i(0);
        if neg_val(t, &t.add(&a, &b)?) && a.is_zero() {
            return Ok(());
        }
        if neg_val(t, &b) && a.is_zero() {
            (a, b) = (a, b.neg());
            sh = s("Pi");
        }
        let k = t.add(&a, &b)?;
        if k.is_zero() {
            return Ok(());
        }
        let u = if sine { sub(ang, &mul(&q(1, 2), &s("Pi"))) } else { ang.clone() };
        (crate::pretty::expand_consts(&mul(&q(1, 2), &add(&u, &sh))), t.div(&b.scale(&Rat::from(2)), &k)?, k, Elem::rat(half))
    } else {
        return Ok(());
    };
    let rk = sqrt(&t.expr(&k));
    let me = t.expr(&m);
    let d = t.mul(du, &sc)?;
    put(out, mul(&powi(&rk, -1), &Expr::call("EllipticF", vec![phi.clone(), me.clone()])), t.mul(&d, yi)?);
    put(out, mul(&rk, &Expr::call("EllipticE", vec![phi, me])), t.mul(&d, y)?);
    Ok(())
}
/// C x^m (a + b x^n)^p as a hypergeometric function:
/// C a^p x^(m+1)/(m+1) 2F1(-p, k; k+1; -b x^n/a), k = (m+1)/n.
pub fn binomial(f: &Expr, x: &Expr) -> Option<Expr> {
    let (c, m, p, t1, t2) = crate::liouville::binomial_form(f, x)?;
    // expand about the end where the constant term is positive
    let (t1, t2) = if t1.0.is_neg() && !t2.0.is_neg() { (t2, t1) } else { (t1, t2) };
    let m = m + &t1.1 * &p;
    let n = &t2.1 - &t1.1;
    let m1 = m + Rat::one();
    if m1.is_zero() {
        return None;
    }
    let k = &m1 / &n;
    let z = mul(&Expr::rat(-(&t2.0 / &t1.0)), &pow(x, &Expr::rat(n)));
    let h = Expr::call("Hypergeometric2F1", vec![Expr::rat(-&p), Expr::rat(k.clone()), Expr::rat(k + Rat::one()), z]);
    Some(times(vec![c, pow(&Expr::rat(t1.0), &Expr::rat(p)), Expr::rat(m1.recip()), pow(x, &Expr::rat(m1)), h]))
}
