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
use std::sync::{Arc, Mutex};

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
    /// Bytes this computation may take, on top of what is held when it starts. Both what it reserves and what `used`
    /// reports are held to it.
    pub bytes: Option<u64>,
    pub cancel: Option<Arc<AtomicBool>>,
    /// Asked every few million units, and every 65,536 charges however small: true when time is up. The host supplies the clock, so a browser can use its own.
    pub late: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    /// Asked at the same time and at the start: how many bytes the process uses. It catches memory taken in pieces too
    /// small to reserve. Neither question may be answered by a computation that is itself limited; they run outside.
    pub used: Option<Arc<dyn Fn() -> u64 + Send + Sync>>,
}
/// The clock of a host that has none of its own, in seconds. A browser gives one before it asks the first question.
static CLOCK: std::sync::OnceLock<fn() -> f64> = std::sync::OnceLock::new();
pub fn set_clock(now: fn() -> f64) {
    // The first one stays: there is only one kind of time.
    let _ = CLOCK.set(now);
}
/// For `Limits::late`: true from so many seconds on, or nothing where there is no clock.
pub fn after(seconds: f64) -> Option<Arc<dyn Fn() -> bool + Send + Sync>> {
    if let Some(now) = CLOCK.get() {
        let start = now();
        return Some(Arc::new(move || now() - start >= seconds));
    }
    if cfg!(target_arch = "wasm32") {
        return None;
    }
    let start = std::time::Instant::now();
    Some(Arc::new(move || start.elapsed().as_secs_f64() >= seconds))
}
struct Pool {
    lim: Limits,
    /// The most the process may use, going by `lim.used`.
    most: Option<u64>,
    /// Shared by every thread that works on the same input.
    held: Arc<AtomicU64>,
}
impl Pool {
    fn interrupted(&self, memory: bool) -> Option<(Why, String)> {
        let l = &self.lim;
        if l.cancel.as_ref().is_some_and(|c| c.load(Relaxed)) {
            Some((Why::Cancelled, "Stopped".into()))
        } else if l.late.as_ref().is_some_and(|f| f()) {
            Some((Why::Time, "This computation was stopped because it took too long".into()))
        } else if memory && l.used.as_ref().zip(self.most).is_some_and(|(f, b)| f() > b) {
            Some((Why::Memory, TOO_MUCH.into()))
        } else {
            None
        }
    }
}
const TOO_MUCH: &str = "This computation was stopped because it needs too much memory";
const TOO_LONG: &str = "This computation was stopped because it ran too long";
/// Units that several threads draw from.
struct Bank {
    left: AtomicU64,
    used: AtomicU64,
    why: Mutex<Option<(Why, String)>>,
}
impl Bank {
    fn draw(&self, want: u64) -> u64 {
        let had = self.left.fetch_update(Relaxed, Relaxed, |x| Some(x.saturating_sub(want))).unwrap_or(0);
        had.min(want)
    }
    /// A slice for one thread: a part of what is left, so that nobody is told there is nothing while another holds much.
    fn slice(&self, want: u64) -> u64 {
        self.draw(want.min((self.left.load(Relaxed) / 16).max(256)))
    }
}
struct Scope {
    /// Units not yet handed to `SLICE`.
    rest: u64,
    pool: Option<Arc<Pool>>,
    why: Option<(Why, String)>,
    /// Where slices are drawn from as well, on a thread that shares its units with others.
    bank: Option<Arc<Bank>>,
}
const FREE: Scope = Scope { rest: ENDLESS, pool: None, why: None, bank: None };
impl Scope {
    /// Hand out the next slice. Zero means there is nothing left.
    fn refill(&mut self) {
        self.refill_for(LOOK_EVERY);
    }
    /// The same, for the next look at the clock after `most` units.
    fn refill_for(&mut self, most: u64) {
        let want = self.rest.min(most.clamp(1, LOOK_EVERY));
        let got = self.bank.as_ref().map_or(want, |b| b.slice(want));
        self.rest -= got;
        SLICE.set(got);
    }
    /// Take back what is left of the slice.
    fn collect(&mut self) {
        let k = SLICE.replace(0);
        if let Some(b) = &self.bank {
            b.left.fetch_add(k, Relaxed);
        }
        self.rest += k;
    }
    fn left(&self) -> u64 {
        if self.pool.is_none() {
            return ENDLESS;
        }
        let mine = SLICE.get().saturating_add(self.rest);
        self.bank.as_ref().map_or(mine, |b| mine.min(SLICE.get().saturating_add(b.left.load(Relaxed))))
    }
}
const ENDLESS: u64 = 1 << 62;
const LOOK_EVERY: u64 = 1 << 22;
/// Also look at the clock and the stop button after this many charges, however small: what a charge stands for may take
/// longer than it says. Memory is asked for less often, because the answer takes longer.
const LOOK_CALLS: u32 = 1 << 16;
thread_local! {
    /// Units until the slow path has to look at anything else. Zero after a stop.
    static SLICE: Cell<u64> = const { Cell::new(u64::MAX) };
    /// Charges until the next look, and looks until memory is asked for.
    static CALLS: Cell<(u32, u32)> = const { Cell::new((LOOK_CALLS, 0)) };
    static SCOPE: RefCell<Scope> = const { RefCell::new(FREE) };
    static PREC: Cell<u32> = const { Cell::new(64) };
}
/// Run `f` as if nothing were limited, and put everything back, also after a panic. The questions to the host run here, so
/// the clock may itself use the meter.
fn aside<T>(f: impl FnOnce() -> T) -> T {
    struct Back(Option<Scope>, u64);
    impl Drop for Back {
        fn drop(&mut self) {
            if let Some(s) = self.0.take() {
                SCOPE.set(s);
                SLICE.set(self.1);
            }
        }
    }
    let _b = Back(Some(SCOPE.replace(FREE)), SLICE.replace(u64::MAX));
    f()
}

