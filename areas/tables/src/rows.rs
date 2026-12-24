//! Rows and columns: which are kept, in which order, joined, added, renamed. Every step that can lose a row says how many it kept.
use crate::base::*;
use crate::stat::groups;
use quod_area::tables::{Column, Table};
use quod_area::unit::{self, quantity};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

fn yes(e: &Expr) -> bool {
    e.is_sym("True")
}
/// A whole number from 0 on.
fn count(cx: &Cx, e: &Expr) -> R<usize> {
    match e.as_i64().and_then(|n| usize::try_from(n).ok()) { Some(n) => Ok(n), None => cx.refuse(No::Input, "The number of rows is a whole number that is not negative") }
}

// ---------- which rows ----------
/// Tests as they stand in a call: `{"age", ">", 30}`, `{"city", "in", {"Paris", "Rome"}}`, `{"age", "between", {20, 30}}`,
/// `{"name", "contains", "an"}`, `{"age", "missing"}`, and `{"and", a, b}`, `{"or", a, b}`, `{"not", a}` of them.
pub const TESTS: &[&str] = &[">", ">=", "<", "<=", "=", "!=", "in", "not in", "between", "contains", "begins with", "ends with", "missing", "present"];
/// For every row: does the test hold? Nothing where a value is missing, so such a row is neither here nor there.
fn holds(cx: &mut Cx, t: &Table, e: &Expr, gone: &mut Vec<(String, usize)>) -> R<Vec<Option<bool>>> {
    let bad = |cx: &Cx| cx.refuse(No::Input, say!("{e} is no test of a row. Write it as {{\"age\", \">\", 30}}, with one of {all}", e = e.text(80).0, all = TESTS.join(", ")));
    let Some([first, rest @ ..]) = e.args_of("List") else { return bad(cx) };
    if let (Some(w @ ("and" | "or" | "not")), true) = (first.as_str(), rest.iter().all(Expr::is_list)) {
        if rest.is_empty() || w == "not" && rest.len() != 1 {
            return bad(cx);
        }
        let mut all = vec![];
        for r in rest {
            all.push(holds(cx, t, r, gone)?);
        }
        let of = |k: usize| {
            let v = || all.iter().map(move |a| a[k]);
            match w {
                "not" => all[0][k].map(|b| !b),
                "and" => if v().any(|b| b == Some(false)) { Some(false) } else if v().any(|b| b.is_none()) { None } else { Some(true) },
                _ => if v().any(|b| b == Some(true)) { Some(true) } else if v().any(|b| b.is_none()) { None } else { Some(false) },
            }
        };
        return Ok((0..t.rows).map(of).collect());
    }
    let (Some(name), Some([op, value @ ..])) = (first.as_str(), Some(rest)) else { return bad(cx) };
    let Some(op) = op.as_str().and_then(|o| TESTS.iter().find(|t| **t == o)).copied() else { return bad(cx) };
    let c = find(cx, t, name)?;
    cx.spend(30 * t.rows as u64)?;
    if let ("missing" | "present", []) = (op, value) {
        return Ok((0..t.rows).map(|k| Some(c.missing(k) == (op == "missing"))).collect());
    }
    let [value] = value else { return bad(cx) };
    if !c.gaps.is_empty() && !gone.iter().any(|g| g.0 == c.name) {
        gone.push((c.name.clone(), c.gaps.len()));
    }
    let there = |f: &dyn Fn(usize) -> bool| (0..t.rows).map(|k| (!c.missing(k)).then(|| f(k))).collect::<Vec<_>>();
    if let "contains" | "begins with" | "ends with" = op {
        let Some(v) = value.as_str().map(fold) else { return bad(cx) };
        return Ok(there(&|k| { let x = c.at(k).map_or(String::new(), |x| fold(&word(&x))); match op { "contains" => x.contains(&v), "begins with" => x.starts_with(&v), _ => x.ends_with(&v) } }));
    }
    let many = matches!(op, "in" | "not in" | "between");
    if many != value.is_list() || op == "between" && value.len() != 2 {
        return bad(cx);
    }
    let mut v = vec![];
    for x in if many { (0..value.len()).filter_map(|k| value.at(k)).collect() } else { vec![value.clone()] } {
        v.push(Against::new(cx, c, &x, matches!(op, "=" | "!=" | "in" | "not in"))?);
    }
    if matches!(op, "=" | "in") {
        for (x, e) in v.iter().zip(if many { value.args() } else { std::slice::from_ref(value) }) {
            if c.kind == "text" && !(0..t.rows).any(|k| x.of(c, k) == Some(Ordering::Equal)) {
                let all = counted(c);
                let some = all.iter().take(8).map(|x| shown(&x.0)).collect::<Vec<_>>().join(", ");
                cx.note(say!("Nothing in {name} is “{v}”. There are: {some}{more}", name = c.name, v = word(e), some, more = if all.len() > 8 { ", ..." } else { "" }));
            }
        }
    }
    let (first, last) = (&v[..1], v.last());
    let one = |k: usize| first.first().and_then(|x| x.of(c, k));
    Ok((0..t.rows).map(|k| Some(match op {
        ">" => one(k)? == Ordering::Greater,
        ">=" => one(k)? != Ordering::Less,
        "<" => one(k)? == Ordering::Less,
        "<=" => one(k)? != Ordering::Greater,
        "=" => one(k)? == Ordering::Equal,
        "!=" => one(k)? != Ordering::Equal,
        "between" => one(k)? != Ordering::Less && last?.of(c, k)? != Ordering::Greater,
        _ => { let x: Option<Vec<Ordering>> = v.iter().map(|x| x.of(c, k)).collect(); x?.contains(&Ordering::Equal) == (op == "in") }
    })).collect())
}
/// What the values of a column are held against.
enum Against {
    Number(Rat, f64),
    Text(String),
    Day(Vec<i64>),
    Same(Expr),
}
impl Against {
    fn new(cx: &mut Cx, c: &Column, e: &Expr, same: bool) -> R<Against> {
        let holds = match c.kind { "number" => "numbers", "date" => "dates", "truth" => "True and False", k => k };
        let no = |cx: &Cx| cx.refuse(No::Input, say!("{name} holds {holds}, and {v} is none of that kind", name = c.name, holds, v = word(e)));
        Ok(match c.kind {
            "number" => {
                let q = match e.args_of("Quantity") {
                    Some([_, u]) if u.as_str() != Some(&c.unit) => {
                        if c.unit.is_empty() {
                            cx.note(say!("{name} has no unit in the table. Its numbers are taken as {u}", name = c.name, u = u.clone()));
                            e.args()[0].clone()
                        } else {
                            let v = cx.value(&Expr::call("ConvertTo", vec![e.clone(), s(&c.unit)]))?;
                            v.args_of("Quantity").map_or(v.clone(), |q| q[0].clone())
                        }
                    }
                    Some([v, _]) => v.clone(),
                    _ if !c.unit.is_empty() && e.as_rat().is_some_and(|r| !r.is_zero()) => {
                        cx.note(say!("{v} is taken as {q}, because {name} is in {u}", v = e.clone(), q = word(&quantity(e.clone(), &c.unit)), name = c.name, u = c.unit));
                        e.clone()
                    }
                    _ => e.clone(),
                };
                match exactly(&q) { Some(r) => { let x = r.to_f64(); Against::Number(r, x) } None => return no(cx) }
            }
            "text" if !same => return cx.refuse(No::Input, say!("{name} holds text, and more or less than something needs numbers or dates", name = c.name)),
            "text" => match e.as_str() { Some(t) => Against::Text(plain(t)), None => Against::Text(plain(&word(e))) },
            // A year alone, or a month such as "2024-03"
            "date" => match parts(e).or_else(|| Some(vec![e.as_i64().filter(|y| (1..10_000).contains(y))?])).or_else(|| e.as_str()?.split('-').map(|n| n.parse().ok()).collect()) { Some(d) if !d.is_empty() => Against::Day(d), _ => return no(cx) },
            "truth" if yes(e) || e.is_sym("False") => Against::Same(e.clone()),
            "truth" => return no(cx),
            _ => Against::Same(e.clone()),
        })
    }
    /// How the value in row `k` stands to it. A date is compared as far as the question goes: 2024-03-05 is in 2024.
    fn of(&self, c: &Column, k: usize) -> Option<Ordering> {
        let v = c.values.at(k).filter(|_| !c.missing(k))?;
        match self {
            Against::Number(r, x) => match v.as_real() { Some(y) => y.partial_cmp(x), None => v.as_i64().filter(|n| n.unsigned_abs() < 1 << 53).map(|n| (n as f64).partial_cmp(x)).unwrap_or_else(|| Some(v.as_rat()?.cmp(r))) },
            Against::Text(t) => Some(plain(v.as_str()?).cmp(t)),
            Against::Day(d) => { let p = parts(&v)?; Some(p[..d.len().min(p.len())].cmp(&d[..d.len().min(p.len())])) }
            Against::Same(e) => Some(if v == *e { Ordering::Equal } else { Ordering::Less }),
        }
    }
}
pub fn select(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let mut gone = vec![];
    let v = holds(cx, &t, &a[1], &mut gone)?;
    let rows: Vec<usize> = (0..t.rows).filter(|k| v[*k] == Some(true)).collect();
    kept(cx, t.rows, rows.len());
    let open = v.iter().filter(|b| b.is_none()).count();
    if open > 0 {
        let names = gone.iter().map(|g| g.0.as_str()).collect::<Vec<_>>().join(" or ");
        cx.note(if open == 1 { say!("One of those dropped has no value in {names}, so nobody can say whether it belongs here", names) } else { say!("{open} of those dropped have no value in {names}, so nobody can say whether they belong here", open, names) });
    }
    let t = pick(cx, &t, &rows)?;
    done(cx, t)
}

