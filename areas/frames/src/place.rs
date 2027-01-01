//! Where the words of a picture stand, so that none lies on another and as few as possible on a line.
use quod_area::draw::Picture;

type P = [f64; 2];
/// A picture is 400 points wide and its letters are 15 points high, in the book and on a phone alike.
const WIDE: f64 = 400.0;

pub struct Words {
    /// Points of the page for each unit of the picture.
    zoom: f64,
    page: [P; 2],
    /// Filled places: middle and half the width and height.
    boxes: Vec<(P, P)>,
    lines: Vec<(P, P, f64)>,
    /// The word, its colour, the places for it, and the cost at which it is better left out.
    todo: Vec<(String, &'static str, Vec<P>, f64)>,
}
impl Words {
    pub fn new(x: P, y: P) -> Words {
        Words { zoom: WIDE / (x[1] - x[0]), page: [x, y], boxes: vec![], lines: vec![], todo: vec![] }
    }
    /// A line that words should keep off; `cost` is how much it matters.
    pub fn line(&mut self, p: &[P], cost: f64) {
        for w in p.windows(2) { self.lines.push((w[0], w[1], cost)) }
    }
    /// A word with the point that it speaks about and the sides where it would stand best, as directions.
    pub fn say(&mut self, t: String, colour: &'static str, of: P, sides: &[P]) {
        let h = self.half(&t);
        let mut v = vec![];
        for far in [1.0, 2.0, 4.0, 7.0] { for s in sides {
            // So far off that the box just touches the point, and a gap of five points
            let l = s[0].hypot(s[1]).max(1e-9);
            let u = [s[0] / l, s[1] / l];
            let reach = (h[0] / u[0].abs().max(1e-9)).min(h[1] / u[1].abs().max(1e-9)) + 5.0 * far / self.zoom;
            v.push([of[0] + u[0] * reach, of[1] + u[1] * reach]);
        } }
        self.todo.push((t, colour, v, f64::MAX));
    }
    /// A word about a whole line: beside its middle, or nearer to one of its ends.
    pub fn along(&mut self, t: String, colour: &'static str, p: P, q: P, sides: &[P]) {
        let first = self.todo.len();
        for part in [0.5, 0.58, 0.42, 0.66, 0.34, 0.74, 0.26] { self.say(t.clone(), colour, [p[0] + part * (q[0] - p[0]), p[1] + part * (q[1] - p[1])], sides) }
        let more: Vec<_> = self.todo.drain(first..).collect();
        let n = sides.len();
        // All places nearest to the line before those further off; on another line or far from its own, a number would be
        // read as that of a wrong bar
        let tries = (0..2).flat_map(|far| more.iter().flat_map(move |m| m.2[far * n..(far + 1) * n].to_vec())).collect();
        self.todo.push((t, colour, tries, 30.0));
    }
    fn half(&self, t: &str) -> P {
        [0.5 * (7.3 * t.chars().count() as f64 + 5.0) / self.zoom, 7.0 / self.zoom]
    }
    fn cost(&self, c: P, h: P) -> f64 {
        let mut s = 0.0;
        for (p, q) in &self.boxes {
            let (x, y) = (h[0] + q[0] - (c[0] - p[0]).abs(), h[1] + q[1] - (c[1] - p[1]).abs());
            if x > 0.0 && y > 0.0 { s += 40.0 + 400.0 * x * y * self.zoom * self.zoom / 1000.0 }
        }
        for (k, r) in self.page.iter().enumerate() { s += 30.0 * self.zoom * ((c[k] + h[k] - r[1]).max(0.0) + (r[0] - c[k] + h[k]).max(0.0)) }
        for (a, b, cost) in &self.lines {
            // How much of the line lies in the box
            let d = [b[0] - a[0], b[1] - a[1]];
            let (mut from, mut to) = (0.0f64, 1.0f64);
            for k in 0..2 {
                let (lo, hi) = (c[k] - h[k] - a[k], c[k] + h[k] - a[k]);
                if d[k].abs() < 1e-12 { if lo > 0.0 || hi < 0.0 { to = -1.0 } } else { let (u, v) = (lo / d[k], hi / d[k]); from = from.max(u.min(v)); to = to.min(u.max(v)) }
            }
            if to > from { s += cost * (1.0 + (to - from) * d[0].hypot(d[1]) * self.zoom / 20.0) }
        }
        s
    }
    /// Where each word goes, the first ones first, each in its cheapest place; nowhere if it would lie on another or cost
    /// more than it may.
    fn settle(&mut self) -> Vec<(String, &'static str, Option<P>)> {
        std::mem::take(&mut self.todo).into_iter().map(|(t, colour, tries, most)| {
            let h = self.half(&t);
            let best = tries.iter().enumerate().map(|(k, c)| (self.cost(*c, h) + 0.12 * k as f64, *c)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|b| b.0 < most).map(|b| b.1);
            let on = |a: P, b: P, g: P| (0..2).all(|k| (a[k] - b[k]).abs() < h[k] + g[k] - 2.0 / self.zoom);
            let c = best.filter(|c| !self.boxes.iter().any(|(p, q)| on(*c, *p, *q)));
            if let Some(c) = c { self.boxes.push((c, h)) }
            (t, colour, c)
        }).collect()
    }
    /// The picture with all its words, and how many found no place.
    pub fn done(mut self, mut d: Picture) -> (Picture, usize) {
        let mut out = 0;
        for (t, colour, c) in self.settle() {
            // A word stands on its line, five points under its middle
            match c { Some(c) => d = d.text([c[0], c[1] - 5.0 / self.zoom], t, colour, 0), None => out += 1 }
        }
        (d, out)
    }
}
/// What is said when words were left out.
pub fn missing(cx: &mut quod_area::Cx, n: usize) {
    if n > 0 { cx.note(quod_area::say!("{n} numbers or names have no room in this picture. The list of all forces has them", n = n)) }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Eight words about one point, and about two near ones: most have a place, and none lies on another.
    #[test]
    fn words_keep_apart() {
        let round: Vec<P> = (0..12).map(|k| { let t = k as f64 * std::f64::consts::TAU / 12.0; [t.cos(), t.sin()] }).collect();
        for near in [0.0, 0.05, 0.2] {
            let mut w = Words::new([-1.0, 1.0], [-1.0, 1.0]);
            for k in 0..8 { w.say(format!("{k}2.5 kN"), "ink", [near * (k % 2) as f64, 0.0], &round) }
            let v: Vec<P> = w.settle().into_iter().filter_map(|t| t.2).collect();
            assert!(v.len() > 5, "{near}: {}", v.len());
            let h = w.half("02.5 kN");
            for i in 0..v.len() { for j in 0..i { assert!((0..2).any(|k| (v[i][k] - v[j][k]).abs() > 2.0 * h[k] - 2.1 / w.zoom), "{near} {i} {j}") } }
        }
    }
}
