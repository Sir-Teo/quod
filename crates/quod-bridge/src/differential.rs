//! Differential equations beyond those that `quod-engine` solves: linear systems with constant coefficients of any size and
//! order, forces that begin or strike at a moment, and linear equations for functions of two variables. Types of the textbook
//! for one function (Bernoulli, exact, Euler-Cauchy, Bessel, Airy and others) are those of the area equations, if it is there.
//!
//! Whatever comes out is put back into every equation and every condition. That these are all solutions is known from the
//! theory of the kind: a linear system of order n has n constants.
use crate::tool::*;
use quod_expr::{sym, Expr, Node};
use quod_kernel::{Basis, Cx, Found, Kind, Stop};

type F = Result<Found, Stop>;
type R<T> = Result<T, Stop>;

fn list(e: &Expr) -> Vec<Expr> {
    e.args_if(sym::LIST).or(e.args_if(sym::AND)).map_or(vec![e.clone()], |v| v.to_vec())
}
/// `y` of `y[x]` and of `y`.
fn name(y: &Expr) -> Expr {
    if let Node::Fn(h, _) = y.node() { h.clone() } else { y.clone() }
}
/// A derivative of one of the functions at some place, and the function itself: which one, how often by each variable, where.
/// Both ways in which it is written are read, `Derivative[1, 0][u][x, t]` and `D[u[x, t], x]`.
fn part(t: &Expr, ys: &[Expr], xs: &[Expr]) -> Option<(usize, Vec<usize>, Vec<Expr>)> {
    if t.is_atom() {
        return None;
    }
    if let Some(j) = ys.iter().position(|y| y == t.head()) {
        return Some((j, vec![0; t.len()], t.args().to_vec()));
    }
    if let Some([f, by]) = t.args_if(sym::D) {
        let (j, mut n, at) = part(f, ys, xs)?;
        let (x, k) = match by.args_if(sym::LIST) { Some([x, k]) => (x, usize::try_from(k.as_i64()?).ok()?), _ => (by, 1) };
        // Only where the places are the variables themselves the slope by the variable is that of the function
        if at != xs { return None; }
        n[xs.iter().position(|y| y == x)?] += k;
        return Some((j, n, at));
    }
    let h = t.head();
    let j = ys.iter().position(|y| h.args().first() == Some(y))?;
    let n = h.head().args_of("Derivative")?.iter().map(|n| usize::try_from(n.as_i64()?).ok()).collect::<Option<Vec<_>>>()?;
    (n.len() == t.len()).then(|| (j, n, t.args().to_vec()))
}
/// `e` with the solutions put in for the functions, derivatives worked out.
fn with(cx: &mut Cx, e: &Expr, ys: &[Expr], xs: &[Expr], f: &[Expr]) -> R<Option<Expr>> {
    let mut parts: Vec<(Expr, (usize, Vec<usize>, Vec<Expr>))> = vec![];
    e.visit(&mut |t| match part(t, ys, xs) {
        Some(p) => { if !parts.iter().any(|q| q.0 == *t) { parts.push((t.clone(), p)); } false }
        None => true,
    });
    let mut g = e.clone();
    for (t, (j, n, p)) in parts {
        let mut d = f[j].clone();
        for (x, n) in xs.iter().zip(n).filter(|n| n.1 > 0) {
            let Some(v) = found(cx, "D[ff, {xx, nn}]", &[("ff", &d), ("xx", x), ("nn", &Expr::from(n as i64))])? else { return Ok(None) };
            d = v;
        }
        g = at(&g, &t, &xs.iter().zip(&p).filter(|(x, p)| x != p).fold(d, |d, (x, p)| at(&d, x, p)));
    }
    Ok(Some(g))
}
fn sides(q: &Expr) -> Option<Expr> {
    q.args_if(sym::EQUAL).filter(|a| a.len() == 2).map(|a| minus(&a[0], &a[1]))
}
/// Do these functions solve all of it?
fn solves(cx: &mut Cx, eqs: &[Expr], ys: &[Expr], xs: &[Expr], f: &[Expr]) -> R<Option<Basis>> {
    let mut all = Basis::Certified;
    for q in eqs {
        let Some(r) = sides(q) else { return Ok(None) };
        let Some(r) = with(cx, &r, ys, xs, f)? else { return Ok(None) };
        let Some(b) = gone(cx, &r)? else { return Ok(None) };
        all = all.min(b);
    }
    Ok(Some(all))
}
fn answer(asked: &[Expr], xs: &[Expr], f: Vec<Expr>) -> Expr {
    Expr::list(vec![Expr::list(asked.iter().zip(f).map(|(y, f)| {
        if y.is_atom() { rule(y, &Expr::fn2(sym::FUNCTION, if xs.len() == 1 { xs[0].clone() } else { Expr::list(xs.to_vec()) }, f)) } else { rule(y, &f) }
    }).collect())])
}

