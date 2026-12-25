//! Maps, drawn from outlines. A country, a continent or a way is shown on Lambert's azimuthal projection, the whole Earth on
//! Equal Earth (Šavrič, Patterson, Jenny 2018): on both a square kilometre is equally large everywhere.
use crate::geodesic::P;
use crate::shapes::{all, Country, Line};
use quod_area::draw::Picture;
use quod_area::Say;
use quod_expr::Expr;
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub enum View { Around(P), World }
/// The square root of three, halved.
const M: f64 = 0.866_025_403_784_438_6;
impl View {
    /// Longitude and latitude to kilometres on the paper; nothing for what lies behind the picture.
    pub fn at(self, p: P) -> Option<P> {
        const R: f64 = 6371.0072;
        let (l, b) = (p[0].to_radians(), p[1].to_radians());
        match self {
            View::Around([lat, lon]) => {
                let (s, c) = lat.to_radians().sin_cos();
                let d = l - lon.to_radians();
                let z = s * b.sin() + c * b.cos() * d.cos();
                if z < -0.9 { return None }
                let k = R * (2.0 / (1.0 + z)).sqrt();
                Some([k * b.cos() * d.sin(), k * (c * b.sin() - s * b.cos() * d.cos())])
            }
            View::World => {
                let t = (M * b.sin()).asin();
                let (t2, a) = (t * t, [1.340_264, -0.081_106, 0.000_893, 0.003_796]);
                let t6 = t2 * t2 * t2;
                let x = l * t.cos() / (M * (a[0] + 3.0 * a[1] * t2 + t6 * (7.0 * a[2] + 9.0 * a[3] * t2)));
                Some([R * x, R * t * (a[0] + a[1] * t2 + t6 * (a[2] + a[3] * t2))])
            }
        }
    }
    /// A line on the paper. A long straight piece of a border bends there, so it gets places in between.
    fn path(self, l: &[P]) -> Vec<Option<P>> {
        let mut out = vec![];
        for (k, p) in l.iter().enumerate() {
            if k > 0 {
                let q = l[k - 1];
                let n = ((p[0] - q[0]).abs().max((p[1] - q[1]).abs()) / 2.0).ceil().min(200.0) as usize;
                for i in 1..n { let f = i as f64 / n as f64; out.push(self.at([q[0] + f * (p[0] - q[0]), q[1] + f * (p[1] - q[1])])) }
            }
            out.push(self.at(*p));
        }
        out
    }
}
pub struct Map {
    view: View,
    x: P,
    y: P,
    picture: Picture,
    /// Kilometres of a point of the screen, at the width that a picture has there.
    dot: f64,
    taken: Vec<[f64; 4]>,
}
/// Width of the picture on the screen, for which names are placed.
const WIDE: f64 = 400.0;
impl Map {
    /// The part of the paper that holds these places, with room around.
    pub fn new(view: View, places: &[P], room: f64) -> Map {
        let p: Vec<P> = places.iter().filter_map(|p| view.at(*p)).collect();
        let ends = |k: usize| (p.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min), p.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max));
        let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
        let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let (mut w, mut h) = ((x1 - x0) * room, (y1 - y0) * room);
        w = w.max(60.0).max(h / 1.15);
        h = h.max(w * 0.62);
        Map::framed(view, [mx, my], w, h)
    }
    pub fn framed(view: View, m: P, w: f64, h: f64) -> Map {
        let (x, y) = ([m[0] - w / 2.0, m[0] + w / 2.0], [m[1] - h / 2.0, m[1] + h / 2.0]);
        let mut picture = Picture::new(x, y);
        if let View::Around(_) = view { picture = picture.area([[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]], "tint1") }
        Map { view, x, y, picture, dot: w / WIDE, taken: vec![] }
    }
    pub fn world() -> Map {
        let (w, h) = (2.0 * 17243.96, 2.0 * 8392.93);
        let mut m = Map::framed(View::World, [0.0, 0.0], w * 1.01, h * 1.01);
        let side = |l: f64| (0..=36).map(move |k| [l, f64::from(k) * 5.0 - 90.0]);
        let edge: Vec<P> = side(-179.999).chain(side(179.999).rev()).filter_map(|p| m.view.at(p)).collect();
        m.picture = m.picture.area(edge, "tint1");
        m
    }
    fn holds(&self, p: P) -> bool {
        p[0] >= self.x[0] && p[0] <= self.x[1] && p[1] >= self.y[0] && p[1] <= self.y[1]
    }
    pub fn sees(&self, p: P) -> bool {
        self.view.at([p[1], p[0]]).is_some_and(|p| self.holds(p))
    }
    /// Leaves out places that fall on the same point of the screen.
    fn thin(&self, l: Vec<P>) -> Vec<P> {
        let mut out: Vec<P> = vec![];
        let n = l.len();
        for (k, p) in l.into_iter().enumerate() {
            if k == 0 || k + 1 == n || out.last().is_some_and(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > 1.2 * self.dot) { out.push(p) }
        }
        out
    }
    /// What is inside the frame of a filled shape, cut side after side (Sutherland and Hodgman).
    fn cut(&self, l: &[P]) -> Vec<P> {
        let mut v: Vec<P> = self.view.path(l).into_iter().flatten().collect();
        for (k, at, keep) in [(0, self.x[0], 1.0), (0, self.x[1], -1.0), (1, self.y[0], 1.0), (1, self.y[1], -1.0)] {
            let mut out = Vec::with_capacity(v.len());
            for i in 0..v.len() {
                let (a, b) = (v[(i + v.len() - 1) % v.len()], v[i]);
                let (ia, ib) = ((a[k] - at) * keep >= 0.0, (b[k] - at) * keep >= 0.0);
                if ia != ib { let f = (at - a[k]) / (b[k] - a[k]); let mut p = [a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1])]; p[k] = at; out.push(p) }
                if ib { out.push(b) }
            }
            v = out;
        }
        self.thin(v)
    }
    /// An island smaller than two points of the screen. Thousands of them would be most of the picture and nobody would see one.
    fn speck(&self, l: &[P]) -> bool {
        let e = ends(l);
        (e[1] - e[0]).max(e[3] - e[2]) < 2.0 * self.dot
    }
    fn fill(&mut self, l: &[P], colour: &str) {
        let v = self.cut(l);
        if v.len() > 2 && !self.speck(&v) { self.draw(|p| p.area(v, colour)) }
    }
    fn draw(&mut self, f: impl FnOnce(Picture) -> Picture) {
        let p = std::mem::replace(&mut self.picture, Picture::new([0.0, 1.0], [0.0, 1.0]));
        self.picture = f(p);
    }
    /// A line, cut where it leaves the frame. The seam at 180 degrees is no coast.
    pub fn line(&mut self, l: &[P], colour: &str, width: f64) {
        let mut piece: Vec<P> = vec![];
        let mut all = vec![];
        let mut last: Option<P> = None;
        for w in l.windows(2) {
            let seam = w.iter().all(|p| p[0].abs() > 179.99) || w.iter().all(|p| p[1] < -89.9);
            let far = matches!(self.view, View::World) && (w[0][0] - w[1][0]).abs() > 180.0;
            let v = if seam || far { vec![None] } else { self.view.path(w) };
            for p in v {
                let (a, b) = (last, p);
                last = p;
                let Some(b) = b else { if piece.len() > 1 { all.push(std::mem::take(&mut piece)) } else { piece.clear() } continue };
                if piece.last() == Some(&b) { continue }
                match (a.filter(|a| self.holds(*a)), self.holds(b)) {
                    (_, true) if piece.is_empty() => { if let Some(a) = a.filter(|a| *a != b) { piece.push(self.edge(b, a)) } piece.push(b) }
                    (_, true) => piece.push(b),
                    (Some(a), false) => { piece.push(self.edge(a, b)); all.push(std::mem::take(&mut piece)) }
                    _ => piece.clear(),
                }
            }
        }
        if piece.len() > 1 { all.push(piece) }
        for v in all { let v = self.thin(v); let round = v.len() > 2 && v[0] == v[v.len() - 1]; if v.len() > 1 && !(round && self.speck(&v)) { self.draw(|p| p.line(v, colour, width)) } }
    }
    /// Where the way from an inner to an outer place meets the frame.
    fn edge(&self, a: P, b: P) -> P {
        let mut f: f64 = 1.0;
        for (k, r) in [(0, self.x), (1, self.y)] { for at in r { let t = (at - a[k]) / (b[k] - a[k]); if t.is_finite() && t >= 0.0 && ((b[k] > r[1] && at == r[1]) || (b[k] < r[0] && at == r[0])) { f = f.min(t) } } }
        [a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1])]
    }
    /// Slanted lines through a shape: what several countries claim has the colour of none of them.
    fn hatch(&mut self, l: &[P]) {
        let v = self.cut(l);
        if v.len() < 3 { return }
        let step = 6.0 * self.dot;
        self.draw(|p| p.area(v.iter().copied(), "faint"));
        let u = |p: &P| p[0] - p[1];
        let (lo, hi) = v.iter().map(u).fold((f64::INFINITY, f64::NEG_INFINITY), |a, x| (a.0.min(x), a.1.max(x)));
        let mut c = (lo / step).ceil() * step;
        while c < hi {
            let mut at: Vec<P> = (0..v.len()).filter_map(|k| { let (a, b) = (v[k], v[(k + 1) % v.len()]); let (p, q) = (u(&a), u(&b)); ((p > c) != (q > c)).then(|| { let f = (c - p) / (q - p); [a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1])] }) }).collect();
            at.sort_by(|a, b| a[0].total_cmp(&b[0]));
            for w in at.chunks(2) { if let [a, b] = w { let (a, b) = (*a, *b); self.draw(|p| p.line([a, b], "dim", 0.8)) } }
            c += step;
        }
    }
    /// Land with its borders, lakes, rivers up to a rank, and what is disputed. Gives the notes about the last.
    pub fn land(&mut self, colour: &dyn Fn(usize, &Country) -> &'static str, rivers: u8) -> Vec<String> {
        let s = all();
        // A country inside another one is smaller, and is drawn on top of it
        let wide = |k: &usize| { let e = ends(s.countries[*k].rings.iter().flat_map(|r| &r.line)); ((e[1] - e[0]) * (e[3] - e[2]) * 1e4) as i64 };
        let mut order: Vec<usize> = (0..s.countries.len()).collect();
        order.sort_by_key(|k| std::cmp::Reverse(wide(k)));
        for k in order { let c = &s.countries[k]; for r in c.rings.iter().filter(|r| !r.hole) { self.fill(&r.line, colour(k, c)) } }
        let mut notes = vec![];
        for d in &s.disputed {
            let n = d.rings.iter().filter(|r| r.iter().any(|p| self.view.at(*p).is_some_and(|p| self.holds(p)))).count();
            if n == 0 { continue }
            for r in &d.rings { self.hatch(r) }
            // What is too small to be seen is not spoken of
            let e = ends(d.rings.iter().flatten());
            if (e[1] - e[0]).max(e[3] - e[2]) * 111.0 > 7.0 * self.dot { notes.push(format!("{}, {}", d.name, d.note)) }
        }
        let small = 3.0 * self.dot;
        for w in &s.lakes { for r in &w.lines { let v = self.cut(r); if v.iter().any(|p| (p[0] - v[0][0]).hypot(p[1] - v[0][1]) > small) { self.draw(|p| p.area(v, "tint1")) } } }
        for w in s.rivers.iter().filter(|w| w.rank <= rivers) { for r in &w.lines { self.line(r, "series1", 0.7) } }
        for c in &s.coasts { self.line(c, "dim", 0.6) }
        for (b, _) in &s.borders { self.line(b, "dim", 0.9) }
        notes
    }
    pub fn river(&mut self, course: &[&Line]) {
        for l in course { self.line(l, "series1", 2.4) }
    }
    /// The name of a country in its middle, if the country is not much smaller than its name. A name pushed aside would stand on another country.
    pub fn country(&mut self, c: &Country, colour: &str) -> bool {
        let (pieces, need) = (body(c).0, self.width(c.name));
        let wide = |e: [f64; 4]| (e[1] - e[0]) * 111.2 * c.label[1].to_radians().cos();
        // Saint Helena reaches far, but it is three dots
        pieces.first().is_some_and(|l| wide(ends(l.iter())) > 0.1 * need) && wide(ends(pieces.into_iter().flatten())) > 0.45 * need && self.name([c.label[1], c.label[0]], c.name, colour, false)
    }
    fn width(&self, text: &str) -> f64 {
        text.chars().map(|c| if "il.,' ftjIr".contains(c) { 4.6 } else if c.is_uppercase() || "mw".contains(c) { 11.0 } else { 7.6 }).sum::<f64>() * self.dot
    }
    /// A name, if there is room for it: above, below, or beside the place. Everything inside the frame.
    pub fn name(&mut self, p: P, text: &str, colour: &str, beside: bool) -> bool {
        let Some(at) = self.view.at([p[1], p[0]]).filter(|p| self.holds(*p)) else { return false };
        let (w, h) = (self.width(text), 15.0 * self.dot);
        let gap = 6.0 * self.dot;
        let tries: Vec<(P, i64)> = if beside { vec![([at[0] + gap, at[1] - h * 0.32], 1), ([at[0] - gap, at[1] - h * 0.32], -1), ([at[0], at[1] + gap], 0), ([at[0], at[1] - gap - h * 0.7], 0)] } else { [0.0, 0.5, -0.5].map(|k| ([at[0], at[1] - h * 0.32 + k * h], 0)).to_vec() };
        for (q, side) in tries {
            let x0 = match side { 1 => q[0], -1 => q[0] - w, _ => q[0] - w / 2.0 };
            let b = [x0, x0 + w, q[1] - h * 0.25, q[1] + h * 0.8];
            if b[0] < self.x[0] || b[1] > self.x[1] || b[2] < self.y[0] || b[3] > self.y[1] || self.taken.iter().any(|t| b[0] < t[1] && b[1] > t[0] && b[2] < t[3] && b[3] > t[2]) { continue }
            self.taken.push(b);
            self.draw(|p| p.text(q, text, colour, side));
            return true;
        }
        false
    }
    /// A town: a dot and its name. Without room for the name there is no dot either, unless it is wanted.
    pub fn town(&mut self, p: P, text: &str, r: f64, colour: &str, wanted: bool) {
        let Some(at) = self.view.at([p[1], p[0]]).filter(|p| self.holds(*p)) else { return };
        let r = r * self.dot;
        let own = [at[0] - r, at[0] + r, at[1] - r, at[1] + r];
        if !wanted && self.taken.iter().any(|t| own[0] < t[1] && own[1] > t[0] && own[2] < t[3] && own[3] > t[2]) { return }
        if self.name(p, text, "ink", true) || wanted { self.taken.push(own); self.draw(|p| p.disc(at, r, colour)) }
    }
    pub fn done(self, say: impl Into<Say>) -> Expr {
        self.picture.say(say).done()
    }
}
/// The first and last longitude, the first and last latitude.
pub fn ends<'a>(l: impl IntoIterator<Item = &'a P>) -> [f64; 4] {
    l.into_iter().fold([f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY], |a, p| [a[0].min(p[0]), a[1].max(p[0]), a[2].min(p[1]), a[3].max(p[1])])
}
/// Colours for countries, so that no two with a border have the same one, as far as three colours go.
pub fn colours() -> HashMap<usize, &'static str> {
    let s = all();
    let mut beside: HashMap<usize, Vec<usize>> = HashMap::new();
    for (_, [a, b]) in &s.borders { beside.entry(*a).or_default().push(*b); beside.entry(*b).or_default().push(*a) }
    let mut order: Vec<usize> = (0..s.countries.len()).collect();
    order.sort_by_key(|k| std::cmp::Reverse(beside.get(k).map_or(0, |v| { let mut v = v.clone(); v.sort_unstable(); v.dedup(); v.len() })));
    let mut out: HashMap<usize, &'static str> = HashMap::new();
    for k in order {
        let used = |c: &str| beside.get(&k).map_or(0, |v| v.iter().filter(|b| out.get(b) == Some(&c)).count());
        let c = ["tint2", "tint3", "tint4", "ground"].into_iter().min_by_key(|c| used(c)).unwrap_or("ground");
        out.insert(k, c);
    }
    out
}
/// The part of a country that a map of it shows: its largest piece and what lies near or is large as well. True if something
/// was left out.
pub fn body(c: &Country) -> (Vec<&Line>, bool) {
    let size = |l: &Line| { let m = l.iter().map(|p| p[1]).sum::<f64>() / l.len().max(1) as f64; (0..l.len()).map(|k| { let (a, b) = (l[k], l[(k + 1) % l.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>().abs() / 2.0 * m.to_radians().cos() };
    let mut v: Vec<(&Line, f64)> = c.rings.iter().filter(|r| !r.hole).map(|r| (&r.line, size(&r.line))).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    let Some((mut b, main)) = v.first().map(|x| (ends(x.0.iter()), x.1)) else { return (vec![], false) };
    let mut out = vec![v[0].0];
    let (mut left, mut more) = (v[1..].to_vec(), true);
    while more {
        more = false;
        left.retain(|(l, a)| {
            let e = ends(l.iter());
            let c = b[2].max(-89.0).to_radians().cos().max(0.2);
            // Alaska and the Chukchi Peninsula lie on the other side of the seam
            let round = if (e[0] - b[1]).abs() > 300.0 || (b[0] - e[1]).abs() > 300.0 { 360.0 } else { 0.0 };
            let gap = ((e[0] - b[1]).max(b[0] - e[1]) - round).max(0.0) * c;
            let gap = gap.hypot((e[2] - b[3]).max(b[2] - e[3]).max(0.0));
            let wide = ((b[1] - b[0]) * c).hypot(b[3] - b[2]);
            let near = gap < 0.25 * wide.min(40.0) || *a > 0.3 * main;
            if near { out.push(l); more = true; if round == 0.0 { b = [b[0].min(e[0]), b[1].max(e[1]), b[2].min(e[2]), b[3].max(e[3])] } }
            !near
        });
    }
    let lost: f64 = left.iter().map(|x| x.1).sum();
    (out, lost > 0.004 * main)
}
/// The middle of lines on the globe, `[latitude, longitude]`, from their directions in space.
pub fn middle(l: &[&Line]) -> P {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in l.iter().flat_map(|l| l.iter()) {
        let ((s, c), (a, b)) = (p[1].to_radians().sin_cos(), p[0].to_radians().sin_cos());
        for (k, x) in [c * b, c * a, s].into_iter().enumerate() { lo[k] = lo[k].min(x); hi[k] = hi[k].max(x) }
    }
    let m = [0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0);
    [m[2].atan2(m[0].hypot(m[1])).to_degrees(), m[1].atan2(m[0]).to_degrees()]
}
