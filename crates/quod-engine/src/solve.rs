//! Equations, systems and inequalities.
use crate::arith::*;
use crate::diff::Step;
use crate::numeric::{self, C};
use crate::simplify::*;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::Poly;

pub struct Solved {
    pub roots: Vec<Expr>,
    pub steps: Vec<Step>,
    /// The checker confirmed that these are all solutions.
    pub complete: bool,
    /// Decimal approximations of roots with no closed form.
    pub approx: bool,
}
fn step(rule: impl Into<String>, l: &Expr, r: &Expr) -> Step {
    Step::new(rule, l.clone(), r.clone(), vec![])
}
/// lhs - rhs of an equation; a bare expression means "= 0".
pub fn residual(eq: &Expr) -> Expr {
    match eq.args_of("Equal") {
        Some([a, b]) => sub(a, b),
        _ => eq.clone(),
    }
}
fn free_int(n: usize) -> Expr {
    Expr::call("C", vec![i(n as i64)])
}

pub fn solve(eq: &Expr, x: &Expr) -> Option<Solved> {
    let e = residual(eq);
    if !e.contains(x) {
        return None;
    }
    let zero = i(0);
    let (n, den) = numden(&e);
    let mut steps = vec![];
    if n != e {
        steps.push(step("Bring everything to one side over a common denominator", eq, &Expr::call("Equal", vec![n.clone(), zero.clone()])));
    }
    if !n.contains(x) {
        return Some(Solved { roots: vec![], steps, complete: true, approx: false });
    }
    if let Some(cs) = coeffs(&n, x) {
        let mut out = poly_roots(&n, &cs, x, &mut steps)?;
        // Roots that also annul the denominator are not solutions.
        let all = out.roots.len();
        if den.contains(x) {
            out.roots.retain(|r| !is_zero(&simplify(&subst(&den, x, r))));
            if out.roots.len() < all {
                steps.push(step("Discard values that make a denominator zero", &den, &Expr::list(out.roots.clone())));
            }
        }
        out.steps = steps;
        return Some(out);
    }
    if holds_widely(&e, x) {
        return None; // true on an interval: isolated roots would misrepresent it
    }
    let mut roots = vec![];
    if !transcendental(&n, x, &mut roots, &mut steps, 0) {
        // Fall back to locating real roots numerically.
        let v = scan_roots(&e, x);
        return if v.is_empty() { None } else { Some(Solved { roots: v.into_iter().map(Expr::real).collect(), steps, complete: false, approx: true }) };
    }
    // Squaring and inverting can add false solutions; keep only those that satisfy the equation.
    let ok = |r: &Expr| {
        let v = subst(&e, x, r);
        let v = if r.contains(&free_int(1)) { subst(&v, &free_int(1), &i(1)) } else { v };
        !v.contains(&s("ComplexInfinity")) && !v.contains(&s("Indeterminate")) && (is_zero(&v) || is_zero(&simplify(&v)))
    };
    let mut seen: Vec<Expr> = vec![];
    for r in roots {
        let r = if r.contains(&free_int(1)) { expand(&r) } else { simplify(&r) };
        if ok(&r) && !seen.contains(&r) {
            seen.push(r);
        }
    }
    sort_roots(&mut seen);
    if seen.is_empty() {
        // An exact method that found nothing must not hide roots that exist.
        let v = scan_roots(&e, x);
        if !v.is_empty() {
            return Some(Solved { roots: v.into_iter().map(Expr::real).collect(), steps, complete: false, approx: true });
        }
    }
    Some(Solved { roots: seen, steps, complete: false, approx: false })
}
fn sort_roots(v: &mut [Expr]) {
    v.sort_by(|a, b| {
        let k = |e: &Expr| numeric::eval(e, &[]).map_or((f64::MAX, 0.0), |c| (c.re, c.im));
        let (p, q) = (k(a), k(b));
        p.0.total_cmp(&q.0).then(p.1.total_cmp(&q.1))
    });
}
/// All roots of a polynomial, with repetitions removed.
fn poly_roots(n: &Expr, cs: &[Expr], x: &Expr, steps: &mut Vec<Step>) -> Option<Solved> {
    let zero = i(0);
    let (c, fr) = ratform(n)?;
    let v = c.kernels.iter().position(|t| t == x)?;
    let (_, fs) = quod_poly::factor(&fr.0);
    let fs: Vec<(Poly, u32)> = fs.into_iter().filter(|(p, _)| p.has_var(v)).collect();
    let fac = factor(n);
    if fs.len() > 1 || fs.iter().any(|f| f.1 > 1) {
        steps.push(step("Factor", &Expr::call("Equal", vec![n.clone(), zero.clone()]), &Expr::call("Equal", vec![fac, zero.clone()])));
    }
    let (mut roots, mut with_mult, mut approx) = (vec![], vec![], false);
    for (p, m) in &fs {
        let pe = c.expr(p);
        let cs: Vec<Expr> = p.coeffs(v).iter().map(|q| c.expr(q)).collect();
        let eq0 = Expr::call("Equal", vec![pe.clone(), zero.clone()]);
        let rs = match irreducible_roots(&cs) {
            Some((rs, rule)) => {
                steps.push(step(rule, &eq0, &Expr::list(rs.iter().map(|r| Expr::call("Equal", vec![x.clone(), r.clone()])).collect())));
                rs
            }
            None => {
                let u: Vec<Rat> = p.univariate(v)?;
                approx = true;
                let rs: Vec<Expr> = numeric_roots(&u).into_iter().map(numeric::complex_expr).collect();
                steps.push(step("No formula in radicals was found, so compute the roots numerically", &eq0, &Expr::list(rs.clone())));
                rs
            }
        };
        for r in &rs {
            for _ in 0..*m {
                with_mult.push(r.clone());
            }
        }
        roots.extend(rs);
    }
    let complete = !approx && quod_check::prove_roots(n, cs.last()?, x, &with_mult);
    sort_roots(&mut roots);
    Some(Solved { roots, steps: vec![], complete, approx })
}
/// Roots of an irreducible polynomial given by coefficients, lowest first.
fn irreducible_roots(cs: &[Expr]) -> Option<(Vec<Expr>, &'static str)> {
    let n = cs.len() - 1;
    let gaps: Vec<usize> = (1..=n).filter(|&k| !cs[k].is_int(0)).collect();
    match n {
        1 => Some((vec![together(&neg(&div(&cs[0], &cs[1])))], "Isolate the variable")),
        2 => {
            let (c, b, a) = (&cs[0], &cs[1], &cs[2]);
            let disc = factor(&sub(&powi(b, 2), &times(vec![i(4), a.clone(), c.clone()])));
            let rt = sqrt(&disc);
            let k = powi(&mul(&i(2), a), -1);
            let g = |sg: i64| {
                let e = mul(&k, &add(&neg(b), &mul(&i(sg), &rt)));
                if e.variables().is_empty() { expand(&e) } else { e }
            };
            let rule = if b.is_int(0) { "Take square roots of both sides" } else { "Quadratic formula: x = (−b ± √(b² − 4ac)) / 2a" };
            Some((vec![g(-1), g(1)], rule))
        }
        _ if gaps.len() == 1 => {
            // a x^n + c = 0
            let r = neg(&div(&cs[0], &cs[n]));
            let negative = numeric::sign_real(&r) == Some(-1);
            let base = power(&if negative { neg(&r) } else { r }, &q(1, n as i64));
            let v = (0..n as i64)
                .map(|k| {
                    let ang = mul(&q(2 * k + negative as i64, n as i64), &s("Pi"));
                    let (co, si) = (f("Cos", &ang), f("Sin", &ang));
                    let unit = if co.head_name() == Some("Cos") || si.head_name() == Some("Sin") || co.args().iter().any(|t| t.head_name() == Some("Cos")) {
                        exp(&mul(&s("I"), &ang))
                    } else {
                        add(&co, &mul(&s("I"), &si))
                    };
                    expand(&mul(&base, &unit))
                })
                .collect();
            Some((v, "Take n-th roots, including the complex ones"))
        }
        _ => {
            // Polynomial in x^k
            let k = gaps.iter().fold(0usize, |g, &e| gcd(g, e));
            if k > 1 {
                let inner: Vec<Expr> = cs.iter().step_by(k).cloned().collect();
                let (rs, _) = irreducible_roots(&inner)?;
                let mut out = vec![];
                for r in rs {
                    if k == 2 {
                        let t = denest(&r);
                        out.push(neg(&t));
                        out.push(t);
                    } else {
                        let mut c = vec![i(0); k + 1];
                        c[0] = neg(&r);
                        c[k] = i(1);
                        out.extend(irreducible_roots(&c)?.0);
                    }
                }
                return Some((out, "Solve for the power of x first, then take roots"));
            }
            None
        }
    }
}
fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}
/// sqrt(a + b sqrt(c)) = sqrt(u) + sqrt(v) when a^2 - b^2 c is a perfect square.
pub fn denest(e: &Expr) -> Expr {
    let plain = || sqrt(e);
    let Some([a, t]) = e.args_of("Plus") else { return plain() };
    let (Some(a), t2) = (a.as_rat(), powi(t, 2)) else { return plain() };
    let Some(t2) = t2.as_rat() else { return plain() };
    let w = sqrt(&Expr::rat(&a * &a - t2));
    let Some(w) = w.as_rat() else { return plain() };
    let h = Rat::frac(1, 2);
    let (u, v) = ((&a + &w) * h.clone(), (&a - &w) * h);
    if u.is_neg() || v.is_neg() {
        return plain();
    }
    let (u, v) = (sqrt(&Expr::rat(u)), sqrt(&Expr::rat(v)));
    if numeric::sign(t) == Some(-1) { sub(&u, &v) } else { add(&u, &v) }
}
/// All complex roots by simultaneous iteration, polished with Newton steps.
pub fn numeric_roots(cs: &[Rat]) -> Vec<C> {
    let c: Vec<f64> = cs.iter().map(|r| r.to_f64()).collect();
    let n = c.len() - 1;
    let ev = |z: C| {
        let (mut p, mut dp) = (numeric::c(0.0, 0.0), numeric::c(0.0, 0.0));
        for k in (0..=n).rev() {
            dp = cadd(cmul(dp, z), p);
            p = cadd(cmul(p, z), numeric::c(c[k], 0.0));
        }
        (p, dp)
    };
    let r = 1.0 + c[..n].iter().fold(0.0f64, |m, v| m.max((v / c[n]).abs()));
    let mut z: Vec<C> = (0..n)
        .map(|k| {
            let t = 2.0 * std::f64::consts::PI * k as f64 / n as f64 + 0.4;
            numeric::c(0.6 * r * t.cos(), 0.6 * r * t.sin())
        })
        .collect();
    for _ in 0..500 {
        let mut mv = 0.0f64;
        for k in 0..n {
            let (p, dp) = ev(z[k]);
            if p.abs() == 0.0 {
                continue;
            }
            let w = cdiv(p, dp);
            let sum = (0..n).filter(|&j| j != k).fold(numeric::c(0.0, 0.0), |a, j| cadd(a, cdiv(numeric::c(1.0, 0.0), csub(z[k], z[j]))));
            let step = cdiv(w, csub(numeric::c(1.0, 0.0), cmul(w, sum)));
            z[k] = csub(z[k], step);
            mv = mv.max(step.abs() / (1.0 + z[k].abs()));
        }
        if mv < 1e-15 {
            break;
        }
    }
    for t in z.iter_mut() {
        if t.im.abs() < 1e-11 * (1.0 + t.re.abs()) {
            t.im = 0.0;
        }
        if t.re.abs() < 1e-14 * t.abs() {
            t.re = 0.0;
        }
    }
    z.sort_by(|a, b| a.re.total_cmp(&b.re).then(a.im.total_cmp(&b.im)));
    z
}
fn cadd(a: C, b: C) -> C {
    numeric::c(a.re + b.re, a.im + b.im)
}
fn csub(a: C, b: C) -> C {
    numeric::c(a.re - b.re, a.im - b.im)
}
fn cmul(a: C, b: C) -> C {
    numeric::c(a.re * b.re - a.im * b.im, a.re * b.im + a.im * b.re)
}
fn cdiv(a: C, b: C) -> C {
    let d = b.re * b.re + b.im * b.im;
    numeric::c((a.re * b.re + a.im * b.im) / d, (a.im * b.re - a.re * b.im) / d)
}

