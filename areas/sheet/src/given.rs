//! Cells as people give them: a table with commas, semicolons or tabs, or A1 = 3, B1 = 4 behind a formula.
use crate::engine::{what, Engine, Sheet, What, A};
use crate::help;
use crate::parse::{cell, formula, range, Cell, F};
use crate::value::V;
use quod_expr::Expr;

/// Fields of one line. A formula goes on to its end, also over a comma between its brackets.
fn fields(t: &str) -> Vec<String> {
    let first = t.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let sep = if t.contains('\t') { '\t' } else if outside(first, ';') { ';' } else { ',' };
    let mut rows = vec![];
    for l in lines(t) {
        let mut row: Vec<String> = vec![];
        let mut rest = l;
        loop {
            let u = rest.trim_start_matches(' ');
            let end = if u.starts_with('"') {
                // A field in quotes, with "" for one of them
                let b = u.as_bytes();
                let mut k = 1;
                while k < b.len() && (b[k] != b'"' || b.get(k + 1) == Some(&b'"')) { k += if b[k] == b'"' { 2 } else { 1 } }
                let close = k.min(b.len());
                let after = u.get(close + 1..).unwrap_or("");
                let stop = after.find(sep).unwrap_or(after.len());
                row.push(u.get(1..close).unwrap_or("").replace("\"\"", "\"") + after[..stop].trim_end());
                rest = after;
                stop
            } else {
                let stop = if u.starts_with('=') { ends(u, sep) } else { u.find(sep).unwrap_or(u.len()) };
                row.push(u[..stop].trim_end().into());
                rest = u;
                stop
            };
            if end >= rest.len() { break }
            rest = &rest[end + sep.len_utf8()..];
        }
        rows.push(row.join("\u{1f}"));
    }
    rows
}
/// Lines, where a line break between quotes does not end one.
fn lines(t: &str) -> Vec<&str> {
    let (mut v, mut from, mut open) = (vec![], 0, false);
    for (k, c) in t.char_indices() {
        if c == '"' { open = !open }
        if c == '\n' && !open { v.push(t[from..k].trim_end_matches('\r')); from = k + 1 }
    }
    if from < t.len() { v.push(t[from..].trim_end_matches('\r')) }
    v
}
/// Where a formula ends: at the first `sep` outside of brackets and quotes.
fn ends(t: &str, sep: char) -> usize {
    let (mut deep, mut open) = (0i32, false);
    for (k, c) in t.char_indices() {
        match c { '"' => open = !open, _ if open => {} '(' | '{' => deep += 1, ')' | '}' => deep -= 1, c if c == sep && deep <= 0 => return k, _ => {} }
    }
    t.len()
}
fn outside(t: &str, sep: char) -> bool {
    ends(t, sep) < t.len()
}
pub fn table(t: &str) -> Option<Sheet> {
    if t.len() > 2_000_000 { return None }
    let mut s = Sheet { rows: fields(t.trim_matches(['\n', '\r'])).into_iter().map(|r| r.split('\u{1f}').map(what).collect()).collect() };
    while s.rows.last().is_some_and(|r| r.iter().all(|c| matches!(c, What::Is(V::Empty)))) { s.rows.pop(); }
    (!s.rows.is_empty() && s.rows.len() * s.wide() <= crate::engine::MOST).then_some(s)
}
/// Does a formula in it speak of a cell or a function? In work with equations nothing does.
pub fn alive(s: &Sheet) -> bool {
    s.formulas().any(|(_, f)| { let mut b = false; f.each(&mut |f| b |= matches!(f, F::Cell(_) | F::Range(..) | F::Call(..))); b })
}
/// `A1 = 3, B1:B3 = 1, 2, 3; C1 = A1*B1`
pub fn cells(t: &str) -> Option<Sheet> {
    let mut names: Vec<(usize, usize, Cell, Cell)> = vec![];
    let mut open = false;
    let mut deep = 0i32;
    for (k, c) in t.char_indices() {
        match c { '"' => open = !open, '(' if !open => deep += 1, ')' if !open => deep -= 1, _ => {} }
        if c != '=' || open || deep > 0 || t[..k].ends_with(['<', '>', '=']) { continue }
        // The name in front, behind the beginning, a comma, a semicolon, a new line or the word "and"
        let u = t[..k].trim_end();
        let from = u.rfind([',', ';', '\n', ' ']).map_or(0, |i| i + 1);
        let w = &u[from..];
        let name = match w.split_once(':') { Some((a, b)) => match (cell(a), cell(b)) { (Some(_), Some(_)) => range(a, b), _ => None }, None => cell(w).map(|c| (c, c)) };
        let before = t[..from].trim_end();
        let clear = before.is_empty() || before.ends_with([',', ';', '\n']) || before.ends_with(" and") || before == "and" || t[..from].ends_with('\n');
        match name { Some((a, b)) if clear => names.push((from, k + 1, a, b)), _ => {} }
    }
    if names.first()?.0 != t.len() - t.trim_start().len() { return None }
    let mut s = Sheet::default();
    for (i, (_, from, a, b)) in names.iter().enumerate() {
        let v = t[*from..names.get(i + 1).map_or(t.len(), |n| n.0)].trim();
        let v = v.strip_suffix(" and").unwrap_or(v).trim_end_matches([',', ';', ' ', '\n', '\r']);
        let (rows, cols) = (b.row + 1 - a.row, b.col + 1 - a.col);
        if rows.checked_mul(cols).is_none_or(|n| n > 10_000) { return None }
        if rows * cols == 1 {
            // =B1*2 and then words is no text of a cell: the question is another one
            let v = one(v);
            if matches!(&v, What::Is(V::Text(t)) if t.contains('*') && t.contains(' ')) { return None }
            if !s.set(a.row, a.col, v) { return None }
            continue;
        }
        let v: Vec<&str> = v.trim_matches(['{', '}']).split([',', ';', '\n']).map(str::trim).collect();
        if v.len() > rows * cols { return None }
        for (k, x) in v.iter().enumerate() { if !s.set(a.row + k / cols, a.col + k % cols, one(x)) { return None } }
    }
    Some(s)
}
/// Behind A1 = a formula needs no second sign; 1-2-3 is a text.
fn one(t: &str) -> What {
    if let Some(u) = t.strip_prefix('"').and_then(|u| u.strip_suffix('"')) { return What::Is(V::Text(u.replace("\"\"", "\""))) }
    match what(t) {
        What::Is(V::Text(u)) => match formula(&u) { Ok(f) if !matches!(f, F::Const(_)) && !u.bytes().all(|b| b.is_ascii_digit() || b"-/. ".contains(&b)) && !u.starts_with('\'') && t != "'" && !t.starts_with('\'') => What::Formula(f), _ => What::Is(V::Text(u)) },
        w => w,
    }
}
/// `=SUM(A1:A3) with A1:A3 = 3, 7, 9`: the formula and its cells.
pub fn asked(t: &str) -> Option<(String, Sheet)> {
    let t = t.trim();
    let mut open = false;
    for (k, c) in t.char_indices() {
        if c == '"' { open = !open }
        if open || !(c == ' ' || c == '\n' || c == ',') { continue }
        let rest = t[k..].trim_start_matches([' ', ',', '\n']);
        for w in ["with ", "where ", "when ", "if ", "for ", "given "] {
            if rest.len() > w.len() && rest.is_char_boundary(w.len()) && rest[..w.len()].eq_ignore_ascii_case(w) {
                if let Some(s) = cells(&rest[w.len()..]) { return Some((t[..k].trim().into(), s)) }
            }
        }
    }
    None
}
/// The value of a formula with its cells behind it.
pub fn ask(t: &str) -> Option<V> {
    let (f, s) = asked(t).unwrap_or((t.into(), Sheet::default()));
    let f = formula(&f).ok()?;
    let mut e = Engine::new(&s);
    match e.alone(&f) { A::One(v) => Some(v), A::Many(_) => None }
}

