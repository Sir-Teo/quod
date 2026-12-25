//! Statements in, proofs out. A sentence is read ([`sentence`]) from what was typed, before anything is calculated; numbers
//! that contradict it are looked for ([`refute`]); then the ways to prove ([`ways`]) write a proof file, which quod-proof checks.
//! Nothing in this crate is trusted: an answer that says "proved" says what the checker said about the file.
#![forbid(unsafe_code)]
pub mod door;
pub mod laws;
pub mod lean;
pub mod logic;
pub mod refute;
pub mod sentence;
pub mod statement;
pub mod term;
pub mod ways;
pub mod write;

use logic::*;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{convert::{from_poly, to_poly, Gens}, factor};
use sentence::Reading;
use statement::*;
use std::sync::Arc;
use term::{inv, name, number, Term};
use ways::{algebra::Atoms, equal::inverses, Prover};
use write::{questions, Book, Example, Fact, Writer};

/// A proof file that the checker accepted
#[derive(Clone, Debug)]
pub struct File {
    pub text: String,
    /// The sentence of the checker about this file
    pub said: quod_proof::Shown,
    /// The idea of the proof in words
    pub notes: Vec<String>,
    pub steps: usize,
}
#[derive(Clone, Debug)]
pub enum Outcome {
    Proved(File),
    /// True where every division has a value: the conditions that were added
    TrueIf(Vec<Claim>, File),
    /// Numbers for which the conditions hold and the claim does not; both sides of the claim, if it has sides
    False(Values, Option<(Rat, Rat)>),
    /// It follows from laws, figures and what you said
    Follows(Vec<laws::Given>, File),
    /// Numbers for which all of it holds, what follows for them, and what was said
    DoesNotFollow { given: Vec<laws::Given>, values: String, left: String, right: String },
    /// With what was tried
    CannotTell(String),
    /// The word that has no meaning here
    Unread(String),
    /// The two sentences that may be meant
    AskedBack(String, String),
}
#[derive(Clone, Debug)]
pub struct Judged {
    /// What was understood, as a sentence
    pub reading: String,
    pub statement: Option<Statement>,
    /// Words such as `prove` or `if` say that this is a statement and no equation to solve
    pub asked: bool,
    pub outcome: Outcome,
}

/// A text that was read, before anything is looked for
pub enum Read {
    /// There is nothing more to look for
    Done(Judged),
    /// A statement, and whether words such as `prove` say that it is one and no equation to solve
    Open(Statement, bool),
}
/// None if the text is no statement
pub fn read(text: &str) -> Option<Read> {
    if let Some(j) = laws::judge(text) { return Some(Read::Done(j)) }
    let done = |asked, outcome| Some(Read::Done(Judged { reading: String::new(), statement: None, asked, outcome }));
    match sentence::read(text)? {
        Reading::Claim(s, asked) => Some(Read::Open(s, asked)),
        Reading::Unread(w, asked) => done(asked, Outcome::Unread(w)),
        Reading::Two(a, b) => done(false, Outcome::AskedBack(a, b)),
    }
}
pub fn judge(text: &str) -> Option<Judged> {
    Some(match read(text)? { Read::Done(j) => j, Read::Open(s, asked) => settle(s, asked) })
}
/// Numbers that contradict it, or a proof, or neither
pub fn settle(s: Statement, asked: bool) -> Judged {
    let done = |reading: String, s: Statement, outcome| Judged { reading, statement: Some(s), asked, outcome };
    let search = refute::search(&s);
    if let Some(v) = search.found {
        let sides = sides(&s.claim, &v);
        return done(s.say(false), s, Outcome::False(v, sides));
    }
    let tried = if s.letters.is_empty() { "It speaks of these numbers only, and I could not work it out.".into() } else { format!("I found no numbers that contradict it, among {} sets that fit the conditions.", search.tried) };
    if s.all_claims().any(|c| matches!(c, Claim::TwoPrimes(_))) { return done(s.say(false), s, Outcome::CannotTell(two_primes())) }
    let s = with_conditions(s);
    let added: Vec<Claim> = s.given[..s.added].to_vec();
    let order = |c: &Claim| { fn f(c: &Claim) -> bool { match c { Claim::Rel(r, ..) => !matches!(r, Rel::Eq | Rel::Ne), Claim::Or(v) | Claim::And(v) => v.iter().any(f), _ => false } } f(c) };
    let real = s.letters.iter().any(|l| l.sort == Sort::Real);
    // Without an order it is tried for all numbers first, then for the real ones
    for any in if real && !s.all_claims().any(order) { &[true, false][..] } else { &[false][..] } {
        if let Some(f) = prove(&s, *any, search.fits.as_ref()) {
            return done(s.say(*any), s, if added.is_empty() { Outcome::Proved(f) } else { Outcome::TrueIf(added, f) });
        }
    }
    let why = if s.has("Sqrt") { format!("Roots can't stand in a proof yet. {}", tried) } else { format!("I have no proof. {}", tried) };
    done(s.say(false), s, Outcome::CannotTell(why))
}
fn sides(c: &Claim, v: &Values) -> Option<(Rat, Rat)> {
    match c {
        Claim::Rel(_, a, b) => Some((value(a, v)?, value(b, v)?)),
        Claim::Or(l) | Claim::And(l) => l.iter().find(|c| c.holds(v) == Some(false)).and_then(|c| sides(c, v)).filter(|_| matches!(c, Claim::And(_))),
        _ => None,
    }
}
fn two_primes() -> String {
    const N: usize = 10_000;
    let mut prime = vec![true; N + 1];
    prime[..2].fill(false);
    for p in 2..100 { if prime[p] { (p * p..=N).step_by(p).for_each(|k| prime[k] = false); } }
    match (4..=N).step_by(2).find(|n| !(2..=n / 2).any(|p| prime[p] && prime[n - p])) {
        None => "Every even number up to 10,000 is a sum of two primes: I tried them all. That is no proof, and nobody has one so far.".into(),
        Some(n) => format!("{n} is no sum of two primes."),
    }
}

