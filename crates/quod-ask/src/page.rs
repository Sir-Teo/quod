//! What an answer looks like: a [`Page`], as data. `docs/ASK.md` describes the JSON.
use crate::teller::By;
use quod_check::Proof;
use quod_expr::{to_mathml, to_tex, Expr};
use quod_graphics::scene::{esc, list};
use quod_graphics::Scene;

/// The version of the JSON. It changes when a reader of the old one would misread the new one.
pub const VERSION: u32 = 1;

/// How far a result was verified. "Proved" can only be made from a [`Proof`], which only the checker hands out, or be
/// taken over from the engine's verdict, which follows the same rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Grade(Level);
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Level {
    Proved,
    Exact,
    Certified,
    Checked,
    /// Proved from suppositions, which are named beside it.
    Follows,
    Sourced,
    Derived,
    Estimate,
    Unverified,
    NoClaim,
}
impl Grade {
    /// Worked out exactly by one method, without a second one to confirm it.
    pub const EXACT: Grade = Grade(Level::Exact);
    /// Every digit shown is guaranteed by error bounds.
    pub const CERTIFIED: Grade = Grade(Level::Certified);
    /// Numerical evidence agrees; not a proof.
    pub const CHECKED: Grade = Grade(Level::Checked);
    /// Read from a named source.
    pub const SOURCED: Grade = Grade(Level::Sourced);
    /// Exact arithmetic on sourced figures.
    pub const DERIVED: Grade = Grade(Level::Derived);
    pub const ESTIMATE: Grade = Grade(Level::Estimate);
    pub const UNVERIFIED: Grade = Grade(Level::Unverified);
    /// Nothing is claimed, as for a picture.
    pub const NO_CLAIM: Grade = Grade(Level::NoClaim);

    /// A proof that something equals itself says nothing, so it earns nothing.
    pub fn proved(p: &Proof) -> Grade {
        // What rests on suppositions is never called proved
        if p.is_trivial() { Grade::NO_CLAIM } else if p.kind() == quod_check::Kind::File && !p.conditions().is_empty() { Grade(Level::Follows) } else { Grade(Level::Proved) }
    }
    /// The same for a result that exact rewriting gave: where the proof is trivial, it is that rewriting that vouches.
    pub fn exact_or_proved(p: &Proof) -> Grade {
        if p.is_trivial() { Grade::EXACT } else { Grade(Level::Proved) }
    }
    /// What the kernel says about its own answer. It calls something proved only with a proof of the checker.
    pub fn of(g: quod_kernel::Grade) -> Grade {
        use quod_kernel::Grade as G;
        Grade(match g {
            G::Proved => Level::Proved,
            G::Exact => Level::Exact,
            G::Certified => Level::Certified,
            G::Sourced => Level::Sourced,
            G::Checked => Level::Checked,
            G::Unverified => Level::Unverified,
            _ => Level::NoClaim,
        })
    }
    /// The same in the kernel's terms, never more than is claimed here.
    pub fn kernel(self) -> quod_kernel::Grade {
        use quod_kernel::Grade as G;
        match self.0 {
            Level::Proved => G::Proved,
            Level::Exact => G::Exact,
            Level::Certified => G::Certified,
            Level::Sourced | Level::Derived => G::Sourced,
            Level::Checked => G::Checked,
            Level::Estimate | Level::Unverified => G::Unverified,
            // The kernel has no word for it, and its nearest one claims too much
            Level::Follows | Level::NoClaim => G::NoClaim,
        }
    }
    pub fn name(self) -> &'static str {
        match self.0 {
            Level::Proved => "proved",
            Level::Exact => "exact",
            Level::Certified => "certified",
            Level::Checked => "checked",
            Level::Follows => "follows",
            Level::Sourced => "sourced",
            Level::Derived => "derived",
            Level::Estimate => "estimate",
            Level::Unverified => "unverified",
            Level::NoClaim => "none",
        }
    }
    /// Does the page vouch for the result? Estimates and unverified results are shown without that.
    pub fn is_badge(self) -> bool {
        !matches!(self.0, Level::Estimate | Level::Unverified | Level::NoClaim)
    }
}

