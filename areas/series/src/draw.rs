//! The frame of every picture of this area: a grid, figures beside it, times below, and a line that stops at a gap.
use crate::read::Data;
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_expr::Expr;

/// Round numbers from `lo` to `hi`.
fn marks(lo: f64, hi: f64) -> Vec<f64> {
    let t = 10f64.powf(((hi - lo) / 5.0).log10().floor());
    let s = [1.0, 2.0, 5.0, 10.0].map(|k| k * t).into_iter().find(|s| (hi - lo) / s <= 6.0).unwrap_or(hi - lo);
    ((lo / s).ceil() as i64..=(hi / s).floor() as i64).map(|k| k as f64 * s).collect()
}
pub struct Frame {
    pub p: Picture,
    pub x: [f64; 2],
    pub y: [f64; 2],
}
impl Frame {
    /// Around these times and values, with some room.
    pub fn new(x: [f64; 2], values: impl Iterator<Item = f64>, time: &dyn Fn(f64) -> String) -> Frame {
        let (lo, hi) = values.filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |a, v| (a.0.min(v), a.1.max(v)));
        let r = if hi > lo { 0.05 * (hi - lo) } else { 0.5 * hi.abs().max(1.0) };
        let (y, w) = ([lo - r, hi + r], x[1] - x[0]);
        let h = y[1] - y[0];
        let mut p = Picture::new([x[0] - 0.14 * w, x[1] + 0.03 * w], [y[0] - 0.13 * h, y[1] + 0.05 * h]).option("stretch", Expr::bool(true));
        for m in marks(y[0], y[1]) { p = p.line([[x[0], m], [x[1], m]], "faint", 1.0).text([x[0] - 0.015 * w, m - 0.015 * h], figure(m), "dim", -1); }
        for m in marks(x[0], x[1]) { p = p.text([m, y[0] - 0.09 * h], time(m), "dim", 0); }
        Frame { p, x, y }
    }
    pub fn line(mut self, q: &[[f64; 2]], colour: &str, width: f64) -> Frame {
        for part in q.split(|q| q[1].is_nan()) {
            if part.len() > 1 { self.p = self.p.line(part.iter().copied(), colour, width); }
        }
        self
    }
    pub fn dots(mut self, q: &[[f64; 2]], colour: &str) -> Frame {
        // Several hundred of them would be one band
        if q.len() <= 200 { for q in q.iter().filter(|q| !q[1].is_nan()) { self.p = self.p.disc(*q, 0.006 * (self.x[1] - self.x[0]), colour); } }
        self
    }
    /// Between two lines.
    pub fn band(mut self, low: &[[f64; 2]], high: &[[f64; 2]], colour: &str) -> Frame {
        self.p = self.p.area(low.iter().chain(high.iter().rev()).copied(), colour);
        self
    }
    /// A name in the colour of its line, one below the other from the top.
    pub fn name(mut self, row: usize, text: &str, colour: &str) -> Frame {
        let (w, h) = (self.x[1] - self.x[0], self.y[1] - self.y[0]);
        self.p = self.p.text([self.x[0] + 0.02 * w, self.y[1] - (0.02 + 0.065 * row as f64) * h], text, colour, 1);
        self
    }
}
/// The values of a series as points of a picture, gaps and all.
pub fn track(d: &Data, v: &[f64]) -> Vec<[f64; 2]> {
    d.t.iter().zip(v).map(|(t, v)| [*t, *v]).collect()
}
