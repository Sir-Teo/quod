//! Having: whose a stock is, and what goes into it or out of it.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::dim;
use crate::world::*;
use quod_num::Rat;

impl Reader<'_> {
    pub fn change(&mut self, l: usize, by: &Val, up: bool, t: &When) -> R<()> {
        let size = !matches!(self.w.lines[l].key, Key::Stock { .. });
        let p = self.phase(l, t, size)?;
        let past = self.c.tense == Tense::Past || self.c.perfect;
        if !self.w.lines[l].told.contains(&true) { self.w.lines[l].past = past }
        self.w.lines[l].fell |= !up;
        self.w.lines[l].mixed |= p == crate::order::Phase::After && past && self.w.lines[l].told[0] && !self.w.lines[l].past;
        if let Key::Stock { who, kind } = self.w.lines[l].key.clone() {
            for j in 0..self.w.lines.len() { if let Key::Stock { who: h, kind: k } = &self.w.lines[j].key { if j != l && *h == who && *k != kind && self.covers(&kind, k) && self.w.lines[j].lv[0].dims == by.dims { self.w.lines[j].blur = true } } }
        }
        self.step(l, p, &t.tags, |r, v, back| r.plus(v, by, if up != back { 1 } else { -1 }))
    }
    pub fn have(&mut self, subj: Option<Np>, objs: Vec<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        // "With a card you get 10 percent off. I have no card."
        if let Some(o) = objs.iter().find(|o| matches!(&o.amt, Amt::Num(x) if x.is_zero()) && self.w.named.iter().any(|n| n.0 == "with" && n.1 == o.noun)) { return no(format!("what follows without {} was not understood", many_of(&o.noun))) }
        self.beside = Beside::Stock;
        if self.c.not { return no("how many there are was not said, only how many there are not") }
        // "5 ten dollar notes and 3 five dollar notes" are no two amounts of the same money
        let notes = |o: &Np| ["note", "bill", "coin", "voucher"].contains(&o.noun.as_str());
        if self.c.short && objs.iter().any(notes) && self.w.lines.iter().any(|l| l.told[0] && matches!(&l.key, Key::Stock { kind, .. } if kind.noun == "money")) { return no("what these are worth together was not understood") }
        if let [o] = objs.as_slice() { if o.and.len() > 1 && !asks(o) {
            // "5 hens and 2 ducks"
            if self.c.wh != Wh::No || t.each || !matches!(o.and[0].amt, Amt::Num(_) | Amt::Unit(..)) { return no("what is there was not understood") }
            // "3 five euro notes and 2 two euro coins"
            let worth = |n: &Np| ["note", "bill", "coin", "voucher"].contains(&n.noun.as_str()) && n.more == 0 && (n.size.as_ref().is_some_and(|x| x.1.dims == dim("money")) || n.of.as_ref().is_some_and(|x| matches!(&x.amt, Amt::Unit(_, u) if u.dims == dim("money"))));
            if o.and.iter().all(worth) {
                let mut v = vec![];
                let w = self.who(subj.as_ref())?;
                for x in &o.and { v.push(self.qty(x)?.v) }
                let v = self.sum(&v)?;
                let v = self.told_var("the money in notes and coins", &v)?;
                self.silent(pps, t)?;
                return self.tell(&w, Q { v, kind: Kind { noun: "money".into(), marks: vec![] } }, t, false);
            }
            for (i, x) in o.and.clone().into_iter().enumerate() { let mut p = if i == 0 { std::mem::take(pps) } else { vec![] }; self.have(subj.clone(), vec![x], &mut p, t)? }
            self.w.kind = None;
            return Ok(());
        } }
        if objs.len() != 1 || self.c.to.is_some() { return no("what is there was not understood") }
        if let (Amt::Part(_), true, false, Some(s)) = (&objs[0].amt, objs[0].of.is_none(), objs[0].noun.is_empty(), &subj) { return self.made_of(s, &objs[0], pps, t) }
        if t.per.is_some() || !t.clock.is_empty() { return no("a time has no place here") }
        let mut o = objs[0].clone();
        if let Some(a) = &self.c.adj { return no(format!("what \"{}\" means here was not understood", a.word)) }
        // What is lent is still owned
        if self.c.verb == "own" && self.w.flows.iter().any(|f| ["lend", "lend out", "borrow", "rent", "hire"].contains(&f.verb.as_str())) { return open("whether what was lent is counted was not said") }
        let Some(s) = subj else { return no("who has this was not said") };
        // "The museum had 340 visitors on Saturday": they came, and went again
        if ["visitor", "customer"].contains(&o.noun.as_str()) && !self.b.person(&s.noun) && s.name.is_empty() && s.amt == Amt::No && s.and.is_empty() && o.more == 0 && o.of.is_none() && o.and.is_empty() && !self.c.not && self.c.modal.is_empty() && !t.left && !t.now && !t.each && t.dur.is_none() {
            let day = |r: &Self, x: &String| r.b.flag(x, "when") || r.says(x, "when");
            let came: Vec<Flow> = self.w.flows.iter().filter(|f| f.verb == "come" && f.slots[0].2.noun == o.noun).cloned().collect();
            let days: Vec<String> = t.tags.iter().filter(|x| day(self, x)).cloned().collect();
            let place = self.thing(&s)?;
            if matches!(o.amt, Amt::Num(_)) && !days.is_empty() {
                if came.iter().any(|f| f.tags.iter().any(|x| days.contains(x)) || f.to != [place]) { return no("whether these are other visitors is open") }
                self.silent(pps, t)?;
                let q = self.qty(&o)?;
                let v = self.told_var(&format!("{} ({})", show(&q.kind, true), days.join(" ")), &q.v)?;
                self.w.note(format!("{} come", self.much(&q.v, &q.kind)));
                self.w.kind = Some(q.kind.clone());
                self.w.flows.push(Flow { event: "arrive".into(), verb: "come".into(), who: vec![], slots: vec![("goods".into(), v, q.kind)], tags: days, habit: false, to: vec![place], clock: None });
                return Ok(());
            }
            if o.amt == Amt::Ask && !came.is_empty() {
                let mine: Vec<Val> = came.iter().filter(|f| f.to == [place] && days.iter().all(|d| f.tags.contains(d))).map(|f| f.slots[0].1.clone()).collect();
                if mine.is_empty() || mine.len() > 1 && !t.all && !t.joint { return open("for which day this is asked was not said") }
                self.heeded.set(true);
                // Those of the other days are others
                for f in &came { for x in f.slots[0].1.p.vars() { if !mine.iter().any(|m| m.p.vars().contains(&x)) { self.w.apart.push((x, vec![], String::new())) } } }
                self.silent(pps, t)?;
                let q = self.qty(&o)?;
                self.w.note(format!("the question: how many {} come", show(&q.kind, true)));
                let v = self.sum(&mine)?;
                return self.equal(&q.v, &v);
            }
        }
        // "Of the 60 houses 3/4 have a garage. How many houses have no garage?"
        if ["", "a"].contains(&o.det.as_str()) && s.own.is_none() && s.name.is_empty() && !o.noun.is_empty() && (o.amt == Amt::No || o.amt == Amt::Num(int(0))) && o.of.is_none() && o.per == Per::No && o.more == 0 && o.and.is_empty() && !o.other && t.plain() && !t.joint && !t.each && self.c.modal.is_empty() && self.c.verb == "have"
            && (matches!(s.amt, Amt::Part(_) | Amt::Num(_)) && s.of.as_ref().is_some_and(|x| !x.many || x.det == "the" || x.pron == "them") && (o.amt == Amt::No) || matches!(s.amt, Amt::Ask | Amt::AskPart(_)) && !self.w.parts.is_empty()) {
            let what = format!("have {}", self.part_key(&o));
            self.silent(pps, t)?;
            return self.part(&s, what, self.c.not || o.amt != Amt::No, None);
        }
        // "How many legs do 3 spiders and 4 beetles have?"
        if asks(&o) && o.more == 0 && s.and.len() > 1 && s.and.iter().all(|x| matches!(x.amt, Amt::Num(_)) && !x.noun.is_empty() && x.of.is_none() && x.post.is_empty()) && t.plain() && !self.c.not {
            self.silent(pps, t)?;
            let x = self.qty(&o)?;
            let mut v = vec![];
            for n in &s.and {
                let q = self.qty(n)?;
                let Some(r) = self.rate_of(&x.kind, &q.kind, &x.v.dims) else { return open(format!("how many {} one {} has was not said", show(&x.kind, true), show(&q.kind, false))) };
                v.push(r.mul(&q.v));
            }
            self.w.note(format!("the question: how many {} they all have", show(&x.kind, true)));
            let v = self.sum(&v)?;
            return self.equal(&x.v, &v);
        }
        if !o.state.is_empty() { return no(format!("what \"{}\" means here was not understood", o.state)) }
        // "How many legs do 3 spiders have", "a spider has 8 legs", "each box has 6 eggs"
        let sort = s.pron.is_empty() && s.name.is_empty() && s.own.is_none() && s.and.is_empty() && !self.b.person(&s.noun);
        let counted = matches!(s.amt, Amt::Num(_));
        let each = s.det == "each" || s.det == "every" || t.each || o.per == Per::Each;
        if o.per == Per::Each { o.per = Per::No }
        if o.per != Per::No { return no("what one of these stands for was not understood") }
        if s.noun != "one" && s.and.is_empty() && (each && s.pron.is_empty() && s.name.is_empty() || sort && (s.det == "a" || counted)) && !t.left {
            // "Two of them had 3 kittens each": so many in all, and nothing about the others
            if let (Some(of), Amt::Num(n), true) = (&s.of, &s.amt, s.noun.is_empty()) {
                if !each || asks(&o) || self.c.wh != Wh::No || o.more != 0 || !matches!(o.amt, Amt::Num(_)) { return no("whether each has that or all together is open") }
                self.set_of(&Np { det: "the".into(), ..(**of).clone() })?;
                self.w.heard.push(n.clone());
                self.silent(pps, t)?;
                let x = self.qty(&o)?;
                if self.w.lines.iter().any(|l| matches!(&l.key, Key::Stock { kind, .. } if self.covers(kind, &x.kind) || self.covers(&x.kind, kind))) { return no("whether these are new ones was not said") }
                let (n, k) = (self.told_var("how many of them", &Val::num(n.clone()))?, self.told_var(&format!("{} for each of them", show(&x.kind, true)), &x.v)?);
                return self.tell(&[], Q { v: n.mul(&k), kind: x.kind }, t, false);
            }
            if each && t.left { return no("what each has left was not understood") }
            let q = match &s.of { Some(of) if s.noun.is_empty() => self.set_of(&Np { det: "the".into(), ..(**of).clone() })?, _ => self.qty(&Np { of: None, rel: vec![], det: if s.det == "every" { "each".into() } else { s.det.clone() }, ..s.clone() })? };
            self.silent(pps, t)?;
            let ask = asks(&o);
            let x = self.qty(&o)?;
            if ask {
                let Some(r) = self.rate_of(&x.kind, &q.kind, &x.v.dims) else {
                    if each { if let Some(v) = self.per_each(&x.kind, &q.kind, &x.v.dims)? { return self.equal(&x.v, &v) } }
                    return open(format!("how many {} one {} has was not said", show(&x.kind, true), show(&q.kind, false)));
                };
                self.w.note(format!("the question: how many {} {} have", show(&x.kind, true), self.much(&q.v, &q.kind)));
                return self.equal(&x.v, &if each && !t.all { r } else { r.mul(&q.v) });
            }
            if counted && !each && q.v.p.constant() != Some(Rat::one()) { return no("whether each has that or all together is open") }
            if counted && each { self.there(&q)? }
            self.extras(&o, &x)?;
            self.w.kind = Some(x.kind.clone());
            self.rate(x.kind.clone(), q.kind, x.v)?;
            if !each { let e = self.ent(&Np { amt: Amt::No, ..s.clone() })?; self.full(e, &x.kind) }
            return Ok(());
        }
        let ask = asks(&o);
        // "How many legs do they have", where only animals were counted
        if ask && s.pron == "they" && o.more == 0 && (["leg", "wheel"].contains(&o.noun.as_str())) && self.w.ents.iter().all(|e| !e.person) && t.plain() {
            let q = self.qty(&o)?;
            self.silent(pps, t)?;
            let Some(v) = self.derived(None, &q.kind, &q.v.dims)? else { return open(format!("how many {} each of them has was not said", show(&q.kind, true))) };
            self.w.note(format!("the question: all {} together", show(&q.kind, true)));
            return self.equal(&q.v, &v);
        }
        let who = self.who(Some(&s))?;
        if ask && o.more != 0 {
            let than = Self::take(pps, "than").map(Box::new).or(o.than.clone());
            let k = self.kind(&o)?;
            let d = if self.b.flag(&o.noun, "money") { dim("money") } else { self.dims_seen(&k)? };
            let mine = self.stocks(Some(&who), &k, Some(&d));
            if mine.is_empty() { return open("one of the two amounts was not said") }
            let v: Vec<Val> = mine.iter().map(|i| self.level(*i, false)).collect();
            let a = self.sum(&v)?;
            let b = self.qty(&Np { amt: Amt::Times(int(1)), more: 0, than, ..o.clone() })?;
            self.silent(pps, t)?;
            let v = self.plus(&a, &b.v, -1)?.times(&int(o.more.into()));
            self.w.note(format!("the question: how many {} {} {} than the other", show(&k, true), if o.more > 0 { "more" } else { "fewer" }, self.calls(&who)));
            self.ask(v, None, Form::Number, &k.noun);
            return Ok(());
        }
        if self.w.kind.is_none() && matches!(o.amt, Amt::Num(_)) && o.noun.is_empty() && o.of.is_none() { return no("how many of what was not said") }
        if ask && self.c.modal == "must" { return no("what has to be was not understood") }
        // "They each have the same number"
        let q = self.qty(&o)?;
        self.extras(&o, &q)?;
        self.silent(pps, t)?;
        self.tell(&who, q, t, ask)
    }
    /// What one holds is also what is in it now
    pub fn full(&mut self, e: usize, k: &Kind) {
        let Some(v) = self.w.rates.iter().rev().find(|r| r.of == *k).map(|r| r.val.clone()) else { return };
        let i = self.start(Some(e), k, &v.dims);
        let l = self.level(i, false);
        self.w.lines[i].told[0] = true;
        self.w.equal(&l, &v, From::Rule);
    }
    /// So many of a kind are there, nowhere in particular
    pub fn there(&mut self, q: &Q) -> R<()> {
        let i = match self.stock(None, &q.kind, &q.v.dims)? { Some(i) => i, None => self.start(None, &q.kind, &q.v.dims) };
        let l = self.level(i, false);
        if l.p == q.v.p { return Ok(()) }
        self.w.lines[i].told[0] = true;
        self.equal(&l, &q.v)
    }
}
