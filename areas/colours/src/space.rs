//! The systems of colours, and the way from one to the other. White is that of the screen, D65.
use crate::read::Rgb;

pub fn from_hsv([h, s, v]: [f64; 3]) -> Rgb {
    let h = h.rem_euclid(360.0) / 60.0;
    [5.0, 3.0, 1.0].map(|n: f64| { let k = (n + h) % 6.0; v - v * s * k.min(4.0 - k).clamp(0.0, 1.0) })
}
/// Hue in degrees, the largest and the smallest of the three.
pub fn hue(c: Rgb) -> (f64, f64, f64) {
    let [r, g, b] = c;
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = hi - lo;
    let h = if d < 1e-12 { 0.0 } else if hi == r { ((g - b) / d).rem_euclid(6.0) } else if hi == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    (h * 60.0, hi, lo)
}
pub fn hsv(c: Rgb) -> [f64; 3] {
    let (h, hi, lo) = hue(c);
    [h, if hi == 0.0 { 0.0 } else { (hi - lo) / hi }, hi]
}
pub fn hsl(c: Rgb) -> [f64; 3] {
    let (h, hi, lo) = hue(c);
    let (l, d) = ((hi + lo) / 2.0, hi - lo);
    [h, if d < 1e-12 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) }, l]
}
pub fn from_hsl([h, s, l]: [f64; 3]) -> Rgb {
    let a = s * l.min(1.0 - l);
    [0.0, 8.0, 4.0].map(|n: f64| { let k = (n + h / 30.0).rem_euclid(12.0); l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0) })
}
pub fn cmyk(c: Rgb) -> [f64; 4] {
    let k = 1.0 - c[0].max(c[1]).max(c[2]);
    let part = |x: f64| if k >= 1.0 { 0.0 } else { (1.0 - x - k) / (1.0 - k) };
    [part(c[0]), part(c[1]), part(c[2]), k]
}
pub fn from_cmyk([c, m, y, k]: [f64; 4]) -> Rgb {
    [c, m, y].map(|x| (1.0 - x) * (1.0 - k))
}
/// How much light a screen gives for a number, and back: the curve of sRGB.
pub fn linear(c: Rgb) -> Rgb {
    c.map(|x| if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) })
}
pub fn curved(c: Rgb) -> Rgb {
    c.map(|x| if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 })
}
fn times(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    m.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2])
}
/// IEC 61966-2-1, from linear light.
pub fn xyz(c: Rgb) -> [f64; 3] {
    times([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]], linear(c))
}
/// Linear light; below 0 or above 1 where the screen has no such colour.
pub fn light(v: [f64; 3]) -> Rgb {
    times([[3.2406255, -1.5372080, -0.4986286], [-0.9689307, 1.8757561, 0.0415175], [0.0557101, -0.2040211, 1.0569959]], v)
}
const WHITE: [f64; 3] = [0.9505, 1.0, 1.089];
pub fn lab(c: Rgb) -> [f64; 3] {
    lab_of(xyz(c), WHITE)
}
fn lab_of(v: [f64; 3], white: [f64; 3]) -> [f64; 3] {
    let f = |k: usize| { let t = v[k] / white[k]; if t > 216.0 / 24389.0 { t.cbrt() } else { (24389.0 / 27.0 * t + 16.0) / 116.0 } };
    let (x, y, z) = (f(0), f(1), f(2));
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}
pub fn from_lab(v: [f64; 3]) -> Rgb {
    curved_all(light(of_lab(v, WHITE)))
}
fn of_lab([l, a, b]: [f64; 3], white: [f64; 3]) -> [f64; 3] {
    let y = (l + 16.0) / 116.0;
    let f = |t: f64| if t > 6.0 / 29.0 { t.powi(3) } else { (116.0 * t - 16.0) * 27.0 / 24389.0 };
    [f(y + a / 500.0) * white[0], f(y) * white[1], f(y - b / 200.0) * white[2]]
}
// CSS measures Lab from the white of paper, D50, and crosses over by the way of Bradford (CSS Color 4, sample code)
const PAPER: [f64; 3] = [0.3457 / 0.3585, 1.0, (1.0 - 0.3457 - 0.3585) / 0.3585];
pub fn paper_lab(c: Rgb) -> [f64; 3] {
    let m = [[1.0479297925449969, 0.022946870601609652, -0.05019226628920524], [0.02962780877005599, 0.9904344267538799, -0.017073799063418826], [-0.009243040646204504, 0.015055191490298152, 0.7518742814281371]];
    lab_of(times(m, xyz(c)), PAPER)
}
pub fn from_paper_lab(v: [f64; 3]) -> Rgb {
    let m = [[0.955473421488075, -0.02309845494876471, 0.06325924320057072], [-0.0283697093338637, 1.0099953980813041, 0.021041441191917323], [0.012314014864481998, -0.020507649298898964, 1.330365926242124]];
    curved_all(light(times(m, of_lab(v, PAPER))))
}
/// As `curved`, with numbers below 0 left below 0, so that they can be told.
fn curved_all(c: Rgb) -> Rgb {
    c.map(|x| if x < 0.0 { x * 12.92 } else { curved([x; 3])[0] })
}
/// OKLab, where equal steps look alike: from linear light to the three cones and on, with the matrices of CSS Color 4, 10.
pub fn oklab(c: Rgb) -> [f64; 3] {
    let v = times([[0.412221469471, 0.536332537262, 0.051445993268], [0.211903495818, 0.680699550645, 0.107396953537], [0.08830245919, 0.281718839136, 0.629978701674]], linear(c)).map(f64::cbrt);
    times([[0.210454268309, 0.793617774702, -0.004072043012], [1.977998532431, -2.428592242049, 0.450593709617], [0.025904042466, 0.782771712458, -0.808675754923]], v)
}
pub fn from_oklab(v: [f64; 3]) -> Rgb {
    let v = times([[1.0, 0.396337777376, 0.21580375731], [1.0, -0.105561345816, -0.063854172826], [1.0, -0.08948417753, -1.291485548019]], v).map(|x| x.powi(3));
    curved_all(times([[4.076741636076, -3.307711539258, 0.230969903182], [-1.268437973285, 2.609757349288, -0.341319376003], [-0.004196076139, -0.703418617936, 1.707614694075]], v))
}
/// Lightness, strength and hue of a, b in the plane, and back.
pub fn polar([l, a, b]: [f64; 3]) -> [f64; 3] {
    [l, a.hypot(b), b.atan2(a).to_degrees().rem_euclid(360.0)]
}
pub fn square([l, c, h]: [f64; 3]) -> [f64; 3] {
    let (s, k) = h.to_radians().sin_cos();
    [l, c * k, c * s]
}
/// Nothing for what no screen shows; a thousandth is the rounding of the figures that somebody typed.
pub fn on_screen(c: Rgb) -> Option<Rgb> {
    c.iter().all(|x| (-0.006..=1.006).contains(x)).then(|| c.map(|x| x.clamp(0.0, 1.0)))
}
/// How bright a colour is for the eye, from 0 to 1: WCAG 2.2.
pub fn bright(c: Rgb) -> f64 {
    let [r, g, b] = linear(c);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (x, y) = (bright(a), bright(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}
/// How far apart two colours look: CIEDE2000, after Sharma, Wu and Dalal.
pub fn differ(p: [f64; 3], q: [f64; 3]) -> f64 {
    let chroma = |v: [f64; 3], g: f64| (v[1] * g).hypot(v[2]);
    let m7 = ((chroma(p, 1.0) + chroma(q, 1.0)) / 2.0).powi(7);
    let far = 25f64.powi(7);
    let g = 1.0 + 0.5 * (1.0 - (m7 / (m7 + far)).sqrt());
    let turn = |v: [f64; 3]| if v[1] == 0.0 && v[2] == 0.0 { 0.0 } else { v[2].atan2(v[1] * g).to_degrees().rem_euclid(360.0) };
    let (c1, c2, h1, h2) = (chroma(p, g), chroma(q, g), turn(p), turn(q));
    let grey = c1 * c2 == 0.0;
    let dh = if grey { 0.0 } else if (h2 - h1).abs() <= 180.0 { h2 - h1 } else if h2 > h1 { h2 - h1 - 360.0 } else { h2 - h1 + 360.0 };
    let hm = if grey { h1 + h2 } else if (h2 - h1).abs() <= 180.0 { (h1 + h2) / 2.0 } else if h1 + h2 < 360.0 { (h1 + h2 + 360.0) / 2.0 } else { (h1 + h2 - 360.0) / 2.0 };
    let (dl, dc, dh) = (q[0] - p[0], c2 - c1, 2.0 * (c1 * c2).sqrt() * (dh.to_radians() / 2.0).sin());
    let (lm, cm) = ((p[0] + q[0]) / 2.0, (c1 + c2) / 2.0);
    let cos = |d: f64| d.to_radians().cos();
    let t = 1.0 - 0.17 * cos(hm - 30.0) + 0.24 * cos(2.0 * hm) + 0.32 * cos(3.0 * hm + 6.0) - 0.2 * cos(4.0 * hm - 63.0);
    let l50 = (lm - 50.0).powi(2);
    let (sl, sc, sh) = (1.0 + 0.015 * l50 / (20.0 + l50).sqrt(), 1.0 + 0.045 * cm, 1.0 + 0.015 * cm * t);
    let c7 = cm.powi(7);
    let rt = -2.0 * (c7 / (c7 + far)).sqrt() * (60.0 * (-((hm - 275.0) / 25.0).powi(2)).exp()).to_radians().sin();
    ((dl / sl).powi(2) + (dc / sc).powi(2) + (dh / sh).powi(2) + rt * dc / sc * dh / sh).sqrt()
}
/// What the three kinds of cones make of light of one wavelength in nanometres: the CIE 1931 observer in the fit of Wyman,
/// Sloan and Shirley.
pub fn seen(w: f64) -> [f64; 3] {
    let g = |m: f64, a: f64, b: f64| (-0.5 * ((w - m) / if w < m { a } else { b }).powi(2)).exp();
    [1.056 * g(599.8, 37.9, 31.0) + 0.362 * g(442.0, 16.0, 26.7) - 0.065 * g(501.1, 20.4, 26.2), 0.821 * g(568.8, 46.9, 40.5) + 0.286 * g(530.9, 16.3, 31.1), 1.217 * g(437.0, 11.8, 36.0) + 0.681 * g(459.0, 26.0, 13.8)]
}
/// The light of a black body, by Planck.
pub fn glow(kelvin: f64) -> [f64; 3] {
    (0..=94).map(|k| 360.0 + 5.0 * k as f64).fold([0.0; 3], |s, w| {
        let p = (w / 500.0).powi(-5) / (1.438776877e7 / (w * kelvin)).exp_m1();
        let v = seen(w);
        [s[0] + v[0] * p, s[1] + v[1] * p, s[2] + v[2] * p]
    })
}
/// As bright as the screen can show it, and whether a part had to be cut off because the screen has no such colour.
pub fn brightest(v: [f64; 3]) -> (Rgb, bool) {
    let c = light(v);
    let top = c[0].max(c[1]).max(c[2]).max(1e-300);
    (curved(c.map(|x| (x / top).max(0.0))), c.iter().any(|x| *x < -0.01 * top))
}
/// How a colour looks to somebody without one kind of cones: Machado, Oliveira and Fernandes, for the full strength.
pub fn without(kind: &str, c: Rgb) -> Rgb {
    let m = match kind {
        "red" => [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
        "green" => [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
        _ => [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
    };
    curved(times(m, linear(c)).map(|x| x.clamp(0.0, 1.0)))
}
/// `t` of the way from `a` to `b`, in the numbers of the screen.
pub fn between(a: Rgb, b: Rgb, t: f64) -> Rgb {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}
