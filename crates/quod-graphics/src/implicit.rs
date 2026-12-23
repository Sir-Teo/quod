//! Curves f(x, y) = 0 with their topology proved, and regions given by inequalities.
//!
//! The view is divided into boxes until each one is either proved empty (0 is outside the
//! enclosure of f) or proved simple (one partial derivative keeps its sign, so the curve is
//! the graph of a function there). In a simple box the curve is known completely once its
//! crossings of the border are: they pair up in order. This is the subdivision idea of
//! Snyder (SIGGRAPH 1992) and Plantinga and Vegter (SGP 2004), with borders solved exactly
//! instead of approximated.
use crate::curve::{sgn, Axis};
use crate::iv::Iv;
use crate::complex::real_form;
use crate::prog::{fraction, Ext, Prog, J};
use crate::scene::P2;
use quod_expr::Expr;
use std::collections::{HashMap, HashSet};

type J2 = J<Iv, 2>;

pub struct Contour {
    pub paths: Vec<Vec<P2>>,
    /// Boxes that couldn't be settled, merged where they touch: [x0, x1, y0, y1] and the
    /// number of branches entering.
    pub knots: Vec<([f64; 4], usize)>,
    /// Everything except the knots is proved.
    pub proved: bool,
    /// The function vanishes on whole areas, or the work ran out.
    pub exhausted: bool,
}

const ROOT: u32 = 20;
/// A box: level, column, row at that level.
type Key = (u32, u32, u32);

struct Grid<'a> {
    p: &'a Prog,
    x: Axis,
    y: Axis,
    bi: Vec<J2>,
    bf: Vec<J<f64, 0>>,
    evals: usize,
    /// Past this many evaluations borders are only sampled.
    limit: usize,
}
impl Grid<'_> {
    fn gx(&self, i: u64) -> f64 {
        self.x.inv(i as f64 / (1u64 << ROOT) as f64 * self.x.px)
    }
    fn gy(&self, j: u64) -> f64 {
        self.y.inv(j as f64 / (1u64 << ROOT) as f64 * self.y.px)
    }
    fn rect(&self, k: Key) -> [f64; 4] {
        let s = ROOT - k.0;
        [self.gx((k.1 as u64) << s), self.gx((k.1 as u64 + 1) << s), self.gy((k.2 as u64) << s), self.gy((k.2 as u64 + 1) << s)]
    }
    fn jet(&mut self, x: Iv, y: Iv) -> J2 {
        self.evals += 1;
        self.p.run(&[J::var(x, 0), J::var(y, 1)], &mut self.bi)
    }
    fn f(&mut self, x: f64, y: f64) -> f64 {
        self.p.run(&[J::k(x), J::k(y)], &mut self.bf).v
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    /// Curve is a graph over x (true) or over y (false).
    Simple(bool),
    Knot,
}

