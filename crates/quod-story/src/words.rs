//! The word lists of `data/words`: every sense of a word, with its forms.
use quod_num::Rat;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

/// What is measured, with its power: `len: 1, time: -1` is a speed. Empty: counted things
pub type Dims = BTreeMap<String, i32>;
pub fn dim(d: &str) -> Dims {
    if d.is_empty() { Dims::new() } else { Dims::from([(d.to_string(), 1)]) }
}
/// a * b^e
pub fn join(a: &Dims, b: &Dims, e: i32) -> Dims {
    let mut u = a.clone();
    for (n, k) in b { *u.entry(n.clone()).or_insert(0) += k * e }
    u.retain(|_, k| *k != 0);
    u
}
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    pub name: String,
    pub many: String,
    pub dims: Dims,
    pub size: Rat,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form { Base, Third, Past, Done, Ing }
#[derive(Clone, Debug)]
pub struct Sense {
    pub word: String,
    pub class: String,
    /// The parts of the meaning
    pub means: Vec<String>,
}
impl Sense {
    pub fn has(&self, m: &str) -> bool {
        self.means.iter().any(|x| x == m)
    }
    /// The words after `key` in the meaning: "legs 4", "is animal"
    pub fn get(&self, key: &str) -> Option<&str> {
        self.means.iter().find_map(|m| m.strip_prefix(key)?.strip_prefix(' '))
    }
}
/// A verb with its event and what fills each slot
#[derive(Clone, Debug)]
pub struct Frame {
    pub event: String,
    pub slots: Vec<(String, String)>,
}
#[derive(Default)]
pub struct Book {
    pub senses: Vec<Sense>,
    nouns: HashMap<String, Vec<(usize, bool)>>,
    verbs: HashMap<String, Vec<(usize, Form)>>,
    other: HashMap<String, Vec<usize>>,
    units: HashMap<String, Vec<Unit>>,
    plurals: HashMap<String, String>,
    pub frames: HashMap<usize, Frame>,
}
pub fn plural(w: &str) -> String {
    let b = w.as_bytes();
    let n = b.len();
    if n > 1 && b[n - 1] == b'y' && !b"aeiou".contains(&b[n - 2]) { return format!("{}ies", &w[..n - 1]) }
    if ["s", "x", "z", "ch", "sh"].iter().any(|e| w.ends_with(e)) { return format!("{w}es") }
    format!("{w}s")
}
/// The one behind an unknown plural
pub fn single(w: &str) -> Option<String> {
    if w.len() < 4 || w.ends_with("ss") || w.ends_with("us") || w.ends_with("is") { return None }
    if let Some(r) = w.strip_suffix("ies") { return Some(if r.len() > 1 { format!("{r}y") } else { format!("{r}ie") }) }
    for e in ["ches", "shes", "xes", "sses", "zzes"] { if w.ends_with(e) { return Some(w[..w.len() - 2].into()) } }
    w.strip_suffix('s').map(String::from)
}
pub(crate) fn verb_forms(w: &str, told: &[&str]) -> Vec<(String, Form)> {
    let (head, tail) = w.split_once(' ').map_or((w, ""), |(a, b)| (a, b));
    let b = head.as_bytes();
    let n = b.len();
    let vowel = |c: u8| b"aeiou".contains(&c);
    let twice = n > 2 && !vowel(b[n - 1]) && !b"wxy".contains(&b[n - 1]) && vowel(b[n - 2]) && !vowel(b[n - 3]);
    let ends = |e: &str| -> Vec<String> {
        let stem = if b[n - 1] == b'e' && !head.ends_with("ee") { &head[..n - 1] } else { head };
        let mut v = vec![format!("{stem}{e}")];
        if twice { v.push(format!("{head}{}{e}", b[n - 1] as char)) }
        if e == "ed" && b[n - 1] == b'y' && !vowel(b[n - 2]) { v = vec![format!("{}ied", &head[..n - 1])] }
        if e == "ing" && head.ends_with("ie") { v = vec![format!("{}ying", &head[..n - 2])] }
        v
    };
    let mut v = vec![(head.to_string(), Form::Base), (plural(head), Form::Third)];
    if head.ends_with('o') { v.push((format!("{head}es"), Form::Third)) }
    if head == "have" { v.push(("has".into(), Form::Third)) }
    v.extend(ends("ing").into_iter().map(|x| (x, Form::Ing)));
    match told {
        [] => for x in ends("ed") { v.push((x.clone(), Form::Past)); v.push((x, Form::Done)) },
        [a] => { v.push((a.to_string(), Form::Past)); v.push((a.to_string(), Form::Done)) }
        [a, b @ ..] => { v.push((a.to_string(), Form::Past)); v.extend(b.iter().map(|b| (b.to_string(), Form::Done))) }
    }
    if tail.is_empty() { v } else { v.into_iter().map(|(x, f)| (format!("{x} {tail}"), f)).collect() }
}
pub fn book() -> &'static Book {
    static B: OnceLock<Book> = OnceLock::new();
    B.get_or_init(|| {
        let mut b = Book::default();
        for line in include_str!(concat!(env!("OUT_DIR"), "/words.txt")).lines() {
            let c: Vec<&str> = line.split('|').map(str::trim).collect();
            let (word, class, means) = (c[0], c[1], c.get(2).copied().unwrap_or(""));
            let forms: Vec<&str> = c.get(3).map_or(vec![], |f| f.split_whitespace().collect());
            if class == "unit" {
                let mut m = means.split_whitespace();
                let mut dims = Dims::new();
                for d in m.next().unwrap_or("").split('*') {
                    let (d, e) = d.split_once('^').map_or((d, 1), |(d, e)| (d, e.parse().unwrap_or(1)));
                    dims.insert(d.into(), e);
                }
                let size = m.next().and_then(Rat::parse).unwrap_or(Rat::one());
                let many = forms.first().copied().unwrap_or(word).to_string();
                let u = Unit { name: word.replace('_', " "), many: many.clone(), dims, size };
                for f in forms.iter().copied().chain([word]) {
                    let v = b.units.entry(f.into()).or_default();
                    if !v.contains(&u) { v.push(u.clone()) }
                }
                continue;
            }
            let i = b.senses.len();
            // A line may hold many words of the same meaning
            let many: Vec<&str> = if class == "verb" { vec![word] } else { word.split(',').map(str::trim).collect() };
            for (k, w) in many.iter().enumerate() {
                let i = i + k;
                let (w, own) = w.split_once('/').map_or((*w, None), |(a, b)| (a, Some(b)));
                let low = w.to_lowercase();
                let w = low.as_str();
                b.senses.push(Sense { word: w.into(), class: class.into(), means: means.split(',').map(|m| m.trim().to_string()).collect() });
                match class {
                    "noun" => {
                        b.nouns.entry(w.into()).or_default().push((i, false));
                        let p: Vec<String> = match own { Some(o) => o.split_whitespace().map(String::from).collect(), None if forms.is_empty() => vec![plural(w)], _ => forms.iter().map(|f| f.to_string()).collect() };
                        if let Some(p) = p.first() { b.plurals.entry(w.into()).or_insert(p.clone()); }
                        for p in p { b.nouns.entry(p).or_default().push((i, true)) }
                    }
                    "verb" => {
                        for (f, k) in verb_forms(w, &forms) { b.verbs.entry(f).or_default().push((i, k)) }
                        let (event, rest) = means.split_once('(').unwrap_or((means, ""));
                        let slots = rest.trim_end_matches(')').split(',').filter_map(|s| s.trim().split_once('=')).map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).collect();
                        b.frames.insert(i, Frame { event: event.trim().into(), slots });
                    }
                    _ => b.other.entry(w.into()).or_default().push(i),
                }
            }
        }
        b
    })
}
#[derive(Clone, Debug, PartialEq)]
pub struct Noun {
    pub one: String,
    pub many: bool,
    pub known: bool,
}
impl Book {
    pub fn unit(&self, w: &str) -> &[Unit] {
        self.units.get(w).map_or(&[], |v| v)
    }
    pub fn is(&self, w: &str, class: &str) -> bool {
        self.sense(w, class).is_some()
    }
    pub fn sense(&self, w: &str, class: &str) -> Option<&Sense> {
        self.other.get(w)?.iter().map(|i| &self.senses[*i]).find(|s| s.class == class)
    }
    pub fn verb(&self, w: &str) -> &[(usize, Form)] {
        self.verbs.get(w).map_or(&[], |v| v)
    }
    /// Every form of a verb that is in the lists, but for the one with "ing"
    pub fn forms_of(&self, verb: &str) -> Vec<String> {
        self.verbs.iter().filter(|(_, v)| v.iter().any(|(i, f)| *f != Form::Ing && self.senses[*i].word == verb)).map(|(w, _)| w.clone()).collect()
    }
    pub fn knows(&self, w: &str) -> bool {
        self.nouns.contains_key(w) || self.other.contains_key(w) || self.verbs.contains_key(w) || self.units.contains_key(w) || crate::grammar::has(crate::grammar::CLOSED, w) || crate::grammar::has(crate::grammar::PREPS, w)
    }
    pub fn known_noun(&self, w: &str) -> bool {
        self.nouns.contains_key(w)
    }
    /// A word as a noun. An unknown word can be one, if it is nothing else
    pub fn noun(&self, w: &str) -> Vec<Noun> {
        if let Some(v) = self.nouns.get(w) {
            let mut r: Vec<Noun> = vec![];
            for (i, m) in v {
                let n = Noun { one: self.senses[*i].word.clone(), many: *m, known: true };
                if !r.contains(&n) { r.push(n) }
            }
            return r;
        }
        // "cheaper", "tallest" are no things
        for e in ["er", "est"] { if let Some(r) = w.strip_suffix(e) { if [r.to_string(), format!("{r}e"), r.get(..r.len().saturating_sub(1)).unwrap_or("").to_string(), r.strip_suffix('i').map_or(String::new(), |x| format!("{x}y"))].iter().any(|x| self.is(x, "adj")) { return vec![] } } }
        // "a rest", "two drinks", "the painting": a verb can be a noun, but only behind an article or a number
        let mut r: Vec<Noun> = vec![];
        for (i, f) in self.verb(w) {
            let n = match f { Form::Base => Noun { one: w.into(), many: false, known: false }, Form::Third if self.senses[*i].word != "be" => Noun { one: self.senses[*i].word.clone(), many: true, known: false }, Form::Ing => Noun { one: w.into(), many: false, known: false }, _ => continue };
            if !w.contains(' ') && !self.other.contains_key(w) && !r.contains(&n) { r.push(n) }
        }
        if !r.is_empty() { return r }
        if self.other.contains_key(w) || self.verbs.contains_key(w) || self.units.contains_key(w) || !w.chars().all(|c| c.is_alphabetic() || c == '-' || c == '\'') || w.len() < 2 || w.ends_with("ed") || w.ends_with("ly") { return vec![] }
        let one = single(w);
        vec![Noun { many: one.is_some(), one: one.unwrap_or(w.into()), known: false }]
    }
    fn about(&self, noun: &str) -> impl Iterator<Item = &Sense> {
        self.nouns.get(noun).into_iter().flatten().filter(|x| !x.1).map(|x| &self.senses[x.0])
    }
    pub fn flag(&self, noun: &str, f: &str) -> bool {
        self.about(noun).any(|s| s.has(f))
    }
    pub fn fact(&self, noun: &str, key: &str) -> Option<String> {
        self.about(noun).find_map(|s| s.get(key).map(String::from))
    }
    pub fn frames_of(&self, senses: &[usize], event: &str) -> bool {
        senses.iter().any(|s| self.frames.get(s).is_some_and(|f| f.event == event))
    }
    /// Is every `a` a `b`?
    pub fn is_a(&self, a: &str, b: &str) -> bool {
        a == b || self.about(a).any(|s| s.means.iter().filter_map(|m| m.strip_prefix("is ")).any(|m| self.is_a(m, b)))
    }
    pub fn person(&self, noun: &str) -> bool {
        self.is_a(noun, "person")
    }
}
/// The plural of a noun as the lists have it
pub fn plural_of(b: &Book, w: &str) -> String {
    if !b.known_noun(w) { return plural(w) }
    b.plurals.get(w).cloned().unwrap_or(plural(w))
}
