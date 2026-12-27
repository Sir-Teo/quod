//! What shows, without opening the area, that a kind cannot read a text.
//!
//! A text that no phrase takes goes to every kind that reads by itself. There are dozens of them, and a food, a chord and a
//! river have to be looked up to know that "integrate x^2" is none of them: that takes time, and the page would load all their
//! tables before it can answer anything. So a kind says what its texts have, `only` and `names`, and the index of the program
//! keeps that. A text with a sign may still be refused by the reader; a text without one is not given to it.
use crate::fold;

/// Signs of which one has to be there, `db|decibel`. `a&b` are pieces that all have to be there, in any order, and one that
/// stands twice in the sign has to be there twice. `~` is a digit, `^` a capital letter, `?` a digit or a letter from a to f; capitals
/// count where a sign has them, and a tab stands for the signs `&`, `^` and `|` themselves. A sign that ends in `&` needs one of
/// the names as well.
fn has(signs: &str, raw: &str, low: &str, named: impl Fn() -> bool) -> bool {
    let whole = |sign: &str| [raw, low].iter().any(|t| sign.split('&').all(|p| p.is_empty() || often(t, p) >= sign.split('&').filter(|q| *q == p).count()));
    signs.split('|').any(|s| !s.is_empty() && whole(s) && (!s.ends_with('&') || named())) || !signs.split('|').any(|s| s.ends_with('&')) && named()
}
/// How often the piece is there.
fn often(t: &str, piece: &str) -> usize {
    let (t, piece, mut k, mut n) = (t.as_bytes(), piece.as_bytes(), 0, 0);
    while k + piece.len() <= t.len() {
        let here = piece.iter().zip(&t[k..]).all(|(p, b)| match p { b'~' => b.is_ascii_digit(), b'^' => b.is_ascii_uppercase(), b'\t' => matches!(b, b'&' | b'^' | b'|'), b'?' => matches!(b, b'0'..=b'9' | b'a'..=b'f'), p => p == b });
        n += here as usize;
        k += if here { piece.len() } else { 1 };
    }
    n
}
/// One form for a word in all its endings, the same for "berry" and "berries", "leaf" and "leaves", "glass" and "glasses", and
/// another for "code" than for "cod". It need not be a word.
fn root(w: &str) -> String {
    let whole = w.len() < 4 || ["ss", "us", "is"].iter().any(|e| w.ends_with(e));
    let w = if whole { w } else { w.strip_suffix('s').unwrap_or(w) };
    let (t, e) = match w.strip_suffix('e') { Some(t) if t.len() > 1 => (t, true), _ => (w, false) };
    let (a, last) = t.split_at(t.char_indices().last().map_or(0, |c| c.0));
    match last {
        "y" if !e && !a.is_empty() => format!("{a}i"),
        "f" => format!("{a}v"),
        "s" | "x" | "z" | "h" | "o" | "i" | "v" => t.into(),
        _ => w.into(),
    }
}
fn words(t: &str) -> Vec<String> {
    fold(t).replace(['\'', '\u{2019}', '`'], "").split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}
