//! Differential equations in decimals beyond starting values: conditions at both ends, delays, events, a partial equation in
//! one place and time, and the eigenvalues of an operator. In space the function is a polynomial through Chebyshev's points
//! (Trefethen, Spectral Methods in MATLAB); two numbers of points are compared, and their difference is the error that is told.
use crate::calculus::unknown;
use crate::decimals::failed;
use crate::tool::*;
use quod_expr::{sym, Expr};
use crate::claims;

use quod_kernel::{attr::HOLD_ALL, Basis, Cx, Found, Function, Kind, Stop};
use quod_numeric::dense::Mat;
use quod_numeric::ode::{self, End, Event, Options, Solution};

type R<T> = Result<T, Stop>;
type F = R<Found>;

fn num(cx: &mut Cx, e: &Expr) -> R<Option<f64>> {
    let e = cx.value(e)?;
    value_of(cx, &e)
}
fn options(tol: f64) -> Options {
    Options { rtol: tol, atol: tol * 1e-2, ..Options::default() }
}
/// `y[p]`, `y'[p]`, ...: which function, how often differentiated, where.
fn place(t: &Expr, ys: &[Expr]) -> Option<(usize, usize, Expr)> {
    let [p] = t.args() else { return None };
    if t.is_atom() { return None; }
    if let Some(j) = ys.iter().position(|y| y == t.head()) { return Some((j, 0, p.clone())); }
    let h = t.head();
    let j = ys.iter().position(|y| h.args().first() == Some(y))?;
    match h.head().args_of("Derivative") { Some([n]) => Some((j, usize::try_from(n.as_i64()?).ok()?, p.clone())), _ => None }
}
/// Does this need more than one place to start from?
pub fn special(eqs: &[Expr], ys: &[Expr], x: &Expr) -> bool {
    let mut from: Option<Expr> = None;
    for q in eqs {
        if q.head_name() == Some("WhenEvent") { return true; }
        let Some([l, r]) = q.args_if(sym::EQUAL) else { return false };
        let (mut here, mut odd) = (false, false);
        let mut all = vec![];
        q.visit(&mut |t| { if let Some((.., p)) = place(t, ys) { here |= p == *x; odd |= p != *x && p.contains(x); all.push(p); } true });
        if odd { return true; }
        if here || all.is_empty() { continue; }
        // A condition such as y[0] + y'[0] == 1, or one somewhere else
        let simple = place(l, ys).is_some() && !r.any(&mut |t| place(t, ys).is_some());
        if !simple || all.iter().any(|p| from.get_or_insert(p.clone()) != p) { return true; }
    }
    false
}
struct Blow { g: quod_code::Program, direction: i8, acts: Vec<(usize, quod_code::Program)>, stop: bool }
/// NDSolve for one variable with any conditions.
pub fn general(cx: &mut Cx, eqs: &[Expr], asked: &[Expr], ys: &[Expr], x: &Expr, lo: f64, hi: f64) -> F {
    let (mut odes, mut conds, mut events) = (vec![], vec![], vec![]);
    let mut order = vec![0usize; ys.len()];
    let mut delays: Vec<(usize, f64)> = vec![];
    let mut past: Vec<Option<Expr>> = vec![None; ys.len()];
    let ode_name = |j: usize, k: usize| Expr::sym(&format!("\u{1}y{j}d{k}"));
    for q in eqs {
        if let Some([g, act, ..]) = q.args_of("WhenEvent") { events.push((g.clone(), act.clone())); continue; }
        let Some([l, r]) = q.args_if(sym::EQUAL) else { return cx.refuse(Kind::Input, format!("{} is not an equation", q.text(60).0)) };
        // y[x /; x <= 0] == ...: what it was before
        if let Some((j, 0, p)) = place(l, ys) {
            if let Some([v, _]) = p.args_of("Condition") { if v == x { past[j] = Some(r.clone()); continue; } }
        }
        let mut bad = None;
        let mut here = false;
        let mut stop = None;
        q.visit(&mut |t| {
            if let Some((j, k, p)) = place(t, ys) {
                if p == *x { order[j] = order[j].max(k); here = true; }
                else if p.contains(x) {
                    let gap = cx.glance(&minus(x, &p), 1_000_000);
                    match gap { Ok(Some(g)) => match quod_engine::numeric::real(&g) { Some(g) if g > 0.0 && k == 0 => { here = true; if !delays.contains(&(j, g)) { delays.push((j, g)); } } _ => bad = Some(t.clone()) }, Ok(None) => bad = Some(t.clone()), Err(s) => stop = Some(s) }
                }
            }
            true
        });
        if let Some(s) = stop { return Err(s); }
        if let Some(t) = bad { return cx.refuse(Kind::Unsupported, format!("{} asks for the value at another place than {x}, and this is no fixed delay", t.text(60).0)); }
        if here { odes.push(minus(l, r)); } else { conds.push(minus(l, r)); }
    }
    let n: usize = order.iter().sum();
    if odes.len() != ys.len() || order.contains(&0) { return cx.refuse(Kind::Input, "NDSolve needs one differential equation for each function"); }
    // The highest derivatives, each by the rest
    let late = |i: usize| Expr::sym(&format!("\u{1}late{i}"));
    let mut stop = None;
    let odes: Vec<Expr> = odes.iter().map(|e| e.rebuild_with(&|_| None, &mut |t| match place(&t, ys) {
        Some((j, k, p)) if p == *x => ode_name(j, k),
        Some((j, _, p)) => match cx.glance(&minus(x, &p), 1_000_000) { Ok(g) => { let g = g.as_ref().and_then(quod_engine::numeric::real).unwrap_or(0.0); delays.iter().position(|d| *d == (j, g)).map_or(t, late) } Err(s) => { stop = Some(s); t } },
        None => t,
    })).collect();
    if let Some(s) = stop { return Err(s); }
    let tops: Vec<Expr> = order.iter().enumerate().map(|(j, k)| ode_name(j, *k)).collect();
    let qs = Expr::list(odes.iter().map(|e| equal(e, &Expr::from(0))).collect());
    let Some(solved) = found(cx, "tt /. First[Solve[qq, tt]]", &[("tt", &Expr::list(tops.clone())), ("qq", &qs)])?.and_then(|s| crate::decimals::elements(&s)).filter(|v| !v.iter().any(|e| tops.iter().any(|t| e.contains(t)))) else {
        return cx.refuse(Kind::Unsupported, "The equations do not give the highest derivatives in one way");
    };
    let (mut names, mut rhs, mut slot) = (vec![], vec![], vec![]);
    for (j, m) in order.iter().enumerate() {
        for k in 0..*m { names.push(ode_name(j, k)); rhs.push(if k + 1 == *m { solved[j].clone() } else { ode_name(j, k + 1) }); slot.push((j, k)); }
    }
    let index = |j: usize, k: usize| slot.iter().position(|s| *s == (j, k));
    let vars: Vec<Expr> = std::iter::once(x.clone()).chain(names.iter().cloned()).chain((0..delays.len()).map(late)).collect();
    let program = |cx: &mut Cx, e: &[Expr], v: &[Expr]| match cx.compile(e, v) { Ok(p) => Ok(p), Err(e) => cx.refuse(Kind::Unsupported, format!("There are no decimals for {}", e.text(60).0)) };
    let p = program(cx, &rhs, &vars)?;
    let mut blows = vec![];
    for (g, act) in &events {
        let f = |e: &Expr| e.rebuild_with(&|_| None, &mut |t| match place(&t, ys) { Some((j, k, p)) if p == *x => ode_name(j, k), _ => t });
        let (direction, g) = match (g.head_name(), g.args()) { (Some("Equal"), [l, r]) => (0, minus(l, r)), (Some("Greater" | "GreaterEqual"), [l, r]) => (1, minus(l, r)), (Some("Less" | "LessEqual"), [l, r]) => (-1, minus(l, r)), _ => return cx.refuse(Kind::Unsupported, "WhenEvent needs a condition with ==, < or >") };
        let here: Vec<Expr> = vars[..=n].to_vec();
        let (mut acts, mut stop) = (vec![], false);
        for a in act.args_if(sym::LIST).unwrap_or(std::slice::from_ref(act)) {
            if a.as_str() == Some("StopIntegration") { stop = true; continue; }
            let to = a.args_if(sym::RULE).and_then(|r| Some((place(&r[0], ys).filter(|p| p.2 == *x)?, r[1].clone()))).and_then(|((j, k, _), v)| Some((index(j, k)?, v)));
            let Some((i, v)) = to else { return cx.refuse(Kind::Unsupported, format!("{} is no action that WhenEvent knows here: it knows y'[x] -> ... and \"StopIntegration\"", a.text(60).0)) };
            acts.push((i, program(cx, &[f(&v)], &here)?));
        }
        blows.push(Blow { g: program(cx, &[f(&g)], &here)?, direction, acts, stop });
    }
    let mut history = vec![];
    for (j, h) in past.iter().enumerate() {
        history.push(match h { Some(h) => Some(program(cx, std::slice::from_ref(h), std::slice::from_ref(x))?), None => { if let Some(d) = delays.iter().find(|d| d.0 == j) { return cx.refuse(Kind::Input, format!("With the delay of {} it has to be said what {} was before, such as {}[{x} /; {x} <= {lo}] == 1", d.1, ys[j], ys[j])); } None } });
    }
    let cost = p.len() as u64 + 20;
    // From `a` with the values `y` to `b`, piece by piece where there are delays
    let marks: Vec<f64> = if delays.is_empty() { vec![] } else {
        let mut m = vec![lo];
        let mut at = 0;
        while at < m.len() && m.len() < 600 { for d in &delays { let t = m[at] + d.1; if t < hi && !m.iter().any(|u| (u - t).abs() < 1e-12 * (1.0 + t.abs())) { m.push(t); } } m[at + 1..].sort_by(f64::total_cmp); at += 1; }
        m
    };
    let follow = |y0: &[f64], a: f64, b: f64, tol: f64, blows: &[Blow]| -> quod_numeric::R<(Vec<Solution>, Option<f64>)> {
        let mut done: Vec<Solution> = vec![];
        let (mut t, mut y) = (a, y0.to_vec());
        let mut fresh = false;
        let mut count = 0;
        while (b - t) * (b - a).signum() > 0.0 {
            let mut to = marks.iter().copied().filter(|m| *m > t + 1e-13 * (1.0 + t.abs())).fold(b, f64::min);
            if b < a { to = b; }
            // Right after an event its condition still holds, and is not asked for a moment
            let quiet = fresh && !blows.is_empty();
            if quiet { to = t + (b - a) * 1e-9; }
            let f = |t: f64, y: &[f64], out: &mut [f64]| {
                quod_num::work::spend(cost);
                let mut v = Vec::with_capacity(vars.len());
                v.push(t);
                v.extend_from_slice(y);
                for (j, d) in &delays {
                    let u = t - d;
                    let i = index(*j, 0).unwrap();
                    v.push(if u <= lo { history[*j].as_ref().and_then(|h| h.run(&[u])).map_or(f64::NAN, |v: Vec<f64>| v[0]) } else { done.iter().find(|s| u <= s.t_end()).or(done.last()).and_then(|s| s.at(u.min(s.t_end()).max(s.t[0]))).map_or(f64::NAN, |v| v[i]) });
                }
                match p.run(&v) { Some(r) => out.copy_from_slice(&r), None => out.fill(f64::NAN) }
            };
            let gs: Vec<Box<dyn Fn(f64, &[f64]) -> f64>> = blows.iter().map(|b| Box::new(move |t: f64, y: &[f64]| b.g.run(&[&[t], y].concat()).map_or(f64::NAN, |v: Vec<f64>| v[0])) as Box<dyn Fn(f64, &[f64]) -> f64>).collect();
            let watch: Vec<Event> = if quiet { vec![] } else { gs.iter().zip(blows).map(|(g, b)| Event { g: &**g, direction: b.direction, terminal: true }).collect() };
            let s = ode::solve(&f, None, t, &y, to, &watch, &options(tol))?;
            (t, y) = (s.t_end(), s.y_end().to_vec());
            let end = s.end;

            done.push(s);
            fresh = false;
            match end {
                End::Event(k) => {
                    count += 1;
                    let at = [&[t], &y[..]].concat();
                    let new: Vec<(usize, f64)> = blows[k].acts.iter().map(|(i, p)| (*i, p.run(&at).map_or(f64::NAN, |v: Vec<f64>| v[0]))).collect();
                    for (i, v) in new { y[i] = v; }
                    fresh = true;
                    if blows[k].stop || count > 3000 || y.iter().any(|y| y.is_nan()) { return Ok((done, Some(t))); }
                }
                End::Reached => {}
                _ => return Ok((done, Some(t))),
            }
        }
        Ok((done, None))
    };
    // Where it starts
    let mut begin: Vec<Option<f64>> = vec![None; n];
    for (i, (j, k)) in slot.iter().enumerate() {
        if let Some(h) = &past[*j] {
            let d = (0..*k).fold(h.clone(), |h, _| Expr::call("D", vec![h, x.clone()]));
            let d = cx.value(&d)?;
            begin[i] = num(cx, &at(&d, x, &Expr::real(lo)))?;
        }
    }
    let mut residuals = vec![];
    for c in &conds {
        let mut at_: Vec<(usize, f64)> = vec![];
        let mut wrong = None;
        let mut places: Vec<Expr> = vec![];
        c.visit(&mut |t| { if let Some((j, k, p)) = place(t, ys) { if index(j, k).is_none() { wrong = Some(t.clone()); } if !places.contains(t) { places.push(t.clone()); let _ = p; } } true });
        if let Some(t) = wrong { return cx.refuse(Kind::Unsupported, format!("A condition for {} is not possible: only derivatives below the highest can be given", t.text(60).0)); }
        for t in &places { let (j, k, p) = place(t, ys).unwrap(); let Some(v) = num(cx, &p)? else { return cx.refuse(Kind::Input, format!("{} is no place with a number", p.text(60).0)) }; if v < lo - 1e-12 || v > hi + 1e-12 { return cx.refuse(Kind::Input, format!("The condition at {v} is outside of the range from {lo} to {hi}")); } at_.push((index(j, k).unwrap(), v)); }
        let vs: Vec<Expr> = (0..places.len()).map(|i| Expr::sym(&format!("\u{1}w{i}"))).collect();
        let e = c.rebuild_with(&|t| places.iter().position(|p| p == t).map(|i| vs[i].clone()), &mut |t| t);
        residuals.push((program(cx, &[e], &vs)?, at_));
    }
    let open: Vec<usize> = (0..n).filter(|i| begin[*i].is_none()).collect();
    if residuals.len() != open.len() { return cx.refuse(Kind::Input, format!("{} numbers are needed to fix the solution, and there are {} conditions", open.len(), residuals.len())); }
    let mut start: Vec<f64> = begin.iter().map(|b| b.unwrap_or(0.0)).collect();
    if !open.is_empty() {
        let far = residuals.iter().flat_map(|r| &r.1).map(|p| p.1).fold(lo, f64::max);
        let miss = |s: &[f64], tol: f64| -> Option<Vec<f64>> {
            let mut y = start.clone();
            for (i, s) in open.iter().zip(s) { y[*i] = *s; }
            let sols = if far > lo { follow(&y, lo, far, tol, &[]).ok().filter(|r| r.1.is_none())?.0 } else { vec![] };
            let at = |i: usize, t: f64| if t <= lo { Some(y[i]) } else { sols.iter().find(|s| t <= s.t_end()).or(sols.last())?.at(t.min(sols.last()?.t_end())).map(|v| v[i]) };
            residuals.iter().map(|(p, ps)| { let v: Option<Vec<f64>> = ps.iter().map(|(i, t)| at(*i, *t)).collect(); p.run(&v?).map(|v: Vec<f64>| v[0]).filter(|v| v.is_finite()) }).collect()
        };
        let size = |v: &[f64]| v.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let mut hit = None;
        'tries: for guess in [0.0, 1.0, -1.0, 3.0, -3.0, 10.0, -10.0, 0.3] {
            let mut s = vec![guess; open.len()];
            let Some(mut r) = miss(&s, 1e-10) else { continue };
            for _ in 0..40 {
                cx.spend(1000)?;
                if size(&r) < 1e-11 * (1.0 + size(&s)) { break; }
                let m = s.len();
                let mut a = vec![vec![0.0; m + 1]; m];
                for c in 0..m {
                    let h = 1e-6 * (1.0 + s[c].abs());
                    let mut u = s.clone();
                    u[c] += h;
                    let Some(q) = miss(&u, 1e-10) else { continue 'tries };
                    for i in 0..m { a[i][c] = (q[i] - r[i]) / h; }
                }
                for i in 0..m { a[i][m] = r[i]; }
                let Some(d) = gauss(a) else { break };
                let mut by = 1.0;
                loop {
                    let t: Vec<f64> = s.iter().zip(&d).map(|(s, d)| s - by * d).collect();
                    match miss(&t, 1e-10) { Some(q) if size(&q) < size(&r) * (1.0 - 0.1 * by) || size(&q) < 1e-12 => { s = t; r = q; break } _ => by /= 2.0 }
                    if by < 1e-6 { break; }
                }
                if by < 1e-6 { break; }
            }
            if size(&r) < 1e-7 * (1.0 + size(&s)) { hit = Some(s); break; }
        }
        let Some(s) = hit else { return cx.refuse(Kind::Undefined, "No starting values were found that lead to these conditions. That is no proof that there are none") };
        for (i, v) in open.iter().zip(s) { start[*i] = v; }
        if far > lo {
            cx.note("The starting values that lead to the conditions at the other end were found by trying and correcting. An equation that is not linear may have other solutions as well.");
        }
    }
    let (sols, ended) = match follow(&start, lo, hi, 1e-10, &blows) { Ok(r) => r, Err(r) => return failed(cx, r) };
    cx.spend(1)?;
    if let Some(t) = ended { cx.note(format!("It ends at {x} = {t}.")); }
    let mut rows: Vec<(f64, Vec<f64>, Vec<f64>)> = vec![];
    for s in &sols {
        for (i, w) in s.t.windows(2).enumerate() {
            for q in 0..4 {
                let t = w[0] + (w[1] - w[0]) * q as f64 / 4.0;
                rows.push((t, if q == 0 { s.y[i].clone() } else { s.at(t).unwrap_or(s.y[i].clone()) }, vec![]));
            }
        }
        rows.push((s.t_end(), s.y_end().to_vec(), vec![]));
    }
    // Two values at one place are a jump, and a hair apart
    for i in 1..rows.len() { if rows[i].0 <= rows[i - 1].0 { rows[i].0 = f64::from_bits(rows[i - 1].0.abs().to_bits().wrapping_add(if rows[i - 1].0 < 0.0 { u64::MAX } else { 1 })) * if rows[i - 1].0 < 0.0 { -1.0 } else { 1.0 }; if rows[i - 1].0 == 0.0 { rows[i].0 = 1e-300; } } }
    for i in 0..rows.len() {
        let (t, y) = (rows[i].0, rows[i].1.clone());
        let mut v = [&[t], &y[..]].concat();
        for (j, d) in &delays {
            let (u, k) = (t - d, index(*j, 0).unwrap());
            v.push(if u <= lo { history[*j].as_ref().and_then(|h| h.run(&[u])).map_or(f64::NAN, |v: Vec<f64>| v[0]) } else { sols.iter().find(|s| u <= s.t_end()).and_then(|s| s.at(u.max(s.t[0]))).map_or(f64::NAN, |v| v[k]) });
        }
        let Some(s) = p.run(&v).filter(|v: &Vec<f64>| v.iter().all(|v| v.is_finite())) else { return cx.refuse(Kind::Undefined, "The equation has no value on the way") };
        rows[i].2 = s;
    }
    let ts = Expr::reals(rows.iter().map(|r| r.0).collect());
    let range = Expr::list(vec![Expr::reals(vec![rows[0].0, rows[rows.len() - 1].0])]);
    let mut out = vec![];
    for (j, a) in asked.iter().enumerate() {
        let k = index(j, 0).unwrap();
        let column = |v: &dyn Fn(usize) -> f64| Expr::reals((0..rows.len()).map(v).collect());
        let g = Expr::call("InterpolatingFunction", vec![range.clone(), Expr::list(vec![Expr::str("Hermite"), ts.clone(), column(&|i| rows[i].1[k]), column(&|i| rows[i].2[k])])]);
        out.push(rule(a, &if a.is_atom() { g } else { Expr::apply(g, a.args().to_vec()) }));
    }
    Ok(Found::Weak(Expr::list(vec![Expr::list(out)]), Basis::Machine))
}
fn gauss(mut a: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let n = a.len();
    for k in 0..n {
        let p = (k..n).max_by(|i, j| a[*i][k].abs().total_cmp(&a[*j][k].abs()))?;
        if !(a[p][k].abs() > 1e-300) { return None; }
        a.swap(k, p);
        for i in 0..n { if i != k { let f = a[i][k] / a[k][k]; for j in k..=n { a[i][j] -= f * a[k][j]; } } }
    }
    Some((0..n).map(|k| a[k][n] / a[k][k]).collect())
}

