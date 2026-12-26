//! Spreadsheets: a table of cells with formulas that everybody knows, worked out exactly, checked for mistakes, and explained.
//!
//! Typical questions: =SUMIF(A1:A5,">5") with A1:A5 = 3, 7, 9, 2, 6 | =PMT(5%/12,360,-200000) | A1=3, B1=4, C1=A1*B1 | check
//! this spreadsheet | what does VLOOKUP do | formula to count cells greater than 5 | what does #REF! mean
//! Truth: every function has an example that a test works out again; days and payments compared with Python; planted mistakes
//! that the check has to find, and sheets without any where it has to stay silent
//! Traps: =-2^2 is 4 there and -4 here, so it is written (-2)^2; the year 1900 has a 29 February there; a text that looks like a
//! number; a search that takes the nearest value; what is in a cell is never read as a question
//! Later: a sheet that is changed in its place, several sheets, formulas that fill many cells, pivot charts
#![forbid(unsafe_code)]
use quod_area::layout::{Boxes, Grid, Look, Side};
use quod_area::{say, Area, Basis::Exact, Basis::Machine, Basis::Sourced, Cx, Entry, No, Out, Say, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};
mod check;
mod engine;
mod funcs;
mod given;
mod help;
mod parse;
mod value;
use engine::{ring, Engine, Sheet, What, A};
use parse::{cell, formula, letters, name, F};
use value::{Fault, FAULTS, N, V};

const ODF: &str = "OASIS, Open Document Format 1.3, part 4: Recalculated Formula Format (OpenFormula)";
const HAND: &str = "worked out by hand and with Python";
const EUSPRIG: &str = "R. R. Panko, What we know about spreadsheet errors, Journal of End User Computing 10 (1998)";

