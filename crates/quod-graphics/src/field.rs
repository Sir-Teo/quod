//! Pictures over a region of the plane: contours, densities, vector and stream plots.
use crate::curve::Axis;
use crate::implicit::{region, zero_set, Contour};
use crate::plot::{equalize, pretty, Want};
use crate::prog::{exact_at, Aid, Prog, J};
use crate::scene::*;
use crate::study::Loc;
use crate::ticks::{linear, number};
use quod_expr::Expr;
use quod_num::Rat;

fn axes(x: (f64, f64), y: (f64, f64), w: &Want) -> Result<(Axis, Axis), String> {
    for r in [x, y] {
        if !(r.0.is_finite() && r.1.is_finite() && r.0 < r.1) { return Err("Every range must go from a smaller number to a larger one".into()) }
        if r.1 - r.0 < 1e-10 * r.0.abs().max(r.1.abs()) { return Err("This range is too narrow for the plotter's 16-digit arithmetic".into()) }
    }
    Ok((Axis::new(x.0, x.1, w.w), Axis::new(y.0, y.1, w.h)))
}
fn scene(x: &Axis, y: &Axis, v: &[Expr; 2], w: &Want, items: Vec<Item>, features: Vec<Feature>, legend: Vec<(usize, String)>, status: Status, notes: Vec<String>) -> Scene {
    let ax = |a: &Axis, e: &Expr| AxisSpec { label: e.to_string(), ..AxisSpec::new(a.lo, a.hi) };
    Scene {
        title: String::new(),
        view: View::Flat(Scene2 { x: ax(x, &v[0]), y: ax(y, &v[1]), equal: w.equal, axes: true, items, features, legend, live: true, dress: Dress::default() }),
        status, notes, controls: vec![], source: String::new(),
    }
}
fn difference(e: &Expr) -> Expr {
    match e.args_of("Equal") { Some([a, b]) => if b.is_int(0) { a.clone() } else { Expr::call("Subtract", vec![a.clone(), b.clone()]) }, _ => e.clone() }
}

