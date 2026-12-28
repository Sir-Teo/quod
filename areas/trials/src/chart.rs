//! Control charts: is the process still the same as before? The factors behind the limits are integrated here and not copied
//! from a table: how wide n values of a bell curve lie apart on average, and how much that scatters.
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::{say, tails, Basis, Cx, No, Out, R};
use quod_expr::Expr;

/// The mean and the spread of the range of n values of the standard bell curve, d2 and d3.
fn range(n: usize) -> [f64; 2] {
    // Everything on one grid with a step of 1/20: the least value x, and the range u
    let h = 0.05;
    let f: Vec<f64> = (-180..=180).map(|k| 1.0 - tails::normal(k as f64 * h)).collect();
    let p = |x: f64| x.powi(n as i32);
    // E(range) = integral of 1 - F^n - (1 - F)^n, which falls so fast on both sides that the plain sum is exact
    let mean = h * f.iter().map(|f| 1.0 - p(*f) - p(1.0 - f)).sum::<f64>();
    // Beyond both ends of the grid it is 0. E(range^2) = twice the integral over x < y of 1 - F(y)^n - (1 - F(x))^n + (F(y) - F(x))^n
    let inner = |u: usize| h * (0..f.len()).map(|k| { let (x, y) = (f[k], f.get(k + u).copied().unwrap_or(1.0)); 1.0 - p(y) - p(1.0 - x) + p(y - x) }).sum::<f64>();
    let g: Vec<f64> = (0..=360).map(inner).collect();
    // E(range beyond u) begins with the slope -1, and for 3 values with a third derivative of sqrt(3)/pi, which the rule of
    // the trapezoid has to be told (Euler and Maclaurin)
    let square = 2.0 * h * (g.iter().sum::<f64>() - g[0] / 2.0) - h * h / 6.0 - if n == 3 { h.powi(4) / 360.0 * 3f64.sqrt() / std::f64::consts::PI } else { 0.0 };
    [mean, (square - mean * mean).sqrt()]
}
/// How much too small a standard deviation from n values is on average, for a bell curve.
fn c4(n: usize) -> f64 {
    let n = n as f64;
    (2.0 / (n - 1.0)).sqrt() * (tails::ln_gamma(n / 2.0) - tails::ln_gamma((n - 1.0) / 2.0)).exp()
}
pub fn width(cx: &mut Cx, n: usize) -> R<[f64; 2]> {
    cx.spend(3_000_000)?;
    Ok(range(n))
}
pub fn constants(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = whole(&a[0]).filter(|n| (2..=50).contains(n)) else { return cx.refuse(No::Input, "The number of values in a group is from 2 to 50") };
    let ([d2, d3], c4) = (width(cx, n)?, c4(n));
    let (r, sd) = (3.0 * d3 / d2, 3.0 * (1.0 - c4 * c4).sqrt() / c4);
    let root = (n as f64).sqrt();
    let round = |x: f64| real((x * 1e7).round() / 1e7);
    cx.supposes("normal", vec![])?;
    cx.note("Worked out by integration and not read from a table. Printed tables have rounded figures, so limits by hand can differ in the last digits");
    cx.rests_on(Basis::Machine);
    let rows = vec![("d2", d2), ("d3", d3), ("c4", c4), ("A2", 3.0 / (d2 * root)), ("A3", 3.0 / (c4 * root)), ("D3", (1.0 - r).max(0.0)), ("D4", 1.0 + r), ("B3", (1.0 - sd).max(0.0)), ("B4", 1.0 + sd)];
    let says = format!("For groups of {n}: d2 = {}, A2 = {}, D3 = {}, D4 = {}. So the limits of the means are the mean of all plus and minus {} times the mean range", figure(d2), figure(3.0 / (d2 * root)), figure((1.0 - r).max(0.0)), figure(1.0 + r), figure(3.0 / (d2 * root)));
    Ok(Out::Done(findings("ChartConstants", a, [rule("Says", s(says))].into_iter().chain(rows.into_iter().map(|(k, v)| rule(k, round(v)))).collect())))
}

