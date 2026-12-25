//! What the areas have, worked out when the program is built and looked up when somebody asks.
//!
//! There will be a hundred areas, and a question needs two or three of their entries. So a start reads nothing of them: the
//! names, the words of all phrases and what the kernel has to know of each function stand here in order, as bytes in the
//! program, and an entry is taken apart when a question comes to it. Areas that are put together while the program runs, as
//! tests do, get the same bytes from the same function at that moment: see [`make`].
use crate::read;
use crate::table::{Bad, Does, KindRow, Table};
use crate::{link, Nowhere};
use quod_area::{Area, Body, BASICS, FORMS, MEASURES};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The parts of the index, each a row of numbers of four bytes or a text. `NamesAt` says where each of the `Names` begins, and
/// so on: nobody asks for these by themselves.
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub(crate) enum Part {
    /// The entries that are kinds or tables, and those that are rules.
    Kinds,
    Rules,
    /// The names of the kinds in the order of the alphabet, which kind each is, and the place of the name of each.
    KindNames,
    KindNamesAt,
    KindOf,
    KindAt,
    /// What a kind has: see [`flag`].
    Flags,
    /// Itself and everything it belongs to, and the other way round: what stands in for it.
    Above,
    AboveAt,
    Below,
    BelowAt,
    /// Three numbers each: a kind, one that can be turned into it, and which of its ways does that.
    Turns,
    /// Tables whose rows are packed.
    Packed,
    /// The kinds in the order in which a value is offered to them: those first that have something to show.
    Order,
    /// What the values of each kind can look like: see `Table::shape`.
    Takes,
    TakesAt,
    /// Entries that take a pasted text.
    Pasted,
    /// Entries that a person has read as they are now.
    Read,
    /// The number of the first form of every entry, and at the end how many forms there are.
    First,
    /// The names of the rows of all tables that are not packed, as `hash`, and which table has them, in the order of the hash.
    Things,
    /// The names of all forms, and the forms of each.
    Names,
    NamesAt,
    Named,
    NamedAt,
    /// Forms that wait for a reader from the field.
    Off,
    /// What the kernel has to know, see `Call`.
    Calls,
    Shown,
    ShownAt,
    Prelude,
    /// The words of all phrases, how often each occurs in all wordings, and the phrases that have it.
    Words,
    WordsAt,
    Seen,
    Asks,
    AsksAt,
    /// The phrases: see `Ask`. And how many wordings they have.
    Phrases,
    Wordings,
    /// For each phrase the words that stand in every wording, and those of the choice that is met most seldom, marked with `ONE`.
    Always,
    AlwaysAt,
    /// The formulas, the first words of what they are called, and the formulas behind each.
    Laws,
    Labels,
    LabelsAt,
    Labelled,
    LabelledAt,
    /// Every word that a formula or a letter of one has.
    Spoken,
    SpokenAt,
}
/// What a start knows of a kind without its entry.
pub(crate) mod flag {
    /// Its values are calls of its name.
    pub const HEAD: usize = 1;
    pub const FACTS: usize = 2;
    pub const UNIT: usize = 4;
    pub const READS: usize = 8;
    pub const CARDS: usize = 16;
    /// It says its values in words of its own.
    pub const SHORT: usize = 32;
}
const PARTS: usize = Part::SpokenAt as usize + 1;
/// How a part is written in the packed index, which is what a browser downloads.
enum Way {
    Text,
    /// Rows of so many numbers, column by column, each as the step from the one above.
    Steps(usize),
    /// Each number for itself, with the highest bit last.
    Plain,
}
fn way(p: usize) -> Way {
    match p {
        _ if [Part::KindNames, Part::Names, Part::Shown, Part::Prelude, Part::Words, Part::Labels, Part::Spoken].iter().any(|t| *t as usize == p) => Way::Text,
        _ if p == Part::Always as usize || p == Part::Seen as usize => Way::Plain,
        _ if p == Part::Things as usize => Way::Steps(2),
        _ if p == Part::Turns as usize => Way::Steps(3),
        _ if p == Part::Phrases as usize => Way::Steps(PHRASE),
        _ if p == Part::Calls as usize => Way::Steps(7),
        _ => Way::Steps(1),
    }
}
/// The numbers of a phrase. The last is what `Always` and `Seen` say already.
const PHRASE: usize = 4;
/// Only to know that nothing has a name: whoever finds it looks at the table itself.
pub(crate) fn hash(t: &str) -> usize {
    t.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) as usize
}
/// How the kernel calls the forms of one name.
pub(crate) struct Call {
    /// Its place among the names. A kind that no function makes has none.
    pub name: Option<usize>,
    /// The entry with the usage and the numeric form.
    pub entry: usize,
    pub args: (usize, usize),
    pub revision: u32,
    pub attrs: u32,
    pub searches: bool,
    pub binding: bool,
    /// Does calculus or a plot know more about it?
    pub maths: bool,
}
/// The wordings of a phrase, without having written them out.
pub(crate) struct Ask {
    pub form: usize,
    /// Its place among the phrases of the form.
    pub k: usize,
    /// The number of its first wording.
    pub number: u32,
    /// How often its rarest word occurs that stands in every wording.
    pub least: u32,
}
#[derive(Clone, Copy, PartialEq)]
pub struct Index([&'static [u8]; PARTS]);
/// A row of numbers.
#[derive(Clone, Copy)]
pub(crate) struct Row(&'static [u8]);
impl Row {
    pub fn len(self) -> usize {
        self.0.len() / 4
    }
    pub fn at(self, k: usize) -> usize {
        self.0.get(4 * k..4 * k + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    }
    pub fn iter(self) -> impl Iterator<Item = usize> + Clone {
        self.0.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    }
    fn cut(self, from: usize, to: usize) -> Row {
        Row(self.0.get(4 * from..4 * to).unwrap_or(&[]))
    }
    /// The last one that is not above `x`, in a row that rises.
    pub fn below(self, x: usize) -> usize {
        let (mut lo, mut hi) = (0, self.len());
        while hi - lo > 1 {
            let m = (lo + hi) / 2;
            if self.at(m) <= x { lo = m } else { hi = m }
        }
        lo
    }
}
/// Texts in the order of the alphabet, one behind the other, and where each begins.
#[derive(Clone, Copy)]
pub(crate) struct Texts(&'static [u8], Row);
impl Texts {
    pub fn len(self) -> usize {
        self.1.len().saturating_sub(1)
    }
    pub fn get(self, k: usize) -> &'static str {
        std::str::from_utf8(self.bytes(k)).unwrap_or("")
    }
    fn bytes(self, k: usize) -> &'static [u8] {
        self.0.get(self.1.at(k)..self.1.at(k + 1)).unwrap_or(&[])
    }
    pub fn find(self, t: &str) -> Option<usize> {
        let (mut lo, mut hi) = (0, self.len());
        while lo < hi {
            let m = (lo + hi) / 2;
            match self.bytes(m).cmp(t.as_bytes()) {
                std::cmp::Ordering::Equal => return Some(m),
                std::cmp::Ordering::Less => lo = m + 1,
                std::cmp::Ordering::Greater => hi = m,
            }
        }
        None
    }
    pub fn iter(self) -> impl Iterator<Item = &'static str> {
        (0..self.len()).map(move |k| self.get(k))
    }
}
/// Marks the words of which only one has to be there.
const ONE: usize = 1 << 31;
impl Index {
    /// Can the phrase with this number be said with the words of a question? Most of those that share a word with it cannot,
    /// and need not be taken apart to see it.
    pub(crate) fn can(&self, k: usize, has: impl Fn(usize) -> bool) -> bool {
        let (mut choice, mut met) = (false, false);
        self.list(Part::Always, k).iter().all(|w| if w < ONE { has(w) } else { choice = true; met |= has(w - ONE); true }) && (met || !choice)
    }
    /// The bytes that [`make`] gave.
    pub fn new(b: &'static [u8]) -> Option<Index> {
        let head = Row(b).cut(0, PARTS + 1);
        let mut parts: [&'static [u8]; PARTS] = [&[]; PARTS];
        for (k, p) in parts.iter_mut().enumerate() {
            *p = b.get(head.at(k)..head.at(k + 1))?;
        }
        (head.len() == PARTS + 1 && head.at(PARTS) == b.len()).then_some(Index(parts))
    }
    /// What [`packed`] made smaller, as it was. It takes a millisecond, and the program keeps it.
    pub fn open(b: &[u8]) -> Option<Index> {
        let mut m = Making(vec![vec![]; PARTS]);
        let mut at = 0;
        for (p, part) in m.0.iter_mut().enumerate() {
            let n = number(b, &mut at)? as usize;
            if let Way::Text = way(p) {
                *part = b.get(at..at + n)?.to_vec();
                at += n;
                continue;
            }
            *part = vec![0; 4 * n];
            let w = if let Way::Steps(w) = way(p) { w } else { 1 };
            for c in 0..w {
                let mut last = 0u32;
                for x in part.chunks_exact_mut(4).skip(c).step_by(w) {
                    let v = number(b, &mut at)?;
                    last = if let Way::Plain = way(p) { v.rotate_right(1) } else { last.wrapping_add(v >> 1 ^ (v & 1).wrapping_neg()) };
                    x.copy_from_slice(&last.to_le_bytes());
                }
            }
        }
        let mut phrases = std::mem::take(&mut m.0[Part::Phrases as usize]);
        let at_of = |p: Part, k: usize| m.0[p as usize].get(4 * k..4 * k + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
        for (k, r) in phrases.chunks_exact_mut(4 * PHRASE).enumerate() {
            let words = (at_of(Part::AlwaysAt, k)..at_of(Part::AlwaysAt, k + 1)).map(|j| at_of(Part::Always, j));
            let least = words.filter(|w| *w < ONE).map(|w| at_of(Part::Seen, w) as u32).min().unwrap_or(u32::MAX);
            r[4 * PHRASE - 4..].copy_from_slice(&least.to_le_bytes());
        }
        m.0[Part::Phrases as usize] = phrases;
        (at == b.len()).then(|| m.so_far())
    }
    pub(crate) fn row(&self, p: Part) -> Row {
        Row(self.0[p as usize])
    }
    pub(crate) fn text(&self, p: Part) -> &'static str {
        std::str::from_utf8(self.0[p as usize]).unwrap_or("")
    }
    /// A part with texts and the one behind it, which says where they begin.
    pub(crate) fn texts(&self, p: Part) -> Texts {
        Texts(self.0[p as usize], Row(self.0[p as usize + 1]))
    }
    /// Of a part with lists and the one behind it, the list with the number `k`.
    pub(crate) fn list(&self, p: Part, k: usize) -> Row {
        let at = Row(self.0[p as usize + 1]);
        self.row(p).cut(at.at(k), at.at(k + 1))
    }
    /// The call with the number `k`, in the order of their names in `Shown`.
    pub(crate) fn call(&self, k: usize) -> Call {
        let r = self.row(Part::Calls);
        let x = |j: usize| r.at(7 * k + j);
        Call { name: x(0).checked_sub(1), entry: x(1), args: (x(2), x(3)), revision: x(4) as u32, attrs: x(5) as u32, searches: x(6) & 1 > 0, binding: x(6) & 2 > 0, maths: x(6) & 4 > 0 }
    }
    pub(crate) fn ask(&self, k: usize) -> Ask {
        let r = self.row(Part::Phrases);
        Ask { form: r.at(4 * k), k: r.at(4 * k + 1), number: r.at(4 * k + 2) as u32, least: r.at(4 * k + 3) as u32 }
    }
    /// The tables in which a row may have this name, without those that are packed.
    pub(crate) fn tables(&self, name: &str) -> impl Iterator<Item = usize> {
        let (r, h) = (self.row(Part::Things), hash(name));
        let (mut lo, mut hi) = (0, r.len() / 2);
        while lo < hi {
            let m = (lo + hi) / 2;
            if r.at(2 * m) < h { lo = m + 1 } else { hi = m }
        }
        (lo..r.len() / 2).take_while(move |k| r.at(2 * k) == h).map(move |k| r.at(2 * k + 1))
    }
    pub(crate) fn asks(&self) -> usize {
        self.row(Part::Phrases).len() / 4
    }
}
/// Reads a number of [`packed`]: seven bits in each byte, the lowest first.
fn number(b: &[u8], at: &mut usize) -> Option<u32> {
    let mut v = 0;
    for k in 0..5 {
        let x = *b.get(*at)?;
        *at += 1;
        v |= u32::from(x & 127) << (7 * k);
        if x < 128 {
            return Some(v);
        }
    }
    None
}
/// An index that [`make`] made, in a good half of the room and better to compress. The browser downloads it before it can
/// answer anything.
pub fn packed(index: &Index) -> Vec<u8> {
    let mut out = vec![];
    for (p, part) in index.0.iter().enumerate() {
        let r = Row(part);
        let w = match way(p) {
            Way::Text => {
                put(&mut out, part.len() as u32);
                out.extend(*part);
                continue;
            }
            Way::Steps(w) => w,
            Way::Plain => 1,
        };
        put(&mut out, r.len() as u32);
        for c in 0..w {
            let mut last = 0;
            for x in (c..r.len()).step_by(w).map(|k| r.at(k) as u32) {
                put(&mut out, match way(p) {
                    Way::Plain => x.rotate_left(1),
                    _ if p == Part::Phrases as usize && c == PHRASE - 1 => 0,
                    _ => { let step = x.wrapping_sub(last) as i32; (step << 1 ^ step >> 31) as u32 }
                });
                last = x;
            }
        }
    }
    out
}
fn put(out: &mut Vec<u8>, mut v: u32) {
    while v > 127 {
        out.push(v as u8 | 128);
        v >>= 7;
    }
    out.push(v as u8);
}
/// An index while it is made.
struct Making(Vec<Vec<u8>>);
impl Making {
    fn row(&mut self, p: Part, v: impl IntoIterator<Item = usize>) {
        self.0[p as usize] = v.into_iter().flat_map(|n| u32::try_from(n).unwrap_or(u32::MAX).to_le_bytes()).collect();
    }
    fn texts<'a>(&mut self, p: Part, v: impl IntoIterator<Item = &'a str>) {
        let (mut all, mut at) = (String::new(), vec![0]);
        for t in v {
            all += t;
            at.push(all.len());
        }
        self.0[p as usize] = all.into_bytes();
        self.0[p as usize + 1] = at.into_iter().flat_map(|n| (n as u32).to_le_bytes()).collect();
    }
    fn lists<'a>(&mut self, p: Part, v: impl IntoIterator<Item = &'a Vec<usize>>) {
        let (mut all, mut at) = (vec![], vec![0]);
        for l in v {
            all.extend(l);
            at.push(all.len());
        }
        self.row(p, all);
        self.0[p as usize + 1] = at.into_iter().flat_map(|n| (n as u32).to_le_bytes()).collect();
    }
    fn bytes(&self) -> Vec<u8> {
        let mut at = 4 * (PARTS + 1);
        let mut out: Vec<u8> = vec![];
        for p in self.0.iter().map(Vec::len).chain([0]) {
            out.extend((at as u32).to_le_bytes());
            at += p;
        }
        out.extend(self.0.iter().flatten());
        out
    }
    /// As far as it has come. It stays in memory as long as the program runs; a program makes few of them.
    fn so_far(&self) -> Index {
        Index::new(Vec::leak(self.bytes())).expect("the parts are there")
    }
}
/// The areas of a program with those that everyone has.
pub(crate) fn all(areas: &[&'static Area]) -> Vec<&'static Area> {
    [&BASICS, &MEASURES, &FORMS].into_iter().chain(areas.iter().copied()).collect()
}
/// Takes every entry of the areas apart once and writes down what a start and a question have to know. `reviewed`: which
/// person has read which entry as it is now, `area <tab> signature <tab> reader`.
///
/// What is wrong in an area is found here: two areas with one name, a kind that is not there. Builds with checks read all
/// phrases, formulas and rows as well.
pub fn make(areas: &[&'static Area], reviewed: &str) -> Result<Vec<u8>, Bad> {
    let mut m = Making(vec![vec![]; PARTS]);
    let list = all(areas);
    let entries: Vec<_> = list.iter().flat_map(|a| a.all().map(move |e| (*a, e))).collect();
    let those = |f: &dyn Fn(&Body) -> bool| entries.iter().enumerate().filter(|x| f(&x.1 .1.body)).map(|x| x.0).collect::<Vec<_>>();
    let numbers = those(&|b| matches!(b, Body::Kind(_) | Body::Facts(_) | Body::Packed(_) | Body::Pack(_)));
    m.row(Part::Kinds, numbers.iter().copied());
    kinds(&entries, &numbers, &mut m)?;
    m.row(Part::Rules, those(&|b| matches!(b, Body::Rule(..))));
    m.row(Part::Pasted, entries.iter().enumerate().filter(|x| x.1 .1.pasted.is_some()).map(|x| x.0));
    let read: std::collections::HashSet<(&str, &str)> = reviewed.lines().filter_map(|l| { let mut f = l.split('\t'); Some((f.next()?, f.next()?)).filter(|_| f.next().is_some_and(|who| !who.is_empty())) }).collect();
    m.row(Part::Read, entries.iter().enumerate().filter(|(_, (a, e))| read.contains(&(a.name, e.sig))).map(|x| x.0));
    // The kinds are there from here on
    let t = Table::with(areas, m.so_far());
    m.lists(Part::Takes, &t.takes());
    let (mut first, mut names) = (vec![0], BTreeMap::<&str, Vec<usize>>::new());
    for (a, e) in &entries {
        let v = t.forms_of(a, e).map_err(|m| Bad { area: a.name, text: format!("{}: {m}", e.sig) })?;
        let from = first[first.len() - 1];
        v.iter().enumerate().for_each(|(k, f)| names.entry(f.name).or_default().push(from + k));
        first.push(from + v.len());
    }
    m.row(Part::First, first);
    m.texts(Part::Names, names.keys().copied());
    m.lists(Part::Named, names.values());
    let t = Arc::new(Table::with(areas, m.so_far()));
    if cfg!(debug_assertions) {
        t.check()?;
    }
    t.languages()?;
    let mut things: Vec<_> = t.kinds.iter().enumerate().filter_map(|(k, r)| Some((k, r.facts.as_ref().filter(|f| !f.is_packed())?))).flat_map(|(k, f)| f.rows().names.keys().map(move |n| (hash(n), k))).collect();
    things.sort();
    things.dedup();
    m.row(Part::Things, things.into_iter().flat_map(|(h, k)| [h, k]));
    m.row(Part::Off, t.forms().enumerate().filter(|(_, f)| !f.off.is_empty()).map(|x| x.0));
    let (calls, prelude) = link::calls(&t)?;
    m.row(Part::Calls, calls.iter().flat_map(|(_, c)| [c.name.map_or(0, |n| n + 1), c.entry, c.args.0, c.args.1, c.revision as usize, c.attrs as usize, c.searches as usize | (c.binding as usize) << 1 | (c.maths as usize) << 2]));
    m.texts(Part::Shown, calls.iter().map(|c| c.0.as_str()));
    m.0[Part::Prelude as usize] = prelude.into_bytes();
    words(&t, &mut m);
    let t = Arc::new(Table::with(areas, m.so_far()));
    // Would the kernel take them?
    link::registry(&t, Arc::new(Nowhere), None)?;
    if cfg!(debug_assertions) {
        read::Reader::new(t, "")?.check()?;
    }
    Ok(m.bytes())
}
/// What a question has to know about all kinds at once, so that it opens only those that it means.
fn kinds(entries: &[(&'static Area, &'static quod_area::Entry)], numbers: &[usize], m: &mut Making) -> Result<(), Bad> {
    let of = |k: usize| entries[numbers[k]];
    let bad = |k: usize, m: String| Bad { area: of(k).0.name, text: format!("{}: {m}", of(k).1.sig) };
    let mut names = BTreeMap::new();
    let mut rows = vec![];
    for k in 0..numbers.len() {
        let r = KindRow::new(of(k).0, of(k).1).map_err(|m| bad(k, m))?;
        if !r.def.unit.is_empty() && quod_area::unit::unit(r.def.unit).is_none() {
            return Err(bad(k, format!("the unit {} is not known", r.def.unit)));
        }
        if let Some(j) = names.insert(r.name, k) {
            return Err(bad(k, format!("this kind is defined by {} already", of(j).0.name)));
        }
        rows.push(r);
    }
    let kind = |k: usize, n: &str| names.get(n).copied().ok_or_else(|| bad(k, format!("there is no kind {n}")));
    let (mut above, mut turns) = (vec![], vec![]);
    for k in 0..rows.len() {
        let (mut v, mut n) = (vec![k], 0);
        while n < v.len() {
            for also in rows[v[n]].def.also {
                let j = kind(k, also)?;
                if !v.contains(&j) {
                    v.push(j);
                }
            }
            n += 1;
        }
        for (j, b) in rows[k].def.becomes.iter().enumerate() {
            turns.extend([kind(k, b.0)?, k, j]);
        }
        above.push(v);
    }
    let shows = |k: usize| !rows[k].entry.cards.is_empty() || rows[k].facts.is_some();
    m.row(Part::Flags, rows.iter().map(|r| {
        let has = |x: bool, f: usize| if x { f } else { 0 };
        has(r.def.is.is_none() && r.facts.is_none(), flag::HEAD) | has(r.facts.is_some(), flag::FACTS) | has(!r.def.unit.is_empty(), flag::UNIT) | has(r.def.read.is_some(), flag::READS) | has(!r.entry.cards.is_empty(), flag::CARDS) | has(r.def.short.is_some(), flag::SHORT)
    }));
    m.lists(Part::Below, &(0..rows.len()).map(|k| (0..rows.len()).filter(|j| above[*j].contains(&k)).collect()).collect::<Vec<_>>());
    let mut order: Vec<usize> = (0..rows.len()).filter(|k| !matches!(rows[*k].name, "Any" | "Held")).collect();
    // The best first, so that no more kinds are asked than it takes
    order.sort_by_key(|k| std::cmp::Reverse((shows(*k), above[*k].len(), *k)));
    m.row(Part::Order, order);
    m.lists(Part::Above, &above);
    m.row(Part::Turns, turns);
    m.row(Part::Packed, (0..rows.len()).filter(|k| rows[*k].facts.as_ref().is_some_and(crate::table::Facts::is_packed)));
    m.texts(Part::KindNames, names.keys().copied());
    m.row(Part::KindOf, names.values().copied());
    let mut place = vec![0; rows.len()];
    names.values().enumerate().for_each(|(n, k)| place[*k] = n);
    m.row(Part::KindAt, place);
    Ok(())
}
/// The words of all phrases and formulas.
fn words(t: &Table, m: &mut Making) {
    let mut seen: BTreeMap<String, (u32, Vec<usize>)> = BTreeMap::new();
    let (mut phrases, mut number) = (vec![], 0);
    let (mut laws, mut labels, mut spoken) = (vec![], BTreeMap::<String, Vec<usize>>::new(), std::collections::BTreeSet::new());
    for (k, f) in t.forms().enumerate() {
        if let Does::Relation(_) | Does::System(_) = &f.does {
            for w in read::called(f) {
                labels.entry(w[0].clone()).or_default().push(laws.len());
                spoken.extend(w);
            }
            spoken.extend(read::labels(f).into_iter().flat_map(|l| l.0));
            laws.push(k);
        }
        for (j, g) in read::glances(f) {
            for (w, times) in &g.words {
                let s = seen.entry(w.clone()).or_default();
                s.0 += times;
                if s.1.last() != Some(&phrases.len()) {
                    s.1.push(phrases.len());
                }
            }
            phrases.push((k, j, number, g.always, g.choices));
            number += g.wordings;
        }
    }
    m.row(Part::Phrases, phrases.iter().flat_map(|(form, k, number, always, _)| [*form, *k, *number as usize, always.iter().map(|w| seen[w].0).min().unwrap_or(u32::MAX) as usize]));
    m.row(Part::Wordings, [number as usize]);
    let place: std::collections::HashMap<&str, usize> = seen.keys().enumerate().map(|(k, w)| (w.as_str(), k)).collect();
    let often = |w: &String| seen[w].0 as usize;
    let always: Vec<Vec<usize>> = phrases.iter().map(|(.., always, choices)| {
        // Of each thing that can be chosen its rarest word; and of the choices the one that is met most seldom
        let rare = choices.iter().map(|c| c.iter().filter_map(|a| a.iter().min_by_key(|w| often(w))).collect::<Vec<_>>());
        let rare = rare.min_by_key(|c| c.iter().map(|w| often(w)).sum::<usize>()).unwrap_or_default();
        always.iter().map(|w| place[w.as_str()]).chain(rare.into_iter().map(|w| place[w.as_str()] + ONE)).collect()
    }).collect();
    m.lists(Part::Always, &always);
    m.texts(Part::Words, seen.keys().map(String::as_str));
    m.row(Part::Seen, seen.values().map(|s| s.0 as usize));
    m.lists(Part::Asks, seen.values().map(|s| &s.1));
    m.row(Part::Laws, laws);
    m.texts(Part::Labels, labels.keys().map(String::as_str));
    m.lists(Part::Labelled, labels.values());
    m.texts(Part::Spoken, spoken.iter().map(String::as_str));
}
