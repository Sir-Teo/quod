//! Statements in, proofs out. A sentence is read ([`sentence`]) from what was typed, before anything is calculated; numbers
//! that contradict it are looked for ([`refute`]); then the ways to prove ([`ways`]) write a proof file, which quod-proof checks.
//! Nothing in this crate is trusted: an answer that says "proved" says what the checker said about the file.
#![forbid(unsafe_code)]
mod angles;
pub mod certify;
mod compose;
pub mod door;
pub mod functions;
mod geometry;
pub mod groups;
mod irrational;
mod known;
mod boxes;
mod complex;
pub mod laws;
pub mod lean;
pub mod logic;
pub mod limits;
pub mod points;
pub mod quant;
mod recursion;
pub mod refute;
pub mod rests;
pub mod sentence;
pub mod sets;
pub mod sheet;
pub mod statement;
pub mod term;
mod truths;
pub mod ways;
pub mod worked;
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
    /// The two sides are far apart for some numbers, worked out with rounded values
    Apart(String),
    /// It follows from laws, figures and what you said
    Follows(Vec<laws::Given>, File),
    /// Numbers for which all of it holds, and how what was said fails for them
    DoesNotFollow { given: Vec<laws::Given>, values: String, says: String },
    /// An example for which it is wrong, as a sentence, where the example is no number
    Fails(String),
    /// There is such a number: this one. With a file, if the format has words for all of it
    Shown(Values, Option<File>),
    /// The opposite, and its proof
    Refuted(String, File),
    /// There are only so many numbers that it can speak about, and all of them were tried: whether it holds, and what was seen
    Tried(bool, String),
    /// With what was tried
    CannotTell(String),
    /// What can be said about it instead
    Said(String),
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
    if let Some(j) = laws::judge(text).or_else(|| sets::judge(text)).or_else(|| functions::judge(text)).or_else(|| points::judge(text)).or_else(|| limits::judge(text)).or_else(|| recursion::judge(text)).or_else(|| geometry::judge(text)).or_else(|| groups::judge(text)).or_else(|| irrational::judge(text)).or_else(|| boxes::judge(text)).or_else(|| complex::judge(text)).or_else(|| known::judge(text)) { return Some(Read::Done(j)) }
    let done = |asked, outcome| Some(Read::Done(Judged { reading: String::new(), statement: None, asked, outcome }));
    let said = |outcome| Some(Read::Done(Judged { reading: text.trim().into(), statement: None, asked: true, outcome }));
    match sentence::read(text)? {
        Reading::Claim(s, asked) => Some(Read::Open(s, asked)),
        Reading::Unread(w, asked) => done(asked, Outcome::Unread(w)),
        Reading::Two(a, b) => done(false, Outcome::AskedBack(a, b)),
        Reading::Primes(yes) => {
            let (f, says) = (euclid()?, "for every natural number n there is a prime above n".to_string());
            let (reading, outcome) = if yes { (format!("there are infinitely many primes: {says}"), Outcome::Proved(f)) } else { ("there are only finitely many primes".into(), Outcome::Refuted(says, f)) };
            Some(Read::Done(Judged { reading, statement: None, asked: true, outcome }))
        }
        Reading::By(b) => {
            let Reading::Claim(s, _) = sentence::read(b.proved)? else { return None };
            let mut f = prove(&s, true, refute::search(&s).fits.as_ref())?;
            f.notes = b.notes.iter().map(|n| n.to_string()).collect();
            let (reading, outcome) = if b.yes { (format!("{}: {}", b.reading, b.says), Outcome::Proved(f)) } else { (b.reading.into(), Outcome::Refuted(b.says.into(), f)) };
            Some(Read::Done(Judged { reading, statement: None, asked: true, outcome }))
        }
        Reading::Nested(n) => Some(Read::Done(quant::judge(&n))),
        Reading::Open(why) => said(Outcome::Said(why.into())),
        Reading::Fails(how) => said(Outcome::Fails(how.into())),
    }
}
/// There is always another prime. The whole proof stands among the lemmas
fn euclid() -> Option<File> {
    let mut w = Writer::new(Book::shared(), vec![])?;
    let c = w.lemma("euclid", &[], &[]);
    let can = questions(&c.says).1.and_then(|q| Prover::new(&mut w).example(&q, &[number(1)]));
    let notes = ["Take any natural number n. There is a number m above 0 that all numbers from 1 to n divide, for example 1 · 2 · 3 · ... · n.", "Now look at m + 1. A prime divides it, because every number above 1 has a prime that divides it.", "Suppose this prime were at most n. Then it would divide m as well, and so also (m + 1) - m = 1. No prime divides 1.", "So this prime is above n. There is a larger prime after every number, and the primes never end."];
    accept(&w, "there are infinitely many primes", &[], &[], &c, None, can.as_ref(), None, notes.map(String::from).to_vec())
}
pub fn judge(text: &str) -> Option<Judged> {
    Some(match read(text)? { Read::Done(j) => j, Read::Open(s, asked) => settle(s, asked) })
}
/// Can its conditions never hold? Then it is true and says nothing
pub fn hollow(s: &Statement) -> bool { !s.given.is_empty() && attempt(&Statement { claim: Claim::Rel(Rel::Eq, 0.into(), 1.into()), ..s.clone() }, false).is_some() }
/// Does it speak of sine, cosine or tangent?
pub fn angled(s: &Statement) -> bool { ANGLES.iter().any(|a| s.has(a)) }
/// Does a side have no value whatever the letters are, as in 0^0 = 1 and 5 = 1/0?
pub fn valueless(s: &Statement) -> bool {
    let none = Values::new();
    s.all_claims().any(|c| c.formulas().iter().any(|e| e.any(&mut |t| match (t.head_name(), t.args()) {
        (Some("Power"), [b, n]) => value(b, &none).is_some_and(|b| b.is_zero()) && value(n, &none).is_some_and(|n| !(n > Rat::from(0))),
        (Some(LOG), [b]) => value(b, &none).is_some_and(|b| b <= Rat::from(0)),
        _ => false,
    })))
}
/// Numbers that contradict it, or a proof, or neither
pub fn settle(s: Statement, asked: bool) -> Judged {
    let done = |reading: String, s: Statement, outcome| Judged { reading, statement: Some(s), asked, outcome };
    if valueless(&s) { return done(s.say(false), s, Outcome::CannotTell("This is neither true nor false: one side has no value, because nothing can be divided by 0 and 0^0 is not fixed.".into())) }
    if angled(&s) { return angles::settle(s, asked) }
    if s.there { let o = there(&s); return done(s.say(false), s, o) }
    let search = refute::search(&s);
    if let Some(v) = search.found {
        let sides = sides(&s.claim, &v);
        return done(s.say(false), s, Outcome::False(v, sides));
    }
    // `for n below 20`: a proof is better, but all of them is enough
    let few = || { let Outcome::Tried(_, why) = none_of(&s, false)? else { return None }; Some(done(s.say(false), s.clone(), Outcome::Tried(true, match few(&s, &s.given) { Some((n, _)) if n > 1 => format!("All {n} numbers that fit the condition were tried, and it holds for each"), _ => why }))) };
    let tried = if s.letters.is_empty() { "It speaks of these numbers only, and I could not work it out.".into() } else { format!("I found no numbers that contradict it, among {} sets that fit the conditions.", search.tried) };
    if s.all_claims().any(|c| matches!(c, Claim::TwoPrimes(_))) { return done(s.say(false), s, Outcome::CannotTell(two_primes())) }
    let few = few();
    let s = with_conditions(s);
    let added: Vec<Claim> = s.given[..s.added].to_vec();
    let roots = s.has("Sqrt") || s.has("Abs") || s.has_powers();
    let growth = s.has(EXP) || s.has(LOG);
    if growth { if let Some((says, f)) = against(&s) { return done(s.say(false), s, Outcome::Refuted(says, f)) } }
    let order = |c: &Claim| { let mut any = roots || growth; c.each(&mut |c| any |= matches!(c, Claim::Rel(r, ..) if !matches!(r, Rel::Eq | Rel::Ne))); any };
    let real = s.letters.iter().any(|l| l.sort == Sort::Real);
    // Without an order it is tried for all numbers first, then for the real ones
    for any in if real && !s.all_claims().any(order) { &[true, false][..] } else { &[false][..] } {
        if let Some(f) = prove(&s, *any, search.fits.as_ref()) {
            // x = 0 and 1/x cannot come together, so there is nothing to say about it
            if !added.is_empty() && !search.fits.as_ref().is_some_and(|v| s.given.iter().all(|g| g.holds(v) == Some(true))) && hollow(&s) { return done(s.say(*any), s, Outcome::CannotTell("Where the conditions hold, one side has no value, because something is divided by 0.".into())) }
            return done(s.say(*any), s, if added.is_empty() { Outcome::Proved(f) } else { Outcome::TrueIf(added, f) });
        }
    }
    if let Some(j) = few { return j }
    // ln 3/ln 2 < 3/2 speaks of two numbers: if the opposite has a proof it is wrong
    if (roots || growth) && s.letters.is_empty() && s.given.is_empty() && s.claim.roughly(&Values::new()) == Some(false) {
        let no = Statement { claim: s.claim.negated(), ..s.clone() };
        if let Some(f) = prove(&no, false, Some(&Values::new())) { return done(s.say(false), s, Outcome::Refuted(no.say(false), f)) }
    }
    let exponent = s.letters.iter().any(|l| l.sort != Sort::Natural && s.all_claims().any(|c| c.formulas().iter().any(|e| e.any(&mut |t| matches!((t.head_name(), t.args()), (Some("Power"), [_, n]) if sentence::symbols(n).contains(&l.name))))));
    // 97 is prime: a test decides it, and there is no file
    if s.letters.is_empty() && s.given.is_empty() && s.claim.holds(&Values::new()) == Some(true) { return done(s.say(false), s, Outcome::Shown(Values::new(), None)) }
    let why = if roots && search.fits.is_none() { "In a proof a root stands for a number of which a power is known, and I found no numbers that fit all roots here.".into() }
        else if exponent { format!("A power stands in a proof only if its exponent is a natural number. {tried}") } else { format!("I have no proof. {}", tried) };
    done(s.say(false), s, Outcome::CannotTell(why))
}
/// How many numbers fit the conditions, and which stand in the whole range that they give, if one whole letter has two ends that
/// are numbers and every condition can be decided for all in between
fn few(s: &Statement, given: &[Claim]) -> Option<(usize, Vec<Rat>)> {
    let [l] = &s.letters[..] else { return None };
    let x = Expr::sym(&l.name);
    let (mut low, mut high) = ((l.sort == Sort::Natural).then_some(Rat::zero()), None::<Rat>);
    for g in given {
        let Claim::Rel(r, a, b) = g else { continue };
        let (r, c) = if *a == x { (*r, b.as_rat()?) } else if *b == x { (match r { Rel::Lt => Rel::Gt, Rel::Le => Rel::Ge, Rel::Gt => Rel::Lt, Rel::Ge => Rel::Le, r => *r }, a.as_rat()?) } else { continue };
        if matches!(r, Rel::Gt | Rel::Ge) && low.as_ref().is_none_or(|l| c > *l) { low = Some(c.clone()); }
        if matches!(r, Rel::Lt | Rel::Le) && high.as_ref().is_none_or(|h| c < *h) { high = Some(c.clone()); }
    }
    let (low, high) = (low?.floor().to_i64()?, high?.floor().to_i64()?);
    if l.sort == Sort::Real || high.checked_sub(low)? > 2000 || high > 1_000_000_000 { return None }
    let (mut n, mut all) = (0, vec![]);
    for k in low..=high {
        let at = Values::from([(l.name.clone(), Rat::from(k))]);
        let v = given.iter().map(|g| g.holds(&at)).collect::<Option<Vec<_>>>()?;
        n += usize::from(!v.contains(&false));
        all.push(k.into());
    }
    Some((n, all))
}
/// That none of the few numbers that come into question fits: 25 = 5 * 5, 26 = 2 * 13, 27 = 3 * 9. Without `there` the numbers
/// looked for are those that contradict the statement
fn none_of(s: &Statement, there: bool) -> Option<Outcome> {
    let mut parts: Vec<Claim> = s.given.clone();
    match &s.claim { c if !there => parts.push(c.negated()), Claim::And(v) => parts.extend(v.iter().cloned()), c => parts.push(c.clone()) }
    let (0, all) = few(s, &parts)? else { return None };
    let (prime, rest): (Vec<Claim>, Vec<Claim>) = parts.into_iter().partition(|c| matches!(c, Claim::Prime(_)));
    let x = &s.letters[0].name;
    let at = |k: &Rat| Values::from([(x.clone(), k.clone())]);
    let left: Vec<Rat> = all.into_iter().filter(|k| rest.iter().all(|c| c.holds(&at(k)) == Some(true))).collect();
    Some(Outcome::Tried(false, match (&prime[..], &left[..]) {
        (_, []) => "There is no whole number at all that fits the other conditions".into(),
        ([Claim::Prime(e)], v) if v.len() <= 12 => {
            let why: Vec<String> = v.iter().filter_map(|k| { let n = value(e, &at(k))?.to_i64()?; Some(match (2..).take_while(|d| d * d <= n).find(|d| n % d == 0) { Some(d) => format!("{n} = {d} * {}", n / d), None => format!("{n} is no prime by what the word means") }) }).collect();
            why.join(", ")
        }
        (_, v) => format!("None of the {} whole numbers in question fits: all of them were tried", v.len()),
    }))
}
/// `there is a number with ...`: one that fits, or a proof that none does
fn there(s: &Statement) -> Outcome {
    let none = s.none();
    let search = refute::search(&none);
    if let Some(v) = search.found { let f = shown(s, &v); return Outcome::Shown(v, f) }
    // For primes the divisors say more than a proof
    let mut prime = false;
    s.all_claims().for_each(|c| c.each(&mut |c| prime |= matches!(c, Claim::Prime(_))));
    if let Some(o) = none_of(s, true).filter(|_| prime) { return o }
    let none = with_conditions(none);
    match prove(&none, false, search.fits.as_ref()) {
        Some(f) => Outcome::Refuted(none.say(false), f),
        None => if let Some(o) = none_of(s, true) { o } else { Outcome::CannotTell(format!("Among {} sets of whole numbers and fractions there was none that fits, and I have no proof that there is none.", search.tried)) },
    }
}
/// The file for a number that is there
pub(crate) fn shown(s: &Statement, v: &Values) -> Option<File> {
    let l = s.lower(false)?;
    let e = l.whole(s);
    let mut w = Writer::new(Book::shared(), l.letters.clone())?;
    let at: Vec<Term> = s.letters.iter().map(|l| v.get(&l.name).cloned()).chain(l.roots.iter().map(|r| value(&r.of, v))).map(|r| r.map(number)).collect::<Option<_>>()?;
    let c = with_numbers(&mut w, &e, &mut |w, e| Prover::new(w).example(e, &at))?;
    let means = match questions(&e).0 { Some(q) => Some(statement(&mut w, &q, &mut vec![])?), None => None };
    accept(&w, &s.say(false), &[], &[], &c, means.as_ref(), None, None, vec![])
}
/// The part of `A and B` that fails for these numbers, if there are parts
pub fn broken<'a>(c: &'a Claim, v: &Values) -> Option<&'a Claim> {
    let Claim::And(l) = c else { return None };
    l.iter().find(|c| c.holds(v) == Some(false)).map(|c| broken(c, v).unwrap_or(c))
}
fn sides(c: &Claim, v: &Values) -> Option<(Rat, Rat)> {
    let Claim::Rel(_, a, b) = broken(c, v).unwrap_or(c) else { return None };
    Some((value(a, v)?, value(b, v)?))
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
    // What must not be 0, what must not be below 0, and what must be above 0
    let mut below: Vec<(Expr, Rel)> = vec![];
    for c in s.all_claims() { for e in c.formulas() { e.any(&mut |t| {
        // 0^0 has no value either
        let new = match (t.head_name(), t.args()) { (Some("Power"), [b, n]) if n.as_i64().is_some_and(|n| n <= 0) => Some((b, Rel::Ne)), (Some("Sqrt" | FACTORIAL), [b]) => Some((b, Rel::Ge)), (Some("Power"), [b, n]) if n.as_rat().is_some_and(|r| !r.is_int()) => Some((b, if n.as_rat().is_some_and(|r| r.is_neg()) { Rel::Gt } else { Rel::Ge })), (Some(LOG), [b]) => Some((b, Rel::Gt)), _ => None };
        if let Some((b, r)) = new.filter(|n| n.0.as_rat().is_none() && !below.iter().any(|o| o.0 == *n.0 && o.1 == n.1)) {
            // A fraction inside another comes first
            let at = below.iter().position(|o| o.0.any(&mut |t| t == b)).unwrap_or(below.len());
            below.insert(at, (b.clone(), r));
        }
        // What stands under the line of a sum is no letter of the statement
        t.head_name() == Some(DOTS)
    }); } }
    // r^n where n can be 0: then r must not be 0, unless something says so already
    let mut may_be_zero: Vec<(Expr, Expr)> = vec![];
    let open = |e: &Expr, out: &mut Vec<(Expr, Expr)>| { e.any(&mut |t| {
        if let Some([b, n]) = t.args_of("Power") { if b.as_rat().is_none() && n.as_rat().is_none_or(|r| r.is_zero()) && !out.iter().any(|o| o.0 == *b && o.1 == *n) { out.push((b.clone(), n.clone())); } }
        t.head_name() == Some(DOTS)
    }); };
    for c in s.all_claims() { for e in c.formulas() {
        open(e, &mut may_be_zero);
        // The first term of a sum with dots
        e.any(&mut |t| { if let Some([term, r, _]) = t.args_of(DOTS) { if let [k, from, _] = r.args() {
            let number = |t: Expr| match t.args_of("Power").and_then(|a| Some((a[0].clone(), value(&a[1], &Values::new())?))) { Some((b, n)) => Expr::call("Power", vec![b, Expr::rat(n)]), None => t };
            if term.any(&mut |t| t == k) { open(&term.subst_raw(k, from).rebuild(&|_| false, &mut |t| number(t)), &mut may_be_zero); }
        } } false });
    } }
    for (b, n) in may_be_zero {
        let not = Statement { claim: Claim::Rel(Rel::Ne, n, 0.into()), ..s.clone() };
        if !below.iter().any(|o| o.0 == b && o.1 == Rel::Ne) && (refute::search(&not).found.is_some() || attempt(&not, false).is_none()) { below.push((b, Rel::Ne)); }
    }
    let mut added = vec![];
    for (b, r) in below {
        let mut g = Gens::default();
        let Some(p) = to_poly(&b, &mut g) else { continue };
        let fractions = g.all().iter().any(|x| x.as_sym().is_none());
        let parts: Vec<Expr> = if fractions || r != Rel::Ne { vec![b.clone()] } else { factor(&p).1.iter().map(|f| from_poly(&f.0, &g)).collect() };
        for f in parts {
            let mut one = Gens::default();
            let p = to_poly(&f, &mut one);
            // 2 x - 1 is not 0: x is not 1/2
            let c = match p.as_ref().and_then(|p| p.univariate(0)).filter(|c| c.len() == 2 && one.all().len() == 1 && one.all()[0].as_sym().is_some()) {
                Some(c) => Claim::Rel(match r { Rel::Ge if c[1].is_neg() => Rel::Le, Rel::Gt if c[1].is_neg() => Rel::Lt, r => r }, one.all()[0].clone(), Expr::rat(&-c[0].clone() / &c[1])),
                None => Claim::Rel(r, f, Expr::from(0)),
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
pub(crate) fn attempt(s: &Statement, any: bool) -> Option<()> { by_ideas(s, any).map(|_| ()) }
/// Whether the claim follows, and whether the proof has an idea that is no calculation: cases by remainders, induction, primes
pub(crate) fn by_ideas(s: &Statement, any: bool) -> Option<bool> {
    let l = s.lower(any)?;
    let mut w = Writer::new(Book::shared(), l.letters.clone())?;
    let c = statement(&mut w, &l.whole(s), &mut vec![])?;
    Some(w.needs(&c, &["wholeRest", "induct", "inductFrom", "noRoot", "primeRest"]))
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
    let e = l.whole(s);
    let mut w = Writer::new(Book::shared(), l.letters.clone())?;
    let mut notes = vec![];
    let c = statement(&mut w, &e, &mut notes)?;
    let notes = renamed(notes, s, &l, &|n| w.needs(&c, &[n]));
    finished(w, s, any, &l, &e, &c, notes, fits)
}
/// The file for the step c, which says e: with the answers to what the checker asks, and an example if one is known
#[allow(clippy::too_many_arguments)]
pub(crate) fn finished(mut w: Writer, s: &Statement, any: bool, l: &Lowered, e: &Term, c: &Fact, notes: Vec<String>, fits: Option<&Values>) -> Option<File> {
    let (means, can) = questions(e);
    let means = match means { Some(q) => Some(statement(&mut w, &q, &mut vec![])?), None => None };
    let can = can.and_then(|q| with_numbers(&mut w, &q, &mut |w, q| {
        let mut p = Prover::new(w);
        // In the order in which they are bound
        let early = l.early(s);
        let put = |n: &Arc<str>| Some(number(fits?.get(n)?.clone()));
        let sums = l.sums.iter().map(|s| early.iter().try_fold(closed_form(e, &s.name)?, |t, n| Some(t.swap(&name(n), &put(n)?))));
        let curves = l.curves.iter().zip(["expo", "loga"]).map(|(_, n)| Some(name(n)));
        let at: Vec<Term> = curves.chain(early.iter().map(put)).chain(sums).chain(s.letters.iter().filter(|l| !early.contains(&l.name)).map(|l| put(&l.name))).chain(l.roots.iter().map(|r| Some(value(&r.of, fits?).map_or_else(|| name(&r.name), number)))).collect::<Option<_>>()?;
        p.example(q, &at)
    }));
    // Without an example nobody knows that there is such a root
    if can.is_none() && !l.roots.is_empty() { return None }
    accept(&w, &s.say(any), &[], &[], c, means.as_ref(), can.as_ref(), None, notes)
}
fn solved(w: &mut Writer, q: &Term) -> Try { with_numbers(w, q, &mut |w, q| Prover::new(w).solve(q)) }
fn tokens(t: &str) -> impl Iterator<Item = &str> { t.split(|c: char| !c.is_ascii_alphanumeric()).filter(|t| !t.is_empty()) }
/// The notes as people read them: a root is written as one, quotients get letters that people use, and nothing stands in brackets
/// that needs none
fn renamed(notes: Vec<String>, s: &Statement, l: &Lowered, used: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut free = ["k", "l", "p", "q", "t", "u"].iter().filter(|n| !l.letters.iter().any(|x| *x.0 == ***n));
    let mut map: Vec<(String, String)> = l.roots.iter().map(|r| (r.name.to_string(), statement::say(&r.of))).collect();
    if s.letters.len() < 6 { map.extend(["qa", "qb", "qc", "qd"].iter().filter_map(|q| Some((q.to_string(), free.next()?.to_string())))); }
    let mut out = vec![];
    if !l.curves.is_empty() { out.extend(growth_notes(s, used)); }
    if s.has("Sqrt") { out.push("√t is the number that is not below 0 and has the square t. Only this is used about roots.".into()); }
    if s.has("Abs") {
        out.push("|t| is t or -t, whichever is not below 0. So there are two cases for every |t|, and in each of them the bars are gone.".into());
        if notes.len() > 4 { out.push("In every case what is left is plain calculation. The file has all of the cases.".into()); return out }
    }
    let divided = s.all_claims().any(|c| c.formulas().iter().any(|e| e.any(&mut |t| matches!((t.head_name(), t.args()), (Some("Power"), [b, n]) if !b.is_atom() | b.as_sym().is_some() && n.as_i64().is_some_and(|n| n < 0)))));
    out.extend(notes.into_iter().map(|n| {
        let mut out = with_names(&n, &map);
        if divided { out = out.replace("Take the smaller side from the larger one.", "Take the smaller side from the larger one, and multiply by the denominators where there are any."); }
        light(&curved(&factorials(&out, l), l))
    }));
    let power = |e: &Expr| matches!((e.head_name(), e.args()), (Some("Power"), [_, n]) if n.as_rat().is_none());
    if let (true, Claim::Rel(_, a, b)) = (out.is_empty(), &s.claim) { if power(a) && b.is_int(0) || power(b) && a.is_int(0) { out.push("A power is a product of numbers above 0, and such a product is above 0.".into()); } }
    out
}
/// Other names for whole words of t
fn with_names(t: &str, map: &[(String, String)]) -> String {
    let (mut out, mut word) = (String::new(), String::new());
    for c in t.chars().chain(['\0']) {
        if c.is_ascii_alphanumeric() { word.push(c); continue }
        out += map.iter().find(|m| m.0 == word).map_or(&word, |m| &m.1);
        word.clear();
        if c != '\0' { out.push(c); }
    }
    out
}
/// What the file supposes of e^x and ln x, and which of the lemmas about them it uses
fn growth_notes(s: &Statement, used: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut out = vec!["Of e^x only two things are used: e^(x + y) = e^x·e^y, and e^x ≥ 1 + x. There is exactly one such function, and the lemmas prove that too.".to_string()];
    if s.has(LOG) { out.push("ln(x) is the number with e^(ln(x)) = x. There is one for every x above 0, and only for these.".into()); }
    let list = [("expZero", "e^0 = 1, because e^0·e^0 = e^0 and e^0 is at least 1."), ("expNeg", "e^x·e^(-x) = e^0 = 1."), ("expPos", "e^x is above 0: it is the square of e^(x/2), and it is not 0."), ("expTimes", "e^(n·x) is e^x taken n times as a factor."),
        ("expUp", "e^x gets larger when x gets larger."), ("expSame", "Two numbers with the same e^x are the same."), ("expDown", "Of two numbers the one with the larger e^x is the larger one."),
        ("logMul", "ln(a·b) = ln(a) + ln(b) for a and b above 0, because e to either side is a·b."), ("logInv", "ln(1/a) = -ln(a) for a above 0."), ("logPow", "ln(a^n) = n·ln(a) for a above 0."), ("logOne", "ln(1) = 0, because e^0 = 1."), ("logExp", "ln(e^x) = x."),
        ("logUp", "ln(x) gets larger when x gets larger."), ("logSame", "Two numbers with the same ln are the same."), ("logDown", "Of two numbers the one with the larger ln is the larger one.")];
    out.extend(list.iter().filter(|(l, _)| used(l)).map(|l| l.1.to_string()));
    out
}
/// E(t) is e^t and L(t) is ln(t)
fn curved(t: &str, l: &Lowered) -> String {
    let mut t = t.to_string();
    for ((n, _), log) in l.curves.iter().zip([false, true]) {
        let open = format!("{n}(");
        let mut from = 0;
        while let Some(k) = t[from..].find(&open).map(|k| k + from) {
            if t[..k].ends_with(|c: char| c.is_alphanumeric()) { from = k + 1; continue }
            let (mut depth, start) = (1, k + open.len());
            let Some(end) = t[start..].char_indices().find(|c| { depth += match c.1 { '(' => 1, ')' => -1, _ => 0 }; depth == 0 }).map(|c| start + c.0) else { break };
            let inside = t[start..end].to_string();
            let one = !inside.is_empty() && inside.chars().all(char::is_alphanumeric);
            let new = if log { format!("ln({inside})") } else if one { format!("e^{inside}") } else { format!("e^({inside})") };
            t.replace_range(k..=end, &new);
            from = k + if log { 3 } else { 2 };
        }
    }
    t
}
/// Numbers for which a statement about e^x or ln x is wrong. They are looked for by rounded values; what counts is the proof
fn against(s: &Statement) -> Option<(String, File)> {
    let list: Vec<Rat> = [(1, 1), (0, 1), (2, 1), (-1, 1), (3, 1), (1, 2), (4, 1), (-2, 1), (6, 1), (-1, 2)].iter().map(|(a, b)| Rat::frac(*a, *b)).collect();
    if s.letters.is_empty() || s.letters.len() > 3 { return None }
    let (n, mut found) = (s.letters.len(), 0);
    for k in 0..list.len().pow(n as u32) {
        let v: Vec<Rat> = (0..n).map(|j| list[k / list.len().pow(j as u32) % list.len()].clone()).collect();
        if s.letters.iter().zip(&v).any(|(l, v)| l.sort != Sort::Real && !v.is_int() || l.sort == Sort::Natural && v.is_neg()) { continue }
        let at: Values = s.letters.iter().map(|l| l.name.clone()).zip(v).collect();
        if !s.given.iter().all(|g| g.roughly(&at) == Some(true)) || s.claim.roughly(&at) != Some(false) { continue }
        found += 1;
        if found > 4 { return None }
        let put = |c: &Claim| c.map(&mut |e| e.rebuild(&|_| false, &mut |t| t.as_sym().and_then(|s| at.get(s.name())).map_or(t.clone(), |v| Expr::rat(v.clone()))));
        let mut all: Vec<Claim> = s.given.iter().map(&put).filter(|c| c.holds(&Values::new()) != Some(true)).collect();
        let no = put(&s.claim).negated();
        let says = format!("for {}: {}", crate::statement::list(&at.iter().map(|(x, v)| format!("{x} = {v}")).collect::<Vec<_>>()), no.say());
        all.push(no);
        let one = Statement { there: false, letters: vec![], given: vec![], added: 0, claim: if all.len() == 1 { all.remove(0) } else { Claim::And(all) } };
        if valueless(&one) { continue }
        if let Some(f) = prove(&one, false, None) { return Some((says, f)) }
    }
    None
}
/// F(n) is n! where F stands for the factorial
fn factorials(t: &str, l: &Lowered) -> String {
    let Some(f) = l.sums.iter().find(|s| s.next.of::<2>("*").is_some_and(|[_, b]| matches!(b.node(), term::Node::Apply(g, _) if g.is(&s.name)))) else { return t.into() };
    let (open, mut t) = (format!("{}(", f.name), quant::with_mark(t, &format!("{}[", f.name)));
    while let Some(k) = t.find(&open) {
        let (mut depth, from) = (1, k + open.len());
        let Some(end) = t[from..].char_indices().find(|c| { depth += match c.1 { '(' => 1, ')' => -1, _ => 0 }; depth == 0 }).map(|c| from + c.0) else { return t };
        let inside = &t[from..end];
        let one = inside.chars().all(char::is_alphanumeric);
        t = format!("{}{}{}", &t[..k], if one { format!("{inside}!") } else { format!("({inside})!") }, &t[end + 1..]);
    }
    t
}
/// `(x - 0) (x - (-2))` is x (x + 2)
fn light(t: &str) -> String {
    let t = t.replace(" - 0)", ")").replace('*', "·");
    let mut out = String::new();
    let mut rest = t.as_str();
    while let Some(k) = rest.find('(') {
        let (before, r) = (&rest[..k], &rest[k + 1..]);
        out += before;
        let inside = r.find(')').map(|e| (&r[..e], &r[e + 1..]));
        rest = match inside {
            Some((w, after)) if w.starts_with(|c: char| c.is_ascii_alphabetic()) && w.chars().all(|c| c.is_ascii_alphanumeric()) && !out.ends_with(|c: char| c.is_alphanumeric()) => { out += w; after }
            Some((w, after)) if w.strip_prefix('-').is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()) && n.chars().all(|c| c.is_ascii_digit() || c == '/')) && out.ends_with(" - ") => { out.truncate(out.len() - 2); out += "+ "; out += &w[1..]; after }
            _ => { out.push('('); r }
        };
    }
    out + rest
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
    // The names of what is bound come from all letters of the file, also from those that only the answers need
    let more = [Some(c), means, can].into_iter().flatten().chain(example.iter().flat_map(|e| &e.0)).fold("show".to_string(), |t, f| format!("{t} {}", f.id)) + &example.iter().flat_map(|e| &e.1).map(|(x, v)| format!(" {x} {v}")).collect::<String>();
    let want = w.expected(&c.says, free, &more);
    let ifs: Vec<(String, Option<String>)> = given.iter().map(|(t, l)| (w.expected(t, free, &more), Some(l.clone()))).collect();
    if said.then != want || said.ifs != ifs { debug_assert!(false, "said  {} {:?}\nmeant {want} {ifs:?}", said.then, said.ifs); return None }
    // The letters of the lemmas mean nothing to a reader, and every line is said once
    let mut seen: Vec<String> = vec![];
    notes.into_iter().filter(|n| !tokens(n).any(|t| t.len() == 2 && Book::shared().knows(t) || t.contains('['))).for_each(|n| if !seen.contains(&n) { seen.push(n) });
    let steps = said.steps;
    Some(File { text, said, notes: seen, steps })
}
