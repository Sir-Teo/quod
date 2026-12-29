//! Tickets that cost more for some people than for others, and what a group of them pays.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, Dims};
use crate::world::*;

impl Reader<'_> {
    pub fn fares(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if c.not || !t.plain() || !["cost", "be", "pay"].contains(&c.verb.as_str()) || !matches!(c.modal.as_str(), "" | "must" | "will") { return Ok(false) }
        let coin = |o: &Np| matches!(&o.amt, Amt::Num(_)) && o.noun.is_empty() || matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("money"));
        let folk = |r: &Self, n: &Np| n.many && n.amt == Amt::No && matches!(n.det.as_str(), "" | "the") && n.own.is_none() && n.and.is_empty() && n.post.is_empty() && n.rel.is_empty() && n.of.is_none() && r.b.person(&n.noun);
        if c.wh == Wh::No && ["cost", "be"].contains(&c.verb.as_str()) && c.modal.is_empty() {
            let (Some(s), [o]) = (&c.subj, c.objs.as_slice()) else { return Ok(false) };
            if !coin(o) || o.more != 0 || o.and.len() > 1 || o.of.is_some() || !o.post.is_empty() { return Ok(false) }
            let entry = ["ticket", "admission", "entry", "entrance", "ride"].contains(&s.noun.as_str());
            // "A pupil's ticket costs 4 euros"
            let own = s.own.as_deref().filter(|x| entry && !x.noun.is_empty() && x.name.is_empty() && x.own.is_none() && x.amt == Amt::No && self.b.person(&x.noun) && ["a", "each"].contains(&x.det.as_str()));
            // "Tickets cost 11 dollars for adults", "it costs 10 pounds for grown-ups"
            let at = pps.iter().position(|p| p.prep == "for" && folk(self, &p.np));
            let any = entry && s.own.is_none() && s.amt == Amt::No && s.of.is_none() && s.post.is_empty() && s.rel.is_empty() && matches!(s.det.as_str(), "" | "the" | "a") || s.pron == "it" && self.prices().iter().all(|i| matches!(&self.w.lines[*i].key, Key::Price { kind, .. } if self.b.person(&kind.noun)));
            let who = match (own, at) { (Some(x), None) => Np { own: None, det: "a".into(), ..x.clone() }, (None, Some(i)) if any => pps.remove(i).np, _ => return Ok(false) };
            if t.each || t.joint || t.first || t.now { return no("what this price is for was not understood") }
            self.silent(pps, t)?;
            let k = self.kind(&who)?;
            let v = self.cash(o)?;
            if v.v.dims != dim("money") { return no("a price is an amount of money") }
            if self.price(&k, &Dims::new(), false)?.is_some_and(|i| self.w.lines[i].told[0]) { return no("two prices for the same people were not understood") }
            let x = self.worth_of(&Q { v: Val::num(int(1)), kind: k.clone() })?;
            if let Some(i) = self.price(&k, &Dims::new(), false)? { self.w.lines[i].told[0] = true }
            self.w.kind = Some(Kind { noun: "money".into(), marks: vec![] });
            self.w.note(format!("the price for one {}: {}", show(&k, false), self.number(&v.v)));
            self.equal(&x, &v.v)?;
            return Ok(true);
        }
        // "What do 2 adults and 3 children pay?"
        if c.wh != Wh::Amount || c.verb == "be" || t.each || t.left || t.first { return Ok(false) }
        let Some(o) = c.objs.iter().find(|o| asks(o)) else { return Ok(false) };
        let group = if c.verb == "pay" { c.subj.clone() } else { c.objs.iter().chain(&c.subj).find(|n| !asks(n)).cloned() };
        let Some(g) = group else { return Ok(false) };
        if g.and.len() < 2 || !g.and.iter().all(|n| matches!(n.amt, Amt::Num(_)) && self.b.person(&n.noun) && n.of.is_none() && n.post.is_empty() && n.rel.is_empty() && n.more == 0) || o.more != 0 || o.per != Per::No || c.objs.len() > 2 { return Ok(false) }
        let mut v = vec![];
        for n in &g.and {
            let q = self.qty(n)?;
            if !self.told_price(&q) { return open(format!("what one {} pays was not said", show(&q.kind, false))) }
            let n = self.told_var(&show(&q.kind, true), &q.v)?;
            v.push(self.worth_of(&Q { v: n, kind: q.kind })?);
        }
        self.silent(pps, t)?;
        let v = self.sum(&v)?;
        let v = self.with_extra(v);
        self.w.note("the question: what all of them pay".into());
        let u = self.asked_unit();
        self.ask(v, u, Form::Number, "");
        Ok(true)
    }
}
