//! Surfaces, curves and points in space.
//!
//! Patches are refined until interval bounds on the partial derivatives prove that the flat
//! triangles stay close to the true surface, and are left open where the surface breaks.
use crate::curve::{trace, Axis, Formula, What};
use crate::iv::Iv;
use crate::prog::{fraction, Aid, Prog, J};
use crate::scene::{base64, esc, floats, full, list, Grade, Paint, Scene, Status, View};
use quod_expr::Expr;
use std::collections::{HashMap, HashSet};

pub type P3 = [f64; 3];
type J2 = J<Iv, 2>;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub pos: Vec<P3>,
    pub nor: Vec<P3>,
    /// Surface coordinates in 0..1, for the drawn grid lines.
    pub uv: Vec<[f32; 2]>,
    pub tri: Vec<[u32; 3]>,
}
#[derive(Clone, Debug)]
pub struct Surface {
    pub mesh: Mesh,
    /// Colour by height, or one colour.
    pub paint: Option<Paint>,
    /// Grid lines across the surface in each direction; 0 for none.
    pub lines: [u32; 2],
    pub alpha: f64,
}
#[derive(Clone, Debug)]
pub struct Scene3 {
    pub lo: P3,
    pub hi: P3,
    /// Relative side lengths of the box.
    pub ratio: P3,
    pub labels: [String; 3],
    pub surfaces: Vec<Surface>,
    pub curves: Vec<(Vec<Vec<P3>>, Paint)>,
    pub points: Vec<(Vec<P3>, Paint)>,
    pub legend: Vec<(usize, String)>,
    pub axes: bool,
}
impl Scene3 {
    pub(crate) fn json(&self) -> String {
        let paint = |p: &Paint| match p { Paint::Series(i) => i.to_string(), Paint::Rgb(c) => esc(&crate::color::css(*c)), _ => "\"ink\"".into() };
        let v3 = |v: &P3| list(v, |x| full(*x));
        let surf = |s: &Surface| {
            let m = &s.mesh;
            let small = m.pos.len() < 65_536;
            let idx: Vec<u8> = m.tri.iter().flatten().flat_map(|i| if small { (*i as u16).to_le_bytes().to_vec() } else { i.to_le_bytes().to_vec() }).collect();
            format!(
                "{{\"pos\":\"{}\",\"nor\":\"{}\",\"uv\":\"{}\",\"idx\":\"{}\",\"wide\":{},\"c\":{},\"lines\":[{},{}],\"a\":{}}}",
                floats(m.pos.iter().flatten().map(|x| *x as f32)),
                base64(&m.nor.iter().flatten().map(|x| (x * 127.0).round() as i8 as u8).collect::<Vec<_>>()),
                base64(&m.uv.iter().flatten().flat_map(|x| ((x.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes()).collect::<Vec<_>>()),
                base64(&idx), !small, s.paint.as_ref().map_or("\"height\"".into(), paint), s.lines[0], s.lines[1], full(s.alpha)
            )
        };
        let r = |x: f64| full(format!("{x:.6e}").parse().unwrap_or(x));
        let line = |p: &Vec<P3>| list(p.iter().flatten(), |x| r(*x));
        format!(
            "\"dim\":3,\"lo\":{},\"hi\":{},\"ratio\":{},\"axes\":{},\"labels\":{},\"legend\":{},\"surfaces\":{},\"curves\":{},\"points\":{}",
            v3(&self.lo), v3(&self.hi), v3(&self.ratio), self.axes, list(&self.labels, |l| esc(l)), list(&self.legend, |(i, n)| format!("[{i},{}]", esc(n))),
            list(&self.surfaces, surf),
            list(&self.curves, |(p, c)| format!("{{\"c\":{},\"p\":{}}}", paint(c), list(p, line))),
            list(&self.points, |(p, c)| format!("{{\"c\":{},\"p\":{}}}", paint(c), line(p)))
        )
    }
}

#[derive(Clone, Debug)]
pub struct Want3 {
    /// Patches along each side before refinement.
    pub n: usize,
    pub x: Option<(f64, f64)>,
    pub y: Option<(f64, f64)>,
    pub z: Option<(f64, f64)>,
    pub names: Vec<String>,
    pub labels: [String; 3],
    /// True side lengths instead of a pleasant box.
    pub equal: bool,
    pub budget: usize,
}
impl Default for Want3 {
    fn default() -> Want3 {
        Want3 { n: 48, x: None, y: None, z: None, names: vec![], labels: Default::default(), equal: false, budget: 30_000 }
    }
}
fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub(crate) fn unit(a: P3) -> P3 {
    let m = a.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if !(m > 0.0 && m.is_finite()) { return [0.0; 3] }
    let b = a.map(|x| x / m);
    let l = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
    b.map(|x| x / l)
}
fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

struct Patch {
    /// Every patch is proved close to the surface and unbroken.
    proved: bool,
    /// Patches left open because the surface breaks there.
    open: usize,
    /// Patches cut where the formula stops being real.
    edge: usize,
    /// Some of it lies above or below the box.
    past: bool,
    /// Share of the patches that bend too fast for the grid to follow.
    wild: f64,
    mesh: Mesh,
}
/// Triangulate a surface given by three formulas of (u, v).
/// `size` is the box the picture is measured against.
fn patches(p: &[Prog; 3], u: (f64, f64), v: (f64, f64), size: P3, z: (f64, f64), n: usize, max: usize) -> Patch {
    // a possible break is worth five levels, a spike eight
    const DEEP: u32 = 8;
    const BREAK: u32 = 5;
    let one = 1u64 << DEEP;
    let m = n as u64 * one;
    let at = |i: u64, r: (f64, f64)| if i == m { r.1 } else { r.0 + (r.1 - r.0) * i as f64 / m as f64 };
    let sure = p.iter().all(|p| p.sure);
    let mut bi: Vec<J2> = vec![];
    let mut bf: Vec<J<f64, 2>> = vec![];
    let mut bf2: Vec<J<f64, 1>> = vec![];
    let mut verts: HashMap<(u64, u64), Option<u32>> = HashMap::new();
    let mut mesh = Mesh::default();
    let mut point = |i: u64, j: u64, mesh: &mut Mesh| -> Option<u32> {
        *verts.entry((i, j)).or_insert_with(|| {
            let (a, b) = (at(i, u), at(j, v));
            let q: [J<f64, 2>; 3] = std::array::from_fn(|k| p[k].run(&[J::var(a, 0), J::var(b, 1)], &mut bf));
            let pos = q.map(|c| c.v);
            if pos.iter().any(|x| !x.is_finite()) { return None }
            // normals are taken in the drawn box, so stretch the tangents to it first
            let t = |i: usize| -> P3 { std::array::from_fn(|k| q[k].d[i] / size[k]) };
            let nr = unit(cross(t(0), t(1)));
            mesh.pos.push(pos);
            mesh.nor.push(if nr.iter().all(|x| x.is_finite()) { nr } else { [0.0; 3] });
            mesh.uv.push([(i as f64 / m as f64) as f32, (j as f64 / m as f64) as f32]);
            Some(mesh.pos.len() as u32 - 1)
        })
    };
    let mut level: Vec<(u32, u64, u64)> = (0..n as u64).flat_map(|j| (0..n as u64).map(move |i| (0, i * one, j * one))).collect();
    let mut leaves: Vec<(u32, u64, u64)> = vec![];
    let mut corners: HashSet<(u64, u64)> = HashSet::new();
    let (mut proved, mut open, mut evals, mut edge) = (sure, 0, 0, 0);
    let (mut past, mut wild, max) = (false, 0usize, p.iter().fold(max, |m, p| p.allow(m)));
    let mut cut: HashMap<((u64, u64), (u64, u64)), Option<u32>> = HashMap::new();
    let mut rims: Vec<Vec<u32>> = vec![];
    let tol = 0.004;
    for d in 0..=DEEP {
        let s = one >> d;
        let mut next = vec![];
        for (_, i, j) in level {
            for (a, b) in [(0, 0), (s, 0), (0, s), (s, s)] { corners.insert((i + a, j + b)); }
            let (iu, iv) = (Iv::new(at(i, u), at(i + s, u)), Iv::new(at(j, v), at(j + s, v)));
            let mut good = false;
            let (mut unbroken, mut err) = (true, 0.0);
            if sure {
                evals += 1;
                let q: [J2; 3] = std::array::from_fn(|k| p[k].run(&[J::var(iu, 0), J::var(iv, 1)], &mut bi));
                if q.iter().any(|c| c.v.none()) { continue }
                // nothing to draw outside the height range
                if q[2].v.good() && (q[2].v.lo > z.1 || q[2].v.hi < z.0) { past = true; continue }
                unbroken = q.iter().all(|c| c.v.def == crate::iv::Def::Everywhere && c.v.cont);
                err = q.iter().zip(size).map(|(c, w)| if c.d[0].good() && c.d[1].good() { (0.5 * c.d[0].width() * iu.width() + 0.5 * c.d[1].width() * iv.width()) / w } else { f64::INFINITY }).fold(0.0, f64::max);
                good = unbroken && err <= tol;
            }
            if good { leaves.push((d, i, j)); continue }
            if sure && evals < max {
                // curvature alone is worth two more levels, unless only a few patches are so steep
                if d < 2 || (if unbroken { d < DEEP && err > 0.1 && next.len() < 400 } else { d < BREAK }) {
                    let h = s / 2;
                    for (a, b) in [(0, 0), (h, 0), (0, h), (h, h)] { next.push((d + 1, i + a, j + b)) }
                    continue;
                }
            }
            if unbroken && sure { proved = false; wild += (err > 0.5 && err.is_finite()) as usize; leaves.push((d, i, j)); continue }
            // last resort: is it unbroken judging by the corners?
            let c: Vec<_> = [(0, 0), (s, 0), (s, s), (0, s)].iter().map(|(a, b)| point(i + a, j + b, &mut mesh)).collect();
            if sure && c.iter().any(|c| c.is_none()) && c.iter().any(|c| c.is_some()) {
                // the surface ends inside this patch: cut it along the edge of the domain
                let k = [(i, j), (i + s, j), (i + s, j + s), (i, j + s)];
                let mut ring = vec![];
                for e in 0..4 {
                    let f = (e + 1) % 4;
                    ring.extend(c[e]);
                    if c[e].is_some() == c[f].is_some() { continue }
                    let (a, b) = if c[e].is_some() { (k[e], k[f]) } else { (k[f], k[e]) };
                    ring.extend(*cut.entry((a, b)).or_insert_with(|| {
                        let g = |t: f64| (at(a.0, u) + (at(b.0, u) - at(a.0, u)) * t, at(a.1, v) + (at(b.1, v) - at(a.1, v)) * t);
                        let mut pos = |t: f64| { let q = g(t); let r: P3 = std::array::from_fn(|k| p[k].run(&[J::k(q.0), J::k(q.1)], &mut bf2).v); r.iter().all(|x: &f64| x.is_finite()).then_some(r) };
                        let (mut l, mut h) = (0.0, 1.0);
                        for _ in 0..48 { let m = 0.5 * (l + h); if pos(m).is_some() { l = m } else { h = m } }
                        let r = pos(l)?;
                        let q = |x: f64, r: (f64, f64)| ((x - r.0) / (r.1 - r.0)) as f32;
                        mesh.pos.push(r);
                        mesh.nor.push([0.0; 3]);
                        mesh.uv.push([q(g(l).0, u), q(g(l).1, v)]);
                        Some(mesh.pos.len() as u32 - 1)
                    }));
                }
                proved = false;
                // running off to infinity is a break, not an edge
                let tall = 1e3 * (z.1 - z.0);
                if ring.iter().any(|&i| (mesh.pos[i as usize][2] - 0.5 * (z.0 + z.1)).abs() > tall) { open += 1 } else { edge += 1 }
                rims.push(ring);
                continue;
            }
            let c: Vec<u32> = c.into_iter().flatten().collect();
            let flat = c.len() == 4 && (0..3).all(|k| { let v = c.iter().map(|&t| mesh.pos[t as usize][k]); let (a, b) = v.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x))); b - a < size[k] * if sure { 0.02 } else { 0.3 } });
            proved = false;
            if flat { leaves.push((d, i, j)) } else { open += 1 }
        }
        level = next;
    }
    let wild = wild as f64 / leaves.len().max(1) as f64;
    for (d, i, j) in leaves {
        let s = one >> d;
        // walk the border, picking up the corners of finer neighbours so no cracks appear
        let mut ring = vec![];
        for (a, b) in [((i, j), (i + s, j)), ((i + s, j), (i + s, j + s)), ((i + s, j + s), (i, j + s)), ((i, j + s), (i, j))] {
            let mut todo = vec![(a, b)];
            while let Some((a, b)) = todo.pop() {
                let h = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
                if a.0.abs_diff(b.0) + a.1.abs_diff(b.1) > 1 && corners.contains(&h) { todo.push((h, b)); todo.push((a, h)) } else { ring.push(a) }
            }
        }
        let ids: Option<Vec<u32>> = ring.iter().map(|r| point(r.0, r.1, &mut mesh)).collect();
        let Some(ids) = ids else { proved = false; continue };
        if ids.len() == 4 || s < 2 {
            for k in 1..ids.len() - 1 { mesh.tri.push([ids[0], ids[k], ids[k + 1]]) }
        } else if let Some(c) = point(i + s / 2, j + s / 2, &mut mesh) {
            for k in 0..ids.len() { mesh.tri.push([c, ids[k], ids[(k + 1) % ids.len()]]) }
        }
    }
    for r in rims { for k in 1..r.len().saturating_sub(1) { mesh.tri.push([r[0], r[k], r[k + 1]]) } }
    mend(&mut mesh, size);
    Patch { proved, open, edge, past, wild, mesh }
}
/// Fill in missing normals from the faces around a vertex.
fn mend(m: &mut Mesh, size: P3) {
    let bad: Vec<bool> = m.nor.iter().map(|n| *n == [0.0; 3]).collect();
    if !bad.iter().any(|b| *b) { return }
    let at = |i: u32| -> P3 { std::array::from_fn(|k| m.pos[i as usize][k] / size[k]) };
    let mut sum = vec![[0.0; 3]; m.nor.len()];
    for t in &m.tri {
        if !t.iter().any(|&i| bad[i as usize]) { continue }
        let n = cross(sub(at(t[1]), at(t[0])), sub(at(t[2]), at(t[0])));
        for &i in t { for k in 0..3 { sum[i as usize][k] += n[k] } }
    }
    for (i, b) in bad.iter().enumerate() { if *b { m.nor[i] = unit(sum[i]) } }
}
/// Cut the mesh at the plane coordinate k = c, keeping the side where s*(x - c) <= 0.
/// Says whether anything was cut away.
pub fn clip(m: &mut Mesh, k: usize, c: f64, s: f64) -> bool {
    let out: Vec<bool> = m.pos.iter().map(|p| s * (p[k] - c) > 0.0).collect();
    if !out.iter().any(|b| *b) { return false }
    let mut cut: HashMap<(u32, u32), u32> = HashMap::new();
    let mut tri = vec![];
    for t in std::mem::take(&mut m.tri) {
        let n = t.iter().filter(|&&i| out[i as usize]).count();
        if n == 0 { tri.push(t); continue }
        if n == 3 { continue }
        let mut poly = vec![];
        for e in 0..3 {
            let (a, b) = (t[e], t[(e + 1) % 3]);
            if !out[a as usize] { poly.push(a) }
            if out[a as usize] != out[b as usize] {
                let key = (a.min(b), a.max(b));
                poly.push(*cut.entry(key).or_insert_with(|| {
                    let (p, q) = (m.pos[key.0 as usize], m.pos[key.1 as usize]);
                    let f = (c - p[k]) / (q[k] - p[k]);
                    let mut r: P3 = std::array::from_fn(|i| p[i] + (q[i] - p[i]) * f);
                    r[k] = c;
                    let (u, v) = (m.nor[key.0 as usize], m.nor[key.1 as usize]);
                    m.nor.push(unit(std::array::from_fn(|i| u[i] + (v[i] - u[i]) * f)));
                    let (u, v) = (m.uv[key.0 as usize], m.uv[key.1 as usize]);
                    m.uv.push([u[0] + (v[0] - u[0]) * f as f32, u[1] + (v[1] - u[1]) * f as f32]);
                    m.pos.push(r);
                    m.pos.len() as u32 - 1
                }));
            }
        }
        for i in 1..poly.len().saturating_sub(1) { tri.push([poly[0], poly[i], poly[i + 1]]) }
    }
    m.tri = tri;
    // drop vertices nothing refers to
    let mut id = vec![u32::MAX; m.pos.len()];
    let mut keep = Mesh::default();
    for t in &m.tri {
        keep.tri.push(t.map(|i| {
            let i = i as usize;
            if id[i] == u32::MAX { id[i] = keep.pos.len() as u32; keep.pos.push(m.pos[i]); keep.nor.push(m.nor[i]); keep.uv.push(m.uv[i]) }
            id[i]
        }));
    }
    *m = keep;
    true
}
fn status(proved: bool, open: usize, edge: usize, sure: bool) -> Status {
    let (grade, reason) = if !sure { (Grade::Estimate, "The surface is sampled on a grid, so small details could be missed") }
        else if open > 0 { (Grade::Estimate, "Interval arithmetic found places where the surface breaks or ends; they are left open to within the grid's finest step") }
        else if edge > 0 { (Grade::Estimate, "The surface ends where the formula stops being a real number; that edge is located numerically") }
        else if !proved { (Grade::Estimate, "The surface is unbroken, but it bends too sharply in places to prove that every detail is shown") }
        else { (Grade::Rigorous, "Interval arithmetic proved that the flat pieces stay within 0.4% of the picture's size of the true surface") };
    Status { grade, reason: reason.into() }
}
fn range_ok(r: (f64, f64)) -> Result<(), String> {
    if r.0.is_finite() && r.1.is_finite() && r.0 < r.1 { Ok(()) } else { Err("Every range must go from a smaller number to a larger one".into()) }
}
fn bounds(ms: &[&Mesh], extra: impl Iterator<Item = P3>) -> Option<(P3, P3)> {
    let mut b = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in ms.iter().flat_map(|m| m.pos.iter().copied()).chain(extra) {
        for k in 0..3 { b.0[k] = b.0[k].min(p[k]); b.1[k] = b.1[k].max(p[k]) }
    }
    (b.0[0] <= b.1[0]).then_some(b)
}
/// Give flat directions some thickness.
fn thicken(lo: &mut P3, hi: &mut P3) {
    let w = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max).max(1e-9);
    for k in 0..3 { if hi[k] - lo[k] < 1e-6 * w { lo[k] -= 0.25 * w; hi[k] += 0.25 * w } }
}
fn scene3(s: Scene3, status: Status, notes: Vec<String>) -> Scene {
    Scene { title: String::new(), view: View::Solid(s), status, notes, controls: vec![], source: String::new() }
}
fn labels(w: &Want3, d: [&str; 3]) -> [String; 3] {
    std::array::from_fn(|k| if w.labels[k].is_empty() { d[k].to_string() } else { w.labels[k].clone() })
}

