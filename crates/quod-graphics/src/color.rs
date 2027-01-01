//! Colours. The categorical, sequential and diverging sets were chosen together and
//! checked for colour-blind separation and contrast on both surfaces.
pub type Rgb = [u8; 3];

/// Series colours in fixed order: (on light, on dark).
pub const SERIES: [(&str, &str); 8] = [
    ("#257de0", "#338ced"), ("#f47230", "#e76624"), ("#00b894", "#00a888"), ("#f2a600", "#d28e05"),
    ("#ee7fac", "#e24d8b"), ("#008a17", "#0aac23"), ("#6a4ce2", "#9887ef"), ("#ec4647", "#eb6263"),
];
const BLUES: [u32; 13] = [
    0xcce3fd, 0xb6d5f8, 0x9dc8f7, 0x84b9f3, 0x6aabf1, 0x519ced, 0x338ced, 0x257de0, 0x2370cd, 0x1b64be, 0x1757ac, 0x0f4a96, 0x0e3d7e,
];
const REDS: [u32; 5] = [0xf6c3c3, 0xf19c9c, 0xec7172, 0xdc3c3d, 0xa82526];
fn hex(h: u32) -> Rgb {
    [(h >> 16) as u8, (h >> 8) as u8, h as u8]
}
fn along(stops: &[Rgb], t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0) * (stops.len() - 1) as f64;
    let i = (t as usize).min(stops.len() - 2);
    let f = t - i as f64;
    std::array::from_fn(|k| (stops[i][k] as f64 * (1.0 - f) + stops[i + 1][k] as f64 * f).round() as u8)
}
/// One hue from near the surface to strong.
pub fn sequential(t: f64, dark: bool) -> Rgb {
    let s: Vec<Rgb> = BLUES.iter().map(|&h| hex(h)).collect();
    along(&s, if dark { 1.0 - t } else { t })
}
/// Blue below, neutral at the middle, red above; t in [-1, 1].
pub fn diverging(t: f64, dark: bool) -> Rgb {
    let mid = hex(if dark { 0x383838 } else { 0xefefef });
    let arm: [u32; 5] = if t < 0.0 { [0x9dc8f7, 0x6aabf1, 0x338ced, 0x2370cd, 0x1757ac] } else { REDS };
    let mut s = vec![mid];
    if dark { s.extend(arm.iter().rev().map(|&h| hex(h))) } else { s.extend(arm.iter().map(|&h| hex(h))) }
    along(&s, t.abs())
}
/// A scale that somebody chose, from its lowest value to its highest.
pub fn tinted(t: f64, scale: &[Rgb]) -> Rgb {
    if let [one] = scale { *one } else { along(scale, t) }
}
/// Scales of colours that have a name. The names say what they look like; the shades are Quod's own.
const SCALES: &[(&str, &[u32])] = &[
    ("Rainbow", &[0x3b3fc4, 0x2f86e0, 0x22b5ae, 0x4fbf4a, 0xb9c832, 0xf2b01e, 0xee6c26, 0xd42a2a]),
    ("DarkRainbow", &[0x3a4a8c, 0x3f7fa3, 0x4b8f62, 0x8a9a3e, 0xb98a35, 0xa8542f, 0x8f2f35]),
    ("SunsetColors", &[0x1c1033, 0x4b1d6b, 0x9b2a62, 0xdb5a35, 0xf59b2c, 0xfbd96b, 0xfffbe6]),
    ("TemperatureMap", &[0x2f55c8, 0x6fa3ea, 0xc4dcf3, 0xf4e6c4, 0xf2a35e, 0xd9402f]),
    ("ThermometerColors", &[0x2a2c8f, 0x4c83c9, 0xa9d0dd, 0xf0dca0, 0xe2804c, 0xa3202a]),
    ("BlueGreenYellow", &[0x2b2a72, 0x2a6b8e, 0x2f9c86, 0x7fc266, 0xf0e54a]),
    ("GreenBrownTerrain", &[0x1d4d2b, 0x5c8a3a, 0xb9b266, 0xa27845, 0x7a5436, 0xf4f1ea]),
    ("LakeColors", &[0x31295e, 0x37609e, 0x6aa6bf, 0xb7dcd2, 0xf6f4e0]),
    ("DeepSeaColors", &[0x1b0b33, 0x262a7a, 0x2c66b8, 0x5fb0dc, 0xd6f2f6]),
    ("SolarColors", &[0x4a0d0c, 0x9c2110, 0xdb5a12, 0xf5a21c, 0xfdf08a]),
    ("AvocadoColors", &[0x0d1f10, 0x24592a, 0x5f9636, 0xb4c94a, 0xfaf3a0]),
    ("CherryTones", &[0x33070f, 0x8c1a2c, 0xcf4a52, 0xeea39c, 0xfdf0ec]),
    ("GrayTones", &[0x000000, 0xffffff]),
];
/// The scale with this name.
pub fn named(n: &str) -> Option<Vec<Rgb>> {
    SCALES.iter().find(|s| s.0 == n).map(|s| s.1.iter().map(|h| hex(*h)).collect())
}
pub fn names() -> String {
    SCALES.iter().map(|s| format!("\"{}\"", s.0)).collect::<Vec<_>>().join(", ")
}
/// Is white the ink to write on it? The relative luminance of WCAG 2, against the middle between black and white.
pub fn is_dark(c: Rgb) -> bool {
    let l = c.map(|v| { let v = v as f64 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } });
    0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2] < 0.179
}
/// A colour of the palette as it is on light paper.
pub fn tone(k: usize) -> Rgb {
    hex(u32::from_str_radix(&SERIES[k % 8].0[1..], 16).unwrap_or(0))
}
pub fn css(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
/// Shade a colour by a light level in [0, 1], keeping some of it in shadow.
pub fn shade(c: Rgb, light: f64) -> Rgb {
    let k = 0.38 + 0.62 * light.clamp(0.0, 1.0);
    let w = (light - 0.86).max(0.0) * 0.9;
    std::array::from_fn(|i| ((c[i] as f64 * k) * (1.0 - w) + 255.0 * w).round().clamp(0.0, 255.0) as u8)
}
