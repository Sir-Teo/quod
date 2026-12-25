//! The checker of proof files. It reads a file as described in `proof/FORMAT.md`, checks every step, and says in its own
//! words what was proved, or names the first line with a fault. The section numbers in this crate are those of that text.
//!
//! What has to be right for the answer to be right, in a good order for reading:
//!
//! - `term.rs`: kinds and expressions, putting in, when two expressions are the same;
//! - `number.rs`, `multiply.rs`: whole numbers of any length, and multiplying out;
//! - `core.rs`: the ten rules. A `Theorem` cannot be made anywhere else;
//! - `read.rs`: from the text to expressions and steps;
//! - `door.rs`: what is asked of a result before it is shown;
//! - `say.rs`: the sentence for the reader.
//!
//! There is one door, [`check`]. Nothing here searches, guesses, or depends on another crate.
#![forbid(unsafe_code)]

mod core;
mod door;
mod multiply;
mod number;
mod read;
mod say;
mod term;

pub use say::Shown;
use std::fmt;

/// The reasons for a refusal, section 12, and `Stopped`: this checker gave up, which says nothing about the file
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    First, Sign, Label, Bracket, Line, Name, Taken, Unknown, Number, Kind, Letter, Supposed, Form, Premise, Place, Differ, Positive,
    Meaning, Condition, Example, Nothing, End, Limit, Stopped,
}

/// The line that failed, and why
#[derive(Clone, Debug)]
pub struct Fault {
    pub line: usize,
    pub reason: Reason,
    pub why: String,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.reason {
            Reason::Stopped => write!(f, "NO ANSWER, the checker gave up in line {}: {}", self.line, self.why),
            reason => write!(f, "REFUSED in line {}: {} {}", self.line, format!("{reason:?}").to_uppercase(), self.why),
        }
    }
}

/// How much a file may cost. `default()` holds the limits of the format, section 11. With less, more files are refused
#[derive(Clone, Debug)]
pub struct Limits {
    /// Bytes of the file
    pub signs: usize,
    /// Work, counted as section 11 says
    pub work: u64,
    /// Units of multiplying out, section 7
    pub units: u64,
    /// What this checker does and the format does not count. When it is used up the answer is `Stopped` and not a refusal
    pub own: u64,
}

impl Default for Limits {
    fn default() -> Self { Limits { signs: 4_000_000, work: 100_000_000, units: 20_000_000, own: 3_000_000_000 } }
}

/// Checks a whole file: all its results in their order, or the first fault
pub fn check(text: impl AsRef<[u8]>, limits: &Limits) -> Result<Vec<Shown>, Fault> { read::file(text.as_ref(), limits) }

/// A fault before it is known in which line it stands
#[derive(Debug)]
struct Bad(Reason, String);
type Res<T> = Result<T, Bad>;

fn bad<T>(reason: Reason, why: impl Into<String>) -> Res<T> { Err(Bad(reason, why.into())) }

fn refuse_if(fault: bool, reason: Reason, why: &str) -> Res<()> { if fault { bad(reason, why) } else { Ok(()) } }

/// Counts what the file costs
struct Meter {
    work: u64,
    units: u64,
    own: u64,
    /// While the door and the sentences are made, work is not counted for the file but as our own
    ours: bool,
    /// How deep putting in has led to more putting in
    nested: u32,
    /// The number of the next letter that no file has
    fresh: u32,
}

/// Letters of the file are counted from 0, new ones of the door from here
const FRESH: u32 = 1 << 31;

impl Meter {
    fn new(limits: &Limits) -> Self {
        Meter { work: limits.work, units: limits.units, own: limits.own, ours: false, nested: 0, fresh: FRESH }
    }

    fn take(left: &mut u64, n: u64, reason: Reason, why: &str) -> Res<()> {
        refuse_if(*left < n, reason, why)?;
        *left -= n;
        Ok(())
    }

    fn work(&mut self, n: u32) -> Res<()> {
        if self.ours { self.own(n as u64) } else { Self::take(&mut self.work, n as u64, Reason::Limit, "The file needs too much work") }
    }

    fn units(&mut self, n: u64) -> Res<()> { Self::take(&mut self.units, n, Reason::Limit, "Multiplying out takes too many units") }

    fn own(&mut self, n: u64) -> Res<()> { Self::take(&mut self.own, n, Reason::Stopped, "It takes too much time") }

    /// The number of a letter that stands nowhere yet
    fn fresh(&mut self) -> u32 {
        self.fresh += 1;
        self.fresh
    }
}