/// What the search of the engine leaves open.
pub fn more(cx: &mut Cx, a: &[Expr]) -> F {
    let [eqs, y, x] = a else { return Ok(Found::Nothing) };
    let eqs = list(eqs);
    if let Some(xs) = x.args_if(sym::LIST) {
        return partial(cx, &eqs, y, xs);
    }
    if y.is_list() {
        return system(cx, &eqs, y.args(), x);
    }
    let sudden = |e: &Expr| e.any(&mut |t| matches!(t.head_name(), Some("DiracDelta" | "UnitStep" | "HeavisideTheta")) && t.contains(x));
    if eqs.iter().any(sudden) {
        return struck(cx, &eqs, y, x);
    }
    // Pieces as steps
    let cut = |t: &Expr| matches!(t.head_name(), Some("Piecewise" | "If")) && t.contains(x);
    if eqs.iter().any(|q| q.any(&mut |t| cut(t))) {
        let mut with = vec![];
        for q in &eqs { q.visit(&mut |t| { if cut(t) { with.push(t.clone()); } true }); }
        let mut es = eqs.clone();
        for t in with { let Some(s) = as_steps(cx, &t, x)? else { return Ok(Found::Nothing) }; for e in &mut es { *e = e.rebuild_with(&|u| (*u == t).then(|| s.clone()), &mut |u| u); } }
        let mut all = vec![];
        for q in &es { all.push(match sides(q) { Some(e) => { let Some(e) = found(cx, "Expand[ee]", &[("ee", &e)])? else { return Ok(Found::Nothing) }; equal(&e, &Expr::from(0)) } None => q.clone() }); }
        // A start stays as it was written
        let all = eqs.iter().zip(all).map(|(q, e)| if q.any(&mut |t| cut(t)) { e } else { q.clone() }).collect::<Vec<_>>();
        return struck(cx, &all, y, x);
    }
    let area = "SolveODE";
    if !cx.is_built_in(quod_expr::Sym::new(area)) {
        return Ok(Found::Nothing);
    }
    let n = name(y);
    let v = cx.value(&Expr::call(area, vec![Expr::list(vec![Expr::list(eqs), n.clone(), x.clone()])]))?;
    if v.head_name() == Some(area) {
        return Ok(Found::Nothing);
    }
    // Solutions as curves are equations, and not rules
    if v.args().iter().any(|s| !s.is_list()) {
        cx.note(format!("No short formula for {y} itself was found. This is what stays constant along each solution, C[1] being any number."));
        return Ok(Found::Again(v));
    }
    Ok(Found::Again(if y.is_atom() {
        Expr::list(v.args().iter().map(|s| Expr::list(s.args().iter().map(|r| match r.args_if(sym::RULE) { Some([l, f]) if *l.head() == n => rule(y, &Expr::fn2(sym::FUNCTION, x.clone(), f.clone())), _ => r.clone() }).collect())).collect())
    } else { v }))
}

/// `If[x < 1, a, b]` and `Piecewise` with bounds of `x` alone, by UnitStep: the piece that holds furthest left, and at every
/// bound the change to the next one.
fn as_steps(cx: &mut Cx, t: &Expr, x: &Expr) -> R<Option<Expr>> {
    let (pieces, rest): (Vec<(Expr, Expr)>, Expr) = match (t.head_name(), t.args()) {
        (Some("If"), [c, a, b]) => (vec![(a.clone(), c.clone())], b.clone()),
        (Some("Piecewise"), [v, d @ ..]) => {
            let Some(v) = v.args_if(sym::LIST).and_then(|v| v.iter().map(|p| match p.args_if(sym::LIST)? { [a, c] => Some((a.clone(), c.clone())), _ => None }).collect::<Option<Vec<_>>>()) else { return Ok(None) };
            (v, d.first().cloned().unwrap_or(Expr::from(0)))
        }
        _ => return Ok(None),
    };
    let mut ends: Vec<(f64, Expr)> = vec![];
    for q in pieces.iter().flat_map(|p| crate::within::parts(&p.1)).filter(|q| !q.is(sym::TRUE)) {
        let Some(links) = crate::within::links(&q) else { return Ok(None) };
        for (l, op, r) in links {
            let v = if l == *x { r } else if r == *x { l } else { return Ok(None) };
            if op == "Equal" || op == "Unequal" { return Ok(None); }
            let Some(n) = crate::tool::value_of(cx, &v)? else { return Ok(None) };
            if ends.iter().all(|e| (e.0 - n).abs() > 1e-12 * (1.0 + n.abs())) { ends.push((n, v)); }
        }
    }
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    if ends.is_empty() { return Ok(None); }
    let mut out = Expr::from(0);
    let mut before = Expr::from(0);
    for k in 0..=ends.len() {
        let m = if k == 0 { ends[0].0 - 1.0 } else if k == ends.len() { ends[k - 1].0 + 1.0 } else { (ends[k - 1].0 + ends[k].0) / 2.0 };
        let mut now = rest.clone();
        for (a, c) in &pieces {
            match cx.glance(&c.subst_raw(x, &Expr::real(m)), 1_000_000)? { Some(t) if t.is(sym::TRUE) => { now = a.clone(); break; } Some(t) if t.is(sym::FALSE) => {} _ => return Ok(None) }
        }
        let jump = minus(&now, &before);
        out = quod_engine::arith::add(&out, &if k == 0 { now.clone() } else { put("(jj) UnitStep[xx - vv]", &[("jj", &jump), ("xx", x), ("vv", &ends[k - 1].1)]) });
        before = now;
    }
    Ok(Some(out))
}

