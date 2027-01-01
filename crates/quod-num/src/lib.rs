//! Exact and rigorous arithmetic for Quod, written from scratch with no dependencies.
//!
//! * [`Int`]: arbitrary-precision integers with an inline fast path for machine-sized values.
//! * [`Rat`]: exact rationals, always in lowest terms.
//! * [`RealBall`], [`ComplexBall`]: numbers of any precision with a guaranteed error bound.
//! * [`Iv`]: the same with machine numbers, for speed. [`C64`]: complex machine numbers, no bound.
//! * [`Zp`]: remainders modulo a word-sized prime. [`Ring`]: what coefficients have in common.
//! * [`Ball`]: the old fixed-point ball; used until its callers have moved to `RealBall`.
//! * [`prime`]: primality testing and factorization.
//! * [`work`]: the meter for work, memory, time and precision.
#![forbid(unsafe_code)]
mod ball;
mod cball;
mod cfloat;
mod counting;
mod div;
mod euclid;
mod int;
pub mod iv;
mod mag;
mod mul;
pub mod prime;
mod rat;
pub mod rball;
mod ring;
mod busy;
pub mod sha;
pub mod work;
pub use ball::Ball;
pub use busy::Busy;
pub use cball::{sinh_cosh, ComplexBall};
pub use cfloat::{c64, C64};
pub use int::Int;
pub use iv::Iv;
pub use mag::Mag;
pub use rat::Rat;
pub use rball::{exhausted, RealBall};
pub use ring::{Integers, Rationals, Ring, SmallInts, Zp};
/// Constants to the current precision.
pub mod constant {
    pub use crate::rball::{bernoulli, catalan, euler_gamma, ln2, pi, split_sum, zeta3};
}
