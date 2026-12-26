//! The one recipe of all worlds: dials, a start, a rule, and a picture of one moment. Everything that is asked of a world, its
//! film, its table, one moment, goes through [`World::at`], so all of them show the same run.
use quod_area::draw::Picture;
use quod_area::Random;

type P = [f64; 2];

/// Something that can be turned. `unit` is empty for a plain number. Its values are `lo` and then steps of 1/`parts`.
pub struct Dial {
    pub name: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
    pub first: f64,
    pub lo: f64,
    pub hi: f64,
    pub parts: i64,
}
pub const fn dial(name: &'static str, label: &'static str, unit: &'static str, first: f64, lo: f64, hi: f64, parts: i64) -> Dial {
    Dial { name, label, unit, first, lo, hi, parts }
}
/// How a world gets from its start to a later time.
pub enum Rule {
    /// The rates of change, followed in small steps by the method of Runge and Kutta: the start, the rates, and how long a
    /// step may be where it stands.
    Rates(fn(&[f64]) -> Vec<f64>, fn(&[f64], &[f64], &mut [f64]), fn(&[f64], &[f64]) -> f64),
    /// A formula for every time.
    Formula(fn(&[f64], f64) -> Vec<f64>),
    /// The same for all times at once, where one way leads through them.
    Path(fn(&[f64], &[f64]) -> Vec<Vec<f64>>),
    /// Something that happens again and again, partly by chance: the states at these times, which go up.
    Turns(fn(&[f64], &mut Random, &[f64]) -> Vec<Vec<f64>>),
}
pub struct World {
    pub name: &'static str,
    /// Other names that people give it.
    pub also: &'static str,
    pub title: &'static str,
    /// The first one is the time.
    pub dials: &'static [Dial],
    pub rule: Rule,
    /// What is told of a moment: names, units and the values made of the state.
    pub names: &'static [(&'static str, &'static str)],
    pub tell: fn(&[f64], f64, &[f64]) -> Vec<f64>,
    /// The picture at a time, made of the settings and of the states at [`World::times`].
    pub draw: fn(&[f64], f64, &[f64], &[f64], &[Vec<f64>]) -> Picture,
    /// Formulas in the language, each with a sentence.
    pub laws: &'static [(&'static str, &'static str)],
    pub limits: &'static str,
    /// What has to stay the same, or another way to the same figure: a name, and by how much the run misses it.
    pub kept: Option<(&'static str, fn(&[f64], &[Vec<f64>], &[f64]) -> f64)>,
    pub cite: &'static str,
}
impl World {
    /// Does chance take part?
    pub fn lucky(&self) -> bool {
        matches!(self.rule, Rule::Turns(_))
    }
    /// The times that the curve in a picture goes through.
    pub fn times(&self) -> Vec<f64> {
        let d = &self.dials[0];
        (0..=200).map(|k| d.lo + (d.hi - d.lo) * k as f64 / 200.0).collect()
    }
    /// The states at these times, which go up. `p` are the settings without the time.
    pub fn at(&self, p: &[f64], ts: &[f64]) -> Vec<Vec<f64>> {
        match self.rule {
            Rule::Formula(f) => ts.iter().map(|t| f(p, *t)).collect(),
            Rule::Path(f) => f(p, ts),
            Rule::Turns(f) => {
                // The last setting is the number of the run
                let run = p.last().map_or(1.0, |x| x.round()) as u64;
                f(p, &mut Random::new(run, self.name), ts)
            }
            Rule::Rates(start, rate, pace) => {
                let (mut s, mut now) = (start(p), 0.0);
                ts.iter().map(|t| { follow(p, &mut s, &mut now, *t, rate, pace); s.clone() }).collect()
            }
        }
    }
}
/// Runge and Kutta, fourth order, from `now` to `to`.
fn follow(p: &[f64], s: &mut Vec<f64>, now: &mut f64, to: f64, rate: fn(&[f64], &[f64], &mut [f64]), pace: fn(&[f64], &[f64]) -> f64) {
    let n = s.len();
    let mut k = [vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]];
    let ahead = |s: &[f64], k: &[f64], h: f64| -> Vec<f64> { s.iter().zip(k).map(|(x, d)| x + h * d).collect() };
    while *now < to {
        // The last step ends exactly at the wanted time
        let h = (0.2 * pace(p, s)).max(1e-7);
        let (h, last) = if *now + h * 1.0001 >= to { (to - *now, true) } else { (h, false) };
        rate(p, s, &mut k[0]);
        let a = ahead(s, &k[0], h / 2.0);
        rate(p, &a, &mut k[1]);
        let a = ahead(s, &k[1], h / 2.0);
        rate(p, &a, &mut k[2]);
        let a = ahead(s, &k[2], h);
        rate(p, &a, &mut k[3]);
        for i in 0..n { s[i] += h / 6.0 * (k[0][i] + 2.0 * k[1][i] + 2.0 * k[2][i] + k[3][i]) }
        *now = if last { to } else { *now + h };
    }
}