/// Trace f = 0. `base` is the depth to which every box containing curve is split.
pub fn zero_set(e: &Expr, vars: &[Expr; 2], x: Axis, y: Axis, base: u32, max: usize, ext: &[Ext]) -> Result<Contour, String> {
    let (num, den) = fraction(&real_form(e)?);
    let f = Prog::new(&num, vars, ext)?;
    let den = if den.is_int(1) { None } else { Some(Prog::new(&den, vars, ext)?) };
    // grow the view a little, by unround amounts, so that grid lines miss special points
    let grow = |a: Axis, s: f64, t: f64| {
        let (l, h) = (a.inv(-a.px * s), a.inv(a.px * (1.0 + t)));
        Axis { lo: l, hi: h, ..a }
    };
    let (gx, gy) = (grow(x, 0.007_31, 0.009_17), grow(y, 0.008_23, 0.006_71));
    let mut g = Grid { p: &f, x: gx, y: gy, bi: vec![], bf: vec![], evals: 0, limit: usize::MAX };
    if !f.sure || den.as_ref().is_some_and(|d| !d.sure) {
        return Ok(march(&mut g, den.as_ref()));
    }
    let deepest = base + 8;
    let max = f.allow(max);
    let mut level: Vec<Key> = vec![(0, 0, 0)];
    let mut done: Vec<(Key, State)> = vec![];
    let mut corners: HashSet<(u64, u64)> = HashSet::new();
    let mut exhausted = false;
    let mut full = 0usize;
    for depth in 0..=deepest {
        let mut next = vec![];
        for k in level {
            let r = g.rect(k);
            let (ix, iy) = (Iv::new(r[0], r[1]), Iv::new(r[2], r[3]));
            let s = ROOT - k.0;
            for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                corners.insert(((k.1 as u64 + i) << s, (k.2 as u64 + j) << s));
            }
            let j = g.jet(ix, iy);
            if j.v.none() || !j.v.has(0.0) { continue }
            if j.v.lo == 0.0 && j.v.hi == 0.0 { full += 1; continue }
            let clear = den.as_ref().is_none_or(|d| { let v = d.iv(&[ix, iy]); v.good() && !v.has(0.0) });
            let (dx, dy) = (j.d[0], j.d[1]);
            let mut simple = None;
            if j.v.good() && clear {
                // sharpen with the mean value form
                if dx.good() && dy.good() {
                    let (mx, my) = (0.5 * (r[0] + r[1]), 0.5 * (r[2] + r[3]));
                    let c = f.iv(&[Iv::pt(mx), Iv::pt(my)]);
                    g.evals += 1;
                    let v = c.add(dx.mul(ix.sub(Iv::pt(mx)))).add(dy.mul(iy.sub(Iv::pt(my))));
                    if !v.has(0.0) { continue }
                }
                // prefer the direction in which the curve is flatter
                let (sx, sy) = (sgn(dx).filter(|_| dx.good()).map(|_| dx.lo.abs().min(dx.hi.abs()) * (r[1] - r[0])), sgn(dy).filter(|_| dy.good()).map(|_| dy.lo.abs().min(dy.hi.abs()) * (r[3] - r[2])));
                simple = match (sx, sy) { (Some(a), Some(b)) => Some(b >= a), (None, Some(_)) => Some(true), (Some(_), None) => Some(false), _ => None };
            }
            if depth >= base {
                if let Some(over_x) = simple { done.push((k, State::Simple(over_x))); continue }
            }
            if depth == deepest || g.evals > max {
                exhausted |= g.evals > max;
                done.push((k, State::Knot));
                continue;
            }
            for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                next.push((k.0 + 1, 2 * k.1 + i, 2 * k.2 + j));
            }
        }
        level = next;
        if level.is_empty() { break }
    }
    if full > 0 { exhausted = true }

    g.limit = g.evals + 3 * max;
    // every border is cut at all known corners, so neighbours share the same pieces
    let mut cross: HashMap<(u64, u64, u64, bool), (Vec<P2>, bool)> = HashMap::new();
    let mut proved = true;
    let mut paths: Vec<Vec<P2>> = vec![];
    let mut knot_ends: Vec<(usize, P2)> = vec![];
    // group touching knots
    let knots: Vec<Key> = done.iter().filter(|d| d.1 == State::Knot).map(|d| d.0).collect();
    let group = cluster(&knots);
    let (mut simple_cells, mut arcs) = (vec![], vec![]);
    for &(k, s) in &done { if let State::Simple(o) = s { simple_cells.push((k, o)) } }
    for (k, over_x) in simple_cells {
        let s = ROOT - k.0;
        let (i0, i1, j0, j1) = ((k.1 as u64) << s, (k.1 as u64 + 1) << s, (k.2 as u64) << s, (k.2 as u64 + 1) << s);
        let mut pts: Vec<P2> = vec![];
        for (c, a, b, horiz) in [(j0, i0, i1, true), (j1, i0, i1, true), (i0, j0, j1, false), (i1, j0, j1, false)] {
            let mut todo = vec![(a, b)];
            while let Some((p, q)) = todo.pop() {
                let m = (p + q) / 2;
                if q - p > 1 && corners.contains(&if horiz { (m, c) } else { (c, m) }) {
                    todo.push((m, q));
                    todo.push((p, m));
                    continue;
                }
                let e = cross.entry((c, p, q, horiz)).or_insert_with(|| border(&mut g, c, p, q, horiz));
                proved &= e.1;
                pts.extend(e.0.iter().copied());
            }
        }
        let ax = if over_x { 0 } else { 1 };
        pts.sort_by(|a, b| a[ax].total_cmp(&b[ax]));
        if pts.len() % 2 == 1 { proved = false }
        for w in pts.chunks(2) {
            if let [p, q] = w { arcs.push((g.rect(k), over_x, *p, *q)) }
        }
    }
    exhausted |= g.evals > g.limit;
    for (r, over_x, p, q) in arcs {
        let mut line = vec![p];
        flatten(&mut g, r, over_x, p, q, 0, &mut line);
        line.push(q);
        paths.push(line);
    }
    let mut paths = stitch(paths, &x, &y);
    // branches that end at a knot are drawn through to its middle
    let n = group.iter().copied().max().map_or(0, |m| m + 1);
    let mut boxes = vec![[f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY]; n];
    for (i, k) in knots.iter().enumerate() {
        let r = g.rect(*k);
        let b = &mut boxes[group[i]];
        *b = [b[0].min(r[0]), b[1].max(r[1]), b[2].min(r[2]), b[3].max(r[3])];
    }
    let small = |b: &[f64; 4]| (x.pos(b[1]) - x.pos(b[0])).max(y.pos(b[3]) - y.pos(b[2])) < 4.0;
    for p in &paths {
        for e in [p[0], p[p.len() - 1]] {
            for (i, b) in boxes.iter().enumerate() {
                let (tx, ty) = (1e-9 * (b[1] - b[0]), 1e-9 * (b[3] - b[2]));
                if e[0] >= b[0] - tx && e[0] <= b[1] + tx && e[1] >= b[2] - ty && e[1] <= b[3] + ty { knot_ends.push((i, e)) }
            }
        }
    }
    let mut ends = vec![0; n];
    for (i, e) in knot_ends {
        ends[i] += 1;
        let b = &boxes[i];
        if small(b) { paths.push(vec![e, [0.5 * (b[0] + b[1]), 0.5 * (b[2] + b[3])]]) }
    }
    let inside = |p: &P2| p[0].is_finite() && p[1].is_finite();
    paths.retain(|p| p.iter().all(inside));
    let paths = stitch(paths, &x, &y);
    let knots = boxes.into_iter().zip(ends).filter(|(b, _)| b[1] >= x.lo && b[0] <= x.hi && b[3] >= y.lo && b[2] <= y.hi).collect();
    Ok(Contour { paths, knots, proved, exhausted })
}
/// Union of boxes that touch, for boxes of mixed size.
fn cluster(k: &[Key]) -> Vec<usize> {
    let mut id: Vec<usize> = (0..k.len()).collect();
    fn find(id: &mut [usize], i: usize) -> usize {
        let mut r = i;
        while id[r] != r { r = id[r] }
        id[i] = r;
        r
    }
    let span = |k: &Key| { let s = ROOT - k.0; ((k.1 as u64) << s, (k.1 as u64 + 1) << s, (k.2 as u64) << s, (k.2 as u64 + 1) << s) };
    // sweep over x
    let mut order: Vec<usize> = (0..k.len()).collect();
    order.sort_by_key(|&i| span(&k[i]).0);
    for a in 0..order.len() {
        let p = span(&k[order[a]]);
        for &j in &order[a + 1..] {
            let q = span(&k[j]);
            if q.0 > p.1 { break }
            if q.2 <= p.3 && p.2 <= q.3 {
                let (u, v) = (find(&mut id, order[a]), find(&mut id, j));
                id[u.max(v)] = u.min(v);
            }
        }
    }
    let mut names = HashMap::new();
    (0..k.len()).map(|i| { let r = find(&mut id, i); let n = names.len(); *names.entry(r).or_insert(n) }).collect()
}
/// All crossings of one border piece, and whether their number is proved.
fn border(g: &mut Grid, c: u64, p: u64, q: u64, horiz: bool) -> (Vec<P2>, bool) {
    let (fixed, a, b) = if horiz { (g.gy(c), g.gx(p), g.gx(q)) } else { (g.gx(c), g.gy(p), g.gy(q)) };
    let look = |g: &mut Grid, a: f64, b: f64| { let j = if horiz { g.jet(Iv::new(a, b), Iv::pt(fixed)) } else { g.jet(Iv::pt(fixed), Iv::new(a, b)) }; (j.v, j.d[!horiz as usize]) };
    let (mut out, mut ok, mut n) = (vec![], true, 0);
    let mut todo = vec![(a, b)];
    let w = b - a;
    if g.evals > g.limit { todo.clear(); ok = false; if let (Some(l), Some(r)) = (sgn(look(g, a, a).0), sgn(look(g, b, b).0)) { if l != r { out.push(0.5 * (a + b)) } } }
    while let Some((p, q)) = todo.pop() {
        n += 1;
        let (v, d) = look(g, p, q);
        if v.none() || !v.has(0.0) { continue }
        if v.good() && d.good() && !d.has(0.0) {
            let (l, r) = (sgn(look(g, p, p).0), sgn(look(g, q, q).0));
            if let (Some(l), Some(r)) = (l, r) {
                if l != r {
                    let (mut lo, mut hi) = (p, q);
                    // there is exactly one crossing, so plain arithmetic may close in on it
                    for _ in 0..45 {
                        let m = 0.5 * lo + 0.5 * hi;
                        if m <= lo || m >= hi { break }
                        let y = if horiz { g.f(m, fixed) } else { g.f(fixed, m) };
                        if (y > 0.0) == (l > 0) { lo = m } else { hi = m }
                    }
                    out.push(0.5 * lo + 0.5 * hi);
                }
                continue;
            }
        }
        if q - p < w * 1e-9 || n > 400 {
            ok = false;
            let (l, r) = (sgn(look(g, p, p).0), sgn(look(g, q, q).0));
            if l.unwrap_or(0) * r.unwrap_or(0) <= 0 { out.push(0.5 * (p + q)) }
            if n > 400 { break }
            continue;
        }
        let m = p + (q - p) * 0.487_1;
        todo.push((m, q));
        todo.push((p, m));
    }
    (out.into_iter().map(|t| if horiz { [t, fixed] } else { [fixed, t] }).collect(), ok)
}
/// Add points between p and q until the polyline is within a quarter pixel.
fn flatten(g: &mut Grid, r: [f64; 4], over_x: bool, p: P2, q: P2, depth: u32, out: &mut Vec<P2>) {
    if depth > 6 { return }
    let (a, o) = if over_x { (0, 1) } else { (1, 0) };
    let mid = 0.5 * (p[a] + q[a]);
    let (mut lo, mut hi) = if over_x { (r[2], r[3]) } else { (r[0], r[1]) };
    let at = |g: &mut Grid, v: f64| if over_x { g.f(mid, v) } else { g.f(v, mid) };
    let (fl, fh) = (at(g, lo), at(g, hi));
    if fl.is_nan() || fh.is_nan() || fl * fh > 0.0 { return }
    // false position with bisection as a safeguard
    let guess = 0.5 * (p[o] + q[o]);
    let fg = at(g, guess);
    if (fg > 0.0) == (fl > 0.0) { lo = guess } else { hi = guess }
    for _ in 0..40 {
        let m = 0.5 * (lo + hi);
        if hi - lo < 1e-6 * (r[1] - r[0]).max(r[3] - r[2]) { break }
        if (at(g, m) > 0.0) == (fl > 0.0) { lo = m } else { hi = m }
    }
    let v = 0.5 * (lo + hi);
    let m = if over_x { [mid, v] } else { [v, mid] };
    let (px, py) = (|v: P2| g.x.pos(v[0]), |v: P2| g.y.pos(v[1]));
    let (cx, cy) = (px(m) - 0.5 * (px(p) + px(q)), py(m) - 0.5 * (py(p) + py(q)));
    if cx.hypot(cy) > 0.25 {
        flatten(g, r, over_x, p, m, depth + 1, out);
        out.push(m);
        flatten(g, r, over_x, m, q, depth + 1, out);
    } else if cx.hypot(cy) > 0.02 {
        out.push(m);
    }
}
/// Join pieces that share an end point.
pub fn stitch(parts: Vec<Vec<P2>>, x: &Axis, y: &Axis) -> Vec<Vec<P2>> {
    let key = |p: &P2| ((x.pos(p[0]) * 1e4).round() as i64, (y.pos(p[1]) * 1e4).round() as i64);
    let mut ends: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, p) in parts.iter().enumerate() {
        ends.entry(key(&p[0])).or_default().push(i);
        ends.entry(key(&p[p.len() - 1])).or_default().push(i);
    }
    let mut used = vec![false; parts.len()];
    let mut out = vec![];
    for i in 0..parts.len() {
        if used[i] { continue }
        used[i] = true;
        let mut line = parts[i].clone();
        for _ in 0..2 {
            loop {
                let e = line[line.len() - 1];
                // three or more ends in one place: stop, don't guess which continues which
                let Some(c) = ends.get(&key(&e)).filter(|c| c.len() == 2) else { break };
                let Some(&n) = c.iter().find(|&&n| !used[n]) else { break };
                used[n] = true;
                let q = &parts[n];
                if key(&q[0]) == key(&e) { line.extend_from_slice(&q[1..]) } else { line.extend(q.iter().rev().skip(1)) }
            }
            line.reverse();
        }
        out.push(line);
    }
    out
}
/// Marching squares on samples, for functions without intervals.
fn march(g: &mut Grid, den: Option<&Prog>) -> Contour {
    let n = 160;
    let mut v = vec![0.0; (n + 1) * (n + 1)];
    let (gx, gy) = (g.x, g.y);
    let at = |i: usize, a: &Axis| a.inv(i as f64 / n as f64 * a.px);
    for j in 0..=n { for i in 0..=n { v[j * (n + 1) + i] = g.f(at(i, &gx), at(j, &gy)) } }
    let mut paths = vec![];
    for j in 0..n {
        for i in 0..n {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let val = c.map(|(i, j)| v[j * (n + 1) + i]);
            if val.iter().any(|v| !v.is_finite()) { continue }
            if den.is_some_and(|d| { let s = c.map(|(i, j)| d.f(&[at(i, &gx), at(j, &gy)]) > 0.0); s.iter().any(|x| *x != s[0]) }) { continue }
            let mut pts = vec![];
            for k in 0..4 {
                let (p, q) = (val[k], val[(k + 1) % 4]);
                if (p > 0.0) != (q > 0.0) {
                    let t = p / (p - q);
                    let (a, b) = (c[k], c[(k + 1) % 4]);
                    pts.push([at(a.0, &gx) * (1.0 - t) + at(b.0, &gx) * t, at(a.1, &gy) * (1.0 - t) + at(b.1, &gy) * t]);
                }
            }
            for w in pts.chunks(2) { if let [p, q] = w { if p != q { paths.push(vec![*p, *q]) } } }
        }
    }
    Contour { paths: stitch(paths, &gx, &gy), knots: vec![], proved: false, exhausted: false }
}

