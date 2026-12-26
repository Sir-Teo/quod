//! Do values look like a bell curve, is one of them out of place, and the pictures of the tests.
use crate::{out::*, read::*};
use quod_area::tails as dist;
use quod_area::draw::Picture;
use quod_area::forms::{figure, said};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

fn poly(c: &[f64], x: f64) -> f64 {
    c.iter().rev().fold(0.0, |s, c| s * x + c)
}
/// The value that stands at the k-th place of n on the bell curve.
fn score(k: usize, n: usize) -> f64 {
    -dist::normal_place((k as f64 + 0.625) / (n as f64 + 0.25))
}
/// P. Royston, Algorithm AS R94 (1995).
pub fn shapiro(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = data(&a[0]);
    let n = v.len();
    if !(3..=5000).contains(&n) { return cx.refuse(No::Unsupported, "This test takes 3 to 5,000 values"); }
    cx.spend(20_000 * n as u64)?;
    v.sort_by(f64::total_cmp);
    if v[0] == v[n - 1] { return cx.refuse(No::Undefined, "All values are equal, so they have no shape"); }
    let (nf, half) = (n as f64, n / 2);
    let m: Vec<f64> = (0..half).map(|k| score(k, n)).collect();
    let w: Vec<f64> = if n == 3 { vec![0.5f64.sqrt()] } else {
        let sum = 2.0 * m.iter().map(|x| x * x).sum::<f64>();
        let (r, root) = (1.0 / nf.sqrt(), sum.sqrt());
        let first = poly(&[0.0, 0.221157, -0.147981, -2.07119, 4.434685, -2.706056], r) - m[0] / root;
        if n > 5 {
            let second = poly(&[0.0, 0.042981, -0.293762, -1.752461, 5.682633, -3.582633], r) - m[1] / root;
            let f = ((sum - 2.0 * (m[0] * m[0] + m[1] * m[1])) / (1.0 - 2.0 * (first * first + second * second))).sqrt();
            [first, second].into_iter().chain(m[2..].iter().map(|x| -x / f)).collect()
        } else {
            let f = ((sum - 2.0 * m[0] * m[0]) / (1.0 - 2.0 * first * first)).sqrt();
            [first].into_iter().chain(m[1..].iter().map(|x| -x / f)).collect()
        }
    };
    let b: f64 = w.iter().enumerate().map(|(k, w)| w * (v[n - 1 - k] - v[k])).sum();
    let stat = (b * b / squares(&v)).min(1.0);
    let p = if n == 3 { (6.0 / std::f64::consts::PI * (stat.sqrt().asin() - 0.75f64.sqrt().asin())).clamp(0.0, 1.0) } else {
        let (y, l) = ((1.0 - stat).max(1e-300).ln(), nf.ln());
        if n <= 11 {
            let g = 0.459 * nf - 2.273;
            if y >= g { 0.0 } else { dist::normal((-(g - y).ln() - poly(&[0.544, -0.39978, 0.025054, -6.714e-4], nf)) / poly(&[1.3822, -0.77857, 0.062767, -0.0020322], nf).exp()) }
        } else { dist::normal((y - poly(&[-1.5861, -0.31082, -0.083751, 0.0038915], l)) / poly(&[-0.4803, -0.082676, 0.0030302], l).exp()) }
    };
    cx.note("With few values this test hardly ever finds anything, and with thousands it objects to trifles. Look at the picture: the points of a bell curve lie near the line");
    cx.supposes("independent", vec![])?;
    let t = figure(stat);
    Result::new("ShapiroWilkTest", "test of Shapiro and Wilk").called("Statistic", "W", real(stat)).row("P", real(p)).called("N", "how many values", real(nf))
        .done(cx, a, p, alpha(&a[1]), "the values come from a bell curve", format!("The values are further from a bell curve than chance easily explains: W = {t}"), format!("The values are compatible with a bell curve: W = {t}"))
}
/// F. Grubbs (1969): the value that is furthest from the mean.
pub fn grubbs(cx: &mut Cx, a: &[Expr]) -> R {
    let v = data(&a[0]);
    cx.spend(20 * v.len() as u64)?;
    let (n, m, d) = (v.len() as f64, mean(&v), variance(&v).sqrt());
    if n < 3.0 { return cx.refuse(No::Input, "At least three values are needed to say that one of them is out of place"); }
    if d <= 0.0 { return cx.refuse(No::Undefined, "All values are equal, so none is out of place"); }
    let far = v.iter().copied().max_by(|x, y| (x - m).abs().total_cmp(&(y - m).abs())).unwrap_or(m);
    let g = (far - m).abs() / d;
    let rest = (n - 1.0).powi(2) - n * g * g;
    let p = if rest <= 1e-12 { 0.0 } else { (2.0 * n * dist::t(g * (n * (n - 2.0) / rest).sqrt(), n - 2.0)).min(1.0) };
    cx.supposes("independent", vec![])?;
    cx.supposes("normal", vec![])?;
    cx.note("A value that is out of place is not wrong for that. Leave it out only if there is a reason, such as a slip of the pen, and say so");
    let (x, m) = (figure(far), figure(m));
    Result::new("GrubbsTest", "test of Grubbs for one outlier").called("Estimate", "furthest from the mean", real(far)).called("Statistic", "G", real(g)).row("P", real(p)).called("N", "how many values", real(n))
        .done(cx, a, p, alpha(&a[1]), "all values come from one bell curve", format!("{x} is further from the mean {m} than chance easily explains"), format!("{x} is furthest from the mean {m}, but no further than chance easily explains"))
}

