//! Phases of the Moon, seasons, and eclipses.
use crate::series::*;
use crate::time::*;

/// The angle by which the Moon is ahead of the Sun, from 0 at new moon.
pub fn ahead_of_sun(tt: f64) -> f64 {
    (longitude(Body::Moon, tt) - longitude(Body::Sun, tt)).rem_euclid(TURN)
}
/// The first moment after `from` when an angle that grows by a turn in `period` days has a value.
fn reach(f: &dyn Fn(f64) -> f64, goal: f64, period: f64, from: f64) -> f64 {
    let mut t = from + (goal - f(from)).rem_euclid(TURN) / TURN * period;
    for _ in 0..12 {
        let off = (goal - f(t) + TURN / 2.0).rem_euclid(TURN) - TURN / 2.0;
        t += off / TURN * period;
        if off.abs() < 1e-9 { break }
    }
    t
}
const MONTH: f64 = 29.530_588;
const YEAR: f64 = 365.2422;
/// The next new moon, first quarter, full moon or last quarter (0 to 3) after a moment, all in the time of the ephemeris.
pub fn phase(k: usize, from: f64) -> f64 {
    let goal = k as f64 * TURN / 4.0;
    let t = reach(&ahead_of_sun, goal, MONTH, from);
    // The step may lead back over a phase that lies a moment before
    if t > from { t } else { reach(&ahead_of_sun, goal, MONTH, from + 1.0) }
}
/// The start of spring, summer, autumn and winter of the north (0 to 3) in a year.
pub fn season(k: usize, y: i64) -> f64 {
    reach(&|t| longitude(Body::Sun, t), k as f64 * TURN / 4.0, YEAR, midnight(y, 3, 10) + 0.0 * k as f64)
}
/// How much of the disc is lit, from 0 to 1.
pub fn lit(b: Body, tt: f64) -> f64 {
    let (v, s) = (seen(b, tt), seen(Body::Sun, tt));
    // The angle at the body between the Sun and the Earth
    (1.0 + apart(minus(s, v), v.map(|x| -x)).cos()) / 2.0
}
/// The lowest point of a function between two moments, where it has one.
pub fn least(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let g = 0.618_033_988_75;
    let (mut a, mut b) = (a, b);
    let (mut x, mut y) = (b - g * (b - a), a + g * (b - a));
    let (mut p, mut q) = (f(x), f(y));
    for _ in 0..60 {
        if p < q { b = y; y = x; q = p; x = b - g * (b - a); p = f(x) } else { a = x; x = y; p = q; y = a + g * (b - a); q = f(y) }
        if b - a < 1e-6 { break }
    }
    (a + b) / 2.0
}

