//! Tests about averages and spread that rest on the normal curve.
use crate::{out::*, read::*};
use quod_area::tails as dist;
use quod_area::forms::figure;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const EQUAL: &str = "All values in a group are equal, so there is no spread to compare with. This test cannot be done";
fn effect(cx: &mut Cx) {
    cx.note("Effect size d: the difference in standard deviations. Cohen called 0.2 small, 0.5 medium and 0.8 large; what matters depends on the subject");
}
/// A mean with its standard error against a value; `z` where the spread is known.
struct Lean { diff: f64, se: f64, df: Option<f64> }
impl Lean {
    fn stat(&self) -> f64 { self.diff / self.se }
    fn above(&self, x: f64) -> f64 { match self.df { Some(d) => dist::t(x, d), None => dist::normal(x) } }
    fn place(&self, p: f64) -> f64 { match self.df { Some(d) => dist::t_place(p, d), None => dist::normal_place(p) } }
    /// Statistic, degrees of freedom, p on the side that is asked for, and the interval around `centre`.
    fn told(&self, cx: &mut Cx, r: Result, side: &str, level: f64, of: &str, centre: f64) -> (Result, f64) {
        let t = self.stat();
        let mut r = r.called("Statistic", if self.df.is_some() { "t" } else { "z" }, real(t));
        r = match self.df { Some(d) => r.fig("DegreesOfFreedom", d).curve("t", &[d]), None => r.curve("z", &[]) };
        // The small side first, and the other as the rest, so that a tiny p keeps its digits
        let (up, low) = (self.above(t), self.above(-t));
        let (r, p) = r.sided(cx, side, up, low, (2.0 * self.above(t.abs())).min(1.0));
        let w = self.place(level / 2.0) * self.se;
        (r.interval(of, level, centre - w, centre + w), p)
    }
}
fn steps(cx: &mut Cx, l: &Lean) {
    cx.step("StandardErrorStep", s("standard error"), Expr::real(l.se));
    cx.step("OverErrorStep", s(format!("{} / {}", figure(l.diff), figure(l.se))), Expr::real(l.stat()));
}
fn one(cx: &mut Cx, a: &[Expr], name: &'static str, test: &str, (m, sd, n): (f64, f64, f64), mu: f64, side: &str, level: f64) -> R {
    if sd <= 0.0 { return cx.refuse(No::Undefined, EQUAL); }
    let l = Lean { diff: m - mu, se: sd / n.sqrt(), df: Some(n - 1.0) };
    steps(cx, &l);
    let r = Result::new(name, test).called("Estimate", "mean", real(m)).fig("compared with", mu);
    let (r, p) = l.told(cx, r, side, level, "the mean", m);
    let r = r.called("Effect", "effect size d", real(l.diff / sd)).called("N", "how many values", real(n));
    effect(cx);
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    let (m, mu) = (figure(m), figure(mu));
    r.done(cx, a, p, level, &format!("the true mean is {mu}"), format!("The mean {m} is further from {mu} than chance easily explains"), format!("The mean {m} is no further from {mu} than chance easily explains"))
}
pub fn t_one(cx: &mut Cx, a: &[Expr]) -> R {
    let v = data(&a[0]);
    cx.spend(20 * v.len() as u64)?;
    one(cx, a, "TTest", "t test of one group", (mean(&v), variance(&v).sqrt(), v.len() as f64), num(&a[1]).unwrap_or(0.0), side_of(&a[2]), alpha(&a[3]))
}
pub fn t_one_summary(cx: &mut Cx, a: &[Expr]) -> R {
    let v = data(&a[0]);
    one(cx, a, "TTestSummary", "t test of one group", (v[0], v[1], v[2]), num(&a[1]).unwrap_or(0.0), side_of(&a[2]), alpha(&a[3]))
}
#[allow(clippy::too_many_arguments)]
fn two(cx: &mut Cx, a: &[Expr], name: &'static str, x: (f64, f64, f64), y: (f64, f64, f64), pooled: bool, side: &str, level: f64) -> R {
    let ((m, v, n), (w, u, k)) = (x, y);
    if v + u <= 0.0 { return cx.refuse(No::Undefined, EQUAL); }
    let both = ((n - 1.0) * v + (k - 1.0) * u) / (n + k - 2.0);
    let l = if pooled { Lean { diff: m - w, se: (both * (1.0 / n + 1.0 / k)).sqrt(), df: Some(n + k - 2.0) } } else {
        let (a, b) = (v / n, u / k);
        Lean { diff: m - w, se: (a + b).sqrt(), df: Some((a + b).powi(2) / (a * a / (n - 1.0) + b * b / (k - 1.0))) }
    };
    steps(cx, &l);
    let r = Result::new(name, if pooled { "Student's t test for two groups" } else { "Welch's t test for two groups" }).row("means", list([m, w])).row("standard deviations", list([v.sqrt(), u.sqrt()])).row("how many", list([n, k])).called("Estimate", "difference of the means", real(m - w));
    let (r, p) = l.told(cx, r, side, level, "the difference", m - w);
    let r = r.called("Effect", "effect size d", real((m - w) / both.sqrt()));
    effect(cx);
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    if pooled { cx.supposes("equal-variances", vec![])? } else { cx.note("By Welch, who does not ask that both groups scatter equally much. The test for groups that do is PooledTTest") }
    let (m, w) = (figure(m), figure(w));
    r.done(cx, a, p, level, "the two true means are equal", format!("The means {m} and {w} differ by more than chance easily explains"), format!("The means {m} and {w} differ by no more than chance easily explains"))
}
fn of(v: &[f64]) -> (f64, f64, f64) {
    (mean(v), variance(v), v.len() as f64)
}
pub fn t_two(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    two(cx, a, "TTest", of(&g[0].v), of(&g[1].v), false, side_of(&a[1]), alpha(&a[2]))
}
pub fn t_pooled(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    two(cx, a, "PooledTTest", of(&g[0].v), of(&g[1].v), true, side_of(&a[1]), alpha(&a[2]))
}
pub fn t_two_summary(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (data(&a[0]), data(&a[1]));
    two(cx, a, "TTestSummary", (x[0], x[1] * x[1], x[2]), (y[0], y[1] * y[1], y[2]), false, side_of(&a[2]), alpha(&a[3]))
}
pub fn t_paired(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    let d: Vec<f64> = g[0].v.iter().zip(&g[1].v).map(|(x, y)| x - y).collect();
    let (m, v, n) = of(&d);
    if v <= 0.0 { return cx.refuse(No::Undefined, "Every pair has the same difference, so there is no spread to compare it with. This test cannot be done"); }
    let (side, level) = (side_of(&a[1]), alpha(&a[2]));
    let l = Lean { diff: m, se: (v / n).sqrt(), df: Some(n - 1.0) };
    cx.step("PairStep", s("differences"), list(d.iter().copied().take(200)));
    steps(cx, &l);
    let r = Result::new("PairedTTest", "t test for pairs").row("means", list([mean(&g[0].v), mean(&g[1].v)])).called("Estimate", "mean of the differences", real(m));
    let (r, p) = l.told(cx, r, side, level, "the difference", m);
    let r = r.called("Effect", "effect size d of the differences", real(m / v.sqrt())).called("N", "pairs", real(n));
    effect(cx);
    cx.note("The first value of one list belongs to the first of the other, as with the same person before and after");
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    r.done(cx, a, p, level, "the true mean of the differences is 0", format!("The pairs differ by {} on average, more than chance easily explains", figure(m)), format!("The pairs differ by {} on average, no more than chance easily explains", figure(m)))
}
/// `ZTest[105, 100, 15, 36]`: a mean, the one it is compared with, the known standard deviation, how many.
pub fn z(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<f64> = a[..4].iter().filter_map(num).collect();
    let [m, mu, sd, n] = v[..] else { return cx.refuse(No::Input, "This needs a mean, the mean it is compared with, the standard deviation and how many values there are") };
    if sd <= 0.0 { return cx.refuse(No::Input, "A standard deviation is above 0"); }
    if n < 1.0 || n.fract() != 0.0 { return cx.refuse(No::Input, "How many values there are is a whole number from 1 on"); }
    let (side, level) = (side_of(&a[4]), alpha(&a[5]));
    let l = Lean { diff: m - mu, se: sd / n.sqrt(), df: None };
    steps(cx, &l);
    let r = Result::new("ZTest", "z test").called("Estimate", "mean", real(m)).fig("compared with", mu);
    let (r, p) = l.told(cx, r, side, level, "the mean", m);
    cx.note("The standard deviation is taken as known for all there are. If it comes from these values themselves, the t test is the right one");
    cx.supposes("independent", vec![])?;
    let (m, mu) = (figure(m), figure(mu));
    r.called("N", "how many values", real(n)).done(cx, a, p, level, &format!("the true mean is {mu}"), format!("The mean {m} is further from {mu} than chance easily explains"), format!("The mean {m} is no further from {mu} than chance easily explains"))
}
// ---------- several groups ----------
/// Sum of squares between the groups and inside them, with their degrees of freedom.
fn between(g: &[Vec<f64>]) -> (f64, f64, f64, f64) {
    let n: f64 = g.iter().map(|g| g.len() as f64).sum();
    let all = g.iter().flatten().sum::<f64>() / n;
    let b = g.iter().map(|g| g.len() as f64 * (mean(g) - all).powi(2)).sum();
    (b, g.iter().map(|g| squares(g)).sum(), g.len() as f64 - 1.0, n - g.len() as f64)
}
pub fn anova(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 1)?;
    let v: Vec<Vec<f64>> = g.iter().map(|g| g.v.clone()).collect();
    let (b, w, k, n) = between(&v);
    if n < 1.0 || w <= 0.0 { return cx.refuse(No::Undefined, EQUAL); }
    let (f, level) = (b / k / (w / n), alpha(&a[1]));
    cx.step("BetweenStep", s(format!("{} / {}", figure(b), figure(k))), Expr::real(b / k));
    cx.step("WithinStep", s(format!("{} / {}", figure(w), figure(n))), Expr::real(w / n));
    cx.step("FStep", s(format!("{} / {}", figure(b / k), figure(w / n))), Expr::real(f));
    let p = dist::f(f, k, n);
    for h in ["independent", "normal", "equal-variances"] { cx.supposes(h, vec![])?; }
    if v.len() > 2 { cx.note("This says whether all means could be equal, and not which one differs: PairwiseTests compares each with each"); }
    let m = joined(v.iter().map(|g| mean(g)));
    Result::new("AnovaTest", "one-way analysis of variance").row("means", list(v.iter().map(|g| mean(g)))).called("Statistic", "F", real(f)).curve("F", &[k, n]).row("DegreesOfFreedom", list([k, n])).row("P", real(p)).called("Effect", "share of the spread between the groups (eta squared)", real(b / (b + w)))
        .done(cx, a, p, level, "all true means are equal", format!("The means {m} differ by more than chance easily explains"), format!("The means {m} differ by no more than chance easily explains"))
}
/// B. Welch, On the comparison of several mean values (1951).
pub fn welch_anova(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    let v: Vec<(f64, f64, f64)> = g.iter().map(|g| of(&g.v)).collect();
    if v.iter().any(|g| g.1 <= 0.0) { return cx.refuse(No::Undefined, EQUAL); }
    let w: Vec<f64> = v.iter().map(|g| g.2 / g.1).collect();
    let (sum, k) = (w.iter().sum::<f64>(), v.len() as f64);
    let m = v.iter().zip(&w).map(|(g, w)| w * g.0).sum::<f64>() / sum;
    let c: f64 = v.iter().zip(&w).map(|(g, w)| (1.0 - w / sum).powi(2) / (g.2 - 1.0)).sum();
    let f = v.iter().zip(&w).map(|(g, w)| w * (g.0 - m).powi(2)).sum::<f64>() / (k - 1.0) / (1.0 + 2.0 * (k - 2.0) / (k * k - 1.0) * c);
    let df = (k * k - 1.0) / (3.0 * c);
    let p = dist::f(f, k - 1.0, df);
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    let t = joined(v.iter().map(|g| g.0));
    Result::new("WelchAnovaTest", "Welch's analysis of variance").row("means", list(v.iter().map(|g| g.0))).called("Statistic", "F", real(f)).curve("F", &[k - 1.0, df]).row("DegreesOfFreedom", list([k - 1.0, df])).row("P", real(p))
        .done(cx, a, p, alpha(&a[1]), "all true means are equal", format!("The means {t} differ by more than chance easily explains"), format!("The means {t} differ by no more than chance easily explains"))
}
/// Each group with each, by Welch, and p after Holm.
pub fn pairwise(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    if g.len() > 40 { return cx.refuse(No::Unsupported, "More than 40 groups are too many pairs to read"); }
    let (mut names, mut diff, mut ps) = (vec![], vec![], vec![]);
    for (k, x) in g.iter().enumerate() {
        for y in &g[k + 1..] {
            let ((m, v, n), (w, u, j)) = (of(&x.v), of(&y.v));
            let (p, q) = (v / n, u / j);
            if p + q <= 0.0 { return cx.refuse(No::Undefined, EQUAL); }
            let df = (p + q).powi(2) / (p * p / (n - 1.0) + q * q / (j - 1.0));
            names.push(s(format!("{} and {}", x.name, y.name)));
            diff.push(m - w);
            ps.push(2.0 * dist::t(((m - w) / (p + q).sqrt()).abs(), df));
        }
    }
    cx.rests_on(quod_area::Basis::Machine);
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    cx.note(say!("Welch's t test for each of the {n} pairs. The more tests, the easier one is significant by luck, so look at the last column: p corrected by Holm", n = ps.len()));
    let holm = crate::plan::holm(&ps);
    crate::plan::tabular(cx, vec![("pair", names), ("difference of the means", diff.into_iter().map(real).collect()), ("p", ps.into_iter().map(real).collect()), ("p corrected", holm.into_iter().map(real).collect())])
}
/// Levene's test with medians, as Brown and Forsythe proposed (1974).
pub fn levene(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    let z: Vec<Vec<f64>> = g.iter().map(|g| { let m = median(&g.v); g.v.iter().map(|x| (x - m).abs()).collect() }).collect();
    let (b, w, k, n) = between(&z);
    if w <= 0.0 { return cx.refuse(No::Undefined, "The distances from the middle do not vary at all, so this test cannot be done"); }
    let f = b / k / (w / n);
    let p = dist::f(f, k, n);
    cx.supposes("independent", vec![])?;
    cx.note("By Brown and Forsythe: the distances from the median of each group are compared, which also holds for lopsided data");
    let t = joined(g.iter().map(|g| variance(&g.v).sqrt()));
    Result::new("LeveneTest", "Levene's test with medians").row("standard deviations", list(g.iter().map(|g| variance(&g.v).sqrt()))).called("Statistic", "F", real(f)).curve("F", &[k, n]).row("DegreesOfFreedom", list([k, n])).row("P", real(p))
        .done(cx, a, p, alpha(&a[1]), "all groups scatter equally much", format!("The standard deviations {t} differ by more than chance easily explains"), format!("The standard deviations {t} differ by no more than chance easily explains"))
}
/// The ratio of two variances.
pub fn spread(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 2)?;
    let ((_, v, n), (_, u, k)) = (of(&g[0].v), of(&g[1].v));
    if v <= 0.0 || u <= 0.0 { return cx.refuse(No::Undefined, EQUAL); }
    let (f, x, y, level) = (v / u, n - 1.0, k - 1.0, alpha(&a[2]));
    let (up, low) = (dist::f(f, x, y), dist::f(1.0 / f, y, x));
    let r = Result::new("VarianceTest", "F test of two variances").row("variances", list([v, u])).called("Estimate", "ratio of the variances", real(f)).called("Statistic", "F", real(f)).curve("F", &[x, y]).row("DegreesOfFreedom", list([x, y]));
    let (r, p) = r.sided(cx, side_of(&a[1]), up, low, (2.0 * up.min(low)).min(1.0));
    let q = |p: f64, a: f64, b: f64| dist::place(|t| dist::f(t, a, b), p, 0.0, 10.0);
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    cx.note("This test is easily misled when the data are not normal. LeveneTest bears more");
    let t = joined([v, u]);
    r.interval("the ratio", level, f / q(level / 2.0, x, y), f * q(level / 2.0, y, x)).done(cx, a, p, level, "both groups scatter equally much", format!("The variances {t} differ by more than chance easily explains"), format!("The variances {t} differ by no more than chance easily explains"))
}
/// Pearson's correlation: is there any at all?
/// From what a paper gives: r and the number of pairs.
pub fn correlation_known(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, n) = (num(&a[0]).unwrap_or(0.0), num(&a[1]).unwrap_or(0.0));
    if r.abs() > 1.0 { return cx.refuse(No::Input, "A correlation lies between -1 and 1"); }
    if n < 3.0 || r.abs() == 1.0 { return cx.refuse(No::Undefined, "This needs three pairs or more, and a correlation that is not exactly 1 or -1"); }
    related(cx, a, r, n, alpha(&a[3]))
}
pub fn correlation(cx: &mut Cx, a: &[Expr]) -> R {
    let g = groups_of(cx, &a[0], 3)?;
    let (x, y, n) = (&g[0].v, &g[1].v, g[0].v.len() as f64);
    let (m, w) = (mean(x), mean(y));
    let xy: f64 = x.iter().zip(y).map(|(x, y)| (x - m) * (y - w)).sum();
    let size = (squares(x) * squares(y)).sqrt();
    if size <= 0.0 { return cx.refuse(No::Undefined, "One of the lists has only equal values, so there is no correlation"); }
    let r = (xy / size).clamp(-1.0, 1.0);
    // On a line up to what the machine can tell
    related(cx, a, if 1.0 - r.abs() < 1e-14 { r.signum() } else { r }, n, alpha(&a[2]))
}
fn related(cx: &mut Cx, a: &[Expr], r: f64, n: f64, level: f64) -> R {
    let t = r * ((n - 2.0) / (1.0 - r * r)).sqrt();
    let (up, low) = if r.abs() == 1.0 { if r > 0.0 { (0.0, 1.0) } else { (1.0, 0.0) } } else { (dist::t(t, n - 2.0), dist::t(-t, n - 2.0)) };
    let mut o = Result::new("CorrelationTest", "test of a correlation (Pearson)").called("Estimate", "correlation r", real(r));
    if t.is_finite() { o = o.called("Statistic", "t", real(t)).curve("t", &[n - 2.0]); }
    let (mut o, p) = o.fig("DegreesOfFreedom", n - 2.0).sided(cx, side_of(&a[a.len() - 2]), up, low, (2.0 * up.min(low)).min(1.0));
    if n > 3.0 && r.abs() < 1.0 {
        let h = dist::normal_place(level / 2.0) / (n - 3.0).sqrt();
        o = o.interval("the correlation", level, (r.atanh() - h).tanh(), (r.atanh() + h).tanh());
    }
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    cx.note("This looks for a straight line only. And two things can go together without one being the cause of the other");
    let show = figure(r);
    o.called("Effect", "share of the spread that a line explains (r squared)", real(r * r)).called("N", "pairs", real(n)).done(cx, a, p, level, "there is no correlation at all", format!("The correlation {show} is further from 0 than chance easily explains"), format!("The correlation {show} is no further from 0 than chance easily explains"))
}
/// The values themselves against a mean, where the variance is known: `ZTest[{5.1, 6.0, 5.6}, 0.36, 5]`.
pub fn z_values(cx: &mut Cx, a: &[Expr]) -> R {
    let v = data(&a[0]);
    cx.spend(20 * v.len() as u64)?;
    let (Some(var), Some(mu)) = (num(&a[1]), num(&a[2])) else { return cx.refuse(No::Input, "This needs the known variance and the mean to compare with") };
    if var <= 0.0 { return cx.refuse(No::Input, "A variance is above 0") }
    let (m, n) = (mean(&v), v.len() as f64);
    let l = Lean { diff: m - mu, se: (var / n).sqrt(), df: None };
    steps(cx, &l);
    let r = Result::new("ZTest", "z test").called("Estimate", "mean", real(m)).fig("compared with", mu);
    let (r, p) = l.told(cx, r, side_of(&a[3]), alpha(&a[4]), "the mean", m);
    cx.note(say!("The second number is the variance of all there are, the square of their standard deviation: here that is {sd}. If it comes from these values themselves, the t test is the right one", sd = figure(var.sqrt())));
    cx.supposes("independent", vec![])?;
    let (m, mu) = (figure(m), figure(mu));
    r.called("N", "how many values", real(n)).done(cx, a, p, alpha(&a[4]), &format!("the true mean is {mu}"), format!("The mean {m} is further from {mu} than chance easily explains"), format!("The mean {m} is no further from {mu} than chance easily explains"))
}
/// The variance of one group against a known one: a chi-square test.
pub fn spread_one(cx: &mut Cx, a: &[Expr]) -> R {
    let v = data(&a[0]);
    cx.spend(20 * v.len() as u64)?;
    let Some(want) = num(&a[1]).filter(|x| *x > 0.0) else { return cx.refuse(No::Input, "The variance to compare with is above 0") };
    let (all, df, level) = (squares(&v), v.len() as f64 - 1.0, alpha(&a[3]));
    if all <= 0.0 { return cx.refuse(No::Undefined, EQUAL) }
    let x = all / want;
    let up = dist::chi(x, df);
    let low = 1.0 - up;
    let r = Result::new("VarianceTest", "chi-square test of one variance").called("Estimate", "variance", real(all / df)).fig("compared with", want).called("Statistic", "chi-square", real(x)).curve("chi2", &[df]).fig("DegreesOfFreedom", df);
    let (r, p) = r.sided(cx, side_of(&a[2]), up, low, (2.0 * up.min(low)).min(1.0));
    let q = |p: f64| dist::place(|t| dist::chi(t, df), p, 0.0, 10.0 * df);
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    let (s, w) = (figure(all / df), figure(want));
    r.interval("the variance", level, all / q(level / 2.0), all / q(1.0 - level / 2.0)).done(cx, a, p, level, &format!("the true variance is {w}"), format!("The variance {s} is further from {w} than chance easily explains"), format!("The variance {s} is no further from {w} than chance easily explains"))
}
