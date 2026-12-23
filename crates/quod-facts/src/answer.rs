//! What an answer carries, and how sources are combined into one.

use crate::data::{source, Source};
use crate::value::{Form, Value};
use quod_num::Rat;
use std::fmt;

/// How far an answer can be trusted. Quod never calls a looked-up fact "proved".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// True by definition or by counting: the speed of light in m/s, a balanced equation.
    Exact,
    /// Read from the named source, which Quod can't check against the world.
    Sourced,
    /// Worked out from sourced facts with ranges: right if the sources' ranges are.
    Derived,
    /// A model or an undated figure is involved; the reason says which.
    Estimate,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Exact => "exact",
            Status::Sourced => "sourced",
            Status::Derived => "derived",
            Status::Estimate => "estimate",
        }
    }
}

/// One source's word on one thing.
#[derive(Clone, Debug)]
pub struct Receipt {
    /// "population of France"
    pub claim: String,
    /// the figure as the source prints it, with its unit
    pub value: String,
    /// the same as numbers, for figures
    pub number: Option<Value>,
    /// what the range of `number` means, in a sentence
    pub means: String,
    /// "2025", "2022 adjustment"; "undated" when the source doesn't say
    pub valid: String,
    pub source: Source,
}

#[derive(Clone, Debug, Default)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Clone, Debug)]
pub struct FactAnswer {
    /// How the question was read: "population of France".
    pub reading: String,
    /// "constant", "element", "compound", "equation", "amount", "body", "country", "city", "ranking", "comparison"
    pub kind: &'static str,
    /// The answer in one line.
    pub text: String,
    /// The answer as a number with its range, when it is one.
    pub value: Option<Value>,
    /// What the range means. Empty when there is no number.
    pub range_means: String,
    /// When the answer holds.
    pub valid: String,
    pub status: Status,
    /// One sentence saying why the status is what it is.
    pub reason: String,
    pub notes: Vec<String>,
    pub steps: Vec<String>,
    pub table: Option<Table>,
    /// Yearly figures for a chart, oldest first.
    pub series: Vec<(i32, Value)>,
    pub receipts: Vec<Receipt>,
}

impl FactAnswer {
    pub(crate) fn new(kind: &'static str, reading: String, text: String, status: Status, reason: impl Into<String>) -> FactAnswer {
        FactAnswer {
            reading,
            kind,
            text,
            value: None,
            range_means: String::new(),
            valid: String::new(),
            status,
            reason: reason.into(),
            notes: vec![],
            steps: vec![],
            table: None,
            series: vec![],
            receipts: vec![],
        }
    }
}

/// Plain text, as a terminal would show it.
impl fmt::Display for FactAnswer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "read as  {}\n\n  {}\n", self.reading, self.text)?;
        if let Some(v) = self.value.as_ref().filter(|v| v.lo != v.hi) {
            writeln!(f, "range    {} ({})", v.show_range(), self.range_means)?;
        }
        if !self.valid.is_empty() {
            writeln!(f, "valid    {}", self.valid)?;
        }
        if let Some(t) = &self.table {
            for r in std::iter::once(&t.columns).chain(&t.rows) {
                writeln!(f, "  {}", r.join(" | "))?;
            }
        }
        for s in &self.steps {
            writeln!(f, "  {s}")?;
        }
        writeln!(f, "[{}] {}", self.status.name(), self.reason)?;
        for n in &self.notes {
            writeln!(f, "note: {n}")?;
        }
        for r in &self.receipts {
            writeln!(f, "source: {} = {} ({}) - {}, {}, fetched {}", r.claim, r.value, r.valid, r.source.name, r.source.licence, r.source.retrieved)?;
        }
        Ok(())
    }
}

pub(crate) const ROUNDING: &str = "the source states no uncertainty; the range is only the rounding of its printed figure";
pub(crate) const NONE_STATED: &str = "the source states no uncertainty, so treat the last digits with care";
pub(crate) const SPREAD: &str = "the spread between sources, which disagree";
pub(crate) const SIGMA: &str = "one standard uncertainty: the true value is expected in this range about two times in three";
pub(crate) const NORMAL: &str = "normal samples are expected to lie in this range";

pub(crate) fn receipt(claim: &str, value: String, number: Option<Value>, means: &str, valid: &str, src: &str) -> Receipt {
    Receipt { claim: claim.into(), value, number, means: means.into(), valid: valid.into(), source: source(src) }
}

/// "0.330103+-0.000021e24" as "(0.330103 ± 0.000021) × 10^24"
pub(crate) fn as_printed(s: &str) -> String {
    let t = s.replace("+-", " ± ");
    match t.split_once('e') {
        Some((m, e)) if m.contains('±') => format!("({m}) × 10^{e}"),
        Some((m, e)) => format!("{m} × 10^{e}"),
        None => t,
    }
}

/// A receipt for a printed figure.
pub(crate) fn printed(claim: &str, s: &str, unit: &str, valid: &str, src: &str) -> Option<Receipt> {
    let (v, form) = Value::printed(s, unit)?;
    let means = match (form, src) {
        (Form::PlusMinus, "codata") => SIGMA,
        (Form::PlusMinus | Form::Interval, "ciaaw") => NORMAL,
        (Form::PlusMinus, _) => "uncertainty published by the source",
        (Form::Cut, _) => "exact, with the digits cut off in print",
        _ => ROUNDING,
    };
    let shown = if form == Form::Plain { crate::value::with_unit(&crate::value::plain(&v.mid, 15), unit) } else { crate::value::with_unit(&as_printed(s), unit) };
    Some(receipt(claim, shown, Some(v), means, valid, src))
}

/// The first receipt leads. Others that agree within the ranges only confirm it; if one
/// doesn't, the range grows to hold them all and the note says how far apart they are.
///
/// Returns the figure with its range, what the range means, that note, and whether the
/// sources are a percent or more apart.
pub(crate) fn combine(rs: &[Receipt]) -> Option<(Value, String, Option<String>, bool)> {
    let lead = rs.iter().find(|r| r.number.is_some())?;
    let v = lead.number.clone()?;
    let others: Vec<&Value> = rs.iter().filter_map(|r| r.number.as_ref()).collect();
    if others.iter().all(|o| o.overlaps(&v)) {
        return Some((v, lead.means.clone(), None, false));
    }
    let h = others.iter().fold(v.clone(), |a, b| a.hull(b));
    let (lo, hi) = others.iter().fold((v.mid.clone(), v.mid.clone()), |(a, b), o| (a.min(o.mid.clone()), b.max(o.mid.clone())));
    let far = lo <= Rat::zero() || &hi * &Rat::from(100) >= &lo * &Rat::from(101);
    let note = if lo > Rat::zero() {
        let pct = &(&(&hi / &lo) - &Rat::from(1)) * &Rat::from(100);
        format!("The sources disagree by {}%: they give {} to {}.", crate::value::plain(&pct, 2), crate::value::plain(&lo, 12), crate::value::with_unit(&crate::value::plain(&hi, 12), &v.unit))
    } else {
        format!("The sources disagree: they give {} to {}.", crate::value::plain(&lo, 12), crate::value::with_unit(&crate::value::plain(&hi, 12), &v.unit))
    };
    Some((h, SPREAD.into(), Some(note), far))
}
