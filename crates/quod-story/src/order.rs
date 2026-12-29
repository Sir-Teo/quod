//! What comes before what: a stock or a size is told at a moment, and what happens lies before that moment or after it.
use crate::clause::When;
use crate::grammar::Tense;
use crate::refer::*;
use crate::world::*;

/// Where something that happens lies, seen from the amount that was told
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase { After, Before, Ahead }

const WEEK: &str = "monday tuesday wednesday thursday friday saturday sunday";
fn day(tags: &[String]) -> Option<usize> {
    let v: Vec<usize> = tags.iter().filter_map(|t| WEEK.split(' ').position(|d| d == t)).collect();
    if let [d] = v.as_slice() { Some(*d) } else { None }
}
impl Reader<'_> {
    fn dated(&self, t: &When) -> bool {
        !t.clock.is_empty() || t.tags.iter().any(|x| self.b.flag(x, "when") || self.says(x, "when") || x.parse::<i64>().is_ok())
    }
    /// Two ways to order the same clause: the same choice for every stock that it changes
    fn either(&mut self) -> Phase {
        if self.phase.is_none() { self.phase = Some(if self.pick(2) == 0 { Phase::After } else { Phase::Before }) }
        self.phase.unwrap_or(Phase::After)
    }
    /// Before or after the amount that was told. `size`: a length, a price; not something that is counted
    pub fn phase(&mut self, i: usize, t: &When, size: bool) -> R<Phase> {
        let c = self.c;
        let l = self.w.lines[i].clone();
        if !l.told.contains(&true) { return if t.ahead && c.wh == crate::grammar::Wh::No { Ok(Phase::Ahead) } else { Ok(Phase::After) } }
        let past = c.tense == Tense::Past || c.perfect;
        // "Before that he found 9", "it has risen by 9 degrees since the morning"
        if (t.earlier || !self.since.is_empty()) && c.wh == crate::grammar::Wh::No {
            if l.changed || l.lv.len() > 1 || l.past && !self.since.is_empty() { return no("before or after which moment this happened is open") }
            self.w.lines[i].lately = Some((self.w.now, true));
            return Ok(Phase::Before)
        }
        let old = c.perfect && c.tense == Tense::Past;
        let p = if t.ahead || c.tense == Tense::Will { Phase::Ahead }
            else if c.cause { if past { Phase::Before } else { return no("what this reason changes was not understood") } }
            else if l.later > 0 && past { return no("whether this happened before is open") }
            else if l.later > 0 && !t.now { Phase::Ahead }
            else if !past { Phase::After }
            else if l.past {
                if let (Some(a), Some(b)) = (day(&l.tags), day(&t.tags)) { if b < a { return no("which of these days comes first is open") } }
                if old && !self.dated(t) { self.either() } else { Phase::After }
            }
            else if t.gone || old || c.advs.iter().any(|a| self.says(a, "done")) { Phase::Before }
            else if l.stands { if t.then || t.now { Phase::After } else { Phase::Before } }
            else if l.lately == Some((self.w.now, true)) { Phase::Before }
            else if l.sooner > 0 || c.perfect || self.dated(t) || size { self.either() }
            else { Phase::After };
        // "He bought 5 and lost 3 yesterday": was the first one also yesterday?
        let early = p == Phase::Before;
        if l.lately.is_some_and(|x| x.0 == self.w.now && x.1 != early) && past { return no("whether both happened at that time is open") }
        self.w.lines[i].lately = Some((self.w.now, early));
        Ok(p)
    }
    /// A new level of a quantity. `turn`: from the level before to the one after, or back
    pub fn step(&mut self, i: usize, p: Phase, tags: &[String], turn: impl FnOnce(&mut Self, &Val, bool) -> R<Val>) -> R<()> {
        let end = if p == Phase::Before { self.w.lines[i].lv[0].clone() } else { self.w.lines[i].lv[self.w.lines[i].lv.len() - 1].clone() };
        let v = turn(self, &end, p == Phase::Before)?;
        let l = &mut self.w.lines[i];
        l.changed = true;
        if p == Phase::Before {
            l.lv.insert(0, v);
            l.told.insert(0, false);
            l.sooner += 1;
            for x in &mut l.at { x.0 += 1 }
            l.at.extend(self.since.iter().map(|t| (0, t.clone())));
        } else {
            l.lv.push(v);
            l.told.push(false);
            if p == Phase::Ahead { l.later += 1 }
            let n = l.lv.len() - 1;
            l.at.extend(tags.iter().map(|t| (n, t.clone())));
        }
        Ok(())
    }
    /// "How warm was it in the night": the level that belongs to the day or the hour of the question
    pub fn level_at(&mut self, i: usize, t: &When) -> R<Val> {
        let l = self.w.lines[i].clone();
        if t.first { return Ok(l.lv[0].clone()) }
        if t.now { return if self.c.tense == Tense::Past && l.lv.len() > 1 { no("which moment is asked was not understood") } else { Ok(l.now().clone()) } }
        let days: Vec<&String> = t.tags.iter().filter(|x| self.b.flag(x, "when") || self.says(x, "when")).collect();
        if !days.is_empty() && (l.lv.len() > 1 || !l.at.is_empty()) {
            self.heeded.set(true);
            let hit: Vec<usize> = (0..l.lv.len()).filter(|k| days.iter().all(|d| l.at.iter().any(|x| x.0 == *k && x.1 == **d))).collect();
            if let [k] = hit.as_slice() { return Ok(l.lv[*k].clone()) }
            if hit.is_empty() && t.gone && l.sooner == 1 && l.lv.len() == 2 { return Ok(l.lv[0].clone()) }
            // The parts of a day follow each other: the last thing that was told holds for all later ones
            const PARTS: &str = "morning noon midday lunchtime afternoon evening night";
            let part = |x: &str| PARTS.split(' ').position(|p| x.ends_with(p));
            let last = l.at.iter().filter(|x| x.0 == l.lv.len() - 1).filter_map(|x| part(&x.1)).max();
            if let ([d], Some(last), true) = (days.as_slice(), last, hit.is_empty() && l.later == 0 && !t.gone) {
                let first = l.at.iter().filter_map(|x| part(&x.1)).min();
                if part(d).is_some_and(|d| d > last || last == 6 && d == 0 && first > Some(0)) { return Ok(l.now().clone()) }
            }
            let late = days.iter().all(|x| self.b.flag(x, "late") || self.says(x, "late"));
            return if hit.is_empty() && late && l.later == 0 && !t.gone { Ok(l.now().clone()) } else { no("which moment is asked was not understood") };
        }
        if l.later > 0 { return if self.c.tense == Tense::Will { Ok(l.lv[l.lv.len() - 1].clone()) } else { no("whether the time before or after is asked is open") } }
        if self.c.tense == Tense::Past && l.sooner > 0 && !l.past { return if l.lv.len() == 2 { Ok(l.lv[0].clone()) } else { no("which moment is asked was not understood") } }
        Ok(l.now().clone())
    }
}
