//! Every function of the old engine as an entry of the kernel's table, until the kernel has one of its own.
//!
//! The packages here are given to [`quod_kernel::Registry::backed`], so they are asked only where the kernel has no function
//! of that name or its function has nothing to say. A function that the kernel gains later replaces the one here without a
//! change.
//!
//! * `old`: a call into the old engine, and what an independent test says about its answer.
//! * `claims`: which claim of the checker proves which answer.
//! * `table`: functions that need nothing but their arguments. `calculus`: those with an algorithm around them.
//! * `numeric`, `special`: values in every kind of number, for decimals, plots and bounds.
//! * `reply`: questions as people type them, and what is said beside an answer.
#![forbid(unsafe_code)]
mod calculus;
pub mod claims;
pub mod numeric;
mod old;
pub mod reply;
pub mod special;
mod table;
mod things;

use quod_kernel::{Function, Package, Registry};
use std::sync::Arc;

const fn package(name: &'static str, functions: &'static [Function]) -> Package {
    Package { name, version: env!("CARGO_PKG_VERSION"), functions, prelude: "" }
}
pub const PACKAGES: &[Package] = &[
    package("special functions", special::FUNCTIONS),
    package("elementary functions", table::FUNCTIONS),
    package("numbers", table::PLAIN),
    package("rounding", table::PIECES),
    package("greatest and least", table::EXTREMES),
    package("whole numbers", table::WHOLE),
    package("lists", table::LISTS),
    package("functions of functions", table::MAPS),
    package("repetition", table::REPEATED),
    package("expressions", table::STRUCTURE),
    package("names", table::NAMES),
    package("algebra", table::SEARCHES),
    package("calculus", calculus::FUNCTIONS),
    package("comparisons", calculus::COMPARISONS),
    package("branches, pictures and units", things::FUNCTIONS),
];
/// The kernel's table with the old functions behind it.
pub fn registry(more: &[Package]) -> Result<Arc<Registry>, String> {
    Registry::backed(more, PACKAGES)
}
