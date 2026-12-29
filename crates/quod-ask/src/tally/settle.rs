//! What a number belongs to, settled before anything is multiplied or added up.
//!
//! A sum goes through a story from number to number, and so it cannot see that the 20 dollars off are off each jacket, that the 2
//! dollars less are a price of their own, or that the two boxes that are sold take their pencils with them. Here every such number
//! goes to what it changes: to the price of one, or to how many boxes there are. Where a story does not say which, it has no answer.
use super::lex::{is, one};
use super::parse::{small, verb, Ask, Fact, Kind};
use super::solve::{num, thing, way, Show};
use quod_num::Rat;

type Steps = Vec<(String, String)>;
/// A price goes up or down
const MOVES: &str = "rise fall drop increase decrease grow climb sink reduce raise lower cut discount shrink";
/// What is added to a bill, or taken off it, as a whole
const BILL: &str = "tip vat tax service everything all both total bill";

/// The names in the part of the sentence that was made into this fact: words with a capital that are no small words
pub fn names(f: &Fact) -> Vec<String> {
    const DAYS: &str = "monday tuesday wednesday thursday friday saturday sunday january february march april may june july august september october november december";
    f.said.split(|c: char| !c.is_alphanumeric()).filter(|w| w.starts_with(char::is_uppercase)).map(str::to_lowercase).filter(|w| !small(w) && verb(w).is_none() && !is(w, DAYS) && f.u.keys().all(|u| u != &super::lex::singular(w)) && !super::lex::plural(w)).collect()
}
/// Who does it: a name before the number. In "she gives 2 packs to Ben" nobody is named
pub fn doer(f: &Fact) -> Vec<String> {
    let end = f.said.find(|c: char| c.is_ascii_digit()).unwrap_or(f.said.len());
    names(&Fact { said: f.said[..end].to_string(), ..f.clone() })
}
/// Is somebody named here who was not there before?
fn stranger(f: &Fact, before: &Fact) -> bool {
    let old = doer(before);
    !old.is_empty() && doer(f).iter().any(|n| !old.contains(n))
}
fn price(f: &Fact) -> bool {
    f.kind == Kind::Amount && !f.asks && f.rel == 0 && f.link.is_none() && f.u.get("$") == Some(&1) && f.u.iter().all(|(n, k)| n == "$" || *k == -1 && (is(n, "l kg m") || thing(&one(n)).is_some())) && !f.mentions("have has had") && (is(f.verb, "cost buy") || f.u.len() == 2 && f.mentions("cost costs") || is(f.verb, "pay charge be sell") && each(f).is_some())
}
/// What the price is for one of
fn each(f: &Fact) -> Option<&String> { f.soft.as_ref().or_else(|| f.u.iter().find(|x| *x.1 == -1).map(|x| x.0)) }
fn plain(f: &Fact) -> bool { f.kind == Kind::Amount && f.link.is_none() && f.soft.is_none() }

