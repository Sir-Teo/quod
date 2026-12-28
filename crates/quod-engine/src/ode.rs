//! Differential equations: first-order linear, linear with constant coefficients, separable.
use crate::arith::*;
use crate::diff::{self, d, Step};
use crate::discrete::{leibniz, Mat};
use crate::integrate::integrate;
use crate::simplify::*;
use crate::{numeric, solve};
use quod_expr::{Expr, Node};

#[derive(Default)]
pub struct Ode {
    /// Every branch found, general ones (with constants C[1], C[2], ...) before single ones.
    /// Empty only together with `complete`: then no function satisfies the equation.
    pub solutions: Vec<Expr>,
    pub steps: Vec<Step>,
    /// By the theory of this kind of equation, every real solution is listed.
    pub complete: bool,
    /// C[2] is any integer, not a constant of integration.
    pub integer: bool,
    /// The equation has singular points in x, where different constants may be joined.
    pub singular: bool,
    /// What the formulas assume, such as v != w away from resonance.
    pub conditions: Vec<Expr>,
    pub notes: Vec<String>,
}
fn constant(k: i64) -> Expr {
    Expr::call("C", vec![i(k)])
}
fn equal(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Equal", vec![a.clone(), b.clone()])
}
fn push(v: &mut Vec<Expr>, c: Expr) {
    if !v.contains(&c) {
        v.push(c);
    }
}
fn terms(e: &Expr, h: &str) -> Vec<Expr> {
    e.args_of(h).map_or(vec![e.clone()], |v| v.to_vec())
}
/// Placeholder for the constant of integration while solving for y.
fn hidden() -> Expr {
    s("\u{1}k")
}

