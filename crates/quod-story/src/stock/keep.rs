//! What somebody keeps of his own, and what was not done with some of them.
use crate::clause::*;
use crate::grammar::*;
use crate::refer::*;
use crate::words::Dims;
use crate::world::*;

impl Reader<'_> {
    /// "She keeps a quarter of them and gives the rest to Emil": what she keeps is no longer all that she has
    pub fn kept(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if c.verb != "keep" { return Ok(false) }
        if let (Wh::No, [o], Amt::Part(r)) = (c.wh, c.objs.as_slice(), c.objs.first().map_or(&Amt::No, |o| &o.amt)) {
            let r = r.clone();
            if c.not || !c.modal.is_empty() || !t.plain() || t.first || t.joint || t.each || !pps.is_empty() || self.w.kept.is_some() || o.more != 0 { return no("what is kept was not understood") }
            let [e] = self.who(c.subj.as_ref())?[..] else { return no("who keeps this was not understood") };
            let k = match &o.of {
                Some(x) if number_in(x) => return no("what is kept was not understood"),
                Some(x) if x.pron.is_empty() && !x.noun.is_empty() => self.kind(x)?,
                None if !o.noun.is_empty() => self.kind(&Np { amt: Amt::No, ..o.clone() })?,
                _ => self.w.kind.clone().ok_or(Why::No("a share of what?".into()))?,
            };
            let all = self.stocks(Some(&[e]), &k, None);
            let [i] = all[..] else { return open(format!("how many {} there were was not said", show(&k, true))) };
            let v = self.level(i, false).times(&r);
            let v = self.told_var(&format!("the {} that {} keeps", show(&k, true), self.call(e)), &v)?;
            self.w.heard.push(r);
            self.w.note(format!("{} keeps that share", self.call(e)));
            self.w.kept = Some((i, v, false));
            self.w.kind = Some(k);
            return Ok(true);
        }
        // "How many does she keep"
        if let (Wh::Amount, Some((i, v, _))) = (c.wh, self.w.kept.clone()) {
            let (Some(s), [o]) = (&c.subj, c.objs.as_slice()) else { return no("what is kept was not understood") };
            if !asks(o) || o.more != 0 || o.per != Per::No || c.not || !t.plain() || t.first || t.each { return no("what is kept was not understood") }
            let w = self.who(Some(s))?;
            if !matches!(&self.w.lines[i].key, Key::Stock { who: Some(h), .. } if w == [*h]) { return open("how many are kept was not said") }
            let Key::Stock { kind, .. } = self.w.lines[i].key.clone() else { return Ok(false) };
            if !o.noun.is_empty() && !self.covers(&self.kind(o)?, &kind) { return no("what is kept was not understood") }
            self.silent(pps, t)?;
            self.w.note("the question: what is kept".into());
            let u = self.asked_unit();
            self.ask(v, u, Form::Number, if kind.noun == "money" { "" } else { &kind.noun });
            self.w.kept = self.w.kept.take().map(|k| (k.0, k.1, true));
            return Ok(true);
        }
        Ok(false)
    }
    /// "5 are blue and the rest are red. How many red pencils does Olga have?", "Three sevenths are boys. How many girls are there?"
    pub fn part_named(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if c.wh != Wh::Amount || self.w.parts.is_empty() || c.not || c.adj.is_some() || !["be", "have"].contains(&c.verb.as_str()) || !t.plain() || t.first || t.each { return Ok(false) }
        let all: Vec<&Np> = c.objs.iter().chain(&c.subj).collect();
        let Some(o) = all.iter().find(|o| asks(o) && !o.noun.is_empty()).copied() else { return Ok(false) };
        if o.amt != Amt::Ask || o.more != 0 || o.per != Per::No || o.of.is_some() || !o.post.is_empty() { return Ok(false) }
        let k = Kind { noun: o.noun.clone(), marks: vec![] };
        // Nothing was given away or added since
        if self.w.flows.iter().any(|f| !f.habit) { return Ok(false) }
        let (what, opposite) = match o.marks.as_slice() {
            [m] if self.w.parts.iter().any(|p| p.what == *m && self.covers(&k, &p.set)) => (m.clone(), None),
            [] if self.w.parts.iter().any(|p| self.b.fact(&o.noun, "pair").as_deref() == Some(p.what.as_str()) && self.w.parts.len() == 1 && p.set.noun != o.noun) => (o.noun.clone(), self.b.fact(&o.noun, "pair")),
            _ => return Ok(false),
        };
        if let Some(s) = all.iter().find(|x| !asks(x) && x.pron != "there") {
            let w = self.who(Some(s))?;
            let set = self.w.parts[0].set.clone();
            if self.stocks(Some(&w), &set, None).len() != 1 { return Ok(false) }
        }
        self.silent(pps, t)?;
        let same = opposite.is_none();
        self.part(&Np { amt: Amt::Ask, noun: if same { o.noun.clone() } else { String::new() }, many: true, known: true, ..Np::default() }, what, false, opposite)?;
        if !same { if let Some(a) = self.w.asks.last_mut() { a.noun = o.noun.clone() } }
        Ok(true)
    }
    /// "How many of them were not sold": all that were there, less those that were
    pub fn not_done(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if !c.not || c.wh != Wh::Amount || ["be", "have"].contains(&c.verb.as_str()) || c.adj.is_some() || !t.plain() || t.first || t.each || !c.modal.is_empty() { return Ok(false) }
        let all: Vec<&Np> = c.objs.iter().chain(&c.subj).collect();
        // Only what the event is done to: "how many did not come", "how many did he not sell"
        let Some(o) = all.iter().find(|o| asks(o)).copied() else { return Ok(false) };
        if o.more != 0 || o.per != Per::No || all.iter().any(|x| !asks(x) && number_in(x)) || pps.iter().any(|p| number_in(&p.np)) { return Ok(false) }
        let flows: Vec<Flow> = self.w.flows.iter().filter(|f| !f.habit).cloned().collect();
        if flows.is_empty() || !self.w.parts.is_empty() || self.w.flows.len() != flows.len() { return Ok(false) }
        // "The baker made 60 loaves": all there are
        let (made, flows): (Vec<Flow>, Vec<Flow>) = flows.into_iter().partition(|f| f.event == "make" && f.verb != c.verb);
        if flows.is_empty() || made.len() > 1 || flows.iter().any(|f| f.verb != c.verb) { return Ok(false) }
        let k = if o.noun.is_empty() { let Some(k) = self.w.kind.clone() else { return Ok(false) }; k } else { self.kind(o)? };
        let told: Vec<usize> = self.stocks(None, &k, Some(&Dims::new())).into_iter().filter(|i| self.w.lines[*i].told.contains(&true)).collect();
        let gone = || flows.iter().flat_map(|f| f.slots.iter().filter(|s| s.0 == "goods").map(|s| s.1.clone())).collect::<Vec<Val>>();
        if let ([m], []) = (made.as_slice(), told.as_slice()) {
            let Some(s) = m.slots.iter().find(|s| s.0 == "goods" && s.2 == k && s.1.dims.is_empty()) else { return Ok(false) };
            if flows.iter().any(|f| f.event != "sell") || flows.iter().any(|f| f.slots.iter().any(|s| s.0 == "goods" && s.2 != k)) { return Ok(false) }
            if let Some(s) = all.iter().find(|x| !asks(x)) { if self.who(Some(s))? != m.who { return Ok(false) } }
            self.silent(pps, t)?;
            let sum = self.sum(&gone())?;
            let v = self.plus(&s.1, &sum, -1)?;
            self.w.note(format!("the question: those with which this did not happen ({})", c.verb));
            self.ask(v, None, Form::Number, &k.noun);
            return Ok(true);
        }
        if !made.is_empty() { return Ok(false) }
        let [i] = told[..] else { return Ok(false) };
        let l = &self.w.lines[i];
        // The amount was told once, and everything that came after it is what the verb says
        let went = |f: &Flow| f.slots.iter().filter(|s| s.0 == "goods").map(|s| s.1.clone()).collect::<Vec<_>>();
        let gone: Vec<Val> = flows.iter().flat_map(went).collect();
        if !l.told[0] || l.told.iter().filter(|x| **x).count() != 1 || l.lv.len() != 1 + gone.len() || l.blur || l.sooner > 0 || l.later > 0 || flows.iter().any(|f| !["sell", "lose", "use", "leave", "wield", "hatch", "drop", "douse", "take", "move"].contains(&f.event.as_str())) { return Ok(false) }
        if let Some(s) = all.iter().find(|x| !asks(x)) { if !s.pron.is_empty() || !s.name.is_empty() || self.b.person(&s.noun) { let w = self.who(Some(s))?; if flows.iter().any(|f| f.who != w) { return Ok(false) } } else { return Ok(false) } }
        self.silent(pps, t)?;
        let sum = self.sum(&gone)?;
        let v = self.plus(&self.level(i, true), &sum, -1)?;
        self.w.note(format!("the question: those with which this did not happen ({})", c.verb));
        self.ask(v, None, Form::Number, &k.noun);
        Ok(true)
    }
}
