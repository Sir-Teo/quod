//! Reads a short story with numbers and answers its question, or says why it does not.
//!
//! A sentence becomes phrases (`grammar`), a clause becomes an event with its slots (`clause`, `events`), and events become
//! equations between named quantities (`world`). The answer is what the equations fix (`solve`), and it is given only if every
//! word had its part and all ways to read the story give the same (`judge`). Words and events are lists in `data/`.
//!
//! What the grammar leaves open may be a story of a kind that has rules of its own: `scene` reads the little grammars in
//! `data/scenes/`, each with its specimens. There, too, every word and every number needs its part, one scene has to read the
//! whole story, and two that differ give no answer.
//!
//! A new subject is one file in `topic/` with its state in `world.rs`, one line in the table of `clause/rules.rs`, its words in
//! a file of `data/words/`, and its stories in a file of `tests/stories/`, with refusals that lie close to what is answered.
#![forbid(unsafe_code)]
mod clause;
mod events;
mod full;
mod grammar;
mod judge;
mod lex;
mod limits;
mod mean;
mod order;
mod rank;
mod refer;
mod retell;
mod say;
mod scene;
mod solve;
mod stock;
mod time;
mod topic;
mod trade;
mod words;
mod world;

pub use judge::Found;
pub use limits::doubt;
use judge::Verdict;
use refer::{Reader, Why};
use world::World;

