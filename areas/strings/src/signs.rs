//! What people call one character: an e with its accent, a flag, a family of emoji. By the rules of Unicode for extended
//! grapheme clusters (UAX 29), with the tables of the Unicode Character Database.
use std::collections::HashMap;
use std::sync::OnceLock;

fn table() -> &'static [(u32, u32, char)] {
    static T: OnceLock<Vec<(u32, u32, char)>> = OnceLock::new();
    T.get_or_init(|| {
        let hex = |h: &str| u32::from_str_radix(h, 16).unwrap_or(0);
        let mut v: Vec<_> = include_str!("../data/graphemes.txt").lines().filter(|l| !l.starts_with('#')).flat_map(|l| l[2..].split(' ').map(move |r| (r.split_once('-').unwrap_or((r, r)), l.as_bytes()[0] as char))).map(|((a, b), k)| (hex(a), hex(b), k)).collect();
        v.sort_unstable();
        v
    })
}
/// The letters stand at the top of the data; `Z` joins, `H` is a syllable of Hangul that a vowel can still follow, `G` one that is closed.
fn class(c: char) -> char {
    let c = c as u32;
    match c {
        0x20..0x7F => return ' ',
        0x0D | 0x0A => return 'c',
        0x200D => return 'Z',
        0xAC00..0xD7A4 => return if (c - 0xAC00).is_multiple_of(28) { 'H' } else { 'G' },
        _ => {}
    }
    let t = table();
    t[..t.partition_point(|r| r.0 <= c)].last().filter(|r| r.1 >= c).map_or(' ', |r| r.2)
}
/// The pieces that a reader sees as one character each.
pub fn signs(t: &str) -> Vec<&str> {
    let (mut v, mut from) = (vec![], 0);
    // A picture and marks before a joiner; a consonant, and whether a mark that joins follows it; the flags in a row
    let (mut before, mut last, mut picture, mut consonant, mut flags) = (' ', ' ', false, 0, 0);
    for (k, c) in t.char_indices() {
        let now = class(c);
        let joined = match (before, now) {
            _ if last == '\r' && c == '\n' => true,
            ('c', _) | (_, 'c') => false,
            ('L', 'L' | 'V' | 'H' | 'G') | ('H' | 'V', 'V' | 'T') | ('G' | 'T', 'T') => true,
            (_, 'E' | 'e' | 'K' | 'Z' | 'S') | ('P', _) => true,
            (_, 'C') if consonant == 2 => true,
            ('Z', 'X') => picture,
            ('R', 'R') => flags % 2 == 1,
            _ => false,
        };
        if k > 0 && !joined {
            v.push(&t[from..k]);
            from = k;
        }
        picture = now == 'X' || picture && matches!(now, 'E' | 'e' | 'K') || picture && now == 'Z' && before != 'Z';
        consonant = match now { 'C' => 1, 'K' if consonant > 0 => 2, 'E' | 'Z' => consonant, _ => 0 };
        flags = if now == 'R' { flags + 1 } else { 0 };
        (before, last) = (now, c);
    }
    if !t.is_empty() {
        v.push(&t[from..]);
    }
    v
}
/// Without accents, and whether a letter with a stroke was among them, which is a letter of its own.
pub fn plain(t: &str) -> (String, bool) {
    static T: OnceLock<HashMap<char, char>> = OnceLock::new();
    let t0 = T.get_or_init(|| include_str!("../data/accents.txt").lines().filter(|l| !l.starts_with('#')).flat_map(|l| { let b = l.chars().next().unwrap_or(' '); l.chars().skip(1).map(move |c| (c, b)) }).collect());
    let stroke = t.chars().any(|c| "øØłŁđĐħĦŧŦı".contains(c));
    // й is a letter that was put together from two characters
    let t = t.replace("и\u{306}", "й").replace("И\u{306}", "Й");
    (t.chars().filter(|c| !('\u{300}'..'\u{370}').contains(c)).map(|c| *t0.get(&c).unwrap_or(&c)).collect(), stroke)
}

#[test]
fn unicode_test_file() {
    let mut n = 0;
    for l in include_str!("../data/graphemes_test.txt").lines().filter(|l| !l.starts_with('#')) {
        let want: Vec<String> = l.split(' ').map(|p| p.split('+').filter_map(|h| char::from_u32(u32::from_str_radix(h, 16).ok()?)).collect()).collect();
        assert_eq!(signs(&want.concat()), want, "{l}");
        n += 1;
    }
    assert_eq!(n, 766);
}
