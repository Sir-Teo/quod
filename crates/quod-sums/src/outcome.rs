//! One kind of result for everything in this crate.
use quod_expr::Expr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// An exact argument was carried out or re-checked.
    Exact,
    /// The true value lies in the stated interval.
    Enclosed,
    /// Supported by evidence (numbers or data) but not proved.
    Estimate,
    /// No answer is claimed.
    Refused,
}
#[derive(Clone, Debug)]
pub struct Outcome {
    pub value: Option<Expr>,
    pub status: Status,
    /// How the question was read, in plain words.
    pub read: String,
    /// One sentence saying why the status is what it is.
    pub reason: String,
    /// Where the value holds.
    pub conditions: Vec<Expr>,
    /// Useful facts found on the way: recurrences, certificates, tests used.
    pub notes: Vec<String>,
}
impl Outcome {
    pub fn new(value: Expr, status: Status, reason: impl Into<String>) -> Outcome {
        Outcome { value: Some(value), status, read: String::new(), reason: reason.into(), conditions: vec![], notes: vec![] }
    }
    pub fn exact(value: Expr, reason: impl Into<String>) -> Outcome {
        Outcome::new(value, Status::Exact, reason)
    }
    pub fn estimate(value: Expr, reason: impl Into<String>) -> Outcome {
        Outcome::new(value, Status::Estimate, reason)
    }
    pub fn refused(reason: impl Into<String>) -> Outcome {
        Outcome { value: None, status: Status::Refused, read: String::new(), reason: reason.into(), conditions: vec![], notes: vec![] }
    }
    pub fn read(mut self, s: impl Into<String>) -> Outcome {
        self.read = s.into();
        self
    }
    pub fn when(mut self, c: impl IntoIterator<Item = Expr>) -> Outcome {
        self.conditions.extend(c);
        self
    }
    pub fn note(mut self, s: impl Into<String>) -> Outcome {
        self.notes.push(s.into());
        self
    }
}
