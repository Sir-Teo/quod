//! Functions given by cases (Abs, Sign, steps, boxes, Piecewise) cut into intervals on
//! which they are smooth.
use crate::num::{self, C};
use crate::util::{self, call, div, n as int, neg, sub};
use crate::rf::Ctx;
use quod_expr::{Expr, Node};
use quod_poly::factor;

/// The function equals `f` for lo < t < hi; None is an infinite end.
#[derive(Clone, Debug)]
pub struct Segment {
    pub lo: Option<Expr>,
    pub hi: Option<Expr>,
    pub f: Expr,
}
pub struct Cut {
    pub parts: Vec<Segment>,
    /// Assumptions on parameters that fix the order of the cuts.
    pub conditions: Vec<Expr>,
}
/// Positive test values for parameters.
pub fn samples(e: &Expr, skip: &[&Expr]) -> Vec<(Expr, C)> {
    let vals = [0.73, 1.31, 0.41, 1.93, 0.89, 0.57];
    e.variables().into_iter().filter(|v| !skip.contains(&v)).zip(vals).map(|(v, x)| (v, C::re(x))).collect()
}
const JUMPY: [&str; 9] = ["HeavisideTheta", "UnitStep", "Sign", "Abs", "UnitBox", "UnitTriangle", "Piecewise", "Boole", "If"];
pub fn jumpy(e: &Expr, t: &Expr) -> bool {
    e.any(&mut |x| x.head_name().is_some_and(|h| JUMPY.contains(&h)) && x.contains(t))
}
/// Zero of a t + b, with a.
fn zero(e: &Expr, t: &Expr) -> Option<(Expr, Expr)> {
    let b = util::subst(e, t, &int(0));
    let a = util::expand(&sub(e, &b));
    let a = util::tidy(&div(&a, t));
    if a.contains(t) || a.is_int(0) {
        return None;
    }
    Some((neg(&div(&b, &a)), a))
}
/// Real zeros of a linear function, a polynomial with solvable factors, or (on a bounded
/// interval) a sine or cosine; each with a quantity whose sign was assumed.
fn zeros(e: &Expr, t: &Expr, range: Option<(f64, f64)>) -> Option<Vec<(Expr, Expr)>> {
    if let Some(z) = zero(e, t) {
        return Some(vec![z]);
    }
    let (_, u) = util::coeff(e);
    if let (Some(f @ ("Sin" | "Cos")), [x], Some((lo, hi))) = (u.head_name(), u.args(), range) {
        let (p, a) = zero(x, t)?;
        let (p0, a0) = (num::eval(&p, &[])?.0, num::eval(&a, &[])?.0);
        let step = div(&util::sym("Pi"), &a);
        let h = if f == "Cos" { 0.5 } else { 0.0 };
        // zeros at p + (k + h) Pi/a
        let at = |x: f64| (x - p0) * a0 / std::f64::consts::PI - h;
        let (k0, k1) = (at(lo).min(at(hi)).floor(), at(lo).max(at(hi)).ceil());
        if k1 - k0 > 60.0 {
            return None;
        }
        return Some((k0 as i64..=k1 as i64).map(|k| (util::add(&p, &util::mul(&step, &if h > 0.0 { Expr::frac(2 * k + 1, 2) } else { int(k) })), int(1))).collect());
    }
    let mut ctx = Ctx::new(&[t]);
    let r = ctx.read(e, &[t])?;
    if r.nvars() > 1 {
        return None;
    }
    let mut out = vec![];
    for (q, _) in factor(&r.n).1.into_iter().chain(factor(&r.d).1).filter(|q| q.0.has_var(0)) {
        let c: Vec<Expr> = q.coeffs(0).iter().map(|c| ctx.poly_expr(c)).collect();
        match &c[..] {
            [b, a] => out.push(neg(&div(b, a))),
            [c, b, a] => {
                let d = util::tidy(&sub(&util::powi(b, 2), &util::product(vec![int(4), a.clone(), c.clone()])));
                if d.as_rat()?.is_neg() {
                    continue;
                }
                let two = util::mul(&int(2), a);
                out.push(div(&sub(&neg(b), &util::sqrt(&d)), &two));
                out.push(div(&sub(&util::sqrt(&d), b), &two));
            }
            _ => return None,
        }
    }
    Some(out.into_iter().map(|p| (p, int(1))).collect())
}
/// The places where e can change sign, with every Abs opened up both ways.
fn open(e: &Expr, t: &Expr, out: &mut Vec<Expr>) {
    let mut hit = None;
    e.any(&mut |x| {
        if hit.is_none() && x.args_of("Abs").is_some_and(|a| a[0].contains(t) && !a[0].any(&mut |y| y.args_of("Abs").is_some())) {
            hit = Some(x.clone());
        }
        hit.is_some()
    });
    let Some(a) = hit.filter(|_| out.len() < 64) else { return out.push(e.clone()) };
    let x = a.args()[0].clone();
    out.push(x.clone());
    open(&util::tidy(&e.subst_raw(&a, &x)), t, out);
    open(&util::tidy(&e.subst_raw(&a, &neg(&x))), t, out);
}
fn bounds(c: &Expr, t: &Expr, out: &mut Vec<Expr>) -> Result<(), String> {
    if !c.contains(t) {
        return Ok(());
    }
    match c.head_name() {
        Some("And" | "Or" | "Not") => c.args().iter().try_for_each(|x| bounds(x, t, out)),
        Some("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Inequality" | "Equal" | "Unequal") => {
            let v: Vec<&Expr> = c.args().iter().filter(|x| !x.as_sym().is_some_and(|s| matches!(s.name(), "Less" | "LessEqual" | "Greater" | "GreaterEqual"))).collect();
            for w in v.windows(2) {
                open(&sub(w[0], w[1]), t, out);
            }
            Ok(())
        }
        _ => Err(format!("the condition {c} could not be read")),
    }
}
fn switches(e: &Expr, t: &Expr, out: &mut Vec<Expr>) -> Result<(), String> {
    if !e.contains(t) {
        return Ok(());
    }
    let a = e.args();
    match (e.head_name(), a) {
        (Some("HeavisideTheta" | "UnitStep" | "Sign" | "Abs"), [x]) => open(x, t, out),
        (Some("UnitBox"), [x]) => out.extend([util::add(x, &Expr::frac(1, 2)), sub(x, &Expr::frac(1, 2))]),
        (Some("UnitTriangle"), [x]) => out.extend([util::add(x, &int(1)), x.clone(), sub(x, &int(1))]),
        (Some("Piecewise"), [p, ..]) => {
            for q in p.args() {
                let [_, c] = q.args() else { return Err("Piecewise needs a list of {value, condition} pairs".into()) };
                bounds(c, t, out)?;
            }
        }
        (Some("Boole"), [c]) | (Some("If"), [c, ..]) => bounds(c, t, out)?,
        _ => {}
    }
    a.iter().filter(|x| !matches!(x.head_name(), Some("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Inequality" | "Equal" | "Unequal" | "And" | "Or" | "Not"))).try_for_each(|x| switches(x, t, out))
}
/// The smooth formula valid near the sample point.
fn freeze(e: &Expr, env: &[(Expr, C)], t: &Expr) -> Option<Expr> {
    if !e.contains(t) {
        return Some(e.clone());
    }
    let v = |x: &Expr| num::eval(x, env).map(|c| c.0);
    let a = e.args();
    Some(match (e.head_name(), a) {
        (Some("HeavisideTheta" | "UnitStep"), [x]) => int((v(x)? > 0.0) as i64),
        (Some("Sign"), [x]) => int(if v(x)? > 0.0 { 1 } else { -1 }),
        (Some("Abs"), [x]) => {
            let y = freeze(x, env, t)?;
            if v(x)? > 0.0 { y } else { neg(&y) }
        }
        (Some("UnitBox"), [x]) => int((v(x)?.abs() < 0.5) as i64),
        (Some("UnitTriangle"), [x]) => match v(x)? {
            y if y.abs() >= 1.0 => int(0),
            y if y > 0.0 => sub(&int(1), x),
            _ => util::add(&int(1), x),
        },
        (Some("Boole"), [c]) => int(num::truth(c, env)? as i64),
        (Some("If"), [c, x, y]) => freeze(if num::truth(c, env)? { x } else { y }, env, t)?,
        (Some("Piecewise"), _) => {
            for q in a[0].args() {
                if q.args()[1].is_sym("True") || num::truth(&q.args()[1], env)? {
                    return freeze(&q.args()[0], env, t);
                }
            }
            a.get(1).map_or(Some(int(0)), |d| freeze(d, env, t))?
        }
        _ => match e.node() {
            Node::Fn(h, _) => Expr::apply(h.clone(), a.iter().map(|x| freeze(x, env, t)).collect::<Option<_>>()?),
            _ => e.clone(),
        },
    })
}
/// Cut the part of the line between lo and hi.
pub fn cut(f: &Expr, t: &Expr, lo: Option<&Expr>, hi: Option<&Expr>) -> Result<Cut, String> {
    let whole = Expr::list([Some(f), lo, hi].into_iter().flatten().cloned().collect());
    let env = samples(&whole, &[t]);
    let val = |x: &Expr| num::eval(x, &env).filter(|c| c.1 == 0.0).map(|c| c.0).ok_or(format!("the size of {x} could not be determined"));
    let mut sw = vec![];
    switches(f, t, &mut sw)?;
    let mut conditions: Vec<Expr> = vec![];
    let mut push = |c: Expr| if !conditions.contains(&c) { conditions.push(c) };
    let mut pts: Vec<(f64, Expr)> = vec![];
    let (l, h) = (lo.map(val).transpose()?, hi.map(val).transpose()?);
    if l.zip(h).is_some_and(|(l, h)| l >= h) {
        return Err("the interval is empty".into());
    }
    for e in [lo, hi].into_iter().flatten() {
        pts.push((val(e)?, e.clone()));
    }
    for s in sw {
        let s = util::tidy(&s);
        if !s.contains(t) {
            continue;
        }
        for (p, a) in zeros(&s, t, l.zip(h)).ok_or(format!("the points where {s} changes sign could not be found"))? {
            if !a.variables().is_empty() {
                push(call(if val(&a)? > 0.0 { "Greater" } else { "Less" }, &[&a, &int(0)]));
            }
            let v = val(&p)?;
            if l.is_none_or(|l| v > l) && h.is_none_or(|h| v < h) {
                pts.push((v, p));
            }
        }
    }
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
    pts.dedup_by(|a, b| a.0 == b.0);
    for w in pts.windows(2) {
        let gap = sub(&w[1].1, &w[0].1);
        if !gap.variables().is_empty() {
            // the common factor 2 of 2 a > 0 is dropped
            push(call("Greater", &[&util::coeff(&gap).1, &int(0)]));
        }
    }
    if pts.len() > 60 {
        return Err("this function has too many pieces".into());
    }
    let mut parts = vec![];
    let mut ends: Vec<Option<(f64, Expr)>> = vec![];
    if lo.is_none() {
        ends.push(None);
    }
    ends.extend(pts.into_iter().map(Some));
    if hi.is_none() {
        ends.push(None);
    }
    for w in ends.windows(2) {
        let x = match (&w[0], &w[1]) {
            (Some(a), Some(b)) => a.0 + (b.0 - a.0) * 0.517,
            (Some(a), None) => a.0 + 1.03,
            (None, Some(b)) => b.0 - 1.03,
            _ => 0.37,
        };
        let mut e2 = env.clone();
        e2.push((t.clone(), C::re(x)));
        let g = freeze(f, &e2, t).ok_or("the pieces of this function could not be read")?;
        parts.push(Segment { lo: w[0].clone().map(|p| p.1), hi: w[1].clone().map(|p| p.1), f: util::tidy(&g) });
    }
    Ok(Cut { parts, conditions })
}