fn sheet(cx: &Cx, e: &Expr) -> R<Sheet> {
    match Sheet::of(e) { Some(s) => Ok(s), None => cx.refuse(No::Input, "A sheet is a list of rows of cells, such as Sheet[{{3, 4, \"=A1*B1\"}}]") }
}
fn place(cx: &Cx, e: &Expr) -> R<(usize, usize)> {
    match e.as_str().and_then(cell) { Some(c) => Ok((c.row, c.col)), None => cx.refuse(No::Input, "A cell is named by its column and its row, as in B7") }
}
fn tired<T>(cx: &Cx) -> R<T> {
    cx.refuse(No::Unsupported, "This sheet needs more work than is done here: its ranges have more than thirty million cells together")
}
/// What is said beside a value or a sheet: circles, why there are errors, and what is read in another way than by Quod.
fn beside(cx: &mut Cx, e: &Engine, whole: bool) {
    for r in e.circles.iter().take(3) { cx.note(say!("These cells need each other, so none of them has a value: {r}", r = Expr::str(ring(r)))) }
    if whole { for (p, s) in e.said.iter().filter_map(|(p, s)| Some(((*p)?, s))).take(4) { cx.note(named(p, s)) } }
}
/// The sentence with the name of the cell in front.
fn named(p: (usize, usize), s: &Say) -> Say {
    let mut s = s.clone();
    s.pattern = format!("{{cell_}}: {}", s.pattern).into();
    s.with.push(("cell_".into(), Expr::str(name(p.0, p.1))));
    s
}
fn about(v: &V) -> bool {
    matches!(v, V::Num(N::About(_), _))
}
/// The value of one formula over a sheet, or a sentence that says why there is none.
fn worked(cx: &mut Cx, f: &F, s: &Sheet) -> R<A> {
    let mut e = Engine::new(s);
    let v = e.alone(f);
    cx.spend(20 * e.steps)?;
    if e.tired() { return tired(cx) }
    if let A::One(V::Fault(x)) = &v {
        let mut need = None;
        f.each(&mut |f| if let F::Cell(c) = f { need = need.or(Some(*c).filter(|c| matches!(s.at(c.row, c.col), What::Is(V::Empty)))) });
        if let Some(r) = e.circles.first() { return cx.refuse(No::Undefined, say!("These cells need each other, so none of them has a value: {r}", r = Expr::str(ring(r)))) }
        return match e.said.last() {
            Some((p, m)) => { let m = p.map_or_else(|| m.clone(), |p| named(p, m)); cx.refuse(if *x == Fault::Name || *x == Fault::Value { No::Input } else { No::Undefined }, m) }
            None => cx.refuse(No::Undefined, say!("The result is the error {x}: {why}", x = Expr::str(x.sign()), why = Expr::str(meaning(*x)))),
        };
    }
    beside(cx, &e, false);
    if match &v { A::One(v) => about(v), A::Many(g) => g.v.iter().any(about) } { cx.rests_on(Machine) }
    Ok(v)
}
fn read(cx: &Cx, e: &Expr) -> R<F> {
    match formula(e.as_str().unwrap_or("")) { Ok(f) => Ok(f), Err(m) => cx.refuse(No::Input, m) }
}
fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, s) = (read(cx, &a[0])?, sheet(cx, &a[1])?);
    let mut cells = 0;
    f.each(&mut |f| cells += usize::from(matches!(f, F::Cell(_) | F::Range(..))));
    let mut only = false;
    f.each(&mut |f| only |= matches!(f, F::Call(n, _) if ["ROW", "ROWS", "COLUMN", "COLUMNS"].contains(&&n[..])));
    if cells > 0 && s.rows.is_empty() && !only { return cx.refuse(No::Input, say!("What stands in the cells? Write it behind the formula, as in {e}", e = Expr::str("=SUM(A1:A3) with A1:A3 = 3, 7, 9"))) }
    let v = worked(cx, &f, &s)?;
    if funcs::turned(&f) { cx.note(say!("A sheet takes a minus in front before a power and works powers out from the left, so this is {f}. Quod itself reads -2^2 as -4 and 2^3^2 as 512", f = Expr::str(f.write(&parse::Cell::show, true)))) }
    if let A::One(v @ V::Num(N::Exact(r), _)) = &v { if !plain(r) { cx.note(say!("In a cell this stands as {v}", v = Expr::str(v.shown()))) } }
    Ok(Out::Done(match v {
        A::One(V::Empty) => 0.into(),
        A::One(v) => v.expr(),
        A::Many(g) => {
            if g.have.0 * g.have.1 > 10_000 { return cx.refuse(No::Unsupported, "This gives more than ten thousand values") }
            Expr::list((0..g.have.0).map(|r| Expr::list((0..g.have.1).map(|c| g.at(r, c).expr()).collect())).collect())
        }
    }))
}
fn all<'a>(cx: &mut Cx, s: &'a Sheet) -> R<Engine<'a>> {
    let mut e = Engine::new(s);
    e.all();
    cx.spend(20 * e.steps)?;
    if e.tired() { return tired(cx) }
    Ok(e)
}
fn calculate(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sheet(cx, &a[0])?;
    let e = all(cx, &s)?;
    beside(cx, &e, true);
    if let Some((p, f)) = s.formulas().find(|(_, f)| funcs::turned(f)) { cx.note(say!("{p} is {f}: a sheet takes a minus in front before a power and works powers out from the left", p = Expr::str(name(p.0, p.1)), f = Expr::str(f.write(&parse::Cell::show, true)))) }
    if e.vals.iter().flatten().flatten().any(about) { cx.rests_on(Machine) }
    Ok(Out::Done(s.expr()))
}
fn values(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sheet(cx, &a[0])?;
    let e = all(cx, &s)?;
    beside(cx, &e, true);
    if e.vals.iter().flatten().flatten().any(about) { cx.rests_on(Machine) }
    let wide = s.wide();
    Ok(Out::Done(Expr::list((0..s.rows.len()).map(|r| Expr::list((0..wide).map(|c| e.get(r, c).expr()).collect())).collect())))
}
fn audit(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sheet(cx, &a[0])?;
    if s.rows.is_empty() { return cx.refuse(No::Input, "Paste the cells below the question, with their formulas: columns with commas, semicolons or tabs between them, as they are copied from a sheet") }
    all(cx, &s)?;
    let (v, n) = check::look(&s);
    cx.note(say!("{n} formulas and {m} rows were looked through. A check finds what looks unusual; it cannot know what was meant", n, m = s.rows.len()));
    if v.is_empty() { return Ok(Out::Done(Expr::list(vec![Expr::call("Rule", vec![Expr::str("found"), Expr::str("nothing unusual")])]))) }
    Ok(Out::Done(check::said(v)))
}
fn set(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut s, p) = (sheet(cx, &a[0])?, place(cx, &a[1])?);
    let Some(w) = What::of(&a[2]) else { return cx.refuse(No::Input, "A cell holds a number, a text, a date, True or False, or a formula between quotes") };
    if !s.set(p.0, p.1, w) { return cx.refuse(No::Unsupported, "The sheet would have more than 200,000 cells") }
    Ok(Out::Done(s.expr()))
}
/// Texts typed into cells one after the other, as the page and the notebook send them.
fn edit(cx: &mut Cx, a: &[Expr]) -> R {
    let mut s = sheet(cx, &a[0])?;
    for t in a[1].args_of("List").unwrap_or_default() {
        let Some([c, t]) = t.args_of("Rule") else { continue };
        let (p, t) = (place(cx, c)?, t.as_str().map_or_else(|| t.to_string(), String::from));
        if !s.set(p.0, p.1, engine::what(&t)) { return cx.refuse(No::Unsupported, "The sheet would have more than 200,000 cells") }
    }
    s.trim();
    let e = all(cx, &s)?;
    beside(cx, &e, true);
    if e.vals.iter().flatten().flatten().any(about) { cx.rests_on(Machine) }
    Ok(Out::Done(s.expr()))
}
fn typed(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sheet(cx, &a[0])?;
    Ok(Out::Done(Expr::list((0..s.rows.len()).map(|r| Expr::list((0..s.wide()).map(|c| Expr::str(s.at(r, c).typed())).collect())).collect())))
}
fn fill(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut s, p, q) = (sheet(cx, &a[0])?, place(cx, &a[1])?, place(cx, &a[2])?);
    if (p.0.abs_diff(q.0) + 1).saturating_mul(p.1.abs_diff(q.1) + 1) > engine::MOST { return cx.refuse(No::Unsupported, "The sheet would have more than 200,000 cells") }
    let from = s.at(p.0, p.1).clone();
    for r in p.0.min(q.0)..=p.0.max(q.0) { for c in p.1.min(q.1)..=p.1.max(q.1) {
        let w = match &from { What::Formula(f) => What::Formula(f.moved(r as i64 - p.0 as i64, c as i64 - p.1 as i64)), w => w.clone() };
        if !s.set(r, c, w) { return cx.refuse(No::Unsupported, "The sheet would have more than 200,000 cells") }
    } }
    Ok(Out::Done(s.expr()))
}
fn copied(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, p, q) = (read(cx, &a[0])?, place(cx, &a[1])?, place(cx, &a[2])?);
    let g = f.moved(q.0 as i64 - p.0 as i64, q.1 as i64 - p.1 as i64);
    cx.note("A $ in front of a letter or a number keeps it as it is; everything else moves along with the formula");
    Ok(Out::Done(Expr::str(g.text())))
}
/// Where one number has to go so that a formula gives what is wanted.
fn goal(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, t, x) = (sheet(cx, &a[0])?, place(cx, &a[1])?, place(cx, &a[3])?);
    let Some(want) = a[2].as_rat() else { return cx.refuse(No::Input, "The wanted value is a number") };
    if !matches!(s.at(t.0, t.1), What::Formula(_)) { return cx.refuse(No::Input, say!("There is no formula in {t}, so nothing changes it", t = Expr::str(name(t.0, t.1)))) }
    if matches!(s.at(x.0, x.1), What::Formula(_)) { return cx.refuse(No::Input, say!("In {x} stands a formula. The cell that is changed has to hold a number", x = Expr::str(name(x.0, x.1)))) }
    let mut s = s;
    let mut off = |cx: &mut Cx, n: N| -> R<Option<N>> {
        if !s.set(x.0, x.1, What::Is(V::n(n))) { return Ok(None) }
        let mut e = Engine::new(&s);
        e.ready(t);
        cx.spend(200 + 20 * e.steps)?;
        Ok(match e.get(t.0, t.1) { V::Num(v, _) => Some(v.sub(&N::Exact(want.clone()))), _ => None })
    };
    let done = |v: Expr| Ok(Out::Done(Expr::list(vec![Expr::call("Rule", vec![a[3].clone(), v])])));
    // A straight line first, and exactly
    if let (Some(p), Some(q)) = (off(cx, N::int(1))?, off(cx, N::int(2))?) {
        if let Some(at) = q.sub(&p).neg().div(&N::int(1)).filter(|d| !d.zero()).and_then(|d| p.div(&d)).map(|d| N::int(1).add(&d)) {
            if let (N::Exact(r), Some(z)) = (&at, off(cx, at.clone())?) { if matches!(z, N::Exact(_)) && z.zero() { return done(Expr::rat(r.clone())) } }
        }
    }
    cx.rests_on(Machine);
    let start = match Sheet::of(&a[0]).map(|s| s.at(x.0, x.1).clone()) { Some(What::Is(V::Num(n, _))) => n.f(), _ => 0.0 };
    let mut last: Option<(f64, f64)> = None;
    let steps: Vec<f64> = std::iter::once(0.0).chain((0..160).map(|k| 1e-3 * 1.16f64.powi(k))).collect();
    for side in [1.0, -1.0] {
        last = last.filter(|_| side > 0.0);
        for d in &steps {
            let u = start + side * d * start.abs().max(1.0).min(1e3);
            let Some(v) = off(cx, N::About(u))?.map(|v| v.f()) else { last = None; continue };
            if v == 0.0 { return done(Expr::real(u)) }
            if let Some((mut p, fp)) = last.filter(|l| (l.1 < 0.0) != (v < 0.0)) {
                let (mut q, mut mid) = (u, 0.0);
                for _ in 0..100 { mid = (p + q) / 2.0; match off(cx, N::About(mid))?.map(|v| v.f()) { Some(m) if (m < 0.0) == (fp < 0.0) => p = mid, Some(_) => q = mid, None => break } }
                // A jump over the value is no place where it is reached
                if let Some(z) = off(cx, N::About(mid))?.map(|z| z.f().abs()).filter(|z| *z <= 1e-7 * want.to_f64().abs().max(1.0)) {
                    let _ = z;
                    cx.note("There may be other numbers that do it as well; this one is the nearest that was found");
                    return done(Expr::real(mid));
                }
            }
            last = Some((u, v));
        }
    }
    cx.refuse(No::Unsupported, say!("No number in {x} was found that gives this value", x = a[3].clone()))
}
fn uses(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, p) = (sheet(cx, &a[0])?, place(cx, &a[1])?);
    let mut need: Vec<String> = vec![];
    if let What::Formula(f) = s.at(p.0, p.1) { f.each(&mut |f| if matches!(f, F::Cell(_) | F::Range(..)) { let t = f.write(&parse::Cell::show, false).replace('$', ""); if !need.contains(&t) { need.push(t) } }) }
    let there: Vec<String> = s.formulas().filter(|(_, f)| { let mut b = false; f.each(&mut |f| b |= match f { F::Cell(c) => (c.row, c.col) == p, F::Range(x, y) => (x.row..=y.row).contains(&p.0) && (x.col..=y.col).contains(&p.1), _ => false }); b }).map(|(q, _)| name(q.0, q.1)).collect();
    let words = |v: Vec<String>| Expr::str(if v.is_empty() { "nothing".into() } else { v.join(", ") });
    Ok(Out::Done(Expr::list(vec![Expr::call("Rule", vec![Expr::str("needs"), words(need)]), Expr::call("Rule", vec![Expr::str("is needed by"), words(there)])])))
}

