//! Which words of a sentence fill a pattern: numbers with what they measure, persons and things.
use super::table::*;
use crate::grammar::{has, CLOSED, PREPS};
use crate::lex::{int, Kind, Token};
use crate::words::{book, dim, Dims, Unit};
use crate::world::Val;
use quod_num::Rat;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum Got {
    Q(Val),
    /// A person or thing by its name in this story
    K(String),
    Units(Vec<Unit>),
    /// A phrase that stands for a sum: worked out when the world is known
    Sum(Rc<(Rule, Env)>),
}
pub type Env = Vec<(String, Got)>;
/// Somebody or something the story spoke of: the name, whether it is a person, "he" or "she", and more than one
#[derive(Clone, Debug, PartialEq)]
pub struct Topic { pub key: String, pub person: bool, pub either: bool, pub sex: &'static str, pub many: bool }
pub struct Finder<'a> {
    pub t: &'a [Token],
    pub scene: &'a Scene,
    pub topics: &'a [Topic],
    /// The units of the story, for a number that stands alone
    pub units: &'a [Unit],
    pub left: std::cell::Cell<u32>,
    /// The story speaks of prices or wages: a bare number can be money
    pub priced: bool,
}
type Ways = Vec<(usize, Env)>;
pub fn dims_of(kind: &str) -> Option<Dims> {
    Some(match kind { "n" | "part" | "pct" => Dims::new(), "area" => Dims::from([("len".to_string(), 2)]), "speed" => Dims::from([("len".to_string(), 1), ("time".to_string(), -1)]), "len" | "mass" | "vol" | "time" | "year" | "money" | "temp" => dim(kind), _ => return None })
}
const DAYS: &str = "monday tuesday wednesday thursday friday saturday sunday";
const MONTHS: &str = "january february march april may june july august september october november december";
fn unit_of(w: &str, d: &Dims) -> Option<Unit> {
    book().unit(w).iter().find(|u| u.dims == *d).cloned()
}
impl Finder<'_> {
    fn w(&self, i: usize) -> &str { self.t.get(i).map_or("", |t| t.w.as_str()) }
    fn num(&self, i: usize) -> Option<Rat> { self.t.get(i).and_then(|t| t.num().cloned()) }
    /// All ways to fill these nodes from here
    pub fn row(&self, n: &[Node], i: usize, env: &Env) -> Ways {
        let Some((first, rest)) = n.split_first() else { return vec![(i, env.clone())] };
        if self.left.get() == 0 { return vec![] }
        self.left.set(self.left.get() - 1);
        let heads: Ways = match first {
            Node::Word(v) => if v.iter().any(|x| x == self.w(i) || x == "a" && self.w(i) == "an") { vec![(i + 1, env.clone())] } else { return vec![] },
            Node::Verb(v) => {
                let mut r = vec![];
                if v.contains(self.w(i)) { r.push((i + 1, env.clone())) }
                r
            }
            Node::Choice(ways, open) => {
                let mut r: Ways = ways.iter().flat_map(|w| self.row(w, i, env)).collect();
                if *open { r.push((i, env.clone())) }
                r
            }
            Node::Slot { name, kind, lax } => self.slot(kind, *lax, i).into_iter().filter_map(|(k, g)| {
                let mut e = env.clone();
                // The same name twice: the same thing twice
                if name == "_" { if matches!(g, Got::K(_)) { e.push(("_".into(), g)) } return Some((k, e)) }
                if let Some((_, old)) = e.iter().find(|x| x.0 == *name) { return match (old, &g) { (Got::K(a), Got::K(b)) if a == b => Some((k, e)), _ => None } }
                e.push((name.clone(), g));
                Some((k, e))
            }).collect(),
        };
        if rest.is_empty() { return heads }
        heads.into_iter().flat_map(|(k, e)| self.row(rest, k, &e)).collect()
    }
    fn slot(&self, kind: &str, lax: bool, i: usize) -> Vec<(usize, Got)> {
        if i >= self.t.len() { return vec![] }
        let one = |x: Option<(usize, Val)>| x.map(|(k, v)| (k, Got::Q(v))).into_iter().collect::<Vec<_>>();
        let count = |r: i64| Got::Q(Val::num(int(r)));
        match kind {
            "n" => one(self.num(i).filter(|_| !self.t[i].raw.contains('/') && self.w(i + 1) != "percent").map(|r| (i + 1, Val::num(r)))),
            "nth" => match (&self.t[i].k, self.w(i)) { (Kind::Ordinal(k), _) => vec![(i + 1, count(*k))], (_, "first") => vec![(i + 1, count(1))], (_, "second") => vec![(i + 1, count(2))], (_, "third") => vec![(i + 1, count(3))], _ => vec![] },
            "pct" => one(self.num(i).filter(|_| self.w(i + 1) == "percent").map(|r| (i + 2, Val::num(&r / &int(100))))),
            "part" => one(self.part(i).map(|(k, r)| (k, Val::num(r)))),
            "clock" => match &self.t[i].k { Kind::Time(m, _) => vec![(i + 1, Got::Q(Val::of(int(*m), dim("clock"))))], Kind::Num(r) if lax && r.is_int() && *r > int(0) && *r < int(25) => vec![(i + 1, Got::Q(Val::of(r * &int(60), dim("clock"))))], _ => vec![] },
            // Days and months count on, so that "from Monday to Thursday" is a number of days
            // The day, the month or the part of the day, by its word
            "date" => { let w = self.w(i); if DAYS.split(' ').chain(MONTHS.split(' ')).any(|x| x == w) || ["yesterday", "today", "tomorrow", "morning", "afternoon", "evening", "noon", "night"].contains(&w) { vec![(i + 1, Got::K(w.into()))] } else { vec![] } }
            "day" => { let w = self.w(i); DAYS.split(' ').position(|x| x == w).map(|k| k as i64).or_else(|| MONTHS.split(' ').position(|x| x == w).map(|k| 100 + k as i64)).map(|k| (i + 1, count(k))).into_iter().collect() }
            // "a day", "per hour", "every 3 hours", "each week", "daily"
            "each" => self.each(i),
            "every" => { let k = if ["every", "each"].contains(&self.w(i)) { i + 1 } else { return vec![] }; let mut r = self.amount(&dim("time"), false, k).map(|(k, v)| (k, Got::Q(v))).into_iter().collect::<Vec<_>>(); r.extend(self.period(k)); r }
            "period" => self.period(i),
            "unit" => { let u = self.units_at(i); if u.is_empty() { vec![] } else { vec![(i + 1, Got::Units(u))] } }
            // "come by car", "wear glasses": a few words that have to come back in the question
            "phrase" => {
                let mut words: Vec<String> = vec![];
                let mut v = vec![];
                for k in i..(i + 5).min(self.t.len()) {
                    let t = &self.t[k];
                    if t.k != Kind::Word && !["noon", "midnight"].contains(&t.w.as_str()) || ["and", "but", "then", "not", "of", "more", "than", "less", "each", "percent"].contains(&t.w.as_str()) { break }
                    if !["the", "a", "an", "are", "is", "do", "does", "have", "has"].contains(&t.w.as_str()) { words.push(book().verb(&t.w).first().map(|x| book().senses[x.0].word.clone()).filter(|_| !book().known_noun(&t.w)).or_else(|| book().noun(&t.w).first().map(|n| n.one.clone())).unwrap_or(t.w.clone())) }
                    if !words.is_empty() { v.push((k + 1, Got::K(words.join(" ")))) }
                }
                v.reverse();
                v
            }
            "thing" | "who" | "kind" => self.thing(kind, i),
            _ => match dims_of(kind) {
                Some(d) => { let mut v = one(self.amount(&d, lax, i)); if d == dim("time") { v.extend(one(self.amount(&dim("year"), false, i))) } v }
                None => {
                    let rules = self.scene.parts.get(kind).unwrap_or_else(|| panic!("no {kind}"));
                    rules.iter().flat_map(|r| self.row(&r.nodes, i, &vec![]).into_iter().map(move |(k, e)| (k, Got::Sum(Rc::new((r.clone(), e)))))).collect()
                }
            },
        }
    }
    fn units_at(&self, i: usize) -> Vec<Unit> {
        book().unit(self.w(i)).to_vec()
    }
    fn period(&self, i: usize) -> Vec<(usize, Got)> {
        if self.w(i).len() < 2 { return vec![] }
        self.units_at(i).into_iter().filter(|u| u.dims == dim("time") || u.dims == dim("year")).map(|u| (i + 1, Got::Q(Val::of(u.size.clone(), u.dims)))).collect()
    }
    fn each(&self, i: usize) -> Vec<(usize, Got)> {
        let day = |n: &str| book().unit(n).first().map(|u| Got::Q(Val::of(u.size.clone(), u.dims.clone()))).into_iter().map(|g| (i + 1, g)).collect();
        match self.w(i) {
            "daily" => day("day"), "hourly" => day("hour"), "weekly" => day("week"), "monthly" => day("month"), "yearly" | "annually" => day("year"),
            "a" | "an" | "per" | "each" | "every" => { let mut v = self.period(i + 1); if self.w(i) == "every" || self.w(i) == "each" { v.extend(self.amount(&dim("time"), false, i + 1).into_iter().chain(self.amount(&dim("year"), false, i + 1)).map(|(k, v)| (k, Got::Q(v)))) } v }
            _ => vec![],
        }
    }
    /// "3 hours 20 minutes", "12 km/h", "60 km an hour", and a number alone where the story has one unit for it
    fn amount(&self, d: &Dims, lax: bool, i: usize) -> Option<(usize, Val)> {
        let of = |r: Rat| Val::of(r, d.clone());
        if *d == dim("money") && self.t.get(i).is_some_and(|t| !t.mark()) && self.num(i).is_none() { return None }
        // "an hour", "half an hour", "a quarter of an hour"
        let (n, k) = match self.num(i) {
            Some(n) => (n, i + 1),
            None => {
                let (k, n) = match self.w(i) { "a" | "an" | "per" | "each" => (i + 1, int(1)), "half" if ["a", "an"].contains(&self.w(i + 1)) => (i + 2, Rat::frac(1, 2)), _ => return None };
                if self.w(i) == "a" && self.w(i + 1) == "quarter" && self.w(i + 2) == "of" && ["a", "an"].contains(&self.w(i + 3)) { (Rat::frac(1, 4), i + 4) } else { (n, k) }
            }
        };
        if let Some(u) = unit_of(self.w(k), d) {
            let (mut all, mut k, mut size) = (&n * &u.size, k + 1, u.size);
            // "2 hours and 35 minutes", "3 min 30"
            loop {
                let j = if self.w(k) == "and" { k + 1 } else { k };
                let (Some(m), Some(u)) = (self.num(j), unit_of(self.w(j + 1), d)) else { break };
                if u.size >= size { break }
                all = &all + &(&m * &u.size);
                size = u.size;
                k = j + 2;
            }
            return Some((k, of(all)));
        }
        // "36 square metres"
        if *d == dims_of("area").unwrap_or_default() && self.w(k) == "square" { if let Some(u) = unit_of(self.w(k + 1), &dim("len")) { return Some((k + 2, of(&n * &(&u.size * &u.size)))) } }
        // "at 12 and 18 km/h": the unit stands behind the last
        if self.num(i).is_some() && ["and", "by", "or", "to"].contains(&self.w(k)) && self.num(k + 1).is_some() { if let Some(u) = unit_of(self.w(k + 2), d) { return Some((k, of(&n * &u.size))) } }
        // "60 km an hour"
        if d.len() == 2 {
            let u = unit_of(self.w(k), &dim("len"))?;
            if !["a", "an", "per", "each", "every"].contains(&self.w(k + 1)) { return None }
            let t = unit_of(self.w(k + 2), &dim("time"))?;
            return Some((k + 3, of(&(&n * &u.size) / &t.size)));
        }
        if !lax || self.num(i).is_none() { return None }
        let told: Vec<&Unit> = self.units.iter().filter(|u| u.dims == *d).collect();
        match told.as_slice() {
            // "Milk costs 90 cents and bread 2.10": that is no number of cents
            [u] if *d == dim("money") && u.size < int(1) && !n.is_int() => Some((i + 1, of(n))),
            [u] if *d == dim("money") && u.size < int(1) && n < int(10) && self.t.windows(2).any(|w| unit_of(&w[1].w, d).is_some() && w[0].num().is_some_and(|m| *m >= int(10))) => None,
            [u] => Some((i + 1, of(&n * &u.size))), [] if *d == dim("money") && self.priced => Some((i + 1, of(n))), _ => None }
    }
    /// "a third", "two fifths", "3/4", "half", "20 percent"
    fn part(&self, i: usize) -> Option<(usize, Rat)> {
        if let Some(n) = self.num(i) {
            if self.w(i + 1) == "percent" { return Some((i + 2, &n / &int(100))) }
            if self.t[i].raw.contains('/') { return Some((i + 1, n)) }
            if self.w(i + 1) == "out" && self.w(i + 2) == "of" { let m = self.num(i + 3)?; return (!m.is_zero()).then(|| (i + 4, &n / &m)) }
            let k = one_over(&self.t.get(i + 1)?.w)?;
            return Some((i + 2, &n / &int(k)));
        }
        let k = if ["a", "one"].contains(&self.w(i)) { i + 1 } else { i };
        if self.w(k) == "half" && self.w(k + 1) != "a" && self.w(k + 1) != "an" { return Some((k + 1, Rat::frac(1, 2))) }
        if k == i { return None }
        one_over(self.w(k)).map(|n| (k + 1, Rat::frac(1, n)))
    }
    /// A person or a thing. A word that names none of those that were told is a new one
    fn thing(&self, kind: &str, i: usize) -> Vec<(usize, Got)> {
        let b = book();
        let w = self.w(i);
        let got = |k: usize, s: String| vec![(k, Got::K(s))];
        if ["i", "me", "we", "us", "you"].contains(&w) && kind != "kind" { return got(i + 1, if w == "me" { "i" } else if w == "us" { "we" } else { w }.into()) }
        // "Her age" is the age of her; "her brother" is somebody else
        let amount = b.is(self.w(i + 1), "quantity");
        if amount && w == "my" && kind != "kind" { return got(i + 1, "i".into()) }
        let named = w == "her" && !amount && !b.noun(self.w(i + 1)).is_empty() && !has(CLOSED, self.w(i + 1));
        if (["he", "she", "it", "they", "him", "her", "them"].contains(&w) || amount && w == "his") && kind != "kind" && !named {
            let fits = |t: &&Topic| match w { "it" => (!t.person || t.either) && !t.many, "he" | "him" | "his" => (t.person || t.either) && !t.many && t.sex != "she", "she" | "her" => (t.person || t.either) && !t.many && t.sex != "he", _ => t.many };
            let v: Vec<&Topic> = self.topics.iter().filter(fits).collect();
            // Where two can be meant, both are tried, and they have to lead to the same answer
            return if v.len() == 1 || w != "it" && v.len() <= 3 { v.iter().map(|t| (i + 1, Got::K(t.key.clone()))).collect() } else { vec![] };
        }
        let mut k = i;
        let det = ["a", "an", "the", "this", "that", "these", "those", "my", "his", "her", "their", "our", "its", "your"].contains(&w);
        if det { k += 1 }
        let mut owner = String::new();
        // "Tom's bike"
        if !det && self.t[i].cap && self.w(i + 1) == "'s" { owner = format!("{} ", self.w(i)); k = i + 2 }
        let mut out = if owner.is_empty() || kind == "kind" { vec![] } else { got(i + 1, w.into()) };
        // "Farmer Jones"
        if !det && owner.is_empty() && kind != "kind" && self.t[i].cap && b.is(w, "title") && self.t.get(i + 1).is_some_and(|n| n.k == Kind::Word && n.cap && !b.known_noun(&n.w)) && self.w(i + 2) != "'s" { return got(i + 2, format!("{w} {}", self.w(i + 1))) }
        if !det && owner.is_empty() && self.t[i].cap && (!self.t[i].first || !b.known_noun(w)) && !b.knows(w) | b.is(w, "name") {
            // "Mr Berg"
            let two = ["mr", "mrs", "ms", "dr"].contains(&w);
            if two { return got(i + 2, format!("{w} {}", self.w(i + 1))) }
            return if kind == "kind" { vec![] } else { got(i + 1, w.into()) };
        }
        let mut words: Vec<String> = vec![];
        // "2.1 l lemonade": the l is no thing
        if !det && k > 0 && self.num(k - 1).is_some() && !b.unit(w).is_empty() && !b.known_noun(w) { return vec![] }
        while words.len() < 4 {
            let Some(t) = self.t.get(k) else { break };
            let x = t.w.as_str();
            if t.k != Kind::Word || DAYS.split(' ').chain(MONTHS.split(' ')).any(|d| d == x && d != "may" && d != "march") || has(CLOSED, x) || has(PREPS, x) || !x.chars().all(|c| c.is_alphabetic() || c == '-') { break }
            for n in b.noun(x) {
                // "Finds 4 books boring": a word of no list is a thing only by itself
                if !words.is_empty() && !b.known_noun(x) && !det { continue }
                if n.one.len() < 2 || !b.unit(x).is_empty() && words.is_empty() && !det { continue }
                // "Ann's age" is a number and no thing
                if b.is(&n.one, "quantity") { continue }
                // "A caterer": a word of no list
                let person = person(&n.one) && (det || b.known_noun(x));
                if kind == "who" && !person { continue }
                let mut all = words.clone();
                all.push(n.one.clone());
                let mut key = format!("{owner}{}", all.join(" "));
                // "the ship" is the cargo ship that was told
                let the = det && w != "a" && w != "an";
                if the && !self.topics.iter().any(|t| t.key == key) {
                    let v: Vec<&Topic> = self.topics.iter().filter(|t| t.key.ends_with(&format!(" {key}"))).collect();
                    if let [t] = v.as_slice() { key = t.key.clone() }
                }
                out.push((k + 1, Got::K(key)));
            }
            // "How many bulbs work": several of them are no part of a longer name
            let many = !b.noun(x).is_empty() && b.noun(x).iter().all(|n| n.many && n.one != x);
            words.push(b.noun(x).first().map_or(x.to_string(), |n| if n.many { n.one.clone() } else { x.into() }));
            k += 1;
            if many && b.knows(self.w(k)) { break }
        }
        // The longest name first; a shorter one leaves words that no pattern takes
        out.sort_by_key(|x| std::cmp::Reverse(x.0));
        out.dedup_by(|a, b| a.0 == b.0 && matches!((&a.1, &b.1), (Got::K(x), Got::K(y)) if x == y));
        out
    }
    /// What the story can call "it" or "she" after this
    pub fn topic(&self, key: &str) -> Topic {
        let b = book();
        let last = key.rsplit(' ').next().unwrap_or(key);
        let name = b.is(key, "name") || !b.known_noun(last) && self.t.iter().any(|t| t.w == *key && t.cap);
        let person = name || self::person(key) || ["mr", "mrs", "ms", "dr"].iter().any(|t| key.starts_with(&format!("{t} ")));
        // "A caterer" and "a tower": words of no list, and either can be meant
        let either = !name && ["baby", "child", "infant", "kid"].contains(&last) || !name && !b.known_noun(last) && self::person(last);
        Topic { key: key.into(), person, either, sex: sex(key), many: self.t.iter().any(|t| b.noun(&t.w).iter().any(|n| n.many && n.one == last)) }
    }
}
/// "last" is the last word that counts: a tall painter is a painter
pub fn person(key: &str) -> bool {
    let noun = key.rsplit(' ').next().unwrap_or(key);
    if book().is(key, "name") { return true }
    book().person(noun) && !(noun != key && book().known_noun(noun) && book().is(noun, "name")) || !book().known_noun(noun) && ["er", "or", "ist"].iter().any(|e| noun.ends_with(e))
}
pub fn sex(key: &str) -> &'static str {
    let b = book();
    let is = |s: &str| b.sense(key, "name").or(b.sense(key.rsplit(' ').next().unwrap_or(key), "noun")).is_some_and(|x| x.has(s));
    if is("he") || key.starts_with("mr ") { "he" } else if is("she") || key.starts_with("mrs ") || key.starts_with("ms ") { "she" } else { "" }
}
pub fn one_over(w: &str) -> Option<i64> {
    let w = w.strip_suffix('s').unwrap_or(w);
    ["", "", "half", "third", "quarter", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"].iter().position(|x| *x == w && !x.is_empty()).map(|k| k as i64).or(match w { "fourth" => Some(4), "twentieth" => Some(20), "hundredth" => Some(100), _ => None })
}
