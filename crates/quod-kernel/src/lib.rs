//! Quod's kernel: evaluation, definitions, conditions, evidence, the function table and the result record.
//!
//! ```
//! let mut k = quod_kernel::session();
//! let r = k.input("x/x").unwrap();
//! assert_eq!(r.show(), "1\n  valid when  x != 0");
//! ```
#![forbid(unsafe_code)]
mod arithmetic;
mod assume;
mod conds;
mod cx;
mod data;
mod language;
mod prov;
mod record;
pub mod registry;
pub use arithmetic::{arith, numeric};
pub use assume::facts::{Assumptions, Fact, Truth};
pub use cx::{Cx, Stop};
pub use language::eval::generic::{Case, Span};
pub use language::eval::{Kernel, OVER};
pub use language::session::Outside;
pub use prov::{Basis, Cond, Prov, Val, Why};
pub use record::{Grade, Record, Saved, Step};
pub use quod_expr::Source;
pub use registry::{arranges, attr, Body, Said, Found, Function, Out, Package, Registry, Resume, Shelf};

/// The functions every kernel has, by who looks after them. Each folder has one table, and this is the only list of them.
/// A `static`, since every crate that names a `const` gets a copy of the whole table, and the browser fetches each.
pub static PACKAGES: &[Package] = &[language::PACKAGE, data::PACKAGE, arithmetic::PACKAGE, assume::PACKAGE];

/// What kind of "no" an answer is. Screens choose their words and colours from this, never from the text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Kind {
    /// The question does not make sense as typed: a wrong number of arguments, lists of different lengths.
    Input,
    /// It makes sense and Quod has no method for it.
    Unsupported,
    /// There is no such value.
    Undefined,
    /// More time or memory might do.
    Budget,
    Cancelled,
}
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Refusal {
    pub kind: Kind,
    /// One sentence for a person, without internal names.
    pub text: String,
    /// The innermost call that was being worked on.
    pub at: Option<quod_expr::Expr>,
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}
impl std::error::Error for Refusal {}

/// A kernel with the functions of this crate.
pub fn session() -> Kernel {
    // The table never changes, and reading all its entries takes longer than most questions.
    static TABLE: std::sync::OnceLock<std::sync::Arc<Registry>> = std::sync::OnceLock::new();
    Kernel::new(TABLE.get_or_init(|| Registry::new(&[]).expect("a sound table")).clone())
}