/// How one sentence was read
#[derive(Clone, Debug, PartialEq)]
pub struct Line { pub sentence: String, pub read: Vec<String> }
#[derive(Clone, Debug, PartialEq)]
pub struct Reading { pub lines: Vec<Line>, pub found: Option<Found> }
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// All readings give this
    Answer(Reading),
    /// Two readings with different results
    Two(Reading, Reading),
    /// The story does not say something that is needed
    Open(String, Reading),
    /// The story contradicts itself
    Clash(String, Reading),
    /// A sentence was not understood
    NotRead { sentence: String, why: String, before: Reading },
    /// No question, or no number
    NotStory,
}
const WORLDS: usize = 64;
/// Is this a form of a verb that is known?
pub fn verb(w: &str) -> bool {
    !words::book().verb(w).is_empty()
}
/// A story without a number that only puts people or things in order: who is the tallest?
pub fn ranked(text: &str) -> bool {
    rank::read(&lex::sentences(text)).is_some()
}
/// Something is told, there is a number, and the end is a question
pub fn is_story(text: &str) -> bool {
    let s = lex::sentences(text);
    s.last().is_some_and(|l| l.asks) && s.iter().any(|x| x.toks.iter().any(|t| !matches!(t.k, lex::Kind::Word | lex::Kind::Mark)))
}
fn reading(w: &World, texts: &[String], found: Option<Found>) -> Reading {
    let lines = texts.iter().enumerate().map(|(i, s)| Line { sentence: s.clone(), read: w.read.iter().filter(|r| r.0 == i).map(|r| r.1.clone()).collect() }).collect();
    Reading { lines, found }
}
/// All worlds after one more clause, and why the other ways ended
fn step(w: &World, c: &grammar::Clause, ends: &mut Vec<Why>, paths: &mut Vec<(Vec<(usize, usize)>, String)>) -> Vec<World> {
    let mut out = vec![];
    let mut tapes: Vec<Vec<usize>> = vec![vec![]];
    while let Some(tape) = tapes.pop() {
        let mut r = Reader::new(w.clone(), c, &tape);
        let x = r.run().and_then(|_| r.in_unit(w.asks.len()));
        // The choices that were not on the tape: all others come later
        for k in tape.len()..r.wide.len() {
            for other in 1..r.wide[k] {
                let mut t = tape.clone();
                t.resize(k, 0);
                t.push(other);
                tapes.push(t);
            }
        }
        // Two questions in one: "it" and "how many" of the second would mean what the first asked for
        if c.wh != grammar::Wh::No && r.w.asks.len() > 1 && c.objs.iter().chain(&c.subj).any(|n| clause::asks(n) && n.noun.is_empty() && n.amt == grammar::Amt::Ask && !n.many) && x.is_ok() { ends.push(Why::No("what the second question asks for was not said".into())); continue }
        if c.wh != grammar::Wh::No && x.is_ok() && !r.asked { ends.push(Why::No("what is asked was not understood".into())); continue }
        // Every number has to arrive in the world
        if x.is_ok() {
            let (old, new) = (w.numbers(), r.w.numbers());
            let count = |v: &[quod_num::Rat], f: &[quod_num::Rat]| v.iter().filter(|x| f.contains(x)).count();
            if clause::told_numbers(c).iter().any(|f| count(&new, f) <= count(&old, f)) { ends.push(Why::No("a number in it found no place".into())); continue }
        }
        // What leaves no trace on the page was not read
        if x.is_ok() && r.w.read.len() == w.read.len() { ends.push(Why::No("a part of this left no trace".into())); continue }
        // "if 20 stay at home": this has to matter for the answer
        if x.is_ok() && c.link == "if" && clause::numbered(c) { r.w.supposed = Some((w.eqs.len(), r.w.eqs.len())) }
        match x { Ok(()) => { if !out.contains(&r.w) { out.push(r.w) } } Err(e) => { if let Why::Open(s) = &e { paths.push((r.w.path.clone(), s.clone())) } if !ends.contains(&e) { ends.push(e) } } }
        if tapes.len() + out.len() > 4 * WORLDS { return vec![] }
    }
    out
}
pub fn read(text: &str) -> Outcome {
    match whole(text) {
        // The story may well be settled, only not for this reader: then it says so, and does not blame the story
        Outcome::Open(why, before) | Outcome::Clash(why, before) if before.lines.iter().all(|l| !l.read.is_empty()) && limits::beyond(&before.lines, &why).is_some() => {
            let (sentence, why) = limits::beyond(&before.lines, &why).unwrap();
            Outcome::NotRead { sentence, why, before }
        }
        Outcome::Answer(r) => match r.lines.split_last().and_then(|(q, told)| limits::untold(&told.iter().map(|l| l.sentence.as_str()).collect::<Vec<_>>(), &q.sentence)) {
            Some(why) => Outcome::Open(why, Reading { found: None, ..r }),
            None => Outcome::Answer(r),
        },
        o => o,
    }
}
/// The great grammar first; what it cannot read may be a story of a kind that has rules of its own
fn whole(text: &str) -> Outcome {
    let o = grammar_reads(text);
    let why = match &o { Outcome::NotRead { why, .. } | Outcome::Open(why, _) => why.as_str(), Outcome::Clash(..) | Outcome::Two(..) => "", _ => return o };
    // Two readings, and the right one is neither of them
    if let Outcome::Two(a, b) = &o { if let Some(r) = scene::read(text, why, false) {
        let value = |r: &Reading| r.found.as_ref().map(|f| f.values.clone());
        if value(&r) != value(a) && value(&r) != value(b) { return Outcome::Answer(r) }
    } return o }
    scene::read(text, why, matches!(o, Outcome::NotRead { .. } | Outcome::Clash(..))).map_or(o, Outcome::Answer)
}
/// How the rules of `data/scenes` read a story, for whoever works on them
pub fn scenes(text: &str) -> Vec<String> {
    scene::trace(text)
}
fn grammar_reads(text: &str) -> Outcome {
    if !is_story(text) { return rank::read(&lex::sentences(text)).unwrap_or(Outcome::NotStory) }
    let all = lex::sentences(text);
    let texts: Vec<String> = all.iter().map(|s| s.text.clone()).collect();
    let b = words::book();
    let aged = all.iter().flat_map(|s| &s.toks).any(|t| b.sense(&t.w, "adj").is_some_and(|s| s.has("aged")));
    let mut worlds = vec![World { aged, ..World::default() }];
    let long = |w: &World| Outcome::NotRead { sentence: text.into(), why: "this story has more readings than can be compared here".into(), before: reading(w, &texts, None) };
    if all.iter().map(|s| s.toks.len()).sum::<usize>() > 150 { return long(&worlds[0]) }
    let mut half: Vec<(Vec<(usize, usize)>, String)> = vec![];
    let mut before: Vec<Vec<lex::Token>> = vec![];
    for (i, s) in all.iter().enumerate() {
        let (toks, mut put) = full::full(s, b);
        let (toks, more, stop) = retell::retell(toks, s.asks, &before, b);
        if let Some(why) = stop { return Outcome::NotRead { sentence: s.text.clone(), why, before: reading(&worlds[0], &texts, None) } }
        put.extend(more);
        before.push(toks.clone());
        if let Some(why) = limits::never(&s.text) { return Outcome::NotRead { sentence: s.text.clone(), why, before: reading(&worlds[0], &texts, None) } }
        let g = grammar::Grammar::new(&toks);
        let Ok(ways) = g.sentence(s.asks) else { return long(&worlds[0]) };
        if ways.is_empty() {
            let b = words::book();
            let last = toks.get(g.far.get());
            let odd = last.filter(|t| t.k == lex::Kind::Word && !t.cap && !b.knows(&t.w)).map(|t| format!("what \"{}\" does here is not known", t.w));
            let far = last.map_or(String::new(), |t| format!(", at \"{}\"", t.raw));
            return Outcome::NotRead { sentence: s.text.clone(), why: odd.unwrap_or(format!("this sentence is built in a way that was not understood{far}")), before: reading(&worlds[0], &texts, None) };
        }
        let mut next: Vec<World> = vec![];
        let mut ends = vec![];
        let mut paths = vec![];
        for w in &worlds {
            for (k, way) in ways.iter().enumerate() {
                let mut now = vec![World { now: i, asking: s.asks, path: w.path.iter().copied().chain([(i, 1000 + k)]).collect(), read: w.read.iter().cloned().chain(put.iter().map(|n| (i, n.clone()))).collect(), ..w.clone() }];
                for c in way { now = now.iter().flat_map(|w| step(w, c, &mut ends, &mut paths)).collect() }
                for w in now { if !next.iter().any(|x| x.same(&w)) { next.push(w) } }
                if next.len() > WORLDS { return long(&worlds[0]) }
            }
        }
        let open = ends.iter().find_map(|e| if let Why::Open(s) = e { Some(s.clone()) } else { None });
        if next.is_empty() {
            return match open {
                Some(o) => Outcome::Open(o, reading(&worlds[0], &texts, None)),
                None => Outcome::NotRead { sentence: s.text.clone(), why: ends.into_iter().find_map(|e| if let Why::No(s) = e { Some(s) } else { None }).unwrap_or_default(), before: reading(&worlds[0], &texts, None) },
            };
        }
        half.extend(paths);
        worlds = next;
    }
    let mut good: Vec<(World, Found)> = vec![];
    let (mut open, mut clash): (Option<(String, &World)>, _) = (None, None);
    let mut opens = vec![];
    for w in &worlds {
        match judge::judge(w) {
            Verdict::Fixed(f) => good.push((w.clone(), f)),
            Verdict::Open(s) => { opens.push((s.clone(), w)); open = open.or(Some((s, w))) }
            Verdict::Clash(s) => clash = clash.or(Some((s, w))),
        }
    }
    if let Some((w, f)) = good.first() {
        if let Some((w2, f2)) = good.iter().find(|g| g.1.values != f.values || g.1.text != f.text) { return Outcome::Two(reading(w, &texts, Some(f.clone())), reading(w2, &texts, Some(f2.clone()))) }
        // A reading in which the numbers contradict each other can be the right one
        if let Some((s, w)) = clash { return Outcome::Clash(s, reading(w, &texts, None)) }
        // The same reading of every sentence, but other persons or things meant, and then the question stays open: so it is open
        let same = |p: &[(usize, usize)]| good.iter().any(|g| g.0.path.starts_with(p));
        if let Some((s, w)) = opens.iter().find(|o| same(&o.1.path)) { return Outcome::Open(format!("in one way to read it {s}"), reading(w, &texts, None)) }
        if let Some((_, s)) = half.iter().find(|h| same(&h.0)) { return Outcome::Open(format!("in one way to read it {s}"), reading(w, &texts, None)) }
        if let Some((a, b)) = w.twins() { return Outcome::Open(format!("whether \"{a}\" and \"{b}\" are the same thing is not known"), reading(w, &texts, None)) }
        return Outcome::Answer(reading(w, &texts, Some(f.clone())));
    }
    if let Some((s, w)) = open { return Outcome::Open(s, reading(w, &texts, None)) }
    match clash { Some((s, w)) => Outcome::Clash(s, reading(w, &texts, None)), None => long(&worlds[0]) }
}
/// The specimens of the lists, for the tests
pub fn frames() -> Vec<(String, String)> {
    let b = words::book();
    let mut v: Vec<(String, String)> = b.frames.iter().map(|(i, f)| (b.senses[*i].word.clone(), f.event.clone())).collect();
    v.sort();
    v
}
/// How the grammar reads each sentence, for whoever works on it
pub fn parses(text: &str) -> Vec<String> {
    let (b, mut before, mut out) = (words::book(), vec![], vec![]);
    for s in lex::sentences(text) {
        let (toks, _) = full::full(&s, b);
        let (toks, _, stop) = retell::retell(toks, s.asks, &before, b);
        before.push(toks.clone());
        out.push(format!("{} {}", s.text, stop.unwrap_or_default()));
        match grammar::Grammar::new(&toks).sentence(s.asks) { Ok(w) => out.extend(w.iter().flat_map(|w| w.iter().map(|c| format!("  {c:?}")).chain(["  ---".to_string()]))), Err(_) => out.push("  too many".into()) }
    }
    out
}
