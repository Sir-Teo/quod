//! Exact real reasoning: the engine under Reduce, Resolve, FindInstance, Minimize and
//! Maximize. Every answer says how sure it is (exact, enclosure, estimate or refused, with a
//! one-sentence reason) and carries a certificate that [`verify::check`] re-checks by exact
//! evaluation, independently of the method that produced it.
//!
//! Entry points:
//! - [`reduce::reduce`], [`reduce::reduce_in`] (reals, integers, complexes), [`reduce::resolve`],
//!   [`reduce::when`], [`reduce::find_instance`]
//! - [`minimize::minimize`], [`minimize::maximize`]
//! - [`sos::prove_nonneg`] (sums of squares), [`complex::complex_roots`]
//! - [`ralg::RealAlg`] (exact real algebraic numbers) and [`radical::closed_form`]
//!
//! Work is limited by [`budget::with_budget`]; running out gives a refusal, never a hang.
//! No threads, clocks or files: the library builds for wasm32-unknown-unknown.
#![forbid(unsafe_code)]
#![allow(clippy::should_implement_trait, clippy::type_complexity, clippy::manual_is_multiple_of, clippy::needless_range_loop)]
pub mod budget;
pub mod modp;
pub mod zpoly;
pub mod isolate;
pub mod ralg;
pub mod radical;
pub mod ex;
pub mod formula;
pub mod univ;
pub mod nf;
pub mod mpoly;
pub mod cad;
pub mod verify;
pub mod answer;
pub mod reduce;
pub mod integers;
pub mod minimize;
pub mod complex;
pub mod sos;
