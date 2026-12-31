//! Heights over a plane that are known at some points only: a table of numbers, or points {x, y, z} anywhere. Between them lie
//! triangles, so a contour line is where the triangles have that height, and nothing is made up beside the data.
use crate::color::Rgb;
use crate::data::{limits, span, Chart};
use crate::field::Levels;
use crate::mesh::{unit, Mesh, P3};
use crate::scene::*;
use crate::ticks::{linear, number};

pub(crate) struct Terrain {
    pub pts: Vec<P3>,
    pub tri: Vec<[u32; 3]>,
    /// The points come from rows of heights, so their places are the numbers of the columns and rows.
    pub table: bool,
}
impl Terrain {
    /// Rows of heights, the first in front; `over` is where the columns and rows lie.
    pub fn table(rows: &[Vec<f64>], over: Option<[(f64, f64); 2]>) -> Result<Terrain, String> {
        let (ny, nx) = (rows.len(), rows.iter().map(Vec::len).max().unwrap_or(0));
        limits(nx * ny)?;
        if nx < 2 || ny < 2 || rows.iter().any(|r| r.len() != nx) { return Err("A surface needs at least two rows of the same length, with two numbers or more in each: {{1, 2}, {3, 5}}".into()) }
        let at = |k: usize, n: usize, r: usize| over.map_or(k as f64 + 1.0, |o| o[r].0 + (o[r].1 - o[r].0) * k as f64 / (n - 1) as f64);
        let pts: Vec<P3> = (0..nx * ny).map(|q| [at(q % nx, nx, 0), at(q / nx, ny, 1), rows[q / nx][q % nx]]).collect();
        let mut tri = vec![];
        for j in 0..ny - 1 { for i in 0..nx - 1 {
            let a = j * nx + i;
            let q = [a, a + 1, a + nx + 1, a + nx];
            let ok = |k: usize| pts[k][2].is_finite();
            // The shorter of the two diagonals in height, as a roof would lie
            let v = |k: usize| pts[k][2];
            let (s, t) = if (v(q[0]) - v(q[2])).abs() <= (v(q[1]) - v(q[3])).abs() { ([q[0], q[1], q[2]], [q[0], q[2], q[3]]) } else { ([q[0], q[1], q[3]], [q[1], q[2], q[3]]) };
            for t in [s, t] { if t.iter().all(|k| ok(*k)) { tri.push(t.map(|k| k as u32)) } }
        } }
        if tri.is_empty() { return Err("There are no three numbers beside each other that a surface could join".into()) }
        Ok(Terrain { pts, tri, table: true })
    }
    /// Points anywhere, joined after Delaunay: no point lies inside the circle around another triangle.
    pub fn scattered(mut p: Vec<P3>) -> Result<Terrain, String> {
        p.retain(|q| q.iter().all(|x| x.is_finite()));
        p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        if let Some(w) = p.windows(2).find(|w| w[0][0] == w[1][0] && w[0][1] == w[1][1] && w[0][2] != w[1][2]) { return Err(format!("At ({}, {}) there are two heights, so this is no surface", number(w[0][0], 6), number(w[0][1], 6))) }
        p.dedup();
        if p.len() > 3000 { return Err("At most 3000 loose points can be joined to a surface. A table of heights may have more".into()) }
        if p.len() < 3 { return Err("A surface needs at least three points {x, y, z}".into()) }
        let e = |k: usize| p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q[k]), b.max(q[k])));
        let (x, y) = (e(0), e(1));
        if x.0 == x.1 || y.0 == y.1 { return Err("All of these points lie over one line, so they make no surface".into()) }
        // In the unit square, so that both directions count the same
        let q: Vec<P2> = p.iter().map(|p| [(p[0] - x.0) / (x.1 - x.0), (p[1] - y.0) / (y.1 - y.0)]).collect();
        let tri = delaunay(&q);
        if tri.is_empty() { return Err("All of these points lie over one line, so they make no surface".into()) }
        Ok(Terrain { pts: p, tri, table: false })
    }
    pub fn mesh(&self) -> Mesh {
        let (lo, hi) = self.ends();
        // The box makes the sides equal, so the slopes are those of the box
        let k: P3 = std::array::from_fn(|i| 1.0 / (hi[i] - lo[i]).max(1e-300));
        let mut nor = vec![[0.0; 3]; self.pts.len()];
        for t in &self.tri {
            let [a, b, c] = t.map(|i| self.pts[i as usize]);
            let (u, v): (P3, P3) = (std::array::from_fn(|i| (b[i] - a[i]) * k[i]), std::array::from_fn(|i| (c[i] - a[i]) * k[i]));
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            for i in t { for j in 0..3 { nor[*i as usize][j] += n[j] } }
        }
        let uv = self.pts.iter().map(|p| [((p[0] - lo[0]) * k[0]) as f32, ((p[1] - lo[1]) * k[1]) as f32]).collect();
        Mesh { pos: self.pts.clone(), nor: nor.into_iter().map(unit).collect(), uv, tri: self.tri.clone() }
    }
    pub fn ends(&self) -> (P3, P3) {
        let used = self.tri.iter().flatten().map(|i| self.pts[*i as usize]);
        used.fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(a, b), p| (std::array::from_fn(|k| a[k].min(p[k])), std::array::from_fn(|k| b[k].max(p[k]))))
    }
    /// The line at this height, in pieces that are joined where they meet.
    fn level(&self, c: f64) -> Vec<Vec<P2>> {
        use std::collections::HashMap;
        let above = |i: u32| self.pts[i as usize][2] > c;
        let mut at: HashMap<(u32, u32), Vec<(u32, u32)>> = HashMap::new();
        for t in &self.tri {
            let e: Vec<(u32, u32)> = (0..3).map(|k| (t[k], t[(k + 1) % 3])).filter(|(a, b)| above(*a) != above(*b)).map(|(a, b)| (a.min(b), a.max(b))).collect();
            if let [a, b] = e[..] { at.entry(a).or_default().push(b); at.entry(b).or_default().push(a) }
        }
        let place = |e: &(u32, u32)| -> P2 { let (p, q) = (self.pts[e.0 as usize], self.pts[e.1 as usize]); let t = (c - p[2]) / (q[2] - p[2]); [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t] };
        let mut keys: Vec<_> = at.keys().copied().collect();
        // Open lines begin at their ends
        keys.sort_by_key(|k| (at[k].len() != 1, *k));
        let mut out = vec![];
        for k in keys {
            if at.get(&k).is_none_or(|v| v.is_empty()) { continue }
            let (mut p, mut here) = (vec![place(&k)], k);
            while let Some(n) = at.get_mut(&here).and_then(Vec::pop) {
                if let Some(v) = at.get_mut(&n) { if let Some(i) = v.iter().position(|x| *x == here) { v.swap_remove(i); } }
                p.push(place(&n));
                here = n;
            }
            out.push(p);
        }
        out
    }
    /// The height at each of `nx` by `ny` places, and nothing outside of the triangles.
    fn heights(&self, nx: usize, ny: usize, lo: P2, hi: P2) -> Vec<f32> {
        let mut v = vec![f32::NAN; nx * ny];
        let (w, h) = ((hi[0] - lo[0]) / nx as f64, (hi[1] - lo[1]) / ny as f64);
        for t in &self.tri {
            let [a, b, c] = t.map(|i| self.pts[i as usize]);
            let d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
            if d == 0.0 { continue }
            let r = |k: usize, lo: f64, s: f64, n: usize| { let (p, q) = (a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k])); ((((p - lo) / s - 0.5).floor().max(0.0)) as usize, (((q - lo) / s + 0.5).ceil().max(0.0) as usize).min(n)) };
            let ((i0, i1), (j0, j1)) = (r(0, lo[0], w, nx), r(1, lo[1], h, ny));
            for j in j0..j1 { for i in i0..i1 {
                let (x, y) = (lo[0] + (i as f64 + 0.5) * w, lo[1] + (j as f64 + 0.5) * h);
                let s = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / d;
                let u = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / d;
                if s >= -1e-9 && u >= -1e-9 && s + u <= 1.0 + 1e-9 { v[j * nx + i] = (a[2] + s * (b[2] - a[2]) + u * (c[2] - a[2])) as f32 }
            } }
        }
        v
    }
    /// ListContourPlot with `levels`, or ListDensityPlot. Every line comes with its height.
    #[allow(clippy::type_complexity)]
    pub fn flat(&self, levels: Option<Levels>, tint: Vec<Rgb>, c: &Chart) -> Result<(Scene, Vec<(f64, Vec<Vec<P2>>)>), String> {
        let (a, b) = self.ends();
        let (lo, hi) = (a[2], b[2]);
        let (mut l0, mut h0) = (lo, hi);
        if hi - lo < 1e-12 * (1.0 + hi.abs()) { (l0, h0) = (lo - 0.5, hi + 0.5) }
        let mut steps: Vec<f64> = match levels { None => vec![], Some(Levels::Auto) => linear(l0, h0, 10.0).into_iter().map(|t| t.at).collect(), Some(Levels::Count(n)) => (1..=n).map(|i| l0 + (h0 - l0) * i as f64 / (n + 1) as f64).collect(), Some(Levels::At(v)) => v };
        steps.retain(|l| *l > l0 && *l < h0);
        if steps.len() > 60 { return Err("At most 60 contour levels can be drawn".into()) }
        let lines: Vec<(f64, Vec<Vec<P2>>)> = steps.iter().map(|l| (*l, self.level(*l))).collect();
        let v = self.heights(240, 160, [a[0], a[1]], [b[0], b[1]]);
        let raster = Item::Raster { nx: 240, ny: 160, rect: [a[0], b[0], a[1], b[1]], v, lo: l0, hi: h0, diverging: l0 < 0.0 && h0 > 0.0 && tint.is_empty() && l0.abs().max(h0) < 8.0 * l0.abs().min(h0), levels: steps, tint, cells: false };
        let ink = Style { paint: Paint::Ink, width: 1.0, dash: Dash::Solid, alpha: 0.55 };
        let items = vec![raster, Item::Lines { style: ink, paths: lines.iter().flat_map(|l| l.1.clone()).collect() }];
        let (x, y) = (c.x.unwrap_or((a[0], b[0])), c.y.unwrap_or((a[1], b[1])));
        let s = crate::data::finish(AxisSpec::new(x.0, x.1), AxisSpec::new(y.0, y.1), items, 1, &Chart::default(), "Between the values that are given lie flat triangles; the values themselves are those of the data", vec![]);
        Ok((s, lines))
    }
}
/// Bowyer and Watson: every new point takes away the triangles in whose circle it lies, and is joined to the border of the hole.
/// The points are sorted by their first number, so a triangle whose circle lies wholly to the left is finished.
fn delaunay(p: &[P2]) -> Vec<[u32; 3]> {
    let n = p.len();
    // A hair of disorder, the same every time, so that four points on one circle do not matter
    let jog = |k: usize, s: u64| ((k as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15 ^ s) >> 40) as f64 / 16_777_216.0 * 1e-7;
    let mut q: Vec<P2> = p.iter().enumerate().map(|(k, a)| [a[0] + jog(k, 0), a[1] + jog(k, 0xabcdef)]).collect();
    q.extend([[-60.0, -50.0], [61.0, -50.0], [0.5, 90.0]]);
    let circle = |t: [usize; 3]| -> (P2, f64) {
        let [a, b, c] = t.map(|k| q[k]);
        let (b, c) = ([b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]]);
        let d = 2.0 * (b[0] * c[1] - b[1] * c[0]);
        let (u, v) = (b[0] * b[0] + b[1] * b[1], c[0] * c[0] + c[1] * c[1]);
        let o = [(c[1] * u - b[1] * v) / d, (b[0] * v - c[0] * u) / d];
        ([a[0] + o[0], a[1] + o[1]], o[0] * o[0] + o[1] * o[1])
    };
    let first = [n, n + 1, n + 2];
    let mut open = vec![(first, circle(first))];
    let mut done: Vec<[usize; 3]> = vec![];
    for k in 0..n {
        let c = q[k];
        let mut edges: Vec<(usize, usize)> = vec![];
        let mut rest = Vec::with_capacity(open.len());
        for (t, (o, r)) in open {
            let dx = c[0] - o[0];
            if dx > 0.0 && dx * dx > r + 1e-6 { done.push(t); continue }
            if dx * dx + (c[1] - o[1]).powi(2) < r { edges.extend([(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]) } else { rest.push((t, (o, r))) }
        }
        open = rest;
        for i in 0..edges.len() {
            let (a, b) = edges[i];
            if edges.iter().enumerate().any(|(j, e)| j != i && (*e == (a, b) || *e == (b, a))) { continue }
            let t = [a, b, k];
            let s = circle(t);
            if s.1.is_finite() { open.push((t, s)) }
        }
    }
    done.extend(open.into_iter().map(|o| o.0));
    done.retain(|t| t.iter().all(|k| *k < n));
    done.into_iter().map(|t| { let [a, b, c] = t.map(|k| p[k]); ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]), t) }).filter(|(d, _)| d.abs() > 1e-9).map(|(d, t)| if d > 0.0 { t } else { [t[0], t[2], t[1]] }.map(|k| k as u32)).collect()
}
/// Smooth density of data after Rosenblatt and Parzen with a normal curve at every value: places and heights.
pub(crate) fn kernel(v: &[f64], width: f64, x: (f64, f64), sum: bool) -> Vec<P2> {
    let n = v.len() as f64;
    let tail = |z: f64| 0.5 * (1.0 + erf(z / std::f64::consts::SQRT_2));
    (0..=300).map(|i| {
        let t = x.0 + (x.1 - x.0) * i as f64 / 300.0;
        let s: f64 = v.iter().map(|c| { let z = (t - c) / width; if sum { tail(z) } else if z.abs() > 39.0 { 0.0 } else { (-0.5 * z * z).exp() } }).sum();
        [t, if sum { s / n } else { s / (n * width * (2.0 * std::f64::consts::PI).sqrt()) }]
    }).collect()
}
/// The error function from its series, or from the continued fraction where that is quicker.
fn erf(x: f64) -> f64 {
    let a = x.abs();
    if a > 6.0 { return x.signum() }
    if a < 2.5 {
        let (mut t, mut s, mut k) = (a, a, 0.0);
        while t.abs() > 1e-17 * s.abs() && k < 200.0 { k += 1.0; t *= -a * a / k; s += t / (2.0 * k + 1.0) }
        return x.signum() * s * 2.0 / std::f64::consts::PI.sqrt();
    }
    let f = (1..=60).rev().fold(0.0, |f, k| k as f64 / 2.0 / (a + f));
    x.signum() * (1.0 - (-a * a).exp() / (std::f64::consts::PI.sqrt() * (a + f)))
}
/// Silverman's rule of thumb: 0.9 min(standard deviation, quartile distance / 1.34) / n^(1/5).
pub(crate) fn silverman(sorted: &[f64], k: f64) -> f64 {
    let n = sorted.len() as f64;
    let m = sorted.iter().sum::<f64>() / n;
    let sd = (sorted.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0).max(1.0)).sqrt();
    let iqr = (crate::data::quantile(sorted, 0.75) - crate::data::quantile(sorted, 0.25)) / 1.34;
    let s = if iqr > 0.0 { sd.min(iqr) } else { sd };
    if s > 0.0 { k * s * n.powf(-0.2) } else { 1.0 }
}
/// The window of a density: three widths beyond the data.
pub(crate) fn reach(v: &[&Vec<f64>], w: f64) -> Result<(f64, f64), String> {
    let (a, b) = span(v.iter().flat_map(|v| v.iter().copied()), false, false)?;
    let (lo, hi) = v.iter().flat_map(|v| v.iter()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
    Ok(((lo - 3.0 * w).min(a), (hi + 3.0 * w).max(b)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loose_points_are_joined_after_delaunay() {
        let p: Vec<P3> = (0..200).map(|k| { let t = k as f64; [(t * 0.618_033_988_75).fract() * 4.0, (t * 0.754_877_666_2).fract(), (t * 0.1).sin()] }).collect();
        let t = Terrain::scattered(p).unwrap();
        // Euler: with h points on the border there are 2 n - 2 - h triangles
        let mut edge = std::collections::HashMap::new();
        for t in &t.tri { for k in 0..3 { let (a, b) = (t[k], t[(k + 1) % 3]); *edge.entry((a.min(b), a.max(b))).or_insert(0) += 1 } }
        assert!(edge.values().all(|n| *n <= 2));
        let h = edge.values().filter(|n| **n == 1).count();
        assert_eq!(t.tri.len(), 2 * t.pts.len() - 2 - h);
        // No point inside a circle, measured in the same unit square
        let (lo, hi) = t.ends();
        let q: Vec<P2> = t.pts.iter().map(|p| [(p[0] - lo[0]) / (hi[0] - lo[0]), (p[1] - lo[1]) / (hi[1] - lo[1])]).collect();
        for t in &t.tri {
            let [a, b, c] = t.map(|k| q[k as usize]);
            for (k, d) in q.iter().enumerate() {
                if t.contains(&(k as u32)) { continue }
                let r = |p: P2| [p[0] - d[0], p[1] - d[1], (p[0] - d[0]).powi(2) + (p[1] - d[1]).powi(2)];
                let (a, b, c) = (r(a), r(b), r(c));
                let det = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
                assert!(det < 1e-6, "{det}");
            }
        }
    }
    #[test]
    fn a_contour_of_a_plane_is_straight_and_of_a_table_closed() {
        let rows: Vec<Vec<f64>> = (0..9).map(|j| (0..9).map(|i| i as f64 + 2.0 * j as f64).collect()).collect();
        let t = Terrain::table(&rows, None).unwrap();
        let l = t.level(7.5);
        assert_eq!(l.len(), 1);
        for p in &l[0] { assert!((p[0] - 1.0 + 2.0 * (p[1] - 1.0) - 7.5).abs() < 1e-12) }
        let rows: Vec<Vec<f64>> = (0..9).map(|j| (0..9).map(|i| ((i - 4) * (i - 4) + (j - 4) * (j - 4)) as f64).collect()).collect();
        let l = Terrain::table(&rows, None).unwrap().level(5.5);
        assert!(l.len() == 1 && l[0].first() == l[0].last(), "{l:?}");
    }
    #[test]
    fn the_error_function_is_right() {
        // Abramowitz and Stegun, table 7.1
        for (x, y) in [(0.5, 0.520_499_877_8), (1.0, 0.842_700_792_9), (2.0, 0.995_322_265_0), (2.4, 0.999_311_486_1), (3.0, 0.999_977_909_5)] { assert!((erf(x) - y).abs() < 1e-10, "{x}: {}", erf(x)); assert_eq!(erf(-x), -erf(x)) }
        // The heights of a density have the sum 1
        let d = kernel(&[1.0, 2.0, 2.0, 5.0], 0.7, (-3.0, 9.0), false);
        assert!((d.iter().map(|p| p[1]).sum::<f64>() * 12.0 / 300.0 - 1.0).abs() < 1e-6);
    }
}
