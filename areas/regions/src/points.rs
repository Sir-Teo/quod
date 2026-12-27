//! Many points in a plane: the line around them, triangles between them, who is nearest to whom.
use crate::{exact::*, mesh::Mesh, read, region::poly, tool::*};
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;
use std::collections::HashMap;

const MOST: usize = 1000;
fn some(cx: &mut Cx, e: &Expr) -> R<Spots> {
    if e.len() > MOST { return cx.refuse(No::Unsupported, say!("At most {most} points are taken here", most = MOST)) }
    plane(cx, e)
}
pub fn hull_of(cx: &mut Cx, a: &[Expr]) -> R {
    let s = some(cx, &a[0])?;
    rough(cx, s.rough);
    cx.spend(3000 * s.p.len() as u64)?;
    let h = hull(&s.flat());
    if h.len() < 3 { cx.note("All these points lie on one line, so there is nothing between them") }
    done(list(h.iter().map(|p| s.point(p)).collect()))
}
pub fn hull_area(cx: &mut Cx, a: &[Expr]) -> R {
    let s = some(cx, &a[0])?;
    rough(cx, s.rough);
    cx.spend(3000 * s.p.len() as u64)?;
    let h = hull(&s.flat());
    done(s.with(back(if h.len() < 3 { zero() } else { area(&h) }, s.rough), 2))
}

