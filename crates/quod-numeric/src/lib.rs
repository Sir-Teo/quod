//! Professional numerics that says how sure it is.
//!
//! Everything works on packed `f64`/complex arrays and closures; [`ask`] is the front door
//! for expressions. Results come in three strengths, and anything weaker is refused:
//!
//! * [`Grade::Exact`]: the number is exactly right (rational arithmetic).
//! * [`Grade::Enclosed`]: the true value provably lies between the two printed bounds. All
//!   rounding is accounted for by error-free transformations and outward rounding.
//! * [`Grade::Estimate`]: ordinary floating point; an independent error estimate is given but
//!   nothing is proved.
//!
//! Everything is over the real numbers: a formula has no value wherever one of its steps leaves
//! them (so `Abs[Sqrt[x]]` is undefined for x < 0), and answers over a range say when that matters.
//!
//! Decimals are read as written: 0.1 means one tenth, and proven limits hold for that number and
//! for the nearest machine number alike.
//!
//! Rounding model: IEEE 754 binary64, round to nearest, which Rust guarantees on every
//! target Quod supports. No fused multiply-add is used, so the matrix kernels return the same
//! bits in a browser and on a server.
#![deny(unsafe_code)]
pub mod ask;
mod audit;
pub mod cert;
pub mod dense;
pub mod eig;
pub mod fft;
pub mod global;
pub mod interp;
pub mod iv;
pub mod lp;
pub mod ode;
pub mod opt;
pub mod prog;
pub mod quad;
pub mod roots;
pub mod sparse;
pub mod taylor;
pub mod vode;
#[cfg(target_arch = "x86_64")]
mod x86;

pub use dense::{CMat, Dense, Mat, C64};
pub use iv::Iv;
pub use prog::Program;

/// How strongly a result is supported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Exact,
    Enclosed,
    Estimate,
}
/// A grade and the one-sentence reason for it, in plain words.
#[derive(Clone, Debug, PartialEq)]
pub struct Status {
    pub grade: Grade,
    pub why: String,
}
impl Status {
    pub fn exact(why: impl Into<String>) -> Status {
        Status { grade: Grade::Exact, why: why.into() }
    }
    pub fn enclosed(why: impl Into<String>) -> Status {
        Status { grade: Grade::Enclosed, why: why.into() }
    }
    pub fn estimate(why: impl Into<String>) -> Status {
        Status { grade: Grade::Estimate, why: why.into() }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The question itself is malformed (sizes, NaN, unknown function).
    BadInput,
    /// The mathematics has no (unique) answer, e.g. a singular matrix.
    NoAnswer,
    /// The function left the real numbers or blew up where it was needed.
    Undefined,
    /// The method ran but did not settle.
    NotConverged,
    /// The work limit was reached.
    Budget,
}
/// An honest "no": why there is no answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Refusal {
    pub kind: Kind,
    pub why: String,
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.why)
    }
}
impl std::error::Error for Refusal {}
pub type R<T> = Result<T, Refusal>;

pub(crate) fn no<T>(kind: Kind, why: impl Into<String>) -> R<T> {
    Err(Refusal { kind, why: why.into() })
}
/// Before a step of a long computation, with how many operations on numbers it takes: an error if nobody waits any more.
pub(crate) fn step(operations: usize) -> R<()> {
    if quod_num::work::spend(operations as u64 / 8) { Ok(()) } else { no(Kind::Budget, "This computation was stopped") }
}
/// Everything here is counted where a formula is evaluated. Loops ask whether to go on: once the clock, the units or the
/// stop button of the question have ended it, nobody uses what comes out.
pub(crate) fn go_on() -> R<()> {
    if quod_num::work::stopped() { no(Kind::Budget, "This computation was stopped.") } else { Ok(()) }
}
pub(crate) fn bad<T>(why: impl Into<String>) -> R<T> {
    no(Kind::BadInput, why)
}
pub(crate) fn finite(x: &[f64], what: &str) -> R<()> {
    if x.iter().all(|v| v.is_finite()) { Ok(()) } else { bad(format!("{what} contains a value that is not an ordinary number.")) }
}
