//! Check my work: read someone's worked solution and say, line by line, what follows.
//!
//! The rule of iron: a line is marked [`Status::Breaks`] only together with a counterexample
//! that was verified exactly (rational arithmetic) or with a proved error bound (interval
//! arithmetic). It is marked [`Status::Follows`] only when `quod_check` proved it, or when a
//! complete case analysis built on that checker did. Anything weaker has its own label.
//!
//! Variables are real numbers unless the working itself uses i. When notation is ambiguous
//! (log, degrees, 1/2x) a line is called wrong only if it is wrong in every reading.
//!
//! A line that contains a word this crate doesn't know is never called wrong, and neither is
//! the line after one that couldn't be read.
//!
//! How often right work was called wrong on texts never seen before: 12 of 170 for a second reader
//! who looked for unusual styles (`tests/adversary2.txt`), 1 in 50 and 1 in 60 on ordinary school
//! algebra before that. Those cases are fixed, but expect such rates on unfamiliar styles, always
//! because a line was misread; the witness and [`Check::read_as`] show how it was read.
//!
//! An equation that stands alone and is not true for every value, such as x^6/x^2 = x^3, is
//! [`Status::Conditional`]: it may be a wrong rule or something to solve. x^2 < 9 followed by
//! x < 3 is marked as a break, although it is a true implication, because a solution is expected.
//!
//! ```
//! let r = quod_work::check_work("2x + 3 = 11\n2x = 14\nx = 7");
//! assert_eq!(r.first_break, Some(2));
//! assert_eq!(r.lines[2].status, quod_work::Status::Follows); // from the line before it
//! ```
#![forbid(unsafe_code)]
mod calc;
mod decide;
mod flow;
mod read;
mod real;
mod slips;
mod text;
pub use slips::{Slip, ALL as SLIPS};

/// What was found out about a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// A starting point: nothing to check.
    Given,
    /// Proved from the line it is compared with.
    Follows,
    /// Agrees at every point tested, but not proved.
    Checked,
    /// True only under a condition the working doesn't state.
    Conditional,
    /// Wrong, with a verified counterexample.
    Breaks,
    /// Not settled either way; the reason says why.
    CannotTell,
    /// Words, or a formula that makes no claim.
    Prose,
}
impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Given => "given",
            Status::Follows => "follows",
            Status::Checked => "checked",
            Status::Conditional => "conditional",
            Status::Breaks => "breaks",
            Status::CannotTell => "cannot-tell",
            Status::Prose => "prose",
        }
    }
    /// How strongly the status demands attention; a line takes the status of its worst part.
    fn rank(self) -> u8 {
        match self {
            Status::Prose => 0,
            Status::Given => 1,
            Status::Follows => 2,
            Status::Checked => 3,
            Status::CannotTell => 4,
            Status::Conditional => 5,
            Status::Breaks => 6,
        }
    }
}
/// A verified counterexample.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Witness {
    /// Values of the letters, such as ("x", "3").
    pub at: Vec<(String, String)>,
    /// The two values that should have been equal, when the claim is an equality.
    pub left: Option<String>,
    pub right: Option<String>,
    /// These values solve the line before, so showing them may give the answer away.
    pub solution: bool,
}
/// The verdict on one claim in a line.
#[derive(Clone, Debug)]
pub struct Check {
    /// The claim as Quod read it.
    pub read_as: String,
    pub status: Status,
    /// One or two plain sentences.
    pub why: String,
    /// Conditions under which the claim holds, such as "x ≠ 1".
    pub when: Vec<String>,
    pub witness: Option<Witness>,
    /// Solutions of the earlier line that this line misses. Left empty when `invented` already
    /// shows the slip, so that the right answer stays with the student.
    pub lost: Vec<String>,
    /// Values this line allows that don't solve the earlier line.
    pub invented: Vec<String>,
    /// Something to watch even though the step is fine.
    pub caution: Option<String>,
    /// The kind of slip, when it was recognised.
    pub slip: Option<Slip>,
}
impl Check {
    pub(crate) fn new(status: Status, why: impl Into<String>) -> Check {
        Check { read_as: String::new(), status, why: why.into(), when: vec![], witness: None, lost: vec![], invented: vec![], caution: None, slip: None }
    }
}
#[derive(Clone, Debug)]
pub struct LineReport {
    /// Line number in the pasted text, from 1.
    pub number: usize,
    pub source: String,
    pub status: Status,
    pub checks: Vec<Check>,
    /// The earlier line this one was judged against.
    pub compared_to: Option<usize>,
    /// True after the first break: the verdict is relative to the line before, which already
    /// rests on a wrong step.
    pub after_break: bool,
}
#[derive(Clone, Debug)]
pub struct Report {
    pub lines: Vec<LineReport>,
    /// Number of the first line with a verified error.
    pub first_break: Option<usize>,
    pub summary: String,
    /// How ambiguous notation was read, when it mattered.
    pub readings: Vec<String>,
}

