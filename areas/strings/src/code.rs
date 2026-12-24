//! Texts in the codes that people play with and look up: Morse, shifted alphabets, numbers of characters, bytes, base 64.
use crate::count::{str, text, whole};
use crate::signs::{plain, signs};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

// ---------- Morse ----------
const MORSE: &[(char, &str)] = &[
    ('A', ".-"), ('B', "-..."), ('C', "-.-."), ('D', "-.."), ('E', "."), ('F', "..-."), ('G', "--."), ('H', "...."), ('I', ".."), ('J', ".---"), ('K', "-.-"), ('L', ".-.."), ('M', "--"), ('N', "-."), ('O', "---"), ('P', ".--."), ('Q', "--.-"), ('R', ".-."), ('S', "..."), ('T', "-"), ('U', "..-"), ('V', "...-"), ('W', ".--"), ('X', "-..-"), ('Y', "-.--"), ('Z', "--.."),
    ('1', ".----"), ('2', "..---"), ('3', "...--"), ('4', "....-"), ('5', "....."), ('6', "-...."), ('7', "--..."), ('8', "---.."), ('9', "----."), ('0', "-----"),
    ('.', ".-.-.-"), (',', "--..--"), (':', "---..."), ('?', "..--.."), ('\'', ".----."), ('-', "-....-"), ('/', "-..-."), ('(', "-.--."), (')', "-.--.-"), ('"', ".-..-."), ('=', "-...-"), ('+', ".-.-."), ('@', ".--.-."),
];
pub fn morse(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, _) = plain(&str(&a[0]).replace('\u{2019}', "'").to_uppercase());
    let mut words = vec![];
    for w in t.split_whitespace() {
        let mut v = vec![];
        for c in w.chars() {
            match MORSE.iter().find(|m| m.0 == c) {
                Some(m) => v.push(m.1),
                None => return cx.refuse(No::Input, say!("International Morse code has no signal for {c}", c = c.to_string())),
            }
        }
        words.push(v.join(" "));
    }
    if words.is_empty() {
        return cx.refuse(No::Input, "There is nothing in this text to send");
    }
    if words.len() > 1 { cx.note("A stroke stands between words") }
    if t.trim() == "SOS" { cx.note("As a call for help it is sent as one signal, without the pauses between the letters") }
    text(words.join(" / "))
}
/// Dots and dashes as people type them. Without quotes the last dot could have been taken for the end of a sentence.
pub fn signals(t: &str) -> Option<Expr> {
    let inner = crate::read::quoted(t);
    let v: String = inner.unwrap_or(t).trim().chars().map(|c| match c { '\u{b7}' | '\u{2022}' | '*' => '.', '\u{2212}' | '\u{2013}' | '\u{2014}' | '_' => '-', '|' => '/', c => c }).collect();
    let is = v.contains(['.', '-']) && v.chars().all(|c| matches!(c, '.' | '-' | '/' | ' '));
    is.then(|| if inner.is_some() { Expr::str(v) } else { Expr::list(vec![Expr::str(v)]) })
}
pub fn is_signals(e: &Expr) -> bool {
    e.as_str().or(crate::read::unquoted(e)).is_some_and(|t| !t.is_empty())
}
pub fn from_morse(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = a[0].as_str() else { return cx.refuse(No::Input, "Put the dots and dashes in quotes, as in \"... --- ...\". Without them the last dot could be the end of the sentence") };
    let mut words = vec![];
    for w in t.split('/').filter(|w| !w.trim().is_empty()) {
        let mut out = String::new();
        for s in w.split_whitespace() {
            match MORSE.iter().find(|m| m.1 == s) {
                Some(m) => out.push(m.0),
                None => return cx.refuse(No::Input, say!("No letter has the signal {s}. A space belongs between letters, and a stroke between words", s = s.to_string())),
            }
        }
        words.push(out);
    }
    if words.is_empty() {
        return cx.refuse(No::Input, "There are no dots and dashes in this text");
    }
    text(words.join(" "))
}

