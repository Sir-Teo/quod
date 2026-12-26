//! Documents as values: notebooks with their cells, written as a web page, Markdown, LaTeX or a file for other programs, and
//! read again.
//!
//! Typical questions: how do I save a notebook | export a notebook to pdf | lab report template | convert markdown to html:
//! # Hello | create a notebook with the title Falling | DocumentText[Notebook[{Cell["Falling", "Title"]}], "Markdown"]
//! Truth: what is written and read again is the same (laws); CommonMark 0.31 for Markdown and the files in
//! crates/quod-document/tests; old saved files are frozen there and in crates/quod-notebook/tests
//! Traps: nothing in a document runs here, it is only text; a result keeps its grade and its conditions on the way out;
//! a style that is not known is refused and not taken for text
//! Later: style sheets, slides, several authors, changing the notebook that is open from inside of it
#![forbid(unsafe_code)]
use quod_area::document::{export, format, import, model::Kind, Notebook, Outputs};
use quod_area::layout::{Boxes, Look, Side};
use quod_area::{say, Area, Basis::Exact, Basis::Sourced, Cx, Entry, No, Out, R};
use quod_expr::Expr;
mod help;
mod html;
mod value;

const HAND: &str = "written by hand from docs/guides and the form of the .quod file";
const MENUS: &str = "the menus and keys of the notebook, web/notebook.js; pressed by scripts/check-web.js";
const MARK: &str = "CommonMark 0.31.2, 4.2 and 6.2; the page around it is written by hand";

// ---------- how it looks ----------
fn look(l: Look, t: &str) -> Boxes {
    Boxes::Look(l, Box::new(Boxes::Text(t.into())))
}
fn boxes(e: &Expr) -> Result<Boxes, String> {
    let n = value::read(e)?;
    let one = |c: &quod_area::document::Cell| {
        let own = match c.kind {
            Kind::Heading(l) => look(Look { bold: true, size: (4 - l as i8).max(0), ..Look::default() }, &c.source),
            Kind::Code | Kind::Slider => Boxes::Frame(None, Box::new(look(Look { mono: true, ..Look::default() }, &c.source))),
            Kind::Ask => Boxes::Frame(None, Box::new(Boxes::Text(c.source.clone()))),
            _ => Boxes::Text(c.source.clone()),
        };
        let out = c.outputs.iter().map(|o| Boxes::Row(vec![look(Look { colour: "dim", ..Look::default() }, "="), Boxes::Text(o.words.clone().or(o.result.clone()).or(o.error.clone()).unwrap_or_default())]));
        [own].into_iter().chain(out).collect::<Vec<_>>()
    };
    let title = (!n.title.is_empty() && !n.cells.iter().any(|c| c.kind == Kind::Heading(1))).then(|| look(Look { bold: true, size: 3, ..Look::default() }, &n.title));
    let v: Vec<Boxes> = title.into_iter().chain(n.cells.iter().flat_map(one)).collect();
    Ok(if v.is_empty() { Boxes::Text("A document without cells".into()) } else { Boxes::Column(v, Side::Left) })
}
macro_rules! laid {
    ($name:literal, $usage:literal, $($s:literal),+) => { Entry::layout($name, $usage, |e| boxes(e).ok()).why(|e| boxes(e).err()).samples(&[$(($s, $s)),+]) };
}

// ---------- from and to files ----------
/// The formats with their endings, for the names that people use.
const FORMS: &[(&str, &[&str])] = &[("HTML", &["html", "htm", "web page"]), ("Markdown", &["md", "markdown"]), ("LaTeX", &["tex", "latex"]), ("Quod", &["quod", "nb", "notebook"]), ("IPYNB", &["ipynb", "jupyter"]), ("WL", &["wl", "m", "mathematica", "package"]), ("Text", &["txt", "plain text"])];
fn form(t: &str) -> Option<&'static str> {
    let t = t.trim().to_lowercase();
    FORMS.iter().find(|f| f.0.to_lowercase() == t || f.1.contains(&&*t)).map(|f| f.0)
}
fn wrong<T>(cx: &mut Cx, r: Result<T, String>) -> R<T> {
    r.or_else(|m| cx.refuse(No::Input, say!("{m}", m)))
}
fn nb(cx: &mut Cx, e: &Expr) -> R<Notebook> {
    cx.spend(50 * e.size())?;
    wrong(cx, value::read(e))
}
fn text(cx: &mut Cx, n: &Notebook, f: &str) -> R<String> {
    let long: usize = n.cells.iter().map(|c| c.source.len() + 200).sum();
    cx.spend(200 * long as u64)?;
    Ok(match f {
        "HTML" => export::to_html(n),
        "Markdown" => export::to_markdown(n),
        "LaTeX" => export::to_latex(n),
        "IPYNB" => export::to_ipynb(n),
        "WL" => export::to_wl(n),
        "Text" => n.cells.iter().flat_map(|c| [c.source.clone()].into_iter().chain(c.outputs.iter().filter_map(|o| o.words.clone().or(o.result.clone()).map(|t| format!("= {t}"))))).collect::<Vec<_>>().join("\n\n") + "\n",
        _ => format::write(n, Outputs::Keep),
    })
}
fn document_text(cx: &mut Cx, a: &[Expr]) -> R {
    let n = nb(cx, &a[0])?;
    let t = text(cx, &n, a[1].as_str().unwrap_or(""))?;
    Ok(Out::Done(Expr::str(t)))
}
/// The value of what is written in a file, with what could not be kept.
fn taken(cx: &mut Cx, name: &str, t: &str) -> R {
    cx.spend(200 * t.len() as u64)?;
    let i = wrong(cx, import::import(name, t))?;
    for m in i.notes { cx.note(say!("{m}", m)) }
    Ok(Out::Done(value::write(&i.notebook)))
}
fn document_of(cx: &mut Cx, a: &[Expr]) -> R {
    let ending = a[1].as_str().and_then(form).and_then(|f| FORMS.iter().find(|x| x.0 == f)).map_or("", |f| if f.0 == "Quod" { "quod" } else { f.1[0] });
    taken(cx, &format!("text.{ending}"), a[0].as_str().unwrap_or(""))
}
fn open(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[0].as_str().unwrap_or("");
    let b = cx.read(name)?;
    match String::from_utf8(b) { Ok(t) => taken(cx, name, &t), Err(_) => cx.refuse(No::Input, say!("{name} is no text, so it is no notebook", name)) }
}
fn save(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, name) = (nb(cx, &a[0])?, a[1].as_str().unwrap_or(""));
    let Some(f) = name.rsplit_once('.').and_then(|x| form(x.1)) else { return cx.refuse(No::Input, say!("The ending of {name} says how it is written. These are: .quod, .html, .md, .tex, .ipynb, .wl, .txt", name)) };
    if name.ends_with(".nb") { return cx.refuse(No::Unsupported, "Files of Mathematica are read here and not written. Take the ending .wl, which Mathematica opens") }
    let t = text(cx, &n, f)?;
    cx.write(name, t.as_bytes())?;
    Ok(Out::Done(a[1].clone()))
}
fn markdown(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut n, _) = import::read_markdown(a[0].as_str().unwrap_or(""));
    if a[1].as_str() == Some("HTML") {
        // Only what stands in the text, and not a whole page
        cx.spend(200 * a[0].as_str().map_or(0, str::len) as u64)?;
        let v: Vec<String> = n.cells.iter().map(|c| match c.kind {
            Kind::Heading(l) => format!("<h{l}>{}</h{l}>", quod_area::document::typeset::inline(&c.source)),
            Kind::Text => quod_area::document::typeset::prose(&c.source).trim_end().to_string(),
            _ => format!("<pre><code>{}</code></pre>", quod_area::document::typeset::escape(&c.source)),
        }).collect();
        return Ok(Out::Done(Expr::str(v.join("\n"))));
    }
    n.title.clear();
    let t = text(cx, &n, "LaTeX")?;
    let t = t.split_once("\\begin{document}").and_then(|t| t.1.split_once("\\end{document}")).map_or(t.clone(), |t| t.0.trim().to_string());
    Ok(Out::Done(Expr::str(t)))
}

