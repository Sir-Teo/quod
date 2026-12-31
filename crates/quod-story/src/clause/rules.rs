//! What a clause can say beside its verb. Every topic has a file of its own with one rule that looks at the clause and either
//! reads all of it (true), or leaves it as it is (false), or says why it is not read. A new topic is a new file and one line here.
use super::When;
use crate::grammar::Pp;
use crate::refer::{Reader, R};

pub type Rule = for<'a, 'b, 'c> fn(&'a mut Reader<'c>, &'b mut Vec<Pp>, &'b mut When) -> R<bool>;
/// The first rule that takes the clause has it
pub(super) const RULES: &[(&str, Rule)] = &[
    ("numbers that are looked for", |r, p, t| r.puzzle(p, t)),
    ("an average that is told", |r, p, t| r.average(p, t)),
    ("two kinds with legs or wheels", |r, p, t| r.heads(p, t)),
    ("several who do the same work", |r, p, t| r.crew(p, t)),
    ("how many are needed for all", |r, p, t| r.fits(p, t)),
    ("so much of one for so much of another", |r, p, t| r.steady(p, t)),
    ("work that is paid by the hour", |r, p, t| r.wages(p, t)),
    ("a bill that is shared", |r, p, t| r.split_bill(p, t)),
    ("forms", |r, p, t| r.shape(p, t)),
    ("shares and ratios", |r, p, t| r.share_or_ratio(p, t)),
    ("whether it is enough", |r, p, t| r.enough(p, t)),
    ("what is kept", |r, p, t| r.kept(p, t)),
    ("a part by its name", |r, p, t| r.part_named(p, t)),
    ("tickets for old and young", |r, p, t| r.fares(p, t)),
    ("so much once and so much for each", |r, p, t| r.tariff(p, t)),
    ("percent up and down", |r, p, t| r.percent(p, t)),
];
