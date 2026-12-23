//! Laplace transforms, F(s) = integral of f(t) e^(-s t) for t from 0 to infinity, their
//! inverses, and linear initial value problems solved with them.
use crate::apart::{apart, split, Piece};
use crate::num::{self, C};
use crate::outcome::Outcome;
use crate::pieces::{self, samples};
use crate::quasi::{factorial, quasi, Cx, Quasi};
use crate::rf::{with_budget, Ctx, RF};
use crate::util::{self, add, call, div, exp, mul, n as int, neg, pow, powi, sqrt, sub, sym};
use quod_expr::{Expr, Node};
use quod_num::{Int, Rat};
use quod_poly::Poly;

/// c in HeavisideTheta[t - c], UnitStep[t - c] or DiracDelta[t - c].
pub(crate) fn step_at(e: &Expr, t: &Expr) -> Option<Expr> {
    let c = neg(&sub(e, t));
    if c.contains(t) { None } else { Some(c) }
}
/// A step or impulse whose argument is a t + b with a number a != 0, as (a, -b/a).
fn slope(e: &Expr, t: &Expr) -> Option<(Rat, Expr)> {
    let b = util::subst(e, t, &int(0));
    let a = util::tidy(&div(&util::expand(&sub(e, &b)), t)).as_rat().filter(|a| !a.is_zero())?;
    let c = util::expand(&div(&neg(&b), &Expr::rat(a.clone())));
    Some((a, c))
}
/// Steps that go down or run at another speed, and scaled impulses, in the standard form.
pub(crate) fn standard(e: &Expr, t: &Expr) -> Expr {
    let Node::Fn(h, a) = e.node() else { return e.clone() };
    if let (Some(f @ ("HeavisideTheta" | "UnitStep" | "DiracDelta")), [x]) = (e.head_name(), &a[..]) {
        if let Some((a, c)) = slope(x, t).filter(|(a, _)| !a.is_one()) {
            let g = call(f, &[&sub(t, &c)]);
            return if f == "DiracDelta" { mul(&Expr::rat(a.abs().recip()), &g) } else if a.is_neg() { sub(&int(1), &g) } else { g };
        }
        return e.clone();
    }
    Expr::apply(h.clone(), a.iter().map(|x| standard(x, t)).collect())
}
fn is_step(e: &Expr) -> bool {
    matches!(e.head_name(), Some("HeavisideTheta" | "UnitStep")) && e.args().len() == 1
}
/// A transform with the abscissas that bound its half-plane of convergence.
struct Image {
    f: Expr,
    /// Assumptions on parameters.
    conds: Vec<Expr>,
    /// Convergence for Re s above each of these.
    above: Vec<Expr>,
}
fn terms(e: &Expr) -> Vec<Expr> {
    let e = util::expand(e);
    e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec())
}
fn factors(e: &Expr) -> Vec<Expr> {
    e.args_of("Times").map_or(vec![e.clone()], |v| v.to_vec())
}
/// Rewrite functions given by cases as steps on t > 0, with assumptions on parameters.
fn steps(e: &Expr, t: &Expr) -> Result<(Expr, Vec<Expr>), String> {
    if !e.any(&mut |x| matches!(x.head_name(), Some("Piecewise" | "Abs" | "Sign" | "UnitBox" | "UnitTriangle" | "Boole" | "If")) && x.contains(t)) {
        return Ok((e.clone(), vec![]));
    }
    let c = pieces::cut(e, t, Some(&int(0)), None)?;
    let step = |x: &Expr| if x.is_int(0) { int(1) } else { call("HeavisideTheta", &[&sub(t, x)]) };
    let v = c.parts.iter().filter(|p| !p.f.is_int(0)).map(|p| {
        let a = step(p.lo.as_ref().unwrap());
        mul(&p.f, &p.hi.as_ref().map_or(a.clone(), |h| sub(&a, &step(h))))
    });
    Ok((util::sum(v.collect()), c.conditions))
}
fn number(e: &Expr) -> Option<f64> {
    num::eval(e, &[]).filter(|c| c.1 == 0.0).map(|c| c.0)
}
/// Transform of a quasi-polynomial; `ctx` has s at index `sv`.
fn image_quasi(ctx: &Ctx, q: &Quasi, s: &Expr, sv: usize) -> Option<Image> {
    let mut r = Cx::int(0);
    let mut other = vec![];
    let (mut above, mut conds): (Vec<Expr>, Vec<Expr>) = (vec![], vec![]);
    for x in q {
        let a = ctx.expr(&x.l.re);
        if !above.contains(&a) {
            above.push(a.clone());
        }
        match factorial(&x.p) {
            Some(p) => {
                // t^p e^(l t) -> p!/(s - l)^(p+1)
                let d = crate::quasi::var(sv).sub(&x.l).powi(-(p + 1))?;
                let k: RF = Rat::from(Int::factorial(p as u64)).into();
                r = r.add(&x.c.mul(&d).mul(&Cx::real(k)));
            }
            None => {
                if !x.l.im.is_zero() || x.p.constant().is_some_and(|p| p <= Rat::from(-1)) {
                    return None;
                }
                let p1 = add(&ctx.expr(&x.p), &int(1));
                if x.p.constant().is_none() {
                    conds.push(call("Greater", &[&ctx.expr(&x.p), &int(-1)]));
                }
                other.push(util::product(vec![crate::quasi::cx_expr(ctx, &x.c), call("Gamma", &[&p1]), pow(&sub(s, &a), &neg(&p1))]));
            }
        }
    }
    other.push(crate::quasi::cx_expr(ctx, &r));
    Some(Image { f: util::sum(other), above, conds })
}
fn image(e: &Expr, t: &Expr, s: &Expr) -> Result<Image, String> {
    let e = &util::tidy(&standard(e, t));
    let mut ctx = Ctx::new(&[s]);
    let mut out: Vec<Expr> = vec![];
    let (mut above, mut conds): (Vec<Expr>, Vec<Expr>) = (vec![], vec![]);
    let mut push = |i: Image| {
        out.push(i.f);
        conds.extend(i.conds);
        i.above.into_iter().for_each(|a| if !above.contains(&a) { above.push(a) });
    };
    let mut plain: Vec<Expr> = vec![];
    let mut over_t: Vec<Expr> = vec![];
    for x in terms(e) {
        let fs = factors(&x);
        // a jump: e^(-c s) L[g(t + c)]
        if let Some(i) = fs.iter().position(is_step) {
            let c = step_at(&fs[i].args()[0], t).ok_or(format!("{} must have the form HeavisideTheta[{t} - c]", fs[i]))?;
            let mut g = fs.clone();
            g.remove(i);
            let g = util::product(g);
            let v = number(&c);
            if v.is_some_and(|v| v <= 0.0) {
                push(image(&g, t, s)?);
                continue;
            }
            let i = image(&util::subst(&g, t, &add(t, &c)), t, s)?;
            let mut conds = i.conds;
            if v.is_none() {
                conds.push(call("GreaterEqual", &[&c, &int(0)]));
            }
            push(Image { f: mul(&exp(&neg(&mul(&c, s))), &i.f), above: i.above, conds });
            continue;
        }
        if let Some(i) = fs.iter().position(|f| f.head_name() == Some("DiracDelta")) {
            let c = step_at(&fs[i].args()[0], t).ok_or("the impulse must have the form DiracDelta[t - c]")?;
            if number(&c).is_some_and(|v| v < 0.0) {
                continue;
            }
            let mut g = fs.clone();
            g.remove(i);
            let v = util::subst(&util::product(g), t, &c);
            let conds = if number(&c).is_none() { vec![call("GreaterEqual", &[&c, &int(0)])] } else { vec![] };
            push(Image { f: mul(&v, &exp(&neg(&mul(&c, s)))), above: vec![], conds });
            continue;
        }
        // derivatives of an unknown function: s^k F - s^(k-1) f(0) - ...
        if let Some((i, k, y)) = fs.iter().enumerate().find_map(|(i, f)| unknown(f, t).map(|(k, y)| (i, k, y))) {
            let c = util::product(fs.iter().enumerate().filter(|x| x.0 != i).map(|x| x.1.clone()).collect());
            if c.contains(t) {
                return Err(format!("no rule transforms {x}"));
            }
            let whole = Expr::call("LaplaceTransform", vec![Expr::apply(y.clone(), vec![t.clone()]), t.clone(), s.clone()]);
            let mut v = vec![mul(&powi(s, k), &whole)];
            for j in 0..k {
                let h = if j == 0 { y.clone() } else { Expr::apply(Expr::call("Derivative", vec![int(j)]), vec![y.clone()]) };
                v.push(neg(&mul(&powi(s, k - 1 - j), &Expr::apply(h, vec![int(0)]))));
            }
            push(Image { f: util::expand(&mul(&c, &util::sum(v))), above: vec![], conds: vec![] });
            continue;
        }
        if let Some(v) = table_forward(&util::product(fs.iter().filter(|f| f.contains(t)).cloned().collect()), t, s) {
            let c = util::product(fs.iter().filter(|f| !f.contains(t)).cloned().collect());
            push(Image { f: mul(&c, &v), above: vec![int(0)], conds: vec![] });
            continue;
        }
        if let Some(i) = fs.iter().position(|f| f.base_exp() == (t.clone(), int(-1))) {
            let mut g = fs.clone();
            g.remove(i);
            over_t.push(util::product(g));
            continue;
        }
        if let Some(i) = fs.iter().position(|f| special(f, t, s).is_some()) {
            // special function times t^m e^(a t)
            let (g, ab) = special(&fs[i], t, s).unwrap();
            let mut rest = fs.clone();
            rest.remove(i);
            let q = quasi(&mut ctx, &util::product(rest), t).ok_or(format!("no rule for the factor in {x}"))?;
            for y in q {
                let p = factorial(&y.p).filter(|p| *p <= 6).ok_or(format!("no rule for {x}"))?;
                if !y.l.im.is_zero() {
                    return Err(format!("no rule for {x}"));
                }
                let mut f = g.clone();
                for _ in 0..p {
                    f = neg(&util::tidy(&erfc_rule(&quod_check::diff(&f, s).ok_or("a derivative rule is missing")?)));
                }
                if f.any(&mut |x| x.head_name() == Some("Derivative")) {
                    return Err(format!("no rule for {x}"));
                }
                let a = ctx.expr(&y.l.re);
                push(Image { f: mul(&crate::quasi::cx_expr(&ctx, &y.c), &util::subst(&f, s, &sub(s, &a))), above: if neg(&ab).is_sym("Infinity") { vec![] } else { vec![add(&ab, &a)] }, conds: vec![] });
            }
            continue;
        }
        plain.push(x);
    }
    if !plain.is_empty() {
        let q = quasi(&mut ctx, &util::sum(plain.clone()), t).ok_or(format!("no rule transforms {}", util::sum(plain)))?;
        push(image_quasi(&ctx, &q, s, 0).ok_or("a power of t grows too fast at 0 for the integral to exist")?);
    }
    if !over_t.is_empty() {
        // L[g/t] = integral of G from s to infinity, for g(0) = 0
        let q = quasi(&mut ctx, &util::sum(over_t.clone()), t).ok_or("no rule for this quotient by t")?;
        let (mut at0, mut f) = (Cx::int(0), vec![]);
        for y in &q {
            if !y.p.is_zero() {
                return Err("no rule for this quotient by t".into());
            }
            at0 = at0.add(&y.c);
            // c e^(l t)/t contributes -c log(s - l); conjugate pairs give logs and arctangents
            let a = sub(s, &ctx.expr(&y.l.re));
            let b = ctx.expr(&y.l.im);
            let (cr, ci) = (ctx.expr(&y.c.re), ctx.expr(&y.c.im));
            if y.l.im.is_zero() {
                f.push(neg(&mul(&cr, &call("Log", &[&a]))));
            } else {
                // -Re[c log(a - i b)] for one of a conjugate pair
                f.push(util::product(vec![Expr::frac(-1, 2), cr, call("Log", &[&add(&powi(&a, 2), &powi(&b, 2))])]));
                f.push(neg(&mul(&ci, &call("ArcTan", &[&div(&b, &a)]))));
            }
            push(Image { f: int(0), above: vec![ctx.expr(&y.l.re)], conds: vec![] });
        }
        if !at0.is_zero() {
            return Err("the integral diverges at t = 0".into());
        }
        push(Image { f: util::sum(f), above: vec![], conds: vec![] });
    }
    Ok(Image { f: util::sum(out), above, conds })
}
/// Erfc'[x] = -2 E^(-x^2)/Sqrt[Pi]
fn erfc_rule(e: &Expr) -> Expr {
    let Node::Fn(h, a) = e.node() else { return e.clone() };
    if let (Node::Fn(_, f), [x]) = (h.node(), &a[..]) {
        if f[..] == [sym("Erfc")] && h.any(&mut |d| d.args_of("Derivative").is_some_and(|v| v[0].is_int(1))) {
            return util::product(vec![int(-2), pow(&sym("Pi"), &Expr::frac(-1, 2)), exp(&neg(&powi(&erfc_rule(x), 2)))]);
        }
    }
    Expr::apply(h.clone(), a.iter().map(erfc_rule).collect())
}
/// f^(k)[t] for an unknown f and k > 0, as (k, f).
fn unknown(e: &Expr, t: &Expr) -> Option<(i64, Expr)> {
    let Node::Fn(h, a) = e.node() else { return None };
    let Node::Fn(d, f) = h.node() else { return None };
    let k = d.args_of("Derivative")?.first()?.as_i64().filter(|k| (1..=12).contains(k))?;
    (a[..] == [t.clone()] && f.len() == 1 && f[0].as_sym().is_some()).then(|| (k, f[0].clone()))
}
/// Transforms known for whole products in t, for Re s > 0 (Erdelyi et al., Tables of
/// Integral Transforms I, chapters 4 and 5). Parameters must be positive numbers.
fn table_forward(x: &Expr, t: &Expr, s: &Expr) -> Option<Expr> {
    let fs = factors(x);
    let root = sqrt(t);
    let pi = sym("Pi");
    let pos = |a: Expr| number(&a).filter(|v| *v > 0.0).map(|_| a);
    let half = Expr::frac(1, 2);
    let (p, rest): (Vec<Expr>, Vec<Expr>) = fs.into_iter().partition(|f| f.base_exp().0 == *t);
    let p = match &p[..] {
        [] => Rat::zero(),
        [p] => p.base_exp().1.as_rat()?,
        _ => return None,
    };
    let [g] = &rest[..] else { return None };
    match (g.head_name()?, g.args()) {
        // e^(-a/t)
        ("Power", [b, k]) if b.is_sym("E") => {
            let a = pos(neg(&mul(k, t)))?;
            let e = exp(&mul(&int(-2), &mul(&sqrt(&a), &sqrt(s))));
            if p == Rat::frac(-1, 2) {
                Some(util::product(vec![sqrt(&pi), pow(s, &Expr::frac(-1, 2)), e]))
            } else if p == Rat::frac(-3, 2) {
                Some(util::product(vec![sqrt(&pi), pow(&a, &Expr::frac(-1, 2)), e]))
            } else {
                None
            }
        }
        // 1/(t + b)
        ("Power", [b, k]) if k.is_int(-1) && p.is_zero() => {
            let (a, c) = slope(b, t)?;
            let b = pos(neg(&c))?;
            Some(util::product(vec![Expr::rat(a.recip()), exp(&mul(&b, s)), call("ExpIntegralE", &[&int(1), &mul(&b, s)])]))
        }
        ("Sin", [u]) if p.is_zero() => {
            let a = pos(div(u, &root))?;
            let e = exp(&neg(&div(&powi(&a, 2), &mul(&int(4), s))));
            Some(util::product(vec![a, half, sqrt(&pi), pow(s, &Expr::frac(-3, 2)), e]))
        }
        ("Cos", [u]) if p == Rat::frac(-1, 2) => {
            let a = pos(div(u, &root))?;
            Some(util::product(vec![sqrt(&pi), pow(s, &Expr::frac(-1, 2)), exp(&neg(&div(&powi(&a, 2), &mul(&int(4), s))))]))
        }
        // one arch repeated
        ("Abs", [u]) if p.is_zero() => {
            let [u] = u.args_of("Sin")? else { return None };
            let a = pos(div(u, t))?;
            Some(util::product(vec![a.clone(), powi(&add(&powi(s, 2), &powi(&a, 2)), -1), call("Coth", &[&div(&mul(&pi, s), &mul(&int(2), &a))])]))
        }
        _ => None,
    }
}
/// Known transforms of special functions: (F(s), abscissa).
fn special(f: &Expr, t: &Expr, s: &Expr) -> Option<(Expr, Expr)> {
    let scale = |x: &Expr| Some(div(x, t)).filter(|a| !a.contains(t) && !a.is_int(0));
    let a = f.args();
    let one = int(1);
    Some(match (f.head_name()?, a) {
        ("BesselJ", [m, x]) if m.as_i64().is_some_and(|m| m >= 0) => {
            let b = scale(x)?;
            let r = sqrt(&add(&powi(s, 2), &powi(&b, 2)));
            let m = m.as_i64()?;
            (div(&powi(&div(&sub(&r, s), &b), m), &r), int(0))
        }
        ("BesselI", [m, x]) if m.is_int(0) => {
            let b = scale(x)?;
            (powi(&sqrt(&sub(&powi(s, 2), &powi(&b, 2))), -1), call("Abs", &[&b]))
        }
        ("Erf", [x]) => {
            if let Some(b) = scale(x) {
                // e^(s^2/(4 b^2)) Erfc[s/(2 b)]/s for b > 0
                number(&b).filter(|b| *b > 0.0)?;
                return Some((util::product(vec![exp(&div(&powi(s, 2), &mul(&int(4), &powi(&b, 2)))), call("Erfc", &[&div(s, &mul(&int(2), &b))]), powi(s, -1)]), int(0)));
            }
            let b = div(x, &sqrt(t));
            if b.contains(t) {
                return None;
            }
            let b2 = powi(&b, 2);
            (util::product(vec![b, powi(s, -1), pow(&add(s, &b2), &Expr::frac(-1, 2))]), int(0))
        }
        ("Log", [x]) => {
            let b = scale(x)?;
            (div(&sub(&sub(&call("Log", &[&b]), &sym("EulerGamma")), &call("Log", &[s])), s), int(0))
        }
        // e^(-a t^2 - b t): complete the square; the integral converges for every s
        ("Power", [b, k]) if b.is_sym("E") => {
            let mut c = Ctx::new(&[t]);
            let k = c.read(k, &[t])?.poly()?.coeffs(0);
            let [k0, k1, k2] = &k[..] else { return None };
            let a = neg(&c.poly_expr(k2));
            number(&a).filter(|a| *a > 0.0)?;
            let u = sub(s, &c.poly_expr(k1));
            let r = sqrt(&a);
            let v = util::product(vec![Expr::frac(1, 2), sqrt(&sym("Pi")), powi(&r, -1), exp(&add(&c.poly_expr(k0), &div(&powi(&u, 2), &mul(&int(4), &a)))), call("Erfc", &[&div(&u, &mul(&int(2), &r))])]);
            (v, neg(&sym("Infinity")))
        }
        ("Sinc", [x]) => {
            let b = scale(x)?;
            (div(&call("ArcTan", &[&div(&b, s)]), &b), int(0))
        }
        ("Floor", [x]) if x == t => (div(&one, &mul(s, &sub(&exp(s), &one))), int(0)),
        _ => return None,
    })
}
/// Largest abscissa when all are numbers, else the full list.
fn half_plane(above: &[Expr], s: &Expr) -> Option<Expr> {
    if above.is_empty() {
        return None;
    }
    // Re Log[a] = Log[Abs[a]], which matters unless a is a positive number
    fn size(e: &Expr) -> Expr {
        match (e.node(), e.args_of("Log")) {
            (_, Some([x])) if number(x).is_none_or(|x| x <= 0.0) => call("Log", &[&call("Abs", &[x])]),
            (Node::Fn(h, a), _) => Expr::apply(h.clone(), a.iter().map(size).collect()),
            _ => e.clone(),
        }
    }
    let above: Vec<Expr> = above.iter().map(size).collect();
    let v: Option<Vec<(f64, &Expr)>> = above.iter().map(|a| number(a).map(|v| (v, a))).collect();
    let bound = match v {
        Some(v) => v.into_iter().max_by(|a, b| a.0.total_cmp(&b.0))?.1.clone(),
        None if above.len() == 1 => above[0].clone(),
        None => Expr::call("Max", above.clone()),
    };
    Some(Expr::call("Greater", vec![call("Re", &[s]), bound]))
}
/// LaplaceTransform[f, t, s].
pub fn laplace(f: &Expr, t: &Expr, s: &Expr) -> Outcome {
    let read = format!("Laplace transform of {f}: the integral of ({f}) E^(-{s}*{t}) for {t} from 0 to Infinity");
    if t.as_sym().is_none() || s.as_sym().is_none() || f.contains(s) || t == s {
        return Outcome::refused("the two variables must be different symbols, and the function may not contain the new one").read(read);
    }
    let r = with_budget(20_000_000, || {
        let f = util::tidy(f);
        let f = util::tidy(&standard(&f, t));
        // |Sin| has a rule of its own
        let (g, c) = if table_forward(&f, t, s).is_some() { (f, vec![]) } else { steps(&f, t)? };
        image(&g, t, s).map(|mut i| {
            i.conds.extend(c);
            (g, i)
        })
    });
    match r {
        None => Outcome::refused("this transform needs more work than the budget allows"),
        Some(Err(e)) => Outcome::refused(e),
        Some(Ok((g, i))) => {
            let v = pretty(&i.f, s);
            let roc = half_plane(&i.above, s);
            let mut o = Outcome::exact(v.clone(), "linearity and the standard rules (powers, shifts, delays) were applied exactly");
            match check_integral(&g, &v, t, s, &i.above) {
                Some(true) => o = o.note("cross-check: integrating numerically gives the same value"),
                Some(false) => return Outcome::refused("internal check failed: numerical integration disagrees with the rule-based result").read(read),
                None => {}
            }
            let o = o.when(i.conds);
            match roc {
                Some(c) => o.when([c]),
                None if v.any(&mut |x| x.head_name() == Some("LaplaceTransform")) => o.note(format!("holds for every {s} where the transform of the unknown function exists, if that function has no jumps")),
                None => o.note(format!("the integral converges for every {s}")),
            }
        }
    }
    .read(read)
}
/// Combine rational parts that share an exponential factor.
fn pretty(f: &Expr, s: &Expr) -> Expr {
    let mut groups: Vec<(Expr, Vec<Expr>)> = vec![];
    for x in terms_keep(f) {
        let (mut e, mut r) = (vec![], vec![]);
        for g in factors(&x) {
            if g.contains(s) && !is_rational(&g, s) { e.push(g) } else { r.push(g) }
        }
        let (e, r) = (util::product(e), util::product(r));
        match groups.iter_mut().find(|g| g.0 == e) {
            Some(g) => g.1.push(r),
            None => groups.push((e, vec![r])),
        }
    }
    util::sum(groups.into_iter().map(|(e, r)| {
        let r = util::sum(r);
        let mut c = Ctx::new(&[s]);
        mul(&c.read(&r, &[s]).map_or(r.clone(), |q| c.expr(&q)), &e)
    }).collect())
}
fn terms_keep(e: &Expr) -> Vec<Expr> {
    e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec())
}
fn is_rational(e: &Expr, s: &Expr) -> bool {
    Ctx::new(&[s]).read(e, &[s]).is_some()
}
fn jumps(f: &Expr, t: &Expr, env: &[(Expr, C)]) -> Vec<f64> {
    let mut v = vec![];
    f.any(&mut |x| {
        if is_step(x) {
            if let Some(c) = step_at(&x.args()[0], t).and_then(|c| num::eval(&c, env)) {
                v.push(c.0);
            }
        }
        false
    });
    v
}
fn check_integral(f: &Expr, v: &Expr, t: &Expr, s: &Expr, above: &[Expr]) -> Option<bool> {
    if f.any(&mut |x| matches!(x.head_name(), Some("DiracDelta" | "Floor" | "Abs"))) {
        return None;
    }
    let env = samples(f, &[t]);
    if f.variables().len() > 6 {
        return None;
    }
    let a = above.iter().map(|a| num::eval(a, &env).map(|c| c.0)).collect::<Option<Vec<_>>>()?.into_iter().fold(0.0, f64::max);
    let s0 = a + 1.7;
    let mut e2 = env.clone();
    e2.push((s.clone(), C::re(s0)));
    let want = num::eval(v, &e2)?;
    let mut cuts = jumps(f, t, &env);
    cuts.retain(|c| *c > 0.0 && *c < 26.0);
    cuts.push(0.0);
    // oscillation: keep panels short
    (1..=27).for_each(|i| cuts.push(i as f64));
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    let g = |x: f64| {
        let mut e = env.clone();
        e.push((t.clone(), C::re(x)));
        Some(num::eval(f, &e)?.scale((-s0 * x).exp()))
    };
    let mut got = C::re(0.0);
    for w in cuts.windows(2) {
        got = got + num::integral(&g, w[0], w[1])?;
    }
    Some(num::close(got, want, 1e-6))
}

