//! Two who help each other with the same work: "one hose and another", "the second one alone", and how many are needed to be
//! done in time. What so many workers need is read in `time.rs`.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, Dims};
use crate::world::*;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Crew {
    /// The work, as a verb and its thing
    pub task: (String, String),
    /// So many of one kind need so long
    pub hands: Option<(Kind, Val, Val)>,
    /// One of them alone: what he is called, and how long he needs
    pub solo: Vec<(String, Val)>,
    /// All of them together
    pub both: Option<Val>,
    pub joined: bool,
}
fn time(n: &Np) -> bool {
    matches!(&n.amt, Amt::Unit(_, u) if u.dims == dim("time")) && n.noun.is_empty() && n.of.is_none() && n.more == 0 && n.per == Per::No && n.and.is_empty()
}
const NEED: [&str; 2] = ["need", "take"];
/// One of them as the account names him
fn said(n: &str) -> String {
    match n { "number 1" => "the first one".into(), "number 2" => "the second one".into(), "number 3" => "the third one".into(), "other" => "the other one".into(), _ if n.starts_with(|c: char| c.is_uppercase()) || n.contains("number") || n.starts_with("the ") => n.into(), _ => format!("the {n}") }
}
impl Reader<'_> {
    fn labour(&self, v: &str) -> bool {
        self.b.sense("work", "together").is_some_and(|s| s.has(v))
    }
    /// The work of a clause, if no number is in it
    fn task(&self, c: &Clause) -> Option<(String, String)> {
        if !self.labour(&c.verb) || c.not || c.objs.len() > 1 || c.adj.is_some() || c.to.is_some() || !c.objs.iter().all(|o| o.amt == Amt::No && !o.many && !o.other && o.nth.is_none() && !number_in(o)) { return None }
        Some((c.verb.clone(), c.objs.first().filter(|o| o.pron.is_empty()).map_or(String::new(), |o| format!("{} {}", o.marks.join(" "), o.noun).trim().to_string())))
    }
    /// The same work, or one that is only called "it" or "the job"
    fn same_task(a: &(String, String), b: &(String, String)) -> bool {
        (a.0 == b.0 || ["finish", "do"].contains(&b.0.as_str())) && (a.1 == b.1 || b.1.is_empty() || ["job", "work"].contains(&b.1.as_str()))
    }
    /// One of them: a name, "the other", "the first one", "a second tap"
    fn one_hand(&self, n: &Np) -> Option<String> {
        if n.of.is_some() || !n.and.is_empty() || n.many || n.more != 0 && !n.another || !n.rel.is_empty() { return None }
        if !n.name.is_empty() { return Some(n.name.clone()) }
        if let Some(k) = n.nth { return Some(format!("number {k}")) }
        if n.other || n.det == "another" || n.another { return Some("other".into()) }
        if !n.pron.is_empty() { return None }
        let own = n.own.is_some() && self.b.person(&n.noun);
        let one = n.det == "a" || matches!(&n.amt, Amt::Num(x) if *x == int(1)) || own || self.b.person(&n.noun) && n.det == "the" || !n.marks.is_empty() && n.det == "the";
        (one && matches!(n.amt, Amt::No | Amt::Num(_)) && !n.noun.is_empty()).then(|| format!("{} {}", n.marks.join(" "), n.noun).trim().to_string())
    }
    pub fn crew(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if c.not { return Ok(false) }
        if c.wh != Wh::No { return if self.w.labour.is_some() { self.crew_asked(pps, t) } else { Ok(false) } }
        // "if they work together", "working at the same speed"
        if let (Some(w), "work", true) = (&self.w.labour, c.verb.as_str(), c.objs.is_empty() && c.to.is_none() && self.w.asking) {
            if !(t.joint || t.even) || !t.plain() || c.subj.as_ref().is_some_and(number_in) || w.solo.is_empty() && !t.even { return no("how they work was not understood") }
            self.silent(pps, t)?;
            if t.joint { self.w.labour.as_mut().unwrap().joined = true }
            self.w.note("they do it at the same time".into());
            return Ok(true);
        }
        if !c.modal.is_empty() || c.passive || c.adj.is_some() || !t.clock.is_empty() || t.per.is_some() || t.each || t.left { return Ok(false) }
        let Some(s) = &c.subj else { return Ok(false) };
        let going = self.w.labour.is_some();
        // "needs 6 hours to clear the snow", "digs a trench in 6 days", "alone takes 6 hours"
        let (task, long) = if NEED.contains(&c.verb.as_str()) {
            let [o] = c.objs.as_slice() else { return Ok(false) };
            let bare = going && matches!(o.amt, Amt::Num(_)) && o.noun.is_empty() && o.more == 0 && o.of.is_none();
            if !time(o) && !bare || t.dur.is_some() { return Ok(false) }
            let task = match &c.to { Some(v) if v.pps.iter().all(|p| !number_in(&p.np)) => self.task(v), Some(_) => None, None if going => Some(Default::default()), None => None };
            let Some(task) = task else { return if going { no("this work was not understood") } else { Ok(false) } };
            let o = if bare { let Some(u) = self.w.units.iter().find(|u| u.dims == dim("time")).cloned() else { return Ok(false) }; let Amt::Num(x) = &o.amt else { return Ok(false) }; self.w.heard.push(x.clone()); Np { amt: Amt::Unit(x.clone(), u), ..Np::default() } } else { o.clone() };
            (task, self.qty(&o)?.v)
        } else {
            let (Some(task), Some(v)) = (self.task(c), t.dur.clone()) else { return Ok(false) };
            if v.dims != dim("time") { return Ok(false) }
            (task, v)
        };
        // Who works at which speed is read elsewhere too, by names and numbers of workers: both ways are gone
        if !going && self.pick(2) == 0 { return Ok(false) }
        t.dur = None;
        let mut w = self.w.labour.clone().unwrap_or_default();
        if going && task != Default::default() && !Self::same_task(&w.task, &task) { return no("whether this is the same work was not said") }
        if !going { w.task = task }
        let counted = matches!(&s.amt, Amt::Num(x) if x.is_int() && *x > int(1)) && !s.noun.is_empty() && s.of.is_none() && s.more == 0 && !s.other;
        if counted && t.joint {
            // "Two machines together finish an order in 4 hours"
            if s.amt != Amt::Num(int(2)) || w.both.is_some() { return no("who works with whom was not understood") }
            self.w.heard.push(int(2));
            self.silent(pps, t)?;
            self.w.note(format!("together the two need {}", self.number(&long)));
            w.both = Some(self.told_var("how long they need together", &long)?);
        } else if counted {
            if w.hands.is_some() || w.both.is_some() || !w.solo.is_empty() { return no("who works with whom was not understood") }
            let q = self.qty(s)?;
            self.silent(pps, t)?;
            let n = self.told_var(&show(&q.kind, true), &q.v)?;
            let v = self.told_var("how long they need", &long)?;
            self.w.note(format!("{} need {}", self.much(&q.v, &q.kind), self.number(&long)));
            w.hands = Some((q.kind, n, v));
        } else if s.pron == "they" || s.and.len() == 2 && t.joint {
            if w.both.is_some() || !t.joint { return no("who works with whom was not understood") }
            self.silent(pps, t)?;
            self.w.note(format!("together they need {}", self.number(&long)));
            w.both = Some(self.told_var("how long they need together", &long)?);
        } else {
            let Some(name) = self.one_hand(s) else { return if going { no("who does this was not understood") } else { Ok(false) } };
            if t.joint { return no("who works with whom was not understood") }
            if !s.name.is_empty() || self.b.person(&s.noun) { self.who(Some(s))?; }
            self.silent(pps, t)?;
            if w.solo.iter().any(|x| x.0 == name) || w.solo.len() > 3 { return no("who does this was not understood") }
            self.w.note(format!("{} alone needs {}", said(&name), self.number(&long)));
            let v = self.told_var(&format!("how long {} needs", said(&name)), &long)?;
            w.solo.push((name, v));
        }
        self.w.labour = Some(w);
        Ok(true)
    }
    /// Who needs so long does this part of the work in one minute
    fn speed_of(&mut self, name: &str, long: &Val) -> R<Val> {
        let v = self.unknown(name, &crate::words::join(&Dims::new(), &long.dims, -1));
        self.equal(&v.mul(long), &Val::num(int(1)))?;
        Ok(v)
    }
    /// How long the whole work takes, if this part is done in one minute
    fn lasts(&mut self, part: &Val) -> R<Val> {
        let v = self.unknown("how long it takes", &dim("time"));
        self.equal(&v.mul(part), &Val::num(int(1)))?;
        Ok(v)
    }
    fn crew_asked(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let w = self.w.labour.clone().unwrap();
        let what = || no("what is asked about this work was not understood");
        if c.wh != Wh::Amount || !t.clock.is_empty() || t.per.is_some() || t.left || t.each { return what() }
        if let Some(x) = &c.to { if self.task(&Clause { pps: vec![], ..(**x).clone() }).is_none_or(|x| !Self::same_task(&w.task, &x)) { return no("whether this is the same work was not said") } }
        if !NEED.contains(&c.verb.as_str()) && c.verb != "do" && self.task(c).is_none_or(|x| !Self::same_task(&w.task, &x)) { return what() }
        // "How many workers would it take to dig it in 3 days?"
        if let (Some(o), Some((k, n, long))) = (c.objs.iter().chain(&c.subj).find(|o| asks(o) && !o.noun.is_empty() && o.amt == Amt::Ask && self.b.unit(&o.noun).is_empty()), &w.hands) {
            if o.more != 0 { return what() }
            let k2 = self.kind(o)?;
            if k2 != *k { return what() }
            let mut dur = t.dur.take();
            if let Some(x) = &c.to { let mut own = x.pps.clone(); if let Some(i) = own.iter().position(|p| p.prep == "in" && time(&p.np)) { if dur.is_some() { return what() } dur = Some(self.qty(&own.remove(i).np)?.v) } if !own.is_empty() { return what() } }
            let Some(v) = dur else { return no("in what time it has to be done was not said") };
            if c.objs.iter().chain(&c.subj).any(|x| !asks(x) && number_in(x)) { return what() }
            self.silent(pps, t)?;
            let v = self.told_var("the time there is", &v)?;
            let m = self.whole(&show(k, true));
            self.assume(&m.mul(&v), &n.mul(long), "All of them work equally fast.")?;
            self.w.note(format!("the question: how many {} do it in that time", show(k, true)));
            self.ask(m, None, Form::Number, &k.noun);
            return Ok(true);
        }
        let asked = c.objs.iter().chain(&c.subj).any(|o| matches!(&o.amt, Amt::AskUnit(u) if u.dims == dim("time")) && o.more == 0 && o.of.is_none()) || c.adj.as_ref().is_some_and(|a| a.word == "long" && a.deg == Deg::Plain && matches!(&a.by, Amt::Ask));
        if !asked || t.dur.is_some() { return what() }
        let s: Vec<&Np> = c.subj.iter().chain(&c.objs).filter(|n| !asks(n) && (n.pron != "it" || !NEED.contains(&c.verb.as_str()))).collect();
        self.silent(pps, t)?;
        let unit = self.asked_unit();
        // How much of the work is done in one minute
        let mut each = vec![];
        for (n, v) in &w.solo { each.push(self.speed_of(&format!("the part that {} does in a minute", said(n)), v)?) }
        let two = w.both.clone();
        let v = if let [s] = s.as_slice() { if let (Some(x), Some(two), [(known, _)]) = (self.one_hand(s), &two, w.solo.as_slice()) {
            // "How long does the second one alone take?"
            if x == *known || self.w.labour.as_ref().is_some_and(|w| w.joined) || t.joint { return what() }
            let all = self.speed_of("the part they do together in a minute", two)?;
            let r = self.plus(&all, &each[0], -1)?;
            Some(self.lasts(&r)?)
        } else { None } } else { None };
        let v = match v {
            Some(v) => v,
            None => {
                if two.is_some() || each.len() < 2 { return what() }
                if !(t.joint || w.joined) { return no("whether they do this one after the other is open") }
                let all = match s.as_slice() { [] => true, [s] => s.det == "both" && each.len() == 2 || s.pron == "they" || s.and.len() == each.len() && s.and.iter().all(|n| self.one_hand(n).is_some_and(|x| w.solo.iter().any(|y| y.0 == x))) || ["the", "all"].contains(&s.det.as_str()) && s.many && s.amt == Amt::No || matches!(&s.amt, Amt::Num(x) if *x == int(each.len() as i64)), _ => false };
                if !all { return what() }
                let r = self.sum(&each)?;
                self.lasts(&r)?
            }
        };
        self.w.note("the question: how long that takes, by what is done of it in the same time".into());
        self.ask(v, unit, Form::Number, "");
        Ok(true)
    }
}