/// The limits from a mean and a mean range or standard deviation alone, as they stand on many a sheet.
pub fn from_means(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(m), Some(r)) = (num(&a[0]), num(&a[1]).filter(|r| *r > 0.0)) else { return cx.refuse(No::Input, "This takes the mean of all groups and the mean range in a group, which is above 0") };
    let Some(n) = whole(&a[2]).filter(|n| (2..=50).contains(n)) else { return cx.refuse(No::Input, "The number of values in a group is from 2 to 50") };
    let by_sd = a[3].as_str() == Some("deviation");
    let [d, scatter] = if by_sd { [c4(n), (1.0 - c4(n).powi(2)).sqrt()] } else { width(cx, n)? };
    let (step, edge, word) = (3.0 * r / d / (n as f64).sqrt(), 3.0 * scatter / d * r, if by_sd { "standard deviation" } else { "range" });
    cx.supposes("normal", vec![])?;
    cx.note(say!("The mean {word} divided by {d} gives sigma, and the limits of the means are three times sigma over the root of {n} away", word, d = figure(d), n));
    cx.note("They hold for the means of groups, not for single values, and only if the process was stable while the figures were taken");
    cx.rests_on(Basis::Machine);
    let says = format!("The means of groups of {n} should lie between {} and {}", figure(m - step), figure(m + step));
    Ok(Out::Done(findings("MeansLimits", a, vec![rule("Says", s(says)), rule("middle", real(m)), rule("lower limit", real(m - step)), rule("upper limit", real(m + step)), rule(&format!("limits of the {word}"), Expr::list(vec![real((r - edge).max(0.0)), real(r + edge)])), rule("sigma inside the groups", real(r / d))])))
}
/// The limits of counts from their mean.
pub fn count_limits(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = num(&a[0]).filter(|m| *m > 0.0) else { return cx.refuse(No::Input, "The mean number of faults is above 0") };
    let (low, high) = ((m - 3.0 * m.sqrt()).max(0.0), m + 3.0 * m.sqrt());
    if m < 5.0 { cx.note("With fewer than 5 faults on average these limits are rough") }
    if low == 0.0 { cx.note("There is no lower limit: with a mean of 9 or less even no fault at all is nothing unusual by this rule") }
    cx.note("For rare things that come independently, each count from an equally large piece (a Poisson distribution)");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(findings("CountLimits", a, vec![rule("Says", s(if low > 0.0 { format!("Counts between {} and {} are usual", figure(low), figure(high)) } else { format!("Counts up to {} are usual", figure(high)) })), rule("middle", real(m)), rule("lower limit", real(low)), rule("upper limit", real(high))])))
}
/// The limits of shares from the mean share and the size of a sample.
pub fn share_limits(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(p), Some(n)) = (num(&a[0]), whole(&a[1]).filter(|n| *n > 0)) else { return cx.refuse(No::Input, "This takes the mean share of bad pieces and the size of a sample") };
    let step = 3.0 * (p * (1.0 - p) / n as f64).sqrt();
    if (n as f64) * p.min(1.0 - p) < 5.0 { cx.note("With fewer than 5 bad ones expected in a sample these limits are rough") }
    cx.rests_on(Basis::Machine);
    let (low, high) = ((p - step).max(0.0), (p + step).min(1.0));
    Ok(Out::Done(findings("ShareLimits", a, vec![rule("Says", s(format!("In samples of {n} a share of bad pieces from {} to {} is usual", percent(low), percent(high)))), rule("middle", real(p)), rule("lower limit", real(low)), rule("upper limit", real(high))])))
}