/// The equations of a linear system written as `s' = m.s + g`, where `s` are the functions with their derivatives below the
/// highest.
struct Flow {
    /// The function and the order of each part of the state.
    state: Vec<(usize, usize)>,
    m: Vec<Vec<Expr>>,
    g: Vec<Expr>,
}
fn flow(cx: &mut Cx, odes: &[Expr], ys: &[Expr], x: &Expr) -> R<Option<Flow>> {
    let xs = std::slice::from_ref(x);
    let mut order = vec![0; ys.len()];
    let mark = |j: usize, k: usize| Expr::sym(&format!("\u{1}y{j}d{k}"));
    let mut es = vec![];
    for q in odes {
        let Some(e) = sides(q) else { return Ok(None) };
        let fine = std::cell::Cell::new(true);
        let e = e.rebuild_with(&|t| part(t, ys, xs).map(|(j, n, p)| { fine.set(fine.get() && p == xs); mark(j, n[0]) }), &mut |t| t);
        if !fine.get() { return Ok(None); }
        for j in 0..ys.len() { for k in 0..8 { if e.contains(&mark(j, k)) { order[j] = order[j].max(k); } } }
        es.push(e);
    }
    if es.len() != ys.len() || order.contains(&0) { return Ok(None); }
    let tops: Vec<Expr> = order.iter().enumerate().map(|(j, k)| mark(j, *k)).collect();
    let state: Vec<(usize, usize)> = order.iter().enumerate().flat_map(|(j, n)| (0..*n).map(move |k| (j, k))).collect();
    let eqs = Expr::list(es.iter().map(|e| equal(e, &Expr::from(0))).collect());
    let Some(s) = found(cx, "Solve[ee, vv]", &[("ee", &eqs), ("vv", &Expr::list(tops.clone()))])? else { return Ok(None) };
    let [s] = s.args() else { return Ok(None) };
    let of = |t: &Expr| s.args().iter().filter_map(|r| r.args_if(sym::RULE)).find(|r| r[0] == *t).map(|r| r[1].clone());
    let marks: Vec<Expr> = state.iter().map(|(j, k)| mark(*j, *k)).collect();
    let (mut m, mut g) = (vec![], vec![]);
    for (j, k) in &state {
        if k + 1 < order[*j] {
            m.push(marks.iter().map(|n| Expr::from((*n == mark(*j, k + 1)) as i64)).collect());
            g.push(Expr::from(0));
            continue;
        }
        let Some(top) = of(&tops[*j]) else { return Ok(None) };
        let mut row = vec![];
        for n in &marks {
            let Some(d) = found(cx, "Simplify[D[tt, nn]]", &[("tt", &top), ("nn", n)])? else { return Ok(None) };
            if d.contains(x) || marks.iter().any(|n| d.contains(n)) { return Ok(None); }
            row.push(d);
        }
        m.push(row);
        g.push(marks.iter().fold(top, |t, n| at(&t, n, &Expr::from(0))));
    }
    Ok(Some(Flow { state, m, g }))
}
fn rows(m: &[Vec<Expr>]) -> Expr {
    Expr::list(m.iter().map(|r| Expr::list(r.clone())).collect())
}
/// x' = m.x + g: E^(m x) times constants, and what g adds by variation of the constants.
fn system(cx: &mut Cx, eqs: &[Expr], asked: &[Expr], x: &Expr) -> F {
    let ys: Vec<Expr> = asked.iter().map(name).collect();
    if ys.iter().any(|y| y.as_sym().is_none_or(|s| cx.is_built_in(s))) { return Ok(Found::Nothing); }
    let (odes, conds): (Vec<Expr>, Vec<Expr>) = eqs.iter().cloned().partition(|e| e.contains(x));
    let Some(f) = flow(cx, &odes, &ys, x)? else {
        cx.note("Systems are solved here if they are linear with coefficients that do not change");
        return Ok(Found::Nothing);
    };
    let n = f.state.len();
    // Plain names, which every other function takes for letters
    let names: Vec<Expr> = (1..=n).map(|k| Expr::sym(&format!("\u{1}c{k}"))).collect();
    let cs = Expr::list(names.clone());
    let Some(e) = found(cx, "MatrixExp[mm xx]", &[("mm", &rows(&f.m)), ("xx", x)])? else {
        cx.note("The exponential of the matrix of this system has no short formula");
        return Ok(Found::Nothing);
    };
    let more = f.g.iter().any(|g| !g.is_int(0));
    let particular = if !more { None } else {
        let g = Expr::list(f.g.clone());
        let Some(h) = found(cx, "Map[Function[uu, Integrate[Expand[uu], xx]], Simplify[(ee /. xx -> -xx).gg]]", &[("ee", &e), ("xx", x), ("gg", &g)])? else {
            cx.note("An integral of the right sides has no short formula");
            return Ok(Found::Nothing);
        };
        let Some(p) = found(cx, "Map[Simplify, Expand[ee.hh]]", &[("ee", &e), ("hh", &h)])? else { return Ok(Found::Nothing) };
        Some(p)
    };
    let Some(v) = found(cx, "ee.cc", &[("ee", &e), ("cc", &cs)])? else { return Ok(Found::Nothing) };
    let v: Vec<Expr> = (0..n).map(|k| match &particular { Some(p) => Expr::fn2(sym::PLUS, v.at(k).unwrap(), p.at(k).unwrap()), None => v.at(k).unwrap() }).collect();
    let pick = |v: &[Expr]| -> Vec<Expr> { (0..ys.len()).map(|j| v[f.state.iter().position(|s| *s == (j, 0)).unwrap()].clone()).collect() };
    let mut out = pick(&v);
    if !conds.is_empty() {
        let mut open = vec![];
        for c in &conds {
            let Some(e) = sides(c) else { return Ok(Found::Nothing) };
            let Some(e) = with(cx, &e, &ys, std::slice::from_ref(x), &out)? else { return Ok(Found::Nothing) };
            open.push(equal(&e, &Expr::from(0)));
        }
        let Some(s) = found(cx, "Solve[ee, cc]", &[("ee", &Expr::list(open)), ("cc", &cs)])? else { return Ok(Found::Nothing) };
        match s.args() {
            [] => { cx.note("No solution meets all of the conditions"); return Ok(Found::Weak(Expr::list(vec![]), Basis::Unchecked)); }
            [s] => for f in &mut out {
                let g = s.args().iter().filter_map(|r| r.args_if(sym::RULE)).fold(f.clone(), |f, r| at(&f, &r[0], &r[1]));
                *f = found(cx, "Simplify[gg]", &[("gg", &g)])?.unwrap_or(g);
            },
            _ => return Ok(Found::Nothing),
        }
    } else {
        for f in &mut out { if let Some(g) = found(cx, "Expand[gg]", &[("gg", f)])?.filter(|g| g.leaves() <= f.leaves()) { *f = g; } }
    }
    let Some(b) = solves(cx, eqs, &ys, std::slice::from_ref(x), &out)? else { return Ok(Found::Nothing) };
    for f in &mut out { *f = cx.value(&names.iter().enumerate().fold(f.clone(), |f, (k, c)| at(&f, c, &constant(k + 1))))?; }
    cx.note(format!("A linear system with the matrix {}. Its solutions are E^(matrix times {x}) times {n} constants, put back into the equations.", rows(&f.m).text(200).0));
    Ok(Found::Weak(answer(asked, std::slice::from_ref(x), out), b))
}
fn jump(t: &Expr) -> bool {
    matches!(t.head_name(), Some("DiracDelta" | "UnitStep" | "HeavisideTheta"))
}

