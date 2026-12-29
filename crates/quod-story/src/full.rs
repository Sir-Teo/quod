//! Shortened speech in full: "8 red and 5 blue crayons" are 8 red crayons and 5 blue crayons. Each rule puts back words that
//! English leaves out or moves, and nothing else; what the sentence means is read after that, by the same grammar as ever.
use crate::lex::{int, Kind, Sentence, Token};
use crate::words::Book;

fn word(w: &str) -> Token {
    Token { w: w.into(), raw: w.into(), k: Kind::Word, cap: false, first: false }
}
struct Line<'a> { t: Vec<Token>, b: &'a Book }
impl Line<'_> {
    fn w(&self, i: usize) -> &str { self.t.get(i).filter(|t| !matches!(t.k, Kind::Num(_))).map_or("", |t| &t.w) }
    fn is(&self, i: usize, all: &str) -> bool { let w = self.w(i); !w.is_empty() && all.split(' ').any(|x| x == w) }
    fn num(&self, i: usize) -> bool { self.t.get(i).is_some_and(|t| t.num().is_some()) }
    fn stop(&self, i: usize) -> bool { i >= self.t.len() || self.is(i, ", and ;") }
    fn many(&self, i: usize) -> bool { self.b.noun(self.w(i)).iter().any(|n| n.many && n.known) }
    /// One noun, or a colour and a noun, behind a number
    fn noun(&self, i: usize) -> Option<usize> {
        if self.many(i) { return Some(i) }
        (self.b.is(self.w(i), "adj") && self.many(i + 1)).then_some(i + 1)
    }
    fn when(&self, i: usize) -> bool { self.b.noun(self.w(i)).iter().any(|n| self.b.flag(&n.one, "when")) }
    /// "8 red, 5 blue and 12 green crayons"
    fn colours(&mut self) {
        let Some(end) = (0..self.t.len()).find(|i| self.num(*i) && self.b.is(self.w(i + 1), "adj") && self.many(i + 2)) else { return };
        // "3 red, 5 green and 4 yellow balls in a bag": all of them are in it, and the grammar reads that as it stands
        if self.is(end + 3, "in on at under inside") { return }
        let noun = self.t[end + 2].clone();
        let mut at = vec![];
        let mut i = end;
        while let Some(j) = i.checked_sub(3).map(|j| if self.is(i - 1, "and") && self.is(i - 2, ",") { j.saturating_sub(1) } else { j }) {
            let bare = self.num(j) && self.b.is(self.w(j + 1), "adj") && self.b.verb(self.w(j + 1)).is_empty() && self.stop(j + 2);
            if !bare { break }
            at.push(j + 2);
            i = j;
        }
        for i in at { self.t.insert(i, noun.clone()) }
    }
    /// "340 visitors on Saturday and 125 fewer on Sunday": 215 visitors on Sunday
    fn fewer(&mut self, notes: &mut Vec<String>) {
        for i in 0..self.t.len() {
            if !(self.num(i) && self.is(i + 1, "fewer less") && self.is(i + 2, "on in") && self.when(i + 3) && self.stop(i + 4)) { continue }
            let Some(a) = (0..i).rev().find(|a| self.num(*a) && self.noun(a + 1).is_some_and(|n| self.is(n + 1, "on in") && self.when(n + 2))) else { continue };
            let n = self.noun(a + 1).unwrap();
            let (x, y) = (self.t[a].num().unwrap().clone(), self.t[i].num().unwrap().clone());
            let v = &x - &y;
            if v.is_neg() || !(a + 1..i).all(|k| !self.num(k)) { return }
            notes.push(format!("{} fewer than {}: {}", crate::say::number(&y), crate::say::number(&x), crate::say::number(&v)));
            let thing = self.t[a + 1..=n].to_vec();
            self.t[i] = Token { w: v.to_string(), raw: v.to_string(), k: Kind::Num(v), cap: false, first: false };
            self.t.splice(i + 1..i + 2, thing);
            return;
        }
    }
    /// "has 6 floors and 22 rooms on every floor": 6 floors with 22 rooms each
    fn every(&mut self) {
        for i in 0..self.t.len() {
            if !(self.num(i) && self.is(i + 2, "and") && self.num(i + 3) && self.is(i + 5, "on in at") && self.is(i + 6, "every each")) { continue }
            let same = self.b.noun(self.w(i + 1)).iter().any(|a| a.many && self.b.noun(self.w(i + 7)).iter().any(|b| !b.many && a.one == b.one));
            if !same || !self.many(i + 4) || !self.stop(i + 8) { continue }
            self.t[i + 2] = word("with");
            self.t.drain(i + 5..i + 8);
            self.t.insert(i + 5, word("each"));
            return;
        }
    }
    /// "The Smiths": a family, and one name
    fn family(&mut self) {
        let mut i = 0;
        while i + 1 < self.t.len() {
            let x = &self.t[i + 1];
            let name = self.is(i, "the") && x.cap && x.k == Kind::Word && x.w.len() > 3 && x.w.ends_with('s') && !self.b.knows(&x.w) && !self.t.get(i + 2).is_some_and(|n| n.cap);
            if name { let raw = format!("The {}", x.raw); let first = self.t[i].first; self.t.splice(i..i + 2, [Token { w: raw.to_lowercase(), raw, k: Kind::Word, cap: true, first }]); }
            i += 1;
        }
    }
    /// "runs 4 km on each of 5 days", "eats 70 g of food twice a day": how much that is in all, or in one day
    fn times(&mut self, notes: &mut Vec<String>) {
        for i in 0..self.t.len() {
            let days = self.is(i, "on") && self.is(i + 1, "each every") && { let k = if self.is(i + 2, "of") { i + 3 } else { i + 2 }; self.num(k) && self.is(k + 1, "days mornings evenings afternoons nights weekdays") };
            let often = (self.is(i, "twice") || self.num(i) && self.is(i + 1, "times")) && { let k = if self.is(i, "twice") { i + 1 } else { i + 2 }; self.is(k, "a every each per") && self.is(k + 1, "day week month year hour") };
            if !days && !often { continue }
            // The amount stands before it, with nothing but its own words in between
            let Some(a) = (i.saturating_sub(5)..i).rev().find(|a| self.num(*a)) else { return };
            if a + 1 == i || (a + 1..i).any(|k| self.is(k, ", and to in on at from for with than each a") || self.t[k].mark()) || a > 0 && (self.is(a - 1, "than least most about") || self.num(a - 1)) { return }
            let (n, cut) = if days { let k = if self.is(i + 2, "of") { i + 3 } else { i + 2 }; (self.t[k].num().unwrap().clone(), i..k + 2) } else if self.is(i, "twice") { (int(2), i..i + 1) } else { (self.t[i].num().unwrap().clone(), i..i + 2) };
            let x = self.t[a].num().unwrap().clone();
            let all = &x * &n;
            notes.push(format!("{} times {}: {}", crate::say::number(&n), crate::say::number(&x), crate::say::number(&all)));
            self.t[a].w = all.to_string();
            self.t[a].raw = self.t[a].w.clone();
            self.t[a].k = Kind::Num(all);
            self.t.drain(cut);
            return;
        }
    }
    /// "How long is the bridge in metres?": how many metres long is it
    fn measure(&mut self) {
        let n = self.t.len();
        if n < 5 || !self.is(0, "how") || !self.is(n - 2, "in") || self.b.unit(self.w(n - 1)).is_empty() || self.b.sense(self.w(1), "adj").is_none_or(|s| s.get("of").is_none()) { return }
        if self.b.unit(self.w(n - 1)).iter().any(|u| u.dims == crate::words::dim("time") || u.dims == crate::words::dim("money")) { return }
        let unit = self.t.pop().unwrap();
        self.t.pop();
        self.t.insert(1, word("many"));
        self.t.insert(2, unit);
    }
    /// "What is the total weight of the crates?": how much do they weigh together
    fn weight(&mut self) {
        if !self.is(0, "what") || !self.is(1, "is was") || !self.is(2, "the") { return }
        let total = self.is(3, "total combined");
        let k = if total { 4 } else { 3 };
        if !self.is(k, "weight cost price") || !self.is(k + 1, "of") || self.t.iter().any(|t| t.mark()) { return }
        let rest: Vec<Token> = self.t[k + 2..].to_vec();
        let Some(last) = rest.last() else { return };
        let many = self.b.noun(&last.w).iter().any(|n| n.many && n.known);
        let counted = rest[0].num().is_some();
        if !many || !counted && rest[0].w != "the" && rest[0].w != "all" || !counted && self.w(k) != "weight" { return }
        let (was, verb) = (self.is(1, "was"), if self.is(k, "weight") { "weigh" } else { "cost" });
        let mut v = vec![word("how"), word("much"), word(if was { "did" } else { "do" })];
        v[0].first = true;
        v.extend(rest);
        v.push(word(verb));
        self.t = v;
    }
    /// "14 points in the first game, 9 in the second": points, and in the second game
    fn row(&mut self) {
        let Some(a) = (0..self.t.len()).find(|a| self.num(*a) && self.b.noun(self.w(a + 1)).iter().any(|n| n.many) && self.is(a + 2, "in on") && self.is(a + 3, "the") && self.is(a + 4, "first") && !self.stop(a + 5) && self.b.known_noun(self.w(a + 5)) && self.stop(a + 6)) else { return };
        let (thing, game) = (self.t[a + 1].clone(), self.t[a + 5].clone());
        let mut i = a + 6;
        while i < self.t.len() {
            if self.num(i) && self.is(i + 1, "in on") && self.is(i + 2, "the") && (self.is(i + 3, "second third last next") || matches!(self.t.get(i + 3).map(|t| &t.k), Some(Kind::Ordinal(_)))) && self.stop(i + 4) {
                self.t.insert(i + 4, game.clone());
                self.t.insert(i + 1, thing.clone());
                i += 5;
            }
            i += 1;
        }
    }
}
/// The sentence with all its words, and what was put together on the way
pub fn full(s: &Sentence, b: &Book) -> (Vec<Token>, Vec<String>) {
    let mut l = Line { t: s.toks.clone(), b };
    let mut notes = vec![];
    l.family();
    l.colours();
    l.fewer(&mut notes);
    l.every();
    l.row();
    if !s.asks { l.times(&mut notes) } else { l.measure(); l.weight() }
    (l.t, notes)
}
