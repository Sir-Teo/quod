//! Clusters where points lie close together, by DBSCAN: Ester, Kriegel, Sander and Xu (1996).
use crate::base::*;
use crate::kmeans::told;
use quod_area::tables::{Column, Table};
use quod_area::{draw::num, say, Cx, No, Out, R};
use quod_expr::Expr;

/// `DBSCAN[data, radius, neighbours, DistanceFunction, Scale]`
pub fn dbscan(cx: &mut Cx, a: &[Expr]) -> R {
    if a[1].is_sym("Automatic") { return cx.refuse(No::Input, "DBSCAN needs a radius, and which one decides the groups: \"dbscan of ... with radius 2 and minimum 4\". NeighbourDistances helps to choose it") }
    let p = points(cx, &a[0])?;
    let Some(r) = num(&a[1]).filter(|r| *r > 0.0) else { return cx.refuse(No::Input, "The radius has to be above 0") };
    let Some(least) = a[2].as_i64().and_then(|m| usize::try_from(m).ok()).filter(|m| *m > 0) else { return cx.refuse(No::Input, "A crowded place has at least 1 point within the radius, counting the point itself") };
    let x = scaled(cx, &p, &a[4]);
    let d = table(cx, &x, a[3].as_str().unwrap_or(""))?;
    let n = d.len();
    cx.spend(effort(&[3, n, n]))?;
    // A distance that is the radius but for rounding counts as within
    let near = |i: usize, j: usize| d[i][j] <= r * (1.0 + 1e-12);
    let core: Vec<bool> = (0..n).map(|i| (0..n).filter(|j| near(i, *j)).count() >= least).collect();
    let (mut label, mut k) = (vec![None; n], 0);
    for i in 0..n {
        if !core[i] || label[i].is_some() { continue }
        let mut open = vec![i];
        label[i] = Some(k);
        while let Some(j) = open.pop() {
            for m in 0..n { if core[m] && label[m].is_none() && near(j, m) { label[m] = Some(k); open.push(m); } }
        }
        k += 1;
    }
    // A point at the edge goes with the nearest crowded one, so that the order of the rows does not matter
    let edge: Vec<usize> = (0..n).filter(|i| !core[*i]).collect();
    let mut on_edge = 0usize;
    for i in edge {
        if let Some(j) = (0..n).filter(|j| core[*j] && near(i, *j)).min_by(|a, b| d[i][*a].total_cmp(&d[i][*b])) { label[i] = label[j]; on_edge += 1; }
    }
    let inside = core.iter().filter(|c| **c).count();
    cx.note(say!("A point is inside a cluster if at least {least} points, itself included, lie within {r} of it. {inside} are inside, {on_edge} lie at an edge, and the rest belongs to nothing", least, r = &a[1], inside, on_edge));
    Ok(told("DBSCAN", a, &p, &label, "by DBSCAN", vec![rule("points inside", Expr::from(inside as i64)), rule("points at an edge", Expr::from(on_edge as i64))]))
}
/// `NeighbourDistances[data, k, DistanceFunction, Scale]`: what helps to choose the radius.
pub fn far_to(cx: &mut Cx, a: &[Expr]) -> R {
    let p = points(cx, &a[0])?;
    let n = p.x.len();
    let k = match a[1].as_i64() { Some(k) if k > 0 && k < n as i64 => k as usize, _ => return cx.refuse(No::Input, say!("Each of the {n} points has {m} others, so this number is from 1 to {m}", n, m = n - 1)) };
    let x = scaled(cx, &p, &a[3]);
    let d = table(cx, &x, a[2].as_str().unwrap_or(""))?;
    cx.spend(effort(&[20, n, n]))?;
    let mut v: Vec<f64> = d.into_iter().map(|mut r| { r.sort_by(f64::total_cmp); num(&real(r[k])).unwrap_or(r[k]) }).collect();
    v.sort_by(|a, b| b.total_cmp(a));
    cx.note("In the order from far to near. Where the row falls steeply and then runs flat is a good radius for DBSCAN");
    let t = Table::new(vec![Column { name: "place".into(), kind: "number", unit: String::new(), values: Expr::ints((1..=n as i64).collect()), gaps: vec![] }, Column::floats("distance", "", v)]);
    Ok(Out::Done(t.expr(cx)?))
}
