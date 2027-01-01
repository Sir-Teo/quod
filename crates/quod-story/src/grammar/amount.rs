//! Amounts: shares, units, measures, and the nouns behind a number.
use super::parts::*;
use super::words::*;
use crate::lex::{int, Kind};
use crate::words::{Form, Noun, Unit};
use quod_num::Rat;

impl<'a> Grammar<'a> {
    /// Marks and a noun: "small red cups"
    pub(super) fn nouns(&self, i: usize) -> Ways<(Vec<String>, Noun)> {
        let mut r = vec![];
        let mut marks: Vec<String> = vec![];
        for j in i..(i + 4).min(self.t.len()) {
            let t = &self.t[j];
            if self.is(j, "ones one") {
                r.push(((marks.clone(), Noun { one: "one".into(), many: t.w == "ones", known: true }), j + 1));
                break;
            }
            if t.k != Kind::Word || has(CLOSED, &t.w) || has(PREPS, &t.w) && !self.b.known_noun(&t.w) || self.is(j, "percent % times half halves third thirds quarter quarters") || t.w.strip_suffix('s').is_some_and(|w| crate::lex::ORDINALS[4..].contains(&w)) { break }
            // A name is no thing
            if !(t.cap && !t.first && !self.b.known_noun(&t.w)) {
                // "A crate can hold 20 bottles" is about a crate and no can
                let may = t.w == "can" && !marks.is_empty() && self.t.get(j + 1).is_some_and(|n| n.k == Kind::Word && self.b.verb(&n.w).iter().any(|(_, f)| *f == Form::Base) && !has(PREPS, &n.w));
                // "9 take the bus": nine of them take it, and there are no nine "take"
                let does = j == i && i > 0 && self.is(j + 1, "the a an") && self.num(i - 1).is_some() && !self.b.known_noun(&t.w) && !t.w.ends_with('s') && self.b.verb(&t.w).iter().any(|(_, f)| *f == Form::Base);
                let may = may || does;
                if !may { for n in self.b.noun(&t.w) { r.push(((marks.clone(), n), j + 1)) } }
            }
            let nouns = self.b.noun(&t.w);
            // "Sales tax": a noun of two words, of which the first is a plural
            if let Some(n) = self.t.get(j + 1).filter(|n| n.k == Kind::Word) { let two = format!("{} {}", t.w, n.w); if nouns.iter().any(|n| n.many) && self.b.known_noun(&two) { for n in self.b.noun(&two) { r.push(((marks.clone(), n), j + 2)) } } }
            let plural = !nouns.is_empty() && nouns.iter().all(|n| n.many);
            let shape = self.b.verb(&t.w).iter().any(|(_, f)| matches!(f, Form::Done | Form::Ing));
            let mark = self.b.is(&t.w, "adj") || !nouns.is_empty() && !plural || shape;
            if !mark || has(PREPS, &t.w) || self.b.is(&t.w, "adv") && !self.b.is(&t.w, "adj") { break }
            marks.push(nouns.first().map_or(t.w.clone(), |n| n.one.clone()));
        }
        r
    }
    /// Three quarters, a third, 40 percent, twice
    pub(super) fn part(&self, i: usize) -> Option<(Rat, usize)> {
        let below = |i: usize| -> Option<i64> {
            Some(match self.w(i) {
                "half" | "halves" => 2, "third" | "thirds" => 3, "quarter" | "quarters" => 4,
                w => match self.t.get(i)?.k {
                    Kind::Ordinal(n) if n > 3 => n,
                    _ => (4..13).find(|n| w.strip_suffix('s').is_some_and(|w| crate::lex::ORDINALS[*n as usize] == w))?,
                },
            })
        };
        if self.w(i) == "half" { return Some((Rat::frac(1, 2), i + 1)) }
        if self.is(i, "twice double") { return Some((int(2), i + 1)) }
        if let Some(n) = self.num(i) {
            if self.is(i + 1, "percent %") { return Some((&n / &int(100), i + 2)) }
            if self.w(i + 1) == "times" { return Some((n, i + 2)) }
            if n.is_int() && n < int(20) { if let Some(d) = below(i + 1) { return Some((&n / &int(d), i + 2)) } }
            if !n.is_int() && n < int(1) && self.t[i].w.contains('/') { return Some((n, i + 1)) }
        }
        if self.is(i, "a the") { if let Some(d) = below(i + 1) { return Some((Rat::frac(1, d), i + 2)) } }
        None
    }
    pub(super) fn units(&self, i: usize) -> Vec<(Unit, usize)> {
        let mut v = vec![];
        for n in (1..=5).rev() {
            if i + n > self.t.len() { continue }
            let s = self.t[i..i + n].iter().map(|t| t.w.as_str()).collect::<Vec<_>>().join("_");
            let u = self.b.unit(&s);
            if !u.is_empty() { v.extend(u.iter().map(|u| (u.clone(), i + n))); break }
        }
        v
    }
    /// 3 kg, half an hour, a week, an hour and a half
    pub(super) fn measure(&self, i: usize) -> Ways<(Rat, Unit)> {
        let mut r = vec![];
        let mut put = |n: Rat, j: usize| for (u, k) in self.units(j) {
            let half = self.w(k) == "and" && self.w(k + 1) == "a" && self.is(k + 2, "half quarter");
            if half { r.push(((&n + &Rat::frac(1, if self.w(k + 2) == "half" { 2 } else { 4 }), u), k + 3)) } else { r.push(((n.clone(), u), k)) }
        };
        if let Some(n) = self.num(i) { put(n, i + 1) }
        if self.is(i, "a an") { put(int(1), i + 1) }
        if self.w(i) == "half" && self.is(i + 1, "a an") { put(Rat::frac(1, 2), i + 2) }
        // "a quarter of an hour", "three quarters of an hour"
        if self.is(i, "a one") && self.w(i + 1) == "quarter" && self.w(i + 2) == "of" && self.is(i + 3, "a an") { put(Rat::frac(1, 4), i + 4) }
        if self.is(i, "three") && self.w(i + 1) == "quarters" && self.w(i + 2) == "of" && self.is(i + 3, "a an") { put(Rat::frac(3, 4), i + 4) }
        if self.w(i) == "half" { put(Rat::frac(1, 2), i + 1) }
        // 2 hours (and) 30 minutes, 5 euros 20 cents
        for (x, k) in r.clone() {
            let k = if self.w(k) == "and" { k + 1 } else { k };
            if let (Some(n), Some((u, e))) = (self.num(k), self.units(k + 1).into_iter().find(|u| u.0.dims == x.1.dims && u.0.size < x.1.size)) {
                let sum = &(&x.0 * &x.1.size) + &(&n * &u.size);
                return vec![((&sum / &x.1.size, x.1), e)];
            }
        }
        r
    }
}
