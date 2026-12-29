//! The phrases of a sentence: who and what (`Np`), size and comparison (`Adj`), what happens (`Clause`). Every way to read a
//! sentence as phrases is kept, and each has to use every word.
use crate::lex::{int, Kind, Token};
use crate::words::{book, Book, Form, Noun, Unit};
use quod_num::Rat;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Amt {
    #[default]
    No,
    Num(Rat),
    /// 3 kg, 20 euros
    Unit(Rat, Unit),
    /// Told without a number
    Some,
    Ask,
    AskUnit(Unit),
    /// A share or a multiple of what stands in `of`
    Part(Rat),
    AskPart(bool),
    /// 3 times as many as; the other side stands in `than`
    Times(Rat),
    AskTimes,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Per { #[default] No, Each, Of(Box<Np>) }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Np {
    /// a, the, this, each, all, which, what
    pub det: String,
    pub amt: Amt,
    /// 1: more, -1: fewer
    pub more: i8,
    /// "than Tom has now"
    pub now: bool,
    /// "than Tom was 3 years ago", "than Tom had last week": the time back, or nothing if it is not known how long
    pub back: Option<Option<(Rat, Unit)>>,
    /// "3 pens more": the word stands behind; "another 3"
    pub behind: bool,
    pub another: bool,
    /// The other 6, the rest
    pub other: bool,
    pub marks: Vec<String>,
    pub noun: String,
    pub many: bool,
    pub known: bool,
    pub pron: String,
    pub name: String,
    pub time: Option<(i64, bool)>,
    pub nth: Option<i64>,
    /// A 50 dollar note, a 2 litre jug
    pub size: Option<(Rat, Unit)>,
    pub of: Option<Box<Np>>,
    pub own: Option<Box<Np>>,
    pub than: Option<Box<Np>>,
    pub per: Per,
    pub post: Vec<Pp>,
    pub rel: Vec<Clause>,
    pub and: Vec<Np>,
    /// "got 18 words right"
    pub state: String,
    /// 3 to 2, 3:2:1, one part
    pub ratio: Vec<Rat>,
    pub at: (usize, usize),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Pp { pub prep: String, pub np: Np }
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Deg { #[default] Plain, More, Most, As }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Adj {
    pub word: String,
    pub deg: Deg,
    pub by: Amt,
    pub times: Option<Rat>,
    pub ask_times: bool,
    pub than: Option<Box<Np>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Tense { #[default] Now, Past, Will }
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Wh { #[default] No, Amount, When, Which }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Clause {
    pub subj: Option<Np>,
    pub verb: String,
    pub senses: Vec<usize>,
    pub tense: Tense,
    pub not: bool,
    pub modal: String,
    pub passive: bool,
    pub perfect: bool,
    pub objs: Vec<Np>,
    pub adj: Option<Adj>,
    pub pps: Vec<Pp>,
    pub advs: Vec<String>,
    pub to: Option<Box<Clause>>,
    pub wh: Wh,
    /// after, when, if: a clause that comes with this one
    pub link: String,
    /// ", half as many as Milan": it says more about the amount before
    pub same: bool,
    /// It gives the reason: "because she bought 6"
    pub cause: bool,
    /// The verb was left out and taken from the clause before
    pub short: bool,
    pub at: (usize, usize),
}
type Ways<T> = Vec<(T, usize)>;
pub struct TooMany;
pub struct Grammar<'a> {
    t: &'a [Token],
    b: &'static Book,
    left: Cell<u32>,
    seen: RefCell<HashMap<usize, Ways<Np>>>,
    /// How far any reading came
    pub far: Cell<usize>,
}
pub const PREPS: &str = "in on at to from into onto for with of by after before during over under between without off per out until till since about behind near through around along inside outside than towards like against within above below across among via against worth plus including";
const MODALS: &str = "will would can could must should may might shall";
pub const CLOSED: &str = "a an the this that these those each every all no some both another i you he she it we they me him her us them my your his its our their mine hers ours theirs is are was were am be been being has have had do does did not and or but so if when while because who whom which what where how why there than as more less fewer most least many much few several any other one ones then also none nobody nothing everybody everyone everything somebody someone something anybody anyone anything";
pub fn has(list: &str, w: &str) -> bool {
    !w.is_empty() && list.split(' ').any(|x| x == w)
}
fn asks_np(n: &Np) -> bool {
    matches!(n.amt, Amt::Ask | Amt::AskPart(_))
}
/// Verbs whose part with "to" is what is wanted or begun, and no purpose
const AIMS: &str = "want need have like plan try start begin stop ask tell take be use go come get hope learn decide wait help manage seem";
fn unnumbered(n: &Np) -> bool {
    n.amt == Amt::No && n.time.is_none() && n.size.is_none()
}
/// "Ben had 20 before he lost 6", "before Ben lost 6, he had 20": first the one, then what "before" speaks of
fn order(v: &mut [Clause]) {
    if v.iter().any(|c| c.wh != Wh::No) { return }
    let n = v.len();
    if n < 2 { return }
    if v[n - 2].link == "before" && v[n - 1].link.is_empty() {
        // The name can stand in the part that is told second
        let name = |s: &Option<Np>| s.as_ref().is_some_and(|s| !s.name.is_empty());
        if name(&v[n - 2].subj) && v[n - 1].subj.as_ref().is_some_and(|s| has("he she it they", &s.pron)) { v[n - 1].subj = v[n - 2].subj.clone() }
        v.swap(n - 2, n - 1);
    } else if v[n - 1].link != "before" { return }
    v[n - 1].link.clear();
    v[n - 1].advs.push("then".into());
}
impl<'a> Grammar<'a> {
    pub fn new(t: &'a [Token]) -> Self {
        Grammar { t, b: book(), left: Cell::new(60_000), seen: RefCell::new(HashMap::new()), far: Cell::new(0) }
    }
    fn w(&self, i: usize) -> &str {
        self.t.get(i).map_or("", |t| t.w.as_str())
    }
    fn is(&self, i: usize, list: &str) -> bool {
        self.t.get(i).is_some_and(|t| t.k == Kind::Word || t.w == "one") && has(list, self.w(i))
    }
    fn num(&self, i: usize) -> Option<Rat> {
        self.t.get(i)?.num().cloned()
    }
    fn end(&self, i: usize) -> bool {
        i >= self.t.len()
    }
    fn spend(&self, i: usize) -> bool {
        self.far.set(self.far.get().max(i));
        self.left.set(self.left.get().saturating_sub(1));
        self.left.get() > 0
    }
    /// Marks and a noun: "small red cups"
    fn nouns(&self, i: usize) -> Ways<(Vec<String>, Noun)> {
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
                if !may { for n in self.b.noun(&t.w) { r.push(((marks.clone(), n), j + 1)) } }
            }
            let nouns = self.b.noun(&t.w);
            let plural = !nouns.is_empty() && nouns.iter().all(|n| n.many);
            let shape = self.b.verb(&t.w).iter().any(|(_, f)| matches!(f, Form::Done | Form::Ing));
            let mark = self.b.is(&t.w, "adj") || !nouns.is_empty() && !plural || shape;
            if !mark || has(PREPS, &t.w) || self.b.is(&t.w, "adv") && !self.b.is(&t.w, "adj") { break }
            marks.push(nouns.first().map_or(t.w.clone(), |n| n.one.clone()));
        }
        r
    }
    /// Three quarters, a third, 40 percent, twice
    fn part(&self, i: usize) -> Option<(Rat, usize)> {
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
    fn units(&self, i: usize) -> Vec<(Unit, usize)> {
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
    fn measure(&self, i: usize) -> Ways<(Rat, Unit)> {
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
    fn name(&self, i: usize) -> Ways<Np> {
        let mut r = vec![];
        let Some(t) = self.t.get(i) else { return r };
        if t.k != Kind::Word || has(CLOSED, &t.w) && t.w != "will" || self.b.flag(&t.w, "when") { return r }
        let np = |j: usize, name: String| Np { name, at: (i, j), ..Np::default() };
        let title = self.b.sense(&t.w, "title");
        if title.is_some() {
            let next = self.t.get(i + 1);
            if next.is_some_and(|n| n.cap || n.w.len() == 1 && n.w != "a" || n.num().is_some() && t.cap || n.w.len() == 2 && n.w.starts_with(|c: char| c.is_ascii_digit())) {
                let mut n = np(i + 2, format!("{} {}", t.raw, self.t[i + 1].raw));
                n.noun = t.w.clone();
                r.push((n, i + 2));
            }
        }
        // "Pipe A", "tap B": one of several with the same name
        if title.is_none() && self.b.known_noun(&t.w) && self.t.get(i + 1).is_some_and(|n| n.cap && n.raw.len() == 1 && !n.first && !self.t.get(i + 2).is_some_and(|x| x.cap)) {
            let noun = t.w.clone();
            let mut n = np(i + 2, format!("{} {}", noun, self.t[i + 1].raw));
            n.noun = noun;
            r.push((n, i + 2));
        }
        if self.b.is(&t.w, "name") {
            // Mum, Grandpa, Ann
            r.push((np(i + 1, t.raw.clone()), i + 1));
            return r;
        }
        let free = !self.b.known_noun(&t.w) && self.b.verb(&t.w).is_empty() && !self.b.is(&t.w, "adv") && !self.b.is(&t.w, "adj") && !has(PREPS, &t.w) && self.b.unit(&t.w).is_empty();
        if t.cap && title.is_none() && (free || !t.first && !self.b.is(&t.w, "adv")) {
            r.push((np(i + 1, t.raw.clone()), i + 1));
            if self.t.get(i + 1).is_some_and(|n| n.cap && n.k == Kind::Word) { r.push((np(i + 2, format!("{} {}", t.raw, self.t[i + 1].raw)), i + 2)) }
        }
        r
    }
    pub fn np(&self, i: usize) -> Ways<Np> {
        if let Some(r) = self.seen.borrow().get(&i) { return r.clone() }
        if self.end(i) || !self.spend(i) { return vec![] }
        self.seen.borrow_mut().insert(i, vec![]);
        let mut r: Ways<Np> = vec![];
        let mut todo = self.owned(i);
        let mut k = 0;
        while let Some((n, j)) = todo.pop() {
            k += 1;
            if k > 300 { self.left.set(0); return vec![] }
            self.after(&n, j, &mut todo);
            let mut n = n;
            n.at = (i, j);
            if !r.contains(&(n.clone(), j)) { r.push((n, j)) }
        }
        self.seen.borrow_mut().insert(i, r.clone());
        r
    }
    /// "Tom's sister's bike": a phrase and what belongs to it
    fn owned(&self, i: usize) -> Ways<Np> {
        let mut r = self.core(i);
        let mut from = 0;
        for _ in 0..2 {
            let now = r.len();
            for k in from..now {
                let (n, j) = r[k].clone();
                if self.w(j) != "'s" || !matches!(n.amt, Amt::No) { continue }
                for (x, e) in self.head(j + 1, "the") { r.push((Np { own: Some(Box::new(n.clone())), ..x }, e)) }
                r.push((Np { own: Some(Box::new(n)), noun: "one".into(), known: true, ..Np::default() }, j + 1));
            }
            from = now;
        }
        r
    }
    /// What can stand after a determiner: "3 other red cups", "first game"
    fn head(&self, i: usize, det: &str) -> Ways<Np> {
        let mut r = vec![];
        let base = Np { det: det.into(), known: true, ..Np::default() };
        let mut j = i;
        let mut b = base.clone();
        if self.is(j, "other remaining rest") {
            b.other = true;
            if self.w(j) == "rest" { r.push((b.clone(), j + 1)); return r }
            j += 1;
        }
        // "a 15 percent tip"
        if let (Some(n), true) = (self.num(j), self.is(j + 1, "percent %")) { for ((m, x), e) in self.nouns(j + 2) { r.push((Np { amt: Amt::Part(&n / &int(100)), marks: m, noun: x.one, known: x.known, ..b.clone() }, e)) } }
        if let Some(n) = self.num(j) {
            for ((n, u), e) in self.measure(j) { r.push((Np { amt: Amt::Unit(n, u), ..b.clone() }, e)) }
            b.amt = Amt::Num(n);
            j += 1;
            if self.is(j, "other remaining") { b.other = true; j += 1 }
            r.push((b.clone(), j));
        } else if let Some(Kind::Ordinal(n)) = self.t.get(j).map(|t| t.k.clone()) {
            b.nth = Some(n);
            j += 1;
            r.push((b.clone(), j));
        } else if self.is(j, "first second third last next") {
            b.nth = Some(match self.w(j) { "first" => 1, "second" => 2, "third" => 3, "next" => 0, _ => -1 });
            j += 1;
            if self.is(j - 1, "last first next") { for ((n, u), e) in self.measure(j) { r.push((Np { amt: Amt::Unit(n, u), ..b.clone() }, e)) } }
            r.push((b.clone(), j));
        } else if b.other { r.push((b.clone(), j)) }
        // "a 50 dollar note", "a 2 litre jug", "a 5 metre tall tree"
        if let Amt::Num(n) = &b.amt.clone() {
            for (u, k) in self.units(j) {
                let k = if self.b.sense(self.w(k), "adj").is_some_and(|s| s.get("of").is_some()) { k + 1 } else { k };
                for ((m, x), e) in self.nouns(k) { r.push((Np { amt: Amt::No, size: Some((n.clone(), u.clone())), marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() }, e)) }
            }
        }
        for ((m, x), e) in self.nouns(j) { r.push((Np { marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() }, e)) }
        r
    }
    /// "her brother Tim", "the baker Tom": who, and the name
    fn core(&self, i: usize) -> Ways<Np> {
        let mut r = self.kernel(i);
        let mut named = vec![];
        for (n, e) in &r {
            if !self.b.person(&n.noun) || n.many || n.amt != Amt::No || !n.name.is_empty() || n.of.is_some() || !["", "the"].contains(&n.det.as_str()) || n.own.is_none() && n.det.is_empty() { continue }
            if self.t.get(*e).is_some_and(|t| t.cap && t.k == Kind::Word) { for (x, k) in self.name(*e) { if !x.name.is_empty() && x.noun.is_empty() { named.push((Np { name: x.name, marks: vec![], ..n.clone() }, k)) } } }
        }
        r.extend(named);
        r
    }
    fn kernel(&self, i: usize) -> Ways<Np> {
        let mut r = self.name(i);
        // "After he sold some,"
        if self.w(i) == "some" && (self.end(i + 1) || self.w(i + 1) == ",") { r.push((Np { amt: Amt::Some, many: true, known: true, at: (i, i + 1), ..Np::default() }, i + 1)) }
        let Some(t) = self.t.get(i) else { return r };
        // "3 to 2", "3 to 4"; "one part syrup"
        if let Some(n) = self.num(i) {
            if self.w(i + 1) == "to" { if let Some(m) = self.num(i + 2) { r.push((Np { ratio: vec![n.clone(), m], known: true, ..Np::default() }, i + 3)) } }
            if self.is(i + 1, "part parts") { let k = if self.w(i + 2) == "of" { i + 3 } else { i + 2 }; for ((m, x), e) in self.nouns(k) { r.push((Np { ratio: vec![n.clone()], marks: m, noun: x.one, many: x.many, known: x.known, ..Np::default() }, e)) } }
        }
        if let Kind::Ratio(v) = &t.k { return vec![(Np { ratio: v.clone(), known: true, ..Np::default() }, i + 1)] }
        if self.is(i, "the a") && self.w(i + 1) == "ratio" {
            if let Some(Kind::Ratio(v)) = self.t.get(i + 2).map(|t| &t.k) { r.push((Np { noun: "ratio".into(), ratio: v.clone(), known: true, ..Np::default() }, i + 3)) }
            if let Some(m) = self.num(i + 2) { let mut v = vec![m]; let mut j = i + 3; while self.is(j, "to") || self.w(j) == ":" { let Some(m) = self.num(j + 1) else { break }; v.push(m); j += 2 } if v.len() > 1 { r.push((Np { noun: "ratio".into(), ratio: v, known: true, ..Np::default() }, j)) } }
        }
        if let Kind::Time(m, sure) = t.k { return vec![(Np { time: Some((m, sure)), known: true, ..Np::default() }, i + 1)] }
        if t.mark() { return vec![] }
        let blank = Np { known: true, ..Np::default() };
        // I, she, them, this
        if self.is(i, "i you he she it we they me him her us them there this that these those mine hers ours theirs") {
            r.push((Np { pron: t.w.clone(), ..blank.clone() }, i + 1));
        }
        if self.is(i, "my your his her its our their") {
            let own = Some(Box::new(Np { pron: t.w.clone(), ..blank.clone() }));
            for (n, e) in self.head(i + 1, "the") { r.push((Np { own: own.clone(), ..n }, e)) }
            return r;
        }
        if self.is(i, "the this that these those each every both") {
            for (n, e) in self.head(i + 1, if t.w == "every" { "each" } else { &t.w }) {
                r.push((n, e));
            }
            if self.is(i, "each both") { r.push((Np { det: t.w.clone(), ..blank.clone() }, i + 1)) }
        }
        if self.w(i) == "every" {
            for ((n, u), e) in self.measure(i + 1).into_iter().chain(self.units(i + 1).into_iter().map(|(u, e)| ((int(1), u), e))) { r.push((Np { det: "every".into(), amt: Amt::Unit(n, u), ..blank.clone() }, e)) }
        }
        if self.w(i) == "all" || self.w(i) == "both" {
            let j = if self.w(i + 1) == "of" { i + 2 } else { i + 1 };
            for (n, e) in self.owned(j) { if self.w(i + 1) != "all" && n.det != "all" { r.push((Np { det: "all".into(), ..n }, e)) } }
        }
        // "at a steady 80 km/h", "a total of 12 km"
        if self.is(i, "a an the") && self.is(i + 1, "steady constant average total further full good whole fixed") {
            let j = if self.w(i + 2) == "of" { i + 3 } else { i + 2 };
            if self.num(j).is_some() { for ((n, u), e) in self.measure(j) { r.push((Np { amt: Amt::Unit(n, u), ..blank.clone() }, e)) } }
        }
        if self.is(i, "a an the") && self.w(i + 2) == "of" && (self.b.fact(self.w(i + 1), "attr").is_some()) && self.num(i + 3).is_some() { for ((n, u), e) in self.measure(i + 3) { r.push((Np { amt: Amt::Unit(n, u), ..blank.clone() }, e)) } }
        if self.is(i, "a an") {
            for (n, e) in self.head(i + 1, "a") { if !matches!(n.amt, Amt::Num(_)) && n.nth.is_none() { r.push((n, e)) } }
        }
        // Another 5, another cup
        if self.w(i) == "another" {
            for (n, e) in self.core(i + 1).into_iter().chain(self.head(i + 1, "a")) {
                if n.pron.is_empty() && n.name.is_empty() && (n.det.is_empty() || n.det == "a") { r.push((Np { more: 1, another: true, ..n }, e)) }
            }
            return r;
        }
        // Amounts without a number
        for (words, amt) in [("how many", Amt::Ask), ("how much", Amt::Ask), ("some", Amt::Some), ("a few", Amt::Some), ("a couple of", Amt::Some), ("several", Amt::Some), ("many", Amt::Some), ("most", Amt::Some), ("more", Amt::Some), ("no", Amt::Num(int(0))), ("none", Amt::Num(int(0)))] {
            let n = words.split(' ').count();
            if !words.split(' ').enumerate().all(|(k, x)| self.is(i + k, x)) { continue }
            let mut b = Np { amt: amt.clone(), more: i8::from(words == "more"), many: words == "how many", ..blank.clone() };
            let mut j = i + n;
            if amt == Amt::Ask && self.w(j) == "times" {
                for (x, e) in self.than(j + 1) { r.push((Np { amt: Amt::AskTimes, than: x, ..blank.clone() }, e)) }
                r.push((Np { amt: Amt::AskTimes, ..blank.clone() }, j + 1));
            }
            if amt == Amt::Ask && self.w(j) == "percent" { r.push((Np { amt: Amt::AskPart(true), ..blank.clone() }, j + 1)); if self.is(j + 1, "more less fewer") { r.push((Np { amt: Amt::AskPart(true), more: if self.w(j + 1) == "more" { 1 } else { -1 }, ..blank.clone() }, j + 2)) } }
            if self.is(j, "more fewer less") && words != "more" { b.more = if self.w(j) == "more" { 1 } else { -1 }; j += 1 }
            r.push((b.clone(), j));
            for (u, e) in self.units(j) {
                let u = if amt == Amt::Ask { Amt::AskUnit(u) } else if amt == Amt::Num(int(0)) { Amt::Unit(int(0), u) } else { Amt::Some };
                let y = Np { amt: u, ..b.clone() };
                if self.is(e, "more fewer less") { r.push((Np { more: if self.w(e) == "more" { 1 } else { -1 }, ..y.clone() }, e + 1)) }
                r.push((y, e));
            }
            for ((m, x), e) in self.nouns(j) {
                let y = Np { marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() };
                if self.is(e, "more fewer less") { r.push((Np { more: if self.w(e) == "more" { 1 } else { -1 }, ..y.clone() }, e + 1)) }
                if y.more != 0 && amt == Amt::Ask { for (z, e) in self.than(e) { r.push((Np { than: z, ..y.clone() }, e)) } }
                r.push((y, e));
            }
        }
        if self.is(i, "what which") {
            let j = i + 1;
            if self.is(j, "fraction percentage percent share proportion part") { r.push((Np { amt: Amt::AskPart(self.is(j, "percentage percent")), ..blank.clone() }, j + 1)) }
            else { for ((m, x), e) in self.nouns(j) { r.push((Np { det: "which".into(), marks: m, noun: x.one, many: x.many, known: x.known, ..blank.clone() }, e)) } }
        }
        // Shares and multiples
        if let Some((p, j)) = self.part(i) {
            let b = Np { amt: Amt::Part(p.clone()), ..blank.clone() };
            r.push((b.clone(), j));
            // "25 percent off", "19% tax", "one third almonds"
            if self.w(j) == "off" { r.push((Np { noun: "discount".into(), ..b.clone() }, j + 1)) }
            for ((m, x), e) in self.nouns(j) { if x.one != "one" { r.push((Np { marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() }, e)) } }
            if self.w(j) == "of" { for (n, e) in self.np(j + 1) { r.push((Np { of: Some(Box::new(n)), ..b.clone() }, e)) } }
            else if self.is(j, "the my his her their our its that this") || self.w(i) == "half" && self.is(j, "a an") { for (n, e) in self.owned(j) { r.push((Np { of: Some(Box::new(n)), ..b.clone() }, e)) } }
            if self.is(j, "more less fewer") {
                let b = Np { more: if self.w(j) == "more" { 1 } else { -1 }, ..b.clone() };
                for (x, e) in self.than(j + 1) { r.push((Np { than: x, ..b.clone() }, e)) }
                for ((m, x), e) in self.nouns(j + 1) { for (y, e) in self.than(e) { r.push((Np { than: y, marks: m.clone(), noun: x.one.clone(), many: true, ..b.clone() }, e)) } }
            }
            if self.w(j) == "as" && self.is(j + 1, "many much") {
                let b = Np { amt: Amt::Times(p), ..blank.clone() };
                r.push((b.clone(), j + 2));
                for (x, e) in self.than(j + 2) { r.push((Np { than: x, ..b.clone() }, e)) }
                for ((m, x), e) in self.nouns(j + 2) {
                    let b = Np { marks: m, noun: x.one, many: true, known: x.known, ..b.clone() };
                    r.push((b.clone(), e));
                    for (y, e) in self.than(e) { r.push((Np { than: y, ..b.clone() }, e)) }
                }
            }
        }
        // 5, 5 more cups, 5 kg, 5 of them
        let measures = self.measure(i);
        for ((n, u), e) in measures.iter().cloned() {
            let b = Np { amt: Amt::Unit(n.clone(), u.clone()), ..blank.clone() };
            if self.is(e, "more less fewer") {
                let b = Np { more: if self.w(e) == "more" { 1 } else { -1 }, behind: true, ..b.clone() };
                r.push((b.clone(), e + 1));
                for (x, e) in self.than(e + 1) { r.push((Np { than: x, ..b.clone() }, e)) }
            }
            r.push((b, e));
        }
        if let Some(n) = self.num(i) {
            let clock = |x: &Noun| !self.b.unit(&x.one).is_empty() && self.b.flag(&x.one, "when");
            let mut b = Np { amt: Amt::Num(n.clone()), many: true, ..blank.clone() };
            let mut j = i + 1;
            for (u, k) in self.units(i + 2) { if let Some(m) = self.num(i + 1) { for ((ms, x), e) in self.nouns(k) { r.push((Np { size: Some((m.clone(), u.clone())), marks: ms, noun: x.one, known: x.known, ..b.clone() }, e)) } } }
            if self.is(j, "more less fewer other") {
                if self.w(j) == "other" { b.other = true } else { b.more = if self.w(j) == "more" { 1 } else { -1 } }
                j += 1;
            }
            r.push((b.clone(), j));
            for (x, e) in self.than(j) { if b.more != 0 { r.push((Np { than: x, ..b.clone() }, e)) } }
            for ((m, x), e) in self.nouns(j) {
                if clock(&x) { continue }
                if n.is_one() == x.many && self.b.known_noun(&x.one) && x.one != self.w(e - 1) { continue }
                let mut y = Np { marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() };
                let mut e = e;
                if b.more == 0 && self.is(e, "more less fewer") { y.more = if self.w(e) == "more" { 1 } else { -1 }; y.behind = true; e += 1 }
                // "One car in four"
                if y.more == 0 && y.of.is_none() && self.w(e) == "in" && n.is_int() { if let Some(m) = self.num(e + 1).filter(|m| n < *m) { if self.nouns(e + 2).is_empty() && self.units(e + 2).is_empty() {
                    r.push((Np { amt: Amt::Part(&n / &m), of: Some(Box::new(Np { det: "the".into(), many: true, amt: Amt::No, ..y.clone() })), ..blank.clone() }, e + 2));
                } } }
                if y.more != 0 { for (z, e) in self.than(e) { r.push((Np { than: z, ..y.clone() }, e)) } }
                r.push((y, e));
            }
        }
        // Things without an article
        if !has(CLOSED, &t.w) && t.k == Kind::Word {
            for ((m, x), e) in self.nouns(i) {
                if x.one == "one" { continue }
                let verb = !x.known && !self.b.verb(&self.t[e - 1].w).is_empty();
                if verb && !self.b.verb(&self.t[e - 1].w).iter().any(|v| v.1 == Form::Ing) { continue }
                if verb || !x.known && !x.many && i > 0 && !self.b.verb(self.w(i - 1)).is_empty() || x.many || self.b.flag(&x.one, "mass") || self.b.flag(&x.one, "bare") || self.b.flag(&x.one, "one thing") || self.b.flag(&x.one, "event") { r.push((Np { marks: m, noun: x.one, many: x.many, known: x.known, ..Np::default() }, e)) }
            }
        }
        r
    }
    /// "than Tom", "as Tom does", "than on Monday"
    fn than(&self, i: usize) -> Vec<(Option<Box<Np>>, usize)> {
        if !self.is(i, "than as") { return vec![] }
        let mut r = vec![];
        for (n, e) in self.owned(i + 1) {
            r.push((Some(Box::new(n.clone())), e));
            if self.is(e, "does did do has had have is was are am") {
                // "as old as Eva was 2 years ago"
                if self.is(e, "had was were did") {
                    let ago = self.measure(e + 1).into_iter().filter(|(_, k)| self.is(*k, "ago earlier before")).collect::<Vec<_>>();
                    let gone = self.adv(e + 1).into_iter().find(|a| self.b.sense(&a.0, "adv").is_some_and(|s| s.has("gone") || s.has("first") || s.has("when") && !s.has("now")));
                    if !ago.is_empty() { for (m, k) in ago { r.push((Some(Box::new(Np { back: Some(Some(m)), ..n.clone() })), k + 1)) } continue }
                    // "than Max had on Monday"
                    let day = self.is(e + 1, "on in at since during") && { let k = if self.is(e + 2, "the last this") { e + 3 } else { e + 2 }; self.b.noun(self.w(k)).iter().any(|n| self.b.flag(&n.one, "when")) };
                    if day { let k = if self.is(e + 2, "the last this") { e + 4 } else { e + 3 }; r.push((Some(Box::new(Np { back: Some(None), ..n })), k)); continue }
                    if let Some(a) = gone { r.push((Some(Box::new(Np { back: Some(None), ..n })), a.1)); continue }
                }
                r.push((Some(Box::new(n.clone())), e + 1));
                // "as old as Eva is now": at that time, and not at the time of the sentence
                if self.is(e, "is are am has have") && self.is(e + 1, "now today") { r.push((Some(Box::new(Np { now: true, ..n })), e + 2)) }
            }
        }
        if self.is(i + 1, "on in yesterday") { for (p, e) in self.pp(i + 1) { r.push((Some(Box::new(Np { post: vec![p], known: true, ..Np::default() })), e)) } if self.w(i + 1) == "yesterday" { r.push((Some(Box::new(Np { noun: "yesterday".into(), ..Np::default() })), i + 2)) } }
        r
    }
    /// What can follow a phrase and belongs to it
    fn after(&self, n: &Np, j: usize, out: &mut Ways<Np>) {
        if self.end(j) || !self.spend(j) { return }
        let some = !unnumbered(n);
        let put = |x: Np, e: usize, out: &mut Ways<Np>| out.push((x, e));
        if self.w(j) == "of" && n.of.is_none() && n.pron.is_empty() && n.name.is_empty() && !matches!(n.amt, Amt::Part(_)) && n.per == Per::No {
            for (x, e) in self.np(j + 1) { put(Np { of: Some(Box::new(x)), ..n.clone() }, e, out) }
            for (x, e) in self.many(j + 1) { put(Np { of: Some(Box::new(x)), ..n.clone() }, e, out) }
        }
        // "18 out of 20 words"
        if self.w(j) == "out" && self.w(j + 1) == "of" && n.of.is_none() && matches!(n.amt, Amt::Num(_)) && n.noun.is_empty() && n.more == 0 && self.num(j + 2).is_some() { for (x, e) in self.np(j + 2) { put(Np { of: Some(Box::new(Np { det: "the".into(), ..x })), ..n.clone() }, e, out) } }
        let open = n.per == Per::No && n.post.is_empty();
        if open && (some && n.time.is_none() || n.noun == "price") {
            if self.is(j, "each apiece") { put(Np { per: Per::Each, ..n.clone() }, j + 1, out) }
            if self.is(j, "a an per each every for") && (self.w(j) != "for" || self.is(j + 1, "every each")) {
                let k = if self.w(j) == "for" { j + 2 } else { j + 1 };
                for (u, e) in self.units(k) { put(Np { per: Per::Of(Box::new(Np { amt: Amt::Unit(int(1), u), known: true, ..Np::default() })), ..n.clone() }, e, out) }
                for ((m, x), e) in self.nouns(k) { if !x.many && x.one != "one" { put(Np { per: Per::Of(Box::new(Np { det: "each".into(), marks: m, noun: x.one, known: x.known, ..Np::default() })), ..n.clone() }, e, out) } }
                if self.is(j, "per every") || self.w(k - 1) == "every" { for ((q, u), e) in self.measure(k) { put(Np { per: Per::Of(Box::new(Np { amt: Amt::Unit(q, u), known: true, ..Np::default() })), ..n.clone() }, e, out) } }
            }
        }
        // 3 shirts at 5 euros each, a box with 12 eggs, 6 chairs in each row
        if n.pron.is_empty() && n.time.is_none() && n.post.len() < 2 && n.rel.is_empty() {
            let p = self.w(j);
            if self.is(j, "for at with worth in on to into from plus including without about by near under behind") {
                for (x, e) in self.np(j + 1) {
                    let money = x.noun.is_empty() && (matches!(&x.amt, Amt::Unit(_, u) if u.dims.contains_key("money")) || matches!(x.amt, Amt::Num(_)) && x.per == Per::Each && x.of.is_none());
                    let good = match p {
                        "for" | "at" => money && (some || !n.noun.is_empty()),
                        "worth" => money,
                        "with" | "including" | "plus" | "without" => !n.noun.is_empty() && !unnumbered(&x) || p == "with" && x.det == "a",
                        "to" => some && (x.det == "a" || x.det == "each"),
                        "in" | "on" => some && x.det == "each" || !n.noun.is_empty() && unnumbered(&x) && !self.b.flag(&x.noun, "when"),
                        "from" => !n.noun.is_empty() && unnumbered(&x),
                        _ => false,
                    };
                    // "The recipe for bread takes": what stands before the verb belongs to the subject
                    let good = good || has("for with at about by near under behind", p) && !n.noun.is_empty() && unnumbered(&x) && (self.aux(e) || self.b.verb(self.w(e)).iter().any(|v| matches!(v.1, Form::Third | Form::Past)));
                    if good { let mut y = n.clone(); y.post.push(Pp { prep: p.into(), np: x }); put(y, e, out) }
                }
            }
            // "Mara, 14, and Theo, 9"
            if !n.name.is_empty() && n.rel.is_empty() && (self.w(j) == "," || self.w(j) == "(") && self.num(j + 1).is_some() && (self.w(j + 2) == "," || self.w(j + 2) == ")" || self.w(j) == "," && self.end(j + 2)) {
                let age = Clause { verb: "be".into(), objs: vec![Np { amt: Amt::Num(self.num(j + 1).unwrap()), known: true, many: true, ..Np::default() }], at: (j, j + 2), ..Clause::default() };
                let end = if self.end(j + 2) { j + 2 } else { j + 3 };
                put(Np { rel: vec![age.clone()], ..n.clone() }, end, out);
                if self.w(j + 2) == "," { put(Np { rel: vec![age], ..n.clone() }, j + 2, out) }
            }
            // "A rope 18 m long"
            if n.det == "a" && n.rel.is_empty() && n.amt == Amt::No && n.post.is_empty() && !n.noun.is_empty() && self.num(j).is_some() {
                for ((x, u), e) in self.measure(j) { if let Some(s) = self.b.sense(self.w(e), "adj").filter(|s| s.get("of").is_some()) {
                    let c = Clause { verb: "be".into(), adj: Some(Adj { word: s.word.clone(), by: Amt::Unit(x, u), ..Adj::default() }), at: (j, e + 1), ..Clause::default() };
                    put(Np { rel: vec![c], ..n.clone() }, e + 1, out)
                } }
            }
            // who is 41, that costs 5 euros
            let (k, comma) = if self.w(j) == "," { (j + 1, true) } else { (j, false) };
            if self.is(k, "who which that") && n.rel.is_empty() && !matches!(n.amt, Amt::Ask) {
                for (c, e) in self.vp(k + 1, Clause { at: (k, k), ..Clause::default() }) {
                    let e = if comma && self.w(e) == "," { e + 1 } else { e };
                    let mut y = n.clone();
                    y.rel.push(c);
                    put(y, e, out);
                }
            }
        }
    }
    /// "a pen and a ruler", "18, 21 and 22 degrees"
    pub fn many(&self, i: usize) -> Ways<Np> {
        let mut r = vec![];
        let mut now: Vec<(Vec<Np>, usize)> = self.np(i).into_iter().filter(|(_, j)| self.is(*j, "and or") || self.w(*j) == ",").map(|(n, j)| (vec![n], j)).collect();
        for _ in 0..7 {
            let mut next = vec![];
            for (v, j) in now {
                let last = self.is(j, "and or") || self.w(j) == "," && self.w(j + 1) == "and";
                let k = if self.w(j) == "," && self.w(j + 1) == "and" { j + 2 } else { j + 1 };
                for (n, e) in self.np(k) {
                    let mut v = v.clone();
                    v.push(n);
                    // "5 red, 8 green and 4 blue balls": all of them are balls
                    let end = v[v.len() - 1].clone();
                    let colour = |x: &Np| self.b.is(&x.noun, "adj") && x.marks.is_empty();
                    if last && end.marks.len() == 1 && !end.noun.is_empty() && !self.b.is(&end.noun, "adj") && v[..v.len() - 1].iter().all(|x| colour(x) && matches!(x.amt, Amt::Num(_)) && x.of.is_none()) {
                        for x in &mut v { if colour(x) { x.marks = vec![std::mem::replace(&mut x.noun, end.noun.clone())]; x.known = true; x.many = true } }
                    } else if last && v.iter().any(colour) { continue }
                    // "7, 9 and 8 points": all of them are points
                    let one = v[v.len() - 1].clone();
                    if last && v[..v.len() - 1].iter().all(|x| matches!(x.amt, Amt::Num(_)) && x.noun.is_empty() && x.more == 0 && x.of.is_none() && x.per == Per::No) && matches!(one.amt, Amt::Num(_) | Amt::Unit(..)) {
                        for x in &mut v { let Amt::Num(n) = x.amt.clone() else { continue }; match &one.amt { Amt::Unit(_, u) => { x.amt = Amt::Unit(n, u.clone()); x.noun = one.noun.clone() } _ => { x.noun = one.noun.clone(); x.marks = one.marks.clone(); x.known = one.known } } }
                    }
                    if last { r.push((Np { and: v, many: true, known: true, at: (i, e), ..Np::default() }, e)) }
                    else if self.is(e, "and or") || self.w(e) == "," { next.push((v, e)) }
                }
                if !self.spend(j) { return vec![] }
            }
            now = next;
            if now.len() > 200 { self.left.set(0); return vec![] }
        }
        r
    }
    pub fn pp(&self, i: usize) -> Ways<Pp> {
        let mut r = vec![];
        if self.is(i, PREPS) {
            let p = self.w(i).to_string();
            let j = if self.is(i + 1, "of") && p == "out" { i + 2 } else { i + 1 };
            for (n, e) in self.np(j) { if has("i he she we they", &n.pron) { continue } r.push((Pp { prep: p.clone(), np: n }, e)) }
            if p == "between" || p == "of" || p == "from" || p == "in" || p == "with" || p == "for" { for (n, e) in self.many(j) { r.push((Pp { prep: p.clone(), np: n }, e)) } }
            // "than in the afternoon", "than last week"
            if p == "than" {
                if self.is(i + 1, "in on at") { for (x, e) in self.pp(i + 1) { if x.np.amt == Amt::No && !x.np.noun.is_empty() { r.push((Pp { prep: p.clone(), np: Np { post: vec![x], known: true, ..Np::default() } }, e)) } } }
                else if self.is(i + 1, "last this") { for (x, e) in self.pp(i + 1) { r.push((Pp { prep: p.clone(), np: Np { post: vec![x], known: true, ..Np::default() } }, e)) } }
                else { for (a, e) in self.adv(i + 1) { if self.b.sense(&a, "adv").is_some_and(|s| s.has("when")) { r.push((Pp { prep: p.clone(), np: Np { state: a, known: true, ..Np::default() } }, e)) } } }
                // "than Anna did"
                for (n, e) in self.name(i + 1) { if self.is(e, "did does") { r.push((Pp { prep: p.clone(), np: n }, e + 1)) } }
            }
            // "since yesterday", "since last year"
            if p == "since" {
                if self.w(i + 1) == "yesterday" { r.push((Pp { prep: p.clone(), np: Np { noun: "yesterday".into(), known: true, ..Np::default() } }, i + 2)) }
                if self.is(i + 1, "last this") { for n in self.b.noun(self.w(i + 2)) { if !n.many && self.b.flag(&n.one, "when") { r.push((Pp { prep: p.clone(), np: Np { noun: n.one, marks: if self.w(i + 1) == "last" { vec!["last".into()] } else { vec![] }, known: true, ..Np::default() } }, i + 3)) } } }
            }
            if p == "in" || p == "into" { if self.w(i + 1) == "half" { r.push((Pp { prep: p, np: Np { amt: Amt::Num(int(2)), noun: "part".into(), known: true, ..Np::default() } }, i + 2)) } }
        }
        // "last winter", "that week", "this Monday"
        if self.is(i, "this that last next") {
            for n in self.b.noun(self.w(i + 1)) { if !n.many && self.b.flag(&n.one, "when") { r.push((Pp { prep: "on".into(), np: Np { det: "the".into(), noun: n.one, marks: if self.is(i, "this last next") { vec![self.w(i).into()] } else { vec![] }, known: true, ..Np::default() } }, i + 2)) } }
        }
        // "by bike", "in hospital": a place or a way, without an article
        if self.is(i, "in on at by from to with for of about") && !has(CLOSED, self.w(i + 1)) {
            for ((m, x), e) in self.nouns(i + 1) { if !x.many && x.one != "one" && !self.b.flag(&x.one, "mass") && !self.b.flag(&x.one, "bare") && (x.known || self.b.verb(self.w(e - 1)).is_empty()) { r.push((Pp { prep: self.w(i).into(), np: Np { marks: m, noun: x.one, known: x.known, ..Np::default() } }, e)) } }
        }
        for ((n, u), e) in self.measure(i) { if self.is(e, "ago later earlier before after") && u.dims.keys().all(|k| k == "time" || k == "year") && !u.dims.is_empty() {
            r.push((Pp { prep: if self.w(e) == "before" { "earlier".into() } else if self.w(e) == "after" { "later".into() } else { self.w(e).into() }, np: Np { amt: Amt::Unit(n, u), known: true, ..Np::default() } }, e + 1));
        } }
        r
    }
    fn adv(&self, i: usize) -> Ways<String> {
        for n in (1..=5).rev() {
            if i + n > self.t.len() { continue }
            let s = self.t[i..i + n].iter().map(|t| t.w.as_str()).collect::<Vec<_>>().join(" ");
            // "since the morning" is a time, "since" alone says nothing
            if self.b.is(&s, "adv") && (s != "since" || self.stop(i + n)) { return vec![(s, i + n)] }
        }
        vec![]
    }
    /// long, 3 metres long, 4 years older than Ann, twice as heavy as
    fn adj(&self, i: usize) -> Ways<Adj> {
        let mut r = vec![];
        let sized = |i: usize| -> Vec<(Adj, usize)> {
            let w = self.w(i);
            let mut v = vec![];
            if w == "the" && self.w(i + 1).ends_with("est") { let w = self.w(i + 1); for r in [&w[..w.len() - 3], &w[..w.len() - 2]] { if self.b.sense(r, "adj").is_some_and(|s| s.get("of").is_some()) { v.push((Adj { word: r.into(), deg: Deg::Most, ..Adj::default() }, i + 2)); break } } }
            if self.b.is(w, "adj") { v.push((Adj { word: w.into(), ..Adj::default() }, i + 1)) }
            for (deg, e) in [(Deg::More, "er"), (Deg::Most, "est")] {
                let Some(r) = w.strip_suffix(e) else { continue };
                let tries = [r.to_string(), format!("{r}e"), r[..r.len().saturating_sub(1)].to_string(), r.strip_suffix('i').map_or(String::new(), |x| format!("{x}y"))];
                if let Some(x) = tries.iter().find(|x| self.b.sense(x, "adj").is_some_and(|s| s.get("of").is_some())) { v.push((Adj { word: x.clone(), deg, ..Adj::default() }, i + 1)) }
            }
            for (deg, m) in [(Deg::More, "more"), (Deg::Most, "most")] { if w == m && self.b.sense(self.w(i + 1), "adj").is_some_and(|s| s.get("of").is_some()) { v.push((Adj { word: self.w(i + 1).into(), deg, ..Adj::default() }, i + 2)) } }
            for (x, w) in [("further", "far"), ("farther", "far"), ("better", "good"), ("furthest", "far"), ("less", "")] { if self.w(i) == x && !w.is_empty() { v.push((Adj { word: w.into(), deg: if x.ends_with("est") { Deg::Most } else { Deg::More }, ..Adj::default() }, i + 1)) } }
            v
        };
        let mut starts: Vec<(Amt, Option<Rat>, bool, usize)> = vec![(Amt::No, None, false, i)];
        for ((n, u), e) in self.measure(i) { starts.push((Amt::Unit(n, u), None, false, e)) }
        if self.w(i) == "how" { starts.push((Amt::Ask, None, false, i + 1)) }
        if self.is(i, "how what") && self.is(i + 1, "much") { starts.push((Amt::Ask, None, false, i + 2)) }
        if self.w(i) == "how" && self.w(i + 1) == "many" { for (u, e) in self.units(i + 2) { starts.push((Amt::AskUnit(u), None, false, e)) } if self.w(i + 2) == "times" { starts.push((Amt::No, None, true, i + 3)) } }
        if let Some((p, e)) = self.part(i) { starts.push((Amt::Part(p.clone()), Some(p), false, e)) }
        for (by, times, ask, j) in starts {
            let used = by != Amt::No;
            for (a, e) in sized(j) {
                if ask || used && a.deg == Deg::Most { continue }
                let a = Adj { by: by.clone(), ..a };
                r.push((a.clone(), e));
                if a.deg == Deg::More { for (x, e) in self.than(e) { r.push((Adj { than: x, ..a.clone() }, e)) } }
            }
            if self.w(j) == "as" {
                for (a, e) in sized(j + 1) {
                    if a.deg != Deg::Plain { continue }
                    let a = Adj { deg: Deg::As, times: times.clone(), ask_times: ask, by: Amt::No, ..a };
                    r.push((a.clone(), e));
                    for (x, e) in self.than(e) { r.push((Adj { than: x, ..a.clone() }, e)) }
                }
            }
        }
        r
    }
    fn past(&self, i: usize) -> usize {
        // "has already sold": words between the parts of a verb
        let mut j = i;
        while self.adv(j).first().is_some_and(|a| a.1 == j + 1 && (a.0 == "together" || self.b.sense(&a.0, "adv").is_some_and(|s| s.has("mid")))) { j += 1 }
        j
    }
    /// The verb itself in one of these forms
    fn main(&self, i: usize, forms: &[Form], c: &Clause) -> Ways<Clause> {
        let i2 = self.past(i);
        let mut c = c.clone();
        c.advs.extend(self.t[i..i2].iter().map(|t| t.w.clone()));
        let i = i2;
        let mut by: Vec<(String, Vec<usize>, Form, usize)> = vec![];
        for n in [3, 2, 1] {
            if i + n > self.t.len() || self.t[i..i + n].iter().any(|t| t.mark()) { continue }
            let s = self.t[i..i + n].iter().map(|t| t.w.as_str()).collect::<Vec<_>>().join(" ");
            for (k, f) in self.b.verb(&s) {
                if !forms.contains(f) { continue }
                let w = &self.b.senses[*k].word;
                match by.iter_mut().find(|b| b.0 == *w && b.2 == *f) { Some(b) => if !b.1.contains(k) { b.1.push(*k) }, None => by.push((w.clone(), vec![*k], *f, i + n)) }
            }
        }
        by.into_iter().map(|(verb, senses, f, e)| {
            let mut c = Clause { verb, senses, ..c.clone() };
            if f == Form::Past { c.tense = Tense::Past }
            (c, e)
        }).collect()
    }
    /// What follows a helping verb
    fn rest(&self, aux: &str, i: usize, c: &Clause) -> Ways<Clause> {
        let mut c = c.clone();
        let mut r = vec![];
        let mut i = i;
        if self.w(i) == "not" { c.not = true; i += 1 }
        let plain = |c: &Clause, i: usize| -> Ways<Clause> {
            let mut r = self.main(i, &[Form::Base], c);
            let j = self.past(i);
            let mut c = c.clone();
            c.advs.extend(self.t[i..j].iter().map(|t| t.w.clone()));
            let i = j;
            if self.w(i) == "be" { r.extend(self.rest("is", i + 1, &Clause { tense: c.tense, ..c.clone() })) }
            if self.w(i) == "have" { r.extend(self.rest("have", i + 1, &Clause { ..c.clone() })) }
            r
        };
        match aux {
            "do" | "does" | "did" => { if aux == "did" { c.tense = Tense::Past } r = plain(&c, i) }
            "is" | "are" | "was" | "were" | "am" | "been" => {
                if aux.starts_with('w') { c.tense = Tense::Past }
                r.extend(self.main(i, &[Form::Ing], &c));
                if self.w(i) == "being" { r.extend(self.main(i + 1, &[Form::Done], &Clause { passive: true, ..c.clone() })) }
                r.extend(self.main(i, &[Form::Done], &Clause { passive: true, ..c.clone() }));
                if self.w(i) == "going" && self.w(i + 1) == "to" { r.extend(plain(&Clause { tense: Tense::Will, ..c.clone() }, i + 2)) }
                r.push((Clause { verb: "be".into(), ..c }, i));
            }
            "has" | "have" | "had" => {
                if aux == "had" { c.tense = Tense::Past }
                let p = Clause { perfect: true, ..c.clone() };
                for (x, e) in self.main(i, &[Form::Done], &p) { if x.verb == "get" { r.push((Clause { verb: "have".into(), senses: vec![], perfect: false, ..x.clone() }, e)) } r.push((x, e)) }
                if self.w(i) == "been" { r.extend(self.rest("been", i + 1, &p)) }
                if self.w(i) == "to" { r.extend(plain(&Clause { modal: "must".into(), ..c.clone() }, i + 1)) }
                r.push((Clause { verb: "have".into(), ..c }, i));
            }
            _ => {
                if has("will would shall", aux) { c.tense = Tense::Will }
                c.modal = aux.into();
                if aux == "would" && self.w(i) == "like" && self.w(i + 1) == "to" { c.modal = "want".into(); return plain(&c, i + 2) }
                r = plain(&c, i)
            }
        }
        r
    }
    fn aux(&self, i: usize) -> bool {
        self.is(i, "do does did is are was were am has have had") || self.is(i, MODALS)
    }
    /// The verb with its helpers
    fn verb(&self, i: usize, c: Clause) -> Ways<Clause> {
        let mut c = c;
        let j = self.past(i);
        c.advs.extend(self.t[i..j].iter().map(|t| t.w.clone()));
        let i = j;
        let mut r = vec![];
        if self.aux(i) { r.extend(self.rest(self.w(i), i + 1, &c)) }
        if self.w(i) == "used" && self.w(i + 1) == "to" {
            let c = Clause { tense: Tense::Past, modal: "used".into(), ..c.clone() };
            r.extend(self.main(i + 2, &[Form::Base], &c));
            if self.w(i + 2) == "be" { r.push((Clause { verb: "be".into(), ..c.clone() }, i + 3)) }
            if self.w(i + 2) == "have" { r.push((Clause { verb: "have".into(), ..c.clone() }, i + 3)) }
        }
        if !self.is(i, "do does did is are was were am has have had") {
            r.extend(self.main(i, &[Form::Base, Form::Third, Form::Past], &c));
        } else if self.is(i, "do does did") { r.extend(self.main(i, &[Form::Base, Form::Third, Form::Past], &c)) }
        // wants to buy, needs to pay
        for (x, e) in r.clone() {
            if !["want", "need", "plan", "try", "hope", "decide"].contains(&x.verb.as_str()) || self.w(e) != "to" { continue }
            let m = Clause { modal: if x.verb == "need" { "must".into() } else { "want".into() }, verb: String::new(), senses: vec![], ..x };
            r.extend(self.main(e + 1, &[Form::Base], &m));
            if self.w(e + 1) == "have" { r.push((Clause { verb: "have".into(), ..m }, e + 2)) }
        }
        r
    }
    fn vp(&self, i: usize, c: Clause) -> Ways<Clause> {
        self.verb(i, c).into_iter().flat_map(|(c, j)| self.args(c, j, 0)).collect()
    }
    /// Objects, places, times and words of manner after the verb
    fn args(&self, c: Clause, i: usize, n: usize) -> Ways<Clause> {
        let mut c = c;
        c.at.1 = i;
        let mut r = vec![(c.clone(), i)];
        if n > 6 || self.end(i) || !self.spend(i) { return r }
        let mut i = i;
        if self.w(i) == "," {
            // Only something small can follow a comma and still belong to this clause
            if self.adv(i + 1).is_empty() && self.pp(i + 1).is_empty() && self.adj(i + 1).is_empty() { return r }
            i += 1;
        }
        let comma = i > c.at.1;
        for (a, e) in self.adv(i) { let mut d = c.clone(); d.advs.push(a); r.extend(self.args(d, e, n + 1)) }
        for (p, e) in self.pp(i) { let mut d = c.clone(); d.pps.push(p); r.extend(self.args(d, e, n + 1)) }
        // "cuts a piece off"
        if !c.objs.is_empty() && !self.is(i, "for of") {
            let long = format!("{} {}", c.verb, self.w(i));
            let s: Vec<usize> = self.b.senses.iter().enumerate().filter(|(_, s)| s.class == "verb" && s.word == long).map(|x| x.0).collect();
            if !s.is_empty() && !c.verb.contains(' ') { r.extend(self.args(Clause { verb: long, senses: s, ..c.clone() }, i + 1, n + 1)) }
        }
        if c.adj.is_none() && !c.passive {
            // "got 18 words right"
            if let (false, true, Some(o)) = (comma, ["get", "have", "find", "leave", "answer", "spell"].contains(&c.verb.as_str()) && self.b.sense(self.w(i), "adj").is_some_and(|s| s.has("state")), c.objs.last()) {
                if !unnumbered(o) || asks_np(o) { let mut d = c.clone(); let k = d.objs.len() - 1; d.objs[k].state = self.w(i).into(); r.extend(self.args(d, i + 1, n + 1)) }
            }
            for (a, e) in self.adj(i) {
                if comma && a.than.is_none() { continue }
                let state = a.deg == Deg::Plain && a.by == Amt::No;
                if state && !["be", "become", "get", "come out", "stay", "turn", "go", "look", "stand"].contains(&c.verb.as_str()) { continue }
                r.extend(self.args(Clause { adj: Some(a), ..c.clone() }, e, n + 1))
            }
        }
        if comma { return r }
        if c.objs.len() < 2 && c.to.is_none() && (!c.pps.iter().any(|p| p.np.at.1 == i) || !c.objs.is_empty()) || c.objs.is_empty() && c.pps.len() == 1 && !self.is(i, "a") {
            for (o, e) in self.np(i) {
                if o.pron == "i" || o.pron == "he" || o.pron == "there" { continue }
                // "2 books" is one phrase
                if self.num(i.wrapping_sub(1)).is_some() && c.objs.last().is_some_and(|x| matches!(x.amt, Amt::Num(_)) && x.at.1 == i) && o.det.is_empty() && o.amt == Amt::No && o.pron.is_empty() && o.name.is_empty() && o.own.is_none() { continue }
                let mut d = c.clone();
                d.objs.push(o);
                r.extend(self.args(d, e, n + 1));
            }
            if c.objs.is_empty() && c.verb == "be" { for (o, e) in self.many(i) {
                // "are 135 cm and 145 cm tall"
                if let Some(q) = self.b.sense(self.w(e), "adj").and_then(|s| s.get("of")).filter(|_| c.verb == "be") { let mut d = c.clone(); d.objs.push(Np { noun: q.into(), ..o.clone() }); r.extend(self.args(d, e + 1, n + 1)) }
                 let mut d = c.clone(); d.objs.push(o); r.extend(self.args(d, e, n + 1)) } }
            else if c.objs.is_empty() { for (o, e) in self.many(i) { if o.and.iter().all(|x| !unnumbered(x) || x.det == "a" || x.ratio.len() == 1) || self.is(e, "in at to with together") { let mut d = c.clone(); d.objs.push(o); r.extend(self.args(d, e, n + 1)) } } }
        }
        if self.w(i) == "to" && c.to.is_none() {
            let v = Clause { at: (i, i), ..Clause::default() };
            let mut ways = self.main(i + 1, &[Form::Base], &v);
            if self.w(i + 1) == "be" { ways.push((Clause { verb: "be".into(), ..v.clone() }, i + 2)) }
            if self.w(i + 1) == "have" { ways.push((Clause { verb: "have".into(), ..v }, i + 2)) }
            for (v, j) in ways { for (v, e) in self.args(v, j, n + 1) {
                // "buys flour to bake bread": what for, and no number in it
                if !c.objs.is_empty() && !has(AIMS, &c.verb) && !crate::clause::numbered(&v) && v.to.is_none() { let mut d = c.clone(); d.advs.push("to do something".into()); r.push((d, e)) }
                r.push((Clause { to: Some(Box::new(v)), ..c.clone() }, e)) } }
        }
        r
    }
    /// Words before the subject: "Then", "On Monday,", "After 3 hours,"
    fn lead(&self, i: usize) -> Ways<Clause> {
        let mut r = vec![(Clause { at: (i, i), ..Clause::default() }, i)];
        let mut k = 0;
        while k < r.len() && k < 20 {
            let (c, j) = r[k].clone();
            k += 1;
            if c.pps.len() + c.advs.len() > 2 { continue }
            let skip = |e: usize| if self.w(e) == "," { e + 1 } else { e };
            // "Before, he had 20", but not "before he lost 6"
            for (a, e) in self.adv(j) { if a == "before" && self.w(e) != "," { continue } let mut d = c.clone(); d.advs.push(a); r.push((d, skip(e))) }
            for (p, e) in self.pp(j) { let mut d = c.clone(); d.pps.push(p); r.push((d, skip(e))) }
            // "To fix the path, we need"
            if k == 1 && self.w(j) == "to" { for (v, a) in self.main(j + 1, &[Form::Base], &Clause { at: (j, j), ..Clause::default() }) { for (v, e) in self.args(v, a, 4) { if (self.w(e) == "," || self.w(e) == "how") && !crate::clause::numbered(&v) && v.to.is_none() { let mut d = c.clone(); d.advs.push("to do something".into()); r.push((d, skip(e))) } } } }
        }
        r
    }
    fn subject(&self, i: usize) -> Ways<Np> {
        let mut r = self.np(i);
        r.extend(self.many(i));
        r
    }
    fn told(&self, i: usize) -> Ways<Clause> {
        let mut r = vec![];
        for (c, j) in self.lead(i) {
            // "On each bench sit 3 pigeons": first the place, then the verb
            if let ([p], [], false) = (c.pps.as_slice(), c.advs.as_slice(), self.aux(j)) { if has("in on at under by near", &p.prep) && p.np.amt == Amt::No && p.np.time.is_none() && !self.b.flag(&p.np.noun, "when") {
                for (x, e) in self.main(j, &[Form::Base, Form::Third, Form::Past], &c) {
                    if !self.b.frames_of(&x.senses, "place") || x.advs.len() > c.advs.len() { continue }
                    for (s, e) in self.subject(e) { if (matches!(s.amt, Amt::Num(_)) || !s.and.is_empty()) && s.pron.is_empty() && s.name.is_empty() && self.stop(e) { r.push((Clause { subj: Some(s), at: (i, e), ..x.clone() }, e)) } }
                }
            } }
            for (s, e) in self.subject(j) {
                if self.is(i, "me him us them") || s.amt == Amt::Ask || s.det == "which" { continue }
                let (mut s, mut c) = (s, c.clone());
                if s.noun.is_empty() && s.of.is_none() && s.pron.is_empty() && s.name.is_empty() && s.more == 0 && (matches!(s.amt, Amt::Part(_)) || matches!(&s.amt, Amt::Num(x) if x.is_int())) {
                    // The set stands in front: of it, or in the group that it makes
                    let set = c.pps.iter().position(|p| p.prep == "of" && matches!(p.np.amt, Amt::Num(_)) && !p.np.noun.is_empty() || p.prep == "in" && p.np.amt == Amt::No && p.np.of.as_ref().is_some_and(|o| matches!(o.amt, Amt::Num(_)) && !o.noun.is_empty()));
                    if let Some(k) = set { let p = c.pps.remove(k); s.of = Some(if p.prep == "of" { Box::new(p.np) } else { p.np.of.unwrap() }) }
                }
                for x in self.vp(e, Clause { subj: Some(s.clone()), ..c.clone() }) { r.push(x) }
                // "A recipe for 4 people needs"
                if self.w(e) == "for" && s.det == "a" && !s.noun.is_empty() { for (p, e) in self.pp(e) { if matches!(p.np.amt, Amt::Num(_)) && self.b.person(&p.np.noun) {
                    for x in self.vp(e, Clause { subj: Some(s.clone()), pps: vec![p], ..c.clone() }) { r.push(x) }
                } } }
            }
        }
        r
    }
    fn asked(&self, i: usize) -> Ways<Clause> {
        let mut r = vec![];
        for (c, j) in self.lead(i) {
            // The asked phrase, with a preposition or without
            let (prep, k) = if self.is(j, "by in after for at with to from on of") { (self.w(j).to_string(), j + 1) } else { (String::new(), j) };
            if self.is(k, "how what which who where") {
                for (q, e) in self.np(k) {
                    let ask = matches!(q.amt, Amt::Ask | Amt::AskUnit(_) | Amt::AskPart(_) | Amt::AskTimes) || q.of.as_ref().is_some_and(|o| matches!(o.amt, Amt::Ask)) || q.det == "which";
                    if !ask { continue }
                    let c = Clause { wh: if q.det == "which" { Wh::Which } else { Wh::Amount }, ..c.clone() };
                    if prep.is_empty() { r.extend(self.vp(e, Clause { subj: Some(q.clone()), ..c.clone() })) }
                    r.extend(self.turned(e, c.clone()).into_iter().map(|(mut d, e)| {
                        if !prep.is_empty() { d.pps.push(Pp { prep: prep.clone(), np: q.clone() }) } else if let Some(p) = d.pps.iter_mut().find(|p| p.np == Np::default()) { p.np = q.clone() } else { d.objs.insert(0, q.clone()) }
                        (d, e)
                    }));
                }
            }
            if self.w(k) == "how" && prep.is_empty() {
                for (a, e) in self.adj(k) { if matches!(a.by, Amt::Ask | Amt::AskUnit(_)) || a.ask_times { r.extend(self.turned(e, Clause { wh: Wh::Amount, adj: Some(a), ..c.clone() })) } }
            }
            if self.w(k) == "what" {
                let ask = Np { amt: Amt::Ask, known: true, ..Np::default() };
                r.extend(self.vp(k + 1, Clause { wh: Wh::Amount, subj: Some(ask.clone()), ..c.clone() }));
                if self.w(k + 1) == "time" { r.extend(self.turned(k + 2, Clause { wh: Wh::When, ..c.clone() })) }
                r.extend(self.turned(k + 1, Clause { wh: Wh::Amount, ..c.clone() }).into_iter().map(|(mut d, e)| { if prep.is_empty() { d.objs.insert(0, ask.clone()) } else { d.pps.push(Pp { prep: prep.clone(), np: ask.clone() }) } (d, e) }));
            }
            if self.w(k) == "when" { r.extend(self.turned(k + 1, Clause { wh: Wh::When, ..c.clone() })) }
            if self.is(k, "who which") && self.w(k + 1) == "of" {
                // "Which of the three is the shortest"
                for (n, e) in self.np(k + 2) { if ["them", "us"].contains(&n.pron.as_str()) || n.noun.is_empty() && n.det == "the" { r.extend(self.vp(e, Clause { wh: Wh::Which, subj: Some(Np { pron: "which".into(), known: true, ..Np::default() }), ..c.clone() })) } }
            }
            if self.is(k, "who which where") {
                r.extend(self.vp(k + 1, Clause { wh: Wh::Which, subj: Some(Np { pron: self.w(k).into(), known: true, ..Np::default() }), ..c.clone() }));
                if self.w(k) == "where" { r.extend(self.turned(k + 1, Clause { wh: Wh::Which, ..c.clone() })) }
            }
        }
        r
    }
    /// "does Tom have left": helper, subject, verb
    fn turned(&self, i: usize, c: Clause) -> Ways<Clause> {
        let mut r = vec![];
        if !self.aux(i) { return r }
        for (s, j) in self.subject(i + 1) {
            for (x, e) in self.rest(self.w(i), j, &Clause { subj: Some(s.clone()), ..c.clone() }) {
                // "wants to buy" behind a helper
                if ["want", "need"].contains(&x.verb.as_str()) && self.w(e) == "to" {
                    let m = Clause { modal: if x.verb == "need" { "must".into() } else { "want".into() }, verb: String::new(), senses: vec![], ..x.clone() };
                    for (y, e) in self.main(e + 1, &[Form::Base], &m) { r.extend(self.args(y, e, 0)) }
                    if self.w(e + 1) == "have" { r.extend(self.args(Clause { verb: "have".into(), ..m }, e + 2, 0)) }
                }
                if self.w(e) == "to" && x.verb == "have" {
                    let m = Clause { modal: "must".into(), verb: String::new(), senses: vec![], ..x.clone() };
                    for (y, e) in self.main(e + 1, &[Form::Base], &m) { r.extend(self.args(y, e, 0)) }
                }
                r.extend(self.args(x, e, 0));
            }
        }
        // "How many pages are there"
        let more: Ways<Clause> = r.iter().filter(|(_, e)| self.is(*e, "for in with from to at on")).map(|(c, e)| { let mut c = c.clone(); c.pps.push(Pp { prep: self.w(*e).into(), np: Np::default() }); (c, e + 1) }).collect();
        r.extend(more);
        r
    }
    fn stop(&self, i: usize) -> bool {
        self.end(i) || self.w(i) == "," || self.w(i) == ";" || self.is(i, "and but so or then while because if when after before")
    }
    /// All readings of the whole sentence, each a row of clauses
    pub fn sentence(&self, asks: bool) -> Result<Vec<Vec<Clause>>, TooMany> {
        let mut done: Vec<Vec<Clause>> = vec![];
        let mut open: Vec<(Vec<Clause>, usize, String)> = vec![];
        for (c, e) in self.one(0, None) { open.push((vec![c], e, String::new())) }
        let mut k = 0;
        while let Some((v, i, _)) = open.pop() {
            k += 1;
            if k > 4000 || self.left.get() == 0 { return Err(TooMany) }
            if self.end(i) {
                if v.last().is_some_and(|c| c.link.is_empty()) && v.iter().any(|c| c.wh != Wh::No) == asks && !done.contains(&v) { done.push(v) }
                continue;
            }
            if v.len() > 7 { continue }
            // Up to two words between clauses
            let mut j = i;
            while self.w(j) == "," || self.w(j) == ";" || self.is(j, "and but so then or because while") && j < i + 3 { j += 1 }
            let cause = self.w(j.wrapping_sub(1)) == "because" && j > i;
            let then = (i..j).any(|k| self.w(k) == "then");
            let mut link = String::new();
            if self.is(j, "if when after before") { link = self.w(j).into() }
            if j == i && link.is_empty() && self.w(i.wrapping_sub(1)) != "," && !(v.last().is_some_and(|c| !c.link.is_empty()) && self.is(i, "he she they i we")) { continue }
            for (c, e) in self.one(j, v.iter().rev().find(|c| c.link.is_empty()).or(v.last())) {
                let mut v = v.clone();
                let mut c = Clause { cause, ..c };
                if then { c.advs.push("then".into()) }
                // A clause with "after" or "when" at the end comes before the one it belongs to
                if !link.is_empty() && (link != "before" || v.iter().chain([&c]).any(|c| c.wh != Wh::No)) && self.end(e) && v.last().is_some_and(|c| c.link.is_empty()) {
                    let n = v.len() - 1;
                    let mut c = c;
                    // "How many wheels do they have if every car has four": four wheels
                    if let Some(q) = v[n].objs.iter().chain(&v[n].subj).find(|o| matches!(o.amt, Amt::Ask)) { for o in &mut c.objs { if o.noun.is_empty() && o.pron.is_empty() && o.of.is_none() && matches!(o.amt, Amt::Num(_)) { o.noun = q.noun.clone(); o.marks = q.marks.clone(); o.known = q.known } } }
                    // "Ben had 20 after he lost 6": the name moves to the front
                    let name = |s: &Option<Np>| s.as_ref().is_some_and(|s| (!s.name.is_empty() || self.b.person(&s.noun) && !s.many && s.amt == Amt::No && s.det == "a" && s.post.is_empty() && s.rel.is_empty() && s.of.is_none()) && s.and.is_empty());
                    if link != "if" && name(&v[n].subj) && c.subj.as_ref().is_some_and(|s| has("he she", &s.pron)) {
                        let he = c.subj.replace(v[n].subj.clone().unwrap_or_default());
                        // "A farmer has 17 after he sold 4": there is one farmer
                        if v[n].subj.as_ref().is_some_and(|s| s.name.is_empty()) { v[n].subj = he }
                    }
                    v.insert(n, c)
                } else { v.push(c) }
                order(&mut v);
                // "After giving 7 to his sister, Omar has 16": it is Omar who gives
                if let [.., a, b] = v.as_mut_slice() { if has("after before", &a.link) && a.subj.is_none() && !a.passive && b.link.is_empty() && b.wh == Wh::No && b.subj.as_ref().is_some_and(|s| !s.name.is_empty() || !s.pron.is_empty() && s.pron != "there") { a.subj = b.subj.clone() } }
                open.push((v, e, String::new()));
            }
        }
        if self.left.get() == 0 { return Err(TooMany) }
        Ok(done)
    }
    /// One clause that ends where a clause can end
    fn one(&self, i: usize, last: Option<&Clause>) -> Ways<Clause> {
        let mut r = self.any_one(i, last);
        // "17 sheep" are not seventeen who do something with sheep, and "27 pages on Tuesday" is not something that pages do
        r.retain(|(c, _)| {
            let split = |s: &Np| matches!(s.amt, Amt::Num(_)) && s.noun.is_empty() && s.of.is_none() && c.objs.first().is_some_and(|o| o.amt == Amt::No && o.det.is_empty() && o.pron.is_empty() && o.name.is_empty() && o.own.is_none() && o.at.0 == s.at.1);
            !c.subj.as_ref().is_some_and(split) && !(c.short && c.objs.is_empty() && c.adj.is_none() && last.is_some_and(|l| !l.objs.is_empty()))
        });
        r
    }
    fn any_one(&self, i: usize, last: Option<&Clause>) -> Ways<Clause> {
        let mut r = vec![];
        if self.is(i, "if when after before") {
            let link = self.w(i).to_string();
            let mut v = self.told(i + 1);
            if self.is(i, "after before") {
                // "After buying a book": the subject comes with the main clause
                for (c, e) in self.main(i + 1, &[Form::Ing], &Clause { at: (i, i), tense: Tense::Past, ..Clause::default() }) { v.extend(self.args(c, e, 0)) }
            }
            for (c, e) in v { if self.w(e) == "," || self.end(e) || self.is(e, "and how what when he she they i we") { r.push((Clause { link: link.clone(), ..c }, if self.w(e) == "," { e + 1 } else { e })) } }
        }
        if self.is(i, "how what which who where when by in after for at with to from on of") || !r.is_empty() || self.t[i..].iter().any(|t| has("how what which who where when", &t.w)) { r.extend(self.asked(i)) }
        r.extend(self.told(i));
        if let Some(l) = last {
            // The subject goes on: "and gave 3 to Ben"
            for (c, j) in self.lead(i) {
                if l.wh == Wh::No || l.subj.as_ref().is_some_and(|s| !matches!(s.amt, Amt::Ask)) { r.extend(self.vp(j, Clause { subj: l.subj.clone(), ..c.clone() })) }
                if l.wh != Wh::No { continue }
                // The verb goes on: "and 17 sheep", "and Ben 22"
                let same = Clause { subj: l.subj.clone(), verb: l.verb.clone(), senses: l.senses.clone(), tense: l.tense, modal: l.modal.clone(), passive: l.passive, perfect: l.perfect, short: true, ..c.clone() };
                // "the oak is 42 years old and the cherry tree is 7", "and in the kitchen 21": the same measure
                let alike = |mut x: Clause| {
                    let [o] = x.objs.as_slice() else { return x };
                    let (Amt::Num(n), true) = (&o.amt, o.noun.is_empty() && o.of.is_none() && o.more == 0) else { return x };
                    if let Some(a) = l.adj.as_ref().filter(|a| a.deg == Deg::Plain) { if let Amt::Unit(_, u) = &a.by { x.adj = Some(Adj { by: Amt::Unit(n.clone(), u.clone()), ..a.clone() }); x.objs = vec![]; return x } }
                    if let Some(Amt::Unit(_, u)) = l.objs.last().filter(|o| o.noun.is_empty()).map(|o| &o.amt) { let a = Amt::Unit(n.clone(), u.clone()); x.objs[0].amt = a }
                    x
                };
                if self.w(i - 1) == "," {
                    for (x, e) in self.args(Clause { same: true, ..same.clone() }, j, 0) { if let [o] = x.objs.as_slice() { if x.adj.is_none() && (o.more != 0 && o.than.is_some() || matches!(o.amt, Amt::Times(_))) { r.push((x, e)) } } }
                }
                // "On the shelf there are 9 cups and 6 plates": the plates are there too. "9 cups and 6 plates on a shelf": so are the cups
                let placed = |p: &Pp| has("in on at under inside", &p.prep) && p.np.amt == Amt::No && p.np.time.is_none() && !self.b.flag(&p.np.noun, "when");
                let there = l.subj.as_ref().is_some_and(|s| s.pron == "there") && l.verb == "be" && c.pps.is_empty() && c.advs.is_empty();
                let lead = l.pps.first().filter(|p| there && placed(p) && self.w(l.at.0) == p.prep);
                for (mut x, e) in self.args(same.clone(), j, 0) {
                    let own = x.pps.iter().any(placed) || x.objs.iter().any(|o| o.post.iter().any(placed));
                    if own && there && self.w(i - 1) == "and" && l.pps.is_empty() && l.objs.iter().all(|o| o.post.is_empty()) && !l.short { continue }
                    if let (Some(p), false) = (lead, own) { x.pps.insert(0, p.clone()) }
                    let x = alike(x); if x.objs.len() + usize::from(x.adj.is_some()) == 1 { r.push((x, e)) } }
                for (s, e) in self.np(j) {
                    if l.subj.as_ref().is_some_and(|s| s.pron == "there") { continue }
                    if s.per != Per::No { continue }
                    // "Ann buys 3 mugs and a plate for 4 euros": the plate buys nothing
                    let person = |s: &Np| !s.name.is_empty() || !s.pron.is_empty() || self.b.person(&s.noun) || !s.and.is_empty();
                    if l.subj.as_ref().is_some_and(person) && !person(&s) && l.verb != "be" && l.verb != "have" { continue }
                    for (x, e) in self.args(Clause { subj: Some(s.clone()), ..same.clone() }, e, 0) {
                        let mut x = alike(x);
                        // "pipe B in 6 hours": it fills the same pool
                        if let ([], None, [o], [p]) = (x.objs.as_slice(), &x.adj, l.objs.as_slice(), x.pps.as_slice()) { if o.amt == Amt::No && !o.noun.is_empty() && o.of.is_none() && !o.many && l.pps.iter().any(|q| q.prep == p.prep) { x.objs = vec![o.clone()] } }
                        if x.objs.len() + usize::from(x.adj.is_some()) == 1 || !l.pps.is_empty() && x.pps.len() == 1 { r.push((x, e)) } }
                }
            }
        }
        r.retain(|(c, e)| self.stop(*e) || !c.link.is_empty() && self.is(*e, "he she they i we") || self.w(e.wrapping_sub(1)) == ",");
        let mut u: Ways<Clause> = vec![];
        for x in r { if !u.contains(&x) { u.push(x) } }
        u
    }
}
