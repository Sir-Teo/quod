//! Values that arrange others: rows, columns, tables, matrices, text in colour, numbers with so many digits. Each is a call
//! that stays as it is; page, notebook and terminal draw the boxes that it is made of.
//!
//! Typical questions: show {{1, 2}, {3, 4}} as a table | table of tea 3, coffee 7 | 1234567 with commas | 7 as 3 digits with
//! leading zeros | TableForm[{{1, 2}, {3, 4}}, TableHeadings -> {{"a", "b"}, {"x", "y"}}]
//! Truth: Python `decimal` and `format` for numbers; the trees of boxes in tests/boxes.rs were written by hand
//! Traps: A layout is no number, and arithmetic with it is refused; an option that is not supported is named, never left out;
//! machine numbers are rounded by the digits that people see, so 2.675 to two places is 2.68
//! Later: Dividers for single lines, backgrounds, cells over several columns, turned text
#![forbid(unsafe_code)]
use quod_area::layout::{self, Boxes, Grid, Look, Side};
use quod_area::{say, Area, Basis::Exact, Cx, Entry, No, Out, R};
use quod_expr::Expr;
pub mod number;

type B = Result<Boxes, String>;
fn text(t: &str) -> Boxes {
    Boxes::Text(t.into())
}
fn of(e: &Expr) -> Boxes {
    Boxes::Of(e.clone())
}
/// Side by side with nothing between.
pub(crate) fn close(v: Vec<Boxes>) -> Boxes {
    Boxes::Grid(Grid { rows: vec![v], sides: vec![Side::Left], gaps: [0; 2], ..Grid::default() })
}
fn how(e: &Expr, usage: &str) -> String {
    format!("Write it as {usage}. {} needs that", e.head_name().unwrap_or("This"))
}
/// The options, of which only those that are named may stand there with a value that changes nothing.
fn only(e: &Expr, o: &[(String, Expr)], idle: &[&str]) -> Result<(), String> {
    let h = e.head_name().unwrap_or("");
    match o.iter().find(|(k, v)| !idle.contains(&k.as_str()) || !(v.is_sym("Automatic") || v.is_sym("None"))) {
        Some((k, v)) if idle.contains(&k.as_str()) => Err(format!("{k} -> {v} is not supported for {h} yet")),
        Some((k, _)) => Err(format!("The option {k} of {h} is not supported yet")),
        None => Ok(()),
    }
}
fn row(e: &Expr) -> B {
    let (a, o) = layout::options(e);
    only(e, &o, &["ImageSize", "Alignment"])?;
    match &a[..] {
        [l] if l.is_list() => Ok(close(l.args().iter().map(of).collect())),
        [l, s] if l.is_list() => Ok(close(l.args().iter().enumerate().flat_map(|(k, x)| (k > 0).then(|| of(s)).into_iter().chain([of(x)])).collect())),
        _ => Err(how(e, "Row[{\"a\", \"b\"}] or, with something between, Row[{\"a\", \"b\"}, \", \"]")),
    }
}
fn column(e: &Expr) -> B {
    let (a, mut o) = layout::options(e);
    let usage = "Column[{\"a\", \"b\"}], Column[{\"a\", \"b\"}, Center] or Column[{\"a\", \"b\"}, Left, 1]";
    let [l, rest @ ..] = &a[..] else { return Err(how(e, usage)) };
    if !l.is_list() || rest.len() > 2 { return Err(how(e, usage)) }
    if let Some(s) = rest.first() { o.push(("Alignment".into(), s.clone())) } else if !o.iter().any(|o| o.0 == "Alignment") { o.push(("Alignment".into(), Expr::sym("Left"))) }
    if let Some(d) = rest.get(1) { o.push(("Spacings".into(), Expr::list(vec![Expr::sym("Automatic"), d.clone()]))) }
    // One number stands for the room between the lines here
    for (_, v) in o.iter_mut().filter(|o| o.0 == "Spacings" && !o.1.is_list()) { *v = Expr::list(vec![Expr::sym("Automatic"), v.clone()]) }
    layout::grid("Column", l.args().iter().map(|x| vec![of(x)]).collect(), &o)
}
fn style(e: &Expr) -> B {
    let [x, s @ ..] = e.args() else { return Err(how(e, "Style[\"text\", Red, Bold, 18]")) };
    Ok(Boxes::Look(layout::look(s)?, Box::new(of(x))))
}
fn framed(e: &Expr) -> B {
    let (a, o) = layout::options(e);
    only(e, &o, &["Background", "FrameMargins", "ImageSize", "Alignment", "FrameStyle", "RoundingRadius"])?;
    match &a[..] { [x] => Ok(Boxes::Frame(None, Box::new(of(x)))), _ => Err(how(e, "Framed[x]")) }
}
fn panel(e: &Expr) -> B {
    let (a, o) = layout::options(e);
    only(e, &o, &["Background", "ImageSize", "Alignment", "FrameMargins"])?;
    match &a[..] { [x] => Ok(Boxes::Frame(None, Box::new(of(x)))), [x, t] => Ok(Boxes::Frame(Some(Box::new(of(t))), Box::new(of(x)))), _ => Err(how(e, "Panel[x] or Panel[x, \"title\"]")) }
}
fn labeled(e: &Expr) -> B {
    let (a, o) = layout::options(e);
    only(e, &o, &["Spacings"])?;
    let (x, t, at) = match &a[..] { [x, t] => (x, t, "Bottom"), [x, t, at] => (x, t, at.as_sym().map_or("", |s| s.name())), _ => return Err(how(e, "Labeled[x, \"label\"] or Labeled[x, \"label\", Top]")) };
    Ok(match at {
        "Bottom" => Boxes::Column(vec![of(x), of(t)], Side::Middle),
        "Top" => Boxes::Column(vec![of(t), of(x)], Side::Middle),
        "Left" => Boxes::Row(vec![of(t), of(x)]),
        "Right" => Boxes::Row(vec![of(x), of(t)]),
        _ => return Err("A label can stand at Bottom, Top, Left or Right".into()),
    })
}
fn highlighted(e: &Expr) -> B {
    match e.args() { [x] => Ok(Boxes::Look(Look { marked: true, ..Look::default() }, Box::new(of(x)))), [_, r, ..] => Err(format!("{r} is not supported for Highlighted yet; it is always marked as with a yellow pen")), _ => Err(how(e, "Highlighted[x]")) }
}
fn raised(e: &Expr) -> B {
    let small = |e: &Expr| Box::new(of(e));
    match (e.head_name().unwrap_or(""), e.args()) {
        ("Superscript", [a, b]) => Ok(Boxes::Above(small(a), small(b))),
        ("Subscript", [a, b]) => Ok(Boxes::Below(small(a), small(b))),
        ("Subscript", [a, b @ ..]) if b.len() > 1 => Ok(Boxes::Below(small(a), Box::new(close(b.iter().enumerate().flat_map(|(k, x)| (k > 0).then(|| text(",")).into_iter().chain([of(x)])).collect())))),
        ("Subsuperscript", [a, b, c]) => Ok(Boxes::Above(Box::new(Boxes::Below(small(a), small(b))), small(c))),
        ("Overscript", [a, b]) => Ok(Boxes::Column(vec![Boxes::Look(Look { size: -1, ..Look::default() }, small(b)), of(a)], Side::Middle)),
        ("Underscript", [a, b]) => Ok(Boxes::Column(vec![of(a), Boxes::Look(Look { size: -1, ..Look::default() }, small(b))], Side::Middle)),
        (h, _) => Err(how(e, match h { "Subsuperscript" => "Subsuperscript[x, 1, 2]", "Overscript" => "Overscript[x, \"^\"]", "Underscript" => "Underscript[x, y]", "Subscript" => "Subscript[x, 1]", _ => "Superscript[x, 2]" })),
    }
}
fn hint(e: &Expr) -> B {
    match layout::options(e).0.as_slice() { [x] => Ok(of(x)), [x, t] => Ok(Boxes::Hint(Box::new(of(x)), Box::new(of(t)))), _ => Err(how(e, "Tooltip[x, \"what it is\"]")) }
}
fn tex_form(e: &Expr) -> B {
    match e.args() {
        [x] if x.any(&mut |t| ["Indeterminate", "ComplexInfinity"].iter().any(|n| t.is_sym(n))) => Err("This has no value, as 1/0 has none, so there is no formula to write".into()),
        [x] => Ok(text(&quod_expr::to_tex(x))),
        _ => Err(how(e, "TeXForm[x^2/3]")) }
}
/// "`1` of `2`": the number of the value that stands there, and two marks for the next one.
fn string_form(e: &Expr) -> B {
    let (Some(t), v) = (e.args().first().and_then(Expr::as_str), e.args().get(1..).unwrap_or(&[])) else { return Err(how(e, "StringForm[\"`1` of `2`\", 3, 5]")) };
    let (mut row, mut last) = (vec![], 0usize);
    for (k, p) in t.split('`').enumerate() {
        if k % 2 == 0 {
            if !p.is_empty() { row.push(text(p)) }
            continue;
        }
        last = if p.is_empty() { last + 1 } else { p.parse().map_err(|_| format!("Between two marks ` stands the number of a value, and not {p}"))? };
        row.push(of(last.checked_sub(1).and_then(|k| v.get(k)).ok_or_else(|| format!("There {} here, and the text asks for number {last}", match v.len() { 1 => "is 1 value".to_string(), n => format!("are {n} values") }))?));
    }
    if t.matches('`').count() % 2 == 1 { return Err("The marks ` stand in pairs, around a number or one next to the other".into()) }
    Ok(close(row))
}
fn text_grid(e: &Expr) -> B {
    let (a, o) = layout::options(e);
    let [l] = &a[..] else { return Err(how(e, "TextGrid[{{\"name\", \"age\"}, {\"Tom\", 12}}]")) };
    layout::grid("TextGrid", cells(e, l)?, &o)
}
/// Rows of a table; a plain list is a table with one column.
fn cells(e: &Expr, l: &Expr) -> Result<Vec<Vec<Boxes>>, String> {
    if !l.is_list() || l.is_empty() { return Err(how(e, &format!("{}[{{{{1, 2}}, {{3, 4}}}}]", e.head_name().unwrap_or("TableForm")))) }
    Ok(l.args().iter().map(|r| r.args_of("List").map_or_else(|| vec![of(r)], |r| r.iter().map(of).collect())).collect())
}
fn table(e: &Expr) -> B {
    let (a, mut o) = layout::options(e);
    let [l] = &a[..] else { return Err(how(e, "TableForm[{{1, 2}, {3, 4}}]")) };
    let mut rows = cells(e, l)?;
    let wide = rows.iter().map(Vec::len).max().unwrap_or(0);
    let (mut head, mut stub) = (false, false);
    if let Some(k) = o.iter().position(|o| o.0 == "TableHeadings") {
        let v = o.remove(k).1;
        let count = |n: usize| Some((1..=n).map(|k| Boxes::Of(Expr::from(k as i64))).collect::<Vec<_>>());
        let one = |v: &Expr, n: usize| match v.args_of("List") {
            _ if v.is_sym("Automatic") => Ok(count(n)),
            _ if v.is_sym("None") => Ok(None),
            Some(l) if l.len() <= n => Ok(Some(l.iter().map(of).collect())),
            Some(l) => Err(format!("There are {} headings for {n} {}", l.len(), if n == 1 { "place" } else { "places" })),
            None => Err(format!("TableHeadings can be Automatic, None or {{{{\"row 1\", \"row 2\"}}, {{\"column 1\", \"column 2\"}}}}, and not {v}")),
        };
        let (r, c) = match v.args_of("List") {
            Some([r]) => (one(r, rows.len())?, None),
            Some([r, c]) => (one(r, rows.len())?, one(c, wide)?),
            _ => (one(&v, rows.len())?, one(&v, wide)?),
        };
        (head, stub) = (c.is_some(), r.is_some());
        if let Some(c) = c { rows.insert(0, c) }
        if let Some(r) = r {
            let corner = head.then(|| text(""));
            let names: Vec<Boxes> = corner.into_iter().chain(r).chain(std::iter::repeat(text(""))).take(rows.len()).collect();
            for (row, n) in rows.iter_mut().zip(names) { row.insert(0, n) }
        }
    }
    let mut b = layout::grid("TableForm", rows, &o)?;
    if let Boxes::Grid(g) = &mut b { (g.head, g.stub) = (head, stub) }
    Ok(b)
}
fn matrix(e: &Expr) -> B {
    let (a, o) = layout::options(e);
    let [l] = &a[..] else { return Err(how(e, "MatrixForm[{{1, 2}, {3, 4}}]")) };
    let mut o = o;
    if !o.iter().any(|o| o.0 == "Alignment" || o.0 == "TableAlignments") { o.push(("Alignment".into(), Expr::sym("Center"))) }
    if o.iter().any(|o| o.0 == "TableHeadings") { return Err("MatrixForm has no headings; TableForm has".into()) }
    Ok(Boxes::Fence('(', Box::new(layout::grid("MatrixForm", cells(e, l)?, &o)?), ')'))
}
fn number(e: &Expr) -> B {
    let (x, f) = number::Form::read(e)?;
    Ok(f.show(&x))
}
fn multicolumn(e: &Expr) -> B {
    let (a, o) = layout::options(e);
    let said = || how(e, "Multicolumn[{1, 2, 3, 4, 5, 6}, 3]");
    let (l, n) = match &a[..] { [l] => (l, 2), [l, n] => (l, n.as_i64().filter(|n| (1..=100).contains(n)).ok_or_else(said)? as usize), _ => return Err(said()) };
    let v = l.args_of("List").filter(|v| !v.is_empty()).ok_or_else(said)?;
    // Down the first column, then down the next
    let high = v.len().div_ceil(n);
    layout::grid("Multicolumn", (0..high).map(|r| (0..n).filter_map(|c| v.get(c * high + r)).map(of).collect()).collect(), &o)
}

