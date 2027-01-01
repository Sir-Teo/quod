//! Forms that many areas share: arrays of machine numbers, tables, series in time, models, and what tests and fits give
//! back. Only the forms and what is needed to make them stand here. The functions belong to the areas, which come one after
//! the other; an area that needs another form asks for it here, so that nobody invents a second one.
//!
//! | form | |
//! |---|---|
//! | `NumericArray[numbers, type, sizes]` | one packed list, rows first; `type` is the name of the memory: `"F64"`, `"F32"`, `"C64"`, `"I64"`, `"U8"` |
//! | `Image[NumericArray[numbers, "U8", {rows, columns}]]` | a picture made of points, rows from above; `{rows, columns, 3}` with colours; see pixels.rs |
//! | `Tabular[{{name, kind, unit, values, gaps}, ...}, {"rows" -> n, ...}]` | columns; a gap is a number of a row in `gaps`, and what stands at its place in `values` means nothing |
//! | `TimeSeries[times, values, {"unit" -> u, "clock" -> u, "zone" -> z}]` | `times` is a list, or `{"every", start, step}`; made, read and drawn in series.rs |
//! | `Model[letters, relations, wanted]` | a letter is `{name, {lo, hi}, {"unit" -> u, "given" -> v, "start" -> v}}` |
//! | `Chart[table, {"x" -> column, ...}, layers, options]` | drawn by quod-graphics, chart.rs, which knows the row of every mark |
//! | `Grid[rows]` and whatever else arranges values | a kind made with `Entry::layout`; see layout.rs |
//! | `LinearSystem[{"transfer", over, under}, about]` | the highest power first; `{"sections", {{b0, b1, b2, a0, a1, a2}, ...}}` are parts of the second order that follow each other, in powers of 1/z; `about` has the `"variable"`, `"s"` or `"z"`, for z the `"rate"` in values per second, and perhaps a sentence, `"Says"` |
//! | `TestResult[call, rules]`, `FittedModel[call, rules]`, `Findings[call, rules]` | the call that made it, and `"Estimate"`, `"Interval"`, `"P"` and so on; `"Says"` is the sentence, see [`result_rows`]. `Findings` is for whatever else is some figures and a sentence |
//! | a `FittedModel` has beside these | `"Form"`, the curve with its letters, `"Variable"`, `"Estimate" -> {"a" -> 2, ...}`, `"Covariance"` of the letters in this order, `"Freedom"`, and `"Formula"`, the curve with its figures. The first argument of its call are the points, `{{x, y}, ...}` |
//! | `Diagram[blocks, wires]` | parts and what joins them; it can become a `Model` |
//!
//! Inside the relations of a model these names are reserved and refused until somebody builds them: `Derivative`,
//! `WhenEvent`, `Sampled`, `Distributed`, `Connect`.
use crate::{layout, pixels, say, series, tables, unit, Area, Basis, Basis::Exact, Basis::Unchecked, Cx, Entry, No, Out, R};
use quod_expr::{Data, Expr};

