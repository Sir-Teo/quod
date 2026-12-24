//! Values that arrange others: a grid, a row, something in bold or in a frame. Such a value is a call of its own name and is
//! saved and printed as that. Its author says with one function how it is built of [`Boxes`]; the page, the notebook and the
//! terminal draw these, and nothing else. Text goes in as it is: the one drawing escapes it, so no author ever does.
//!
//! ```ignore
//! Entry::layout("Grid", "values in rows and columns", grid)
//! fn grid(e: &Expr) -> Option<Boxes> { /* None: this call is no such layout */ }
//! ```
//!
//! A layout is a way of showing things, and nothing can be calculated with one. The program refuses `Grid[...] + 1` with a
//! sentence for every kind made in this way; the author writes nothing for it.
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
#[derive(Clone, Default, Debug, PartialEq)]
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
    /// One of [`crate::draw::COLOURS`], or `""`. They fit a light and a dark page; others do not.
    pub colour: &'static str,
    /// Steps of size: from -2, small, to 4, a title.
    pub size: i8,
}
/// The colour with this name, for authors that take it from a person.
pub fn colour(name: &str) -> Option<&'static str> {
    crate::draw::COLOURS.iter().find(|c| **c == name).copied()
}