// ---------- the cells ----------
fn create(cx: &mut Cx, a: &[Expr]) -> R {
    let mut n = nb(cx, &a[0])?;
    if let Some(t) = a[1].as_str().filter(|t| !t.is_empty()) { n.title = t.into() }
    Ok(Out::Done(value::write(&n)))
}
fn cells(cx: &mut Cx, a: &[Expr]) -> R {
    let n = nb(cx, &a[0])?;
    let k = match a[1].as_str() {
        None => None,
        Some(s) => match value::kind(s) { Some(k) => Some(k), None => return cx.refuse(No::Input, say!("There is no style {s}", s)) },
    };
    Ok(Out::Done(Expr::list(n.cells.iter().filter(|c| k.as_ref().is_none_or(|k| c.kind == *k)).filter_map(|c| value::cell(c).into_iter().next()).collect())))
}
fn outline(cx: &mut Cx, a: &[Expr]) -> R {
    let n = nb(cx, &a[0])?;
    Ok(Out::Done(Expr::list(n.cells.iter().filter_map(|c| if let Kind::Heading(l) = c.kind { Some(Expr::list(vec![Expr::from(l as i64), Expr::str(&*c.source)])) } else { None }).collect())))
}
fn about(cx: &mut Cx, a: &[Expr]) -> R {
    let n = nb(cx, &a[0])?;
    let words: usize = n.cells.iter().filter(|c| !c.kind.runs()).map(|c| c.source.split_whitespace().filter(|w| w.contains(char::is_alphanumeric)).count()).sum();
    let count = |f: &dyn Fn(&Kind) -> bool| Expr::from(n.cells.iter().filter(|c| f(&c.kind)).count() as i64);
    let v = [("title", Expr::str(n.name())), ("cells", Expr::from(n.cells.len() as i64)), ("headings", count(&|k| matches!(k, Kind::Heading(_)))), ("to run", count(&|k| k.runs())), ("words of text", Expr::from(words as i64)), ("results", Expr::from(n.cells.iter().map(|c| c.outputs.len()).sum::<usize>() as i64))];
    Ok(Out::Done(Expr::list(v.into_iter().map(|(k, v)| Expr::call("Rule", vec![Expr::str(k), v])).collect())))
}
/// The place of cell `k`, counted from 1, or from the end if it is negative.
fn place(cx: &Cx, n: &Notebook, k: &Expr) -> R<usize> {
    let len = n.cells.len() as i64;
    match k.as_i64() {
        Some(k) if k > 0 && k <= len => Ok(k as usize - 1),
        Some(k) if k < 0 && -k <= len => Ok((len + k) as usize),
        _ => cx.refuse(No::Input, say!("There is no cell {k}: the document has {len}", k, len = Expr::from(len))),
    }
}
/// The cells of `new` go in front of cell `k` of `n`, with ids of their own.
fn put(n: &mut Notebook, new: Notebook, k: usize) {
    let tail = n.cells.split_off(k);
    let mut rest = tail.into_iter();
    // The ids of those that move back are still taken
    for mut c in new.cells {
        let mut all = n.clone();
        all.cells.extend(rest.clone());
        c.id = all.fresh_id(&c.kind);
        n.cells.push(c);
    }
    n.cells.extend(&mut rest);
}
fn insert(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut n, new) = (nb(cx, &a[0])?, nb(cx, &a[1])?);
    let k = if a[2].as_i64() == Some(n.cells.len() as i64 + 1) || a[2].is_sym("Automatic") { n.cells.len() } else { place(cx, &n, &a[2])? };
    put(&mut n, new, k);
    Ok(Out::Done(value::write(&n)))
}
fn delete(cx: &mut Cx, a: &[Expr]) -> R {
    let mut n = nb(cx, &a[0])?;
    let k = place(cx, &n, &a[1])?;
    n.cells.remove(k);
    Ok(Out::Done(value::write(&n)))
}
fn replace(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut n, new) = (nb(cx, &a[0])?, nb(cx, &a[2])?);
    let k = place(cx, &n, &a[1])?;
    n.cells.remove(k);
    put(&mut n, new, k);
    Ok(Out::Done(value::write(&n)))
}
fn shift(cx: &mut Cx, a: &[Expr]) -> R {
    let mut n = nb(cx, &a[0])?;
    let (from, to) = (place(cx, &n, &a[1])?, place(cx, &n, &a[2])?);
    let c = n.cells.remove(from);
    n.cells.insert(to, c);
    Ok(Out::Done(value::write(&n)))
}
fn join(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([first, rest @ ..]) = a[0].args_of("List") else { return cx.refuse(No::Input, "Write it as JoinDocuments[{one, another}]") };
    let mut n = nb(cx, first)?;
    for e in rest {
        let new = nb(cx, e)?;
        let k = n.cells.len();
        put(&mut n, new, k);
    }
    Ok(Out::Done(value::write(&n)))
}
fn bare(cx: &mut Cx, a: &[Expr]) -> R {
    let n = nb(cx, &a[0])?.without_outputs();
    Ok(Out::Done(value::write(&n)))
}
fn without_code(cx: &mut Cx, a: &[Expr]) -> R {
    let mut n = nb(cx, &a[0])?;
    n.meta.retain(|m| m.0 != "code");
    n.meta.push(("code".into(), "hidden".into()));
    Ok(Out::Done(value::write(&n)))
}
fn from_template(_: &mut Cx, a: &[Expr]) -> R {
    let mut n = Notebook::default();
    for l in help::TEMPLATES[help::template(a[0].as_str().unwrap_or("")).unwrap_or(0)].1.lines() {
        let t = l.trim_start_matches('#');
        let deep = l.len() - t.len();
        n.push(if deep > 0 { Kind::Heading(deep as u8) } else { Kind::Text }, t.trim());
    }
    Ok(Out::Done(value::write(&n)))
}
fn named(_: &mut Cx, a: &[Expr]) -> R {
    let mut n = Notebook::new(a[0].as_str().unwrap_or(""));
    n.push(Kind::Heading(1), a[0].as_str().unwrap_or(""));
    Ok(Out::Done(value::write(&n)))
}
fn is_document(e: &Expr) -> bool {
    e.args_of("Notebook").is_some() && value::read(e).is_ok()
}
fn is_cells(e: &Expr) -> bool {
    !e.is_atom() && value::read(e).is_ok()
}
/// Something with a mark of Markdown in it, so that no plain sentence is taken for it.
fn read_markdown(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches(':').trim();
    (t.starts_with(['#', '*', '-', '>', '`', '[']) || t.contains("**") || t.contains("](") || t.contains("\n") || t.matches(['*', '`', '_', '$']).count() > 1 || t.split_once(". ").is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))).then(|| Expr::str(t))
}
fn read_html(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches(':').trim();
    (t.starts_with('<') && t.contains('>') && t[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '!')).then(|| Expr::str(t))
}
fn from_html(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    if t.is_empty() { return cx.refuse(No::Input, "Put the HTML behind it, as in: html to markdown <b>hello</b>") }
    cx.spend(50 * t.len() as u64)?;
    let (out, lost) = html::markdown(t);
    if !lost.is_empty() { cx.note(say!("Markdown has nothing for these, and only the text in them is left: {tags}", tags = lost.join(", "))) }
    Ok(Out::Done(Expr::str(out)))
}
fn no_file(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.trim().is_empty())
}
/// 3 columns and 4 rows, 4 rows x 3 columns, 2x3: rows come first where nothing is said, as in a matrix.
fn read_size(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace(['×', '*'], "x").replace(" by ", " x ").replace(" and ", " x ").replace(',', " x ");
    let (a, b) = t.split_once('x').unwrap_or((&t, ""));
    let read = |t: &str| -> Option<(i64, char)> {
        let t = t.trim();
        let (n, w) = t.split_at(t.find(|c: char| c != '-' && !c.is_ascii_digit()).unwrap_or(t.len()));
        let k = match w.trim() { "" => ' ', "row" | "rows" => 'r', "column" | "columns" | "cols" | "col" => 'c', _ => return None };
        Some((n.parse().ok()?, k))
    };
    let a = read(a)?;
    // One of the two alone gets one of the other, so that 0 rows can be refused
    let b = if b.trim().is_empty() { (1, if a.1 == 'c' { 'r' } else { 'c' }) } else { read(b)? };
    let (r, c) = match (a.1, b.1) { ('c', 'r') => (b.0, a.0), ('r', 'c') => (a.0, b.0), (' ', ' ') if !t.ends_with(|c: char| c == ' ') && t.contains('x') => (a.0, b.0), _ => return None };
    Some(Expr::ints(vec![r, c]))
}
macro_rules! make { () => { "(make|create|start|open|begin|give me|new)" } }