/// The part of the rows for which a test holds, in percent.
pub fn part(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let mut gone = vec![];
    let v = holds(cx, &t, &a[1], &mut gone)?;
    let (n, open) = (v.iter().filter(|b| **b == Some(true)).count(), v.iter().filter(|b| b.is_none()).count());
    if t.rows == open {
        return cx.refuse(No::Undefined, "No row has a value there, so there is nothing to take a part of");
    }
    cx.note(say!("{n} of {m} rows", n, m = t.rows - open));
    if open > 0 {
        cx.note(say!("Rows without a value there are not counted at all, {open} of them", open));
    }
    Ok(Out::Done(quantity(Expr::real((&Rat::from(100 * n as i64) / &Rat::from((t.rows - open) as i64)).to_f64()), "%")))
}

// ---------- in which order ----------
/// The order of the rows by a column, from the smallest. Text goes by the alphabet without regard to capitals.
fn compare<'c>(c: &'c Column) -> Box<dyn Fn(usize, usize) -> Ordering + 'c> {
    if c.kind == "number" {
        // Whole numbers that a machine number cannot hold are compared as they are
        let big = matches!(c.values.as_packed().map(|p| p.data()), Some(quod_expr::Data::I64(v)) if v.iter().any(|n| n.unsigned_abs() >= 1 << 53)) || c.values.as_packed().is_none();
        if big {
            let v: Vec<Option<Rat>> = (0..c.len()).map(|k| exactly(&c.values.at(k)?)).collect();
            return Box::new(move |i, j| v[i].cmp(&v[j]));
        }
        let v = c.numbers().unwrap_or_default();
        return Box::new(move |i, j| v[i].total_cmp(&v[j]));
    }
    let v: Vec<(Vec<i64>, String)> = (0..c.len()).map(|k| match c.at(k) { None => (vec![], String::new()), Some(e) => match parts(&e) { Some(d) => (d, String::new()), None => (vec![], fold(&word(&e))) } }).collect();
    Box::new(move |i, j| v[i].cmp(&v[j]))
}
fn ordered(cx: &mut Cx, t: &Table, by: &[(usize, bool)]) -> R<Vec<usize>> {
    cx.spend(300 * (t.rows * (1 + by.len())) as u64)?;
    let _room = cx.room(64 * (t.rows * (1 + by.len())) as u64)?;
    let keys: Vec<_> = by.iter().map(|(k, down)| (&t.columns[*k], *down, compare(&t.columns[*k]))).collect();
    let mut order: Vec<usize> = (0..t.rows).collect();
    order.sort_by(|i, j| keys.iter().map(|(c, down, f)| c.missing(*i).cmp(&c.missing(*j)).then_with(|| if *down { f(*j, *i) } else { f(*i, *j) })).find(|o| o.is_ne()).unwrap_or(Ordering::Equal));
    Ok(order)
}
/// `TabularSort[table, "price", Descending -> True]`: rows that are equal there keep their order.
pub fn sort(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let by = finds(cx, &t, &a[1])?;
    if by.is_empty() || a[2].is_list() && a[2].len() != by.len() {
        return cx.refuse(No::Input, "Say by which columns, and for each one whether it goes down");
    }
    let by: Vec<(usize, bool)> = by.iter().enumerate().map(|(k, c)| (*c, if a[2].is_list() { yes(&a[2].args()[k]) } else { yes(&a[2]) })).collect();
    let order = ordered(cx, &t, &by)?;
    for c in by.iter().map(|b| &t.columns[b.0]).filter(|c| !c.gaps.is_empty()) {
        cx.note(say!("Rows without a value in {name} come last, {n} of them", name = c.name, n = c.gaps.len()));
    }
    let t = pick(cx, &t, &order)?;
    done(cx, t)
}
/// The rows with the largest or smallest values, the most extreme first. All that are as good as the last one come too.
pub fn top(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let by = finds(cx, &t, &a[1])?;
    let (n, small) = (count(cx, &a[2])?, yes(&a[3]));
    let [k] = by[..] else { return cx.refuse(No::Input, "Say by which one column") };
    let c = &t.columns[k];
    if !matches!(c.kind, "number" | "date") {
        return cx.refuse(No::Input, say!("The column {name} holds neither numbers nor dates, so nothing in it is the largest", name = c.name));
    }
    let within = finds(cx, &t, &a[4])?;
    if !within.is_empty() {
        let (_, groups) = groups(cx, &t, &within)?;
        let order = ordered(cx, &t, &[(k, !small)])?;
        let mut place = vec![0; t.rows];
        order.iter().enumerate().for_each(|(j, r)| place[*r] = j);
        let f = compare(c);
        let mut rows = vec![];
        for g in groups {
            let mut g: Vec<usize> = g.into_iter().filter(|r| !c.missing(*r)).collect();
            g.sort_by_key(|r| place[*r]);
            let m = (0..g.len()).take_while(|j| *j < n || n > 0 && f(g[*j], g[n - 1]).is_eq()).count();
            rows.extend(&g[..m]);
        }
        kept(cx, t.rows, rows.len());
        let t = pick(cx, &t, &rows)?;
        return done(cx, t);
    }
    let order: Vec<usize> = ordered(cx, &t, &[(k, !small)])?.into_iter().filter(|r| !c.missing(*r)).collect();
    let f = compare(c);
    let mut m = n.min(order.len());
    while m > 0 && m < order.len() && f(order[m], order[m - 1]).is_eq() {
        m += 1;
    }
    if m > n {
        cx.note(say!("{m} rows are shown, because the last of them are equal in {name}", m, name = c.name));
    } else if m < n {
        cx.note(say!("Only {m} rows have a value in {name}", m, name = c.name));
    } else if !c.gaps.is_empty() {
        cx.note(say!("Rows without a value in {name} are left out, {n} of them", n = c.gaps.len(), name = c.name));
    }
    let t = pick(cx, &t, &order[..m])?;
    done(cx, t)
}
/// The first rows, or the last with a number below 0.
pub fn take(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let Some(n) = a[1].as_i64() else { return cx.refuse(No::Input, "The number of rows is a whole number") };
    let m = usize::try_from(n.unsigned_abs()).unwrap_or(usize::MAX).min(t.rows);
    let rows: Vec<usize> = if n < 0 { (t.rows - m..t.rows).collect() } else { (0..m).collect() };
    kept(cx, t.rows, m);
    let t = pick(cx, &t, &rows)?;
    done(cx, t)
}
/// Some rows by chance, each of them at most once, in the order of the table.
pub fn sample(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let n = count(cx, &a[1])?;
    if n > t.rows {
        return cx.refuse(No::Input, say!("The table has only {m} rows, and each can be taken once", m = t.rows));
    }
    cx.spend(20 * t.rows as u64)?;
    cx.rests_on(quod_area::Basis::Sampled);
    let mut r = cx.random("rows")?;
    let mut all: Vec<usize> = (0..t.rows).collect();
    for k in 0..n {
        let j = k + r.below((t.rows - k) as u64) as usize;
        all.swap(k, j);
    }
    all.truncate(n);
    all.sort();
    kept(cx, t.rows, n);
    let t = pick(cx, &t, &all)?;
    done(cx, t)
}

