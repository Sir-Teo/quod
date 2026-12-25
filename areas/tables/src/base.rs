//! What all functions on tables need: a column by the words that somebody uses for it, some of the rows, and dates.
use quod_area::tables::{Column, Table};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;
use std::collections::HashMap;

pub fn s(t: &str) -> Expr {
    Expr::str(t)
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn missing() -> Expr {
    Expr::call("Missing", vec![])
}
pub fn done(cx: &Cx, t: Table) -> R {
    Ok(Out::Done(t.expr(cx)?))
}
/// "Unit_Price" and "unit price" are the same words.
pub fn plain(t: &str) -> String {
    fold(t).replace(['_', '-'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}
/// cities, prices and boxes are what a table calls city, price and box.
pub fn single(w: &str) -> &str {
    let n = w.chars().count();
    match w {
        _ if n < 4 || w.ends_with("ss") || w.ends_with("us") || w.ends_with("is") => w,
        _ if w.ends_with("ches") || w.ends_with("shes") || w.ends_with("xes") || w.ends_with("sses") => &w[..w.len() - 2],
        _ => w.strip_suffix('s').unwrap_or(w),
    }
}
/// Two words that differ only as one and many do.
pub fn alike(a: &str, b: &str) -> bool {
    let y = |w: &str| w.strip_suffix("ies").filter(|w| w.chars().count() > 2).map(|w| format!("{w}y"));
    // "started" asks for the column start
    let ed = |a: &str, b: &str| b.len() > 3 && a.strip_suffix("ed").is_some_and(|x| x == b || Some(x) == b.strip_suffix('e'));
    a == b || single(a) == single(b) || ed(a, b) || ed(b, a) || y(a).is_some_and(|a| a == b) || y(b).is_some_and(|b| b == a)
}
/// Every word of the name, in order, one or many.
pub fn called(name: &str, said: &[&str]) -> bool {
    let n = plain(name);
    let n: Vec<&str> = n.split(' ').collect();
    n.len() == said.len() && n.iter().zip(said).all(|(a, b)| alike(a, b))
}
/// Is this name one of these words?
pub fn among(name: &str, words: &[&str]) -> bool {
    words.iter().any(|w| called(name, &[w]))
}
/// What people do, and the columns that say how much of it.
const SAME: &[(&[&str], &[&str])] = &[
    (&["earn", "earns", "earned", "earning", "paid", "makes"], &["salary", "income", "pay", "wage", "earnings"]), (&["cost", "costs", "costing", "price"], &["price", "cost", "amount"]), (&["weigh", "weighs", "weighing"], &["weight", "mass"]),
    (&["aged"], &["age"]), (&["sold"], &["sales", "units", "quantity", "amount"]), (&["born"], &["birthday", "birthdate", "birth"]),
];
/// The one column that these words name: as it is written, else one or many of it, else the only name with such a word in it.
pub fn named(t: &Table, said: &str) -> Option<usize> {
    if let Some(k) = t.columns.iter().position(|c| c.name == said) {
        return Some(k);
    }
    let p = plain(said);
    let words: Vec<&str> = p.split(' ').collect();
    let only = |f: &dyn Fn(&str) -> bool| { let mut v = (0..t.columns.len()).filter(|k| f(&t.columns[*k].name)); v.next().filter(|_| v.next().is_none()) };
    only(&|n| plain(n) == p).or_else(|| only(&|n| called(n, &words))).or_else(|| match words[..] {
        [w] if w.chars().count() > 2 => only(&|n| plain(n).split(' ').any(|x| alike(x, w))).or_else(|| SAME.iter().find(|s| s.0.contains(&w))?.1.iter().find_map(|n| only(&|m| called(m, &[n])))),
        _ => None,
    })
}
pub fn names(t: &Table) -> String {
    t.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ")
}
/// As [`named`], or a sentence with the names that there are.
pub fn find<'t>(cx: &Cx, t: &'t Table, said: &str) -> R<&'t Column> {
    match named(t, said) { Some(k) => Ok(&t.columns[k]), None => t.need(cx, said) }
}
/// Several of them from a list of names, or from one.
pub fn finds(cx: &Cx, t: &Table, e: &Expr) -> R<Vec<usize>> {
    let one = |n: &str| match named(t, n) { Some(k) => Ok(k), None => t.need(cx, n).map(|_| 0) };
    if let Some(n) = e.as_str() {
        return if n.is_empty() { Ok(vec![]) } else { Ok(vec![one(n)?]) };
    }
    let mut v = vec![];
    for n in e.args() {
        let k = one(n.as_str().unwrap_or(""))?;
        if !v.contains(&k) {
            v.push(k);
        }
    }
    Ok(v)
}
pub fn table(cx: &Cx, e: &Expr) -> R<Table> {
    match Table::of(e) { Some(t) => Ok(t), None => cx.refuse(No::Input, "This needs a table") }
}
/// The rows with these numbers, counted from 0, in this order. The rest of the table stays as it is.
pub fn pick(cx: &mut Cx, t: &Table, rows: &[usize]) -> R<Table> {
    cx.spend(10 * ((rows.len() + 1) * (t.columns.len() + 1)) as u64)?;
    let _room = cx.room(16 * (rows.len() * t.columns.len()) as u64)?;
    let at = Expr::ints(rows.iter().map(|k| *k as i64 + 1).collect());
    let mut columns = vec![];
    for c in &t.columns {
        let gaps = (0..rows.len()).filter(|k| c.missing(rows[*k])).collect();
        let values = if rows.is_empty() { list(vec![]) } else { cx.value(&Expr::call("Part", vec![c.values.clone(), at.clone()]))? };
        columns.push(Column { gaps, values, ..c.clone() });
    }
    Ok(Table { columns, rows: rows.len(), about: t.about.clone() })
}
/// What was kept, said after every step that can lose rows.
pub fn kept(cx: &mut Cx, all: usize, now: usize) {
    if now == all {
        cx.note(if all == 1 { say!("The one row is kept") } else { say!("All {all} rows are kept", all) });
    } else {
        cx.note(say!("Kept {now} of {all} rows, dropped {gone}", all, now, gone = all - now));
    }
}
/// A whole number without a point, as a person writes it.
pub fn number(x: f64) -> Expr {
    if x.fract() == 0.0 && x.abs() < 9e15 { Expr::from(x as i64) } else { Expr::real(x) }
}
/// A number of a column with the decimals that were written: 0.1 is 1/10 here, and not the number of the machine beside it.
pub fn exactly(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| Rat::parse(&format!("{}", e.as_real()?)))
}
pub fn shown(t: &str) -> String {
    let s: String = t.chars().take(30).map(|c| if c.is_control() { ' ' } else { c }).collect();
    if s.len() < t.len() { s + "..." } else { s }
}
/// One value as a person writes it.
pub fn word(e: &Expr) -> String {
    match (e.as_str(), e.args_of("Quantity"), parts(e)) {
        (Some(t), ..) => t.into(),
        (_, Some([v, u]), _) => format!("{} {}", word(v), u.as_str().unwrap_or("")),
        (.., Some(d)) => iso(&d),
        _ => e.to_string(),
    }
}
/// The name of a column with its unit: "mass (kg)".
pub fn heading(c: &Column) -> String {
    if c.unit.is_empty() { c.name.clone() } else { format!("{} ({})", c.name, c.unit) }
}
/// A name that no column has yet.
pub fn fresh(t: &[Column], name: &str) -> String {
    (1..).map(|k| if k == 1 { name.to_string() } else { format!("{name} ({k})") }).find(|n| t.iter().all(|c| c.name != *n)).unwrap_or_default()
}

