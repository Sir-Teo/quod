//! A small software renderer: triangles, thick lines and dots with a depth buffer, so that
//! surfaces that pass through each other are drawn correctly in a still picture.
use crate::color::{Rgb, shade};
use crate::mesh::P3;

/// Colour as a function of height (0 to 1 on the box) or fixed.
pub enum Ink<'a> {
    Flat(Rgb),
    Height(&'a dyn Fn(f64) -> Rgb),
}
/// A vertex on the screen: x, y in pixels, depth towards the viewer; its normal, height and
/// surface coordinates (in units of drawn grid lines).
#[derive(Clone, Copy)]
pub struct Vert {
    pub at: P3,
    pub nor: P3,
    /// Direction from the vertex to the eye.
    pub eye: P3,
    pub h: f64,
    pub uv: [f64; 2],
}
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    z: Vec<f32>,
    /// Colour with premultiplied coverage.
    px: Vec<[f32; 4]>,
    pub light: P3,
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
impl Canvas {
    pub fn new(w: usize, h: usize, light: P3) -> Canvas {
        Canvas { w, h, z: vec![f32::NEG_INFINITY; w * h], px: vec![[0.0; 4]; w * h], light }
    }
    fn blend(&mut self, i: usize, c: Rgb, a: f32) {
        let p = &mut self.px[i];
        for k in 0..3 { p[k] = p[k] * (1.0 - a) + c[k] as f32 * a }
        p[3] = p[3] * (1.0 - a) + a;
    }
    /// One triangle. `grid` draws lines where a surface coordinate is whole, `line` pixels wide.
    pub fn triangle(&mut self, t: [&Vert; 3], ink: &Ink, grid: [bool; 2], line: f64, alpha: f64) {
        let [a, b, c] = t.map(|v| v.at);
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if !(area.abs() > 1e-12) { return }
        let (x0, x1) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
        let (y0, y1) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
        let (i0, i1) = ((x0 - 0.5).ceil().max(0.0) as usize, (x1 - 0.5).floor().min(self.w as f64 - 1.0));
        let (j0, j1) = ((y0 - 0.5).ceil().max(0.0) as usize, (y1 - 0.5).floor().min(self.h as f64 - 1.0));
        if i1 < 0.0 || j1 < 0.0 { return }
        // how fast each surface coordinate changes per pixel
        let rate: [f64; 2] = std::array::from_fn(|k| {
            let (p, q) = (t[1].uv[k] - t[0].uv[k], t[2].uv[k] - t[0].uv[k]);
            let gx = (p * (c[1] - a[1]) - q * (b[1] - a[1])) / area;
            let gy = (q * (b[0] - a[0]) - p * (c[0] - a[0])) / area;
            gx.hypot(gy).max(1e-12)
        });
        for j in j0..=j1 as usize {
            for i in i0..=i1 as usize {
                let (x, y) = (i as f64 + 0.5, j as f64 + 0.5);
                let v = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area;
                let w = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area;
                let u = 1.0 - v - w;
                if u < -1e-9 || v < -1e-9 || w < -1e-9 { continue }
                let mix = |p: f64, q: f64, r: f64| u * p + v * q + w * r;
                let z = mix(a[2], b[2], c[2]) as f32;
                let k = j * self.w + i;
                if z <= self.z[k] { continue }
                let m3 = |f: fn(&Vert) -> P3| -> P3 { let (p, q, r) = (f(t[0]), f(t[1]), f(t[2])); std::array::from_fn(|k| mix(p[k], q[k], r[k])) };
                let (n, e) = (m3(|v| v.nor), m3(|v| v.eye));
                let l = dot(n, n).sqrt();
                let lit = if l > 0.0 { dot(n, self.light) / l * dot(n, e).signum() } else { 0.4 };
                let mut col = match ink { Ink::Flat(c) => *c, Ink::Height(f) => f(mix(t[0].h, t[1].h, t[2].h)) };
                col = shade(col, 0.18 + 0.82 * lit.max(0.0));
                let mut dark = 0.0f64;
                for g in 0..2 {
                    if !grid[g] { continue }
                    let s = mix(t[0].uv[g], t[1].uv[g], t[2].uv[g]);
                    dark = dark.max((line * 0.5 + 0.5 - (s - s.round()).abs() / rate[g]).clamp(0.0, 1.0));
                }
                if dark > 0.0 { col = col.map(|c| (c as f64 * (1.0 - 0.32 * dark)) as u8) }
                if alpha >= 1.0 { self.z[k] = z }
                self.blend(k, col, alpha as f32);
            }
        }
    }
    /// A straight line with round ends.
    pub fn line(&mut self, a: P3, b: P3, r: f64, c: Rgb) {
        let m = |k: usize, s: f64, f: fn(f64, f64) -> f64| f(a[k], b[k]) + s * (r + 1.0);
        let (x0, x1) = (m(0, -1.0, f64::min).max(0.0) as usize, m(0, 1.0, f64::max).min(self.w as f64 - 1.0));
        let (y0, y1) = (m(1, -1.0, f64::min).max(0.0) as usize, m(1, 1.0, f64::max).min(self.h as f64 - 1.0));
        if !(x1 >= 0.0 && y1 >= 0.0) { return }
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx * dx + dy * dy;
        for j in y0..=y1 as usize {
            for i in x0..=x1 as usize {
                let (x, y) = (i as f64 + 0.5 - a[0], j as f64 + 0.5 - a[1]);
                let t = if l > 0.0 { ((x * dx + y * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
                if (x - t * dx).hypot(y - t * dy) > r { continue }
                let (k, z) = (j * self.w + i, (a[2] + (b[2] - a[2]) * t) as f32);
                if z >= self.z[k] { self.z[k] = z; self.blend(k, c, 1.0) }
            }
        }
    }
    /// Average blocks of n by n pixels down to one.
    pub fn shrink(&self, n: usize) -> (usize, usize, Vec<[u8; 4]>) {
        let (w, h) = (self.w / n, self.h / n);
        let mut out = Vec::with_capacity(w * h);
        for j in 0..h {
            for i in 0..w {
                let mut s = [0.0f32; 4];
                for y in 0..n { for x in 0..n { let p = self.px[(j * n + y) * self.w + i * n + x]; for k in 0..4 { s[k] += p[k] } } }
                let a = s[3];
                if a <= 0.0 { out.push([0; 4]); continue }
                out.push([(s[0] / a).round() as u8, (s[1] / a).round() as u8, (s[2] / a).round() as u8, (a / (n * n) as f32 * 255.0).round() as u8]);
            }
        }
        (w, h, out)
    }
}
