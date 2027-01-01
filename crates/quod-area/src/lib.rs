//! What the author of an area writes, and all that an area may do while it computes.
//!
//! An area is one list of [`Entry`]. The language, plain English, page cards, help, completion, documentation, tests and
//! the score of coverage are read off that list; no other file in the program names an area.
//!
//! This crate knows neither the kernel nor any door. An area therefore builds in about a second, cannot reach into the
//! evaluator, and cannot make a proof: it can only name the claim that the host then checks.
#![forbid(unsafe_code)]
use quod_expr::{Expr, Got, Leaf, Source, Wish};
use std::sync::Arc;

pub use quod_code::{Numeric, Program};
/// Documents and inputs that move, as the notebook has them: cells, the .quod file, HTML, Markdown and LaTeX.
pub use quod_document as document;
/// Differential equations in steps, with events: the one solver that areas use when no formula is known.
pub use quod_numeric::ode;
pub use quod_expr::Named;
pub mod draw;
pub mod flate;
pub mod forms;
pub mod layout;
pub mod pack;
pub mod pixels;
mod random;
mod say;
pub mod series;
pub mod signs;
pub mod tables;
pub mod tails;
pub mod unit;
pub use forms::FORMS;
pub use pack::Pack;
/// Memory that a call has asked for; keep it as long as the memory.
pub use quod_num::work::Reserved as Room;
pub use random::Random;
pub use say::{Fill, Say};

// ---------- what a function may do ----------

/// What a result rests on, the weakest first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Basis {
    /// No support at all.
    Unchecked,
    /// Machine arithmetic without bounds.
    Machine,
    /// Tried at some places, or a method without a guarantee.
    Sampled,
    /// Read in a named source.
    Sourced,
    /// Inside bounds that were computed.
    Certified,
    /// A definition or exact arithmetic. The gate asks for a law or a citation, and a person other than the author for a review.
    Exact,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum No {
    /// The question has to be changed.
    Input,
    /// Not possible here, or not yet.
    Unsupported,
    /// There is no value.
    Undefined,
}
/// The call is over and the host knows why. Pass it on with `?`.
#[derive(Debug)]
pub struct Stop(());
pub type R<T = Out> = Result<T, Stop>;

#[non_exhaustive]
pub enum Out {
    /// The call stands for itself.
    Same,
    /// A value that would evaluate to itself.
    Done(Expr),
    /// The value of this.
    Eval(Expr),
}
/// The result of a search. Whether it is proved is not for the area to say: the host checks the claim of the entry.
#[non_exhaustive]
pub enum Found {
    Nothing,
    /// With what supports it if the claim cannot be proved. `Exact` counts as `Unchecked` here.
    Answer(Expr, Basis),
    /// Another question with the same answer by definition.
    Again(Expr),
}
/// What is known about the letters of a `Model`. Solutions are lists of rules, `{"x" -> Quantity[6, "m"]}`.
#[non_exhaustive]
pub enum Solved {
    /// Every solution inside the given ranges.
    All(Vec<Expr>),
    /// These are solutions; there may be others.
    Some(Vec<Expr>),
    /// Too few relations: a solution in terms of these letters.
    Free(Expr, Vec<Expr>),
    /// No values make these relations true together; their places in the list.
    Contradiction(Vec<usize>),
}
/// One line of a working. `rule` is the name of an [`Entry::rule`].
pub struct Line {
    pub rule: &'static str,
    pub from: Expr,
    pub to: Expr,
    /// What has to hold for this line, and what falls away with it: the solution x = 1 that only the squaring brought in.
    pub needs: Vec<Expr>,
    pub drops: Vec<Expr>,
    /// The lines that show why.
    pub inside: Vec<Line>,
}
impl Line {
    pub fn new(rule: &'static str, from: Expr, to: Expr) -> Line {
        Line { rule, from, to, needs: vec![], drops: vec![], inside: vec![] }
    }
}
/// How a note begins that tells of a second way to the same result. The line below a grade then does not speak of one method.
pub const TWICE: &str = "Worked out a second way as well";
/// What a result can rest on though nobody can decide it, by name, with the sentence for people. An area that needs another
/// one asks for it here, so that all of them say the same thing in the same words.
pub const SUPPOSED: &[(&str, &str)] = &[
    ("independent", "the values are independent of each other"),
    ("normal", "the values are normally distributed"),
    ("equal-variances", "the groups scatter equally much"),
    ("random-sample", "the values are a random sample of what they stand for"),
    ("small-deflection", "the deflection is small compared with the length"),
    ("ideal-gas", "the gas behaves as an ideal one"),
    ("riemann", "the Riemann hypothesis for number fields holds"),
    ("birch-swinnerton-dyer", "the conjecture of Birch and Swinnerton-Dyer holds, which nobody has proved in general"),
];
/// The host's side of [`Cx`]. Methods can be added with a default; areas never see this.
pub trait Host {
    fn value(&mut self, e: &Expr) -> R<Expr>;
    fn decide(&mut self, e: &Expr) -> Option<bool>;
    fn need(&mut self, pred: Expr) -> R<()>;
    fn rests_on(&mut self, b: Basis);
    fn source(&mut self, s: Arc<Source>);
    fn note(&mut self, s: Say);
    fn fresh(&mut self) -> R<Expr>;
    fn spend(&self, units: u64) -> R<()>;
    fn room(&self, bytes: u64) -> R<quod_num::work::Reserved>;
    fn refuse(&self, why: No, s: Say) -> Stop;
    fn incomplete(&mut self) {}
    fn under(&self, v: Expr, _: Vec<Expr>) -> Expr {
        v
    }
    fn needs(&mut self, _: &Expr, _: &[Expr]) -> R<()> {
        Ok(())
    }
    fn attempt(&mut self, e: &Expr, _: u64) -> R<Result<Expr, Say>> {
        self.value(e).map(Ok)
    }
    fn quietly(&mut self, e: &Expr, units: u64) -> R<Option<Expr>> {
        self.attempt(e, units).map(Result::ok)
    }
    fn compile(&self, es: &[Expr], _: &[Expr]) -> Result<Program, Expr> {
        Err(es[0].clone())
    }
    fn explains(&self) -> bool {
        false
    }
    fn line(&mut self, _: Line) {}
    fn rule(&self, _: &str) -> Option<(&'static str, &'static str)> {
        None
    }
    fn solve(&mut self, m: &Expr, units: u64) -> R<Solved>;
    /// The seed of this session, and a number that no other call in it has.
    fn seed(&mut self) -> R<(u64, u64)>;
    fn drafts(&self) -> bool {
        false
    }
    fn svg(&mut self, _: &Expr) -> R<String> {
        Err(self.refuse(No::Unsupported, "There is nothing here that could draw this".into()))
    }
    fn certify(&mut self, _: &Expr) -> R<Expr> {
        Err(self.refuse(No::Unsupported, "There is no checker for proofs here".into()))
    }
    fn reach(&mut self, w: Wish) -> R<Got> {
        Err(self.refuse(No::Unsupported, Say::raw(w.refused(""))))
    }
}
impl Stop {
    /// For hosts. An area that makes one without a reason gets its call refused.
    #[doc(hidden)]
    pub fn raised() -> Stop {
        Stop(())
    }
}
/// Made for one call. It can ask for values, state conditions, name sources, spend and refuse; nothing else is possible.
pub struct Cx<'a>(&'a mut dyn Host);
impl<'a> Cx<'a> {
    #[doc(hidden)]
    pub fn new(h: &'a mut dyn Host) -> Cx<'a> {
        Cx(h)
    }
    /// The value of an expression; everything it depends on goes into the result.
    pub fn value(&mut self, e: &Expr) -> R<Expr> {
        self.0.value(e)
    }
    /// Decide a statement from what is known; `None` if it is not known.
    pub fn decide(&mut self, e: &Expr) -> Option<bool> {
        self.0.decide(e)
    }
    /// The result holds only where `pred` does.
    pub fn need(&mut self, pred: Expr) -> R<()> {
        self.0.need(pred)
    }
    /// `from` is about to vanish from the result, as the x in x/x: it must have had a value there. What `kept` needs anyway
    /// is not said twice.
    pub fn needs(&mut self, from: &Expr, kept: &[Expr]) -> R<()> {
        self.0.needs(from, kept)
    }
    /// `v` where all of `conditions` hold: for one element of a list of answers. `need` would speak about all of them.
    /// Return it inside `Out::Eval` or `Found::Answer`.
    pub fn under(&self, v: Expr, conditions: Vec<Expr>) -> Expr {
        self.0.under(v, conditions)
    }
    /// There may be more answers than these. Every search in a limited range says so.
    pub fn incomplete(&mut self) {
        self.0.incomplete()
    }
    /// Try something that may fail, with so much work at most. The error is the sentence for a person.
    pub fn attempt(&mut self, e: &Expr, units: u64) -> R<Result<Expr, Say>> {
        self.0.attempt(e, units)
    }
    /// Like `attempt`, for steps with letters that nobody has typed: what they say and the conditions they meet stay out of the
    /// result. So whoever uses it has to test what comes out, as by putting a solution back into its equation.
    pub fn quietly(&mut self, e: &Expr, units: u64) -> R<Option<Expr>> {
        self.0.quietly(e, units)
    }
    /// Formulas in `vars` as a program for machine numbers, balls or intervals: for plots and everything that asks for
    /// thousands of values. The error is the first part that cannot be compiled.
    pub fn compile(&self, es: &[Expr], vars: &[Expr]) -> Result<Program, Expr> {
        self.0.compile(es, vars)
    }
    /// Does anybody want to read how it was done? If not, do not build steps.
    pub fn explains(&self) -> bool {
        self.0.explains()
    }
    /// One line of the way: `to` follows from `from` by `rule`, the name of a sentence.
    pub fn step(&mut self, rule: &'static str, from: Expr, to: Expr) {
        self.0.line(Line::new(rule, from, to))
    }
    /// The same with what has to hold, what falls away and the lines that show why.
    pub fn line(&mut self, l: Line) {
        self.0.line(l)
    }
    /// What a rule says and what helps without giving it away, also for a rule of another area.
    pub fn rule(&self, name: &str) -> Option<(&'static str, &'static str)> {
        self.0.rule(name)
    }
    /// The letters of a `Model`, from its relations. An area never writes a solver of its own.
    pub fn solve(&mut self, model: &Expr, units: u64) -> R<Solved> {
        self.0.solve(model, units)
    }
    /// Random numbers for this call. What is made of them is at most [`Basis::Sampled`]. The same question gives the same
    /// numbers in a session with the same seed, and the page says which seed it was.
    pub fn random(&mut self, stream: &str) -> R<Random> {
        let (seed, call) = self.0.seed()?;
        Ok(Random::new(seed, &format!("{stream} {call}")))
    }
    /// The result holds if this does, which nobody can decide here. `name` is one of [`SUPPOSED`]; `about` what it is said
    /// of. It goes with the value like every other condition.
    pub fn supposes(&mut self, name: &'static str, about: Vec<Expr>) -> R<()> {
        assert!(SUPPOSED.iter().any(|s| s.0 == name), "{name} is not in the list of what can be supposed");
        self.0.need(Expr::call("Supposed", [Expr::str(name)].into_iter().chain(about).collect()))
    }
    /// This result is no better supported than `b`.
    pub fn rests_on(&mut self, b: Basis) {
        self.0.rests_on(b)
    }
    pub fn source(&mut self, s: Arc<Source>) {
        self.0.source(s)
    }
    /// A remark for the person: which convention was taken, which root.
    pub fn note(&mut self, s: impl Into<Say>) {
        self.0.note(s.into())
    }
    /// A name that no other value of this session has: where a measurement comes from. Never a way to make an answer differ.
    pub fn fresh(&mut self) -> R<Expr> {
        self.0.fresh()
    }
    /// Charge work before doing it; one unit is about one multiplication of 64 bits.
    pub fn spend(&self, units: u64) -> R<()> {
        self.0.spend(units)
    }
    /// Ask before taking a megabyte or more, and keep the result as long as the memory.
    pub fn room(&self, bytes: u64) -> R<quod_num::work::Reserved> {
        self.0.room(bytes)
    }
    /// Give up with a sentence for the person: what is wrong and what to do.
    pub fn refuse<T>(&self, why: No, s: impl Into<Say>) -> R<T> {
        Err(self.0.refuse(why, s.into()))
    }
    /// A draft is wanted: something is being dragged, and this result is replaced in a moment by the full one. It is called a
    /// draft, vouched for by nobody and never kept. Do less of the same, `cx.fine(1000)` points instead of 1000, and nothing
    /// that would be another answer.
    pub fn drafts(&self) -> bool {
        self.0.drafts()
    }
    /// So many points, pieces or steps, and in a draft an eighth of them, but no fewer than 16.
    pub fn fine(&self, n: usize) -> usize {
        if self.drafts() { (n / 8).max(16.min(n)) } else { n }
    }
    /// A drawing, a chart or a graph as the text of an SVG file, which every browser opens. The marks are made by whoever draws
    /// them on the page.
    pub fn svg(&mut self, e: &Expr) -> R<String> {
        self.0.svg(e)
    }
    /// A proof file that the checker of the program has accepted, or what it says about one. What can be asked for stands in
    /// `quod_prove::certify`; an area makes no proof of its own.
    pub fn certify(&mut self, what: &Expr) -> R<Expr> {
        self.0.certify(what)
    }
    /// The bytes of a file, if whoever started the program allows it. The result then says which file it was, when it was
    /// read and what its content is called by SHA-256. An entry that uses this or one of the next five says `.acts()`.
    pub fn read(&mut self, path: &str) -> R<Vec<u8>> {
        self.bytes(Wish::Read(path))
    }
    /// What an address on the network gives, `https://...`.
    pub fn fetch(&mut self, url: &str) -> R<Vec<u8>> {
        self.bytes(Wish::Fetch(url))
    }
    fn bytes(&mut self, w: Wish) -> R<Vec<u8>> {
        match self.0.reach(w)? { Got::Bytes(b) => Ok(b), _ => self.refuse(No::Unsupported, say!("There are no bytes in {name}", name = w.name())) }
    }
    /// Put these bytes into a new file. One that is there already stays as it is, and the call is refused.
    pub fn write(&mut self, path: &str, bytes: &[u8]) -> R<()> {
        self.0.reach(Wish::Write(path, bytes)).map(|_| ())
    }
    /// The same in place of what was there, for those who have asked for it.
    pub fn replace(&mut self, path: &str, bytes: &[u8]) -> R<()> {
        self.0.reach(Wish::Replace(path, bytes)).map(|_| ())
    }
    /// Put these bytes behind what is in a file.
    pub fn append(&mut self, path: &str, bytes: &[u8]) -> R<()> {
        self.0.reach(Wish::Append(path, bytes)).map(|_| ())
    }
    /// What is in a folder, by name; `""` is the folder the program works in.
    pub fn list(&mut self, folder: &str) -> R<Vec<Named>> {
        match self.0.reach(Wish::List(folder))? { Got::Names(v) => Ok(v), _ => self.refuse(No::Unsupported, say!("{folder} is no folder", folder)) }
    }
    pub fn remove(&mut self, path: &str) -> R<()> {
        self.0.reach(Wish::Remove(path)).map(|_| ())
    }
    pub fn folder(&mut self, path: &str) -> R<()> {
        self.0.reach(Wish::Folder(path)).map(|_| ())
    }
    /// An argument in its stored form. The host has already brought it into that form if its kind says so.
    pub fn stored<'e, T: Leaf>(&self, e: &'e Expr) -> R<&'e T> {
        match e.as_leaf::<T>() {
            Some(t) => Ok(t),
            None => self.refuse(No::Input, say!("{this} cannot be used here", this = e.text(60).0)),
        }
    }
}
pub type Run = fn(&mut Cx, &[Expr]) -> R;
pub type Search = fn(&mut Cx, &[Expr]) -> R<Found>;

