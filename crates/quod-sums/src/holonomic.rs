//! Holonomic functions: solutions of linear differential equations with polynomial
//! coefficients, stored as the equation and enough Taylor coefficients. Sums, products,
//! derivatives, integrals and rational substitutions stay in the class, and two such
//! functions are equal exactly when finitely many Taylor coefficients of their difference
//! vanish, so identities between special functions are decided by linear algebra.
//! After Zeilberger, "A holonomic systems approach to special functions identities" (1990)
//! and Salvy and Zimmermann, "GFUN" (1994). Evaluation follows the analytic continuation
//! idea of Chudnovsky and Chudnovsky (1990), with explicit remainder bounds.
use crate::branch::{span, Span};
use crate::num;
use crate::outcome::{Outcome, Status};
use crate::rf::{clear, con, max_int_root, null_vector, spend, with_budget, Ctx, RF};
use crate::util::{self, add, call, div, exp, mul, n as int, pow, powi, sub, sym};
use quod_expr::Expr;
use quod_num::{Ball, Int, Rat};
use quod_poly::Poly;

/// c[0] y + c[1] y' + ... = 0 together with Taylor coefficients of y at 0. Variable 0 is x;
/// the others are constants named by a `Ctx`.
#[derive(Clone, Debug)]
pub struct Holonomic {
    pub ode: Vec<Poly>,
    pub init: Vec<RF>,
}
/// sum over j of q[j](m) u(m + s + j) = 0 for every m >= 0, where u(k) = 0 for k < 0.
pub struct TaylorRecurrence {
    pub s: i64,
    pub q: Vec<Poly>,
}
fn lcm(a: &Poly, b: &Poly) -> Poly {
    a.mul(&b.div_exact(&crate::rf::gcd(a, b)).unwrap())
}
fn clear_rf(v: &[RF]) -> Vec<Poly> {
    let d = v.iter().fold(Poly::one(), |d, r| lcm(&d, &r.d));
    clear(v.iter().map(|r| r.n.mul(&d.div_exact(&r.d).unwrap())).collect())
}
fn at_int(p: &Poly, m: i64) -> RF {
    RF::from(p.clone()).at(0, &Rat::from(m)).unwrap_or(RF::from(0))
}
pub fn taylor_recurrence(ode: &[Poly]) -> TaylorRecurrence {
    let mut t: Vec<(i64, Poly)> = vec![];
    for (i, c) in ode.iter().enumerate() {
        for (k, a) in c.coeffs(0).iter().enumerate().filter(|a| !a.1.is_zero()) {
            // x^k y^(i): coefficient of x^m is (m-k+i)...(m-k+1) u(m-k+i)
            let j = i as i64 - k as i64;
            let f = (0..i as i64).fold(a.clone(), |f, t| f.mul(&Poly::var(0).add(&con(j - t))));
            match t.iter_mut().find(|x| x.0 == j) {
                Some(x) => x.1 = x.1.add(&f),
                None => t.push((j, f)),
            }
        }
    }
    t.retain(|x| !x.1.is_zero());
    let s = t.iter().map(|x| x.0).min().unwrap_or(0);
    let top = t.iter().map(|x| x.0).max().unwrap_or(0);
    let q = (s..=top).map(|j| t.iter().find(|x| x.0 == j).map_or(Poly::zero(), |x| x.1.clone())).collect();
    TaylorRecurrence { s, q }
}
impl TaylorRecurrence {
    /// How many Taylor coefficients determine a power series solution.
    pub fn need(&self) -> usize {
        let top = self.s + self.q.len() as i64 - 1;
        let root = max_int_root(self.q.last().unwrap(), 0).map_or(0, |m| m + 1);
        (top + root).max(top).max(0) as usize
    }
    fn next(&self, u: &[RF]) -> Option<RF> {
        let k = u.len() as i64;
        let w = self.q.len() as i64 - 1;
        let m = k - self.s - w;
        let mut t = RF::from(0);
        for (j, q) in self.q[..w as usize].iter().enumerate() {
            let i = m + self.s + j as i64;
            if i >= 0 && !u[i as usize].is_zero() && !q.is_zero() {
                t = t.sub(&at_int(q, m).mul(&u[i as usize]));
            }
        }
        t.div(&at_int(&self.q[w as usize], m))
    }
}
impl Holonomic {
    pub fn order(&self) -> usize {
        self.ode.len() - 1
    }
    fn new(ode: Vec<Poly>, init: Vec<RF>) -> Result<Holonomic, String> {
        if !spend(2000) {
            return Err("this needs more work than the budget allows".into());
        }
        let need = taylor_recurrence(&ode).need();
        if init.len() < need {
            return Err("not enough starting values are known".into());
        }
        Ok(Holonomic { ode, init })
    }
    /// The first `count` Taylor coefficients.
    pub fn series(&self, count: usize) -> Result<Vec<RF>, String> {
        let r = taylor_recurrence(&self.ode);
        let mut u = self.init.clone();
        while u.len() < count {
            if !spend(20 + u.last().map_or(0, |x| x.n.len())) {
                return Err("this needs more work than the budget allows".into());
            }
            let v = r.next(&u).ok_or("the Taylor coefficients are not determined")?;
            u.push(v);
        }
        u.truncate(count);
        Ok(u)
    }
    fn build(ode: Vec<Poly>, series: impl Fn(usize) -> Result<Vec<RF>, String>) -> Result<Holonomic, String> {
        let need = taylor_recurrence(&ode).need().max(1);
        if need > 400 {
            return Err("too many starting values would be needed".into());
        }
        Holonomic::new(ode, series(need)?)
    }
    pub fn constant(c: RF) -> Holonomic {
        Holonomic { ode: vec![Poly::zero(), Poly::one()], init: vec![c] }
    }
    pub fn scale(&self, k: &RF) -> Holonomic {
        Holonomic { ode: self.ode.clone(), init: self.init.iter().map(|x| x.mul(k)).collect() }
    }
    /// y^(r) in terms of lower derivatives.
    fn rule(&self) -> Vec<RF> {
        let l = &self.ode[self.order()];
        self.ode[..self.order()].iter().map(|c| RF::new(c.neg(), l.clone())).collect()
    }
    pub fn add(&self, o: &Holonomic, nvars: usize) -> Result<Holonomic, String> {
        let (a, b) = (self.rule(), o.rule());
        let ode = if self.ode == o.ode {
            self.ode.clone()
        } else {
            let mut v = vec![RF::from(0); a.len() + b.len()];
            v[0] = RF::from(1);
            v[a.len()] = RF::from(1);
            annihilate(v, nvars, |v| {
                let mut w = step(&v[..a.len()], &a, None);
                w.extend(step(&v[a.len()..], &b, None));
                w
            })?
        };
        Holonomic::build(ode, |k| Ok(self.series(k)?.iter().zip(o.series(k)?).map(|(x, y)| x.add(&y)).collect()))
    }
    pub fn mul(&self, o: &Holonomic, nvars: usize) -> Result<Holonomic, String> {
        let (a, b) = (self.rule(), o.rule());
        let (r, s) = (a.len(), b.len());
        if r * s > 16 {
            return Err("this product satisfies an equation of too high an order".into());
        }
        let mut v = vec![RF::from(0); r * s];
        v[0] = RF::from(1);
        let ode = annihilate(v, nvars, |v| {
            let mut w = vec![RF::from(0); r * s];
            for i in 0..r {
                for j in 0..s {
                    let c = &v[i * s + j];
                    if c.is_zero() {
                        continue;
                    }
                    w[i * s + j] = w[i * s + j].add(&c.derivative(0));
                    if i + 1 < r {
                        w[(i + 1) * s + j] = w[(i + 1) * s + j].add(c);
                    } else {
                        (0..r).for_each(|t| w[t * s + j] = w[t * s + j].add(&c.mul(&a[t])));
                    }
                    if j + 1 < s {
                        w[i * s + j + 1] = w[i * s + j + 1].add(c);
                    } else {
                        (0..s).for_each(|t| w[i * s + t] = w[i * s + t].add(&c.mul(&b[t])));
                    }
                }
            }
            w
        })?;
        Holonomic::build(ode, |k| Ok(times(&self.series(k)?, &o.series(k)?, k)))
    }
    pub fn derivative(&self, nvars: usize) -> Result<Holonomic, String> {
        let a = self.rule();
        let mut v = vec![RF::from(0); a.len()];
        v[0] = RF::from(1);
        let v = step(&v, &a, None);
        if v.iter().all(|x| x.is_zero()) {
            return Ok(Holonomic::constant(RF::from(0)));
        }
        let ode = annihilate(v, nvars, |v| step(v, &a, None))?;
        Holonomic::build(ode, |k| Ok(self.series(k + 1)?.iter().enumerate().skip(1).map(|(i, c)| c.mul(&RF::from(i as i64))).collect()))
    }
    /// start + integral from 0 to x.
    pub fn integral(&self, start: RF) -> Result<Holonomic, String> {
        let ode: Vec<Poly> = [Poly::zero()].into_iter().chain(self.ode.iter().cloned()).collect();
        Holonomic::build(ode, |k| {
            let u = self.series(k)?;
            Ok([start.clone()].into_iter().chain(u.iter().enumerate().map(|(i, c)| c.mul(&Rat::frac(1, i as i64 + 1).into()))).take(k).collect())
        })
    }
    /// y/x^k, if y vanishes to that order at 0.
    pub fn lower(&self, k: usize, nvars: usize) -> Result<Holonomic, String> {
        if self.series(k)?.iter().any(|c| !c.is_zero()) {
            return Err("there is a pole at the expansion point".into());
        }
        let a = self.rule();
        let mut v = vec![RF::from(0); a.len()];
        v[0] = RF::var(0).powi(-(k as i64)).unwrap();
        let ode = annihilate(v, nvars, |v| step(v, &a, None))?;
        Holonomic::build(ode, |c| Ok(self.series(k + c)?.split_off(k)))
    }
    /// y(g(x)) for rational g with g(0) = 0.
    pub fn compose(&self, g: &RF, nvars: usize) -> Result<Holonomic, String> {
        let a: Vec<RF> = self.rule().iter().map(|c| c.subst_rf(0, g)).collect::<Option<_>>().ok_or("this substitution is not possible")?;
        let dg = g.derivative(0);
        let mut v = vec![RF::from(0); a.len()];
        v[0] = RF::from(1);
        let ode = annihilate(v, nvars, |v| step(v, &a, Some(&dg)))?;
        Holonomic::build(ode, |k| {
            let u = self.series(k)?;
            let h = rational_series(g, k)?;
            let mut s = vec![RF::from(0); k];
            for c in u.iter().rev() {
                s = times(&s, &h, k);
                s[0] = s[0].add(c);
            }
            Ok(s)
        })
    }
    /// Proof that this is the zero function: None if the coefficients that determine it all
    /// vanish, else the index of the first that does not.
    pub fn first_nonzero(&self) -> Option<usize> {
        self.init.iter().position(|c| !c.is_zero())
    }
}
/// Derivative of sum v_i y^(i)(g), with g' = dg.
fn step(v: &[RF], rule: &[RF], dg: Option<&RF>) -> Vec<RF> {
    let r = v.len();
    let mut w: Vec<RF> = v.iter().map(|c| c.derivative(0)).collect();
    let k = |c: &RF| dg.map_or(c.clone(), |g| c.mul(g));
    for i in 0..r {
        if v[i].is_zero() {
            continue;
        }
        if i + 1 < r {
            w[i + 1] = w[i + 1].add(&k(&v[i]));
        } else {
            (0..r).for_each(|t| w[t] = w[t].add(&k(&v[i].mul(&rule[t]))));
        }
    }
    w
}
/// The smallest relation between v, v', v'', ...
fn annihilate(v: Vec<RF>, nvars: usize, next: impl Fn(&[RF]) -> Vec<RF>) -> Result<Vec<Poly>, String> {
    let r = v.len();
    let mut cols = vec![v];
    for i in 0..r {
        if !spend(500 * r) {
            return Err("this needs more work than the budget allows".into());
        }
        let w = next(&cols[i]);
        cols.push(w);
    }
    // clear denominators column by column, then undo it in the answer
    let dens: Vec<Poly> = cols.iter().map(|c| c.iter().fold(Poly::one(), |d, x| lcm(&d, &x.d))).collect();
    let m: Vec<Vec<Poly>> = (0..r).map(|i| cols.iter().zip(&dens).map(|(c, d)| c[i].n.mul(&d.div_exact(&c[i].d).unwrap())).collect()).collect();
    let s = null_vector(&m, nvars.max(1)).ok_or("the differential equation is too large to compute")?;
    let mut ode: Vec<Poly> = clear(s.iter().zip(&dens).map(|(a, d)| a.mul(d)).collect());
    while ode.last().is_some_and(|c| c.is_zero()) {
        ode.pop();
    }
    // the exact relation is checked once more
    for i in 0..r {
        let t = ode.iter().zip(&cols).fold(RF::from(0), |t, (a, c)| t.add(&c[i].mul(&a.clone().into())));
        if !t.is_zero() {
            return Err("internal check failed: the computed equation does not hold".into());
        }
    }
    Ok(ode)
}
fn times(a: &[RF], b: &[RF], k: usize) -> Vec<RF> {
    let mut out = vec![RF::from(0); k];
    for (i, x) in a.iter().enumerate().filter(|x| !x.1.is_zero()) {
        for (j, y) in b.iter().enumerate().take(k.saturating_sub(i)).filter(|y| !y.1.is_zero()) {
            out[i + j] = out[i + j].add(&x.mul(y));
        }
    }
    out
}
fn rational_series(g: &RF, k: usize) -> Result<Vec<RF>, String> {
    let (n, d) = (g.n.coeffs(0), g.d.coeffs(0));
    let inv = RF::from(d.first().cloned().unwrap_or(Poly::zero())).inv().ok_or("there is a pole at the expansion point")?;
    let mut out: Vec<RF> = vec![];
    for i in 0..k {
        let mut v: RF = n.get(i).cloned().unwrap_or(Poly::zero()).into();
        for j in 1..=i.min(d.len() - 1) {
            v = v.sub(&out[i - j].mul(&d[j].clone().into()));
        }
        out.push(v.mul(&inv));
    }
    Ok(out)
}
/// y' = a y with y(0) known, a rational and finite at 0.
fn first_order(a: &RF, start: RF) -> Result<Holonomic, String> {
    if a.d.coeffs(0)[0].is_zero() {
        return Err("the function is not analytic at the expansion point".into());
    }
    let ode = clear(vec![a.n.neg(), a.d.clone()]);
    Holonomic::new(ode, vec![start])
}

