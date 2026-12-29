//! The small world of a story: who and what there is, named quantities with what they measure, and the equations between them.
use crate::solve::{Poly, Whole};
use crate::words::{join, Dims};
use quod_num::Rat;

/// A quantity or a sum of quantities, with what it measures
#[derive(Clone, Debug, PartialEq)]
pub struct Val { pub p: Poly, pub dims: Dims }
impl Val {
    pub fn num(r: Rat) -> Val {
        Val { p: Poly::num(r), dims: Dims::new() }
    }
    pub fn of(r: Rat, dims: Dims) -> Val {
        Val { p: Poly::num(r), dims }
    }
    pub fn mul(&self, o: &Val) -> Val {
        Val { p: self.p.mul(&o.p), dims: join(&self.dims, &o.dims, 1) }
    }
    pub fn times(&self, r: &Rat) -> Val {
        Val { p: Poly::default().add(&self.p, r), dims: self.dims.clone() }
    }
    /// None: a length and a weight have no sum
    pub fn add(&self, o: &Val, times: i64) -> Option<Val> {
        if self.dims != o.dims { return None }
        Some(Val { p: self.p.add(&o.p, &Rat::from(times)), dims: self.dims.clone() })
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Var { pub name: String, pub dims: Dims, pub whole: bool, pub signed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum From {
    /// A clause, by number
    Said(usize),
    /// Taken for granted, and shown
    Assumed(String),
    /// How the quantities belong together
    Rule,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Eq { pub p: Poly, pub from: From }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Kind { pub noun: String, pub marks: Vec<String> }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Ent {
    pub noun: String,
    pub name: String,
    pub marks: Vec<String>,
    pub owner: Option<usize>,
    pub person: bool,
    /// "he", "she" or nothing
    pub gender: String,
    pub many: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Key {
    Stock { who: Option<usize>, kind: Kind },
    Attr { of: usize, what: String },
    /// The price of one, or of one measure
    Price { kind: Kind, dims: Dims },
}
/// One quantity through the story: a level for every moment at which it changes
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub key: Key,
    pub lv: Vec<Val>,
    pub told: Vec<bool>,
    pub changed: bool,
    pub fresh: bool,
    /// Something was taken away
    pub fell: bool,
    pub past: bool,
    pub tags: Vec<String>,
    pub clock: Option<i64>,
    /// How many levels at the front were before the one that was told, and how many at the end are still to come
    pub sooner: usize,
    pub later: usize,
    /// Told with "now", "still" or "left": what happened came before that
    pub stands: bool,
    /// The day or the hour that a level belongs to
    pub at: Vec<(usize, String)>,
    /// The sentence of the last change, and whether it was before the amount that was told
    pub lately: Option<(usize, bool)>,
    /// Something of a wider kind went or came: how many of these was not said
    pub blur: bool,
    /// Told as it is now, and what changed it as past: before or after that?
    pub mixed: bool,
}
impl Line {
    pub fn new(key: Key, lv: Vec<Val>, told: bool, past: bool) -> Line {
        Line { key, lv, told: vec![told], changed: false, fresh: false, fell: false, past, tags: vec![], clock: None, sooner: 0, later: 0, stands: false, at: vec![], lately: None, blur: false, mixed: false }
    }
    /// The level that holds when the story is told
    pub fn now(&self) -> &Val {
        &self.lv[self.lv.len() - 1 - self.later]
    }
}
/// Something that happened, with the amounts in it
#[derive(Clone, Debug, PartialEq)]
pub struct Flow { pub event: String, pub verb: String, pub who: Vec<usize>, pub slots: Vec<(String, Val, Kind)>, pub tags: Vec<String>, pub habit: bool, pub to: Vec<usize>, pub clock: Option<i64> }
/// How many of one kind come with one of another
#[derive(Clone, Debug, PartialEq)]
pub struct Rate { pub of: Kind, pub per: Kind, pub val: Val, pub who: Option<usize>, pub sold: bool,
    /// "can hold 8": and nothing about how many are in it
    pub room: bool,
    /// Said with "hold": so much fits in
    pub cap: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct Part { pub set: Kind, pub all: Val, pub what: String, pub val: Val }
/// Something that begins, lasts and ends
#[derive(Clone, Debug, PartialEq)]
pub struct Span { pub noun: String, pub start: Option<Val>, pub end: Option<Val>, pub dur: Option<Val>, pub sure: bool, pub at: Vec<Rat>,
    /// "should arrive at 14:12": and then it is late
    pub plan: bool }
/// So many things in so many boxes, so many in each, and what is left over
#[derive(Clone, Debug, PartialEq)]
pub struct Pack { pub of: Kind, pub into: Kind, pub total: Val, pub count: Val, pub per: Val, pub rest: Val, pub count_known: bool, pub per_known: bool, pub up: bool, pub rest_asked: bool,
    /// Who shares with others and gets a part too; how many events were told before
    pub with: Option<usize>, pub flows: usize }
#[derive(Clone, Debug, PartialEq)]
pub struct Ask { pub val: Val, pub unit: Option<crate::words::Unit>, pub form: Form, pub noun: String }
#[derive(Clone, Debug, PartialEq)]
pub enum Form { Number, Mean, Percent, Fraction, Clock, Which(Vec<(String, Val)>, bool), Age }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct World {
    pub vars: Vec<Var>,
    pub eqs: Vec<Eq>,
    pub wholes: Vec<Whole>,
    pub ents: Vec<Ent>,
    /// Which phrase brought somebody in: sentence, place in it, who
    pub made: Vec<(usize, (usize, usize), usize)>,
    pub lines: Vec<Line>,
    /// Stocks of a person from which somebody else took without a word on whose they were
    pub guests: Vec<usize>,
    /// Changes of which the story does not say whether they took place: what is gone or came, how much it would be, and
    /// by which event
    pub doubts: Vec<(Val, Val, String)>,
    /// Amounts that the story itself puts elsewhere or into another amount, so that they need no part in an answer: the quantity,
    /// whose they were, the verb
    pub apart: Vec<(usize, Vec<usize>, String)>,
    /// Stocks of which a part went, and only for all of them together it was said how much
    pub split: Vec<usize>,
    /// Who owes, to whom, and how much
    pub debt: Option<(usize, Option<usize>, Val)>,
    /// Which events were told with "of them"; which of them say only where something came from
    pub within: Vec<usize>,
    pub origin: Vec<usize>,
    /// To how many something was given at the last event
    pub heads: Option<Val>,
    /// Phrases without a number that only name something: the preposition, the thing, the verb
    pub named: Vec<(String, String, String)>,
    /// Who does something at a rate, and for which time that was told: 60 for "an hour"
    pub paces: Vec<(Vec<usize>, Rat)>,
    /// What grows or burns down evenly: the quantity, by how much, in which time, and whether the question used it
    pub rises: Vec<(usize, Val, Val, bool)>,
    /// For what one of them was bought
    pub singly: Vec<(Kind, Val)>,
    /// "She wants 5": in all, or 5 more?
    pub wished: bool,
    /// A way that somebody has to go
    pub goal: Option<(Vec<usize>, Val)>,
    /// The amount that was told last, and what "that is" and "which is" speak of
    pub last: Option<(Val, Kind, String)>,
    pub last_who: Vec<usize>,
    pub flows: Vec<Flow>,
    /// Amounts of time, length and so on that were told
    pub told: Vec<Val>,
    pub rates: Vec<Rate>,
    pub parts: Vec<Part>,
    pub spans: Vec<Span>,
    /// What somebody wants or needs
    pub wants: Vec<(Vec<usize>, Kind, Val)>,
    pub asks: Vec<Ask>,
    /// Whom the question is about, its verb, and whether it speaks of the beginning
    pub quest: (Vec<usize>, String, bool),
    /// The kind a bare number belongs to
    pub kind: Option<Kind>,
    pub prons: Vec<(String, usize)>,
    pub money: String,
    /// How each clause was read
    pub read: Vec<(usize, String)>,
    pub packs: Vec<Pack>,
    /// Tax, tip, discount: a share of the bill that comes on top (true) or off
    pub extra: Vec<(String, Rat, bool)>,
    pub bill: Option<Val>,
    /// A price was told without the tax, and somebody has to pay that too
    pub net: bool,
    /// How often "half" was said without "of"
    pub halves: u8,
    /// What the topics keep, each for itself
    pub fits: Option<crate::topic::fits::Fits>,
    /// The equations that hold only for the question: "if 20 stay at home"
    pub supposed: Option<(usize, usize)>,
    pub steady: Option<crate::topic::steady::Steady>,
    pub wages: Option<crate::topic::wages::Wages>,
    /// A bill, how many share it, and whether each pays the same
    pub party: Option<(Val, Val, bool)>,
    pub labour: Option<crate::topic::crew::Crew>,
    pub puzzle: Option<crate::topic::puzzle::Puzzle>,
    pub herd: Option<crate::topic::heads::Heads>,
    pub average: Option<crate::topic::average::Mean>,
    pub angles: Option<Val>,
    pub square: Option<Val>,
    /// So much once, and so much for each hour or guest
    pub tariff: Option<crate::trade::tariff::Tariff>,
    /// "She keeps a quarter of them": of which stock, how much, and whether the story says what becomes of the rest
    pub kept: Option<(usize, Val, bool)>,
    /// The work that is spoken of: the verb, what is made or cleaned, how much of it
    pub job: Option<(String, Kind, Val)>,
    /// The thing that is worked on, with all that was said of it
    pub site: Option<(String, Vec<String>)>,
    /// Who does it together
    pub crew: Vec<usize>,
    /// The way that is the same at every speed
    pub way: Option<Val>,
    /// What something is made of, and the share of it
    pub mix: Vec<(Kind, Rat)>,
    /// How many parts of each
    pub ratio: Vec<(Kind, Rat)>,
    /// Later or earlier than the time the story is told
    /// Something is old, so that "new" tells two things apart
    /// "He works 6 hours a day": who, how long, in what time
    pub dutied: String,
    pub duty: Option<(Vec<usize>, Rat, Rat)>,
    /// "... every day", so that a week has seven of them
    pub daily: bool,
    /// "was born in 2009"
    pub born: Vec<(usize, Rat)>,
    /// What was mixed
    pub blend: Vec<Val>,
    pub aged: bool,
    /// "She shares them with 3 friends"
    pub shared_with: bool,
    /// The sentence of the last event
    pub flowed: usize,
    pub shift: Option<Val>,
    /// The sentence that said it
    pub shift_in: usize,
    /// What the question or a sentence says about rounding: whole ones only, or enough of them
    pub down: bool,
    pub up: bool,
    /// The places and persons that were told with "in", "at", "to" ...: a question that names one of them means only that
    pub places: Vec<String>,
    /// "now" was said of something that was told before in the past
    pub told_now: bool,
    /// "How many are there now": something may have changed
    pub asked_now: bool,
    /// Numbers that were read and count for nothing here, or went into a sum: "a family of 5", "half of it"
    /// The clause before began with "after": what follows is how it is then
    pub since: bool,
    pub heard: Vec<Rat>,
    /// What everybody knows and the story does not say
    pub known: Vec<String>,
    pub units: Vec<crate::words::Unit>,
    /// Does this sentence ask?
    pub asking: bool,
    /// Which reading of each sentence and which sense of each verb was taken
    pub path: Vec<(usize, usize)>,
    pub now: usize,
    pub past: bool,
    /// The time of day that was said last
    pub clock: Option<i64>,
}
/// The name of the unknown that is asked for
pub const ASKED: &str = "what is asked";
impl World {
    /// Two things with nearly the same name, and one of them not in the word lists: the plural may have been taken apart wrongly
    pub fn twins(&self) -> Option<(String, String)> {
        let mut all: Vec<&str> = vec![];
        for l in &self.lines { if let Key::Stock { kind, .. } | Key::Price { kind, .. } = &l.key { all.push(&kind.noun) } }
        for f in &self.flows { all.extend(f.slots.iter().map(|s| s.2.noun.as_str())) }
        for r in &self.rates { all.extend([r.of.noun.as_str(), r.per.noun.as_str()]) }
        for p in &self.packs { all.extend([p.of.noun.as_str(), p.into.noun.as_str()]) }
        for p in &self.parts { all.extend([p.set.noun.as_str(), p.what.as_str()]) }
        all.extend(self.asks.iter().map(|a| a.noun.as_str()));
        all.sort_unstable();
        all.dedup();
        let b = crate::words::book();
        for (i, x) in all.iter().enumerate() { for y in &all[i + 1..] {
            let same = x.chars().zip(y.chars()).take_while(|(a, b)| a == b).count();
            let (n, m) = (x.chars().count(), y.chars().count());
            if same >= 3 && same + 2 >= n.min(m) && n.abs_diff(m) <= 3 && !(b.known_noun(x) && b.known_noun(y)) { return Some((x.to_string(), y.to_string())) }
        } }
        None
    }
    pub fn eqs_known(&mut self, s: String) {
        if !s.is_empty() && !self.known.contains(&s) { self.known.push(s) }
    }
    pub fn var(&mut self, name: &str, dims: &Dims, whole: bool) -> Val {
        self.vars.push(Var { name: name.into(), dims: dims.clone(), whole: whole && dims.is_empty(), signed: false });
        Val { p: Poly::var(self.vars.len() - 1), dims: dims.clone() }
    }
    /// The only way to an equation. False: the sides do not measure the same
    pub fn equal(&mut self, a: &Val, b: &Val, from: From) -> bool {
        let Some(d) = a.add(b, -1) else { return false };
        if !d.p.0.is_empty() { self.eqs.push(Eq { p: d.p, from }) }
        true
    }
    /// The same but for the words that say how it was read
    pub fn same(&self, o: &World) -> bool {
        World { read: vec![], path: vec![], heard: vec![], ..self.clone() } == World { read: vec![], path: vec![], heard: vec![], ..o.clone() }
    }
    /// Every number that this world holds, as it stands in amounts and equations
    pub fn numbers(&self) -> Vec<Rat> {
        let mut r: Vec<Rat> = vec![];
        let mut p = |x: &Poly| r.extend(x.0.values().map(|v| v.abs()));
        self.eqs.iter().for_each(|e| p(&e.p));
        for l in &self.lines { l.lv.iter().for_each(|v| p(&v.p)) }
        for f in &self.flows { f.slots.iter().for_each(|s| p(&s.1.p)) }
        self.rates.iter().for_each(|x| p(&x.val.p));
        for x in &self.parts { p(&x.val.p); p(&x.all.p) }
        for x in &self.packs { p(&x.total.p); p(&x.count.p); p(&x.per.p) }
        for x in &self.spans { x.start.iter().chain(&x.end).chain(&x.dur).for_each(|v| p(&v.p)) }
        self.wants.iter().for_each(|x| p(&x.2.p));
        self.asks.iter().for_each(|x| p(&x.val.p));
        self.told.iter().chain(&self.bill).chain(&self.way).chain(&self.shift).chain(self.goal.iter().map(|g| &g.1)).chain(self.job.iter().map(|j| &j.2)).for_each(|v| p(&v.p));
        for x in &self.wholes { p(&x.a); p(&x.b) }
        r.extend(self.heard.iter().cloned().chain(self.clock.map(Rat::from)));
        r.extend(self.extra.iter().map(|x| x.1.clone()).chain(self.mix.iter().chain(&self.ratio).map(|x| x.1.clone())).chain(self.spans.iter().flat_map(|s| s.at.clone())));
        r
    }
    /// The lengths that were told, of ways and things
    pub fn lengths_of(&self) -> Vec<Val> {
        self.lines.iter().filter(|l| matches!(&l.key, Key::Attr { what, .. } if what == "length")).map(|l| l.now().clone()).collect()
    }
    pub fn line(&self, key: &Key) -> Option<usize> {
        self.lines.iter().position(|l| l.key == *key)
    }
    pub fn note(&mut self, s: String) {
        let n = self.now;
        self.read.push((n, s))
    }
}
