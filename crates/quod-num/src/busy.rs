//! How long a thread has computed. The clock on the wall also counts what other programs do on the machine, so a limit on
//! it says "slow" of a quick routine as soon as the machine is busy. Tests and tools that judge a routine measure this;
//! people wait by the clock on the wall, and [`crate::work::after`] keeps to that.
//!
//! Linux writes down the processor time of every thread, in nanoseconds, in a file that is read here. Elsewhere it can
//! only be had by calling the system, which takes unsafe code: there it is the clock on the wall after all, and limits in
//! tests hold on a machine with time to spare.
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// A stopwatch on the thread that starts it. Any thread may read it.
#[derive(Clone, Debug)]
pub struct Busy {
    file: Option<PathBuf>,
    from: Duration,
    wall: Instant,
}
/// The time computed, the time spent waiting for a processor, and how often one was given: three zeros mean that this
/// Linux does not count.
fn computed(file: &Path) -> Option<Duration> {
    let t = std::fs::read_to_string(file).ok()?;
    let v: Vec<u64> = t.split_whitespace().filter_map(|w| w.parse().ok()).collect();
    (v.len() == 3 && v[2] > 0).then(|| Duration::from_nanos(v[0]))
}
impl Busy {
    pub fn start() -> Busy {
        let file = std::fs::read_link("/proc/thread-self").ok().map(|t| Path::new("/proc").join(t).join("schedstat"));
        let from = file.as_deref().and_then(computed);
        Busy { file: file.filter(|_| from.is_some()), from: from.unwrap_or_default(), wall: Instant::now() }
    }
    /// So long the thread has computed since. After its end it is the time on the wall.
    pub fn took(&self) -> Duration {
        self.file.as_deref().and_then(computed).map_or_else(|| self.wall.elapsed(), |t| t.saturating_sub(self.from))
    }
    /// What the thread of this stopwatch sends, unless it has computed for `most` without sending anything.
    pub fn wait<T>(&self, from: &Receiver<T>, most: Duration) -> Result<T, RecvTimeoutError> {
        loop {
            match from.recv_timeout(Duration::from_millis(500)) {
                Err(RecvTimeoutError::Timeout) if self.took() < most => {}
                r => return r,
            }
        }
    }
    /// For [`crate::work::set_clock`]: with it, the ten seconds of a question are ten of its own, whoever else is there.
    pub fn seconds() -> f64 {
        static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        let start = START.get_or_init(Instant::now);
        computed(Path::new("/proc/thread-self/schedstat")).unwrap_or_else(|| start.elapsed()).as_secs_f64()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waiting_is_not_computing() {
        let (b, s) = (Busy::start(), Busy::seconds());
        std::thread::sleep(Duration::from_millis(300));
        if b.file.is_some() {
            assert!(b.took() < Duration::from_millis(100) && Busy::seconds() - s < 0.1, "{b:?}");
        }
        let (mut n, wall) = (1u64, Instant::now());
        while b.took() < Duration::from_millis(50) {
            n = std::hint::black_box(n.wrapping_mul(3));
            assert!(wall.elapsed().as_secs() < 60, "it never moves");
        }
        // Another thread can read it, and what it does itself does not count
        let c = b.clone();
        let there = std::thread::spawn(move || c.took()).join().unwrap();
        assert!(there >= Duration::from_millis(50), "{there:?}");
    }
}