/// Converts expressions in x to holonomic functions around x = 0.
pub struct Reader {
    pub ctx: Ctx,
    x: Expr,
}
impl Reader {
    /// Variable 1 is left unused: `Term` and `from_ratio` read it as a summation index.
    pub fn new(x: &Expr) -> Reader {
        Reader { ctx: Ctx::new(&[x, &sym("k$")]), x: x.clone() }
    }
    fn nv(&self) -> usize {
        self.ctx.vars.len()
    }
    fn val(&mut self, e: &Expr) -> Result<RF, String> {
        let t = util::tidy(e);
        if t.any(&mut |x| matches!(x.as_sym().map(|s| s.name()), Some("Infinity" | "ComplexInfinity" | "Indeterminate" | "I"))) {
            return Err(format!("the value {e} is not finite and real"));
        }
        let x = self.x.clone();
        self.ctx.read(&t, &[&x]).ok_or(format!("the constant {t} is not supported"))
    }
    pub fn read(&mut self, e: &Expr) -> Result<Holonomic, String> {
        if !spend(100) {
            return Err("this needs more work than the budget allows".into());
        }
        let x = self.x.clone();
        if !e.contains(&x) {
            return Ok(Holonomic::constant(self.val(e)?));
        }
        if let Some(r) = self.ctx.read(e, &[&x]) {
            return self.rational(&r);
        }
        let a = e.args();
        match (e.head_name(), a) {
            (Some("Plus"), _) => {
                let mut v = a.iter().map(|t| self.read(t)).collect::<Result<Vec<_>, _>>()?;
                // equal equations first, so that the order stays small
                v.sort_by_key(|h| h.order());
                let mut s: Vec<Holonomic> = vec![];
                for h in v {
                    match s.iter().position(|g| g.ode == h.ode) {
                        Some(i) => s[i] = s[i].add(&h, self.nv())?,
                        None => s.push(h),
                    }
                }
                let mut it = s.into_iter();
                let first = it.next().unwrap();
                it.try_fold(first, |s, h| s.add(&h, self.nv()))
            }
            (Some("Times"), _) => {
                let mut r = RF::from(1);
                let mut v = vec![];
                for f in a {
                    match self.ctx.read(f, &[&x]) {
                        Some(q) => r = r.mul(&q),
                        None => v.push(self.read(f)?),
                    }
                }
                v.sort_by_key(|h| h.order());
                // a pole at 0 may cancel against zeros of the other factors
                let k = r.d.coeffs(0).iter().take_while(|c| c.is_zero()).count();
                let r = r.mul(&Poly::var_pow(0, k as u32).into());
                if !r.has_var(0) {
                    v[0] = v[0].scale(&r);
                } else {
                    v.insert(0, self.rational(&r)?);
                }
                let mut it = v.into_iter();
                let first = it.next().unwrap();
                let p = it.try_fold(first, |s, h| s.mul(&h, self.nv()))?;
                if k == 0 { Ok(p) } else { p.lower(k, self.nv()) }
            }
            (Some("Power"), [b, k]) if b.is_sym("E") => {
                let g = self.ctx.read(k, &[&x]).ok_or(format!("the exponent {k} must be a rational function"))?;
                let g0 = g.at(0, &Rat::zero()).ok_or("the exponent has a pole at the expansion point")?;
                let c = self.val(&exp(&self.ctx.expr(&g0)))?;
                first_order(&g.derivative(0), c)
            }
            (Some("Power"), [b, k]) if !b.contains(&x) => {
                let e2 = exp(&mul(k, &call("Log", &[b])));
                self.read(&e2)
            }
            (Some("Power"), [b, k]) if !k.contains(&x) => {
                let kr = self.val(k)?;
                let f = self.read(b)?;
                if f.order() == 1 && !f.init[0].is_zero() {
                    let a = f.rule()[0].clone();
                    let c = self.ctx.expr(&f.init[0]);
                    if num::eval(&c, &[]).is_some_and(|v| v.0 < 0.0) && !kr.constant().is_some_and(|k| k.is_int()) {
                        return Err(format!("{e} is not real at the expansion point"));
                    }
                    let c = self.val(&pow(&c, k))?;
                    return first_order(&a.mul(&kr), c);
                }
                match k.as_i64() {
                    Some(k) if (2..=8).contains(&k) => (1..k).try_fold(f.clone(), |s, _| s.mul(&f, self.nv())),
                    Some(k) if k < 0 => Err(format!("{e} is a quotient whose denominator is not simple enough: it satisfies no linear differential equation that this method can find")),
                    Some(k) if k > 8 => Err(format!("{e}: whole powers above 8 are not supported here")),
                    _ => Err(format!("{e} is not analytic at the expansion point, or its base satisfies an equation of order above 1")),
                }
            }
            (Some(h), _) => self.special(h, e, a),
            _ => Err(format!("{e} is not supported")),
        }
    }
    fn rational(&mut self, r: &RF) -> Result<Holonomic, String> {
        if r.is_zero() {
            return Ok(Holonomic::constant(RF::from(0)));
        }
        if !r.has_var(0) {
            return Ok(Holonomic::constant(r.clone()));
        }
        // y' = (n'/n - d'/d) y
        let l = r.derivative(0).div(r).unwrap();
        Holonomic::build(clear(vec![l.n.neg(), l.d]), |k| rational_series(r, k))
    }
    /// Equation of a special function in its last argument u, with the head's parameters.
    fn equation(&mut self, h: &str, p: &[Expr]) -> Option<Vec<Poly>> {
        let u = Poly::var(0);
        let c = con;
        let u2 = u.mul(&u);
        Some(match h {
            "Sin" | "Cos" => vec![c(1), c(0), c(1)],
            "Sinh" | "Cosh" => vec![c(-1), c(0), c(1)],
            "Log" => vec![c(0), c(1), u],
            "ArcTan" | "ArcCot" => vec![c(0), u.scale(&Rat::from(2)), u2.add(&c(1))],
            "ArcTanh" | "ArcCoth" => vec![c(0), u.scale(&Rat::from(-2)), c(1).sub(&u2)],
            "ArcSin" | "ArcCos" => vec![c(0), u.neg(), c(1).sub(&u2)],
            "ArcSinh" => vec![c(0), u.clone(), u2.add(&c(1))],
            "ArcCosh" => vec![c(0), u.clone(), u2.sub(&c(1))],
            "Erf" | "Erfc" => vec![c(0), u.scale(&Rat::from(2)), c(1)],
            "Erfi" => vec![c(0), u.scale(&Rat::from(-2)), c(1)],
            "DawsonF" => vec![c(2), u.scale(&Rat::from(2)), c(1)],
            "AiryAi" | "AiryBi" => vec![u.neg(), c(0), c(1)],
            // y' for Airy functions: u y''' - y'' - u^2 y' = 0 in y
            "AiryAiPrime" | "AiryBiPrime" => vec![u2.neg(), c(-1), u],
            "BesselJ" | "BesselY" | "BesselI" | "BesselK" => {
                let x = self.x.clone();
                let v = self.ctx.read(&p[0], &[&x]).filter(|v| !v.has_var(0))?;
                let v2 = v.mul(&v);
                let w: RF = if matches!(h, "BesselJ" | "BesselY") { u2.clone().into() } else { u2.neg().into() };
                clear_rf(&[w.sub(&v2), u.into(), u2.into()])
            }
            "SinIntegral" => vec![c(0), u.clone(), c(2), u],
            "SinhIntegral" => vec![c(0), u.neg(), c(2), u],
            "FresnelS" | "FresnelC" => return None,
            _ => return None,
        })
    }
    /// Taylor coefficients at u = 0 where 0 is a singular point of the equation.
    fn special_start(&mut self, h: &str, p: &[Expr]) -> Option<Vec<RF>> {
        let r = |a: Rat| RF::from(a);
        let fact = |k: i64| Rat::from(Int::factorial(k as u64));
        match h {
            "BesselJ" | "BesselI" => {
                let m = p[0].as_i64().filter(|m| m.abs() <= 60)?;
                let sg = if m < 0 && h == "BesselJ" && m % 2 != 0 { -1 } else { 1 };
                let m = m.abs();
                Some((0..m + 12).map(|i| {
                    let k = i - m;
                    if k < 0 || k % 2 != 0 {
                        return r(Rat::zero());
                    }
                    let k = k / 2;
                    let s = if h == "BesselJ" && k % 2 != 0 { -sg } else { sg };
                    r(Rat::from(s) / (fact(k) * fact(m + k) * Rat::from(2).pow(i)))
                }).collect())
            }
            "SinIntegral" | "SinhIntegral" => Some((0..12).map(|i| {
                if i % 2 == 0 {
                    return r(Rat::zero());
                }
                let s = if h == "SinIntegral" && i % 4 == 3 { -1 } else { 1 };
                r(Rat::from(s) / (fact(i) * Rat::from(i)))
            }).collect()),
            _ => None,
        }
    }
    fn special(&mut self, h: &str, e: &Expr, a: &[Expr]) -> Result<Holonomic, String> {
        let x = self.x.clone();
        const NEVER: [&str; 12] = ["Tan", "Cot", "Sec", "Csc", "Tanh", "Coth", "Sech", "Csch", "Gamma", "Zeta", "LambertW", "ProductLog"];
        if NEVER.contains(&h) {
            return Err(format!("{h} satisfies no linear differential equation with polynomial coefficients, because it has infinitely many poles or a nonlinear equation"));
        }
        if a.is_empty() || a[..a.len() - 1].iter().any(|p| p.contains(&x)) {
            return Err(format!("{e} is not supported"));
        }
        let two = ["BesselJ", "BesselY", "BesselI", "BesselK", "LegendreP", "ChebyshevT", "ChebyshevU", "HermiteH", "LaguerreL", "PolyLog"].contains(&h);
        if two != (a.len() == 2) && !h.starts_with("Hypergeometric") {
            return Err(format!("{e} has the wrong number of arguments"));
        }
        let u = a.last().unwrap();
        let p = &a[..a.len() - 1];
        // reduce to hypergeometric series
        let half = Expr::frac(1, 2);
        let list = |v: &[&Expr]| Expr::list(v.iter().map(|x| (*x).clone()).collect());
        let one = int(1);
        let half_pi = mul(&half, &sym("Pi"));
        let rewritten = match (h, p) {
            ("Sqrt", []) => Some(pow(u, &half)),
            ("Exp", []) => Some(exp(u)),
            ("Hypergeometric2F1", [q, r, s]) => Some(call("HypergeometricPFQ", &[&list(&[q, r]), &list(&[s]), u])),
            ("Hypergeometric1F1", [q, s]) => Some(call("HypergeometricPFQ", &[&list(&[q]), &list(&[s]), u])),
            ("Hypergeometric0F1", [s]) => Some(call("HypergeometricPFQ", &[&list(&[]), &list(&[s]), u])),
            ("EllipticK", []) => Some(mul(&half_pi, &call("HypergeometricPFQ", &[&list(&[&half, &half]), &list(&[&one]), u]))),
            ("EllipticE", []) => Some(mul(&half_pi, &call("HypergeometricPFQ", &[&list(&[&Expr::frac(-1, 2), &half]), &list(&[&one]), u]))),
            ("PolyLog", [s]) if s.as_i64().is_some_and(|s| (1..=5).contains(&s)) => {
                let s = s.as_i64().unwrap() as usize;
                Some(mul(u, &call("HypergeometricPFQ", &[&Expr::list(vec![one.clone(); s + 1]), &Expr::list(vec![int(2); s]), u])))
            }
            ("LegendreP" | "ChebyshevT" | "ChebyshevU" | "HermiteH" | "LaguerreL", [m]) if m.as_i64().is_some_and(|m| (0..=60).contains(&m)) => {
                let q = classical(h, m.as_i64().unwrap());
                let r = self.ctx.read(u, &[&x]).and_then(|r| RF::from(q.clone()).subst_rf(0, &r));
                Some(match r {
                    Some(r) => self.ctx.expr(&r),
                    None => {
                        let c = Ctx::new(&[u]);
                        c.poly_expr(&q)
                    }
                })
            }
            _ => None,
        };
        if let Some(e2) = rewritten {
            return self.read(&e2);
        }
        if h == "HypergeometricPFQ" {
            return self.pfq(e, p, u);
        }
        let g = self.ctx.read(u, &[&x]);
        let first_kind = ["Log", "ArcTan", "ArcCot", "ArcTanh", "ArcSin", "ArcCos", "ArcSinh", "ArcCosh", "Erf", "Erfc", "Erfi", "FresnelS", "FresnelC"].contains(&h);
        if first_kind && (g.is_none() || h.starts_with("Fresnel")) {
            // integrate the derivative
            let d = match h {
                "FresnelS" => mul(&call("Sin", &[&util::product(vec![half, sym("Pi"), powi(u, 2)])]), &quod_check::diff(u, &x).ok_or("a derivative rule is missing")?),
                "FresnelC" => mul(&call("Cos", &[&util::product(vec![half, sym("Pi"), powi(u, 2)])]), &quod_check::diff(u, &x).ok_or("a derivative rule is missing")?),
                _ => quod_check::diff(e, &x).ok_or("a derivative rule is missing")?,
            };
            let d = self.normal(&util::tidy(&d));
            let start = util::subst(e, &x, &int(0));
            let c = if h.starts_with("Fresnel") && util::subst(u, &x, &int(0)).is_int(0) { RF::from(0) } else { self.val(&start)? };
            return self.read(&d)?.integral(c);
        }
        let g = g.ok_or(format!("the argument {u} must be a rational function of {x}"))?;
        let g0 = g.at(0, &Rat::zero()).ok_or(format!("the argument {u} has a pole at the expansion point"))?;
        let ode = self.equation(h, p).ok_or(format!("{h} is not known as a solution of a linear differential equation here"))?;
        // move the expansion point of the function to g0
        let ode = if g0.is_zero() { ode } else {
            let s = RF::var(0).add(&g0);
            clear_rf(&ode.iter().map(|c| RF::from(c.clone()).subst_rf(0, &s)).collect::<Option<Vec<_>>>().ok_or("this substitution is not possible")?)
        };
        let r = ode.len() - 1;
        if h.starts_with("Airy") && h.ends_with("Prime") && g0.is_zero() {
            // the derivative of the function itself is analytic at 0
            let f = self.special(&h[..6], e, std::slice::from_ref(&x))?.derivative(self.nv())?;
            return if g == RF::var(0) { Ok(f) } else { f.compose(&g, self.nv()) };
        }
        let ordinary = !ode[r].coeffs(0)[0].is_zero();
        let init = if ordinary {
            let mut v = vec![];
            let mut parts: Vec<Expr> = p.to_vec();
            let c = self.ctx.expr(&g0);
            parts.push(x.clone());
            let mut d = Expr::call(h, parts);
            let mut k = Rat::one();
            for i in 0..r {
                if i > 0 {
                    d = derivative_at(h, &d, &x, i)?;
                    k = k / Rat::from(i as i64);
                }
                let v0 = self.val(&util::subst(&d, &x, &c))?;
                v.push(v0.mul(&k.clone().into()));
            }
            v
        } else if g0.is_zero() {
            self.special_start(h, p).ok_or(format!("{h} is not analytic at 0"))?
        } else {
            return Err(format!("{h} is not analytic at {}", self.ctx.expr(&g0)));
        };
        let base = Holonomic::new(ode, init)?;
        let shifted = g.sub(&g0);
        if shifted == RF::var(0) { Ok(base) } else { base.compose(&shifted, self.nv()) }
    }
    /// Rational parts of factors and powers brought to one fraction, e.g. 1 + x^2/(1 - x^2).
    fn normal(&mut self, e: &Expr) -> Expr {
        let x = self.x.clone();
        if !e.contains(&x) || e == &x {
            return e.clone();
        }
        if let Some(r) = self.ctx.read(e, &[&x]) {
            return self.ctx.expr(&r);
        }
        let v: Vec<Expr> = e.args().iter().map(|a| self.normal(a)).collect();
        let e = match e.head_name() {
            Some(h) => util::tidy(&Expr::call(h, v)),
            None => return e.clone(),
        };
        match self.ctx.read(&e, &[&x]) {
            Some(r) => self.ctx.expr(&r),
            None => e,
        }
    }
    fn pfq(&mut self, e: &Expr, p: &[Expr], u: &Expr) -> Result<Holonomic, String> {
        let x = self.x.clone();
        let [a, b] = p else { return Err(format!("{e} is not a hypergeometric function with two parameter lists")) };
        let mut rd = |l: &Expr| -> Result<Vec<RF>, String> { l.args_of("List").ok_or("the parameters must be lists".to_string())?.iter().map(|c| self.val(c)).collect() };
        let (a, b) = (rd(a)?, rd(b)?);
        if a.len() > b.len() + 1 {
            return Err("this hypergeometric series has radius of convergence 0".into());
        }
        if a.len() > 6 || b.len() > 6 {
            return Err("too many hypergeometric parameters".into());
        }
        let g = self.ctx.read(u, &[&x]).filter(|g| g.at(0, &Rat::zero()).is_some_and(|v| v.is_zero())).ok_or("the last argument of a hypergeometric function must be rational and vanish at the expansion point")?;
        let bad = |c: &RF| c.constant().is_some_and(|c| c.is_int() && !(c > Rat::zero()));
        if b.iter().any(bad) {
            return Err("a lower parameter is zero or a negative integer, so the series is undefined".into());
        }
        // polynomials in theta = u d/du, lowest first
        let prod = |fs: Vec<RF>| {
            fs.iter().fold(vec![RF::from(1)], |s, c| {
                let mut t = vec![RF::from(0); s.len() + 1];
                for (i, v) in s.iter().enumerate() {
                    t[i] = t[i].add(&v.mul(c));
                    t[i + 1] = t[i + 1].add(v);
                }
                t
            })
        };
        let one = RF::from(1);
        let left = prod([RF::from(0)].into_iter().chain(b.iter().map(|c| c.sub(&one))).collect());
        let right = prod(a.clone());
        // theta^k = sum S(k, i) u^i D^i
        let ord = b.len() + 1;
        let mut st = vec![vec![Rat::zero(); ord + 1]; ord + 1];
        st[0][0] = Rat::one();
        for k in 1..=ord {
            for i in 1..=k {
                st[k][i] = &(&Rat::from(i as i64) * &st[k - 1][i]) + &st[k - 1][i - 1];
            }
        }
        let mut c = vec![RF::from(0); ord + 1];
        for (poly, side) in [(&left, 1), (&right, -1)] {
            for (k, v) in poly.iter().enumerate() {
                for i in 0..=k {
                    let up = RF::from(Poly::var_pow(0, i as u32 + (side < 0) as u32));
                    c[i] = c[i].add(&v.mul(&st[k][i].clone().into()).mul(&up).mul(&RF::from(side)));
                }
            }
        }
        let ode = clear_rf(&c);
        let need = taylor_recurrence(&ode).need().max(ord) + 2;
        let mut v = vec![one.clone()];
        for k in 0..need as i64 {
            let f = |l: &[RF]| l.iter().fold(RF::from(1), |s, c| s.mul(&c.add(&RF::from(k))));
            let r = f(&a).div(&f(&b).mul(&RF::from(k + 1))).ok_or("a lower parameter makes a term infinite")?;
            v.push(v[k as usize].mul(&r));
        }
        let base = Holonomic::new(ode, v)?;
        if g == RF::var(0) { Ok(base) } else { base.compose(&g, self.nv()) }
    }
}
fn derivative_at(h: &str, d: &Expr, x: &Expr, i: usize) -> Result<Expr, String> {
    if let (1, Some(e)) = (i, match h {
        "AiryAi" => Some(call("AiryAiPrime", &[x])),
        "AiryBi" => Some(call("AiryBiPrime", &[x])),
        "AiryAiPrime" => Some(mul(x, &call("AiryAi", &[x]))),
        "AiryBiPrime" => Some(mul(x, &call("AiryBi", &[x]))),
        "DawsonF" => Some(sub(&int(1), &util::product(vec![int(2), x.clone(), call("DawsonF", &[x])]))),
        "Erfc" => Some(util::product(vec![int(-2), pow(&sym("Pi"), &Expr::frac(-1, 2)), exp(&util::neg(&powi(x, 2)))])),
        "Erfi" => Some(util::product(vec![int(2), pow(&sym("Pi"), &Expr::frac(-1, 2)), exp(&powi(x, 2))])),
        "SinIntegral" => Some(div(&call("Sin", &[x]), x)),
        "SinhIntegral" => Some(div(&call("Sinh", &[x]), x)),
        "BesselJ" | "BesselY" | "BesselI" | "BesselK" => {
            // stay with the orders m and m + 1
            let m = &d.args()[0];
            let next = call(h, &[&add(m, &int(1)), x]);
            let same = util::product(vec![m.clone(), powi(x, -1), d.clone()]);
            Some(if matches!(h, "BesselI") { add(&same, &next) } else { sub(&same, &next) })
        }
        _ => None,
    }) {
        return Ok(e);
    }
    quod_check::diff(d, x).map(|e| util::tidy(&e)).ok_or("a derivative rule is missing".into())
}
/// Classical orthogonal polynomials by their three-term recurrences.
fn classical(h: &str, m: i64) -> Poly {
    let x = Poly::var(0);
    let (mut a, mut b) = (Poly::one(), match h {
        "ChebyshevU" | "HermiteH" => x.scale(&Rat::from(2)),
        "LaguerreL" => con(1).sub(&x),
        _ => x.clone(),
    });
    for k in 1..=m {
        // b = P_k, a = P_(k-1)
        let c = match h {
            "LegendreP" => x.mul(&b).scale(&Rat::frac(2 * k + 1, k + 1)).sub(&a.scale(&Rat::frac(k, k + 1))),
            "HermiteH" => x.mul(&b).scale(&Rat::from(2)).sub(&a.scale(&Rat::from(2 * k))),
            "LaguerreL" => con(2 * k + 1).sub(&x).mul(&b).sub(&a.scale(&Rat::from(k))).scale(&Rat::frac(1, k + 1)),
            _ => x.mul(&b).scale(&Rat::from(2)).sub(&a),
        };
        a = b;
        b = c;
    }
    a
}

