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
    /// Who, what, whether it grows, whose it can be, and whether that is sure: "?-" may be less
    pub stocks: Vec<(String, String, bool, String, bool)>,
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
                "stock" => e.stocks.push((w[1].into(), w[2].into(), w[3].ends_with('+'), w[4].into(), !w[3].starts_with('?'))),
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
    fn target(&mut self, who: &[usize], q: &Q, rule: &str, place: bool) -> R<Option<usize>> {
        let d = q.v.dims.clone();
        if who.len() > 1 { return no("whose stock changes is open") }
        if let Some(w) = who.first() { if let Some(i) = self.stock(Some(*w), &q.kind, &d)? { return Ok(Some(i)) } }
        if rule == "any" {
            let mut all: Vec<usize> = self.stocks(None, &q.kind, Some(&d));
            // "6 people get off the tram" are none of those on the bus
            // What is stolen from her brother is not hers
            if let Some(w) = who.first().filter(|w| place && self.w.ents[**w].person) {
                if all.is_empty() { return Ok(Some(self.start(Some(*w), &q.kind, &d))) }
                let e = &self.w.ents[*w];
                let hers = all.iter().any(|i| matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].person));
                if e.name.is_empty() && e.owner.is_none() && hers || all.iter().any(|i| matches!(&self.w.lines[*i].key, Key::Stock { who: None, .. })) { return open("whose they are was not said") }
                return Ok(Some(self.start(Some(*w), &q.kind, &d)));
            }
            if let Some(w) = who.first().filter(|w| place && !self.w.ents[**w].person) {
                let n = all.len();
                all.retain(|i| matches!(&self.w.lines[*i].key, Key::Stock { who: None, .. }));
                if all.is_empty() && n > 0 { return Ok(Some(self.start(Some(*w), &q.kind, &d))) }
            }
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
            if !fits.is_empty() {
                let i = fits[self.pick(fits.len())];
                // "His sister eats 11 nuts": from his, if he is asked what is left
                if let (Key::Stock { who: Some(h), .. }, Some(w), "use") = (&self.w.lines[i].key, who.first(), self.beside_event()) { if h != w && self.w.ents[*h].person && self.w.ents[*w].person { self.w.guests.push(i) } }
                return Ok(Some(i));
            }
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
    pub fn beside_event(&self) -> &str {
        match &self.beside { Beside::Flow(_, e) => e, _ => "" }
    }
    pub fn happen(&mut self, f: &Frame, slots: &[(String, Np)], pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let as_use = Frame { event: "use".into(), slots: f.slots.iter().filter(|s| s.0 != "but").cloned().collect() };
        let f = if c.wh != Wh::No && f.event == "wield" { &as_use } else { f };
        let Some(e) = events().get(&f.event) else { return no("this event is not known") };
        self.beside = Beside::Flow(c.verb.clone(), f.event.clone());
        let mut got: Vec<(String, Fill)> = vec![];
        self.days = t.tags.iter().filter(|x| self.b.flag(x, "when") || self.says(x, "when")).cloned().collect();
        let mut asked = false;
        let mut times: Option<Val> = None;
        let mut versus: Option<(Np, i8)> = None;
        let mut per: Option<Rat> = t.per.clone();
        let mut order: Vec<&(String, Np)> = slots.iter().collect();
        order.sort_by_key(|s| e.slots.iter().position(|x| x.0 == s.0));
        // "He gave 1 back": to whoever gave them
        let back;
        let slots = if ["move", "bring"].contains(&f.event.as_str()) && c.wh == Wh::No && !slots.iter().any(|s| s.0 == "to") {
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
        // "gets 4 plums out of her bag", "brings 3 home": where to or where from decides what changes
        if let Some(a) = c.advs.iter().find(|a| self.says(a, "way") && c.wh == Wh::No) { return no(format!("what \"{a}\" changes here was not understood")) }
        let said = slots.iter().find(|s| s.0 == "goods").map(|s| s.1.clone()).unwrap_or_default();
        // "gives 3 apples each to two friends"
        let mut to_all = None;
        if let (Some((_, to)), true) = (slots.iter().find(|s| s.0 == "to"), t.each || slots.iter().any(|s| s.0 == "goods" && s.1.per == Per::Each)) { if let (Amt::Num(x), true, true) = (&to.amt, !to.noun.is_empty() && to.of.is_none() && to.more == 0, c.wh == Wh::No) { to_all = Some(x.clone()); t.each = false } }
        // "gives 4 friends 3 sweets": three to each, or three in all?
        if ["move", "bring"].contains(&f.event.as_str()) && to_all.is_none() && c.wh == Wh::No {
            let some = slots.iter().any(|s| s.0 == "to" && matches!(&s.1.amt, Amt::Num(x) if !x.is_one()));
            if some && !t.all && !t.joint { return no("whether each of them gets so many or all together is open") }
        }
        for (name, n) in order {
            if let (Some(x), "to") = (&to_all, name.as_str()) { self.w.heard.push(x.clone()); times = Some(Val::num(x.clone())); continue }
            let Some((_, kind)) = e.slots.iter().find(|x| x.0 == *name) else { return no("this slot is not known") };
            if kind == "word" { if number_in(n) { return no(format!("what \"{name}\" adds here was not understood")) } self.w.note(format!("into {}", n.noun)); continue }
            if kind == "holder" {
                let each = t.each && name == "who" || n.per == Per::Each || n.det == "each" || n.det == "every";
                let inner = if n.det == "each" && n.noun.is_empty() { n.of.as_deref().unwrap_or(n) } else { n };
                // "gives 3 friends 5 each and gets 2 back from each"
                if n.det == "each" && n.noun.is_empty() && n.of.is_none() && name != "who" {
                    let Some(h) = self.w.heads.clone() else { return no("each of whom was not understood") };
                    times = Some(h);
                    continue;
                }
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
                // "A chef uses 3 eggs for each omelette"
                Per::Of(k) if f.event == "use" && c.wh == Wh::No && t.plain() && c.modal.is_empty() && !asks(&n) && n.more == 0 && k.amt == Amt::No && !k.noun.is_empty() && !self.b.flag(&k.noun, "when") && self.per_unit(&p)?.is_none() => {
                    if let Some((_, w)) = slots.iter().find(|s| s.0 == "who") { self.who(Some(w))?; }
                    let k = self.kind(k)?;
                    let q = self.qty(&n)?;
                    self.silent(pps, t)?;
                    if q.kind.noun.is_empty() || !self.b.is_a(&q.kind.noun, "spent") && q.v.dims.is_empty() { return no("what this amount is for was not understood") }
                    self.w.kind = Some(q.kind.clone());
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
                if n.more != 0 {
                    // "How many more did he sell in the morning than in the afternoon"
                    let (Some(x), None, true) = (Self::take(pps, "than"), &n.than, n.amt == Amt::Ask) else { return no("how many more was not understood") };
                    versus = Some((x, n.more));
                    n.more = 0;
                }
            }
            // "20 stamps and 3 coins. He buys 4 more": of which?
            if !asks(&n) && n.noun.is_empty() && n.of.is_none() && matches!(n.amt, Amt::Num(_)) && kind == "goods" {
                let w = self.subject.clone();
                let mut k: Vec<Kind> = self.w.lines.iter().filter(|l| l.told[0]).filter_map(|l| match &l.key { Key::Stock { who: Some(h), kind } if w.contains(h) && kind.noun != "money" => Some(kind.clone()), _ => None }).collect();
                k.dedup();
                if k.len() > 1 && self.w.flows.is_empty() { return no("which of these things that is was not said") }
            }
            let moving = f.event == "leave" || f.event == "arrive";
            if moving && !asked && !matches!(&n.amt, Amt::Num(_) | Amt::Some | Amt::Part(_)) && !matches!(&n.amt, Amt::Unit(_, u) if u.dims == dim("vol") || u.dims == dim("mass")) && n.det != "a" { return no("how many was not said") }
            if !asks(&n) && self.b.flag(&n.noun, "cut") { return no("how much less has to be paid was not understood") }
            // "She loses 2 toys. Later she finds the toys": those two
            let found = if f.event == "gain" && c.wh == Wh::No && n.amt == Amt::No && n.of.is_none() && n.own.is_none() && n.post.is_empty() && (["the", "both", "all"].contains(&n.det.as_str()) || ["both", "them", "it"].contains(&n.pron.as_str())) {
                let k = if n.noun.is_empty() { self.w.kind.clone() } else { Some(self.kind(&n)?) };
                let v: Vec<(Val, Kind)> = self.w.flows.iter().filter(|x| !x.habit && x.who == self.subject && ["lose", "drop"].contains(&x.event.as_str())).flat_map(|x| x.slots.iter().filter(|s| k.as_ref().is_some_and(|k| self.covers(k, &s.2))).map(|s| (s.1.clone(), s.2.clone()))).collect();
                if v.len() > 1 { return no("which of those that were lost is open") }
                v.into_iter().next()
            } else { None };
            let both = n.det == "both" || n.pron == "both";
            if let (true, Some((v, _))) = (both, &found) { if self.known(v) != Some(int(2)) { return no("which two these are is open") } }
            if both && found.is_none() && f.event == "gain" { return no("which two these are is open") }
            let q = match found { Some((v, kind)) => { for x in v.p.vars() { self.w.apart.push((x, vec![], String::new())) } Q { v, kind } } None => self.qty(&n)? };
            let money = q.v.dims == dim("money");
            if kind == "money" && !money { return no(format!("\"{}\" goes with an amount of money here", c.verb)) }
            if money && ["buy", "sell", "make", "leave", "arrive", "use"].contains(&f.event.as_str()) || q.v.dims == dim("time") { return no(format!("\"{}\" with this amount was not understood", c.verb)) }
            if self.w.kind.is_none() && q.kind.noun.is_empty() { return no("how many of what was not said") }
            self.extras(&n, &q)?;
            got.push((name.clone(), Fill::Amount(q)));
        }
        self.w.heads = times.clone();
        if !back.is_empty() { got.push(("to".into(), Fill::Who(back))) }
        let who_of = |s: &str| got.iter().find_map(|x| match &x.1 { Fill::Who(w) if x.0 == s => Some(w.clone()), _ => None });
        let amount = |s: &str| got.iter().find_map(|x| match &x.1 { Fill::Amount(q) if x.0 == s => Some(q.clone()), _ => None });
        let Some(mut goods) = amount("goods") else { return no(format!("what \"{}\" is about was not said", c.verb)) };
        let who = who_of("who").unwrap_or_default();
        // "uses 4 eggs" and "uses 4 cups" are two things: a verb can be for some kinds only
        let of_sort = |r: &Self, x: &str| match x { "mass" => !goods.v.dims.is_empty(), "spent" => !goods.v.dims.is_empty() || r.b.is_a(&goods.kind.noun, x), "mover" => r.b.person(&goods.kind.noun) || r.b.flag(&goods.kind.noun, "group") || !r.b.known_noun(&goods.kind.noun) || r.b.is_a(&goods.kind.noun, x), x => r.b.is_a(&goods.kind.noun, x) };
        for (n, x) in f.slots.iter().filter(|_| c.wh == Wh::No) { if n == "only" && !of_sort(self, x) || n == "but" && of_sort(self, x) { return no(format!("\"{}\" with {} is something else", c.verb, show(&goods.kind, true))) } }
        // "pays 20 euros and gets 8 back": that much less was paid
        if ["gain", "earn"].contains(&f.event.as_str()) && goods.v.dims == dim("money") && c.advs.iter().any(|a| self.says(a, "back")) && self.w.flows.iter().any(|x| ["spend", "buy"].contains(&x.event.as_str())) { return no("what the money back is for was not understood") }
        if let (true, "use", Some(i)) = (asked, f.event.as_str(), pps.iter().position(|p| ["for", "on", "in"].contains(&p.prep.as_str()) && matches!(&p.np.amt, Amt::Unit(_, u) if u.dims == dim("len")))) {
            let d = self.qty(&pps.remove(i).np)?.v;
            self.silent(pps, t)?;
            return self.at_rate(&who, &goods, &d);
        }
        // "How many loaves can the baker make from 4 kg"
        if let (true, "make", "can", Some(i)) = (asked, f.event.as_str(), c.modal.as_str(), pps.iter().position(|p| ["from", "with"].contains(&p.prep.as_str()) && (matches!(p.np.amt, Amt::Unit(..)) || matches!(p.np.amt, Amt::Num(_)) && !p.np.noun.is_empty()))) {
            let g = pps.remove(i).np;
            self.silent(pps, t)?;
            let q = self.qty(&g)?;
            let v = self.boxes(&goods.kind, Some(Q { kind: if g.noun.is_empty() && g.of.is_none() { Kind::default() } else { q.kind }, v: q.v }), false)?;
            self.w.note(format!("the question: for how many {} it is enough", show(&goods.kind, true)));
            return self.equal(&goods.v, &v);
        }
        // "buys 3 stamps for his sister": whose they are then is open
        let favour = c.wh == Wh::No && pps.iter().any(|p| p.prep == "for" && p.np.amt == Amt::No && (!p.np.name.is_empty() || self.b.person(&p.np.noun) || self.b.flag(&p.np.noun, "group") || f.event == "make" && ["shop", "cafe", "café", "bakery", "restaurant", "market", "hotel", "fair"].contains(&p.np.noun.as_str())));
        // "4 pears from her bag": the bag has a part in the event
        if c.wh == Wh::No && !slots.iter().any(|s| s.0 == "from") && said.post.iter().any(|p| p.prep == "from" && !p.np.noun.is_empty()) { return no("from where these are was not understood") }
        // "2 tickets for children" may have a price of their own
        if f.event == "buy" && c.wh == Wh::No && amount("price").is_none() && amount("bill").is_none() && pps.iter().any(|p| p.prep == "for" && p.np.many && p.np.amt == Amt::No && p.np.det.is_empty() && p.np.own.is_none() && self.b.person(&p.np.noun)) && self.told_price(&goods) { return open("whether the price is the same for them was not said") }
        // A lorry that drops sacks at a farm leaves them there
        let set_down = f.event == "drop" && pps.iter().any(|p| p.prep == "at" || p.prep == "off");
        // What is ordered has not come yet, and what is rented is not hers
        let not_hers = ["order", "rent", "hire"].contains(&c.verb.as_str()) || f.event == "gain" && pps.iter().any(|p| p.prep == "in" && p.np.own.is_some());
        // "2 cats come out of the house into the garden"
        if let Some(p) = pps.iter().find(|p| ["into", "onto", "to"].contains(&p.prep.as_str()) && !p.np.noun.is_empty() && self.stocks(None, &goods.kind, None).iter().any(|i| matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].noun == p.np.noun))) { return no(format!("what \"{} {}\" changes was not understood", p.prep, p.np.noun)) }
        // Where it goes on: "at work", "in the garden", "at home"
        let mut spots: Vec<String> = pps.iter().chain(&said.post).filter(|p| ["in", "on", "at", "inside", "outside", "near", "behind", "under", "by"].contains(&p.prep.as_str()) && !p.np.noun.is_empty() && (p.np.noun == "school" || !self.b.flag(&p.np.noun, "event")) && !self.b.flag(&p.np.noun, "when")).map(|p| p.np.noun.clone()).collect();
        spots.extend(c.advs.iter().filter(|a| ["at home", "outside", "inside", "outdoors", "indoors", "upstairs", "downstairs", "there", "here"].contains(&a.as_str())).cloned());
        let from_np = slots.iter().find(|s| s.0 == "from").map(|s| s.1.clone()).unwrap_or_default();
        let inside = from_np.noun.ends_with("building") || from_np.noun.ends_with("room");
        let purpose = c.advs.iter().any(|a| a == "to do something") || pps.iter().any(|p| ["to", "for"].contains(&p.prep.as_str()));
        let hour = !t.clock.is_empty() || t.tags.iter().any(|x| self.b.flag(x, "when") && !self.b.flag(x, "month")) || c.advs.iter().any(|a| self.says(a, "when") && ["morning", "evening", "noon", "night", "lunch", "midday"].iter().any(|x| a.contains(x)));
        self.silent(pps, t)?;
        self.w.heard.extend(t.clock.iter().map(|c| int(c.1)));
        t.tags.extend(t.clock.drain(..).map(|c| c.1.to_string()));
        if asked {
            if times.is_some() { return no("each of them was not understood here") }
            if let Some((than, sign)) = versus {
                if per.is_some() || amount("price").is_some() || amount("bill").is_some() { return no("how many more was not understood") }
                return self.versus(f, &who, &goods, t, &than, sign);
            }
            return self.happened(f, &who, &goods, t, per, amount("price"), amount("bill"));
        }
        if c.wh != Wh::No { return no("what is asked here was not understood") }
        if let Some(n) = &times { goods.v = goods.v.mul(n) }
        if f.event == "back" { return self.returned(&who, who_of("to").unwrap_or_default(), &goods, t) }
        if (c.verb == "come back" || ["come", "send", "bring", "give", "take"].contains(&c.verb.as_str()) && c.advs.iter().any(|a| self.says(a, "back"))) && self.w.flows.iter().any(|x| ["buy", "sell"].contains(&x.event.as_str()) && x.slots.iter().any(|s| s.0 == "goods" && self.covers(&goods.kind, &s.2))) { return no("what comes back was not understood") }
        // "4 of them", "4 of her books", "them": they were counted already
        let one_of = |n: &Np| ["them", "it", "they", "these", "those"].contains(&n.pron.as_str());
        let within = one_of(&said) || said.of.as_ref().is_some_and(|o| one_of(o) || ["the", "these", "those"].contains(&o.det.as_str()) || o.own.is_some());
        let fell = |x: &Flow| events().get(&x.event).is_some_and(|e| e.stocks.iter().any(|s| s.1 == "goods" && !s.2));
        // "lost 6 and found 4 of them": those come back
        let within = within && !self.w.flows.iter().rev().find(|x| !x.habit && x.slots.iter().any(|s| s.0 == "goods" && self.covers(&goods.kind, &s.2))).is_some_and(fell);
        // "She loses 10 beads, 4 of them at school": those are counted already
        let of_them = said.of.as_ref().is_some_and(|o| ["them", "it", "that", "these", "those", "they"].contains(&o.pron.as_str()));
        let last = self.w.flows.iter().rposition(|x| !x.habit && x.slots.iter().any(|s| s.0 == "goods" && self.covers(&goods.kind, &s.2)));
        let falls = f.event != "gain" && e.stocks.iter().any(|s| s.1 == "goods" && !s.2 && (s.0 == "who" || s.0 == "none" || s.0 == "from"));
        let mut source: Option<usize> = None;
        if let (true, Some(k)) = (of_them && falls, last) {
            let x = self.w.flows[k].clone();
            let told = self.w.within.contains(&k);
            // Who has them now
            let has: Vec<usize> = if ["move", "bring", "sell"].contains(&x.event.as_str()) { x.to.clone() } else if ["gain", "take", "buy", "make", "earn"].contains(&x.event.as_str()) { x.who.clone() } else { vec![] };
            if let ([h], true) = (has.as_slice(), !has.is_empty() && has != who) { if self.w.ents[*h].person && (who.is_empty() || self.w.ents[who[0]].person) && !x.who.is_empty() && x.who != who { source = Some(*h) } }
            if source.is_none() && fell(&x) && has != who {
                let same = x.who == who && (x.verb == c.verb || x.event == f.event);
                if told && same || !told && !same { return no("whether these are among those that are gone already is open") }
                if same {
                    if who_of("to").is_some_and(|w| w.iter().any(|w| !self.stocks(Some(&[*w]), &goods.kind, None).is_empty())) { return no("whether these are among those that are gone already is open") }
                    let v = self.told_var(&format!("{} among them ({})", show(&goods.kind, true), c.verb), &goods.v)?;
                    for x in v.p.vars() { self.w.apart.push((x, vec![], c.verb.clone())) }
                    self.w.note(format!("{} of those, counted already", self.much(&goods.v, &goods.kind)));
                    return Ok(());
                }
            }
        }
        // "11 of his sister's nuts"
        if let Some(o) = said.own.as_deref().or(said.of.as_ref().and_then(|o| o.own.as_deref())).filter(|o| o.pron.is_empty()).cloned() { if let [h] = self.owner(&o)?[..] { if who != [h] { source = Some(h) } } }
        let there = within && !self.stocks(None, &goods.kind, Some(&goods.v.dims)).is_empty();
        if there && e.stocks.iter().any(|s| s.3 == "fresh") { return no("these were there before, and are not made now") }
        let name = if who.is_empty() { c.verb.clone() } else { self.does(&who, &c.verb) };
        self.w.kind = Some(goods.kind.clone());
        let trades = f.event == "buy" || f.event == "sell";
        if (per.is_some() || t.dur.is_some()) && trades { return no("a time has no place here") }
        goods.v = self.told_var(&format!("{} {}", show(&goods.kind, true), self.does(&who, &c.verb)), &goods.v)?;
        let habit = |v: Val, k: &Kind, tags: &[String]| Flow { event: f.event.clone(), verb: c.verb.clone(), who: who.clone(), slots: vec![("goods".into(), v, k.clone())], tags: tags.to_vec(), habit: true, to: vec![], clock: None };
        if let Some(p) = per {
            // So much in every hour
            let r = Val { dims: join(&goods.v.dims, &dim("time"), -1), ..goods.v.times(&p.recip()) };
            self.w.note(format!("{name} {} in {}", self.much(&goods.v, &goods.kind), crate::say::amount(&p, &dim("time"), None, "")));
            self.w.flows.push(habit(r.clone(), &goods.kind, &t.tags));
            self.w.paces.push((who.clone(), p));
            let Some(d) = &t.dur else { return Ok(()) };
            goods.v = r.mul(&self.stretch(&who, d)?);
        } else if let Some(d) = &t.dur {
            // So much in so long: also the rate, if it goes on like that
            let r = self.w.var(&format!("{} in one minute", show(&goods.kind, true)), &join(&goods.v.dims, &dim("time"), -1), false);
            self.assume(&r.mul(d), &goods.v, "It goes on at the same rate.")?;
            self.w.flows.push(habit(r, &goods.kind, &[]));
            if let Some(d) = d.p.constant() { self.w.paces.push((who.clone(), d)) }
        }
        self.w.last = Some((goods.v.clone(), goods.kind.clone(), format!("{}~{}", c.verb, f.event)));
        let mut slots = vec![("goods".to_string(), goods.v.clone(), goods.kind.clone())];
        let of_those = of_them || said.of.as_ref().is_some_and(|o| ["the", "these", "those"].contains(&o.det.as_str()));
        if of_those { let n = self.w.flows.len(); self.w.within.push(n) }
        // "Tom has 14 marbles. He got 9 of them from Ann": where they came from, and no more of them
        let gainer = e.stocks.iter().find(|s| s.1 == "goods" && s.2 && (s.0 == "who" || s.0 == "to")).and_then(|s| who_of(&s.0)).filter(|w| w.len() == 1);
        let mut origin = false;
        // "earns 80 euros and saves a quarter of it": that is in the 80 already
        if let (true, Some(g), Some(k)) = (of_those, &gainer, last) { let x = &self.w.flows[k]; if !fell(x) && x.who == who && *g == who && x.to.is_empty() { origin = true } }
        // "gives half of her stickers to Max": out of hers, and new to him
        let hers_first = !of_them && said.of.as_ref().is_some_and(|o| o.own.is_some()) && f.event == "move" && gainer.as_ref().is_some_and(|g| *g != who);
        if let (true, Some(g), false) = (!origin && !hers_first && (of_them || within && of_those), &gainer, last.is_some_and(|k| fell(&self.w.flows[k]))) {
            let all: Vec<usize> = self.stocks(None, &goods.kind, Some(&goods.v.dims)).into_iter().filter(|i| self.w.lines[*i].told.contains(&true)).collect();
            let hers: Vec<usize> = all.iter().copied().filter(|i| matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if *h == g[0])).collect();
            if !hers.is_empty() {
                if all.len() > 1 || c.tense == Tense::Now && !c.perfect || self.w.lines[hers[0]].past || self.w.lines[hers[0]].changed { return no("whether these are counted already is open") }
                origin = true;
            }
        }
        // What somebody paid for a thing is not what he gets for it
        let resold = trades && self.w.flows.iter().any(|x| ["buy", "sell"].contains(&x.event.as_str()) && x.event != f.event && x.slots.iter().any(|s| self.covers(&s.2, &goods.kind) || self.covers(&goods.kind, &s.2)));
        for (a, b, _) in &e.rules {
            let bill = match (amount(a), amount(b)) {
                (Some(mut x), None) => {
                    x.v = self.told_var(&format!("the money for {} {}", show(&goods.kind, true), if who.is_empty() { String::new() } else { format!("of {}", self.calls(&who)) }), &x.v)?;
                    // "3 mugs for 12 euros" also tells what one costs
                    if !resold && !crate::trade::differ(&said) && (goods.v.p.constant().is_some() || !goods.kind.noun.is_empty()) { let v = self.worth_of(&goods)?; if self.told_price(&goods) { self.w.eqs_known(String::new()) } else { self.w.equal(&v, &x.v, From::Rule); } }
                    x.v
                }
                (None, Some(p)) => p.v.mul(&goods.v),
                (None, None) if resold => self.unknown(&format!("the money for the {}", show(&goods.kind, true)), &dim("money")),
                (None, None) => self.worth_of(&goods)?,
                _ => return no("a price of one and of all together was not understood"),
            };
            if bill.dims != dim("money") { return no("the price is for something else") }
            slots.push((a.clone(), bill, coin()));
            if let (true, Some(p)) = (f.event == "buy" && !crate::trade::differ(&said), amount(b)) { self.w.singly.push((goods.kind.clone(), p.v)) }
        }
        if let Some(q) = amount("got") { let v = self.told_var(&format!("{} that come for them", show(&q.kind, true)), &q.v)?; slots.push(("got".into(), v, q.kind)) }
        let cost = if let Some(p) = amount("price").filter(|p| p.v.p.constant().is_some()) { format!(", at {} each", self.number(&p.v)) } else { slots.iter().find(|s| s.0 == "bill" && s.1.p.constant().or(self.known(&s.1)).is_some()).map_or(String::new(), |s| format!(", for {}", self.number(&s.1))) };
        self.w.note(format!("{name} {}{cost}", self.much(&goods.v, &goods.kind)));
        match c.modal.as_str() {
            "" => {}
            "can" if f.event == "make" => {}
            "want" | "must" if trades => { self.w.wants.push((who, goods.kind, goods.v)); return Ok(()) }
            m => return no(format!("whether this happens is open (\"{m}\")")),
        }
        if origin {
            for x in goods.v.p.vars() { self.w.apart.push((x, vec![], String::new())) }
            let n = self.w.flows.len();
            self.w.origin.push(n);
        }
        for (w, g, up, rule, sure) in &e.stocks {
            let Some(s) = slots.iter().find(|s| s.0 == *g).cloned() else { continue };
            if origin && g == "goods" { continue }
            let mut named = who_of(w);
            // From the plate, and not from the tin
            let mut elsewhere = false;
            let own_line = |r: &Self| !r.stocks(Some(&who), &goods.kind, Some(&goods.v.dims)).is_empty();
            if g == "goods" && !*up {
                let from = who_of("from").filter(|_| w == "who" || w == "from");
                if let Some(h) = source { if w == "who" || w == "from" { named = Some(vec![h]); elsewhere = true } }
                else if let Some(h) = from {
                    elsewhere = true;
                    if let ([x], "who") = (h.as_slice(), w.as_str()) {
                        let none = self.stocks(Some(&h), &goods.kind, None).is_empty();
                        // "Ina has 12 apples in a basket. She eats 4 from the basket"
                        if none && from_np.det != "a" && !self.w.ents[*x].person && !["tree", "bush", "shop", "supermarket", "market", "ground", "store"].contains(&from_np.noun.as_str()) && own_line(self) { elsewhere = false; if !self.w.places.iter().filter(|p| **p == self.w.ents[*x].noun).count() > 1 { return open("whether these were among them was not said") } } else { named = Some(h) }
                    } else { named = Some(h) }
                }
            }
            // Where they come from or go to matters only if it was said
            if named.is_none() && (w == "to" || w == "from") && rule == "own" { continue }
            let h = named.unwrap_or_default();
            // "60 rolls are baked": those are there, by whomever
            if h.is_empty() && f.event == "make" && *up && g == "goods" && c.passive && t.plain() && self.stocks(None, &s.2, Some(&s.1.dims)).is_empty() && self.w.flows.is_empty() {
                let i = self.start(None, &s.2, &s.1.dims);
                let v = self.level(i, false);
                self.w.lines[i].told[0] = true;
                self.assume(&v, &s.1, "There were none before.")?;
                continue;
            }
            if h.is_empty() && f.event == "make" && *up && g == "goods" && c.passive && t.plain() {
                if let [i] = self.stocks(None, &s.2, Some(&s.1.dims)).as_slice() { if matches!(&self.w.lines[*i].key, Key::Stock { who: None, kind } if *kind == s.2) { self.change(*i, &s.1, true, t)?; continue } }
            }
            // "5 lamps are sold": from the only ones that are there
            if h.is_empty() && w == "who" && (f.event == "sell" || rule == "own") && g == "goods" && !*up {
                if !self.stocks(None, &s.2, Some(&s.1.dims)).is_empty() { if let Some(i) = self.target(&[], &Q { v: s.1.clone(), kind: s.2.clone() }, "any", false)? {
                    // "sold at the market" are not surely those in the shop
                    let elsewhere = t.tags.iter().any(|x| self.w.places.contains(x) && !matches!(&self.w.lines[i].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].noun == *x));
                    if elsewhere { self.doubt(i, &s.1, false, false, t)? } else { self.change(i, &s.1, false, t)? }
                } }
                continue;
            }
            // "Lars picked 18, Mia 25. They ate 20": how many of whose was not said
            if h.len() > 1 && g == "goods" && !*up && *sure && !elsewhere {
                let mut lines = vec![];
                for x in &h { if let Some(i) = self.stock(Some(*x), &s.2, &s.1.dims)? { lines.push(i) } }
                if lines.len() == h.len() {
                    self.w.split.extend(&lines);
                    let mut parts = vec![];
                    for i in lines {
                        let n = format!("the part of it from the {}", self.line_name(i));
                        let x = self.unknown(&n, &s.1.dims);
                        self.change(i, &x, false, t)?;
                        parts.push(x);
                    }
                    let all = self.sum(&parts)?;
                    self.equal(&all, &s.1)?;
                    continue;
                }
            }
            if h.is_empty() && rule != "any" || h.len() > 1 { continue }
            let q = Q { v: s.1, kind: s.2 };
            // Money is kept for those who are said to have some
            if g == "bill" && self.stocks(Some(&h), &q.kind, None).is_empty() { continue }
            let to_person = who_of("to").is_some_and(|w| w.iter().all(|w| self.w.ents[*w].person));
            // "Bring" to a person is giving; to a place it can still be hers
            let mut sure = *sure || f.event == "bring" && to_person || f.event == "swap" && amount("got").is_some() || set_down;
            if not_hers && g == "goods" && *up { sure = false }
            let old = there && *up && g == "goods" && !e.stocks.iter().any(|s| s.1 == "goods" && !s.2 && who_of(&s.0).is_some_and(|w| !w.is_empty()));
            // "takes 4 plums from the bowl": they may have been hers
            if *up && f.event == "take" && who_of("from").is_some_and(|w| w.iter().all(|w| !self.w.ents[*w].person && !self.w.lines.iter().any(|l| l.told[0] && matches!(&l.key, Key::Stock { who: Some(h), .. } if h == w)))) { sure = false }
            let all = if old { self.stocks(None, &q.kind, Some(&q.v.dims)) } else { vec![] };
            let Some(i) = self.target(&h, &q, rule, w != "who" || elsewhere)? else { continue };
            let holder = match &self.w.lines[i].key { Key::Stock { who, .. } => *who, _ => None };
            if g == "goods" && !*up {
                let wide = |n: &str| ["garden", "forest", "wood", "kitchen", "room", "house", "farm", "field", "yard", "shop", "park", "school", "flat", "street", "town", "village", "orchard", "barn", "hall", "store", "building"].contains(&n);
                if elsewhere && holder == h.first().copied() {
                    if from_np.det != "a" && holder.is_some_and(|x| wide(&self.w.ents[x].noun)) && self.stocks(None, &q.kind, None).len() > 1 && !self.w.lines[i].told.contains(&true) { return open("whether these were among them was not said") }
                    // "A boy takes 4 pears from her bag"
                    if let Some(x) = holder.filter(|x| from_np.det != "a" && !["tree", "bush", "shop", "supermarket", "market", "ground", "store"].contains(&from_np.noun.as_str()) && !self.w.ents[*x].person && !self.w.lines[i].told.contains(&true)) {
                        let o = self.w.ents[x].owner;
                        if self.w.lines.iter().any(|l| l.told[0] && matches!(&l.key, Key::Stock { who: Some(h), kind } if self.w.ents[*h].person && o.is_none_or(|o| o == *h) && (self.covers(kind, &q.kind) || self.covers(&q.kind, kind)))) { return open("whether these were among them was not said") }
                    }
                    if let Some(x) = holder { for v in q.v.p.vars() { self.w.apart.push((v, vec![x], c.verb.clone())) } }
                } else if let Some(x) = holder.filter(|x| !who.contains(x)) {
                    // Eaten at work, and the tin is not there
                    if spots.iter().any(|s| *s != self.w.ents[x].noun) && ["use", "take", "wield", "drop", "lose"].contains(&f.event.as_str()) { sure = false }
                } else if holder.is_some() && !self.w.lines[i].told.contains(&true) && self.w.flows.iter().any(|x| x.event == "take" && x.who == who) {
                    // Of those that were taken before
                    for v in q.v.p.vars() { self.w.apart.push((v, who.clone(), c.verb.clone())) }
                }
                // Friends who are lost in the crowd are still friends
                if f.event == "lose" && self.b.person(&q.kind.noun) && holder.is_some_and(|x| self.w.ents[x].person && !self.w.ents[x].many && !self.b.flag(&self.w.ents[x].noun, "group")) { sure = false }
                // Who leaves the school at noon is still a pupil of it
                let member = holder.is_some_and(|x| ["school", "club", "company", "firm", "university", "college", "kindergarten", "academy"].contains(&self.w.ents[x].noun.as_str()) || self.w.ents[x].noun.ends_with("building"));
                if f.event == "leave" && member && self.b.person(&q.kind.noun) && (hour || purpose) { sure = false }
                if f.event == "leave" && inside && self.b.person(&q.kind.noun) && !holder.is_some_and(|x| self.w.ents[x].noun == from_np.noun && self.w.lines[i].told.contains(&true)) { sure = false }
            }
            if old {
                if all.contains(&i) { sure = false }
                // From whose they were
                else { for j in all { if ["buy", "take"].contains(&f.event.as_str()) { self.change(j, &q.v, false, t)? } else { self.doubt(j, &q.v, false, false, t)? } } }
            }
            if favour && g == "goods" && (rule == "own" || self.w.lines[i].told.contains(&true)) { sure = false }
            if sure { self.change(i, &q.v, *up, t)? } else { self.doubt(i, &q.v, *up, favour, t)? }
        }
        // "She sold 3 bunches": and the flowers in them
        if e.stocks.iter().any(|s| s.0 == "who" && s.1 == "goods" && !s.2 && s.4) { if let Some(p) = self.w.packs.iter().rev().find(|p| p.into == goods.kind).cloned() {
            let all: Vec<usize> = self.stocks(None, &p.of, Some(&p.total.dims)).into_iter().filter(|i| !self.w.lines[*i].fell).collect();
            if let [i] = all.as_slice() { self.w.heard.extend(goods.v.p.constant()); self.change(*i, &goods.v.mul(&p.per), false, t)? }
        } }
        self.w.flowed = self.w.now;
        self.w.flows.push(Flow { event: f.event.clone(), verb: c.verb.clone(), who, slots, tags: t.tags.clone(), habit: false, to: who_of("to").unwrap_or_default(), clock: self.w.clock });
        Ok(())
    }
    /// It may be that a stock changes: by how much is an unknown of its own, and only "left" can settle it
    pub fn doubt(&mut self, i: usize, by: &Val, up: bool, favour: bool, t: &When) -> R<()> {
        let n = format!("whether the {} are {} after \"{}\"", self.line_name(i), if up { "more" } else { "fewer" }, self.c.verb);
        let x = self.unknown(&n, &by.dims);
        let e = if favour { "favour" } else { self.beside_event() }.to_string();
        self.w.doubts.push((x.clone(), by.clone(), e));
        self.change(i, &x, up, t)
    }
    /// What goes back to where it came from: bought things to the shop, and the money for them comes back
    fn returned(&mut self, who: &[usize], to: Vec<usize>, goods: &Q, t: &mut When) -> R<()> {
        if !t.plain() || !self.c.modal.is_empty() { return no("what is given back was not understood") }
        let trade = |r: &Self, e: &str| -> Vec<Flow> { r.w.flows.iter().filter(|f| f.event == e && !f.habit && (who.is_empty() || f.who == who) && f.slots.iter().any(|s| s.0 == "goods" && r.covers(&goods.kind, &s.2) && s.1.dims == goods.v.dims)).cloned().collect() };
        if !trade(self, "sell").is_empty() { return no("whether the money for it goes back was not said") }
        let bought = trade(self, "buy");
        let verb = self.c.verb.clone();
        let v = self.told_var(&format!("{} {}", show(&goods.kind, true), self.does(who, &verb)), &goods.v)?;
        let mut slots = vec![("goods".to_string(), v.clone(), goods.kind.clone())];
        let mut who = who.to_vec();
        match bought.as_slice() {
            [b] => {
                if to.iter().any(|w| self.w.ents[*w].person && !self.b.is_a(&self.w.ents[*w].noun, "seller")) { return no("to whom this goes was not understood") }
                let get = |n: &str| b.slots.iter().find(|s| s.0 == n).map(|s| s.1.clone());
                let (Some(all), Some(bill)) = (get("goods"), get("bill")) else { return no("what was paid for it was not said") };
                let x = self.unknown("the money that comes back", &dim("money"));
                self.assume(&x.mul(&all), &bill.mul(&v), "For what is returned the price is paid back.")?;
                let rest = self.plus(&all, &v, -1)?;
                if rest.p.constant().is_some_and(|x| x < int(0)) { return no("more go back than were bought") }
                who = b.who.clone();
                slots.push(("bill".into(), x.clone(), coin()));
                self.w.note(format!("{} go back, and the money for them comes back", self.much(&goods.v, &goods.kind)));
                if who.len() == 1 {
                    if let Some(i) = self.stock(Some(who[0]), &goods.kind, &v.dims)? { self.change(i, &v, false, t)? }
                    if let Some(i) = self.stock(Some(who[0]), &coin(), &dim("money"))? { self.change(i, &x, true, t)? }
                }
            }
            [] => {
                let [w] = who[..] else { return no("who gives this back was not said") };
                // "He lends 3 to Ann. She returns them": to him
                let mut from: Vec<Vec<usize>> = self.w.flows.iter().filter(|f| !f.habit && f.to == [w] && f.who.len() == 1 && f.slots.iter().any(|s| self.covers(&goods.kind, &s.2))).map(|f| f.who.clone()).collect();
                from.dedup();
                let to = match from.as_slice() { [x] if to.is_empty() => x.clone(), [_, _, ..] if to.is_empty() => return open("to whom this was given back was not said"), _ => to.clone() };
                self.w.note(format!("{} {}", self.does(&[w], &verb), self.much(&goods.v, &goods.kind)));
                let others = !self.stocks(None, &goods.kind, Some(&v.dims)).is_empty();
                match self.stock(Some(w), &goods.kind, &v.dims)? {
                    Some(i) => self.change(i, &v, false, t)?,
                    None if others && to.is_empty() => return open("to whom this was given back was not said"),
                    None => {}
                }
                if let [w] = to[..] { let i = match self.stock(Some(w), &goods.kind, &v.dims)? { Some(i) => i, None => self.start(Some(w), &goods.kind, &v.dims) }; self.change(i, &v, true, t)? }
            }
            _ => return no("which of the purchases this belongs to is open"),
        }
        self.w.kind = Some(goods.kind.clone());
        self.w.flowed = self.w.now;
        self.w.flows.push(Flow { event: "back".into(), verb, who, slots, tags: t.tags.clone(), habit: false, to, clock: self.w.clock });
        Ok(())
    }
    /// Three days of work are not 72 hours: the time in which it really goes on
    pub fn stretch(&self, who: &[usize], d: &Val) -> R<Val> {
        let Some(x) = d.p.constant().filter(|x| *x >= int(1440) && d.dims == dim("time")) else { return Ok(d.clone()) };
        let of = |w: &[usize]| w == who || w.is_empty() || who.is_empty();
        if !self.w.paces.iter().any(|p| of(&p.0) && p.1 < int(1440)) { return Ok(d.clone()) }
        let Some((w, long, every)) = self.w.duty.clone() else { return open("how many hours a day this goes on was not said") };
        let times = &x / &every;
        // A week has five working days, or seven; "every day" is every day
        if !of(&w) || !times.is_int() || every == int(1440) && times >= int(7) && !self.w.daily { return open("how many hours of this are in that time was not said") }
        Ok(Val::of(&long * &times, dim("time")))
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
        // Others who come or go after the sharing: whether it is shared anew is open
        if let Some(p) = self.w.packs.iter().find(|p| self.covers(&b, &p.into) || self.b.person(&p.into.noun)) { if self.w.flows.iter().skip(p.flows).any(|f| ["arrive", "leave"].contains(&f.event.as_str()) && f.slots.iter().any(|s| self.covers(&p.into, &s.2) || self.covers(&s.2, &p.into) || self.b.person(&s.2.noun))) { return no("whether it is shared once more is open") } }
        let hit = self.w.packs.iter().find(|p| (self.covers(&b, &p.into) || self.b.person(&p.into.noun) && self.b.person(&b.noun)) && self.covers(&q.kind, &p.of) && p.total.dims == q.v.dims).map(|p| p.per.clone());
        let v = match hit { Some(v) => v, None => match self.per_each(&q.kind, &b, &q.v.dims)? { Some(v) => v, None => return open("what is shared or among how many was not said") } };
        self.w.note(format!("the question: how many {} for each {}", show(&q.kind, true), show(&b, false)));
        self.equal(&q.v, &v)
    }
    /// A question about an event: the amounts of all events of this kind, or what happened between two told stocks
    #[allow(clippy::too_many_arguments)]
    /// The same done twice, by two people or on two days: how much more the one is than the other
    fn versus(&mut self, f: &Frame, who: &[usize], q: &Q, t: &When, than: &Np, sign: i8) -> R<()> {
        let c = self.c;
        if !t.plain() || t.joint || t.dur.is_some() || !c.modal.is_empty() || c.not || self.w.flows.iter().any(|x| x.habit) { return no("how many more was not understood") }
        let mut other = who.to_vec();
        let mut tags = t.tags.clone();
        if !than.state.is_empty() { tags = vec![than.state.clone()] }
        else if let [p] = than.post.as_slice() { tags = [p.np.noun.clone()].into_iter().chain(p.np.marks.iter().cloned()).collect() }
        else { if number_in(than) { return no("how many more was not understood") } other = self.ents(than)? }
        if other == who && (tags == t.tags || tags.is_empty() || t.tags.is_empty()) { return no("more than what?") }
        let mut v = vec![];
        for (w, tags) in [(who, &t.tags), (&other[..], &tags)] {
            let x: Vec<Val> = self.w.flows.iter().filter(|x| x.who == w && x.verb == c.verb && tags.iter().all(|g| x.tags.contains(g))).flat_map(|x| x.slots.iter().filter(|s| s.0 == "goods" && self.covers(&q.kind, &s.2) && s.1.dims == q.v.dims).map(|s| s.1.clone())).collect();
            if x.is_empty() { return open(format!("one of the two amounts of \"{}\" was not said", f.event)) }
            v.push(self.sum(&x)?);
        }
        self.heeded.set(true);
        let v = self.plus(&v[0], &v[1], -1)?.times(&int(sign.into()));
        self.w.note(format!("the question: the difference between the two amounts of \"{}\"", c.verb));
        self.equal(&q.v, &v)
    }
    fn happened(&mut self, f: &Frame, who: &[usize], q: &Q, t: &When, per: Option<Rat>, price: Option<Q>, bill: Option<Q>) -> R<()> {
        // "4 workers use 12 bricks. How many do 8 workers use?": of so many nothing was said
        if let Some(Np { amt: Amt::Num(x), noun, .. }) = &self.c.subj { if !noun.is_empty() && *x > int(1) && !self.w.eqs.iter().any(|e| e.p.0.get(&vec![]).is_some_and(|c| c.abs() == *x)) && !self.w.eqs.is_empty() { return open(format!("how much that is for {x} {} was not said", crate::refer::many_of(noun))) } }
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
        if self.w.apart.iter().any(|a| a.1.is_empty() && self.close(&a.2, &c.verb)) { return no("which of these amounts is asked is open") }
        self.heeded.set(true);
        let tags = |f: &Flow| t.tags.iter().all(|g| f.tags.contains(g));
        let hers = |f: &Flow| who.is_empty() || !f.who.is_empty() && f.who.iter().all(|w| who.contains(w));
        let mut v = vec![];
        let mut doers: Vec<usize> = vec![];
        let mut other = false;
        for x in self.w.flows.iter().filter(|x| !x.habit && hers(x)) {
            // Money can come and go in several ways, things only by the same verb
            let same = if money { matches!((f.event.as_str(), x.event.as_str()), ("gain" | "earn", "sell" | "earn" | "gain") | ("spend", "buy" | "spend")) || x.event == f.event } else { self.close(&x.verb, &c.verb) };
            if !same || money && c.verb.starts_with("save") != x.verb.starts_with("save") { continue }
            for s in &x.slots {
                if !self.covers(&q.kind, &s.2) || s.1.dims != q.v.dims || !money && s.0 != "goods" { continue }
                if tags(x) || x.tags.is_empty() && !t.tags.iter().any(|g| self.w.flows.iter().any(|f| f.tags.contains(g))) { v.push(s.1.clone()); doers.extend(&x.who) } else { other = true }
            }
        }
        // "Greta gave 9 sweets to Hugo. How many did he get?"
        if let (true, [w]) = (["get", "receive"].contains(&c.verb.as_str()) && t.plain(), who) {
            let gifts = self.w.flows.iter().any(|x| !x.habit && x.to == [*w] && x.who != who);
            if gifts && (c.pps.iter().any(|p| p.prep == "from") || c.objs.iter().any(|o| o.post.iter().any(|p| p.prep == "from"))) { return no("from whom these came was not understood") }
            for x in self.w.flows.iter().filter(|x| !x.habit && x.to == [*w] && ["move", "bring"].contains(&x.event.as_str()) && x.who != who) {
                for s in x.slots.iter().filter(|s| s.0 == "goods" && self.covers(&q.kind, &s.2) && s.1.dims == q.v.dims) { if tags(x) { v.push(s.1.clone()); doers.push(*w) } else { other = true } }
            }
        }
        if v.is_empty() && other {
            // "How many did he sell this week": every day of it was told, but nobody says that these are all
            return open("for this time or place nothing was said");
        }
        let time = t.dur.is_some() || per.is_some();
        let habits: Vec<Flow> = self.w.flows.iter().filter(|x| x.habit && x.verb == c.verb && hers(x) && x.slots.iter().any(|s| self.covers(&q.kind, &s.2) || q.kind.noun.is_empty())).cloned().collect();
        // "Paul drinks 3 cups a day, his wife drinks 2"
        // "eats 3 a day for 4 days": the 12 come from that rate
        let same = |v: &Val| habits.iter().any(|h| h.slots.iter().any(|s| !s.1.p.vars().is_empty() && s.1.p.vars() == v.p.vars()));
        if !v.is_empty() && !habits.is_empty() && !(v.len() == 1 && habits.len() == 1 && same(&v[0]) && !time) { return open(format!("whether each time of \"{}\" is meant for the same time was not said", c.verb)) }
        // All who are asked about must have done something
        let quiet = |did: &[usize]| who.len() > 1 && who.iter().any(|w| !did.contains(w));
        if !v.is_empty() && quiet(&doers) { return open(format!("how much was \"{}\" by each of them was not said", c.verb)) }
        if v.is_empty() && !time { if let Some(x) = self.made(who, q, &f.event)? { return self.equal(&q.v, &x) } }
        if !v.is_empty() && !time {
            if v.len() > 1 { self.one_place(&t.tags)? }
            let back: Vec<Val> = self.w.flows.iter().filter(|x| money && f.event == "spend" && x.event == "back" && hers(x)).flat_map(|x| x.slots.iter().filter(|s| s.0 == "bill").map(|s| s.1.times(&int(-1)))).collect();
            if !back.is_empty() && !t.now { return open("whether the money that came back counts was not said") }
            v.extend(back);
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
        if let [r] = rates.as_slice() {
            let v = match (&t.dur, per) { (Some(d), None) => r.mul(&self.stretch(who, d)?), (None, Some(p)) => r.mul(&self.stretch(who, &Val::of(p, dim("time")))?),
                // "She worked for 6 hours"
                // The hours of somebody else are not hers
                (None, None) if self.w.flows.iter().any(|f| f.event == "note" && !f.tags.is_empty() && !t.tags.is_empty() && !f.tags.iter().any(|x| t.tags.contains(x))) => return open("for this time or place nothing was said"),
                (None, None) if self.w.flows.iter().any(|f| f.event == "note" && !f.who.is_empty() && !who.is_empty() && f.who.iter().all(|x| !who.contains(x))) => return open("for how long was not said"),
                (None, None) => { let v: Vec<Val> = self.w.told.iter().filter(|v| v.dims == dim("time")).cloned().collect(); match v.as_slice() { [d] if v.len() == 1 && self.w.duty.is_none() && r.dims == join(&q.v.dims, &d.dims, -1) => r.mul(d), _ => return open("for how long was not said") } }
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
        if let Some((_, _, up, _, _)) = events()[&f.event].stocks.iter().find(|s| s.1 == "goods" && (s.0 == "who" || s.0 == "from" || s.0 == "to")) {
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
        // "A pack of 6 rolls costs 4 dollars. How many rolls can I buy for 30?": whole packs, and all that is in them
        if price.is_none() && q.v.dims.is_empty() && !self.prices().iter().any(|i| matches!(&self.w.lines[*i].key, Key::Price { kind, .. } if self.covers(&q.kind, kind) || self.covers(kind, &q.kind))) {
            let packs: Vec<Rate> = self.w.rates.iter().filter(|r| self.covers(&q.kind, &r.of) && !r.per.noun.is_empty() && r.val.dims.is_empty()).cloned().collect();
            if let [r] = packs.as_slice() { if let Some(i) = self.price(&r.per, &q.v.dims, false)? {
                let (p, n) = (self.level(i, false), self.unknown(&show(&r.per, true), &q.v.dims));
                self.w.note(format!("the question: how many {} are in the {} the money is enough for", show(&q.kind, true), show(&r.per, true)));
                self.w.wholes.push(Whole { q: n.p.vars()[0], a: purse.p, b: p.p, up: false });
                return self.equal(&q.v, &r.val.mul(&n));
            } }
        }
        let p = match price { Some(p) => p.v, None => { let Some(i) = self.price(&q.kind, &q.v.dims, false)? else { return open(format!("what {} costs was not said", a(&show(&q.kind, false)))) }; self.level(i, false) } };
        self.w.note(format!("the question: how many {} the money is enough for", show(&q.kind, true)));
        if !q.v.dims.is_empty() { return self.equal(&p.mul(&q.v), &purse) }
        self.w.wholes.push(Whole { q: q.v.p.vars()[0], a: purse.p, b: p.p, up: false });
        Ok(())
    }
}
