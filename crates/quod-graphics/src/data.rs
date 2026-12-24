//! Charts of data: points, lines, bars, histograms and box plots.
use crate::scene::*;
use crate::ticks::{number, step};

/// Names, range overrides and labels shared by the charts.
#[derive(Clone, Debug, Default)]
pub struct Chart {
    pub names: Vec<String>,
    pub labels: Vec<String>,
    pub x: Option<(f64, f64)>,
    pub y: Option<(f64, f64)>,
    pub log: (bool, bool),
    pub horizontal: bool,
}
fn finish(x: AxisSpec, y: AxisSpec, items: Vec<Item>, sets: usize, c: &Chart, reason: &str, notes: Vec<String>) -> Scene {
    let legend = if sets > 1 { (0..sets.min(8)).map(|i| (i, c.names.get(i).cloned().unwrap_or_else(|| format!("Set {}", i + 1)))).collect() } else { vec![] };
    Scene {
        title: String::new(),
        view: View::Flat(Scene2 { x, y, equal: false, axes: true, items, features: vec![], legend, live: false }),
        status: Status { grade: Grade::Exact, reason: reason.into() }, notes, controls: vec![], source: String::new(),
    }
}
pub(crate) fn span(v: impl Iterator<Item = f64>, log: bool, zero: bool) -> Result<(f64, f64), String> {
    let v: Vec<f64> = v.filter(|x| x.is_finite() && (!log || *x > 0.0)).map(|x| if log { x.log10() } else { x }).collect();
    if v.is_empty() { return Err(if log { "None of the values are positive, so a logarithmic axis can't show them" } else { "There is no finite number to draw" }.into()) }
    let (mut a, mut b) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
    if zero && !log { a = a.min(0.0); b = b.max(0.0) }
    if b - a < 1e-12 * (1.0 + b.abs()) { a -= 1.0; b += 1.0 }
    let p = 0.05 * (b - a);
    let (lo, hi) = (if zero && a == 0.0 { 0.0 } else { a - p }, if zero && b == 0.0 { 0.0 } else { b + p });
    Ok(if log { (10f64.powf(lo), 10f64.powf(hi)) } else { (lo, hi) })
}
pub(crate) fn limits(n: usize) -> Result<(), String> {
    if n > 200_000 { Err("That is too much data for one picture; at most 200,000 values can be drawn".into()) } else { Ok(()) }
}

