//! Triangles with six points each, whose sides may be curved, and the sparse equations on them: heat that spreads or a
//! surface under pressure, and sheets that are pulled in their plane. A figure is worked out on three meshes, each with half
//! the length of the last, so that everybody sees how far it is from settled.
use std::collections::HashMap;

pub type P = [f64; 2];
/// More unknowns than this take too long in a browser.
pub const MOST: usize = 60_000;
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub p: Vec<P>,
    /// Three corners against the clock, then the middles of the sides 01, 12 and 20
    pub t: Vec<[u32; 6]>,
    /// Pieces of the border with the shape on their left: beginning, middle, end, and the side they belong to
    pub rim: Vec<([u32; 3], usize)>,
}

// ---------- making them ----------

pub fn area(p: &[P]) -> f64 {
    (0..p.len()).map(|k| { let (a, b) = (p[k], p[(k + 1) % p.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() / 2.0
}
pub fn inside(c: &[P], p: P) -> bool {
    let mut odd = false;
    for k in 0..c.len() { let (a, b) = (c[k], c[(k + 1) % c.len()]); if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) { odd = !odd } }
    odd
}
/// How far a point is from a side, and which part of the side lies before the nearest place.
pub fn far(a: P, b: P, p: P) -> (f64, f64) {
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let t = ((u[0] * v[0] + u[1] * v[1]) / (u[0] * u[0] + u[1] * u[1])).clamp(0.0, 1.0);
    ((v[0] - t * u[0]).hypot(v[1] - t * u[1]), t)
}
pub fn to_rim(c: &[P], p: P) -> f64 {
    (0..c.len()).map(|k| far(c[k], c[(k + 1) % c.len()], p).0).fold(f64::MAX, f64::min)
}
/// Whether the round of corners meets itself anywhere but at its corners.
pub fn tangled(c: &[P]) -> bool {
    let n = c.len();
    let turn = |a: P, b: P, p: P| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let size = c.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs())).max(1e-300);
    (0..n).any(|i| (i + 1..n).any(|j| {
        let (a, b, p, q) = (c[i], c[(i + 1) % n], c[j], c[(j + 1) % n]);
        if a == p { return true }
        let beside = j == i + 1 || i == 0 && j == n - 1;
        let near = |a, b, p| far(a, b, p).0 < 1e-9 * size;
        if beside { return if j == i + 1 { near(a, b, q) || near(p, q, a) } else { near(a, b, p) || near(p, q, b) } }
        turn(a, b, p) * turn(a, b, q) < 0.0 && turn(p, q, a) * turn(p, q, b) < 0.0 || near(a, b, p) || near(a, b, q) || near(p, q, a) || near(p, q, b)
    }))
}
/// Triangles between points, none of which has another point in its circle (Bowyer and Watson).
fn between(p: &[P]) -> Vec<[u32; 3]> {
    let n = p.len();
    let mid = p.iter().fold([0.0; 2], |s, q| [s[0] + q[0] / n as f64, s[1] + q[1] / n as f64]);
    let r = p.iter().map(|q| (q[0] - mid[0]).hypot(q[1] - mid[1])).fold(0.0, f64::max) * 200.0;
    let mut p = p.to_vec();
    p.extend([[mid[0] - r, mid[1] - r * 0.6], [mid[0] + r, mid[1] - r * 0.6], [mid[0], mid[1] + r]]);
    let circle = |t: [u32; 3]| {
        let [a, b, c] = t.map(|k| p[k as usize]);
        let (b, c) = ([b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]]);
        let d = 2.0 * (b[0] * c[1] - b[1] * c[0]);
        let (u, v) = (b[0] * b[0] + b[1] * b[1], c[0] * c[0] + c[1] * c[1]);
        let m = [(c[1] * u - b[1] * v) / d, (b[0] * v - c[0] * u) / d];
        ([a[0] + m[0], a[1] + m[1]], m[0] * m[0] + m[1] * m[1])
    };
    let first = [n as u32, n as u32 + 1, n as u32 + 2];
    let mut t = vec![(first, circle(first))];
    for (k, q) in p.iter().enumerate().take(n) {
        let mut open: HashMap<(u32, u32), ()> = HashMap::new();
        t.retain(|(c, (m, r))| {
            let hit = (q[0] - m[0]).powi(2) + (q[1] - m[1]).powi(2) < r * (1.0 - 1e-12);
            if hit { for e in [(c[0], c[1]), (c[1], c[2]), (c[2], c[0])] { if open.remove(&(e.1, e.0)).is_none() { open.insert(e, ()); } } }
            !hit
        });
        let mut edges: Vec<(u32, u32)> = open.into_keys().collect();
        edges.sort_unstable();
        for (a, b) in edges { let c = [a, b, k as u32]; t.push((c, circle(c))) }
    }
    t.into_iter().map(|t| t.0).filter(|t| t.iter().all(|k| (*k as usize) < n)).collect()
}
/// A shape by its corners as triangles of about the size `h`. `keep` is a place that has to be one of their corners.
fn shape(c: &[P], h: f64, keep: Option<P>) -> Option<(Vec<P>, Vec<[u32; 3]>, Vec<([u32; 2], usize)>)> {
    let (mut p, mut rim) = (vec![], vec![]);
    for (s, a) in c.iter().enumerate() {
        let b = c[(s + 1) % c.len()];
        let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / h).ceil().max(1.0) as usize;
        for k in 0..n { let t = k as f64 / n as f64; rim.push(([p.len() as u32, p.len() as u32 + 1], s)); p.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]) }
    }
    let last = p.len() as u32;
    if let Some(e) = rim.last_mut() { e.0[1] = 0 }
    let keep = keep.filter(|q| inside(c, *q) && to_rim(c, *q) > 0.45 * h);
    p.extend(keep);
    let end = |k: usize, f: fn(f64, f64) -> f64| c.iter().map(|p| p[k]).reduce(f).unwrap_or(0.0);
    let (lo, hi) = ([end(0, f64::min), end(1, f64::min)], [end(0, f64::max), end(1, f64::max)]);
    let row = h * 0.866;
    for j in 0..((hi[1] - lo[1]) / row) as usize + 1 {
        for i in 0..((hi[0] - lo[0]) / h) as usize + 2 {
            // Pushed a little out of the row, so that no four points lie on one circle
            let odd = |k: usize| ((i * 7 + j * 13 + k * 5) % 11) as f64 * 1e-3 * h;
            let q = [lo[0] + h * (i as f64 + if j % 2 == 0 { 0.25 } else { 0.75 }) + odd(0), lo[1] + row * (j as f64 + 0.5) + odd(1)];
            if inside(c, q) && to_rim(c, q) > 0.55 * h && keep.is_none_or(|k| (k[0] - q[0]).hypot(k[1] - q[1]) > 0.6 * h) { p.push(q) }
        }
        if p.len() > 4000 { return None }
    }
    let t: Vec<[u32; 3]> = between(&p).into_iter().filter(|t| { let q = t.map(|k| p[k as usize]); area(&q) > 1e-7 * h * h && inside(c, [(q[0][0] + q[1][0] + q[2][0]) / 3.0, (q[0][1] + q[1][1] + q[2][1]) / 3.0]) }).collect();
    // All of the shape and nothing else, with every piece of the border as the side of a triangle
    let all: f64 = t.iter().map(|t| area(&t.map(|k| p[k as usize]))).sum();
    let sides: std::collections::HashSet<(u32, u32)> = t.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).collect();
    ((all - area(c)).abs() < 1e-7 * area(c) && rim.iter().all(|e| sides.contains(&(e.0[0], e.0[1]))) && last > 2).then_some((p, t, rim))
}
/// Three meshes of a shape, each with four triangles for one of the last.
pub fn three(c: &[P], keep: Option<P>, fine: f64) -> Option<Vec<Mesh>> {
    let end = |k: usize| c.iter().map(|p| p[k]).fold(f64::MIN, f64::max) - c.iter().map(|p| p[k]).fold(f64::MAX, f64::min);
    let mut h = (end(0).max(end(1)) / fine).min((area(c) / 30.0).sqrt());
    let (mut p, mut t, mut rim) = (0..6).find_map(|_| { let m = shape(c, h, keep); h *= 0.7; m })?;
    let mut out = vec![];
    for k in 0..3 {
        if k > 0 {
            let mut half: HashMap<(u32, u32), u32> = HashMap::new();
            let mut mid = |a: u32, b: u32| *half.entry((a.min(b), a.max(b))).or_insert_with(|| { let (u, v) = (p[a as usize], p[b as usize]); p.push([(u[0] + v[0]) / 2.0, (u[1] + v[1]) / 2.0]); p.len() as u32 - 1 });
            t = t.iter().flat_map(|q| { let [a, b, c] = *q; let (d, e, f) = (mid(a, b), mid(b, c), mid(c, a)); [[a, d, f], [d, b, e], [f, e, c], [d, e, f]] }).collect();
            rim = rim.iter().flat_map(|(e, s)| { let m = mid(e[0], e[1]); [([e[0], m], *s), ([m, e[1]], *s)] }).collect();
        }
        let mut m = Mesh { p: p.clone(), t: vec![], rim: vec![] };
        let mut half: HashMap<(u32, u32), u32> = HashMap::new();
        let mut mid = |a: u32, b: u32| *half.entry((a.min(b), a.max(b))).or_insert_with(|| { let (u, v) = (m.p[a as usize], m.p[b as usize]); m.p.push([(u[0] + v[0]) / 2.0, (u[1] + v[1]) / 2.0]); m.p.len() as u32 - 1 });
        m.t = t.iter().map(|q| [q[0], q[1], q[2], mid(q[0], q[1]), mid(q[1], q[2]), mid(q[2], q[0])]).collect();
        m.rim = rim.iter().map(|(e, s)| ([e[0], mid(e[0], e[1]), e[1]], *s)).collect();
        if m.p.len() > MOST { return None }
        out.push(m);
    }
    Some(out)
}
/// A shape with four sides, some of them curved, as the picture of a square: `f(s, t)`. Its sides are t = 0, s = 1, t = 1, s = 0.
pub fn mapped(ns: usize, nt: usize, f: &dyn Fn(f64, f64) -> P) -> Mesh {
    let w = 2 * ns + 1;
    let at = |i: usize, j: usize| (j * w + i) as u32;
    let p = (0..=2 * nt).flat_map(|j| (0..=2 * ns).map(move |i| (i, j))).map(|(i, j)| f(i as f64 / (2 * ns) as f64, j as f64 / (2 * nt) as f64)).collect();
    let mut m = Mesh { p, t: vec![], rim: vec![] };
    for j in 0..nt { for i in 0..ns {
        let (x, y) = (2 * i, 2 * j);
        let (a, b, c, d, e) = (at(x, y), at(x + 2, y), at(x + 2, y + 2), at(x, y + 2), at(x + 1, y + 1));
        let (s, r, u, l) = (at(x + 1, y), at(x + 2, y + 1), at(x + 1, y + 2), at(x, y + 1));
        if (i + j) % 2 == 0 { m.t.push([a, b, c, s, r, e]); m.t.push([a, c, d, e, u, l]) } else { m.t.push([a, b, d, s, e, l]); m.t.push([b, c, d, r, u, e]) }
    } }
    for i in 0..ns { m.rim.push(([at(2 * i, 0), at(2 * i + 1, 0), at(2 * i + 2, 0)], 0)); m.rim.push(([at(2 * i + 2, 2 * nt), at(2 * i + 1, 2 * nt), at(2 * i, 2 * nt)], 2)) }
    for j in 0..nt { m.rim.push(([at(2 * ns, 2 * j), at(2 * ns, 2 * j + 1), at(2 * ns, 2 * j + 2)], 1)); m.rim.push(([at(0, 2 * j + 2), at(0, 2 * j + 1), at(0, 2 * j)], 3)) }
    m
}
/// The same mesh where the picture of the square lies face down.
pub fn turned(mut m: Mesh) -> Mesh {
    for t in &mut m.t { *t = [t[0], t[2], t[1], t[5], t[4], t[3]] }
    for (e, _) in &mut m.rim { e.swap(0, 2) }
    m
}