// ----- questions about expressions -----

/// Expansion points tried in turn.
fn centers() -> [Rat; 5] {
    [Rat::zero(), Rat::one(), Rat::from(2), Rat::frac(1, 2), Rat::from(-1)]
}
/// e read around one point: the function of x - c, c itself, and the interval of real x
/// on which e stays on the branch that the series at c describes.
struct Reading {
    r: Reader,
    h: Holonomic,
    c: Rat,
    span: Result<Span, String>,
}
/// Read e around the first point where it is analytic and its range of validity suits.
fn read_somewhere(e: &Expr, x: &Expr, suits: impl Fn(&Result<Span, String>) -> bool) -> Result<Reading, String> {
    if x.as_sym().is_none() {
        return Err("the variable must be a symbol".into());
    }
    if e.any(&mut |y| matches!(y.node(), quod_expr::Node::Real(_) | quod_expr::Node::Dec(..))) {
        return Err("approximate numbers cannot be used in an exact proof; write them as fractions".into());
    }
    let mut err = String::new();
    let mut first = None;
    for c in centers() {
        let mut r = Reader::new(x);
        let at = if c.is_zero() { util::tidy(e) } else { util::subst(e, x, &add(x, &Expr::rat(c.clone()))) };
        match r.read(&at) {
            Ok(h) => {
                let span = span(&[e], x, &c);
                let fine = suits(&span);
                let got = Reading { r, h, c, span };
                if fine {
                    return Ok(got);
                }
                first = first.or(Some(got));
            }
            Err(m) => if err.is_empty() { err = m },
        }
    }
    first.ok_or(err)
}
fn derivative_symbol(y: &Expr, k: usize, x: &Expr) -> Expr {
    let h = if k == 0 { y.clone() } else { Expr::apply(Expr::call("Derivative", vec![int(k as i64)]), vec![y.clone()]) };
    Expr::apply(h, vec![x.clone()])
}
/// The differential equation in terms of x itself.
fn ode_expr(ode: &[Poly], ctx: &Ctx, y: &Expr, x: &Expr, c: &Rat) -> Expr {
    let s = Poly::var(0).sub(&Poly::constant(c.clone()));
    let v = ode.iter().enumerate().map(|(i, p)| mul(&ctx.factored(&p.subst(0, &s)), &derivative_symbol(y, i, x))).collect();
    Expr::call("Equal", vec![util::sum(v), int(0)])
}
/// A differential equation with starting values satisfied by f(x).
pub fn differential_equation(f: &Expr, x: &Expr) -> Outcome {
    let read = format!("a linear differential equation with polynomial coefficients for {f}");
    match with_budget(30_000_000, || read_somewhere(f, x, |s| s.is_ok())).unwrap_or(Err("this needs more work than the budget allows".into())) {
        Err(e) => Outcome::refused(e),
        Ok(Reading { r, h, c, span }) => {
            let y = sym("y");
            let range = span.map_or(vec![], |s| s.conditions(x));
            let rec = taylor_recurrence(&h.ode);
            let nz = Expr::rat(c.clone());
            let mut v = vec![ode_expr(&h.ode, &r.ctx, &y, x, &c)];
            let mut k = Rat::one();
            for (i, u) in h.init.iter().enumerate().take(rec.need()) {
                if i > 0 {
                    k = k * Rat::from(i as i64);
                }
                v.push(call("Equal", &[&derivative_symbol(&y, i, &nz), &util::tidy(&mul(&Expr::rat(k.clone()), &r.ctx.expr(u)))]));
            }
            Outcome::exact(Expr::list(v), "the equation was derived by exact linear algebra from the equations of the parts, and the starting values single out this solution")
                .when(range)
                .note(format!("recurrence for the Taylor coefficients at {c}: {}", recurrence_expr(&rec, &r.ctx)))
        }
    }
    .read(read)
}
fn recurrence_expr(rec: &TaylorRecurrence, ctx: &Ctx) -> Expr {
    let mut k = ctx.clone();
    let n = sym("n");
    k.vars[0] = n.clone();
    // written with a[n] as the lowest term
    let by = -rec.s;
    let v = rec.q.iter().enumerate().map(|(j, q)| mul(&k.factored(&q.subst(0, &Poly::var(0).add(&con(by)))), &Expr::apply(sym("a"), vec![add(&n, &int(j as i64))]))).collect();
    Expr::call("Equal", vec![util::sum(v), int(0)])
}
/// (x - c)^k e in terms of the distance from c.
fn moved(e: &Expr, x: &Expr, c: &Rat, k: u32) -> Expr {
    let f = if c.is_zero() { util::tidy(e) } else { util::subst(e, x, &add(x, &Expr::rat(c.clone()))) };
    if k == 0 { f } else { util::expand(&mul(&powi(x, k as i64), &f)) }
}
/// The evidence behind an identity between holonomic functions.
#[derive(Clone, Debug)]
pub struct IdentityProof {
    pub lhs: Expr,
    pub rhs: Expr,
    pub x: Expr,
    pub center: Rat,
    /// Both sides were multiplied by this power of x - center first.
    pub factor: u32,
    /// Annihilates lhs - rhs, in powers of x - center.
    pub ode: Vec<Poly>,
    /// This many Taylor coefficients of lhs - rhs vanish and determine it.
    pub count: usize,
    ctx: Ctx,
}
impl IdentityProof {
    pub fn equation(&self) -> Expr {
        ode_expr(&self.ode, &self.ctx, &sym("d"), &self.x, &self.center)
    }
    /// Re-derive both sides separately and check: each solves the equation as far as its
    /// Taylor series shows, the needed coefficients agree, and the count is large enough.
    pub fn verify(&self) -> Result<(), String> {
        with_budget(60_000_000, || {
            let at = |e: &Expr| moved(e, &self.x, &self.center, self.factor);
            let mut r = Reader { ctx: self.ctx.clone(), x: self.x.clone() };
            let (a, b) = (r.read(&at(&self.lhs))?, r.read(&at(&self.rhs))?);
            let rec = taylor_recurrence(&self.ode);
            if rec.q.last().is_none_or(|q| q.is_zero()) || rec.need() > self.count {
                return Err("too few coefficients were compared".into());
            }
            let extra = self.count + self.ode.len() + 6;
            let (u, v) = (a.series(extra)?, b.series(extra)?);
            if u.iter().zip(&v).any(|(x, y)| x != y) {
                return Err("the Taylor coefficients of the two sides differ".into());
            }
            for s in [u, v] {
                // coefficient of x^m in the equation applied to one side
                let top = rec.s + rec.q.len() as i64 - 1;
                for m in 0..extra as i64 - top.max(0) {
                    let t = rec.q.iter().enumerate().fold(RF::from(0), |t, (j, q)| {
                        let i = m + rec.s + j as i64;
                        if i < 0 { t } else { t.add(&at_int(q, m).mul(&s[i as usize])) }
                    });
                    if !t.is_zero() {
                        return Err("one side does not satisfy the equation".into());
                    }
                }
            }
            Ok(())
        })
        .unwrap_or(Err("the check needs more work than the budget allows".into()))
    }
}
/// Decide lhs == rhs for holonomic functions of x. The value is True or False.
pub fn prove_identity(lhs: &Expr, rhs: &Expr, x: &Expr) -> (Outcome, Option<IdentityProof>) {
    let read = format!("whether {lhs} equals {rhs} as functions of {x}");
    let r = with_budget(60_000_000, || {
        // choose a point where both sides are analytic, then close under subtraction
        let mut last = String::new();
        let mut found: Option<(Reader, Holonomic, Rat, u32, Vec<Expr>)> = None;
        // a pole at the point is removed by multiplying both sides by a power of x - c
        for (c, k) in centers().into_iter().flat_map(|c| (0..=2).map(move |k| (c.clone(), k))) {
            let mut r = Reader::new(x);
            let go = (|| {
                let a = r.read(&moved(lhs, x, &c, k))?;
                let b = r.read(&moved(rhs, x, &c, k))?;
                a.add(&b.scale(&RF::from(-1)), r.nv())
            })();
            match go {
                Ok(h) => {
                    // a rational coefficient settles the question; other constants may not
                    let sure = h.first_nonzero().is_none_or(|i| h.init[i].constant().is_some());
                    // an identity holds only as far as both sides stay on their branches
                    let range = match h.first_nonzero() {
                        Some(_) => vec![],
                        None => match span(&[lhs, rhs], x, &c) {
                            Ok(s) => s.conditions(x),
                            Err(e) => {
                                last = format!("the two sides agree near {x} = {c}, but {e}");
                                continue;
                            }
                        },
                    };
                    if sure || found.is_none() {
                        found = Some((r, h, c, k, range));
                    }
                    if sure {
                        break;
                    }
                }
                Err(e) => if last.is_empty() { last = e },
            }
        }
        found.ok_or(last)
    })
    .unwrap_or(Err("this needs more work than the budget allows".into()));
    let (r, h, c, factor, range) = match r {
        Err(e) => return (Outcome::refused(e).read(read), None),
        Ok(x) => x,
    };
    let base = if c.is_zero() { x.to_string() } else { format!("({})", sub(x, &Expr::rat(c.clone()))) };
    let times = if factor == 0 { String::new() } else { format!(" (both sides multiplied by {base}^{factor})") };
    let Some(k) = h.first_nonzero() else {
        let p = IdentityProof { lhs: lhs.clone(), rhs: rhs.clone(), x: x.clone(), center: c.clone(), factor, count: h.init.len(), ode: h.ode, ctx: r.ctx };
        if let Err(e) = p.verify() {
            return (Outcome::refused(format!("internal check failed: {e}")).read(read), None);
        }
        let many = if p.count == 1 { "its first Taylor coefficient".to_string() } else { format!("its first {} Taylor coefficients", p.count) };
        let o = Outcome::exact(Expr::bool(true), format!("the difference{times} solves a linear differential equation of order {} and is fixed by {many} at {x} = {c}, which vanish{}", p.ode.len() - 1, if p.count == 1 { "es" } else { "" }))
            .note(format!("equation for the difference: {}", p.equation()))
            .note(if range.is_empty() { format!("neither side has a branch point on the real line, so the identity holds for every real {x} where both sides exist") } else { "outside the stated range one side changes its branch, and the identity may fail there".into() })
            .when(range);
        return (o.read(read), Some(p));
    };
    let v = r.ctx.expr(&h.init[k]);
    let differ = format!("the Taylor coefficients of {base}^{k} at {x} = {c} differ by {v}{times}");
    let nonzero = h.init[k].constant().is_some() || ball(&v, 200).and_then(|b| b.sign()).is_some_and(|s| s != 0);
    let o = if nonzero {
        Outcome::exact(Expr::bool(false), differ)
    } else {
        // different constants may still be equal numbers
        match num::eval(&v, &crate::pieces::samples(&v, &[])) {
            Some(z) if z.abs() > 1e-6 => Outcome::new(Expr::bool(false), Status::Estimate, format!("{differ}, which is numerically about {:.6} at test values", z.0)),
            _ => Outcome::refused(format!("the identity holds exactly if {v} is 0, and that could not be decided")),
        }
    };
    (o.read(read), None)
}

