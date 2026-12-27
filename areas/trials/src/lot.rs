//! Taking a sample out of a lot and deciding about the whole. All chances are added up exactly, in fractions.
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::tables::{Column, Table};
use quod_area::{say, tails, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// The chance of at most c bad ones among n, if each is bad with the chance p.
fn endless(n: usize, c: usize, p: f64) -> f64 {
    if p <= 0.0 || c >= n { return 1.0 }
    if p >= 1.0 { return 0.0 }
    let first = n as f64 * (-p).ln_1p();
    (0..=c).map(|k| (tails::ln_choose(n as f64, k as f64) + k as f64 * p.ln() - k as f64 * (-p).ln_1p() + first).exp()).sum::<f64>().min(1.0)
}
/// The same out of a lot of `all` with `bad` bad ones.
fn finite(n: usize, c: usize, bad: usize, all: usize) -> f64 {
    let f = |a: usize, b: usize| tails::ln_choose(a as f64, b as f64);
    (0..=c.min(bad).min(n)).filter(|k| n - k <= all - bad).map(|k| (f(bad, k) + f(all - bad, n - k) - f(all, n)).exp()).sum::<f64>().min(1.0)
}
fn plan(cx: &mut Cx, n: &Expr, c: &Expr) -> R<(usize, usize)> {
    match (whole(n), whole(c)) { (Some(n), Some(c)) if n >= 1 && c < n && n <= 100_000 => Ok((n, c)), _ => cx.refuse(No::Input, "A plan is a sample of 1 to 100,000 pieces, and a number of bad ones below that with which the lot is still taken") }
}
fn lot(cx: &mut Cx, e: &Expr, n: usize) -> R<Option<usize>> {
    match whole(e) { Some(0) => Ok(None), Some(m) if m >= n && m <= 100_000_000 => Ok(Some(m)), _ => cx.refuse(No::Input, say!("The lot is at least as large as the sample of {n}", n)) }
}
pub fn chance(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, c) = plan(cx, &a[0], &a[1])?;
    let all = lot(cx, &a[3], n)?;
    let Some(p) = exact(&a[2]).filter(|p| !p.is_neg() && *p <= Rat::one()) else { return cx.refuse(No::Input, "The share of bad pieces is from 0 to 1") };
    if a[2].as_real().is_some() { cx.rests_on(Basis::Machine) }
    cx.note("The chance that a lot with this share of bad pieces is taken");
    let Some(all) = all else {
        cx.note("For a lot that is much larger than the sample, or for a process that goes on");
        // A fraction of a hundred digits tells nobody more than its first ten
        if n as u64 * p.den().bits() as u64 > 120 { cx.rests_on(Basis::Machine); return Ok(Out::Done(Expr::real(endless(n, c, p.to_f64())))) }
        cx.spend((n * c.max(1)) as u64 * 60)?;
        let q = &Rat::one() - &p;
        let (mut term, mut sum) = (q.pow(n as i64), Rat::zero());
        if q.is_zero() { return Ok(Out::Done(Expr::from(0))) }
        let odds = &p * &q.recip();
        for k in 0..=c { sum = &sum + &term; term = &(&term * &odds) * &Rat::frac((n - k) as i64, k as i64 + 1); }
        return Ok(Out::Done(Expr::rat(sum)));
    };
    let bad = &p * &Rat::from(all as i64);
    let Some(bad) = bad.is_int().then(|| bad.to_i64()).flatten() else { return cx.refuse(No::Input, say!("{p} of {all} pieces is no whole number of bad ones", p = percent(p.to_f64()), all)) };
    let bad = bad as usize;
    cx.note(say!("There are {bad} bad pieces among {all}", bad, all));
    if n > 400 { cx.rests_on(Basis::Machine); return Ok(Out::Done(Expr::real(finite(n, c, bad, all)))) }
    // The ways to draw n without a bad one, over all ways; then one bad one more at a time
    cx.spend((n + c + 2) as u64 * n as u64 * 20)?;
    let mut sum = Rat::zero();
    for k in 0..=c.min(bad) {
        if n - k > all - bad { continue }
        // C(bad, k) C(all - bad, n - k) / C(all, n)
        let mut t = Rat::one();
        for i in 0..n { t = &t * &Rat::frac(if i < k { (bad - i) as i64 } else { (all - bad - (i - k)) as i64 }, (all - i) as i64) }
        for i in 0..k { t = &t * &Rat::frac((n - i) as i64, i as i64 + 1) }
        sum = &sum + &t;
    }
    Ok(Out::Done(Expr::rat(sum)))
}
/// The smallest sample for two promises: to whoever delivers and to whoever buys.
pub fn design(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<f64> = a.iter().filter_map(num).collect();
    let [good, bad, alpha, beta] = v[..] else { return cx.refuse(No::Input, "This takes four shares between 0 and 1") };
    if v.iter().any(|x| *x <= 0.0 || *x >= 1.0) || good >= bad || alpha + beta >= 1.0 { return cx.refuse(No::Input, "The good share of bad pieces has to be below the poor one, and the two risks together below 1") }
    for c in 0..200usize {
        cx.spend(20_000)?;
        // The smallest n that keeps the poor lots out, and does it still let the good ones in?
        let (mut lo, mut hi) = (c + 1, c + 2);
        while endless(hi, c, bad) > beta { lo = hi; hi *= 2; if hi > 10_000_000 { return cx.refuse(No::Unsupported, "This would take a sample of more than ten million pieces") } }
        while hi - lo > 1 { let m = (lo + hi) / 2; if endless(m, c, bad) > beta { lo = m } else { hi = m } }
        let n = if endless(c + 1, c, bad) <= beta { c + 1 } else { hi };
        if endless(n, c, good) >= 1.0 - alpha {
            cx.note(say!("Lots with {good} bad pieces are taken {a} of the time, lots with {bad} bad pieces {b}", good = percent(good), a = percent(endless(n, c, good)), bad = percent(bad), b = percent(endless(n, c, bad))));
            cx.note("For lots much larger than the sample, taken at random. No plan of a printed standard: those tables have rules of their own");
            cx.rests_on(Basis::Machine);
            return Ok(Out::Done(findings("AcceptancePlan", a, vec![rule("Says", s(format!("Look at {n} pieces and take the lot if at most {c} of them {} bad", if c == 1 { "is" } else { "are" }))), rule("sample", Expr::from(n as i64)), rule("taken with at most", Expr::from(c as i64)), rule("risk of refusing a good lot", s(percent(1.0 - endless(n, c, good)))), rule("risk of taking a poor lot", s(percent(endless(n, c, bad))))])));
        }
    }
    cx.refuse(No::Unsupported, "The two shares are so close that this would take more than 200 allowed bad pieces")
}
/// How many to look at in a lot, if none of them may be bad.
pub fn sample(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(all) = whole(&a[0]).filter(|n| (1..=100_000_000).contains(n)) else { return cx.refuse(No::Input, "The lot has 1 to 100 million pieces") };
    let (Some(p), Some(sure)) = (num(&a[1]).filter(|p| *p > 0.0 && *p < 1.0), num(&a[2]).filter(|p| *p > 0.0 && *p < 1.0)) else { return cx.refuse(No::Input, "Both the share of bad pieces and the certainty are between 0 and 1") };
    // The fewest bad ones that are such a share, or a lot with just that many could slip through
    let bad = ((p * all as f64 - 1e-9).ceil() as usize).max(1);
    cx.spend(20_000)?;
    let (mut lo, mut hi) = (0, all);
    while hi - lo > 1 { let m = (lo + hi) / 2; if finite(m, 0, bad, all) > 1.0 - sure + 1e-12 { lo = m } else { hi = m } }
    cx.note(say!("Taken for this: a lot with {bad} bad pieces or more, {p} of it, is to be found out in {sure} of all cases", bad, p = percent(p), sure = percent(sure)));
    cx.note("The pieces have to be taken at random out of the whole lot. If one of them is bad, the lot is not what it should be. If none is, it can still have some, only fewer");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(findings("LotSample", a, vec![rule("Says", s(format!("Look at {hi} of the {all} pieces. If none of them is bad, you can be {} sure that fewer than {} are", percent(sure), percent(p)))), rule("sample", Expr::from(hi as i64)), rule("a lot with too many bad ones slips through", s(percent(finite(hi, 0, bad, all))))])))
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, c) = plan(cx, &a[0], &a[1])?;
    let all = lot(cx, &a[2], n)?;
    // From nearly always taken to nearly never
    let far = (1..=400).map(|k| k as f64 / 400.0).find(|p| endless(n, c, *p) < 0.05).unwrap_or(1.0);
    let step = [0.001, 0.002, 0.005, 0.01, 0.02, 0.05, 0.1].into_iter().find(|s| far / s <= 13.0).unwrap_or(0.1);
    let p: Vec<f64> = (1..=14).map(|k| k as f64 * step).filter(|p| *p < 1.0).collect();
    cx.spend((c * p.len()) as u64 * 60)?;
    let taken: Vec<f64> = p.iter().map(|p| endless(n, c, *p)).collect();
    let big = all.map(|x| x as f64);
    let left = |k: usize| p[k] * taken[k] * big.map_or(1.0, |m| (m - n as f64) / m);
    let mut cols = vec![Column::floats("bad pieces", "%", p.iter().map(|p| 100.0 * p).collect()), Column::floats("lot is taken", "%", taken.iter().map(|p| 100.0 * p).collect()), Column::floats("bad pieces that go through", "%", (0..p.len()).map(|k| 100.0 * left(k)).collect())];
    if let Some(m) = big { cols.push(Column::floats("pieces to look at", "", taken.iter().map(|t| n as f64 + (1.0 - t) * (m - n as f64)).collect())) }
    let worst = (0..2000).map(|k| k as f64 / 2000.0 * far * 1.5).filter(|p| *p <= 1.0).map(|p| p * endless(n, c, p) * big.map_or(1.0, |m| (m - n as f64) / m)).fold(0.0, f64::max);
    cx.note(say!("If refused lots are looked through piece by piece and the bad pieces replaced, at most {worst} bad pieces go through on average, whatever comes in", worst = percent(worst)));
    cx.note("For lots much larger than the sample, which is taken at random");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Table::new(cols).expr(cx)?))
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, c) = plan(cx, &a[0], &a[1])?;
    let far = (1..=400).map(|k| k as f64 / 400.0).find(|p| endless(n, c, *p) < 0.01).unwrap_or(1.0);
    cx.spend(c as u64 * 10_000)?;
    let q = 100.0 * far;
    let mut p = Picture::new([-0.13 * q, 1.03 * q], [-0.13, 1.06]).option("stretch", Expr::bool(true));
    for k in 0..=5 { let y = k as f64 / 5.0; p = p.line([[0.0, y], [q, y]], "faint", 1.0).text([-0.015 * q, y - 0.015], format!("{}%", 20 * k), "dim", -1).text([q * y, -0.085], format!("{}%", figure(q * y)), "dim", 0) }
    p = p.line((0..=150).map(|k| k as f64 / 150.0 * far).map(|p| [100.0 * p, endless(n, c, p)]), "series1", 2.5);
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(p.say(say!("How often a lot is taken, upwards, against its share of bad pieces, to the right, for a sample of {n} with at most {c} bad ones", n, c)).done()))
}
