//! The events of `data/events`: which slots there are, which stocks change, and which slots belong together.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::solve::Whole;
use crate::words::{dim, join, Frame};
use crate::world::*;
use quod_num::Rat;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Default)]
pub struct Event {
    /// A name and what can stand there
    pub slots: Vec<(String, String)>,
    /// Who, what, whether it grows, and whose it can be
    pub stocks: Vec<(String, String, bool, String)>,
    /// a = b * c
    pub rules: Vec<(String, String, String)>,
}
pub fn events() -> &'static HashMap<String, Event> {
    static E: OnceLock<HashMap<String, Event>> = OnceLock::new();
    E.get_or_init(|| {
        let mut all: HashMap<String, Event> = HashMap::new();
        let mut now = String::new();
        for l in include_str!(concat!(env!("OUT_DIR"), "/events.txt")).lines() {
            let w: Vec<&str> = l.split_whitespace().collect();
            if w[0] == "event" { now = w[1].into() }
            let e = all.entry(now.clone()).or_default();
            match w[0] {
                "event" => {}
                "slot" => e.slots.push((w[1].into(), w[2].into())),
                "stock" => e.stocks.push((w[1].into(), w[2].into(), w[3] == "+", w[4].into())),
                "rule" => e.rules.push((w[1].into(), w[3].into(), w[5].into())),
                x => panic!("no line of an event begins with {x}"),
            }
        }
        all
    })
}
enum Fill { Who(Vec<usize>), Amount(Q) }
fn coin() -> Kind {
    Kind { noun: "money".into(), marks: vec![] }
}
impl Reader<'_> {
    /// Which stock an event takes from or adds to
    fn target(&mut self, who: &[usize], q: &Q, rule: &str) -> R<Option<usize>> {
        let d = q.v.dims.clone();
        if who.len() > 1 { return no("whose stock changes is open") }
        if let Some(w) = who.first() { if let Some(i) = self.stock(Some(*w), &q.kind, &d)? { return Ok(Some(i)) } }
        if rule == "any" {
            let all: Vec<usize> = self.stocks(None, &q.kind, Some(&d));
            // The things of a person are taken by others only if they belong to him: "Tom has 12, Ann eats 5" is open
            let may = |i: &usize| match (&self.w.lines[*i].key, who.first()) {
                (Key::Stock { who: Some(h), .. }, Some(w)) => {
                    let (h, w) = (&self.w.ents[*h], (*w, &self.w.ents[*w]));
                    !h.person || !w.1.person || matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if w.1.owner == Some(*h))
                }
                _ => true,
            };
            let fits: Vec<usize> = all.iter().copied().filter(may).collect();
            // "Oma bakes 24 cookies. Uwe eats 5.": from hers, if there are no others
            if let ([], [i], "use") = (fits.as_slice(), all.as_slice(), self.beside_event()) {
                self.w.guests.push(*i);
                let n = self.line_name(*i);
                self.w.note(format!("taken from the {n}: there are no others"));
                return Ok(Some(*i));
            }
            if fits.len() != all.len() { return open("whose they are was not said") }
            if !fits.is_empty() { let k = self.pick(fits.len()); return Ok(Some(fits[k])) }
            if self.w.lines.iter().any(|l| matches!(&l.key, Key::Stock { kind, .. } if self.covers(kind, &q.kind) || kind.noun == q.kind.noun)) { return no(format!("which {} this is about is open", show(&q.kind, true))) }
        }
        // "4 boxes with 25 nails each", and then some of the nails go: so many were there
        if rule != "fresh" {
            let all: Vec<Rate> = self.w.rates.iter().filter(|r| self.covers(&q.kind, &r.of) && r.val.dims == d && !r.of.noun.is_empty()).cloned().collect();
            // "buys 5 packs of 30 sheets": the packs that came, if nothing is known of others
            let count = |r: &mut Self, k: &Kind| {
                let v: Vec<Val> = r.w.flows.iter().filter(|f| !f.habit).flat_map(|f| f.slots.iter().filter(|s| s.0 == "goods" && r.covers(k, &s.2) && s.1.dims.is_empty()).map(|s| s.1.clone())).collect();
                let told = r.stocks(None, k, None).iter().any(|i| r.w.lines[*i].told.contains(&true));
                match v.as_slice() { [v] if !told => Some(v.clone()), [] => r.count(k), _ if told => None, _ => None }
            };
            if let [r] = all.as_slice() { if let Some(n) = count(self, &r.per) {
                let owner = self.stocks(None, &r.per, None).first().and_then(|i| match &self.w.lines[*i].key { Key::Stock { who, .. } => *who, _ => None });
                if owner.is_some_and(|o| who.first().is_some_and(|w| *w != o && self.w.ents[*w].person && self.w.ents[o].person)) { return open("whose they are was not said") }
                let i = self.start(owner, &q.kind, &d);
                self.w.lines[i].lv = vec![r.val.mul(&n)];
                return Ok(Some(i));
            } }
        }
        let i = self.start(who.first().copied(), &q.kind, &d);
        self.w.lines[i].fresh = rule == "fresh";
        if rule == "fresh" {
            let n = self.line_name(i);
            let v = self.level(i, false);
            self.assume(&v, &Val::of(int(0), d), &format!("There were none of the {n} before."))?;
        }
        Ok(Some(i))
    }
    fn beside_event(&self) -> &str {
        match &self.beside { Beside::Flow(_, e) => e, _ => "" }
    }
    pub fn happen(&mut self, f: &Frame, slots: &[(String, Np)], pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let Some(e) = events().get(&f.event) else { return no("this event is not known") };
        self.beside = Beside::Flow(c.verb.clone(), f.event.clone());
        let mut got: Vec<(String, Fill)> = vec![];
        self.days = t.tags.iter().filter(|x| self.b.flag(x, "when") || self.says(x, "when")).cloned().collect();
        let mut asked = false;
        let mut times: Option<Val> = None;
        let mut per: Option<Rat> = t.per.clone();
        let mut order: Vec<&(String, Np)> = slots.iter().collect();
        order.sort_by_key(|s| e.slots.iter().position(|x| x.0 == s.0));
        // "He gave 1 back": to whoever gave them
        let back;
        let slots = if f.event == "move" && c.wh == Wh::No && !slots.iter().any(|s| s.0 == "to") {
            let w = match slots.iter().find(|s| s.0 == "who") { Some((_, n)) => self.who(Some(n))?, None => return no("to whom was not said") };
            // "gives her friend 3 pens and a book": to the same
            let same = self.w.flows.last().filter(|f| c.short && f.verb == c.verb && f.who == w && f.to.len() == 1).map(|f| f.to.clone());
            let from: Vec<Vec<usize>> = if let Some(x) = &same { vec![x.clone()] } else { self.w.flows.iter().filter(|f| f.to == w && !f.who.is_empty()).map(|f| f.who.clone()).collect() };
            // "The library lent 34 books": to whom does not matter, if nobody is there who could have got them
            let free = same.is_none() && !c.verb.ends_with(" back") && !c.advs.iter().any(|a| self.says(a, "back")) && slots.iter().find(|s| s.0 == "goods").is_some_and(|s| !asks(&s.1)) && !(0..self.w.ents.len()).any(|e| self.w.ents[e].person && !w.contains(&e));
            if free { back = vec![]; slots } else {
            if same.is_none() && !c.verb.ends_with(" back") || from.is_empty() || from.iter().any(|x| *x != from[0]) || from[0].len() != 1 { return no("to whom was not said") }
            back = from[0].clone();
            slots }
        } else { back = vec![]; slots };
        if t.joint && !slots.iter().any(|s| asks(&s.1)) { return no("who does that together was not understood") }
        // "gives 3 apples each to two friends"
        let mut to_all = None;
        if let (Some((_, to)), true) = (slots.iter().find(|s| s.0 == "to"), t.each || slots.iter().any(|s| s.0 == "goods" && s.1.per == Per::Each)) { if let (Amt::Num(x), true, true) = (&to.amt, !to.noun.is_empty() && to.of.is_none() && to.more == 0, c.wh == Wh::No) { to_all = Some(x.clone()); t.each = false } }
        // "gives 4 friends 3 sweets": three to each, or three in all?
        if f.event == "move" && to_all.is_none() && c.wh == Wh::No {
            let some = slots.iter().any(|s| s.0 == "to" && matches!(&s.1.amt, Amt::Num(x) if !x.is_one()));
            if some && !t.all && !t.joint { return no("whether each of them gets so many or all together is open") }
        }
        for (name, n) in order {
            if let (Some(x), "to") = (&to_all, name.as_str()) { self.w.heard.push(x.clone()); times = Some(Val::num(x.clone())); continue }
            let Some((_, kind)) = e.slots.iter().find(|x| x.0 == *name) else { return no("this slot is not known") };
            if kind == "holder" {
                let each = t.each && name == "who" || n.per == Per::Each || n.det == "each" || n.det == "every";
                let inner = if n.det == "each" && n.noun.is_empty() { n.of.as_deref().unwrap_or(n) } else { n };
                if asks(inner) { return no("who is asked was not understood") }
                // "each of them": of those among whom it was shared
                let those = self.w.packs.iter().map(|p| p.into.clone()).filter(|k| self.b.person(&k.noun)).collect::<Vec<_>>();
                let them = Np { noun: those.first().map(|k| k.noun.clone()).unwrap_or_default(), marks: those.first().map(|k| k.marks.clone()).unwrap_or_default(), det: "each".into(), known: true, ..Np::default() };
                let inner = if each && c.wh != Wh::No && ["them", "they"].contains(&inner.pron.as_str()) && those.len() == 1 && self.w.packs.len() == 1 { &them } else { inner };
                if each && name == "who" && matches!(inner.amt, Amt::No) && c.wh != Wh::No && inner.pron.is_empty() { return self.each_gets(inner, slots, pps, t) }
                if each && !inner.pron.is_empty() || each && !inner.name.is_empty() { return no("each of whom was not understood") }
                if each {
                    // "gives 2 crayons to each of her 25 pupils"
                    let q = self.set_of(&Np { det: "the".into(), many: true, ..inner.clone() })?;
                    times = Some(q.v);
                    if name == "who" { let e = self.sort(&q.kind); self.w.ents[e].many = true; got.push((name.clone(), Fill::Who(vec![e]))) }
                    continue;
                }
                let w = if name == "who" { self.who(Some(n))? } else { self.ents(n)? };
                if name != "who" && w == self.subject { return no("nobody takes from himself") }
                got.push((name.clone(), Fill::Who(w)));
                continue;
            }
            let mut n = n.clone();
            let p = std::mem::take(&mut n.per);
            if name == "price" || name == "bill" {
                let q = self.cash(&n)?;
                if q.v.dims != dim("money") || n.more != 0 { return no("a price is an amount of money") }
                let v = match self.per_unit(&p)? { Some((x, d)) => { let v = q.v.times(&x.recip()); Val { dims: join(&v.dims, &d, -1), ..v } } None => { if let Per::Of(_) = p { return no("what the price is for was not understood") } q.v } };
                got.push((name.clone(), Fill::Amount(Q { v, kind: q.kind })));
                continue;
            }
            match &p {
                Per::No => {}
                Per::Each if to_all.is_some() => {}
                Per::Each => {
                    let Some((_, w)) = slots.iter().find(|s| s.0 == "who") else { return no("each of whom?") };
                    let Amt::Num(x) = &w.amt else { return no("each of whom?") };
                    times = Some(Val::num(x.clone()))
                }
                Per::Of(k) if !asks(&n) && k.amt == Amt::No && ["gain", "earn"].contains(&f.event.as_str()) && t.plain() => {
                    // "12 euros for each lawn"
                    if let Some((_, w)) = slots.iter().find(|s| s.0 == "who") { self.who(Some(w))?; }
                    let k = self.kind(k)?;
                    let q = self.qty(&n)?;
                    self.silent(pps, t)?;
                    if c.wh != Wh::No { return no("what is asked here was not understood") }
                    self.w.kind = Some(k.clone());
                    return self.rate(q.kind, k, q.v);
                }
                p => match self.per_unit(p)? {
                    Some((x, d)) if d == dim("time") => per = Some(x),
                    Some((x, d)) if d == dim("len") && f.event == "use" && t.plain() && c.wh == Wh::No && c.modal.is_empty() => {
                        // "uses 6 litres for every 100 km"
                        let w = match slots.iter().find(|s| s.0 == "who") { Some((_, w)) => self.who(Some(w))?, None => vec![] };
                        if let Per::Of(x) = p { self.hear(x) }
                        self.hear(&n);
                        let q = self.qty(&n)?;
                        self.silent(pps, t)?;
                        self.w.kind = Some(q.kind.clone());
                        self.w.note(format!("{}: {} for {}", self.calls(&w), self.much(&q.v, &q.kind), self.number(&Val::of(x.clone(), d.clone()))));
                        let r = Val { dims: join(&q.v.dims, &d, -1), ..q.v.times(&x.recip()) };
                        self.w.flows.push(Flow { event: f.event.clone(), verb: c.verb.clone(), who: w, slots: vec![("goods".into(), r, q.kind)], tags: vec![], habit: true, to: vec![], clock: None });
                        return Ok(());
                    }
                    _ => return no("what this amount is for was not understood"),
                },
            }
            if asks(&n) {
                asked = true;
                if kind == "money" && n.noun.is_empty() && n.amt == Amt::Ask { n.noun = "money".into(); n.many = false }
                // "How many did I buy?" after an amount of money: what has a price
                if (f.event == "buy" || f.event == "sell") && n.noun.is_empty() && n.amt == Amt::Ask && self.w.kind.as_ref().is_none_or(|k| k.noun == "money") {
                    let k: Vec<Kind> = self.w.lines.iter().filter_map(|l| match &l.key { Key::Price { kind, .. } => Some(kind.clone()), _ => None }).collect();
                    if let [k] = k.as_slice() { self.w.kind = Some(k.clone()) }
                }
                if n.noun.is_empty() && n.amt == Amt::Ask && self.w.kind.is_none() { return no("how much of what?") }
                if n.more != 0 { return no("how many more was not understood") }
            }
            let moving = f.event == "leave" || f.event == "arrive";
            if moving && !asked && !matches!(&n.amt, Amt::Num(_) | Amt::Some | Amt::Part(_)) && !matches!(&n.amt, Amt::Unit(_, u) if u.dims == dim("vol") || u.dims == dim("mass")) && n.det != "a" { return no("how many was not said") }
            let q = self.qty(&n)?;
            let money = q.v.dims == dim("money");
            if kind == "money" && !money { return no(format!("\"{}\" goes with an amount of money here", c.verb)) }
            if money && ["buy", "sell", "make", "leave", "arrive", "use"].contains(&f.event.as_str()) || q.v.dims == dim("time") { return no(format!("\"{}\" with this amount was not understood", c.verb)) }
            if self.w.kind.is_none() && q.kind.noun.is_empty() { return no("how many of what was not said") }
            self.extras(&n, &q)?;
            got.push((name.clone(), Fill::Amount(q)));
        }
        if !back.is_empty() { got.push(("to".into(), Fill::Who(back))) }
        let who_of = |s: &str| got.iter().find_map(|x| match &x.1 { Fill::Who(w) if x.0 == s => Some(w.clone()), _ => None });
        let amount = |s: &str| got.iter().find_map(|x| match &x.1 { Fill::Amount(q) if x.0 == s => Some(q.clone()), _ => None });
        let Some(mut goods) = amount("goods") else { return no(format!("what \"{}\" is about was not said", c.verb)) };
        let who = who_of("who").unwrap_or_default();
        // "pays 20 euros and gets 8 back": that much less was paid
        if ["gain", "earn"].contains(&f.event.as_str()) && goods.v.dims == dim("money") && c.advs.iter().any(|a| self.says(a, "back")) && self.w.flows.iter().any(|x| ["spend", "buy"].contains(&x.event.as_str())) { return no("what the money back is for was not understood") }
        if let (true, "use", Some(i)) = (asked, f.event.as_str(), pps.iter().position(|p| ["for", "on", "in"].contains(&p.prep.as_str()) && matches!(&p.np.amt, Amt::Unit(_, u) if u.dims == dim("len")))) {
            let d = self.qty(&pps.remove(i).np)?.v;
            self.silent(pps, t)?;
            return self.at_rate(&who, &goods, &d);
        }
        // "How many loaves can the baker make from 4 kg"
        if let (true, "make", "can", Some(i)) = (asked, f.event.as_str(), c.modal.as_str(), pps.iter().position(|p| ["from", "with"].contains(&p.prep.as_str()) && matches!(p.np.amt, Amt::Unit(..)))) {
            let g = pps.remove(i).np;
            self.silent(pps, t)?;
            let q = self.qty(&g)?;
            let v = self.boxes(&goods.kind, Some(Q { kind: if g.noun.is_empty() && g.of.is_none() { Kind::default() } else { q.kind }, v: q.v }), false)?;
            self.w.note(format!("the question: for how many {} it is enough", show(&goods.kind, true)));
            return self.equal(&goods.v, &v);
        }
        self.silent(pps, t)?;
        self.w.heard.extend(t.clock.iter().map(|c| int(c.1)));
        t.tags.extend(t.clock.drain(..).map(|c| c.1.to_string()));
        if asked {
            if times.is_some() { return no("each of them was not understood here") }
            return self.happened(f, &who, &goods, t, per, amount("price"), amount("bill"));
        }
        if c.wh != Wh::No { return no("what is asked here was not understood") }
        if let Some(n) = &times { goods.v = goods.v.mul(n) }
        let name = if who.is_empty() { String::new() } else { format!("{}: ", self.calls(&who)) };
        self.w.kind = Some(goods.kind.clone());
        let trades = f.event == "buy" || f.event == "sell";
        if (per.is_some() || t.dur.is_some()) && trades { return no("a time has no place here") }
        goods.v = self.told_var(&format!("{} ({}{})", show(&goods.kind, true), name.replace(": ", ", "), c.verb), &goods.v)?;
        let habit = |v: Val, k: &Kind, tags: &[String]| Flow { event: f.event.clone(), verb: c.verb.clone(), who: who.clone(), slots: vec![("goods".into(), v, k.clone())], tags: tags.to_vec(), habit: true, to: vec![], clock: None };
        if let Some(p) = per {
            // So much in every hour
            let r = Val { dims: join(&goods.v.dims, &dim("time"), -1), ..goods.v.times(&p.recip()) };
            self.w.note(format!("{name}{} {} in {}", c.verb, self.much(&goods.v, &goods.kind), crate::say::amount(&p, &dim("time"), None, "")));
            self.w.flows.push(habit(r.clone(), &goods.kind, &t.tags));
            let Some(d) = &t.dur else { return Ok(()) };
            goods.v = r.mul(d);
        } else if let Some(d) = &t.dur {
            // So much in so long: also the rate, if it goes on like that
            let r = self.w.var(&format!("{} in one minute", show(&goods.kind, true)), &join(&goods.v.dims, &dim("time"), -1), false);
            self.assume(&r.mul(d), &goods.v, "It goes on at the same rate.")?;
            self.w.flows.push(habit(r, &goods.kind, &[]));
        }
        self.w.last = Some((goods.v.clone(), goods.kind.clone(), format!("{}~{}", c.verb, f.event)));
        let mut slots = vec![("goods".to_string(), goods.v.clone(), goods.kind.clone())];
        // What somebody paid for a thing is not what he gets for it
        let resold = trades && self.w.flows.iter().any(|x| ["buy", "sell"].contains(&x.event.as_str()) && x.event != f.event && x.slots.iter().any(|s| self.covers(&s.2, &goods.kind) || self.covers(&goods.kind, &s.2)));
        for (a, b, _) in &e.rules {
            let bill = match (amount(a), amount(b)) {
                (Some(mut x), None) => {
                    x.v = self.told_var(&format!("the money for {} {}", show(&goods.kind, true), if who.is_empty() { String::new() } else { format!("({})", self.calls(&who)) }), &x.v)?;
                    // "3 mugs for 12 euros" also tells what one costs
                    if !resold && (goods.v.p.constant().is_some() || !goods.kind.noun.is_empty()) { let v = self.worth_of(&goods)?; if self.told_price(&goods) { self.w.eqs_known(String::new()) } else { self.w.equal(&v, &x.v, From::Rule); } }
                    x.v
                }
                (None, Some(p)) => p.v.mul(&goods.v),
                (None, None) if resold => self.unknown(&format!("the money for the {}", show(&goods.kind, true)), &dim("money")),
                (None, None) => self.worth_of(&goods)?,
                _ => return no("a price of one and of all together was not understood"),
            };
            if bill.dims != dim("money") { return no("the price is for something else") }
            slots.push((a.clone(), bill, coin()));
        }
        let cost = slots.get(1).map_or(String::new(), |s| format!(", for {}", if s.1.p.constant().is_some() { self.number(&s.1) } else { "the price of one times the number".into() }));
        self.w.note(format!("{name}{} {}{cost}", c.verb, self.much(&goods.v, &goods.kind)));
        match c.modal.as_str() {
            "" => {}
            "can" if f.event == "make" => {}
            "want" | "must" if trades => { self.w.wants.push((who, goods.kind, goods.v)); return Ok(()) }
            m => return no(format!("whether this happens is open (\"{m}\")")),
        }
        for (w, g, up, rule) in &e.stocks {
            let Some(s) = slots.iter().find(|s| s.0 == *g).cloned() else { continue };
            let named = who_of(w);
            // Where they come from or go to matters only if it was said
            if named.is_none() && (w == "to" || w == "from") && rule == "own" { continue }
            let h = named.unwrap_or_default();
            if h.is_empty() && rule != "any" || h.len() > 1 { continue }
            let q = Q { v: s.1, kind: s.2 };
            // Money is kept for those who are said to have some
            if g == "bill" && self.stocks(Some(&h), &q.kind, None).is_empty() { continue }
            if let Some(i) = self.target(&h, &q, rule)? { self.change(i, &q.v, *up, t)? }
        }
        self.w.flowed = self.w.now;
        self.w.flows.push(Flow { event: f.event.clone(), verb: c.verb.clone(), who, slots, tags: t.tags.clone(), habit: false, to: who_of("to").unwrap_or_default(), clock: self.w.clock });
        Ok(())
    }
    /// "How many does each friend get": from a share or from what is in each
    fn each_gets(&mut self, n: &Np, slots: &[(String, Np)], pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let b = self.kind(&Np { of: None, ..n.clone() })?;
        let Some((_, o)) = slots.iter().find(|s| s.0 != "who") else { return no("what each gets was not said") };
        self.silent(pps, t)?;
        if !t.plain() || o.more != 0 { return no("what each gets was not understood") }
        let mut o = o.clone();
        if bare(&o) { if let [p] = self.w.packs.as_slice() { o.noun = p.of.noun.clone(); o.marks = p.of.marks.clone() } }
        let q = self.qty(&o)?;
        let hit = self.w.packs.iter().find(|p| (self.covers(&b, &p.into) || self.b.person(&p.into.noun) && self.b.person(&b.noun)) && self.covers(&q.kind, &p.of) && p.total.dims == q.v.dims).map(|p| p.per.clone());
        let v = match hit { Some(v) => v, None => match self.per_each(&q.kind, &b, &q.v.dims)? { Some(v) => v, None => return open("what is shared or among how many was not said") } };
        self.w.note(format!("the question: how many {} for each {}", show(&q.kind, true), show(&b, false)));
        self.equal(&q.v, &v)
    }
    /// A question about an event: the amounts of all events of this kind, or what happened between two told stocks
    #[allow(clippy::too_many_arguments)]
    fn happened(&mut self, f: &Frame, who: &[usize], q: &Q, t: &When, per: Option<Rat>, price: Option<Q>, bill: Option<Q>) -> R<()> {
        let c = self.c;
        let money = q.v.dims == dim("money");
        if !matches!(c.modal.as_str(), "" | "can" | "must" | "will" | "would") || c.not { return no("what is wanted was not understood here") }
        if f.event == "buy" && (matches!(c.modal.as_str(), "can" | "must") || self.w.flows.iter().all(|f| f.event != "buy" && f.event != "spend")) { return self.afford(who, q, price, bill) }
        // "I spent 9.60 euros on stamps. How many did I buy?"
        if f.event == "buy" && c.modal.is_empty() && price.is_none() && bill.is_none() {
            let v: Vec<Val> = self.w.flows.iter().filter(|f| f.event == "spend" && !f.habit).flat_map(|f| f.slots.iter().map(|s| s.1.clone())).collect();
            if let ([v], Some(i), true) = (v.as_slice(), self.price(&q.kind, &q.v.dims, false)?, self.w.flows.iter().all(|f| f.event != "buy")) {
                let v2 = self.level(i, false).mul(&q.v);
                self.w.note("the question: how many at this price make the money that was spent".into());
                return self.equal(&v2, v);
            }
        }
        if f.event == "make" && c.modal == "can" { let v = self.boxes(&q.kind, None, false)?; self.w.note(format!("the question: for how many {} it is enough", show(&q.kind, true))); return self.equal(&q.v, &v) }
        if c.modal == "must" || price.is_some() || bill.is_some() { return no("what has to happen was not understood here") }
        self.heeded.set(true);
        let tags = |f: &Flow| t.tags.iter().all(|g| f.tags.contains(g));
        let hers = |f: &Flow| who.is_empty() || !f.who.is_empty() && f.who.iter().all(|w| who.contains(w));
        let mut v = vec![];
        let mut doers: Vec<usize> = vec![];
        let mut other = false;
        for x in self.w.flows.iter().filter(|x| !x.habit && hers(x)) {
            // Money can come and go in several ways, things only by the same verb
            let same = if money { matches!((f.event.as_str(), x.event.as_str()), ("gain" | "earn", "sell" | "earn" | "gain") | ("spend", "buy" | "spend")) || x.event == f.event } else { self.close(&x.verb, &c.verb) };
            if !same { continue }
            for s in &x.slots {
                if !self.covers(&q.kind, &s.2) || s.1.dims != q.v.dims || !money && s.0 != "goods" { continue }
                if tags(x) || x.tags.is_empty() && !t.tags.iter().any(|g| self.w.flows.iter().any(|f| f.tags.contains(g))) { v.push(s.1.clone()); doers.extend(&x.who) } else { other = true }
            }
        }
        if v.is_empty() && other {
            // "How many did he sell this week": every day of it was told, but nobody says that these are all
            return open("for this time or place nothing was said");
        }
        let time = t.dur.is_some() || per.is_some();
        let habits: Vec<Flow> = self.w.flows.iter().filter(|x| x.habit && x.verb == c.verb && hers(x) && x.slots.iter().any(|s| self.covers(&q.kind, &s.2) || q.kind.noun.is_empty())).cloned().collect();
        // "Paul drinks 3 cups a day, his wife drinks 2"
        if !v.is_empty() && !habits.is_empty() { return open(format!("whether each time of \"{}\" is meant for the same time was not said", c.verb)) }
        // All who are asked about must have done something
        let quiet = |did: &[usize]| who.len() > 1 && who.iter().any(|w| !did.contains(w));
        if !v.is_empty() && quiet(&doers) { return open(format!("how much was \"{}\" by each of them was not said", c.verb)) }
        if v.is_empty() && !time { if let Some(x) = self.made(who, q, &f.event)? { return self.equal(&q.v, &x) } }
        if !v.is_empty() && !time {
            if v.len() > 1 { self.one_place(&t.tags)? }
            let s = self.sum(&v)?;
            self.w.note(format!("the question: how much was \"{}\"{}", c.verb, if v.len() > 1 { ", all together" } else { "" }));
            return self.equal(&q.v, &s);
        }
        // From a rate
        let mut rates: Vec<Val> = habits.iter().flat_map(|x| x.slots.iter().filter(|s| self.covers(&q.kind, &s.2) || q.kind.noun.is_empty()).map(|s| s.1.clone())).collect();
        if !habits.is_empty() {
            let did: Vec<usize> = habits.iter().flat_map(|x| x.who.clone()).collect();
            if quiet(&did) { return open(format!("how much was \"{}\" by each of them was not said", c.verb)) }
            // Everybody has a rate of his own
            if rates.len() > 1 && did.len() == rates.len() && did.iter().all(|x| did.iter().filter(|y| *y == x).count() == 1) && rates.iter().all(|r| r.dims == rates[0].dims) { rates = vec![self.sum(&rates)?] }
        }
        if let ([r], Some((w, long, every))) = (rates.as_slice(), self.w.duty.clone()) {
            // "15 euros an hour, 6 hours a day. How much in 5 days?"
            let d = match (&t.dur, &per) { (Some(d), None) => d.p.constant(), (None, Some(p)) => Some(p.clone()), _ => None };
            let Some(d) = d.filter(|_| who.is_empty() || who == w) else { return open("for how long was not said") };
            let times = &d / &every;
            // A week has five working days, or seven
            if !times.is_int() || every == int(1440) && times >= int(7) || r.dims != join(&q.v.dims, &dim("time"), -1) { return open("how many hours of work are in that time was not said") }
            let v = r.mul(&Val::of(&long * &times, dim("time")));
            self.w.note(format!("the question: how much for {} of work", self.number(&Val::of(&long * &times, dim("time")))));
            return self.equal(&q.v, &v);
        }
        if let [r] = rates.as_slice() {
            let v = match (&t.dur, per) { (Some(d), None) => r.mul(d), (None, Some(p)) => r.mul(&Val::of(p, dim("time"))),
                // "She worked for 6 hours"
                (None, None) => { let v: Vec<Val> = self.w.told.iter().filter(|v| v.dims == dim("time")).cloned().collect(); match v.as_slice() { [d] if v.len() == 1 && r.dims == join(&q.v.dims, &d.dims, -1) => r.mul(d), _ => return open("for how long was not said") } }
                _ => return open("for how long was not said") };
            self.w.note(format!("the question: how much \"{}\" in that time", c.verb));
            return self.equal(&q.v, &v);
        }
        // "Team Fox had 15 fewer. How many did Team Fox get?"
        if let ("gain", false, [w]) = (f.event.as_str(), time, who) {
            if let Some(i) = self.stock(Some(*w), &q.kind, &q.v.dims)?.filter(|i| self.w.lines[*i].told == [true]) { let v = self.level(i, false); self.w.note(format!("the question: {}", self.line_name(i))); return self.equal(&q.v, &v) }
        }
        if time { return open("how much that is in a certain time was not said") }
        // Between two told stocks
        if let Some((_, _, up, _)) = events()[&f.event].stocks.iter().find(|s| s.1 == "goods" && (s.0 == "who" || s.0 == "from" || s.0 == "to")) {
            let mut gaps = vec![];
            for i in self.stocks(if who.is_empty() { None } else { Some(who) }, &q.kind, Some(&q.v.dims)) {
                let l = &self.w.lines[i];
                for k in 1..l.lv.len() { if l.told[k] && l.told[k - 1] && !l.changed { gaps.push((l.lv[k - 1].clone(), l.lv[k].clone())) } }
            }
            if let [(a, b)] = gaps.as_slice() {
                let d = self.plus(b, a, -1)?.times(&int(if *up { 1 } else { -1 }));
                self.w.note("the question: the difference between before and after".into());
                return self.assume(&q.v, &d, "Nothing else happened in between.");
            }
        }
        open(format!("how much was \"{}\" was not said", c.verb))
    }
    /// "How many buttons does he use": the buttons of the shirts he sews. Only for verbs that speak of all there are, and only
    /// for the one who has them
    pub fn made(&mut self, who: &[usize], q: &Q, event: &str) -> R<Option<Val>> {
        if !["gain", "make", "use", "do", "buy", "need", "that", "earn"].contains(&event) { return Ok(None) }
        if self.w.flows.iter().any(|f| f.slots.iter().any(|s| s.0 == "goods" && self.covers(&q.kind, &s.2) && s.1.dims == q.v.dims)) { return Ok(None) }
        let mine = |r: &Self, k: &Kind| {
            let his = |h: Option<usize>| h.is_none_or(|h| who.contains(&h) || who.is_empty() || event == "that");
            r.w.flows.iter().any(|f| f.slots.iter().any(|s| r.covers(k, &s.2)) && (f.who.is_empty() || f.who.iter().any(|h| his(Some(*h)))))
                || r.w.lines.iter().any(|l| matches!(&l.key, Key::Stock { who: h, kind } if r.covers(k, kind) && (his(*h) || event == "gain" && h.is_some_and(|h| !r.w.ents[h].person))))
        };
        if let Some(p) = self.w.packs.iter().find(|p| self.covers(&q.kind, &p.into) && q.v.dims.is_empty()).cloned() {
            self.w.note(format!("the question: the number of {}", show(&q.kind, true)));
            return Ok(Some(p.count));
        }
        let per: Vec<Kind> = self.w.rates.iter().filter(|r| self.covers(&q.kind, &r.of) && r.val.dims == q.v.dims).map(|r| r.per.clone()).collect();
        let [k] = per.as_slice() else { return Ok(None) };
        if !mine(self, k) { return Ok(None) }
        // What was bought counts, not what was there before
        let k2 = k.clone();
        let bought: Vec<Val> = self.w.flows.iter().filter(|f| !f.habit && self.close(&f.verb, &self.c.verb) && (who.is_empty() || f.who == who)).flat_map(|f| f.slots.iter().filter(|s| s.0 == "goods" && self.covers(&k2, &s.2) && s.1.dims.is_empty()).map(|s| s.1.clone())).collect();
        if let (false, Some(r)) = (bought.is_empty(), self.rate_of(&q.kind, &k2, &q.v.dims)) {
            self.w.note(format!("the question: {} in all the {}", show(&q.kind, true), show(&k2, true)));
            return Ok(Some(self.sum(&bought)?.mul(&r)));
        }
        let v = self.derived(None, &q.kind, &q.v.dims)?;
        if v.is_some() { self.w.note(format!("the question: {} for all the {}", show(&q.kind, true), show(k, true))) }
        Ok(v)
    }
    /// So much for so many kilometres
    pub fn at_rate(&mut self, who: &[usize], q: &Q, d: &Val) -> R<()> {
        let v: Vec<Val> = self.w.flows.iter().filter(|f| f.habit && (f.who == who || who.is_empty())).flat_map(|f| f.slots.iter().filter(|s| self.covers(&q.kind, &s.2) && s.1.dims == join(&q.v.dims, &d.dims, -1)).map(|s| s.1.clone())).collect();
        let [r] = v.as_slice() else { return open("how much is used for a certain way or time was not said") };
        self.w.note(format!("the question: how much for {}", self.number(d)));
        let r = r.mul(d);
        self.equal(&q.v, &r)
    }
    /// Two verbs that the lists make one event, and that people use for the same thing
    pub fn close(&self, a: &str, b: &str) -> bool {
        a == b || self.b.sense(a, "alike").is_some_and(|s| s.has(b)) || self.b.sense(b, "alike").is_some_and(|s| s.has(a))
    }
    fn afford(&mut self, who: &[usize], q: &Q, price: Option<Q>, bill: Option<Q>) -> R<()> {
        // Packs that must be bought for what is needed
        let needed = !self.w.wants.is_empty() && bill.is_none();
        if self.c.modal != "can" || needed {
            if bill.is_some() || price.is_some() { return no("how many are bought was not understood") }
            if let Some(r) = self.w.rates.iter().find(|r| self.covers(&q.kind, &r.of) && r.sold).cloned() {
                let n = self.boxes(&r.per, None, true)?;
                self.w.note(format!("the question: the {} in enough whole {}", show(&q.kind, true), show(&r.per, true)));
                return self.equal(&q.v, &r.val.mul(&n));
            }
            if self.c.modal != "must" { return no("how many were bought was not said") }
            let v = self.boxes(&q.kind, None, true)?;
            self.w.note(format!("the question: how many {} are enough", show(&q.kind, true)));
            return self.equal(&q.v, &v);
        }
        let purse = match bill {
            Some(b) => b.v,
            None => {
                let all = self.stocks(if who.is_empty() { None } else { Some(who) }, &coin(), None);
                let [i] = all.as_slice() else { return open("how much money there is was not said") };
                self.level(*i, false)
            }
        };
        let p = match price { Some(p) => p.v, None => { let Some(i) = self.price(&q.kind, &q.v.dims, false)? else { return open(format!("what a {} costs was not said", show(&q.kind, false))) }; self.level(i, false) } };
        self.w.note(format!("the question: how many {} the money is enough for", show(&q.kind, true)));
        if !q.v.dims.is_empty() { return self.equal(&p.mul(&q.v), &purse) }
        self.w.wholes.push(Whole { q: q.v.p.vars()[0], a: purse.p, b: p.p, up: false });
        Ok(())
    }
}
