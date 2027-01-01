//! Charts of data: points, lines, bars, histograms and box plots.
use crate::scene::*;
use crate::color::Rgb;
use crate::options::Stack;
use crate::ticks::{number, step};

/// Names, range overrides and labels shared by the charts.
#[derive(Clone, Debug)]
pub struct Chart {
    pub names: Vec<String>,
    pub labels: Vec<String>,
    pub x: Option<(f64, f64)>,
    pub y: Option<(f64, f64)>,
    pub log: (bool, bool),
    pub horizontal: bool,
    /// A dot at every value of a line, or none; otherwise only where there is room for them.
    pub dots: Option<bool>,
    pub(crate) stack: Stack,
    /// The value stands at the end of each bar.
    pub tell: bool,
    /// So many styles are given; the bars of a single set then have one each.
    pub each: usize,
    /// The first number of each point is a day.
    pub date: bool,
    /// The axes reach these places too: the ends of what may be off.
    pub also: Vec<P2>,
}
impl Default for Chart {
    fn default() -> Chart {
        Chart { names: vec![], labels: vec![], x: None, y: None, log: (false, false), horizontal: false, dots: None, stack: Stack::Beside, tell: false, each: 0, date: false, also: vec![] }
    }
}
pub(crate) fn finish(x: AxisSpec, y: AxisSpec, items: Vec<Item>, sets: usize, c: &Chart, reason: &str, notes: Vec<String>) -> Scene {
    // The first of January 1970 is nothing special
    let dress = Dress { cross: [Some(0.0), if x.date { None } else { Some(0.0) }], ..Dress::default() };
    let legend = if sets > 1 { (0..sets.min(8)).map(|i| (i, c.names.get(i).cloned().unwrap_or_else(|| format!("Set {}", i + 1)))).collect() } else { vec![] };
    Scene {
        title: String::new(),
        view: View::Flat(Scene2 { x, y, equal: false, axes: true, items, features: vec![], legend, live: false, dress }),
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
    let x = c.x.map_or_else(|| span(all().chain(&c.also).map(|p| p[0]), c.log.0, false), Ok)?;
    let near0 = { let (a, b) = all().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[1]), b.max(p[1]))); (a >= 0.0 && a < 0.4 * b) || (b <= 0.0 && b > 0.4 * a) };
    let y = c.y.map_or_else(|| span(all().chain(&c.also).map(|p| p[1]), c.log.1, near0 || fill == Some(0.0)), Ok)?;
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
        if c.dots.unwrap_or(!joined || pts.len() <= 40) { let size = if pts.len() > 500 { 2.0 } else { 4.0 }; items.push(Item::Dots { style: Style::series(i), pts, open: false, size, labels: vec![], rows: vec![] }) }
    }
    Ok(finish(AxisSpec { log: c.log.0, date: c.date, ..AxisSpec::new(x.0, x.1) }, AxisSpec { log: c.log.1, ..AxisSpec::new(y.0, y.1) }, items, n, c, "Every value is drawn where the data puts it", notes))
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
    // One above the other: what a bar stands on, and where it ends
    let mut groups: Vec<Vec<(f64, f64, f64)>> = groups.into_iter().map(|g| g.into_iter().map(|v| (0.0, v, v)).collect()).collect();
    if c.stack != Stack::Beside {
        if groups.iter().flatten().any(|v| v.1 < 0.0) { return Err("Bars are put on top of each other only if none is negative".into()) }
        for g in &mut groups {
            let all: f64 = g.iter().map(|v| v.1).sum();
            let k = if c.stack == Stack::Share { if all > 0.0 { 100.0 / all } else { 0.0 } } else { 1.0 };
            let mut at = 0.0;
            for v in g { let h = v.1 * k; (v.0, v.1) = (at, at + h); at += h }
        }
    }
    let mut y = c.y.map_or_else(|| span(groups.iter().flatten().map(|v| v.1).chain(c.also.iter().map(|p| p[1])), false, true), Ok)?;
    // Room for the number at the end of the longest bar
    if c.tell && c.y.is_none() { let h = 0.06 * (y.1 - y.0); y = (if y.0 < 0.0 { y.0 - h } else { y.0 }, if y.1 > 0.0 { y.1 + h } else { y.1 }) }
    if c.y.is_some_and(|r| r.0 > 0.0 || r.1 < 0.0) { return Err("Bars are read from zero, so the range must include 0".into()) }
    let mut bars = vec![];
    // Lying bars are read from top to bottom
    let place = |i: usize| if c.horizontal { n - i } else { i + 1 } as f64;
    let (beside, own) = (c.stack == Stack::Beside, m == 1 && c.each > 1);
    let w = if beside { 0.72 / m as f64 } else { 0.72 };
    for (i, g) in groups.iter().enumerate() {
        for (k, (base, top, v)) in g.iter().enumerate() {
            let a = place(i) - 0.36 + if beside { w * k as f64 } else { 0.0 };
            let name = c.labels.get(i).filter(|n| !n.is_empty()).cloned().unwrap_or_else(|| (i + 1).to_string());
            let share = if c.stack == Stack::Share { format!(" ({} %)", number(top - base, 3)) } else { String::new() };
            bars.push(([a, a + w, *base, *top], if own { i % c.each.min(8) } else { k }, format!("{name}{}: {}{share}", c.names.get(k).filter(|_| m > 1).map_or(String::new(), |s| format!(", {s}")), number(*v, 6))));
        }
    }
    let mut x = AxisSpec::new(0.4, n as f64 + 0.6);
    let every = (n as f64 / 24.0).ceil() as usize;
    x.names = (0..n).filter(|i| i % every == 0).map(|i| (place(i), c.labels.get(i).cloned().unwrap_or_else(|| (i + 1).to_string()))).collect();
    let v = AxisSpec { label: if c.stack == Stack::Share { "%".into() } else { String::new() }, ..AxisSpec::new(y.0, y.1) };
    let items = vec![Item::Bars { bars, horizontal: c.horizontal, rows: vec![], tell: c.tell && beside }];
    let (x, y) = if c.horizontal { (v, x) } else { (x, v) };
    let mut s = finish(x, y, items, m, c, "Every bar has the length of its value", labelled(c, n));
    if let (true, View::Flat(f)) = (own && !c.names.is_empty(), &mut s.view) { f.legend = c.names.iter().take(8).cloned().enumerate().collect() }
    Ok(s)
}
/// BubbleChart: circles whose area shows a third number. `room` is the size of the picture in pixels.
pub fn bubbles(sets: Vec<Vec<[f64; 3]>>, room: (f64, f64), c: &Chart) -> Result<Scene, String> {
    if sets.len() > 8 { return Err("At most eight data sets can be told apart in one plot".into()) }
    let n = sets.iter().map(Vec::len).sum::<usize>();
    if n > 2000 { return Err("More than 2000 circles cover each other. ListPlot shows so many points".into()) }
    let all: Vec<[f64; 3]> = sets.concat();
    let whole = |p: &[f64; 3]| p.iter().all(|x| x.is_finite());
    if let Some(p) = all.iter().find(|p| p[2] < 0.0) { return Err(format!("The third number is the size of a circle, and {} is negative", number(p[2], 6))) }
    let most = all.iter().filter(|p| whole(p)).map(|p| p[2]).fold(0.0, f64::max);
    if most <= 0.0 { return Err("All circles have the size 0, so there is nothing to see".into()) }
    let mut notes = vec![format!("The area of each circle shows the third number, up to {}.", number(most, 6))];
    let gone = all.iter().filter(|p| !whole(p) || p[2] == 0.0).count();
    if gone > 0 { notes.push(format!("{gone} of them {} no size and cannot be seen.", if gone == 1 { "has" } else { "have" })) }
    let large = 0.075 * room.0.min(room.1);
    // Room for whole circles at the edges
    let wide = |r: (f64, f64), px: f64| { let k = (r.1 - r.0) * large / (px - 2.0 * large).max(large); (r.0 - k, r.1 + k) };
    let x = c.x.map_or_else(|| span(all.iter().map(|p| p[0]), false, false).map(|r| wide(r, room.0)), Ok)?;
    let y = c.y.map_or_else(|| span(all.iter().map(|p| p[1]), false, false).map(|r| wide(r, room.1)), Ok)?;
    // Small ones lie on top of large ones
    let mut v: Vec<(usize, [f64; 3])> = sets.iter().enumerate().flat_map(|(i, s)| s.iter().map(move |p| (i, *p))).filter(|p| whole(&p.1) && p.1[2] > 0.0).collect();
    v.sort_by(|a, b| b.1[2].total_cmp(&a.1[2]));
    let items = v.into_iter().map(|(i, p)| Item::Dots { style: Style::series(i).alpha(0.7), pts: vec![[p[0], p[1]]], open: false, size: large * (p[2] / most).sqrt(), labels: vec![format!("size {}", number(p[2], 6))], rows: vec![] }).collect();
    Ok(finish(AxisSpec { date: c.date, ..AxisSpec::new(x.0, x.1) }, AxisSpec::new(y.0, y.1), items, sets.len(), c, "Every circle is drawn where the data puts it", notes))
}
/// PieChart and RingChart: parts of a circle, each with its name, its value and what part of the whole it is.
pub fn pie(hole: f64, v: Vec<f64>, names: Vec<String>, legend: Vec<String>, styles: usize) -> Result<Scene, String> {
    if v.is_empty() { return Err("There is no data to draw".into()) }
    if v.iter().any(|v| !v.is_finite() || *v < 0.0) { return Err("The parts of a circle cannot be negative. A bar chart shows such values: BarChart[...]".into()) }
    let all: f64 = v.iter().sum();
    if !(all > 0.0) { return Err("All parts are 0, so there is nothing to share out".into()) }
    let n = v.iter().filter(|v| **v > 0.0).count();
    if n > 24 { return Err(format!("A circle with {n} parts cannot be read. A bar chart can: BarChart[...]")) }
    let mut notes = vec![];
    if n < v.len() { notes.push(format!("{} part{} 0 and cannot be seen.", v.len() - n, if v.len() - n == 1 { " is" } else { "s are" })) }
    if !names.is_empty() && names.len() != v.len() { notes.push(format!("There {} for {} parts, so check that they line up.", if names.len() == 1 { "is 1 name".to_string() } else { format!("are {} names", names.len()) }, v.len())) }
    let hues = if styles > 1 { styles.min(8) } else { 8 };
    // Neighbours differ, also where the last one meets the first
    let hue = |k: usize| if hues > 2 && k + 1 == n && k > 0 && k % hues == 0 { 1 } else { k % hues };
    let parts = v.iter().enumerate().filter(|(_, v)| **v > 0.0).enumerate().map(|(k, (i, v))| {
        let share = format!("{} %", number((v / all * 1000.0).round() / 10.0, 4));
        let name = names.get(i).cloned().unwrap_or_default();
        Part { share: v / all, series: hue(k), text: if share.starts_with(&format!("{} ", number(*v, 6))) { share } else { format!("{} ({share})", number(*v, 6)) }, name }
    }).collect();
    let mut s = finish(AxisSpec::new(-1.0, 1.0), AxisSpec::new(-1.0, 1.0), vec![Item::Pie { parts, hole }], 1, &Chart::default(), "Every part has the angle of its share", notes);
    if let View::Flat(f) = &mut s.view { (f.equal, f.axes, f.legend) = (true, false, legend.into_iter().take(8).enumerate().collect()) }
    Ok(s)
}
/// ArrayPlot and MatrixPlot: one square for each number, the first row on top.
pub(crate) fn cells(rows: Vec<Vec<f64>>, tint: Vec<Rgb>, rules: &[(f64, Paint)], numbered: bool) -> Result<Scene, String> {
    let (ny, nx) = (rows.len(), rows.iter().map(Vec::len).max().unwrap_or(0));
    limits(nx * ny)?;
    if nx == 0 { return Err("There is no data to draw".into()) }
    let mut notes = vec![];
    if rows.iter().any(|r| r.len() < nx) { notes.push("The rows have different lengths; what is not there stays empty.".into()) }
    let at = |i: usize, j: usize| rows[ny - 1 - j].get(i).copied().unwrap_or(f64::NAN);
    let all = || rows.iter().flatten().copied().filter(|v| v.is_finite());
    let (mut lo, mut hi) = all().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    if !(lo <= hi) { return Err("There is no finite number to draw".into()) }
    let mut items = vec![];
    let chosen = |v: f64| rules.iter().position(|r| r.0 == v);
    for (k, (_, c)) in rules.iter().enumerate() {
        let loops: Vec<Vec<P2>> = (0..nx * ny).map(|q| (q % nx, q / nx)).filter(|(i, j)| chosen(at(*i, *j)) == Some(k)).map(|(i, j)| { let (x, y) = (i as f64 + 0.5, j as f64 + 0.5); vec![[x, y], [x + 1.0, y], [x + 1.0, y + 1.0], [x, y + 1.0]] }).collect();
        if !loops.is_empty() { items.push(Item::Area { style: Style { paint: *c, width: 1.0, dash: Dash::Solid, alpha: 1.0 }, loops }) }
    }
    let rest: Vec<f32> = (0..nx * ny).map(|q| { let v = at(q % nx, q / nx); if chosen(v).is_some() { f32::NAN } else { v as f32 } }).collect();
    if rest.iter().any(|v| v.is_finite()) {
        if hi - lo < 1e-12 * (1.0 + hi.abs()) { (lo, hi) = (lo - 0.5, hi + 0.5) }
        let diverging = lo < 0.0 && hi > 0.0 && tint.is_empty();
        items.insert(0, Item::Raster { nx, ny, rect: [0.5, nx as f64 + 0.5, 0.5, ny as f64 + 0.5], v: rest, lo, hi, diverging, levels: vec![], tint, cells: true });
    }
    let mut s = finish(AxisSpec::new(0.5, nx as f64 + 0.5), AxisSpec::new(0.5, ny as f64 + 0.5), items, 1, &Chart::default(), "Every number has the colour of its value", notes);
    if let View::Flat(f) = &mut s.view {
        let places = |n: usize| crate::ticks::linear(1.0, n as f64, (n as f64).min(9.0)).into_iter().filter(|t| t.at.fract() == 0.0 && t.at >= 1.0);
        // Rows are counted from the top
        f.x.ticks = Some(if numbered { places(nx).map(|t| (t.at, t.label)).collect() } else { vec![] });
        f.y.ticks = Some(if numbered { places(ny).map(|t| (ny as f64 + 1.0 - t.at, t.label)).collect() } else { vec![] });
        (f.x.grid, f.y.grid, f.equal, f.dress.frame, f.dress.cross) = (Some(vec![]), Some(vec![]), true, [true; 4], [None; 2]);
    }
    Ok(s)
}
/// How a histogram's bins are chosen.
#[derive(Clone, Debug)]
pub enum Bins {
    Auto,
    Count(usize),
    Width(f64),
    /// From, to, and the width.
    Range(f64, f64, f64),
    Edges(Vec<f64>),
    Sturges,
    Scott,
    Freedman,
}
/// Histogram with round bin edges near the Freedman-Diaconis width 2 IQR / n^(1/3).
pub fn histogram(v: Vec<f64>, bins: Bins, c: &Chart) -> Result<Scene, String> {
    histograms(vec![v], &bins, Height::Count, c)
}
/// What the height of a bar says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Height {
    Count,
    /// The share of all values.
    Probability,
    /// The share divided by the width, so that all areas together are 1.
    Density,
    /// So many values for each unit of the axis.
    Intensity,
    /// All values up to the right edge, as a number or as a share.
    Sum,
    SumShare,
    /// All values from the left edge on.
    Rest,
    RestShare,
}
impl Height {
    pub fn named(n: &str) -> Option<Height> {
        Some(match n { "Count" => Height::Count, "Probability" => Height::Probability, "PDF" | "ProbabilityDensity" => Height::Density, "Intensity" => Height::Intensity, "CumulativeCount" => Height::Sum, "CDF" => Height::SumShare, "SurvivalCount" => Height::Rest, "SF" | "SurvivalFunction" => Height::RestShare, _ => return None })
    }
    fn word(self) -> &'static str {
        match self { Height::Count => "count", Height::Probability => "share", Height::Density => "density", Height::Intensity => "count for each unit", Height::Sum => "count up to here", Height::SumShare => "share up to here", Height::Rest => "count from here", Height::RestShare => "share from here" }
    }
}
/// The edges of the bins for all sets together.
fn edges(all: &[f64], bins: &Bins) -> Result<(Vec<f64>, Option<f64>), String> {
    let (lo, hi, n) = (all[0], all[all.len() - 1], all.len());
    let w = hi - lo;
    let by_rule = |k: f64| if w > 0.0 { step(w, k) } else { 1.0 };
    let iqr = quantile(all, 0.75) - quantile(all, 0.25);
    let sturges = (n as f64).log2().ceil() + 1.0;
    let mut d = match bins {
        Bins::Edges(e) => {
            if e.len() < 2 || !e.windows(2).all(|w| w[0] < w[1]) || e.iter().any(|x| !x.is_finite()) { return Err("The edges of the bins must grow from one to the next, as in Histogram[data, {{0, 1, 5}}]".into()) }
            if e.len() > 5000 { return Err("Those are thousands of bins".into()) }
            return Ok((e.clone(), None));
        }
        Bins::Range(a, b, d) => {
            if !(*d > 0.0 && a < b && (b - a) / d <= 5000.0) { return Err("Bins from a to b need a width above 0 that is not so small that there are thousands of them: {0, 10, 2}".into()) }
            let k = ((b - a) / d - 1e-9).ceil().max(1.0) as usize;
            return Ok(((0..=k).map(|i| a + d * i as f64).collect(), Some(*d)));
        }
        Bins::Width(d) if *d > 0.0 && w / d < 5000.0 => *d,
        Bins::Width(_) => return Err("The bin width must be positive and not so small that there are thousands of bins".into()),
        Bins::Count(k) if (1..=1000).contains(k) => by_rule(*k as f64),
        Bins::Count(_) => return Err("Use between 1 and 1000 bins".into()),
        Bins::Sturges => by_rule(sturges),
        Bins::Scott => { let m = all.iter().sum::<f64>() / n as f64; let sd = (all.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n as f64 - 1.0).max(1.0)).sqrt(); by_rule(if sd > 0.0 { (w / (3.49 * sd / (n as f64).cbrt())).clamp(1.0, 1000.0) } else { 1.0 }) }
        // skewed or tiny data can make the rule too coarse, so never below Sturges' count
        Bins::Freedman | Bins::Auto => { let fd = 2.0 * iqr / (n as f64).cbrt(); let k = if fd > 0.0 { (w / fd).clamp(1.0, 80.0) } else { 1.0 }; by_rule(if matches!(bins, Bins::Auto) { k.max(sturges) } else { k }) }
    };
    if !(d > 0.0) { d = 1.0 }
    // whole numbers get bins that each cover equally many whole numbers
    if matches!(bins, Bins::Auto) && all.iter().all(|x| x.fract() == 0.0) { d = if d < 2.0 { 1.0 } else if d == 2.5 { 2.0 } else { d } }
    if !((lo / d).abs() < 1e15 && (hi / d).abs() < 1e15) { return Err("These bins are too narrow for numbers this large".into()) }
    // 0.3 / 0.1 falls a hair below 3: a value within rounding of an edge is on it
    let bin = |x: f64| { let q = x / d; let r = q.round(); if (q - r).abs() <= 1e-9_f64.min(4.0 * f64::EPSILON * (1.0 + q.abs())) { r } else { q.floor() } };
    let first = bin(lo);
    let k = (bin(hi) - first) as usize + 1;
    Ok(((0..=k).map(|i| (first + i as f64) * d).collect(), Some(d)))
}
/// Histograms of one or several sets over the same bins. One set is drawn as bars; several lie over each other as outlines, or
/// on top of each other if they are stacked.
pub fn histograms(mut sets: Vec<Vec<f64>>, bins: &Bins, how: Height, c: &Chart) -> Result<Scene, String> {
    limits(sets.iter().map(Vec::len).sum())?;
    if sets.len() > 8 { return Err("At most eight data sets can be told apart in one plot".into()) }
    let total: usize = sets.iter().map(Vec::len).sum();
    for v in &mut sets { v.retain(|x| x.is_finite()); v.sort_by(f64::total_cmp) }
    let mut all = sets.concat();
    if all.is_empty() || sets.iter().any(Vec::is_empty) { return Err("There is no data to draw".into()) }
    all.sort_by(f64::total_cmp);
    let n = all.len();
    let (e, d) = edges(&all, bins)?;
    let k = e.len() - 1;
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-9_f64.min(4.0 * f64::EPSILON * (1.0 + (x / (e[1] - e[0])).abs())) * (e[1] - e[0]);
    // The last bin has its right edge too where the edges were chosen, because nothing comes after it
    let chosen = matches!(bins, Bins::Edges(_) | Bins::Range(..));
    let place = |x: f64| -> Option<usize> { let i = e.partition_point(|a| *a <= x || near(*a, x)); if i == 0 { None } else if i <= k { Some(i - 1) } else if !chosen || near(x, e[k]) || x == e[k] { Some(k - 1) } else { None } };
    let mut out = 0;
    let mut high: Vec<Vec<f64>> = vec![];
    let mut count: Vec<Vec<usize>> = vec![];
    for v in &sets {
        let mut m = vec![0usize; k];
        for x in v { match place(*x) { Some(i) => m[i] += 1, None => out += 1 } }
        let (n, inside) = (v.len() as f64, m.iter().sum::<usize>() as f64);
        let below = v.iter().filter(|x| **x < e[0] && place(**x).is_none()).count() as f64;
        let mut up = below;
        high.push(m.iter().enumerate().map(|(i, m)| { let m = *m as f64; up += m; let rest = n - up + m; match how { Height::Count => m, Height::Probability => m / n, Height::Density => m / n / (e[i + 1] - e[i]), Height::Intensity => m / (e[i + 1] - e[i]), Height::Sum => up, Height::SumShare => up / n, Height::Rest => rest, Height::RestShare => rest / n } }).collect());
        if inside == 0.0 { return Err("None of the values lies in these bins".into()) }
        count.push(m);
    }
    let many = sets.len();
    let name = |i: usize| c.names.get(i).cloned().unwrap_or_else(|| format!("Set {}", i + 1));
    let stacked = many > 1 && c.stack != Stack::Beside;
    if stacked && c.stack == Stack::Share { return Err("ChartLayout of a Histogram can be \"Overlapped\" or \"Stacked\"".into()) }
    let mut items = vec![];
    let mut top = 0.0f64;
    if many == 1 || stacked {
        let mut bars = vec![];
        for i in 0..k {
            let mut base = 0.0;
            for (s, h) in high.iter().enumerate() {
                let who = if many > 1 { format!("{}, ", name(s)) } else { String::new() };
                let what = if how == Height::Count { String::new() } else { format!(" ({} {})", how.word(), number(h[i], 4)) };
                bars.push(([e[i], e[i + 1], base, base + h[i]], s, format!("{who}{} to {}: {}{what}", number(e[i], 6), number(e[i + 1], 6), count[s][i])));
                base += h[i];
            }
            top = top.max(base);
        }
        items.push(Item::Bars { bars, horizontal: c.horizontal, rows: vec![], tell: c.tell });
    } else {
        for (s, h) in high.iter().enumerate() {
            let mut p: Vec<P2> = vec![[e[0], 0.0]];
            for i in 0..k { p.push([e[i], h[i]]); p.push([e[i + 1], h[i]]); top = top.max(h[i]) }
            p.push([e[k], 0.0]);
            if c.horizontal { for q in &mut p { q.swap(0, 1) } }
            items.push(Item::Area { style: Style::series(s).alpha(0.22), loops: vec![p.clone()] });
            items.push(Item::Lines { style: Style::series(s), paths: vec![p] });
        }
    }
    let mut notes = vec![match d { Some(d) => format!("{n} value{} in bins of width {}. Each bin includes its left edge.", if n == 1 { "" } else { "s" }, number(d, 4)), None => format!("{n} value{} in {k} bin{}. Each bin includes its left edge.", if n == 1 { "" } else { "s" }, if k == 1 { "" } else { "s" }) }];
    if c.tell && many > 1 && !stacked { notes.push("Outlines that lie over each other have no numbers. ChartLayout -> \"Stacked\" has room for them.".into()) }
    if total > n { notes.push(format!("{} values that are not finite numbers are left out.", total - n)) }
    if out > 0 { notes.push(format!("{out} value{} outside of these bins{}.", if out == 1 { " lies" } else { "s lie" }, if matches!(how, Height::Count | Height::Intensity) { "" } else { " and count among all values" })) }
    if d.is_none() && matches!(how, Height::Count | Height::Probability) && e.windows(2).any(|w| (w[1] - w[0] - (e[1] - e[0])).abs() > 1e-9 * (e[1] - e[0])) { notes.push("The bins have different widths, so a wide one looks larger than its share. The height \"PDF\" makes the areas right.".into()) }
    let y = c.y.unwrap_or((0.0, top * if c.tell { 1.14 } else { 1.06 }));
    let pad = 0.4 * d.unwrap_or((e[k] - e[0]) / k as f64);
    let (x, y) = (AxisSpec::new(c.x.map_or(e[0] - pad, |r| r.0), c.x.map_or(e[k] + pad, |r| r.1)), AxisSpec { label: how.word().into(), ..AxisSpec::new(y.0, y.1) });
    let (x, y) = if c.horizontal { (y, x) } else { (x, y) };
    Ok(finish(x, y, items, many, c, "Every value is counted in exactly one bin", notes))
}
/// Quantile by linear interpolation between order statistics (Hyndman and Fan 1996, type 7).
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    let h = (sorted.len() - 1) as f64 * q;
    let i = h.floor() as usize;
    let f = h - i as f64;
    if f == 0.0 { sorted[i] } else { sorted[i] + (sorted[i + 1] - sorted[i]) * f }
}
/// Which marks a box has besides its quartiles.
#[derive(Clone, Copy, Debug, Default)]
pub struct Whiskers {
    /// The whiskers reach the last values, however far away they are.
    pub ends: bool,
    pub mean: bool,
}
/// Box plots after Tukey: whiskers reach the last value within 1.5 box heights.
pub fn boxes(sets: Vec<Vec<f64>>, how: Whiskers, c: &Chart) -> Result<Scene, String> {
    limits(sets.iter().map(|s| s.len()).sum())?;
    if sets.is_empty() || sets.len() > 100 { return Err("Give between 1 and 100 data sets".into()) }
    let y = c.y.map_or_else(|| span(sets.iter().flatten().copied(), false, false), Ok)?;
    let n = sets.len();
    let (mut fill, mut lines, mut mid, mut out, mut means, mut names, mut tips) = (vec![], vec![], vec![], vec![], vec![], vec![], labelled(c, n));
    for (i, mut s) in sets.into_iter().enumerate() {
        s.retain(|x| x.is_finite());
        let at = i as f64 + 1.0;
        let name = c.labels.get(i).cloned().unwrap_or_else(|| at.to_string());
        names.push((at, name.clone()));
        if s.is_empty() { continue }
        s.sort_by(f64::total_cmp);
        let (a, m, b) = (quantile(&s, 0.25), quantile(&s, 0.5), quantile(&s, 0.75));
        let r = if how.ends { f64::INFINITY } else { 1.5 * (b - a) };
        let lo = s.iter().copied().find(|x| *x >= a - r).unwrap().min(a);
        let hi = s.iter().rev().copied().find(|x| *x <= b + r).unwrap().max(b);
        let (l, h) = (at - 0.22, at + 0.22);
        fill.push(vec![[l, a], [h, a], [h, b], [l, b]]);
        lines.extend([vec![[l, a], [h, a], [h, b], [l, b], [l, a]], vec![[at, a], [at, lo]], vec![[at, b], [at, hi]], vec![[at - 0.1, lo], [at + 0.1, lo]], vec![[at - 0.1, hi], [at + 0.1, hi]]]);
        mid.push(vec![[l, m], [h, m]]);
        out.extend(s.iter().filter(|x| **x < lo || **x > hi).map(|x| [at, *x]));
        let average = s.iter().sum::<f64>() / s.len() as f64;
        if how.mean { means.push([at, average]) }
        tips.push(format!("{name}: {}median {}, middle half from {} to {}, whiskers {} to {}", if how.mean { format!("mean {}, ", number(average, 6)) } else { String::new() }, number(m, 6), number(a, 6), number(b, 6), number(lo, 6), number(hi, 6)));
    }
    let st = Style::series(0);
    let mut items = vec![
        Item::Area { style: st.alpha(0.2), loops: fill },
        Item::Lines { style: Style { width: 1.5, ..st }, paths: lines },
        Item::Lines { style: Style { width: 3.0, ..st }, paths: mid },
    ];
    if !out.is_empty() { items.push(Item::Dots { style: st, pts: out, open: true, size: 3.0, labels: vec![], rows: vec![] }) }
    if !means.is_empty() { items.push(Item::Dots { style: Style { paint: Paint::Ink, ..st }, labels: means.iter().map(|m| format!("mean {}", number(m[1], 6))).collect(), pts: means, open: true, size: 4.5, rows: vec![] }) }
    tips.push(format!("The box holds the middle half of the data, the thick line is the median, {}.{}", if how.ends { "and the whiskers reach the smallest and the largest value" } else { "and dots lie more than 1.5 box heights away" }, if how.mean { " The larger ring is the mean." } else { "" }));
    let x = AxisSpec { names, ..AxisSpec::new(0.4, n as f64 + 0.6) };
    Ok(finish(x, AxisSpec::new(y.0, y.1), items, 1, c, "Computed directly from the data", tips))
}