/// Every sum has numbers. In a name they count together with what stands beside them, unless nearly nothing does.
fn figures(w: &str) -> bool {
    w.bytes().all(|b| b.is_ascii_digit())
}
/// A word as the index has it. Now and then two have the same number, and a reader is asked in vain.
fn number(w: &str) -> usize {
    w.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) as usize >> 11
}
/// Neighbours as one: "sky blue" is "skyblue" as well, but "3 i" is not "3i".
fn joined(w: &[&str]) -> usize {
    let digit = w.iter().any(|w| w.contains(|c: char| c.is_ascii_digit()));
    number(&if digit { w.join(" ") } else { root(&w.concat()) })
}
/// A name of several words is known by another one, if it has one.
const COMMON: &[&str] = &["area", "base", "between", "body", "brazil", "capital", "change", "class", "code", "common", "days", "degree", "degrees", "distance", "energy", "equal", "factor", "five", "four", "from", "golden", "great", "half", "height", "high", "hour", "hundred", "large", "length", "level", "light", "line", "long", "mass", "measure", "mean", "mile", "minute", "mixed", "month", "norway", "number", "order", "part", "percent", "point", "pound", "power", "present", "price", "quarter", "quarters", "rate", "ratio", "round", "second", "series", "short", "side", "simple", "small", "speed", "split", "square", "standard", "state", "table", "term", "test", "that", "three", "time", "unit", "value", "volume", "water", "weight", "what", "whole", "with", "word", "world", "year"];
/// Words of which every text with one of these names has one: that of a name of one word, and of a longer one its longest,
/// unless the text would be known by another of its words already. If all are short, as in "M 31", or occur in half of all
/// questions, as in "table salt", the first two as one.
pub fn keys(names: &[String]) -> Vec<usize> {
    let mut all: Vec<Vec<String>> = names.iter().map(|n| words(n)).filter(|w| !w.is_empty()).collect();
    all.sort_by_key(|w| w.len());
    let mut v = std::collections::BTreeSet::new();
    for mut w in all {
        if w.len() > 1 && w[1].len() > 3 && ["the", "a", "an"].contains(&w[0].as_str()) { w.remove(0); }
        let rare = |w: &&String| w.chars().count() > 3 && !figures(w) && !COMMON.contains(&w.as_str());
        if w.len() > 1 && w.iter().any(|w| rare(&w) && v.contains(&number(&root(w)))) { continue }
        v.insert(match w.iter().rev().filter(rare).max_by_key(|w| w.chars().count()) {
            Some(w) => number(&root(w)),
            None if w.len() > 1 => joined(&[&w[0], &w[1]]),
            None => number(&root(&w[0])),
        });
    }
    v.into_iter().collect()
}
/// Every word of a text, letters and digits that stand together also apart, "u235", "2eggs", and neighbours as one, "M 31" and
/// in a short text "light sky blue". One letter is a name only before a number, "L 363", or where nearly nothing else is there.
pub fn heads(t: &str) -> Vec<usize> {
    let all = words(t);
    let mut v = vec![];
    // Not over a sign of a sum: "3 m + 20 cm" has no M 20. A slash stands in names, "C/2024"
    for p in t.split(['+', '*', '^', '=', '(', ')', ',', ';', ':', '<', '>']).map(words) {
        let p: Vec<&str> = p.iter().map(|w| w.as_str()).collect();
        for n in 2..=if all.len() < 5 { 3 } else { 2 } { v.extend(p.windows(n).map(joined)) }
    }
    let digit = |w: &str| w.starts_with(|c: char| c.is_ascii_digit());
    for (k, w) in all.iter().enumerate() {
        let next = all.get(k + 1).is_some_and(|w| digit(w));
        if all.len() < 3 || !figures(w) && (w.chars().count() > 1 || next) { v.push(number(&root(w))) }
        // "emus" are more than one, "octopus" is not
        if w.len() > 3 { v.extend(w.strip_suffix('s').filter(|t| t.ends_with(['s', 'u', 'i'])).map(|t| number(&root(t)))) }
        let mut parts: Vec<String> = vec![];
        for c in w.chars() { match parts.last_mut() { Some(p) if p.ends_with(|b: char| b.is_ascii_digit()) == c.is_ascii_digit() => p.push(c), _ => parts.push(c.into()) } }
        if parts.len() > 1 {
            v.extend(parts.iter().filter(|p| !figures(p)).map(|p| number(&root(p))));
            v.extend(parts.windows(2).map(|p| joined(&[&p[0], &p[1]])));
        }
    }
    v
}
/// May a kind with these signs, and with names if `named` finds one of these words, read this text?
pub fn may(signs: &str, raw: &str, named: impl Fn(usize) -> bool) -> bool {
    has(signs, raw, &fold(raw), || heads(raw).into_iter().any(&named))
}

#[test]
fn a_text_shows_what_it_may_be() {
    let names = keys(&["egg", "strawberries", "loaf of bread", "bread and butter", "McDonald's fries"].map(String::from));
    assert_eq!(names.len(), 4);
    let is = |signs: &str, t: &str| may(signs, t, |w| names.contains(&w));
    for t in ["2 Eggs", "a strawberry", "bread", "3eggs", "mcdonalds"] { assert!(is("", t), "{t}") }
    let short = keys(&["M 31", "the who", "ISS", "bee", "table salt", "L", "bass", "Ngc 6523", "777", "rose", "4P", "cod", "octopus", "emu"].map(String::from));
    for (t, yes) in [("m31", true), ("where is M-31", true), ("31 m", false), ("3 m + 31 cm", false), ("table salt", true), ("table of 7", false), ("log base 2", false), ("basses", true), ("6523", false), ("the 777", true), ("777 of 1000", false), ("roses", true), ("ro", false), ("4p", true), ("between 4 p", false), ("code", false), ("octopuses", true), ("emus", true), ("NGC6523", true), ("the who", true), ("how is it", false), ("near L 363", true), ("L and M", false), ("iss", true), ("is it", false), ("bees", true)] {
        assert_eq!(may("", t, |w| short.contains(&w)), yes, "{t}")
    }
    assert!(may("", "Light Sky Blue", |w| keys(&["lightskyblue".into()]).contains(&w)) && is("??????", "facade") && !is("??????", "cafe"));
    for t in ["integrate x^2", "", "\u{e9}\u{e9}"] { assert!(!is("", t), "{t}") }
    assert!(is("db|decibel", "3 dB") && is("a&b", "xaxb") && is("a&b", "b a") && !is("-&-", "a-b") && is("-&-", "a-b-c") && is("u+|~~:~~", "at 12:30") && !is("~~~", "12"));
    assert!(is("~&", "2 eggs") && !is("~&", "eggs") && !is("~&", "2 apples") && is("X|V", "XIV") && !is("X|V", "xiv") && is("^^", "TX") && !is("^^", "Tx"));
    assert!(is("\t", "p & q") && is("\t", "p^q") && is("\t", "p|q") && !is("\t", "p and q"));
}
