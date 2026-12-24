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

// ---------- dates, as days since the beginning of 1970 ----------
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// The number of a day in the calendar that is used today, also for the time before it was.
pub fn day(y: i64, m: i64, d: i64) -> i64 {
    // Years that begin in March have the leap day at their end; m may be any number of months
    let (y, m) = (y + (m - 3).div_euclid(12), (m - 3).rem_euclid(12));
    365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * m + 2) / 5 + d - 719_469
}
/// Year, month and day.
pub fn civil(n: i64) -> (i64, i64, i64) {
    let n = n + 719_468;
    let (era, e) = (n.div_euclid(146_097), n.rem_euclid(146_097));
    let y = (e - e / 1460 + e / 36_524 - e / 146_096) / 365;
    let d = e - (365 * y + y / 4 - y / 100);
    let m = (5 * d + 2) / 153;
    (era * 400 + y + i64::from(m > 9), if m > 9 { m - 9 } else { m + 3 }, d - (153 * m + 2) / 5 + 1)
}
fn clock(v: f64) -> (i64, i64) {
    // In whole minutes, so that 14:00 is not 13:59
    let min = (v * 1440.0).round() as i64;
    (min.div_euclid(1440), min.rem_euclid(1440))
}
/// `5 Mar 2024`, with the time if it is not midnight.
pub fn moment(v: f64) -> String {
    let (n, min) = clock(v);
    let (y, m, d) = civil(n);
    format!("{d} {} {y}{}", MONTHS[m as usize - 1], if min == 0 { String::new() } else { format!(" {:02}:{:02}", min / 60, min % 60) })
}
/// Ticks at the beginning of years, months, weeks, days or hours. The first says all that the others leave out.
pub fn date(lo: f64, hi: f64, n: f64) -> Vec<Tick> {
    let raw = (hi - lo) / n.max(1.0);
    // The calendar is worked out for a million years, and a picture has room for some ticks only
    if !(raw > 0.0 && lo > -1e8 && hi < 1e8) { return linear(lo, hi, n) }
    let month = |k: i64| day(1970, 1 + k, 1) as f64;
    let from = |v: f64| { let (y, m, _) = civil(v.floor() as i64); 12 * (y - 1970) + m - 1 };
    let minutes = [1, 2, 5, 10, 15, 30, 60, 120, 180, 360, 720].into_iter().find(|m| *m as f64 / 1440.0 >= raw * 0.999);
    let at: Vec<f64> = if let Some(m) = minutes {
        let st = m as f64 / 1440.0;
        ((lo / st - 1e-9).ceil() as i64..=(hi / st + 1e-9).floor() as i64).map(|k| k as f64 * st).collect()
    } else if let Some(d) = [1, 2, 7, 14].into_iter().find(|d| *d as f64 >= raw * 0.999) {
        // Weeks begin on Monday, as 5 January 1970 was one
        let off = if d >= 7 { 4 } else { 0 };
        (((lo - off as f64) / d as f64 - 1e-9).ceil() as i64..=((hi - off as f64) / d as f64 + 1e-9).floor() as i64).map(|k| (k * d + off) as f64).collect()
    } else {
        let every = [1, 2, 3, 6].into_iter().find(|m| *m as f64 * 30.5 >= raw * 0.999).unwrap_or_else(|| {
            let years = (raw / 365.25).max(1.0);
            let p = 10f64.powf(years.log10().floor());
            12 * [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * p).find(|y| *y >= years * 0.999).unwrap_or(10.0 * p) as i64
        });
        // Years are counted from 0, so that every tenth is 2010 and 2020
        (from(lo).div_euclid(every)..=from(hi).div_euclid(every) + 2).map(|k| month(k * every + if every > 12 { -(1970 * 12i64).rem_euclid(every) } else { 0 })).filter(|v| (lo - 1e-9..=hi + 1e-9).contains(v)).collect()
    };
    let long = raw > 14.1;
    let years = long && raw > 6.0 * 30.6;
    let mut last = None;
    at.into_iter().map(|v| {
        let (n, min) = clock(v);
        let (y, m, d) = civil(n);
        let name = MONTHS[m as usize - 1];
        let new = last.is_none_or(|l: (i64, i64)| l.0 != y);
        let other = last.is_none_or(|l: (i64, i64)| l.1 != n);
        last = Some((y, n));
        let label = if years { y.to_string() } else if long { if new { format!("{name} {y}") } else { name.into() } }
            else if min > 0 && !other { format!("{:02}:{:02}", min / 60, min % 60) }
            else { format!("{d} {name}{}{}", if new { format!(" {y}") } else { String::new() }, if min > 0 { format!(" {:02}:{:02}", min / 60, min % 60) } else { String::new() }) };
        Tick { at: v, label }
    }).collect()
}
