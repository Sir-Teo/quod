//! Numbers that are looked for: two with a sum and a difference, three that follow each other, one that something was done to.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::Dims;
use crate::world::*;
use quod_num::Rat;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Puzzle {
    pub nums: Vec<Val>,
    /// The first is known to be the largest
    pub sorted: bool,
    /// What has become of the one number
    pub now: Option<Val>,
    /// They are neighbours, so none is told apart but by its size
    pub row: bool,
}
impl Reader<'_> {
    fn a_number(&mut self, name: &str) -> Val {
        let v = self.unknown(name, &Dims::new());
        if let Some(x) = self.w.vars.last_mut() { x.signed = true }
        v
    }
    /// A plain number that is told
    fn plain_number(&mut self, n: &Np) -> R<Option<Val>> {
        let Amt::Num(x) = &n.amt else { return Ok(None) };
        if !n.noun.is_empty() || n.of.is_some() || n.per != Per::No || !n.post.is_empty() || !n.rel.is_empty() || !n.and.is_empty() || n.other { return Ok(None) }
        self.w.heard.push(x.clone());
        Ok(Some(self.told_var("a number that is told", &Val::num(x.clone()))?))
    }
    pub fn puzzle(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let number = |n: &Np| n.noun == "number" && n.own.is_none() && n.rel.is_empty() && n.post.is_empty();
        let going = self.w.puzzle.is_some();
        if !going && !c.subj.iter().chain(&c.objs).chain(pps.iter().map(|p| &p.np)).any(|n| number(n) || n.of.as_ref().is_some_and(|o| number(o))) { return Ok(false) }
        // Only a story of numbers and nothing else
        if !self.w.lines.is_empty() || !self.w.flows.is_empty() || c.not || !t.plain() || !c.modal.is_empty() && c.modal != "must" { return if going { no("what this does to the number was not understood") } else { Ok(false) } }
        if c.wh != Wh::No { return if going { self.number_asked(pps, t) } else { Ok(false) } }
        let mut p = self.w.puzzle.clone().unwrap_or_default();
        let Some(s) = c.subj.clone() else { return Ok(false) };
        let count = |n: &Np| match &n.amt { Amt::Num(x) if number(n) => x.to_i64().filter(|x| (2..8).contains(x)), _ => None };
        if c.verb == "be" {
            let what = ["sum", "difference", "total"].iter().find(|w| s.noun == **w).copied();
            if let (Some(what), [o], None) = (what, c.objs.as_slice(), &c.adj) {
                if !pps.is_empty() || s.det != "the" || !s.marks.is_empty() || s.amt != Amt::No { return Ok(false) }
                match (&s.of, &s.own) {
                    (Some(n), None) if p.nums.is_empty() && count(n).is_some() => if !self.some_numbers(n, count(n).unwrap(), &mut p)? { return Ok(false) },
                    (None, Some(x)) if x.pron == "their" && p.nums.len() > 1 => {}
                    (Some(x), None) if (["them", "these"].contains(&x.pron.as_str()) || number(x) && ["the", "these"].contains(&x.det.as_str())) && p.nums.len() > 1 => {}
                    (None, None) if p.nums.len() > 1 => {}
                    _ => return Ok(false),
                }
                let Some(v) = self.plain_number(o)? else { return if going { no("what this says about the numbers was not understood") } else { Ok(false) } };
                let x = if what == "difference" {
                    if p.nums.len() != 2 || p.sorted || p.row { return no("what the difference is taken of was not understood") }
                    p.sorted = true;
                    self.plus(&p.nums[0], &p.nums[1], -1)?
                } else { self.sum(&p.nums)? };
                self.w.note(format!("the {} of the numbers is {}", if what == "total" { "sum" } else { what }, self.number(&v)));
                self.equal(&x, &v)?;
                self.w.puzzle = Some(p);
                return Ok(true);
            }
            // "One of them is 12 bigger than the other", "one of two numbers is 9 more than the other", "one of them is 12"
            let one = matches!(&s.amt, Amt::Num(x) if *x == int(1)) && (s.of.as_ref().is_none_or(|o| ["them", "these"].contains(&o.pron.as_str()) || number(o))) && (s.noun.is_empty() || s.noun == "number");
            if one && pps.is_empty() {
                if p.nums.is_empty() { let Some(o) = s.of.as_ref().filter(|o| count(o) == Some(2)) else { return Ok(false) }; self.w.heard.push(int(2)); if !self.some_numbers(o, 2, &mut p)? { return Ok(false) } }
                self.w.heard.push(int(1));
                if p.nums.len() != 2 || p.sorted || p.row { return no("which of the numbers this is was not understood") }
                let other = |n: Option<&Np>| n.is_some_and(|n| n.other && n.amt == Amt::No && n.own.is_none() && (n.noun.is_empty() || n.noun == "number"));
                let [o] = c.objs.as_slice() else { return no("what this says about the numbers was not understood") };
                let more = match &c.adj {
                    Some(a) if a.deg == Deg::More && a.by == Amt::No && a.times.is_none() && other(a.than.as_deref()) && o.more == 0 => match a.word.as_str() { "big" | "large" | "great" | "high" => 1, "small" | "low" => -1, _ => return no("what this says about the numbers was not understood") },
                    None if o.more != 0 && other(o.than.as_deref()) => i64::from(o.more),
                    None if o.more == 0 && o.than.is_none() => 0,
                    _ => return no("what this says about the numbers was not understood"),
                };
                // "One of them is 3 times the other"
                if matches!(o.amt, Amt::Times(_)) { return no("what this says about the numbers was not understood") }
                let Some(v) = self.plain_number(&Np { than: None, more: 0, ..o.clone() })? else { return no("what this says about the numbers was not understood") };
                if more == 0 {
                    p.sorted = false;
                    self.w.note(format!("one of the numbers is {}", self.number(&v)));
                    self.equal(&p.nums[0].clone(), &v)?;
                    // From now on the talk is about the other one
                    p.nums.remove(0);
                    p.now = None;
                    self.w.puzzle = Some(p);
                    return Ok(true);
                }
                self.w.note(format!("the larger number is {} more than the smaller", self.number(&v)));
                let x = self.plus(&p.nums[0], &p.nums[1], -1)?;
                self.equal(&x, &v)?;
                p.sorted = true;
                self.w.puzzle = Some(p);
                return Ok(true);
            }
            // "A quarter of a number is 13"
            if let (Amt::Part(r) | Amt::Times(r), [o], None, true, false) = (&s.amt, c.objs.as_slice(), &c.adj, pps.is_empty(), going) {
                let n = s.of.as_deref().or(s.than.as_deref());
                if !n.is_some_and(|n| number(n) && n.det == "a" && n.amt == Amt::No && n.marks.is_empty()) || s.more != 0 || r.is_zero() { return Ok(false) }
                let Some(v) = self.plain_number(o)? else { return Ok(false) };
                let x = self.a_number("the number");
                self.w.heard.push(r.clone());
                self.w.note(format!("{} is that share or that many times of the number", self.number(&v)));
                self.equal(&x.times(r), &v)?;
                p.nums = vec![x];
                self.w.puzzle = Some(p);
                return Ok(true);
            }
            // "The result is 31"
            if let (true, [o], None, Some(x)) = (["result", "answer"].contains(&s.noun.as_str()) && s.own.is_none() && s.of.is_none(), c.objs.as_slice(), &c.adj, p.now.clone()) {
                if !pps.is_empty() { return no("what the result is was not understood") }
                let Some(v) = self.plain_number(o)? else { return no("what the result is was not understood") };
                if p.nums.len() != 1 || p.now == Some(p.nums[0].clone()) { return no("what was done to the number was not understood") }
                self.w.note(format!("then it is {}", self.number(&v)));
                self.equal(&x, &v)?;
                p.now = None;
                self.w.puzzle = Some(p);
                return Ok(true);
            }
        }
        // "Two numbers add up to 50"
        if let ("add up to", [o], true) = (c.verb.as_str(), c.objs.as_slice(), pps.is_empty()) {
            let n = if p.nums.is_empty() { let Some(n) = count(&s) else { return Ok(false) }; self.w.heard.push(int(n)); if !self.some_numbers(&s, n, &mut p)? { return Ok(false) } true } else { s.pron == "they" && p.nums.len() > 1 };
            if !n { return no("which numbers these are was not understood") }
            let Some(v) = self.plain_number(o)? else { return Ok(false) };
            self.w.note(format!("the sum of the numbers is {}", self.number(&v)));
            let x = self.sum(&p.nums)?;
            self.equal(&x, &v)?;
            self.w.puzzle = Some(p);
            return Ok(true);
        }
        // "I think of a number"
        if let ("think of" | "choose" | "pick", [n], false, true) = (c.verb.as_str(), c.objs.as_slice(), going, pps.is_empty()) {
            if !number(n) || n.det != "a" || n.amt != Amt::No || !n.marks.is_empty() || n.many { return Ok(false) }
            self.start_number(&mut p);
            self.w.puzzle = Some(p);
            return Ok(true);
        }
        self.done_to_number(p, &s, pps, number)
    }
    fn start_number(&mut self, p: &mut Puzzle) {
        let x = self.a_number("the number");
        p.nums = vec![x.clone()];
        p.now = Some(x);
        self.w.note("a number that is not known".into());
    }
    fn some_numbers(&mut self, n: &Np, k: i64, p: &mut Puzzle) -> R<bool> {
        let marks: Vec<&str> = n.marks.iter().map(String::as_str).filter(|m| *m != "whole" && *m != "different").collect();
        self.w.heard.push(int(k));
        match marks.as_slice() {
            [] => { if k != 2 { return Ok(false) } let a = self.a_number("the first number"); let b = self.a_number("the second number"); p.nums = vec![a, b]; }
            // The largest first
            ["consecutive"] => {
                let x = self.whole("the smallest number");
                if let Some(v) = self.w.vars.last_mut() { v.signed = true }
                p.nums = (0..k).rev().map(|i| Val { p: x.p.add(&crate::solve::Poly::num(int(i)), &int(1)), dims: Dims::new() }).collect();
                p.row = true;
                p.sorted = true;
                self.w.note("each of them is one more than the one before".into());
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    /// "double it", "add 7", "7 is subtracted": one step after the other
    fn done_to_number(&mut self, mut p: Puzzle, s: &Np, pps: &mut Vec<Pp>, number: impl Fn(&Np) -> bool) -> R<bool> {
        let c = self.c;
        let bad = || no("what is done to the number was not understood");
        let verb = c.verb.as_str();
        if !["double", "triple", "halve", "add", "subtract", "multiply", "divide"].contains(&verb) || c.adj.is_some() || c.to.is_some() { return if p.nums.is_empty() { Ok(false) } else { bad() } }
        // What the verb is done to: "a number is doubled", "it", or nothing said
        let it = |n: &Np| n.pron == "it" || number(n) && n.amt == Amt::No && n.marks.is_empty() && !n.many;
        let mut rest: Vec<Np> = if c.passive { vec![s.clone()] } else { c.objs.clone() };
        rest.retain(|n| !it(n));
        if p.nums.is_empty() { if !(c.passive && number(s) && s.det == "a" && s.amt == Amt::No && s.marks.is_empty() && !s.many) { return Ok(false) } self.start_number(&mut p) }
        if p.nums.len() != 1 { return bad() }
        let Some(x) = p.now.clone() else { return bad() };
        // "to it", "from the result"
        let by = pps.iter().position(|q| q.prep == "by").map(|i| pps.remove(i).np);
        pps.retain(|q| !(["to", "from"].contains(&q.prep.as_str()) && (it(&q.np) || ["result", "answer"].contains(&q.np.noun.as_str()))));
        if !pps.is_empty() { return bad() }
        let by = match (verb, by, rest.as_slice()) { ("add" | "subtract", None, [n]) => Some(n.clone()), ("multiply" | "divide", Some(n), []) => Some(n), ("double" | "triple" | "halve", None, []) => None, _ => return bad() };
        let by = match by { Some(n) => { let Some(v) = self.plain_number(&n)? else { return bad() }; Some(v) } None => None };
        let v = match (verb, by) {
            ("double", _) => x.times(&int(2)),
            ("triple", _) => x.times(&int(3)),
            ("halve", _) => x.times(&Rat::frac(1, 2)),
            ("add", Some(b)) => self.plus(&x, &b, 1)?,
            ("subtract", Some(b)) => self.plus(&x, &b, -1)?,
            ("multiply", Some(b)) => x.mul(&b),
            ("divide", Some(b)) => self.ratio(&x, &b)?,
            _ => return bad(),
        };
        for w in self.w.vars.iter_mut().rev().take(1) { if verb == "divide" { w.signed = true } }
        self.w.note(format!("the number so far: {verb}"));
        p.now = Some(v);
        self.w.puzzle = Some(p);
        Ok(true)
    }
    fn number_asked(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let p = self.w.puzzle.clone().unwrap();
        let bad = || no("which number is asked was not understood");
        if c.verb != "be" || t.joint || t.now || t.left { return bad() }
        if p.now.is_some() { return open("what the result is was not said") }
        // "Which numbers are they?"
        let all: Vec<&Np> = c.objs.iter().chain(&c.subj).filter(|n| !asks(n) || n.noun == "number").collect();
        if let (Wh::Which, true) = (c.wh, p.sorted) {
            if all.iter().any(|n| n.pron != "they" && !(n.noun == "number" && n.many && n.amt == Amt::No)) || !pps.is_empty() || c.adj.is_some() { return bad() }
            self.w.note("the question: the numbers".into());
            for v in &p.nums { self.ask(v.clone(), None, Form::Number, "") }
            return Ok(true);
        }
        if c.wh != Wh::Amount { return bad() }
        let mut words: Vec<String> = c.adj.iter().map(|a| a.word.clone()).collect();
        // "of them", "of the numbers"
        pps.retain(|q| !(q.prep == "of" && (q.np.pron == "them" || q.np.noun == "number" && q.np.det == "the" && !number_in(&q.np))));
        if !pps.is_empty() { return bad() }
        let mut other = false;
        for n in all {
            if n.pron == "it" { continue }
            if n.pron == "they" || n.many || number_in(n) || n.of.as_ref().is_some_and(|o| o.pron != "them" && o.noun != "number") || !(n.noun == "number" || n.noun.is_empty() || n.noun == "one") || n.own.as_ref().is_some_and(|o| o.pron != "my") { return bad() }
            other |= n.other;
            words.extend(n.marks.iter().cloned());
        }
        let has = |w: &[&str]| words.iter().any(|x| w.contains(&x.as_str()));
        let big = has(&["larger", "largest", "bigger", "biggest", "greater", "greatest", "large", "big", "great", "highest", "higher", "high"]);
        let small = has(&["smaller", "smallest", "small", "lowest", "lower", "low", "least"]);
        let middle = has(&["middle"]);
        if words.len() > 1 || words.len() != usize::from(big) + usize::from(small) + usize::from(middle) { return bad() }
        let v = match p.nums.as_slice() {
            [x] if words.is_empty() => x,
            [a, ..] if big && p.sorted => a,
            [.., b] if small && p.sorted => b,
            [_, b, _] if middle && p.row => b,
            _ => return bad(),
        };
        if other && p.nums.len() != 1 { return bad() }
        self.w.note("the question: this number".into());
        self.ask(v.clone(), None, Form::Number, "");
        Ok(true)
    }
}
