//! Where to put axis ticks and how to write the numbers.
use std::f64::consts::PI;

#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    pub at: f64,
    /// Empty for a minor tick.
    pub label: String,
}
const MINUS: char = '−';

/// A number for people: true minus sign, thin grouping, powers of ten past 1e6.
pub fn number(v: f64, digits: usize) -> String {
    if v == 0.0 { return "0".into() }
    if !v.is_finite() { return if v.is_nan() { "undefined".into() } else if v > 0.0 { "∞".into() } else { format!("{MINUS}∞") } }
    let e = format!("{:.*e}", digits.max(1) - 1, v.abs());
    let (m, x) = e.split_once('e').unwrap();
    let x: i32 = x.parse().unwrap();
    let trim = |s: &str| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() };
    let body = if (-4..7).contains(&x) {
        let r: f64 = e.parse().unwrap();
        group(&trim(&format!("{:.*}", (digits as i32 - 1 - x).max(0) as usize, r)))
    } else {
        let m = trim(m);
        if m == "1" { format!("10{}", sup(x)) } else { format!("{m}×10{}", sup(x)) }
    };
    if v < 0.0 { format!("{MINUS}{body}") } else { body }
}
fn group(s: &str) -> String {
    let (w, f) = s.split_once('.').map_or((s, None), |(w, f)| (w, Some(f)));
    if w.len() < 5 { return s.into() }
    let mut out = String::new();
    for (i, c) in w.chars().enumerate() {
        if i > 0 && (w.len() - i) % 3 == 0 { out.push(',') }
        out.push(c);
    }
    if let Some(f) = f { out.push('.'); out.push_str(f) }
    out
}
pub fn sup(n: i32) -> String {
    n.to_string().chars().map(|c| match c { '-' => '⁻', c => ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c as usize - '0' as usize] }).collect()
}
/// p Pi / q in words the eye can read: "3π/2".
pub fn pi_label(p: i64, q: i64) -> String {
    let g = gcd(p.abs(), q).max(1);
    let (p, q) = (p / g, q / g);
    if p == 0 { return "0".into() }
    let n = if p.abs() == 1 { String::new() } else { p.abs().to_string() };
    format!("{}{n}π{}", if p < 0 { "−" } else { "" }, if q == 1 { String::new() } else { format!("/{q}") })
}
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// A round step so that about `n` of them cover `w`.
pub fn step(w: f64, n: f64) -> f64 {
    let raw = w / n.max(1.0);
    let p = 10f64.powf(raw.log10().floor());
    for k in [1.0, 2.0, 2.5, 5.0, 10.0] {
        if k * p >= raw * 0.999 { return k * p }
    }
    10.0 * p
}
pub fn linear(lo: f64, hi: f64, n: f64) -> Vec<Tick> {
    let st = step(hi - lo, n);
    if !(st > 0.0 && st.is_finite()) || (hi - lo) / st > 1000.0 { return vec![] }
    let (a, b) = ((lo / st - 1e-9).ceil(), (hi / st + 1e-9).floor());
    let big = lo.abs().max(hi.abs());
    // enough digits to tell neighbours apart, never more
    let digits = ((big / st).log10().floor() as i32 + if (st / 10f64.powf(st.log10().floor()) - 2.5).abs() < 0.01 { 2 } else { 1 }).clamp(1, 15) as usize;
    (0..=(b - a) as i64).map(|k| { let v = (a + k as f64) * st; let v = if v.abs() < st * 1e-9 { 0.0 } else { v }; Tick { at: v, label: number(v, digits + 1) } }).collect()
}
/// Ticks at multiples of Pi.
pub fn pi(lo: f64, hi: f64, n: f64) -> Vec<Tick> {
    let raw = (hi - lo) / PI / n.max(1.0);
    let (p, q) = [(1, 12), (1, 6), (1, 4), (1, 3), (1, 2), (1, 1), (2, 1), (5, 1), (10, 1), (20, 1), (50, 1)].into_iter().find(|(p, q)| *p as f64 / *q as f64 >= raw * 0.999).unwrap_or((0, 1));
    if p == 0 || raw < 1.0 / 40.0 { return linear(lo, hi, n) }
    let st = PI * p as f64 / q as f64;
    let (a, b) = ((lo / st - 1e-9).ceil() as i64, (hi / st + 1e-9).floor() as i64);
    (a..=b).map(|k| Tick { at: k as f64 * st, label: pi_label(k * p, q) }).collect()
}
pub fn log(lo: f64, hi: f64, n: f64) -> Vec<Tick> {
    let (a, b) = (lo.log10(), hi.log10());
    let mut out = vec![];
    if b - a < 0.7 {
        return linear(lo, hi, n);
    }
    let every = ((b - a) / n).ceil().max(1.0) as i32;
    for k in a.floor() as i32..=b.ceil() as i32 {
        for m in 1..10 {
            let v = m as f64 * 10f64.powi(k);
            if v < lo * (1.0 - 1e-9) || v > hi * (1.0 + 1e-9) { continue }
            let major = m == 1 && k.rem_euclid(every) == 0;
            let some = every == 1 && b - a < 2.5 && (m == 2 || m == 5);
            let label = if !(major || some) { String::new() } else { number(v, 1) };
            if m == 1 || every == 1 { out.push(Tick { at: v, label }) }
        }
    }
    out
}