// ---------- letters moved, and letters as numbers ----------
/// Each letter so many places further, from z on to a again. Everything else stays.
pub fn shift(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[1].as_i64() else { return cx.refuse(No::Input, "The shift is a whole number") };
    let k = n.rem_euclid(26) as u8;
    let t = str(&a[0]);
    if t.chars().any(|c| c.is_alphabetic() && !c.is_ascii()) { cx.note("Only the letters a to z are moved; others stay as they are") }
    if n != i64::from(k) && n != i64::from(k) - 26 { cx.note(say!("A shift by {n} is the same as one by {k}", n, k = i64::from(k))) }
    if n > 0 { cx.note(if k == 13 { "The same shift once more gives the text back".into() } else { say!("Shifted back by {k} places it is the text again", k = i64::from(k)) }) }
    text(t.chars().map(|c| match c {
        'a'..='z' => (b'a' + (c as u8 - b'a' + k) % 26) as char,
        'A'..='Z' => (b'A' + (c as u8 - b'A' + k) % 26) as char,
        c => c,
    }).collect::<String>())
}
/// a = 1 to z = 26.
pub fn numbers(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, _) = plain(&str(&a[0]).to_lowercase());
    if t.chars().any(|c| c.is_alphabetic() && !c.is_ascii_lowercase()) {
        return cx.refuse(No::Input, "Only the letters a to z have such a number here");
    }
    let v: Vec<i64> = t.bytes().filter(u8::is_ascii_lowercase).map(|b| i64::from(b - b'a') + 1).collect();
    if v.is_empty() {
        return cx.refuse(No::Input, "There are no letters in this text");
    }
    if v.len() > 1 { cx.note(say!("Added up: {n}", n = v.iter().sum::<i64>())) }
    Ok(Out::Done(Expr::list(v.into_iter().map(Expr::from).collect())))
}
pub fn letters_of(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Option<String> = a[0].args().iter().map(|e| e.as_i64().filter(|n| (1..=26).contains(n)).map(|n| (b'a' + n as u8 - 1) as char)).collect();
    match v.filter(|t| !t.is_empty()) { Some(t) => text(t), None => cx.refuse(No::Input, "The letters have the numbers 1 to 26") }
}
/// `3-1-20`, `3 1 20`: numbers from 1 to 26, two or more of them.
pub fn places(t: &str) -> Option<Expr> {
    let v: Vec<Expr> = t.trim().split(['-', ' ', ',']).filter(|p| !p.is_empty()).map(|p| p.parse::<i64>().ok().filter(|n| (1..=26).contains(n)).map(Expr::from)).collect::<Option<_>>()?;
    (v.len() > 1).then(|| Expr::list(v))
}

