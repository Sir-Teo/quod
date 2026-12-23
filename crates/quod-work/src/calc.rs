//! Derivatives, integrals and definitions inside a line of working.
use crate::decide::{roots, zeros};
use crate::real::*;
use quod_check::{diff, prove_derivative, prove_equal};
use quod_engine::{arith, integrate, numeric, simplify};
use quod_expr::Expr;
use quod_num::{Ball, Rat};

/// A name introduced by the working: `f(x) = ...`, `y = ...`, `let u = ...`.
#[derive(Clone, Debug)]
pub struct Def {
    pub name: String,
    pub param: Option<Expr>,
    pub body: Expr,
}
/// Facts met while replacing derivatives and integrals by their values.
#[derive(Clone, Default)]
pub struct Notes {
    /// The variable of an unevaluated indefinite integral.
    pub anti: Option<Expr>,
    /// Integrals known only as an interval of possible values.
    pub env: Vec<(Expr, Ball)>,
    /// A definite integral whose integrand blows up at this point of the range.
    pub blow: Option<(Expr, Expr)>,
    /// [F] from a to b, for comparison with the integral it came from.
    pub brack: Option<(Expr, Expr)>,
    /// The side is this one integral or bracket and nothing else.
    pub whole: bool,
    /// (integrand, variable) of a definite integral.
    pub area: Option<(Expr, Expr)>,
    /// A derivative was taken: (function, variable).
    pub deriv: Option<(Expr, Expr)>,
    /// A value that rests on more than the checker's proof.
    pub weak: bool,
}

pub fn main_var(e: &Expr) -> Option<Expr> {
    let v: Vec<Expr> = e.variables().into_iter().filter(|v| !v.is_sym("C") && !v.is_sym("K")).collect();
    for n in ["x", "t", "theta", "u", "y", "z", "s", "w", "v", "r", "n"] {
        if let Some(t) = v.iter().find(|t| t.is_sym(n)) {
            return Some(t.clone());
        }
    }
    v.first().cloned()
}