const PAST: &str = "The surface continues above or below this box.";
const OUTSIDE: &str = "Part of it lies outside this box.";
const WILD: &str = "The height changes faster than the grid can follow in many places, so the pattern you see there is not reliable; choose a smaller range.";

/// Stretch `r` to the highest and lowest values of f over a rectangle, by always splitting
/// the cell whose interval bound promises most (branch and bound). Spikes that sampling had
/// missed are returned with their height.
fn reach(f: &Prog, x: (f64, f64), y: (f64, f64), r: &mut (f64, f64)) -> Vec<P3> {
    let mut spikes = vec![];
    for s in [1.0, -1.0] {
        let bound = |a: Iv, b: Iv| { let v = f.iv(&[a, b]); if v.none() { f64::NEG_INFINITY } else if s > 0.0 { v.hi } else { -v.lo } };
        let mut cells: Vec<(f64, Iv, Iv)> = vec![];
        for i in 0..16 { for j in 0..16 {
            let c = |r: (f64, f64), i: i32| Iv::new(r.0 + (r.1 - r.0) * i as f64 / 16.0, r.0 + (r.1 - r.0) * (i + 1) as f64 / 16.0);
            let (a, b) = (c(x, i), c(y, j));
            cells.push((bound(a, b), a, b));
        } }
        let mut best = if s > 0.0 { r.1 } else { -r.0 };
        let (seen, wide, mut place) = (best, r.1 - r.0, None);
        for _ in 0..f.allow(1500) {
            let Some(k) = (0..cells.len()).max_by(|&a, &b| cells[a].0.total_cmp(&cells[b].0)) else { break };
            let (top, a, b) = cells.swap_remove(k);
            if !(top > best + 0.01 * (r.1 - r.0)) || !top.is_finite() { break }
            let v = s * f.f(&[a.mid(), b.mid()]);
            if v.is_finite() && v > best { best = v; place = Some([a.mid(), b.mid(), s * v]) }
            let wide = a.width() / (x.1 - x.0) > b.width() / (y.1 - y.0);
            let c = if wide { a } else { b };
            for h in [Iv::new(c.lo, c.mid()), Iv::new(c.mid(), c.hi)] {
                let (a, b) = if wide { (h, b) } else { (a, h) };
                cells.push((bound(a, b), a, b));
            }
        }
        if best - seen > 0.5 * wide { spikes.extend(place) }
        if s > 0.0 { r.1 = r.1.max(best) } else { r.0 = r.0.min(-best) }
    }
    spikes
}