// ---------- dates ----------
/// The numbers of a date: year, month, day and perhaps the time. A question may give fewer.
pub fn parts(e: &Expr) -> Option<Vec<i64>> {
    let [v] = e.args_of("DateObject")? else { return None };
    (0..v.len()).map(|k| v.at(k)?.as_i64()).collect()
}
/// 2026-12-31, or with a time 2026-12-31 15:30:00; a month is 2026-12.
pub fn iso(v: &[i64]) -> String {
    match v {
        [y] => format!("{y}"),
        [y, m] => format!("{y:04}-{m:02}"),
        [y, m, d] => format!("{y:04}-{m:02}-{d:02}"),
        [y, m, d, h, i, s] => format!("{y:04}-{m:02}-{d:02} {h:02}:{i:02}:{s:02}"),
        _ => String::new(),
    }
}
pub const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
pub fn month(w: &str) -> Option<i64> {
    let w = w.trim_end_matches('.');
    (w.len() > 2).then(|| MONTHS.iter().position(|m| m.starts_with(w) || w == "sept" && *m == "september"))?.map(|k| k as i64 + 1)
}
/// Days since 1 January 1970, in the calendar of today.
pub fn day_number(v: &[i64]) -> i64 {
    let y = v[0] - (v[1] < 3) as i64;
    let (era, m) = (y.div_euclid(400), (v[1] + 9) % 12);
    let of_era = y.rem_euclid(400);
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + (153 * m + 2) / 5 + v[2] - 1 - 719_468
}
/// How often each text stands in a column, the most frequent first, and those that are equally frequent as they come.
pub fn counted(c: &Column) -> Vec<(String, usize)> {
    let (mut at, mut v): (HashMap<String, usize>, Vec<(String, usize)>) = (HashMap::new(), vec![]);
    for t in (0..c.len()).filter_map(|k| c.at(k)?.as_str().map(String::from)) {
        match at.get(&t) { Some(k) => v[*k].1 += 1, None => { at.insert(t.clone(), v.len()); v.push((t, 1)) } }
    }
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    v
}
