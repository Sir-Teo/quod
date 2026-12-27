//! k-means: groups around centres so that the squares of the distances to them add up to as little as possible. Up to
//! twelve different points every division is counted, and on a line the best one is found without trying; there the answer
//! is the best there is. Elsewhere the way of Lloyd is taken from many starts, and may miss it.
use crate::base::*;
use quod_area::forms::figure;
use quod_area::tables::{Column, Table};
use quod_area::{draw::num, say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

/// Points that are equal are one with more weight: some best division never parts them.
struct Heap {
    x: Vec<Vec<f64>>,
    w: Vec<f64>,
    /// Of every point, which of these it is.
    of: Vec<usize>,
}
/// In an order that does not depend on that of the rows.
fn heap(x: &[Vec<f64>]) -> Heap {
    let by = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a.total_cmp(b)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal);
    let mut order: Vec<usize> = (0..x.len()).collect();
    order.sort_by(|a, b| by(&x[*a], &x[*b]));
    let mut h = Heap { x: vec![], w: vec![], of: vec![0; x.len()] };
    for k in order {
        // Minus zero is zero
        if h.x.last().is_some_and(|l: &Vec<f64>| l.iter().zip(&x[k]).all(|(a, b)| a == b)) { if let Some(w) = h.w.last_mut() { *w += 1.0 } } else { h.x.push(x[k].clone()); h.w.push(1.0); }
        h.of[k] = h.x.len() - 1;
    }
    h
}
fn square(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum()
}
struct Division {
    label: Vec<usize>,
    cost: f64,
    /// Another division is as good.
    tie: bool,
}
/// Every way to put the points into k groups, without those that are too dear already.
fn count_all(h: &Heap, k: usize, from: f64) -> Division {
    struct Search<'a> { h: &'a Heap, k: usize, label: Vec<usize>, mean: Vec<(f64, Vec<f64>)>, best: Division, eps: f64 }
    fn go(s: &mut Search, i: usize, used: usize, cost: f64) {
        let n = s.h.x.len();
        if cost > s.best.cost + s.eps || s.k - used > n - i { return }
        if i == n {
            if cost < s.best.cost - s.eps || s.best.label.is_empty() { s.best = Division { label: s.label.clone(), cost, tie: false } } else { s.best.tie = true }
            return;
        }
        for g in 0..(used + 1).min(s.k) {
            let (n, m) = s.mean[g].clone();
            let w = s.h.w[i];
            let more = if n > 0.0 { n * w / (n + w) * square(&m, &s.h.x[i]) } else { 0.0 };
            s.mean[g] = (n + w, m.iter().zip(&s.h.x[i]).map(|(m, x)| m + (x - m) * w / (n + w)).collect());
            s.label.push(g);
            go(s, i + 1, used.max(g + 1), cost + more);
            s.label.pop();
            s.mean[g] = (n, m);
        }
    }
    let d = h.x[0].len();
    let all = total(h);
    let mut s = Search { h, k, label: vec![], mean: vec![(0.0, vec![0.0; d]); k], best: Division { label: vec![], cost: from, tie: false }, eps: 1e-11 * all };
    go(&mut s, 0, 0, 0.0);
    s.best
}
/// The squares around the mean of all.
fn total(h: &Heap) -> f64 {
    let (_, c) = centres(h, &vec![0; h.x.len()], 1);
    h.x.iter().zip(&h.w).map(|(x, w)| w * square(x, &c[0])).sum()
}
/// On a line the groups are pieces of the sorted row, so the best k pieces follow from the best k - 1 of a shorter row.
fn on_a_line(h: &Heap, k: usize) -> Division {
    let n = h.x.len();
    let mean = centres(h, &vec![0; n], 1).1[0][0];
    let mut sums = vec![(0.0, 0.0, 0.0); n + 1];
    for i in 0..n {
        let (x, w, s) = (h.x[i][0] - mean, h.w[i], sums[i]);
        sums[i + 1] = (s.0 + w, s.1 + w * x, s.2 + w * x * x);
    }
    let cost = |i: usize, j: usize| { let (a, b) = (sums[i], sums[j]); (b.2 - a.2 - (b.1 - a.1).powi(2) / (b.0 - a.0)).max(0.0) };
    let eps = 1e-11 * cost(0, n);
    let mut best: Vec<f64> = (0..=n).map(|j| if j == 0 { 0.0 } else { cost(0, j) }).collect();
    let mut cut = vec![vec![(0usize, false); n + 1]; k + 1];
    for g in 2..=k {
        let mut next = vec![f64::INFINITY; n + 1];
        for j in g..=n {
            for i in g - 1..j {
                let c = best[i] + cost(i, j);
                if c < next[j] - eps { next[j] = c; cut[g][j] = (i, cut[g - 1][i].1); } else if c <= next[j] + eps { cut[g][j].1 = true; }
            }
        }
        best = next;
    }
    let (mut label, mut j) = (vec![0; n], n);
    for g in (1..=k).rev() {
        let i = if g > 1 { cut[g][j].0 } else { 0 };
        label[i..j].fill(g - 1);
        j = i;
    }
    Division { label, cost: best[n], tie: cut[k][n].1 }
}
fn centres(h: &Heap, label: &[usize], k: usize) -> (Vec<f64>, Vec<Vec<f64>>) {
    let d = h.x[0].len();
    let (mut n, mut c) = (vec![0.0; k], vec![vec![0.0; d]; k]);
    for (i, g) in label.iter().enumerate() {
        n[*g] += h.w[i];
        for j in 0..d { c[*g][j] += h.w[i] * h.x[i][j]; }
    }
    for g in 0..k { if n[g] > 0.0 { c[g].iter_mut().for_each(|x| *x /= n[g]) } }
    (n, c)
}
/// The nearest centre, the first of several, and whether there were several.
fn nearest(x: &[f64], c: &[Vec<f64>]) -> (usize, f64, bool) {
    let d: Vec<f64> = c.iter().map(|c| square(x, c)).collect();
    let k = (0..c.len()).min_by(|a, b| d[*a].total_cmp(&d[*b])).unwrap_or(0);
    (k, d[k], (0..c.len()).any(|j| j != k && d[j] <= d[k] * (1.0 + 1e-12)))
}
/// By turns: every point to its nearest centre, every centre to the middle of its points, until nothing changes.
fn lloyd(h: &Heap, mut c: Vec<Vec<f64>>) -> Division {
    let k = c.len();
    let mut label = vec![usize::MAX; h.x.len()];
    for _ in 0..1000 {
        let mut now: Vec<usize> = h.x.iter().map(|x| nearest(x, &c).0).collect();
        // A centre that lost all its points takes the one that is farthest from its own
        for g in 0..k {
            if !now.contains(&g) {
                let far = (0..now.len()).filter(|i| now.iter().filter(|l| **l == now[*i]).count() > 1).max_by(|a, b| square(&h.x[*a], &c[now[*a]]).total_cmp(&square(&h.x[*b], &c[now[*b]])));
                if let Some(i) = far { now[i] = g; }
            }
        }
        if now == label { break }
        label = now;
        c = centres(h, &label, k).1;
    }
    let cost = h.x.iter().zip(&h.w).zip(&label).map(|((x, w), g)| w * square(x, &c[*g])).sum();
    Division { label, cost, tie: false }
}
/// Starts that lie far apart: each next centre by chance, more likely the farther it is (Arthur and Vassilvitskii 2007).
fn start(h: &Heap, k: usize, r: &mut quod_area::Random) -> Vec<Vec<f64>> {
    let pick = |v: &[f64], at: f64| { let mut left = at * v.iter().sum::<f64>(); v.iter().position(|x| { left -= x; left < 0.0 }).or(v.iter().rposition(|x| *x > 0.0)).unwrap_or(0) };
    let mut c = vec![h.x[pick(&h.w, r.unit())].clone()];
    let mut d: Vec<f64> = h.x.iter().map(|x| square(x, &c[0])).collect();
    while c.len() < k {
        let w: Vec<f64> = d.iter().zip(&h.w).map(|(d, w)| d * w).collect();
        let next = h.x[pick(&w, r.unit())].clone();
        for (d, x) in d.iter_mut().zip(&h.x) { *d = d.min(square(x, &next)); }
        c.push(next);
    }
    c
}
enum Found { Best, Tried(usize, usize) }
/// The division, and how it was found. Its cost is taken anew from the definition, without what rounding adds on the way.
fn divide(cx: &mut Cx, h: &Heap, k: usize, runs: usize) -> R<(Division, Found)> {
    let (mut d, how) = search(cx, h, k, runs)?;
    let c = centres(h, &d.label, k).1;
    d.cost = h.x.iter().zip(&h.w).zip(&d.label).map(|((x, w), g)| w * square(x, &c[*g])).sum();
    Ok((d, how))
}
fn search(cx: &mut Cx, h: &Heap, k: usize, runs: usize) -> R<(Division, Found)> {
    let (n, d) = (h.x.len() as u64, h.x[0].len() as u64);
    if k == 1 || k == h.x.len() {
        let label: Vec<usize> = if k == 1 { vec![0; h.x.len()] } else { (0..k).collect() };
        return Ok((Division { label, cost: if k == 1 { total(h) } else { 0.0 }, tie: false }, Found::Best));
    }
    if d == 1 && n <= 2000 {
        cx.spend(k as u64 * n * n)?;
        return Ok((on_a_line(h, k), Found::Best));
    }
    if n <= 12 {
        cx.spend(200_000 * (d + 2))?;
        // What the way of Lloyd finds from points that lie far apart is a bound: whatever is dearer need not be looked at
        let mut c = vec![h.x[0].clone()];
        while c.len() < k {
            let off = |x: &[f64]| c.iter().map(|c| square(x, c)).fold(f64::INFINITY, f64::min);
            let far = (0..h.x.len()).max_by(|a, b| off(&h.x[*a]).total_cmp(&off(&h.x[*b]))).unwrap_or(0);
            c.push(h.x[far].clone());
        }
        let bound = lloyd(h, c).cost;
        return Ok((count_all(h, k, bound), Found::Best));
    }
    cx.spend(20 * runs as u64 * n * k as u64 * (d + 1))?;
    let mut r = cx.random("k-means")?;
    let all: Vec<Division> = (0..runs).map(|_| { let c = start(h, k, &mut r); lloyd(h, c) }).collect();
    let least = all.iter().map(|d| d.cost).fold(f64::INFINITY, f64::min);
    let same = all.iter().filter(|d| d.cost <= least * (1.0 + 1e-9)).count();
    cx.rests_on(Basis::Sampled);
    all.into_iter().find(|d| d.cost <= least * (1.0 + 1e-9)).map(|d| (d, Found::Tried(same, runs))).map_or_else(|| cx.refuse(No::Unsupported, "No start led to groups"), Ok)
}
/// How much nearer the points are to their own group than to the next one: from -1 to 1, the mean over all points.
pub fn silhouettes(d: &[Vec<f64>], label: &[usize], k: usize) -> Vec<f64> {
    let mut size = vec![0usize; k];
    label.iter().for_each(|g| size[*g] += 1);
    (0..label.len()).map(|i| {
        if size[label[i]] < 2 { return 0.0 }
        let mut sum = vec![0.0; k];
        label.iter().enumerate().for_each(|(j, g)| sum[*g] += d[i][j]);
        let own = sum[label[i]] / (size[label[i]] - 1) as f64;
        let other = (0..k).filter(|g| *g != label[i] && size[*g] > 0).map(|g| sum[g] / size[g] as f64).fold(f64::INFINITY, f64::min);
        if own.max(other) > 0.0 && other.is_finite() { (other - own) / own.max(other) } else { 0.0 }
    }).collect()
}
pub fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}
/// How the groups are numbered: by their centres, so that the order of the rows does not matter.
pub fn numbered(x: &[Vec<f64>], label: &[Option<usize>]) -> (Vec<Option<usize>>, Vec<Vec<f64>>) {
    let k = label.iter().flatten().max().map_or(0, |m| m + 1);
    let centre = |g: usize| { let v: Vec<&Vec<f64>> = x.iter().zip(label).filter(|p| *p.1 == Some(g)).map(|p| p.0).collect(); (0..x[0].len()).map(|j| v.iter().map(|x| x[j]).sum::<f64>() / v.len().max(1) as f64).collect::<Vec<f64>>() };
    let c: Vec<Vec<f64>> = (0..k).map(centre).collect();
    let mut order: Vec<usize> = (0..k).collect();
    order.sort_by(|a, b| c[*a].iter().zip(&c[*b]).map(|(a, b)| a.total_cmp(b)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
    let place = |g: usize| order.iter().position(|o| *o == g).unwrap_or(0);
    (label.iter().map(|g| g.map(place)).collect(), order.iter().map(|g| c[*g].clone()).collect())
}
fn few(v: &[String]) -> String {
    if v.len() > 12 { format!("{} and {} more", v[..10].join(", "), v.len() - 10) } else { v.join(", ") }
}
/// The answer of every method that makes groups, in one form. A point without a group has no label.
pub fn told(call: &str, a: &[Expr], p: &Points, label: &[Option<usize>], by: &str, more: Vec<Expr>) -> Out {
    let (label, centre) = numbered(&p.x, label);
    let k = centre.len();
    let of = |g: Option<usize>| (0..label.len()).filter(|i| label[*i] == g).collect::<Vec<_>>();
    let names = |v: &[usize]| v.iter().map(|i| p.who(*i)).collect::<Vec<_>>();
    let mut rows = vec![];
    for (g, c) in centre.iter().enumerate() {
        let v = of(Some(g));
        rows.push(rule(&format!("group {}", g + 1), s(format!("{} around {}: {}", many(v.len(), "point"), place(c), few(&names(&v))))));
    }
    let out = of(None);
    if !out.is_empty() { rows.push(rule("in no group", s(format!("{}: {}", many(out.len(), "point"), few(&names(&out)))))) }
    rows.extend(more);
    let short = if p.x.len() <= 14 { (0..k).map(|g| names(&of(Some(g))).join(", ")).collect::<Vec<_>>().join(" | ") } else { format!("with {} points", joined(&(0..k).map(|g| of(Some(g)).len().to_string()).collect::<Vec<_>>())) };
    let says = if k == 0 { format!("No group {by}: every point stands alone") } else { format!("{} {by}: {short}", many(k, "group")) };
    let hidden = vec![
        rule("Labels", list(label.iter().map(|g| Expr::from(g.map_or(0, |g| g as i64 + 1))).collect())),
        rule("Centres", list(centre.iter().map(|c| if let [x] = c[..] { real(x) } else { list(c.iter().map(|x| real(*x)).collect()) }).collect())),
        rule("Sizes", list((0..k).map(|g| Expr::from(of(Some(g)).len() as i64)).collect())),
    ];
    findings(call, a, says, rows, hidden)
}
fn percent(x: f64) -> String {
    format!("{} %", figure(100.0 * x))
}
/// `KMeans[data, k, Scale, Start, Runs]`
pub fn kmeans(cx: &mut Cx, a: &[Expr]) -> R {
    let p = points(cx, &a[0])?;
    let x = scaled(cx, &p, &a[2]);
    let h = heap(&x);
    let different = h.x.len();
    let given = if a[3].is_sym("Automatic") { None } else { Some(starts(cx, &a[3], &p)?) };
    let runs = match a[4].as_i64() { Some(r) if (1..=1000).contains(&r) => r as usize, _ => return cx.refuse(No::Input, "Runs is how often it begins anew, from 1 to 1000") };
    let k = match (a[1].as_i64(), &given) {
        (Some(k), Some(g)) if k != g.len() as i64 => return cx.refuse(No::Input, say!("{k} groups need {k} centres to start from, and there are {n}", k, n = g.len())),
        (_, Some(g)) => g.len(),
        (Some(k), _) if k >= 1 => k as usize,
        (Some(_), _) => return cx.refuse(No::Input, "There has to be at least one group"),
        _ => {
            if different < 3 { return cx.refuse(No::Input, "For fewer than three different points nobody can say how many groups there are. Name the number, as in KMeans[data, 2]") }
            let c = choices(cx, &p, &x, &h, 8, runs)?;
            let best = c.iter().skip(1).max_by(|a, b| a.2.total_cmp(&b.2).then(b.0.cmp(&a.0))).map_or(2, |c| c.0);
            cx.note(say!("Nobody said how many groups. {k} has the largest mean silhouette, which says how well points sit in their own group. Other numbers are possible: see how many groups below", k = best));
            best
        }
    };
    if k > different { return cx.refuse(No::Input, if different == 1 { say!("All points are the same, so there is only one group") } else { say!("{k} groups are more than the {n} different points", k, n = different) }) }
    let (d, how) = match given {
        Some(c) if a[2].as_str() == Some("None") => {
            cx.spend(effort(&[1000, h.x.len(), k, p.wide() + 1]))?;
            cx.rests_on(Basis::Sampled);
            (lloyd(&h, c), None)
        }
        Some(_) => return cx.refuse(No::Unsupported, "Centres to start from go with columns that are not scaled"),
        None => { let (d, how) = divide(cx, &h, k, runs)?; (d, Some(how)) }
    };
    match how {
        None => cx.note("It went by turns from the centres that were given until nothing changed. Other starts may end elsewhere, also at something better"),
        Some(Found::Best) if h.x.len() > 1 && k > 1 && k < different => cx.note(if p.wide() == 1 { "No other division has a smaller sum of squares: on a line the best one can be found without trying" } else { "No other division has a smaller sum of squares: all of them were counted" }),
        Some(Found::Best) => {}
        Some(Found::Tried(same, runs)) => cx.note(say!("The smallest sum of squares of {runs} starts chosen by chance; {same} of them ended there. A better division is possible", runs, same)),
    }
    if d.tie { cx.note("At least one other division is exactly as good, so these groups are one choice of several") }
    let label: Vec<Option<usize>> = h.of.iter().map(|i| Some(d.label[*i])).collect();
    let all = total(&h);
    let mut more = vec![rule("sum of squares within", real(d.cost))];
    if all > 0.0 && k > 1 { more.push(rule("spread between the groups", s(percent(1.0 - d.cost / all)))) }
    let plain: Vec<usize> = label.iter().map(|g| g.unwrap_or(0)).collect();
    if k > 1 && x.len() <= 2000 {
        let m = table(cx, &x, "Euclidean")?;
        more.push(rule("mean silhouette", real(mean(&silhouettes(&m, &plain, k)))));
    }
    Ok(told("KMeans", a, &p, &label, "by k-means", more))
}
fn starts(cx: &mut Cx, e: &Expr, p: &Points) -> R<Vec<Vec<f64>>> {
    let one = |e: &Expr| if e.is_list() { (0..e.len()).map(|k| num(&e.at(k)?)).collect::<Option<Vec<f64>>>() } else { num(e).map(|x| vec![x]) };
    match (0..if e.is_list() { e.len() } else { 0 }).map(|k| one(&e.at(k)?)).collect::<Option<Vec<_>>>() {
        Some(c) if !c.is_empty() && c.iter().all(|c| c.len() == p.wide()) => Ok(c),
        _ => cx.refuse(No::Input, "The centres to start from are points like the others, as in Start -> {{1, 1}, {5, 7}}"),
    }
}
/// For every number of groups: the sum of squares and the mean silhouette.
fn choices(cx: &mut Cx, p: &Points, x: &[Vec<f64>], h: &Heap, most: usize, runs: usize) -> R<Vec<(usize, f64, f64)>> {
    if p.x.len() > 2000 { return cx.refuse(No::Unsupported, "To compare numbers of groups every point is held against every other one, which goes up to 2000 points") }
    let m = table(cx, x, "Euclidean")?;
    let mut out = vec![];
    for k in 1..=most.min(h.x.len()) {
        let d = divide(cx, h, k, runs)?.0;
        let label: Vec<usize> = h.of.iter().map(|i| d.label[*i]).collect();
        out.push((k, d.cost, if k > 1 { mean(&silhouettes(&m, &label, k)) } else { 0.0 }));
    }
    Ok(out)
}
/// `KMeansChoices[data, most, Scale]`
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let p = points(cx, &a[0])?;
    let x = scaled(cx, &p, &a[2]);
    let h = heap(&x);
    let most = match a[1].as_i64() { Some(m) if (2..=20).contains(&m) => m as usize, _ => return cx.refuse(No::Input, "The largest number of groups to try is from 2 to 20") };
    if h.x.len() < 3 { return cx.refuse(No::Input, "This needs at least three different points") }
    let c = choices(cx, &p, &x, &h, most, 20)?;
    if let Some(b) = c.iter().skip(1).max_by(|a, b| a.2.total_cmp(&b.2).then(b.0.cmp(&a.0))) { cx.note(say!("The silhouette is largest for {k} groups. The sum of squares always falls with more groups, so look for the place where it falls much less than before: the elbow", k = b.0)) }
    let t = Table::new(vec![
        Column { name: "groups".into(), kind: "number", unit: String::new(), values: Expr::ints(c.iter().map(|c| c.0 as i64).collect()), gaps: vec![] },
        Column::floats("sum of squares within", "", c.iter().map(|c| num(&real(c.1)).unwrap_or(c.1)).collect()),
        Column::floats("mean silhouette", "", c.iter().map(|c| if c.0 > 1 { c.2 } else { f64::NAN }).collect()),
    ]);
    Ok(Out::Done(t.expr(cx)?))
}
/// `HowManyGroups[data]`
pub fn how_many(cx: &mut Cx, a: &[Expr]) -> R {
    let p = points(cx, &a[0])?;
    let x = scaled(cx, &p, &a[1]);
    let h = heap(&x);
    if h.x.len() < 3 { return cx.refuse(No::Input, "This needs at least three different points") }
    let c = choices(cx, &p, &x, &h, 8, 20)?;
    let mut v: Vec<_> = c.iter().skip(1).collect();
    v.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    let (best, next) = (v[0], v.get(1));
    let says = format!("{} groups fit best by the silhouette, which is {}{}", best.0, figure(best.2), next.map_or(String::new(), |n| format!("; next come {} with {}", n.0, figure(n.2))));
    cx.note("The silhouette says how much nearer points are to their own group than to the next one. It cannot say that there are no groups at all, and it favours round ones");
    cx.note("The sum of squares always falls with more groups. The elbow is where it falls much less than before");
    Ok(findings("HowManyGroups", a, says, vec![rule("groups", Expr::from(best.0 as i64)), rule("mean silhouette", real(best.2))], vec![]))
}
/// `KMeansSteps[data, start]`: the turns as they are written in an exercise.
pub fn steps(cx: &mut Cx, a: &[Expr]) -> R {
    let p = points(cx, &a[0])?;
    let mut c = starts(cx, &a[1], &p)?;
    let k = c.len();
    if p.x.len() > 60 || k > 6 { return cx.refuse(No::Unsupported, "The turns are written out for at most 60 points and 6 groups. KMeans gives the end") }
    let (mut rows, mut label, mut tie) = (vec![vec![]; 2 * k + 1], vec![], false);
    for turn in 1..=100 {
        let near: Vec<_> = p.x.iter().map(|x| nearest(x, &c)).collect();
        tie |= near.iter().any(|n| n.2);
        let now: Vec<usize> = near.iter().map(|n| n.0).collect();
        let same = now == label;
        rows[0].push(Expr::from(turn));
        for g in 0..k {
            let v: Vec<usize> = (0..now.len()).filter(|i| now[*i] == g).collect();
            rows[1 + g].push(s(place(&c[g])));
            rows[1 + k + g].push(s(if v.is_empty() { "nobody".into() } else { v.iter().map(|i| p.who(*i)).collect::<Vec<_>>().join(", ") }));
            // A centre without points stays where it is
            if !v.is_empty() { c[g] = (0..p.wide()).map(|j| v.iter().map(|i| p.x[*i][j]).sum::<f64>() / v.len() as f64).collect(); }
        }
        label = now;
        if same { cx.note(say!("In turn {turn} nobody changes the group, so this is the end. Then each centre is the mean of its group", turn)); break }
    }
    if tie { cx.note("A point was equally far from two centres and went to the first of them") }
    let names = std::iter::once("turn".to_string()).chain((1..=k).map(|g| format!("centre {g}"))).chain((1..=k).map(|g| format!("nearest to {g}")));
    let mut columns = vec![];
    for (n, r) in names.zip(rows) { columns.push(Column::of(cx, &n, &list(r))?) }
    Ok(Out::Done(Table::new(columns).expr(cx)?))
}
/// `SumOfSquaresWithin[{{1, 2, 3}, {10, 12}}]`: for each group and column, the squares less the square of the sum by the size.
pub fn within(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(100 * a[0].size())?;
    let c = |h: &str, v: Vec<Expr>| Expr::call(h, v);
    let (mut sum, mut centres) = (vec![], vec![]);
    for g in (0..a[0].len()).filter_map(|k| a[0].at(k)) {
        let p: Vec<Expr> = (0..g.len()).filter_map(|k| g.at(k)).map(|p| if p.is_list() { p } else { list(vec![p]) }).collect();
        let mut centre = vec![];
        for j in 0..p[0].len() {
            let x: Vec<Expr> = p.iter().filter_map(|p| p.at(j)).collect();
            let all = c("Plus", x.clone());
            let part = c("Power", vec![Expr::from(x.len() as i64), Expr::from(-1)]);
            centre.push(num(&cx.value(&c("Times", vec![all.clone(), part.clone()]))?).unwrap_or(f64::NAN));
            sum.extend(x.into_iter().map(|x| c("Power", vec![x, Expr::from(2)])));
            sum.push(c("Times", vec![Expr::from(-1), c("Power", vec![all, Expr::from(2)]), part]));
        }
        centres.push(place(&centre));
    }
    cx.note(say!("The centres of the groups are {c}. The squares of the distances to them are added up", c = joined(&centres)));
    Ok(Out::Eval(c("Plus", sum)))
}
/// `SilhouetteScore[data, labels]`
pub fn silhouette(cx: &mut Cx, a: &[Expr]) -> R {
    let p = points(cx, &a[0])?;
    let (label, k) = crate::quality::classes(&a[1]);
    if label.len() != p.x.len() { return cx.refuse(No::Input, say!("There are {n} points and {m} labels", n = p.x.len(), m = label.len())) }
    if k.len() < 2 || k.len() >= label.len() { return cx.refuse(No::Undefined, "The silhouette compares groups, so it needs at least two of them, and fewer than there are points") }
    let x = scaled(cx, &p, &s("None"));
    let m = table(cx, &x, "Euclidean")?;
    Ok(Out::Done(real(mean(&silhouettes(&m, &label, k.len())))))
}