/// Plot3D: one or more surfaces z = f(x, y).
pub fn plot3(es: &[Expr], vars: &[Expr; 2], x: (f64, f64), y: (f64, f64), want: &Want3, ext: &Aid) -> Result<Scene, String> {
    range_ok(x)?;
    range_ok(y)?;
    if es.is_empty() || es.len() > 4 { return Err("Give between one and four surfaces".into()) }
    let ps = es.iter().map(|e| Ok([Prog::with(&vars[0], vars, ext)?, Prog::with(&vars[1], vars, ext)?, Prog::with(e, vars, ext)?])).collect::<Result<Vec<_>, String>>()?;
    let mut notes: Vec<String> = vec![];
    let z = match want.z {
        Some(z) => { range_ok(z)?; z }
        None => {
            let (mut v, mut blow, mut some) = (vec![], false, false);
            for p in &ps {
                for i in 0..=60 { for j in 0..=60 {
                    let t = p[2].f(&[x.0 + (x.1 - x.0) * (i as f64 + 0.013) / 60.03, y.0 + (y.1 - y.0) * (j as f64 + 0.017) / 60.03]);
                    if t.is_finite() { v.push(t) }
                } }
                // spikes and poles that fall between the samples
                if p[2].sure {
                    for i in 0..32 { for j in 0..32 {
                        let c = |r: (f64, f64), i: i32| Iv::new(r.0 + (r.1 - r.0) * i as f64 / 32.0, r.0 + (r.1 - r.0) * (i + 1) as f64 / 32.0);
                        let e = p[2].iv(&[c(x, i), c(y, j)]);
                        some |= !e.none();
                        blow |= !e.none() && !e.finite();
                    } }
                }
            }
            if v.is_empty() { return Err(if some || !ps[0][2].sure { "There is nothing to draw: no real values were found in this range" } else { "There is nothing to draw: the function has no real value anywhere in this range" }.into()) }
            v.sort_by(f64::total_cmp);
            let q = |t: f64| v[((v.len() - 1) as f64 * t) as usize];
            let (mut lo, mut hi, a, b) = (v[0], v[v.len() - 1], q(0.04), q(0.96));
            let w = b - a;
            if blow && hi - lo > 3.0 * w && w > 0.0 {
                lo = lo.max(a - 0.5 * w);
                hi = hi.min(b + 0.5 * w);
            } else if !blow {
                let mut r = (lo, hi);
                for p in &ps { if p[2].sure {
                    for s in reach(&p[2], x, y, &mut r) {
                        let n = |v: f64| crate::ticks::number(v, 4);
                        notes.push(format!("It reaches about {} near ({}, {}), on a spike so narrow that it may be hard to see.", n(s[2]), n(s[0]), n(s[1])));
                    }
                } }
                (lo, hi) = r;
            }
            if hi - lo < 1e-9 * (1.0 + hi.abs()) { (lo - 1.0, hi + 1.0) } else { (lo - 0.02 * (hi - lo), hi + 0.02 * (hi - lo)) }
        }
    };
    let size = [x.1 - x.0, y.1 - y.0, z.1 - z.0];
    let (mut proved, mut open, mut edge) = (true, 0, 0);
    let mut surfaces = vec![];
    for (i, p) in ps.iter().enumerate() {
        let mut r = patches(p, x, y, size, z, want.n, want.budget);
        proved &= r.proved;
        open += r.open;
        edge += r.edge;
        let past = r.past | clip(&mut r.mesh, 2, z.1, 1.0) | clip(&mut r.mesh, 2, z.0, -1.0);
        for (on, n) in [(past, PAST), (r.wild > 0.05, WILD)] { if on && !notes.iter().any(|m| m == n) { notes.push(n.into()) } }
        surfaces.push(Surface { mesh: r.mesh, paint: if ps.len() == 1 { None } else { Some(Paint::Series(i)) }, lines: [15, 15], alpha: 1.0 });
    }
    for p in &ps { for n in &p[2].notes { if !notes.contains(n) { notes.push(n.clone()) } } }
    if surfaces.iter().all(|s| s.mesh.tri.is_empty()) { return Err("Nothing falls inside this box; try a different range".into()) }
    let sure = ps.iter().all(|p| p[2].sure);
    let legend = if es.len() > 1 { es.iter().enumerate().map(|(i, e)| (i, want.names.get(i).cloned().unwrap_or_else(|| crate::plot::pretty(e)))).collect() } else { vec![] };
    let r = size[0].max(size[1]);
    let ratio = if want.equal { size.map(|s| s / r) } else { [(size[0] / r).max(0.3), (size[1] / r).max(0.3), 0.5] };
    Ok(scene3(
        Scene3 { lo: [x.0, y.0, z.0], hi: [x.1, y.1, z.1], ratio, labels: labels(want, [&vars[0].to_string(), &vars[1].to_string(), ""]), surfaces, curves: vec![], points: vec![], legend, axes: true },
        status(proved, open, edge, sure), notes,
    ))
}
/// ParametricPlot3D surfaces: (x, y, z) as functions of (u, v).
pub fn surfaces(es: &[[Expr; 3]], vars: &[Expr; 2], u: (f64, f64), v: (f64, f64), want: &Want3, ext: &Aid) -> Result<Scene, String> {
    range_ok(u)?;
    range_ok(v)?;
    if es.is_empty() || es.len() > 6 { return Err("Give between one and six surfaces".into()) }
    let ps = es.iter().map(|e| Ok([Prog::with(&e[0], vars, ext)?, Prog::with(&e[1], vars, ext)?, Prog::with(&e[2], vars, ext)?])).collect::<Result<Vec<_>, String>>()?;
    let mut b: Vec<P3> = vec![];
    for p in &ps { for i in 0..=48 { for j in 0..=48 {
        let t = [u.0 + (u.1 - u.0) * i as f64 / 48.0, v.0 + (v.1 - v.0) * j as f64 / 48.0];
        let q: P3 = std::array::from_fn(|k| p[k].f(&t));
        if q.iter().all(|x| x.is_finite()) { b.push(q) }
    } } }
    let (mut lo, mut hi) = bounds(&[], b.into_iter()).ok_or("There is nothing to draw: the surface has no real points for these parameters")?;
    thicken(&mut lo, &mut hi);
    let w: P3 = std::array::from_fn(|k| hi[k] - lo[k]);
    for k in 0..3 { lo[k] -= 0.01 * w[k]; hi[k] += 0.01 * w[k] }
    for (k, r) in [want.x, want.y, want.z].into_iter().enumerate() { if let Some(r) = r { range_ok(r)?; lo[k] = r.0; hi[k] = r.1 } }
    let size: P3 = std::array::from_fn(|k| hi[k] - lo[k]);
    let big = size.iter().fold(0.0f64, |m, x| m.max(*x));
    let (mut proved, mut open, mut edge, mut out) = (true, 0, 0, vec![]);
    let mut notes: Vec<String> = vec![];
    for (i, p) in ps.iter().enumerate() {
        let mut r = patches(p, u, v, size, (lo[2], hi[2]), want.n, want.budget);
        proved &= r.proved;
        open += r.open;
        edge += r.edge;
        let mut past = r.past;
        for k in 0..3 { past |= clip(&mut r.mesh, k, hi[k], 1.0) | clip(&mut r.mesh, k, lo[k], -1.0) }
        for (on, n) in [(past, OUTSIDE), (r.wild > 0.05, WILD)] { if on && !notes.iter().any(|m| m == n) { notes.push(n.into()) } }
        out.push(Surface { mesh: r.mesh, paint: Some(Paint::Series(i)), lines: [18, 18], alpha: 1.0 });
        for q in p { for n in &q.notes { if !notes.contains(n) { notes.push(n.clone()) } } }
    }
    if out.iter().all(|s| s.mesh.tri.is_empty()) { return Err("Nothing falls inside this box; try a different range".into()) }
    let ratio = size.map(|s| (s / big).max(if want.equal { 0.0 } else { 0.15 }));
    let legend = if es.len() > 1 { (0..es.len()).map(|i| (i, want.names.get(i).cloned().unwrap_or_else(|| format!("Surface {}", i + 1)))).collect() } else { vec![] };
    Ok(scene3(
        Scene3 { lo, hi, ratio, labels: labels(want, ["x", "y", "z"]), surfaces: out, curves: vec![], points: vec![], legend, axes: true },
        status(proved, open, edge, ps.iter().flatten().all(|p| p.sure)), notes,
    ))
}
/// Turn the curve (r(t), z(t)) around the vertical axis (`about_z`), or y = f(x) around the
/// horizontal axis. With `solid`, close the ends with discs.
pub fn revolve(r: &Expr, h: &Expr, t: &Expr, tr: (f64, f64), turn: (f64, f64), about_x: bool, solid: bool, want: &Want3, ext: &Aid) -> Result<Scene, String> {
    let a = Expr::sym("\u{3b8}");
    if t == &a { return Err("Use a different name for the variable; θ is the turning angle".into()) }
    let f = |h: &str| Expr::call(h, vec![a.clone()]);
    let m = |a: &Expr, b: Expr| Expr::call("Times", vec![a.clone(), b]);
    let shape = |r: &Expr, h: &Expr| if about_x { [h.clone(), m(r, f("Cos")), m(r, f("Sin"))] } else { [m(r, f("Cos")), m(r, f("Sin")), h.clone()] };
    let vars = [t.clone(), a.clone()];
    let mut s = surfaces(&[shape(r, h)], &vars, tr, turn, want, ext)?;
    let View::Solid(sc) = &mut s.view else { unreachable!() };
    if solid {
        for e in [tr.0, tr.1] {
            let v = |x: &Expr| Prog::with(x, std::slice::from_ref(t), ext).map(|p| p.f(&[e]));
            let (rad, hh) = (v(r)?, v(h)?);
            if !rad.is_finite() || !hh.is_finite() || rad.abs() < 1e-9 { continue }
            let mut mesh = Mesh::default();
            let k = 64;
            let put = |c: f64, s: f64| if about_x { [hh, c, s] } else { [c, s, hh] };
            let n = if about_x { [if e == tr.0 { -1.0 } else { 1.0 }, 0.0, 0.0] } else { [0.0, 0.0, if e == tr.0 { -1.0 } else { 1.0 }] };
            mesh.pos.push(put(0.0, 0.0));
            for i in 0..=k {
                let th = turn.0 + (turn.1 - turn.0) * i as f64 / k as f64;
                mesh.pos.push(put(rad * th.cos(), rad * th.sin()));
                if i > 0 { mesh.tri.push([0, i, i + 1]) }
            }
            mesh.nor = vec![n; mesh.pos.len()];
            mesh.uv = vec![[0.5, 0.5]; mesh.pos.len()];
            sc.surfaces.push(Surface { mesh, paint: Some(Paint::Series(0)), lines: [0, 0], alpha: 1.0 });
        }
    }
    sc.labels = if about_x { [t.to_string(), String::new(), String::new()] } else { labels(want, ["x", "y", "z"]) };
    Ok(s)
}
/// ParametricPlot3D curves.
pub fn curves3(es: &[[Expr; 3]], t: &Expr, tr: (f64, f64), want: &Want3, ext: &Aid) -> Result<Scene, String> {
    range_ok(tr)?;
    if es.is_empty() || es.len() > 8 { return Err("Give between one and eight curves".into()) }
    let v = std::slice::from_ref(t);
    let ps = es.iter().map(|e| Ok([Prog::with(&e[0], v, ext)?, Prog::with(&e[1], v, ext)?, Prog::with(&e[2], v, ext)?])).collect::<Result<Vec<_>, String>>()?;
    let sample = |p: &[Prog; 3], t: f64| -> P3 { std::array::from_fn(|k| p[k].f(&[t])) };
    let fin = |p: &P3| p.iter().all(|x| x.is_finite());
    let all = ps.iter().flat_map(|p| (0..=1500).map(|i| sample(p, tr.0 + (tr.1 - tr.0) * i as f64 / 1500.0))).filter(fin);
    let (mut lo, mut hi) = bounds(&[], all).ok_or("There is nothing to draw: the curve has no real points for this range")?;
    thicken(&mut lo, &mut hi);
    for k in 0..3 { let w = 0.03 * (hi[k] - lo[k]); lo[k] -= w; hi[k] += w }
    for (k, r) in [want.x, want.y, want.z].into_iter().enumerate() { if let Some(r) = r { range_ok(r)?; lo[k] = r.0; hi[k] = r.1 } }
    let view: [Axis; 3] = std::array::from_fn(|k| Axis::new(lo[k], hi[k], 500.0));
    let (mut out, mut proved, mut cut) = (vec![], true, false);
    for (i, p) in ps.iter().enumerate() {
        let mut paths: Vec<Vec<P3>> = vec![];
        let mut cur: Vec<P3> = vec![];
        if p.iter().all(|p| p.sure) {
            let mut f = Formula::new([&p[0], &p[1], &p[2]]);
            for c in trace(&mut f, tr.0, tr.1, &view, true, want.budget).cells {
                match c.what {
                    What::Line | What::Box | What::Far => {
                        proved &= c.what != What::Box;
                        for t in if cur.is_empty() { vec![c.a, c.b] } else { vec![c.b] } { let q = sample(p, t); if fin(&q) { cur.push(q) } }
                    }
                    _ => { proved &= c.what == What::Gap; paths.push(std::mem::take(&mut cur)) }
                }
            }
        } else {
            proved = false;
            for i in 0..=3000 { let q = sample(p, tr.0 + (tr.1 - tr.0) * i as f64 / 3000.0); if fin(&q) { cur.push(q) } else { paths.push(std::mem::take(&mut cur)) } }
        }
        paths.push(cur);
        // cut at the box
        let whole: usize = paths.iter().map(|p| p.len()).sum();
        let mut inside: Vec<Vec<P3>> = vec![];
        for p in paths {
            let mut part = vec![];
            for q in p { if (0..3).all(|k| q[k] >= lo[k] - 1e-9 * (hi[k] - lo[k]) && q[k] <= hi[k] + 1e-9 * (hi[k] - lo[k])) { part.push(q) } else { inside.push(std::mem::take(&mut part)) } }
            inside.push(part);
        }
        cut |= inside.iter().map(|p| p.len()).sum::<usize>() < whole;
        inside.retain(|p| p.len() > 1);
        out.push((inside, Paint::Series(i)));
    }
    let size: P3 = std::array::from_fn(|k| hi[k] - lo[k]);
    let big = size.iter().fold(0.0f64, |m, x| m.max(*x));
    let legend = if es.len() > 1 { (0..es.len()).map(|i| (i, want.names.get(i).cloned().unwrap_or_else(|| format!("Curve {}", i + 1)))).collect() } else { vec![] };
    let st = if proved { Status { grade: Grade::Rigorous, reason: "Interval arithmetic checked the whole curve, so no gap or loop is hidden between samples".into() } } else { Status { grade: Grade::Estimate, reason: "The curve was sampled closely, but parts of it could not be proved unbroken".into() } };
    Ok(scene3(Scene3 { lo, hi, ratio: size.map(|s| (s / big).max(0.25)), labels: labels(want, ["x", "y", "z"]), surfaces: vec![], curves: out, points: vec![], legend, axes: true }, st, if cut { vec![OUTSIDE.into()] } else { vec![] }))
}

