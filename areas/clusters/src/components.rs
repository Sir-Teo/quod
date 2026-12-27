//! Principal components: the directions in which points spread the most, by Jacobi's turns of the table of covariances.
use crate::base::*;
use quod_area::forms::figure;
use quod_area::tables::{Column, Table};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

struct Parts { p: Points, mean: Vec<f64>, by: Vec<f64>, value: Vec<f64>, way: Vec<Vec<f64>> }
/// Values and directions of a symmetric table, the largest first.
fn jacobi(mut m: Vec<Vec<f64>>) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = m.len();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
    let size: f64 = m.iter().flatten().map(|x| x * x).sum::<f64>().sqrt();
    for _ in 0..100 {
        let off: f64 = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| m[i][j] * m[i][j]).sum::<f64>().sqrt();
        if off <= 1e-16 * size { break }
        for p in 0..n {
            for q in p + 1..n {
                if m[p][q] == 0.0 { continue }
                let t = (m[q][q] - m[p][p]) / (2.0 * m[p][q]);
                let t = if t >= 0.0 { 1.0 } else { -1.0 } / (t.abs() + (t * t + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for r in m.iter_mut() { let (a, b) = (r[p], r[q]); (r[p], r[q]) = (c * a - s * b, s * a + c * b); }
                for k in 0..n { let (a, b) = (m[p][k], m[q][k]); (m[p][k], m[q][k]) = (c * a - s * b, s * a + c * b); }
                for w in v.iter_mut() { let (a, b) = (w[p], w[q]); (w[p], w[q]) = (c * a - s * b, s * a + c * b); }
            }
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| m[*b][*b].total_cmp(&m[*a][*a]));
    // Points in a plane spread in no third direction; what is left there is only rounding
    let least = 1e-14 * m.iter().enumerate().fold(0.0, |b, (k, r)| r[k].max(b));
    (order.iter().map(|k| if m[*k][*k] > least { m[*k][*k] } else { 0.0 }).collect(), order.iter().map(|k| (0..n).map(|i| v[i][*k]).collect()).collect())
}
fn work(cx: &mut Cx, a: &[Expr]) -> R<Parts> {
    let p = points(cx, &a[0])?;
    let (n, d) = (p.x.len(), p.wide());
    if d < 2 { return cx.refuse(No::Input, "Principal components need at least two columns of numbers") }
    if d > 200 { return cx.refuse(No::Unsupported, "At most 200 columns are taken") }
    if n < 3 { return cx.refuse(No::Input, "Principal components need at least three points") }
    cx.spend(effort(&[n, d, d]) + effort(&[60, d, d, d]))?;
    let c = p.spread();
    let standard = a[1].as_str() == Some("Standard");
    if standard && c.iter().any(|c| c.1 == 0.0) { return cx.refuse(No::Undefined, "One column has the same number everywhere, so it cannot be divided by its spread. Leave it out") }
    let x = scaled(cx, &p, &a[1]);
    let mean: Vec<f64> = (0..d).map(|j| x.iter().map(|r| r[j]).sum::<f64>() / n as f64).collect();
    let cov: Vec<Vec<f64>> = (0..d).map(|i| (0..d).map(|j| x.iter().map(|r| (r[i] - mean[i]) * (r[j] - mean[j])).sum::<f64>() / (n - 1) as f64).collect()).collect();
    if cov.iter().enumerate().all(|(k, r)| r[k] == 0.0) { return cx.refuse(No::Undefined, "All points are equal, so they spread in no direction") }
    let (value, mut way) = jacobi(cov);
    // A direction and its opposite are the same line. The largest number in it is made positive, so that everybody gets the same
    for w in &mut way {
        let k = (0..d).fold(0, |b, k| if w[k].abs() > w[b].abs() * (1.0 + 1e-9) { k } else { b });
        if w[k] < 0.0 { w.iter_mut().for_each(|x| *x = -*x) }
    }
    if value.windows(2).any(|v| v[0] > 0.0 && v[0] - v[1] <= 1e-9 * v[0] && v[1] > 0.0) { cx.note("Two components spread equally, so their directions are not settled: any two at right angles in that plane do as well") }
    let (centre, by) = if standard { (c.iter().map(|c| c.0).collect(), c.iter().map(|c| c.1).collect()) } else { (mean, vec![1.0; d]) };
    Ok(Parts { p, mean: centre, by, value, way })
}
/// `PrincipalComponentAnalysis[data, Scale]`
pub fn analysis(cx: &mut Cx, a: &[Expr]) -> R {
    let w = work(cx, a)?;
    let all: f64 = w.value.iter().sum();
    let share = |k: usize| 100.0 * w.value[k] / all;
    let two = share(0) + share(1);
    let rows = (0..w.value.len().min(10)).map(|k| {
        // Unlike 0.3, a number that is only rounding is not worth a word
        let way = w.way[k].iter().zip(&w.p.names).filter(|(x, _)| x.abs() > 5e-4).enumerate().map(|(i, (x, n))| format!("{}{} {n}", if *x < 0.0 { if i > 0 { "- " } else { "-" } } else if i > 0 { "+ " } else { "" }, figure((x.abs() * 1000.0).round() / 1000.0))).collect::<Vec<_>>().join(" ");
        rule(&format!("component {}", k + 1), s(format!("{} % of the spread: {way}", figure(share(k)))))
    }).collect();
    cx.note("Each component is a mix of the columns, measured from their means. The largest number in it is taken as positive; the opposite direction is the same component");
    let says = format!("The first component holds {} % of the spread{}", figure(share(0)), if w.value.len() > 2 { format!(", the first two together {} %", figure(two.min(100.0))) } else { String::new() });
    let hidden = vec![
        rule("Variances", list(w.value.iter().map(|x| real(*x)).collect())),
        rule("Shares", list(w.value.iter().map(|x| real(x / all)).collect())),
        rule("Directions", list(w.way.iter().map(|w| list(w.iter().map(|x| real(*x)).collect())).collect())),
    ];
    Ok(findings("PrincipalComponentAnalysis", a, says, rows, hidden))
}
fn scores(w: &Parts) -> Vec<Vec<f64>> {
    w.p.x.iter().map(|r| w.way.iter().map(|v| (0..v.len()).map(|j| v[j] * (r[j] - w.mean[j]) / w.by[j]).sum()).collect()).collect()
}
/// `PrincipalComponents[data, Scale]`: every point in the new directions.
pub fn components(cx: &mut Cx, a: &[Expr]) -> R {
    let w = work(cx, a)?;
    cx.note("The largest number in each direction is taken as positive; other programs may show a column with the opposite sign");
    let top = w.value[0].sqrt();
    // A column that is nothing but rounding is 0
    Ok(Out::Done(list(scores(&w).iter().map(|r| list(r.iter().map(|x| real(if x.abs() < 1e-13 * top { 0.0 } else { *x })).collect())).collect())))
}
/// `ComponentPlot[data, Scale, Colour]`: the first two components, coloured by a column of names.
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let b = if let Some(("PrincipalComponentAnalysis", b)) = made(&a[0]) { b.to_vec() } else { a.to_vec() };
    let w = work(cx, &b)?;
    let v = scores(&w);
    let all: f64 = w.value.iter().sum();
    let name = |k: usize| format!("component {} ({} %)", k + 1, figure(100.0 * w.value[k] / all));
    let mut c = vec![Column::floats(&name(0), "", v.iter().map(|r| r[0]).collect()), Column::floats(&name(1), "", v.iter().map(|r| r[1]).collect())];
    let mut roles = vec![rule("x", s(name(0))), rule("y", s(name(1)))];
    // A column with a few names gives the colours
    if let Some(t) = Table::of(&b[0]) {
        let few = t.columns.iter().find(|c| c.kind == "text" && { let mut v: Vec<String> = (0..t.rows).filter_map(|r| c.at(r)?.as_str().map(String::from)).collect(); v.sort(); v.dedup(); (2..=8).contains(&v.len()) });
        if let Some(q) = few {
            let used: Vec<usize> = (0..t.rows).filter(|r| t.columns.iter().filter(|c| c.kind == "number").all(|c| !c.missing(*r))).collect();
            if used.len() == v.len() && q.gaps.iter().all(|g| !used.contains(g)) {
                c.push(Column::of(cx, &q.name, &list(used.iter().filter_map(|r| q.at(*r)).collect()))?);
                roles.push(rule("colour", s(q.name.clone())));
            }
        }
    }
    if a.len() > 1 { cx.note(say!("Together the two hold {share} % of the spread", share = figure(100.0 * (w.value[0] + w.value[1]) / all))) }
    let t = Table::new(c).expr(cx)?;
    Ok(Out::Done(Expr::call("Chart", vec![t, list(roles), list(vec![s("points")]), list(vec![])])))
}
