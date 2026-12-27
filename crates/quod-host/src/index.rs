//! What the areas have, worked out when the program is built and looked up when somebody asks.
//!
//! There will be a hundred areas, and a question needs two or three of their entries. So a start reads nothing of them: the
//! names, the words of all phrases and what the kernel has to know of each function stand here in order, as bytes in the
//! program, and an entry is taken apart when a question comes to it. Areas that are put together while the program runs, as
//! tests do, get the same bytes from the same function at that moment: see [`make`].
use crate::read;
use crate::table::{Bad, Does, KindRow, Table};
use crate::{link, Nowhere};
use quod_area::{signs, Area, Body, BASICS, FORMS, MEASURES};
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
    /// The signs of the kinds that are asked about whole texts, and the names that they know: see `quod_area::signs`.
    Signs,
    SignsAt,
    Heads,
    HeadsAt,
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
    /// The words of all phrases, how many phrases say in `Always` that they need each, and the phrases that are looked up under
    /// it: each stands under the rarest word that it cannot do without, or under those of a choice.
    Words,
    WordsAt,
    Seen,
    Asks,
    AsksAt,
    /// Two numbers for each phrase: its form, and its place among the questions of the form.
    Phrases,
    /// For each phrase the words that stand in every wording, and those of the choice that is met most seldom, marked with `ONE`.
    Always,
    AlwaysAt,
    /// The formulas, the first words of what they are called, and the formulas behind each.
    Laws,
    Labels,
    LabelsAt,
    Labelled,
    LabelledAt,
    /// Every word that a formula or a letter of one has and no phrase.
    Spoken,
    SpokenAt,
}
impl From<Part> for usize {
    fn from(p: Part) -> usize {
        p as usize
    }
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
    /// It is asked about whole texts that no phrase takes.
    pub const ALONE: usize = 64;
}
const PARTS: usize = Part::SpokenAt as usize + 1;
/// How a part is written in the packed index, which is what a browser downloads.
enum Way {
    Text,
    /// Texts, each in a line. The part behind it says where they begin and follows from them.
    Lines,
    /// Rows of so many numbers, column by column, each as the step from the one above.
    Steps(usize),
    /// Not like this: see [`packed`].
    Other,
}
fn way(p: usize) -> Way {
    let one = |v: &[Part]| v.iter().any(|t| *t as usize == p);
    match p {
        _ if one(&[Part::Prelude]) => Way::Text,
        _ if one(&[Part::Labels, Part::Spoken, Part::Signs]) => Way::Lines,
        _ if one(&[Part::Things]) => Way::Steps(2),
        _ if one(&[Part::Turns]) => Way::Steps(3),
        _ if (Part::KindNames as usize..=Part::KindAt as usize).contains(&p) || (Part::Names as usize..=Part::NamedAt as usize).contains(&p) || (Part::Calls as usize..=Part::ShownAt as usize).contains(&p) || (Part::Words as usize..=Part::AlwaysAt as usize).contains(&p) || one(&[Part::LabelsAt, Part::SpokenAt, Part::SignsAt]) => Way::Other,
        _ => Way::Steps(1),
    }
}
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
impl Call {
    fn bits(&self) -> usize {
        self.searches as usize | (self.binding as usize) << 1 | (self.maths as usize) << 2
    }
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
    /// What [`packed`] made smaller, as it was. It takes a few milliseconds, and the program keeps it.
    pub fn open(b: &[u8]) -> Option<Index> {
        let (mut m, mut r) = (Making(vec![vec![]; PARTS]), Packed(b, 0));
        for p in 0..PARTS {
            match way(p) {
                Way::Text => m.0[p] = r.text()?.into(),
                Way::Lines => m.texts(p, r.text()?.split_terminator('\n')),
                Way::Steps(w) => {
                    let n = r.number()?;
                    let mut v = vec![0; n];
                    for c in 0..w {
                        let mut last = 0u32;
                        for x in v.iter_mut().skip(c).step_by(w) {
                            let step = r.number()? as u32;
                            last = last.wrapping_add(step >> 1 ^ (step & 1).wrapping_neg());
                            *x = last as usize;
                        }
                    }
                    m.row(p, v);
                }
                Way::Other => {}
            }
        }
        // The kinds
        let kinds: Vec<&str> = r.text()?.split_terminator('\n').collect();
        m.kinds(&kinds);
        // The names of the forms, a new one or one from before
        let now = m.so_far();
        let first = now.row(Part::First);
        let names: Vec<&str> = r.text()?.split_terminator('\n').collect();
        let (mut named, mut new) = (vec![vec![]; names.len()], 0);
        for f in 0..first.at(first.len().checked_sub(1)?) {
            let back = r.number()?;
            named.get_mut(new - back.min(new))?.push(f);
            new += (back == 0) as usize;
        }
        let order = sorted(&names);
        m.texts(Part::Names, order.iter().map(|k| names[*k]));
        m.lists(Part::Named, order.iter().map(|k| &named[*k]));
        // How they are called
        let mut calls: Vec<(String, Vec<usize>)> = vec![];
        let mut last = 0;
        for _ in 0..r.number()? {
            last += r.number()?;
            calls.push(((*kinds.get(last)?).into(), vec![0, now.row(Part::Kinds).at(last)]));
        }
        for (place, k) in inverse(&order).into_iter().zip(0..) {
            let of = match r.number()? { 0 => continue, 1 => "", _ => "Of" };
            calls.push((format!("{}{of}", names[k]), vec![place + 1, first.below(*named[k].first()?)]));
        }
        for c in 1..7 {
            for (_, v) in &mut calls {
                let x = r.number()?;
                if c == 1 { v[1] += x } else { v.push(x) }
            }
        }
        m.calls(calls);
        // The phrases, and the words that each needs
        let mut phrases = vec![];
        for f in 0..first.at(first.len() - 1) {
            (0..r.number()?).for_each(|k| phrases.extend([f, k]));
        }
        let words: Vec<&str> = r.text()?.split_terminator('\n').collect();
        let place = inverse(&sorted(&words));
        let (mut always, mut said, mut new) = (vec![], vec![], 0);
        for _ in 0..phrases.len() / 2 {
            let n = r.number()?;
            let (new_ones, before) = (n / 16, if n % 16 == 15 { 15 + r.number()? } else { n % 16 });
            let mut marks = vec![];
            for _ in 0..(new_ones + before).div_ceil(24) { marks.push(r.number()?) }
            let (mut old, mut last) = (vec![], said.len());
            for _ in 0..before {
                last = last.checked_sub(r.number()? + 1)?;
                old.push(said[last]);
            }
            old.extend(new..new + new_ones);
            new += new_ones;
            let mut v = old.iter().enumerate().map(|(k, w)| Some(place.get(*w)? + if marks[k / 24] >> (k % 24) & 1 > 0 { ONE } else { 0 })).collect::<Option<Vec<_>>>()?;
            v.sort();
            always.push(v);
            said.extend(old);
        }
        m.row(Part::Phrases, phrases);
        let mut order: Vec<&str> = words;
        order.sort();
        m.words(&order, &always);
        (r.1 == b.len()).then(|| m.so_far())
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
    /// The form that has the phrase with this number, and its place among the questions of the form.
    pub(crate) fn ask(&self, k: usize) -> (usize, usize) {
        let r = self.row(Part::Phrases);
        (r.at(2 * k), r.at(2 * k + 1))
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
    /// May the kind with this number read a whole text? Without signs and names it may read every one. The end of a line is
    /// `\r` in a sign, because `\n` stands between two texts of the index.
    pub(crate) fn may(&self, kind: usize, raw: &str) -> bool {
        let (signs, names) = (self.texts(Part::Signs).get(kind), self.list(Part::Heads, kind));
        signs.is_empty() && names.len() == 0 || signs::may(signs, &raw.replace('\n', "\r"), |h| names.at(names.below(h)) == h)
    }
    pub(crate) fn asks(&self) -> usize {
        self.row(Part::Phrases).len() / 2
    }
}
/// Texts in the order of the alphabet, by their places.
fn sorted(v: &[&str]) -> Vec<usize> {
    let mut o: Vec<usize> = (0..v.len()).collect();
    o.sort_unstable_by_key(|k| v[*k]);
    o
}
/// Where each number of an order stands in it.
fn inverse(order: &[usize]) -> Vec<usize> {
    let mut v = vec![0; order.len()];
    order.iter().enumerate().for_each(|(n, k)| v[*k] = n);
    v
}
/// Reads what [`packed`] writes.
struct Packed<'a>(&'a [u8], usize);
impl<'a> Packed<'a> {
    /// Seven bits in each byte, the lowest first.
    fn number(&mut self) -> Option<usize> {
        let mut v = 0u32;
        for k in 0..5 {
            let x = *self.0.get(self.1)?;
            self.1 += 1;
            v |= u32::from(x & 127) << (7 * k);
            if x < 128 {
                return Some(v as usize);
            }
        }
        None
    }
    fn text(&mut self) -> Option<&'a str> {
        let n = self.number()?;
        let t = std::str::from_utf8(self.0.get(self.1..self.1 + n)?).ok()?;
        self.1 += n;
        Some(t)
    }
}
/// An index that [`make`] made, in a third of the room and better to compress. The browser downloads it before it can answer
/// anything, so whatever follows from something else is left out, and what lies together in the areas lies together here: a
/// name or a word says more about its neighbours than the alphabet does.
pub fn packed(index: &Index) -> Vec<u8> {
    let mut out = vec![];
    let lines = |out: &mut Vec<u8>, v: Vec<&str>| text(out, &v.iter().flat_map(|t| [t, "\n"]).collect::<String>());
    for (p, part) in index.0.iter().enumerate() {
        match way(p) {
            Way::Text => { put(&mut out, part.len()); out.extend(*part) }
            Way::Lines => lines(&mut out, Texts(part, Row(index.0[p + 1])).iter().collect()),
            Way::Steps(w) => {
                let r = Row(part);
                put(&mut out, r.len());
                for c in 0..w {
                    let mut last = 0;
                    for x in (c..r.len()).step_by(w).map(|k| r.at(k) as u32) {
                        let step = x.wrapping_sub(last) as i32;
                        put(&mut out, (step << 1 ^ step >> 31) as u32 as usize);
                        last = x;
                    }
                }
            }
            Way::Other => {}
        }
    }
    let kinds = index.row(Part::KindAt).iter().map(|k| index.texts(Part::KindNames).get(k)).collect();
    lines(&mut out, kinds);
    // The names in the order of the forms
    let (first, names) = (index.row(Part::First), index.texts(Part::Names));
    let mut of = vec![0; first.at(first.len() - 1)];
    (0..names.len()).for_each(|n| index.list(Part::Named, n).iter().for_each(|f| of[f] = n));
    let (mut order, mut place, mut back) = (vec![], vec![None; names.len()], vec![]);
    for n in of {
        put(&mut back, place[n].map_or(0, |k| order.len() - k));
        if place[n].is_none() { place[n] = Some(order.len()); order.push(n) }
    }
    lines(&mut out, order.iter().map(|n| names.get(*n)).collect());
    out.extend(back);
    // The calls, first those of kinds that no function makes
    let shown = index.texts(Part::Shown);
    let calls: Vec<(&str, Call)> = (0..shown.len()).map(|k| (shown.get(k), index.call(k))).collect();
    let kind = |t: &str| index.texts(Part::KindNames).find(t).map(|k| index.row(Part::KindOf).at(k));
    let mut all: Vec<(usize, &Call)> = calls.iter().filter(|c| c.1.name.is_none()).filter_map(|c| Some((kind(c.0)?, &c.1))).collect();
    all.sort_by_key(|c| c.0);
    put(&mut out, all.len());
    all.iter().fold(0, |last, c| { put(&mut out, c.0 - last); c.0 });
    all.iter_mut().for_each(|c| c.0 = index.row(Part::Kinds).at(c.0));
    for n in &order {
        let one = calls.iter().find(|c| c.1.name == Some(*n));
        put(&mut out, one.map_or(0, |c| if c.0 == names.get(*n) { 1 } else { 2 }));
        all.extend(one.map(|c| (first.below(index.list(Part::Named, *n).at(0)), &c.1)));
    }
    for c in 1..7 {
        all.iter().for_each(|(at, x)| put(&mut out, [x.entry - at, x.args.0, x.args.1, x.revision as usize, x.attrs as usize, x.bits()][c - 1]));
    }
    // The phrases: how many each form has, and for each the words that it needs. A word that was needed before is found by how
    // many others were said since
    let mut many = vec![0; first.at(first.len() - 1)];
    (0..index.asks()).for_each(|k| many[index.ask(k).0] += 1);
    many.into_iter().for_each(|n| put(&mut out, n));
    let words = index.texts(Part::Words);
    let (mut order, mut last, mut now, mut needs) = (vec![], vec![0; words.len()], 1, vec![]);
    for k in 0..index.asks() {
        let (mut v, new): (Vec<usize>, Vec<usize>) = index.list(Part::Always, k).iter().partition(|w| last[w % ONE] > 0);
        v.sort_by_key(|w| std::cmp::Reverse(last[w % ONE]));
        put(&mut needs, 16 * new.len() + v.len().min(15));
        if v.len() > 14 { put(&mut needs, v.len() - 15) }
        order.extend(new.iter().map(|w| w % ONE));
        let (mut from, old) = (now, v.len());
        v.extend(new);
        // Which of them stand for a choice
        v.chunks(24).for_each(|v| put(&mut needs, v.iter().enumerate().map(|(k, w)| (*w >= ONE) as usize * (1 << k)).sum()));
        for (k, w) in v.iter().map(|w| w % ONE).enumerate() {
            if k < old { put(&mut needs, from - last[w] - 1); from = last[w] }
        }
        for w in v { last[w % ONE] = now; now += 1; }
    }
    order.extend((0..words.len()).filter(|w| last[*w] == 0));
    lines(&mut out, order.into_iter().map(|w| words.get(w)).collect());
    out.extend(needs);
    out
}
fn text(out: &mut Vec<u8>, t: &str) {
    put(out, t.len());
    out.extend(t.bytes());
}
fn put(out: &mut Vec<u8>, mut v: usize) {
    while v > 127 {
        out.push(v as u8 | 128);
        v >>= 7;
    }
    out.push(v as u8);
}
/// An index while it is made.
struct Making(Vec<Vec<u8>>);
impl Making {
    fn row(&mut self, p: impl Into<usize>, v: impl IntoIterator<Item = usize>) {
        self.0[p.into()] = v.into_iter().flat_map(|n| u32::try_from(n).unwrap_or(u32::MAX).to_le_bytes()).collect();
    }
    fn texts<'a>(&mut self, p: impl Into<usize>, v: impl IntoIterator<Item = &'a str>) {
        let p = p.into();
        let (mut all, mut at) = (String::new(), vec![0]);
        for t in v {
            all += t;
            at.push(all.len());
        }
        self.0[p] = all.into_bytes();
        self.row(p + 1, at);
    }
    fn lists<'a>(&mut self, p: Part, v: impl IntoIterator<Item = &'a Vec<usize>>) {
        let (mut all, mut at) = (vec![], vec![0]);
        for l in v {
            all.extend(l);
            at.push(all.len());
        }
        self.row(p, all);
        self.row(p as usize + 1, at);
    }
    /// The names of the kinds, in the order of their numbers.
    fn kinds(&mut self, names: &[&str]) {
        let order = sorted(names);
        self.texts(Part::KindNames, order.iter().map(|k| names[*k]));
        self.row(Part::KindAt, inverse(&order));
        self.row(Part::KindOf, order);
    }
    /// The calls: what each is shown as, and seven numbers as in `Index::call`.
    fn calls(&mut self, mut v: Vec<(String, Vec<usize>)>) {
        v.sort();
        self.texts(Part::Shown, v.iter().map(|c| c.0.as_str()));
        self.row(Part::Calls, v.into_iter().flat_map(|c| c.1));
    }
    /// The words of all phrases in the order of the alphabet, and for each phrase those that it needs.
    fn words(&mut self, words: &[&str], always: &[Vec<usize>]) {
        let (mut seen, mut asks) = (vec![0; words.len()], vec![vec![]; words.len()]);
        always.iter().flatten().for_each(|w| seen[w % ONE] += 1);
        for (k, v) in always.iter().enumerate() {
            match v.iter().filter(|w| **w < ONE).min_by_key(|w| seen[**w]) {
                Some(w) => asks[*w].push(k),
                None => v.iter().for_each(|w| asks[w % ONE].push(k)),
            }
        }
        self.texts(Part::Words, words.iter().copied());
        self.row(Part::Seen, seen);
        self.lists(Part::Asks, &asks);
        self.lists(Part::Always, always);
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
    m.calls(calls.into_iter().map(|(n, c)| { let bits = c.bits(); (n, vec![c.name.map_or(0, |n| n + 1), c.entry, c.args.0, c.args.1, c.revision as usize, c.attrs as usize, bits]) }).collect());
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
    // One that shows more about its values, and one that says what its texts have and makes a call of an area from them
    let made: std::collections::HashSet<&str> = entries.iter().filter(|(_, e)| matches!(e.body, quod_area::Body::Code(..) | quod_area::Body::Search(..) | quod_area::Body::Means(_))).map(|(_, e)| e.sig.split('[').next().unwrap_or("")).collect();
    let alone = |r: &KindRow| r.def.read.is_some() && (!r.entry.cards.is_empty() || (!r.def.only.is_empty() || r.def.names.is_some()) && r.call_of(&|h| h != r.name && made.contains(h)));
    m.row(Part::Flags, rows.iter().map(|r| {
        let has = |x: bool, f: usize| if x { f } else { 0 };
        has(r.def.is.is_none() && r.facts.is_none(), flag::HEAD) | has(r.facts.is_some(), flag::FACTS) | has(!r.def.unit.is_empty(), flag::UNIT) | has(r.def.read.is_some(), flag::READS) | has(!r.entry.cards.is_empty(), flag::CARDS) | has(r.def.short.is_some(), flag::SHORT) | has(alone(r), flag::ALONE)
    }));
    m.lists(Part::Below, &(0..rows.len()).map(|k| (0..rows.len()).filter(|j| above[*j].contains(&k)).collect()).collect::<Vec<_>>());
    let mut order: Vec<usize> = (0..rows.len()).filter(|k| !matches!(rows[*k].name, "Any" | "Held")).collect();
    // The best first, so that no more kinds are asked than it takes
    order.sort_by_key(|k| std::cmp::Reverse((shows(*k), above[*k].len(), *k)));
    m.row(Part::Order, order);
    m.lists(Part::Above, &above);
    m.row(Part::Turns, turns);
    if let Some(k) = rows.iter().position(|r| r.def.only.contains('\n')) { return Err(bad(k, "in a sign \\r is the end of a line".into())) }
    m.texts(Part::Signs, rows.iter().map(|r| r.def.only));
    m.lists(Part::Heads, &rows.iter().map(|r| {
        let mut v = vec![];
        if let Some(f) = r.def.names { f(&mut |n| v.push(n.to_string())) }
        signs::keys(&v)
    }).collect::<Vec<_>>());
    m.row(Part::Packed, (0..rows.len()).filter(|k| rows[*k].facts.as_ref().is_some_and(crate::table::Facts::is_packed)));
    m.kinds(&rows.iter().map(|r| r.name).collect::<Vec<_>>());
    Ok(())
}
/// The words of all phrases and formulas.
fn words(t: &Table, m: &mut Making) {
    let mut seen = BTreeMap::<String, usize>::new();
    let (mut phrases, mut needs) = (vec![], vec![]);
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
        for (j, p) in f.phrases[f.named()..].iter().enumerate() {
            let mut g = read::glances(&p.1);
            g.words.iter().for_each(|w| *seen.entry(w.clone()).or_default() += 1);
            phrases.extend([k, j]);
            // One of its words is said in any case, and which one is not known
            if g.always.is_empty() && g.choices.is_empty() { g.choices.push(g.words.into_iter().map(|w| vec![w]).collect()) }
            needs.push((g.always, g.choices));
        }
    }
    m.row(Part::Phrases, phrases);
    let place: std::collections::HashMap<&str, usize> = seen.keys().enumerate().map(|(k, w)| (w.as_str(), k)).collect();
    let often = |w: &String| seen[w];
    let always: Vec<Vec<usize>> = needs.iter().map(|(always, choices)| {
        // Of each thing that can be chosen its rarest word; and of the choices the one that is met most seldom
        let rare = choices.iter().map(|c| c.iter().filter_map(|a| a.iter().min_by_key(|w| often(w))).collect::<Vec<_>>());
        let rare = rare.min_by_key(|c| c.iter().map(|w| often(w)).sum::<usize>()).filter(|c| !c.iter().any(|w| always.contains(w))).unwrap_or_default();
        let mut v: Vec<usize> = always.iter().map(|w| place[w.as_str()]).chain(rare.into_iter().map(|w| place[w.as_str()] + ONE)).collect();
        v.sort();
        v.dedup();
        v
    }).collect();
    m.words(&seen.keys().map(String::as_str).collect::<Vec<_>>(), &always);
    m.row(Part::Laws, laws);
    m.texts(Part::Labels, labels.keys().map(String::as_str));
    m.lists(Part::Labelled, labels.values());
    m.texts(Part::Spoken, spoken.iter().filter(|w| !seen.contains_key(*w)).map(String::as_str));
}