// ---------- numbers of characters ----------
/// Names of signs that nobody can type into a question.
const UNSEEN: &[(&str, char)] = &[("space", ' '), ("a space", ' '), ("the space", ' '), ("tab", '\t'), ("newline", '\n'), ("new line", '\n'), ("line feed", '\n'), ("carriage return", '\r'), ("escape", '\u{1b}'), ("delete", '\u{7f}'), ("comma", ','), ("full stop", '.'), ("question mark", '?'), ("exclamation mark", '!')];
pub fn sign(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    if let Some(u) = UNSEEN.iter().find(|u| u.0 == low) { return Some(Expr::str(u.1.to_string())) }
    let mut t = t.trim();
    for p in ["letter ", "the letter ", "character ", "the character ", "capital ", "digit "] {
        t = if low.starts_with(p) { &t[p.len()..] } else { t };
    }
    if signs(t).len() == 1 { Some(Expr::str(t)) } else { crate::read::message(t) }
}
pub fn char_code(cx: &mut Cx, a: &[Expr]) -> R {
    let t = str(&a[0]);
    let v: Vec<char> = t.chars().collect();
    let [c] = v[..] else {
        if v.is_empty() { return cx.refuse(No::Input, "There is no character in this text") }
        if !t.is_ascii() { cx.note("ASCII has only the numbers 0 to 127; the numbers above them are those of Unicode") }
        return Ok(Out::Done(Expr::list(v.iter().map(|c| Expr::from(*c as i64)).collect())));
    };
    if !c.is_ascii() { cx.note(say!("{c} is not in ASCII, which has only 128 characters. This is its number in Unicode", c = c.to_string())) }
    cx.note(say!("In base 16 it is {h}, in Unicode written U+{u}", h = format!("{:X}", c as u32), u = format!("{:04X}", c as u32)));
    if c.is_ascii_alphabetic() {
        let o = if c.is_lowercase() { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() };
        cx.note(say!("{o} has {n}", o = o.to_string(), n = o as i64));
    }
    whole(c as usize)
}
/// `97`, `U+20AC` and `0x41`.
pub fn point(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    match low.strip_prefix("u+").or(low.strip_prefix("0x")) { Some(h) => i64::from_str_radix(h, 16).ok(), None => low.parse().ok() }.filter(|n| *n >= 0).map(Expr::from)
}
pub fn from_code(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(c) = a[0].as_i64().and_then(|n| char::from_u32(u32::try_from(n).ok()?)) else { return cx.refuse(No::Undefined, "Unicode has numbers from 0 to 1114111, without 55296 to 57343") };
    if c.is_control() {
        let what = match c { '\0' => "the null character", '\u{7}' => "a bell", '\u{8}' => "backspace", '\t' => "a tab", '\n' => "a new line, line feed", '\r' => "carriage return", '\u{1b}' => "escape", '\u{7f}' => "delete", _ => "a control character" };
        return cx.refuse(No::Undefined, say!("Number {n} is no sign that can be seen: it is {what}", n = c as i64, what));
    }
    if c == ' ' { cx.note("It is the space") }
    if !c.is_ascii() { cx.note("This is its number in Unicode. ASCII ends at 127") }
    text(c.to_string())
}

// ---------- bytes ----------
fn utf8(cx: &mut Cx, t: &str) {
    if !t.is_ascii() { cx.note("Characters outside of ASCII take two to four bytes in UTF-8") }
}
fn bytes(cx: &mut Cx, a: &[Expr], write: impl Fn(u8) -> String) -> R {
    let t = str(&a[0]);
    if t.is_empty() {
        return cx.refuse(No::Input, "There is no character in this text");
    }
    utf8(cx, t);
    text(t.bytes().map(write).collect::<Vec<_>>().join(" "))
}
pub fn bits(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("Eight bits for each byte, in UTF-8, which is ASCII for plain letters");
    bytes(cx, a, |b| format!("{b:08b}"))
}
pub fn hex(cx: &mut Cx, a: &[Expr]) -> R {
    bytes(cx, a, |b| format!("{b:02X}"))
}
/// Whole groups of eight bits, or pairs of digits in base 16 if there are letters among them.
pub fn byte_row(t: &str) -> Option<Expr> {
    let t = crate::read::quoted(t).unwrap_or(t.trim());
    let v: String = t.chars().filter(|c| *c != ' ').collect();
    let bits = v.len() % 8 == 0 && v.bytes().all(|b| matches!(b, b'0' | b'1'));
    let hex = v.len() % 2 == 0 && v.len() > 2 && v.bytes().all(|b| b.is_ascii_hexdigit()) && v.bytes().any(|b| b.is_ascii_digit());
    (!v.is_empty() && (bits || hex)).then(|| Expr::str(t))
}
pub fn from_bytes(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<u8> = str(&a[0]).bytes().filter(|b| *b != b' ').collect();
    let (base, n) = if v.iter().all(|b| matches!(b, b'0' | b'1')) && v.len().is_multiple_of(8) { (2, 8) } else { (16, 2) };
    let out: Option<Vec<u8>> = v.chunks(n).map(|c| u8::from_str_radix(std::str::from_utf8(c).ok()?, base).ok().filter(|_| c.len() == n)).collect();
    decoded(cx, out)
}
fn decoded(cx: &mut Cx, v: Option<Vec<u8>>) -> R {
    match v.and_then(|v| String::from_utf8(v).ok()).filter(|t| !t.is_empty()) {
        Some(t) if !t.contains(|c: char| c.is_control() && !c.is_whitespace()) => { utf8(cx, &t); text(t) }
        _ => cx.refuse(No::Undefined, "These bytes are no text in UTF-8 or ASCII"),
    }
}
const SIX: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
pub fn base64(cx: &mut Cx, a: &[Expr]) -> R {
    let t = str(&a[0]);
    utf8(cx, t);
    cx.note("This only writes the bytes in another way. It keeps nothing secret");
    text(t.as_bytes().chunks(3).map(|c| {
        let n = c.iter().fold(0, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - c.len()));
        (0..4).map(|k| if k <= c.len() { SIX[(n >> (18 - 6 * k) & 63) as usize] as char } else { '=' }).collect::<String>()
    }).collect::<String>())
}
pub fn from_base64(cx: &mut Cx, a: &[Expr]) -> R {
    let t: Vec<u8> = str(&a[0]).trim().trim_end_matches('=').bytes().map(|b| match b { b'-' => b'+', b'_' => b'/', b => b }).collect();
    let six: Option<Vec<u32>> = t.iter().map(|b| SIX.iter().position(|s| s == b).map(|k| k as u32)).collect();
    let v = six.filter(|v| v.len() % 4 != 1).map(|v| v.chunks(4).flat_map(|c| {
        let n = c.iter().fold(0, |n, s| n << 6 | s) << (6 * (4 - c.len()));
        (0..c.len() - 1).map(move |k| (n >> (16 - 8 * k) & 255) as u8).collect::<Vec<_>>()
    }).collect());
    decoded(cx, v)
}
/// Letters, digits and = as base 64 has them. A short word could be one as well, so quotes or a length of eight are needed.
pub fn code64(t: &str) -> Option<Expr> {
    let v = crate::read::quoted(t).unwrap_or(t.trim());
    (v.len() >= 4 && v.trim_end_matches('=').bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'-' | b'_'))).then(|| Expr::str(v))
}

