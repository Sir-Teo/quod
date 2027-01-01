//! Clocks and the turning Earth: universal time, the even time of the ephemeris, and heights above the horizon.
use crate::series::*;

/// Seconds that the even time TT is ahead of universal time, for the first of January of 1900, 1901 and so on: measured to
/// 2026 and foretold after it by the US Naval Observatory (historic_deltat.data, deltat.data, deltat.preds; public domain).
const AHEAD: [f64; 135] = [
    -2.70, -1.48, -0.08, 1.26, 2.59, 3.92, 5.20, 6.29, 7.68, 9.13, 10.38, 11.64, 13.23, 14.69, 16.00, 17.19, 18.19, 19.13, 20.14, 20.86, 21.41, 22.06, 22.51, 23.01, 23.46, 23.63, 23.95, 24.39, 24.34, 24.10,
    24.02, 23.98, 23.89, 23.93, 23.88, 23.91, 23.76, 23.91, 23.96, 24.04, 24.35, 24.82, 25.30, 25.77, 26.27, 26.76, 27.27, 27.77, 28.25, 28.70, 29.15, 29.57, 29.97, 30.36, 30.72, 31.07, 31.35, 31.68, 32.17, 32.67,
    33.15, 33.58, 33.99, 34.47, 35.03, 35.74, 36.55, 37.43, 38.29, 39.20, 40.18, 41.17, 42.23, 43.37, 44.48, 45.48, 46.46, 47.52, 48.53, 49.59, 50.54, 51.38, 52.17, 52.96, 53.79, 54.34, 54.87, 55.32, 55.82, 56.30,
    56.86, 57.57, 58.31, 59.12, 59.98, 60.79, 61.63, 62.30, 62.97, 63.47, 63.83, 64.09, 64.30, 64.47, 64.57, 64.69, 64.85, 65.15, 65.46, 65.78, 66.07, 66.32, 66.60, 66.91, 67.28, 67.64, 68.10, 68.59, 68.97, 69.22,
    69.36, 69.36, 69.29, 69.20, 69.18, 69.14, 69.11, 69.14, 69.34, 69.63, 69.97, 70.32, 70.62, 70.98, 71.30,
];
/// The years for which the series hold.
pub const YEARS: std::ops::RangeInclusive<i64> = 1900..=2100;
pub fn ahead(ut: f64) -> f64 {
    let y = 1900.0 + (ut - 2_415_020.5) / 365.2425;
    let (k, last) = ((y - 1900.0).max(0.0), AHEAD.len() - 1);
    // After the forecast it goes on as in its last years; nobody knows it better than to half a minute for 2100
    if k >= last as f64 { return AHEAD[last] + 0.33 * (k - last as f64) }
    let i = k as usize;
    AHEAD[i] + (AHEAD[i + 1] - AHEAD[i]) * (k - i as f64)
}
pub fn even(ut: f64) -> f64 {
    ut + ahead(ut) / 86400.0
}
/// Universal time of a moment of the ephemeris.
pub fn universal(tt: f64) -> f64 {
    tt - ahead(tt) / 86400.0
}

// ---------- the calendar ----------

/// The Julian date of midnight in universal time.
pub fn midnight(y: i64, m: i64, d: i64) -> f64 {
    let y = y - (m < 3) as i64;
    let (era, of) = (y.div_euclid(400), y.rem_euclid(400));
    (era * 146_097 + of * 365 + of / 4 - of / 100 + (153 * ((m + 9) % 12) + 2) / 5 + d - 1) as f64 + 1_721_119.5
}
/// Year, month, day, hour, minute, second of a moment that was rounded to `step` seconds.
pub fn civil(ut: f64, step: i64) -> [i64; 6] {
    let s = ((ut - 1_721_119.5) * 86400.0 / step as f64).round() as i64 * step;
    let (n, s) = (s.div_euclid(86400), s.rem_euclid(86400));
    let (era, day) = (n.div_euclid(146_097), n.rem_euclid(146_097));
    let of = (day - day / 1460 + day / 36524 - day / 146_096) / 365;
    let day = day - (365 * of + of / 4 - of / 100);
    let k = (5 * day + 2) / 153;
    let m = if k < 10 { k + 3 } else { k - 9 };
    [of + era * 400 + (m < 3) as i64, m, day - (153 * k + 2) / 5 + 1, s / 3600, s % 3600 / 60, s % 60]
}

// ---------- the horizon ----------

