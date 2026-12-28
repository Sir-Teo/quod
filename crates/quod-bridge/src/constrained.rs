//! The least value of a function under conditions: a linear program where all is linear, otherwise searches from several
//! places with multipliers (Nocedal & Wright, Numerical Optimization, chapter 17). What such a search finds satisfies the
//! conditions and has no way down next to it; that there is nothing lower elsewhere is said to be open.
use crate::decimals::{failed, run};
use quod_expr::{sym, Expr};
use quod_kernel::{Basis, Cx, Kind, Stop};
use quod_num::Rat;
use quod_numeric::prog::Program;
use quod_numeric::{ask, lp, opt};

/// `lower <= 0`, or `== 0`, one for each link of a chain.
struct Conditions {
    each: Vec<(Expr, Expr, Expr)>,
    whole: Vec<Expr>,
}
fn read(cx: &mut Cx, all: &[Expr]) -> Result<Conditions, Stop> {
    let mut c = Conditions { each: vec![], whole: vec![] };
    let mut open: Vec<Expr> = all.iter().rev().cloned().collect();
    while let Some(e) = open.pop() {
        let a = e.args();
        let mut link = |l: &Expr, op: &Expr, r: &Expr| {
            let known = op.as_sym().is_some_and(|s| matches!(s.name(), "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal"));
            c.each.push((l.clone(), op.clone(), r.clone()));
            known
        };
        let fine = match e.head_name() {
            _ if e.is(sym::TRUE) => true,
            _ if e.is(sym::FALSE) => return cx.refuse(Kind::Undefined, "No point satisfies all conditions"),
            Some("And" | "List") => {
                open.extend(a.iter().rev().cloned());
                true
            }
            Some("Element") if a.len() == 2 && a[1].is_sym("Integers") => {
                c.whole.extend(if matches!(a[0].head_name(), Some("Alternatives" | "List")) { a[0].args().to_vec() } else { vec![a[0].clone()] });
                true
            }
            Some("Element") if a.len() == 2 && a[1].is(sym::REALS) => true,
            Some("Inequality") if a.len() % 2 == 1 => a.windows(3).step_by(2).all(|w| link(&w[0], &w[1], &w[2])),
            Some(h) if a.len() > 1 => {
                let op = Expr::sym(h);
                a.windows(2).all(|w| link(&w[0], &op, &w[1]))
            }
            _ => false,
        };
        if !fine {
            return cx.refuse(Kind::Unsupported, format!("{} is no condition with <=, >=, <, > or ==", e.text(60).0));
        }
    }
    Ok(c)
}
/// The least value of `f`, where it is, and how certain that is.
pub fn least(cx: &mut Cx, f: &Expr, conditions: &[Expr], xs: &[Expr], start: Option<&[f64]>) -> Result<(f64, Vec<f64>, Basis), Stop> {
    let c = read(cx, conditions)?;
    let line = |e: &Expr| ask::linear_form(e, xs).is_ok();
    if line(f) && c.each.iter().all(|(l, _, r)| line(l) && line(r)) {
        return linear(cx, f, &c, xs);
    }
    let less = |a: &Expr, b: &Expr| Expr::fn2(sym::PLUS, a.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), b.clone()));
    let up = |op: &Expr| matches!(op.as_sym().map(|s| s.name()), Some("Greater" | "GreaterEqual"));
    let equal: Vec<bool> = c.each.iter().map(|c| c.1.is(sym::EQUAL)).collect();
    let all: Vec<Expr> = std::iter::once(f.clone()).chain(c.each.iter().map(|(l, op, r)| if up(op) { less(r, l) } else { less(l, r) })).collect();
    let p = match Program::compile(&all, xs) {
        Ok(p) => p,
        Err(r) => return failed(cx, r),
    };
    // Bounds of single variables say where to look
    let mut range = vec![(f64::NEG_INFINITY, f64::INFINITY); xs.len()];
    for (g, _) in all[1..].iter().zip(&equal) {
        if let Ok((a, b)) = ask::linear_form(g, xs) {
            let mut one = (0..xs.len()).filter(|k| !a[*k].is_zero());
            if let (Some(k), None) = (one.next(), one.next()) {
                let v = (&-b / &a[k]).to_f64();
                if a[k].is_neg() { range[k].0 = range[k].0.max(v) } else { range[k].1 = range[k].1.min(v) }
            }
        }
    }
    if !c.whole.is_empty() {
        return whole(cx, &p, &equal, &range, c.whole.len() == xs.len() && c.whole.iter().all(|w| xs.contains(w)));
    }
    let inside = |k: usize, s: f64| match range[k] {
        (l, h) if l.is_finite() && h.is_finite() => l + (h - l) * (0.5 + s / 14.0),
        (l, _) if l.is_finite() => l + s.abs(),
        (_, h) if h.is_finite() => h - s.abs(),
        _ => s,
    };
    let starts = match start {
        Some(s) => vec![s.to_vec()],
        None => [0.1, 1.0, -1.3, 4.7, -6.1].iter().map(|s| (0..xs.len()).map(|k| inside(k, s * (1.0 + 0.37 * k as f64).min(1.1))).collect()).collect(),
    };
    let (mut best, mut why): (Option<(f64, Vec<f64>)>, _) = (None, None);
    for s in &starts {
        cx.spend(4_000_000)?;
        match search(&p, &equal, s) {
            Ok(Some((v, x))) if best.as_ref().is_none_or(|b| v < b.0) => best = Some((v, x)),
            Ok(_) => {}
            Err(r) => why = Some(r),
        }
    }
    let Some((v, x)) = best else {
        return match why {
            Some(r) => failed(cx, r),
            None => cx.refuse(Kind::Undefined, "No point was found that satisfies all conditions. That is no proof that there is none"),
        };
    };
    let at = p.eval(&x);
    if c.each.iter().zip(&at[1..]).any(|((_, op, _), g)| matches!(op.as_sym().map(|s| s.name()), Some("Less" | "Greater")) && g.abs() < 1e-9) {
        cx.note("This is at the edge of the range, which the conditions leave out: values as near to it as one likes occur, and it itself may not.");
    }
    cx.note(if start.is_some() { "Next to this point there is nothing better that satisfies the conditions. Elsewhere there may be." } else { "The best of several searches from different places. That there is nothing better elsewhere is not known." });
    Ok((v, x, Basis::Machine))
}
fn linear(cx: &mut Cx, f: &Expr, c: &Conditions, xs: &[Expr]) -> Result<(f64, Vec<f64>, Basis), Stop> {
    let all: Vec<Expr> = c.each.iter().map(|(l, op, r)| Expr::fn2(op.as_sym().unwrap(), l.clone(), r.clone())).collect();
    let r = run(cx, 1_000_000, || ask::linear_program(f, false, &all, xs, &c.whole))?;
    cx.spend(r.solved.work as u64)?;
    if r.not_attained {
        cx.note("This is at the edge of the range, which the conditions leave out: values as near to it as one likes occur, but it itself does not.");
    }
    match r.solved.outcome {
        lp::Outcome::Optimal { x, value, unique, .. } => {
            if !unique {
                cx.note("Other points may be equally good.");
            }
            Ok((value.to_f64(), x.iter().map(Rat::to_f64).collect(), Basis::Certified))
        }
        lp::Outcome::Infeasible { .. } => cx.refuse(Kind::Undefined, "No point satisfies all conditions"),
        lp::Outcome::Unbounded { .. } => cx.refuse(Kind::Undefined, "There is no best value: it can be improved as far as one likes"),
    }
}
/// How far a point is from the conditions, measured by the size of the numbers in them.
fn off(v: &[f64], equal: &[bool]) -> f64 {
    v[1..].iter().zip(equal).fold(0.0, |m: f64, (g, e)| if g.is_nan() { f64::INFINITY } else { m.max(if *e { g.abs() } else { *g }) })
}
/// Whole numbers in a bounded range are tried one by one.
fn whole(cx: &mut Cx, p: &Program, equal: &[bool], range: &[(f64, f64)], all: bool) -> Result<(f64, Vec<f64>, Basis), Stop> {
    let count = range.iter().map(|(l, h)| (h.floor() - l.ceil() + 1.0).max(0.0)).product::<f64>();
    if !all || !(count <= 2e6) {
        return cx.refuse(Kind::Unsupported, "With whole numbers and a formula that is not linear, every variable has to be a whole number between two bounds, and there may be 2 million points at most");
    }
    cx.spend(count as u64 * 4 * p.n_outputs() as u64)?;
    let first: Vec<f64> = range.iter().map(|r| r.0.ceil()).collect();
    let (mut x, mut best): (Vec<f64>, Option<(f64, Vec<f64>)>) = (first.clone(), None);
    for n in 0..count as u64 {
        if n % 4096 == 0 {
            cx.spend(1)?;
        }
        let v = p.eval(&x);
        if v[0].is_finite() && off(&v, equal) <= 1e-12 * x.iter().fold(1.0, |m: f64, x| m.max(x.abs())) && best.as_ref().is_none_or(|b| v[0] < b.0) {
            best = Some((v[0], x.clone()));
        }
        for k in 0..x.len() {
            x[k] += 1.0;
            if x[k] <= range[k].1 {
                break;
            }
            x[k] = first[k];
        }
    }
    match best {
        Some((v, x)) => {
            cx.note(format!("All {count} points with whole numbers were tried."));
            Ok((v, x, Basis::Machine))
        }
        None => cx.refuse(Kind::Undefined, "No point satisfies all conditions"),
    }
}
/// The augmented Lagrangian: what breaks a condition costs its square, and the price that is left over is learned from
/// step to step. `None`: the way from here ends where the conditions are not satisfied.
fn search(p: &Program, equal: &[bool], start: &[f64]) -> quod_numeric::R<Option<(f64, Vec<f64>)>> {
    let mut x = start.to_vec();
    let mut price = vec![0.0; equal.len()];
    let mut weight = 10.0 * p.eval(&x)[0].abs().clamp(1.0, 1e4);
    let mut before = f64::INFINITY;
    let mut tries = 0;
    for _ in 0..60 {
        let cost = |x: &[f64]| {
            let (v, rows) = p.values_and_rows(x);
            let (mut f, mut g) = (v[0], rows[0].clone());
            for k in 0..equal.len() {
                let push = price[k] + weight * v[k + 1];
                if equal[k] || push > 0.0 {
                    f += (push * push - price[k] * price[k]) / (2.0 * weight);
                    g.iter_mut().zip(&rows[k + 1]).for_each(|(g, r)| *g += push * r);
                } else {
                    f -= price[k] * price[k] / (2.0 * weight);
                }
            }
            (f, g)
        };
        match opt::bfgs(&cost, &x, &[], 2000) {
            Ok(m) => x = m.x,
            // Outside of the conditions the function may fall without end, if the fine is too small
            Err(_) if weight < 1e9 && tries < 6 => {
                weight *= 30.0;
                tries += 1;
                continue;
            }
            Err(r) => return Err(r),
        }
        let (v, rows) = p.values_and_rows(&x);
        for k in 0..equal.len() {
            let push = price[k] + weight * v[k + 1];
            price[k] = if equal[k] { push } else { push.max(0.0) };
        }
        let far = off(&v, equal);
        let size = x.iter().fold(1.0, |m: f64, x| m.max(x.abs()));
        // The slope of the function is balanced by the conditions that hold it, each only where it is reached
        let rest = (0..x.len()).map(|j| rows[0][j] + (0..equal.len()).map(|k| price[k] * rows[k + 1][j]).sum::<f64>()).fold(0.0, |m: f64, v| m.max(v.abs()));
        let slope = rows[0].iter().fold(1.0, |m: f64, v| m.max(v.abs()));
        let idle = (0..equal.len()).all(|k| equal[k] || (price[k] * v[k + 1]).abs() <= 1e-9 * slope * size);
        if far <= 1e-11 * size && rest <= 1e-6 * slope && idle {
            return Ok(Some((v[0], x)));
        }
        if far > 0.25 * before && weight < 1e9 {
            weight *= 10.0;
        }
        before = far;
    }
    let v = p.eval(&x);
    Ok((off(&v, equal) <= 1e-8 && v[0].is_finite()).then_some((v[0], x)))
}
