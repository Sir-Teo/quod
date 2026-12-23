//! Forms that many areas share: arrays of machine numbers, tables, series in time, models, and what tests and fits give
//! back. Only the forms and what is needed to make them stand here. The functions belong to the areas, which come one after
//! the other; an area that needs another form asks for it here, so that nobody invents a second one.
//!
//! | form | |
//! |---|---|
//! | `NumericArray[numbers, type, sizes]` | one packed list, rows first; `type` is the name of the memory: `"F64"`, `"F32"`, `"C64"`, `"I64"`, `"U8"` |
//! | `Tabular[{{name, kind, unit, values, gaps}, ...}, {"rows" -> n, ...}]` | columns; a gap is a number of a row in `gaps`, and what stands at its place in `values` means nothing |
//! | `TimeSeries[times, values, {"unit" -> u, "zone" -> z}]` | `times` is a list, or `{"every", start, step}` |
//! | `Model[letters, relations, wanted]` | a letter is `{name, {lo, hi}, {"unit" -> u, "given" -> v, "start" -> v}}` |
//! | `Chart[table, {"x" -> column, ...}, layers, options]` | drawn by one function that knows the row of every mark |
//! | `TestResult[call, rules]`, `FittedModel[call, rules]` | the call that made it, and `"Estimate"`, `"Interval"`, `"P"` and so on |
//! | `Diagram[blocks, wires]` | parts and what joins them; it can become a `Model` |
//!
//! Inside the relations of a model these names are reserved and refused until somebody builds them: `Derivative`,
//! `WhenEvent`, `Sampled`, `Distributed`, `Connect`.
use crate::{say, unit, Area, Basis::Exact, Basis::Unchecked, Cx, Entry, No, Out, R};
use quod_expr::{Data, Expr};

