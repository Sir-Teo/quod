//! Pictures of mathematics that don't lie.
//!
//! `draw` turns Wolfram-style input into a [`Scene`]: data, not pixels. A scene can be written
//! as a static SVG (`Scene::svg`) or as JSON for the viewers in `web/` (`Scene::json`), and says
//! how far it can be trusted (`Scene::status`). Curves are drawn from interval arithmetic, so a
//! pole is a gap, a spike isn't missed, and what couldn't be settled is hatched.
//!
//! ```
//! use quod_graphics::{draw, Request};
//! let e = quod_expr::parse("Plot[Tan[x], {x, -5, 5}]").unwrap();
//! let s = draw(&e, &Request::default()).unwrap();
//! assert!(s.svg(&Default::default()).starts_with("<svg"));
//! ```
#![forbid(unsafe_code)]
mod chart;
pub mod color;
mod complex;
pub mod curve;
pub mod data;
mod charts;
mod draw;
pub mod field;
pub mod implicit;
pub mod iv;
pub mod mesh;
pub mod plot;
mod options;
mod paint;
mod place;
pub mod png;
pub mod prog;
pub mod scene;
mod sets;
mod soft;
pub mod study;
pub mod svg;
mod terrain;
pub mod ticks;

pub use draw::{controls, draw, is_graphic, overview, plottable, Request};
pub use options::known;
pub use prog::{Ext, Help, Points};
pub use scene::{Feature, Grade, Kind, Scene, Status, View};
pub use svg::{Options, Theme};
