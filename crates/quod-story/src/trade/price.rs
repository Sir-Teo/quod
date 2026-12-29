//! What one of a kind costs, and what an amount of it is worth.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, Dims};
use crate::world::*;
use quod_num::Rat;

/// "3 different books": one is not like the other
pub fn differ(n: &Np) -> bool {
    n.marks.iter().any(|m| ["different", "various", "assorted", "mixed", "unequal"].contains(&m.as_str()))
}
impl Reader<'_> {
    /// "a kilo", "per 100 g": the amount something is for
    pub fn per_unit(&mut self, p: &Per) -> R<Option<(Rat, Dims)>> {
        Ok(match p { Per::Of(n) => match &n.amt { Amt::Unit(x, u) => Some((x * &u.size, u.dims.clone())), _ => None }, _ => None })
    }
    /// A number alone, where only money can stand
    pub fn cash(&mut self, n: &Np) -> R<Q> {
        if let (Amt::Num(x), true) = (&n.amt, n.noun.is_empty() && n.of.is_none() && n.more == 0) { return Ok(Q { v: Val::of(x.clone(), dim("money")), kind: Kind { noun: "money".into(), marks: vec![] } }) }
        self.qty(n)
    }
    /// What an amount of something costs at its price
    pub(super) fn worth(&mut self, n: &Np) -> R<Val> {
        if !n.and.is_empty() {
            let v = n.and.iter().map(|x| self.worth(x)).collect::<R<Vec<_>>>()?;
            return self.sum(&v);
        }
        // "Lina bought 6 tickets for 2.50 euros each. How much does a ticket cost?"
        if !n.many && n.pron.is_empty() && (n.amt == Amt::No && ["a", "one", "each", "the"].contains(&n.det.as_str()) || matches!(&n.amt, Amt::Num(x) if x.is_one())) && !n.other && n.nth.is_none() && n.of.is_none() && n.own.is_none() && n.post.is_empty() && n.rel.is_empty() {
            let k = self.kind(&Np { amt: Amt::No, ..n.clone() })?;
            if self.price(&k, &Dims::new(), false)?.is_none() {
                let buys: Vec<Flow> = self.w.flows.iter().filter(|f| f.event == "buy" && f.slots.iter().any(|s| s.0 == "goods" && (self.covers(&k, &s.2) || self.covers(&s.2, &k)))).cloned().collect();
                let mut v: Vec<Val> = self.w.singly.iter().filter(|x| x.0 == k).map(|x| x.1.clone()).collect();
                let all = v.len() == buys.len() && buys.iter().all(|f| f.slots.iter().any(|s| s.0 == "goods" && s.2 == k));
                v.dedup();
                if let ([v], true) = (v.as_slice(), all) { if v.dims == dim("money") { return Ok(v.clone()) } }
            }
        }
        // "Lina bought 6 tickets for 2.50 euros each. How much did the tickets cost?"
        if n.amt == Amt::No && !n.other && n.nth.is_none() && self.w.flows.iter().all(|f| f.event != "back") && n.of.is_none() && n.own.is_none() && n.post.is_empty() && n.rel.is_empty() && (n.pron == "they" || n.many && n.det == "the") {
            let buys: Vec<&Flow> = self.w.flows.iter().filter(|f| f.event == "buy" && !f.habit).collect();
            // Of several purchases those of this kind, if they were made at one go
            let mine: Vec<&Flow> = if n.pron == "they" { vec![] } else { let k = self.kind(n)?; buys.iter().copied().filter(|f| f.slots.iter().any(|s| s.0 == "goods" && (self.covers(&k, &s.2) || self.covers(&s.2, &k)))).collect() };
            let buys = if mine.is_empty() || buys.iter().any(|f| f.who != buys[0].who) { buys } else { mine };
            if let [f] = buys.as_slice() {
                let get = |x: &str| f.slots.iter().find(|s| s.0 == x);
                if let (Some(g), Some(b)) = (get("goods"), get("bill")) { if self.w.wants.is_empty() && (n.pron == "they" || self.kind(n).is_ok_and(|k| k.noun == g.2.noun && k.marks.iter().all(|m| g.2.marks.contains(m)))) { return Ok(b.1.clone()) } }
            }
        }
        if differ(n) && self.c.wh == Wh::No { return no("each of them can have a price of its own") }
        let q = if n.amt != Amt::No || n.det == "a" { self.qty(n)? } else if n.many || !n.pron.is_empty() { if n.det.is_empty() && n.pron.is_empty() { return no("how many of them was not said") } self.set(n)? } else { Q { v: Val::num(int(1)), kind: self.kind(n)? } };
        self.extras(n, &q)?;
        self.worth_of(&q)
    }
    pub fn worth_of(&mut self, q: &Q) -> R<Val> {
        let i = self.price(&q.kind, &q.v.dims, true)?.ok_or(Why::No("no price".into()))?;
        let Key::Price { kind, .. } = &self.w.lines[i].key else { unreachable!() };
        if self.w.lines[i].told[0] && q.v.p.constant().or(self.known(&q.v)).is_some_and(|n| !n.is_one()) && self.maybe_other(kind, &q.kind) { return open(format!("whether these are {} was not said", show(kind, true))) }
        Ok(self.level(i, false).mul(&q.v))
    }
    /// Does the kind have a price that was told for itself?
    pub fn told_price(&mut self, q: &Q) -> bool {
        matches!(self.price(&q.kind, &q.v.dims, false), Ok(Some(i)) if self.w.lines[i].told[0])
    }
    pub fn prices(&self) -> Vec<usize> {
        (0..self.w.lines.len()).filter(|i| matches!(self.w.lines[*i].key, Key::Price { .. })).collect()
    }
    /// "X costs 3 dollars", "the apples were 2 euros a kilo", "how much is a lamp"
    pub fn priced(&mut self, s: Option<Np>, o: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let ask = asks(o);
        let whole = s.as_ref().is_some_and(|s| s.pron == "it" || s.pron == "that" || s.pron == "this");
        if ask && !whole && o.more == 0 && self.prices().is_empty() && self.w.flows.iter().all(|f| f.event != "buy") {
            // "Sam paid with a 20 dollar bill and got 13 back. What did his lunch cost?"
            let v: Vec<Val> = self.w.flows.iter().filter(|f| f.event == "tender").map(|f| f.slots[1].1.clone()).collect();
            if let ([v], Some(n)) = (v.as_slice(), &s) { if !number_in(n) && t.plain() { self.silent(pps, t)?; self.w.note("the question: what was handed over less the change".into()); self.ask(v.clone(), None, Form::Number, ""); return Ok(()) } }
        }
        if let ([(noun, _, up)], true, [i]) = (self.w.extra.clone().as_slice(), ask && o.more == 0 && o.per == Per::No, self.prices().as_slice()) {
            // "How much does the lamp cost with the discount", "... now"
            let with = pps.iter().position(|p| ["with", "after", "including"].contains(&p.prep.as_str()) && p.np.noun == *noun && !number_in(&p.np));
            let same = match &s { Some(s) if !whole => !number_in(s) && { let k = self.kind(s)?; matches!(&self.w.lines[*i].key, Key::Price { kind, .. } if self.covers(&k, kind)) }, _ => whole };
            if same && !t.each && !t.first && (with.is_some() || t.now && !up) && self.w.flows.iter().all(|f| f.event != "buy") {
                if let Some(k) = with { pps.remove(k); }
                self.silent(pps, t)?;
                let v = self.level(*i, false);
                let v = self.with_extra(v);
                self.w.note(format!("the question: the price {} the {noun}", if *up { "with" } else { "less" }));
                let u = self.asked_unit();
                self.ask(v, u, Form::Number, "");
                return Ok(());
            }
        }
        if let ([_, ..], true) = (self.w.extra.as_slice(), ask) { return no("whether what comes on top is in this price is open") }
        if let Some(i) = pps.iter().position(|p| p.prep == "plus" && matches!(p.np.amt, Amt::Part(_))) { let p = pps.remove(i).np; self.on_top(&p)? }
        if !ask && self.c.wh == Wh::No && s.as_ref().is_some_and(|s| ["meal", "dinner", "lunch", "breakfast", "bill"].contains(&s.noun.as_str())) && c.verb == "come to" {
            if o.per != Per::No || o.more != 0 || !t.plain() || self.w.bill.is_some() { return no("this bill was not understood") }
            self.silent(pps, t)?;
            let q = self.qty(o)?;
            self.w.note(format!("the bill is {}", self.number(&q.v)));
            self.w.bill = Some(q.v);
            return Ok(());
        }
        if ask && whole && (t.all || s.as_ref().is_some_and(|s| s.pron == "that")) { return self.total(o, pps, t) }
        // "costs 3 euros more than the ruler", "costs twice as much as"
        if let (Some(s), true) = (&s, !ask && !whole && (o.more != 0 && matches!(o.amt, Amt::Unit(..)) || matches!(o.amt, Amt::Times(_)))) {
            if !t.plain() || t.joint { return no("how the prices compare was not understood") }
            let other = o.than.as_deref().cloned().or_else(|| Self::take(pps, "than"));
            self.silent(pps, t)?;
            let a = Adj { word: String::new(), deg: if o.more != 0 { Deg::More } else { Deg::As }, by: Np { more: 0, ..o.clone() }.amt, times: if let Amt::Times(r) = &o.amt { Some(r.clone()) } else { None }, ..Adj::default() };
            return self.price_compared(s, &a, other, o.more < 0);
        }
        if let (Some(s), true) = (&s, ask && o.more != 0) {
            let other = o.than.as_deref().cloned().or_else(|| Self::take(pps, "than"));
            self.silent(pps, t)?;
            return self.price_compared(s, &Adj { deg: Deg::More, by: o.amt.clone(), ..Adj::default() }, other, o.more < 0);
        }
        if let (true, Some(n)) = (ask && o.more == 0 && o.per == Per::No && t.plain() && !t.each && (t.all || t.joint) && self.w.flows.iter().filter(|f| f.event == "buy").count() == 1 && self.w.flows.iter().all(|f| f.event != "tender" && f.event != "sell"), &s) { if n.pron == "they" {
            self.silent(pps, t)?;
            let v = self.worth(n)?;
            let q = self.qty(&Np { noun: "money".into(), many: false, ..o.clone() })?;
            self.w.note("the question: the price of all that was bought".into());
            return self.equal(&q.v, &v);
        } }
        if let (true, Some(n)) = (ask && o.more == 0 && o.per == Per::No, &s) { if (["they", "both"].contains(&n.pron.as_str()) || n.det == "both" && n.noun.is_empty()) && (t.joint || n.det == "both" || n.pron == "both") {
            // "How much do they cost together": one of each
            let all = self.prices();
            if all.len() < 2 || !t.plain() || t.each || self.w.flows.iter().any(|f| f.event == "buy") || all.iter().any(|i| !matches!(&self.w.lines[*i].key, Key::Price { dims, .. } if dims.is_empty())) || (n.det == "both" || n.pron == "both") && all.len() != 2 { return no("what is bought together was not understood") }
            self.silent(pps, t)?;
            let v: Vec<Val> = all.iter().map(|i| self.level(*i, false)).collect();
            let v = self.sum(&v)?;
            self.w.note("the question: one of each together".into());
            let q = self.qty(&Np { noun: "money".into(), ..o.clone() })?;
            return self.equal(&q.v, &v);
        } }
        let s = match s.filter(|_| !whole) {
            Some(s) => s,
            None => {
                // The thing whose price was told
                let all = self.prices();
                let [i] = all.as_slice() else { return if all.is_empty() { open("the price before was not said") } else { no("the price of what?") } };
                let Key::Price { kind, .. } = &self.w.lines[*i].key else { return no("the price of what?") };
                Np { det: "the".into(), noun: kind.noun.clone(), marks: kind.marks.clone(), known: true, ..Np::default() }
            }
        };
        // "A ticket costs 35 euros for adults and 20 euros for children"
        let folk = |r: &Self, p: &Pp| p.prep == "for" && p.np.many && p.np.amt == Amt::No && p.np.det.is_empty() && p.np.own.is_none() && p.np.and.is_empty() && p.np.post.is_empty() && p.np.rel.is_empty() && p.np.of.is_none() && r.b.person(&p.np.noun);
        let one = |n: &Np| n.and.is_empty() && n.amt == Amt::No && !n.many && matches!(n.det.as_str(), "a" | "the") && n.of.is_none() && n.post.is_empty();
        if let (n, true, true) = (&s, !ask && c.wh == Wh::No && t.plain() && !t.each && o.more == 0 && o.per == Per::No && !c.not && c.modal.is_empty(), pps.iter().filter(|p| folk(self, p)).count() == 1) { if one(n) && ["ticket", "admission", "entry", "ride", "trip"].contains(&n.noun.as_str()) && o.and.is_empty() {
            let i = pps.iter().position(|p| folk(self, p)).unwrap();
            let k = pps.remove(i).np;
            self.silent(pps, t)?;
            let k = self.kind(&k)?;
            let v = self.cash(o)?;
            if v.v.dims != dim("money") { return no("a price is an amount of money") }
            let x = self.worth_of(&Q { v: Val::num(int(1)), kind: k.clone() })?;
            if let Some(i) = self.price(&k, &Dims::new(), false)? { if self.w.lines[i].told[0] { return no("two prices for the same people were not understood") } self.w.lines[i].told[0] = true }
            self.w.note(format!("the price for one {}: {}", show(&k, false), self.number(&v.v)));
            return self.equal(&x, &v.v);
        } }
        let mut per = self.per_unit(&o.per)?;
        // "0.75 euros for 100 g"
        if let (None, Per::No, Amt::No, Some(i), false) = (&per, &o.per, &s.amt, pps.iter().position(|p| p.prep == "for" && matches!(&p.np.amt, Amt::Unit(_, u) if u.dims != dim("money")) && p.np.noun.is_empty()), ask) { per = self.per_unit(&Per::Of(Box::new(pps.remove(i).np)))? }
        if !s.pron.is_empty() || !s.name.is_empty() || self.b.person(&s.noun) || self.b.flag(&s.noun, "when") { return no("what this costs was not understood") }
        if s.noun == "ticket" || pps.iter().any(|p| ["for", "to", "with", "after", "before", "from"].contains(&p.prep.as_str())) && !pps.is_empty() { if let Some(p) = pps.iter().find(|p| ["for", "with", "after", "before"].contains(&p.prep.as_str())) { return no(format!("what \"{}\" changes about the price was not understood", p.prep)) } }
        if self.b.fact(&s.noun, "attr").is_some() || self.b.flag(&s.noun, "event") && o.per != Per::No { return no("this has no price") }
        let stay = t.dur.take();
        let each = o.per == Per::Each || t.each || s.det == "each" || s.det == "every";
        let time = |d: &Dims| *d == dim("time") || *d == dim("year");
        if !t.plain() || matches!(&o.per, Per::Of(_)) && per.is_none() || self.w.shift.is_some() { return no("a price for a time was not understood") }
        self.silent(pps, t)?;
        let n = Np { per: Per::No, ..o.clone() };
        if n.more != 0 || !matches!(n.amt, Amt::Unit(..) | Amt::Ask | Amt::AskUnit(_) | Amt::Num(_)) { return no("how much it costs was not understood") }
        let plain = s.amt == Amt::No && !self.b.flag(&s.noun, "one thing") && s.det.is_empty() && s.many && s.and.is_empty();
        // For how long: "30 euros a night", and "we stay for a week"
        let timed: Vec<usize> = self.prices().into_iter().filter(|i| matches!(&self.w.lines[*i].key, Key::Price { dims, .. } if time(dims))).collect();
        if !ask && stay.is_some() { return no("a price for a time was not understood") }
        if let (true, [i], false) = (ask && per.is_none(), timed.as_slice(), each) {
            let Key::Price { kind, dims } = self.w.lines[*i].key.clone() else { unreachable!() };
            let k = self.kind(&s)?;
            if self.covers(&k, &kind) || self.covers(&kind, &k) {
                let d = match stay { Some(d) => d, None if s.noun.is_empty() && matches!(&s.amt, Amt::Unit(_, u) if time(&u.dims)) => self.qty(&s)?.v, None => { let mut v = self.w.told.clone(); v.retain(|v| time(&v.dims)); if let [d] = v.as_slice() { d.clone() } else { return open("for how long that is was not said") } } };
                let v = self.level(*i, false).mul(&if d.dims == dims { d } else { self.years(&d, &dims)? });
                let q = self.qty(&Np { noun: "money".into(), many: false, ..n })?;
                self.w.note(format!("the question: the price of one {} for that time", show(&kind, false)));
                return self.equal(&q.v, &v);
            }
        }
        if stay.is_some() { return no("a price for a time was not understood") }
        let cost = if let Some((x, d)) = per {
            if !s.and.is_empty() || matches!(s.amt, Amt::Num(_)) { return no("what has this price was not understood") }
            let k = self.kind(&s)?;
            let i = self.price(&k, &d, true)?.ok_or(Why::No("no price".into()))?;
            self.level(i, false).mul(&Val::of(x, d))
        } else if each || plain {
            if plain && !each { return no("whether that is the price of one or of all is open") }
            if !s.and.is_empty() || self.b.flag(&s.noun, "mass") && !s.many { return no("each of what?") }
            let k = self.kind(&Np { amt: Amt::No, of: None, ..s.clone() })?;
            if let (Amt::Num(x), false) = (&s.amt, ask) { self.there(&Q { v: Val::num(x.clone()), kind: k.clone() })? }
            self.worth_of(&Q { v: Val::num(int(1)), kind: k })?
        } else { self.worth(&s)? };
        let l = cost.p.vars().iter().find_map(|v| (0..self.w.lines.len()).rev().find(|i| matches!(self.w.lines[*i].key, Key::Price { .. }) && self.w.lines[*i].lv.last().is_some_and(|x| x.p.vars() == [*v])));
        if ask && s.and.is_empty() && !matches!(s.amt, Amt::Unit(..)) {
            // The price of one from the price of a pack
            let k = self.kind(&Np { of: None, ..s.clone() })?;
            let old = self.price(&k, &Dims::new(), false)?.filter(|i| self.w.lines[*i].told[0]);
            let packs: Vec<Rate> = self.w.rates.iter().filter(|r| old.is_none() && self.covers(&k, &r.of) && r.val.dims.is_empty()).cloned().collect();
            if let ([r], Some(i)) = (packs.as_slice(), self.price(&k, &Dims::new(), true)?) {
                let one = self.level(i, false);
                if let Some(j) = self.price(&r.per, &Dims::new(), false)?.filter(|j| self.w.lines[*j].told[0]) { let p = self.level(j, false); self.assume(&one.mul(&r.val), &p, "Each one in it costs the same.")? }
            }
        }
        let q = if ask { self.qty(&Np { noun: "money".into(), many: false, ..n })? } else { self.cash(&n)? };
        if q.v.dims != dim("money") { return no("a price is an amount of money") }
        let name = self.what(&s);
        if ask {
            let mut cost = cost;
            if c.tense == Tense::Past && !t.first && self.w.lines.iter().any(|l| matches!(l.key, Key::Price { .. }) && l.changed) { return no("whether the price before or after is asked is open") }
            if t.first { let all = self.prices(); let [i] = all.as_slice() else { return no("the price of what?") }; cost = self.level(*i, true) }
            self.w.note(format!("the question: the price of {name}{}", if t.first { " at first" } else { "" }));
            return self.equal(&q.v, &cost);
        }
        self.w.note(format!("the price of {name}{} is {}", if each { ", each" } else { "" }, self.number(&q.v)));
        self.w.kind = if s.and.is_empty() && !s.noun.is_empty() && !matches!(s.amt, Amt::Unit(..)) && s.of.as_ref().is_none_or(|o| o.amt == Amt::No) { self.kind(&s).ok() }
            // "A litre of petrol costs 1.60 dollars. She buys 35 litres"
            else if let (true, Amt::Unit(..), Some(o)) = (s.and.is_empty(), &s.amt, s.of.as_ref().filter(|o| o.amt == Amt::No && !o.noun.is_empty())) { self.kind(o).ok() } else { None };
        // "Nora's phone plan costs 18 dollars": Nora is there
        if let Some(o) = s.own.as_ref().filter(|o| !o.name.is_empty()) { let s = std::mem::take(&mut self.subject); let e = self.ent(o)?; self.subject = s; self.topic(e) }
        let past = c.tense == Tense::Past;
        if let (Some(l), true) = (l, s.and.is_empty()) {
            let x = &mut self.w.lines[l];
            // "It was 40 dollars, now it is 42"
            if x.told.last() == Some(&true) && x.past != past || t.now && x.told.last() == Some(&true) {
                if past { return no("which price came first is open") }
                x.lv.push(q.v);
                x.told.push(true);
                x.changed = true;
                x.past = past;
                return Ok(());
            }
            if t.first && x.changed { let v = x.lv[0].clone(); return self.equal(&v, &q.v) }
            *x.told.last_mut().unwrap() = true;
            x.past = past;
        }
        self.equal(&cost, &q.v)
    }
    pub(super) fn what(&self, n: &Np) -> String {
        if !n.and.is_empty() { return n.and.iter().map(|x| self.what(x)).collect::<Vec<_>>().join(" and ") }
        let many = n.many || matches!(&n.amt, Amt::Num(x) if !x.is_one());
        let k = self.kind(n).map_or(n.pron.clone(), |k| show(&k, many));
        match &n.amt { Amt::Num(x) => format!("{x} {k}"), Amt::Unit(x, u) => format!("{x} {} of {k}", u.many), _ => format!("{} {k}", if many { "the" } else { "one" }) }
    }
    pub fn price_compared(&mut self, s: &Np, a: &Adj, other: Option<Np>, less: bool) -> R<()> {
        if !s.pron.is_empty() || !matches!(a.deg, Deg::More | Deg::As) || s.amt != Amt::No || s.many && s.det != "the" || self.w.shift.is_some() { return no("how the prices compare was not understood") }
        let d = Dims::new();
        let k = self.kind(s)?;
        let Some(i) = self.price(&k, &d, true)? else { return no("no price") };
        let mine = self.level(i, false);
        let o = match other {
            Some(o) => { let k = self.kind(&o)?; self.price(&k, &d, true)?.ok_or(Why::No("no price".into()))? }
            None => { let all: Vec<usize> = self.prices().into_iter().filter(|j| *j != i).collect(); if all.is_empty() { return no("cheaper than what?") } let k = self.pick(all.len()); all[k] }
        };
        if o == i { return no("a price is compared with itself") }
        let theirs = self.level(o, false);
        let sign = if less { -1 } else { 1 };
        if matches!(a.by, Amt::Ask | Amt::AskUnit(_)) {
            let v = self.plus(&mine, &theirs, -1)?.times(&int(sign));
            self.w.note("the question: how far the two prices are apart".into());
            self.ask(v, None, Form::Number, "");
            return Ok(());
        }
        let v = match (&a.by, &a.times) {
            (_, Some(r)) if a.deg == Deg::As => theirs.times(r),
            (Amt::Part(r), _) if a.deg == Deg::More => theirs.times(&(&int(1) + &(r * &int(sign)))),
            (Amt::Unit(x, u), _) if a.deg == Deg::More => { if u.dims != dim("money") { return no("a price is an amount of money") } self.money(&u.name)?; self.plus(&theirs, &Val::of(x * &u.size, u.dims.clone()), sign)? }
            _ => return no("how much more was not said"),
        };
        self.w.lines[i].told[0] = true;
        self.w.note(format!("the price of {} from the other price", show(&k, false)));
        self.equal(&mine, &v)
    }
}
