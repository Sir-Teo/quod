//! Passwords and how many there are, and the old ciphers, which are for learning and hide nothing today.
use crate::{list, rule};
use quod_area::{Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Int;

// ---------- passwords ----------

/// What a password is made of, with the number of different signs.
const SIGNS: &[(&str, i64)] = &[
    ("lowercase letters", 26), ("small letters", 26), ("lower case letters", 26), ("uppercase letters", 26), ("capital letters", 26), ("letters", 26), ("letter", 26), ("random letters", 26), ("mixed case letters", 52), ("mixed-case letters", 52), ("upper and lower case letters", 52), ("upper and lowercase letters", 52), ("uppercase and lowercase letters", 52), ("lowercase and uppercase letters", 52), ("small and capital letters", 52),
    ("digits", 10), ("digit", 10), ("numbers", 10), ("numerals", 10), ("hex digits", 16), ("letters and digits", 62), ("letters and numbers", 62), ("alphanumeric characters", 62), ("alphanumeric", 62), ("characters", 94), ("character", 94), ("printable characters", 94), ("signs", 94), ("symbols", 94), ("letters, digits and symbols", 94), ("letters, numbers and symbols", 94), ("letters digits and symbols", 94), ("letters numbers and symbols", 94), ("words", 7776), ("word", 7776), ("diceware words", 7776),
];
pub fn signs(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    let low = low.strip_prefix("random ").unwrap_or(&low);
    SIGNS.iter().find(|s| s.0 == low).map(|s| Expr::from(s.1))
}
pub fn is_signs(e: &Expr) -> bool {
    e.as_int().is_some_and(|n| *n >= Int::from(2))
}
pub fn said_signs(e: &Expr) -> String {
    match e.as_i64() { Some(26) => "letters of one size (26)".into(), Some(52) => "small and capital letters (52)".into(), Some(10) => "digits (10)".into(), Some(62) => "letters of both sizes and digits (62)".into(), Some(94) => "all signs of the keyboard (94)".into(), Some(7776) => "words of a list for dice (7776)".into(), _ => format!("{e} different signs") }
}
pub fn password(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[0].as_i64().filter(|k| (1..=1000).contains(k)) else { return cx.refuse(No::Input, "The length has to be from 1 to 1000") };
    let Some(n) = a[1].as_int().filter(|n| **n >= Int::from(2)) else { return cx.refuse(No::Input, "There have to be at least two different signs to choose from") };
    let all = n.pow(k as u64);
    let bits = k as f64 * n.to_f64().log2();
    // Half of all is the mean number of attempts
    let seconds = 2f64.powf((bits - 1.0 - 1e10f64.log2()).min(1000.0));
    let years = seconds / 31_557_600.0;
    let about = |x: f64, unit: &str| { let n = if x < 9.5 { format!("{}", x.round()) } else { crate::two_digits(x) }; format!("about {n} {unit}{}", if n == "1" { "" } else { "s" }) };
    let long = if seconds < 1.0 { "less than a second".into() } else if seconds < 90.0 { about(seconds, "second") } else if seconds < 5400.0 { about(seconds / 60.0, "minute") } else if seconds < 129_600.0 { about(seconds / 3600.0, "hour") } else if years < 1.0 { about(seconds / 86400.0, "day") } else if years < 10.0 { format!("some {years:.1} years") } else if years < 1e6 { format!("some {} years", crate::two_digits(years)) } else { "over a million years".to_string() };
    cx.note("The time is for half of the possibilities, which is the mean. 10^10 a second is one good computer against a password that was stored badly; against a website a few a second are possible, against a good store some thousands");
    cx.note("Only for a password that a machine or dice chose at random. One that a person thinks up is found much sooner, however long it is, and one that was used elsewhere at once");
    Ok(Out::Done(list(vec![rule("possibilities", Expr::int(all)), rule("bits", Expr::rat(quod_num::Rat::frac((bits * 10.0).round() as i64, 10))), rule("found after, with 10^10 attempts a second", Expr::str(&long))])))
}

// ---------- ciphers ----------

pub fn is_text(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.trim().is_empty())
}
/// The text as it was typed, with or without quotes.
pub fn coded(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = t.strip_prefix(['"', '“']).and_then(|t| t.strip_suffix(['"', '”'])).unwrap_or(t);
    (!t.is_empty() && !t.starts_with("for ")).then(|| Expr::str(t))
}
/// A text for a cipher: in quotes, or words without signs that belong to a formula.
pub fn text(t: &str) -> Option<Expr> {
    let t = t.trim();
    let inner = [('"', '"'), ('\u{201c}', '\u{201d}'), ('\'', '\'')].iter().find_map(|(a, b)| t.strip_prefix(*a)?.strip_suffix(*b));
    if let Some(q) = inner { return (!q.trim().is_empty()).then(|| Expr::str(q)) }
    let low = t.to_lowercase();
    let odd = ["how", "what", "why", "when", "who", "is", "a", "the", "code", "cipher", "encrypt", "decrypt", "encode", "decode", "with", "key", "in", "to", "for", "of", "table"].contains(&low.split(' ').next().unwrap_or(""));
    (t.chars().any(char::is_alphabetic) && t.chars().all(|c| c.is_alphanumeric() || " ,.!?'’-".contains(c)) && !odd).then(|| Expr::str(t))
}
/// A key word: letters only.
pub fn key(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['"', '\u{201c}', '\u{201d}', '\'']);
    (!t.is_empty() && t.len() <= 60 && t.chars().all(|c| c.is_ascii_alphabetic())).then(|| Expr::str(t))
}
pub fn is_key(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| key(t).is_some())
}
fn said_unsafe(cx: &mut Cx) {
    cx.note("For learning and puzzles only: anybody can break this cipher today");
}
fn done(cx: &mut Cx, t: String) -> R {
    said_unsafe(cx);
    Ok(Out::Done(Expr::str(&t)))
}
fn word(e: &Expr) -> &str {
    e.as_str().unwrap_or("")
}
/// Every letter from a to z through `f`, by its place from 0; everything else stays.
fn letters(t: &str, mut f: impl FnMut(i64) -> i64) -> String {
    t.chars().map(|c| {
        let base = if c.is_ascii_lowercase() { b'a' } else if c.is_ascii_uppercase() { b'A' } else { return c };
        char::from(base + f((c as u8 - base) as i64).rem_euclid(26) as u8)
    }).collect()
}
fn vigenere(t: &str, key: &str, sign: i64) -> String {
    let k: Vec<i64> = key.bytes().map(|c| (c.to_ascii_lowercase() - b'a') as i64).collect();
    let mut i = 0;
    letters(t, |x| { i += 1; x + sign * k[(i - 1) % k.len()] })
}
pub fn vigenere_on(cx: &mut Cx, a: &[Expr]) -> R {
    done(cx, vigenere(word(&a[0]), word(&a[1]), 1))
}
pub fn vigenere_back(cx: &mut Cx, a: &[Expr]) -> R {
    done(cx, vigenere(word(&a[0]), word(&a[1]), -1))
}
pub fn atbash(cx: &mut Cx, a: &[Expr]) -> R {
    done(cx, letters(word(&a[0]), |x| 25 - x))
}
/// a has to share no factor with 26, or two letters would become the same.
fn affine_key(cx: &Cx, a: &[Expr]) -> R<(i64, i64, i64)> {
    let (m, b) = (a[1].as_i64().unwrap_or(0).rem_euclid(26), a[2].as_i64().unwrap_or(0).rem_euclid(26));
    match (1..26).find(|k| k * m % 26 == 1) { Some(back) => Ok((m, b, back)), None => cx.refuse(No::Input, "The first number must share no factor with 26: 1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23 or 25") }
}
pub fn affine_on(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, b, _) = affine_key(cx, a)?;
    done(cx, letters(word(&a[0]), |x| m * x + b))
}
pub fn affine_back(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, b, k) = affine_key(cx, a)?;
    done(cx, letters(word(&a[0]), |x| k * (x - b)))
}
/// All 25 ways to shift a text back: one of them can be read.
pub fn every_shift(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("If the text was shifted, one of these can be read. The number says by how much it was shifted");
    Ok(Out::Done(list((1..26).map(|k| Expr::call("Rule", vec![Expr::from(k), Expr::str(&letters(word(&a[0]), |x| x - k))])).collect())))
}
fn only_letters(t: &str) -> Vec<char> {
    t.chars().filter(|c| c.is_alphanumeric()).collect()
}
/// The order in which a fence of n rails is read, for a text of k letters.
fn fence(n: usize, k: usize) -> Vec<usize> {
    let rail = |i: usize| { let c = i % (2 * n - 2); c.min(2 * n - 2 - c) };
    let mut v: Vec<usize> = (0..k).collect();
    v.sort_by_key(|i| rail(*i));
    v
}
/// The order in which columns are read whose heads are the letters of a key word.
fn columns(key: &str, k: usize) -> Vec<usize> {
    let key = key.to_ascii_lowercase();
    let mut heads: Vec<usize> = (0..key.len()).collect();
    heads.sort_by_key(|i| key.as_bytes()[*i]);
    heads.iter().flat_map(|c| (*c..k).step_by(key.len())).collect()
}
fn reorder(cx: &mut Cx, t: &str, back: bool, order: impl Fn(usize) -> Vec<usize>) -> R {
    let c = only_letters(t);
    let v = order(c.len());
    cx.note("Spaces and signs are left out");
    let mut out = vec![' '; c.len()];
    for (i, k) in v.iter().enumerate() {
        if back { out[*k] = c[i] } else { out[i] = c[*k] }
    }
    done(cx, out.into_iter().collect())
}
fn rails(cx: &Cx, e: &Expr) -> R<usize> {
    match e.as_i64() { Some(n) if (2..=1000).contains(&n) => Ok(n as usize), _ => cx.refuse(No::Input, "A fence has at least 2 rails") }
}
pub fn fence_on(cx: &mut Cx, a: &[Expr]) -> R {
    let n = rails(cx, &a[1])?;
    reorder(cx, word(&a[0]), false, |k| fence(n, k))
}
pub fn fence_back(cx: &mut Cx, a: &[Expr]) -> R {
    let n = rails(cx, &a[1])?;
    reorder(cx, word(&a[0]), true, |k| fence(n, k))
}
pub fn columns_on(cx: &mut Cx, a: &[Expr]) -> R {
    reorder(cx, word(&a[0]), false, |k| columns(word(&a[1]), k))
}
pub fn columns_back(cx: &mut Cx, a: &[Expr]) -> R {
    reorder(cx, word(&a[0]), true, |k| columns(word(&a[1]), k))
}
/// The square of 25 letters, first those of the key; I and J share a place.
fn square(key: &str) -> Vec<char> {
    let mut v: Vec<char> = Vec::new();
    for c in key.chars().chain('A'..='Z') {
        let c = if c.eq_ignore_ascii_case(&'j') { 'I' } else { c.to_ascii_uppercase() };
        if c.is_ascii_uppercase() && !v.contains(&c) { v.push(c) }
    }
    v
}
fn pairs(cx: &mut Cx, t: &str, key: &str, step: usize) -> R {
    let sq = square(key);
    let c: Vec<char> = t.chars().filter(char::is_ascii_alphabetic).map(|c| if c.eq_ignore_ascii_case(&'j') { 'I' } else { c.to_ascii_uppercase() }).collect();
    if c.is_empty() { return cx.refuse(No::Input, "This needs letters from a to z") }
    let at = |c: char| sq.iter().position(|x| *x == c).unwrap_or(0);
    let (mut i, mut out) = (0, String::new());
    while i < c.len() {
        let a = c[i];
        // Two equal letters are parted by an X, and so is a last one alone
        let b = match c.get(i + 1) { Some(b) if *b != a => { i += 1; *b } _ => if a == 'X' { 'Q' } else { 'X' } };
        i += 1;
        let (a, b) = (at(a), at(b));
        let (x, y) = if a / 5 == b / 5 { (a / 5 * 5 + (a + step) % 5, b / 5 * 5 + (b + step) % 5) } else if a % 5 == b % 5 { ((a + 5 * step) % 25, (b + 5 * step) % 25) } else { (a / 5 * 5 + b % 5, b / 5 * 5 + a % 5) };
        out.push(sq[x]);
        out.push(sq[y]);
    }
    cx.note("I and J are one letter, and an X parts two equal letters and fills up the end");
    done(cx, out)
}
pub fn playfair_on(cx: &mut Cx, a: &[Expr]) -> R {
    pairs(cx, word(&a[0]), word(&a[1]), 1)
}
pub fn playfair_back(cx: &mut Cx, a: &[Expr]) -> R {
    let c = word(&a[0]).chars().filter(char::is_ascii_alphabetic).collect::<Vec<_>>();
    if c.len() % 2 == 1 || c.chunks(2).any(|p| p[0].eq_ignore_ascii_case(&p[1])) {
        return cx.refuse(No::Input, "This was not written with the Playfair cipher: it has pairs of two different letters");
    }
    pairs(cx, word(&a[0]), word(&a[1]), 4)
}
pub fn polybius(cx: &mut Cx, a: &[Expr]) -> R {
    let sq = square("");
    let v: Vec<String> = word(&a[0]).chars().filter(char::is_ascii_alphabetic).map(|c| if c.eq_ignore_ascii_case(&'j') { 'I' } else { c.to_ascii_uppercase() }).filter_map(|c| sq.iter().position(|x| *x == c)).map(|k| format!("{}{}", k / 5 + 1, k % 5 + 1)).collect();
    if v.is_empty() { return cx.refuse(No::Input, "This needs letters from a to z") }
    cx.note("Row and column in a square of 5 by 5, where I and J share a place");
    done(cx, v.join(" "))
}