pub const FORMS: Area = Area::new("forms", "Tables, arrays, series and models", &[
    Entry::value("NumericArray", "an array of machine numbers, also of Infinity and of no number, that computes as other programs do").formed(is_array).short(array_text)
        .samples(&[("NumericArray[{1., 2., 4.}, \"F64\", {3}]", "NumericArray[{1., 2., 4.}, \"F64\", {3}]"), ("NumericArray[{1, 2, 3, 255}, \"U8\", {2, 2}]", "NumericArray[{1, 2, 3, 255}, \"U8\", {2, 2}]")]),
    Entry::run("NumericArray[numbers: List, type: Text = \"F64\"] -> NumericArray", "the numbers of a list, or of a list of equal rows, in this kind of memory", Unchecked, array)
        .examples(&[("NumericArray[{{1, 1/3}, {2, 5}}]", "NumericArray[{1., 0.3333333333333333, 2., 5.}, \"F64\", {2, 2}]"), ("NumericArray[{1, 300}, \"U8\"]", "refused does not fit"), ("NumericArray[{{1}, {2, 3}}]", "refused equal rows")]),
    Entry::run("NumericArray[numbers: List, type: Text, sizes: List] -> NumericArray", "the numbers one after the other, rows first, and how many there are in each direction", Unchecked, array)
        .examples(&[("NumericArray[{1, 2, 3, 4}, \"I64\", {2, 2}]", "NumericArray[{{1, 2}, {3, 4}}, \"I64\"]"), ("NumericArray[{1, 2, 3}, \"I64\", {2, 2}]", "refused do not make")]),
    Entry::run("Normal[a: NumericArray] -> List", "the lists of numbers that an array holds", Exact, lists).laws(&["NumericArray[Normal[a], Part[a, 2]] === a"])
        .examples(&[("Normal[NumericArray[{1., 2., 3., 4.}, \"F64\", {2, 2}]]", "{{1., 2.}, {3., 4.}}")]),
    Entry::value("Tabular", "a table with named columns").formed(is_table).short(table_text)
        .samples(&[("Tabular[{\"price\" -> {3, 4}, \"name\" -> {\"tea\", \"milk\"}}]", "Tabular[{\"price\" -> {3, 4}, \"name\" -> {\"tea\", \"milk\"}}]"), ("Tabular[{\"mass\" -> {Quantity[3, \"kg\"], Missing[], Quantity[5, \"kg\"]}}]", "Tabular[{\"mass\" -> {Quantity[3, \"kg\"], Missing[], Quantity[5, \"kg\"]}}]")]),
    Entry::run("Tabular[columns: List, about: List = {}] -> Tabular", "a table of columns such as \"price\" -> {3, 4}; Missing[] is a gap", Exact, table).cite("Codd, A Relational Model of Data for Large Shared Data Banks (1970)")
        .examples(&[("Tabular[{\"mass\" -> {Quantity[3, \"kg\"], Missing[]}}]", "Tabular[{{\"mass\", \"number\", \"kg\", {3, 0}, {2}}}, {\"rows\" -> 2}]"), ("Tabular[{\"a\" -> {1, 2}, \"b\" -> {1}}]", "refused equally long"), ("Tabular[{\"a\" -> {1}, \"a\" -> {2}}]", "refused two columns")]),
    Entry::run("TableColumn[t: Tabular, name: Text] -> List", "a column of a table, with its unit and its gaps", Exact, column).cite("Codd, A Relational Model of Data for Large Shared Data Banks (1970)")
        .examples(&[("TableColumn[Tabular[{\"mass\" -> {Quantity[3, \"kg\"], Missing[]}}], \"mass\"]", "{Quantity[3, \"kg\"], Missing[]}"), ("TableColumn[Tabular[{\"mass\" -> {1}}], \"size\"]", "refused no column")]),
    Entry::value("TimeSeries", "values in the course of time").formed(is_series).samples(&[("TimeSeries[{\"every\", 0, 1}, {3, 4, 5}, {}]", "TimeSeries[{\"every\", 0, 1}, {3, 4, 5}, {}]"), ("TimeSeries[{0, 1, 5}, {3, 4, 5}, {\"unit\" -> \"m\"}]", "TimeSeries[{0, 1, 5}, {3, 4, 5}, {\"unit\" -> \"m\"}]")]),
    Entry::value("Model", "letters, what holds between them, and what is wanted").formed(is_model)
        .samples(&[("Model[{{\"x\", {0, Infinity}, {\"unit\" -> \"m\"}}}, {x^2 == Quantity[4, \"m^2\"]}, {\"find\" -> {\"x\"}}]", "Model[{{\"x\", {0, Infinity}, {\"unit\" -> \"m\"}}}, {x^2 == Quantity[4, \"m^2\"]}, {\"find\" -> {\"x\"}}]")]),
    Entry::run("SolveModel[m: Model] -> List", "every way in which all relations of a model hold, each a list of rules", Exact, solve).cite("each answer is put into the relations")
        .examples(&[
            ("SolveModel[Model[{{\"x\", {-Infinity, Infinity}, {\"unit\" -> \"m\"}}, {\"y\", {-Infinity, Infinity}, {\"unit\" -> \"m\"}}}, {x + y == Quantity[10, \"m\"], x - y == Quantity[200, \"cm\"]}, {}]]", "{{\"x\" -> Quantity[6, \"m\"], \"y\" -> Quantity[4, \"m\"]}}"),
            ("SolveModel[Model[{{\"x\", {0, Infinity}, {\"unit\" -> \"m\"}}}, {x^2 == Quantity[4, \"m^2\"]}, {}]]", "{{\"x\" -> Quantity[2, \"m\"]}}"),
            ("SolveModel[Model[{{\"x\", {-Infinity, Infinity}, {}}}, {x + 1 == 2, x == 3}, {}]]", "{}"),
            ("SolveModel[Model[{{\"x\", {-Infinity, Infinity}, {\"unit\" -> \"m\"}}}, {x == Quantity[4, \"s\"]}, {}]]", "refused different things"),
            ("SolveModel[Model[{{\"x\", {-Infinity, Infinity}, {}}, {\"y\", {-Infinity, Infinity}, {}}}, {x + y == 3}, {}]]", "refused too few"),
        ]),
    Entry::value("LinearSystem", "a system that is linear in what goes in, by its transfer function or its states").formed(is_linear).samples(&[("LinearSystem[{\"transfer\", {{1}}, {{1, 1}}}, {\"variable\" -> \"s\"}]", "LinearSystem[{\"transfer\", {{1}}, {{1, 1}}}, {\"variable\" -> \"s\"}]")]),
    Entry::value("Chart", "a table with what is shown of it, and how").formed(is_chart).samples(&[("Chart[Tabular[{\"a\" -> {1, 2}}], {\"y\" -> \"a\"}, {\"points\"}, {}]", "Chart[Tabular[{\"a\" -> {1, 2}}], {\"y\" -> \"a\"}, {\"points\"}, {}]")]),
    Entry::value("TestResult", "what a statistical test says, with the call that made it").formed(is_result).samples(&[("TestResult[Hold[f[x]], {\"P\" -> 1/4}]", "TestResult[Hold[f[x]], {\"P\" -> 1/4}]")]),
    Entry::value("FittedModel", "a model that was fitted to data, with the call that made it").formed(is_result).samples(&[("FittedModel[Hold[f[x]], {\"Estimate\" -> {1, 2}}]", "FittedModel[Hold[f[x]], {\"Estimate\" -> {1, 2}}]")]),
    Entry::value("Diagram", "parts and what joins them").formed(|e| matches!(e.args(), [b, w] if b.is_list() && w.is_list())).samples(&[("Diagram[{{\"a\", \"source\"}, {\"b\", \"sink\"}}, {{\"a\", \"b\"}}]", "Diagram[{{\"a\", \"source\"}, {\"b\", \"sink\"}}, {{\"a\", \"b\"}}]")]),
]);

