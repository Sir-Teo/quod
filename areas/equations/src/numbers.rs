//! Values without a formula: at a place, step by step, and as a picture.
use crate::flow::{self, Flow, Stop};
use crate::form::{open, Ode};
use crate::read::said;
use crate::solve::{kernel, life};
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;

/// A number cut to `d` digits after the point.
fn cut(x: f64, d: i32) -> f64 {
    let k = 10f64.powi(d);
    if x.abs() * k < 1e15 { (x * k).round() / k } else { x }
}
pub fn short(x: f64) -> String {
    let d = (6 - x.abs().max(1e-3).log10().ceil() as i32).clamp(0, 9);
    let t = format!("{:.*}", d as usize, x);
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    if t == "-0" { "0".into() } else { t }
}
/// Functions with corners have no slope that could bound the error.
fn smooth(o: &Ode) -> bool {
    !["Abs", "Sign", "Floor", "Ceiling", "Round", "Max", "Min", "If", "Piecewise", "UnitStep", "HeavisideTheta", "Mod", "FractionalPart"].iter().any(|h| has_head(&o.f, h))
}
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    let Some(x1) = value_of(cx, &a[1]) else { return cx.refuse(No::Input, say!("{place} has to be a number", place = a[1])) };
    let (x0, y0) = flow::begin(cx, &o)?;
    let (y, x) = (o.y.to_string(), o.x.to_string());
    if x1 == x0 { return done(o.at[0].2.clone()); }
    // With a formula the value is exact, if the solution gets there at all.
    if let Some([e]) = kernel(cx, &o, true)?.as_deref() {
        match life(cx, e, &o.x, &o.at[0].1)? {
            Some((l, r)) => {
                for b in [l, r].into_iter().flatten() {
                    if let Some(v) = value_of(cx, &b) { if (v - x0) * (x1 - x0) > 0.0 && (x1 - x0).abs() >= (v - x0).abs() { return cx.refuse(No::Undefined, say!("The solution {y} = {e} that starts at {x} = {x0} ends at {x} = {b} and does not reach {x1}", y, e = e, x, x0 = o.at[0].1, b = b, x1 = a[1])); } }
                }
                if let Some(v) = found(cx, "Simplify[ee]", &[("ee", &at(e, &o.x, &a[1]))])? {
                    cx.step("ODEFormula", a[0].args()[0].clone(), Expr::call("Equal", vec![o.call(), e.clone()]));
                    if v.as_rat().is_none() { if let Some(n) = value_of(cx, &v) { cx.note(say!("From the formula {y} = {e}. As a decimal about {n}", y, e = e, n = short(n))); } } else { cx.note(say!("From the formula {y} = {e}", y, e = e)); }
                    return done(v);
                }
            }
            None => {}
        }
    }
    let f = flow::of(cx, &o)?;
    let far = f.follow(cx, x0, &y0, x1, 1e-7, 1e9)?;
    if let Some(s) = far.stop { return cx.refuse(No::Undefined, gone(s, &x, &a[1].to_string())); }
    if smooth(&o) {
        for steps in [500usize, 4000] {
            if let Some((v, e)) = f.enclose(cx, x0, &y0, x1, steps)? {
                let v = v[0];
                if e > 1e-3 * (1.0 + v.abs()) || steps == 500 && e > 1e-8 * (1.0 + v.abs()) { continue; }
                // as many digits as the bound leaves
                let d = (-(2.0 * e).log10()).floor() as i32;
                let r = cut(v, d.min(12));
                let e = e + (r - v).abs() + f64::EPSILON * v.abs();
                cx.note(say!("Followed in {steps} steps. The true value differs from {r} by less than {e}: that was shown with intervals along the whole way", steps = steps, r = format!("{r}"), e = up(e)));
                return done(Expr::real(r));
            }
        }
    }
    // twice, with steps of half the size
    cx.rests_on(Basis::Machine);
    let run = |n: usize| { let h = (x1 - x0) / n as f64; let mut y = y0.clone(); for k in 0..n { y = f.rk4(x0 + h * k as f64, &y, h)?; } Some(y[0]) };
    cx.spend((f.p.len() * 4 * 6000) as u64)?;
    let (Some(p), Some(q)) = (run(2000), run(4000)) else { return cx.refuse(No::Undefined, "The equation has no value on the way") };
    let e = (p - q).abs();
    if e > 1e-3 * (1.0 + q.abs()) { return cx.refuse(No::Unsupported, say!("With 2000 and with 4000 steps the results are {p} and {q}. That is too far apart to give a value", p = short(p), q = short(q))); }
    let d = (-(4.0 * e).max(1e-9).log10()).floor() as i32;
    cx.note(say!("Followed twice, with 2000 and with 4000 steps; the results differ by {e}. That is an estimate of the error and no proof", e = up(e)));
    done(Expr::real(cut(q, d)))
}
/// One digit, rounded up: 0.00000007.
fn up(e: f64) -> String {
    if e <= 1e-15 { return "0.000000000000001".into(); }
    let k = e.log10().floor() as i32;
    let d = (e / 10f64.powi(k) * (1.0 + 1e-9)).ceil();
    let (d, k) = if d > 9.0 { (1.0, k + 1) } else { (d, k) };
    if k < 0 { format!("0.{}{d}", "0".repeat((-k - 1) as usize)) } else { format!("{}", d * 10f64.powi(k)) }
}
fn gone(s: Stop, x: &str, to: &str) -> quod_area::Say {
    match s {
        Stop::Grows(p) => say!("The solution grows beyond all bounds near {x} = {p} and does not reach {x} = {to}", x, p = short(p), to),
        Stop::Breaks(p) => say!("Near {x} = {p} the equation stops having a value or a slope that can be followed, so {x} = {to} is not reached", x, p = short(p), to),
    }
}
/// The steps of Euler, Heun or Runge and Kutta, one after the other.
pub fn steps(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    let name = a[3].as_str().unwrap_or("Euler").to_string();
    let (Some(h), Some(x1)) = (value_of(cx, &a[1]), value_of(cx, &a[2])) else { return cx.refuse(No::Input, "The step and the end have to be numbers") };
    let (x0, y0) = flow::begin(cx, &o)?;
    let f = flow::of(cx, &o)?;
    let n = (x1 - x0) / h;
    if h == 0.0 || n < 0.0 || !n.is_finite() { return cx.refuse(No::Input, say!("With steps of {h} one does not get from {a} to {b}", h = a[1], a = o.at[0].1, b = a[2])); }
    if (n - n.round()).abs() > 1e-9 * n.max(1.0) || n.round() < 1.0 { return cx.refuse(No::Input, say!("The way from {a} to {b} is no whole number of steps of {h}", a = o.at[0].1, b = a[2], h = a[1])); }
    if n > 10_000.0 { return cx.refuse(No::Input, "That is more than 10000 steps. Take a larger step"); }
    let n = n.round() as usize;
    let first = y0.clone();
    let mut y = y0;
    let (yn, xn) = (o.y.to_string(), o.x.to_string());
    let show = |x: f64, y: &[f64]| Expr::call("Equal", vec![Expr::apply(o.y.clone(), vec![Expr::real(cut(x, 10))]), Expr::real(cut(y[0], 7))]);
    for k in 0..n {
        cx.spend(f.p.len() as u64 * 4)?;
        let x = x0 + h * k as f64;
        let new = match name.as_str() {
            "Euler" => f.f(x, &y).map(|s| y.iter().zip(&s).map(|(y, s)| y + h * s).collect::<Vec<f64>>()),
            "Heun" => f.f(x, &y).and_then(|s| { let e: Vec<f64> = y.iter().zip(&s).map(|(y, s)| y + h * s).collect(); let t = f.f(x + h, &e)?; Some((0..f.n).map(|i| y[i] + h / 2.0 * (s[i] + t[i])).collect()) }),
            "midpoint" => f.f(x, &y).and_then(|s| { let e: Vec<f64> = y.iter().zip(&s).map(|(y, s)| y + h / 2.0 * s).collect(); let t = f.f(x + h / 2.0, &e)?; Some((0..f.n).map(|i| y[i] + h * t[i]).collect()) }),
            _ => f.rk4(x, &y, h),
        };
        let Some(new) = new else { return cx.refuse(No::Undefined, say!("At {x} = {at} the equation has no value", x = xn, at = short(x))) };
        if k < 12 { cx.step("ODEStep", show(x, &y), show(x + h, &new)); }
        y = new;
    }
    let way = match name.as_str() {
        "Euler" => say!("Euler's method: new {y} = {y} + h {y}', with the slope at the beginning of each step; {n} steps of {h}", y = yn.clone(), n = n, h = a[1]),
        "Heun" => say!("Heun's method: the mean of the slopes at the beginning and at the Euler point; {n} steps of {h}", n = n, h = a[1]),
        "midpoint" => say!("The midpoint method: the slope half a step on; {n} steps of {h}", n = n, h = a[1]),
        _ => say!("The classical method of Runge and Kutta with four slopes for each step; {n} steps of {h}", n = n, h = a[1]),
    };
    cx.note(way);
    if n > 12 { cx.note("The working shows the first 12 steps"); }
    // How good is it?
    if smooth(&o) && o.order == 1 {
        if let Some((v, e)) = f.enclose(cx, x0, &first, x1, 1000)? {
            if e < 1e-6 * (1.0 + v[0].abs()) { cx.note(say!("The true value is {v}, so the error is {e}", v = short(v[0]), e = short(y[0] - v[0]))); }
        }
    }
    done(Expr::real(cut(y[0], 9)))
}

