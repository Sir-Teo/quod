//! Values that arrange others: a grid, a row, something in bold or in a frame. Such a value is a call of its own name and is
//! saved and printed as that. Its author says with one function how it is built of [`Boxes`]; the page, the notebook and the
//! terminal draw these, and nothing else. Text goes in as it is: the one drawing escapes it, so no author ever does.
//!
//! ```ignore
//! Entry::layout("Grid", "values in rows and columns", grid)
//! fn grid(e: &Expr) -> Option<Boxes> { /* None: this call is no such layout */ }
//! ```
//!
//! [`look`] and [`grid`] read the styles and options that people type, `Red`, `Bold`, `Frame -> All`, for every author alike.
//! What they do not know they refuse by its name: `Entry::layout(...).why(...)` puts that sentence on the page.
//!
//! A layout is a way of showing things, and nothing can be calculated with one. The program refuses `Grid[...] + 1` with a
//! sentence for every kind made in this way; the author writes nothing for it.
use crate::draw::num;
use quod_expr::Expr;

#[derive(Clone, Debug, PartialEq)]
pub enum Boxes {
    /// A value as an answer would show it: a formula, a quantity, a table, a picture, a chart or another layout. Text appears
    /// without its quotes.
    Of(Expr),
    Text(String),
    /// Side by side.
    Row(Vec<Boxes>),
    /// One below the other.
    Column(Vec<Boxes>, Side),
    Grid(Grid),
    Look(Look, Box<Boxes>),
    /// With a line around it, and a title in the line.
    Frame(Option<Box<Boxes>>, Box<Boxes>),
    /// The second is written small, above or below the end of the first.
    Above(Box<Boxes>, Box<Boxes>),
    Below(Box<Boxes>, Box<Boxes>),
    /// Between two brackets as tall as it is: `(`, `[`, `{`, `|`, or `' '` for none.
    Fence(char, Box<Boxes>, char),
    /// The second appears when somebody points at the first; in a terminal it stands behind it.
    Hint(Box<Boxes>, Box<Boxes>),
    /// The place of an input that moves this letter: the letter, what it is called, and what it is now. Where nothing can move,
    /// the last two are read.
    Input(String, String, String),
    /// A button, with its number among those of the whole; without one it does nothing here.
    Press(Option<usize>, Box<Boxes>),
    /// Titles that open what stands under them; the number says which one is open at the start.
    Folds(Vec<(Boxes, Boxes)>, Option<usize>),
    /// A text that opens an address: [`address`] says which are allowed.
    Link(Box<Boxes>, String),
    /// How much of something is done, from 0 to 1.
    Bar(f64),
}
/// May a link lead there? Only to pages and to a mail: an address can also be a program.
pub fn address(t: &str) -> bool {
    let l = t.to_ascii_lowercase();
    ["https://", "http://", "mailto:"].iter().any(|p| l.starts_with(p) && l.len() > p.len()) && !t.contains(|c: char| c.is_whitespace() || c.is_control() || "\"<>\\".contains(c))
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Side {
    #[default]
    Left,
    Middle,
    Right,
    /// Numbers right, the rest left: what a table wants.
    ByKind,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    /// Rows may have different lengths; what is not there stays empty.
    pub rows: Vec<Vec<Boxes>>,
    /// For each column; the last one counts for all that follow.
    pub sides: Vec<Side>,
    /// The first row, or the first column, says what the others are.
    pub head: bool,
    pub stub: bool,
    /// Lines between the cells and around them.
    pub lines: bool,
    /// Room between columns and between rows, in steps from 0, none, to 4; the usual is 2.
    pub gaps: [u8; 2],
}
impl Default for Grid {
    fn default() -> Grid {
        Grid { rows: vec![], sides: vec![], head: false, stub: false, lines: false, gaps: [2; 2] }
    }
}
impl Grid {
    pub fn of(rows: Vec<Vec<Boxes>>) -> Grid {
        Grid { rows, sides: vec![Side::ByKind], ..Grid::default() }
    }
}
/// How something is written. What is not set stays as it is around it.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Look {
    pub bold: bool,
    pub italic: bool,
    pub mono: bool,
    pub under: bool,
    /// As with a marker pen.
    pub marked: bool,
    /// One of [`crate::draw::COLOURS`], or `""`. They fit a light and a dark page; others do not.
    pub colour: &'static str,
    /// Steps of size: from -2, small, to 4, a title.
    pub size: i8,
}
/// The colour with this name, for authors that take it from a person.
pub fn colour(name: &str) -> Option<&'static str> {
    crate::draw::COLOURS.iter().find(|c| **c == name).copied()
}

