//! Pictures: points of a curve modulo a prime, the sum of two points, a lattice whose vectors can be pulled, a hyperbola with its
//! whole points.
use crate::elliptic::{coefficients, Curve};
use crate::tool::*;
use quod_area::draw::{num, Picture, Way};
use quod_area::forms::figure;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

type P = [f64; 2];
/// Axes and a grid with whole numbers for a window
fn paper(x: P, y: P) -> Picture {
    let mut p = Picture::new(x, y);
    let step = |a: P| [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 5000.0, 20000.0, 100000.0].into_iter().find(|s| (a[1] - a[0]) / s <= 10.0).unwrap_or((a[1] - a[0]) / 8.0);
    let (sx, sy) = (step(x), step(y));
    let zero = [0.0f64.clamp(x[0], x[1]), 0.0f64.clamp(y[0], y[1])];
    let mut t = (x[0] / sx).ceil() * sx;
    while t <= x[1] { p = p.line([[t, y[0]], [t, y[1]]], "faint", 1.0); if t != 0.0 { p = p.text([t, zero[1] - 0.05 * (y[1] - y[0])], figure(t), "dim", 0) } t += sx }
    let mut t = (y[0] / sy).ceil() * sy;
    while t <= y[1] { p = p.line([[x[0], t], [x[1], t]], "faint", 1.0); if t != 0.0 { p = p.text([zero[0] - 0.01 * (x[1] - x[0]), t], figure(t), "dim", -1) } t += sy }
    p.line([[x[0], zero[1]], [x[1], zero[1]]], "dim", 1.0).line([[zero[0], y[0]], [zero[0], y[1]]], "dim", 1.0)
}
fn values(c: &Curve) -> [f64; 5] {
    c.0.clone().map(|x| x.to_f64())
}
/// Upper and lower y for x, where there are any
fn sides(a: &[f64; 5], x: f64) -> Option<[f64; 2]> {
    let l = a[0] * x + a[2];
    let d = l * l + 4.0 * (((x + a[1]) * x + a[3]) * x + a[4]);
    (d >= 0.0).then(|| [(-l + d.sqrt()) / 2.0, (-l - d.sqrt()) / 2.0])
}
/// Where the curve is real: the ends of its pieces, from the left
fn ends(a: &[f64; 5]) -> Vec<f64> {
    let g = |x: f64| { let l = a[0] * x + a[2]; l * l + 4.0 * (((x + a[1]) * x + a[3]) * x + a[4]) };
    let m = 2.0 + a.iter().map(|x| x.abs()).fold(0.0, f64::max) * 2.0 + a[0] * a[0];
    let m = m.min(1e4);
    let n = 20_000;
    let at = |k: i32| -m + 2.0 * m * k as f64 / n as f64;
    (0..n).filter(|k| (g(at(*k)) < 0.0) != (g(at(k + 1)) < 0.0)).map(|k| {
        let (mut lo, mut hi) = (at(k), at(k + 1));
        for _ in 0..60 { let t = (lo + hi) / 2.0; if (g(t) < 0.0) == (g(lo) < 0.0) { lo = t } else { hi = t } }
        (lo + hi) / 2.0
    }).collect()
}
/// The real curve inside a window
fn drawn(mut p: Picture, a: &[f64; 5], x: P, y: P, n: usize) -> Picture {
    let e = ends(a);
    let mut pieces: Vec<P> = e.chunks(2).map(|w| if w.len() == 2 { [w[0], w[1]] } else { [w[0], x[1]] }).collect();
    pieces.retain(|w| w[0] < x[1]);
    for w in pieces {
        // Denser near the ends, where the curve stands upright
        let to = w[1].min(x[1]);
        let at = |k: usize| { let t = k as f64 / n as f64; let u = if to < w[1] || w[1] == x[1] { t * t } else { (1.0 - (std::f64::consts::PI * t).cos()) / 2.0 }; w[0] + (to - w[0]) * u };
        let both: Vec<[f64; 2]> = (0..=n).map(|k| sides(a, at(k)).unwrap_or_else(|| { let t = -(a[0] * at(k) + a[2]) / 2.0; [t, t] })).collect();
        for s in 0..2 {
            let v: Vec<P> = (0..=n).map(|k| [at(k), both[k][s]]).filter(|q| q[1] >= y[0] - (y[1] - y[0]) && q[1] <= y[1] + (y[1] - y[0])).map(|q| [q[0], q[1].clamp(y[0], y[1])]).collect();
            let v: Vec<P> = { let cut = v.iter().position(|q| q[0] > w[0] && (q[1] == y[0] || q[1] == y[1])).map_or(v.len(), |k| k + 1); v[..cut].to_vec() };
            if v.len() > 1 { p = p.line(v, "series1", 2.0) }
        }
    }
    p
}
/// Two points, the line through them, the third point on it and its mirror image, which is the sum.
pub fn sum(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(c) = coefficients(&a[0]) else { return cx.refuse(No::Input, "This draws an elliptic curve") };
    let r = cx.value(&Expr::call("EllipticAdd", a.to_vec()))?;
    let at = |e: &Expr| -> Option<P> { Some([num(&e.at(0)?)?, num(&e.at(1)?)?]) };
    let (Some(p), Some(q)) = (at(&a[1]), at(&a[2])) else { return cx.refuse(No::Unsupported, "O, the point at infinity, has no place in a picture") };
    let k = values(&c);
    let back = |p: P| [p[0], -p[1] - k[0] * p[0] - k[2]];
    let s = at(&r);
    let t = s.map(back);
    let all: Vec<P> = [Some(p), Some(q), s, t].into_iter().flatten().collect();
    if all.iter().flatten().any(|x| x.abs() > 1e4) { return cx.refuse(No::Unsupported, "These points lie too far from each other for one picture") }
    let low = ends(&k).first().copied().unwrap_or(-1.0);
    let (mut l, mut h) = (low, low + 1.0);
    let (mut d, mut u) = (-1.0f64, 1.0f64);
    for q in &all { l = l.min(q[0]); h = h.max(q[0]); d = d.min(q[1]); u = u.max(q[1]) }
    let (w, v) = (0.25 * (h - l) + 0.3, 0.25 * (u - d));
    let (x, y) = ([l - w, h + w], [d - v, u + v]);
    let mut pic = drawn(paper(x, y), &k, x, y, cx.fine(240));
    // The line as far as the window goes
    let line = |a: P, b: P| -> Option<[P; 2]> {
        let (e, f) = (b[0] - a[0], b[1] - a[1]);
        let hit: Vec<f64> = [(x[0] - a[0], e), (x[1] - a[0], e), (y[0] - a[1], f), (y[1] - a[1], f)].into_iter().filter(|z| z.1 != 0.0).map(|z| z.0 / z.1).filter(|t| { let q = [a[0] + t * e, a[1] + t * f]; q[0] >= x[0] - 1e-9 && q[0] <= x[1] + 1e-9 && q[1] >= y[0] - 1e-9 && q[1] <= y[1] + 1e-9 }).collect();
        let (s, t) = (hit.iter().copied().fold(f64::INFINITY, f64::min), hit.iter().copied().fold(f64::NEG_INFINITY, f64::max));
        (s < t).then(|| [[a[0] + s * e, a[1] + s * f], [a[0] + t * e, a[1] + t * f]])
    };
    // Through one point twice goes the tangent, which meets the curve at t again, or there too
    let other = if p != q { Some(q) } else { t.filter(|t| *t != p) };
    if let Some(l) = line(p, other.unwrap_or([p[0], p[1] + 1.0])) { pic = pic.line(l, "series2", 1.5) }
    if let (Some(s), Some(t)) = (s, t) { pic = pic.line([t, s], "dim", 1.0) }
    let mark = |pic: Picture, p: P, n: &str, c: &str| pic.disc(p, 0.012 * (x[1] - x[0]), c).text([p[0] + 0.02 * (x[1] - x[0]), p[1] + 0.02 * (y[1] - y[0])], n, "ink", 1);
    pic = mark(pic, p, "P", "series2");
    if p != q { pic = mark(pic, q, "Q", "series2") }
    if let Some(s) = s { pic = mark(pic, s, if p == q { "2P" } else { "P + Q" }, "series3") }
    done(pic.say(if s.is_some() { "The curve, the line through both points, the third point on it, and the sum opposite to that one" } else { "The curve and the upright line through both points: their sum is the point at infinity" }).done())
}
pub fn modulo(cx: &mut Cx, a: &[Expr]) -> R {
    let v = cx.value(&Expr::call("EllipticPointsModulo", a.to_vec()))?;
    let p = a[1].as_i64().unwrap_or(2);
    if p > 200 { return cx.refuse(No::Unsupported, "This picture is drawn for primes up to 200") }
    let m = p as f64;
    let mut pic = Picture::new([-0.09 * m - 0.5, m], [-0.09 * m - 0.5, m]);
    let step = [1, 2, 5, 10, 20, 50].into_iter().find(|s| p / s <= 10).unwrap_or(50);
    for k in (0..p).step_by(step as usize) { let t = k as f64; pic = pic.line([[t, 0.0], [t, m - 1.0]], "faint", 1.0).line([[0.0, t], [m - 1.0, t]], "faint", 1.0).text([t, -0.06 * m - 0.2], k.to_string(), "dim", 0).text([-0.02 * m - 0.2, t], k.to_string(), "dim", -1) }
    for k in 0..v.len() { if let Some(q) = v.at(k).and_then(|q| Some([num(&q.at(0)?)?, num(&q.at(1)?)?])) { pic = pic.disc(q, (0.007 * m).max(0.12), "series1") } }
    done(pic.say(say!("The {n} points with coordinates from 0 to {m}", n = Expr::from(v.len() as i64), m = Expr::from(p - 1))).done())
}
/// The points of a lattice in the plane, the two vectors that were given and two short ones.
pub fn lattice(cx: &mut Cx, a: &[Expr]) -> R {
    let short = cx.value(&Expr::call("LatticeReduce", vec![a[0].clone()]))?;
    let two = |e: &Expr| -> Option<[P; 2]> { let r = |k| -> Option<P> { let r = e.at(k)?; Some([num(&r.at(0)?)?, num(&r.at(1)?)?]) }; Some([r(0)?, r(1)?]) };
    let (Some(b), Some(s)) = (two(&a[0]), two(&short)) else { return cx.refuse(No::Input, "This draws two vectors with two whole numbers each") };
    let f = num(&a[1]).filter(|f| *f > 0.0).unwrap_or_else(|| (b.iter().chain(&s).flatten().fold(1.0f64, |m, x| m.max(x.abs())) * 1.2).ceil());
    let cell = (s[0][0] * s[1][1] - s[0][1] * s[1][0]).abs();
    let mut p = paper([-f, f], [-f, f]);
    if 4.0 * f * f / cell < 4000.0 {
        // c[0] s[0] + c[1] s[1] inside of the window
        let long = |v: P| v[0].hypot(v[1]);
        let n = [(2.0 * f * long(s[1]) * 1.5 / cell).ceil() as i64, (2.0 * f * long(s[0]) * 1.5 / cell).ceil() as i64];
        for j in -n[0]..=n[0] { for k in -n[1]..=n[1] { let q = [j as f64 * s[0][0] + k as f64 * s[1][0], j as f64 * s[0][1] + k as f64 * s[1][1]]; if q[0].abs() <= f && q[1].abs() <= f { p = p.disc(q, 0.011 * f, "dim") } } }
    }
    let arrow = |p: Picture, v: P, c: &str, w: f64| { let l = v[0].hypot(v[1]); let u = [v[0] / l, v[1] / l]; let h = (0.06 * f).min(0.5 * l); let m = [v[0] - h * u[0], v[1] - h * u[1]]; p.line([[0.0, 0.0], m], c, w).area([v, [m[0] - 0.4 * h * u[1], m[1] + 0.4 * h * u[0]], [m[0] + 0.4 * h * u[1], m[1] - 0.4 * h * u[0]]], c) };
    for v in s { p = arrow(p, v, "series2", 4.0) }
    for v in b { p = arrow(p, v, "series1", 2.0) }
    for k in 0..2 {
        let new = Expr::list((0..2).map(|j| if j == k { Expr::list(vec![Expr::sym("x"), Expr::sym("y")]) } else { a[0].at(j).unwrap_or_else(Expr::null) }).collect());
        p = p.handle(b[k], Way::Plane([[-f, f]; 2]), &["x", "y"], &[("#", new), ("Frame", Expr::from(f as i64))]).grip(say!("the vector {k}", k = Expr::from(k as i64 + 1)), Some([1, 1]));
    }
    let show = |v: P| format!("({}, {})", figure(v[0]), figure(v[1]));
    done(p.say(say!("The lattice of {a} and {b}, and the short vectors {c} and {d} that make the same one", a = show(b[0]), b = show(b[1]), c = show(s[0]), d = show(s[1]))).done())
}
/// x^2 - d y^2 = n with the whole points on it that are near
pub fn pell(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([d, n]) = a[0].args_of("PellForm").and_then(|v| Some([num(v.first()?)?, num(v.get(1)?)?])) else { return cx.refuse(No::Input, "This draws an equation x^2 - d y^2 = n") };
    if n == 0.0 || n.abs() > 1e6 || d > 1e6 { return cx.refuse(No::Unsupported, "This is drawn for d and n up to a million, and not for n = 0") }
    let far = (n.abs() + d).sqrt().max(3.0) * 4.0;
    let (x, y) = ([-far, far], [-far / d.sqrt() * 1.05, far / d.sqrt() * 1.05]);
    let mut p = paper(x, y);
    let m = cx.fine(200);
    for s in [-1.0, 1.0] {
        // One branch as x = +- sqrt(n + d y^2), or as y = +- sqrt((x^2 - n)/d)
        let v: Vec<P> = (0..=m).map(|k| -1.0 + 2.0 * k as f64 / m as f64).map(|t| if n > 0.0 { let v = t * y[1]; [s * (n + d * v * v).sqrt(), v] } else { let u = t * x[1]; [u, s * ((u * u - n) / d).sqrt()] }).filter(|q| q[0].abs() <= x[1] && q[1].abs() <= y[1]).collect();
        if v.len() > 1 { p = p.line(v, "series1", 2.0) }
    }
    let mut seen = 0;
    for k in y[0].ceil() as i64..=y[1] as i64 { let q = n + d * (k * k) as f64; if q < 0.0 { continue } let r = q.sqrt().round(); if r * r == q && r <= x[1] { for s in [-1.0, 1.0] { if r == 0.0 && s > 0.0 { continue } seen += 1; p = p.disc([s * r, k as f64], 0.012 * far, "series2") } } }
    done(p.say(say!("The hyperbola with {n} points on it that have whole coordinates, as far as the picture goes", n = Expr::from(seen))).done())
}