// ----- inverse -----

/// P(t) C + Q(t) S with C = cos(w t), S = sin(w t)/w, w^2 fixed (hyperbolic if w^2 < 0).
#[derive(Clone)]
struct Wave {
    p: Vec<RF>,
    q: Vec<RF>,
}
fn pad(a: &[RF], b: &[RF], f: impl Fn(&RF, &RF) -> RF) -> Vec<RF> {
    let z = RF::from(0);
    (0..a.len().max(b.len())).map(|i| f(a.get(i).unwrap_or(&z), b.get(i).unwrap_or(&z))).collect()
}
impl Wave {
    fn lin(&self, a: &RF, o: &Wave, b: &RF) -> Wave {
        let f = |x: &RF, y: &RF| x.mul(a).add(&y.mul(b));
        Wave { p: pad(&self.p, &o.p, f), q: pad(&self.q, &o.q, f) }
    }
    fn t(&self) -> Wave {
        let s = |v: &[RF]| [RF::from(0)].into_iter().chain(v.iter().cloned()).collect();
        Wave { p: s(&self.p), q: s(&self.q) }
    }
    /// d/dt with C' = -w2 S, S' = C
    fn d(&self, w2: &RF) -> Wave {
        let dp = |v: &[RF]| -> Vec<RF> { v.iter().enumerate().skip(1).map(|(i, c)| c.mul(&RF::from(i as i64))).collect() };
        Wave { p: pad(&dp(&self.p), &self.q, |a, b| a.add(b)), q: pad(&dp(&self.q), &self.p, |a, b| a.sub(&b.mul(w2))) }
    }
}
/// Inverse transform of one partial fraction.
fn inverse_piece(ctx: &Ctx, p: &Piece, sv: usize, t: &Expr) -> Option<Expr> {
    let m = p.power as i64;
    if let Some((a, c)) = p.linear(sv) {
        let k: RF = Rat::from(Int::factorial(m as u64 - 1)).recip().into();
        return Some(util::product(vec![ctx.expr(&c.mul(&k)), powi(t, m - 1), exp(&neg(&mul(&ctx.expr(&a), t)))]));
    }
    if p.q.degree(sv) != 2 {
        if m > 1 {
            return None;
        }
        // sum over the roots of q
        let x = Expr::call("Slot", vec![int(1)]);
        let dq = p.q.derivative(sv);
        let mut c = ctx.clone();
        c.vars[sv] = x.clone();
        let num = p.num.iter().enumerate().fold(RF::from(0), |s, (i, r)| s.add(&r.mul(&Poly::var_pow(sv, i as u32).into())));
        let f = |b: Expr| Expr::call("Function", vec![b]);
        let body = util::product(vec![c.expr(&num), powi(&c.poly_expr(&dq), -1), exp(&mul(&x, t))]);
        return Some(Expr::call("RootSum", vec![f(c.poly_expr(&p.q)), f(body)]));
    }
    // q = l ((s - u)^2 + w)
    let c = p.q.coeffs(sv);
    let l: RF = c[2].clone().into();
    let half: RF = Rat::frac(1, 2).into();
    let u = RF::from(c[1].clone()).div(&l)?.mul(&half).neg();
    let w = RF::from(c[0].clone()).div(&l)?.sub(&u.mul(&u));
    let lm = l.powi(m)?;
    // numerator n1 (s - u) + n0
    let n1 = p.num.get(1).cloned().unwrap_or(RF::from(0));
    let n0 = p.num[0].add(&n1.mul(&u));
    let one = RF::from(1);
    // f_m = inverse of 1/(s^2 + w)^m, by t-multiplication and differentiation
    let mut f = Wave { p: vec![], q: vec![one.clone()] };
    let mut g = Wave { p: vec![one.clone()], q: vec![] }; // inverse of s/(s^2+w)^m
    for j in 2..=m {
        let k: RF = Rat::frac(1, 2 * (j - 1)).into();
        g = f.t().lin(&k, &f, &RF::from(0));
        let d = f.lin(&one, &f.d(&w).t(), &one);
        let wi = w.inv()?;
        f = f.lin(&wi, &d, &k.mul(&wi).neg());
    }
    let r = f.lin(&n0.div(&lm)?, &g, &n1.div(&lm)?);
    // square roots inside w can make it a plain number
    let ctx = &mut ctx.clone();
    let shown = ctx.expr(&w);
    let w = ctx.read(&shown, &[]).unwrap_or(w);
    let negative = match w.constant() {
        Some(c) => c.is_neg(),
        None if ctx.expr(&w).variables().is_empty() => num::eval(&ctx.expr(&w), &[]).is_some_and(|c| c.0 < 0.0),
        None => w.n.lead().is_some_and(|x| x.1.is_neg()),
    };
    let om = crate::sums::root_of(&util::tidy(&util::expand(&ctx.expr(&if negative { w.neg() } else { w.clone() })))).0;
    let ot = mul(&om, t);
    let (cs, sn) = if negative { ("Cosh", "Sinh") } else { ("Cos", "Sin") };
    let poly = |v: &[RF]| util::sum(v.iter().enumerate().map(|(i, c)| mul(&ctx.expr(c), &powi(t, i as i64))).collect());
    let e = exp(&mul(&ctx.expr(&u), t));
    let a = mul(&poly(&r.p), &call(cs, &[&ot]));
    let b = mul(&div(&poly(&r.q), &om), &call(sn, &[&ot]));
    Some(util::sum(vec![mul(&e, &a), mul(&e, &b)]))
}
/// (delay c, rational part) with F = sum e^(-c s) R_c(s); the rest goes to the table.
fn split_delays(f: &Expr, s: &Expr, ctx: &mut Ctx) -> Option<(Vec<(Expr, RF)>, Vec<Expr>)> {
    let mut out: Vec<(Expr, RF)> = vec![];
    let mut rest = vec![];
    let whole = ctx.read(f, &[s]);
    if let Some(r) = whole {
        return Some((vec![(int(0), r)], vec![]));
    }
    let f = expand_exps(f, s);
    for x in terms_keep(&f) {
        let (mut c, mut r, mut ok) = (int(0), RF::from(1), true);
        for g in factors(&x) {
            if let Some([b, k]) = g.args_of("Power") {
                if b.is_sym("E") && k.contains(s) {
                    let k = util::expand(k);
                    let v = neg(&div(&k, s));
                    let v = util::expand(&v);
                    if !v.contains(s) {
                        c = add(&c, &v);
                        continue;
                    }
                }
            }
            match ctx.read(&g, &[s]) {
                Some(q) => r = r.mul(&q),
                None => ok = false,
            }
        }
        if !ok {
            rest.push(x);
            continue;
        }
        match out.iter_mut().find(|y| y.0 == c) {
            Some(y) => y.1 = y.1.add(&r),
            None => out.push((c, r)),
        }
    }
    Some((out, rest))
}
/// Multiply out only products that involve exponentials in s.
fn expand_exps(f: &Expr, s: &Expr) -> Expr {
    let has = |x: &Expr| x.any(&mut |y| y.args_of("Power").is_some_and(|p| p[0].is_sym("E") && p[1].contains(s)));
    let mut out = vec![];
    for x in terms_keep(f) {
        let (e, r): (Vec<Expr>, Vec<Expr>) = factors(&x).into_iter().partition(has);
        let r = util::product(r);
        terms(&util::product(e)).iter().for_each(|t| out.push(mul(&r, t)));
    }
    util::sum(out)
}
fn inverse_rational(r: &RF, ctx: &Ctx, sv: usize, t: &Expr) -> Option<Expr> {
    let (quo, ps) = apart(r, sv)?;
    let ctx = &mut ctx.clone();
    let ps: Vec<Piece> = ps.into_iter().flat_map(|p| split(ctx, p, sv)).collect();
    let mut v = vec![];
    for (i, c) in quo.iter().enumerate().filter(|x| !x.1.is_zero()) {
        let d = Expr::sym("DiracDelta");
        let h = if i == 0 { d } else { Expr::apply(Expr::call("Derivative", vec![int(i as i64)]), vec![d]) };
        v.push(mul(&ctx.expr(c), &Expr::apply(h, vec![t.clone()])));
    }
    for p in &ps {
        v.push(inverse_piece(ctx, p, sv, t)?);
    }
    Some(util::sum(v))
}
/// Inverse transforms outside the rational functions; valid for t > 0.
fn table(x: &Expr, s: &Expr, t: &Expr, conds: &mut Vec<Expr>) -> Option<Expr> {
    let (c, g): (Vec<Expr>, Vec<Expr>) = factors(x).into_iter().partition(|f| !f.contains(s));
    let c = util::product(c);
    let shift = |b: &Expr| -> Option<Expr> { Some(neg(&sub(b, s))).filter(|a| !a.contains(s)) };
    let pi = sym("Pi");
    // e^(-a Sqrt[s]) s^m
    let root = |f: &Expr| f.args_of("Power").filter(|p| p[0].is_sym("E")).map(|p| neg(&div(&p[1], &sqrt(s)))).filter(|a| !a.contains(s) && number(a).is_none_or(|v| v > 0.0));
    if let Some(i) = g.iter().position(|f| root(f).is_some()) {
        let a = root(&g[i])?;
        if number(&a).is_none() {
            conds.push(call("Greater", &[&a, &int(0)]));
        }
        let rest = util::product(g.iter().enumerate().filter(|x| x.0 != i).map(|x| x.1.clone()).collect());
        let e = exp(&neg(&div(&powi(&a, 2), &mul(&int(4), t))));
        let v = if rest.is_int(1) {
            util::product(vec![a, Expr::frac(1, 2), pow(&pi, &Expr::frac(-1, 2)), pow(t, &Expr::frac(-3, 2)), e])
        } else if rest == powi(s, -1) {
            call("Erfc", &[&div(&a, &mul(&int(2), &sqrt(t)))])
        } else if rest == pow(s, &Expr::frac(-1, 2)) {
            util::product(vec![pow(&mul(&pi, t), &Expr::frac(-1, 2)), e])
        } else {
            return None;
        };
        return Some(mul(&c, &v));
    }
    // 1/(s Sqrt[s + a])
    if let [x, y] = &g[..] {
        for (x, y) in [(x, y), (y, x)] {
            if let (true, Some([b, k])) = (*x == powi(s, -1), y.args_of("Power")) {
                let a = Some(sub(b, s)).filter(|a| !a.contains(s) && k.as_rat() == Some(Rat::frac(-1, 2)) && number(a).is_none_or(|a| a > 0.0))?;
                if number(&a).is_none() {
                    conds.push(call("Greater", &[&a, &int(0)]));
                }
                return Some(util::product(vec![c, call("Erf", &[&sqrt(&mul(&a, t))]), pow(&a, &Expr::frac(-1, 2))]));
            }
        }
    }
    let [g] = &g[..] else { return None };
    let v = match (g.head_name()?, g.args()) {
        ("Power", [b, k]) if !k.contains(s) => {
            let nu = neg(k);
            if let Some(a) = shift(b) {
                // (s - a)^-nu, nu > 0
                match number(&nu) {
                    Some(v) if v <= 0.0 => return None,
                    Some(_) => {}
                    None => conds.push(call("Greater", &[&nu, &int(0)])),
                }
                return Some(mul(&c, &util::product(vec![pow(t, &sub(&nu, &int(1))), powi(&call("Gamma", &[&nu]), -1), exp(&mul(&a, t))])));
            }
            if nu.as_rat() == Some(Rat::frac(1, 2)) {
                let a2 = Some(sub(b, &powi(s, 2))).filter(|a| !a.contains(s))?;
                let (w, negative) = crate::sums::root_of(&a2);
                return Some(mul(&c, &call(if negative { "BesselI" } else { "BesselJ" }, &[&int(0), &mul(&w, t)])));
            }
            return None;
        }
        ("ArcTan", [y]) => {
            let a = Some(mul(y, s)).filter(|a| !a.contains(s))?;
            div(&call("Sin", &[&mul(&a, t)]), t)
        }
        ("Log", [y]) => {
            // log of a quotient of monic polynomials of equal degree: -L[t f] = F'
            let mut ctx = Ctx::new(&[s]);
            let r = ctx.read(y, &[s])?;
            if r.n.degree(0) != r.d.degree(0) || r.n.lc(0) != r.d.lc(0) {
                return None;
            }
            let f = inverse_rational(&r.derivative(0).div(&r)?, &ctx, 0, t)?;
            util::expand(&neg(&div(&f, t)))
        }
        _ => return None,
    };
    Some(mul(&c, &v))
}
/// InverseLaplaceTransform[F, s, t], as a function on t > 0.
pub fn inverse_laplace(f: &Expr, s: &Expr, t: &Expr) -> Outcome {
    let read = format!("the function of {t} > 0 whose Laplace transform is {f}");
    if t.as_sym().is_none() || s.as_sym().is_none() || f.contains(t) || t == s {
        return Outcome::refused("the two variables must be different symbols, and the function may not contain the new one").read(read);
    }
    let r = with_budget(20_000_000, || inverse(&util::tidy(f), s, t));
    match r {
        None => Outcome::refused("this transform needs more work than the budget allows"),
        Some(Err(e)) => Outcome::refused(e),
        Some(Ok(o)) => o,
    }
    .read(read)
}
fn delayed(f: &Expr, c: &Expr, t: &Expr) -> Expr {
    if c.is_int(0) {
        return f.clone();
    }
    let u = sub(t, c);
    let g = util::subst(f, t, &u);
    mul(&call("HeavisideTheta", &[&u]), &g)
}
fn inverse(f: &Expr, s: &Expr, t: &Expr) -> Result<Outcome, String> {
    let mut ctx = Ctx::new(&[s]);
    let (rat, rest) = split_delays(f, s, &mut ctx).ok_or("this function of s is not supported")?;
    let mut out = vec![];
    let mut exact = true;
    for (c, r) in &rat {
        if number(c).is_some_and(|c| c < 0.0) {
            return Err("a factor that grows like E^(c s) with c > 0 is not the transform of any function on t > 0".into());
        }
        let g = inverse_rational(r, &ctx, 0, t).ok_or("the denominator has a repeated factor of degree above 2 or a very high power, which has no short closed form here")?;
        // round trip
        match round_trip(&g, r, &ctx, t) {
            Some(e) => exact &= e,
            None => return Err("internal check failed: transforming the result forward does not give back the input".into()),
        }
        out.push(delayed(&g, c, t));
    }
    let table_used = !rest.is_empty();
    let mut conds = vec![];
    for x in &rest {
        // allow a delay in front of a table entry
        let mut c = int(0);
        let g = util::product(factors(x).into_iter().filter(|g| {
            if let Some([b, k]) = g.args_of("Power") {
                if b.is_sym("E") {
                    let v = neg(&div(k, s));
                    if !v.contains(s) {
                        c = add(&c, &v);
                        return false;
                    }
                }
            }
            true
        }).collect());
        if number(&c).is_some_and(|c| c < 0.0) {
            return Err("a factor that grows like E^(c s) with c > 0 is not the transform of any function on t > 0".into());
        }
        let v = table(&g, s, t, &mut conds).ok_or(format!("no rule inverts {x}"))?;
        out.push(delayed(&v, &c, t));
    }
    let v = util::sum(out);
    let mut o = if table_used {
        match check_integral(&v, f, t, s, &[int(1)]) {
            Some(true) => Outcome::exact(v, "a known transform pair was used").note("cross-check: integrating numerically gives back the input"),
            Some(false) => return Err("internal check failed: numerical integration disagrees with the table".into()),
            None => Outcome::exact(v, "a known transform pair was used"),
        }
    } else if exact {
        Outcome::exact(v, "partial fractions were inverted one by one, and transforming the result forward gives back the input exactly")
    } else {
        Outcome::exact(v, "partial fractions were inverted one by one by exact rules").note("cross-check: the forward transform agrees with the input numerically")
    };
    for (c, _) in rat.iter().filter(|x| number(&x.0).is_none()) {
        o.conditions.push(call("GreaterEqual", &[c, &int(0)]));
    }
    // an impulse at 0 is part of the answer there
    let impulse = o.value.as_ref().is_some_and(|v| {
        v.any(&mut |x| matches!(x.node(), Node::Fn(h, a) if a[..] == [t.clone()] && (h.is_sym("DiracDelta") || h.args() == [sym("DiracDelta")])))
    });
    o.conditions.extend(conds);
    Ok(o.when([call(if impulse { "GreaterEqual" } else { "Greater" }, &[t, &int(0)])]))
}
/// Transform g forward and compare with r: Some(true) if equal by algebra, Some(false) if
/// only confirmed numerically, None on disagreement.
fn round_trip(g: &Expr, r: &RF, ctx: &Ctx, t: &Expr) -> Option<bool> {
    let s = ctx.vars[0].clone();
    let want = ctx.expr(r);
    let (clean, impulses) = strip_deltas(g, t);
    if !g.any(&mut |x| x.head_name() == Some("RootSum")) {
        let back = add(&image(&clean, t, &s).ok()?.f, &impulses(&s));
        let mut c2 = ctx.clone();
        if c2.read(&back, &[&s]).is_some_and(|v| v == *r) || quod_check::prove_equal(&back, &want) {
            return Some(true);
        }
        let mut env = samples(&want, &[&s]);
        return [2.9, 4.3].iter().all(|x| {
            env.push((s.clone(), C::re(*x)));
            let ok = num::eval(&back, &env).zip(num::eval(&want, &env)).is_some_and(|(a, b)| num::close(a, b, 1e-9));
            env.pop();
            ok
        }).then_some(false);
    }
    let rest = sub(&want, &impulses(&s));
    let p: Vec<f64> = r.d.coeffs(0).iter().map(|c| num::eval(&ctx.poly_expr(c), &samples(&want, &[&s])).map(|c| c.0)).collect::<Option<_>>()?;
    let top = num::roots(&p).iter().fold(0.0, |a, z| z.0.max(a));
    check_integral(&clean, &rest, t, &s, &[Expr::real(top)]).filter(|x| *x).map(|_| false)
}
/// Separate impulses at 0 from the rest; the closure gives their transform.
fn strip_deltas(g: &Expr, t: &Expr) -> (Expr, impl Fn(&Expr) -> Expr) {
    let (mut a, mut b) = (vec![], vec![]);
    for x in terms_keep(g) {
        let hit = factors(&x).iter().find_map(|f| match f.node() {
            Node::Fn(h, v) if v[..] == [t.clone()] => {
                if h.is_sym("DiracDelta") { Some((f.clone(), 0)) } else if h.args() == [sym("DiracDelta")] {
                    match h.node() {
                        Node::Fn(d, _) => d.args_of("Derivative").and_then(|v| v[0].as_i64()).map(|k| (f.clone(), k)),
                        _ => None,
                    }
                } else { None }
            }
            _ => None,
        });
        match hit {
            Some((f, k)) => b.push((div(&x, &f), k)),
            None => a.push(x),
        }
    }
    (util::sum(a), move |s: &Expr| util::sum(b.iter().map(|(c, k)| mul(c, &powi(s, *k))).collect()))
}

