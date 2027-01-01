//! Whether a world answers its question: everything fixed, nothing against the equations, whole things whole, and no number
//! without a place.
use crate::lex::int;
use crate::say;
use crate::solve::{solve, Poly, Solved, Used, Whole};
use crate::words::dim;
use crate::world::*;
use quod_num::Rat;

#[derive(Clone, Debug, PartialEq)]
pub struct Found { pub text: Vec<String>, pub values: Vec<Rat>, pub steps: Vec<String>, pub assumed: Vec<String>, pub loose: Vec<String> }
#[derive(Clone, Debug, PartialEq)]
pub enum Verdict { Fixed(Found), Open(String), Clash(String) }

/// Boxes and shares come out even, unless the question speaks of whole ones or of what is left
fn settle(w: &mut World) {
    for p in w.packs.clone() {
        if p.up || p.count_known && p.per_known { continue }
        let ask = p.rest_asked || w.down;
        let (q, known) = if p.per_known { (&p.count, &p.per) } else { (&p.per, &p.count) };
        let single = q.p.vars().len() == 1 && q.p == Poly::var(q.p.vars()[0]);
        let round = |up| Whole { q: q.p.vars()[0], a: p.total.p.clone(), b: known.p.clone(), up };
        if single && ask && q.dims.is_empty() { w.wholes.push(round(false)) }
        else if single && w.up && p.per_known { w.wholes.push(round(true)); for v in p.rest.p.vars() { w.vars[v].signed = true } }
        else { w.eqs.push(Eq { p: p.rest.p.clone(), from: From::Rule }) }
    }
}
fn check(w: &World, s: &Solved) -> Option<String> {
    let bad = |v: &Rat, whole: bool, signed: bool, name: &str| {
        if v.is_neg() && !signed { return Some(format!("{name} would be {}, less than nothing", say::number(v))) }
        if whole && !v.is_int() { return Some(format!("{name} would be {}, and that is no whole number", say::number(v))) }
        None
    };
    for (i, (v, _)) in &s.known {
        let x = &w.vars[*i];
        let free = x.signed || x.dims == dim("temp") || x.dims == dim("clock");
        if let Some(b) = bad(v, x.whole, free, &x.name) { return Some(b) }
    }
    for l in &w.lines {
        for v in &l.lv {
            let Some((r, _)) = s.value(&v.p) else { continue };
            let whole = v.dims.is_empty() && matches!(l.key, Key::Stock { .. });
            let what = match &l.key { Key::Stock { kind, .. } => format!("the number of {}", crate::refer::show(kind, true)), Key::Attr { what, .. } => what.clone(), Key::Price { .. } => "the price".into() };
            if let Some(b) = bad(&r, whole, v.dims == dim("temp"), &what) { return Some(b) }
        }
    }
    None
}
/// Where a quantity stands: its kind, whose it is, and in which event
fn places(w: &World, v: usize) -> Vec<(Kind, Vec<usize>, String)> {
    let mut r = vec![];
    let has = |x: &Val| x.p.vars().contains(&v);
    for l in &w.lines {
        if !l.lv.iter().any(has) { continue }
        match &l.key {
            Key::Stock { who, kind } => r.push((kind.clone(), who.iter().copied().collect(), String::new())),
            Key::Attr { of, what } => r.push((Kind { noun: what.clone(), marks: vec![] }, vec![*of], "be".into())),
            Key::Price { kind, .. } => r.push((Kind { noun: "money".into(), marks: kind.marks.clone() }, vec![], "price".into())),
        }
    }
    for f in &w.flows { for s in f.slots.iter().filter(|s| has(&s.1)) { r.push((s.2.clone(), f.who.clone(), f.verb.clone())) } }
    for x in w.spans.iter().filter(|x| x.start.iter().chain(&x.end).chain(&x.dur).any(has)) { r.push((Kind { noun: x.noun.clone(), marks: vec![] }, vec![], "last".into())) }
    for x in w.rates.iter().filter(|x| has(&x.val)) { r.push((x.of.clone(), vec![], "rate".into())); r.push((x.per.clone(), vec![], "rate".into())) }
    for x in w.wants.iter().filter(|x| has(&x.2)) { r.push((x.1.clone(), x.0.clone(), "need".into())) }
    r
}
/// A number that was told and not used needs a reason: it is of another kind, belongs to another person, or to another day.
/// Without one the story was not understood
fn stray(w: &World, p: &Poly, used: &[(Kind, Vec<usize>, String)], used_vars: &[usize], after: bool) -> bool {
    let (who, verb, first) = &w.quest;
    let b = crate::words::book();
    let near = |a: &str, n: &str| !a.is_empty() && !n.is_empty() && (b.is_a(a, n) || b.is_a(n, a));
    let state = ["be", "have", "stay", "remain", "stand", "own", "keep"].contains(&verb.as_str());
    let all: Vec<_> = p.vars().into_iter().flat_map(|v| places(w, v)).collect();
    // Only what is told of a thing that has a part in the answer can matter for it
    let linked = |x: &(Kind, Vec<usize>, String)| used.iter().any(|u| near(&u.0.noun, &x.0.noun)) || w.asks.iter().any(|a| near(&a.noun, &x.0.noun));
    // Packed in bags, and the bags sold: the same thing under two names
    let linked = |x: &(Kind, Vec<usize>, String)| linked(x) || x.0.noun.is_empty() || w.rates.iter().any(|r| near(&r.of.noun, &x.0.noun) && used.iter().any(|u| near(&u.0.noun, &r.per.noun)))
        // The same person does the same again
        || !x.2.is_empty() && w.flows.iter().any(|f| f.verb == x.2) && (used.iter().any(|u| u.2 == x.2 && u.1 == x.1) || x.2 == *verb && x.1.iter().any(|i| who.contains(i))) && p.0.get(&vec![]).is_none_or(|c| !c.abs().is_one());
    // One amount of an event is used, and the others go with it
    let along = p.vars().iter().any(|v| w.flows.iter().any(|f| f.slots.len() > 1 && f.slots.iter().any(|s| s.1.p.vars().contains(v)) && f.slots.iter().any(|s| s.1.p.vars().iter().any(|v| used_vars.contains(v)))));
    if along { return false }
    // The story says itself that these are others, or a part of what is counted already
    if state && p.vars().iter().any(|v| w.apart.iter().any(|a| a.0 == *v && (a.1.is_empty() || !who.is_empty() && !a.1.iter().any(|h| who.contains(h))))) { return false }
    let vars = p.vars();
    let lines = |v: &usize| { let v = *v; w.lines.iter().filter(move |l| l.lv.iter().any(|x| x.p.vars().contains(&v))) };
    // "How many did Tom have at first": what somebody else had was no part of it
    if *first && !who.is_empty() && !all.is_empty() && all.iter().all(|x| x.2.is_empty() && !x.1.is_empty() && !x.1.iter().any(|i| who.contains(i)) && x.1.iter().all(|i| w.ents[*i].person)) && who.iter().all(|i| w.ents[*i].person) { return false }
    // What went or came after the amount that was told, when nothing was told after that
    let begun = |l: &Line| matches!(&l.key, Key::Stock { who: Some(h), .. } if who.contains(h)) && l.lv[0].p.vars().iter().any(|v| used_vars.contains(v)) && l.sooner == 0 && !l.stands && l.told[0] && l.told.iter().filter(|t| **t).count() == 1 && vars.iter().all(|v| l.lv[1..].iter().any(|x| x.p.vars().contains(v)) || !lines(v).any(|l| matches!(&l.key, Key::Stock { who: Some(h), .. } if who.contains(h))) && l.lv.len() > 1);
    if *first && !vars.is_empty() && !w.asked_now && vars.iter().all(|v| w.flows.iter().any(|f| f.tags.is_empty() && f.slots.iter().any(|s| s.1.p.vars().contains(v)))) && w.lines.iter().any(begun) && who.len() == 1 { return false }
    // "Tom gives 2 to Anna. How many do they have together": as many as before
    if state && who.len() > 1 && w.flows.iter().any(|f| f.event == "move" && f.who.len() == 1 && f.to.len() == 1 && f.who != f.to && f.who.iter().chain(&f.to).all(|x| who.contains(x)) && f.slots.iter().any(|s| vars.iter().any(|v| s.1.p.vars().contains(v)))) { return false }
    // "He sells the cows", all 4 of them; "it is reduced to 20 euros": what was there before is gone
    if !vars.is_empty() && vars.iter().all(|v| lines(v).next().is_some() && lines(v).all(|l| l.changed && l.later == 0 && !l.now().p.vars().contains(v) && match &l.key { Key::Stock { .. } => l.now().p.constant().is_some_and(|x| x.is_zero()), Key::Price { .. } => {
        // What is reduced to more than before is not understood
        let told = |v: usize| w.eqs.iter().find(|e| e.p.vars() == [v]).and_then(|e| Some(&(&int(0) - e.p.0.get(&vec![])?) / e.p.0.get(&vec![v])?));
        let new = l.now().p.constant().or(if let [v] = l.now().p.vars()[..] { told(v) } else { None });
        l.now().p.vars().iter().all(|v| used_vars.contains(v)) && (!l.fell || told(*v).is_some_and(|a| new.is_some_and(|b| b < a)))
    } _ => false })) && state | (verb == "cost") { return false }
    // "He pays with a 10 euro note. How much did the pens cost?"
    if verb == "cost" && !vars.is_empty() && vars.iter().all(|v| w.vars[*v].name == "what is handed over") && !w.eqs.iter().any(|e| matches!(e.from, From::Said(_)) && e.p.vars().iter().any(|v| w.vars[*v].name == "the change")) { return false }
    // "The book has 50 pages. How many pages has he read?"
    if !all.is_empty() && all.iter().all(|x| x.2 == "rate") && w.flows.iter().any(|f| f.event == "do" && f.verb == *verb && f.slots.iter().any(|s| s.1.p.vars().iter().any(|v| used_vars.contains(v)))) && w.rates.iter().filter(|r| r.val.p.vars().iter().any(|v| vars.contains(v))).all(|r| !w.flows.iter().any(|f| f.slots.iter().any(|s| near(&s.2.noun, &r.per.noun)))) { return false }
    // "Each of the 4 boxes has 5 pens. How many pens are in one box?"
    if w.flows.is_empty() && w.asks.len() == 1 && state && w.rates.iter().any(|r| used_vars.len() <= 2 && r.val.p.vars().iter().any(|v| used_vars.contains(v)) && !vars.is_empty() && vars.iter().all(|v| lines(v).any(|l| matches!(&l.key, Key::Stock { kind, .. } if *kind == r.per)))) { return false }
    // "30 km on Monday and 18 km on Tuesday. How far did he run on Monday?"
    let way = |vs: &[usize]| w.flows.iter().find(|f| f.event == "go" && !f.tags.is_empty() && f.slots[0].1.p.vars().iter().any(|v| vs.contains(v)));
    if let (false, Some(x), Some(y)) = (vars.is_empty(), way(&vars), way(used_vars)) { if x.who == y.who && x.who == *who && x.tags != y.tags && vars.iter().all(|v| x.slots[0].1.p.vars().contains(v)) { return false } }
    // "3 more learn it. How many can swim now?"
    if w.asked_now && !state && !w.flows.iter().any(|f| f.verb == *verb) { return true }
    // "10 of the 24 pupils are girls. How many pupils are there?": all of them, with the girls
    if state && !w.asked_now && !vars.is_empty() && w.flows.is_empty() && w.parts.iter().any(|x| (b.person(&x.what) || b.person(&x.set.noun) && vars.len() > 1) && vars.iter().any(|v| x.val.p.vars().contains(v)) && vars.iter().all(|v| x.val.p.vars().contains(v) || x.all.p.vars().contains(v)) && x.all.p.vars().iter().any(|v| used_vars.contains(v)) && w.asks.iter().all(|a| a.noun == x.set.noun)) { return false }
    // "12 of the 30 pupils": who asks for the 12 needs no 30; and of a film that ends at 8 how long it lasts is one more thing
    if w.parts.iter().any(|x| p.vars().iter().any(|v| x.all.p.vars().contains(v)) && x.val.p.vars().iter().any(|v| used_vars.contains(v))) { return false }
    if !all.is_empty() && all.iter().all(|x| x.2 == "last") && used.iter().any(|u| u.2 == "last") && w.asks.iter().all(|a| a.form == Form::Clock || w.spans.iter().any(|s| s.dur.as_ref() == Some(&a.val))) { return false }
    // The price for adults, when only children pay
    let folk = |v: &Val, vars: &[usize]| v.p.vars().iter().any(|x| vars.contains(x));
    let fare = |vars: &[usize]| w.lines.iter().any(|l| matches!(&l.key, Key::Price { kind, .. } if b.person(&kind.noun)) && l.lv.iter().any(|v| folk(v, vars)));
    if !all.is_empty() && all.iter().all(|x| x.2 == "price") && fare(&p.vars()) && fare(used_vars) { return false }
    // "Her mother gives her 8 euros. How much does she pay?": all of it, or 8 less of her own
    if verb == "pay" && w.flows.iter().any(|f| ["move", "gain", "earn"].contains(&f.event.as_str()) && f.to.iter().chain(&f.who).any(|x| who.contains(x)) && f.slots.iter().any(|s| s.2.noun == "money" && s.1.p.vars().iter().any(|v| p.vars().contains(v)))) { return true }
    // "30 of the 50 places are taken. 5 cars leave"
    if w.parts.iter().any(|x| ["taken", "free", "occupied", "empty", "full"].iter().any(|s| x.what.split(' ').any(|y| y == *s)) && x.all.p.vars().iter().chain(&x.val.p.vars()).any(|v| used_vars.contains(v))) && all.iter().any(|x| w.flows.iter().any(|f| f.verb == x.2 && ["leave", "arrive"].contains(&f.event.as_str()))) { return true }
    // "45 rooms are taken. 5 guests leave": and some rooms with them
    if w.parts.iter().any(|x| x.all.p.vars().iter().chain(&x.val.p.vars()).any(|v| used_vars.contains(v))) && all.iter().any(|x| b.person(&x.0.noun) && w.flows.iter().any(|f| f.verb == x.2 && ["leave", "arrive", "lose", "gain", "move"].contains(&f.event.as_str()))) { return true }
    let marked = |x: &(Kind, Vec<usize>, String)| !x.0.marks.is_empty() && used.iter().all(|u| !near(&u.0.noun, &x.0.noun) || !u.0.marks.is_empty() && u.0.marks != x.0.marks);
    // What somebody buys may well be for the hall that is asked about; what another person buys is his
    // (and what a shop sells may be the baker's); but who has read 60 pages takes none from the book
    let moves = |f: &crate::world::Flow| f.event != "need" && (f.event != "do" || w.asked_now);
    let person = |v: &[usize]| v.iter().all(|i| w.ents[*i].person);
    let place = !who.is_empty() && all.iter().any(|x| w.flows.iter().any(|f| f.verb == x.2 && f.who == x.1 && moves(f) && !(person(who) && person(&f.who) && !f.who.is_empty())));
    // What is poured into another bowl can come out of this bottle
    let place = place || w.asked_now && !person(who) && w.lines.iter().any(|l| l.changed && !l.fell && matches!(&l.key, Key::Stock { who: Some(h), .. } if !who.contains(h)) && l.lv.iter().any(|x| x.p.vars().iter().any(|v| p.vars().contains(v))));
    // Her brother sells 4 sheep: hers or his was not said
    let place = place || all.iter().any(|x| x.1.iter().any(|i| w.ents[*i].owner.is_some_and(|o| who.contains(&o))) && w.flows.iter().any(|f| f.verb == x.2 && f.who == x.1 && ["sell", "lose", "use"].contains(&f.event.as_str())));
    // "Tom has 5 boxes with 12 cards each. Ann sells 2 boxes": his or hers was not said either
    let place = place || state && all.iter().any(|x| used.iter().any(|u| u.0.noun == x.0.noun && u.2 == "rate") && w.flows.iter().any(|f| f.verb == x.2 && f.who == x.1 && ["sell", "lose", "use"].contains(&f.event.as_str())));
    let other = |x: &(Kind, Vec<usize>, String)| !who.is_empty() && !x.1.is_empty() && !x.1.iter().any(|i| who.contains(i)) && !place;
    let event = |x: &(Kind, Vec<usize>, String)| !state && !x.2.is_empty() && x.2 != "rate" && x.2 != *verb && used.iter().all(|u| u.2 != x.2) && w.flows.iter().any(|f| f.verb == *verb);
    // What was there before is no part of "how many did he sell"
    // But "150 were there, then 38" tells itself how many were sold
    let gap = p.vars().iter().any(|v| w.lines.iter().any(|l| matches!(l.key, Key::Stock { .. }) && l.told.iter().filter(|t| **t).count() > 1 && l.lv.iter().any(|x| x.p.vars().contains(v))));
    let before = |x: &(Kind, Vec<usize>, String)| !gap && !state && x.2.is_empty() && used.iter().any(|u| !u.2.is_empty() && u.2 != "price" && near(&u.0.noun, &x.0.noun) && (u.2 != "rate" || used.iter().any(|v| v.2 == *verb && w.rates.iter().any(|r| near(&r.per.noun, &v.0.noun) && near(&r.of.noun, &u.0.noun)))));
    // "A bag of 5 kg costs 11 dollars. How much do 3 bags cost?"
    if !all.is_empty() && all.iter().all(|x| x.2 == "rate") && w.asks.iter().all(|a| a.val.dims == dim("money")) && p.vars().iter().all(|v| !w.vars[*v].dims.is_empty()) && w.rates.iter().any(|r| p.vars().iter().any(|v| r.val.p.vars().contains(v)) && used.iter().any(|u| u.2 == "price") && w.lines.iter().any(|l| matches!(&l.key, Key::Price { kind, dims } if dims.is_empty() && kind.noun == r.per.noun) && l.lv.iter().any(|v| v.p.vars().iter().any(|v| used_vars.contains(v))))) { return false }
    // "Each book has 200 pages", and no word of pages elsewhere
    let rate = |x: &(Kind, Vec<usize>, String)| x.2 == "rate" && !(w.asked_now && w.asks.iter().any(|a| near(&a.noun, &x.0.noun))) && w.rates.iter().any(|r| r.per == x.0 && !r.of.noun.is_empty() && !w.asks.iter().any(|a| near(&a.noun, &r.of.noun)) && !used.iter().any(|u| near(&u.0.noun, &r.of.noun)) && !w.lines.iter().any(|l| matches!(&l.key, Key::Stock { kind, .. } if near(&kind.noun, &r.of.noun))) && !w.flows.iter().any(|f| f.slots.iter().any(|s| near(&s.2.noun, &r.of.noun))));
    if *first {
        // What came after the amount that was told is no part of the beginning; an amount told now, and something that was before it, is
        let flow = w.flows.iter().filter(|f| f.slots.iter().any(|s| s.1.p.vars().iter().any(|v| p.vars().contains(v)))).any(|f| !f.tags.is_empty());
        let now = w.lines.iter().any(|l| !l.past && l.lv.iter().any(|v| v.p.vars().iter().any(|v| used_vars.contains(v))));
        return after || flow && now && all.iter().any(|x| x.1.iter().any(|i| who.contains(i)));
    }
    all.is_empty() || all.iter().any(linked) && !all.iter().any(|x| marked(x) || other(x) || event(x) || before(x) || rate(x))
}
pub(crate) fn text(w: &World, a: &Ask, r: &Rat) -> Option<String> {
    Some(match &a.form {
        Form::Percent => format!("{} percent", say::number(&(r * &int(100)))),
        Form::Fraction => r.to_string(),
        Form::Clock => { if !r.is_int() { return None } if w.spans.iter().any(|s| !s.sure && !s.at.is_empty()) { say::hour(r.to_i64()?) } else { say::clock(r.to_i64()?, true) } }
        Form::Mean if a.val.dims.is_empty() && !a.noun.is_empty() => format!("{} {}", say::number(r), crate::refer::show(&Kind { noun: a.noun.clone(), marks: vec![] }, !r.is_one())),
        Form::Age => say::amount(r, &a.val.dims, None, ""),
        _ => {
            let seen = w.units.iter().filter(|u| u.dims == a.val.dims && !u.dims.contains_key("money") && !u.dims.contains_key("time")).max_by(|a, b| a.size.cmp(&b.size));
            let small = w.units.iter().filter(|u| u.dims == a.val.dims && !u.dims.contains_key("money") && !u.dims.contains_key("time")).find(|u| (r / &u.size).is_int());
            // A way at so many km/h is told in km; 0.3 m of a ribbon of 180 cm in cm
            let way = (a.val.dims == dim("len") && small.is_none()).then(|| w.units.iter().any(|u| u.name == "km/h")).filter(|x| *x).and_then(|_| crate::words::book().unit("km").first());
            // Six men need five days, so four need 7.5 days: a day of work has no 24 hours
            let times: Vec<&crate::words::Unit> = w.units.iter().filter(|u| u.dims == dim("time")).collect();
            let long = a.val.dims == dim("time") && *r > int(1440) && !times.is_empty() && times.iter().all(|u| u.size >= int(1440));
            // Told in weeks: in weeks, if there are so many whole ones
            let day = long.then(|| times.iter().copied().filter(|u| (r / &u.size).is_int()).max_by(|a, b| a.size.cmp(&b.size)).or(crate::words::book().unit("day").first())).flatten();
            let u = a.unit.as_ref().or(day).or(small).or(way).or(seen);
            let n = say::amount(r, &a.val.dims, u, &w.money);
            let k = Kind { noun: a.noun.clone(), marks: vec![] };
            // "7 cakes", though cake can also be weighed
            let name = |k: &Kind| if r.is_one() { k.noun.clone() } else { crate::refer::many_of(&k.noun) };
            let n = if a.val.dims.is_empty() && !a.noun.is_empty() { format!("{n} {}", name(&k)) } else { n };
            // "4 nuts each, 5 nuts left over"
            let is = |v: &Val| w.eqs.iter().any(|e| { let x = e.p.vars(); x.len() == 2 && [&a.val, v].iter().all(|y| y.p.vars().len() == 1 && x.contains(&y.p.vars()[0])) });
            let twin = w.asks.iter().filter(|x| x.noun == a.noun && x.val.dims == a.val.dims).count() > 1;
            if !twin { n } else if w.packs.iter().any(|p| is(&p.rest)) { format!("{n} left over") } else if w.packs.iter().any(|p| is(&p.per)) { format!("{n} each") } else { n }
        }
    })
}
pub fn judge(world: &World) -> Verdict {
    let mut w = world.clone();
    settle(&mut w);
    // "He weighs 34 kg with his bag", and what the bag weighs was told too
    let b = crate::words::book();
    for (p, noun, verb) in &w.named {
        // "A discount on shoes" says nothing about the coat
        if p == "off" && !b.flag(noun, "when") && !b.person(noun) && w.lines.iter().any(|l| matches!(l.key, Key::Price { .. })) && !w.lines.iter().any(|l| matches!(&l.key, Key::Price { kind, .. } if b.is_a(&kind.noun, noun) || b.is_a(noun, &kind.noun))) { return Verdict::Open(format!("what the discount for \"{noun}\" changes was not said")) }
        // "The shop is in a sale", and by how much was not said; money paid with a card may or may not be counted in what she has
        if (p == "in" || p == "on") && noun == "sale" && w.asks.iter().any(|a| a.val.dims == dim("money")) && w.extra.is_empty() && !w.lines.iter().any(|l| l.changed && matches!(l.key, Key::Price { .. })) { return Verdict::Open("what the sale takes off was not said".into()) }
        if p == "with" && ["card", "credit card", "debit card", "phone"].contains(&noun.as_str()) && w.quest.1 == "have" && w.asks.iter().any(|a| a.val.dims == dim("money")) { return Verdict::Open("whether the money on the card is counted in was not said".into()) }
        if !["with", "in", "without", "on"].contains(&p.as_str()) || !["weigh", "be", "cost", "measure", "have"].contains(&verb.as_str()) { continue }
        let own = |l: &Line| l.told[0] && match &l.key { Key::Attr { of, .. } => w.ents[*of].noun == *noun, Key::Price { kind, .. } => kind.noun == *noun && p != "in" && p != "on", _ => false };
        if w.lines.iter().any(own) { return Verdict::Open(format!("whether \"{p} {noun}\" is counted in was not said")) }
    }
    // "He has a coupon": worth how much?
    if w.asks.iter().any(|a| a.val.dims == dim("money")) {
        if let Some(k) = w.lines.iter().find_map(|l| match &l.key { Key::Stock { who: Some(_), kind } if ["coupon", "voucher", "gift card", "discount card", "loyalty card"].iter().any(|n| kind.noun == *n || kind.marks.iter().any(|m| format!("{m} {}", kind.noun) == *n)) => Some(kind), _ => None }) {
            if !w.asks.iter().any(|a| a.noun == k.noun) && !w.lines.iter().any(|l| matches!(&l.key, Key::Price { kind, .. } if kind.noun == k.noun)) && !w.flows.iter().any(|f| f.slots.iter().any(|s| s.2.noun == k.noun)) { return Verdict::Open(format!("what the {} takes off was not said", crate::refer::show(k, false))) }
        }
    }
    if w.kept.as_ref().is_some_and(|k| !k.2) { return Verdict::Open("what becomes of those that are not kept was not said".into()) }
    if w.net && w.extra.is_empty() && w.asks.iter().any(|a| a.val.dims == dim("money")) { return Verdict::Open("how much the tax is was not said".into()) }
    let polys: Vec<Poly> = w.eqs.iter().map(|e| e.p.clone()).collect();
    if polys.len() > crate::solve::MOST { return Verdict::Open("this story is too long".into()) }
    let s = match solve(&polys, &w.wholes) {
        Ok(s) => s,
        Err(used) => return Verdict::Clash(format!("the numbers contradict each other: {}", say::steps(&w, used).join("; "))),
    };
    if let Some(b) = check(&w, &s) { return Verdict::Clash(b) }
    let mut found = Found { text: vec![], values: vec![], steps: vec![], assumed: vec![], loose: vec![] };
    let mut used: Used = 0;
    // The wheels of the cars beside one that lies there, or a spare one for each: which of them are asked is open
    for a in w.asks.iter().filter(|a| a.val.dims.is_empty() && !a.noun.is_empty()) {
        for l in &w.lines { if let Key::Stock { kind, .. } = &l.key {
            let Some(n) = b.fact(&kind.noun, &format!("{}s", a.noun)).and_then(|n| Rat::parse(&n)) else { continue };
            let beside = w.lines.iter().any(|l| matches!(&l.key, Key::Stock { kind: k, .. } if k.noun == a.noun));
            let spare = w.rates.iter().any(|r| r.of.noun == a.noun && r.per.noun == kind.noun && s.value(&r.val.p).is_none_or(|v| v.0 != n));
            if beside || spare { return Verdict::Open(format!("whether the {} of the {} are counted too was not said", crate::refer::many_of(&a.noun), crate::refer::many_of(&kind.noun))) }
        } }
    }
    if w.asks.is_empty() { return Verdict::Open("nothing is asked".into()) }
    if w.rises.iter().any(|r| !r.3) { return Verdict::Open("how something changes with time was told and has no part in the answer".into()) }
    for a in &w.asks {
        if let Form::Which(all, least) = &a.form {
            let mut v = vec![];
            for (n, x) in all { let Some((r, u)) = s.value(&x.p) else { return Verdict::Open(format!("how large {n} is was not said")) }; used |= u; v.push((r, n.clone())) }
            v.sort();
            if !least { v.reverse() }
            if v[0].0 == v[1].0 { return Verdict::Clash("two of them are equal".into()) }
            found.text.push(v[0].1.clone());
            found.values.push(v[0].0.clone());
            continue;
        }
        let Some((r, u)) = s.value(&a.val.p) else {
            let (left, _) = s.reduce(&a.val.p);
            let what = left.vars().iter().map(|v| w.vars[*v].name.clone()).filter(|n| n != ASKED).collect::<Vec<_>>().join(", ");
            return Verdict::Open(if what.is_empty() { "the story does not say enough for this".into() } else { format!("the story does not say this: {what}") });
        };
        used |= u;
        // So many hours of work are more days than they are hours by the clock
        if a.val.dims == dim("time") && a.unit.as_ref().is_some_and(|u| u.size >= int(1440)) && !w.paces.is_empty() && w.paces.iter().all(|p| p.1 < int(1440)) { return Verdict::Open("how many hours of this a day has was not said".into()) }
        if a.val.dims.is_empty() && a.form == Form::Number && !a.noun.is_empty() && !r.is_int() { return Verdict::Clash(format!("the answer would be {}, and that is no whole number", say::number(&r))) }
        if r.is_neg() && a.val.dims != dim("temp") && a.form != Form::Clock { return Verdict::Clash("the answer would be less than nothing".into()) }
        // Who needs 4.8 days has begun the fifth: which of the two is wanted is not said
        if a.unit.as_ref().is_some_and(|u| ["day", "week", "month"].contains(&u.name.as_str()) && !(&r / &u.size).is_int()) { return Verdict::Open("that ends in the middle of a day, and whether this day counts was not said".into()) }
        let Some(t) = text(&w, a, &r) else { return Verdict::Clash("this is no time of day".into()) };
        if a.form == Form::Clock && w.spans.iter().any(|s| !s.sure && !s.at.is_empty()) { found.assumed.push("Morning or evening was not said; only the hour can be told.".into()) }
        found.text.push(t);
        found.values.push(r);
    }
    let mut in_use: Vec<usize> = w.eqs.iter().enumerate().filter(|(i, _)| used >> i & 1 == 1).flat_map(|(_, e)| e.p.vars()).collect();
    in_use.sort_unstable();
    in_use.dedup();
    if w.supposed.is_some_and(|(a, b)| (a..b).all(|i| used >> i & 1 == 0)) { return Verdict::Open("what the part with \"if\" changes was not said".into()) }
    let mut places_used: Vec<_> = in_use.iter().flat_map(|v| places(&w, *v)).collect();
    for f in w.flows.iter().filter(|f| f.slots.iter().any(|s| s.1.p.vars().iter().any(|v| in_use.contains(v)))) { places_used.extend(f.slots.iter().map(|s| (s.2.clone(), f.who.clone(), f.verb.clone()))) }
    // Told later than this, or the same amount once more
    let after = |i: usize| w.eqs.iter().enumerate().any(|(k, e)| used >> k & 1 == 1 && matches!((&e.from, &w.eqs[i].from), (From::Said(a), From::Said(b)) if a > b));
    let again = |p: &Poly| !p.vars().iter().any(|v| places(&w, *v).iter().any(|x| w.flows.iter().any(|f| f.verb == x.2) && places_used.iter().any(|u| u.2 == x.2))) && matches!(p.vars().as_slice(), [v] if !w.vars[*v].dims.is_empty()) && p.0.get(&vec![]).is_some_and(|c| w.eqs.iter().enumerate().any(|(k, e)| used >> k & 1 == 1 && e.p.0.values().any(|x| x.abs() == c.abs())));
    // "2 birds leave the roof and 2 birds come to the tree": who asks for the roof needs only the first
    let moved = |p: &Poly, n: &str| p.vars().iter().any(|v| w.flows.iter().any(|f| f.event == n && f.slots.iter().any(|s| s.1.p.vars().contains(v))));
    let pair = |e: &Eq| w.eqs.iter().enumerate().any(|(k, x)| used >> k & 1 == 1 && x.from == e.from && x.p.0.get(&vec![]) == e.p.0.get(&vec![]) && (moved(&x.p, "leave") && moved(&e.p, "arrive") || moved(&x.p, "arrive") && moved(&e.p, "leave")));
    // "230 of them walk, 95 cycle and the others come by bus. How many do not walk?": one sentence tells all the parts, and not
    // each of them is needed. Two parts alone may overlap: "5 are empty and 3 are broken"
    let beside = |e: &Eq| matches!(e.p.vars().as_slice(), [v] if w.parts.iter().any(|a| a.val.p.vars() == [*v] && w.parts.iter().filter(|b| b.set == a.set).count() > 2
        && w.parts.iter().any(|b| b.set == a.set && b.what != a.what && w.eqs.iter().enumerate().any(|(k, x)| used >> k & 1 == 1 && x.from == e.from && x.p.vars() == b.val.p.vars()))));
    for (i, e) in w.eqs.iter().enumerate() {
        let inside = used >> i & 1 == 1;
        match &e.from {
            From::Assumed(a) if inside && !found.assumed.contains(a) => found.assumed.push(a.clone()),
            From::Said(_) if !inside => {
                let n = say::steps(&w, 1 << i).join("");
                if n.is_empty() || n.contains(ASKED) { continue }
                if stray(&w, &e.p, &places_used, &in_use, after(i)) && !again(&e.p) && !pair(e) && !beside(e) { return Verdict::Open(format!("this was told and has no part in the answer: {n}")) }
                // How many were bought is told by the way when they were paid for together
                let paid = |f: &Flow| f.slots.iter().any(|s| s.0 == "goods" && s.1.p.vars().iter().any(|v| e.p.vars().contains(v))) && f.slots.iter().any(|s| s.0 == "bill" && s.1.p.vars().iter().any(|v| in_use.contains(v)));
                if !w.flows.iter().any(paid) { found.loose.push(n) }
            }
            _ => {}
        }
    }
    found.steps = say::steps(&w, used);
    for x in &w.wholes { if w.asks.iter().any(|a| a.form == Form::Number) { let n = &w.vars[x.q].name; found.steps.push(format!("only whole ones count{}", if x.up { format!(", and enough of them ({n})") } else { format!(" ({n})") })) } }
    Verdict::Fixed(found)
}