// ---------- eclipses ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Partial, Annular, Total, Hybrid, Penumbral }
impl Kind {
    pub fn name(self) -> &'static str {
        match self { Kind::Partial => "partial", Kind::Annular => "annular", Kind::Total => "total", Kind::Hybrid => "hybrid (annular and total)", Kind::Penumbral => "penumbral" }
    }
}
#[derive(Clone, Copy)]
pub struct Eclipse {
    pub kind: Kind,
    /// Greatest eclipse in the time of the ephemeris.
    pub at: f64,
    /// For the Moon: how much of its diameter is in the dark shadow and in the half shadow.
    pub deep: [f64; 2],
}
/// The Moon's radius in radii of the Earth, for the edge and for the bottom of its valleys (IAU 1982, as NASA takes them).
pub const K: [f64; 2] = [0.272_507_6, 0.272_281];
/// Where the axis of the Moon's shadow passes the middle of the Earth, in radii of the Earth: how far off, how far off its
/// edge lies in that direction, for the Earth is a little flat, the height of the Moon above, and the distance of Moon and Sun.
fn axis(tt: f64) -> [f64; 4] {
    let unit = |v: Vec3| v.map(|x| x * AU / EARTH);
    let (s, m) = (unit(equator(seen(Body::Sun, tt), tt)), unit(equator(seen(Body::Moon, tt), tt)));
    let g = minus(s, m);
    let far = length(g);
    let g = g.map(|x| x / far);
    let z = m[0] * g[0] + m[1] * g[1] + m[2] * g[2];
    let p = minus(m, g.map(|x| x * z));
    // Stretched along its axis the Earth is a ball, and a line stays a line
    let tall = |v: Vec3| [v[0], v[1], v[2] / 0.996_647];
    let (off, ball) = (length(p), apart(tall(m), tall(g)).sin() * length(tall(m)));
    [off, if ball > 0.0 { off / ball } else { 1.0 }, z, far]
}
/// The eclipse of the Sun at a new moon, if there is one.
pub fn solar(new: f64) -> Option<Eclipse> {
    let at = least(&|t| axis(t)[0], new - 0.2, new + 0.2);
    let [gamma, edge, z, far] = axis(at);
    let sun = SUN / EARTH;
    let half = { let s = (sun + K[0]) / far; z * s / (1.0 - s * s).sqrt() + K[0] / (1.0 - s * s).sqrt() };
    let dark = |z: f64| { let s = (sun - K[1]) / far; z * s / (1.0 - s * s).sqrt() - K[1] / (1.0 - s * s).sqrt() };
    if gamma > half + edge { return None }
    let kind = if gamma > edge + dark(z).abs() {
        Kind::Partial
    } else {
        let near = dark(z - (1.0 - gamma * gamma).max(0.0).sqrt());
        if near > 0.0 { Kind::Annular } else if dark(z) > 0.0 && gamma < edge { ends(at, &dark) } else { Kind::Total }
    };
    Some(Eclipse { kind, at, deep: [0.0; 2] })
}
/// A shadow that reaches the ground where the Earth bulges to the Moon can fall short at the ends of its way.
fn ends(at: f64, dark: &dyn Fn(f64) -> f64) -> Kind {
    let v = zeros(&|t| { let a = axis(t); a[1] - a[0] }, at - 0.15, at + 0.15);
    if v.iter().any(|x| dark(axis(x.0)[2]) > 0.0) { Kind::Hybrid } else { Kind::Total }
}
/// The eclipse of the Moon at a full moon: how deep it goes in, by the shadow of Danjon that NASA uses, a hundredth larger.
fn shadow(tt: f64) -> [f64; 4] {
    let (s, m) = (seen(Body::Sun, tt), seen(Body::Moon, tt));
    let (rs, rm) = (length(s) * AU, length(m) * AU);
    let off = apart(m, s.map(|x| -x));
    let (pm, ps, ss, sm) = ((EARTH / rm).asin(), (EARTH / rs).asin(), (SUN / rs).asin(), (K[0] * EARTH / rm).asin());
    [off, 1.01 * pm + ps - ss, 1.01 * pm + ps + ss, sm]
}
pub fn lunar(full: f64) -> Option<Eclipse> {
    let at = least(&|t| shadow(t)[0], full - 0.2, full + 0.2);
    let [off, dark, half, sm] = shadow(at);
    let deep = [(dark + sm - off) / (2.0 * sm), (half + sm - off) / (2.0 * sm)];
    if deep[1] <= 0.0 { return None }
    let kind = if deep[0] >= 1.0 { Kind::Total } else if deep[0] > 0.0 { Kind::Partial } else { Kind::Penumbral };
    Some(Eclipse { kind, at, deep })
}
/// First and last moment of a stage of an eclipse of the Moon: in the half shadow (0), partly dark (1), wholly dark (2).
pub fn stage(e: &Eclipse, k: usize) -> Option<[f64; 2]> {
    let f = |t: f64| { let [off, dark, half, sm] = shadow(t); [half + sm, dark + sm, dark - sm][k.min(2)] - off };
    match zeros(&f, e.at - 0.2, e.at + 0.2)[..] { [(a, true), (b, false)] => Some([a, b]), _ => None }
}
/// All eclipses with their greatest moment between two, of the Sun or of the Moon.
pub fn eclipses(sun: bool, from: f64, to: f64) -> Vec<Eclipse> {
    let (mut t, mut out) = (from - 1.0, vec![]);
    while t < to + 1.0 {
        t = phase(if sun { 0 } else { 2 }, t);
        // Without a look at the shadow where the Moon passes too far from the plane of the Earth's way
        let m = moon(t);
        if (m[2] / length(m)).abs() < 0.03 {
            out.extend(if sun { solar(t) } else { lunar(t) }.filter(|e| (from..to).contains(&e.at)));
        }
        t += 20.0;
    }
    out
}

/// The Sun and the Moon as seen from a place: their distance in the sky and their radii, in radians.
pub fn discs(s: Spot, ut: f64) -> [f64; 3] {
    let (a, b) = (from_place(Body::Sun, s, ut), from_place(Body::Moon, s, ut));
    [apart(a, b), (SUN / length(a)).asin(), (K[0] * EARTH / length(b)).asin()]
}
/// How much of the Sun's disc is covered, from 0 to 1.
pub fn covered([d, r, q]: [f64; 3]) -> f64 {
    if d >= r + q { return 0.0 }
    if d <= (r - q).abs() { return (q / r).powi(2).min(1.0) }
    let lens = |r: f64, q: f64| { let x = (d * d + r * r - q * q) / (2.0 * d); r * r * (x / r).clamp(-1.0, 1.0).acos() - x * (r * r - x * x).max(0.0).sqrt() };
    (lens(r, q) + lens(q, r)) / (std::f64::consts::PI * r * r)
}
/// Begin, middle and end of the eclipse of the Sun at a place, in universal time, whether or not the Sun is up.
pub fn local(e: &Eclipse, s: Spot) -> Option<[f64; 3]> {
    let ut = universal(e.at);
    let f = |t: f64| { let [d, r, q] = discs(s, t); d - r - q };
    // The first look finds the right valley, the second its bottom
    let best = (-30..=30).map(|k| ut + k as f64 / 144.0).min_by(|a, b| f(*a).total_cmp(&f(*b)))?;
    let mid = least(&f, best - 0.01, best + 0.01);
    if f(mid) >= 0.0 { return None }
    let v = zeros(&f, mid - 0.12, mid + 0.12);
    Some([v.iter().filter(|x| !x.1 && x.0 < mid).map(|x| x.0).next_back()?, mid, v.iter().find(|x| x.1 && x.0 > mid)?.0])
}