/// General solution of one equation for y(x).
/// `Log[-u]` for every `Log[u]` in which `below` says that u is negative. Of a linear equation with real coefficients both give
/// solutions, because `Log[u]` comes in linearly and the difference is a multiple of i. `Log[Sin[x] - 1]` is never real.
fn turned(t: &Expr, x: &Expr, below: &dyn Fn(&Expr) -> bool) -> Expr {
    let mut us: Vec<Expr> = vec![];
    t.any(&mut |t| {
        us.extend(t.args_of("Log").filter(|u| u.len() == 1 && u[0].contains(x) && !us.contains(&u[0]) && below(&u[0])).map(|u| u[0].clone()));
        false
    });
    let z = s("\u{1}log");
    us.iter().fold(t.clone(), |t, u| {
        let g = t.subst_raw(&Expr::call("Log", vec![u.clone()]), &z);
        let minus = Expr::call("Log", vec![crate::simplify::expand(&canon(&Expr::call("Times", vec![i(-1), u.clone()])))]);
        if is_zero(&d(&d(&g, &z), &z)) { subst(&g, &z, &minus) } else { t }
    })
}
pub fn dsolve(eq: &Expr, y: &Expr, x: &Expr) -> Option<Ode> {
    let e = canon(&solve::residual(eq));
    let yx = Expr::apply(y.clone(), vec![x.clone()]);
    let dy = |n: i64| if n == 0 { yx.clone() } else { Expr::apply(Expr::apply(Expr::call("Derivative", vec![i(n)]), vec![y.clone()]), vec![x.clone()]) };
    let order = (1..=6).rev().find(|&n| e.contains(&dy(n)))?;
    // Replace y, y', ... by plain symbols and read off the linear coefficients.
    let ys: Vec<Expr> = (0..=order).map(|n| s(&format!("\u{1}y{n}"))).collect();
    let mut g = e.clone();
    for n in (0..=order).rev() {
        g = g.subst_raw(&dy(n), &ys[n as usize]);
    }
    let g = canon(&g);
    if g.contains(y) {
        return None;
    }
    let mut a = vec![];
    for v in &ys {
        let c = simplify(&d(&g, v));
        if ys.iter().any(|t| c.contains(t)) {
            return if order == 1 { separable(&g, &ys, y, x, eq) } else { None };
        }
        a.push(c);
    }
    let mut out = linear(&g, &ys, a, x, &yx)?;
    out.solutions.iter_mut().for_each(|t| *t = turned(t, x, &|u| crate::funcs::bounds(u).is_some_and(|b| b.hi <= 0.0)));
    // The formula breaks down where a denominator without x vanishes (resonance, equal roots).
    let mut bad = vec![];
    out.solutions[0].any(&mut |t| {
        if let Some([b, n]) = t.args_of("Power") {
            if n.as_rat().is_some_and(|r| r.is_neg()) && !b.contains(x) && !b.contains(&constant(1)) {
                bad.push(b.clone());
            }
        }
        false
    });
    bad.iter().flat_map(solve::nonzero_conditions).for_each(|c| push(&mut out.conditions, c));
    if !out.conditions.is_empty() {
        out.notes.push("Where a condition fails, the equation has a solution of a different form.".into());
    }
    out.singular_note(x);
    Some(out)
}
impl Ode {
    fn singular_note(&mut self, x: &Expr) {
        if self.singular {
            self.notes.push(format!("The equation breaks down at some values of {x}; the constants may differ on either side of them."));
        }
    }
}
fn linear(g: &Expr, ys: &[Expr], a: Vec<Expr>, x: &Expr, yx: &Expr) -> Option<Ode> {
    let order = ys.len() - 1;
    let rest = ys.iter().fold(g.clone(), |g, v| subst(&g, v, &i(0)));
    let lead = a[order].clone();
    let rhs = simplify(&neg(&div(&rest, &lead)));
    let mut out = Ode { complete: true, ..Ode::default() };
    if !lead.contains(x) {
        out.conditions = solve::nonzero_conditions(&lead);
    }
    let a: Vec<Expr> = a.iter().map(|c| simplify(&div(c, &lead))).collect();
    out.singular = a.iter().chain([&rhs]).any(|c| !solve::nonzero_conditions(&numden(c).1).is_empty() && numden(c).1.contains(x));
    if order == 1 {
        let (ip, _) = integrate(&a[0], x)?;
        let mu = simplify(&exp(&ip));
        out.steps.push(Step::new("Integrating factor μ = e^∫p dx", s("mu"), mu.clone(), vec![]));
        let (r, st) = if rhs.is_int(0) {
            (i(0), None)
        } else {
            let (r, st) = integrate(&simplify(&mul(&mu, &rhs)), x)?;
            (r, Some(st))
        };
        out.steps.extend(st);
        let sol = expand(&div(&add(&r, &constant(1)), &mu));
        out.steps.push(Step::new("Divide by μ and add the constant", yx.clone(), sol.clone(), vec![]));
        out.solutions = vec![sol];
        return Some(out);
    }
    if a.iter().any(|t| t.contains(x)) {
        return None;
    }
    // Characteristic equation
    let r = s("r");
    let ch = from_coeffs(&a, &r);
    let (cv, fr) = ratform(&ch)?;
    let v = cv.kernels.iter().position(|t| *t == r)?;
    let mut basis: Vec<Expr> = vec![];
    let mut roots = vec![];
    let mut values: Vec<Expr> = vec![];
    for (p, k) in quod_poly::factor(&fr.0).1 {
        if !p.has_var(v) {
            continue;
        }
        // Complex roots p ± i w with a symbolic w give real sines and cosines too.
        let pairs: Vec<(Expr, Expr)> = match wave(&p.coeffs(v).iter().map(|c| cv.expr(c)).collect::<Vec<_>>()) {
            Some(t) => vec![t],
            None => {
                let rs = solve::solve(&cv.expr(&p), &r)?;
                if rs.approx {
                    return None;
                }
                let mut v = vec![];
                for z in rs.roots {
                    let t = if z.contains(&s("I")) { numeric::complex_parts(&z)? } else { (z, i(0)) };
                    if numeric::sign_real(&t.1).unwrap_or(1) >= 0 {
                        v.push(t);
                    }
                }
                v
            }
        };
        for (re, im) in pairs {
            let ends: Vec<Expr> = if im.is_int(0) { vec![re.clone()] } else { [1, -1].iter().map(|k| add(&re, &times(vec![i(*k), s("I"), im.clone()]))).collect() };
            for z in ends {
                // Independent solutions need different roots.
                values.iter().flat_map(|w| solve::nonzero_conditions(&squared(&sub(w, &z)))).for_each(|c| push(&mut out.conditions, c));
                roots.push(equal(&r, &z));
                values.push(z);
            }
            for j in 0..k as i64 {
                let en = mul(&powi(x, j), &exp(&mul(&re, x)));
                if im.is_int(0) {
                    basis.push(en);
                } else {
                    basis.push(mul(&en, &f("Cos", &mul(&im, x))));
                    basis.push(mul(&en, &f("Sin", &mul(&im, x))));
                }
            }
        }
    }
    if basis.len() != order {
        return None;
    }
    out.steps.push(Step::new("Solve the characteristic equation", equal(&ch, &i(0)), Expr::list(roots), vec![]));
    let mut sol = plus(basis.iter().enumerate().map(|(k, b)| mul(&constant(k as i64 + 1), b)).collect());
    out.steps.push(Step::new("Each root gives one independent solution", yx.clone(), sol.clone(), vec![]));
    if !rhs.is_int(0) {
        // Variation of parameters
        let n = basis.len();
        let w: Mat = (0..n).map(|k| basis.iter().map(|b| (0..k).fold(b.clone(), |t, _| d(&t, x))).collect()).collect();
        let wd = simplify(&leibniz(&w));
        let mut part = vec![];
        for (j, b) in basis.iter().enumerate() {
            let mut m = w.clone();
            for (k, row) in m.iter_mut().enumerate() {
                row[j] = if k == n - 1 { rhs.clone() } else { i(0) };
            }
            let g = simplify(&div(&leibniz(&m), &wd));
            let g = trig_reduce(&g);
            part.push(mul(b, &if g.is_int(0) { i(0) } else { integrate(&g, x)?.0 }));
        }
        let p = simplify(&expand(&plus(part)));
        // Terms that repeat the homogeneous solution are absorbed by its constants.
        let p = plus(terms(&expand(&p), "Plus").into_iter().filter(|t| !basis.contains(&split_coef(t).1)).collect());
        out.steps.push(Step::new("Particular solution by variation of parameters", s("yp"), p.clone(), vec![]));
        sol = add(&sol, &p);
    }
    out.solutions = vec![sol];
    Some(out)
}
/// (p, w) for a quadratic whose roots are p ± i w, when -discriminant is a visible square.
fn wave(c: &[Expr]) -> Option<(Expr, Expr)> {
    let [c0, b, a] = c else { return None };
    let g = factor(&sub(&times(vec![i(4), a.clone(), c0.clone()]), &powi(b, 2)));
    if g.variables().is_empty() {
        return None;
    }
    let mut w = vec![];
    for t in terms(&g, "Times") {
        let (b, n) = t.base_exp();
        w.push(match (t.as_rat(), n.as_i64()) {
            (Some(r), _) if !r.is_neg() => sqrt(&t),
            (None, Some(n)) if n % 2 == 0 => powi(&b, n / 2),
            _ => return None,
        });
    }
    let k = powi(&mul(&i(2), a), -1);
    Some((together(&neg(&mul(b, &k))), together(&mul(&times(w), &k))))
}
/// A difference of conjugate roots is a square root; its square has a readable zero set.
fn squared(e: &Expr) -> Expr {
    let g = simplify(e);
    let odd = g.any(&mut |t| t.is_sym("I") || t.args_of("Power").is_some_and(|a| a[1].as_rat().is_some_and(|r| !r.is_int())));
    if odd { expand(&powi(&g, 2)) } else { g }
}

