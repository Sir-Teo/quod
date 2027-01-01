//! What takes time: ways, work, and things that begin, last and end.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::events::events;
use crate::solve::Whole;
use crate::words::{dim, join, Dims};
use crate::world::*;

fn time(v: &Val) -> bool {
    v.dims == dim("time")
}
/// The work that was spoken of before
fn same_work(r: &Reader, g: &Np) -> bool {
    r.w.job.as_ref().is_some_and(|j| g.pron == "it" || g.noun == j.1.noun)
}
fn times_one(d: &Np) -> bool {
    d.more == 0
}
impl Reader<'_> {
    fn trips(&self, w: &[usize]) -> Vec<Flow> {
        self.w.flows.iter().filter(|f| f.event == "go" && f.who == w).cloned().collect()
    }
    /// Way = speed * time
    pub fn go(&mut self, who: Option<Np>, way: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let fast = join(&dim("len"), &dim("time"), -1);
        let mut way = way;
        let mut speed = None;
        // "drives 2 hours at 60 km/h"
        if let Some(Amt::Unit(x, u)) = way.as_ref().filter(|n| n.per == Per::No && n.more == 0 && n.noun.is_empty() && n.of.is_none()).map(|n| n.amt.clone()) { if u.dims == dim("time") && t.dur.is_none() && c.wh == Wh::No { self.w.heard.push(x.clone()); t.dur = Some(Val::of(&x * &u.size, u.dims)); way = None } }
        if matches!(way.as_ref().map(|n| &n.amt), Some(Amt::Unit(_, u)) if u.dims == fast) { speed = way.take() }
        if speed.is_none() { if let Some(i) = pps.iter().position(|p| p.prep == "at" && p.np.amt != Amt::No) { speed = Some(pps.remove(i).np) } }
        // "14 km on Saturday and twice as far on Sunday"
        if let (Some(a), None, Wh::No) = (&c.adj, &way, c.wh) { if let ("far", Deg::As, Some(n), Amt::No) = (a.word.as_str(), a.deg, &a.times, &a.by) {
            if a.than.is_some() || !c.modal.is_empty() || !t.plain() || t.joint || t.each || !pps.iter().all(|p| p.np.amt == Amt::No) { return no("how this is compared was not understood") }
            let w = self.who(who.as_ref())?;
            let all: Vec<Flow> = self.w.flows.iter().filter(|f| f.event == "go" && !f.habit).cloned().collect();
            let [f] = all.as_slice() else { return no("than which way this is further is open") };
            if f.who == w && (t.tags.is_empty() || f.tags == t.tags) || w.len() != 1 { return no("than which way this is further is open") }
            self.silent(pps, t)?;
            self.w.heard.push(n.clone());
            let d = f.slots[0].1.times(n);
            self.w.note(format!("{}: {} times that way", self.calls(&w), n));
            let x = self.unknown("the time", &dim("time"));
            self.w.flows.push(Flow { event: "go".into(), verb: c.verb.clone(), who: w, slots: vec![("way".into(), d, Kind::default()), ("time".into(), x, Kind::default())], tags: t.tags.clone(), habit: false, to: vec![], clock: None });
            return Ok(());
        } }
        // "6 km at noon"
        if c.wh == Wh::No && t.dur.is_none() && matches!(t.clock.as_slice(), [(p, ..)] if p == "at") && way.is_some() { self.w.heard.extend(t.clock.iter().map(|x| int(x.1))); t.tags.extend(t.clock.drain(..).map(|x| x.1.to_string())) }
        let ask = c.adj.as_ref();
        // "How much further did his sister cycle", "how many more kilometres did she run than he"
        let more = way.as_ref().filter(|n| asks(n) && n.more != 0 && n.per == Per::No && n.of.is_none()).map(|n| (n.more, n.than.as_deref().cloned(), n.amt.clone())).or(ask.filter(|a| a.word == "far" && a.deg == Deg::More && matches!(a.by, Amt::Ask | Amt::AskUnit(_)) && way.is_none()).map(|a| (1, a.than.as_deref().cloned(), a.by.clone())));
        if let Some((sign, than, by)) = more {
            let than = than.or_else(|| Self::take(pps, "than"));
            if !t.plain() || !t.tags.is_empty() || t.joint || t.each || !c.modal.is_empty() || c.not || speed.is_some() || matches!(&by, Amt::AskUnit(u) if u.dims != dim("len")) { return no("how this is compared was not understood") }
            let w = self.who(who.as_ref())?;
            self.silent(pps, t)?;
            let mut all: Vec<Vec<usize>> = vec![];
            for f in self.w.flows.iter().filter(|f| f.event == "go" && !f.habit) { if !all.contains(&f.who) { all.push(f.who.clone()) } }
            let other = match than { Some(n) => { if number_in(&n) { return no("how this is compared was not understood") } self.ents(&n)? } None => { all.retain(|x| *x != w); let [o] = all.as_slice() else { return open("further than who was not said") }; o.clone() } };
            if other == w || w.len() != 1 || self.w.flows.iter().any(|f| f.event == "go" && f.habit) { return no("how this is compared was not understood") }
            let mut v = vec![];
            for x in [&w, &other] {
                if self.trips(x).iter().any(|f| f.verb != c.verb && !["go", "travel"].contains(&c.verb.as_str())) { return open("which of these ways are meant was not said") }
                let d: Vec<Val> = self.trips(x).iter().map(|f| f.slots[0].1.clone()).collect();
                if d.is_empty() { return open("how far one of the two went was not said") }
                v.push(self.sum(&d)?);
            }
            let v = self.plus(&v[0], &v[1], -1)?.times(&int(sign.into()));
            self.w.note(format!("the question: how much further {} goes than {}", self.calls(&w), self.calls(&other)));
            self.ask(v, if let Amt::AskUnit(u) = by { Some(u) } else { None }, Form::Number, "");
            return Ok(());
        }
        if ask.is_some_and(|a| !matches!(a.by, Amt::Ask | Amt::AskUnit(_)) || a.deg != Deg::Plain) { return no("how this is compared was not understood") }
        if t.joint && c.wh == Wh::No || t.each || !t.clock.is_empty() || t.first || t.left || !matches!(c.modal.as_str(), "" | "will" | "can" | "would" | "could" | "must") || matches!(who.as_ref().map(|w| &w.amt), Some(Amt::Num(_) | Amt::Ask)) { return no("this journey was not understood") }
        let w = self.who(who.as_ref())?;
        let [me] = w.as_slice() else { return no("who goes was not said") };
        let mut per = t.per.clone();
        let mut dist = None;
        if let Some(n) = &way {
            let mut n = n.clone();
            if n.per != Per::No {
                match self.per_unit(&n.per)? { Some((x, d)) if d == dim("time") => per = Some(x), _ => return no("what this is for was not understood") }
                n.per = Per::No
            }
            if n.more != 0 { return no("how much further was not understood") }
            let q = self.qty(&n)?;
            if q.v.dims != dim("len") { return no("a way is measured in metres or miles") }
            dist = Some(if asks(&n) { q.v } else { self.told_var("the way", &q.v)? });
        }
        self.silent(pps, t)?;
        let i = self.attr(*me, "speed")?;
        let v = self.level(i, false);
        let name = self.calls(&w);
        if let Some(mut n) = speed {
            let p = self.per_unit(&n.per)?;
            n.per = Per::No;
            if asks(&n) || n.more != 0 { return no("the speed was not understood") }
            let q = self.qty(&n)?.v;
            let q = match p { Some((x, d)) => { let y = q.times(&x.recip()); Val { dims: join(&y.dims, &d, -1), ..y } } None => q };
            if q.dims != fast { return no("this is not a speed") }
            self.w.note(format!("{name}: speed {}", self.number(&q)));
            // Two speeds are two parts of a way
            if self.w.lines[i].told[0] { return no("two speeds of the same journey were not understood") }
            self.w.lines[i].told[0] = true;
            self.w.paces.push((w.clone(), int(60)));
            self.equal(&v, &q)?;
        }
        if let Some(p) = per {
            let (None, Some(d)) = (&t.dur, dist) else { return no("how far in that time was not said") };
            if self.asked && self.trips(&w).len() == 1 {
                // "How many kilometres did he walk a day"
                let f = self.trips(&w).remove(0);
                self.w.note(format!("the question: how far {name} goes in {}", crate::say::amount(&p, &dim("time"), None, "")));
                return self.equal(&d.mul(&f.slots[1].1), &f.slots[0].1.times(&p).mul(&Val::of(int(1), dim("time"))));
            }
            if self.asked || ask.is_some() || self.w.lines[i].told[0] { return no("how far in that time was not understood") }
            self.w.lines[i].told[0] = true;
            self.w.note(format!("{name}: {} in {}", self.number(&d), crate::say::amount(&p, &dim("time"), None, "")));
            self.w.paces.push((w.clone(), p.clone()));
            return self.equal(&v.mul(&Val::of(p, dim("time"))), &d);
        }
        // "Vera has to walk 9 km" is a way before her, and she has not gone it yet
        let far = |r: &Self| r.w.lengths_of();
        if c.modal == "must" {
            if ask.is_none() && !self.asked {
                let (Some(d), None, true) = (&dist, &t.dur, self.w.goal.is_none() && self.trips(&w).is_empty()) else { return no("which way is before somebody was not understood") };
                self.w.note(format!("{name} has to go {}", self.number(d)));
                self.w.goal = Some((w, d.clone()));
                return Ok(());
            }
            if ask.is_none_or(|a| a.word == "far") && t.dur.is_none() && (dist.is_none() || self.asked) {
                let trips = self.trips(&w);
                let all = match (&self.w.goal, far(self).as_slice()) { (Some((x, v)), _) if *x == w => v.clone(), (None, [v]) => v.clone(), _ => return open("how long the whole way is was not said") };
                let mut v = all;
                for f in &trips { v = self.plus(&v, &f.slots[0].1, -1)? }
                self.w.note(format!("the question: the whole way less what {name} has gone"));
                if let Some(d) = dist { return self.equal(&d, &v) }
                let unit = if let Some(Amt::AskUnit(u)) = ask.map(|a| &a.by) { Some(u.clone()) } else { None };
                self.ask(v, unit, Form::Number, "");
                return Ok(());
            }
            return no("what is asked about the way that is left was not understood");
        }
        let what = match ask { Some(a) => Some(self.b.sense(&a.word, "adj").and_then(|s| s.get("of").map(String::from)).unwrap_or_default()), None => None };
        let mut trips = self.trips(&w);
        let asking = self.asked || ask.is_some();
        if asking && t.tags.iter().any(|x| self.b.flag(x, "when") || self.says(x, "when")) && !trips.is_empty() {
            trips.retain(|f| t.tags.iter().all(|g| f.tags.contains(g)));
            if trips.is_empty() { return open("for this time or place nothing was said") }
            self.heeded.set(true);
        }
        // Ways without a time, and beside them a way for every day: how they belong together is open
        if asking && t.dur.is_some() && trips.iter().any(|f| f.slots[1].1.p.constant().is_none() && f.slots[1].1.p.vars().iter().all(|v| self.w.vars[*v].name == "the time")) { return open("which of these ways belong to that time was not said") }
        let sum = |r: &Self, k: usize| { if trips.len() > 1 { r.one_place(&[])? } let v: Vec<Val> = trips.iter().map(|f| f.slots[k].1.clone()).collect(); r.sum(&v) };
        match what.as_deref() {
            Some("speed") => {
                self.w.note(format!("the question: the speed of {name}"));
                let u = self.b.unit("km/h").first().cloned();
                let v = match (dist, &t.dur) {
                    (Some(d), Some(x)) => { self.equal(&v.mul(x), &d)?; v }
                    (None, None) if trips.len() == 1 => v,
                    _ => return open("the way and the time were not both said"),
                };
                self.ask(v, u, Form::Number, "");
                return Ok(());
            }
            Some("distance") => {
                if dist.is_some() { return no("the way is told and asked") }
                let d = match &t.dur { Some(d) => v.mul(&self.stretch(&w, d)?), None => { if trips.is_empty() { return open("for how long was not said") } sum(self, 0)? } };
                let unit = if let Some(Amt::AskUnit(u)) = ask.map(|a| &a.by) { Some(u.clone()) } else { None };
                self.w.note(format!("the question: how far {name} goes"));
                self.ask(d, unit, Form::Number, "");
                return Ok(());
            }
            Some("length") => {
                // "How long did he drive"
                let x = match dist { Some(d) => { let x = self.unknown("the time", &dim("time")); self.equal(&v.mul(&x), &d)?; x } None if !trips.is_empty() => sum(self, 1)?, None => return open("how far was not said") };
                self.ask(x, None, Form::Number, "");
                return Ok(());
            }
            Some(_) => return no("what is asked about the journey was not understood"),
            None => {}
        }
        let flow = |d: Val, x: Val, tags: &[String]| Flow { event: "go".into(), verb: c.verb.clone(), who: w.clone(), slots: vec![("way".into(), d, Kind::default()), ("time".into(), x, Kind::default())], tags: tags.to_vec(), habit: false, to: vec![], clock: None };
        match (dist, &t.dur) {
            (Some(d), Some(x)) => {
                if self.asked { self.w.note(format!("the question: how {name} goes in that time")); return self.assume(&v.mul(x), &d, "The speed stays the same.") }
                self.assume(&v.mul(x), &d, "The speed stays the same.")?;
                if let Some(x) = x.p.constant() { self.w.paces.push((w.clone(), x)) }
                self.w.note(format!("{name}: {} in {}", self.number(&d), self.number(x)));
                let f = flow(d, x.clone(), &t.tags);
                self.w.flows.push(f);
            }
            (Some(d), None) if self.asked => {
                let f: Vec<Val> = trips.iter().filter(|f| t.tags.iter().all(|g| f.tags.contains(g))).map(|f| f.slots[0].1.clone()).collect();
                if f.is_empty() { return open("how far was not said") }
                if f.len() > 1 { self.one_place(&t.tags)? }
                let s = self.sum(&f)?;
                self.w.note(format!("the question: how far {name} goes{}", if f.len() > 1 { " in all" } else { "" }));
                return self.equal(&d, &s);
            }
            (Some(d), None) => {
                let x = self.unknown("the time", &dim("time"));
                self.w.note(format!("{name}: {}", self.number(&d)));
                // Several ways need not have the same speed
                if trips.is_empty() && self.w.lines[i].told[0] { self.equal(&v.mul(&x), &d)? }
                let f = flow(d, x, &t.tags);
                self.w.flows.push(f);
            }
            (None, Some(x)) => {
                if self.asked { return open("how far was not said") }
                let x = &self.stretch(&w, x)?;
                let f = flow(v.mul(x), x.clone(), &t.tags);
                self.w.note(format!("{name}: {} on the way", self.number(x)));
                self.w.flows.push(f);
            }
            (None, None) => if c.wh != Wh::No { return no("what is asked about the journey was not understood") },
        }
        Ok(())
    }
    /// "Henry owes his sister 45 dollars", "how much does he still owe her"
    pub fn owes(&mut self, who: Option<Np>, mut objs: Vec<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let w = self.who(who.as_ref())?;
        let [me] = w.as_slice() else { return no("who owes this was not understood") };
        let to = if objs.len() == 2 { let i = if asks(&objs[0]) || matches!(objs[0].amt, Amt::Unit(..)) { 1 } else { 0 }; Some(objs.remove(i)) } else { Self::take(pps, "to") };
        let Some(o) = objs.pop() else { return no("what is owed was not said") };
        if !objs.is_empty() || !t.plain() || t.joint || t.each || t.first || c.not || !c.modal.is_empty() || o.more != 0 || o.per != Per::No || o.of.is_some() || c.adj.is_some() || t.dur.is_some() { return no("what is owed was not understood") }
        let e = match &to { Some(n) => { if number_in(n) { return no("to whom this is owed was not understood") } Some(self.thing(n)?) } None => None };
        self.silent(pps, t)?;
        self.subject = w.clone();
        let q = self.qty(&Np { noun: "money".into(), many: false, ..o.clone() })?;
        if q.v.dims != dim("money") { return no("what is owed is an amount of money") }
        if asks(&o) {
            let Some((x, y, v)) = self.w.debt.clone() else { return open("how much is owed was not said") };
            if x != *me || e.is_some() && y.is_some() && e != y { return open("how much is owed was not said") }
            // Whatever else went on with money can be a part of it
            if self.w.flows.iter().any(|f| f.verb != "pay back" && f.slots.iter().any(|s| s.1.dims == dim("money"))) { return no("whether this money pays the debt is open") }
            self.w.note(format!("the question: how much {} owes", self.call(*me)));
            return self.equal(&q.v, &v);
        }
        if self.w.debt.is_some() || c.wh != crate::grammar::Wh::No { return no("two debts were not understood") }
        let v = self.told_var("the debt", &q.v)?;
        self.w.note(format!("{} owes {}", self.call(*me), self.number(&q.v)));
        self.w.debt = Some((*me, e, v));
        Ok(())
    }
    /// "He pays back 18 dollars": his debt is less
    pub fn repays(&mut self, who: Option<Np>, mut objs: Vec<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let w = self.who(who.as_ref())?;
        let to = if objs.len() == 2 { let i = if matches!(objs[0].amt, Amt::Unit(..)) { 1 } else { 0 }; Some(objs.remove(i)) } else { Self::take(pps, "to") };
        let (Some(o), Some((x, y, v))) = (objs.pop(), self.w.debt.clone()) else { return no("what \"back\" changes was not understood") };
        if !objs.is_empty() || w != [x] || asks(&o) || c.wh != crate::grammar::Wh::No || !t.plain() || t.joint || t.each || t.first || t.dur.is_some() || t.per.is_some() || c.not || !c.modal.is_empty() || o.more != 0 || o.per != Per::No { return no("what is paid back was not understood") }
        if let Some(n) = &to { let e = self.thing(n)?; if y.is_some() && y != Some(e) { return no("who gets this money was not understood") } }
        self.silent(pps, t)?;
        // "He pays back a third of it"
        let q = match (&o.amt, &o.of) { (Amt::Part(r), Some(n)) if n.pron == "it" && o.noun.is_empty() => { self.w.heard.push(r.clone()); v.times(r) } (Amt::Unit(..), None) if self.w.lines.iter().all(|l| !matches!(&l.key, Key::Stock { kind, .. } if kind.noun == "money")) => self.qty(&o)?.v, _ => return no("what is paid back was not understood") };
        if q.dims != dim("money") { return no("what is paid back is an amount of money") }
        let q = self.told_var("what is paid back", &q)?;
        let rest = self.unknown("what is still owed", &q.dims);
        let s = self.plus(&rest, &q, 1)?;
        self.equal(&s, &v)?;
        self.w.note(format!("the debt is {} less", self.number(&q)));
        self.w.debt = Some((x, y, rest));
        self.w.flows.push(Flow { event: "repay".into(), verb: "pay back".into(), who: w, slots: vec![("goods".into(), q, Kind { noun: "money".into(), marks: vec![] })], tags: t.tags.clone(), habit: false, to: vec![], clock: None });
        Ok(())
    }
    /// Work: amount = rate of one * how many work * time
    pub fn work(&mut self, who: Option<Np>, goods: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let Some(mut g) = goods else { return no("what is done was not said") };
        let ask = asks(&g);
        if t.joint && !ask && t.dur.is_none() && !same_work(self, &g) || t.each || t.left || t.first || !t.clock.is_empty() || !matches!(c.modal.as_str(), "" | "can" | "will" | "would") && !(ask && c.modal == "must") || g.more != 0 && ask { return no("who does how much was not understood") }
        // "paint the fence", "dig a trench", "the same work": one job
        let same = g.pron == "it" || ["work", "job", "task"].contains(&g.noun.as_str()) || matches!(&self.w.job, Some(j) if g.det == "the" && g.noun == j.1.noun);
        let thing = !g.many && g.amt == Amt::No && g.per == Per::No && g.more == 0 && !g.noun.is_empty() && !self.b.flag(&g.noun, "mass") && !number_in(&g);
        if t.per.is_none() && (thing || same && !number_in(&g)) && (t.dur.is_some() || t.joint || same && self.w.job.is_some()) { return self.job(who, &g, same, pps, t) }
        let mut per = t.per.clone();
        let p = std::mem::take(&mut g.per);
        if p != Per::No { match self.per_unit(&p)? { Some((x, d)) if d == dim("time") => per = Some(x), _ => return no("what this amount is for was not understood") } }
        self.silent(pps, t)?;
        let Some(s) = who else {
            // "How many were delivered"
            if !ask || per.is_some() || !t.plain() || g.more != 0 { return no("who does this was not said") }
            let q = self.qty(&g)?;
            return self.did(&[], &q, t);
        };
        if s.amt == Amt::Ask && s.noun.is_empty() || s.more != 0 { return no("who does this was not said") }
        self.beside = Beside::Flow(c.verb.clone(), "do".into());
        self.days = t.tags.iter().filter(|x| self.b.flag(x, "when") || self.says(x, "when")).cloned().collect();
        // Several people together: only what they did can be added
        if s.pron == "they" || !s.and.is_empty() {
            let w = self.who(Some(&s))?;
            if !ask || per.is_some() || t.dur.is_some() { return no("who does how much was not understood") }
            let q = self.qty(&g)?;
            return self.did(&w, &q, t);
        }
        let (e, n) = self.workers(&s)?;
        self.subject = vec![e];
        let q = self.qty(&g)?;
        self.extras(&g, &q)?;
        if q.v.dims == dim("len") && self.b.frames_of(&c.senses, "go") || q.v.dims == dim("money") || time(&q.v) { return no("what is done was not understood") }
        let name = self.call(e);
        if per.is_none() && t.dur.is_none() {
            if ask { if let Some(v) = self.undone(&q)? { self.w.note(format!("the question: all {} less those that are done", show(&q.kind, true))); return self.assume(&q.v, &v, "Nothing is done twice.") } return self.did(&[e], &q, t) }
            self.w.kind = Some(q.kind.clone());
            self.w.note(format!("{} {}", self.does(&[e], &c.verb), self.much(&q.v, &q.kind)));
            let v = self.told_var(&format!("{} {}", show(&q.kind, true), self.does(&[e], &c.verb)), &q.v)?;
            self.w.last = Some((v.clone(), q.kind.clone(), format!("{}~do", c.verb)));
            self.w.flows.push(Flow { event: "do".into(), verb: c.verb.clone(), who: vec![e], slots: vec![("goods".into(), v, q.kind)], tags: t.tags.clone(), habit: false, to: vec![], clock: None });
            return Ok(());
        }
        self.w.kind = Some(q.kind.clone());
        let r = self.pace(e, &c.verb, &q)?;
        if let Some(p) = per {
            // "reads 5 pages a day for 4 days": 20 pages are read
            let mut done = None;
            if let (Some(d), false) = (&t.dur, ask) {
                let n = d.p.constant().map(|d| &d / &p).filter(|n| n.is_int() && p >= int(1440));
                let (Some(n), true) = (n, t.tags.is_empty()) else { return no("a rate and a time together were not understood") };
                self.w.heard.push(n.clone());
                done = Some(n);
            }
            if let Some(d) = done {
                let one = self.told_var(&format!("{} in {}", show(&q.kind, true), crate::say::amount(&p, &dim("time"), None, "")), &q.v)?;
                let v = one.times(&d);
                self.w.note(format!("{name}: {} {} in {}, {} times", c.verb, self.much(&q.v, &q.kind), crate::say::amount(&p, &dim("time"), None, ""), d));
                self.w.last = Some((v.clone(), q.kind.clone(), format!("{}~do", c.verb)));
                self.w.flows.push(Flow { event: "do".into(), verb: c.verb.clone(), who: vec![e], slots: vec![("goods".into(), v, q.kind.clone())], tags: vec![], habit: false, to: vec![], clock: None });
                return Ok(());
            }
            self.w.paces.push((vec![e], p.clone()));
            let p = Val::of(p, dim("time"));
            self.w.note(format!("{name}: {} {} in {}", c.verb, self.much(&q.v, &q.kind), self.number(&p)));
            return self.equal(&r.mul(&n).mul(&p), &q.v);
        }
        let Some(d) = t.dur.clone() else { return no("for how long was not said") };
        let d = self.stretch(&[e], &d)?;
        if let (Some(x), false) = (d.p.constant(), ask) { self.w.paces.push((vec![e], x)) }
        self.w.note(format!("{}{name}: {} {} in {}", if self.asked { "the question: " } else { "" }, c.verb, self.much(&q.v, &q.kind).replace("unknown", "asked"), self.number(&d)));
        self.assume(&r.mul(&n).mul(&d), &q.v, "The work goes on at the same rate.")
    }
    /// "How many does he still have to read": all less what is done
    fn undone(&mut self, q: &Q) -> R<Option<Val>> {
        let c = self.c;
        if c.modal != "must" || !c.advs.iter().any(|a| a == "still" || a == "left") { return Ok(None) }
        let done: Vec<Val> = self.w.flows.iter().filter(|f| !f.habit && f.verb == c.verb).flat_map(|f| f.slots.iter().filter(|s| self.covers(&q.kind, &s.2) && s.1.dims == q.v.dims).map(|s| s.1.clone())).collect();
        let all = self.stocks(None, &q.kind, Some(&q.v.dims));
        let ([i], false) = (all.as_slice(), done.is_empty()) else { return open("how many there are in all or how many are done was not said") };
        let s = self.sum(&done)?;
        let l = self.level(*i, false);
        Ok(Some(self.plus(&l, &s, -1)?))
    }
    /// What they did in all
    fn did(&mut self, w: &[usize], q: &Q, t: &When) -> R<()> {
        self.heeded.set(true);
        let c = self.c;
        let v: Vec<Val> = self.w.flows.iter().filter(|f| !f.habit && f.verb == c.verb && (w.is_empty() || f.who.iter().all(|x| w.contains(x))) && t.tags.iter().all(|x| f.tags.contains(x)))
            .flat_map(|f| f.slots.iter().filter(|s| self.covers(&q.kind, &s.2) && s.1.dims == q.v.dims).map(|s| s.1.clone())).collect();
        if v.is_empty() { return match self.made(w, q, "do")? { Some(x) => self.equal(&q.v, &x), None => open("for how long or how many was not said") } }
        if v.len() > 1 { self.one_place(&t.tags)? }
        let s = self.sum(&v)?;
        self.w.note(format!("the question: how many {} for {}{}", show(&q.kind, true), self.calls(w), if v.len() > 1 { " in all" } else { "" }));
        self.equal(&q.v, &s)
    }
    /// Who works, and how many of them
    fn workers(&mut self, s: &Np) -> R<(usize, Val)> {
        let sort = s.pron.is_empty() && s.name.is_empty() && s.own.is_none() && s.and.is_empty();
        if sort && (s.amt != Amt::No || ["a", "each"].contains(&s.det.as_str())) {
            let q = self.qty(&Np { of: None, rel: vec![], ..s.clone() })?;
            let e = self.sort(&q.kind);
            self.topic(e);
            return Ok((e, q.v));
        }
        if s.many && s.pron.is_empty() { return no("how many work was not said") }
        let w = self.who(Some(s))?;
        let [e] = w.as_slice() else { return no("who does this was not said") };
        Ok((*e, Val::num(int(1))))
    }
    /// A job that somebody does in a certain time: rate * time = one job. Together their rates are added
    fn job(&mut self, who: Option<Np>, g: &Np, same: bool, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        if self.c.wh != Wh::No || t.each || c.not || !matches!(c.modal.as_str(), "" | "can" | "will" | "would") { return no("how this work is asked was not understood") }
        let kind = if same { let Some(j) = &self.w.job else { return no("which work this is was not said") }; j.1.clone() } else { self.kind(g)? };
        if let Some(j) = &self.w.job { if j.1 != kind { return no("two kinds of work were not understood") } }
        self.one_job(g)?;
        self.silent(pps, t)?;
        let Some(s) = who else { return no("who does this was not said") };
        self.w.job = Some((c.verb.clone(), kind.clone(), Val::num(int(1))));
        let Some(d) = t.dur.clone() else {
            // "if they paint it together"
            let w = self.who(Some(&s))?;
            if !t.joint || w.is_empty() { return no("for how long was not said") }
            self.w.note(format!("{} do this together", self.calls(&w)));
            self.w.crew = w;
            return Ok(());
        };
        self.job_time(&s, &d, t)
    }
    /// A big house is another work than a small one
    fn one_job(&mut self, g: &Np) -> R<()> {
        if g.noun.is_empty() || ["work", "job", "task"].contains(&g.noun.as_str()) { return Ok(()) }
        let mut m: Vec<String> = g.marks.iter().filter(|m| *m != "same").cloned().collect();
        m.sort();
        let (noun, same) = (g.noun.clone(), g.det == "the" && m.is_empty());
        match &self.w.site { Some((n, x)) if *n != noun || *x != m && !same => no("two kinds of work were not understood"), Some(_) => Ok(()), None => { self.w.site = Some((noun, m)); Ok(()) } }
    }
    /// The rates of all who do it, times the time, make the job
    fn job_time(&mut self, s: &Np, d: &Val, t: &When) -> R<()> {
        let Some((verb, kind, all)) = self.w.job.clone() else { return no("which work this is was not said") };
        let q = Q { v: all.clone(), kind: kind.clone() };
        // "After 5 days 2 men leave. How long do 3 men take": for the whole of it, or for the rest
        if self.asked && self.w.flows.iter().any(|f| ["leave", "arrive"].contains(&f.event.as_str())) { return no("how much of the work was left when they went or came was not understood") }
        // More musicians are not faster with a song, and nobody is done sooner with a book because another reads it too
        let alone = if ["need", "take"].contains(&verb.as_str()) { !self.b.flag(&kind.noun, "work") } else { !self.b.sense("work", "together").is_some_and(|s| s.has(&verb)) };
        let one = |r: &Self| s.and.is_empty() && !t.joint && !["they", "we"].contains(&s.pron.as_str()) && !matches!(&s.amt, Amt::Num(n) if !n.is_one()) && r.all_named(s).is_none();
        if alone && !one(self) { return no("whether several people are faster with this is open") }
        let several = !s.and.is_empty() || self.all_named(s).is_some() || ["they", "we"].contains(&s.pron.as_str());
        let (rate, name) = if several {
            let w = self.who(Some(s))?;
            let crew = self.w.crew.clone();
            if w.len() > 1 && !t.joint && !w.iter().all(|x| crew.contains(x)) { return no("whether each does it or all together is open") }
            let v = w.iter().map(|e| self.pace(*e, &verb, &q)).collect::<R<Vec<_>>>()?;
            (self.sum(&v)?, self.calls(&w))
        } else {
            let (e, n) = self.workers(s)?;
            self.subject = vec![e];
            let r = self.pace(e, &verb, &q)?;
            (r.mul(&n), if n.p.constant().is_some_and(|n| !n.is_one()) { format!("{} {}", self.number(&n), show(&Kind { noun: self.w.ents[e].noun.clone(), marks: self.w.ents[e].marks.clone() }, true)) } else { self.call(e) })
        };
        self.w.note(format!("{}{name}: one {} in {}", if self.asked { "the question: " } else { "" }, show(&kind, false), if self.asked { "what time".into() } else { self.number(d) }));
        self.assume(&rate.mul(d), &all, "Everybody works at the same speed all the time.")
    }
    /// How much one of them does in a minute
    /// Four eggs in one pot are boiled as fast as one
    fn at_once(&self, verb: &str) -> R<()> {
        if self.w.asking && ["boil", "dry", "freeze", "soak", "thaw"].contains(&verb) { return open("whether they are done at the same time was not said") }
        Ok(())
    }
    pub fn pace(&mut self, e: usize, verb: &str, q: &Q) -> R<Val> {
        // Four eggs in one pot are boiled as fast as one
        self.at_once(verb)?;
        let d = join(&q.v.dims, &dim("time"), -1);
        let old: Vec<Val> = self.w.flows.iter().filter(|f| f.event == "do" && f.habit && f.who == [e] && f.verb == verb && f.slots.iter().any(|s| self.covers(&s.2, &q.kind) || self.covers(&q.kind, &s.2))).map(|f| f.slots[0].1.clone()).collect();
        // The printer does 12 pages a minute, and prints for 20 minutes
        let old = if old.is_empty() { self.w.flows.iter().filter(|f| f.event == "do" && f.habit && f.who == [e] && f.slots.iter().any(|s| s.2 == q.kind)).map(|f| f.slots[0].1.clone()).collect() } else { old };
        match old.as_slice() { [v] if v.dims == d => return Ok(v.clone()), [] => {} _ => return no("this work is measured in two ways") }
        let v = self.w.var(&format!("{} by {} in one minute", show(&q.kind, true), self.call(e)), &d, false);
        self.w.flows.push(Flow { event: "do".into(), verb: verb.into(), who: vec![e], slots: vec![("goods".into(), v.clone(), q.kind.clone())], tags: vec![], habit: true, to: vec![], clock: None });
        Ok(v)
    }
    /// "How many days does he need to read 120 pages", "two workers need 6 days to dig a trench"
    pub fn time_needed(&mut self, who: Option<Np>, g: Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        if !g.post.is_empty() || !g.rel.is_empty() { return no("what stands behind the time was not understood") }
        let Some(to) = &c.to else {
            // "Olga knits 6 rows in 9 minutes. How long does she need for 20 rows?"
            // "needs 5 minutes for one kilometre", "how long does it need for 20 metres"
            if let (Some(i), Some(s), true) = (pps.iter().position(|p| p.prep == "for" && p.np.per == Per::No && p.np.more == 0 && p.np.noun.is_empty() && matches!(&p.np.amt, Amt::Unit(_, u) if u.dims == dim("len"))), &who, t.plain() && !t.joint && g.more == 0 && g.per == Per::No && !c.not && c.modal.is_empty() && self.w.job.is_none()) {
                let ask = asks(&g);
                if !ask && (c.wh != Wh::No || !matches!(g.amt, Amt::Unit(..))) || matches!(s.amt, Amt::Num(_)) { return no("how long this takes was not understood") }
                let e = self.who(Some(s))?;
                let [me] = e.as_slice() else { return no("who goes was not said") };
                let d = self.qty(&pps.remove(i).np)?.v;
                self.silent(pps, t)?;
                let i = self.attr(*me, "speed")?;
                let trips = self.trips(&e);
                if ask && !self.w.lines[i].told[0] && trips.len() != 1 || !ask && (self.w.lines[i].told[0] || !trips.is_empty()) { return open("how fast that is was not said") }
                let v = self.level(i, false);
                if ask {
                    self.w.note(format!("the question: how long for {}", self.number(&d)));
                    let x = self.unknown("the time", &dim("time"));
                    self.assume(&v.mul(&x), &d, "The speed stays the same.")?;
                    self.ask(x, if let Amt::AskUnit(u) = &g.amt { Some(u.clone()) } else { None }, Form::Number, "");
                    return Ok(());
                }
                let x = self.qty(&g)?.v;
                self.w.note(format!("{}: {} in {}", self.calls(&e), self.number(&d), self.number(&x)));
                self.assume(&v.mul(&x), &d, "The speed stays the same.")?;
                self.w.flows.push(Flow { event: "go".into(), verb: "go".into(), who: e, slots: vec![("way".into(), d, Kind::default()), ("time".into(), x, Kind::default())], tags: t.tags.clone(), habit: false, to: vec![], clock: None });
                return Ok(());
            }
            let i = pps.iter().position(|p| p.prep == "for" && matches!(p.np.amt, Amt::Num(_) | Amt::Unit(..)) && !p.np.noun.is_empty() && p.np.per == Per::No && p.np.more == 0);
            if let (true, Some(i), Some(s), true) = (asks(&g), i, &who, t.plain() && !t.joint && g.more == 0 && !c.not) {
                // 12 workers do it twelve times as fast as one of them
                let (e, n) = if matches!(s.amt, Amt::Num(_)) { let (e, n) = self.workers(s)?; (vec![e], n) } else { (self.who(Some(s))?, Val::num(int(1))) };
                let q = self.qty(&pps.remove(i).np)?;
                self.silent(pps, t)?;
                let known: Vec<Flow> = self.w.flows.iter().filter(|f| ["do", "make"].contains(&f.event.as_str()) && f.habit && f.who == e && f.slots[0].2 == q.kind).cloned().collect();
                let ([e], [f]) = (e.as_slice(), known.as_slice()) else { return open("how long one of them takes was not said") };
                let r = if f.event == "make" { f.slots[0].1.clone() } else { self.pace(*e, &f.verb, &q)? };
                let v = if matches!(g.amt, Amt::Ask) { let v = self.unknown("the time", &dim("time")); self.ask(v.clone(), None, Form::Number, ""); v } else { self.qty(&g)?.v };
                self.w.note(format!("the question: how long for {}", self.much(&q.v, &q.kind)));
                return self.assume(&r.mul(&n).mul(&v), &q.v, "The work goes on at the same rate.");
            }
            // "Two painters need 6 days for a house"
            if let (Some(i), Some(s), true) = (pps.iter().position(|p| p.prep == "for" && p.np.det == "a" && !number_in(&p.np) && !p.np.many && !p.np.noun.is_empty() && !self.b.person(&p.np.noun) && !self.b.flag(&p.np.noun, "event") && !self.b.flag(&p.np.noun, "when") && !self.b.flag(&p.np.noun, "journey") && !self.b.flag(&p.np.noun, "mass")), &who, matches!(g.amt, Amt::Unit(..)) && c.wh == Wh::No && t.plain() && !t.joint && g.per == Per::No && g.more == 0 && !c.not && self.w.job.is_none()) {
                if self.b.person(&s.noun) || !s.name.is_empty() || ["he", "she", "i"].contains(&s.pron.as_str()) {
                    let what = pps.remove(i).np;
                    let d = self.qty(&g)?.v;
                    self.w.told.push(d.clone());
                    let mut t2 = When { dur: Some(d), tags: t.tags.clone(), ..When::default() };
                    let s = s.clone();
                    return self.job(Some(s), &what, false, pps, &mut t2);
                }
            }
            return self.lasts_verb(who, Some(g), pps, t)
        };
        if to.objs.len() != 1 || to.senses.is_empty() || !t.plain() || t.joint || to.not || to.to.is_some() || g.more != 0 || g.per != Per::No || to.advs.iter().any(|a| !self.says(a, "mid")) { return no("what is done in this time was not understood") }
        let q = if matches!(g.amt, Amt::Ask) { let v = self.unknown("the time", &dim("time")); self.ask(v.clone(), None, Form::Number, ""); Q { v, kind: Kind::default() } } else { self.qty(&g)? };
        let doer = Clause { subj: who, verb: to.verb.clone(), senses: to.senses.clone(), objs: to.objs.clone(), to: None, adj: None, modal: String::new(), advs: vec![], pps: vec![], ..c.clone() };
        let (s, o) = (doer.subj.clone(), to.objs[0].clone());
        let mut t2 = When { ask_dur: self.asked, tags: std::mem::take(&mut t.tags), dur: Some(q.v.clone()), ..When::default() };
        let mut p2 = to.pps.clone();
        p2.append(pps);
        if self.b.frames_of(&doer.senses, "go") { let asked = std::mem::take(&mut self.asked); let r = self.with(&doer, |r| r.go(s, Some(o), &mut p2, &mut t2)); self.asked |= asked; return r }
        // An event with a rate: "uses 4 kg a day"
        let rates: Vec<Flow> = self.w.flows.iter().filter(|f| f.habit && f.verb == to.verb && f.event != "do").cloned().collect();
        if let [f] = rates.as_slice() {
            let e = self.who(s.as_ref())?;
            let k = if o.amt == Amt::No && !o.pron.is_empty() { self.set(&o)? } else { self.qty(&o)? };
            self.silent(&mut p2, &mut t2)?;
            if f.who != e || !self.covers(&k.kind, &f.slots[0].2) { return no("what is done in this time was not understood") }
            self.w.note(format!("the question: how long for {}", self.much(&k.v, &k.kind)));
            return self.equal(&f.slots[0].1.mul(&q.v), &k.v);
        }
        self.with(&doer, |r| r.work(s, Some(o), &mut p2, &mut t2))
    }
    fn span(&mut self, n: Option<&Np>, make: bool) -> R<usize> {
        let one = self.w.spans.len() == 1;
        let Some(n) = n else { return if one { Ok(0) } else { no("what lasts was not said") } };
        if n.amt != Amt::No || n.nth.is_some() || n.other || !n.and.is_empty() || n.of.as_ref().is_some_and(|o| o.amt != Amt::No) { return no("which of them is meant was not understood") }
        let who = !n.name.is_empty() || self.b.person(&n.noun) || !n.pron.is_empty();
        let noun = if who { String::new() } else { n.noun.clone() };
        if n.pron == "it" || n.pron == "that" { return if one { Ok(0) } else { open("when that is was not said") } }
        if let Some(i) = self.w.spans.iter().position(|s| s.noun == noun) { return Ok(i) }
        // The journey of a train is the time between its start and its end; a person who sleeps is the only one who does something
        let journey = self.b.flag(&noun, "event") && self.b.flag(&noun, "journey");
        let ride = one && { let s = &self.w.spans[0].noun; s.is_empty() || self.b.is_a(s, "vehicle") || self.b.flag(s, "journey") };
        if journey && ride || one && self.w.spans[0].noun.is_empty() && !make && !who && n.det == "the" { return Ok(0) }
        if make {
            if !self.w.spans.is_empty() && who { return no("two things that begin and end were not understood") }
            self.w.spans.push(Span { noun, start: None, end: None, dur: None, sure: true, at: vec![], plan: false });
            return Ok(self.w.spans.len() - 1);
        }
        open("when that is was not said")
    }
    pub fn starts(&mut self, start: bool, what: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        // "Ruth starts her homework": the homework is only named
        let what = c.subj.clone().filter(|_| !c.passive).or(what);
        for o in &c.objs { if o.amt != Amt::No || o.of.is_some() || o.nth.is_some() || self.b.person(&o.noun) { return no("this beginning or end was not understood") } }
        // "It is 10:40. The break starts in 25 minutes"
        let soon = c.wh == Wh::No && t.clock.is_empty() && c.pps.iter().any(|p| p.prep == "in" && matches!(&p.np.amt, Amt::Unit(_, u) if u.dims == dim("time")));
        if let (true, Some(d)) = (soon, t.dur.clone()) {
            let Some(now) = self.w.spans.iter().find(|s| s.noun == "until").and_then(|s| s.start.clone().map(|x| (x, s.at.clone(), s.sure))) else { return open("what time it is now was not said") };
            t.dur = None;
            if !t.plain() || c.not || !matches!(c.modal.as_str(), "" | "will") || what.as_ref().is_some_and(|w| self.b.person(&w.noun) || !w.name.is_empty() || !w.pron.is_empty()) { return no("this beginning or end was not understood") }
            self.silent(pps, t)?;
            let i = self.span(what.as_ref(), true)?;
            let d = self.told_var("the time until then", &d)?;
            let v = self.plus(&Val { dims: dim("time"), p: now.0.p }, &d, 1)?;
            let v = Some(Val { dims: dim("clock"), p: v.p });
            self.w.note(format!("{} so long after now", if start { "begins" } else { "ends" }));
            let s = &mut self.w.spans[i];
            if s.start.is_some() || s.end.is_some() { return no("two times for the same moment") }
            if start { s.start = v } else { s.end = v }
            s.sure &= now.2;
            return Ok(());
        }
        let dur = if start { None } else { t.dur.take() };
        if t.dur.is_some() || t.per.is_some() || t.each || t.first || self.w.shift.is_some() || !matches!(c.modal.as_str(), "" | "must" | "will" | "can" | "should") { return no("this beginning or end was not understood") }
        if let Some(w) = what.as_ref().filter(|w| self.b.person(&w.noun) || !w.name.is_empty() || !w.pron.is_empty() && w.pron != "it") { self.who(Some(w))?; }
        let ask = c.wh == Wh::When;
        let clocks = std::mem::take(&mut t.clock);
        self.silent(pps, t)?;
        if !ask && (c.wh != Wh::No || clocks.is_empty()) { return no("when this is was not said") }
        let i = self.span(what.as_ref(), !ask)?;
        // "It ended at 7 after 45 minutes"
        if let Some(d) = dur { if ask || self.w.spans[i].dur.is_some() { return no("two durations for the same thing") } let v = self.told_var("how long it lasts", &d)?; self.w.note(format!("it lasts {}", self.number(&d))); self.w.spans[i].dur = Some(v) }
        if ask {
            if !clocks.is_empty() { return no("the time is told and asked") }
            if self.w.spans[i].plan { return no("what should be and what is were not told apart") }
            self.join_span(i)?;
            let s = &self.w.spans[i];
            let Some(v) = (if start { s.start.clone() } else { s.end.clone() }) else { return open(if start { "when it ends or how long it lasts was not said" } else { "when it begins or how long it lasts was not said" }) };
            self.w.note(format!("the question: when it {}", if start { "begins" } else { "ends" }));
            self.ask(v, None, Form::Clock, "");
            return Ok(());
        }
        for (p, m, sure) in clocks {
            let first = match p.as_str() { "at" | "from" => start, "until" | "till" | "to" => false, _ => return no("this time was not understood") };
            self.w.note(format!("{} at {}", if first { "begins" } else { "ends" }, crate::say::clock(m, true)));
            let v = self.told_var(if first { "the beginning" } else { "the end" }, &Val::of(int(m), dim("clock")))?;
            let s = &mut self.w.spans[i];
            s.plan |= c.modal == "should";
            s.sure &= sure;
            let slot = if first { &mut s.start } else { &mut s.end };
            if slot.is_some() { return no("two times for the same moment") }
            *slot = Some(v);
            if first { s.at.insert(0, int(m)) } else { s.at.push(int(m)) }
        }
        Ok(())
    }
    /// End = beginning + how long
    pub fn join_span(&mut self, i: usize) -> R<()> {
        let s = self.w.spans[i].clone();
        let bare = |v: &Val| Val { dims: dim("time"), p: v.p.clone() };
        match (s.start, s.end, s.dur) {
            (Some(a), Some(b), None) => {
                let mut d = self.plus(&bare(&b), &bare(&a), -1)?;
                let [x, y] = s.at.as_slice() else { return no("the times were not understood") };
                if y < x { d = self.plus(&d, &Val::of(int(if s.sure || *x >= int(780) { 1440 } else { 720 }), dim("time")), 1)? }
                self.w.spans[i].dur = Some(d);
            }
            (Some(a), None, Some(d)) => { let v = self.plus(&bare(&a), &d, 1)?; self.w.spans[i].end = Some(Val { dims: dim("clock"), p: v.p }) }
            (None, Some(b), Some(d)) => { let v = self.plus(&bare(&b), &d, -1)?; self.w.spans[i].start = Some(Val { dims: dim("clock"), p: v.p }) }
            (Some(_), Some(_), Some(_)) => return no("the times do not fit together"),
            _ => {}
        }
        Ok(())
    }
    /// "A lesson lasts 45 minutes", "how long does the journey take"
    pub fn lasts_verb(&mut self, what: Option<Np>, dur: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        if let Some(a) = c.adj.as_ref().filter(|a| a.deg != Deg::Plain && dur.is_none()) { if a.word != "long" && a.word != "short" { return no("how long that is was not understood") } return self.sized(a, pps, t) }
        let how = c.adj.as_ref().filter(|a| self.b.sense(&a.word, "adj").is_some_and(|s| s.get("of") == Some("length") && !s.has("less")) && a.deg == Deg::Plain).map(|a| Np { amt: a.by.clone(), known: true, ..Np::default() });
        if c.adj.is_some() && how.is_none() { return no("how long that is was not understood") }
        // "The concert lasted from 8 pm until 10:45 pm"
        if let (None, None, [(p, a, s1), (q, b, s2)], Wh::No, true) = (&dur, &how, t.clock.as_slice(), c.wh, !c.not && t.dur.is_none() && c.to.is_none()) { if p == "from" && ["to", "until", "till"].contains(&q.as_str()) {
            let (a, b, sure) = (*a, *b, *s1 && *s2);
            t.clock.clear();
            if !t.plain() { return no("how long this takes was not understood") }
            self.silent(pps, t)?;
            let i = self.span(what.as_ref(), true)?;
            if let Some(n) = what.as_ref().filter(|n| !n.name.is_empty() || self.b.person(&n.noun)) { self.who(Some(n))?; }
            if self.w.spans[i].start.is_some() || self.w.spans[i].end.is_some() || self.w.spans[i].dur.is_some() { return no("two times for the same moment") }
            let (x, y) = (self.told_var("the beginning", &Val::of(int(a), dim("clock")))?, self.told_var("the end", &Val::of(int(b), dim("clock")))?);
            self.w.note(format!("from {} until {}", crate::say::clock(a, true), crate::say::clock(b, true)));
            let s = &mut self.w.spans[i];
            (s.start, s.end, s.at, s.sure) = (Some(x), Some(y), vec![int(a), int(b)], sure);
            return Ok(());
        } }
        let d = match (dur, how) { (Some(d), _) | (None, Some(d)) => d, _ => return no("how long was not said") };
        let unit = match &d.amt { Amt::Unit(_, u) | Amt::AskUnit(u) if u.dims == dim("time") => Some(u.clone()), Amt::Ask if (d.noun.is_empty() || d.noun == "time") && c.adj.is_some() => None, _ => return no("this is not a time") };
        if d.more != 0 || d.per != Per::No && d.per != Per::Each || !t.plain() || t.left { return no("how long this takes was not understood") }
        if c.to.is_some() {
            if !matches!(&what, Some(n) if n.pron == "it") { return self.time_needed(what, d, pps, t) }
            return self.time_alone(d, pps, t);
        }
        let ask = asks(&d);
        let d = Np { per: Per::No, ..d };
        if let (Some(n), true) = (&what, self.w.job.is_some() && times_one(&d)) {
            // "Her brother needs 6 hours", "how long do three workers need"
            let work = ["work", "job", "task"].contains(&n.noun.as_str());
            if !work && (self.b.person(&n.noun) || !n.name.is_empty() || !n.and.is_empty() || !n.pron.is_empty() && n.pron != "it" || matches!(n.amt, Amt::Num(_)) || self.w.flows.iter().any(|f| f.event == "do" && f.habit && f.who.iter().any(|w| self.w.ents[*w].noun == n.noun))) {
                // "... for the fence"
                if let Some(i) = pps.iter().position(|p| p.prep == "for" && !p.np.noun.is_empty() && !self.b.person(&p.np.noun)) {
                    let g = pps.remove(i).np;
                    if number_in(&g) { return no("two kinds of work were not understood") }
                    self.one_job(&g)?;
                }
                self.silent(pps, t)?;
                let v = if ask { let v = self.unknown("the time", &dim("time")); self.asked = true; v } else { self.qty(&d)?.v };
                self.job_time(&Np { rel: vec![], ..n.clone() }, &v, t)?;
                if ask { self.ask(v, unit, Form::Number, "") }
                return Ok(());
            }
        }
        // "At 20 km/h I need 45 minutes", and how long at 30 km/h
        if let Some(i) = pps.iter().position(|p| p.prep == "at" && matches!(&p.np.amt, Amt::Unit(_, u) if u.dims == join(&dim("len"), &dim("time"), -1))) {
            let v = pps.remove(i).np;
            let w = self.who(what.as_ref())?;
            self.silent(pps, t)?;
            let v = self.qty(&v)?.v;
            let x = if ask { let x = self.unknown("the time", &dim("time")); self.ask(x.clone(), unit, Form::Number, ""); x } else { self.qty(&d)?.v };
            let way = match self.w.way.clone() { Some(s) => s, None if ask => return open("how long it takes at another speed was not said"), None => { let s = self.unknown("the way", &dim("len")); self.w.way = Some(s.clone()); s } };
            self.w.note(format!("{}{}: {} for the same way", if ask { "the question: " } else { "" }, self.calls(&w), self.number(&v)));
            return self.assume(&v.mul(&x), &way, "The way is the same.");
        }
        // "Rita reads 30 pages a day. How many days does she need": for the whole book
        if let (true, Some(n), None) = (ask, what.as_ref().filter(|n| !number_in(n)), &self.w.job) { if (self.b.person(&n.noun) || !n.name.is_empty() || ["he", "she", "i", "they", "we"].contains(&n.pron.as_str())) && t.tags.is_empty() {
            let habits: Vec<Flow> = self.w.flows.iter().filter(|f| f.habit && f.event != "go").cloned().collect();
            if let [f] = habits.as_slice() {
                let e = self.who(what.as_ref())?;
                let (r, k) = (f.slots[0].1.clone(), f.slots[0].2.clone());
                let d = join(&r.dims, &dim("time"), 1);
                // "She has 30 euros, saves 15 a week, and wants a dress for 80": as many whole weeks as it takes
                if k.noun == "money" && (f.event == "earn" || events().get(&f.event).is_some_and(|x| x.stocks.iter().any(|s| s.0 == "who" && s.1 == "goods" && s.2))) && f.who == e {
                    // "He wants to buy a game for 60 euros", "she buys 2 dresses": all that has to be paid
                    let bought: Vec<Flow> = self.w.flows.iter().filter(|x| x.event == "buy").cloned().collect();
                    let buys = bought.len();
                    let clear = |r: &Self, x: &Flow| matches!(r.prices().as_slice(), [i] if x.slots.iter().any(|s| s.0 == "goods" && matches!(&r.w.lines[*i].key, Key::Price { kind, .. } if r.covers(kind, &s.2))));
                    let wanted = matches!((self.w.wants.as_slice(), self.prices().as_slice()), ([x], [i]) if x.0 == e && matches!(&self.w.lines[*i].key, Key::Price { kind, .. } if self.covers(kind, &x.1)));
                    let goals: Vec<Val> = if self.w.wants.is_empty() && buys == 1 && clear(self, &bought[0]) || buys == 0 && wanted { vec![self.bill(Some(&e))?] } else if buys == 0 && self.w.wants.is_empty() { self.prices().iter().map(|i| self.level(*i, false)).collect() } else { vec![] };
                    let rest = self.w.flows.iter().filter(|x| !x.habit).any(|x| x.event != "buy" || x.who != e);
                    let have = self.stocks(Some(&e), &k, Some(&d));
                    let ([goal], false, true, Some((_, p))) = (goals.as_slice(), rest, have.len() < 2 && self.w.extra.is_empty() && self.w.bill.is_none(), self.w.paces.iter().rev().find(|x| x.0 == f.who).cloned()) else { return open("what this time is needed for was not said") };
                    if goal.dims != d { return open("what it costs was not said") }
                    let missing = match have.as_slice() { [i] => { let l = self.level(*i, false); self.plus(goal, &l, -1)? } _ => goal.clone() };
                    self.silent(pps, t)?;
                    let n = self.unknown("how many times", &Dims::new());
                    let one = r.mul(&Val::of(p.clone(), dim("time")));
                    self.w.note("the question: after how long the money is enough for what it costs".into());
                    self.w.wholes.push(Whole { q: n.p.vars()[0], a: missing.p, b: one.p, up: true });
                    self.ask(n.mul(&Val::of(p, dim("time"))), unit, Form::Number, "");
                    return Ok(());
                }
                let all = self.stocks(None, &k, Some(&d));
                let other = self.w.flows.iter().any(|x| !x.habit && x.slots.iter().any(|s| self.covers(&k, &s.2)));
                let ([i], true, false) = (all.as_slice(), f.who == e, other) else { return open("what this time is needed for was not said") };
                self.silent(pps, t)?;
                let v = self.unknown("the time", &dim("time"));
                self.w.note(format!("the question: how long for all {}", show(&k, true)));
                let l = self.level(*i, false);
                self.equal(&r.mul(&v), &l)?;
                self.ask(v, unit, Form::Number, "");
                return Ok(());
            }
        } }
        // "How long does the crossing take", when one journey was told
        if ask {
            let who: Vec<Vec<usize>> = self.w.flows.iter().filter(|f| f.event == "go").map(|f| f.who.clone()).collect();
            let journey = what.as_ref().is_some_and(|n| self.b.flag(&n.noun, "journey") && !number_in(n) && n.det != "a");
            if let ([w], true) = (who.as_slice(), self.w.spans.is_empty()) {
                let he = !journey && what.as_ref().is_some_and(|n| !number_in(n) && self.ents(&Np { rel: vec![], ..n.clone() }).is_ok_and(|e| e == *w));
                if journey || he || what.as_ref().is_some_and(|n| n.pron == "it") {
                    let v = self.trips(w)[0].slots[1].1.clone();
                    self.silent(pps, t)?;
                    self.w.note("the question: the time of this journey".into());
                    self.ask(v, unit, Form::Number, "");
                    return Ok(());
                }
            }
            // "How many days will a 7 kg sack last"
            if let Some((x, u)) = what.as_ref().filter(|n| n.of.is_none() && n.amt == Amt::No).and_then(|n| n.size.clone()) {
                let rates: Vec<Val> = self.w.flows.iter().filter(|f| f.habit).flat_map(|f| f.slots.iter().filter(|s| s.1.dims == join(&u.dims, &dim("time"), -1)).map(|s| s.1.clone())).collect();
                let [r] = rates.as_slice() else { return open("how much is used in a day was not said") };
                self.silent(pps, t)?;
                let v = self.unknown("the time", &dim("time"));
                self.w.note("the question: for how long this is enough".into());
                self.equal(&r.mul(&v), &Val::of(&x * &u.size, u.dims.clone()))?;
                self.ask(v, unit, Form::Number, "");
                return Ok(());
            }
        }
        self.silent(pps, t)?;
        let mut times = int(1);
        let mut what = what;
        if let Some(n) = &mut what {
            if self.b.person(&n.noun) && matches!(&n.amt, Amt::Num(x) if !x.is_one()) { return no("whether they do this one after the other is open") }
            if let Amt::Num(x) = &n.amt { times = x.clone(); n.amt = Amt::No; n.many = false }
            if !n.name.is_empty() || self.b.person(&n.noun) || !n.pron.is_empty() && n.pron != "it" { self.who(Some(n))?; }
        }
        if !times.is_one() && !ask { return no("whether each or all last so long is open") }
        // A train that needs 30 minutes has no beginning and no end here
        if let Some(n) = what.as_ref().filter(|n| times.is_one() && n.pron.is_empty() && n.name.is_empty() && !self.b.flag(&n.noun, "event") && !self.b.person(&n.noun) && self.w.spans.is_empty()) {
            let e = self.who(Some(n))?;
            return self.attribute(&e, "duration", &Np { per: Per::No, amt: if ask && unit.is_none() { Amt::Ask } else { d.amt.clone() }, ..d.clone() }, t);
        }
        let i = self.span(what.as_ref(), !ask)?;
        if ask {
            self.join_span(i)?;
            let Some(v) = self.w.spans[i].dur.clone() else { return open("how long it takes was not said") };
            self.w.note("the question: how long it takes".into());
            self.ask(v.times(&times), unit, Form::Number, "");
            return Ok(());
        }
        if self.w.spans[i].dur.is_some() { return no("two durations for the same thing") }
        let q = self.qty(&Np { per: Per::No, ..d })?;
        self.w.note(format!("it lasts {}", self.number(&q.v)));
        let v = self.told_var("how long it lasts", &q.v)?;
        self.w.spans[i].dur = Some(v);
        Ok(())
    }
    /// "How long does it take to drive 320 km at 80 km/h"
    fn time_alone(&mut self, d: Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let to = self.c.to.clone().unwrap();
        // "A printer prints 15 pages per minute. How long does it take to print 90 pages?"
        if let ([o], true) = (to.objs.as_slice(), asks(&d) && !t.joint && t.plain() && to.advs.is_empty() && !to.not && to.pps.is_empty()) {
            let known: Vec<Flow> = self.w.flows.iter().filter(|f| f.habit && f.verb == to.verb).cloned().collect();
            if let ([f], Amt::Num(_) | Amt::Unit(..), 0) = (known.as_slice(), &o.amt, o.more) {
                self.silent(pps, t)?;
                let k = self.qty(o)?;
                if !self.covers(&k.kind, &f.slots[0].2) { return no("what is done in this time was not understood") }
                let v = self.unknown("the time", &dim("time"));
                self.at_once(&f.verb)?;
                self.w.note(format!("the question: how long for {}", self.much(&k.v, &k.kind)));
                self.equal(&f.slots[0].1.mul(&v), &k.v)?;
                self.ask(v, if let Amt::AskUnit(u) = &d.amt { Some(u.clone()) } else { None }, Form::Number, "");
                return Ok(());
            }
        }
        if !self.b.frames_of(&to.senses, "go") || !pps.is_empty() || t.joint || to.objs.len() != 1 || to.objs[0].amt == Amt::No || !asks(&d) || !to.advs.is_empty() { return no("what takes this time was not understood") }
        let me = Np { pron: "you".into(), known: true, ..Np::default() };
        let v = self.unknown("the time", &dim("time"));
        let mut t2 = When { dur: Some(v.clone()), ..When::default() };
        let go = Clause { subj: Some(me.clone()), wh: Wh::No, to: None, adj: None, ..(*to).clone() };
        let mut p2 = go.pps.clone();
        self.with(&go, |r| r.go(Some(me), go.objs.first().cloned(), &mut p2, &mut t2))?;
        self.w.note("the question: how long it takes".into());
        self.ask(v, if let Amt::AskUnit(u) = &d.amt { Some(u.clone()) } else { None }, Form::Number, "");
        Ok(())
    }
    /// "The film is at 8 pm"
    pub fn timed(&mut self, s: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        if !self.b.flag(&s.noun, "event") || t.clock.len() != 1 || self.c.wh != Wh::No || t.dur.is_some() || t.clock[0].0 != "at" { return no("what this says was not understood") }
        self.silent(pps, t)?;
        let i = self.span(Some(s), true)?;
        let (_, m, sure) = t.clock.remove(0);
        let v = self.told_var("the beginning", &Val::of(int(m), dim("clock")))?;
        self.w.note(format!("begins at {}", crate::say::clock(m, true)));
        let s = &mut self.w.spans[i];
        if s.start.is_some() { return no("two times for the same moment") }
        s.start = Some(v);
        s.at.insert(0, int(m));
        s.sure &= sure;
        Ok(())
    }
}
