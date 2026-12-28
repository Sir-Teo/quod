//! Plot, LogPlot, ParametricPlot and PolarPlot.
use crate::complex::{split, Z};
use crate::curve::{self, rough, trace, Axis, Cell, Formula, Graph, Path, Side, What};
use crate::iv::Iv;
use crate::prog::{exact, Ex, Aid, Prog, ROOT_NOTE};
use crate::scene::*;
use crate::study::{close, features, show, trig, windows, Func, Study};
use crate::ticks::number;
use quod_expr::Expr;

/// The size the picture is computed for, in pixels, and other wishes.
#[derive(Clone, Debug)]
pub struct Want {
    pub w: f64,
    pub h: f64,
    pub x: Option<(f64, f64)>,
    pub y: Option<(f64, f64)>,
    pub log: (bool, bool),
    pub names: Vec<String>,
    /// Fill between the curve and this height; infinities stand for the edges of the picture.
    pub fill: Option<f64>,
    /// Fill between the first two curves.
    pub between: bool,
    pub features: bool,
    pub equal: bool,
    /// Work limit in interval evaluations for each curve.
    pub budget: usize,
}
impl Default for Want {
    fn default() -> Want {
        Want { w: 640.0, h: 400.0, x: None, y: None, log: (false, false), names: vec![], fill: None, between: false, features: true, equal: false, budget: 60_000 }
    }
}

pub(crate) struct Drawn {
    pub items: Vec<Item>,
    pub grade: Grade,
    pub vague: usize,
    pub dense: bool,
}

/// Turn classified cells into lines, bands and hatched boxes, in data coordinates.
/// `joins(a, b)` says whether a break is only a formality.
pub(crate) fn assemble<P: Path<2>>(p: &mut P, cells: &[Cell<2>], view: &[Axis; 2], series: usize, graph: bool, mut joins: impl FnMut(&Cell<2>, Option<What>, Option<What>) -> bool) -> Drawn {
    let (mut paths, mut cur): (Vec<Vec<P2>>, Vec<P2>) = (vec![], vec![]);
    let (mut dense, mut vague): (Vec<[f64; 4]>, Vec<[f64; 4]>) = (vec![], vec![]);
    let mut soft = 0;
    // clamp far outside the view: those parts are proved invisible
    let low = |a: &Axis| a.inv(-a.px).max(f64::MIN_POSITIVE);
    let clamp = |v: f64, a: &Axis| { let q = a.pos(v); if q.is_nan() { if a.log { low(a) } else { v } } else if a.log { a.inv(q.clamp(-a.px, 2.0 * a.px)).clamp(low(a), f64::MAX) } else { a.inv(q.clamp(-a.px, 2.0 * a.px)) } };
    let mut last = f64::NAN;
    let sure = p.sure();
    let put = |cur: &mut Vec<P2>, t: f64, p: &mut P| {
        let v = p.at(t);
        if v.iter().any(|x| x.is_nan()) { return }
        // leave out samples that rounding error has moved by a visible amount
        if sure {
            let e = p.jets(Iv::pt(t));
            for k in 0..2 { let d = view[k].pos(e[k].v.hi) - view[k].pos(e[k].v.lo); if d > 1.0 && view[k].pos(v[k]).abs() < 3.0 * view[k].px { return } }
        }
        cur.push([if graph { v[0] } else { clamp(v[0], &view[0]) }, clamp(v[1], &view[1])]);
    };
    let px = |i: Iv, a: &Axis| (a.inv(i.lo.clamp(0.0, a.px)), a.inv(i.hi.clamp(0.0, a.px)));
    for (k, c) in cells.iter().enumerate() {
        let near = |d: isize| cells.get((k as isize + d) as usize).map(|c| c.what);
        match c.what {
            What::Line | What::Far | What::Box => {
                if cur.is_empty() || last != c.a { put(&mut cur, c.a, p) }
                if c.what == What::Box {
                    let ((x0, x1), (y0, y1)) = (if graph { (p.at(c.a)[0], p.at(c.b)[0]) } else { px(c.bx[0], &view[0]) }, px(c.bx[1], &view[1]));
                    let wide = |b: &[f64; 4]| (view[0].pos(b[1]) - view[0].pos(b[0])) < 0.6;
                    match dense.last_mut() {
                        Some(b) if graph && b[1] == x0 && wide(b) => { b[1] = x1; b[2] = b[2].min(y0); b[3] = b[3].max(y1) }
                        _ => dense.push([x0, x1, y0, y1]),
                    }
                    // the line pauses while the band stands for the curve
                    if cur.len() > 1 { paths.push(std::mem::take(&mut cur)) } else { cur.clear() }
                    last = f64::NAN;
                    continue;
                }
                put(&mut cur, c.b, p);
                last = c.b;
            }
            What::Break if joins(c, near(-1), near(1)) => { soft += 1; last = c.b }
            _ => {
                if cur.len() > 1 { paths.push(std::mem::take(&mut cur)) } else { cur.clear() }
                if c.what == What::Unresolved {
                    let ((x0, x1), (y0, y1)) = (if graph { (p.at(c.a)[0], p.at(c.b)[0]) } else { px(c.bx[0], &view[0]) }, px(c.bx[1], &view[1]));
                    vague.push([x0, x1, y0, y1]);
                }
            }
        }
    }
    if cur.len() > 1 { paths.push(cur) }
    let paths: Vec<Vec<P2>> = paths.into_iter().map(|p| thin(p, view)).collect();
    let mut items = vec![];
    let n = vague.len();
    if !vague.is_empty() { items.push(Item::Unresolved { series, boxes: vague }) }
    // a sliver at a cusp needs no explanation
    let is_dense = dense.len() > 3 || dense.iter().any(|b| view[0].pos(b[1]) - view[0].pos(b[0]) > 1.0);
    if !dense.is_empty() { items.push(Item::Dense { series, boxes: dense }) }
    items.push(Item::Lines { style: Style::series(series), paths });
    Drawn { items, grade: if n == 0 && soft == 0 { Grade::Rigorous } else { Grade::Estimate }, vague: n, dense: is_dense }
}