/// ListPlot, or ListLinePlot when `joined`.
/// `fill` shades down to a height; infinities stand for the edges of the picture.
pub fn points(sets: Vec<Vec<P2>>, joined: bool, fill: Option<f64>, c: &Chart) -> Result<Scene, String> {
    limits(sets.iter().map(|s| s.len()).sum())?;
    if sets.len() > 8 { return Err("At most eight data sets can be told apart in one plot".into()) }
    let all = || sets.iter().flatten();
    let x = c.x.map_or_else(|| span(all().map(|p| p[0]), c.log.0, false), Ok)?;
    let near0 = { let (a, b) = all().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[1]), b.max(p[1]))); (a >= 0.0 && a < 0.4 * b) || (b <= 0.0 && b > 0.4 * a) };
    let y = c.y.map_or_else(|| span(all().map(|p| p[1]), c.log.1, near0 || fill == Some(0.0)), Ok)?;
    let fill = fill.map(|b| if b == f64::INFINITY { y.1 } else if b == f64::NEG_INFINITY || c.log.1 && b <= 0.0 { y.0 } else { b });
    let mut notes = vec![];
    let bad = all().filter(|p| !p[0].is_finite() || !p[1].is_finite() || (c.log.0 && p[0] <= 0.0) || (c.log.1 && p[1] <= 0.0)).count();
    if bad > 0 { notes.push(format!("{bad} value{} could not be placed on this axis and {} left out.", if bad == 1 { "" } else { "s" }, if bad == 1 { "is" } else { "are" })) }
    let mut items = vec![];
    let n = sets.len();
    for (i, s) in sets.into_iter().enumerate() {
        let ok = |p: &P2| p[0].is_finite() && p[1].is_finite() && (!c.log.0 || p[0] > 0.0) && (!c.log.1 || p[1] > 0.0);
        if joined {
            // a missing value breaks the line
            let paths: Vec<Vec<P2>> = s.split(|p| !ok(p)).filter(|p| p.len() > 1).map(|p| p.to_vec()).collect();
            if let Some(b) = fill { items.push(Item::Area { style: Style::series(i).alpha(0.1), loops: paths.iter().map(|p| { let mut p = p.clone(); let (l, r) = (p[p.len() - 1][0], p[0][0]); p.push([l, b]); p.push([r, b]); p }).collect() }) }
            items.push(Item::Lines { style: Style::series(i), paths });
        }
        let pts: Vec<P2> = s.into_iter().filter(ok).collect();
        if let (false, Some(b)) = (joined, fill) { items.push(Item::Lines { style: Style { width: 1.0, ..Style::series(i) }, paths: pts.iter().map(|p| vec![[p[0], b], *p]).collect() }) }
        if !joined || pts.len() <= 40 { let size = if pts.len() > 500 { 2.0 } else { 4.0 }; items.push(Item::Dots { style: Style::series(i), pts, open: false, size, labels: vec![], rows: vec![] }) }
    }
    Ok(finish(AxisSpec { log: c.log.0, ..AxisSpec::new(x.0, x.1) }, AxisSpec { log: c.log.1, ..AxisSpec::new(y.0, y.1) }, items, n, c, "Every value is drawn where the data puts it", notes))
}
/// A word when the labels and the data don't pair up.
fn labelled(c: &Chart, n: usize) -> Vec<String> {
    let k = c.labels.len();
    if k == 0 || k == n { vec![] } else { vec![format!("There {} for {n} group{} of data, so check that they line up.", if k == 1 { "is 1 label".to_string() } else { format!("are {k} labels") }, if n == 1 { "" } else { "s" })] }
}
/// BarChart: groups of values, one series per position within a group.
pub fn bars(groups: Vec<Vec<f64>>, c: &Chart) -> Result<Scene, String> {
    let n = groups.len();
    if n == 0 || n > 500 { return Err("A bar chart needs between 1 and 500 bars".into()) }
    if groups.iter().flatten().any(|v| !v.is_finite()) { return Err("Every bar needs a finite real height".into()) }
    let m = groups.iter().map(|g| g.len()).max().unwrap();
    if m > 8 { return Err("At most eight bars per group can be told apart".into()) }
    let y = c.y.map_or_else(|| span(groups.iter().flatten().copied(), false, true), Ok)?;
    if c.y.is_some_and(|r| r.0 > 0.0 || r.1 < 0.0) { return Err("Bars are read from zero, so the range must include 0".into()) }
    let mut bars = vec![];
    let w = 0.72 / m as f64;
    for (i, g) in groups.iter().enumerate() {
        for (k, v) in g.iter().enumerate() {
            let a = i as f64 + 1.0 - 0.36 + w * k as f64;
            let name = c.labels.get(i).cloned().unwrap_or_else(|| (i + 1).to_string());
            bars.push(([a, a + w, 0.0, *v], k, format!("{name}{}: {}", c.names.get(k).filter(|_| m > 1).map_or(String::new(), |s| format!(", {s}")), number(*v, 6))));
        }
    }
    let mut x = AxisSpec::new(0.4, n as f64 + 0.6);
    let every = (n as f64 / 24.0).ceil() as usize;
    x.names = (0..n).filter(|i| i % every == 0).map(|i| (i as f64 + 1.0, c.labels.get(i).cloned().unwrap_or_else(|| (i + 1).to_string()))).collect();
    let v = AxisSpec::new(y.0, y.1);
    let items = vec![Item::Bars { bars, horizontal: c.horizontal, rows: vec![] }];
    let (x, y) = if c.horizontal { (v, x) } else { (x, v) };
    Ok(finish(x, y, items, m, c, "Every bar has the length of its value", labelled(c, n)))
}
/// How a histogram's bins are chosen.
#[derive(Clone, Copy, Debug)]
pub enum Bins {
    Auto,
    Count(usize),
    Width(f64),
}
/// Histogram with round bin edges near the Freedman-Diaconis width 2 IQR / n^(1/3).
pub fn histogram(mut v: Vec<f64>, bins: Bins, c: &Chart) -> Result<Scene, String> {
    limits(v.len())?;
    let total = v.len();
    v.retain(|x| x.is_finite());
    if v.is_empty() { return Err("There is no data to draw".into()) }
    v.sort_by(f64::total_cmp);
    let (lo, hi, n) = (v[0], v[v.len() - 1], v.len());
    let w = hi - lo;
    let mut d = match bins {
        Bins::Width(d) if d > 0.0 && w / d < 5000.0 => d,
        Bins::Width(_) => return Err("The bin width must be positive and not so small that there are thousands of bins".into()),
        Bins::Count(k) if (1..=1000).contains(&k) => if w > 0.0 { step(w, k as f64) } else { 1.0 },
        Bins::Count(_) => return Err("Use between 1 and 1000 bins".into()),
        Bins::Auto => {
            let iqr = quantile(&v, 0.75) - quantile(&v, 0.25);
            let fd = 2.0 * iqr / (n as f64).cbrt();
            // skewed or tiny data can make the rule too coarse, so never below Sturges' count
            let k = if fd > 0.0 { (w / fd).clamp(1.0, 80.0) } else { 1.0 }.max((n as f64).log2().ceil() + 1.0);
            if w > 0.0 { step(w, k) } else { 1.0 }
        }
    };
    if !(d > 0.0) { d = 1.0 }
    // whole numbers get bins that each cover equally many whole numbers
    if matches!(bins, Bins::Auto) && v.iter().all(|x| x.fract() == 0.0) { d = if d < 2.0 { 1.0 } else if d == 2.5 { 2.0 } else { d } }
    // 0.3 / 0.1 falls a hair below 3: a value within rounding of an edge is on it
    let bin = |x: f64| { let q = x / d; let r = q.round(); if (q - r).abs() <= 1e-9_f64.min(4.0 * f64::EPSILON * (1.0 + q.abs())) { r } else { q.floor() } };
    let first = bin(lo);
    if !((lo / d).abs() < 1e15 && (hi / d).abs() < 1e15) { return Err("These bins are too narrow for numbers this large".into()) }
    let k = (bin(hi) - first) as usize + 1;
    let mut count = vec![0usize; k];
    for x in &v { count[((bin(*x) - first) as usize).min(k - 1)] += 1 }
    let bars = count.iter().enumerate().map(|(i, &m)| { let a = (first + i as f64) * d; ([a, a + d, 0.0, m as f64], 0, format!("{} to {}: {m}", number(a, 6), number(a + d, 6))) }).collect();
    let top = *count.iter().max().unwrap() as f64;
    let mut notes = vec![format!("{n} value{} in bins of width {}. Each bin includes its left edge.", if n == 1 { "" } else { "s" }, number(d, 4))];
    if total > n { notes.push(format!("{} values that are not finite numbers are left out.", total - n)) }
    let y = c.y.unwrap_or((0.0, top * 1.06));
    Ok(finish(AxisSpec::new((first - 0.4) * d, (first + k as f64 + 0.4) * d), AxisSpec { label: "count".into(), ..AxisSpec::new(y.0, y.1) }, vec![Item::Bars { bars, horizontal: false, rows: vec![] }], 1, c, "Every value is counted in exactly one bin", notes))
}
/// Quantile by linear interpolation between order statistics (Hyndman and Fan 1996, type 7).
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    let h = (sorted.len() - 1) as f64 * q;
    let i = h.floor() as usize;
    let f = h - i as f64;
    if f == 0.0 { sorted[i] } else { sorted[i] + (sorted[i + 1] - sorted[i]) * f }
}
/// Box plots after Tukey: whiskers reach the last value within 1.5 box heights.
pub fn boxes(sets: Vec<Vec<f64>>, c: &Chart) -> Result<Scene, String> {
    limits(sets.iter().map(|s| s.len()).sum())?;
    if sets.is_empty() || sets.len() > 100 { return Err("Give between 1 and 100 data sets".into()) }
    let y = c.y.map_or_else(|| span(sets.iter().flatten().copied(), false, false), Ok)?;
    let n = sets.len();
    let (mut fill, mut lines, mut mid, mut out, mut names, mut tips) = (vec![], vec![], vec![], vec![], vec![], labelled(c, n));
    for (i, mut s) in sets.into_iter().enumerate() {
        s.retain(|x| x.is_finite());
        let at = i as f64 + 1.0;
        let name = c.labels.get(i).cloned().unwrap_or_else(|| at.to_string());
        names.push((at, name.clone()));
        if s.is_empty() { continue }
        s.sort_by(f64::total_cmp);
        let (a, m, b) = (quantile(&s, 0.25), quantile(&s, 0.5), quantile(&s, 0.75));
        let r = 1.5 * (b - a);
        let lo = s.iter().copied().find(|x| *x >= a - r).unwrap().min(a);
        let hi = s.iter().rev().copied().find(|x| *x <= b + r).unwrap().max(b);
        let (l, h) = (at - 0.22, at + 0.22);
        fill.push(vec![[l, a], [h, a], [h, b], [l, b]]);
        lines.extend([vec![[l, a], [h, a], [h, b], [l, b], [l, a]], vec![[at, a], [at, lo]], vec![[at, b], [at, hi]], vec![[at - 0.1, lo], [at + 0.1, lo]], vec![[at - 0.1, hi], [at + 0.1, hi]]]);
        mid.push(vec![[l, m], [h, m]]);
        out.extend(s.iter().filter(|x| **x < lo || **x > hi).map(|x| [at, *x]));
        tips.push(format!("{name}: median {}, middle half from {} to {}, whiskers {} to {}", number(m, 6), number(a, 6), number(b, 6), number(lo, 6), number(hi, 6)));
    }
    let st = Style::series(0);
    let mut items = vec![
        Item::Area { style: st.alpha(0.2), loops: fill },
        Item::Lines { style: Style { width: 1.5, ..st }, paths: lines },
        Item::Lines { style: Style { width: 3.0, ..st }, paths: mid },
    ];
    if !out.is_empty() { items.push(Item::Dots { style: st, pts: out, open: true, size: 3.0, labels: vec![], rows: vec![] }) }
    tips.push("The box holds the middle half of the data, the thick line is the median, and dots lie more than 1.5 box heights away.".into());
    let x = AxisSpec { names, ..AxisSpec::new(0.4, n as f64 + 0.6) };
    Ok(finish(x, AxisSpec::new(y.0, y.1), items, 1, c, "Computed directly from the data", tips))
}