/// Four figures, as a person reads them.
pub fn fig(x: f64) -> String {
    // What is left over from rounding is 0, and -0 is no number that anybody writes
    let t = quod_area::forms::figure(if x.abs() < 1e-9 { 0.0 } else { x });
    if t.trim_start_matches(['-', '0', '.']).is_empty() { "0".into() } else { t.replace('-', "\u{2212}") }
}
/// The end of an axis: the next 1, 2, 5 or 10 above `x`, with the steps between.
pub fn round_up(x: f64) -> f64 {
    if x <= 0.0 || !x.is_finite() { return 1.0 }
    let p = 10f64.powf(x.log10().floor());
    [1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0].iter().map(|m| m * p).find(|m| *m >= x * 0.9999).unwrap_or(10.0 * p)
}
/// A curve over the time in a box of the picture.
pub struct Graph {
    /// Left, bottom, width, height.
    pub at: [f64; 4],
    pub x: P,
    pub y: P,
}
impl Graph {
    pub fn place(&self, p: P) -> P {
        let part = |v: f64, r: P| ((v - r[0]) / (r[1] - r[0])).clamp(0.0, 1.0);
        [self.at[0] + self.at[2] * part(p[0], self.x), self.at[1] + self.at[3] * part(p[1], self.y)]
    }
    /// The two axes with the numbers at their ends, and what they mean.
    pub fn frame(&self, p: Picture, x: &str, y: &str) -> Picture {
        let [l, b, w, h] = self.at;
        let p = p.line([[l, b + h], [l, b], [l + w, b]], "dim", 1.0);
        let p = if self.y[0] < 0.0 && self.y[1] > 0.0 { p.line([self.place([self.x[0], 0.0]), self.place([self.x[1], 0.0])], "faint", 1.5) } else { p };
        p.text([l - 1.0, b + h - 1.0], fig(self.y[1]), "dim", -1).text([l - 1.0, b + 0.5], fig(self.y[0]), "dim", -1)
            .text([l + w, b - 4.5], format!("{} {x}", fig(self.x[1])), "dim", -1).text([l, b - 4.5], fig(self.x[0]), "dim", 0).text([l + 1.0, b + h + 1.5], y, "dim", 1)
    }
    pub fn curve(&self, p: Picture, v: impl Iterator<Item = P>, colour: &str, width: f64) -> Picture {
        p.line(v.map(|v| self.place(v)), colour, width)
    }
    /// Now: a line across and a dot on each curve.
    pub fn now(&self, p: Picture, t: f64, v: &[(f64, &str)]) -> Picture {
        let p = p.line([self.place([t, self.y[0]]), self.place([t, self.y[1]])], "dim", 0.8);
        v.iter().fold(p, |p, (y, c)| p.disc(self.place([t, *y]), 1.2, c))
    }
}
/// The picture of every world is 100 wide. The line on top says in figures what there is to see.
pub fn canvas(high: f64, top: &str) -> Picture {
    Picture::new([0.0, 100.0], [0.0, high]).text([0.0, high - 3.0], top, "ink", 1)
}
/// The words for a curve, in its colour, from the right end of a line of the picture.
pub fn legend(mut p: Picture, y: f64, v: &[(&str, &str)]) -> Picture {
    // Letters are not equally wide, so each word gets room enough and begins beside its dot
    let mut x = 100.0;
    for (t, c) in v.iter().rev() {
        x -= t.chars().count() as f64 * 1.8 + 1.5;
        p = p.text([x, y], *t, "dim", 1).disc([x - 2.0, y + 1.2], 1.0, c);
        x -= 4.5;
    }
    p
}
