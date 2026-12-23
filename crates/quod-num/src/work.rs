//! The meter: how much work, memory and precision the computation in progress may use.
//!
//! This is the only per-thread state in Quod. It is dynamically scoped: every entry puts back what it found, also when a
//! panic passes through. It can make a computation stop with a reason, or an enclosure wider. It can never change what is
//! true, which is why hiding it from the signatures of thousands of functions is acceptable.
//!
//! One unit is about one 64-bit multiply-add, a few hundred million a second on a laptop. Outside `within` nothing is
//! limited, so the checker and library callers always finish.
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Arc;

/// Why a computation stopped before it had an answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    Steps,
    Memory,
    Time,
    /// The person pressed stop.
    Cancelled,
    /// An algorithm gave up by itself.
    GaveUp,
}
/// What the host allows. The default allows everything.
#[derive(Clone, Default)]
pub struct Limits {
    pub units: Option<u64>,
    /// Bytes reserved at the same time, on top of what the surrounding computation holds.
    pub bytes: Option<u64>,
    pub cancel: Option<Arc<AtomicBool>>,
    /// Asked every few million units: true when time is up. The host supplies the clock, so a browser can use its own.
    pub late: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    /// Asked at the same time: how many bytes the process uses. It catches memory taken in pieces too small to reserve.
    pub used: Option<Arc<dyn Fn() -> u64 + Send + Sync>>,
}
impl Limits {
    fn interrupted(&self) -> Option<(Why, String)> {
        if self.cancel.as_ref().is_some_and(|c| c.load(Relaxed)) {
            Some((Why::Cancelled, "Stopped".into()))
        } else if self.late.as_ref().is_some_and(|f| f()) {
            Some((Why::Time, "This computation was stopped because it took too long".into()))
        } else if self.used.as_ref().zip(self.bytes).is_some_and(|(f, b)| f() > b) {
            Some((Why::Memory, "This computation was stopped because it needs too much memory".into()))
        } else {
            None
        }
    }
}
struct Pool {
    lim: Limits,
    /// Shared by every thread that works on the same input.
    held: Arc<AtomicU64>,
}
struct Scope {
    /// Units not yet handed to `SLICE`.
    rest: u64,
    pool: Option<Arc<Pool>>,
    why: Option<(Why, String)>,
}
const ENDLESS: u64 = 1 << 62;
const LOOK_EVERY: u64 = 1 << 22;
thread_local! {
    /// Units until the slow path has to look at anything else. Zero after a stop.
    static SLICE: Cell<u64> = const { Cell::new(u64::MAX) };
    static SCOPE: RefCell<Scope> = const { RefCell::new(Scope { rest: ENDLESS, pool: None, why: None }) };
    static PREC: Cell<u32> = const { Cell::new(64) };
}

/// Charge `n` units; false once the computation should stop. Cheap enough for inner loops.
#[inline]
pub fn spend(n: u64) -> bool {
    let k = SLICE.get();
    if k > n {
        SLICE.set(k - n);
        return true;
    }
    slow(n)
}
#[cold]
fn slow(n: u64) -> bool {
    SCOPE.with(|s| {
        let s = &mut *s.borrow_mut();
        let Some(p) = &s.pool else {
            SLICE.set(u64::MAX);
            return true;
        };
        if s.why.is_some() {
            return false;
        }
        let left = (SLICE.get() + s.rest).saturating_sub(n);
        let stop = if left == 0 {
            Some((Why::Steps, "This computation was stopped because it ran too long".into()))
        } else {
            p.lim.interrupted()
        };
        let slice = if stop.is_some() { 0 } else { left.min(LOOK_EVERY) };
        SLICE.set(slice);
        s.rest = left - slice;
        s.why = stop;
        s.why.is_none()
    })
}
fn halt(w: Why, t: String) {
    SCOPE.with(|s| {
        let s = &mut *s.borrow_mut();
        if s.pool.is_some() && s.why.is_none() {
            s.rest += SLICE.replace(0);
            s.why = Some((w, t));
        }
    })
}
/// Give up the current limited computation with a reason. Does nothing outside `within`.
pub fn stop(why: impl Into<String>) {
    halt(Why::GaveUp, why.into())
}
/// True when a limited computation has run out or given up.
pub fn stopped() -> bool {
    SLICE.get() == 0 && SCOPE.with(|s| s.borrow().why.is_some())
}
/// Why the innermost limited computation stopped, if it did.
pub fn reason() -> Option<(Why, String)> {
    SCOPE.with(|s| s.borrow().why.clone())
}
pub fn active() -> bool {
    SCOPE.with(|s| s.borrow().pool.is_some())
}
/// Units left, for algorithms that choose a method by what they can afford.
pub fn left() -> u64 {
    SCOPE.with(|s| if s.borrow().pool.is_none() { ENDLESS } else { SLICE.get().saturating_add(s.borrow().rest) })
}