pub fn resolve(e: &Expr, defs: &[Def], notes: &mut Notes) -> Result<Expr, String> {
    if e.as_sym().is_some() {
        return Ok(defs.iter().rev().find(|d| d.param.is_none() && e.is_sym(&d.name)).map_or(e.clone(), |d| d.body.clone()));
    }
    let Some(h) = e.head_name() else { return Ok(e.clone()) };
    let a = e.args();
    let pick = |v: &Expr, f: &Expr| if v.is_sym("Main") { main_var(f).unwrap_or(Expr::sym("x")) } else { v.clone() };
    match (h, a) {
        ("Deriv", [f, v]) => {
            if let Some(s) = f.as_sym() {
                if !defs.iter().any(|d| d.name == s.name()) && f != v {
                    return Err(format!("I don't know which function {f} stands for, so I can't check its derivative"));
                }
            }
            let g = resolve(f, defs, notes)?;
            // dy/du when u = sin x is itself a function of x
            if let Some(d) = v.as_sym().and_then(|n| defs.iter().find(|d| d.name == n.name() && d.param.is_none())) {
                if !g.contains(v) {
                    let u = resolve(&d.body, defs, notes)?;
                    let x = main_var(&u).ok_or("This variable is a constant")?;
                    if let (Some(p), Some(q)) = (diff(&g, &x), diff(&u, &x)) {
                        if !q.is_int(0) && !heavy(&p) && !heavy(&q) {
                            return Ok(times(&p, &pow(&q, Rat::from(-1))));
                        }
                    }
                }
            }
            let v = pick(v, &g);
            if let Some(n) = opaque(&g) {
                return Err(format!("I don't know which function {n} stands for, so I can't check its derivative"));
            }
            if heavy(&g) {
                return Err("This is too large for me to differentiate".into());
            }
            notes.deriv = Some((g.clone(), v.clone()));
            if notes.anti.is_some() {
                notes.anti = None;
            }
            diff(&g, &v).ok_or_else(|| format!("I don't have a rule for the derivative of {}", pretty(&g)))
        }
        ("At", [g, v, c]) => {
            let (g, c) = (resolve(g, defs, notes)?, resolve(c, defs, notes)?);
            Ok(g.subst_raw(v, &c))
        }
        ("Integ", [f, v, rest @ ..]) => {
            let inner: Vec<Def> = defs.iter().filter(|d| !v.is_sym(&d.name)).cloned().collect();
            let f = resolve(f, &inner, notes)?;
            let v = pick(v, &f);
            if heavy(&f) {
                return Err("This integral is too large for me to check".into());
            }
            if let [a, b] = rest {
                let (a, b) = (resolve(a, defs, notes)?, resolve(b, defs, notes)?);
                notes.area = Some((f.clone(), v.clone()));
                return area(&f, &v, &a, &b, notes);
            }
            // an integral in u, where u = u(x) was introduced earlier, is read back in x
            if let Some(d) = defs.iter().rev().find(|d| d.param.is_none() && v.is_sym(&d.name)) {
                let x = main_var(&d.body).ok_or("This substitution has no variable")?;
                let du = diff(&d.body, &x).ok_or("I can't differentiate this substitution")?;
                notes.anti = Some(x.clone());
                return Ok(call("Integrate", &[&times(&f.subst_raw(&v, &d.body), &du), &x]));
            }
            notes.anti = Some(v.clone());
            Ok(call("Integrate", &[&f, &v]))
        }
        ("Brack", [f, p, q]) => {
            let (f, p, q) = (resolve(f, defs, notes)?, resolve(p, defs, notes)?, resolve(q, defs, notes)?);
            let v = main_var(&f).unwrap_or(Expr::sym("x"));
            notes.brack = Some((f.clone(), v.clone()));
            Ok(minus(&f.subst_raw(&v, &q), &f.subst_raw(&v, &p)))
        }
        _ => {
            let args: Result<Vec<Expr>, String> = a.iter().map(|t| resolve(t, defs, notes)).collect();
            let args = args?;
            if let (Some(d), [t]) = (defs.iter().rev().find(|d| d.param.is_some() && d.name == h), &args[..]) {
                return Ok(d.body.subst_raw(d.param.as_ref().unwrap(), t));
            }
            Ok(Expr::call(h, args))
        }
    }
}
/// The name of an undefined function such as f in f(x).
pub fn opaque(e: &Expr) -> Option<String> {
    let mut out = None;
    e.any(&mut |t| {
        if let Some(h) = t.head_name() {
            if h.chars().count() == 1 {
                out = Some(h.to_string());
            }
        }
        out.is_some()
    });
    out
}
/// The value of a definite integral, with proof where possible.
fn area(f: &Expr, x: &Expr, a: &Expr, b: &Expr, notes: &mut Notes) -> Result<Expr, String> {
    if a == b {
        return Ok(Expr::from(0));
    }
    let constant = |e: &Expr| e.variables().is_empty();
    let polynomial = |e: &Expr| !e.any(&mut |t| t.head_name().is_some_and(|h| !matches!(h, "Plus" | "Times" | "Power")) || t.args_of("Power").is_some_and(|p| p[1].as_i64().is_none_or(|n| n < 0) && p[0].contains(x)));
    let cf = arith::canon(f);
    let finite = !a.contains(&Expr::sym("Infinity")) && !b.contains(&Expr::sym("Infinity"));
    let anti = || integrate::integrate(&cf, x).map(|r| r.0).filter(|g| prove_derivative(g, x, f));
    let ends = |g: &Expr| minus(&g.subst_raw(x, b), &g.subst_raw(x, a));
    let known = |g: &Expr| arith::canon(&ends(g));
    let closed = |g: &Expr| {
        let (raw, v) = (ends(g), simplify::simplify(&known(g)));
        if prove_equal(&raw, &v) { v } else { raw }
    };
    if !constant(a) || !constant(b) || f.variables().iter().any(|v| v != x) {
        if polynomial(f) {
            if let Some(g) = anti().filter(|g| polynomial(g)) {
                return Ok(ends(&g));
            }
        }
        return Err("This integral has letters in it that decide whether it exists, so I can't settle it".into());
    }
    if !finite {
        return match integrate::definite(&cf, x, &arith::canon(a), &arith::canon(b)) {
            integrate::Definite::Value(v, ..) => {
                notes.weak = true;
                Ok(v)
            }
            integrate::Definite::Diverges(_) => Err("This improper integral does not seem to have a finite value, but I can't prove that yet".into()),
            _ => Err("I can't settle this improper integral".into()),
        };
    }
    let (Some(p), Some(q)) = (numeric::real(a), numeric::real(b)) else { return Err("The limits of this integral are not numbers I can place".into()) };
    if let Some(c) = pole(f, x, a, b) {
        notes.blow = Some((f.clone(), c));
        return Ok(Expr::sym("\u{1}blow"));
    }
    let ok = |e: &Expr| integrate::continuous_on(e, x, if p < q { a } else { b }, if p < q { b } else { a });
    if ok(&cf) {
        if let Some(g) = anti().filter(|g| ok(g)) {
            return Ok(closed(&g));
        }
        if let Some(v) = midpoint(&cf, x, a, b) {
            let name = Expr::sym(&format!("\u{1}area{}", notes.env.len()));
            notes.env.push((name.clone(), v));
            return Ok(name);
        }
    }
    // an endpoint where only the antiderivative is continuous, such as 1/sqrt(x) from 0
    if let integrate::Definite::Value(v, ..) = integrate::definite(&cf, x, &arith::canon(a), &arith::canon(b)) {
        notes.weak = true;
        return Ok(v);
    }
    Err("I can't work out this integral, so I can't check its value".into())
}
/// A point of [a, b] where 1/f vanishes and is differentiable: |f| >= c/|x - p| there, so the
/// integral has no finite value.
fn pole(f: &Expr, x: &Expr, a: &Expr, b: &Expr) -> Option<Expr> {
    let h = simplify::together(&arith::canon(&pow(f, Rat::from(-1))));
    if !prove_equal(&times(&h, f), &Expr::from(1)) {
        return None;
    }
    let dh = diff(&h, x)?;
    let (lo, hi) = if sign(&minus(b, a))? > 0 { (a, b) } else { (b, a) };
    zeros(&h, x, 0).unwrap_or_else(|| roots(&h, x)).into_iter().find(|c| {
        let inside = sign(&minus(c, lo)).is_some_and(|s| s >= 0) && sign(&minus(hi, c)).is_some_and(|s| s >= 0);
        let Some(v) = numeric::real(c).and_then(Rat::from_f64) else { return false };
        let e = Rat::frac(1, 1 << 20);
        let near = [(x.clone(), Ball::interval(&(&v - &e), &(&v + &e), 80))];
        inside && sign(&h.subst_raw(x, c)) == Some(0) && numeric::ball(&dh, &near, 80).is_some() && numeric::ball(&h, &near, 80).is_some()
    })
}
/// Midpoint rule with a proved error bound: h f(m) + h^3/24 f''(I) on each strip.
fn midpoint(f: &Expr, x: &Expr, a: &Expr, b: &Expr) -> Option<Ball> {
    let p = 70;
    let (ra, rb) = (rational(a), rational(b));
    let (ra, rb) = (ra?, rb?);
    let d2 = diff(&diff(f, x)?, x)?;
    let n = 128;
    let h = (&rb - &ra) * Rat::frac(1, n);
    let (h1, h3) = (Ball::rat(&h, p), Ball::rat(&(h.pow(3) * Rat::frac(1, 24)), p));
    let mut s = Ball::from_i64(0, p);
    for k in 0..n {
        let l = &ra + &(&h * &Rat::from(k));
        let r = &l + &h;
        let m = (&l + &r) * Rat::frac(1, 2);
        let (l, r) = if l < r { (l, r) } else { (r, l) };
        let fm = numeric::ball(f, &[(x.clone(), Ball::rat(&m, p))], p)?;
        let w = numeric::ball(&d2, &[(x.clone(), Ball::interval(&l, &r, p))], p)?;
        s = s.add(&h1.mul(&fm)).add(&h3.mul(&w));
    }
    Some(s)
}
pub fn has_integral(e: &Expr) -> bool {
    e.any(&mut |t| t.head_name() == Some("Integrate"))
}
/// Text for people: school notation, no internal names.
pub fn pretty(e: &Expr) -> String {
    let e = tidy(e);
    human(&e.to_string())
}
fn tidy(e: &Expr) -> Expr {
    let t = arith::canon(e);
    if heavy(&t) { e.clone() } else { t }
}
