//! `Chart[table, {"x" -> "day", "y" -> "price"}, {"points"}, {}]`: columns of a table as places, colours and groups. Every mark
//! keeps the number of its row, so that a page can say what it stands for. A role, layer or option that is not known here is
//! refused by its name; nothing is left out without a word.
use crate::data::{limits, span};
use crate::draw::Request;
use crate::scene::*;
use crate::ticks::number;
use quod_area::tables::{grouped, Column, Table};
use quod_expr::Expr;

const ROLES: &[&str] = &["x", "y", "colour", "group"];
const LAYERS: &[&str] = &["points", "line", "bars"];
const OPTIONS: &[&str] = &["title"];
/// Marks in a draft, enough to see where things are.
const DRAFT: usize = 2000;
/// Steps of colour for a column of numbers.
const SHADES: usize = 24;

/// The names on the left of rules, each one that is known and stands there once.
fn pairs<'e>(l: &'e Expr, known: &[&str], what: &str) -> Result<Vec<(&'e str, &'e Expr)>, String> {
    let mut v: Vec<(&str, &Expr)> = vec![];
    for r in l.args() {
        let Some((n, x)) = r.args_of("Rule").and_then(|r| Some((r[0].as_str()?, &r[1]))) else { return Err(format!("{r} is no {what} of a chart. Write it as \"{}\" -> ...", known[0])) };
        if !known.contains(&n) {
            return Err(format!("A chart has no {what} \"{n}\". It knows {}", known.join(", ")));
        }
        if v.iter().any(|p| p.0 == n) {
            return Err(format!("\"{n}\" is given twice"));
        }
        v.push((n, x));
    }
    Ok(v)
}
/// Where the values of a column stand on an axis. A text has the place of its first appearance.
struct Places {
    at: Vec<f64>,
    names: Vec<String>,
    /// The places are days.
    date: bool,
}
fn word(v: &Expr) -> String {
    v.as_str().map(String::from).or_else(|| Some(v.args_of("Entity")?.get(1)?.as_str()?.to_string())).unwrap_or_else(|| v.to_string())
}
fn places(c: &Column) -> Result<Places, String> {
    if let Some(v) = c.numbers() {
        return Ok(Places { at: v.into_owned(), names: vec![], date: false });
    }
    if c.kind == "date" {
        return Ok(Places { at: (0..c.len()).map(|k| c.at(k).and_then(|d| crate::draw::date(&d, false)).unwrap_or(f64::NAN)).collect(), names: vec![], date: true });
    }
    let mut found = std::collections::HashMap::new();
    let mut names = vec![];
    let at = (0..c.len()).map(|k| c.at(k).map_or(f64::NAN, |v| *found.entry(word(&v)).or_insert_with_key(|n| { names.push(n.clone()); names.len() as f64 }))).collect();
    Ok(Places { at, names, date: false })
}
fn axis(c: Option<&Column>, p: &Places, (lo, hi): (f64, f64)) -> AxisSpec {
    let label = c.map_or("row".into(), |c| if c.unit.is_empty() { c.name.clone() } else { format!("{} ({})", c.name, c.unit) });
    if p.names.is_empty() {
        return AxisSpec { label, date: p.date, ..AxisSpec::new(lo, hi) };
    }
    let every = p.names.len().div_ceil(24);
    AxisSpec { label, names: p.names.iter().enumerate().step_by(every).map(|(k, n)| (k as f64 + 1.0, n.clone())).collect(), ..AxisSpec::new(0.4, p.names.len() as f64 + 0.6) }
}
pub fn chart(a: &[Expr], q: &Request) -> Result<Scene, String> {
    let [t, roles, layers, options] = a else { return Err("Write it as Chart[table, {\"x\" -> \"day\", \"y\" -> \"price\"}, {\"points\"}, {}]".into()) };
    let t = Table::of(t).ok_or("A chart needs a table: Chart[Tabular[...], ...]")?;
    let (roles, options) = (pairs(roles, ROLES, "role")?, pairs(options, OPTIONS, "option")?);
    let column = |role: &str| match roles.iter().find(|r| r.0 == role) {
        None => Ok(None),
        Some((_, n)) => n.as_str().and_then(|n| t.column(n)).map(Some).ok_or_else(|| format!("The table has no column {}. It has {}", word(n), t.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", "))),
    };
    let layers = layers.args().iter().map(|l| l.as_str().filter(|n| LAYERS.contains(n)).ok_or_else(|| format!("A chart has no layer {l}. It knows {}", LAYERS.join(", ")))).collect::<Result<Vec<_>, _>>()?;
    let has = |n: &str| layers.contains(&n);
    if layers.is_empty() {
        return Err(format!("Say what the chart is made of: {}", LAYERS.join(", ")));
    }
    let y = column("y")?.ok_or("A chart needs a column for y: \"y\" -> \"price\"")?;
    let ys = y.numbers().ok_or_else(|| format!("The column {} for y does not hold numbers", y.name))?;
    let (x, colour, group) = (column("x")?, column("colour")?, column("group")?);
    if group.is_some() && !has("line") {
        return Err("A group says which rows one line goes through, and this chart has no line".into());
    }
    let xs = x.map_or_else(|| Ok(Places { at: (1..=t.rows).map(|k| k as f64).collect(), names: vec![], date: false }), places)?;
    let there = |k: &usize| xs.at[*k].is_finite() && ys[*k].is_finite();
    let all: Vec<usize> = (0..t.rows).filter(there).collect();
    let mut notes = vec![];
    if all.len() < t.rows {
        let n = t.rows - all.len();
        notes.push(format!("{} of {} rows {} no value for x or y and {} left out.", grouped(n), grouped(t.rows), if n == 1 { "has" } else { "have" }, if n == 1 { "is" } else { "are" }));
    }
    // The colour of each row: a series for words, a shade for numbers
    let (mut paints, mut legend) = (vec![Paint::Series(0); t.rows], vec![]);
    let mut series = vec![0usize; t.rows];
    if let Some(c) = colour {
        let without = all.iter().filter(|k| c.missing(**k)).count();
        if without > 0 {
            notes.push(format!("Rows without a value for the colour {}, which are grey: {}.", c.name, grouped(without)));
        }
        if let Some(v) = c.numbers() {
            let (lo, hi) = all.iter().map(|k| v[*k]).filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
            let shade = |v: f64| if hi > lo { ((v - lo) / (hi - lo) * (SHADES - 1) as f64).round() / (SHADES - 1) as f64 } else { 1.0 };
            all.iter().for_each(|k| paints[*k] = if v[*k].is_finite() { Paint::Scale(shade(v[*k])) } else { Paint::Dim });
            if has("line") && group.is_none() {
                return Err(format!("A line has one colour, and {} is a number for every row. Say with \"group\" which rows belong together, or draw points", c.name));
            }
            if lo <= hi {
                notes.push(format!("The colour shows {}{}, from {} (the shade nearest to the ground) to {}.", c.name, if c.unit.is_empty() { String::new() } else { format!(" in {}", c.unit) }, number(lo, 4), number(hi, 4)));
            }
        } else {
            let p = places(c)?;
            if p.date { return Err(format!("The colours of a chart stand for words or numbers, and {} holds dates", c.name)) }
            if p.names.len() > 8 {
                return Err(format!("The column {} has {} different values, and at most eight colours can be told apart", c.name, p.names.len()));
            }
            all.iter().filter(|k| p.at[**k].is_finite()).for_each(|k| { series[*k] = p.at[*k] as usize - 1; paints[*k] = Paint::Series(series[*k]) });
            all.iter().filter(|k| p.at[**k].is_nan()).for_each(|k| paints[*k] = Paint::Dim);
            legend = p.names.into_iter().enumerate().collect();
        }
    }
    let marks = if q.draft { all.len().min(DRAFT) } else { all.len() };
    limits(marks)?;
    // The first, and then evenly through the table
    let shown: Vec<usize> = all.iter().step_by(all.len().div_ceil(marks.max(1)).max(1)).copied().collect();
    // Both axes are those of all rows, so that a draft does not jump
    let xr = if xs.names.is_empty() { span(all.iter().map(|k| xs.at[*k]), false, false)? } else { (0.0, 0.0) };
    let mut ax = axis(x, &xs, xr);
    let yr = span(all.iter().map(|k| ys[*k]), false, has("bars"))?;
    let ay = axis(Some(y), &Places { at: vec![], names: vec![], date: false }, yr);
    let mut items = vec![];
    let label = |k: usize| format!("{}: {}", xs.date.then(|| crate::ticks::moment(xs.at[k])).or_else(|| x.and_then(|x| Some(word(&x.values.at(k)?)))).unwrap_or_else(|| (k + 1).to_string()), number(ys[k], 6));
    if has("bars") {
        if all.len() > 500 {
            return Err(format!("A bar chart shows at most 500 bars, and these are {}. Add the rows up first", grouped(all.len())));
        }
        if all.iter().any(|k| paints[*k] == Paint::Dim) {
            return Err("Some rows have no value for the colour, so nobody could say whose bar it is. Take them out, or leave the colour out".into());
        }
        if all.iter().any(|k| matches!(paints[*k], Paint::Scale(_))) {
            return Err("The bars of a chart are coloured by a column of words, and not of numbers".into());
        }
        let mut seen = std::collections::HashSet::new();
        if let Some(k) = all.iter().find(|k| !seen.insert((xs.at[**k].to_bits(), series[**k]))) {
            return Err(format!("Several rows have the same place, {}. Add them up first, so that every bar is one value", x.and_then(|x| Some(word(&x.values.at(*k)?))).unwrap_or_default()));
        }
        let mut at: Vec<f64> = all.iter().map(|k| xs.at[*k]).collect();
        at.sort_by(f64::total_cmp);
        let near = at.windows(2).map(|w| w[1] - w[0]).filter(|d| *d > 0.0).fold(f64::INFINITY, f64::min);
        let near = if near.is_finite() { near } else { 1.0 };
        let (n, w) = (legend.len().max(1), 0.72 * near / legend.len().max(1) as f64);
        let bar = |k: &usize| { let a = xs.at[*k] - 0.36 * near + w * series[*k] as f64; ([a, a + w, 0.0, ys[*k]], series[*k], label(*k)) };
        let name = |s: usize| legend.get(s).filter(|_| n > 1).map_or(String::new(), |l: &(usize, String)| format!("{}, ", l.1));
        items.push(Item::Bars { bars: all.iter().map(bar).map(|(r, s, l)| (r, s, name(s) + &l)).collect(), horizontal: false, rows: all.iter().map(|k| k + 1).collect(), tell: false });
        if xs.names.is_empty() {
            (ax.lo, ax.hi) = (ax.lo.min(at[0] - 0.6 * near), ax.hi.max(at[at.len() - 1] + 0.6 * near));
        }
    }
    if has("line") {
        let of = group.map(places).transpose()?;
        let mut lines: Vec<((usize, u64), Vec<usize>)> = vec![];
        let mut place = std::collections::HashMap::new();
        let step = all.len().div_ceil(marks.max(1)).max(1);
        // A row without y stays in, because it breaks the line
        for k in (0..t.rows).filter(|k| xs.at[*k].is_finite()).step_by(step) {
            let key = (if paints[k] == Paint::Dim { usize::MAX } else { series[k] }, of.as_ref().map_or(0, |p| p.at[k].to_bits()));
            let n = *place.entry(key).or_insert_with(|| { lines.push((key, vec![])); lines.len() - 1 });
            lines[n].1.push(k);
        }
        for (_, mut rows) in lines {
            rows.sort_by(|a, b| xs.at[*a].total_cmp(&xs.at[*b]));
            let paths: Vec<Vec<P2>> = rows.split(|k| !ys[*k].is_finite()).filter(|p| p.len() > 1).map(|p| p.iter().map(|k| [xs.at[*k], ys[*k]]).collect()).collect();
            if rows.iter().any(|k| paints[*k] != paints[rows[0]] && ys[*k].is_finite()) && colour.is_some() {
                return Err("The rows of one line have different colours. Choose a group whose rows have the same one".into());
            }
            items.push(Item::Lines { style: Style { paint: paints[rows[0]], ..Style::series(0) }, paths });
        }
    }
    if has("points") || has("line") && shown.len() <= 40 {
        let mut by: Vec<(Paint, Vec<usize>)> = vec![];
        for k in &shown {
            match by.iter_mut().find(|b| b.0 == paints[*k]) { Some(b) => b.1.push(*k), None => by.push((paints[*k], vec![*k])) }
        }
        let size = if shown.len() > 500 { 2.0 } else { 4.0 };
        for (paint, rows) in by {
            items.push(Item::Dots { style: Style { paint, ..Style::series(0) }, pts: rows.iter().map(|k| [xs.at[*k], ys[*k]]).collect(), open: false, size, labels: vec![], rows: rows.iter().map(|k| k + 1).collect() });
        }
    }
    let title = options.iter().find(|o| o.0 == "title").map_or_else(|| format!("{} by {}", y.name, x.map_or("row", |x| &x.name)), |o| word(o.1));
    let reason = if shown.len() < all.len() { format!("{} of {} rows are drawn", grouped(shown.len()), grouped(all.len())) } else { "Every value is drawn where the table puts it".into() };
    Ok(Scene {
        title,
        view: View::Flat(Scene2 { x: ax, y: ay, equal: false, axes: true, items, features: vec![], legend, live: false, dress: Dress::default() }),
        status: Status { grade: Grade::Exact, reason },
        notes,
        controls: vec![],
        source: String::new(),
    })
}
