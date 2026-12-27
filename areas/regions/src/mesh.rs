//! Surfaces made of flat pieces: points and, for each piece, the numbers of its corners. Read from and written to the files that
//! 3D printers and drawing programs use: STL with its two forms, OBJ and OFF.
use crate::{exact::*, region::normal, tool::*};
use quod_area::draw::num;
use quod_area::{say, Basis, Cx, No, Stored, R};
use quod_expr::{Expr, Leaf};
use quod_num::Rat;
use std::borrow::Cow;
use std::collections::HashMap;

/// So many pieces at most, about what a file of 25 megabytes has.
const MOST: usize = 500_000;
/// Up to here everything is added up with fractions if the coordinates are whole numbers.
const EXACT: usize = 5_000;

#[derive(Clone)]
pub struct Mesh {
    pub p: Vec<Vec<f64>>,
    pub f: Vec<Vec<u32>>,
}
impl Leaf for Mesh {
    fn to_expr(&self) -> Expr {
        let n = |x: &f64| if x.fract() == 0.0 && x.abs() < 9e15 { Expr::from(*x as i64) } else { Expr::real(*x) };
        let p = self.p.iter().map(|p| list(p.iter().map(n).collect())).collect();
        let f = self.f.iter().map(|f| call("Polygon", vec![list(f.iter().map(|k| Expr::from(*k as i64 + 1)).collect())])).collect();
        call("MeshRegion", vec![list(p), list(f)])
    }
}
impl Stored for Mesh {
    fn from_expr(e: &Expr) -> Option<Mesh> {
        let [p, f] = e.args() else { return None };
        let p: Vec<Vec<f64>> = part(p).iter().map(|p| part(p).iter().map(num).collect::<Option<Vec<f64>>>()).collect::<Option<_>>()?;
        let wide = p.first()?.len();
        if !(2..=3).contains(&wide) || p.iter().any(|q| q.len() != wide) { return None }
        // Polygon[{1, 2, 3}], or the same for several pieces at once
        let one = |c: &Expr| -> Option<Vec<u32>> { let v = part(c).iter().map(|k| k.as_i64().filter(|k| *k > 0 && *k as u64 <= p.len() as u64).map(|k| k as u32 - 1)).collect::<Option<Vec<_>>>()?; let mut s = v.clone(); s.sort(); s.dedup(); (v.len() > 2 && s.len() == v.len()).then_some(v) };
        let mut out = vec![];
        for c in f.args() {
            let (Some("Polygon" | "Triangle"), [l]) = (c.head_name(), c.args()) else { return None };
            if l.at(0)?.is_list() { for x in part(l) { out.push(one(&x)?) } } else { out.push(one(l)?) }
        }
        (!out.is_empty()).then_some(Mesh { p, f: out })
    }
}
pub fn is(e: &Expr) -> bool {
    e.as_leaf::<Mesh>().is_some() || e.head_name() == Some("MeshRegion") && Mesh::from_expr(e).is_some()
}
pub fn of(e: &Expr) -> Option<Cow<'_, Mesh>> {
    if let Some(m) = e.as_leaf::<Mesh>() { return Some(Cow::Borrowed(m)) }
    if e.head_name() == Some("MeshRegion") { Mesh::from_expr(e).map(Cow::Owned) } else { None }
}
pub fn short(e: &Expr) -> String {
    of(e).map_or(e.to_string(), |m| format!("a mesh of {} points and {} faces", m.p.len(), m.f.len()))
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|k| a[(k + 1) % 3] * b[(k + 2) % 3] - a[(k + 2) % 3] * b[(k + 1) % 3])
}
impl Mesh {
    pub fn new(p: Vec<Vec<f64>>, f: Vec<Vec<u32>>) -> Mesh {
        Mesh { p, f }
    }
    pub fn expr(self) -> Expr {
        Expr::leaf(self)
    }
    pub fn wide(&self) -> usize {
        self.p[0].len()
    }
    pub fn at(&self, k: u32) -> [f64; 3] {
        let p = &self.p[k as usize];
        [p[0], p[1], p.get(2).copied().unwrap_or(0.0)]
    }
    /// Each piece cut into triangles from its first corner.
    fn thirds(&self) -> impl Iterator<Item = [u32; 3]> + '_ {
        self.f.iter().flat_map(|f| (1..f.len() - 1).map(|k| [f[0], f[k], f[k + 1]]))
    }
    /// Every edge with how often it is passed in the direction from the smaller number to the larger one, and back.
    fn edges(&self) -> HashMap<(u32, u32), (u32, u32)> {
        let mut e = HashMap::with_capacity(self.f.len() * 2);
        for f in &self.f {
            for k in 0..f.len() {
                let (a, b) = (f[k], f[(k + 1) % f.len()]);
                let c = e.entry((a.min(b), a.max(b))).or_insert((0, 0));
                if a < b { c.0 += 1 } else { c.1 += 1 }
            }
        }
        e
    }
    /// Does it have an inside: does every edge belong to two pieces?
    pub fn closed(&self) -> bool {
        self.wide() == 3 && self.edges().values().all(|c| c.0 + c.1 == 2)
    }
    /// Points that belong to a face, edges, faces.
    pub fn counts(&self) -> [i64; 3] {
        let mut used = vec![false; self.p.len()];
        self.f.iter().flatten().for_each(|k| used[*k as usize] = true);
        [used.iter().filter(|u| **u).count() as i64, self.edges().len() as i64, self.f.len() as i64]
    }
    fn whole(&self) -> bool {
        self.f.len() <= EXACT && self.p.iter().flatten().all(|x| x.fract() == 0.0 && x.abs() < 9e15)
    }
    fn rats(&self) -> Vec<Vec<Rat>> {
        self.p.iter().map(|p| p.iter().map(|x| Rat::from(*x as i64)).collect()).collect()
    }
    /// The areas of all pieces together.
    pub fn surface(&self, cx: &mut Cx) -> R<Expr> {
        cx.spend(60 * self.f.len() as u64)?;
        if self.wide() == 2 && self.whole() {
            let p = self.rats();
            return Ok(Expr::rat(self.f.iter().fold(zero(), |s, f| &s + &area(&f.iter().map(|k| { let q = &p[*k as usize]; [q[0].clone(), q[1].clone()] }).collect::<Vec<Q>>()).abs())));
        }
        if self.wide() == 3 && self.whole() && self.f.len() <= 200 {
            // Pieces with equal squares are added up under one root
            let p = self.rats();
            let mut v: Vec<Expr> = vec![];
            for f in &self.f {
                let mut n = [zero(), zero(), zero()];
                for k in 1..f.len() - 1 { let m = normal(&[0, k, k + 1].map(|j| p[f[j] as usize].clone())); for j in 0..3 { n[j] = &n[j] + &m[j] } }
                v.push(root(cx, &(&n.iter().fold(zero(), |s, x| &s + &(x * x)) / &Rat::from(4)))?);
            }
            return cx.value(&call("Plus", v));
        }
        cx.rests_on(Basis::Machine);
        // Of a face with a corner that points inwards some thirds lie outside of it. The arrows of all thirds added up have the
        // length of its area all the same
        Ok(Expr::real(self.f.iter().map(|f| {
            let n = (1..f.len() - 1).fold([0.0; 3], |s, k| { let [a, b, c] = [f[0], f[k], f[k + 1]].map(|k| self.at(k)); let n = cross(std::array::from_fn(|k| b[k] - a[k]), std::array::from_fn(|k| c[k] - a[k])); std::array::from_fn(|k| s[k] + n[k]) });
            n.iter().map(|x| x * x).sum::<f64>().sqrt() / 2.0
        }).sum()))
    }
    /// All pieces turned the same way round, so that their outside is on one side; `None` if that cannot be, as on a Klein
    /// bottle. The second value says whether anything had to be turned.
    fn turned(&self) -> Option<(Mesh, bool)> {
        let e = self.edges();
        if e.values().all(|c| *c == (1, 1)) { return Some((self.clone(), false)) }
        let mut by: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        for (k, f) in self.f.iter().enumerate() { for j in 0..f.len() { let (a, b) = (f[j], f[(j + 1) % f.len()]); by.entry((a.min(b), a.max(b))).or_default().push(k) } }
        let mut m = self.clone();
        let mut seen = vec![false; m.f.len()];
        for start in 0..m.f.len() {
            if std::mem::replace(&mut seen[start], true) { continue }
            let mut todo = vec![start];
            while let Some(k) = todo.pop() {
                let f = m.f[k].clone();
                for j in 0..f.len() {
                    let (a, b) = (f[j], f[(j + 1) % f.len()]);
                    for &o in &by[&(a.min(b), a.max(b))] {
                        if o == k { continue }
                        let g = &m.f[o];
                        let same = (0..g.len()).any(|i| g[i] == a && g[(i + 1) % g.len()] == b);
                        if seen[o] { if same { return None } continue }
                        if same { m.f[o].reverse() }
                        seen[o] = true;
                        todo.push(o);
                    }
                }
            }
        }
        Some((m, true))
    }
    fn solid(&self, cx: &mut Cx) -> R<Mesh> {
        cx.spend(400 * self.f.len() as u64)?;
        if self.wide() == 2 { return cx.refuse(No::Undefined, "This mesh lies in a plane and has no volume. Area says how large it is") }
        let open = self.edges().values().filter(|c| c.0 + c.1 != 2).count();
        if open > 0 { return cx.refuse(No::Undefined, say!("This surface is not closed: {open} of its edges do not belong to exactly two faces, so nobody can say what is inside. A program for 3D printing can repair such holes", open)) }
        match self.turned() {
            None => cx.refuse(No::Undefined, "The faces of this mesh cannot all be turned outwards, so it has no inside"),
            Some((m, false)) => Ok(m),
            Some((m, true)) => { cx.note("The faces did not all point outwards, so some were turned; if the mesh is made of several parts, all of them count as solid"); Ok(m.outward()) }
        }
    }
    /// Every part that hangs together with its volume above 0.
    fn outward(mut self) -> Mesh {
        let mut group: Vec<usize> = (0..self.p.len()).collect();
        fn top(g: &mut [usize], mut k: usize) -> usize { while g[k] != k { g[k] = g[g[k]]; k = g[k] } k }
        for f in &self.f { for w in f.windows(2) { let (a, b) = (top(&mut group, w[0] as usize), top(&mut group, w[1] as usize)); group[a] = b } }
        let mut v: HashMap<usize, f64> = HashMap::new();
        for t in self.thirds() { *v.entry(top(&mut group, t[0] as usize)).or_default() += self.six(t) }
        for f in &mut self.f { if v[&top(&mut group, f[0] as usize)] < 0.0 { f.reverse() } }
        self
    }
    /// Six times the volume between a triangle and the first point.
    fn six(&self, t: [u32; 3]) -> f64 {
        let o = self.at(self.f[0][0]);
        let [a, b, c] = t.map(|k| { let p = self.at(k); std::array::from_fn(|j| p[j] - o[j]) });
        let n = cross(b, c);
        (0..3).map(|k| a[k] * n[k]).sum()
    }
    pub fn volume(&self, cx: &mut Cx) -> R<Expr> {
        let m = self.solid(cx)?;
        if m.whole() {
            let p = m.rats();
            let six = m.thirds().fold(zero(), |s, t| { let n = normal(&[vec![zero(); 3], p[t[1] as usize].clone(), p[t[2] as usize].clone()]); &s + &(0..3).fold(zero(), |s, k| &s + &(&n[k] * &p[t[0] as usize][k])) });
            return Ok(Expr::rat(&six.abs() / &Rat::from(6)));
        }
        cx.rests_on(Basis::Machine);
        let v = m.thirds().map(|t| m.six(t)).sum::<f64>() / 6.0;
        // A second way: the columns between each face and the floor, seen along each of the three axes
        let o = m.at(m.f[0][0]);
        for k in 0..3 {
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            let w: f64 = m.thirds().map(|t| { let [a, b, c] = t.map(|q| m.at(q)); ((b[i] - a[i]) * (c[j] - a[j]) - (b[j] - a[j]) * (c[i] - a[i])) / 2.0 * ((a[k] + b[k] + c[k]) / 3.0 - o[k]) }).sum();
            let size = m.bounds_of().iter().map(|b| b[1] - b[0]).product::<f64>().abs();
            if (w - v).abs() > 1e-9 * size.max(v.abs()) { return cx.refuse(No::Unsupported, "Two ways to work out this volume do not agree, so the mesh is damaged or too fine for these numbers") }
        }
        Ok(Expr::real(v.abs()))
    }
    pub fn centre(&self, cx: &mut Cx) -> R<Expr> {
        cx.rests_on(Basis::Machine);
        if self.wide() == 2 || !self.closed() { return cx.refuse(No::Unsupported, "The centre is worked out here for closed surfaces") }
        let m = self.solid(cx)?;
        let (o, mut s, mut c) = (m.at(m.f[0][0]), 0.0, [0.0; 3]);
        for t in m.thirds() {
            let v = m.six(t);
            s += v;
            let p = t.map(|k| m.at(k));
            for k in 0..3 { c[k] += v * p.iter().map(|p| p[k] - o[k]).sum::<f64>() / 4.0 }
        }
        Ok(list((0..3).map(|k| Expr::real(c[k] / s + o[k])).collect()))
    }
    fn bounds_of(&self) -> Vec<[f64; 2]> {
        (0..self.wide()).map(|k| self.f.iter().flatten().map(|j| self.p[*j as usize][k]).fold([f64::MAX, f64::MIN], |b, x| [b[0].min(x), b[1].max(x)])).collect()
    }
    pub fn bounds(&self) -> Expr {
        list(self.bounds_of().iter().map(|b| list(b.iter().map(|x| if x.fract() == 0.0 && x.abs() < 9e15 { Expr::from(*x as i64) } else { Expr::real(*x) }).collect())).collect())
    }
    /// 1 inside, 0 on a face, -1 outside: how often the way straight up passes the surface. The way is laid through no edge.
    pub fn place(&self, cx: &mut Cx, q: &[Rat]) -> R<Option<i32>> {
        cx.spend(2000 * self.f.len() as u64)?;
        if q.len() != self.wide() { return cx.refuse(No::Input, "The point needs as many coordinates as the points of the mesh") }
        let exact = |k: u32| -> Vec<Rat> { self.p[k as usize].iter().filter_map(|x| Rat::from_f64(*x)).collect() };
        if self.wide() == 2 {
            let c = [q[0].clone(), q[1].clone()];
            return Ok(self.f.iter().map(|f| inside(&f.iter().map(|k| { let p = exact(*k); [p[0].clone(), p[1].clone()] }).collect::<Vec<Q>>(), &c)).max());
        }
        if !self.closed() { return cx.refuse(No::Undefined, "This surface is not closed, so it has no inside") }
        for try_ in 0..20i64 {
            // Slightly slanted, another way each time
            let d = [Rat::frac(1 + 7 * try_, 1009), Rat::frac(3 + 11 * try_, 1013), Rat::one()];
            let (mut n, mut bad) = (0, false);
            for t in self.thirds() {
                let [a, b, c] = t.map(exact);
                let m = normal(&[a.clone(), b.clone(), c.clone()]);
                let dot = |u: &[Rat; 3], v: &[Rat]| (0..3).fold(zero(), |s, k| &s + &(&u[k] * &v[k]));
                let (down, high) = (dot(&m, &d), &dot(&m, &a) - &dot(&m, q));
                if down.is_zero() { if high.is_zero() && m.iter().any(|x| !x.is_zero()) { bad = true; break } continue }
                let l = &high / &down;
                let at: Vec<Rat> = (0..3).map(|k| &q[k] + &(&l * &d[k])).collect();
                let s: Vec<i32> = [(&a, &b), (&b, &c), (&c, &a)].iter().map(|(u, v)| sign(&dot(&normal(&[(*u).clone(), (*v).clone(), at.clone()]), &m))).collect();
                let least = s.iter().min().copied().unwrap_or(-1);
                if least < 0 { continue }
                if l.is_zero() { return Ok(Some(0)) }
                if l.is_neg() { continue }
                if least == 0 { bad = true; break }
                n += 1;
            }
            if !bad { return Ok(Some(if n % 2 == 1 { 1 } else { -1 })) }
        }
        Ok(None)
    }
}
fn mesh<'e>(cx: &Cx, e: &'e Expr) -> R<Cow<'e, Mesh>> {
    match of(e) { Some(m) => Ok(m), None => cx.refuse(No::Input, "This is no mesh: MeshRegion[{{0, 0}, {1, 0}, {0, 1}}, {Polygon[{1, 2, 3}]}] has the points first and then the numbers of the corners of each face") }
}
pub fn coordinates(cx: &mut Cx, a: &[Expr]) -> R {
    let m = mesh(cx, &a[0])?;
    done(m.to_expr().args()[0].clone())
}
pub fn counts(cx: &mut Cx, a: &[Expr]) -> R {
    let [v, e, f] = mesh(cx, &a[0])?.counts();
    done(list(vec![rule("points", Expr::from(v)), rule("edges", Expr::from(e)), rule("faces", Expr::from(f))]))
}
pub fn closed(cx: &mut Cx, a: &[Expr]) -> R {
    done(Expr::bool(mesh(cx, &a[0])?.closed()))
}
/// What somebody wants to know about a file: size, faces, area, volume, holes.
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let m = mesh(cx, &a[0])?;
    let [v, e, f] = m.counts();
    let mut out = vec![rule("points", Expr::from(v)), rule("edges", Expr::from(e)), rule("faces", Expr::from(f))];
    let size = m.bounds();
    if m.wide() == 3 {
        out.push(rule("size", list(m.bounds_of().iter().map(|b| Expr::real(b[1] - b[0])).collect())));
        out.push(rule("surface", m.surface(cx)?));
        if m.closed() { out.push(rule("volume", m.volume(cx)?)) } else {
            let n = m.edges().values().filter(|c| c.0 + c.1 != 2).count();
            cx.note(say!("The surface is not closed: {n} edges do not belong to exactly two faces. So it has no volume", n));
        }
        cx.note("A mesh has no unit. Programs for 3D printing read the numbers of an STL file as millimetres");
    } else {
        out.extend([rule("from and to", size), rule("area", m.surface(cx)?)]);
    }
    done(list(out))
}