/// Do samples across [a, b] all stay within a pixel?
fn calm(f: &Func, a: f64, b: f64, y: &Axis) -> bool {
    let v = (0..=12).map(|i| f.at(a + (b - a) * (i as f64 + 0.137) / 12.31)).filter(|v| !v.is_nan()).map(|v| y.pos(v));
    let (lo, hi) = v.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
    hi - lo < 1.0
}
/// Drop points that lie on the line through their neighbours, to within a twelfth of a pixel
/// (Douglas and Peucker 1973).
pub(crate) fn thin(p: Vec<P2>, view: &[Axis; 2]) -> Vec<P2> {
    let n = p.len();
    if n < 4 { return p }
    let q: Vec<P2> = p.iter().map(|v| [view[0].pos(v[0]), view[1].pos(v[1])]).collect();
    let mut keep = vec![false; n];
    (keep[0], keep[n - 1]) = (true, true);
    let mut todo: Vec<(usize, usize)> = vec![];
    // long runs are cut first, so the work stays small
    let step = 256;
    for i in (0..n - 1).step_by(step) { let j = (i + step).min(n - 1); keep[i] = true; keep[j] = true; todo.push((i, j)) }
    while let Some((a, b)) = todo.pop() {
        let (d, mut far, mut at) = ([q[b][0] - q[a][0], q[b][1] - q[a][1]], 0.08, 0);
        let l = d[0].hypot(d[1]);
        for i in a + 1..b {
            let e = [q[i][0] - q[a][0], q[i][1] - q[a][1]];
            let t = if l > 0.0 { ((e[0] * d[0] + e[1] * d[1]) / (l * l)).clamp(0.0, 1.0) } else { 0.0 };
            let h = (e[0] - t * d[0]).hypot(e[1] - t * d[1]);
            if h > far { far = h; at = i }
        }
        if at > 0 { keep[at] = true; todo.push((a, at)); todo.push((at, b)) }
    }
    p.into_iter().zip(keep).filter(|x| x.1).map(|x| x.0).collect()
}
/// Evenly spread places on the horizontal axis.
fn places(n: usize, x: (f64, f64), log: bool) -> impl Iterator<Item = f64> {
    (0..=n).map(move |i| { let t = i as f64 / n as f64; if log { 10f64.powf(x.0.log10() * (1.0 - t) + x.1.log10() * t) } else { x.0 + (x.1 - x.0) * t } })
}
/// The level of a curve whose ups and downs are all smaller than its rounding errors, and that error.
fn level(f: &Func, x: (f64, f64), log: bool) -> Option<(f64, f64)> {
    if !f.f.sure { return None }
    let (mut hull, mut err, mut n): (Option<Iv>, Vec<f64>, _) = (None, vec![], 0);
    for i in places(100, x, log).map(|x| f.f.iv(&[Iv::pt(x)])).filter(|i| !i.none()) {
        if !i.finite() { return None }
        n += 1;
        err.push(i.width());
        // the common part of all enclosures: a constant would lie in it
        hull = Some(match hull { None => i, Some(h) => Iv { lo: h.lo.max(i.lo), hi: h.hi.min(i.hi), ..i } });
    }
    let h = hull.filter(|h| n > 20 && h.lo <= h.hi)?;
    err.sort_by(f64::total_cmp);
    let e = err[err.len() / 2];
    (e > 0.0).then(|| (if h.has(0.0) { 0.0 } else { h.mid() }, e))
}
/// The vertical window: everything if the curve is bounded, the telling part if it isn't.
fn heights(fs: &[Func], st: &[Study], flat: &[Option<(f64, f64)>], x: (f64, f64), log: (bool, bool)) -> (f64, f64, bool) {
    let mut v: Vec<f64> = vec![];
    let (mut keep, mut blow) = (vec![], false);
    for ((f, s), flat) in fs.iter().zip(st).zip(flat) {
        if let Some((c, _)) = flat { keep.push(*c); continue }
        let n = v.len();
        v.extend(places(500, x, log.0).map(|x| f.at(x)));
        // off the end of floating point counts as growing without bound
        blow |= v[n..].iter().any(|y| y.abs() > 1e300) && v[n..].iter().any(|y| y.abs() < 1e290);
        keep.extend(s.turns.iter().map(|z| f.at(z.at.mid())));
        for b in &s.breaks {
            for d in [b.left, b.right] {
                match d { Side::To(v, _) => keep.push(v), Side::Up | Side::Down => blow = true, Side::None => {} }
            }
        }
    }
    let good = |y: &f64| y.is_finite() && (!log.1 || *y > 0.0);
    v.retain(good);
    keep.retain(good);
    if v.is_empty() && keep.is_empty() { return (if log.1 { 0.1 } else { -1.0 }, 1.0, false) }
    if log.1 { v.iter_mut().chain(&mut keep).for_each(|y| *y = y.log10()) }
    v.sort_by(f64::total_cmp);
    let (mut lo, mut hi) = if v.is_empty() { (keep[0], keep[0]) } else { (v[0], v[v.len() - 1]) };
    let mut cut = false;
    if !v.is_empty() {
        let q = |t: f64| v[((v.len() - 1) as f64 * t) as usize];
        let (a, b) = (q(0.08), q(0.92));
        let w = if b > a { (b - a).max(1e-9 * (a.abs() + b.abs())) } else { b.abs().max(1.0) };
        if blow {
            if hi > b + 1.2 * w { hi = b + 0.35 * w; cut = true }
            // when even most of the curve is astronomically high, show where it starts to climb
            if hi > 1e30 && !log.1 { let m = v.iter().rev().find(|y| **y < 1e6).copied().unwrap_or(hi); hi = hi.min(m.max(1.0)); cut = true }
            if lo < a - 1.2 * w { lo = a - 0.35 * w; cut = true }
        }
        for &k in &keep {
            if k > a - 4.0 * w && k < b + 4.0 * w || !cut { lo = lo.min(k); hi = hi.max(k) }
        }
    }
    if hi - lo < 1e-12 * (hi.abs() + lo.abs()) || hi == lo { let d = if hi == 0.0 { 1.0 } else { hi.abs() * 0.5 }; lo -= d; hi += d }
    if !log.1 {
        if lo > 0.0 && lo < 0.5 * hi { lo = 0.0 }
        if hi < 0.0 && -hi < -0.5 * lo { hi = 0.0 }
    }
    let pad = 0.06 * (hi - lo);
    let (lo, hi) = (if lo == 0.0 { -0.3 * pad } else { lo - pad }, if hi == 0.0 { 0.3 * pad } else { hi + pad });
    if log.1 { (10f64.powf(lo.max(-300.0)), 10f64.powf(hi.min(300.0)), cut) } else { (lo, hi, cut) }
}