/// Solve e = 0 by treating one x-dependent kernel as the unknown, then inverting it.
fn transcendental(e: &Expr, x: &Expr, out: &mut Vec<Expr>, steps: &mut Vec<Step>, depth: u32) -> bool {
    if depth > 6 {
        return false;
    }
    if let Some(a) = e.args_of("Times") {
        let mut ok = true;
        for t in a.iter().filter(|t| t.contains(x)) {
            let (b, n) = t.base_exp();
            if n.as_rat().is_some_and(|r| !r.is_neg()) {
                ok &= transcendental(&b, x, out, steps, depth + 1);
            }
        }
        return ok;
    }
    if let Some(cs) = coeffs(e, x) {
        let mut st = vec![];
        if let Some(r) = poly_roots(e, &cs, x, &mut st) {
            steps.extend(st);
            out.extend(r.roots);
            return true;
        }
        return cs.len() == 1;
    }
    let tries = [e.clone(), one_trig(&to_sincos(e)), to_sincos(e), log_join(e, x)];
    for g in &tries {
        let Some((c, fr)) = ratform(g) else { continue };
        let ks: Vec<usize> = (0..c.kernels.len()).filter(|&j| c.kernels[j].contains(x) && fr.0.has_var(j)).collect();
        if ks.len() == 1 {
            let k = c.kernels[ks[0]].clone();
            let u = s("\u{1}u");
            let pe = c.expr(&fr.0);
            let pu = replace_kernel(&pe, &k, &u);
            let Some(cs) = coeffs(&pu, &u) else { continue };
            let mut st = vec![];
            let Some(r) = poly_roots(&pu, &cs, &u, &mut st) else { continue };
            for v in &r.roots {
                steps.push(step(format!("Solve for ⟦{k}⟧"), &Expr::call("Equal", vec![pe.clone(), i(0)]), &Expr::call("Equal", vec![k.clone(), v.clone()])));
                if !invert(&k, v, x, out, steps, depth) {
                    return false;
                }
            }
            return true;
        }
        // A sin u + B cos u = 0  ->  tan u = -B/A
        if ks.len() == 2 {
            let (a, b) = (&c.kernels[ks[0]], &c.kernels[ks[1]]);
            let (sn, cs) = if a.head_name() == Some("Sin") { (a, b) } else { (b, a) };
            if let (Some([u]), Some([w])) = (sn.args_of("Sin"), cs.args_of("Cos")) {
                if u == w {
                    let pe = c.expr(&fr.0);
                    let t = s("\u{1}t");
                    let by_cos = together(&div(&pe, cs)).subst_raw(sn, &mul(&t, cs));
                    let g = together(&canon(&by_cos));
                    if !g.contains(x) {
                        if let Some(l) = coeffs(&g, &t).filter(|l| l.len() == 2) {
                            let v = together(&neg(&div(&l[0], &l[1])));
                            return invert(&f("Tan", u), &v, x, out, steps, depth);
                        }
                    }
                    // Rational case via t = tan(u/2)
                    let den = powi(&add(&i(1), &powi(&t, 2)), -1);
                    let g = canon(&pe.subst_raw(sn, &times(vec![i(2), t.clone(), den.clone()])).subst_raw(cs, &mul(&sub(&i(1), &powi(&t, 2)), &den)));
                    let (g, _) = numden(&g);
                    if let Some(cf) = coeffs(&g, &t) {
                        let mut st = vec![];
                        if let Some(r) = poly_roots(&g, &cf, &t, &mut st) {
                            let h = f("Tan", &mul(&q(1, 2), u));
                            // u = pi is invisible to tan(u/2)
                            let at_pi = together(&canon(&pe.subst_raw(sn, &i(0)).subst_raw(cs, &i(-1))));
                            if is_zero(&at_pi) {
                                let v = plus(vec![s("Pi"), times(vec![i(2), s("Pi"), free_int(1)])]);
                                transcendental(&sub(u, &v), x, out, steps, depth + 1);
                            }
                            return r.roots.iter().all(|v| invert(&h, v, x, out, steps, depth));
                        }
                    }
                }
            }
        }
        // One radical next to x itself: isolate it and raise both sides to a power.
        let rad: Vec<usize> = ks.iter().copied().filter(|&j| c.kernels[j].args_of("Power").is_some_and(|a| a[1].as_rat().is_some_and(|r| !r.is_int()))).collect();
        if let Some(&j) = rad.first() {
            let l = fr.0.coeffs(j);
            if l.len() == 2 {
                let [b, n] = c.kernels[j].args_of("Power").unwrap() else { continue };
                let n = n.as_rat().unwrap();
                if n.num().is_one() {
                    let m = n.den().to_i64().unwrap_or(2);
                    let (p, a) = (c.expr(&l[0]), c.expr(&l[1]));
                    let g = expand(&sub(&mul(&powi(&a, m), b), &powi(&neg(&p), m)));
                    steps.push(step("Isolate the root and raise both sides to a power (this can add false solutions, checked below)", &Expr::call("Equal", vec![mul(&a, &c.kernels[j]), neg(&p)]), &Expr::call("Equal", vec![g.clone(), i(0)])));
                    return transcendental(&g, x, out, steps, depth + 1);
                }
            }
        }
    }
    false
}
fn replace_kernel(e: &Expr, k: &Expr, u: &Expr) -> Expr {
    crate::integrate::replace_power(e, k, u)
}
/// Use sin^2 = 1 - cos^2 when that leaves a single trigonometric kernel.
fn one_trig(e: &Expr) -> Expr {
    let e = canon(e);
    let count = |e: &Expr, h: &str| e.any(&mut |t| t.head_name() == Some(h));
    if !(count(&e, "Sin") && count(&e, "Cos")) {
        // cos 2x with sin x: expand the multiple angle
        return e;
    }
    let ex = trig_expand(&e);
    for (a, b) in [("Sin", "Cos"), ("Cos", "Sin")] {
        let g = map(&ex, &|t| {
            let [p, n] = t.args_of("Power")? else { return None };
            let [u] = p.args_of(a)? else { return None };
            let n = n.as_i64().filter(|n| *n > 0 && n % 2 == 0)?;
            Some(powi(&sub(&i(1), &powi(&f(b, u), 2)), n / 2))
        });
        let g = expand(&g);
        if !count(&g, a) {
            return g;
        }
    }
    e
}
/// log A + log B -> log(A B); spurious roots are filtered afterwards.
fn log_join(e: &Expr, x: &Expr) -> Expr {
    let Some(a) = e.args_of("Plus") else { return e.clone() };
    let (mut arg, mut rest) = (vec![], vec![]);
    for t in a {
        let (c, l) = split_coef(t);
        match (c.as_i64(), l.args_of("Log")) {
            (Some(k), Some([u])) if u.contains(x) => arg.push(powi(u, k)),
            _ => rest.push(t.clone()),
        }
    }
    if arg.len() < 2 {
        return e.clone();
    }
    rest.push(Expr::call("Log", vec![together(&times(arg))]));
    plus(rest)
}
/// Solve kernel(x) = v.
fn invert(k: &Expr, v: &Expr, x: &Expr, out: &mut Vec<Expr>, steps: &mut Vec<Step>, depth: u32) -> bool {
    let n2pi = times(vec![i(2), s("Pi"), free_int(1)]);
    let npi = times(vec![s("Pi"), free_int(1)]);
    let mut go = |u: &Expr, w: Expr| transcendental(&expand(&sub(u, &w)), x, out, steps, depth + 1);
    let complex = v.contains(&s("I"));
    let a = k.args();
    match k.head_name() {
        Some("Power") => {
            let (b, n) = (&a[0], &a[1]);
            if n.contains(x) && !b.contains(x) {
                if v.is_int(0) || complex || numeric::sign_real(v) == Some(-1) {
                    return true; // no real solution from this branch
                }
                return go(n, simplify(&div(&log(v), &log(b))));
            }
            if let Some(r) = n.as_rat() {
                if numeric::sign_real(v) == Some(-1) && r.num().is_one() {
                    return true; // principal roots are never negative
                }
                return go(b, simplify(&power(v, &Expr::rat(r.recip()))));
            }
            false
        }
        Some("Log") => go(&a[0], exp(v)),
        Some("Sin" | "Cos") if numeric::sign_real(&sub(&f("Abs", v), &i(1))) == Some(1) || complex => true,
        Some("Sin") => {
            let t = f("ArcSin", v);
            let r = go(&a[0], add(&t, &n2pi));
            let o = sub(&s("Pi"), &t);
            if is_zero(&sub(&o, &t)) { r } else { r && go(&a[0], add(&o, &n2pi)) }
        }
        Some("Cos") => {
            let t = f("ArcCos", v);
            let r = go(&a[0], add(&t, &n2pi));
            if t.is_int(0) || t.is_sym("Pi") { r } else { r && go(&a[0], sub(&n2pi, &t)) }
        }
        Some("Tan") if complex => true,
        Some("Tan") => go(&a[0], add(&f("ArcTan", v), &npi)),
        Some("ArcSin") => go(&a[0], f("Sin", v)),
        Some("ArcCos") => go(&a[0], f("Cos", v)),
        Some("ArcTan") => go(&a[0], f("Tan", v)),
        Some("Sinh") => go(&a[0], f("ArcSinh", v)),
        Some("Tanh") => go(&a[0], f("ArcTanh", v)),
        Some("Cosh") => go(&a[0], f("ArcCosh", v)) && go(&a[0], neg(&f("ArcCosh", v))),
        Some("Abs") => {
            if numeric::sign_real(v) == Some(-1) {
                return true;
            }
            go(&a[0], v.clone()) && (v.is_int(0) || go(&a[0], neg(v)))
        }
        _ => false,
    }
}
/// Real roots in [-50, 50] by sign changes and bisection.
/// Is e = 0 at a good share of sample points? Then the equation is no longer about single values.
pub fn holds_widely(e: &Expr, x: &Expr) -> bool {
    // Five neighbouring samples in a row at rounding-error level means an interval, not a root.
    let mut run = 0;
    (0..120).any(|k| {
        let t = -9.7 + 0.1671 * k as f64;
        let zero = numeric::at(e, x, t).is_some_and(|v| v == 0.0 || v.abs() < 1e-13 * (1.0 + t.abs()) && t.abs() < 4.0);
        run = if zero { run + 1 } else { 0 };
        run >= 5
    })
}
pub fn scan_roots(e: &Expr, x: &Expr) -> Vec<f64> {
    if e.variables().iter().any(|v| v != x) {
        return vec![];
    }
    let g = |t: f64| numeric::at(e, x, t);
    let mut out: Vec<f64> = vec![];
    let n = 20_000;
    let pt = |k: i32| -50.0 + 100.0 * k as f64 / n as f64 + 1.234e-7;
    for k in 0..n {
        let (mut a, mut b) = (pt(k), pt(k + 1));
        let (Some(mut fa), Some(fb)) = (g(a), g(b)) else { continue };
        if fa * fb > 0.0 {
            continue;
        }
        for _ in 0..80 {
            let m = (a + b) / 2.0;
            let Some(fm) = g(m) else { break };
            if fa * fm <= 0.0 { b = m } else { a = m; fa = fm }
        }
        let r = (a + b) / 2.0;
        // A pole also changes sign; a root has a small value.
        if g(r).is_some_and(|v| v.abs() < 1e-6 * (1.0 + r.abs())) {
            out.push(if r.abs() < 1e-14 { 0.0 } else { r });
        }
        if out.len() >= 40 {
            break;
        }
    }
    out
}

