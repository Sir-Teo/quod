//! Tables as Rust sees them. `Tabular[{{name, kind, unit, values, gaps}, ...}, {"rows" -> n}]` is what is saved and printed;
//! nobody outside this file has to know that form. A column of numbers is one packed list, so a million rows are a few
//! megabytes and add up in a millisecond.
use crate::{say, unit, Cx, No, Out, R};
use quod_expr::{Data, Expr};
use std::borrow::Cow;

/// What the values of a column are. Things are rows of a table of facts, `Entity[...]`.
pub const KINDS: &[&str] = &["number", "text", "truth", "date", "thing"];
/// One column. `values` is a list; what stands in it at the place of a gap means nothing, so go through [`Column::at`].
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub name: String,
    pub kind: &'static str,
    /// Of every number in it, `""` if they are plain.
    pub unit: String,
    pub values: Expr,
    /// The rows without a value, counted from 0, in order.
    pub gaps: Vec<usize>,
}
impl Column {
    /// Numbers of the machine, as they come out of a file or a measurement. No number, `NaN`, is a gap.
    pub fn floats(name: &str, unit: &str, mut v: Vec<f64>) -> Column {
        let gaps: Vec<usize> = (0..v.len()).filter(|k| v[*k].is_nan()).collect();
        gaps.iter().for_each(|k| v[*k] = 0.0);
        Column { name: name.into(), kind: "number", unit: unit.into(), values: Expr::reals(v), gaps }
    }
    /// Values with `Missing[]` for a gap, all of one kind, quantities in the unit of the first.
    pub fn of(cx: &mut Cx, name: &str, list: &Expr) -> R<Column> {
        cx.spend(list.len() as u64)?;
        // Packed numbers have neither gaps nor units, and need no look at each
        if list.as_packed().is_some_and(|p| p.shape().len() == 1 && matches!(p.data(), Data::I64(_) | Data::F64(_))) {
            return Ok(Column { name: name.into(), kind: "number", unit: String::new(), values: list.clone(), gaps: vec![] });
        }
        cx.spend(30 * list.len() as u64)?;
        let all: Vec<Expr> = (0..list.len()).filter_map(|k| list.at(k)).collect();
        let gap = |x: &Expr| x.head_name() == Some("Missing");
        let gaps: Vec<usize> = (0..all.len()).filter(|k| gap(&all[*k])).collect();
        let there: Vec<&Expr> = all.iter().filter(|x| !gap(x)).collect();
        let u = there.iter().find_map(|x| x.args_of("Quantity")).and_then(|q| q[1].as_str()).unwrap_or("").to_string();
        let Some(kind) = KINDS.iter().find(|k| there.iter().all(|x| if **k == "number" { match x.args_of("Quantity") { Some(q) => !u.is_empty() && unit::of(x).is_some() && number(&q[0]).is_some(), None => u.is_empty() && is_cell(x, k) } } else { is_cell(x, k) })) else {
            return cx.refuse(No::Input, say!("The column {name} mixes things of different kinds", name));
        };
        let mut plain = vec![];
        for x in &all {
            plain.push(match x.args_of("Quantity") {
                Some(q) if q[1].as_str() == Some(&u) => q[0].clone(),
                Some(_) => cx.value(&Expr::call("Part", vec![Expr::call("ConvertTo", vec![x.clone(), Expr::str(&*u)]), Expr::from(1)]))?,
                None if gap(x) => match *kind { "text" => Expr::str(""), "number" => Expr::from(0), _ => Expr::sym("False") },
                None => x.clone(),
            });
        }
        Ok(Column { name: name.into(), kind, unit: u, values: packed(plain), gaps })
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Has row `k`, counted from 0, no value?
    pub fn missing(&self, k: usize) -> bool {
        self.gaps.binary_search(&k).is_ok()
    }
    /// The value in row `k` with its unit, or nothing for a gap.
    pub fn at(&self, k: usize) -> Option<Expr> {
        self.values.at(k).filter(|_| !self.missing(k)).map(|v| unit::quantity(v, &self.unit))
    }
    /// All of them as machine numbers in the unit of the column, and no number in a gap, for whoever draws or fits. Sums have
    /// to leave the gaps out themselves. `None` if it is no column of numbers.
    pub fn numbers(&self) -> Option<Cow<'_, [f64]>> {
        if self.kind != "number" {
            return None;
        }
        let mut v = match self.values.as_packed().map(|p| p.data()) {
            Some(Data::F64(v)) if self.gaps.is_empty() => return Some(Cow::Borrowed(v)),
            Some(Data::F64(v)) => v.clone(),
            Some(Data::I64(v)) => v.iter().map(|x| *x as f64).collect(),
            _ => (0..self.len()).map(|k| self.values.at(k).and_then(|x| number(&x)).unwrap_or(f64::NAN)).collect(),
        };
        self.gaps.iter().for_each(|k| if let Some(x) = v.get_mut(*k) { *x = f64::NAN });
        Some(Cow::Owned(v))
    }
    /// The plain list, with units and `Missing[]`.
    pub fn list(&self) -> Expr {
        if self.unit.is_empty() && self.gaps.is_empty() {
            return self.values.clone();
        }
        Expr::list((0..self.len()).map(|k| self.at(k).unwrap_or_else(|| Expr::call("Missing", vec![]))).collect())
    }
}
/// A number as the machine has it: 1/3, Sqrt[2], Pi.
pub(crate) fn number(e: &Expr) -> Option<f64> {
    e.as_real().or_else(|| e.as_rat().map(|r| r.to_f64())).or_else(|| quod_code::compile(std::slice::from_ref(e), &[], &quod_code::standard).ok()?.run::<f64>(&[])?.first().copied())
}
/// In one block of memory if they are all whole, or all of the machine. Nothing else about them changes.
fn packed(v: Vec<Expr>) -> Expr {
    if v.is_empty() {
        return Expr::list(v);
    }
    if let Some(n) = v.iter().map(|x| if x.as_real().is_none() { x.as_i64() } else { None }).collect() {
        return Expr::ints(n);
    }
    match v.iter().map(Expr::as_real).collect() { Some(x) => Expr::reals(x), None => Expr::list(v) }
}
fn is_cell(x: &Expr, kind: &str) -> bool {
    match kind {
        "number" => number(x).is_some(),
        "text" => x.as_str().is_some(),
        "truth" => x.is_sym("True") || x.is_sym("False"),
        "date" => x.head_name() == Some("DateObject"),
        _ => x.head_name() == Some("Entity"),
    }
}
/// Columns that are equally long, and what else is said about the table.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub columns: Vec<Column>,
    pub rows: usize,
    /// Rules with a name on the left; not the number of rows.
    pub about: Vec<Expr>,
}
impl Table {
    /// A table, or nothing if this is none. Its values are not copied.
    pub fn of(e: &Expr) -> Option<Table> {
        let Some([c, about]) = e.args_of("Tabular") else { return None };
        let rows = usize::try_from(crate::forms::said(about, "rows")?.as_i64()?).ok()?;
        if !crate::forms::rules(about) || !c.is_list() {
            return None;
        }
        let one = |c: &Expr| {
            let [name, kind, u, v, gaps] = c.args() else { return None };
            let mut at = (0..gaps.len()).map(|k| usize::try_from(gaps.at(k)?.as_i64()?).ok().filter(|g| (1..=rows).contains(g)).map(|g| g - 1)).collect::<Option<Vec<_>>>()?;
            at.sort();
            at.dedup();
            let kind = KINDS.iter().find(|k| kind.as_str() == Some(k))?;
            let c = Column { name: name.as_str()?.into(), kind, unit: u.as_str().filter(|u| unit::unit(u).is_some())?.into(), values: v.clone(), gaps: at };
            let block = *kind == "number" && v.as_packed().is_some_and(|p| p.shape().len() == 1 && !matches!(p.data(), Data::C64(_)));
            (gaps.is_list() && v.is_list() && v.len() == rows && (c.unit.is_empty() || *kind == "number") && (block || (0..rows).all(|k| c.missing(k) || v.at(k).is_some_and(|x| is_cell(&x, kind))))).then_some(c)
        };
        let columns = c.args().iter().map(one).collect::<Option<Vec<_>>>()?;
        let about = about.args().iter().filter(|r| r.args()[0].as_str() != Some("rows")).cloned().collect();
        (0..columns.len()).all(|k| columns[..k].iter().all(|c| c.name != columns[k].name)).then_some(Table { columns, rows, about })
    }
    /// The value of a session. A table that nobody could read again is a mistake of its author, so it is refused.
    pub fn expr(self, cx: &Cx) -> R<Expr> {
        let one = |c: &Column| Expr::list(vec![Expr::str(&*c.name), Expr::str(c.kind), Expr::str(&*c.unit), c.values.clone(), Expr::ints(c.gaps.iter().map(|g| *g as i64 + 1).collect())]);
        let rows = Expr::call("Rule", vec![Expr::str("rows"), Expr::from(self.rows as i64)]);
        let e = Expr::call("Tabular", vec![Expr::list(self.columns.iter().map(one).collect()), Expr::list([rows].into_iter().chain(self.about).collect())]);
        for (k, c) in self.columns.iter().enumerate() {
            if c.len() != self.rows {
                return cx.refuse(No::Input, "The columns of a table have to be equally long");
            }
            if matches!(c.values.as_packed().map(|p| p.data()), Some(Data::F64(v)) if v.iter().any(|x| !x.is_finite())) {
                return cx.refuse(No::Undefined, say!("The column {name} has an infinite number in it, and a table holds only numbers and gaps", name = c.name));
            }
            if self.columns[..k].iter().any(|d| d.name == c.name) {
                return cx.refuse(No::Input, say!("There are two columns with the name {name}", name = c.name));
            }
        }
        if Table::of(&e).is_some() { Ok(e) } else { cx.refuse(No::Input, "What is said about a table is a list of names with values") }
    }
    pub fn new(columns: Vec<Column>) -> Table {
        Table { rows: columns.first().map_or(0, Column::len), columns, about: vec![] }
    }
    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.name == name)
    }
    /// As [`Table::column`], or a sentence with the names that there are.
    pub fn need(&self, cx: &Cx, name: &str) -> R<&Column> {
        match self.column(name) {
            Some(c) => Ok(c),
            None => cx.refuse(No::Input, say!("The table has no column {name}. It has {names}", name, names = self.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", "))),
        }
    }
}