fn rules(e: &Expr) -> bool {
    e.is_list() && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str().is_some()))
}
/// What a list of rules says about this name.
pub fn said<'e>(rules: &'e Expr, name: &str) -> Option<&'e Expr> {
    rules.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(name)).map(|r| &r[1])
}

// ---------- arrays ----------
fn sizes(e: &Expr) -> Option<Vec<usize>> {
    if !e.is_list() || e.is_empty() { None } else { (0..e.len()).map(|k| e.at(k)?.as_i64().and_then(|n| usize::try_from(n).ok())).collect() }
}
fn is_array(e: &Expr) -> bool {
    let [v, t, s] = e.args() else { return false };
    let Some(p) = v.as_packed() else { return false };
    // As it is typed, a list may still have to be put into its memory
    let fits = matches!((p.data(), t.as_str()), (Data::F64(_) | Data::I64(_), Some("F64")) | (Data::F32(_) | Data::F64(_) | Data::I64(_), Some("F32")) | (Data::C64(_), Some("C64")) | (Data::I64(_), Some("I64")) | (Data::U8(_) | Data::I64(_), Some("U8")));
    fits && p.shape().len() == 1 && sizes(s).is_some_and(|s| s.iter().try_fold(1usize, |a, b| a.checked_mul(*b)) == Some(v.len()))
}
fn array_text(e: &Expr) -> String {
    let [_, t, s] = e.args() else { return e.to_string() };
    format!("an array of {} numbers ({})", sizes(s).unwrap_or_default().iter().map(usize::to_string).collect::<Vec<_>>().join(" by "), t.as_str().unwrap_or(""))
}
fn array(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(s) = a.get(2) {
        let e = Expr::call("NumericArray", a.to_vec());
        let ready = a[0].as_packed().is_some_and(|p| matches!((p.data(), a[1].as_str()), (Data::F64(_), Some("F64")) | (Data::F32(_), Some("F32")) | (Data::C64(_), Some("C64")) | (Data::I64(_), Some("I64")) | (Data::U8(_), Some("U8"))));
        if ready && is_array(&e) {
            return Ok(Out::Same);
        }
        if sizes(s).and_then(|s| s.iter().try_fold(1usize, |a, b| a.checked_mul(*b))) != Some(a[0].len()) {
            return cx.refuse(No::Input, "These sizes do not make the number of the numbers");
        }
        let Out::Done(flat) = array(cx, &a[..2])? else { return Ok(Out::Same) };
        let ints = (0..s.len()).filter_map(|k| s.at(k)?.as_i64()).collect();
        return Ok(Out::Done(Expr::call("NumericArray", vec![flat.args()[0].clone(), a[1].clone(), Expr::ints(ints)])));
    }
    let (mut shape, mut at) = (vec![], a[0].clone());
    while at.is_list() {
        shape.push(at.len());
        match at.at(0) { Some(x) => at = x, None => break }
    }
    let n = shape.iter().try_fold(1usize, |a, b| a.checked_mul(*b)).unwrap_or(usize::MAX);
    cx.spend(20 * n as u64)?;
    let _room = cx.room(16 * n as u64)?;
    let mut flat = vec![a[0].clone()];
    for (d, size) in shape.iter().enumerate() {
        let mut next = Vec::with_capacity(flat.len() * size);
        for x in flat {
            if !x.is_list() || x.len() != *size {
                return cx.refuse(No::Input, "An array needs equal rows");
            }
            next.extend((0..x.len()).filter_map(|k| x.at(k)));
        }
        if d + 1 < shape.len() || next.iter().all(|x| !x.is_list()) { flat = next } else { return cx.refuse(No::Input, "An array needs equal rows") }
    }
    let t = a[1].as_str().unwrap_or("");
    let float = |x: &Expr| x.as_real().or_else(|| x.as_rat().map(|r| r.to_f64())).or_else(|| x.is_sym("Infinity").then_some(f64::INFINITY));
    let Some(data) = (match t {
        "F64" => flat.iter().map(float).collect::<Option<_>>().map(Data::F64),
        "F32" => flat.iter().map(|x| float(x).map(|x| x as f32)).collect::<Option<_>>().map(Data::F32),
        "I64" => flat.iter().map(Expr::as_i64).collect::<Option<_>>().map(Data::I64),
        "U8" => flat.iter().map(|x| x.as_i64().and_then(|n| u8::try_from(n).ok())).collect::<Option<_>>().map(Data::U8),
        "C64" => flat.iter().map(|x| match x.args_of("Complex") { Some([r, i]) => Some([float(r)?, float(i)?]), _ => Some([float(x)?, 0.0]) }).collect::<Option<_>>().map(Data::C64),
        _ => return cx.refuse(No::Input, "The type of an array is one of F64, F32, I64, U8 and C64"),
    }) else {
        return cx.refuse(No::Input, say!("One of these numbers does not fit into an array of the type {t}", t));
    };
    Ok(Out::Done(Expr::call("NumericArray", vec![Expr::packed(vec![data.len()], data), a[1].clone(), Expr::ints(shape.iter().map(|n| *n as i64).collect())])))
}
fn lists(cx: &mut Cx, a: &[Expr]) -> R {
    let [v, _, s] = a[0].args() else { return Ok(Out::Same) };
    cx.spend(v.len() as u64)?;
    let (Some(p), Some(s)) = (v.as_packed(), sizes(s)) else { return Ok(Out::Same) };
    let wrong = match p.data() { Data::F64(v) => v.iter().any(|x| !x.is_finite()), Data::F32(v) => v.iter().any(|x| !x.is_finite()), Data::C64(v) => v.iter().flatten().any(|x| !x.is_finite()), _ => false };
    if wrong {
        return cx.refuse(No::Undefined, "This array holds infinite numbers or places without a number, and lists have only numbers");
    }
    Ok(Out::Done(Expr::packed(s, p.data().clone())))
}

