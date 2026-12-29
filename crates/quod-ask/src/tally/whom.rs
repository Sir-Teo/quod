//! Who gives to whom, what is there towards a goal, and what a change itself comes to.
//!
//! "Her aunt gives her 15 dollars" and "she gives her aunt 15 dollars" have the same verb and the same number. A sum that knows only
//! the verb takes them both away. Here the one who does it and the one who gets it are found first, and the number goes the way
//! that they say. Where the story is about one person and somebody else does something with money of his own, there is no answer.
use super::lex::{is, one};
use super::parse::{small, verb, Ask, Fact, Kind, Story};
use super::settle::doer;
use super::solve::{self, num, zero, Out, Show};
use quod_num::Rat;

/// Whoever does this has less of it, and somebody else has more
const GIVES: &str = "give lend pay send hand return donate offer bring";
/// Whoever does this has more of it, and somebody else has less
const TAKES: &str = "take borrow steal";
/// Whoever does this has more or less of it, and nobody else has
const OWN: &str = "get receive earn find win save collect spend lose buy";
const DOES: &str = "he she they i we you";
const GETS: &str = "him her them me us you";
const HELPS: &str = "has have had is was are were be been will would also then already now just later even gets got again kindly finally";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Who { Asked, Other, Unsaid }
/// The one of whom the question speaks
struct Hero {
    names: Vec<String>,
    /// "My brother has 40": named by whose he is
    kin: Option<String>,
    does: Option<String>,
    /// A class or a club: what its people do with the money, it does
    group: bool,
}

