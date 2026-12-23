//! Symbolic integration. Every rule records a step, and nothing leaves this module
//! until the independent checker (or, failing that, dense sampling) agrees with it.
use crate::arith::*;
use crate::diff::{d, Step};
use crate::numeric;
use crate::simplify::*;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::Poly;

type Ans = Option<(Expr, Step)>;
struct Ctx {
    depth: u32,
    budget: u32,
    seen: Vec<Expr>,
    fresh: u32,
}
fn inert(f0: &Expr, x: &Expr) -> Expr {
    Expr::call("Integrate", vec![f0.clone(), x.clone()])
}
fn done(rule: &str, f0: &Expr, x: &Expr, r: Expr, kids: Vec<Step>) -> Ans {
    Some((r.clone(), Step::new(rule, inert(f0, x), r, kids)))
}
fn wrong(big: &Expr, x: &Expr, f0: &Expr) -> bool {
    !quod_check::prove_derivative(big, x, f0) && numeric::agree(&d(big, x), f0).is_none()
}

/// Antiderivative of f0 with its derivation, or None if no method applies.
pub fn integrate(f0: &Expr, x: &Expr) -> Ans {
    let mut c = Ctx { depth: 0, budget: 400, seen: vec![], fresh: 0 };
    // Cancel common factors first: (x^2-1)/(x-1) is just x + 1.
    let short = together(f0);
    let (r, st) = if 2 * short.leaves() <= f0.leaves() {
        let (r, st) = c.run(&short, x)?;
        done("Cancel common factors", f0, x, r, vec![st])?
    } else {
        c.run(f0, x)?
    };
    // Prefer whichever tidy form is shortest and still checks.
    let tidy = tidy_result(&r, x);
    let best = if (tidy.leaves() < r.leaves() || coeffs(&tidy, x).is_some()) && !wrong(&tidy, x, f0) { tidy } else { r };
    if wrong(&best, x, f0) {
        return None;
    }
    let mut st = st;
    st.rhs = best.clone();
    Some((best, st))
}
fn tidy_result(r: &Expr, x: &Expr) -> Expr {
    let e = expand(r);
    let ts = e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec());
    let e = plus(ts.into_iter().filter(|t| t.contains(x)).collect());
    if coeffs(&e, x).is_some() {
        return e; // polynomials read best term by term
    }
    let g = simplify(&e);
    if let Some(mut c) = coeffs(&expand(&g), x) {
        c[0] = i(0);
        return from_coeffs(&c, x);
    }
    if g.leaves() < e.leaves() { g } else { e }
}

impl Ctx {
    fn run(&mut self, f0: &Expr, x: &Expr) -> Ans {
        if self.depth > 12 || self.budget == 0 || self.seen.contains(f0) {
            return None;
        }
        self.budget -= 1;
        self.depth += 1;
        self.seen.push(f0.clone());
        let r = self.rules(f0, x);
        self.seen.pop();
        self.depth -= 1;
        r
    }
    fn var(&mut self) -> Expr {
        self.fresh += 1;
        s(if self.fresh == 1 { "u".to_string() } else { format!("u{}", self.fresh) }.as_str())
    }
    fn rules(&mut self, f0: &Expr, x: &Expr) -> Ans {
        if !f0.contains(x) {
            return done("Integral of a constant", f0, x, mul(f0, x), vec![]);
        }
        // Constant factors
        if let Some(a) = f0.args_of("Times") {
            let (c, v): (Vec<Expr>, Vec<Expr>) = a.iter().cloned().partition(|t| !t.contains(x));
            if !c.is_empty() {
                let (r, st) = self.run(&times(v), x)?;
                let c = times(c);
                let r = if r.args_of("Plus").is_some() { expand(&mul(&c, &r)) } else { mul(&c, &r) };
                return done("Move the constant factor outside", f0, x, r, vec![st]);
            }
        }
        if let Some(r) = self.table(f0, x) {
            return Some(r);
        }
        if let Some(a) = f0.args_of("Plus") {
            if let Some((c, fr)) = ratform(f0) {
                // A sum that is one rational function goes to the rational integrator whole.
                if fr.1.as_constant().is_none() && c.kernels.len() == 1 && c.kernels[0] == *x {
                    if let Some(r) = self.rational(f0, x) {
                        return Some(r);
                    }
                }
            }
            let mut out = vec![];
            let mut kids = vec![];
            for t in a {
                match self.run(t, x) {
                    Some((r, st)) => {
                        out.push(r);
                        kids.push(st);
                    }
                    None => break,
                }
            }
            if out.len() == a.len() {
                return done("Integrate term by term", f0, x, plus(out), kids);
            }
        }
        if let Some(r) = self.rational(f0, x) {
            return Some(r);
        }
        if let Some(r) = self.poly_times(f0, x) {
            return Some(r);
        }
        if let Some(r) = self.trig_powers(f0, x) {
            return Some(r);
        }
        if let Some(r) = self.substitution(f0, x) {
            return Some(r);
        }
        if let Some(r) = self.exp_trig(f0, x) {
            return Some(r);
        }
        if let Some(r) = self.quadratic_root(f0, x) {
            return Some(r);
        }
        if let Some(r) = self.linear_root(f0, x) {
            return Some(r);
        }
        if let Some(r) = self.parts(f0, x) {
            return Some(r);
        }
        if let Some(r) = self.weierstrass(f0, x) {
            return Some(r);
        }
        for (g, why) in [
            (expand(f0), "Expand the integrand"),
            (hyper_exp(f0), "Write the hyperbolic functions as exponentials"),
            (to_sincos(f0), "Rewrite in terms of sine and cosine"),
            (trig_reduce(f0), "Use product-to-sum identities"),
            (simplify(f0), "Simplify the integrand"),
        ] {
            if g != *f0 {
                if let Some((r, st)) = self.run(&g, x) {
                    return done(why, f0, x, r, vec![st]);
                }
            }
        }
        None
    }