// ---------- files ----------
struct Made {
    p: Vec<Vec<f64>>,
    f: Vec<Vec<u32>>,
    known: HashMap<[u64; 3], u32>,
    /// Faces that were no wider than a line.
    lost: usize,
}
impl Made {
    fn new() -> Made {
        Made { p: vec![], f: vec![], known: HashMap::new(), lost: 0 }
    }
    /// STL repeats every corner in each triangle: equal places are one point.
    fn point(&mut self, q: [f64; 3]) -> u32 {
        let q = q.map(|x| x + 0.0);
        let p = &mut self.p;
        *self.known.entry(q.map(f64::to_bits)).or_insert_with(|| { p.push(q.to_vec()); p.len() as u32 - 1 })
    }
    fn face(&mut self, mut f: Vec<u32>) {
        f.dedup();
        if f.len() > 1 && f.first() == f.last() { f.pop(); }
        // A triangle that has shrunk to a line is left out by every program
        if f.len() > 2 { self.f.push(f) } else { self.lost += 1 }
    }
}
fn three<'t>(w: &mut impl Iterator<Item = &'t str>) -> Option<[f64; 3]> {
    let mut one = || w.next()?.parse::<f64>().ok().filter(|x| x.is_finite());
    Some([one()?, one()?, one()?])
}
/// A triangle has three corners, and a file that stops in the middle of one has lost the rest: then there is no mesh.
fn stl_text(t: &str) -> Option<Made> {
    let (mut m, mut now, mut open) = (Made::new(), vec![], false);
    let mut w = t.split_whitespace();
    while let Some(x) = w.next() {
        if x.eq_ignore_ascii_case("vertex") { let q = three(&mut w)?; now.push(m.point(q)) }
        if x.eq_ignore_ascii_case("facet") { if open { return None } open = true }
        if x.eq_ignore_ascii_case("endloop") { if now.len() != 3 || !open { return None } m.face(std::mem::take(&mut now)) }
        if x.eq_ignore_ascii_case("endfacet") { if !open || !now.is_empty() { return None } open = false }
    }
    (!open && now.is_empty()).then_some(m)
}
fn stl_bytes(b: &[u8]) -> Option<Made> {
    let n = u32::from_le_bytes(b.get(80..84)?.try_into().ok()?) as usize;
    if n > MOST || b.len() < n.checked_mul(50)?.checked_add(84)? { return None }
    let mut m = Made::new();
    for t in b[84..].chunks_exact(50).take(n) {
        let x = |k: usize| f32::from_le_bytes([t[k], t[k + 1], t[k + 2], t[k + 3]]) as f64;
        let c: Vec<u32> = (0..3).map(|j| m.point([x(12 + 12 * j), x(16 + 12 * j), x(20 + 12 * j)])).collect();
        m.face(c);
    }
    m.p.iter().flatten().all(|x| x.is_finite()).then_some(m)
}
fn obj(t: &str) -> Option<Made> {
    let mut m = Made::new();
    for l in t.lines() {
        let mut w = l.split('#').next()?.split_whitespace();
        match w.next() {
            Some("v") => m.p.push(three(&mut w)?.to_vec()),
            Some("f") => {
                let n = m.p.len() as i64;
                let f = w.map(|x| { let k = x.split('/').next()?.parse::<i64>().ok()?; let k = if k < 0 { n + k } else { k - 1 }; (0..n).contains(&k).then_some(k as u32) }).collect::<Option<Vec<_>>>()?;
                m.face(f);
            }
            _ => {}
        }
    }
    Some(m)
}
fn off(t: &str) -> Option<Made> {
    let clean: Vec<&str> = t.lines().map(|l| l.split('#').next().unwrap_or("").trim()).filter(|l| !l.is_empty()).collect();
    let mut l = clean.into_iter();
    let head = l.next()?;
    let rest = head.strip_prefix("COFF").or_else(|| head.strip_prefix("OFF"))?.trim();
    let n: Vec<usize> = (if rest.is_empty() { l.next()? } else { rest }).split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let (points, faces) = (*n.first()?, *n.get(1)?);
    if points > 3 * MOST || faces > MOST { return None }
    let mut m = Made::new();
    for _ in 0..points { m.p.push(three(&mut l.next()?.split_whitespace())?.to_vec()) }
    for _ in 0..faces {
        let mut w = l.next()?.split_whitespace();
        let k = w.next()?.parse::<usize>().ok()?;
        let f = w.take(k).map(|x| x.parse::<u32>().ok().filter(|j| (*j as usize) < points)).collect::<Option<Vec<_>>>()?;
        if f.len() != k { return None }
        m.face(f);
    }
    Some(m)
}
/// Which form it is shows in its beginning; the name of the file is only believed where that says nothing.
fn read(b: &[u8]) -> Option<Made> {
    let text = std::str::from_utf8(b).ok();
    let start = b.iter().position(|c| !c.is_ascii_whitespace()).unwrap_or(0);
    let head = &b[start..b.len().min(start + 400)];
    if head.starts_with(b"OFF") || head.starts_with(b"COFF") { return off(text?) }
    // Some programs begin their binary files with "solid" too, but these are not text or have no "facet"
    if head.starts_with(b"solid") && text.is_some_and(|t| t.contains("facet") || t.contains("endsolid")) { return stl_text(text?) }
    if let Some(m) = stl_bytes(b) { return Some(m) }
    let t = text?;
    t.lines().any(|l| l.starts_with("v ")).then(|| obj(t))?
}
fn made(cx: &mut Cx, b: &[u8]) -> R<Expr> {
    cx.spend(40 * b.len() as u64)?;
    let _room = cx.room(6 * b.len() as u64)?;
    match read(b) {
        Some(m) if m.f.len() > MOST => cx.refuse(No::Unsupported, say!("This mesh has more than {most} faces, which is too many for here", most = MOST)),
        Some(m) if !m.f.is_empty() => { if m.lost > 0 { cx.note(say!("{lost} faces of the file have no width and were left out", lost = m.lost)) } cx.rests_on(Basis::Machine); Ok(Mesh { p: m.p, f: m.f }.expr()) }
        _ => cx.refuse(No::Input, "This is no mesh that can be read here, or the file breaks off or is damaged. STL, as text or in bytes, OBJ and OFF can"),
    }
}
pub fn from_text(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("").to_string();
    made(cx, t.as_bytes()).and_then(done)
}
pub fn from_file(cx: &mut Cx, a: &[Expr]) -> R {
    let b = cx.read(a[0].as_str().unwrap_or(""))?;
    made(cx, &b).and_then(done)
}
/// A whole file that somebody has pasted.
pub fn pasted(t: &str) -> Option<Expr> {
    let s = t.trim_start();
    let face = || s.starts_with("v ") && s.contains("\nf ");
    let ascii = || s.starts_with("solid") && s.contains("facet normal");
    let geom = || (s.starts_with("OFF\n") || s.starts_with("OFF\r")) && s.lines().nth(1).is_some_and(|l| l.split_whitespace().count() == 3);
    (ascii() || geom() || face()).then(|| call("MeshFacts", vec![call("MeshFromText", vec![Expr::str(s)])]))
}
const FORMS: &[&str] = &["STL", "OBJ", "OFF"];
pub fn is_form(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| FORMS.contains(&t))
}
pub fn read_form(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches('.').to_uppercase();
    FORMS.contains(&t.as_str()).then(|| Expr::str(t))
}
fn write(m: &Mesh, form: &str) -> String {
    use std::fmt::Write;
    let mut t = String::new();
    let row = |p: [f64; 3]| format!("{} {} {}", p[0], p[1], p[2]);
    match form {
        "STL" => {
            t.push_str("solid quod\n");
            for f in m.thirds() {
                let [a, b, c] = f.map(|k| m.at(k));
                let n = cross(std::array::from_fn(|k| b[k] - a[k]), std::array::from_fn(|k| c[k] - a[k]));
                let l = n.iter().map(|x| x * x).sum::<f64>().sqrt();
                let _ = write!(t, "facet normal {}\n outer loop\n  vertex {}\n  vertex {}\n  vertex {}\n endloop\nendfacet\n", row(if l > 0.0 { n.map(|x| x / l) } else { [0.0; 3] }), row(a), row(b), row(c));
            }
            t.push_str("endsolid quod\n");
        }
        "OBJ" => {
            for k in 0..m.p.len() { let _ = writeln!(t, "v {}", row(m.at(k as u32))); }
            for f in &m.f { let _ = writeln!(t, "f {}", f.iter().map(|k| (k + 1).to_string()).collect::<Vec<_>>().join(" ")); }
        }
        _ => {
            let _ = write!(t, "OFF\n{} {} 0\n", m.p.len(), m.f.len());
            for k in 0..m.p.len() { let _ = writeln!(t, "{}", row(m.at(k as u32))); }
            for f in &m.f { let _ = writeln!(t, "{} {}", f.len(), f.iter().map(u32::to_string).collect::<Vec<_>>().join(" ")); }
        }
    }
    t
}
fn printed(cx: &mut Cx, e: &Expr, form: &str) -> R<String> {
    let Some(m) = crate::region::solid(cx, e)? else { return cx.refuse(No::Input, "Only a mesh or a tetrahedron can be written into such a file. PolyhedronMesh makes one of a solid with a name") };
    cx.spend(3000 * m.f.len() as u64)?;
    let _room = cx.room(400 * m.f.len() as u64)?;
    Ok(write(&m, form))
}
pub fn to_text(cx: &mut Cx, a: &[Expr]) -> R {
    done(s(printed(cx, &a[0], a[1].as_str().unwrap_or("STL"))?))
}
pub fn to_file(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[1].as_str().unwrap_or("").to_string();
    let Some(form) = FORMS.iter().find(|f| name.to_uppercase().ends_with(&format!(".{f}"))) else { return cx.refuse(No::Input, "The name of the file has to end in .stl, .obj or .off, which says how it is written") };
    let t = printed(cx, &a[0], form)?;
    if a[2].is_sym("True") { cx.replace(&name, t.as_bytes())? } else { cx.write(&name, t.as_bytes())? }
    done(s(name))
}
/// Faces with one colour each; edges only where they can be told apart.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let m = mesh(cx, &a[0])?;
    if m.f.len() > 20_000 { return cx.refuse(No::Unsupported, "A mesh of up to 20,000 faces can be drawn here") }
    cx.spend(500 * m.f.len() as u64)?;
    if m.wide() == 2 { return crate::pic::flat_mesh(cx, &m) }
    done(show(&m, &|_| 0, "a mesh"))
}
/// Every face as a polygon in space, in the colour that `paint` says. The name stands above and is read out.
pub fn show(m: &Mesh, paint: &dyn Fn(&[u32]) -> usize, name: &str) -> Expr {
    const INK: [[i64; 3]; 5] = [[76, 120, 190], [225, 145, 60], [90, 165, 110], [195, 90, 90], [140, 110, 185]];
    let pt = |k: u32| list(m.at(k).iter().map(|x| Expr::real(*x)).collect());
    let mut v = vec![];
    for c in 0..INK.len() {
        let f: Vec<&Vec<u32>> = m.f.iter().filter(|f| paint(f) % INK.len() == c).collect();
        if f.is_empty() { continue }
        v.push(call("RGBColor", INK[c].iter().map(|x| Expr::frac(*x, 255)).collect()));
        v.extend(f.iter().map(|f| call("Polygon", vec![list(f.iter().map(|k| pt(*k)).collect())])));
    }
    if m.f.len() <= 400 {
        v.push(call("GrayLevel", vec![Expr::frac(1, 5)]));
        let mut e: Vec<(u32, u32)> = m.edges().into_keys().collect();
        e.sort();
        v.extend(e.iter().map(|(a, b)| call("Line", vec![list(vec![pt(*a), pt(*b)])])));
    }
    titled(list(v), name)
}
pub fn titled(v: Expr, name: &str) -> Expr {
    call("Graphics3D", vec![v, call("Rule", vec![Expr::sym("PlotLabel"), s(name)])])
}
