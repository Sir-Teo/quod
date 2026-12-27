//! Curves that somebody writes down: what a curve in polar coordinates encloses, how long the way of a moving point is, and the
//! surface that a curve makes when it turns around the x-axis.
use crate::tool::*;
use quod_area::draw::num;
use quod_area::{fold, Basis, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::PI;

fn formula(t: &str) -> Option<Expr> {
    quod_expr::parse_math(t.trim().trim_end_matches(['?', '.', ',', ';'])).ok().filter(|e| e.as_str().is_none() && !e.is_list() && e.head_name() != Some("Equal"))
}
fn one_letter(e: &Expr) -> bool {
    e.as_str().is_none() && !e.is_list() && e.variables().len() < 2
}
/// `the cardioid r = 1 + cos(theta)`: what stands before r is a name for the picture and changes nothing.
pub fn read_polar(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let k = t.find("r =").or_else(|| t.find("r="))?;
    if !t[..k].split_whitespace().all(|w| ["the", "a", "an", "polar", "curve", "cardioid", "rose", "limacon", "spiral", "circle", "graph", "region", "loop", "by"].contains(&w)) { return None }
    formula(t[k + 1..].trim_start().strip_prefix('=')?).filter(is_polar)
}
pub fn is_polar(e: &Expr) -> bool {
    one_letter(e)
}
/// `x = t - sin t, y = 1 - cos t`, also with z, and also without commas.
pub fn read_way(t: &str) -> Option<Expr> {
    let t = format!(" {}", fold(t.trim()).replace(" = ", "=").replace("= ", "=").replace(" =", "="));
    let at = |w: &str| t.find(w);
    let (x, y) = (at(" x=")?, at(" y=")?);
    let z = at(" z=");
    if !t[..x].trim().is_empty() || y < x || z.is_some_and(|z| z < y) { return None }
    let part = |from: usize, to: usize| formula(t[from + 3..to].trim().trim_end_matches(" and").trim_end_matches(','));
    let mut v = vec![part(x, y)?, part(y, z.unwrap_or(t.len()))?];
    if let Some(z) = z { v.push(part(z, t.len())?) }
    Some(list(v)).filter(is_way)
}
pub fn is_way(e: &Expr) -> bool {
    e.is_list() && (2..=3).contains(&e.args().len()) && e.variables().len() == 1 && e.args().iter().all(|x| x.as_str().is_none() && !x.is_list())
}
pub fn said_way(e: &Expr) -> String {
    e.args().iter().zip(["x", "y", "z"]).map(|(e, n)| format!("{n} = {e}")).collect::<Vec<_>>().join(", ")
}
/// An end is a number, `infinity`, or not told.
pub fn read_end(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.eq_ignore_ascii_case("infinity") || t == "∞" { return Some(read("Infinity")) }
    formula(t).filter(|e| !e.is_sym("Automatic") && is_end(e))
}
pub fn is_end(e: &Expr) -> bool {
    e.is_sym("Automatic") || e.is_sym("Infinity") || one_letter(e) && e.variables().is_empty()
}
/// `y = sqrt(x)` or `sqrt(x)`.
pub fn read_graph(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("curve ").trim_start_matches("graph of ");
    let t = ["y =", "y=", "f(x) =", "f(x)="].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    formula(t).filter(|e| e.variables().len() == 1)
}
pub fn is_graph(e: &Expr) -> bool {
    one_letter(e)
}

/// The integral in closed form if there is one, and as a number if not. Where both can be had they have to agree.
fn integral(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> R<Expr> {
    let range = list(vec![x.clone(), lo.clone(), hi.clone()]);
    let rough = cx.value(&call("NIntegrate", vec![f.clone(), range.clone()]))?;
    let rough = num(&rough).filter(|v| v.is_finite());
    let exact = cx.value(&call("Integrate", vec![f.clone(), range]))?;
    let there = cx.value(&call("N", vec![exact.clone()]))?;
    match (num(&there).filter(|v| v.is_finite()), rough) {
        (Some(a), Some(b)) if (a - b).abs() <= 1e-6 * a.abs().max(1e-6) => Ok(exact),
        (_, Some(b)) => { cx.rests_on(Basis::Machine); Ok(Expr::real(b)) }
        _ => cx.refuse(No::Unsupported, "This integral could not be worked out. It may have no end, or the curve may jump or run to infinity between the two ends"),
    }
}
fn at(cx: &mut Cx, f: &Expr, x: &Expr, t: f64) -> R<f64> {
    let v = f.rebuild_with(&|e| (e == x).then(|| Expr::real(t)), &mut |t| t);
    float(cx, &v)
}
fn letter(e: &Expr, other: &str) -> Expr {
    e.variables().first().cloned().unwrap_or_else(|| Expr::sym(other))
}
fn ends(cx: &mut Cx, a: &Expr, b: &Expr) -> R<[f64; 2]> {
    if [a, b].iter().any(|e| e.any(&mut |t| t.is_sym("Infinity"))) { return cx.refuse(No::Unsupported, "Both ends have to be finite here. Something without an end can be infinitely long or large, as the surface of y = 1/x from 1 on is, although the volume inside is Pi") }
    let e = [float(cx, a)?, float(cx, b)?];
    if e[0] >= e[1] { return cx.refuse(No::Input, "The first end has to be smaller than the second") }
    Ok(e)
}

/// The area that r = f(theta) encloses: the integral of r^2/2, over the angles in which the curve is drawn once.
pub fn polar_area(cx: &mut Cx, a: &[Expr]) -> R {
    let r = &a[0];
    let x = letter(r, "theta");
    let (mut half, mut full, mut below) = (true, true, false);
    for t in [0.31, 0.94, 1.73, 2.62, 4.17, 5.51] {
        let (v, w, u) = (at(cx, r, &x, t)?, at(cx, r, &x, t + PI)?, at(cx, r, &x, t + 2.0 * PI)?);
        let room = 1e-9 * (1.0 + v.abs());
        half &= (v + w).abs() < room;
        full &= (v - u).abs() < room;
    }
    for k in 0..48 { below |= at(cx, r, &x, 0.05 + k as f64 * PI / 24.0)? < -1e-9 }
    let (from, to) = match (&a[1], &a[2]) {
        (f, t) if f.is_sym("Automatic") || t.is_sym("Automatic") => {
            if !full { return cx.refuse(No::Input, "This curve is not closed after one turn, so say between which angles its area is wanted: from 0 to 2 pi") }
            if half { cx.note("This curve is drawn once while the angle goes from 0 to Pi, and a second time from Pi to 2 Pi. So its area is counted from 0 to Pi") }
            (Expr::from(0), read(if half { "Pi" } else { "2 Pi" }))
        }
        (f, t) => {
            let [lo, hi] = ends(cx, f, t)?;
            if half && hi - lo > PI + 1e-9 { cx.note("After Pi this curve is drawn over once more, so between these angles some or all of its area is counted twice. Without angles the figure is counted once") }
            else if full && hi - lo > 2.0 * PI + 1e-9 { cx.note("After 2 Pi this curve is drawn over once more, so some of its area is counted more than once") }
            else if hi - lo > 2.0 * PI + 1e-9 { cx.note("This is more than one full turn, so what the first turns enclose is counted again with every later one. What the last turn encloses is the area from 2 Pi before the end to the end") }
            (f.clone(), t.clone())
        }
    };
    if below && !half { cx.note("For some angles r is below 0, and the point then lies on the other side. If a small loop lies inside of a larger one, as for r = 1 + 2 cos theta, it is counted twice here") }
    let f = ask(cx, "rr^2/2", &[("rr", r)])?;
    let v = integral(cx, &f, &x, &from, &to)?;
    cx.note("The area is the integral of r^2/2 over the angle");
    done(v)
}
/// The way of a point: CurveLength does the work, and this asks for the range that is so easily left out.
pub fn way(cx: &mut Cx, a: &[Expr]) -> R {
    if a[1].is_sym("Automatic") || a[2].is_sym("Automatic") { return cx.refuse(No::Input, "From where to where does the letter go? Say so at the end, such as: from 0 to 2 pi. That is one arch of a cycloid and one turn of a circle") }
    ends(cx, &a[1], &a[2])?;
    let v = cx.value(&call("CurveLength", vec![a[0].clone(), list(vec![letter(&a[0], "t"), a[1].clone(), a[2].clone()])]))?;
    if num(&v).is_none() && num(&cx.value(&call("N", vec![v.clone()]))?).is_none() { return cx.refuse(No::Unsupported, "This length could not be worked out") }
    done(v)
}
/// The surface that a curve makes when it turns around the x-axis: 2 Pi times the integral of |y| along the curve.
pub fn turned(cx: &mut Cx, a: &[Expr]) -> R {
    let f = &a[0];
    let x = letter(f, "x");
    let [lo, hi] = ends(cx, &a[1], &a[2])?;
    let (mut up, mut down) = (false, false);
    for k in 0..64 { let v = at(cx, f, &x, lo + (hi - lo) * (k as f64 + 0.5) / 64.0)?; up |= v > 0.0; down |= v < 0.0 }
    if up && down { return cx.refuse(No::Unsupported, "The curve crosses the x-axis between these ends. Take the parts on both sides one after the other") }
    // Under one root, where the steep start of Sqrt[x] does no harm
    let g = with(&read("Sqrt[Simplify[ff^2 (1 + D[ff, xx]^2)]]"), &[("ff", f), ("xx", &x)]);
    // Quietly: that the slope of Sqrt[x] has no value at 0 is no condition of the surface, and NIntegrate has to agree below
    let Some(g) = cx.quietly(&g, 200_000)? else { return cx.refuse(No::Unsupported, "The slope of this curve could not be worked out") };
    let v = integral(cx, &g, &x, &a[1], &a[2])?;
    cx.note("Only the curved surface, without the flat discs at both ends");
    done(ask(cx, "2 Pi vv", &[("vv", &v)])?)
}