// ---------- files ----------
fn field(t: &str) -> String {
    if t.contains([',', '"', '\n', '\r']) { format!("\"{}\"", t.replace('"', "\"\"")) } else { t.into() }
}
fn text(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sheet(cx, &a[0])?;
    let wide = s.wide();
    let e = if a[1].is_sym("True") { Some(all(cx, &s)?) } else { None };
    let line = |r: usize| (0..wide).map(|c| field(&e.as_ref().map_or_else(|| s.at(r, c).typed(), |e| e.get(r, c).typed()))).collect::<Vec<_>>().join(",");
    Ok(Out::Done(Expr::str((0..s.rows.len()).map(|r| line(r) + "\n").collect::<String>())))
}
fn from_text(cx: &mut Cx, a: &[Expr]) -> R {
    match given::table(a[0].as_str().unwrap_or("")) { Some(s) => Ok(Out::Done(s.expr())), None => cx.refuse(No::Input, "There are no cells in this text, or more than 200,000") }
}
fn open(cx: &mut Cx, a: &[Expr]) -> R {
    let path = a[0].as_str().unwrap_or("");
    let low = path.to_lowercase();
    if low.ends_with(".xlsx") { let b = Expr::call("ByteArray", vec![Expr::bytes(cx.read(path)?)]); return from_book(cx, &[b]) }
    if !low.ends_with(".csv") && !low.ends_with(".tsv") && !low.ends_with(".txt") { return cx.refuse(No::Unsupported, "Sheets are opened from files with the ending .csv, .tsv, .txt or .xlsx here") }
    let b = cx.read(path)?;
    match String::from_utf8(b) { Ok(t) => from_text(cx, &[Expr::str(t.trim_start_matches('\u{feff}'))]), Err(_) => cx.refuse(No::Input, say!("{path} is no text in UTF-8", path)) }
}
/// The bytes of a workbook are read by the area `formats`, which gives the formulas as they stand there.
fn from_book(cx: &mut Cx, a: &[Expr]) -> R {
    let call = Expr::call("ImportByteArray", vec![a[0].clone(), Expr::list(vec![Expr::str("XLSX"), Expr::str("Formulas")])]);
    let v = match cx.attempt(&call, 20_000_000)? { Ok(v) => v, Err(m) => return cx.refuse(No::Input, m) };
    let mut rows = vec![];
    for r in v.args_of("List").and_then(|v| v.first()).and_then(|r| r.args_of("List")).unwrap_or(&[]) {
        let mut row = vec![];
        for x in r.args_of("List").unwrap_or(&[]) {
            // A formula that others share comes with the way from its first cell
            let copy = x.as_str().and_then(|t| t.strip_prefix("=\u{1}")).and_then(|t| t.split_once('\u{1}')).and_then(|(by, f)| { let (r, c) = by.split_once(',')?; Some((r.parse::<i64>().ok()?, c.parse::<i64>().ok()?, f)) });
            row.push(match copy { Some((r, c, f)) => match formula(f) { Ok(f) => What::Formula(f.moved(r, c)), Err(m) => What::Odd(format!("={f}"), m) }, None => What::of(x).unwrap_or_else(|| What::Is(V::Text(x.to_string()))) });
        }
        rows.push(row);
    }
    let s = Sheet { rows };
    if s.rows.is_empty() || s.rows.len() * s.wide() > engine::MOST { return cx.refuse(No::Input, "There are no cells in this workbook, or more than 200,000") }
    Ok(Out::Done(s.expr()))
}
fn to_book(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sheet(cx, &a[0])?;
    let e = all(cx, &s)?;
    // An empty cell is a text without signs; a date and a sum of money go as what they are
    let plain = |v: V| match v { V::Num(n, value::Look::Date) => V::Num(n, value::Look::Date).expr(), V::Num(n, _) => V::n(n).expr(), v => v.expr() };
    let cell = |r: usize, c: usize| match s.at(r, c) { What::Is(v) => plain(v.clone()), w => Expr::call("SheetFormula", vec![if let What::Formula(f) = w { Expr::str(f.filed().text()) } else { w.expr() }, match e.get(r, c) { V::Num(n, _) => V::n(n).expr(), v => v.expr() }]) };
    let rows = Expr::list((0..s.rows.len()).map(|r| Expr::list((0..s.wide()).map(|c| cell(r, c)).collect())).collect());
    Ok(Out::Eval(Expr::call("ExportByteArray", vec![rows, Expr::str("XLSX")])))
}
fn save(cx: &mut Cx, a: &[Expr]) -> R {
    let path = a[1].as_str().unwrap_or("");
    let low = path.to_lowercase();
    if low.ends_with(".xlsx") {
        let book = if a[2].is_sym("True") { Expr::call("ExportByteArray", vec![cx.value(&Expr::call("SheetValues", vec![a[0].clone()]))?, Expr::str("XLSX")]) } else { Expr::call("SheetToBook", vec![a[0].clone()]) };
        let b = cx.value(&Expr::call("Normal", vec![book]))?;
        let b: Vec<u8> = (0..b.len()).filter_map(|k| b.at(k)?.as_i64().and_then(|n| u8::try_from(n).ok())).collect();
        if b.is_empty() { return cx.refuse(No::Unsupported, "The sheet could not be written") }
        cx.write(path, &b)?;
        return Ok(Out::Done(a[1].clone()));
    }
    if !low.ends_with(".csv") { return cx.refuse(No::Unsupported, "A sheet with its formulas is saved as .csv or .xlsx here") }
    let Out::Done(t) = text(cx, &[a[0].clone(), a[2].clone()])? else { return cx.refuse(No::Unsupported, "The sheet could not be written") };
    cx.write(path, t.as_str().unwrap_or("").as_bytes())?;
    Ok(Out::Done(a[1].clone()))
}

