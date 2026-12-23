//! Statistics of a list of exact numbers. Means, variances, slopes and test statistics stay
//! rational (squared where a root would appear), so rounding happens once, at the very end.
use crate::dist::{t_two_tail, z_two_tail, Dist};
use crate::num::{fr, r, Num};
use quod_num::{Ball, Int, Rat};

type Res<T> = Result<T, String>;

pub fn sum(v: &[Rat]) -> Rat {
    // Pairwise, so denominators stay small for longer
    match v {
        [] => r(0),
        [a] => a.clone(),
        _ => sum(&v[..v.len() / 2]) + sum(&v[v.len() / 2..]),
    }
}
pub fn mean(v: &[Rat]) -> Rat {
    sum(v) / r(v.len() as i64)
}
/// Sum of squared distances from the mean.
pub fn sxx(v: &[Rat]) -> Rat {
    sxy(v, v)
}
pub fn sxy(x: &[Rat], y: &[Rat]) -> Rat {
    let xy: Vec<Rat> = x.iter().zip(y).map(|(a, b)| a * b).collect();
    sum(&xy) - sum(x) * sum(y) / r(x.len() as i64)
}
/// Variance dividing by n - 1 (sample) or by n (population).
pub fn variance(v: &[Rat], sample: bool) -> Rat {
    sxx(v) / r(v.len() as i64 - sample as i64)
}
pub fn sorted(v: &[Rat]) -> Vec<Rat> {
    let mut s = v.to_vec();
    s.sort();
    s
}
/// Median of a sorted list.
pub fn median(s: &[Rat]) -> Rat {
    let n = s.len();
    if n % 2 == 1 { s[n / 2].clone() } else { (&s[n / 2 - 1] + &s[n / 2]) / r(2) }
}
/// The most frequent values and how often each occurs.
pub fn modes(s: &[Rat]) -> (Vec<Rat>, usize) {
    let (mut best, mut out, mut i) = (0, vec![], 0);
    while i < s.len() {
        let k = s[i..].iter().take_while(|x| **x == s[i]).count();
        if k > best {
            best = k;
            out.clear();
        }
        if k == best {
            out.push(s[i].clone());
        }
        i += k;
    }
    (out, best)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quartiles {
    /// Medians of the lower and upper halves, leaving out the middle value (most textbooks, TI calculators)
    Exclusive,
    /// Medians of the halves, counting the middle value in both (Tukey's hinges)
    Inclusive,
    /// Straight-line interpolation at position 1 + (n-1)q (Excel QUARTILE.INC, NumPy, R's default)
    Linear,
}
/// Lower quartile, median and upper quartile of a sorted list with at least two values.
pub fn quartiles(s: &[Rat], m: Quartiles) -> [Rat; 3] {
    let n = s.len();
    match m {
        Quartiles::Linear => [fr(1, 4), fr(1, 2), fr(3, 4)].map(|q| percentile(s, &q)),
        _ => {
            let h = if m == Quartiles::Inclusive { n.div_ceil(2) } else { n / 2 };
            [median(&s[..h]), median(s), median(&s[n - h..])]
        }
    }
}
/// Percentile of a sorted list by straight-line interpolation at position 1 + (n-1)q.
pub fn percentile(s: &[Rat], q: &Rat) -> Rat {
    let pos = q * r(s.len() as i64 - 1);
    let k = pos.floor();
    let i = k.to_i64().unwrap_or(0) as usize;
    if i + 1 >= s.len() {
        return s[s.len() - 1].clone();
    }
    &s[i] + (&s[i + 1] - &s[i]) * (pos - Rat::from(k))
}
/// The smallest listed value with at least a fraction q of the list at or below it.
pub fn percentile_nearest_rank(s: &[Rat], q: &Rat) -> Rat {
    let k = crate::num::ceil(&(q * r(s.len() as i64))).to_i64().unwrap_or(1).clamp(1, s.len() as i64);
    s[k as usize - 1].clone()
}
/// Position of each value when sorted; ties share the average position.
pub fn ranks(v: &[Rat]) -> Vec<Rat> {
    let s = sorted(v);
    v.iter().map(|x| {
        let below = s.partition_point(|t| t < x) as i64;
        let upto = s.partition_point(|t| t <= x) as i64;
        fr(below + 1 + upto, 2)
    }).collect()
}
pub struct Fit {
    pub slope: Rat,
    pub intercept: Rat,
    /// r², and whether r is negative; None when y never changes
    pub r2: Option<(Rat, bool)>,
    /// Sum of squared vertical misses
    pub sse: Rat,
}
/// Least-squares straight line.
pub fn regression(x: &[Rat], y: &[Rat]) -> Res<Fit> {
    if x.len() != y.len() {
        return Err(format!("The two lists must have the same length, but they have {} and {} values", x.len(), y.len()));
    }
    if x.len() < 2 {
        return Err("A line needs at least two points".into());
    }
    let (sx, sy, s) = (sxx(x), sxx(y), sxy(x, y));
    if sx.is_zero() {
        return Err("All the x values are the same, so no line of the form y = a x + b fits best".into());
    }
    let slope = &s / &sx;
    let intercept = mean(y) - &slope * mean(x);
    let r2 = (!sy.is_zero()).then(|| (&s * &s / (&sx * &sy), s.is_neg()));
    let sse = &sy - &s * &s / &sx;
    Ok(Fit { slope, intercept, r2, sse })
}
/// A test statistic kept exact: `sign * sqrt(square)`.
pub struct TTest {
    pub square: Rat,
    pub negative: bool,
    pub df: Rat,
    /// Difference being tested
    pub diff: Rat,
    pub p: Num,
}
impl TTest {
    pub fn new(diff: Rat, se2: Rat, df: Rat) -> Res<TTest> {
        if se2.is_zero() {
            return Err("The values do not vary at all, so a t-test has nothing to measure the difference against".into());
        }
        let square = &diff * &diff / se2;
        let p = if square.is_zero() { Num::exact(r(1)) } else { Num::real("", &|p| t_two_tail(&square, &df, p))? };
        Ok(TTest { negative: diff.is_neg(), square, df, diff, p })
    }
    /// The statistic itself.
    pub fn t(&self) -> Num {
        signed_root(&self.square, self.negative)
    }
}
pub fn signed_root(square: &Rat, negative: bool) -> Num {
    let v = crate::num::sqrt(square);
    if negative {
        let form = format!("-{}", v.form);
        v.scale(&r(-1), &form)
    } else {
        v
    }
}
pub fn t_one_sample(v: &[Rat], mu: &Rat) -> Res<TTest> {
    if v.len() < 2 {
        return Err("A t-test needs at least two values in each group".into());
    }
    let n = r(v.len() as i64);
    TTest::new(mean(v) - mu, variance(v, true) / &n, n - r(1))
}
/// Welch's test (unequal variances) or Student's pooled test.
pub fn t_two_sample(a: &[Rat], b: &[Rat], pooled: bool) -> Res<TTest> {
    if a.len() < 2 || b.len() < 2 {
        return Err("A t-test needs at least two values in each group".into());
    }
    let (n, m) = (r(a.len() as i64), r(b.len() as i64));
    let (va, vb) = (variance(a, true) / &n, variance(b, true) / &m);
    let diff = mean(a) - mean(b);
    if pooled {
        let df = &n + &m - r(2);
        let s2 = (sxx(a) + sxx(b)) / &df;
        return TTest::new(diff, s2 * (n.recip() + m.recip()), df);
    }
    let se2 = &va + &vb;
    let low = &va * &va / (n - r(1)) + &vb * &vb / (m - r(1));
    let df = if low.is_zero() { r(1) } else { &se2 * &se2 / low };
    TTest::new(diff, se2, df)
}
pub fn t_paired(a: &[Rat], b: &[Rat]) -> Res<TTest> {
    if a.len() != b.len() {
        return Err("A paired test needs two lists of the same length".into());
    }
    t_one_sample(&a.iter().zip(b).map(|(x, y)| x - y).collect::<Vec<_>>(), &r(0))
}
/// Two-sided p-value for a z statistic given squared.
pub fn z_p(square: &Rat) -> Res<Num> {
    if square.is_zero() { Ok(Num::exact(r(1))) } else { Num::real("", &|p| z_two_tail(square, p)) }
}
/// Chi-square statistic for observed against expected counts.
pub fn chi_square(obs: &[Rat], exp: &[Rat]) -> Res<Rat> {
    if obs.len() != exp.len() {
        return Err("There must be one expected count for every observed count".into());
    }
    if exp.iter().any(|e| e <= &r(0)) {
        return Err("Every expected count must be greater than 0".into());
    }
    if obs.iter().any(|o| o.is_neg()) {
        return Err("Counts cannot be negative".into());
    }
    Ok(sum(&obs.iter().zip(exp).map(|(o, e)| (o - e).pow(2) / e).collect::<Vec<_>>()))
}
/// Expected counts if rows and columns were independent.
pub fn expected_table(t: &[Vec<Rat>]) -> Res<Vec<Vec<Rat>>> {
    let w = t.first().map_or(0, |r| r.len());
    if t.len() < 2 || w < 2 || t.iter().any(|r| r.len() != w) {
        return Err("A table of counts needs at least two rows and two columns, all rows the same length".into());
    }
    let rows: Vec<Rat> = t.iter().map(|r| sum(r)).collect();
    let cols: Vec<Rat> = (0..w).map(|j| sum(&t.iter().map(|r| r[j].clone()).collect::<Vec<_>>())).collect();
    let all = sum(&rows);
    if all.is_zero() {
        return Err("The table is all zeros".into());
    }
    Ok(rows.iter().map(|a| cols.iter().map(|b| a * b / &all).collect()).collect())
}
/// `centre ± q·sqrt(var)`, where q is the quantile leaving (1 - level)/2 above it.
pub fn interval(centre: &Rat, var: &Rat, level: &Rat, d: &Dist) -> Res<(Num, Num, Num, Num)> {
    if level <= &r(0) || level >= &r(1) {
        return Err("A confidence level must lie strictly between 0% and 100%".into());
    }
    let q = d.quantile(&((r(1) + level) / r(2)))?;
    let m = q.ball(256).mul(&Ball::rat(var, 256).sqrt().ok_or("A variance cannot be negative")?);
    let c = Ball::rat(centre, 256);
    let n = |b: &Ball| Num::from_ball("", b);
    Ok((n(&c.sub(&m)), n(&c.add(&m)), n(&m), q))
}
pub struct Bin {
    pub from: Rat,
    pub to: Rat,
    pub count: usize,
}
/// Equal bins of a round width (1, 2 or 5 times a power of ten), about as many as Sturges' rule
/// suggests. Each bin includes its left end; the last also includes its right end.
pub fn histogram(s: &[Rat], bins: Option<usize>) -> Vec<Bin> {
    let (lo, hi) = (&s[0], &s[s.len() - 1]);
    if lo == hi {
        return vec![Bin { from: lo.clone(), to: hi.clone(), count: s.len() }];
    }
    let (start, width, k) = match bins {
        Some(k) => (lo.clone(), (hi - lo) / r(k as i64), k),
        None => {
            let want = (usize::BITS - s.len().leading_zeros()) as i64 + (!s.len().is_power_of_two()) as i64;
            let raw = (hi - lo) / r(want);
            let mut p = r(1);
            while p > raw {
                p = p / r(10);
            }
            while &p * r(10) <= raw {
                p = p * r(10);
            }
            let w = [1, 2, 5, 10].iter().map(|k| &p * r(*k)).find(|w| w >= &raw).unwrap_or(raw);
            let a = Rat::from((lo / &w).floor()) * &w;
            let k = crate::num::ceil(&((hi - &a) / &w)).to_i64().unwrap_or(1).max(1) as usize;
            (a, w, k)
        }
    };
    let edge = |i: usize| &start + &width * r(i as i64);
    (0..k).map(|i| {
        let (from, to) = (edge(i), edge(i + 1));
        let end = if i + 1 == k { s.len() } else { s.partition_point(|x| x < &to) };
        Bin { count: end - s.partition_point(|x| x < &from), from, to }
    }).collect()
}
/// Geometric mean of positive numbers.
pub fn geometric_mean(v: &[Rat]) -> Res<Num> {
    if v.iter().any(|x| x <= &r(0)) {
        return Err("A geometric mean needs every number to be greater than 0".into());
    }
    let (n, prod) = (v.len() as u64, v.iter().fold(r(1), |a, b| a * b));
    if prod.num().bits() + prod.den().bits() > 200_000 {
        return Err("That list is too long for an exact geometric mean".into());
    }
    let (a, b) = (prod.num().root(n), prod.den().root(n));
    if &a.pow(n) == prod.num() && &b.pow(n) == prod.den() {
        return Ok(Num::exact(Rat::new(a, b)));
    }
    let form = if n == 2 { crate::num::sqrt(&prod).form } else { format!("({prod})^(1/{n})") };
    Num::real(&form, &|p| Some(Ball::rat(&prod, p + 64).ln()?.div(&Ball::int(&Int::from(n), p + 64))?.exp()?).map(|b| crate::special::reprec(&b, p)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(s: &str) -> Vec<Rat> {
        s.split(' ').map(|t| Rat::parse(t).unwrap()).collect()
    }
    #[test]
    fn describing() {
        let a = v("1 2 3 4 5");
        assert_eq!((variance(&a, true), variance(&a, false)), (fr(5, 2), r(2)));
        let s = v("1 2 3 4 5 6 7 8 9");
        assert_eq!(quartiles(&s, Quartiles::Exclusive), [fr(5, 2), r(5), fr(15, 2)]);
        assert_eq!(quartiles(&s, Quartiles::Inclusive), [r(3), r(5), r(7)]);
        assert_eq!(quartiles(&s, Quartiles::Linear), [r(3), r(5), r(7)]);
        let s = v("6 7 15 36 39 40 41 42 43 47 49");
        assert_eq!(quartiles(&s, Quartiles::Exclusive), [r(15), r(40), r(43)]);
        assert_eq!(quartiles(&s, Quartiles::Inclusive), [fr(51, 2), r(40), fr(85, 2)]);
        assert_eq!(modes(&v("1 1 2 3 3")), (vec![r(1), r(3)], 2));
        assert_eq!(ranks(&v("10 20 20 5")), v("2 3.5 3.5 1"));
        assert_eq!(geometric_mean(&v("2 8")).unwrap().as_rat(), Some(&r(4)));
        assert_eq!(geometric_mean(&v("1 2 3")).unwrap().dec(12), "1.81712059283");
    }
    #[test]
    fn tests_against_references() {
        // scipy.stats.ttest_ind / ttest_1samp formulas evaluated with mpmath 1.3.0
        let (a, b) = (v("1 2 3 4 5"), v("2 4 6 8 10 13"));
        let t = t_two_sample(&a, &b, false).unwrap();
        assert_eq!((t.t().dec(10).as_str(), t.p.dec(10).as_str()), WELCH);
        let t = t_two_sample(&a, &b, true).unwrap();
        assert_eq!((t.t().dec(10).as_str(), t.p.dec(10).as_str()), POOLED);
        let t = t_one_sample(&a, &r(2)).unwrap();
        assert_eq!((t.t().dec(10).as_str(), t.p.dec(10).as_str()), ONE);
    }
    #[test]
    fn bins() {
        let h = histogram(&v("1 2 2 3 5 8 9.5"), None);
        assert_eq!(h.iter().map(|b| b.count).sum::<usize>(), 7);
        assert_eq!(h[0].from, r(0));
        let h = histogram(&v("0 1 2 3 4"), Some(2));
        assert_eq!((h[0].count, h[1].count), (2, 3));
        assert_eq!(histogram(&v("4 4"), None).len(), 1);
    }
    #[test]
    fn line() {
        let f = regression(&v("1 2 3 4"), &v("2 4 5 4")).unwrap();
        assert_eq!((f.slope, f.intercept, f.r2.unwrap()), (fr(7, 10), r(2), (fr(49, 95), false)));
        assert!(regression(&v("1 1"), &v("2 3")).is_err());
        assert!(regression(&v("1 2"), &v("3 3")).unwrap().r2.is_none());
    }
    const WELCH: (&str, &str) = ("-2.331262021", "0.05391390975");
    const POOLED: (&str, &str) = ("-2.165966183", "0.05849648888");
    const ONE: (&str, &str) = ("1.414213562", "0.2301996411");
}