/// Polynomial systems by Groebner basis and back-substitution. Returns (solutions, complete).
pub fn system(eqs: &[Expr], vars: &[Expr]) -> Option<(Vec<Vec<Expr>>, bool)> {
    let mut c = Conv::default();
    for v in vars {
        c.kernel(v);
    }
    let mut ps = vec![];
    for e in eqs {
        let f0 = c.frac(&residual(e))?;
        ps.push(reduce(&f0).0);
    }
    if c.kernels.iter().skip(vars.len()).any(|k| vars.iter().any(|v| k.contains(v))) {
        return None;
    }
    let g = quod_poly::groebner(&ps, 3000)?;
    if g.len() == 1 && g[0].is_one() {
        return Some((vec![], true));
    }
    let g: Vec<Expr> = g.iter().map(|p| c.expr(p)).collect();
    let mut sols: Vec<Vec<(Expr, Expr)>> = vec![vec![]];
    for (k, v) in vars.iter().enumerate().rev() {
        let mut next = vec![];
        for sol in &sols {
            let mut eqs: Vec<Expr> = g
                .iter()
                .filter(|p| !vars[..k].iter().any(|w| p.contains(w)))
                .map(|p| simplify(&sol.iter().fold(p.clone(), |p, (a, b)| subst(&p, a, b))))
                .filter(|p| p.contains(v))
                .collect();
            eqs.sort_by_key(|p| coeffs(p, v).map_or(99, |c| c.len()));
            let Some(first) = eqs.first() else {
                next.push(sol.clone()); // v stays free
                continue;
            };
            let r = solve(first, v)?;
            if r.approx {
                return None;
            }
            for x in r.roots {
                let x = simplify(&x);
                if eqs[1..].iter().all(|p| is_zero(&simplify(&subst(p, v, &x)))) {
                    let mut t = sol.clone();
                    t.push((v.clone(), x));
                    next.push(t);
                }
            }
        }
        sols = next;
    }
    let out: Vec<Vec<Expr>> = sols
        .into_iter()
        .map(|t| {
            vars.iter()
                .filter_map(|v| {
                    let x = t.iter().find(|(a, _)| a == v)?.1.clone();
                    Some(Expr::call("Rule", vec![v.clone(), x]))
                })
                .collect()
        })
        .collect();
    let ok = out.iter().all(|t| {
        eqs.iter().all(|e| {
            let r = t.iter().fold(residual(e), |p, r| p.subst_raw(&r.args()[0], &r.args()[1]));
            quod_check::prove_zero(&r)
        })
    });
    Some((out, ok))
}