// ---------- in words ----------
/// `tea 3, coffee 7`, `1 2 3; 4 5 6` or `{{1, 2}, {3, 4}}`: at least two rows, and all of one length.
fn read_rows(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.starts_with('{') || t.starts_with("[[") {
        return quod_expr::parse(&t.replace('[', "{").replace(']', "}")).ok().filter(is_rows);
    }
    let cell = |c: &str| -> Option<Expr> {
        let c = c.trim();
        if c.is_empty() || c.contains(['[', '{', '"', '=', '?']) { return None }
        Some(quod_area::unit::exact(c).unwrap_or_else(|| Expr::str(c)))
    };
    // With semicolons the rows are told apart, without them each row is a name and its number
    let v: Vec<Expr> = if t.contains(';') {
        t.split(';').map(|r| Some(Expr::list(if r.contains(',') { r.split(',').map(cell).collect::<Option<Vec<_>>>()? } else { r.split_whitespace().map(cell).collect::<Option<Vec<_>>>()? }))).collect::<Option<_>>()?
    } else {
        t.replace(", and ", ", ").replace(" and ", ", ").split(',').map(|r| {
            let (name, n) = r.trim().rsplit_once([' ', ':', '='])?;
            let name = name.trim_end_matches([' ', ':', '=']);
            Some(Expr::list(vec![cell(name).filter(|n| n.as_str().is_some())?, quod_area::unit::exact(n)?]))
        }).collect::<Option<_>>()?
    };
    Some(Expr::list(v)).filter(is_rows)
}
/// `tea, 3; coffee, 7`
fn said_rows(e: &Expr) -> String {
    let cell = |c: &Expr| c.as_str().map(String::from).or_else(|| number::commas(c).map(|t| t.replace(',', ""))).unwrap_or_else(|| c.to_string());
    e.args().iter().map(|r| r.args().iter().map(cell).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join("; ")
}
fn is_rows(e: &Expr) -> bool {
    let n = e.args_of("List").and_then(|l| l.first()?.args_of("List")).map_or(0, <[Expr]>::len);
    n > 0 && e.len() > 1 && e.args().iter().all(|r| r.args_of("List").is_some_and(|r| r.len() == n))
}
fn as_table(cx: &mut Cx, a: &[Expr]) -> R {
    // A first row of words above rows with numbers names the columns
    let row = |k: usize| a[0].args()[k].args();
    let named = a[0].len() > 2 && row(0).iter().all(|c| c.as_str().is_some()) && (1..a[0].len()).any(|k| row(k).iter().any(|c| c.as_str().is_none()));
    cx.spend(a[0].size() as u64)?;
    if !named { return Ok(Out::Done(Expr::call("TableForm", vec![a[0].clone()]))) }
    let heads = Expr::call("Rule", vec![Expr::sym("TableHeadings"), Expr::list(vec![Expr::sym("None"), a[0].args()[0].clone()])]);
    Ok(Out::Done(Expr::call("TableForm", vec![Expr::list(a[0].args()[1..].to_vec()), heads])))
}
fn commas(cx: &mut Cx, a: &[Expr]) -> R {
    match number::commas(&a[0]) {
        Some(t) => Ok(Out::Done(Expr::str(t))),
        None => cx.refuse(No::Input, "This number has no decimal that ends. Say how many places it should have: 2.35 with commas"),
    }
}
/// Three digits, and further to the left always two.
fn indian(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = number::commas(&a[0]) else { return commas(cx, a) };
    let t = t.replace(',', "");
    let (sign, d) = t.strip_prefix('-').map_or(("", &t[..]), |d| ("-", d));
    let (w, f) = d.split_once('.').map_or((d, String::new()), |(w, f)| (w, format!(".{f}")));
    let mut o = String::new();
    for (k, c) in w.chars().enumerate() {
        let after = w.len() - k;
        if k > 0 && (after == 3 || after > 3 && after % 2 == 1) { o.push(',') }
        o.push(c);
    }
    Ok(Out::Done(Expr::str(format!("{sign}{o}{f}"))))
}
/// As ISO 80000-1 has it: groups of three with a space, also behind the point.
fn spaced(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = number::commas(&a[0]) else { return commas(cx, a) };
    let (w, f) = t.split_once('.').map_or((&t[..], ""), |(w, f)| (w, f));
    let f = f.as_bytes().chunks(3).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join(" ");
    Ok(Out::Done(Expr::str(format!("{}{}{f}", w.replace(',', " "), if f.is_empty() { "" } else { "." }))))
}
fn zeros(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, want) = (a[0].to_string(), a[1].as_i64().filter(|d| (1..=1000).contains(d)));
    let Some(want) = want else { return cx.refuse(No::Input, "A number can be written with 1 to 1000 digits") };
    let (sign, d) = n.strip_prefix('-').map_or(("", &n[..]), |d| ("-", d));
    if d.len() > want as usize { return cx.refuse(No::Input, say!("{n} has {k} digits already", n = a[0], k = d.len() as i64)) }
    Ok(Out::Done(Expr::str(format!("{sign}{}{d}", "0".repeat(want as usize - d.len())))))
}

