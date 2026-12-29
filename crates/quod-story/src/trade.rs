//! Prices and bills, packs and shares, and values that rise or fall.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::order::Phase;
use crate::refer::*;
use crate::solve::Whole;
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
    fn worth(&mut self, n: &Np) -> R<Val> {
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
    fn what(&self, n: &Np) -> String {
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
    /// "Mia has saved 40 euros": that is all she has, if nothing else was told of her money
    pub fn savings(&mut self, i: usize) -> R<()> {
        let l = &self.w.lines[i];
        let Key::Stock { who: Some(w), kind } = &l.key else { return Ok(()) };
        if kind.noun != "money" || l.told.contains(&true) || self.w.flows.iter().any(|f| f.habit) || self.w.flows.iter().find(|f| f.who == [*w] || f.to == [*w]).is_none_or(|f| f.verb != "save" || !f.tags.is_empty()) { return Ok(()) }
        let x = l.lv[0].clone();
        if x.p.constant().is_some() || self.known(&x).is_some() { return Ok(()) }
        self.assume(&x, &Val::of(int(0), dim("money")), "There is no other money than what was saved.")
    }
    /// "Noah earned 45 dollars and spent 15. How much is left?": left of what came in, if nothing was told of other money
    pub fn earnings(&mut self, i: usize) -> R<()> {
        let l = &self.w.lines[i];
        let Key::Stock { who: Some(w), kind } = &l.key else { return Ok(()) };
        if kind.noun != "money" || l.told.contains(&true) || self.w.flows.iter().any(|f| f.habit || !f.tags.is_empty()) { return Ok(()) }
        let first = self.w.flows.iter().find(|f| f.who == [*w] || f.to == [*w]);
        if first.is_none_or(|f| !(f.event == "earn" && f.who == [*w] && l.past || f.event == "move" && f.to == [*w] && f.who != [*w])) { return Ok(()) }
        let x = l.lv[0].clone();
        if x.p.constant().is_some() || self.known(&x).is_some() { return Ok(()) }
        self.assume(&x, &Val::of(int(0), dim("money")), "Left of what came in: of other money the story says nothing.")
    }
    /// All that has to be paid in the story
    pub fn bill(&mut self, who: Option<&[usize]>) -> R<Val> {
        let mut v = vec![];
        for f in &self.w.flows {
            if f.habit || who.is_some_and(|w| !f.who.is_empty() && w != f.who) { continue }
            for s in &f.slots { if s.0 == "bill" && f.event == "buy" || s.0 == "goods" && f.event == "spend" { v.push(s.1.clone()) } else if s.0 == "bill" && f.event == "back" { v.push(s.1.times(&int(-1))) } }
            // "The shop only has 3 mugs"
            if f.event == "buy" { for s in f.slots.iter().filter(|s| s.0 == "goods") { for l in &self.w.lines { if let Key::Stock { who: Some(h), kind } = &l.key {
                if !self.w.ents[*h].person && self.covers(&s.2, kind) && l.lv[0].dims == s.1.dims { if let (Some(a), Some(b)) = (self.known(&l.lv[0]).or(l.lv[0].p.constant()), self.known(&s.1).or(s.1.p.constant())) { if a < b { return no("whether so many can be bought is open") } } }
            } } } }
        }
        for (w, k, n) in self.w.wants.clone() {
            if who.is_some_and(|x| !w.is_empty() && x != w) { continue }
            if !v.is_empty() { return no("what is wanted and what is bought together was not understood") }
            // What somebody has already need not be bought
            let own: Vec<usize> = self.stocks(Some(&w), &k, Some(&n.dims)).into_iter().filter(|i| self.w.lines[*i].told.contains(&true)).collect();
            let n = match own.as_slice() {
                [] => n,
                [i] if !self.w.wished => { let have = self.level(*i, false); let m = self.unknown(&format!("{} that are missing", show(&k, true)), &n.dims); let v = self.plus(&n, &have, -1)?; self.assume(&m, &v, "Only what is missing is bought.")?; m }
                _ => return no("whether those that are there already count was not said"),
            };
            // Whole packs are bought
            let r = self.w.rates.iter().find(|r| r.sold && (self.covers(&r.of, &k) || self.covers(&k, &r.of))).cloned();
            if let Some(r) = r {
                let p = self.boxes(&r.per, Some(Q { v: n, kind: k }), true)?;
                v.push(self.worth_of(&Q { v: p, kind: r.per })?);
            } else { v.push(self.worth_of(&Q { v: n, kind: k })?) }
        }
        if v.is_empty() && who.is_none_or(|w| w.iter().all(|w| self.w.ents[*w].many || self.b.flag(&self.w.ents[*w].noun, "group"))) {
            // Everybody who is there pays his price
            let mut all = vec![];
            let mut paid = vec![];
            for i in self.prices() {
                let Key::Price { mut kind, dims } = self.w.lines[i].key.clone() else { continue };
                // "An adult ticket", "a ticket for children": who goes in with it
                if let ("ticket", [m]) = (kind.noun.as_str(), kind.marks.as_slice()) { let m = m.trim_start_matches("for ").to_string(); if self.b.person(&m) { kind = Kind { noun: m, marks: vec![] } } }
                if !dims.is_empty() || !self.b.person(&kind.noun) { all.clear(); break }
                let n = self.stocks(None, &kind, Some(&dims));
                let [n] = n.as_slice() else { all.clear(); break };
                paid.push(*n);
                all.push(self.level(i, false).mul(&self.level(*n, false)));
            }
            // Children whose price nobody told
            if !all.is_empty() && self.w.lines.iter().enumerate().any(|(i, l)| matches!(&l.key, Key::Stock { kind, .. } if self.b.person(&kind.noun)) && !paid.contains(&i)) { return open("what the others pay was not said") }
            v = all;
        }
        if let Some(b) = self.w.bill.clone() { if !v.is_empty() { return no("a bill and what is bought together were not understood") } v.push(b) }
        if v.is_empty() && !self.w.extra.is_empty() { if let [i] = self.prices()[..] { v.push(self.level(i, false)) } }
        if v.is_empty() { return open("what has to be paid was not said") }
        if v.len() > 1 && self.w.asking { self.one_place(&[])? }
        let v = self.sum(&v)?;
        Ok(self.with_extra(v))
    }
    pub fn total(&mut self, o: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        if !asks(o) || o.more != 0 || o.per != Per::No || !t.plain() { return no("a bill that is told was not understood") }
        self.silent(pps, t)?;
        if self.w.flows.iter().any(|f| matches!(f.event.as_str(), "tender" | "sell")) { return no("which amount is asked is open") }
        let v = self.bill(None)?;
        let q = self.qty(&Np { noun: "money".into(), many: false, ..o.clone() })?;
        self.w.note("the question: all that has to be paid".into());
        self.equal(&q.v, &v)
    }
    /// A year is 12 months, and for a price also 52 weeks or 365 days are said: only months and years fit together exactly
    fn years(&self, _: &Val, _: &Dims) -> R<Val> {
        no("how many days or weeks this time has is open")
    }
    /// "How many still fit in": what it holds less what is in it
    pub fn room(&mut self, goods: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let Some(g) = goods.filter(asks) else { return no("what fits was not understood") };
        if !t.plain() || self.c.not || !["can", "could"].contains(&self.c.modal.as_str()) && g.more == 0 && !self.c.verb.starts_with("fit") { return no("what fits was not understood") }
        self.silent(pps, t)?;
        let q = self.qty(&Np { more: 0, ..g })?;
        let fits: Vec<Rate> = self.w.rates.iter().filter(|r| (r.cap || r.of.noun.is_empty()) && r.val.dims == q.v.dims && (r.of.noun.is_empty() || self.covers(&q.kind, &r.of) || self.covers(&r.of, &q.kind) || q.kind.noun.is_empty())).cloned().collect();
        let [r] = fits.as_slice() else { return open("how much fits in was not said") };
        let mut v = vec![];
        for l in &self.w.lines { if let Key::Stock { who: Some(h), .. } = &l.key { if self.w.ents[*h].noun == r.per.noun && l.lv[0].dims == q.v.dims && l.lv.last() != Some(&r.val) && l.told.contains(&true) { v.push(l.lv.last().unwrap().clone()) } } }
        let [x] = v.as_slice() else { return open("how much is in it already was not said") };
        let v = self.plus(&r.val, x, -1)?;
        self.w.note("the question: what it holds less what is in it".into());
        self.equal(&q.v, &v)
    }
    /// What was sold less what was bought, if it was the same
    pub fn profit(&mut self, g: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.silent(pps, t)?;
        if g.more != 0 || g.per != Per::No || !t.plain() || t.each { return no("which profit is asked was not understood") }
        let of = |e: &str| -> Vec<Flow> { self.w.flows.iter().filter(|f| f.event == e).cloned().collect() };
        let (b, s) = (of("buy"), of("sell"));
        let ([b], [s]) = (b.as_slice(), s.as_slice()) else { return open("what was paid and what was got for the same things was not said") };
        let get = |f: &Flow, n: &str| f.slots.iter().find(|x| x.0 == n).cloned();
        let (Some(gb), Some(gs), Some(pb), Some(ps)) = (get(b, "goods"), get(s, "goods"), get(b, "bill"), get(s, "bill")) else { return open("what was paid and what was got for the same things was not said") };
        if self.w.flows.len() != 2 || b.habit || s.habit || b.who != s.who || gb.2 != gs.2 { return no("whether all that was bought was sold is open") }
        let d = self.plus(&gb.1, &gs.1, -1)?;
        match d.p.constant() { Some(x) if x.is_zero() => {} Some(_) => return no("whether all that was bought was sold is open"), None => self.assume(&d, &Val::num(int(0)), "What was sold is what was bought.")? }
        let v = self.plus(&ps.1, &pb.1, -1)?.times(&int(if g.noun == "loss" { -1 } else { 1 }));
        let q = self.qty(&Np { noun: "money".into(), many: false, ..g.clone() })?;
        self.w.note("the question: what was got less what was paid".into());
        self.equal(&q.v, &v)
    }
    pub fn change_asked(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.silent(pps, t)?;
        let v: Vec<Val> = self.w.flows.iter().filter(|f| f.event == "tender").flat_map(|f| f.slots.iter().filter(|s| s.0 == "change").map(|s| s.1.clone())).collect();
        let [x] = v.as_slice() else { return open("with what was paid was not said") };
        self.w.note("the question: the change, what was handed over less the bill".into());
        let u = self.asked_unit();
        self.ask(x.clone(), u, Form::Number, "");
        Ok(())
    }
    pub fn pay(&mut self, who: Option<Np>, bill: Option<Np>, goods: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let w = self.who(who.as_ref())?;
        let Some(o) = bill else { return no("how much was paid was not said") };
        // "How much do 3 children pay?", when the price for one child was told
        if let (true, Some(n), None, true) = (asks(&o) && o.per == Per::No && o.more == 0 && t.plain() && !t.each && !self.c.not && self.w.flows.is_empty() && self.w.packs.is_empty(), &who, &goods, matches!(self.c.modal.as_str(), "" | "must" | "will")) {
            if matches!(n.amt, Amt::Num(_)) && n.and.is_empty() && n.of.is_none() && n.det.is_empty() && !n.other && n.post.is_empty() && n.rel.is_empty() && self.b.person(&n.noun) {
                let q = self.qty(n)?;
                if self.told_price(&q) {
                    self.silent(pps, t)?;
                    let v = self.worth_of(&q)?;
                    let x = self.qty(&Np { noun: "money".into(), many: false, ..o })?;
                    self.w.note(format!("the question: the price for {}", self.much(&q.v, &q.kind)));
                    return self.equal(&x.v, &v);
                }
            }
        }
        // "They share the bill. How much does each of them pay?"
        if let (true, [p], Some(n), None, true) = (asks(&o) && o.per == Per::No && o.more == 0 && t.plain() && !self.c.not, self.w.packs.as_slice(), &who, &goods, matches!(self.c.modal.as_str(), "" | "must" | "will")) {
            let one = n.det == "each" && n.and.is_empty() && n.post.is_empty() && (n.noun.is_empty() && n.of.as_ref().is_some_and(|x| x.pron == "them") || self.kind(&Np { of: None, ..n.clone() }).is_ok_and(|k| k == p.into));
            if one && p.of.noun == "money" && self.b.person(&p.into.noun) && p.with.is_none() && self.w.flows.len() == p.flows {
                let v = p.per.clone();
                self.silent(pps, t)?;
                let q = self.qty(&Np { noun: "money".into(), many: false, ..o })?;
                self.w.note("the question: the part of the bill for each".into());
                return self.equal(&q.v, &v);
            }
        }
        // "How much does she pay in 5 months?", at a price for every month
        let timed = asks(&o) && goods.is_none() && t.dur.is_some() && t.per.is_none() && !t.first && !t.now && self.prices().iter().any(|i| matches!(&self.w.lines[*i].key, Key::Price { dims, .. } if !dims.is_empty()));
        if o.per != Per::No || o.more != 0 || !t.plain() && !timed || t.each || t.left || who.as_ref().is_some_and(|w| w.det == "each" || w.of.is_some() || matches!(w.amt, Amt::Num(_))) { return no("what is paid for a time or by each was not understood") }
        if !matches!(self.c.modal.as_str(), "" | "must" | "will" | "would") { return no("whether that is paid is open") }
        let coin = Kind { noun: "money".into(), marks: vec![] };
        self.silent(pps, t)?;
        if asks(&o) {
            let v = match &goods { Some(g) => self.worth(g)?, None => { if self.w.flows.iter().any(|f| f.event == "tender") { return no("which amount is asked is open") }
                // "Ahmed pays 80 dollars. How much does he still have to pay?"
                let paid: Vec<Val> = self.w.flows.iter().filter(|f| f.verb == "pay" && !f.habit).flat_map(|f| f.slots.iter().map(|s| s.1.clone())).collect();
                if self.w.flows.iter().any(|f| f.verb == "pay" && f.who != w) { return open("who pays which part was not said") }
                if !paid.is_empty() && (self.c.modal == "must" || self.c.advs.iter().any(|a| a == "still")) {
                    let goods: Vec<Val> = self.w.flows.iter().filter(|f| f.event == "buy" && !f.habit).flat_map(|f| f.slots.iter().filter(|s| s.0 == "bill").map(|s| s.1.clone())).collect();
                    let all = match (goods.as_slice(), self.prices().as_slice(), &self.w.bill) { ([], [], Some(b)) => b.clone(), ([b], _, None) => b.clone(), ([], [i], None) => self.level(*i, false), _ => return open("how much has to be paid in all was not said") };
                    let s = self.sum(&paid)?;
                    self.plus(&all, &s, -1)?
                } else {
                    // "The plan costs 18 dollars a month. How much does she pay in a year?"
                    let timed: Vec<(usize, Dims)> = self.prices().into_iter().filter_map(|i| match &self.w.lines[i].key { Key::Price { dims, .. } if *dims == dim("time") || *dims == dim("year") => Some((i, dims.clone())), _ => None }).collect();
                    let v = match (timed.as_slice(), &t.dur) {
                        ([(i, dims)], Some(d)) if self.prices().len() == 1 && self.w.flows.is_empty() && self.w.wants.is_empty() => { if d.dims != *dims { return self.years(d, dims).map(|_| ()) } Some(self.level(*i, false).mul(d)) }
                        (_, Some(_)) => return no("what is paid in this time was not understood"),
                        _ => None,
                    };
                    // "A sofa costs 600 dollars. She gets a discount of 60 dollars. How much does she pay?"
                    let cheap = match self.prices().as_slice() { [i] if self.w.flows.is_empty() && self.w.wants.is_empty() && self.w.bill.is_none() && self.w.lines[*i].fell && self.w.lines[*i].changed && w.len() == 1 && matches!(&self.w.lines[*i].key, Key::Price { dims, .. } if dims.is_empty()) && self.w.lines.len() == 1 => Some(self.level(*i, false)), _ => None };
                    match v.or(cheap) { Some(v) => v, None => self.bill(Some(&w))? }
                }
            } };
            let q = self.qty(&Np { noun: "money".into(), many: false, ..o })?;
            self.w.note(match &goods { Some(g) => format!("the question: the price of {}", self.what(g)), None => "the question: all that has to be paid".into() });
            return self.equal(&q.v, &v);
        }
        self.w.kind = self.w.kind.take().filter(|_| !matches!(o.amt, Amt::Num(_))).or(if matches!(o.amt, Amt::Num(_)) { Some(coin.clone()) } else { None });
        // "Adults pay 12 pounds and children 5 pounds"
        if let (Some(n), None, false) = (&who, &goods, t.joint) { if n.det.is_empty() && n.many && n.amt == Amt::No && n.pron.is_empty() && n.name.is_empty() && n.own.is_none() && n.and.is_empty() {
            let k = self.kind(n)?;
            let v = self.cash(&o)?;
            if v.v.dims != dim("money") { return no("what is paid is an amount of money") }
            let c = self.worth_of(&Q { v: Val::num(int(1)), kind: k.clone() })?;
            if let Some(i) = self.price(&k, &Dims::new(), false)? { self.w.lines[i].told[0] = true }
            self.w.kind = Some(coin);
            self.w.note(format!("the price for one {}: {}", show(&k, false), self.number(&v.v)));
            return self.equal(&c, &v.v);
        } }
        let q = self.qty(&o)?;
        if q.v.dims != dim("money") { return no("what is paid is an amount of money") }
        let v = self.told_var(&format!("what {} pays", self.calls(&w)), &q.v)?;
        if let Some(g) = &goods { if g.amt != Amt::No || g.det == "a" { let x = self.worth(g)?; self.equal(&x, &v)? } else { if number_in(g) { return no("what this is paid for was not understood") } t.tags.push(g.noun.clone()) } }
        if t.joint && goods.is_none() {
            // "We paid 20 euros in total": the bill for all that was bought
            let b = self.bill(Some(&w))?;
            self.w.note(format!("all together cost {}", self.number(&q.v)));
            return self.equal(&b, &v);
        }
        self.w.kind = Some(coin.clone());
        self.w.note(format!("{} pays {}", self.calls(&w), self.number(&q.v)));
        if let [x] = w.as_slice() { if let Some(i) = self.stock(Some(*x), &coin, &dim("money"))? { self.change(i, &v, false, t)? } }
        self.w.flows.push(Flow { event: "spend".into(), verb: "pay".into(), who: w, slots: vec![("goods".into(), v, coin)], tags: t.tags.clone(), habit: false, to: vec![], clock: None });
        Ok(())
    }
    pub fn tender(&mut self, who: Option<Np>, hand: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let w = self.who(who.as_ref())?;
        let Some(h) = hand else { return no("with what was paid was not said") };
        let q = self.qty(&h)?;
        if q.v.dims != dim("money") || asks(&h) || !t.plain() { return no("this is not paid with") }
        self.silent(pps, t)?;
        let hand = self.told_var("what is handed over", &q.v)?;
        let mut b = self.bill(Some(&w));
        // "His wife pays": for what he bought, if nobody else bought anything
        if matches!(b, Err(Why::Open(_))) {
            let mut who: Vec<Vec<usize>> = self.w.flows.iter().filter(|f| f.event == "buy" && !f.habit).map(|f| f.who.clone()).collect();
            who.dedup();
            if let [x] = who.as_slice() {
                let all = self.bill(Some(&x.clone()))?;
                let v = self.unknown("the bill that is paid", &dim("money"));
                self.assume(&v, &all, &format!("{} pays for what {} bought.", self.calls(&w), self.calls(x)))?;
                b = Ok(v);
            }
        }
        let b2 = self.unknown("the bill", &dim("money"));
        match b {
            Ok(b) => if !self.w.equal(&b2, &b, From::Rule) { return no("a bill is an amount of money") },
            // What was bought is told later or asked for
            Err(Why::Open(_)) => if let [i] = self.prices()[..] {
                let p = self.level(i, false);
                self.assume(&b2, &p, &format!("One {} is bought.", self.line_name(i).trim_start_matches("price of ").trim_start_matches("a ")))?
            },
            Err(e) => return Err(e),
        }
        let c = self.unknown("the change", &dim("money"));
        let s = self.plus(&b2, &c, 1)?;
        if !self.w.equal(&hand, &s, From::Rule) { return no("this is not paid with") }
        self.w.note(format!("{} hands over {}; the change is what is left of it after the bill", self.calls(&w), self.number(&q.v)));
        self.w.flows.push(Flow { event: "tender".into(), verb: "change".into(), who: w, slots: vec![("change".into(), c, Kind { noun: "change".into(), marks: vec![] }), ("paid".into(), b2, Kind { noun: "bill".into(), marks: vec![] })], tags: vec![], habit: false, to: vec![], clock: None });
        Ok(())
    }
    // ---------------------------------------------------------------- boxes and shares
    /// Things of `a` into `b`: total = boxes * in each + left over
    pub fn pack(&mut self, a: Q, b: Q, per: Option<Val>) -> R<usize> {
        let (count_known, per_known) = (!self.is_asked(&b.v), per.is_some());
        let n = if a.kind.noun.is_empty() { "amount".into() } else { show(&a.kind, true) };
        let per = per.unwrap_or_else(|| self.w.var(&format!("{n} for one {}", show(&b.kind, false)), &a.v.dims, a.v.dims.is_empty()));
        let rest = self.w.var(&format!("{n} left over"), &a.v.dims, a.v.dims.is_empty());
        let sum = self.plus(&per.mul(&b.v), &rest, 1)?;
        if !self.w.equal(&a.v, &sum, From::Rule) { return no("these do not measure the same") }
        self.w.packs.push(Pack { of: a.kind, into: b.kind, total: a.v, count: b.v, per, rest, count_known, per_known, up: false, rest_asked: false, with: None, flows: self.w.flows.len() });
        Ok(self.w.packs.len() - 1)
    }
    /// How many boxes: from what goes into one and how much there is
    pub fn boxes(&mut self, k: &Kind, total: Option<Q>, up: bool) -> R<Val> {
        if total.is_none() { if let Some(p) = self.w.packs.iter().find(|p| self.covers(k, &p.into)) { return Ok(p.count.clone()) } }
        let rates: Vec<Rate> = self.w.rates.iter().filter(|r| self.covers(k, &r.per) || self.covers(&r.per, k)).cloned().collect();
        let mut fits = vec![];
        for r in rates {
            match &total {
                Some(q) => if q.v.dims == r.val.dims && (self.covers(&r.of, &q.kind) || self.covers(&q.kind, &r.of) || !r.val.dims.is_empty() && (r.of.noun.is_empty() || q.kind.noun.is_empty())) { fits.push((r, q.v.clone())) },
                None => {
                    let any = Kind { noun: String::new(), marks: vec![] };
                    let of = if r.of.noun.is_empty() { any } else { r.of.clone() };
                    let full = |i: &usize| matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].noun == r.per.noun);
                    let mut all: Vec<Val> = self.stocks(None, &of, Some(&r.val.dims)).iter().filter(|i| !full(i)).map(|i| self.level(*i, false)).collect();
                    if of.noun.is_empty() { all.extend(self.w.lines.iter().filter(|l| matches!(l.key, Key::Stock { .. }) && l.lv[0].dims == r.val.dims).map(|l| l.now().clone())) }
                    all.extend(self.w.wants.iter().filter(|w| (self.covers(&r.of, &w.1) || r.of.noun.is_empty()) && w.2.dims == r.val.dims).map(|w| w.2.clone()));
                    all.dedup();
                    // A full box is no stock that boxes are made from
                    all.retain(|v| v.p != r.val.p);
                    for v in all { fits.push((r.clone(), v)) }
                }
            }
        }
        if fits.is_empty() { return open(format!("how much there is for one {} or in all was not said", show(k, false))) }
        let i = self.pick(fits.len());
        let (r, v) = fits.swap_remove(i);
        let count = self.whole(&format!("number of {}", show(k, true)));
        if up || self.w.up && !self.w.down {
            self.w.wholes.push(Whole { q: count.p.vars()[0], a: v.p.clone(), b: r.val.p.clone(), up: true });
            let rest = self.plus(&r.val.mul(&count), &v, -1)?;
            self.w.packs.push(Pack { of: r.of, into: r.per, total: v, count: count.clone(), per: r.val, rest, count_known: true, per_known: true, up: true, rest_asked: false, with: None, flows: self.w.flows.len() });
        } else {
            let p = self.pack(Q { v, kind: r.of }, Q { v: count.clone(), kind: r.per }, Some(r.val))?;
            self.w.packs[p].count_known = false;
        }
        Ok(count)
    }
    pub fn hold(&mut self, what: Option<Np>, goods: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let (Some(b), Some(mut g)) = (what, goods) else { return no("what holds what was not said") };
        if asks(&b) || !b.and.is_empty() || !b.name.is_empty() || self.b.person(&b.noun) || !b.pron.is_empty() && b.pron != "it" && b.pron != "they" { return no("what holds this was not understood") }
        let each = b.det == "each" || b.det == "every" || t.each || g.per == Per::Each;
        if g.per == Per::Each { g.per = Per::No }
        if g.per != Per::No || g.more != 0 || !t.plain() { return no("how much this holds was not understood") }
        self.silent(pps, t)?;
        let ask = asks(&g);
        let c_verb = self.c.verb.clone();
        let n = if !b.pron.is_empty() {
            let Some(k) = self.w.rates.last().map(|r| r.per.clone()) else { return no("what this means is open") };
            Q { v: self.count(&k).unwrap_or(Val::num(int(1))), kind: k }
        } else if each && b.amt == Amt::No || !b.many && b.amt == Amt::No { Q { v: Val::num(int(1)), kind: self.kind(&Np { of: b.of.clone().filter(|o| o.amt == Amt::No), ..b.clone() })? } } else { self.qty(&Np { of: None, ..b.clone() })? };
        let one = n.v.p.constant() == Some(Rat::one());
        // "How much does a bottle hold" is no question about how many bottles there are
        let q = self.qty(&g)?;
        if q.v.dims == dim("money") || q.v.dims == dim("time") || c_verb == "cover" && q.v.dims != crate::words::join(&dim("len"), &dim("len"), 1) { return no("what this holds was not understood") }
        if ask {
            let Some(r) = self.rate_of(&q.kind, &n.kind, &q.v.dims) else { return open("what one of them holds was not said") };
            self.w.note(format!("the question: what {} hold", self.much(&n.v, &n.kind)));
            return self.equal(&q.v, &if each && !t.all { r } else { r.mul(&n.v) });
        }
        if !each && !one { return no("whether each holds that or all together is open") }
        if each && !one { self.there(&n)? }
        // "A tank holds 500 litres. It already contains 180": so much is in it
        if let ("contain", "", true, [r]) = (c_verb.as_str(), self.c.modal.as_str(), one && !each, self.w.rates.iter().filter(|r| r.cap && !r.room && r.per == n.kind && r.val.dims == q.v.dims).cloned().collect::<Vec<_>>().as_slice()) {
            let _ = r;
            if !q.v.dims.is_empty() || self.c.advs.iter().any(|a| a == "already") {
                let who = self.thing(&Np { amt: Amt::No, ..b.clone() })?;
                // What it can hold is not what is in it
                self.w.lines.retain(|l| !matches!(&l.key, Key::Stock { who: Some(h), .. } if *h == who && l.lv.len() == 1));
                self.w.kind = Some(q.kind.clone());
                return self.tell(&[who], q, &When::default(), false);
            }
        }
        // "It is half full. It holds 90 litres": now its size is known
        if let Some(r) = self.w.rates.iter().find(|r| r.per == n.kind && r.of.noun.is_empty() && r.val.dims == q.v.dims).cloned() {
            self.w.kind = Some(q.kind.clone());
            self.w.note(format!("what one {} holds: {}", show(&n.kind, false), self.number(&q.v)));
            return self.equal(&r.val, &q.v);
        }
        self.w.kind = Some(q.kind.clone());
        self.rate(q.kind.clone(), n.kind, q.v)?;
        if ["can", "could"].contains(&self.c.modal.as_str()) { if let Some(r) = self.w.rates.last_mut() { r.room = true } }
        if let Some(r) = self.w.rates.last_mut() { r.cap = true }
        if !each && b.amt == Amt::No && !q.kind.noun.is_empty() && !["can", "could"].contains(&self.c.modal.as_str()) { let e = self.thing(&b)?; self.full(e, &q.kind) }
        else if !each && b.amt == Amt::No && b.pron.is_empty() { self.thing(&Np { of: None, ..b.clone() })?; }
        Ok(())
    }
    pub fn need(&mut self, who: Option<Np>, goods: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let Some(g) = goods else { return no("what is needed was not said") };
        // "needs 6 litres of petrol per 100 km"
        let mut g = g;
        if let (Per::No, Some(i)) = (&g.per, pps.iter().position(|p| p.prep == "per" && matches!(&p.np.amt, Amt::Unit(_, u) if u.dims == dim("len")))) { let n = pps.remove(i).np; g.per = Per::Of(Box::new(n)) }
        if let (Some((x, d)), Wh::No, true) = (self.per_unit(&g.per)?, c.wh, t.plain() && !asks(&g) && g.more == 0) { if d == dim("len") && !c.not && c.modal.is_empty() {
            let w = self.who(who.as_ref())?;
            if let Per::Of(n) = &g.per { self.hear(n) }
            self.hear(&g);
            let q = self.qty(&Np { per: Per::No, ..g.clone() })?;
            self.silent(pps, t)?;
            if w.len() != 1 || q.kind.noun.is_empty() { return no("what is needed was not understood") }
            self.w.kind = Some(q.kind.clone());
            self.w.note(format!("{}: {} for {}", self.calls(&w), self.much(&q.v, &q.kind), self.number(&Val::of(x.clone(), d.clone()))));
            let r = Val { dims: crate::words::join(&q.v.dims, &d, -1), ..q.v.times(&x.recip()) };
            self.w.flows.push(Flow { event: "use".into(), verb: c.verb.clone(), who: w, slots: vec![("goods".into(), r, q.kind)], tags: vec![], habit: true, to: vec![], clock: None });
            return Ok(());
        } }
        // "A baker needs 250 g of flour for one loaf"
        if let (false, Some(i), true) = (asks(&g), pps.iter().position(|p| p.prep == "for" && (p.np.det == "a" || p.np.det == "each" || matches!(&p.np.amt, Amt::Num(x) if x.is_one())) && !p.np.many && !p.np.noun.is_empty() && p.np.of.is_none() && p.np.post.is_empty() && !self.b.person(&p.np.noun) && !self.b.flag(&p.np.noun, "when") && !self.b.flag(&p.np.noun, "event")), t.plain() && t.per.is_none() && g.per == Per::No && g.more == 0 && !t.each && c.to.is_none() && !c.not && (matches!(g.amt, Amt::Num(_)) || matches!(&g.amt, Amt::Unit(_, u) if u.dims != dim("time") && u.dims != dim("money"))) && g.and.is_empty()) {
            let n = pps.remove(i).np;
            self.who(who.as_ref())?;
            self.silent(pps, t)?;
            let q = self.qty(&g)?;
            if q.v.dims == dim("time") || q.v.dims == dim("money") || q.kind.noun.is_empty() { return no("what is needed for this was not understood") }
            // The same two brushes do for the next wall
            if q.v.dims.is_empty() && !self.b.is_a(&q.kind.noun, "spent") { return no(format!("whether new {} are needed each time was not said", show(&q.kind, true))) }
            let k = self.kind(&Np { amt: Amt::No, ..n.clone() })?;
            self.hear(&n);
            self.w.kind = Some(q.kind.clone());
            return self.rate(q.kind, k, q.v);
        }
        if g.per != Per::No || t.per.is_some() { return no("what is needed for a time was not understood") }
        if matches!(&g.amt, Amt::Unit(_, u) | Amt::AskUnit(u) if u.dims == dim("time")) { return self.time_needed(who, g, pps, t) }
        // "How many tins are needed to paint 90 square metres?"
        if let (true, Some(to), None) = (asks(&g) && g.more == 0 && !g.noun.is_empty() && t.plain(), &c.to, &who) { if let ([o], true) = (to.objs.as_slice(), ["paint", "cover", "fill"].contains(&to.verb.as_str()) && to.pps.is_empty() && !to.not && to.advs.is_empty()) { if let (Amt::Unit(..), 0, None, true) = (&o.amt, o.more, &o.of, o.noun.is_empty() && o.post.is_empty()) {
            if !g.many || g.of.is_some() || !g.post.is_empty() { return no("how much is needed for this was not understood") }
            let n = self.kind(&Np { amt: Amt::No, ..g.clone() })?;
            let q = self.qty(o)?;
            self.silent(pps, t)?;
            let v = self.boxes(&n, Some(q), true)?;
            self.w.note(format!("the question: how many {} are enough for that", show(&n, true)));
            self.ask(v, None, Form::Number, &n.noun);
            return Ok(());
        } } }
        // "How many more litres are needed to fill it?"
        if let (true, Some(to), None) = (asks(&g) && g.more > 0, &c.to, &who) { if to.verb == "fill" && to.objs.len() == 1 && to.pps.is_empty() && !number_in(&to.objs[0]) && !to.not {
            self.thing(&to.objs[0])?;
            return self.room(Some(g), pps, t);
        } }
        // "to fill the tank" says what for; an amount in it would be needed for the answer
        if let Some(to) = &c.to { if !asks(&g) || to.objs.iter().chain(to.pps.iter().map(|p| &p.np)).any(|o| o.amt != Amt::No || o.size.is_some() || o.of.is_some()) || to.not || !to.advs.is_empty() || g.more != 0 { return no("what it is needed for was not understood") } }
        if let (true, Some(to), None) = (asks(&g), &c.to, &who) {
            // "How many machines are needed to fold 600 boxes in 4 hours"
            let mut p2 = to.pps.clone();
            if let ([o], Some(i)) = (to.objs.as_slice(), p2.iter().position(|p| p.prep == "in" && matches!(&p.np.amt, Amt::Unit(_, u) if u.dims == dim("time")))) {
                let d = self.qty(&p2.remove(i).np)?.v;
                p2.append(pps);
                self.silent(&mut p2, t)?;
                if g.more != 0 || o.amt == Amt::No { return no("what it is needed for was not understood") }
                let n = self.qty(&g)?;
                let q = self.qty(o)?;
                let e = self.sort(&n.kind);
                let r = self.pace(e, &to.verb, &q)?;
                self.w.note(format!("the question: how many {} for {} in {}", show(&n.kind, true), self.much(&q.v, &q.kind), self.number(&d)));
                return self.assume(&r.mul(&n.v).mul(&d), &q.v, "The work goes on at the same rate.");
            }
        }
        if !t.plain() || t.each || t.first { return no("a time has no place here") }
        if asks(&g) && g.more != 0 {
            // How much more money for what it costs
            if g.more < 0 { return no("what is needed less was not understood") }
            let w = self.who(who.as_ref())?;
            self.silent(pps, t)?;
            let q = self.qty(&Np { more: 0, ..g.clone() })?;
            let have = self.stocks(Some(&w), &q.kind, Some(&q.v.dims));
            let have = match have.as_slice() {
                [i] => { self.savings(*i)?; self.level(*i, false) }
                // "She has saved 85 euros"
                [] if q.kind.noun == "money" && w.len() == 1 && self.w.flows.iter().all(|f| f.event == "earn" && !f.habit && f.who == w) && !self.w.flows.is_empty() => {
                    let v: Vec<Val> = self.w.flows.iter().map(|f| f.slots[0].1.clone()).collect();
                    let (s, x) = (self.sum(&v)?, self.unknown("the money that is there", &dim("money")));
                    self.assume(&x, &s, "There is no other money than what was saved.")?;
                    x
                }
                _ => return open("how much there is already was not said"),
            };
            let goal = if q.kind.noun == "money" {
                let all = self.prices();
                let [i] = all.as_slice() else { return open("what it costs was not said") };
                self.level(*i, false)
            } else {
                let all: Vec<Val> = self.w.wants.iter().filter(|x| self.covers(&q.kind, &x.1)).map(|x| x.2.clone()).collect();
                let [v] = all.as_slice() else { return open("how many are needed was not said") };
                v.clone()
            };
            let v = self.plus(&goal, &have, -1)?;
            self.w.note("the question: what is needed less what is there".into());
            return self.equal(&q.v, &v);
        }
        let thing = |r: &Self, s: &Np| s.pron.is_empty() && s.name.is_empty() && s.and.is_empty() && !r.b.person(&s.noun) && !r.b.flag(&s.noun, "group");
        if asks(&g) {
            if g.noun.is_empty() { return no("how many of what?") }
            let k = self.kind(&g)?;
            // "How much petrol does it need for 700 km"
            if let Some(i) = pps.iter().position(|p| p.prep == "for" && matches!(&p.np.amt, Amt::Unit(_, u) if u.dims == dim("len") || u.dims == dim("time"))) {
                let e = self.who(who.as_ref())?;
                let d = self.qty(&pps.remove(i).np)?.v;
                self.silent(pps, t)?;
                let q = self.qty(&g)?;
                return self.at_rate(&e, &q, &d);
            }
            if let Some(s) = who.as_ref().filter(|s| thing(self, s)) {
                // "How many screws do 12 shelves need"
                let n = self.qty(&Np { of: None, ..s.clone() })?;
                self.silent(pps, t)?;
                let q = self.qty(&g)?;
                let Some(r) = self.rate_of(&q.kind, &n.kind, &q.v.dims) else { return open("how much one of them needs was not said") };
                self.w.note(format!("the question: how many {} {} need", show(&q.kind, true), self.much(&n.v, &n.kind)));
                return self.equal(&q.v, &r.mul(&n.v));
            }
            self.who(who.as_ref())?;
            let total = match Self::take(pps, "for") { Some(n) if !number_in(&n) && n.det != "a" => { if n.many { return no("for how many was not said") } t.tags.push(n.noun.clone()); None } Some(n) => { if n.and.len() > 1 { return no("for whom was not understood") } let q = self.qty(&n)?; Some(q) } None => None };
            self.silent(pps, t)?;
            let q = self.qty(&g)?;
            self.w.note(format!("the question: how many {} are needed", show(&k, true)));
            // "How many litres of blue for 15 litres of yellow", when 3 and 5 litres are mixed
            if let (Some(n), Some(a)) = (&total, self.w.ratio.iter().find(|x| x.0 == k).cloned()) { if let Some(b) = self.w.ratio.iter().find(|x| x.0 == n.kind).cloned() {
                if q.v.dims != n.v.dims || a.0 == b.0 { return no("for how much was not understood") }
                return self.equal(&q.v, &n.v.times(&(&a.1 / &b.1)));
            } else { return no("for how much was not understood") } }
            // "Every child gets 3 balloons. How many balloons are needed?"
            if total.is_none() && who.is_none() && !self.w.rates.iter().any(|r| self.covers(&k, &r.per)) && self.w.flows.iter().all(|f| f.event == "gain") && self.w.wants.is_empty() {
                let v: Vec<Val> = self.w.flows.iter().flat_map(|f| f.slots.iter().filter(|s| self.covers(&k, &s.2) && s.1.dims == q.v.dims).map(|s| s.1.clone())).collect();
                if !v.is_empty() { let v = self.sum(&v)?; return self.equal(&q.v, &v) }
            }
            // So many for each of those that are there
            match &total {
                Some(n) => if let Some(r) = self.w.rates.iter().find(|r| self.covers(&k, &r.of) && (self.covers(&r.per, &n.kind) || self.covers(&n.kind, &r.per)) && r.val.dims == q.v.dims).cloned() { return self.equal(&q.v, &r.val.mul(&n.v)) },
                None => if let Some(v) = self.derived(None, &k, &q.v.dims)? { return self.equal(&q.v, &v) },
            }
            let v = self.boxes(&k, total, true)?;
            return self.equal(&q.v, &v);
        }
        if let Some(s) = who.as_ref().filter(|s| thing(self, s)) {
            if !(s.det == "a" || s.det == "each" || s.amt == Amt::Num(int(1))) { return no("what this needs was not understood") }
            // "A recipe for 4 people needs 300 g of flour"
            if let Some(i) = pps.iter().position(|p| p.prep == "for" && matches!(&p.np.amt, Amt::Num(x) if !x.is_zero()) && self.b.person(&p.np.noun) && p.np.of.is_none() && p.np.per == Per::No && p.np.more == 0) {
                let p = pps.remove(i).np;
                self.silent(pps, t)?;
                let n = self.qty(&p)?;
                let q = self.qty(&g)?;
                let (Some(x), true) = (n.v.p.constant(), g.more == 0 && !q.kind.noun.is_empty()) else { return no("what this needs was not understood") };
                self.w.kind = Some(q.kind.clone());
                let v = q.v.times(&x.recip());
                self.rate(q.kind, Kind { noun: "person".into(), marks: vec![] }, v)?;
                self.w.eqs.last_mut().unwrap().from = From::Assumed("Twice as many people need twice as much.".into());
                return Ok(());
            }
            self.silent(pps, t)?;
            let k = self.kind(&Np { amt: Amt::No, of: None, ..s.clone() })?;
            let q = self.qty(&g)?;
            self.w.kind = Some(q.kind.clone());
            return self.rate(q.kind, k, q.v);
        }
        if matches!(who.as_ref().map(|w| &w.amt), Some(Amt::Num(_))) { return no("whether each needs that or all together is open") }
        let w = self.who(who.as_ref())?;
        self.silent(pps, t)?;
        let q = self.qty(&g)?;
        if q.v.dims == dim("money") { return no("what the money is needed for was not understood") }
        self.extras(&g, &q)?;
        let v = self.told_var(&format!("{} that are needed", show(&q.kind, true)), &q.v)?;
        self.w.kind = Some(q.kind.clone());
        self.w.note(format!("{}: {} needed", self.calls(&w), self.much(&q.v, &q.kind)));
        self.w.wished |= c.verb == "want";
        self.w.wants.push((w, q.kind, v));
        Ok(())
    }
    /// The amount that is shared, packed or cut
    fn heap(&mut self, g: &Np) -> R<Q> {
        if g.per != Per::No || g.more != 0 || asks(g) { return no("how much there is was not understood") }
        // "a bag of 40 sweets", "a class of 24 pupils", "a bill of 92 euros"
        if let (Amt::No, false, Some(o)) = (&g.amt, g.many, &g.of) { if matches!(o.amt, Amt::Num(_) | Amt::Unit(..)) && o.more == 0 && o.per == Per::No && g.post.is_empty() && g.rel.is_empty() && !matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("len") || u.dims == dim("time")) {
            self.hear(o);
            return self.heap(o);
        } }
        // "Two bags of 21 sweets"
        if let (Amt::Num(n), Some(o)) = (&g.amt, &g.of) { if matches!(o.amt, Amt::Num(_)) && !o.noun.is_empty() {
            if o.more != 0 || o.per != Per::No || !g.post.is_empty() || !g.rel.is_empty() { return no("how much there is was not understood") }
            self.w.heard.push(n.clone());
            let q = self.qty(o)?;
            let (a, b) = (self.told_var(&format!("how many {}", self.what(&Np { of: None, ..g.clone() })), &Val::num(n.clone()))?, self.told_var(&format!("{} for each of them", show(&q.kind, true)), &q.v)?);
            return Ok(Q { v: a.mul(&b), kind: q.kind });
        } }
        // "They share the bill"
        if let (true, "the", Some(v)) = (["bill", "cost"].contains(&g.noun.as_str()), g.det.as_str(), self.w.bill.clone()) { if !number_in(g) { return Ok(Q { v, kind: Kind { noun: "money".into(), marks: vec![] } }) } }
        let q = if g.pron.is_empty() && matches!(g.amt, Amt::Num(_) | Amt::Unit(..)) { self.qty(g)? } else { self.set(g)? };
        self.extras(g, &q)?;
        let v = self.told_var(&if q.kind.noun.is_empty() { "the whole amount".into() } else { format!("{} in all", show(&q.kind, true)) }, &q.v)?;
        Ok(Q { v, kind: q.kind })
    }
    pub fn share(&mut self, who: Option<Np>, goods: Option<Np>, among: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        // "is divided into groups of 4": how many are in one is told, and not how many groups
        if among.as_ref().is_some_and(|b| b.amt == Amt::No && b.many && b.of.as_ref().is_some_and(|o| matches!(o.amt, Amt::Num(_) | Amt::Unit(..)))) { return self.packed(who, goods, among, pps, t) }
        let Some(g) = goods else { return no("what is shared was not said") };
        if !t.plain() || self.c.wh != Wh::No { return no("how this is shared was not understood") }
        let w = who.as_ref().filter(|_| among.is_some()).cloned();
        if let Some(w) = &w { if matches!(w.amt, Amt::Num(_)) { return no("who shares with whom was not understood") } self.who(Some(w))?; }
        let a = self.heap(&g)?;
        let b = match (&among, &who) {
            (Some(b), _) if !b.and.is_empty() && b.and.iter().all(|x| x.amt == Amt::No && x.of.is_none() && x.post.is_empty() && !x.many && (!x.name.is_empty() || self.b.person(&x.noun))) => {
                // "between Ida and Max"
                let w = self.ents(b)?;
                Q { v: Val::num(int(w.len() as i64)), kind: Kind { noun: "person".into(), marks: vec![] } }
            }
            (Some(b), _) => { if !b.and.is_empty() || b.of.is_some() || b.per != Per::No { return no("among how many was not said") } self.qty(b)? }
            (None, Some(n)) if matches!(n.amt, Amt::Num(_)) => { let k = self.kind(n)?; let e = self.sort(&k); self.w.ents[e].many = true; self.bind("they", e); self.qty(&Np { rel: vec![], ..n.clone() })? }
            // "between Ida and Max"
            _ => return no("among how many was not said"),
        };
        if !b.v.dims.is_empty() { return no("among how many was not said") }
        self.silent(pps, t)?;
        self.w.note(format!("{} in equal parts for {}", self.much(&a.v, &a.kind), self.much(&b.v, &b.kind)));
        self.w.kind = Some(a.kind.clone());
        let mut n = self.told_var(&show(&b.kind, true), &b.v)?;
        // Who shares with three friends equally gets a part too
        let with = std::mem::take(&mut self.w.shared_with) && w.is_some();
        let with = if !with { None } else if self.subject.len() != 1 { return no("among how many was not said") } else if t.even || self.pick(2) == 0 { Some(self.subject[0]) } else { None };
        if let Some(e) = with {
            n = self.plus(&n, &Val::num(int(1)), 1)?;
            self.w.note(format!("{} gets a part too", self.call(e)));
        }
        let p = self.pack(a, Q { v: n, kind: b.kind }, None)?;
        self.w.packs[p].with = with;
        if !t.even { self.w.eqs.last_mut().unwrap().from = From::Assumed("Everybody gets the same.".into()) }
        Ok(())
    }
    pub fn packed(&mut self, who: Option<Np>, goods: Option<Np>, into: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let (Some(mut g), Some(b)) = (goods, into) else { return no("what goes where was not said") };
        self.who(who.as_ref())?;
        // "2 cups from the hall"
        let from = match g.post.iter().position(|p| p.prep == "from" && p.np.amt == Amt::No) { Some(i) => Some(g.post.remove(i).np), None => Self::take(pps, "from") };
        let from = match &from { Some(n) => { if number_in(n) { return no("where this comes from was not understood") } self.ents(n)?.first().copied() } None => None };
        if !t.plain() || g.more != 0 || g.per != Per::No && g.per != Per::Each { return no("what goes where was not understood") }
        // "puts 9 books on each of 5 shelves": so many on one, and 45 in all
        if let (true, Some(o), Amt::Num(_) | Amt::Unit(..), Wh::No) = (b.det == "each" && b.noun.is_empty(), b.of.as_ref().filter(|o| matches!(o.amt, Amt::Num(_)) && !o.noun.is_empty() && o.of.is_none() && o.post.is_empty()), &g.amt, self.c.wh) {
            if g.of.is_some() || !g.post.is_empty() || from.is_some() || t.joint || t.dur.is_some() || self.c.not || !self.c.modal.is_empty() || b.post.len() + b.rel.len() > 0 { return no("what goes where was not understood") }
            let who = self.subject.clone();
            self.silent(pps, t)?;
            let n = self.qty(o)?;
            let q = self.qty(&g)?;
            self.w.kind = Some(q.kind.clone());
            self.rate(q.kind.clone(), n.kind.clone(), q.v.clone())?;
            let one = self.rate_of(&q.kind, &n.kind, &q.v.dims).ok_or(Why::No("no rate".into()))?;
            let x = self.told_var(&format!("how many {}", show(&n.kind, true)), &n.v)?;
            if self.stocks(None, &n.kind, None).is_empty() { let i = self.start(None, &n.kind, &x.dims); (self.w.lines[i].lv, self.w.lines[i].told) = (vec![x.clone()], vec![true]) } else { self.there(&Q { v: x.clone(), kind: n.kind.clone() })? }
            let all = one.mul(&x);
            for j in self.stocks(None, &q.kind, Some(&q.v.dims)) {
                if !self.w.lines[j].told.contains(&true) { continue }
                // What is planted is no seed any more; what is put on a shelf still belongs to her
                let holder = matches!(&self.w.lines[j].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].person);
                if self.c.verb == "plant" { self.change(j, &all, false, t)? } else if holder { self.doubt(j, &all, false, false, t)? } else { self.doubt(j, &all, false, false, t)? }
            }
            self.w.flows.push(Flow { event: "do".into(), verb: self.c.verb.clone(), who, slots: vec![("goods".into(), all, q.kind)], tags: t.tags.clone(), habit: false, to: vec![], clock: None });
            return Ok(());
        }
        let kb = self.kind(&Np { of: None, amt: Amt::No, post: vec![], ..b.clone() })?;
        if asks(&g) { return self.in_each(Some(&g), &b, pps, t) }
        self.silent(pps, t)?;
        if b.det == "each" || b.det == "every" {
            let q = self.qty(&g)?;
            self.w.kind = Some(q.kind.clone());
            return self.rate(q.kind, kb, q.v);
        }
        // "bags of 4", "bags of 8 kg", "5 bags with 9 in each"
        if b.marks.iter().any(|m| ["equal", "equal-sized", "even"].contains(&m.as_str())) { t.even = true }
        let mut per = None;
        if let Some(o) = &b.of { per = Some(match &o.amt { Amt::Num(x) => Val::num(x.clone()), Amt::Unit(x, u) => Val::of(x * &u.size, u.dims.clone()), _ => return no("how many go into one was not said") }) }
        for p in &b.post {
            match (&p.np.amt, p.prep.as_str()) {
                (Amt::Num(x), "with") if per.is_none() && (p.np.per == Per::Each || p.np.post.iter().any(|q| q.np.det == "each")) => per = Some(Val::num(x.clone())),
                _ => return no("how many go into one was not understood"),
            }
        }
        let a = self.heap(&g)?;
        let counted = matches!(b.amt, Amt::Num(_));
        let count = match &b.amt {
            Amt::Num(x) => self.told_var(&show(&kb, true), &Val::num(x.clone()))?,
            Amt::No if b.many => self.whole(&format!("number of {}", show(&kb, true))),
            Amt::No if per.is_none() => {
                // Everything goes to one place
                let e = self.thing(&b)?;
                let i = match self.stock(Some(e), &a.kind, &a.v.dims)? { Some(i) => i, None => self.start(Some(e), &a.kind, &a.v.dims) };
                self.w.kind = Some(a.kind.clone());
                self.w.note(format!("{} come to {}", self.much(&a.v, &a.kind), self.call(e)));
                // What goes into the bin is gone, what goes into her own drawer is hers
                let gone = ["bin", "dustbin", "rubbish", "trash", "fire"].contains(&b.noun.as_str());
                let hers = !gone && b.own.is_some() && self.w.ents[e].owner.is_some_and(|o| self.subject.contains(&o));
                let sure = g.noun.is_empty() || g.of.is_some() || g.det == "the";
                for j in self.stocks(None, &a.kind, Some(&a.v.dims)) {
                    if j == i || !self.w.lines[j].told.contains(&true) { continue }
                    if let Some(f) = from { if matches!(&self.w.lines[j].key, Key::Stock { who: Some(h), .. } if *h == f) { self.change(j, &a.v, false, t)? } continue }
                    let holder = matches!(&self.w.lines[j].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].person);
                    if holder && hers { continue }
                    if gone || sure && !holder { self.change(j, &a.v, false, t)? } else { self.doubt(j, &a.v, false, false, t)? }
                }
                return self.change(i, &a.v, true, t);
            }
            _ => return no("into how many was not said"),
        };
        if per.is_none() && !counted { per = self.rate_of(&a.kind, &kb, &a.v.dims); if per.is_none() { return no("how many go into one was not said") } }
        if per.as_ref().is_some_and(|p| p.dims != a.v.dims) { return no("one of them does not hold that") }
        if per.is_none() && !t.even { return no("whether each gets the same was not said") }
        self.w.note(format!("{} into {}{}", self.much(&a.v, &a.kind), show(&kb, true), per.as_ref().map_or(String::new(), |p| format!(", {} in each", self.number(p)))));
        self.w.kind = Some(a.kind.clone());
        let per = match per { Some(p) => Some(self.told_var(&format!("{} for one {}", show(&a.kind, true), show(&kb, false)), &p)?), None => None };
        let i = self.pack(a, Q { v: count, kind: kb }, per)?;
        self.w.packs[i].count_known = counted;
        Ok(())
    }
    pub fn fill(&mut self, who: Option<Np>, boxes: Option<Np>, goods: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.who(who.as_ref())?;
        let Some(b) = boxes else { return no("what is filled was not said") };
        if b.amt != Amt::Ask || b.noun.is_empty() || b.more != 0 || !t.plain() { return no("what is filled was not understood") }
        let g = match goods.or_else(|| Self::take(pps, "from")) { Some(g) if g.amt != Amt::No => Some(self.qty(&g)?), Some(g) => { if g.own.is_some() || !g.marks.is_empty() { return no("what it is filled with was not understood") } None } None => None };
        self.silent(pps, t)?;
        // "250 ml glasses"
        let q = self.qty(&b)?;
        if let Some((x, u)) = &b.size { self.rate(Kind::default(), q.kind.clone(), Val::of(x * &u.size, u.dims.clone()))? }
        let v = self.boxes(&q.kind, g, false)?;
        self.w.note(format!("the question: how many {} are filled", show(&q.kind, true)));
        self.equal(&q.v, &v)
    }
    pub fn sold(&mut self, goods: Option<Np>, packs: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let (Some(g), Some(p)) = (goods, packs) else { return no("how they are sold was not said") };
        let them = ["it", "they"].contains(&g.pron.as_str());
        if g.amt != Amt::No || !g.pron.is_empty() && !them || !g.name.is_empty() || p.amt != Amt::No || !t.plain() || self.c.wh != Wh::No { return no("how they are sold was not understood") }
        let k = if them { self.w.kind.clone().ok_or(Why::No("what is sold was not said".into()))? } else { self.kind(&g)? };
        let Some(o) = &p.of else { return no("how many are in one was not said") };
        let v = match &o.amt { Amt::Num(x) => Val::num(x.clone()), Amt::Unit(x, u) => Val::of(x * &u.size, u.dims.clone()), _ => return no("how many are in one was not said") };
        let kb = self.kind(&Np { of: None, ..p.clone() })?;
        // "packs of 6 at 3 euros a pack"
        for q in std::mem::take(pps) {
            if q.prep != "at" && q.prep != "for" { pps.push(q); continue }
            match &q.np.per { Per::Of(x) if self.kind(x).ok().as_ref() == Some(&kb) => {} Per::Each => {} _ => return no("what the price is for was not understood") }
            let q = self.qty(&Np { per: Per::No, ..q.np })?;
            if q.v.dims != dim("money") { return no("a price is an amount of money") }
            let c = self.worth_of(&Q { v: Val::num(int(1)), kind: kb.clone() })?;
            self.equal(&c, &q.v)?
        }
        self.silent(pps, t)?;
        self.w.kind = Some(k.clone());
        self.rate(k, kb, v)?;
        self.w.rates.last_mut().unwrap().sold = true;
        Ok(())
    }
    // ---------------------------------------------------------------- cutting
    pub fn lengths(&self) -> Vec<usize> {
        (0..self.w.lines.len()).filter(|i| matches!(&self.w.lines[*i].key, Key::Attr { what, .. } if what == "length")).collect()
    }
    /// The length of something that is cut
    fn long(&mut self, n: Option<&Np>) -> R<Q> {
        let kind = Kind { noun: "length".into(), marks: vec![] };
        if let Some(n) = n {
            if let Some(Amt::Unit(x, u)) = n.of.as_ref().map(|o| &o.amt) { let v = self.told_var("the whole length", &Val::of(x * &u.size, u.dims.clone()))?; return Ok(Q { v, kind }) }
            if let Some((x, u)) = &n.size { let v = self.told_var("the whole length", &Val::of(x * &u.size, u.dims.clone()))?; return Ok(Q { v, kind }) }
            let e = self.thing(n)?;
            self.rels_of(n)?;
            let Some(i) = self.w.line(&Key::Attr { of: e, what: "length".into() }) else { return open("how long it is was not said") };
            return Ok(Q { v: self.level(i, false), kind });
        }
        let all = self.lengths();
        let [i] = all.as_slice() else { return open("how long it is was not said") };
        Ok(Q { v: self.level(*i, false), kind })
    }
    fn rels_of(&mut self, n: &Np) -> R<()> {
        if n.rel.is_empty() { Ok(()) } else { self.who(Some(n)).map(|_| ()) }
    }
    pub fn cut(&mut self, who: Option<Np>, what: Option<Np>, into: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.who(who.as_ref())?;
        let Some(a) = what else { return no("what is cut was not said") };
        if !t.plain() || a.per != Per::No || a.more != 0 { return no("how this is cut was not understood") }
        let size = |b: &Np| match (&b.of, &b.size) { (Some(o), _) => match &o.amt { Amt::Unit(x, u) => Some(Val::of(x * &u.size, u.dims.clone())), _ => None }, (_, Some((x, u))) => Some(Val::of(x * &u.size, u.dims.clone())), _ => None };
        let asked = asks(&a);
        let (total, b) = match into {
            // "How many pieces of 8 cm can be cut from it"
            None => { let from = Self::take(pps, "from out"); if !asked && (a.amt != Amt::No || !a.many) { return no("how this is cut was not understood") } (self.long(from.as_ref()), a.clone()) }
            Some(b) => { if asked { return no("how this is cut was not understood") } (self.long(Some(&a)), b) }
        };
        self.silent(pps, t)?;
        let kb = self.kind(&Np { of: None, size: None, ..b.clone() })?;
        if let (Amt::Num(x), None) = (&b.amt, size(&b)) {
            let n = Q { v: Val::num(x.clone()), kind: kb.clone() };
            if b.marks.iter().chain(b.of.iter().flat_map(|o| &o.marks)).any(|m| self.b.sense(m, "adj").is_some_and(|s| s.has("uneven"))) { return open("the pieces are not equally long") }
            if b.of.as_ref().is_some_and(|o| !["length", "size"].contains(&o.noun.as_str()) || o.amt != Amt::No) { return no("into what it is cut was not understood") }
            match total {
                Ok(total) => {
                    let e = self.sort(&kb);
                    let l = self.attr(e, "length")?;
                    let per = self.level(l, false);
                    // "into 6 pieces" can be long and short ones
                    let even = t.even || self.c.advs.iter().any(|a| self.says(a, "even")) || b.of.is_some() || b.marks.iter().any(|m| m.starts_with("equal") || ["same", "identical", "even"].contains(&m.as_str()));
                    self.w.note(format!("the length is cut into {x} {}{}", if even { "equal " } else { "" }, show(&kb, true)));
                    if even { self.assume(&per.times(x), &total.v, "All pieces are equally long.")? }
                    self.w.kind = Some(kb);
                    return self.there(&n);
                }
                // "cut a cake into 12 slices": the slices are there
                Err(_) => {
                    if !a.pron.is_empty() || a.amt != Amt::No || !a.rel.is_empty() || a.of.is_some() { return no("how much is cut was not said") }
                    let e = self.thing(&a)?;
                    self.w.kind = Some(kb);
                    return self.tell(&[e], n, t, false);
                }
            }
        }
        let total = total?;
        let Some(per) = size(&b) else { return open("how long the pieces are was not said") };
        if per.dims != total.v.dims { return no("the pieces measure something else") }
        let count = match &b.amt { Amt::Ask => self.qty(&Np { of: None, size: None, ..b.clone() })?.v, Amt::Num(x) => self.told_var("number of pieces", &Val::num(x.clone()))?, Amt::No if b.many => self.whole("number of pieces"), _ => return no("how many pieces was not understood") };
        self.w.note(format!("pieces of {} are cut from it", self.number(&per)));
        let per = self.told_var("length of one piece", &per)?;
        self.w.kind = Some(kb.clone());
        let i = self.pack(total, Q { v: count, kind: kb }, Some(per))?;
        self.w.packs[i].count_known = matches!(b.amt, Amt::Num(_));
        Ok(())
    }
    pub fn trim(&mut self, who: Option<Np>, amount: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.who(who.as_ref())?;
        let Some(a) = amount else { return no("how much was cut off was not said") };
        let from = Self::take(pps, "from of");
        self.silent(pps, t)?;
        if self.c.wh != Wh::No || !t.plain() || t.each || a.per != Per::No || a.more != 0 { return no("what was cut off was not understood") }
        // "three pieces of 2 metres each"
        let q = match (&a.amt, &a.of) {
            (Amt::Num(n), Some(o)) if matches!(o.amt, Amt::Unit(..)) => { let q = self.qty(&Np { per: Per::No, ..(**o).clone() })?; self.w.heard.push(n.clone()); Q { v: q.v.times(n), kind: q.kind } }
            _ => self.qty(&a)?,
        };
        if q.v.dims != dim("len") { return no("how long the piece is was not said") }
        let i = match from { Some(f) => { let e = self.thing(&f)?; self.attr(e, "length")? } None => { let all = self.lengths(); let [i] = all.as_slice() else { return open("from what it is cut was not said") }; *i } };
        self.w.note(format!("{} is cut off", self.number(&q.v)));
        let v = self.told_var("what is cut off", &q.v)?;
        self.change(i, &v, false, t)
    }
    /// Something rises or falls by an amount or a share, or to a value
    #[allow(clippy::too_many_arguments)]
    pub fn vary(&mut self, what: Option<Np>, by: Option<Np>, to: Option<Np>, up: bool, only: Option<String>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        if self.c.wh == Wh::Amount && by.as_ref().is_some_and(|b| b.amt == Amt::AskPart(true)) && to.is_none() { return self.by_percent(what.as_ref(), up, pps, t) }
        if self.c.wh != Wh::No { return no("what is asked about the change was not understood") }
        let Some(s) = what else { return no("what changes was not said") };
        if let (None, Some(b), Some(i)) = (&by, &to, pps.iter().position(|p| p.prep == "from")) {
            // "The club grew from 20 to 30 members"
            let a = pps.remove(i).np;
            if !matches!((&a.amt, &b.amt), (Amt::Num(_), Amt::Num(_)) | (Amt::Unit(..), Amt::Unit(..))) || a.of.is_some() || b.of.is_some() || a.more != 0 || !t.plain() || !a.noun.is_empty() && a.noun != b.noun { return no("from where to where was not understood") }
            let e = self.who(Some(&s))?;
            self.silent(pps, t)?;
            let q = self.qty(b)?;
            let first = self.qty(&Np { noun: b.noun.clone(), marks: b.marks.clone(), ..a })?;
            if q.v.dims != first.v.dims { return no("these do not measure the same") }
            let i = self.start(e.first().copied(), &q.kind, &q.v.dims);
            let l = self.level(i, false);
            self.w.note(format!("{}: first {}, then {}", self.line_name(i), self.number(&first.v), self.number(&q.v)));
            self.equal(&l, &first.v)?;
            let x = &mut self.w.lines[i];
            x.told[0] = true;
            x.lv.push(q.v);
            x.told.push(true);
            x.changed = true;
            return Ok(());
        }
        if by.is_none() && to.is_none() { return no("by how much was not said") }
        // "It grows 3 cm every week"
        let every = match (&t.per, t.yearly) { (Some(p), false) => Some(Val::of(p.clone(), dim("time"))), (None, true) => Some(Val::of(int(1), dim("year"))), (None, false) => match by.as_ref().map(|b| &b.per) { Some(p @ Per::Of(_)) => self.per_unit(p)?.filter(|x| x.1 == dim("time") || x.1 == dim("year")).map(|x| Val::of(x.0, x.1)), _ => None }, _ => return no("a change that goes on was not understood") };
        if let Some(every) = every {
            let (Some(b), None) = (&by, &to) else { return no("a change that goes on was not understood") };
            if t.dur.is_some() || !t.clock.is_empty() || t.each || t.joint || t.first || t.left || self.w.shift.is_some() || self.c.not || !self.c.modal.is_empty() || b.more != 0 || !matches!(b.amt, Amt::Unit(..)) || b.of.is_some() || s.amt != Amt::No { return no("a change that goes on was not understood") }
            let all: Vec<usize> = (0..self.w.lines.len()).filter(|i| self.w.lines[*i].told[0] && match &self.w.lines[*i].key { Key::Attr { of, what } => { let e = &self.w.ents[*of]; what != "age" && what != "speed" && (s.pron == "it" && !e.person || !s.noun.is_empty() && e.noun == s.noun || !s.name.is_empty() && e.name == s.name || s.pron == e.gender && e.person) } _ => false }).collect();
            let q = self.qty(&Np { per: Per::No, ..b.clone() })?;
            self.silent(pps, t)?;
            let fits: Vec<usize> = all.into_iter().filter(|i| self.w.lines[*i].lv[0].dims == q.v.dims).collect();
            let [i] = fits.as_slice() else { return open("the value before was not said") };
            if self.w.lines[*i].lv.len() != 1 || self.w.rises.iter().any(|r| r.0 == *i) { return no("a change that goes on was not understood") }
            self.w.note(format!("the {} {} by {} in {}", self.line_name(*i), if up { "rises" } else { "falls" }, self.number(&q.v), if every.dims == dim("year") { "one year".into() } else { crate::say::amount(&every.p.constant().unwrap(), &dim("time"), None, "") }));
            self.w.rises.push((*i, q.v.times(&int(if up { 1 } else { -1 })), every, false));
            return Ok(());
        }
        if !t.plain() || t.all || s.amt != Amt::No || s.det == "each" { return no("a change that goes on was not understood") }
        // Which quantity: the price, the length, the temperature that was told
        let attr = self.b.fact(&s.noun, "attr").or(self.b.flag(&s.noun, "price").then(|| "price".into()));
        // The temperature of the water is not that of the air
        if attr.is_some() && s.marks.iter().any(|m| !["new", "old", "whole", "total"].contains(&m.as_str())) { return no(format!("which {} this is was not understood", s.noun)) }
        let mut all: Vec<usize> = vec![];
        for (i, l) in self.w.lines.iter().enumerate() {
            let fits = match &l.key {
                Key::Price { kind, .. } => match &attr { Some(a) => a == "price", None => s.pron == "it" || s.pron.is_empty() && s.name.is_empty() && self.kind(&s).is_ok_and(|k| self.covers(&k, kind)) },
                Key::Attr { of, what } => match &attr {
                    Some(a) => a == what,
                    None => { let e = &self.w.ents[*of]; what != "age" && what != "speed" && (s.pron == "it" && !e.person || !s.noun.is_empty() && e.noun == s.noun || !s.name.is_empty() && e.name == s.name || s.pron == e.gender && e.person) }
                },
                Key::Stock { .. } => false,
            };
            if fits && only.as_ref().is_none_or(|o| matches!(&l.key, Key::Attr { what, .. } if what == o)) { all.push(i) }
        }
        self.silent(pps, t)?;
        if all.is_empty() { return if only.is_some() { no("no such quantity was told") } else { open("the value before was not said") } }
        let k = self.pick(all.len());
        let i = all[k];
        let now = self.level(i, false);
        let name = self.line_name(i);
        let sign = if up { 1 } else { -1 };
        // How the value after follows from the one before
        let turn = match &by {
            Some(b) if b.per != Per::No || b.more != 0 || asks(b) => return no("by how much was not understood"),
            Some(b) => Some(match &b.amt {
                Amt::Part(r) => { if b.of.is_some() { return no("a share of what?") } (&int(1) + &(r * &int(sign)), None) }
                _ => (int(1), Some(self.qty(b)?.v)),
            }),
            None => None,
        };
        let end = match &to { Some(x) => Some(self.qty(x)?.v), None => None };
        let p = self.phase(i, t, true)?;
        self.w.note(format!("the {name} {}{}{}", if p == Phase::Before { "before that " } else { "" }, if up { "rises" } else { "falls" }, match (&by, &end) { (Some(b), _) => match &b.amt { Amt::Part(r) => format!(" by {} percent of what it was", r * &int(100)), _ => String::new() }, _ => String::new() }));
        let v = self.unknown(&format!("{name}, {}", if p == Phase::Before { "earlier" } else { "then" }), &now.dims);
        self.step(i, p, &t.tags, |r, old, back| {
            let (a, b) = if back { (&v, old) } else { (old, &v) };
            if let Some((times, more)) = &turn { let x = a.times(times); let x = match more { Some(m) => r.plus(&x, m, sign)?, None => x }; r.equal(b, &x)? }
            if let Some(n) = &end { r.equal(b, n)? }
            Ok(v)
        })?;
        if p == Phase::After { self.w.lines[i].past = self.w.past }
        self.w.lines[i].fell |= !up;
        Ok(())
    }
}
