//! Tests about counts and shares: coins, dice, polls, two versions of a page, tables.
use crate::{out::*, read::*};
use quod_area::tails as dist;
use quod_area::forms::figure;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// The exact interval of Clopper and Pearson for a share.
fn exact(k: f64, n: f64, level: f64) -> (f64, f64) {
    let q = |p: f64, a: f64, b: f64| { let (mut lo, mut hi) = (0.0, 1.0); for _ in 0..100 { let m = 0.5 * (lo + hi); if dist::beta(m, a, b) < p { lo = m } else { hi = m } } 0.5 * (lo + hi) };
    (if k == 0.0 { 0.0 } else { q(level / 2.0, k, n - k + 1.0) }, if k == n { 1.0 } else { q(1.0 - level / 2.0, k + 1.0, n - k) })
}
fn wilson(k: f64, n: f64, z: f64) -> (f64, f64) {
    let (p, c) = (k / n, z * z / n);
    let (m, w) = ((p + c / 2.0) / (1.0 + c), z / (1.0 + c) * (p * (1.0 - p) / n + c / (4.0 * n)).sqrt());
    (if k == 0.0 { 0.0 } else { m - w }, if k == n { 1.0 } else { m + w })
}
/// Upper tail, lower tail, and both: all outcomes that are no likelier than the one seen.
fn binomial(cx: &mut Cx, k: f64, n: f64, p: f64) -> R<(f64, f64, f64)> {
    let (up, low) = (if k == 0.0 { 1.0 } else { dist::beta(p, k, n - k + 1.0) }, if k == n { 1.0 } else { dist::beta(1.0 - p, n - k, k + 1.0) });
    if n > 100_000.0 {
        cx.note("With so many tries p on both sides is twice the smaller side");
        return Ok((up, low, (2.0 * up.min(low)).min(1.0)));
    }
    cx.spend(60 * n as u64)?;
    let c = dist::binomial(n as u64, p);
    let seen = c[k as usize] * (1.0 + 1e-7);
    Ok((up, low, c.iter().filter(|x| **x <= seen).sum::<f64>().min(1.0)))
}
pub fn share(cx: &mut Cx, a: &[Expr]) -> R {
    let v = data(&a[0]);
    let (k, n, p0, level) = (v[0], v[1], num(&a[1]).unwrap_or(0.5), alpha(&a[3]));
    let (up, low, two) = binomial(cx, k, n, p0)?;
    let r = Result::new("BinomialTest", "exact binomial test").called("Estimate", "share seen", real(k / n)).fig("compared with", p0).called("N", "tries", real(n)).fig("expected", n * p0);
    let (r, p) = r.sided(cx, side_of(&a[2]), up, low, two);
    let (lo, hi) = exact(k, n, level);
    cx.supposes("independent", vec![])?;
    let (t, q) = (format!("{} of {} is {}", v[0], v[1], percent(k / n)), percent(p0));
    r.interval("the true share", level, lo, hi).done(cx, a, p, level, &format!("the true share is {q}"), format!("{t}, further from {q} than chance easily explains"), format!("{t}, no further from {q} than chance easily explains"))
}
/// Two shares: an A/B test, two polls, a drug and a placebo.
pub fn two_shares(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y, level) = (data(&a[0]), data(&a[1]), alpha(&a[3]));
    let (k, n, j, m) = (x[0], x[1], y[0], y[1]);
    let (p, q, all) = (k / n, j / m, (k + j) / (n + m));
    if all == 0.0 || all == 1.0 { return cx.refuse(No::Undefined, "Both shares are the same end of the scale, all or none, so there is nothing to compare"); }
    let mut r = Result::new("TwoSharesTest", "test of two shares").row("shares", list([p, q])).called("Estimate", "difference of the shares", real(p - q));
    if q > 0.0 { r = r.fig("first over second", p / q); }
    let least = all.min(1.0 - all) * n.min(m);
    let (r, v) = if least < 5.0 && n + m <= 100_000.0 {
        cx.note("Some counts are so small that the normal curve is no good. This p is counted exactly, after Fisher");
        cx.spend(200 * (n + m) as u64)?;
        let (up, low, two) = fisher_tails(k, n - k, j, m - j);
        r.sided(cx, side_of(&a[2]), up, low, two)
    } else {
        let z = (p - q) / (all * (1.0 - all) * (1.0 / n + 1.0 / m)).sqrt();
        r.called("Statistic", "z", real(z)).curve("z", &[]).sided(cx, side_of(&a[2]), dist::normal(z), dist::normal(-z), 2.0 * dist::normal(z.abs()))
    };
    // R. Newcombe (1998), method 10: from the interval of Wilson for each share
    let z = dist::normal_place(level / 2.0);
    let ((l1, u1), (l2, u2)) = (wilson(k, n, z), wilson(j, m, z));
    let r = r.interval("the difference", level, p - q - ((p - l1).powi(2) + (u2 - q).powi(2)).sqrt(), p - q + ((u1 - p).powi(2) + (q - l2).powi(2)).sqrt());
    cx.supposes("independent", vec![])?;
    let (s, t) = (percent(p), percent(q));
    r.done(cx, a, v, level, "both true shares are equal", format!("{s} and {t} differ by more than chance easily explains"), format!("{s} and {t} differ by no more than chance easily explains"))
}
/// Counts of events in equal times or places: 30 accidents and 45.
pub fn two_counts(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(x), Some(y)) = (num(&a[0]), num(&a[1])) else { return cx.refuse(No::Input, "This needs two counts") };
    if [x, y].iter().any(|x| *x < 0.0 || x.fract() != 0.0 || *x > 1e9) { return cx.refuse(No::Input, "Counts are whole numbers from 0 to a billion"); }
    if x + y == 0.0 { return cx.refuse(No::Undefined, "Nothing happened on either side, so there is nothing to compare"); }
    let (up, low, two) = binomial(cx, x, x + y, 0.5)?;
    let (r, p) = Result::new("TwoCountsTest", "exact test of two counts").row("counts", list([x, y])).called("Estimate", "ratio of the counts", if y > 0.0 { real(x / y) } else { s("no limit") }).sided(cx, "two-sided", up, low, two);
    cx.supposes("independent", vec![])?;
    cx.note("Both counts are taken over the same time, the same area or the same number of people. For shares of different numbers ask with both, 30 of 400 and 45 of 500");
    r.done(cx, a, p, alpha(&a[2]), "such events are equally frequent on both sides", format!("{x} and {y} differ by more than chance easily explains"), format!("{x} and {y} differ by no more than chance easily explains"))
}
fn small(cx: &mut Cx, e: f64, more: &str) {
    if e < 5.0 { cx.note(say!("The smallest count that is expected is {e}. Below 5 the chi-square curve is only a rough guide{more}", e = figure(e), more = more.to_string())); }
}
/// Counts against what is expected of them.
pub fn fit(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, w) = (data(&a[0]), data(&a[1]));
    if v.iter().any(|x| *x < 0.0 || x.fract() != 0.0) { return cx.refuse(No::Input, "This test takes counts, whole numbers of how often each thing happened, and no shares or measured values"); }
    let total: f64 = v.iter().sum();
    if total == 0.0 { return cx.refuse(No::Undefined, "Nothing was counted"); }
    let w = if w.is_empty() { cx.note("Nothing else was said, so each one is expected equally often"); vec![1.0; v.len()] } else { w };
    if w.len() != v.len() { return cx.refuse(No::Input, say!("There are {n} counts and {m} expected ones", n = v.len(), m = w.len())); }
    if w.iter().any(|x| *x <= 0.0) { return cx.refuse(No::Input, "What is expected has to be above 0 everywhere"); }
    let sum: f64 = w.iter().sum();
    let e: Vec<f64> = w.iter().map(|x| x / sum * total).collect();
    if (sum - total).abs() > 1e-9 * total && (sum - 1.0).abs() > 1e-9 && a[1].len() > 0 { cx.note(say!("What is expected was taken as a ratio, so that it adds up to {n} as the counts do", n = figure(total))); }
    let (x, df) = (v.iter().zip(&e).map(|(o, e)| (o - e) * (o - e) / e).sum::<f64>(), v.len() as f64 - 1.0);
    if cx.explains() && v.len() <= 12 { cx.step("ChiStep", s(v.iter().zip(&e).map(|(o, e)| format!("({} - {})^2/{}", figure(*o), figure(*e), figure(*e))).collect::<Vec<_>>().join(" + ")), Expr::real(x)); }
    let p = dist::chi(x, df);
    small(cx, e.iter().copied().fold(f64::MAX, f64::min), "");
    cx.supposes("independent", vec![])?;
    let equal = a[1].is_empty();
    Result::new("ChiSquareFitTest", "chi-square test of fit").row("expected", list(e)).called("Statistic", "chi-square", real(x)).curve("chi2", &[df]).fig("DegreesOfFreedom", df).row("P", real(p))
        .done(cx, a, p, alpha(&a[2]), if equal { "all of them are equally likely" } else { "the expected shares are right" }, format!("The counts are further from {} than chance easily explains", if equal { "equal shares" } else { "what is expected" }), format!("The counts are no further from {} than chance easily explains", if equal { "equal shares" } else { "what is expected" }))
}
struct Sums { rows: Vec<f64>, cols: Vec<f64>, all: f64 }
fn sums(cx: &mut Cx, t: &[Vec<f64>]) -> R<Sums> {
    let rows: Vec<f64> = t.iter().map(|r| r.iter().sum()).collect();
    let cols: Vec<f64> = (0..t[0].len()).map(|c| t.iter().map(|r| r[c]).sum()).collect();
    if rows.iter().chain(&cols).any(|x| *x == 0.0) { return cx.refuse(No::Undefined, "A row or a column of this table has only zeros. Leave it out"); }
    cx.spend(100 * (rows.len() * cols.len()) as u64)?;
    Ok(Sums { all: rows.iter().sum(), rows, cols })
}
/// Does the row have anything to do with the column?
pub fn independence(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(&a[0]);
    let m = sums(cx, &t)?;
    let e = |i: usize, j: usize| m.rows[i] * m.cols[j] / m.all;
    let each = || (0..t.len()).flat_map(|i| (0..t[0].len()).map(move |j| (i, j)));
    let x: f64 = each().map(|(i, j)| (t[i][j] - e(i, j)).powi(2) / e(i, j)).sum();
    let df = ((t.len() - 1) * (t[0].len() - 1)) as f64;
    let p = dist::chi(x, df);
    let least = each().map(|(i, j)| e(i, j)).fold(f64::MAX, f64::min);
    let v = (x / m.all / (t.len().min(t[0].len()) - 1) as f64).sqrt();
    let mut r = Result::new("IndependenceTest", "chi-square test of a table").called("Statistic", "chi-square", real(x)).curve("chi2", &[df]).fig("DegreesOfFreedom", df).row("P", real(p)).called("Effect", "strength V (Cramér), from 0 to 1", real(v)).called("N", "counted in all", real(m.all));
    if df == 1.0 {
        let y: f64 = each().map(|(i, j)| ((t[i][j] - e(i, j)).abs() - 0.5f64.min((t[i][j] - e(i, j)).abs())).powi(2) / e(i, j)).sum();
        r = r.called("P1", "p with the correction of Yates", real(dist::chi(y, 1.0)));
        if m.all <= 100_000.0 { cx.spend(200 * m.all as u64)?; r = r.called("P2", "p counted exactly (Fisher)", real(fisher_tails(t[0][0], t[0][1], t[1][0], t[1][1]).2)); }
    }
    small(cx, least, if df == 1.0 { ", so take the p of Fisher" } else { ". Join rows or columns that belong together" });
    cx.supposes("independent", vec![])?;
    r.done(cx, a, p, alpha(&a[1]), "the row has nothing to do with the column", "Rows and columns go together more than chance easily explains".into(), "Rows and columns go together no more than chance easily explains".into())
}
/// What would be expected if the row had nothing to do with the column.
pub fn expected(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(&a[0]);
    let m = sums(cx, &t)?;
    let q = |x: f64| quod_num::Rat::from(x as i64);
    let rows = m.rows.iter().map(|r| Expr::list(m.cols.iter().map(|c| Expr::rat(&(&q(*r) * &q(*c)) / &q(m.all))).collect())).collect();
    Ok(quod_area::Out::Done(Expr::list(rows)))
}
/// The table a, b / c, d among all with the same sums: a at least so large, at most so large, and no likelier ones.
fn fisher_tails(a: f64, b: f64, c: f64, d: f64) -> (f64, f64, f64) {
    let (r, k, n) = (a + b, a + c, a + b + c + d);
    let (lo, hi) = ((r + k - n).max(0.0) as i64, r.min(k) as i64);
    let at = |x: f64| (dist::ln_choose(k, x) + dist::ln_choose(n - k, r - x) - dist::ln_choose(n, r)).exp();
    let seen = at(a) * (1.0 + 1e-7);
    let sum = |f: &dyn Fn(f64, f64) -> bool| (lo..=hi).map(|x| (x as f64, at(x as f64))).filter(|x| f(x.0, x.1)).map(|x| x.1).sum::<f64>().min(1.0);
    (sum(&|x, _| x >= a), sum(&|x, _| x <= a), sum(&|_, p| p <= seen))
}
pub fn fisher(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(&a[0]);
    let m = sums(cx, &t)?;
    if m.all > 1e6 { return cx.refuse(No::Unsupported, "For more than a million there is no need to count: IndependenceTest gives the same"); }
    cx.spend(300 * m.all as u64)?;
    let (x, y, z, w) = (t[0][0], t[0][1], t[1][0], t[1][1]);
    let (up, low, two) = fisher_tails(x, y, z, w);
    let odds = x * w / (y * z);
    let level = alpha(&a[2]);
    let r = Result::new("FisherExactTest", "exact test of Fisher").called("Estimate", "odds ratio", if odds.is_finite() { real(odds) } else { s("no limit") });
    let (mut r, p) = r.sided(cx, side_of(&a[1]), up, low, two);
    if [x, y, z, w].iter().all(|x| *x > 0.0) {
        let e = dist::normal_place(level / 2.0) * [x, y, z, w].iter().map(|x| 1.0 / x).sum::<f64>().sqrt();
        r = r.interval("the odds ratio, roughly", level, odds * (-e).exp(), odds * e.exp());
    }
    cx.note("Counted over all tables with the same sums of rows and columns. On both sides counts every table that is no likelier than this one");
    cx.supposes("independent", vec![])?;
    r.called("N", "counted in all", real(m.all)).done(cx, a, p, level, "the row has nothing to do with the column", "Rows and columns go together more than chance easily explains".into(), "Rows and columns go together no more than chance easily explains".into())
}
/// The same people asked twice: only those who changed say something.
pub fn mcnemar(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(&a[0]);
    let (b, c) = (t[0][1], t[1][0]);
    if b + c == 0.0 { return cx.refuse(No::Undefined, "Nobody changed, so there is nothing to test"); }
    let (_, _, two) = binomial(cx, b, b + c, 0.5)?;
    cx.note("The table has the answers before as rows and those after as columns, both in the same order. Only the two fields of those who changed count");
    cx.supposes("independent", vec![])?;
    Result::new("McNemarTest", "exact test of McNemar for pairs").row("changed one way, and the other", list([b, c])).row("P", real(two)).called("P1", "p from the chi-square curve", real(dist::chi((b - c) * (b - c) / (b + c), 1.0)))
        .done(cx, a, two, alpha(&a[1]), "changes in both directions are equally likely", format!("{b} changed one way and {c} the other, more unequal than chance easily explains"), format!("{b} changed one way and {c} the other, no more unequal than chance easily explains"))
}
/// Between which borders the true share lies: `ShareInterval[{40, 100}, 19/20, "Wilson"]`.
pub fn share_interval(cx: &mut Cx, a: &[Expr]) -> R {
    let v = data(&a[0]);
    let (k, n, sure) = (v[0], v[1], 1.0 - alpha(&a[1]));
    let level = 1.0 - sure;
    let z = dist::normal_place(level / 2.0);
    let p = k / n;
    let how = a[2].as_str().unwrap_or("Wilson");
    let around = |p: f64, n: f64| { let w = z * (p * (1.0 - p) / n).sqrt(); (p - w, p + w) };
    let (lo, hi) = match how {
        "Wald" => { if k.min(n - k) < 10.0 { cx.note("With fewer than 10 on one side the textbook formula is poor. Wilson's interval is better there") } around(p, n) }
        "Agresti-Coull" => { let m = n + z * z; around((k + z * z / 2.0) / m, m) }
        "exact" => exact(k, n, level),
        _ => wilson(k, n, z),
    };
    cx.note(match how { "Wald" => "By the formula of textbooks: p plus or minus z Sqrt[p (1 - p)/n]", "Agresti-Coull" => "By A. Agresti and B. Coull (1998)", "exact" => "By C. Clopper and E. Pearson (1934), which is wide enough in every case", _ => "By E. Wilson (1927), which stays good for few values and for shares near 0% or 100%" });
    cx.rests_on(quod_area::Basis::Machine);
    Ok(quod_area::Out::Done(list([lo.max(0.0), hi.min(1.0)])))
}
pub fn way(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim());
    let t = t.trim_start_matches("by ").trim_start_matches("the ").trim_end_matches(" interval").trim_end_matches(" method").trim_end_matches(" formula").trim_end_matches("'s");
    Some(s(match t { "wilson" | "wilson score" | "score" => "Wilson", "wald" | "normal" | "textbook" | "normal approximation" | "simple" => "Wald", "agresti" | "agresti-coull" | "agresti coull" => "Agresti-Coull", "exact" | "clopper-pearson" | "clopper pearson" => "exact", _ => return None }))
}
pub fn is_way(e: &Expr) -> bool { matches!(e.as_str(), Some("Wilson" | "Wald" | "Agresti-Coull" | "exact")) }
/// The chi-square test of a two by two table with the correction of Yates.
pub fn yates(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(&a[0]);
    let m = sums(cx, &t)?;
    let gap = (t[0][0] - m.rows[0] * m.cols[0] / m.all).abs();
    let y: f64 = (0..4).map(|k| (gap - gap.min(0.5)).powi(2) / (m.rows[k / 2] * m.cols[k % 2] / m.all)).sum();
    let p = dist::chi(y, 1.0);
    cx.supposes("independent", vec![])?;
    Result::new("YatesTest", "chi-square test of a table with the correction of Yates").called("Statistic", "chi-square", real(y)).curve("chi2", &[1.0]).fig("DegreesOfFreedom", 1.0).row("P", real(p)).called("N", "counted in all", real(m.all))
        .done(cx, a, p, alpha(&a[1]), "the row has nothing to do with the column", "Rows and columns go together more than chance easily explains".into(), "Rows and columns go together no more than chance easily explains".into())
}