pub struct Ran<T> {
    /// Not to be used when `why` is set.
    pub value: T,
    pub why: Option<(Why, String)>,
    pub units: u64,
}
/// Run `f` under `lim`, on top of whatever limits already apply. What it uses is charged to the caller as well.
/// Running out of a smaller inner allowance leaves the caller running.
pub fn within<T>(lim: Limits, f: impl FnOnce() -> T) -> Ran<T> {
    struct Back(Option<Scope>, u64, u64);
    impl Drop for Back {
        fn drop(&mut self) {
            if let Some(mut old) = self.0.take() {
                SCOPE.with(|s| {
                    let used = self.2 - (SLICE.get() + s.borrow().rest).min(self.2);
                    if old.pool.is_some() {
                        let left = (self.1 + old.rest).saturating_sub(used);
                        if left == 0 && old.why.is_none() {
                            old.why = Some((Why::Steps, "This computation was stopped because it ran too long".into()));
                        }
                        // If the inner computation was stopped by our own button or clock, so are we.
                        if old.why.is_none() && matches!(s.borrow().why, Some((Why::Cancelled | Why::Time | Why::Memory, _))) {
                            old.why = old.pool.as_ref().and_then(|p| p.lim.interrupted());
                        }
                        let slice = if old.why.is_some() { 0 } else { left.min(LOOK_EVERY) };
                        SLICE.set(slice);
                        old.rest = left - slice;
                    } else {
                        SLICE.set(u64::MAX);
                    }
                    *s.borrow_mut() = old;
                })
            }
        }
    }
    let have = left();
    let start = lim.units.unwrap_or(ENDLESS).min(have);
    let slice = SLICE.get();
    let old = SCOPE.with(|s| {
        let s = &mut *s.borrow_mut();
        let (o, held) = s.pool.as_ref().map_or((Limits::default(), Arc::default()), |p| (p.lim.clone(), p.held.clone()));
        let bytes = match (lim.bytes.map(|b| b.saturating_add(held.load(Relaxed))), o.bytes) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        // An inner clock or button adds to the outer one, never replaces it.
        let late = match (lim.late, o.late) {
            (Some(a), Some(b)) => Some(Arc::new(move || a() || b()) as Arc<dyn Fn() -> bool + Send + Sync>),
            (a, b) => a.or(b),
        };
        let (cancel, late) = match (lim.cancel, o.cancel) {
            (Some(a), Some(b)) if !Arc::ptr_eq(&a, &b) => {
                let l = late.unwrap_or_else(|| Arc::new(|| false));
                (Some(a), Some(Arc::new(move || b.load(Relaxed) || l()) as Arc<dyn Fn() -> bool + Send + Sync>))
            }
            (a, b) => (a.or(b), late),
        };
        let why = s.why.clone();
        let pool = Some(Arc::new(Pool { lim: Limits { units: None, bytes, cancel, late, used: lim.used.or(o.used) }, held }));
        SLICE.set(if why.is_some() { 0 } else { start.min(LOOK_EVERY) });
        let rest = if why.is_some() { start } else { start - start.min(LOOK_EVERY) };
        std::mem::replace(s, Scope { rest, pool, why })
    });
    let outer_why = old.why.is_some();
    let back = Back(Some(old), slice, start);
    let value = f();
    let units = start - left().min(start);
    let why = if outer_why { None } else { reason() };
    drop(back);
    Ran { value, why: why.or_else(reason), units }
}
/// `within` for a number of units only.
pub fn limited<T>(units: u64, f: impl FnOnce() -> T) -> (T, Option<String>) {
    let r = within(Limits { units: Some(units), ..Limits::default() }, f);
    (r.value, r.why.map(|w| w.1))
}
/// The limits in force, to be entered again (with a share of the units) on another thread.
pub fn share(units: u64) -> Shared {
    SCOPE.with(|s| Shared(s.borrow().pool.clone(), units.min(left())))
}
#[derive(Clone)]
pub struct Shared(Option<Arc<Pool>>, u64);
impl Shared {
    /// Run `f` on this thread as part of the computation that called `share`. The caller charges itself `Ran::units`.
    pub fn enter<T>(&self, f: impl FnOnce() -> T) -> Ran<T> {
        SCOPE.with(|s| {
            let mut s = s.borrow_mut();
            assert!(s.pool.is_none(), "this thread already works for another computation");
            s.pool = self.0.clone();
        });
        SLICE.set(0);
        let r = within(Limits { units: Some(self.1), ..Limits::default() }, f);
        SCOPE.with(|s| *s.borrow_mut() = Scope { rest: ENDLESS, pool: None, why: None });
        SLICE.set(u64::MAX);
        r
    }
}