// ---------- space by Chebyshev's points ----------
/// The points from `a` to `b` and the matrix that turns values there into slopes.
fn points(n: usize, a: f64, b: f64) -> (Vec<f64>, Mat) {
    let x: Vec<f64> = (0..=n).map(|k| -(std::f64::consts::PI * k as f64 / n as f64).cos()).collect();
    let c = |k: usize| if k == 0 || k == n { 2.0 } else { 1.0 } * if k % 2 == 0 { 1.0 } else { -1.0 };
    let mut d = Mat::from_fn(n + 1, n + 1, |i, j| if i == j { 0.0 } else { c(i) / c(j) / (x[i] - x[j]) * 2.0 / (b - a) });
    for i in 0..=n { d[(i, i)] = -(0..=n).map(|j| d[(i, j)]).sum::<f64>(); }
    (x.iter().map(|x| a + (b - a) * (x + 1.0) / 2.0).collect(), d)
}
fn product(a: &Mat, b: &Mat) -> Mat {
    Mat::from_fn(a.rows(), b.cols(), |i, j| (0..a.cols()).map(|k| a[(i, k)] * b[(k, j)]).sum())
}
/// The polynomial through values at Chebyshev's points.
pub fn between(xs: &[f64], v: &[f64], x: f64) -> f64 {
    let n = xs.len() - 1;
    let (mut p, mut q) = (0.0, 0.0);
    for k in 0..=n {
        if x == xs[k] { return v[k]; }
        let w = if k == 0 || k == n { 0.5 } else { 1.0 } * if k % 2 == 0 { 1.0 } else { -1.0 } / (x - xs[k]);
        p += w * v[k];
        q += w;
    }
    p / q
}
/// `u[x, t]` and its derivatives.
fn spot(t: &Expr, u: &Expr) -> Option<([usize; 2], [Expr; 2])> {
    let [p, q] = t.args() else { return None };
    if t.is_atom() { return None; }
    if t.head() == u { return Some(([0, 0], [p.clone(), q.clone()])); }
    let [i, j] = t.head().head().args_of("Derivative")? else { return None };
    (t.head().args() == std::slice::from_ref(u)).then_some(())?;
    Some(([usize::try_from(i.as_i64()?).ok()?, usize::try_from(j.as_i64()?).ok()?], [p.clone(), q.clone()]))
}
/// `D[u[x, t], x, x]`, which an equation keeps as it is written, as a derivative of `u` at a place.
fn slopes_of(t: &Expr, u: &Expr) -> Option<Expr> {
    let [f, by @ ..] = t.args_of("D")? else { return None };
    let (mut d, p) = spot(f, u)?;
    for v in by {
        let (v, n) = match v.args_if(sym::LIST) { Some([v, n]) => (v, usize::try_from(n.as_i64()?).ok()?), Some(_) => return None, None => (v, 1) };
        d[p.iter().position(|p| p == v)?] += n;
    }
    Some(Expr::apply(Expr::apply(Expr::call("Derivative", d.iter().map(|d| Expr::from(*d as i64)).collect()), vec![u.clone()]), p.to_vec()))
}
/// NDSolve[{equation, conditions}, u, {x, a, b}, {t, 0, T}] for one function of a place and the time.
pub fn partial(cx: &mut Cx, a: &[Expr]) -> F {
    let mut r = vec![];
    for s in &a[2..] { let Some([v, lo, hi]) = s.args_if(sym::LIST) else { return cx.refuse(Kind::Input, "Every variable needs a range such as {x, 0, 1}") }; let v = cx.value(v)?; unknown(cx, &v)?; let (Some(lo), Some(hi)) = (num(cx, lo)?, num(cx, hi)?) else { return cx.refuse(Kind::Input, "The ends of a range have to be numbers") }; if lo >= hi { return cx.refuse(Kind::Input, "A range has to go from a smaller number to a larger one"); } r.push((v, lo, hi)); }
    let [_, _] = &r[..] else { return cx.refuse(Kind::Unsupported, "Partial differential equations are followed here in one place and the time") };
    let asked = a[1].args_if(sym::LIST).map_or(a[1].clone(), |v| v.first().cloned().unwrap_or(a[1].clone()));
    let u = if asked.is_atom() { asked.clone() } else { asked.head().clone() };
    if u.as_sym().is_none_or(|s| cx.is_built_in(s)) { return cx.refuse(Kind::Input, format!("{} is no function that could be looked for", u.text(60).0)); }
    let raw = cx.value(&Expr::call("Assuming", vec![Expr::list(vec![]), a[0].clone()]))?;
    let raw = raw.rebuild_with(&|_| None, &mut |t| slopes_of(&t, &u).unwrap_or(t));
    let eqs = crate::within::parts(&raw);
    let sides: Option<Vec<Expr>> = eqs.iter().map(|q| q.args_if(sym::EQUAL).filter(|q| q.len() == 2).map(|q| minus(&q[0], &q[1]))).collect();
    let Some(sides) = sides else { return cx.refuse(Kind::Input, "NDSolve needs equations") };
    let spots = |e: &Expr| { let mut v = vec![]; e.visit(&mut |t| { if let Some(s) = spot(t, &u) { v.push(s); } true }); v };
    // The order of the arguments of u
    let Some(names) = sides.iter().flat_map(&spots).map(|s| s.1).find(|p| r.iter().all(|r| p.contains(&r.0))) else { return cx.refuse(Kind::Input, format!("{u} has to be a function of {} and {}", r[0].0, r[1].0)) };
    let inner = |e: &Expr| spots(e).iter().any(|s| s.1 == names);
    let (pde, conds): (Vec<Expr>, Vec<Expr>) = sides.into_iter().partition(inner);
    let [pde] = &pde[..] else { return cx.refuse(Kind::Unsupported, "One partial differential equation for one function can be followed here") };
    let range = |v: &Expr| r.iter().find(|r| r.0 == *v).unwrap().clone();
    // The time is the variable with starting values at its lower end only
    for time in [1usize, 0] {
        let place = 1 - time;
        let (t, x) = (range(&names[time]), range(&names[place]));
        let order = spots(pde).iter().map(|s| s.0[time]).max().unwrap_or(0);
        if order == 0 || order > 2 { continue; }
        let (mut starts, mut edges, mut fine) = (vec![None; order], vec![], true);
        for c in &conds {
            let s = spots(c);
            if s.iter().all(|s| s.1[place] == x.0) && !s.is_empty() {
                let [one] = &s[..] else { fine = false; break };
                let when = num(cx, &one.1[time])?;
                if when.is_none_or(|w| (w - t.1).abs() > 1e-12) || one.0[place] != 0 || one.0[time] >= order { fine = false; break; }
                let w = Expr::sym("\u{1}w");
                let e = c.rebuild_with(&|q| spot(q, &u).map(|_| w.clone()), &mut |q| q);
                let Some(v) = found(cx, "ww /. First[Solve[ee == 0, ww]]", &[("ww", &w), ("ee", &e)])? else { fine = false; break };
                starts[one.0[time]] = Some(v);
            } else if s.iter().all(|s| s.1[time] == t.0) && !s.is_empty() { edges.push(c.clone()); } else { fine = false; break; }
        }
        let Some(starts) = starts.into_iter().collect::<Option<Vec<Expr>>>().filter(|_| fine) else { continue };
        return lines(cx, pde, &u, &asked, time, &t, &x, &starts, &edges);
    }
    cx.refuse(Kind::Unsupported, "This equation is followed in time here: it needs the values at the start of one of the two variables, and conditions at both ends of the other")
}
type Range = (Expr, f64, f64);
/// The places, the steps in time, and the values and their slopes in time at every step.
type Lines = (Vec<f64>, Solution, Vec<Vec<f64>>, Vec<Vec<f64>>);
#[allow(clippy::too_many_arguments)]
fn lines(cx: &mut Cx, pde: &Expr, u: &Expr, asked: &Expr, time: usize, t: &Range, x: &Range, starts: &[Expr], edges: &[Expr]) -> F {
    let order = starts.len();
    let place = 1 - time;
    let name = |i: usize, j: usize| Expr::sym(&format!("\u{1}u{i}t{j}"));
    let top = name(0, order);
    let e = pde.rebuild_with(&|q| spot(q, u).map(|(d, _)| name(d[place], d[time])), &mut |q| q);
    let Some(f) = found(cx, "pp /. First[Solve[ee == 0, pp]]", &[("pp", &top), ("ee", &e)])?.filter(|f| !f.contains(&top)) else { return cx.refuse(Kind::Unsupported, "The equation does not give the highest derivative in time in one way") };
    let mut vars = vec![x.0.clone(), t.0.clone()];
    let mut high = 0;
    for i in 0..=4 { for j in 0..order { if f.contains(&name(i, j)) { if j > 0 && i > 0 { return cx.refuse(Kind::Unsupported, "Mixed derivatives are not followed here"); } high = high.max(i); } } }
    for i in 0..=high { vars.push(name(i, 0)); }
    if order == 2 { vars.push(name(0, 1)); }
    let p = match cx.compile(std::slice::from_ref(&f), &vars) { Ok(p) => p, Err(e) => return cx.refuse(Kind::Unsupported, format!("There are no decimals for {}", e.text(60).0)) };
    if high > 2 { return cx.refuse(Kind::Unsupported, "Only derivatives up to the second one in the place are followed here"); }
    // The edges: a linear condition with values and slopes at both ends
    let ends = |q: &Expr, cx: &mut Cx| -> R<Option<Expr>> {
        let mut bad = false;
        let mut at_ = vec![];
        q.visit(&mut |s| { if let Some((d, v)) = spot(s, u) { if d[time] > 0 || d[place] > 1 { bad = true; } at_.push((s.clone(), d[place], v[place].clone())); } true });
        let mut q = q.clone();
        for (s, d, v) in at_ {
            let Some(v) = num(cx, &v)? else { return Ok(None) };
            let side = if (v - x.1).abs() < 1e-9 * (1.0 + v.abs()) { 0 } else if (v - x.2).abs() < 1e-9 * (1.0 + v.abs()) { 1 } else { return Ok(None) };
            q = q.rebuild_with(&|w| (*w == s).then(|| Expr::sym(&format!("\u{1}e{side}{d}"))), &mut |w| w);
        }
        Ok((!bad).then_some(q))
    };
    let need = if high == 2 { 2 } else { high };
    let mut rows = vec![];
    for q in edges { let Some(q) = ends(q, cx)? else { return cx.refuse(Kind::Unsupported, "The conditions have to be about the values and the slopes at both ends of the range") }; rows.push(q); }
    let e = |side: usize, d: usize| Expr::sym(&format!("\u{1}e{side}{d}"));
    if rows.len() == 1 && need == 2 && rows[0].contains(&e(0, 0)) && rows[0].contains(&e(1, 0)) { rows.push(minus(&e(0, 1), &e(1, 1))); }
    if rows.len() != need { return cx.refuse(Kind::Input, format!("The equation needs {need} conditions at the ends of the range of {}, and there are {}", x.0, rows.len())); }
    let all = vec![t.0.clone(), e(0, 0), e(0, 1), e(1, 0), e(1, 1)];
    let edge = match cx.compile(&rows, &all) { Ok(p) => p, Err(e) => return cx.refuse(Kind::Unsupported, format!("There are no decimals for {}", e.text(60).0)) };
    let first = match cx.compile(starts, std::slice::from_ref(&x.0)) { Ok(p) => p, Err(e) => return cx.refuse(Kind::Unsupported, format!("There are no decimals for {}", e.text(60).0)) };
    let (t1, t2) = (t.1, t.2);
    let no = |why: &str| quod_numeric::Refusal { kind: quod_numeric::Kind::Undefined, why: why.into() };
    let run = |n: usize, cx: &mut Cx| -> R<Result<Lines, quod_numeric::Refusal>> {
        let (xs, d) = points(n, x.1, x.2);
        let d2 = product(&d, &d);
        // Which values at the ends are fixed by the conditions
        let mut fixed: Vec<usize> = vec![];
        if need == 2 { fixed = vec![0, n]; } else if need == 1 { fixed = vec![if edges.iter().any(|_| rows[0].contains(&e(0, 0)) || rows[0].contains(&e(0, 1))) { 0 } else { n }]; }
        let free: Vec<usize> = (0..=n).filter(|k| !fixed.contains(k)).collect();
        let m = free.len();
        let slope = |v: &[f64], i: usize| (0..=n).map(|k| d[(i, k)] * v[k]).sum::<f64>();
        let fill = |t: f64, y: &[f64]| -> Option<Vec<f64>> {
            let mut v = vec![0.0; n + 1];
            for (k, y) in free.iter().zip(y) { v[*k] = *y; }
            let off = |v: &[f64]| edge.run(&[t, v[0], slope(v, 0), v[n], slope(v, n)]).filter(|r: &Vec<f64>| r.iter().all(|r| r.is_finite()));
            let r = off(&v)?;
            let mut a = vec![vec![0.0; need + 1]; need];
            for (c, k) in fixed.iter().enumerate() { let mut w = v.clone(); w[*k] += 1.0; let q = off(&w)?; for i in 0..need { a[i][c] = q[i] - r[i]; } }
            for i in 0..need { a[i][need] = -r[i]; }
            for (k, s) in fixed.iter().zip(gauss(a)?) { v[*k] = s; }
            Some(v)
        };
        let rate = |t: f64, y: &[f64], out: &mut [f64]| {
            quod_num::work::spend((n * n) as u64 / 2 + p.len() as u64 * n as u64);
            let Some(v) = fill(t, &y[..m]) else { out.fill(f64::NAN); return };
            for (i, k) in free.iter().enumerate() {
                let mut at = vec![xs[*k], t, v[*k]];
                if high >= 1 { at.push(slope(&v, *k)); }
                if high >= 2 { at.push((0..=n).map(|j| d2[(*k, j)] * v[j]).sum()); }
                if order == 2 { at.push(y[m + i]); }
                let r = p.run(&at).map_or(f64::NAN, |v: Vec<f64>| v[0]);
                if order == 2 { out[i] = y[m + i]; out[m + i] = r; } else { out[i] = r; }
            }
        };
        let mut y0 = vec![0.0; m * order];
        for (i, k) in free.iter().enumerate() {
            let Some(v) = first.run(&[xs[*k]]) else { return Ok(Err(no("The values at the start are no numbers everywhere"))) };
            let v: Vec<f64> = v;
            for j in 0..order { y0[j * m + i] = v[j]; }
        }
        cx.spend(1)?;
        let s = match ode::solve(&rate, None, t.1, &y0, t.2, &[], &options(1e-8)) { Ok(s) => s, Err(r) => return Ok(Err(r)) };
        let mut rows = vec![];
        let mut slopes = vec![];
        for (t, y) in s.t.iter().zip(&s.y) {
            let mut r = vec![0.0; y.len()];
            rate(*t, y, &mut r);
            let h = (t2 - t1) * 1e-5;
            let near = |h: f64| fill(t + h, &y[..m].iter().zip(&r).map(|(y, r)| y + h * r).collect::<Vec<_>>());
            let (Some(v), Some(p), Some(q)) = (fill(*t, &y[..m]), near(-h), near(h)) else { return Ok(Err(no("The conditions at the ends cannot be satisfied on the way"))) };
            slopes.push(p.iter().zip(&q).map(|(p, q)| (q - p) / (2.0 * h)).collect());
            rows.push(v);
        }
        Ok(Ok((xs, s, rows, slopes)))
    };
    let (coarse, fine) = match (run(18, cx)?, run(26, cx)?) { (Ok(a), Ok(b)) => (a, b), (_, Err(r)) | (Err(r), _) => return failed(cx, r) };
    if fine.1.end != End::Reached { return cx.refuse(Kind::Budget, format!("The solution could only be followed up to {} = {}", t.0, fine.1.t_end())); }
    // Both answers at a few places
    let big = fine.2.iter().flatten().fold(1e-9f64, |m, v| m.max(v.abs()));
    let value = |s: &Lines, x: f64| between(&s.0, &s.2[s.2.len() - 1], x);
    let mut off = 0.0f64;
    for k in 0..=12 {
        let p = x.1 + (x.2 - x.1) * (k as f64 + 0.3) / 12.8;
        off = off.max((value(&fine, p) - value(&coarse, p)).abs());
    }
    if !(off <= 0.02 * big) { return cx.refuse(Kind::Unsupported, "Two computations with different numbers of points do not agree. The function may be too steep or have a jump, which these points do not follow"); }
    cx.note(format!("With 27 points in {} and with 19 the values at the end differ by at most {:.0e}.", x.0, off.max(1e-10 * big)));
    let (xs, s, v, w) = fine;
    let table = |v: &[Vec<f64>]| Expr::list(v.iter().map(|r| Expr::reals(r.clone())).collect());
    let (rx, rt) = (Expr::reals(vec![x.1, x.2]), Expr::reals(vec![t.1, t.2]));
    let range = Expr::list(if time == 1 { vec![rx, rt] } else { vec![rt, rx] });
    let g = Expr::call("InterpolatingFunction", vec![range, Expr::list(vec![Expr::str("Lines"), Expr::from(time as i64), Expr::reals(xs), Expr::reals(s.t.clone()), table(&v), table(&w)])]);
    Ok(Found::Weak(Expr::list(vec![Expr::list(vec![rule(asked, &if asked.is_atom() { g } else { Expr::apply(g, asked.args().to_vec()) })])]), Basis::Machine))
}

