//! Derivatives, integrals and definitions inside a line of working.
use crate::decide::{between, roots, singular, sort_unique, zeros};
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
    /// An improper integral proved to grow without bound.
    pub endless: Option<Expr>,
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
            // (u v)' after u(x) = ..., v(x) = ...
            let mut named = defs.to_vec();
            named.extend(defs.iter().filter(|d| d.param.is_some() && !defs.iter().any(|e| e.param.is_none() && e.name == d.name)).map(|d| Def { param: None, ..d.clone() }));
            let defs = &named[..];
            let own = f.as_sym().and_then(|s| defs.iter().rev().find(|d| d.name == s.name() && d.param.is_some()));
            let g = resolve(own.map_or(f, |d| &d.body), defs, notes)?;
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
            let v = own.and_then(|d| d.param.clone()).filter(|_| v.is_sym("Main")).unwrap_or_else(|| pick(v, &g));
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
            // the rules leave t^3/t behind, which would have no value at t = 0
            diff(&g, &v).map(|d| arith::canon(&d)).ok_or_else(|| format!("I don't have a rule for the derivative of {}", pretty(&g)))
        }
        ("At", [g, v, c]) => {
            let (g, c) = (resolve(g, defs, notes)?, resolve(c, defs, notes)?);
            let v = if v.is_sym("Main") { notes.deriv.as_ref().map_or(v.clone(), |d| d.1.clone()) } else { v.clone() };
            Ok(g.subst_raw(&v, &c))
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
            if endless(&p) != 0 || endless(&q) != 0 {
                let at = |c: &Expr| match endless(c) {
                    0 => Some(f.subst_raw(&v, c)),
                    s => match limit(&f, &v, s > 0)? {
                        Lim::Fin(l) => Some(l),
                        _ => None,
                    },
                };
                return match (at(&q), at(&p)) {
                    (Some(q), Some(p)) => Ok(minus(&q, &p)),
                    _ => Err("I can't settle what this approaches at infinity".into()),
                };
            }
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
            if h.chars().count() == 1 || h.starts_with("Inver") {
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
        let (raw, v) = (angles(&ends(g)), angles(&simplify::simplify(&known(g))));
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
        match half_lines(f, x, a, b, &anti) {
            Some(Some(v)) => return Ok(simplify::simplify(&arith::canon(&v))),
            Some(None) => {
                notes.endless = Some(f.clone());
                return Ok(Expr::sym("\u{1}endless"));
            }
            None => {}
        }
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
    // f continuous between the limits and F continuous up to them: by definition the improper
    // integral is F(b) - F(a), as for 1/sqrt(x) from 0
    let (lo, hi) = if p < q { (a, b) } else { (b, a) };
    if inside_steady(f, x, lo, Some(hi)) {
        if let Some(g) = anti().filter(|g| steady(g, x, lo, hi) == Some(true)) {
            return Ok(closed(&g));
        }
    }
    if let integrate::Definite::Value(v, ..) = integrate::definite(&cf, x, &arith::canon(a), &arith::canon(b)) {
        notes.weak = true;
        return Ok(v);
    }
    Err("I can't work out this integral, so I can't check its value".into())
}
/// arcsin and arccos at 0, ±1/2 and ±1.
fn angles(e: &Expr) -> Expr {
    if e.is_atom() {
        return e.clone();
    }
    let a: Vec<Expr> = e.args().iter().map(angles).collect();
    let turn = |n: i64, d: i64| times(&Expr::frac(n, d), &Expr::sym("Pi"));
    if let (Some(h @ ("ArcSin" | "ArcCos")), Some(r)) = (e.head_name(), a.first().and_then(rational)) {
        if let Some(k) = (&r * &Rat::from(2)).to_i64().filter(|k| k.abs() <= 2) {
            let sixths = [-3, -1, 0, 1, 3][(k + 2) as usize];
            return if h == "ArcSin" { turn(sixths, 6) } else { turn(3 - sixths, 6) };
        }
    }
    e.head_name().map_or(e.clone(), |h| Expr::call(h, a))
}
/// +1 for ∞, -1 for -∞, 0 for a number.
fn endless(e: &Expr) -> i32 {
    let inf = Expr::sym("Infinity");
    if *e == inf { 1 } else if arith::canon(e) == arith::canon(&neg(&inf)) { -1 } else { 0 }
}
/// Is every point where `f` could stop being continuous outside the open range?
fn inside_steady(f: &Expr, x: &Expr, lo: &Expr, hi: Option<&Expr>) -> bool {
    let mut pts = vec![];
    let mid = match hi {
        Some(h) => between(lo, h),
        None => Some(Expr::call("Plus", vec![lo.clone(), Expr::from(1)])),
    };
    singular(f, x, &mut pts).is_some()
        && pts.iter().all(|p| sign(&minus(p, lo)).is_some_and(|s| s < 0 || s == 0 && hi.is_some()) || hi.is_some_and(|h| sign(&minus(p, h)).is_some_and(|s| s >= 0)))
        && mid.is_some_and(|m| defined(&f.subst_raw(x, &m)) == Some(true))
}
/// Which signs does a function that is continuous on [lo, hi] take there: (-, 0, +)?
fn signs_on(e: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> Option<[bool; 3]> {
    let mut pts = vec![lo.clone(), hi.clone()];
    for z in zeros(e, x, 0)? {
        if sign(&minus(&z, lo))? > 0 && sign(&minus(hi, &z))? > 0 {
            pts.push(z);
        }
    }
    let mut pts = sort_unique(pts)?;
    for k in (1..pts.len()).rev() {
        let m = between(&pts[k - 1], &pts[k])?;
        pts.push(m);
    }
    let mut out = [false; 3];
    for p in pts {
        out[(sign(&e.subst_raw(x, &p))? + 1) as usize] = true;
    }
    Some(out)
}
/// Is `e` defined and continuous on the closed range [lo, hi]? Some(true) is a proof.
fn steady(e: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> Option<bool> {
    if !e.contains(x) {
        return defined(e);
    }
    let a = e.args();
    for t in a {
        if steady(t, x, lo, hi)? != true {
            return Some(false);
        }
    }
    let takes = |u: &Expr| signs_on(u, x, lo, hi);
    match (e.head_name(), a) {
        (None | Some("Plus" | "Times" | "Abs" | "Exp" | "Sin" | "Cos" | "ArcTan" | "Sinh" | "Cosh" | "Tanh"), _) => Some(true),
        (Some("Power"), [b, n]) => match rational(n) {
            Some(r) if r.is_int() && !r.is_neg() => Some(true),
            Some(r) => {
                let [minus, zero, _] = takes(b)?;
                Some(!(minus && !r.is_int()) && !(zero && r.is_neg()))
            }
            None => Some(!b.contains(x) && sign(b)? > 0),
        },
        (Some("Sqrt"), [u]) => Some(!takes(u)?[0]),
        (Some("Log"), [u]) => takes(u).map(|[m, z, _]| !m && !z),
        (Some("ArcSin" | "ArcCos"), [u]) => Some(!takes(&minus(&Expr::from(1), &times(u, u)))?[0]),
        _ => None,
    }
}
#[derive(Clone, Debug, PartialEq)]
enum Lim {
    Fin(Expr),
    Up,
    Down,
}
/// Limit for x -> ∞ (or -∞) by the usual rules; None when a rule does not decide.
fn limit(e: &Expr, x: &Expr, up: bool) -> Option<Lim> {
    if !up {
        return limit(&arith::canon(&e.subst_raw(x, &neg(x))), x, true);
    }
    if !e.contains(x) {
        return Some(Lim::Fin(e.clone()));
    }
    if e == x {
        return Some(Lim::Up);
    }
    // rational functions: put x = 1/t and look at t = 0
    let whole = |e: &Expr| !e.any(&mut |t| t.contains(x) && !t.is_atom() && !matches!(t.head_name(), Some("Plus" | "Times")) && !t.args_of("Power").is_some_and(|p| p[1].as_i64().is_some()));
    if whole(e) {
        let h = simplify::together(&arith::canon(&e.subst_raw(x, &pow(x, Rat::from(-1)))));
        let (n, d) = simplify::numden(&h);
        if prove_equal(&times(&h, &d), &n) {
            let zero = Expr::from(0);
            let (n0, d0) = (n.subst_raw(x, &zero), d.subst_raw(x, &zero));
            if sign(&d0).is_some_and(|s| s != 0) && defined(&n0) == Some(true) {
                return Some(Lim::Fin(arith::canon(&times(&n0, &pow(&d0, Rat::from(-1))))));
            }
        }
    }
    // grows no faster than a power of x
    fn tame(e: &Expr, x: &Expr) -> bool {
        !e.contains(x) || e == x || match (e.head_name(), e.args()) {
            (Some("Plus" | "Times"), a) => a.iter().all(|t| tame(t, x)),
            (Some("Power"), [b, n]) => n.as_rat().is_some_and(|r| b == x || !r.is_neg() && r.is_int() && tame(b, x)),
            (Some("Sin" | "Cos"), [u]) => tame(u, x),
            _ => false,
        }
    }
    let a = e.args();
    let turn = |l: Lim| match l {
        Lim::Up => Lim::Down,
        Lim::Down => Lim::Up,
        Lim::Fin(v) => Lim::Fin(neg(&v)),
    };
    match (e.head_name()?, a) {
        ("Plus", _) => a.iter().map(|t| limit(t, x, true)).try_fold(Lim::Fin(Expr::from(0)), |s, l| Some(match (s, l?) {
            (Lim::Fin(p), Lim::Fin(q)) => Lim::Fin(Expr::call("Plus", vec![p, q])),
            (Lim::Up, Lim::Down) | (Lim::Down, Lim::Up) => return None,
            (Lim::Fin(_), l) | (l, _) => l,
        })),
        ("Times", _) => {
            let dies = |t: &Expr| t.args_of("Power").is_some_and(|p| p[0].is_sym("E")) && limit(t, x, true).is_some_and(|l| matches!(l, Lim::Fin(v) if v.is_int(0)));
            if let Some(k) = a.iter().position(dies) {
                let slow = a[k].args()[1].any(&mut |t| t.contains(x) && !t.is_atom() && !matches!(t.head_name(), Some("Plus" | "Times")) && !t.args_of("Power").is_some_and(|p| p[1].as_i64().is_some_and(|n| n > 0)));
                if !slow && a.iter().enumerate().all(|(j, t)| j == k || tame(t, x)) {
                    return Some(Lim::Fin(Expr::from(0)));
                }
            }
            a.iter().map(|t| limit(t, x, true)).try_fold(Lim::Fin(Expr::from(1)), |s, l| Some(match (s, l?) {
                (Lim::Fin(p), Lim::Fin(q)) => Lim::Fin(times(&p, &q)),
                (Lim::Fin(p), l) | (l, Lim::Fin(p)) => match sign(&p)? {
                    0 => return None,
                    1 => l,
                    _ => turn(l),
                },
                (p, q) => if p == q { Lim::Up } else { Lim::Down },
            }))
        }
        ("Power", [b, n]) => {
            if let Some(r) = n.as_rat() {
                return match limit(b, x, true)? {
                    Lim::Up => Some(if r.is_neg() { Lim::Fin(Expr::from(0)) } else { Lim::Up }),
                    Lim::Down if r.is_int() && r.is_neg() => Some(Lim::Fin(Expr::from(0))),
                    Lim::Down if r.is_int() => Some(if r.num().is_even() { Lim::Up } else { Lim::Down }),
                    Lim::Fin(v) if sign(&v)? > 0 => Some(Lim::Fin(pow(&v, r))),
                    _ => None,
                };
            }
            if b.contains(x) || sign(&minus(b, &Expr::from(1)))? <= 0 {
                return None;
            }
            Some(match limit(n, x, true)? {
                Lim::Up => Lim::Up,
                Lim::Down => Lim::Fin(Expr::from(0)),
                Lim::Fin(v) => Lim::Fin(call("Power", &[b, &v])),
            })
        }
        ("Log", [u]) => match limit(u, x, true)? {
            Lim::Up => Some(Lim::Up),
            Lim::Fin(v) if sign(&v)? > 0 => Some(Lim::Fin(call("Log", &[&v]))),
            _ => None,
        },
        ("Abs", [u]) => Some(match limit(u, x, true)? {
            Lim::Fin(v) => Lim::Fin(call("Abs", &[&v])),
            _ => Lim::Up,
        }),
        ("ArcTan", [u]) => {
            let q = times(&Expr::frac(1, 2), &Expr::sym("Pi"));
            Some(Lim::Fin(match limit(u, x, true)? {
                Lim::Up => q,
                Lim::Down => neg(&q),
                Lim::Fin(v) => call("ArcTan", &[&v]),
            }))
        }
        _ => None,
    }
}
/// An integral over a half line or the whole line. `Some(None)`: proved to have no finite value.
fn half_lines(f: &Expr, x: &Expr, a: &Expr, b: &Expr, anti: &dyn Fn() -> Option<Expr>) -> Option<Option<Expr>> {
    let (p, q) = (endless(a), endless(b));
    if p > 0 || q < 0 {
        return None;
    }
    let g = anti()?;
    let ok = |lo: &Expr, up: bool| {
        let flip = |e: &Expr| if up { e.clone() } else { e.subst_raw(x, &neg(x)) };
        let lo = if up { lo.clone() } else { neg(lo) };
        inside_steady(&flip(f), x, &lo, None) && inside_steady(&flip(&g), x, &lo, None)
    };
    let start = if p == 0 { a.clone() } else if q == 0 { b.clone() } else { Expr::from(0) };
    let at = g.subst_raw(x, &start);
    let mut total = Expr::from(0);
    for (used, up) in [(q > 0, true), (p < 0, false)] {
        if !used {
            continue;
        }
        if !ok(&start, up) {
            return None;
        }
        match limit(&g, x, up)? {
            Lim::Fin(l) => total = Expr::call("Plus", vec![total, if up { minus(&l, &at) } else { minus(&at, &l) }]),
            _ => return Some(None),
        }
    }
    Some(Some(total))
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