// ---------- columns ----------
pub fn columns(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let v = finds(cx, &t, &a[1])?;
    cx.spend(1)?;
    done(cx, Table { columns: v.iter().map(|k| t.columns[*k].clone()).collect(), rows: t.rows, about: t.about })
}
pub fn delete_columns(cx: &mut Cx, a: &[Expr]) -> R {
    let mut t = table(cx, &a[0])?;
    let v = finds(cx, &t, &a[1])?;
    let mut k = 0;
    t.columns.retain(|_| { k += 1; !v.contains(&(k - 1)) });
    cx.spend(1)?;
    done(cx, t)
}
/// `RenameColumns[table, {"price" -> "cost"}]`
pub fn rename(cx: &mut Cx, a: &[Expr]) -> R {
    let mut t = table(cx, &a[0])?;
    for r in a[1].args() {
        let Some((old, new)) = r.args_of("Rule").and_then(|r| Some((r[0].as_str()?, r[1].as_str()?))) else { return cx.refuse(No::Input, "New names are written as {\"price\" -> \"cost\"}") };
        let c = find(cx, &t, old)?.name.clone();
        t.columns.iter_mut().filter(|x| x.name == c).for_each(|x| x.name = new.into());
    }
    cx.spend(1)?;
    done(cx, t)
}
pub fn keys(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    cx.spend(1)?;
    Ok(Out::Done(list(t.columns.iter().map(|c| s(&c.name)).collect())))
}
/// `AddColumn[table, "total", "price * amount"]`
pub fn add(cx: &mut Cx, a: &[Expr]) -> R {
    let mut t = table(cx, &a[0])?;
    let (name, text) = (a[1].as_str().unwrap_or(""), a[2].as_str().unwrap_or(""));
    let sum = match crate::sum::read(&t, text) { Ok(s) => s, Err(m) => return cx.refuse(No::Input, m) };
    cx.spend(400 * (t.rows * (1 + text.len() / 4)) as u64)?;
    let mut used = vec![];
    sum.columns(&mut used);
    let open: usize = (0..t.rows).filter(|k| used.iter().any(|c| t.columns[*c].missing(*k))).count();
    let v = sum.all(cx, &t)?;
    if open > 0 {
        cx.note(say!("Rows without a value for it have no {name}, {n} of them", n = open, name));
    }
    let zero = v.iter().filter(|e| e.head_name() == Some("Missing")).count() - open;
    if zero > 0 {
        cx.note(say!("Where this would be a division by 0, {name} is empty, {n} times", n = zero, name));
    }
    let name = fresh(&t.columns, name);
    t.columns.push(Column::of(cx, &name, &list(v))?);
    done(cx, t)
}
/// The month, the year or the day of the week of each date in a column, as a column of its own.
pub fn of_date(cx: &mut Cx, a: &[Expr]) -> R {
    let mut t = table(cx, &a[0])?;
    let (name, what) = (a[1].as_str().unwrap_or(""), a[2].as_str().unwrap_or(""));
    let c = find(cx, &t, name)?.clone();
    if c.kind != "date" {
        return cx.refuse(No::Input, say!("The column {name} holds no dates", name = c.name));
    }
    cx.spend(20 * t.rows as u64)?;
    const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
    let mut v = vec![];
    for k in 0..t.rows {
        let Some(d) = c.at(k).and_then(|e| parts(&e)).filter(|d| d.len() > 2) else { v.push(missing()); continue };
        v.push(match what {
            "year" => Expr::from(d[0]),
            "quarter" => s(&format!("{} Q{}", d[0], (d[1] + 2) / 3)),
            "month" => s(&iso(&d[..2])),
            "weekday" => s(DAYS[(day_number(&d) + 3).rem_euclid(7) as usize]),
            _ => return cx.refuse(No::Input, "A date has a year, a quarter, a month and a weekday"),
        });
    }
    let name = fresh(&t.columns, what);
    t.columns.push(Column::of(cx, &name, &list(v))?);
    done(cx, t)
}
/// The sum of all values up to each row.
pub fn running(cx: &mut Cx, a: &[Expr]) -> R {
    let mut t = table(cx, &a[0])?;
    let c = find(cx, &t, a[1].as_str().unwrap_or(""))?.clone();
    if c.kind != "number" {
        return cx.refuse(No::Input, say!("The column {name} holds no numbers", name = c.name));
    }
    cx.spend(100 * t.rows as u64)?;
    let mut at = Rat::zero();
    let whole = c.values.as_packed().is_some_and(|p| matches!(p.data(), quod_expr::Data::I64(_)));
    let mut v = vec![];
    for k in 0..t.rows {
        v.push(match c.values.at(k).filter(|_| !c.missing(k)).and_then(|e| exactly(&e)) { Some(x) => { at = &at + &x; quantity(if whole { Expr::rat(at.clone()) } else { Expr::real(at.to_f64()) }, &c.unit) } None => missing() });
    }
    if !c.gaps.is_empty() {
        cx.note(say!("Rows without a value in {name} add nothing, {n} of them", n = c.gaps.len(), name = c.name));
    }
    let name = fresh(&t.columns, &format!("running total of {}", c.name));
    t.columns.push(Column::of(cx, &name, &list(v))?);
    done(cx, t)
}
/// Each column becomes a row.
pub fn transpose(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    if t.rows > 200 || t.columns.is_empty() {
        return cx.refuse(No::Unsupported, say!("A table of {n} rows would become one of as many columns, and 200 is the most", n = t.rows));
    }
    cx.spend(100 * (t.rows * t.columns.len()) as u64)?;
    let rest = &t.columns[1..];
    let same = rest.iter().all(|c| c.kind == "number") && rest.windows(2).all(|w| w[0].unit == w[1].unit);
    let mut out = vec![Column::of(cx, &t.columns[0].name, &list(rest.iter().map(|c| s(&c.name)).collect()))?];
    for k in 0..t.rows {
        let name = fresh(&out, &t.columns[0].at(k).map_or(format!("row {}", k + 1), |v| word(&v)));
        let v = rest.iter().map(|c| c.at(k).map_or_else(missing, |v| if same { v } else { s(&word(&v)) })).collect();
        out.push(Column::of(cx, &name, &list(v))?);
    }
    if !same {
        cx.note("The columns hold different things, so what stands in the rows now is text");
    }
    done(cx, Table { rows: rest.len(), columns: out, about: vec![] })
}