/// First-order equations y' = f(x) g(y), possibly several of them at once as in y'^2 = y.
fn separable(g: &Expr, ys: &[Expr], y: &Expr, x: &Expr, eq: &Expr) -> Option<Ode> {
    let yx = Expr::apply(y.clone(), vec![x.clone()]);
    let slopes = solve::solve(g, &ys[1]).filter(|r| !r.approx && !r.everywhere)?;
    let mut out = Ode { complete: slopes.complete || slopes.all_real, ..Ode::default() };
    let satisfied = |y1: &Expr| {
        let r = ode_residual(eq, y, x, y1);
        quod_check::prove_zero(&r) || is_zero(&simplify(&r))
    };
    // C[1] from solve is an integer; it becomes C[2] next to the constant of integration.
    let family = |t: &Expr| (0..2).all(|n| satisfied(&subst(t, &constant(1), &i(n)))).then(|| t.subst_raw(&constant(1), &constant(2)));
    let mut single: Vec<Expr> = vec![];
    // Dividing by a factor of y' or of g(y) hides the solutions that make it zero.
    let mut hidden_zero = |e: &Expr, out: &mut Ode| match solve::solve(e, &ys[0]) {
        Some(r) if r.everywhere => {}
        Some(r) => {
            out.complete &= r.complete || r.all_real;
            for t in r.roots {
                if t.contains(&s("I")) {
                    continue;
                }
                let u = if t.contains(&constant(1)) { family(&t) } else { satisfied(&t).then(|| t.clone()) };
                match u {
                    Some(t) => push(&mut single, t),
                    // Not a solution, or only not proven to be one?
                    None => out.complete &= !numeric::real(&ode_residual(eq, y, x, &subst(&t, &constant(1), &i(0)))).is_some_and(|v| v.abs() < 1e-9),
                }
            }
        }
        None => out.complete = false,
    };
    for c in &slopes.conditions {
        if c.contains(&ys[0]) {
            hidden_zero(&sub(&c.args()[0], &c.args()[1]), &mut out);
        } else if c.contains(x) {
            out.singular = true;
        } else {
            push(&mut out.conditions, c.clone());
        }
    }
    let mut general: Vec<(Expr, Vec<Expr>)> = vec![];
    let mut rough = false;
    for slope in slopes.roots {
        if slope.contains(&s("I")) {
            continue;
        }
        let (mut gy, mut fx) = (vec![], vec![]);
        for t in terms(&factor(&slope), "Times") {
            // e^(x + y) = e^x e^y
            let parts = match t.args_of("Power") {
                Some([b, n]) if !b.contains(x) && !b.contains(&ys[0]) && n.args_of("Plus").is_some() => terms(n, "Plus").iter().map(|n| Expr::call("Power", vec![b.clone(), n.clone()])).collect(),
                _ => vec![t],
            };
            for t in parts {
                match (t.contains(&ys[0]), t.contains(x)) {
                    (true, true) => return None,
                    (true, false) => gy.push(t),
                    _ => fx.push(t),
                }
            }
        }
        let (gy, fx) = (times(gy), times(fx));
        if gy.contains(&ys[0]) {
            hidden_zero(&numden(&gy).0, &mut out);
        }
        // Where g is not smooth, solutions can leave a constant one at any point.
        rough |= gy.any(&mut |t| t.head_name() == Some("Abs") || t.args_of("Power").is_some_and(|a| a[0].contains(&ys[0]) && a[1].as_rat().is_some_and(|r| !r.is_int() && !r.is_neg())));
        let v = s("Y");
        let ly = powi(&subst(&gy, &ys[0], &v), -1);
        let (a, s1) = if ly.contains(&v) { integrate(&ly, &v)? } else { (mul(&ly, &v), diff::steps(&ly, &v)) };
        let (b, s2) = if fx.contains(x) { integrate(&fx, x)? } else { (mul(&fx, x), diff::steps(&fx, x)) };
        out.steps.extend([Step::new("Separate the variables: all y on one side, all x on the other", eq.clone(), equal(&ly, &fx), vec![]), s1, s2]);
        let sols = solve::solve(&implicit(&a, &b, &v), &v).filter(|r| !r.approx && !r.everywhere)?;
        out.complete &= sols.complete || sols.all_real;
        let ranges: Vec<Expr> = sols.conditions.iter().filter(|c| c.head_name() != Some("Unequal")).cloned().collect();
        for t in sols.roots {
            if t.contains(&s("I")) {
                continue;
            }
            if t.contains(&constant(1)) {
                match family(&t) {
                    Some(t) => general.push((t, vec![])),
                    None => out.complete = false,
                }
                continue;
            }
            if satisfied(&t) {
                general.push((t, vec![]));
            } else if !ranges.is_empty() && implied(&ode_residual(eq, y, x, &t), &ranges) {
                general.push((t, ranges.clone()));
            } else {
                out.complete = false;
            }
        }
    }
    let k = hidden();
    let mut kept: Vec<(Expr, Vec<Expr>)> = vec![];
    for (t, c) in general {
        // y(x; -C) is the same family as y(x; C)
        if !kept.iter().any(|(u, _)| *u == t || quod_check::prove_equal(&subst(u, &k, &neg(&k)), &t)) {
            kept.push((t, c));
        }
    }
    // A single solution may already belong to a family, with C[1] = 0.
    single.retain(|t| {
        !kept.iter().any(|(u, _)| {
            let z = subst(u, &k, &i(0));
            z == *t || quod_check::prove_equal(&z, t) || quod_check::prove_equal(u, t) || u.args_of("Plus").is_some_and(|a| a.contains(&k)) && !t.contains(x) && !u.contains(x)
        })
    });
    if kept.is_empty() {
        return None; // never present the constant solutions alone
    }
    for (t, c) in kept {
        out.solutions.push(subst(&t, &k, &constant(1)));
        c.iter().flat_map(|c| solve::tidy(&subst(c, &k, &constant(1)))).for_each(|c| push(&mut out.conditions, c));
    }
    if !single.is_empty() {
        out.steps.push(Step::new("Dividing by the y-part hides constant solutions where it is zero, so add them", yx.clone(), Expr::list(single.clone()), vec![]));
        if rough {
            out.complete = false;
            out.notes.push("Solutions can also follow a constant solution for a while and then leave it.".into());
        }
    }
    out.solutions.extend(single);
    out.steps.push(Step::new("Solve for y", yx, if let [t] = &out.solutions[..] { t.clone() } else { Expr::list(out.solutions.clone()) }, vec![]));
    out.integer = out.solutions.iter().any(|t| t.contains(&constant(2)));
    if out.integer {
        out.notes.push("C[2] stands for any integer.".into());
    }
    out.singular_note(x);
    if !out.complete {
        out.notes.push("There may be solutions besides the ones shown.".into());
    }
    Some(out)
}
/// a(Y) = b(x) + C as an equation in Y. A sum of logarithms becomes a product equal to
/// C e^(...), where C may have either sign.
fn implicit(a: &Expr, b: &Expr, v: &Expr) -> Expr {
    let a = expand(&map(a, &|t| {
        let [u] = t.args_of("ArcTanh")? else { return None };
        Some(mul(&q(1, 2), &sub(&log(&add(&i(1), u)), &log(&sub(&i(1), u)))))
    }));
    // log(Y)/r - log(Y - K)/r: the first factor is taken out of all of them
    let mut logs = vec![];
    let mut unit: Option<Expr> = None;
    for t in terms(&a, "Plus") {
        let (l, c): (Vec<Expr>, Vec<Expr>) = terms(&t, "Times").into_iter().partition(|t| t.contains(v));
        let c = times(c);
        match &l[..] {
            [] => {}
            [l] if l.args_of("Log").is_some() => {
                let u = unit.get_or_insert_with(|| if c.as_rat().is_some() { i(1) } else { c.clone() });
                let Some(c) = simplify(&mul(&c, &powi(u, -1))).as_rat() else { return sub(&a, &add(b, &hidden())) };
                logs.push((c, l.args()[0].clone()));
            }
            _ => return sub(&a, &add(b, &hidden())),
        }
    }
    let b = &mul(b, &powi(&unit.unwrap_or(i(1)), -1));
    let l = logs.iter().fold(quod_num::Int::ONE, |l, (c, _)| l.lcm(c.den()));
    let l = quod_num::Rat::from(l);
    let p = times(logs.iter().map(|(c, u)| power(u, &Expr::rat(c * &l))).collect());
    sub(&p, &mul(&hidden(), &exp(&expand(&mul(&Expr::rat(l), b)))))
}
/// At sample points where all conditions hold, is v zero?
fn implied(v: &Expr, conds: &[Expr]) -> bool {
    let mut vars = v.variables();
    conds.iter().flat_map(|c| c.variables()).for_each(|c| push(&mut vars, c));
    let mut hits = 0;
    for k in 0..400u32 {
        let env: Vec<_> = vars.iter().enumerate().map(|(j, p)| (p.clone(), numeric::c((k as f64 * [0.618_034, 0.414_214, 0.732_051, 0.236_068][j % 4]).fract() * 6.0 - 3.0, 0.0))).collect();
        let val = |e: &Expr| numeric::eval(e, &env).filter(|v| v.finite() && v.im == 0.0).map(|v| v.re);
        let on = conds.iter().all(|c| {
            val(&c.args()[0]).zip(val(&c.args()[1])).is_some_and(|(a, b)| match c.head_name() { Some("GreaterEqual" | "Greater") => a > b, Some("LessEqual" | "Less") => a < b, _ => a != b })
        });
        if on {
            match val(v) {
                Some(t) if t.abs() < 1e-8 => hits += 1,
                _ => return false,
            }
        }
    }
    hits >= 10
}