/// ContourPlot3D: the surface f(x, y, z) = 0, by surface nets (Gibson 1998) with every
/// vertex then moved onto the surface by Newton's method.
pub fn implicit3(e: &Expr, vars: &[Expr; 3], r: [(f64, f64); 3], want: &Want3, ext: &Aid) -> Result<Scene, String> {
    for x in r { range_ok(x)? }
    let (num, den) = fraction(e);
    let f = Prog::with(&num, vars, ext)?;
    let den = if den.is_int(1) { None } else { Some(Prog::with(&den, vars, ext)?) };
    let n = want.n.clamp(8, 96);
    // one extra cell on every side; the mesh is then cut exactly at the box
    let h: P3 = std::array::from_fn(|k| (r[k].1 - r[k].0) / n as f64);
    let m = n + 3; // grid points per side
    let at = |k: usize, i: usize| r[k].0 + (i as f64 - 1.0 + 1e-4 * (k as f64 + 0.37)) * h[k];
    let id = |i: usize, j: usize, k: usize| (k * m + j) * m + i;
    // blocks proved empty are never sampled
    let b = 6usize;
    let nb = (m - 1).div_ceil(b);
    let (mut live, mut empty) = (vec![true; nb * nb * nb], 0);
    let mut bi: Vec<J<Iv, 3>> = vec![];
    if f.sure {
        for c in 0..nb * nb * nb {
            let q = [c % nb, c / nb % nb, c / nb / nb];
            let x: [Iv; 3] = std::array::from_fn(|k| Iv::new(at(k, q[k] * b), at(k, ((q[k] + 1) * b).min(m - 1))));
            let j = f.run(&[J::var(x[0], 0), J::var(x[1], 1), J::var(x[2], 2)], &mut bi);
            let mut v = j.v;
            if v.good() && j.d.iter().all(|d| d.good()) {
                let mut mv = f.iv(&x.map(|i| Iv::pt(i.mid())));
                for k in 0..3 { mv = mv.add(j.d[k].mul(x[k].sub(Iv::pt(x[k].mid())))) }
                v = v.meet(mv);
            }
            if v.none() || !v.has(0.0) { live[c] = false; empty += 1 }
        }
    }
    let mut v = vec![f64::NAN; m * m * m];
    let mut bf: Vec<J<f64, 0>> = vec![];
    for c in 0..nb * nb * nb {
        if !live[c] { continue }
        let q = [c % nb, c / nb % nb, c / nb / nb];
        let e = |k: usize| (q[k] * b)..=((q[k] + 1) * b).min(m - 1);
        for k in e(2) { for j in e(1) { for i in e(0) {
            let t = &mut v[id(i, j, k)];
            if t.is_nan() { *t = f.run(&[J::k(at(0, i)), J::k(at(1, j)), J::k(at(2, k))], &mut bf).v }
        } } }
    }
    let mut mesh = Mesh::default();
    let mut vert: HashMap<usize, u32> = HashMap::new();
    let mut bg: Vec<J<f64, 3>> = vec![];
    let mut grad = |p: P3| f.run(&[J::var(p[0], 0), J::var(p[1], 1), J::var(p[2], 2)], &mut bg);
    for k in 0..m - 1 { for j in 0..m - 1 { for i in 0..m - 1 {
        let c: [f64; 8] = std::array::from_fn(|t| v[id(i + (t & 1), j + (t >> 1 & 1), k + (t >> 2))]);
        if c.iter().any(|x| !x.is_finite()) || c.iter().all(|x| *x > 0.0) || c.iter().all(|x| *x <= 0.0) { continue }
        // average of the edge crossings
        let (mut s, mut cnt) = ([0.0; 3], 0.0);
        for a in 0..8usize { for ax in 0..3 {
            let b = a | 1 << ax;
            if b == a || (c[a] > 0.0) == (c[b] > 0.0) { continue }
            let t = c[a] / (c[a] - c[b]);
            for q in 0..3 { s[q] += (a >> q & 1) as f64 + if q == ax { t } else { 0.0 } }
            cnt += 1.0;
        } }
        let o = [i, j, k];
        let p0: P3 = std::array::from_fn(|q| at(q, o[q]) + h[q] * s[q] / cnt);
        let mut p = p0;
        let mut g = grad(p);
        for _ in 0..4 {
            // move along the gradient measured in cells
            let l: f64 = (0..3).map(|q| (g.d[q] * h[q]).powi(2)).sum();
            if !(l > 0.0) { break }
            let mut q: P3 = std::array::from_fn(|q| p[q] - g.v * g.d[q] * h[q] * h[q] / l);
            for t in 0..3 { q[t] = q[t].clamp(at(t, o[t]) - 0.2 * h[t], at(t, o[t] + 1) + 0.2 * h[t]) }
            let ng = grad(q);
            if !(ng.v.abs() <= g.v.abs()) { break }
            p = q;
            g = ng;
        }
        if den.as_ref().is_some_and(|d| d.f(&p).abs() < 1e-12) { continue }
        vert.insert(id(i, j, k), mesh.pos.len() as u32);
        mesh.pos.push(p);
        mesh.nor.push(g.d);
        mesh.uv.push([0.0; 2]);
    } } }
    for k in 1..m - 1 { for j in 1..m - 1 { for i in 1..m - 1 {
        let a = v[id(i, j, k)];
        if !a.is_finite() { continue }
        for ax in 0..3 {
            let step = [1, m, m * m];
            let p = id(i, j, k);
            let b = v[p + step[ax]];
            if !b.is_finite() || (a > 0.0) == (b > 0.0) { continue }
            let (u, w) = (step[(ax + 1) % 3], step[(ax + 2) % 3]);
            let q: Option<Vec<u32>> = [p, p - u, p - u - w, p - w].iter().map(|c| vert.get(c).copied()).collect();
            let Some(q) = q else { continue };
            if a > 0.0 { mesh.tri.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]) } else { mesh.tri.extend([[q[0], q[3], q[2]], [q[0], q[2], q[1]]]) }
        }
    } } }
    if mesh.tri.is_empty() {
        return Err(if f.sure && empty == nb * nb * nb { "Interval arithmetic proved that this equation has no solutions in the box" } else { "No surface was found in this box; the equation may only touch zero without crossing it" }.into());
    }
    let size: P3 = std::array::from_fn(|k| r[k].1 - r[k].0);
    for n in &mut mesh.nor { *n = unit(std::array::from_fn(|k| n[k] * size[k])) }
    mend(&mut mesh, size);
    for k in 0..3 { clip(&mut mesh, k, r[k].1, 1.0); clip(&mut mesh, k, r[k].0, -1.0); }
    if mesh.tri.is_empty() { return Err("No surface was found in this box".into()) }
    let big = size.iter().fold(0.0f64, |m, x| m.max(*x));
    let reason = if f.sure { format!("The surface is found on a {n}×{n}×{n} grid; interval arithmetic proved {}% of the box empty, but a sheet thinner than a grid cell could be missed", empty * 100 / (nb * nb * nb)) } else { format!("The surface is found on a {n}×{n}×{n} grid, so details smaller than a cell could be missed") };
    Ok(scene3(
        Scene3 {
            lo: std::array::from_fn(|k| r[k].0), hi: std::array::from_fn(|k| r[k].1), ratio: size.map(|s| s / big),
            labels: labels(want, [&vars[0].to_string(), &vars[1].to_string(), &vars[2].to_string()]),
            surfaces: vec![Surface { mesh, paint: Some(Paint::Series(0)), lines: [0, 0], alpha: 1.0 }], curves: vec![], points: vec![], legend: vec![], axes: true,
        },
        Status { grade: Grade::Estimate, reason }, vec![],
    ))
}
/// ListPointPlot3D.
pub fn points3(sets: Vec<Vec<P3>>, want: &Want3) -> Result<Scene, String> {
    let (mut lo, mut hi) = bounds(&[], sets.iter().flatten().copied().filter(|p| p.iter().all(|x| x.is_finite()))).ok_or("There are no points to draw")?;
    thicken(&mut lo, &mut hi);
    for k in 0..3 { let w = 0.04 * (hi[k] - lo[k]); lo[k] -= w; hi[k] += w }
    for (k, r) in [want.x, want.y, want.z].into_iter().enumerate() { if let Some(r) = r { range_ok(r)?; lo[k] = r.0; hi[k] = r.1 } }
    let legend = if sets.len() > 1 { (0..sets.len()).map(|i| (i, want.names.get(i).cloned().unwrap_or_else(|| format!("Set {}", i + 1)))).collect() } else { vec![] };
    let all: usize = sets.iter().map(|s| s.len()).sum();
    let points: Vec<(Vec<P3>, Paint)> = sets.into_iter().enumerate().map(|(i, s)| (s.into_iter().filter(|p| (0..3).all(|k| p[k] >= lo[k] && p[k] <= hi[k])).collect(), Paint::Series(i))).collect();
    let out = all - points.iter().map(|p| p.0.len()).sum::<usize>();
    let notes = if out > 0 { vec![format!("{out} of {all} points lie outside this box or aren't finite numbers.")] } else { vec![] };
    Ok(scene3(
        Scene3 { lo, hi, ratio: [1.0, 1.0, 0.7], labels: labels(want, ["x", "y", "z"]), surfaces: vec![], curves: vec![], points, legend, axes: true },
        Status { grade: Grade::Exact, reason: "Every point is drawn where the data puts it".into() }, notes,
    ))
}
/// ListPlot3D: a surface of flat triangles between the values of a table or between loose points.
pub(crate) fn terrain(t: &crate::terrain::Terrain, want: &Want3) -> Result<Scene, String> {
    let (mut lo, mut hi) = t.ends();
    if hi[2] - lo[2] < 1e-9 * (1.0 + hi[2].abs()) { lo[2] -= 1.0; hi[2] += 1.0 } else { let w = 0.02 * (hi[2] - lo[2]); lo[2] -= w; hi[2] += w }
    for (k, r) in [want.x, want.y, want.z].into_iter().enumerate() { if let Some(r) = r { range_ok(r)?; lo[k] = r.0; hi[k] = r.1 } }
    let mut mesh = t.mesh();
    let mut cut = false;
    for k in 0..3 { cut |= clip(&mut mesh, k, hi[k], 1.0) | clip(&mut mesh, k, lo[k], -1.0) }
    if mesh.tri.is_empty() { return Err("Nothing falls inside this box; try a different range".into()) }
    Ok(scene3(
        Scene3 { lo, hi, ratio: [1.0, 1.0, 0.6], labels: labels(want, ["x", "y", "z"]), surfaces: vec![Surface { mesh, paint: None, lines: [15, 15], alpha: 1.0 }], curves: vec![], points: vec![], legend: vec![], axes: true },
        Status { grade: Grade::Exact, reason: "Between the values that are given lie flat triangles; the values themselves are those of the data".into() },
        if cut { vec![OUTSIDE.into()] } else { vec![] },
    ))
}
