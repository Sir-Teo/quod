//! Figures about the columns of a table: how each was read, its statistics, and the same for every group of rows.
use crate::base::*;
use quod_area::tables::{Column, Table};
use quod_area::unit::quantity;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::{Data, Expr};
use std::collections::{HashMap, HashSet};

fn first_value(c: &Column) -> String {
    let Some(v) = (0..c.len()).find_map(|k| if c.missing(k) { None } else { c.values.at(k) }) else { return String::new() };
    v.as_str().map(shown).or_else(|| parts(&v).map(|d| iso(&d))).unwrap_or_else(|| v.to_string())
}
/// How each column was read, before anybody relies on it.
pub fn types(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    cx.spend(20 * (t.columns.len() as u64 + 1))?;
    let words = |f: &dyn Fn(&Column) -> String| Expr::list(t.columns.iter().map(|c| Expr::str(f(c))).collect());
    let kind = |c: &Column| if c.gaps.len() == c.len() { "nothing" } else { match c.kind { "number" => "numbers", "date" => "dates", "truth" => "True or False", "thing" => "things", k => k } };
    let columns = [
        Column::of(cx, "column", &words(&|c| c.name.clone()))?,
        Column::of(cx, "read as", &words(&|c| if c.unit.is_empty() { kind(c).into() } else { format!("{} in {}", kind(c), c.unit) }))?,
        Column::of(cx, "values", &Expr::ints(t.columns.iter().map(|c| (c.len() - c.gaps.len()) as i64).collect()))?,
        Column::of(cx, "missing", &Expr::ints(t.columns.iter().map(|c| c.gaps.len() as i64).collect()))?,
        Column::of(cx, "first value", &words(&|c| first_value(c)))?,
    ];
    Ok(Out::Done(Table::new(columns.to_vec()).expr(cx)?))
}