// ---------- help ----------
fn rows(v: Vec<(&str, String)>) -> R {
    Ok(Out::Done(Expr::list(v.into_iter().map(|(k, t)| Expr::call("Rule", vec![Expr::str(k), Expr::str(t)])).collect())))
}
fn explain(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(h) = a[0].as_str().and_then(help::find) else { return cx.refuse(No::Input, "There is no such function here") };
    let (f, c) = h.example.split_once(" with ").unwrap_or((h.example, ""));
    let mut v = vec![("does", h.is.to_string()), ("is written", format!("={}({})", h.name, h.args)), ("example", f.into())];
    if !c.is_empty() { v.push(("with the cells", c.into())) }
    v.push(("gives", h.gives.into()));
    if h.args.contains('[') { cx.note("What stands in square brackets can be left out") }
    rows(v)
}
fn recipe(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(w) = a[0].as_str().and_then(help::wish) else { return cx.refuse(No::Unsupported, "No formula for this is known here yet") };
    // The number that somebody names stands in the formula, where the example has a 5
    let own = a[0].as_str().unwrap_or("").split_whitespace().map(|t| t.trim_end_matches(['%', ',', '?'])).filter(|t| value::number(t).is_some()).collect::<Vec<_>>();
    let mut e = w.example.to_string();
    if let [n] = own[..] { for (x, y) in [(">5\"", ">{}\""), ("<5\"", "<{}\""), (">5,", ">{},"), ("5%)", "{}%)")] { if !e.contains("PMT") && !e.contains('^') { e = e.replace(x, &y.replace("{}", n)) } } }
    let gives = given::ask(&e).map_or(w.gives.to_string(), |v| v.shown());
    let (f, c) = e.split_once(" with ").unwrap_or((&e, ""));
    let mut v = vec![("formula", f.to_string()), ("it does", w.does.into())];
    if !c.is_empty() { v.push(("with the cells", c.into())) }
    v.push(("gives", gives));
    cx.note("Put your own cells and numbers in the place of these. Some programs want a semicolon between the arguments where a comma stands here");
    rows(v)
}
fn in_words(cx: &mut Cx, a: &[Expr]) -> R {
    let f = read(cx, &a[0])?;
    let mut seen: Vec<&str> = vec![];
    let mut v = vec![];
    f.each(&mut |f| if let F::Call(n, _) = f { if let Some(h) = help::find(n).filter(|h| !seen.contains(&h.name)) { seen.push(h.name); v.push((h.name, h.is.to_string())) } });
    let mut cells: Vec<String> = vec![];
    f.each(&mut |f| if matches!(f, F::Cell(_) | F::Range(..)) { let t = f.write(&parse::Cell::show, false); if !cells.contains(&t) { cells.push(t) } });
    if !cells.is_empty() { v.push(("uses the cells", cells.join(", "))) }
    if v.is_empty() { return cx.refuse(No::Input, "There is no function and no cell in this formula") }
    cx.note("From the outside to the inside: what stands between the brackets of a function is worked out first");
    rows(v)
}
fn meaning(f: Fault) -> &'static str {
    match f {
        Fault::Div => "something is divided by 0 or by an empty cell. Look at the divisor, or write IFERROR around it",
        Fault::Missing => "a search found nothing. Look for spaces and for numbers that are texts",
        Fault::Name => "a name is not known: a function is misspelt, or a text stands without quotes",
        Fault::Value => "a value is of the wrong kind, such as a text where a number is needed",
        Fault::Place => "a cell is gone: a row or column that the formula used was deleted, or the formula was copied over the edge",
        Fault::Number => "there is no such number, or it is too large, such as the square root of -1",
        Fault::Circle => "a formula needs its own result, directly or through other cells",
    }
}
/// Whether the decimals end: such a value is shown as a cell shows it.
fn plain(r: &Rat) -> bool {
    let (mut d, two, five) = (r.den().clone(), Int::from(2), Int::from(5));
    for p in [two, five] { while (&d % &p).is_zero() { d = &d / &p; } }
    d == Int::from(1)
}
fn column(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_i64().and_then(|n| usize::try_from(n).ok()).filter(|n| (1..=parse::COLS).contains(n)) {
        Some(n) => Ok(Out::Done(Expr::str(letters(n - 1)))),
        None => cx.refuse(No::Input, say!("A sheet has the columns 1 to {n}, which is {l}", n = parse::COLS as i64, l = Expr::str(letters(parse::COLS - 1)))),
    }
}
fn fault(t: &str) -> Option<Fault> {
    let u: String = t.trim().to_uppercase().chars().filter(|c| c.is_alphanumeric()).collect();
    if t.trim() == "#####" || t.trim().len() > 2 && t.trim().bytes().all(|b| b == b'#') { return None }
    FAULTS.into_iter().find(|f| f.sign().chars().filter(|c| c.is_alphanumeric()).eq(u.chars())).filter(|_| t.contains('#'))
}
fn error(_: &mut Cx, a: &[Expr]) -> R {
    let Some(f) = a[0].as_str().and_then(fault) else { return Ok(Out::Done(a[0].clone())) };
    Ok(Out::Done(Expr::str(meaning(f))))
}

