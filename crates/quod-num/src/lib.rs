//! Exact and rigorous arithmetic for Quod, written from scratch with no dependencies.
//!
//! * [`Int`]: arbitrary-precision integers with an inline fast path for machine-sized values.
//! * [`Rat`]: exact rationals, always in lowest terms.
//! * [`Ball`]: real numbers with a guaranteed error bound.
//! * [`prime`]: primality testing and factorization.
mod ball;
mod int;
pub mod prime;
mod rat;
pub use ball::Ball;
pub use int::Int;
pub use rat::Rat;