/// Memory in use. It is given back when this is dropped, so keep it next to what it was for.
#[must_use]
pub struct Reserved(Option<(Arc<AtomicU64>, u64)>);
impl Drop for Reserved {
    fn drop(&mut self) {
        if let Some((h, n)) = &self.0 {
            h.fetch_sub(*n, Relaxed);
        }
    }
}
/// Ask before allocating a megabyte or more. `None`: there is not enough; give up, the reason is already noted.
pub fn reserve(bytes: u64) -> Option<Reserved> {
    let Some(p) = SCOPE.with(|s| s.borrow().pool.clone()) else {
        return (bytes <= isize::MAX as u64).then_some(Reserved(None));
    };
    let r = Reserved(Some((p.held.clone(), bytes)));
    let now = p.held.fetch_add(bytes, Relaxed).saturating_add(bytes);
    if now > p.lim.bytes.unwrap_or(isize::MAX as u64) {
        drop(r);
        halt(Why::Memory, "This computation was stopped because it needs too much memory".into());
        return None;
    }
    Some(r)
}

/// Working precision of balls, in bits.
#[inline]
pub fn prec() -> u32 {
    PREC.get()
}
/// Run `f` with balls of `bits` bits. A lower precision makes results wider, never wrong.
pub fn with_prec<T>(bits: u32, f: impl FnOnce() -> T) -> T {
    struct Back(u32);
    impl Drop for Back {
        fn drop(&mut self) {
            PREC.set(self.0);
        }
    }
    let _b = Back(PREC.replace(bits.max(8)));
    f()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn units(n: u64) -> Limits {
        Limits { units: Some(n), ..Limits::default() }
    }
    #[test]
    fn steps() {
        assert!(spend(u64::MAX) && !stopped());
        let (n, why) = limited(100, || (0..1000).take_while(|_| spend(1)).count());
        assert_eq!(n, 99);
        assert!(why.is_some() && !stopped());
        assert_eq!(limited(100, || stop("too big")).1.as_deref(), Some("too big"));
        assert!(limited(100, || spend(5)).1.is_none());
    }
    #[test]
    fn nested() {
        let r = within(units(1_000_000_000), || {
            let r = within(units(1000), || while spend(1) {});
            assert_eq!((r.why.unwrap().0, r.units), (Why::Steps, 1000));
            assert!(!stopped() && spend(1));
        });
        assert_eq!((r.why, r.units), (None, 1001));
        // An inner allowance cannot exceed the outer one.
        let r = within(units(500), || within(units(1000), || while spend(1) {}).units);
        assert_eq!((r.value, r.why.unwrap().0), (500, Why::Steps));
    }
    #[test]
    fn cancel_clock_panic() {
        let flag = Arc::new(AtomicBool::new(false));
        let f = flag.clone();
        let r = within(Limits { cancel: Some(flag), ..Limits::default() }, || {
            f.store(true, Relaxed);
            // The stop button also works inside something with limits of its own.
            within(units(1 << 60), || (0..).take_while(|_| spend(1 << 20)).count()).value
        });
        assert!(r.value < 10 && r.why.unwrap().0 == Why::Cancelled);
        let r = within(Limits { late: Some(Arc::new(|| true)), ..Limits::default() }, || while spend(1 << 20) {});
        assert_eq!(r.why.unwrap().0, Why::Time);
        let lim = Limits { bytes: Some(100), used: Some(Arc::new(|| 101)), ..Limits::default() };
        assert_eq!(within(lim, || while spend(1 << 20) {}).why.unwrap().0, Why::Memory);
        let _ = std::panic::catch_unwind(|| within(units(5), || with_prec(500, || panic!("as intended"))));
        assert!(!active() && prec() == 64 && spend(1 << 50));
    }
    #[test]
    fn memory_and_threads() {
        let lim = Limits { bytes: Some(100), units: Some(1 << 40), ..Limits::default() };
        let r = within(lim, || {
            let a = reserve(60).unwrap();
            drop(a);
            let _b = reserve(60).unwrap();
            let sh = share(1000);
            let t = std::thread::spawn(move || sh.enter(|| (reserve(60).is_none(), spend(10))));
            t.join().unwrap().value
        });
        assert_eq!(r.value, (true, false));
        assert!(r.why.is_none());
        assert!(reserve(u64::MAX).is_none() && reserve(1 << 40).is_some());
    }
}
