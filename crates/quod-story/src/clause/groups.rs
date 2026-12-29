//! Clauses with a verb of their own way: enough of something, groups, mixtures, what runs.
use super::*;
use crate::grammar::*;
use crate::refer::*;
use crate::words::{dim, Dims};
use crate::world::*;

impl Reader<'_> {
    pub fn says(&self, w: &str, m: &str) -> bool {
        self.b.sense(w, "adv").is_some_and(|s| s.has(m))
    }
    /// "How many bottles must we open", "how many pages will be used": enough of them for all
    pub(super) fn enough(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if c.wh != Wh::Amount || c.not || c.adj.is_some() || !(c.modal == "must" && !c.passive || c.modal == "will" && c.passive && c.verb == "use") || ["be", "have", "need", "buy", "pay", "do", "go"].contains(&c.verb.as_str()) || c.advs.iter().any(|a| !self.says(a, "mid")) { return Ok(false) }
        let all: Vec<&Np> = c.objs.iter().chain(&c.subj).collect();
        let Some(o) = all.iter().find(|o| o.amt == Amt::Ask) else { return Ok(false) };
        if o.more != 0 || o.noun.is_empty() || o.of.is_some() || all.len() > 2 || all.iter().any(|x| x.amt != Amt::Ask && number_in(x)) || !t.plain() || pps.iter().any(|p| number_in(&p.np)) || c.to.is_some() { return Ok(false) }
        let k = self.kind(&Np { amt: Amt::No, ..(**o).clone() })?;
        if !self.w.rates.iter().any(|r| r.per.noun == k.noun) { return Ok(false) }
        if let Some(s) = all.iter().find(|x| x.amt != Amt::Ask) { self.who(Some(s))?; }
        self.silent(pps, t)?;
        let v = self.boxes(&k, None, true)?;
        let q = self.qty(o)?;
        self.w.note(format!("the question: how many {} are enough", show(&k, true)));
        self.equal(&q.v, &v)?;
        Ok(true)
    }
    /// "My brother mows lawns": what somebody does, and no amount of it. It gives the kind that later numbers belong to
    /// "They sit in groups of 4": so many in one, and all of them belong to one
    pub(super) fn in_groups(&mut self, who: Option<&Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let Some(i) = pps.iter().position(|p| p.prep == "in" && p.np.many && matches!(p.np.amt, Amt::No) && p.np.det.is_empty() && !p.np.noun.is_empty() && p.np.of.as_ref().is_some_and(|o| matches!(o.amt, Amt::Num(_)) && o.noun.is_empty() && o.more == 0)) else { return Ok(false) };
        let Some(s) = who else { return Ok(false) };
        if c.wh != Wh::No || !t.plain() || c.not || !c.modal.is_empty() || !c.objs.is_empty() || matches!(s.amt, Amt::Part(_) | Amt::Ask) { return no("how they stand or sit was not understood") }
        let g = pps.remove(i).np;
        self.silent(pps, t)?;
        let Amt::Num(n) = g.of.clone().map(|o| o.amt).unwrap_or_default() else { return Ok(false) };
        let all = if matches!(s.amt, Amt::Num(_)) { self.qty(s)? } else {
            // "They", "the children": those whose number was told
            let k = if s.pron.is_empty() { self.kind(s)? } else if s.pron == "they" { match self.w.kind.clone() { Some(k) => k, None => return no("who \"they\" are is open") } } else { return no("who stands or sits there was not said") };
            let v = self.stocks(None, &k, Some(&Dims::new()));
            let [i] = v.as_slice() else { return open(format!("how many {} there are was not said", show(&k, true))) };
            Q { v: self.level(*i, false), kind: k }
        };
        let k = self.kind(&Np { of: None, ..g })?;
        self.hear(&Np { amt: Amt::Num(n.clone()), ..Np::default() });
        self.w.note(format!("{} in {} of {}", self.much(&all.v, &all.kind), show(&k, true), crate::say::number(&n)));
        self.rate(all.kind.clone(), k.clone(), Val::num(n))?;
        self.boxes(&k, Some(all), false)?;
        Ok(true)
    }
    /// "3 litres of blue are mixed with 5 litres of yellow": both are there, and that is their ratio
    pub(super) fn mixed(&mut self, who: Option<Np>, a: Option<Np>, b: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let (Some(a), Some(b)) = (a, b) else { return no("what is mixed was not said") };
        if c.wh != Wh::No || c.not || !t.plain() || !c.modal.is_empty() { return no("how this is mixed was not understood") }
        self.who(who.as_ref().filter(|w| w.pron != "you"))?;
        self.silent(pps, t)?;
        let mut all = vec![];
        let mut kinds = vec![];
        for n in [&a, &b] {
            let Amt::Unit(_, u) = &n.amt else { return no("how much of each is mixed was not said") };
            if n.more != 0 || n.per != Per::No || u.dims != dim("vol") && u.dims != dim("mass") { return no("how much of each is mixed was not said") }
            let q = self.qty(n)?;
            let Some(x) = q.v.p.constant() else { return no("how much of each is mixed was not said") };
            if q.kind.noun.is_empty() || x.is_zero() || !all.is_empty() && all[0] != u.dims { return no("how much of each is mixed was not said") }
            all.push(u.dims.clone());
            kinds.push((q, x));
        }
        if kinds[0].0.kind == kinds[1].0.kind || !self.w.ratio.is_empty() { return no("what is mixed was not understood") }
        for (q, x) in kinds { self.w.note(self.much(&q.v, &q.kind)); self.w.told.push(q.v.clone()); self.w.heard.push(x.clone()); self.w.ratio.push((q.kind.clone(), x)); self.w.blend.push(q.v) }
        Ok(())
    }
    /// "Water runs into the tub at 8 litres a minute"
    pub(super) fn stream(&mut self, goods: Option<Np>, rate: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let Some(g) = goods else { return no("what runs was not said") };
        if t.joint || t.each || t.first || t.left || t.now || c.not || !c.modal.is_empty() || g.more != 0 || g.of.is_some() && g.noun.is_empty() { return no("how this runs was not understood") }
        let time = |d: &Dims| crate::words::join(d, &dim("time"), -1);
        if let Some(mut n) = rate {
            if c.wh != Wh::No || g.amt != Amt::No || t.dur.is_some() || t.per.is_some() { return no("how this runs was not understood") }
            let Some((x, d)) = self.per_unit(&std::mem::take(&mut n.per))? else { return no("how much runs in a certain time was not said") };
            if d != dim("time") || !matches!(n.amt, Amt::Unit(..)) || n.more != 0 { return no("how this runs was not understood") }
            let k = self.kind(&g)?;
            let q = self.qty(&n)?;
            self.silent(pps, t)?;
            let v = Val { dims: time(&q.v.dims), ..q.v.times(&x.recip()) };
            self.w.note(format!("{}: {} in {}", show(&k, true), self.number(&q.v), crate::say::amount(&x, &d, None, "")));
            self.w.kind = Some(k.clone());
            self.w.flows.push(Flow { event: "stream".into(), verb: c.verb.clone(), who: vec![], slots: vec![("goods".into(), v, k)], tags: vec![], habit: true, to: vec![], clock: None });
            return Ok(());
        }
        let per = t.per.clone().map(|p| Val::of(p, dim("time")));
        let Some(d) = t.dur.clone().or(per) else { return no("how long this runs was not said") };
        self.silent(pps, t)?;
        let q = self.qty(&g)?;
        if q.v.dims.is_empty() { return no("how this runs was not understood") }
        if c.wh != Wh::No {
            let v: Vec<Val> = self.w.flows.iter().filter(|f| f.event == "stream").flat_map(|f| f.slots.iter().filter(|s| self.covers(&q.kind, &s.2) && s.1.dims == time(&q.v.dims)).map(|s| s.1.clone())).collect();
            let [r] = v.as_slice() else { return open("how much runs in a certain time was not said") };
            self.w.note(format!("the question: how much runs in {}", self.number(&d)));
            return self.equal(&q.v, &r.mul(&d));
        }
        let r = self.w.var(&format!("{} in one minute", show(&q.kind, true)), &time(&q.v.dims), false);
        self.assume(&r.mul(&d), &q.v, "It runs on at the same rate.")?;
        self.w.note(format!("{} in {}", self.much(&q.v, &q.kind), self.number(&d)));
        self.w.kind = Some(q.kind.clone());
        self.w.flows.push(Flow { event: "stream".into(), verb: c.verb.clone(), who: vec![], slots: vec![("goods".into(), r, q.kind)], tags: vec![], habit: true, to: vec![], clock: None });
        Ok(())
    }
    pub(super) fn idle(&mut self, g: Option<&Np>, pps: &[Pp], t: &When) -> bool {
        let Some(g) = g.filter(|g| self.c.tense == Tense::Now && !self.c.perfect && self.c.wh == Wh::No && t.plain() && !t.joint && g.many && g.det.is_empty() && !g.noun.is_empty() && !number_in(g) && !self.c.not) else { return false };
        if pps.iter().any(|p| number_in(&p.np)) { return false }
        let Ok(k) = self.kind(g) else { return false };
        self.w.note(format!("{} are spoken of, and no amount", show(&k, true)));
        self.w.kind = Some(k);
        true
    }
}