/// One chart: points, the middle, limits that may differ from point to point.
struct Chart {
    title: String,
    v: Vec<f64>,
    middle: f64,
    low: Vec<f64>,
    high: Vec<f64>,
    /// Which points stand out, and by what rule.
    out: Vec<(usize, &'static str)>,
    more: Vec<Expr>,
    /// A second line, for a sum to the other side.
    second: Vec<f64>,
    counts: bool,
}
impl Chart {
    fn new(title: &str, v: Vec<f64>, middle: f64, low: Vec<f64>, high: Vec<f64>) -> Chart {
        let out = v.iter().enumerate().filter(|(k, x)| **x > high[*k] || **x < low[*k]).map(|(k, _)| (k, "outside the limits")).collect();
        Chart { title: title.into(), v, middle, low, high, out, more: vec![], second: vec![], counts: false }
    }
    /// The rules of Western Electric, for a chart whose limits are the same everywhere.
    fn zones(&mut self, sd: f64) {
        let z: Vec<f64> = self.v.iter().map(|x| (x - self.middle) / sd).collect();
        let mut add = |k: usize, t: &'static str| if !self.out.iter().any(|o| o.0 == k) { self.out.push((k, t)) };
        for k in 0..z.len() {
            for side in [1.0, -1.0] {
                let many = |last: usize, far: f64| z[k] * side > far && z[(k + 1).saturating_sub(last)..=k].iter().filter(|z| **z * side > far).count() >= if last == 8 { 8 } else { last - 1 };
                if many(3, 2.0) { add(k, "2 of 3 beyond two sigma") }
                if many(5, 1.0) { add(k, "4 of 5 beyond one sigma") }
                if many(8, 0.0) { add(k, "8 in a row on one side") }
                if k >= 5 && z[k - 5..=k].windows(2).all(|w| (w[1] - w[0]) * side > 0.0) { add(k, "6 in a row in one direction") }
            }
            if k >= 13 && z[k - 13..=k].windows(3).all(|w| (w[1] - w[0]) * (w[2] - w[1]) < 0.0) { add(k, "14 in a row up and down") }
        }
        self.out.sort_by_key(|o| o.0);
    }
}
fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}
/// The mean difference between neighbours, and the spread in the short run that follows from it.
pub fn short(cx: &mut Cx, v: &[f64]) -> R<(f64, f64)> {
    let r = mean(&v.windows(2).map(|w| (w[1] - w[0]).abs()).collect::<Vec<_>>());
    Ok((r, r / width(cx, 2)?[0]))
}
/// How often a chart gives an alarm although nothing changed: once in 370 points for single values and means of a bell curve,
/// and at other rates for ranges, counts and shares, which follow no bell curve.
const BELL: f64 = 0.0026997960632601866;
/// The chance that the range or the standard deviation of n values of a bell curve lies outside its limits, counted in sigma.
fn beyond(by_sd: bool, n: usize, low: f64, high: f64) -> f64 {
    if by_sd { let c = |x: f64| tails::chi((n as f64 - 1.0) * x * x, n as f64 - 1.0); return c(high) + 1.0 - c(low) }
    let h = 0.02;
    let below = |u: f64| (-450..=450).map(|k| k as f64 * h).map(|x| (-x * x / 2.0).exp() * (tails::normal(x) - tails::normal(x + u)).powi(n as i32 - 1)).sum::<f64>() * h * n as f64 / (2.0 * std::f64::consts::PI).sqrt();
    1.0 - below(high) + if low > 0.0 { below(low) } else { 0.0 }
}
/// The same for counts, from the chances of 0, 1, 2, ... of them.
fn outside(p: impl Iterator<Item = f64>, low: f64, high: f64) -> f64 {
    (1.0 - p.enumerate().filter(|(k, _)| (low..=high).contains(&(*k as f64))).map(|x| x.1).sum::<f64>()).max(0.0)
}
fn rules(cx: &mut Cx, c: &mut Chart, e: &Expr, sd: f64, alarm: f64) {
    let often = if alarm < 1e-6 { "hardly ever".to_string() } else { format!("about once in {} points", (1.0 / alarm).round()) };
    if e.as_str() == Some("western electric") {
        c.zones(sd);
        cx.note("Rules of Western Electric: a point beyond three sigma; 2 of 3 points beyond two sigma on one side; 4 of 5 beyond one sigma on one side; 8 in a row on one side of the middle; 6 in a row up or down; 14 in a row up and down in turns");
        // Counted in a simulation of 30,000 runs: 92 for the first four rules, as the handbook says, and 71 with the two for trends
        if alarm == BELL { cx.note("With all these rules a process without any change gives a false alarm about once in 71 points instead of once in 370") } else { cx.note(say!("With the limits alone a process without any change gives a false alarm {often}, and with all these rules much more often: they are made for values that follow a bell curve", often)) }
    } else { cx.note(say!("The rule: a point outside the limits is a signal. A process without any change gives such a false alarm {often}. With the rules \"western electric\" runs of points are looked at as well", often)) }
}
fn grouped(cx: &mut Cx, e: &Expr) -> R<Vec<Vec<f64>>> {
    let mut g = vec![];
    for k in 0..e.len() { let x = e.at(k).unwrap_or_else(|| Expr::list(vec![])); g.push(floats(cx, &x)?) }
    let n = g.first().map_or(0, Vec::len);
    if g.len() < 2 || g.iter().any(|x| x.len() != n) || !(2..=50).contains(&n) { return cx.refuse(No::Input, "This takes groups that are equally large, with 2 to 50 values in each") }
    Ok(g)
}
fn chart(cx: &mut Cx, name: &str, a: &[Expr]) -> R<Chart> {
    let same = |x: f64, n: usize| vec![x; n];
    match name {
        "IndividualsChart" => {
            let v = floats(cx, &a[0])?;
            if v.len() < 3 { return cx.refuse(No::Input, "A chart needs at least 3 values, and says something from about 20 on") }
            let ((r, sd), m, n) = (short(cx, &v)?, mean(&v), v.len());
            if sd == 0.0 { return cx.refuse(No::Undefined, "All values are equal, so there are no limits to work out") }
            let mut c = Chart::new("single values", v, m, same(m - 3.0 * sd, n), same(m + 3.0 * sd, n));
            rules(cx, &mut c, &a[1], sd, BELL);
            let top = r * (1.0 + 3.0 * width(cx, 2)?[1] / width(cx, 2)?[0]);
            let jumps: Vec<String> = c.v.windows(2).enumerate().filter(|(_, w)| (w[1] - w[0]).abs() > top).map(|(k, _)| format!("{} to {}", k + 1, k + 2)).collect();
            c.more = vec![rule("mean step between neighbours", real(r)), rule("largest step still usual", real(top))];
            if !jumps.is_empty() { c.more.push(rule("unusual steps", s(jumps.join(", ")))) }
            c.more.push(rule("sigma in the short run", real(sd)));
            cx.supposes("normal", vec![])?;
            Ok(c)
        }
        "MeansChart" | "RangesChart" => {
            let g = grouped(cx, &a[0])?;
            let (n, k) = (g[0].len(), g.len());
            let by_sd = a.get(2).and_then(Expr::as_str) == Some("deviation");
            let means: Vec<f64> = g.iter().map(|g| mean(g)).collect();
            let spread: Vec<f64> = g.iter().zip(&means).map(|(g, m)| if by_sd { (g.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n as f64 - 1.0)).sqrt() } else { g.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b)) - g.iter().fold(f64::INFINITY, |a, b| a.min(*b)) }).collect();
            let (all, usual) = (mean(&means), mean(&spread));
            if usual == 0.0 { return cx.refuse(No::Undefined, "The values in each group are all equal, so there are no limits to work out") }
            let (per, scatter) = if by_sd { (c4(n), (1.0 - c4(n).powi(2)).sqrt()) } else { let [a, b] = width(cx, n)?; (a, b) };
            let sd = usual / per;
            let edge = 3.0 * scatter / per * usual;
            let (low, high) = ((usual - edge).max(0.0), usual + edge);
            let wide: Vec<String> = spread.iter().enumerate().filter(|(_, r)| **r > high || **r < low).map(|(k, _)| (k + 1).to_string()).collect();
            let word = if by_sd { "standard deviation" } else { "range" };
            if name == "RangesChart" { let mut c = Chart::new(if by_sd { "standard deviations of the groups" } else { "ranges of the groups" }, spread, usual, same(low, k), same(high, k)); cx.spend(200_000)?; rules(cx, &mut c, &a[1], edge / 3.0, beyond(by_sd, n, low / sd, high / sd)); return Ok(c) }
            let step = sd / (n as f64).sqrt();
            let mut c = Chart::new("means of the groups", means, all, same(all - 3.0 * step, k), same(all + 3.0 * step, k));
            rules(cx, &mut c, &a[1], step, BELL);
            c.more = vec![rule(&format!("mean {word} in a group"), real(usual)), rule(&format!("limits of the {word}"), Expr::list(vec![real(low), real(high)])), rule("sigma inside the groups", real(sd))];
            if !wide.is_empty() { c.more.push(rule(&format!("groups with an unusual {word}"), s(wide.join(", ")))); cx.note("The spread inside the groups is not stable. Look at that first: the limits of the means rest on it") }
            cx.supposes("normal", vec![])?;
            Ok(c)
        }
        "CountChart" => {
            let v = floats(cx, &a[0])?;
            if v.iter().any(|x| *x < 0.0 || x.fract() != 0.0) { return cx.refuse(No::Input, "These are counts of faults, so they are whole numbers from 0 on") }
            let (m, n) = (mean(&v), v.len());
            if m == 0.0 { return cx.refuse(No::Undefined, "There was no fault at all, so there are no limits to work out") }
            let mut c = Chart::new("counts", v, m, same((m - 3.0 * m.sqrt()).max(0.0), n), same(m + 3.0 * m.sqrt(), n));
            c.counts = true;
            let chance = outside((0..(m + 40.0 * m.sqrt() + 40.0).min(1e6) as usize).map(|k| (k as f64 * m.ln() - m - tails::ln_gamma(k as f64 + 1.0)).exp()), c.low[0], c.high[0]);
            rules(cx, &mut c, &a[1], m.sqrt(), chance);
            cx.note("The limits are those of counts of rare things that come independently, each from an equally large piece (a Poisson distribution)");
            if m < 5.0 { cx.note("With fewer than 5 faults on average these limits are rough, and there is no lower one") }
            Ok(c)
        }
        "ShareChart" => {
            let bad = floats(cx, &a[0])?;
            let size: Vec<f64> = if a[1].is_list() { floats(cx, &a[1])? } else { vec![num(&a[1]).unwrap_or(0.0); bad.len()] };
            if size.len() != bad.len() || size.iter().zip(&bad).any(|(n, b)| *n < 1.0 || n.fract() != 0.0 || *b < 0.0 || b.fract() != 0.0 || b > n) { return cx.refuse(No::Input, "Give how many were bad in each sample and how large the samples were, one size for all or one for each. Both are whole numbers") }
            let p = bad.iter().sum::<f64>() / size.iter().sum::<f64>();
            if p == 0.0 || p == 1.0 { return cx.refuse(No::Undefined, "None or all of them were bad, so there are no limits to work out") }
            let sd: Vec<f64> = size.iter().map(|n| (p * (1.0 - p) / n).sqrt()).collect();
            let v = bad.iter().zip(&size).map(|(b, n)| b / n).collect();
            let mut c = Chart::new("shares", v, p, sd.iter().map(|d| (p - 3.0 * d).max(0.0)).collect(), sd.iter().map(|d| (p + 3.0 * d).min(1.0)).collect());
            c.counts = true;
            if size.iter().all(|n| *n == size[0]) {
                let n = size[0];
                // The limits of shares as limits of counts, with a little room for the rounding of p n
                let chance = if n <= 1e5 { outside(tails::binomial(n as u64, p).into_iter(), c.low[0] * n - 1e-9, c.high[0] * n + 1e-9) } else { BELL };
                rules(cx, &mut c, &a[2], sd[0], chance)
            } else { cx.note("The samples are not equally large, so every point has limits of its own, and only points outside them count as signals") }
            if size.iter().any(|n| n * p < 5.0) { cx.note("With fewer than 5 bad ones expected in a sample these limits are rough") }
            Ok(c)
        }
        "EWMAChart" => {
            let v = floats(cx, &a[0])?;
            let (n, w) = (v.len(), num(&a[3]).unwrap_or(0.3));
            if !(w > 0.0 && w <= 1.0) { return cx.refuse(No::Input, "The weight of the newest value is above 0 and at most 1") }
            let target = num(&a[1]).unwrap_or_else(|| mean(&v));
            let sd = match num(&a[2]) { Some(d) if d > 0.0 => d, Some(_) => return cx.refuse(No::Input, "The spread is above 0"), None => short(cx, &v)?.1 };
            if sd == 0.0 { return cx.refuse(No::Undefined, "All values are equal, so there are no limits to work out") }
            let mut at = target;
            let e: Vec<f64> = v.iter().map(|x| { at = w * x + (1.0 - w) * at; at }).collect();
            let edge = 3.0 * sd * (w / (2.0 - w)).sqrt();
            let mut c = Chart::new("weighted means", e, target, same(target - edge, n), same(target + edge, n));
            c.more = vec![rule("weight of the newest value", real(w)), rule("sigma of the single values", real(sd))];
            cx.note("Each point remembers the ones before, so a small shift that lasts is seen earlier than on a chart of single values, and a single wild value later");
            cx.note("These are the limits for a chart that has run for a while. The first few points scatter less, so a true shift at the very start can lie inside of them");
            Ok(c)
        }
        _ => {
            let v = floats(cx, &a[0])?;
            let n = v.len();
            let target = num(&a[1]).unwrap_or_else(|| mean(&v));
            let sd = match num(&a[2]) { Some(d) if d > 0.0 => d, Some(_) => return cx.refuse(No::Input, "The spread is above 0"), None => short(cx, &v)?.1 };
            let (Some(k), Some(h)) = (num(&a[3]).filter(|k| *k >= 0.0), num(&a[4]).filter(|h| *h > 0.0)) else { return cx.refuse(No::Input, "Both the slack and the border are numbers above 0, counted in sigma. Usual are 1/2 and 4 to 5") };
            if sd == 0.0 { return cx.refuse(No::Undefined, "All values are equal, so there are no limits to work out") }
            let (mut up, mut down) = (0.0f64, 0.0f64);
            let (hi, lo): (Vec<f64>, Vec<f64>) = v.iter().map(|x| { up = (up + x - target - k * sd).max(0.0); down = (down + target - k * sd - x).max(0.0); (up, down) }).unzip();
            let mut c = Chart::new("sums of what is too much and too little", hi, 0.0, same(f64::NEG_INFINITY, n), same(h * sd, n));
            c.out.extend(lo.iter().enumerate().filter(|x| *x.1 > h * sd).map(|x| (x.0, "too low for long")));
            c.out.sort_by_key(|o| o.0);
            c.second = lo;
            c.more = vec![rule("Up", Expr::list(c.v.iter().map(|x| real(*x)).collect())), rule("Down", Expr::list(c.second.iter().map(|x| real(*x)).collect())), rule("Names", Expr::list(vec![rule("Up", s("sum above the target")), rule("Down", s("sum below the target"))]))];
            cx.note(say!("Only what lies more than {k} sigma beside the target is summed up, and a sum over {h} sigma is a signal. Small shifts that last are found early in this way", k = figure(k), h = figure(h)));
            Ok(c)
        }
    }
}
fn shown(cx: &mut Cx, name: &str, a: &[Expr]) -> R {
    let c = chart(cx, name, a)?;
    let n = c.v.len();
    let says = match &c.out[..] {
        // Limits that differ from point to point and sums to both sides are no single range
        [] if name != "CusumChart" && c.high.iter().all(|x| *x == c.high[0]) => format!("No point stands out: all {n} lie {} {}, and nothing speaks against a stable process", if c.low[0].is_finite() { format!("between {} and", figure(c.low[0])) } else { "below".into() }, figure(c.high[0])),
        [] => "No point stands out: nothing speaks against a stable process".to_string(),
        l => { let t: Vec<String> = l.iter().take(8).map(|o| format!("{} ({})", o.0 + 1, o.1)).collect(); format!("Not stable: point {}{}", t.join(", "), if l.len() > 8 { format!(" and {} more", l.len() - 8) } else { String::new() }) }
    };
    if n < 20 { cx.note(say!("Only {n} points: limits from fewer than about 20 are rough", n)) }
    cx.note("Stable is not the same as good enough: whether the parts are within what was asked for is a question of its own, see ProcessCapability");
    cx.rests_on(Basis::Machine);
    let one = |v: &[f64]| if v.iter().all(|x| *x == v[0]) { real(v[0]) } else { Expr::list(v.iter().map(|x| real(*x)).collect()) };
    let mut rows = vec![rule("Says", s(says)), rule("middle", real(c.middle)), rule("upper limit", one(&c.high))];
    if c.low[0].is_finite() { rows.push(rule("lower limit", one(&c.low))) }
    rows.push(rule("points that stand out", Expr::ints(c.out.iter().map(|o| o.0 as i64 + 1).collect())));
    rows.extend(c.more);
    Ok(Out::Done(findings(name, a, rows)))
}
macro_rules! charts { ($($f:ident $name:literal),*) => { $(pub fn $f(cx: &mut Cx, a: &[Expr]) -> R { shown(cx, $name, a) })* } }
charts! { individuals "IndividualsChart", means "MeansChart", ranges "RangesChart", counts "CountChart", shares "ShareChart", ewma "EWMAChart", cusum "CusumChart" }
pub const NAMES: [&str; 7] = ["IndividualsChart", "MeansChart", "RangesChart", "CountChart", "ShareChart", "EWMAChart", "CusumChart"];

pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let call = a[0].args().first().and_then(|h| h.args_of("Hold")).and_then(|h| h.first()).cloned();
    let Some((name, call)) = call.as_ref().and_then(|c| Some((c.head_name()?, c))).filter(|c| NAMES.contains(&c.0)) else { return cx.refuse(No::Input, "This draws the result of a control chart, such as IndividualsChart[{5, 7, 6, 9, 5}]") };
    let c = chart(cx, name, call.args())?;
    let n = c.v.len();
    let all = || c.v.iter().chain(&c.low).chain(&c.high).chain(&c.second).copied().filter(|x| x.is_finite());
    let (lo, hi) = (all().fold(f64::INFINITY, f64::min), all().fold(f64::NEG_INFINITY, f64::max));
    let h = (hi - lo).max(1e-300);
    let (x0, x1) = (0.5, n as f64 + 0.5);
    let w = x1 - x0;
    let mut p = Picture::new([x0 - 0.15 * w, x1 + 0.02 * w], [lo - 0.16 * h, hi + 0.1 * h]).option("stretch", Expr::bool(true));
    let steps = |v: &[f64]| v.iter().enumerate().flat_map(|(k, y)| [[k as f64 + 0.5, *y], [k as f64 + 1.5, *y]]).collect::<Vec<_>>();
    p = p.line([[x0, c.middle], [x1, c.middle]], "dim", 1.0).text([x0 - 0.01 * w, c.middle - 0.02 * h], figure(c.middle), "dim", -1);
    for v in [&c.low, &c.high] { if v[0].is_finite() { p = p.line(steps(v), "series2", 1.5).text([x0 - 0.01 * w, v[0] - 0.02 * h], figure(v[0]), "series2", -1) } }
    p = p.line(c.v.iter().enumerate().map(|(k, y)| [k as f64 + 1.0, *y]), "series1", 1.5);
    if !c.second.is_empty() { p = p.line(c.second.iter().enumerate().map(|(k, y)| [k as f64 + 1.0, *y]), "series3", 1.5) }
    if n <= 200 { for (k, y) in c.v.iter().enumerate() { p = p.disc([k as f64 + 1.0, *y], 0.006 * w, "series1") } }
    for o in &c.out { let y = if c.v[o.0] > c.high[o.0] || c.second.is_empty() { c.v[o.0] } else { c.second[o.0] }; p = p.circle([o.0 as f64 + 1.0, y], 0.014 * w, "series2", 2.0) }
    let every = n.div_ceil(10);
    for k in (0..n).step_by(every) { p = p.text([k as f64 + 1.0, lo - 0.1 * h], (k + 1).to_string(), "dim", 0) }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(p.say(say!("Control chart of {what}: {n} points, the middle, and the limits in the second colour. {out}", what = c.title.clone(), n, out = match c.out.len() { 0 => "No point stands out".to_string(), 1 => "The point that stands out has a ring".into(), k => format!("The {k} points that stand out have a ring") })).done()))
}
pub fn is_chart(e: &Expr) -> bool {
    e.args_of("Findings").and_then(|a| a.first()?.args_of("Hold")?.first()?.head_name().map(|h| NAMES.contains(&h))).unwrap_or(false)
}