pub fn settle(facts: Vec<Fact>, ask: &Ask, show: &Show, steps: &mut Steps) -> Option<Vec<Fact>> {
    let mut facts = facts;
    // "3 boxes in the morning and 2 in the afternoon": two more boxes, and no eggs
    for k in 1..facts.len() {
        let (a, b) = (&facts[k - 1], &facts[k]);
        if plain(b) && b.u.is_empty() && b.rel == 0 && !b.asks && !b.mentions("them of") && plain(a) && a.line == b.line && a.verb == b.verb && thing(&a.u).is_some() && ask.u.as_ref().is_some_and(|u| thing(u).is_some() && *u != a.u) { facts[k].u = facts[k - 1].u.clone() }
    }
    let facts = relative(pieces(facts), show, steps)?;
    let facts = boxes(facts, ask, steps)?;
    changes(facts, ask, show, steps)
}
/// "Coffee costs 3 euros and tea 1 euro less. How much do 2 coffees and 2 teas cost" and "it is 25 % off. How much for two of them": what
/// is counted in the question has its price for one
fn pieces(mut facts: Vec<Fact>) -> Vec<Fact> {
    let coin = one("$");
    let alone: Vec<usize> = (0..facts.len()).filter(|k| price(&facts[*k])).collect();
    if let ([k], [g]) = (&alone[..], &(0..facts.len()).filter(|k| facts[*k].asks && facts[*k].kind == Kind::Amount).collect::<Vec<_>>()[..]) {
        let (p, f) = (&facts[*k], &facts[*g]);
        let them = f.near[1].len() > 1 && f.near[1][0] == "of" && f.near[1][1] == "them" && f.unit.is_none() && f.link.is_none() && f.u.iter().all(|(n, _)| n == "$");
        if let ([thing], true, None, "cost") = (&p.label[..], them, each(p), p.verb) {
            let n = thing.clone();
            facts[*k].soft = Some(n.clone());
            (facts[*g].u, facts[*g].sign) = (one(&n), 0);
        }
    }
    let less = |f: &Fact| !f.asks && f.kind == Kind::Amount && f.rel != 0 && f.u.get("$") == Some(&1) && is(f.verb, "cost pay");
    if !facts.iter().any(less) { return facts }
    let counted: Vec<String> = facts.iter().filter(|f| f.asks && f.is_amount()).filter_map(|f| thing(&f.u).map(str::to_string)).collect();
    for f in facts.iter_mut().filter(|f| !f.asks && f.kind == Kind::Amount && f.link.is_none() && f.u.contains_key("$") && is(f.verb, "cost pay")) {
        if let ([n], None, true) = (&f.label[..], each(f), f.u == coin) { if counted.contains(n) { f.soft = Some(n.clone()) } }
        // What adults pay is what one of them costs
        if f.verb == "pay" && each(f).is_some() { (f.verb, f.sign) = ("cost", 0) }
    }
    facts
}
/// "8 dollars for adults and 2 dollars less for children": 6 dollars for a child, and not 2 dollars off the sum
fn relative(mut facts: Vec<Fact>, show: &Show, steps: &mut Steps) -> Option<Vec<Fact>> {
    let mut told: Vec<usize> = vec![];
    for k in 0..facts.len() {
        let f = &facts[k];
        let share = f.kind == Kind::Times && f.verb == "cost" && !f.label.is_empty() && f.rel == 0;
        if f.asks || !share && (f.kind != Kind::Amount || f.rel == 0 || f.u.get("$") != Some(&1) || each(f).is_none()) { continue }
        // "2 less for seniors and 5 less for children" are both less than the first price. "Tea costs 2 less and milk costs 1 less"
        // may be less than the one before it
        if f.than.is_empty() && told.iter().any(|j| facts[*j].line == f.line) && f.mentions("cost costs pay pays is") { return None }
        let old: Vec<&Fact> = (0..k).filter(|j| !told.contains(j) || !f.than.is_empty()).map(|j| &facts[j]).filter(|p| price(p) && each(p).is_some()).filter(|p| f.than.is_empty() || f.than.iter().any(|t| Some(t) == each(p) || p.label.contains(t))).collect();
        // A price is compared with the one before it, or with that which is named
        let p = match old[..] { [p] => p.clone(), [.., p] if p.line == f.line => p.clone(), _ if share => continue, _ => return None };
        let own = if share { facts.iter().filter(|g| g.asks).find_map(|g| thing(&g.u).filter(|n| f.label.iter().any(|l| l == n))).map(str::to_string) } else { each(f).cloned() };
        let Some(own) = own else { continue };
        if Some(&own) == each(&p) { if share { continue } return None }
        let coin = one("$");
        let v = if share { &p.v * &f.v } else { &p.v + &(&f.v * &Rat::from(f.rel as i64)) };
        if v.is_neg() || v.is_zero() { return None }
        steps.push((f.said.clone(), if share { format!("{} × {} = {}", num(&f.v), show.text(&p.v, &coin), show.text(&v, &coin)) } else { format!("{} {} {} = {}", show.text(&p.v, &coin), if f.rel > 0 { "+" } else { "−" }, show.text(&f.v, &coin), show.text(&v, &coin)) }));
        told.push(k);
        let f = &mut facts[k];
        (f.v, f.kind, f.u, f.unit, f.soft, f.rel) = (v, Kind::Amount, coin, p.unit.clone(), Some(own), 0);
        f.than.clear();
    }
    Some(facts)
}
/// "5 boxes with 12 pencils each, and 2 boxes are sold": 3 boxes stay, with all that is in them
fn boxes(mut facts: Vec<Fact>, ask: &Ask, steps: &mut Steps) -> Option<Vec<Fact>> {
    let Some(want) = ask.u.as_ref().filter(|u| thing(u).is_some()) else { return Some(facts) };
    let holds = |f: &Fact| f.kind == Kind::Amount && f.rel == 0 && f.u.iter().all(|(n, k)| want.contains_key(n) || *k == -1) && f.u.keys().any(|n| want.contains_key(n));
    let mut kinds: Vec<String> = facts.iter().filter(|f| holds(f)).filter_map(|f| each(f).cloned()).collect();
    kinds.sort();
    let all = kinds.len();
    kinds.dedup();
    // Two sizes of box: which of them went is not said
    if all != kinds.len() { return Some(facts) }
    for n in kinds {
        let u = one(&n);
        let at: Vec<usize> = (0..facts.len()).filter(|k| plain(&facts[*k]) && facts[*k].u == u).collect();
        let [first, rest @ ..] = &at[..] else { continue };
        if rest.is_empty() || facts[*first].rel != 0 || facts[*first].sign < 0 || at.iter().any(|k| facts[*k].asks) { continue }
        let sign = |f: &Fact| if f.sign != 0 { f.sign } else if is(f.verb, "bring put add") || f.verb == "be" { f.rel } else { 0 };
        // Who asks how many were sold asks for those that went
        if rest.iter().any(|k| sign(&facts[*k]) == 0 || !facts[*k].than.is_empty() || facts[*k].line < facts[*first].line || stranger(&facts[*k], &facts[*first]) && !is(facts[*k].verb, "take bring remove") || ask.words.iter().any(|w| verb(w) == Some(facts[*k].verb))) { return if rest.iter().any(|k| sign(&facts[*k]) != 0) { None } else { Some(facts) } }
        let mut v = facts[*first].v.clone();
        for k in rest {
            let (f, s) = (&facts[*k], sign(&facts[*k]));
            let w = &v + &(&f.v * &Rat::from(s as i64));
            if w.is_neg() { return None }
            steps.push((f.said.clone(), format!("{} {} {} = {} {}", num(&v), if s > 0 { "+" } else { "−" }, num(&f.v), num(&w), if w.is_one() { n.clone() } else { super::solve::many(&n) })));
            v = w;
        }
        facts[*first].v = v;
        for k in rest.iter().rev() { facts.remove(*k); }
        // The places in the list have moved
        return boxes(facts, ask, steps);
    }
    Some(facts)
}
/// Which of the prices this change is about. Nothing if that is not said
fn whose(g: &Fact, k: usize, facts: &[Fact]) -> Option<Vec<usize>> {
    let all: Vec<usize> = (0..facts.len()).filter(|j| price(&facts[*j])).collect();
    let before: Vec<usize> = all.iter().copied().filter(|j| *j < k).collect();
    if g.has(BILL) || g.words.iter().any(|w| w == "prices") { return (!all.is_empty()).then_some(all) }
    if let Some(j) = before.iter().rev().find(|j| facts[**j].part == g.part) { return Some(vec![*j]) }
    let known = |l: &String| facts.iter().enumerate().any(|(j, f)| j != k && f.label.contains(l));
    let named: Vec<usize> = all.iter().copied().filter(|j| g.label.iter().any(|l| facts[*j].label.contains(l) || each(&facts[*j]) == Some(l))).collect();
    if !named.is_empty() { return Some(named) }
    // "The shirt is reduced", and nobody spoke of a shirt
    if !g.mentions("price it its") && g.label.iter().any(|l| !known(l) && !is(l, "price discount sale cost shop store owner seller") && !names(g).contains(l)) { return None }
    match before[..] { [j] => Some(vec![j]), [.., i, j] if facts[j].line == g.line && facts[i].line != g.line => Some(vec![j]), _ => None }
}
/// "The price is reduced by 20 dollars": it is the price of one that is reduced, and not what somebody pays with, nor the sum for three
fn changes(mut facts: Vec<Fact>, ask: &Ask, show: &Show, steps: &mut Steps) -> Option<Vec<Fact>> {
    let coin = one("$");
    let prices = facts.iter().filter(|f| price(f)).count();
    if prices == 0 { return Some(facts) }
    let counted = facts.iter().any(|f| price(f) && each(f).is_some_and(|n| facts.iter().any(|g| g.is_amount() && g.u.contains_key(n))));
    // What somebody pays with, or has
    let purse = |f: &Fact| !f.asks && plain(f) && f.u == coin && f.rel == 0 && !price(f) && (is(f.verb, "pay give") && f.sign <= 0 || f.verb == "be" && f.mentions("have has had"));
    let paid = facts.iter().any(purse);
    // A sum off the bill is taken off once, however much was bought
    let sum = |f: &Fact, facts: &[Fact]| !f.asks && plain(f) && !f.mentions("voucher coupon") && !f.mentions(BILL) && (f.u == coin || f.u.len() == 2 && f.u.get("$") == Some(&1) && f.u.iter().any(|(n, k)| *k == -1 && facts.iter().any(|p| price(p) && each(p) == Some(n)))) && (is(f.verb, MOVES) || f.verb == "go" && f.mentions("up down"));
    let share = |f: &Fact| !f.asks && f.kind == Kind::Share && f.per.is_none() && f.than.is_empty() && { let (up, down) = way(f); up != down };
    let sums = facts.iter().enumerate().any(|(k, f)| sum(f, &facts) && facts[..k].iter().any(price));
    let shares = facts.iter().any(share);
    // Two prices, and one of them is told after a change or is the only one that is changed
    let one_of = prices > 1 && facts.iter().enumerate().any(|(k, f)| share(f) && (facts[k..].iter().any(price) || whose(f, k, &facts).is_some_and(|w| w.len() < prices)));
    if !(sums && (counted || paid || prices > 1) || shares && (prices == 1 && counted || paid || one_of || prices > 1 && ask.mentions("total altogether together both"))) { return Some(facts) }
    // What it cost before the change asks for the way back
    if ask.mentions("before original originally initially") { return if counted { None } else { Some(facts) } }
    // "Tom has 100 dollars and gets 10 % more": more money, and no dearer jacket
    let own = |k: usize| { let g = &facts[k]; !g.mentions("price it its") && (is(g.verb, "get gain earn win receive") && way(g).0 || (0..k).rev().find(|j| facts[*j].part == g.part || facts[*j].line == g.line && plain(&facts[*j])).is_some_and(|j| purse(&facts[j]))) };
    if (0..facts.len()).any(|k| (sum(&facts[k], &facts) || share(&facts[k])) && own(k)) { return if facts.iter().position(price) > facts.iter().position(purse) && !facts.iter().enumerate().any(|(k, f)| sum(f, &facts) && !own(k)) && !facts.iter().enumerate().any(|(k, f)| share(f) && !own(k)) { Some(facts) } else { None } }
    let mut k = 0;
    let mut last: Option<(usize, i64, Vec<usize>)> = None;
    while k < facts.len() {
        let g = facts[k].clone();
        let (a, s) = (sum(&g, &facts), share(&g));
        // "By 20 % and then by another 10 %"
        let again = !a && !s && g.kind == Kind::Share && g.near[0].iter().any(|w| w == "by") && last.as_ref().is_some_and(|l| l.0 == g.line);
        if !a && !s && !again { k += 1; continue }
        let (at, sign) = if let (true, Some(l)) = (again, &last) { (l.2.clone(), l.1) } else {
            let up = if s { way(&g).0 } else if g.sign != 0 && g.verb != "cut" { g.sign > 0 } else { g.mentions("up") || is(g.verb, "rise raise increase grow climb") };
            (whose(&g, k, &facts)?, if up { 1 } else { -1 })
        };
        for j in &at {
            let p = &facts[*j];
            let v = if a { &p.v + &(&g.v * &Rat::from(sign)) } else { &p.v * &(&Rat::one() + &(&g.v * &Rat::from(sign))) };
            if v.is_neg() || v.is_zero() { return None }
            steps.push((g.said.clone(), if a { format!("{} {} {} = {}", show.text(&p.v, &coin), if sign > 0 { "+" } else { "−" }, show.text(&g.v, &coin), show.text(&v, &coin)) } else { format!("{} × {} = {}", num(&(&Rat::one() + &(&g.v * &Rat::from(sign)))), show.text(&p.v, &coin), show.text(&v, &coin)) }));
            facts[*j].v = v;
        }
        last = Some((g.line, sign, at.iter().map(|j| if *j > k { j - 1 } else { *j }).collect()));
        facts.remove(k);
    }
    Some(facts)
}
/// Is this change still left beside money and a price? Then nobody knows what it is taken of
pub fn open(facts: &[Fact]) -> bool {
    facts.iter().any(|f| f.rel != 0 && f.u.contains_key("$") && each(f).is_some())
}