/// Curves given by equations. Without a window, one that fits the curves is found.
pub fn equations(es: &[Expr], v: &[Expr; 2], want: &Want, ext: &Aid) -> Result<Scene, String> {
    if es.is_empty() || es.len() > 8 { return Err("Give between one and eight equations".into()) }
    let fs: Vec<Expr> = es.iter().map(difference).collect();
    let mut notes: Vec<String> = vec![];
    let (rx, ry) = match (want.x, want.y) {
        (Some(x), Some(y)) => (x, y),
        _ => {
            let (mut x, mut y) = fit(&fs, v, ext)?;
            if let Some(r) = want.x { x = r }
            if let Some(r) = want.y { y = r }
            if want.equal { equalize(&mut x, &mut y, want, (want.x.is_some(), want.y.is_some())) }
            (x, y)
        }
    };
    let (ax, ay) = axes(rx, ry, want)?;
    let (mut items, mut feats, mut proved, mut vague, mut any) = (vec![], vec![], true, 0, false);
    let base = 6;
    for (i, f) in fs.iter().enumerate() {
        let c = zero_set(f, v, ax, ay, base, want.budget, ext)?;
        if c.exhausted {
            let big: f64 = c.knots.iter().map(|(b, _)| (b[1] - b[0]) * (b[3] - b[2])).sum::<f64>() / ((ax.hi - ax.lo) * (ay.hi - ay.lo));
            if big > 0.2 || c.knots.is_empty() { return Err(format!("{} seems to hold on whole areas or to be too intricate to trace here; try a smaller window or RegionPlot", pretty(&es[i]))) }
        }
        proved &= c.proved && c.knots.iter().all(|k| small(k, &ax, &ay));
        any |= !c.paths.is_empty();
        knots(&c, f, v, i, &ax, &ay, &mut items, &mut feats, &mut vague, &mut any);
        items.push(Item::Lines { style: Style::series(i), paths: c.paths });
        for n in Prog::with(f, v, ext)?.notes { if !notes.contains(&n) { notes.push(n) } }
    }
    feats.retain(|f: &Feature| f.x >= ax.lo && f.x <= ax.hi && f.y >= ay.lo && f.y <= ay.hi);
    if feats.len() > 40 { notes.push(format!("There are {} crossings, ends and other special points here, too many to mark.", feats.len())); feats.clear() }
    let singular = !feats.is_empty() || notes.iter().any(|n| n.starts_with("There are"));
    if !any && vague == 0 {
        return Err(if proved { "Interval arithmetic proved that no point of this window satisfies the equation".into() } else { "No solutions were found in this window".into() });
    }
    let sure = fs.iter().all(|f| Prog::with(f, v, ext).is_ok_and(|p| p.sure));
    if vague > 0 { notes.push("A hatched spot is too close to 0 to tell whether it holds solutions.".into()) }
    let proved = proved && vague == 0;
    let status = if !sure { Status { grade: Grade::Estimate, reason: "The curve is found by sampling, so a small loop could be missed".into() } }
        else if proved && !singular { Status { grade: Grade::Rigorous, reason: "Every piece of the curve in this window is shown and joined correctly, proved with interval arithmetic".into() } }
        else if proved { Status { grade: Grade::Rigorous, reason: "Every piece is shown and joined correctly by interval arithmetic, except inside the tiny marked spots".into() } }
        else { Status { grade: Grade::Estimate, reason: "Most of the curve is proved, but some parts could not be settled".into() } };
    let legend = if es.len() > 1 { es.iter().enumerate().map(|(i, e)| (i, want.names.get(i).cloned().unwrap_or_else(|| pretty(e).replace("==", "=")))).collect() } else { vec![] };
    Ok(scene(&ax, &ay, v, want, items, feats, legend, status, notes))
}
fn small(k: &([f64; 4], usize), x: &Axis, y: &Axis) -> bool {
    (x.pos(k.0[1]) - x.pos(k.0[0])).max(y.pos(k.0[3]) - y.pos(k.0[2])) < 4.0
}
/// A simple fraction pair inside the box that solves f = 0 exactly.
fn solution(f: &Expr, v: &[Expr; 2], b: &[f64; 4]) -> Option<P2> {
    let (p, q) = (Loc::near(b[0], b[1])?, Loc::near(b[2], b[3])?);
    exact_at(&f.subst_raw(&v[1], &Expr::rat(q.clone())), &v[0], &p)?.is_zero().then(|| [p.to_f64(), q.to_f64()])
}
#[allow(clippy::too_many_arguments)]
fn knots(c: &Contour, f: &Expr, v: &[Expr; 2], i: usize, ax: &Axis, ay: &Axis, items: &mut Vec<Item>, feats: &mut Vec<Feature>, vague: &mut usize, any: &mut bool) {
    let (mut boxes, mut dots) = (vec![], vec![]);
    let saddle = Prog::new(f, v, &[]).ok();
    for k in &c.knots {
        let (b, n) = k;
        if !small(k, ax, ay) { boxes.push(*b); *vague += 1; continue }
        let on = solution(f, v, b);
        let (hit, [x, y]) = (on.is_some(), on.unwrap_or([0.5 * (b[0] + b[1]), 0.5 * (b[2] + b[3])]));
        if *n == 0 && !hit { boxes.push(*b); *vague += 1; continue }
        let cross = if *n == 4 && !hit { saddle.as_ref().and_then(|p| crossing(p, b)) } else { None };
        let ([x, y], digits) = match cross { Some(p) => (p, 6), None => ([x, y], 4) };
        let place = format!("({}, {})", number(x, digits), number(y, digits));
        let text = match n {
            0 => format!("Isolated point at {place}"),
            1 => format!("The curve ends near {place}"),
            2 => format!("Sharp or unsettled point near {place}"),
            _ if cross.is_some() => format!("The curve crosses itself near {place}"),
            n if hit => format!("{n} branches meet at {place}"),
            _ => format!("Several branches come together near {place}"),
        };
        if *n == 0 { dots.push([x, y]); *any = true }
        if *n != 2 || hit { feats.push(Feature { kind: Kind::Singular, series: i, x, y, lo: b[0], hi: b[1], grade: if hit { Grade::Exact } else { Grade::Estimate }, text }) }
    }
    if !boxes.is_empty() { items.push(Item::Unresolved { series: i, boxes }) }
    if !dots.is_empty() { items.push(Item::Dots { style: Style::series(i), pts: dots, open: false, size: 4.0, labels: vec![], rows: vec![] }) }
}
/// Newton's method for a critical point of f in the box, and a look at the second derivatives:
/// a saddle at height 0 is where exactly two smooth branches cross. Returns that place.
fn crossing(p: &Prog, b: &[f64; 4]) -> Option<P2> {
    let (w, h) = (b[1] - b[0], b[3] - b[2]);
    let (mut x, mut y) = (0.5 * (b[0] + b[1]), 0.5 * (b[2] + b[3]));
    let mut buf = vec![];
    let mut g = |x: f64, y: f64| p.run(&[J::<f64, 2>::var(x, 0), J::var(y, 1)], &mut buf);
    let mut det = 0.0;
    for _ in 0..12 {
        let c = g(x, y);
        let (dx, dy) = (1e-3 * w, 1e-3 * h);
        let (r, u) = (g(x + dx, y), g(x, y + dy));
        let (a, m, d) = ((r.d[0] - c.d[0]) / dx, (u.d[0] - c.d[0]) / dy, (u.d[1] - c.d[1]) / dy);
        det = a * d - m * m;
        if !(det.abs() > 0.0) { return None }
        x -= (d * c.d[0] - m * c.d[1]) / det;
        y -= (a * c.d[1] - m * c.d[0]) / det;
    }
    // at a crossing f stays below its size at the corners of the box
    let edge = [(b[0], b[2]), (b[1], b[2]), (b[0], b[3]), (b[1], b[3])].map(|(x, y)| g(x, y).v.abs()).into_iter().fold(0.0, f64::max);
    let ok = det < 0.0 && x >= b[0] - w && x <= b[1] + w && y >= b[2] - h && y <= b[3] + h && g(x, y).v.abs() <= 1e-6 * edge;
    let tidy = |v: f64, w: f64| if v.abs() < 1e-6 * w { 0.0 } else { v };
    ok.then(|| [tidy(x, w), tidy(y, h)])
}
/// A window that contains the curves, or a natural part of them.
fn fit(fs: &[Expr], v: &[Expr; 2], ext: &Aid) -> Result<((f64, f64), (f64, f64)), String> {
    let around = |b: [f64; 4], least: f64| {
        let m = 0.18 * (b[1] - b[0]).max(b[3] - b[2]).max(least);
        let s = crate::ticks::step(b[1] - b[0] + b[3] - b[2] + 4.0 * m, 60.0);
        let t = |x: f64, up: f64| (x / s * up).ceil() * s * up;
        ((t(b[0] - m, -1.0), t(b[1] + m, 1.0)), (t(b[2] - m, -1.0), t(b[3] + m, 1.0)))
    };
    // spots that may or may not hold a single point
    let (mut maybe, mut none) = (None, false);
    for r in [1.0, 10.0, 100.0, 1e3, 1e4, 1e5, 1e6] {
        let a = Axis::new(-r, r, 256.0);
        let (mut near, mut curve) = (false, false);
        none = true;
        let mut b = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
        for f in fs {
            let c = zero_set(f, v, a, a, 5, 20_000, ext)?;
            curve |= !c.paths.is_empty();
            none &= c.proved && c.paths.is_empty() && c.knots.is_empty();
            type Knots<'a> = Vec<&'a ([f64; 4], usize)>;
            let (ks, open): (Knots, Knots) = c.knots.iter().partition(|k| k.1 > 0 || solution(f, v, &k.0).is_some());
            if let (None, false) = (maybe, open.is_empty()) {
                let e = |k: usize, up: bool| open.iter().map(|q| q.0[k]).fold(if up { f64::NEG_INFINITY } else { f64::INFINITY }, |a, x| if up { a.max(x) } else { a.min(x) });
                maybe = Some(around([e(0, false), e(1, true), e(2, false), e(3, true)], r));
            }
            for p in c.paths.iter().flatten().copied().chain(ks.iter().flat_map(|k| [[k.0[0], k.0[2]], [k.0[1], k.0[3]]])) {
                near |= p[0].abs().max(p[1].abs()) < 0.4 * r;
                b = [b[0].min(p[0]), b[1].max(p[0]), b[2].min(p[1]), b[3].max(p[1])]
            }
        }
        if b[0] > b[1] { continue }
        let closed = b.iter().all(|x| x.abs() < 0.98 * r);
        if closed { return Ok(around(b, if curve { 1e-3 * r } else { r.min(1.0) })) }
        if r >= 10.0 && near { return Ok(((-r / 2.0, r / 2.0), (-r / 2.0, r / 2.0))) }
    }
    maybe.ok_or(if none { "Interval arithmetic proved that there are no solutions with both coordinates between −1,000,000 and 1,000,000" } else { "No solutions were found with both coordinates between −1,000,000 and 1,000,000" }.into())
}