/// A value kept in a compact form. It is still the ordinary expression `to_expr` says: that is what is printed, compared
/// and saved, so a file outlives the code.
pub trait Stored: Leaf + Sized {
    fn from_expr(e: &Expr) -> Option<Self>;
}
fn store<T: Stored>(e: &Expr) -> Option<Expr> {
    T::from_expr(e).map(Expr::leaf)
}

// ---------- what an author writes ----------

/// What the checker is to prove about the answer of a search, in the language, with `value` for the answer and the names of
/// the parameters: `D[value, x] == f`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Claim {
    /// Whatever makes this true is a right answer. If it is proved, the answer is proved.
    Whole(&'static str),
    /// True of the right answer, but of others too: `value^2 == n value` for "the largest x with x^2 = n x". If it is
    /// proved, the page says what was proved, and the answer stays "checked".
    Holds(&'static str),
    /// Nothing can be checked here.
    Nothing,
}

pub struct Area {
    /// The folder, and `area-` + this is the crate.
    pub name: &'static str,
    pub title: &'static str,
    /// As the author wrote them. Everybody else asks for them with [`Area::entry`], because the page has most of them
    /// later than the rest.
    pub entries: &'static [Entry],
    each: Option<Each>,
    /// Phrases and help in other languages: ("de", lines of `Name <tab> usage <tab> phrase ; phrase`).
    pub languages: &'static [(&'static str, &'static str)],
    /// Who has to have read an entry before it answers at all. Empty: everything answers, and says that nobody has read it.
    pub expert: &'static str,
}
/// One function for each entry.
type Each = &'static [fn() -> &'static Entry];
impl Area {
    /// The same area with a function for each entry, which gives a copy of it. So the texts of an entry belong to one function,
    /// and crates/quod-split can put those that everyday questions do not need into the half that the page fetches later. The
    /// list for the browser is made of these: see crates/quod-all/build.rs.
    #[doc(hidden)]
    pub const fn later(a: &Area, each: Each) -> Area {
        assert!(a.entries.len() == each.len());
        Area { name: a.name, title: a.title, entries: &[], each: Some(each), languages: a.languages, expert: a.expert }
    }
    pub fn count(&self) -> usize {
        self.each.map_or(self.entries.len(), |e| e.len())
    }
    /// The entry in this place.
    pub fn entry(&self, k: usize) -> &'static Entry {
        match self.each { Some(e) => e[k](), None => &self.entries[k] }
    }
    /// All of them, for lists and checks.
    pub fn all(&self) -> impl ExactSizeIterator<Item = &'static Entry> + Clone + use<'_> {
        (0..self.count()).map(|k| self.entry(k))
    }
    pub const fn new(name: &'static str, title: &'static str, entries: &'static [Entry]) -> Area {
        Area { name, title, entries, each: None, languages: &[], expert: "" }
    }
    pub const fn languages(mut self, l: &'static [(&'static str, &'static str)]) -> Area {
        self.languages = l;
        self
    }
    /// A mistake here can hurt somebody: health, money, electricity, building. Every entry stays off until `who`, "a doctor or
    /// a nurse", has read it. An entry of another area has the same setter.
    pub const fn expert(mut self, who: &'static str) -> Area {
        self.expert = who;
        self
    }
}
/// The parts are for the host. Authors use the constructors and setters, so a part added later breaks no area.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum Body {
    Planned,
    Known,
    Code(Basis, Run),
    Search(Search, Claim),
    Means(&'static str),
    Relation(&'static str),
    /// Letters with their words and kinds, and equations between them.
    System(&'static [(&'static str, &'static str, &'static str)], &'static [&'static str]),
    Kind(KindDef),
    Facts(&'static str),
    Packed(&'static [u8]),
    Pack(&'static Pack),
    Rule(&'static str, &'static str),
}
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct KindDef {
    pub is: Option<fn(&Expr) -> bool>,
    pub read: Option<fn(&str) -> Option<Expr>>,
    pub make: Option<fn(&Expr) -> Option<Expr>>,
    pub samples: &'static [(&'static str, &'static str)],
    pub also: &'static [&'static str],
    pub becomes: &'static [(&'static str, &'static str)],
    pub short: Option<fn(&Expr) -> String>,
    pub said: Option<fn(&Expr) -> String>,
    pub unit: &'static str,
    pub words: &'static str,
    pub formed: Option<fn(&Expr) -> bool>,
    pub least: &'static str,
    pub boxes: Option<fn(&Expr) -> Option<layout::Boxes>>,
    pub picture: bool,
    pub held: bool,
    pub why: Option<fn(&Expr) -> Option<String>>,
    pub only: &'static str,
    pub names: Option<fn(&mut dyn FnMut(&str))>,
}
#[doc(hidden)]
pub const KIND: KindDef = KindDef { is: None, read: None, make: None, samples: &[], also: &[], becomes: &[], short: None, said: None, unit: "", words: "", formed: None, least: "", boxes: None, picture: false, held: false, why: None, only: "", names: None };

/// What calculus and plots want to know about a function of numbers.
#[derive(Clone, Copy)]
pub struct Maths {
    /// Partial derivatives as pure functions: `["Cos[#]&"]`.
    pub slope: &'static [&'static str],
    /// Where it is defined: `"# > 0 &"`; empty means everywhere.
    pub domain: &'static str,
    pub number: Option<&'static dyn Numeric>,
}
const fn has(t: &str, c: u8) -> bool {
    let (t, mut k) = (t.as_bytes(), 0);
    while k < t.len() {
        if t[k] == c {
            return true;
        }
        k += 1;
    }
    false
}
const fn refused(t: &str) -> bool {
    matches!(t.as_bytes(), [b'r', b'e', b'f', b'u', b's', b'e', b'd', ..])
}
#[derive(Clone, Copy)]
pub struct Entry {
    #[doc(hidden)]
    pub sig: &'static str,
    #[doc(hidden)]
    pub usage: &'static str,
    #[doc(hidden)]
    pub body: Body,
    #[doc(hidden)]
    pub ask: &'static [&'static str],
    #[doc(hidden)]
    pub examples: &'static [(&'static str, &'static str)],
    /// The first example in plain English that has an answer.
    #[doc(hidden)]
    pub shown: &'static str,
    #[doc(hidden)]
    pub laws: &'static [&'static str],
    #[doc(hidden)]
    pub cite: &'static str,
    #[doc(hidden)]
    pub cards: &'static [(&'static str, &'static str)],
    #[doc(hidden)]
    pub taken: &'static str,
    /// Behind a function, so that the text comes with the second part of the program and not with the first
    #[doc(hidden)]
    pub rests: Option<fn() -> &'static str>,
    #[doc(hidden)]
    pub proof: &'static [(&'static str, &'static str)],
    #[doc(hidden)]
    pub maths: Option<&'static Maths>,
    #[doc(hidden)]
    pub revision: u32,
    #[doc(hidden)]
    pub valid: &'static [&'static str],
    #[doc(hidden)]
    pub letters: &'static [(&'static str, &'static str)],
    #[doc(hidden)]
    pub units: &'static [&'static str],
    #[doc(hidden)]
    pub case: &'static [(&'static str, &'static str)],
    #[doc(hidden)]
    pub binds: &'static str,
    #[doc(hidden)]
    pub hint: &'static str,
    #[doc(hidden)]
    pub expert: &'static str,
    #[doc(hidden)]
    pub acts: bool,
    #[doc(hidden)]
    pub pasted: Option<fn(&str) -> Option<Expr>>,
    /// `Some(true)` after `read_off`, `Some(false)` after `worked_out`
    #[doc(hidden)]
    pub looks: Option<bool>,
}
/// Finds slips in signatures while the area compiles.
const fn check(s: &str) {
    let b = s.as_bytes();
    let (mut i, mut square, mut curly) = (0, 0i32, 0i32);
    while i < b.len() {
        match b[i] {
            b'[' => square += 1,
            b']' => square -= 1,
            b'{' => curly += 1,
            b'}' => curly -= 1,
            _ => {}
        }
        assert!(square >= 0 && curly >= 0, "a bracket is closed before it is opened");
        i += 1;
    }
    assert!(square == 0 && curly == 0, "a bracket is not closed");
    assert!(b[b.len() - 1] != b']', "a signature ends with -> and the kind of the result");
}
macro_rules! setters {
    ($($(#[$d:meta])* $f:ident: $t:ty),* $(,)?) => { $($(#[$d])* pub const fn $f(mut self, v: $t) -> Entry { self.$f = v; self })* };
}
macro_rules! of_kind {
    ($($(#[$d:meta])* $f:ident: $t:ty = $v:expr),* $(,)?) => { $($(#[$d])* pub const fn $f(mut self, v: $t) -> Entry {
        let Body::Kind(mut k) = self.body else { panic!("only for kinds") };
        k.$f = $v(v);
        self.body = Body::Kind(k);
        self
    })* };
}
const fn id<T: Copy>(v: T) -> T {
    v
}
impl Entry {
    const fn new(sig: &'static str, usage: &'static str, body: Body) -> Entry {
        check(sig);
        assert!(!usage.is_empty(), "say what it is");
        Entry { sig, usage, body, ask: &[], examples: &[], shown: "", laws: &[], cite: "", cards: &[], taken: "", rests: None, proof: &[], maths: None, revision: 1, valid: &[], letters: &[], units: &[], case: &[], binds: "", hint: "", expert: "", acts: false, pasted: None, looks: None }
    }
    /// The laws from which a relation or a system follows: `.rests(|| "W: Work[W, F, s]; Weight[F, m, g]")`, described in
    /// docs/AREAS.md. The answer then names them and offers the proof file; the tests refuse a line from which it does not follow.
    pub const fn rests(mut self, laws: fn() -> &'static str) -> Entry { self.rests = Some(laws); self }
    /// Proof files for the answer: `.proof(&[("", "IdealCertificate[f, polynomials]")])`. The call has the names of the
    /// parameters, and `#` is the answer; the first line that gives certificates counts. With an empty sentence they show all of
    /// the answer, which is proved then. Otherwise the sentence says what they show and what they do not. See docs/AREAS.md.
    pub const fn proof(mut self, lines: &'static [(&'static str, &'static str)]) -> Entry { self.proof = lines; self }
    // ----- things that are computed: `Name[a: Kind, b: Kind = default, Option -> Kind = default] -> Kind` -----

    /// Computed by a function that follows a definition. It rests on `by` unless it says something weaker in the call.
    pub const fn run(sig: &'static str, usage: &'static str, by: Basis, f: Run) -> Entry {
        Entry::new(sig, usage, Body::Code(by, f))
    }
    /// Anything that looks for an answer. `claim` says what makes it right; only the checker can turn that into "proved".
    pub const fn search(sig: &'static str, usage: &'static str, f: Search, claim: Claim) -> Entry {
        Entry::new(sig, usage, Body::Search(f, claim))
    }
    /// Defined in the language by other functions.
    pub const fn means(sig: &'static str, usage: &'static str, meaning: &'static str) -> Entry {
        Entry::new(sig, usage, Body::Means(meaning))
    }
    /// `result == formula` between measures. It answers for each of its letters, and its units are checked.
    pub const fn relation(sig: &'static str, usage: &'static str, formula: &'static str) -> Entry {
        Entry::new(sig, usage, Body::Relation(formula))
    }
    /// Several equations over the same letters, for things such as a circle: `letters` are the letter, the words for it and
    /// its kind; letters that share a word (`side`) are filled in order. Whatever is given, everything that follows is
    /// worked out: `SolveFor["Circle", "area", {"radius" -> 5}]`. `ask` has the words for the thing itself.
    pub const fn system(name: &'static str, usage: &'static str, letters: &'static [(&'static str, &'static str, &'static str)], equations: &'static [&'static str]) -> Entry {
        Entry::new(name, usage, Body::System(letters, equations))
    }
    /// A rule that a working can name: `Entry::rule("ProductRule", "the derivative of a product", "D[f g, x]",
    /// "f D[g, x] + g D[f, x]")`. The one line serves the working, the hint and its page in the documentation. Its example is
    /// the first one of the area whose working names it. If there is none, it needs its own: a call with its value.
    pub const fn rule(name: &'static str, usage: &'static str, left: &'static str, right: &'static str) -> Entry {
        Entry::new(name, usage, Body::Rule(left, right))
    }
    /// The name is taken and explained; computing it is refused with a sentence.
    pub const fn planned(sig: &'static str, usage: &'static str) -> Entry {
        Entry::new(sig, usage, Body::Planned)
    }
    /// A function that the kernel has already: this gives it wordings, cards, examples and laws, and computes nothing.
    pub const fn known(sig: &'static str, usage: &'static str) -> Entry {
        Entry::new(sig, usage, Body::Known)
    }
    // ----- things that are given: a bare name -----

    /// A table of facts in the form that the crate quod-data describes: sources, then a line of columns, per column
    /// `Function:unit or kind:words,words`. Every column becomes a function with phrases, card and help.
    pub const fn facts(name: &'static str, usage: &'static str, rows: &'static str) -> Entry {
        Entry::new(name, usage, Body::Facts(rows))
    }
    /// The same from a packed table, for more than 50,000 bytes: `include_bytes!("cities.pack")`, made by `quod-data pack`.
    pub const fn packed(name: &'static str, usage: &'static str, table: &'static [u8]) -> Entry {
        Entry::new(name, usage, Body::Packed(table))
    }
    /// The same from a pack, which the page fetches when somebody asks for a row: `static CITIES: Pack =
    /// pack!("cities.pack");`. The columns, and which names are surely not in the table, are known without it.
    pub const fn fetched(name: &'static str, usage: &'static str, table: &'static Pack) -> Entry {
        Entry::new(name, usage, Body::Pack(table))
    }
    /// A kind whose values are the calls of its own name, `Graph[...]`.
    pub const fn value(name: &'static str, usage: &'static str) -> Entry {
        Entry::new(name, usage, Body::Kind(KIND))
    }
    /// A value that arranges others: how it is built of boxes, or nothing if this call is no such layout. See [`layout`].
    pub const fn layout(name: &'static str, usage: &'static str, boxes: fn(&Expr) -> Option<layout::Boxes>) -> Entry {
        Entry::new(name, usage, Body::Kind(KindDef { boxes: Some(boxes), also: &["Layout"], ..KIND }))
    }
    /// A call that is a picture, `BarChart[{3, 5, 2}]`. The library for pictures knows its name, draws it, and says what is
    /// wrong with an option; the area gives it wordings, samples and help. No picture can be calculated with, as no layout can.
    pub const fn picture(name: &'static str, usage: &'static str) -> Entry {
        Entry::new(name, usage, Body::Kind(KindDef { picture: true, also: &["Picture"], short: Some(|_| String::from("a picture")), ..KIND }))
    }
    /// As `value`, kept in the compact form `T`.
    pub const fn stored<T: Stored>(name: &'static str, usage: &'static str) -> Entry {
        Entry::new(name, usage, Body::Kind(KindDef { make: Some(store::<T>), ..KIND }))
    }
    /// A kind given by a test.
    pub const fn kind(name: &'static str, usage: &'static str, is: fn(&Expr) -> bool) -> Entry {
        Entry::new(name, usage, Body::Kind(KindDef { is: Some(is), ..KIND }))
    }
    /// A kind of quantity: its unit and the words for it.
    pub const fn measure(name: &'static str, unit: &'static str, words: &'static str, samples: &'static [(&'static str, &'static str)]) -> Entry {
        Entry::new(name, words, Body::Kind(KindDef { is: Some(unit::is), read: Some(unit::read), samples, unit, words, ..KIND }))
    }
    setters! {
        /// How people ask for it: `shortest path & from {a} to {b} & in {g}`, `(degree|valency) of {v} in {g}`, `[please]`.
        ask: &'static [&'static str],
        /// Where the definition can be read up.
        cite: &'static str,
        /// Title and expression with `#` for the value. On a kind: shown for every such value. On a function: for its results.
        cards: &'static [(&'static str, &'static str)],
        /// How the case is taken, which figure was assumed. It goes into the result, so every door shows it.
        taken: &'static str,
        /// Where a formula or a function holds, `v < Quantity[299792458, "m/s"]`. Outside the answer is refused; with letters it
        /// becomes a condition.
        valid: &'static [&'static str],
        /// On a relation: words for a letter if those of its kind do not fit, `("h", "height|altitude")`.
        letters: &'static [(&'static str, &'static str)],
        /// On a relation or a system: units for results where those of the kinds are unusual, `&["h", "kcal"]`. Each serves
        /// the letters that it fits.
        units: &'static [&'static str],
        /// On a rule: what helps without giving it away.
        hint: &'static str,
        /// A mistake here can hurt somebody, though the rest of the area is harmless: see [`Area::expert`].
        expert: &'static str,
        /// On a system: one example with as many letters as settle it. The gate works out the others and goes back from there.
        case: &'static [(&'static str, &'static str)],
        /// The parameter that holds the variable of a search (`x`, or the first of `{x, 0, 1}`). The answer does not speak
        /// about it, and it may have a value in the session.
        binds: &'static str,
        /// Raise it when an answer may differ from what earlier versions gave. The review is then due again.
        revision: u32,
    }
    /// Question and answer; every one is a test and stands in the documentation. A question without `[` is plain
    /// English. The answer `refused some words` says that it is refused with them. The browser gets only the one question
    /// that is offered to somebody who was not understood: what a test needs would make the page longer to load.
    pub const fn examples(mut self, examples: &'static [(&'static str, &'static str)]) -> Entry {
        let mut k = 0;
        while k < examples.len() && self.shown.is_empty() {
            if !has(examples[k].0, b'[') && !refused(examples[k].1) {
                self.shown = examples[k].0;
            }
            k += 1;
        }
        self.examples = if cfg!(target_family = "wasm") { &[] } else { examples };
        self
    }
    /// Statements that are true for all arguments of the right kinds, in the names of the parameters.
    pub const fn laws(mut self, laws: &'static [&'static str]) -> Entry {
        self.laws = if cfg!(target_family = "wasm") { &[] } else { laws };
        self
    }
    /// For `Sourced`: its bare numbers are names in the table and no amounts, as in `WebStatus[404]`. The answer then says that it
    /// was read from the source; without this a call with a number says that it was worked out.
    pub const fn read_off(mut self) -> Entry {
        self.looks = Some(true);
        self
    }
    /// For `Sourced`: it calculates with the figures of the source also where the call has only names, as the distance of two airports.
    pub const fn worked_out(mut self) -> Entry {
        self.looks = Some(false);
        self
    }
    /// The names that such a kind looks up, one call for each: a text without the longest word of any of them is not given
    /// to it. The index is made with them when the program is built, so the browser gets neither them nor what holds them.
    pub const fn names(mut self, f: fn(&mut dyn FnMut(&str))) -> Entry {
        let Body::Kind(mut k) = self.body else { panic!("only for kinds") };
        k.names = if cfg!(target_family = "wasm") { None } else { Some(f) };
        self.body = Body::Kind(k);
        self
    }
    /// It reaches outside: reads, writes or loads something. Without this its calls to `read` and the like are refused.
    pub const fn acts(mut self) -> Entry {
        self.acts = true;
        self
    }
    /// On a kind: its arguments stay as they were typed, because they hold a variable: `Plot3D[x y, {x, 0, 1}, {y, 0, 1}]`.
    pub const fn held(mut self) -> Entry {
        let Body::Kind(mut k) = self.body else { panic!("only for kinds") };
        k.held = true;
        self.body = Body::Kind(k);
        self
    }
    /// Texts that people paste as a whole and that no phrase could take, such as the lines of a table: the call of this entry
    /// that the text stands for, or nothing. It is asked before all phrases, about every text that has several lines or
    /// begins with a bracket, so it looks at the beginning and says no at once.
    pub const fn pasted(mut self, f: fn(&str) -> Option<Expr>) -> Entry {
        self.pasted = Some(f);
        self
    }
    pub const fn examples_of(&self) -> &'static [(&'static str, &'static str)] {
        self.examples
    }
    pub const fn signature(&self) -> &'static str {
        self.sig
    }
    pub const fn maths(mut self, m: &'static Maths) -> Entry {
        self.maths = Some(m);
        self
    }
    of_kind! {
        /// How a person writes one in a question.
        read: fn(&str) -> Option<Expr> = Some,
        /// As typed in a question, and in the language. The gate tries every entry with them.
        samples: &'static [(&'static str, &'static str)] = id,
        /// Kinds that every value of this one belongs to as well.
        also: &'static [&'static str] = id,
        /// Kinds that a value of this one can stand in for, and how: `("Graph", "BondGraph[#]")`.
        becomes: &'static [(&'static str, &'static str)] = id,
        /// One line instead of a value too large to print.
        short: fn(&Expr) -> String = Some,
        /// How the page says back in its reading of a question what stood in a place of this kind: (1, 2), and not {1, 2}.
        said: fn(&Expr) -> String = Some,
        /// Are the parts of such a call what they should be? What is typed or comes out of a file may be anything.
        formed: fn(&Expr) -> bool = Some,
        /// What is wrong with a call of this name that is no such value, in a sentence, such as an option that is not
        /// supported. The page shows it in place of the call.
        why: fn(&Expr) -> Option<String> = Some,
        /// With `read` and cards, a kind is asked about every text that nobody else reads. What such a text has in any case,
        /// `"db|decibel"`: see [`signs`]. Without one of these signs, or a name from `names`, the kind is not asked.
        only: &'static str = id,
        /// On a kind given by a test: the value that an argument written in another way stands for, `DateObject[{2027, 5, 4}]` for
        /// `{2027, 5, 4}`. Functions in Rust are given that one; nothing if it is what it should be already.
        make: fn(&Expr) -> Option<Expr> = Some,
        /// On a measure: no such quantity is below this many of its unit. Given and solved values are held against it.
        least: &'static str = id,
    }
}