// ---------- the entries ----------
pub(crate) fn formed(e: &Expr) -> bool {
    // As it is typed: columns with their names, which the function puts into the form above
    Table::of(e).is_some() || e.len() == 1 && crate::forms::rules(&e.args()[0])
}
pub(crate) fn said(e: &Expr) -> String {
    let Some(t) = Table::of(e) else { return e.to_string() };
    let one = |c: &Column| if c.unit.is_empty() { c.name.clone() } else { format!("{} in {}", c.name, c.unit) };
    let all: Vec<String> = t.columns.iter().take(12).map(one).collect();
    format!("a table of {} {} with {}{}", grouped(t.rows), if t.rows == 1 { "row" } else { "rows" }, if all.is_empty() { "no column".into() } else { all.join(", ") }, if t.columns.len() > 12 { format!(" and {} more", t.columns.len() - 12) } else { String::new() })
}
/// 1,000,000 and not 1000000.
pub fn grouped(n: usize) -> String {
    let t = n.to_string();
    t.char_indices().map(|(k, c)| if k > 0 && (t.len() - k) % 3 == 0 { format!(",{c}") } else { c.to_string() }).collect()
}
pub(crate) fn make(cx: &mut Cx, a: &[Expr]) -> R {
    // One that is a table already stays as it is
    if Table::of(&Expr::call("Tabular", a.to_vec())).is_some() {
        return Ok(Out::Same);
    }
    let names: Vec<&str> = a[1].args().iter().filter_map(Expr::as_str).collect();
    if !names.is_empty() && names.len() == a[1].len() {
        return rows(cx, &a[0], &names);
    }
    if !crate::forms::rules(&a[1]) {
        return cx.refuse(No::Input, "What is said about a table is a list of names with values");
    }
    let mut columns = vec![];
    for c in a[0].args() {
        let Some([name, v]) = c.args_of("Rule").filter(|c| c[0].as_str().is_some() && c[1].is_list()) else {
            return cx.refuse(No::Input, "A table is made of columns, each a name and its values, or of rows and the names of their columns");
        };
        columns.push(Column::of(cx, name.as_str().unwrap_or(""), v)?);
    }
    let about = a[1].args().iter().filter(|r| r.args()[0].as_str() != Some("rows")).cloned().collect();
    Ok(Out::Done(Table { about, ..Table::new(columns) }.expr(cx)?))
}
fn rows(cx: &mut Cx, all: &Expr, names: &[&str]) -> R {
    cx.spend(20 * (all.len() * names.len()) as u64)?;
    let rows: Vec<Expr> = (0..all.len()).filter_map(|k| all.at(k)).collect();
    if let Some(k) = rows.iter().position(|r| !r.is_list() || r.len() != names.len()) {
        return cx.refuse(No::Input, say!("Row {k} does not have {n} values, one for each name", k = k + 1, n = names.len()));
    }
    let mut columns = vec![];
    for (k, name) in names.iter().enumerate() {
        columns.push(Column::of(cx, name, &packed(rows.iter().filter_map(|r| r.at(k)).collect()))?);
    }
    Ok(Out::Done(Table::new(columns).expr(cx)?))
}
pub(crate) fn column(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let c = t.need(cx, a[1].as_str().unwrap_or(""))?;
    cx.spend(if c.unit.is_empty() && c.gaps.is_empty() { 1 } else { 10 * c.len() as u64 })?;
    Ok(Out::Done(c.list()))
}
pub(crate) fn plain(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    cx.spend(20 * (t.rows * t.columns.len()) as u64)?;
    let _room = cx.room(64 * (t.rows * t.columns.len()) as u64)?;
    let columns: Vec<Expr> = t.columns.iter().map(Column::list).collect();
    Ok(Out::Done(Expr::list((0..t.rows).map(|k| Expr::list(columns.iter().filter_map(|c| c.at(k)).collect())).collect())))
}
pub(crate) fn long(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1)?;
    match Table::of(&a[0]) { Some(t) => Ok(Out::Done(Expr::from(t.rows as i64))), None => Ok(Out::Same) }
}
