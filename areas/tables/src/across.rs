//! What needs two columns or two rows at once: weighted averages, figures of each row, changes from row to row, a line of best fit.
use crate::base::*;
use crate::stat::statistic;
use quod_area::tables::{Column, Table};
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

/// The numbers of a column. One that holds something else is refused by its name.
fn numbers<'t>(cx: &Cx, t: &'t Table, name: &Expr) -> R<(&'t Column, Vec<f64>)> {
    let c = find(cx, t, name.as_str().unwrap_or(""))?;
    match c.numbers().filter(|_| c.kind == "number") { Some(v) => Ok((c, v.to_vec())), None => cx.refuse(No::Input, say!("The column {name} holds no numbers", name = c.name)) }
}
fn both(a: &[f64], b: &[f64]) -> Vec<(f64, f64)> {
    a.iter().zip(b).filter(|(a, b)| !a.is_nan() && !b.is_nan()).map(|(a, b)| (*a, *b)).collect()
}
/// `WeightedAverage[t, "grade", "credits"]`
pub fn weighted(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    cx.spend(100 * t.rows as u64)?;
    let ((x, u), (y, v)) = (numbers(cx, &t, &a[1])?, numbers(cx, &t, &a[2])?);
    let p = both(&u, &v);
    if p.iter().any(|p| p.1 < 0.0) { return cx.refuse(No::Input, say!("A weight in {name} is below 0", name = y.name)) }
    let (top, all) = (p.iter().map(|p| p.0 * p.1).sum::<f64>(), p.iter().map(|p| p.1).sum::<f64>());
    if all == 0.0 { return cx.refuse(No::Undefined, say!("The weights in {name} add up to 0", name = y.name)) }
    cx.note(say!("Each {x} counts as much as its {y} says: the products are added up and divided by {all}", x = x.name, y = y.name, all = number(all)));
    if p.len() < t.rows { cx.note(say!("{n} rows without both values are left out", n = t.rows - p.len())) }
    Ok(Out::Done(quantity(number(top / all), &x.unit)))
}
/// `RowFigures[t, "mean"]`: one more column with a figure of all numbers in the row.
pub fn rows(cx: &mut Cx, a: &[Expr]) -> R {
    let mut t = table(cx, &a[0])?;
    let what = a[1].as_str().unwrap_or("");
    if !["sum", "mean", "median", "smallest", "largest", "range", "standard deviation"].contains(&what) { return cx.refuse(No::Input, "A row can have its sum, mean, median, smallest, largest, range or standard deviation") }
    // A year or a number of a row is no figure to be added to the others
    let c: Vec<&Column> = t.columns.iter().filter(|c| c.kind == "number" && !among(&c.name, &["id", "year", "nr", "no", "number"])).collect();
    if c.len() < 2 { return cx.refuse(No::Input, "This needs at least two columns of numbers, side by side") }
    if c.iter().any(|x| x.unit != c[0].unit) { return cx.refuse(No::Input, "The columns of numbers have different units, so a row of them has no such figure") }
    cx.spend(100 * (t.rows * c.len()) as u64)?;
    let v: Vec<Vec<f64>> = c.iter().filter_map(|c| c.numbers()).map(|v| v.to_vec()).collect();
    let mut gaps = 0;
    let of: Vec<Expr> = (0..t.rows).map(|k| {
        let mut row: Vec<f64> = v.iter().map(|c| c[k]).filter(|x| !x.is_nan()).collect();
        row.sort_by(f64::total_cmp);
        gaps += v.len() - row.len();
        if row.is_empty() { None } else { statistic(what, &row) }.map_or(missing(), |x| quantity(number(x), &c[0].unit))
    }).collect();
    cx.note(say!("Taken over {names} in each row", names = c.iter().map(|c| &c.name[..]).collect::<Vec<_>>().join(", ")));
    if gaps > 0 { cx.note(say!("{n} missing values are left out", n = gaps)) }
    let name = fresh(&t.columns, what);
    t.columns.push(Column::of(cx, &name, &list(of))?);
    done(cx, t)
}
/// `RowChanges[t, "co2"]`: by how much it changed since the row before.
pub fn changes(cx: &mut Cx, a: &[Expr]) -> R {
    let mut t = table(cx, &a[0])?;
    let (name, unit, v) = { let (c, v) = numbers(cx, &t, &a[1])?; (c.name.clone(), c.unit.clone(), v) };
    if t.rows < 2 { return cx.refuse(No::Undefined, "A change needs at least two rows") }
    cx.spend(100 * t.rows as u64)?;
    let step = |k: usize| k.checked_sub(1).map(|j| (v[j], v[k])).filter(|p| !p.0.is_nan() && !p.1.is_nan());
    let (mut by, mut share) = (vec![], vec![]);
    for k in 0..t.rows {
        by.push(step(k).map_or(missing(), |(a, b)| quantity(number(b - a), &unit)));
        share.push(step(k).filter(|p| p.0 > 0.0).map_or(missing(), |(a, b)| quantity(number((b - a) / a * 100.0), "%")));
    }
    for (what, v) in [("change of", by), ("growth of", share)] {
        let n = fresh(&t.columns, &format!("{what} {name}"));
        t.columns.push(Column::of(cx, &n, &list(v))?);
    }
    cx.note("Each row is compared with the one above it, in the order of the table");
    done(cx, t)
}
/// `LineOfBestFit[t, "y", "x"]`
pub fn line(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    cx.spend(100 * t.rows as u64)?;
    let ((y, v), (x, u)) = (numbers(cx, &t, &a[1])?, numbers(cx, &t, &a[2])?);
    let p = both(&u, &v);
    let n = p.len() as f64;
    let (mx, my) = (p.iter().map(|p| p.0).sum::<f64>() / n, p.iter().map(|p| p.1).sum::<f64>() / n);
    let of = |f: &dyn Fn(&(f64, f64)) -> f64| p.iter().map(f).sum::<f64>();
    let (sx, sy, sxy) = (of(&|p| (p.0 - mx).powi(2)), of(&|p| (p.1 - my).powi(2)), of(&|p| (p.0 - mx) * (p.1 - my)));
    if p.len() < 2 || sx == 0.0 { return cx.refuse(No::Undefined, "A line needs at least two rows with different values below") }
    let slope = sxy / sx;
    let rule = |n: &str, x: f64| Expr::call("Rule", vec![s(n), number(x)]);
    let mut r = vec![rule("slope", slope), rule(&format!("{} at {} 0", y.name, x.name), my - slope * mx)];
    if sy > 0.0 { r.push(rule("R squared", (sxy * sxy / sx / sy).min(1.0))) }
    cx.note(say!("The straight line with the smallest squares of the distances in {y}, over {n} rows. Outside the values of {x} it is a guess", y = y.name, n = p.len(), x = x.name));
    Ok(Out::Done(list(r)))
}