/// ContourPlot (with `levels`) or DensityPlot of a function.
pub fn density(e: &Expr, v: &[Expr; 2], want: &Want, levels: Option<Levels>, ext: &Aid) -> Result<Scene, String> {
    let (rx, ry) = (want.x.unwrap_or((-3.0, 3.0)), want.y.unwrap_or((-3.0, 3.0)));
    let (ax, ay) = axes(rx, ry, want)?;
    let p = Prog::with(e, v, ext)?;
    let nx = 180usize;
    let ny = ((nx as f64 * want.h / want.w).round() as usize).clamp(20, 400);
    let mut buf: Vec<J<f64, 0>> = vec![];
    let mut val = Vec::with_capacity(nx * ny);
    for j in 0..ny { for i in 0..nx {
        let f = p.run(&[J::k(ax.inv((i as f64 + 0.5) / nx as f64 * ax.px)), J::k(ay.inv((j as f64 + 0.5) / ny as f64 * ay.px))], &mut buf).v;
        val.push(if f.is_finite() { f } else { f64::NAN });
    } }
    let mut s: Vec<f64> = val.iter().copied().filter(|x| !x.is_nan()).collect();
    if s.is_empty() { return Err("There is nothing to draw: no real values were found in this window".into()) }
    s.sort_by(f64::total_cmp);
    let q = |t: f64| s[((s.len() - 1) as f64 * t) as usize];
    let (mut lo, mut hi) = (s[0], s[s.len() - 1]);
    let mut notes = p.notes.clone();
    let w = q(0.97) - q(0.03);
    if hi - lo > 12.0 * w && w > 0.0 { lo = lo.max(q(0.03) - 0.2 * w); hi = hi.min(q(0.97) + 0.2 * w); notes.push("Values beyond the colour scale are drawn in its end colours.".into()) }
    if hi - lo < 1e-12 * (1.0 + hi.abs()) { lo -= 0.5; hi += 0.5; notes.push(format!("The value is {} everywhere in this window.", number(0.5 * (lo + hi), 6))) }
    let mut items = vec![];
    let (mut steps, mut proved) = (vec![], true);
    if let Some(l) = levels {
        steps = match l { Levels::Auto => linear(lo, hi, 10.0).into_iter().map(|t| t.at).collect(), Levels::Count(n) => (1..=n).map(|i| lo + (hi - lo) * i as f64 / (n + 1) as f64).collect(), Levels::At(v) => v };
        steps.retain(|l| *l > lo && *l < hi);
        if steps.len() > 60 { return Err("At most 60 contour levels can be drawn".into()) }
        for &l in &steps {
            let c = zero_set(&Expr::call("Subtract", vec![e.clone(), Expr::real(l)]), v, ax, ay, 5, want.budget / 4, ext)?;
            proved &= c.proved && c.knots.iter().all(|k| small(k, &ax, &ay) && k.1 > 0);
            // One item for each height, so that a line can carry its number
            items.push(Item::Lines { style: Style { paint: Paint::Ink, width: 1.0, dash: Dash::Solid, alpha: 0.55 }, paths: c.paths });
        }
        // A picture without any line still says that lines were asked for
        if steps.is_empty() { items.push(Item::Lines { style: Style { paint: Paint::Ink, width: 1.0, dash: Dash::Solid, alpha: 0.55 }, paths: vec![] }) }
    }
    let diverging = lo < 0.0 && hi > 0.0 && lo.abs().max(hi) < 8.0 * lo.abs().min(hi);
    let raster = Item::Raster { nx, ny, rect: [ax.lo, ax.hi, ay.lo, ay.hi], v: val.iter().map(|x| *x as f32).collect(), lo, hi, diverging, levels: steps.clone(), tint: vec![], cells: false };
    items.insert(0, raster);
    let status = if levels_drawn(&items) && proved && p.sure { Status { grade: Grade::Rigorous, reason: "The contour lines are proved with interval arithmetic; the colour between them is sampled".into() } }
        else { Status { grade: Grade::Estimate, reason: "The colour is sampled at the middle of each small square, so details finer than that could be missed".into() } };
    Ok(scene(&ax, &ay, v, want, items, vec![], vec![], status, notes))
}
fn levels_drawn(i: &[Item]) -> bool {
    i.len() > 1
}
#[derive(Clone, Debug)]
pub enum Levels {
    Auto,
    Count(usize),
    At(Vec<f64>),
}