// ---------- gaps, repeats and doubtful values ----------
/// How many values are missing in each column.
pub fn gaps(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    cx.spend(20 * (t.rows + t.columns.len()) as u64)?;
    let v: Vec<Expr> = t.columns.iter().map(|c| Expr::from(c.gaps.len() as i64)).collect();
    let all: usize = t.columns.iter().map(|c| c.gaps.len()).sum();
    let rows = (0..t.rows).filter(|k| t.columns.iter().any(|c| c.missing(*k))).count();
    cx.note(match all { 0 => say!("No value is missing in {rows} rows", rows = t.rows), _ => say!("{all} of {places} values are missing. {full} of {rows} rows are complete", all, places = t.rows * t.columns.len(), full = t.rows - rows, rows = t.rows) });
    let share: Vec<f64> = t.columns.iter().map(|c| if t.rows == 0 { 0.0 } else { (&Rat::from(100 * c.gaps.len() as i64) / &Rat::from(t.rows as i64)).to_f64() }).collect();
    let columns = vec![
        Column::of(cx, "column", &list(t.columns.iter().map(|c| s(&c.name)).collect()))?,
        Column::of(cx, "missing", &list(v))?,
        Column::floats("part of all rows", "%", share),
    ];
    done(cx, Table::new(columns))
}
/// Rows with a value in each of these columns, or in all columns if none are named.
pub fn complete(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let v = finds(cx, &t, &a[1])?;
    cx.spend(20 * (t.rows * t.columns.len()) as u64)?;
    let v = if v.is_empty() { (0..t.columns.len()).collect() } else { v };
    let rows: Vec<usize> = (0..t.rows).filter(|k| !v.iter().any(|c| t.columns[*c].missing(*k))).collect();
    kept(cx, t.rows, rows.len());
    let t = pick(cx, &t, &rows)?;
    done(cx, t)
}
/// Which rows are repeats of an earlier one in these columns.
fn repeats(cx: &mut Cx, t: &Table, by: &Expr) -> R<Vec<Option<usize>>> {
    let v = finds(cx, t, by)?;
    let v: Vec<usize> = if v.is_empty() { (0..t.columns.len()).collect() } else { v };
    cx.spend(60 * (t.rows * (v.len() + 1)) as u64)?;
    let _room = cx.room(60 * (t.rows * (v.len() + 1)) as u64)?;
    let mut seen: HashMap<Vec<Option<Expr>>, usize> = HashMap::new();
    Ok((0..t.rows).map(|k| {
        let key: Vec<Option<Expr>> = v.iter().map(|c| t.columns[*c].at(k)).collect();
        match seen.get(&key) { Some(j) => Some(*j), None => { seen.insert(key, k); None } }
    }).collect())
}
pub fn distinct(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let v = repeats(cx, &t, &a[1])?;
    let rows: Vec<usize> = (0..t.rows).filter(|k| v[*k].is_none()).collect();
    kept(cx, t.rows, rows.len());
    let t = pick(cx, &t, &rows)?;
    done(cx, t)
}
/// Every row that stands more than once, the first of them included.
pub fn doubles(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let v = repeats(cx, &t, &a[1])?;
    let first: HashSet<usize> = v.iter().flatten().copied().collect();
    let mut rows: Vec<usize> = (0..t.rows).filter(|k| v[*k].is_some() || first.contains(k)).collect();
    rows.sort_by_key(|k| (v[*k].unwrap_or(*k), *k));
    let again = v.iter().flatten().count();
    cx.note(if again == 0 { say!("No row stands twice among {n}", n = t.rows) } else { say!("{again} of {n} rows repeat an earlier one. Each is shown with the first of its kind", again, n = t.rows) });
    let t = pick(cx, &t, &rows)?;
    done(cx, t)
}
/// Numbers far from the others by the rule of the box plot: more than one and a half times the middle half beyond its ends.
fn far(c: &Column) -> Option<(f64, f64, Vec<usize>)> {
    let v = c.numbers()?;
    let mut w: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    if w.len() < 5 {
        return None;
    }
    w.sort_by(f64::total_cmp);
    let (a, b) = (crate::stat::statistic("first quartile", &w)?, crate::stat::statistic("third quartile", &w)?);
    let (lo, hi) = (a - 1.5 * (b - a), b + 1.5 * (b - a));
    Some((lo, hi, (0..v.len()).filter(|k| v[*k] < lo || v[*k] > hi).collect()))
}
pub fn outliers(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let c = match a[1].as_str().unwrap_or("") {
        "" => match t.columns.iter().filter(|c| c.kind == "number").collect::<Vec<_>>()[..] { [c] => c, _ => return cx.refuse(No::Input, say!("Say in which column of numbers: {names}", names = names(&t))) },
        n => find(cx, &t, n)?,
    };
    cx.spend(200 * t.rows as u64)?;
    if c.kind != "number" {
        return cx.refuse(No::Input, say!("The column {name} holds no numbers", name = c.name));
    }
    let Some((lo, hi, rows)) = far(c) else { return cx.refuse(No::Undefined, "With fewer than 5 values nobody can say which are far from the others") };
    cx.note(say!("Taken as far from the others: below {lo} or above {hi}, which is one and a half times the middle half beyond its ends (Tukey). They may well be right", lo = number(lo), hi = number(hi)));
    kept(cx, t.rows, rows.len());
    let t = pick(cx, &t, &rows)?;
    done(cx, t)
}
/// One letter left out, added, changed, or two neighbours swapped.
fn slip(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (a, b) = if a.len() > b.len() { (b, a) } else { (a, b) };
    let k = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if a.len() == b.len() {
        a[k..].iter().skip(1).eq(b[k..].iter().skip(1)) || k + 1 < a.len() && a[k] == b[k + 1] && a[k + 1] == b[k] && a[k + 2..] == b[k + 2..]
    } else {
        a.len() + 1 == b.len() && a[k..] == b[k + 1..]
    }
}
/// Pairs of texts in a column that may be the same thing, written in two ways.
fn near(c: &Column) -> Vec<((String, usize), (String, usize))> {
    let v = counted(c);
    let (n, digits) = (v.len().min(1500), |t: &str| t.chars().any(|c| c.is_ascii_digit()));
    let key: Vec<String> = v.iter().take(n).map(|x| fold(&x.0).chars().filter(|c| c.is_alphanumeric()).collect()).collect();
    let mut out = vec![];
    for i in 0..n {
        for j in i + 1..n {
            // One digit more or less is another number, and short words differ in a letter without being slips
            if key[i] == key[j] && !key[i].is_empty() || key[i].chars().count().min(key[j].chars().count()) > 4 && !digits(&key[i]) && !digits(&key[j]) && slip(&key[i], &key[j]) {
                out.push((v[i].clone(), v[j].clone()));
            }
        }
    }
    out
}
pub fn spellings(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let v = finds(cx, &t, &a[1])?;
    let v: Vec<&Column> = if v.is_empty() { t.columns.iter().filter(|c| c.kind == "text").collect() } else { v.iter().map(|k| &t.columns[*k]).collect() };
    let mut out: Vec<[Expr; 5]> = vec![];
    for c in v {
        cx.spend(1000 * t.rows as u64)?;
        cx.spend(20_000_000.min((t.rows * t.rows * 30) as u64))?;
        out.extend(near(c).into_iter().take(100).map(|(a, b)| [s(&c.name), s(&a.0), Expr::from(a.1 as i64), s(&b.0), Expr::from(b.1 as i64)]));
    }
    cx.note(if out.is_empty() { say!("No two texts look like the same thing in two spellings") } else { say!("Each line has two texts that differ in one letter, or only in capitals, spaces and accents. Whether they mean the same is for you to say") });
    let mut columns = vec![];
    for (k, name) in ["column", "one spelling", "times", "the other", "times there"].into_iter().enumerate() {
        columns.push(Column::of(cx, name, &list(out.iter().map(|r| r[k].clone()).collect()))?);
    }
    done(cx, Table::new(columns))
}
/// `ReplaceValues[table, "city", {"Pariss" -> "Paris"}]`
pub fn replace(cx: &mut Cx, a: &[Expr]) -> R {
    let mut t = table(cx, &a[0])?;
    let [k] = finds(cx, &t, &a[1])?[..] else { return cx.refuse(No::Input, "Say in which one column") };
    let mut rules = vec![];
    for r in a[2].args() {
        let Some([old, new]) = r.args_of("Rule") else { return cx.refuse(No::Input, "What takes the place of what is written as {\"Pariss\" -> \"Paris\"}") };
        rules.push((old.clone(), new.clone()));
    }
    let c = &t.columns[k];
    cx.spend(50 * t.rows as u64)?;
    let mut n = 0usize;
    let v = (0..t.rows).map(|j| { let x = c.at(j).unwrap_or_else(missing); match rules.iter().find(|r| r.0 == x) { Some(r) => { n += 1; r.1.clone() } None => x } }).collect();
    let new = Column::of(cx, &c.name, &list(v))?;
    cx.note(say!("{n} values are changed", n));
    t.columns[k] = new;
    done(cx, t)
}
/// What somebody should look at before counting on a table.
pub fn check(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let mut out: Vec<(String, String, usize)> = vec![];
    for c in &t.columns {
        cx.spend(300 * t.rows as u64)?;
        if !c.gaps.is_empty() {
            out.push((c.name.clone(), format!("no value, the first in row {}", c.gaps[0] + 1), c.gaps.len()));
        }
        if let Some((_, _, rows)) = far(c).filter(|f| !f.2.is_empty()) {
            out.push((c.name.clone(), format!("far from the others, such as {} in row {}", c.at(rows[0]).map_or(String::new(), |v| word(&v)), rows[0] + 1), rows.len()));
        }
        if c.kind == "text" {
            let v = near(c);
            if let Some((a, b)) = v.first() {
                out.push((c.name.clone(), format!("perhaps one thing in two spellings, such as {} and {}", shown(&a.0), shown(&b.0)), v.len()));
            }
            let odd: Vec<usize> = (0..t.rows).filter(|k| c.at(*k).and_then(|v| v.as_str().map(|t| unit::typed(t).is_none())).unwrap_or(false)).collect();
            let there = t.rows - c.gaps.len();
            if !odd.is_empty() && 4 * odd.len() <= there {
                out.push((c.name.clone(), format!("no number among numbers, such as {} in row {}", shown(&c.at(odd[0]).map_or(String::new(), |v| word(&v))), odd[0] + 1), odd.len()));
            }
        }
    }
    let v = repeats(cx, &t, &list(vec![]))?;
    if let Some(k) = v.iter().position(Option::is_some) {
        out.push(("all columns".into(), format!("the same as an earlier row, such as row {}", k + 1), v.iter().flatten().count()));
    }
    cx.note(if out.is_empty() { say!("Nothing looks doubtful: no gaps, no rows twice, no numbers far from the others, no similar spellings") } else { say!("Nothing was changed. These are places to look at, and they may well be right") });
    let columns = vec![Column::of(cx, "column", &list(out.iter().map(|x| s(&x.0)).collect()))?, Column::of(cx, "what", &list(out.iter().map(|x| s(&x.1)).collect()))?, Column::of(cx, "how many", &list(out.iter().map(|x| Expr::from(x.2 as i64)).collect()))?];
    done(cx, Table::new(columns))
}