// ---------- how it looks ----------
const TALL: usize = 60;
const WIDE: usize = 20;
fn boxes(e: &Expr) -> Option<Boxes> {
    let s = Sheet::of(e)?;
    let mut g = Engine::new(&s);
    g.all();
    if g.tired() { return None }
    let look = |l: Look, t: String| Boxes::Look(l, Box::new(Boxes::Text(t)));
    let wide = s.wide().clamp(1, WIDE);
    let mut rows = vec![std::iter::once(Boxes::Text(String::new())).chain((0..wide).map(|c| look(Look { colour: "dim", ..Look::default() }, letters(c)))).collect::<Vec<_>>()];
    for r in 0..s.rows.len().clamp(1, TALL) {
        let mut row = vec![look(Look { colour: "dim", ..Look::default() }, (r + 1).to_string())];
        for c in 0..wide {
            let v = g.get(r, c);
            let b = if matches!(v, V::Fault(_)) { look(Look { colour: "bad", ..Look::default() }, v.shown()) } else { Boxes::Text(v.shown()) };
            row.push(match s.at(r, c) { What::Formula(f) => Boxes::Hint(Box::new(b), Box::new(Boxes::Text(f.text()))), What::Odd(t, _) => Boxes::Hint(Box::new(b), Box::new(Boxes::Text(t.clone()))), _ => b });
        }
        rows.push(row);
    }
    let sides = std::iter::once(Side::Right).chain((0..wide).map(|c| if (0..s.rows.len()).any(|r| matches!(g.get(r, c), V::Num(..))) { Side::Right } else { Side::Left })).collect();
    let t = Boxes::Grid(Grid { rows, sides, head: true, stub: true, lines: true, gaps: [2, 1] });
    let more = s.rows.len() > TALL || s.wide() > WIDE;
    Some(if more { Boxes::Column(vec![t, Boxes::Text(format!("The first {} of {} rows and {wide} of {} columns are shown", s.rows.len().min(TALL), s.rows.len(), s.wide()))], Side::Left) } else { t })
}
fn why(e: &Expr) -> Option<String> {
    if Sheet::of(e).is_none() { Some("A sheet is a list of rows of cells: numbers, texts, dates, True, False, and formulas between quotes".into()) } else { boxes(e).is_none().then(|| "This sheet needs more work than is done here".into()) }
}

fn is_sheet(e: &Expr) -> bool {
    e.head_name() == Some("Sheet") && Sheet::of(e).is_some()
}
fn typed_sheet(t: &str) -> Option<Expr> {
    given::cells(t).or_else(|| given::table(t).filter(given::alive)).map(|s| s.expr())
}
fn is_formula(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.starts_with('=') && t.len() > 1)
}
fn typed_formula(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('`');
    let f = formula(t).ok()?;
    let mut b = false;
    f.each(&mut |f| b |= matches!(f, F::Call(..) | F::Cell(_) | F::Range(..)));
    (b && (t.starts_with('=') || matches!(f, F::Call(..)))).then(|| Expr::str(format!("={}", t.trim_start_matches('=').trim())))
}
fn is_place(e: &Expr) -> bool {
    e.as_str().and_then(cell).is_some()
}
fn typed_place(t: &str) -> Option<Expr> {
    let t = t.trim();
    cell(t).map(|c| Expr::str(name(c.row, c.col)))
}
fn typed_function(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches("()").trim_start_matches('=').to_uppercase();
    help::find(&t).map(|h| Expr::str(h.name))
}
/// The names under which people ask for a spreadsheet; the answer names none of them.
const PROGRAMS: &[&str] = &["spreadsheet", "a spreadsheet", "the spreadsheet", "spreadsheets", "a sheet", "sheets", "excel", "ms excel", "microsoft excel", "google sheets", "libreoffice", "libreoffice calc", "libre office", "openoffice"];
fn program(t: &str) -> Option<Expr> {
    PROGRAMS.contains(&&t.trim().to_lowercase()[..]).then(|| Expr::str("a spreadsheet"))
}

