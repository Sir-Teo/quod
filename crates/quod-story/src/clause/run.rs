//! A clause goes into the world: what is special about it first, then its verb.
use super::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::dim;

impl Reader<'_> {
    /// Reads the clause into the world
    pub fn run(&mut self) -> R<()> {
        let c = self.c;
        self.w.past = c.tense == Tense::Past;
        for u in units_in(c) { if !self.w.units.contains(&u) { self.w.units.push(u) } }
        // "a blue pen costs 3 euros" speaks of no "pen costs"
        if c.objs.iter().chain(&c.subj).flat_map(|n| n.and.iter().chain([n])).any(|n| n.det == "a" && n.many && n.amt == Amt::No && self.b.flag(&n.noun, "total")) { return no("what this amount is for was not understood") }
        // "4 birds in the park and 7 birds at the lake": the lake is no place of the first four
        let at = |p: &Pp| ["in", "on", "at", "to", "from", "into"].contains(&p.prep.as_str()) && p.np.amt == Amt::No && !self.b.flag(&p.np.noun, "when");
        if c.pps.iter().any(at) && c.objs.iter().any(|n| n.and.len() > 1 && n.and[..n.and.len() - 1].iter().any(|x| x.post.iter().any(at)) && !n.and.last().unwrap().post.iter().any(at)) { return no("which of them are where was not understood") }
        for n in c.objs.iter().chain(&c.subj) { for p in n.post.iter().filter(|p| p.np.amt == Amt::No && !p.np.noun.is_empty()) { self.w.named.push((p.prep.clone(), p.np.noun.clone(), c.verb.clone())) } }
        // "a discount of 25 percent on shoes", "from Monday": not for everything, and not always
        for n in c.objs.iter().chain(&c.subj).flat_map(|n| [Some(n), n.of.as_deref()]).flatten() { for p in &n.post {
            if self.b.flag(&p.np.noun, "when") && ["from", "since", "until", "till"].contains(&p.prep.as_str()) { return no(format!("what \"{} {}\" says about the time was not understood", p.prep, p.np.noun)) }
            if self.b.flag(&n.noun, "cut") && ["on", "for"].contains(&p.prep.as_str()) && !p.np.noun.is_empty() { self.w.named.push(("off".into(), p.np.noun.clone(), String::new())) }
        } }
        if c.objs.iter().chain(&c.subj).any(|n| self.b.flag(&n.noun, "cut")) { for p in c.pps.iter().filter(|p| ["on", "for"].contains(&p.prep.as_str()) && !p.np.noun.is_empty()) { self.w.named.push(("off".into(), p.np.noun.clone(), String::new())) } }
        // "I got a 5% raise": what it raises is not a part of what was there
        if c.objs.iter().any(|o| matches!(o.amt, Amt::Part(_)) && ["raise", "rise", "increase", "cut", "reduction"].contains(&o.noun.as_str()) && o.of.is_none()) { return no("what this raises or lowers was not understood") }
        let mut pps = c.pps.clone();
        if !self.w.asking { let v = where_told(c); self.w.places.extend(v) }
        let old = self.w.shift.take();
        let mut t = self.when(&mut pps)?;
        // "In 3 years he will be 12 and she will be 9": it holds for the sentence, and for "then"
        if self.w.shift.is_some() { self.w.shift_in = self.w.now } else if (self.w.shift_in == self.w.now || t.then) && !t.now { self.w.shift = old }
        if c.same {
            // "..., half as many as Milan": it says more about the amount before
            let ([o], Some((v, k, what))) = (c.objs.as_slice(), self.w.last.clone()) else { return no("what this says about the amount was not understood") };
            if !pps.is_empty() || !t.plain() || t.joint || t.left { return no("what this says about the amount was not understood") }
            self.set_beside(&what);
            if !k.noun.is_empty() { self.w.kind = Some(k) }
            self.subject = self.w.last_who.clone();
            let q = self.qty(o)?;
            self.w.note(format!("{} is that share, or that far from the other", self.number(&v)));
            return self.equal(&v, &q.v);
        }
        if c.link == "when" || c.link == "before" || c.link == "after" && c.subj.is_some() {
            // "when the son is 20": a time that is not known yet
            let born = c.adj.as_ref().is_some_and(|a| a.word == "born" && a.deg == Deg::Plain && a.by == Amt::No) || c.objs.is_empty() && c.verb == "bear" && c.passive;
            if born {
                // "when I was born": as many years ago as I am old
                if c.not || !pps.is_empty() || !t.plain() || self.w.shift.is_some() || c.link != "when" { return no("when that was was not understood") }
                let [e] = self.who(c.subj.as_ref())?[..] else { return no("who was born was not understood") };
                let i = self.attr(e, "age")?;
                let l = self.level(i, false);
                self.w.note(format!("as many years ago as the age of {}", self.call(e)));
                self.w.shift = Some(l.times(&int(-1)));
                self.w.shift_in = self.w.now;
                return Ok(());
            }
            if c.link == "when" && c.verb == "be" && self.w.shift.is_none() { let y = self.unknown("years from now", &dim("year")); if let Some(v) = self.w.vars.last_mut() { v.signed = true } self.w.shift = Some(y); self.w.shift_in = self.w.now }
            else if !self.w.asking && c.link != "before" && !numbered(c) {
                // "when it left the station": a moment without a number
                if let Some(s) = &c.subj { if !s.name.is_empty() { self.who(Some(s))?; } }
                self.w.note("a moment, and no number in it".into());
                return Ok(());
            }
            else if c.link == "after" && c.verb != "be" && c.verb != "have" && c.wh == Wh::No && self.w.shift.is_none() && t.plain() && ["gain", "lose", "use", "take", "move", "leave", "arrive", "spend", "earn", "buy", "sell", "make", "change"].iter().any(|e| self.b.frames_of(&c.senses, e)) {
                // "After he sold some, he had 41"
                self.clause(&mut pps, &mut t)?;
                self.w.since = true;
                return Ok(());
            }
            else { return no(format!("what the part with \"{}\" says about the time was not understood", c.link)) }
        }
        // What is said with "if" holds for a question; without one it is a rule, and no rule is read here
        if c.link == "if" && c.wh == Wh::No && !self.w.asking { return no("the part with \"if\" was not understood") }
        if c.not && self.not_done(&mut pps, &mut t)? { return Ok(()) }
        if c.not && c.verb != "be" && !(c.verb == "have" && c.wh == Wh::Amount && !self.w.parts.is_empty() && c.subj.as_ref().is_some_and(|s| s.amt == Amt::Ask)) && !self.b.frames_of(&c.senses, "part") { return no("what \"not\" changes here was not understood") }
        // "How many full bags": whole ones only
        if c.wh != Wh::No && c.objs.iter().chain(&c.subj).any(|n| asks(n) && n.marks.iter().any(|m| ["full", "whole", "complete"].contains(&m.as_str()))) { self.w.down = true }
        if c.wh != Wh::No {
            self.w.up |= c.modal == "must" || ["need", "buy", "order"].contains(&c.verb.as_str()) && c.modal != "can";
            self.w.asked_now |= t.now || t.left;
            self.w.down |= c.modal == "can" || c.modal == "could" || t.full;
        }
        self.w.down |= t.full;
        // "A shirt costs 30 euros. What did it cost before?"
        if c.wh != Wh::No && t.earlier && !self.w.lines.iter().any(|l| l.changed || l.lv.len() > 1) && self.w.flows.len() < 2 { return open("what was before that was not said") }
        if t.mean && self.mean_asked(&mut pps, &mut t)? { self.w.quest = (self.subject.clone(), c.verb.clone(), false); return Ok(()) }
        if std::mem::take(&mut self.w.since) && ["have", "be"].contains(&c.verb.as_str()) { t.now = true }
        // "How many nuts do they have in all"
        if t.all && c.verb == "have" && c.wh == Wh::Amount && c.subj.as_ref().is_some_and(|s| ["they", "we"].contains(&s.pron.as_str()) || s.and.len() > 1) { t.joint = true }
        let first = t.first;
        let days: Vec<String> = t.tags.iter().filter(|x| self.b.flag(x, "when") || self.says(x, "when")).cloned().collect();
        if let [(_, m, true)] = t.clock.as_slice() { self.w.clock = Some(*m) }
        self.clause(&mut pps, &mut t)?;
        if !self.subject.is_empty() { self.w.last_who = self.subject.clone() }
        if c.wh != Wh::No {
            // "How far did he run on Tuesday", when other days were told: the day has to matter
            let other = |v: &[String]| v.iter().any(|x| (self.b.flag(x, "when") || self.says(x, "when")) && !days.contains(x));
            if !days.is_empty() && !self.heeded.get() && (self.w.flows.iter().any(|f| other(&f.tags)) || self.w.lines.iter().any(|l| other(&l.tags))) { return no("which day or time the question means was not understood") }
            self.w.quest = (self.subject.clone(), c.verb.clone(), first)
        }
        Ok(())
    }
    /// "..., in cm?": the answer is shown in this unit, and has to measure the same
    pub fn in_unit(&mut self, old: usize) -> R<()> {
        if self.c.unit.is_empty() { return Ok(()) }
        if self.c.unit[0].name == "percent" {
            let [a] = &mut self.w.asks[old..] else { return no("a share of what?") };
            if !matches!(a.form, crate::world::Form::Percent | crate::world::Form::Fraction) { return no("a share of what?") }
            a.form = crate::world::Form::Percent;
            return Ok(())
        }
        for a in self.w.asks.iter_mut().skip(old) {
            let Some(u) = self.c.unit.iter().find(|u| u.dims == a.val.dims) else { return no("the question asks for another measure") };
            if a.unit.as_ref().is_some_and(|x| x.name != u.name) || a.form == crate::world::Form::Clock { return no("in which unit the answer is wanted was not understood") }
            a.unit = Some(u.clone());
        }
        // An answer in euros, where dollars were told
        for u in &self.c.unit { if u.dims == dim("money") && self.w.asks.last().is_some_and(|a| a.val.dims == u.dims) { self.money(&u.name)? } }
        Ok(())
    }
    fn clause(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        // A rule that leaves the clause to others leaves nothing of what it took
        let (old, when) = (pps.clone(), t.clone());
        for (_, rule) in super::rules::RULES {
            if rule(self, pps, t)? { return Ok(()) }
            if *pps != old { pps.clone_from(&old) }
            t.clone_from(&when);
        }
        match c.verb.as_str() {
            "be" => self.be(pps, t),
            "keep" if c.wh == Wh::Amount && c.advs.is_empty() => { let (s, g) = (c.subj.clone(), c.objs.clone()); t.left = true; self.have(s, g, pps, t) }
            "have" => { let (s, g) = (c.subj.clone(), c.objs.clone()); self.have(s, g, pps, t) }
            _ => {
                let k = self.pick(c.senses.len());
                self.w.path.push((self.w.now, k));
                let Some(f) = c.senses.get(k).and_then(|s| self.b.frames.get(s)) else { return no(format!("what \"{}\" does was not understood", c.verb)) };
                self.verb(f, pps, t)
            }
        }
    }
    pub fn set_beside(&mut self, what: &str) {
        self.beside = match what.split_once('~') { Some((v, e)) => Beside::Flow(v.into(), e.into()), None if what.is_empty() => Beside::Stock, None => Beside::Attr(what.into()) };
    }
    pub fn who(&mut self, n: Option<&Np>) -> R<Vec<usize>> {
        let Some(n) = n else { return Ok(vec![]) };
        let v = self.ents(&Np { rel: vec![], ..n.clone() })?;
        if n.pron.is_empty() { for e in &v { self.topic(*e) } }
        if v.len() > 1 { self.w.prons.retain(|p| p.0 != "they") }
        self.subject = v.clone();
        self.rels(n)?;
        for x in &n.and { self.rels(x)? }
        Ok(v)
    }
    /// "Mr Berg, who is 41": a clause of its own about him
    pub(super) fn rels(&mut self, n: &Np) -> R<()> {
        for r in &n.rel {
            let s = Np { rel: vec![], amt: Amt::No, det: if n.name.is_empty() && n.pron.is_empty() && n.own.is_none() { "the".into() } else { String::new() }, post: vec![], ..n.clone() };
            if matches!(n.amt, Amt::Num(_)) { return no("the part behind \"who\" or \"that\" was not understood") }
            let c = Clause { subj: Some(s), ..r.clone() };
            self.with(&c, |r| r.run())?;
        }
        Ok(())
    }
    /// The same world with another clause in view
    pub fn with(&mut self, c: &Clause, f: impl FnOnce(&mut Reader) -> R<()>) -> R<()> {
        let mut r = Reader::new(std::mem::take(&mut self.w), c, &[]);
        r.subject = self.subject.clone();
        let x = f(&mut r);
        let many = !r.wide.is_empty();
        self.asked |= r.asked;
        self.w = r.w;
        if many { return no("this part can be read in several ways") }
        x
    }
}