// ----- general term of the Taylor series -----

/// f as an explicit power series: a finite part plus Sum[c(n) x^(g n + r), {n, n0, Infinity}].
pub fn power_series(f: &Expr, x: &Expr, n: &Expr) -> Outcome {
    let read = format!("the Taylor series of {f} with an explicit general term");
    if n.as_sym().is_none() || n == x || f.contains(n) {
        return Outcome::refused("the index must be a new symbol").read(read);
    }
    let r = with_budget(30_000_000, || -> Result<(Expr, Holonomic, Rat, Option<Span>), String> {
        let Reading { r, h, c, span } = read_somewhere(f, x, |s| s.is_ok())?;
        let span = span.ok();
        let v = general_term(f, &r, &h, &c, x, n)?;
        if !v.contains(n) {
            return Ok((v, h, c, span));
        }
        // the formula must give back the series it came from
        let count = 14 + taylor_recurrence(&h.ode).need();
        let u = h.series(count)?;
        let env = crate::pieces::samples(&Expr::list(u.iter().map(|u| r.ctx.expr(u)).chain([v.clone()]).collect()), &[x, n]);
        let mut got = vec![0.0; count];
        for t in v.args_of("Plus").map_or(vec![v.clone()], |a| a.to_vec()) {
            let (g, from) = match t.args_of("Sum") {
                Some([g, l]) => (g.clone(), l.args()[1].as_i64()),
                _ => (t, None),
            };
            for i in from.map_or(0..=0, |f| f..=count as i64) {
                let g = if from.is_some() { util::subst(&g, n, &int(i)) } else { g.clone() };
                // the exponent of x - c, from the logarithmic derivative
                let at = |y: f64| num::eval(&g, &[&env[..], &[(x.clone(), num::C::re(c.to_f64() + y))]].concat()).map(|v| v.0);
                let (a, b) = (at(1.0).ok_or("the formula could not be checked")?, at(2.0).ok_or("the formula could not be checked")?);
                if a == 0.0 {
                    continue;
                }
                let k = (b / a).log2().round() as usize;
                if k < count {
                    got[k] += a;
                }
            }
        }
        for (g, u) in got.iter().zip(&u) {
            let w = num::eval(&r.ctx.expr(u), &env).ok_or("the formula could not be checked")?;
            if !num::close(num::C::re(*g), w, 1e-8) {
                return Err("internal check failed: the general term does not reproduce the series".into());
            }
        }
        Ok((v, h, c, span))
    })
    .unwrap_or(Err("this needs more work than the budget allows".into()));
    match r {
        Err(e) => Outcome::refused(e),
        Ok((v, h, c, span)) => {
            let finite = !v.contains(n);
            let o = Outcome::exact(v, "the coefficients satisfy a recurrence derived from a differential equation for the function, and the recurrence was solved exactly").note("cross-check: the formula gives back the first coefficients numerically");
            // the nearest other zero of the leading coefficient bounds the disk from below
            let lead: Option<Vec<f64>> = dense(&h.ode[h.order()]).map(|v| v.iter().map(|c| c.to_f64()).collect());
            let jump = span.map_or(f64::INFINITY, |s| s.radius(c.to_f64()));
            let k = lead.as_ref().map_or(0, |v| v.iter().take_while(|c| **c == 0.0).count());
            match lead {
                _ if finite => o.note("the series ends, so it equals the function for every value"),
                Some(v) if v.len() == k + 1 && jump.is_infinite() => o.note(format!("the series converges for every {x}")),
                Some(v) => {
                    let m = if v.len() == k + 1 { f64::INFINITY } else { num::roots(&v[k..]).iter().map(|z| z.abs()).fold(f64::INFINITY, f64::min) };
                    let at = if c.is_zero() { x.to_string() } else { sub(x, &Expr::rat(c.clone())).to_string() };
                    let why = if jump < m * (1.0 - 1e-9) { "place where the function changes its branch" } else { "singular point of the equation" };
                    o.note(format!("the series converges to the function at least for |{at}| < {:.6}, the distance to the nearest {why}", m.min(jump))).note(format!("expanded at {x} = {c}"))
                }
                None => o,
            }
        }
    }
    .read(read)
}
fn general_term(f: &Expr, r: &Reader, h: &Holonomic, c: &Rat, x: &Expr, n: &Expr) -> Result<Expr, String> {
    let rec = taylor_recurrence(&h.ode);
    let mut ctx = r.ctx.clone();
    ctx.vars[0] = n.clone();
    let dx = if c.is_zero() { x.clone() } else { sub(x, &Expr::rat(c.clone())) };
    let term = |a: &Expr, e: &Expr| mul(a, &pow(&dx, e));
    let sum = |a: Expr, from: i64| if a.is_int(0) { a } else { call("Sum", &[&a, &Expr::list(vec![n.clone(), int(from), sym("Infinity")])]) };
    let w = rec.q.len() - 1;
    let q = crate::rf::clear(rec.q.clone());
    let need = rec.need();
    // a polynomial is its own series
    if Ctx::new(&[x]).read(f, &[x]).is_some_and(|p| !p.d.has_var(0)) {
        return Ok(util::expand(&util::tidy(f)));
    }
    if w == 0 {
        // finitely many terms
        let u = h.series(need)?;
        return Ok(util::sum(u.iter().enumerate().map(|(k, u)| term(&r.ctx.expr(u), &int(k as i64))).collect()));
    }
    // the recurrence links u(k) to u(k + w) for k = m + s; indices from `safe` on obey it
    let safe = need.max(rec.s.max(0) as usize) as i64;
    let nonzero: Vec<usize> = (0..=w).filter(|j| !q[*j].is_zero()).collect();
    let mut out = vec![];
    if nonzero == [0, w] {
        let g = w as i64;
        let u = h.series((safe + 4 * g + 4) as usize)?;
        for k in 0..safe {
            out.push(term(&r.ctx.expr(&u[k as usize]), &int(k)));
        }
        // k = g i + e for e in a full set of residues, starting at `safe`
        for k0 in safe..safe + g {
            if u[k0 as usize].is_zero() {
                continue;
            }
            // whole-number labels: i starts where the exponent formula is simplest
            let (i0, e) = (k0.div_euclid(g), k0.rem_euclid(g));
            let k = Poly::var(0).scale(&Rat::from(g)).add(&con(e));
            let m = k.sub(&con(rec.s));
            let f = RF::new(q[0].subst(0, &m).neg(), q[w].subst(0, &m));
            // a formula from i = 0 on is simpler when the ratio is regular there
            let (fz, fp) = (f.n.coeffs(0), f.d.coeffs(0));
            let regular = i0 > 0 && !u[e as usize].is_zero() && !fz[0].is_zero() && !fp[0].is_zero() && {
                let mut y = Some(u[e as usize].clone());
                (0..i0 + 2).all(|i| {
                    y = y.as_ref().and_then(|y| Some(y.mul(&f.at(0, &Rat::from(i))?)));
                    y.is_some() && y.as_ref() == u.get((g * (i + 1) + e) as usize)
                })
            };
            if regular {
                let start = crate::hyper::Term::one().times(&u[e as usize]).eval(0, 0).ok_or("the general term could not be written down")?;
                if let Some(v) = crate::closed::from_ratio(&ctx, &crate::hyper::Fac::from_rf(&f), 0, &start) {
                    (0..i0).for_each(|i| out[(g * i + e) as usize] = int(0));
                    out.push(sum(term(&v, &add(&mul(&int(g), n), &int(e))), 0));
                    continue;
                }
            }
            let start = crate::hyper::Term::one().times(&u[k0 as usize]).eval(0, 0).ok_or("the general term could not be written down")?;
            let v = crate::closed::from_ratio(&ctx, &crate::hyper::Fac::from_rf(&f), i0, &start).ok_or("the general term is not a product of powers and factorials")?;
            // leading explicit terms that already fit the formula are absorbed
            let mut from = i0;
            while from > 0 {
                let k = g * (from - 1) + e;
                let want = r.ctx.expr(&u[k as usize]);
                if util::subst(&v, n, &int(from - 1)) != want || want.is_int(0) {
                    break;
                }
                out[k as usize] = int(0);
                from -= 1;
            }
            out.push(sum(term(&v, &add(&mul(&int(g), n), &int(e))), from));
        }
        return Ok(util::sum(out));
    }
    let constant = |q: &[Poly]| -> Option<Vec<RF>> { q.iter().map(|c| (!c.has_var(0)).then(|| c.clone().into())).collect() };
    let mut scaled = false;
    let p = constant(&q).or_else(|| {
        // k! u(k): coefficient j is multiplied by (k + w)!/(k + j)! with k = m + s
        let z = clear(q.iter().enumerate().map(|(j, c)| (j + 1..=w).fold(c.clone(), |c, t| c.mul(&Poly::var(0).add(&con(rec.s + t as i64))))).collect());
        scaled = true;
        constant(&z)
    });
    let p = p.ok_or("the coefficients satisfy a recurrence without a simple closed form; the differential equation gives it")?;
    let mut u = h.series(safe as usize + 2 * w)?;
    let raw = u.clone();
    if scaled {
        u.iter_mut().enumerate().for_each(|(k, u)| *u = u.mul(&Rat::from(Int::factorial(k as u64)).into()));
    }
    // continue the recurrence back to index 0 so that the formula has no shift
    let inv = p[0].inv().ok_or("degenerate recurrence")?;
    let mut v: Vec<RF> = u[safe as usize..safe as usize + w].to_vec();
    for _ in 0..safe {
        let y = (1..=w).fold(RF::from(0), |t, j| t.sub(&p[j].mul(&v[j - 1]))).mul(&inv);
        v.insert(0, y);
    }
    let first = (0..safe as usize).rev().take_while(|k| u[*k] == v[*k]).last().unwrap_or(safe as usize);
    let g = crate::rsolve::CFinite::new(&p, &v[..w], ctx.vars.len()).ok_or("the recurrence for the coefficients is too large")?;
    for (k, u) in raw.iter().enumerate().take(first) {
        out.push(term(&r.ctx.expr(u), &int(k as i64)));
    }
    let mut a = g.expr(&ctx, n);
    if scaled {
        a = div(&a, &call("Factorial", &[n]));
    }
    out.push(sum(term(&a, n), first as i64));
    Ok(util::sum(out))
}

