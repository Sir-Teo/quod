//! How many there are of a kind, from boxes and what is in each.
use crate::clause::*;
use crate::events::events;
use crate::grammar::*;
use crate::refer::*;
use crate::words::Dims;
use crate::world::*;
use quod_num::Rat;

impl Reader<'_> {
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
}