/// Linear with constant coefficients, and on the right steps and blows: from each moment on, the answer to it is added.
fn struck(cx: &mut Cx, eqs: &[Expr], asked: &Expr, x: &Expr) -> F {
    let y = name(asked);
    let ys = std::slice::from_ref(&y);
    let xs = std::slice::from_ref(x);
    let (odes, conds): (Vec<Expr>, Vec<Expr>) = eqs.iter().cloned().partition(|e| e.contains(x));
    // The steps are names as long as the equation is taken apart
    let mut steps: Vec<Expr> = vec![];
    odes.iter().for_each(|e| e.visit(&mut |t| { if jump(t) && t.contains(x) && !steps.contains(t) { steps.push(t.clone()); } !jump(t) }));
    let named: Vec<Expr> = (0..steps.len()).map(|k| Expr::sym(&format!("\u{1}j{k}"))).collect();
    let quiet: Vec<Expr> = odes.iter().map(|e| e.rebuild_with(&|t| steps.iter().position(|s| s == t).map(|k| named[k].clone()), &mut |t| t)).collect();
    let Some(f) = flow(cx, &quiet, ys, x)? else { return Ok(Found::Nothing) };
    let n = f.state.len();
    let g = found(cx, "Expand[gg]", &[("gg", &f.g[n - 1])])?.unwrap_or(f.g[n - 1].clone());
    let g = named.iter().zip(&steps).fold(g, |g, (n, s)| at(&g, n, s));
    // The left side with its coefficients
    let call = Expr::apply(y.clone(), vec![x.clone()]);
    let dy = |k: usize| if k == 0 { call.clone() } else { Expr::apply(Expr::apply(Expr::call("Derivative", vec![Expr::from(k as i64)]), vec![y.clone()]), vec![x.clone()]) };
    let left = cx.value(&Expr::of(sym::PLUS, std::iter::once(dy(n)).chain((0..n).map(|k| Expr::of(sym::TIMES, vec![Expr::from(-1), f.m[n - 1][k].clone(), dy(k)]))).collect()))?;
    let solve = |cx: &mut Cx, right: &Expr, start: Vec<Expr>| -> R<Option<Expr>> {
        let right = cx.value(right)?;
        let all = Expr::list([vec![equal(&left, &right)], start].concat());
        let Some(s) = found(cx, "DSolve[ee, yy, xx]", &[("ee", &all), ("yy", &call), ("xx", x)])? else { return Ok(None) };
        Ok(match s.args() { [s] => s.args().first().and_then(|r| r.args_if(sym::RULE)).map(|r| r[1].clone()), _ => None })
    };
    let (mut calm, mut blows): (Vec<Expr>, Vec<(Expr, Expr)>) = (vec![], vec![]);
    let mut moments = vec![];
    for t in g.args_if(sym::PLUS).map_or(vec![g.clone()], |v| v.to_vec()) {
        let fs = t.args_if(sym::TIMES).map_or(vec![t.clone()], |v| v.to_vec());
        let (on, rest): (Vec<Expr>, Vec<Expr>) = fs.into_iter().partition(|u| jump(u) && u.contains(x));
        let rest = Expr::of(sym::TIMES, rest);
        let [u] = &on[..] else {
            if on.is_empty() && !t.any(&mut |t| jump(t)) { calm.push(t); continue; }
            return Ok(Found::Nothing);
        };
        // x - a inside
        let [inside] = u.args() else { return Ok(Found::Nothing) };
        let Some(a) = found(cx, "Simplify[xx - (ii)]", &[("xx", x), ("ii", inside)])?.filter(|a| !a.contains(x)) else {
            cx.note(format!("A step or a blow is read here as UnitStep[{x} - a] or DiracDelta[{x} - a]"));
            return Ok(Found::Nothing);
        };
        moments.push(a.clone());
        let still = |last: Expr| -> Vec<Expr> { (0..n).map(|k| equal(&dy(k).subst_raw(x, &a), &if k == n - 1 { last.clone() } else { Expr::from(0) })).collect() };
        let w = if u.head_name() == Some("DiracDelta") {
            let Some(c) = found(cx, "cc", &[("cc", &at(&rest, x, &a))])? else { return Ok(Found::Nothing) };
            solve(cx, &Expr::from(0), still(c))?
        } else { solve(cx, &rest, still(Expr::from(0)))? };
        let Some(w) = w else { return Ok(Found::Nothing) };
        blows.push((a, w));
    }
    // The values before the first moment belong to the calm equation
    for c in &conds {
        let mut places = vec![];
        c.visit(&mut |t| { if let Some((_, _, p)) = part(t, ys, xs) { places.extend(p); return false; } true });
        for p in places {
            for a in &moments {
                match (value_of(cx, &p)?, value_of(cx, a)?) {
                    (Some(p), Some(a)) if p <= a => {}
                    (None, _) | (_, None) => cx.covers(Expr::fn2(sym::GREATER_EQUAL, a.clone(), p.clone()))?,
                    _ => return cx.refuse(Kind::Unsupported, "Here the values at the start have to belong to a time before the steps and blows"),
                }
            }
        }
    }
    let Some(base) = solve(cx, &Expr::of(sym::PLUS, calm), conds)? else { return Ok(Found::Nothing) };
    let v = Expr::of(sym::PLUS, std::iter::once(base).chain(blows.into_iter().map(|(a, w)| Expr::fn2(sym::TIMES, Expr::call("UnitStep", vec![minus(x, &a)]), w))).collect());
    let v = cx.value(&v)?;
    cx.note("The answer to the calm part of the equation, and from each moment on what the step or the blow adds. Between these moments each part was solved as an equation of its own.");
    Ok(Found::Weak(answer(std::slice::from_ref(asked), xs, vec![v]), Basis::Certified))
}

