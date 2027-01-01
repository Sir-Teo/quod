//! What lies nearest, and what the nearest ones say about a new point.
use crate::base::*;
use crate::quality::classes;
use quod_area::forms::figure;
use quod_area::tables::{Column, Table};
use quod_area::{draw::num, say, Cx, No, Out, R};
use quod_expr::Expr;

/// The places of the points from near to far, with their distances. What is asked about is scaled as the others are.
fn sorted(cx: &mut Cx, p: &Points, to: &Expr, how: &Expr, scale: &Expr) -> R<Vec<(usize, f64)>> {
    let one = if to.is_list() { (0..to.len()).map(|k| num(&to.at(k)?)).collect::<Option<Vec<f64>>>() } else { num(to).map(|x| vec![x]) };
    let Some(q) = one.filter(|q| q.len() == p.wide()) else { return cx.refuse(No::Input, say!("The new point needs {n}, one for each of {names}", n = many(p.wide(), "number"), names = joined(&p.names))) };
    let all = scaled(cx, p, scale);
    let q: Vec<f64> = match scale.as_str() {
        Some("Standard") => p.spread().iter().zip(&q).map(|(c, x)| if c.1 > 0.0 { (x - c.0) / c.1 } else { 0.0 }).collect(),
        Some("Range") => (0..p.wide()).map(|j| { let e = p.x.iter().fold([f64::MAX, f64::MIN], |e, r| [e[0].min(r[j]), e[1].max(r[j])]); if e[1] > e[0] { (q[j] - e[0]) / (e[1] - e[0]) } else { 0.0 } }).collect(),
        _ => q,
    };
    cx.spend(effort(&[all.len(), 30 + p.wide()]))?;
    let d: Option<Vec<f64>> = all.iter().map(|x| far(how.as_str().unwrap_or(""), x, &q)).collect();
    let Some(d) = d else { return cx.refuse(No::Undefined, "This distance looks at directions, and one of the points has none") };
    let mut v: Vec<(usize, f64)> = d.into_iter().enumerate().collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    Ok(v)
}
fn count(cx: &Cx, k: &Expr, n: usize) -> R<usize> {
    match k.as_i64() { Some(k) if k >= 1 && k <= n as i64 => Ok(k as usize), _ => cx.refuse(No::Input, say!("The number of neighbours is from 1 to {n}, the number of points", n)) }
}
/// Is the next one as near as the last that counts?
fn cut(v: &[(usize, f64)], k: usize) -> bool {
    v.get(k).is_some_and(|n| n.1 <= v[k - 1].1 * (1.0 + 1e-12))
}
/// `NearestNeighbours[data, point, k, DistanceFunction, Scale]`
pub fn nearest(cx: &mut Cx, a: &[Expr]) -> R {
    let p = points(cx, &a[0])?;
    let v = sorted(cx, &p, &a[1], &a[3], &a[4])?;
    let k = count(cx, &a[2], v.len())?;
    if cut(&v, k) { cx.note("The next point is just as near as the last one here; the one that stands first in the data was taken") }
    let v = &v[..k];
    let mut c = vec![Column { name: "row".into(), kind: "number", unit: String::new(), values: Expr::ints(v.iter().map(|x| x.0 as i64 + 1).collect()), gaps: vec![] }];
    c.push(Column::of(cx, "point", &list(v.iter().map(|x| s(p.who(x.0))).collect()))?);
    c.push(Column::floats("distance", "", v.iter().map(|x| num(&real(x.1)).unwrap_or(x.1)).collect()));
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
/// Points with their classes: `{{{1, 1}, "red"}, ...}`, or a table whose one column of words says the class.
fn labelled(cx: &mut Cx, e: &Expr) -> R<(Points, Vec<usize>, Vec<String>)> {
    let (data, label) = if let Some(t) = Table::of(e) {
        let words: Vec<_> = t.columns.iter().filter(|c| c.kind != "number").collect();
        let [c] = words[..] else { return cx.refuse(No::Input, "The table needs exactly one column that is not of numbers: the class of each row") };
        let whole: Vec<usize> = (0..t.rows).filter(|r| t.columns.iter().all(|c| !c.missing(*r))).collect();
        if whole.is_empty() { return cx.refuse(No::Input, "Every row has a gap") }
        if whole.len() < t.rows { cx.note(say!("{n} of {all} rows have a gap and were left out", n = t.rows - whole.len(), all = t.rows)) }
        let mut own = vec![];
        for x in t.columns.iter().filter(|c| c.kind == "number") { own.push(Column::of(cx, &x.name, &list(whole.iter().filter_map(|r| x.at(*r)).collect()))?) }
        if own.is_empty() { return cx.refuse(No::Input, "The table has no column of numbers") }
        (Table::new(own).expr(cx)?, list(whole.iter().filter_map(|r| c.at(*r)).collect()))
    } else {
        let part = |k: usize| list((0..e.len()).filter_map(|i| e.at(i)?.at(k)).collect());
        (part(0), part(1))
    };
    let (label, names) = classes(&label);
    let p = points(cx, &data)?;
    if p.x.len() != label.len() { return cx.refuse(No::Input, "One of the points has a missing number. Leave it out with its class") }
    Ok((p, label, names))
}
/// `NeighbourVote[data, point, k, DistanceFunction, Scale]`
pub fn vote(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, label, names) = labelled(cx, &a[0])?;
    let v = sorted(cx, &p, &a[1], &a[3], &a[4])?;
    let k = count(cx, &a[2], v.len())?;
    let mut votes = vec![0usize; names.len()];
    v[..k].iter().for_each(|x| votes[label[x.0]] += 1);
    let most = votes.iter().max().copied().unwrap_or(0);
    let first: Vec<String> = (0..names.len()).filter(|c| votes[*c] == most).map(|c| names[c].clone()).collect();
    let mut order: Vec<usize> = (0..names.len()).filter(|c| votes[*c] > 0).collect();
    order.sort_by(|a, b| votes[*b].cmp(&votes[*a]).then(names[*a].cmp(&names[*b])));
    let mut rows = vec![rule("votes", s(order.iter().map(|c| format!("{} {}", names[*c], votes[*c])).collect::<Vec<_>>().join(", ")))];
    for (n, x) in v[..k.min(15)].iter().enumerate() { rows.push(rule(&format!("neighbour {}", n + 1), s(format!("{}: {}, at {}", p.who(x.0), names[label[x.0]], figure(x.1))))) }
    if cut(&v, k) { cx.note("The next point is just as near as the last one that was counted; the one that stands first in the data was taken, and the vote could turn out otherwise") }
    cx.note("The vote is a rule of thumb and no probability: with another number of neighbours or another scale it can turn out otherwise");
    let says = if let [one] = &first[..] { format!("{one}, by {most} of {} of the nearest {}", k, if k == 1 { "point" } else { "points" }) } else { format!("No decision: {} have {most} of {k} votes each. Take another number of neighbours", joined(&first)) };
    let class = if let [one] = &first[..] { s(one.clone()) } else { Expr::call("Missing", vec![]) };
    Ok(findings("NeighbourVote", a, says, rows, vec![rule("Class", class)]))
}
/// `NeighbourMean[data, values, point, k, DistanceFunction, Scale]`
pub fn average(cx: &mut Cx, a: &[Expr]) -> R {
    let p = points(cx, &a[0])?;
    let y = (0..a[1].len()).map(|k| num(&a[1].at(k)?)).collect::<Option<Vec<f64>>>();
    let Some(y) = y.filter(|y| y.len() == p.x.len()) else { return cx.refuse(No::Input, say!("Each of the {n} points needs one number", n = p.x.len())) };
    let v = sorted(cx, &p, &a[2], &a[4], &a[5])?;
    let k = count(cx, &a[3], v.len())?;
    if cut(&v, k) { cx.note("The next point is just as near as the last one that was counted; the one that stands first in the data was taken") }
    Ok(Out::Done(real(crate::kmeans::mean(&v[..k].iter().map(|x| y[x.0]).collect::<Vec<_>>()))))
}

