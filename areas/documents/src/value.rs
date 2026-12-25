//! A document as a value: `Notebook[{Cell["Falling", "Title"], Cell["9.81 3", "Input"]}, WindowTitle -> "Falling"]`, and
//! the same as the notebook has it. Whatever the one holds, the other does too.
use quod_area::document::{format, Cell, Kind, Mode, Notebook, Output};
use quod_expr::Expr;

/// The names of the styles, as Mathematica has them, with the kind of cell that each is.
pub const STYLES: &[(&str, Kind)] = &[
    ("Title", Kind::Heading(1)), ("Section", Kind::Heading(2)), ("Subsection", Kind::Heading(3)), ("Subsubsection", Kind::Heading(4)), ("Subsubsubsection", Kind::Heading(5)), ("Subsubsubsubsection", Kind::Heading(6)),
    ("Text", Kind::Text), ("Input", Kind::Code), ("Question", Kind::Ask), ("Slider", Kind::Slider),
];
/// Other names for them. The first name of a kind is the one that is written.
const ALSO: &[(&str, Kind)] = &[("Chapter", Kind::Heading(1)), ("Subtitle", Kind::Heading(2)), ("Code", Kind::Code), ("Program", Kind::Code), ("Item", Kind::Text), ("Caption", Kind::Text), ("NaturalLanguageInput", Kind::Ask)];

pub fn kind(style: &str) -> Option<Kind> {
    STYLES.iter().chain(ALSO).find(|s| s.0 == style).map(|s| s.1.clone())
}
pub fn style(k: &Kind) -> String {
    STYLES.iter().find(|s| s.1 == *k).map_or_else(|| k.name().into(), |s| s.0.into())
}
fn all() -> String {
    STYLES.iter().map(|s| s.0).chain(["Output"]).collect::<Vec<_>>().join(", ")
}
fn rule(e: &Expr) -> Option<(String, String)> {
    match e.args_of("Rule")? { [k, v] => Some((words(k), words(v))), _ => None }
}
fn words(e: &Expr) -> String {
    e.as_str().map_or_else(|| e.to_string(), String::from)
}
/// One cell or a group of them, put behind what is there already.
fn add(n: &mut Notebook, e: &Expr) -> Result<(), String> {
    let a = e.args();
    match e.head_name().unwrap_or("") {
        "Cell" | "TextCell" | "ExpressionCell" => {}
        "CellGroup" | "CellGroupData" => {
            let l = a.first().and_then(|l| l.args_of("List")).ok_or("A group is written as CellGroup[{Cell[...], Cell[...]}]")?;
            let from = n.cells.len();
            l.iter().try_for_each(|c| add(n, c))?;
            match a.get(1) {
                None => {}
                Some(o) if o.is_sym("Open") => {}
                Some(o) if o.is_sym("Closed") => match n.cells.get_mut(from) {
                    Some(c) if matches!(c.kind, Kind::Heading(_)) => c.set_attr("closed", Some("yes")),
                    _ => return Err("Only a group that begins with a heading can be closed".into()),
                },
                Some(o) => return Err(format!("A group is Open or Closed, and not {o}")),
            }
            return Ok(());
        }
        // A text alone is a paragraph
        _ => match e.as_str() { Some(t) => { n.push(Kind::Text, t); return Ok(()) } None => return Err(format!("{} is no cell. Write Cell[\"text\", \"Text\"]", e.text(60).0)) },
    }
    let at = a.iter().position(|x| x.args_of("Rule").is_some()).unwrap_or(a.len());
    let (content, name) = match &a[..at] {
        // A group in the clothes of a cell, as in files of Mathematica
        [g] if matches!(g.head_name(), Some("CellGroup" | "CellGroupData")) => return add(n, g),
        [x] => (x, if e.head_name() == Some("ExpressionCell") { "Input" } else { "Text" }),
        [x, s] => (x, s.as_str().ok_or_else(|| format!("The style of a cell is a text in quotes: one of {}", all()))?),
        _ => return Err("Write it as Cell[\"text\", \"Text\"], with the style behind the content".into()),
    };
    let content = words(content);
    if name == "Output" {
        let c = n.cells.last_mut().filter(|c| c.kind.runs()).ok_or("An output stands behind the input that it belongs to")?;
        c.outputs.push(format::output_from_text(&content).ok().filter(|o| !o.is_empty()).unwrap_or_else(|| Output::value(content)));
        return Ok(());
    }
    let k = kind(name).ok_or_else(|| format!("There is no style {name}. These are: {}", all()))?;
    let c = n.push(k, content);
    for (k, v) in a[at..].iter().filter_map(rule) { c.set_attr(&k, Some(&v)) }
    Ok(())
}
/// The notebook that a value stands for. A cell or a list of cells is one too.
pub fn read(e: &Expr) -> Result<Notebook, String> {
    let mut n = Notebook::default();
    let (cells, rules) = match (e.head_name().unwrap_or(""), e.args()) {
        ("Notebook", [l, rules @ ..]) if l.is_list() => (l.args().to_vec(), rules),
        ("List", l) => (l.to_vec(), &[][..]),
        ("Cell" | "TextCell" | "ExpressionCell" | "CellGroup", _) => (vec![e.clone()], &[][..]),
        _ => return Err("A document is written as Notebook[{Cell[\"A title\", \"Title\"], Cell[\"1 + 1\", \"Input\"]}]".into()),
    };
    for r in rules {
        let (k, v) = rule(r).ok_or_else(|| format!("Behind the cells stand options such as WindowTitle -> \"Falling\", and not {r}"))?;
        match k.as_str() {
            "WindowTitle" => n.title = v,
            "mode" => n.mode = Mode::from_name(&v).ok_or("The mode is \"reactive\" or \"sequential\"")?,
            _ => n.meta.push((quod_area::document::model::word(&k), v)),
        }
    }
    cells.iter().try_for_each(|c| add(&mut n, c))?;
    Ok(n)
}
pub fn cell(c: &Cell) -> Vec<Expr> {
    let of = |v: Vec<Expr>| Expr::call("Cell", v);
    let own = [Expr::str(&*c.source), Expr::str(style(&c.kind))].into_iter().chain(c.attrs.iter().map(|(k, v)| Expr::call("Rule", vec![Expr::str(&**k), Expr::str(&**v)]))).collect();
    let plain = |o: &Output| match &o.result { Some(t) if *o == Output::value(t.clone()) && !t.contains(": ") => t.clone(), _ => format::output_text(o).trim_end().to_string() };
    [of(own)].into_iter().chain(c.outputs.iter().map(|o| of(vec![Expr::str(plain(o)), Expr::str("Output")]))).collect()
}
pub fn write(n: &Notebook) -> Expr {
    let pair = |k: Expr, v: &str| Expr::call("Rule", vec![k, Expr::str(v)]);
    let mut v = vec![Expr::list(n.cells.iter().flat_map(cell).collect())];
    if !n.title.is_empty() { v.push(pair(Expr::sym("WindowTitle"), &n.title)) }
    if n.mode != Mode::default() { v.push(pair(Expr::str("mode"), n.mode.name())) }
    v.extend(n.meta.iter().map(|(k, x)| pair(Expr::str(&**k), x)));
    Expr::call("Notebook", v)
}