pub fn regions(es: &[Expr], v: &[Expr; 2], want: &Want, ext: &Aid) -> Result<Scene, String> {
    if es.is_empty() || es.len() > 4 { return Err("Give between one and four conditions".into()) }
    let (mut rx, mut ry) = (want.x.unwrap_or((-3.0, 3.0)), want.y.unwrap_or((-3.0, 3.0)));
    if want.equal { equalize(&mut rx, &mut ry, want, (want.x.is_some(), want.y.is_some())) }
    let (ax, ay) = axes(rx, ry, want)?;
    let (mut items, mut lines, mut any, mut decided, mut notes) = (vec![], vec![], false, 1.0f64, vec![]);
    let mut open = false;
    for (i, e) in es.iter().enumerate() {
        let r = region(e, v, ax, ay, 400_000, ext)?;
        any |= r.any;
        decided = decided.min(r.decided);
        items.push(Item::Area { style: Style::series(i).alpha(0.24), loops: r.loops });
        // lines cut out by "is not equal to"
        let mut cut = vec![];
        e.any(&mut |s| { if let Some([a, b]) = s.args_of("Unequal") { cut.push(Expr::call("Subtract", vec![a.clone(), b.clone()])) } false });
        for c in cut.iter().take(8) {
            let paths = zero_set(c, v, ax, ay, 5, want.budget, ext)?.paths;
            open |= !paths.is_empty();
            if !paths.is_empty() { lines.push(Item::Lines { style: Style { dash: Dash::Dashed, ..Style::series(i) }, paths }) }
        }
        for closed in [true, false] {
            let p: Vec<Vec<P2>> = r.border.iter().filter(|b| b.1 == closed).map(|b| b.0.clone()).collect();
            open |= !closed && !p.is_empty();
            if !p.is_empty() { lines.push(Item::Lines { style: Style { dash: if closed { Dash::Solid } else { Dash::Dashed }, ..Style::series(i) }, paths: p }) }
        }
        if es.len() == 1 && r.any {
            notes.push(if r.pieces > 0 && r.pieces < 40 { "The shaded part is too small or too thin in this window for its area to be measured.".into() } else { format!("The shaded part covers about {} square units of this window.", number(r.area, if r.pieces < 150 && r.pieces > 0 { 2 } else { 3 })) })
        }
    }
    if open { notes.push("A dashed border is not part of the region; a solid one is.".into()) }
    let sure = es.iter().all(|e| Prog::with(e, v, ext).is_ok_and(|p| p.sure));
    if !any { return Err(if sure && decided > 0.999_99 { "Interval arithmetic proved that no point of this window satisfies the condition" } else { "No part of this window was found to satisfy the condition" }.into()) }
    items.append(&mut lines);
    let status = if sure && decided > 0.9 { Status { grade: Grade::Rigorous, reason: format!("Interval arithmetic settled {}% of the window; only a strip about two pixels wide along the border is estimated", number((decided * 1000.0).floor() / 10.0, 3)) } }
        else { Status { grade: Grade::Estimate, reason: "Much of the region is found by sampling, so small islands could be missed".into() } };
    let legend = if es.len() > 1 { es.iter().enumerate().map(|(i, e)| (i, want.names.get(i).cloned().unwrap_or_else(|| pretty(e)))).collect() } else { vec![] };
    Ok(scene(&ax, &ay, v, want, items, vec![], legend, status, notes))
}

