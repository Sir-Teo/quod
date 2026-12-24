//! A chart of the columns of a table. An area draws nothing: this chooses what is shown of which column.
use crate::base::*;
use quod_area::tables::{grouped, Column, Table};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;

/// So many rows make a chart that is still drawn at once.
const MANY: usize = 200_000;
/// Dates have no axis yet. Where they follow each other in equal steps their names do as well, otherwise the days since the
/// first are a number that says the same.
fn dates(cx: &mut Cx, c: &Column) -> R<Column> {
    let day = |k: usize| parts(&c.at(k)?).map(|v| (v[0], v[1], v[2], day_number(&v) as f64 + if v.len() > 3 { (v[3] * 3600 + v[4] * 60 + v[5]) as f64 / 86400.0 } else { 0.0 }));
    let v: Vec<Option<(i64, i64, i64, f64)>> = (0..c.len()).map(day).collect();
    let there: Vec<_> = v.iter().flatten().collect();
    let steps = |f: &dyn Fn(&(i64, i64, i64, f64)) -> f64| there.windows(2).all(|w| f(w[1]) - f(w[0]) == f(there[1]) - f(there[0]) && f(w[1]) > f(w[0]));
    let equal = there.len() > 1 && there.len() == v.len() && (steps(&|d| d.3) || there.iter().all(|d| d.2 == there[0].2) && steps(&|d| (12 * d.0 + d.1) as f64));
    if equal || there.len() < 2 {
        return Column::of(cx, &c.name, &Expr::list((0..c.len()).map(|k| c.at(k).and_then(|d| parts(&d)).map_or_else(|| Expr::call("Missing", vec![]), |d| Expr::str(iso(&d)))).collect()));
    }
    let first = there.iter().min_by(|a, b| a.3.total_cmp(&b.3)).map_or((0, 0, 0, 0.0), |d| **d);
    Ok(Column::floats(&format!("days since {}", iso(&[first.0, first.1, first.2])), "", v.iter().map(|d| d.map_or(f64::NAN, |d| d.3 - first.3.floor())).collect()))
}
/// `TabularChart[table, y, x, kind]`: what is left empty is chosen by what the columns hold.
pub fn chart(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let [y, x, kind] = [1, 2, 3].map(|k| a[k].as_str().unwrap_or(""));
    if !matches!(kind, "" | "bars" | "line" | "points" | "pie" | "histogram" | "box") {
        return cx.refuse(No::Input, say!("A chart is made of bars, a line, points, a pie, a histogram or boxes, and not of {kind}", kind));
    }
    if t.rows > MANY {
        return cx.refuse(No::Unsupported, say!("A chart of {n} rows is too much. {m} is the most", n = grouped(t.rows), m = grouped(MANY)));
    }
    cx.spend(200 * t.rows as u64)?;
    let filled = |c: &&Column| c.gaps.len() < c.len();
    let numbers: Vec<&Column> = t.columns.iter().filter(|c| c.kind == "number").filter(filled).collect();
    let along = |c: &Column| c.numbers().is_some_and(|v| v.windows(2).all(|w| w[1] > w[0]));
    // Below each other: dates, names that stand once each, or numbers that grow
    let x = if !x.is_empty() { Some(find(cx, &t, x)?) } else {
        let free = |c: &&Column| y.is_empty() || fold(&c.name) != fold(y);
        let named = |c: &&Column| c.kind == "text" && t.rows <= 60 && { let v = counted(c); v.iter().all(|x| x.1 == 1) && v.len() == t.rows };
        let pick = |f: &dyn Fn(&&Column) -> bool| t.columns.iter().filter(free).filter(filled).find(|c| f(c));
        pick(&|c| c.kind == "date").or_else(|| pick(&named)).or_else(|| if numbers.len() > 1 { pick(&|c| c.kind == "number" && along(c)).or_else(|| pick(&|c| c.kind == "number")) } else { None })
    };
    let y = if !y.is_empty() { find(cx, &t, y)? } else {
        match numbers.iter().find(|c| x.is_none_or(|x| x.name != c.name)) { Some(c) => c, None => return cx.refuse(No::Input, "This table has no column of numbers that could be drawn") }
    };
    let others: Vec<&str> = numbers.iter().filter(|c| c.name != y.name && x.is_none_or(|x| x.name != c.name)).map(|c| c.name.as_str()).collect();
    if a[1].as_str() == Some("") && !others.is_empty() {
        cx.note(say!("Only {y} is drawn. Ask for a chart of {others} to see the rest", y = y.name.clone(), others = others.join(" or ")));
    }
    if y.kind != "number" {
        return cx.refuse(No::Input, say!("The column {name} has no numbers, and the height of a chart needs some", name = y.name));
    }
    if matches!(kind, "histogram" | "box") {
        return spread(cx, &t, y, if a[2].as_str() == Some("") { None } else { x }, kind);
    }
    if kind == "pie" {
        return pie(cx, y, x);
    }
    let layers = match (kind, x) {
        ("", Some(c)) if c.kind == "text" => vec!["bars"],
        ("", Some(c)) if c.kind == "date" || c.kind == "number" && along(c) => vec!["points", "line"],
        ("", None) if t.rows <= 60 => vec!["bars"],
        ("", _) => vec!["points"],
        (k, _) => vec![k],
    };
    let title = x.map_or(y.name.clone(), |x| format!("{} by {}", y.name, x.name));
    let (y, x) = (y.clone(), x.cloned());
    let x = match x { Some(c) if c.kind == "date" => Some(dates(cx, &c)?), x => x };
    // Two bars in one place say nothing, and nobody knows whether their sum or their mean is wanted
    if let Some(c) = x.as_ref().filter(|c| layers[0] == "bars" && c.kind == "text") {
        if let Some((n, _)) = counted(c).into_iter().find(|v| v.1 > 1) {
            return cx.refuse(No::Input, say!("{n} stands in several rows. Ask for one number for each, such as: bar chart of average {y} by {x}, or total {y} by {x}", n = n.to_string(), y = y.name.clone(), x = c.name.clone()));
        }
    }
    // Only what is drawn goes into the chart
    let mut roles = vec![("y", y.name.clone())];
    t.columns = vec![];
    if let Some(x) = x {
        roles.insert(0, ("x", x.name.clone()));
        t.columns.push(x);
    }
    t.columns.push(y);
    let rule = |a: &str, b: &str| Expr::call("Rule", vec![Expr::str(a), Expr::str(b)]);
    let roles = Expr::list(roles.iter().map(|(r, n)| rule(r, n)).collect());
    Ok(Out::Done(Expr::call("Chart", vec![t.expr(cx)?, roles, Expr::list(layers.into_iter().map(Expr::str).collect()), Expr::list(vec![rule("title", &title)])])))
}
fn some(c: &Column, rows: impl Iterator<Item = usize>) -> Vec<f64> {
    c.numbers().map_or(vec![], |v| rows.map(|k| v[k]).filter(|x| !x.is_nan()).collect())
}
fn labelled(f: &str, v: Vec<Expr>, names: Vec<String>, title: &str) -> Out {
    let rule = |a: &str, b: Expr| Expr::call("Rule", vec![Expr::sym(a), b]);
    let mut a = vec![list(v), rule("PlotLabel", s(title))];
    if !names.is_empty() { a.push(rule("ChartLabels", list(names.iter().map(|n| s(n)).collect()))); }
    Out::Eval(Expr::call(f, a))
}
/// How the values of a column are spread out: a histogram, or a box for all or for each group.
fn spread(cx: &mut Cx, t: &Table, y: &Column, x: Option<&Column>, kind: &str) -> R {
    if !y.gaps.is_empty() {
        cx.note(say!("Rows without a value in {name} are left out, {n} of them", n = y.gaps.len(), name = y.name));
    }
    let title = heading(y);
    let Some(x) = x else {
        let v = some(y, 0..t.rows).into_iter().map(number).collect();
        return Ok(labelled(if kind == "box" { "BoxWhiskerChart" } else { "Histogram" }, v, vec![], &title));
    };
    if kind == "histogram" {
        return cx.refuse(No::Input, say!("A histogram shows one column. For {y} by {x} ask for a box plot", y = y.name.clone(), x = x.name.clone()));
    }
    let Some(k) = t.columns.iter().position(|c| c.name == x.name) else { return Ok(Out::Same) };
    let (keys, rows) = crate::stat::groups(cx, t, &[k])?;
    if keys.len() > 40 {
        return cx.refuse(No::Input, say!("{name} has {n} different values, too many for boxes side by side", name = x.name, n = keys.len()));
    }
    let v = rows.iter().map(|r| list(some(y, r.iter().copied()).into_iter().map(number).collect())).collect();
    Ok(labelled("BoxWhiskerChart", v, keys.iter().map(|k| word(&k[0])).collect(), &format!("{title} by {}", x.name)))
}
/// Every value is a part of their sum, so nothing may be below 0 and each name stands once.
fn pie(cx: &mut Cx, y: &Column, x: Option<&Column>) -> R {
    let Some(x) = x else { return cx.refuse(No::Input, "A pie needs names for its parts, such as pie chart of sales by city") };
    let there: Vec<usize> = (0..y.len()).filter(|k| !y.missing(*k) && !x.missing(*k)).collect();
    let names: Vec<String> = there.iter().filter_map(|k| x.at(*k)).map(|v| word(&v)).collect();
    if let Some(n) = names.iter().enumerate().find(|(k, n)| names[..*k].contains(n)).map(|x| x.1) {
        return cx.refuse(No::Input, say!("{n} stands in several rows. Ask for one number for each, such as pie chart of total {y} by {x}", n = n.clone(), y = y.name.clone(), x = x.name.clone()));
    }
    if there.len() > 40 {
        return cx.refuse(No::Input, say!("{n} parts are too many for a pie. Bars show them better", n = there.len()));
    }
    Ok(labelled("PieChart", some(y, there.into_iter()).into_iter().map(number).collect(), names, &format!("{} by {}", heading(y), x.name)))
}
/// A chart beside an answer, only where there is one thing to show: a figure for each of a few names.
pub fn figures(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let numbers = t.columns.iter().filter(|c| c.kind == "number").count();
    if !(2..=60).contains(&t.rows) || t.columns.len() != 2 || numbers != 1 || t.columns[0].kind == "number" {
        return cx.refuse(No::Input, "This chart is for a table with one name and one number in each row");
    }
    chart(cx, &[a[0].clone(), s(""), s(""), s("")])
}