// ---------- pictures ----------
/// Round numbers from `lo` to `hi`.
fn marks(lo: f64, hi: f64) -> Vec<f64> {
    let t = 10f64.powf(((hi - lo) / 5.0).log10().floor());
    let s = [1.0, 2.0, 5.0, 10.0].map(|k| k * t).into_iter().find(|s| (hi - lo) / s <= 6.0).unwrap_or(hi - lo);
    ((lo / s).ceil() as i64..=(hi / s).floor() as i64).map(|k| k as f64 * s).collect()
}
/// Every value as a point, with the mean and its 95% interval.
pub fn groups(cx: &mut Cx, a: &[Expr]) -> R {
    let g = if is_groups(&a[0]) { groups_of(cx, &a[0], 2)? } else { vec![Group { name: "the values".into(), v: data(&a[0]) }] };
    if g.len() > 12 || g.iter().any(|g| g.v.len() > 400) { return cx.refuse(No::Unsupported, "At most 12 groups of 400 values can be drawn like this"); }
    let mut all: Vec<f64> = g.iter().flat_map(|g| g.v.iter().copied()).collect();
    let ends: Vec<(f64, f64, f64)> = g.iter().map(|g| { let n = g.v.len() as f64; let m = mean(&g.v); let w = dist::t_place(0.025, n - 1.0) * (variance(&g.v) / n).sqrt(); (m, m - w, m + w) }).collect();
    cx.spend(200_000 * g.len() as u64)?;
    all.sort_by(f64::total_cmp);
    let (lo, hi) = (all[0], all[all.len() - 1]);
    let w = if hi > lo { hi - lo } else { 1.0 };
    // An interval of two values can be so long that the points would be one dot
    let (lo, hi) = (ends.iter().map(|e| e.1).fold(lo, f64::min).max(lo - 0.6 * w), ends.iter().map(|e| e.2).fold(hi, f64::max).min(hi + 0.6 * w));
    let h = hi - lo + if hi > lo { 0.0 } else { 1.0 };
    let k = g.len() as f64;
    let mut p = Picture::new([-0.35, k + 0.1], [lo - 0.16 * h, hi + 0.06 * h]).option("stretch", Expr::bool(true));
    for y in marks(lo, hi) { p = p.line([[0.0, y], [k, y]], "faint", 1.0).text([-0.03, y - 0.015 * h], figure(y), "dim", -1); }
    for (j, (g, e)) in g.iter().zip(&ends).enumerate() {
        let (x, c) = (j as f64 + 0.5, ["series1", "series2", "series3", "series4", "series5", "series6", "series7", "series8"][j % 8]);
        for (n, y) in g.v.iter().enumerate() { p = p.disc([x + 0.09 * ((n % 3) as f64 - 1.0), *y], 0.007 * (k + 0.45), c); }
        let r = x + 0.27;
        p = p.line([[r, e.1.max(lo)], [r, e.2.min(hi)]], "ink", 1.5).line([[r - 0.05, e.0], [r + 0.05, e.0]], "ink", 3.0).mark(&format!("g{j}"), say!("{name}: mean {m}, 95% interval {a} to {b}", name = g.name.clone(), m = figure(e.0), a = figure(e.1), b = figure(e.2)), None);
        p = p.text([x, lo - 0.12 * h], g.name.clone(), "ink", 0);
    }
    cx.rests_on(quod_area::Basis::Machine);
    Ok(Out::Done(p.say(say!("Each value as a point; beside them the mean with its 95% interval, for {n} groups", n = g.len())).done()))
}
/// The curve that p is an area under, with the part that counts in colour.
pub fn area(cx: &mut Cx, a: &[Expr]) -> R {
    let [_, r] = a[0].args() else { return Ok(Out::Same) };
    let curve = said(r, "Names").and_then(|n| said(n, "Curve")).cloned();
    let (Some(c), Some(x), Some(p)) = (curve, said(r, "Statistic").and_then(num), said(r, "P").and_then(num)) else { return cx.refuse(No::Unsupported, "The p-value of this test was counted, and is no area under a curve") };
    let (name, df) = (c.args()[0].as_str().unwrap_or(""), c.args()[1..].iter().filter_map(num).collect::<Vec<_>>());
    let both = matches!(name, "t" | "z");
    let kind = said(r, "Names").and_then(|n| said(n, "P")).and_then(Expr::as_str).unwrap_or("");
    cx.spend(400_000)?;
    let lg = dist::ln_gamma;
    let height = |x: f64| match name {
        "z" => (-0.5 * x * x).exp(),
        "t" => (-(0.5 * (df[0] + 1.0)) * (x * x / df[0]).ln_1p()).exp(),
        "chi2" => ((0.5 * df[0] - 1.0) * x.ln() - 0.5 * x - 0.5 * df[0] * 2f64.ln() - lg(0.5 * df[0])).exp(),
        _ => (0.5 * df[0] * (df[0] / df[1]).ln() + (0.5 * df[0] - 1.0) * x.ln() - 0.5 * (df[0] + df[1]) * (df[0] * x / df[1]).ln_1p() - lg(0.5 * df[0]) - lg(0.5 * df[1]) + lg(0.5 * (df[0] + df[1]))).exp(),
    };
    let above = |x: f64| match name { "chi2" => dist::chi(x, df[0]), _ => dist::f(x, df[0], df[1]) };
    let far = if both { (x.abs() * 1.2).clamp(3.6, 12.0) } else { (x * 1.15).max(dist::place(above, 0.005, 0.0, 10.0)).min(400.0) };
    let from = if both { -far } else { 0.003 * far };
    let n = cx.fine(240);
    let at = |lo: f64, hi: f64| (0..=n).map(move |k| lo + (hi - lo) * k as f64 / n as f64).map(|x| [x, height(x)]).collect::<Vec<_>>();
    // With one degree of freedom these curves rise without an end at 0
    let top = at(from, far).iter().map(|q| q[1]).fold(0.0, f64::max).min(if both { 1.0 } else { 3.0 * height(0.25 * far).max(height(0.1 * far)) });
    let flat = |v: Vec<[f64; 2]>| v.into_iter().map(|q| [q[0], q[1].min(1.05 * top)]).collect::<Vec<_>>();
    let mut d = Picture::new([from - 0.03 * far, 1.03 * far], [-0.16 * top, 1.12 * top]).option("stretch", Expr::bool(true));
    let fill = |d: Picture, lo: f64, hi: f64| d.area([[lo, 0.0]].into_iter().chain(flat(at(lo, hi))).chain([[hi, 0.0]]), "series1");
    let (left, right) = (kind.contains("less") || kind == "p, two-sided" || kind == "p, one-sided" && x < 0.0, !kind.contains("less") && !(kind == "p, one-sided" && x < 0.0));
    let y = if kind.contains("two-sided") { x.abs() } else if kind.contains("less") || kind == "p, one-sided" && x < 0.0 { -x } else { x };
    if both && left && -y > from { d = fill(d, from, (-y).min(far)); }
    if right && y < far { d = fill(d, y.max(from), far); }
    d = d.line(flat(at(from, far)), "ink", 1.5).line([[from, 0.0], [far, 0.0]], "dim", 1.0).line([[x.clamp(from, far), 0.0], [x.clamp(from, far), 0.62 * top]], "series2", 2.0).text([x.clamp(from, far), 0.66 * top], format!("{} = {}", said(r, "Names").and_then(|n| said(n, "Statistic")).and_then(Expr::as_str).unwrap_or(""), figure(x)), "ink", if x > 0.6 * far { -1 } else if x < -0.6 * far { 1 } else { 0 });
    for m in marks(from, far) { d = d.text([m, -0.1 * top], figure(m), "dim", 0); }
    let p = p_text(p);
    cx.rests_on(quod_area::Basis::Machine);
    Ok(Out::Done(d.say(say!("What chance alone would give, as a curve. The coloured part is as far off as this result or further: {p}", p)).done()))
}
/// The values in order against the places that a bell curve would give them.
pub fn quantiles(cx: &mut Cx, a: &[Expr]) -> R {
    // Of several groups each is measured from its own mean
    let mut v = if is_groups(&a[0]) { let g = groups_of(cx, &a[0], 2)?; g.iter().flat_map(|g| { let m = mean(&g.v); g.v.iter().map(move |x| x - m).collect::<Vec<_>>() }).collect() } else { data(&a[0]) };
    let n = v.len();
    if !(3..=1000).contains(&n) { return cx.refuse(No::Unsupported, "This picture takes 3 to 1,000 values"); }
    cx.spend(20_000 * n as u64)?;
    v.sort_by(f64::total_cmp);
    let (m, d) = (mean(&v), variance(&v).sqrt());
    if d <= 0.0 { return cx.refuse(No::Undefined, "All values are equal, so they have no shape"); }
    let q: Vec<[f64; 2]> = v.iter().enumerate().map(|(k, x)| [score(k, n), *x]).collect();
    let e = q[n - 1][0] * 1.12;
    let (lo, hi) = (v[0].min(m - e * d), v[n - 1].max(m + e * d));
    let h = hi - lo;
    let mut p = Picture::new([-1.32 * e, 1.08 * e], [lo - 0.14 * h, hi + 0.06 * h]).option("stretch", Expr::bool(true));
    for y in marks(lo, hi) { p = p.line([[-e, y], [e, y]], "faint", 1.0).text([-1.03 * e, y - 0.015 * h], figure(y), "dim", -1); }
    p = p.line([[-e, m - e * d], [e, m + e * d]], "dim", 1.5);
    for q in q { p = p.disc(q, 0.016 * e, "series1"); }
    p = p.text([0.0, lo - 0.11 * h], "where a bell curve would have them", "dim", 0);
    cx.rests_on(quod_area::Basis::Machine);
    Ok(Out::Done(p.say("The values in order against the places that a bell curve would give them. The closer to the line, the more they look like one").done()))
}
