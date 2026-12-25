//! A document of text, mathematics and code as data, without anything that runs it: the cells, the .quod file, the files of
//! other programs, and the inputs that a reader can move. The notebook (quod-notebook) runs documents, and the area
//! `documents` has them as values of the language.
//!
//! - [`parse`] and [`write`]: the .quod format, readable and easy to compare (`format`)
//! - [`import()`]: Mathematica .nb, .wl and .m, Jupyter .ipynb, Markdown, and Quod's own HTML
//! - [`export`]: Markdown, LaTeX, .ipynb, HTML, .wl
//! - [`live`]: sliders, menus, fields and buttons inside an expression
#![forbid(unsafe_code)]
pub mod code;
pub mod export;
pub mod format;
pub mod import;
pub mod json;
pub mod live;
pub mod mathematica;
pub mod model;
pub mod typeset;

pub use format::{attach_outputs, parse, parse_with_notes, write, write_outputs, Outputs};
pub use import::{import, Imported, Source};
pub use model::{Cell, Graph, Kind, Mode, Notebook, Output};