// ---------- Scrabble ----------
const POINTS: [i64; 26] = [1, 3, 3, 2, 1, 4, 2, 4, 1, 8, 5, 1, 3, 1, 1, 3, 10, 1, 1, 1, 1, 4, 4, 8, 4, 10];
/// How many tiles of each letter the English box has.
const TILES: [usize; 26] = [9, 2, 2, 4, 12, 2, 3, 2, 9, 1, 1, 4, 2, 6, 8, 2, 1, 6, 4, 6, 4, 2, 2, 1, 2, 1];
pub fn scrabble(cx: &mut Cx, a: &[Expr]) -> R {
    let t = str(&a[0]).to_lowercase();
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_lowercase()) {
        return cx.refuse(No::Input, "One word of the letters a to z is needed");
    }
    if t.len() > 15 {
        return cx.refuse(No::Input, "The board has only 15 squares in a row");
    }
    let of = |b: u8| usize::from(b - b'a');
    let over: Vec<(usize, usize)> = (0..26).map(|k| (k, t.bytes().filter(|b| of(*b) == k).count().saturating_sub(TILES[k]))).collect();
    let (blanks, lost) = (over.iter().map(|o| o.1).sum::<usize>(), over.iter().map(|o| o.1 as i64 * POINTS[o.0]).sum::<i64>());
    let all = t.bytes().map(|b| POINTS[of(b)]).sum::<i64>();
    if blanks > 2 {
        return cx.refuse(No::Undefined, "The box has not enough letters for this word, not even with both blanks");
    }
    if blanks > 0 { cx.note(say!("The box has not enough of one letter, so a blank is needed. It counts 0, and the word brings {n}", n = all - lost)) }
    cx.note(say!("{sum}, with the English letters and without coloured squares. Laying seven tiles in one turn adds 50. Whether it is a valid word is not looked up", sum = t.bytes().map(|b| POINTS[of(b)].to_string()).collect::<Vec<_>>().join(" + ")));
    whole(all as usize)
}
