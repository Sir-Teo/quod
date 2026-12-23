//! Work limits. Real quantifier elimination is doubly exponential, so every loop that can
//! grow pays into a counter and stops with an explanation when it runs out.
use std::cell::Cell;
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

thread_local! {
    static FUEL: Cell<u64> = const { Cell::new(DEFAULT_WORK) };
    static SCOPED: Cell<bool> = const { Cell::new(false) };
    static POISON: Cell<bool> = const { Cell::new(false) };
}
/// Called by a routine that cannot report an error and stopped early because the allowance
/// ran out: whatever it returned must not be used, so the whole call is refused.
pub(crate) fn poison() {
    POISON.with(|c| c.set(true));
    FUEL.with(|c| c.set(0));
}
/// Whether some routine stopped early in the current allowance.
pub fn poisoned() -> bool {
    POISON.with(|c| c.get())
}
/// Run `f` with an allowance of `work` units (one unit is roughly ten nanoseconds of native work).
pub fn with_budget<T>(work: u64, f: impl FnOnce() -> T) -> T {
    struct Restore(u64, bool, bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            FUEL.with(|c| c.set(self.0));
            SCOPED.with(|c| c.set(self.1));
            POISON.with(|c| c.set(self.2));
        }
    }
    let _r = Restore(FUEL.with(|c| c.replace(work)), SCOPED.with(|c| c.replace(true)), POISON.with(|c| c.replace(false)));
    f()
}
/// Run a public entry point: inside a caller's `with_budget` it shares that allowance;
/// otherwise it gets a fresh default allowance of its own.
pub fn entry<T>(f: impl FnOnce() -> T) -> T {
    if SCOPED.with(|c| c.get()) {
        f()
    } else {
        with_budget(DEFAULT_WORK, f)
    }
}
/// Units left.
pub fn left() -> u64 {
    FUEL.with(|c| c.get())
}
/// Try something optional with at most `share` units; the units used are charged to the caller.
pub fn attempt<T>(share: u64, f: impl FnOnce() -> Res<T>) -> Res<T> {
    let have = left();
    let give = share.min(have);
    FUEL.with(|c| c.set(give));
    let r = f();
    let used = give - left();
    FUEL.with(|c| c.set(have - used));
    r
}
/// Run something optional with at most `share` units of its own, charged to the caller;
/// `None` when a routine inside had to stop early. The caller's allowance stays usable.
pub fn trial<T>(share: u64, f: impl FnOnce() -> T) -> Option<T> {
    let have = left();
    let give = share.min(have);
    let (r, used) = with_budget(give, || {
        let r = f();
        ((!poisoned()).then_some(r), give - left())
    });
    FUEL.with(|c| c.set(have - used));
    r
}
#[inline]
pub(crate) fn spend(n: u64) -> Res<()> {
    FUEL.with(|c| {
        let k = c.get();
        if k < n {
            c.set(0);
            return Err(out());
        }
        c.set(k - n);
        Ok(())
    })
}
#[cold]
fn out() -> Refusal {
    Refusal {
        kind: Kind::Budget,
        reason: "This can be decided exactly, but it needs more work than the limit allows.".into(),
        hint: Some("Fixing one of the variables, or splitting the statement into parts, usually brings it within reach.".into()),
    }
}