const PY: &str = "Python 3.11 format, whose results are in the examples";
/// The text of a number that has a way to write it; a power of ten as it can be typed.
fn number_text(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1000)?;
    let (x, form) = match number::Form::read(&a[0]) { Ok(f) => f, Err(m) => return cx.refuse(No::Input, say!("{m}", m)) };
    match form.write(&x) {
        Some((t, None)) => Ok(Out::Done(Expr::str(t))),
        Some((t, Some(k))) => Ok(Out::Done(Expr::str(format!("{t}*^{k}")))),
        None => cx.refuse(No::Unsupported, say!("{x} is no number, and only numbers are written in this way as a text", x)),
    }
}
macro_rules! layout {
    ($name:literal, $usage:literal, $f:ident, $($s:literal),+) => { Entry::layout($name, $usage, |e| $f(e).ok()).why(|e| $f(e).err()).samples(&[$(($s, $s)),+]) };
}
pub const AREA: Area = Area::new("layout", "How things are shown", &[
    layout!("Row", "values side by side, with nothing or a given text between", row, "Row[{\"x\", 2}]", "Row[{1, 2, 3}, \", \"]"),
    layout!("Column", "values one below the other", column, "Column[{1, \"two\", 3}]", "Column[{1, \"two\"}, Center]"),
    layout!("Style", "a value in a colour, a size, bold or italic", style, "Style[\"Note\", Red, Bold]", "Style[x, 18]"),
    layout!("Framed", "a value with a line around it", framed, "Framed[x^2]"),
    layout!("Panel", "a value in a box, perhaps with a title", panel, "Panel[5]", "Panel[{1, 2}, \"numbers\"]"),
    layout!("Labeled", "a value with a label below, above or beside it", labeled, "Labeled[5, \"apples\"]", "Labeled[5, \"apples\", Left]"),
    layout!("Highlighted", "a value marked as with a yellow pen", highlighted, "Highlighted[7]"),
    layout!("Superscript", "something small above the end of something", raised, "Superscript[\"m\", 2]"),
    layout!("Subscript", "something small below the end of something", raised, "Subscript[\"x\", 1]", "Subscript[\"a\", 1, 2]"),
    layout!("Subsuperscript", "something small below and above the end of something", raised, "Subsuperscript[\"x\", 1, 2]"),
    layout!("Overscript", "something small above something", raised, "Overscript[\"x\", \"→\"]"),
    layout!("Underscript", "something small below something", raised, "Underscript[\"max\", \"x\"]"),
    layout!("TableForm", "a list of rows as a table, with headings if there are any", table, "TableForm[{{1, 2}, {3, 4}}]", "TableForm[{{1, 2}, {3, 4}}, TableHeadings -> {{\"a\", \"b\"}, {\"x\", \"y\"}}]"),
    layout!("MatrixForm", "a list of rows between tall brackets", matrix, "MatrixForm[{{1, 2}, {3, 4}}]", "MatrixForm[{1, x}]"),
    layout!("Multicolumn", "a list in several columns", multicolumn, "Multicolumn[{1, 2, 3, 4, 5}, 2]"),
    layout!("NumberForm", "a number with so many digits, or so many places after the point", number, "NumberForm[3.14159, 3]", "NumberForm[2.5, {5, 2}]", "NumberForm[1234567, DigitBlock -> 3]"),
    layout!("ScientificForm", "a number with one digit before the point and a power of ten", number, "ScientificForm[12345.678, 3]"),
    layout!("EngineeringForm", "a number with a power of a thousand", number, "EngineeringForm[12345.678, 4]"),
    layout!("DecimalForm", "a number without a power of ten", number, "DecimalForm[0.0000012, 2]"),
    layout!("PercentForm", "a part of a whole in percent", number, "PercentForm[0.256]", "PercentForm[1/3, 3]"),
    layout!("PaddedForm", "a number with room for so many digits, so that a column of them lines up", number, "PaddedForm[2.5, {6, 2}]"),
    layout!("AccountingForm", "a number with brackets around it if it is below 0", number, "AccountingForm[-1234.5]"),
    layout!("StringForm", "a text with values in the places that `1`, `2` or `` mark", string_form, "StringForm[\"`1` of `2`\", 3, 5]", "StringForm[\"x = ``\", 7]"),
    layout!("TextGrid", "texts in rows and columns", text_grid, "TextGrid[{{\"name\", \"age\"}, {\"Tom\", 12}}]"),
    layout!("Tooltip", "a value with a label that appears when somebody points at it", hint, "Tooltip[5, \"apples\"]"),
    layout!("TeXForm", "a formula as LaTeX writes it", tex_form, "TeXForm[x^2/3]"),
    Entry::kind("NumberLayout", "a number with a way to write it, such as NumberForm[x, 3]", |e| e.head_name().is_some_and(|h| number::FORMS.contains(&h))).samples(&[("NumberForm[3.14159, 3]", "NumberForm[3.14159, 3]")]),
    Entry::run("NumberText[form: NumberLayout] -> Text", "the text of a number that is written with so many digits or places; ToString uses it", Exact, number_text).cite("Python 3 documentation, format() and decimal")
        .examples(&[("ToString[NumberForm[3.14159, {3, 2}]]", "\"3.14\""), ("ToString[PercentForm[0.256]]", "\"25.6%\""), ("ToString[ScientificForm[12345.678, 3]]", "\"1.23*^4\""), ("StringJoin[ToString[NumberForm[1234567, DigitBlock -> 3]], \" people\"]", "\"1,234,567 people\""), ("ToString[NumberForm[x, 3]]", "refused no number")]),
    // ---------- in words ----------
    Entry::kind("TableRows", "rows of a table, all of one length", is_rows).read(read_rows).said(said_rows)
        .samples(&[("{{1, 2}, {3, 4}}", "{{1, 2}, {3, 4}}"), ("tea 3, coffee 7", "{{\"tea\", 3}, {\"coffee\", 7}}"), ("1 2 3; 4 5 6", "{{1, 2, 3}, {4, 5, 6}}")]),
    Entry::run("ShownAsTable[rows: TableRows] -> TableForm", "rows as a table; a first row of words names the columns", Exact, as_table)
        .cite("the call that it gives is in the examples")
        .ask(&["(show|write|display|print|put|give) {rows} (as|in) [a] (table|grid)", "table {rows}", "{rows} as [a] table", "(make|create|draw|build) [me] [a] table (of|from|with|for|out of) {rows}", "table (of|from|with) {rows}"])
        .examples(&[("show {{1, 2}, {3, 4}} as a table", "TableForm[{{1, 2}, {3, 4}}]"), ("table of tea 3, coffee 7", "TableForm[{{\"tea\", 3}, {\"coffee\", 7}}]"), ("make a table from name, age; Tom, 12; Ann, 14", "TableForm[{{\"Tom\", 12}, {\"Ann\", 14}}, TableHeadings -> {None, {\"name\", \"age\"}}]"), ("1 2 3; 4 5 6 as a table", "TableForm[{{1, 2, 3}, {4, 5, 6}}]")]),
    Entry::means("ShownAsMatrix[rows: TableRows] -> MatrixForm", "rows between tall brackets", "MatrixForm[rows]")
        .ask(&["(show|write|display|print) {rows} as [a] matrix", "(show|write|display|print) {rows} in matrix form", "{rows} (as a matrix|in matrix form)", "matrix form of {rows}"]).examples(&[("{{1, 2}, {3, 4}} in matrix form", "MatrixForm[{{1, 2}, {3, 4}}]")]),
    Entry::means("FormulaInTeX[f: Formula] -> TeXForm", "a formula as LaTeX writes it, to put between dollar signs", "TeXForm[f]")
        .ask(&["[the] (latex|tex) (of|for|code of|code for|form of|source of) {f}", "{f} (in|as|to|into) (latex|tex|latex code|tex code)", "(write|convert|show|give|put|turn|print) [me] {f} (in|as|to|into) (latex|tex|latex code|tex code)"])
        .examples(&[("latex of x^2/3", "TeXForm[x^2/3]"), ("sqrt(x + 1) in latex", "TeXForm[Sqrt[x + 1]]")]),
    Entry::run("DigitGroups[x: Number] -> Text", "all digits of a number in groups of three, with commas between", Exact, commas).cite(PY)
        .ask(&["{x} with commas", "[the] number {x} with commas", "{x} with (thousand|thousands|) (comma|separators|separator)", "{x} with (thousand|thousands) commas", "(write|show|format|print|put|give) {x} with (thousand|thousands|) (commas|comma|separators|separator)", "(add|put) [the] commas (to|in|into) {x}", "{x} in groups of (three|3) [digits]", "{x} (comma separated|separated by commas|with digit grouping|commas)"])
        .examples(&[("1234567 with commas", "\"1,234,567\""), ("write 1234567.891 with commas", "\"1,234,567.891\""), ("add commas to 1000", "\"1,000\""), ("-9876543210 with thousands separators", "\"-9,876,543,210\""), ("DigitGroups[999]", "\"999\""), ("DigitGroups[1/3]", "refused no decimal that ends")]),
    Entry::run("SpacedDigits[x: Number] -> Text", "all digits of a number in groups of three, with spaces between", Exact, spaced).cite("ISO 80000-1:2022, 7.3.1; The International System of Units, 9th edition, 5.4.4")
        .ask(&["{x} (with|using) (spaces|a space) (as|for) [the] (thousands|thousand|digit|) (separator|separators)", "{x} with (spaces|spaces between thousands|spaces every three digits|spaces every 3 digits)", "(write|show|format|print) {x} with (spaces|spaces between thousands|spaces every three digits|spaces every 3 digits)", "{x} in groups of three with spaces"])
        .examples(&[("1000000 with spaces as thousands separator", "\"1 000 000\""), ("SpacedDigits[-1234567.89125]", "\"-1 234 567.891 25\""), ("SpacedDigits[999]", "\"999\""), ("SpacedDigits[1/3]", "refused no decimal that ends")]),
    Entry::run("IndianDigitGroups[x: Number] -> Text", "a number with commas as in India: three digits, then always two", Exact, indian).cite("CLDR, number patterns of the locale en-IN, #,##,##0.###")
        .ask(&["{x} (with|in) (indian|lakh|lakhs and crores) (commas|comma|separators|format|number format|style)", "(write|show|format|print|put) {x} (with|in) (indian|lakh) (commas|separators|format|number format|style)"])
        .examples(&[("write 1234567 with Indian separators", "\"12,34,567\""), ("IndianDigitGroups[-100000]", "\"-1,00,000\""), ("IndianDigitGroups[123456789.25]", "\"12,34,56,789.25\""), ("IndianDigitGroups[999]", "\"999\"")]),
    Entry::run("LeadingZeros[n: Integer, digits: Integer] -> Text", "a whole number with zeros in front, so that it has so many digits", Exact, zeros).cite(PY)
        .ask(&["{n} with leading zeros to {digits} digits", "{n} (as|with|in) {digits} digits with leading zeros", "pad {n} (to|with zeros to) {digits} digits", "{n} padded to {digits} digits", "(write|display|show|print|put) {n} (as|with|in|to) {digits} digits with leading zeros", "(write|display|show|print|put) {n} with leading zeros (to|for|and|in) {digits} digits", "{n} (to|with) {digits} digits (with|and) leading zeros", "zero pad {n} to {digits} digits", "pad {n} with (leading zeros|zeros) to {digits} digits", "{n} padded with zeros to {digits} digits"])
        .examples(&[("7 with leading zeros to 3 digits", "\"007\""), ("pad 42 to 5 digits", "\"00042\""), ("display 5 with leading zeros to 3 digits", "\"005\""), ("LeadingZeros[-7, 3]", "\"-007\""), ("LeadingZeros[1234, 3]", "refused 4 digits already"), ("LeadingZeros[7, 0]", "refused 1 to 1000")]),
    // ---------- not yet ----------
    Entry::planned("Item[x: Any] -> Layout", "a cell of a grid with a look of its own"),
    Entry::planned("Pane[x: Any, size: Any] -> Layout", "a value in a window of a given size that can be moved"),
    Entry::planned("Rotate[x: Any, angle: Any] -> Layout", "a value turned by an angle"),
    Entry::planned("Magnify[x: Any, times: Number] -> Layout", "a value shown larger"),
    Entry::planned("Spacer[width: Number] -> Layout", "an empty place of a given width"),
    Entry::planned("Invisible[x: Any] -> Layout", "the room that a value would take, left empty"),
]);
