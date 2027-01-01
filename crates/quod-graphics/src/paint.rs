//! Colours that follow the height or the place, and conditions that cut a picture out of a larger one.
use crate::color::{tinted, Rgb};
use crate::mesh::{clip, unit, Mesh, Scene3, Surface, P3};
use crate::options::{painted, Opts};
use crate::prog::{Aid, Prog};
use crate::scene::*;
use quod_expr::Expr;

/// So many colours at most, so that a picture stays small.
const SHADES: usize = 40;
/// The colours along one direction, and which it is.
fn colours(o: &Opts, usual: usize, ends: &[(f64, f64)]) -> Result<Option<(usize, Vec<Rgb>)>, String> {
    let Some(v) = &o.paint else { return Ok(None) };
    // Which argument counts is known before the numbers are
    let k = painted(v, &|t| t)?.0.unwrap_or(usual);
    let Some((lo, hi)) = ends.get(k).copied() else { return Err(format!("ColorFunction gets {} here", if ends.len() == 2 { "x and y" } else { "x, y and z" })) };
    let s = if o.raw { painted(v, &|t| lo + (hi - lo) * t)?.1 } else { painted(v, &|t| t)?.1 };
    Ok(Some((k, s)))
}
/// Curves and points in colours that follow their height, or their place from left to right.
pub(crate) fn curves(f: &mut Scene2, o: &Opts) -> Result<bool, String> {
    let part = |a: &AxisSpec, v: f64| if a.log { (v / a.lo).ln() / (a.hi / a.lo).ln() } else { (v - a.lo) / (a.hi - a.lo) };
    // The colours are spread over what is drawn, and not over the empty border
    let mut e = [(f64::INFINITY, f64::NEG_INFINITY); 2];
    let mut see = |p: &P2| if p.iter().all(|x| x.is_finite()) && p[1] >= f.y.lo && p[1] <= f.y.hi { for k in 0..2 { e[k] = (e[k].0.min(p[k]), e[k].1.max(p[k])) } };
    for i in &f.items { match i { Item::Lines { style: Style { paint: Paint::Series(_), .. }, paths } => paths.iter().flatten().for_each(&mut see), Item::Dots { style: Style { paint: Paint::Series(_), .. }, pts, .. } => pts.iter().for_each(&mut see), _ => {} } }
    let Some((k, s)) = colours(o, 1, &e)? else { return Ok(false) };
    let axis = if k == 0 { &f.x } else { &f.y };
    let (lo, hi) = (part(axis, e[k].0), part(axis, e[k].1));
    let shade = |p: &P2| if hi > lo { (((part(axis, p[k]) - lo) / (hi - lo)).clamp(0.0, 1.0) * SHADES as f64) as usize } else { SHADES / 2 }.min(SHADES - 1);
    let rgb = |b: usize| Paint::Rgb(tinted((b as f64 + 0.5) / SHADES as f64, &s));
    let mut out = vec![];
    for i in std::mem::take(&mut f.items) {
        match &i {
            Item::Lines { style, paths } if matches!(style.paint, Paint::Series(_)) => {
                let mut by: Vec<Vec<Vec<P2>>> = vec![vec![]; SHADES];
                for p in paths {
                    for w in p.windows(2) {
                        // A long piece is cut where its colour changes
                        let (a, b) = (shade(&w[0]) as i64, shade(&w[1]) as i64);
                        let n = (a - b).unsigned_abs().max(1) as usize;
                        for j in 0..n {
                            let at = |t: f64| if t <= 0.0 { w[0] } else if t >= 1.0 { w[1] } else { std::array::from_fn(|k| w[0][k] + (w[1][k] - w[0][k]) * t) };
                            let (u, v) = (at(j as f64 / n as f64), at((j + 1) as f64 / n as f64));
                            let c = &mut by[shade(&std::array::from_fn(|k| 0.5 * (u[k] + v[k])))];
                            match c.last_mut() { Some(l) if l.last() == Some(&u) => l.push(v), _ => c.push(vec![u, v]) }
                        }
                    }
                }
                let st = *style;
                // The curve itself stays below, so that it can be followed and named
                out.push(i);
                out.extend(by.into_iter().enumerate().filter(|b| !b.1.is_empty()).map(|(b, paths)| Item::Lines { style: Style { paint: rgb(b), width: st.width + 0.5, ..st }, paths }));
            }
            Item::Dots { style, pts, open, size, labels, .. } if matches!(style.paint, Paint::Series(_)) => {
                let mut by: Vec<(Vec<P2>, Vec<String>)> = vec![(vec![], vec![]); SHADES];
                for (j, p) in pts.iter().enumerate() { let b = &mut by[shade(p)]; b.0.push(*p); if let Some(l) = labels.get(j) { b.1.push(l.clone()) } }
                let (st, open, size) = (*style, *open, *size);
                out.push(i);
                out.extend(by.into_iter().enumerate().filter(|b| !b.1 .0.is_empty()).map(|(b, (pts, labels))| Item::Dots { style: Style { paint: rgb(b), ..st }, pts, open, size, labels, rows: vec![] }));
            }
            _ => out.push(i),
        }
    }
    f.items = out;
    Ok(true)
}
/// Surfaces in bands of colour that follow the height or another direction.
pub(crate) fn surfaces(f: &mut Scene3, o: &Opts) -> Result<(), String> {
    let mut e = [(f64::INFINITY, f64::NEG_INFINITY); 3];
    for p in f.surfaces.iter().flat_map(|s| &s.mesh.pos) { for k in 0..3 { e[k] = (e[k].0.min(p[k]), e[k].1.max(p[k])) } }
    let Some((k, s)) = colours(o, 2, &e)? else { return Ok(()) };
    let n = 24;
    let (lo, hi) = e[k];
    let mut out = vec![];
    for t in std::mem::take(&mut f.surfaces) {
        let mut rest = t.mesh;
        for b in 0..n {
            let c = Paint::Rgb(tinted((b as f64 + 0.5) / n as f64, &s));
            let mut m = std::mem::take(&mut rest);
            if b + 1 < n && hi > lo {
                let at = lo + (hi - lo) * (b + 1) as f64 / n as f64;
                rest = m.clone();
                clip(&mut rest, k, at, -1.0);
                clip(&mut m, k, at, 1.0);
            }
            if !m.tri.is_empty() { out.push(Surface { mesh: m, paint: Some(c), lines: t.lines, alpha: t.alpha }) }
        }
    }
    f.surfaces = out;
    Ok(())
}
/// A condition as a function of some of the variables, true or false at a place.
fn condition(c: &Expr, n: usize, aid: &Aid) -> Result<Prog, String> {
    let v: Vec<Expr> = ["x$", "y$", "z$"][..n].iter().map(|s| Expr::sym(s)).collect();
    let how = || format!("RegionFunction gets {n} numbers here: Function[{{x, y{}}}, x^2 + y^2 < 2]", if n == 3 { ", z" } else { "" });
    let b = match c.args_of("Function") {
        Some([b]) => b.rebuild_with(&|x| x.args_of("Slot").and_then(|a| v.get(a.first().and_then(Expr::as_i64).unwrap_or(1).max(1) as usize - 1).cloned()), &mut |x| x),
        Some([p, b]) => { let p: Vec<Expr> = p.args_of("List").map_or_else(|| vec![p.clone()], <[Expr]>::to_vec); if p.len() > n { return Err(how()) } p.iter().zip(&v).fold(b.clone(), |b, (p, v)| b.subst_raw(p, v)) }
        _ => return Err(how()),
    };
    Prog::with(&Expr::call("Boole", vec![b]), &v, aid)
}
/// Only the part of each surface where the condition holds. A triangle on the border is cut along it.
pub(crate) fn cut3(f: &mut Scene3, c: &Expr, aid: &Aid) -> Result<(), String> {
    let p = condition(c, 3, aid)?;
    let inside = |q: &P3| p.f(q) > 0.5;
    for s in &mut f.surfaces { cut(&mut s.mesh, &inside) }
    f.surfaces.retain(|s| !s.mesh.tri.is_empty());
    if f.surfaces.is_empty() { return Err("No part of the surface satisfies the RegionFunction".into()) }
    Ok(())
}
fn cut(m: &mut Mesh, inside: &dyn Fn(&P3) -> bool) {
    use std::collections::HashMap;
    let on: Vec<bool> = m.pos.iter().map(inside).collect();
    let mut made: HashMap<(u32, u32), u32> = HashMap::new();
    let mut tri = vec![];
    for t in std::mem::take(&mut m.tri) {
        let n = t.iter().filter(|i| on[**i as usize]).count();
        if n == 3 { tri.push(t); continue }
        if n == 0 { continue }
        let mut poly = vec![];
        for e in 0..3 {
            let (a, b) = (t[e], t[(e + 1) % 3]);
            if on[a as usize] { poly.push(a) }
            if on[a as usize] != on[b as usize] {
                let (i, o) = if on[a as usize] { (a, b) } else { (b, a) };
                poly.push(*made.entry((i, o)).or_insert_with(|| {
                    let mix = |t: f64| -> P3 { let (p, q) = (m.pos[i as usize], m.pos[o as usize]); std::array::from_fn(|k| p[k] + (q[k] - p[k]) * t) };
                    let (mut lo, mut hi) = (0.0, 1.0);
                    for _ in 0..24 { let t = 0.5 * (lo + hi); if inside(&mix(t)) { lo = t } else { hi = t } }
                    let (u, v) = (m.nor[i as usize], m.nor[o as usize]);
                    let (r, s) = (m.uv[i as usize], m.uv[o as usize]);
                    m.pos.push(mix(lo));
                    m.nor.push(unit(std::array::from_fn(|k| u[k] + (v[k] - u[k]) * lo)));
                    m.uv.push(std::array::from_fn(|k| r[k] + (s[k] - r[k]) * lo as f32));
                    m.pos.len() as u32 - 1
                }));
            }
        }
        for i in 1..poly.len().saturating_sub(1) { tri.push([poly[0], poly[i], poly[i + 1]]) }
    }
    m.tri = tri;
}
/// The part of curves where a condition on the two coordinates holds.
pub(crate) fn cut1(s: &mut Scene2, c: &Expr, aid: &Aid) -> Result<(), String> {
    let p = condition(c, 2, aid).map_err(|_| "RegionFunction gets x and y at a curve given by an equation: Function[{x, y}, x > 0]")?;
    let b = c.args();
    if let [b] = b { if b.to_string().contains("#3") { return Err("A curve given by an equation has no third number for RegionFunction".into()) } }
    let inside = |q: P2| p.f(&q) > 0.5;
    for i in &mut s.items {
        if let Item::Lines { paths, .. } = i { *paths = paths.iter().flat_map(|l| parts(l, &inside)).collect() }
        if let Item::Dots { pts, .. } = i { pts.retain(|q| inside(*q)) }
    }
    if s.items.iter().any(|i| match i { Item::Lines { paths, .. } => !paths.is_empty(), Item::Dots { pts, .. } => !pts.is_empty(), _ => false }) { Ok(()) } else { Err("No part of the curve satisfies the RegionFunction".into()) }
}
/// The pieces of a line inside, each up to the border and not only to its last corner before it.
fn parts(l: &[P2], inside: &dyn Fn(P2) -> bool) -> Vec<Vec<P2>> {
    let edge = |a: P2, b: P2| {
        let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..40 { let t = 0.5 * (lo + hi); if inside(at(t)) { lo = t } else { hi = t } }
        at(lo)
    };
    let (mut all, mut now) = (vec![], vec![]);
    for (k, q) in l.iter().enumerate() {
        let on = inside(*q);
        if k > 0 && on && now.is_empty() { now.push(edge(*q, l[k - 1])) }
        if on { now.push(*q) } else if let Some(p) = now.last().copied() { now.push(edge(p, *q)); all.push(std::mem::take(&mut now)) }
    }
    all.push(now);
    all.retain(|p| p.len() > 1);
    all
}
/// The same for colours and contour lines in the plane. The condition may speak of a third number, which is the value `f` of
/// the variables `v`.
pub(crate) fn cut2(s: &mut Scene2, c: &Expr, f: &Expr, v: &[Expr; 2], aid: &Aid) -> Result<(), String> {
    let at = [Expr::sym("x$"), Expr::sym("y$")];
    let z = f.subst_raw(&v[0], &at[0]).subst_raw(&v[1], &at[1]);
    let c = &match c.args_of("Function") {
        Some([p, b]) if p.args_of("List").is_some_and(|p| p.len() == 3) => {
            let p = p.args();
            Expr::call("Function", vec![Expr::list(at.to_vec()), b.subst_raw(&p[0], &at[0]).subst_raw(&p[1], &at[1]).subst_raw(&p[2], &z)])
        }
        Some([b]) => Expr::call("Function", vec![b.rebuild_with(&|x| x.args_of("Slot").filter(|a| a.first().and_then(Expr::as_i64) == Some(3)).map(|_| z.clone()), &mut |x| x)]),
        _ => c.clone(),
    };
    let p = condition(c, 2, aid)?;
    let inside = |x: f64, y: f64| p.f(&[x, y]) > 0.5;
    let mut some = false;
    for i in &mut s.items {
        match i {
            Item::Raster { nx, ny, rect, v, .. } => for j in 0..*ny { for i in 0..*nx {
                let (x, y) = (rect[0] + (rect[1] - rect[0]) * (i as f64 + 0.5) / *nx as f64, rect[2] + (rect[3] - rect[2]) * (j as f64 + 0.5) / *ny as f64);
                if inside(x, y) { some |= v[j * *nx + i].is_finite() } else { v[j * *nx + i] = f32::NAN }
            } },
            Item::Lines { paths, .. } => *paths = paths.iter().flat_map(|p| parts(p, &|q| inside(q[0], q[1]))).collect(),
            _ => {}
        }
    }
    if some { Ok(()) } else { Err("No part of the picture satisfies the RegionFunction".into()) }
}
/// The image of a rectangle under two functions: its area, its border, and the lines where one of the numbers stays the same.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sheet(x: &Expr, y: &Expr, v: &[Expr; 2], r: [(f64, f64); 2], want: &crate::plot::Want, aid: &Aid) -> Result<Scene, String> {
    let (p, q) = (Prog::with(x, v, aid)?, Prog::with(y, v, aid)?);
    let n = 96usize;
    let at = |s: f64, t: f64| -> P2 { let a = [r[0].0 + (r[0].1 - r[0].0) * s, r[1].0 + (r[1].1 - r[1].0) * t]; [p.f(&a), q.f(&a)] };
    let g: Vec<P2> = (0..=n).flat_map(|j| (0..=n).map(move |i| (i, j))).map(|(i, j)| at(i as f64 / n as f64, j as f64 / n as f64)).collect();
    let ok = |p: &P2| p.iter().all(|x| x.is_finite());
    let e = |k: usize| g.iter().filter(|p| ok(p)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
    let (mut rx, mut ry) = (e(0), e(1));
    if !(rx.0 <= rx.1) { return Err("There is nothing to draw: the point has no real coordinates in this range".into()) }
    let pad = |r: (f64, f64)| { let m = 0.05 * (r.1 - r.0); if m > 0.0 { (r.0 - m, r.1 + m) } else { (r.0 - 1.0, r.1 + 1.0) } };
    (rx, ry) = (want.x.unwrap_or(pad(rx)), want.y.unwrap_or(pad(ry)));
    if want.equal { crate::plot::equalize(&mut rx, &mut ry, want, (want.x.is_some(), want.y.is_some())) }
    // Pieces may lie over each other, so what is covered is marked square by square
    let (nx, ny) = (480usize, 300usize);
    let mut c = vec![f32::NAN; nx * ny];
    let px = |p: P2| [(p[0] - rx.0) / (rx.1 - rx.0) * nx as f64, (p[1] - ry.0) / (ry.1 - ry.0) * ny as f64];
    for j in 0..n { for i in 0..n {
        let k = j * (n + 1) + i;
        let s = [g[k], g[k + 1], g[k + n + 2], g[k + n + 1]];
        if !s.iter().all(ok) { continue }
        let s = s.map(px);
        for t in [[s[0], s[1], s[2]], [s[0], s[2], s[3]]] {
            let d = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1]);
            if d == 0.0 { continue }
            let b = |k: usize, m: usize| { let (a, b) = (t[0][k].min(t[1][k]).min(t[2][k]), t[0][k].max(t[1][k]).max(t[2][k])); ((a - 0.5).floor().max(0.0) as usize, ((b + 0.5).ceil().max(0.0) as usize).min(m)) };
            let ((i0, i1), (j0, j1)) = (b(0, nx), b(1, ny));
            for v in j0..j1 { for u in i0..i1 {
                let (x, y) = (u as f64 + 0.5 - t[0][0], v as f64 + 0.5 - t[0][1]);
                let (a, b) = ((x * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * y) / d, ((t[1][0] - t[0][0]) * y - x * (t[1][1] - t[0][1])) / d);
                if a >= -1e-6 && b >= -1e-6 && a + b <= 1.0 + 1e-6 { c[v * nx + u] = 1.0 }
            } }
        }
    } }
    let run = |f: &dyn Fn(f64) -> P2| { let p: Vec<P2> = (0..=240).map(|k| f(k as f64 / 240.0)).collect(); p.split(|q| !ok(q)).filter(|p| p.len() > 1).map(<[P2]>::to_vec).collect::<Vec<_>>() };
    let thin: Vec<Vec<P2>> = (1..10).flat_map(|k| { let s = k as f64 / 10.0; [run(&|t| at(s, t)), run(&|t| at(t, s))].concat() }).collect();
    let border: Vec<Vec<P2>> = [0.0, 1.0].iter().flat_map(|s| [run(&|t| at(*s, t)), run(&|t| at(t, *s))].concat()).collect();
    let items = vec![
        Item::Raster { nx, ny, rect: [rx.0, rx.1, ry.0, ry.1], v: c, lo: 0.0, hi: 2.0, diverging: false, levels: vec![], tint: vec![[0x7d, 0xb2, 0xee]], cells: false },
        Item::Lines { style: Style { width: 1.0, ..Style::series(0) }.alpha(0.55), paths: thin },
        Item::Lines { style: Style::series(0), paths: border },
    ];
    let mut s = crate::data::finish(AxisSpec::new(rx.0, rx.1), AxisSpec::new(ry.0, ry.1), items, 1, &crate::data::Chart::default(), "The region is found by following a grid of 96 by 96 places", p.notes.iter().chain(&q.notes).cloned().collect());
    s.status.grade = Grade::Estimate;
    if let View::Flat(f) = &mut s.view { (f.equal, f.dress.scale) = (want.equal, false) }
    Ok(s)
}
/// Circles and rays with their numbers in place of the two axes.
pub(crate) fn polar(f: &mut Scene2) {
    let far = f.items.iter().filter_map(|i| if let Item::Lines { paths, .. } = i { Some(paths) } else { None }).flatten().flatten().map(|p| p[0].hypot(p[1])).filter(|r| r.is_finite()).fold(0.0, f64::max);
    if !(far > 0.0) { return }
    let mut t: Vec<f64> = crate::ticks::linear(0.0, 1.0001 * far, 4.0).into_iter().map(|t| t.at).filter(|t| *t > 0.0).collect();
    let d = t.first().copied().unwrap_or(far);
    while t.last().is_none_or(|l| *l < far * (1.0 - 1e-9)) { t.push(t.last().map_or(d, |l| l + d)) }
    let top = t[t.len() - 1];
    let ring = |r: f64| (0..=180).map(|k| { let a = std::f64::consts::TAU * k as f64 / 180.0; [r * a.cos(), r * a.sin()] }).collect::<Vec<P2>>();
    let rays = (0..12).map(|k| { let a = std::f64::consts::TAU * k as f64 / 12.0; vec![[0.0; 2], [top * a.cos(), top * a.sin()]] });
    let grid = Item::Lines { style: Style { paint: Paint::Dim, width: 1.0, dash: Dash::Solid, alpha: 0.35 }, paths: t.iter().map(|r| ring(*r)).chain(rays).collect() };
    f.items.insert(0, grid);
    let text = |at: P2, t: String, anchor: i8, shift: P2, size: f64| Item::Text { at, text: t, anchor, paint: Paint::Dim, look: Look { shift, size, tall: 0.0 } };
    for k in 0..12 {
        let (s, c) = (std::f64::consts::TAU * k as f64 / 12.0).sin_cos();
        f.items.push(text([top * c, top * s], format!("{}\u{b0}", 30 * k), if c > 0.2 { 1 } else if c < -0.2 { -1 } else { 0 }, [6.0 * c, -10.0 * s], 12.0));
    }
    // Between two rays, where the numbers cover no line but their own circle, and as few curves as possible
    let curve: Vec<P2> = f.items[1..].iter().filter_map(|i| if let Item::Lines { paths, .. } = i { Some(paths) } else { None }).flatten().flatten().copied().collect();
    let hits = |a: f64| { let (s, c) = a.to_radians().sin_cos(); t.iter().map(|r| curve.iter().filter(|p| (p[0] - r * c).abs() < 0.13 * top && (p[1] - r * s).abs() < 0.08 * top).count()).sum::<usize>() };
    let best = [75.0, 105.0, 15.0, 165.0, 45.0, 135.0, 255.0, 285.0, 195.0, 345.0, 225.0, 315.0].into_iter().min_by_key(|a| hits(*a)).unwrap_or(75.0);
    let (s, c) = best.to_radians().sin_cos();
    for r in &t { f.items.push(text([r * c, r * s], crate::ticks::number(*r, 5), 0, [0.0, 7.0], 11.0)) }
    (f.x.lo, f.x.hi, f.y.lo, f.y.hi) = (-1.4 * top, 1.4 * top, -1.2 * top, 1.2 * top);
    (f.axes, f.equal, f.live) = (false, true, false);
}
