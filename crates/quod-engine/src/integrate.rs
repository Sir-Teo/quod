//! Symbolic integration. Every rule records a step, and nothing leaves this module
//! until the independent checker (or, failing that, dense sampling) agrees with it.
use crate::arith::*;
use crate::diff::{d, Step};
use crate::numeric;
use crate::simplify::*;
use quod_expr::Expr;
use quod_num::{work, Rat};
use quod_poly::Poly;
use std::collections::HashMap;

type Ans = Option<(Expr, Step)>;
struct Ctx {
    depth: u32,
    budget: u32,
    seen: Vec<Expr>,
    fresh: u32,
    /// Different ways lead to the same integrand or parts, and to make them simpler takes longer than all other steps.
    simpler: HashMap<Expr, Expr>,
    /// The integrand that comes next was made by a substitution u = a x + b.
    line: bool,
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
    if !crate::cases::has(f0, x) {
        return ordinary(f0, x);
    }
    // The rules know |u| and its sign, and x |x|/2 reads better than two cases. But they take a derivative for all there is
    // to say, and a function that jumps has one as well.
    if !crate::cases::chooses(f0, x) {
        let r = ordinary(f0, x);
        if r.as_ref().is_some_and(|r| crate::cases::integral_proved(&r.0, f0, x)) {
            return r;
        }
        return crate::cases::antiderivative(f0, x).or(r);
    }
    crate::cases::antiderivative(f0, x)
}
fn ordinary(f0: &Expr, x: &Expr) -> Ans {
    let mut c = Ctx { depth: 0, budget: 400, seen: vec![], fresh: 0, simpler: HashMap::new(), line: false };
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
        let line = std::mem::take(&mut self.line);
        if self.depth > 12 || self.budget == 0 || self.seen.contains(f0) {
            return None;
        }
        self.budget -= 1;
        self.depth += 1;
        self.seen.push(f0.clone());
        let r = self.rules(f0, x, line);
        self.seen.pop();
        self.depth -= 1;
        r
    }
    fn var(&mut self) -> Expr {
        self.fresh += 1;
        s(if self.fresh == 1 { "u".to_string() } else { format!("u{}", self.fresh) }.as_str())
    }
    fn rules(&mut self, f0: &Expr, x: &Expr, line: bool) -> Ans {
        if !f0.contains(x) {
            return done("Integral of a constant", f0, x, mul(f0, x), vec![]);
        }
        // Constant factors
        if let Some(a) = f0.args_of("Times") {
            let (c, v): (Vec<Expr>, Vec<Expr>) = a.iter().cloned().partition(|t| !t.contains(x));
            if !c.is_empty() {
                self.line = line;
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
        if let Some(r) = self.substitution(f0, x, line) {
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
        type Way = fn(&mut Ctx, &Expr) -> Expr;
        let ways: [(Way, &str); 5] = [
            (|_, f| expand(f), "Expand the integrand"),
            (|_, f| hyper_exp(f), "Write the hyperbolic functions as exponentials"),
            (|_, f| to_sincos(f), "Rewrite in terms of sine and cosine"),
            (|_, f| trig_reduce(f), "Use product-to-sum identities"),
            (|c, f| simplify_with(f, &mut c.simpler), "Simplify the integrand"),
        ];
        for (way, why) in ways {
            let g = way(self, f0);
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
                            None => self.substitution(&g, x, false)?.0,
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
    /// `line`: there was one of the form u = a x + b just before. Another says nothing new, and a product of n sines would be
    /// tried in n! orders.
    fn substitution(&mut self, f0: &Expr, x: &Expr, line: bool) -> Ans {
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
            let flat = !du.contains(x);
            if du.is_int(0) || flat && line || du.contains(&s("ComplexInfinity")) {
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
            self.line = flat;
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
        match e.node() {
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

#[derive(Clone)]
pub enum Definite {
    /// Value, derivation, and whether the antiderivative was proved continuous on the closed
    /// range, which makes the endpoint formula exact (also for an endpoint where f blows up).
    /// A value with parameters may need the conditions given by `definite_report`.
    Value(Expr, Vec<Step>, bool),
    Diverges(String),
    /// From quadrature, with its estimated error. May be complex.
    Numeric(numeric::Quad),
    Unknown,
}
/// Everything known about a definite integral.
#[derive(Clone)]
pub struct Report {
    pub value: Definite,
    /// Where a value with parameters was shown to hold. Empty means no restriction was found.
    pub conditions: Vec<Expr>,
    /// How often quadrature gave the same number as the closed form: once without parameters,
    /// otherwise at this many random parameter values that meet the conditions.
    pub tested: usize,
}
fn plain(value: Definite) -> Report {
    Report { value, conditions: vec![], tested: 0 }
}
/// Is F provably finite and continuous on [a, b]? Interval arithmetic over a subdivision:
/// a finite enclosure on every piece rules out poles and branch points.
pub fn continuous_on(e: &Expr, x: &Expr, a: &Expr, b: &Expr) -> bool {
    use quod_num::Ball;
    fn go(e: &Expr, x: &Expr, lo: &Rat, hi: &Rat, p: usize, depth: u32) -> bool {
        if numeric::ball(e, &[(x.clone(), Ball::interval(lo, hi, p))], p).is_some() {
            return true;
        }
        if depth == 0 {
            return false;
        }
        let m = (lo + hi) * Rat::frac(1, 2);
        go(e, x, lo, &m, p, depth - 1) && go(e, x, &m, hi, p, depth - 1)
    }
    [60, 200].into_iter().any(|p| {
        let (Some(lo), Some(hi)) = (numeric::ball_const(a, p), numeric::ball_const(b, p)) else { return false };
        let one = quod_num::Int::ONE.shl(p);
        go(e, x, &Rat::new(lo.lo(), one.clone()), &Rat::new(hi.hi(), one), p, 9)
    })
}
/// Value of an endpoint: finite or infinite, but real.
fn endpoint(e: &Expr) -> Option<f64> {
    if is_neg_infinity(e) {
        return Some(f64::NEG_INFINITY);
    }
    numeric::eval(e, &[]).filter(|v| v.im == 0.0 && !v.re.is_nan()).map(|v| v.re)
}
pub fn definite(f0: &Expr, x: &Expr, a: &Expr, b: &Expr) -> Definite {
    definite_report(f0, x, a, b).value
}
/// The integral of f0 over a..b with the conditions under which its value holds.
pub fn definite_report(f0: &Expr, x: &Expr, a: &Expr, b: &Expr) -> Report {
    // The evaluator and the answer page ask the same question in turn.
    type Memo = Vec<(Expr, Report)>;
    thread_local!(static MEMO: std::cell::RefCell<Memo> = const { std::cell::RefCell::new(vec![]) });
    let key = Expr::list(vec![f0.clone(), x.clone(), a.clone(), b.clone()]);
    if let Some(r) = MEMO.with(|m| m.borrow().iter().find(|t| t.0 == key).map(|t| t.1.clone())) {
        return r;
    }
    let r = work_out(f0, x, a, b);
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= 8 {
            m.remove(0);
        }
        m.push((key, r.clone()));
    });
    r
}
fn work_out(f0: &Expr, x: &Expr, a: &Expr, b: &Expr) -> Report {
    if x.as_sym().is_none() || a.contains(x) || b.contains(x) {
        return plain(Definite::Unknown);
    }
    let known = |v: &Expr| numeric::supported_at_all(v);
    if a == b {
        return plain(if known(f0) { Definite::Value(i(0), vec![], true) } else { Definite::Unknown });
    }
    let symbolic = !a.variables().is_empty() || !b.variables().is_empty() || !f0.variables().iter().all(|v| v == x);
    // A third of what is left; the numerical value needs the rest.
    let anti = || {
        let (r, stopped) = work::limited(work::left().min(crate::eval::WORK) / 3, || integrate(f0, x));
        r.filter(|_| stopped.is_none())
    };
    if symbolic && crate::cases::has(f0, x) {
        // The pieces of the antiderivative meet, so that it holds from anywhere to anywhere. Poles show up in the test.
        let found = || {
            let (big, st) = anti().filter(|(big, _)| crate::cases::integral_proved(big, f0, x))?;
            let v = simplify(&crate::cases::decided(&sub(&value_at(&big, x, b, true)?, &value_at(&big, x, a, false)?)));
            let mut vars: Vec<Expr> = f0.variables().into_iter().chain(a.variables()).chain(b.variables()).filter(|y| y != x).collect();
            vars.sort_by_key(|v| v.to_string());
            vars.dedup();
            let t = referee(f0, x, a, b, &vars, &[], Some(&v));
            (t.differed + t.diverged == 0 && t.agreed >= 4).then(|| Report { value: finish(f0, x, a, b, v, st, false), conditions: vec![], tested: t.agreed })
        };
        return found().unwrap_or(plain(Definite::Unknown));
    }
    if symbolic {
        return anti().map_or(plain(Definite::Unknown), |(big, st)| with_parameters(f0, x, a, b, &big, st));
    }
    // A complex endpoint would need a path.
    let (Some(p), Some(r)) = (endpoint(a), endpoint(b)) else { return plain(Definite::Unknown) };
    if p > r {
        let mut o = definite_report(f0, x, b, a);
        o.value = match o.value {
            Definite::Value(v, st, ok) => Definite::Value(simplify(&neg(&v)), st, ok),
            Definite::Numeric(q) => Definite::Numeric(numeric::Quad { val: q.val.scale(-1.0), ..q }),
            o => o,
        };
        return o;
    }
    let numeric_value = || match numeric::integral(f0, x, p, r) {
        Ok(q) => Definite::Numeric(q),
        Err(n @ numeric::NoQuad::Diverges(_)) => Definite::Diverges(n.reason(x).trim_start_matches("This integral diverges: ").into()),
        Err(_) => Definite::Unknown,
    };
    if crate::cases::has(f0, x) {
        let o = crate::cases::definite(f0, x, a, b).map_or(Definite::Unknown, |(v, st)| Definite::Value(v, st, false));
        // The pieces must add up to the numerical value of the whole.
        return match numeric_value() {
            Definite::Numeric(n) => match o {
                Definite::Value(v, ..) if !close(&v, &n) => plain(Definite::Numeric(n)),
                Definite::Value(..) => Report { tested: 1, ..plain(o) },
                _ => plain(Definite::Numeric(n)),
            },
            o => plain(o),
        };
    }
    let Some((big, st)) = anti() else { return plain(numeric_value()) };
    let finite = p.is_finite() && r.is_finite();
    // F continuous on [a, b] with F' = f inside: the integral is F(b) - F(a), even when f
    // itself is unbounded at isolated points.
    if finite && continuous_on(&big, x, a, b) && quod_check::prove_derivative(&big, x, f0) {
        let v = simplify(&sub(&subst(&big, x, b), &subst(&big, x, a)));
        return plain(finish(f0, x, a, b, v, st, true));
    }
    let n = numeric_value();
    if let Definite::Diverges(_) = n {
        return plain(n);
    }
    let (Some(u), Some(l)) = (value_at(&big, x, b, true), value_at(&big, x, a, false)) else { return plain(n) };
    let v = simplify(&sub(&u, &l));
    if matches!(n, Definite::Unknown) {
        // Between infinite ends and with F finite inside, F alone decides.
        let clean = |t: &Expr| finite_inside(&big, x, a, b) && t.variables().is_empty();
        if u.is_sym("Indeterminate") || l.is_sym("Indeterminate") {
            return plain(if clean(&v) { Definite::Diverges("the antiderivative keeps oscillating and settles on no value".into()) } else { n });
        }
        if (is_infinite(&u) != is_infinite(&l) || is_infinite(&v)) && clean(&v) {
            return plain(Definite::Diverges("the area grows without bound".into()));
        }
        // Convergence too slow for quadrature: the value rests on the limits of F alone.
        let ok = !is_infinite(&u) && !is_infinite(&l) && clean(&v);
        return plain(if ok { finish(f0, x, a, b, v, st, false) } else { n });
    }
    let Definite::Numeric(q) = n else { return plain(n) };
    if close(&v, &q) {
        return Report { tested: 1, ..plain(finish(f0, x, a, b, v, st, false)) };
    }
    // The antiderivative jumped between branches: integrate piecewise across the jump.
    match piecewise(&big, x, a, b, &q) {
        Some(v) => Report { tested: 1, ..plain(finish(f0, x, a, b, v, st, false)) },
        None => plain(Definite::Numeric(q)),
    }
}
fn finish(f0: &Expr, x: &Expr, a: &Expr, b: &Expr, v: Expr, mut st: Step, proved: bool) -> Definite {
    st.rule = format!("Find an antiderivative: {}", st.rule);
    let ends = Step::new(
        "Fundamental theorem of calculus: evaluate at the endpoints and subtract",
        Expr::call("Integrate", vec![f0.clone(), Expr::list(vec![x.clone(), a.clone(), b.clone()])]),
        v.clone(),
        vec![],
    );
    Definite::Value(v, vec![st, ends], proved)
}
/// Does the closed form match the quadrature, on the scale of the area involved?
fn close(v: &Expr, q: &numeric::Quad) -> bool {
    numeric::eval(v, &[]).is_some_and(|w| w.add(q.val.scale(-1.0)).abs() <= 1e-9 * q.mass + 4.0 * q.err)
}
/// F at an endpoint, as a one-sided limit where substitution fails.
fn value_at(big: &Expr, x: &Expr, p: &Expr, right: bool) -> Option<Expr> {
    if !is_infinite(p) {
        let v = subst(big, x, p);
        if !["ComplexInfinity", "Indeterminate", "Infinity"].iter().any(|n| v.contains(&s(n))) {
            return Some(v);
        }
    }
    crate::series::limit(big, x, p, if right { crate::series::Side::Left } else { crate::series::Side::Right })?.ok()
}
/// No singularity of F strictly between the ends, judged by intervals on 40 octaves.
fn finite_inside(big: &Expr, x: &Expr, a: &Expr, b: &Expr) -> bool {
    let (Some(p), Some(r)) = (endpoint(a), endpoint(b)) else { return false };
    let rat = |v: f64| Rat::from_f64(v).map_or(i(0), Expr::rat);
    let half = |from: f64, sg: f64, end: f64| {
        // Halve towards a finite end, double towards an infinite one
        (0..40).all(|k| {
            let (s, t) = if end.is_infinite() {
                (if k == 0 { 0.0 } else { 2f64.powi(k - 1) }, 2f64.powi(k))
            } else {
                let w = (end - from).abs();
                (w * (1.0 - 2f64.powi(-k)), w * (1.0 - 2f64.powi(-k - 1)))
            };
            let (u, v) = (from + sg * s, from + sg * t);
            u == v || continuous_on(big, x, &rat(u.min(v)), &rat(u.max(v)))
        })
    };
    let m = match (p.is_finite(), r.is_finite()) {
        (true, true) => (p + r) / 2.0,
        (true, false) => p + 1.0,
        (false, true) => r - 1.0,
        _ => 0.0,
    };
    half(m, 1.0, r) && half(m, -1.0, p)
}
// ---------- integrals with parameters ----------
/// Real points where F or f may break, in terms of the parameters.
#[derive(Default)]
struct Breaks {
    at: Vec<Expr>,
    /// Points belonging to a power of (x - point) in f, with the exponent
    powers: Vec<(Expr, Expr)>,
}
/// Zeros of b in x: (point, multiplicity). None when they cannot all be found.
fn zeros(b: &Expr, x: &Expr) -> Option<Vec<(Expr, i64)>> {
    if !b.contains(x) || crate::funcs::is_positive(b) {
        return Some(vec![]);
    }
    if let Some([u, n]) = b.args_of("Power") {
        if u.is_sym("E") {
            return Some(vec![]);
        }
        let n = n.as_i64().unwrap_or(1).max(1);
        return Some(zeros(u, x)?.into_iter().map(|(r, m)| (r, m * n)).collect());
    }
    if let (Some("Sin" | "Cos"), [u]) = (b.head_name(), b.args()) {
        // The members of the family near the origin
        let (k, c) = linear(u, x).filter(|(k, c)| k.variables().is_empty() && c.variables().is_empty())?;
        let first = if b.head_name() == Some("Cos") { q(1, 2) } else { i(0) };
        return Some((-12..=12).map(|n| (simplify(&div(&sub(&mul(&add(&first, &i(n)), &s("Pi")), &c), &k)), 1)).collect());
    }
    if let Some(ts) = b.args_of("Times") {
        return ts.iter().map(|t| zeros(t, x)).collect::<Option<Vec<_>>>().map(|v| v.concat());
    }
    let g = factor(b);
    if g != *b && g.args_of("Times").or(g.args_of("Power")).is_some() {
        return zeros(&g, x);
    }
    if let Some((k, c)) = linear(b, x) {
        return Some(vec![(simplify(&neg(&div(&c, &k))), 1)]);
    }
    if let Some(c) = coeffs(b, x).filter(|c| c.len() == 3 && !b.variables().iter().all(|v| v == x)) {
        let disc = simplify(&sub(&powi(&c[1], 2), &times(vec![i(4), c[0].clone(), c[2].clone()])));
        // x^2 + a^2 with a != 0: the checkable restriction a != 0 shows in the value itself
        if crate::funcs::is_nonneg(&neg(&disc)) {
            return Some(vec![]);
        }
        return None;
    }
    if !b.variables().iter().all(|v| v == x) {
        return None;
    }
    let z = crate::solve::exactly(b, x).filter(|z| z.complete && !z.approx)?;
    let mut out = vec![];
    for r in z.roots {
        // A family indexed by an integer: take the members near the origin.
        let n = Expr::call("C", vec![i(1)]);
        let ks = if r.contains(&n) { -12..=12 } else { 0..=0 };
        for k in ks {
            let r = subst(&r, &n, &i(k));
            if numeric::eval(&r, &[])?.im.abs() < 1e-12 {
                out.push((r, 1));
            }
        }
    }
    Some(out)
}
fn breaks(e: &Expr, x: &Expr, of_f: bool, out: &mut Breaks) -> Option<()> {
    if !e.contains(x) || e == x {
        return Some(());
    }
    let a = e.args();
    let mut add_zeros = |b: &Expr, p: Option<&Expr>| -> Option<()> {
        for (r, m) in zeros(b, x)? {
            if let (Some(p), true) = (p, of_f) {
                out.powers.push((r.clone(), mul(&i(m), p)));
            }
            out.at.push(r);
        }
        Some(())
    };
    let (one, u) = (i(1), a.first()?);
    match e.head_name()? {
        "Plus" | "Times" | "Sin" | "Cos" | "Sinh" | "Cosh" | "Tanh" | "ArcTan" | "ArcSinh" | "Erf" | "Abs" | "Exp" => {}
        "Power" if a[0].is_sym("E") => {}
        "Power" => {
            if a[1].as_i64().is_none_or(|n| n < 0) {
                add_zeros(u, Some(&a[1]).filter(|p| !p.contains(x)))?;
            }
        }
        "Sqrt" | "Log" => add_zeros(u, None)?,
        "Tan" | "Sec" => add_zeros(&f("Cos", u), Some(&i(-1)))?,
        "Cot" | "Csc" => add_zeros(&f("Sin", u), Some(&i(-1)))?,
        "ArcSin" | "ArcCos" | "ArcTanh" | "ArcCosh" => {
            add_zeros(&sub(u, &one), None)?;
            add_zeros(&add(u, &one), None)?;
        }
        _ => return None,
    }
    a.iter().try_for_each(|t| breaks(t, x, of_f, out))
}
/// Solve a one-parameter inequality for the parameter; otherwise state it as it is.
fn tidy_condition(c: Expr) -> Expr {
    let vs = c.variables();
    if let [v] = &vs[..] {
        if let Some(r) = crate::solve::inequality(&c, v) {
            return r;
        }
    }
    let a = c.args();
    match (vs.is_empty(), numeric::sign_real(&sub(&a[0], &a[1]))) {
        (true, Some(sg)) => Expr::bool(sg > 0),
        _ => c,
    }
}
/// The endpoint formula holds where no break lies between the endpoints. Find those
/// parameter values, then test the formula against quadrature at random ones.
fn with_parameters(f0: &Expr, x: &Expr, a: &Expr, b: &Expr, big: &Expr, st: Step) -> Report {
    let unknown = || plain(Definite::Unknown);
    let mut br = Breaks::default();
    if breaks(f0, x, true, &mut br).is_none() {
        return unknown();
    }
    if breaks(big, x, false, &mut br).is_none() {
        return unknown();
    }
    let mut conds: Vec<Expr> = vec![];
    let mut need = |c: Expr| if !c.is_sym("True") && !conds.contains(&c) { conds.push(c) };
    let gt = |l: &Expr, r: Expr| Expr::call("Greater", vec![l.clone(), r]);
    let zero = i(0);
    let fixed = |e: &Expr| e.variables().is_empty();
    // Fixed points next to one fixed endpoint: only the two neighbours matter.
    let (mut below, mut above): (Option<Expr>, Option<Expr>) = (None, None);
    for r in &br.at {
        let (da, db) = (simplify(&sub(r, a)), simplify(&sub(r, b)));
        if is_infinite(a) || is_infinite(b) {
            let c = match (is_neg_infinity(a), b.is_sym("Infinity")) {
                (true, true) => Expr::bool(false),
                (false, true) if da.is_int(0) => continue,
                (false, true) => tidy_condition(gt(a, r.clone())),
                (true, false) if db.is_int(0) => continue,
                (true, false) => tidy_condition(gt(r, b.clone())),
                _ => return unknown(),
            };
            need(c);
            continue;
        }
        if da.is_int(0) || db.is_int(0) {
            continue; // an endpoint: decided by the exponent below and by the tests
        }
        if fixed(r) && fixed(a) && fixed(b) {
            let (Some(d), Some(e)) = (numeric::sign_real(&da), numeric::sign_real(&db)) else { return unknown() };
            need(Expr::bool(d == e));
            continue;
        }
        let moving = if fixed(r) && fixed(a) { Some(a) } else if fixed(r) && fixed(b) { Some(b) } else { None };
        if let Some(fix) = moving {
            let (Some(rv), Some(fv)) = (numeric::real(r), numeric::real(fix)) else { return unknown() };
            let slot = if rv < fv { &mut below } else { &mut above };
            let old = slot.as_ref().and_then(numeric::real);
            if old.is_none_or(|o| if rv < fv { rv > o } else { rv < o }) {
                *slot = Some(r.clone());
            }
            continue;
        }
        // Outside [a, b] in either order: both differences have the same sign.
        let c = tidy_condition(gt(&factor(&mul(&da, &db)), zero.clone()));
        need(c);
    }
    let end = if fixed(a) { b } else { a };
    match (below, above) {
        (Some(l), Some(h)) if end.as_sym().is_some() => need(Expr::call("Less", vec![l, end.clone(), h])),
        (l, h) => {
            if let Some(l) = l {
                need(tidy_condition(gt(end, l)));
            }
            if let Some(h) = h {
                need(tidy_condition(gt(&h, end.clone())));
            }
        }
    }
    // (x - r)^p at an endpoint r is integrable only for p > -1.
    for (r, p) in &br.powers {
        let ends = simplify(&sub(r, a)).is_int(0) || simplify(&sub(r, b)).is_int(0);
        if ends && !fixed(p) {
            let total = plus(br.powers.iter().filter(|(o, _)| simplify(&sub(o, r)).is_int(0)).map(|t| t.1.clone()).collect());
            need(tidy_condition(gt(&total, i(-1))));
        }
    }
    let mut vars: Vec<Expr> = f0.variables().into_iter().chain(a.variables()).chain(b.variables()).filter(|y| y != x).collect();
    vars.sort_by_key(|v| v.to_string());
    vars.dedup();
    // No usable formula. If f diverges at every parameter value tried, say so.
    let no_formula = || {
        let t = referee(f0, x, a, b, &vars, &[], None);
        let all = t.diverged >= 5 && t.agreed + t.differed + t.unclear == 0;
        plain(if all { Definite::Diverges("the integrand blows up between the limits".into()) } else { Definite::Unknown })
    };
    if conds.iter().any(|c| c.is_sym("False")) {
        return no_formula();
    }
    let conds = tightest(conds);
    if conds.len() > 4 {
        return unknown();
    }
    let (Some(u), Some(l)) = (value_at(big, x, b, true), value_at(big, x, a, false)) else { return no_formula() };
    let v = simplify(&sub(&u, &l));
    if ["ComplexInfinity", "Indeterminate", "Infinity"].iter().any(|n| v.contains(&s(n))) {
        return no_formula();
    }
    let t = referee(f0, x, a, b, &vars, &conds, Some(&v));
    if t.diverged >= 5 && t.agreed + t.differed + t.unclear == 0 && conds.is_empty() {
        return plain(Definite::Diverges("the integrand blows up between the limits".into()));
    }
    if t.differed + t.diverged > 0 || t.agreed < 4 {
        return unknown();
    }
    Report { value: finish(f0, x, a, b, v, st, false), conditions: conds, tested: t.agreed }
}
/// Of several ranges l < p < h with constant ends, keep only those not implied by another.
fn tightest(conds: Vec<Expr>) -> Vec<Expr> {
    let ends = |c: &Expr| match c.args_of("Less") {
        Some([l, p, h]) => Some((p.clone(), numeric::real(l)?, numeric::real(h)?)),
        _ => None,
    };
    let implied = |c: &Expr| {
        let Some((p, l, h)) = ends(c) else { return false };
        conds.iter().filter_map(ends).any(|(q, m, n)| q == p && m >= l && n <= h && (m, n) != (l, h))
    };
    conds.iter().filter(|c| !implied(c)).cloned().collect()
}
/// The value of an inner integral must hold for all values the outer variables take:
/// are its conditions met at sample points across the outer ranges {x, a, b}?
pub fn holds_across(conds: &[Expr], ranges: &[Expr]) -> bool {
    let outer = |v: &Expr| ranges.iter().filter_map(|r| r.args_of("List")).find(|r| r[0] == *v);
    conds.iter().filter(|c| ranges.iter().any(|r| c.contains(r.args_of("List").map_or(r, |v| &v[0])))).all(|c| {
        let vars = c.variables();
        let ends: Option<Vec<(f64, f64)>> = vars.iter().map(|v| outer(v).and_then(|r| Some((numeric::real(r.get(1)?)?, numeric::real(r.get(2)?)?)))).collect();
        let Some(ends) = ends else { return false };
        (1..200).all(|k| {
            let at = |(j, (v, (a, b))): (usize, (&Expr, &(f64, f64)))| {
                let t = (k as f64 * [0.005, 0.618_033_988_749_894_9, 0.754_877_666_246_692_8][j % 3]).fract();
                (v.clone(), numeric::c(a + (b - a) * t, 0.0))
            };
            let env: Vec<_> = vars.iter().zip(&ends).enumerate().map(at).collect();
            numeric::truth(c, &env) == Some(true)
        })
    })
}
#[derive(Default)]
struct Tally {
    agreed: usize,
    differed: usize,
    diverged: usize,
    unclear: usize,
}
/// Quadrature at up to eight random parameter values that meet the conditions, compared with v.
fn referee(f0: &Expr, x: &Expr, a: &Expr, b: &Expr, vars: &[Expr], conds: &[Expr], v: Option<&Expr>) -> Tally {
    let mut seed = 0x9E3779B97F4A7C15u64;
    let (mut t, mut drawn) = (Tally::default(), 0);
    for k in 0..400 {
        if drawn >= 8 {
            break;
        }
        let vals: Vec<Rat> = vars.iter().map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let span = if k % 3 == 0 { 400 } else { 160 };
            Rat::frac((seed >> 11) as i64 % (2 * span) - span, 64) + Rat::frac(1, 131)
        }).collect();
        let env: Vec<_> = vars.iter().cloned().zip(vals.iter().map(|r| numeric::c(r.to_f64(), 0.0))).collect();
        if !conds.iter().all(|c| numeric::truth(c, &env) == Some(true)) {
            continue;
        }
        drawn += 1;
        let put = |e: &Expr| vars.iter().zip(&vals).fold(e.clone(), |e, (y, r)| subst(&e, y, &Expr::rat(r.clone())));
        let (Some(p), Some(r)) = (endpoint(&put(a)), endpoint(&put(b))) else {
            t.unclear += 1;
            continue;
        };
        match numeric::integral(&put(f0), x, p, r) {
            Ok(q) => {
                let same = v.and_then(|v| numeric::eval(v, &env)).is_some_and(|w| w.add(q.val.scale(-1.0)).abs() <= 1e-8 * q.mass + 4.0 * q.err);
                *if same { &mut t.agreed } else { &mut t.differed } += 1;
            }
            Err(numeric::NoQuad::Diverges(_)) => t.diverged += 1,
            Err(_) => t.unclear += 1,
        }
    }
    t
}
/// Repair a jump of the antiderivative at one interior point using one-sided limits.
fn piecewise(big: &Expr, x: &Expr, a: &Expr, b: &Expr, target: &numeric::Quad) -> Option<Expr> {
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
    if close(&v, target) { Some(v) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(f: &str, a: &str, b: &str) -> Report {
        let r = |t: &str| crate::Engine::new().run(&quod_expr::parse(t).unwrap_or_else(|e| panic!("{t}: {}", e.msg))).unwrap();
        definite_report(&r(f), &s("x"), &r(a), &r(b))
    }
    #[test]
    fn conditions() {
        for (f, a, b, want) in [
            ("x^n", "0", "1", "n > -1"),
            ("1/(x-a)^2", "0", "1", "a < 0 || a > 1"),
            ("1/(2+Cos[x])", "0", "a", "a < Pi"),
            ("x^2", "a", "b", ""),
            ("1/x^2", "1", "a", "a > 0"),
        ] {
            let r = go(f, a, b);
            let c = r.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>().join("; ");
            assert!(matches!(r.value, Definite::Value(..)) && c.contains(want) && c.is_empty() == want.is_empty(), "{f}: {c}");
        }
    }
    #[test]
    fn no_value_across_a_pole() {
        for (f, a, b) in [("1/x^2", "-a", "a"), ("1/x", "-1", "1"), ("a/x^2", "-1", "1"), ("1/(x^2 - 2)", "0", "2")] {
            let v = go(f, a, b).value;
            assert!(matches!(v, Definite::Diverges(_) | Definite::Unknown | Definite::Numeric(_)), "{f}");
        }
    }
}
