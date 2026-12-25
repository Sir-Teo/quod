//! The four tables of this area. `tools/build.py` makes them and says what stands in them. Each is unpacked in a function of
//! its own when a calculation needs it, never while a question is read: together they are 6 megabytes.
use quod_area::{pack, Cx, No, Pack, R};
use quod_expr::Source;
use std::cmp::Ordering;
use std::sync::{Arc, OnceLock};

// They lie beside the page, which fetches each when it is needed
static DICTIONARY: Pack = pack!("dictionary.deflate", 0xd87d6b45f742f539);
static LIST: Pack = pack!("list.deflate", 0xe9e401bf7b7c8437);
static FORMS: Pack = pack!("forms.deflate");
static SOUNDS: Pack = pack!("sounds.deflate", 0x2affbc6549d40ff5);
/// The text of a table: four bytes with its size, then DEFLATE.
fn text(pack: &Pack) -> Option<&'static str> {
    let (size, rest) = pack.bytes().split_first_chunk::<4>()?;
    Some(String::from_utf8(quod_area::flate::inflate(rest, u32::from_le_bytes(*size) as usize).ok()?).ok()?.leak())
}
fn have<T>(cx: &Cx, t: Option<&'static T>) -> R<&'static T> {
    match t { Some(t) => Ok(t), None => cx.refuse(No::Unsupported, "The table of words could not be opened") }
}
/// Small and capital letters are the same.
fn alike(a: &str, b: &str) -> Ordering {
    a.bytes().map(|c| c.to_ascii_lowercase()).cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
}

// ---------- meanings ----------

pub struct Dictionary {
    /// The seven columns, one line for each meaning.
    columns: Vec<Vec<&'static str>>,
    /// Every word with one of its meanings, and with all of them in the order of WordNet where there are several.
    one: Vec<(&'static str, u32)>,
    many: Vec<(&'static str, &'static str)>,
}
/// One meaning, by its line.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Sense(pub u32);
impl Dictionary {
    fn cell(&self, s: Sense, column: usize) -> &'static str {
        self.columns[column].get(s.0 as usize).copied().unwrap_or("")
    }
    /// n, v, a or r; the capital of those that can offend is told by `rude`.
    pub fn kind(&self, s: Sense) -> char {
        self.cell(s, 0).to_ascii_lowercase().chars().next().unwrap_or('n')
    }
    pub fn rude(&self, s: Sense) -> bool {
        self.cell(s, 0).starts_with(|c: char| c.is_ascii_uppercase())
    }
    pub fn members(&self, s: Sense) -> impl Iterator<Item = &'static str> {
        self.cell(s, 1).split(';').filter(|w| !w.is_empty())
    }
    pub fn meaning(&self, s: Sense) -> &'static str {
        self.cell(s, 2)
    }
    pub fn example(&self, s: Sense) -> &'static str {
        self.cell(s, 3)
    }
    fn links(&self, s: Sense, column: usize) -> impl Iterator<Item = Sense> {
        self.cell(s, column).split(' ').filter_map(|n| n.parse().ok()).map(Sense)
    }
    /// Meanings close to this one, of adjectives above all.
    pub fn alike(&self, s: Sense) -> impl Iterator<Item = Sense> {
        self.links(s, 4)
    }
    pub fn above(&self, s: Sense) -> impl Iterator<Item = Sense> {
        self.links(s, 5)
    }
    pub fn below(&self, s: Sense) -> Vec<Sense> {
        (0..self.columns[5].len() as u32).map(Sense).filter(|x| self.above(*x).any(|a| a == s)).collect()
    }
    /// The words of this meaning that have an opposite, with it.
    pub fn opposites(&self, s: Sense) -> impl Iterator<Item = (&'static str, &'static str)> {
        self.cell(s, 6).split(';').filter_map(|p| p.split_once('='))
    }
    /// The meanings of a word, those of the same spelling first: polish before Polish.
    pub fn senses(&self, w: &str) -> Vec<Sense> {
        let of = |v: &[(&'static str, u32)]| { let k = v.partition_point(|x| alike(x.0, w).is_lt()); (k, k + v[k..].partition_point(|x| alike(x.0, w).is_eq())) };
        let (a, b) = of(&self.one);
        let k = self.many.partition_point(|x| alike(x.0, w).is_lt());
        let many: Vec<_> = self.many[k..].iter().take_while(|x| alike(x.0, w).is_eq()).collect();
        let mut v: Vec<(&str, Vec<Sense>)> = many.iter().map(|m| (m.0, m.1.split(' ').filter_map(|n| n.parse().ok()).map(Sense).collect())).collect();
        v.extend(self.one[a..b].iter().filter(|x| !many.iter().any(|m| m.0 == x.0)).map(|x| (x.0, vec![Sense(x.1)])));
        v.sort_by_key(|x| (x.0 != w, x.0.starts_with(|c: char| c.is_uppercase())));
        let mut out = vec![];
        for s in v.into_iter().flat_map(|x| x.1) { if !out.contains(&s) { out.push(s) } }
        out
    }
}
#[inline(never)]
pub fn dictionary(cx: &Cx) -> R<&'static Dictionary> {
    static ALL: OnceLock<Option<Dictionary>> = OnceLock::new();
    cx.spend(1000)?;
    let _room = cx.room(40 << 20)?;
    have(cx, ALL.get_or_init(|| {
        let mut parts = text(&DICTIONARY)?.split("\u{c}\n");
        let columns: Vec<Vec<&'static str>> = parts.by_ref().take(7).map(|p| p.strip_suffix('\n').unwrap_or(p).split('\n').collect()).collect();
        let mut one: Vec<(&str, u32)> = columns.get(1)?.iter().enumerate().flat_map(|(k, l)| l.split(';').map(move |w| (w, k as u32))).collect();
        one.sort_unstable_by(|a, b| alike(a.0, b.0));
        let mut many: Vec<(&str, &str)> = parts.next()?.lines().filter_map(|l| l.split_once('|')).collect();
        many.sort_unstable_by(|a, b| alike(a.0, b.0));
        (columns.len() == 7).then_some(Dictionary { columns, one, many })
    }).as_ref())
}