pub fn plot(es: &[Expr], x: &Expr, want: &Want, ext: &Aid) -> Result<Scene, String> {
    if es.is_empty() { return Err("There is no function to plot".into()) }
    if es.len() > 8 { return Err("At most eight curves can be told apart in one plot; split them into several".into()) }
    let fs = es.iter().map(|e| Func::new(e, x, ext)).collect::<Result<Vec<_>, _>>()?;
    let mut notes: Vec<String> = vec![];
    for f in &fs { for n in &f.f.notes { if !notes.contains(n) { notes.push(n.clone()) } } }
    let (a, b) = match want.x {
        Some(r) => r,
        None if want.log.0 => (0.1, 1000.0),
        None => { let w = windows(&fs).swap_remove(0); notes.push(format!("{}.", w.why)); (w.lo, w.hi) }
    };
    if !(a.is_finite() && b.is_finite() && a < b) { return Err("The plot range must go from a smaller number to a larger one".into()) }
    if b - a < 1e-11 * a.abs().max(b.abs()) || b - a > 1e300 { return Err("This range is too narrow or too wide for the plotter's 16-digit arithmetic".into()) }
    if want.log.0 && a <= 0.0 { return Err("A logarithmic axis can only show positive numbers".into()) }
    let mut st: Vec<Study> = fs.iter().map(|f| f.study(a, b, 10_000)).collect();
    if st.iter().all(|s| s.gaps.is_empty()) { notes.retain(|n| n != ROOT_NOTE) }
    let flat: Vec<Option<(f64, f64)>> = fs.iter().map(|f| level(f, (a, b), want.log.0)).collect();
    for (i, l) in flat.iter().enumerate() {
        let Some((c, e)) = l else { continue };
        if *e > 1e-6 * (1.0 + c.abs()) { return Err(format!("The values of {} are lost in rounding error here, so there is no honest picture of it", name(want, es, i))) }
        if es[i].contains(x) { notes.push(format!("{} stays at {} here, as far as 16-digit arithmetic can tell; anything smaller than about {} is rounding error.", name(want, es, i), number(*c, 6), number(*e, 1))) }
    }
    if fs.iter().all(|f| places(200, (a, b), want.log.0).all(|x| !f.at(x).is_finite())) && fs.iter().any(|f| places(200, (a, b), want.log.0).any(|x| f.at(x).is_infinite())) {
        return Err("The values here are larger than 10³⁰⁸, too large for this plotter".into());
    }
    let (c, d) = want.y.unwrap_or_else(|| { let (c, d, cut) = heights(&fs, &st, &flat, (a, b), want.log); if cut { notes.push("The curve continues above or below this window.".into()) } (c, d) });
    if !(c.is_finite() && d.is_finite() && c < d) { return Err("The vertical range must go from a smaller number to a larger one".into()) }
    if want.log.1 && c <= 0.0 { return Err("A logarithmic axis can only show positive numbers".into()) }
    let (ta, tb) = if want.log.0 { (a.log10(), b.log10()) } else { (a, b) };
    let view = [Axis { lo: a, hi: b, log: want.log.0, px: want.w }, Axis { lo: c, hi: d, log: want.log.1, px: want.h }];
    let (mut items, mut feats) = (vec![], vec![]);
    let (mut grade, mut vague, mut dense, mut drawn) = (Grade::Rigorous, 0, false, false);
    for (i, f) in fs.iter().enumerate() {
        let mut g = Graph::new(&f.f, want.log.0);
        if !want.log.0 { g.soft = st[i].breaks.iter().filter(|b| b.kind == Some(Kind::Hole)).filter_map(|b| f.soft(&b.at)).map(|(c, k)| (f, c, k)).collect() }
        let holes: Vec<f64> = st[i].breaks.iter().filter(|b| b.kind == Some(Kind::Hole) || (b.kind.is_none() && matches!((b.left, b.right), (Side::To(..), Side::To(..))))).map(|b| b.at.mid()).collect();
        let mut one = if f.f.sure {
            let mut t = trace(&mut g, ta, tb, &view, true, f.f.allow(want.budget));
            // next to a hole enclosures of a quotient are loose; trust the samples there, but say so
            let zone = 40.0 * (b - a) / (want.w * 8.0);
            let mut trusted = false;
            for c in &mut t.cells { if c.what == What::Box && !want.log.0 && holes.iter().any(|h| (c.a - h).abs() < zone) && calm(f, c.a, c.b, &view[1]) { c.what = What::Line; trusted = true } }
            let conv = |t: f64| if want.log.0 { 10f64.powf(t) } else { t };
            let mut d = assemble(&mut g, &t.cells, &view, i, true, |c, l, r| {
                f.classify(conv(c.a), conv(c.b), b - a, l, r).is_some_and(|b| b.kind.is_none() && matches!((b.left, b.right), (Side::To(..), Side::To(..))))
            });
            if trusted { d.grade = Grade::Estimate }
            d
        } else {
            let paths = rough(&mut g, ta, tb, &view).into_iter().map(|s| s.into_iter().map(|(_, p)| p).collect()).collect();
            Drawn { items: vec![Item::Lines { style: Style::series(i), paths }], grade: Grade::Estimate, vague: 0, dense: false }
        };
        grade = grade.min(one.grade);
        vague += one.vague;
        dense |= one.dense;
        for it in &one.items { drawn |= match it { Item::Lines { paths, .. } => !paths.is_empty(), Item::Dense { .. } => true, _ => false } }
        if let Some(base) = want.fill {
            let base = if base == f64::INFINITY { d } else if base == f64::NEG_INFINITY || want.log.1 && base <= 0.0 { c } else { base };
            let loops = one.items.iter().filter_map(|i| if let Item::Lines { paths, .. } = i { Some(paths) } else { None }).flatten().map(|p| {
                let mut p = p.clone();
                let (l, r) = (p[p.len() - 1][0], p[0][0]);
                p.push([l, base]);
                p.push([r, base]);
                p
            }).collect();
            items.push(Item::Area { style: Style::series(i).alpha(0.16), loops });
        }
        // dots at jumps and holes, dashed lines at poles
        let s = &mut st[i];
        let (mut open, mut solid) = (vec![], vec![]);
        for b in &s.breaks {
            let x = b.at.mid();
            match b.kind {
                Some(Kind::Pole) => { let r = Item::Rule { vertical: true, at: x }; if !items.iter().any(|i| matches!(i, Item::Rule { at, .. } if (*at - x).abs() < 1e-9 * (tb - ta))) { items.push(r) } }
                Some(Kind::Jump | Kind::Hole) => {
                    for s in [b.left, b.right] {
                        if let Side::To(v, _) = s {
                            let same = (v - b.value).abs() <= 1e-6 * (d - c);
                            if !same && !open.contains(&[x, v]) { open.push([x, v]) }
                        }
                    }
                    if !b.value.is_nan() { solid.push([x, b.value]) }
                }
                Some(Kind::Edge) if b.left == Side::None && b.right == Side::None => { solid.push([x, b.value]); drawn = true }
                _ => {}
            }
        }
        let many = open.len() + solid.len() > 60;
        items.append(&mut one.items);
        if !many {
            for (pts, o) in [(open, true), (solid, false)] {
                if !pts.is_empty() { items.push(Item::Dots { style: Style::series(i), pts, open: o, size: 4.0, labels: vec![], rows: vec![] }) }
            }
        }
        let mut crowd = false;
        if s.flat_zero && es[i].contains(x) { notes.push(format!("{} is 0 along a whole stretch.", name(want, es, i))) }
        // rounding noise has no roots or turning points worth the name
        if flat[i].is_some() { s.roots.clear(); s.turns.clear() }
        if want.features {
            let mut fe = features(f, s, i, b - a);
            crowd = fe.len() > 60;
            if crowd { notes.push(format!("{} has {}{} notable points here, too many to mark.", name(want, es, i), if s.complete { "" } else { "at least " }, fe.len())); fe.clear() }
            if fs.len() > 1 { let n = name(want, es, i); for f in &mut fe { let mut c = f.text.chars(); f.text = format!("{n}: {}{}", c.next().unwrap().to_lowercase(), c.as_str()) } }
            let known = fe.iter().any(|f| f.x == 0.0 && f.y != 0.0 && f.y.is_finite());
            feats.extend(fe);
            if a <= 0.0 && b >= 0.0 && !want.log.0 && !known {
                let y = f.at(0.0);
                if y.is_finite() && y != 0.0 && (flat[i].is_none() || !es[i].contains(x)) {
                    let q = exact(&f.e, x, &Ex::int(0)).and_then(|v| show(&v.0));
                    let say = q.as_ref().map_or_else(|| close(y, f64::INFINITY), |r| format!("= {r}"));
                    let grade = if q.is_some() { Grade::Exact } else if f.f.sure { Grade::Rigorous } else { Grade::Estimate };
                    feats.push(Feature { kind: Kind::Intercept, series: i, x: 0.0, y, lo: 0.0, hi: 0.0, grade, text: if fs.len() > 1 { format!("{}: crosses the y-axis at y {say}", name(want, es, i)) } else { format!("Crosses the y-axis at y {say}") } });
                }
            }
            for right in [false, true] {
                if want.log.0 || flat[i].is_some() { continue }
                let Some((v, g)) = f.level(right) else { continue };
                let e = f.at(if right { b } else { a });
                let flat = matches!(f.at(1.2345e7 * if right { 1.0 } else { -1.0 }), u if u == e);
                if (e - v).abs() > 0.12 * (d - c) || flat || v < c || v > d { continue }
                if !items.iter().any(|i| matches!(i, Item::Rule { vertical: false, at } if (*at - v).abs() < 1e-9)) && v != 0.0 { items.push(Item::Rule { vertical: false, at: v }) }
                let far = if right { f64::INFINITY } else { f64::NEG_INFINITY };
                feats.push(Feature { kind: Kind::Asymptote, series: i, x: far, y: v, lo: far, hi: far, grade: g, text: format!("Approaches y {} {} as x goes to {}", if g == Grade::Exact { "=" } else { "≈" }, number(v, 6), if right { "∞" } else { "−∞" }) });
            }
        }
        if !s.complete && f.f.sure && !crowd && flat[i].is_none() { notes.push(format!("Some notable points of {} may be missing: the search reached its work limit, or values came too close to 0 to tell apart.", name(want, es, i))) }
    }
    if fs.len() > 4 && want.features { notes.push("With more than four curves, the places where they cross aren't listed.".into()) }
    if fs.len() > 1 && fs.len() <= 4 && want.features {
        let (mut hits, mut sure): (Vec<Feature>, bool) = (vec![], true);
        for i in 0..fs.len() {
            for j in i + 1..fs.len() {
                let (n, m) = (name(want, es, i), name(want, es, j));
                let g = Func::new(&Expr::call("Subtract", vec![es[i].clone(), es[j].clone()]), x, ext)?;
                if es[i] == es[j] { notes.push(format!("{n} is drawn twice, so one curve covers the other.")); continue }
                if level(&g, (a, b), want.log.0).is_some_and(|l| l.0 == 0.0) { notes.push(format!("{n} and {m} agree here as far as 16-digit arithmetic can tell, so one curve covers the other.")); continue }
                let (z, done, flat) = g.zeros(0, a, b, g.f.allow(20_000));
                sure &= done && z.iter().all(|z| z.grade > Grade::Estimate);
                if flat { notes.push(format!("{n} and {m} run together along a whole stretch.")) }
                let all: Vec<f64> = z.iter().map(|z| z.at.mid()).collect();
                for z in z {
                    let (u, ex) = (z.at.mid(), z.grade == Grade::Exact);
                    let y = fs[i].at(u);
                    if !y.is_finite() || y < c || y > d { continue }
                    let gap = all.iter().map(|o| (o - u).abs()).filter(|d| *d > 0.0).fold(b - a, f64::min);
                    let at = z.at.name.as_ref().filter(|_| ex).map_or_else(|| close(u, gap), |n| format!("= {n}"));
                    let up = if ex { fs[i].exact(&z.at).and_then(|v| show(&v)) } else { None }.map_or_else(|| close(y, d - c), |y| format!("= {y}"));
                    hits.push(Feature { kind: Kind::Crossing, series: i, x: u, y, lo: z.at.lo, hi: z.at.hi, grade: z.grade, text: format!("{n} and {m} meet at x {at}, y {up}") });
                }
            }
        }
        if hits.len() > 40 { notes.push(format!("The curves meet in {}{} places here, too many to list.", if sure { "" } else { "at least " }, hits.len())) }
        else { if !sure { notes.push("Some places where the curves meet may be missing.".into()) } feats.extend(hits) }
    }
    if want.between && fs.len() >= 2 {
        let n = 600;
        let (mut top, mut bot, mut loops) = (vec![], vec![], vec![]);
        for i in 0..=n + 1 {
            let t = a + (b - a) * i as f64 / n as f64;
            let (p, q) = if i > n { (f64::NAN, 0.0) } else { (fs[0].at(t), fs[1].at(t)) };
            if p.is_finite() && q.is_finite() { top.push([t, p.clamp(c - d + c, d + d - c)]); bot.push([t, q.clamp(c - d + c, d + d - c)]) }
            else if top.len() > 1 { bot.reverse(); top.append(&mut bot); loops.push(std::mem::take(&mut top)) } else { top.clear(); bot.clear() }
        }
        items.insert(0, Item::Area { style: Style::series(0).alpha(0.16), loops });
    }
    feats.retain(|f| !f.y.is_finite() || f.kind == Kind::Asymptote || (f.y >= c - 1e-9 * (d - c) && f.y <= d + 1e-9 * (d - c)));
    for (i, f) in fs.iter().enumerate() {
        if !st[i].gaps.is_empty() && veiled(&f.e, x, ext, &st[i].gaps) { notes.push(format!("{} has more real values, reached by way of complex numbers. Plot Re[{0}] to see them.", name(want, es, i))) }
    }
    if !drawn {
        let undefined = st.iter().all(|s| s.gaps.iter().map(|g| g.1 - g.0).sum::<f64>() > 0.999 * (b - a));
        if items.iter().any(|i| matches!(i, Item::Unresolved { .. })) { return Err("This curve breaks too often here to draw truthfully; try a smaller range".into()) }
        if !undefined { return Err("Nothing falls inside this window; try a different range".into()) }
        let more = if veiled(&fs[0].e, x, ext, &st[0].gaps) { format!(". It does have some by way of complex numbers: plot Re[{}]", name(want, es, 0)) } else { String::new() };
        return Err(format!("There is nothing to draw: no stretch of this range gives the function real values{more}"));
    }
    let reason = if fs.iter().any(|f| !f.f.sure) {
        "The curve is sampled at many points, so a very narrow spike or gap could be missed"
    } else if vague > 0 {
        "Interval arithmetic checked the whole range except the hatched parts, which break too often to settle"
    } else if grade == Grade::Estimate {
        "Interval arithmetic checked the whole range; at a few points the curve looks unbroken but this wasn't proved"
    } else {
        "Interval arithmetic checked the whole range, so no spike, gap or break is hidden between samples"
    };
    if dense { notes.push("Where the curve changes faster than the picture can show, a shaded band marks the heights it stays between.".into()) }
    if fs.iter().all(|f| !f.f.sure) { grade = Grade::Estimate }
    if want.log.1 {
        for (i, f) in fs.iter().enumerate() {
            let below = (0..=400).map(|k| a + (b - a) * k as f64 / 400.0).any(|t| f.at(t) <= 0.0);
            if below { notes.push(format!("Where {} is 0 or negative nothing is drawn, because a logarithmic scale has no place for it.", name(want, es, i))) }
        }
    }
    let mut sx = AxisSpec { log: want.log.0, label: x.to_string(), ..AxisSpec::new(a, b) };
    sx.pi = !want.log.0 && es.iter().any(|e| trig(e, x)) && b - a > 1.0 && b - a < 200.0;
    Ok(Scene {
        title: String::new(),
        view: View::Flat(Scene2 {
            x: sx,
            y: AxisSpec { log: want.log.1, ..AxisSpec::new(c, d) },
            equal: want.equal, axes: true, items, features: feats,
            legend: if fs.len() > 1 { (0..fs.len()).map(|i| (i, name(want, es, i))).collect() } else { vec![] },
            live: true, dress: Dress::default(),
        }),
        status: Status { grade, reason: reason.into() },
        notes, controls: vec![], source: String::new(),
    })
}
/// Is the formula real somewhere in the gaps after all, because imaginary parts cancel?
fn veiled(e: &Expr, x: &Expr, ext: &Aid, gaps: &[(f64, f64)]) -> bool {
    let Some(Z { re, im: Some(im) }) = split(e) else { return false };
    let v = std::slice::from_ref(x);
    let (Ok(p), Ok(q)) = (Prog::with(&re, v, ext), Prog::with(&im, v, ext)) else { return false };
    let hits = gaps.iter().filter(|g| g.1 > g.0).take(20).flat_map(|g| (1..8).map(move |i| g.0 + (g.1 - g.0) * (i as f64 + 0.123) / 8.3)).filter(|&t| { let (r, i) = (p.f(&[t]), q.iv(&[Iv::pt(t)])); r.is_finite() && i.has(0.0) && i.mag() <= 1e-12 * r.abs() }).count();
    hits > 2
}
fn name(want: &Want, es: &[Expr], i: usize) -> String {
    want.names.get(i).cloned().unwrap_or_else(|| {
        let s = pretty(&es[i]);
        // Two solutions of the same equation look alike
        let s = if s.contains('…') && es.len() > 1 { format!("{}: {s}", i + 1) } else { s };
        if s.chars().count() > 60 { s.chars().take(57).chain("...".chars()).collect() } else { s }
    })
}
const SUPS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
/// Formula text with a real minus sign and raised digits. The numbers in a solution of NDSolve name no curve.
pub fn pretty(e: &Expr) -> String {
    let s = e.rebuild_with(&|t| t.args_of("InterpolatingFunction").and_then(|a| a.first()).map(|r| Expr::call("InterpolatingFunction", vec![r.clone(), Expr::sym("…")])), &mut |t| t).to_string();
    let mut o = String::new();
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '^' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()) {
            let mut j = i + 1;
            while j < c.len() && c[j].is_ascii_digit() { j += 1 }
            if !matches!(c.get(j), Some('.' | '^')) && !(i > 0 && o.ends_with(SUPS)) {
                let n: String = c[i + 1..j].iter().collect();
                if let Ok(n) = n.parse::<i32>() { if n != 1 { o += &crate::ticks::sup(n) } i = j; continue }
            }
        }
        o.push(if c[i] == '-' { '−' } else { c[i] });
        i += 1;
    }
    o
}

