//! The curves of what is known: beta for a share, gamma for a rate, t and normal for an average, and their quantiles.
use quod_area::tails;

/// A share between 0 and 1 of which a - 1 yes and b - 1 no were seen from an even start.
#[derive(Clone, Copy, PartialEq)]
pub struct Beta {
    pub a: f64,
    pub b: f64,
}
impl Beta {
    pub fn mean(self) -> f64 {
        self.a / (self.a + self.b)
    }
    pub fn sd(self) -> f64 {
        let n = self.a + self.b;
        (self.a * self.b / (n * n * (n + 1.0))).sqrt()
    }
    /// The chance that the share is below x.
    pub fn below(self, x: f64) -> f64 {
        tails::beta(x, self.a, self.b).clamp(0.0, 1.0)
    }
    pub fn place(self, p: f64) -> f64 {
        halve(|x| self.below(x), p, 0.0, 1.0)
    }
    pub fn height(self, x: f64) -> f64 {
        if x <= 0.0 || x >= 1.0 { return 0.0 }
        ((self.a - 1.0) * x.ln() + (self.b - 1.0) * (-x).ln_1p() - self.ln_whole()).exp()
    }
    pub fn ln_whole(self) -> f64 {
        tails::ln_gamma(self.a) + tails::ln_gamma(self.b) - tails::ln_gamma(self.a + self.b)
    }
    /// The highest point, where there is one.
    pub fn top(self) -> Option<f64> {
        (self.a >= 1.0 && self.b >= 1.0 && self.a + self.b > 2.0).then(|| (self.a - 1.0) / (self.a + self.b - 2.0))
    }
    /// Places x with weights that add up to 1, for means over this curve. On the scale of ln(x/(1 - x)) every such curve is
    /// smooth and falls off quickly on both sides, and there equal steps give nearly all digits of a machine number.
    pub fn grid(self, finest: f64) -> Vec<(f64, f64)> {
        let ln = |t: f64| -self.a * (-t).exp().ln_1p() - self.b * t.exp().ln_1p() - self.ln_whole();
        let mid = (self.a / self.b).ln();
        let top = ln(mid);
        let end = |way: f64| { let mut d = 0.5; while ln(mid + way * d) > top - 40.0 { d *= 1.25; } mid + way * d };
        let (lo, hi) = (end(-1.0), end(1.0));
        let width = (1.0 / self.a + 1.0 / self.b).sqrt().min(finest);
        let n = (((hi - lo) / width * 5.0) as usize).clamp(200, 6000);
        let h = (hi - lo) / n as f64;
        (0..=n).map(|k| lo + h * k as f64).map(|t| (1.0 / (1.0 + (-t).exp()), ln(t).exp() * h)).collect()
    }
}
/// The chance that the second share is above the first.
pub fn above(a: Beta, b: Beta) -> f64 {
    let fine = (1.0 / b.a + 1.0 / b.b).sqrt();
    a.grid(fine).iter().map(|(x, w)| w * (1.0 - b.below(*x))).sum::<f64>().clamp(0.0, 1.0)
}
/// Below which difference, second minus first, the part p lies.
pub fn difference(a: Beta, b: Beta, p: f64) -> f64 {
    let g = a.grid((1.0 / b.a + 1.0 / b.b).sqrt());
    halve(|d| g.iter().map(|(x, w)| w * b.below(x + d)).sum(), p, -1.0, 1.0)
}
/// A rate: gamma with this shape, for so much time.
pub fn rate_below(x: f64, shape: f64, time: f64) -> f64 {
    if x <= 0.0 { 0.0 } else { 1.0 - tails::chi(2.0 * x * time, 2.0 * shape) }
}
pub fn rate_place(p: f64, shape: f64, time: f64) -> f64 {
    let mut hi = (shape + 10.0) / time;
    while rate_below(hi, shape, time) < p { hi *= 2.0; }
    halve(|x| rate_below(x, shape, time), p, 0.0, hi)
}
/// Where a curve that climbs reaches p.
pub fn halve(f: impl Fn(f64) -> f64, p: f64, mut lo: f64, mut hi: f64) -> f64 {
    for _ in 0..60 {
        let m = 0.5 * (lo + hi);
        if m == lo || m == hi || hi - lo < 1e-13 * hi.abs() { break }
        if f(m) < p { lo = m } else { hi = m }
    }
    0.5 * (lo + hi)
}
/// The chance that the average of the first group is above that of the second, each with its own t curve: middle, standard
/// error, degrees of freedom.
pub fn means_above(a: [f64; 3], b: [f64; 3]) -> f64 {
    let n = a[2];
    let ln = tails::ln_gamma(0.5 * (n + 1.0)) - tails::ln_gamma(0.5 * n) - 0.5 * (n * std::f64::consts::PI).ln();
    let height = |t: f64| (ln - 0.5 * (n + 1.0) * (t * t / n).ln_1p()).exp();
    // With t = sinh s the long ends fall off quickly, and equal steps are enough
    let h = 0.02 * (b[1] / a[1]).clamp(0.1, 1.0);
    let far = (45.0 / n + 4.0).min(45.0);
    let k = (far / h) as i64;
    (-k..=k).map(|k| k as f64 * h).map(|s| { let t = s.sinh(); h * s.cosh() * height(t) * (1.0 - tails::t((a[0] + a[1] * t - b[0]) / b[1], b[2])) }).sum::<f64>().clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The other way, for whole parameters: a sum of positive terms.
    fn summed(a: Beta, b: Beta) -> f64 {
        (0..b.a as i64).map(|i| {
            let i = i as f64;
            (Beta { a: a.a + i, b: a.b + b.b }.ln_whole() - (b.b + i).ln() - Beta { a: 1.0 + i, b: b.b }.ln_whole() - a.ln_whole()).exp()
        }).sum()
    }
    #[test]
    fn the_integral_and_the_sum_agree() {
        for (k, n, l, m) in [(12, 100, 18, 110), (0, 3, 1, 2), (7, 10, 3, 10), (200, 5000, 250, 5000), (0, 1000, 2, 1000), (5, 5, 1, 900)] {
            let (a, b) = (Beta { a: k as f64 + 1.0, b: (n - k) as f64 + 1.0 }, Beta { a: l as f64 + 1.0, b: (m - l) as f64 + 1.0 });
            let (x, y) = (above(a, b), summed(a, b));
            assert!((x - y).abs() < 1e-9, "{k}/{n} {l}/{m}: {x} {y}");
            assert!((above(b, a) + x - 1.0).abs() < 1e-9);
        }
    }
    #[test]
    fn a_place_leads_back() {
        let b = Beta { a: 8.0, b: 4.0 };
        assert!((b.below(b.place(0.3)) - 0.3).abs() < 1e-11);
        assert!((rate_below(rate_place(0.975, 4.0, 5.0), 4.0, 5.0) - 0.975).abs() < 1e-11);
        assert!((b.grid(1.0).iter().map(|g| g.0 * g.1).sum::<f64>() - 2.0 / 3.0).abs() < 1e-12);
    }
}