    /// Standard forms g(a x + b).
    fn table(&mut self, f0: &Expr, x: &Expr) -> Ans {
        let (b, n) = f0.base_exp();
        if !n.contains(x) {
            if let Some((a, _)) = linear(&b, x) {
                if n.is_int(-1) {
                    return done(if b == *x { "Standard integral: ∫ 1/x dx = ln x" } else { "Logarithm rule for a linear denominator" }, f0, x, div(&log(&b), &a), vec![]);
                }
                let m = add(&n, &i(1));
                return done("Power rule: ∫ xⁿ dx = xⁿ⁺¹/(n+1)", f0, x, div(&power(&b, &m), &mul(&a, &m)), vec![]);
            }
        } else if !b.contains(x) {
            if let Some((a, _)) = linear(&n, x) {
                let l = log(&b);
                return done("Exponential rule: ∫ aˣ dx = aˣ/ln a", f0, x, div(f0, &mul(&a, &l)), vec![]);
            }
            // Gaussian: e^(p x^2 + q x + r)
            if let Some([r, qq, p]) = coeffs(&mul(&n, &log(&b)), x).as_deref() {
                let sp = numeric::sign_real(p);
                if sp == Some(-1) || (sp.is_none() && looks_neg(p)) {
                    let m = neg(p);
                    let rt = sqrt(&m);
                    let k = exp(&add(r, &div(&powi(qq, 2), &mul(&i(4), &m))));
                    let arg = expand(&sub(&mul(&rt, x), &div(qq, &mul(&i(2), &rt))));
                    let v = times(vec![q(1, 2), sqrt(&s("Pi")), power(&m, &q(-1, 2)), k, f("Erf", &arg)]);
                    return done("Gaussian integral: complete the square and use the error function", f0, x, v, vec![]);
                }
            }
        }
        let (h, u) = (b.head_name()?, b.args().first()?);
        if b.args().len() != 1 {
            return None;
        }
        let (a, _) = linear(u, x)?;
        let t = |g: Expr| done("Standard integral", f0, x, div(&g, &a), vec![]);
        match (h, n.as_i64()?) {
            ("Sin", 1) => t(neg(&f("Cos", u))),
            ("Cos", 1) => t(f("Sin", u)),
            ("Tan", 1) => t(neg(&log(&f("Cos", u)))),
            ("Cot", 1) => t(log(&f("Sin", u))),
            ("Sec", 1) => t(log(&add(&f("Sec", u), &f("Tan", u)))),
            ("Csc", 1) => t(neg(&log(&add(&f("Csc", u), &f("Cot", u))))),
            ("Sec", 2) | ("Cos", -2) => t(f("Tan", u)),
            ("Csc", 2) | ("Sin", -2) => t(neg(&f("Cot", u))),
            ("Cos", -1) => t(log(&add(&f("Sec", u), &f("Tan", u)))),
            ("Sin", -1) => t(neg(&log(&add(&f("Csc", u), &f("Cot", u))))),
            ("Tan", 2) => t(sub(&f("Tan", u), u)),
            ("Cot", 2) => t(sub(&neg(&f("Cot", u)), u)),
            ("Sinh", 1) => t(f("Cosh", u)),
            ("Cosh", 1) => t(f("Sinh", u)),
            ("Tanh", 1) => t(log(&f("Cosh", u))),
            ("Cosh", -2) => t(f("Tanh", u)),
            ("Log", 1) => t(sub(&mul(u, &log(u)), u)),
            ("Sec", 3) => t(mul(&q(1, 2), &add(&mul(&f("Sec", u), &f("Tan", u)), &log(&add(&f("Sec", u), &f("Tan", u)))))),
            ("Abs", 1) => t(mul(&q(1, 2), &mul(u, &f("Abs", u)))),
            ("Erf", 1) => t(add(&mul(u, &f("Erf", u)), &mul(&power(&s("Pi"), &q(-1, 2)), &exp(&neg(&powi(u, 2)))))),
            _ => None,
        }
    }

    // ---------- rational functions ----------
    fn rational(&mut self, f0: &Expr, x: &Expr) -> Ans {
        let (c, fr) = ratform(f0)?;
        let v = c.kernels.iter().position(|t| t == x)?;
        if c.kernels.iter().enumerate().any(|(j, t)| j != v && t.contains(x) && (fr.0.has_var(j) || fr.1.has_var(j))) {
            return None;
        }
        let only_x = (0..c.kernels.len()).all(|j| j == v || (!fr.0.has_var(j) && !fr.1.has_var(j)));
        if !fr.1.has_var(v) {
            // Polynomial in x
            let cs = coeffs(f0, x)?;
            let r = plus(cs.iter().enumerate().map(|(k, a)| times(vec![a.clone(), powi(x, k as i64 + 1), q(1, k as i64 + 1)])).collect());
            return done("Power rule on each term of the polynomial", f0, x, r, vec![]);
        }
        if !only_x {
            return self.symbolic_rational(f0, x, &c, &fr, v);
        }
        let pf = partial_fractions(&fr.0, &fr.1, v);
        let split = apart(f0, x);
        let mut out = vec![];
        let mut kids = vec![];
        if !pf.poly.is_zero() {
            let g = c.expr(&pf.poly);
            let (r, st) = self.run(&g, x)?;
            out.push(r);
            kids.push(st);
        }
        for (p, k, n) in &pf.parts {
            let g = mul(&c.expr(n), &power(&c.expr(p), &i(-(*k as i64))));
            let r = match p.degree(v) {
                1 => {
                    let a = p.lc(v).as_constant()?;
                    let k = *k as i64;
                    let co = Expr::rat(n.as_constant()? / a);
                    if k == 1 { mul(&co, &log(&c.expr(p))) } else { times(vec![co, q(1, 1 - k), powi(&c.expr(p), 1 - k)]) }
                }
                2 => {
                    let co = |q: &Poly, j: usize| q.univariate(v).unwrap().get(j).cloned().unwrap_or(Rat::zero());
                    let e = |r: Rat| Expr::rat(r);
                    quadratic(&e(co(n, 1)), &e(co(n, 0)), &e(co(p, 2)), &e(co(p, 1)), &e(co(p, 0)), *k, x)?
                }
                _ => {
                    // n = c p' integrates to a logarithm at any degree; so does u = x^m
                    let dp = p.derivative(v);
                    let ratio = n.lead()?.1 / dp.lead()?.1;
                    if *n == dp.scale(&ratio) {
                        let k = *k as i64;
                        let pe = c.expr(p);
                        if k == 1 { mul(&Expr::rat(ratio), &log(&pe)) } else { times(vec![Expr::rat(ratio), q(1, 1 - k), powi(&pe, 1 - k)]) }
                    } else {
                        let (nu, pu) = (n.univariate(v)?, p.univariate(v)?);
                        let odd = nu.iter().step_by(2).all(|c| c.is_zero()); // u = x^2 gives the nicer form
                        let quart = if p.degree(v) == 4 && *k == 1 && !odd { quartic(&nu, &pu, x) } else { None };
                        match quart {
                            Some(r) => r,
                            None => self.substitution(&g, x)?.0,
                        }
                    }
                }
            };
            kids.push(Step::new("Standard form for this partial fraction", inert(&g, x), r.clone(), vec![]));
            out.push(r);
        }
        let r = plus(out);
        if kids.len() == 1 && split == *f0 {
            let mut st = kids.pop().unwrap();
            st.rule = "Standard form: logarithm or arctangent of the denominator".into();
            return Some((r, st));
        }
        done("Split into partial fractions, then integrate each", f0, x, r, kids)
    }
    /// Denominators with symbolic coefficients: a power of one linear or quadratic, or distinct linear factors.
    fn symbolic_rational(&mut self, f0: &Expr, x: &Expr, c: &Conv, fr: &Frac, v: usize) -> Ans {
        let (k, fs) = quod_poly::factor(&fr.1);
        let (free, fs): (Vec<_>, Vec<_>) = fs.into_iter().partition(|(p, _)| !p.has_var(v));
        let scale = free.iter().fold(Expr::rat(k.recip()), |a, (p, m)| mul(&a, &power(&c.expr(p), &i(-(*m as i64)))));
        let num = |p: &Poly, j: usize| p.coeffs(v).get(j).map_or(i(0), |t| c.expr(t));
        if let [(p, m)] = &fs[..] {
            if p.degree(v) == 2 && fr.0.degree(v) <= 1 {
                let r = quadratic(&num(&fr.0, 1), &num(&fr.0, 0), &num(p, 2), &num(p, 1), &num(p, 0), *m, x)?;
                return done("Complete the square in the denominator", f0, x, mul(&scale, &r), vec![]);
            }
        }
        if fs.iter().all(|(p, m)| p.degree(v) == 1 && *m == 1) && (fr.0.degree(v) as usize) < fs.len() {
            let ne = c.expr(&fr.0);
            let mut out = vec![];
            for (j, (p, _)) in fs.iter().enumerate() {
                let root = neg(&div(&num(p, 0), &num(p, 1)));
                let others = times(fs.iter().enumerate().filter(|(l, _)| *l != j).map(|(_, (o, _))| c.expr(o)).collect());
                let res = together(&div(&subst(&ne, x, &root), &mul(&num(p, 1), &subst(&others, x, &root))));
                out.push(mul(&res, &log(&c.expr(p))));
            }
            return done("Split into partial fractions by residues", f0, x, mul(&scale, &plus(out)), vec![]);
        }
        None
    }