/// Parametric curves (x(t), y(t)) and polar curves.
pub fn parametric(cs: &[(Expr, Expr)], t: &Expr, tr: (f64, f64), want: &Want, ext: &Aid) -> Result<Scene, String> {
    if cs.is_empty() || cs.len() > 8 { return Err("Give between one and eight curves".into()) }
    if !(tr.0.is_finite() && tr.1.is_finite() && tr.0 < tr.1) { return Err("The parameter range must go from a smaller number to a larger one".into()) }
    let vars = std::slice::from_ref(t);
    let ps = cs.iter().map(|(x, y)| Ok((Prog::with(x, vars, ext)?, Prog::with(y, vars, ext)?))).collect::<Result<Vec<_>, String>>()?;
    let mut notes: Vec<String> = vec![];
    // window from samples plus enclosures of coarse pieces when those are tight
    let (mut xs, mut ys) = (vec![], vec![]);
    for (p, q) in &ps {
        let mut c = Formula::new([p, q]);
        for i in 0..=1000 {
            let v = c.at(tr.0 + (tr.1 - tr.0) * i as f64 / 1000.0);
            if v.iter().all(|x| x.is_finite()) { xs.push(v[0]); ys.push(v[1]) }
        }
        for n in p.notes.iter().chain(&q.notes) { if !notes.contains(n) { notes.push(n.clone()) } }
    }
    if xs.is_empty() { return Err("There is nothing to draw: the curve has no real points for this parameter range".into()) }
    let span = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        let q = |t: f64| v[((v.len() - 1) as f64 * t) as usize];
        let (mut lo, mut hi, a, b) = (v[0], v[v.len() - 1], q(0.1), q(0.9));
        let w = (b - a).max(1e-9);
        let cut = hi - lo > 20.0 * w;
        if cut { lo = lo.max(a - 0.35 * w); hi = hi.min(b + 0.35 * w) }
        if hi - lo < 1e-9 * (1.0 + hi.abs()) { lo -= 1.0; hi += 1.0 }
        let p = 0.06 * (hi - lo);
        (lo - p, hi + p, cut)
    };
    let ((x0, x1, cx), (y0, y1, cy)) = (span(&mut xs), span(&mut ys));
    if (cx && want.x.is_none()) || (cy && want.y.is_none()) { notes.push("The curve continues outside this window.".into()) }
    let (mut rx, mut ry) = (want.x.unwrap_or((x0, x1)), want.y.unwrap_or((y0, y1)));
    if want.equal { equalize(&mut rx, &mut ry, want, (want.x.is_some(), want.y.is_some())) }
    if !(rx.0 < rx.1 && ry.0 < ry.1) { return Err("The plot range must go from a smaller number to a larger one".into()) }
    let view = [Axis::new(rx.0, rx.1, want.w), Axis::new(ry.0, ry.1, want.h)];
    let mut items = vec![];
    let (mut grade, mut vague, mut dense) = (Grade::Rigorous, 0, false);
    for (i, (p, q)) in ps.iter().enumerate() {
        let mut c = Formula::new([p, q]);
        let mut one = if p.sure && q.sure {
            let tr2 = trace(&mut c, tr.0, tr.1, &view, true, p.allow(q.allow(want.budget)));
            let mut c2 = Formula::new([p, q]);
            let w = tr.1 - tr.0;
            assemble(&mut c, &tr2.cells, &view, i, false, |cell, _, _| {
                (0..2).all(|k| {
                    let (l, r) = (curve::side(|t| c2.at(t)[k], cell.a, -w * 0.1), curve::side(|t| c2.at(t)[k], cell.b, w * 0.1));
                    let span = view[k].hi - view[k].lo;
                    matches!((l, r), (Side::To(a, _), Side::To(b, _)) if (a - b).abs() < 1e-4 * span)
                })
            })
        } else {
            let paths = rough(&mut c, tr.0, tr.1, &view).into_iter().map(|s| s.into_iter().map(|(_, p)| p).collect()).collect();
            Drawn { items: vec![Item::Lines { style: Style::series(i), paths }], grade: Grade::Estimate, vague: 0, dense: false }
        };
        grade = grade.min(one.grade);
        vague += one.vague;
        dense |= one.dense;
        // a curve that never moves is a point
        if let Some(Item::Lines { paths, .. }) = one.items.last() {
            if let [p] = &paths[..] { if p.iter().all(|q| (view[0].pos(q[0]) - view[0].pos(p[0][0])).hypot(view[1].pos(q[1]) - view[1].pos(p[0][1])) < 0.5) { one.items.push(Item::Dots { style: Style::series(i), pts: vec![p[0]], open: false, size: 4.0, labels: vec![], rows: vec![] }) } }
        }
        items.append(&mut one.items);
    }
    if dense { notes.push("Where the curve changes faster than the picture can show, shaded boxes mark where it stays.".into()) }
    let sure = ps.iter().all(|(p, q)| p.sure && q.sure);
    let reason = if !sure { "The curve is sampled at many points, so a very small loop or gap could be missed" }
        else if vague > 0 { "Interval arithmetic checked the whole curve except the hatched parts, which break too often to settle" }
        else if grade == Grade::Estimate { "Interval arithmetic checked the whole curve; at a few points it looks unbroken but this wasn't proved" }
        else { "Interval arithmetic checked the whole curve, so no gap or loop is hidden between samples" };
    Ok(Scene {
        title: String::new(),
        view: View::Flat(Scene2 {
            x: AxisSpec::new(rx.0, rx.1), y: AxisSpec::new(ry.0, ry.1), equal: want.equal, axes: true, items, features: vec![],
            legend: if cs.len() > 1 { (0..cs.len()).map(|i| (i, want.names.get(i).cloned().unwrap_or_else(|| format!("({}, {})", pretty(&cs[i].0), pretty(&cs[i].1))))).collect() } else { vec![] },
            live: true, dress: Dress::default(),
        }),
        status: Status { grade, reason: reason.into() }, notes, controls: vec![], source: String::new(),
    })
}
/// Widen one axis so that a unit is as long horizontally as vertically.
pub(crate) fn equalize(x: &mut (f64, f64), y: &mut (f64, f64), want: &Want, fixed: (bool, bool)) {
    let (ux, uy) = ((x.1 - x.0) / want.w, (y.1 - y.0) / want.h);
    let grow = |r: &mut (f64, f64), k: f64| { let (c, h) = (0.5 * (r.0 + r.1), 0.5 * (r.1 - r.0) * k); *r = (c - h, c + h) };
    if ux < uy && !fixed.0 { grow(x, uy / ux) } else if uy < ux && !fixed.1 { grow(y, ux / uy) }
}