// ---------- tables ----------
const KINDS: &[&str] = &["number", "text", "truth", "date", "thing"];
fn is_table(e: &Expr) -> bool {
    let [c, about] = e.args() else { return e.len() == 1 && rules(&e.args()[0]) };
    let Some(n) = said(about, "rows").and_then(Expr::as_i64) else { return false };
    let column = |c: &Expr| matches!(c.args(), [name, kind, u, v, gaps] if c.is_list() && name.as_str().is_some() && kind.as_str().is_some_and(|k| KINDS.contains(&k)) && u.as_str().is_some_and(|u| unit::unit(u).is_some())
        && v.is_list() && v.len() as i64 == n && gaps.is_list() && (0..gaps.len()).all(|k| gaps.at(k).and_then(|g| g.as_i64()).is_some_and(|g| (1..=n).contains(&g))));
    c.is_list() && rules(about) && c.args().iter().all(column)
}
fn table_text(e: &Expr) -> String {
    match e.args() {
        [c, about] => format!("a table of {} rows with {}", said(about, "rows").map_or(String::new(), |n| n.to_string()), c.args().iter().filter_map(|c| c.args().first()?.as_str()).collect::<Vec<_>>().join(", ")),
        _ => e.to_string(),
    }
}
fn table(cx: &mut Cx, a: &[Expr]) -> R {
    // One that is a table already stays as it is
    if is_table(&Expr::call("Tabular", a.to_vec())) {
        return Ok(Out::Same);
    }
    let (mut names, mut out, mut rows) = (vec![], vec![], None);
    for c in a[0].args() {
        let Some([name, v]) = c.args_of("Rule").filter(|c| c[0].as_str().is_some() && c[1].is_list()) else {
            return cx.refuse(No::Input, "A table is made of columns, each a name and its values");
        };
        if names.contains(name) {
            return cx.refuse(No::Input, say!("There are two columns with the name {name}", name));
        }
        if *rows.get_or_insert(v.len()) != v.len() {
            return cx.refuse(No::Input, "The columns of a table have to be equally long");
        }
        cx.spend(30 * v.len() as u64)?;
        names.push(name.clone());
        let all: Vec<Expr> = (0..v.len()).filter_map(|k| v.at(k)).collect();
        let gaps: Vec<i64> = all.iter().enumerate().filter(|(_, x)| x.head_name() == Some("Missing")).map(|(k, _)| k as i64 + 1).collect();
        let there: Vec<&Expr> = all.iter().filter(|x| x.head_name() != Some("Missing")).collect();
        let u = there.iter().find_map(|x| x.args_of("Quantity")).and_then(|q| q[1].as_str()).unwrap_or("").to_string();
        let kind = match () {
            _ if there.iter().all(|x| x.as_str().is_some()) => "text",
            _ if there.iter().all(|x| x.is_sym("True") || x.is_sym("False")) => "truth",
            _ if there.iter().all(|x| x.head_name() == Some("DateObject")) => "date",
            _ if there.iter().all(|x| x.head_name() == Some("Entity")) => "thing",
            _ if there.iter().all(|x| unit::of(x).is_some() && x.args_of("Quantity").is_some() != u.is_empty()) => "number",
            _ => return cx.refuse(No::Input, say!("The column {name} mixes things of different kinds", name)),
        };
        let mut plain = vec![];
        for x in &all {
            plain.push(match x.args_of("Quantity") {
                Some(q) if q[1].as_str() == Some(&u) => q[0].clone(),
                Some(_) => cx.value(&Expr::call("Part", vec![Expr::call("ConvertTo", vec![x.clone(), Expr::str(&*u)]), Expr::from(1)]))?,
                None if x.head_name() == Some("Missing") => if kind == "text" { Expr::str("") } else if kind == "number" { Expr::from(0) } else { Expr::sym("False") },
                None => x.clone(),
            });
        }
        out.push(Expr::list(vec![name.clone(), Expr::str(kind), Expr::str(u), Expr::list(plain), Expr::ints(gaps)]));
    }
    if !rules(&a[1]) {
        return cx.refuse(No::Input, "What is said about a table is a list of names with values");
    }
    let about = [Expr::call("Rule", vec![Expr::str("rows"), Expr::from(rows.unwrap_or(0) as i64)])].into_iter().chain(a[1].args().iter().filter(|r| r.args()[0].as_str() != Some("rows")).cloned()).collect();
    Ok(Out::Done(Expr::call("Tabular", vec![Expr::list(out), Expr::list(about)])))
}
fn column(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(c) = a[0].args().first().and_then(|c| c.args().iter().find(|c| c.args().first() == Some(&a[1]))) else {
        return cx.refuse(No::Input, say!("The table has no column {name}", name = a[1]));
    };
    let [_, _, u, v, gaps] = c.args() else { return Ok(Out::Same) };
    cx.spend(10 * v.len() as u64)?;
    let mut all: Vec<Expr> = (0..v.len()).filter_map(|k| Some(unit::quantity(v.at(k)?, u.as_str()?))).collect();
    for g in (0..gaps.len()).filter_map(|k| gaps.at(k)?.as_i64()) {
        if let Some(x) = all.get_mut(g as usize - 1) {
            *x = Expr::call("Missing", vec![]);
        }
    }
    Ok(Out::Done(Expr::list(all)))
}