    // ---------- products with polynomials ----------
    /// P(x) times exp, sin, cos (tabular integration by parts), or P(x) log(x)^n.
    fn poly_times(&mut self, f0: &Expr, x: &Expr) -> Ans {
        let a = f0.args_of("Times").map_or(vec![f0.clone()], |v| v.to_vec());
        let (p, g): (Vec<Expr>, Vec<Expr>) = a.into_iter().partition(|t| {
            let (b, n) = t.base_exp();
            coeffs(&b, x).is_some() && n.as_i64().is_some_and(|n| n > 0)
        });
        if g.len() != 1 || p.is_empty() {
            return None;
        }
        let (p, g) = (expand(&times(p)), &g[0]);
        let good = match g.head_name()? {
            "Sin" | "Cos" | "Sinh" | "Cosh" => linear(&g.args()[0], x).is_some(),
            "Power" => !g.args()[0].contains(x) && linear(&g.args()[1], x).is_some(),
            _ => false,
        };
        if !good {
            return None;
        }
        let (mut dv, mut du, mut out, mut sg, mut kids) = (g.clone(), p, vec![], 1, vec![]);
        while !du.is_int(0) {
            if out.len() > 60 {
                return None;
            }
            let v = self.table(&dv, x).or_else(|| self.run(&dv, x))?.0;
            if kids.len() < 4 {
                kids.push(Step::new(format!("By parts with u = ⟦{du}⟧, dv = ⟦{dv}⟧ d{x}"), inert(&dv, x), v.clone(), vec![]));
            }
            out.push(times(vec![i(sg), du.clone(), v.clone()]));
            du = expand(&d(&du, x));
            dv = v;
            sg = -sg;
        }
        done("Integrate by parts repeatedly: differentiate the polynomial, integrate the other factor", f0, x, plus(out), kids)
    }
    /// e^(ax) sin(bx) and e^(ax) cos(bx)
    fn exp_trig(&mut self, f0: &Expr, x: &Expr) -> Ans {
        let a = f0.args_of("Times")?;
        let e = a.iter().find(|t| t.args_of("Power").is_some_and(|p| !p[0].contains(x)))?;
        let t = a.iter().find(|t| matches!(t.head_name(), Some("Sin" | "Cos")))?;
        let u = &t.args()[0];
        let k = expand(&mul(&e.args()[1], &log(&e.args()[0])));
        let ((ka, _), (b, _)) = (linear(&k, x)?, linear(u, x)?);
        let den = powi(&expand(&add(&powi(&ka, 2), &powi(&b, 2))), -1);
        let (sn, cs) = (f("Sin", u), f("Cos", u));
        if a.len() == 2 {
            let body = if t.head_name() == Some("Sin") {
                sub(&mul(&ka, &sn), &mul(&b, &cs))
            } else {
                add(&mul(&ka, &cs), &mul(&b, &sn))
            };
            return done("Integrate by parts twice and solve for the original integral", f0, x, times(vec![e.clone(), body, den]), vec![]);
        }
        // Extra polynomial factor: by parts once more
        let rest: Vec<Expr> = a.iter().filter(|z| *z != e && *z != t).cloned().collect();
        let p = expand(&times(rest));
        coeffs(&p, x)?;
        let (v, st) = self.exp_trig(&mul(e, t), x)?;
        let (w, st2) = self.run(&expand(&mul(&d(&p, x), &expand(&v))), x)?;
        done("Integrate by parts", f0, x, sub(&mul(&p, &v), &w), vec![st, st2])
    }
    /// sin^m cos^n of one angle
    fn trig_powers(&mut self, f0: &Expr, x: &Expr) -> Ans {
        let fs = f0.args_of("Times").map_or(vec![f0.clone()], |v| v.to_vec());
        let (mut m, mut n, mut u) = (0i64, 0i64, None);
        let mut angles = vec![];
        for t in &fs {
            let (b, k) = t.base_exp();
            let k = k.as_i64()?;
            let w = b.args().first()?;
            match b.head_name()? {
                "Sin" => m += k,
                "Cos" => n += k,
                "Tan" => { m += k; n -= k }
                "Cot" => { m -= k; n += k }
                "Sec" => n -= k,
                "Csc" => m -= k,
                _ => return None,
            }
            if !angles.contains(w) {
                angles.push(w.clone());
            }
            u = Some(w.clone());
        }
        if angles.len() > 1 {
            if m < 0 || n < 0 {
                return None;
            }
            let g = trig_reduce(f0);
            if g == *f0 || g.any(&mut |t| t.args_of("Times").is_some_and(|a| a.iter().filter(|y| matches!(y.base_exp().0.head_name(), Some("Sin" | "Cos"))).count() > 1)) {
                return None;
            }
            let (r, st) = self.run(&g, x)?;
            return done("Use product-to-sum identities", f0, x, r, vec![st]);
        }
        let u = u?;
        let (a, _) = linear(&u, x)?;
        let t = self.var();
        let one_minus = sub(&i(1), &powi(&t, 2));
        let (sn, cs) = (f("Sin", &u), f("Cos", &u));
        if n.rem_euclid(2) == 1 && (n > 0 || m >= 0 || m % 2 == 0) {
            let g = mul(&powi(&t, m), &powi(&one_minus, (n - 1) / 2));
            let (r, st) = self.run(&if (n - 1) / 2 >= 0 { expand(&g) } else { g }, &t)?;
            return done(&format!("Substitute ⟦{t}⟧ = ⟦{sn}⟧, using cos² = 1 − sin²"), f0, x, div(&subst(&r, &t, &sn), &a), vec![st]);
        }
        if m.rem_euclid(2) == 1 {
            let g = neg(&mul(&powi(&t, n), &powi(&one_minus, (m - 1) / 2)));
            let (r, st) = self.run(&if (m - 1) / 2 >= 0 { expand(&g) } else { g }, &t)?;
            return done(&format!("Substitute ⟦{t}⟧ = ⟦{cs}⟧, using sin² = 1 − cos²"), f0, x, div(&subst(&r, &t, &cs), &a), vec![st]);
        }
        if m >= 0 && n >= 0 {
            let g = trig_reduce(f0);
            if g == *f0 {
                return None;
            }
            let (r, st) = self.run(&g, x)?;
            return done("Use half-angle identities to remove even powers", f0, x, r, vec![st]);
        }
        // Even total: t = tan u, sin^2 = t^2/(1+t^2), cos^2 = 1/(1+t^2), du = dt/(1+t^2)
        let g = mul(&powi(&t, m), &powi(&add(&i(1), &powi(&t, 2)), -(m + n) / 2 - 1));
        let (r, st) = self.run(&expand(&g), &t)?;
        let back = subst(&subst(&r, &f("ArcTan", &t), &u), &t, &f("Tan", &u));
        done(&format!("Substitute ⟦{t}⟧ = ⟦{}⟧", f("Tan", &u)), f0, x, div(&back, &a), vec![st])
    }