/// VectorPlot, or StreamPlot with `flow`.
pub fn vectors(f: &[Expr; 2], v: &[Expr; 2], want: &Want, flow: bool, many: Option<(usize, usize)>, ext: &Aid) -> Result<Scene, String> {
    let (rx, ry) = (want.x.unwrap_or((-3.0, 3.0)), want.y.unwrap_or((-3.0, 3.0)));
    let (ax, ay) = axes(rx, ry, want)?;
    let (p, q) = (Prog::with(&f[0], v, ext)?, Prog::with(&f[1], v, ext)?);
    let (mut b, mut c): (Vec<J<f64, 0>>, Vec<J<f64, 0>>) = (vec![], vec![]);
    // direction in pixels, and the true length
    let (kx, ky) = (ax.px / (ax.hi - ax.lo), ay.px / (ay.hi - ay.lo));
    let mut at = |x: f64, y: f64| -> Option<(f64, f64, f64)> {
        let a = [J::k(x), J::k(y)];
        let (u, w) = (p.run(&a, &mut b).v, q.run(&a, &mut c).v);
        (u.is_finite() && w.is_finite()).then(|| (u * kx, w * ky, u.hypot(w)))
    };
    let mut notes = p.notes.clone();
    let mut items = vec![];
    if !flow {
        let nx = many.map_or((want.w / 36.0).round().clamp(6.0, 40.0) as usize, |m| m.0);
        let ny = many.map_or((want.h / (want.w / nx as f64)).round().max(4.0) as usize, |m| m.1);
        let (gx, cell) = (want.w / nx as f64, (want.w / nx as f64).min(want.h / ny as f64));
        let mut pts = vec![];
        for j in 0..ny { for i in 0..nx {
            let (x, y) = (ax.inv((i as f64 + 0.5) * gx), ay.inv((j as f64 + 0.5) / ny as f64 * ay.px));
            if let Some((u, w, m)) = at(x, y) { pts.push(([x, y], u, w, m)) }
        } }
        let mut ms: Vec<f64> = pts.iter().map(|p| p.3).collect();
        if ms.is_empty() { return Err("There is nothing to draw: the field has no real values in this window".into()) }
        ms.sort_by(f64::total_cmp);
        if ms[ms.len() - 1] == 0.0 { return Err("There is nothing to draw: the field is zero throughout this window".into()) }
        let top = ms[((ms.len() - 1) as f64 * 0.97) as usize].max(1e-300);
        let pts = pts.into_iter().filter(|p| p.3 > 0.0).map(|(o, u, w, m)| {
            let (l, t) = (u.hypot(w), (m / top).min(1.0));
            // short arrows stay visible; the colour carries the size
            let s = (0.35 + 0.6 * t.sqrt()) / l;
            [o[0], o[1], u * s, w * s, t]
        }).collect();
        items.push(Item::Arrows { pts, cell });
        notes.push(format!("Darker and longer arrows are stronger; the strongest here is about {}.", number(top, 3)));
    } else {
        let paths = streams(&mut |x, y| at(ax.inv(x), ay.inv(y)), want.w, want.h, many.map_or(15.0, |m| (want.w / m.0 as f64).clamp(6.0, 200.0)));
        if paths.is_empty() { return Err("There is nothing to draw: the field is zero or undefined throughout this window".into()) }
        let mut heads = vec![];
        for l in &paths {
            let k = l.len() / 2;
            if l.len() < 8 { continue }
            let (a, b) = (l[k - 1], l[k + 1]);
            let d = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
            heads.push([ax.inv(l[k][0]), ay.inv(l[k][1]), (b[0] - a[0]) / d, (b[1] - a[1]) / d, 1.0]);
        }
        let paths = paths.into_iter().map(|l| l.into_iter().map(|p| [ax.inv(p[0]), ay.inv(p[1])]).collect()).collect();
        items.push(Item::Lines { style: Style { width: 1.5, ..Style::series(0) }, paths });
        items.push(Item::Arrows { pts: heads, cell: 0.0 });
    }
    let reason = if flow { "Each line follows the field by small numerical steps (fourth-order Runge-Kutta)" } else { "The field is evaluated at the middle of each arrow" };
    Ok(scene(&ax, &ay, v, want, items, vec![], vec![], Status { grade: Grade::Estimate, reason: reason.into() }, notes))
}
/// Evenly spaced streamlines (Jobard and Lefer 1997), in pixel coordinates.
fn streams(f: &mut impl FnMut(f64, f64) -> Option<(f64, f64, f64)>, w: f64, h: f64, sep: f64) -> Vec<Vec<P2>> {
    let (nx, ny) = ((w / sep).ceil() as usize + 1, (h / sep).ceil() as usize + 1);
    let mut grid: Vec<Vec<P2>> = vec![vec![]; nx * ny];
    let cell = |p: P2| ((p[0] / sep) as usize).min(nx - 1) + ((p[1] / sep) as usize).min(ny - 1) * nx;
    let near = |g: &Vec<Vec<P2>>, p: P2, d: f64| {
        let c = cell(p);
        let (cx, cy) = (c % nx, c / nx);
        (cy.saturating_sub(1)..=(cy + 1).min(ny - 1)).any(|j| (cx.saturating_sub(1)..=(cx + 1).min(nx - 1)).any(|i| g[j * nx + i].iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < d)))
    };
    let mut dir = |p: P2| -> Option<P2> { let (u, v, _) = f(p[0], p[1])?; let l = u.hypot(v); (l > 1e-12).then(|| [u / l, v / l]) };
    let inside = |p: P2| p[0] >= 0.0 && p[0] <= w && p[1] >= 0.0 && p[1] <= h;
    let mut out: Vec<Vec<P2>> = vec![];
    let mut seeds: Vec<P2> = vec![];
    // start in the middle, then sweep a grid for places the queue didn't reach
    seeds.push([0.503 * w, 0.497 * h]);
    let sweep: Vec<P2> = (0..ny * 2).flat_map(|j| (0..nx * 2).map(move |i| [(i as f64 + 0.31) * sep * 0.5, (j as f64 + 0.37) * sep * 0.5])).collect();
    let mut sw = 0;
    while out.len() < 1500 {
        let s = match seeds.pop() { Some(s) => s, None if sw < sweep.len() => { sw += 1; sweep[sw - 1] } None => break };
        if !inside(s) || near(&grid, s, sep) { continue }
        let mut line = vec![s];
        for sign in [1.0, -1.0] {
            let mut p = s;
            let st = 2.0 * sign;
            let mut part = vec![];
            for k in 0..900 {
                let step = |a: P2, d: P2, t: f64| [a[0] + d[0] * t, a[1] + d[1] * t];
                let Some(k1) = dir(p) else { break };
                let Some(k2) = dir(step(p, k1, st / 2.0)) else { break };
                let Some(k3) = dir(step(p, k2, st / 2.0)) else { break };
                let Some(k4) = dir(step(p, k3, st)) else { break };
                let d = [(k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0]) / 6.0, (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1]) / 6.0];
                // the direction flips across a pole or a sink
                if d[0].hypot(d[1]) < 0.8 { break }
                p = step(p, d, st);
                if !inside(p) || near(&grid, p, sep * 0.5) { break }
                part.push(p);
                // closed loop
                if k > 12 && (p[0] - s[0]).hypot(p[1] - s[1]) < 1.6 { part.push(s); break }
            }
            if sign < 0.0 { part.reverse(); part.append(&mut line); line = part } else { line.append(&mut part) }
        }
        if line.len() < 8 { continue }
        for (i, &p) in line.iter().enumerate() {
            grid[cell(p)].push(p);
            if i % 6 == 3 && i + 1 < line.len() {
                let n = line[i + 1];
                let d = [n[0] - p[0], n[1] - p[1]];
                let l = d[0].hypot(d[1]).max(1e-9);
                for s in [1.02, -1.02] { seeds.push([p[0] - d[1] / l * sep * s, p[1] + d[0] / l * sep * s]) }
            }
        }
        // every third point is plenty at two pixels a step
        let last = line.len() - 1;
        out.push(line.into_iter().enumerate().filter(|(i, _)| i % 3 == 0 || *i == last).map(|(_, p)| p).collect());
    }
    out
}
impl Loc {
    /// The simplest fraction in a small interval, if it is simple enough to mean something.
    pub fn near(lo: f64, hi: f64) -> Option<Rat> {
        crate::curve::simplest(lo, hi).filter(|r| r.1 <= 60).map(|(p, q)| Rat::frac(p, q))
    }
}