pub const AREA: Area = Area::new("documents", "Notebooks and documents", &[
    // ---------- the values ----------
    laid!("Notebook", "a document: a list of cells, and options such as WindowTitle", "Notebook[{Cell[\"Falling\", \"Title\"], Cell[\"9.81 3\", \"Input\"]}]", "Notebook[{Cell[\"How far does a stone fall?\", \"Text\"]}, WindowTitle -> \"Falling\"]"),
    laid!("Cell", "a part of a document with its style: Title, Section, Subsection, Text, Input, Question, Slider, Output", "Cell[\"Falling\", \"Title\"]", "Cell[\"1 + 1\", \"Input\"]"),
    laid!("CellGroup", "cells that belong together; with Closed behind them only the heading is seen", "CellGroup[{Cell[\"Results\", \"Section\"], Cell[\"It falls.\", \"Text\"]}]"),
    laid!("TextCell", "a cell with text", "TextCell[\"It falls.\"]", "TextCell[\"Results\", \"Section\"]"),
    laid!("ExpressionCell", "a cell with an expression as code", "ExpressionCell[x^2 + 1, \"Input\"]"),
    Entry::kind("DocumentValue", "a notebook", is_document).samples(&[("Notebook[{Cell[\"A\", \"Title\"], Cell[\"b\", \"Text\"]}]", "Notebook[{Cell[\"A\", \"Title\"], Cell[\"b\", \"Text\"]}]")]),
    Entry::kind("CellsOrDocument", "a cell, a list of cells, or a notebook", is_cells).samples(&[("Cell[\"b\", \"Text\"]", "Cell[\"b\", \"Text\"]"), ("{Cell[\"A\", \"Title\"]}", "{Cell[\"A\", \"Title\"]}")]),
    Entry::kind("DocumentForm", "HTML, Markdown, LaTeX, Quod, IPYNB, WL or Text", |e| e.as_str().and_then(form).is_some()).read(|t| form(t).map(Expr::str)).samples(&[("markdown", "\"Markdown\""), ("html", "\"HTML\"")]),
    // ---------- making and changing ----------
    Entry::run("CreateDocument[cells: CellsOrDocument, title: Text = \"\"] -> Notebook", "a document of these cells, with a title if you give one", Exact, create).cite(HAND)
        .examples(&[("CreateDocument[{Cell[\"Falling\", \"Title\"], CellGroup[{Cell[\"One\", \"Section\"], \"A stone.\"}]}]", "Notebook[{Cell[\"Falling\", \"Title\"], Cell[\"One\", \"Section\"], Cell[\"A stone.\", \"Text\"]}]"), ("CreateDocument[{TextCell[\"a\"], ExpressionCell[x^2]}, \"T\"]", "Notebook[{Cell[\"a\", \"Text\"], Cell[\"x^2\", \"Input\"]}, WindowTitle -> \"T\"]"), ("CreateDocument[{Cell[\"a\", \"Headline\"]}]", "refused")]),
    Entry::run("Cells[document: CellsOrDocument, style: Any = All] -> List", "the cells of a document, all or those of one style", Exact, cells).cite(HAND)
        .examples(&[("Cells[Notebook[{Cell[\"A\", \"Title\"], Cell[\"1 + 1\", \"Input\"], Cell[\"2\", \"Output\"]}], \"Input\"]", "{Cell[\"1 + 1\", \"Input\"]}"), ("Cells[{Cell[\"A\", \"Title\"], \"b\"}]", "{Cell[\"A\", \"Title\"], Cell[\"b\", \"Text\"]}"), ("Cells[{Cell[\"A\", \"Title\"]}, \"Headline\"]", "refused no style Headline")]),
    Entry::run("DocumentOutline[document: CellsOrDocument] -> List", "the headings of a document with their levels: the table of contents", Exact, outline).cite(HAND)
        .examples(&[("DocumentOutline[{Cell[\"A\", \"Title\"], Cell[\"B\", \"Section\"], \"c\"}]", "{{1, \"A\"}, {2, \"B\"}}")]),
    Entry::run("NotebookInformation[document: CellsOrDocument] -> List", "the title of a document and how much is in it", Exact, about).cite(HAND)
        .examples(&[("NotebookInformation[{Cell[\"A\", \"Title\"], \"three short words\", Cell[\"1 + 1\", \"Input\"], Cell[\"2\", \"Output\"]}]", "{\"title\" -> \"A\", \"cells\" -> 3, \"headings\" -> 1, \"to run\" -> 1, \"words of text\" -> 4, \"results\" -> 1}")]),
    Entry::run("InsertCells[document: DocumentValue, new: CellsOrDocument, place: Any = Automatic] -> Notebook", "a document with more cells: in front of cell number place, or at the end", Exact, insert).cite(HAND)
        .examples(&[("InsertCells[Notebook[{Cell[\"A\", \"Title\"]}], Cell[\"b\", \"Text\"]]", "Notebook[{Cell[\"A\", \"Title\"], Cell[\"b\", \"Text\"]}]"), ("InsertCells[Notebook[{Cell[\"b\", \"Text\"]}], Cell[\"A\", \"Title\"], 1]", "Notebook[{Cell[\"A\", \"Title\"], Cell[\"b\", \"Text\"]}]"), ("InsertCells[Notebook[{Cell[\"b\", \"Text\"]}], Cell[\"A\", \"Title\"], 5]", "refused no cell 5")]),
    Entry::run("DeleteCell[document: DocumentValue, place: Integer] -> Notebook", "a document without one of its cells; -1 is the last one", Exact, delete).cite(HAND)
        .examples(&[("DeleteCell[Notebook[{Cell[\"a\", \"Text\"], Cell[\"b\", \"Text\"]}], -1]", "Notebook[{Cell[\"a\", \"Text\"]}]"), ("DeleteCell[Notebook[{Cell[\"a\", \"Text\"]}], 0]", "refused no cell 0")]),
    Entry::run("ReplaceCell[document: DocumentValue, place: Integer, new: CellsOrDocument] -> Notebook", "a document with other cells in place of one", Exact, replace).cite(HAND)
        .examples(&[("ReplaceCell[Notebook[{Cell[\"a\", \"Text\"], Cell[\"b\", \"Text\"]}], 1, Cell[\"A\", \"Title\"]]", "Notebook[{Cell[\"A\", \"Title\"], Cell[\"b\", \"Text\"]}]")]),
    Entry::run("MoveCell[document: DocumentValue, from: Integer, to: Integer] -> Notebook", "a document with one cell at another place", Exact, shift).cite(HAND)
        .examples(&[("MoveCell[Notebook[{Cell[\"a\", \"Text\"], Cell[\"b\", \"Text\"], Cell[\"c\", \"Text\"]}], 1, 3]", "Notebook[{Cell[\"b\", \"Text\"], Cell[\"c\", \"Text\"], Cell[\"a\", \"Text\"]}]")]),
    Entry::run("JoinDocuments[documents: List] -> Notebook", "several documents one after the other, with the title of the first", Exact, join).cite(HAND)
        .examples(&[("JoinDocuments[{Notebook[{Cell[\"a\", \"Text\"]}, WindowTitle -> \"T\"], Notebook[{Cell[\"b\", \"Text\"]}]}]", "Notebook[{Cell[\"a\", \"Text\"], Cell[\"b\", \"Text\"]}, WindowTitle -> \"T\"]"), ("JoinDocuments[{}]", "refused JoinDocuments[{one, another}]")]),
    Entry::run("WithoutResults[document: DocumentValue] -> Notebook", "a document without its results, as before anything ran", Exact, bare).cite(HAND)
        .examples(&[("WithoutResults[Notebook[{Cell[\"1 + 1\", \"Input\"], Cell[\"2\", \"Output\"]}]]", "Notebook[{Cell[\"1 + 1\", \"Input\"]}]")]),
    Entry::run("WithoutCode[document: DocumentValue] -> Notebook", "a document that shows text, inputs and results, and keeps its code out of sight", Exact, without_code).cite(HAND)
        .examples(&[("WithoutCode[Notebook[{Cell[\"1 + 1\", \"Input\"]}]]", "Notebook[{Cell[\"1 + 1\", \"Input\"]}, \"code\" -> \"hidden\"]"), ("StringContainsQ[DocumentText[WithoutCode[Notebook[{Cell[\"1 + 1\", \"Input\"], Cell[\"2\", \"Output\"]}]], \"HTML\"], \"1 + 1\"]", "False")]),
    // ---------- as files ----------
    Entry::run("DocumentText[document: CellsOrDocument, format: DocumentForm] -> Text", "a document as the text of a file: HTML, Markdown, LaTeX, Quod, IPYNB, WL or Text", Exact, document_text).cite(MARK)
        .examples(&[
            ("DocumentText[Notebook[{Cell[\"Falling\", \"Title\"], Cell[\"It *falls*.\", \"Text\"]}], \"Quod\"]", "\"quod notebook 1\\nmode: reactive\\n\\n--- heading h1 level=1\\nFalling\\n\\n--- text t1\\nIt *falls*.\\n\""),
            ("StringContainsQ[DocumentText[{Cell[\"Falling\", \"Title\"], \"It *falls*.\"}, \"HTML\"], {\"<h1>Falling</h1>\", \"<em>falls</em>\"}]", "True"),
            ("StringContainsQ[DocumentText[{Cell[\"Falling\", \"Title\"]}, \"Markdown\"], \"# Falling\"]", "True"),
            ("StringContainsQ[DocumentText[{Cell[\"<script>alert(1)</script>\", \"Text\"]}, \"HTML\"], \"<script>\"]", "False"),
            ("ExportString[Notebook[{Cell[\"a\", \"Text\"]}], \"HTML\"] === DocumentText[Notebook[{Cell[\"a\", \"Text\"]}], \"HTML\"]", "True"),
        ])
        .laws(&["DocumentOf[DocumentText[document, \"Quod\"]] === DocumentOf[DocumentText[DocumentOf[DocumentText[document, \"Quod\"]], \"Quod\"]]"]),
    Entry::run("DocumentOf[text: Text, format: Any = Automatic] -> Notebook", "the document in the text of a file: .quod, .nb, .wl, .ipynb, Markdown, or a web page saved here", Exact, document_of).cite(MARK)
        .examples(&[("DocumentOf[\"# Falling\\n\\nIt falls.\", \"Markdown\"]", "Notebook[{Cell[\"Falling\", \"Title\"], Cell[\"It falls.\", \"Text\"]}]"), ("DocumentOf[\"quod notebook 1\\ntitle: T\\n\\n--- code c1\\n1 + 1\\n\"]", "Notebook[{Cell[\"1 + 1\", \"Input\"]}, WindowTitle -> \"T\"]"), ("DocumentOf[\"hello\", \"Markdown\"]", "Notebook[{Cell[\"hello\", \"Text\"]}]"), ("DocumentOf[\"hello\"]", "refused can't tell what kind of file")]),
    Entry::kind("NotebookPath", "the name of a file with a notebook", no_file).samples(&[("example.quod", "\"example.quod\"")]),
    Entry::run("NotebookOpen[path: NotebookPath] -> Notebook", "the document in a file. Nothing in it runs", Sourced, open).acts().examples(&[("NotebookOpen[\"example.csv\"]", "refused what kind of file"), ("CompoundExpression[NotebookSave[Notebook[{Cell[\"a\", \"Text\"]}], \"new.quod\"], NotebookOpen[\"new.quod\"]]", "Notebook[{Cell[\"a\", \"Text\"]}]")]),
    Entry::run("NotebookSave[document: DocumentValue, path: NotebookPath] -> Text", "write a document into a new file; the ending says how: .quod, .html, .md, .tex, .ipynb, .wl, .txt", Exact, save).cite(HAND).acts()
        .examples(&[("NotebookSave[Notebook[{Cell[\"a\", \"Text\"]}], \"new.md\"]", "\"new.md\""), ("NotebookSave[Notebook[{Cell[\"a\", \"Text\"]}], \"a.docx\"]", "refused The ending"), ("NotebookSave[Notebook[{Cell[\"a\", \"Text\"]}], \"a.nb\"]", "refused .wl")]),
    Entry::kind("HTMLText", "a text with marks of HTML: <b>hello</b>", |e| e.as_str().is_some()).read(read_html).samples(&[("<b>hello</b>", "\"<b>hello</b>\""), ("<h1>Title</h1>", "\"<h1>Title</h1>\"")]),
    Entry::run("HTMLToMarkdown[text: HTMLText = \"\"] -> Text", "Markdown from the HTML of a page", Exact, from_html).cite(MARK).ask(&["[convert] html (to|into|in|as) (markdown|md) [:] {text}", "convert {text} (to|into) (markdown|md)", "{text} (to|as|in) (markdown|md)", "(html to markdown|convert html to markdown|html to md|html into markdown)"])
        .examples(&[("html to markdown <b>hello</b>", "\"**hello**\""), ("convert html to markdown: <h1>Title</h1>", "\"# Title\""), ("HTMLToMarkdown[\"<ul><li>one</li><li>two</li></ul>\"]", "\"- one\\n- two\""), ("html to markdown", "refused Put the HTML behind")]),
    Entry::kind("MarkdownText", "a text with marks of Markdown: # Title, **bold**", no_file).read(read_markdown).samples(&[("# Hello", "\"# Hello\""), ("some **bold** words", "\"some **bold** words\"")]),
    Entry::run("MarkdownTo[text: MarkdownText, format: DocumentForm = \"HTML\"] -> Text", "Markdown as HTML or LaTeX, without a page around it", Exact, |cx, a| if matches!(a[1].as_str(), Some("HTML" | "LaTeX")) { markdown(cx, a) } else { cx.refuse(No::Unsupported, "Markdown is turned into HTML or LaTeX here") }).cite(MARK)
        .ask(&["(convert|turn|change|translate) [this] (markdown|md) (to|into) {format} [:] {text}", "(markdown|md) (to|as|in|into) {format} [:] {text}", "{text} (from markdown to|markdown to) {format}"])
        .examples(&[("markdown to html: # Hello", "\"<h1>Hello</h1>\""), ("convert markdown to html: some **bold** words", "\"<p>some <strong>bold</strong> words</p>\""), ("convert markdown to latex: some *soft* words", "\"some \\\\emph{soft} words\""), ("MarkdownTo[\"# a\", \"WL\"]", "refused HTML or LaTeX")]),
    // ---------- in words ----------
    Entry::kind("NewTitle", "the title of a new document", no_file).read(|t| { let t = t.trim().trim_matches('"').trim(); (!t.is_empty() && t.len() < 200 && !t.contains(['[', '{', '='])).then(|| Expr::str(t)) }).samples(&[("Falling bodies", "\"Falling bodies\"")]),
    Entry::run("NewDocument[title: NewTitle = \"Untitled\"] -> Notebook", "an empty document with a title", Exact, named).cite(HAND)
        .ask(&[concat!(make!(), " [(a|an)] [new] [empty] (notebook|document) (called|titled|named|with the title|with title) {title}"), concat!(make!(), " [(a|an)] [new] (notebook|document)"), "[(a|an)] (new|blank|empty) [(blank|empty)] (notebook|document)"])
        .examples(&[("create a notebook called Falling bodies", "Notebook[{Cell[\"Falling bodies\", \"Title\"]}, WindowTitle -> \"Falling bodies\"]")]),
    Entry::kind("DocumentPattern", "a lab report, homework, meeting notes, an essay, a report, a calculation, study notes", |e| e.as_str().is_some_and(|t| help::template(t).is_some())).read(|t| help::template(t).map(|k| Expr::str(help::TEMPLATES[k].0.split('|').next().unwrap_or("")))).samples(&[("lab report", "\"lab report\""), ("meeting minutes", "\"meeting notes\"")]),
    Entry::run("DocumentTemplate[name: DocumentPattern] -> Notebook", "the headings that such a document usually has, to fill in", Exact, from_template).cite("headings that schools and offices commonly ask for; there is no standard")
        .ask(&["{name} (template|outline|structure|format|layout|skeleton)", "[(a|the)] (template|outline|structure|skeleton) (for|of) [(a|an)] {name}", concat!(make!(), " [me] [(a|an)] {name} (template|outline|skeleton|notebook|document)"), "how (to|do i|should i) (structure|write|set up|format) [(a|an)] {name}", "what (goes|should be|belongs) in [(a|an)] {name}"])
        .examples(&[("DocumentOutline[DocumentTemplate[\"meeting notes\"]]", "{{1, \"Meeting\"}, {2, \"Agenda\"}, {2, \"What was said\"}, {2, \"Decisions\"}, {2, \"To do\"}}"), ("Part[DocumentTemplate[\"lab report\"], 1, 1]", "Cell[\"Title of the experiment\", \"Title\"]"), ("Length[DocumentOutline[DocumentTemplate[\"homework\"]]]", "11")]),
    Entry::kind("NotebookTask", "something to do with the notebook: save it, print it, add a slider", |e| e.as_str().is_some_and(|t| help::read(t).is_some())).read(|t| help::read(t).map(|k| Expr::str(format!("{} notebook", help::TASKS[k].0.split('|').next().unwrap_or(""))))).samples(&[("save a notebook", "\"save notebook\""), ("export my notebook to html", "\"export notebook\""), ("add a slider to a notebook", "\"add a slider to notebook\"")]),
    Entry::run("NotebookHelp[task: NotebookTask] -> Text", "how something is done in the notebook of this program", Exact, |_, a| Ok(Out::Done(Expr::str(help::TASKS[help::read(a[0].as_str().unwrap_or("")).unwrap_or(0)].1)))).cite(MENUS)
        .ask(&["how (do i|do you|can i|to|do we|does one|would i) {task}", "(can i|is it possible to|i want to|help me|where can i|i would like to) {task}"])
        .examples(&[("how do I run a cell in the notebook", "\"Press Shift+Enter to run a cell and go on, or Ctrl+Enter to stay in it. Run all, at the top, runs everything.\""), ("how to undo in a notebook", "\"Press Ctrl+Z, or the arrow at the top. Ctrl+Y brings it back.\""), ("how can I move a cell in my notebook", "\"Press Alt with the up or down arrow.\""), ("NotebookHelp[\"cook notebook\"]", "refused")]),
    Entry::kind("NotebookFormat", "PDF, HTML, LaTeX, Markdown, Jupyter or Mathematica", |e| e.as_str().is_some_and(|t| help::FORMATS.contains(&t))).read(|t| {
        let t = t.trim().to_lowercase();
        let t = match t.as_str() { "a pdf" => "pdf", "a web page" | "a webpage" | "web page" => "html", "tex" => "latex", "ipynb" | "a jupyter notebook" => "jupyter", "wolfram language" => "mathematica", "md" => "markdown", t => t };
        help::FORMATS.iter().find(|f| f.to_lowercase() == t).map(|f| Expr::str(*f))
    }).samples(&[("pdf", "\"PDF\""), ("a web page", "\"HTML\"")]),
    Entry::run("NotebookFormatHelp[format: NotebookFormat] -> Text", "how the notebook is written in another format", Exact, |_, a| Ok(Out::Done(Expr::str(help::TASKS[help::read(&format!("export notebook to {}", a[0].as_str().unwrap_or(""))).unwrap_or(0)].1)))).cite("the menus of the notebook, web/notebook.js")
        .ask(&["(save|export|convert|turn|print|download|change) [(a|my|the|this)] notebook (as|to|into) {format}", "how (do i|can i|to) (save|convert|turn|download|change) [(a|my|the|this)] notebook (as|to|into) {format}", "[quod] notebook to {format}"])
        .examples(&[("save notebook as pdf", "\"Choose Print in the File menu, and in the window of the browser take Save as PDF as the printer.\""), ("export notebook to latex", "NotebookHelp[\"export notebook to latex\"]"), ("convert my notebook to jupyter", "NotebookHelp[\"export notebook to jupyter\"]")]),
    Entry::kind("TableSize", "how many columns and rows: 3 columns and 4 rows, 2x3", |e| e.args_of("List").is_some_and(|l| l.len() == 2 && l.iter().all(|x| x.as_i64().is_some()))).read(read_size).said(|e| e.args_of("List").map_or(String::new(), |l| format!("{} rows and {} columns", l[0], l[1]))).samples(&[("3 columns and 4 rows", "{4, 3}"), ("2x3", "{2, 3}"), ("4 rows and 3 columns", "{4, 3}")]),
    Entry::run("EmptyTable[size: TableSize] -> Any", "an empty table to fill in: as many rows and columns as you say", Exact, |cx, a| {
        let (r, c) = (a[0].args()[0].as_i64().unwrap_or(0), a[0].args()[1].as_i64().unwrap_or(0));
        if !(1..=100).contains(&r) || !(1..=26).contains(&c) { return cx.refuse(No::Input, "A table here has from 1 to 100 rows and from 1 to 26 columns") }
        cx.note(say!("{r} rows and {c} columns. In a notebook, type into the code between the quotes", r, c));
        let row = Expr::list(vec![Expr::str(""); c as usize]);
        Ok(Out::Done(Expr::call("Grid", vec![Expr::list(vec![row; r as usize]), Expr::call("Rule", vec![Expr::sym("Frame"), Expr::sym("All")])])))
    }).cite("counted")
        .ask(&["empty table with {size}", "[(make|create|insert|add|draw|give me|make me)] [(a|an)] [(empty|blank)] table (with|of) {size}", "[(make|create|insert|add|draw)] [(a|an)] [(empty|blank)] table {size}", "{size} table"])
        .examples(&[("table 2x3", "Grid[{{\"\", \"\", \"\"}, {\"\", \"\", \"\"}}, Frame -> All]"), ("table with 2 columns and 1 row", "Grid[{{\"\", \"\"}}, Frame -> All]"), ("table with 0 rows and 3 columns", "refused from 1 to 100 rows"), ("EmptyTable[{4, -2}]", "refused from 1 to 26 columns")]),
    // ---------- for people who do not say "notebook" ----------
    Entry::means("HelpPdf[] -> Text", "how something is saved as a PDF", "\"In the notebook choose Print in the File menu, and in the window of the browser take Save as PDF as the printer. An answer on the Ask page is printed with Ctrl+P.\"").cite(MENUS)
        .ask(&["save as pdf", "print", "[(how do i|how to|can i|how can i)] (export to pdf|save as pdf|export as pdf|print to pdf|export pdf|save as a pdf|make a pdf|create a pdf)", "[how to] print [(this|it|my work|this page)]"]).examples(&[("HelpPdf[]", "\"In the notebook choose Print in the File menu, and in the window of the browser take Save as PDF as the printer. An answer on the Ask page is printed with Ctrl+P.\"")]),
    Entry::means("HelpSave[] -> Text", "how work is saved", "\"In the notebook press Ctrl+S, or choose Save in the File menu. You get a .quod file, which is plain text. The browser also keeps the last state by itself.\"").cite(MENUS)
        .ask(&["save my work", "save [(a|the|my)] file", "[(how do i|how to|can i|how can i)] (save my work|save my answers|save this|save as|save my file|save a file|save my calculation|save my calculations)"]).examples(&[("HelpSave[]", "\"In the notebook press Ctrl+S, or choose Save in the File menu. You get a .quod file, which is plain text. The browser also keeps the last state by itself.\"")]),
    Entry::means("HelpOpen[] -> Text", "how a saved file is opened", "\"In the notebook press Ctrl+O, or choose Open in the File menu, or drop the file onto the page. It opens .quod, .nb, .wl, .ipynb, .md and web pages saved here. Files stay on your device, so Quod cannot fetch one for you.\"").cite(MENUS)
        .ask(&["open a file", "[(how do i|how to|can i)] open [a] (jupyter|ipynb|mathematica|markdown) (notebook|file)", "[(how do i|how to|can i|how can i)] open (a|the|an) [(old|saved)] file [(i saved|that i saved|again)]", "open my (old|saved) file", "open my file (from last year|again|that i saved)", "[how do i] open my work"]).examples(&[("HelpOpen[]", "\"In the notebook press Ctrl+O, or choose Open in the File menu, or drop the file onto the page. It opens .quod, .nb, .wl, .ipynb, .md and web pages saved here. Files stay on your device, so Quod cannot fetch one for you.\"")]),
    Entry::means("HelpHeadings[] -> Text", "how a heading is made", "\"In the notebook add a cell and press Alt+1 for a title, Alt+2 for a section or Alt+3 for a subsection. In Markdown # stands before a title and ## before a section, down to ######, the sixth level.\"").cite(MENUS)
        .ask(&["make a heading", "heading", "[(how do i|how to|can i)] (make|add|insert|write|create) [a] (heading|section heading|subheading|subtitle)", "(heading|headings) in [(a|my|the)] (document|notebook|text)"]).examples(&[("HelpHeadings[]", "\"In the notebook add a cell and press Alt+1 for a title, Alt+2 for a section or Alt+3 for a subsection. In Markdown # stands before a title and ## before a section, down to ######, the sixth level.\"")]),
    Entry::means("HelpMarks[] -> Text", "how bold, italic and lists are typed", "\"In a text cell of the notebook, and in Markdown: **bold**, *italic*, `code`. A line that begins with a - is a point of a list, and one that begins with 1. is a numbered point.\"").cite(MENUS)
        .ask(&["bold text", "bold", "italic", "(italics|bold text) in [(a|my|the)] (document|text|notebook)", "[(how do i|how to|can i|make)] (bold text|make text bold|write bold|write in bold|italic text|make text italic|format text)"]).examples(&[("HelpMarks[]", "\"In a text cell of the notebook, and in Markdown: **bold**, *italic*, `code`. A line that begins with a - is a point of a list, and one that begins with 1. is a numbered point.\"")]),
    Entry::means("HelpLists[] -> Text", "how lists with bullets and numbers are typed", "\"In a text cell of the notebook, and in Markdown, a line that begins with - is a point of a list, and one that begins with 1. is a numbered point. An empty line ends the list.\"").cite(MENUS)
        .ask(&["make a list with bullets", "(bullet points|bullet list|bullets|numbered list)", "[(how do i|how to|can i)] (make|add|insert|write|create) [a] (list with bullets|bullet list|bulleted list|bullet points|numbered list|list of bullets)"]).examples(&[("HelpLists[]", "\"In a text cell of the notebook, and in Markdown, a line that begins with - is a point of a list, and one that begins with 1. is a numbered point. An empty line ends the list.\"")]),
    Entry::means("HelpUndo[] -> Text", "how something is undone or deleted", "\"In the notebook press Ctrl+Z to undo and Ctrl+Shift+Z to do it again. A cell is deleted with Esc and then Delete, and Ctrl+Z brings it back. A question on the Ask page changes nothing, so there is nothing to undo there. Nothing has been deleted now.\"").cite(MENUS)
        .ask(&["undo", "[(how do i|how to|can i)] undo [(this|that|it|a change|my last change|the last step)]", "(delete|clear) (all|everything|my notebook)"]).examples(&[("HelpUndo[]", "\"In the notebook press Ctrl+Z to undo and Ctrl+Shift+Z to do it again. A cell is deleted with Esc and then Delete, and Ctrl+Z brings it back. A question on the Ask page changes nothing, so there is nothing to undo there. Nothing has been deleted now.\"")]),
    Entry::means("HelpTextBesideFormula[] -> Text", "how text and formulas are written together", "\"In the notebook add a cell and press Alt+7 for text. Formulas stand in it between dollar signs: $x^2/3$. The calculation itself stands in a cell of its own below.\"").cite(MENUS)
        .ask(&["[(how do i|how to|can i)] (write|put|add|insert) [a] text (next to|beside|around|with|between) [(a|the|my)] (formula|formulas|calculation|equation|equations)", "[how do i] (write|put|insert|add) [a] formula in [(a|the|my)] text"]).examples(&[("HelpTextBesideFormula[]", "\"In the notebook add a cell and press Alt+7 for text. Formulas stand in it between dollar signs: $x^2/3$. The calculation itself stands in a cell of its own below.\"")]),
    // ---------- not yet ----------
    Entry::planned("PageBreaks[] -> Any", "a page break or a page number of your own; the browser breaks the pages when it prints and sets margins and numbers").ask(&["new page", "number [the] pages", "[(how do i|how to|can i)] (number|add numbers to) [(the|my)] pages", "page break", "[(how do i|how to|can i|)] (insert|add|make) [a] (page break|new page)", "(page break|page breaks|page numbers|page margins)"]),
    Entry::planned("PicturesInText[] -> Any", "a picture from a file in a notebook; graphs that Quod draws stand in it").ask(&["picture in a notebook", "[(how do i|how to|can i)] (add|insert|put|paste) [(a|an)] (picture|image|photo) [(in|into) (my|the|a) (notebook|document|text)]"]),
    Entry::planned("Citations[] -> Any", "a source in the style of APA, MLA or Chicago; write the author, the year and the title as text").ask(&["cite a (book|website|article|source) [in] [(apa|mla|chicago|harvard)] [style]", "(apa|mla|harvard) (citation|style|reference)"]),
    Entry::planned("Slides[] -> Any", "slides from a notebook; Export a page to read, in the File menu, makes one web page").ask(&["turn this into slides", "[(how do i|how to|can i)] (make|create) [a] (slides|slideshow|slide show|presentation) [from my notebook]"]),
    Entry::planned("Footnotes[] -> Any", "footnotes and lists of sources; write them as text at the end").ask(&["footnotes", "[(how do i|how to|can i)] (add|insert|make|) [a] (footnote|footnotes|bibliography)"]),
    Entry::planned("NumberedEquations[] -> Any", "numbers beside equations; write (1) in the text beside them").ask(&["(number|numbering) [(the|my)] equations", "equation numbers"]),
    Entry::planned("ContentsPage[] -> Any", "a table of contents in the notebook; DocumentOutline[document] lists the headings of a document").ask(&["[(how do i|how to|can i)] (add|insert|make|create|) [a] table of contents"]),
    Entry::planned("WordFiles[] -> Any", "files of Word and PowerPoint are not written; Export a page to read, in the File menu of the notebook, makes an HTML file that Word opens").ask(&["export to word", "docx", "word file", "[(how do i|how to|can i)] (export|save|convert) [this] (to|as|into) [a] (word|docx|word file|word document|powerpoint)"]),
    Entry::planned("LetterTemplate[] -> Any", "templates for letters, invoices and receipts; there are templates for lab reports, homework, meeting notes, essays, reports, calculations and study notes").ask(&["(letter|invoice|receipt|cv|resume|cover letter) template"]),
    Entry::planned("SlideShow[document: Any = Null] -> Any", "a document as slides").ask(&["(notebook|document) (as|to) (slides|presentation|slideshow|powerpoint)"]),
    Entry::planned("StyleSheet[styles: Any] -> Any", "a look of your own for the styles of a document"),
    Entry::planned("StyleDefinitions[document: Any] -> Any", "the look that a document has chosen"),
    Entry::planned("CellTags[cell: Any] -> List", "names for cells, to jump to them"),
    Entry::planned("CellLabel[cell: Any] -> Text", "the In[1] beside a cell"),
    Entry::planned("PrintingOptions[document: Any] -> Any", "margins and page numbers on paper; the browser sets them today"),
    Entry::planned("EvaluationNotebook[] -> Any", "the notebook that is open; code cannot reach it, so that no file changes your work when it runs"),
    Entry::planned("SelectedNotebook[] -> Any", "the notebook that is in front; code cannot reach it"),
    Entry::planned("NotebookWrite[notebook: Any, cell: Any] -> Any", "put a cell into the notebook that is open; InsertCells does it with a document as a value"),
    Entry::planned("NotebookRead[notebook: Any] -> Any", "what is selected in the notebook that is open; Cells reads a document as a value"),
    Entry::planned("NotebookDelete[cell: Any] -> Any", "take a cell out of the notebook that is open; DeleteCell does it with a document as a value"),
    Entry::planned("NotebookFind[notebook: Any, text: Text] -> Any", "look for a text in the notebook that is open; the browser does that with Ctrl+F"),
    Entry::planned("NotebookEvaluate[notebook: Any] -> Any", "run all cells of a document and give the last result"),
    Entry::planned("NotebookPrint[notebook: Any] -> Any", "print a document; Print in the File menu does it"),
    Entry::planned("NotebookClose[notebook: Any] -> Any", "close the notebook that is open"),
    Entry::planned("NotebookFileName[] -> Text", "the name of the file of the notebook that is open; a page in a browser does not know it"),
    Entry::planned("SelectionMove[notebook: Any, where: Any, what: Any] -> Any", "move the cursor in the notebook that is open"),
    Entry::planned("FrontEndExecute[what: Any] -> Any", "commands for the window of Mathematica; there is none here"),
    Entry::planned("FrontEndTokenExecute[what: Text] -> Any", "commands of the menus of Mathematica; there are none here"),
    Entry::planned("CreateDialog[what: Any] -> Any", "a window of its own with inputs; Manipulate and DynamicModule stand in the page"),
    Entry::planned("CloudDeploy[what: Any] -> Any", "put something on a server; nothing leaves your device here, and Save as one web page gives a file to share"),
]);
