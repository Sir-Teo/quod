//! Everyday mathematics for Quod: statistics, chance, money, dates, time, speed, ratios and
//! percentages, asked in plain English.
//!
//! ```
//! let a = quod_life::ask("probability of 3 heads in 5 flips", None).unwrap().unwrap();
//! assert_eq!(a.exact.as_deref(), Some("5/16"));
//! ```
//!
//! [`ask`] returns None when a text is not clearly about these topics, `Some(Err(..))` when it is
//! but cannot be answered (with one sentence saying why), and otherwise a [`LifeAnswer`].
//! Every word of the question must be accounted for: a word that was not understood is reported,
//! never skipped.
//!
//! The mathematics can be used without the language: [`date`], [`stats`], [`dist`], [`chance`],
//! [`special`] (rigorous gamma, beta and normal functions) and [`finance`].
#![forbid(unsafe_code)]
mod ask_chance;
mod ask_date;
mod ask_dist;
mod ask_money;
mod ask_rate;
mod ask_stats;
pub mod chance;
pub mod date;
pub mod dist;
pub mod finance;
pub mod num;
pub mod special;
pub mod stats;
mod text;

pub use date::Date;
use num::{pct, pretty, sig, Num};
use quod_num::Rat;

/// How strongly the number is backed. What it assumes about the world is in `assumptions`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// Computed in whole numbers and fractions with no rounding before the last step.
    Exact,
    /// A real number computed with a guaranteed error bound; every digit shown is right.
    Enclosed,
    /// The arithmetic is right, but the method or a stated convention is itself approximate.
    Estimate,
}
impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Exact => "exact",
            Status::Enclosed => "enclosed",
            Status::Estimate => "estimate",
        }
    }
}
/// The answer for a program to use.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Exact and unrounded. For money this is the amount before rounding to cents.
    Rational(Rat),
    /// Certainly between the two ends of the enclosure
    Real(Num),
    /// An interval, such as a confidence interval: its two ends
    Between(Num, Num),
    Date(Date),
    /// Seconds after midnight, and how many days later (or earlier) that is
    Clock { seconds: i64, day: i64 },
    /// Seconds
    Duration(Rat),
    /// Several results; see `table`
    Table,
    Words,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub what: String,
    pub math: String,
}
/// What the answer would be under another common reading or convention.
#[derive(Clone, Debug, PartialEq)]
pub struct Alternative {
    pub reading: String,
    pub result: String,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Table {
    pub head: Vec<String>,
    pub rows: Vec<Vec<String>>,
}
/// A bar for each label, for histograms and distributions.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub label: String,
    pub height: f64,
    /// Whether the bar belongs to the event asked about
    pub marked: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LifeAnswer {
    pub title: String,
    /// The question as it was understood, in a full phrase
    pub read_as: String,
    /// The headline, ready to show: `$1,798.65`, `5/16`, `Wednesday, 5 March 2025`
    pub result: String,
    pub value: Value,
    /// The exact value for people: `5/16`, `√10/2`, `9/2·e^(-3)`
    pub exact: Option<String>,
    /// The same in Wolfram-style notation, ready for the engine's parser
    pub expr: Option<String>,
    pub decimal: Option<String>,
    pub steps: Vec<Step>,
    /// Conventions used
    pub notes: Vec<String>,
    /// What must be true of the world for the answer to apply
    pub assumptions: Vec<String>,
    pub alternatives: Vec<Alternative>,
    pub table: Option<Table>,
    pub bars: Vec<Bar>,
    pub status: Status,
    /// One sentence saying what `status` rests on
    pub reason: String,
}
const EXACT: &str = "Worked out in exact fractions, with no rounding along the way";
const ENCLOSED: &str = "Computed with a guaranteed error bound, so every digit shown is right";

impl LifeAnswer {
    pub(crate) fn new(title: &str, read_as: impl Into<String>) -> LifeAnswer {
        LifeAnswer {
            title: title.into(), read_as: read_as.into(), result: String::new(), value: Value::Words, exact: None, expr: None, decimal: None,
            steps: vec![], notes: vec![], assumptions: vec![], alternatives: vec![], table: None, bars: vec![], status: Status::Exact, reason: EXACT.into(),
        }
    }
    /// A plain number, exact or enclosed.
    pub(crate) fn number(mut self, v: &Num) -> Self {
        match v.as_rat() {
            Some(x) => {
                self.exact = Some(x.to_string());
                self.expr = Some(x.to_string());
                let t = num::terminating(x, 10);
                self.result = t.as_deref().map_or_else(|| x.to_string(), num::group);
                self.decimal = (!x.is_int()).then(|| t.unwrap_or_else(|| sig(x, 10)));
                self.value = Value::Rational(x.clone());
            }
            None => {
                let d = v.dec(10);
                if !v.form.is_empty() {
                    self.exact = Some(pretty(&v.form));
                    self.expr = Some(v.form.clone());
                }
                self.result = d.clone();
                self.decimal = Some(d);
                self.value = Value::Real(v.clone());
                self.enclosed();
            }
        }
        self
    }
    pub(crate) fn rat(self, x: &Rat) -> Self {
        self.number(&Num::exact(x.clone()))
    }
    /// A probability: fraction, decimal, percentage and "1 in N".
    pub(crate) fn chance(mut self, v: &Num) -> Self {
        self = self.number(v);
        let p = v.mid();
        if v.as_rat().is_some_and(|x| x.is_zero() || x.is_one()) {
            self.result = if p.is_zero() { "0 (impossible)".into() } else { "1 (certain)".into() };
            return self;
        }
        let d = v.prob(10);
        self.result = match v.as_rat() {
            Some(x) if x.to_string().len() <= 24 => x.to_string(),
            _ => d.clone(),
        };
        self.decimal = Some(d);
        // Percentages and "1 in N" only where they cannot mislead
        if v.lo > Rat::from(0) && v.prob(4) == v.dec(4) {
            let scaled = v.scale(&Rat::from(100), "").dec(5);
            let mut s = format!("That is {scaled}%");
            let n = p.recip();
            if n >= Rat::from(2) {
                let one_in = if n < Rat::from(10) { num::fixed(&n, 1).trim_end_matches(".0").to_string() } else { sig(&n, 3) };
                let exact = Rat::parse(&one_in).is_some_and(|k| v.is_exact() && k == n);
                s += &format!(", {}1 in {}", if exact { "" } else { "about " }, if one_in.contains('×') { one_in } else { num::group(&one_in) });
            }
            self.notes.push(s);
        } else if self.exact.as_ref().is_some_and(|e| e.len() > 24) && v.is_exact() {
            self.notes.push(format!("That is {} (rounded)", pct(&p)));
        }
        self
    }
    /// An exact amount of money, rounded to the cent for show.
    pub(crate) fn cash(mut self, x: &Rat, cur: Option<char>) -> Self {
        self.value = Value::Rational(x.clone());
        self.result = num::money(x, cur);
        let places = if cur == Some('¥') { 0 } else { 2 };
        let long = x.to_string().len() > 40;
        if !long {
            self.exact = Some(x.to_string());
            self.expr = Some(x.to_string());
        }
        self.decimal = Some(num::fixed(x, places));
        if &num::round_to(x, places as i64) != x {
            self.notes.push(format!("Rounded to the nearest {} at the very end; before rounding it is {}...", if places == 0 { "whole unit" } else { "cent" }, trunc(x)));
        }
        self
    }
    pub(crate) fn enclosed(&mut self) {
        if self.status == Status::Exact {
            self.status = Status::Enclosed;
            self.reason = ENCLOSED.into();
        }
    }
    pub(crate) fn estimate(mut self, why: &str) -> Self {
        self.status = Status::Estimate;
        self.reason = why.into();
        self
    }
    pub(crate) fn words(mut self, s: impl Into<String>) -> Self {
        self.result = s.into();
        self
    }
    /// Text after the headline, such as a unit.
    pub(crate) fn unit(mut self, u: &str) -> Self {
        self.result = format!("{} {u}", self.result);
        self
    }
    pub(crate) fn step(mut self, what: impl Into<String>, math: impl Into<String>) -> Self {
        self.steps.push(Step { what: what.into(), math: math.into() });
        self
    }
    pub(crate) fn note(mut self, s: impl Into<String>) -> Self {
        self.notes.push(s.into());
        self
    }
    pub(crate) fn assume(mut self, s: impl Into<String>) -> Self {
        self.assumptions.push(s.into());
        self
    }
    /// Recorded only when it differs from the answer given.
    pub(crate) fn alt(mut self, reading: impl Into<String>, result: impl Into<String>) -> Self {
        let result = result.into();
        if result != self.result {
            self.alternatives.push(Alternative { reading: reading.into(), result });
        }
        self
    }
    pub(crate) fn rows(mut self, head: &[&str], rows: Vec<Vec<String>>) -> Self {
        self.table = Some(Table { head: head.iter().map(|s| s.to_string()).collect(), rows });
        self
    }
}
/// The first digits after the point, cut rather than rounded.
fn trunc(x: &Rat) -> String {
    let k = Rat::from(100_000);
    let v = Rat::from((x.abs() * &k).floor()) / k;
    format!("{}{}", if x.is_neg() { "-" } else { "" }, num::fixed(&v, 5))
}

type Out = Option<Result<LifeAnswer, String>>;
type Intent = fn(&mut text::Q) -> Out;

/// Answers an everyday question. `today` is only used by questions that depend on it.
pub fn ask(text: &str, today: Option<Date>) -> Option<Result<LifeAnswer, String>> {
    if text.len() > 60_000 || !text.chars().any(char::is_alphanumeric) || text::foreign(text) {
        return None;
    }
    let plain = text::Q::new(text, false, today);
    let list = text::Q::new(text, true, today);
    // "Twice the probability of a 6" is a sum about another answer
    if matches!(plain.raw(0), "twice" | "double" | "triple" | "thrice" | "half") && (1..4).any(|i| matches!(plain.raw(i), "probability" | "chance" | "odds" | "expected" | "average" | "mean" | "median" | "number" | "how" | "what")) {
        return Some(Err(format!("I answer one question at a time, so ask without “{}” first and then multiply the answer", plain.raw(0))));
    }
    // The reading that left the fewest words over explains a refusal best
    let mut near: Option<(usize, String)> = None;
    let groups: [(&text::Q, &[Intent]); 6] = [
        (&plain, ask_date::INTENTS),
        (&plain, ask_rate::INTENTS),
        (&plain, ask_money::INTENTS),
        (&plain, ask_chance::INTENTS),
        (&list, ask_dist::INTENTS),
        (&list, ask_stats::INTENTS),
    ];
    for (base, intents) in groups {
        for f in intents {
            let mut q = base.clone();
            let Some(out) = f(&mut q) else { continue };
            let left = q.leftover();
            let Some(w) = left.first() else {
                return Some(out.map(|mut a| {
                    a.notes.append(&mut q.notes);
                    a
                }));
            };
            // A lone letter is more likely a variable: leave the text to the algebra engine
            let variable = w.len() == 1 && w.chars().all(|c| c.is_alphabetic());
            if let (false, true, Some(t)) = (variable, near.as_ref().is_none_or(|n| left.len() < n.0), &q.topic) {
                let why = match *w {
                    "′" | "″" => "I can't do arithmetic with feet and inches or minutes and seconds of arc, so please write one plain number, for example 70 inches for 5 feet 10".into(),
                    "…" => "I can fill in a run of whole numbers only when it goes up or down in equal steps and has at most 5,000 numbers, for example 1 to 100 or 2, 4, ..., 50".into(),
                    w => format!("I read this as {t}, but I don't know what to do with “{w}”, and I would rather ask than ignore it. Try leaving it out or saying it another way"),
                };
                near = Some((left.len(), out.err().unwrap_or(why)));
            }
        }
    }
    near.map(|n| Err(n.1))
}