/// Solve an equation together with conditions such as y[0] == 1, y'[0] == 0.
/// An empty list of solutions means the conditions contradict the equation.
pub fn with_conditions(l: &[Expr], y: &Expr, x: &Expr) -> Option<Ode> {
    let yx = Expr::apply(y.clone(), vec![x.clone()]);
    let deriv = |t: &Expr| matches!(t.node(), Node::Fn(h, a) if a.len() == 1 && h.args().first() == Some(y) && a[0] == *x);
    let (eqs, conds): (Vec<&Expr>, Vec<&Expr>) = l.iter().partition(|e| e.contains(&yx) || e.any(&mut |t| deriv(t)));
    let [eq] = eqs[..] else { return None };
    let mut ode = dsolve(eq, y, x)?;
    if conds.is_empty() {
        return Some(ode);
    }
    let mut keep = vec![];
    let ranges = std::mem::take(&mut ode.conditions);
    let mut given = vec![];
    let mut open = false;
    let mut sols = std::mem::take(&mut ode.solutions);
    // On the left of 0 the antiderivative of 1/x is Log[-x]
    let (log, places) = (Expr::call("Log", vec![x.clone()]), points(&conds, y));
    let left = |s: &Expr| numeric::real(s).is_some_and(|p| p < 0.0);
    // The same for Log[x - 3] and others, in which the logarithm comes in linearly
    let under = |u: &Expr| *u != *x && !places.is_empty() && places.iter().all(|p| left(&subst(u, x, p)));
    sols.iter_mut().for_each(|t| *t = turned(t, x, &under));
    if sols.iter().any(|t| t.contains(&log)) && places.iter().any(left) {
        if !places.iter().all(left) {
            return None;
        }
        let minus = Expr::call("Log", vec![simplify(&Expr::call("Times", vec![i(-1), x.clone()]))]);
        sols.iter_mut().for_each(|t| *t = subst(t, &log, &minus));
        push(&mut ode.conditions, Expr::call("Less", vec![x.clone(), i(0)]));
    }
    if ode.integer {
        // Try the integers that small conditions call for.
        ode.complete = false;
        ode.notes = vec!["There may be solutions besides the ones shown.".into()];
        sols = sols.iter().flat_map(|t| if t.contains(&constant(2)) { (-3..=3).map(|n| simplify(&subst(t, &constant(2), &i(n)))).collect() } else { vec![t.clone()] }).collect();
    }
    for sol in sols {
        let fitted = match fit(&sol, &conds, y, x, &mut given) {
            None if ode.integer => continue,
            f => f?,
        };
        for (t, vals) in fitted {
            // Ranges such as x + C[1] >= 0 have to include the points where a condition is set.
            let at = |c: &Expr| vals.iter().fold(c.clone(), |c, (k, v)| subst(&c, k, v));
            let mut ok = true;
            for c in ranges.iter().map(at) {
                for p in points(&conds, y) {
                    let a: Vec<f64> = c.args().iter().filter_map(|a| numeric::real(&subst(a, x, &p))).collect();
                    ok &= !matches!((c.head_name(), &a[..]), (Some("GreaterEqual"), [a, b]) if *a < b - 1e-12) && !matches!((c.head_name(), &a[..]), (Some("LessEqual"), [a, b]) if *a > b + 1e-12);
                }
                // A solution without constants does not belong to the family the range is about.
                if ok && !c.variables().is_empty() && (!vals.is_empty() || t.any(&mut |t| t.head_name() == Some("C")) || !c.any(&mut |t| t.head_name() == Some("C"))) {
                    solve::tidy(&c).into_iter().for_each(|c| push(&mut ode.conditions, c));
                }
            }
            // A pole between two of the points means the pieces are not one solution.
            let at: Vec<f64> = points(&conds, y).iter().filter_map(numeric::real).collect();
            let (lo, hi) = (at.iter().cloned().fold(f64::MAX, f64::min), at.iter().cloned().fold(f64::MIN, f64::max));
            let mut poles = vec![];
            t.any(&mut |t| {
                if let Some([b, n]) = t.args_of("Power") {
                    if n.as_rat().is_some_and(|r| r.is_neg()) && b.contains(x) {
                        poles.extend(solve::nonzero_conditions(b));
                    }
                }
                false
            });
            if poles.iter().any(|c| c.args()[0] == *x && numeric::real(&c.args()[1]).is_some_and(|r| lo < r && r < hi)) {
                ok = false;
                ode.complete = false;
            }
            open |= t.any(&mut |t| t.head_name() == Some("C"));
            if ok {
                push(&mut keep, t);
            }
        }
    }
    if keep.is_empty() && (!ode.complete || !given.is_empty() || ode.singular && points(&conds, y).len() > 1) {
        return None; // cannot tell apart "none" and "not found"
    }
    given.into_iter().for_each(|c| push(&mut ode.conditions, c));
    ode.steps.push(Step::new("Choose the constants to meet the conditions", Expr::list(conds.into_iter().cloned().collect()), Expr::list(keep.clone()), vec![]));
    if keep.is_empty() {
        ode.notes = vec!["No solution of the equation meets all the conditions.".into()];
    } else if keep.len() > 1 {
        ode.notes.push("The conditions do not single out one solution.".into());
    } else if open {
        ode.notes.push("The conditions leave a constant free.".into());
    }
    ode.solutions = keep;
    Some(ode)
}
/// Two equations of the first order for two functions, linear with numbers as coefficients: the exponential of the matrix
/// times the values at `x0`, which are the constants unless they are given.
pub fn system(l: &[Expr], ys: &[Expr], x: &Expr) -> Option<Vec<Expr>> {
    let [y, z] = ys else { return None };
    let at = |y: &Expr, p: &Expr| Expr::apply(y.clone(), vec![p.clone()]);
    let slope = |y: &Expr| Expr::apply(Expr::apply(Expr::call("Derivative", vec![i(1)]), vec![y.clone()]), vec![x.clone()]);
    let (eqs, conds): (Vec<&Expr>, Vec<&Expr>) = l.iter().partition(|e| e.contains(x));
    let names = [slope(y), slope(z), at(y, x), at(z, x)];
    let own: Vec<Expr> = (0..4).map(|k| Expr::sym(&format!("\u{1}y{k}"))).collect();
    let mut rows = vec![];
    for q in &eqs {
        let [a, b] = q.args_of("Equal")? else { return None };
        let mut g = names.iter().zip(&own).fold(sub(a, b), |g, (n, v)| g.subst_raw(n, v));
        let mut row = vec![];
        for v in &own {
            let (a, b) = if g.contains(v) { crate::simplify::linear(&g, v)? } else { (i(0), g.clone()) };
            a.as_rat()?;
            row.push(a);
            g = b;
        }
        if !expand(&g).is_int(0) { return None }
        rows.push(row);
    }
    let [p, q] = &rows[..] else { return None };
    let left = crate::discrete::inverse(&vec![p[..2].to_vec(), q[..2].to_vec()])?;
    let minus = |v: &[Expr]| v.iter().map(neg).collect::<Vec<_>>();
    let m = crate::discrete::dot(&left, &vec![minus(&p[2..]), minus(&q[2..])])?;
    let (from, start) = match &conds[..] {
        [] => (i(0), [constant(1), constant(2)]),
        [c, d] => {
            let read = |c: &Expr| c.args_of("Equal").and_then(|q| Some((q[0].head().clone(), q[0].args().first()?.clone(), q[1].clone())));
            let (c, d) = (read(c)?, read(d)?);
            let (c, d) = if c.0 == *y { (c, d) } else { (d, c) };
            if c.0 != *y || d.0 != *z || c.1 != d.1 { return None }
            (c.1, [c.2, d.2])
        }
        _ => return None,
    };
    let t = sub(x, &from);
    let half = div(&add(&m[0][0], &m[1][1]), &i(2));
    // With h = tr/2 and n = m - h, n.n is the number d, so E^(n t) is Cosh[s t] + n Sinh[s t]/s for s = Sqrt[d]
    let n = vec![vec![sub(&m[0][0], &half), m[0][1].clone()], vec![m[1][0].clone(), sub(&m[1][1], &half)]];
    let d = add(&mul(&n[0][0], &n[0][0]), &mul(&n[0][1], &n[1][0]));
    let sign = d.as_rat()?;
    let root = canon(&Expr::call("Sqrt", vec![if sign.is_neg() { neg(&d) } else { d.clone() }]));
    let st = mul(&root, &t);
    let e = |by: &Expr| canon(&Expr::call("Exp", vec![expand(&mul(by, &t))]));
    (0..2).map(|k| {
        let along = add(&mul(&n[k][0], &start[0]), &mul(&n[k][1], &start[1]));
        let v = if sign.is_zero() {
            mul(&e(&half), &add(&start[k], &mul(&t, &along)))
        } else if sign.is_neg() {
            let wave = |h: &str| Expr::call(h, vec![st.clone()]);
            mul(&e(&half), &add(&mul(&start[k], &wave("Cos")), &mul(&div(&along, &root), &wave("Sin"))))
        } else {
            // Each of the two exponentials with its half
            let part = |s: &Expr| mul(&e(&add(&half, s)), &expand(&div(&add(&start[k], &div(&along, s)), &i(2))));
            add(&part(&root), &part(&neg(&root)))
        };
        Some(canon(&v))
    }).collect()
}
/// The points at which y or a derivative is prescribed.
fn points(conds: &[&Expr], y: &Expr) -> Vec<Expr> {
    let mut v = vec![];
    for c in conds {
        c.any(&mut |t| {
            if let Node::Fn(h, a) = t.node() {
                if h == y || h.args().first() == Some(y) {
                    push(&mut v, a[0].clone());
                }
            }
            false
        });
    }
    v
}
type Fitted = Vec<(Expr, Vec<(Expr, Expr)>)>;
/// Choose the constants of one solution to meet the conditions. An empty list means that is
/// impossible, None that it could not be decided.
fn fit(sol: &Expr, conds: &[&Expr], y: &Expr, x: &Expr, given: &mut Vec<Expr>) -> Option<Fitted> {
    let mut cs = vec![];
    sol.any(&mut |t| {
        if t.head_name() == Some("C") {
            push(&mut cs, t.clone());
        }
        false
    });
    let names: Vec<Expr> = (0..cs.len()).map(|k| s(&format!("\u{1}c{k}"))).collect();
    let named = |e: &Expr| cs.iter().zip(&names).fold(e.clone(), |e, (c, n)| e.subst_raw(c, n));
    let mut sys = vec![];
    for c in conds {
        let g = map(c, &|t| {
            let Node::Fn(h, a) = t.node() else { return None };
            let [p] = &a[..] else { return None };
            if h == y {
                return Some(subst(sol, x, p));
            }
            let n = match h.node() { Node::Fn(d, v) if v.first() == Some(y) => d.args().first()?.as_i64()?, _ => return None };
            Some(subst(&(0..n).fold(sol.clone(), |g, _| d(&g, x)), x, p))
        });
        let g = canon(&solve::residual(&named(&g)));
        if ["ComplexInfinity", "Indeterminate"].iter().any(|n| g.contains(&s(n))) {
            return None; // the general solution is singular at that point
        }
        sys.push(g);
    }
    // Zero, not zero, or not decidable
    let zero = |e: &Expr, given: &mut Vec<Expr>| {
        let e = simplify(e);
        if quod_check::prove_zero(&e) {
            Some(true)
        } else if e.variables().is_empty() {
            (numeric::eval(&e, &[]).is_some_and(|v| v.finite() && v.abs() > 1e-9)).then_some(false)
        } else {
            solve::nonzero_conditions(&e).into_iter().for_each(|c| push(given, c));
            Some(false)
        }
    };
    let (open, fixed): (Vec<Expr>, Vec<Expr>) = sys.into_iter().partition(|e| names.iter().any(|n| e.contains(n)));
    for e in &fixed {
        if !zero(e, given)? {
            return Some(vec![]);
        }
    }
    let mut picks: Vec<Vec<(Expr, Expr)>> = vec![];
    if open.is_empty() {
        picks.push(vec![]);
    } else if let [n] = &names[..] {
        let r = solve::solve(&open[0], n)?;
        if r.approx || r.everywhere || !(r.complete || r.all_real) {
            return None;
        }
        r.conditions.into_iter().for_each(|c| push(given, c));
        'next: for v in r.roots {
            let family = v.contains(&constant(1));
            let one = |k: i64| subst(&v, &constant(1), &i(k));
            if family && !quod_check::prove_equal(&subst(sol, &cs[0], &one(0)), &subst(sol, &cs[0], &one(1))) {
                return None;
            }
            let v = if family { one(0) } else { v };
            for e in &open[1..] {
                if !zero(&subst(e, n, &v), given)? {
                    continue 'next;
                }
            }
            picks.push(vec![(cs[0].clone(), v)]);
        }
    } else {
        let r = solve::system(&open, &names)?;
        if !r.complete {
            return None;
        }
        r.conditions.into_iter().for_each(|c| push(given, c));
        for t in r.list {
            picks.push(t.iter().map(|r| Some((cs[names.iter().position(|n| *n == r.args()[0])?].clone(), r.args()[1].clone()))).collect::<Option<_>>()?);
        }
    }
    let back = |e: &Expr| names.iter().zip(&cs).fold(e.clone(), |e, (n, c)| subst(&e, n, c));
    Some(
        picks
            .into_iter()
            .filter(|v| !v.iter().any(|t| t.1.contains(&s("I")) && !sol.contains(&s("I"))))
            .map(|v| (simplify(&back(&v.iter().fold(sol.clone(), |g, (c, t)| g.subst_raw(c, t)))), v.into_iter().map(|(c, t)| (c, back(&t))).collect()))
            .collect(),
    )
}