// ---------- triangles ----------
const FAR: usize = usize::MAX;
struct Net<'p> {
    p: &'p [Q],
    f: Vec<[f64; 2]>,
    /// Larger than every coordinate
    top: f64,
}
impl Net<'_> {
    /// `side`, by machine numbers unless it is close.
    fn side(&self, a: usize, b: usize, c: usize) -> i32 {
        let [p, q, r] = [a, b, c].map(|k| self.f[k]);
        let d = [q[0] - p[0], q[1] - p[1], r[0] - p[0], r[1] - p[1]];
        let t = d[0] * d[3] - d[1] * d[2];
        let w = d.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        if t.abs() > 1e-13 * self.top.max(w) * w { t.signum() as i32 } else { side(&self.p[a], &self.p[b], &self.p[c]) }
    }
    /// Does d lie inside the circle through a, b, c, which go against the clock? The third may be the place far outside:
    /// then the circle is everything on the other side of the line.
    fn within(&self, t: [usize; 3], d: usize) -> bool {
        let [a, b, c] = t;
        if c == FAR { let s = self.side(a, b, d); return s > 0 || s == 0 && between(&self.p[a], &self.p[b], &self.p[d]) }
        let v = t.map(|k| [self.f[k][0] - self.f[d][0], self.f[k][1] - self.f[d][1]]);
        let sq = v.map(|v| v[0] * v[0] + v[1] * v[1]);
        let m = |i: usize, j: usize| v[i][0] * v[j][1] - v[j][0] * v[i][1];
        let e = sq[0] * m(1, 2) + sq[1] * m(2, 0) + sq[2] * m(0, 1);
        let w = v.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
        if e.abs() > 1e-12 * self.top.max(w) * w * w * w { return e > 0.0 }
        let v = t.map(|k| [&self.p[k][0] - &self.p[d][0], &self.p[k][1] - &self.p[d][1]]);
        let m = |i: usize, j: usize| &(&v[i][0] * &v[j][1]) - &(&v[j][0] * &v[i][1]);
        let sq = |i: usize| &(&v[i][0] * &v[i][0]) + &(&v[i][1] * &v[i][1]);
        sign(&(&(&(&sq(0) * &m(1, 2)) + &(&sq(1) * &m(2, 0))) + &(&sq(2) * &m(0, 1)))) > 0
    }
}
/// The triangles of Delaunay: no point lies inside the circle around another triangle. One point after the other is put in
/// (Bowyer 1981, Watson 1981), with a corner far outside behind every side of the hull. Empty if all lie on one line.
pub fn delaunay(p: &[Q]) -> Vec<[usize; 3]> {
    let f: Vec<[f64; 2]> = p.iter().map(|p| [p[0].to_f64(), p[1].to_f64()]).collect();
    let top = f.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
    let net = Net { p, f, top };
    let n = p.len();
    let Some(k) = (2..n).find(|k| net.side(0, 1, *k) != 0) else { return vec![] };
    let (a, b) = if net.side(0, 1, k) > 0 { (0, 1) } else { (1, 0) };
    let mut t = vec![[a, b, k], [b, a, FAR], [k, b, FAR], [a, k, FAR]];
    for d in (2..n).filter(|d| *d != k) {
        let (out, keep): (Vec<_>, Vec<_>) = t.into_iter().partition(|t| net.within(*t, d));
        t = keep;
        let edges: Vec<(usize, usize)> = out.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).collect();
        let had: std::collections::HashSet<(usize, usize)> = edges.iter().copied().collect();
        for (u, v) in edges {
            if had.contains(&(v, u)) { continue }
            t.push(if u == FAR { [v, d, FAR] } else if v == FAR { [d, u, FAR] } else { [u, v, d] });
        }
    }
    t.retain(|t| !t.contains(&FAR));
    t
}
fn distinct(cx: &mut Cx, s: &mut Spots) {
    let n = s.p.len();
    let mut seen = std::collections::HashSet::new();
    s.p.retain(|p| seen.insert(p.clone()));
    if s.p.len() < n { cx.note(say!("Points that stand there more than once count once, so there are {n}", n = s.p.len())) }
}
fn joined(cx: &mut Cx, e: &Expr) -> R<(Spots, Vec<[usize; 3]>)> {
    let mut s = some(cx, e)?;
    rough(cx, s.rough);
    distinct(cx, &mut s);
    let n = s.p.len() as u64;
    cx.spend(3000 * n + 60 * n * n)?;
    let t = delaunay(&s.flat());
    Ok((s, t))
}
pub fn delaunay_mesh(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, t) = joined(cx, &a[0])?;
    if t.is_empty() { return cx.refuse(No::Undefined, "There is no triangle between these points: there have to be three that do not lie on one line") }
    // Two triangles whose four corners lie on one circle could be cut along the other diagonal as well
    let p = s.flat();
    let mut over: HashMap<(usize, usize), usize> = HashMap::new();
    let mut free = false;
    for t in &t {
        for k in 0..3 {
            let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
            if let Some(d) = over.insert((a.min(b), a.max(b)), c) {
                let v: Vec<[Rat; 3]> = [a, b, c].iter().map(|j| { let (x, y) = (&p[*j][0] - &p[d][0], &p[*j][1] - &p[d][1]); let z = &(&x * &x) + &(&y * &y); [x, y, z] }).collect();
                let m = |i: usize, j: usize| &(&v[i][0] * &v[j][1]) - &(&v[i][1] * &v[j][0]);
                free |= (&(&(&v[0][2] * &m(1, 2)) - &(&v[1][2] * &m(0, 2))) + &(&v[2][2] * &m(0, 1))).is_zero();
            }
        }
    }
    if free { cx.note("Some four of these points lie on one circle, so there the other diagonal would be just as good, and other programs may choose it") }
    // The points are kept as machine numbers in a mesh
    if s.p.iter().flatten().any(|x| !x.is_int()) { cx.rests_on(Basis::Machine) }
    done(Mesh::new(s.p.iter().map(|p| p.iter().map(Rat::to_f64).collect()).collect(), t.iter().map(|t| t.iter().map(|k| *k as u32).collect()).collect()).expr())
}
/// For every point the part of the frame that is nearer to it than to all others.
pub struct Cells {
    pub s: Spots,
    pub cells: Vec<Vec<Q>>,
    pub t: Vec<[usize; 3]>,
}
pub fn cells(cx: &mut Cx, e: &Expr, frame: &Expr) -> R<Cells> {
    let (s, t) = joined(cx, e)?;
    let p = s.flat();
    if p.len() < 2 { return cx.refuse(No::Input, "This needs at least two different points") }
    let given = part(frame).iter().map(|r| part(r).iter().filter_map(quod_area::draw::num).filter_map(Rat::from_f64).collect::<Vec<_>>()).collect::<Vec<_>>();
    let (lo, hi) = match &given[..] {
        [x, y] if x.len() == 2 && y.len() == 2 && x[0] < x[1] && y[0] < y[1] => ([x[0].clone(), y[0].clone()], [x[1].clone(), y[1].clone()]),
        _ if frame.is_sym("Automatic") => {
            let ends = |k: usize| { let v = || p.iter().map(move |p| p[k].clone()); (v().min().unwrap_or(zero()), v().max().unwrap_or(zero())) };
            let ((a, b), (c, d)) = (ends(0), ends(1));
            let wide = (&b - &a).max(&d - &c);
            let m = &wide / &Rat::from(4);
            ([&a - &m, &c - &m], [&b + &m, &d + &m])
        }
        _ => return cx.refuse(No::Input, "The frame is {{x0, x1}, {y0, y1}} with the smaller number first, or Automatic"),
    };
    let square: Vec<Q> = { let ([a, b], [c, d]) = (lo, hi); vec![[a.clone(), b.clone()], [c.clone(), b], [c, d.clone()], [a, d]] };
    let mut next: HashMap<usize, Vec<usize>> = HashMap::new();
    for t in &t { for k in 0..3 { let e = next.entry(t[k]).or_default(); for j in [t[(k + 1) % 3], t[(k + 2) % 3]] { if !e.contains(&j) { e.push(j) } } } }
    cx.spend(200_000 * p.len() as u64)?;
    let two = Rat::from(2);
    let cells = (0..p.len()).map(|k| {
        let mut c = square.clone();
        let near: Vec<usize> = match next.get(&k) { Some(v) => v.clone(), None => (0..p.len()).filter(|j| *j != k).collect() };
        for j in near {
            let d: Q = std::array::from_fn(|i| &p[j][i] - &p[k][i]);
            let m: Q = std::array::from_fn(|i| &(&p[j][i] + &p[k][i]) / &two);
            let to = [&m[0] - &d[1], &m[1] + &d[0]];
            if c.len() > 2 { c = cut(&c, &m, &to) }
        }
        c
    }).collect();
    Ok(Cells { s, cells, t })
}
pub fn voronoi_areas(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cells(cx, &a[0], &a[1])?;
    cx.note("The outer cells have no end, so they are cut off at a frame around the points");
    done(list(c.cells.iter().zip(&c.s.p).map(|(v, p)| list(vec![c.s.point(p), c.s.with(back(if v.len() > 2 { area(v) } else { zero() }, c.s.rough), 2)])).collect()))
}

