//! How words are said: rhymes, words that sound the same, syllables, and the signs of the phonetic alphabet.
use crate::data::{cite_sounds, list, said, sounds};
use crate::dict::{refuse_unknown, row, word};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

const VOWELS: [[&str; 2]; 15] = [["\u{251}", "\u{251}"], ["\u{e6}", "\u{e6}"], ["\u{259}", "\u{28c}"], ["\u{254}", "\u{254}"], ["a\u{28a}", "a\u{28a}"], ["a\u{26a}", "a\u{26a}"], ["\u{25b}", "\u{25b}"], ["\u{25a}", "\u{25d}"], ["e\u{26a}", "e\u{26a}"], ["\u{26a}", "\u{26a}"], ["i", "i"], ["o\u{28a}", "o\u{28a}"], ["\u{254}\u{26a}", "\u{254}\u{26a}"], ["\u{28a}", "\u{28a}"], ["u", "u"]];
const CONSONANTS: [&str; 24] = ["b", "t\u{283}", "d", "\u{f0}", "f", "\u{261}", "h", "d\u{292}", "k", "l", "m", "n", "\u{14b}", "p", "\u{279}", "s", "\u{283}", "t", "\u{3b8}", "v", "w", "j", "z", "\u{292}"];

/// The vowel and its stress: 0 none, 1 the main one, 2 a lighter one.
fn vowel(c: u8) -> Option<(usize, u8)> {
    (b'0'..b'0' + 45).contains(&c).then(|| ((c - b'0') as usize / 3, (c - b'0') % 3))
}
fn syllables(s: &str) -> usize {
    s.bytes().filter(|c| vowel(*c).is_some()).count()
}
/// From the last vowel with the main stress on: what has to be the same in a rhyme.
fn tail(s: &str) -> Option<(usize, &str)> {
    let at = |n: u8| s.bytes().rposition(|c| vowel(c).is_some_and(|v| v.1 == n));
    let k = at(1).or(at(2)).or(at(0))?;
    Some((k, &s[k..]))
}
fn known(cx: &Cx, e: &Expr) -> R<(String, Vec<&'static str>)> {
    let w = word(cx, e)?.to_lowercase();
    let v = said(cx, &w)?;
    if !v.is_empty() { return Ok((w, v)) }
    if list(cx)?.find(&w).is_some() || w.contains(' ') { return cx.refuse(No::Unsupported, say!("The pronouncing dictionary does not have {w}. It takes one word at a time", w = Expr::str(w))) }
    refuse_unknown(cx, &w)
}
/// Words that pass a test on their sounds, common ones first, without those that can offend.
fn those(cx: &Cx, w: &str, test: impl Fn(&str) -> bool) -> R<Vec<(u8, &'static str)>> {
    let l = list(cx)?;
    cx.spend(20_000_000)?;
    let mut v: Vec<(u8, &str)> = sounds(cx)?.iter().filter(|x| x.0 != w && x.1.split(' ').any(&test)).filter_map(|x| l.find(x.0).filter(|e| !e.rude).map(|e| (e.rank, x.0))).collect();
    v.sort();
    Ok(v)
}
pub fn rhymes(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, ways) = known(cx, &a[0])?;
    let first = ways[0];
    let Some((k, end)) = tail(first) else { return cx.refuse(No::Undefined, say!("{w} is said without a vowel", w = Expr::str(w))) };
    // The sound in front has to differ: night does not rhyme with knight
    let front = |s: &str, k: usize| k.checked_sub(1).map(|j| s.as_bytes()[j]);
    let own = front(first, k);
    let v = those(cx, &w, |s| tail(s).is_some_and(|(j, t)| t == end && front(s, j) != own))?;
    cite_sounds(cx);
    // Words of the same length first: station for nation, before administration
    let own = syllables(first);
    let mut long: Vec<_> = v.iter().map(|x| Ok((x.0 > 5, said(cx, x.1)?.first().map_or(0, |s| syllables(s)) != own, x.0, x.1))).collect::<R<_>>()?;
    long.sort();
    if v.is_empty() {
        cx.note("A rhyme has the same sounds from the last stressed vowel on");
        return Ok(Out::Done(Expr::str(format!("no word in the pronouncing dictionary rhymes with {w}"))));
    }
    let n = v.len();
    if n > 40 { cx.note(say!("{n} words in the dictionary rhyme with it, and the 40 most common are shown", n = Expr::from(n as i64))) }
    let (own, others): (String, Vec<String>) = (ipa(first), ways[1..].iter().filter(|s| tail(s).map(|t| t.1) != Some(end)).map(|s| ipa(s)).collect());
    if !others.is_empty() { cx.note(say!("These rhyme with {w} said {own}. It is also said {others}, which has other rhymes", w = Expr::str(w.as_str()), own = Expr::str(own), others = Expr::str(others.join(" or ")))) }
    cx.note("As it is said in North America: the same sounds from the last stressed vowel on");
    Ok(Out::Done(row(&long.iter().take(40).map(|x| x.3).collect::<Vec<_>>())))
}
pub fn rhyme(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, ways), (y, others)) = (known(cx, &a[0])?, known(cx, &a[1])?);
    cite_sounds(cx);
    cx.note("As it is said in North America: the same sounds from the last stressed vowel on, and another sound in front of it");
    if ways.iter().any(|s| others.contains(s)) { cx.note(say!("{x} and {y} sound the same all through", x = Expr::str(x), y = Expr::str(y))) }
    let front = |s: &str, k: usize| k.checked_sub(1).map(|j| s.as_bytes()[j]);
    let pair = |s: &str, t: &str| tail(s).zip(tail(t)).is_some_and(|((j, a), (k, b))| a == b && front(s, j) != front(t, k));
    Ok(Out::Done(Expr::bool(ways.iter().any(|s| others.iter().any(|t| pair(s, t))))))
}
pub fn homophones(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, ways) = known(cx, &a[0])?;
    let v = those(cx, &w, |s| s == ways[0])?;
    cite_sounds(cx);
    cx.note("As it is said in North America");
    if v.is_empty() { return Ok(Out::Done(Expr::str(format!("no other word in the pronouncing dictionary sounds like {w}")))) }
    Ok(Out::Done(row(&v.iter().map(|x| x.1).collect::<Vec<_>>())))
}
/// The consonants that an English syllable can begin with, in the signs of the table.
fn begins(s: &[u8]) -> bool {
    let name: String = s.iter().map(|c| CONSONANTS.get(c.wrapping_sub(b'a') as usize).copied().unwrap_or("?")).collect();
    match s.len() { 0 => true, 1 => name != "\u{14b}", _ => ["pl", "bl", "kl", "\u{261}l", "fl", "sl", "p\u{279}", "b\u{279}", "t\u{279}", "d\u{279}", "k\u{279}", "\u{261}\u{279}", "f\u{279}", "\u{3b8}\u{279}", "\u{283}\u{279}", "tw", "dw", "kw", "\u{261}w", "sw", "\u{3b8}w", "hw", "sp", "st", "sk", "sm", "sn", "sf", "pj", "bj", "kj", "\u{261}j", "fj", "vj", "hj", "mj", "nj", "spl", "sp\u{279}", "st\u{279}", "sk\u{279}", "skw", "skj", "spj"].contains(&&name[..]) }
}
/// `/ˈhæpi/`: with the stress in front of its syllable.
fn ipa(s: &str) -> String {
    let b = s.as_bytes();
    let mut at = vec![];
    let mut last = None;
    for (k, c) in b.iter().enumerate() {
        let Some((_, stress)) = vowel(*c) else { continue };
        let from = last.map_or(0, |j: usize| (j + 1..=k).find(|m| begins(&b[*m..k])).unwrap_or(k));
        if stress > 0 && syllables(s) > 1 { at.push((from, stress)) }
        last = Some(k);
    }
    let mut out = String::from("/");
    for (k, c) in b.iter().enumerate() {
        if let Some(x) = at.iter().find(|x| x.0 == k) { out.push(if x.1 == 1 { '\u{2c8}' } else { '\u{2cc}' }) }
        out += match vowel(*c) { Some((v, s)) => VOWELS[v][(s > 0) as usize], None => CONSONANTS.get(c.wrapping_sub(b'a') as usize).copied().unwrap_or("") };
    }
    out + "/"
}
pub fn pronunciation(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, ways) = known(cx, &a[0])?;
    cite_sounds(cx);
    cx.note("As it is said in North America, in the International Phonetic Alphabet; \u{2c8} stands in front of the stressed syllable");
    let mut v: Vec<String> = vec![];
    for w in ways.iter().map(|s| ipa(s)) { if !v.contains(&w) { v.push(w) } }
    Ok(Out::Done(Expr::str(v.join(" or "))))
}
/// An hour and a university: what counts is the first sound, and not the first letter.
pub fn article(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, v) = known(cx, &a[0])?;
    cite_sounds(cx);
    let an = |s: &str| s.bytes().next().is_some_and(|c| vowel(c).is_some());
    let own = an(v[0]);
    let name = |an: bool| if an { "an" } else { "a" };
    cx.note(say!("Said {s} in North America. “An” stands before a vowel that is heard, “a” before every other sound", s = Expr::str(ipa(v.iter().find(|s| an(s) == own).unwrap_or(&v[0])))));
    if v.iter().any(|s| an(s) != own) { cx.note(say!("Whoever says it {s} writes {other}", s = Expr::str(ipa(v.iter().find(|s| an(s) != own).unwrap_or(&v[0]))), other = Expr::str(format!("{} {w}", name(!own))))) }
    Ok(Out::Done(Expr::str(format!("{} {w}", name(own)))))
}
/// A word or a sentence, with or without quotes.
pub fn read_spoken(t: &str) -> Option<Expr> {
    Some(Expr::str(t.trim().trim_matches(['"', '\u{201c}', '\u{201d}']).trim().replace('\u{2019}', "'"))).filter(is_spoken)
}
pub fn is_spoken(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.len() < 2000 && t.contains(char::is_alphabetic) && t.chars().all(|c| c.is_alphabetic() || c.is_whitespace() || "'-.,;:!?()\"\u{2014}".contains(c)))
}
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(text) = a[0].as_str().filter(|_| is_spoken(&a[0])) else { return cx.refuse(No::Input, "This needs words that are written out in letters") };
    let low = text.to_lowercase();
    let words: Vec<&str> = low.split(|c: char| c.is_whitespace() || c == '\u{2014}').map(|w| w.trim_matches(|c: char| !c.is_alphabetic())).filter(|w| !w.is_empty()).collect();
    let (mut n, mut unknown) = (0, vec![]);
    for w in &words {
        match said(cx, w)?.first() {
            Some(s) => n += syllables(s) as i64,
            None => {
                unknown.push(*w);
                n += cx.value(&Expr::call("SyllableCount", vec![Expr::str(*w)]))?.as_i64().unwrap_or(0);
            }
        }
    }
    if unknown.len() < words.len() { cite_sounds(cx) }
    if !unknown.is_empty() { cx.note(say!("The pronouncing dictionary does not have {u}, so that was counted by the spelling", u = Expr::str(unknown.join(", ")))) }
    if let ([w], []) = (&words[..], &unknown[..]) {
        let v = said(cx, w)?;
        if let Some(m) = v.iter().map(|s| syllables(s) as i64).find(|m| *m != n) { cx.note(say!("Some say it with {m}", m = Expr::from(m))) }
        cx.note(say!("Said {s} in North America", s = Expr::str(ipa(v[0]))));
        // Three groups of vowels are written in chocolate, not counting the e at its end, and two are said
        let written = w.trim_end_matches('e').split(|c| !"aeiouy".contains(c)).filter(|p| !p.is_empty()).count() as i64;
        if v.len() == 1 && written == n + 1 && n > 1 && !w.ends_with("ed") && !w.ends_with("es") { cx.note("Slow and careful speech can have one more") }
    }
    Ok(Out::Done(Expr::from(n)))
}