// ---------- two tables ----------
/// `JoinTables[left, right, {"id"}, "matching"]`: rows side by side where these columns are equal.
pub fn join(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, r) = (table(cx, &a[0])?, table(cx, &a[1])?);
    let how = a[3].as_str().unwrap_or("");
    if !matches!(how, "matching" | "all left" | "all") {
        return cx.refuse(No::Input, "Two tables are joined with the rows that are \"matching\", with \"all left\", or with \"all\"");
    }
    let empty = a[2].as_str() == Some("") || a[2].is_list() && a[2].is_empty();
    let (mut lk, mut rk) = (vec![], vec![]);
    if empty {
        for (i, c) in l.columns.iter().enumerate() {
            if let Some(j) = r.columns.iter().position(|d| plain(&d.name) == plain(&c.name)) {
                lk.push(i);
                rk.push(j);
            }
        }
        if lk.is_empty() {
            return cx.refuse(No::Input, say!("The two tables have no column of the same name. One has {a}, the other {b}", a = names(&l), b = names(&r)));
        }
        cx.note(say!("The tables are joined where they agree in {names}", names = lk.iter().map(|k| l.columns[*k].name.as_str()).collect::<Vec<_>>().join(" and ")));
    } else {
        // `"id" -> "number"` for a column that the other table calls differently
        for k in if a[2].is_list() { a[2].args().to_vec() } else { vec![a[2].clone()] } {
            let (x, y) = k.args_of("Rule").map_or((k.clone(), k.clone()), |r| (r[0].clone(), r[1].clone()));
            lk.extend(finds(cx, &l, &x)?);
            rk.extend(finds(cx, &r, &y)?);
        }
        if lk.len() != rk.len() || lk.is_empty() {
            return cx.refuse(No::Input, "Say by which column the tables are joined");
        }
    }
    if let Some((x, y)) = lk.iter().zip(&rk).map(|(i, j)| (&l.columns[*i], &r.columns[*j])).find(|(x, y)| x.kind != y.kind || x.unit != y.unit) {
        return cx.refuse(No::Input, say!("{name} holds {a} in one table and {b} in the other, so nothing could agree", name = x.name, a = if x.unit.is_empty() { x.kind.to_string() } else { x.unit.clone() }, b = if y.unit.is_empty() { y.kind.to_string() } else { y.unit.clone() }));
    }
    cx.spend(100 * ((l.rows + r.rows) * (lk.len() + 1)) as u64)?;
    let _room = cx.room(80 * ((l.rows + r.rows) * (lk.len() + 1)) as u64)?;
    // Text agrees without regard to capitals and spaces around it
    let key = |t: &Table, by: &[usize], k: usize| by.iter().map(|c| t.columns[*c].at(k).map(|v| v.as_str().map_or(v.clone(), |t| s(&plain(t))))).collect::<Option<Vec<Expr>>>();
    let mut at: HashMap<Vec<Expr>, Vec<usize>> = HashMap::new();
    for k in 0..r.rows {
        if let Some(x) = key(&r, &rk, k) {
            at.entry(x).or_default().push(k);
        }
    }
    let (mut pairs, mut used, mut alone) = (vec![], vec![false; r.rows], 0);
    for k in 0..l.rows {
        match key(&l, &lk, k).and_then(|x| at.get(&x)) {
            Some(v) => {
                cx.spend(10 * v.len() as u64)?;
                v.iter().for_each(|j| { used[*j] = true; pairs.push((Some(k), Some(*j))) });
            }
            None => { alone += 1; if how != "matching" { pairs.push((Some(k), None)) } }
        }
    }
    let other = used.iter().filter(|u| !**u).count();
    if how == "all" {
        pairs.extend((0..r.rows).filter(|j| !used[*j]).map(|j| (None, Some(j))));
    }
    if pairs.len() > 2_000_000 {
        return cx.refuse(No::Unsupported, say!("This would be {n} rows, because the same key stands many times in both tables", n = pairs.len()));
    }
    let _more = cx.room(32 * (pairs.len() * (l.columns.len() + r.columns.len())) as u64)?;
    cx.note(say!("{a} of {b} rows of the first table and {c} of {d} rows of the second have a partner, which makes {n} rows", a = l.rows - alone, b = l.rows, c = r.rows - other, d = r.rows, n = pairs.len()));
    if at.values().any(|v| v.len() > 1) {
        cx.note("Some keys stand more than once in the second table, so a row of the first can appear several times");
    }
    if how == "matching" && alone + other > 0 {
        cx.note("Rows without a partner are left out. Ask for all rows to keep them");
    }
    let mut out: Vec<Column> = vec![];
    for (i, c) in l.columns.iter().enumerate() {
        let twin = lk.iter().position(|k| *k == i).map(|p| &r.columns[rk[p]]);
        let v = pairs.iter().map(|(a, b)| a.and_then(|k| c.at(k)).or_else(|| twin.filter(|_| a.is_none())?.at((*b)?)).unwrap_or_else(missing)).collect();
        out.push(Column::of(cx, &c.name, &list(v))?);
    }
    for (_, c) in r.columns.iter().enumerate().filter(|(j, _)| !rk.contains(j)) {
        let name = fresh(&out, &c.name);
        out.push(Column::of(cx, &name, &list(pairs.iter().map(|(_, b)| b.and_then(|k| c.at(k)).unwrap_or_else(missing)).collect()))?);
    }
    done(cx, Table { rows: pairs.len(), columns: out, about: vec![] })
}
/// The rows of one table under those of the other.
pub fn append(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, r) = (table(cx, &a[0])?, table(cx, &a[1])?);
    if let Some(c) = l.columns.iter().chain(&r.columns).find(|c| named(&l, &c.name).is_none() || named(&r, &c.name).is_none()) {
        return cx.refuse(No::Input, say!("Rows can only be put under rows with the same columns, and {name} is in one table alone", name = c.name));
    }
    cx.spend(50 * ((l.rows + r.rows) * l.columns.len()) as u64)?;
    let mut out = vec![];
    for c in &l.columns {
        let Some(d) = named(&r, &c.name).map(|k| &r.columns[k]) else { continue };
        let v = (0..l.rows).map(|k| c.at(k)).chain((0..r.rows).map(|k| d.at(k))).map(|v| v.unwrap_or_else(missing)).collect();
        out.push(Column::of(cx, &c.name, &list(v))?);
    }
    cx.note(say!("{a} rows and {b} rows make {n}", a = l.rows, b = r.rows, n = l.rows + r.rows));
    done(cx, Table { rows: l.rows + r.rows, columns: out, about: vec![] })
}