// ---------- regions ----------
pub struct Region {
    /// Loops, even-odd.
    pub loops: Vec<Vec<P2>>,
    /// Border pieces and whether the border belongs to the region.
    pub border: Vec<(Vec<P2>, bool)>,
    /// Share of the view decided by interval arithmetic.
    pub decided: f64,
    pub area: f64,
    /// Number of border pieces: how finely the area was measured.
    pub pieces: usize,
    pub any: bool,
}
/// The comparisons inside a condition as functions that are negative where they hold,
/// combined so that the whole condition holds where the result is below zero.
struct Cond {
    tree: Tree,
    leaves: Vec<(Prog, bool)>,
}
enum Tree {
    Leaf(usize),
    And(Vec<Tree>),
    Or(Vec<Tree>),
    Const(bool),
}
impl Cond {
    fn build(&mut self, e: &Expr, neg: bool, vars: &[Expr], ext: &[Ext]) -> Result<Tree, String> {
        let many = |c: &mut Cond, a: &[Expr], neg| a.iter().map(|x| c.build(x, neg, vars, ext)).collect::<Result<Vec<_>, _>>();
        Ok(match (e.head_name(), e.args()) {
            (Some("And"), a) => { let v = many(self, a, neg)?; if neg { Tree::Or(v) } else { Tree::And(v) } }
            (Some("Or"), a) => { let v = many(self, a, neg)?; if neg { Tree::And(v) } else { Tree::Or(v) } }
            (Some("Not"), [a]) => self.build(a, !neg, vars, ext)?,
            (Some(h @ ("Less" | "LessEqual" | "Greater" | "GreaterEqual")), a) if a.len() >= 2 => {
                let v = a.windows(2).map(|w| {
                    let (l, r) = if h.starts_with('L') { (&w[0], &w[1]) } else { (&w[1], &w[0]) };
                    let (l, r) = if neg { (r, l) } else { (l, r) };
                    let d = Expr::call("Subtract", vec![l.clone(), r.clone()]);
                    let strict = h.len() < 8;
                    self.leaves.push((Prog::new(&d, vars, ext)?, strict != neg));
                    Ok(Tree::Leaf(self.leaves.len() - 1))
                }).collect::<Result<Vec<_>, String>>()?;
                if v.len() == 1 { v.into_iter().next().unwrap() } else if neg { Tree::Or(v) } else { Tree::And(v) }
            }
            (Some("Nand"), a) => self.build(&Expr::call("And", a.to_vec()), !neg, vars, ext)?,
            (Some("Nor"), a) => self.build(&Expr::call("Or", a.to_vec()), !neg, vars, ext)?,
            (Some("Implies"), [a, b]) => self.build(&Expr::call("Or", vec![Expr::call("Not", vec![a.clone()]), b.clone()]), neg, vars, ext)?,
            (Some("Xor"), [a, b]) => {
                let not = |x: &Expr| Expr::call("Not", vec![x.clone()]);
                let one = |x: Expr, y: Expr| Expr::call("And", vec![x, y]);
                self.build(&Expr::call("Or", vec![one(a.clone(), not(b)), one(not(a), b.clone())]), neg, vars, ext)?
            }
            // everything but a curve, which the caller draws
            (Some("Unequal"), [_, _]) if !neg => Tree::Const(true),
            (Some("Equal" | "Unequal"), _) => return Err("An equation describes a curve, not a region; use ContourPlot for it".into()),
            _ if e.is_sym("True") => Tree::Const(!neg),
            _ if e.is_sym("False") => Tree::Const(neg),
            _ => return Err(format!("{e} isn't an inequality; write a condition such as x^2 + y^2 < 1")),
        })
    }
    /// Value and the leaf that decides it. Undefined counts as "not in the region".
    fn eval<T: Copy>(t: &Tree, v: &[T], min: &impl Fn(T, T) -> bool, yes: T, no: T) -> (T, usize) {
        match t {
            Tree::Leaf(i) => (v[*i], *i),
            Tree::Const(b) => (if *b { yes } else { no }, usize::MAX),
            Tree::And(a) => a.iter().map(|x| Cond::eval(x, v, min, yes, no)).reduce(|a, b| if min(a.0, b.0) { b } else { a }).unwrap(),
            Tree::Or(a) => a.iter().map(|x| Cond::eval(x, v, min, yes, no)).reduce(|a, b| if min(a.0, b.0) { a } else { b }).unwrap(),
        }
    }
}
pub fn region(e: &Expr, vars: &[Expr; 2], x: Axis, y: Axis, max: usize, ext: &[Ext]) -> Result<Region, String> {
    let mut c = Cond { tree: Tree::Const(true), leaves: vec![] };
    c.tree = c.build(e, false, vars, ext)?;
    let sure = c.leaves.iter().all(|l| l.0.sure);
    let bits = 8u32; // 256 cells across, about two and a half pixels each
    let n = 1usize << bits;
    let (px, py) = (|i: f64| x.inv(i / n as f64 * x.px), |j: f64| y.inv(j / n as f64 * y.px));
    let mut bf = vec![];
    let mut val = |c: &Cond, p: P2| {
        let v: Vec<f64> = c.leaves.iter().map(|l| { let v = l.0.run(&[J::<f64, 0>::k(p[0]), J::k(p[1])], &mut bf).v; if v.is_nan() { 1e300 } else { v.clamp(-1e299, 1e299) } }).collect();
        Cond::eval(&c.tree, &v, &|a, b| a < b, -1.0, 1.0)
    };
    // corners by sampling; interval arithmetic then confirms or refines whole blocks
    let mut v = vec![0.0f64; (n + 1) * (n + 1)];
    for j in 0..=n { for i in 0..=n { v[j * (n + 1) + i] = val(&c, [px(i as f64), py(j as f64)]).0 } }
    let mut certain = vec![0i8; n * n];
    let (mut decided, mut evals) = (0usize, 0);
    if sure {
        let mut todo = vec![(0u32, 0usize, 0usize)];
        while let Some((d, i, j)) = todo.pop() {
            let s = n >> d;
            let (ix, iy) = (Iv::new(px((i * s) as f64), px(((i + 1) * s) as f64)), Iv::new(py((j * s) as f64), py(((j + 1) * s) as f64)));
            // 1 = holds everywhere, -1 = nowhere, 0 = undecided
            let t: Vec<i8> = c.leaves.iter().map(|l| {
                evals += 1;
                let r = l.0.iv(&[ix, iy]);
                if r.none() { return -1 }
                let yes = r.def == crate::iv::Def::Everywhere && if l.1 { r.hi < 0.0 } else { r.hi <= 0.0 };
                let no = if l.1 { r.lo >= 0.0 } else { r.lo > 0.0 };
                yes as i8 - no as i8
            }).collect();
            let r = Cond::eval(&c.tree, &t, &|a, b| a > b, 1, -1).0;
            if r != 0 {
                for b in j * s..(j + 1) * s { for a in i * s..(i + 1) * s { certain[b * n + a] = r } }
                decided += s * s;
            } else if d < bits && evals < max {
                for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { todo.push((d + 1, 2 * i + a, 2 * j + b)) }
            }
        }
    }
    // directed edges around the filled part of each cell; shared edges cancel
    type Pt = (u8, u32, u32);
    let mut edges: HashMap<(Pt, Pt), i32> = HashMap::new();
    let mut place: HashMap<Pt, P2> = HashMap::new();
    let mut frontier: Vec<(Vec<P2>, bool)> = vec![];
    let mut area = 0.0;
    for j in 0..n {
        for i in 0..n {
            let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let s = q.map(|(a, b)| v[b * (n + 1) + a]);
            let k = certain[j * n + i];
            if k < 0 { continue }
            let mut poly: Vec<(Pt, bool)> = vec![];
            for t in 0..4 {
                let (p, r) = (q[t], q[(t + 1) % 4]);
                let (fp, fr) = (s[t], s[(t + 1) % 4]);
                let (ip, ir) = (fp < 0.0 || k > 0, fr < 0.0 || k > 0);
                if ip {
                    let id = (0u8, p.0 as u32, p.1 as u32);
                    place.entry(id).or_insert_with(|| [px(p.0 as f64), py(p.1 as f64)]);
                    poly.push((id, false));
                }
                if ip != ir {
                    let id = if p.1 == r.1 { (1u8, p.0.min(r.0) as u32, p.1 as u32) } else { (2u8, p.0 as u32, p.1.min(r.1) as u32) };
                    place.entry(id).or_insert_with(|| {
                        // bisect the edge: exact for any function, not only linear ones
                        let at = |t: f64| [px(p.0 as f64 * (1.0 - t) + r.0 as f64 * t), py(p.1 as f64 * (1.0 - t) + r.1 as f64 * t)];
                        let (mut a, mut b) = (0.0, 1.0);
                        for _ in 0..14 { let m = 0.5 * (a + b); if (val(&c, at(m)).0 < 0.0) == ip { a = m } else { b = m } }
                        at(0.5 * (a + b))
                    });
                    poly.push((id, true));
                }
            }
            if poly.len() < 3 { continue }
            // two opposite corners inside: decide by the centre whether they connect
            let cuts = poly.iter().filter(|p| p.1).count();
            let parts: Vec<Vec<(Pt, bool)>> = if cuts == 4 && val(&c, [px(i as f64 + 0.5), py(j as f64 + 0.5)]).0 >= 0.0 {
                let mut out = vec![];
                for t in 0..poly.len() { if !poly[t].1 { let l = poly.len(); out.push(vec![poly[(t + l - 1) % l], poly[t], poly[(t + 1) % l]]) } }
                out
            } else { vec![poly] };
            for p in parts {
                let l = p.len();
                for t in 0..l {
                    let (a, b) = (p[t], p[(t + 1) % l]);
                    let (pa, pb) = (place[&a.0], place[&b.0]);
                    area += 0.5 * (pa[0] * pb[1] - pb[0] * pa[1]);
                    if a.1 && b.1 {
                        let m = [0.5 * (pa[0] + pb[0]), 0.5 * (pa[1] + pb[1])];
                        let who = val(&c, m).1;
                        frontier.push((vec![pa, pb], c.leaves.get(who).is_some_and(|l| !l.1)));
                    }
                    if edges.contains_key(&(b.0, a.0)) { let e = edges.get_mut(&(b.0, a.0)).unwrap(); *e -= 1; if *e == 0 { edges.remove(&(b.0, a.0)); } } else { *edges.entry((a.0, b.0)).or_insert(0) += 1 }
                }
            }
        }
    }
    let mut next: HashMap<Pt, Vec<Pt>> = HashMap::new();
    let mut keys: Vec<(Pt, Pt)> = edges.keys().copied().collect();
    keys.sort();
    for (a, b) in &keys { next.entry(*a).or_default().push(*b) }
    let mut loops = vec![];
    for (a, _) in keys {
        while let Some(mut b) = next.get_mut(&a).and_then(|v| v.pop()) {
            let mut l = vec![place[&a]];
            while b != a {
                let p = place[&b];
                // drop points in the middle of straight runs
                if l.len() >= 2 { let (u, v) = (l[l.len() - 2], l[l.len() - 1]); if (u[0] == v[0] && v[0] == p[0]) || (u[1] == v[1] && v[1] == p[1]) { l.pop(); } }
                l.push(p);
                match next.get_mut(&b).and_then(|v| v.pop()) { Some(n) => b = n, None => break }
            }
            loops.push(l);
        }
    }
    let mut border = vec![];
    for closed in [true, false] {
        let part: Vec<Vec<P2>> = frontier.iter().filter(|f| f.1 == closed).map(|f| f.0.clone()).filter(|p| p[0] != p[1]).collect();
        border.extend(stitch(part, &x, &y).into_iter().map(|p| (p, closed)));
    }
    let any = !loops.is_empty();
    Ok(Region { loops, border, decided: decided as f64 / (n * n) as f64, area, pieces: frontier.len(), any })
}