pub const AREA: Area = Area::new("sheet", "Spreadsheets", &[
    // ---------- kinds ----------
    Entry::kind("SheetCells", "cells with what stands in them: A1 = 3, B1 = 4, C1 = A1*B1", is_sheet).read(typed_sheet).samples(&[("A1 = 3, B1 = 4, C1 = A1*B1", "Sheet[{{3, 4, \"=A1*B1\"}}]")]),
    Entry::kind("SheetFormula", "a formula of a spreadsheet: =SUM(A1:A3)", is_formula).read(typed_formula).samples(&[("=SUM(A1:A3)", "\"=SUM(A1:A3)\"")]),
    Entry::kind("SheetTypes", "what is typed into cells: {\"A1\" -> \"5\", \"B1\" -> \"=A1*2\"}", |e| e.args_of("List").is_some_and(|l| l.iter().all(|t| t.args_of("Rule").is_some_and(|r| r.len() == 2)))).samples(&[("one cell", "{\"A1\" -> \"5\"}"), ("two cells", "{\"A2\" -> \"=A1*2\", \"B1\" -> \"tea\"}")]),
    Entry::kind("SheetPlace", "the name of a cell: B7", is_place).read(typed_place).samples(&[("B7", "\"B7\"")]),
    Entry::kind("SheetFunction", "the name of a function in spreadsheets: VLOOKUP", |e| e.as_str().and_then(help::find).is_some()).read(typed_function).samples(&[("VLOOKUP", "\"VLOOKUP\""), ("countif", "\"COUNTIF\"")]),
    Entry::kind("SheetFault", "an error in a cell: #REF!", |e| e.as_str().and_then(fault).is_some()).read(|t| fault(t).map(|f| Expr::str(f.sign()))).samples(&[("#REF!", "\"#REF!\""), ("#DIV/0!", "\"#DIV/0!\"")]),
    Entry::kind("SheetWish", "what a formula is wanted for: count cells greater than 5", |e| e.as_str().and_then(help::wish).is_some()).read(|t| help::wish(t).map(|_| Expr::str(t.trim()))).samples(&[("count cells greater than 5", "\"count cells greater than 5\"")]),
    Entry::kind("SheetProgram", "a spreadsheet", |e| e.as_str() == Some("a spreadsheet")).read(program).samples(&[("a spreadsheet", "\"a spreadsheet\"")]),

    // ---------- the sheet ----------
    Entry::layout("Sheet", "a table of cells: rows of numbers, texts, dates and formulas between quotes, which it shows worked out", boxes).why(why)
        .samples(&[("Sheet[{{3, 4, \"=A1*B1\"}}]", "Sheet[{{3, 4, \"=A1*B1\"}}]")]),
    Entry::run("SheetValue[formula: SheetFormula, cells: SheetCells = Sheet[{}]] -> Any", "the value of a formula as a spreadsheet works it out, over the cells of a sheet", Exact, value).pasted(given::pasted).cite(ODF)
        .ask(&["(spreadsheet formula|value of the formula|value of the spreadsheet formula|work out the formula|result of the formula|evaluate the formula) [:] {formula}", "(spreadsheet formula|value of the formula|value of the spreadsheet formula|work out the formula|result of the formula|evaluate the formula) [:] {formula} (with|where|when|if|for) (the cells|cells|) {cells}"])
        .examples(&[
            ("=SUMIF(A1:A5, \">5\") with A1:A5 = 3, 7, 9, 2, 6", "22"),
            ("=ROUND(PMT(5%/12, 360, -200000), 2)", "26841/25"),
            ("=VLOOKUP(\"tea\", A1:B3, 2, FALSE) with A1:A3 = milk, tea, salt; B1:B3 = 1.2, 3.5, 0.9", "7/2"),
            ("=-2^2", "4"),
            ("=2^3^2", "64"),
            ("=DATE(2026, 12, 25) + 7", "DateObject[{2027, 1, 1}]"),
            ("=IF(A1>=50, \"passed\", \"failed\") with A1 = 72", "\"passed\""),
            ("=0.1+0.2=SUM(0.3)", "True"),
            ("=A1/B1 with A1 = 5; B1 = 0", "refused divided by 0"),
            ("=SUM(A1:A3)", "refused What stands in the cells"),
            ("=A1+1 with A1 = B1+1, B1 = A1", "refused need each other"),
            ("=TODAY()", "refused something else every time"),
            ("=SUM(1, 2", "refused ends too early"),
            ("=SUMM(1, 2)", "refused no function"),
            ("=1+\"a\"&B1 with B1 = 2", "refused a number is needed"),
        ]),
    Entry::run("SheetCalculate[cells: SheetCells] -> Any", "a sheet with all its formulas worked out, and why some of them have no value", Exact, calculate).cite(ODF)
        .ask(&["(spreadsheet|sheet|make a spreadsheet|make a sheet|calculate the sheet|calculate the spreadsheet|spreadsheet with|sheet with) [(with|cells|the cells)] [:] {cells}"])
        .cards(&[("What looks unusual", "SheetCheck[cells]")])
        .examples(&[
            ("A1=3, B1=4, C1=A1*B1", "Sheet[{{3, 4, \"=A1*B1\"}}]"),
            ("item,price,number,total\ntea,3.50,2,=B2*C2\nmilk,1.20,4,=B3*C3\nsum,,,=SUM(D2:D3)", "Sheet[{{\"item\", \"price\", \"number\", \"total\"}, {\"tea\", 7/2, 2, \"=B2*C2\"}, {\"milk\", 6/5, 4, \"=B3*C3\"}, {\"sum\", \"\", \"\", \"=SUM(D2:D3)\"}}]"),
            ("SheetCalculate[3]", "refused"),
        ]),
    Entry::run("SheetValues[cells: SheetCells] -> List", "the values of all cells, row by row", Exact, values).cite(ODF)
        .examples(&[("SheetValues[Sheet[{{3, 4, \"=A1*B1\"}, {\"=SUM(A1:C1)\", \"=A1/0\", True}}]]", "{{3, 4, 12}, {19, \"#DIV/0!\", True}}"), ("SheetValues[Sheet[{{\"=B1\", \"=A1\"}}]]", "{{\"#CIRCLE!\", \"#CIRCLE!\"}}")]),
    Entry::run("SheetCheck[cells: SheetCells = Sheet[{}]] -> List", "what looks wrong in a sheet: a formula unlike its neighbours, a number typed over a formula, a range that stops short, numbers that are texts, names that became dates, errors and circles", Exact, audit).cite(EUSPRIG)
        .ask(&["(check|audit|review|proofread|inspect) (this|my|the|a) (spreadsheet|sheet|spreadsheet for errors|sheet for errors|spreadsheet for mistakes|formulas)", "[(look for|are there|find)] (errors|mistakes) in (this|my|the) (spreadsheet|sheet)", "(check|audit|review|find errors in|find mistakes in|what is wrong in|what is wrong with) (the sheet|the spreadsheet|this sheet|this spreadsheet|the cells|) [:] {cells}"])
        .examples(&[
            ("check this spreadsheet\nitem,price,with tax\ntea,3,=B2*1.2\nmilk,2,=B3*1.2\nsalt,1,1.3\nbread,4,=B5*1.2\nsum,=SUM(B2:B4),=SUM(C2:C5)", "{\"C4\" -> \"the number 1.3 is typed in between the formulas of C3 and C5\", \"B6\" -> \"=SUM(B2:B4) leaves out the number in B5 beside its range\"}"),
            ("SheetCheck[Sheet[{{1, \"=A1*2\"}, {2, \"=A2*2\"}}]]", "{\"found\" -> \"nothing unusual\"}"),
            ("check this spreadsheet", "refused Paste the cells"),
        ]),
    Entry::run("SheetSet[cells: SheetCells, cell: SheetPlace, content: Any] -> Any", "the sheet with something else in one cell", Exact, set).cite(HAND)
        .examples(&[("SheetValues[SheetSet[Sheet[{{3, 4, \"=A1*B1\"}}], \"A1\", 5]]", "{{5, 4, 20}}"), ("SheetSet[Sheet[{{3}}], \"B2\", \"=A1^2\"]", "Sheet[{{3, \"\"}, {\"\", \"=A1^2\"}}]"), ("SheetSet[Sheet[{{3}}], \"A1\", x]", "refused A cell holds")]),
    Entry::run("SheetEdit[cells: SheetCells, typed: SheetTypes = {}] -> Any", "the sheet after texts were typed into cells: a number, a date, a formula behind =, or a text. A sheet that is shown takes them where it stands", Exact, edit).cite(HAND)
        .examples(&[
            ("SheetValues[SheetEdit[Sheet[{{3, 4, \"=A1*B1\"}}], {\"A1\" -> \"5\", \"B2\" -> \"=C1/2\"}]]", "{{5, 4, 20}, {\"\", 10, \"\"}}"),
            ("SheetEdit[Sheet[{{3, 4}, {5, 6}}], {\"A2\" -> \"\", \"B2\" -> \"\"}]", "Sheet[{{3, 4}}]"),
            ("SheetEdit[Sheet[{{3}}], {\"A1\" -> \"'5\", \"B1\" -> \"2026-12-25\"}]", "Sheet[{{\"5\", DateObject[{2026, 12, 25}]}}]"),
            ("SheetEdit[Sheet[{{3}}], {\"A0\" -> \"5\"}]", "refused "),
        ])
        .laws(&["SheetValues[SheetEdit[cells, {}]] === SheetValues[cells]", "SheetEdit[SheetEdit[cells, typed], typed] === SheetEdit[cells, typed]"]),
    Entry::run("SheetTyped[cells: SheetCells] -> List", "what somebody would type into each cell of a sheet, row by row", Exact, typed).cite(HAND)
        .examples(&[("SheetTyped[Sheet[{{3, \"5\", \"=A1*2\"}, {True, 1/4, \"tea\"}}]]", "{{\"3\", \"'5\", \"=A1*2\"}, {\"TRUE\", \"0.25\", \"tea\"}}")]),
    Entry::run("SheetFill[cells: SheetCells, from: SheetPlace, to: SheetPlace] -> Any", "copies a cell over a range, so that its formula moves along", Exact, fill).cite(HAND)
        .examples(&[("SheetFill[Sheet[{{1, \"=A1*10\"}, {2, \"\"}, {3, \"\"}}], \"B1\", \"B3\"]", "Sheet[{{1, \"=A1*10\"}, {2, \"=A2*10\"}, {3, \"=A3*10\"}}]"), ("SheetFill[Sheet[{{1}}], \"A1\", \"XFD1000000\"]", "refused more than 200,000")]),
    Entry::run("SheetCopied[formula: SheetFormula, from: SheetPlace, to: SheetPlace] -> Text", "what a formula becomes when it is copied to another cell", Exact, copied).cite(ODF)
        .ask(&["(copy|copying|if i copy|what happens if i copy|what becomes of) {formula} from {from} to {to}"])
        .examples(&[("copy =A1*$B$1 from C1 to C5", "\"=A5*$B$1\""), ("SheetCopied[\"=A1\", \"B2\", \"A1\"]", "\"=#REF!\"")]),
    Entry::run("SheetGoal[cells: SheetCells, target: SheetPlace, value: Number, change: SheetPlace] -> List", "the number that one cell needs so that a formula gives a wanted value", Exact, goal).cite(HAND)
        .ask(&["what must {change} be so that {target} is {value} [(:|with|in|if)] {cells}", "(goal seek|find|which) {change} (so that|such that|makes) {target} (is|equals|=|) {value} [(:|with|in|if)] {cells}"])
        .examples(&[
            ("what must A1 be so that C1 is 100: A1=3, B1=4, C1=A1*B1", "{\"A1\" -> 25}"),
            ("Round[100 * (\"A1\" /. SheetGoal[Sheet[{{1, \"=A1^2\"}}], \"B1\", 2, \"A1\"])]", "141"),
            ("SheetGoal[Sheet[{{1, \"=A1^2\"}}], \"B1\", -2, \"A1\"]", "refused No number"),
            ("SheetGoal[Sheet[{{1, 2}}], \"B1\", 5, \"A1\"]", "refused no formula"),
        ]),
    Entry::run("SheetUses[cells: SheetCells, cell: SheetPlace] -> List", "which cells a formula needs, and which formulas need the cell", Exact, uses).cite(HAND)
        .ask(&["(which cells does|what does) {cell} (need|depend on|use) [(in|:|with)] {cells}", "(what depends on|which cells need|which cells use|which formulas use) {cell} [(in|:|with)] {cells}"])
        .examples(&[("what depends on A1: A1=3, B1=4, C1=A1*B1", "{\"needs\" -> \"nothing\", \"is needed by\" -> \"C1\"}")]),

    // ---------- files ----------
    Entry::run("SheetText[cells: SheetCells, values: Truth = False] -> Text", "a sheet as text with commas (CSV), with its formulas or with their values", Exact, text).cite("RFC 4180")
        .examples(&[("SheetText[Sheet[{{\"a, b\", 3, \"=B1*2\"}}]]", "\"\\\"a, b\\\",3,=B1*2\\n\""), ("SheetText[Sheet[{{3, \"=A1*2\"}}], True]", "\"3,6\\n\"")]),
    Entry::run("SheetFromText[text: Text] -> Any", "a sheet from text with commas, semicolons or tabs, in which cells may hold formulas", Exact, from_text).cite("RFC 4180")
        .examples(&[("SheetFromText[\"3,4,=A1*B1\"]", "Sheet[{{3, 4, \"=A1*B1\"}}]"), ("SheetFromText[\"\"]", "refused no cells")]),
    Entry::run("SheetFromBook[bytes: Any] -> Any", "the first sheet of a workbook (.xlsx) with its formulas, from the bytes of the file", Exact, from_book).cite("ECMA-376")
        .examples(&[("SheetValues[SheetFromBook[SheetToBook[Sheet[{{\"a\", 3, \"=B1*2\", \"=IF(C1>5, \\\"big\\\", \\\"small\\\")\"}}]]]]", "{{\"a\", 3, 6, \"big\"}}"), ("SheetFromBook[ByteArray[\"YSxi\"]]", "refused")]),
    Entry::run("SheetToBook[cells: SheetCells] -> ByteArray", "a sheet as the bytes of a workbook (.xlsx), with its formulas and their values", Exact, to_book).cite("ECMA-376")
        .examples(&[("SheetFromBook[SheetToBook[Sheet[{{1, \"=A1*2\"}, {2, \"=A2*2\"}}]]]", "Sheet[{{1, \"=A1*2\"}, {2, \"=A2*2\"}}]")]),
    Entry::run("SheetOpen[path: Text] -> Any", "the sheet in a file with the ending .csv, .tsv, .txt or .xlsx, with its formulas", Sourced, open).acts().cite("RFC 4180")
        .examples(&[("SheetOpen[\"example.csv\"]", "Sheet[{{\"a\", \"b\"}, {1, 2}, {3, 4}}]"), ("SheetOpen[\"book.ods\"]", "refused with the ending")]),
    Entry::run("SheetSave[cells: SheetCells, path: Text, values: Truth = False] -> Text", "writes a sheet into a new file, .csv or .xlsx, with its formulas or with their values", Exact, save).acts().cite("RFC 4180")
        .examples(&[("CompoundExpression[SheetSave[Sheet[{{3, \"=A1*2\"}}], \"new.csv\"], ReadString[\"new.csv\"]]", "\"3,=A1*2\\n\""), ("SheetSave[Sheet[{{3}}], \"new.csv\"]", "\"new.csv\""), ("CompoundExpression[SheetSave[Sheet[{{3, \"=A1*2\"}}], \"new.csv\", True], ReadString[\"new.csv\"]]", "\"3,6\\n\""), ("CompoundExpression[SheetSave[Sheet[{{3, \"=A1*2\"}}], \"new.xlsx\"], SheetOpen[\"new.xlsx\"]]", "Sheet[{{3, \"=A1*2\"}}]"), ("SheetSave[Sheet[{{3}}], \"new.xls\"]", "refused saved as")]),

    // ---------- help ----------
    Entry::run("SheetHelp[function: SheetFunction, place: SheetProgram = \"a spreadsheet\"] -> List", "what a function of a spreadsheet does, how it is written, and an example", Exact, explain).cite(ODF)
        .ask(&["(what does|how does|how do i use|how to use|explain|help with|syntax of|how do you use|what is) [the] {function} [(function|formula|syntax)] [(do|work|mean)] in {place}", "(what does|how does) [the] {function} [(function|formula)] (do|work|mean)", "(how do i use|how to use|explain|help with|syntax of|how do you use) [the] {function} [(function|formula)]", "(how to write|how do i write|write) [(a|an)] {function} (formula|function|statement) in {place}", "{function} (function|formula|syntax|example|help|explained|usage)"])
        .examples(&[
            ("what does VLOOKUP do", "{\"does\" -> \"looks for a value in the first column of a table and gives the cell of another column in that row; FALSE as the last argument asks for exactly this value\", \"is written\" -> \"=VLOOKUP(value, table, column number, [near])\", \"example\" -> \"=VLOOKUP(\\\"tea\\\", A1:B3, 2, FALSE)\", \"with the cells\" -> \"A1:A3 = milk, tea, salt; B1:B3 = 1.2, 3.5, 0.9\", \"gives\" -> \"3.5\"}"),
            ("countif formula", "{\"does\" -> \"how many cells fit a condition\", \"is written\" -> \"=COUNTIF(range, condition)\", \"example\" -> \"=COUNTIF(A1:A5, \\\">5\\\")\", \"with the cells\" -> \"A1:A5 = 3, 7, 9, 2, 6\", \"gives\" -> \"3\"}"),
        ]),
    Entry::run("SheetRecipe[wish: SheetWish, place: SheetProgram = \"a spreadsheet\"] -> List", "a formula for what somebody wants to do in a spreadsheet, with an example", Exact, recipe).cite(ODF)
        .ask(&["(formula to|formula for|spreadsheet formula to|spreadsheet formula for|a formula to|a formula for|which formula do i need to|which formula|what formula can i use to|what is the formula to|what is the formula for|cell formula to) {wish} in {place}", "{place} (formula|formula to|formula for|function to|function for|how to|:) {wish}", "(how do i|how to|how can i|how do you) {wish} in {place}", "(spreadsheet formula to|spreadsheet formula for|cell formula to|which formula do i need to|what formula can i use to|formula to) {wish}", "(spreadsheet|google sheets|excel) {wish}", "{wish} in (a spreadsheet|the spreadsheet|a sheet|spreadsheets|google sheets|excel)"])
        .examples(&[
            ("formula to count cells greater than 5", "{\"formula\" -> \"=COUNTIF(A1:A5, \\\">5\\\")\", \"it does\" -> \"count the cells above a number\", \"with the cells\" -> \"A1:A5 = 3, 7, 9, 2, 6\", \"gives\" -> \"3\"}"),
            ("how do i combine two cells in a spreadsheet", "{\"formula\" -> \"=A1&\\\" \\\"&B1\", \"it does\" -> \"join two cells with a space between them\", \"with the cells\" -> \"A1 = Ada; B1 = Lovelace\", \"gives\" -> \"Ada Lovelace\"}"),
        ]),
    Entry::run("SheetColumn[number: Integer, place: SheetProgram = \"a spreadsheet\"] -> Text", "the letters of a column by its number: A to Z, then AA, AB, ...", Exact, column).cite(ODF)
        .ask(&["(which letter has column|what letter has column|what letter is column|which letter is column|letter of column|letters of column|name of column|column number|which column is number|what column is number|what is the column number|what is column number) {number} in {place}"])
        .examples(&[("which letter has column 28 in a spreadsheet", "\"AB\""), ("SheetColumn[702]", "\"ZZ\""), ("SheetColumn[16384]", "\"XFD\""), ("SheetColumn[0]", "refused columns 1 to")]),
    Entry::run("SheetInWords[formula: SheetFormula] -> List", "what the functions in a formula do, from the outside to the inside", Exact, in_words).cite(ODF)
        .ask(&["(explain|what does|explain the formula|what does the formula|explain this formula|understand|in words) [:] {formula} [(do|mean|calculate)]"])
        .examples(&[("explain =IFERROR(VLOOKUP(A2, D:E, 2, FALSE), 0)", "{\"IFERROR\" -> \"something else where a formula ends in an error\", \"VLOOKUP\" -> \"looks for a value in the first column of a table and gives the cell of another column in that row; FALSE as the last argument asks for exactly this value\", \"uses the cells\" -> \"A2, D:E\"}")]),
    Entry::run("SheetError[error: SheetFault, place: SheetProgram = \"a spreadsheet\"] -> Text", "what an error in a cell means and what to do about it", Exact, error).cite(ODF)
        .ask(&["(what does|what is|why does it say|why do i get|how do i fix|fix|meaning of|explain|how to fix) [the] [(error|a|an)] {error} [(error|errors)] [(mean|do|in a cell|in a sheet)]", "(what does|what is|why does it say|why do i get|how do i fix|meaning of|how to fix) [the] [(error|a|an)] {error} [error] [mean] in {place}", "why does {place} (say|show|give) [me] {error}", "{error} (error|errors|meaning|fix|mean)", "{error} [(error|errors|meaning|fix)] in (a spreadsheet|the spreadsheet|a sheet|spreadsheets|google sheets|excel)"])
        .examples(&[("what does #REF! mean", "\"a cell is gone: a row or column that the formula used was deleted, or the formula was copied over the edge\""), ("what does #DIV/0! mean", "\"something is divided by 0 or by an empty cell. Look at the divisor, or write IFERROR around it\"")]),

    // ---------- understood, and not there yet ----------
    Entry::planned("SheetBook[sheets: Any] -> Any", "several sheets whose formulas speak of each other"),
]);