// ---------- series, models, results ----------
fn is_series(e: &Expr) -> bool {
    let [t, v, about] = e.args() else { return false };
    let every = matches!(t.args(), [w, _, step] if w.as_str() == Some("every") && !step.as_rat().is_some_and(|s| s.is_zero() || s.is_neg()));
    t.is_list() && v.is_list() && (every || t.len() == v.len()) && rules(about) && said(about, "unit").is_none_or(|u| u.as_str().is_some_and(|u| unit::unit(u).is_some()))
}
/// Names that a relation of a model may have one day, and not yet.
pub const RESERVED: &[&str] = &["Derivative", "WhenEvent", "Sampled", "Distributed", "Connect"];
fn is_model(e: &Expr) -> bool {
    let [letters, relations, wanted] = e.args() else { return false };
    let letter = |l: &Expr| matches!(l.args(), [n, range, about] if l.is_list() && n.as_str().is_some() && range.is_list() && range.len() == 2 && rules(about) && said(about, "unit").is_none_or(|u| u.as_str().is_some_and(|u| unit::unit(u).is_some())));
    let relation = |r: &Expr| matches!(r.head_name(), Some("Equal" | "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Unequal")) || r.head_name().is_some_and(|h| RESERVED.contains(&h));
    letters.is_list() && letters.args().iter().all(letter) && relations.is_list() && relations.args().iter().all(relation) && rules(wanted)
}
fn is_linear(e: &Expr) -> bool {
    matches!(e.args(), [s, about] if s.is_list() && matches!((s.args().first().and_then(Expr::as_str), s.len()), (Some("transfer"), 3) | (Some("states"), 5)) && rules(about))
}
fn is_chart(e: &Expr) -> bool {
    matches!(e.args(), [t, c, l, o] if t.head_name() == Some("Tabular") && rules(c) && l.is_list() && rules(o))
}
fn is_result(e: &Expr) -> bool {
    matches!(e.args(), [_, r] if rules(r))
}
fn solve(cx: &mut Cx, a: &[Expr]) -> R {
    use crate::Solved::*;
    match cx.solve(&a[0], 50_000_000)? {
        All(v) => Ok(Out::Done(Expr::list(v))),
        Some(v) => {
            cx.incomplete();
            Ok(Out::Done(Expr::list(v)))
        }
        Free(_, letters) => cx.refuse(No::Unsupported, say!("There are too few relations to settle {letters}", letters = Expr::list(letters))),
        // Two relations that exclude each other have no solution, which is an answer
        Contradiction(_) => Ok(Out::Done(Expr::list(vec![]))),
    }
}
