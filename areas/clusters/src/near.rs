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