/// Charge `n` units; false once the computation should stop. Cheap enough for inner loops.
#[inline]
pub fn spend(n: u64) -> bool {
    let (k, (calls, looks)) = (SLICE.get(), CALLS.get());
    if k > n && calls > 0 {
        SLICE.set(k - n);
        CALLS.set((calls - 1, looks));
        return true;
    }
    slow(n)
}
#[cold]
fn slow(n: u64) -> bool {
    // With the slice used up everything is looked at, otherwise memory every sixteenth time.
    let looks = if SLICE.get() > n { CALLS.get().1 } else { 0 };
    CALLS.set((LOOK_CALLS, looks.checked_sub(1).unwrap_or(16)));
    let pool = SCOPE.with(|s| {
        let s = s.borrow();
        if s.why.is_some() { None } else { Some(s.pool.clone()) }
    });
    let Some(pool) = pool else { return false };
    let Some(pool) = pool else {
        SLICE.set(u64::MAX);
        return true;
    };
    let stop = aside(|| pool.interrupted(looks == 0));
    SCOPE.with(|s| {
        let s = &mut *s.borrow_mut();
        // Pay out of the slice first, then slice by slice.
        let mut owed = n;
        while owed >= SLICE.get() && (s.rest > 0 || SLICE.get() > 0) {
            owed -= SLICE.replace(0);
            let short = owed;
            s.refill();
            if SLICE.get() == 0 {
                break;
            }
            // A large charge need not be paid in small slices.
            if short > LOOK_EVERY {
                let got = s.rest.min(short);
                let got = s.bank.as_ref().map_or(got, |b| b.draw(got));
                s.rest -= got;
                owed -= got;
            }
        }
        let paid = SLICE.get() > owed;
        s.why = stop.or_else(|| (!paid).then(|| (Why::Steps, TOO_LONG.into())));
        if s.why.is_none() {
            SLICE.set(SLICE.get() - owed);
            return true;
        }
        if paid {
            SLICE.set(SLICE.get() - owed);
            s.collect();
        } else {
            SLICE.set(0);
        }
        false
    })
}
fn halt(w: Why, t: String) {
    SCOPE.with(|s| {
        let s = &mut *s.borrow_mut();
        if s.pool.is_some() && s.why.is_none() {
            s.collect();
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
    SCOPE.with(|s| s.borrow().left())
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
    /// The scope of the caller, the units the inner one started with, and those that were left until the next look.
    struct Back(Option<Scope>, u64, u64);
    impl Drop for Back {
        fn drop(&mut self) {
            let Some(mut old) = self.0.take() else { return };
            let slice = SLICE.get();
            let inner = SCOPE.with(|s| {
                let s = &mut *s.borrow_mut();
                s.collect();
                std::mem::replace(s, FREE)
            });
            SLICE.set(u64::MAX);
            if let Some(p) = &old.pool {
                let used = self.1 - inner.rest.min(self.1);
                old.rest = old.rest.saturating_sub(used);
                // If the inner computation was stopped by our own button or clock, so are we.
                if old.why.is_none() && matches!(inner.why, Some((Why::Cancelled | Why::Time | Why::Memory, _))) {
                    old.why = aside(|| p.interrupted(true));
                }
                SLICE.set(0);
                if old.why.is_none() {
                    old.refill_for(if used < self.2 { self.2 - used } else { slice });
                    if SLICE.get() == 0 {
                        old.why = Some((Why::Steps, TOO_LONG.into()));
                    }
                }
            }
            SCOPE.set(old);
        }
    }
    let probe = lim.used.clone().or_else(|| SCOPE.with(|s| s.borrow().pool.as_ref().and_then(|p| p.lim.used.clone())));
    let now = probe.filter(|_| lim.bytes.is_some()).map(|f| aside(|| f()));
    let mut old = SCOPE.replace(FREE);
    let (o, most, held) = old.pool.as_ref().map_or((Limits::default(), None, Arc::default()), |p| (p.lim.clone(), p.most, p.held.clone()));
    let least = |a: Option<u64>, b: Option<u64>| match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    let bytes = least(lim.bytes.map(|b| b.saturating_add(held.load(Relaxed))), o.bytes);
    let most = least(lim.bytes.map(|b| b.saturating_add(now.unwrap_or(0))), most);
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
    let pool = Some(Arc::new(Pool { lim: Limits { units: None, bytes, cancel, late, used: lim.used.or(o.used) }, most, held }));
    // Many short computations inside a long one must not put off the next look at the clock again and again.
    let until = SLICE.get();
    if old.pool.is_some() {
        old.collect();
    }
    let start = lim.units.unwrap_or(ENDLESS).min(if old.pool.is_some() { old.rest } else { ENDLESS });
    let outer_why = old.why.is_some();
    let mut inner = Scope { rest: start, pool, why: old.why.clone(), bank: old.bank.clone() };
    SLICE.set(0);
    if !outer_why {
        inner.refill_for(until);
    }
    SCOPE.set(inner);
    let back = Back(Some(old), start, until);
    let value = f();
    let (units, why) = SCOPE.with(|s| {
        let s = s.borrow();
        (start - (s.rest + SLICE.get()).min(start), if outer_why { None } else { s.why.clone() })
    });
    drop(back);
    Ran { value, why: why.or_else(reason), units }
}
/// `within` for a number of units only.
pub fn limited<T>(units: u64, f: impl FnOnce() -> T) -> (T, Option<String>) {
    let r = within(Limits { units: Some(units), ..Limits::default() }, f);
    (r.value, r.why.map(|w| w.1))
}
/// The limits in force, to be entered again on other threads, with `units` units for all of them together. The precision of
/// the caller goes with it.
pub fn share(units: u64) -> Shared {
    SCOPE.with(|s| {
        let s = s.borrow();
        let pool = s.pool.clone().unwrap_or_else(|| Arc::new(Pool { lim: Limits::default(), most: None, held: Arc::default() }));
        let bank = Bank { left: AtomicU64::new(units.min(s.left())), used: AtomicU64::new(0), why: Mutex::new(None) };
        Shared { pool, bank: Arc::new(bank), prec: prec() }
    })
}
#[derive(Clone)]
pub struct Shared {
    pool: Arc<Pool>,
    bank: Arc<Bank>,
    prec: u32,
}
impl Shared {
    /// Run `f` as part of the computation that called `share`: on another thread, or on the same one where there are no
    /// threads. Everybody draws on the same units. Once all are done the caller calls `settle`.
    pub fn enter<T>(&self, f: impl FnOnce() -> T) -> Ran<T> {
        struct Back<'a>(Option<Scope>, u64, &'a Shared);
        impl Drop for Back<'_> {
            fn drop(&mut self) {
                let Some(old) = self.0.take() else { return };
                let mut mine = SCOPE.replace(old);
                mine.collect();
                SLICE.set(self.1);
                self.2.bank.used.fetch_add(ENDLESS - mine.rest.min(ENDLESS), Relaxed);
                if let Some(w) = mine.why {
                    self.2.bank.why.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert(w);
                }
            }
        }
        let mine = Scope { rest: ENDLESS, pool: Some(self.pool.clone()), why: None, bank: Some(self.bank.clone()) };
        let back = Back(Some(SCOPE.replace(mine)), SLICE.replace(0), self);
        let value = with_prec(self.prec, f);
        let (units, why) = SCOPE.with(|s| {
            let s = s.borrow();
            (ENDLESS - (s.rest + SLICE.get()).min(ENDLESS), s.why.clone())
        });
        drop(back);
        Ran { value, why, units }
    }
    /// Charge the caller what the others used since the last time, and say why the first of them stopped, if one did. A
    /// worker that gave up does not stop the caller; the caller decides what that means.
    pub fn settle(&self) -> Option<(Why, String)> {
        spend(self.bank.used.swap(0, Relaxed));
        self.bank.why.lock().unwrap_or_else(|e| e.into_inner()).take()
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
        halt(Why::Memory, TOO_MUCH.into());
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
    fn short_computations_do_not_put_off_the_clock() {
        let asked = Arc::new(AtomicU64::new(0));
        let a = asked.clone();
        let lim = Limits { late: Some(Arc::new(move || a.fetch_add(1, Relaxed) == u64::MAX)), ..Limits::default() };
        within(lim, || (0..1000).for_each(|_| { within(units(1 << 30), || spend(LOOK_EVERY / 10)); }));
        let n = asked.load(Relaxed);
        assert!((90..=110).contains(&n), "{n}");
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
        // Work that is charged too little is stopped as well, and the number of units stays what was charged.
        let r = within(Limits { late: Some(Arc::new(|| true)), ..Limits::default() }, || (0..1 << 21).take_while(|_| spend(1)).count() as u64);
        assert!(r.value <= LOOK_CALLS as u64 + 1 && r.units.abs_diff(r.value) <= 1, "{} {}", r.value, r.units);
        assert_eq!(r.why.unwrap().0, Why::Time);
        // 50 bytes more at every look.
        let grows = AtomicU64::new(1000);
        let lim = Limits { bytes: Some(100), used: Some(Arc::new(move || grows.fetch_add(50, Relaxed))), ..Limits::default() };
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
            let of = sh.clone();
            let t = std::thread::spawn(move || of.enter(|| (reserve(60).is_none(), spend(10))));
            let v = t.join().unwrap().value;
            assert_eq!(sh.settle().unwrap().0, Why::Memory);
            v
        });
        assert_eq!(r.value, (true, false));
        assert!(r.why.is_none());
        assert!(reserve(u64::MAX).is_none() && reserve(1 << 40).is_some());
    }
    /// However many threads work, together they get what was shared, and the caller pays for it.
    #[test]
    fn one_budget_for_all_threads() {
        let r = within(units(10_000_000), || {
            let sh = share(1_000_000);
            let work = |s: Shared| std::thread::spawn(move || s.enter(|| while within(units(1 << 40), || spend(1000)).value {}).units);
            let t: Vec<_> = (0..4).map(|_| work(sh.clone())).collect();
            let sum: u64 = t.into_iter().map(|t| t.join().unwrap()).sum();
            assert!(sum <= 1_000_000 && sum > 900_000, "{sum}");
            assert_eq!(sh.settle().unwrap().0, Why::Steps);
            assert!(sh.settle().is_none());
        });
        assert!(r.why.is_none() && r.units <= 1_000_001 && r.units > 900_000, "{}", r.units);
    }
    #[test]
    fn sharing_with_oneself() {
        let r = with_prec(1000, || {
            within(units(1000), || {
                let s = share(100);
                let v = (s.enter(prec).value, s.enter(|| spend(60)).value, s.enter(|| spend(60)).value);
                let p = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| s.enter(|| with_prec(9, || panic!("as intended")))));
                assert!(p.is_err() && prec() == 1000 && !stopped());
                (v, left())
            })
        });
        assert_eq!(r.value.0, (1000, true, false));
        assert_eq!(r.value.1, 1000);
        assert!(!active() && spend(1 << 50));
        // Outside any limits the share is a limit of its own.
        assert_eq!(share(10).enter(|| spend(20)).why.unwrap().0, Why::Steps);
    }
    #[test]
    fn the_host_may_use_the_meter() {
        let late = Arc::new(|| within(units(5), || while spend(1) {}).why.is_none() || left() != ENDLESS);
        let r = within(Limits { late: Some(late), units: Some(1 << 30), ..Limits::default() }, || spend(1 << 23) && spend(1 << 23));
        assert!(r.value && r.why.is_none());
        assert_eq!(r.units, 1 << 24);
    }
    /// A process that already uses a lot can still allow a small computation a little.
    #[test]
    fn memory_is_counted_from_the_start() {
        let uses = Arc::new(AtomicU64::new(300));
        let of = uses.clone();
        let lim = |b| Limits { bytes: Some(b), units: Some(1 << 40), used: Some(Arc::new({ let u = of.clone(); move || u.load(Relaxed) })), ..Limits::default() };
        let r = within(lim(1000), || {
            assert!(within(Limits { used: None, ..lim(64) }, || spend(1 << 25)).value);
            uses.store(400, Relaxed);
            let r = within(Limits { used: None, ..lim(64) }, || { uses.store(500, Relaxed); spend(1 << 25) });
            (r.why.unwrap().0, stopped())
        });
        assert_eq!((r.value, r.why), ((Why::Memory, false), None));
    }
}
