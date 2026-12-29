//! Averages, shares in percent, what something is made of, and mixtures in a ratio.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::dim;
use crate::world::*;
use quod_num::Rat;

/// "7, 9 and 8 points", "18, 21 and 22 degrees": numbers of one kind, one after the other
fn row(n: &Np) -> bool {
    let plain = |x: &Np| matches!(x.amt, Amt::Num(_) | Amt::Unit(..)) && x.more == 0 && x.per == Per::No && x.of.is_none() && x.post.is_empty() && x.rel.is_empty() && x.det.is_empty();
    n.and.len() > 1 && n.and.iter().all(|x| plain(x) && x.noun == n.and[0].noun && x.marks == n.and[0].marks) && (n.and[0].noun.is_empty() || !n.and[0].noun.is_empty())
}
impl Reader<'_> {
    pub fn asked_unit(&self) -> Option<crate::words::Unit> {
        self.c.objs.iter().chain(&self.c.subj).find_map(|o| if let Amt::AskUnit(u) = &o.amt { Some(u.clone()) } else { None })
    }
    /// A row of numbers. "in three games" says how many there are, and has to be right. False: this is no row
    pub fn rows(&mut self, o: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        if !row(o) || self.c.wh != Wh::No { return Ok(false) }
        if self.c.not { return no("what \"not\" changes here was not understood") }
        let n = int(o.and.len() as i64);
        if let Some(i) = pps.iter().position(|p| matches!(&p.np.amt, Amt::Num(x) | Amt::Unit(x, _) if has("in on over at", &p.prep) && *x == n) && p.np.of.is_none()) { pps.remove(i); self.w.heard.push(n.clone()); t.tags.push("row".into()) }
        let Amt::Unit(_, u) = &o.and[0].amt else { return Ok(false) };
        if u.dims == dim("money") { return Ok(false) }
        self.silent(pps, t)?;
        let mut v = vec![];
        for x in &o.and { let q = self.qty(&Np { noun: String::new(), ..x.clone() })?; if q.v.dims != u.dims { return no("these do not measure the same") } v.push(q.v) }
        for x in &v { self.w.told.retain(|y| y != x) }
        self.w.note(format!("a row of numbers: {}", v.iter().map(|x| self.number(x)).collect::<Vec<_>>().join(", ")));
        for x in v {
            let x = self.told_var("one of the numbers", &x)?;
            self.w.flows.push(Flow { event: "row".into(), verb: self.c.verb.clone(), who: self.subject.clone(), slots: vec![("goods".into(), x, Kind { noun: o.noun.clone(), marks: vec![] })], tags: vec!["row".into()], habit: false, to: vec![], clock: None });
        }
        Ok(true)
    }
    /// The amounts an average is taken of
    fn all_of(&self, who: &[usize], k: Option<&Kind>, verb: Option<&str>) -> Vec<(Val, Kind, Vec<String>)> {
        self.w.flows.iter().filter(|f| !f.habit && f.event != "tender" && verb.is_none_or(|v| f.verb == v) && (who.is_empty() || f.who == who)).flat_map(|f| f.slots.iter().filter(|s| s.0 == "goods" && k.is_none_or(|k| self.covers(k, &s.2))).map(|s| (s.1.clone(), s.2.clone(), f.tags.clone()))).collect()
    }
    /// Each of them has to stand for one day or one game: a row, or a time that is said with each
    fn mean_row(&mut self, v: Vec<(Val, Kind, Vec<String>)>) -> R<()> {
        if v.len() < 2 { return open("of which numbers the average is taken was not said") }
        let row = v.iter().all(|x| x.2.iter().any(|t| t == "row"));
        let apart = v.iter().enumerate().all(|(i, x)| x.2.iter().any(|t| self.b.flag(t, "when") || self.says(t, "when")) && v[..i].iter().all(|y| y.2 != x.2));
        if !row && !apart || v.iter().any(|x| x.1 != v[0].1 || x.0.dims != v[0].0.dims) { return no("of which numbers the average is taken is open") }
        let s = self.sum(&v.iter().map(|x| x.0.clone()).collect::<Vec<_>>())?;
        let n = v.len() as i64;
        self.w.note(format!("the question: the average, all together divided by {n}"));
        let u = self.asked_unit();
        self.ask(s.times(&Rat::frac(1, n)), u, Form::Mean, &v[0].1.noun);
        Ok(())
    }
    /// A question with "on average". False: the usual reading is right, because a rate is an average
    pub fn mean_asked(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        t.mean = false;
        if c.wh != Wh::Amount { return if t.per.is_some() { Ok(false) } else { no("an average that is told was not understood") } }
        let Some(o) = c.objs.iter().chain(&c.subj).find(|o| asks(o)).cloned() else { return no("this average was not understood") };
        if o.more != 0 { return no("this average was not understood") }
        let s = c.subj.clone().filter(|s| !asks(s));
        if self.b.frames_of(&c.senses, "weigh") {
            // "Four rowers weigh 300 kg together": all of them, divided by how many they are
            let e = self.who(s.as_ref())?;
            self.silent(pps, t)?;
            let [e] = e.as_slice() else { return no("this average was not understood") };
            let k = Kind { noun: self.w.ents[*e].noun.clone(), marks: self.w.ents[*e].marks.clone() };
            let (Some(i), Some(n)) = (self.w.line(&Key::Attr { of: *e, what: "weight".into() }), self.count(&k)) else { return open("what they weigh together, or how many they are, was not said") };
            let (all, unit) = (self.level(i, false), self.asked_unit());
            let v = self.unknown("the average", &all.dims);
            self.equal(&v.mul(&n), &all)?;
            self.w.note("the question: all together divided by how many they are".into());
            self.ask(v, unit, Form::Mean, "");
            return Ok(true);
        }
        let that = c.verb == "be" && s.as_ref().is_some_and(|s| s.pron == "that");
        let who = if that { vec![] } else { let w = self.who(s.as_ref())?; if w.is_empty() { return no("whose average this is was not said") } w };
        let k = if o.noun.is_empty() { None } else { Some(self.kind(&o)?) };
        let v = self.all_of(&who, k.as_ref(), (!that).then_some(c.verb.as_str()));
        if v.len() < 2 && !that { return Ok(false) }
        self.silent(pps, t)?;
        self.mean_row(v)?;
        Ok(true)
    }
    /// "What was her average", "what is their average height"
    pub fn mean_noun(&mut self, s: &Np, o: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        if !asks(o) || o.more != 0 || o.per != Per::No || !t.plain() { return no("an average that is told was not understood") }
        for p in pps.iter() { if !(p.prep == "for" && p.np.marks.iter().any(|m| m == "whole")) && number_in(&p.np) { return no("which average is asked was not understood") } }
        self.silent(pps, t)?;
        let what = self.b.fact(&s.noun, "attr");
        let own = match s.own.clone().or(s.of.clone()) { Some(x) => self.owner(&x)?, None => vec![] };
        if what.as_deref() == Some("speed") {
            // All the way divided by all the time
            let all: Vec<Flow> = self.w.flows.iter().filter(|f| f.event == "go" && (own.is_empty() || f.who == own)).cloned().collect();
            if all.is_empty() || all.iter().any(|f| f.who != all[0].who) { return open("the way and the time were not both said") }
            let (d, x) = (self.sum(&all.iter().map(|f| f.slots[0].1.clone()).collect::<Vec<_>>())?, self.sum(&all.iter().map(|f| f.slots[1].1.clone()).collect::<Vec<_>>())?);
            let v = self.ratio(&d, &x)?;
            self.w.note("the question: the whole way divided by the whole time".into());
            let u = self.w.units.iter().find(|u| u.name == "mile").map_or("km/h", |_| "mph");
            self.ask(v, self.b.unit(u).first().cloned(), Form::Number, "");
            return Ok(());
        }
        if let Some(w) = what {
            let told: Vec<(Val, Kind, Vec<String>)> = self.all_of(&[], Some(&Kind { noun: w.clone(), marks: vec![] }), Some("be"));
            if !told.is_empty() { return self.mean_row(told) }
            let v: Vec<Val> = self.w.lines.iter().filter(|l| matches!(&l.key, Key::Attr { of, what } if *what == w && (own.is_empty() || own.contains(of))) && l.lv.len() == 1).map(|l| l.lv[0].clone()).collect();
            if v.len() < 2 { return open("the numbers for this average were not said") }
            if !own.is_empty() && v.len() != own.len() { return open("not all of these numbers were said") }
            return self.mean_row(v.into_iter().map(|v| (v, Kind::default(), vec!["row".into()])).collect());
        }
        let v = self.all_of(&own, None, None);
        // "What was his average score?"
        let score = ["score", "result", "mark", "grade"].contains(&s.noun.as_str()) && v.iter().all(|x| x.1.marks.is_empty() && (x.1.noun == "point" || x.1.noun == s.noun));
        if !self.b.flag(&s.noun, "mean") && !score { return no("which average is asked was not understood") }
        self.mean_row(v)
    }
    // ---------------------------------------------------------------- percent
    /// The one amount of money the story tells
    fn base(&mut self) -> R<Val> {
        if let Some(b) = self.w.bill.clone() { return Ok(b) }
        let mut v: Vec<Val> = self.prices().iter().map(|i| self.level(*i, false)).collect();
        for l in &self.w.lines { if let Key::Stock { kind, .. } = &l.key { if kind.noun == "money" { v.push(l.now().clone()) } } }
        match v.as_slice() { [v] => Ok(v.clone()), [] => open("a share of what was not said"), _ => no("a share of which amount is open") }
    }
    /// "19% tax", "a 15 percent tip": comes on top. "20 percent off": comes down
    pub fn on_top(&mut self, n: &Np) -> R<()> {
        // "a discount of 20 percent"
        if let (Amt::No, Some(o)) = (&n.amt, &n.of) { if matches!(o.amt, Amt::Part(_)) && o.noun.is_empty() && o.of.is_none() { return self.on_top(&Np { of: None, amt: o.amt.clone(), ..n.clone() }) } }
        let Amt::Part(r) = &n.amt else { return no("how much comes on top was not said") };
        if n.of.is_some() || n.more != 0 || !self.w.extra.is_empty() { return no("how much comes on top was not understood") }
        let up = self.b.flag(&n.noun, "extra");
        if !up && !self.b.flag(&n.noun, "cut") { return no("a share of what?") }
        self.w.note(format!("{}: {} percent {}", n.noun, crate::say::number(&(r * &int(100))), if up { "on top" } else { "less" }));
        self.w.extra.push((n.noun.clone(), r.clone(), up));
        Ok(())
    }
    /// "How much is the tip", "how much is the discount"
    pub fn extra_asked(&mut self, noun: &str, o: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        if !asks(o) || o.more != 0 || !t.plain() { return no(format!("what the {noun} is was not understood")) }
        self.silent(pps, t)?;
        let Some((_, r, up)) = self.w.extra.iter().find(|x| x.0 == noun).cloned() else { return open(format!("how large the {noun} is was not said")) };
        // "Sara buys 4 books and gets 25% off": the discount on all four
        let base = if self.w.bill.is_none() && self.w.flows.iter().any(|f| f.event == "buy" && !f.habit) {
            // What is paid is what remains after the discount
            let all = &int(1) + &(&r * &int(if up { 1 } else { -1 }));
            if all.is_zero() { return open("the amount before was not said") }
            self.bill(None)?.times(&all.recip())
        } else { self.base()? };
        let v = base.times(&r);
        let u = self.asked_unit();
        self.w.note(format!("the question: the {noun}, that share of the amount"));
        self.ask(v, u, Form::Number, "");
        Ok(())
    }
    /// The amount with what comes on top, or with what is taken off
    pub fn with_extra(&mut self, v: Val) -> Val {
        match self.w.extra.as_slice() { [(_, r, up)] => { let r = &int(1) + &(r * &int(if *up { 1 } else { -1 })); v.times(&r) } _ => v }
    }
    /// "It is 25 percent off", "today there is 20 percent off"
    pub fn cheaper(&mut self, s: Option<&Np>, n: &Np, up: bool, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let Amt::Part(r) = &n.amt else { return no("how much is taken off was not understood") };
        if self.c.wh != Wh::No || self.c.not || !t.plain() || n.of.is_some() || n.more != 0 { return no("how much is taken off was not understood") }
        // "25 percent off on shoes": then the coat costs what it did
        for p in pps.iter().filter(|p| p.np.amt == Amt::No && ["on", "for", "of", "with"].contains(&p.prep.as_str())) {
            let k = self.kind(&p.np)?;
            if !self.prices().iter().any(|i| matches!(&self.w.lines[*i].key, Key::Price { kind, .. } if self.covers(&k, kind))) && !matches!(p.np.noun.as_str(), "price" | "it") { return no(format!("what the discount for \"{}\" changes was not understood", p.np.noun)) }
        }
        self.silent(pps, t)?;
        let all: Vec<usize> = match s {
            Some(s) if s.pron.is_empty() => { let k = self.kind(s)?; self.prices().into_iter().filter(|i| matches!(&self.w.lines[*i].key, Key::Price { kind, .. } if self.covers(&k, kind) || self.covers(kind, &k))).collect() }
            _ => self.prices(),
        };
        let i = match all.as_slice() { [i] => *i, [] => return open("the price before was not said"), _ => return no("of which price this is taken off is open") };
        if self.w.flows.iter().any(|f| f.event == "buy" && !f.habit) { return no("whether that was bought at the old price or at the new one is open") }
        let share = if up { &int(1) + r } else { &int(1) - r };
        let p = self.phase(i, t, true)?;
        let name = self.line_name(i);
        self.w.note(format!("the {name} {} by {} percent of what it was", if up { "rises" } else { "falls" }, crate::say::number(&(r * &int(100)))));
        self.step(i, p, &t.tags, |_, v, back| Ok(v.times(&if back { share.recip() } else { share })))?;
        if p == crate::order::Phase::After { self.w.lines[i].past = self.w.past }
        Ok(())
    }
    /// "By how many percent did it grow": the change, divided by what was there before
    pub fn by_percent(&mut self, s: Option<&Np>, up: bool, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        if !t.plain() { return no("what is asked about the change was not understood") }
        self.silent(pps, t)?;
        let price = s.is_some_and(|s| self.b.flag(&s.noun, "price"));
        let two: Vec<(Val, Val)> = self.w.lines.iter().filter(|l| l.lv.len() == 2 && l.told[0] && (l.told[1] || l.lv[1].p.constant().is_some()) && (!price || matches!(l.key, Key::Price { .. }))).map(|l| (l.lv[0].clone(), l.lv[1].clone())).collect();
        let [(a, b)] = two.as_slice() else { return open("the amount before and the amount after were not both said") };
        let d = self.plus(b, a, -1)?.times(&int(if up { 1 } else { -1 }));
        let v = self.ratio(&d, a)?;
        self.w.note("the question: the change as a share of what was there before".into());
        self.ask(v, None, Form::Percent, "");
        Ok(())
    }
    // ---------------------------------------------------------------- what is in it
    /// "Yoghurt has 3% fat", "a nut mix is one third almonds"
    pub fn made_of(&mut self, s: &Np, o: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let Amt::Part(r) = &o.amt else { return no("how much of it that is was not said") };
        if self.c.wh != Wh::No || self.c.not || !t.plain() || t.joint || o.noun.is_empty() || o.more != 0 || s.amt != Amt::No || !s.name.is_empty() || self.b.person(&s.noun) || *r > int(1) { return no("what this is made of was not understood") }
        if self.b.flag(&o.noun, "extra") || self.b.flag(&o.noun, "cut") { return no("what this share is taken of was not understood") }
        self.silent(pps, t)?;
        self.extent(s)?;
        let k = self.kind(&Np { amt: Amt::No, ..o.clone() })?;
        if self.w.mix.iter().any(|m| m.0 == k) { return no("two mixtures were not understood") }
        self.w.note(format!("{} of it is {}", if let Some(x) = percent(r) { x } else { r.to_string() }, show(&k, false)));
        self.w.mix.push((k, r.clone()));
        Ok(())
    }
    /// "A bar of 300 g", "a 200 g pot": how much of it there is
    fn extent(&mut self, s: &Np) -> R<()> {
        for x in [Some(s), s.of.as_deref()].into_iter().flatten() {
            if let Some((n, u)) = &x.size { self.w.told.push(Val::of(n * &u.size, u.dims.clone())) }
            if let Amt::Unit(n, u) = &x.amt { self.w.told.push(Val::of(n * &u.size, u.dims.clone())) }
        }
        Ok(())
    }
    /// How much of one part is in it: the share of the one amount that was told
    pub fn part_asked(&mut self, k: &Kind, n: &[&Np]) -> R<Option<Val>> {
        let Some((_, r)) = self.w.mix.iter().find(|m| m.0 == *k).cloned() else { return Ok(None) };
        if n.iter().any(|x| matches!(&x.amt, Amt::Num(k) if !k.is_one())) { return no("how much there is in so many of them was not understood") }
        for x in n { self.extent(x)? }
        let mut v: Vec<Val> = self.w.told.iter().filter(|v| v.dims == dim("mass") || v.dims == dim("vol")).cloned().collect();
        v.dedup();
        match v.as_slice() { [v] => { let v = self.told_var("the whole amount", v)?; self.w.note(format!("the question: {} of {} is {}", percent(&r).unwrap_or(r.to_string()), self.number(&v), show(k, false))); Ok(Some(v.times(&r))) } [] => open("how much there is in all was not said"), _ => no("of which amount this is a share is open") }
    }
    /// Clauses that tell a share or a ratio, or ask for one of the parts, whatever the verb is
    pub fn share_or_ratio(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let all: Vec<&Np> = c.objs.iter().chain(&c.subj).collect();
        if c.wh == Wh::Amount {
            let Some(o) = all.iter().find(|o| asks(o)) else { return Ok(false) };
            let k = if o.noun.is_empty() { o.of.as_deref().filter(|x| x.amt == Amt::No && x.of.is_none()).map(|x| self.kind(x)) } else { Some(self.kind(&Np { amt: Amt::No, ..(**o).clone() })) };
            let Some(Ok(k)) = k else { return Ok(false) };
            if !self.w.mix.iter().any(|x| x.0 == k) && !self.w.ratio.iter().any(|x| x.0 == k) { return Ok(false) }
            if o.more != 0 || o.per != Per::No || c.not || !t.plain() || t.left || t.first || c.adj.is_some() || all.iter().any(|x| !asks(x) && number_in(x)) { return no("what is asked about the mixture was not understood") }
            // "in a 750 g bag", "in 15 kg of the dry mix"
            let mut places = vec![];
            pps.retain(|p| { let sized = ["in", "for"].contains(&p.prep.as_str()) && number_in(&p.np); if sized { places.push(p.np.clone()) } !sized });
            self.silent(pps, t)?;
            let v = match self.part_asked(&k, &places.iter().collect::<Vec<_>>())? {
                Some(v) => v,
                None => {
                    for p in &places {
                        // "for 15 litres of yellow", when that is one of the parts
                        if let Some(o) = p.of.as_deref().filter(|o| o.amt == Amt::No && matches!(p.amt, Amt::Unit(..))) {
                            let part = self.kind(o)?;
                            if part == k { return no("what this amount is of was not understood") }
                            if self.w.ratio.iter().any(|x| x.0 == part) { let q = self.qty(p)?; self.there(&q)?; continue }
                        }
                        let mix = p.of.as_deref().filter(|o| o.amt == Amt::No && !self.w.ratio.iter().any(|x| x.0.noun == o.noun || x.0.marks.contains(&o.noun)));
                        let (Amt::Unit(..), Some(_)) = (&p.amt, mix) else { return no("what this amount is of was not understood") };
                        let q = self.qty(&Np { of: None, ..p.clone() })?;
                        let k = Kind { noun: "mixture".into(), marks: vec![] };
                        self.there(&Q { v: q.v, kind: k })?;
                    }
                    match self.ratio_asked(&k)? { Some(v) => v, None => return Ok(false) }
                }
            };
            let q = self.qty(&Np { amt: o.amt.clone(), of: None, ..(**o).clone() }).or_else(|_| no("what is asked about the mixture was not understood"));
            let u = self.asked_unit();
            if let Ok(q) = &q { if q.v.dims != v.dims { self.w.asks.clear() } else { self.asked = true; return self.equal(&q.v, &v).map(|_| true) } }
            self.w.asks.clear();
            self.ask(v, u, Form::Number, &k.noun);
            return Ok(true);
        }
        if c.wh != Wh::No { return Ok(false) }
        // "1 part syrup and 3 parts water"
        let parts = |n: &&Np| n.and.len() > 1 && n.and.iter().all(|x| x.ratio.len() == 1);
        let from = pps.iter().position(|p| parts(&&p.np));
        let list = all.iter().copied().find(parts).cloned().or_else(|| from.map(|i| pps.remove(i).np));
        if let Some(l) = list {
            if c.not || !t.plain() { return no("this ratio was not understood") }
            self.silent(pps, t)?;
            let r: Vec<Rat> = l.and.iter().map(|x| x.ratio[0].clone()).collect();
            self.in_ratio(&l.and.iter().map(|x| Np { ratio: vec![], ..x.clone() }).collect::<Vec<_>>(), &r)?;
            return Ok(true);
        }
        // "one part cleaner to 24 parts water"
        if let (Some(a), Some(i)) = (all.iter().find(|n| n.ratio.len() == 1), pps.iter().position(|p| p.prep == "to" && p.np.ratio.len() == 1)) {
            let b = pps.remove(i).np;
            self.silent(pps, t)?;
            self.in_ratio(&[Np { ratio: vec![], ..(**a).clone() }, Np { ratio: vec![], ..b.clone() }], &[a.ratio[0].clone(), b.ratio[0].clone()])?;
            return Ok(true);
        }
        // "in the ratio 3 to 2"
        if let Some(i) = pps.iter().position(|p| p.prep == "in" && p.np.noun == "ratio") {
            let r = pps.remove(i).np.ratio;
            let Some(l) = all.iter().find(|n| n.and.len() > 1) else { return no("what this ratio is of was not understood") };
            // "Ali and Bea share 30 dollars in the ratio 2 to 3"
            if let ([o], Some(s), true) = (c.objs.as_slice(), &c.subj, ["share", "divide", "split"].contains(&c.verb.as_str())) {
                if s.and.len() != r.len() || !matches!(o.amt, Amt::Unit(..) | Amt::Num(_)) || o.of.is_some() || o.more != 0 || o.and.len() > 1 || c.not || !t.plain() || !c.modal.is_empty() || !self.w.flows.is_empty() || r.iter().any(|x| x.is_zero() || x.is_neg()) { return no("what is shared in this ratio was not understood") }
                let w = self.who(Some(s))?;
                self.silent(pps, t)?;
                if w.len() != r.len() { return no("who shares this was not understood") }
                let q = self.qty(o)?;
                let v = self.told_var("what is shared", &q.v)?;
                let sum = r.iter().fold(int(0), |s, x| &s + x);
                for (e, x) in w.iter().zip(&r) {
                    self.w.heard.push(x.clone());
                    self.w.note(format!("{} gets {} of {} parts", self.call(*e), x, sum));
                    let part = v.times(&(x / &sum));
                    let y = self.unknown(&format!("the part of {}", self.call(*e)), &part.dims);
                    self.equal(&y, &part)?;
                    self.w.flows.push(Flow { event: "gain".into(), verb: "get".into(), who: vec![*e], slots: vec![("goods".into(), y, q.kind.clone())], tags: vec![], habit: false, to: vec![], clock: None });
                }
                self.w.kind = Some(q.kind);
                return Ok(true);
            }
            if c.not || !t.plain() { return no("this ratio was not understood") }
            self.silent(pps, t)?;
            self.in_ratio(&l.and, &r)?;
            return Ok(true);
        }
        // "We leave a 15 percent tip", "he gets a discount of 10 percent"
        let share = |n: &Np| self.b.flag(&n.noun, "extra") || self.b.flag(&n.noun, "cut");
        let told = |n: &Np| matches!(n.amt, Amt::Part(_)) && n.of.is_none() || n.amt == Amt::No && n.of.as_ref().is_some_and(|o| matches!(o.amt, Amt::Part(_)));
        // "She gets a discount of 60 dollars": so much less
        if let ([o], true) = (c.objs.as_slice(), ["get", "receive", "have"].contains(&c.verb.as_str())) {
            let less = [Some(o), o.of.as_deref()].into_iter().flatten().find(|n| matches!(&n.amt, Amt::Unit(_, u) if u.dims == dim("money")) && n.more == 0 && n.per == Per::No && n.post.is_empty()).cloned();
            if let (true, Some(n)) = (self.b.flag(&o.noun, "cut") && o.post.is_empty() && o.marks.is_empty() && o.more == 0, less) {
                if c.not || !t.plain() || t.each || t.joint || !c.modal.is_empty() || !self.w.extra.is_empty() || !self.w.wants.is_empty() || self.w.bill.is_some() || c.subj.as_ref().is_some_and(|s| number_in(s) || s.of.is_some()) || pps.iter().any(|p| number_in(&p.np)) { return no("what this discount changes was not understood") }
                self.who(c.subj.as_ref())?;
                self.silent(pps, t)?;
                let q = self.qty(&Np { of: None, noun: String::new(), marks: vec![], ..n })?;
                let v = self.told_var("the discount", &q.v)?;
                self.w.note(format!("{} less has to be paid", self.number(&q.v)));
                let prices = self.prices();
                let buys: Vec<usize> = (0..self.w.flows.len()).filter(|i| self.w.flows[*i].event == "buy").collect();
                match (prices.as_slice(), buys.as_slice()) {
                    ([i], []) if self.w.flows.is_empty() => self.change(*i, &v, false, t)?,
                    (_, [f]) if self.w.flows.len() == 1 && self.w.flows[*f].who == self.subject => {
                        let Some(k) = self.w.flows[*f].slots.iter().position(|s| s.0 == "bill") else { return no("what this discount is on was not understood") };
                        let old = self.w.flows[*f].slots[k].1.clone();
                        let new = self.unknown("the bill less the discount", &old.dims);
                        let s = self.plus(&new, &v, 1)?;
                        self.equal(&s, &old)?;
                        self.w.flows[*f].slots[k].1 = new;
                    }
                    _ => return no("what this discount is on was not understood"),
                }
                return Ok(true);
            }
        }
        if let ([o], true) = (c.objs.as_slice(), ["leave", "give", "pay", "add", "get", "have", "receive", "offer", "charge"].contains(&c.verb.as_str())) {
            if share(o) && told(o) {
                if c.not || !t.plain() || !["", "want", "must", "will"].contains(&c.modal.as_str()) || c.subj.as_ref().is_some_and(|s| number_in(s) || s.of.is_some()) { return no("who gets this share was not understood") }
                if pps.iter().any(|p| number_in(&p.np)) { return no("what this share is of was not understood") }
                let s = c.subj.clone();
                self.silent(pps, t)?;
                if s.as_ref().is_some_and(|s| s.pron != "it" && s.pron != "there") { self.who(s.as_ref())?; }
                self.on_top(&o.clone())?;
                return Ok(true);
            }
        }
        Ok(false)
    }
    // ---------------------------------------------------------------- ratios
    /// "1 part syrup and 3 parts water", "boys and girls in the ratio 3 to 4"
    pub fn in_ratio(&mut self, kinds: &[Np], r: &[Rat]) -> R<()> {
        if kinds.len() != r.len() || r.len() < 2 || !self.w.ratio.is_empty() || r.iter().any(|x| x.is_zero() || x.is_neg()) { return no("what this ratio is of was not understood") }
        for (n, x) in kinds.iter().zip(r) {
            if n.noun.is_empty() || number_in(&Np { ratio: vec![], ..n.clone() }) { return no("what this ratio is of was not understood") }
            let k = self.kind(n)?;
            self.w.ratio.push((k, x.clone()));
        }
        let s = self.w.ratio.iter().map(|x| format!("{} {}", x.1, show(&x.0, true))).collect::<Vec<_>>().join(" : ");
        self.w.note(format!("the ratio is {s}"));
        Ok(())
    }
    /// How much of one part: from the amount of another part, or from all together
    pub fn ratio_asked(&mut self, k: &Kind) -> R<Option<Val>> {
        let Some((_, mine)) = self.w.ratio.iter().find(|x| x.0 == *k).cloned() else { return Ok(None) };
        let mut told: Vec<(Rat, Val, Kind)> = vec![];
        let sum = self.w.ratio.iter().fold(int(0), |s, x| &s + &x.1);
        for l in &self.w.lines {
            let Key::Stock { kind, .. } = &l.key else { continue };
            if !l.told.contains(&true) { continue }
            let part = self.w.ratio.iter().find(|x| x.0 == *kind).map(|x| x.1.clone());
            // All of them: children, when the ratio is of boys and girls; a mix, when it is of what is in it
            let all = self.w.ratio.iter().all(|x| self.b.is_a(&x.0.noun, &kind.noun) && x.0.noun != kind.noun) || ["mix", "mixture"].contains(&kind.noun.as_str());
            if let Some(r) = part.or(all.then(|| sum.clone())) { told.push((r, l.now().clone(), kind.clone())) }
        }
        match told.as_slice() {
            [(r, v, _)] => { self.w.note(format!("the question: {} parts, when {} are {} parts", mine, self.number(v), r)); Ok(Some(v.times(&(&mine / r)))) }
            [] => open("how much there is of one part, or of all, was not said"),
            _ => no("from which amount the ratio starts is open"),
        }
    }
}
fn percent(r: &Rat) -> Option<String> {
    let p = r * &int(100);
    p.is_int().then(|| format!("{p} percent"))
}
