//! The table of works. The language reads it as a table of facts, for titles that say enough by themselves; everything asked
//! with a word such as "directed" or "wrote" looks here, so that all works of the same title are found and named.
use quod_area::{flate, fold, pack, say, Cx, No, Pack, R};
use quod_expr::{Expr, Source};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

pub static WORKS: Pack = pack!("works.pack");

/// One row, in the order of the columns.
pub struct Work {
    pub key: &'static str,
    pub kind: &'static str,
    pub by: &'static str,
    pub start: &'static str,
    pub end: &'static str,
    pub long: &'static str,
    pub cast: &'static str,
    pub wrote: &'static str,
    pub music: &'static str,
    pub country: &'static str,
    pub tongue: &'static str,
    pub genre: &'static str,
    pub size: &'static str,
    pub of: &'static str,
    pub place: &'static str,
    pub origin: &'static str,
    pub prizes: &'static str,
    pub oscars: &'static str,
    pub also: &'static str,
}
impl Work {
    pub fn title(&self) -> &'static str {
        self.key.rsplit_once(" (").map_or(self.key, |x| x.0)
    }
    pub fn year(&self) -> Option<i64> {
        year(self.start)
    }
    /// The year alone where there is one, "1590s" where nobody knows it better, and nothing where two years are named.
    pub fn when(&self) -> Option<&'static str> {
        let s = self.start;
        let bc = s.ends_with(" BC");
        let y = s.trim_end_matches(" BC").rsplit(' ').next()?;
        (!s.contains(" and ") && !s.contains(" or ") && y.starts_with(|c: char| c.is_ascii_digit())).then(|| if bc { &s[s.len() - y.len() - 3..] } else { y })
    }
    /// "Hamlet, 1948 film"
    pub fn name(&self) -> String {
        match self.when() { Some(y) => format!("{}, {y} {}", self.title(), self.kind), None => format!("{}, {}", self.title(), self.kind) }
    }
    pub fn sort(&self) -> Sort {
        match self.kind {
            k if k.ends_with("film") => Sort::Film,
            "television series" | "animated series" | "miniseries" => Sort::Series,
            "album" | "soundtrack album" | "song" => Sort::Song,
            "opera" | "operetta" | "ballet" | "musical" | "symphony" | "concerto" | "sonata" | "choral work" | "composition" | "national anthem" => Sort::Music,
            "painting" | "fresco" | "sculpture" | "print" | "drawing" | "photograph" | "textile" | "mosaic" => Sort::Art,
            "character" => Sort::Character,
            _ => Sort::Book,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sort { Film, Series, Book, Song, Music, Art, Character }
/// The first year in a date, before Christ below 0: "9 May 1958", "about 1503", "between 1503 and 1506", "2100s BC".
pub fn year(t: &str) -> Option<i64> {
    let y = t.split(|c: char| !c.is_ascii_digit()).filter(|w| w.len() > 2).find_map(|w| w.parse::<i64>().ok())?;
    Some(if t.ends_with("BC") { -y } else { y })
}
/// The rows, the best known first: three lengths, the head, the marks, and the rest compressed (crates/quod-data).
pub fn all() -> &'static [Work] {
    static ALL: OnceLock<Vec<Work>> = OnceLock::new();
    ALL.get_or_init(|| {
        let b = WORKS.bytes();
        let n = |k: usize| u32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]) as usize;
        let (long, head, marks) = (n(12), n(16), n(20));
        let text = flate::inflate(&b[24 + head + marks..], long - head).ok().and_then(|t| String::from_utf8(t).ok()).unwrap_or_default();
        String::leak(text).lines().filter_map(|l| match l.split('\t').collect::<Vec<&'static str>>()[..] {
            [key, _, kind, by, start, end, long, cast, wrote, music, country, tongue, genre, size, of, place, origin, prizes, oscars, also] => Some(Work { key, kind, by, start, end, long, cast, wrote, music, country, tongue, genre, size, of, place, origin, prizes, oscars, also }),
            _ => None,
        }).collect()
    })
}
/// Words only, without accents, signs and an article at the beginning: "The Good, the Bad & the Ugly" and "good the bad and
/// the ugly" are the same title.
pub fn plain(t: &str) -> String {
    let t = fold(t).replace('&', " and ").replace(['\'', '’', '.'], "");
    let v: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let v = if v.len() > 1 && matches!(v[0], "the" | "a" | "an") { &v[1..] } else { &v[..] };
    v.join(" ")
}
/// Which rows have a title of their own, and which are called so as well, such as 1984 for Nineteen Eighty-Four.
fn titles() -> &'static [HashMap<String, Vec<usize>>; 2] {
    static BY: OnceLock<[HashMap<String, Vec<usize>>; 2]> = OnceLock::new();
    BY.get_or_init(|| {
        let mut m = [HashMap::<String, Vec<usize>>::new(), HashMap::new()];
        for (k, w) in all().iter().enumerate() {
            m[0].entry(plain(w.title())).or_default().push(k);
            for a in w.also.split('|').filter(|a| !a.is_empty()) {
                let v = m[1].entry(plain(a)).or_default();
                if !v.contains(&k) { v.push(k) }
            }
        }
        m
    })
}
/// The rows with a title, the best known first. Another name counts where the work is better known than all that have it as
/// their title.
fn rows(t: &str) -> Vec<usize> {
    let of = |k: usize| titles()[k].get(t).cloned().unwrap_or_default();
    let (own, also) = (of(0), of(1));
    let first = own.first().copied().unwrap_or(usize::MAX);
    let mut v: Vec<usize> = also.into_iter().filter(|k| *k < first).chain(own).collect();
    v.dedup();
    v
}
/// Words beside a title that say what sort of work is meant.
pub const SORTS: [(&str, Sort); 28] = [
    ("film", Sort::Film), ("movie", Sort::Film), ("films", Sort::Film), ("movies", Sort::Film), ("book", Sort::Book), ("novel", Sort::Book), ("play", Sort::Book), ("poem", Sort::Book), ("tragedy", Sort::Book), ("epic", Sort::Book), ("comic", Sort::Book), ("story", Sort::Book), ("song", Sort::Song), ("album", Sort::Song), ("single", Sort::Song), ("record", Sort::Song),
    ("opera", Sort::Music), ("ballet", Sort::Music), ("musical", Sort::Music), ("anthem", Sort::Music), ("symphony", Sort::Music), ("painting", Sort::Art), ("sculpture", Sort::Art), ("statue", Sort::Art), ("series", Sort::Series), ("show", Sort::Series), ("sitcom", Sort::Series), ("character", Sort::Character),
];
/// The works that a title can mean: all of them if there are several, or those of the sort or the year that is said with it.
/// Empty if there is none.
pub fn find(t: &str) -> Vec<&'static Work> {
    let rows = |t: &str| rows(t).into_iter().map(|k| &all()[k]).collect::<Vec<_>>();
    let mut left = plain(t);
    let mut found = rows(&left);
    let (mut sort, mut when) = (None, None);
    while found.is_empty() {
        let last = left.rsplit(' ').next().unwrap_or("").to_string();
        let first = left.split(' ').next().unwrap_or("").to_string();
        let of = |w: &str| SORTS.iter().find(|s| s.0 == w).map(|s| s.1);
        if let Some(s) = of(&last) { sort = Some((s, last.clone())); left = left[..left.len() - last.len()].trim_end().into() }
        else if let Some(y) = last.parse::<i64>().ok().filter(|y| (1000..2100).contains(y)) { when = Some(y); left = left[..left.len() - last.len()].trim_end().into() }
        else if let Some(s) = of(&first) { sort = Some((s, first.clone())); left = left[first.len()..].trim_start().into() }
        else if matches!(last.as_str(), "the" | "tv" | "original" | "animated" | "disney") { left = left[..left.len() - last.len()].trim_end().into() }
        else if matches!(first.as_str(), "the" | "tv") { left = left[first.len()..].trim_start().into() }
        else { return vec![] }
        if left.is_empty() { return vec![] }
        found = rows(&plain(&left));
    }
    if let Some((s, word)) = sort {
        found.retain(|w| w.sort() == s || s == Sort::Song && w.sort() == Sort::Music || s == Sort::Music && w.sort() == Sort::Song);
        // A song is no album, a play is no novel
        if found.iter().any(|w| w.kind == word) { found.retain(|w| w.kind == word) }
    }
    if let Some(y) = when { found.retain(|w| w.year().is_some_and(|x| (x - y).abs() < 2)) }
    found
}
fn far(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut before = i;
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let new = (before + usize::from(x != y)).min(row[j] + 1).min(row[j + 1] + 1);
            before = std::mem::replace(&mut row[j + 1], new);
        }
    }
    row[b.len()]
}
/// The works of a title, or a refusal that names what is spelled nearly like it.
pub fn works(cx: &mut Cx, e: &Expr) -> R<Vec<&'static Work>> {
    let t = e.as_str().or_else(|| e.args_of("Entity").and_then(|a| a.get(1)?.as_str())).unwrap_or("");
    if let Some(w) = all().iter().find(|w| w.key == t).filter(|w| w.key != w.title()) { return Ok(vec![w]) }
    let v = find(t);
    if !v.is_empty() { return Ok(v) }
    let want = plain(t);
    cx.spend(all().len() as u64)?;
    let near = all().iter().filter(|_| want.len() > 4).map(|w| (far(&want, &plain(w.title())), w)).filter(|(d, _)| *d <= 1 + want.len() / 8).min_by_key(|(d, _)| *d);
    match near {
        Some((_, w)) => cx.refuse(No::Input, say!("{title} is not among the {n} works here. Did you mean {near}?", title = t, n = all().len() as i64, near = w.title())),
        None => cx.refuse(No::Input, say!("{title} is not among the {n} works here, which are the best known films, books, songs, paintings and characters", title = t, n = all().len() as i64)),
    }
}
pub fn cite(cx: &mut Cx) {
    let mut s = Source::new("Wikidata, works chosen by the number of languages with an article, December 2026", "");
    (s.licence, s.retrieved) = ("CC0 1.0".into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}
pub fn rule(a: impl Into<String>, b: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(a.into()), b])
}
pub fn list(v: impl IntoIterator<Item = Expr>) -> Expr {
    Expr::list(v.into_iter().collect())
}
/// Three bytes that stand for a title.
fn sum(t: &str) -> [u8; 3] {
    let h = t.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)).to_be_bytes();
    [h[0] ^ h[3], h[1], h[2]]
}
/// The sums of all titles that more than one work has, in order. Without them the page would fetch the table for every
/// question of several words. The test below makes the file.
const SHARED: &[u8] = include_bytes!("shared.bin");
/// Whether more than one work has this title, or one of them came out in the year that stands behind it.
pub fn shared(t: &str) -> bool {
    let p = plain(t);
    let may = |t: &str| SHARED.as_chunks().0.binary_search(&sum(t)).is_ok();
    if let Some((name, year)) = p.rsplit_once(' ').filter(|x| x.1.len() == 4 && x.1.bytes().all(|b| b.is_ascii_digit())) {
        if may(name) && rows(name).iter().any(|k| all()[*k].when() == Some(year)) { return true }
    }
    may(&p) && rows(&p).len() > 1
}
#[cfg(test)]
mod tests {
    use super::*;
    /// With MARK=1 it writes the file, after the works were made anew.
    #[test]
    fn shared_titles_are_marked() {
        let mut v: Vec<[u8; 3]> = titles().iter().flat_map(|m| m.keys()).filter(|t| rows(t).len() > 1).map(|t| sum(t)).collect();
        v.sort();
        v.dedup();
        if std::env::var("MARK").is_ok() { std::fs::write("src/shared.bin", v.concat()).unwrap() }
        assert!(v.concat() == SHARED, "run MARK=1 cargo test -p area-arts, and then once more without it");
    }
}