    // ---------- substitution ----------
    fn substitution(&mut self, f0: &Expr, x: &Expr) -> Ans {
        let mut cands: Vec<Expr> = vec![];
        f0.any(&mut |t| {
            let mut push = |c: &Expr| {
                if c != x && c.contains(x) && !cands.contains(c) && !c.is_number() {
                    cands.push(c.clone());
                }
            };
            if let Some([b, n]) = t.args_of("Power") {
                push(b);
                push(n);
                push(t);
            } else if t.head_name().is_some_and(|h| !matches!(h, "Times" | "Plus")) {
                push(t);
                t.args().iter().for_each(&mut push);
            }
            false
        });
        // x^k substitutions such as u = x^2 inside x/(1+x^4)
        if let Some((c, fr)) = ratform(f0) {
            if let Some(v) = c.kernels.iter().position(|t| t == x) {
                let g = [&fr.0, &fr.1].iter().flat_map(|p| p.terms().map(|(m, _)| *m.get(v).unwrap_or(&0) as i64)).collect::<Vec<_>>();
                for k in 2..=6 {
                    let dn = fr.1.terms().all(|(m, _)| *m.get(v).unwrap_or(&0) as i64 % k == 0);
                    if dn && !g.is_empty() && !cands.contains(&powi(x, k)) {
                        cands.push(powi(x, k));
                    }
                }
            }
        }
        cands.sort_by_key(|c| std::cmp::Reverse(c.leaves()));
        cands.truncate(14);
        for u in cands {
            if u == *f0 {
                continue;
            }
            let du = d(&u, x);
            if du.is_int(0) || du.contains(&s("ComplexInfinity")) {
                continue;
            }
            let g = together(&div(f0, &du));
            let t = self.var();
            let g1 = replace_power(&g, &u, &t);
            let g1 = if g1.contains(x) {
                // Solve u = t for x when u is linear in some power of x: x^2 = (t - b)/a
                match invert_monomial(&u, x, &t) {
                    Some((xk, val)) => replace_power(&g, &xk, &val),
                    None => match u.args_of("Log") {
                        // u = ln x means x = e^u
                        Some([y]) if y == x => subst(&g1, x, &exp(&t)),
                        _ => g1,
                    },
                }
            } else {
                g1
            };
            if g1.contains(x) || g1.leaves() > 3 * f0.leaves() + 20 {
                self.fresh -= 1;
                continue;
            }
            if let Some((r, st)) = self.run(&g1, &t) {
                let back = subst(&r, &t, &u);
                return done(&format!("Substitute ⟦{t}⟧ = ⟦{u}⟧, so d{t} = ⟦{}⟧ d{x}", paren(&du)), f0, x, back, vec![st]);
            }
            self.fresh = self.fresh.saturating_sub(1);
        }
        None
    }

