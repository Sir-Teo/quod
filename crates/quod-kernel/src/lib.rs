//! Quod's kernel: evaluation, definitions, conditions, evidence, the function table and the result record.
//!
//! ```
//! let mut k = quod_kernel::session();
//! let r = k.input("x/x").unwrap();
//! assert_eq!(r.show(), "1\n  valid when  x != 0");
//! ```
#![forbid(unsafe_code)]
pub mod arith;
mod builtins;
mod cx;
mod defs;
mod eval;
mod facts;
mod lower;
mod order;
mod pat;
mod prov;
mod record;
pub mod registry;
pub use builtins::CORE;
pub use cx::{Cx, Stop};
pub use eval::Kernel;
pub use facts::{Assumptions, Fact, Truth};
pub use prov::{Basis, Cond, Prov, Val, Why};
pub use record::{Grade, Record, Saved, Step};
pub use quod_expr::Source;
pub use registry::{attr, Found, Function, Out, Package, Registry, Resume};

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

/// A kernel with the core functions.
pub fn session() -> Kernel {
    Kernel::new(Registry::new(&[CORE]).expect("a sound table"))
}
