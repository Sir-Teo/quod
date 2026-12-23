//! What every function returns: a result, how sure it is, and why, in plain words.
use crate::ralg::RealAlg;
use quod_expr::Expr;

/// How strongly a result is established.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Proved exactly; the certificate re-checks it.
    Exact,
    /// Guaranteed bounds (every digit shown is correct).
    Enclosure,
    /// Evidence, not proof.
    Estimate,
    /// No answer, with the reason.
    Refused,
}
/// A point given by exact coordinates.
pub type Assignment = Vec<(Expr, RealAlg)>;

/// Evidence that `verify` can re-check independently.
#[derive(Clone, Debug, Default)]
pub struct Certificate {
    /// The statement as given (quantifier-free statements are re-evaluated directly).
    pub statement: Option<Expr>,
    /// One sample point per cell of the free variables, with its truth value.
    pub cells: Vec<(Assignment, bool)>,
    /// Univariate polynomials (in the first free variable) whose real roots cut the line,
    /// each with the number of distinct real roots used; re-counted with Sturm sequences.
    pub root_counts: Vec<(Vec<quod_num::Rat>, usize)>,
    /// Identities `lhs == rhs` that must hold exactly (sums of squares, substitutions).
    pub identities: Vec<(Expr, Expr)>,
    /// Points where an expression must take a stated value (minimizers, witnesses).
    pub values: Vec<(Expr, Assignment, RealAlg)>,
    /// Closed forms (cosines of angles, nested roots) with their exact values; the checker
    /// confirms each to 60 digits with rigorous interval arithmetic and then uses the value.
    pub known: Vec<(Expr, RealAlg)>,
    /// A short description of the method.
    pub method: String,
}
#[derive(Clone, Debug)]
pub struct Answer {
    pub result: Expr,
    pub status: Status,
    /// One sentence a teenager can read.
    pub reason: String,
    /// How the input was understood.
    pub read_as: Vec<String>,
    /// A point where the statement is true, if one was found.
    pub witness: Option<Assignment>,
    /// A point where the statement is false, if one was found.
    pub counterexample: Option<Assignment>,
    pub certificate: Certificate,
    /// Extra results by name (for example "attained" -> True).
    pub extra: Vec<(String, Expr)>,
}
impl Answer {
    pub fn refused(reason: impl Into<String>) -> Answer {
        Answer {
            result: Expr::sym("$Failed"),
            status: Status::Refused,
            reason: reason.into(),
            read_as: vec![],
            witness: None,
            counterexample: None,
            certificate: Certificate::default(),
            extra: vec![],
        }
    }
    pub fn from_refusal(r: crate::budget::Refusal) -> Answer {
        Answer::refused(r.to_string())
    }
}
/// Run a public entry point under the budget rules; a call in which some routine had to
/// stop early is refused as a whole.
pub fn guarded(f: impl FnOnce() -> Answer) -> Answer {
    crate::budget::entry(|| {
        let a = f();
        if crate::budget::poisoned() {
            Answer::refused("This can be decided exactly, but it needs more work than the limit allows.")
        } else {
            a
        }
    })
}
/// An assignment as {x -> value, ...}.
pub fn rules(a: &Assignment) -> Expr {
    Expr::list(a.iter().map(|(x, v)| Expr::call("Rule", vec![x.clone(), crate::radical::to_expr(v)])).collect())
}
