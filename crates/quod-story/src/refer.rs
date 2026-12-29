//! Who and what a phrase means: persons and things of the story, kinds, sets. All candidates are kept, by `pick`.
use crate::grammar::{Amt, Clause, Np, Per};
use crate::lex::int;
use crate::words::{book, dim, Book, Dims};
use crate::world::*;

/// Why a reading ends. `Open` and `Clash` speak about the story, `No` about this way to read it
#[derive(Clone, Debug, PartialEq)]
pub enum Why { No(String), Open(String) }
pub type R<T> = Result<T, Why>;
pub fn no<T>(s: impl Into<String>) -> R<T> {
    Err(Why::No(s.into()))
}
pub fn open<T>(s: impl Into<String>) -> R<T> {
    Err(Why::Open(s.into()))
}
/// An amount of something
#[derive(Clone, Debug)]
pub struct Q { pub v: Val, pub kind: Kind }
/// Where "more than Tom" looks for the amount of Tom
#[derive(Clone, Debug, PartialEq)]
pub enum Beside { No, Stock, Flow(String, String), Attr(String) }
/// The reading of one clause in one world. Where there are several candidates, `tape` says which is taken
pub struct Reader<'a> {
    pub w: World,
    pub b: &'static Book,
    pub c: &'a Clause,
    tape: &'a [usize],
    /// How many there were to choose from
    pub wide: Vec<usize>,
    pub beside: Beside,
    pub asked: bool,
    pub subject: Vec<usize>,
    /// Did the reading look at the day that a question names?
    pub heeded: std::cell::Cell<bool>,
    /// The choice between before and after, made once in a clause
    pub phase: Option<crate::order::Phase>,
    /// The days that this clause names
    pub days: Vec<String>,
    /// "since the morning"
    pub since: Vec<String>,
}
fn covers(b: &Book, all: &Kind, one: &Kind) -> bool {
    // A toy cow is no animal
    if one.noun != all.noun && one.marks.iter().any(|m| ["toy", "plastic", "paper", "chocolate", "model", "stuffed"].contains(&m.as_str()) && !all.marks.contains(m)) && !b.is_a(&all.noun, "toy") { return false }
    b.is_a(&one.noun, &all.noun) && all.marks.iter().all(|m| one.marks.contains(m))
}
pub fn show(k: &Kind, many: bool) -> String {
    let n = if k.noun.is_empty() { "things".into() } else if many && !book().flag(&k.noun, "mass") { many_of(&k.noun) } else { k.noun.clone() };
    let (after, before): (Vec<&String>, Vec<&String>) = k.marks.iter().partition(|m| m.contains(' '));
    before.iter().map(|m| m.as_str()).chain([n.as_str()]).chain(after.iter().map(|m| m.as_str())).collect::<Vec<_>>().join(" ")
}
/// "a pen", "an apple"
pub fn a(noun: &str) -> String {
    format!("{} {noun}", if noun.starts_with(|c| "aeio".contains(c)) { "an" } else { "a" })
}
/// The plural as the word list has it
pub fn many_of(w: &str) -> String {
    let b = book();
    crate::words::plural_of(b, w)
}
impl<'a> Reader<'a> {
    pub fn new(w: World, c: &'a Clause, tape: &'a [usize]) -> Self {
        Reader { w, b: book(), c, tape, wide: vec![], beside: Beside::No, asked: false, subject: vec![], heeded: std::cell::Cell::new(false), phase: None, days: vec![], since: vec![] }
    }
    pub fn pick(&mut self, n: usize) -> usize {
        if n < 2 { return 0 }
        self.wide.push(n);
        self.tape.get(self.wide.len() - 1).copied().unwrap_or(0)
    }
    pub fn covers(&self, all: &Kind, one: &Kind) -> bool {
        covers(self.b, all, one)
    }
    pub fn told(&self) -> From {
        From::Said(self.w.now)
    }
    pub fn equal(&mut self, a: &Val, b: &Val) -> R<()> {
        let f = self.told();
        if self.w.equal(a, b, f) { Ok(()) } else { no("the two sides do not measure the same") }
    }
    pub fn sum(&self, v: &[Val]) -> R<Val> {
        let mut s = v.first().cloned().ok_or(Why::No("nothing to add".into()))?;
        for x in &v[1..] { s = self.plus(&s, x, 1)? }
        Ok(s)
    }
    pub fn plus(&self, a: &Val, b: &Val, times: i64) -> R<Val> {
        a.add(b, times).ok_or(Why::No("these do not measure the same".into()))
    }
    pub fn call(&self, e: usize) -> String {
        let x = &self.w.ents[e];
        if !x.name.is_empty() { return match x.name.as_str() { "i" => "me", "we" => "us", n => n }.into() }
        let (after, before): (Vec<&String>, Vec<&String>) = x.marks.iter().partition(|m| m.contains(' '));
        let n = if x.many { many_of(&x.noun) } else { x.noun.clone() };
        let n = before.iter().map(|m| m.as_str()).chain([n.as_str()]).chain(after.iter().map(|m| m.as_str())).collect::<Vec<_>>().join(" ");
        match x.owner { Some(o) => format!("the {n} of {}", self.call(o)), None => format!("the {n}") }
    }
    pub fn calls(&self, v: &[usize]) -> String {
        v.iter().map(|e| self.call(*e)).collect::<Vec<_>>().join(" and ")
    }
    /// "Mia buys", "Mia and Ben buy"; without anybody the word alone
    pub fn does(&self, v: &[usize], verb: &str) -> String {
        if v.is_empty() { return format!("\"{verb}\"") }
        let who = self.calls(v);
        let who = match who.as_str() { "me" => "I".into(), "us" => "we".into(), _ => who };
        let many = v.len() > 1 || self.w.ents[v[0]].many || matches!(self.w.ents[v[0]].name.as_str(), "i" | "you" | "we" | "they");
        if many { return format!("{who} {verb}") }
        let (first, rest) = verb.split_once(' ').map_or((verb, String::new()), |(a, b)| (a, format!(" {b}")));
        let end = |x: &str| first.ends_with(x);
        let s = if first == "have" { "has".into() } else if end("y") && !["ay", "ey", "oy", "uy"].iter().any(|x| end(x)) { format!("{}ies", &first[..first.len() - 1]) } else if ["s", "x", "ch", "sh", "z", "o"].iter().any(|x| end(x)) { format!("{first}es") } else { format!("{first}s") };
        format!("{who} {s}{rest}")
    }
    fn new_ent(&mut self, e: Ent) -> usize {
        self.w.ents.push(e);
        self.w.ents.len() - 1
    }
    fn named(&mut self, name: &str, noun: &str) -> usize {
        if let Some(i) = self.w.ents.iter().position(|e| e.name == name) { return i }
        let low = name.to_lowercase();
        let first = low.split(' ').next().unwrap_or("").to_string();
        let g = self.b.sense(&first, "name").map_or("", |s| if s.has("she") { "she" } else { "he" });
        let g = match first.as_str() { "mr" => "he", "mrs" | "ms" | "miss" | "aunt" => "she", "uncle" => "he", _ => g };
        let person = noun.is_empty() || !self.b.known_noun(noun) || self.b.person(noun);
        self.new_ent(Ent { name: name.into(), noun: noun.into(), gender: g.into(), person, many: ["we", "you", "they"].contains(&name) || name.starts_with("The ") && name.ends_with('s'), ..Ent::default() })
    }
    fn gender(&self, noun: &str) -> &'static str {
        if self.b.flag(noun, "he") { "he" } else if self.b.flag(noun, "she") { "she" } else { "" }
    }
    /// The marks that tell one thing from another
    pub fn marks(&self, n: &Np) -> Vec<String> {
        let mut m: Vec<String> = n.marks.iter().filter(|m| !(self.w.asking && self.w.down && ["full", "whole", "complete"].contains(&m.as_str())) && !self.b.sense(m, "adj").is_some_and(|s| s.has("plain") && !(self.w.aged && s.has("unaged")))).cloned().collect();
        for p in &n.post { if p.np.amt == Amt::No && p.np.size.is_none() && !p.np.noun.is_empty() && p.np.det != "each" && !(p.prep == "for" && p.np.own.is_some()) { m.push(format!("{} {}", p.prep, p.np.noun)) } }
        if let Some((n, u)) = &n.size { m.push(format!("of {n} {}", u.name)) }
        m.sort();
        m.dedup();
        m
    }
    pub fn kind(&self, n: &Np) -> R<Kind> {
        let mut marks = self.marks(n);
        if n.noun.is_empty() || n.noun == "one" {
            if let Some(o) = &n.of { if o.pron.is_empty() && (!o.noun.is_empty()) { return self.kind(o) } }
            let Some(k) = &self.w.kind else { return no("what is counted here was not said") };
            if marks.is_empty() { return Ok(k.clone()) }
            marks.sort();
            return Ok(Kind { noun: k.noun.clone(), marks });
        }
        // "a bag of apples", not "a bag of 6"
        if let Some(o) = &n.of { if !o.noun.is_empty() && o.amt == Amt::No && !matches!(n.amt, Amt::Unit(..) | Amt::AskUnit(_) | Amt::Part(_)) { if !self.b.flag(&n.noun, "mass") { marks.push(format!("of {}", many_or(self.b, &o.noun, o.many))) } } }
        Ok(Kind { noun: n.noun.clone(), marks })
    }
    /// Every person or thing a phrase can mean
    pub fn ents(&mut self, n: &Np) -> R<Vec<usize>> {
        let v = self.those(n)?;
        self.hear(n);
        if let Some(o) = &n.of { self.hear(o) }
        if let Some((x, _)) = &n.size { self.w.heard.push(x.clone()) }
        Ok(v)
    }
    fn those(&mut self, n: &Np) -> R<Vec<usize>> {
        if !n.and.is_empty() {
            let mut v = vec![];
            for x in &n.and { v.extend(self.ents(&Np { rel: vec![], ..x.clone() })?) }
            return Ok(v);
        }
        if ["they", "them", "their", "theirs", "both"].contains(&n.pron.as_str()) || n.det == "both" && n.noun.is_empty() || n.det == "all" && n.pron == "them" || n.pron.is_empty() && matches!(n.amt, Amt::Num(_)) && n.of.as_ref().is_some_and(|o| o.pron == "them") {
            if let Some((_, e)) = self.w.prons.iter().find(|p| p.0 == "they") { return Ok(vec![*e]) }
            // One group, or everybody
            let groups: Vec<usize> = (0..self.w.ents.len()).filter(|e| self.w.ents[*e].many && self.w.ents[*e].person).collect();
            let single: Vec<usize> = (0..self.w.ents.len()).filter(|e| !self.w.ents[*e].many && self.w.ents[*e].person).collect();
            if groups.len() == 1 && single.is_empty() { return Ok(groups) }
            if groups.is_empty() && single.len() > 1 { return Ok(single) }
            // "Joe weighs 34 kg, his dog weighs 16 kg": all of whom something was told
            if groups.is_empty() {
                let all: Vec<usize> = (0..self.w.ents.len()).filter(|e| self.w.lines.iter().any(|l| matches!(&l.key, Key::Attr { of, .. } | Key::Stock { who: Some(of), .. } if of == e))).collect();
                // An apple and a pear: they are the two that were measured
                let things = single.is_empty() && all.iter().all(|e| self.w.lines.iter().any(|l| matches!(&l.key, Key::Attr { of, .. } if of == e)));
                if all.len() > 1 && all.iter().all(|e| !self.w.ents[*e].many) && (things || all.iter().any(|e| self.w.ents[*e].person)) { return Ok(all) }
            }
            // "A family drives 480 km. What is their average speed?"
            let set: Vec<usize> = (0..self.w.ents.len()).filter(|e| !self.w.ents[*e].noun.is_empty() && self.b.flag(&self.w.ents[*e].noun, "group")).collect();
            if groups.is_empty() && single.is_empty() && set.len() == 1 { return Ok(set) }
            let two: Vec<usize> = (0..self.w.ents.len()).filter(|e| self.w.ents[*e].marks == ["one"] || self.w.ents[*e].marks == ["other"]).collect();
            if two.len() == 2 && groups.is_empty() && single.is_empty() { return Ok(two) }
            if groups.len() == 1 { return if self.pick(2) == 0 { Ok(groups) } else if single.len() > 1 { Ok(single) } else { no("who they are is open") } }
            return no("who \"they\" are is open");
        }
        // "the two classes": all that were named one by one
        if let Some(v) = self.all_named(n) { if let Amt::Num(x) = &n.amt { self.w.heard.push(x.clone()) } return Ok(v) }
        // "A family of 5", "the 6 volunteers": the number says how many they are
        let people = |r: &Self, n: &Np| n.pron.is_empty() && n.name.is_empty() && n.per == Per::No && n.more == 0 && !n.other && n.size.is_none() && n.rel.is_empty() && n.post.is_empty() && (r.b.person(&n.noun) || r.b.flag(&n.noun, "group"));
        if let (true, Some(o), Amt::No) = (people(self, n), &n.of, &n.amt) {
            if matches!(o.amt, Amt::Num(_)) && !crate::clause::number_in(&Np { amt: Amt::No, ..(**o).clone() }) {
                let e = self.ent(&Np { of: None, ..n.clone() })?;
                self.w.note(format!("{}: {} of them", self.call(e), if let Amt::Num(x) = &o.amt { x.to_string() } else { String::new() }));
                return Ok(vec![e]);
            }
        }
        if let (true, None, Amt::Num(_), "the" | "") = (people(self, n), &n.of, &n.amt, n.det.as_str()) {
            let q = self.qty(n)?;
            let old = self.stocks(None, &q.kind, Some(&Dims::new()));
            if n.det == "the" || old.is_empty() { self.there(&q)?; }
            let e = self.sort(&q.kind);
            self.w.ents[e].many = true;
            return Ok(vec![e]);
        }
        // "One box weighs 5 kg, the other 7 kg": two boxes
        let single = |r: &Self| r.b.known_noun(&n.noun) && !n.many || n.noun == "one" || n.noun.is_empty();
        let first = (matches!(&n.amt, Amt::Num(x) if x.is_one()) && n.det.is_empty() || n.noun == "one" && n.amt == Amt::No && n.det.is_empty()) && !n.other;
        let second = n.other && n.amt == Amt::No && n.det == "the";
        if n.more == 0 && n.pron.is_empty() && n.name.is_empty() && n.own.is_none() && n.marks.is_empty() && n.nth.is_none() && n.size.is_none() && (first || second) && single(self) && self.c.wh == crate::grammar::Wh::No {
            let last = self.w.ents.iter().rev().find(|e| e.marks.iter().any(|m| m == "one" || m == "other")).map(|e| e.noun.clone());
            let noun = if n.noun.is_empty() || n.noun == "one" { last.or(n.of.as_ref().map(|o| o.noun.clone()).filter(|x| !x.is_empty())).or(self.w.kind.as_ref().map(|k| k.noun.clone())).unwrap_or_default() } else { n.noun.clone() };
            if noun.is_empty() || noun == "money" { return no("one of what?") }
            let mark = if first { "one" } else { "other" };
            if self.w.ents.iter().any(|e| e.noun == noun && e.marks == ["one"]) && self.w.ents.iter().any(|e| e.noun == noun && e.marks == ["other"]) || second && self.w.ents.iter().any(|e| e.noun == noun && e.marks == ["one"]) || first && !self.w.ents.iter().any(|e| e.noun == noun && !e.many) {
                if first { self.w.heard.push(int(1)) }
                return Ok(vec![self.sort(&Kind { noun, marks: vec![mark.into()] })]);
            }
        }
        // No number may get lost: "6 of them" or "the box of 12" is more than somebody or something
        if crate::clause::number_in(&Np { size: None, ..n.clone() }) { return no("what the number with this person or thing means was not understood") }
        Ok(vec![self.ent(n)?])
    }
    /// "The two classes", when just two were told of, each by itself
    pub fn all_named(&self, n: &Np) -> Option<Vec<usize>> {
        let two = int(2);
        let n2 = if n.det == "both" && n.amt == Amt::No { Np { det: "the".into(), amt: Amt::Num(two), ..n.clone() } } else { n.clone() };
        let n = &n2;
        let (Amt::Num(x), "the", true) = (&n.amt, n.det.as_str(), n.more == 0 && !n.other && n.of.is_none() && n.own.is_none() && n.post.is_empty() && n.rel.is_empty() && !n.noun.is_empty()) else { return None };
        let marks = self.marks(n);
        let all: Vec<usize> = (0..self.w.ents.len()).filter(|e| { let e = &self.w.ents[*e]; !e.many && self.b.is_a(&e.noun, &n.noun) && marks.iter().all(|m| e.marks.contains(m)) }).collect();
        (all.len() > 1 && int(all.len() as i64) == *x).then_some(all)
    }
    /// One thing, and no number with it
    pub fn thing(&mut self, n: &Np) -> R<usize> {
        match self.ents(&Np { rel: vec![], ..n.clone() })?[..] { [e] => Ok(e), _ => no("one thing is meant here") }
    }
    /// Whose it is: "his" can be the one who does something here
    pub fn owner(&mut self, o: &Np) -> R<Vec<usize>> {
        let s = std::mem::take(&mut self.subject);
        let e = self.ents(o);
        self.subject = s;
        e
    }
    pub fn bind(&mut self, pron: &str, e: usize) {
        self.w.prons.retain(|p| p.0 != pron);
        self.w.prons.push((pron.into(), e));
    }
    /// A person named as the subject ends what "he" or "she" stood for, unless it is the same one
    pub fn topic(&mut self, e: usize) {
        let g = self.w.ents[e].gender.clone();
        if self.w.ents[e].person { self.w.prons.retain(|p| p.0 == "they" || p.0 == "it" || p.1 == e || !g.is_empty() && p.0 != g) }
        if self.w.ents[e].many { self.w.prons.retain(|p| p.0 != "they" || p.1 == e) }
        if !self.w.ents[e].person { self.w.prons.retain(|p| p.0 != "it" || p.1 == e) }
    }
    pub fn ent(&mut self, n: &Np) -> R<usize> {
        if !n.name.is_empty() {
            let known = self.w.ents.iter().any(|e| e.name == n.name);
            // Mr Miller is one of the Millers
            let last = |x: &str| x.rsplit(' ').next().unwrap_or("").trim_end_matches('s').to_string();
            let family = |x: &str| x.starts_with("The ") && x.ends_with('s');
            if self.w.ents.iter().any(|e| e.name != n.name && !e.name.is_empty() && (family(&e.name) || family(&n.name)) && last(&e.name) == last(&n.name)) { return no("whether one of the family is counted with them is open") }
            let e = self.named(&n.name, &n.noun);
            if let (Some(o), false) = (&n.own, known) { let s = std::mem::take(&mut self.subject); let o = self.ent(o); self.subject = s; self.w.ents[e].owner = Some(o?) }
            return Ok(e);
        }
        let p = n.pron.as_str();
        match p {
            "" => {}
            "i" | "me" | "my" | "mine" => return Ok(self.named("i", "")),
            "we" | "us" | "our" | "ours" => return Ok(self.named("we", "")),
            "you" | "your" => return Ok(self.named("you", "")),
            "he" | "him" | "his" | "she" | "her" | "hers" | "it" | "its" | "they" | "them" | "their" => {
                let g = match p { "he" | "him" | "his" => "he", "she" | "her" | "hers" => "she", "it" | "its" => "it", _ => "they" };
                if let Some((_, e)) = self.w.prons.iter().find(|x| x.0 == g) { return Ok(*e) }
                let mine = self.subject.clone();
                let all: Vec<usize> = (0..self.w.ents.len()).filter(|i| {
                    let e = &self.w.ents[*i];
                    let fits = match g { "it" => !e.person && !e.many, "they" => e.many, g => e.person && !e.many && !["i", "we", "you"].contains(&e.name.as_str()) && (e.gender.is_empty() || e.gender == g) };
                    fits && !mine.contains(i)
                }).collect();
                if all.is_empty() { return no(format!("nobody is there who can be \"{p}\"")) }
                let k = self.pick(all.len());
                self.bind(g, all[k]);
                return Ok(all[k]);
            }
            _ => return no(format!("what \"{p}\" means is open")),
        }
        if n.noun.is_empty() && n.of.is_none() && n.marks.is_empty() { return no("who or what this is was not said") }
        // "Her sister" was told of before: the same one
        if let (Some(o), true) = (&n.own, n.nth.is_none()) {
            let g = match o.pron.as_str() { "his" => "he", "her" => "she", "their" => "they", _ => "" };
            if !g.is_empty() && !self.w.prons.iter().any(|p| p.0 == g) {
                let old: Vec<usize> = (0..self.w.ents.len()).filter(|i| {
                    let e = &self.w.ents[*i];
                    e.noun == n.noun && self.b.person(&e.noun) && e.owner.is_some_and(|o| { let o = &self.w.ents[o]; o.person && if g == "they" { o.many } else { o.gender.is_empty() || o.gender == g } })
                }).collect();
                if let [e] = old.as_slice() { return Ok(*e) }
            }
        }
        let owner = match &n.own {
            Some(o) => { let s = std::mem::take(&mut self.subject); let e = self.ent(o); self.subject = s; Some(e?) }
            None => None,
        };
        // The uncle is not meant with "his uncle"
        if owner.is_some_and(|o| self.w.ents[o].person && self.w.ents[o].noun == n.noun && self.w.ents[o].owner.is_some() && !n.noun.is_empty()) && self.b.person(&n.noun) { return no(format!("whose {} this is was not understood", n.noun)) }
        let noun = if n.noun == "one" || n.noun.is_empty() { self.w.kind.clone().map(|k| k.noun).or(self.w.ents.iter().rev().find(|e| !e.person).map(|e| e.noun.clone())).unwrap_or_default() } else { n.noun.clone() };
        let person_like = self.b.person(&noun) || self.b.flag(&noun, "group");
        let mut marks = self.marks(n);
        // "The first tower", "the second tower"
        if let Some(k) = n.nth { if !self.b.flag(&noun, "when") { if let Some(w) = ["first", "second", "third", "fourth", "fifth"].get((k - 1) as usize) { marks.push((*w).into()); marks.sort() } } }
        // A bag of rice is no bag of flour
        if let Some(o) = &n.of { if !person_like && !o.noun.is_empty() && o.amt == Amt::No && o.pron.is_empty() && o.name.is_empty() { marks.push(format!("of {}", many_or(self.b, &o.noun, o.many))) } }
        let many = n.many && n.det != "each";
        let fits: Vec<usize> = (0..self.w.ents.len()).filter(|i| {
            let e = &self.w.ents[*i];
            !e.noun.is_empty() && self.b.is_a(&e.noun, &noun) && marks.iter().all(|m| e.marks.contains(m)) && (owner.is_none() || e.owner == owner || e.owner.is_none() && n.own.as_ref().is_some_and(|o| !o.pron.is_empty()) && !self.b.person(&noun)) && (e.many == many || !e.person)
        }).collect();
        let known = ["the", "this", "that", "each", "these", "those", "every"].contains(&n.det.as_str()) || n.det.is_empty() || !self.b.person(&noun) && n.det == "a";
        if known && !fits.is_empty() && (n.nth.is_none() || marks.iter().any(|m| ["first", "second", "third", "fourth", "fifth"].contains(&m.as_str()))) {
            // Whose it is comes first: "our street" is not "the next street"
            let own: Vec<usize> = fits.iter().copied().filter(|i| owner.is_some() && self.w.ents[*i].owner == owner).collect();
            let fits = if own.is_empty() { fits } else { own };
            // The same marks come before more marks
            let exact: Vec<usize> = fits.iter().copied().filter(|i| self.w.ents[*i].marks == marks).collect();
            let fits = if exact.is_empty() { fits } else { exact };
            let k = self.pick(fits.len());
            return Ok(fits[k]);
        }
        // "A farmer has 23 cows and 17 sheep" is one farmer
        if let Some(m) = self.w.made.iter().find(|m| m.0 == self.w.now && m.1 == n.at && n.at.1 > 0) { return Ok(m.2) }
        if n.at.1 > 0 { let m = (self.w.now, n.at, self.w.ents.len()); self.w.made.push(m) }
        let g = self.gender(&noun);
        let person = self.b.person(&noun);
        Ok(self.new_ent(Ent { noun, name: String::new(), marks, owner, person, gender: g.into(), many }))
    }
    /// The thing of a kind, whoever says it: "a hen", "7 hens"
    pub fn sort(&mut self, k: &Kind) -> usize {
        if let Some(i) = self.w.ents.iter().position(|e| e.name.is_empty() && e.noun == k.noun && e.marks == k.marks) { return i }
        let person = self.b.person(&k.noun);
        let g = self.gender(&k.noun);
        self.new_ent(Ent { noun: k.noun.clone(), marks: k.marks.clone(), person, gender: g.into(), ..Ent::default() })
    }
    pub fn level(&self, l: usize, first: bool) -> Val {
        let l = &self.w.lines[l];
        if first { l.lv[0].clone() } else if self.c.tense == crate::grammar::Tense::Will { l.lv[l.lv.len() - 1].clone() } else { l.now().clone() }
    }
    /// The stocks a phrase can mean
    pub fn stocks(&self, who: Option<&[usize]>, k: &Kind, dims: Option<&Dims>) -> Vec<usize> {
        (0..self.w.lines.len()).filter(|i| {
            let l = &self.w.lines[*i];
            let Key::Stock { who: h, kind } = &l.key else { return false };
            (who.is_none() || who.is_some_and(|w| h.is_some_and(|h| w.contains(&h)))) && self.covers(k, kind) && dims.is_none_or(|d| *d == l.lv[0].dims)
        }).collect()
    }
    /// One stock for a kind: the one that is there, or the sum of all below it
    pub fn stock(&mut self, who: Option<usize>, k: &Kind, dims: &Dims) -> R<Option<usize>> {
        let all: Vec<usize> = (0..self.w.lines.len()).filter(|i| self.stocks(None, k, Some(dims)).contains(i) && matches!(&self.w.lines[*i].key, Key::Stock { who: h, .. } if *h == who)).collect();
        if let Some(i) = all.iter().find(|i| matches!(&self.w.lines[**i].key, Key::Stock { kind, .. } if kind == k)) { return Ok(Some(*i)) }
        match all.len() {
            0 => {
                // "red cups" when only "cups" were told
                let wide = self.w.lines.iter().any(|l| matches!(&l.key, Key::Stock { who: h, kind } if *h == who && self.covers(kind, k)));
                if wide { return no(format!("how many of them are {} was not said", show(k, true))) }
                Ok(None)
            }
            1 => Ok(Some(all[0])),
            _ => {
                let v: Vec<Val> = all.iter().map(|i| self.level(*i, false)).collect();
                let s = self.sum(&v)?;
                self.w.lines.push(Line::new(Key::Stock { who, kind: k.clone() }, vec![s], true, self.w.past));
                self.w.note(format!("{} are all together the {}", all.iter().map(|i| self.line_name(*i)).collect::<Vec<_>>().join(" and "), show(k, true)));
                Ok(Some(self.w.lines.len() - 1))
            }
        }
    }
    pub fn line_name(&self, i: usize) -> String {
        match &self.w.lines[i].key {
            Key::Stock { who, kind } => match who { Some(w) => format!("{} of {}", show(kind, true), self.call(*w)), None => show(kind, true) },
            Key::Attr { of, what } => format!("{what} of {}", self.call(*of)),
            Key::Price { kind, .. } => format!("price of {}", a(&show(kind, false))),
        }
    }
    pub fn unknown(&mut self, name: &str, dims: &Dims) -> Val {
        self.w.var(name, dims, dims.is_empty())
    }
    pub fn start(&mut self, who: Option<usize>, k: &Kind, dims: &Dims) -> usize {
        self.w.lines.push(Line::new(Key::Stock { who, kind: k.clone() }, vec![], false, self.w.past));
        let i = self.w.lines.len() - 1;
        let n = self.line_name(i);
        let v = self.unknown(&n, dims);
        self.w.lines[i].lv.push(v);
        i
    }
    /// A quantity of a thing: its length, its age
    pub fn attr(&mut self, of: usize, what: &str) -> R<usize> {
        let key = Key::Attr { of, what: what.into() };
        if let Some(i) = self.w.line(&key) { return Ok(i) }
        let dims = self.dims_of(what)?;
        let v = self.unknown(&format!("{what} of {}", self.call(of)), &dims);
        self.w.lines.push(Line::new(key, vec![v], false, self.w.past));
        Ok(self.w.lines.len() - 1)
    }
    pub fn dims_of(&self, what: &str) -> R<Dims> {
        let Some(s) = self.b.sense(what, "quantity") else { return no(format!("what {what} measures is not known")) };
        let mut d = Dims::new();
        for x in s.means[0].split('*') {
            let (a, e) = x.split_once('^').map_or((x, 1), |(a, e)| (a, e.parse().unwrap_or(1)));
            d.insert(a.into(), e);
        }
        Ok(d)
    }
    /// The price of one of a kind, or of a kilo of it. A cinema ticket is a ticket
    /// A mark that tells things of one kind apart, which can well differ in price or weight: large, red, for a child
    pub fn tells_apart(&self, m: &str) -> bool {
        self.b.sense(m, "adj").is_some_and(|s| s.get("of").is_some()) || self.b.person(m) || m.strip_prefix("with ").is_some_and(|m| self.b.flag(m, "cut")) || m.strip_prefix("for ").is_some_and(|m| self.b.person(m)) || ["special", "luxury", "premium", "first-class", "used", "reduced", "single", "return", "family", "group", "simple", "fancy"].contains(&m)
    }
    /// "A red toy costs 25 dollars. Tom buys 3 toys": whether they are red ones is open. "How much do 2 cakes cost" right after a big
    /// cake speaks of such a cake, but a ticket for a child is not any ticket.
    pub fn maybe_other(&self, told: &Kind, k: &Kind) -> bool {
        let size = |m: &str| self.b.sense(m, "adj").is_some_and(|s| s.get("of").is_some());
        let apart = |m: &str| if self.c.wh == crate::grammar::Wh::No { self.b.is(m, "adj") || self.tells_apart(m) } else { self.tells_apart(m) && !size(m) };
        told.marks.iter().any(|m| !k.marks.contains(m) && apart(m)) || told.noun.strip_suffix(k.noun.as_str()).map(str::trim).is_some_and(|m| !k.noun.is_empty() && !m.is_empty() && apart(m))
    }
    pub fn price(&mut self, k: &Kind, dims: &Dims, make: bool) -> R<Option<usize>> {
        let fits = |r: &Self, a: &Kind, b: &Kind| r.covers(a, b) || a.noun.is_empty() && !dims.is_empty();
        let all: Vec<usize> = (0..self.w.lines.len()).filter(|i| matches!(&self.w.lines[*i].key, Key::Price { kind, dims: d } if d == dims && (kind == k || fits(self, k, kind) || fits(self, kind, k)))).collect();
        if let Some(i) = all.iter().find(|i| matches!(&self.w.lines[**i].key, Key::Price { kind, .. } if kind == k)) { return Ok(Some(*i)) }
        if let [i] = all.as_slice() {
            // "A pizza costs 8 euros" says nothing about a large one, "a ticket" nothing about one for a child
            let Key::Price { kind, .. } = &self.w.lines[*i].key else { unreachable!() };
            let own = |m: &str| self.tells_apart(m);
            let head = k.noun.strip_suffix(kind.noun.as_str()).map_or("", str::trim);
            if self.w.lines[*i].told[0] && (k.marks.iter().any(|m| !kind.marks.contains(m) && own(m)) || !head.is_empty() && own(head)) { return open(format!("what {} costs was not said", a(&show(k, false)))) }
            return Ok(Some(*i));
        }
        if all.len() > 1 { return open(format!("which price {} has was not said", a(&show(k, false)))) }
        if !make { return Ok(None) }
        let d = crate::words::join(&dim("money"), dims, -1);
        let v = self.unknown(&if dims.is_empty() { format!("price of {}", a(&show(k, false))) } else { format!("price of one measure of {}", show(k, false)) }, &d);
        self.w.lines.push(Line::new(Key::Price { kind: k.clone(), dims: dims.clone() }, vec![v], false, self.w.past));
        Ok(Some(self.w.lines.len() - 1))
    }
    /// The amount that "than Tom" and "as Tom" speak of
    pub fn parallel(&mut self, n: Option<&Np>, k: &Kind, dims: &Dims) -> R<Val> {
        let me = self.subject.clone();
        // "as old as Ada was 3 years ago"
        if let Some(back) = n.and_then(|n| n.back.clone()) {
            let mut x = n.cloned().unwrap_or_default();
            x.back = None;
            let (Some((m, u)), true) = (back, self.beside == Beside::Attr("age".into())) else { return no("how much that was at another time was not said") };
            if u.dims != dim("year") { return no("how much that was at another time was not said") }
            self.w.heard.push(m.clone());
            let v = self.parallel(Some(&x), k, dims)?;
            return self.plus(&v, &Val::of(&m * &u.size, u.dims), -1);
        }
        // "half as many birds as fish": the fish are no birds' owner
        if let (Beside::Stock, Some(x)) = (&self.beside, n) { if x.many && x.amt == Amt::No && x.det.is_empty() && x.pron.is_empty() && x.name.is_empty() && x.own.is_none() && x.of.is_none() && x.post.is_empty() && x.and.is_empty() && !x.noun.is_empty() {
            let kind = self.kind(x)?;
            if kind == *k { return no("the same thing is compared with itself") }
            let mine = self.stocks((!me.is_empty()).then_some(me.as_slice()), &kind, Some(dims));
            match mine.as_slice() { [i] => return Ok(self.level(*i, false)), [] if !self.b.person(&x.noun) => {
                // "4 times as many ducks as geese", and how many geese is still to be found
                if !self.w.lines.iter().all(|l| matches!(&l.key, Key::Stock { kind: y, .. } if self.covers(k, y) || self.covers(y, k))) || me.len() > 1 { return no("what this is compared with was not said") }
                let i = self.start(me.first().copied(), &kind, dims);
                return Ok(self.level(i, false));
            } [] => {} _ => return no("which of them are compared is open") }
        } }
        let time = n.and_then(|n| n.post.first().map(|p| p.np.noun.clone()).or((n.noun == "yesterday").then(|| "yesterday".to_string())));
        let who = match n { Some(n) if time.is_none() && n.amt == Amt::No => { let v = self.ents(n)?; if v == me { return no("nobody is compared with himself") } Some(v) } Some(n) if time.is_none() => { let q = self.qty(n)?; return Ok(q.v) } _ => None };
        match self.beside.clone() {
            Beside::Stock => {
                let all: Vec<usize> = self.stocks(who.as_deref(), k, Some(dims)).into_iter().filter(|i| who.is_some() || !matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if me.contains(h))).collect();
                if all.is_empty() {
                    let Some(w) = who else { return no("what this is compared with was not said") };
                    let i = self.start(Some(w[0]), k, dims);
                    return Ok(self.level(i, false));
                }
                if who.is_none() { let i = self.pick(all.len()); return Ok(self.level(all[i], false)) }
                let v: Vec<Val> = all.iter().map(|i| self.level(*i, false)).collect();
                self.sum(&v)
            }
            Beside::Flow(verb, event) => {
                let all: Vec<Val> = self.w.flows.iter().filter(|f| self.close(&f.verb, &verb) && !f.habit && (time.is_none() || f.tags.iter().any(|t| Some(t) == time.as_ref())) && (who.as_ref().is_none_or(|w| f.who == *w)))
                    .flat_map(|f| f.slots.iter().filter(|s| s.0 == "goods" && self.covers(k, &s.2) && s.1.dims == *dims).map(|s| s.1.clone())).collect();
                if let (true, false, None, Some(w)) = (all.is_empty(), self.asked, &time, &who) {
                    // "half as many as Milan", and Milan's number comes later
                    let v = self.unknown(&format!("{} ({}, {verb})", show(k, true), self.calls(w)), dims);
                    self.w.flows.push(Flow { event, verb, who: w.clone(), slots: vec![("goods".into(), v.clone(), k.clone())], tags: vec![], habit: false, to: vec![], clock: None });
                    return Ok(v);
                }
                if all.is_empty() { return open("the amount this is compared with was not said") }
                if who.is_none() && time.is_none() { let i = self.pick(all.len()); return Ok(all[i].clone()) }
                self.sum(&all)
            }
            Beside::Attr(what) => {
                let v = match who {
                    Some(w) => { if w.len() != 1 { return no("one is compared with one") } w[0] }
                    None => {
                        let all: Vec<usize> = self.w.lines.iter().filter_map(|l| match &l.key { Key::Attr { of, what: x } if *x == what && !me.contains(of) => Some(*of), _ => None }).collect();
                        if all.is_empty() { return no("what this is compared with was not said") }
                        let i = self.pick(all.len());
                        all[i]
                    }
                };
                let i = self.attr(v, &what)?;
                Ok(self.level(i, false))
            }
            Beside::No => no("a comparison has no place here"),
        }
    }
    /// The set that "them" or "the apples" means, as the amount it has now
    pub fn set(&mut self, n: &Np) -> R<Q> {
        if let Some(q) = self.sum_of(n)? { return Ok(q) }
        if let Amt::Num(_) | Amt::Unit(..) = n.amt { if n.pron.is_empty() { return self.counted(n) } }
        // "lost 6 and found them again": those that were lost
        if ["them", "they", "these", "those"].contains(&n.pron.as_str()) && n.own.is_none() && matches!(self.beside, Beside::Flow(..)) {
            let last = self.w.flows.last().filter(|f| !f.habit).and_then(|f| f.slots.iter().find(|s| s.0 == "goods" && self.w.kind.as_ref().is_some_and(|k| self.covers(k, &s.2))).cloned());
            if let Some((_, v, kind)) = last {
                let again = self.c.verb.ends_with(" back") || self.beside_event() == "back" || self.c.advs.iter().any(|a| self.says(a, "back") || self.says(a, "again"));
                // "She finds 2 and then loses half of them": of the 2, or of all she has now
                let share = self.c.advs.iter().any(|a| self.says(a, "then")) && matches!(self.c.objs.first().map(|o| &o.amt), Some(Amt::Part(_))) && self.stocks(Some(&self.subject.clone()), &kind, None).iter().any(|i| self.w.lines[*i].told.contains(&true));
                if again || self.w.flowed == self.w.now && !share || self.stocks(None, &kind, None).is_empty() || self.pick(2) == 0 { return Ok(Q { v, kind }) }
            }
        }
        // "He earns 32 euros and spends half of it"
        if ["it", "that", "this"].contains(&n.pron.as_str()) && n.own.is_none() && matches!(self.beside, Beside::Flow(..)) {
            let last = self.w.flows.last().filter(|f| !f.habit).and_then(|f| f.slots.iter().find(|s| s.0 == "goods" && self.w.kind.as_ref().is_some_and(|k| self.covers(k, &s.2))).cloned());
            if let Some((_, v, kind)) = last { if self.w.flowed == self.w.now || self.stocks(None, &kind, None).is_empty() || self.pick(2) == 0 { return Ok(Q { v, kind }) } }
        }
        let k = if n.pron.is_empty() { self.kind(n)? } else if ["it", "them", "they", "this", "that", "these", "those"].contains(&n.pron.as_str()) { self.w.kind.clone().ok_or(Why::No("what this means was not said".into()))? } else { return no("a share needs something it is taken of") };
        let own = match &n.own { Some(o) => Some(self.owner(o)?), None => None };
        let all = self.stocks(own.as_deref(), &k, None);
        // "36 cookies in bags of 4": the bags
        if let (true, true, Some(p)) = (all.is_empty() && own.is_none() && n.pron.is_empty(), n.many, self.w.packs.iter().rev().find(|p| p.into == k)) { return Ok(Q { v: p.count.clone(), kind: k }) }
        if all.is_empty() {
            let v: Vec<Q> = self.w.flows.iter().filter(|f| !f.habit && own.as_ref().is_none_or(|o| f.who == *o)).flat_map(|f| f.slots.iter().filter(|s| s.0 == "goods" && self.covers(&k, &s.2)).map(|s| Q { v: s.1.clone(), kind: s.2.clone() })).collect();
            if v.len() == 1 { return Ok(v[0].clone()) }
            if !v.is_empty() || n.noun.is_empty() { return open(format!("how many {} there are was not said", show(&k, true))) }
            // "Her book": what was told last is a part of the pages in it
            if let (Some((l, lk, _)), false, true) = (self.w.last.clone(), n.many, n.det == "the" || own.is_some()) {
                if !lk.noun.is_empty() && lk.noun != "money" && lk != k && self.b.flag(&k.noun, "holds") {
                    let e = self.thing(&Np { marks: vec![], ..n.clone() })?;
                    let i = match self.stock(Some(e), &lk, &l.dims)? { Some(i) => i, None => self.start(Some(e), &lk, &l.dims) };
                    return Ok(Q { v: self.level(i, false), kind: lk });
                }
            }
            if !n.many && !self.b.flag(&k.noun, "mass") { return open(format!("how much one {} is was not said", show(&k, false))) }
            // "A third of the pupils", and later how many pupils there are
            let dims = if self.b.flag(&k.noun, "money") { dim("money") } else if self.b.flag(&k.noun, "mass") { self.dims_seen(&k)? } else { Dims::new() };
            let k = if dims.contains_key("money") { Kind { noun: "money".into(), marks: vec![] } } else { k };
            let who = own.as_ref().and_then(|o| o.first().copied());
            if let Some(i) = self.stocks(own.as_deref(), &k, Some(&dims)).first() { return Ok(Q { v: self.level(*i, false), kind: k }) }
            let i = self.start(who, &k, &dims);
            return Ok(Q { v: self.level(i, false), kind: k });
        }
        // "Half of the animals": of the cows and horses together
        let who = |r: &Self, i: usize| match &r.w.lines[i].key { Key::Stock { who, .. } => *who, _ => None };
        if all.len() > 1 && all.iter().all(|i| who(self, *i) == who(self, all[0]) && !self.w.lines[*i].fresh) && !all.iter().any(|i| matches!(&self.w.lines[*i].key, Key::Stock { kind, .. } if *kind == k)) {
            let d = self.w.lines[all[0]].lv[0].dims.clone();
            if all.iter().all(|i| self.w.lines[*i].lv[0].dims == d) { let h = who(self, all[0]); if let Some(i) = self.stock(h, &k, &d)? { return Ok(Q { v: self.level(i, false), kind: k }) } }
        }
        let i = self.pick(all.len());
        let Key::Stock { kind, .. } = self.w.lines[all[i]].key.clone() else { unreachable!() };
        // "Boris collected 72 chestnuts. He put them into bags": those, for of others nobody spoke
        let l = &self.w.lines[all[i]];
        if !l.told.contains(&true) && l.lv.len() == 2 && !l.fell && !self.asked {
            let v: Vec<Val> = self.w.flows.iter().filter(|f| !f.habit).flat_map(|f| f.slots.iter().filter(|s| s.0 == "goods" && s.2 == kind).map(|s| s.1.clone())).collect();
            if let ([v], 1) = (v.as_slice(), all.len()) { return Ok(Q { v: v.clone(), kind }) }
        }
        Ok(Q { v: self.level(all[i], false), kind })
    }
    /// "the 26 children": told and meant at once
    fn counted(&mut self, n: &Np) -> R<Q> {
        let q = self.qty(&Np { of: n.of.clone(), post: vec![], ..n.clone() })?;
        let all = self.stocks(None, &q.kind, Some(&q.v.dims));
        if all.len() == 1 { let l = self.level(all[0], false); self.equal(&l, &q.v)?; return Ok(q) }
        if all.is_empty() {
            let who = if let Some(o) = &n.own { self.owner(o)?.first().copied() } else { None };
            let who = match n.post.iter().find(|p| ["in", "on", "from"].contains(&p.prep.as_str())) { Some(p) => self.ents(&p.np)?.first().copied(), None => who };
            let i = self.start(who, &q.kind, &q.v.dims);
            let l = self.level(i, false);
            self.equal(&l, &q.v)?;
            self.w.lines[i].told[0] = true;
        }
        Ok(q)
    }
    pub fn money(&mut self, name: &str) -> R<()> {
        let n = match name { "cent" => return Ok(()), "penny" => "pound", n => n };
        if self.w.money.is_empty() { self.w.money = n.into() }
        if self.w.money == n { Ok(()) } else { no("there are two kinds of money here") }
    }
    /// The amount of a phrase
    pub fn qty(&mut self, n: &Np) -> R<Q> {
        // "7 coins of 2 euros"
        if let (true, None, Some(o)) = (["note", "bill", "coin", "voucher"].contains(&n.noun.as_str()) && matches!(n.amt, Amt::Num(_)) && n.more == 0, &n.size, &n.of) { if let (Amt::Unit(x, u), true) = (&o.amt, o.noun.is_empty() && o.of.is_none() && o.per == Per::No && o.more == 0) { if u.dims == dim("money") { self.w.heard.push(x.clone()); return self.qty(&Np { size: Some((x.clone(), u.clone())), of: None, ..n.clone() }) } } }
        self.hear(n);
        self.quantity(n)
    }
    /// Its number has been read, and stands in a sum from here on or counts for nothing
    pub fn hear(&mut self, n: &Np) {
        if let Amt::Num(x) | Amt::Unit(x, _) | Amt::Part(x) | Amt::Times(x) = &n.amt { self.w.heard.push(x.clone()) }
        if let (Some((x, _)), true) = (&n.size, ["note", "bill", "coin", "voucher"].contains(&n.noun.as_str())) { self.w.heard.push(x.clone()) }
        if let Some(x) = &n.than { self.hear(x) }
        if let Some(x) = n.of.as_ref().filter(|_| matches!(n.amt, Amt::Part(_) | Amt::Times(_) | Amt::AskPart(_))) { self.hear(x) }
    }
    fn quantity(&mut self, n: &Np) -> R<Q> {
        if !n.rel.is_empty() && matches!(n.amt, Amt::Num(_) | Amt::Unit(..)) {
            // "20 kg, which is 6 kg more than the red one"
            let q = self.qty(&Np { rel: vec![], ..n.clone() })?;
            let what = match &self.beside { Beside::Attr(w) => w.clone(), Beside::Flow(v, e) => format!("{v}~{e}"), _ => String::new() };
            self.w.last = Some((q.v.clone(), q.kind.clone(), what));
            for r in &n.rel {
                let c = Clause { subj: Some(Np { pron: "which".into(), known: true, ..Np::default() }), ..r.clone() };
                self.with(&c, |r| r.run())?;
            }
            return Ok(q);
        }
        if !n.state.is_empty() || !n.ratio.is_empty() || n.nth.is_some() && n.amt != Amt::No { return no("which of them are meant was not understood") }
        if let Some(q) = self.sum_of(n)? { return Ok(q) }
        let coin = Kind { noun: "money".into(), marks: vec![] };
        let of_kind = |r: &Self, dims: &Dims| -> R<Kind> {
            if dims.contains_key("money") { return Ok(coin.clone()) }
            // "How many packs of pens": packs, though the story may only say "packs"
            if n.amt == Amt::Ask && n.of.is_some() && r.b.flag(&n.noun, "holds") {
                let k = r.kind(n)?;
                let told = |k: &Kind| r.w.rates.iter().any(|x| x.per == *k) || r.w.packs.iter().any(|x| x.into == *k) || !r.stocks(None, k, None).is_empty() || r.w.flows.iter().any(|f| f.slots.iter().any(|s| s.2 == *k));
                let plain = Kind { noun: k.noun.clone(), marks: k.marks.iter().filter(|m| !m.starts_with("of ")).cloned().collect() };
                return Ok(if told(&k) || !told(&plain) { k } else { plain });
            }
            match &n.of { Some(o) => { if o.amt != Amt::No { return no("an amount of an amount") } r.kind(&Np { of: None, ..(**o).clone() }) } None if n.noun.is_empty() => Ok(r.w.kind.clone().filter(|k| k.noun != "money").unwrap_or_default()), None => r.kind(n) }
        };
        // "a 50 dollar note" is 50 dollars
        if let (Some((x, u)), true) = (&n.size, ["note", "bill", "coin", "voucher"].contains(&n.noun.as_str())) {
            if u.dims.contains_key("money") { self.money(&u.name)?; let k = if let Amt::Num(k) = &n.amt { k.clone() } else { int(1) }; return Ok(Q { v: Val::of(&(x * &u.size) * &k, u.dims.clone()), kind: coin }) }
        }
        let base = match &n.amt {
            Amt::Unit(x, u) => {
                if u.dims.contains_key("money") { self.money(&u.name)? }
                let v = Val::of(x * &u.size, u.dims.clone());
                self.w.told.push(v.clone());
                Q { v, kind: of_kind(self, &u.dims)? }
            }
            Amt::Num(x) => {
                // A bare number after an amount of money is money
                let bare = n.noun.is_empty() && n.of.is_none() && n.marks.is_empty();
                if let (true, Some(k)) = (bare, &self.w.kind) { if k.noun == "money" && !self.w.money.is_empty() { return self.compared(n, Q { v: Val::of(x.clone(), dim("money")), kind: coin }) } }
                if self.b.is(&n.noun, "adj") && self.b.flag(&n.noun, "mass") { return no(format!("{} {} of what?", crate::say::number(x), n.noun)) }
                Q { v: Val::num(x.clone()), kind: self.kind(n)? }
            }
            Amt::Some => {
                let k = self.kind(n)?;
                let (dims, name) = if self.b.flag(&k.noun, "money") { (dim("money"), "some money".to_string()) } else if self.b.flag(&k.noun, "mass") { return no("how much was not said") } else { (Dims::new(), format!("some {}", show(&k, true))) };
                Q { v: self.unknown(&name, &dims), kind: k }
            }
            Amt::Ask | Amt::AskUnit(_) => {
                let (dims, unit) = match &n.amt {
                    Amt::AskUnit(u) => { if u.dims.contains_key("money") { self.money(&u.name)? } (u.dims.clone(), Some(u.clone())) }
                    _ if self.b.flag(&n.noun, "money") => (dim("money"), None),
                    _ if self.b.flag(&n.noun, "mass") && !n.noun.is_empty() => { let k = self.kind(n)?; (self.dims_seen(&k)?, None) }
                    _ if n.noun.is_empty() && n.of.is_none() && !n.many && self.w.kind.as_ref().is_some_and(|k| k.noun == "money") => (dim("money"), None),
                    // "He finds 2 euros and buys an ice cream. How much does he have now"
                    _ if n.noun.is_empty() && n.of.is_none() && !n.many && !self.w.money.is_empty() && self.w.kind.as_ref().is_some_and(|k| !self.b.flag(&k.noun, "mass") && !k.noun.is_empty()) => (dim("money"), None),
                    // "How much does it break", when stone was weighed
                    _ if n.noun.is_empty() && n.of.is_none() && !n.many && self.w.kind.as_ref().is_some_and(|k| self.b.flag(&k.noun, "mass")) => { let k = self.kind(n)?; (self.dims_seen(&k)?, None) }
                    _ => (Dims::new(), None),
                };
                let kind = if self.b.flag(&n.noun, "money") { coin } else { of_kind(self, &dims)? };
                let v = self.unknown(ASKED, &dims);
                self.asked = true;
                self.w.asks.push(Ask { val: v.clone(), unit, form: Form::Number, noun: kind.noun.clone() });
                Q { v, kind }
            }
            Amt::Part(r) => match &n.of {
                Some(o) => { let q = self.set(o)?; Q { v: q.v.times(r), kind: q.kind } }
                None if n.more != 0 => {
                    let k = self.kind(n)?;
                    let d = self.dims_seen(&k)?;
                    let v = self.parallel(n.than.as_deref(), &k, &d)?;
                    return Ok(Q { v: v.times(&(&int(1) + &(r * &int(n.more.into())))), kind: k });
                }
                // "She gives half to Emil": half of what she has now
                None if n.noun.is_empty() && n.marks.is_empty() && !n.other && self.c.wh == crate::grammar::Wh::No && self.w.halves == 0 && self.subject.len() == 1 && !self.w.read.iter().any(|r| r.0 == self.w.now) => {
                    let Some(k) = self.w.kind.clone() else { return no("a share of what?") };
                    let all = self.stocks(Some(&self.subject.clone()), &k, None);
                    let [i] = all[..] else { return no("a share of what?") };
                    // The next one could be a share of all, or of what is left
                    self.w.halves += 1;
                    Q { v: self.level(i, false).times(r), kind: k }
                }
                None => return no("a share of what?"),
            },
            Amt::Times(r) => {
                let k = self.kind(n)?;
                let d = self.dims_seen(&k)?;
                let v = self.parallel(n.than.as_deref(), &k, &d)?;
                return Ok(Q { v: v.times(r), kind: k });
            }
            Amt::AskPart(_) | Amt::AskTimes => return no("this share has no place here"),
            Amt::No => {
                // "a bill of 147 euros", "a deposit of 20 dollars"
                if let (Some(o), true) = (&n.of, self.b.flag(&n.noun, "price") || self.b.flag(&n.noun, "total") || self.b.flag(&n.noun, "paid")) { if matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("money")) && o.noun.is_empty() && o.of.is_none() && o.more == 0 && o.per == Per::No && !n.many { self.hear(o); return self.quantity(o) } }
                // "a 36 euro bill": a note of that worth, or a bill for a meal
                if let (Some((x, u)), true, false) = (&n.size, self.b.flag(&n.noun, "price") || self.b.flag(&n.noun, "total") || self.b.flag(&n.noun, "paid"), n.many) { if u.dims == dim("money") { self.w.heard.push(x.clone()); return self.quantity(&Np { amt: Amt::Unit(x.clone(), u.clone()), known: true, ..Np::default() }) } }
                if n.other { return self.others(n) }
                if !n.pron.is_empty() { return self.set(n) }
                if n.det == "a" || !n.many && ["one", "each", "every"].contains(&n.det.as_str()) { return Ok(Q { v: Val::num(int(1)), kind: self.kind(n)? }) }
                // "Mrs Akin sews curtains": some, and nobody knows how many
                if n.det.is_empty() && n.amt == Amt::No && self.b.flag(&n.noun, "one thing") && self.beside_event() == "buy" { return Ok(Q { v: Val::num(int(1)), kind: self.kind(n)? }) }
                if n.det.is_empty() && n.own.is_none() && (n.many || self.b.flag(&n.noun, "mass")) && !n.noun.is_empty() { return self.qty(&Np { amt: Amt::Some, ..n.clone() }) }
                if n.det.is_empty() { return no("how many was not said") }
                return if n.many || self.b.flag(&n.noun, "mass") { self.set(n) } else { Ok(Q { v: Val::num(int(1)), kind: self.kind(n)? }) };
            }
        };
        if let (Some(o), Amt::Num(_)) = (&n.of, &n.amt) {
            // "13 of the pupils": the pupils must be there
            if !o.pron.is_empty() || o.det == "the" || o.own.is_some() { let q = self.set(o)?; return Ok(Q { v: base.v, kind: q.kind }) }
        }
        if n.noun == "pair" { if let Some(o) = &n.of { if o.amt == Amt::No && !o.noun.is_empty() {
            let of = self.kind(&Np { of: None, ..(**o).clone() })?;
            if !self.w.rates.iter().any(|r| r.per == base.kind) { self.w.rates.push(Rate { of, per: base.kind.clone(), val: Val::num(int(2)), who: None, sold: false, room: false, cap: false }); self.w.eqs_known("A pair is two.".into()) }
        } } }
        self.compared(n, base)
    }
    /// "A bill of 240 euros", "a way of 12 km": the amount itself
    fn sum_of(&mut self, n: &Np) -> R<Option<Q>> {
        let Some(o) = n.of.as_ref().filter(|o| matches!(o.amt, Amt::Unit(..)) && o.noun.is_empty() && matches!(n.amt, Amt::No) && !n.many) else { return Ok(None) };
        if !self.b.flag(&n.noun, "total") && !self.b.flag(&n.noun, "price") && self.b.fact(&n.noun, "attr").is_none() { return Ok(None) }
        if o.more != 0 || o.per != Per::No { return Ok(None) }
        Ok(Some(self.qty(o)?))
    }
    fn compared(&mut self, n: &Np, q: Q) -> R<Q> {
        if n.more == 0 { return Ok(q) }
        if n.than.is_none() && n.more == 1 {
            if n.another || n.amt == Amt::Some || n.amt == Amt::Ask { return Ok(q) }
            // "9 more marbles" are added to those that somebody has himself, or they are more than those of somebody else
            let me = self.subject.clone();
            match self.beside.clone() {
                Beside::Stock => {
                    let all = self.stocks(None, &q.kind, Some(&q.v.dims));
                    let others = all.iter().any(|i| !matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if me.contains(h)));
                    if !others { return no("more than what?") }
                    if me.is_empty() && self.pick(2) == 0 { return Ok(q) }
                }
                Beside::Flow(verb, _) => {
                    let old: Vec<(Vec<usize>, Vec<String>)> = self.w.flows.iter().filter(|f| !f.habit && self.close(&f.verb, &verb) && f.slots.iter().any(|s| s.0 == "goods" && self.covers(&q.kind, &s.2) && s.1.dims == q.v.dims)).map(|f| (f.who.clone(), f.tags.clone())).collect();
                    let other = old.iter().any(|f| f.0 != me);
                    let day = !self.days.is_empty() && old.iter().any(|f| self.days.iter().any(|d| !f.1.contains(d)));
                    if old.is_empty() || !other && !day && !n.behind { return Ok(q) }
                    if !((other || day) && n.behind) && self.pick(2) == 0 { return Ok(q) }
                }
                _ => return no("more than what?"),
            }
        }
        let v = self.parallel(n.than.as_deref(), &q.kind, &q.v.dims)?;
        Ok(Q { v: self.plus(&v, &q.v, n.more.into())?, kind: q.kind })
    }
    /// "the other 6", "the rest"
    pub fn others(&mut self, n: &Np) -> R<Q> {
        let k = if n.noun.is_empty() { self.w.kind.clone().ok_or(Why::No("the rest of what?".into()))? } else { self.kind(n)? };
        let all = self.stocks(None, &k, None);
        if all.len() != 1 { return no("the rest of what is open") }
        // "She keeps a quarter and gives the rest to him"
        if let Some((i, v, done)) = self.w.kept.clone().filter(|x| x.0 == all[0]) {
            if done { return no("the rest of what is open") }
            let v = self.plus(&self.level(i, false), &v, -1)?;
            self.w.kept = self.w.kept.take().map(|k| (k.0, k.1, true));
            return Ok(Q { v, kind: k });
        }
        Ok(Q { v: self.level(all[0], false), kind: k })
    }
    /// What an amount of this kind measures in the story
    pub fn dims_seen(&self, k: &Kind) -> R<Dims> {
        let mut v: Vec<Dims> = vec![];
        for x in self.w.last.iter() { if self.covers(k, &x.1) { v.push(x.0.dims.clone()) } }
        for l in &self.w.lines { if let Key::Stock { kind, .. } = &l.key { if self.covers(k, kind) { v.push(l.lv[0].dims.clone()) } } }
        for f in &self.w.flows { for s in &f.slots { if self.covers(k, &s.2) && !f.habit { v.push(s.1.dims.clone()) } if f.habit && self.covers(k, &s.2) { v.push(crate::words::join(&s.1.dims, &dim(if ["use"].contains(&f.event.as_str()) && s.1.dims.iter().any(|d| *d.0 == *"len" && *d.1 < 0) { "len" } else { "time" }), 1)) } } }
        for r in &self.w.rates { if self.covers(k, &r.of) { v.push(r.val.dims.clone()) } }
        for x in &self.w.wants { if self.covers(k, &x.1) { v.push(x.2.dims.clone()) } }
        for x in &self.w.packs { if self.covers(k, &x.of) { v.push(x.total.dims.clone()) } }
        v.dedup();
        if k.noun == "money" { return Ok(dim("money")) }
        // "The tank holds 90 litres", and nobody said of what
        if v.is_empty() && self.b.is_a(&k.noun, "fruit") { return Ok(Dims::new()) }
        if v.is_empty() && self.b.flag(&k.noun, "mass") { let bare: Vec<Dims> = self.w.lines.iter().filter(|l| matches!(&l.key, Key::Stock { kind, .. } if kind.noun.is_empty())).map(|l| l.lv[0].dims.clone()).collect(); if let [d] = bare.as_slice() { return Ok(d.clone()) } }
        match v.as_slice() { [] if self.b.flag(&k.noun, "mass") => open(format!("no amount of {} was told", k.noun)), [] => Ok(Dims::new()), [d] => Ok(d.clone()), _ => { let d = v[0].clone(); if v.iter().all(|x| *x == d) { Ok(d) } else { no("this is measured in two ways") } } }
    }
}
fn many_or(b: &Book, w: &str, many: bool) -> String {
    if many { crate::words::plural_of(b, w) } else { w.into() }
}
