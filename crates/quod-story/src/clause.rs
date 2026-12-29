//! From a clause to its event: when it is, who stands in which slot, and which rule reads it.
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::solve::Poly;
use crate::words::{dim, Dims, Frame, Unit};
use crate::world::*;
use quod_num::Rat;

/// When, how long, how often, and the small words of a clause
#[derive(Debug, Default)]
pub struct When {
    pub first: bool,
    pub now: bool,
    pub then: bool,
    pub left: bool,
    pub all: bool,
    pub joint: bool,
    pub each: bool,
    pub even: bool,
    pub full: bool,
    pub mean: bool,
    /// Before the story is told, or after it: yesterday, tomorrow
    pub gone: bool,
    /// "Before that ..."
    pub earlier: bool,
    /// "every year"
    pub yearly: bool,
    pub ahead: bool,
    /// Once in so many minutes
    pub per: Option<Rat>,
    pub dur: Option<Val>,
    pub ask_dur: bool,
    pub clock: Vec<(String, i64, bool)>,
    pub tags: Vec<String>,
}
impl When {
    /// No time that goes on or comes again, no time of day
    pub fn plain(&self) -> bool {
        self.per.is_none() && self.dur.is_none() && self.clock.is_empty()
    }
}
/// Is there a number anywhere in it?
pub fn number_in(n: &Np) -> bool {
    let np = number_in;
    !matches!(n.amt, Amt::No) || n.size.is_some() || n.time.is_some() || n.per != Per::No || n.more != 0 || n.other || n.of.iter().chain(&n.own).chain(&n.than).any(|x| np(x)) || n.and.iter().any(np) || n.post.iter().any(|p| np(&p.np)) || !n.rel.is_empty() || !n.ratio.is_empty()
}
pub fn numbered(c: &Clause) -> bool {
    let np = |n: &Np| number_in(n) || n.nth.is_some();
    c.subj.iter().chain(&c.objs).chain(c.pps.iter().map(|p| &p.np)).any(np) || c.adj.is_some() || c.to.is_some() || c.not
}
/// The numbers that a clause tells, each with the forms in which it can stand in an equation
pub fn told_numbers(c: &Clause) -> Vec<Vec<Rat>> {
    fn put(n: &Rat, size: &Rat, v: &mut Vec<Vec<Rat>>) {
        if n.is_one() || n.is_zero() { return }
        let x = n * size;
        let mut f = vec![n.clone(), x.clone(), n.recip(), x.recip()];
        if size.is_one() { f.push(&int(12) * n) }
        v.push(f.iter().map(|r| r.abs()).collect());
    }
    fn amt(a: &Amt, v: &mut Vec<Vec<Rat>>) {
        match a {
            Amt::Num(n) => put(n, &Rat::one(), v),
            // "25 percent off", "a third fewer": what is left of it can stand in an equation too
            Amt::Part(n) | Amt::Times(n) => { put(n, &Rat::one(), v); if let (false, Some(f)) = (n.is_one() || n.is_zero(), v.last_mut()) { let one = Rat::one(); f.extend([(&one - n).abs(), &one + n]) } }
            Amt::Unit(n, u) => put(n, &u.size, v),
            _ => {}
        }
    }
    fn np(n: &Np, v: &mut Vec<Vec<Rat>>) {
        if n.and.is_empty() { amt(&n.amt, v) }
        if let Some((x, u)) = &n.size { put(x, &u.size, v) }
        if let Some((m, _)) = n.time { v.push(vec![int(m), int(m + 720)]) }
        n.ratio.iter().for_each(|r| put(r, &Rat::one(), v));
        if let Per::Of(p) = &n.per { np(p, v) }
        n.of.iter().chain(&n.own).chain(&n.than).for_each(|x| np(x, v));
        n.and.iter().chain(n.post.iter().map(|p| &p.np)).for_each(|x| np(x, v));
        n.rel.iter().for_each(|c| v.extend(told_numbers(c)));
    }
    let mut v = vec![];
    c.subj.iter().chain(&c.objs).chain(c.pps.iter().map(|p| &p.np)).for_each(|n| np(n, &mut v));
    if let Some(a) = &c.adj { amt(&a.by, &mut v); if let Some(t) = &a.times { put(t, &Rat::one(), &mut v) } a.than.iter().for_each(|n| np(n, &mut v)) }
    if let Some(t) = &c.to { v.extend(told_numbers(t)) }
    v
}
/// The units that are used
fn units_in(c: &Clause) -> Vec<Unit> {
    fn np(n: &Np, v: &mut Vec<Unit>) {
        if let Amt::Unit(_, u) | Amt::AskUnit(u) = &n.amt { v.push(u.clone()) }
        if let Some((_, u)) = &n.size { v.push(u.clone()) }
        if let Per::Of(p) = &n.per { np(p, v) }
        for x in n.of.iter().chain(&n.own).chain(&n.than) { np(x, v) }
        for x in n.and.iter().chain(n.post.iter().map(|p| &p.np)) { np(x, v) }
    }
    let mut v = vec![];
    for n in c.subj.iter().chain(&c.objs).chain(c.pps.iter().map(|p| &p.np)) { np(n, &mut v) }
    if let Some(Amt::Unit(_, u) | Amt::AskUnit(u)) = c.adj.as_ref().map(|a| &a.by) { v.push(u.clone()) }
    v
}
pub type Slots = Vec<(String, Np)>;
/// Is it asked for?
pub fn asks(n: &Np) -> bool {
    matches!(n.amt, Amt::Ask | Amt::AskUnit(_))
}
/// "How much", "what": asked, and nothing said of what
pub fn bare(n: &Np) -> bool {
    n.amt == Amt::Ask && n.noun.is_empty() && n.more == 0
}
/// The places and persons to whom, from whom or where something goes on
fn a_state(r: &Reader, c: &Clause) -> bool {
    c.adj.as_ref().is_some_and(|a| a.deg == Deg::Plain && a.by == Amt::No && r.b.sense(&a.word, "adj").is_some_and(|s| s.has("state")))
}
/// What goes on for a time of every day
const DOES: [&str; 8] = ["work", "sleep", "read", "practise", "practice", "train", "study", "play"];
fn where_told(c: &Clause) -> Vec<String> {
    fn of(p: &Pp, v: &mut Vec<String>) { if ["in", "on", "at", "to", "from", "into", "by", "near", "under", "inside", "behind"].contains(&p.prep.as_str()) && p.np.amt == Amt::No && !(p.np.noun.is_empty() && p.np.name.is_empty()) { v.push(if p.np.noun.is_empty() { p.np.name.clone() } else { p.np.noun.clone() }) } }
    let mut v = vec![];
    for p in &c.pps { of(p, &mut v) }
    for n in c.objs.iter().chain(&c.subj).flat_map(|n| n.and.iter().chain([n])) { for p in &n.post { of(p, &mut v) } }
    v
}
impl Reader<'_> {
    pub fn says(&self, w: &str, m: &str) -> bool {
        self.b.sense(w, "adv").is_some_and(|s| s.has(m))
    }
    fn when(&mut self, pps: &mut Vec<Pp>) -> R<When> {
        let mut t = When::default();
        for a in &self.c.advs {
            if self.says(a, "about") { return no(format!("\"{a}\" is not exact")) }
            t.first |= self.says(a, "first");
            t.earlier |= a == "before" || a == "beforehand";
            t.now |= self.says(a, "now");
            t.then |= self.says(a, "then");
            t.left |= self.says(a, "left");
            t.all |= self.says(a, "all");
            t.joint |= self.says(a, "all") || self.says(a, "joint");
            t.each |= self.says(a, "each");
            t.even |= self.says(a, "even");
            t.full |= self.says(a, "full");
            t.mean |= self.says(a, "mean");
            t.gone |= self.says(a, "gone");
            t.yearly |= self.says(a, "annual");
            t.ahead |= self.says(a, "ahead");
            if self.says(a, "when") { t.tags.push(a.clone()) }
            if let Some(p) = self.b.sense(a, "adv").and_then(|s| s.get("per").map(String::from)) { t.per = Rat::parse(&p) }
        }
        let mut rest = vec![];
        for p in std::mem::take(pps) {
            let n = &p.np;
            let time = |d: &Dims| *d == dim("time") || *d == dim("year");
            if let Some((m, sure)) = n.time { t.clock.push((p.prep.clone(), m, sure)); continue }
            // "at four"
            if let Amt::Num(h) = &n.amt { if ["at", "until", "till"].contains(&p.prep.as_str()) && n.noun.is_empty() && n.of.is_none() && n.per == Per::No && n.more == 0 && h.is_int() && *h >= int(1) && *h < int(13) && !self.b.frames_of(&self.c.senses, "buy") && !self.b.frames_of(&self.c.senses, "sell") {
                self.w.heard.push(h.clone());
                t.clock.push((p.prep.clone(), h.to_i64().unwrap_or(0) * 60, false));
                continue;
            } }
            let measured = match &n.amt {
                Amt::Unit(x, u) if time(&u.dims) && n.noun.is_empty() && n.per == Per::No && n.more == 0 && n.of.is_none() && n.post.is_empty() && n.rel.is_empty() => Some((Val::of(x * &u.size, u.dims.clone()), false)),
                Amt::AskUnit(u) if time(&u.dims) && n.noun.is_empty() => Some((Val::of(int(0), u.dims.clone()), true)),
                _ => None,
            };
            if let (Some((v, false)), "for" | "in" | "after") = (&measured, p.prep.as_str()) { self.w.told.push(v.clone()) }
            if let Some((mut v, ask)) = measured {
                if ask { v = self.qty(n)?.v; t.ask_dur = true }
                match p.prep.as_str() {
                    "ago" | "earlier" => { self.w.shift = Some(v.times(&int(-1))); t.gone = true; continue }
                    "later" => { self.w.shift = Some(v); continue }
                    "in" | "for" | "after" | "over" | "within" | "during" | "per" => {
                        if t.dur.is_some() { return no("two durations") }
                        if v.dims == dim("year") && ["in", "after"].contains(&p.prep.as_str()) && !(self.w.asking && p.prep == "in" && ["cost", "pay", "earn", "save", "spend"].contains(&self.c.verb.as_str()) && !self.w.lines.iter().any(|l| matches!(l.key, Key::Attr { .. }))) { t.ahead |= p.prep == "in" && !ask; self.w.shift = Some(v) } else { t.dur = Some(v) }
                        continue
                    }
                    _ => {}
                }
            }
            // "between noon and 2 pm"
            if let ("between", [a, b]) = (p.prep.as_str(), n.and.as_slice()) { if let (Some((x, s)), Some((y, s2))) = (a.time, b.time) {
                if t.dur.is_some() || y <= x || !(s && s2) { return no("from when to when was not understood") }
                t.dur = Some(Val::of(int(y - x), dim("time")));
                continue;
            } }
            // "has risen since the morning", "at the last stop": before the moment that is told
            if p.prep == "since" && (self.b.flag(&n.noun, "when") || n.noun == "yesterday") && !number_in(n) && !self.w.asking && (self.c.perfect || self.c.tense == Tense::Past) { self.since.push(n.noun.clone()); self.since.extend(n.marks.iter().cloned()); continue }
            if n.nth == Some(-1) && n.amt == Amt::No && !self.w.asking && self.c.tense == Tense::Past { t.gone = true }
            // "After a week 38 were left"
            if p.prep == "after" && n.det == "a" && self.b.flag(&n.noun, "when") && !number_in(n) && !self.w.asking && self.w.flows.iter().all(|f| !f.habit) && ["be", "have"].contains(&self.c.verb.as_str()) { t.then = true; continue }
            if self.b.flag(&n.noun, "when") && (["from", "since", "until", "till", "before"].contains(&p.prep.as_str()) || p.prep == "after" && n.det != "the") { return no(format!("what \"{} {}\" says about the time was not understood", p.prep, n.noun)) }
            // "on both days"
            if n.det == "both" && n.noun == "day" && n.amt == Amt::No && p.prep == "on" && self.w.asking {
                let mut d: Vec<&String> = self.w.flows.iter().flat_map(|f| &f.tags).filter(|x| self.b.flag(x, "when") || self.says(x, "when")).collect();
                d.sort(); d.dedup();
                if d.len() == 2 { t.all = true; continue }
            }
            if self.b.flag(&n.noun, "when") && n.amt == Amt::No && n.of.is_none() { if let Some(k) = n.nth { if self.w.asking { return no(format!("which {} this is was not understood", n.noun)) } t.tags.push(format!("number {k}")) } t.gone |= n.marks.iter().any(|m| m == "last"); t.ahead |= n.marks.iter().any(|m| m == "next"); t.tags.push(n.noun.clone()); t.tags.extend(n.marks.iter().cloned()); continue }
            // "on the two days": all that were told
            if let (Amt::Num(x), "the", "day", "on" | "in") = (&n.amt, n.det.as_str(), n.noun.as_str(), p.prep.as_str()) {
                let mut d: Vec<&String> = self.w.flows.iter().flat_map(|f| &f.tags).chain(self.w.lines.iter().flat_map(|l| &l.tags)).filter(|x| self.b.flag(x, "when")).collect();
                d.sort(); d.dedup();
                if int(d.len() as i64) == *x && self.w.asking { let x = x.clone(); self.w.heard.push(x); t.all = true; continue }
            }
            // "Before that he had 20"
            if p.prep == "before" && ["that", "this"].contains(&n.pron.as_str()) && !number_in(n) { t.first = true; t.earlier = true; continue }
            rest.push(p);
        }
        *pps = rest;
        Ok(t)
    }
    /// "How many did she buy at the shop", when others were bought at the market: only a part is asked
    pub fn one_place(&self, heeded: &[String]) -> R<()> {
        let when = |x: &str| self.b.flag(x, "when");
        for x in where_told(self.c) {
            if !when(&x) && self.w.places.contains(&x) && self.w.places.iter().any(|y| *y != x && !when(y)) && !(heeded.contains(&x) && self.w.flows.iter().any(|f| f.tags.contains(&x))) { return no(format!("what belongs only to \"{x}\" was not understood")) }
        }
        Ok(())
    }
    /// What no slot took can only be a place or a purpose without a number
    pub fn silent(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        for p in pps.drain(..) {
            let n = &p.np;
            // "with a break": how long nothing went on was not said
            if ["break", "stop", "pause", "rest", "delay", "interruption", "detour"].contains(&n.noun.as_str()) && ["with", "without", "including", "after"].contains(&p.prep.as_str()) { return no(format!("what \"{} {}\" changes was not understood", p.prep, n.noun)) }
            // "How much does Paul weigh with his bag"
            if self.w.asking && p.prep == "with" && !n.noun.is_empty() && self.w.lines.iter().any(|l| matches!(&l.key, crate::world::Key::Attr { of, .. } if self.w.ents[*of].noun == n.noun)) { return no(format!("what \"with {}\" adds was not understood", n.noun)) }
            let number = n.amt != Amt::No || n.nth.is_some() && (n.noun.is_empty() || self.w.asking) || n.noun == "first" || n.size.is_some() || n.per != Per::No || !n.rel.is_empty() || !n.and.is_empty() || n.det == "each" || n.other || n.of.as_ref().is_some_and(|o| o.amt != Amt::No) || !n.post.is_empty();
            if number || ["than", "without", "of", "off", "out", "per", "plus", "including", "worth", "until", "till"].contains(&p.prep.as_str()) {
                return no(format!("what \"{} {}\" does here was not understood", p.prep, if n.noun.is_empty() { &n.pron } else { &n.noun }));
            }
            if self.b.flag(&n.noun, "cut") && ["with", "at", "after", "for"].contains(&p.prep.as_str()) || ["total", "change", "profit", "cut", "mean"].iter().any(|f| self.b.flag(&n.noun, f)) { return no(format!("what \"{} {}\" does here was not understood", p.prep, n.noun)) }
            // "loses 2 marbles to Max", when Max has some himself: that would change them
            if ["to", "from"].contains(&p.prep.as_str()) || ["for", "with"].contains(&p.prep.as_str()) && !self.w.asking {
                let who: Vec<usize> = (0..self.w.ents.len()).filter(|i| { let e = &self.w.ents[*i]; if n.name.is_empty() { !n.noun.is_empty() && e.noun == n.noun } else { e.name == n.name } }).collect();
                let has = self.w.lines.iter().any(|l| matches!(&l.key, Key::Stock { who: Some(h), .. } if who.contains(h) && !self.subject.contains(h) && self.w.ents[*h].person));
                if has || n.noun.is_empty() && n.name.is_empty() && ["him", "her", "them", "me", "us", "he", "she", "i", "we"].contains(&n.pron.as_str()) { return no(format!("what \"{} {}\" changes was not understood", p.prep, if !n.name.is_empty() { &n.name } else if n.noun.is_empty() { &n.pron } else { &n.noun })) }
            }
            if n.noun.is_empty() && n.name.is_empty() { continue }
            // "How many are behind the shed", when some were told for the shed
            if self.w.asking && !n.noun.is_empty() && ["behind", "near", "beside", "outside", "over", "between", "under", "around"].contains(&p.prep.as_str()) && self.w.lines.iter().any(|l| matches!(&l.key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].noun == n.noun)) { return no(format!("what \"{} {}\" does here was not understood", p.prep, n.noun)) }
            if !n.noun.is_empty() { self.w.named.push((p.prep.clone(), n.noun.clone(), self.c.verb.clone())) }
            t.tags.push(if n.noun.is_empty() { n.name.clone() } else { n.noun.clone() });
        }
        Ok(())
    }
    pub fn take(pps: &mut Vec<Pp>, preps: &str) -> Option<Np> {
        let i = pps.iter().position(|p| has(preps, &p.prep))?;
        Some(pps.remove(i).np)
    }
    pub fn whole(&mut self, name: &str) -> Val {
        self.w.var(name, &Dims::new(), true)
    }
    pub fn ask(&mut self, v: Val, unit: Option<Unit>, form: Form, noun: &str) {
        self.asked = true;
        self.w.asks.push(Ask { val: v, unit, form, noun: noun.into() });
    }
    /// The number that was told for this quantity
    pub fn known(&self, v: &Val) -> Option<Rat> {
        match v.p.vars().as_slice() { [x] if v.p == Poly::var(*x) => self.w.eqs.iter().find_map(|e| {
            let c = e.p.0.get(&vec![*x])?;
            let rest = e.p.add(&Poly::var(*x), &(&int(0) - c));
            Some(&(&int(0) - &rest.constant()?) / c)
        }), _ => None }
    }
    /// One quantity of which nothing is known, and not "10 more than Joy"
    fn plain(&self, v: &Val) -> bool {
        matches!(v.p.vars().as_slice(), [x] if v.p == Poly::var(*x))
    }
    pub fn number(&self, v: &Val) -> String {
        match v.p.constant().or(self.known(v)) { Some(r) => crate::say::amount(&r, &v.dims, None, &self.w.money), None if self.plain(v) => "an unknown amount".into(), None => crate::say::worth(&self.w, &v.p) }
    }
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
            else if c.link == "after" && c.verb != "be" && c.verb != "have" && c.wh == Wh::No && self.w.shift.is_none() && t.plain() && ["gain", "lose", "use", "take", "move", "leave", "arrive", "spend", "earn", "buy", "sell", "make"].iter().any(|e| self.b.frames_of(&c.senses, e)) {
                // "After he sold some, he had 41"
                self.clause(&mut pps, &mut t)?;
                self.w.since = true;
                return Ok(());
            }
            else { return no(format!("what the part with \"{}\" says about the time was not understood", c.link)) }
        }
        // What is said with "if" holds for a question; without one it is a rule, and no rule is read here
        if c.link == "if" && c.wh == Wh::No && !self.w.asking { return no("the part with \"if\" was not understood") }
        if c.not && c.verb != "be" && !(c.verb == "have" && c.wh == Wh::Amount && !self.w.parts.is_empty() && c.subj.as_ref().is_some_and(|s| s.amt == Amt::Ask)) && !self.b.frames_of(&c.senses, "part") { return no("what \"not\" changes here was not understood") }
        // "How many full bags": whole ones only
        if c.wh != Wh::No && c.objs.iter().chain(&c.subj).any(|n| asks(n) && n.marks.iter().any(|m| ["full", "whole", "complete"].contains(&m.as_str()))) { self.w.down = true }
        if c.wh != Wh::No {
            self.w.up |= c.modal == "must" || ["need", "buy", "order"].contains(&c.verb.as_str()) && c.modal != "can";
            self.w.asked_now |= t.now || t.left;
            self.w.down |= c.modal == "can" || c.modal == "could" || t.full;
        }
        self.w.down |= t.full;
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
    fn clause(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        if self.share_or_ratio(pps, t)? { return Ok(()) }
        if self.enough(pps, t)? { return Ok(()) }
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
    fn rels(&mut self, n: &Np) -> R<()> {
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
    /// What a phrase says besides its amount: "5 rows with 9 trees in each", "bags of 6"
    pub fn extras(&mut self, n: &Np, q: &Q) -> R<()> {
        if !matches!(n.amt, Amt::Num(_) | Amt::Unit(..)) { self.rels(n)? }
        let inner = n.of.as_ref().filter(|o| matches!(o.amt, Amt::Num(_) | Amt::Unit(..)) && !matches!(n.amt, Amt::Unit(..) | Amt::Part(_) | Amt::AskUnit(_)) && o.pron.is_empty() && !n.noun.is_empty() && o.det.is_empty());
        if let Some(o) = inner {
            // "pens in packs of 5": the packs hold five
            if !n.post.is_empty() { return no("what holds so many was not understood") }
            let k = if o.noun.is_empty() { if matches!(o.amt, Amt::Num(_)) { self.w.kind.clone().unwrap_or_default() } else { Kind::default() } } else { self.kind(o)? };
            let v = match &o.amt { Amt::Num(x) => Val::num(x.clone()), Amt::Unit(x, u) => Val::of(x * &u.size, u.dims.clone()), _ => return no("how much that is was not said") };
            if v.dims == dim("money") && ["note", "bill", "coin", "voucher"].contains(&n.noun.as_str()) { return Ok(()) }
            if v.dims == dim("money") || v.dims == dim("time") { return no("what is in it was not understood") }
            self.rate(k, q.kind.clone(), v)?;
        }
        for p in &n.post {
            if p.np.amt == Amt::No && p.np.size.is_none() && p.np.det != "each" && p.np.of.is_none() { continue }
            let each = p.np.per == Per::Each || p.np.post.iter().any(|x| ["in", "on"].contains(&x.prep.as_str()) && (x.np.det == "each" || x.np.det == "every" || x.np.pron == "it"));
            if p.prep != "with" || p.np.more != 0 || p.np.of.is_some() || p.np.post.iter().any(|x| x.np.det != "each" && x.np.det != "every" && x.np.pron != "it") { return no(format!("what \"{}\" adds here was not understood", p.prep)) }
            let Amt::Num(v) = &p.np.amt else { return no("how many that are was not said") };
            if !each && q.v.p.constant() != Some(Rat::one()) { return no("whether that is for each or for all is open") }
            let k = self.kind(&Np { post: vec![], per: Per::No, ..p.np.clone() })?;
            self.rate(k, q.kind.clone(), Val::num(v.clone()))?;
        }
        Ok(())
    }
    /// So many of `of` for each of `per`
    pub fn rate(&mut self, of: Kind, per: Kind, v: Val) -> R<()> {
        // Each of four brothers has the same two sisters
        if self.b.flag(&of.noun, "kin") && self.b.person(&per.noun) { return no("whether these are the same ones for all is open") }
        if let Some(r) = self.w.rates.iter().find(|r| r.of == of && r.per == per && r.val.dims == v.dims).cloned() { return self.equal(&r.val, &v) }
        self.w.note(format!("in or with one {}: {}", show(&per, false), self.much(&v, &of)));
        // The number becomes a quantity of its own, so that the page can say where it was used
        let q = self.w.var(&format!("{} for one {}", if of.noun.is_empty() { "measure".into() } else { show(&of, true) }, show(&per, false)), &v.dims, v.dims.is_empty());
        self.equal(&q, &v)?;
        self.w.rates.push(Rate { of, per, val: q, who: None, sold: false, room: false, cap: false });
        Ok(())
    }
    pub fn much(&self, v: &Val, k: &Kind) -> String {
        if k.noun.is_empty() || k.noun == "money" { return self.number(v) }
        if v.p.constant().or(self.known(v)).is_none() { return if self.plain(v) { format!("an unknown amount of {}", show(k, true)) } else { crate::say::worth(&self.w, &v.p) } }
        let one = v.p.constant() == Some(Rat::one());
        // "24 cakes", though cake can be weighed too
        if v.dims.is_empty() && k.marks.is_empty() { return format!("{} {}", self.number(v), if one { k.noun.clone() } else { crate::refer::many_of(&k.noun) }) }
        let of = if v.dims.is_empty() || v.p.constant().is_none() { " " } else { " of " };
        format!("{}{of}{}", self.number(v), show(k, !one))
    }
    /// A told number as a quantity
    pub fn told_var(&mut self, name: &str, v: &Val) -> R<Val> {
        if v.p.constant().is_none() { return Ok(v.clone()) }
        let q = self.w.var(name, &v.dims, v.dims.is_empty());
        self.equal(&q, v)?;
        Ok(q)
    }
    fn verb(&mut self, f: &Frame, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        // A machine that stands still for an hour makes nothing in that hour
        if self.b.sense(&c.verb, "halt").is_some() && (t.dur.is_some() || c.objs.iter().chain(pps.iter().map(|p| &p.np)).any(number_in)) && self.w.flows.iter().any(|f| f.habit) { return no("how the time without work counts was not understood") }
        if let [o] = c.objs.as_slice() { if o.and.len() > 1 {
            let s = c.subj.clone();
            if !c.passive { let n = pps.len(); self.who(s.as_ref())?; if self.rows(o, pps, t)? { return Ok(()) } if pps.len() < n { self.subject.clear() } }
        } }
        // "a magazine for 2.40 euros and a drink for 1.25 euros": one after the other
        if let Some((i, o)) = c.objs.iter().enumerate().find(|(_, o)| o.and.len() > 1).filter(|_| (f.event == "go" || crate::events::events().contains_key(&f.event)) && !["share", "pack", "need", "pay", "cost", "part", "note", "hold", "cut"].contains(&f.event.as_str())) {
            let all = o.and.clone();
            let mut all = all;
            if f.event == "buy" || f.event == "sell" {
                // "3 mugs and a plate for 4 euros each": every mug and the plate; behind "2 plates" it can be meant for these alone
                let n = all.len() - 1;
                let price = |p: &Pp| matches!(&p.np.amt, Amt::Unit(_, u) if u.dims == dim("money")) && (p.prep == "for" || p.prep == "at");
                let i = all[n].post.iter().position(price);
                let one = i.map(|i| all[n].post.remove(i)).or_else(|| pps.iter().position(price).map(|i| pps.remove(i)));
                if let Some(mut p) = one {
                    let each = p.np.per == Per::Each || t.each;
                    let own = all[..n].iter().any(|x| x.post.iter().any(price));
                    if own { all[n].post.push(p) }
                    else if each {
                        if all[n].det != "a" && all[n].amt != Amt::Num(int(1)) { return no("whether this price is for each of them is open") }
                        t.each = false;
                        p.np.per = Per::Each;
                        for x in &mut all { x.post.push(p.clone()) }
                    } else { return no("whether this price is for all of them is open") }
                }
            }
            if c.wh != Wh::No || t.each || pps.iter().any(|p| number_in(&p.np)) { return no("whether that is for each of them is open") }
            let row = all.iter().all(|x| x.noun == all[0].noun && x.marks == all[0].marks);
            for (k, x) in all.into_iter().enumerate() {
                let mut objs = c.objs.clone();
                objs[i] = x;
                let one = Clause { objs, ..c.clone() };
                let mut p = pps.clone();
                let mut t2 = When { first: t.first, now: t.now, then: t.then, clock: if k == 0 { t.clock.clone() } else { vec![] }, tags: t.tags.iter().cloned().chain(row.then(|| "row".to_string())).collect(), dur: t.dur.clone(), per: t.per.clone(), ..When::default() };
                self.with(&one, |r| r.verb(f, &mut p, &mut t2))?;
            }
            pps.clear();
            return Ok(());
        }
        // "He does not eat 6 nuts"
        if c.not && f.event != "part" { return no("what \"not\" changes here was not understood") }
        // "3 are taken", "2 are broken" say how they are, and nothing happens
        if c.passive && c.tense == Tense::Now && !c.perfect && c.wh == Wh::No && f.event != "part" && c.advs.iter().all(|a| !self.says(a, "way")) && !pps.iter().any(|p| ["by", "from", "out"].contains(&p.prep.as_str())) && self.b.senses.iter().any(|s| s.class == "adj" && s.has("state") && self.b.verb(&s.word).iter().any(|(k, x)| *x == crate::words::Form::Done && c.senses.contains(k))) { return no(format!("\"{}\" says here how they are", c.verb)) }
        if c.advs.iter().any(|a| self.says(a, "back")) && ["pay", "tender", "spend", "buy", "sell"].contains(&f.event.as_str()) { return no("what \"back\" changes was not understood") }
        if t.yearly && f.event != "change" { return no("what happens every year was not understood") }
        // Who stands where; in the passive the subject is what the verb is done to
        let mut subj = c.subj.clone();
        let mut objs = c.objs.clone();
        if c.passive {
            if let Some(s) = subj.take() { if !(c.wh == Wh::Amount && objs.len() == 1 && f.slots.iter().any(|s| s.1.contains("iobj"))) && !objs.is_empty() { objs.push(s) } else { objs.insert(0, s) } }
            if let Some(i) = pps.iter().position(|p| p.prep == "by" && p.np.amt == Amt::No && p.np.det != "each") { subj = Some(pps.remove(i).np) }
        }
        // "The caretaker brought in 3 chairs": who did it changes nothing
        if ["bring in", "carry in"].contains(&c.verb.as_str()) && f.event == "arrive" && !c.passive && c.wh == Wh::No { let s = subj.take(); if s.as_ref().is_some_and(number_in) { return no("who brings this was not understood") } self.who(s.as_ref())?; self.subject.clear() }
        if f.event == "owe" { return self.owes(subj, objs, pps, t) }
        // "He pays back 18 dollars", when his debt was told
        if self.w.debt.is_some() && (c.verb == "pay" && c.advs.iter().any(|a| self.says(a, "back")) || c.verb == "pay back") { return self.repays(subj, objs, pps, t) }
        // "She was left with 8"
        if c.passive && c.verb == "leave" { if let (Some(o), true) = (Self::take(pps, "with"), objs.len() == 1) { t.now = true; return self.have(objs.pop(), vec![o], pps, t) } }
        // "The bus left the station with 32 passengers": so many are in it
        if let (true, Wh::No, true, Some(s), Some(i)) = (["leave", "start", "set off", "depart"].contains(&c.verb.as_str()) && !c.passive && !c.not && c.modal.is_empty(), c.wh, t.plain() && !t.left && !t.first && objs.iter().all(|o| !number_in(o) && !self.b.person(&o.noun)), &subj, pps.iter().position(|p| p.prep == "with" && matches!(p.np.amt, Amt::Num(_)) && !p.np.noun.is_empty())) { if self.b.is_a(&s.noun, "vehicle") && s.amt == Amt::No && s.pron.is_empty() {
            let g = pps.remove(i).np;
            if self.w.lines.iter().any(|l| matches!(&l.key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].noun == s.noun)) { return no("whether these were there already is open") }
            return self.have(subj, vec![g], pps, t);
        } }
        // "Nils works from 9:30 to 16:45. How long does he work?"
        if DOES.contains(&c.verb.as_str()) && f.event != "last" && objs.is_empty() && (matches!(t.clock.as_slice(), [(p, ..), (q, ..)] if p == "from" && ["to", "until", "till"].contains(&q.as_str())) || c.wh != Wh::No && c.adj.as_ref().is_some_and(|a| a.word == "long" && a.deg == Deg::Plain) && self.w.spans.len() == 1 && self.w.spans[0].noun.is_empty() && self.w.flows.is_empty() && self.w.lines.is_empty()) { if c.wh != Wh::No && (!t.plain() || !t.tags.is_empty() || self.w.duty.is_some()) || t.per.is_some() || !c.modal.is_empty() { return no("how long this goes on was not understood") } return self.lasts_verb(subj, None, pps, t) }
        // "every 12 minutes" stands where an object stands
        objs.retain(|o| match (&o.amt, o.det.as_str()) { (Amt::Unit(x, u), "every") if u.dims == dim("time") => { self.w.heard.push(x.clone()); t.per = Some(x * &u.size); false } _ => true });
        if objs.len() == 2 && asks(&objs[0]) { objs.swap(0, 1) }
        // "3 shirts at 5 euros each": the price belongs to the event
        // "It took 3 eggs" is a need, "she took 3 eggs" is none
        if c.verb == "take" && f.event == "need" && subj.as_ref().is_some_and(|s| !s.name.is_empty() || !s.and.is_empty() || !s.pron.is_empty() && s.pron != "it" || self.b.person(&s.noun)) { return no("what is taken here was not understood") }
        // "5 km on each of 4 days": a number behind the amount that no slot takes
        if ["go", "do", "need", "last", "weigh", "cost"].contains(&f.event.as_str()) && objs.iter().any(|o| o.post.iter().any(|p| p.prep != "with" && number_in(&p.np))) { return no("what stands behind the amount was not understood") }
        // "How much change does she get"
        if objs.iter().any(|o| asks(o) && self.b.flag(&o.noun, "change")) && ["get", "receive", "get back"].contains(&c.verb.as_str()) { self.who(subj.as_ref())?; if objs.len() > 1 { return no("the change was not understood") } return self.change_asked(pps, t) }
        // "got 18 out of 20 words right"
        if let Some(o) = objs.last().filter(|o| !o.state.is_empty()) {
            let (mut o, what) = (o.clone(), o.state.clone());
            o.state = String::new();
            if !t.plain() || t.joint || c.not || !c.modal.is_empty() { return no("how many of them are so was not understood") }
            self.who(subj.as_ref())?;
            self.silent(pps, t)?;
            return self.part(&o, what, false, None);
        }
        // "It takes Robin 12 minutes to wash one window"
        if let (true, true, true, Some(i)) = (c.verb == "take" && f.event == "last", c.to.is_some(), subj.as_ref().is_some_and(|s| s.pron == "it"), if objs.len() == 1 { Some(0) } else { objs.iter().position(|o| !matches!(&o.amt, Amt::Unit(_, u) | Amt::AskUnit(u) if u.dims == dim("time")) && !(o.amt == Amt::Ask && o.noun == "time")) }) {
            let ask = c.adj.as_ref().is_some_and(|a| a.word == "long" && a.deg == Deg::Plain && a.by == Amt::Ask);
            let who = objs.remove(i);
            let g = match objs.pop() { Some(g) if !ask => Some(g), None if ask => Some(Np { amt: Amt::Ask, noun: "time".into(), known: true, ..Np::default() }), _ => None };
            if let (Some(g), true) = (g, objs.is_empty() && !matches!(&who.amt, Amt::Unit(..) | Amt::AskUnit(_))) { return self.time_needed(Some(who), g, pps, t) }
            return no("how long this takes was not understood");
        }
        let trades = f.event == "buy" || f.event == "sell";
        let coin = |n: &Np| matches!(&n.amt, Amt::Unit(_, u) | Amt::AskUnit(u) if u.dims == dim("money")) && n.noun.is_empty();
        let coin2 = |n: &Np| coin(n) || matches!(n.amt, Amt::Num(_)) && n.noun.is_empty() && n.of.is_none();
        // "How many hours does she sleep in 5 days?"
        if let (Wh::Amount, true, Some((w, long, every)), [o], Some(d)) = (c.wh, DOES.contains(&c.verb.as_str()), self.w.duty.clone(), objs.as_slice(), t.dur.clone()) { if let (Amt::AskUnit(u), 0, Per::No) = (&o.amt, o.more, &o.per) { if u.dims == dim("time") && o.noun.is_empty() && self.w.flows.is_empty() {
            if self.who(subj.as_ref())? != w || self.w.dutied != c.verb || c.not || !c.modal.is_empty() || t.per.is_some() || !t.clock.is_empty() || t.each || t.left || t.first || c.adj.is_some() { return no("how long this goes on in all was not understood") }
            let Some(x) = d.p.constant() else { return no("how long this goes on in all was not understood") };
            let times = &x / &every;
            // A week of work has five days or seven; of sleep it has seven
            if !times.is_int() || times >= int(7) && !self.w.daily && c.verb != "sleep" { return open("how many days this goes on was not said") }
            self.silent(pps, t)?;
            let (a, b) = (self.told_var("the time of one day", &Val::of(long, dim("time")))?, self.told_var("how many days", &Val::num(times))?);
            self.w.note(format!("the question: how long \"{}\" goes on in {}", c.verb, self.number(&d)));
            self.ask(a.mul(&b), Some(u.clone()), Form::Number, "");
            return Ok(());
        } } }
        // "He worked 32 hours"
        if t.dur.is_none() && c.wh == Wh::No && DOES.contains(&c.verb.as_str()) && !t.first && !t.left { if let [Np { amt: Amt::Unit(x, u), per, noun, more: 0, of: None, .. }] = objs.as_slice() { if u.dims == dim("time") && noun.is_empty() {
            let every = match (self.per_unit(per)?, t.per.clone()) { (Some((p, d)), None) if d == dim("time") => Some(p), (None, Some(p)) => Some(p), _ => None };
            if let Some(p) = every {
                let (long, x) = (x * &u.size, x.clone());
                let w = self.who(subj.as_ref())?;
                if c.not || !c.modal.is_empty() || t.joint || t.each || !t.clock.is_empty() || self.w.duty.is_some() || long >= p || w.len() != 1 { return no("how long somebody works was not understood") }
                self.silent(pps, t)?;
                self.w.heard.push(x);
                self.w.note(format!("{}: {} of \"{}\" in {}", self.calls(&w), self.number(&Val::of(long.clone(), dim("time"))), c.verb, crate::say::amount(&p, &dim("time"), None, "")));
                self.w.daily = c.advs.iter().any(|a| a.contains("every") || a.contains("each") || a == "daily");
                self.w.dutied = c.verb.clone();
                self.w.duty = Some((w, long, p));
                return Ok(());
            }
        } } }
        // "She reads for 2 hours every day": the time in which her work of a day goes on
        if let (Some(p), Some(d), true) = (t.per.clone(), t.dur.as_ref().and_then(|d| d.p.constant()), c.wh == Wh::No && objs.is_empty() && c.adj.is_none() && f.event != "last") {
            let w = self.who(subj.as_ref())?;
            if c.not || !c.modal.is_empty() || t.joint || t.each || !t.clock.is_empty() || self.w.duty.is_some() || d >= p || w.len() != 1 { return no("how long somebody does this was not understood") }
            self.silent(pps, t)?;
            self.w.note(format!("{}: {} in {}", self.calls(&w), self.number(&Val::of(d.clone(), dim("time"))), crate::say::amount(&p, &dim("time"), None, "")));
            self.w.daily = c.advs.iter().any(|a| a.contains("every") || a.contains("each") || a == "daily");
            self.w.dutied = c.verb.clone();
            self.w.duty = Some((w, d, p));
            return Ok(());
        }
        if t.dur.is_none() && t.per.is_none() && objs.len() == 1 && c.wh == Wh::No && ["work", "sleep", "rest"].contains(&c.verb.as_str()) && f.event != "last" { if let Some(i) = objs.iter().position(|o| matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("time")) && o.noun.is_empty() && o.of.is_none() && o.more == 0 && o.per == Per::No) {
            if let Amt::Unit(x, u) = objs.remove(i).amt { let v = Val::of(&x * &u.size, u.dims); self.w.heard.push(x); self.w.told.push(v.clone()); t.dur = Some(v) }
        } }
        if trades {
            for o in &mut objs {
                let (money, keep) = std::mem::take(&mut o.post).into_iter().partition(|p: &Pp| coin2(&p.np) && (p.prep == "for" || p.prep == "at"));
                o.post = keep;
                pps.extend(money);
            }
        }
        // "sells each bag for 2 euros": all bags, and the price is for one
        let mut every = false;
        if let (true, [o]) = (trades && c.wh == Wh::No, objs.as_mut_slice()) { if o.det == "each" && o.amt == Amt::No && !o.noun.is_empty() && o.of.is_none() { o.det = "the".into(); o.many = true; every = true } }
        let with = f.event == "share" && pps.iter().any(|p| p.prep == "with");
        let mut slots: Slots = vec![];
        let (mut oo, mut io) = (None, None);
        // "What will the flat cost us"
        if f.event == "cost" && objs.len() == 2 { if let Some(i) = objs.iter().position(|o| ["i", "me", "us", "him", "her", "them", "you"].contains(&o.pron.as_str())) { let o = objs.remove(i); self.who(Some(&o))?; } }
        if objs.len() == 2 { oo = objs.pop(); io = objs.pop() } else if objs.len() == 1 { oo = objs.pop() } else if !objs.is_empty() { return no("too many things for one verb") }
        for (name, from) in &f.slots {
            for x in from.split('/') {
                let got = match x {
                    "subj" => subj.take(),
                    "obj" => oo.take(),
                    "iobj" => io.take(),
                    p => {
                        let star = p.ends_with('*');
                        let i = pps.iter().position(|q| {
                            if q.prep != p.trim_end_matches('*') { return false }
                            if !trades || q.prep != "for" && q.prep != "at" { return true }
                            // A price for one is said with "each", "a kilo" or "at"; "for 8 euros" is the price of all
                            if !coin2(&q.np) { return name == "from" && q.np.amt == Amt::No }
                            star == (q.np.per != Per::No || t.each || every || q.prep == "at") && name != "from"
                        });
                        i.map(|i| pps.remove(i).np)
                    }
                };
                if let Some(n) = got { slots.push((name.trim_end_matches('!').into(), n)); break }
            }
        }
        // "started the year with 27 pupils"
        if oo.as_ref().is_some_and(|o| self.b.flag(&o.noun, "when") && o.amt == Amt::No && o.det != "a") {
            if oo.as_ref().is_some_and(|o| o.det == "each") { return no("how often this happens was not understood") }
            t.tags.push(oo.take().unwrap().noun) }
        if f.event == "part" { oo = None }
        // "How much profit does she make"
        if let Some((_, g)) = slots.iter().find(|s| s.0 == "goods" && asks(&s.1) && self.b.flag(&s.1.noun, "profit")) { let g = g.clone(); self.who(slots.iter().find(|s| s.0 == "who").map(|s| &s.1))?; return self.profit(&g, pps, t) }
        if subj.is_some() || oo.is_some() || io.is_some() { return no(format!("\"{}\" with these words was not understood", c.verb)) }
        for (name, _) in f.slots.iter().filter(|s| s.0.ends_with('!')) { if !slots.iter().any(|s| s.0 == name.trim_end_matches('!')) { return no(format!("\"{}\" with these words was not understood", c.verb)) } }
        let get = |s: &str| slots.iter().find(|x| x.0 == s).map(|x| x.1.clone());
        let said = |s: &str| f.slots.iter().find(|x| x.0 == s).map(|x| x.1.clone());
        if ["weigh", "hold", "need", "cost", "part", "place", "stay"].contains(&f.event.as_str()) && c.advs.iter().any(|a| self.says(a, "way")) { return no(format!("what \"{}\" changes was not understood", c.verb)) }
        // "How long does she need for 20 rows"
        if f.event == "need" && get("goods").is_none() && c.adj.as_ref().is_some_and(|a| a.word == "long" && a.deg == Deg::Plain && a.by == Amt::Ask) { return self.time_needed(get("who"), Np { amt: Amt::Ask, noun: "time".into(), known: true, ..Np::default() }, pps, t) }
        // "23 seats stay empty"
        if let (Some(a), "stay" | "remain", None, true) = (&c.adj, c.verb.as_str(), get("place"), get("goods").is_some() && a_state(self, c)) { let a = a.clone(); return self.sized(&a, pps, t) }
        if c.adj.is_some() && !["go", "last"].contains(&f.event.as_str()) { return no("how large that is was not understood here") }
        if c.to.is_some() && !["need", "last"].contains(&f.event.as_str()) { return no("what the part with \"to\" says was not understood") }
        if c.wh == Wh::When && !["start", "end"].contains(&f.event.as_str()) { return no("when this happens was not understood") }
        if c.wh == Wh::Which { return no("which one is asked was not understood") }
        // "works 6 hours every day": the day is nothing that is made
        if f.event == "do" && get("goods").is_some_and(|g| matches!(&g.amt, Amt::Unit(_, u) if u.dims == dim("time")) || self.b.flag(&g.noun, "when")) { return no("what is done here was not said") }
        if ["part", "note"].contains(&f.event.as_str()) && self.in_groups(get("who").as_ref(), pps, t)? { return Ok(()) }
        // What the word does to those that are there already is open
        if let (Wh::No, Some(g), false) = (c.wh, get("goods").filter(|g| matches!(g.amt, Amt::Num(_)) && (!g.noun.is_empty() || (g.more != 0 || ["collect", "find", "gather", "pick up"].contains(&c.verb.as_str())) && self.w.kind.is_some()) && g.of.is_none()), f.event == "pack") {
            let k = if g.noun.is_empty() { self.w.kind.clone().unwrap_or_default() } else { self.kind(&Np { amt: Amt::No, more: 0, ..g.clone() })? };
            let there: Vec<bool> = self.stocks(None, &k, None).into_iter().filter(|i| self.w.lines[*i].told.contains(&true)).map(|i| matches!(&self.w.lines[i].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].person)).collect();
            let from = |p: &Pp| (p.prep == "from" && !p.np.noun.is_empty() || ["under", "behind", "in"].contains(&p.prep.as_str()) && p.np.own.is_some()) && p.np.name.is_empty() && !self.b.person(&p.np.noun);
            let place = c.pps.iter().chain(c.objs.iter().flat_map(|o| &o.post)).any(from);
            let open = match c.verb.as_str() {
                "cook" | "fry" | "boil" | "roast" => !there.is_empty(),
                "count" => !there.is_empty() && g.more != 0,
                "plant" => there.contains(&true) && !["tree", "bush", "shrub"].contains(&k.noun.as_str()),
                "collect" | "find" | "gather" | "pick up" => there.contains(&true) && place,
                _ => false,
            };
            // Tom has 13 fish and "gives his 4 fish to Ann": then he had 4 and not 13
            if let (Some(_), Amt::Num(n), true) = (&g.own, &g.amt, g.more == 0 && !g.noun.is_empty()) {
                let mut all = self.stocks(None, &k, None).into_iter().filter(|i| self.w.lines[*i].told[0] && matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), kind } if self.w.ents[*h].person && *kind == k));
                if all.any(|i| self.known(self.w.lines[i].now()).is_some_and(|x| x != *n)) { return crate::refer::open(format!("whether these are all {} or only some was not said", show(&k, true))) }
            }
            if open { return no(format!("whether \"{}\" speaks of the {} that are counted already is open", c.verb, show(&k, true))) }
        }
        match f.event.as_str() {
            // What somebody keeps is there after all that was given away
            "have" => { t.left |= c.verb == "keep" && c.wh == Wh::No; let o = get("goods").into_iter().collect(); self.have(get("who"), o, pps, t) }
            // "The class started with 27 pupils", "he ended up with 12"
            "begin" | "finally" => { if t.first || t.left { return no("when that was is open") } if f.event == "begin" { t.first = true } else { t.now = true } let o = get("goods").into_iter().collect(); self.have(get("who"), o, pps, t) }
            "stay" | "place" if get("place").as_ref().is_some_and(|p| p.det == "each" || p.det == "every" || p.amt != Amt::No) || get("place").is_none() && pps.iter().any(|p| ["in", "on", "at", "under"].contains(&p.prep.as_str()) && (p.np.det == "each" || p.np.det == "every" || matches!(p.np.amt, Amt::Num(_)) && !p.np.noun.is_empty() && self.b.fact(&p.np.noun, "when").is_none() && !self.b.flag(&p.np.noun, "when"))) => {
                // "On each bench sit 3 pigeons"
                let Some(o) = get("goods") else { return no("what is there was not said") };
                // "Two thirds of the cows are grazing. How many are grazing?": not all that are there
                if asks(&o) && self.w.parts.iter().any(|p| p.what.split(' ').next().is_some_and(|w| w == c.verb || self.b.verb(w).iter().any(|v| self.b.senses[v.0].word == c.verb))) { return no("which part is asked was not understood") }
                if !matches!(o.amt, Amt::Num(_) | Amt::Ask | Amt::Unit(..) | Amt::AskUnit(_)) || !c.modal.is_empty() || c.not || f.event == "stay" { return no("how many are there was not said") }
                let p = match get("place") { Some(p) => p, None => { let i = pps.iter().position(|p| ["in", "on", "at", "under"].contains(&p.prep.as_str()) && (p.np.det == "each" || p.np.det == "every" || matches!(p.np.amt, Amt::Num(_)))).unwrap(); pps.remove(i).np } };
                if o.and.len() > 1 {
                    if !pps.is_empty() || !o.and.iter().all(|x| matches!(x.amt, Amt::Num(_)) && x.post.is_empty()) { return no("how many are there was not said") }
                    for x in &o.and { self.in_each(Some(x), &p, pps, t)? }
                    self.w.kind = None;
                    return Ok(());
                }
                self.in_each(Some(&o), &p, pps, t)
            }
            "stay" | "place" => {
                let Some(o) = get("goods") else { return no("what is there was not said") };
                if !matches!(o.amt, Amt::Num(_) | Amt::Ask | Amt::Some | Amt::Unit(..) | Amt::AskUnit(_)) || !c.modal.is_empty() { return no("how many are there was not said") }
                t.left |= f.event == "stay";
                self.exist(get("place"), o, pps, t)
            }
            "note" if c.advs.iter().any(|a| self.says(a, "way")) => no(format!("what \"{}\" changes was not understood", c.verb)),
            "note" => {
                // Nothing here changes what is there. An amount of money that somebody goes out with is what he has
                if let Some(i) = pps.iter().position(|p| p.prep == "with" && coin(&p.np)) { let m = pps.remove(i).np; t.clock.clear(); return self.have(get("who"), vec![m], pps, t) }
                if get("who").is_some_and(|w| w.pron != "it") { self.who(get("who").as_ref())?; }
                if c.wh != Wh::No || t.joint || c.not { return no("what this says was not understood") }
                if t.dur.is_some() && t.per.is_some() { return no("how long this goes on in all was not understood") }
                if let Some(d) = t.dur.clone() {
                    let v = self.told_var(&format!("the time of \"{}\"", c.verb), &d)?;
                    let f = Flow { event: "note".into(), verb: c.verb.clone(), who: self.subject.clone(), slots: vec![("time".into(), v, Kind::default())], tags: vec![], habit: false, to: vec![], clock: None };
                    self.w.flows.push(f);
                }
                self.w.note(if t.dur.is_some() { "this goes on for that time".into() } else { "nothing changes".to_string() });
                self.silent(pps, t)
            }
            "room" => self.room(get("goods"), pps, t),
            "crowd" => {
                // "Two adults and four children go to the museum"
                let Some(g) = get("goods") else { return no("who goes was not said") };
                // "A family of two adults and three children"
                let set = g.of.clone().filter(|o| self.b.flag(&g.noun, "group") && o.and.len() > 1 && matches!(g.amt, Amt::No) && g.own.is_none());
                let all = match &set { Some(o) => o.and.clone(), None if g.and.is_empty() => vec![g.clone()], None => g.and.clone() };
                if all.iter().any(|n| !matches!(n.amt, Amt::Num(_)) || n.of.is_some() || n.noun.is_empty()) || c.wh != Wh::No || !t.plain() && t.clock.is_empty() || c.not { return no("who goes was not understood") }
                // Where somebody was before, those who come are more, and that is another event
                if !pps.iter().all(|p| ["to", "on", "by", "with", "at", "for"].contains(&p.prep.as_str())) || c.advs.iter().any(|a| !self.says(a, "when") && !self.says(a, "mid")) { return no("who goes was not understood") }
                for n in &all { let k = self.kind(n)?; if self.w.lines.iter().any(|l| matches!(&l.key, Key::Stock { kind, .. } if self.covers(kind, &k) || self.covers(&k, kind))) { return no("who goes was not understood") } }
                self.silent(pps, t)?;
                if set.is_some() || all.len() > 1 { let e = self.sort(&Kind { noun: if set.is_some() { g.noun.clone() } else { "person".into() }, marks: vec![] }); self.w.ents[e].many = true; self.w.ents[e].person = true; self.bind("they", e); self.subject = vec![e] }
                for n in &all { let q = self.qty(n)?; self.there(&q)?; self.extras(n, &q)?; let s = self.much(&q.v, &q.kind); self.w.note(format!("{s} are there")) }
                Ok(())
            }
            "mix" => self.mixed(get("who"), get("goods"), get("with"), pps, t),
            "stream" => self.stream(get("goods"), get("rate"), pps, t),
            "part" => self.part_verb(get("who"), pps, t),
            "cost" => {
                let (Some(s), Some(o)) = (get("what"), get("bill")) else { return no("what has this price was not said") };
                self.priced(Some(s), &o, pps, t)
            }
            "weigh" => {
                let Some(o) = get("amount") else { return no("the weight was not said") };
                // "weighs three times as much", "weighs 3 kg more"
                if let (true, Some(_)) = (matches!(o.amt, Amt::Times(_)) || o.more != 0 && (asks(&o) || matches!(o.amt, Amt::Unit(..))), &c.subj) {
                    if o.per != Per::No || o.of.is_some() { return no("how much it weighs was not understood") }
                    let a = Adj { word: "heavy".into(), deg: if o.more != 0 { Deg::More } else { Deg::As }, by: if o.more != 0 { o.amt.clone() } else { Amt::No }, times: if let Amt::Times(r) = &o.amt { Some(r * &int(1)) } else { None }, than: o.than.clone(), ..Adj::default() };
                    if o.more < 0 { return no("how much less it weighs was not understood") }
                    return self.sized(&a, pps, t);
                }
                // "Six bags weigh 150 kg. How much do 10 bags weigh?": all bags weigh the same
                if let Some((n, x)) = get("what").and_then(|n| if let Amt::Num(x) = n.amt.clone() { Some((n, x)) } else { None }).filter(|(n, _)| !n.noun.is_empty() && !self.b.person(&n.noun) && !t.each && n.more == 0) {
                    if !t.plain() || !(asks(&o) || matches!(o.amt, Amt::Unit(..)) && o.more == 0) || c.not { return no("how much they weigh was not understood") }
                    let k = self.kind(&Np { amt: Amt::No, ..n.clone() })?;
                    // A bag of rice tells nothing about bags of flour, nor a small box about big ones
                    let all: Vec<usize> = (0..self.w.ents.len()).filter(|i| self.w.ents[*i].noun == k.noun).collect();
                    let same: Vec<usize> = all.iter().copied().filter(|i| self.w.ents[*i].marks == k.marks).collect();
                    let same = if same.is_empty() { all.into_iter().filter(|i| k.marks.iter().all(|m| self.w.ents[*i].marks.contains(m))).collect() } else { same };
                    let e = match same.as_slice() { [] if asks(&o) => return open("what one of them weighs was not said"), [] => self.sort(&k), [e] => *e, _ => return no("which of them weigh so much is open") };
                    if self.maybe_other(&Kind { noun: self.w.ents[e].noun.clone(), marks: self.w.ents[e].marks.clone() }, &k) { return open("whether the others weigh as much was not said") }
                    self.w.heard.push(x.clone());
                    let i = self.attr(e, "weight")?;
                    let all = self.level(i, false).times(&x);
                    self.silent(pps, t)?;
                    if asks(&o) {
                        let u = if let Amt::AskUnit(u) = &o.amt { if u.dims != dim("mass") { return no("the question asks for another measure") } Some(u.clone()) } else { None };
                        self.w.note(format!("the question: the weight of {}", self.much(&Val::num(x), &k)));
                        self.ask(all, u, Form::Number, "");
                        self.w.eqs.last_mut().unwrap().from = From::Assumed(format!("One {} weighs as much as the other.", show(&k, false)));
                        return Ok(());
                    }
                    let q = self.qty(&Np { noun: String::new(), per: Per::No, ..o.clone() })?;
                    if q.v.dims != dim("mass") { return no("this measures something else") }
                    if o.per == Per::Each {
                        // "Four crates weigh 35 kg each"
                        self.w.note(format!("the weight of one {}: {}", show(&k, false), self.number(&q.v)));
                        self.there(&Q { v: Val::num(x), kind: k })?;
                        self.w.lines[i].told[0] = true;
                        let one = self.level(i, false);
                        return self.equal(&one, &q.v);
                    }
                    if o.per != Per::No { return no("how much they weigh was not understood") }
                    self.w.note(format!("the weight of {}", self.much(&Val::num(x), &k)));
                    self.w.lines[i].told[0] = true;
                    return self.assume(&all, &q.v, &format!("One {} weighs as much as the other.", show(&k, false)));
                }
                // "There are 24 crates. Each weighs 35 kg. How much do the crates weigh?": all of them
                if let Some(n) = get("what").filter(|n| asks(&o) && n.many && n.amt == Amt::No && !n.noun.is_empty() && !self.b.person(&n.noun) && n.and.is_empty() && !t.each && n.det != "each") {
                    let k = self.kind(&n)?;
                    let own: Vec<usize> = (0..self.w.ents.len()).filter(|i| self.w.ents[*i].noun == k.noun && self.w.lines.iter().any(|l| matches!(&l.key, Key::Attr { of, what } if of == i && what == "weight"))).collect();
                    let Some(x) = self.count(&k) else { return open(format!("how many {} there are was not said", show(&k, true))) };
                    let [e] = own.as_slice() else { return open("what one of them weighs was not said") };
                    if !t.plain() || t.left || t.first || c.not || self.w.ents[*e].marks != k.marks || !matches!(&o.amt, Amt::Ask | Amt::AskUnit(_)) || matches!(&o.amt, Amt::AskUnit(u) if u.dims != dim("mass")) { return no("how much they weigh was not understood") }
                    self.silent(pps, t)?;
                    let i = self.attr(*e, "weight")?;
                    let all = self.level(i, false).mul(&x);
                    self.w.note(format!("the question: the weight of all {}", show(&k, true)));
                    let all = { let y = self.unknown("the weight of all of them", &dim("mass")); self.assume(&y, &all, &format!("One {} weighs as much as the other.", show(&k, false)))?; y };
                    self.ask(all, if let Amt::AskUnit(u) = &o.amt { Some(u.clone()) } else { None }, Form::Number, "");
                    return Ok(());
                }
                // "Tilda weighs 40 kg with her rucksack": both together
                let mut s = get("what");
                let mut with = None;
                let load = |p: &Pp| (p.prep == "with" || p.prep == "in" && p.np.own.is_some()) && !p.np.noun.is_empty() && !number_in(&p.np) && !self.b.flag(&p.np.noun, "when");
                if let Some(i) = pps.iter().position(load) { with = Some(pps.remove(i).np) }
                if let Some(x) = &mut s { if let Some(i) = x.post.iter().position(load) { if with.is_some() { return no("what is weighed together was not understood") } with = Some(x.post.remove(i).np) } }
                if let Some(mut x) = with {
                    if !t.plain() || t.joint || t.left || t.first || c.not || o.per != Per::No || o.more != 0 { return no("what is weighed together was not understood") }
                    let post = std::mem::take(&mut x.post);
                    if post.iter().any(|p| number_in(&p.np)) { return no("what is weighed together was not understood") }
                    let e = self.who(s.as_ref())?;
                    let y = self.thing(&x)?;
                    if e.len() != 1 || e[0] == y { return no("what is weighed together was not understood") }
                    let (i, j) = (self.attr(e[0], "weight")?, self.attr(y, "weight")?);
                    let both = self.plus(&self.level(i, false), &self.level(j, false), 1)?;
                    self.w.named.retain(|n| n.1 != x.noun);
                    self.silent(pps, t)?;
                    self.beside = Beside::Attr("weight".into());
                    self.w.note(format!("{} and {} together", self.calls(&e), self.call(y)));
                    let q = self.qty(&Np { noun: if asks(&o) { String::new() } else { o.noun.clone() }, ..o.clone() })?;
                    if asks(&o) && !matches!(&o.amt, Amt::AskUnit(_)) { self.w.asks.pop(); self.ask(both, None, Form::Number, ""); return Ok(()) }
                    if q.v.dims != dim("mass") { return no("this measures something else") }
                    return self.equal(&both, &q.v);
                }
                let e = self.who(get("what").as_ref())?;
                self.silent(pps, t)?;
                let kind = match get("what") { Some(n) if n.det == "a" && self.b.flag(&n.noun, "mass") && !asks(&o) => Some(self.kind(&n)?), _ => None };
                self.attribute(&e, "weight", &o, t)?;
                if let (Some(k), [x]) = (kind, e.as_slice()) {
                    // "A cheese weighs 400 g": so much cheese is there
                    let l = self.attr(*x, "weight")?;
                    let v = self.level(l, false);
                    let i = self.start(None, &k, &v.dims);
                    self.w.lines[i].lv = vec![v];
                    self.w.lines[i].told = vec![true];
                    self.w.kind = Some(k);
                }
                Ok(())
            }
            "hold" if get("goods").is_some_and(|g| matches!(g.amt, Amt::Part(_)) && g.of.is_none()) => { let (Some(s), Some(g)) = (get("what"), get("goods")) else { return no("what holds what was not said") }; self.made_of(&s, &g, pps, t) }
            "hold" => self.hold(get("what"), get("goods"), pps, t),
            "fit" => {
                let (Some(g), Some(b)) = (get("goods"), get("what")) else { return no("what fits where was not said") };
                self.in_each(Some(&g), &Np { det: "each".into(), amt: Amt::No, ..b }, pps, t)
            }
            "need" => self.need(get("who"), get("goods"), pps, t),
            "pay" => self.pay(get("who"), get("bill"), get("goods"), pps, t),
            "tender" => self.tender(get("who"), get("hand"), pps, t),
            "change_back" => {
                self.who(get("who").as_ref())?;
                match get("amount") { Some(o) if asks(&o) => self.change_asked(pps, t), Some(o) if matches!(o.amt, Amt::Unit(..) | Amt::Num(_)) && c.wh == Wh::No => {
                    let q = self.cash(&o)?;
                    self.silent(pps, t)?;
                    let v: Vec<Val> = self.w.flows.iter().filter(|f| f.event == "tender").map(|f| f.slots[0].1.clone()).collect();
                    let [v] = v.as_slice() else { return no("with what was paid was not said") };
                    self.w.note(format!("the change: {}", self.number(&q.v)));
                    self.equal(&q.v, v)
                }
                    _ => no("what came back was not understood") }
            }
            "share" => { self.w.shared_with = with; self.share(get("who"), get("goods"), get("among"), pps, t) }
            "pack" => self.packed(get("who"), get("goods"), get("into"), pps, t),
            "fill" => self.fill(get("who"), get("boxes"), get("goods"), pps, t),
            "sold" => { self.who(get("who").as_ref())?; self.sold(get("goods"), get("packs"), pps, t) }
            "cut" => self.cut(get("who"), get("what"), get("into"), pps, t),
            "trim" => self.trim(get("who"), get("amount"), pps, t),
            "change" if get("who").is_some() => { self.who(get("who").as_ref())?; self.vary(get("what"), get("by"), get("to"), said("up").as_deref() == Some("1"), said("of"), pps, t) }
            "change" => self.vary(get("what"), get("by"), get("to"), said("up").as_deref() == Some("1"), said("of"), pps, t),
            "go" => self.go(get("who"), get("way"), pps, t),
            "do" if c.verb == "take" && c.wh == Wh::No && get("goods").is_some_and(|g| self.kind(&g).is_ok_and(|k| !self.stocks(None, &Kind { marks: vec![], ..k }, None).is_empty())) => no("what \"take\" does here was not understood"),
            "do" if self.idle(get("goods").as_ref(), pps, t) => { self.who(get("who").as_ref())?; self.silent(pps, t) }
            "do" => self.work(get("who"), get("goods"), pps, t),
            "start" | "end" => self.starts(f.event == "start", get("what"), pps, t),
            "last" => self.lasts_verb(get("what"), get("dur"), pps, t),
            // "makes 5 equal bunches": from what she has
            "make" if get("goods").is_some_and(|g| matches!(g.amt, Amt::Num(_)) && g.of.is_none() && g.marks.iter().any(|m| ["equal", "even", "equal-sized"].contains(&m.as_str())) && !self.w.kind.as_ref().is_none_or(|k| k.noun == g.noun)) && c.wh == Wh::No => {
                let mut g = get("goods").unwrap();
                g.marks.retain(|m| !["equal", "even", "equal-sized"].contains(&m.as_str()));
                t.even = true;
                self.packed(get("who"), Some(Np { pron: "them".into(), many: true, known: true, ..Np::default() }), Some(g), pps, t)
            }
            // "makes 7 bouquets of 12 roses": from the roses that are there
            "make" if c.wh == Wh::No && get("goods").is_some_and(|g| matches!(g.amt, Amt::Num(_)) && !g.noun.is_empty() && g.of.as_ref().is_some_and(|o| matches!(o.amt, Amt::Num(_)) && !o.noun.is_empty() && self.kind(o).is_ok_and(|k| !self.stocks(None, &k, Some(&Dims::new())).is_empty()))) => {
                let g = get("goods").unwrap();
                let o = Np { amt: Amt::No, det: "the".into(), many: true, ..(**g.of.as_ref().unwrap()).clone() };
                t.even = true;
                self.packed(get("who"), Some(o), Some(g), pps, t)
            }
            "save" | "earn" if c.verb == "save" && (!pps.is_empty() || get("goods").is_some_and(|g| !g.post.is_empty())) => no("what is saved here was not understood"),
            "make" | "gain" | "sell" | "buy" if self.idle(get("goods").as_ref(), pps, t) => { self.who(get("who").as_ref())?; self.silent(pps, t) }
            _ => self.happen(f, &slots, pps, t),
        }
    }
    /// "How many bottles must we open", "how many pages will be used": enough of them for all
    fn enough(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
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
    fn in_groups(&mut self, who: Option<&Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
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
    fn mixed(&mut self, who: Option<Np>, a: Option<Np>, b: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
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
    fn stream(&mut self, goods: Option<Np>, rate: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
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
    fn idle(&mut self, g: Option<&Np>, pps: &[Pp], t: &When) -> bool {
        let Some(g) = g.filter(|g| self.c.tense == Tense::Now && !self.c.perfect && self.c.wh == Wh::No && t.plain() && !t.joint && g.many && g.det.is_empty() && !g.noun.is_empty() && !number_in(g) && !self.c.not) else { return false };
        if pps.iter().any(|p| number_in(&p.np)) { return false }
        let Ok(k) = self.kind(g) else { return false };
        self.w.note(format!("{} are spoken of, and no amount", show(&k, true)));
        self.w.kind = Some(k);
        true
    }
    /// Is an amount not yet known because it is asked?
    pub fn is_asked(&self, v: &Val) -> bool {
        v.p.vars().iter().any(|x| self.w.vars[*x].name == ASKED) || v.p == Poly::default()
    }
}
