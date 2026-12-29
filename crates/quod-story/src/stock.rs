//! What is there: having and being, sets and their parts, sizes and how they compare.
use crate::clause::*;
use crate::events::events;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, join, Dims};
use crate::world::*;
use quod_num::Rat;

/// "in 2021"
fn year(n: &Np) -> Option<Rat> {
    match &n.amt { Amt::Num(x) if x.is_int() && *x >= int(1000) && *x < int(2200) && n.noun.is_empty() && n.of.is_none() && n.more == 0 && n.per == Per::No && n.det.is_empty() => Some(x.clone()), _ => None }
}
fn what_of(o: &Option<String>) -> &str { o.as_deref().unwrap_or_default() }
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
    /// A stock is told, or asked for
    pub fn tell(&mut self, who: &[usize], q: Q, t: &When, ask: bool) -> R<()> {
        let d = q.v.dims.clone();
        if ask && t.left {
            // What is left over from boxes and shares
            if let Some(i) = self.w.packs.iter().rposition(|p| self.covers(&q.kind, &p.of) && p.total.dims == d).filter(|i| { let p = &self.w.packs[*i]; !self.w.flows[p.flows..].iter().any(|f| f.slots.iter().any(|s| s.2 == p.into)) }) {
                let p = self.w.packs[i].clone();
                // Something was eaten or sold after that
                if self.w.flows[p.flows..].iter().any(|f| f.slots.iter().any(|s| self.covers(&q.kind, &s.2) || self.covers(&s.2, &q.kind))) { return no("what is left after that was not understood") }
                if let Some(e) = p.with.filter(|_| !who.is_empty()) {
                    if who != [e] { return no("whose are left was not understood") }
                    self.w.note(format!("the question: how many {} {} has as one of those who share", show(&q.kind, true), self.call(e)));
                    return self.equal(&q.v, &p.per);
                }
                self.w.packs[i].rest_asked = true;
                let r = self.w.packs[i].rest.clone();
                self.w.note(format!("the question: how many {} are left over", show(&q.kind, true)));
                return self.equal(&q.v, &r);
            }
        }
        if who.len() > 1 {
            // Several together
            let mut v = vec![];
            for w in who {
                let i = match self.stock(Some(*w), &q.kind, &d)? {
                    Some(i) => i,
                    None if ask => return open(format!("how many {} {} has was not said", show(&q.kind, true), self.call(*w))),
                    None => self.start(Some(*w), &q.kind, &d),
                };
                v.push(self.level(i, t.first))
            }
            let split = ask && who.iter().all(|w| self.stock(Some(*w), &q.kind, &d).is_ok_and(|i| i.is_some_and(|i| self.w.split.contains(&i))));
            if !t.joint && !split { return no("whether each has that or all together is open") }
            let s = self.sum(&v)?;
            if ask { let k = if q.kind.noun.is_empty() || q.kind.noun == "money" { "how much money".into() } else { format!("how many {}", show(&q.kind, true)) }; self.w.note(format!("the question: {k} {} have together", self.calls(who))) } else { self.w.note(format!("{}: {} together", self.calls(who), self.much(&q.v, &q.kind))) }
            if !ask { self.w.kind = Some(q.kind.clone()) }
            return self.equal(&s, &q.v);
        }
        let one = who.first().copied();
        // "How many cups are in the kitchen": the question is about the kitchen
        if let (true, true, Some(w)) = (ask, self.subject.is_empty(), one) { self.subject = vec![w] }
        let mut line = self.stock(one, &q.kind, &d)?;
        // "How many litres of the drink are there", after syrup and water were mixed
        if let (None, true, [a, b], true) = (line, ask && !t.left && !t.first, self.w.blend.clone().as_slice(), ["mix", "mixture", "drink", "juice", "paint", "liquid", "drinks", "squash", "cocktail", "solution", "dough", "punch"].contains(&q.kind.noun.as_str())) {
            if a.dims != d || self.w.ratio.iter().any(|r| r.0.noun == q.kind.noun) { return no("how much there is of the mixture was not understood") }
            let s = self.sum(&[a.clone(), b.clone()])?;
            self.w.note("the question: all that was mixed".into());
            return self.equal(&q.v, &s);
        }
        // "A ribbon is 2 m long. Zoe cuts off 45 cm. How many centimetres of ribbon are left?"
        if let (None, true, true) = (line, ask && t.left, d == dim("len")) {
            if let [i] = self.lengths().as_slice() {
                let Key::Attr { of, .. } = self.w.lines[*i].key else { return no("what is left of what?") };
                if self.w.lines[*i].fell && (q.kind.noun.is_empty() || self.w.ents[of].noun == q.kind.noun) && one.is_none() && t.dur.is_none() { let v = self.level(*i, false); self.w.note(format!("the question: {}", self.line_name(*i))); return self.equal(&q.v, &v) }
            }
        }
        // "8 guests sit at each table. How many tables are there?"
        if let (None, true, true, true) = (line, ask && !t.left && !t.first && t.plain(), d.is_empty(), self.w.packs.is_empty() && self.w.flows.is_empty() && !q.kind.noun.is_empty() && self.stocks(None, &q.kind, None).is_empty()) {
            let r: Vec<Rate> = self.w.rates.iter().filter(|r| r.per == q.kind && !r.of.noun.is_empty()).cloned().collect();
            if let [r] = r.as_slice() {
                let all = self.stocks(None, &r.of, Some(&r.val.dims));
                if let ([i], false) = (all.as_slice(), r.room) { if !matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].person || self.w.ents[*h].noun == r.per.noun) {
                    let v = self.boxes(&q.kind, None, false)?;
                    self.w.note(format!("the question: how many {} that makes", show(&q.kind, true)));
                    return self.equal(&q.v, &v);
                } }
            }
        }
        // Water in a tank of which only its size was told
        if let (None, true, Some(w), true) = (line, ask, one, self.b.flag(&q.kind.noun, "mass") && !d.is_empty()) { line = self.stocks(Some(&[w]), &Kind::default(), Some(&d)).into_iter().find(|i| matches!(&self.w.lines[*i].key, Key::Stock { kind, .. } if kind.noun.is_empty())) }
        // "They sit in groups of 4. How many groups are there?"
        if let (None, true, Some(p)) = (line, ask && !t.left && !t.first, self.w.packs.iter().find(|p| self.covers(&q.kind, &p.into) && d.is_empty() && !p.count_known).cloned()) {
            self.w.note(format!("the question: the number of {}", show(&q.kind, true)));
            return self.equal(&q.v, &p.count);
        }
        // "There were 32 eggs in the kitchen. Now there are only 19": the same eggs
        if line.is_none() && !ask && one.is_none() && (t.now || t.left || t.then || self.c.advs.iter().any(|a| a == "only")) {
            let all = self.stocks(None, &q.kind, Some(&d));
            if let [i] = all.as_slice() { if matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), kind } if *kind == q.kind && !self.w.ents[*h].person) { line = Some(*i) } }
        }
        if line.is_none() && ask {
            if let Some(v) = self.derived(one, &q.kind, &d)? { self.w.note(format!("the question: how many {} there are", show(&q.kind, true))); return self.equal(&q.v, &v) }
            // Nobody named: the stock that is there. A place named only in the question: the same
            let all = self.stocks(None, &q.kind, Some(&d));
            let named = one.is_some_and(|w| self.w.ents[w].person || self.w.ents[w].many);
            let place = one.map_or(String::new(), |w| self.w.ents[w].noun.clone());
            let placed = all.iter().any(|i| matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if !self.w.ents[*h].person) && !self.w.lines[*i].tags.contains(&place));
            if !named && !(one.is_some() && placed) {
                // Of a stock nobody told anything of, nothing can be said
                let told: Vec<usize> = all.iter().copied().filter(|i| self.w.lines[*i].told.contains(&true)).collect();
                let all = if t.left && !told.is_empty() { told } else { all };
                line = match all.as_slice() { [] => None, [i] => Some(*i), _ => {
                    // Red and blue ones on the same table are all counted; those of two owners can be meant one by one
                    let owner = |i: &usize| match &self.w.lines[*i].key { Key::Stock { who, .. } => *who, _ => None };
                    let k = if (t.left || t.first) && all.iter().any(|i| owner(i) != owner(&all[0])) && all.iter().any(|i| owner(i).is_none_or(|o| self.w.ents[o].person)) && !all.iter().all(|i| self.w.split.contains(i)) { self.pick(all.len() + 1) } else { 0 };
                    Some(if k > 0 { all[k - 1] } else { self.sum_all(&all, &q.kind)? })
                } };
            }
            if line.is_none() && one.is_none_or(|w| !self.w.ents[w].person) {
                // "Four ninths of them are pears. How many pears are there?"
                let v: Vec<Val> = self.w.parts.iter().filter(|p| p.what == show(&q.kind, false)).map(|p| p.val.clone()).collect();
                if let [v] = v.as_slice() { self.w.note(format!("the question: the part that is \"{}\"", show(&q.kind, false))); return self.equal(&q.v, v) }
                // "16 of the pupils are girls. How many boys are there?"
                if let Some(other) = self.b.fact(&q.kind.noun, "pair").filter(|_| q.kind.marks.is_empty()) {
                    let v: Vec<Part> = self.w.parts.iter().filter(|p| p.what == *other || p.what == many_of(&other)).cloned().collect();
                    if let ([p], 1) = (v.as_slice(), self.w.parts.len()) {
                        let x = self.plus(&p.all, &p.val, -1)?;
                        self.w.note(format!("the question: all {} but the {}", show(&p.set, true), many_of(&other)));
                        return self.assume(&q.v, &x, &format!("Whoever is no {other} here is a {}.", q.kind.noun));
                    }
                }
            }
            if line.is_none() { return open(format!("how many {} {} was not said", show(&q.kind, true), one.map_or("there are".into(), |w| format!("{} has", self.call(w))))) }
        }
        // Who breaks 4 of 9 pencils has 9, or 5 that can still be used; and an empty bottle is a bottle
        let spoilt = |f: &Flow| f.verb == "break" || f.verb == "drink" && f.slots.iter().any(|s| s.0 == "goods" && s.1.dims.is_empty() && ["bottle", "can", "glass", "cup", "carton"].contains(&s.2.noun.as_str()));
        if ask && !t.left && (!t.now && one.is_some_and(|w| self.w.ents[w].person) || self.w.flows.iter().any(|f| f.verb == "drink")) && self.w.flows.iter().any(|f| !f.habit && spoilt(f) && f.slots.iter().any(|s| s.0 == "goods" && (self.covers(&q.kind, &s.2) || self.covers(&s.2, &q.kind)))) { return open("whether the broken or empty ones are counted was not said") }
        // "24 apples on the tree. Papa eats 8 apples. How many are on the tree?": from where his came was not said
        let elsewhere = |f: &Flow| f.verb == "eat" && f.who.iter().any(|w| self.w.ents[*w].person);
        if ask && !t.left && !t.now && one.is_some_and(|w| ["tree", "bush"].contains(&self.w.ents[w].noun.as_str())) && self.w.flows.iter().any(|f| !f.habit && elsewhere(f) && f.slots.iter().any(|s| s.0 == "goods" && s.2 == q.kind)) { return open("whether what was eaten came from these was not said") }
        if let (true, Some(i), Some(w), false) = (ask, line, one, t.left || t.first) { if self.w.guests.contains(&i) && self.w.ents[w].person { return open("whether the others took from these was not said") } }
        let Some(i) = line else {
            let i = self.start(one, &q.kind, &d);
            self.w.lines[i].tags = t.tags.clone();
            self.w.lines[i].stands = t.now || t.left;
            self.w.lines[i].at = t.tags.iter().map(|x| (0, x.clone())).collect();
            self.w.lines[i].clock = self.w.clock;
            let v = self.level(i, false);
            self.w.lines[i].told[0] = true;
            self.w.last = Some((v.clone(), q.kind.clone(), String::new()));
            self.w.note(format!("{}: {}", self.line_name(i), self.number(&q.v)));
            self.w.kind = Some(q.kind.clone());
            return self.equal(&v, &q.v);
        };
        // "Twice as many hens as ducks. He has 48 birds": the birds are not the ducks alone
        if let (false, false, Key::Stock { kind, .. }) = (ask, self.w.lines[i].changed || self.w.lines[i].told.contains(&true), &self.w.lines[i].key) { if *kind != q.kind && kind.noun != q.kind.noun && self.w.lines.iter().enumerate().any(|(j, l)| j != i && matches!(&l.key, Key::Stock { who, .. } if *who == one)) { return no(format!("whether the {} are the only {} is open", show(kind, true), show(&q.kind, true))) } }
        if !ask { self.w.last = Some((q.v.clone(), q.kind.clone(), String::new())) }
        let past = self.c.tense == Tense::Past;
        let x = &self.w.lines[i];
        let last_told = *x.told.last().unwrap_or(&false);
        let (changed, before, moves) = (x.changed, x.past, x.lv.len());
        let name = self.line_name(i);
        if ask {
            if !t.first { self.savings(i)? }
            if t.left { self.earnings(i)? }
            // "He sells half of the animals. How many cows does he have?"
            if self.w.lines[i].blur && !t.first { return open(format!("how many {} were among them was not said", show(&q.kind, true))) }
            if t.first && self.w.lines[i].mixed { return open("whether that happened before or after the amount that was told is open") }
            if t.first && !self.w.origin.is_empty() { return open("how many there were before that was not said") }
            if t.first { let v = self.level(i, true); self.w.note(format!("the question: {name} at first")); return self.equal(&v, &q.v) }
            let going = t.dur.is_some();
            for (x, by, event) in self.w.doubts.clone() {
                let whole = self.c.objs.iter().chain(&self.c.subj).any(|n| n.marks.iter().any(|m| m == "whole" || m == "intact"));
                match event.as_str() {
                    "wield" if t.left => self.assume(&x, &by, "What was used is gone.")?,
                    "hatch" if t.left => self.assume(&x, &by, "An egg that has hatched is no egg any more.")?,
                    "drop" if t.left && self.b.is_a(&q.kind.noun, "breaks") => self.assume(&x, &by, "What was dropped is broken and does not count.")?,
                    "drop" if whole => self.assume(&x, &by, "What was dropped is broken.")?,
                    "douse" if self.c.verb == "burn" => self.assume(&x, &by, "What was blown out does not burn.")?,
                    _ => {}
                }
            }
            if t.left && !(changed && self.w.lines[i].fell) && !going { return no("nothing was taken away, so \"left\" has no meaning here") }
            if self.w.shift.is_some() { return no("which moment is asked was not understood") }
            let (later, sooner) = (self.w.lines[i].later, self.w.lines[i].sooner);
            if later > 0 || t.gone || t.ahead {
                if going { return no("which moment is asked was not understood") }
                let v = self.level_at(i, t)?;
                self.w.note(format!("the question: {name}{}", if t.gone { " then" } else if self.c.tense == Tense::Will || t.ahead { " after that" } else { " now" }));
                return self.equal(&q.v, &v);
            }
            if sooner > 0 && t.tags.iter().any(|x| self.b.flag(x, "when") || self.says(x, "when") || x.parse::<i64>().is_ok()) { return no("which moment is asked was not understood") }
            let when = self.moment(i, t)?;
            // "How many did he have?" can be before or after what happened
            let early = past && moves > 1 && !t.now && !t.left;
            let first = if let Some(f) = when { f } else { early } && if when.is_some() { true } else if !before || self.w.told_now { true } else { self.pick(2) == 1 };
            let mut v = self.level(i, first);
            if !first { v = self.habits(i, v, t)? }
            self.w.note(format!("the question: {name}{}", if first { " at first" } else if changed { " at the end" } else { "" }));
            return self.equal(&q.v, &v);
        }
        if t.dur.is_some() || self.w.shift.is_some() { return no("a time has no place here") }
        self.w.kind = Some(q.kind.clone());
        if self.w.lines[i].later > 0 { return no("whether this holds before or after what is to come is open") }
        // "Kim gives Tom 4 pens. She has 9 pens": before that or after it?
        let marked = t.first || t.then || t.now || t.left;
        if changed && !marked && !self.w.lines[i].told.contains(&true) && (self.w.lines[i].past == past) && self.pick(2) == 1 {
            let v = self.level(i, true);
            self.w.note(format!("{name} before that: {}", self.number(&q.v)));
            self.w.lines[i].told[0] = true;
            return self.equal(&v, &q.v);
        }
        // "Every child gets 3 balloons. There are 14 children": nobody came or went
        if t.first || !changed && moves == 1 && self.w.lines[i].told == [false] && !t.then && !t.now && !t.left || past && !before && !t.then && !t.now && !t.left && changed {
            let v = self.level(i, true);
            self.w.note(format!("{name} at first: {}", self.number(&q.v)));
            self.w.lines[i].told[0] = true;
            return self.equal(&v, &q.v);
        }
        self.w.told_now |= !past && before;
        self.w.lines[i].past = past;
        self.w.lines[i].stands = t.now || t.left;
        self.w.note(format!("{name} then: {}", self.number(&q.v)));
        if last_told && (before != past || t.now || t.then || t.left) {
            // Something happened in between that was not told
            let l = &mut self.w.lines[i];
            l.lv.push(q.v);
            l.told.push(true);
            return Ok(());
        }
        let v = self.level(i, false);
        *self.w.lines[i].told.last_mut().unwrap() = true;
        self.equal(&v, &q.v)
    }
    /// "on a table that is 2 metres long"
    fn place_rel(&mut self, p: &Np) -> R<()> {
        if p.rel.is_empty() { return Ok(()) }
        let s = self.subject.clone();
        self.who(Some(p))?;
        self.subject = s;
        Ok(())
    }
    /// "at midday", "on Monday": is it the beginning (true) or the end that is asked?
    fn moment(&self, i: usize, t: &When) -> R<Option<bool>> {
        let l = &self.w.lines[i];
        let whens: Vec<&String> = t.tags.iter().filter(|x| self.b.flag(x, "when") || self.says(x, "when")).collect();
        let now: Option<i64> = t.tags.iter().find_map(|x| x.parse().ok());
        if whens.is_empty() && now.is_none() || l.lv.len() < 2 { return Ok(None) }
        if let Some(m) = now {
            let last = self.w.flows.iter().filter_map(|f| f.clock).max().or(l.clock);
            if l.clock == Some(m) { return Ok(Some(true)) }
            return if last.is_some_and(|x| x <= m) { Ok(Some(false)) } else { no("which moment is asked was not understood") };
        }
        self.heeded.set(true);
        let end = self.w.flows.last().is_some_and(|f| whens.iter().all(|x| f.tags.contains(x)));
        let start = whens.iter().all(|x| l.tags.contains(x));
        let late = whens.iter().all(|x| self.b.flag(x, "late") || self.says(x, "late"));
        match (start, end) { (true, false) => Ok(Some(true)), (false, true) => Ok(Some(false)), (false, false) if late => Ok(Some(false)), _ => no("which moment is asked was not understood") }
    }
    fn sum_all(&mut self, all: &[usize], k: &Kind) -> R<usize> {
        let v: Vec<Val> = all.iter().map(|i| self.level(*i, false)).collect();
        let s = self.sum(&v)?;
        if all.iter().any(|i| self.w.lines[*i].later > 0) { return no("which moment is asked was not understood") }
        self.w.note(format!("{} are all together the {}", all.iter().map(|i| self.line_name(*i)).collect::<Vec<_>>().join(" and "), show(k, true)));
        let changed = all.iter().any(|i| self.w.lines[*i].changed);
        let fell = all.iter().any(|i| self.w.lines[*i].fell);
        let mut l = Line { changed, fell, ..Line::new(Key::Stock { who: None, kind: k.clone() }, vec![s], true, self.w.past) };
        if changed {
            let v: Vec<Val> = all.iter().map(|i| self.level(*i, true)).collect();
            l.lv.insert(0, self.sum(&v)?);
            l.told.insert(0, false);
        }
        self.w.lines.push(l);
        Ok(self.w.lines.len() - 1)
    }
    /// "uses 4 kg each day": what is left after some days
    fn habits(&mut self, l: usize, v: Val, t: &When) -> R<Val> {
        let Some(d) = &t.dur else { return Ok(v) };
        let Key::Stock { kind, who } = self.w.lines[l].key.clone() else { return Ok(v) };
        let mut v = v;
        let mut n = 0;
        for f in self.w.flows.clone() {
            let (Some(e), true) = (events().get(&f.event), f.habit) else { continue };
            for s in f.slots.iter().filter(|s| s.0 == "goods" && self.covers(&kind, &s.2)) {
                for (w, g, up, _, _) in &e.stocks {
                    let his = who.is_none_or(|w| f.who.first() == Some(&w) || !self.w.ents[w].person);
                    if g == "goods" && w == "who" && his { let d = self.stretch(&f.who, d)?; v = self.plus(&v, &s.1.mul(&d), if *up { 1 } else { -1 })?; n += 1 }
                }
            }
        }
        if n == 0 { return no("what happened in that time was not said") }
        Ok(v)
    }
    pub fn rate_of(&self, a: &Kind, b: &Kind, d: &Dims) -> Option<Val> {
        if let Some(r) = self.w.rates.iter().find(|r| (self.covers(a, &r.of) || r.of.noun.is_empty() && !d.is_empty()) && (self.covers(&r.per, b) || self.covers(b, &r.per)) && r.val.dims == *d) { return Some(r.val.clone()) }
        if !d.is_empty() || !a.marks.is_empty() { return None }
        Some(Val::num(Rat::parse(&self.b.fact(&b.noun, &format!("{}s", a.noun))?)?))
    }
    /// How many there are of a kind, from boxes and what is in each
    pub fn derived(&mut self, who: Option<usize>, k: &Kind, d: &Dims) -> R<Option<Val>> {
        if let Some(p) = self.w.packs.iter().find(|p| self.covers(k, &p.into) && d.is_empty()) { return Ok(Some(p.count.clone())) }
        if !self.stocks(None, k, Some(d)).is_empty() { return Ok(None) }
        let rates: Vec<Rate> = self.w.rates.iter().filter(|r| self.covers(k, &r.of) && r.val.dims == *d).cloned().collect();
        if rates.iter().any(|r| r.room) { return open(format!("how many {} are really in them was not said", show(k, true))) }
        let mut v = vec![];
        for r in &rates { if let Some(n) = self.count(&r.per) { v.push(r.val.mul(&n)) } }
        if v.len() > 1 { return Ok(None) }
        // "Robert takes 3 books": from these or from others was not said
        if v.len() == 1 && self.w.flows.iter().any(|f| !f.habit && (["take", "take away"].contains(&f.verb.as_str()) || events().get(&f.event).is_some_and(|e| !e.stocks.is_empty())) && f.slots.iter().any(|s| s.0 == "goods" && (self.covers(k, &s.2) || self.covers(&s.2, k)))) { return open(format!("whether the {} in them are the same after that was not said", show(k, true))) }
        if v.len() == 1 { return Ok(v.pop()) }
        if !d.is_empty() || !self.b.known_noun(&k.noun) { return Ok(None) }
        // Legs and wheels of all animals and vehicles that are there
        let mut s: Option<Val> = None;
        // "The legs of the cows" are not those of the hens
        let only: Vec<usize> = who.map(|w| self.w.ents[w].noun.clone()).filter(|n| !n.is_empty()).map_or(vec![], |n| self.stocks(None, &Kind { noun: n, marks: vec![] }, None));
        if only.is_empty() && who.is_some_and(|w| self.b.fact(&self.w.ents[w].noun, "legs").is_some()) { return Ok(None) }
        for (i, l) in self.w.lines.clone().into_iter().enumerate() {
            if !only.is_empty() && !only.contains(&i) { continue }
            let Key::Stock { kind, who: h } = &l.key else { continue };
            if !l.lv[0].dims.is_empty() || kind == k || only.is_empty() && who.is_some() && h.is_some() && who != *h { continue }
            let Some(r) = self.rate_of(k, kind, d) else { return Ok(None) };
            let x = r.mul(l.now());
            self.w.eqs_known(format!("A {} has {} {}.", show(kind, false), self.number(&r), show(k, true)));
            s = Some(match s { Some(s) => self.plus(&s, &x, 1)?, None => x });
        }
        Ok(s)
    }
    /// How many of a kind there are, as told
    pub fn count(&mut self, k: &Kind) -> Option<Val> {
        let all = self.stocks(None, k, Some(&Dims::new()));
        if all.len() == 1 { return Some(self.level(all[0], false)) }
        if !all.is_empty() { return None }
        let f: Vec<Val> = self.w.flows.iter().filter(|f| !f.habit).flat_map(|f| f.slots.iter().filter(|s| s.0 == "goods" && self.covers(k, &s.2) && s.1.dims.is_empty()).map(|s| s.1.clone())).collect();
        if !f.is_empty() { return if f.len() == 1 { Some(f[0].clone()) } else { None } }
        let r = self.w.rates.iter().find(|r| self.covers(k, &r.of) && r.val.dims.is_empty() && r.per != *k && !r.room).cloned()?;
        let n = self.count(&r.per)?;
        Some(r.val.mul(&n))
    }
    // ---------------------------------------------------------------- to be
    pub fn be(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        if c.adj.as_ref().is_some_and(|a| self.b.sense(&a.word, "adj").is_some_and(|s| s.has("end")) && a.deg == Deg::Plain && a.by == Amt::No) {
            // "The cake has to be ready at 5 pm", "when is it done"
            if c.wh == Wh::When || c.wh == Wh::No && !t.clock.is_empty() && !c.not { return self.starts(false, None, pps, t) }
        }
        if let (Some(s), [o], Wh::No) = (&c.subj, c.objs.as_slice(), c.wh) { if let (Some((m, sure)), true) = (o.time, s.pron == "it" || s.noun == "time") {
            // "It is 8:15 am"
            if c.not || !t.plain() || !pps.is_empty() || !self.w.spans.is_empty() { return no("what this says about the time was not understood") }
            let v = self.told_var("the time now", &Val::of(int(m), dim("clock")))?;
            self.w.note(format!("now it is {}", crate::say::clock(m, true)));
            self.w.spans.push(Span { noun: "until".into(), start: Some(v), end: None, dur: None, sure, at: vec![int(m)], plan: false });
            return Ok(());
        } }
        // "How long is it until 4 pm"
        if let (Wh::Amount, [(p, m, sure)], Some(i)) = (c.wh, t.clock.as_slice(), self.w.spans.iter().position(|s| s.noun == "until")) {
            let how = c.adj.as_ref().filter(|a| a.word == "long" && a.deg == Deg::Plain).map(|a| a.by.clone()).or(c.objs.iter().chain(&c.subj).find(|o| matches!(&o.amt, Amt::AskUnit(u) if u.dims == dim("time")) && o.more == 0).map(|o| o.amt.clone()));
            let (Some(how), true) = (how, ["until", "till", "to"].contains(&p.as_str()) && c.subj.as_ref().is_some_and(|s| ["it", "there"].contains(&s.pron.as_str()) || asks(s))) else { return no("what is asked about the time was not understood") };
            let (m, sure) = (*m, *sure);
            t.clock.clear();
            self.silent(pps, t)?;
            let v = self.told_var("the end", &Val::of(int(m), dim("clock")))?;
            let s = &mut self.w.spans[i];
            if s.end.is_some() { return no("two times for the same moment") }
            s.end = Some(v);
            s.sure &= sure;
            s.at.push(int(m));
            self.join_span(i)?;
            let Some(d) = self.w.spans[i].dur.clone() else { return no("the times were not understood") };
            self.w.note("the question: the time in between".into());
            self.ask(d, if let Amt::AskUnit(u) = how { Some(u) } else { None }, Form::Number, "");
            return Ok(());
        }
        // "What was her profit?"
        if let (Wh::Amount, Some(o)) = (c.wh, c.objs.iter().chain(&c.subj).find(|o| !asks(o) && self.b.flag(&o.noun, "profit") && !number_in(o))) {
            if c.objs.len() + usize::from(c.subj.is_some()) != 2 || c.adj.is_some() { return no("which profit is asked was not understood") }
            let o = Np { amt: Amt::Ask, det: String::new(), own: None, ..o.clone() };
            return self.profit(&o, pps, t);
        }
        // "What is the area of the field?"
        if let (Wh::Amount, Some(o)) = (c.wh, c.objs.iter().chain(&c.subj).find(|o| !asks(o) && ["area", "perimeter"].contains(&o.noun.as_str()) && !number_in(o))) {
            if c.objs.len() + usize::from(c.subj.is_some()) != 2 || c.adj.is_some() || !pps.is_empty() || !t.plain() { return no("what is asked about the area was not understood") }
            let who = match (&o.of, &o.own) { (Some(x), None) => Some(self.thing(x)?), (None, Some(x)) if x.pron != "its" => Some(self.thing(x)?), _ => None };
            let find = |r: &Self, w: &str| -> Vec<(usize, Val)> { r.w.lines.iter().filter(|l| l.told[0] && l.lv.len() == 1).filter_map(|l| match &l.key { Key::Attr { of, what } if what == w && who.is_none_or(|x| x == *of) => Some((*of, l.now().clone())), _ => None }).collect() };
            let (long, wide) = (find(self, "length"), find(self, "width"));
            let ([(a, x)], [(b, y)]) = (long.as_slice(), wide.as_slice()) else { return open("how long and how wide it is was not said") } ;
            // Only of what is flat and has four right corners this is known
            let e = &self.w.ents[*a];
            let form = e.marks.iter().any(|m| m == "rectangular") || self.b.flag(&e.noun, "flat");
            let solid = self.w.lines.iter().any(|l| matches!(&l.key, Key::Attr { of, what } if of == a && ["height", "depth", "thickness"].contains(&what.as_str())));
            if !form || solid || e.marks.iter().any(|m| ["triangular", "round", "circular", "oval", "curved", "irregular"].contains(&m.as_str())) { return no(format!("what form {} has was not said", self.call(*a))) }
            if a != b || !["", "the"].contains(&o.det.as_str()) { return open("how long and how wide it is was not said") }
            let v = if o.noun == "area" { x.mul(y) } else { self.plus(x, y, 1)?.times(&int(2)) };
            let q = self.unknown(&format!("the {}", o.noun), &v.dims);
            self.w.note(format!("the question: the {} of {}", o.noun, self.call(*a)));
            self.assume(&q, &v, "It is a rectangle.")?;
            self.ask(q, None, Form::Number, "");
            return Ok(());
        }
        if c.wh == Wh::When || c.to.is_some() || t.per.is_some() { return no("what is asked about the time was not understood") }
        if c.wh == Wh::Which { return self.which(pps, t) }
        if let Some(a) = &c.adj { if !c.objs.is_empty() { return no("what this says was not understood") } return self.sized(a, pps, t) }
        let Some(mut s) = c.subj.clone() else { return no("who or what this is about was not said") };
        // "Only 9 were left": of what the talk is about
        if t.left && c.objs.is_empty() && matches!(s.amt, Amt::Num(_)) && s.noun.is_empty() && s.of.is_none() && s.more == 0 { if let Some(k) = &self.w.kind { s.noun = k.noun.clone(); s.marks = k.marks.clone() } }
        if s.pron == "there" {
            if c.objs.len() != 1 || c.not { return no("what is there was not understood") }
            let o = c.objs[0].clone();
            // "There is a discount of 25 percent"
            if let (true, Some(Amt::Part(r))) = (self.b.flag(&o.noun, "cut") && o.det == "a" && !asks(&o), o.of.as_ref().map(|x| x.amt.clone())) { return self.cheaper(None, &Np { amt: Amt::Part(r), known: true, ..Np::default() }, false, pps, t) }
            if matches!(o.amt, Amt::Part(_)) && self.b.flag(&o.noun, "cut") { return self.cheaper(None, &o, false, pps, t) }
            // "There are 14 cups in the kitchen and 6 cups in the hall": each in its own place
            let mut o = o;
            let place = |n: &Np| match n.post.as_slice() { [p] => ["in", "on", "at", "under", "inside"].contains(&p.prep.as_str()) && !number_in(&p.np) && !["each", "every"].contains(&p.np.det.as_str()), _ => false };
            let near = pps.iter().any(|p| ["in", "on", "at", "under", "inside"].contains(&p.prep.as_str()));
            if o.and.len() > 1 && o.and.iter().any(place) && !asks(&o) {
                let last = o.and.len() - 1;
                if near && o.and[..last].iter().any(place) { return no("which of them are where was not understood") }
                if o.and.iter().all(place) {
                    for mut n in std::mem::take(&mut o.and) { let p = n.post.remove(0).np; self.exist(Some(p), n, pps, t)? }
                    return Ok(());
                }
            }
            if !near && place(&o) && o.and.is_empty() && !asks(&o) { let p = o.post.remove(0); pps.push(p) }
            let Some(p) = Self::take(pps, "in on at under inside") else { return self.exist(None, o, pps, t) };
            if p.det == "each" || p.det == "every" || p.amt != Amt::No || p.det == "a" && asks(&o) { return self.in_each(Some(&o), &p, pps, t) }
            return self.exist(Some(p), o, pps, t);
        }
        if c.objs.is_empty() {
            if c.not { return no("what \"not\" changes here was not understood") }
            // "How many children are on the bus", "5 books are on the shelf"
            if matches!(s.amt, Amt::Num(_) | Amt::Ask | Amt::Some | Amt::Unit(..) | Amt::AskUnit(_)) {
                if c.modal == "must" { return no("what has to be was not understood") }
                if let (true, Some(d), Some(u)) = (asks(&s) && t.per.is_none() && s.more == 0, t.dur.clone(), self.b.unit(&s.noun).first().cloned()) { if u.dims == d.dims {
                    self.silent(pps, t)?;
                    self.w.note(format!("the question: how many {} make {}", many_of(&s.noun), self.number(&d)));
                    self.ask(d, Some(u), Form::Number, "");
                    return Ok(());
                } }
                if s.per != Per::No || t.dur.is_some() && !(t.left && asks(&s)) || !t.clock.is_empty() { return no("what this says was not understood") }
                let place = Self::take(pps, "in on at under inside");
                if let Some(w) = place.as_ref().filter(|_| t.joint && asks(&s) && s.more == 0).and_then(|p| self.all_named(p)) { let q = self.qty(&s)?; self.hear(place.as_ref().unwrap()); self.silent(pps, t)?; return self.tell(&w, q, t, true) }
                if let Some(p) = &place { if p.det == "each" || p.det == "every" || p.amt != Amt::No || p.det == "a" && asks(&s) { return self.in_each(Some(&s), p, pps, t) } }
                if place.is_none() && !t.left && !asks(&s) { return no("what this says about them was not understood") }
                return self.exist(place, s, pps, t);
            }
            // "Flat 23 is on the second floor"
            if c.wh == Wh::No && t.plain() && !t.joint && !number_in(&s) && !pps.is_empty() && c.modal.is_empty() { self.silent(pps, t)?; self.w.note("a place, and no number".into()); return Ok(()) }
            return self.timed(&s, pps, t);
        }
        if c.objs.len() > 1 { return no("too many things after \"is\"") }
        self.is_a(s, c.objs[0].clone(), pps, t)
    }
    /// "There are 8 oranges in each bag"
    pub fn in_each(&mut self, o: Option<&Np>, p: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let Some(o) = o else { return no("what is there was not said") };
        self.silent(pps, t)?;
        if o.more != 0 || !t.plain() || o.per != Per::No { return no("what is in them was not understood") }
        let ask = asks(o);
        let q = self.qty(o)?;
        if p.det == "each" || p.det == "every" || ask && p.det == "a" {
            // "on each of 3 trays"
            let k = match p.of.as_ref().filter(|_| p.noun.is_empty()) {
                Some(n) if matches!(n.amt, Amt::Num(_)) => { let n = self.qty(&Np { post: vec![], ..(**n).clone() })?; self.there(&n)?; n.kind }
                Some(n) => self.set(n)?.kind,
                None => self.kind(&Np { amt: Amt::No, ..p.clone() })?,
            };
            if ask {
                self.w.note(format!("the question: how many {} are in one {}", show(&q.kind, true), show(&k, false)));
                return match self.per_each(&q.kind, &k, &q.v.dims)? { Some(v) => self.equal(&q.v, &v), None => open(format!("how many {} are in each was not said", show(&q.kind, true))) };
            }
            self.extras(o, &q)?;
            self.w.kind = Some(q.kind.clone());
            return self.rate(q.kind, k, q.v);
        }
        let n = self.qty(p)?;
        if ask {
            self.w.note(format!("the question: how many {} are in {}", show(&q.kind, true), self.much(&n.v, &n.kind)));
            return match self.rate_of(&q.kind, &n.kind, &q.v.dims) { Some(r) => self.equal(&q.v, &r.mul(&n.v)), None => open(format!("how many {} are in one {} was not said", show(&q.kind, true), show(&n.kind, false))) };
        }
        // "45 chairs in 5 equal rows"
        self.w.kind = Some(q.kind.clone());
        self.there(&Q { v: q.v.clone(), kind: q.kind.clone() })?;
        self.w.note(format!("{} in {}", self.much(&q.v, &q.kind), self.much(&n.v, &n.kind)));
        if p.marks.iter().any(|m| m == "equal") || t.even { return self.pack(q, n, None).map(|_| ()) }
        self.there(&n)
    }
    /// How many of `a` in one `b`, from a total if it was not told
    pub fn per_each(&mut self, a: &Kind, b: &Kind, d: &Dims) -> R<Option<Val>> {
        if let Some(p) = self.w.packs.iter().find(|p| self.covers(b, &p.into) && self.covers(a, &p.of) && p.total.dims == *d) { return Ok(Some(p.per.clone())) }
        if let Some(r) = self.rate_of(a, b, d) { return Ok(Some(r)) }
        let all = self.stocks(None, a, Some(d));
        let ([i], Some(n)) = (all.as_slice(), self.count(b)) else { return Ok(None) };
        // Four bags and 36 cookies of the same person: that they are in the bags was not said
        if let Key::Stock { who: Some(h), .. } = &self.w.lines[*i].key { if self.w.ents[*h].person { return open(format!("whether the {} are in the {} was not said", show(a, true), show(b, true))) } }
        let total = self.level(*i, false);
        let v = self.unknown(&format!("{} in one {}", show(a, true), show(b, false)), d);
        self.assume(&v.mul(&n), &total, "There are equally many in each.")?;
        Ok(Some(v))
    }
    pub fn assume(&mut self, a: &Val, b: &Val, what: &str) -> R<()> {
        if self.w.equal(a, b, From::Assumed(what.into())) { Ok(()) } else { no("the two sides do not measure the same") }
    }
    pub fn exist(&mut self, place: Option<Np>, o: Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.beside = Beside::Stock;
        let ask = asks(&o);
        let mut o = o;
        if o.per != Per::No || t.dur.is_some() && !(ask && t.left) || !t.clock.is_empty() && !t.first { t.tags.extend(t.clock.drain(..).map(|c| c.1.to_string())); if o.per != Per::No || t.dur.is_some() { return no("what this says was not understood") } }
        if o.and.len() > 1 {
            // "4 dogs and 3 hens"
            if let Some(p) = &place { self.place_rel(p)? }
            let who = match &place { Some(p) => self.ents(p)?, None => vec![] };
            self.silent(pps, t)?;
            for x in &o.and {
                if !matches!(x.amt, Amt::Num(_)) && x.det != "a" { return no("how many of them there are was not said") }
                let q = self.qty(x)?;
                self.extras(x, &q)?;
                self.tell(&who, q, t, false)?
            }
            self.w.kind = None;
            return Ok(());
        }
        if self.b.flag(&o.noun, "event") && !ask && !(matches!(o.amt, Amt::Num(_)) && o.many && o.per == Per::No && o.of.is_none()) { return no("what comes in between was not understood") }
        let place = place.or_else(|| o.post.iter().position(|p| has("in on at under inside", &p.prep) && p.np.amt == Amt::No && p.np.det != "each" && !self.b.flag(&p.np.noun, "when")).map(|i| o.post.remove(i).np));
        if let Some(p) = &place { self.place_rel(p)? }
        let place = place.map(|p| Np { rel: vec![], ..p });
        let who = match &place { Some(p) => { let [e] = self.ents(p)?[..] else { return no("where this is was not understood") }; self.topic(e); vec![e] } None => vec![] };
        if ask && o.more != 0 {
            let Some(n) = Self::take(pps, "than").or(o.than.as_deref().cloned()) else {
                // "How many more houses are in our street": than in the other one that was told
                let k = self.kind(&o)?;
                let all = self.stocks(None, &k, Some(&Dims::new()));
                let (here, there): (Vec<usize>, Vec<usize>) = all.iter().partition(|i| matches!(&self.w.lines[**i].key, Key::Stock { who: Some(h), .. } if who.contains(h)));
                let ([x], [y], [_], Amt::Ask) = (here.as_slice(), there.as_slice(), who.as_slice(), &o.amt) else { return no("more than what?") };
                if !matches!(&self.w.lines[*y].key, Key::Stock { who: Some(_), .. }) { return no("more than what?") }
                self.silent(pps, t)?;
                let v = self.plus(&self.level(*x, false), &self.level(*y, false), -1)?.times(&int(o.more.into()));
                self.w.note(format!("the question: how many {} {} than {}", if o.more > 0 { "more" } else { "fewer" }, self.line_name(*x), self.line_name(*y)));
                self.ask(v, None, Form::Number, &k.noun);
                return Ok(());
            };
            self.silent(pps, t)?;
            let (ka, kb) = (self.kind(&o)?, self.kind(&n)?);
            let (x, y) = (self.stocks(None, &ka, Some(&Dims::new())), self.stocks(None, &kb, Some(&Dims::new())));
            let ([x], [y]) = (x.as_slice(), y.as_slice()) else { return open("one of the two amounts was not said") };
            if x == y { return no("the same thing is compared with itself") }
            let v = self.plus(&self.level(*x, false), &self.level(*y, false), -1)?.times(&int(o.more.into()));
            self.w.note(format!("the question: how many {} {} than {}", if o.more > 0 { "more" } else { "fewer" }, show(&ka, true), show(&kb, true)));
            self.ask(v, None, Form::Number, &ka.noun);
            return Ok(());
        }
        if let (false, true, Some(n)) = (ask, o.more != 0, o.than.take()) {
            // "6 more girls than boys"
            let (ka, kb) = (self.kind(&o)?, self.kind(&n)?);
            if ka == kb || n.noun.is_empty() { return no("the same thing is compared with itself") }
            let d = self.qty(&Np { more: 0, ..o.clone() })?.v;
            self.silent(pps, t)?;
            let mut v = vec![];
            for k in [&ka, &kb] {
                let all = self.stocks(None, k, Some(&d.dims));
                let i = match all.as_slice() { [] => self.start(who.first().copied(), k, &d.dims), [i] => *i, _ => return no("which of them are compared is open") };
                v.push(self.level(i, false))
            }
            // Every pupil is a girl or a boy
            if self.b.fact(&ka.noun, "pair").as_deref() == Some(kb.noun.as_str()) && ka.marks.is_empty() && kb.marks.is_empty() {
                let all: Vec<usize> = (0..self.w.lines.len()).filter(|i| matches!(&self.w.lines[*i].key, Key::Stock { kind, .. } if *kind != ka && *kind != kb && self.covers(kind, &ka) && self.covers(kind, &kb)) && self.w.lines[*i].lv.len() == 1).collect();
                match all.as_slice() { [] => {} [i] => { let (l, s) = (self.level(*i, false), self.plus(&v[0], &v[1], 1)?); self.assume(&l, &s, &format!("Whoever is no {} here is a {}.", ka.noun, kb.noun))? } _ => return no("which of them are compared is open") }
            }
            let s = self.plus(&v[1], &d, o.more.into())?;
            self.w.note(format!("{} {} {} than {}", self.number(&d), if o.more > 0 { "more" } else { "fewer" }, show(&ka, true), show(&kb, true)));
            return self.equal(&v[0], &s);
        }
        // "For every tulip there are three roses"
        if let Some(i) = pps.iter().position(|p| p.prep == "for" && p.np.det == "each") {
            let p = pps.remove(i).np;
            if ask || p.noun.is_empty() || number_in(&Np { det: String::new(), ..p.clone() }) || !matches!(o.amt, Amt::Num(_)) || o.more != 0 || !t.plain() { return no("how many there are for each was not understood") }
            let k = self.kind(&p)?;
            let q = self.qty(&o)?;
            self.silent(pps, t)?;
            return self.rate(q.kind, k, q.v);
        }
        let q = self.qty(&o)?;
        self.extras(&o, &q)?;
        self.silent(pps, t)?;
        self.tell(&who, q, t, ask)
    }
    // ---------------------------------------------------------------- parts of a set
    pub fn part_verb(&mut self, who: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let Some(s) = who else { return no("who does this was not said") };
        // "The others cycle"
        let s = if s.noun == "other" && s.det == "the" && s.many && !s.known && s.amt == Amt::No && s.of.is_none() && s.marks.is_empty() { Np { other: true, noun: String::new(), ..s } } else { s };
        if !(matches!(s.amt, Amt::Num(_) | Amt::Part(_) | Amt::Ask | Amt::AskPart(_)) || s.other) || !t.plain() || t.joint || !matches!(c.modal.as_str(), "" | "can") { return no(format!("what \"{}\" changes was not understood", c.verb)) }
        // "230 of them come by bus, 95 walk"
        let row = self.w.parts.last().is_some_and(|p| self.w.kind.as_ref() == Some(&p.set)) && self.w.flows.iter().all(|f| f.habit);
        if !row && c.short && c.objs.is_empty() && matches!(s.amt, Amt::Num(_)) && s.noun.is_empty() && s.of.is_none() { return no("who does this was not said") }
        // "5 boats came", "21 drove away": something changes, and that is no part of those that are there
        let moves = ["arrive", "leave", "lose", "use", "take", "move", "make"].iter().any(|e| self.b.frames_of(&c.senses, e));
        if moves && c.wh == Wh::No && s.of.is_none() && !s.other && (c.tense == Tense::Past || c.perfect) || c.advs.iter().any(|a| self.says(a, "way")) { return no(format!("what \"{}\" changes was not understood", c.verb)) }
        let mut what = vec![c.verb.clone()];
        for o in &c.objs { if o.amt != Amt::No || o.of.is_some() { return no("what they do was not understood") } what.push(self.part_key(o)) }
        what.extend(pps.iter().filter(|p| p.np.amt == Amt::No).map(|p| format!("{} {}", p.prep, p.np.noun)));
        self.silent(pps, t)?;
        self.part(&s, what.join(" "), c.not, None)
    }
    fn part_key(&self, o: &Np) -> String {
        if o.noun.is_empty() { o.marks.join(" ") } else { format!("{} {}", self.marks(o).join(" "), o.noun).trim().to_string() }
    }
    pub fn part(&mut self, s: &Np, what: String, not: bool, opposite: Option<String>) -> R<()> {
        if s.per != Per::No || s.more != 0 { return no("how many of them was not understood") }
        if matches!(s.amt, Amt::Ask | Amt::AskPart(_)) {
            let k = if s.noun.is_empty() { None } else { Some(self.kind(s)?) };
            // "25 have a bike. 5 sell their bikes"
            if self.w.flows.iter().any(|f| !f.habit && f.slots.iter().any(|x| !x.2.noun.is_empty() && what.split(' ').any(|w| w == x.2.noun))) { return open(format!("how many are \"{what}\" after that was not said")) }
            let mut all: Vec<Val> = vec![];
            for p in self.w.parts.clone() {
                if k.as_ref().is_some_and(|k| !self.covers(k, &p.set) && !self.covers(&p.set, k)) { continue }
                if let (Amt::AskPart(_), Some(o)) = (&s.amt, s.of.as_ref().filter(|o| !o.noun.is_empty())) { let k = self.kind(o)?; if number_in(o) || !self.covers(&k, &p.set) && !self.covers(&p.set, &k) { continue } }
                let same = p.what == what;
                if !same && opposite.as_ref() != Some(&p.what) { continue }
                let v = if same != not { p.val.clone() } else { self.plus(&p.all, &p.val, -1)? };
                // Half full is neither: that there are none of these is taken for granted, and said
                let v = if !same && ["empty", "full"].contains(&what.as_str()) { let x = self.unknown(&format!("those that are {what}"), &v.dims); self.assume(&x, &v, &format!("What is not {} is {what}.", p.what))?; x } else { v };
                self.w.note(format!("the question: the part that is {}\"{what}\"", if not { "not " } else { "" }));
                if let Amt::AskPart(percent) = s.amt {
                    let v = self.ratio(&v, &p.all)?;
                    self.ask(v, None, if percent { Form::Percent } else { Form::Fraction }, "");
                    return Ok(());
                }
                all.push(v);
            }
            if all.is_empty() { return open(format!("how many are {}\"{what}\" was not said", if not { "not " } else { "" })) }
            if all.len() > 1 { return no("which of the parts is asked is open") }
            let noun = k.map_or(String::new(), |k| k.noun);
            self.ask(all.remove(0), None, Form::Number, &noun);
            return Ok(());
        }
        if not && (s.other || !self.w.parts.is_empty()) { return no("what \"not\" changes beside the other parts was not understood") }
        // The set they are part of
        let the = |k: Kind| Np { det: "the".into(), noun: k.noun, marks: k.marks, many: true, known: true, ..Np::default() };
        // 3/4 of them is a share, and no number of heads
        let s = &if let (Amt::Num(x), Some(_)) = (&s.amt, &s.of) { if x.is_int() { s.clone() } else { Np { amt: Amt::Part(x.clone()), ..s.clone() } } } else { s.clone() };
        let (set, val) = match (&s.amt, &s.of) {
            (Amt::Part(r), Some(o)) => { let q = self.set_of(o)?; let v = q.v.times(r); (q, v) }
            // "A school has 400 pupils. 45 percent are boys."
            (Amt::Part(r), None) if !s.other && s.noun.is_empty() && self.w.parts.is_empty() && !self.w.flows.iter().any(|f| !f.habit) => {
                let k = self.w.kind.clone().ok_or(Why::No("how many of them was not said".into()))?;
                let q = self.set_of(&the(k))?;
                let v = q.v.times(r);
                (q, v)
            }
            (Amt::Num(n), Some(o)) => (self.set_of(o)?, Val::num(n.clone())),
            (Amt::Num(n), None) => { let k = self.kind(s)?; (self.set_of(&the(k))?, Val::num(n.clone())) }
            (Amt::No, None) if s.other => {
                let k = if s.noun.is_empty() { self.w.kind.clone().ok_or(Why::No("the rest of what?".into()))? } else { self.kind(s)? };
                let q = self.set_of(&the(k))?;
                let mut v = q.v.clone();
                for p in self.w.parts.clone() { if p.set == q.kind { v = self.plus(&v, &p.val, -1)? } }
                (q, v)
            }
            _ => return no("how many of them was not said"),
        };
        let val = self.told_var(&format!("{} that are \"{what}\"", show(&set.kind, true)), &val)?;
        let v = if not { self.plus(&set.v, &val, -1)? } else { val.clone() };
        self.w.note(format!("a part of the {}: {}\"{what}\"", show(&set.kind, true), if not { "not " } else { "" }));
        // No part is larger than the whole
        let other = self.unknown(&format!("the other {}", show(&set.kind, true)), &set.v.dims);
        let s = self.plus(&other, &val, 1)?;
        if !self.w.equal(&s, &set.v, From::Rule) { return no("the part and the whole do not measure the same") }
        self.w.kind = Some(set.kind.clone());
        self.w.last = Some((v.clone(), set.kind.clone(), String::new()));
        self.w.parts.push(Part { set: set.kind, all: set.v, what, val: v });
        Ok(())
    }
    /// The whole that a share is taken of; "the 26 children" tells it at the same time
    pub fn set_of(&mut self, n: &Np) -> R<Q> {
        if let (Amt::Num(x), true) = (&n.amt, n.pron.is_empty()) {
            let k = self.kind(&Np { post: vec![], ..n.clone() })?;
            if self.stocks(None, &k, Some(&Dims::new())).is_empty() {
                let who = match n.post.iter().find(|p| has("in on at from", &p.prep)) { Some(p) => self.ents(&p.np)?.first().copied(), None => None };
                let i = self.start(who, &k, &Dims::new());
                self.w.lines[i].told[0] = true;
                let l = self.level(i, false);
                self.equal(&l, &Val::num(x.clone()))?;
                return Ok(Q { v: l, kind: k });
            }
        }
        // "14 rows with 20 seats each": all the seats
        if n.pron.is_empty() && !n.noun.is_empty() && n.own.is_none() && n.of.is_none() && n.post.is_empty() && !matches!(n.amt, Amt::Num(_)) {
            let k = self.kind(n)?;
            if self.stocks(None, &k, None).is_empty() && self.w.flows.is_empty() { if let Some(v) = self.derived(None, &k, &Dims::new())? { return Ok(Q { v, kind: k }) } }
        }
        self.set(n)
    }
    pub fn ratio(&mut self, a: &Val, b: &Val) -> R<Val> {
        let v = self.w.var("the share", &join(&a.dims, &b.dims, -1), false);
        if !self.w.equal(&v.mul(b), a, From::Rule) { return no("these do not measure the same") }
        Ok(v)
    }
    // ---------------------------------------------------------------- what something is
    /// "Tim is 9", "13 of the pupils are boys", "what is the price of a lamp"
    fn is_a(&mut self, s: Np, o: Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        // "The tax is 20 percent"
        if let (true, Amt::Part(_), Wh::No) = ((self.b.flag(&s.noun, "extra") || self.b.flag(&s.noun, "cut")) && s.amt == Amt::No && s.of.is_none() && s.own.is_none() && !c.not && t.plain(), &o.amt, c.wh) { if o.noun.is_empty() && o.of.is_none() && o.more == 0 {
            self.silent(pps, t)?;
            return self.on_top(&Np { amt: o.amt.clone(), post: vec![], ..s });
        } }
        // The asked side comes last
        let (s, o) = if (bare(&s) || matches!(s.amt, Amt::AskPart(_) | Amt::AskUnit(_))) && !bare(&o) && s.of.is_none() && o.amt == Amt::No && !o.many { (o, s) } else { (s, o) };
        // "The toys are half price"
        if let (Amt::Part(r), true) = (&o.amt, self.b.flag(&o.noun, "price")) {
            if s.nth.is_some() || s.amt != Amt::No || s.noun.is_empty() && s.pron.is_empty() || o.of.is_some() || o.more != 0 { return no("what has another price here was not understood") }
            return self.cheaper(Some(&s), &Np { amt: Amt::Part(&int(1) - r), known: true, ..Np::default() }, false, pps, t);
        }
        if matches!(o.amt, Amt::Part(_)) && o.of.is_none() && !o.noun.is_empty() { return if self.b.flag(&o.noun, "cut") { self.cheaper(Some(&s), &o, false, pps, t) } else { self.made_of(&s, &o, pps, t) } }
        if self.b.flag(&s.noun, "mean") || s.marks.iter().any(|m| m == "average") { return self.mean_noun(&s, &o, pps, t) }
        if !s.noun.is_empty() && s.amt == Amt::No && asks(&o) && self.w.extra.iter().any(|x| x.0 == s.noun) { let n = s.noun.clone(); return self.extra_asked(&n, &o, pps, t) }
        if o.and.len() > 1 && self.b.fact(&s.noun, "attr").is_some_and(|a| a == "temp" && o.noun.is_empty()) && self.rows(&o, pps, t)? { return Ok(()) }
        if o.and.len() > 1 && !o.noun.is_empty() && s.many && s.of.is_none() && s.own.is_none() {
            // "Two friends are 135 cm and 145 cm tall"
            if let Amt::Num(n) = &s.amt { if *n != int(o.and.len() as i64) { return no("how many they are does not fit") } }
            self.who(Some(&s))?;
            if self.rows(&o, pps, t)? { return Ok(()) }
        }
        if s.noun == "ratio" && !o.ratio.is_empty() {
            let Some(of) = &s.of else { return no("what this ratio is of was not understood") };
            self.silent(pps, t)?;
            return self.in_ratio(&if of.and.is_empty() { vec![(**of).clone()] } else { of.and.clone() }, &o.ratio);
        }
        let some = matches!(s.amt, Amt::Num(_) | Amt::Part(_)) || s.other || s.amt == Amt::Ask && (!bare(&s) || o.many) || matches!(s.amt, Amt::AskPart(_)) && o.many;
        if some && o.amt == Amt::No && !o.noun.is_empty() && o.time.is_none() && o.own.is_none() && o.of.is_none() {
            if !t.plain() || t.joint { return no("what this says about them was not understood") }
            self.silent(pps, t)?;
            let what = self.part_key(&o);
            // Of a set of children, those who are no boys are girls
            let pair = |n: &str| self.b.fact(n, "pair");
            let opposite = pair(&o.noun).filter(|_| self.marks(&o).is_empty());
            return self.part(&s, what, c.not, opposite);
        }
        if c.not { return no("what \"not\" changes here was not understood") }
        if o.time.is_some() || s.time.is_some() || self.b.flag(&s.noun, "when") { return no("what this says about the time was not understood") }
        if self.b.flag(&s.noun, "event") && matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("time")) { return self.lasts_verb(Some(s), Some(o), pps, t) }
        // The price, the length, the age of something
        let what = self.b.fact(&s.noun, "attr").or(self.b.flag(&s.noun, "price").then(|| "price".to_string()));
        if let Some(w) = what {
            let of = s.of.clone().or(s.own.clone());
            // "It is reduced by 25%. What is the sale price?"
            if let (true, true, [m], [i]) = (w == "price" && t.plain(), asks(&o) && o.more == 0 && of.is_none() && s.amt == Amt::No, s.marks.as_slice(), self.prices().as_slice()) {
                let (new, l) = (["new", "sale", "reduced", "final"].contains(&m.as_str()), &self.w.lines[*i]);
                if (new || ["old", "original", "first", "regular"].contains(&m.as_str())) && l.changed && self.w.extra.is_empty() && self.w.flows.is_empty() && (m == "final" || l.lv.len() == 2) && !(m == "sale" || m == "reduced") | l.fell {
                    self.silent(pps, t)?;
                    let v = self.level(*i, !new);
                    // What came after it has no part in the old price
                    if !new { let later = self.level(*i, false); for x in later.p.vars() { self.w.apart.push((x, vec![], String::new())) } }
                    self.w.note(format!("the question: the price {}", if new { "after that" } else { "before that" }));
                    let u = self.asked_unit();
                    self.ask(v, u, Form::Number, "");
                    return Ok(());
                }
            }
            if !s.marks.is_empty() || s.amt != Amt::No { return no(format!("which {} this is was not understood", s.noun)) }
            if w == "price" { return self.priced(of.map(|x| *x), &o, pps, t) }
            let e = match of {
                Some(x) => self.who(Some(&x))?,
                None => {
                    let all: Vec<usize> = self.w.lines.iter().filter_map(|l| match &l.key { Key::Attr { of, what } if *what == w => Some(*of), _ => None }).collect();
                    match all.as_slice() { [] => vec![self.sort(&Kind { noun: s.noun.clone(), marks: vec![] })], [e] => vec![*e], _ => return no("whose this is was not said") }
                }
            };
            self.silent(pps, t)?;
            return self.attribute(&e, &w, &o, t);
        }
        if let (true, false, Amt::Unit(_, u)) = (self.b.flag(&s.noun, "total"), asks(&o), &o.amt) { if u.dims == dim("money") {
            // "The bill is 80 euros plus 19% tax"
            if let Some(i) = pps.iter().position(|p| p.prep == "plus") { let p = pps.remove(i).np; self.on_top(&p)? }
            if self.w.bill.is_some() || !t.plain() { return no("two bills were not understood") }
            self.silent(pps, t)?;
            let q = self.qty(&o)?;
            let v = self.told_var("the bill", &q.v)?;
            self.w.note(format!("the bill is {}", self.number(&q.v)));
            self.w.bill = Some(v);
            return Ok(());
        } }
        if self.b.flag(&s.noun, "total") && s.of.is_none() { return self.total(&o, pps, t) }
        if self.b.flag(&s.noun, "change") && asks(&o) { return self.change_asked(pps, t) }
        for f in ["total", "change", "profit", "cut", "mean"] { if self.b.flag(&s.noun, f) { return no(format!("what the {} is was not understood", s.noun)) } }
        if let ("they" | "we", Amt::Num(_) | Amt::Unit(..), true) = (s.pron.as_str(), &o.amt, t.joint && t.plain() && o.more == 0 && o.of.is_none() && o.noun.is_empty()) {
            // "Together they are 24": their ages
            let w = self.who(Some(&s))?;
            return self.ages(&w, &o, pps, t);
        }
        if let (Amt::Num(x), Some(them), true) = (&s.amt, &s.of, t.joint && t.plain() && matches!(&o.amt, Amt::Num(_) | Amt::Unit(..)) && o.noun.is_empty() && o.more == 0) {
            // "The two of them are 69 altogether"
            if ["they", "them", "us", "we"].contains(&them.pron.as_str()) { let w = self.who(Some(them))?; if int(w.len() as i64) != *x { return no("who they are is open") } self.w.heard.push(x.clone()); return self.ages(&w, &o, pps, t) }
        }
        if bare(&o) && (s.pron == "it" || s.pron == "that") && (t.all || s.pron == "that") { return self.total(&o, pps, t) }
        if asks(&o) && !bare(&o) && s.pron == "that" { return self.that(&o, pps, t) }
        if ["that", "which", "this"].contains(&s.pron.as_str()) && !asks(&o) && !matches!(o.amt, Amt::AskPart(_)) {
            // "..., which is 6 kg more than the red one", "that is 30 percent of her book"
            let Some((v, kind, what)) = self.w.last.clone() else { return no("what this speaks of was not said") };
            if !t.plain() || t.joint { return no("what this says was not understood") }
            self.silent(pps, t)?;
            self.set_beside(&what);
            if self.w.kind.is_none() && !kind.noun.is_empty() { self.w.kind = Some(kind) }
            if !matches!(o.amt, Amt::Part(_) | Amt::Times(_)) && o.more == 0 { return no("what this says about the amount was not understood") }
            let q = self.qty(&o)?;
            self.w.note(format!("{} is that share, or that far from the other", self.number(&v)));
            return self.equal(&v, &q.v);
        }
        if let (true, Amt::AskPart(percent)) = (s.pron == "that", &o.amt) {
            // "What fraction is that?"
            let [p] = self.w.parts.as_slice() else { return no("which part is asked is open") };
            let p = p.clone();
            self.silent(pps, t)?;
            let v = self.ratio(&p.val, &p.all)?;
            self.w.note("the question: the part of the whole".into());
            self.ask(v, None, if *percent { Form::Percent } else { Form::Fraction }, "");
            return Ok(());
        }
        if s.pron == "it" { if let Amt::Unit(_, u) | Amt::AskUnit(u) = &o.amt {
            // "It is 18 degrees in the kitchen", "it is 850 m to the bakery"
            if u.dims == dim("temp") || u.dims == dim("len") {
                let far = u.dims == dim("len");
                if far && !pps.iter().any(|p| p.prep == "to") { return no("from where to where that is was not said") }
                let to = Self::take(pps, if far { "to" } else { "in on at inside outside" }).filter(|p| !self.b.flag(&p.noun, "when"));
                let e = match to { Some(p) => self.thing(&p)?, None => self.sort(&Kind { noun: "air".into(), marks: vec![] }) };
                pps.retain(|p| !(p.prep == "from" && !number_in(&p.np)));
                self.silent(pps, t)?;
                return self.attribute(&[e], if far { "distance" } else { "temp" }, &o, t);
            }
        } }
        if let (Amt::Num(_), "it", [_]) = (&o.amt, s.pron.as_str(), self.prices().as_slice()) { if o.noun.is_empty() && o.of.is_none() && o.more == 0 && !self.w.lines.iter().any(|l| matches!(l.key, Key::Attr { .. })) { return self.priced(Some(s), &o, pps, t) } }
        if let (Amt::Num(_), true) = (&o.amt, o.more == 0 && o.of.is_none() && (self.b.person(&o.noun) || o.noun.is_empty() && self.w.kind.as_ref().is_some_and(|k| self.b.person(&k.noun)))) {
            // "We are 12 people in the office"
            let e = self.who(Some(&s))?;
            if let [x] = e.as_slice() { if self.w.ents[*x].many {
                let q = self.qty(&o)?;
                self.silent(pps, t)?;
                return self.tell(&e, q, t, false);
            } }
        }
        let d = match &o.amt { Amt::Unit(_, u) | Amt::AskUnit(u) => Some(u.dims.clone()), _ => None };
        if bare(&o) || d == Some(dim("money")) || o.per != Per::No && d.is_some() {
            if bare(&o) && !s.and.is_empty() { return no("what is asked about them was not understood") }
            return self.priced(Some(s), &o, pps, t);
        }
        let e = self.who(Some(&s))?;
        self.silent(pps, t)?;
        if let (Amt::Num(n), [x]) = (&o.amt, e.as_slice()) {
            // 9 alone is an age
            if o.noun.is_empty() && o.more == 0 && !o.other && self.w.ents[*x].person && !self.w.ents[*x].many && o.of.is_none() && !["we", "you"].contains(&self.w.ents[*x].name.as_str()) {
                let year = self.b.unit("year")[0].clone();
                return self.attribute(&e, "age", &Np { amt: Amt::Unit(n.clone(), year), ..o.clone() }, t);
            }
        }
        if let (Some(d), [x]) = (d, e.as_slice()) { if let Some(w) = self.measured(*x, &d) { return self.attribute(&e, w, &o, t) } }
        no("what this says about them was not understood")
    }
    /// "How many eggs is that", "how many days was that"
    fn that(&mut self, o: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.silent(pps, t)?;
        if let (Some(d), None, 0, true) = (t.dur.clone(), &t.per, o.more, t.clock.is_empty()) {
            // "I counted 15 beats in 15 seconds. How many is that in a minute"
            let q = self.qty(o)?;
            let v: Vec<Val> = self.w.flows.iter().filter(|f| f.habit).flat_map(|f| f.slots.iter().filter(|s| self.covers(&q.kind, &s.2) && s.1.dims == join(&q.v.dims, &d.dims, -1)).map(|s| s.1.clone())).collect();
            let [r] = v.as_slice() else { return open("how much that is in a certain time was not said") };
            self.w.note(format!("the question: how much in {}", self.number(&d)));
            let r = r.mul(&d);
            return self.equal(&q.v, &r);
        }
        if !t.plain() || o.more != 0 { return no("what is asked here was not understood") }
        let q = self.qty(o)?;
        // "Pia ate 6, how many is that"
        let v = if o.noun.is_empty() && o.of.is_none() {
            let v: Vec<Val> = self.w.told.iter().filter(|v| v.dims == q.v.dims).cloned().collect();
            if v.is_empty() && !q.v.dims.is_empty() {
                // "The bridge is 1.2 km long. How many metres is that?"
                let l: Vec<Val> = self.w.lines.iter().filter(|l| matches!(l.key, Key::Attr { .. }) && l.lv.len() == 1 && l.lv[0].dims == q.v.dims).map(|l| l.lv[0].clone()).collect();
                if self.w.lines.len() > 1 { None } else { l.first().cloned() }
            } else { match v.as_slice() { [v] => Some(v.clone()), _ => None } }
        } else { self.made(&[], &q, "that")? };
        self.w.note("the question: how much that is".into());
        match v { Some(v) => self.equal(&q.v, &v), None => open("what this amount is was not said") }
    }
    /// The measure a number belongs to if it stands alone
    /// The ages of several people make a sum
    fn ages(&mut self, w: &[usize], o: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        // "Together they are 24": of years, though no thing was counted yet
        let q = match &o.amt { Amt::Num(x) => Q { v: Val::num(x.clone()), kind: Kind { noun: String::new(), marks: vec![] } }, _ => self.qty(&Np { noun: String::new(), ..o.clone() })? };
        if let Amt::Num(x) = &o.amt { self.w.heard.push(x.clone()) }
        let v = if q.v.dims.is_empty() { Val { dims: dim("year"), ..q.v } } else { q.v };
        if v.dims != dim("year") || w.len() < 2 { return no("what this says about them was not understood") }
        // Only of people whose ages were spoken of
        if !w.iter().any(|e| self.w.line(&Key::Attr { of: *e, what: "age".into() }).is_some()) || self.w.shift.is_some() { return no("what this says about them was not understood") }
        self.silent(pps, t)?;
        let mut all = vec![];
        for e in w { let i = self.attr(*e, "age")?; all.push(self.level(i, false)) }
        let s = self.sum(&all)?;
        self.w.note(format!("the ages of {} together: {}", self.calls(w), self.number(&v)));
        self.equal(&s, &v)
    }
    fn measured(&self, e: usize, d: &Dims) -> Option<&'static str> {
        let one = |x: &str| *d == dim(x);
        if one("year") { Some("age") } else if one("len") { self.w.ents[e].person.then_some("height") } else if one("mass") { Some("weight") } else if one("temp") { Some("temp") } else { None }
    }
    pub fn attribute(&mut self, e: &[usize], what: &str, o: &Np, t: &mut When) -> R<()> {
        self.beside = Beside::Attr(what.into());
        // "24 crates and 3 bags. How much do they weigh together?": not one of each
        if e.len() > 1 && asks(o) && e.iter().any(|x| { let e = &self.w.ents[*x]; !e.person && e.name.is_empty() && self.count(&Kind { noun: e.noun.clone(), marks: e.marks.clone() }).is_some_and(|n| n.p.constant().or(self.known(&n)) != Some(int(1))) }) { return no("whether all of them or one of each is meant is open") }
        // "How tall is it after 5 years?"
        let grown = if let ([x], true, false) = (e, asks(o) && o.per == Per::No, self.w.rises.is_empty()) {
            let i = self.attr(*x, what)?;
            let time = t.dur.clone().or_else(|| self.w.shift.clone().filter(|_| what != "age"));
            match (self.w.rises.iter().position(|r| r.0 == i), time) {
                (None, _) => None,
                (Some(_), None) => return open("after how much time was not said"),
                (Some(k), Some(d)) => {
                    let (_, by, every, _) = self.w.rises[k].clone();
                    if t.gone || t.first || t.left || t.each || t.per.is_some() || d.dims != every.dims || self.w.lines[i].lv.len() != 1 || self.w.flows.len() > 0 { return no("how this changes with time was not understood") }
                    let (Some(d), Some(p)) = (d.p.constant(), every.p.constant()) else { return no("how this changes with time was not understood") };
                    if d < int(0) { return no("how this changes with time was not understood") }
                    self.w.rises[k].3 = true;
                    let up = by.times(&(&d / &p));
                    let v = self.plus(&self.level(i, true), &up, 1)?;
                    let x = self.unknown(&format!("the {what} then"), &v.dims);
                    self.assume(&x, &v, "It goes on evenly.")?;
                    self.w.shift = None;
                    t.dur = None;
                    Some(x)
                }
            }
        } else { None };
        if let Some(x) = grown {
            let unit = if let Amt::AskUnit(u) = &o.amt { if u.dims != x.dims { return no("the question asks for another measure") } Some(u.clone()) } else { None };
            self.w.note(format!("the question: the {} of {} after that time", word_for(what), self.calls(e)));
            self.ask(x, unit, Form::Number, "");
            return Ok(());
        }
        if !t.plain() || o.per != Per::No { return no("how this changes with time was not understood") }
        let d = self.dims_of(what)?;
        let shift = if what == "age" { self.w.shift.clone() } else if self.w.shift.is_some() { return no("another time was not understood here") } else { None };
        if e.is_empty() || e.len() > 1 && !t.joint { return no("whether that is each or all together is open") }
        let lines: Vec<usize> = e.iter().map(|x| self.attr(*x, what)).collect::<R<_>>()?;
        let mut v = vec![];
        for i in &lines { let x = if asks(o) && what != "age" { self.level_at(*i, t)? } else { self.level(*i, t.first) }; v.push(match &shift { Some(y) => self.plus(&x, y, 1)?, None => x }) }
        let s = self.sum(&v)?;
        let names = format!("{} of {}", word_for(what), self.calls(e));
        if asks(o) {
            let unit = if let Amt::AskUnit(u) = &o.amt { if u.dims != d { return no("the question asks for another measure") } Some(u.clone()) } else { None };
            // "How old was she?" without a time
            if what == "age" && shift.is_none() && self.c.tense == Tense::Past { return no("at which time is asked was not said") }
            self.w.note(format!("the question: the {names}{}{}", if t.first { " at first" } else { "" }, if shift.is_some() { " at that time" } else { "" }));
            self.ask(s, unit, if what == "age" { Form::Age } else { Form::Number }, "");
            return Ok(());
        }
        if what == "age" && shift.is_none() && self.c.tense != Tense::Now { return no("at which time was not said") }
        let q = self.qty(o)?;
        if q.v.dims != d { return no("this measures something else") }
        // "135 cm and 145 cm tall" are two people
        if let ([i], Some(x)) = (lines.as_slice(), q.v.p.constant()) { if shift.is_none() && self.w.lines[*i].told.last() == Some(&true) && self.w.lines[*i].past == (self.c.tense == Tense::Past) { let l = self.level(*i, false); if self.known(&l).is_some_and(|y| y != x) { return no("two numbers for the same thing were not understood") } } }
        self.w.last = Some((s.clone(), Kind::default(), what.into()));
        self.w.note(format!("the {names}{} is {}", if shift.is_some() { " at that time" } else { "" }, self.number(&q.v)));
        let past = self.c.tense == Tense::Past;
        if let [i] = lines.as_slice() {
            let l = &mut self.w.lines[*i];
            if what != "age" { if l.later > 0 || t.gone && !past || t.ahead { return no("when this was so was not understood") } l.stands = t.now || t.left }
            let n = l.lv.len() - 1;
            l.at.extend(t.tags.iter().map(|x| (n, x.clone())));
            if what != "age" && *l.told.last().unwrap() && l.past && !past { l.lv.push(q.v); l.told.push(true); l.at.retain(|x| x.0 < n || x.0 == n && !t.tags.contains(&x.1)); l.at.extend(t.tags.iter().map(|x| (n + 1, x.clone()))); l.changed = true; l.past = false; return Ok(()) }
            *l.told.last_mut().unwrap() = true;
            l.past = past;
        }
        self.equal(&s, &q.v)
    }
    pub fn sized(&mut self, a: &Adj, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let Some(s) = c.subj.clone() else { return no("who or what this is about was not said") };
        let sense = self.b.sense(&a.word, "adj").cloned();
        let of = sense.as_ref().and_then(|s| s.get("of").map(String::from));
        let less = sense.as_ref().is_some_and(|s| s.has("less"));
        if t.dur.is_some() && (self.w.rises.is_empty() || !matches!(a.by, Amt::Ask | Amt::AskUnit(_)) || a.deg != Deg::Plain) || !t.clock.is_empty() { return no("a time has no place here") }
        if let (true, true, Some("length"), Amt::Ask | Amt::AskUnit(_), Deg::Plain) = (s.other && s.det == "the", s.noun.is_empty() && s.amt == Amt::No && s.of.is_none(), of.as_deref(), &a.by, a.deg) {
            // "Lea cuts off 1.8 metres. How long is the rest?"
            let all = self.lengths();
            let [i] = all.as_slice() else { return no("the rest of what is open") };
            let l = &self.w.lines[*i];
            let Key::Attr { of: e, .. } = l.key else { return no("the rest of what is open") };
            if l.lv.len() < 2 || !t.plain() || c.not || self.w.shift.is_some() { return no("the rest of what is open") }
            self.silent(pps, t)?;
            return self.attribute(&[e], "length", &Np { amt: a.by.clone(), ..Np::default() }, t);
        }
        // "How long are the planks together", when each is 2 m long
        if t.joint && a.deg == Deg::Plain && matches!(a.by, Amt::Ask | Amt::AskUnit(_)) && s.amt == Amt::No && s.and.is_empty() && (s.many || s.pron == "they") && self.ents(&Np { rel: vec![], ..s.clone() }).is_ok_and(|e| e.len() == 1) { return no(format!("how {} all of them are together was not understood", a.word)) }
        if let ("late" | "early", Amt::Unit(x, u), Deg::Plain) = (a.word.as_str(), &a.by, a.deg) { if u.dims == dim("time") {
            // "should arrive at 14:12, but it is 35 minutes late"
            let [sp] = self.w.spans.as_slice() else { return no("what is late was not understood") };
            if c.wh != Wh::No || c.not || !t.plain() || !c.modal.is_empty() || !sp.plan || s.pron != "it" && s.noun != sp.noun || sp.start.is_some() == sp.end.is_some() { return no("what is late was not understood") }
            self.silent(pps, t)?;
            let d = self.told_var("how late it is", &Val::of(x * &u.size, dim("time")))?;
            let old = self.w.spans[0].start.clone().or(self.w.spans[0].end.clone()).unwrap();
            let v = self.plus(&Val { dims: dim("time"), p: old.p }, &d, if a.word == "late" { 1 } else { -1 })?;
            let v = Some(Val { dims: dim("clock"), p: v.p });
            self.w.note(format!("{} {} than it should be", self.number(&d), if a.word == "late" { "later" } else { "earlier" }));
            let s = &mut self.w.spans[0];
            if s.start.is_some() { s.start = v } else { s.end = v }
            s.plan = false;
            return Ok(());
        } }
        // "How long was it?", after "the concert lasted from 8 until 10"
        if s.pron == "it" && what_of(&of) == "length" && a.deg == Deg::Plain && matches!(a.by, Amt::Ask | Amt::AskUnit(_)) && self.w.spans.len() == 1 && self.w.lines.is_empty() {
            return self.lasts_verb(Some(s), Some(Np { amt: a.by.clone(), known: true, ..Np::default() }), pps, t);
        }
        // "How old was she in 2021?"
        if let (Some("age"), Some(i), Amt::Ask, Wh::Amount) = (of.as_deref(), pps.iter().position(|p| p.prep == "in" && year(&p.np).is_some()), &a.by, c.wh) {
            let y = year(&pps.remove(i).np).unwrap();
            let [e] = self.who(Some(&s))?[..] else { return no("whose age is asked was not understood") };
            self.silent(pps, t)?;
            let Some((_, b)) = self.w.born.iter().find(|b| b.0 == e).cloned() else { return open("when that was was not said") };
            if a.deg != Deg::Plain || !t.plain() || self.w.shift.is_some() || y < b { return no("which moment is asked was not understood") }
            self.w.heard.push(y.clone());
            let b = self.told_var("the year of birth", &Val::of(b, dim("year")))?;
            let v = self.plus(&Val::of(y, dim("year")), &b, -1)?;
            self.w.note(format!("the question: the age of {} in that year, once the birthday has been", self.call(e)));
            self.ask(v, None, Form::Age, "");
            return Ok(());
        }
        if a.word == "born" && a.deg == Deg::Plain && a.by == Amt::No && c.wh == Wh::No && !c.not { if let Some(i) = pps.iter().position(|p| p.prep == "in" && year(&p.np).is_some()) {
            let y = year(&pps.remove(i).np).unwrap();
            let [e] = self.who(Some(&s))?[..] else { return no("who was born was not understood") };
            if !self.w.ents[e].person || !t.plain() || self.w.shift.is_some() || self.w.born.iter().any(|b| b.0 == e) { return no("when that was was not understood") }
            self.silent(pps, t)?;
            self.w.heard.push(y.clone());
            self.w.note(format!("{} was born in {y}", self.call(e)));
            self.w.born.push((e, y));
            return Ok(());
        } }
        if a.word == "full" && a.deg == Deg::Plain && !number_in(&s) && !t.joint { return self.how_full(&s, a, pps, t) }
        if a.deg == Deg::Plain && a.by == Amt::No && a.times.is_none() {
            // Broken, free, red: a part of the set
            let opposite = sense.and_then(|s| s.get("not").map(String::from));
            // An empty seat is a free one
            let seat = self.b.flag(if s.noun.is_empty() { self.w.kind.as_ref().map_or("", |k| &k.noun) } else { &s.noun }, "sits one");
            let (word, opposite) = match (seat, a.word.as_str()) { (true, "empty" | "free") => ("free".to_string(), Some("taken".to_string())), (true, "full" | "taken" | "occupied") => ("taken".to_string(), Some("free".to_string())), _ => (a.word.clone(), opposite) };
            if t.joint || !(matches!(s.amt, Amt::Num(_) | Amt::Part(_) | Amt::Ask | Amt::AskPart(_)) || s.other) { return no(format!("what \"{}\" means here was not understood", a.word)) }
            self.silent(pps, t)?;
            return self.part(&s, word, c.not, opposite);
        }
        let Some(mut what) = of else { return no(format!("what \"{}\" means here was not understood", a.word)) };
        if what == "length" && c.verb != "be" { what = "duration".into() }
        if c.not || a.deg == Deg::Most { return no("what is said about the size was not understood") }
        // "In the sale it is 25% cheaper"
        if let (Amt::Part(r), "price", Deg::More, None, true) = (&a.by, what.as_str(), a.deg, &a.than, s.amt == Amt::No && !pps.iter().any(|p| p.prep == "than")) { return self.cheaper(Some(&s), &Np { amt: Amt::Part(r.clone()), known: true, ..Np::default() }, !less, pps, t) }
        if matches!(a.by, Amt::Part(_)) || s.pron == "it" && what == "distance" || s.pron == "there" { return no("how large that is was not understood") }
        if self.b.flag(&s.noun, "event") && what == "length" {
            let by = Np { amt: a.by.clone(), known: true, ..Np::default() };
            return if a.deg == Deg::Plain { self.lasts_verb(Some(s), Some(by), pps, t) } else { no("which lasts longer was not understood") };
        }
        let by = pps.iter().position(|p| p.prep == "by" && (asks(&p.np) || matches!(p.np.amt, Amt::AskUnit(_) | Amt::Unit(..))) && a.deg == Deg::More && a.by == Amt::No && a.times.is_none());
        let a = &match by { Some(i) => Adj { by: pps.remove(i).np.amt, ..a.clone() }, None => a.clone() };
        let other = a.than.as_deref().cloned().or_else(|| Self::take(pps, "than"));
        if t.now && self.w.shift.is_some() { return no("two times in one sentence were not understood") }
        if what == "price" { self.silent(pps, t)?; return self.price_compared(&s, a, other, less) }
        let e = self.who(Some(&s))?;
        self.silent(pps, t)?;
        if what == "length" && e.len() == 1 && self.w.ents[e[0]].person { what = "height".into() }
        self.beside = Beside::Attr(what.clone());
        let d = self.dims_of(&what)?;
        if let Amt::Unit(_, u) | Amt::AskUnit(u) = &a.by { if u.dims != d { return no("this measures something else") } }
        let ask = matches!(a.by, Amt::Ask | Amt::AskUnit(_)) || a.ask_times;
        if a.deg == Deg::Plain { return self.attribute(&e, &what, &Np { amt: a.by.clone(), known: true, ..Np::default() }, t) }
        let [x] = e.as_slice() else { return no("one is compared with one") };
        let i = self.attr(*x, &what)?;
        let mut mine = self.level(i, false);
        let mut theirs = self.other_size(other.as_ref(), &what, &d)?;
        if let Some(y) = self.w.shift.clone() {
            if what != "age" { return no("another time was not understood here") }
            mine = self.plus(&mine, &y, 1)?;
            if !other.as_ref().is_some_and(|o| o.now || o.back.is_some()) { theirs.0 = self.plus(&theirs.0, &y, 1)?; }
        } else if what == "age" && c.tense != Tense::Now { return no("at which time was not said") }
        let theirs = theirs.0.times(&theirs.1);
        let sign = if less { -1 } else { 1 };
        let name = format!("{} of {}", word_for(&what), self.call(*x));
        if ask {
            let v = if a.ask_times { self.ratio(&mine, &theirs)? } else { self.plus(&mine, &theirs, -1)?.times(&int(sign)) };
            let unit = if let Amt::AskUnit(u) = &a.by { Some(u.clone()) } else { None };
            self.w.note(format!("the question: the {name} compared with the other"));
            self.ask(v, unit, if what == "age" && !a.ask_times { Form::Age } else { Form::Number }, "");
            return Ok(());
        }
        let v = if a.deg == Deg::As { theirs.times(&a.times.clone().unwrap_or(int(1))) } else {
            let Amt::Unit(n, u) = &a.by else { return no("how much more was not said") };
            self.plus(&theirs, &Val::of(n * &u.size, d), sign)?
        };
        self.w.note(format!("the {name} is told by that of the other"));
        self.w.lines[i].told[0] = true;
        self.equal(&mine, &v)
    }
    /// "The bottle is half full", "the bucket is full": what is in it from what it holds
    fn how_full(&mut self, s: &Np, a: &Adj, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let share = match &a.by { Amt::No => int(1), Amt::Part(r) => r.clone(), _ => return no("how full it is was not understood") };
        if self.c.wh != Wh::No || self.c.not || share > int(1) { return no("how full it is was not understood") }
        self.silent(pps, t)?;
        let e = self.thing(s)?;
        let k = Kind { noun: self.w.ents[e].noun.clone(), marks: self.w.ents[e].marks.clone() };
        let known: Vec<Rate> = self.w.rates.iter().filter(|r| r.per.noun == k.noun).cloned().collect();
        let (of, cap) = match known.as_slice() {
            [r] => (r.of.clone(), r.val.clone()),
            [] => { let v = self.unknown(&format!("what the {} holds", show(&k, false)), &dim("vol")); let of = Kind::default(); self.w.rates.push(Rate { of: of.clone(), per: k, val: v.clone(), who: None, sold: false, room: false, cap: false }); (of, v) }
            _ => return no("full of what?"),
        };
        self.w.note(format!("what is in {} is {} of what it holds", self.call(e), if share.is_one() { "all".into() } else { share.to_string() }));
        let v = cap.times(&share);
        match self.stock(Some(e), &of, &v.dims)? {
            Some(i) => { let l = &mut self.w.lines[i]; l.lv.push(v); l.told.push(true); Ok(()) }
            None => { let i = self.start(Some(e), &of, &v.dims); let l = self.level(i, false); self.w.lines[i].told[0] = true; self.equal(&l, &v) }
        }
    }
    /// The size that "than twice her age" or "as Tom" speaks of, and how many times it is taken
    fn other_size(&mut self, n: Option<&Np>, what: &str, d: &Dims) -> R<(Val, Rat)> {
        if let Some(o) = n {
            if let (Amt::Part(r), Some(x)) = (&o.amt, &o.of) { let v = self.other_size(Some(x), what, d)?; return Ok((v.0, &v.1 * r)) }
            if self.b.fact(&o.noun, "attr").as_deref() == Some(what) {
                let Some(own) = o.own.clone().or(o.of.clone()) else { return no("whose is it?") };
                // "her age" can be her own: "her brother is 3 years younger than twice her age"
                let s = std::mem::take(&mut self.subject);
                let e = self.ent(&own)?;
                self.subject = s;
                if self.subject == [e] { return no("nobody is compared with himself") }
                let i = self.attr(e, what)?;
                return Ok((self.level(i, false), int(1)));
            }
        }
        Ok((self.parallel(n, &Kind::default(), d)?, int(1)))
    }
    fn which(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let sense = c.adj.as_ref().filter(|a| matches!(a.deg, Deg::More | Deg::Most) && a.by == Amt::No && a.than.is_none()).and_then(|a| self.b.sense(&a.word, "adj").cloned().map(|s| (a.deg, s)));
        let Some((deg, s)) = sense else { return no("which one is asked was not understood") };
        let Some(what) = s.get("of").map(String::from) else { return no("which one is asked was not understood") };
        if pps.iter().any(|p| p.prep != "of") || !t.plain() || !c.objs.is_empty() || self.w.shift.is_some() { return no("which one is asked was not understood") }
        let mut all = vec![];
        for (i, l) in self.w.lines.iter().enumerate() { match &l.key {
            Key::Attr { of, what: x } if *x == what => all.push((self.call(*of), self.level(i, false))),
            Key::Price { kind, .. } if what == "price" => all.push((format!("the {}", show(kind, false)), self.level(i, false))),
            _ => {}
        } }
        if all.len() < 2 { return open("there are not two to compare") }
        if deg == Deg::More && all.len() != 2 { return no("one of two is asked, and there are more") }
        self.w.note(format!("the question: which has the {} {}", if s.has("less") { "smallest" } else { "largest" }, word_for(&what)));
        self.ask(Val::num(int(0)), None, Form::Which(all, s.has("less")), "");
        Ok(())
    }
}
/// What a measure is called on the page
pub fn word_for(what: &str) -> &str {
    if what == "temp" { "temperature" } else { what }
}
