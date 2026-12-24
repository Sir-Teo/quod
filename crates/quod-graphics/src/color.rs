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
