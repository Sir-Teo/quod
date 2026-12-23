//! Quod's notebook: text, mathematics and live code in one plain-text document.
//!
//! - [`parse`] and [`write`]: the .quod format, readable and easy to compare (`format`)
//! - [`Session`]: re-runs exactly what a change affects, on any [`Evaluator`] (`session`)
//! - [`import`]: Mathematica .nb, .wl and .m, Jupyter .ipynb, Markdown, and Quod's own HTML
//! - [`export`]: Markdown, LaTeX, .ipynb, HTML, .wl
//! - [`pack`]: one HTML file that carries the notebook, its editor and the engine
//!
//! No threads, files or clocks: everything here also runs in a browser.
#![deny(unsafe_code)]
pub mod analyse;
pub mod builtins;
pub mod code;
#[cfg(feature = "engine")]
pub mod engine;
pub mod export;
pub mod format;
mod guard;
pub mod host;
#[cfg(feature = "host")]
mod wire;
pub mod import;
pub mod json;
pub mod mathematica;
pub mod model;
pub mod pack;
pub mod session;
pub mod typeset;

pub use format::{attach_outputs, parse, parse_with_notes, write, write_outputs, Outputs};
pub use import::{import, Imported, Source};
pub use model::{Cell, Graph, Kind, Mode, Notebook, Output};
pub use session::{Action, Edit, Evaluator, Reply, Session, Status};
