//! Charts that are made of lines, texts and areas: radar charts, timelines, word clouds, gauges, flows, sectors, and the pictures
//! of a number line and of a sound.
use crate::data::{finish, Chart};
use crate::place::{place, Tag};
use crate::prog::Aid;
use crate::scene::*;
use crate::svg::wide;
use crate::ticks::{linear, number};
use quod_expr::Expr;
use std::f64::consts::{PI, TAU};

const PHONE: P2 = [310.0, 205.0];
fn text(at: P2, t: impl Into<String>, anchor: i8, paint: Paint, shift: P2, size: f64) -> Item {
    Item::Text { at, text: t.into(), anchor, paint, look: Look { shift, size, tall: 0.0 } }
}
fn line(paint: Paint, width: f64, alpha: f64, paths: Vec<Vec<P2>>) -> Item {
    Item::Lines { style: Style { paint, width, dash: Dash::Solid, alpha }, paths }
}
/// A picture without axes whose units are as long in both directions.
fn bare(x: (f64, f64), y: (f64, f64), items: Vec<Item>, sets: usize, c: &Chart, reason: &str, notes: Vec<String>) -> Scene {
    let mut s = finish(AxisSpec::new(x.0, x.1), AxisSpec::new(y.0, y.1), items, sets, c, reason, notes);
    if let View::Flat(f) = &mut s.view { (f.equal, f.axes) = (true, false) }
    s
}
/// The next round number that is as large as all of them, and the round numbers up to it.
fn round(lo: f64, hi: f64, n: f64) -> (f64, f64, Vec<f64>) {
    let t: Vec<f64> = linear(lo, hi, n).into_iter().map(|t| t.at).collect();
    let d = if t.len() > 1 { t[1] - t[0] } else { (hi - lo).max(1e-300) };
    let (a, b) = (((lo / d) + 1e-9).floor() * d, ((hi / d) - 1e-9).ceil() * d);
    let k = ((b - a) / d).round() as usize;
    (a, b, (0..=k).map(|i| a + d * i as f64).collect())
}
/// RadialAxisPlot, also called a radar or spider chart: one spoke for each value, all with the same scale from the middle.
pub(crate) fn radial(sets: Vec<Vec<f64>>, names: &[String], c: &Chart) -> Result<Scene, String> {
    let n = sets.iter().map(Vec::len).max().unwrap_or(0);
    if n < 3 { return Err("A radar chart needs at least three values, one for each spoke. A bar chart shows two: BarChart[...]".into()) }
    if n > 24 { return Err(format!("A radar chart with {n} spokes cannot be read. A bar chart can: BarChart[...]")) }
    if sets.len() > 8 { return Err("At most eight data sets can be told apart in one plot".into()) }
    if sets.iter().any(|s| s.len() != n) { return Err("Every set needs one value for each spoke".into()) }
    if sets.iter().flatten().any(|v| !v.is_finite()) { return Err("Every spoke needs a finite number".into()) }
    let (lo, hi) = sets.iter().flatten().fold((0.0f64, 0.0f64), |(a, b), v| (a.min(*v), b.max(*v)));
    let (lo, hi, rings) = match c.y { Some((a, b)) => (a, b, round(a, b, 4.0).2.into_iter().filter(|r| *r >= a && *r <= b).collect()), None => round(lo, if hi > lo { hi } else { lo + 1.0 }, 4.0) };
    if sets.iter().flatten().any(|v| *v < lo || *v > hi) { return Err("Every value must lie in the PlotRange, because the lines between the spokes are drawn whole".into()) }
    let mut notes = vec![format!("The middle stands for {}, the outer ring for {}.", number(lo, 6), number(hi, 6))];
    if !names.is_empty() && names.len() != n { notes.push(format!("There are {} names for {n} spokes, so check that they line up.", names.len())) }
    let at = |k: usize, r: f64| { let t = TAU * k as f64 / n as f64; [r * t.sin(), r * t.cos()] };
    let share = |v: f64| (v - lo) / (hi - lo);
    let ring = |r: f64| (0..=n).map(|k| at(k % n, r)).collect::<Vec<P2>>();
    let mut items = vec![
        line(Paint::Dim, 1.0, 0.35, rings.iter().filter(|r| share(**r) > 1e-9 && share(**r) < 1.0 - 1e-9).map(|r| ring(share(*r))).chain((0..n).map(|k| vec![[0.0; 2], at(k, 1.0)])).collect()),
        line(Paint::Dim, 1.25, 0.8, vec![ring(1.0)]),
    ];
    let name = |k: usize| names.get(k).filter(|n| !n.is_empty() && *n != "None").cloned().unwrap_or_else(|| if names.is_empty() { (k + 1).to_string() } else { String::new() });
    for (i, s) in sets.iter().enumerate() {
        let p: Vec<P2> = s.iter().enumerate().map(|(k, v)| at(k, share(*v))).collect();
        items.push(Item::Area { style: Style::series(i).alpha(0.16), loops: vec![p.clone()] });
        items.push(Item::Lines { style: Style::series(i), paths: vec![p.iter().chain(p.first()).copied().collect()] });
        items.push(Item::Dots { style: Style::series(i), pts: p, open: false, size: 4.0, labels: s.iter().enumerate().map(|(k, v)| format!("{}: {}", name(k), number(*v, 6))).collect(), rows: vec![] });
    }
    // The numbers of the rings stand between the first two spokes, where they cover no corner
    let half = PI / n as f64;
    for r in rings.iter().filter(|r| share(**r) > 0.2) { let q = share(*r) * half.cos(); items.push(text([q * half.sin(), q * half.cos()], number(*r, 6), 0, Paint::Dim, [0.0; 2], 11.0)) }
    let long = (0..n).map(|k| if (TAU * k as f64 / n as f64).sin().abs() < 0.2 { 0.0 } else { wide(&name(k), 14.0) }).fold(0.0, f64::max);
    let legend = if sets.len() > 1 { 24.0 } else { 0.0 };
    let unit = (PHONE[1] / 2.0 - 24.0 - legend / 2.0).min(PHONE[0] / 2.0 - 10.0 - long).max(42.0);
    for k in 0..n {
        let (s, u) = (TAU * k as f64 / n as f64).sin_cos();
        items.push(text(at(k, 1.0), name(k), if s > 0.2 { 1 } else if s < -0.2 { -1 } else { 0 }, Paint::Ink, [8.0 * s, -12.0 * u], 14.0));
    }
    let (x, y) = (1.0 + (10.0 + long) / unit, 1.0 + 24.0 / unit);
    Ok(bare((-x, x), (-y, y), items, sets.len(), c, "Every corner stands at the value of its spoke", notes))
}
/// One event, or a stretch of time, with its name. Days since the beginning of 1970.
pub(crate) struct Event {
    pub from: f64,
    pub to: f64,
    pub name: String,
}
pub(crate) fn timeline(mut v: Vec<Event>, c: &Chart) -> Result<Scene, String> {
    if v.is_empty() || v.len() > 200 { return Err("A timeline needs between 1 and 200 events".into()) }
    v.sort_by(|a, b| a.from.total_cmp(&b.from));
    let (a, b) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), e| (a.min(e.from), b.max(e.to)));
    let pad = if b > a { 0.06 * (b - a) } else { 183.0 };
    let (lo, hi) = c.x.unwrap_or((a - pad, b + pad));
    let w = 280.0;
    let px = |t: f64| (t - lo) / (hi - lo) * w;
    // Each name has a line of its own as soon as it would touch another name, or the stem of a higher one
    #[derive(Default)]
    struct Row { words: Vec<(f64, f64)>, stems: Vec<f64> }
    let anchor = |e: &Event| { let x = px(e.from); if x + wide(&e.name, 14.0) + 9.0 <= w || x < w - x { 1i8 } else { -1 } };
    let stand = |order: &[usize]| -> (usize, usize, Vec<Option<usize>>) {
        let mut rows: Vec<Row> = vec![];
        let (mut crossed, mut at) = (0, vec![None; v.len()]);
        for &i in order {
            let e = &v[i];
            let (x, l, span) = (px(e.from), wide(&e.name, 14.0) + 9.0, e.to > e.from);
            let (p, q) = if anchor(e) == 1 { (x - 5.0, x + l) } else { (x - l, x + 5.0) };
            let (p, q) = if span { (p, q.max(px(e.to))) } else { (p, q) };
            let free = |r: &Row| r.words.iter().all(|s| q + 6.0 < s.0 || p - 6.0 > s.1) && r.stems.iter().all(|s| *s < p - 2.0 || *s > q + 2.0);
            // Below its own row nothing may stand in the way of the stem
            let open = |k: usize| rows[..k].iter().all(|r| r.words.iter().all(|s| x < s.0 - 2.0 || x > s.1 + 2.0));
            let need = if span { 2 } else { 1 };
            let k = (0..=rows.len()).find(|k| open(*k) && (0..need).all(|j| rows.get(k + j).is_none_or(free))).unwrap_or_else(|| { crossed += 1; rows.len() });
            if k + need > 9 { continue }
            while rows.len() < k + need { rows.push(Row::default()) }
            for r in &mut rows[k..k + need] { r.words.push((p, q)) }
            for r in &mut rows[..k] { r.stems.push(x) }
            at[i] = Some(k);
        }
        (at.iter().filter(|k| k.is_none()).count() * 10 + crossed, rows.len(), at)
    };
    // A name to the right is crossed by the stems of what comes later and stands higher, so the last of these comes first
    let up: Vec<usize> = (0..v.len()).collect();
    let down: Vec<usize> = up.iter().rev().copied().collect();
    let (left, right): (Vec<usize>, Vec<usize>) = up.iter().partition(|i| anchor(&v[**i]) == -1);
    let turned: Vec<usize> = right.iter().rev().copied().collect();
    let best = [up.clone(), down, [left.clone(), turned.clone()].concat(), [turned, left].concat()].iter().map(|o| stand(o)).min_by_key(|r| (r.0, r.1)).ok_or("There is nothing to draw")?;
    let (mut stems, mut dots, mut bars, mut texts, mut lost) = (vec![], vec![], vec![], vec![], 0);
    let day = |t: f64| crate::ticks::moment(t);
    for (e, k) in v.iter().zip(&best.2) {
        let (span, anchor) = (e.to > e.from, anchor(e));
        let tip = if span { format!("{}: {} to {}", e.name, day(e.from), day(e.to)) } else { format!("{}: {}", e.name, day(e.from)) };
        let Some(k) = k else { lost += 1; dots.push(([e.from, 0.0], tip)); continue };
        let y = *k as f64 + 1.0;
        stems.push(vec![[e.from, 0.0], [e.from, y]]);
        dots.push(([e.from, y], tip));
        if span { bars.push(vec![[e.from, y], [e.to, y]]) }
        if !e.name.is_empty() { texts.push(text([e.from, y + if span { 0.8 } else { 0.0 }], e.name.clone(), anchor, Paint::Ink, [if span { 0.0 } else { 9.0 * anchor as f64 }, 0.0], 14.0)) }
    }
    let rows = best.1;
    let mut items = vec![line(Paint::Dim, 1.0, 0.7, stems)];
    if !bars.is_empty() { items.push(Item::Lines { style: Style { width: 6.0, ..Style::series(0) }, paths: bars }) }
    let (pts, labels) = dots.into_iter().unzip();
    items.push(Item::Dots { style: Style::series(0), pts, open: false, size: 5.0, labels, rows: vec![] });
    items.append(&mut texts);
    let notes = if lost > 0 { vec![format!("{lost} of the events stand too close together for their names. They appear when you point at the dots on the axis.")] } else { vec![] };
    let mut s = finish(AxisSpec { date: true, ..AxisSpec::new(lo, hi) }, AxisSpec::new(0.0, rows.max(1) as f64 + 0.7), items, 1, c, "Every event stands at its date", notes);
    if let View::Flat(f) = &mut s.view { (f.y.ticks, f.y.grid, f.x.grid) = (Some(vec![]), Some(vec![]), Some(vec![])); if rows < 5 { f.dress.aspect = Some(0.14 + 0.09 * rows as f64) } }
    Ok(s)
}
/// WordCloud: the size of each word follows its weight, and the heaviest stands in the middle.
pub(crate) fn cloud(mut v: Vec<(String, f64)>) -> Result<Scene, String> {
    v.retain(|w| w.1 > 0.0 && !w.0.is_empty());
    if v.is_empty() { return Err("There is no word with a weight above 0".into()) }
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let all = v.len();
    v.truncate(60);
    let (top, low) = (v[0].1, v[v.len() - 1].1);
    // Words that count little stay readable
    let least = if v.len() > 25 { 0.3 } else { 0.4 };
    let size = |w: f64| if top > low { least + (1.0 - least) * ((w - low) / (top - low)) } else { 0.8 };
    let mut taken: Vec<[f64; 4]> = vec![];
    let mut items = vec![];
    for (k, (t, w)) in v.iter().enumerate() {
        let s = size(*w);
        let (hw, hh) = (0.5 * wide(t, s) * 1.06 + 0.06, 0.5 * s * 1.12);
        let free = |x: f64, y: f64, taken: &[[f64; 4]]| taken.iter().all(|b| x + hw < b[0] || x - hw > b[1] || y + hh < b[2] || y - hh > b[3]);
        // Outwards on a spiral that is as wide as the picture
        let (x, y) = (0..).map(|i| { let a = 0.35 * i as f64; let r = 0.035 * a; (1.6 * r * a.cos(), r * a.sin()) }).find(|(x, y)| free(*x, *y, &taken)).unwrap_or((0.0, 0.0));
        taken.push([x - hw, x + hw, y - hh, y + hh]);
        items.push(Item::Text { at: [x, y], text: t.clone(), anchor: 0, paint: Paint::Series([0, 7, 5, 6][k % 4]), look: Look { tall: s, ..Look::default() } });
    }
    let b = taken.iter().fold([f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY], |a, b| [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3])]);
    let mut notes = vec![format!("The heaviest word is {} with {}; the lightest here has {}.", v[0].0, number(top, 6), number(low, 6))];
    if all > v.len() { notes.push(format!("The {} heaviest of {all} words are shown.", v.len())) }
    Ok(bare((b[0], b[1]), (b[2], b[3]), items, 1, &Chart::default(), "The size of every word follows its weight", notes))
}
/// AngularGauge: a needle on a scale that goes three quarters round.
pub(crate) fn gauge(v: f64, r: Option<(f64, f64)>, title: &str) -> Result<Scene, String> {
    if !v.is_finite() { return Err("A gauge needs a finite number".into()) }
    let (lo, hi, t) = match r {
        Some((a, b)) if a < b => (a, b, linear(a, b, 6.0).into_iter().map(|t| t.at).collect()),
        Some(_) => return Err("The scale of a gauge goes from a smaller number to a larger one".into()),
        None if (0.0..=1.0).contains(&v) => (0.0, 1.0, linear(0.0, 1.0, 6.0).into_iter().map(|t| t.at).collect()),
        None => { let r = round(v.min(0.0), v.max(0.0), 6.0); (r.0, r.1, r.2) }
    };
    if v < lo || v > hi { return Err(format!("{} lies outside of the scale from {} to {}", number(v, 8), number(lo, 8), number(hi, 8))) }
    let turn = |x: f64| (1.25 - 1.5 * (x - lo) / (hi - lo)) * PI;
    let at = |x: f64, r: f64| [r * turn(x).cos(), r * turn(x).sin()];
    let arc = |a: f64, b: f64, r: f64| (0..=120).map(|k| at(a + (b - a) * k as f64 / 120.0, r)).collect::<Vec<P2>>();
    let mut items = vec![line(Paint::Dim, 9.0, 0.22, vec![arc(lo, hi, 1.0)])];
    if v > lo { items.push(Item::Lines { style: Style { width: 9.0, ..Style::series(0) }, paths: vec![arc(lo, v, 1.0)] }) }
    items.push(line(Paint::Dim, 1.25, 1.0, t.iter().map(|x| vec![at(*x, 0.92), at(*x, 0.84)]).collect()));
    let mut marks = t.clone();
    for e in [lo, hi] { if marks.iter().all(|m| (turn(*m) - turn(e)).abs() > 0.35) { marks.push(e) } }
    for x in &marks { items.push(text(at(*x, 0.68), number(*x, 6), 0, Paint::Dim, [0.0; 2], 12.0)) }
    items.push(Item::Lines { style: Style { paint: Paint::Ink, width: 3.0, dash: Dash::Solid, alpha: 1.0 }, paths: vec![vec![at(v, -0.12), at(v, 0.8)]] });
    items.push(Item::Dots { style: Style { paint: Paint::Ink, width: 1.0, dash: Dash::Solid, alpha: 1.0 }, pts: vec![[0.0; 2]], open: false, size: 6.0, labels: vec![number(v, 8)], rows: vec![] });
    items.push(text([0.0, -0.62], number(v, 6), 0, Paint::Ink, [0.0; 2], 20.0));
    if !title.is_empty() { items.push(text([0.0, -0.9], title, 0, Paint::Dim, [0.0; 2], 12.0)) }
    Ok(bare((-1.1, 1.1), (if title.is_empty() { -0.85 } else { -1.05 }, 1.1), items, 1, &Chart::default(), "The needle stands at the value", vec![]))
}
/// PairedBarChart: two lists of bars that begin at one line, one to the left and one to the right.
pub(crate) fn paired(a: Vec<f64>, b: Vec<f64>, c: &Chart) -> Result<Scene, String> {
    let n = a.len().max(b.len());
    if n == 0 || n > 100 { return Err("A paired bar chart needs between 1 and 100 bars on each side".into()) }
    if a.iter().chain(&b).any(|v| !v.is_finite() || *v < 0.0) { return Err("The bars of a paired chart go to the left and to the right, so none can be negative".into()) }
    let top = a.iter().chain(&b).copied().fold(0.0, f64::max);
    let top = if top > 0.0 { top } else { 1.0 };
    let name = |k: usize| c.labels.get(k).cloned().unwrap_or_else(|| (k + 1).to_string());
    let side = |v: &[f64], s: usize| v.iter().enumerate().map(|(k, v)| { let y = (n - k) as f64; ([y - 0.36, y + 0.36, 0.0, if s == 0 { -v } else { *v }], s, format!("{}, {}: {}", name(k), c.names.get(s).cloned().unwrap_or_else(|| format!("Set {}", s + 1)), number(*v, 6))) }).collect::<Vec<_>>();
    let bars = [side(&a, 0), side(&b, 1)].concat();
    let m = 1.05 * top;
    let mut x = AxisSpec::new(-m, m);
    // Both sides are read as plain sizes
    x.ticks = Some(linear(0.0, m, 3.0).into_iter().flat_map(|t| if t.at == 0.0 { vec![(0.0, t.label)] } else { vec![(-t.at, t.label.clone()), (t.at, t.label)] }).collect::<Vec<_>>()).map(|mut t| { t.sort_by(|a, b| a.0.total_cmp(&b.0)); t });
    let every = (n as f64 / 16.0).ceil() as usize;
    let y = AxisSpec { names: (0..n).filter(|k| k % every == 0).map(|k| ((n - k) as f64, name(k))).collect(), ..AxisSpec::new(0.4, n as f64 + 0.6) };
    let mut notes = vec![];
    if a.len() != b.len() { notes.push(format!("There are {} bars on the left and {} on the right.", a.len(), b.len())) }
    if !c.labels.is_empty() && c.labels.len() != n { notes.push(format!("There are {} names for {n} pairs of bars, so check that they line up.", c.labels.len())) }
    Ok(finish(x, y, vec![Item::Bars { bars, horizontal: true, rows: vec![], tell: false }], 2, c, "Every bar has the length of its value", notes))
}
/// SankeyDiagram: how much goes from where to where. Every band is as wide as what flows in it.
pub(crate) fn sankey(flows: Vec<(String, String, f64)>) -> Result<Scene, String> {
    if flows.is_empty() || flows.len() > 100 { return Err("A flow diagram needs between 1 and 100 flows such as \"gas\" -> \"heat\"".into()) }
    if let Some(f) = flows.iter().find(|f| !(f.2 > 0.0 && f.2.is_finite())) { return Err(format!("What flows from {} to {} must be more than 0", f.0, f.1)) }
    let mut names: Vec<&str> = vec![];
    for f in &flows { for n in [&f.0, &f.1] { if !names.contains(&n.as_str()) { names.push(n) } } }
    let n = names.len();
    let id = |s: &str| names.iter().position(|n| *n == s).unwrap_or(0);
    let e: Vec<(usize, usize, f64)> = flows.iter().map(|f| (id(&f.0), id(&f.1), f.2)).collect();
    // Each stands one step after the last of those that feed it
    let mut layer = vec![0usize; n];
    for round in 0..=n {
        let mut moved = false;
        for (a, b, _) in &e { if layer[*b] <= layer[*a] { layer[*b] = layer[*a] + 1; moved = true } }
        if !moved { break }
        if round == n { return Err("What flows here comes back to where it was. This picture needs flows that go one way".into()) }
    }
    let last = *layer.iter().max().unwrap_or(&1);
    let sum = |k: usize, into: bool| e.iter().filter(|f| if into { f.1 == k } else { f.0 == k }).map(|f| f.2).sum::<f64>();
    let size: Vec<f64> = (0..n).map(|k| sum(k, true).max(sum(k, false))).collect();
    let mut cols: Vec<Vec<usize>> = (0..=last).map(|l| (0..n).filter(|k| layer[*k] == l).collect()).collect();
    let most = cols.iter().map(|c| c.iter().map(|k| size[*k]).sum::<f64>()).fold(0.0, f64::max);
    let many = cols.iter().map(Vec::len).max().unwrap_or(1);
    if many > 14 { return Err("More than 14 names in one column cannot be read".into()) }
    let gap = most * (0.28f64).max(0.1 * (many - 1) as f64) / many.max(2) as f64;
    let mut top = vec![0.0; n];
    let set = |cols: &[Vec<usize>], top: &mut [f64]| for c in cols { let h = c.iter().map(|k| size[*k]).sum::<f64>() + gap * (c.len() - 1) as f64; let mut y = h / 2.0; for k in c { top[*k] = y; y -= size[*k] + gap } };
    set(&cols, &mut top);
    // Each near the middle of those it is joined to, forwards and back again
    for r in 0..8 {
        for l in 0..=last {
            let l = if r % 2 == 0 { l } else { last - l };
            let mid = |k: usize| { let v: Vec<(f64, f64)> = e.iter().filter_map(|f| if r % 2 == 0 && f.1 == k { Some((f.0, f.2)) } else if r % 2 == 1 && f.0 == k { Some((f.1, f.2)) } else { None }).map(|(o, w)| (top[o] - size[o] / 2.0, w)).collect(); let w: f64 = v.iter().map(|x| x.1).sum(); if w > 0.0 { v.iter().map(|x| x.0 * x.1).sum::<f64>() / w } else { top[k] - size[k] / 2.0 } };
            let mut c: Vec<(f64, usize)> = cols[l].iter().map(|k| (mid(*k), *k)).collect();
            c.sort_by(|a, b| b.0.total_cmp(&a.0));
            cols[l] = c.into_iter().map(|c| c.1).collect();
            set(&cols, &mut top);
        }
    }
    let wd = 0.035 * last as f64;
    let (mut out, mut into) = (top.clone(), top.clone());
    let mut order: Vec<usize> = (0..e.len()).collect();
    order.sort_by(|a, b| top[e[*b].1].total_cmp(&top[e[*a].1]).then(a.cmp(b)));
    let mut y0 = vec![0.0; e.len()];
    for i in &order { y0[*i] = out[e[*i].0]; out[e[*i].0] -= e[*i].2 }
    order.sort_by(|a, b| top[e[*b].0].total_cmp(&top[e[*a].0]).then(a.cmp(b)));
    let mut y1 = vec![0.0; e.len()];
    for i in &order { y1[*i] = into[e[*i].1]; into[e[*i].1] -= e[*i].2 }
    let mut items = vec![];
    for (i, (a, b, w)) in e.iter().enumerate() {
        let (x0, x1) = (layer[*a] as f64 + wd, layer[*b] as f64);
        let s = |t: f64| t * t * (3.0 - 2.0 * t);
        let (u, v) = (y0[i], y1[i]);
        let edge = |d: f64| (0..=40).map(|k| { let t = k as f64 / 40.0; [x0 + (x1 - x0) * t, u + (v - u) * s(t) - d] }).collect::<Vec<P2>>();
        let mut l = edge(0.0);
        l.extend(edge(*w).into_iter().rev());
        items.push(Item::Area { style: Style::series(*a % 8).alpha(0.35), loops: vec![l] });
    }
    for k in 0..n { let (x, y) = (layer[k] as f64, top[k]); items.push(Item::Area { style: Style::series(k % 8), loops: vec![vec![[x, y], [x + wd, y], [x + wd, y - size[k]], [x, y - size[k]]]] }) }
    let hi = top.iter().copied().fold(0.0, f64::max);
    let lo = (0..n).map(|k| top[k] - size[k]).fold(0.0, f64::min);
    for k in 0..n {
        let end = layer[k] == last;
        items.push(text([layer[k] as f64 + if end { 0.0 } else { wd }, top[k] - size[k] / 2.0], names[k], if end { -1 } else { 1 }, Paint::Ink, [if end { -6.0 } else { 6.0 }, 0.0], 14.0));
    }
    let pad = 0.03 * (hi - lo);
    let mut s = finish(AxisSpec::new(-0.01 * last as f64, last as f64 + 1.3 * wd), AxisSpec::new(lo - pad, hi + pad), items, 1, &Chart::default(), "Every band is as wide as what flows in it", flows.iter().take(12).map(|f| format!("{} to {}: {}.", f.0, f.1, number(f.2, 6))).collect());
    if let View::Flat(f) = &mut s.view { f.axes = false }
    // What comes in and does not go out again is worth a word
    for k in 0..n { let (a, b) = (sum(k, true), sum(k, false)); if a > 0.0 && b > 0.0 && (a - b).abs() > 1e-9 * (a + b) { s.notes.push(format!("{} comes to {}, and {} goes on.", number(a, 6), names[k], number(b, 6))) } }
    Ok(s)
}
/// SectorChart: the angle shows the first number of each pair and the radius the second.
pub(crate) fn sectors(v: Vec<[f64; 2]>, names: &[String]) -> Result<Scene, String> {
    if v.is_empty() || v.len() > 24 { return Err("A sector chart needs between 1 and 24 pairs {angle, radius}".into()) }
    if v.iter().flatten().any(|x| !(*x >= 0.0 && x.is_finite())) { return Err("Angles and radii cannot be negative".into()) }
    let (all, top) = (v.iter().map(|p| p[0]).sum::<f64>(), v.iter().map(|p| p[1]).fold(0.0, f64::max));
    if !(all > 0.0 && top > 0.0) { return Err("All sectors have the size 0, so there is nothing to see".into()) }
    let (mut items, mut texts, mut from) = (vec![], vec![], 0.0);
    let mut long = 0.0f64;
    for (k, p) in v.iter().enumerate() {
        let (a, b, r) = (from, from + TAU * p[0] / all, p[1] / top);
        from = b;
        let m = ((b - a) / TAU * 180.0).ceil().max(4.0) as usize;
        let mut l: Vec<P2> = (0..=m).map(|i| { let t = a + (b - a) * i as f64 / m as f64; [r * t.sin(), r * t.cos()] }).collect();
        if b - a < TAU - 1e-9 { l.push([0.0; 2]) }
        items.push(Item::Area { style: Style::series(k % 8), loops: vec![l.clone()] });
        items.push(line(Paint::Surface, 1.5, 1.0, vec![l.iter().chain(l.first()).copied().collect()]));
        if let Some(n) = names.get(k).filter(|n| !n.is_empty() && *n != "None") {
            let (s, c) = (0.5 * (a + b)).sin_cos();
            if s.abs() > 0.2 { long = long.max(wide(n, 14.0)) }
            texts.push(text([r * s, r * c], n.clone(), if s > 0.2 { 1 } else if s < -0.2 { -1 } else { 0 }, Paint::Ink, [8.0 * s, -12.0 * c], 14.0));
        }
    }
    items.append(&mut texts);
    let unit = (PHONE[1] / 2.0 - 24.0).min(PHONE[0] / 2.0 - 10.0 - long).max(42.0);
    let (x, y) = (1.0 + (10.0 + long) / unit, 1.0 + 24.0 / unit);
    Ok(bare((-x, x), (-y, y), items, 1, &Chart::default(), "Every sector has the angle and the radius of its numbers", v.iter().enumerate().map(|(k, p)| format!("{}: angle {}, radius {}.", names.get(k).cloned().unwrap_or_else(|| format!("Part {}", k + 1)), number(p[0], 6), number(p[1], 6))).collect()))
}
/// Spectrogram: which frequencies a signal has, piece by piece. `rate` is how many values there are in a second.
pub(crate) fn spectrogram(v: &[f64], rate: Option<f64>, tint: Vec<crate::color::Rgb>) -> Result<Scene, String> {
    let n = v.len();
    if n < 16 { return Err("A spectrogram needs at least 16 values".into()) }
    if n > 2_000_000 { return Err("At most two million values can be worked through for one picture".into()) }
    if v.iter().any(|x| !x.is_finite()) { return Err("Every value of a signal must be a finite number".into()) }
    // Pieces about as long as there are of them, each a power of two, and overlapping by two thirds or more
    let size = (2.0 * (n as f64).sqrt()).log2().round().clamp(3.0, 12.0).exp2() as usize;
    let step = (size / 4).max((n - size.min(n)) / 600 + 1);
    let size = size.min(n.next_power_of_two() / if n.is_power_of_two() { 1 } else { 2 });
    let nx = (n - size) / step + 1;
    let ny = size / 2 + 1;
    let hann: Vec<f64> = (0..size).map(|k| 0.5 - 0.5 * (TAU * (k as f64 + 0.5) / size as f64).cos()).collect();
    let norm = 2.0 / hann.iter().sum::<f64>();
    let mut out = vec![0f32; nx * ny];
    let mean = v.iter().sum::<f64>() / n as f64;
    for i in 0..nx {
        let mut re: Vec<f64> = (0..size).map(|k| (v[i * step + k] - mean) * hann[k]).collect();
        let mut im = vec![0.0; size];
        fourier(&mut re, &mut im);
        for j in 0..ny { out[j * nx + i] = (norm * re[j].hypot(im[j])) as f32 }
    }
    let top = out.iter().copied().fold(0.0f32, f32::max) as f64;
    if !(top > 0.0) { return Err("This signal is the same everywhere, so it has no frequencies".into()) }
    let per = rate.unwrap_or(1.0);
    let half = 0.5 * step as f64 / per;
    let mid = |i: usize| (i * step) as f64 / per + 0.5 * size as f64 / per;
    let df = per / size as f64;
    let rect = [mid(0) - half, mid(nx - 1) + half, -0.5 * df, (ny as f64 - 0.5) * df];
    let items = vec![Item::Raster { nx, ny, rect, v: out, lo: 0.0, hi: top, diverging: false, levels: vec![], tint, cells: true }];
    let (x, y) = (AxisSpec { label: if rate.is_some() { "seconds".into() } else { "place in the list".into() }, ..AxisSpec::new(rect[0], rect[1]) }, AxisSpec { label: if rate.is_some() { "hertz".into() } else { "waves for each value".into() }, ..AxisSpec::new(0.0, rect[3]) });
    let notes = vec![format!("Pieces of {size} values, each {step} after the last, weighted after Hann. The colour is the height of the wave; the mean {} is taken away first.", number(mean, 4))];
    let mut s = finish(x, y, items, 1, &Chart::default(), "Every column is the Fourier transform of one piece of the signal", notes);
    s.status.grade = Grade::Estimate;
    Ok(s)
}
/// Cooley and Tukey, in place, for a power of two.
fn fourier(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    if bits == 0 { return }
    for i in 0..n { let j = i.reverse_bits() >> (usize::BITS - bits); if i < j { re.swap(i, j); im.swap(i, j) } }
    let mut m = 2;
    while m <= n {
        for k in 0..m / 2 {
            let (s, c) = (-TAU * k as f64 / m as f64).sin_cos();
            for i in (k..n).step_by(m) {
                let j = i + m / 2;
                let (a, b) = (re[j] * c - im[j] * s, re[j] * s + im[j] * c);
                (re[j], im[j]) = (re[i] - a, im[i] - b);
                re[i] += a;
                im[i] += b;
            }
        }
        m *= 2;
    }
}

