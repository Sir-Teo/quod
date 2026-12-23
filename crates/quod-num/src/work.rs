//! A work budget for long computations. Inside `limited`, heavy loops call `spend` and stop
//! early once it returns false; the caller then reports why instead of using the result.
//! Outside `limited` nothing is limited, so checks and library callers always finish.
use std::cell::{Cell, RefCell};

thread_local! {
    static LEFT: Cell<Option<u64>> = const { Cell::new(None) };
    static WHY: RefCell<Option<String>> = const { RefCell::new(None) };
}
/// Run `f` with at most `units` of work (a few hundred million units a second on a laptop). Returns the
/// result and, if the budget ran out or a step gave up, the reason. Nested calls share the
/// smaller budget.
pub fn limited<T>(units: u64, f: impl FnOnce() -> T) -> (T, Option<String>) {
    let outer = LEFT.with(|l| l.get());
    let why0 = WHY.with(|w| w.borrow_mut().take());
    let start = outer.map_or(units, |o| o.min(units));
    LEFT.with(|l| l.set(Some(start)));
    let r = f();
    let used = start - LEFT.with(|l| l.get()).unwrap_or(0).min(start);
    let why = WHY.with(|w| w.borrow_mut().take());
    let left = outer.map(|o| o.saturating_sub(used));
    LEFT.with(|l| l.set(left));
    // An inner limit that ran out is the inner caller's business, unless the outer one did too.
    WHY.with(|w| *w.borrow_mut() = why0.or(if left == Some(0) { why.clone() } else { None }));
    (r, why)
}
/// Charge `n` units; false once the budget is spent. Always true outside `limited`.
pub fn spend(n: u64) -> bool {
    LEFT.with(|l| match l.get() {
        None => true,
        Some(v) => {
            let r = v.saturating_sub(n);
            l.set(Some(r));
            if r == 0 {
                WHY.with(|w| {
                    w.borrow_mut().get_or_insert_with(|| "This computation was stopped because it ran too long".into());
                });
            }
            r > 0
        }
    })
}
/// True when a budgeted computation has run out or given up.
pub fn stopped() -> bool {
    LEFT.with(|l| l.get() == Some(0))
}
/// Give up the current budgeted computation with a reason. Does nothing outside `limited`.
pub fn stop(why: impl Into<String>) {
    if LEFT.with(|l| l.get()).is_some() {
        WHY.with(|w| *w.borrow_mut() = Some(why.into()));
        LEFT.with(|l| l.set(Some(0)));
    }
}
/// Whether a budget applies right now.
pub fn active() -> bool {
    LEFT.with(|l| l.get()).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget() {
        assert!(spend(u64::MAX) && !stopped());
        let (n, why) = limited(100, || (0..1000).take_while(|_| spend(1)).count());
        assert_eq!(n, 99);
        assert!(why.is_some() && !stopped());
        let (_, why) = limited(100, || stop("too big"));
        assert_eq!(why.as_deref(), Some("too big"));
        assert!(limited(100, || spend(5)).1.is_none());
    }
}
