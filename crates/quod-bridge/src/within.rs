//! Equations, inequalities and least values under conditions, where the algebra of the real numbers does not reach: sines
//! and logarithms between two bounds, whole numbers, and letters in a parabola. The zeros come from the exact solver; a walk
//! along the range looks whether one was missed.
use crate::tool::*;
use quod_expr::{sym, Expr};
use quod_kernel::{Basis, Cx, Found, Kind, Stop};
use quod_num::Rat;
use std::cmp::Ordering;

type R<T> = Result<T, Stop>;
type F = R<Found>;

fn int(n: i64) -> Expr {
    Expr::from(n)
}
/// The parts of `a && b` and `{a, b}`.
pub fn parts(e: &Expr) -> Vec<Expr> {
    match e.args_if(sym::AND).or(e.args_if(sym::LIST)) {
        Some(v) => v.iter().flat_map(parts).collect(),
        None => vec![e.clone()],
    }
}
fn joined(mut v: Vec<Expr>, h: quod_expr::Sym) -> Expr {
    match v.len() { 0 => Expr::bool(h == sym::AND), 1 => v.remove(0), _ => Expr::of(h, v) }
}
/// `a op b` for every link of a chain.
pub fn links(q: &Expr) -> Option<Vec<(Expr, String, Expr)>> {
    let a = q.args();
    let known = |h: &str| matches!(h, "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal" | "Unequal");
    Some(match q.head_name()? {
        "Inequality" => a.windows(3).step_by(2).map(|w| Some((w[0].clone(), w[1].as_sym()?.name().to_string(), w[2].clone()))).collect::<Option<Vec<_>>>()?,
        h if known(h) => a.windows(2).map(|w| (w[0].clone(), h.to_string(), w[1].clone())).collect(),
        _ => return None,
    })
}
/// Between which numbers `x` lies because of links with `x` alone on one side.
fn span(cx: &mut Cx, qs: &[Expr], x: &Expr) -> R<(f64, f64, Option<Expr>, Option<Expr>)> {
    let (mut lo, mut hi, mut le, mut he) = (f64::NEG_INFINITY, f64::INFINITY, None, None);
    for q in qs {
        for (a, op, b) in links(q).unwrap_or_default() {
            let (v, up) = if a == *x && !b.contains(x) { (b, op.starts_with("Less")) } else if b == *x && !a.contains(x) { (a, op.starts_with("Greater")) } else { continue };
            if op == "Equal" || op == "Unequal" { continue; }
            let Some(n) = value_of(cx, &v)? else { continue };
            if up && n < hi { hi = n; he = Some(v); } else if !up && n > lo { lo = n; le = Some(v); }
        }
    }
    Ok((lo, hi, le, he))
}
fn decided(cx: &mut Cx, q: &Expr, x: &Expr, v: &Expr) -> R<Option<bool>> {
    Ok(cx.glance(&at(q, x, v), 30_000_000)?.and_then(|t| if t.is(sym::TRUE) { Some(true) } else if t.is(sym::FALSE) { Some(false) } else { None }))
}
/// The values of `x` in a list of solutions.
fn values(s: &Expr) -> Option<Vec<Expr>> {
    s.args_if(sym::LIST)?.iter().map(|s| match s.args_if(sym::LIST)? { [r] => Some(r.args_if(sym::RULE)?[1].clone()), _ => None }).collect()
}
/// All zeros of `l - r` between two numbers, exact and in order. `None`: not found, or one is missing.
fn zeros(cx: &mut Cx, l: &Expr, r: &Expr, x: &Expr, lo: f64, hi: f64) -> R<Option<Vec<(f64, Expr)>>> {
    let d = minus(l, r);
    let q = equal(l, r);
    let mut list = None;
    for how in ["Solve[qq, xx, Reals]", "Solve[qq, xx]", "Solve[TrigExpand[qq], xx]", "Solve[Simplify[qq], xx]"] {
        let Some(s) = cx.glance(&put(how, &[("qq", &q), ("xx", x)]), 200_000_000)? else { continue };
        if unfinished(&s) { continue; }
        list = values(&s);
        if list.is_some() { break; }
    }
    let Some(list) = list else { return Ok(None) };
    let mut out: Vec<(f64, Expr)> = vec![];
    let c = constant(1);
    for v in list {
        if letters(&v).iter().any(|l| *l != c) { return Ok(None); }
        if !v.contains(&c) {
            if let Some(n) = value_of(cx, &v)? { out.push((n, v)); }
            continue;
        }
        let (Some(p), Some(q)) = (value_of(cx, &at(&v, &c, &int(0)))?, value_of(cx, &at(&v, &c, &int(1)))?) else { return Ok(None) };
        let (step, third) = (q - p, value_of(cx, &at(&v, &c, &int(2)))?);
        // Equal steps, or the family is not a row of points
        if step == 0.0 || third.is_none_or(|t| (t - q - step).abs() > 1e-9 * (1.0 + t.abs())) || !lo.is_finite() || !hi.is_finite() { return Ok(None); }
        let (a, b) = ((lo - p) / step, (hi - p) / step);
        let (a, b) = (a.min(b).floor() as i64 - 1, a.max(b).ceil() as i64 + 1);
        if b - a > 2000 { cx.note("There are more than 2000 solutions in this range"); return Ok(None); }
        for k in a..=b { let v = cx.value(&at(&v, &c, &int(k)))?; if let Some(n) = value_of(cx, &v)? { out.push((n, v)); } }
    }
    out.retain(|o| o.0 >= lo - 1e-9 * (1.0 + lo.abs()) && o.0 <= hi + 1e-9 * (1.0 + hi.abs()));
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.leaves().cmp(&b.1.leaves())));
    let mut kept: Vec<(f64, Expr)> = vec![];
    for o in out { if kept.last().is_none_or(|k| (k.0 - o.0).abs() > 1e-11 * (1.0 + o.0.abs())) { kept.push(o); } }
    // Does the function change its sign, or touch 0, anywhere else?
    let Ok(p) = cx.compile(std::slice::from_ref(&d), std::slice::from_ref(x)) else { return Ok(None) };
    let g = |x: f64| p.run(&[x]).map_or(f64::NAN, |v: Vec<f64>| v[0]);
    let n = 4000;
    cx.spend(n as u64 * p.len() as u64)?;
    let place = |k: usize| { let t = (k as f64 + 0.37) / n as f64; match (lo.is_finite(), hi.is_finite()) { (true, true) => lo + (hi - lo) * t, (true, false) => lo + t / (1.0 - t), (false, true) => hi - t / (1.0 - t), _ => (2.0 * t - 1.0) / (t * (1.0 - t)) } };
    let mut before: Option<(f64, f64)> = None;
    for k in 0..n {
        let (x, v) = (place(k), g(place(k)));
        if let Some((y, w)) = before {
            if v * w < 0.0 && !kept.iter().any(|k| k.0 >= y.min(x) && k.0 <= y.max(x)) {
                // A pole changes its sign without being 0
                let (mut a, mut b, mut fa) = (y, x, w);
                for _ in 0..60 { let m = (a + b) / 2.0; let fm = g(m); if fm.is_nan() { break; } if fm * fa <= 0.0 { b = m } else { a = m; fa = fm } }
                if g(a).abs().min(g(b).abs()) <= 1e-6 * (v.abs() + w.abs()) { cx.note(format!("The exact solver missed a solution near {x} = {a:.6}, so the list would not be complete")); return Ok(None); }
            }
        }
        before = if v.is_finite() { Some((x, v)) } else { None };
    }
    Ok(Some(kept))
}
/// Solve[equation && conditions, x] for one unknown: the exact solutions, and of those the ones that fit.
pub fn solve(cx: &mut Cx, a: &[Expr]) -> F {
    let x = match a[1].args_if(sym::LIST) { Some([x]) => x.clone(), Some(_) => return Ok(Found::Nothing), None => a[1].clone() };
    if a.get(2).is_some_and(|d| !d.is(sym::REALS)) || a[0].variables().iter().any(|v| *v != x) || a[0].contains(&constant(1)) { return Ok(Found::Nothing); }
    let (eqs, rest): (Vec<Expr>, Vec<Expr>) = parts(&a[0]).into_iter().partition(|q| q.head_sym() == Some(sym::EQUAL) && q.len() == 2 && q.contains(&x));
    if eqs.is_empty() || rest.is_empty() || rest.iter().any(|q| links(q).is_none() && q.head_sym() != Some(sym::ELEMENT)) { return Ok(Found::Nothing); }
    let (lo, hi, ..) = span(cx, &rest, &x)?;
    let Some(z) = zeros(cx, &eqs[0].args()[0], &eqs[0].args()[1], &x, lo, hi)? else { return Ok(Found::Nothing) };
    let mut out = vec![];
    for (_, v) in z {
        let mut fits = true;
        for q in rest.iter().chain(&eqs[1..]) { match decided(cx, q, &x, &v)? { Some(t) => fits &= t, None => return Ok(Found::Nothing) } }
        if fits { out.push(Expr::list(vec![rule(&x, &v)])); }
    }
    cx.note("The exact solutions of the equation, and of these the ones that satisfy the conditions.");
    Ok(Found::Weak(Expr::list(out), Basis::Certified))
}
/// A description `x == 3 && y == 7 || ...` as rules.
pub fn rules(r: &Expr, xs: &[Expr]) -> Option<Expr> {
    if r.is(sym::FALSE) { return Some(Expr::list(vec![])); }
    let all = match r.args_if(sym::OR) { Some(v) => v.to_vec(), None => vec![r.clone()] };
    let mut out = vec![];
    for p in &all {
        let qs = parts(p);
        let mut of: Vec<(Expr, Expr)> = vec![];
        // C[1] stands for any whole number
        for q in qs.iter().filter(|q| !q.args_if(sym::ELEMENT).is_some_and(|e| e[0].head_name() == Some("C") && e[1].is(sym::INTEGERS))) {
            let [l, v] = q.args_if(sym::EQUAL)? else { return None };
            if !xs.contains(l) { return None; }
            of.push((l.clone(), v.clone()));
        }
        // What is given by another unknown gets its value
        for _ in 0..xs.len() { let have = of.clone(); for o in &mut of { for (l, v) in &have { if o.1.contains(l) { o.1 = at(&o.1, l, v); } } } }
        if of.len() != xs.len() || of.iter().any(|o| xs.iter().any(|x| o.1.contains(x))) { return None; }
        out.push(Expr::list(xs.iter().map(|x| of.iter().find(|o| o.0 == *x).map(|o| rule(x, &o.1))).collect::<Option<Vec<_>>>()?));
    }
    Some(Expr::list(out))
}
/// Solve and NSolve with several conditions over the real or the whole numbers, by the description that Reduce gives.
pub fn by_reduce(cx: &mut Cx, a: &[Expr]) -> F {
    let xs = crate::calculus::unknowns(a);
    // Reduce speaks of real numbers. Without a domain only an inequality says that these are asked for
    let ordered = |x: &Expr| parts(&a[0]).iter().any(|q| q.contains(x) && matches!(q.head_name(), Some("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Inequality")));
    if a.len() < 3 && !xs.iter().all(ordered) {
        return Ok(Found::Nothing);
    }
    let Some(r) = cx.quietly(&Expr::call("Reduce", a.to_vec()), 600_000_000)? else { return Ok(Found::Nothing) };
    let Some(v) = rules(&r, &xs) else { return Ok(Found::Nothing) };
    let v = cx.value(&v)?;
    Ok(Found::Weak(v, Basis::Certified))
}
/// What is tried where the solver for plain equations says nothing.
pub fn other(cx: &mut Cx, name: &str, a: &[Expr]) -> F {
    if a.len() < 2 {
        return Ok(Found::Nothing);
    }
    if a.get(2).is_some_and(|d| d.is(sym::INTEGERS)) {
        return points(cx, &a[0], &crate::decimals::elements(&a[1]).unwrap_or(vec![a[1].clone()]), false);
    }
    if name == "NSolve" {
        if let r @ Found::Weak(..) = crossing(cx, a)? {
            return Ok(r);
        }
        if let r @ Found::Weak(..) = system(cx, a)? {
            return Ok(r);
        }
    }
    let r = match solve(cx, a)? {
        Found::Nothing => by_reduce(cx, a)?,
        r => r,
    };
    Ok(match r {
        Found::Weak(v, _) if name == "NSolve" => Found::Weak(cx.value(&Expr::fn1(sym::N, v))?, Basis::Machine),
        r => r,
    })
}
/// Two equations of two unknowns that are no polynomials, over the real numbers: one of them gives one unknown by the other, and
/// the zeros of what remains are found where its sign changes.
fn crossing(cx: &mut Cx, a: &[Expr]) -> F {
    let xs = crate::calculus::unknowns(a);
    let qs = parts(&a[0]);
    let (eqs, rest): (Vec<Expr>, Vec<Expr>) = qs.into_iter().partition(|q| q.head_sym() == Some(sym::EQUAL) && q.len() == 2);
    if xs.len() != 2 || eqs.len() != 2 || a.get(2).is_some_and(|d| !d.is(sym::REALS)) || a[0].variables().iter().any(|v| !xs.contains(v)) { return Ok(Found::Nothing); }
    // One after the other: a list of polynomials is no polynomial. All solutions of polynomials, complex ones too, are found by `system`
    let mut plain = true;
    for q in &eqs { plain &= cx.glance(&put("PolynomialQ[qq, vv]", &[("qq", &minus(&q.args()[0], &q.args()[1])), ("vv", &a[1])]), 5_000_000)?.is_some_and(|t| t.is(sym::TRUE)); }
    if plain && rest.is_empty() { return Ok(Found::Nothing); }
    for (i, k) in [(0, 1), (0, 0), (1, 1), (1, 0)] {
        let (x, y) = (&xs[1 - k], &xs[k]);
        let Some(v) = cx.glance(&put("Solve[qq, yy]", &[("qq", &eqs[i]), ("yy", y)]), 100_000_000)?.as_ref().and_then(values) else { continue };
        if v.is_empty() || v.iter().any(|v| unfinished(v) || v.any(&mut |t| t.head_name() == Some("C"))) { continue; }
        let other = minus(&eqs[1 - i].args()[0], &eqs[1 - i].args()[1]);
        let mut out: Vec<(f64, f64)> = vec![];
        let (lo, hi, ..) = span(cx, &rest, x)?;
        for v in &v {
            let Ok(p) = cx.compile(&[at(&other, y, v), v.clone()], std::slice::from_ref(x)) else { return Ok(Found::Nothing) };
            let g = |t: f64| p.run(&[t]).map_or(f64::NAN, |v: Vec<f64>| v[0]);
            let n = 20_000;
            cx.spend(n as u64 * p.len() as u64)?;
            let place = |k: usize| { let t = (k as f64 + 0.37) / n as f64; let t = if lo.is_finite() && hi.is_finite() { return lo + (hi - lo) * t; } else { 2.0 * t - 1.0 }; let u = t / (1.0 - t * t); if lo.is_finite() { lo + u.exp() } else if hi.is_finite() { hi - u.exp() } else { u } };
            let mut before: Option<(f64, f64)> = None;
            for k in 0..n {
                let (t, w) = (place(k), g(place(k)));
                if let Some((s, z)) = before {
                    if z * w <= 0.0 {
                        let (mut a, mut b, mut fa) = (s, t, z);
                        for _ in 0..100 { let m = (a + b) / 2.0; let fm = g(m); if fm.is_nan() { break; } if fm * fa <= 0.0 { b = m } else { a = m; fa = fm } }
                        let r: Option<Vec<f64>> = p.run(&[b]);
                        if let Some(r) = r { if r[0].abs() <= 1e-6 * (z.abs() + w.abs() + 1e-300) && r[1].is_finite() { out.push((b, r[1])); } }
                    }
                }
                before = if w.is_finite() { Some((t, w)) } else { None };
            }
        }
        let point = |o: &(f64, f64)| { let (p, q) = if k == 1 { (o.0, o.1) } else { (o.1, o.0) }; [p, q] };
        let mut all = vec![];
        for o in &out {
            let p = point(o);
            let mut fits = true;
            for q in &rest { fits &= cx.glance(&at(&at(q, &xs[0], &Expr::real(p[0])), &xs[1], &Expr::real(p[1])), 1_000_000)?.is_some_and(|t| t.is(sym::TRUE)); }
            if fits && !all.iter().any(|a: &[f64; 2]| (a[0] - p[0]).abs() + (a[1] - p[1]).abs() < 1e-9 * (1.0 + p[0].abs() + p[1].abs())) { all.push(p); }
        }
        if all.is_empty() { continue; }
        all.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        cx.note(format!("These are the real solutions that were found: {} changes its sign there. One where it only touches 0 would be missed.", at(&other, y, &v[0]).text(80).0));
        return Ok(Found::Weak(Expr::list(all.iter().map(|p| Expr::list(vec![rule(&xs[0], &Expr::real(p[0])), rule(&xs[1], &Expr::real(p[1]))])).collect()), Basis::Machine));
    }
    Ok(Found::Nothing)
}
/// `(a x + b) E^(c x) == k` and `a x + b == k E^(c x)`, `x^x == k` and `x Log[x] == k`: by ProductLog, with both of its real
/// branches where both have a value. Each solution is put into the equation.
pub fn lambert(cx: &mut Cx, a: &[Expr]) -> R<Option<Expr>> {
    let [q, x, ..] = a else { return Ok(None) };
    let (Some([l, r]), true) = (q.args_if(sym::EQUAL), x.as_sym().is_some()) else { return Ok(None) };
    if a.get(2).is_some_and(|d| !d.is(sym::REALS)) || q.leaves() > 60 || !q.any(&mut |t| t.args_if(sym::POWER).is_some_and(|p| p[1].contains(x)) || t.head_sym() == Some(sym::LOG) && t.contains(x)) { return Ok(None); }
    let w = |k: &Expr, low: bool| if low { Expr::call("ProductLog", vec![int(-1), k.clone()]) } else { Expr::call("ProductLog", vec![k.clone()]) };
    let d = minus(l, r);
    let mut out: Vec<Expr> = vec![];
    // x^x == k, x Log[x] == k
    let (side, k) = if r.contains(x) { (r, l) } else { (l, r) };
    if k.contains(x) && side.contains(x) || !k.contains(x) {
        let y = if *side == Expr::fn2(sym::POWER, x.clone(), x.clone()) { Some(Expr::fn1(sym::LOG, k.clone())) } else if *side == Expr::of(sym::TIMES, vec![x.clone(), Expr::fn1(sym::LOG, x.clone())]) { Some(k.clone()) } else { None };
        if let Some(y) = y.filter(|_| !k.contains(x)) { for low in [true, false] { out.push(put("Exp[ww]", &[("ww", &w(&y, low))])); } }
    }
    if out.is_empty() {
        if q.any(&mut |t| t.head_sym() == Some(sym::LOG) && t.contains(x)) { return Ok(None); }
        // All powers with x above as u = E^x
        let u = Expr::sym("\u{1}u");
        let fine = std::cell::Cell::new(true);
        let e = d.rebuild_with(&|_| None, &mut |t| match t.args_if(sym::POWER) {
            Some([b, p]) if p.contains(x) && !b.contains(x) => {
                let p = if *b == Expr::symbol(sym::E) { p.clone() } else { Expr::of(sym::TIMES, vec![Expr::fn1(sym::LOG, b.clone()), p.clone()]) };
                let (c, rest) = (quod_engine::simplify::simplify(&Expr::call("D", vec![p.clone(), x.clone()])), at(&p, x, &int(0)));
                let _ = &c; let slope = minus(&at(&p, x, &int(1)), &rest);
                let slope = quod_engine::simplify::simplify(&slope);
                let straight = quod_engine::simplify::simplify(&quod_engine::simplify::expand(&minus(&p, &quod_engine::arith::add(&Expr::of(sym::TIMES, vec![slope.clone(), x.clone()]), &rest)))).is_int(0);
                if !straight { fine.set(false); }
                put("Exp[rr] uu^cc", &[("rr", &rest), ("uu", &u), ("cc", &slope)])
            }
            _ => t,
        });
        if !fine.get() || !e.contains(&u) { return Ok(None); }
        // (a x + b) u^c + m x + n
        let mut c: Option<Expr> = None;
        e.visit(&mut |t| { if let Some([b, p]) = t.args_if(sym::POWER) { if *b == u { if c.as_ref().is_some_and(|c| c != p) { fine.set(false); } c = Some(p.clone()); } } true });
        let Some(c) = c.filter(|_| fine.get()) else { return Ok(None) };
        let e = at(&e, &Expr::fn2(sym::POWER, u.clone(), c.clone()), &u);
        let Some(cs) = found(cx, "{CoefficientList[Coefficient[Expand[ee], uu, 1], xx], CoefficientList[Coefficient[Expand[ee], uu, 0], xx], PolynomialQ[ee, {uu, xx}]}", &[("ee", &e), ("uu", &u), ("xx", x)])? else { return Ok(None) };
        let [p, z, t] = cs.args() else { return Ok(None) };
        let (Some(p), Some(z), true) = (crate::decimals::elements(p), crate::decimals::elements(z), t.is(sym::TRUE)) else { return Ok(None) };
        // u (a x + b) == k E^(-c x) turned around, or as it is
        let (a_, b, k, c) = match (&p[..], &z[..]) {
            ([b, a_], [n]) => (a_.clone(), b.clone(), minus(&int(0), n), c),
            ([m], [b, a_]) => (a_.clone(), b.clone(), minus(&int(0), m), minus(&int(0), &c)),
            _ => return Ok(None),
        };
        let with = &[("aa", &a_), ("bb", &b), ("kk", &k), ("cc", &c)];
        let Some(y) = found(cx, "Simplify[kk cc/aa Exp[bb cc/aa]]", with)? else { return Ok(None) };
        for low in [true, false] { out.push(put("ww/cc - bb/aa", &[("ww", &w(&y, low)), ("cc", &c), ("bb", &b), ("aa", &a_)])); }
        if !letters(&y).is_empty() {
            cx.note("ProductLog[k, z] for other whole k gives the other solutions.");
            return Ok(found(cx, "Simplify[vv]", &[("vv", &out[1])])?.map(|v| Expr::list(vec![Expr::list(vec![rule(x, &v)])])));
        }
    }
    let mut good: Vec<(f64, Expr)> = vec![];
    for v in out {
        let Some(n) = value_of(cx, &v)? else { continue };
        if !n.is_finite() || good.iter().any(|g| (g.0 - n).abs() < 1e-7) { continue; }
        // 4, where that is the solution
        let mut v = v;
        for m in 1..=12i64 { let t = n * m as f64; if (t - t.round()).abs() < 1e-9 * (1.0 + t.abs()) && t.abs() < 1e6 { let f = Expr::frac(t.round() as i64, m); if cx.glance(&at(q, x, &f), 5_000_000)?.is_some_and(|t| t.is(sym::TRUE)) { v = f; } break; } }
        let Some((p, q)) = value_of(cx, &at(l, x, &v))?.zip(value_of(cx, &at(r, x, &v))?) else { return Ok(None) };
        if (p - q).abs() > 1e-9 * (1.0 + p.abs() + q.abs()) { return Ok(None); }
        let v = if v.as_rat().is_some() { v } else { found(cx, "Simplify[vv]", &[("vv", &v)])?.unwrap_or(v) };
        good.push((n, v));
    }
    if good.is_empty() { return Ok(None); }
    good.sort_by(|a, b| a.0.total_cmp(&b.0));
    cx.note("These are the real solutions.");
    Ok(Some(Expr::list(good.into_iter().map(|g| Expr::list(vec![rule(x, &g.1)])).collect())))
}
/// Whole numbers tried one by one: all that fit between the bounds that the conditions give, or, with `one`, the first
/// that is found, in growing boxes around 0. Every point that is given was put into the conditions exactly.
pub fn points(cx: &mut Cx, e: &Expr, xs: &[Expr], one: bool) -> F {
    if xs.is_empty() || xs.iter().any(|x| x.as_sym().is_none()) || e.variables().iter().any(|v| !xs.contains(v)) { return Ok(Found::Nothing); }
    let qs: Vec<Expr> = parts(e).into_iter().filter(|q| !(q.head_sym() == Some(sym::ELEMENT) && q.args().last().is_some_and(|d| d.is(sym::INTEGERS)))).collect();
    let mut range = vec![];
    for x in xs { let (l, h, ..) = span(cx, &qs, x)?; range.push((l.ceil(), h.floor())); }
    let size = |r: &[(f64, f64)]| r.iter().map(|(l, h)| (h - l + 1.0).max(0.0)).product::<f64>();
    let closed = range.iter().all(|r| r.0.is_finite() && r.1.is_finite()) && size(&range) <= 3e5;
    if !closed && !one { return Ok(Found::Nothing); }
    let list: Vec<(Expr, String, Expr)> = qs.iter().filter_map(links).flatten().collect();
    let sides: Vec<Expr> = list.iter().map(|(l, _, r)| minus(l, r)).collect();
    // Doubles only sort out what is far from fitting
    let p = if sides.is_empty() { None } else { cx.compile(&sides, xs).ok() };
    let far = |v: &[f64]| list.iter().zip(v).any(|(l, g)| { let t = 1e-6; match l.1.as_str() { "Less" | "LessEqual" => *g > t, "Greater" | "GreaterEqual" => *g < -t, "Equal" => g.abs() > t, _ => false } });
    let all = joined(qs.clone(), sym::AND);
    let mut out = vec![];
    let boxes: Vec<f64> = if closed { vec![f64::INFINITY] } else { vec![3.0, 8.0, 20.0, 50.0, 130.0, 1000.0, 100_000.0] };
    for r in boxes {
        // Away from 0 where the conditions leave it out
        let at: Vec<(f64, f64)> = range.iter().map(|(l, h)| if r.is_infinite() { (*l, *h) } else if *l > 0.0 { (*l, h.min(l + 2.0 * r)) } else if *h < 0.0 { (l.max(h - 2.0 * r), *h) } else { (l.max(-r), h.min(r)) }).collect();
        let n = size(&at);
        if n > 3e5 { break; }
        let n = n as u64;
        cx.spend(n * p.as_ref().map_or(4000, |p| p.len() as u64 + 20))?;
        if p.is_none() && n > 20_000 { break; }
        for k in 0..n {
            let (mut k, mut v) = (k, vec![0.0; xs.len()]);
            for i in (0..xs.len()).rev() { let m = (at[i].1 - at[i].0 + 1.0) as u64; v[i] = at[i].0 + (k % m) as f64; k /= m; }
            if let Some(w) = p.as_ref().and_then(|p| p.run(&v)) { let w: Vec<f64> = w; if far(&w) { continue; } }
            let put_in = xs.iter().zip(&v).fold(all.clone(), |e, (x, v)| at_(&e, x, *v));
            match cx.glance(&put_in, 2_000_000)? { Some(t) if t.is(sym::TRUE) => out.push(Expr::list(xs.iter().zip(&v).map(|(x, v)| rule(x, &int(*v as i64))).collect())), Some(t) if t.is(sym::FALSE) => {} _ => return Ok(Found::Nothing) }
            if one && !out.is_empty() { return Ok(Found::Weak(Expr::list(out), Basis::Certified)); }
            if out.len() > 2000 { return Ok(Found::Nothing); }
        }
    }
    if one && !closed { return Ok(Found::Nothing); }
    cx.note("All whole numbers in the range were tried.");
    Ok(Found::Weak(Expr::list(out), Basis::Certified))
}
fn at_(e: &Expr, x: &Expr, v: f64) -> Expr {
    at(e, x, &int(v as i64))
}
/// The real `x` for which a statement with sines, logarithms and the like holds: the places where a side changes are
/// the exact zeros, and between two of them one number decides.
pub fn reduce(cx: &mut Cx, a: &[Expr]) -> F {
    let x = match a.get(1).map(|v| v.args_if(sym::LIST).map_or(vec![v.clone()], |v| v.to_vec())).as_deref() { Some([x]) => x.clone(), None => match &a[0].variables()[..] { [x] => x.clone(), _ => return Ok(Found::Nothing) }, _ => return Ok(Found::Nothing) };
    if a.get(2).is_some_and(|d| !d.is(sym::REALS)) || a[0].variables() != vec![x.clone()] { return Ok(Found::Nothing); }
    let qs = parts(&a[0]);
    let (lo, hi, le, he) = span(cx, &qs, &x)?;
    let mut all: Vec<(Expr, String, Expr)> = vec![];
    fn leaves(e: &Expr, out: &mut Vec<(Expr, String, Expr)>) -> bool {
        match e.head_sym() { Some(sym::AND | sym::OR) => e.args().iter().all(|e| leaves(e, out)), _ => match links(e) { Some(l) => { out.extend(l); true } None => false } }
    }
    if !leaves(&a[0], &mut all) || all.iter().all(|l| l.1 == "Equal") { return Ok(Found::Nothing); }
    let mut cuts: Vec<(f64, Expr)> = vec![];
    for (v, e) in [(lo, le), (hi, he)] { if let Some(e) = e { cuts.push((v, e)); } }
    for (l, _, r) in &all {
        // A bound of x itself cuts at that number
        if let Some(v) = if *l == x && !r.contains(&x) { Some(r) } else if *r == x && !l.contains(&x) { Some(l) } else { None } { if let Some(n) = value_of(cx, v)? { cuts.push((n, v.clone())); } continue; }
        if !l.contains(&x) && !r.contains(&x) { continue; }
        let Some(z) = zeros(cx, l, r, &x, lo, hi)? else { return Ok(Found::Nothing) };
        cuts.extend(z);
        // Where a side has no value it may jump
        for side in [l, r] {
            let needs = cx.domain(side);
            for c in needs { for (p, _, q) in links(&c).unwrap_or_default() { if let Some(z) = zeros(cx, &p, &q, &x, lo, hi)? { cuts.extend(z); } else { return Ok(Found::Nothing); } } }
        }
    }
    cuts.retain(|c| c.0 >= lo - 1e-12 && c.0 <= hi + 1e-12);
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.leaves().cmp(&b.1.leaves())));
    cuts.dedup_by(|b, a| (a.0 - b.0).abs() < 1e-11 * (1.0 + a.0.abs()));
    // Which of the gaps and of the places between them belong to it
    let n = cuts.len();
    let holds = |cx: &mut Cx, v: &Expr| -> R<Option<bool>> { match decided(cx, &a[0], &x, v)? { Some(t) => Ok(Some(t)), None => Ok(None) } };
    let mut gaps = vec![];
    for k in 0..=n {
        let (l, h) = (if k == 0 { f64::NEG_INFINITY } else { cuts[k - 1].0 }, if k == n { f64::INFINITY } else { cuts[k].0 });
        let tries: Vec<f64> = match (l.is_finite(), h.is_finite()) { (true, true) => vec![l + (h - l) * 0.43, l + (h - l) * 0.77], (false, true) => vec![h - 1.0, h - 17.3], (true, false) => vec![l + 1.0, l + 17.3], _ => vec![0.3, -4.1, 9.7] };
        let mut told = None;
        for t in tries {
            let t = Rat::from_f64(t).map(Expr::rat).unwrap_or(int(0));
            // No value is no truth
            let v = holds(cx, &t)?.unwrap_or(false);
            if told.is_some_and(|w| w != v) { return Ok(Found::Nothing); }
            told = Some(v);
        }
        gaps.push(told.unwrap_or(false));
    }
    let mut at_cut = vec![];
    for c in &cuts { at_cut.push(holds(cx, &c.1)?.unwrap_or(false)); }
    let mut out = vec![];
    let mut k = 0;
    while k <= n {
        if !gaps[k] { if k < n && at_cut[k] && !gaps.get(k + 1).is_some_and(|g| *g) { out.push(equal(&x, &cuts[k].1)); } k += 1; continue; }
        let from = k;
        while k < n && at_cut[k] && gaps[k + 1] { k += 1; }
        let mut q = vec![];
        let rel = |closed: bool, a: &Expr, b: &Expr| Expr::fn2(if closed { sym::LESS_EQUAL } else { sym::LESS }, a.clone(), b.clone());
        if from > 0 { q.push(rel(at_cut[from - 1], &cuts[from - 1].1, &x)); }
        if k < n { q.push(rel(at_cut[k], &x, &cuts[k].1)); }
        out.push(match &q[..] {
            [] => return Ok(Found::Weak(Expr::bool(true), Basis::Sampled)),
            [p, r] if p.head_sym() == r.head_sym() => Expr::of(p.head_sym().unwrap(), vec![p.args()[0].clone(), x.clone(), r.args()[1].clone()]),
            _ => joined(q, sym::AND),
        });
        k += 1;
    }
    let inexact = out.iter().any(|q| q.flags() & quod_expr::flag::INEXACT != 0);
    cx.note("The sides of the inequality are equal at exact places, and between two of these one number decides for all.");
    Ok(Found::Weak(joined(out, sym::OR), if inexact { Basis::Machine } else { Basis::Certified }))
}