// ---------- the number line ----------
/// One row: single points, and stretches with their ends and whether these belong to it.
#[derive(Default, Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub points: Vec<f64>,
    pub parts: Vec<(f64, f64, bool, bool)>,
    pub name: String,
}
/// Where a condition on `x` holds in a window. The second is whether every border was proved, the third the names of the borders.
#[allow(clippy::type_complexity)]
pub(crate) fn holds(c: &Expr, x: &Expr, window: Option<(f64, f64)>, aid: &Aid) -> Result<(Row, (f64, f64), bool, Vec<(f64, String)>), String> {
    use crate::study::Func;
    // Every comparison says something about the sign of a difference
    struct Atom { f: Func, zeros: Vec<f64> }
    enum Tree { All(Vec<Tree>), Any(Vec<Tree>), Not(Box<Tree>), Sign(usize, fn(f64) -> bool), Is(bool) }
    fn read(e: &Expr, x: &Expr, aid: &Aid, v: &mut Vec<Func>) -> Result<Tree, String> {
        let each = |a: &[Expr], v: &mut Vec<Func>| a.iter().map(|e| read(e, x, aid, v)).collect::<Result<Vec<_>, _>>();
        let rel = |h: &str| -> Option<fn(f64) -> bool> { Some(match h { "Less" => |s| s < 0.0, "LessEqual" => |s| s <= 0.0, "Greater" => |s| s > 0.0, "GreaterEqual" => |s| s >= 0.0, "Equal" => |s| s == 0.0, "Unequal" => |s| s != 0.0, _ => return None }) };
        let mut pair = |a: &Expr, b: &Expr, f: fn(f64) -> bool| -> Result<Tree, String> { v.push(Func::new(&Expr::call("Subtract", vec![a.clone(), b.clone()]), x, aid)?); Ok(Tree::Sign(v.len() - 1, f)) };
        let a = e.args();
        Ok(match e.head_name() {
            Some("And") => Tree::All(each(a, v)?),
            Some("Or") => Tree::Any(each(a, v)?),
            Some("Not") if a.len() == 1 => Tree::Not(Box::new(read(&a[0], x, aid, v)?)),
            Some("Inequality") => Tree::All(a.windows(3).step_by(2).map(|w| pair(&w[0], &w[2], w[1].as_sym().and_then(|s| rel(s.name())).ok_or_else(|| format!("{e} is no condition that a number line can show"))?)).collect::<Result<_, _>>()?),
            Some("Element") if matches!(a, [y, d] if y == x && d.is_sym("Reals")) => Tree::Is(true),
            Some("Between") => match a { [y, r] => match r.args_of("List") { Some([lo, hi]) => { let (p, q) = (pair(lo, y, |s| s <= 0.0)?, pair(y, hi, |s| s <= 0.0)?); Tree::All(vec![p, q]) } _ => return Err(format!("{e} is no condition that a number line can show")) }, _ => return Err(format!("{e} is no condition that a number line can show")) },
            Some(h) if rel(h).is_some() && a.len() > 1 => { let f = rel(h).unwrap(); Tree::All(a.windows(2).map(|w| pair(&w[0], &w[1], f)).collect::<Result<_, _>>()?) }
            _ if e.is_sym("True") => Tree::Is(true),
            _ if e.is_sym("False") => Tree::Is(false),
            _ => return Err(format!("{e} is no condition that a number line can show. Write one such as x^2 < 9 && x > -1")),
        })
    }
    fn at(t: &Tree, s: &[f64]) -> Option<bool> {
        Some(match t {
            Tree::Is(b) => *b,
            // Where a side has no value the comparison does not hold, and neither does its opposite
            Tree::Sign(k, f) => { if s[*k].is_nan() { return None } f(s[*k]) }
            Tree::Not(t) => !at(t, s)?,
            Tree::All(v) => { let r: Vec<Option<bool>> = v.iter().map(|t| at(t, s)).collect(); if r.contains(&Some(false)) { false } else if r.contains(&None) { return None } else { true } }
            Tree::Any(v) => { let r: Vec<Option<bool>> = v.iter().map(|t| at(t, s)).collect(); if r.contains(&Some(true)) { true } else if r.contains(&None) { return None } else { false } }
        })
    }
    let mut fs = vec![];
    let tree = read(c, x, aid, &mut fs)?;
    let mut atoms: Vec<Atom> = fs.into_iter().map(|f| Atom { f, zeros: vec![] }).collect();
    let mut sure = true;
    let mut names: Vec<(f64, String)> = vec![];
    let mut find = |atoms: &mut Vec<Atom>, r: (f64, f64)| -> Vec<f64> {
        let mut all = vec![];
        names.clear();
        sure = true;
        for a in atoms.iter_mut() {
            let (z, ok, _) = a.f.zeros(0, r.0, r.1, 40_000);
            sure &= ok;
            a.zeros = z.iter().map(|z| z.at.mid()).collect();
            for z in &z { if let Some(n) = &z.at.name { names.push((z.at.mid(), n.clone())) } }
            all.extend(&a.zeros);
            let (b, _, k) = a.f.breaks(r.0, r.1, 40_000);
            sure &= k;
            all.extend(b.iter().map(|b| b.at.mid()));
        }
        all.sort_by(f64::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() <= 1e-9 * (1.0 + a.abs()));
        all
    };
    let (w, mut cuts) = match window {
        Some(w) => (w, find(&mut atoms, w)),
        None => {
            let mut r = (-50.0, 50.0);
            let mut v = find(&mut atoms, r);
            if v.len() > 14 { r = (-10.0, 10.0); v = find(&mut atoms, r) }
            if v.is_empty() { r = (-1e4, 1e4); v = find(&mut atoms, r) }
            if v.is_empty() || v.len() > 40 { ((-5.0, 5.0), if v.is_empty() { v } else { find(&mut atoms, (-5.0, 5.0)) }) }
            else if r.0 == -10.0 { (r, v) }
            else {
                let (a, b) = (v[0].min(0.0), v[v.len() - 1].max(0.0));
                let (a, b) = if v[0] > 20.0 || v[v.len() - 1] < -20.0 { (v[0], v[v.len() - 1]) } else { (a, b) };
                let m = (0.3 * (b - a)).max(1.0);
                ((a - m, b + m), v)
            }
        }
    };
    cuts.retain(|c| *c > w.0 - 1e-12 && *c < w.1 + 1e-12);
    let sign = |atoms: &[Atom], v: f64, on: bool| atoms.iter().map(|a| if on && a.zeros.iter().any(|z| (z - v).abs() <= 1e-9 * (1.0 + v.abs())) { 0.0 } else { a.f.at(v) }).collect::<Vec<f64>>();
    let mut row = Row::default();
    let mut edges = vec![w.0];
    edges.extend(cuts.iter().filter(|c| **c > w.0 && **c < w.1));
    edges.push(w.1);
    let on = |v: f64| at(&tree, &sign(&atoms, v, true)) == Some(true);
    for e in edges.windows(2) {
        // Three places in between, so that a border that was missed is seen
        let t: Vec<bool> = [0.31, 0.5, 0.77].map(|k| at(&tree, &sign(&atoms, e[0] + k * (e[1] - e[0]), false)) == Some(true)).into();
        if t[0] != t[1] || t[1] != t[2] { return Err("Where this holds could not be told apart from where it does not; try a smaller range".into()) }
        let (a, b) = (on(e[0]), on(e[1]));
        if t[1] {
            // Two stretches that meet at a point which belongs to both are one
            match row.parts.last_mut() { Some(p) if p.1 == e[0] && p.3 && a => (p.1, p.3) = (e[1], b), _ => row.parts.push((e[0], e[1], a, b)) }
        }
    }
    for c in &cuts { if on(*c) && !row.parts.iter().any(|p| *c >= p.0 && *c <= p.1) { row.points.push(*c) } }
    Ok((row, w, sure, names))
}
pub(crate) fn number_line(rows: Vec<Row>, w: (f64, f64), sure: bool, names: &[(f64, String)], c: &Chart, infinite: bool) -> Result<Scene, String> {
    let n = rows.len();
    if n == 0 || n > 8 { return Err("A number line shows between one and eight rows".into()) }
    let (mut items, mut tags) = (vec![], vec![]);
    let e = 1e-9 * (w.1 - w.0);
    let mut said: Vec<String> = vec![];
    for (k, r) in rows.iter().enumerate() {
        let y = (n - k) as f64;
        let (mut full, mut open, mut lines) = (vec![], vec![], vec![]);
        for (a, b, i, j) in &r.parts {
            let (left, right) = (infinite && *a <= w.0 + e, infinite && *b >= w.1 - e);
            lines.push(vec![[*a, y], [*b, y]]);
            if left { items.push(Item::Arrow { style: Style { width: 4.0, ..Style::series(k) }, path: vec![[a + 0.05 * (b - a), y], [a + 0.012 * (w.1 - w.0), y]] }) } else if *i { full.push([*a, y]) } else { open.push([*a, y]) }
            if right { items.push(Item::Arrow { style: Style { width: 4.0, ..Style::series(k) }, path: vec![[b - 0.05 * (b - a), y], [b - 0.012 * (w.1 - w.0), y]] }) } else if *j { full.push([*b, y]) } else { open.push([*b, y]) }
        }
        full.extend(r.points.iter().map(|p| [*p, y]));
        items.push(Item::Lines { style: Style { width: 4.0, ..Style::series(k) }, paths: lines });
        let say = |p: &P2| names.iter().find(|m| (m.0 - p[0]).abs() <= 1e-9 * (1.0 + p[0].abs())).map_or_else(|| number(p[0], 5), |m| m.1.clone());
        for (v, o) in [(full, false), (open, true)] {
            if v.is_empty() { continue }
            for p in v.iter().take(12) { tags.push(Tag { side: Some([0, -1]), ..Tag::new(say(p), vec![*p]) }); said.push(say(p)) }
            items.push(Item::Dots { style: Style::series(k), labels: v.iter().map(say).collect(), pts: v, open: o, size: 5.5, rows: vec![] });
        }
    }
    let mut notes = vec![];
    if items.iter().any(|i| matches!(i, Item::Dots { open: true, .. })) { notes.push("A hollow dot does not belong to the set; a full one does.".into()) }
    if rows.iter().any(|r| r.parts.is_empty() && r.points.is_empty()) { notes.push("No number of this window belongs to a row that is empty.".into()) }
    let c = Chart { names: if c.names.is_empty() { rows.iter().map(|r| r.name.clone()).collect() } else { c.names.clone() }, ..c.clone() };
    let mut s = finish(AxisSpec::new(w.0, w.1), AxisSpec::new(0.3, n as f64 + 0.7), items, n, &c, if sure { "Every border was found and proved with interval arithmetic" } else { "The borders were found by sampling, so a short stretch could be missed" }, notes);
    s.status.grade = if sure { Grade::Rigorous } else { Grade::Estimate };
    if let View::Flat(f) = &mut s.view {
        (f.y.ticks, f.y.grid, f.dress.aspect, f.dress.cross) = (Some(vec![]), Some(vec![]), Some((0.09 + 0.09 * n as f64).max(0.2)), [None; 2]);
        place(f, tags);
    }
    Ok(s)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_transform_finds_a_wave() {
        let n = 64;
        let (mut re, mut im): (Vec<f64>, Vec<f64>) = ((0..n).map(|k| (TAU * 5.0 * k as f64 / n as f64).cos() + 0.5 * (TAU * 9.0 * k as f64 / n as f64).sin()).collect(), vec![0.0; n]);
        let direct: Vec<f64> = (0..n).map(|j| { let (a, b) = (0..n).fold((0.0, 0.0), |(a, b), k| { let t = -TAU * (j * k) as f64 / n as f64; (a + re[k] * t.cos(), b + re[k] * t.sin()) }); f64::hypot(a, b) }).collect();
        fourier(&mut re, &mut im);
        for j in 0..n { assert!((re[j].hypot(im[j]) - direct[j]).abs() < 1e-10) }
        assert!((re[5] - 32.0).abs() < 1e-10 && (im[9] + 16.0).abs() < 1e-10);
    }
    fn on(c: &str, w: Option<(f64, f64)>) -> Row {
        holds(&quod_expr::parse(c).unwrap(), &Expr::sym("x"), w, &Aid::default()).unwrap_or_else(|e| panic!("{c}: {e}")).0
    }
    #[test]
    fn a_number_line_shows_where_a_condition_holds() {
        assert_eq!(on("x^2 < 9 && x > -1", None).parts, [(-1.0, 3.0, false, false)]);
        let r = on("x^2 >= 4 || x == 1", None);
        assert_eq!((r.points, r.parts.len(), r.parts[0].1, r.parts[0].3, r.parts[1].0, r.parts[1].2), (vec![1.0], 2, -2.0, true, 2.0, true));
        assert_eq!(on("x != 2", Some((0.0, 4.0))).parts, [(0.0, 2.0, true, false), (2.0, 4.0, false, true)]);
        assert_eq!(on("1/x < 1", Some((-3.0, 3.0))).parts, [(-3.0, 0.0, true, false), (1.0, 3.0, false, true)]);
        assert_eq!(on("Sqrt[x] >= 0 && x < 4", Some((-3.0, 5.0))).parts, [(0.0, 4.0, true, false)]);
        assert_eq!(on("(x - 1)^2 <= 0", None).points, [1.0]);
        assert_eq!(on("(x - 1)^2 >= 0", Some((0.0, 2.0))).parts, [(0.0, 2.0, true, true)]);
        assert_eq!(on("-1 < x <= 2", None).parts, [(-1.0, 2.0, false, true)]);
        assert_eq!(on("!(x < 1) && x < 3", None).parts, [(1.0, 3.0, true, false)]);
        assert_eq!(on("x^2 < -1", None), Row::default());
        assert_eq!(on("Sin[x] > 0", Some((0.0, 7.0))).parts.len(), 2);
    }
}
