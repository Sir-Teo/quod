//! The arithmetic of chance. Whole numbers and fractions as long as they are of a sensible size, logarithms beyond that.
use quod_num::{Int, Rat};
use std::f64::consts::PI;

/// How many ways there are to choose k of n.
pub fn choose(n: u64, k: u64) -> Int {
    if k > n {
        return Int::from(0);
    }
    (0..k.min(n - k)).fold(Int::from(1), |a, j| (&a * &Int::from((n - j) as i64)).divrem(&Int::from(j as i64 + 1)).0)
}
/// The chance of each number of successes in n tries, over one denominator: the numerators, and how many ways there are.
pub fn tries(n: u64, p: &Rat) -> (Vec<Int>, Int) {
    let (a, b) = (p.num().clone(), p.den() - p.num());
    let power = |x: &Int| { let mut v = vec![Int::from(1)]; for _ in 0..n { let l = &v[v.len() - 1] * x; v.push(l); } v };
    let (a, b) = (power(&a), power(&b));
    let mut c = Int::from(1);
    let v = (0..=n).map(|k| {
        let x = &(&c * &a[k as usize]) * &b[(n - k) as usize];
        c = (&c * &Int::from((n - k) as i64)).divrem(&Int::from(k as i64 + 1)).0;
        x
    }).collect();
    (v, p.den().pow(n))
}
/// In how many ways n dice show each sum, from n on.
pub fn sums(n: u64, sides: u64) -> Vec<Int> {
    let mut v = vec![Int::from(1)];
    for _ in 0..n {
        let mut w = vec![Int::from(0); v.len() + sides as usize - 1];
        let mut run = Int::from(0);
        for (k, x) in w.iter_mut().enumerate() {
            if let Some(a) = v.get(k) { run = &run + a; }
            if k >= sides as usize { if let Some(a) = v.get(k - sides as usize) { run = &run - a; } }
            *x = run.clone();
        }
        v = w;
    }
    v
}
/// The chance that among n people no two have the same of `days` birthdays.
pub fn all_different(n: u64, days: u64) -> Rat {
    if n > days {
        return Rat::zero();
    }
    let top = (0..n).fold(Int::from(1), |a, k| &a * &Int::from((days - k) as i64));
    Rat::new(top, Int::from(days as i64).pow(n))
}
pub fn all_different_near(n: u64, days: u64) -> f64 {
    if n > days { 0.0 } else { (0..n).map(|k| (-(k as f64) / days as f64).ln_1p()).sum::<f64>().exp() }
}
/// How far the formula of Stirling for ln k! is from the truth. C. Loader, Fast and Accurate Computation of Binomial
/// Probabilities (2000): with this and `far` nothing large is taken away from anything large.
fn stirling(k: f64) -> f64 {
    if k < 16.0 {
        let ln: f64 = (2..=k as u64).map(|j| (j as f64).ln()).sum();
        return ln - ((k + 0.5) * k.ln() - k + 0.5 * (2.0 * PI).ln());
    }
    let y = 1.0 / (k * k);
    [1.0 / 12.0, -1.0 / 360.0, 1.0 / 1260.0, -1.0 / 1680.0, 1.0 / 1188.0].iter().rev().fold(0.0, |s, c| s * y + c) / k
}
/// x ln(x / m) + m - x, by its series where the two are close.
fn far(x: f64, m: f64) -> f64 {
    let v = (x - m) / (x + m);
    if v.abs() > 0.5 {
        return x * (x / m).ln() + m - x;
    }
    let (mut s, mut t) = ((x - m) * v, 2.0 * x * v);
    for j in 1..30 {
        t *= v * v;
        s += t / (2 * j + 1) as f64;
    }
    s
}
/// The chance of k successes in n tries.
fn binomial(n: f64, k: f64, p: f64) -> f64 {
    if k == 0.0 { return (n * (-p).ln_1p()).exp(); }
    if k == n { return (n * p.ln()).exp(); }
    let e = stirling(n) - stirling(k) - stirling(n - k) - far(k, n * p) - far(n - k, n * (1.0 - p));
    e.exp() * (n / (2.0 * PI * k * (n - k))).sqrt()
}
/// The chance of k events if m come on average.
pub fn events(k: f64, m: f64) -> f64 {
    if k == 0.0 { (-m).exp() } else { (-stirling(k) - far(k, m)).exp() / (2.0 * PI * k).sqrt() }
}
/// The chance of from a to b successes in many tries, added up from its largest part outwards.
pub fn long(n: u64, p: f64, a: u64, b: u64) -> f64 {
    let mode = (((n + 1) as f64 * p) as u64).clamp(a, b);
    let (top, q) = (binomial(n as f64, mode as f64, p), 1.0 - p);
    let (mut s, mut t, mut k) = (top, top, mode);
    while k < b && t > s * 1e-18 {
        t *= (n - k) as f64 / (k + 1) as f64 * p / q;
        s += t;
        k += 1;
    }
    (t, k) = (top, mode);
    while k > a && t > s * 1e-18 {
        t *= k as f64 / (n - k + 1) as f64 * q / p;
        s += t;
        k -= 1;
    }
    s.min(1.0)
}
/// The part of the normal distribution above z, also far out where it is tiny: the continued fraction of Laplace beyond 1,
/// where one half less the series of Marsaglia would lose digits.
pub fn above(z: f64) -> f64 {
    if z < 0.0 {
        return 1.0 - above(-z);
    }
    let bell = (-0.5 * z * z).exp() / (2.0 * PI).sqrt();
    if z > 1.0 {
        return bell / (1..600).rev().fold(z, |f, k| z + k as f64 / f);
    }
    let (mut t, mut s, mut k) = (z, z, 1.0);
    while t > s * 1e-17 {
        k += 2.0;
        t *= z * z / k;
        s += t;
    }
    0.5 - s * bell
}
/// z with this part of the normal distribution below it, by halving and then by Newton.
pub fn quantile(p: f64) -> f64 {
    if p > 0.5 {
        return -quantile(1.0 - p);
    }
    let (mut lo, mut hi) = (-40.0, 0.0);
    for _ in 0..200 {
        let m = 0.5 * (lo + hi);
        if above(-m) < p { lo = m } else { hi = m }
    }
    0.5 * (lo + hi)
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Worked out with mpmath at 30 digits.
    #[test]
    fn agrees_with_mpmath() {
        let near = |a: f64, b: f64| assert!((a - b).abs() <= 4e-15 * b.abs(), "{a} {b}");
        near(above(2.0), 0.022750131948179207);
        near(above(1.0), 0.15865525393145705);
        near(above(6.0), 9.865876450376981e-10);
        near(above(30.0), 4.906713927148187e-198);
        near(quantile(0.975), 1.959963984540054);
        near(events(5.0, 3.0), 0.10081881344492448);
        near(events(200.0, 150.0), 1.5038027878284029e-5);
        near(long(1_000_000, 0.5, 500_000, 500_000), 0.0007978843613317501);
        near(long(20_000, 0.001, 30, 20_000), 0.021761909841812965);
    }
}