    // ---------- radicals ----------
    /// P(x) / sqrt(a x^2 + b x + c) and P(x) sqrt(...), by undetermined coefficients.
    fn quadratic_root(&mut self, f0: &Expr, x: &Expr) -> Ans {
        let mut root = None;
        f0.any(&mut |t| {
            if let Some([b, n]) = t.args_of("Power") {
                if n.as_rat().is_some_and(|r| *r.den() == 2.into()) && b.contains(x) && coeffs(b, x).is_some_and(|c| c.len() == 3) {
                    root = Some(b.clone());
                }
            }
            root.is_some()
        });
        let y = root?;
        let cs = coeffs(&y, x)?;
        let (c0, b, a) = (&cs[0], &cs[1], &cs[2]);
        let rt = sqrt(&y);
        // f0 = P / sqrt(y)
        let p = together(&mul(f0, &rt));
        let base = |_: &mut Self| -> Option<Expr> {
            // integral of 1/sqrt(y)
            let disc = expand(&sub(&powi(b, 2), &times(vec![i(4), a.clone(), c0.clone()])));
            let lin = add(&times(vec![i(2), a.clone(), x.clone()]), b);
            let sa = numeric::sign_real(a);
            if sa == Some(-1) || (sa.is_none() && looks_neg(a)) {
                let m = neg(a);
                let arg = simplify(&neg(&div(&lin, &sqrt(&disc))));
                return Some(mul(&power(&m, &q(-1, 2)), &f("ArcSin", &arg)));
            }
            if b.is_int(0) && numeric::sign_real(c0) == Some(1) {
                return Some(mul(&power(a, &q(-1, 2)), &f("ArcSinh", &mul(&sqrt(&div(a, c0)), x))));
            }
            let sq = sqrt(a);
            Some(mul(&powi(&sq, -1), &log(&add(&lin, &times(vec![i(2), sq.clone(), rt.clone()])))))
        };
        if let Some(pc) = coeffs(&p, x) {
            // Integral = Q sqrt(y) + lambda * integral(1/sqrt y), deg Q = deg P - 1:
            // P = Q' y + Q y'/2 + lambda
            let n = pc.len() - 1;
            let mut qc = vec![i(0); n + 1];
            let mut rem = pc.clone();
            for k in (1..=n).rev() {
                // Leading x^k: q_(k-1) (k-1) a + q_(k-1) a = k a q_(k-1)
                let c = simplify(&div(&rem[k], &mul(&i(k as i64), a)));
                let j = k as i64 - 1;
                rem[k] = i(0);
                rem[k - 1] = expand(&sub(&rem[k - 1], &times(vec![c.clone(), b.clone(), add(&i(j), &q(1, 2))])));
                if k >= 2 {
                    rem[k - 2] = expand(&sub(&rem[k - 2], &times(vec![c.clone(), i(j), c0.clone()])));
                }
                qc[k - 1] = c;
            }
            let lam = simplify(&rem[0]);
            let mut r = mul(&from_coeffs(&qc, x), &rt);
            if !lam.is_int(0) {
                r = add(&r, &mul(&lam, &base(self)?));
            }
            return done("Reduce to ∫ dx/√(quadratic) by matching coefficients", f0, x, r, vec![]);
        }
        // Euler substitution turns everything else into a rational function.
        let t = self.var();
        let (xs, rs, back) = if numeric::sign_real(a) == Some(1) {
            // sqrt(y) = t - sqrt(a) x
            let sa = sqrt(a);
            let xs = div(&sub(&powi(&t, 2), c0), &add(b, &times(vec![i(2), sa.clone(), t.clone()])));
            (xs.clone(), sub(&t, &mul(&sa, &xs)), add(&rt, &mul(&sa, x)))
        } else if numeric::sign_real(c0) == Some(1) {
            // sqrt(y) = x t + sqrt(c)
            let sc = sqrt(c0);
            let xs = div(&sub(&times(vec![i(2), sc.clone(), t.clone()]), b), &sub(a, &powi(&t, 2)));
            (xs.clone(), add(&mul(&xs, &t), &sc), div(&sub(&rt, &sc), x))
        } else {
            return None;
        };
        let z = s("\u{1}r");
        let g = canon(&replace_power(f0, &rt, &z).subst_raw(x, &xs).subst_raw(&z, &rs));
        let g = together(&mul(&g, &d(&xs, &t)));
        let (r, st) = self.run(&g, &t)?;
        done("Euler substitution removes the square root", f0, x, subst(&r, &t, &back), vec![st])
    }
    /// Rational in x and (a x + b)^(1/n)
    fn linear_root(&mut self, f0: &Expr, x: &Expr) -> Ans {
        let (mut base, mut l, mut ok) = (None::<Expr>, 1i64, true);
        f0.any(&mut |t| {
            if let Some([b, n]) = t.args_of("Power") {
                if let (true, Some(r)) = (b.contains(x), n.as_rat()) {
                    if !r.is_int() {
                        ok &= base.as_ref().is_none_or(|p| p == b) && linear(b, x).is_some();
                        base = Some(b.clone());
                        l = quod_num::Int::from(l).lcm(r.den()).to_i64().unwrap_or(1);
                    }
                }
            }
            false
        });
        let b = base.filter(|_| ok && l <= 12)?;
        let (a, c) = linear(&b, x)?;
        let t = self.var();
        let rt = power(&b, &q(1, l));
        let g = replace_power(f0, &rt, &t);
        let g = subst(&g, x, &div(&sub(&powi(&t, l), &c), &a));
        if g.contains(x) {
            return None;
        }
        let g = together(&times(vec![g, i(l), powi(&t, l - 1), powi(&a, -1)]));
        let (r, st) = self.run(&g, &t)?;
        done(&format!("Substitute ⟦{t}⟧ = ⟦{rt}⟧ to clear the root"), f0, x, subst(&r, &t, &rt), vec![st])
    }

