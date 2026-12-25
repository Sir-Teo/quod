//! Pictures: arrows whose tips can be dragged, their sum, a shadow, what a matrix does to a square, main directions of points.
use crate::{read::*, tool::*};
use quod_area::draw::{num, Picture, Way};
use quod_area::forms::figure;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

type P = [f64; 2];
const COLOUR: [&str; 8] = ["series1", "series2", "series3", "series4", "series5", "series6", "series7", "series8"];
fn point(cx: &mut Cx, e: &Expr) -> R<P> {
    let p = part(e);
    if p.len() == 2 { if let (Some(x), Some(y)) = (value(cx, &p[0]), value(cx, &p[1])) { if x.is_finite() && y.is_finite() { return Ok([x, y]) } } }
    cx.refuse(No::Unsupported, "Only vectors with two parts, and numbers in them, can be drawn like this")
}
/// A round number that all of it fits in, or the one from before the pull, so that nothing jumps while a tip is dragged.
fn frame(frame: &Expr, p: &[P]) -> f64 {
    if let Some(f) = num(frame).filter(|f| *f > 0.0) { return f }
    let m = p.iter().flatten().fold(0.0, |m: f64, x| m.max(x.abs())).max(1e-9) * 1.15;
    let t = 10f64.powf(m.log10().floor());
    [1.0, 1.5, 2.0, 3.0, 5.0, 7.0, 10.0].into_iter().map(|k| k * t).find(|f| *f >= m).unwrap_or(m)
}
fn paper(f: f64) -> Picture {
    let step = [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * 10f64.powf(f.log10().floor() - 1.0)).find(|s| f / s <= 6.0).unwrap_or(f);
    let mut p = Picture::new([-f, f], [-f, f]);
    let n = (f / step) as i64;
    for k in -n..=n { let x = k as f64 * step; p = p.line([[x, -f], [x, f]], "faint", 1.0).line([[-f, x], [f, x]], "faint", 1.0); }
    p = p.line([[-f, 0.0], [f, 0.0]], "dim", 1.0).line([[0.0, -f], [0.0, f]], "dim", 1.0);
    for k in [-n, -(n + 1) / 2, (n + 1) / 2, n] { if k != 0 { let x = k as f64 * step; p = p.text([x, -0.06 * f], figure(x), "dim", 0).text([-0.02 * f, x - 0.02 * f], figure(x), "dim", -1); } }
    p
}
fn arrow(p: Picture, a: P, b: P, f: f64, colour: &str) -> Picture {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    if l < 1e-9 * f { return p.disc(b, 0.015 * f, colour) }
    let (u, h) = ([d[0] / l, d[1] / l], (0.07 * f).min(0.5 * l));
    let m = [b[0] - h * u[0], b[1] - h * u[1]];
    p.line([a, m], colour, 2.5).area([b, [m[0] - 0.4 * h * u[1], m[1] + 0.4 * h * u[0]], [m[0] + 0.4 * h * u[1], m[1] - 0.4 * h * u[0]]], colour)
}
fn name(p: Picture, b: P, f: f64) -> Picture {
    let right = b[0] >= 0.0;
    p.text([b[0] + if right { 0.03 * f } else { -0.03 * f }, b[1] + if b[1] >= 0.0 { 0.03 * f } else { -0.07 * f }], format!("({}, {})", figure(b[0]), figure(b[1])), "ink", if b[0].abs() > 0.6 * f { if right { -1 } else { 1 } } else if right { 1 } else { -1 })
}
fn tip() -> Expr {
    Expr::list(vec![Expr::sym("x"), Expr::sym("y")])
}
fn keep(f: f64) -> (&'static str, Expr) {
    ("Frame", if f.fract() == 0.0 { Expr::from(f as i64) } else { Expr::real(f) })
}
pub fn vectors(cx: &mut Cx, a: &[Expr]) -> R {
    let all = part(&a[0]);
    if all.len() > 8 { return cx.refuse(No::Unsupported, "At most 8 arrows fit into one picture") }
    let v: Vec<P> = all.iter().map(|e| point(cx, e)).collect::<R<_>>()?;
    let f = frame(&a[1], &v);
    let mut p = paper(f);
    for (k, b) in v.iter().enumerate() { p = name(arrow(p, [0.0, 0.0], *b, f, COLOUR[k]), *b, f); }
    for (k, b) in v.iter().enumerate() {
        let new = Expr::list(all.iter().enumerate().map(|(j, e)| if j == k { tip() } else { e.clone() }).collect());
        p = p.handle(*b, Way::Plane([[-f, f]; 2]), &["x", "y"], &[("#", new), keep(f)]);
    }
    done(p.say(say!("Arrows from the origin to {all}", all = v.iter().map(|b| format!("({}, {})", figure(b[0]), figure(b[1]))).collect::<Vec<_>>().join(", "))).done())
}
/// Two vectors, and the second once more at the tip of the first.
pub fn sum(cx: &mut Cx, a: &[Expr]) -> R {
    let (u, v) = (point(cx, &a[0])?, point(cx, &a[1])?);
    let w = [u[0] + v[0], u[1] + v[1]];
    let f = frame(&a[2], &[u, v, w]);
    let p = arrow(arrow(arrow(paper(f).line([v, w], "dim", 1.0), u, w, f, "tint2"), [0.0, 0.0], u, f, "series1"), [0.0, 0.0], v, f, "series2");
    let p = name(name(name(arrow(p, [0.0, 0.0], w, f, "ink"), u, f), v, f), w, f);
    let way = || Way::Plane([[-f, f]; 2]);
    done(p.handle(u, way(), &["x", "y"], &[("#", tip()), keep(f)]).handle(v, way(), &["x", "y"], &[("#2", tip()), keep(f)]).say(say!("Two arrows and their sum ({x}, {y}), the diagonal between them", x = figure(w[0]), y = figure(w[1]))).done())
}
/// The first vector and its shadow on the second.
pub fn shadow(cx: &mut Cx, a: &[Expr]) -> R {
    let (u, v) = (point(cx, &a[0])?, point(cx, &a[1])?);
    let q = v[0] * v[0] + v[1] * v[1];
    if q == 0.0 { return cx.refuse(No::Undefined, "Nothing can be projected onto the zero vector") }
    let k = (u[0] * v[0] + u[1] * v[1]) / q;
    let w = [k * v[0], k * v[1]];
    let f = frame(&a[2], &[u, v, w]);
    let far = 2.0 * f / q.sqrt();
    let p = paper(f).line([[-far * v[0], -far * v[1]], [far * v[0], far * v[1]]].map(|p| p.map(|x| x.clamp(-1e6 * f, 1e6 * f))).map(|p| { let m = p[0].abs().max(p[1].abs()) / f; if m > 1.0 { [p[0] / m, p[1] / m] } else { p } }), "dim", 1.0).line([u, w], "dim", 1.5);
    let p = arrow(arrow(arrow(p, [0.0, 0.0], v, f, "series2"), [0.0, 0.0], u, f, "series1"), [0.0, 0.0], w, f, "ink");
    let way = || Way::Plane([[-f, f]; 2]);
    // On the side of the line where the first arrow is not
    let below = if u[1] >= w[1] { w[1] - 0.12 * f } else { w[1] + 0.07 * f };
    let p = p.text([w[0], below], format!("({}, {})", figure(w[0]), figure(w[1])), "ink", 0);
    done(name(p, u, f).handle(u, way(), &["x", "y"], &[("#", tip()), keep(f)]).handle(v, way(), &["x", "y"], &[("#2", tip()), keep(f)]).say(say!("An arrow and its shadow ({x}, {y}) on the line of the other", x = figure(w[0]), y = figure(w[1]))).done())
}
/// The square of side 1 and what it becomes; its corners (1, 0) and (0, 1) go to the columns of the matrix.
pub fn matrix(cx: &mut Cx, a: &[Expr]) -> R {
    let c: Vec<Expr> = part(&a[0]).iter().flat_map(part).collect();
    let u = point(cx, &Expr::list(vec![c[0].clone(), c[2].clone()]))?;
    let v = point(cx, &Expr::list(vec![c[1].clone(), c[3].clone()]))?;
    let w = [u[0] + v[0], u[1] + v[1]];
    let f = frame(&a[1], &[u, v, w, [1.0, 1.0]]);
    let to = |p: P| [p[0] * u[0] + p[1] * v[0], p[0] * u[1] + p[1] * v[1]];
    // The letter F has no symmetry, so a mirror and a turn cannot be mixed up
    let letter: [P; 10] = [[0.25, 0.15], [0.42, 0.15], [0.42, 0.45], [0.62, 0.45], [0.62, 0.58], [0.42, 0.58], [0.42, 0.72], [0.75, 0.72], [0.75, 0.85], [0.25, 0.85]];
    let square: [P; 5] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]];
    let p = paper(f).area(letter, "faint").line(square, "dim", 1.5).area(square.map(to), "tint1").area(letter.map(to), "series3").line(square.map(to), "ink", 1.0);
    let p = name(name(arrow(arrow(p, [0.0, 0.0], u, f, "series1"), [0.0, 0.0], v, f, "series2"), u, f), v, f);
    let way = || Way::Plane([[-f, f]; 2]);
    let row = |a: Expr, b: Expr| Expr::list(vec![a, b]);
    let [x, y] = ["x", "y"].map(Expr::sym);
    let d = u[0] * v[1] - u[1] * v[0];
    done(p.handle(u, way(), &["x", "y"], &[("#", Expr::list(vec![row(x.clone(), c[1].clone()), row(y.clone(), c[3].clone())])), keep(f)]).handle(v, way(), &["x", "y"], &[("#", Expr::list(vec![row(c[0].clone(), x), row(c[2].clone(), y)])), keep(f)])
        .say(say!("A square with the letter F and what the matrix makes of it: {d}{side}", d = if (d.abs() - 1.0).abs() < 1e-12 { "areas keep their size".to_string() } else if d == 0.0 { "all of it falls onto one line".to_string() } else { format!("areas become {} times as large", figure(d.abs())) }, side = if d < 0.0 { ", and it is turned over like a page" } else { "" })).done())
}
/// The points with the directions in which they spread most and least.
pub fn directions(cx: &mut Cx, a: &[Expr]) -> R {
    let m = crate::mat::main_of(cx, &a[0])?;
    if m.centre.len() != 2 { return cx.refuse(No::Unsupported, "Only points with two parts can be drawn like this") }
    if m.rows.len() > 2000 { return cx.refuse(No::Unsupported, "At most 2,000 points can be drawn like this") }
    let r = m.rows.iter().map(|p| (p[0] - m.centre[0]).abs().max((p[1] - m.centre[1]).abs())).chain(m.ways.iter().map(|w| 2.0 * w.0.max(0.0).sqrt() * w.1[0].abs().max(w.1[1].abs()))).fold(0.0, f64::max).max(1e-9) * 1.1;
    let c = [m.centre[0], m.centre[1]];
    let mut p = Picture::new([c[0] - r, c[0] + r], [c[1] - r, c[1] + r]);
    for q in &m.rows { p = p.disc([q[0], q[1]], 0.018 * r, "series1"); }
    for (k, (v, w)) in m.ways.iter().enumerate() {
        let l = 2.0 * v.max(0.0).sqrt();
        let e = [c[0] + l * w[0], c[1] + l * w[1]];
        p = p.line([[c[0] - l * w[0], c[1] - l * w[1]], c], "dim", 1.0);
        p = arrow(p, c, e, r, ["ink", "series2"][k]);
    }
    done(p.say("The points, and arrows from their centre along the main directions, two standard deviations long").done())
}