// ---------- equations on them ----------

/// Six places in a triangle with their weights, right for polynomials up to degree 4 (Dunavant).
const GAUSS: [([f64; 2], f64); 6] = {
    const A: f64 = 0.445948490915965;
    const B: f64 = 0.091576213509771;
    const U: f64 = 0.223381589678011 / 2.0;
    const V: f64 = 0.109951743655322 / 2.0;
    [([A, A], U), ([1.0 - 2.0 * A, A], U), ([A, 1.0 - 2.0 * A], U), ([B, B], V), ([1.0 - 2.0 * B, B], V), ([B, 1.0 - 2.0 * B], V)]
};
fn shapes(x: f64, y: f64) -> [f64; 6] {
    let z = 1.0 - x - y;
    [z * (2.0 * z - 1.0), x * (2.0 * x - 1.0), y * (2.0 * y - 1.0), 4.0 * z * x, 4.0 * x * y, 4.0 * y * z]
}
fn slopes(x: f64, y: f64) -> [P; 6] {
    let z = 1.0 - x - y;
    [[1.0 - 4.0 * z, 1.0 - 4.0 * z], [4.0 * x - 1.0, 0.0], [0.0, 4.0 * y - 1.0], [4.0 * (z - x), -4.0 * x], [4.0 * y, 4.0 * x], [-4.0 * y, 4.0 * (z - y)]]
}
impl Mesh {
    /// The slopes of the six shapes in the plane, and how much larger the triangle is there than the plain one.
    fn bend(&self, t: &[u32; 6], x: f64, y: f64) -> ([P; 6], f64) {
        let s = slopes(x, y);
        let mut j = [[0.0; 2]; 2];
        for (k, d) in t.iter().zip(&s) { let p = self.p[*k as usize]; for a in 0..2 { for b in 0..2 { j[a][b] += p[a] * d[b] } } }
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        (s.map(|d| [(d[0] * j[1][1] - d[1] * j[1][0]) / det, (d[1] * j[0][0] - d[0] * j[0][1]) / det]), det)
    }
    /// Which triangle a point is in, and where.
    pub fn find(&self, p: P) -> Option<(usize, P)> {
        let mut best = (0, [0.0; 2], -1e-9);
        for (k, t) in self.t.iter().enumerate() {
            let [a, b, c] = [0, 1, 2].map(|k| self.p[t[k] as usize]);
            let (u, v, w) = ([b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
            let d = u[0] * v[1] - u[1] * v[0];
            let (x, y) = ((w[0] * v[1] - w[1] * v[0]) / d, (u[0] * w[1] - u[1] * w[0]) / d);
            let least = x.min(y).min(1.0 - x - y);
            if least > best.2 || least >= 0.0 { best = (k + 1, [x, y], least); if least >= 0.0 { break } }
        }
        (best.0 > 0).then(|| (best.0 - 1, best.1))
    }
    pub fn at(&self, v: &[f64], p: P) -> Option<f64> {
        let (k, [x, y]) = self.find(p)?;
        Some(shapes(x, y).iter().zip(&self.t[k]).map(|(s, n)| s * v[*n as usize]).sum())
    }
    /// The middle of what the triangles around each point say about the slope there.
    pub fn slope(&self, v: &[f64]) -> Vec<P> {
        let mut g = vec![[0.0; 2]; self.p.len()];
        let mut n = vec![0.0; self.p.len()];
        for t in &self.t {
            for (k, [x, y]) in [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.5, 0.0], [0.5, 0.5], [0.0, 0.5]].into_iter().enumerate() {
                let (s, _) = self.bend(t, x, y);
                let at = t[k] as usize;
                n[at] += 1.0;
                for (d, i) in s.iter().zip(t) { for a in 0..2 { g[at][a] += d[a] * v[*i as usize] } }
            }
        }
        for (g, n) in g.iter_mut().zip(n) { *g = g.map(|x| x / n) }
        g
    }
    /// The sum of the squared slope over the whole shape.
    pub fn steepness(&self, v: &[f64]) -> f64 {
        self.t.iter().map(|t| GAUSS.iter().map(|([x, y], w)| { let (s, det) = self.bend(t, *x, *y); let g = s.iter().zip(t).fold([0.0; 2], |g, (d, n)| [g[0] + d[0] * v[*n as usize], g[1] + d[1] * v[*n as usize]]); w * det * (g[0] * g[0] + g[1] * g[1]) }).sum::<f64>()).sum()
    }
    pub fn whole(&self, v: &[f64]) -> f64 {
        self.t.iter().map(|t| GAUSS.iter().map(|([x, y], w)| w * self.bend(t, *x, *y).1 * shapes(*x, *y).iter().zip(t).map(|(s, n)| s * v[*n as usize]).sum::<f64>()).sum::<f64>()).sum()
    }
    /// -(u_xx + u_yy) = f with fixed values at some points; the border is tight for heat wherever nothing is fixed.
    pub fn spread(&self, f: f64, fixed: &[Option<f64>]) -> Option<Vec<f64>> {
        let mut k = Sparse::new(self.p.len());
        let mut r = vec![0.0; self.p.len()];
        for t in &self.t {
            for ([x, y], w) in GAUSS {
                let (s, det) = self.bend(t, x, y);
                let n = shapes(x, y);
                for a in 0..6 { r[t[a] as usize] += f * w * det * n[a]; for b in 0..6 { k.add(t[a], t[b], w * det * (s[a][0] * s[b][0] + s[a][1] * s[b][1])) } }
            }
        }
        k.solve(&r, fixed)
    }
    /// A sheet in its plane, `nu` for the narrowing across; the numbers are movements times Young's modulus. `pull` gives the
    /// force for each length and thickness on a side from its outward direction.
    pub fn sheet(&self, nu: f64, pull: &dyn Fn(usize, P) -> P, fixed: &[Option<f64>]) -> Option<[Vec<f64>; 2]> {
        let mut k = Sparse::new(2 * self.p.len());
        let mut r = vec![0.0; 2 * self.p.len()];
        let (c, g) = (1.0 / (1.0 - nu * nu), 0.5 / (1.0 + nu));
        for t in &self.t {
            for ([x, y], w) in GAUSS {
                let (s, det) = self.bend(t, x, y);
                for a in 0..6 { for b in 0..6 {
                    let (i, j, w) = (2 * t[a], 2 * t[b], w * det);
                    k.add(i, j, w * (c * s[a][0] * s[b][0] + g * s[a][1] * s[b][1]));
                    k.add(i + 1, j + 1, w * (c * s[a][1] * s[b][1] + g * s[a][0] * s[b][0]));
                    k.add(i, j + 1, w * (c * nu * s[a][0] * s[b][1] + g * s[a][1] * s[b][0]));
                    k.add(i + 1, j, w * (c * nu * s[a][1] * s[b][0] + g * s[a][0] * s[b][1]));
                } }
            }
        }
        for (e, side) in &self.rim {
            let [a, m, b] = e.map(|k| self.p[k as usize]);
            for (x, w) in [(-(0.6f64.sqrt()), 5.0 / 9.0), (0.0, 8.0 / 9.0), (0.6f64.sqrt(), 5.0 / 9.0)] {
                let n = [x * (x - 1.0) / 2.0, 1.0 - x * x, x * (x + 1.0) / 2.0];
                let d = [x - 0.5, -2.0 * x, x + 0.5];
                let t = [0, 1].map(|i| d[0] * a[i] + d[1] * m[i] + d[2] * b[i]);
                let l = t[0].hypot(t[1]);
                let q = pull(*side, [t[1] / l, -t[0] / l]);
                for (k, n) in e.iter().zip(n) { for i in 0..2 { r[2 * *k as usize + i] += w * l * n * q[i] } }
            }
        }
        let u = k.solve(&r, fixed)?;
        Some([u.iter().step_by(2).copied().collect(), u.iter().skip(1).step_by(2).copied().collect()])
    }
    /// Stress along x, along y, and shear stress at every point, from the movements of `sheet`.
    pub fn stress(&self, nu: f64, u: &[Vec<f64>; 2]) -> Vec<[f64; 3]> {
        let (gx, gy) = (self.slope(&u[0]), self.slope(&u[1]));
        let c = 1.0 / (1.0 - nu * nu);
        gx.iter().zip(&gy).map(|(a, b)| [c * (a[0] + nu * b[1]), c * (b[1] + nu * a[0]), 0.5 / (1.0 + nu) * (a[1] + b[0])]).collect()
    }
}
/// A symmetric matrix that is mostly empty, row by row.
struct Sparse { rows: Vec<Vec<(u32, f64)>> }
impl Sparse {
    fn new(n: usize) -> Sparse {
        Sparse { rows: vec![Vec::with_capacity(24); n] }
    }
    fn add(&mut self, i: u32, j: u32, x: f64) {
        let r = &mut self.rows[i as usize];
        match r.iter_mut().find(|e| e.0 == j) { Some(e) => e.1 += x, None => r.push((j, x)) }
    }
    /// Conjugate gradients, made ready by one sweep of Gauss and Seidel down and one up.
    fn solve(mut self, r: &[f64], fixed: &[Option<f64>]) -> Option<Vec<f64>> {
        let n = r.len();
        let mut b = r.to_vec();
        for (i, row) in self.rows.iter_mut().enumerate() {
            if let Some(v) = fixed[i] { *row = vec![(i as u32, 1.0)]; b[i] = v; continue }
            row.retain(|(j, x)| match fixed[*j as usize] { Some(v) => { b[i] -= x * v; false } None => true });
            row.sort_unstable_by_key(|e| e.0);
        }
        let d: Vec<f64> = self.rows.iter().enumerate().map(|(i, r)| r.iter().find(|e| e.0 as usize == i).map_or(0.0, |e| e.1)).collect();
        if d.iter().any(|d| *d <= 0.0) { return None }
        let ready = |r: &[f64]| {
            let mut z = vec![0.0; n];
            for i in 0..n { let mut s = r[i]; for (j, x) in &self.rows[i] { if (*j as usize) < i { s -= x * z[*j as usize] } else { break } } z[i] = s / d[i] }
            for i in (0..n).rev() { let mut s = 0.0; for (j, x) in self.rows[i].iter().rev() { if *j as usize > i { s += x * z[*j as usize] } else { break } } z[i] -= s / d[i] }
            z
        };
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let mut x = vec![0.0; n];
        let mut r = b;
        let mut z = ready(&r);
        let mut p = z.clone();
        let mut rz = dot(&r, &z);
        let end = rz * 1e-20;
        for _ in 0..4000 {
            if rz <= end { return Some(x) }
            let q: Vec<f64> = self.rows.iter().map(|r| r.iter().map(|(j, x)| x * p[*j as usize]).sum()).collect();
            let a = rz / dot(&p, &q);
            for i in 0..n { x[i] += a * p[i]; r[i] -= a * q[i] }
            z = ready(&r);
            let next = dot(&r, &z);
            let b = next / rz;
            rz = next;
            for i in 0..n { p[i] = z[i] + b * p[i] }
        }
        None
    }
}

// ---------- how far to trust it ----------

/// What three meshes say together: the value, how far it may be off, and how fast the meshes settle (0 if nobody can tell).
pub struct Settled { pub value: f64, pub off: f64, pub order: f64 }
/// By Richardson. It is an estimate and no bound.
pub fn settled(v: [f64; 3], size: f64) -> Settled {
    let (d, e) = (v[1] - v[0], v[2] - v[1]);
    if e.abs() < 1e-9 * size { return Settled { value: v[2], off: 1e-8 * size, order: 0.0 } }
    let q = d / e;
    let order = if q > 0.0 { q.log2() } else { 0.0 };
    if !(0.4..7.0).contains(&order) { return Settled { value: v[2], off: 2.0 * d.abs().max(e.abs()), order: 0.0 } }
    let more = e / (q - 1.0);
    Settled { value: v[2] + more, off: more.abs().max(0.1 * e.abs()), order }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The middle of a square under -(u_xx + u_yy) = 1: 0.0736713532... (the series of separation, summed with mpmath).
    #[test]
    fn square_under_pressure() {
        let c = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let v: Vec<f64> = three(&c, Some([0.5, 0.5]), 8.0).expect("meshes").iter().map(|m| {
            let mut f = vec![None; m.p.len()];
            for (e, _) in &m.rim { for k in e { f[*k as usize] = Some(0.0) } }
            m.at(&m.spread(1.0, &f).expect("solved"), [0.5, 0.5]).expect("inside")
        }).collect();
        let s = settled([v[0], v[1], v[2]], 0.07);
        assert!((v[2] - 0.0736713532814975).abs() < 1e-6 && (s.value - 0.0736713532814975).abs() < 2.0 * s.off.max(1e-8), "{v:?} {}", s.order);
    }
    /// The elliptic membrane LE1 of NAFEMS: 92.7 MPa at the inner end of the long axis. Geometry, load and figure as in the
    /// application library of COMSOL 6.4, "Stress Analysis of an Elliptic Membrane".
    #[test]
    fn elliptic_membrane() {
        let v: Vec<f64> = [6, 12, 24].iter().map(|n| {
            let m = mapped(*n, n * 2 / 3, &|s, t| { let a = s * std::f64::consts::FRAC_PI_2; [(2.0 + 1.25 * t) * a.cos(), (1.0 + 1.75 * t) * a.sin()] });
            let mut f = vec![None; 2 * m.p.len()];
            for (e, s) in &m.rim { for k in e { if *s == 1 { f[2 * *k as usize] = Some(0.0) } if *s == 3 { f[2 * *k as usize + 1] = Some(0.0) } } }
            // With s against the clock and t outwards the triangles would lie the wrong way round, so the picture is turned
            let m = turned(m);
            let u = m.sheet(0.3, &|s, n| if s == 2 { n.map(|x| 10.0 * x) } else { [0.0; 2] }, &f).expect("solved");
            m.stress(0.3, &u)[0][1]
        }).collect();
        let s = settled([v[0], v[1], v[2]], 90.0);
        assert!((s.value - 92.7).abs() < 1.0 && (s.value - 92.7).abs() < s.off, "{v:?} {}", s.value);
    }
}