/// Something to show: words, or mathematics that is typeset.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub text: String,
    pub math: Option<Expr>,
}
/// The language writes == and ||; a sentence does not.
pub fn plain(t: &str) -> String {
    if t.contains('"') { t.into() } else { quod_expr::powers(t).replace(" == ", " = ").replace(" || ", " or ").replace(" && ", " and ") }
}
impl From<&Expr> for Piece {
    fn from(e: &Expr) -> Piece {
        // Quantity[9, "J"] is how the language writes 9 J
        let units = e.any(&mut |t| t.head_name() == Some("Quantity"));
        let text = if units { e.rebuild_with(&|t| match t.args_of("Quantity") { Some([v, u]) => Some(Expr::sym(&format!("{v} {}", u.as_str()?))), _ => None }, &mut |t| t).to_string() } else { e.to_string() };
        Piece { text: plain(&text), math: Some(e.clone()) }
    }
}
impl From<Expr> for Piece {
    fn from(e: Expr) -> Piece {
        Piece::from(&e)
    }
}
impl From<&str> for Piece {
    fn from(t: &str) -> Piece {
        Piece { text: t.into(), math: None }
    }
}
impl From<String> for Piece {
    fn from(text: String) -> Piece {
        Piece { text, math: None }
    }
}
/// Another question, ready to be asked.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub text: String,
    pub query: String,
}
impl Link {
    pub fn new(text: impl Into<String>, query: impl Into<String>) -> Link {
        Link { text: text.into(), query: query.into() }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// What was done. Formulas inside are marked ⟦like this⟧.
    pub say: String,
    /// The equation this step starts from, where `math` is what follows from it
    pub from: Option<Piece>,
    pub math: Option<Piece>,
    /// Confirmed on its own by the checker
    pub checked: bool,
    /// The rule that made it, if that is an entry with a page of its own; otherwise empty
    pub rule: &'static str,
    pub steps: Vec<Step>,
}
impl Step {
    pub fn new(say: impl Into<String>, math: impl Into<Piece>) -> Step {
        Step { say: say.into(), from: None, math: Some(math.into()), checked: false, rule: "", steps: vec![] }
    }
    pub fn words(say: impl Into<String>) -> Step {
        Step { say: say.into(), from: None, math: None, checked: false, rule: "", steps: vec![] }
    }
}
/// How the question was understood.
#[derive(Clone, Debug, Default)]
pub struct Reading {
    /// The area that answered, such as "geometry"
    pub area: &'static str,
    /// The whole question in other words
    pub text: String,
    pub math: Option<Expr>,
    /// Words that were read as other words: as typed, as read
    pub corrected: Vec<(String, String)>,
    /// Conventions used where the text could mean something else
    pub conventions: Vec<String>,
    /// Words that no reader has listened to. `conventions` names them in a sentence for the page
    pub left: Vec<String>,
    /// Who said the question in other words, in this order. Not shown: `quod-all answers` writes it down
    pub by: Vec<By>,
    /// Readings that were possible but not taken
    pub others: Vec<Link>,
}
#[derive(Clone, Debug)]
pub struct Answer {
    pub title: String,
    /// The headline, one line for each result
    pub lines: Vec<Piece>,
    /// The result as a value for a program, unrounded
    pub value: Option<Expr>,
    pub decimal: Option<String>,
    pub unit: Option<String>,
    pub grade: Grade,
    /// One sentence that says what the grade rests on
    pub reason: String,
    /// The result holds when all of these do.
    pub conditions: Vec<Piece>,
}
impl Answer {
    /// Is the decimal the value itself, and not rounded?
    pub fn ends(&self) -> bool {
        use crate::numbers::{finite, plain, scientific};
        let digits = |r: &quod_num::Rat| self.decimal.as_ref().is_some_and(|d| *d == plain(r) || *d == scientific(r, 40));
        self.value.as_ref().and_then(Expr::as_rat).is_some_and(|r| finite(&r) && digits(&r))
    }
    /// 500000000000000000 Pi/37284993579113511 hp says less than 42.129 hp, which then goes first. What it was goes beside it.
    pub fn readable(&mut self) -> Option<Piece> {
        let [l] = &mut self.lines[..] else { return None };
        let long = l.text.split(|c: char| !c.is_ascii_digit()).any(|d| d.len() > 11);
        let unit = self.unit.is_some() || self.value.as_ref()?.any(&mut |t| t.head_name() == Some("Quantity"));
        if !long || !unit || !l.text.contains('/') { return None }
        Some(std::mem::replace(l, format!("≈ {}", self.decimal.take()?).into()))
    }
}
/// Why there is no answer, and what does work.
#[derive(Clone, Debug)]
pub struct Problem {
    pub message: String,
    /// The word or character that was not understood
    pub word: Option<String>,
    pub nearest: Vec<Link>,
}
/// One row of a card that lists facts.
#[derive(Clone, Debug)]
pub struct Row {
    pub label: String,
    pub value: Piece,
    pub grade: Grade,
    pub query: Option<String>,
}
/// Where a figure comes from. Many licences ask for this to be visible.
#[derive(Clone, Debug, PartialEq)]
pub struct Credit {
    pub claim: String,
    pub value: String,
    /// The year or edition the figure is for
    pub valid: String,
    pub source: String,
    pub licence: String,
    pub url: String,
    pub retrieved: String,
}
#[derive(Clone, Debug)]
pub struct Span {
    /// Machine numbers for drawing; None is an end at infinity
    pub from: Option<f64>,
    pub to: Option<f64>,
    pub from_text: String,
    pub to_text: String,
    pub from_closed: bool,
    pub to_closed: bool,
}
pub enum Body {
    Plot(Box<Scene>),
    /// Parts of the real line, single points included
    NumberLine(Vec<Span>),
    Steps(Vec<Step>),
    Rows(Vec<Row>),
    Table { head: Vec<String>, rows: Vec<Vec<String>> },
    /// label, height, part of what was asked about
    Bars(Vec<(String, f64, bool)>),
    Notes(Vec<String>),
    Links(Vec<Link>),
    Sources(Vec<Credit>),
    /// Input for the notebook that gives the same result
    Code(String),
    /// A picture that an area drew, as markup, with places to drag and sliders; `source` is what `quod_pull` needs to draw the
    /// next one, `code` the call that drew this one. `sound` is empty, or a WAV file in Base64 to be heard with it.
    Drawing { svg: String, source: String, code: String, handles: usize, sliders: Vec<Slider>, sound: String },
    /// A value that arranges others, as markup with classes only and as lines of text; `code` is the call that makes it.
    /// `live` is empty, or the JSON of the inputs that move in it: `{"source": "...", "inputs": [...], "said": "..."}`.
    Layout { html: String, text: String, code: String, live: String },
    /// The call of a picture that is still to be drawn. Whoever knows the areas puts the drawing there or leaves it out.
    Call(Expr),
    /// What a checker of proofs said about a file, word for word, and the files to take along
    Files { said: String, files: Vec<Taken> },
    /// The report of quod-work on pasted working, as its own JSON and as text
    Working { json: String, text: String },
}
/// A file that a card offers.
#[derive(Clone, Debug)]
pub struct Taken {
    pub name: &'static str,
    pub about: String,
    pub text: String,
}
/// A number that a picture depends on, changed beside it.
#[derive(Clone, Debug)]
pub struct Slider {
    pub handle: usize,
    pub name: String,
    pub value: f64,
    pub from: f64,
    pub to: f64,
    /// 0 if it moves without a grid.
    pub step: f64,
}
pub struct Card {
    pub id: &'static str,
    pub title: String,
    pub body: Body,
}
impl Card {
    pub fn new(id: &'static str, title: impl Into<String>, body: Body) -> Card {
        Card { id, title: title.into(), body }
    }
}
/// A question and what is known about it.
pub struct Page {
    pub query: String,
    pub reading: Reading,
    pub answer: Option<Answer>,
    pub problem: Option<Problem>,
    pub cards: Vec<Card>,
    /// More cards can be computed.
    pub more: bool,
}
impl Page {
    /// The page of a text before anything is found out about it.
    pub fn of(text: &str) -> Page {
        Page { query: text.trim().into(), reading: Reading::default(), answer: None, problem: None, cards: vec![], more: false }
    }
}

// ---------- JSON ----------
/// Formulas longer than this are sent as text only: nobody can read them typeset.
const LONGEST: usize = 1500;
fn cut(t: &str) -> String {
    match t.char_indices().nth(100_000) {
        Some((k, _)) => esc(&format!("{}…", &t[..k])),
        None => esc(t),
    }
}
fn some(t: &Option<String>) -> String {
    t.as_ref().map_or("null".into(), |t| esc(t))
}
fn strings(v: &[String]) -> String {
    list(v, |t| esc(t))
}
impl Piece {
    fn json(&self) -> String {
        match &self.math {
            Some(e) if e.leaves() < LONGEST => format!("{{\"text\":{},\"mathml\":{},\"tex\":{}}}", cut(&self.text), esc(&to_mathml(e)), esc(&to_tex(e))),
            _ => format!("{{\"text\":{}}}", cut(&self.text)),
        }
    }
}
impl Link {
    fn json(&self) -> String {
        format!("{{\"text\":{},\"query\":{}}}", esc(&self.text), esc(&self.query))
    }
}
impl Step {
    fn json(&self) -> String {
        let parts = self.say.split(['⟦', '⟧']).enumerate().filter(|(_, p)| !p.is_empty()).map(|(k, p)| match quod_expr::parse(p) {
            Ok(e) if k % 2 == 1 => Piece::from(e).json(),
            _ => esc(p),
        });
        let some = |p: &Option<Piece>| p.as_ref().map_or("null".into(), Piece::json);
        format!("{{\"say\":[{}],\"from\":{},\"math\":{},\"checked\":{},\"rule\":{},\"steps\":{}}}", parts.collect::<Vec<_>>().join(","), some(&self.from), some(&self.math), self.checked, esc(self.rule), list(&self.steps, Step::json))
    }
}
impl Card {
    pub fn json(&self) -> String {
        let end = |v: Option<f64>| v.map_or("null".into(), quod_graphics::scene::full);
        let (kind, body) = match &self.body {
            Body::Plot(s) => ("plot", format!("\"scene\":{}", s.json())),
            Body::NumberLine(v) => (
                "number-line",
                format!("\"spans\":{}", list(v, |s| format!("{{\"from\":{},\"to\":{},\"fromText\":{},\"toText\":{},\"fromClosed\":{},\"toClosed\":{}}}", end(s.from), end(s.to), esc(&s.from_text), esc(&s.to_text), s.from_closed, s.to_closed))),
            ),
            Body::Steps(v) => ("steps", format!("\"steps\":{}", list(v, Step::json))),
            Body::Rows(v) => ("rows", format!("\"rows\":{}", list(v, |r| format!("{{\"label\":{},\"value\":{},\"grade\":\"{}\",\"query\":{}}}", esc(&r.label), r.value.json(), r.grade.name(), some(&r.query))))),
            Body::Table { head, rows } => ("table", format!("\"head\":{},\"rows\":{}", strings(head), list(rows, |r| strings(r)))),
            Body::Bars(v) => ("bars", format!("\"bars\":{}", list(v, |b| format!("{{\"label\":{},\"height\":{},\"marked\":{}}}", esc(&b.0), end(Some(b.1)), b.2)))),
            Body::Notes(v) => ("notes", format!("\"notes\":{}", strings(v))),
            Body::Links(v) => ("links", format!("\"links\":{}", list(v, Link::json))),
            Body::Sources(v) => (
                "sources",
                format!("\"sources\":{}", list(v, |c| format!("{{\"claim\":{},\"value\":{},\"valid\":{},\"source\":{},\"licence\":{},\"url\":{},\"retrieved\":{}}}", esc(&c.claim), esc(&c.value), esc(&c.valid), esc(&c.source), esc(&c.licence), esc(&c.url), esc(&c.retrieved)))),
            ),
            Body::Code(t) => ("code", format!("\"code\":{}", cut(t))),
            Body::Drawing { svg, source, code, handles, sliders, sound } => ("drawing", format!("\"svg\":{},\"source\":{},\"code\":{},\"handles\":{handles},\"sound\":{},\"sliders\":{}", esc(svg), esc(source), esc(code), esc(sound), list(sliders, |s| format!("{{\"handle\":{},\"name\":{},\"value\":{},\"from\":{},\"to\":{},\"step\":{}}}", s.handle, esc(&s.name), end(Some(s.value)), end(Some(s.from)), end(Some(s.to)), s.step)))),
            Body::Layout { html, code, live, .. } => ("layout", format!("\"html\":{},\"code\":{}{}", esc(html), esc(code), if live.is_empty() { String::new() } else { format!(",\"live\":{live}") })),
            Body::Call(e) => ("code", format!("\"code\":{}", cut(&e.to_string()))),
            Body::Files { said, files } => ("files", format!("\"said\":{},\"files\":{}", esc(said), list(files, |f| format!("{{\"name\":{},\"about\":{},\"text\":{}}}", esc(f.name), esc(&f.about), esc(&f.text))))),
            Body::Working { json, .. } => ("working", format!("\"report\":{json}")),
        };
        format!("{{\"id\":\"{}\",\"kind\":\"{kind}\",\"title\":{},{body}}}", self.id, esc(&self.title))
    }
}
/// The formula in a request such as Solve[x^2 == 4, x]: a reader wants to see the equation, not the name of the function.
fn asked_about(e: &Expr) -> &Expr {
    match (e.head_name(), e.args()) {
        (Some("Solve" | "NSolve" | "Reduce" | "Factor" | "Expand" | "Simplify" | "FullSimplify" | "Together" | "Apart" | "FunctionDomain" | "FactorInteger" | "PrimeQ" | "N"), [f, ..]) => f,
        _ => e,
    }
}
impl Reading {
    /// The words with their formulas set as such.
    fn say(&self) -> Vec<Piece> {
        // Every largest part of `e` that the words contain
        fn mark(e: &Expr, text: &str, found: &mut Vec<(usize, usize, Piece)>) {
            if e.args().is_empty() {
                return;
            }
            let t = plain(&e.to_string());
            let free = |a: usize| found.iter().all(|f| a + t.len() <= f.0 || f.1 <= a);
            match text.match_indices(&t).map(|m| m.0).find(|a| free(*a)) {
                Some(a) => found.push((a, a + t.len(), Piece::from(e))),
                None => e.args().iter().for_each(|x| mark(x, text, found)),
            }
        }
        let (text, mut found) = (&self.text, vec![]);
        match &self.math {
            // These have a notation of their own that says all of it
            Some(e) if matches!(e.head_name(), Some("Integrate" | "D" | "Sum" | "Product" | "Limit")) => return vec![e.into()],
            Some(e) if e.leaves() < LONGEST => mark(e, text, &mut found),
            // A matrix in the words of an area that has no expression for the whole question
            _ => {
                if let (Some(a), Some(b)) = (text.find("{{"), text.find("}}")) {
                    if let Some(Ok(e)) = text.get(a..b + 2).map(quod_expr::parse) {
                        found.push((a, b + 2, e.into()));
                    }
                }
            }
        }
        found.sort_by_key(|f| f.0);
        let (mut out, mut at) = (vec![], 0);
        for (a, b, p) in found {
            out.push(text[at..a].into());
            out.push(p);
            at = b;
        }
        out.push(text[at..].into());
        out.retain(|p: &Piece| !p.text.is_empty());
        out
    }
    pub fn json(&self) -> String {
        format!(
            "{{\"area\":{},\"text\":{},\"say\":{},\"math\":{},\"corrected\":{},\"conventions\":{},\"others\":{}}}",
            esc(self.area),
            cut(&self.text),
            list(&self.say(), |p| if p.math.is_some() { p.json() } else { cut(&p.text) }),
            self.math.as_ref().map_or("null".into(), |e| Piece::from(asked_about(e)).json()),
            list(&self.corrected, |(a, b)| format!("{{\"from\":{},\"to\":{}}}", esc(a), esc(b))),
            strings(&self.conventions),
            list(&self.others, Link::json)
        )
    }
}
impl Page {
    pub fn json(&self) -> String {
        let answer = self.answer.as_ref().map_or("null".into(), |a| {
            format!(
                "{{\"title\":{},\"lines\":{},\"value\":{},\"decimal\":{},\"ends\":{},\"unit\":{},\"grade\":\"{}\",\"badge\":{},\"reason\":{},\"conditions\":{}}}",
                esc(&a.title),
                list(&a.lines, Piece::json),
                a.value.as_ref().map_or("null".into(), |v| cut(&v.to_string())),
                some(&a.decimal),
                a.ends(),
                some(&a.unit),
                a.grade.name(),
                a.grade.is_badge(),
                esc(&a.reason),
                list(&a.conditions, Piece::json)
            )
        });
        let problem = self.problem.as_ref().map_or("null".into(), |p| format!("{{\"message\":{},\"word\":{},\"nearest\":{}}}", esc(&p.message), some(&p.word), list(&p.nearest, Link::json)));
        format!("{{\"version\":{VERSION},\"query\":{},\"reading\":{},\"answer\":{answer},\"problem\":{problem},\"cards\":{},\"more\":{}}}", esc(&self.query), self.reading.json(), list(&self.cards, Card::json), self.more)
    }
}
