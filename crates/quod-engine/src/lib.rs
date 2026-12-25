//! Quod's mathematics engine.
#![forbid(unsafe_code)]
pub mod arith;
pub mod cases;
pub mod diff;
pub mod discrete;
pub mod funcs;
pub mod integrate;
pub mod numeric;
pub mod ode;
pub mod roots;
pub mod searches;
pub mod series;
pub mod simplify;
pub mod solve;
pub mod answer;
pub mod conditions;
pub mod verdict;
pub mod verify;
pub mod eval;
pub mod natural;
pub mod units;
pub use eval::Engine;