#[derive(Clone, Copy)]
pub struct Spot { pub lat: f64, pub lon: f64 }
/// How far the Earth has turned against the stars, with nutation: the expression of the IAU (1982).
pub fn sidereal(ut: f64) -> f64 {
    let (d, t) = (ut - 2_451_545.0, centuries(ut));
    let mean = 280.460_618_37 + 360.985_647_366_29 * d + 0.000_387_933 * t * t;
    let (p, e) = turn(even(ut));
    (mean.to_radians() + p * e.cos()).rem_euclid(TURN)
}
/// Kilometres of the Earth's radius at the equator, and its flattening (WGS 84).
pub const EARTH: f64 = 6378.137;
const FLAT: f64 = 1.0 / 298.257_223_563;
pub const SUN: f64 = 696_000.0;
pub const MOON: f64 = 1737.4;
/// The direction straight up, and the place itself in kilometres from the middle of the Earth.
fn stand(s: Spot, ut: f64) -> (Vec3, Vec3) {
    let (lat, a) = (s.lat.to_radians(), sidereal(ut) + s.lon.to_radians());
    let c = 1.0 / (1.0 - FLAT * (2.0 - FLAT) * lat.sin().powi(2)).sqrt();
    (polar(a, lat, 1.0), [EARTH * c * lat.cos() * a.cos(), EARTH * c * lat.cos() * a.sin(), EARTH * c * (1.0 - FLAT).powi(2) * lat.sin()])
}
/// A body as seen from a place: the vector in kilometres and equatorial axes of the date.
pub fn from_place(b: Body, s: Spot, ut: f64) -> Vec3 {
    let tt = even(ut);
    minus(equator(seen(b, tt), tt).map(|x| x * AU), stand(s, ut).1)
}
/// Height of the middle above the horizon without refraction and direction from north over east, in degrees; distance in km.
pub fn above(b: Body, s: Spot, ut: f64) -> [f64; 3] {
    let v = from_place(b, s, ut);
    let (up, _) = stand(s, ut);
    let (lat, a) = (s.lat.to_radians(), sidereal(ut) + s.lon.to_radians());
    let north = [-lat.sin() * a.cos(), -lat.sin() * a.sin(), lat.cos()];
    let east = [-a.sin(), a.cos(), 0.0];
    let dot = |p: Vec3| p[0] * v[0] + p[1] * v[1] + p[2] * v[2];
    let r = length(v);
    [(dot(up) / r).asin().to_degrees(), dot(east).atan2(dot(north)).to_degrees().rem_euclid(360.0), r]
}
/// What the air lifts near the horizon, in degrees: the 34 arc minutes that almanacs agree on.
pub const AIR: f64 = 34.0 / 60.0;
/// How high the middle of the body stands, without air, when its upper edge is seen at the horizon.
fn edge(b: Body, far: f64) -> f64 {
    match b { Body::Sun => -AIR - 16.0 / 60.0, Body::Moon => -AIR - (MOON / far).asin().to_degrees(), Body::Planet(_) => -AIR }
}
/// The moments between two when a function goes through 0, and whether it rises there. It is looked at every ten minutes, and
/// closer where it only just reaches 0, as the Sun does in the north.
pub fn zeros(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> Vec<(f64, bool)> {
    let n = ((b - a) * 144.0).ceil().max(1.0) as usize;
    let at = |k: usize| a + (b - a) * k as f64 / n as f64;
    let v: Vec<f64> = (0..=n).map(|k| f(at(k))).collect();
    let cut = |mut x: f64, mut y: f64, up: bool| {
        for _ in 0..22 {
            let m = (x + y) / 2.0;
            if (f(m) > 0.0) == up { y = m } else { x = m }
        }
        ((x + y) / 2.0, up)
    };
    let mut out = vec![];
    for k in 0..n {
        if (v[k] > 0.0) != (v[k + 1] > 0.0) {
            out.push(cut(at(k), at(k + 1), v[k + 1] > 0.0));
        } else if k + 2 <= n && (v[k + 1] > 0.0) == (v[k + 2] > 0.0) && v[k + 1].abs() < 1.0 && v[k + 1].abs() < v[k].abs() && v[k + 1].abs() < v[k + 2].abs() {
            let s = v[k + 1].signum();
            let (mut x, mut y) = (at(k), at(k + 2));
            for _ in 0..30 {
                let (p, q) = (x + (y - x) / 3.0, y - (y - x) / 3.0);
                if s * f(p) < s * f(q) { y = q } else { x = p }
            }
            let m = (x + y) / 2.0;
            if s * f(m) < 0.0 {
                out.extend([cut(at(k), m, s < 0.0), cut(m, at(k + 2), s > 0.0)]);
            }
        }
    }
    out
}
/// Risings and settings between two moments. `low` puts another height in the place of the horizon, for twilight.
pub fn passes(b: Body, s: Spot, low: Option<f64>, from: f64, to: f64) -> Vec<(f64, bool)> {
    zeros(&|t| { let [h, _, r] = above(b, s, t); h - low.unwrap_or_else(|| edge(b, r)) }, from, to)
}
/// When a body stands in the south or north, at its highest, between two moments.
pub fn highest(b: Body, s: Spot, from: f64, to: f64) -> Option<(f64, f64)> {
    let side = |t: f64| { let v = equator(seen(b, even(t)), even(t)); (sidereal(t) + s.lon.to_radians() - v[1].atan2(v[0])).sin() };
    zeros(&side, from, to).into_iter().filter(|x| x.1).map(|x| (x.0, above(b, s, x.0)[0])).find(|x| x.0 >= from)
}