// ---------- least values ----------
/// What has to hold for `f` to be a real number: logarithms and roots of what is not negative, arcs of what is between -1 and 1.
fn real(f: &Expr, x: &Expr) -> Vec<Expr> {
    let mut v = vec![];
    f.visit(&mut |t| {
        match (t.head_name(), t.args()) {
            (Some("Log"), [u]) if u.contains(x) => v.push(Expr::fn2(sym::GREATER, u.clone(), int(0))),
            (Some("Power"), [u, k]) if u.contains(x) && k.as_rat().is_none_or(|k| !k.is_int()) => v.push(Expr::fn2(if k.as_rat().is_some_and(|k| !k.is_neg()) { sym::GREATER_EQUAL } else { sym::GREATER }, u.clone(), int(0))),
            (Some("ArcSin" | "ArcCos"), [u]) if u.contains(x) => v.push(Expr::of(sym::LESS_EQUAL, vec![int(-1), u.clone(), int(1)])),
            _ => {}
        }
        true
    });
    v
}
/// After how many times Pi `f` repeats itself, if `x` stands in it only as `q x + c` in waves with a fraction `q`.
fn period(f: &Expr, x: &Expr) -> Option<Rat> {
    let mut all: Vec<Rat> = vec![];
    let mut fine = true;
    f.visit(&mut |t| {
        if t == x { fine = false; }
        if !matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc")) || !t.contains(x) { return true; }
        let mut q = Rat::zero();
        for s in crate::families::terms(&t.args()[0]).iter().filter(|s| s.contains(x)) {
            let v = crate::families::factors(s);
            let (on, off): (Vec<&Expr>, Vec<&Expr>) = v.iter().partition(|v| v.contains(x));
            let c = off.iter().try_fold(Rat::from(1), |c, v| Some(&c * v.as_rat()?));
            match c { Some(c) if on.len() == 1 && on[0] == x => q = &q + &c, _ => { fine = false; return false; } }
        }
        if !q.is_zero() { all.push(if q.is_neg() { -q } else { q }); }
        false
    });
    if !fine || all.is_empty() { return None; }
    // 2 divided by the greatest common divisor of the q
    let gcd = all.iter().skip(1).fold(all[0].clone(), |g, q| { let (mut a, mut b) = (g, q.clone()); while !b.is_zero() { let r = &a - &(&b * &Rat::from((&a / &b).floor())); a = b; b = r; } a });
    Some(&Rat::from(2) / &gcd)
}
/// The least value with its place, for a function of one variable that is not algebraic.
pub fn least(cx: &mut Cx, f: &Expr, cons: &[Expr], xs: &[Expr]) -> F {
    let [x] = xs else { return Ok(Found::Nothing) };
    // Waves only: one period has everything
    if let (true, Some(p)) = (cons.is_empty(), period(f, x)) {
        let p = Expr::fn2(sym::TIMES, Expr::rat(p), put("Pi", &[]));
        let p = cx.value(&p)?;
        let r = least(cx, f, &[Expr::fn2(sym::LESS_EQUAL, int(0), x.clone()), Expr::fn2(sym::LESS_EQUAL, x.clone(), p.clone())], xs)?;
        if matches!(r, Found::Weak(..) | Found::Proved(..)) { cx.note(format!("The function repeats itself after {}, so the same value is reached again and again.", p.text(40).0)); }
        return Ok(r);
    }
    let all = Expr::list([vec![f.clone()], cons.to_vec()].concat());
    if all.variables() != vec![x.clone()] { return Ok(Found::Nothing); }
    let mut cons: Vec<Expr> = cons.iter().flat_map(parts).filter(|c| !c.is(sym::TRUE)).collect();
    if cons.iter().any(|c| links(c).is_none()) { return Ok(Found::Nothing); }
    // Where the function has a value
    cons.extend(cx.domain(f).into_iter().filter(|c| links(c).is_some()));
    cons.extend(real(f, x));
    let (mut lo, mut hi, mut le, mut he) = span(cx, &cons, x)?;
    if cons.iter().any(|c| links(c).unwrap_or_default().iter().any(|(a, _, b)| !(a == x && !b.contains(x) || b == x && !a.contains(x)))) {
        // Any other condition has to come down to one interval
        let Some(r) = cx.glance(&put("Reduce[cc, xx, Reals]", &[("cc", &joined(cons.clone(), sym::AND)), ("xx", x)]), 200_000_000)? else { return Ok(Found::Nothing) };
        let q = parts(&r);
        if q.iter().any(|c| links(c).is_none_or(|l| l.iter().any(|(a, op, b)| op == "Equal" || op == "Unequal" || !(a == x || b == x)))) { return Ok(Found::Nothing); }
        cons = q;
        (lo, hi, le, he) = span(cx, &cons, x)?;
    }
    if lo >= hi { return Ok(Found::Nothing); }
    let Some(d) = found(cx, "Simplify[D[ff, xx]]", &[("ff", f), ("xx", x)])? else { return Ok(Found::Nothing) };
    let Some(z) = zeros(cx, &d, &int(0), x, lo, hi)? else { return Ok(Found::Nothing) };
    let mut places: Vec<(f64, Expr, bool)> = vec![];
    for (n, v) in z { if n > lo && n < hi { places.push((n, v, true)); } }
    // Corners and holes of the slope
    for c in cx.domain(&d) { for (p, _, q) in links(&c).unwrap_or_default() { if let Some(z) = zeros(cx, &p, &q, x, lo, hi)? { for (n, v) in z { if n > lo && n < hi { places.push((n, v, true)); } } } } }
    let mut bends = vec![];
    f.visit(&mut |t| { if let (Some("Abs"), [u]) = (t.head_name(), t.args()) { bends.push(u.clone()); } true });
    for u in bends { let Some(z) = zeros(cx, &u, &int(0), x, lo, hi)? else { return Ok(Found::Nothing) }; for (n, v) in z { if n > lo && n < hi { places.push((n, v, true)); } } }
    let mut got: Vec<(f64, Expr, Expr, bool)> = vec![];
    for (_, v, _) in places {
        let Some(y) = found(cx, "Simplify[ff]", &[("ff", &at(f, x, &v))])? else { continue };
        if let Some(n) = value_of(cx, &y)? { got.push((n, y, v, true)); }
    }
    for (e, side, off) in [(le, "FromAbove", "-Infinity"), (he, "FromBelow", "Infinity")] {
        let to = match e { Some(e) => e, None => cx.value(&put(off, &[]))? };
        let Some(y) = cx.glance(&put("Limit[ff, xx -> tt, Direction -> dd]", &[("ff", f), ("xx", x), ("tt", &to), ("dd", &Expr::str(side))]), 100_000_000)? else { return Ok(Found::Nothing) };
        if y.is(sym::INFINITY) { continue; }
        if y == cx.value(&put("-Infinity", &[]))? { return cx.refuse(Kind::Undefined, format!("There is no least value: towards {x} = {to} it can be made as small as one likes")); }
        let Some(n) = value_of(cx, &y)? else { return Ok(Found::Nothing) };
        let mut inside = !to.any(&mut |t| t.is(sym::INFINITY));
        for c in &cons { inside &= decided(cx, c, x, &to)? == Some(true); }
        let y = if inside { found(cx, "Simplify[ff]", &[("ff", &at(f, x, &to))])? } else { Some(y) };
        let Some(y) = y else { continue };
        got.push((n, y, to, inside));
    }
    got.sort_by(|a, b| if (a.0 - b.0).abs() < 1e-12 * (1.0 + a.0.abs()) { b.3.cmp(&a.3) } else { a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal) });
    let Some((n, y, v, reached)) = got.into_iter().next() else { return Ok(Found::Nothing) };
    // Nothing is lower anywhere on a walk through the range
    let Ok(p) = cx.compile(std::slice::from_ref(f), std::slice::from_ref(x)) else { return Ok(Found::Nothing) };
    cx.spend(3000 * p.len() as u64)?;
    for k in 0..3000 {
        let t = (k as f64 + 0.5) / 3000.0;
        let s = match (lo.is_finite(), hi.is_finite()) { (true, true) => lo + (hi - lo) * t, (true, false) => lo + (t / (1.0 - t)).powi(2), (false, true) => hi - (t / (1.0 - t)).powi(2), _ => (2.0 * t - 1.0) / (t * (1.0 - t)) };
        if p.run(&[s]).is_some_and(|w: Vec<f64>| w[0] < n - 1e-9 * (1.0 + n.abs())) { cx.note(format!("A lower value than the exact candidates was seen near {x} = {s:.4}, so a place was missed")); return Ok(Found::Nothing); }
    }
    if !reached {
        cx.note(format!("No number reaches this value: it is the limit for {x} towards {}", v.text(60).0));
        return Ok(Found::Weak(Expr::list(vec![y, Expr::list(vec![rule(x, &Expr::symbol(sym::INDETERMINATE))])]), Basis::Certified));
    }
    cx.note("The least of the values where the slope is 0, where the function has a corner, and at the ends of the range.");
    Ok(Found::Weak(Expr::list(vec![y, Expr::list(vec![rule(x, &v)])]), Basis::Certified))
}
/// A sum of squares and products with letters in it, without conditions: the one place where all slopes are 0, if the
/// squares win in every direction.
pub fn bowl(cx: &mut Cx, f: &Expr, xs: &[Expr]) -> F {
    let list = Expr::list(xs.to_vec());
    let w = &[("ff", f), ("xs", &list)];
    let Some(h) = found(cx, "Simplify[D[ff, {xs, 2}]]", w)? else { return Ok(Found::Nothing) };
    if xs.iter().any(|x| h.contains(x)) { return Ok(Found::Nothing); }
    // Every leading minor positive: Sylvester
    for k in 1..=xs.len() {
        let Some(m) = found(cx, "Factor[Det[Take[hh, kk, kk]]]", &[("hh", &h), ("kk", &int(k as i64))])? else { return Ok(Found::Nothing) };
        match value_of(cx, &m)? {
            Some(v) if v > 0.0 => {}
            Some(_) => return Ok(Found::Nothing),
            None => cx.covers(Expr::fn2(sym::GREATER, m, int(0)))?,
        }
    }
    let eqs = Expr::list(xs.iter().map(|x| equal(&Expr::call("D", vec![f.clone(), x.clone()]), &int(0))).collect());
    let Some(s) = found(cx, "Solve[qq, xs]", &[("qq", &eqs), ("xs", &list)])? else { return Ok(Found::Nothing) };
    let [s] = s.args() else { return Ok(Found::Nothing) };
    let Some(y) = found(cx, "Simplify[Expand[ff /. ss]]", &[("ff", f), ("ss", s)])? else { return Ok(Found::Nothing) };
    cx.note("The slopes are all 0 at one place only, and by the matrix of the second derivatives the function rises from there in every direction.");
    Ok(Found::Weak(Expr::list(vec![y, s.clone()]), Basis::Certified))
}
/// The least value over whole numbers: a linear program with cuts, or all points that could be better than one that is known.
pub fn whole(cx: &mut Cx, f: &Expr, cons: &[Expr], xs: &[Expr], every: bool, ints: &[Expr]) -> F {
    let cons: Vec<Expr> = cons.iter().flat_map(parts).filter(|c| !c.is(sym::TRUE)).collect();
    let linear = |e: &Expr| quod_numeric::ask::linear_form(e, xs).is_ok();
    let mut each = vec![];
    for c in &cons { let Some(l) = links(c) else { return Ok(Found::Nothing) }; each.extend(l); }
    let give = |y: Expr, at: Vec<Expr>| Expr::list(vec![y, Expr::list(xs.iter().zip(at).map(|(x, v)| rule(x, &v)).collect())]);
    if linear(f) && each.iter().all(|l| linear(&l.0) && linear(&l.2) && l.1 != "Unequal") {
        let rows: Vec<Expr> = each.iter().map(|(l, op, r)| Expr::call(op, vec![l.clone(), r.clone()])).collect();
        let r = match crate::decimals::run(cx, 1_000_000, || quod_numeric::ask::linear_program(f, false, &rows, xs, ints)) { Ok(r) => r, Err(e) => return Err(e) };
        cx.spend(r.solved.work as u64)?;
        return match r.solved.outcome {
            quod_numeric::lp::Outcome::Optimal { x, value, unique, .. } => {
                if !unique { cx.note("Other points may be equally good."); }
                cx.note("By branches and cuts with exact fractions, so nothing better exists.");
                Ok(Found::Weak(give(Expr::rat(value), x.into_iter().map(Expr::rat).collect()), Basis::Certified))
            }
            quod_numeric::lp::Outcome::Infeasible { .. } => cx.refuse(Kind::Undefined, "No point with whole numbers satisfies all conditions"),
            quod_numeric::lp::Outcome::Unbounded { .. } => cx.refuse(Kind::Undefined, "There is no least value: it can be made as small as one likes"),
        };
    }
    if !every { return cx.refuse(Kind::Unsupported, "With a formula that is not linear, every letter has to be a whole number here"); }
    // Ranges from the conditions, and from the real bowl around its lowest place
    let mut range = vec![];
    for x in xs { let (l, h, ..) = span(cx, &cons, x)?; range.push((l, h)); }
    let all = [vec![f.clone()], each.iter().map(|(l, _, r)| minus(l, r)).collect()].concat();
    let Ok(p) = cx.compile(&all, xs) else { return Ok(Found::Nothing) };
    let fits = |v: &[f64]| each.iter().zip(&v[1..]).all(|(l, g)| { let t = 1e-9 * (1.0 + g.abs()); match l.1.as_str() { "Less" => *g < -t, "LessEqual" => *g <= t, "Greater" => *g > t, "GreaterEqual" => *g >= -t, "Equal" => g.abs() <= t, _ => g.abs() > t } });
    let list = Expr::list(xs.to_vec());
    if range.iter().any(|r| !r.0.is_finite() || !r.1.is_finite()) {
        let Some(h) = found(cx, "D[ff, {xs, 2}]", &[("ff", f), ("xs", &list)])? else { return Ok(Found::Nothing) };
        let none = "With a formula that is not linear, the conditions have to keep every letter between two numbers, or the formula has to be a sum of squares and products that grows in every direction";
        if xs.iter().any(|x| h.contains(x)) { return cx.refuse(Kind::Unsupported, none); }
        for k in 1..=xs.len() { let m = value_of(cx, &put("Det[Take[hh, kk, kk]]", &[("hh", &h), ("kk", &int(k as i64))]))?; if m.is_none_or(|m| m <= 0.0) { return cx.refuse(Kind::Unsupported, none); } }
        let eqs = Expr::list(xs.iter().map(|x| equal(&Expr::call("D", vec![f.clone(), x.clone()]), &int(0))).collect());
        let Some(s) = found(cx, "xs /. First[Solve[qq, xs]]", &[("qq", &eqs), ("xs", &list)])?.and_then(|s| crate::decimals::elements(&s)) else { return Ok(Found::Nothing) };
        let mut mid = vec![];
        for s in &s { let Some(v) = value_of(cx, s)? else { return Ok(Found::Nothing) }; mid.push(v); }
        // A first point that fits, near the middle
        let n = xs.len();
        let mut first = None;
        for r in 0..30i64 {
            let wide = (2 * r + 1).pow(n as u32);
            if wide > 300_000 || first.is_some() { break; }
            for k in 0..wide {
                let (mut k, mut at) = (k, vec![]);
                let mut edge = false;
                for m in &mid { let d = k % (2 * r + 1) - r; edge |= d.abs() == r; k /= 2 * r + 1; at.push(m.round() + d as f64); }
                if !edge { continue; }
                if let Some(v) = p.run(&at).filter(|v: &Vec<f64>| fits(v)) { if first.is_none_or(|f| v[0] < f) { first = Some(v[0]); } }
            }
        }
        let (Some(top), Some(low)) = (first, p.run(&mid).map(|v: Vec<f64>| v[0])) else { return cx.refuse(Kind::Unsupported, "No point with whole numbers that satisfies the conditions was found near the lowest place") };
        // (x - m).H.(x - m)/2 <= top - low bounds every letter by the diagonal of the inverse
        for k in 0..n {
            let Some(q) = value_of(cx, &put("Inverse[hh][[kk, kk]]", &[("hh", &h), ("kk", &int(k as i64 + 1))]))? else { return Ok(Found::Nothing) };
            let r = (2.0 * (top - low).max(0.0) * q).sqrt() + 1e-6;
            range[k] = (range[k].0.max((mid[k] - r).floor()), range[k].1.min((mid[k] + r).ceil()));
        }
    }
    let count = range.iter().map(|(l, h)| (h.floor() - l.ceil() + 1.0).max(0.0)).product::<f64>();
    if count > 3e6 { return cx.refuse(Kind::Unsupported, "There are more than 3 million points with whole numbers in this range"); }
    cx.spend(count as u64 * p.len() as u64)?;
    let first: Vec<f64> = range.iter().map(|r| r.0.ceil()).collect();
    let (mut x, mut best): (Vec<f64>, Option<(f64, Vec<f64>)>) = (first.clone(), None);
    for _ in 0..count as u64 {
        if let Some(v) = p.run(&x).filter(|v: &Vec<f64>| fits(v)) { if best.as_ref().is_none_or(|b| v[0] < b.0) { best = Some((v[0], x.clone())); } }
        for k in 0..x.len() { x[k] += 1.0; if x[k] <= range[k].1 { break; } x[k] = first[k]; }
    }
    let Some((_, x)) = best else { return cx.refuse(Kind::Undefined, "No point with whole numbers satisfies all conditions") };
    let at_: Vec<Expr> = x.iter().map(|x| int(*x as i64)).collect();
    let y = cx.value(&xs.iter().zip(&at_).fold(f.clone(), |f, (x, v)| at(&f, x, v)))?;
    cx.note(format!("All {count} points with whole numbers that could be the lowest were tried."));
    Ok(Found::Weak(give(y, at_), Basis::Certified))
}