pub const FORMS: Area = Area::new("forms", "Tables, arrays, series and models", &[
    Entry::value("NumericArray", "an array of machine numbers, also of Infinity and of no number, that computes as other programs do").formed(is_array).short(array_text)
        .samples(&[("NumericArray[{1., 2., 4.}, \"F64\", {3}]", "NumericArray[{1., 2., 4.}, \"F64\", {3}]"), ("NumericArray[{1, 2, 3, 255}, \"U8\", {2, 2}]", "NumericArray[{1, 2, 3, 255}, \"U8\", {2, 2}]")]),
    Entry::run("NumericArray[numbers: List, type: Text = \"F64\"] -> NumericArray", "the numbers of a list, or of a list of equal rows, in this kind of memory", Unchecked, array)
        .examples(&[("NumericArray[{{1, 1/3}, {2, 5}}]", "NumericArray[{1., 0.3333333333333333, 2., 5.}, \"F64\", {2, 2}]"), ("NumericArray[{1, 2}, \"Integer64\"]", "NumericArray[{1, 2}, \"I64\", {2}]"), ("NumericArray[{1, 300}, \"U8\"]", "refused does not fit"), ("NumericArray[{{1}, {2, 3}}]", "refused equal rows")]),
    Entry::run("NumericArray[numbers: List, type: Text, sizes: List] -> NumericArray", "the numbers one after the other, rows first, and how many there are in each direction", Unchecked, array)
        .examples(&[("NumericArray[{1, 2, 3, 4}, \"I64\", {2, 2}]", "NumericArray[{{1, 2}, {3, 4}}, \"I64\"]"), ("NumericArray[{1, 2, 3}, \"I64\", {2, 2}]", "refused do not make")]),
    Entry::run("Normal[a: NumericArray] -> List", "the lists of numbers that an array holds", Exact, lists).laws(&["Normal[NumericArray[Normal[a]]] == Normal[a]"])
        .examples(&[("Normal[NumericArray[{1., 2., 3., 4.}, \"F64\", {2, 2}]]", "{{1., 2.}, {3., 4.}}")]),
    Entry::run("Length[a: NumericArray] -> Integer", "the number of numbers, or of rows", Exact, long).laws(&["Length[a] === Length[Normal[a]]"]).examples(&[("Length[NumericArray[{{1, 2, 3}, {4, 5, 6}}]]", "2")]),
    Entry::run("Total[a: NumericArray] -> Number", "the sum of all numbers in an array", Exact, total).laws(&["Total[a] == Total[Flatten[Normal[a]]]"])
        .examples(&[("Total[NumericArray[{{1, 2}, {3, 4}}, \"I64\"]]", "10"), ("Total[NumericArray[{10^16, 1., -10^16}]]", "1."), ("Total[NumericArray[{1, Infinity}]]", "refused infinite numbers"), ("Total[NumericArray[{9*10^18, 9*10^18}, \"I64\"]]", "18000000000000000000")]),
    Entry::value("Image", "a picture made of points").formed(pixels::is).short(pixels::short)
        .samples(&[("the example picture", "Image[NumericArray[{0, 128, 255, 60}, \"U8\", {2, 2}]]"), ("the example picture", "Image[NumericArray[{255, 0, 0, 0, 0, 255, 90, 90, 90, 255, 255, 255}, \"U8\", {2, 2, 3}]]")]),
    Entry::run("Image[data: Any, type: Any = Automatic] -> Image", "a picture from rows of numbers, 0 for black and 1 or 255 for white, or of points with red, green and blue; \"Byte\" says that they go to 255, \"Real\" that they go to 1", Exact, pixels::make).cite("quod-area, pixels.rs")
        .examples(&[("Image[{{0, 1}, {1, 0}}]", "Image[NumericArray[{0, 255, 255, 0}, \"U8\", {2, 2}]]"), ("Image[{{{255, 0, 0}, {0, 0, 255}}}]", "Image[NumericArray[{255, 0, 0, 0, 0, 255}, \"U8\", {1, 2, 3}]]"), ("Image[{{1/4, 1}}]", "Image[NumericArray[{0.25, 1.}, \"F64\", {1, 2}]]"), ("Image[{{1, 0}}, \"Byte\"]", "Image[NumericArray[{1, 0}, \"U8\", {1, 2}]]"), ("Image[{{1, 300}}]", "refused A picture is made of")]),
    Entry::value("Tabular", "a table with named columns").formed(tables::formed).short(tables::said)
        .samples(&[("Tabular[{\"price\" -> {3, 4}, \"name\" -> {\"tea\", \"milk\"}}]", "Tabular[{\"price\" -> {3, 4}, \"name\" -> {\"tea\", \"milk\"}}]"), ("Tabular[{\"mass\" -> {Quantity[3, \"kg\"], Missing[], Quantity[5, \"kg\"]}}]", "Tabular[{\"mass\" -> {Quantity[3, \"kg\"], Missing[], Quantity[5, \"kg\"]}}]")]),
    Entry::run("Tabular[columns: List, about: List = {}] -> Tabular", "a table of columns such as \"price\" -> {3, 4}, or of rows and the names of their columns; Missing[] is a gap", Exact, tables::make).cite("Codd, A Relational Model of Data for Large Shared Data Banks (1970)")
        .examples(&[("Tabular[{\"mass\" -> {Quantity[3, \"kg\"], Missing[]}}]", "Tabular[{{\"mass\", \"number\", \"kg\", {3, 0}, {2}}}, {\"rows\" -> 2}]"), ("Tabular[{\"a\" -> {1, 2}, \"b\" -> {1}}]", "refused equally long"), ("Tabular[{\"a\" -> {1}, \"a\" -> {2}}]", "refused two columns"),
            ("Tabular[{{1, \"x\"}, {Missing[], \"y\"}}, {\"a\", \"b\"}]", "Tabular[{{\"a\", \"number\", \"\", {1, 0}, {2}}, {\"b\", \"text\", \"\", {\"x\", \"y\"}, {}}}, {\"rows\" -> 2}]"), ("Tabular[{{1, 2}, {3}}, {\"a\", \"b\"}]", "refused Row 2")]),
    Entry::run("Normal[t: Tabular] -> List", "the rows of a table, each a list, with units and gaps", Exact, tables::plain).laws(&["Length[Normal[t]] === Length[t]"])
        .examples(&[("Normal[Tabular[{\"a\" -> {1, 2}, \"m\" -> {Quantity[3, \"kg\"], Missing[]}}]]", "{{1, Quantity[3, \"kg\"]}, {2, Missing[]}}")]),
    Entry::run("Length[t: Tabular] -> Integer", "the number of rows", Exact, tables::long).laws(&["Length[t] >= 0"]).examples(&[("Length[Tabular[{\"a\" -> {1, 2, 5}}]]", "3")]),
    Entry::run("TableColumn[t: Tabular, name: Text] -> List", "a column of a table, with its unit and its gaps", Exact, tables::column).cite("Codd, A Relational Model of Data for Large Shared Data Banks (1970)")
        .examples(&[("TableColumn[Tabular[{\"mass\" -> {Quantity[3, \"kg\"], Missing[]}}], \"mass\"]", "{Quantity[3, \"kg\"], Missing[]}"), ("TableColumn[Tabular[{\"mass\" -> {1}}], \"size\"]", "refused no column")]),
    Entry::value("TimeSeries", "values in the course of time").formed(series::formed).short(series::text).cards(&[("In the course of time", "SeriesPicture[#]")]).samples(&[("TimeSeries[{\"every\", 0, 1}, {3, 4, 5}, {}]", "TimeSeries[{\"every\", 0, 1}, {3, 4, 5}, {}]"), ("TimeSeries[{0, 1, 5}, {3, 4, 5}, {\"unit\" -> \"m\"}]", "TimeSeries[{0, 1, 5}, {3, 4, 5}, {\"unit\" -> \"m\"}]")]),
    Entry::run("TimeSeries[data: List, every: List = {}] -> TimeSeries", "a series from {time, value} for each value, or from the values alone with the start and the step, {0, 1} if nothing is said", Exact, series::make).cite("quod-area, series.rs")
        .examples(&[("Normal[TimeSeries[{{2, 5}, {1, 3}}]]", "{{1, 3}, {2, 5}}"), ("Normal[TimeSeries[{3, 5, 4}, {DateObject[{2024, 1, 31}], \"Month\"}]]", "{{DateObject[{2024, 1, 31}], 3}, {DateObject[{2024, 2, 29}], 5}, {DateObject[{2024, 3, 31}], 4}}"), ("TimeSeries[{Quantity[3, \"degC\"], Missing[]}, {0, Quantity[2, \"h\"]}]", "TimeSeries[{\"every\", 0, 2}, {3, Missing[]}, {\"clock\" -> \"h\", \"unit\" -> \"degC\"}]"),
            ("TimeSeries[{{1, 2}, {1, 3}}]", "refused the same time"), ("TimeSeries[{}]", "refused needs values"), ("TimeSeries[{1, 2}, {0, -1}]", "refused above 0"), ("TimeSeries[{{1, 2}, {3, 4}}, {0, 1}]", "refused too much")]),
    Entry::run("TimeSeries[times: List, values: List, about: List] -> TimeSeries", "the form in which a series is kept: times or {\"every\", start, step}, values, and rules for the units", Exact, series::kept).cite("quod-area, series.rs")
        .examples(&[("TimeSeries[{\"every\", 0, 1}, {3, 4, 5}, {}]", "TimeSeries[{\"every\", 0, 1}, {3, 4, 5}, {}]"), ("TimeSeries[{2, 1}, {3, 4}, {}]", "refused later than the one before"), ("TimeSeries[{1, 2}, {3}, {}]", "refused equally many")]),
    Entry::run("Normal[s: TimeSeries] -> List", "the values of a series, each with its time", Exact, series::pairs).laws(&["Length[Normal[s]] === Length[s]"]).examples(&[("Normal[TimeSeries[{3, 5, 4}, {10, 1/2}]]", "{{10, 3}, {21/2, 5}, {11, 4}}")]),
    Entry::run("SeriesTimes[s: TimeSeries] -> List", "when the values of a series are", Exact, series::times).laws(&["Length[SeriesTimes[s]] === Length[s]"]).examples(&[("SeriesTimes[TimeSeries[{3, 5, 4}, {0, Quantity[2, \"s\"]}]]", "{Quantity[0, \"s\"], Quantity[2, \"s\"], Quantity[4, \"s\"]}")]),
    Entry::run("SeriesValues[s: TimeSeries] -> List", "the values of a series without their times", Exact, series::values).laws(&["Length[SeriesValues[s]] === Length[s]"]).examples(&[("SeriesValues[TimeSeries[{{0, Quantity[3, \"m\"]}, {1, Missing[]}}]]", "{Quantity[3, \"m\"], Missing[]}")]),
    Entry::run("Length[s: TimeSeries] -> Integer", "how many values a series has, gaps included", Exact, series::long).laws(&["Length[s] >= 0"]).examples(&[("Length[TimeSeries[{3, 5, 4}]]", "3")]),
    Entry::run("SeriesAt[s: TimeSeries, time: Any] -> Any", "the value of a series at a time; between two values it lies on the straight line between them", Exact, series::at).cite("quod-area, series.rs")
        .examples(&[("TimeSeries[{{0, 2}, {2, 6}, {4, 5}}][1]", "4"), ("SeriesAt[TimeSeries[{{0, 2}, {2, 6}}], 2]", "6"), ("SeriesAt[TimeSeries[{{0, 2}, {2, 6}}], 3]", "refused begins and ends"), ("SeriesAt[TimeSeries[{{0, 2}, {2, Missing[]}}], 1]", "refused gap")]),
    Entry::run("SeriesPicture[s: TimeSeries] -> Picture", "a series as a line, with dates below if it has some", Unchecked, series::picture).examples(&[("SeriesPicture[TimeSeries[{3, 5, 4}]]", "ListLinePlot[{{0., 3.}, {1., 5.}, {2., 4.}}]")]),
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
    Entry::value("LinearSystem", "a system that is linear in what goes in, by its transfer function, its parts or its states").formed(is_linear).short(system_text).samples(&[("LinearSystem[{\"transfer\", {{1}}, {{1, 1}}}, {\"variable\" -> \"s\"}]", "LinearSystem[{\"transfer\", {{1}}, {{1, 1}}}, {\"variable\" -> \"s\"}]")]),
    Entry::value("Chart", "a table with what is shown of it, and how").formed(is_chart).short(|e| format!("a chart of {}", tables::said(&e.args()[0])))
        .samples(&[("Chart[Tabular[{\"a\" -> {1, 2}}], {\"y\" -> \"a\"}, {\"points\"}, {}]", "Chart[Tabular[{\"a\" -> {1, 2}}], {\"y\" -> \"a\"}, {\"points\"}, {}]")]),
    Entry::kind("Layout", "something that arranges other values", |_| false),
    Entry::kind("Picture", "a picture that is drawn from a call", |_| false),
    Entry::layout("Grid", "values in rows and columns", |e| grid(e).ok()).why(|e| grid(e).err())
        .samples(&[("Grid[{{1, x}, {\"a\", 2}}]", "Grid[{{1, x}, {\"a\", 2}}]"), ("Grid[{{1, 2}, {3, 4}}, Frame -> All, Alignment -> Center]", "Grid[{{1, 2}, {3, 4}}, Frame -> All, Alignment -> Center]")]),
    Entry::value("TestResult", "what a statistical test says, with the call that made it").formed(is_result).short(result_text).samples(&[("TestResult[Hold[f[x]], {\"P\" -> 1/4}]", "TestResult[Hold[f[x]], {\"P\" -> 1/4}]")]),
    Entry::value("FittedModel", "a model that was fitted to data, with the call that made it").formed(is_result).short(result_text).samples(&[("FittedModel[Hold[f[x]], {\"Estimate\" -> {1, 2}}]", "FittedModel[Hold[f[x]], {\"Estimate\" -> {1, 2}}]")]),
    Entry::value("Findings", "some figures with a sentence about them, and the call that found them").formed(is_result).short(result_text).samples(&[("Findings[Hold[f[x]], {\"Says\" -> \"It is so\", \"width\" -> 3}]", "Findings[Hold[f[x]], {\"Says\" -> \"It is so\", \"width\" -> 3}]")]),
    Entry::value("Diagram", "parts and what joins them").formed(|e| matches!(e.args(), [b, w] if b.is_list() && w.is_list())).samples(&[("Diagram[{{\"a\", \"source\"}, {\"b\", \"sink\"}}, {{\"a\", \"b\"}}]", "Diagram[{{\"a\", \"source\"}, {\"b\", \"sink\"}}, {{\"a\", \"b\"}}]")]),
]);