// ---------- statistics ----------
/// How many decimals these numbers have at most, if they are few enough to be counted in whole units of the last one.
fn places(v: &[f64]) -> Option<i32> {
    let all = |d: i32| v.iter().all(|x| (x * 10f64.powi(d)).abs() < 1e15 && (x * 10f64.powi(d)).round() / 10f64.powi(d) == *x);
    (0..10).find(|d| all(*d))
}
/// 1.2 + 2.5 + 0.99 is 4.69: numbers that somebody has written with a few decimals are added as they were written. For
/// others what each addition loses is carried along, as Neumaier does it.
fn sum(v: &[f64]) -> f64 {
    shared(v, 1)
}
/// The sum divided by `n`, with one rounding if the numbers have few decimals: the mean of 0.1, 0.2 and 0.3 is 0.2.
fn shared(v: &[f64], n: usize) -> f64 {
    if let Some(d) = places(v).filter(|_| (v.len() as u64) < 1 << 40) {
        let all: i128 = v.iter().map(|x| (x * 10f64.powi(d)).round() as i128).sum();
        if all.unsigned_abs() < 1 << 53 && n < 1 << 20 {
            return all as f64 / (10f64.powi(d) * n as f64);
        }
    }
    let (mut s, mut lost) = (0f64, 0f64);
    for x in v {
        let t = s + x;
        lost += if s.abs() >= x.abs() { (s - t) + x } else { (x - t) + s };
        s = t;
    }
    (s + lost) / n as f64
}
/// `None` where there are too few values. `v` is in order.
pub fn statistic(what: &str, v: &[f64]) -> Option<f64> {
    let n = v.len();
    if n == 0 {
        return if matches!(what, "count" | "sum") { Some(0.0) } else { None };
    }
    let mean = || shared(v, n);
    Some(match what {
        "count" => n as f64,
        "sum" => sum(v),
        "mean" => mean(),
        "median" => if n % 2 == 1 { v[n / 2] } else { sum(&[v[n / 2 - 1] / 2.0, v[n / 2] / 2.0]) },
        "smallest" => v[0],
        "largest" => v[n - 1],
        "range" => v[n - 1] - v[0],
        // The inclusive rule of spreadsheets, which Python calls inclusive too
        "first quartile" | "third quartile" => {
            let at = (n - 1) as f64 * if what == "first quartile" { 0.25 } else { 0.75 };
            let (k, part) = (at.floor() as usize, at.fract());
            if part == 0.0 { v[k] } else { sum(&[v[k] * (1.0 - part), v[k + 1] * part]) }
        }
        _ if n < 2 => return None,
        _ => { let m = mean(); (sum(&v.iter().map(|x| (x - m) * (x - m)).collect::<Vec<_>>()) / (n - 1) as f64).sqrt() }
    })
}
fn sorted(c: &Column) -> Vec<f64> {
    let mut v: Vec<f64> = c.numbers().map_or(vec![], |v| v.iter().copied().filter(|x| !x.is_nan()).collect());
    v.sort_by(f64::total_cmp);
    v
}
/// Statistics of all columns that hold numbers.
pub fn summary(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let v: Vec<&Column> = t.columns.iter().filter(|c| c.kind == "number" && c.gaps.len() < c.len()).collect();
    if v.is_empty() {
        return cx.refuse(No::Input, "This table has no column of numbers");
    }
    cx.spend(100 * (v.len() * t.rows) as u64)?;
    let _room = cx.room(8 * t.rows as u64)?;
    let all: Vec<Vec<f64>> = v.iter().map(|c| sorted(c)).collect();
    let mut columns = vec![Column::of(cx, "column", &Expr::list(v.iter().map(|c| Expr::str(heading(c))).collect()))?];
    for what in ["count", "smallest", "mean", "median", "largest", "sum", "standard deviation"] {
        let of = |v: &Vec<f64>| statistic(what, v).map_or_else(|| Expr::call("Missing", vec![]), number);
        columns.push(Column::of(cx, match what { "count" => "values", w => w }, &Expr::list(all.iter().map(of).collect()))?);
    }
    Ok(Out::Done(Table::new(columns).expr(cx)?))
}
/// What stands in the columns of text: how many different ones, and which is the most frequent.
pub fn words(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let v: Vec<&Column> = t.columns.iter().filter(|c| c.kind == "text" && c.gaps.len() < c.len()).collect();
    if v.is_empty() {
        return cx.refuse(No::Input, "This table has no column of text");
    }
    cx.spend(200 * (v.len() * t.rows) as u64)?;
    let _room = cx.room(100 * t.rows as u64)?;
    let all: Vec<_> = v.iter().map(|c| counted(c)).collect();
    let columns = vec![
        Column::of(cx, "column", &Expr::list(v.iter().map(|c| Expr::str(c.name.clone())).collect()))?,
        Column::of(cx, "different", &Expr::ints(all.iter().map(|v| v.len() as i64).collect()))?,
        Column::of(cx, "most frequent", &Expr::list(all.iter().map(|v| Expr::str(v[0].0.clone())).collect()))?,
        Column::of(cx, "times", &Expr::ints(all.iter().map(|v| v[0].1 as i64).collect()))?,
    ];
    Ok(Out::Done(Table::new(columns).expr(cx)?))
}

