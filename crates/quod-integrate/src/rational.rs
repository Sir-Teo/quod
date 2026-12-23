//! Rational functions with rational coefficients, always solved: partial fractions, Hermite
//! reduction, then the parallel ansatz where logarithms and arctangents suffice, Rioboo's
//! arctangents when Lazard-Rioboo-Trager finds rational residues, and a sum over roots
//! otherwise. (Bronstein, Symbolic Integration I, ch. 2.)
use crate::ops::*;
use crate::pmint::{attempt, Options};
use crate::tower::*;
use quod_expr::{Expr, Node};
use quod_num::Rat;
use quod_poly::Poly;

fn rem(a: &Poly, p: &Poly) -> Poly {
    a.divrem_uni(p, 0).1
}
/// f in Q(x) as polynomial part and (numerator, prime, power) parts.
fn split(t: &Tower, f: &Elem) -> Option<(Poly, Vec<(Poly, Poly, u32)>)> {
    let (q, r) = f.n.divrem_uni(&f.d, 0);
    let fs = t.factor(&f.d).1;
    let mut out = vec![];
    for (p, e) in fs {
        let pe = p.pow(e);
        let other = f.d.div_exact(&pe)?;
        let (_, inv) = if other.as_constant().is_some() { (Poly::zero(), Poly::constant(other.as_constant()?.recip())) } else { pe.bezout_uni(&other, 0)? };
        out.push((rem(&r.mul(&inv), &pe), p, e));
    }
    Some((q, out))
}
fn pe(p: &Poly, x: &Expr) -> Expr {
    plus(p.terms().map(|(m, c)| mul(&Expr::rat(c.clone()), &powi(x, m.first().copied().unwrap_or(0) as i64))).collect())
}
pub fn integrate(t: &mut Tower, f: &Elem) -> R<Option<Expr>> {
    let x = t.x.clone();
    if (1..f.n.nvars().max(f.d.nvars())).any(|i| f.has(i)) {
        return Ok(None);
    }
    let Some((q, parts)) = split(t, f) else { return Ok(None) };
    let anti = |p: &Poly| plus(p.terms().map(|(m, c)| { let k = m.first().copied().unwrap_or(0) as i64 + 1; mul(&Expr::rat(c / &Rat::from(k)), &powi(&x, k)) }).collect());
    let mut out = vec![anti(&q)];
    for (mut n, p, mut e) in parts {
        let piece = t.make(n.clone(), p.pow(e))?;
        let o = Options { excess: 1, extra_den: 0, specials: false };
        if let Ok(Some(r)) = attempt(t, &piece, &o, &mut false) {
            out.push(r.f);
            continue;
        }
        // Hermite: n/p^e with a p + b p' = 1
        t.fuel.spend(500 * (p.degree(0) as usize).pow(2))?;
        let Some((a, b)) = p.bezout_uni(&p.derivative(0), 0) else { return Ok(None) };
        let mut extra = Poly::zero();
        while e > 1 {
            let nb = rem(&n.mul(&b), &p);
            // n = na p + nb p'
            let Some(na) = n.sub(&nb.mul(&p.derivative(0))).div_exact(&p) else { return Ok(None) };
            let k = Rat::frac(1, e as i64 - 1);
            out.push(times(vec![Expr::rat(-&k), pe(&nb, &x), powi(&pe(&p, &x), 1 - e as i64)]));
            n = na.add(&nb.derivative(0).scale(&k));
            e -= 1;
        }
        let _ = a;
        let (quo, r) = n.divrem_uni(&p, 0);
        extra = extra.add(&quo);
        out.push(anti(&extra));
        if r.is_zero() {
            continue;
        }
        let easy = t.make(r.clone(), p.clone())?;
        if let Ok(Some(s)) = attempt(t, &easy, &Options { excess: 1, extra_den: 0, specials: false }, &mut false) {
            out.push(s.f);
            continue;
        }
        if let Some(s) = rioboo(&r, &p, &x) {
            out.push(s);
            continue;
        }
        if p.degree(0) > 60 {
            return Ok(None); // the exact check of so long a root sum would take too long
        }
        out.push(root_sum(&r, &p, &x));
    }
    Ok(Some(plus(out)))
}
/// sum over p(#) = 0 of n(#)/p'(#) Log[x - #]
fn root_sum(n: &Poly, p: &Poly, x: &Expr) -> Expr {
    let sl = Expr::call("Slot", vec![i(1)]);
    let g = div(&pe(n, &sl), &pe(&p.derivative(0), &sl));
    Expr::call(
        "RootSum",
        vec![
            Expr::call("Function", vec![pe(p, &sl)]),
            Expr::call("Function", vec![mul(&g, &log(&sub(x, &sl)))]),
        ],
    )
}
/// The derivative of a RootSum of the shape above, computed exactly from power sums of the
/// roots (Newton's identities), so it is a check independent of how the sum was found.
pub fn root_sum_derivative(e: &Expr, x: &Expr) -> Option<Expr> {
    let [pf, gf] = e.args_of("RootSum")? else { return None };
    let sl = Expr::call("Slot", vec![i(1)]);
    let v = s("\u{1}r");
    let body = |f: &Expr| f.args_of("Function").and_then(|a| a.first()).map(|b| subst(b, &sl, &v));
    let (p, g) = (body(pf)?, body(gf)?);
    // g = h(#) Log[x - #]
    let l = log(&sub(x, &v));
    let h = match g.args_of("Times") {
        Some(a) if a.contains(&l) => times(a.iter().filter(|t| **t != l).cloned().collect()),
        _ if g == l => i(1),
        _ => return None,
    };
    if h.contains(x) {
        return None;
    }
    let p = uni(&p, &v)?;
    let h = {
        // h = a(#)/b(#) reduced modulo p
        let (mut a, mut b) = (Poly::one(), Poly::one());
        for t in h.args_of("Times").map_or(vec![h.clone()], |v| v.to_vec()) {
            let (base, ex) = t.base_exp();
            match ex.as_i64()? {
                k if k > 0 => a = a.mul(&uni(&base, &v)?.pow(k as u32)),
                k => b = b.mul(&uni(&base, &v)?.pow(k.unsigned_abs() as u32)),
            }
        }
        let inv = if let Some(c) = b.as_constant() { Poly::constant(c.recip()) } else { p.bezout_uni(&b, 0)?.1 };
        rem(&a.mul(&inv), &p)
    };
    let n = p.degree(0) as usize;
    let c = p.univariate(0)?;
    // power sums of the roots
    let mut ps = vec![Rat::from(n as i64)];
    for k in 1..2 * n {
        let mut sm = Rat::zero();
        for j in 1..=k.min(n) {
            let a = &c[n - j] / &c[n];
            sm = sm - if j == k { a * Rat::from(k as i64) } else { a * &ps[k - j] };
        }
        ps.push(sm);
    }
    let trace = |q: &Poly| q.terms().map(|(m, c)| c * &ps[m.first().copied().unwrap_or(0) as usize]).fold(Rat::zero(), |a, b| a + b);
    // p(x)/(x - r) = sum_k x^k (c_(k+1) + c_(k+2) r + ...)
    let mut num = vec![];
    for k in 0..n {
        let q = Poly::from_univariate(&c[k + 1..], 0);
        num.push(mul(&Expr::rat(trace(&rem(&q.mul(&h), &p))), &powi(x, k as i64)));
    }
    Some(div(&plus(num), &pe(&p, x)))
}
pub fn uni(e: &Expr, v: &Expr) -> Option<Poly> {
    if e == v {
        return Some(Poly::var(0));
    }
    if let Some(r) = e.as_rat() {
        return Some(Poly::constant(r));
    }
    match (&**e, e.head_name()?) {
        (Node::Fn(_, a), "Plus") => a.iter().try_fold(Poly::zero(), |s, t| Some(s.add(&uni(t, v)?))),
        (Node::Fn(_, a), "Times") => a.iter().try_fold(Poly::one(), |s, t| Some(s.mul(&uni(t, v)?))),
        (Node::Fn(_, a), "Power") => {
            let k = a[1].as_i64().filter(|k| (0..200).contains(k))?;
            Some(uni(&a[0], v)?.pow(k as u32))
        }
        _ => None,
    }
}
/// When the residues of n/p are two conjugates: logarithms over a real quadratic field, or,
/// for u +- i v with rational u and v, a real logarithm and Rioboo's arctangents, which have
/// no spurious jumps.
fn rioboo(n: &Poly, p: &Poly, x: &Expr) -> Option<Expr> {
    let dp = p.derivative(0);
    let dg = p.degree(0);
    if dg % 2 == 1 || dg > 24 {
        return None;
    }
    // Residues are the roots of res_x(p, n - z p'), here a power of one quadratic. Its trace
    // and norm follow from traces of h = n/p' in Q[x]/(p).
    let h = rem(&n.mul(&p.bezout_uni(&dp, 0)?.1), p);
    let h2 = rem(&h.mul(&h), p);
    let tr = |q: &Poly| -> Option<Rat> {
        // trace = sum of diagonal entries of multiplication by q
        let mut s = Rat::zero();
        for k in 0..dg {
            let r = rem(&q.mul(&Poly::var_pow(0, k)), p);
            s = s + r.univariate(0)?.get(k as usize).cloned().unwrap_or(Rat::zero());
        }
        Some(s)
    };
    let d = Rat::from(dg as i64);
    let u = tr(&h)? / &d;
    let m2 = tr(&h2)? / &d; // u^2 - v^2
    let v2 = &u * &u - m2;
    if v2.is_zero() {
        return None;
    }
    let v = if v2.is_neg() { Rat::zero() } else { Rat::new(v2.num().root(2), v2.den().root(2)) };
    // residues u +- theta with theta^2 = delta; theta = i v when that is rational
    let square = &v * &v == v2;
    let (theta, delta) = if square { (v.clone(), Rat::from(-1)) } else { (Rat::one(), -&v2) };
    // (h - u)^2 = -v^2 must hold in the field, otherwise there are more residues
    let hu = h.sub(&Poly::constant(u.clone()));
    if !rem(&hu.mul(&hu).add(&Poly::constant(v2)), p).is_zero() {
        return None;
    }
    // gcd(p, n - (u + theta) p') = A + e B over Q(e), e^2 = delta
    type G = (Poly, Poly);
    let mulg = |a: &G, b: &G| -> G { (a.0.mul(&b.0).add(&a.1.mul(&b.1).scale(&delta)), a.0.mul(&b.1).add(&a.1.mul(&b.0))) };
    let deg = |a: &G| a.0.degree(0).max(a.1.degree(0));
    let zero = |a: &G| a.0.is_zero() && a.1.is_zero();
    let monic = |a: &G| -> Option<G> {
        let k = deg(a) as usize;
        let c = |q: &Poly| q.univariate(0).and_then(|v| v.get(k).cloned()).unwrap_or(Rat::zero());
        let (r, i) = (c(&a.0), c(&a.1));
        let nn = (&r * &r - &(&i * &i) * &delta).recip();
        Some(mulg(a, &(Poly::constant(r * &nn), Poly::constant(-(i * &nn)))))
    };
    let mut a: G = monic(&(p.clone(), Poly::zero()))?;
    let mut b: G = (n.sub(&dp.scale(&u)), dp.scale(&-&theta));
    while !zero(&b) {
        let bm = monic(&b)?;
        let mut r = a.clone();
        while !zero(&r) && deg(&r) >= deg(&bm) {
            let k = deg(&r) as usize;
            let c = |q: &Poly| Poly::var_pow(0, k as u32 - deg(&bm)).scale(&q.univariate(0).and_then(|v| v.get(k).cloned()).unwrap_or(Rat::zero()));
            let f: G = (c(&r.0), c(&r.1));
            let w = mulg(&bm, &f);
            r = (r.0.sub(&w.0), r.1.sub(&w.1));
        }
        (a, b) = (bm, r);
    }
    if a.1.is_zero() {
        return None;
    }
    let ue = Expr::rat(u.clone());
    if !square {
        let w = sqrt(&Expr::rat(delta.abs()));
        let (ae, be) = (pe(&a.0, x), mul(&w, &pe(&a.1, x)));
        return Some(if delta.is_neg() {
            add(&mul(&ue, &log(&pe(p, x))), &times(vec![i(2), w, f("ArcTan", &div(&ae, &be))]))
        } else {
            add(&mul(&add(&ue, &w), &log(&add(&ae, &be))), &mul(&sub(&ue, &w), &log(&sub(&ae, &be))))
        });
    }
    let mut out = vec![mul(&ue, &log(&pe(p, x)))];
    // LogToAtan(A, B): d/dx of the sum equals d/dx i log((A + i B)/(A - i B))
    let (mut aa, mut bb) = (a.0, a.1);
    for _ in 0..40 {
        if let Some(q) = aa.div_exact(&bb) {
            out.push(times(vec![i(2), Expr::rat(v.clone()), f("ArcTan", &pe(&q, x))]));
            return Some(plus(out));
        }
        if aa.degree(0) < bb.degree(0) {
            (aa, bb) = (bb.neg(), aa);
            continue;
        }
        // B D - A C = G
        let (d1, c1) = bb.bezout_uni(&aa.neg(), 0)?;
        out.push(times(vec![i(2), Expr::rat(v.clone()), f("ArcTan", &pe(&aa.mul(&d1).add(&bb.mul(&c1)), x))]));
        (aa, bb) = (d1, c1);
    }
    None
}
