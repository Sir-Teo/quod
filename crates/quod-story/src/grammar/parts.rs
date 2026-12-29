//! What phrases and clauses are made of.
use crate::words::Unit;
use quod_num::Rat;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Amt {
    #[default]
    No,
    Num(Rat),
    /// 3 kg, 20 euros
    Unit(Rat, Unit),
    /// Told without a number
    Some,
    Ask,
    AskUnit(Unit),
    /// A share or a multiple of what stands in `of`
    Part(Rat),
    AskPart(bool),
    /// 3 times as many as; the other side stands in `than`
    Times(Rat),
    AskTimes,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Per { #[default] No, Each, Of(Box<Np>) }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Np {
    /// a, the, this, each, all, which, what
    pub det: String,
    pub amt: Amt,
    /// 1: more, -1: fewer
    pub more: i8,
    /// "than Tom has now"
    pub now: bool,
    /// "than Tom was 3 years ago", "than Tom had last week": the time back, or nothing if it is not known how long
    pub back: Option<Option<(Rat, Unit)>>,
    /// "3 pens more": the word stands behind; "another 3"
    pub behind: bool,
    pub another: bool,
    /// The other 6, the rest
    pub other: bool,
    pub marks: Vec<String>,
    pub noun: String,
    pub many: bool,
    pub known: bool,
    pub pron: String,
    pub name: String,
    pub time: Option<(i64, bool)>,
    pub nth: Option<i64>,
    /// A 50 dollar note, a 2 litre jug
    pub size: Option<(Rat, Unit)>,
    pub of: Option<Box<Np>>,
    pub own: Option<Box<Np>>,
    pub than: Option<Box<Np>>,
    pub per: Per,
    pub post: Vec<Pp>,
    pub rel: Vec<Clause>,
    pub and: Vec<Np>,
    /// "got 18 words right"
    pub state: String,
    /// 3 to 2, 3:2:1, one part
    pub ratio: Vec<Rat>,
    pub at: (usize, usize),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Pp { pub prep: String, pub np: Np }
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Deg { #[default] Plain, More, Most, As }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Adj {
    pub word: String,
    pub deg: Deg,
    pub by: Amt,
    pub times: Option<Rat>,
    pub ask_times: bool,
    pub than: Option<Box<Np>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Tense { #[default] Now, Past, Will }
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Wh { #[default] No, Amount, When, Which }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Clause {
    pub subj: Option<Np>,
    pub verb: String,
    pub senses: Vec<usize>,
    pub tense: Tense,
    pub not: bool,
    pub modal: String,
    pub passive: bool,
    pub perfect: bool,
    pub objs: Vec<Np>,
    pub adj: Option<Adj>,
    pub pps: Vec<Pp>,
    pub advs: Vec<String>,
    pub to: Option<Box<Clause>>,
    pub wh: Wh,
    /// "..., in cm?": the unit that the answer has to have; a word can name two
    pub unit: Vec<Unit>,
    /// after, when, if: a clause that comes with this one
    pub link: String,
    /// ", half as many as Milan": it says more about the amount before
    pub same: bool,
    /// It gives the reason: "because she bought 6"
    pub cause: bool,
    /// The verb was left out and taken from the clause before
    pub short: bool,
    pub at: (usize, usize),
}
pub(super) type Ways<T> = Vec<(T, usize)>;
pub struct TooMany;