// ---------- what people type ----------
/// The colours of the language that are readable on a light and on a dark page. The rest are refused by name.
const NAMES: &[(&str, &str)] = &[("Black", "ink"), ("White", "ground"), ("Gray", "dim"), ("LightGray", "faint"), ("Blue", "series1"), ("Orange", "series2"), ("Cyan", "series3"), ("Yellow", "series4"), ("Pink", "series5"), ("Magenta", "series5"), ("Green", "series6"), ("Purple", "series7"), ("Red", "series8")];
fn colour_of(e: &Expr) -> Option<&'static str> {
    let n = e.as_sym()?;
    NAMES.iter().find(|c| c.0 == n.name()).map(|c| c.1)
}
/// Letters have steps of size, each a quarter larger than the one before, so that they fit the page around them.
fn step(points: f64) -> i8 {
    ((points / 12.0).ln() / 1.25f64.ln()).round().clamp(-2.0, 4.0) as i8
}
/// `Red`, `Bold`, `18`, `FontColor -> Red`, `"Title"`, one after the other.
pub fn look(styles: &[Expr]) -> Result<Look, String> {
    let mut l = Look::default();
    for s in styles {
        let rule = s.args_of("Rule").filter(|r| r.len() == 2);
        let (key, v) = rule.map_or(("", s), |r| (r[0].as_sym().map_or("?", |s| s.name()), &r[1]));
        let word = v.as_sym().map(|s| s.name()).or(v.as_str()).unwrap_or("");
        match (key, word) {
            ("" | "FontColor", _) if v.as_str().is_none() && colour_of(v).is_some() => l.colour = colour_of(v).unwrap_or(""),
            ("" | "FontWeight", "Bold") => l.bold = true,
            ("FontWeight", "Plain") => l.bold = false,
            ("" | "FontSlant", "Italic") => l.italic = true,
            ("FontSlant", "Plain") => l.italic = false,
            ("", "Plain") => (l.bold, l.italic, l.under) = (false, false, false),
            ("", "Underlined") => l.under = true,
            ("" | "FontSize", "Tiny") => l.size = -2,
            ("" | "FontSize", "Small" | "Smaller") => l.size = -1,
            ("" | "FontSize", "Medium") => l.size = 0,
            ("" | "FontSize", "Larger") => l.size = 1,
            ("" | "FontSize", "Large") => l.size = 2,
            ("" | "FontSize", _) if num(v).is_some_and(|n| n > 0.0) => l.size = step(num(v).unwrap_or(12.0)),
            ("FontFamily", "Courier" | "Courier New" | "Monospace" | "Consolas" | "Menlo") => l.mono = true,
            ("", "Code" | "Input" | "Program") => l.mono = true,
            ("", "Title") => (l.size, l.bold) = (4, true),
            ("", "Subtitle") => l.size = 2,
            ("", "Section") => (l.size, l.bold) = (3, true),
            ("", "Subsection") => (l.size, l.bold) = (2, true),
            ("", "Subsubsection") => (l.size, l.bold) = (1, true),
            ("", "Text") => {}
            ("Background", "None") => {}
            // One pale ground, as of a marker pen, is right on a light and on a dark page
            ("Background", "Yellow" | "LightYellow") => l.marked = true,
            ("Background", _) => return Err(format!("The background can be Yellow, as of a marker pen, and not {v} yet")),
            ("FontFamily", _) => return Err(format!("The letters are those of the page; FontFamily can only be \"Courier\", for letters of equal width, and not {v}")),
            ("" | "FontColor" | "FontSize" | "FontWeight" | "FontSlant", _) => return Err(format!("{s} is no style that is known here. These are: {}; Bold, Italic, Underlined; a size such as 18 or Large; \"Title\", \"Section\", \"Text\", \"Code\"", NAMES.iter().map(|c| c.0).collect::<Vec<_>>().join(", "))),
            _ => return Err(format!("The style {key} is not supported yet. These are: FontColor, FontSize, FontWeight, FontSlant, FontFamily, Background")),
        }
    }
    Ok(l)
}
/// The arguments before the first option, and the options. A list of options counts as they would without it.
pub fn options(e: &Expr) -> (Vec<Expr>, Vec<(String, Expr)>) {
    let rule = |x: &Expr| x.args_of("Rule").filter(|r| r.len() == 2).and_then(|r| Some((r[0].as_sym().map(|s| s.name().to_string()).or(r[0].as_str().map(String::from))?, r[1].clone())));
    let a = e.args();
    let n = a.iter().rposition(|x| rule(x).is_none()).map_or(0, |k| k + 1).max(1.min(a.len()));
    (a[..n].to_vec(), a[n..].iter().filter_map(rule).collect())
}
/// `Left`, `Center`, `Right`, `"."`, as a side of a column.
pub fn side(e: &Expr) -> Option<Side> {
    Some(match e.as_sym().map(|s| s.name()).or(e.as_str())? { "Left" => Side::Left, "Center" => Side::Middle, "Right" | "." => Side::Right, "Automatic" => Side::ByKind, _ => return None })
}
/// Room in ems, as Spacings has it, in steps.
fn gap(e: &Expr) -> Option<u8> {
    if e.is_sym("Automatic") { return Some(2) }
    if e.is_sym("None") { return Some(0) }
    num(e).filter(|n| *n >= 0.0).map(|n| if n == 0.0 { 0 } else if n < 0.75 { 1 } else if n < 1.75 { 2 } else if n < 3.0 { 3 } else { 4 })
}
/// Rows with what people say about them: `{Alignment -> Left, Frame -> All, Spacings -> 2}`. `name` is what the page calls it.
pub fn grid(name: &str, rows: Vec<Vec<Boxes>>, options: &[(String, Expr)]) -> Result<Boxes, String> {
    let mut g = Grid::of(rows);
    let (mut frame, mut style) = (false, Look::default());
    for (k, v) in options {
        let is = |w: &[&str]| w.iter().any(|w| v.is_sym(w));
        let not = |can: &str| format!("{k} can be {can} in {name}, and not {v} yet");
        match k.as_str() {
            "Frame" if is(&["All"]) => g.lines = true,
            "Frame" if is(&["True"]) => frame = true,
            "Frame" if is(&["False", "None", "Automatic"]) => {}
            "Frame" => return Err(not("All, True or None")),
            "Dividers" if is(&["All"]) || v.args_of("List").is_some_and(|l| l.len() == 2 && l.iter().all(|x| x.is_sym("All"))) => g.lines = true,
            "Dividers" if is(&["None", "False", "Automatic"]) => {}
            "Dividers" => return Err(not("All or None")),
            "Alignment" | "TableAlignments" => {
                let sides = |l: &[Expr]| l.iter().map(side).collect::<Option<Vec<_>>>().filter(|v| !v.is_empty());
                let upright = |e: &Expr| e.is_sym("Center") || e.is_sym("Baseline") || e.is_sym("Automatic");
                g.sides = match v.args_of("List") {
                    None => side(v).map(|s| vec![s]),
                    // For each column in a list of its own, or first for the columns and then up and down
                    Some([l]) | Some([l, _]) if l.is_list() && v.args().get(1).is_none_or(upright) => sides(l.args()),
                    Some([h, u]) if upright(u) => side(h).map(|s| vec![s]),
                    Some(l) if name == "TableForm" => sides(l),
                    _ => None,
                }.ok_or_else(|| not("Left, Center or Right, or {{Left, Right}} with one for each column,"))?
            }
            "Spacings" | "TableSpacing" => {
                let said = || not("a number, or {between columns, between rows}");
                let pair = match v.args_of("List") { Some([a, b]) => [a.clone(), b.clone()], Some([a]) => [a.clone(), Expr::sym("Automatic")], Some(_) => return Err(said()), None => [v.clone(), Expr::sym("Automatic")] };
                // TableSpacing begins with the rows
                let [x, y] = if k == "TableSpacing" { [&pair[1], &pair[0]] } else { [&pair[0], &pair[1]] };
                g.gaps = [gap(x).ok_or_else(said)?, gap(y).ok_or_else(said)?];
            }
            "BaseStyle" | "ItemStyle" => style = look(v.args_of("List").or(v.args_of("Directive")).unwrap_or(std::slice::from_ref(v)))?,
            "Background" | "ItemSize" if is(&["None", "Automatic"]) => {}
            _ => return Err(format!("The option {k} of {name} is not supported yet. These are: Alignment, BaseStyle, Dividers, Frame, ItemStyle, Spacings")),
        }
    }
    let mut b = Boxes::Grid(g);
    if style != Look::default() { b = Boxes::Look(style, Box::new(b)) }
    if frame { b = Boxes::Frame(None, Box::new(b)) }
    Ok(b)
}