/// The conditions under which every division in the statement has a value, as far as they do not follow from what is supposed
fn with_conditions(mut s: Statement) -> Statement {
    let mut below: Vec<Expr> = vec![];
    for c in s.all_claims() { for e in c.formulas() { e.any(&mut |t| {
        if let (Some("Power"), [b, n]) = (t.head_name(), t.args()) { if n.as_i64().is_some_and(|n| n < 0) && b.as_rat().is_none() && !below.contains(b) {
            // A fraction inside another comes first
            let at = below.iter().position(|o| o.any(&mut |t| t == b)).unwrap_or(below.len());
            below.insert(at, b.clone());
        } }
        // What stands under the line of a sum is no letter of the statement
        t.head_name() == Some(DOTS)
    }); } }
    let mut added = vec![];
    for b in below {
        let mut g = Gens::default();
        let Some(p) = to_poly(&b, &mut g) else { continue };
        let fractions = g.all().iter().any(|x| x.as_sym().is_none());
        let parts: Vec<Expr> = if fractions { vec![b.clone()] } else { factor(&p).1.iter().map(|f| from_poly(&f.0, &g)).collect() };
        for f in parts {
            let mut one = Gens::default();
            let p = to_poly(&f, &mut one);
            // 2 x - 1 is not 0: x is not 1/2
            let c = match p.as_ref().and_then(|p| p.univariate(0)).filter(|c| c.len() == 2 && one.all().len() == 1 && one.all()[0].as_sym().is_some()) {
                Some(c) => Claim::Rel(Rel::Ne, one.all()[0].clone(), Expr::rat(&-c[0].clone() / &c[1])),
                None => Claim::Rel(Rel::Ne, f, Expr::from(0)),
            };
            let follows = { let mut t = s.clone(); t.given = added.iter().chain(&s.given).cloned().collect(); t.claim = c.clone(); refute::search(&t).found.is_none() && attempt(&t, false).is_some() };
            if !follows && !added.contains(&c) { added.push(c); }
        }
    }
    s.added = added.len();
    s.given.splice(0..0, added);
    s
}
/// Whether the claim follows, without a file
fn attempt(s: &Statement, any: bool) -> Option<()> {
    let l = s.lower(any)?;
    let mut w = Writer::new(Book::shared(), l.letters.clone())?;
    statement(&mut w, &l.whole(&s.letters), &mut vec![]).map(|_| ())
}
/// A proof of the closed statement e. Fractions of numbers are written as numbers while it is looked for
fn statement(w: &mut Writer, e: &Term, notes: &mut Vec<String>) -> Try { with_numbers(w, e, &mut |w, e| { let mut p = Prover::new(w); let f = p.solve(e); notes.append(&mut p.notes); f }) }
fn with_numbers(w: &mut Writer, e: &Term, f: &mut dyn FnMut(&mut Writer, &Term) -> Try) -> Try {
    let mut list = vec![];
    fn all(t: &Term, out: &mut Vec<Term>) { inverses(t, out); if let term::Node::Fun(_, b) = t.node() { all(b, out) } else if let term::Node::Apply(a, b) = t.node() { all(a, out); all(b, out) } }
    all(e, &mut list);
    let numbers: Vec<(Term, Rat)> = list.into_iter().filter_map(|t| { let r = Atoms::default().poly(&t)?.as_constant()?; (!r.is_zero()).then_some((t, r)) }).collect();
    let mut at = e.clone();
    for (t, r) in &numbers { at = at.swap(&inv(t), &number(r.recip())); }
    let mut h = f(w, &at)?;
    // Back to the way it was typed, one number after the other
    for k in 0..numbers.len() {
        let (t, r) = &numbers[k];
        let u = name("ua");
        let inside = numbers.iter().enumerate().fold(e.clone(), |e, (j, (t, r))| e.swap(&inv(t), &if j < k { inv(t) } else if j == k { u.clone() } else { number(r.recip()) }));
        let z = w.nonzero(t, &mut |_, _| None)?;
        let o = w.rule_ri(&term::times(t, &number(r.recip())), &number(1));
        let q = w.lemma("invIs", &[t, &number(r.recip())], &[&z, &o]);
        h = w.rule_rw("ua", &inside, &q, &h);
    }
    h.says.same(e).then_some(h)
}
/// The proof file for the statement, if one is found and the checker says about it what is meant
pub fn prove(s: &Statement, any: bool, fits: Option<&Values>) -> Option<File> {
    let l = s.lower(any)?;
    let e = l.whole(&s.letters);
    let mut w = Writer::new(Book::shared(), l.letters.clone())?;
    let mut notes = vec![];
    let c = statement(&mut w, &e, &mut notes)?;
    let (means, can) = questions(&e);
    let means = match means { Some(q) => Some(statement(&mut w, &q, &mut vec![])?), None => None };
    let can = can.and_then(|q| with_numbers(&mut w, &q, &mut |w, q| {
        let mut p = Prover::new(w);
        // In the order in which they are bound
        let sums = l.sums.iter().map(|s| closed_form(&e, &s.name));
        let at: Vec<Term> = sums.chain(s.letters.iter().map(|l| Some(number(fits?.get(&l.name)?.clone())))).collect::<Option<_>>()?;
        p.example(q, &at)
    }));
    accept(&w, &s.say(any), &[], &[], &c, means.as_ref(), can.as_ref(), None, notes)
}
/// S(n) = F in the statement: the function that has these values
fn closed_form(e: &Term, s: &str) -> Option<Term> {
    if let Some((_, b)) = e.binds("all") { return closed_form(&b, s) }
    if let Some([_, q]) = e.of("=>") { return closed_form(q, s) }
    let [l, r] = e.of("=")?;
    let [n] = l.of(s)?;
    (n.as_name().is_some() && !r.has(&name(s))).then(|| term::fun("uc", &r.swap(n, &name("uc"))))
}
/// Hands the file to the checker. Its sentence has to be the one that was to be proved
#[allow(clippy::too_many_arguments)]
fn accept(w: &Writer, about: &str, given: &[(Term, String)], free: &[Arc<str>], c: &Fact, means: Option<&Fact>, can: Option<&Fact>, example: Option<&Example>, notes: Vec<String>) -> Option<File> {
    let about: String = about.replace('≤', "<=").replace('≥', ">=").replace('≠', "!=").replace('√', "root ").chars().filter(char::is_ascii).collect();
    let text = w.file(&about, c, means, can, example);
    let mut shown = match quod_proof::check(&text, &quod_proof::Limits::default()) {
        Ok(s) => s,
        Err(e) => { debug_assert!(false, "refused: {e:?} {}", text.lines().nth(e.line - 1).unwrap_or("")); return None }
    };
    let said = shown.pop()?;
    let more = format!("show {}", c.id);
    let want = w.expected(&c.says, free, &more);
    let ifs: Vec<(String, Option<String>)> = given.iter().map(|(t, l)| (w.expected(t, free, &more), Some(l.clone()))).collect();
    if said.then != want || said.ifs != ifs { debug_assert!(false, "said  {} {:?}\nmeant {want} {ifs:?}", said.then, said.ifs); return None }
    let mut seen: Vec<String> = vec![];
    notes.into_iter().for_each(|n| if !seen.contains(&n) { seen.push(n) });
    let steps = said.steps;
    Some(File { text, said, notes: seen, steps })
}
