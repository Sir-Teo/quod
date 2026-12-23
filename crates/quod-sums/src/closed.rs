//! Turn a ratio y(n+1)/y(n) into a readable closed form with factorials and binomials.
use crate::hyper::{gamma_expr, slopes, Fac, Term, Value, N};
use crate::rf::{con, Ctx, RF};
use crate::util::{self, n as int};
use quod_expr::Expr;
use quod_num::{Int, Rat};
use quod_poly::Poly;

/// y with y(n+1)/y(n) = ratio and y(n1) = start. The ratio must have no zero or pole at
/// whole n >= n1. `None` if a factor is not linear in n.
pub fn from_ratio(ctx: &Ctx, ratio: &Fac, n1: i64, start: &Value) -> Option<Expr> {
    let n = Poly::var(N);
    let mut t = Term::one(); // product of powers and Gammas, up to a constant
    let mut rat = Fac::one();
    t.power_rf(&Poly::constant(ratio.c.clone()).into(), &n);
    // Gamma(n + f)^e, f in (0, 1] when numeric
    let mut num: Vec<(Rat, i64)> = vec![];
    let mut par: Vec<(Poly, i64)> = vec![];
    let mut parts = ratio.f.clone();
    // q(n + j)/q(n) with q not linear telescopes into a polynomial
    for i in 0..parts.len() {
        for k in 0..parts.len() {
            let ((p, a), (q, b)) = (parts[i].clone(), parts[k].clone());
            let d = p.degree(N);
            if d < 2 || q.degree(N) != d || a <= 0 || b >= 0 {
                continue;
            }
            let (pc, qc) = (p.coeffs(N), q.coeffs(N));
            let Some(l) = pc[d as usize].as_constant() else { continue };
            let Some(j) = pc[d as usize - 1].sub(&qc[d as usize - 1]).scale(&(Rat::from(d as i64) * l).recip()).as_constant().and_then(|j| j.to_i64()) else { continue };
            let at = |u: &Poly, by: i64| Fac { c: Rat::one(), f: vec![(u.clone(), 1)] }.shift(N, by);
            if j.abs() > 60 || at(&q, j) != at(&p, 0) {
                continue;
            }
            let m = a.min(-b);
            for t in 0..j.abs() {
                rat = rat.mul(&if j > 0 { at(&q, t) } else { at(&p, t) }.powi(m * j.signum()));
            }
            parts[i].1 -= m;
            parts[k].1 += m;
        }
    }
    parts.retain(|x| x.1 != 0);
    for (p, e) in &parts {
        match p.degree(N) {
            0 => {
                t.power_rf(&p.clone().into(), &n.scale(&Rat::from(*e)));
                continue;
            }
            1 => {}
            _ => return None,
        }
        let c = p.coeffs(N);
        let (a, f) = (c[1].clone(), RF::new(c[0].clone(), c[1].clone()));
        t.power_rf(&a.into(), &n.scale(&Rat::from(*e)));
        let f = f.poly()?.clone();
        let c = f.terms().find(|(m, _)| m.is_empty()).map_or(Rat::zero(), |x| x.1.clone());
        // Gamma(n + f) = Gamma(n + f - w) (n + f - w) ... (n + f - 1), numeric f reduced to (0, 1]
        let numeric = f.as_constant().is_some();
        let w = if numeric { -(-(&c)).floor() - Int::ONE } else if c.is_int() { c.num().clone() - Int::ONE } else { c.floor() };
        let w = if !numeric && f.lead()?.1.is_neg() { c.floor() } else { w };
        let w = w.to_i64().filter(|w| w.abs() < 200)?;
        let g = f.sub(&con(w));
        (0..w.max(0)).for_each(|i| rat.push(&n.add(&g).add(&con(i)), *e));
        (w.min(0)..0).for_each(|i| rat.push(&n.add(&g).add(&con(i)), -*e));
        match g.as_constant() {
            Some(g) => match num.iter_mut().find(|x| x.0 == g) {
                Some(x) => x.1 += e,
                None => num.push((g, *e)),
            },
            None => match par.iter_mut().find(|x| x.0 == g) {
                Some(x) => x.1 += e,
                None => par.push((g, *e)),
            },
        }
    }
    // Multiplication theorem: full sets of residues become (m n)!.
    let mut fac: Vec<(i64, i64)> = vec![]; // ((m n)!, exponent)
    let bump = |fac: &mut Vec<(i64, i64)>, m: i64, e: i64| match fac.iter_mut().find(|x| x.0 == m) {
        Some(x) => x.1 += e,
        None => fac.push((m, e)),
    };
    num.retain(|x| x.1 != 0);
    let gcd = |a: i64, b: i64| Int::from(a).gcd(&Int::from(b)).to_i64().unwrap();
    while let Some((g, e)) = num.iter().max_by(|a, b| a.0.den().cmp(b.0.den())).cloned() {
        let m = g.den().to_i64()?;
        if m == 1 {
            bump(&mut fac, 1, e);
            num.retain(|x| x.0 != g);
            continue;
        }
        let units: Vec<Rat> = (1..m).filter(|i| gcd(*i, m) == 1).map(|i| Rat::frac(i, m)).collect();
        let same = units.iter().all(|u| num.iter().any(|x| &x.0 == u && x.1.signum() == e.signum()));
        if m > 24 || !same {
            // no factorial form: keep Gamma(n + g)/Gamma(n1 + g)
            par.push((Poly::constant(g.clone()), e));
            num.retain(|x| x.0 != g);
            continue;
        }
        let k = units.iter().map(|u| num.iter().find(|x| &x.0 == u).unwrap().1.abs()).min()? * e.signum();
        // prod over all i/m (0 < i < m) of Gamma(n + i/m) ~ m^(-m n) (m n)!/n!
        num.iter_mut().filter(|x| units.contains(&x.0)).for_each(|x| x.1 -= k);
        bump(&mut fac, m, k);
        bump(&mut fac, 1, -k);
        t.power_rf(&con(m).into(), &n.scale(&Rat::from(-m * k)));
        for i in (1..m).filter(|i| gcd(*i, m) != 1) {
            let f = Rat::frac(i, m);
            match num.iter_mut().find(|x| x.0 == f) {
                Some(x) => x.1 -= k,
                None => num.push((f, -k)),
            }
        }
        num.retain(|x| x.1 != 0);
    }
    // Assemble: `shown` is the readable form, `whole` the same thing as a term.
    let mn = |m: i64| n.scale(&Rat::from(m));
    let mut shown: Vec<Expr> = vec![];
    let mut whole = Term { rat: rat.clone(), pows: vec![], gam: vec![] };
    let gam = |whole: &mut Term, u: &Poly, e: i64| {
        let mut one = Term::one();
        one.gam.push((u.clone(), e));
        *whole = whole.mul(&one);
    };
    for (m, e) in &fac {
        gam(&mut whole, &mn(*m).add(&con(1)), *e);
    }
    let get = |fac: &[(i64, i64)], m: i64| fac.iter().find(|x| x.0 == m).map_or(0, |x| x.1);
    // Falling powers of a parameter with (-1)^n and 1/n! read as binomials.
    let minus = t.pows.iter().position(|p| p.0 == con(-1));
    let mut sign = minus.is_some();
    for (g, e) in par.iter() {
        gam(&mut whole, &n.add(g), *e);
        gam(&mut whole, g, -*e);
        let free = g.lead()?.1.is_neg() && g.as_constant().is_none();
        if free && *e == 1 && get(&fac, 1) < 0 && sign {
            sign = false;
            bump(&mut fac, 1, 1);
            shown.push(util::call("Binomial", &[&ctx.poly_expr(&g.neg()), &ctx.vars[N]]));
        } else {
            shown.push(util::powi(&util::call("Pochhammer", &[&ctx.poly_expr(g), &ctx.vars[N]]), *e));
        }
    }
    if minus.is_some() && !sign {
        let p = minus?;
        let x = t.pows[p].1.clone();
        whole = whole.mul(&Term { rat: Fac::one(), pows: vec![(con(-1), x)], gam: vec![] });
        t.pows.remove(p);
    }
    fac.retain(|x| x.1 != 0);
    fac.sort();
    loop {
        // (m n)!/((a n)! (b n)!) with a + b = m
        let pick = fac.iter().rev().filter(|x| x.1 > 0).find_map(|x| {
            (1..=x.0 / 2).rev().find(|a| {
                let b = x.0 - a;
                if *a == b { get(&fac, *a) <= -2 } else { get(&fac, *a) < 0 && get(&fac, b) < 0 }
            }).map(|a| (x.0, a))
        });
        let Some((m, a)) = pick else { break };
        bump(&mut fac, m, -1);
        bump(&mut fac, a, 1);
        bump(&mut fac, m - a, 1);
        shown.push(util::call("Binomial", &[&ctx.poly_expr(&mn(m)), &ctx.poly_expr(&mn(a))]));
    }
    shown.extend(fac.iter().filter(|x| x.1 != 0).map(|(m, e)| util::powi(&gamma_expr(ctx, &mn(*m).add(&con(1))), *e)));
    whole = whole.mul(&t);
    let powers = powers_expr(ctx, &t)?;
    let c = start.over(&whole.eval(n1, 0)?);
    let (c, extra) = match c {
        Some(c) => (ctx.expr(&c), int(1)),
        None => (util::div(&start.expr(ctx), &whole.eval(n1, 0)?.expr(ctx)), int(1)),
    };
    let mut v = vec![c, extra, ctx.expr(&rat.rf()), powers];
    v.extend(shown);
    Some(util::product(v))
}
/// Powers sharing an exponent slope are merged: 2^(2n) 3^n is 12^n.
fn powers_expr(ctx: &Ctx, t: &Term) -> Option<Expr> {
    let n = &ctx.vars[N];
    let mut base = RF::from(1);
    let mut c = ctx.expr(&t.rat.rf());
    for (b, x) in &t.pows {
        let (s, _, rest) = slopes(x)?;
        base = base.mul(&RF::from(b.clone()).powi(s)?);
        if !rest.is_zero() {
            c = util::mul(&c, &util::pow(&ctx.poly_expr(b), &ctx.poly_expr(&rest)));
        }
    }
    // keep a parameter power apart from the numeric one
    let k = Rat::new(base.n.content().num().clone(), base.d.content().num().clone()) * Rat::new(base.d.content().den().clone(), base.n.content().den().clone());
    let k = if base.n.lead()?.1.is_neg() && base.constant().is_some() { -k } else { k };
    let rest = base.mul(&k.recip().into());
    let mut v = vec![c];
    let neg_one = k == Rat::from(-1);
    if neg_one || k.is_int() || !k.num().abs().is_one() {
        v.push(util::pow(&Expr::rat(k), n));
    } else {
        // (1/4)^n reads better as 4^(-n)
        let s = if k.is_neg() { util::pow(&int(-1), n) } else { int(1) };
        v.push(s);
        v.push(util::pow(&Expr::int(k.den().clone()), &util::neg(n)));
    }
    v.push(util::pow(&ctx.expr(&rest), n));
    Some(util::product(v))
}
