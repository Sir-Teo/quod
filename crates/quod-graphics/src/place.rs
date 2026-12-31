//! Names beside points and curves, where nothing else is. A picture is looked at on a phone and on a desk, and one scene has to do
//! for both, so a place counts as free only if it is free in both sizes.
use crate::scene::*;
use crate::svg::wide;

/// A name and the places that it can stand at, the best first.
pub(crate) struct Tag {
    pub text: String,
    pub spots: Vec<P2>,
    /// A thin line leads from the place to the name.
    pub far: bool,
    /// It is shown even where it covers something.
    pub must: bool,
    /// Right (1) or left (-1), below (1) or above (-1), where somebody said so.
    pub side: Option<[i8; 2]>,
    /// Half the width of the dot that it names.
    pub radius: f64,
}
impl Tag {
    pub fn new(text: impl Into<String>, spots: Vec<P2>) -> Tag {
        Tag { text: text.into(), spots, far: false, must: false, side: None, radius: 0.0 }
    }
}
/// Width and height of the drawing itself, on a phone and on a desk.
const SIZES: [P2; 2] = [[285.0, 190.0], [560.0, 330.0]];
const CELL: f64 = 4.0;
/// What is taken in a picture of this size.
struct Taken {
    size: P2,
    nx: usize,
    ny: usize,
    v: Vec<bool>,
    unit: P2,
}
impl Taken {
    fn new(f: &Scene2, size: P2) -> Taken {
        let mut size = size;
        if f.equal { let u = (size[0] / (f.x.hi - f.x.lo)).min(size[1] / (f.y.hi - f.y.lo)); size = [u * (f.x.hi - f.x.lo), u * (f.y.hi - f.y.lo)] }
        if let Some((w, h)) = f.dress.size { size = [(w - 70.0).max(40.0), (h.unwrap_or(0.62 * w) - 60.0).max(40.0)] }
        let (nx, ny) = ((size[0] / CELL).ceil() as usize + 1, (size[1] / CELL).ceil() as usize + 1);
        Taken { size, nx, ny, v: vec![false; nx * ny], unit: [size[0], size[1]] }
    }
    fn at(&self, f: &Scene2, p: P2) -> P2 {
        let k = |a: &AxisSpec, v: f64| if a.log { (v / a.lo).ln() / (a.hi / a.lo).ln() } else { (v - a.lo) / (a.hi - a.lo) };
        [k(&f.x, p[0]) * self.unit[0], (1.0 - k(&f.y, p[1])) * self.unit[1]]
    }
    fn dot(&mut self, p: P2) {
        if p[0] >= 0.0 && p[1] >= 0.0 && p[0] <= self.size[0] && p[1] <= self.size[1] { let k = (p[1] / CELL) as usize * self.nx + (p[0] / CELL) as usize; self.v[k] = true }
    }
    fn line(&mut self, a: P2, b: P2) {
        let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / 3.0).min(400.0) as usize + 1;
        for k in 0..=n { let t = k as f64 / n as f64; self.dot([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]) }
    }
    /// How many cells of this box are taken, and how far it hangs out of the picture.
    fn cost(&self, b: [f64; 4]) -> f64 {
        let out = (-b[0]).max(0.0) + (b[1] - self.size[0]).max(0.0) + (-b[2]).max(0.0) + (b[3] - self.size[1]).max(0.0);
        let c = |v: f64, n: usize| ((v / CELL).max(0.0) as usize).min(n - 1);
        let mut s = 40.0 * out;
        for j in c(b[2], self.ny)..=c(b[3], self.ny) { for i in c(b[0], self.nx)..=c(b[1], self.nx) { s += f64::from(self.v[j * self.nx + i]) } }
        s
    }
    fn fill(&mut self, b: [f64; 4]) {
        let c = |v: f64, n: usize| ((v / CELL).max(0.0) as usize).min(n - 1);
        for j in c(b[2], self.ny)..=c(b[3], self.ny) { for i in c(b[0], self.nx)..=c(b[1], self.nx) { self.v[j * self.nx + i] = true } }
    }
}
/// The box of a text whose place is at these pixels.
fn frame(at: P2, text: &str, anchor: i8, look: &Look) -> [f64; 4] {
    let s = look.px(0.0);
    let (w, x, y) = (wide(text, s), at[0] + look.shift[0], at[1] + look.shift[1]);
    let l = match anchor { 1 => x, 0 => x - w / 2.0, _ => x - w };
    [l, l + w, y - 0.5 * s, y + 0.5 * s]
}
/// Puts names into a picture whose curves and points are there already. Returns those that found no room.
pub(crate) fn place(f: &mut Scene2, tags: Vec<Tag>) -> Vec<String> {
    let mut maps: Vec<Taken> = SIZES.map(|s| Taken::new(f, s)).into();
    for m in &mut maps {
        for i in &f.items {
            let mut run = |p: &[P2], close: bool| {
                let q: Vec<P2> = p.iter().map(|p| m.at(f, *p)).collect();
                for w in q.windows(2) { if w.iter().flatten().all(|x| x.is_finite() && x.abs() < 1e5) { m.line(w[0], w[1]) } }
                if let (true, [a, .., b]) = (close, &q[..]) { m.line(*b, *a) }
            };
            match i {
                Item::Lines { paths, .. } => paths.iter().for_each(|p| run(p, false)),
                Item::Area { loops, .. } => loops.iter().for_each(|p| run(p, true)),
                Item::Arrow { path, .. } => run(path, false),
                Item::Dots { pts, size, .. } => for p in pts { let c = m.at(f, *p); m.fill_dot(c, *size) },
                Item::Text { at, text, anchor, look, .. } => { let b = frame(m.at(f, *at), text, *anchor, look); m.fill(b) }
                _ => {}
            }
        }
    }
    // The special points of curves have dots, and usually their numbers beside them
    for m in &mut maps { for p in &f.features { let c = m.at(f, [p.x, p.y]); if f.features.len() <= 14 { m.fill_box(c, 24.0, 9.0) } else { m.fill_dot(c, 4.0) } } }
    let mut lost = vec![];
    let mut leads: Vec<Vec<P2>> = vec![];
    for t in tags {
        // Where the name can stand around its place: anchor and pixels
        let way = |v: f64| if v == 0.0 { 0.0 } else { v.signum() };
        let near = [(1i8, 9.0, 0.0), (-1, -9.0, 0.0), (0, 0.0, -15.0), (0, 0.0, 15.0), (1, 6.0, -12.0), (1, 6.0, 12.0), (-1, -6.0, -12.0), (-1, -6.0, 12.0)];
        let r = t.radius;
        let near: Vec<(i8, f64, f64)> = if r > 6.0 { [(0, 0.0, 0.0)].into_iter().filter(|_| wide(&t.text, 14.0) < 1.8 * r).chain(near.iter().map(|n| (n.0, n.1 + r * way(n.1) * if n.2 != 0.0 { 0.6 } else { 0.8 }, n.2 + r * way(n.2) * if n.1 != 0.0 { 0.5 } else { 0.9 }))).collect() } else { near.to_vec() };
        let mut best: Option<(f64, P2, i8, Look, Option<P2>)> = None;
        for (k, p) in t.spots.iter().enumerate() {
            if !p.iter().all(|x| x.is_finite()) { continue }
            let tries: Vec<(P2, i8, Look)> = if t.far {
                let (w, h) = (f.x.hi - f.x.lo, f.y.hi - f.y.lo);
                let go = |a: &AxisSpec, v: f64, by: f64, all: f64| if a.log { v * (a.hi / a.lo).powf(by) } else { v + by * all };
                [0.1, 0.17, 0.25].into_iter().flat_map(|r| [[1.0, -1.0], [-1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [0.0, -1.3], [0.0, 1.3], [1.4, 0.0], [-1.4, 0.0]].map(|d: P2| (d, r))).filter(|(d, _)| t.side.is_none_or(|s| (s[0] == 0 || d[0] * s[0] as f64 > 0.0) && (s[1] == 0 || d[1] * s[1] as f64 > 0.0)))
                    .map(|(d, r)| ([go(&f.x, p[0], 0.7 * r * d[0], w), go(&f.y, p[1], -r * d[1], h)], if d[0] > 0.0 { 1 } else if d[0] < 0.0 { -1 } else { 0 }, Look { shift: if d[0] != 0.0 { [4.0 * d[0].signum(), 0.0] } else { [0.0, 10.0 * d[1].signum()] }, ..Look::default() })).collect()
            } else {
                near.iter().filter(|n| t.side.is_none_or(|s| (s[0] == 0 || n.1 * s[0] as f64 > 0.0) && (s[1] == 0 || n.2 * s[1] as f64 > 0.0))).map(|n| (*p, n.0, Look { shift: [n.1, n.2], ..Look::default() })).collect()
            };
            for (j, (q, anchor, look)) in tries.into_iter().enumerate() {
                let mut c = 0.02 * j as f64 + 0.1 * k as f64;
                for m in &maps {
                    let (a, b) = (m.at(f, *p), m.at(f, q));
                    let mut w = frame(b, &t.text, anchor, &look);
                    // A little air
                    (w[0], w[1]) = (w[0] - 1.0, w[1] + 1.0);
                    // In the middle of its own dot a name covers nothing else
                    c += if r > 6.0 && look.shift == [0.0; 2] { 0.0 } else { m.cost(w) };
                    // The line may leave its own curve, and is better alone after that
                    if t.far { for s in 4..=10 { let s = s as f64 / 10.0; let r = [a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]; c += 0.6 * m.cost([r[0], r[0], r[1], r[1]]) } }
                }
                if best.as_ref().is_none_or(|b| c < b.0) { best = Some((c, q, anchor, look, t.far.then_some(*p))) }
            }
            if best.as_ref().is_some_and(|b| b.0 < 1.0) { break }
        }
        let Some((c, at, anchor, look, from)) = best else { lost.push(t.text); continue };
        if c >= 6.0 && !t.must { lost.push(t.text); continue }
        for m in &mut maps {
            let b = frame(m.at(f, at), &t.text, anchor, &look);
            m.fill(b);
            if let Some(p) = from { let (p, q) = (m.at(f, p), m.at(f, at)); m.line(p, q) }
        }
        if let Some(p) = from { leads.push(vec![p, at]) }
        f.items.push(Item::Text { at, text: t.text, anchor, paint: Paint::Ink, look });
    }
    if !leads.is_empty() { f.items.push(Item::Lines { style: Style { paint: Paint::Dim, width: 1.0, dash: Dash::Solid, alpha: 1.0 }, paths: leads }) }
    lost
}
impl Taken {
    fn fill_box(&mut self, c: P2, w: f64, h: f64) {
        if c.iter().all(|x| x.is_finite() && x.abs() < 1e5) && c[0] >= 0.0 && c[1] >= 0.0 && c[0] <= self.size[0] && c[1] <= self.size[1] { self.fill([c[0] - w, c[0] + w, c[1] - h, c[1] + h]) }
    }
    fn fill_dot(&mut self, c: P2, r: f64) {
        if c.iter().all(|x| x.is_finite() && x.abs() < 1e5) && c[0] > -r && c[1] > -r && c[0] < self.size[0] + r && c[1] < self.size[1] + r { self.fill([c[0] - r, c[0] + r, c[1] - r, c[1] + r]) }
    }
}
/// Places along a curve for its name: near the right end first, then towards the middle, then the left; where the other curves are
/// far away before where they are close.
pub(crate) fn along(f: &Scene2, own: usize) -> Vec<P2> {
    let of = |k: usize| -> Vec<P2> { f.items.iter().filter_map(|i| match i { Item::Lines { style, paths } if style.paint == Paint::Series(k) => Some(paths.concat()), Item::Dots { style, pts, .. } if style.paint == Paint::Series(k) => Some(pts.clone()), _ => None }).flatten().filter(|p| p[0] >= f.x.lo && p[0] <= f.x.hi && p[1] >= f.y.lo && p[1] <= f.y.hi).collect() };
    let mine = of(own);
    if mine.is_empty() { return vec![] }
    let m = Taken::new(f, SIZES[0]);
    let top = f.items.iter().flat_map(crate::options::series).max().unwrap_or(0).min(16);
    let other: Vec<P2> = (0..=top).filter(|k| *k != own).flat_map(of).map(|p| m.at(f, p)).collect();
    let n = mine.len();
    let step = (other.len() / 600).max(1);
    let mut v: Vec<(bool, P2)> = [0.97, 0.9, 0.82, 0.74, 0.66, 0.5, 0.58, 0.34, 0.42, 0.18, 0.26, 0.1, 0.03, 1.0, 0.0].iter().map(|t| {
        let p = mine[((n - 1) as f64 * t).round() as usize];
        let q = m.at(f, p);
        (other.iter().step_by(step).any(|o| (o[0] - q[0]).hypot(o[1] - q[1]) < 24.0), p)
    }).collect();
    v.sort_by_key(|v| v.0);
    v.into_iter().map(|v| v.1).collect()
}