// ---------- eigenvalues of an operator ----------
/// NDEigenvalues[{operator, conditions}, u[x], {x, a, b}, n]: the n eigenvalues that are smallest in size.
pub fn eigenvalues(cx: &mut Cx, a: &[Expr]) -> F {
    let Some([x, lo, hi]) = a[2].args_if(sym::LIST) else { return cx.refuse(Kind::Input, "NDEigenvalues needs a range such as {x, 0, Pi}") };
    unknown(cx, x)?;
    let (Some(lo), Some(hi)) = (num(cx, lo)?, num(cx, hi)?) else { return cx.refuse(Kind::Input, "The ends of the range have to be numbers") };
    let Some(n) = a[3].as_i64().filter(|n| (1..=20).contains(n)) else { return cx.refuse(Kind::Input, "The number of eigenvalues is a whole number from 1 to 20 here") };
    let u = if a[1].is_atom() { a[1].clone() } else { a[1].head().clone() };
    if lo >= hi || u.as_sym().is_none() { return cx.refuse(Kind::Input, "Write NDEigenvalues[operator, u[x], {x, a, b}, n]"); }
    let parts = a[0].args_if(sym::LIST).map_or(vec![a[0].clone()], |v| v.to_vec());
    let op = cx.value(&parts[0])?;
    let ys = [u.clone()];
    let name = |k: usize| Expr::sym(&format!("\u{1}y{k}"));
    let mut wrong = false;
    let e = op.rebuild_with(&|_| None, &mut |t| match place(&t, &ys) { Some((_, k, p)) if p == *x && k <= 2 => name(k), Some(_) => { wrong = true; t } None => t });
    let mut c = vec![];
    for k in 0..3 { let Some(d) = found(cx, "D[ee, yy]", &[("ee", &e), ("yy", &name(k))])? else { return Ok(Found::Nothing) }; c.push(d); }
    let zero = (0..3).fold(e.clone(), |e, k| at(&e, &name(k), &Expr::from(0)));
    if wrong || (0..3).any(|k| c.iter().any(|c| c.contains(&name(k)))) || !cx.value(&zero)?.is_int(0) || c[2].is_int(0) { return cx.refuse(Kind::Unsupported, format!("The operator has to be linear in {u}, with derivatives up to the second one")); }
    let p = match cx.compile(&c, std::slice::from_ref(x)) { Ok(p) => p, Err(e) => return cx.refuse(Kind::Unsupported, format!("There are no decimals for {}", e.text(60).0)) };
    // u == 0 or, where nothing is said, a slope of 0
    let mut zero = [false, false];
    for q in &parts[1..] {
        let Some([q, when]) = q.args_of("DirichletCondition") else { return cx.refuse(Kind::Unsupported, format!("{} is no condition that is known here: DirichletCondition[u[x] == 0, True] is", q.text(60).0)) };
        if q.args_if(sym::EQUAL).is_none_or(|v| place(&v[0], &ys).is_none() || !v[1].is_int(0)) { return cx.refuse(Kind::Unsupported, "For eigenvalues the value at the ends has to be 0"); }
        for (i, e) in [lo, hi].iter().enumerate() {
            let w = at(when, x, &Expr::real(*e));
            let w = match w.args_if(sym::EQUAL) { Some([l, r]) => match (num(cx, l)?, num(cx, r)?) { (Some(l), Some(r)) => (l - r).abs() < 1e-9 * (1.0 + l.abs()), _ => false }, _ => cx.value(&w)?.is(sym::TRUE) };
            zero[i] |= w;
        }
    }
    let solve = |m: usize| -> quod_numeric::R<Option<Vec<quod_numeric::C64>>> {
        let (xs, d) = points(m, lo, hi);
        let d2 = product(&d, &d);
        let Some(k) = xs.iter().map(|x| p.run(&[*x]).filter(|v: &Vec<f64>| v.iter().all(|v| v.is_finite()))).collect::<Option<Vec<Vec<f64>>>>() else { return Ok(None) };
        let full = Mat::from_fn(m + 1, m + 1, |i, j| k[i][2] * d2[(i, j)] + k[i][1] * d[(i, j)] + if i == j { k[i][0] } else { 0.0 });
        let row = |side: usize, j: usize| { let i = side * m; if zero[side] { f64::from(i == j) } else { d[(i, j)] } };
        // Both values at the ends by those inside
        let det = row(0, 0) * row(1, m) - row(0, m) * row(1, 0);
        let end = |side: usize, j: usize| { let (p, q) = (-row(0, j), -row(1, j)); if side == 0 { (p * row(1, m) - row(0, m) * q) / det } else { (row(0, 0) * q - p * row(1, 0)) / det } };
        let a = Mat::from_fn(m - 1, m - 1, |i, j| full[(i + 1, j + 1)] + full[(i + 1, 0)] * end(0, j + 1) + full[(i + 1, m)] * end(1, j + 1));
        let mut v = quod_numeric::eig::eigvals(&a)?;
        v.sort_by(|a, b| a.re.hypot(a.im).total_cmp(&b.re.hypot(b.im)).then(a.im.total_cmp(&b.im)));
        Ok(Some(v))
    };
    cx.spend(40_000_000)?;
    let (v, w) = match (solve(48), solve(64)) { (Ok(Some(a)), Ok(Some(b))) => (a, b), (Err(r), _) | (_, Err(r)) => return failed(cx, r), _ => return cx.refuse(Kind::Undefined, "The operator has no value at some place of the range") };
    let n = n as usize;
    let big = w[n - 1].re.hypot(w[n - 1].im).max(1.0);
    if v[..n].iter().zip(&w[..n]).any(|(a, b)| (a.re - b.re).hypot(a.im - b.im) > 1e-5 * big) { return cx.refuse(Kind::Unsupported, "Two computations with different numbers of points do not agree, so these eigenvalues are not known"); }
    cx.note("Polynomials through 65 and through 49 points give the same eigenvalues.");
    let tidy = |x: f64| format!("{:.11e}", x).parse::<f64>().unwrap_or(x);
    Ok(Found::Weak(Expr::list(w[..n].iter().map(|z| if z.im.abs() < 1e-7 * big { Expr::real(if z.re.abs() < 1e-8 * big { 0.0 } else { tidy(z.re) }) } else { Expr::complex(tidy(z.re), tidy(z.im)) }).collect()), Basis::Machine))
}