// ---------- near and far ----------
pub struct Places {
    pub s: Spots,
    pub names: Vec<Option<String>>,
}
pub fn places(cx: &mut Cx, e: &Expr) -> R<Places> {
    if e.len() > MOST { return cx.refuse(No::Unsupported, say!("At most {most} places are taken here", most = MOST)) }
    let (mut n, mut p) = (vec![], vec![]);
    for x in part(e) { match x.args_of("Rule") { Some([a, b]) => { n.push(a.as_str().map(String::from)); p.push(b.clone()) } _ => { n.push(None); p.push(x) } } }
    Ok(Places { s: spots(cx, &list(p))?, names: n })
}
impl Places {
    fn name(&self, k: usize) -> Expr {
        match &self.names[k] { Some(n) => s(n.clone()), None => self.s.point(&self.s.p[k]) }
    }
}
fn sorted(cx: &mut Cx, a: &[Expr]) -> R<(Places, Vec<(Rat, usize)>)> {
    let mut v = places(cx, &a[0])?;
    let q = v.s.also(cx, &a[1])?;
    rough(cx, v.s.rough);
    cx.spend(1000 * v.names.len() as u64)?;
    let mut d: Vec<(Rat, usize)> = v.s.p.iter().map(|p| square(p, &q)).zip(0..).collect();
    d.sort();
    Ok((v, d))
}
pub fn nearest_place(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, d) = sorted(cx, a)?;
    let r = root(cx, &d[0].0)?;
    let r = if v.s.rough { Expr::real(value(cx, &r).unwrap_or(0.0)) } else { r };
    let ties: Vec<String> = d.iter().filter(|x| x.0 == d[0].0).skip(1).map(|x| said(&v.name(x.1))).collect();
    match &ties[..] { [] => {} [one] => cx.note(say!("{one} is just as near", one)), _ => cx.note(say!("{others} are just as near", others = ties.join(" and "))) }
    cx.note(say!("It is {far} away in a straight line; the way there can be longer", far = v.s.with(r, 1)));
    done(v.name(d[0].1))
}
fn said(e: &Expr) -> String {
    e.as_str().map_or_else(|| read::said_point(e), String::from)
}
pub fn by_distance(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, d) = sorted(cx, a)?;
    let mut out = vec![];
    for (r, k) in &d {
        let far = root(cx, r)?;
        let far = if v.s.rough { Expr::real(value(cx, &far).unwrap_or(0.0)) } else { far };
        out.push(list(vec![v.name(*k), v.s.with(far, 1)]));
    }
    done(list(out))
}
/// The two that lie nearest to each other, or farthest apart.
fn pairs(cx: &mut Cx, e: &Expr, far: bool) -> R {
    let v = places(cx, e)?;
    let n = v.names.len();
    if n < 2 { return cx.refuse(No::Input, "This needs at least two points") }
    rough(cx, v.s.rough);
    cx.spend(40 * (n * n) as u64)?;
    let f: Vec<Vec<f64>> = v.s.p.iter().map(|p| p.iter().map(Rat::to_f64).collect()).collect();
    let d = |i: usize, j: usize| f[i].iter().zip(&f[j]).map(|(a, b)| (a - b) * (a - b)).sum::<f64>();
    let all = || (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j)));
    let best = all().map(|(i, j)| d(i, j)).fold(if far { 0.0 } else { f64::MAX }, |a, b| if far { a.max(b) } else { a.min(b) });
    let top = f.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
    // Those within the rounding of the best one are compared exactly
    let slack = 1e-12 * (best + top * best.sqrt() + top * top * 1e-15);
    let mut close: Vec<(Rat, (usize, usize))> = all().filter(|(i, j)| (d(*i, *j) - best).abs() <= slack).take(5000).map(|(i, j)| (square(&v.s.p[i], &v.s.p[j]), (i, j))).collect();
    close.sort_by(|a, b| if far { b.0.cmp(&a.0) } else { a.0.cmp(&b.0) }.then(a.1.cmp(&b.1)));
    let (r, (i, j)) = close[0].clone();
    let same = close.iter().filter(|c| c.0 == r).count();
    if same > 1 { cx.note(say!("{n} pairs are at this distance, and this is the first of them", n = same)) }
    let l = root(cx, &r)?;
    let l = if v.s.rough { Expr::real(value(cx, &l).unwrap_or(0.0)) } else { l };
    done(list(vec![v.name(i), v.name(j), v.s.with(l, 1)]))
}
pub fn closest(cx: &mut Cx, a: &[Expr]) -> R {
    pairs(cx, &a[0], false)
}
pub fn farthest(cx: &mut Cx, a: &[Expr]) -> R {
    pairs(cx, &a[0], true)
}
/// The smallest circle around all points: two or three of them lie on it. Centre and square of the radius.
pub fn circle(p: &[Q]) -> (Q, Rat) {
    let h = hull(p);
    let r = |c: &Q, a: &Q| square(c, a);
    let two = |a: &Q, b: &Q| { let c: Q = std::array::from_fn(|k| &(&a[k] + &b[k]) / &Rat::from(2)); let d = r(&c, a); (c, d) };
    let three = |a: &Q, b: &Q, c: &Q| {
        let d = &turn(a, b, c) * &Rat::from(2);
        let (u, v) = ([&b[0] - &a[0], &b[1] - &a[1]], [&c[0] - &a[0], &c[1] - &a[1]]);
        let (l, m) = (&(&u[0] * &u[0]) + &(&u[1] * &u[1]), &(&v[0] * &v[0]) + &(&v[1] * &v[1]));
        let x = [&(&(&v[1] * &l) - &(&u[1] * &m)) / &d, &(&(&u[0] * &m) - &(&v[0] * &l)) / &d];
        let q: Q = std::array::from_fn(|k| &a[k] + &x[k]);
        let s = r(&q, a);
        (q, s)
    };
    // One corner after the other: one that lies outside is on the circle of all up to it
    let mut best = (h[0].clone(), zero());
    for i in 1..h.len() {
        if r(&best.0, &h[i]) <= best.1 { continue }
        best = (h[i].clone(), zero());
        for j in 0..i {
            if r(&best.0, &h[j]) <= best.1 { continue }
            best = two(&h[i], &h[j]);
            for k in 0..j { if r(&best.0, &h[k]) > best.1 { best = three(&h[i], &h[j], &h[k]) } }
        }
    }
    best
}
pub fn smallest_circle(cx: &mut Cx, a: &[Expr]) -> R {
    let s = some(cx, &a[0])?;
    rough(cx, s.rough);
    let n = s.p.len() as u64;
    cx.spend(3000 * n + 300 * n * n)?;
    let (c, r) = circle(&s.flat());
    let r = root(cx, &r)?;
    let r = if s.rough { Expr::real(value(cx, &r).unwrap_or(0.0)) } else { r };
    done(list(vec![rule("centre", s.point(&c)), rule("radius", s.with(r, 1))]))
}