    // ---------- by parts ----------
    fn parts(&mut self, f0: &Expr, x: &Expr) -> Ans {
        let a = f0.args_of("Times").map_or(vec![f0.clone()], |v| v.to_vec());
        let rank = |t: &Expr| match t.base_exp().0.head_name() {
            Some("Log") => 0,
            Some("ArcTan" | "ArcSin" | "ArcCos" | "ArcSinh" | "ArcTanh" | "ArcCosh" | "Erf") => 1,
            _ => 9,
        };
        let k = (0..a.len()).filter(|&k| rank(&a[k]) < 9 && a[k].base_exp().1.as_i64().is_some_and(|n| n > 0)).min_by_key(|&k| rank(&a[k]));
        let (u, dv) = match k {
            Some(k) => (a[k].clone(), times(a.iter().enumerate().filter(|(j, _)| *j != k).map(|t| t.1.clone()).collect())),
            None => {
                // x times something integrable, e.g. x sec^2 x
                let k = a.iter().position(|t| coeffs(t, x).is_some())?;
                if a.len() < 2 {
                    return None;
                }
                (a[k].clone(), times(a.iter().enumerate().filter(|(j, _)| *j != k).map(|t| t.1.clone()).collect()))
            }
        };
        let (v, st) = self.run(&dv, x)?;
        let g = together(&mul(&v, &d(&u, x)));
        if g.leaves() > 6 * f0.leaves() + 20 {
            return None;
        }
        let (w, st2) = self.run(&g, x)?;
        done(&format!("Integrate by parts with u = ⟦{u}⟧, dv = ⟦{dv}⟧ d{x}"), f0, x, sub(&mul(&u, &v), &w), vec![st, st2])
    }
    /// t = tan(x/2) for rational functions of sine and cosine
    fn weierstrass(&mut self, f0: &Expr, x: &Expr) -> Ans {
        if !has(f0, &["Sin", "Cos", "Tan", "Cot", "Sec", "Csc"]) {
            return None;
        }
        let e = to_sincos(f0);
        let mut ang: Option<Expr> = None;
        let mut ok = true;
        e.any(&mut |t| {
            if matches!(t.head_name(), Some("Sin" | "Cos")) && t.contains(x) {
                ok &= ang.as_ref().is_none_or(|a| *a == t.args()[0]);
                ang = Some(t.args()[0].clone());
            }
            false
        });
        let u = ang.filter(|_| ok)?;
        let (a, _) = linear(&u, x)?;
        let t = self.var();
        let den = powi(&add(&i(1), &powi(&t, 2)), -1);
        let g = e
            .subst_raw(&f("Sin", &u), &times(vec![i(2), t.clone(), den.clone()]))
            .subst_raw(&f("Cos", &u), &mul(&sub(&i(1), &powi(&t, 2)), &den));
        let g = together(&times(vec![canon(&g), i(2), den, powi(&a, -1)]));
        if g.contains(x) {
            return None;
        }
        let (r, st) = self.run(&g, &t)?;
        let h = f("Tan", &expand(&mul(&q(1, 2), &u)));
        done(&format!("Substitute ⟦{t}⟧ = ⟦{h}⟧ (Weierstrass)"), f0, x, subst(&r, &t, &h), vec![st])
    }
}
fn hyper_exp(e: &Expr) -> Expr {
    let g = map(e, &|t| {
        let (a, b) = (exp(t.args().first()?), exp(&neg(t.args().first()?)));
        Some(match t.head_name()? {
            "Sinh" => mul(&q(1, 2), &sub(&a, &b)),
            "Cosh" => mul(&q(1, 2), &add(&a, &b)),
            "Tanh" => div(&sub(&a, &b), &add(&a, &b)),
            _ => return None,
        })
    });
    if g == *e { g } else { expand(&g) }
}
fn paren(e: &Expr) -> String {
    if e.args_of("Plus").is_some() { format!("({e})") } else { e.to_string() }
}
fn looks_neg(e: &Expr) -> bool {
    crate::funcs::looks_negative(e)
}
fn has(e: &Expr, hs: &[&str]) -> bool {
    e.any(&mut |t| t.head_name().is_some_and(|h| hs.contains(&h)))
}
/// Replace u by t, seeing through integer powers: x^4 = (x^2)^2, e^(2x) = (e^x)^2.
pub fn replace_power(e: &Expr, u: &Expr, t: &Expr) -> Expr {
    let (ub, un) = u.base_exp();
    fn go(e: &Expr, u: &Expr, ub: &Expr, un: &Expr, t: &Expr) -> Expr {
        if e == u {
            return t.clone();
        }
        if let Some([b, n]) = e.args_of("Power") {
            if b == ub {
                if let Some(k) = div(n, un).as_i64() {
                    return powi(t, k);
                }
            }
        }
        match &**e {
            quod_expr::Node::Fn(h, a) => Expr::apply(h.clone(), a.iter().map(|x| go(x, u, ub, un, t)).collect()),
            _ => e.clone(),
        }
    }
    canon(&go(e, u, &ub, &un, t))
}
/// If u = a x^k + b, returns (x^k, (t - b)/a).
fn invert_monomial(u: &Expr, x: &Expr, t: &Expr) -> Option<(Expr, Expr)> {
    let c = coeffs(u, x)?;
    let k = c.len() - 1;
    if k == 0 || c[1..k].iter().any(|z| !z.is_int(0)) {
        return None;
    }
    Some((powi(x, k as i64), div(&sub(t, &c[0]), &c[k])))
}
/// Integral of (m x + n) / (a x^2 + b x + c)^k
fn quadratic(m: &Expr, n: &Expr, a: &Expr, b: &Expr, c: &Expr, k: u32, x: &Expr) -> Option<Expr> {
    let y = plus(vec![mul(a, &powi(x, 2)), mul(b, x), c.clone()]);
    let two_a = mul(&i(2), a);
    let lin = add(&mul(&two_a, x), b);
    let dd = simplify(&sub(&times(vec![i(4), a.clone(), c.clone()]), &powi(b, 2))); // 4ac - b^2
    let rest = together(&sub(n, &div(&mul(m, b), &two_a)));
    let j = k as i64;
    // (m/2a) y'/y^k
    let first = if j == 1 { div(&mul(m, &log(&y)), &two_a) } else { times(vec![m.clone(), powi(&two_a, -1), q(1, 1 - j), powi(&y, 1 - j)]) };
    if rest.is_int(0) {
        return Some(first);
    }
    let base = |j: i64| -> Option<Expr> {
        // integral of 1/y^j by reduction to j = 1
        let sg = numeric::sign_real(&dd);
        let mut r = if sg == Some(-1) {
            let e = sqrt(&neg(&dd));
            mul(&powi(&e, -1), &sub(&log(&sub(&lin, &e)), &log(&add(&lin, &e))))
        } else if sg == Some(0) {
            return None;
        } else {
            let e = root_simple(&dd);
            times(vec![i(2), powi(&e, -1), f("ArcTan", &radsimp(&together(&div(&lin, &e))))])
        };
        for l in 2..=j {
            // I_l = lin/((l-1) D y^(l-1)) + 2a(2l-3)/((l-1) D) I_(l-1)
            let k = powi(&mul(&i(l - 1), &dd), -1);
            r = add(&times(vec![lin.clone(), k.clone(), powi(&y, 1 - l)]), &times(vec![i(2 * (2 * l - 3)), a.clone(), k, r]));
        }
        Some(r)
    };
    Some(add(&first, &mul(&rest, &base(j)?)))
}
/// sqrt with perfect squares taken out as plain variables: sqrt(4 a^2) = 2a.
/// The arctangent formula is even in this root, so either sign gives the same function.
fn root_simple(e: &Expr) -> Expr {
    let g = factor(e);
    let fs = g.args_of("Times").map_or(vec![g.clone()], |v| v.to_vec());
    times(
        fs.iter()
            .map(|t| {
                let (b, n) = t.base_exp();
                match n.as_i64() {
                    Some(n) if n % 2 == 0 && !b.is_number() => powi(&b, n / 2),
                    _ => sqrt(t),
                }
            })
            .collect(),
    )
}
/// (n3 x^3 + ... + n0)/(x^4 + p x^2 + q) by factoring over the reals.
fn quartic(n: &[Rat], p: &[Rat], x: &Expr) -> Option<Expr> {
    let l = p[4].clone();
    let e = |r: Rat| Expr::rat(r);
    if !p[3].is_zero() || !p[1].is_zero() {
        return None;
    }
    let (pp, qq) = (&p[2] / &l, &p[0] / &l);
    let nn: Vec<Expr> = (0..4).map(|k| e(n.get(k).cloned().unwrap_or(Rat::zero()) / l.clone())).collect();
    let disc = &pp * &pp - &qq * &Rat::from(4);
    if !disc.is_neg() {
        // x^2 = r1, r2 real: 1/((x^2-r1)(x^2-r2)) splits by residues in x^2
        let sd = sqrt(&e(disc));
        let r1 = mul(&q(1, 2), &add(&e(-&pp), &sd));
        let r2 = mul(&q(1, 2), &sub(&e(-&pp), &sd));
        let part = |r: &Expr, o: &Expr| -> Option<Expr> {
            let k = powi(&sub(r, o), -1);
            let m = expand(&mul(&k, &add(&mul(&nn[3], r), &nn[1])));
            let c = expand(&mul(&k, &add(&mul(&nn[2], r), &nn[0])));
            quadratic(&m, &c, &i(1), &i(0), &neg(r), 1, x)
        };
        return Some(add(&part(&r1, &r2)?, &part(&r2, &r1)?));
    }
    // (x^2 + a x + b)(x^2 - a x + b) with b = sqrt(q), a = sqrt(2b - p)
    let b = sqrt(&e(qq));
    let a = sqrt(&simplify(&sub(&mul(&i(2), &b), &e(pp))));
    let sd = &nn[3];
    let bd_sum = div(&nn[0], &b);
    let bd_diff = div(&sub(&nn[1], &mul(&b, sd)), &a);
    let ca_diff = div(&sub(&nn[2], &bd_sum), &a);
    let h = q(1, 2);
    let (ca, cc) = (mul(&h, &sub(sd, &ca_diff)), mul(&h, &add(sd, &ca_diff)));
    let (cb, cdd) = (mul(&h, &sub(&bd_sum, &bd_diff)), mul(&h, &add(&bd_sum, &bd_diff)));
    let r = |z: &Expr| radsimp(&expand(z));
    Some(add(&quadratic(&r(&ca), &r(&cb), &i(1), &a, &b, 1, x)?, &quadratic(&r(&cc), &r(&cdd), &i(1), &neg(&a), &b, 1, x)?))
}