// ---------- pictures ----------
type P = [f64; 2];
/// Curves cut where they leave the window or jump.
pub fn curve(mut p: Picture, path: &[P], y: P, colour: &str, width: f64) -> Picture {
    let room = 0.02 * (y[1] - y[0]);
    let mut piece: Vec<P> = vec![];
    for q in path {
        if q[1] > y[0] - room && q[1] < y[1] + room { piece.push([q[0], q[1].clamp(y[0], y[1])]); } else {
            if piece.len() > 1 { p = p.line(std::mem::take(&mut piece), colour, width); }
            piece.clear();
        }
    }
    if piece.len() > 1 { p.line(piece, colour, width) } else { p }
}
/// Both ways from the start, y only.
fn track(cx: &Cx, f: &Flow, x0: f64, y0: &[f64], x: P, limit: f64) -> R<(Vec<P>, [Option<Stop>; 2])> {
    let back = f.follow(cx, x0, y0, x[0], 1e-5, limit)?;
    let on = f.follow(cx, x0, y0, x[1], 1e-5, limit)?;
    let mut v: Vec<P> = back.at.iter().rev().map(|p| [p.0, p.1[0]]).collect();
    v.extend(on.at.iter().skip(1).map(|p| [p.0, p.1[0]]));
    Ok((v, [back.stop, on.stop]))
}
pub fn range(cx: &mut Cx, e: &Expr) -> R<Option<P>> {
    let Some([a, b]) = e.args_of("List") else { return Ok(None) };
    match (value_of(cx, a), value_of(cx, b)) { (Some(a), Some(b)) if a < b => Ok(Some([a, b])), _ => cx.refuse(No::Input, "A range goes from a smaller number to a larger one") }
}
/// Little lines with the slope of the equation, and the solution through the start.
pub fn field(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    if o.order != 1 { return cx.refuse(No::Input, "A slope field belongs to an equation of the first order. For one of the second order there is the phase portrait"); }
    let f = flow::of(cx, &o)?;
    let start = if o.at.is_empty() { None } else { Some(flow::begin(cx, &o)?) };
    let x = range(cx, &a[1])?.unwrap_or(start.as_ref().map_or([-4.0, 4.0], |s| [s.0 - 4.0, s.0 + 4.0]));
    let y = range(cx, &a[2])?.unwrap_or(start.as_ref().map_or([-4.0, 4.0], |s| [s.1[0] - 4.0, s.1[0] + 4.0]));
    let (w, h) = (x[1] - x[0], y[1] - y[0]);
    let (yn, xn) = (o.y.to_string(), o.x.to_string());
    let mut p = Picture::new(x, y).option("axes", sym("True")).option("stretch", sym("True"));
    let n = 21usize;
    let mut any = false;
    for i in 0..n {
        for j in 0..n {
            let at = [x[0] + w * (i as f64 + 0.5) / n as f64, y[0] + h * (j as f64 + 0.5) / n as f64];
            let Some(s) = f.f(at[0], &[at[1]]) else { continue };
            any = true;
            // of equal length for the eye
            let (dx, dy) = (1.0 / w, s[0] / h);
            let l = 0.36 / n as f64 / dx.hypot(dy);
            p = p.line([[at[0] - l, at[1] - l * s[0]], [at[0] + l, at[1] + l * s[0]]], "dim", 1.2);
        }
    }
    if !any { return cx.refuse(No::Undefined, "The equation has no slope anywhere in this window"); }
    let limit = y[0].abs().max(y[1].abs()) + 3.0 * h;
    if let Some((x0, y0)) = &start {
        let (path, stop) = track(cx, &f, *x0, y0, x, limit)?;
        p = curve(p, &path, y, "series1", 2.4).mark("solution", say!("the solution through ({x0}, {y0})", x0 = short(*x0), y0 = short(y0[0])), None);
        p = p.disc([*x0, y0[0]], 0.009 * w, "series1").mark("start", say!("start ({x0}, {y0})", x0 = short(*x0), y0 = short(y0[0])), None);
        for s in stop.into_iter().flatten() { if let Stop::Breaks(q) = s { cx.note(say!("The curve ends near {x} = {q}, where the equation has no slope any more", x = xn.clone(), q = short(q))); } }
    } else {
        for k in 0..5 {
            let y0 = y[0] + h * (k as f64 + 0.5) / 5.0;
            let x0 = if f.f(x[0] + 0.5 * w, &[y0]).is_some() { x[0] + 0.5 * w } else { x[0] + 0.62 * w };
            if f.f(x0, &[y0]).is_none() { continue; }
            let (path, _) = track(cx, &f, x0, &[y0], x, limit)?;
            p = curve(p, &path, y, "series1", 1.6);
        }
    }
    let eq = said(&a[0]);
    cx.note(if start.is_some() { "Each short line shows the slope of the solution through its middle. The curve is followed in small steps from the start value" } else { "Each short line shows the slope of the solution through its middle. The curves are five solutions, followed in small steps. Add y(0) = 1 or another start value to see one of them" });
    done(numbered(p, x, y).say(say!("The slope field of {eq}, {x} from {a} to {b}, {y} from {c} to {d}", eq, x = xn, a = short(x[0]), b = short(x[1]), y = yn, c = short(y[0]), d = short(y[1]))).done())
}
/// The graph of the solution through the start values, any order.
pub fn graph(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    if o.order == 1 && o.at.is_empty() { return field(cx, &[a[0].clone(), a[1].clone(), sym("Automatic")]); }
    let (x0, y0) = flow::begin(cx, &o)?;
    let f = flow::of(cx, &o)?;
    let x = range(cx, &a[1])?.unwrap_or(if x0 == 0.0 && o.order > 1 { [0.0, 20.0] } else { [x0 - 2.0, x0 + 6.0] });
    if x0 < x[0] || x0 > x[1] { return cx.refuse(No::Input, say!("The start {x0} has to lie in the range", x0 = short(x0))); }
    let (path, stop) = track(cx, &f, x0, &y0, x, 1e4 * (1.0 + y0[0].abs()))?;
    let mut s: Vec<f64> = path.iter().map(|p| p[1]).collect();
    s.sort_by(f64::total_cmp);
    // a pole must not flatten the rest
    let (mut lo, mut hi) = (s[0], s[s.len() - 1]);
    if stop.iter().flatten().any(|s| matches!(s, Stop::Grows(_))) { let m = 6.0 * (1.0 + y0[0].abs()); (lo, hi) = (lo.max(y0[0] - m), hi.min(y0[0] + m)); }
    if hi - lo < 1e-9 * (1.0 + hi.abs()) { (lo, hi) = (lo - 1.0, hi + 1.0); }
    let y = [lo - 0.08 * (hi - lo), hi + 0.08 * (hi - lo)];
    let xn = o.x.to_string();
    let p = curve(Picture::new(x, y).option("axes", sym("True")).option("stretch", sym("True")), &path, y, "series1", 2.2).mark("solution", say!("the solution"), None).disc([x0, y0[0]], 0.009 * (x[1] - x[0]), "series1").mark("start", say!("start ({x0}, {y0})", x0 = short(x0), y0 = short(y0[0])), None);
    for s in stop.into_iter().flatten() {
        cx.note(match s { Stop::Grows(q) => say!("It grows beyond the picture towards {x} = {q}", x = xn.clone(), q = short(q)), Stop::Breaks(q) => say!("It ends near {x} = {q}, where the equation has no slope any more", x = xn.clone(), q = short(q)) });
    }
    cx.note("Followed in small steps that adapt themselves, good enough for a picture");
    done(numbered(p, x, y).say(say!("The solution of {eq} for {x} from {a} to {b}", eq = said(&a[0]), x = xn, a = short(x[0]), b = short(x[1]))).done())
}
/// Curves for some values of the constants, when there are any.
pub fn curves(cx: &mut Cx, a: &[Expr]) -> R {
    let mut all: Vec<Expr> = vec![];
    let mut x = None;
    for s in a[0].args() {
        let Some([l, r]) = s.args().first().and_then(|r| r.args_of("Rule")) else { continue };
        let [v] = l.args() else { continue };
        if s.len() == 1 && v.as_sym().is_some() && r.variables().iter().all(|z| z == v) { x = Some(v.clone()); all.push(r.clone()); }
    }
    let c = |k: i64| Expr::call("C", vec![Expr::from(k)]);
    let Some(x) = x.filter(|_| all.iter().any(|e| e.contains(&c(1)))) else { return cx.refuse(No::Unsupported, "There is nothing to draw without constants in it") };
    let many = all.iter().any(|e| e.contains(&c(2)));
    let ways: &[[i64; 2]] = if many { &[[1, 0], [0, 1], [1, 1], [1, -1]] } else { &[[-2, 0], [-1, 0], [0, 0], [1, 0], [2, 0]] };
    let mut v: Vec<Expr> = vec![];
    for e in &all {
        for w in ways {
            let f = (3..6).fold(at(&at(e, &c(1), &Expr::from(w[0])), &c(2), &Expr::from(w[1])), |f, k| at(&f, &c(k), &Expr::from(0)));
            if let Some(f) = found(cx, "ff", &[("ff", &f)])? { if !v.contains(&f) && v.len() < 6 { v.push(f); } }
        }
    }
    if v.is_empty() { return cx.refuse(No::Undefined, "None of these has values for the numbers that were tried"); }
    done(Expr::call("Hold", vec![Expr::call("Plot", vec![list(v), list(vec![x, Expr::from(-3), Expr::from(3)])])]))
}