// ---------- kinds that belong to nobody in particular ----------

/// Kinds of quantity that many areas use. One person looks after them; an area that needs another common one asks for it
/// here. Rare ones, used by one area, are its own.
pub const MEASURES: Area = Area::new("measures", "Kinds of quantity", &[
    Entry::measure("Length", "m", "length|distance", &[("3 m", "Quantity[3, \"m\"]")]).least("0"),
    Entry::kind("Size", "a length, or a plain number where no units are used", is_size).read(read_size).samples(&[("3 m", "Quantity[3, \"m\"]"), ("3", "3")]),
    Entry::measure("Displacement", "m", "displacement|position", &[("-2 m", "Quantity[-2, \"m\"]")]),
    Entry::measure("Surface", "m^2", "area|surface", &[("6 m^2", "Quantity[6, \"m^2\"]")]).least("0"),
    Entry::measure("Volume", "m^3", "volume", &[("2 L", "Quantity[2, \"L\"]")]).least("0"),
    Entry::measure("Angle", "deg", "angle", &[("30 deg", "Quantity[30, \"deg\"]")]),
    Entry::measure("Time", "s", "time|duration", &[("4 s", "Quantity[4, \"s\"]")]).least("0"),
    Entry::measure("Frequency", "Hz", "frequency", &[("440 Hz", "Quantity[440, \"Hz\"]")]).least("0"),
    Entry::measure("Speed", "m/s", "speed|velocity", &[("3 m/s", "Quantity[3, \"m/s\"]")]).least("0"),
    Entry::measure("Acceleration", "m/s^2", "acceleration", &[("2 m/s^2", "Quantity[2, \"m/s^2\"]")]),
    Entry::measure("Mass", "kg", "mass", &[("2 kg", "Quantity[2, \"kg\"]")]).least("0"),
    Entry::measure("MassDensity", "kg/m^3", "density", &[("1000 kg/m^3", "Quantity[1000, \"kg/m^3\"]")]).least("0"),
    Entry::measure("Force", "N", "force", &[("10 N", "Quantity[10, \"N\"]")]),
    Entry::measure("Pressure", "Pa", "pressure", &[("2 bar", "Quantity[2, \"bar\"]")]).least("0"),
    Entry::measure("Energy", "J", "energy|work", &[("9 J", "Quantity[9, \"J\"]")]),
    Entry::measure("Power", "W", "power", &[("60 W", "Quantity[60, \"W\"]")]),
    Entry::measure("Momentum", "kg*m/s", "momentum", &[("6 kg*m/s", "Quantity[6, \"kg*m/s\"]")]),
    Entry::measure("Torque", "N*m", "torque", &[("5 N*m", "Quantity[5, \"N*m\"]")]),
    Entry::measure("Temperature", "K", "temperature", &[("20 degC", "Quantity[20, \"degC\"]")]).least("0"),
    Entry::measure("TemperatureStep", "K", "temperature difference|warming", &[("10 K", "Quantity[10, \"K\"]")]).formed(no_scale),
    Entry::measure("Money", "XXX", "price|cost|amount", &[("5 EUR", "Quantity[5, \"EUR\"]")]),
    Entry::measure("DataAmount", "B", "size|data", &[("4 GB", "Quantity[4, \"GB\"]")]).least("0"),
    Entry::measure("DataRate", "Mbit/s", "data rate|bandwidth", &[("50 Mbit/s", "Quantity[50, \"Mbit/s\"]")]).least("0"),
    Entry::measure("Flow", "L/s", "flow|flow rate", &[("2 L/s", "Quantity[2, \"L/s\"]")]),
    Entry::measure("Current", "A", "current", &[("3 A", "Quantity[3, \"A\"]")]),
    Entry::measure("Voltage", "V", "voltage", &[("12 V", "Quantity[12, \"V\"]")]),
    Entry::measure("Charge", "C", "charge", &[("2 C", "Quantity[2, \"C\"]")]),
    Entry::measure("Resistance", "ohm", "resistance", &[("4 ohm", "Quantity[4, \"ohm\"]")]).least("0"),
    Entry::measure("Amount", "mol", "amount of substance", &[("2 mol", "Quantity[2, \"mol\"]")]).least("0"),
    Entry::measure("Concentration", "mol/L", "concentration", &[("3 mol/L", "Quantity[3, \"mol/L\"]")]).least("0"),
    Entry::measure("LightIntensity", "cd", "luminous intensity", &[("8 cd", "Quantity[8, \"cd\"]")]).least("0"),
    // Of materials: no lower limit, because a push has the other sign
    Entry::measure("Stress", "MPa", "stress", &[("250 MPa", "Quantity[250, \"MPa\"]")]),
    Entry::measure("GaugePressure", "bar", "gauge pressure", &[("2 bar", "Quantity[2, \"bar\"]")]),
    Entry::measure("Toughness", "MPa*m^(1/2)", "fracture toughness|stress intensity", &[("60 MPa*m^(1/2)", "Quantity[60, \"MPa*m^(1/2)\"]")]),
    Entry::measure("Stiffness", "N/m", "stiffness|spring constant|surface tension", &[("300 N/m", "Quantity[300, \"N/m\"]")]),
    Entry::measure("SecondMomentOfArea", "m^4", "second moment of area", &[("8 cm^4", "Quantity[8, \"cm^4\"]")]).least("0"),
    Entry::measure("SectionModulus", "m^3", "section modulus", &[("8 cm^3", "Quantity[8, \"cm^3\"]")]).least("0"),
    Entry::measure("Inertia", "kg*m^2", "moment of inertia", &[("3 kg*m^2", "Quantity[3, \"kg*m^2\"]")]).least("0"),
    Entry::measure("AngularSpeed", "rad/s", "angular speed|angular velocity", &[("4 rad/s", "Quantity[4, \"rad/s\"]")]),
    Entry::measure("MassFlow", "kg/s", "mass flow", &[("2 kg/s", "Quantity[2, \"kg/s\"]")]),
    Entry::measure("Viscosity", "Pa*s", "viscosity", &[("0.001 Pa*s", "Quantity[1/1000, \"Pa*s\"]")]).least("0"),
    Entry::measure("KinematicViscosity", "m^2/s", "kinematic viscosity|diffusivity", &[("2 m^2/s", "Quantity[2, \"m^2/s\"]")]).least("0"),
    // Of heat
    Entry::measure("SpecificHeat", "J/(kg*K)", "specific heat", &[("4200 J/(kg*K)", "Quantity[4200, \"J/(kg*K)\"]")]),
    Entry::measure("HeatCapacity", "J/K", "heat capacity|entropy", &[("50 J/K", "Quantity[50, \"J/K\"]")]),
    Entry::measure("SpecificEnergy", "J/kg", "specific energy|latent heat|specific enthalpy", &[("334 kJ/kg", "Quantity[334, \"kJ/kg\"]")]),
    Entry::measure("HeatConductivity", "W/(m*K)", "thermal conductivity", &[("0.6 W/(m*K)", "Quantity[3/5, \"W/(m*K)\"]")]).least("0"),
    Entry::measure("HeatTransfer", "W/(m^2*K)", "heat transfer coefficient|u-value", &[("2 W/(m^2*K)", "Quantity[2, \"W/(m^2*K)\"]")]).least("0"),
    Entry::measure("Irradiance", "W/m^2", "irradiance|heat flux|sound intensity", &[("1000 W/m^2", "Quantity[1000, \"W/m^2\"]")]),
    // Of electricity
    Entry::measure("Capacitance", "F", "capacitance", &[("10 µF", "Quantity[10, \"µF\"]")]).least("0"),
    Entry::measure("Inductance", "H", "inductance", &[("2 mH", "Quantity[2, \"mH\"]")]).least("0"),
    Entry::measure("Conductance", "S", "conductance", &[("5 S", "Quantity[5, \"S\"]")]).least("0"),
    Entry::measure("Resistivity", "ohm*m", "resistivity", &[("2 ohm*m", "Quantity[2, \"ohm*m\"]")]).least("0"),
    Entry::measure("ElectricField", "V/m", "electric field", &[("100 V/m", "Quantity[100, \"V/m\"]")]),
    Entry::measure("MagneticField", "T", "magnetic field|flux density", &[("2 T", "Quantity[2, \"T\"]")]),
    Entry::measure("MagneticFlux", "Wb", "magnetic flux", &[("3 Wb", "Quantity[3, \"Wb\"]")]),
    Entry::measure("NoiseDensity", "V/Hz^(1/2)", "noise density", &[("4 nV/Hz^(1/2)", "Quantity[4, \"nV/Hz^(1/2)\"]")]).least("0"),
    Entry::measure("MolarMass", "g/mol", "molar mass", &[("18 g/mol", "Quantity[18, \"g/mol\"]")]).least("0"),
    Entry::measure("Illuminance", "lx", "illuminance", &[("500 lx", "Quantity[500, \"lx\"]")]).least("0"),
]);
fn read_size(t: &str) -> Option<Expr> {
    unit::read(t).or_else(|| unit::exact(t))
}
/// In geometry a side may be 3 without anybody saying of what.
fn is_size(e: &Expr) -> bool {
    unit::of(e).is_some_and(|u| u.dim == unit::NONE && e.args_of("Quantity").is_none() || Some(u.dim) == unit::unit("m").map(|m| m.dim))
}
/// `Quantity[20, "degC"]` is a place on a scale. A difference is an amount of kelvin.
fn no_scale(e: &Expr) -> bool {
    unit::of(e).is_some_and(|u| u.zero.is_zero())
}
pub const BASICS: Area = Area::new("basics", "Numbers, words, units and lists", &[
    Entry::kind("Any", "anything", |_| true).samples(&[("2", "2"), ("x", "x"), ("{1, y}", "{1, y}")]),
    Entry::kind("Held", "an expression as it was typed", |_| true).samples(&[("x + 1", "x + 1"), ("3", "3")]),
    Entry::kind("Number", "a number", constant).read(number).samples(&[("2", "2"), ("3/4", "3/4"), ("0", "0"), ("-7", "-7")]),
    // Around 2^53 machine numbers begin to leave out whole numbers; the other is one below a square
    Entry::kind("Integer", "a whole number", |e| e.as_int().is_some()).read(|t| number(t).filter(|e| e.as_int().is_some())).also(&["Number"])
        .samples(&[("5", "5"), ("1", "1"), ("0", "0"), ("-3", "-3"), ("9007199254740993", "2^53 + 1"), ("9007199515875288", "94906267^2 - 1"), ("100000000000000000000", "10^20")]),
    Entry::kind("Share", "a part of a whole, from 0 to 1 or in percent", share).read(percent).samples(&[("0.5", "1/2"), ("75 %", "3/4"), ("0", "0"), ("1", "1")]).also(&["Number"]),
    Entry::kind("Truth", "True or False", |e| e.is_sym("True") || e.is_sym("False")).samples(&[("True", "True"), ("False", "False")]),
    Entry::kind("List", "a list in braces", Expr::is_list).read(listed).samples(&[("{2, 1}", "{2, 1}"), ("{}", "{}")]),
    Entry::kind("Text", "text in quotes", |e| e.as_str().is_some()).read(quoted).samples(&[("\"abc\"", "\"abc\""), ("\"\"", "\"\"")]),
    // Names that no table knows yet, a city or a word of a language, are typed without quotes. They count as words that
    // were not understood, so a reading that knows one of them goes first.
    Entry::kind("Words", "a few words", |e| e.as_str().is_some_and(|t| !t.trim().is_empty())).read(words).samples(&[("Tokyo", "\"Tokyo\""), ("New York", "\"New York\"")]),
    // School notation, only if every word in it is one of mathematics.
    Entry::kind("Formula", "a formula", |e| e.as_str().is_none() && !e.is_list()).read(formula).samples(&[("x^2", "x^2"), ("2 sin x", "2 Sin[x]")]),
    Entry::kind("Variable", "a name", |e| e.as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s))).read(|t| formula(t).filter(|e| e.as_sym().is_some())).samples(&[("x", "x")]),
    Entry::kind("Quantity", "a number with a unit", unit::is).read(unit::read).samples(&[("3 m/s", "Quantity[3, \"m/s\"]")]),
    Entry::value("Entity", "a thing with a name in a table"),
    Entry::value("Drawing", "a picture made of lines and shapes").short(|_| "a drawing".into()).formed(draw::is).samples(&[("line", "Drawing[{{\"line\", {{0, 0}, {1, 1}}, \"ink\", 1}}, {\"range\" -> {{0, 1}, {0, 1}}}, {}]")]),
    Entry::known("Sqrt[x: Number] -> Number", "the number whose square is x").ask(&["square root of {x}"]).examples(&[("square root of 16", "4")]).laws(&["Sqrt[x]^2 == x"]),
    Entry::run("Drawing[shapes: List, options: List, handles: List = {}] -> Drawing", "a picture: shapes, options and places to drag", Basis::Exact, drawing).cite("quod-area, draw.rs")
        .examples(&[("Drawing[{}, {\"range\" -> {{0, 1}, {0, 1}}}]", "Drawing[{}, {\"range\" -> {{0, 1}, {0, 1}}}, {}]"), ("Drawing[{{\"script\", 1}}, {\"range\" -> {{0, 1}, {0, 1}}}]", "refused shape"), ("Drawing[\"<svg>\", {}]", "refused list in braces")]),
    Entry::run("Plus[a: Quantity, b: Quantity] -> Quantity", "the sum of two quantities of the same kind", Basis::Exact, unit::math::plus).cite("SI brochure, 9th edition")
        .laws(&["Plus[a, b] == Plus[b, a]"]).examples(&[("Quantity[1, \"km\"] + Quantity[500, \"m\"]", "Quantity[3/2, \"km\"]"), ("Quantity[1, \"kg\"] + Quantity[1, \"m\"]", "refused different things"), ("Quantity[20, \"degC\"] + Quantity[5, \"K\"]", "Quantity[25, \"degC\"]"), ("Quantity[20, \"degC\"] + Quantity[5, \"degC\"]", "refused two places on a scale"), ("Quantity[1, \"EUR\"] + Quantity[1, \"USD\"]", "refused rate of exchange")]),
    Entry::run("Times[n: Number, q: Quantity] -> Quantity", "a multiple of a quantity", Basis::Exact, unit::math::times).cite("SI brochure, 9th edition").laws(&["Times[2, q] == Plus[q, q]"]).examples(&[("3 Quantity[2, \"m\"]", "Quantity[6, \"m\"]"), ("2 Quantity[20, \"degC\"]", "refused 0 of its own")]),
    Entry::run("Times[p: Quantity, q: Quantity] -> Any", "the product of two quantities", Basis::Exact, unit::math::both).cite("SI brochure, 9th edition").examples(&[("Quantity[2, \"m\"] Quantity[3, \"m\"]", "Quantity[6, \"m^2\"]"), ("Quantity[6, \"km\"]/Quantity[3, \"m\"]", "2000")]),
    Entry::run("Power[q: Quantity, n: Number] -> Any", "a power of a quantity", Basis::Exact, unit::math::power).cite("SI brochure, 9th edition").examples(&[("Quantity[4, \"m^2\"]^(1/2)", "Quantity[2, \"m\"]"), ("Quantity[4, \"m\"]^(1/2)", "Quantity[2, \"m^(1/2)\"]"), ("Quantity[4, \"m\"]^(1/5)", "refused no unit")]),
    Entry::run("Less[a: Quantity, b: Quantity] -> Truth", "is the first smaller?", Basis::Exact, unit::math::less).cite("SI brochure, 9th edition").examples(&[("Quantity[5, \"kg\"] < Quantity[4000, \"g\"]", "False"), ("Quantity[1, \"m\"] < Quantity[1, \"s\"]", "refused different things")]),
    Entry::run("LessEqual[a: Quantity, b: Quantity] -> Truth", "is the first not larger?", Basis::Exact, unit::math::at_most).cite("SI brochure, 9th edition").examples(&[("Quantity[20, \"degC\"] <= Quantity[68, \"degF\"]", "True")]),
    Entry::run("Greater[a: Quantity, b: Quantity] -> Truth", "is the first larger?", Basis::Exact, unit::math::greater).cite("SI brochure, 9th edition").examples(&[("Quantity[5, \"kg\"] > Quantity[4000, \"g\"]", "True")]),
    Entry::run("GreaterEqual[a: Quantity, b: Quantity] -> Truth", "is the first not smaller?", Basis::Exact, unit::math::at_least).cite("SI brochure, 9th edition").examples(&[("Quantity[5, \"kg\"] >= Quantity[5000, \"g\"]", "True")]),
    Entry::run("Equal[a: Quantity, b: Quantity] -> Truth", "are the two the same amount?", Basis::Exact, unit::math::equal).cite("SI brochure, 9th edition").examples(&[("Quantity[5, \"kg\"] == Quantity[5000, \"g\"]", "True"), ("Quantity[180, \"deg\"] == Quantity[Pi, \"rad\"]", "True")]),
    Entry::run("Unequal[a: Quantity, b: Quantity] -> Truth", "are the two different amounts?", Basis::Exact, unit::math::unequal).cite("SI brochure, 9th edition").examples(&[("Quantity[5, \"kg\"] != Quantity[5000, \"g\"]", "False")]),
    Entry::means("Less[a: Quantity, b: Quantity, c: Quantity] -> Truth", "do the three grow?", "a < b && b < c").examples(&[("Quantity[1, \"m\"] < Quantity[2, \"m\"] < Quantity[250, \"cm\"]", "True")]),
    Entry::means("LessEqual[a: Quantity, b: Quantity, c: Quantity] -> Truth", "does none of the three fall?", "a <= b && b <= c").examples(&[("Quantity[1, \"m\"] <= Quantity[100, \"cm\"] <= Quantity[90, \"cm\"]", "False")]),
    Entry::run("Max[l: Quantities] -> Quantity", "the largest of some quantities", Basis::Exact, unit::math::max).cite("SI brochure, 9th edition").laws(&["Max[l] == Max[Reverse[l]]", "Max[l] >= First[l]"]).examples(&[("Max[{Quantity[1, \"m\"], Quantity[200, \"cm\"], Quantity[3, \"ft\"]}]", "Quantity[200, \"cm\"]"), ("Max[Quantity[1, \"m\"], Quantity[1, \"s\"]]", "refused different things")]),
    Entry::run("Min[l: Quantities] -> Quantity", "the smallest of some quantities", Basis::Exact, unit::math::min).cite("SI brochure, 9th edition").laws(&["Min[l] <= Last[l]"]).examples(&[("Min[Quantity[0, \"degC\"], Quantity[0, \"degF\"]]", "Quantity[0, \"degF\"]")]),
    Entry::run("Abs[q: Quantity] -> Quantity", "the size of a quantity without its sign", Basis::Exact, unit::math::abs).cite("SI brochure, 9th edition").examples(&[("Abs[Quantity[-3, \"m\"]]", "Quantity[3, \"m\"]")]),
    Entry::run("Sign[q: Quantity] -> Integer", "1, 0 or -1, as a quantity is above, at or below 0", Basis::Exact, unit::math::sign).cite("SI brochure, 9th edition").examples(&[("Sign[Quantity[-3, \"m\"]]", "-1"), ("Sign[Quantity[3, \"degC\"]]", "refused 0 of its own")]),
    Entry::run("Sin[q: Quantity] -> Number", "the sine of an angle", Basis::Exact, unit::math::sin).cite("SI brochure, 9th edition").examples(&[("Sin[Quantity[30, \"deg\"]]", "1/2"), ("Sin[Quantity[1, \"m\"]]", "refused needs an angle")]),
    Entry::run("Cos[q: Quantity] -> Number", "the cosine of an angle", Basis::Exact, unit::math::cos).cite("SI brochure, 9th edition").examples(&[("Cos[Quantity[60, \"deg\"]]", "1/2"), ("Cos[Quantity[Pi, \"rad\"]]", "-1")]),
    Entry::run("Tan[q: Quantity] -> Number", "the tangent of an angle", Basis::Exact, unit::math::tan).cite("SI brochure, 9th edition").examples(&[("Tan[Quantity[45, \"deg\"]]", "1")]),
    Entry::run("Round[q: Quantity] -> Quantity", "the quantity in whole units", Basis::Exact, unit::math::round).cite("SI brochure, 9th edition").examples(&[("Round[Quantity[7/3, \"m\"]]", "Quantity[2, \"m\"]")]),
    Entry::run("Floor[q: Quantity] -> Quantity", "the whole units in a quantity", Basis::Exact, unit::math::floor).cite("SI brochure, 9th edition").examples(&[("Floor[Quantity[8/3, \"m\"]]", "Quantity[2, \"m\"]")]),
    Entry::run("Ceiling[q: Quantity] -> Quantity", "the whole units that a quantity needs", Basis::Exact, unit::math::ceiling).cite("SI brochure, 9th edition").examples(&[("Ceiling[Quantity[7/3, \"m\"]]", "Quantity[3, \"m\"]")]),
    Entry::kind("Quantities", "a list of quantities", unit::math::is_list).read(|t| listed(t).filter(unit::math::is_list)).also(&["List"]).samples(&[("{3 m, 2 cm}", "{Quantity[3, \"m\"], Quantity[2, \"cm\"]}")]),
    Entry::run("Sort[l: Quantities] -> Quantities", "quantities from the least to the most", Basis::Exact, unit::math::sort).cite("SI brochure, 9th edition").laws(&["Sort[Sort[l]] == Sort[l]"])
        .examples(&[("Sort[{Quantity[5, \"kg\"], Quantity[4000, \"g\"]}]", "{Quantity[4000, \"g\"], Quantity[5, \"kg\"]}"), ("Sort[{Quantity[Sqrt[2], \"m\"], Quantity[1, \"m\"]}]", "{Quantity[1, \"m\"], Quantity[Sqrt[2], \"m\"]}"), ("Sort[{Quantity[5, \"kg\"], Quantity[4, \"m\"]}]", "refused different things")]),
    Entry::run("Median[l: Quantities] -> Quantity", "the middle one of quantities in order", Basis::Exact, unit::math::median).cite("SI brochure, 9th edition").examples(&[("Median[{Quantity[5, \"kg\"], Quantity[4000, \"g\"], Quantity[1, \"g\"]}]", "Quantity[4000, \"g\"]")]),
    Entry::value("Around", "a number with its standard error, and what the error comes from").read(|t| unit::typed(t).filter(unit::is_around)).formed(unit::is_around).short(unit::math::around_text).samples(&[("3.2 ± 0.1", "Around[16/5, 1/10]"), ("5 ± 0.5", "Around[5, 1/2]")]),
    Entry::run("Around[value: Number, error: Number] -> Around", "a new measurement: a number that is known up to a standard error", Basis::Exact, unit::math::around).cite(GUM)
        .examples(&[("Around[3, 1/10]", "Around[3, 1/10]"), ("Around[3, -1]", "refused less than 0")]),
    // Shares of the same origin add up with their signs, so x - x is 0 and x + x^2 knows that both terms move together
    Entry::run("Around[value: Number, error: Number, origin: Any] -> Around", "a measurement with a name, or a result with the share of each measurement in its error", Basis::Exact, unit::math::around).cite(GUM)
        .examples(&[("Around[3, 1/10, \"b3\"] - Around[3, 1/10, \"b3\"]", "Around[0, 0]"), ("Around[3, 5, {{\"a\", 3}, {\"b\", 4}}] - Around[1, 3, \"a\"]", "Around[2, 4]"), ("Around[3, 9, {{\"a\", 3}, {\"b\", 4}}]", "refused do not make this error")]),
    Entry::run("Plus[a: Around, b: Around] -> Around", "the sum; errors with a common origin add up or cancel, others count by their squares", Basis::Machine, unit::math::around_plus).cite(GUM).laws(&["Plus[a, b] == Plus[b, a]", "Plus[Plus[a, b], Times[-1, b]] == Plus[a, Around[0, 0]]"]).examples(&[("Around[10, 3] + Around[5, 4]", "Around[15, 5]"), ("Around[1, 3] - Around[1, 4]", "Around[0, 5]"), ("Around[1, 1] + Around[1, 1]", "Around[2, 1.4142135623730951]")]),
    Entry::run("Plus[n: Number, a: Around] -> Around", "a number more, with the same error", Basis::Exact, unit::math::around_shift).cite(GUM).examples(&[("2 + Around[10, 3]", "Around[12, 3]")]),
    Entry::run("Times[a: Around, b: Around] -> Around", "the product, with the error of the first order", Basis::Machine, unit::math::around_times).cite(GUM).laws(&["Times[a, b] == Times[b, a]", "Times[a, 1 + a] == Plus[a, Power[a, 2]]", "Times[Times[a, b], Power[b, -1]] == Plus[a, Around[0, 0]]"]).examples(&[("Around[3, 1] Around[4, 1]", "Around[12, 5]"), ("Around[1, 1] Around[2, 1]", "Around[2, 2.23606797749979]")]),
    Entry::run("Times[n: Number, a: Around] -> Around", "a multiple, with the same multiple of the error", Basis::Exact, unit::math::around_scale).cite(GUM).examples(&[("-2 Around[10, 3]", "Around[-20, 6]")]),
    Entry::run("Times[a: Around, q: Quantity] -> Quantity", "a quantity times a number with an error", Basis::Exact, unit::math::times).cite(GUM).examples(&[("Around[10, 3] Quantity[2, \"m\"]", "Quantity[Around[20, 6], \"m\"]")]),
    Entry::run("Power[a: Around, n: Number] -> Around", "a power, with the error of the first order", Basis::Machine, unit::math::around_power).cite(GUM).examples(&[("Around[3, 1/10]^2", "Around[9, 3/5]"), ("1/Around[2, 1/2]", "Around[1/2, 1/8]"), ("Around[0, 1]^(1/2)", "refused value is 0"), ("Around[-2, 1]^(1/2)", "refused no real number")]),
    Entry::run("Sin[a: Around] -> Around", "the sine, with the error of the first order", Basis::Machine, unit::math::around_sin).cite(GUM).examples(&[("Sin[Around[0, 1/10]]", "Around[0, 1/10]")]),
    Entry::run("Cos[a: Around] -> Around", "the cosine, with the error of the first order", Basis::Machine, unit::math::around_cos).cite(GUM).laws(&["Plus[Power[Sin[a], 2], Power[Cos[a], 2]] == Around[1, 0]"]).examples(&[("Cos[Around[0, 1/10]]", "Around[1, 0]")]),
    Entry::run("Tan[a: Around] -> Around", "the tangent, with the error of the first order", Basis::Machine, unit::math::around_tan).cite(GUM).laws(&["Times[Tan[a], Cos[a]] == Sin[a]"]).examples(&[("Tan[Around[0, 1/10]]", "Around[0, 1/10]")]),
    Entry::run("ArcTan[a: Around] -> Around", "the angle of a slope, with the error of the first order", Basis::Machine, unit::math::around_arctan).cite(GUM).examples(&[("ArcTan[Around[0, 1/10]]", "Around[0, 1/10]"), ("ArcTan[Around[1, 1/10]]", "Around[0.7853981633974483, 0.05]")]),
    Entry::run("Exp[a: Around] -> Around", "the exponential, with the error of the first order", Basis::Machine, unit::math::around_exp).cite(GUM).examples(&[("Exp[Around[0, 1/10]]", "Around[1, 1/10]")]),
    Entry::run("Log[a: Around] -> Around", "the natural logarithm, with the error of the first order", Basis::Machine, unit::math::around_log).cite(GUM).laws(&["Exp[Log[a]] == Plus[a, Around[0, 0]]"]).examples(&[("Log[Around[1, 1/10]]", "Around[0, 1/10]"), ("Log[Around[0, 1/10]]", "refused above 0")]),
    Entry::run("ConvertTo[q: Quantity, unit: Text] -> Quantity", "the same quantity in another unit", Basis::Exact, unit::math::convert).cite("SI brochure, 9th edition")
        .examples(&[("ConvertTo[Quantity[36, \"km/h\"], \"m/s\"]", "Quantity[10, \"m/s\"]"), ("ConvertTo[Quantity[77, \"degF\"], \"degC\"]", "Quantity[25, \"degC\"]"), ("ConvertTo[Quantity[1, \"kg\"], \"m\"]", "refused different things")]),
    Entry::means("QuantityMagnitude[q: Quantity] -> Any", "the number of a quantity", "Part[q, 1]").examples(&[("QuantityMagnitude[Quantity[3, \"m\"]]", "3")]),
]);
const GUM: &str = "JCGM 100:2008, section 5.1.2";
fn drawing(cx: &mut Cx, a: &[Expr]) -> R {
    let e = Expr::call("Drawing", a.to_vec());
    if draw::is(&e) { Ok(Out::Done(e)) } else { cx.refuse(No::Input, "This list has a shape, an option or a handle that a picture cannot have. The help for Drawing lists them") }
}
/// A number, also one that is not written out: Sqrt[2] + Pi, ArcTan[2], Zeta[3].
fn constant(e: &Expr) -> bool {
    const F: &[&str] = &["Plus", "Times", "Power", "Sqrt", "Log", "Exp", "Sin", "Cos", "Tan", "Cot", "Sec", "Csc", "ArcSin", "ArcCos", "ArcTan", "ArcCot", "ArcSec", "ArcCsc", "Sinh", "Cosh", "Tanh", "Coth", "Sech", "Csch",
        "ArcSinh", "ArcCosh", "ArcTanh", "ArcCoth", "ArcSech", "ArcCsch", "Abs", "Min", "Max", "Mod", "Cbrt", "Gamma", "LogGamma", "PolyGamma", "Beta", "Factorial", "Zeta", "PolyLog", "Erf", "Erfc", "Erfi", "ExpIntegralEi", "LogIntegral",
        "SinIntegral", "CosIntegral", "FresnelS", "FresnelC", "EllipticK", "EllipticE", "ProductLog", "BesselJ", "BesselY", "BesselI", "BesselK", "HarmonicNumber"];
    !e.any(&mut |t| match t.head_name() {
        _ if t.is_number() || t.as_sym().is_some_and(|s| quod_expr::is_constant_sym(s) || s.name() == "I" || F.contains(&s.name())) => false,
        h => !h.is_some_and(|h| F.contains(&h)),
    })
}
fn share(e: &Expr) -> bool {
    let value = || quod_code::compile(std::slice::from_ref(e), &[], &quod_code::standard).ok()?.run::<f64>(&[])?.first().copied();
    constant(e) && value().is_none_or(|x| (0.0..=1.0).contains(&x))
}
/// A plain number is not taken for percent, and percent not for a plain number: "5 %" for a `Number` is not understood.
fn percent(t: &str) -> Option<Expr> {
    let of = ["%", " percent", " per cent"].iter().find_map(|p| t.trim().strip_suffix(p));
    match of { Some(n) => unit::exact(n.trim()).and_then(|n| n.as_rat()).map(|n| Expr::rat(&n * &quod_num::Rat::frac(1, 100))), None => number(t) }
}
fn number(t: &str) -> Option<Expr> {
    if t.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '.')) { unit::exact(t) } else { None }
}
/// Small letters without accents, so that "Zurich", "sao paulo" and "Zürich", "São Paulo" are the same words. Tables,
/// phrases and questions all go through here.
pub fn fold(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars().flat_map(char::to_lowercase) {
        let plain = match c {
            c if c.is_ascii() => { s.push(c); continue }
            'à'..='å' | 'ā' | 'ă' | 'ą' => "a", 'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c", 'ď' | 'đ' | 'ð' => "d", 'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e", 'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
            'ĥ' | 'ħ' => "h", 'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => "i", 'ĵ' => "j", 'ķ' => "k", 'ĺ' | 'ļ' | 'ľ' | 'ł' => "l", 'ñ' | 'ń' | 'ņ' | 'ň' => "n", 'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
            'ŕ' | 'ř' => "r", 'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => "s", 'ţ' | 'ť' | 'ț' => "t", 'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u", 'ŵ' => "w", 'ý' | 'ÿ' | 'ŷ' => "y", 'ź' | 'ż' | 'ž' => "z",
            'ß' => "ss", 'æ' => "ae", 'œ' => "oe", 'þ' => "th", '\u{300}'..='\u{36f}' => "",
            c => { s.push(c); continue }
        };
        s += plain;
    }
    s
}
/// Everything between two quotes, spaces as well.
fn quoted(t: &str) -> Option<Expr> {
    let of = |a, b| t.trim().strip_prefix(a).and_then(|t: &str| t.strip_suffix(b));
    of('"', '"').or_else(|| of('\u{201c}', '\u{201d}')).filter(|t| !t.contains('"')).map(Expr::str)
}
/// What stands between the commas of `{1, {2, 3}, "a, b"}`.
fn inside(t: &str) -> Option<Vec<&str>> {
    let t = t.trim().strip_prefix('{')?.strip_suffix('}')?;
    let (mut v, mut from, mut depth, mut quote) = (vec![], 0, 0, false);
    for (k, c) in t.char_indices() {
        match c {
            '"' => quote = !quote,
            _ if quote => {}
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => { v.push(&t[from..k]); from = k + 1 }
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    if v.is_empty() && t.trim().is_empty() {
        return Some(v);
    }
    v.push(&t[from..]);
    (depth == 0 && !quote).then_some(v)
}
/// Quantities, or numbers, texts in quotes, formulas and lists of them. `3 m` in a list is no product, so a list with some
/// quantities and something else is not read.
fn listed(t: &str) -> Option<Expr> {
    if let Some(v) = inside(t)?.into_iter().map(unit::read).collect::<Option<Vec<_>>>() {
        return Some(Expr::list(v));
    }
    let one = |t: &str| number(t.trim()).or_else(|| quoted(t)).or_else(|| listed(t)).or_else(|| if unit::read(t).is_some() { None } else { formula(t) });
    inside(t)?.into_iter().map(one).collect::<Option<Vec<_>>>().map(Expr::list)
}
/// At most four words, or anything in quotes.
fn words(t: &str) -> Option<Expr> {
    if let Some(e) = quoted(t) {
        return Some(e).filter(|e| e.as_str().is_some_and(|t| !t.trim().is_empty()));
    }
    let t = t.trim();
    let ok = |w: &str| w.starts_with(char::is_alphabetic) && w.chars().all(|c| c.is_alphabetic() || matches!(c, '\'' | '-' | '.')) && w != "and";
    (!t.is_empty() && t.split_whitespace().count() < 5 && t.split_whitespace().all(ok)).then(|| Expr::str(t))
}
fn formula(t: &str) -> Option<Expr> {
    let e = quod_expr::parse_math(t).ok()?;
    // A word of more than one letter that is not a function or constant is a word of the question.
    let odd = |t: &Expr| t.as_sym().is_some_and(|s| s.name().chars().count() > 1 && !s.name().starts_with(char::is_uppercase)) || t.as_str().is_some();
    (!e.any(&mut |t| odd(t))).then_some(e)
}