pub(crate) fn rules(e: &Expr) -> bool {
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
/// The names that the types of numbers have in the Wolfram Language and in NumPy.
fn memory(t: &str) -> Option<&'static str> {
    Some(match t {
        "Real64" | "Real" | "float64" => "F64",
        "Real32" | "float32" => "F32",
        "Integer64" | "Integer" | "int64" => "I64",
        "UnsignedInteger8" | "Byte" | "uint8" => "U8",
        "ComplexReal64" | "Complex" | "complex128" => "C64",
        _ => return None,
    })
}
fn array(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(t) = a[1].as_str().and_then(memory) {
        let mut b = a.to_vec();
        b[1] = Expr::str(t);
        return array(cx, &b);
    }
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
    if let Some((p, d)) = a[0].as_packed().and_then(|p| Some((p, cast(p.data(), a[1].as_str()?)?))) {
        cx.spend(p.data().len() as u64)?;
        return Ok(Out::Done(Expr::call("NumericArray", vec![Expr::packed(vec![d.len()], d), a[1].clone(), Expr::ints(p.shape().iter().map(|n| *n as i64).collect())])));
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
/// Numbers that lie in one block already, in the memory that is wanted. The others are looked at one by one.
fn cast(d: &Data, t: &str) -> Option<Data> {
    Some(match (d, t) {
        (Data::F64(_), "F64") | (Data::F32(_), "F32") | (Data::I64(_), "I64") | (Data::U8(_), "U8") | (Data::C64(_), "C64") => d.clone(),
        (Data::I64(v), "F64") => Data::F64(v.iter().map(|x| *x as f64).collect()),
        (Data::U8(v), "F64") => Data::F64(v.iter().map(|x| *x as f64).collect()),
        (Data::F32(v), "F64") => Data::F64(v.iter().map(|x| *x as f64).collect()),
        (Data::F64(v), "F32") => Data::F32(v.iter().map(|x| *x as f32).collect()),
        (Data::I64(v), "U8") => Data::U8(v.iter().map(|x| u8::try_from(*x).ok()).collect::<Option<_>>()?),
        (Data::F64(v), "C64") => Data::C64(v.iter().map(|x| [*x, 0.0]).collect()),
        _ => return None,
    })
}
fn long(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1)?;
    Ok(a[0].args().get(2).and_then(sizes).map_or(Out::Same, |s| Out::Done(Expr::from(s[0] as i64))))
}
/// Whole numbers add up exactly. Those of the machine carry along what each step loses, as Neumaier does it.
fn total(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(p) = a[0].args()[0].as_packed() else { return Ok(Out::Same) };
    cx.spend(4 * p.data().len() as u64)?;
    let sum = |v: &mut dyn Iterator<Item = f64>| {
        let (mut s, mut lost) = (0f64, 0f64);
        for x in v {
            let t = s + x;
            lost += if s.abs() >= x.abs() { (s - t) + x } else { (x - t) + s };
            s = t;
        }
        if s.is_finite() { s + lost } else { s }
    };
    let (re, im) = match p.data() {
        Data::I64(v) => {
            let (s, half) = (v.iter().map(|x| *x as i128).sum::<i128>(), 1i64 << 60);
            let int = |n: i128| quod_num::Int::from(n as i64);
            return Ok(Out::Done(Expr::int(&(&int(s.div_euclid(half as i128)) * &int(half as i128)) + &int(s.rem_euclid(half as i128)))));
        }
        Data::U8(v) => return Ok(Out::Done(Expr::from(v.iter().map(|x| *x as i64).sum::<i64>()))),
        Data::F64(v) => (sum(&mut v.iter().copied()), 0.0),
        Data::F32(v) => (sum(&mut v.iter().map(|x| *x as f64)), 0.0),
        Data::C64(v) => (sum(&mut v.iter().map(|x| x[0])), sum(&mut v.iter().map(|x| x[1]))),
        _ => return Ok(Out::Same),
    };
    if !(re.is_finite() && im.is_finite()) {
        return cx.refuse(No::Undefined, "This array holds infinite numbers or places without a number, or its sum is too large");
    }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(if matches!(p.data(), Data::C64(_)) { Expr::call("Complex", vec![Expr::real(re), Expr::real(im)]) } else { Expr::real(re) }))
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

// ---------- series, models, results ----------
/// Names that a relation of a model may have one day, and not yet.
pub const RESERVED: &[&str] = &["Derivative", "WhenEvent", "Sampled", "Distributed", "Connect"];
fn is_model(e: &Expr) -> bool {
    let [letters, relations, wanted] = e.args() else { return false };
    let letter = |l: &Expr| matches!(l.args(), [n, range, about] if l.is_list() && n.as_str().is_some() && range.is_list() && range.len() == 2 && rules(about) && said(about, "unit").is_none_or(|u| u.as_str().is_some_and(|u| unit::unit(u).is_some())));
    let relation = |r: &Expr| matches!(r.head_name(), Some("Equal" | "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Unequal")) || r.head_name().is_some_and(|h| RESERVED.contains(&h));
    letters.is_list() && letters.args().iter().all(letter) && relations.is_list() && relations.args().iter().all(relation) && rules(wanted)
}
fn is_linear(e: &Expr) -> bool {
    matches!(e.args(), [s, about] if s.is_list() && matches!((s.args().first().and_then(Expr::as_str), s.len()), (Some("transfer"), 3) | (Some("sections"), 2) | (Some("states"), 5)) && rules(about))
}
fn is_chart(e: &Expr) -> bool {
    matches!(e.args(), [t, c, l, o] if t.head_name() == Some("Tabular") && rules(c) && l.is_list() && rules(o))
}
fn is_result(e: &Expr) -> bool {
    matches!(e.args(), [_, r] if rules(r))
}
/// A system that says what it is, such as a filter, or its form.
fn system_text(e: &Expr) -> String {
    e.args().get(1).and_then(|r| said(r, "Says")).and_then(Expr::as_str).map_or_else(|| e.to_string(), String::from)
}
/// What a test says in one sentence. A result without one is named by its call.
fn result_text(e: &Expr) -> String {
    let [call, r] = e.args() else { return e.to_string() };
    said(r, "Says").and_then(Expr::as_str).map_or_else(|| call.args().first().unwrap_or(call).to_string(), String::from)
}
/// Four figures that count, and no power of ten where a person reads.
pub fn figure(x: f64) -> String {
    if x == 0.0 || !x.is_finite() { return if x == 0.0 { "0".into() } else { x.to_string() } }
    if x.abs() < 1e-6 || x.abs() >= 1e9 { return quod_expr::powers(&format!("{x:.3e}").replacen('e', "*^", 1)) }
    let t = format!("{:.*}", (3 - x.abs().log10().floor() as i32).clamp(0, 10) as usize, x);
    if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').into() } else { t }
}
/// A p-value: three figures, and only a bound where nobody could tell the difference.
pub fn chance(p: f64) -> String {
    if p < 1e-6 { "less than 0.000001".into() } else { let t = format!("{:.*}", (2 - p.log10().floor() as i32).clamp(2, 9) as usize, p); t.trim_end_matches('0').trim_end_matches('.').into() }
}
/// The rows of the table that a result is shown as. `"Names" -> {"Statistic" -> "t"}` says what a figure is called in this
/// test, or hides it with `""`, and `"Says"` stands above the table.
pub fn result_rows(e: &Expr) -> Option<Vec<Vec<String>>> {
    let [_, r] = ["TestResult", "FittedModel", "Findings"].iter().find_map(|h| e.args_of(h))? else { return None };
    let names = said(r, "Names").cloned().unwrap_or_else(|| Expr::list(vec![]));
    // 2, 1.5 ± 0.2887, 2 Hz
    fn one(x: &Expr) -> String {
        if let Some([v, e, ..]) = x.args_of("Around") { return format!("{} ± {}", one(v), one(e)) }
        if let Some([v, u]) = x.args_of("Quantity") { if let Some(u) = u.as_str() { return format!("{} {u}", one(v)) } }
        x.as_str().map(String::from).or_else(|| crate::draw::num(x).map(|v| if x.as_int().is_some() { x.to_string() } else { figure(v) })).unwrap_or_else(|| x.to_string())
    }
    Some(r.args().iter().filter_map(|r| r.args_of("Rule")).filter_map(|r| {
        let (k, v) = (r[0].as_str()?, &r[1]);
        if matches!(k, "Says" | "Names") { return None }
        let name = said(&names, k).and_then(Expr::as_str).unwrap_or(match k { "P" => "p", "DegreesOfFreedom" => "degrees of freedom", "N" => "how many values", k => k });
        if name.is_empty() { return None }
        let mut name = name.to_string();
        if let Some(c) = name.get(..1).map(str::to_uppercase).filter(|_| name.len() > 2) { name.replace_range(..1, &c) }
        Some(vec![name, match (k, crate::draw::num(v)) { ("P", Some(p)) => chance(p), _ if v.is_list() && v.len() == 2 && k.starts_with("Interval") => format!("{} to {}", one(&v.args()[0]), one(&v.args()[1])), _ if v.is_list() && v.is_empty() => "none".into(), _ if v.is_list() => v.args().iter().map(one).collect::<Vec<_>>().join(", "), _ => one(v) }])
    }).collect())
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
/// The simplest thing that arranges others, for authors to copy.
fn grid(e: &Expr) -> Result<layout::Boxes, String> {
    let (a, o) = layout::options(e);
    let how = "A grid is written in rows: Grid[{{1, 2}, {3, 4}}]";
    let [rows] = &a[..] else { return Err(how.into()) };
    let row = |r: Expr| (0..if r.is_list() { r.len() } else { return None }).map(|k| r.at(k).map(layout::Boxes::Of)).collect();
    let rows = (0..if rows.is_list() { rows.len() } else { return Err(how.into()) }).map(|k| rows.at(k).and_then(row)).collect::<Option<_>>().ok_or(how)?;
    layout::grid("Grid", rows, &o)
}
/// Fifteen places beside the size `most`: what lies behind them is only rounding, as in 16.000000000000004.
pub fn clean(v: &mut [f64], most: f64) {
    if most == 0.0 || !most.is_finite() { return }
    let places = 14 - most.abs().log10().floor() as i32;
    for x in v {
        let t = if (0..=300).contains(&places) { format!("{x:.*}", places as usize) } else { format!("{x:.14e}") };
        *x = t.parse::<f64>().unwrap_or(*x) + 0.0;
    }
}