// ---------- functions of two variables ----------
/// A linear equation with constant coefficients in front of the derivatives of one order, or one of the first order whose
/// curves of constant value can be found.
fn partial(cx: &mut Cx, eqs: &[Expr], asked: &Expr, xs: &[Expr]) -> F {
    let u = name(asked);
    let [x, t] = xs else {
        cx.note("Equations with partial derivatives are solved here for functions of two variables");
        return Ok(Found::Nothing);
    };
    let us = std::slice::from_ref(&u);
    let (pde, conds): (Vec<Expr>, Vec<Expr>) = eqs.iter().cloned().partition(|q| q.any(&mut |s| part(s, us, xs).is_some_and(|p| p.2 == xs && p.1.iter().any(|n| *n > 0))));
    let [q] = &pde[..] else { return Ok(Found::Nothing) };
    let Some(e) = sides(q) else { return Ok(Found::Nothing) };
    let mark = |n: &[usize]| Expr::sym(&format!("\u{1}u{}d{}", n[0], n[1]));
    let mut orders: Vec<Vec<usize>> = vec![];
    e.visit(&mut |s| match part(s, us, xs) { Some(p) => { if !orders.contains(&p.1) { orders.push(p.1); } false } None => true });
    let e = e.rebuild_with(&|s| part(s, us, xs).map(|p| mark(&p.1)), &mut |s| s);
    let mut c: Vec<(Vec<usize>, Expr)> = vec![];
    for n in &orders {
        let Some(d) = found(cx, "Simplify[D[ee, uu]]", &[("ee", &e), ("uu", &mark(n))])? else { return Ok(Found::Nothing) };
        if orders.iter().any(|n| d.contains(&mark(n))) {
            cx.note("This equation is not linear in the function and its derivatives");
            return Ok(Found::Nothing);
        }
        c.push((n.clone(), d));
    }
    let of = |a: usize, b: usize| c.iter().find(|c| c.0 == [a, b]).map_or(Expr::from(0), |c| c.1.clone());
    let rest = cx.value(&orders.iter().fold(e, |e, n| at(&e, &mark(n), &Expr::from(0))))?;
    let order = orders.iter().map(|n| n[0] + n[1]).max().unwrap_or(0);
    let zero = |e: &Expr| e.is_int(0);
    let r = match order {
        1 => first_order(cx, &[of(1, 0), of(0, 1), of(0, 0), rest.clone()], x, t, &conds, &u)?,
        2 if zero(&rest) && zero(&of(0, 0)) && zero(&of(1, 0)) && zero(&of(0, 1)) => waves(cx, &[of(2, 0), of(1, 1), of(0, 2)], x, t, &conds, &u)?,
        _ => None,
    };
    let r = match r { Some(r) => Some(r), None if !conds.is_empty() && zero(&rest) => modes(cx, &c, x, t, &conds, &u)?, None => None };
    let Some(f) = r else { return Ok(Found::Nothing) };
    let plain = !has_head(&f, "C");
    // A function that is not known is tried with two that are
    let tries: Vec<Expr> = if plain { vec![f.clone()] } else { ["Exp[#/3 + 1/7] &", "Sin[# + 2/5] + #^2 &"].iter().map(|s| f.rebuild_with(&|e| (e.head_name() == Some("C") && e.len() == 1).then(|| put(s, &[])), &mut |e| e)).collect() };
    let mut b = Basis::Certified;
    for g in &tries {
        let Some(s) = solves(cx, if plain { eqs } else { std::slice::from_ref(q) }, us, xs, std::slice::from_ref(g))? else { return Ok(Found::Nothing) };
        b = b.min(s);
    }
    if !plain { cx.note("C[1] and C[2] stand for functions: whatever they are, as long as they have derivatives, this is a solution."); }
    Ok(Found::Weak(answer(std::slice::from_ref(asked), xs, vec![f]), b))
}
/// What a condition says about `u`, or its slope by `t`, on the line `t = t0`: the order, t0 and the function.
fn on_line(conds: &[Expr], u: &Expr, x: &Expr, t: &Expr) -> Option<Vec<(usize, Expr, Expr)>> {
    let xs = [x.clone(), t.clone()];
    conds.iter().map(|q| {
        let [l, r] = q.args_if(sym::EQUAL)? else { return None };
        let (_, n, p) = part(l, std::slice::from_ref(u), &xs)?;
        (p[0] == *x && n[0] == 0 && !p[1].contains(x) && !p[1].contains(t) && !r.contains(t)).then(|| (n[1], p[1].clone(), r.clone()))
    }).collect()
}
/// a u_x + b u_t + c u + r = 0. Along the curves dx/dt = a/b it is an ordinary equation.
fn first_order(cx: &mut Cx, [a, b, c, r]: &[Expr; 4], x: &Expr, t: &Expr, conds: &[Expr], u: &Expr) -> R<Option<Expr>> {
    if b.is_int(0) || a.is_int(0) { return Ok(None); }
    // The curve through (x, t): where it was at the time s
    let w = Expr::sym("\u{1}w");
    let s = Expr::sym("\u{1}s");
    let Some(speed) = found(cx, "Simplify[aa/bb]", &[("aa", a), ("bb", b)])? else { return Ok(None) };
    let back = if !speed.contains(x) && !speed.contains(t) {
        put("xx - vv (tt - ss)", &[("xx", x), ("vv", &speed), ("tt", t), ("ss", &s)])
    } else {
        let of = Expr::apply(w.clone(), vec![s.clone()]);
        let v = at(&at(&speed, x, &of), t, &s);
        let Some(g) = found(cx, "DSolve[{D[ww, ss] == vv, (ww /. ss -> tt) == xx}, ww, ss]", &[("ww", &of), ("ss", &s), ("vv", &v), ("tt", t), ("xx", x)])? else { return Ok(None) };
        let Some(g) = (match g.args() { [g] => g.args().first().and_then(|r| r.args_if(sym::RULE)).map(|r| r[1].clone()), _ => None }) else { return Ok(None) };
        g
    };
    let along = |e: &Expr| at(&at(e, x, &Expr::sym("\u{1}h")), t, &s).subst_raw(&Expr::sym("\u{1}h"), &back);
    let (t0, start, free) = match &on_line(conds, u, x, t).unwrap_or_default()[..] {
        [(0, t0, g)] if conds.len() == 1 => (t0.clone(), Some(g.clone()), false),
        [] if conds.is_empty() => (Expr::from(0), None, true),
        _ => return Ok(None),
    };
    // E^(-∫c/b) and what the right side adds on the way
    let Some(fade) = found(cx, "Simplify[Exp[-Integrate[Simplify[cc], {ss, oo, tt}]]]", &[("cc", &Expr::call("Divide", vec![along(c), along(b)])), ("ss", &s), ("oo", &t0), ("tt", t)])? else { return Ok(None) };
    let added = if r.is_int(0) { Expr::from(0) } else {
        // From the time s on it fades as the rest does
        let z = Expr::sym("\u{1}z");
        let Some(k) = found(cx, "Simplify[Exp[-Integrate[Simplify[cc], {zz, ss, tt}]]]", &[("cc", &at(&Expr::call("Divide", vec![along(c), along(b)]), &s, &z)), ("zz", &z), ("ss", &s), ("tt", t)])? else { return Ok(None) };
        let Some(v) = found(cx, "Simplify[-Integrate[Expand[kk rr], {ss, oo, tt}]]", &[("kk", &k), ("rr", &Expr::call("Divide", vec![along(r), along(b)])), ("ss", &s), ("oo", &t0), ("tt", t)])? else { return Ok(None) };
        v
    };
    // Where all curves meet at t = 0, or none of them comes there, they are told apart at t = 1
    let mut from = None;
    for p in if free { vec![t0, Expr::from(1)] } else { vec![t0] } {
        if from.is_none() { from = found(cx, "Simplify[ff]", &[("ff", &at(&back, &s, &p))])?.filter(|f| f.contains(x)); }
    }
    let Some(from) = from else { return Ok(None) };
    let g = if free { Expr::apply(constant(1), vec![from]) } else { at(&start.unwrap(), x, &from) };
    cx.note(format!("Along the curves on which {x} changes by {} when {t} grows by 1, this is an ordinary differential equation.", speed.text(80).0));
    found(cx, "ff gg + hh", &[("ff", &fade), ("gg", &g), ("hh", &added)])
}
/// a u_xx + b u_xt + c u_tt = 0: one function of each of two straight directions.
fn waves(cx: &mut Cx, [a, b, c]: &[Expr; 3], x: &Expr, t: &Expr, conds: &[Expr], u: &Expr) -> R<Option<Expr>> {
    if [a, b, c].iter().any(|e| e.contains(x) || e.contains(t)) { return Ok(None); }
    if c.is_int(0) {
        // One of the two directions is that of t: u_x = F'(x + k t) with a + b k = 0, and any function of t
        if !conds.is_empty() || b.is_int(0) { return Ok(None); }
        return found(cx, "ff + gg", &[("ff", &Expr::apply(constant(1), vec![put("xx - aa/bb tt", &[("xx", x), ("aa", a), ("bb", b), ("tt", t)])])), ("gg", &Expr::apply(constant(2), vec![t.clone()]))]);
    }
    // F(x + k t) with a + b k + c k^2 = 0
    let k = Expr::sym("\u{1}k");
    let Some(s) = found(cx, "Solve[aa + bb kk + cc kk^2 == 0, kk]", &[("aa", a), ("bb", b), ("cc", c), ("kk", &k)])? else { return Ok(None) };
    let v: Vec<Expr> = s.args().iter().filter_map(|s| Some(s.args().first()?.args_if(sym::RULE)?[1].clone())).collect();
    let line = |k: &Expr, x: &Expr| put("xx + kk tt", &[("xx", x), ("kk", k), ("tt", t)]);
    if conds.is_empty() {
        let (f, g) = (constant(1), constant(2));
        return match &v[..] {
            [k] => found(cx, "ff + xx gg", &[("ff", &Expr::apply(f, vec![line(k, x)])), ("gg", &Expr::apply(g, vec![line(k, x)])), ("xx", x)]),
            [k, l] => found(cx, "ff + gg", &[("ff", &Expr::apply(f, vec![line(k, x)])), ("gg", &Expr::apply(g, vec![line(l, x)]))]),
            _ => Ok(None),
        };
    }
    let [k, l] = &v[..] else { return Ok(None) };
    if has_head(&s, "Complex") || s.contains(&Expr::symbol(sym::I)) { return Ok(None); }
    // At the start u = f and u_t = g: d'Alembert
    let Some(starts) = on_line(conds, u, x, t) else { return Ok(None) };
    let (f, g) = match &starts[..] {
        [(0, p, f), (1, q, g)] | [(1, q, g), (0, p, f)] if p.is_int(0) && q.is_int(0) => (f.clone(), g.clone()),
        _ => return Ok(None),
    };
    let z = Expr::sym("\u{1}z");
    let Some(i) = found(cx, "Integrate[gg, {zz, pp, qq}]", &[("gg", &at(&g, x, &z)), ("zz", &z), ("pp", &line(l, x)), ("qq", &line(k, x))])? else { return Ok(None) };
    cx.note("By d'Alembert: two waves that run with the speeds of the equation, one to each side.");
    found(cx, "Simplify[(kk hh - ll ff)/(kk - ll) + ii/(kk - ll)]", &[("kk", k), ("ll", l), ("ff", &at(&f, x, &line(k, x))), ("hh", &at(&f, x, &line(l, x))), ("ii", &i)])
}
/// Separation: a start that is a sum of sines, cosines and powers of E keeps its shape, and each part has its own course in time.
fn modes(cx: &mut Cx, c: &[(Vec<usize>, Expr)], x: &Expr, t: &Expr, conds: &[Expr], u: &Expr) -> R<Option<Expr>> {
    if c.iter().any(|c| c.1.contains(x) || c.1.contains(t) || c.0[0] > 0 && c.0[1] > 0) { return Ok(None); }
    // Those on the line t = 0, and those at the ends, which are tried afterwards
    let (start, _ends): (Vec<Expr>, Vec<Expr>) = conds.iter().cloned().partition(|q| on_line(std::slice::from_ref(q), u, x, t).is_some());
    let Some(starts) = on_line(&start, u, x, t) else { return Ok(None) };
    let order = c.iter().map(|c| c.0[1]).max().unwrap_or(0);
    if starts.len() != order || order == 0 || (0..order).any(|k| !starts.iter().any(|s| s.0 == k)) { return Ok(None); }
    let mut shapes: Vec<Expr> = vec![];
    for s in &starts {
        let Some(f) = found(cx, "Expand[TrigReduce[ff]]", &[("ff", &s.2)])? else { return Ok(None) };
        for p in f.args_if(sym::PLUS).map_or(vec![f.clone()], |v| v.to_vec()) {
            let shape = Expr::of(sym::TIMES, p.args_if(sym::TIMES).map_or(vec![p.clone()], |v| v.to_vec()).into_iter().filter(|q| q.contains(x)).collect());
            let shape = if p.contains(x) { shape } else { Expr::from(1) };
            if !shapes.contains(&shape) && !p.is_int(0) { shapes.push(shape); }
        }
    }
    let (w, s0) = (Expr::sym("\u{1}w"), Expr::from(0));
    let call = Expr::apply(w.clone(), vec![t.clone()]);
    let dw = |k: usize, p: &Expr| { let p = vec![p.clone()]; if k == 0 { Expr::apply(w.clone(), p) } else { Expr::apply(Expr::apply(Expr::call("Derivative", vec![Expr::from(k as i64)]), vec![w.clone()]), p) } };
    let mut sum = vec![];
    for shape in &shapes {
        let mut terms = vec![];
        for (n, k) in c {
            let Some(d) = found(cx, "Simplify[D[ff, {xx, nn}]/ff]", &[("ff", shape), ("xx", x), ("nn", &Expr::from(n[0] as i64))])?.filter(|d| !d.contains(x)) else { return Ok(None) };
            terms.push(Expr::of(sym::TIMES, vec![k.clone(), d, dw(n[1], t)]));
        }
        let mut q = vec![equal(&Expr::of(sym::PLUS, terms), &s0)];
        for s in &starts {
            // How much of this shape is in the start
            let others = |one: i64| Expr::list(shapes.iter().filter(|o| !o.is_int(1)).map(|o| rule(o, &Expr::from((o == shape) as i64 * one))).collect());
            let how = if shape.is_int(1) { "Expand[TrigReduce[ff]] /. zz" } else { "(Expand[TrigReduce[ff]] /. oo) - (Expand[TrigReduce[ff]] /. zz)" };
            let Some(f) = found(cx, how, &[("ff", &s.2), ("oo", &others(1)), ("zz", &others(0))])? else { return Ok(None) };
            if f.contains(x) { return Ok(None); }
            q.push(equal(&dw(s.0, &s.1), &f));
        }
        let Some(r) = found(cx, "DSolve[qq, ww, tt]", &[("qq", &Expr::list(q)), ("ww", &call), ("tt", t)])? else { return Ok(None) };
        let Some(v) = (match r.args() { [r] => r.args().first().and_then(|r| r.args_if(sym::RULE)).map(|r| r[1].clone()), _ => None }) else { return Ok(None) };
        sum.push(Expr::fn2(sym::TIMES, shape.clone(), v));
    }
    cx.note("Each part of the start keeps its shape and has a course of its own in time.");
    found(cx, "ss", &[("ss", &Expr::of(sym::PLUS, sum))])
}
