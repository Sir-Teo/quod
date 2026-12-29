//! What has to be paid, what is handed over, and what is left.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, Dims};
use crate::world::*;

impl Reader<'_> {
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
    pub(super) fn years(&self, _: &Val, _: &Dims) -> R<Val> {
        no("how many days or weeks this time has is open")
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
                self.assume(&b2, &p, &format!("One {} is bought.", self.line_name(i).trim_start_matches("price of ").trim_start_matches("a ").trim_start_matches("an ")))?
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
}
