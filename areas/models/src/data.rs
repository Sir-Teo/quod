//! From a table to numbers: which columns are causes, which group is the one that the others are compared with, and which rows
//! are left out because something is missing in them.
use quod_area::tables::{Column, Table};
use quod_area::{draw, fold, say, Cx, No, R};
use quod_expr::Expr;

pub fn s(t: impl Into<String>) -> Expr { Expr::str(t) }
pub fn rule(k: &str, v: Expr) -> Expr { Expr::call("Rule", vec![s(k), v]) }
pub fn num(e: &Expr) -> Option<f64> { draw::num(e) }
/// A list of words, joined as people do.
pub fn listed(v: &[String]) -> String {
    match v { [] => String::new(), [a] => a.clone(), [a @ .., b] => format!("{} and {b}", a.join(", ")) }
}
/// One column of the design: a letter of the model.
#[derive(Clone)]
pub struct Term {
    /// `size`, `city: Rome`, `size and city: Rome`
    pub name: String,
    /// The cause that it belongs to, as it was asked for: `city`, `size*city`
    pub of: usize,
    /// What it is compared with, if it is a group.
    pub against: Option<String>,
    pub unit: String,
}
/// How the values of one column of the table become numbers.
#[derive(Clone)]
pub enum Cause {
    Number(String, String),
    /// The name of the column and its groups; the first is the one that the others are compared with.
    Groups(String, Vec<String>),
}
impl Cause {
    pub fn name(&self) -> &str { match self { Cause::Number(n, _) | Cause::Groups(n, _) => n } }
}
pub struct Design {
    pub causes: Vec<String>,
    /// The columns that each cause is made of: one, or two that work together.
    pub made: Vec<Vec<usize>>,
    pub columns: Vec<Cause>,
    pub terms: Vec<Term>,
    /// Row after row, the constant first if there is one.
    pub x: Vec<f64>,
    pub rows: Vec<usize>,
    pub constant: bool,
    /// Terms that the others settle already.
    pub dropped: Vec<String>,
}
impl Design {
    pub fn p(&self) -> usize { self.terms.len() }
    pub fn n(&self) -> usize { self.rows.len() }
    pub fn row(&self, k: usize) -> &[f64] { &self.x[k * self.p()..(k + 1) * self.p()] }
    /// The numbers of one row from the values of its columns.
    pub fn line(&self, values: &[Vec<f64>]) -> Vec<f64> {
        let mut v = if self.constant { vec![1.0] } else { vec![] };
        for m in &self.made {
            let parts = m.iter().fold(vec![1.0], |a, c| a.iter().flat_map(|x| values[*c].iter().map(move |y| x * y)).collect());
            v.extend(parts);
        }
        v
    }
    pub fn without(&self, of: impl Fn(usize) -> bool) -> (Vec<f64>, usize) {
        let keep: Vec<usize> = (0..self.p()).filter(|k| self.constant && *k == 0 || !of(self.terms[*k].of)).collect();
        ((0..self.n()).flat_map(|r| keep.iter().map(move |k| self.row(r)[*k])).collect(), keep.len())
    }
}
/// The text of a value that names a group.
pub fn group(e: &Expr) -> String {
    if let Some(t) = e.as_str() { return t.trim().to_string() }
    if e.is_sym("True") { return "yes".into() }
    if e.is_sym("False") { return "no".into() }
    if let Some([_, n]) = e.args_of("Entity") { return n.as_str().unwrap_or("").to_string() }
    num(e).map_or_else(|| e.to_string(), |x| x.to_string())
}
/// The groups of a column in order: `no` and `0` first, then by the alphabet.
pub fn groups(c: &Column, rows: &[usize]) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    let mut seen = std::collections::HashSet::new();
    for k in rows { if let Some(x) = c.at(*k) { let g = group(&x); if seen.insert(g.clone()) { v.push(g) } } }
    let none = |t: &str| ["no", "none", "false", "n", "never", "control", "placebo", "0"].contains(&&fold(t)[..]);
    v.sort_by(|a, b| none(b).cmp(&none(a)).then_with(|| a.parse::<f64>().ok().zip(b.parse::<f64>().ok()).and_then(|(x, y)| x.partial_cmp(&y)).unwrap_or_else(|| a.cmp(b))));
    v
}
/// The rows in which nothing is missing in these columns, with a note about the others.
pub fn whole(cx: &mut Cx, t: &Table, need: &[&str]) -> R<Vec<usize>> {
    cx.spend((t.rows * need.len() * 4) as u64)?;
    let cols = need.iter().map(|n| t.need(cx, n)).collect::<R<Vec<_>>>()?;
    let gap = |c: &Column, k: usize| c.missing(k) || c.kind == "text" && c.values.at(k).is_some_and(|v| v.as_str().is_some_and(|v| v.trim().is_empty()));
    let rows: Vec<usize> = (0..t.rows).filter(|k| !cols.iter().any(|c| gap(c, *k))).collect();
    let out = t.rows - rows.len();
    if out > 0 {
        let why: Vec<String> = cols.iter().filter_map(|c| { let n = (0..t.rows).filter(|k| gap(c, *k)).count(); (n > 0).then(|| format!("{} in {n}", c.name)) }).collect();
        cx.note(say!("{out} of {all} rows are left out because a value is missing: {why}", out, all = t.rows, why = listed(&why)));
    }
    Ok(rows)
}
/// Which columns, `size*city` and `size:city` for two that work together.
pub fn names(e: &Expr) -> Vec<String> {
    e.args().iter().filter_map(|x| x.as_str().map(|t| t.trim().to_string())).collect()
}
pub fn design(cx: &mut Cx, t: &Table, y: &[&str], xs: &[String], refs: &Expr, constant: bool) -> R<Design> {
    let mut causes: Vec<Vec<String>> = vec![];
    for x in xs {
        // A column may have the sign in its name
        if t.column(x).is_some() { if !causes.contains(&vec![x.clone()]) { causes.push(vec![x.clone()]) } continue }
        let (sign, both) = if x.contains('*') { ('*', true) } else { (':', false) };
        let v: Vec<String> = x.split(sign).map(|p| p.trim().to_string()).collect();
        if v.len() > 2 { return cx.refuse(No::Unsupported, "Two causes can work together in one term, not three") }
        if both { for p in &v { if !causes.contains(&vec![p.clone()]) { causes.push(vec![p.clone()]) } } }
        if !causes.contains(&v) { causes.push(v) }
    }
    // The single ones first, so that a term of two stands behind its parts
    causes.sort_by_key(Vec::len);
    let mut used: Vec<String> = vec![];
    for c in causes.iter().flatten() { if !used.contains(c) { used.push(c.clone()) } }
    if let Some(d) = used.iter().find(|u| y.contains(&&u[..])) { return cx.refuse(No::Input, say!("{d} cannot be the cause of itself", d)) }
    let need: Vec<&str> = y.iter().copied().chain(used.iter().map(|u| &u[..])).collect();
    let rows = whole(cx, t, &need)?;
    if rows.is_empty() { return cx.refuse(No::Undefined, "No row has a value in every one of these columns") }
    let mut columns = vec![];
    let mut values: Vec<Vec<Vec<f64>>> = vec![];
    for u in &used {
        let c = t.need(cx, u)?.clone();
        if let Some(v) = c.numbers() {
            if rows.iter().any(|k| !v[*k].is_finite()) { return cx.refuse(No::Input, say!("{u} has a value that is no finite number", u)) }
            if rows.iter().all(|k| v[*k] == v[rows[0]]) { return cx.refuse(No::Undefined, say!("{u} is the same in every row, so it can explain nothing", u)) }
            values.push(rows.iter().map(|k| vec![v[*k]]).collect());
            columns.push(Cause::Number(u.clone(), c.unit.clone()));
            continue;
        }
        if c.kind == "date" { return cx.refuse(No::Unsupported, say!("{u} is a date. Make a column of numbers from it first, such as the year or the days since the start", u)) }
        let mut g = groups(&c, &rows);
        let want = refs.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str().is_some_and(|n| fold(n) == fold(u))).and_then(|r| r[1].as_str().map(fold).or_else(|| Some(fold(&group(&r[1])))));
        if let Some(w) = want {
            match g.iter().position(|x| fold(x) == w) { Some(k) => { let r = g.remove(k); g.insert(0, r) } None => return cx.refuse(No::Input, say!("{u} has no group {w}. It has {all}", u, w, all = listed(&g))) }
        }
        if g.len() < 2 { return cx.refuse(No::Undefined, say!("{u} is the same in every row, so it can explain nothing", u)) }
        if g.len() == rows.len() && g.len() > 2 { return cx.refuse(No::Input, say!("{u} is different in every row, like a name. It cannot be compared as groups", u)) }
        if g.len() > 40 { return cx.refuse(No::Unsupported, say!("{u} has {n} groups. Up to 40 are taken", u, n = g.len())) }
        let at: std::collections::HashMap<&str, usize> = g.iter().enumerate().map(|(k, x)| (&x[..], k)).collect();
        values.push(rows.iter().map(|k| { let j = c.at(*k).and_then(|x| at.get(&group(&x)[..]).copied()).unwrap_or(0); (1..g.len()).map(|i| f64::from(u8::from(i == j))).collect() }).collect());
        columns.push(Cause::Groups(u.clone(), g));
    }
    // Two groups without a missing one are said as they are
    for c in &columns { if let Cause::Groups(n, g) = c { cx.note(say!("{n} is compared with {r}, its {why} group", n, r = g[0].clone(), why = if refs.args().iter().filter_map(|r| r.args_of("Rule")).any(|r| r[0].as_str().is_some_and(|x| fold(x) == fold(n))) { "chosen" } else { "first" })) } }
    let made: Vec<Vec<usize>> = causes.iter().map(|c| c.iter().filter_map(|n| used.iter().position(|u| u == n)).collect()).collect();
    let mut terms = vec![];
    if constant { terms.push(Term { name: "constant".into(), of: usize::MAX, against: None, unit: String::new() }) }
    for (of, m) in made.iter().enumerate() {
        let part = |c: usize| match &columns[c] { Cause::Number(n, u) => vec![(n.clone(), None, u.clone())], Cause::Groups(n, g) => g[1..].iter().map(|x| (format!("{n}: {x}"), Some(g[0].clone()), String::new())).collect() };
        let mut all = part(m[0]);
        if let Some(b) = m.get(1) { all = all.iter().flat_map(|x| part(*b).into_iter().map(move |y| (format!("{} with {}", x.0, y.0), None, String::new()))).collect() }
        terms.extend(all.into_iter().map(|(name, against, unit)| Term { name, of, against, unit }));
    }
    let p = terms.len();
    if p > 80 { return cx.refuse(No::Unsupported, say!("That makes {p} figures to find, and up to 80 are taken", p)) }
    let _held = cx.room((rows.len() * p * 8) as u64)?;
    let mut d = Design { causes: causes.iter().map(|c| c.join(" with ")).collect(), made, columns, terms, x: vec![], rows, constant, dropped: vec![] };
    cx.spend((d.n() * p * 3) as u64)?;
    let mut x = Vec::with_capacity(d.n() * p);
    for k in 0..d.n() { let v: Vec<Vec<f64>> = values.iter().map(|c| c[k].clone()).collect(); x.extend(d.line(&v)) }
    d.x = x;
    Ok(d)
}
