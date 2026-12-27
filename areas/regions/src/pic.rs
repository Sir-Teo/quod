//! Pictures of plots, hulls, cells and plans, with points that can be pulled.
use crate::{exact::*, mesh::Mesh, points, read, region, tool::*};
use quod_area::draw::{num, Picture, Way};
use quod_area::{say, unit, Cx, No, Say, R};
use quod_expr::Expr;

type P = [f64; 2];
type Frame = [P; 2];
const TINTS: [&str; 4] = ["tint1", "tint2", "tint3", "tint4"];

/// The window: that of the call, so that nothing jumps while a point is pulled, or one with some room around the points.
fn window(cx: &mut Cx, given: &Expr, p: &[P]) -> R<Frame> {
    let l: Vec<Vec<f64>> = part(given).iter().map(|r| part(r).iter().filter_map(num).collect()).collect();
    match &l[..] {
        [x, y] if x.len() == 2 && y.len() == 2 && x[0] < x[1] && y[0] < y[1] => return Ok([[x[0], x[1]], [y[0], y[1]]]),
        _ if given.is_sym("Automatic") => {}
        _ => return cx.refuse(No::Input, "The frame is {{x0, x1}, {y0, y1}} with the smaller number first, or Automatic"),
    }
    let e = |k: usize| p.iter().fold([f64::MAX, f64::MIN], |m, q| [m[0].min(q[k]), m[1].max(q[k])]);
    let (x, y) = (e(0), e(1));
    if !x.iter().chain(&y).all(|v| v.is_finite() && v.abs() < 1e15) { return cx.refuse(No::Input, "These numbers are too large for a picture") }
    let w = (x[1] - x[0]).max(y[1] - y[0]).max(1e-9 * x[1].abs().max(y[1].abs())).max(1e-9);
    // At least a third as high as wide, so that a flat figure has room to be pulled
    let grow = |r: P| { let short = (w / 3.0 - (r[1] - r[0])).max(0.0) / 2.0; [r[0] - short - 0.16 * w, r[1] + short + 0.16 * w] };
    Ok([grow(x), grow(y)])
}
/// A step of the grid: 1, 2 or 5 times a power of ten, as a fraction.
fn step(w: f64) -> [i64; 2] {
    let t = 10f64.powf((w / 60.0).log10().floor());
    let k = [1.0, 2.0, 5.0, 10.0].into_iter().find(|k| k * t >= w / 60.0).unwrap_or(10.0) * t;
    if k >= 1.0 { [k.round().min(1e15) as i64, 1] } else { [1, (1.0 / k).round().min(1e12) as i64] }
}
fn frame_rule(f: &Frame) -> (&'static str, Expr) {
    ("Frame", list(f.iter().map(|r| list(r.iter().map(|x| Expr::real(*x)).collect())).collect()))
}
fn sheet(f: &Frame) -> Picture {
    Picture::new(f[0], f[1]).option("axes", Expr::sym("True"))
}
fn floats(s: &Spots) -> Vec<P> {
    s.p.iter().map(|p| [p[0].to_f64(), p[1].to_f64()]).collect()
}
/// The list with a pulled point in place `k`, in the unit that it has.
fn pulled(e: &Expr, k: usize) -> Expr {
    let new = |old: &Expr| list(["x", "y"].iter().zip(part(old)).map(|(n, o)| match o.args_of("Quantity") { Some([_, u]) => unit::quantity(Expr::sym(n), u.as_str().unwrap_or("")), _ => Expr::sym(n) }).collect());
    list(part(e).iter().enumerate().map(|(j, o)| if j != k { o.clone() } else if let Some([n, p]) = o.args_of("Rule") { call("Rule", vec![n.clone(), new(p)]) } else { new(o) }).collect())
}
fn grips(mut p: Picture, e: &Expr, at: &[P], f: &Frame, more: &dyn Fn(Expr) -> Vec<(&'static str, Expr)>) -> Picture {
    let g = step((f[0][1] - f[0][0]).max(f[1][1] - f[1][0]));
    for (k, q) in at.iter().enumerate().take(16) {
        let mut c = more(pulled(e, k));
        c.push(frame_rule(f));
        p = p.handle(*q, Way::Plane(*f), &["x", "y"], &c).bare(say!("point {k} of {n}", k = k as i64 + 1, n = at.len() as i64), Some(g));
    }
    p
}
fn wide(f: &Frame) -> f64 {
    (f[0][1] - f[0][0]).max(f[1][1] - f[1][0])
}
fn label(p: Picture, q: P, t: String, f: &Frame) -> Picture {
    let w = wide(f);
    let right = q[0] < f[0][0] + 0.75 * (f[0][1] - f[0][0]);
    p.text([q[0] + if right { 0.02 * w } else { -0.02 * w }, q[1] + 0.02 * w], t, "ink", if right { 1 } else { -1 })
}
fn dots(mut p: Picture, v: &[P], f: &Frame, colour: &str) -> Picture {
    for q in v { p = p.disc(*q, 0.008 * wide(f), colour) }
    p
}
fn size(v: f64, u: &str, k: u32) -> String {
    let n = short(v);
    match (u, k) { ("", _) => n, (u, 2) => format!("{n} {u}²"), (u, _) => format!("{n} {u}") }
}
/// A plot with the lengths of its sides, its area and its centre; the corners can be pulled.
pub fn land(cx: &mut Cx, a: &[Expr]) -> R {
    let s = points::places(cx, &a[0])?.s;
    if s.p[0].len() != 2 { return cx.refuse(No::Input, "This is about points in a plane, with two coordinates each") }
    let v = floats(&s);
    let n = v.len();
    cx.spend(2000 * (n * n) as u64)?;
    if !(3..=200).contains(&n) { return cx.refuse(No::Unsupported, "This picture is for 3 to 200 corners") }
    let f = window(cx, &a[1], &v)?;
    let mut p = sheet(&f).area(v.iter().copied(), "tint1").line(v.iter().chain(v.first()).copied(), "series1", 2.0);
    // While a corner is pulled across a side there is no area for a moment, and that is said in the picture
    let flat = s.flat();
    let whole = !tangled(&flat);
    let ar = area(&flat).to_f64();
    if n <= 16 {
        for k in 0..n {
            let (b, c) = (v[k], v[(k + 1) % n]);
            let (d, l) = ([c[0] - b[0], c[1] - b[1]], (c[0] - b[0]).hypot(c[1] - b[1]));
            // Outside of the figure, whichever way round the corners go
            let o = 0.03 * wide(&f) * if ar < 0.0 { -1.0 } else { 1.0 } / l.max(1e-300);
            let at = [(b[0] + c[0]) / 2.0 + d[1] * o, (b[1] + c[1]) / 2.0 - d[0] * o - 0.01 * wide(&f)];
            p = p.text(at, size(l, &s.unit, 1), "dim", if d[1] * ar > 0.2 * l * ar.abs() { 1 } else if d[1] * ar < -0.2 * l * ar.abs() { -1 } else { 0 });
        }
    }
    let what: Say = if whole && ar != 0.0 {
        let c = centroid(&flat).map(|x| x.to_f64());
        let t = size(ar.abs(), &s.unit, 2);
        p = p.text(c, t.clone(), "ink", 0);
        say!("A plot with {n} corners and the area {t}", n = n as i64, t)
    } else { say!("A line with {n} corners that crosses itself", n = n as i64) };
    p = dots(p, &v, &f, "series1");
    done(grips(p, &a[0], &v, &f, &|e| vec![("about", call("Hold", vec![call("LandArea", vec![e.clone()])])), ("#", e)]).say(what).done())
}
pub fn hull_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let s = plane(cx, &a[0])?;
    if s.p.len() > 1000 { return cx.refuse(No::Unsupported, "At most 1,000 points are taken here") }
    cx.spend(3000 * s.p.len() as u64)?;
    let v = floats(&s);
    let f = window(cx, &a[1], &v)?;
    let h: Vec<P> = hull(&s.flat()).iter().map(|q| [q[0].to_f64(), q[1].to_f64()]).collect();
    let p = sheet(&f).area(h.iter().copied(), "tint1").line(h.iter().chain(h.first()).copied(), "series1", 2.0);
    let p = dots(dots(p, &v, &f, "dim"), &h, &f, "series1");
    done(grips(p, &a[0], &v, &f, &|e| vec![("#", e)]).say(say!("The line around {n} points, with {h} corners", n = v.len() as i64, h = h.len() as i64)).done())
}
pub fn circle_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let s = plane(cx, &a[0])?;
    let n = s.p.len() as u64;
    if n > 1000 { return cx.refuse(No::Unsupported, "At most 1,000 points are taken here") }
    cx.spend(3000 * n + 300 * n * n)?;
    let v = floats(&s);
    let (c, r) = points::circle(&s.flat());
    let (c, r) = ([c[0].to_f64(), c[1].to_f64()], r.to_f64().sqrt());
    let f = window(cx, &a[1], &[[c[0] - r, c[1] - r], [c[0] + r, c[1] + r]])?;
    let p = sheet(&f).circle(c, r, "series1", 2.0).line([c, [c[0] + r, c[1]]], "dim", 1.0).text([c[0] + r / 2.0, c[1] + 0.015 * wide(&f)], size(r, &s.unit, 1), "dim", 0);
    let p = dots(dots(p, &v, &f, "ink"), &[c], &f, "series1");
    done(grips(p, &a[0], &v, &f, &|e| vec![("#", e)]).say(say!("The smallest circle around {n} points, with the radius {r}", n = v.len() as i64, r = size(r, &s.unit, 1))).done())
}
pub fn triangles_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let s = plane(cx, &a[0])?;
    let n = s.p.len() as u64;
    if n > 1000 { return cx.refuse(No::Unsupported, "At most 1,000 points are taken here") }
    cx.spend(3000 * n + 60 * n * n)?;
    let mut q = s.flat();
    q.sort_by(order);
    q.dedup();
    let t = points::delaunay(&q);
    if t.is_empty() { return cx.refuse(No::Undefined, "There is no triangle between these points: there have to be three that do not lie on one line") }
    let v = floats(&s);
    let w: Vec<P> = q.iter().map(|q| [q[0].to_f64(), q[1].to_f64()]).collect();
    let f = window(cx, &a[1], &v)?;
    let mut p = sheet(&f);
    for (k, t) in t.iter().enumerate() { p = p.area(t.map(|k| w[k]), TINTS[k % 4]) }
    for t in &t { p = p.line([t[0], t[1], t[2], t[0]].map(|k| w[k]), "series1", 1.5) }
    let p = dots(p, &v, &f, "ink");
    done(grips(p, &a[0], &v, &f, &|e| vec![("#", e)]).say(if t.len() == 1 { say!("{n} points joined to one triangle", n = v.len() as i64) } else { say!("{n} points joined to {t} triangles", n = v.len() as i64, t = t.len() as i64) }).done())
}
pub fn voronoi_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let list_ = points::places(cx, &a[0])?;
    let plain = if read::are_points(&a[0]) { a[0].clone() } else { list(a[0].args().iter().map(|r| r.args()[1].clone()).collect()) };
    let v = floats(&list_.s);
    if v.len() > 300 { return cx.refuse(No::Unsupported, "This picture is for up to 300 points") }
    let f = window(cx, &a[1], &v)?;
    let c = points::cells(cx, &plain, &frame_rule(&f).1)?;
    // Neighbours get different colours: with six there is always one left for a map, taken greedily by few neighbours first
    let mut near: Vec<Vec<usize>> = vec![vec![]; c.cells.len()];
    for t in &c.t { for k in 0..3 { let (i, j) = (t[k], t[(k + 1) % 3]); near[i].push(j); near[j].push(i) } }
    let mut paint = vec![usize::MAX; c.cells.len()];
    for k in 0..paint.len() { paint[k] = (0..4).find(|x| near[k].iter().all(|j| paint[*j] != *x)).unwrap_or(k % 4) }
    let mut p = sheet(&f);
    for (k, q) in c.cells.iter().enumerate() {
        let q: Vec<P> = q.iter().map(|q| [q[0].to_f64(), q[1].to_f64()]).collect();
        if q.len() < 3 { continue }
        p = p.area(q.iter().copied(), TINTS[paint[k]]).line(q.iter().chain(q.first()).copied(), "series1", 1.0);
    }
    p = dots(p, &v, &f, "ink");
    if v.len() <= 40 { for (k, q) in v.iter().enumerate() { if let Some(n) = &list_.names[k] { p = label(p, *q, n.clone(), &f) } } }
    done(grips(p, &a[0], &v, &f, &|e| vec![("#", e)]).say(say!("Around each of {n} points the part of the plane that is nearer to it than to any other", n = v.len() as i64)).done())
}
/// The places, the one who asks, and the way to the nearest.
pub fn plan(cx: &mut Cx, a: &[Expr]) -> R {
    let mut l = points::places(cx, &a[0])?;
    let q = l.s.also(cx, &a[1])?;
    if q.len() != 2 { return cx.refuse(No::Unsupported, "Only a plan in a plane can be drawn") }
    if l.names.len() > 200 { return cx.refuse(No::Unsupported, "This picture is for up to 200 places") }
    let v = floats(&l.s);
    let me = [q[0].to_f64(), q[1].to_f64()];
    let f = window(cx, &a[2], &[&v[..], &[me]].concat())?;
    let k = (0..v.len()).min_by(|i, j| square(&l.s.p[*i], &q).cmp(&square(&l.s.p[*j], &q))).unwrap_or(0);
    let r = (v[k][0] - me[0]).hypot(v[k][1] - me[1]);
    let mut p = sheet(&f).circle(me, r, "faint", 1.5).line([me, v[k]], "series2", 2.0);
    p = dots(p, &v, &f, "series1").disc(me, 0.012 * wide(&f), "series2");
    if v.len() <= 40 { for (k, q) in v.iter().enumerate() { if let Some(n) = &l.names[k] { p = label(p, *q, n.clone(), &f) } } }
    let new = list(["x", "y"].iter().zip(part(&a[1])).map(|(n, o)| match o.args_of("Quantity") { Some([_, u]) => unit::quantity(Expr::sym(n), u.as_str().unwrap_or("")), _ => Expr::sym(n) }).collect());
    let g = step(wide(&f));
    let name = l.names[k].clone().unwrap_or_else(|| read::said_point(&l.s.point(&l.s.p[k])));
    done(p.handle(me, Way::Plane(f), &["x", "y"], &[("#2", new), frame_rule(&f)]).grip("where you are", Some(g)).say(say!("The nearest is {name}, {r} away", name, r = size(r, &l.s.unit, 1))).done())
}
/// Regions in the plane, one over the other.
pub fn region_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let all: Vec<Expr> = if matches!(a[0].head_name(), Some("RegionUnion" | "RegionIntersection" | "RegionDifference")) { a[0].args().to_vec() } else { vec![a[0].clone()] };
    if let Some(m) = region::solid(cx, &a[0])? { return if m.wide() == 2 { flat_mesh(cx, &m) } else { done(crate::mesh::show(&m, &|_| 0, &read::said_shape(&a[0]))) } }
    if matches!(a[0].head_name(), Some("Ball" | "Cuboid" | "Cylinder" | "Cone")) {
        // The library for pictures has these shapes; units are of no use there
        let bare = a[0].rebuild_with(&|t| t.args_of("Quantity").map(|q| q[0].clone()), &mut |t| t);
        return done(crate::mesh::titled(list(vec![bare]), &read::said_shape(&a[0])));
    }
    let mut lines = vec![];
    for e in &all { lines.push(region::outline(cx, e)?) }
    let v: Vec<P> = lines.iter().flat_map(|l| l.0.iter().copied()).collect();
    let mut at = vec![];
    if !a[1].is_sym("None") { let q = spots(cx, &list(vec![a[1].clone()]))?; if q.p[0].len() == 2 { at = floats(&q) } }
    let f = window(cx, &Expr::sym("Automatic"), &[&v[..], &at[..]].concat())?;
    let mut p = sheet(&f);
    for (k, (l, full)) in lines.iter().enumerate() { if *full { p = p.area(l.iter().copied(), TINTS[k % 4]) } }
    for (k, (l, _)) in lines.iter().enumerate() { p = p.line(l.iter().copied(), ["series1", "series2", "series3", "series4"][k % 4], 2.0) }
    done(dots(p, &at, &f, "ink").say(if let [_] = &all[..] { say!("{shape}", shape = read::said_shape(&a[0])) } else { say!("{n} regions in the plane", n = lines.len() as i64) }).done())
}
pub fn overlap_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let mut s = spots(cx, &list(vec![list(vec![a[0].clone(), a[1].clone()])]))?;
    let d = s.also(cx, &list(vec![a[2].clone(), a[2].clone()]))?.remove(0).to_f64();
    let (r, t) = (s.p[0][0].to_f64(), s.p[0][1].to_f64());
    let f = window(cx, &Expr::sym("Automatic"), &[[-r, -r], [r, r], [d - t, -t], [d + t, t]])?;
    let mut p = sheet(&f);
    if d < r + t && d > (r - t).abs() {
        // Where the circles meet, seen from each centre
        let x = (d * d + r * r - t * t) / (2.0 * d);
        let (u, w) = ((x / r).clamp(-1.0, 1.0).acos(), ((d - x) / t).clamp(-1.0, 1.0).acos());
        let arc = |c: f64, r: f64, m: f64, h: f64| (0..=60).map(move |k| { let a = m - h + 2.0 * h * k as f64 / 60.0; [c + r * a.cos(), r * a.sin()] });
        p = p.area(arc(0.0, r, 0.0, u).chain(arc(d, t, std::f64::consts::PI, w)), "tint3");
    } else if d < r + t { let (c, q) = if r < t { (0.0, r) } else { (d, t) }; p = p.area((0..=80).map(|k| { let a = std::f64::consts::TAU * k as f64 / 80.0; [c + q * a.cos(), q * a.sin()] }), "tint3") }
    done(p.circle([0.0, 0.0], r, "series1", 2.0).circle([d, 0.0], t, "series2", 2.0).say("Two circles and the part that they share").done())
}
/// Triangles and other pieces in a plane.
pub fn flat_mesh(cx: &mut Cx, m: &Mesh) -> R {
    let q = |k: &u32| { let p = m.at(*k); [p[0], p[1]] };
    let v: Vec<P> = m.f.iter().flatten().map(q).collect();
    let f = window(cx, &Expr::sym("Automatic"), &v)?;
    let mut p = sheet(&f);
    for (k, t) in m.f.iter().enumerate() { p = p.area(t.iter().map(q), TINTS[k % 4]) }
    for t in &m.f { p = p.line(t.iter().chain(t.first()).map(q), "series1", 1.5) }
    done(p.say(if m.f.len() == 1 { "A mesh of one piece in the plane".into() } else { say!("A mesh of {f} pieces in the plane", f = m.f.len() as i64) }).done())
}