const CHECK: &[&str] = &["check", "audit", "errors", "mistakes", "faults", "wrong", "problems", "review", "proofread", "inspect"];
const THING: &[&str] = &["sheet", "spreadsheet", "table", "formulas", "formula", "cells", "this", "it", "data"];
/// "check this spreadsheet" above or below the cells.
fn checks(l: &str) -> bool {
    let l = l.to_lowercase();
    let w: Vec<&str> = l.split(|c: char| !c.is_alphabetic()).collect();
    !l.contains([',', ';', '\t', '=']) && w.len() < 12 && w.iter().any(|w| CHECK.contains(w)) && w.iter().any(|w| THING.contains(w))
}
/// Names that nobody types for something else, so that they need no = in front.
const OWN: &[&str] = &["SUMIF", "SUMIFS", "COUNTIF", "COUNTIFS", "COUNTA", "AVERAGEIF", "AVERAGEIFS", "VLOOKUP", "HLOOKUP", "XLOOKUP", "PMT", "PV", "FV", "NPER", "IPMT", "PPMT", "NPV", "IRR", "DATEDIF", "NETWORKDAYS", "WORKDAY", "EOMONTH", "EDATE", "CONCATENATE", "TEXTJOIN", "ROUNDUP", "ROUNDDOWN", "IFERROR", "SUMPRODUCT", "MROUND"];
/// What a text stands for that is a formula or a sheet.
pub fn pasted(t: &str) -> Option<Expr> {
    let t = t.trim_matches(['\n', '\r', ' ']);
    let value = |f: &str, s: &Sheet| Expr::call("SheetValue", vec![Expr::str(f), s.expr()]);
    let own = t.split_once('(').is_some_and(|(n, _)| OWN.contains(&n.trim()));
    if t.starts_with('=') || own {
        let (f, s) = asked(t).unwrap_or_else(|| (t.to_string(), Sheet::default()));
        if let Some(e) = formula(&f).ok().filter(|_| !f.contains('\n')) {
            // A number alone is no formula
            return (own || !matches!(e, F::Const(_))).then(|| value(&format!("={}", f.trim_start_matches('=').trim()), &s));
        }
        // A function that is known, written wrongly: the sentence says what is wrong
        if own || f.lines().count() == 1 && f[1..].split_once('(').is_some_and(|(n, _)| help::find(&n.trim().to_uppercase()).is_some()) {
            return Some(value(&f, &s));
        }
    }
    let show = |s: &Sheet| Expr::call("SheetCalculate", vec![s.expr()]);
    if let Some(s) = cells(t) { return Some(show(&s)) }
    let (first, rest) = t.split_once('\n')?;
    let (before, last) = t.rsplit_once('\n')?;
    for (q, body) in [(first, rest), (last, before)] {
        if checks(q) { return cells(body.trim()).or_else(|| table(body)).filter(|s| s.wide() > 1 || alive(s)).map(|s| Expr::call("SheetCheck", vec![s.expr()])) }
    }
    // A formula below a table that has several columns, or behind an empty line
    if last.trim_start().starts_with('=') && !before.lines().last().is_some_and(|l| l.trim_start().starts_with('=')) {
        if let Some(s) = table(before).filter(|s| s.wide() > 1 || before.ends_with(['\n', '\r'])) {
            if formula(last).is_ok_and(|f| !matches!(f, F::Const(_))) && fields(last).first().is_some_and(|f| !f.contains('\u{1f}')) { return Some(value(last.trim(), &s)) }
        }
    }
    table(t).filter(alive).map(|s| show(&s))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn show(t: &str) -> String {
        pasted(t).map_or("nothing".into(), |e| e.to_string())
    }
    #[test]
    fn cells_are_found_in_a_text() {
        assert_eq!(show("A1=3, B1=4, C1=A1*B1"), "SheetCalculate[Sheet[{{3, 4, \"=A1*B1\"}}]]");
        assert_eq!(show("item,price,with tax\ntea,3,=B2*1.05\nmilk,2,=ROUND(B3*1.05, 2)"), "SheetCalculate[Sheet[{{\"item\", \"price\", \"with tax\"}, {\"tea\", 3, \"=B2*1.05\"}, {\"milk\", 2, \"=ROUND(B3*1.05, 2)\"}}]]");
        assert_eq!(show("=SUMIF(A1:A3,\">5\") with A1:A3 = 3, 7, 9"), "SheetValue[\"=SUMIF(A1:A3,\\\">5\\\")\", Sheet[{{3}, {7}, {9}}]]");
        assert_eq!(show("name,age\nann,30\nben,40\n=AVERAGE(B2:B3)"), "SheetValue[\"=AVERAGE(B2:B3)\", Sheet[{{\"name\", \"age\"}, {\"ann\", 30}, {\"ben\", 40}}]]");
        assert_eq!(show("check this spreadsheet\na,b\n1,=A2*2"), "SheetCheck[Sheet[{{\"a\", \"b\"}, {1, \"=A2*2\"}}]]");
        assert_eq!(show("\"a, b\";\"say \"\"x\"\"\"\n1;=SUM(A2;3)"), "SheetCalculate[Sheet[{{\"a, b\", \"say \\\"x\\\"\"}, {1, \"=SUM(A2, 3)\"}}]]");
        for t in ["x = 1, y = 2", "a,b\n1,2", "=5", "2x + 3 = 7", "= x^2", "x^2 = 4\n= 5", "f(x) = x^2"] { assert_eq!(show(t), "nothing", "{t}") }
        assert!(show("=-2^2").starts_with("SheetValue["));
    }
}