const MAX_CHARS: usize = 20_000;
const MAX_LINES: usize = 150;

/// Check pasted working line by line.
pub fn check_work(input: &str) -> Report {
    let empty = |s: &str| Report { lines: vec![], first_break: None, summary: s.into(), readings: vec![] };
    if input.trim().is_empty() {
        return empty("Paste your working, one step per line.");
    }
    if input.chars().count() > MAX_CHARS {
        return empty("This is longer than I can check at once. Paste one problem at a time.");
    }
    let lines = text::read_lines(input);
    if lines.len() > MAX_LINES {
        return empty("This has more lines than I can check at once. Paste one problem at a time.");
    }
    let plain: String = lines.iter().map(|l| l.plain.as_str()).collect::<Vec<_>>().join("\n");
    let base = read::Reading::default();
    let score = |r: &[LineReport]| {
        let n = |s: Status| r.iter().flat_map(|l| &l.checks).filter(|c| c.status == s).count();
        (n(Status::Breaks), n(Status::CannotTell) + n(Status::Conditional))
    };
    let unsettled = |r: &[LineReport]| r.iter().flat_map(|l| &l.checks).filter(|c| c.status == Status::CannotTell).count();
    real::refill();
    let mut best = (base, flow::run(&lines, base));
    // Other readings are tried only when the plain one finds a problem.
    if score(&best.1) != (0, 0) {
        for r in alternatives(&plain) {
            let t = flow::run(&lines, r);
            // a reading that only makes lines unreadable explains nothing
            let better = score(&t).0 < score(&best.1).0 && unsettled(&t) <= unsettled(&best.1);
            if better || (score(&best.1).0 == 0 && score(&t) < score(&best.1)) {
                best = (r, t);
            }
            if score(&best.1) == (0, 0) {
                break;
            }
        }
    }
    let (reading, lines) = best;
    let first_break = lines.iter().find(|l| l.status == Status::Breaks).map(|l| l.number);
    Report { summary: summary(&lines, first_break), first_break, lines, readings: reading.describe() }
}
fn alternatives(s: &str) -> Vec<read::Reading> {
    let word = |w: &str| s.match_indices(w).any(|(i, _)| !s[..i].ends_with(|c: char| c.is_alphabetic()) && !s[i + w.len()..].starts_with('_'));
    let logs: Vec<u32> = if word("log") { vec![0, 10, 2] } else { vec![0] };
    let trig = ["sin", "cos", "tan", "sec", "csc", "cot"].iter().any(|t| s.contains(t));
    let large = s.split(|c: char| !(c.is_ascii_digit() || c == '.')).any(|t| t.parse::<f64>().is_ok_and(|v| v >= 10.0));
    let degs = if trig && large && !s.contains(['π']) && !s.contains("pi") { vec![false, true] } else { vec![false] };
    let c: Vec<char> = s.chars().collect();
    let tight = c.windows(3).any(|w| matches!(w[0], '/' | '^') && (w[1].is_ascii_digit() || w[1] == '-') && w[2].is_ascii_alphanumeric());
    let tight = tight || c.windows(3).any(|w| w[0] == '/' && w[1].is_ascii_alphabetic() && w[2].is_ascii_alphabetic());
    let mut out = vec![];
    for t in if tight { vec![false, true] } else { vec![false] } {
        for &d in &degs {
            for &log in &logs {
                let r = read::Reading { log, degrees: d, tight: t };
                if r != read::Reading::default() {
                    out.push(r);
                }
            }
        }
    }
    out
}
fn summary(lines: &[LineReport], first: Option<usize>) -> String {
    let n = |s: Status| lines.iter().filter(|l| l.status == s).count();
    let judged = lines.len() - n(Status::Prose) - n(Status::Given);
    if let Some(k) = first {
        if !lines.iter().any(|l| l.number < k && !matches!(l.status, Status::Prose | Status::Given)) {
            return format!("Line {k} is the first one that doesn't hold up.");
        }
        return format!("Line {k} is the first one that doesn't hold up. Everything before it was {}.", if lines.iter().take_while(|l| l.number < k).any(|l| matches!(l.status, Status::CannotTell | Status::Conditional | Status::Checked)) { "either proved or marked with what I couldn't settle" } else { "fine" });
    }
    if judged == 0 {
        return "I didn't find a step to check. Write each step on its own line, for example “2x = 6”, then “x = 3”.".into();
    }
    let (open, cond, weak) = (n(Status::CannotTell), n(Status::Conditional), n(Status::Checked));
    let mut s = if open + cond + weak == 0 {
        if judged == 1 { "The step is proved.".to_string() } else { format!("All {judged} steps are proved.") }
    } else {
        "I found no error.".to_string()
    };
    let lines_are = |k: usize| if k == 1 { "1 line".to_string() } else { format!("{k} lines") };
    if open > 0 {
        s += &format!(" I couldn't settle {}.", lines_are(open));
    }
    if cond > 0 {
        s += &format!(" {} true only under a condition.", if cond == 1 { "1 line is".to_string() } else { format!("{cond} lines are") });
    }
    if weak > 0 {
        s += &format!(" {} passed every test but {} not proved.", lines_are(weak), if weak == 1 { "is" } else { "are" });
    }
    s
}

fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
fn array(v: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", v.into_iter().collect::<Vec<_>>().join(","))
}
impl Report {
    pub fn to_json(&self) -> String {
        let opt = |s: &Option<String>| s.as_ref().map_or("null".into(), |s| quote(s));
        let num = |n: Option<usize>| n.map_or("null".to_string(), |n| n.to_string());
        let check = |c: &Check| {
            let w = c.witness.as_ref().map_or("null".to_string(), |w| {
                let at = array(w.at.iter().map(|(k, v)| format!("[{},{}]", quote(k), quote(v))));
                format!("{{\"at\":{at},\"left\":{},\"right\":{},\"solution\":{}}}", opt(&w.left), opt(&w.right), w.solution)
            });
            let s = c.slip.map_or("null".to_string(), |s| format!("{{\"id\":{},\"name\":{},\"note\":{},\"hint\":{}}}", quote(s.id), quote(s.name), quote(s.note), quote(s.hint)));
            let l = |v: &[String]| array(v.iter().map(|s| quote(s)));
            format!(
                "{{\"readAs\":{},\"status\":{},\"why\":{},\"when\":{},\"witness\":{w},\"lost\":{},\"invented\":{},\"caution\":{},\"slip\":{s}}}",
                quote(&c.read_as),
                quote(c.status.name()),
                quote(&c.why),
                l(&c.when),
                l(&c.lost),
                l(&c.invented),
                opt(&c.caution)
            )
        };
        let lines = array(self.lines.iter().map(|l| {
            format!(
                "{{\"number\":{},\"source\":{},\"status\":{},\"comparedTo\":{},\"afterBreak\":{},\"checks\":{}}}",
                l.number,
                quote(&l.source),
                quote(l.status.name()),
                num(l.compared_to),
                l.after_break,
                array(l.checks.iter().map(check))
            )
        }));
        format!("{{\"summary\":{},\"firstBreak\":{},\"readings\":{},\"lines\":{lines}}}", quote(&self.summary), num(self.first_break), array(self.readings.iter().map(|s| quote(s))))
    }
    /// Plain text for a terminal.
    pub fn to_text(&self) -> String {
        let mut o = String::new();
        for r in &self.readings {
            o += &format!("{r}\n");
        }
        for l in &self.lines {
            o += &format!("{:>3}  {:<11}  {}\n", l.number, l.status.name(), l.source);
            for c in l.checks.iter().filter(|c| c.status.rank() >= Status::Follows.rank() || c.caution.is_some()) {
                o += &format!("     {}\n", c.why);
                if !c.when.is_empty() && c.status == Status::Follows {
                    o += &format!("     Holds when {}.\n", c.when.join(" and "));
                }
                if let Some(t) = &c.caution {
                    o += &format!("     Watch out: {t}\n");
                }
                if let Some(s) = &c.slip {
                    o += &format!("     {}: {}\n     Hint: {}\n", s.name, s.note, s.hint);
                }
            }
        }
        o + &format!("\n{}\n", self.summary)
    }
}
