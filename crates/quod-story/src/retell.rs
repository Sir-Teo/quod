//! Turns of speech that lean on what the story told before: "all but 9 of them", "in euros?", "the two together". Each is said
//! again in words the grammar knows; where the story leaves room for something else the sentence stays as it is, and is refused.
use crate::lex::{int, Kind, Token};
use crate::words::{Book, Form};
use quod_num::Rat;

fn word(w: &str) -> Token { Token { w: w.to_lowercase(), raw: w.into(), k: Kind::Word, cap: false, first: false } }
fn number(r: &Rat) -> Token { Token { w: r.to_string(), raw: r.to_string(), k: Kind::Num(r.clone()), cap: false, first: false } }
fn shown(r: &Rat) -> String { crate::say::number(r) }
const GIVE: &str = "give gives gave";
const AWAY: &str = "sell sells sold eat eats ate lose loses lost drink drinks drank use uses used";
pub struct Story<'a> { pub t: Vec<Token>, pub asks: bool, pub before: &'a [Vec<Token>], pub b: &'a Book, pub notes: Vec<String>, pub why: Option<String> }
impl Story<'_> {
    fn w(&self, i: usize) -> &str { self.t.get(i).filter(|t| t.k == Kind::Word || t.k == Kind::Mark).map_or("", |t| &t.w) }
    fn is(&self, i: usize, all: &str) -> bool { let w = self.w(i); !w.is_empty() && all.split(' ').any(|x| x == w) }
    fn num(&self, i: usize) -> Option<Rat> { self.t.get(i)?.num().cloned() }
    fn many(&self, t: &Token) -> Option<String> { if t.k != Kind::Word { return None } self.b.noun(&t.w).into_iter().find(|n| n.many && n.known).map(|n| n.one) }
    fn name(&self, i: usize) -> bool { self.t.get(i).is_some_and(|t| t.k == Kind::Word && t.cap && (self.b.is(&t.w, "name") || !self.b.knows(&t.w))) }
    /// The one number the story told of a thing, with the word for it. None if it told a second one, or one for each of several
    fn sole(&self, noun: Option<&str>) -> Option<(Rat, Token)> {
        let all: Vec<&Token> = self.before.iter().flatten().collect();
        if all.iter().any(|t| t.k == Kind::Word && ["each", "every", "per", "half", "some", "more", "another", "twice", "times", "percent", "fewer", "less", "with", "not"].contains(&t.w.as_str())) { return None }
        let mut hit = vec![];
        for (i, t) in all.iter().enumerate() {
            let Some(n) = t.num() else { if t.k != Kind::Word && t.k != Kind::Mark { return None } continue };
            let thing = all.get(i + 1)?;
            let one = self.many(thing)?;
            if noun.is_none_or(|x| x == one) { hit.push((n.clone(), (*thing).clone())) }
        }
        if hit.len() == 1 && hit[0].0.is_int() { hit.pop() } else { None }
    }
    /// "All but 9 run away", "eats all but 2 of them", "eats all of them", "sells the cows"
    fn all_but(&mut self) {
        let Some(a) = (0..self.t.len()).find(|i| self.is(*i, "all")) else { return self.the_lot() };
        let left = if self.is(a + 1, "but except") { self.num(a + 2) } else { None };
        let mut e = if left.is_some() { a + 3 } else { a + 1 };
        let of = self.is(e, "of");
        let mut noun = None;
        if of && self.is(e + 1, "them") { e += 2 }
        else {
            let k = if of { e + 1 } else { e };
            let k = if self.is(k, "the his her their its my") { k + 1 } else { k };
            match self.t.get(k).and_then(|t| self.many(t)) { Some(n) => { noun = Some(n); e = k + 1 } None if of || left.is_none() => return, None => {} }
        }
        // Behind the verb it stands at the end, before the verb at the front
        let two = format!("{} {}", self.w(e), self.w(e + 1));
        let front = a == 0 && !self.is(e, "are were have had") && self.b.verb(self.w(e)).iter().chain(self.b.verb(&two)).any(|v| matches!(v.1, Form::Base | Form::Past) && self.b.frames.get(&v.0).is_some_and(|f| ["leave", "lose", "drop"].contains(&f.event.as_str())));
        let back = a > 0 && e == self.t.len() && self.is(a - 1, AWAY);
        if !front && !back { return }
        let Some((n, thing)) = self.sole(noun.as_deref()) else { return };
        let gone = &n - &left.clone().unwrap_or(int(0));
        if gone.is_neg() || gone.is_zero() { return }
        self.notes.push(match &left { Some(l) => format!("all but {} of the {}: {}", shown(l), shown(&n), shown(&gone)), None => format!("all of them: {}", shown(&n)) });
        self.t.splice(a..e, [number(&gone), thing]);
    }
    fn the_lot(&mut self) {
        let n = self.t.len();
        if n < 4 || n > 5 || !self.is(n - 2, "the his her") || !self.is(n - 3, AWAY) { return }
        let Some(one) = self.many(&self.t[n - 1]) else { return };
        let Some((x, thing)) = self.sole(Some(&one)) else { return };
        self.notes.push(format!("all the {}: {}", thing.w, shown(&x)));
        self.t.splice(n - 2..n, [number(&x), thing]);
    }
    /// "Sells 12 in the morning and double that in the afternoon", "eats 4 and the same number again": how much that is.
    /// The amount is the only one told before it; with two of them it is open which is meant
    fn that_much(&mut self) {
        // "5 red pens and the same number of blue pens", "Ann has the same number of pens"
        while let Some(i) = (1..self.t.len()).find(|i| self.w(*i) == "the" && self.w(i + 1) == "same" && self.is(i + 2, "number amount") && self.w(i + 3) == "of") {
            let Some(noun) = (i + 4..i + 6).find_map(|k| self.t.get(k).and_then(|t| self.many(t))) else { break };
            let mut before = self.amounts(&self.t[..i]);
            if before.is_empty() { before = self.before.last().map_or(vec![], |s| self.amounts(s)) }
            let own = |x: &(Rat, Vec<Token>)| x.1.first().and_then(|t| self.many(t)).as_ref() == Some(&noun);
            if before.iter().any(own) { before.retain(own) }
            let [(n, _)] = before.as_slice() else {
                if !before.is_empty() { self.why = Some("whether that is as many as the last amount or as all before it is open".into()) }
                return;
            };
            let n = n.clone();
            self.notes.push(format!("the same number: {}", shown(&n)));
            self.t.splice(i..i + 4, [number(&n)]);
        }
        while let Some((i, e, times)) = (1..self.t.len()).find_map(|i| self.as_that(i).map(|(e, r)| (i, e, r))) {
            let mut before: Vec<(Rat, Vec<Token>)> = self.amounts(&self.t[..i]);
            if before.is_empty() { before = self.before.last().map_or(vec![], |s| self.amounts(s)) }
            let Some(times) = times else { self.why = Some(format!("whether \"{}\" counts the first amount once more is open", self.t[i..e].iter().map(|t| t.raw.as_str()).collect::<Vec<_>>().join(" "))); return };
            let [(n, thing)] = before.as_slice() else {
                if before.is_empty() { self.why = Some("which amount is meant with \"that\" was not understood".into()) } else { self.why = Some("whether \"that\" is the last amount or all before it is open".into()) }
                return;
            };
            let x = n * &times;
            self.notes.push(format!("{} times {}: {}", shown(&times), shown(n), shown(&x)));
            let new: Vec<Token> = [number(&x)].into_iter().chain(thing.iter().cloned()).collect();
            self.t.splice(i..e, new);
        }
    }
    /// The amounts of a row of words, each with its noun or unit
    fn amounts(&self, t: &[Token]) -> Vec<(Rat, Vec<Token>)> {
        let mut v = vec![];
        for (i, x) in t.iter().enumerate() {
            let Some(n) = x.num() else { continue };
            // "5 red pens": the noun can stand behind one other word
            let of = |k: usize| t.get(k).filter(|y| self.many(y).is_some() || !self.b.unit(&y.w).is_empty());
            let thing = of(i + 1).or_else(|| of(i + 2).filter(|_| self.b.is(&t[i + 1].w, "adj")));
            v.push((n.clone(), thing.cloned().into_iter().collect()));
        }
        v
    }
    /// "Double that", "the same number again", "as many again": where it ends and how many times the amount before. No number
    /// inside: it can be meant in two ways
    fn as_that(&self, i: usize) -> Option<(usize, Option<Rat>)> {
        let end = |k: usize| k >= self.t.len() || self.t[k].mark() || self.is(k, "in on at the and then to during after before for next");
        let times = |i: usize| -> Option<(Rat, usize)> {
            Some(match self.w(i) { "double" | "twice" => (int(2), i + 1), "triple" => (int(3), i + 1), "half" => (Rat::frac(1, 2), i + 1), _ => { let n = self.num(i)?; if self.w(i + 1) == "times" { (n, i + 2) } else { return None } } })
        };
        if let Some((r, k)) = times(i) {
            let k = if self.w(k) == "of" { k + 1 } else { k };
            if self.is(k, "that") {
                let k = if self.is(k + 1, "number amount sum") { k + 2 } else { k + 1 };
                if end(k) { return Some((k, Some(r))) }
            }
            // "Half as many again" is one and a half times it, or half of it
            if self.w(k) == "as" && self.is(k + 1, "many much") && self.w(k + 2) == "again" { return Some((k + 3, None)) }
        }
        if self.w(i) == "the" && self.w(i + 1) == "same" {
            let k = if self.is(i + 2, "number amount sum") { i + 3 } else { i + 2 };
            // "The same number of girls" counts something else
            if self.w(k) == "again" && end(k + 1) { return Some((k + 1, Some(int(1)))) }
            if k == i + 3 && end(k) && self.is(i.wrapping_sub(1), "and") { return Some((k, Some(int(1)))) }
        }
        if self.w(i) == "as" && self.is(i + 1, "many much") && self.w(i + 2) == "again" && end(i + 3) { return Some((i + 3, Some(int(1)))) }
        None
    }
    /// "Tom is given 2 apples by Anna": Anna gives them to him
    fn given(&mut self) {
        let n = self.t.len();
        if n < 6 || !self.is(1, "is was") || !self.is(2, "given") || !self.is(n - 2, "by") || !self.name(n - 1) || !self.name(0) || self.num(3).is_none() { return }
        let mut v = vec![self.t[n - 1].clone(), word(if self.is(1, "was") { "gave" } else { "gives" }), self.t[0].clone()];
        v.extend(self.t[3..n - 2].iter().cloned());
        self.t = v;
    }
    /// "gives 5 candies to each of 9 children": 5 each to 9 children. "3 each to Anna and Ben": 3 to her and 3 to him
    fn to_each(&mut self) {
        let n = self.t.len();
        let Some(g) = (0..n).find(|i| self.is(*i, GIVE)) else { return };
        if self.num(g + 1).is_none() || self.t[g + 1..].iter().any(|t| t.mark()) { return }
        let Some(to) = (g + 2..n).find(|i| self.is(*i, "to")) else { return };
        let each = (g + 2..to).find(|i| self.is(*i, "each"));
        if self.is(to + 1, "each") && self.is(to + 2, "of") && each.is_none() {
            let k = if self.is(to + 3, "his her the their my") { to + 4 } else { to + 3 };
            if self.num(k).is_none() || self.t.get(k + 1).and_then(|t| self.many(t)).is_none() || k + 2 != n { return }
            self.t.drain(to + 1..k);
            self.t.insert(to, word("each"));
            return;
        }
        let Some(each) = each else { return };
        if !(to + 4 == n && self.name(to + 1) && self.is(to + 2, "and") && self.name(to + 3)) { return }
        let mut thing: Vec<Token> = self.t[g + 1..each].to_vec();
        // "He gives 3 each": of what he has
        if thing.len() == 1 { let Some((_, x)) = self.sole(None) else { return }; thing.push(x) }
        let (a, b) = (self.t[to + 1].clone(), self.t[to + 3].clone());
        self.t.truncate(g + 1);
        self.t.extend(thing.iter().cloned().chain([word("to"), a, word("and")]).chain(thing.iter().cloned()).chain([word("to"), b]));
    }
    /// "Sugar costs $0.90 per pack": a pack of sugar costs that
    fn per_pack(&mut self) {
        let mut i = 0;
        while i + 5 < self.t.len() {
            let start = i == 0 || self.is(i - 1, "and ,");
            let mass = !self.b.noun(self.w(i)).is_empty() && self.b.noun(self.w(i)).iter().all(|n| self.b.flag(&n.one, "mass"));
            let box_ = self.b.noun(self.w(i + 5)).iter().any(|n| !n.many && ["pack", "packet", "bag", "box", "bottle", "jar", "can", "tin", "carton", "sack", "roll"].contains(&n.one.as_str()));
            let end = i + 6 >= self.t.len() || self.is(i + 6, "and ,");
            if start && mass && self.is(i + 1, "costs cost") && self.num(i + 2).is_some() && self.is(i + 4, "per a") && box_ && end {
                let pack = self.t[i + 5].clone();
                self.t.drain(i + 4..i + 6);
                self.t.splice(i..i, [word("a"), pack, word("of")]);
                i += 6;
            }
            i += 1;
        }
        if let Some(t) = self.t.first_mut() { t.first = true }
    }
    /// "How much does each one pay": each of them. "How many more did he sell this week": than last week, which was told
    fn short(&mut self) {
        for i in 1..self.t.len() { if self.is(i, "each") && self.t.get(i + 1).is_some_and(|t| t.w == "one") && self.is(i - 1, "does did can will") && !self.b.verb(self.w(i + 2)).is_empty() { self.t.splice(i + 1..i + 2, [word("of"), word("them")]); return } }
        let n = self.t.len();
        if n < 6 || !self.is(0, "how") || !self.is(1, "many much") || !self.is(2, "more less fewer") || self.t.iter().any(|t| t.w == "than") { return }
        let told = |a: &str, b: &str| { let all: Vec<&Token> = self.before.iter().flatten().collect(); all.windows(2).filter(|x| x[0].w == a && x[1].w == b).count() };
        for w in ["week", "month", "year"] {
            if self.is(n - 2, "this") && self.is(n - 1, w) && told("last", w) == 1 && told("this", w) == 1 { self.t.extend([word("than"), word("last"), word(w)]); return }
        }
        let days = self.before.iter().flatten().filter(|t| t.w == "yesterday").count();
        if self.is(n - 1, "today") && days == 1 { self.t.extend([word("than"), word("yesterday")]) }
    }
    /// "A farmer has twice as many hens as ducks. Together there are 48 birds": the farmer has them
    fn in_all(&mut self) {
        let n = self.t.len();
        let k = if self.is(0, "together altogether") { 1 } else if self.is(0, "in") && self.is(1, "total all") { 2 } else { return };
        let ([first], true) = (self.before, n == k + 4 && self.is(k, "there") && self.is(k + 1, "are were") && self.num(k + 2).is_some()) else { return };
        let Some(h) = first.iter().position(|t| t.w == "has" || t.w == "had").filter(|h| (1..4).contains(h)) else { return };
        if !first[h..].iter().any(|t| ["times", "twice", "more", "fewer"].contains(&t.w.as_str())) || first[..h].iter().any(|t| t.k != Kind::Word) { return }
        let mut v = first[..h].to_vec();
        if v[0].w == "a" || v[0].w == "an" { v[0] = word("the") }
        v.extend([first[h].clone(), self.t[k + 2].clone(), self.t[k + 3].clone(), word("in"), word("total")]);
        self.t = v;
    }
    /// What this reader has no rule for, said before the grammar makes something else of it
    fn beyond(&mut self) {
        let n = self.t.len();
        let two = |s: &Self, all: &str, i: usize| s.is(i, "same") && s.is(i + 1, all);
        if self.asks && (self.is(0, "when") || self.is(0, "after") && self.is(1, "how")) && (0..n).any(|i| two(self, "amount number height length age", i)) { self.why = Some("when two amounts become the same is more than this reader understands".into()) }
        // "20 animals with 56 legs"
    }
    /// "How many weeks must she save to buy it", "until she can buy the bike": how many weeks does she need
    fn saving(&mut self) {
        let n = self.t.len();
        let has = |s: &Self, all: &str| (0..n).any(|i| s.is(i, all));
        if !(self.is(0, "how") && self.is(1, "many") && self.is(2, "days weeks months years") || self.is(0, "how") && self.is(1, "long")) || self.t.iter().any(|t| t.num().is_some() || t.k != Kind::Word) || !has(self, "save buy afford") { return }
        if !self.before.iter().any(|s| s.iter().any(|t| ["saves", "save", "earns", "earn", "gets", "get", "receives"].contains(&t.w.as_str())) && s.iter().any(|t| ["week", "month", "day", "year", "weekly", "monthly"].contains(&t.w.as_str()))) { return }
        let at = if self.is(1, "long") { 2 } else { 3 };
        let Some(who) = (at..n).find(|i| self.is(*i, "he she they i we her him") || self.name(*i)) else { return };
        let one = match self.w(who) { "her" => word("she"), "him" => word("he"), _ => self.t[who].clone() };
        let mut v = self.t[..at].to_vec();
        if at == 2 {
            let mut told: Vec<&str> = self.before.iter().flatten().filter_map(|t| ["week", "month", "day", "year"].into_iter().find(|p| t.w == *p)).collect();
            told.dedup();
            let [p] = told.as_slice() else { return };
            v = vec![word("how"), word("many"), word(&format!("{p}s"))];
        }
        v.extend([word(if self.is(who, "they i we") { "do" } else { "does" }), one, word("need")]);
        self.notes.push("how long until there is enough money".into());
        self.t = v;
    }
    /// "Her boss pays her 80 dollars" gives them to her. "Then he gives her 3 euros more": another 3 euros
    fn paid(&mut self) {
        let n = self.t.len();
        if self.asks { return }
        if n == 6 && self.is(0, "his her their my our") && self.is(2, "pays paid pay") && self.is(3, "him her them me us") && self.num(4).is_some() || n == 5 && self.is(0, "his her their my our") && self.is(2, "pays paid pay") && self.is(3, "him her them me us") && self.t[4].k != Kind::Word {
            let w = word(if self.is(2, "paid") { "gave" } else if self.is(2, "pay") { "give" } else { "gives" });
            self.t[2] = w;
        }
        if n > 5 && self.is(0, "then later") && self.is(n - 1, "more") && self.is(n - 5, GIVE) && self.num(n - 3).is_some() {
            self.t.pop();
            self.t.insert(n - 3, word("another"));
        }
    }
    /// "What is the sale price?" is the price as it is now
    fn sale_price(&mut self) {
        let Some(i) = (0..self.t.len()).find(|i| self.is(*i, "sale reduced discounted final") && self.is(i + 1, "price") && self.is(i.wrapping_sub(1), "the")) else { return };
        if self.is(0, "what") && self.is(1, "is was") { self.t[i] = word("new") }
    }
    /// "How many do the two have together", when the story told of two people
    fn the_two(&mut self) {
        let Some(i) = (0..self.t.len()).find(|i| self.is(*i, "the") && self.num(i + 1).is_some() && self.is(i.wrapping_sub(1), "do did have")) else { return };
        if !self.t.iter().any(|t| ["together", "altogether"].contains(&t.w.as_str())) { return }
        let mut names: Vec<&str> = self.before.iter().flat_map(|s| s.iter()).filter(|t| t.k == Kind::Word && t.cap && self.b.is(&t.w, "name") || t.cap && t.k == Kind::Word && !self.b.knows(&t.w)).map(|t| t.w.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        if self.num(i + 1) != Some(int(names.len() as i64)) || names.len() < 2 { return }
        let folk = self.t.get(i + 2).is_some_and(|t| self.many(t).is_some_and(|n| self.b.person(&n)));
        if !folk && self.b.verb(self.w(i + 2)).is_empty() { return }
        self.t.splice(i..i + 2 + usize::from(folk), [word("they")]);
    }
    /// "How many pages are left to read?": how many are left
    fn left_to(&mut self) {
        let n = self.t.len();
        if n < 6 || !self.is(n - 2, "to") || !self.is(n - 3, "left") || !self.is(n - 4, "are") { return }
        let own = |w: &str| self.b.verb(w).iter().map(|v| self.b.senses[v.0].word.clone()).next();
        let Some(verb) = self.b.verb(self.w(n - 1)).iter().find(|v| v.1 == Form::Base).and_then(|_| own(self.w(n - 1))) else { return };
        // Who does it: the one person of the story who did
        if !self.before.iter().flatten().any(|t| t.k == Kind::Word && own(&t.w).as_ref() == Some(&verb)) { return }
        let mut who: Vec<Token> = self.before.iter().flatten().filter(|t| t.k == Kind::Word && t.cap && (self.b.is(&t.w, "name") || !self.b.knows(&t.w))).cloned().collect();
        who.dedup_by(|a, b| a.w == b.w);
        if let [w] = who.as_slice() {
            let mut w = w.clone();
            w.first = false;
            let last = self.t[n - 1].clone();
            self.t.truncate(n - 4);
            self.t.extend([word("does"), w, word("still"), word("have"), word("to"), last]);
        }
    }
    /// "2 litres a day. How many litres is that in April?": so many days
    fn month(&mut self) {
        let days = |w: &str| match w { "april" | "june" | "september" | "november" => 30, "january" | "march" | "may" | "july" | "august" | "october" | "december" => 31, "february" => 28, _ => 0 };
        let Some(i) = (0..self.t.len()).find(|i| self.is(*i, "in") && days(self.w(i + 1)) > 0 && (*i + 2 == self.t.len() || self.is(*i + 2, ","))) else { return };
        let all: Vec<&Token> = self.before.iter().flatten().collect();
        let daily = all.windows(2).any(|x| ["a", "per", "every", "each"].contains(&x[0].w.as_str()) && x[1].w == "day") || all.iter().any(|t| t.w == "daily");
        if !daily { return }
        if self.is(i + 1, "february") || all.iter().any(|t| t.k == Kind::Word && (days(&t.w) > 0 && t.cap || ["weekend", "sunday", "sundays", "except"].contains(&t.w.as_str()))) { self.why = Some(format!("how many days of {} count was not said", self.t[i + 1].raw)); return }
        let d = int(days(self.w(i + 1)));
        let m = self.t[i + 1].raw.clone();
        self.notes.push(format!("{m} has {} days", shown(&d)));
        self.t.splice(i + 1..i + 2, [number(&d), word("days")]);
    }
}
pub fn retell(t: Vec<Token>, asks: bool, before: &[Vec<Token>], b: &Book) -> (Vec<Token>, Vec<String>, Option<String>) {
    let mut s = Story { t, asks, before, b, notes: vec![], why: None };
    if s.asks { s.sale_price(); s.short(); s.the_two(); s.left_to(); s.month(); s.saving(); s.beyond() } else { s.that_much(); s.all_but(); s.given(); s.to_each(); s.per_pack(); s.paid(); s.in_all(); s.beyond() }
    (s.t, s.notes, s.why)
}
