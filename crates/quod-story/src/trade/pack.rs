//! Things into boxes, and shares.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::solve::Whole;
use crate::words::dim;
use crate::world::*;
use quod_num::Rat;

impl Reader<'_> {
    /// "How many still fit in": what it holds less what is in it
    pub fn room(&mut self, goods: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let still = goods.as_ref().is_some_and(|g| g.more != 0) || t.left || t.now || t.then;
        let Some(g) = goods.filter(asks) else { return no("what fits was not understood") };
        if !t.plain() || self.c.not || !["can", "could"].contains(&self.c.modal.as_str()) && g.more == 0 && !self.c.verb.starts_with("fit") { return no("what fits was not understood") }
        self.silent(pps, t)?;
        let q = self.qty(&Np { more: 0, ..g })?;
        let fits: Vec<Rate> = self.w.rates.iter().filter(|r| (r.cap || r.of.noun.is_empty()) && r.val.dims == q.v.dims && (r.of.noun.is_empty() || self.covers(&q.kind, &r.of) || self.covers(&r.of, &q.kind) || q.kind.noun.is_empty())).cloned().collect();
        let [r] = fits.as_slice() else { return open("how much fits in was not said") };
        let mut v = vec![];
        for l in &self.w.lines { if let Key::Stock { who: Some(h), .. } = &l.key { if self.w.ents[*h].noun == r.per.noun && l.lv[0].dims == q.v.dims && l.lv.last() != Some(&r.val) && l.told.contains(&true) { v.push(l.lv.last().unwrap().clone()) } } }
        let [x] = v.as_slice() else { return open("how much is in it already was not said") };
        if !still { return open("whether all that it can hold or what still fits is asked") }
        let v = self.plus(&r.val, x, -1)?;
        self.w.note("the question: what it holds less what is in it".into());
        self.equal(&q.v, &v)
    }
    /// Things of `a` into `b`: total = boxes * in each + left over
    pub fn pack(&mut self, a: Q, b: Q, per: Option<Val>) -> R<usize> {
        let (count_known, per_known) = (!self.is_asked(&b.v), per.is_some());
        let n = if a.kind.noun.is_empty() { "amount".into() } else { show(&a.kind, true) };
        let per = per.unwrap_or_else(|| self.w.var(&format!("{n} for one {}", show(&b.kind, false)), &a.v.dims, a.v.dims.is_empty()));
        let rest = self.w.var(&format!("{n} left over"), &a.v.dims, a.v.dims.is_empty());
        let sum = self.plus(&per.mul(&b.v), &rest, 1)?;
        if !self.w.equal(&a.v, &sum, From::Rule) { return no("these do not measure the same") }
        self.w.packs.push(Pack { of: a.kind, into: b.kind, total: a.v, count: b.v, per, rest, count_known, per_known, up: false, rest_asked: false, with: None, flows: self.w.flows.len() });
        Ok(self.w.packs.len() - 1)
    }
    /// How many boxes: from what goes into one and how much there is
    pub fn boxes(&mut self, k: &Kind, total: Option<Q>, up: bool) -> R<Val> {
        if total.is_none() { if let Some(p) = self.w.packs.iter().find(|p| self.covers(k, &p.into)) { return Ok(p.count.clone()) } }
        let rates: Vec<Rate> = self.w.rates.iter().filter(|r| self.covers(k, &r.per) || self.covers(&r.per, k)).cloned().collect();
        let mut fits = vec![];
        for r in rates {
            match &total {
                Some(q) => if q.v.dims == r.val.dims && (self.covers(&r.of, &q.kind) || self.covers(&q.kind, &r.of) || !r.val.dims.is_empty() && (r.of.noun.is_empty() || q.kind.noun.is_empty())) { fits.push((r, q.v.clone())) },
                None => {
                    let any = Kind { noun: String::new(), marks: vec![] };
                    let of = if r.of.noun.is_empty() { any } else { r.of.clone() };
                    let full = |i: &usize| matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].noun == r.per.noun);
                    let mut all: Vec<Val> = self.stocks(None, &of, Some(&r.val.dims)).iter().filter(|i| !full(i)).map(|i| self.level(*i, false)).collect();
                    if of.noun.is_empty() { all.extend(self.w.lines.iter().filter(|l| matches!(l.key, Key::Stock { .. }) && l.lv[0].dims == r.val.dims).map(|l| l.now().clone())) }
                    all.extend(self.w.wants.iter().filter(|w| (self.covers(&r.of, &w.1) || r.of.noun.is_empty()) && w.2.dims == r.val.dims).map(|w| w.2.clone()));
                    all.dedup();
                    // A full box is no stock that boxes are made from
                    all.retain(|v| v.p != r.val.p);
                    for v in all { fits.push((r.clone(), v)) }
                }
            }
        }
        if fits.is_empty() { return open(format!("how much there is for one {} or in all was not said", show(k, false))) }
        // Buses for 40 and vans for 8: how many "vehicles" depends on which of them are taken
        if fits[0].0.per.noun != k.noun && self.w.rates.iter().any(|r| r.per.noun != fits[0].0.per.noun && r.of == fits[0].0.of) { return open(format!("which {} are meant was not said", show(k, true))) }
        let i = self.pick(fits.len());
        let (r, v) = fits.swap_remove(i);
        let count = self.whole(&format!("number of {}", show(k, true)));
        if up || self.w.up && !self.w.down {
            self.w.wholes.push(Whole { q: count.p.vars()[0], a: v.p.clone(), b: r.val.p.clone(), up: true });
            let rest = self.plus(&r.val.mul(&count), &v, -1)?;
            self.w.packs.push(Pack { of: r.of, into: r.per, total: v, count: count.clone(), per: r.val, rest, count_known: true, per_known: true, up: true, rest_asked: false, with: None, flows: self.w.flows.len() });
        } else {
            let p = self.pack(Q { v, kind: r.of }, Q { v: count.clone(), kind: r.per }, Some(r.val))?;
            self.w.packs[p].count_known = false;
        }
        Ok(count)
    }
    pub fn hold(&mut self, what: Option<Np>, goods: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let (Some(b), Some(mut g)) = (what, goods) else { return no("what holds what was not said") };
        if asks(&b) || !b.and.is_empty() || !b.name.is_empty() || self.b.person(&b.noun) || !b.pron.is_empty() && b.pron != "it" && b.pron != "they" { return no("what holds this was not understood") }
        let each = b.det == "each" || b.det == "every" || t.each || g.per == Per::Each;
        if g.per == Per::Each { g.per = Per::No }
        if g.per != Per::No || g.more != 0 || !t.plain() { return no("how much this holds was not understood") }
        self.silent(pps, t)?;
        let ask = asks(&g);
        let c_verb = self.c.verb.clone();
        let n = if !b.pron.is_empty() {
            let Some(k) = self.w.rates.last().map(|r| r.per.clone()) else { return no("what this means is open") };
            Q { v: self.count(&k).unwrap_or(Val::num(int(1))), kind: k }
        } else if each && b.amt == Amt::No || !b.many && b.amt == Amt::No { Q { v: Val::num(int(1)), kind: self.kind(&Np { of: b.of.clone().filter(|o| o.amt == Amt::No), ..b.clone() })? } } else { self.qty(&Np { of: None, ..b.clone() })? };
        let one = n.v.p.constant() == Some(Rat::one());
        // "How much does a bottle hold" is no question about how many bottles there are
        let q = self.qty(&g)?;
        if q.v.dims == dim("money") || q.v.dims == dim("time") || c_verb == "cover" && q.v.dims != crate::words::join(&dim("len"), &dim("len"), 1) { return no("what this holds was not understood") }
        if ask {
            let Some(r) = self.rate_of(&q.kind, &n.kind, &q.v.dims) else { return open("what one of them holds was not said") };
            self.w.note(format!("the question: what {} hold", self.much(&n.v, &n.kind)));
            return self.equal(&q.v, &if each && !t.all { r } else { r.mul(&n.v) });
        }
        if !each && !one { return no("whether each holds that or all together is open") }
        if each && !one { self.there(&n)? }
        // "A tank holds 500 litres. It already contains 180": so much is in it
        if let ("contain", "", true, [r]) = (c_verb.as_str(), self.c.modal.as_str(), one && !each, self.w.rates.iter().filter(|r| r.cap && !r.room && r.per == n.kind && r.val.dims == q.v.dims).cloned().collect::<Vec<_>>().as_slice()) {
            let _ = r;
            if !q.v.dims.is_empty() || self.c.advs.iter().any(|a| a == "already") {
                let who = self.thing(&Np { amt: Amt::No, ..b.clone() })?;
                // What it can hold is not what is in it
                self.w.lines.retain(|l| !matches!(&l.key, Key::Stock { who: Some(h), .. } if *h == who && l.lv.len() == 1));
                self.w.kind = Some(q.kind.clone());
                return self.tell(&[who], q, &When::default(), false);
            }
        }
        // "It is half full. It holds 90 litres": now its size is known
        if let Some(r) = self.w.rates.iter().find(|r| r.per == n.kind && r.of.noun.is_empty() && r.val.dims == q.v.dims).cloned() {
            self.w.kind = Some(q.kind.clone());
            self.w.note(format!("what one {} holds: {}", show(&n.kind, false), self.number(&q.v)));
            return self.equal(&r.val, &q.v);
        }
        self.w.kind = Some(q.kind.clone());
        self.rate(q.kind.clone(), n.kind, q.v)?;
        if ["can", "could"].contains(&self.c.modal.as_str()) { if let Some(r) = self.w.rates.last_mut() { r.room = true } }
        if let Some(r) = self.w.rates.last_mut() { r.cap = true }
        if !each && b.amt == Amt::No && !q.kind.noun.is_empty() && !["can", "could"].contains(&self.c.modal.as_str()) { let e = self.thing(&b)?; self.full(e, &q.kind) }
        else if !each && b.amt == Amt::No && b.pron.is_empty() { self.thing(&Np { of: None, ..b.clone() })?; }
        Ok(())
    }
    /// The amount that is shared, packed or cut
    fn heap(&mut self, g: &Np) -> R<Q> {
        if g.per != Per::No || g.more != 0 || asks(g) { return no("how much there is was not understood") }
        // "a bag of 40 sweets", "a class of 24 pupils", "a bill of 92 euros"
        if let (Amt::No, false, Some(o)) = (&g.amt, g.many, &g.of) { if matches!(o.amt, Amt::Num(_) | Amt::Unit(..)) && o.more == 0 && o.per == Per::No && g.post.is_empty() && g.rel.is_empty() && !matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("len") || u.dims == dim("time")) {
            self.hear(o);
            return self.heap(o);
        } }
        // "Two bags of 21 sweets"
        if let (Amt::Num(n), Some(o)) = (&g.amt, &g.of) { if matches!(o.amt, Amt::Num(_)) && !o.noun.is_empty() {
            if o.more != 0 || o.per != Per::No || !g.post.is_empty() || !g.rel.is_empty() { return no("how much there is was not understood") }
            self.w.heard.push(n.clone());
            let q = self.qty(o)?;
            let (a, b) = (self.told_var(&format!("how many {}", self.what(&Np { of: None, ..g.clone() })), &Val::num(n.clone()))?, self.told_var(&format!("{} for each of them", show(&q.kind, true)), &q.v)?);
            return Ok(Q { v: a.mul(&b), kind: q.kind });
        } }
        // "They share the bill"
        if let (true, "the", Some(v)) = (["bill", "cost"].contains(&g.noun.as_str()), g.det.as_str(), self.w.bill.clone()) { if !number_in(g) { return Ok(Q { v, kind: Kind { noun: "money".into(), marks: vec![] } }) } }
        let q = if g.pron.is_empty() && matches!(g.amt, Amt::Num(_) | Amt::Unit(..)) { self.qty(g)? } else { self.set(g)? };
        self.extras(g, &q)?;
        let v = self.told_var(&if q.kind.noun.is_empty() { "the whole amount".into() } else { format!("{} in all", show(&q.kind, true)) }, &q.v)?;
        Ok(Q { v, kind: q.kind })
    }
    pub fn share(&mut self, who: Option<Np>, goods: Option<Np>, among: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        // "is divided into groups of 4": how many are in one is told, and not how many groups
        if among.as_ref().is_some_and(|b| b.amt == Amt::No && b.many && b.of.as_ref().is_some_and(|o| matches!(o.amt, Amt::Num(_) | Amt::Unit(..)))) { return self.packed(who, goods, among, pps, t) }
        let Some(g) = goods else { return no("what is shared was not said") };
        if !t.plain() || self.c.wh != Wh::No { return no("how this is shared was not understood") }
        let w = who.as_ref().filter(|_| among.is_some()).cloned();
        if let Some(w) = &w { if matches!(w.amt, Amt::Num(_)) { return no("who shares with whom was not understood") } self.who(Some(w))?; }
        let a = self.heap(&g)?;
        let b = match (&among, &who) {
            (Some(b), _) if !b.and.is_empty() && b.and.iter().all(|x| x.amt == Amt::No && x.of.is_none() && x.post.is_empty() && !x.many && (!x.name.is_empty() || self.b.person(&x.noun))) => {
                // "between Ida and Max"
                let w = self.ents(b)?;
                Q { v: Val::num(int(w.len() as i64)), kind: Kind { noun: "person".into(), marks: vec![] } }
            }
            (Some(b), _) => { if !b.and.is_empty() || b.of.is_some() || b.per != Per::No { return no("among how many was not said") } self.qty(b)? }
            (None, Some(n)) if matches!(n.amt, Amt::Num(_)) => { let k = self.kind(n)?; let e = self.sort(&k); self.w.ents[e].many = true; self.bind("they", e); self.qty(&Np { rel: vec![], ..n.clone() })? }
            // "between Ida and Max"
            _ => return no("among how many was not said"),
        };
        if !b.v.dims.is_empty() { return no("among how many was not said") }
        self.silent(pps, t)?;
        self.w.note(format!("{} in equal parts for {}", self.much(&a.v, &a.kind), self.much(&b.v, &b.kind)));
        self.w.kind = Some(a.kind.clone());
        let mut n = self.told_var(&show(&b.kind, true), &b.v)?;
        // Who shares with three friends equally gets a part too
        let with = std::mem::take(&mut self.w.shared_with) && w.is_some();
        let with = if !with { None } else if self.subject.len() != 1 { return no("among how many was not said") } else if t.even || self.pick(2) == 0 { Some(self.subject[0]) } else { None };
        if let Some(e) = with {
            n = self.plus(&n, &Val::num(int(1)), 1)?;
            self.w.note(format!("{} gets a part too", self.call(e)));
        }
        let p = self.pack(a, Q { v: n, kind: b.kind }, None)?;
        self.w.packs[p].with = with;
        if !t.even { self.w.eqs.last_mut().unwrap().from = From::Assumed("Everybody gets the same.".into()) }
        Ok(())
    }
    pub fn packed(&mut self, who: Option<Np>, goods: Option<Np>, into: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let (Some(mut g), Some(b)) = (goods, into) else { return no("what goes where was not said") };
        self.who(who.as_ref())?;
        // "2 cups from the hall"
        let from = match g.post.iter().position(|p| p.prep == "from" && p.np.amt == Amt::No) { Some(i) => Some(g.post.remove(i).np), None => Self::take(pps, "from") };
        let from = match &from { Some(n) => { if number_in(n) { return no("where this comes from was not understood") } self.ents(n)?.first().copied() } None => None };
        if !t.plain() || g.more != 0 || g.per != Per::No && g.per != Per::Each { return no("what goes where was not understood") }
        // "puts 9 books on each of 5 shelves": so many on one, and 45 in all
        if let (true, Some(o), Amt::Num(_) | Amt::Unit(..), Wh::No) = (b.det == "each" && b.noun.is_empty(), b.of.as_ref().filter(|o| matches!(o.amt, Amt::Num(_)) && !o.noun.is_empty() && o.of.is_none() && o.post.is_empty()), &g.amt, self.c.wh) {
            if g.of.is_some() || !g.post.is_empty() || from.is_some() || t.joint || t.dur.is_some() || self.c.not || !self.c.modal.is_empty() || b.post.len() + b.rel.len() > 0 { return no("what goes where was not understood") }
            let who = self.subject.clone();
            self.silent(pps, t)?;
            let n = self.qty(o)?;
            let q = self.qty(&g)?;
            self.w.kind = Some(q.kind.clone());
            self.rate(q.kind.clone(), n.kind.clone(), q.v.clone())?;
            let one = self.rate_of(&q.kind, &n.kind, &q.v.dims).ok_or(Why::No("no rate".into()))?;
            let x = self.told_var(&format!("how many {}", show(&n.kind, true)), &n.v)?;
            if self.stocks(None, &n.kind, None).is_empty() { let i = self.start(None, &n.kind, &x.dims); (self.w.lines[i].lv, self.w.lines[i].told) = (vec![x.clone()], vec![true]) } else { self.there(&Q { v: x.clone(), kind: n.kind.clone() })? }
            let all = one.mul(&x);
            for j in self.stocks(None, &q.kind, Some(&q.v.dims)) {
                if !self.w.lines[j].told.contains(&true) { continue }
                // What is planted is no seed any more; what is put on a shelf still belongs to her
                let holder = matches!(&self.w.lines[j].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].person);
                if self.c.verb == "plant" { self.change(j, &all, false, t)? } else if holder { self.doubt(j, &all, false, false, t)? } else { self.doubt(j, &all, false, false, t)? }
            }
            self.w.flows.push(Flow { event: "do".into(), verb: self.c.verb.clone(), who, slots: vec![("goods".into(), all, q.kind)], tags: t.tags.clone(), habit: false, to: vec![], clock: None });
            return Ok(());
        }
        let kb = self.kind(&Np { of: None, amt: Amt::No, post: vec![], ..b.clone() })?;
        if asks(&g) { return self.in_each(Some(&g), &b, pps, t) }
        self.silent(pps, t)?;
        if b.det == "each" || b.det == "every" {
            let q = self.qty(&g)?;
            self.w.kind = Some(q.kind.clone());
            return self.rate(q.kind, kb, q.v);
        }
        // "bags of 4", "bags of 8 kg", "5 bags with 9 in each"
        if b.marks.iter().any(|m| ["equal", "equal-sized", "even"].contains(&m.as_str())) { t.even = true }
        let mut per = None;
        if let Some(o) = &b.of { per = Some(match &o.amt { Amt::Num(x) => Val::num(x.clone()), Amt::Unit(x, u) => Val::of(x * &u.size, u.dims.clone()), _ => return no("how many go into one was not said") }) }
        for p in &b.post {
            match (&p.np.amt, p.prep.as_str()) {
                (Amt::Num(x), "with") if per.is_none() && (p.np.per == Per::Each || p.np.post.iter().any(|q| q.np.det == "each")) => per = Some(Val::num(x.clone())),
                _ => return no("how many go into one was not understood"),
            }
        }
        let a = self.heap(&g)?;
        let counted = matches!(b.amt, Amt::Num(_));
        let count = match &b.amt {
            Amt::Num(x) => self.told_var(&show(&kb, true), &Val::num(x.clone()))?,
            Amt::No if b.many => self.whole(&format!("number of {}", show(&kb, true))),
            Amt::No if per.is_none() => {
                // Everything goes to one place
                let e = self.thing(&b)?;
                let i = match self.stock(Some(e), &a.kind, &a.v.dims)? { Some(i) => i, None => self.start(Some(e), &a.kind, &a.v.dims) };
                self.w.kind = Some(a.kind.clone());
                self.w.note(format!("{} come to {}", self.much(&a.v, &a.kind), self.call(e)));
                // What goes into the bin is gone, what goes into her own drawer is hers
                let gone = ["bin", "dustbin", "rubbish", "trash", "fire"].contains(&b.noun.as_str());
                let hers = !gone && b.own.is_some() && self.w.ents[e].owner.is_some_and(|o| self.subject.contains(&o));
                let sure = g.noun.is_empty() || g.of.is_some() || g.det == "the";
                for j in self.stocks(None, &a.kind, Some(&a.v.dims)) {
                    if j == i || !self.w.lines[j].told.contains(&true) { continue }
                    if let Some(f) = from { if matches!(&self.w.lines[j].key, Key::Stock { who: Some(h), .. } if *h == f) { self.change(j, &a.v, false, t)? } continue }
                    let holder = matches!(&self.w.lines[j].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].person);
                    if holder && hers { continue }
                    if gone || sure && !holder { self.change(j, &a.v, false, t)? } else { self.doubt(j, &a.v, false, false, t)? }
                }
                return self.change(i, &a.v, true, t);
            }
            _ => return no("into how many was not said"),
        };
        if per.is_none() && !counted { per = self.rate_of(&a.kind, &kb, &a.v.dims); if per.is_none() { return no("how many go into one was not said") } }
        if per.as_ref().is_some_and(|p| p.dims != a.v.dims) { return no("one of them does not hold that") }
        if per.is_none() && !t.even { return no("whether each gets the same was not said") }
        self.w.note(format!("{} into {}{}", self.much(&a.v, &a.kind), show(&kb, true), per.as_ref().map_or(String::new(), |p| format!(", {} in each", self.number(p)))));
        self.w.kind = Some(a.kind.clone());
        let per = match per { Some(p) => Some(self.told_var(&format!("{} for one {}", show(&a.kind, true), show(&kb, false)), &p)?), None => None };
        let i = self.pack(a, Q { v: count, kind: kb }, per)?;
        self.w.packs[i].count_known = counted;
        Ok(())
    }
    pub fn fill(&mut self, who: Option<Np>, boxes: Option<Np>, goods: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.who(who.as_ref())?;
        let Some(b) = boxes else { return no("what is filled was not said") };
        if b.amt != Amt::Ask || b.noun.is_empty() || b.more != 0 || !t.plain() { return no("what is filled was not understood") }
        let g = match goods.or_else(|| Self::take(pps, "from")) { Some(g) if g.amt != Amt::No => Some(self.qty(&g)?), Some(g) => { if g.own.is_some() || !g.marks.is_empty() { return no("what it is filled with was not understood") } None } None => None };
        self.silent(pps, t)?;
        // "250 ml glasses"
        let q = self.qty(&b)?;
        if let Some((x, u)) = &b.size { self.rate(Kind::default(), q.kind.clone(), Val::of(x * &u.size, u.dims.clone()))? }
        let v = self.boxes(&q.kind, g, false)?;
        self.w.note(format!("the question: how many {} are filled", show(&q.kind, true)));
        self.equal(&q.v, &v)
    }
    pub fn sold(&mut self, goods: Option<Np>, packs: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let (Some(g), Some(p)) = (goods, packs) else { return no("how they are sold was not said") };
        let them = ["it", "they"].contains(&g.pron.as_str());
        if g.amt != Amt::No || !g.pron.is_empty() && !them || !g.name.is_empty() || p.amt != Amt::No || !t.plain() || self.c.wh != Wh::No { return no("how they are sold was not understood") }
        let k = if them { self.w.kind.clone().ok_or(Why::No("what is sold was not said".into()))? } else { self.kind(&g)? };
        let Some(o) = &p.of else { return no("how many are in one was not said") };
        let v = match &o.amt { Amt::Num(x) => Val::num(x.clone()), Amt::Unit(x, u) => Val::of(x * &u.size, u.dims.clone()), _ => return no("how many are in one was not said") };
        let kb = self.kind(&Np { of: None, ..p.clone() })?;
        // "packs of 6 at 3 euros a pack"
        for q in std::mem::take(pps) {
            if q.prep != "at" && q.prep != "for" { pps.push(q); continue }
            match &q.np.per { Per::Of(x) if self.kind(x).ok().as_ref() == Some(&kb) => {} Per::Each => {} _ => return no("what the price is for was not understood") }
            let q = self.qty(&Np { per: Per::No, ..q.np })?;
            if q.v.dims != dim("money") { return no("a price is an amount of money") }
            let c = self.worth_of(&Q { v: Val::num(int(1)), kind: kb.clone() })?;
            self.equal(&c, &q.v)?
        }
        self.silent(pps, t)?;
        self.w.kind = Some(k.clone());
        self.rate(k, kb, v)?;
        self.w.rates.last_mut().unwrap().sold = true;
        Ok(())
    }
}
