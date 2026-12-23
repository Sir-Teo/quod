//! How sure Quod is of a result, and why. "Proved" can be reached in two ways only: with a
//! [`Proof`], which nothing but the checker can make, or as a definition. No branch of the
//! answer layer can award it by falling through.
use crate::conditions::tidy_condition;
use quod_check::Proof;
use quod_expr::Expr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grade {
    /// An exact argument was completed by the checker, or the value is a definition.
    Proved,
    /// Agrees with an independent numerical test; not a proof.
    Checked,
    /// No independent check applies or none succeeded.
    Unverified,
    /// Nothing was claimed: the input itself, a picture, or a definition.
    NoClaim,
}
impl Grade {
    pub fn name(self) -> &'static str {
        match self {
            Grade::Proved => "proved",
            Grade::Checked => "checked",
            Grade::Unverified => "unverified",
            Grade::NoClaim => "none",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Verdict {
    grade: Grade,
    pub reason: String,
    /// What the proof needs beyond both sides being defined. Must be shown.
    pub conditions: Vec<Expr>,
    proof: Option<Proof>,
    against: bool,
}
impl Verdict {
    fn new(grade: Grade, reason: impl Into<String>) -> Verdict {
        Verdict { grade, reason: reason.into(), conditions: vec![], proof: None, against: false }
    }
    pub fn grade(&self) -> Grade {
        self.grade
    }
    /// What was proved, for a reader who wants to know which claim it is.
    pub fn into_proof(self) -> Option<Proof> {
        self.proof
    }
    /// A proof that something equals itself is not an answer, so it earns nothing.
    pub fn proved(p: Proof, reason: impl Into<String>) -> Verdict {
        if p.is_trivial() {
            return Verdict::none("Nothing was changed, so there is nothing to check");
        }
        let mut conditions = vec![];
        for c in p.conditions().iter().flat_map(tidy_condition) {
            if !conditions.contains(&c) {
                conditions.push(c);
            }
        }
        Verdict { conditions, proof: Some(p), ..Verdict::new(Grade::Proved, reason) }
    }
    /// Exact by definition: conversion factors fixed by law, and constants the SI defines,
    /// combined by exact rational arithmetic. Not for measured values.
    pub fn defined(reason: impl Into<String>) -> Verdict {
        Verdict::new(Grade::Proved, reason)
    }
    pub fn checked(reason: impl Into<String>) -> Verdict {
        Verdict::new(Grade::Checked, reason)
    }
    pub fn unverified(reason: impl Into<String>) -> Verdict {
        Verdict::new(Grade::Unverified, reason)
    }
    /// An independent test gives something else.
    pub fn against(reason: impl Into<String>) -> Verdict {
        Verdict::unverified(reason).contradicted()
    }
    pub fn contradicted(self) -> Verdict {
        Verdict { against: true, ..self }
    }
    pub fn is_contradicted(&self) -> bool {
        self.against
    }
    /// Nothing is claimed.
    pub fn none(reason: impl Into<String>) -> Verdict {
        Verdict::new(Grade::NoClaim, reason)
    }
}