// ---------- splines and best points of convex problems ----------
/// BSplineFunction[points][t]: the curve with these control points, from the first to the last.
pub fn spline(cx: &mut Cx, head: &Expr, a: &[Expr]) -> R<quod_kernel::Out> {
    use quod_kernel::Out;
    let (Some([ps, opts @ ..]), [t]) = (head.args_of("BSplineFunction"), a) else { return Ok(Out::Same) };
    let Some(ps) = crate::decimals::elements(ps).filter(|p| p.len() > 1) else { return cx.refuse(Kind::Input, "BSplineFunction needs a list of at least two points") };
    let mut degree = 3.min(ps.len() - 1);
    for o in opts {
        match o.args_if(sym::RULE) { Some([n, v]) if n.is_sym("SplineDegree") && v.as_i64().is_some_and(|v| v >= 1 && (v as usize) < ps.len()) => degree = v.as_i64().unwrap() as usize, Some([n, v]) if n.is_sym("SplineClosed") && v.is(sym::FALSE) => {}, _ => return cx.refuse(Kind::Unsupported, format!("BSplineFunction does not know what to do with {}", o.text(60).0)) }
    }
    if let Some(v) = crate::decimals::elements(t) { return Ok(Out::Eval(Expr::list(v.into_iter().map(|t| Expr::apply(head.clone(), vec![t])).collect()))); }
    let Some(u) = crate::decimals::exactly(t) else { return Ok(Out::Same) };
    let (zero, one) = (quod_num::Rat::zero(), quod_num::Rat::from(1));
    if u < zero || u > one { return cx.refuse(Kind::Undefined, "The curve runs from 0 to 1"); }
    let plain = ps[0].is_list();
    let rows: Option<Vec<Vec<quod_num::Rat>>> = ps.iter().map(|p| match crate::decimals::elements(p) { Some(v) => v.iter().map(crate::decimals::exactly).collect(), None => Some(vec![crate::decimals::exactly(p)?]) }).collect();
    let Some(rows) = rows.filter(|r| r.iter().all(|p| p.len() == r[0].len())) else { return Ok(Out::Same) };
    // The knots: the ends as often as the degree asks, and equal steps between them
    let n = rows.len();
    let inner = (n - degree) as i64;
    let knot = |i: usize| if i <= degree { zero.clone() } else if i >= n { one.clone() } else { quod_num::Rat::frac((i - degree) as i64, inner) };
    let k = (degree..n).rev().find(|k| knot(*k) <= u).unwrap_or(degree);
    let mut d: Vec<Vec<quod_num::Rat>> = (0..=degree).map(|j| rows[j + k - degree].clone()).collect();
    for r in 1..=degree {
        for j in (r..=degree).rev() {
            let (l, h) = (knot(j + k - degree), knot(j + 1 + k - r));
            let w = &(&u - &l) / &(&h - &l);
            d[j] = (0..d[j].len()).map(|i| &(&(&one - &w) * &d[j - 1][i]) + &(&w * &d[j][i])).collect();
        }
    }
    let exact = [t, &head.args()[0]].iter().all(|e| e.flags() & quod_expr::flag::INEXACT == 0);
    if !exact { cx.machine(); }
    let v: Vec<Expr> = d[degree].iter().map(|v| if exact { Expr::rat(v.clone()) } else { Expr::real(v.to_f64()) }).collect();
    Ok(Out::Done(if plain { Expr::list(v) } else { v[0].clone() }))
}
/// The ranges of cones as plain inequalities.
fn cone(cx: &mut Cx, q: &Expr) -> R<Option<Vec<Expr>>> {
    let (h, a) = (q.head_name().unwrap_or("").to_string(), q.args());
    if !matches!(&h[..], "VectorGreaterEqual" | "VectorLessEqual" | "VectorGreater" | "VectorLess") { return Ok(Some(vec![q.clone()])); }
    let (pair, kind) = match a { [p, k @ ..] => (p.args_if(sym::LIST).unwrap_or_default(), k.first()), _ => return Ok(None) };
    let [l, r] = pair else { return Ok(None) };
    let up = h.starts_with("VectorGreater");
    let Some(d) = cx.glance(&if up { minus(l, r) } else { minus(r, l) }, 2_000_000)?.and_then(|d| crate::decimals::elements(&d)) else { return Ok(None) };
    let at_least = |e: Expr| Expr::fn2(sym::GREATER_EQUAL, e, Expr::from(0));
    Ok(match kind.and_then(|k| k.args_if(sym::LIST)).and_then(|k| k.first()).or(kind).and_then(|k| k.as_str()) {
        None => Some(d.into_iter().map(at_least).collect()),
        Some("NormCone") => { let (t, v) = d.split_last().unwrap(); Some(vec![at_least(t.clone()), at_least(minus(&put("tt^2", &[("tt", t)]), &Expr::of(sym::PLUS, v.iter().map(|v| put("vv^2", &[("vv", v)])).collect())))]) }
        Some("SemidefiniteCone") => {
            let n = d.len();
            if n > 5 { return Ok(None); }
            let m: Option<Vec<Vec<Expr>>> = d.iter().map(crate::decimals::elements).collect();
            let Some(m) = m.filter(|m| m.iter().all(|r| r.len() == n)) else { return Ok(None) };
            // A symmetric matrix has no negative eigenvalue if no minor on its diagonal is negative
            let mut out = vec![];
            for s in 1..1usize << n {
                let k: Vec<usize> = (0..n).filter(|i| s >> i & 1 == 1).collect();
                let part = Expr::list(k.iter().map(|i| Expr::list(k.iter().map(|j| m[*i][*j].clone()).collect())).collect());
                let Some(v) = found(cx, "Expand[Det[mm]]", &[("mm", &part)])? else { return Ok(None) };
                if v.as_rat().is_none() || v.as_rat().unwrap().is_neg() { out.push(at_least(v)); }
            }
            Some(out)
        }
        _ => None,
    })
}
/// QuadraticOptimization and its like: the point that is best under the conditions, as rules.
pub fn best(cx: &mut Cx, a: &[Expr], name: &str) -> F {
    let xs: Vec<Expr> = a[2].args_if(sym::LIST).map_or(vec![a[2].clone()], |v| v.to_vec()).iter().map(|x| x.args_if(sym::ELEMENT).map_or(x.clone(), |v| v[0].clone())).collect();
    xs.iter().try_for_each(|x| unknown(cx, x))?;
    let list = Expr::list(xs.clone());
    let f = cx.value(&a[0])?;
    let mut cons = vec![];
    for q in crate::within::parts(&cx.value(&a[1])?) { match cone(cx, &q)? { Some(v) => cons.extend(v), None => return cx.refuse(Kind::Unsupported, format!("{} is no condition that is known here", q.text(60).0)) } }
    let form = |cx: &mut Cx, e: &Expr| cx.glance(&put("If[And @@ (PolynomialQ[ee, #] & /@ vv), Exponent[ee /. Thread[vv -> zz vv], zz], 99]", &[("ee", e), ("vv", &list), ("zz", &Expr::sym("\u{1}z"))]), 20_000_000);
    let top = form(cx, &f)?.and_then(|d| d.as_i64()).unwrap_or(0);
    if name == "LinearOptimization" && top > 1 || name == "QuadraticOptimization" && top > 2 { return cx.refuse(Kind::Input, format!("{name} needs a formula of degree {}", if name == "LinearOptimization" { 1 } else { 2 })); }
    // What is convex has one best value, so a low point next to which nothing is lower is the lowest
    if let Some(h) = found(cx, "D[ff, {vv, 2}]", &[("ff", &f), ("vv", &list)])? {
        for k in 0..12 {
            let place: Vec<Expr> = xs.iter().enumerate().map(|(i, _)| Expr::real(((k * 7 + i * 5 + 3) as f64 * 0.618_034).fract() * 4.0 - 1.2)).collect();
            let at_ = xs.iter().zip(&place).fold(h.clone(), |h, (x, v)| at(&h, x, v));
            let low = cx.glance(&put("Min[Eigenvalues[N[hh]]]", &[("hh", &at_)]), 5_000_000)?.as_ref().and_then(quod_engine::numeric::real);
            if low.is_some_and(|l| l < -1e-9) { return cx.refuse(Kind::Unsupported, format!("This is no convex problem: the formula bends downwards, so there may be several low points. {} is for that", "NMinimize")); }
        }
    }
    let all = Expr::list([vec![f.clone()], cons.clone()].concat());
    let exact = all.flags() & quod_expr::flag::INEXACT == 0;
    let w = &[("aa", &all), ("vv", &list)];
    let mut r = if exact { found(cx, "Minimize[aa, vv]", w)? } else { None };
    let whole = r.as_ref().and_then(|r| r.args_if(sym::LIST)).is_some_and(|r| r.len() == 2 && r[1].len() == xs.len());
    if !whole { r = Some(cx.value(&put("NMinimize[aa, vv]", w))?); }
    let Some([v, at_]) = r.as_ref().and_then(|r| r.args_if(sym::LIST)).filter(|r| r.len() == 2 && r[1].is_list()) else { return cx.refuse(Kind::Undefined, "No best point was found") };
    Ok(Found::Weak(match a.get(3).map(|p| p.as_str()) {
        None | Some(Some("PrimalMinimizerRules")) => at_.clone(),
        Some(Some("PrimalMinimumValue")) => v.clone(),
        Some(Some("PrimalMinimizer")) => Expr::list(at_.args().iter().filter_map(|r| r.args_if(sym::RULE)).map(|r| r[1].clone()).collect()),
        _ => return cx.refuse(Kind::Unsupported, format!("{name} gives \"PrimalMinimizerRules\", \"PrimalMinimumValue\" and \"PrimalMinimizer\"")),
    }, if whole { Basis::Certified } else { Basis::Machine }))
}
/// The value of what `partial` found at a place and a time.
pub fn sheet(cx: &mut Cx, d: &Expr, a: &[Expr]) -> R<quod_kernel::Out> {
    use quod_kernel::Out;
    let Some([kind, time, xs, ts, rows, slopes]) = d.args_if(sym::LIST) else { return Ok(Out::Same) };
    let (Some("Lines"), Some(time @ 0..=1), [p, q]) = (kind.as_str(), time.as_i64(), a) else { return Ok(Out::Same) };
    let (Some(p), Some(q)) = (num(cx, p)?, num(cx, q)?) else { return Ok(Out::Same) };
    let (x, t) = if time == 1 { (p, q) } else { (q, p) };
    let of = |v: &Expr, k: usize| v.at(k).as_ref().and_then(quod_engine::numeric::real);
    let all = |v: &Expr| -> Option<Vec<f64>> { (0..v.len()).map(|k| of(v, k)).collect() };
    let (n, m) = (xs.len(), ts.len());
    if n < 2 || m < 2 { return Ok(Out::Same); }
    let (Some(x0), Some(x1), Some(t0), Some(t1)) = (of(xs, 0), of(xs, n - 1), of(ts, 0), of(ts, m - 1)) else { return Ok(Out::Same) };
    if !(x0..=x1).contains(&x) || !(t0..=t1).contains(&t) { return cx.refuse(Kind::Undefined, format!("The solution is known from {x0} to {x1} and from {t0} to {t1}")); }
    let (mut lo, mut hi) = (0, m - 1);
    while hi - lo > 1 { let mid = (lo + hi) / 2; if of(ts, mid).is_some_and(|x| x <= t) { lo = mid } else { hi = mid } }
    let row = |v: &Expr, k: usize| v.at(k).as_ref().and_then(all).map(|v| v.to_vec());
    let (Some(at_), Some(a), Some(b), Some(da), Some(db), Some(l), Some(r)) = (all(xs), row(rows, lo), row(rows, hi), row(slopes, lo), row(slopes, hi), of(ts, lo), of(ts, hi)) else { return Ok(Out::Same) };
    cx.spend(8 * n as u64)?;
    let (h, w) = (r - l, (t - l) / (r - l));
    let v: Vec<f64> = (0..n).map(|i| a[i] * (1.0 + 2.0 * w) * (1.0 - w) * (1.0 - w) + b[i] * w * w * (3.0 - 2.0 * w) + h * w * (1.0 - w) * (da[i] * (1.0 - w) - db[i] * w)).collect();
    cx.machine();
    Ok(Out::Done(Expr::real(between(&at_, &v, x))))
}
/// ListInterpolation[{v1, ...}, {{a, b}}]: the values stand at equal distances from a to b, or at 1, 2, ...
pub fn evenly(cx: &mut Cx, a: &[Expr]) -> F {
    let Some(v) = crate::decimals::elements(&a[0]).filter(|v| v.len() > 1) else { return Ok(Found::Nothing) };
    if v.iter().any(|v| v.is_list()) { return cx.refuse(Kind::Unsupported, "ListInterpolation works with one row of values here"); }
    let options = a[1..].iter().filter(|o| o.args_if(sym::RULE).is_some()).cloned();
    let ends = a.get(1).filter(|e| e.is_list()).map(|e| match e.args_if(sym::LIST) { Some([one]) if one.is_list() => one.clone(), _ => e.clone() });
    let n = v.len();
    let points = match &ends {
        None => a[0].clone(),
        Some(e) => { let Some([l, r]) = e.args_if(sym::LIST) else { return cx.refuse(Kind::Input, "The place of the values is a range such as {{0, 1}}") }; Expr::list(v.iter().enumerate().map(|(i, v)| Expr::list(vec![put("ll + ii (rr - ll)", &[("ll", l), ("rr", r), ("ii", &Expr::rat(quod_num::Rat::frac(i as i64, n as i64 - 1)))]), v.clone()])).collect()) }
    };
    Ok(Found::Again(Expr::call("Interpolation", std::iter::once(points).chain(options).collect())))
}
const fn f(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    Function::new(name, usage).args(lo, hi)
}
pub const FUNCTIONS: &[Function] = &[
    f("NDEigenvalues", "NDEigenvalues[{-u''[x], DirichletCondition[u[x] == 0, True]}, u[x], {x, 0, Pi}, n] are the n smallest eigenvalues of a differential operator", 4, 4).attrs(HOLD_ALL).search(eigenvalues, claims::never).examples(&[("Round[NDEigenvalues[{-u''[x],DirichletCondition[u[x]==0,True]},u[x],{x,0,Pi},3]]", "{1,4,9}")]),
    f("ListInterpolation", "ListInterpolation[{v1, v2, ...}] goes through values at 1, 2, ...; with {{a, b}} at equal distances from a to b", 1, 3).search(evenly, claims::never).examples(&[("ListInterpolation[{1,4,9,16,25}][5/2]", "25/4"), ("ListInterpolation[{0,1,4},{{0,1}}][1/4]", "1/4")]),
    f("BSplineFunction", "BSplineFunction[{p1, p2, ...}] is the smooth curve with these control points, for 0 to 1", 1, 3).on_head(spline).examples(&[("BSplineFunction[{{0,0},{1,3},{3,3},{4,0}}][1/2]", "{2,9/4}")]),
    f("LinearOptimization", "LinearOptimization[f, conditions, {x, y}] is the best point of a linear problem", 3, 4).search(|cx, a| best(cx, a, "LinearOptimization"), claims::never).examples(&[("LinearOptimization[x+y,{x+2y>=3,x>=0,y>=0},{x,y}]", "{x->0,y->3/2}")]),
    f("QuadraticOptimization", "QuadraticOptimization[f, conditions, {x, y}] is the lowest point of a formula of degree 2 under linear conditions", 3, 4).search(|cx, a| best(cx, a, "QuadraticOptimization"), claims::never).examples(&[("QuadraticOptimization[x^2+y^2,{x+y>=2},{x,y}]", "{x->1,y->1}")]),
    f("ConvexOptimization", "ConvexOptimization[f, conditions, {x, y}] is the lowest point of a convex problem", 3, 4).search(|cx, a| best(cx, a, "ConvexOptimization"), claims::never).examples(&[("ConvexOptimization[x^4+y^2,{x>=1},{x,y}]", "{x->1,y->0}")]),
    f("ConicOptimization", "ConicOptimization[f, conditions, {x, y}] is the lowest point of a linear formula under conditions with cones", 3, 4).search(|cx, a| best(cx, a, "ConicOptimization"), claims::never).examples(&[("Round[x+y/.ConicOptimization[x+y,{VectorGreaterEqual[{{x,y,1},0},{\"NormCone\",3}]},{x,y}],1/1000]", "-707/500")]),
    f("SemidefiniteOptimization", "SemidefiniteOptimization[f, conditions, {x, y}] is the lowest point where a symmetric matrix has no negative eigenvalue", 3, 4).search(|cx, a| best(cx, a, "SemidefiniteOptimization"), claims::never).examples(&[("SemidefiniteOptimization[x+y,{VectorGreaterEqual[{{{x,2},{2,y}},0},{\"SemidefiniteCone\",2}]},{x,y}]", "{x->2,y->2}")]),
];