// ----- rigorous evaluation -----

/// Enclosure of an exact real constant.
pub(crate) fn ball(e: &Expr, p: usize) -> Option<Ball> {
    if let Some(r) = e.as_rat() {
        return Some(Ball::rat(&r, p));
    }
    if e.is_sym("Pi") {
        return Some(Ball::pi(p));
    }
    if e.is_sym("E") {
        return Ball::from_i64(1, p).exp();
    }
    let a = e.args();
    Some(match (e.head_name()?, a) {
        ("Gamma", [x]) => gamma_ball(&x.as_rat()?, p)?,
        ("AiryAi" | "AiryBi" | "AiryAiPrime" | "AiryBiPrime", [x]) if x.is_int(0) => {
            // Ai(0) = 3^(-2/3)/Gamma(2/3), Ai'(0) = -3^(-1/3)/Gamma(1/3), Bi = Sqrt[3] |Ai|
            let prime = e.head_name().unwrap().ends_with("Prime");
            let three = Ball::from_i64(3, p);
            let root = three.root(3)?;
            let v = if prime { root.mul(&gamma_ball(&Rat::frac(1, 3), p)?) } else { root.powi(2)?.mul(&gamma_ball(&Rat::frac(2, 3), p)?) }.inv()?;
            match e.head_name().unwrap() {
                "AiryAi" => v,
                "AiryAiPrime" => v.neg(),
                _ => v.mul(&three.sqrt()?),
            }
        }
        ("Plus", _) => a.iter().try_fold(Ball::from_i64(0, p), |s, x| Some(s.add(&ball(x, p)?)))?,
        ("Times", _) => a.iter().try_fold(Ball::from_i64(1, p), |s, x| Some(s.mul(&ball(x, p)?)))?,
        ("Power", [b, k]) => match (k.as_i64(), k.as_rat()) {
            (Some(k), _) => ball(b, p)?.powi(k)?,
            (_, Some(r)) if r == Rat::frac(1, 2) => ball(b, p)?.sqrt()?,
            (_, Some(r)) if r == Rat::frac(-1, 2) => ball(b, p)?.sqrt()?.inv()?,
            _ if b.is_sym("E") => ball(k, p)?.exp()?,
            _ => ball(b, p)?.ln()?.mul(&ball(k, p)?).exp()?,
        },
        ("Log", [x]) => ball(x, p)?.ln()?,
        ("Sin", [x]) => ball(x, p)?.sin(),
        ("Cos", [x]) => ball(x, p)?.cos(),
        ("Sinh" | "Cosh", [x]) => {
            let y = ball(x, p)?;
            let (u, v) = (y.exp()?, y.neg().exp()?);
            (if e.head_name() == Some("Sinh") { u.sub(&v) } else { u.add(&v) }).mul(&Ball::rat(&Rat::frac(1, 2), p))
        }
        ("ArcTan", [x]) => ball(x, p)?.atan(),
        ("ArcSin", [x]) => ball(x, p)?.asin()?,
        ("ArcCos", [x]) => ball(x, p)?.acos()?,
        ("LegendreP" | "ChebyshevT" | "ChebyshevU" | "HermiteH" | "LaguerreL", [m, x]) if m.as_i64().is_some_and(|m| (0..=60).contains(&m)) => {
            Ball::rat(&eval_dense(&dense(&classical(e.head_name()?, m.as_i64()?))?, &x.as_rat()?), p)
        }
        ("Erf", [x]) => ball(x, p)?.erf()?,
        ("Erfc", [x]) => Ball::from_i64(1, p).sub(&ball(x, p)?.erf()?),
        _ => return None,
    })
}
/// Gamma at thirds and quarters from complete elliptic integrals (Borwein and Zucker).
fn gamma_ball(x: &Rat, p: usize) -> Option<Ball> {
    let int = |k| Ball::from_i64(k, p);
    let pi = Ball::pi(p);
    // K(m) = Pi/2 sum (binomial(2k,k)/4^k)^2 m^k, coefficients at most 1
    let elliptic = |m: &Ball| -> Option<Ball> {
        let (mut t, mut s) = (int(1), int(1));
        for k in 1..10 * p as i64 {
            t = t.mul(m).mul(&Ball::rat(&Rat::frac((2 * k - 1).pow(2), 4 * k * k), p));
            s = s.add(&t);
            if t.mid.abs() <= Int::from(4) {
                // m <= 1/2, so the rest is at most the last term
                let e = Rat::new(t.mid.abs() + &t.rad, Int::ONE.shl(p));
                return Some(s.add(&Ball::interval(&-e.clone(), &e, p)).mul(&pi).mul(&Ball::rat(&Rat::frac(1, 2), p)));
            }
        }
        None
    };
    let half = Ball::rat(&Rat::frac(1, 2), p);
    let third = || -> Option<Ball> {
        // K((2 - Sqrt[3])/4) = 3^(1/4) Gamma(1/3)^3/(2^(7/3) Pi)
        let m = int(2).sub(&int(3).sqrt()?).mul(&half).mul(&half);
        elliptic(&m)?.mul(&int(128).root(3)?).mul(&pi).div(&int(3).root(4)?)?.root(3)
    };
    let quarter = || elliptic(&half)?.mul(&int(4)).mul(&pi.sqrt()?).sqrt();
    // shift into (0, 1)
    let f = Rat::from(x.floor());
    let b = x - &f;
    let base = match (b.num().to_i64()?, b.den().to_i64()?) {
        (1, 2) => pi.sqrt()?,
        (1, 3) => third()?,
        (2, 3) => pi.mul(&int(2)).div(&int(3).sqrt()?.mul(&third()?))?,
        (1, 4) => quarter()?,
        (3, 4) => pi.mul(&int(2).sqrt()?).div(&quarter()?)?,
        _ => return None,
    };
    let k = f.to_i64().filter(|k| k.abs() < 200)?;
    let c = if k >= 0 { (0..k).fold(Rat::one(), |c, i| c * (&b + &Rat::from(i))) } else { (k..0).fold(Rat::one(), |c, i| c / (&b + &Rat::from(i))) };
    Some(base.mul(&Ball::rat(&c, p)))
}
/// Coefficients of a one-variable polynomial.
fn dense(p: &Poly) -> Option<Vec<Rat>> {
    p.coeffs(0).iter().map(|c| c.as_constant()).collect()
}
fn eval_dense(c: &[Rat], x: &Rat) -> Rat {
    c.iter().rev().fold(Rat::zero(), |s, k| s * x.clone() + k)
}
/// From Taylor coefficients of a solution at 0 to those at h (as many as the order), with
/// proven error bounds; None if the remainder cannot be bounded for this h.
fn advance(ode: &[Poly], init: &[Ball], h: &Rat, p: usize) -> Option<Vec<Ball>> {
    let r = ode.len() - 1;
    let rec = taylor_recurrence(ode);
    let q: Vec<Vec<Rat>> = rec.q.iter().map(dense).collect::<Option<_>>()?;
    let w = q.len() - 1;
    let lead = &q[w];
    let d = lead.len() - 1;
    let top = rec.s + w as i64;
    let hs: Vec<Rat> = (0..=w as i64).map(|j| h.pow(j)).collect();
    if w > 0 && q[..w].iter().any(|c| c.len() > d + 1) {
        return None;
    }
    // sum over j of |q_j(m)/q_w(m)| |h|^(w-j) <= bound(N) for all m >= N
    let bound = |n: i64| -> Option<Rat> {
        let n = Rat::from(n);
        let size = |c: &[Rat], skip: bool| c.iter().enumerate().filter(|x| !skip || x.0 != d).fold(Rat::zero(), |s, (i, x)| s + x.abs() * n.pow(i as i64 - d as i64));
        let low = lead[d].abs() - size(lead, true);
        if !(low > Rat::zero()) {
            return None;
        }
        Some((0..w).fold(Rat::zero(), |s, j| s + size(&q[j], false) * hs[w - j].abs()) / low)
    };
    // what one term costs: long fractions in the equation and the step make it dear
    let long = |r: &Rat| r.num().bits() + r.den().bits();
    let size = 1 + hs.iter().chain(q.iter().flatten()).map(long).max().unwrap_or(0) / 64;
    let mut start = (init.len() as i64 - top).max(1);
    let rho = loop {
        match bound(start) {
            Some(b) if b <= Rat::frac(3, 4) => break b,
            _ if start > 20_000 => return None,
            _ => start = start * 2,
        }
    };
    // terms t_k = u_k h^k
    let hb = |k: usize| Ball::rat(&h.pow(k as i64), p);
    let mut t: Vec<Ball> = init.iter().enumerate().map(|(k, u)| u.mul(&hb(k))).collect();
    let tiny = Int::ONE;
    loop {
        let k = t.len() as i64;
        let m = k - top;
        if m > start && k as usize > r + w {
            let last = t[t.len() - w.max(1)..].iter().all(|b| b.mid.abs() <= tiny);
            if last || w == 0 {
                break;
            }
        }
        if t.len() > 60_000 || !spend((1 + w) * (2 + (p + t[t.len() - 1].mid.bits()) / 64) * size) {
            return None;
        }
        let mr = Rat::from(m);
        let l = eval_dense(lead, &mr);
        let mut s = Ball::from_i64(0, p);
        for j in 0..w {
            let i = m + rec.s + j as i64;
            if i >= 0 {
                let c = eval_dense(&q[j], &mr);
                if !c.is_zero() {
                    s = s.sub(&t[i as usize].mul(&Ball::rat(&(c * &hs[w - j] / &l), p)));
                }
            }
        }
        t.push(s);
    }
    // remainder: from here on every window of w terms is at most rho times the one before
    let k = t.len() as i64;
    let big = t[t.len() - w.max(1)..].iter().map(|b| b.mid.abs() + &b.rad).fold(Int::ZERO, |a, b| a.max(b));
    let big = Rat::new(big, Int::ONE.shl(p));
    let ww = w.max(1) as i64;
    let mut out = vec![];
    for i in 0..r {
        let mut s = Ball::from_i64(0, p);
        let mut c = Rat::one();
        for (k, x) in t.iter().enumerate().skip(i) {
            if k > i {
                c = c * Rat::frac(k as i64, k as i64 - i as i64);
            }
            s = s.add(&if i == 0 { x.clone() } else { x.mul(&Ball::rat(&c, p)) });
        }
        // binomial(k, i) <= k^i
        let grow = Rat::frac(k + 2 * ww, k + ww).pow(i as i64);
        let ratio = &rho * &grow;
        if !(ratio < Rat::one()) {
            return None;
        }
        let e = &(&big * &Rat::from(ww)) * &(Rat::from(k + ww).pow(i as i64) / (Rat::one() - ratio));
        let s = s.add(&Ball::interval(&-e.clone(), &e, p));
        out.push(s.div(&hb(i))?);
    }
    Some(out)
}
/// f(at) to the given number of significant digits, with a proof of the enclosure.
pub fn evaluate(f: &Expr, x: &Expr, at: &Rat, digits: usize) -> Outcome {
    let read = format!("the value of {f} at {x} = {at} to {digits} digits");
    if digits == 0 || digits > 5000 {
        return Outcome::refused("the number of digits must be between 1 and 5000").read(read);
    }
    let r = with_budget(40_000_000, || -> Result<(Ball, usize), String> {
        // a formula made of elementary functions needs no differential equation
        let mut p = (digits as f64 * 3.3220) as usize + 64;
        let direct = util::subst(f, x, &Expr::rat(at.clone()));
        while let Some(b) = ball(&direct, p).filter(|_| p < 60_000 && spend(p * p / 16)) {
            fits(&b, p, digits)?;
            if b.round_digits(digits).is_some() || b.mid.is_zero() && b.rad.is_zero() {
                return Ok((b, 0));
            }
            p *= 2;
        }
        let Reading { r, h, c, span } = read_somewhere(f, x, |s| s.as_ref().is_ok_and(|s| s.holds(at)))?;
        if !span?.holds(at) {
            return Err(format!("{f} changes its branch, or has a singular point, between {x} = {c} and {x} = {at}, so following it from there would give a wrong value"));
        }
        if let Some(v) = (1..r.ctx.vars.len()).find(|v| h.ode.iter().any(|q| q.has_var(*v))) {
            return Err(format!("the differential equation contains {}, and only rational coefficients are supported here", r.ctx.vars[v]));
        }
        let target = at - &c;
        let mut p = (digits as f64 * 3.3220) as usize + 64;
        loop {
            let init: Option<Vec<Ball>> = h.init.iter().map(|u| ball(&r.ctx.expr(u), p)).collect();
            let init = init.ok_or("a starting value of this function has no rigorous numerical method here")?;
            let (b, steps) = travel(&h, init, &target, p)?;
            fits(&b, p, digits)?;
            if b.round_digits(digits).is_some() || b.mid.is_zero() && b.rad.is_zero() {
                return Ok((b, steps));
            }
            if p > 60_000 {
                return Err("the requested accuracy was not reached".into());
            }
            p = p * 2;
        }
    })
    .unwrap_or(Err("this evaluation needs more work than the budget allows".into()));
    match r {
        Err(e) => Outcome::refused(e),
        Ok((b, _)) if b.mid.is_zero() && b.rad.is_zero() => Outcome::exact(int(0), "the value follows directly from the starting values"),
        Ok((b, steps)) => match b.round_digits(digits) {
            Some(v) if steps == 0 => Outcome::new(Expr::dec(v, digits as u32), Status::Enclosed, format!("the formula was evaluated in interval arithmetic, so all {digits} digits are right up to one unit in the last place")),
            Some(v) => Outcome::new(Expr::dec(v, digits as u32), Status::Enclosed, format!("the differential equation was followed in {steps} Taylor step{} with a proven bound for every remainder, so all {digits} digits are right up to one unit in the last place", if steps == 1 { "" } else { "s" })),
            None => Outcome::refused("the value is too close to 0 to give correct significant digits"),
        },
    }
    .read(read)
}
/// Zero may be the true value: stop once the enclosure is tiny. Numbers with tens of
/// thousands of digits before the point are not worth printing.
fn fits(b: &Ball, p: usize, digits: usize) -> Result<(), String> {
    let small = p as i64 - (b.mid.abs() + &b.rad).bits() as i64;
    if b.contains_zero() && !b.rad.is_zero() && small > 400 + 4 * digits as i64 {
        return Err(format!("the value is 0 or smaller than 10^-{}, so it has no significant digits to give", small * 3 / 10));
    }
    if b.mid.bits() > p + 60_000 { Err("the value is larger than 10^18000, which is out of range here".into()) } else { Ok(()) }
}
fn travel(h: &Holonomic, init: Vec<Ball>, target: &Rat, p: usize) -> Result<(Ball, usize), String> {
    let mut here = Rat::zero();
    let mut u = init;
    let mut ode = h.ode.clone();
    if target.is_zero() {
        return Ok((u[0].clone(), 0));
    }
    let mut steps = 0;
    let mut go = target.clone();
    loop {
        let left = target - &here;
        if left.is_zero() {
            return Ok((u[0].clone(), steps));
        }
        if go.abs() > left.abs() {
            go = left.clone();
        }
        match advance(&ode, &u, &go, p) {
            Some(v) => {
                u = v;
                here = &here + &go;
                steps += 1;
                let s = Poly::var(0).add(&Poly::constant(here.clone()));
                ode = clear(h.ode.iter().map(|c| c.subst(0, &s)).collect());
                if ode.last().unwrap().coeffs(0)[0].is_zero() && here != *target {
                    return Err(format!("the path runs into a singular point of the equation at distance {here} from the starting point"));
                }
                go = &go * &Rat::from(2);
            }
            None => {
                go = simple(&(&go * &Rat::frac(1, 2)));
                if go.is_zero() || go.abs() < Rat::frac(1, 1 << 14) || steps > 400 {
                    return Err("a singular point of the differential equation is on the way to this value or too close to it".into());
                }
            }
        }
    }
}
/// A nearby dyadic number with few bits, so that coefficients stay small.
fn simple(x: &Rat) -> Rat {
    let k = 1i64 << 16;
    let v = (x.abs() * Rat::from(k)).to_f64();
    let e = v.log2().floor() as i32;
    let unit = 2f64.powi(e - 3);
    let y = Rat::frac(((v / unit).floor() * unit) as i64, k);
    if x.is_neg() { -y } else { y }
}
