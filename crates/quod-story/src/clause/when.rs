//! When, how long, how often, and the small words of a clause.
use super::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, Dims};
use crate::world::*;
use quod_num::Rat;

/// When, how long, how often, and the small words of a clause
#[derive(Clone, Debug, Default)]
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
/// The places and persons to whom, from whom or where something goes on
pub(super) fn a_state(r: &Reader, c: &Clause) -> bool {
    c.adj.as_ref().is_some_and(|a| a.deg == Deg::Plain && a.by == Amt::No && r.b.sense(&a.word, "adj").is_some_and(|s| s.has("state")))
}
impl Reader<'_> {
    pub(super) fn when(&mut self, pps: &mut Vec<Pp>) -> R<When> {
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
            if self.b.flag(&n.noun, "when") && n.amt == Amt::No && n.of.is_none() && !(p.prep == "for" && n.nth == Some(1)) { if let Some(k) = n.nth { if self.w.asking { return no(format!("which {} this is was not understood", n.noun)) } t.tags.push(format!("number {k}")) } t.gone |= n.marks.iter().any(|m| m == "last"); t.ahead |= n.marks.iter().any(|m| m == "next"); t.tags.push(n.noun.clone()); t.tags.extend(n.marks.iter().cloned()); continue }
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
}