// ---------- a plot of land ----------
pub fn land(cx: &mut Cx, a: &[Expr]) -> R {
    let s = poly(cx, &a[0])?;
    rough(cx, s.rough);
    if s.unit.is_empty() { cx.note("No unit was given. If the corners are in metres, this is in square metres, and 10,000 of them are a hectare") }
    done(s.with(back(area(&s.flat()), s.rough), 2))
}
/// No corner points inwards: walking round one always turns to the same side.
pub fn convex(cx: &mut Cx, a: &[Expr]) -> R {
    let s = poly(cx, &a[0])?;
    let p = s.flat();
    let n = p.len();
    let v: Vec<i32> = (0..n).map(|k| side(&p[k], &p[(k + 1) % n], &p[(k + 2) % n])).collect();
    let most = if v.iter().sum::<i32>() < 0 { -1 } else { 1 };
    let bad: Vec<String> = (0..n).filter(|k| v[*k] == -most).map(|k| crate::read::said_point(&s.point(&p[(k + 1) % n]))).collect();
    if !bad.is_empty() { cx.note(say!("At {bad} it points inwards", bad = bad.join(", "))) }
    if v.contains(&0) { cx.note("One of the corners lies on a straight line between its neighbours, which does not stop it from being convex") }
    done(Expr::bool(bad.is_empty()))
}
pub fn rectangle(cx: &mut Cx, a: &[Expr]) -> R {
    for x in &a[..2] { if !x.args_of("Quantity").and_then(|q| quod_area::draw::num(&q[0])).is_some_and(|x| x > 0.0) { return cx.refuse(No::Input, "Both sides have to be above 0") } }
    let v = cx.value(&call("Times", vec![a[0].clone(), a[1].clone()]))?;
    // An are is a square of 10 m by 10 m, and its name is no unit elsewhere, because it is a word of every sentence
    if a[2].as_str() == Some("are") {
        let m = cx.value(&call("ConvertTo", vec![v, crate::tool::s("m^2")]))?;
        let Some([n, _]) = m.args_of("Quantity") else { return cx.refuse(No::Input, "Both sides have to be lengths") };
        let n = ask(cx, "nn/100", &[("nn", n)])?;
        cx.note("An are is 100 square metres, and a hectare 100 ares");
        return done(call("Quantity", vec![n, crate::tool::s("are")]));
    }
    done(cx.value(&call("ConvertTo", vec![v, a[2].clone()]))?)
}
/// A plot with three sides, which settle its area.
pub fn three_sides(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, s) = lengths(cx, &list(a.to_vec()))?;
    rough(cx, s.rough);
    let h = heron(&v[0], &v[1], &v[2]);
    if h.is_neg() || h.is_zero() { return cx.refuse(No::Undefined, "These sides do not close to a triangle: each has to be shorter than the other two together") }
    let r = root(cx, &h)?;
    let r = if s.rough { Expr::real(value(cx, &r).unwrap_or(0.0)) } else { r };
    done(s.with(r, 2))
}
pub fn fence(cx: &mut Cx, a: &[Expr]) -> R {
    let s = poly(cx, &a[0])?;
    rough(cx, s.rough);
    let v = along(cx, &s)?;
    done(s.with(v, 1))
}
fn along(cx: &mut Cx, s: &Spots) -> R<Expr> {
    crate::region::along(cx, s, true)
}
pub fn middle(cx: &mut Cx, a: &[Expr]) -> R {
    let s = poly(cx, &a[0])?;
    rough(cx, s.rough);
    let c = centroid(&s.flat());
    if inside(&s.flat(), &c) < 0 { cx.note("The figure is so bent that this point lies outside of it") }
    done(s.point(&c))
}
/// Sides in a row in one unit, as points on a line, which brings the unit and the rounding with it.
fn lengths(cx: &mut Cx, e: &Expr) -> R<(Vec<Rat>, Spots)> {
    let v = part(e);
    let mut s = spots(cx, &list(vec![list(vec![v[0].clone(), v[0].clone()])]))?;
    let mut out = vec![s.p[0][0].clone()];
    for x in &v[1..] { out.push(s.also(cx, &list(vec![x.clone(), x.clone()]))?.remove(0)) }
    Ok((out, s))
}
fn heron(a: &Rat, b: &Rat, c: &Rat) -> Rat {
    let s = &(&(a + b) + c) / &Rat::from(2);
    &(&s * &(&s - a)) * &(&(&s - b) * &(&s - c))
}
/// Four sides settle no area, because the corners can give way as in a wooden frame. At most it is that of the plot whose
/// corners lie on one circle (Brahmagupta).
pub fn largest(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, s) = lengths(cx, &a[0])?;
    rough(cx, s.rough);
    let half = &v.iter().fold(zero(), |s, x| &s + x) / &Rat::from(2);
    if v.iter().any(|x| *x >= half) { return cx.refuse(No::Undefined, "One of these sides is as long as the other three together, so they do not close") }
    let r = root(cx, &v.iter().fold(Rat::one(), |p, x| &p * &(&half - x)))?;
    let r = if s.rough { Expr::real(value(cx, &r).unwrap_or(0.0)) } else { r };
    cx.note("Four sides alone do not settle the area: with the same sides the plot can lean and get smaller. This is the most that it can be. Measure one diagonal as well, and the area is settled");
    done(s.with(r, 2))
}
pub fn by_diagonal(cx: &mut Cx, a: &[Expr]) -> R {
    let mut all = part(&a[0]);
    all.push(a[1].clone());
    let (v, s) = lengths(cx, &list(all))?;
    rough(cx, s.rough);
    let d = &v[4];
    let mut two = vec![];
    for (p, q) in [(&v[0], &v[1]), (&v[2], &v[3])] {
        let h = heron(p, q, d);
        if h.is_neg() || h.is_zero() { return cx.refuse(No::Undefined, "The diagonal does not fit: together with two neighbouring sides it has to make a triangle. The first two sides have to lie on one side of the diagonal and the last two on the other") }
        two.push(root(cx, &h)?);
    }
    let r = ask(cx, "aa + bb", &[("aa", &two[0]), ("bb", &two[1])])?;
    let r = if s.rough { Expr::real(value(cx, &r).unwrap_or(0.0)) } else { r };
    cx.note("The diagonal goes from the start of the first side to the end of the second one, and the plot has no corner that points inwards");
    done(s.with(r, 2))
}
/// Points of a grid inside a figure and on its border, for corners with whole numbers: counted, and by Pick's theorem.
pub fn lattice(cx: &mut Cx, a: &[Expr]) -> R {
    let s = poly(cx, &a[0])?;
    if s.rough || !s.unit.is_empty() || s.p.iter().flatten().any(|x| !x.is_int()) { return cx.refuse(No::Input, "This is for corners with whole numbers and without a unit") }
    let p = s.flat();
    let edge = (0..p.len()).fold(quod_num::Int::from(0), |s, k| { let q = &p[(k + 1) % p.len()]; &s + &(&q[0] - &p[k][0]).num().gcd((&q[1] - &p[k][1]).num()).abs() });
    // A = I + B/2 - 1
    let within = &(&area(&p) - &(&Rat::from(edge.clone()) / &Rat::from(2))) + &Rat::one();
    done(list(vec![rule("inside", Expr::rat(within)), rule("on the border", Expr::int(edge))]))
}
pub fn cut_up(cx: &mut Cx, a: &[Expr]) -> R {
    let s = poly(cx, &a[0])?;
    if s.p.len() > 200 { return cx.refuse(No::Unsupported, "At most 200 corners are taken here") }
    rough(cx, s.rough);
    let p = s.flat();
    cx.spend(3000 * (p.len() * p.len()) as u64)?;
    done(list(triangles(&p).iter().map(|t| list(t.iter().map(|k| s.point(&p[*k])).collect())).collect()))
}
