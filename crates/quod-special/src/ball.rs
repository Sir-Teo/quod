//! The numbers of `quod_num` under the names that the formulas here use. Precision and work belong to the one meter of
//! the whole program, so a stop button, a clock and the budget of whoever asks all reach the innermost series.
pub use quod_num::constant::{bernoulli, catalan, euler_gamma, ln2, pi, split_sum, zeta3};
pub use quod_num::work::left as budget_left;
pub use quod_num::{exhausted, sinh_cosh, ComplexBall as Complex, Mag, RealBall as Real};
use quod_num::work;

/// Working precision in bits.
pub fn prec() -> usize {
    work::prec() as usize
}
/// Run `f` at `p` bits, then restore the previous precision.
pub fn with_prec<T>(p: usize, f: impl FnOnce() -> T) -> T {
    work::with_prec(p as u32, f)
}
/// Run `f` with at most `n` units of work, and no more than the caller has left.
pub fn with_budget<T>(n: u64, f: impl FnOnce() -> T) -> T {
    work::limited(n, f).0
}