// ----- initial value problems -----

/// Order of a derivative call: y[x] is 0, Derivative[k][y][x] is k. Returns (k, x).
pub(crate) fn derivative_of(e: &Expr, y: &Expr) -> Option<(usize, Expr)> {
    let Node::Fn(h, a) = e.node() else { return None };
    let [x] = &a[..] else { return None };
    if h == y {
        return Some((0, x.clone()));
    }
    match h.node() {
        Node::Fn(d, f) if f[..] == [y.clone()] => Some((d.args_of("Derivative")?[0].as_i64()? as usize, x.clone())),
        _ => None,
    }
}
/// A linear equation sum_i c_i(t) y^(i)(t) = g(t), and starting data.
pub(crate) struct LinearOde {
    pub coef: Vec<Expr>,
    pub g: Expr,
    /// (order of derivative, point, value)
    pub data: Vec<(usize, Expr, Expr)>,
}
pub(crate) fn read_ode(eqs: &Expr, y: &Expr, t: &Expr) -> Result<LinearOde, String> {
    let list = match eqs.args_of("List").or(eqs.args_of("And")) {
        Some(v) => v.to_vec(),
        None => vec![eqs.clone()],
    };
    let (mut data, mut main) = (vec![], None);
    for q in list {
        let Some([l, r]) = q.args_of("Equal") else { return Err(format!("{q} is not an equation; write it with ==")) };
        match derivative_of(l, y).filter(|d| !d.1.contains(t)) {
            Some((k, x)) => data.push((k, x, util::tidy(r))),
            None if main.is_none() => main = Some(sub(l, r)),
            None => return Err("there is more than one differential equation; systems are not supported here".into()),
        }
    }
    let e = util::expand(&util::tidy(&main.ok_or("there is no differential equation in the input")?));
    let has = |x: &Expr| x.any(&mut |z| derivative_of(z, y).is_some());
    let (mut coef, mut g) = (vec![], vec![]);
    for x in terms_keep(&e) {
        if !has(&x) {
            g.push(neg(&x));
            continue;
        }
        let (u, c): (Vec<Expr>, Vec<Expr>) = factors(&x).into_iter().partition(has);
        let (k, at) = match &u[..] {
            [u] => derivative_of(u, y).ok_or("this equation is not linear in the unknown function")?,
            _ => return Err("this equation is not linear in the unknown function".into()),
        };
        if &at != t || k > 12 {
            return Err(format!("{} is not the unknown function at {t}", u[0]));
        }
        while coef.len() <= k {
            coef.push(int(0));
        }
        coef[k] = add(&coef[k], &util::product(c));
    }
    if coef.is_empty() || coef.last().unwrap().is_int(0) {
        return Err("the unknown function cancels out of the equation".into());
    }
    Ok(LinearOde { coef, g: util::sum(g), data })
}
/// Solve a linear equation with constant coefficients and data at t = 0 by Laplace
/// transform. Missing starting values stay as y[0], y'[0], ...
pub fn laplace_solve(eqs: &Expr, y: &Expr, t: &Expr) -> Outcome {
    let y = match y.node() {
        Node::Fn(h, _) => h.clone(),
        _ => y.clone(),
    };
    let read = format!("solve {eqs} for {y}[{t}] on {t} >= 0 by Laplace transform");
    let r = with_budget(40_000_000, || solve_ivp(eqs, &y, t));
    match r {
        None => Outcome::refused("this equation needs more work than the budget allows"),
        Some(Err(e)) => Outcome::refused(e),
        Some(Ok(o)) => o,
    }
    .read(read)
}
fn solve_ivp(eqs: &Expr, y: &Expr, t: &Expr) -> Result<Outcome, String> {
    let ode = read_ode(eqs, y, t)?;
    if ode.coef.iter().any(|c| c.contains(t)) {
        return Err("the coefficients must be constant for this method".into());
    }
    let ord = ode.coef.len() - 1;
    if ord == 0 {
        return Err("this is not a differential equation".into());
    }
    let mut start: Vec<Option<Expr>> = vec![None; ord];
    for (k, x, v) in &ode.data {
        if !x.is_int(0) {
            return Err("starting values must be given at 0 for this method".into());
        }
        if *k >= ord {
            return Err("a starting value of too high an order was given".into());
        }
        if let Some(w) = start[*k].as_ref().filter(|w| *w != v) {
            if !quod_check::prove_equal(w, v) {
                return Err(format!("two different starting values are given for the same quantity: {w} and {v}"));
            }
        }
        start[*k] = Some(v.clone());
    }
    let hold = |k: usize| sym(&format!("{y}${k}"));
    let free = |k: usize| {
        let h = if k == 0 { y.clone() } else { Expr::apply(Expr::call("Derivative", vec![int(k as i64)]), vec![y.clone()]) };
        Expr::apply(h, vec![int(0)])
    };
    let start: Vec<Expr> = start.into_iter().enumerate().map(|(k, v)| v.unwrap_or_else(|| hold(k))).collect();
    let s = sym("s$");
    let (g, assume) = steps(&ode.g, t)?;
    let (gs, forced) = if g.is_int(0) { (int(0), vec![]) } else { image(&g, t, &s).map(|i| (i.f, i.conds))? };
    let mut ctx = Ctx::new(&[&s]);
    let coef: Vec<RF> = ode.coef.iter().map(|c| ctx.read(c, &[&s])).collect::<Option<_>>().ok_or("a coefficient is not supported")?;
    let init: Vec<RF> = start.iter().map(|c| ctx.read(c, &[&s])).collect::<Option<_>>().ok_or("a starting value is not supported")?;
    let sv = RF::var(0);
    let p = coef.iter().enumerate().fold(RF::from(0), |a, (i, c)| a.add(&c.mul(&sv.powi(i as i64).unwrap())));
    // L[y^(i)] = s^i Y - s^(i-1) y(0) - ... - y^(i-1)(0)
    let q = coef.iter().enumerate().fold(RF::from(0), |a, (i, c)| {
        (0..i).fold(a, |a, k| a.add(&c.mul(&init[k]).mul(&sv.powi((i - 1 - k) as i64).unwrap())))
    });
    let (mut parts, rest) = split_delays(&gs, &s, &mut ctx).ok_or("the forcing term is not supported")?;
    if !rest.is_empty() {
        return Err("the transform of the forcing term is not rational, so partial fractions do not apply".into());
    }
    match parts.iter_mut().find(|x| x.0.is_int(0)) {
        Some(x) => x.1 = x.1.add(&q),
        None => parts.insert(0, (int(0), q)),
    }
    let mut out = vec![];
    let mut image_y = vec![];
    for (c, r) in &parts {
        let yr = r.div(&p).ok_or("the equation is degenerate")?;
        image_y.push(mul(&exp(&neg(&mul(c, &s))), &ctx.expr(&yr)));
        if yr.is_zero() {
            continue;
        }
        let f = inverse_rational(&yr, &ctx, 0, t).ok_or("the transform of the solution has a repeated factor of degree above 2 or a very high power, which has no short closed form here")?;
        out.push(delayed(&f, c, t));
    }
    let sol = util::sum(out);
    let shown = util::subst(&util::sum(image_y), &s, &sym("s"));
    // Independent check: each piece solves the equation with its own part of the forcing.
    let symbolic = !sol.any(&mut |x| matches!(x.head_name(), Some("RootSum" | "DiracDelta")));
    let g = util::tidy(&standard(&g, t));
    let delta = g.any(&mut |x| x.head_name() == Some("DiracDelta"));
    let at_zero = g.any(&mut |x| x.head_name() == Some("DiracDelta") && x.args() == [t.clone()]);
    let residual = |f: &Expr, g: &Expr| -> bool {
        let mut d = f.clone();
        let mut acc = vec![neg(g)];
        for (i, c) in ode.coef.iter().enumerate() {
            if i > 0 {
                match quod_check::diff(&d, t) {
                    Some(e) => d = e,
                    None => return false,
                }
            }
            acc.push(Expr::call("Times", vec![c.clone(), d.clone()]));
        }
        quod_check::prove_zero(&Expr::call("Plus", acc))
    };
    let plain = parts.len() == 1 && parts[0].0.is_int(0) && !delta;
    let proved = symbolic && plain && residual(&sol, &g) && {
        let mut d = sol.clone();
        start.iter().enumerate().all(|(i, v)| {
            if i > 0 {
                d = quod_check::diff(&d, t).unwrap_or(sym("Indeterminate"));
            }
            quod_check::prove_equal(&d.subst_raw(t, &int(0)), v)
        })
    };
    let why = if proved {
        "the independent checker substituted the solution into the equation and the starting values, and both hold exactly"
    } else {
        "the transformed equation was solved exactly and inverted by partial fractions; a function on t >= 0 is determined by its Laplace transform"
    };
    let mut o = Outcome::exact(sol, why).when([call(if at_zero { "Greater" } else { "GreaterEqual" }, &[t, &int(0)])]).note(format!("transform of the solution: {}", (0..ord).fold(shown, |e, k| e.subst_raw(&hold(k), &free(k)))));
    if delta {
        o = o.note("starting values are those just before t = 0, the usual convention when an impulse acts at 0");
    }
    for (c, _) in parts.iter().filter(|x| number(&x.0).is_none()) {
        o.conditions.push(call("GreaterEqual", &[c, &int(0)]));
    }
    // unknown starting values were held as plain symbols
    let named = |e: &Expr| (0..ord).fold(e.clone(), |e, k| e.subst_raw(&hold(k), &free(k)));
    o.value = o.value.map(|v| named(&v));
    o.conditions.extend(assume);
    for c in forced {
        if !o.conditions.contains(&c) {
            o.conditions.push(c);
        }
    }
    Ok(o)
}