pub enum Definite {
    /// value, derivation, true when continuity on the interval was proved
    Value(Expr, Vec<Step>, bool),
    Diverges(String),
    Numeric(f64),
    Unknown,
}
/// Is F provably finite and continuous on [a, b]? Interval arithmetic over a subdivision:
/// a finite enclosure on every piece rules out poles and branch points.
pub fn continuous_on(e: &Expr, x: &Expr, a: &Expr, b: &Expr) -> bool {
    use quod_num::Ball;
    let (Some(lo), Some(hi)) = (numeric::ball_const(a, 60), numeric::ball_const(b, 60)) else { return false };
    let one = quod_num::Int::ONE.shl(60);
    let (lo, hi) = (Rat::new(lo.lo(), one.clone()), Rat::new(hi.hi(), one));
    fn go(e: &Expr, x: &Expr, lo: &Rat, hi: &Rat, depth: u32) -> bool {
        if numeric::ball(e, &[(x.clone(), Ball::interval(lo, hi, 60))], 60).is_some() {
            return true;
        }
        if depth == 0 {
            return false;
        }
        let m = (lo + hi) * Rat::frac(1, 2);
        go(e, x, lo, &m, depth - 1) && go(e, x, &m, hi, depth - 1)
    }
    go(e, x, &lo, &hi, 7)
}
pub fn definite(f0: &Expr, x: &Expr, a: &Expr, b: &Expr) -> Definite {
    if a == b {
        return Definite::Value(i(0), vec![], true);
    }
    // Symbolic endpoints: the formula holds wherever the integrand is continuous between them.
    let symbolic = !a.variables().is_empty() || !b.variables().is_empty() || !f0.variables().iter().all(|v| v == x);
    let (fa, fb) = (numeric::eval(a, &[]).map(|v| v.re), numeric::eval(b, &[]).map(|v| v.re));
    if let (Some(p), Some(r)) = (fa, fb) {
        if p > r {
            return match definite(f0, x, b, a) {
                Definite::Value(v, st, ok) => Definite::Value(simplify(&neg(&v)), st, ok),
                Definite::Numeric(v) => Definite::Numeric(-v),
                o => o,
            };
        }
    }
    // |u| changes formula where u crosses zero: integrate each side separately.
    let mut inner = None;
    f0.any(&mut |t| {
        if inner.is_none() && t.head_name() == Some("Abs") && t.contains(x) {
            inner = Some(t.args()[0].clone());
        }
        inner.is_some()
    });
    if let (Some(u), false, Some(p), Some(r)) = (inner, symbolic, fa, fb) {
        let Some(z) = crate::solve::solve(&u, x).filter(|z| z.complete && !z.approx) else { return Definite::Unknown };
        let mut cuts: Vec<Expr> = z.roots.into_iter().filter(|c| numeric::real(c).is_some_and(|c| c > p && c < r)).collect();
        cuts.sort_by(|a, b| numeric::real(a).unwrap().total_cmp(&numeric::real(b).unwrap()));
        cuts.insert(0, a.clone());
        cuts.push(b.clone());
        let (mut parts, mut kids) = (vec![], vec![]);
        for w in cuts.windows(2) {
            let (l, h) = (numeric::real(&w[0]).unwrap_or(f64::NEG_INFINITY), numeric::real(&w[1]).unwrap_or(f64::INFINITY));
            let m = if l.is_finite() && h.is_finite() { (l + h) / 2.0 } else if l.is_finite() { l + 1.0 } else if h.is_finite() { h - 1.0 } else { 0.0 };
            let sg = if numeric::at(&u, x, m).unwrap_or(1.0) < 0.0 { neg(&u) } else { u.clone() };
            match definite(&canon(&f0.subst_raw(&f("Abs", &u), &sg)), x, &w[0], &w[1]) {
                Definite::Value(v, ..) => {
                    let piece = Expr::call("Integrate", vec![f0.clone(), Expr::list(vec![x.clone(), w[0].clone(), w[1].clone()])]);
                    kids.push(Step::new("On this piece the absolute value has a fixed sign", piece, v.clone(), vec![]));
                    parts.push(v);
                }
                o => return o,
            }
        }
        return Definite::Value(simplify(&plus(parts)), kids, false);
    }
    let anti = integrate(f0, x);
    let numeric_value = || -> Option<f64> {
        if symbolic { None } else { numeric::quad(f0, x, fa?, fb?).map(|v| v.0) }
    };
    let Some((big, st)) = anti else {
        return numeric_value().map_or(Definite::Unknown, Definite::Numeric);
    };
    let value_at = |p: &Expr, right: bool| -> Option<Expr> {
        if !is_infinite(p) {
            let v = subst(&big, x, p);
            let bad = ["ComplexInfinity", "Indeterminate", "Infinity"].iter().any(|n| v.contains(&s(n)));
            if !bad {
                return Some(v);
            }
        }
        match crate::series::limit(&big, x, p, if right { crate::series::Side::Left } else { crate::series::Side::Right })? {
            Ok(v) if !v.is_sym("Indeterminate") => Some(v),
            _ => None,
        }
    };
    let finish = |v: Expr, mut st: Step, proved: bool| {
        st.rule = format!("Find an antiderivative: {}", st.rule);
        let ends = Step::new(
            "Fundamental theorem of calculus: evaluate at the endpoints and subtract",
            Expr::call("Integrate", vec![f0.clone(), Expr::list(vec![x.clone(), a.clone(), b.clone()])]),
            v.clone(),
            vec![],
        );
        Definite::Value(v, vec![st, ends], proved)
    };
    if symbolic {
        return match (value_at(b, true), value_at(a, false)) {
            (Some(p), Some(r)) => finish(simplify(&sub(&p, &r)), st, false),
            _ => Definite::Unknown,
        };
    }
    let finite = !is_infinite(a) && !is_infinite(b);
    let proved = finite && continuous_on(&big, x, a, b) && continuous_on(f0, x, a, b);
    let v = match (value_at(b, true), value_at(a, false)) {
        (Some(p), Some(r)) => simplify(&sub(&p, &r)),
        _ => return numeric_value().map_or(Definite::Unknown, Definite::Numeric),
    };
    if proved {
        return finish(v, st, true);
    }
    // Improper or uncertain: look for interior poles before trusting the endpoints.
    if let Some(p) = interior_pole(f0, x, fa.unwrap(), fb.unwrap()) {
        return Definite::Diverges(format!("the integrand blows up near {x} = {}", (p * 1e6).round() / 1e6 + 0.0));
    }
    if is_infinite(&v) || v.is_sym("Indeterminate") {
        return Definite::Diverges("the area grows without bound".into());
    }
    let nv = numeric_value();
    match (nv, numeric::eval(&v, &[])) {
        (Some(n), Some(w)) if w.im.abs() < 1e-8 && (n - w.re).abs() <= 1e-5 * (1.0 + n.abs()) => finish(v, st, false),
        // The antiderivative jumped between branches: integrate piecewise across the jump.
        (Some(n), _) => piecewise(&big, x, a, b, n).map_or(Definite::Numeric(n), |v| finish(v, st, false)),
        (None, _) => Definite::Unknown,
    }
}
/// Repair a jump of the antiderivative at one interior point using one-sided limits.
fn piecewise(big: &Expr, x: &Expr, a: &Expr, b: &Expr, target: f64) -> Option<Expr> {
    let (lo, hi) = (numeric::real(a)?, numeric::real(b)?);
    let at = |p: &Expr, sd| crate::series::limit(big, x, p, sd)?.ok();
    use crate::series::Side::*;
    let mut total = sub(&at(b, Left)?, &at(a, Right)?);
    for k in -48i64..=48 {
        for den in [12] {
            for p in [mul(&q(k, den), &s("Pi")), q(k, den)] {
                let Some(v) = numeric::real(&p) else { continue };
                if v <= lo + 1e-9 || v >= hi - 1e-9 {
                    continue;
                }
                let (l, r) = (numeric::at(big, x, v - 1e-7), numeric::at(big, x, v + 1e-7));
                if let (Some(l), Some(r)) = (l, r) {
                    if (l - r).abs() > 1e-3 {
                        total = add(&total, &sub(&at(&p, Left)?, &at(&p, Right)?));
                    }
                }
            }
        }
    }
    let v = simplify(&total);
    if (numeric::real(&v)? - target).abs() <= 1e-6 * (1.0 + target.abs()) { Some(v) } else { None }
}
/// A point strictly inside (a, b) where |f| diverges like a non-integrable pole.
fn interior_pole(f0: &Expr, x: &Expr, a: f64, b: f64) -> Option<f64> {
    let (lo, hi) = (a.max(-1e3), b.min(1e3));
    let g = powi(f0, -1);
    let n = 4000;
    let h = (hi - lo) / n as f64;
    let val = |t: f64| numeric::at(&g, x, t);
    let mut best = vec![];
    for k in 1..n {
        let t = lo + h * k as f64;
        let (l, m, r) = (val(t - h), val(t), val(t + h));
        if let (Some(l), Some(r)) = (l, r) {
            let m = m.unwrap_or(0.0);
            if (l.signum() != r.signum() && l != 0.0 && r != 0.0) || (m.abs() <= l.abs() && m.abs() <= r.abs()) {
                best.push(t);
            }
        }
    }
    for t in best {
        // Home in on the minimum of |1/f|, then test the growth rate of f there.
        let (mut u, mut w) = (t - h, t + h);
        for _ in 0..200 {
            let (p, r) = (u + (w - u) * 0.382, u + (w - u) * 0.618);
            if val(p).map_or(0.0, f64::abs) < val(r).map_or(0.0, f64::abs) { w = r } else { u = p }
        }
        let c = (u + w) / 2.0;
        if c <= a + 1e-9 || c >= b - 1e-9 {
            continue;
        }
        let big = |e: f64| numeric::at(f0, x, c + e).map_or(0.0, f64::abs);
        let (p, r) = (big(1e-3), big(1e-5));
        if r > 1e3 && r / p > 50.0 {
            return Some(c);
        }
    }
    None
}
