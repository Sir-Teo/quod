//! Dry air as a real gas, and air with water vapour in it.
//!
//! Source: International Association for the Properties of Water and Steam, IAPWS G8-10, which gives the equation of state of
//! Lemmon and others (2000) for dry air, and IAPWS R14-08(2011) for the vapour over ice; both read on 26 December 2026, with
//! the terms quoted in steam.rs. Air and vapour are taken as gases that do not disturb each other. The full formulation
//! of G8-10 counts how they do; at the pressure near the ground the difference in the water is half a percent.
//! Inside: K, Pa, m^3/kg, J/kg, J/(kg K).
use crate::steam;

const MOLAR: f64 = 0.02896546;
const R: f64 = 8.31451 / MOLAR;
const T0: f64 = 132.6312;
const D0: f64 = 10447.7 * MOLAR;
/// The gas constant of water vapour over that of dry air, turned round: 18.015268 g/mol against 28.96546 g/mol.
pub const RATIO: f64 = 18.015268 / 28.96546;
/// The equation holds for the temperatures of the release and, for dry air alone, as far as air stays a gas of molecules.
pub const LEAST: f64 = 193.0;
pub const MOST: f64 = 2000.0;

const IDEAL: [f64; 13] = [6.057194e-8, -2.10274769e-5, -1.58860716e-4, 9.7450251743948, 10.0986147428912, -1.9536342e-4, 2.490888032, 0.791309509, 0.212236768, -0.197938904, 25.36365, 16.90741, 87.31279];
const REST: [(i32, f64, i32, f64); 19] = [
    (1, 0.0, 0, 0.118160747229), (1, 0.33, 0, 0.713116392079), (1, 1.01, 0, -1.61824192067), (2, 0.0, 0, 0.0714140178971), (3, 0.0, 0, -0.0865421396646), (3, 0.15, 0, 0.134211176704),
    (4, 0.0, 0, 0.0112626704218), (4, 0.2, 0, -0.0420533228842), (4, 0.35, 0, 0.0349008431982), (6, 1.35, 0, 1.64957183186e-4), (1, 1.6, 1, -0.101365037912), (3, 0.8, 1, -0.17381369097),
    (5, 0.95, 1, -0.0472103183731), (6, 1.25, 1, -0.0122523554253), (1, 3.6, 2, -0.146629609713), (3, 6.0, 2, -0.0316055879821), (11, 3.25, 2, 2.33594806142e-4), (1, 3.5, 3, 0.0148287891978), (3, 15.0, 3, -0.00938782884667),
];