// ---------- as the language has them ----------
pub fn is_row(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| num(&x).is_some()))
}
/// The best division of numbers on a line: the groups lie side by side there, so each step asks where the last one begins.
pub fn groups(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[1].as_i64().filter(|k| *k > 0 && is_row(&a[0])) else { return cx.refuse(No::Input, "This would choose a method without saying which. Ask by name for KMeans, HierarchicalClusters or DBSCAN. Only numbers on a line and a number of groups, FindClusters[{1, 2, 9}, 2], have one best answer") };
    let (n, k) = (a[0].len(), k as usize);
    if k > n { return cx.refuse(No::Input, say!("{n} numbers make at most {n} groups", n)) }
    if n > 3000 || k > 200 { return cx.refuse(No::Unsupported, "Up to 3000 numbers and 200 groups are taken") }
    cx.spend((n * n * k) as u64)?;
    let v: Vec<(usize, Expr, f64)> = { let mut v: Vec<_> = (0..n).filter_map(|i| { let x = a[0].at(i)?; let f = num(&x)?; Some((i, x, f)) }).collect(); v.sort_by(|a, b| a.2.total_cmp(&b.2)); v };
    // Around the middle one, so that large numbers lose nothing
    let m = v[n / 2].2;
    let (mut s, mut q) = (vec![0.0; n + 1], vec![0.0; n + 1]);
    for i in 0..n { let x = v[i].2 - m; s[i + 1] = s[i] + x; q[i + 1] = q[i] + x * x }
    let cost = |i: usize, j: usize| (q[j] - q[i] - (s[j] - s[i]).powi(2) / (j - i) as f64).max(0.0);
    let mut best: Vec<f64> = (0..=n).map(|j| if j == 0 { 0.0 } else { cost(0, j) }).collect();
    let mut from = vec![vec![0usize; n + 1]; k + 1];
    let mut equal = false;
    for g in 2..=k {
        let mut next = vec![f64::INFINITY; n + 1];
        for j in g..=n {
            for i in g - 1..j {
                let c = best[i] + cost(i, j);
                if j == n && g == k && (c - next[j]).abs() <= 1e-12 * (1.0 + c) { equal = true }
                if c < next[j] - 1e-12 * (1.0 + c) { next[j] = c; from[g][j] = i; if j == n && g == k { equal = false } }
            }
        }
        best = next;
    }
    let (mut parts, mut j) = (vec![], n);
    for g in (1..=k).rev() { let i = if g == 1 { 0 } else { from[g][j] }; parts.push(&v[i..j]); j = i }
    // Each group in the order of the data, and the groups by their first ones
    let mut out: Vec<Vec<&(usize, Expr, f64)>> = parts.into_iter().map(|p| { let mut p: Vec<_> = p.iter().collect(); p.sort_by_key(|x| x.0); p }).collect();
    out.sort_by_key(|p| p[0].0);
    cx.note("The groups are those for which the squares of the distances from the mean of each group add up to the least. This is the measure of KMeans, and here every division was compared");
    if equal { cx.note("Another division is just as good") }
    Ok(Out::Done(list(out.into_iter().map(|p| list(p.into_iter().map(|x| x.1.clone()).collect())).collect())))
}
pub fn are_rules(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r[1].as_str().is_some() && (num(&r[0]).is_some() || is_row(&r[0]))))
}
pub fn classify(cx: &mut Cx, a: &[Expr]) -> R {
    match a[2].as_str() {
        Some("NearestNeighbors" | "NearestNeighbours") if are_rules(&a[0]) && !a[1].is_sym("Automatic") => {}
        Some("NearestNeighbors" | "NearestNeighbours") => return cx.refuse(No::Input, "Examples with their classes and a new point are needed: Classify[{1 -> \"low\", 9 -> \"high\"}, 2, Method -> \"NearestNeighbors\"]"),
        Some("") => return cx.refuse(No::Input, "This would choose a method without saying which. Name one, Method -> \"NearestNeighbors\", or ask for DecisionTree, RandomForest or NeighbourVote"),
        _ => return cx.refuse(No::Unsupported, "Method is \"NearestNeighbors\" here. DecisionTree and RandomForest are functions of their own"),
    }
    let point = |e: &Expr| if e.is_list() { e.clone() } else { list(vec![e.clone()]) };
    let data = list(a[0].args().iter().filter_map(|r| r.args_of("Rule")).map(|r| list(vec![point(&r[0]), r[1].clone()])).collect());
    let k = a[0].len().min(3) as i64;
    let v = cx.value(&Expr::call("NeighbourVote", vec![data, point(&a[1]), Expr::from(k)]))?;
    let class = cx.value(&Expr::call("ClusterValue", vec![v, s("Class")]))?;
    if class.as_str().is_none() { return cx.refuse(No::Undefined, "No decision: two classes have equally many of the nearest examples") }
    cx.note(say!("The {k} nearest examples have voted. With another number it can turn out otherwise", k));
    Ok(Out::Done(class))
}
