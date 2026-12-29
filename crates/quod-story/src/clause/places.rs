//! Phrases with a preposition that no rule took.
use super::*;
use crate::grammar::*;
use crate::refer::*;
use crate::world::*;

pub(super) fn where_told(c: &Clause) -> Vec<String> {
    fn of(p: &Pp, v: &mut Vec<String>) { if ["in", "on", "at", "to", "from", "into", "by", "near", "under", "inside", "behind"].contains(&p.prep.as_str()) && p.np.amt == Amt::No && !(p.np.noun.is_empty() && p.np.name.is_empty()) { v.push(if p.np.noun.is_empty() { p.np.name.clone() } else { p.np.noun.clone() }) } }
    let mut v = vec![];
    for p in &c.pps { of(p, &mut v) }
    for n in c.objs.iter().chain(&c.subj).flat_map(|n| n.and.iter().chain([n])) { for p in &n.post { of(p, &mut v) } }
    v
}
impl Reader<'_> {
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
}
