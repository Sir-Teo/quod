//! What looks wrong in a sheet: a formula unlike its neighbours, a number typed over a formula, a range that stops short, texts
//! that look like numbers, names that became dates, and errors with the place that they come from.
use crate::engine::{ring, Engine, Place, Sheet, What};
use crate::parse::{letters, name, Cell, F, COLS, ROWS};
use crate::value::{dated, number, Fault, Look, V};
use quod_expr::Expr;

/// A formula as seen from its cell, so that copies of one another are the same text.
fn seen(f: &F, at: Place) -> String {
    f.write(&|c: &Cell| {
        let on = |n: usize, h: usize, fix: bool| if fix { format!("{n}") } else { format!("[{}]", n as i64 - h as i64) };
        format!("R{}C{}", on(c.row, at.0, c.fix[0]), on(c.col, at.1, c.fix[1]))
    }, false)
}
fn is_number(v: &V) -> bool {
    matches!(v, V::Num(..))
}
/// What is wrong, by the cell where it is.
pub fn look(s: &Sheet) -> (Vec<(String, String)>, usize) {
    let mut out: Vec<(Place, String)> = vec![];
    let mut e = Engine::new(s);
    e.all();
    for r in &e.circles { out.push((r[0], format!("needs itself: {}", ring(r)))) }
    let ringed: Vec<Place> = e.circles.iter().flatten().copied().collect();
    let formula = |r: usize, c: usize| match s.at(r, c) { What::Formula(f) => Some(f), _ => None };
    let form = |p: Place| formula(p.0, p.1).map(|f| seen(f, p));
    let mut count = 0;
    for r in 0..s.rows.len() { for c in 0..s.rows[r].len() {
        let up_down = [(r.checked_sub(1).map(|r| (r, c)), Some((r + 1, c))), (c.checked_sub(1).map(|c| (r, c)), Some((r, c + 1)))];
        // The formula on both sides, if it is the same one
        let around = up_down.iter().find_map(|(a, b)| { let (a, b) = ((*a)?, (*b)?); let f = form(a)?; (form(b)? == f).then_some((a, b)) });
        match s.at(r, c) {
            What::Odd(t, why) => out.push(((r, c), format!("{t} cannot be read: {}", why.with.iter().fold(why.pattern.to_string(), |p, w| p.replace(&format!("{{{}}}", w.0), &w.1.as_str().map_or(w.1.to_string(), String::from)))))),
            What::Is(v) => {
                if let (true, Some((a, b))) = (is_number(v), around) { out.push(((r, c), format!("the number {} is typed in between the formulas of {} and {}", v.shown(), name(a.0, a.1), name(b.0, b.1)))) }
            }
            What::Formula(f) => {
                count += 1;
                if let Some((a, b)) = around.filter(|(a, _)| form(*a) != form((r, c))) { out.push(((r, c), format!("the formula {} is not the one of its neighbours {} and {}; copied from there it would be {}", f.text(), name(a.0, a.1), name(b.0, b.1), formula(a.0, a.1).map(|g| g.moved(r as i64 - a.0 as i64, c as i64 - a.1 as i64).text()).unwrap_or_default()))) }
                short(s, &e, (r, c), f, &mut out);
                near(f, (r, c), &mut out);
                // An error is told where it begins
                if let V::Fault(x) = e.get(r, c) {
                    let mut from = false;
                    f.each(&mut |f| if let F::Cell(p) = f { from |= matches!(e.get(p.row, p.col), V::Fault(_)) });
                    f.each(&mut |f| if let F::Range(a, b) = f { let (n, m) = s.used(a, b); from |= (a.row..a.row + n).any(|i| (a.col..a.col + m).any(|j| matches!(e.get(i, j), V::Fault(_)))) });
                    if x != Fault::Circle && !from { out.push(((r, c), format!("{} is an error: {}", f.text(), x.sign()))) }
                    if x == Fault::Circle && !ringed.contains(&(r, c)) && !from { out.push(((r, c), "needs cells that need themselves".into())) }
                }
                let mut empty = vec![];
                f.each(&mut |f| if let F::Cell(p) = f { if matches!(s.at(p.row, p.col), What::Is(V::Empty)) && !empty.contains(&(p.row, p.col)) { empty.push((p.row, p.col)) } });
                if !empty.is_empty() { out.push(((r, c), format!("{} uses {}, and nothing stands there", f.text(), empty.iter().map(|p| name(p.0, p.1)).collect::<Vec<_>>().join(", ")))) }
            }
        }
    } }
    for c in 0..s.wide() { column(s, c, &mut out) }
    out.sort_by_key(|x| x.0);
    out.dedup();
    (out.into_iter().map(|(p, t)| (name(p.0, p.1), t)).collect(), count)
}
/// A sum that leaves out the number next to its range.
fn short(s: &Sheet, e: &Engine, at: Place, f: &F, out: &mut Vec<(Place, String)>) {
    let sums = ["SUM", "AVERAGE", "COUNT", "MIN", "MAX", "MEDIAN", "SUBTOTAL", "STDEV", "PRODUCT"];
    f.each(&mut |g| {
        let F::Call(n, a) = g else { return };
        if !sums.contains(&&n[..]) { return }
        for x in a {
            let F::Range(p, q) = x else { continue };
            if q.row == ROWS - 1 || q.col == COLS - 1 { continue }
            let next = |r: Option<usize>, c: Option<usize>| r.zip(c).filter(|p| *p != at && is_number(&e.get(p.0, p.1)));
            let same = |r: usize, c: usize| matches!(s.at(r, c), What::Formula(g) if seen(g, (r, c)) == seen(f, at));
            // A heading can be a year
            let year = |p: &Place| matches!(e.get(p.0, p.1), V::Num(n, Look::Plain) if n.rat().is_int() && (1900.0..2101.0).contains(&n.f()));
            let ends = if p.col == q.col && p.row < q.row { [next(Some(q.row + 1), Some(p.col)), next(p.row.checked_sub(1), Some(p.col)).filter(|p| !year(p))] } else if p.row == q.row && p.col < q.col { [next(Some(p.row), Some(q.col + 1)), next(Some(p.row), p.col.checked_sub(1)).filter(|p| !year(p))] } else { [None, None] };
            for m in ends.into_iter().flatten() {
                if !same(m.0, m.1) && !matches!(s.at(m.0, m.1), What::Formula(g) if { let mut b = false; g.each(&mut |g| b |= matches!(g, F::Call(n, _) if sums.contains(&&n[..]))); b }) { out.push((at, format!("{} leaves out the number in {} beside its range", f.text(), name(m.0, m.1)))) }
            }
        }
    });
}
/// A search that takes the nearest value when nobody said so.
fn near(f: &F, at: Place, out: &mut Vec<(Place, String)>) {
    f.each(&mut |g| if let F::Call(n, a) = g {
        if (n == "VLOOKUP" || n == "HLOOKUP") && a.len() == 3 || n == "MATCH" && a.len() == 2 { out.push((at, format!("{n} without its last argument takes the nearest value and needs a sorted range; write {} as the last one to find exactly this value", if n == "MATCH" { "0" } else { "FALSE" }))) }
    });
}
/// In one column: numbers as text among numbers, and dates among names.
fn column(s: &Sheet, c: usize, out: &mut Vec<(Place, String)>) {
    let v: Vec<(usize, &V)> = (0..s.rows.len()).filter_map(|r| match s.at(r, c) { What::Is(v) if !matches!(v, V::Empty) => Some((r, v)), _ => None }).collect();
    let body = if v.len() > 1 { &v[1..] } else { &v[..] };
    let numbers = body.iter().filter(|x| is_number(x.1)).count();
    let names = body.iter().filter(|x| matches!(x.1, V::Text(t) if !month_like(t) && number(t).is_none())).count();
    for (r, v) in body {
        let V::Text(t) = v else {
            // SEPT2 and MARCH1 are genes, and 1-2 is a score
            if matches!(v, V::Num(_, Look::Date)) && names > 2 && 4 * names > 3 * body.len() { out.push(((*r, c), format!("the date {} stands among names: a program may have made it of a name such as SEPT2 or 1-2", v.shown()))) }
            continue;
        };
        let t = t.trim();
        if month_like(t) && names > 2 && 4 * names > 3 * (body.len() - 1) { out.push(((*r, c), format!("{t} stands among names: a program may have made this date of a name such as SEPT2 or 1-2"))) }
        let plain: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        let loose = number(&plain).is_some() || number(&plain.replace('.', "").replace(',', ".")).is_some();
        if loose && numbers > 0 && plain.contains(|c: char| c.is_ascii_digit()) { out.push(((*r, c), format!("{t} is a text and looks like a number, so that sums in column {} pass over it", letters(c)))) }
        if t.split('/').count() == 3 && t.split('/').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())) && dated(t).is_none() { out.push(((*r, c), format!("{t} can be read as two different days; 2026-04-03 is clear"))) }
    }
}
/// `2-Sep`, `Mar-01`
fn month_like(t: &str) -> bool {
    let Some((a, b)) = t.split_once('-') else { return false };
    let m = |x: &str| x.len() == 3 && ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"].contains(&&x.to_lowercase()[..]);
    let d = |x: &str| (1..3).contains(&x.len()) && x.bytes().all(|b| b.is_ascii_digit());
    d(a) && m(b) || m(a) && d(b)
}
pub fn said(v: Vec<(String, String)>) -> Expr {
    Expr::list(v.into_iter().map(|(c, t)| Expr::call("Rule", vec![Expr::str(c), Expr::str(t)])).collect())
}
#[cfg(test)]
mod tests {
    use crate::given::table;
    fn found(t: &str) -> String {
        super::look(&table(t).unwrap()).0.iter().map(|x| format!("{}: {}", x.0, x.1)).collect::<Vec<_>>().join("\n")
    }
    #[test]
    fn planted_mistakes_are_found() {
        let t = found("n,x\n1,=A2*2\n2,=A3*2\n3,=A4*3\n4,=A5*2\n5,=A6*2");
        assert_eq!(t, "B4: the formula =A4*3 is not the one of its neighbours B3 and B5; copied from there it would be =A4*2");
        assert!(found("n,x\n1,=A2*2\n2,4\n3,=A4*2").starts_with("B3: the number 4 is typed in"));
        assert!(found("n,x\na,1\nb,2\nc,3\nsum,=SUM(B2:B3)").contains("B5: =SUM(B2:B3) leaves out the number in B4"));
        assert!(found("gene,x\nBRCA1,1\n2-Sep,2\nTP53,3\nMYC,4\nEGFR,5\nKRAS,3").contains("A3: 2-Sep stands among names"));
        assert!(found("x\n1\n'2\n3\n=SUM(A2:A4)").contains("A3: 2 is a text"));
        assert!(found("=B1,=A1").contains("needs itself: A1 \u{2192} B1 \u{2192} A1"));
        assert!(found("a,b\n1,=A2/C2").contains("B2: =A2/C2 is an error: #DIV/0!"));
        // Nothing is wrong with these
        for t in ["item,2025,2026\ntea,1,2\nmilk,3,4\nsum,=SUM(B2:B3),=SUM(C2:C3)", "n,run\n3,=A2\n4,=B2+A3\n5,=B3+A4", "a,b\n1,=A2*2\n2,=A3*2\nall,=SUM(B2:B3)"] { assert_eq!(found(t), "", "{t}") }
    }
}
