//! Tests that look at the order of the values only, or at complete counts. For small samples every arrangement is counted;
//! beyond that the usual curve is taken, and the page says which it was.
use crate::{out::*, read::*};
use quod_area::tails as dist;
use quod_area::forms::figure;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const COUNTED: &str = "p was counted completely, over every way in which chance could have dealt these values out";
/// So many arrangements are counted one by one.
const MOST: f64 = 250_000.0;
fn near(cx: &mut Cx, curve: &str) {
    cx.note(say!("p is approximate, from the {curve}: there are too many arrangements to count", curve = curve.to_string()));
}
/// In how many ways `n` of these whole numbers add up to each sum; `None` for any number of them.
fn sums(v: &[i64], n: Option<usize>) -> Vec<f64> {
    let top: i64 = v.iter().sum();
    let rows = n.map_or(1, |n| n + 1);
    let w = top as usize + 1;
    let mut t = vec![0.0; rows * w];
    t[0] = 1.0;
    for r in v.iter().map(|r| *r as usize) {
        for j in (0..rows).rev() {
            let from = if n.is_some() { if j == 0 { continue } j - 1 } else { j };
            for s in (r..w).rev() { t[j * w + s] += t[from * w + s - r]; }
        }
    }
    t[(rows - 1) * w..].to_vec()
}
/// What of these counts lies at `at` or above, at `at` or below, and at least as far from the middle on both sides.
fn tails(c: &[f64], at: i64, middle: f64) -> (f64, f64, f64) {
    let all: f64 = c.iter().sum();
    let far = (at as f64 - middle).abs() - 1e-9;
    let part = |f: &dyn Fn(i64) -> bool| c.iter().enumerate().filter(|(k, _)| f(*k as i64)).map(|x| x.1).sum::<f64>() / all;
    (part(&|k| k >= at), part(&|k| k <= at), part(&|k| (k as f64 - middle).abs() >= far))
}
pub fn mann_whitney(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    let (x, y, level) = (&g[0].v, &g[1].v, alpha(&a[2]));
    let (n, k) = (x.len(), y.len());
    let all = [&x[..], &y[..]].concat();
    let r = ranks(&all);
    let (sum, total) = (r[..n].iter().sum::<i64>(), n + k);
    let u = sum as f64 / 2.0 - (n * (n + 1)) as f64 / 2.0;
    if ties(&all) == (total as f64).powi(3) - total as f64 { return cx.refuse(No::Undefined, "All values are equal, so there is no order to compare"); }
    let o = Result::new("MannWhitneyTest", "rank sum test of Mann, Whitney and Wilcoxon").row("medians", list([median(x), median(y)])).called("Statistic", "U", real(u));
    let (up, low, two) = if total <= 60 {
        cx.spend((n * total * (total + 1) * total) as u64)?;
        cx.note(COUNTED);
        tails(&sums(&r, Some(n)), sum, (n * (total + 1)) as f64)
    } else {
        near(cx, "normal curve");
        let (nf, kf, t) = (n as f64, k as f64, total as f64);
        let sd = (nf * kf / 12.0 * (t + 1.0 - ties(&all) / (t * (t - 1.0)))).sqrt();
        let d = u - nf * kf / 2.0;
        (dist::normal((d - 0.5) / sd), dist::normal((-d - 0.5) / sd), (2.0 * dist::normal((d.abs() - 0.5) / sd)).min(1.0))
    };
    let (o, p) = o.sided(cx, side_of(&a[1]), up, low, two);
    cx.supposes("independent", vec![])?;
    let (m, w) = (figure(median(x)), figure(median(y)));
    let ahead = u / (n * k) as f64;
    cx.note(say!("Taken at random, a value of {a} is larger than one of {b} with the chance {p}; equal ones count half", a = g[0].name.clone(), b = g[1].name.clone(), p = percent(ahead)));
    o.called("Effect", "how often the first is larger", real(ahead)).done(cx, a, p, level, "both groups come from the same spread of values", format!("One group tends to larger values, more than chance easily explains: medians {m} and {w}"), format!("Neither group tends to larger values by more than chance easily explains: medians {m} and {w}"))
}
/// The differences of pairs, without those that are 0.
fn differences(cx: &mut Cx, e: &Expr) -> R<Vec<f64>> {
    let g = groups_of(cx, e, 2)?;
    let d: Vec<f64> = g[0].v.iter().zip(&g[1].v).map(|(x, y)| x - y).collect();
    // 0.3 - 0.1 and 0.4 - 0.2 are the same difference for people. The grid goes with the values, because they may be tiny
    let top = g.iter().flat_map(|g| &g.v).fold(0.0, |m: f64, x| m.max(x.abs()));
    let grid = 10f64.powi(12 - top.max(f64::MIN_POSITIVE).log10().floor().clamp(-280.0, 280.0) as i32);
    let d: Vec<f64> = d.iter().map(|x| (x * grid).round() / grid).filter(|x| *x != 0.0).collect();
    if d.is_empty() { return cx.refuse(No::Undefined, "No pair differs, so there is nothing to test"); }
    let gone = g[0].v.len() - d.len();
    if gone > 0 { cx.note(if gone == 1 { say!("One pair without a difference was left out") } else { say!("{gone} pairs without a difference were left out", gone) }); }
    Ok(d)
}
pub fn signed_rank(cx: &mut Cx, a: &[Expr]) -> R {
    let d = differences(cx, &a[0])?;
    let (n, level) = (d.len(), alpha(&a[2]));
    let size: Vec<f64> = d.iter().map(|x| x.abs()).collect();
    let r = ranks(&size);
    let w: i64 = r.iter().zip(&d).filter(|(_, d)| **d > 0.0).map(|(r, _)| r).sum();
    let half = (n * (n + 1)) as f64 / 2.0;
    let (up, low, two) = if n <= 60 {
        cx.spend((n * n * (n + 1)) as u64)?;
        cx.note(COUNTED);
        tails(&sums(&r, None), w, half)
    } else {
        near(cx, "normal curve");
        let sd = (r.iter().map(|r| (*r as f64 / 2.0).powi(2)).sum::<f64>() / 4.0).sqrt();
        let x = w as f64 / 2.0 - half / 2.0;
        (dist::normal((x - 0.5) / sd), dist::normal((-x - 0.5) / sd), (2.0 * dist::normal((x.abs() - 0.5) / sd)).min(1.0))
    };
    let o = Result::new("SignedRankTest", "signed rank test of Wilcoxon for pairs").called("Estimate", "median of the differences", real(median(&d))).called("Statistic", "W+", real(w as f64 / 2.0)).called("N", "pairs that differ", real(n as f64));
    let (o, p) = o.sided(cx, side_of(&a[1]), up, low, two);
    cx.supposes("independent", vec![])?;
    cx.note("The differences are taken to lie alike on both sides of their middle. Where they do not, SignTest asks for less");
    let m = figure(median(&d));
    o.done(cx, a, p, level, "the pairs do not differ in one direction", format!("The pairs differ in one direction by more than chance easily explains: median of the differences {m}"), format!("The pairs differ in one direction by no more than chance easily explains: median of the differences {m}"))
}
pub fn sign(cx: &mut Cx, a: &[Expr]) -> R {
    let d = differences(cx, &a[0])?;
    let (n, k) = (d.len(), d.iter().filter(|x| **x > 0.0).count());
    cx.spend(40 * n as u64)?;
    let c = dist::binomial(n as u64, 0.5);
    let (up, low, two) = tails(&c, k as i64, n as f64 / 2.0);
    let o = Result::new("SignTest", "sign test for pairs").called("Statistic", "pairs where the first is larger", real(k as f64)).called("N", "pairs that differ", real(n as f64));
    let (o, p) = o.sided(cx, side_of(&a[1]), up, low, two);
    cx.supposes("independent", vec![])?;
    o.done(cx, a, p, alpha(&a[2]), "the first is larger as often as the second", format!("The first is larger in {k} of {n} pairs, further from half than chance easily explains"), format!("The first is larger in {k} of {n} pairs, no further from half than chance easily explains"))
}
pub fn kruskal(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    let all: Vec<f64> = g.iter().flat_map(|g| g.v.iter().copied()).collect();
    let (r, n) = (ranks(&all), all.len() as f64);
    let even = 1.0 - ties(&all) / (n * n * n - n);
    if even <= 0.0 { return cx.refuse(No::Undefined, "All values are equal, so there is no order to compare"); }
    let size: Vec<usize> = g.iter().map(|g| g.v.len()).collect();
    let mut at = 0;
    let sum: Vec<f64> = size.iter().map(|k| { at += k; r[at - k..at].iter().sum::<i64>() as f64 / 2.0 }).collect();
    let h = |sum: &[f64]| (12.0 / (n * (n + 1.0)) * sum.iter().zip(&size).map(|(s, k)| s * s / *k as f64).sum::<f64>() - 3.0 * (n + 1.0)) / even;
    let (x, k) = (h(&sum), g.len() as f64 - 1.0);
    let ways: f64 = (dist::ln_gamma(n + 1.0) - size.iter().map(|k| dist::ln_gamma(*k as f64 + 1.0)).sum::<f64>()).exp();
    let o = Result::new("KruskalWallisTest", "rank test of Kruskal and Wallis").row("medians", list(g.iter().map(|g| median(&g.v)))).called("Statistic", "H", real(x)).fig("DegreesOfFreedom", k);
    let curve = dist::chi(x, k);
    let (o, p) = if ways <= MOST {
        cx.spend((ways * n) as u64 * 4)?;
        cx.note(COUNTED);
        let (mut left, mut now, mut c) = (size.clone(), vec![0.0; size.len()], (0u64, 0u64));
        deal(&r, &mut left, &mut now, &mut |now| { c.1 += 1; if h(now) >= x - 1e-9 { c.0 += 1 } });
        (o.called("P", "p, counted", real(c.0 as f64 / c.1 as f64)).called("P1", "p from the chi-square curve", real(curve)), c.0 as f64 / c.1 as f64)
    } else {
        near(cx, "chi-square curve");
        (o.row("P", real(curve)).curve("chi2", &[k]), curve)
    };
    cx.supposes("independent", vec![])?;
    let m = joined(g.iter().map(|g| median(&g.v)));
    o.done(cx, a, p, alpha(&a[1]), "all groups come from the same spread of values", format!("At least one group tends to other values, more than chance easily explains: medians {m}"), format!("No group tends to other values by more than chance easily explains: medians {m}"))
}
/// Every way to give each rank to a group that has room.
fn deal(r: &[i64], left: &mut Vec<usize>, now: &mut Vec<f64>, f: &mut dyn FnMut(&[f64])) {
    let Some((x, rest)) = r.split_first() else { return f(now) };
    for k in 0..left.len() {
        if left[k] == 0 { continue }
        left[k] -= 1;
        now[k] += *x as f64 / 2.0;
        deal(rest, left, now, f);
        now[k] -= *x as f64 / 2.0;
        left[k] += 1;
    }
}
/// Every order of these values.
fn orders(v: &mut Vec<i64>, k: usize, f: &mut dyn FnMut(&[i64])) {
    if k + 1 >= v.len() { return f(v) }
    for j in k..v.len() { v.swap(k, j); orders(v, k + 1, f); v.swap(k, j); }
}
/// The same persons under several conditions: one list for each condition.
pub fn friedman(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    let (k, n) = (g.len(), g[0].v.len());
    if k < 3 { return cx.refuse(No::Input, "This compares three conditions or more. For two there is SignedRankTest"); }
    if g.iter().any(|g| g.v.len() != n) { return cx.refuse(No::Input, "Every list needs a value for the same persons, so all are equally long"); }
    let rows: Vec<Vec<i64>> = (0..n).map(|j| ranks(&g.iter().map(|g| g.v[j]).collect::<Vec<_>>())).collect();
    let tie: f64 = (0..n).map(|j| ties(&g.iter().map(|g| g.v[j]).collect::<Vec<_>>())).sum();
    let (kf, nf) = (k as f64, n as f64);
    let even = 1.0 - tie / (nf * (kf * kf * kf - kf));
    if even <= 0.0 { return cx.refuse(No::Undefined, "Nobody has different values, so there is no order to compare"); }
    let q = |s: &[i64]| (12.0 / (nf * kf * (kf + 1.0)) * s.iter().map(|s| (*s as f64 / 2.0).powi(2)).sum::<f64>() - 3.0 * nf * (kf + 1.0)) / even;
    let sum: Vec<i64> = (0..k).map(|c| rows.iter().map(|r| r[c]).sum()).collect();
    let (x, curve) = (q(&sum), dist::chi(q(&sum), kf - 1.0));
    let each: f64 = (2..=k).map(|j| j as f64).product();
    let o = Result::new("FriedmanTest", "rank test of Friedman").row("mean ranks", list(sum.iter().map(|s| *s as f64 / 2.0 / nf))).called("Statistic", "Q", real(x)).fig("DegreesOfFreedom", kf - 1.0).called("N", "persons", real(nf));
    // The first person can stay as they are: only how the others lie beside them counts
    let (o, p) = if each.powi(n as i32 - 1) <= MOST {
        cx.spend((each.powi(n as i32 - 1) * kf) as u64 * 6)?;
        cx.note(COUNTED);
        let all: Vec<Vec<Vec<i64>>> = rows[1..].iter().map(|r| { let mut v = vec![]; orders(&mut r.clone(), 0, &mut |o| v.push(o.to_vec())); v }).collect();
        let mut c = (0u64, 0u64);
        stack(&all, &mut rows[0].clone(), &mut |s| { c.1 += 1; if q(s) >= x - 1e-9 { c.0 += 1 } });
        let p = c.0 as f64 / c.1 as f64;
        (o.called("P", "p, counted", real(p)).called("P1", "p from the chi-square curve", real(curve)), p)
    } else {
        near(cx, "chi-square curve");
        (o.row("P", real(curve)).curve("chi2", &[kf - 1.0]), curve)
    };
    cx.supposes("independent", vec![])?;
    let m = joined(sum.iter().map(|s| *s as f64 / 2.0 / nf));
    o.done(cx, a, p, alpha(&a[1]), "the condition makes no difference to anybody", format!("The conditions differ by more than chance easily explains: mean ranks {m}"), format!("The conditions differ by no more than chance easily explains: mean ranks {m}"))
}
fn stack(all: &[Vec<Vec<i64>>], s: &mut Vec<i64>, f: &mut dyn FnMut(&[i64])) {
    let Some((first, rest)) = all.split_first() else { return f(s) };
    for o in first {
        for (s, x) in s.iter_mut().zip(o) { *s += x }
        stack(rest, s, f);
        for (s, x) in s.iter_mut().zip(o) { *s -= x }
    }
}
/// The middle on both sides of which the coefficients lie, `up`, `low`, `two` over all orders of the second list.
fn shuffled(cx: &mut Cx, y: &[i64], seen: i64, f: &dyn Fn(&[i64]) -> i64) -> R<(f64, f64, f64)> {
    let all: u64 = (1..=y.len() as u64).product();
    cx.spend(all * 40)?;
    let mut c = [0u64; 3];
    orders(&mut y.to_vec(), 0, &mut |o| { let v = f(o); c[0] += (v >= seen) as u64; c[1] += (v <= seen) as u64; c[2] += (v.abs() >= seen.abs()) as u64; });
    Ok((c[0] as f64 / all as f64, c[1] as f64 / all as f64, c[2] as f64 / all as f64))
}
pub fn spearman(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 3)?;
    let n = g[0].v.len();
    // Twice the distance from the mean rank, so that all stays whole
    let off = |v: &[f64]| ranks(v).into_iter().map(|r| r - n as i64 - 1).collect::<Vec<i64>>();
    let (x, y) = (off(&g[0].v), off(&g[1].v));
    let dot = |x: &[i64], y: &[i64]| x.iter().zip(y).map(|(a, b)| a * b).sum::<i64>();
    let size = (dot(&x, &x) as f64 * dot(&y, &y) as f64).sqrt();
    if size == 0.0 { return cx.refuse(No::Undefined, "One of the lists has only equal values, so there is no order to compare"); }
    let r = (dot(&x, &y) as f64 / size).clamp(-1.0, 1.0);
    let df = n as f64 - 2.0;
    let (up, low, two) = if n <= 9 { cx.note(COUNTED); shuffled(cx, &y, dot(&x, &y), &|o| dot(&x, o))? } else {
        near(cx, "t curve");
        let t = r * (df / (1.0 - r * r)).sqrt();
        if r.abs() == 1.0 { ((r < 0.0) as i64 as f64, (r > 0.0) as i64 as f64, 0.0) } else { (dist::t(t, df), dist::t(-t, df), 2.0 * dist::t(t.abs(), df)) }
    };
    let o = Result::new("SpearmanRankTest", "rank correlation of Spearman").called("Estimate", "rank correlation rho", real(r)).called("N", "pairs", real(n as f64));
    let (o, p) = o.sided(cx, side_of(&a[1]), up, low, two);
    cx.supposes("independent", vec![])?;
    let r = figure(r);
    o.done(cx, a, p, alpha(&a[2]), "one order has nothing to do with the other", format!("The rank correlation {r} is further from 0 than chance easily explains"), format!("The rank correlation {r} is no further from 0 than chance easily explains"))
}
pub fn kendall(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 3)?;
    let n = g[0].v.len();
    if n > 5000 { return cx.refuse(No::Unsupported, "This compares every pair with every other, and more than 5,000 are too many"); }
    let (x, y) = (ranks(&g[0].v), ranks(&g[1].v));
    cx.spend((n * n) as u64)?;
    let score = |y: &[i64]| (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| ((x[i] - x[j]).signum()) * ((y[i] - y[j]).signum())).sum::<i64>();
    let pairs = |v: &[f64]| { let mut w = v.to_vec(); w.sort_by(f64::total_cmp); w.chunk_by(|a, b| a == b).map(|c| c.len() as f64).collect::<Vec<_>>() };
    let (t, u, m) = (pairs(&g[0].v), pairs(&g[1].v), n as f64);
    let same = |t: &[f64]| t.iter().map(|t| t * (t - 1.0) / 2.0).sum::<f64>();
    let all = m * (m - 1.0) / 2.0;
    let size = ((all - same(&t)) * (all - same(&u))).sqrt();
    if size == 0.0 { return cx.refuse(No::Undefined, "One of the lists has only equal values, so there is no order to compare"); }
    let k = score(&y);
    let (up, low, two) = if n <= 8 { cx.note(COUNTED); shuffled(cx, &y, k, &score)? } else if same(&t) + same(&u) == 0.0 && n <= 60 {
        // How many orders have so many pairs turned round
        cx.note(COUNTED);
        cx.spend((n * n * n) as u64)?;
        let mut c = vec![1.0];
        for j in 2..=n { let mut w = vec![0.0; c.len() + j - 1]; for (a, x) in c.iter().enumerate() { for b in 0..j { w[a + b] += x / j as f64; } } c = w; }
        tails(&c, (all as i64 + k) / 2, all / 2.0)
    } else {
        near(cx, "normal curve");
        let sum = |t: &[f64], f: &dyn Fn(f64) -> f64| t.iter().map(|t| f(*t)).sum::<f64>();
        let (v0, vt, vu) = (m * (m - 1.0) * (2.0 * m + 5.0), sum(&t, &|t| t * (t - 1.0) * (2.0 * t + 5.0)), sum(&u, &|t| t * (t - 1.0) * (2.0 * t + 5.0)));
        let v1 = sum(&t, &|t| t * (t - 1.0)) * sum(&u, &|t| t * (t - 1.0)) / (2.0 * m * (m - 1.0));
        let v2 = sum(&t, &|t| t * (t - 1.0) * (t - 2.0)) * sum(&u, &|t| t * (t - 1.0) * (t - 2.0)) / (9.0 * m * (m - 1.0) * (m - 2.0));
        let z = k as f64 / ((v0 - vt - vu) / 18.0 + v1 + v2).sqrt();
        (dist::normal(z), dist::normal(-z), 2.0 * dist::normal(z.abs()))
    };
    let tau = k as f64 / size;
    let o = Result::new("KendallTauTest", "rank correlation of Kendall (tau-b)").called("Estimate", "rank correlation tau", real(tau)).called("N", "pairs", real(m));
    let (o, p) = o.sided(cx, side_of(&a[1]), up, low, two.min(1.0));
    cx.supposes("independent", vec![])?;
    let r = figure(tau);
    o.done(cx, a, p, alpha(&a[2]), "one order has nothing to do with the other", format!("The rank correlation {r} is further from 0 than chance easily explains"), format!("The rank correlation {r} is no further from 0 than chance easily explains"))
}
/// The largest distance between the stairs of two samples.
pub fn kolmogorov(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    let (mut x, mut y) = (g[0].v.clone(), g[1].v.clone());
    let (n, m) = (x.len(), y.len());
    x.sort_by(f64::total_cmp);
    y.sort_by(f64::total_cmp);
    let mut all = [&x[..], &y[..]].concat();
    all.sort_by(f64::total_cmp);
    // In whole numbers, so that equal distances are equal
    let gap = |v: f64| (x.partition_point(|a| *a <= v) * m).abs_diff(y.partition_point(|a| *a <= v) * n);
    let d = all.iter().map(|v| gap(*v)).max().unwrap_or(0);
    let p = if (n * m) as f64 <= 1e6 {
        cx.note(COUNTED);
        cx.spend(4 * (n * m) as u64)?;
        // The chance that a way through the grid was at least so far off at some place where the value changes
        let mut u = vec![0.0; m + 1];
        for i in 0..=n {
            for j in 0..=m {
                let k = i + j;
                let ends = k == n + m || k > 0 && all[k - 1] < all[k];
                let v = match (i, j) { (0, 0) => 0.0, (0, _) => u[j - 1], (_, 0) => u[0], _ => (u[j] * i as f64 + u[j - 1] * j as f64) / k as f64 };
                u[j] = if ends && (i * m).abs_diff(j * n) >= d { 1.0 } else { v };
            }
        }
        u[m]
    } else {
        near(cx, "curve of Kolmogorov");
        let l = d as f64 / (n * m) as f64 * ((n * m) as f64 / (n + m) as f64).sqrt();
        (2.0 * (1..200).map(|k| (-1f64).powi(k + 1) * (-2.0 * (k as f64 * l).powi(2)).exp()).sum::<f64>()).clamp(0.0, 1.0)
    };
    let d = d as f64 / (n * m) as f64;
    cx.supposes("independent", vec![])?;
    let t = figure(d);
    Result::new("KolmogorovSmirnovTest", "test of Kolmogorov and Smirnov for two groups").called("Statistic", "largest distance D", real(d)).row("P", real(p.min(1.0)))
        .done(cx, a, p, alpha(&a[1]), "both groups come from the same spread of values", format!("The two groups are spread differently, more than chance easily explains: D = {t}"), format!("The two groups are spread alike as far as chance easily explains: D = {t}"))
}
/// Do the values above and below the middle come in a mixed order?
pub fn runs(cx: &mut Cx, a: &[Expr]) -> R {
    let v = data(&a[0]);
    cx.spend(40 * v.len() as u64)?;
    let mut kinds = v.clone();
    kinds.sort_by(f64::total_cmp);
    kinds.dedup();
    let m = median(&v);
    let side: Vec<bool> = if kinds.len() == 2 { v.iter().map(|x| *x == kinds[1]).collect() } else { v.iter().filter(|x| **x != m).map(|x| *x > m).collect() };
    let (n, k) = (side.iter().filter(|x| **x).count(), side.iter().filter(|x| !**x).count());
    if n == 0 || k == 0 { return cx.refuse(No::Undefined, "All values are on one side, so there is no order to look at"); }
    let r = 1 + side.windows(2).filter(|w| w[0] != w[1]).count();
    let (nf, kf) = (n as f64, k as f64);
    let (up, low) = if n + k <= 200 {
        cx.note(COUNTED);
        let ways = dist::ln_choose(nf + kf, nf);
        let c = |a: usize, b: usize| if b > a { f64::NEG_INFINITY } else { dist::ln_choose(a as f64, b as f64) };
        let at = |r: usize| { let h = r / 2; if r % 2 == 0 { 2.0 * (c(n - 1, h - 1) + c(k - 1, h - 1) - ways).exp() } else { (c(n - 1, h) + c(k - 1, h - 1) - ways).exp() + (c(n - 1, h - 1) + c(k - 1, h) - ways).exp() } };
        let top = 2 * n.min(k) + 1;
        ((r..=top).map(at).sum::<f64>().min(1.0), (2..=r).map(at).sum::<f64>().min(1.0))
    } else {
        near(cx, "normal curve");
        let (t, m) = (nf + kf, 2.0 * nf * kf / (nf + kf) + 1.0);
        let z = (r as f64 - m) / ((m - 1.0) * (m - 2.0) / (t - 1.0)).sqrt();
        (dist::normal(z), dist::normal(-z))
    };
    let p = (2.0 * up.min(low)).min(1.0);
    cx.note(if kinds.len() == 2 { "A run is a stretch of equal values" } else { "A run is a stretch of values on the same side of the median; values equal to the median were left out" });
    let few = low < up;
    Result::new("RunsTest", "test of the runs (Wald and Wolfowitz)").called("Statistic", "runs", real(r as f64)).fig("runs expected", 2.0 * nf * kf / (nf + kf) + 1.0).row("P", real(p))
        .done(cx, a, p, alpha(&a[1]), "the order is pure chance", format!("{r} runs are too {} for pure chance", if few { "few" } else { "many" }), format!("{r} runs fit a random order"))
}
/// The difference of two means against all ways to deal the values out again.
pub fn permutation(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    let (n, m) = (g[0].v.len(), g[1].v.len());
    let all = [&g[0].v[..], &g[1].v[..]].concat();
    let (total, d) = (all.iter().sum::<f64>(), mean(&g[0].v) - mean(&g[1].v));
    let of = |s: f64| s / n as f64 - (total - s) / m as f64;
    let slip = 1e-10 * all.iter().map(|x| x.abs()).fold(0.0, f64::max);
    let ways = dist::ln_choose((n + m) as f64, n as f64).exp().round();
    let mut c = [0u64; 4];
    let mut seen = |x: f64| { c[0] += (x >= d - slip) as u64; c[1] += (x <= d + slip) as u64; c[2] += (x.abs() >= d.abs() - slip) as u64; c[3] += 1; };
    if ways <= MOST {
        cx.spend(ways as u64 * 20)?;
        cx.note(COUNTED);
        pick(&all, n, 0.0, &mut |s| seen(of(s)));
    } else {
        const TIMES: u64 = 20_000;
        cx.spend(TIMES * (n + m) as u64 * 4)?;
        let mut luck = cx.random("PermutationTest")?;
        let mut v = all.clone();
        // What was seen is one of the ways as well, so p is never 0
        seen(d);
        for _ in 1..TIMES {
            for k in 0..n { let j = k + luck.below((n + m - k) as u64) as usize; v.swap(k, j); }
            seen(of(v[..n].iter().sum()));
        }
        cx.rests_on(quod_area::Basis::Sampled);
        cx.note(say!("There are too many ways to deal these values out, so {n} were drawn at random. Another seed gives a slightly other p", n = TIMES as i64));
    }
    let p = |k: usize| c[k] as f64 / c[3] as f64;
    let o = Result::new("PermutationTest", "test by dealing the values out again").row("means", list([mean(&g[0].v), mean(&g[1].v)])).called("Estimate", "difference of the means", real(d)).fig("ways looked at", c[3] as f64);
    let (o, q) = o.sided(cx, side_of(&a[1]), p(0), p(1), p(2));
    cx.supposes("independent", vec![])?;
    let (x, y) = (figure(mean(&g[0].v)), figure(mean(&g[1].v)));
    o.done(cx, a, q, alpha(&a[2]), "it makes no difference which group a value is in", format!("The means {x} and {y} differ by more than chance easily explains"), format!("The means {x} and {y} differ by no more than chance easily explains"))
}
fn pick(v: &[f64], n: usize, s: f64, f: &mut dyn FnMut(f64)) {
    if n == 0 { return f(s) }
    if v.len() < n { return }
    pick(&v[1..], n - 1, s + v[0], f);
    pick(&v[1..], n, s, f);
}
/// P(D < d) for n values, exactly: G. Marsaglia, W. Tsang, J. Wang (2003), after J. Durbin.
fn kolmogorov_below(n: usize, d: f64) -> f64 {
    let k = (n as f64 * d) as usize + 1;
    let (m, h) = (2 * k - 1, k as f64 - n as f64 * d);
    let mut a = vec![0.0; m * m];
    for i in 0..m { for j in 0..m { if i + 1 >= j { a[i * m + j] = 1.0 } } }
    for i in 0..m {
        a[i * m] -= h.powi(i as i32 + 1);
        a[(m - 1) * m + i] -= h.powi((m - i) as i32);
    }
    if 2.0 * h > 1.0 { a[(m - 1) * m] += (2.0 * h - 1.0).powi(m as i32) }
    for i in 0..m { for j in 0..m { if i + 1 > j { for g in 1..=(i + 1 - j) { a[i * m + j] /= g as f64 } } } }
    let times = |a: &[f64], b: &[f64]| { let mut c = vec![0.0; m * m]; for i in 0..m { for k in 0..m { let x = a[i * m + k]; if x != 0.0 { for j in 0..m { c[i * m + j] += x * b[k * m + j] } } } } c };
    // The power, with the size kept apart
    let (mut q, mut e, mut b, mut f, mut left) = (None::<Vec<f64>>, 0i32, a, 0i32, n);
    while left > 0 {
        if left % 2 == 1 { q = Some(match q { Some(q) => times(&q, &b), None => b.clone() }); e += f; }
        b = times(&b, &b);
        f *= 2;
        if b[(k - 1) * m + k - 1] > 1e140 { b.iter_mut().for_each(|x| *x *= 1e-140); f += 140 }
        if let Some(q) = q.as_mut().filter(|q| q[(k - 1) * m + k - 1] > 1e140) { q.iter_mut().for_each(|x| *x *= 1e-140); e += 140 }
        left /= 2;
    }
    let mut s = q.map_or(1.0, |q| q[(k - 1) * m + k - 1]);
    for i in 1..=n { s = s * i as f64 / n as f64; if s < 1e-140 { s *= 1e140; e -= 140 } }
    s * 10f64.powi(e)
}
/// Do the values come from this distribution?
pub fn kolmogorov_one(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = data(&a[0]);
    v.sort_by(f64::total_cmp);
    let (n, d) = (v.len(), &a[1]);
    cx.spend(2000 * n as u64)?;
    if v.windows(2).any(|w| w[0] == w[1]) { cx.note("Some values are equal, which a distribution with a density never gives. p is only near then") }
    if ["PoissonDistribution", "BinomialDistribution", "GeometricDistribution", "BernoulliDistribution", "DiscreteUniformDistribution", "NegativeBinomialDistribution", "HypergeometricDistribution"].iter().any(|h| d.head_name() == Some(h)) { return cx.refuse(No::Unsupported, "This test is for distributions with a density. For counts take the chi-square test") }
    let mut gap = 0f64;
    for (k, x) in v.iter().enumerate() {
        let e = cx.value(&Expr::call("N", vec![Expr::call("DistributionMeasure", vec![s("CDF"), d.clone(), Expr::real(*x)])]))?;
        let Some(f) = num(&e) else { return cx.refuse(No::Input, "The distribution needs numbers as its parameters, such as NormalDistribution[6, 1]") };
        gap = gap.max(f - k as f64 / n as f64).max((k as f64 + 1.0) / n as f64 - f);
    }
    let p = if n as f64 * gap < 60.0 && n <= 5000 {
        let m = 2 * (n as f64 * gap) as u64 + 1;
        cx.spend(30 * m * m * m)?;
        (1.0 - kolmogorov_below(n, gap)).clamp(0.0, 1.0)
    } else {
        near(cx, "curve of Kolmogorov");
        let l = gap * (n as f64).sqrt();
        (2.0 * (1..200).map(|k| (-1f64).powi(k + 1) * (-2.0 * (k as f64 * l).powi(2)).exp()).sum::<f64>()).clamp(0.0, 1.0)
    };
    cx.supposes("independent", vec![])?;
    cx.note("The parameters have to be settled before the values are seen. If they were worked out of the same values, p comes out too large");
    let t = figure(gap);
    let level = alpha(&a[3]);
    let all = Result::new("KolmogorovSmirnovTest", "test of Kolmogorov and Smirnov for one group").called("Statistic", "largest distance D", real(gap)).row("P", real(p)).called("N", "how many values", real(n as f64))
        .done(cx, a, p, level, "the values come from this distribution", format!("The values do not fit this distribution: D = {t}"), format!("The values fit this distribution as far as chance easily explains: D = {t}"))?;
    match (a[2].as_str().unwrap_or(""), all) { ("" | "TestResult", r) => Ok(r), (_, quod_area::Out::Done(r)) => value(cx, &[r, a[2].clone()]), (_, r) => Ok(r) }
}
#[cfg(test)]
mod tests {
    /// n = 1: P(D < d) = 2 d - 1, and n = 2 by hand: 2 (2 d - 1/2)^2 for d up to 1/2, 1 - 2 (1 - d)^2 beyond.
    #[test]
    fn small_cases_by_hand() {
        for k in 1..50 {
            let d = 0.5 + k as f64 / 100.0;
            assert!((super::kolmogorov_below(1, d) - (2.0 * d - 1.0)).abs() < 1e-12);
            assert!((super::kolmogorov_below(2, d) - (1.0 - 2.0 * (1.0 - d) * (1.0 - d))).abs() < 1e-12, "{d}");
        }
    }
}
