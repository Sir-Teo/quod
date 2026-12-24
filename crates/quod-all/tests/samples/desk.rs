//! One tiny entry for each thing that areas of tables, charts, layouts, files and moving pictures share. Copy from here; the
//! paragraphs that go with it are in docs/AREAS.md.
use quod_area::layout::{Boxes, Look};
use quod_area::tables::{Column, Table};
use quod_area::{draw::Picture, say, Area, Basis, Cx, Entry, No, Out, R};
use quod_expr::Expr;

pub const AREA: Area = Area::new("desk", "On the desk", &[
    // A table in, a table out: columns are found by name, and no gap is taken for a number
    Entry::run("RunningSum[t: Tabular, name: Text] -> Tabular", "the table with one more column, the sum of all rows so far", Basis::Machine, running)
        .examples(&[
            ("TableColumn[RunningSum[Tabular[{\"day\" -> {1, 2, 3}, \"rain\" -> {Quantity[2., \"mm\"], Missing[], Quantity[5., \"mm\"]}}], \"rain\"], \"sum of rain\"]", "{Quantity[2., \"mm\"], Missing[], Quantity[7., \"mm\"]}"),
            ("RunningSum[Tabular[{\"rain\" -> {1, 2}}], \"rain\"]", "Tabular[{{\"rain\", \"number\", \"\", {1, 2}, {}}, {\"sum of rain\", \"number\", \"\", {1., 3.}, {}}}, {\"rows\" -> 2}]"),
            ("RunningSum[Tabular[{\"day\" -> {\"Mon\"}}], \"day\"]", "refused no numbers"), ("RunningSum[Tabular[{\"day\" -> {1}}], \"rain\"]", "refused It has day"),
        ]),
    // A chart is a value that names columns. Whoever makes one draws nothing
    Entry::run("ScatterChart[t: Tabular, x: Text, y: Text] -> Chart", "a chart with a point for every row", Basis::Machine, scatter)
        .examples(&[("ScatterChart[Tabular[{\"a\" -> {1, 2}, \"b\" -> {3, 4}}], \"a\", \"b\"]", "Chart[Tabular[{\"a\" -> {1, 2}, \"b\" -> {3, 4}}], {\"x\" -> \"a\", \"y\" -> \"b\"}, {\"points\"}, {}]"), ("ScatterChart[Tabular[{\"a\" -> {1}}], \"a\", \"c\"]", "refused no column c")]),
    // A layout says of what boxes it is made. Arithmetic with it is refused without a word here, and its text is escaped
    Entry::layout("Boxed", "a value in a frame, with bold words above it", boxed).samples(&[("Boxed[\"sum\", 5]", "Boxed[\"sum\", 5]")]),
    // Files: `.acts()`, and the host decides. In the examples of every area there are two files, example.txt and example.csv
    Entry::run("LineCount[path: Text] -> Integer", "the number of lines in a file", Basis::Sourced, lines).acts()
        .examples(&[("LineCount[\"example.txt\"]", "2"), ("LineCount[\"none.txt\"]", "refused There is no file none.txt"), ("LineCount[\"../secret\"]", "refused not among the files")]),
    Entry::run("SaveLine[path: Text, line: Text] -> Text", "writes a file with this one line and gives its name", Basis::Exact, save).acts().cite("the text goes into the file as it is")
        .examples(&[("SaveLine[\"new.txt\", \"hello\"]", "\"new.txt\""), ("SaveLine[\"/new.txt\", \"hello\"]", "refused wants to write")]),
    // A picture that is moved: fewer points while the finger is down, and otherwise the same picture
    Entry::run("SpiralPlot[turns: Number] -> Drawing", "a spiral with so many turns; the slider changes them", Basis::Machine, spiral)
        .examples(&[("Length[Part[SpiralPlot[3], 1, 1, 2]]", "801"), ("Table[Part[SpiralPlot[2], 1, 1, 2, k], {k, {1, 102, 801}}]", "{{0., 0.}, {-0.001983, 0.126234}, {1., 0.}}"), ("Part[SpiralPlot[2], 2]", "{\"range\" -> {{-1.1, 1.1}, {-1.1, 1.1}}, \"say\" -> Say[\"A spiral with {n} turns\", {\"n\" -> 2}]}"), ("Part[SpiralPlot[2], 3]", "{{{2., 0.}, {\"slider\", \"turns\", {0., 20.}}, Function[v, {\"#\" -> v}]}}"), ("SpiralPlot[100]", "refused between 0 and 20")]),
]);

fn running(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let c = t.need(cx, a[1].as_str().unwrap_or(""))?;
    let Some(v) = c.numbers() else { return cx.refuse(No::Input, say!("The column {name} has no numbers", name = c.name)) };
    cx.spend(v.len() as u64)?;
    let mut sum = 0.0;
    // A gap is no number here, and stays one in the new column
    let all = v.iter().map(|x| if x.is_nan() { *x } else { sum += x; sum }).collect();
    let new = Column::floats(&format!("sum of {}", c.name), &c.unit, all);
    t.columns.push(new);
    Ok(Out::Done(t.expr(cx)?))
}
fn scatter(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let mut roles = vec![];
    for (role, name) in ["x", "y"].iter().zip(&a[1..]) {
        t.need(cx, name.as_str().unwrap_or(""))?;
        roles.push(Expr::call("Rule", vec![Expr::str(*role), name.clone()]));
    }
    Ok(Out::Done(Expr::call("Chart", vec![a[0].clone(), Expr::list(roles), Expr::list(vec![Expr::str("points")]), Expr::list(vec![])])))
}
fn boxed(e: &Expr) -> Option<Boxes> {
    let [title, v] = e.args() else { return None };
    let title = Boxes::Look(Look { bold: true, ..Look::default() }, Box::new(Boxes::Text(title.as_str()?.into())));
    Some(Boxes::Frame(Some(Box::new(title)), Box::new(Boxes::Of(v.clone()))))
}
fn lines(cx: &mut Cx, a: &[Expr]) -> R {
    let bytes = cx.read(a[0].as_str().unwrap_or(""))?;
    cx.spend(bytes.len() as u64)?;
    Ok(Out::Done(Expr::from(bytes.iter().filter(|b| **b == b'\n').count() as i64)))
}
fn save(cx: &mut Cx, a: &[Expr]) -> R {
    cx.write(a[0].as_str().unwrap_or(""), format!("{}\n", a[1].as_str().unwrap_or("")).as_bytes())?;
    Ok(Out::Done(a[0].clone()))
}
fn spiral(cx: &mut Cx, a: &[Expr]) -> R {
    let turns = match quod_area::draw::num(&a[0]) { Some(t) if (0.0..=20.0).contains(&t) => t, _ => return cx.refuse(No::Input, "The number of turns has to be between 0 and 20") };
    // 800 steps, and in a draft a hundred
    let n = cx.fine(800);
    cx.spend(100 * n as u64)?;
    let at = |k: usize| { let s = k as f64 / n as f64; let (y, x) = (std::f64::consts::TAU * turns * s).sin_cos(); [(s * x * 1e6).round() / 1e6, (s * y * 1e6).round() / 1e6] };
    let p = Picture::new([-1.1, 1.1], [-1.1, 1.1]).line((0..=n).map(at), "series1", 2.0).say(say!("A spiral with {n} turns", n = a[0]));
    Ok(Out::Done(p.slider("turns", turns, [0.0, 20.0], &[("#", Expr::sym("v"))]).done()))
}
