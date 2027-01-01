//! Work limits. Real quantifier elimination is doubly exponential, so every loop that can
//! grow pays into a counter and stops with an explanation when it runs out.
use quod_num::work::{self, Limits};
use std::fmt;

/// Why there is no answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The method applies but needs more work than allowed.
    Budget,
    /// No method here covers the question.
    Unsupported,
    /// The question itself is malformed.
    BadInput,
}
/// An honest "no answer", with the reason in one sentence.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Refusal {
    pub kind: Kind,
    pub reason: String,
    /// What the person could try instead, if anything.
    pub hint: Option<String>,
}
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.reason)?;
        self.hint.as_ref().map_or(Ok(()), |h| write!(f, " {h}"))
    }
}
impl std::error::Error for Refusal {}
pub type Res<T> = Result<T, Refusal>;

pub(crate) fn unsupported<T>(s: impl Into<String>) -> Res<T> {
    Err(Refusal { kind: Kind::Unsupported, reason: s.into(), hint: None })
}
pub(crate) fn bad<T>(s: impl Into<String>) -> Res<T> {
    Err(Refusal { kind: Kind::BadInput, reason: s.into(), hint: None })
}

/// Default allowance: a few seconds of native work.
pub const DEFAULT_WORK: u64 = 400_000_000;

/// Called by a routine that cannot report an error and stopped early because the allowance
/// ran out: whatever it returned must not be used, so the whole call is refused.
pub(crate) fn poison() {
    work::stop("A routine had to stop early");
}
/// Whether some routine stopped early in the current allowance, those of exact arithmetic among them.
pub fn poisoned() -> bool {
    work::stopped()
}
fn within<T>(units: u64, f: impl FnOnce() -> T) -> work::Ran<T> {
    work::within(Limits { units: Some(units), ..Limits::default() }, f)
}
/// Run `f` with an allowance of `work` units (one unit is roughly ten nanoseconds of native work), on top of every limit
/// that is in force already. Whoever uses the value asks [`poisoned`] inside, as the entry points here do.
pub fn with_budget<T>(work: u64, f: impl FnOnce() -> T) -> T {
    within(work, f).value
}
/// Run a public entry point: inside a caller's limits it shares their allowance;
/// otherwise it gets a fresh default allowance of its own.
pub fn entry<T>(f: impl FnOnce() -> T) -> T {
    if work::active() { f() } else { with_budget(DEFAULT_WORK, f) }
}
/// Units left.
pub fn left() -> u64 {
    work::left()
}
/// Try something optional with at most `share` units; the units used are charged to the caller.
pub fn attempt<T>(share: u64, f: impl FnOnce() -> Res<T>) -> Res<T> {
    let r = within(share, f);
    // What was still computed after the allowance ran out is not to be trusted.
    if r.why.is_some() && r.value.is_ok() { Err(out()) } else { r.value }
}
/// Run something optional with at most `share` units of its own, charged to the caller;
/// `None` when a routine inside had to stop early. The caller's allowance stays usable.
pub fn trial<T>(share: u64, f: impl FnOnce() -> T) -> Option<T> {
    let r = within(share, f);
    r.why.is_none().then_some(r.value)
}
#[inline]
pub(crate) fn spend(n: u64) -> Res<()> {
    if work::spend(n) { Ok(()) } else { Err(out()) }
}
#[cold]
pub(crate) fn out() -> Refusal {
    Refusal {
        kind: Kind::Budget,
        reason: "This can be decided exactly, but it needs more work than the limit allows.".into(),
        hint: Some("Fixing one of the variables, or splitting the statement into parts, usually brings it within reach.".into()),
    }
}
