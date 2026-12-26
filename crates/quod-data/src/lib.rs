//! Tables of facts as files: what they look like, how they are checked, how they are made from raw files, and a compact
//! form for large ones. The tool `quod-data` does all of it from the command line.
//!
//! A table is text with tabs, so that every change can be read in the history of the repository:
//!
//! ```text
//! #edition <tab> 2026-12
//! #source  <tab> name <tab> licence <tab> date of retrieval
//! #source  <tab> name <tab> licence <tab> date of retrieval <tab> Density,MeltingPoint
//! key      <tab> names <tab> Density:g/cm^3:density <tab> ...
//! Iron     <tab> fe,ferrum <tab> 7.874
//! ```
//!
//! The first source stands for every column that no other one names. A figure that is true for a time has it behind a sign:
//! `68287487@2025`. An empty field means that the source has none.
#![forbid(unsafe_code)]
pub use quod_area::flate;
pub mod make;
use quod_area::fold;
use std::collections::{HashMap, HashSet};

pub struct Origin<'a> {
    pub name: &'a str,
    pub licence: &'a str,
    pub retrieved: &'a str,
}
pub struct Sheet<'a> {
    pub edition: &'a str,
    pub sources: Vec<Origin<'a>>,
    /// Name, unit or kind, words.
    pub columns: Vec<(&'a str, &'a str, &'a str)>,
    /// Which source each column has.
    pub from: Vec<usize>,
    /// The key, other names, and the figures without their times.
    pub rows: Vec<Vec<&'a str>>,
    /// Row and column of a figure to the time it is true for.
    pub times: HashMap<(usize, usize), &'a str>,
}
pub fn parse(text: &str) -> Result<Sheet<'_>, String> {
    let (mut s, rest) = head(text)?;
    rows(&mut s, rest)?;
    Ok(s)
}
/// The sources and columns alone, which are all that a program needs to know of a table until somebody asks for a row, and
/// the text of the rows.
pub fn head(text: &str) -> Result<(Sheet<'_>, &str), String> {
    let mut lines = text.lines().peekable();
    let (mut edition, mut sources, mut owners) = ("", vec![], vec![]);
    while let Some(l) = lines.next_if(|l| l.starts_with('#')) {
        let f: Vec<&str> = l.split('\t').collect();
        match f[..] {
            ["#edition", e] => edition = e,
            ["#source", name, licence, retrieved, ref rest @ ..] if ![name, licence, retrieved].contains(&"") && rest.len() < 2 => {
                if rest.is_empty() != sources.is_empty() {
                    return Err("the first source stands for all columns, and every other one names its columns".into());
                }
                owners.push(rest.first().map_or(vec![], |c| c.split(',').collect()));
                sources.push(Origin { name, licence, retrieved });
            }
            ["#source", ..] => return Err("a source needs its name, licence and date".into()),
            _ => return Err(format!("this line cannot be read: {l}")),
        }
    }
    if sources.is_empty() {
        return Err("the first lines name the source".into());
    }
    let line = lines.next().unwrap_or("");
    let head: Vec<&str> = line.split('\t').collect();
    if head.len() < 3 || head[..2] != ["key", "names"] {
        return Err("the line of columns begins with key and names".into());
    }
    let columns = head[2..].iter().map(|c| {
        let p: Vec<&str> = c.split(':').collect();
        if let [n, u, w] = p[..] { Ok((n, u, w)) } else { Err(format!("the column {c} is not Name:unit or kind:words")) }
    }).collect::<Result<Vec<_>, _>>()?;
    if let Some(c) = owners.iter().flatten().find(|o| !columns.iter().any(|c| c.0 == **o)) {
        return Err(format!("a source speaks of the column {c}, which is not there"));
    }
    let from = columns.iter().map(|c| owners.iter().position(|o| o.contains(&c.0)).unwrap_or(0)).collect();
    // `line` is a part of `text`
    let rest = &text[(line.as_ptr() as usize - text.as_ptr() as usize + line.len()).min(text.len())..];
    Ok((Sheet { edition, sources, columns, from, rows: vec![], times: HashMap::new() }, rest))
}
/// Read the rows under a head.
pub fn rows<'a>(s: &mut Sheet<'a>, text: &'a str) -> Result<(), String> {
    let width = s.columns.len() + 2;
    let mut keys = HashSet::new();
    for l in text.lines().filter(|l| !l.is_empty()) {
        let mut r: Vec<&str> = l.split('\t').collect();
        let key = r[0];
        if r.len() != width {
            return Err(format!("the row {} has {} fields instead of {width}", r[0], r.len()));
        }
        if !keys.insert(r[0]) {
            return Err(format!("the row {} is there twice", r[0]));
        }
        for (k, v) in r.iter_mut().enumerate().skip(2) {
            if let Some((a, t)) = v.split_once('@') {
                if a.is_empty() || t.is_empty() {
                    return Err(format!("the row {key} has {v} where a figure and its time belong"));
                }
                s.times.insert((s.rows.len(), k - 2), t);
                *v = a;
            }
        }
        s.rows.push(r);
    }
    Ok(())
}
/// Under which names, written as [`fold`] writes them, a row is found: its key and its other names.
pub fn names<'a>(r: &'a [&'a str]) -> impl Iterator<Item = String> + 'a {
    std::iter::once(r[0]).chain(r[1].split('|')).filter(|n| !n.is_empty()).map(fold)
}
/// Larger tables than this go into the program in the compact form.
pub const PLAIN: usize = 50_000;
/// "quod-data 4", a line, the length of the whole text, of its head and of the marks; the head as it is, the marks, and the
/// rest of the text compressed.
const MARK: &[u8] = b"quod-data 4\n";
/// Tables packed before December 2026 have four bits for a name, and are read as well.
const OLD: &[u8] = b"quod-data 2\n";
/// A packed table before it is unpacked. The head says which functions there are; the marks say which names are not in it.
/// So a program with a hundred tables reads the one that a question is about.
#[derive(Clone, Copy)]
pub struct Packed<'a> {
    pub head: &'a str,
    marks: &'a [u8],
    /// How many of the marks belong to a name.
    bits: fn(&str) -> usize,
    rest: &'a [u8],
    size: usize,
    /// Where the rows are if they are not in `rest`.
    pack: Option<&'static quod_area::Pack>,
}
/// The places of a name among `n` bits: `k` of them from one number. All in 64 bits, because the marks are made on a computer and
/// read in a browser, where `usize` has 32.
fn places(name: &str, n: usize, k: usize) -> impl Iterator<Item = usize> {
    let mut h = name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    (0..k).map(move |_| {
        h = (h ^ h >> 29).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        ((h >> 20) % n.max(1) as u64) as usize
    })
}
/// What tells most other words from these names. Two bytes a name: one other word in 400 looks like one of them.
pub fn marks(names: &[String]) -> Vec<u8> {
    marks_of(names, |_| 4)
}
fn marks_of(names: &[String], bits: fn(&str) -> usize) -> Vec<u8> {
    let mut marks = vec![0u8; 2 * names.len()];
    let n = 8 * marks.len();
    names.iter().flat_map(|w| places(w, n, bits(w))).for_each(|p| marks[p / 8] |= 1 << (p % 8));
    marks
}
/// False: this is none of the names. True: it may be one.
pub fn marked(marks: &[u8], name: &str) -> bool {
    marked_with(marks, name, 4)
}
fn marked_with(marks: &[u8], name: &str, k: usize) -> bool {
    !marks.is_empty() && places(name, 8 * marks.len(), k).all(|p| marks[p / 8] >> (p % 8) & 1 == 1)
}
/// With two bytes a name, eleven bits for each name tell the most: one other word in 2,000 looks like one. A question of ten
/// words is looked up in fifty pieces, and each mistake fetches a table for nothing. A key such as "Vertigo (1958 film)" is
/// looked up by programs and hardly ever typed. It gets five bits, which leaves room between the others: where four names in
/// ten are of this kind, one other word in 16,000 looks like a name.
fn bits(name: &str) -> usize {
    if name.ends_with(')') && name.contains(" (") { 5 } else { 11 }
}
/// Packs a table; the text has to be one that [`parse`] reads.
pub fn pack(text: &str) -> Result<Vec<u8>, String> {
    let s = parse(text)?;
    let head = text.len() - head(text)?.1.len();
    let all: Vec<String> = s.rows.iter().flat_map(|r| names(r)).collect();
    let marks = marks_of(&all, bits);
    let numbers = [text.len(), head, marks.len()].map(|n| (n as u32).to_le_bytes()).concat();
    Ok([MARK, &numbers, &text.as_bytes()[..head], &marks, &flate::deflate(&text.as_bytes()[head..])].concat())
}
impl<'a> Packed<'a> {
    pub fn new(b: &'a [u8]) -> Result<Packed<'a>, String> {
        let p = Packed::begun(b)?;
        // What a file says about its own size is not believed before it is seen
        if p.size > p.rest.len() * 1100 { Err("this table is larger than allowed".into()) } else { Ok(p) }
    }
    /// A table whose rows are fetched when somebody wants one.
    pub fn later(p: &'static quod_area::Pack) -> Result<Packed<'static>, String> {
        Ok(Packed { pack: Some(p), ..Packed::begun(p.head)? })
    }
    fn begun(b: &'a [u8]) -> Result<Packed<'a>, String> {
        let (b, bits) = b.strip_prefix(MARK).map(|r| (r, bits as fn(&str) -> usize)).or(b.strip_prefix(OLD).map(|r| (r, (|_| 4) as fn(&str) -> usize))).filter(|r| r.0.len() > 12).ok_or("this is no packed table")?;
        let n = |k: usize| u32::from_le_bytes([b[4 * k], b[4 * k + 1], b[4 * k + 2], b[4 * k + 3]]) as usize;
        let (size, head, marks) = (n(0), n(1), n(2));
        let (Some(h), Some(m), Some(rest)) = (b.get(12..12 + head), b.get(12 + head..12 + head + marks), b.get(12 + head + marks..)) else { return Err("a part of this table is missing".into()) };
        if size > 1 << 28 || size < head {
            return Err("this table is larger than allowed".into());
        }
        Ok(Packed { head: std::str::from_utf8(h).map_err(|_| "this table is no text")?, marks: m, bits, rest, size: size - head, pack: None })
    }
    /// False: no row has this name. True: one may have it.
    pub fn may_have(&self, name: &str) -> bool {
        marked_with(self.marks, name, (self.bits)(name))
    }
    /// The text of the rows.
    pub fn rows(&self) -> Result<String, String> {
        if let Some(p) = self.pack {
            return Packed::new(p.bytes())?.rows();
        }
        let t = flate::inflate(self.rest, self.size)?;
        if t.len() != self.size {
            return Err("a part of this table is missing".into());
        }
        String::from_utf8(t).map_err(|_| "this table is no text".into())
    }
}
pub fn unpack(b: &[u8]) -> Result<String, String> {
    let p = Packed::new(b)?;
    Ok(p.head.to_string() + &p.rows()?)
}
#[cfg(test)]
mod tests {
    use super::*;
    /// A table that was packed with four bits for a name is still found by its names.
    #[test]
    fn an_older_file() {
        let names: Vec<String> = (0..500).map(|k| format!("name {k}")).collect();
        let marks = marks(&names);
        let old = [OLD, &[0u32, 0, marks.len() as u32].map(u32::to_le_bytes).concat(), &marks].concat();
        let p = Packed::new(&old).unwrap();
        assert!(names.iter().all(|n| p.may_have(n)) && !p.may_have("something else"));
        assert_eq!(quod_area::pack::head(&old), old.len());
    }
}
