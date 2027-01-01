//! The searches of `quod-engine` and the feature crates as entries of the kernel's table.
//!
//! The packages here are given to [`quod_kernel::Registry::backed`], so they are asked only where the kernel has no function
//! of that name or its function has nothing to say. A function that the kernel gains later replaces the one here without a
//! change.
//!
//! * `old`: a call into the engine, and what an independent test says about its answer.
//! * `claims`: which claim of the checker proves which answer.
//! * `table`: functions that need nothing but their arguments. `calculus`: those with an algorithm around them, and
//!   `improper` the integrals to infinity with names in them, `pieces` sums and integrals over steps and masses,
//!   `endless` integrals of waves over the whole line and products without an end, `products` those with one.
//! * `sums`, `reals`, `decimals`, `matrices`: transforms and recurrences, exact statements about real numbers, searches for
//!   decimals, and the Fourier transform of lists, by the crates quod-sums, quod-reals and quod-numeric.
//! * `fields`: derivatives of fields, coefficients, steps, blocks and minors. `chance`: the usual distributions.
//! * `numeric`, `special`: values in every kind of number, for decimals, plots and bounds.
//! * `reply`: questions as people type them, and what is said about an answer. `beside`: the working, a picture, and what
//!   else one may want to know.
#![forbid(unsafe_code)]
pub mod beside;
mod calculus;
pub use calculus::congruence;
mod chance;
pub mod claims;
mod constrained;
mod decimals;
mod differential;
mod endless;
mod families;
mod extension;
mod flows;
mod forms;
mod fields;
mod improper;
mod likewise;
mod matrices;
pub mod numeric;
mod numbers;
mod old;
mod pieces;
mod products;
mod reals;
mod region;
pub mod reply;
mod several;
mod sharp;
pub mod special;
mod spectral;
mod spelling;
mod sums;
mod table;
mod things;
mod tool;
mod within;

use quod_kernel::{Function, Kernel, Package, Registry};
use std::sync::{Arc, LazyLock};

const fn package(name: &'static str, functions: &'static [Function]) -> Package {
    Package { name, version: env!("CARGO_PKG_VERSION"), functions, prelude: "" }
}
/// A `static`, since every crate that names a `const` gets a copy of the whole table, and the browser fetches each.
pub static PACKAGES: &[Package] = &[
    package("special functions", special::FUNCTIONS),
    package("cube root", table::CUBE_ROOT),
    package("names", table::NAMES),
    package("algebra", table::SEARCHES),
    package("calculus", calculus::FUNCTIONS),
    package("sums and transforms", sums::FUNCTIONS),
    package("real numbers", reals::FUNCTIONS),
    package("decimals", decimals::FUNCTIONS),
    package("more on matrices", matrices::FUNCTIONS),
    package("functions of matrices", spectral::FUNCTIONS),
    package("short forms", forms::FUNCTIONS), package("flows and best points", flows::FUNCTIONS),
    package("fields, steps and blocks", fields::FUNCTIONS),
    package("distributions", chance::LAWS_AS_FUNCTIONS),
    package("chance", chance::FUNCTIONS),
    package("said with others", likewise::FUNCTIONS),
    package("pictures and units", things::FUNCTIONS),
];
/// The kernel's table with these functions behind it.
pub fn registry(more: &[Package]) -> Result<Arc<Registry>, String> {
    Registry::backed(more, PACKAGES)
}
/// The same with functions that are looked up when their names occur.
pub fn shelved(more: &[Package], shelf: Box<dyn quod_kernel::Shelf>) -> Result<Arc<Registry>, String> {
    Registry::shelved(more, PACKAGES, Some(shelf))
}
/// A session with these functions and no areas, for tests and examples. The program itself has all areas: see quod-all.
pub fn session() -> Kernel {
    static TABLE: LazyLock<Arc<Registry>> = LazyLock::new(|| registry(&[]).expect("the packages of this crate fit together"));
    Kernel::new(TABLE.clone())
}