#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub t: f64,
    pub p: f64,
    pub v: f64,
    pub h: f64,
    pub s: f64,
    pub cp: f64,
    pub cv: f64,
    pub w: f64,
}
/// Dry air of this density.
fn of(d: f64, t: f64) -> Air {
    let (x, y) = (d / D0, T0 / t);
    // The value and its derivatives by x, xx, y, yy, xy, each times x and y, so that all of them are plain numbers
    let mut g = [x.ln(), 1.0, -1.0, 0.0, 0.0, 0.0];
    let mut power = |n: f64, j: f64| {
        let a = n * y.powf(j);
        g[0] += a;
        g[3] += a * j;
        g[4] += a * j * (j - 1.0);
    };
    (0..5).for_each(|k| power(IDEAL[k], k as f64 - 3.0));
    power(IDEAL[5], 1.5);
    g[0] += IDEAL[6] * y.ln();
    g[3] += IDEAL[6];
    g[4] -= IDEAL[6];
    for (n, b) in [(IDEAL[7], IDEAL[10]), (IDEAL[8], IDEAL[11])] {
        let e = (-b * y).exp();
        g[0] += n * (1.0 - e).ln();
        g[3] += n * b * y * e / (1.0 - e);
        g[4] -= n * b * b * y * y * e / (1.0 - e).powi(2);
    }
    let (n, b) = (IDEAL[9], IDEAL[12]);
    // ln(2/3 + e^(b y)) without the large number
    let e = (-b * y).exp() * 2.0 / 3.0;
    g[0] += n * (b * y + (1.0 + e).ln());
    g[3] += n * b * y / (1.0 + e);
    g[4] += n * b * b * y * y * e / (1.0 + e).powi(2);
    for (i, j, l, n) in REST {
        let (z, i) = (if l == 0 { 0.0 } else { x.powi(l) }, i as f64);
        let (l, a) = (l as f64, n * x.powf(i) * y.powf(j) * (-z).exp());
        let k = i - l * z;
        g[0] += a;
        g[1] += a * k;
        g[2] += a * (k * (k - 1.0) - l * l * z);
        g[3] += a * j;
        g[4] += a * j * (j - 1.0);
        g[5] += a * k * j;
    }
    let (q, cv, r) = (g[1] - g[5], -g[4], 2.0 * g[1] + g[2]);
    Air { t, v: 1.0 / d, p: d * R * t * g[1], h: R * t * (g[3] + g[1]), s: R * (g[3] - g[0]), cv: R * cv, cp: R * (cv + q * q / r), w: (R * t * (r + q * q / cv)).sqrt() }
}
/// Dry air at a pressure and a temperature. Above 193 K it is a gas or a dense fluid, and its pressure grows with the density.
pub fn dry(p: f64, t: f64) -> Air {
    let (mut lo, mut hi) = (0.0, 1200.0);
    let mut d = p / (R * t);
    for _ in 0..80 {
        let a = of(d, t);
        if a.p < p { lo = d } else { hi = d }
        // dp/d(density) = w^2 cv/cp
        let next = d - (a.p - p) / (a.w * a.w * a.cv / a.cp);
        let next = if next > lo && next < hi { next } else { (lo + hi) / 2.0 };
        if (next - d).abs() < 1e-13 * d { break }
        d = next;
    }
    Air { p, ..of(d, t) }
}
/// Dry air at a pressure with this enthalpy or entropy, which both grow with the temperature.
pub fn dry_with(p: f64, of: fn(&Air) -> f64, value: f64) -> Option<Air> {
    let (mut lo, mut hi) = (LEAST, MOST);
    if value < of(&dry(p, lo)) || value > of(&dry(p, hi)) { return None }
    for _ in 0..60 {
        let m = (lo + hi) / 2.0;
        if of(&dry(p, m)) < value { lo = m } else { hi = m }
    }
    Some(dry(p, (lo + hi) / 2.0))
}

/// Pa s, U.S. Standard Atmosphere, 1976 (NASA, public domain), equation 51.
pub fn viscosity(t: f64) -> f64 {
    1.458e-6 * t.powf(1.5) / (t + 110.4)
}

// ---------- with water in it ----------

