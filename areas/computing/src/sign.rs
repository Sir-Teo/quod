//! Characters and their names in Unicode, and how they are written in files and pages.
use crate::{list, rule};
use quod_area::{pack, Cx, No, Out, Pack, R, say};
use quod_expr::Expr;

/// Every name of UnicodeData.txt (Unicode 17.0, Unicode License v3) that is not made by a rule, in order; `#20AC` says where
/// the next one stands. Left out: signs of Egypt, Sumer and Tangut and of the writing of signs with the hands.
static NAMES: Pack = pack!("../data/names.txt");
fn names() -> impl Iterator<Item = (u32, &'static str)> {
    let mut at = 0;
    NAMES.text().lines().filter_map(move |l| match l.strip_prefix('#') { Some(h) => { at = u32::from_str_radix(h, 16).unwrap_or(0); None } None => { at += 1; Some((at - 1, l)) } })
}
fn name(n: u32) -> Option<String> {
    let hangul = |n: u32| {
        const A: [&str; 19] = ["G", "GG", "N", "D", "DD", "R", "M", "B", "BB", "S", "SS", "", "J", "JJ", "C", "K", "T", "P", "H"];
        const B: [&str; 21] = ["A", "AE", "YA", "YAE", "EO", "E", "YEO", "YE", "O", "WA", "WAE", "OE", "YO", "U", "WEO", "WE", "WI", "YU", "EU", "YI", "I"];
        const C: [&str; 28] = ["", "G", "GG", "GS", "N", "NJ", "NH", "D", "L", "LG", "LM", "LB", "LS", "LT", "LP", "LH", "M", "B", "BS", "S", "SS", "NG", "J", "C", "K", "T", "P", "H"];
        let k = (n - 0xAC00) as usize;
        format!("HANGUL SYLLABLE {}{}{}", A[k / 588], B[k / 28 % 21], C[k % 28])
    };
    match n {
        0xAC00..=0xD7A3 => Some(hangul(n)),
        0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0x20000..=0x2A6DF => Some(format!("CJK UNIFIED IDEOGRAPH-{n:X}")),
        _ => names().find(|x| x.0 == n).map(|x| x.1.to_string()),
    }
}
/// `U+2713`, `u+2713`, `\u2713`, `&#10003;`, or the sign itself.
pub fn sign(t: &str) -> Option<Expr> {
    let t = t.trim();
    let quoted = [('"', '"'), ('\u{201c}', '\u{201d}'), ('\'', '\'')].iter().find_map(|(a, b)| t.strip_prefix(*a)?.strip_suffix(*b)).unwrap_or(t);
    let mut c = quoted.chars();
    if let (Some(c), None) = (c.next(), c.next()) { return Some(Expr::str(&c.to_string())) }
    code(t)
}
/// Only the ways to write a sign that can be nothing else.
fn code(t: &str) -> Option<Expr> {
    let t = t.trim();
    let hex = t.strip_prefix("U+").or_else(|| t.strip_prefix("u+")).or_else(|| t.strip_prefix("\\u{").and_then(|t| t.strip_suffix('}'))).or_else(|| t.strip_prefix("\\u")).or_else(|| t.strip_prefix("&#x").and_then(|t| t.strip_suffix(';')));
    let n = match hex { Some(h) if h.len() >= 2 => u32::from_str_radix(h, 16).ok()?, Some(_) => return None, None => t.strip_prefix("&#")?.strip_suffix(';')?.parse().ok()? };
    char::from_u32(n).map(|c| Expr::str(&c.to_string()))
}
pub fn is_sign(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| { let mut c = t.chars(); c.next().is_some() && c.next().is_none() })
}
pub fn said(e: &Expr) -> String {
    let c = first(e);
    if c.is_control() || c.is_whitespace() { format!("U+{:04X}", c as u32) } else { format!("{c} (U+{:04X})", c as u32) }
}
pub fn bare(t: &str) -> Option<Expr> {
    code(t).map(|e| Expr::call("UnicodeCharacter", vec![e]))
}
pub fn short(e: &Expr) -> String {
    e.args().first().map_or(String::new(), said)
}
fn first(e: &Expr) -> char {
    e.as_str().and_then(|t| t.chars().next()).unwrap_or(' ')
}
pub fn facts(_: &mut Cx, a: &[Expr]) -> R {
    let c = first(&a[0]);
    let n = c as u32;
    let bytes = c.to_string().bytes().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ");
    let mut two = [0u16; 2];
    let wide = c.encode_utf16(&mut two).iter().map(|b| format!("{b:04X}")).collect::<Vec<_>>().join(" ");
    let mut v = vec![];
    if !c.is_control() { v.push(rule("character", Expr::str(&c.to_string()))) }
    if let Some(name) = name(n) { v.push(rule("name", Expr::str(&name))) }
    v.extend([rule("code point", Expr::str(&format!("U+{n:04X}"))), rule("number", Expr::from(n as i64)), rule("in UTF-8", Expr::str(&bytes)), rule("in UTF-16", Expr::str(&wide)), rule("in HTML", Expr::str(&format!("&#{n};")))]);
    Ok(Out::Done(list(v)))
}
pub fn name_of(cx: &mut Cx, a: &[Expr]) -> R {
    match name(first(&a[0]) as u32) { Some(n) => Ok(Out::Done(Expr::str(&n))), None => cx.refuse(No::Unsupported, "The list of names that is kept here does not have this character") }
}
/// Everyday words for signs whose names in Unicode are others.
const CALLED: &[(&str, &str)] = &[
    ("euro", "20AC"), ("pound", "A3"), ("yen", "A5"), ("dollar", "24"), ("cent", "A2"), ("rupee", "20B9"), ("bitcoin", "20BF"), ("degree", "B0"), ("degrees", "B0"), ("check mark", "2713"), ("checkmark", "2713"), ("tick", "2713"), ("heavy check mark", "2714"), ("cross mark", "274C"), ("x mark", "2717"), ("copyright", "A9"), ("trademark", "2122"), ("registered", "AE"), ("section", "A7"), ("paragraph", "B6"), ("pilcrow", "B6"), ("bullet", "2022"), ("ellipsis", "2026"), ("em dash", "2014"), ("en dash", "2013"),
    ("heart", "2764"), ("black heart", "2665"), ("star", "2605"), ("white star", "2606"), ("snowflake", "2744"), ("sun", "2600"), ("smiley", "263A"), ("smiley face", "263A"), ("right arrow", "2192"), ("left arrow", "2190"), ("up arrow", "2191"), ("down arrow", "2193"), ("arrow", "2192"), ("infinity", "221E"), ("plus minus", "B1"), ("plus or minus", "B1"), ("multiplication", "D7"), ("times", "D7"), ("division", "F7"), ("divide", "F7"), ("not equal", "2260"), ("less than or equal", "2264"), ("greater than or equal", "2265"), ("approximately", "2248"), ("almost equal", "2248"), ("square root", "221A"), ("integral", "222B"), ("sum", "2211"), ("pi", "3C0"), ("alpha", "3B1"), ("beta", "3B2"), ("gamma", "3B3"), ("delta", "394"), ("omega", "3A9"), ("sigma", "3A3"), ("theta", "3B8"), ("lambda", "3BB"), ("mu", "3BC"), ("ohm", "3A9"), ("micro", "B5"), ("at", "40"), ("hashtag", "23"), ("hash", "23"), ("ampersand", "26"), ("space", "20"), ("non-breaking space", "A0"), ("nbsp", "A0"), ("zero width space", "200B"), ("half", "BD"), ("squared", "B2"), ("cubed", "B3"), ("peace", "262E"), ("yin yang", "262F"), ("skull", "2620"), ("recycling", "267B"), ("male", "2642"), ("female", "2640"),
];
/// "the euro sign", "check mark symbol" or a name of Unicode. Only everyday words are looked at while a question is read;
/// other words are taken as they are and looked for when the answer is worked out.
pub fn called(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches(['"', '\u{201c}', '\u{201d}']).to_lowercase();
    let low = low.strip_prefix("the ").or_else(|| low.strip_prefix("a ")).unwrap_or(&low).trim();
    let ok = low.len() >= 2 && low.len() <= 80 && low.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-')) && low.chars().any(|c| c.is_ascii_alphabetic());
    ok.then(|| Expr::str(low))
}
fn plain(t: &str) -> &str {
    [" sign", " symbol", " character", " emoji", " signs"].iter().fold(t, |t, w| t.strip_suffix(w).unwrap_or(t))
}
fn of(c: u32) -> Option<char> {
    char::from_u32(c)
}
pub fn find(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("").to_lowercase();
    let hit = CALLED.iter().find(|c| c.0 == t || c.0 == plain(&t)).and_then(|c| u32::from_str_radix(c.1, 16).ok());
    let up = t.to_uppercase();
    let bare = plain(&t).to_uppercase();
    let hit = hit.or_else(|| names().find(|n| n.1 == up).or_else(|| names().find(|n| n.1 == bare)).map(|n| n.0));
    if let Some(c) = hit.and_then(of) {
        return Ok(Out::Eval(Expr::call("CharacterFacts", vec![Expr::str(&c.to_string())])));
    }
    let some: Vec<String> = close(&bare).take(5).map(|(c, n)| format!("{} {}", c, n.to_lowercase())).collect();
    if some.is_empty() {
        return cx.refuse(No::Input, say!("No character is called “{t}”. Unicode has names such as “snowman” or “rightwards arrow”", t));
    }
    cx.refuse(No::Input, say!("No character is called exactly “{t}”. There are {a}", t, a = some.join(", ")))
}
/// All names that have each of the words.
fn close(words: &str) -> impl Iterator<Item = (char, &'static str)> + '_ {
    names().filter(move |n| words.split(' ').all(|w| n.1.split([' ', '-']).any(|x| x == w))).filter_map(|n| Some((of(n.0)?, n.1)))
}
pub fn search(cx: &mut Cx, a: &[Expr]) -> R {
    let up = a[0].as_str().unwrap_or("").to_uppercase();
    let mut all: Vec<_> = close(&up).collect();
    let n = all.len();
    if n == 0 {
        return cx.refuse(No::Input, "No name of Unicode has these words");
    }
    all.truncate(60);
    if n > 60 { cx.note(say!("The first 60 of {n}", n)) }
    Ok(Out::Done(list(all.iter().map(|(c, n)| Expr::call("Rule", vec![Expr::str(&c.to_string()), Expr::str(&n.to_lowercase())])).collect())))
}
