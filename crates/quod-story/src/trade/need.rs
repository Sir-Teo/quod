//! What is needed or wanted, and what is still missing.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::dim;
use crate::world::*;

impl Reader<'_> {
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
}