/// The highest pressure that vapour can have at this temperature: over water, and below 0.01 °C over ice.
pub fn full(t: f64) -> f64 {
    if t >= 273.16 { return steam::boils_under(t) }
    let y = t / 273.16;
    let sum: f64 = [(-21.2144006, 0.00333333333), (27.3203819, 1.20666667), (-6.1059813, 1.70333333)].iter().map(|(a, b)| a * y.powf(*b)).sum();
    611.657 * (sum / y).exp()
}
/// The temperature at which vapour of this pressure begins to settle.
pub fn dew(e: f64) -> f64 {
    let (mut lo, mut hi) = (150.0, 473.0);
    for _ in 0..60 {
        let m = (lo + hi) / 2.0;
        if full(m) < e { lo = m } else { hi = m }
    }
    (lo + hi) / 2.0
}
/// Kilograms of water for each kilogram of dry air, from the pressure of the vapour, and back.
pub fn load(e: f64, p: f64) -> f64 {
    RATIO * e / (p - e)
}
pub fn vapour(w: f64, p: f64) -> f64 {
    p * w / (RATIO + w)
}
/// J for each kilogram of dry air with its water: dry air counts from 0 °C, water from the liquid at 0 °C.
pub fn enthalpy(t: f64, w: f64, p: f64) -> f64 {
    let e = vapour(w, p);
    dry(p - e, t).h + if w > 0.0 { w * steam::thin(e, t).h } else { 0.0 }
}
/// Cubic metres for each kilogram of dry air with its water.
pub fn volume(t: f64, w: f64, p: f64) -> f64 {
    dry(p - vapour(w, p), t).v
}
/// Water, or ice below 0 °C, that is added while the air is cooled by its evaporation: J/kg. The figures of ice are those of
/// the area `heat` (USGS Bulletin 2131, NIST).
pub fn added(t: f64) -> f64 {
    if t >= 273.15 { steam::at(1e5, t).map_or(0.0, |s| s.h) } else { -334e3 + 2060.0 * (t - 273.15) }
}
/// The temperature with these J per kilogram of dry air at a given load; the enthalpy grows with the temperature.
pub fn warm(h: f64, w: f64, p: f64) -> f64 {
    let (mut lo, mut hi) = (LEAST, 473.0);
    for _ in 0..60 {
        let m = (lo + hi) / 2.0;
        if enthalpy(m, w, p) < h { lo = m } else { hi = m }
    }
    (lo + hi) / 2.0
}
/// What a wet thermometer shows: air that takes up water of its own temperature until it is full.
pub fn wet_bulb(t: f64, w: f64, p: f64) -> f64 {
    let h = enthalpy(t, w, p);
    let (mut lo, mut hi) = (LEAST, t);
    for _ in 0..60 {
        let m = (lo + hi) / 2.0;
        let most = if full(m) < p { load(full(m), p) } else { f64::INFINITY };
        // Too warm: full air of this temperature holds more heat than this air and the water that was added
        if !most.is_finite() || enthalpy(m, most, p) > h + (most - w) * added(m) { hi = m } else { lo = m }
    }
    (lo + hi) / 2.0
}
/// The load of air whose wet thermometer shows `b`.
pub fn from_wet_bulb(t: f64, b: f64, p: f64) -> f64 {
    let most = load(full(b), p);
    let (mut lo, mut hi) = (0.0, most);
    for _ in 0..60 {
        let m = (lo + hi) / 2.0;
        if enthalpy(t, m, p) + (most - m) * added(b) < enthalpy(b, most, p) { lo = m } else { hi = m }
    }
    (lo + hi) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f64, b: f64, r: f64) {
        assert!((a / b - 1.0).abs() < r, "{a} and not {b}")
    }
    /// IAPWS G8-10, table 14: T, density, f, df/dT = -s, df/d(density) = p/density^2
    #[test]
    fn table_of_the_guideline() {
        for (t, d, f, ft, fd) in [(200.0, 0.145864351e-4, -0.740041144e6, -0.304774177e4, 0.393583654e10), (300.0, 0.112047522e1, -0.916103453e5, -0.108476220e3, 0.768326795e5), (400.0, 0.654965578e1, 0.895561286e5, 0.193271394e3, 0.175560114e5)] {
            let a = of(d, t);
            near(a.h - a.p / d - t * a.s, f, 1e-8);
            near(-a.s, ft, 1e-8);
            near(a.p / d / d, fd, 1e-8);
            near(dry(a.p, t).v, 1.0 / d, 1e-10);
        }
        near(of(0.112047522e1, 300.0).cv, 0.239319940e1 * 300.0, 1e-8);
        let zero = dry(101325.0, 273.15);
        assert!(zero.h.abs() < 1e-3 && zero.s.abs() < 1e-5, "{zero:?}");
        // IAPWS R14-08, table 3
        near(full(230.0), 8.94735, 1e-6);
        near(full(273.16 - 1e-9), 611.657, 1e-6);
    }
    /// Table 13 has full air at 300 K and 1 bar, with the way in which air and vapour disturb each other.
    #[test]
    fn near_the_full_formulation() {
        let (a, h) = (0.977605798, 0.834908383e5);
        let w = load(full(300.0), 1e5);
        near(w, (1.0 - a) / a, 0.006);
        near(enthalpy(300.0, w, 1e5) / (1.0 + w), h, 0.005);
        let b = wet_bulb(300.0, w, 1e5);
        assert!((b - 300.0).abs() < 1e-6);
        let b = wet_bulb(303.15, 0.0133, 101325.0);
        near(from_wet_bulb(303.15, b, 101325.0), 0.0133, 1e-9);
        assert!((dew(full(283.15)) - 283.15).abs() < 1e-9 && (dew(full(263.15)) - 263.15).abs() < 1e-9);
    }
}
