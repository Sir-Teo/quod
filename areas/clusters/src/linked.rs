//! Trees of clusters: the two nearest groups are joined, again and again, until one is left.
use crate::base::*;
use crate::kmeans::told;
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::{draw::num, say, Cx, No, Out, R};
use quod_expr::Expr;

/// Name, words for it, and how far two groups are apart by it.
pub const LINKAGES: &[(&str, &str, &str)] = &[
    ("Single", "single|single link|single linkage|nearest|minimum", "the distance of their two nearest points"),
    ("Complete", "complete|complete link|complete linkage|farthest|maximum", "the distance of their two farthest points"),
    ("Average", "average|average link|average linkage|upgma|mean", "the mean of all distances from one to the other"),
    ("Ward", "ward|ward's|wards|ward linkage", "how much the sum of squares grows when they are joined, as a distance: the root of twice the growth"),
];
pub fn is_linkage(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| LINKAGES.iter().any(|d| d.0 == t))
}
struct Join { a: usize, b: usize, far: f64, size: usize }
pub struct Tree { joins: Vec<Join>, tie: bool }
/// By the formulas of Lance and Williams (1967): how far a third group is from two that were just joined.
fn grow(mut d: Vec<Vec<f64>>, how: &str) -> Tree {
    let n = d.len();
    let ward = how == "Ward";
    if ward { d.iter_mut().flatten().for_each(|x| *x *= *x) }
    // Which group stands in a row, how many points it has, and its first point: of equal distances the pair that begins first
    let mut id: Vec<Option<usize>> = (0..n).map(Some).collect();
    let mut size = vec![1usize; n];
    let mut t = Tree { joins: vec![], tie: false };
    for step in 0..n - 1 {
        let (mut best, mut same) = ((f64::INFINITY, 0, 0), false);
        for i in (0..n).filter(|i| id[*i].is_some()) {
            for j in (i + 1..n).filter(|j| id[*j].is_some()) {
                let x = d[i][j];
                if x < best.0 * (1.0 - 1e-12) || best.0 == f64::INFINITY { best = (x, i, j); same = false } else if x <= best.0 * (1.0 + 1e-12) { same = true }
            }
        }
        let (x, i, j) = best;
        t.tie |= same;
        let (a, b) = (size[i] as f64, size[j] as f64);
        for k in (0..n).filter(|k| id[*k].is_some() && *k != i && *k != j) {
            let (p, q, c) = (d[i][k], d[j][k], size[k] as f64);
            let new = match how { "Single" => p.min(q), "Complete" => p.max(q), "Average" => (a * p + b * q) / (a + b), _ => ((a + c) * p + (b + c) * q - c * x) / (a + b + c) };
            (d[i][k], d[k][i]) = (new, new);
        }
        let (one, two) = (id[i].unwrap_or(0), id[j].unwrap_or(0));
        size[i] += size[j];
        t.joins.push(Join { a: one.min(two), b: one.max(two), far: if ward { x.max(0.0).sqrt() } else { x }, size: size[i] });
        id[i] = Some(n + step);
        id[j] = None;
    }
    t
}
/// The points in the order in which they stand under the tree, so that no line crosses another.
fn leaves(t: &Tree, n: usize) -> Vec<usize> {
    let (mut out, mut open) = (vec![], vec![n + t.joins.len() - 1]);
    while let Some(k) = open.pop() {
        if k < n { out.push(k) } else { let j = &t.joins[k - n]; open.extend([j.b, j.a]) }
    }
    out
}
fn cut(t: &Tree, n: usize, k: usize) -> Vec<Option<usize>> {
    let mut of: Vec<usize> = (0..n).collect();
    for (s, j) in t.joins[..n - k].iter().enumerate() {
        of.iter_mut().filter(|g| **g == j.a || **g == j.b).for_each(|g| *g = n + s);
    }
    let mut names = of.clone();
    names.sort_unstable();
    names.dedup();
    of.iter().map(|g| names.binary_search(g).ok()).collect()
}
struct Asked { p: Points, t: Tree }
/// `[data, ..., Linkage, DistanceFunction, Scale]`: the last three stand at the end of every call.
fn build(cx: &mut Cx, a: &[Expr]) -> R<Asked> {
    let [data, .., link, how, scale] = a else { return cx.refuse(No::Input, "This needs points") };
    let (link, how) = (link.as_str().unwrap_or("Average"), how.as_str().unwrap_or("Euclidean"));
    let p = points(cx, data)?;
    let n = p.x.len();
    if n > 400 { return cx.refuse(No::Unsupported, "A tree is made for at most 400 points, because all pairs are looked through at every step. KMeans takes many more") }
    if link == "Ward" && how != "Euclidean" { return cx.refuse(No::Input, "Ward's linkage counts squares around means, which only the Euclidean distance has. Take Average, Single or Complete with another distance") }
    let x = scaled(cx, &p, scale);
    let d = table(cx, &x, how)?;
    cx.spend((n * n * n) as u64)?;
    let t = grow(d, link);
    about(cx, link, &t);
    Ok(Asked { p, t })
}
fn about(cx: &mut Cx, link: &str, t: &Tree) {
    if let Some(l) = LINKAGES.iter().find(|l| l.0 == link) { cx.note(say!("Linkage {name}: two groups are as far apart as {what}", name = l.0, what = l.2)) }
    if t.tie { cx.note("At some step two pairs were equally near, and the one that stands first in the data was joined first. Another order can give another tree") }
}
fn answer(link: &str, call: &str, a: &[Expr], who: &dyn Fn(usize) -> String, n: usize, t: &Tree) -> Out {
    let name = |k: usize| if k < n { who(k) } else { format!("[{}]", k - n + 1) };
    let mut rows: Vec<Expr> = t.joins.iter().enumerate().take(if n > 25 { 0 } else { 25 }).map(|(k, j)| rule(&format!("[{}]", k + 1), s(format!("{} + {} at {}, {}", name(j.a), name(j.b), figure(j.far), many(j.size, "point"))))).collect();
    if n > 25 { rows.push(rule("steps", Expr::from(t.joins.len() as i64))) }
    rows.push(rule("height of the tree", real(t.joins.last().map_or(0.0, |j| j.far))));
    let first = &t.joins[0];
    let says = format!("By {} linkage the tree joins {} and {} first, at a distance of {}, and everything at {}", link, who(first.a), who(first.b), figure(first.far), figure(t.joins.last().map_or(0.0, |j| j.far)));
    let merges = t.joins.iter().map(|j| list(vec![Expr::from(j.a as i64 + 1), Expr::from(j.b as i64 + 1), real(j.far), Expr::from(j.size as i64)])).collect();
    findings(call, a, says, rows, vec![rule("Merges", list(merges)), rule("Order", list(leaves(t, n).into_iter().map(|k| Expr::from(k as i64 + 1)).collect()))])
}
/// `ClusterTree[data, Linkage, DistanceFunction, Scale]`
pub fn tree(cx: &mut Cx, a: &[Expr]) -> R {
    let q = build(cx, a)?;
    Ok(answer(a[1].as_str().unwrap_or(""), "ClusterTree", a, &|k| q.p.who(k), q.p.x.len(), &q.t))
}
/// `HierarchicalClusters[data, k, Linkage, DistanceFunction, Scale]`
pub fn groups(cx: &mut Cx, a: &[Expr]) -> R {
    let q = build(cx, a)?;
    let n = q.p.x.len();
    let k = match a[1].as_i64() { Some(k) if (1..=n as i64).contains(&k) => k as usize, _ => return cx.refuse(No::Input, say!("The number of groups is from 1 to {n}, the number of points", n)) };
    let label = cut(&q.t, n, k);
    let mut more = vec![];
    if k > 1 { more.push(rule("they would be joined at", real(q.t.joins[n - k].far))) }
    if k < n { more.push(rule("the last step before was at", real(q.t.joins[n - k - 1].far))) }
    if k > 1 && k < n && q.t.joins[n - k].far <= q.t.joins[n - k - 1].far * (1.0 + 1e-12) { cx.note("The step that was left out is no longer than the last one that was made, so this number of groups cuts through a tie") }
    Ok(told("HierarchicalClusters", a, &q.p, &label, "by a tree of clusters", more))
}
/// A square table of distances, as many exercises give it.
fn given(cx: &mut Cx, e: &Expr) -> R<Vec<Vec<f64>>> {
    let n = e.len();
    let m = (0..n).map(|i| { let r = e.at(i)?; (r.len() == n).then(|| (0..n).map(|j| num(&r.at(j)?)).collect::<Option<Vec<f64>>>())? }).collect::<Option<Vec<_>>>();
    let Some(m) = m.filter(|m| m.len() > 1 && m.len() <= 400) else { return cx.refuse(No::Input, "A table of distances has as many rows as columns, 2 to 400, such as {{0, 3, 7}, {3, 0, 5}, {7, 5, 0}}") };
    if (0..n).any(|i| m[i][i] != 0.0 || (0..n).any(|j| m[i][j] < 0.0 || m[i][j] != m[j][i])) { return cx.refuse(No::Input, "A table of distances has 0 from every point to itself, and the same distance there and back") }
    Ok(m)
}
fn letters(k: usize) -> String {
    if k < 26 { char::from(b'A' + k as u8).to_string() } else { format!("P{}", k + 1) }
}
/// `TreeOfDistances[distances, Linkage]`
pub fn of_distances(cx: &mut Cx, a: &[Expr]) -> R {
    let link = a[1].as_str().unwrap_or("Average");
    let m = given(cx, &a[0])?;
    let n = m.len();
    cx.spend((n * n * n) as u64)?;
    if link == "Ward" { cx.note("Ward's linkage is right only if these are straight distances of points") }
    let t = grow(m, link);
    about(cx, link, &t);
    cx.note("The rows are called A, B, C and so on");
    Ok(answer(link, "TreeOfDistances", a, &letters, n, &t))
}
/// The tree lying on its side: names stand on the left, one below the other, and what is joined late reaches far to the right.
pub fn dendrogram(cx: &mut Cx, a: &[Expr]) -> R {
    let (who, t): (Vec<String>, Tree) = match made(&a[0]) {
        Some(("ClusterTree" | "HierarchicalClusters", b)) => { let q = build(cx, b)?; ((0..q.p.x.len()).map(|k| q.p.who(k)).collect(), q.t) }
        Some(("TreeOfDistances", b)) => { let m = given(cx, &b[0])?; let link = b[1].as_str().unwrap_or("Average"); ((0..m.len()).map(letters).collect(), grow(m, link)) }
        Some(_) => return cx.refuse(No::Input, "Only a tree of clusters can be drawn as one: ClusterTree[data] makes it"),
        None => { let q = build(cx, a)?; ((0..q.p.x.len()).map(|k| q.p.who(k)).collect(), q.t) }
    };
    let n = who.len();
    if n > 60 { return cx.refuse(No::Unsupported, "A drawing has room for the names of at most 60 points") }
    let top = t.joins.iter().map(|j| j.far).fold(0.0, f64::max).max(1e-300);
    // Everything in hundredths of the width; a row is 5.5 high, so that 15 pixels of writing fit
    let row = 5.5;
    let long = who.iter().map(|w| w.chars().count().min(18)).max().unwrap_or(1) as f64 * 2.0 + 2.0;
    let high = row * n as f64;
    let at = |x: f64| long + (97.0 - long) * x / top;
    let order = leaves(&t, n);
    let mut place = vec![(0.0, 0.0); n + t.joins.len()];
    let mut p = Picture::new([0.0, 100.0], [-11.0, high]);
    for (r, k) in order.iter().enumerate() {
        let y = high - row * (r as f64 + 0.5);
        place[*k] = (0.0, y);
        let w: String = if who[*k].chars().count() > 18 { who[*k].chars().take(17).chain(['…']).collect() } else { who[*k].clone() };
        p = p.text([long - 1.5, y - 1.3], w, "ink", -1);
    }
    for (k, j) in t.joins.iter().enumerate() {
        let ((xa, ya), (xb, yb)) = (place[j.a], place[j.b]);
        p = p.line([[at(xa), ya], [at(j.far), ya], [at(j.far), yb], [at(xb), yb]], "series1", 2.0);
        if n <= 20 { p = p.mark(&format!("step {}", k + 1), say!("Step {k}: joined at {far}", k = k + 1, far = figure(j.far)), None); }
        place[n + k] = (j.far, (ya + yb) / 2.0);
    }
    let y = -1.5;
    p = p.line([[at(0.0), y], [at(top), y]], "dim", 1.0);
    for x in [0.0, top / 2.0, top] { p = p.line([[at(x), y], [at(x), y - 1.5]], "dim", 1.0).text([at(x), y - 6.0], figure(x), "dim", if x == top { -1 } else { 0 }); }
    let first = &t.joins[0];
    Ok(Out::Done(p.say(say!("A tree of {n} points. {a} and {b} are joined first, at {x}, and all of them at {top}", n, a = who[first.a.min(n - 1)], b = who[first.b.min(n - 1)], x = figure(first.far), top = figure(top))).done()))
}
