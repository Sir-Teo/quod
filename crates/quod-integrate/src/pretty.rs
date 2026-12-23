//! Turning field elements back into readable formulas. Only exact rewrites happen here.
use crate::ops::*;
use crate::tower::*;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{Mono, Poly};

fn fac_expr(t: &Tower, p: &Poly) -> Expr {
    t.factored(&Elem::poly(p.clone()))
}
/// n = q d + r in the variable v, d having a constant leading coefficient.
fn divide(n: &Poly, d: &Poly, v: usize) -> Option<(Poly, Poly)> {
    let k = d.degree(v);
    let l = d.coeffs(v).last()?.as_constant()?.recip();
    let (mut q, mut r) = (Poly::zero(), n.clone());
    while !r.is_zero() && r.degree(v) >= k {
        let c = r.coeffs(v).pop()?.scale(&l).mul(&Poly::var_pow(v, r.degree(v) - k));
        r = r.sub(&c.mul(d));
        q = q.add(&c);
    }
    Some((q, r))
}
/// A rational part in its shortest form: as it stands, with the polynomial part split off,
/// or with sin^2 written as 1 - cos^2.
pub fn rational(t: &Tower, r: &Elem) -> Expr {
    let mut best = grouped(t, r);
    for g in 0..t.g.len() {
        if t.g[g].cst || !matches!(t.g[g].kind, Kind::Sin(_) | Kind::Sinh(_)) || !r.has(g) && !r.has(g + 1) {
            continue;
        }
        let mut alts = vec![];
        if r.d.has_var(g) {
            if let Some((q, m)) = divide(&r.n, &r.d, g) {
                if !q.is_zero() {
                    if let Ok(m) = t.make(m, r.d.clone()) {
                        alts.push(add(&grouped(t, &Elem::poly(q)), &grouped(t, &m)));
                    }
                }
            }
        } else {
            let w = Poly::var_pow(g + 1, 2);
            let w = if matches!(t.g[g].kind, Kind::Sin(_)) { Poly::one().sub(&w) } else { w.sub(&Poly::one()) };
            let n = r.n.coeffs(g).iter().enumerate().fold(Poly::zero(), |a, (k, c)| a.add(&c.mul(&w.pow(k as u32 / 2)).mul(&Poly::var_pow(g, k as u32 % 2))));
            alts.push(grouped(t, &Elem { n, d: r.d.clone() }));
        }
        for a in alts {
            if a.leaves() < best.leaves() {
                best = a;
            }
        }
    }
    best
}
fn grouped(t: &Tower, r: &Elem) -> Expr {
    if r.is_zero() {
        return i(0);
    }
    let (mut n, mut d) = (r.n.clone(), r.d.clone());
    let mut front: Vec<Expr> = vec![];
    // y/(y^2) = 1/y for radicals, and cos/(1 - sin^2) = 1/cos
    for g in 0..t.g.len() {
        let rad = match &t.g[g].kind {
            Kind::Root(2, u) if u.d.is_one() && !t.g[g].cst => u.n.clone(),
            Kind::Cos | Kind::Cosh if !t.g[g].cst => t.relation(g).unwrap().1.n,
            _ => continue,
        };
        let mut k = 0;
        while let Some(q) = d.div_exact(&rad) {
            d = q;
            k -= 2;
        }
        let least = n.terms().map(|(m, _)| *m.get(g).unwrap_or(&0)).min().unwrap_or(0);
        if k < 0 && least > 0 {
            n = n.div_exact(&Poly::var_pow(g, least)).unwrap();
            k += least as i64;
        }
        if k != 0 {
            front.push(powi(&t.g[g].expr, k));
        }
    }
    let inner = |j: usize| t.g[j].cst && !t.is_alg(j) || matches!(t.g[j].kind, Kind::X);
    let mut gs: Vec<(Mono, Poly)> = vec![];
    for (m, c) in n.terms() {
        let key: Mono = m.iter().enumerate().map(|(j, e)| if inner(j) { 0 } else { *e }).collect();
        let co: Mono = m.iter().enumerate().map(|(j, e)| if inner(j) { *e } else { 0 }).collect();
        let key = Poly::term(key, Rat::one()).lead().unwrap().0.clone();
        let c = Poly::term(co, c.clone());
        match gs.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1 = g.1.add(&c),
            None => gs.push((key, c)),
        }
    }
    let mut parts: Vec<(Expr, Poly, Poly)> = vec![];
    for (k, c) in gs {
        let g = c.gcd(&d);
        let (a, b) = (c.div_exact(&g).unwrap_or(c.clone()), d.div_exact(&g).unwrap_or(d.clone()));
        parts.push((t.poly_expr(&Poly::term(k, Rat::one())), a, b));
    }
    let same = parts.len() > 1 && parts.iter().all(|p| p.2 == parts[0].2) && parts[0].2.as_constant().is_none();
    let term = |k: &Expr, a: &Poly| {
        let fe = fac_expr(t, a);
        let e = if k.is_int(1) && !same { t.poly_expr(a) } else { fe };
        mul(&e, k)
    };
    let body = if same {
        div(&plus(parts.iter().map(|(k, a, _)| term(k, a)).collect()), &fac_expr(t, &parts[0].2))
    } else {
        plus(
            parts
                .iter()
                .map(|(k, a, b)| if b.as_constant().is_some() { div(&term(k, a), &t.poly_expr(b)) } else { times(vec![fac_expr(t, a), k.clone(), powi(&fac_expr(t, b), -1)]) })
                .collect(),
        )
    };
    front.push(body);
    times(front)
}
/// Drop additive constants.
fn drop_consts(e: &Expr, x: &Expr) -> Expr {
    if let Some(a) = e.args_of("Plus") {
        return plus(a.iter().filter(|t| t.contains(x)).map(|t| drop_consts(t, x)).collect());
    }
    // c (a + b x) with a constant a
    if let Some(a) = e.args_of("Times") {
        if let Some(k) = a.iter().position(|t| t.args_of("Plus").is_some_and(|p| p.iter().any(|u| !u.contains(x)))) {
            if a.iter().enumerate().all(|(j, t)| j == k || !t.contains(x)) {
                let p = drop_consts(&a[k], x);
                return times(a.iter().enumerate().map(|(j, t)| if j == k { p.clone() } else { t.clone() }).collect());
            }
        }
    }
    e.clone()
}
/// Tidy an antiderivative. `sign` tells the sign of a real quantity when it is the same at
/// every sample point. Terms may change by (locally) constant amounts.
pub fn finish(e: &Expr, x: &Expr, sign: &dyn Fn(&Expr) -> Option<f64>) -> Expr {
    let joined = map(e, &|t| {
        let [_, k] = t.args_of("Power")? else { return None };
        let whole = k.args_of("Plus").filter(|a| a.iter().any(|u| u.any(&mut |w| w.args_of("Power").is_some_and(|p| p[1].as_rat().is_some_and(|r| r.is_neg())))))?;
        let r = crate::search::proper(k, x).filter(|r| whole.len() > 1 && r.leaves() < k.leaves())?;
        Some(pow(&t.args()[0], &r))
    });
    let e = tidy(&drop_consts(&joined, x));
    drop_consts(&logs(&e, x, sign), x)
}
/// Rational content of a sum, with the sign of its first term.
fn content(e: &Expr) -> Rat {
    let Some(a) = e.args_of("Plus") else { return Rat::one() };
    let (mut n, mut d) = (quod_num::Int::from(0), quod_num::Int::from(1));
    for t in a {
        let c = split_coef(t).0;
        n = n.gcd(c.num());
        d = d.lcm(c.den());
    }
    Rat::new(n, d)
}
/// Exact local rewrites that make a formula shorter (principal branches, all valid for
/// complex arguments, except that ArcTan[Tan[u]] = u drops a locally constant multiple of pi).
pub fn tidy(e: &Expr) -> Expr {
    map(e, &|t| {
        let h = t.head_name()?;
        if let Some([b, n]) = t.args_of("Power") {
            // sqrt(a + b sqrt c) = sqrt((a+r)/2) +- sqrt((a-r)/2), r^2 = a^2 - b^2 c
            if let (Some([u, v]), Some(r)) = (b.args_of("Plus"), n.as_rat()) {
                if r.den().to_i64() == Some(2) {
                    let (a, (c, w)) = (u.as_rat()?, split_coef(v));
                    let k = powi(&w, 2).as_rat()?;
                    let d = &a * &a - &(&c * &c) * &k;
                    let s = sqrt(&Expr::rat(d)).as_rat()?;
                    let hf = Rat::frac(1, 2);
                    let (p, m) = (&(&a + &s) * &hf, &(&a - &s) * &hf);
                    if p.is_neg() || m.is_neg() {
                        return None;
                    }
                    let y = mul(&i(if c.is_neg() { -1 } else { 1 }), &sqrt(&Expr::rat(m)));
                    let y = add(&sqrt(&Expr::rat(p)), &y);
                    return Some(pow(&y, &Expr::int(r.num().clone())));
                }
            }
            // (c u)^n with integer n
            if let Some(k) = n.as_i64() {
                let c = content(b);
                if !c.is_one() {
                    return Some(mul(&powi(&Expr::rat(c.clone()), k), &powi(&mul_in(b, &c.recip()), k)));
                }
            }
            return None;
        }
        if h == "Times" {
            let a = t.args();
            // one sum against constants: distribute if that is shorter
            let mut out: Vec<Expr> = vec![];
            let mut num = Rat::one();
            for u in a {
                let c = content(u);
                if c.is_one() {
                    out.push(u.clone());
                } else {
                    num = num * &c;
                    out.push(mul_in(u, &c.recip()));
                }
            }
            // sin^k/cos^k = tan^k
            for (sn, cs, tn) in [("Sin", "Cos", "Tan"), ("Sinh", "Cosh", "Tanh")] {
                for j in 0..out.len() {
                    let (b, k) = out[j].base_exp();
                    if b.head_name() != Some(sn) || !k.is_number() {
                        continue;
                    }
                    let want = pow(&f(cs, &b.args()[0]), &neg(&k));
                    if let Some(m) = out.iter().position(|u| *u == want) {
                        out[j] = pow(&f(tn, &b.args()[0]), &k);
                        out[m] = i(1);
                    }
                }
            }
            out.push(Expr::rat(num));
            let mut r = times(out);
            let d = expand_consts(&r);
            if d.leaves() < r.leaves() {
                r = d;
            }
            return if r == *t { None } else { Some(r) };
        }
        let [u] = t.args() else { return None };
        const ODD: &[&str] = &["ArcTan", "ArcSin", "ArcSinh", "ArcTanh", "Erf", "Erfi", "SinIntegral", "FresnelS", "FresnelC", "Sin", "Tan", "Sinh", "Tanh"];
        if ODD.contains(&h) && negative(u) {
            return Some(neg(&f(h, &negate(u))));
        }
        if h == "ArcTan" {
            // arctan(c/z) = const - arctan(z/c)
            let (mut n, mut d) = (vec![], vec![]);
            for t in u.args_of("Times").map_or(vec![u.clone()], |a| a.to_vec()) {
                let (b, k) = t.base_exp();
                if t.variables().is_empty() || k.as_rat().is_some_and(|k| k.is_neg()) {
                    d.push(pow(&b, &neg(&k)));
                } else {
                    n.push(t);
                }
            }
            if n.is_empty() && !u.variables().is_empty() {
                return Some(neg(&f(h, &times(d))));
            }
        }
        if matches!(h, "Cos" | "Cosh") && negative(u) {
            return Some(f(h, &negate(u)));
        }
        if matches!(h, "ArcTan" | "ArcSin" | "ArcSinh") {
            let d = expand_consts(u);
            if d.leaves() < u.leaves() {
                return Some(f(h, &d));
            }
        }
        let w = u.args().first().cloned();
        let one = i(1);
        let r = |sg: i64, w: &Expr, k: i64| pow(&add(&one, &mul(&i(sg), &powi(w, 2))), &q(k, 2));
        match (h, u.head_name(), w) {
            ("Sin", Some("ArcSin"), Some(w)) | ("Cos", Some("ArcCos"), Some(w)) | ("Tan", Some("ArcTan"), Some(w)) => Some(w),
            ("Sinh", Some("ArcSinh"), Some(w)) | ("Cosh", Some("ArcCosh"), Some(w)) | ("Tanh", Some("ArcTanh"), Some(w)) => Some(w),
            // up to locally constant amounts
            ("ArcTan", Some("Tan"), Some(w)) | ("ArcTanh", Some("Tanh"), Some(w)) | ("ArcSinh", Some("Sinh"), Some(w)) => Some(w),
            ("Cos", Some("ArcSin"), Some(w)) | ("Sin", Some("ArcCos"), Some(w)) => Some(r(-1, &w, 1)),
            ("Tan", Some("ArcSin"), Some(w)) => Some(mul(&w, &r(-1, &w, -1))),
            ("Tan", Some("ArcCos"), Some(w)) => Some(div(&r(-1, &w, 1), &w)),
            ("Sin", Some("ArcTan"), Some(w)) => Some(mul(&w, &r(1, &w, -1))),
            ("Cos", Some("ArcTan"), Some(w)) => Some(r(1, &w, -1)),
            ("Cosh", Some("ArcSinh"), Some(w)) => Some(r(1, &w, 1)),
            ("Tanh", Some("ArcSinh"), Some(w)) => Some(mul(&w, &r(1, &w, -1))),
            ("Sinh", Some("ArcTanh"), Some(w)) => Some(mul(&w, &r(-1, &w, -1))),
            ("Cosh", Some("ArcTanh"), Some(w)) => Some(r(-1, &w, -1)),
            _ => None,
        }
    })
}
/// c (a + b + ..) with the rational c multiplied in.
fn mul_in(e: &Expr, c: &Rat) -> Expr {
    match e.args_of("Plus") {
        Some(a) => plus(a.iter().map(|t| mul(&Expr::rat(c.clone()), t)).collect()),
        None => mul(&Expr::rat(c.clone()), e),
    }
}
pub fn negative(u: &Expr) -> bool {
    match u.args_of("Plus") {
        Some(a) => a.iter().filter(|t| split_coef(t).0.is_neg()).count() * 2 > a.len(),
        None => {
            split_coef(u).0.is_neg()
                || u.args_of("Times").is_some_and(|a| a.iter().any(|t| t.args_of("Plus").is_some_and(|p| p.iter().all(|t| split_coef(t).0.is_neg()))))
        }
    }
}
pub fn negate(u: &Expr) -> Expr {
    if let Some(a) = u.args_of("Times") {
        if let Some(k) = a.iter().position(|t| t.args_of("Plus").is_some_and(|p| p.iter().all(|t| split_coef(t).0.is_neg()))) {
            if !split_coef(u).0.is_neg() {
                return times(a.iter().enumerate().map(|(j, t)| if j == k { mul_in(t, &Rat::from(-1)) } else { t.clone() }).collect());
            }
        }
    }
    mul_in(u, &Rat::from(-1))
}
/// Real arguments for the logarithms where possible, no constant factors inside, and equal
/// irrational coefficients collected.
fn logs(e: &Expr, x: &Expr, sign: &dyn Fn(&Expr) -> Option<f64>) -> Expr {
    let ts = e.args_of("Plus").map_or(vec![e.clone()], |a| a.to_vec());
    let mut ls: Vec<(Expr, Expr)> = vec![]; // coefficient, argument
    let mut rest = vec![];
    let split = |t: &Expr| -> Option<(Expr, Expr)> {
        if let Some([u]) = t.args_of("Log") {
            return Some((i(1), u.clone()));
        }
        let a = t.args_of("Times")?;
        let k = a.iter().position(|t| t.contains(x))?;
        let [u] = a[k].args_of("Log")? else { return None };
        if a.iter().filter(|t| t.contains(x)).count() > 1 {
            return None;
        }
        Some((times(a.iter().enumerate().filter(|t| t.0 != k).map(|t| t.1.clone()).collect()), u.clone()))
    };
    for t in ts {
        if let Some(l) = split(&t) {
            ls.push(l);
            continue;
        }
        if let Some(a) = t.args_of("Times") {
            // c (Log a - Log b + ...)
            if let Some(k) = a.iter().position(|t| t.contains(x)) {
                if let (Some(p), 1) = (a[k].args_of("Plus"), a.iter().filter(|t| t.contains(x)).count()) {
                    let c = times(a.iter().enumerate().filter(|t| t.0 != k).map(|t| t.1.clone()).collect());
                    if let Some(v) = p.iter().map(&split).collect::<Option<Vec<_>>>() {
                        ls.extend(v.into_iter().map(|(b, u)| (mul(&c, &b), u)));
                        continue;
                    }
                }
            }
        }
        rest.push(t);
    }
    let mut groups: Vec<(Expr, Vec<Expr>)> = vec![];
    for (c, u) in ls {
        // constant factors only add constants
        let u = match u.args_of("Times") {
            Some(a) => times(a.iter().filter(|t| t.contains(x)).cloned().collect()),
            None => u,
        };
        let mut c0 = content(&u);
        if sign(&u).is_some_and(|v| v < 0.0) {
            c0 = -c0;
        }
        let u = if c0.is_one() { u } else { mul_in(&u, &c0.recip()) };
        let (r, w) = split_coef(&c);
        let (r, w) = if w.args_of("Plus").is_some() { (Rat::one(), c.clone()) } else { (r, w) };
        let t = mul(&Expr::rat(r), &log(&u));
        match groups.iter_mut().find(|g| g.0 == w) {
            Some(g) => g.1.push(t),
            None => groups.push((w, vec![t])),
        }
    }
    for (w, v) in groups {
        let p = plus(v);
        if w.is_int(1) {
            rest.push(p);
            continue;
        }
        let c = content(&p);
        rest.push(times(vec![Expr::rat(c.clone()), w, mul_in(&p, &c.recip())]));
    }
    plus(rest)
}
/// n/d without common rational or square root factors.
fn ratio(n: &Expr, d: &Expr) -> Expr {
    let clean = |n: &Expr, d: &Expr| {
        let (n, d) = (expand_consts(n), expand_consts(d));
        let g = |e: &Expr| if e.args_of("Plus").is_some() { content(e) } else { split_coef(e).0.abs() };
        let (a, b) = (g(&n), g(&d));
        let k = Rat::new(a.num().gcd(b.num()), a.den().lcm(b.den()));
        (mul_in(&n, &k.recip()), mul_in(&d, &k.recip()))
    };
    let (mut n, mut d) = clean(n, d);
    for r in [2i64, 3, 5, 6, 7, 10, 13] {
        let w = sqrt(&i(r));
        if n.contains(&w) && d.contains(&w) {
            let (a, b) = clean(&mul(&n, &w), &mul(&d, &w));
            if a.leaves() + b.leaves() < n.leaves() + d.leaves() {
                (n, d) = (a, b);
            }
        }
    }
    div(&n, &d)
}
/// ArcTan[(a Tan[u] + b)/c] jumps at every pole of the tangent although the integrand does
/// not. With A = c^2 - a^2 + b^2, B = 2ab, M = (a+c)^2 + b^2 and ac > 0 it equals, up to a
/// piecewise constant, u + ArcTan[(B cos 2u - A sin 2u)/(M + A cos 2u + B sin 2u)], whose
/// denominator is positive: M^2 - A^2 - B^2 = 4 a^2... > 0. (Compare Jeffrey, "Integration to
/// obtain expressions valid on domains of maximum extent", ISSAC 1993.)
pub fn continuous_tan(e: &Expr, x: &Expr, sign: &dyn Fn(&Expr) -> Option<f64>) -> Expr {
    map(e, &|t| {
        let [z] = t.args_of("ArcTan")? else { return None };
        let mut tan = None;
        z.any(&mut |s| {
            if s.head_name() == Some("Tan") && s.contains(x) {
                tan = Some(s.clone());
            }
            false
        });
        let tan = tan?;
        let v = s("\u{1}t");
        let w = subst(z, &tan, &v);
        if w.contains(x) {
            return None;
        }
        // linear in v?
        let b = subst(&w, &v, &i(0));
        let (a, b) = (tidy(&expand_consts(&diff(&w, &v)?)), tidy(&expand_consts(&b)));
        if a.contains(&v) {
            return None;
        }
        let c = i(1);
        let sg = if sign(&a)? > 0.0 { 1 } else { -1 };
        let (a, b) = (mul(&i(sg), &a), mul(&i(sg), &b));
        let sq = |e: &Expr| powi(e, 2);
        let aa = expand_consts(&plus(vec![sq(&c), neg(&sq(&a)), sq(&b)]));
        let bb = expand_consts(&times(vec![i(2), a.clone(), b.clone()]));
        let mm = expand_consts(&plus(vec![sq(&a), sq(&b), mul(&i(2), &a), i(1)]));
        let u = &tan.args()[0];
        let uu = mul(&i(2), u);
        let (sn, cs) = (f("Sin", &uu), f("Cos", &uu));
        let nn = sub(&mul(&bb, &cs), &mul(&aa, &sn));
        let dd = plus(vec![mm, mul(&aa, &cs), mul(&bb, &sn)]);
        if nn.is_int(0) {
            return Some(mul(&i(sg), u));
        }
        Some(mul(&i(sg), &add(u, &f("ArcTan", &ratio(&nn, &dd)))))
    })
}
/// An antiderivative with |b| or sqrt(b^2) often steps at a zero t of b, where the integrand is
/// fine. Choose the constants so that the steps at rational t vanish: T(x) |b|/b becomes
/// (T(x) - T(t)) |b|/b, and otherwise a multiple of |x - t|/(x - t) is added.
pub fn mend_steps(e: &Expr, x: &Expr, jumps: &[f64]) -> Option<Expr> {
    let field = |u: &Expr| Tower::build(&[u.clone()], x, std::rc::Rc::new(vec![]), Fuel::new(300_000)).ok();
    // the factors of a polynomial in x
    let factors = |u: &Expr| -> Option<(Rat, Vec<(Poly, u32)>)> {
        let (t, es) = field(u)?;
        (t.g.len() == 1 && es[0].d.is_one()).then(|| t.factor(&es[0].n))
    };
    let mut abs: Vec<(Expr, Expr, Vec<(Poly, u32)>)> = vec![];
    e.any(&mut |t| {
        if abs.iter().any(|a| a.0 == *t) || !t.contains(x) {
            return false;
        }
        if let Some([b]) = t.args_of("Abs") {
            if let Some((_, fs)) = factors(b) {
                abs.push((t.clone(), b.clone(), fs));
            }
        } else if let Some([b, k]) = t.args_of("Power") {
            if k.as_rat() == Some(Rat::frac(1, 2)) {
                if let Some((c, fs)) = factors(b).filter(|f| !f.0.is_neg() && f.1.iter().all(|p| p.1 % 2 == 0)) {
                    let px = |p: &Poly| plus(p.terms().map(|(m, c)| mul(&Expr::rat(c.clone()), &powi(x, m.first().copied().unwrap_or(0) as i64))).collect());
                    let b = times(std::iter::once(sqrt(&Expr::rat(c))).chain(fs.iter().map(|(p, k)| powi(&px(p), *k as i64 / 2))).collect());
                    abs.push((t.clone(), b, fs.into_iter().map(|(p, k)| (p, k / 2)).collect()));
                }
            }
        }
        false
    });
    let mut e = e.clone();
    let mut changed = false;
    for (a, b, fs) in abs {
        let ts: Vec<Expr> = (fs.iter().filter(|f| f.1 % 2 == 1 && f.0.degree(0) == 1))
            .filter_map(|(p, _)| p.univariate(0).map(|c| -(&c[0] / &c[1])))
            .filter(|t| jumps.iter().any(|j| (j - t.to_f64()).abs() < 1e-4 * (1.0 + j.abs())))
            .map(Expr::rat)
            .collect();
        if ts.is_empty() || ts.len() > 4 {
            continue;
        }
        let (with, rest): (Vec<Expr>, Vec<Expr>) = e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec()).into_iter().partition(|t| t.contains(&a));
        let tidy_up = |u: &Expr| field(u).map(|(t, es)| t.factored(&es[0]));
        // the formula to the right and to the left of a zero where b increases
        let (Some(up), Some(down)) = (tidy_up(&subst(&plus(with.clone()), &a, &b)), tidy_up(&subst(&plus(with.clone()), &a, &neg(&b)))) else { continue };
        let at = |g: &Expr, t: &Expr| tidy_up(&subst(g, x, t));
        let odd = field(&add(&up, &down)).is_some_and(|(_, es)| es[0].is_zero());
        let new = if odd && fs.len() == 1 && fs[0].1 == 1 && fs[0].0.degree(0) == 1 {
            at(&up, &ts[0]).and_then(|c| tidy_up(&div(&sub(&up, &c), &b))).map(|q| mul(&q, &a))
        } else {
            let mut v = with;
            for t in &ts {
                let (c, d) = (at(&up, t)?, at(&down, t)?);
                let rise = crate::num::real(&crate::ops::diff(&b, x)?, &[(x.clone(), t.as_rat()?.to_f64())])?;
                let half = mul(&q(if rise > 0.0 { -1 } else { 1 }, 2), &sub(&c, &d));
                let z = sub(x, t);
                v.push(times(vec![half, f("Abs", &z), powi(&z, -1)]));
            }
            Some(plus(v))
        };
        if let Some(n) = new {
            e = add(&plus(rest), &n);
            changed = true;
        }
    }
    changed.then_some(e)
}
/// Multiply out small products and powers of constants.
pub fn expand_consts(e: &Expr) -> Expr {
    fn terms(e: &Expr) -> Vec<Expr> {
        e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec())
    }
    map(e, &|t| {
        if let Some(a) = t.args_of("Times") {
            if a.iter().any(|u| u.args_of("Plus").is_some()) {
                let mut out = vec![i(1)];
                for u in a {
                    let w = terms(u);
                    if out.len() * w.len() > 64 {
                        return None;
                    }
                    out = out.iter().flat_map(|p| w.iter().map(move |r| mul(p, r))).collect();
                }
                return Some(plus(out));
            }
        }
        if let Some([b, n]) = t.args_of("Power") {
            if b.args_of("Plus").is_some() && n.is_int(2) {
                let w = terms(b);
                if w.len() <= 8 {
                    return Some(plus(w.iter().flat_map(|p| w.iter().map(move |r| mul(p, r))).collect()));
                }
            }
        }
        None
    })
}