// ---------- one figure, or one for each group ----------
pub const WHAT: &[&str] = &["mean", "sum", "median", "smallest", "largest", "count", "standard deviation", "range", "first quartile", "third quartile", "different", "most frequent", "missing", "share"];
fn rows_word(of: &str) -> bool {
    matches!(plain(of).as_str(), "rows" | "row" | "lines" | "")
}
/// What is asked of one column, or of the rows themselves, after it is clear that it can be answered.
struct Figure<'t> {
    what: &'static str,
    of: Option<&'t Column>,
    numbers: Vec<f64>,
    whole: bool,
}
impl<'t> Figure<'t> {
    fn new(cx: &mut Cx, t: &'t Table, what: &str, of: &str) -> R<Figure<'t>> {
        let Some(what) = WHAT.iter().find(|w| **w == what).copied() else {
            return cx.refuse(No::Input, say!("{what} is none of the statistics there are: {all}", what, all = WHAT.join(", ")));
        };
        let rows = rows_word(of) && named(t, of).is_none();
        // Without a name it can only be the one column of numbers
        let all: Vec<&Column> = t.columns.iter().filter(|c| c.kind == "number").collect();
        let of = match all[..] {
            _ if rows && matches!(what, "count" | "share") => None,
            [c] if of.is_empty() => Some(c),
            _ if of.is_empty() => return cx.refuse(No::Input, say!("Say of which column: {names}", names = if all.is_empty() { names(t) } else { all.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ") })),
            _ => Some(find(cx, t, of)?),
        };
        let counts = matches!(what, "count" | "different" | "most frequent" | "missing");
        let dates = of.is_some_and(|c| c.kind == "date") && matches!(what, "smallest" | "largest");
        let numbers = match of {
            Some(c) if !counts && !dates => match c.numbers() {
                Some(v) => v.into_owned(),
                None => return cx.refuse(No::Input, say!("The column {name} holds {kind} and no numbers", name = c.name, kind = match c.kind { "date" => "dates", "truth" => "True and False", k => k })),
            },
            _ => vec![],
        };
        if let Some(c) = of.filter(|c| !c.gaps.is_empty() && !matches!(what, "missing")) {
            cx.note(say!("Rows without a value in {name} are left out, {n} of them", n = c.gaps.len(), name = c.name));
        }
        match what {
            "standard deviation" => cx.note("The standard deviation is that of a sample: it divides by one less than the number of values"),
            "first quartile" | "third quartile" => cx.note("Between two values the quartile is found in a straight line, as spreadsheets do"),
            _ => {}
        }
        // Whole numbers have exact sums and keep being whole
        let whole = of.is_none_or(|c| matches!(c.values.as_packed().map(|p| p.data()), Some(Data::I64(_)))) && what != "standard deviation";
        Ok(Figure { what, of, numbers, whole })
    }
    fn name(&self) -> String {
        match (self.of, self.what) { (None, "share") => "share of rows".into(), (None, _) => "rows".into(), (Some(c), "different") => format!("different {}", c.name), (Some(c), w) => format!("{w} of {}", c.name) }
    }
    /// The figure for these rows, and nothing where there are too few values.
    fn of(&self, rows: &[usize]) -> Option<Expr> {
        let Some(c) = self.of else { return Some(Expr::from(rows.len() as i64)) };
        let there = || rows.iter().filter(|k| !c.missing(**k)).copied();
        match self.what {
            "count" => Some(Expr::from(there().count() as i64)),
            "missing" => Some(Expr::from((rows.len() - there().count()) as i64)),
            "different" => Some(Expr::from(there().filter_map(|k| c.at(k)).collect::<HashSet<_>>().len() as i64)),
            "most frequent" => most(there().filter_map(|k| c.at(k))),
            "smallest" | "largest" if c.kind == "date" => { let v = there().filter_map(|k| Some((parts(&c.at(k)?)?, c.at(k)?))); if self.what == "smallest" { v.min_by(|a, b| a.0.cmp(&b.0)) } else { v.max_by(|a, b| a.0.cmp(&b.0)) }.map(|x| x.1) }
            what => {
                let mut v: Vec<f64> = there().map(|k| self.numbers[k]).collect();
                v.sort_by(f64::total_cmp);
                let x = statistic(if what == "share" { "sum" } else { what }, &v)?;
                Some(quantity(if self.whole { number(x) } else { Expr::real(x) }, &c.unit))
            }
        }
    }
    /// A part of the whole in percent, for each group.
    fn shares(&self, cx: &Cx, v: Vec<Option<Expr>>) -> R<Vec<Option<Expr>>> {
        let plain = |e: &Expr| exactly(e.args_of("Quantity").map_or(e, |q| &q[0]));
        let v: Vec<_> = v.iter().map(|e| e.as_ref().and_then(plain).unwrap_or_else(quod_num::Rat::zero)).collect();
        let all = v.iter().fold(quod_num::Rat::zero(), |a, b| &a + b);
        if all.is_zero() || v.iter().any(|x| x.is_neg()) {
            return cx.refuse(No::Undefined, "Parts of a whole need a sum above 0 and no part below 0");
        }
        Ok(v.iter().map(|x| Some(quantity(Expr::real((&(x * &quod_num::Rat::from(100)) / &all).to_f64()), "%"))).collect())
    }
}
/// What stands there most often: one value, or all that stand equally often in one text.
fn most(v: impl Iterator<Item = Expr>) -> Option<Expr> {
    let (mut at, mut n): (HashMap<Expr, usize>, Vec<(Expr, usize)>) = (HashMap::new(), vec![]);
    for e in v {
        match at.get(&e) { Some(k) => n[*k].1 += 1, None => { at.insert(e.clone(), n.len()); n.push((e, 1)) } }
    }
    let top = n.iter().map(|x| x.1).max()?;
    let v: Vec<Expr> = n.into_iter().filter(|x| x.1 == top).map(|x| x.0).collect();
    if let [e] = &v[..] { Some(e.clone()) } else { Some(s(&v.iter().map(word).collect::<Vec<_>>().join(" and "))) }
}
/// The rows of each group, in the order in which the groups first come, with what the rows of it have in common.
pub fn groups(cx: &mut Cx, t: &Table, by: &[usize]) -> R<(Vec<Vec<Expr>>, Vec<Vec<usize>>)> {
    cx.spend(100 * (t.rows * (by.len() + 1)) as u64)?;
    let _room = cx.room(40 * (t.rows * (by.len() + 1)) as u64)?;
    let (mut keys, mut rows, mut at): (Vec<Vec<Expr>>, Vec<Vec<usize>>, HashMap<Vec<Expr>, usize>) = (vec![], vec![], HashMap::new());
    let mut lost = 0usize;
    for k in 0..t.rows {
        let Some(key) = by.iter().map(|b| t.columns[*b].at(k)).collect::<Option<Vec<_>>>() else { lost += 1; continue };
        let j = *at.entry(key.clone()).or_insert_with(|| { keys.push(key); rows.push(vec![]); keys.len() - 1 });
        rows[j].push(k);
    }
    if lost > 0 {
        cx.note(say!("Rows without a value in {name} belong to no group, {n} of them", n = lost, name = by.iter().map(|k| t.columns[*k].name.as_str()).collect::<Vec<_>>().join(" or ")));
    }
    Ok((keys, rows))
}
/// `TabularStatistic[table, "mean", "price", "city"]`
pub fn one(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    cx.spend(200 * t.rows as u64)?;
    let _room = cx.room(16 * t.rows as u64)?;
    let by = finds(cx, &t, &a[3])?;
    if !by.is_empty() {
        return grouped_by(cx, &t, &[(a[1].as_str().unwrap_or(""), a[2].as_str().unwrap_or(""))], &by);
    }
    let f = Figure::new(cx, &t, a[1].as_str().unwrap_or(""), a[2].as_str().unwrap_or(""))?;
    if f.what == "share" {
        return cx.refuse(No::Input, "A share needs groups, such as the share of the sales by city");
    }
    let rows: Vec<usize> = (0..t.rows).collect();
    let Some(v) = f.of(&rows) else { return cx.refuse(No::Undefined, "There are too few values for this") };
    // Where the largest stands is the next thing that people ask
    if let (Some(c), true, false) = (f.of, matches!(f.what, "smallest" | "largest"), t.rows < 2) {
        let at: Vec<usize> = rows.into_iter().filter(|k| c.at(*k).is_some_and(|x| x == v || c.kind == "number" && f.numbers[*k] == exactly(v.args_of("Quantity").map_or(&v, |q| &q[0])).map_or(f64::NAN, |x| x.to_f64()))).collect();
        let who = t.columns.iter().find(|c| c.kind == "text").and_then(|c| c.at(*at.first()?)).map_or(String::new(), |v| format!(" ({})", shown(&word(&v))));
        match at[..] { [] => {} [k] => cx.note(say!("It stands in row {k}{who}", k = k + 1, who)), _ => cx.note(say!("It stands in {n} rows, the first is row {k}{who}", n = at.len(), k = at[0] + 1, who)) }
    }
    // Population (Mio.): the figure is in millions, and only the heading says so
    if let Some((_, u)) = f.of.filter(|c| c.unit.is_empty() && c.kind == "number" && !matches!(f.what, "count" | "different" | "missing")).and_then(|c| c.name.strip_suffix(')')?.rsplit_once('(')) {
        cx.note(say!("The heading says “{u}”, which goes with the figure", u = u.to_string()));
    }
    Ok(Out::Done(v))
}
fn grouped_by(cx: &mut Cx, t: &Table, what: &[(&str, &str)], by: &[usize]) -> R {
    let (keys, rows) = groups(cx, t, by)?;
    let mut columns = vec![];
    for (j, b) in by.iter().enumerate() {
        columns.push(Column::of(cx, &t.columns[*b].name, &list(keys.iter().map(|k| k[j].clone()).collect()))?);
    }
    for (w, of) in what {
        let f = Figure::new(cx, t, w, of)?;
        cx.spend(200 * t.rows as u64)?;
        let mut v: Vec<Option<Expr>> = rows.iter().map(|r| f.of(r)).collect();
        if f.what == "share" {
            v = f.shares(cx, v)?;
        }
        let name = fresh(&columns, &f.name());
        columns.push(Column::of(cx, &name, &list(v.into_iter().map(|x| x.unwrap_or_else(missing)).collect()))?);
    }
    done(cx, Table { rows: keys.len(), columns, about: vec![] })
}
/// `AggregateRows[table, {{"mean", "price"}, {"count", ""}}, {"city"}]`; without groups the table has one row.
pub fn aggregate(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let by = finds(cx, &t, &a[2])?;
    let what: Option<Vec<(&str, &str)>> = a[1].args().iter().map(|x| match x.args_of("List")? { [w, c] => Some((w.as_str()?, c.as_str()?)), _ => None }).collect();
    let Some(what) = what.filter(|w| !w.is_empty()) else {
        return cx.refuse(No::Input, "What to work out is a list such as {{\"mean\", \"price\"}, {\"count\", \"rows\"}}");
    };
    if !by.is_empty() {
        return grouped_by(cx, &t, &what, &by);
    }
    cx.spend(200 * (t.rows * what.len()) as u64)?;
    let all: Vec<usize> = (0..t.rows).collect();
    let mut columns = vec![];
    for (w, of) in what {
        let f = Figure::new(cx, &t, w, of)?;
        if f.what == "share" {
            return cx.refuse(No::Input, "A share needs groups, such as the share of the sales by city");
        }
        let name = fresh(&columns, &f.name());
        columns.push(Column::of(cx, &name, &list(vec![f.of(&all).unwrap_or_else(missing)]))?);
    }
    done(cx, Table::new(columns))
}
/// `PivotTable[table, "sum", "price", "city", "year"]`: a row for each city and a column for each year.
/// What the language calls a statistic.
const FIGURES: &[(&str, &str)] = &[("Total", "sum"), ("Mean", "mean"), ("Median", "median"), ("Min", "smallest"), ("Max", "largest"), ("Length", "count"), ("StandardDeviation", "standard deviation")];
fn figure_of(e: &Expr) -> Option<(&str, &'static str)> {
    let [c, f] = e.args_of("Rule")? else { return None };
    Some((c.as_str()?, FIGURES.iter().find(|x| f.is_sym(x.0) || f.as_str() == Some(x.1))?.1))
}
pub fn is_figure(e: &Expr) -> bool {
    figure_of(e).is_some()
}
/// `PivotTable[table, "row", "column", "value" -> Total]`
pub fn pivot_of(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((c, f)) = figure_of(&a[3]) else { return cx.refuse(No::Input, "The last argument is a column with its figure, such as \"price\" -> Mean") };
    pivot(cx, &[a[0].clone(), Expr::str(f), Expr::str(c), a[1].clone(), a[2].clone()])
}
pub fn pivot(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let [what, of, down, across] = [1, 2, 3, 4].map(|k| a[k].as_str().unwrap_or(""));
    let (r, c) = (finds(cx, &t, &a[3])?, finds(cx, &t, &a[4])?);
    let ([r], [c]) = (&r[..], &c[..]) else { return cx.refuse(No::Input, say!("A cross table needs two columns, one for its rows and one for its columns, and not {down} and {across}", down, across)) };
    if r == c {
        return cx.refuse(No::Input, "The rows and the columns of a cross table need two different columns");
    }
    let f = Figure::new(cx, &t, what, of)?;
    let (keys, rows) = groups(cx, &t, &[*r, *c])?;
    let order = |j: usize| -> Vec<Expr> {
        let mut seen = HashSet::new();
        keys.iter().map(|k| k[j].clone()).filter(|k| seen.insert(k.clone())).collect()
    };
    let (left, mut top) = (order(0), order(1));
    if top.len() > 200 {
        return cx.refuse(No::Input, say!("{name} has {n} different values, which are too many for columns side by side. Swap the two", name = t.columns[*c].name, n = top.len()));
    }
    top.sort_by(|a, b| match (exactly(a.args_of("Quantity").map_or(a, |q| &q[0])), exactly(b.args_of("Quantity").map_or(b, |q| &q[0]))) { (Some(a), Some(b)) => a.cmp(&b), _ => (parts(a), fold(&word(a))).cmp(&(parts(b), fold(&word(b)))) });
    let at: HashMap<(&Expr, &Expr), usize> = keys.iter().enumerate().map(|(k, x)| ((&x[0], &x[1]), k)).collect();
    let mut columns = vec![Column::of(cx, &t.columns[*r].name, &list(left.clone()))?];
    let mut empty = 0usize;
    for h in &top {
        let v: Vec<Expr> = left.iter().map(|l| at.get(&(l, h)).and_then(|k| f.of(&rows[*k])).unwrap_or_else(|| { empty += 1; if matches!(f.what, "count" | "sum") && f.of.is_none() { Expr::from(0) } else { missing() } })).collect();
        let name = fresh(&columns, &word(h));
        columns.push(Column::of(cx, &name, &list(v))?);
    }
    cx.note(say!("Each number is the {what}", what = match f.of { None => "number of rows".to_string(), Some(c) => format!("{} of {}", f.what, c.name) }));
    if empty > 0 && f.of.is_some() {
        cx.note(say!("{n} places have no rows and stay empty", n = empty));
    }
    done(cx, Table::new(columns))
}
/// Pearson's correlation of two columns, over the rows that have both.
pub fn correlation(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let (x, y) = (find(cx, &t, a[1].as_str().unwrap_or(""))?, find(cx, &t, a[2].as_str().unwrap_or(""))?);
    cx.spend(100 * t.rows as u64)?;
    let (Some(u), Some(v)) = (x.numbers(), y.numbers()) else { return cx.refuse(No::Input, say!("A correlation needs two columns of numbers, and {a} and {b} are not both that", a = x.name, b = y.name)) };
    let p: Vec<(f64, f64)> = u.iter().zip(v.iter()).filter(|(a, b)| !a.is_nan() && !b.is_nan()).map(|(a, b)| (*a, *b)).collect();
    let n = p.len() as f64;
    let (mx, my) = (sum(&p.iter().map(|p| p.0).collect::<Vec<_>>()) / n, sum(&p.iter().map(|p| p.1).collect::<Vec<_>>()) / n);
    let of = |f: &dyn Fn(&(f64, f64)) -> f64| sum(&p.iter().map(f).collect::<Vec<_>>());
    let (sx, sy, sxy) = (of(&|p| (p.0 - mx).powi(2)), of(&|p| (p.1 - my).powi(2)), of(&|p| (p.0 - mx) * (p.1 - my)));
    if p.len() < 2 || sx == 0.0 || sy == 0.0 {
        return cx.refuse(No::Undefined, "A correlation needs at least two rows, and values that are not all the same");
    }
    cx.note(say!("Pearson's correlation over {n} rows that have both values: 1 and -1 are straight lines, 0 is no straight line at all. It says nothing about a cause", n = p.len()));
    Ok(Out::Done(Expr::real((sxy / sx.sqrt() / sy.sqrt()).clamp(-1.0, 1.0))))
}
/// `GroupedFigure["mean", {"paris" -> 3, "rome" -> 4, "paris" -> 5}]`: a table that was typed in one line.
pub fn line(cx: &mut Cx, a: &[Expr]) -> R {
    let (of, by) = (a[2].as_str().unwrap_or("number"), a[3].as_str().unwrap_or("name"));
    let (names, numbers): (Vec<Expr>, Vec<Expr>) = a[1].args().iter().filter_map(|r| r.args_of("Rule")).map(|r| (r[0].clone(), r[1].clone())).unzip();
    let t = Table::new(vec![Column::of(cx, by, &list(names))?, Column::of(cx, of, &list(numbers))?]);
    let what = a[0].as_str().unwrap_or("");
    let Out::Done(e) = grouped_by(cx, &t, &[(what, if what == "count" { "rows" } else { of })], &[0])? else { return Ok(Out::Same) };
    let Some(t) = Table::of(&e) else { return Ok(Out::Same) };
    let at = |c: usize, k: usize| t.columns[c].at(k).unwrap_or(Expr::null());
    Ok(Out::Done(Expr::list((0..t.rows).map(|k| Expr::call("Rule", vec![at(0, k), at(1, k)])).collect())))
}
