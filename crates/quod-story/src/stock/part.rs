//! Sets and their parts: "13 of the pupils are boys".
use crate::clause::*;
use crate::grammar::*;
use crate::refer::*;
use crate::words::{join, Dims};
use crate::world::*;

impl Reader<'_> {
    pub fn part_verb(&mut self, who: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let Some(s) = who else { return no("who does this was not said") };
        // "The others cycle"
        let s = if s.noun == "other" && s.det == "the" && s.many && !s.known && s.amt == Amt::No && s.of.is_none() && s.marks.is_empty() { Np { other: true, noun: String::new(), ..s } } else { s };
        if !(matches!(s.amt, Amt::Num(_) | Amt::Part(_) | Amt::Ask | Amt::AskPart(_)) || s.other) || !t.plain() || t.joint || !matches!(c.modal.as_str(), "" | "can") { return no(format!("what \"{}\" changes was not understood", c.verb)) }
        // "230 of them come by bus, 95 walk"
        let row = self.w.parts.last().is_some_and(|p| self.w.kind.as_ref() == Some(&p.set)) && self.w.flows.iter().all(|f| f.habit);
        // "9 walk to school and 7 take the bus. The others cycle": the others are pupils, and no buses
        if s.other && self.w.parts.last().is_some_and(|p| self.b.person(&p.set.noun) && self.w.kind.as_ref().is_some_and(|k| !self.b.person(&k.noun))) { return no("who the others are was not understood") }
        if !row && c.short && c.objs.is_empty() && matches!(s.amt, Amt::Num(_)) && s.noun.is_empty() && s.of.is_none() { return no("who does this was not said") }
        // "5 boats came", "21 drove away": something changes, and that is no part of those that are there
        let moves = ["arrive", "leave", "lose", "use", "take", "move", "make"].iter().any(|e| self.b.frames_of(&c.senses, e));
        if moves && c.wh == Wh::No && s.of.is_none() && !s.other && (c.tense == Tense::Past || c.perfect) || c.advs.iter().any(|a| self.says(a, "way")) { return no(format!("what \"{}\" changes was not understood", c.verb)) }
        let mut what = vec![c.verb.clone()];
        for o in &c.objs { if o.amt != Amt::No || o.of.is_some() { return no("what they do was not understood") } what.push(self.part_key(o)) }
        what.extend(pps.iter().filter(|p| p.np.amt == Amt::No).map(|p| format!("{} {}", p.prep, p.np.noun)));
        // "20 percent work at night. How many work by day?"
        what.extend(t.tags.iter().cloned());
        self.silent(pps, t)?;
        self.part(&s, what.join(" "), c.not, None)
    }
    pub(super) fn part_key(&self, o: &Np) -> String {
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
        // A share is an amount of its own, so that it cannot be told and then be forgotten
        let name = format!("{} that are \"{what}\"", show(&set.kind, true));
        let val = if val.p.constant().is_none() && matches!(s.amt, Amt::Part(_)) { let q = self.w.var(&name, &val.dims, val.dims.is_empty()); self.equal(&q, &val)?; q } else { self.told_var(&name, &val)? };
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
        // "three quarters of a class of 36 pupils"
        if let (true, Some(o)) = (n.amt == Amt::No && self.b.flag(&n.noun, "group") && n.own.is_none() && n.post.is_empty(), &n.of) { if matches!(o.amt, Amt::Num(_)) && self.b.person(&o.noun) && o.of.is_none() { return self.set_of(&Np { det: "the".into(), ..(**o).clone() }) } }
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
}