// ---------- systems of polynomials in decimals ----------
/// All solutions of as many polynomials as leave finitely many, real or complex: by a Groebner basis, one letter after the
/// other, each sharpened by Newton's method.
pub fn system(cx: &mut Cx, a: &[Expr]) -> F {
    let xs = crate::calculus::unknowns(a);
    let n = xs.len();
    let qs = parts(&a[0]);
    let real = a.get(2).is_some_and(|d| d.is(sym::REALS));
    if n < 2 || n > 6 || a.get(2).is_some() && !real || qs.iter().any(|q| q.args_if(sym::EQUAL).is_none_or(|v| v.len() != 2)) || a[0].variables().iter().any(|v| !xs.contains(v)) { return Ok(Found::Nothing); }
    let ps: Vec<Expr> = qs.iter().map(|q| minus(&q.args()[0], &q.args()[1])).collect();
    let list = Expr::list(xs.to_vec());
    // Only a hint: each solution is put back into the equations, and that there are no more is counted in another way below
    let Some(g) = cx.glance(&put("GroebnerBasis[Rationalize[pp, 0], xs]", &[("pp", &Expr::list(ps.clone())), ("xs", &list)]), 300_000_000)?.filter(|g| !unfinished(g)).and_then(|g| crate::decimals::elements(&g)) else { return Ok(Found::Nothing) };
    let Ok(f) = cx.compile(&ps, &xs) else { return Ok(Found::Nothing) };
    let j: Vec<Expr> = ps.iter().flat_map(|p| xs.iter().map(move |x| Expr::call("D", vec![p.clone(), x.clone()]))).collect();
    let Some(j) = cx.glance(&Expr::list(j), 20_000_000)?.and_then(|j| crate::decimals::elements(&j)) else { return Ok(Found::Nothing) };
    let Ok(j) = cx.compile(&j, &xs) else { return Ok(Found::Nothing) };
    use quod_num::{c64, C64};
    let size = |z: C64| z.re.hypot(z.im);
    // From the last letter to the first
    let mut points: Vec<Vec<C64>> = vec![vec![]];
    for k in (0..n).rev() {
        let of: Vec<&Expr> = g.iter().filter(|p| p.contains(&xs[k]) && !xs[..k].iter().any(|x| p.contains(x))).collect();
        if of.is_empty() { return cx.refuse(Kind::Unsupported, "The equations have infinitely many solutions"); }
        let mut rows = vec![];
        for p in of {
            let Some(c) = found(cx, "CoefficientList[pp, xx]", &[("pp", p), ("xx", &xs[k])])?.and_then(|c| crate::decimals::elements(&c)) else { return Ok(Found::Nothing) };
            let Ok(c) = cx.compile(&c, &xs[k + 1..]) else { return Ok(Found::Nothing) };
            rows.push(c);
        }
        let mut next = vec![];
        for at in &points {
            // Each basis polynomial at this place; the one of the least degree that is not 0 gives the candidates
            let mut best: Option<Vec<C64>> = None;
            for c in &rows {
                let Some(mut v) = c.run::<C64>(at) else { return Ok(Found::Nothing) };
                let big = v.iter().map(|v| size(*v)).fold(0.0, f64::max);
                while v.len() > 1 && size(v[v.len() - 1]) <= 1e-8 * big.max(1e-300) { v.pop(); }
                if v.len() > 1 && best.as_ref().is_none_or(|b| v.len() < b.len()) { best = Some(v); }
            }
            let Some(c) = best else { return Ok(Found::Nothing) };
            for z in all_roots(&c) { next.push([vec![z], at.clone()].concat()); }
        }
        if next.len() > 2000 { return Ok(Found::Nothing); }
        points = next;
    }
    let mut out: Vec<Vec<C64>> = vec![];
    for mut z in points {
        // Newton, by least squares if there are more equations than letters
        let mut fine = false;
        for _ in 0..60 {
            let (Some(v), Some(d)) = (f.run::<C64>(&z), j.run::<C64>(&z)) else { break };
            let m = ps.len();
            let mut a = vec![vec![c64(0.0, 0.0); n + 1]; n];
            for r in 0..n { for c in 0..n { for i in 0..m { a[r][c] = a[r][c] + c64(d[i * n + r].re, -d[i * n + r].im) * d[i * n + c]; } } for i in 0..m { a[r][n] = a[r][n] + c64(d[i * n + r].re, -d[i * n + r].im) * v[i]; } }
            let Some(s) = gauss(a) else { fine = v.iter().all(|v| size(*v) < 1e-7); break };
            let big = z.iter().map(|z| size(*z)).fold(1e-3, f64::max);
            let step = s.iter().map(|s| size(*s)).fold(0.0, f64::max);
            z.iter_mut().zip(&s).for_each(|(z, s)| *z = *z - *s);
            if step <= 1e-14 * big { fine = true; break; }
            if step > 1e3 * big { break; }
            fine = step < 1e-9 * big;
        }
        let Some(v) = f.run::<C64>(&z) else { continue };
        let scale = z.iter().map(|z| size(*z)).fold(1.0, f64::max).powi(3);
        if !fine || v.iter().any(|v| size(*v) > 1e-7 * scale) { continue; }
        for z in &mut z { if z.im.abs() < 1e-10 * size(*z).max(1e-3) { z.im = 0.0; } if z.re.abs() < 1e-10 * size(*z).max(1e-3) { z.re = 0.0; } }
        if !out.iter().any(|o| o.iter().zip(&z).all(|(a, b)| size(*a - *b) < 1e-7 * (1.0 + size(*a)))) { out.push(z); }
    }
    // Bezout: as many equations as letters have at most as many solutions as the product of their degrees, or endlessly many
    let mut most = if ps.len() == n { 1 } else { 0 };
    for p in &ps {
        let t = Expr::sym("t$");
        let p = xs.iter().fold(p.clone(), |p, x| p.subst_raw(x, &Expr::call("Times", vec![t.clone(), x.clone()])));
        most *= cx.glance(&put("Exponent[Expand[pp], tt]", &[("pp", &p), ("tt", &t)]), 5_000_000)?.and_then(|d| d.as_i64()).filter(|d| (1..1000).contains(d)).unwrap_or(0) as usize;
        most = most.min(1_000_000);
    }
    let all = out.len() == most;
    if !all { cx.rests_on(Basis::Unchecked); }
    if real { out.retain(|z| z.iter().all(|z| z.im == 0.0)); }
    let key = |v: &Vec<C64>| v.iter().flat_map(|z| [(z.re * 1e9).round(), z.im]).collect::<Vec<f64>>();
    out.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap_or(Ordering::Equal));
    let show = |z: C64| if z.im == 0.0 { Expr::real(z.re) } else { Expr::complex(z.re, z.im) };
    cx.note("The equations were brought into a form where one letter after the other can be solved, and every solution was put back into them.");
    if all { cx.note(format!("There are no others: by Bezout these equations have at most {most} solutions, {}", if real { "and with the complex ones, which were not asked for, that many were found." } else { "and that many were found." })); }
    Ok(Found::Weak(Expr::list(out.into_iter().map(|z| Expr::list(xs.iter().zip(z).map(|(x, z)| rule(x, &show(z))).collect())).collect()), Basis::Machine))
}
/// All zeros of a polynomial with complex coefficients, the lowest first, by Aberth's method.
fn all_roots(c: &[quod_num::C64]) -> Vec<quod_num::C64> {
    use quod_num::{c64, C64};
    let size = |z: C64| z.re.hypot(z.im);
    let n = c.len() - 1;
    let lead = c[n];
    let c: Vec<C64> = c.iter().map(|x| *x / lead).collect();
    if n == 1 { return vec![c[0].scale(-1.0)]; }
    let r = c[..n].iter().enumerate().map(|(k, x)| size(*x).powf(1.0 / (n - k) as f64)).fold(0.0, f64::max).max(1e-12);
    let mut z: Vec<C64> = (0..n).map(|k| C64::cis(0.7 + 6.283185307 * k as f64 / n as f64).scale(r)).collect();
    for _ in 0..500 {
        let mut most = 0.0f64;
        for k in 0..n {
            let (mut p, mut d) = (c64(1.0, 0.0), c64(0.0, 0.0));
            for x in c[..n].iter().rev() { d = d * z[k] + p; p = p * z[k] + *x; }
            if size(p) == 0.0 { continue; }
            let w = if size(d) == 0.0 { c64(1e-3 * r, 1e-3 * r) } else { p / d };
            let s = (0..n).filter(|j| *j != k).fold(c64(0.0, 0.0), |s, j| { let g = z[k] - z[j]; if size(g) == 0.0 { s } else { s + c64(1.0, 0.0) / g } });
            let q = c64(1.0, 0.0) - w * s;
            let w = if size(q) < 1e-12 { w } else { w / q };
            z[k] = z[k] - w;
            most = most.max(size(w) / size(z[k]).max(1e-9 * r));
        }
        if most < 1e-15 { break; }
    }
    z
}
fn gauss(mut a: Vec<Vec<quod_num::C64>>) -> Option<Vec<quod_num::C64>> {
    let n = a.len();
    let size = |z: quod_num::C64| z.re.hypot(z.im);
    let big = a.iter().flat_map(|r| r[..n].iter()).map(|z| size(*z)).fold(0.0, f64::max);
    for k in 0..n {
        let p = (k..n).max_by(|i, j| size(a[*i][k]).total_cmp(&size(a[*j][k])))?;
        if size(a[p][k]) <= 1e-13 * big { return None; }
        a.swap(k, p);
        for i in 0..n { if i != k { let f = a[i][k] / a[k][k]; for j in k..=n { let t = f * a[k][j]; a[i][j] = a[i][j] - t; } } }
    }
    Some((0..n).map(|k| a[k][n] / a[k][k]).collect())
}