/// What somebody has, as it is said
fn now(f: &Fact) -> bool { f.is_amount() && !f.asks && f.rel == 0 && f.verb == "be" && f.mentions("has have had") }
fn words(t: &str) -> Vec<&str> { t.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-').filter(|w| !w.is_empty()).collect() }
fn hero(facts: &[Fact], ask: &Ask) -> Option<Hero> {
    let first = facts.first()?;
    let said = words(&ask.said);
    let does = said.iter().map(|w| w.to_lowercase()).find(|w| is(w, DOES));
    let named: Vec<String> = said.iter().skip(1).filter(|w| w.starts_with(char::is_uppercase)).map(|w| w.to_lowercase()).filter(|w| !is(w, DOES) && facts.iter().any(|f| words(&f.said).iter().any(|x| x.to_lowercase() == *w))).collect();
    // What several have together is not one's own
    if named.len() > 1 || ask.mentions("together both altogether all") { return None }
    // "A book costs 12. Sara buys 4": it begins with a thing, and she comes later
    let mut start = facts[..if first.mentions("have has had") { 1 } else { facts.len() }].iter().filter(|f| !f.asks && (!is(f.verb, GIVES) || f.verb == "pay" || ask.mentions("change back"))).map(doer).find(|d| !d.is_empty()).unwrap_or_default();
    // "Max gave 4 cards to his sister. Now he has 11": he who gave them
    if start.is_empty() && facts[1..].iter().any(now) && !words(&first.said).iter().any(|w| is(&w.to_lowercase(), GETS)) { start = doer(first) }
    let person = !start.is_empty() || does.as_deref().is_some_and(|d| is(d, "he she")) || words(&first.said).iter().any(|w| is(&w.to_lowercase(), DOES)) || !named.is_empty();
    let they = does.as_deref().is_some_and(|d| is(d, "they we you"));
    if !person {
        // "A club has 200": it has money as somebody does
        let said = words(&first.said);
        let at = said.iter().position(|w| is(w, "has have had")).filter(|k| *k > 0 && first.u == one("$"))?;
        return Some(Hero { names: vec![said[at - 1].to_lowercase()], kin: None, does, group: true });
    }
    if let ([my, name, has, ..], true, true) = (&words(&first.said)[..], start.is_empty(), named.is_empty()) {
        let my = my.to_lowercase();
        if is(&my, "my our the a an") && is(has, "has have had") && first.u == one("$") { return Some(Hero { names: vec![name.to_lowercase()], kin: Some(my).filter(|m| is(m, "my our")), does, group: false }) }
    }
    if start.len() > 1 { return they.then_some(Hero { names: start, kin: None, does, group: false }) }
    // "Tom has 20. Anna gives him 5. How much do they have": of both
    if they && !words(&first.said).iter().any(|w| w.to_lowercase() == *does.as_deref().unwrap_or("")) { return None }
    Some(Hero { names: if named.is_empty() { start } else { named }, kin: None, does, group: false })
}
impl Hero {
    /// Whom the words from here on name: a pronoun, a name, or "her aunt"
    fn at(&self, w: &[&str], from: Who) -> Who {
        let Some(x) = w.first() else { return Who::Unsaid };
        let low = x.to_lowercase();
        if x.starts_with(|c: char| c.is_ascii_digit()) || is(&low, "back") { return Who::Unsaid }
        let alone = w.get(1).is_none_or(|n| n.starts_with(|c: char| c.is_ascii_digit()) || small(&n.to_lowercase()));
        if is(&low, GETS) && (low != "her" || alone) {
            if from == Who::Asked { return Who::Other }
            let mine = self.does.as_deref().map(|d| match d { "he" => "him", "she" => "her", "they" => "them", "i" => "me", "we" => "us", _ => "you" });
            return if mine.is_none_or(|m| m == low) { Who::Asked } else { Who::Other };
        }
        // "The club", "my brother"
        let named = w.get(1).is_some_and(|n| self.names.contains(&n.to_lowercase())) && (low == "the" || self.kin.as_ref() == Some(&low));
        if self.names.contains(&low) || named { Who::Asked } else if small(&low) && !is(&low, "his her my their our your the a an") { Who::Unsaid } else { Who::Other }
    }
    /// Who does it, from the words before the verb. `last` did the thing before
    fn who(&self, w: &[&str], last: Who) -> Who {
        let Some(x) = w.last().map(|x| x.to_lowercase()).filter(|x| !is(x, "and but")) else { return last };
        if is(&x, DOES) {
            return match &self.does {
                Some(d) if *d == x => Who::Asked,
                Some(_) => Who::Other,
                // Asked by name: "he" is the one who did the last thing
                None if last == Who::Asked => Who::Asked,
                None => Who::Unsaid,
            };
        }
        if is(&x, "who which that to") { return Who::Unsaid }
        // "Tom's father", "her aunt"
        let own = w.len() > 1 && (is(&w[w.len() - 2].to_lowercase(), "his her my their our your") || w[w.len() - 2].ends_with("'s")) && self.kin.as_ref() != Some(&w[w.len() - 2].to_lowercase());
        if self.names.contains(&x) && !own { Who::Asked } else if small(&x) { last } else { Who::Other }
    }
    /// The one behind "to" or "from"
    fn behind(&self, w: &[&str], prep: &str, from: Who) -> Who { w.iter().position(|x| *x == prep).map_or(Who::Unsaid, |k| self.at(&w[k + 1..], from)) }
}
/// Which way each amount goes for the one who is asked about: 1 is to him and -1 from him. Nothing if nobody says so, and no
/// answer at all if it goes between others
pub fn directions(facts: &[Fact], ask: &Ask) -> Option<Vec<Option<i32>>> {
    let mut way: Vec<Option<i32>> = vec![None; facts.len()];
    let Some(h) = hero(facts, ask) else {
        // Money that is given, and nobody knows whether to him or by him. A customer pays into the till, and we pay out of it
        let till = facts[0].verb == "be" && facts[0].u == one("$");
        return (!facts.iter().enumerate().any(|(k, f)| facts[..k].iter().any(|g| g.u == one("$")) && !f.asks && f.kind == Kind::Amount && f.u == one("$") && (is(f.verb, TAKES) || is(f.verb, GIVES) && (f.verb != "pay" || till && !words(&f.said).iter().any(|w| is(&w.to_lowercase(), DOES)))))).then_some(way);
    };
    // "Rosa found 14 and gave 6 to Tim. How many has Tim": what Rosa found is no beginning for him
    let start = doer(&facts[0]);
    let theirs = !h.names.is_empty() && !start.is_empty() && !start.iter().any(|n| h.names.contains(n));
    if theirs && !is(facts[0].verb, GIVES) && facts.iter().all(|f| f.kind == Kind::Amount && f.rel == 0) && facts[1..].iter().any(|f| !f.asks && (is(f.verb, GIVES) || is(f.verb, TAKES) || is(f.verb, OWN))) { return None }
    let mut last = if theirs { Who::Other } else { Who::Asked };
    for k in 0..facts.len() {
        let f = &facts[k];
        if f.asks || f.kind != Kind::Amount || !is(f.verb, GIVES) && !is(f.verb, TAKES) && !is(f.verb, OWN) { continue }
        let w = words(&f.said);
        let Some(at) = w.iter().position(|x| verb(&x.to_lowercase()) == Some(f.verb)) else {
            // "He gives Tom 5 and Anna 3"
            if k > 0 && facts[k - 1].line == f.line { way[k] = way[k - 1] }
            continue;
        };
        let mut s = at;
        while s > 0 && is(&w[s - 1].to_lowercase(), HELPS) { s -= 1 }
        // "He is given 20"
        let passive = w[s..at].iter().any(|x| is(&x.to_lowercase(), "is was are were be been gets got"));
        let who = h.who(&w[..s], last);
        last = who;
        let after = &w[at + 1..];
        let to = match h.at(after, who) { Who::Unsaid => h.behind(after, "to", who), x => x };
        let from = h.behind(after, "from", who);
        // What there is at the beginning came from nowhere, unless it is asked for
        if k == 0 && !facts[1..].iter().any(now) { continue }
        way[k] = if is(f.verb, OWN) {
            match who {
                _ if h.group => None,
                Who::Other if from == Who::Asked && !passive => Some(-1),
                // What somebody else spends or finds is his
                Who::Other if f.u == one("$") || !is(f.verb, "spend lose") => return None,
                _ => None,
            }
        } else if is(f.verb, TAKES) {
            match who {
                Who::Asked if f.verb == "borrow" && !passive => Some(1),
                Who::Asked if !passive && from == Who::Other => Some(1),
                Who::Other if !passive && from != Who::Other => Some(-1),
                Who::Other | Who::Unsaid if f.u == one("$") => return None,
                _ => None,
            }
        } else {
            match (who, passive) {
                (Who::Asked, true) => Some(1),
                (Who::Asked, false) if to == Who::Asked => return None,
                (Who::Asked, false) => if f.verb == "bring" || f.verb == "return" && f.u != one("$") { None } else { Some(-1) },
                (Who::Other, false) if to == Who::Asked || f.has("back") && f.u == one("$") && to != Who::Other => Some(1),
                // "Her mother gives her brother 5"
                _ if f.u == one("$") || to == Who::Other => return None,
                _ => None,
            }
        };
    }
    // Max has 25 and Lisa has 10: two purses, and what goes from one to the other is no sum of both
    if (way.iter().any(Option::is_some) || ask.mentions("now left")) && facts.iter().any(|f| now(f) && (way.iter().any(Option::is_some) || f.part != facts[0].part) && { let w = words(&f.said); w.iter().position(|w| is(&w.to_lowercase(), "has have had")).is_some_and(|at| h.who(&w[..at], Who::Asked) == Who::Other) }) { return None }
    Some(way)
}

/// Does the question ask for what is not there yet?
fn lacks(a: &Ask) -> bool { a.mentions("still more missing short lacking") && a.words.iter().any(|w| is(w, "missing short lacking") || verb(w).is_some_and(|v| is(v, "need want require save collect earn get raise find buy read solve paint bake sell make"))) }
/// What is needed: "needs 40 stamps", "wants to buy a bike for 150", "is saving for a 240 euro phone", "costs 150"
fn aim(f: &Fact) -> bool {
    let w: Vec<String> = words(&f.said).iter().map(|w| w.to_lowercase()).collect();
    f.is_amount() && is(f.verb, "need want require cost") || f.is_amount() && f.verb == "save" && w.windows(2).any(|w| verb(&w[0]) == Some("save") && w[1] == "for")
}
/// An aim beside what is there already is no sum of the two, and no way of working may add them up
pub fn towards(s: &Story) -> bool { lacks(&s.ask) && s.facts.iter().any(|f| !f.asks && aim(f)) && s.facts.iter().any(|f| f.is_amount() && !f.asks && !aim(f)) }
/// He needs 150 and has 90: 60 are missing
pub fn needed(s: &Story) -> Option<Out> {
    let f = &s.facts;
    if !(s.ask.has("still") | s.ask.has("more") | s.ask.has("missing short lacking")) || !towards(s) || s.ask.has("than") || f.len() < 2 { return None }
    let u = &f.iter().find(|f| aim(f))?.u;
    if u.is_empty() || s.ask.u.as_ref().is_some_and(|w| w != u) || !f.iter().all(|f| !f.asks && f.is_amount() && f.link.is_none() && f.soft.as_ref().is_none_or(|_| aim(f)) && (f.u == *u || f.u.is_empty()) && f.than.is_empty()) { return None }
    let (need, have): (Vec<&Fact>, Vec<&Fact>) = f.iter().partition(|f| aim(f));
    // Several prices are paid together. Two aims are one too many
    if have.is_empty() || need.iter().any(|f| f.rel != 0) || need.len() > 1 && !need.iter().all(|f| f.verb == "cost") { return None }
    // "Wants to read 200 pages", and has read 120
    let same = |v: &str| need.iter().any(|n| words(&n.said).iter().any(|w| verb(&w.to_lowercase()) == Some(v)));
    let all = directions(f, &s.ask)?;
    let way: Vec<Option<i32>> = f.iter().zip(all).filter(|(f, _)| !aim(f)).map(|x| x.1).collect();
    // "Her brother has 90": not hers
    let h = hero(f, &s.ask);
    let mine = |f: &Fact| { let w = words(&f.said); let at = w.iter().position(|w| is(&w.to_lowercase(), "has have had got own owns keep keeps")); h.as_ref().zip(at).is_none_or(|(h, k)| h.who(&w[..k], Who::Asked) != Who::Other) };
    if !have.iter().all(|f| mine(f)) { return None }
    let show = Show(s);
    let mut steps = vec![(need.iter().map(|f| f.said.clone()).collect::<Vec<_>>().join("; "), String::new())];
    let sum = need.iter().fold(zero(), |x, f| &x + &f.v);
    steps[0].1 = if need.len() > 1 { format!("{} = {}", need.iter().map(|f| num(&show.pair(&f.v, u, false).0)).collect::<Vec<_>>().join(" + "), show.text(&sum, u)) } else { show.text(&sum, u) };
    let mut there = zero();
    for (k, f) in have.iter().enumerate() {
        let sign = match way[k] {
            Some(x) => x,
            None if f.verb == "be" && f.mentions("have has had") || is(f.verb, "own keep save earn get collect find win receive raise make gather") || same(f.verb) && !is(f.verb, "sell spend lose") || f.verb == "buy" && *u != one("$") || same("sell") && f.verb == "sell" => 1,
            None if is(f.verb, "spend lose eat break sell drop use") => -1,
            None => return None,
        };
        // "He has 90. Now he has 100" is no sum
        if k > 0 && f.verb == "be" { return None }
        let old = there.clone();
        there = &there + &(&f.v * &Rat::from(sign as i64));
        steps.push((f.said.clone(), if k == 0 { show.text(&f.v, u) } else { format!("{} {} {} = {}", num(&show.pair(&old, u, false).0), if sign > 0 { "+" } else { "−" }, num(&show.pair(&f.v, u, false).0), show.text(&there, u)) }));
    }
    let v = &sum - &there;
    if there.is_neg() || v.is_neg() || v.is_zero() { return None }
    steps.push((String::new(), format!("{} − {} = {}", show.text(&sum, u), show.text(&there, u), show.text(&v, u))));
    Some(Out { v, u: u.clone(), title: "Still needed".into(), steps, notes: vec![], round: 0 })
}

/// Is the question about the change and not about the price? 1 is for more, -1 for less, 0 for either
pub fn change(a: &Ask) -> Option<i32> { solve::moves(a).or_else(|| a.mentions("discount reduction rebate").then_some(-1)) }
/// A price that goes up or down by a share or by a sum
fn moved(f: &Fact) -> bool {
    !f.asks && f.per.is_none() && (f.kind == Kind::Share && { let (up, down) = solve::way(f); up != down } || f.kind == Kind::Amount && f.u.contains_key("$") && f.link.is_none() && (f.rel < 0 && f.than.is_empty() || is(f.verb, "rise fall drop increase decrease raise lower reduce cut discount")))
}
/// The question asks for the change, and a change is told: what is paid then is no answer to it
pub fn about_change(s: &Story) -> bool { change(&s.ask).is_some() && s.facts.iter().any(moved) }
/// 4 books at 12 dollars and 25 % off: what they cost without that, less what they cost with it
pub fn spared(s: &Story) -> Option<Out> {
    let up = solve::moves(&s.ask).or_else(|| s.ask.has("discount reduction rebate").then_some(-1))?;
    // With one price and nothing that is counted, others know whether it is the price before the change or after it
    if s.facts.iter().filter(|f| !moved(f)).count() < 2 || s.ask.has("percent percentage each per") || s.ask.noun.as_deref().is_some_and(|n| is(n, "percent share")) || s.ask.u.as_ref().is_some_and(|u| *u != one("$")) { return None }
    if s.facts.iter().any(|f| f.has("now before originally after")) || s.facts.iter().any(|f| f.mentions("have has had with") && f.u == one("$")) { return None }
    let mut then = s.clone();
    then.ask = Ask { words: ["how", "much", "does", "he", "pay"].map(String::from).to_vec(), u: Some(one("$")), said: "How much does he pay".into(), len: 5, ear: s.ask.ear.clone(), ..Ask::default() };
    for f in then.facts.iter_mut().filter(|f| f.asks) { f.words = then.ask.words.clone() }
    let mut before = then.clone();
    before.facts.retain(|f| !moved(f));
    let work = |s: &Story| solve::state(s).or_else(|| solve::chain(s)).filter(|o| o.u == one("$"));
    let (a, b) = (work(&before)?, work(&then)?);
    let v = &b.v - &a.v;
    if v.is_zero() || up != 0 && (up > 0) == v.is_neg() { return None }
    let v = v.abs();
    let show = Show(s);
    let u = one("$");
    let (big, small) = if up < 0 || (&b.v - &a.v).is_neg() { (&a.v, &b.v) } else { (&b.v, &a.v) };
    let mut steps = a.steps;
    steps.extend(b.steps);
    steps.push((String::new(), format!("{} − {} = {}", show.text(big, &u), show.text(small, &u), show.text(&v, &u))));
    Some(Out { v, u, title: if s.ask.has("save saved saving savings") { "Saved" } else { "The difference" }.into(), steps, notes: vec![], round: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{lex, parse};
    fn story(t: &str) -> Story { parse::story(&lex::lex(t).expect("words")).expect("a story") }
    #[test]
    fn who_gives_to_whom() {
        for (t, want) in [
            ("Julia has 50 euros. Her aunt gives her 15 euros. How much does she have now?", Some(vec![None, Some(1)])),
            ("Julia has 50 euros. She gives her aunt 15 euros. How much does she have now?", Some(vec![None, Some(-1)])),
            ("Tom has 50 euros. He is given 20 euros. How much does he have now?", Some(vec![None, Some(1)])),
            ("Max has 25 stamps. Lisa gives Max 6 stamps. How many stamps does Max have now?", Some(vec![None, Some(1)])),
            ("Tom has 50 euros. His father sends 20 euros to him. How much does he have now?", Some(vec![None, Some(1)])),
            ("Tom has 50 euros. He borrows 20 euros from his father. How much does he have now?", Some(vec![None, Some(1)])),
            ("Tom has 50 euros. His sister borrows 20 euros from him. How much does he have now?", Some(vec![None, Some(-1)])),
            // Between others, and from a purse of somebody else
            ("Tom has 50 euros. His mother gives his brother 5 euros. How much does he have now?", None),
            ("Ben has 20 euros. Anna spends 5 euros. How much does Ben have now?", None),
            ("Max has 25 euros. Lisa has 10 euros. Max gives Lisa 6 euros. How much does Max have now?", None),
        ] {
            let s = story(t);
            assert_eq!(directions(&s.facts, &s.ask), want, "{t}");
        }
    }
    #[test]
    fn needs_and_savings() {
        let value = |o: Option<Out>| o.map(|o| num(&o.v));
        for (t, want) in [
            ("Oscar needs 150 euros. He has saved 90 euros. How much does he still need?", Some("60")),
            ("Oscar needs 150 euros. His sister has 90 euros. How much does he still need?", None),
            ("Oscar needs 50 euros. He has 90 euros. How much does he still need?", None),
        ] { assert_eq!(value(needed(&story(t))).as_deref(), want, "{t}") }
        let s = story("A book costs 12 euros. Sara buys 4 books and gets 25% off. How much does she save?");
        assert_eq!((value(spared(&s)).as_deref(), solve::state(&s).is_none()), (Some("12"), true));
    }
}