/// Substitute y(x) = sol into the equation and simplify; zero means it satisfies it.
pub fn ode_residual(eq: &Expr, y: &Expr, x: &Expr, sol: &Expr) -> Expr {
    let e = canon(&solve::residual(eq));
    map_y(&e, y, x, sol)
}
fn map_y(e: &Expr, y: &Expr, x: &Expr, sol: &Expr) -> Expr {
    if let Node::Fn(h, a) = e.node() {
        if h == y {
            return subst(sol, x, &a[0]);
        }
        if let Node::Fn(dh, g) = h.node() {
            if dh.head_name() == Some("Derivative") && g[0] == *y {
                let n = dh.args()[0].as_i64().unwrap_or(1);
                return subst(&(0..n).fold(sol.clone(), |t, _| d(&t, x)), x, &a[0]);
            }
        }
        return Expr::apply(h.clone(), a.iter().map(|t| map_y(t, y, x, sol)).collect());
    }
    e.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(q: &str) -> Option<Ode> {
        let e = quod_expr::parse(q).unwrap();
        let l = e.args()[0].args_of("List").map_or(vec![e.args()[0].clone()], |l| l.to_vec());
        with_conditions(&l, &s("y"), &s("x"))
    }
    #[test]
    fn nothing_is_lost_silently() {
        assert_eq!(ask("f[y'[x]==y[x]^2]").unwrap().solutions.len(), 2);
        let r = ask("f[{y'[x]==2Sqrt[y[x]],y[0]==0}]").unwrap();
        assert!(!r.complete && r.solutions.len() == 2);
        let r = ask("f[y''[x]+w^2 y[x]==Sin[v x]]").unwrap();
        assert_eq!(r.conditions.len(), 3);
        // Contradictory, but only where the pieces are joined
        assert!(ask("f[{y'[x]==y[x],y[0]==1,y'[0]==2}]").unwrap().solutions.is_empty());
        assert!(ask("f[{x y'[x]==2y[x],y[1]==1,y[-1]==5}]").is_none());
    }
}