/// Solution set of a one-variable inequality as a disjunction of intervals.
pub fn inequality(e: &Expr, x: &Expr) -> Option<Expr> {
    if let Some(a) = e.args_of("And") {
        let _ = a;
        return None;
    }
    let h = e.head_name()?;
    let (strict, up) = match h {
        "Less" => (true, false),
        "LessEqual" => (false, false),
        "Greater" => (true, true),
        "GreaterEqual" => (false, true),
        _ => return None,
    };
    if e.args().len() != 2 || e.variables().len() != 1 {
        return None;
    }
    let g = sub(&e.args()[0], &e.args()[1]);
    let (n, den) = numden(&g);
    if g.any(&mut |t| matches!(t.head_name(), Some("Floor" | "Ceiling" | "Round" | "Sign" | "Mod" | "Tan" | "Cot" | "Sec" | "Csc" | "Gamma"))) {
        return None;
    }
    // The truth value can only change at a root, a pole, or an edge of the domain.
    let mut breaks: Vec<(Expr, u8)> = vec![(n, 1), (den, 0)];
    g.any(&mut |t| {
        let u = &t.args().first().cloned().unwrap_or(i(0));
        match t.args_of("Power") {
            _ if !u.contains(x) => {}
            _ if t.head_name() == Some("Log") => breaks.push((numden(u).0, 0)),
            Some([_, p]) if p.as_rat().is_some_and(|r| r.den().is_even()) => breaks.push((numden(u).0, 2)),
            Some([_, p]) if p.contains(x) => breaks.push((numden(u).0, 0)),
            _ if matches!(t.head_name(), Some("ArcSin" | "ArcCos" | "ArcCosh" | "ArcTanh")) => {
                breaks.push((sub(u, &i(1)), 2));
                breaks.push((add(u, &i(1)), 2));
            }
            _ => {}
        }
        false
    });
    let mut pts: Vec<(Expr, u8)> = vec![]; // 0 excluded, 1 root, 2 domain edge
    for (p, zero) in breaks {
        let p = &p;
        if p.contains(x) {
            if p.as_sym().is_none() && p.args_of("Power").is_some_and(|a| a[0].is_sym("E")) {
                continue; // an exponential has no zeros
            }
            let r = solve(p, x)?;
            if r.approx || r.roots.iter().any(|r| r.contains(&free_int(1))) || !(r.complete || coeffs(p, x).is_none()) {
                return None;
            }
            pts.extend(r.roots.into_iter().filter(|r| numeric::real(r).is_some()).map(|r| (r, zero)));
        }
    }
    pts.sort_by(|a, b| numeric::real(&a.0).unwrap().total_cmp(&numeric::real(&b.0).unwrap()));
    let mut uniq: Vec<(Expr, u8)> = vec![];
    for (p, k) in pts {
        match uniq.last_mut() {
            Some(l) if l.0 == p || is_zero(&sub(&l.0, &p)) => l.1 = if l.1 == 0 || k == 0 { 0 } else { l.1.min(k) },
            _ => uniq.push((p, k)),
        }
    }
    let pts = uniq;
    let vals: Vec<f64> = pts.iter().map(|p| numeric::real(&p.0).unwrap()).collect();
    let holds = |t: f64| numeric::at(&g, x, t).is_some_and(|v| (v > 0.0) == up && v != 0.0);
    let m = pts.len();
    let mids: Vec<bool> = (0..=m)
        .map(|k| {
            holds(match (k, m) {
                (_, 0) => 0.37,
                (0, _) => vals[0] - 1.0,
                (k, m) if k == m => vals[m - 1] + 1.0,
                _ => (vals[k - 1] + vals[k]) / 2.0,
            })
        })
        .collect();
    let closed = |k: usize| match pts[k].1 {
        1 => !strict,
        2 => holds(vals[k]),
        _ => false,
    };
    let mut parts = vec![];
    let mut k = 0;
    while k <= m {
        if mids[k] {
            let st = k;
            while k < m && mids[k + 1] && closed(k) {
                k += 1;
            }
            let lo = if st == 0 { None } else { Some(st - 1) };
            let hi = if k == m { None } else { Some(k) };
            let op = |c: bool| if c { "LessEqual" } else { "Less" };
            let mut c = vec![];
            if let (Some(a), Some(b)) = (lo, hi) {
                if closed(a) == closed(b) {
                    c.push(Expr::call(op(closed(a)), vec![pts[a].0.clone(), x.clone(), pts[b].0.clone()]));
                } else {
                    c.push(Expr::call(op(closed(a)), vec![pts[a].0.clone(), x.clone()]));
                    c.push(Expr::call(op(closed(b)), vec![x.clone(), pts[b].0.clone()]));
                }
            } else if let Some(a) = lo {
                c.push(Expr::call(if closed(a) { "GreaterEqual" } else { "Greater" }, vec![x.clone(), pts[a].0.clone()]));
            } else if let Some(b) = hi {
                c.push(Expr::call(op(closed(b)), vec![x.clone(), pts[b].0.clone()]));
            } else {
                return Some(Expr::bool(true));
            }
            parts.push(if c.len() == 1 { c.pop().unwrap() } else { Expr::call("And", c) });
        } else if k < m && closed(k) && !mids[k + 1] {
            parts.push(Expr::call("Equal", vec![x.clone(), pts[k].0.clone()]));
        }
        k += 1;
    }
    Some(match parts.len() {
        0 => Expr::bool(false),
        1 => parts.pop().unwrap(),
        _ => Expr::call("Or", parts),
    })
}