// ---------- the list, with how common a word is ----------

pub struct List(Vec<&'static str>);
/// A word of the list: how common it is, from 1 to 8, and whether it can offend.
#[derive(Clone, Copy)]
pub struct Entry {
    pub word: &'static str,
    pub rank: u8,
    pub rude: bool,
}
fn entry(l: &'static str) -> Entry {
    let rude = l.ends_with('!');
    let l = l.trim_end_matches('!');
    let (word, rank) = l.split_at(l.len() - 1);
    Entry { word, rank: rank.as_bytes()[0] - b'0', rude }
}
impl List {
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn iter(&self) -> impl Iterator<Item = Entry> + '_ {
        self.0.iter().map(|l| entry(l))
    }
    pub fn find(&self, w: &str) -> Option<Entry> {
        let k = self.0.partition_point(|l| entry(l).word < w);
        self.0.get(k).map(|l| entry(l)).filter(|e| e.word == w)
    }
    /// 9 for a word that is not in it.
    pub fn rank(&self, w: &str) -> u8 {
        self.find(&w.to_lowercase()).map_or(9, |e| e.rank)
    }
}
#[inline(never)]
pub fn list(cx: &Cx) -> R<&'static List> {
    static ALL: OnceLock<Option<List>> = OnceLock::new();
    cx.spend(1000)?;
    let _room = cx.room(6 << 20)?;
    have(cx, ALL.get_or_init(|| Some(List(text(&LIST)?.lines().filter(|l| l.len() > 1).collect()))).as_ref())
}

// ---------- forms and sounds ----------

/// Lines `word|kind|forms|meaning`, sorted by the word.
#[inline(never)]
pub fn forms(cx: &Cx) -> R<&'static Vec<[&'static str; 4]>> {
    static ALL: OnceLock<Option<Vec<[&'static str; 4]>>> = OnceLock::new();
    cx.spend(1000)?;
    have(cx, ALL.get_or_init(|| {
        let line = |l: &'static str| { let mut p = l.split('|'); Some([p.next()?, p.next()?, p.next()?, p.next().unwrap_or("")]) };
        let mut v: Vec<_> = text(&FORMS)?.lines().filter_map(line).collect();
        v.sort_by_key(|l| l[0]);
        Some(v)
    }).as_ref())
}
/// The lines of one word.
pub fn forms_of(cx: &Cx, w: &str) -> R<&'static [[&'static str; 4]]> {
    let v = forms(cx)?;
    let k = v.partition_point(|l| l[0] < w);
    Ok(&v[k..k + v[k..].partition_point(|l| l[0] == w)])
}
/// Words with their sounds, one sign for each.
#[inline(never)]
pub fn sounds(cx: &Cx) -> R<&'static Vec<(&'static str, &'static str)>> {
    static ALL: OnceLock<Option<Vec<(&'static str, &'static str)>>> = OnceLock::new();
    cx.spend(1000)?;
    let _room = cx.room(6 << 20)?;
    have(cx, ALL.get_or_init(|| Some(text(&SOUNDS)?.lines().filter_map(|l| l.split_once(' ')).collect())).as_ref())
}
/// The ways to say a word.
pub fn said(cx: &Cx, w: &str) -> R<Vec<&'static str>> {
    let v = sounds(cx)?;
    let w = w.to_lowercase();
    Ok(v.binary_search_by(|l| l.0.cmp(&w)).map_or(vec![], |k| v[k].1.split(' ').collect()))
}

fn source(name: &str, claim: &str, licence: &str) -> Arc<Source> {
    let mut s = Source::new(name, claim);
    (s.licence, s.retrieved) = (licence.into(), "2026-12-24".into());
    Arc::new(s)
}
pub fn cite_dictionary(cx: &mut Cx) {
    cx.source(source("Open English WordNet 2026", "meanings, synonyms and opposites, en-word.net; it goes back to Princeton WordNet 3.1", "CC BY 4.0, and the WordNet licence of Princeton University"));
}
pub fn cite_list(cx: &mut Cx) {
    cx.source(source("English Speller Database (SCOWL)", "words with how common they are, up to size 80, and their forms, by Kevin Atkinson", "free to use with its copyright notice"));
}
pub fn cite_sounds(cx: &mut Cx) {
    cx.source(source("CMU Pronouncing Dictionary", "how words are said in North America", "BSD 2-clause, Carnegie Mellon University"));
}
