//! Curves of chance in machine numbers: how much of the normal curve, of t, F and chi-square lies beyond a place, and the way
//! back, for tests, models and measurements alike. Every one was compared with mpmath at 30 digits, see tests/curves.tsv.
use std::f64::consts::PI;

/// Lanczos, with the nine coefficients of G. Pugh for g = 7.
pub fn ln_gamma(x: f64) -> f64 {
    const C: [f64; 9] = [0.999_999_999_999_809_9, 676.520_368_121_885_1, -1_259.139_216_722_402_8, 771.323_428_777_653_1, -176.615_029_162_140_6, 12.507_343_278_686_905, -0.138_571_095_265_720_12, 9.984_369_578_019_572e-6, 1.505_632_735_149_311_6e-7];
    if x < 0.5 { return (PI / (PI * x).sin()).abs().ln() - ln_gamma(1.0 - x) }
    let x = x - 1.0;
    let t = x + 7.5;
    let s = C[1..].iter().enumerate().fold(C[0], |s, (k, c)| s + c / (x + k as f64 + 1.0));
    0.5 * (2.0 * PI).ln() + (x + 0.5) * t.ln() - t + s.ln()
}
/// ln C(n, k)
pub fn ln_choose(n: f64, k: f64) -> f64 {
    ln_gamma(n + 1.0) - ln_gamma(k + 1.0) - ln_gamma(n - k + 1.0)
}
/// The part of the beta curve below x, by its continued fraction from the side where that ends quickly.
pub fn beta(x: f64, a: f64, b: f64) -> f64 {
    beta_of(x, 1.0 - x, a, b)
}
/// `y` is 1 - x, from whoever knows it with all digits.
fn beta_of(x: f64, y: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 { return 0.0 }
    if y <= 0.0 { return 1.0 }
    if x > (a + 1.0) / (a + b + 2.0) { return 1.0 - beta_low(y, b, a) }
    beta_low(x, a, b)
}
fn beta_low(x: f64, a: f64, b: f64) -> f64 {
    let front = (ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * x.ln() + b * (-x).ln_1p()).exp() / a;
    let small = |v: f64| if v.abs() < 1e-300 { 1e-300 } else { v };
    let (mut c, mut d) = (1.0, 1.0 / small(1.0 - (a + b) * x / (a + 1.0)));
    let mut h = d;
    for m in 1..200_000 {
        let m = m as f64;
        for e in [m * (b - m) * x / ((a + 2.0 * m - 1.0) * (a + 2.0 * m)), -(a + m) * (a + b + m) * x / ((a + 2.0 * m) * (a + 2.0 * m + 1.0))] {
            d = 1.0 / small(1.0 + e * d);
            c = small(1.0 + e / c);
            h *= c * d;
        }
        if (c * d - 1.0).abs() < 1e-16 { break }
    }
    front * h
}
/// The part of the gamma curve with this shape above x.
fn gamma_above(a: f64, x: f64) -> f64 {
    if x <= 0.0 { return 1.0 }
    let front = (a * x.ln() - x - ln_gamma(a)).exp();
    if x < a + 1.0 {
        let (mut t, mut s, mut n) = (1.0 / a, 1.0 / a, a);
        while t > s * 1e-17 { n += 1.0; t *= x / n; s += t; }
        return 1.0 - front * s;
    }
    let mut b = x + 1.0 - a;
    let (mut c, mut d) = (1e300, 1.0 / b);
    let mut h = d;
    for k in 1..100_000 {
        let e = -(k as f64) * (k as f64 - a);
        b += 2.0;
        d = 1.0 / (e * d + b);
        c = b + e / c;
        h *= d * c;
        if (d * c - 1.0).abs() < 1e-16 { break }
    }
    front * h
}
/// Above z on the normal curve.
pub fn normal(z: f64) -> f64 {
    let half = 0.5 * gamma_above(0.5, 0.5 * z * z);
    if z > 0.0 { half } else { 1.0 - half }
}
/// Above t with this many degrees of freedom.
pub fn t(t: f64, df: f64) -> f64 {
    let half = 0.5 * beta_of(df / (df + t * t), t * t / (df + t * t), 0.5 * df, 0.5);
    if t > 0.0 { half } else { 1.0 - half }
}
pub fn chi(x: f64, df: f64) -> f64 {
    gamma_above(0.5 * df, 0.5 * x)
}
pub fn f(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 { 1.0 } else { beta_of(b / (b + a * x), a * x / (b + a * x), 0.5 * b, 0.5 * a) }
}
/// The place above which the part p lies, for a curve that falls from `lo` to `hi`.
pub fn place(above: impl Fn(f64) -> f64, p: f64, mut lo: f64, mut hi: f64) -> f64 {
    while above(hi) > p && hi < 1e12 { hi *= 2.0; }
    for _ in 0..200 {
        let m = 0.5 * (lo + hi);
        if m == lo || m == hi { break }
        if above(m) > p { lo = m } else { hi = m }
    }
    0.5 * (lo + hi)
}
pub fn normal_place(p: f64) -> f64 {
    if p > 0.5 { -normal_place(1.0 - p) } else { place(normal, p, 0.0, 10.0) }
}
pub fn t_place(p: f64, df: f64) -> f64 {
    place(|x| t(x, df), p, 0.0, 10.0)
}
/// Below t where the true difference is `d` standard errors. R. Lenth, Algorithm AS 243 (1989).
fn t_moved(x: f64, df: f64, d: f64) -> f64 {
    if x < 0.0 { return 1.0 - t_moved(-x, df, -d) }
    let (y, l) = (x * x / (x * x + df), 0.5 * d * d);
    let mut sum = 0.0;
    // From the largest weight outwards nothing is lost where the first weights are too small for a machine number
    let top = l.floor().max(0.0) as i64;
    let term = |j: i64| {
        let j = j as f64;
        let p = (-l + if j > 0.0 { j * l.ln() } else { 0.0 } - ln_gamma(j + 1.0)).exp();
        let q = d / 2f64.sqrt() * (-l + if j > 0.0 { j * l.ln() } else { 0.0 } - ln_gamma(j + 1.5)).exp();
        (p * beta(y, j + 0.5, 0.5 * df) + q * beta(y, j + 1.0, 0.5 * df), p + q.abs())
    };
    for j in (0..=top).rev() { let (v, w) = term(j); sum += v; if w < 1e-18 { break } }
    for j in top + 1..top + 2000 { let (v, w) = term(j); sum += v; if w < 1e-18 { break } }
    (normal(d) + 0.5 * sum).clamp(0.0, 1.0)
}
/// The chance that a two-sided test with t finds a difference of `d` standard errors.
pub fn t_power(d: f64, df: f64, alpha: f64, both: bool) -> f64 {
    let c = t_place(if both { alpha / 2.0 } else { alpha }, df);
    1.0 - t_moved(c, df, d) + if both { t_moved(-c, df, d) } else { 0.0 }
}
/// The chances of 0 to n successes in n tries.
pub fn binomial(n: u64, p: f64) -> Vec<f64> {
    (0..=n).map(|k| {
        if p <= 0.0 { return (k == 0) as i64 as f64 }
        if p >= 1.0 { return (k == n) as i64 as f64 }
        (ln_choose(n as f64, k as f64) + k as f64 * p.ln() + (n - k) as f64 * (-p).ln_1p()).exp()
    }).collect()
}

#[cfg(test)]
mod tests {
    /// Name, up to three numbers, and what mpmath says at 30 digits.
    #[test]
    fn the_curves_are_those_of_mpmath() {
        let mut n = 0;
        for l in include_str!("../tests/curves.tsv").lines().filter(|l| !l.starts_with('#')) {
            let w: Vec<&str> = l.split('\t').collect();
            let v: Vec<f64> = w[1..].iter().map(|x| x.parse().unwrap()).collect();
            let got = match w[0] { "normal" => super::normal(v[0]), "t" => super::t(v[0], v[1]), "chi" => super::chi(v[0], v[1]), "f" => super::f(v[0], v[1], v[2]), "power" => super::t_power(v[0], v[1], v[2], true), _ => panic!("{l}") };
            let want = v[v.len() - 1];
            assert!((got - want).abs() <= 2e-11 * want.abs(), "{l}: {got}");
            n += 1;
        }
        assert!(n > 200);
    }
}
