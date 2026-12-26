//! What people type: middle c, F#m7, d harmonic minor, C G Am F, I V vi IV, up a fifth, dotted quarter.
use crate::theory::{by_midi, interval, list, numeral, Chord, Key, Note, CHORDS, INTERVALS, LETTERS, SCALES, TRANSPOSING};
use quod_area::{fold, unit};
use quod_expr::Expr;

pub fn text(e: &Expr) -> &str {
    e.as_str().unwrap_or("")
}
fn one_of<'a>(t: &str, table: &[(&'a str, &str)]) -> Option<&'a str> {
    table.iter().find(|(_, w)| w.split('|').any(|w| w == t)).map(|x| x.0)
}

// ---------- notes ----------

/// The name of a note without its octave at the beginning of `t`, and what follows. `Bb`, `b flat`, `F♯`, `cis`, `H`, `la`.
fn letter(t: &str) -> Option<(Note, &str)> {
    let make = |letter: usize, sharps| Note { letter: letter as i32, sharps, octave: None };
    let low = t.to_lowercase();
    if low.len() != t.len() { return None }
    // German names, as long as they are no English words: "as" and "es" are left out
    for (w, l, s) in [("cis", 0, 1), ("dis", 1, 1), ("eis", 2, 1), ("fis", 3, 1), ("gis", 4, 1), ("ais", 5, 1), ("ces", 0, -1), ("des", 1, -1), ("ges", 4, -1), ("h", 6, 0)] {
        if low.strip_prefix(w).is_some_and(|r| !r.starts_with(char::is_alphabetic)) { return Some((make(l, s), &t[w.len()..])) }
    }
    let l = LETTERS.iter().position(|l| low.starts_with(l.to_ascii_lowercase()))?;
    let rest = &t[1..];
    for (w, s) in [("##", 2), ("#", 1), ("\u{266f}", 1), ("\u{266d}\u{266d}", -2), ("\u{266d}", -1), (" double sharp", 2), (" double flat", -2), ("-sharp", 1), ("-flat", -1), (" sharp", 1), (" flat", -1), (" #", 1), ("sharp", 1), ("flat", -1), (" natural", 0), (" b ", -1)] {
        if let Some(r) = rest.to_lowercase().strip_prefix(w).and(rest.get(w.len()..)) {
            let end = !w.ends_with('t') && !w.ends_with('p') && !w.ends_with('l') || !r.starts_with(char::is_alphabetic);
            if end { return Some((make(l, s), if w == " b " { &rest[2..] } else { r })) }
        }
    }
    // The b of Bb and eb4, but not the one of "b" alone or of a word
    if let Some(r) = rest.strip_prefix("bb").filter(|r| !r.starts_with(char::is_alphabetic)) { return Some((make(l, -2), r)) }
    if let Some(r) = rest.strip_prefix('b') { return Some((make(l, -1), r)) }
    Some((make(l, 0), rest))
}
/// A note, with its octave if one is given: `A4`, `c sharp`, `middle c`, `the a above middle c`.
pub fn read_note(t: &str) -> Option<Expr> {
    note(t).map(|n| n.expr())
}
fn note(t: &str) -> Option<Note> {
    let t = t.trim();
    if !t.chars().all(|c| c.is_ascii() || matches!(c, '\u{266d}' | '\u{266f}')) { return None }
    let low = t.to_lowercase();
    let low = low.trim_start_matches("the ").trim_start_matches("note ").trim_start_matches("a note ");
    match low {
        "middle c" | "midddle c" | "c middle" => return Some(by_midi(60, false)),
        "concert a" | "concert pitch a" | "tuning a" | "a above middle c" | "chamber a" | "kammerton a" => return Some(by_midi(69, false)),
        "high c" | "soprano c" => return Some(by_midi(84, false)),
        "tenor c" => return Some(by_midi(48, false)),
        _ => {}
    }
    if let Some(k) = ["do", "re", "mi", "fa", "sol", "la", "si"].iter().position(|w| *w == low || *w == "sol" && low == "so" || *w == "si" && low == "ti").filter(|_| t.len() > 1) {
        return Some(Note { letter: k as i32, sharps: 0, octave: None });
    }
    let t = &t[t.len() - low.len()..];
    if let Some(n) = low.strip_suffix(" above middle c").and_then(|_| letter(&t[..t.len() - 15])).filter(|x| x.1.is_empty()) {
        return Some(Note { octave: Some(4), ..n.0 });
    }
    if let Some(n) = low.strip_suffix(" below middle c").and_then(|_| letter(&t[..t.len() - 15])).filter(|x| x.1.is_empty()) {
        return Some(Note { octave: Some(3), ..n.0 });
    }
    let (n, rest) = letter(t)?;
    let rest = rest.trim().trim_start_matches("octave ").trim_start_matches("in octave ").trim_start_matches("in the ").trim_end_matches("th octave").trim_end_matches("rd octave").trim_end_matches("nd octave").trim_end_matches("st octave");
    let rest = ["zeroth", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"].iter().position(|w| rest.strip_suffix(" octave") == Some(w)).map_or(rest.to_string(), |k| k.to_string());
    let octave = if rest.is_empty() { None } else { Some(rest.parse::<i32>().ok().filter(|o| (-1..=10).contains(o) && !rest.starts_with('+') && rest.len() < 3)?) };
    Some(Note { octave, ..n })
}
pub fn is_note(e: &Expr) -> bool {
    e.as_str().and_then(Note::of).is_some()
}
/// Parts of a list of notes or chords, parted by commas, bars, dashes or spaces.
fn parts(t: &str) -> Vec<String> {
    let t = t.replace(['\u{2013}', '\u{2014}', '\u{2192}', '|', ',', ';'], " ").replace(" - ", " ").replace(" and ", " ").replace("->", " ");
    let t = if t.split(' ').any(|w| w.matches('-').count() > 1 || w.contains('-') && w.split('-').all(|p| !p.is_empty() && p.len() < 6 && p.starts_with(|c: char| c.is_ascii_uppercase()))) { t.replace('-', " ") } else { t };
    let mut v: Vec<String> = vec![];
    for w in t.split_whitespace() {
        // "f sharp", "b flat", "a minor" are one
        if matches!(w.to_lowercase().as_str(), "sharp" | "flat" | "major" | "minor" | "maj" | "min" | "diminished" | "dim" | "augmented" | "aug" | "seventh") && !v.is_empty() {
            if let Some(l) = v.last_mut() { *l = format!("{l} {w}") }
        } else {
            v.push(w.into());
        }
    }
    v
}
/// `C E G`, `c, e, g`, `CEG`. With an H among them the names are German, and B is Bb.
pub fn read_notes(t: &str) -> Option<Expr> {
    let low = t.trim().trim_start_matches("the ").trim_start_matches("notes ").trim_start_matches("note ");
    let mut p = parts(low);
    if p.len() == 1 && p[0].len() > 2 && p[0].len() < 13 && p[0].chars().all(|c| c.is_ascii_uppercase() || matches!(c, '#' | 'b')) && !p[0].starts_with(['#', 'b']) {
        let (w, mut v) = (p[0].clone(), vec![]);
        for c in w.chars() {
            if matches!(c, '#' | 'b') { v.last_mut().map(|l: &mut String| l.push(c)); } else { v.push(c.to_string()) }
        }
        p = v;
    }
    if p.len() < 2 || p.len() > 64 { return None }
    let german = p.iter().any(|w| matches!(w.as_str(), "H" | "h"));
    let one = |w: &String| if german && matches!(w.as_str(), "B" | "b") { Some(Note { letter: 6, sharps: -1, octave: None }) } else { note(w) };
    p.iter().map(one).collect::<Option<Vec<_>>>().map(|v| list(v.iter().map(Note::expr)))
}
fn all(e: &Expr, least: usize, is: fn(&Expr) -> bool) -> bool {
    e.args_of("List").is_some_and(|v| v.len() >= least && v.len() <= 64 && v.iter().all(is))
}
pub fn are_notes(e: &Expr) -> bool {
    all(e, 2, is_note)
}
pub fn said_list(e: &Expr) -> String {
    e.args().iter().map(text).collect::<Vec<_>>().join(" ")
}

// ---------- chords ----------

/// Which chord the words behind the root mean. Small m is minor and large M major, so this looks before the letters are made small.
fn sort(t: &str) -> Option<usize> {
    let t = t.trim();
    if let Some(k) = CHORDS.iter().position(|c| c.0 == t) { return Some(k) }
    let sign = match t { "M" => "", "M7" | "\u{394}" | "\u{394}7" | "Maj7" | "ma7" | "j7" => "maj7", "-" => "m", "-7" => "m7", "+" => "aug", "+7" | "7#5" | "7+" => "aug7", "\u{b0}" | "o" => "dim", "\u{b0}7" | "o7" => "dim7", "\u{f8}" | "\u{f8}7" => "m7b5", "M9" | "Maj9" => "maj9", "mM7" | "m(maj7)" => "mMaj7", "69" => "6/9", _ => "?" };
    if sign != "?" { return CHORDS.iter().position(|c| c.0 == sign) }
    let low = fold(t);
    let sign = one_of(low.trim_end_matches(" chord").trim_end_matches(" triad"), &[
        ("", "major|maj"), ("m", "minor|min|mi"), ("7", "seventh|dominant seventh|dominant 7|dominant 7th|dom7|7th|seven|dominant|major minor seventh"), ("maj7", "major seventh|major 7|major 7th|maj 7|maj7|major7|maj7th|major seven"),
        ("m7", "minor seventh|minor 7|minor 7th|min7|min 7|minor7|minor seven|m 7"), ("dim", "diminished|dim"), ("dim7", "diminished seventh|diminished 7|diminished 7th|dim 7|fully diminished seventh"),
        ("m7b5", "half diminished|half-diminished|half diminished seventh|half-diminished seventh|half diminished 7|min7b5|minor 7 flat 5|minor seven flat five|m7 b5"), ("aug", "augmented|aug"), ("sus4", "sus|sus 4|suspended|suspended fourth|suspended 4|suspended 4th"), ("sus2", "sus 2|suspended second|suspended 2|suspended 2nd"),
        ("6", "sixth|major sixth|major 6|major 6th|6th|maj6"), ("m6", "minor sixth|minor 6|minor 6th|min6"), ("5", "power|power chord|fifth|5th"), ("add9", "add 9|added ninth|added 9|add9"), ("madd9", "minor add 9|minor add9"), ("9", "ninth|dominant ninth|9th|dominant 9"), ("maj9", "major ninth|major 9|major 9th|maj 9"),
        ("m9", "minor ninth|minor 9|minor 9th|min9"), ("mMaj7", "minor major seventh|minor major 7|minor-major seventh|minmaj7"), ("aug7", "augmented seventh|augmented 7|aug 7"), ("11", "eleventh|11th"), ("m11", "minor eleventh|minor 11|min11"), ("13", "thirteenth|13th"), ("7sus4", "7 sus 4|7 sus4|7sus"), ("7b9", "7 flat 9|7 b9"), ("7#9", "7 sharp 9|hendrix"),
    ])?;
    CHORDS.iter().position(|c| c.0 == sign)
}
fn chord(t: &str) -> Option<Chord> {
    let t = t.trim().trim_end_matches(" chord").trim_end_matches(" chords").trim_end_matches(" triad").trim();
    let (t, bass) = match t.rsplit_once('/').or_else(|| t.rsplit_once(" over ")).filter(|x| !x.1.trim().starts_with('9')) {
        Some((a, b)) => (a.trim(), Some(note(b).filter(|n| n.octave.is_none())?)),
        None => (t, None),
    };
    let (root, rest) = letter(t)?;
    // BMI is the body mass index and no B minor
    if rest.len() > 1 && rest.chars().all(|c| c.is_ascii_uppercase()) { return None }
    // "b" and "a" alone are notes and words, not chords; the capital letter of a list of chords is one
    Some(Chord { root, sort: sort(rest)?, bass })
}
/// One chord. A bare letter is not enough, unless "chord" stands beside it, which the wordings say.
pub fn read_chord(t: &str) -> Option<Expr> {
    chord(t).map(|c| Expr::str(c.name()))
}
pub fn is_chord(e: &Expr) -> bool {
    e.as_str().and_then(Chord::of).is_some()
}
/// `C major`, not only `C`: what can be understood without the word "chord".
pub fn read_full_chord(t: &str) -> Option<Expr> {
    // "diminished 7th chord on B" for "B diminished 7th"
    if let Some((kind, root)) = [" chord on ", " triad on ", " chord built on ", " triad built on "].iter().find_map(|w| t.split_once(w)) { return read_full_chord(&format!("{} {}", root.trim(), kind.trim().trim_start_matches("a "))) }
    let (_, rest) = letter(t.trim())?;
    (!rest.trim().is_empty()).then(|| read_chord(t)).flatten()
}
pub fn read_chords(t: &str) -> Option<Expr> {
    let p = parts(t);
    if p.len() < 2 || p.len() > 64 { return None }
    p.iter().map(|w| read_chord(w)).collect::<Option<Vec<_>>>().map(Expr::list)
}
/// Chords of which at least one says more than a letter: `C G Am F`, as opposed to the notes `C G A F`. The word before them
/// settles it as well: `the chords C G F`.
pub fn read_song(t: &str) -> Option<Expr> {
    let low = t.trim().trim_start_matches("the ");
    if let Some(r) = low.strip_prefix("chords ").or(low.strip_prefix("song ")) { return read_chords(r) }
    read_chords(t).filter(|v| v.args().iter().any(|c| Note::of(text(c)).is_none()) || read_notes(t).is_none())
}
pub fn are_chords(e: &Expr) -> bool {
    all(e, 1, is_chord)
}

// ---------- scales and keys ----------

pub fn read_key(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("key of ").trim_end_matches(" scale").trim_end_matches(" key").trim();
    let (root, rest) = letter(t)?;
    if rest.trim() == "m" { return Some(Key { root, scale: 1 }.expr()) }
    let low = fold(rest);
    let low = low.trim();
    let name = one_of(low, &[
        ("major", "major|maj|ionian|dur|major diatonic|M"), ("minor", "minor|min|natural minor|aeolian|moll|minor natural|minor (natural)"), ("harmonic minor", "harmonic minor|minor harmonic|harmonic"), ("melodic minor", "melodic minor|minor melodic|melodic"), ("dorian", "dorian|dorian mode"), ("phrygian", "phrygian|phrygian mode"),
        ("lydian", "lydian|lydian mode"), ("mixolydian", "mixolydian|mixolydian mode"), ("locrian", "locrian|locrian mode"), ("major pentatonic", "major pentatonic|pentatonic|pentatonic major"), ("minor pentatonic", "minor pentatonic|pentatonic minor"), ("blues", "blues|minor blues|blues minor"), ("whole tone", "whole tone|whole-tone|whole note"), ("chromatic", "chromatic"),
    ])?;
    Some(Key { root, scale: SCALES.iter().position(|s| s.0 == name)? }.expr())
}
pub fn is_key(e: &Expr) -> bool {
    Key::of(e).is_some_and(|k| k.root.sharps.abs() < 2)
}
pub fn said_key(e: &Expr) -> String {
    Key::of(e).map_or(String::new(), |k| k.name())
}
/// A key where the letter alone is major: `in G`, `from C to D`.
pub fn read_home(t: &str) -> Option<Expr> {
    read_key(t).filter(is_home).or_else(|| Some(Key { root: letter(t.trim().trim_start_matches("the ").trim_start_matches("key of ")).filter(|x| x.1.is_empty())?.0, scale: 0 }.expr()))
}
pub fn is_home(e: &Expr) -> bool {
    Key::of(e).is_some_and(|k| k.scale < 2 && k.root.sharps.abs() < 2)
}
pub fn read_steps(t: &str) -> Option<Expr> {
    let v: Vec<String> = t.replace(['-', ',', '\u{2013}', '|'], " ").split_whitespace().map(String::from).collect();
    // Bare numbers are read only where a key stands beside them, which the wordings see to
    (v.len() > 1 && v.len() < 65 && v.iter().all(|w| numeral(w).is_some())).then(|| list(v.iter().map(|w| Expr::str(w.as_str()))))
}
pub fn are_steps(e: &Expr) -> bool {
    all(e, 1, |x| numeral(text(x)).is_some())
}

// ---------- ways and intervals ----------

pub fn read_interval(t: &str) -> Option<Expr> {
    let low = fold(t);
    let low = low.trim().trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("the ").trim_end_matches(" interval");
    let short = one_of(low, &[
        ("minor second", "half step|semitone|half tone|half-step|m2|1 semitone|minor 2nd"), ("major second", "whole step|whole tone|tone|step|M2|second|major 2nd|whole-step"), ("minor third", "m3|minor 3rd"), ("major third", "third|major 3rd"), ("perfect fourth", "fourth|4th|p4|perfect 4th"),
        ("augmented fourth", "tritone|a4|augmented 4th|sharp fourth"), ("diminished fifth", "flat fifth|diminished 5th|d5"), ("perfect fifth", "fifth|5th|p5|perfect 5th"), ("minor sixth", "m6|minor 6th"), ("major sixth", "sixth|major 6th|6th"), ("minor seventh", "m7|minor 7th"), ("major seventh", "major 7th"), ("octave", "perfect octave|p8|8ve|1 octave|one octave"),
        ("minor ninth", "minor 9th"), ("major ninth", "ninth|major 9th"), ("perfect twelfth", "twelfth"), ("perfect eleventh", "eleventh"), ("unison", "perfect unison|p1"), ("two octaves", "2 octaves|double octave"),
    ]).unwrap_or(low);
    INTERVALS.iter().find(|i| i.0 == short).map(|i| Expr::str(i.0))
}
/// How many sharps or flats a key has: 3, or three.
pub fn read_signs(t: &str) -> Option<Expr> {
    let t = fold(t);
    let n = ["no", "one", "two", "three", "four", "five", "six", "seven"].iter().position(|w| *w == t.trim()).map(|k| k as i64).or_else(|| t.trim().parse().ok())?;
    Some(Expr::from(n))
}
pub fn is_interval(e: &Expr) -> bool {
    interval(e).is_some()
}
/// `up 2`, `down a fifth`, `+3 semitones`, `from C to D`.
pub fn read_way(t: &str) -> Option<Expr> {
    let low = fold(t);
    let low = low.trim();
    if let Some((a, b)) = low.strip_prefix("from ").and_then(|r| r.split_once(" to ")) {
        return Some(list([read_home(a)?, read_home(b)?]));
    }
    let (way, rest) = [("up", "up by "), ("down", "down by "), ("up", "up "), ("down", "down "), ("up", "+"), ("down", "-"), ("down", "\u{2212}"), ("up", "higher by "), ("down", "lower by ")].iter().find_map(|(w, p)| Some((*w, low.strip_prefix(p)?)))
        .or_else(|| [("up", " higher"), ("down", " lower"), ("up", " up"), ("down", " down")].iter().find_map(|(w, p)| Some((*w, low.strip_suffix(p)?))))?;
    let rest = rest.trim();
    if let Some(i) = read_interval(rest) { return Some(list([Expr::str(way), i])) }
    let (n, unit) = rest.split_once(' ').map_or((rest, ""), |(a, b)| (a, b));
    let n = match n { "one" => 1, "two" => 2, "three" => 3, "four" => 4, "five" => 5, "six" => 6, "seven" => 7, n => n.parse::<i64>().ok().filter(|n| (0..=48).contains(n))? };
    let by = match unit { "" | "semitone" | "semitones" | "half steps" | "half step" | "half-steps" | "half tones" | "halftones" | "frets" | "fret" | "keys" => 1, "whole steps" | "whole step" | "whole tones" | "tones" | "steps" => 2, "octaves" | "octave" => 12, _ => return None };
    Some(list([Expr::str(way), Expr::from(n * by)]))
}
pub fn is_way(e: &Expr) -> bool {
    let Some([a, b]) = e.args_of("List") else { return false };
    is_home(a) && is_home(b) || matches!(a.as_str(), Some("up" | "down")) && (is_interval(b) || b.as_i64().is_some_and(|n| (0..=48).contains(&n)))
}
pub fn said_way(e: &Expr) -> String {
    match e.args() {
        [a, b] if is_home(a) => format!("from {} to {}", said_key(a), said_key(b)),
        [a, b] => format!("{} {}", text(a), b.as_str().map_or_else(|| format!("{b} semitones"), |t| format!("a {t}"))),
        _ => String::new(),
    }
}
pub fn read_instrument(t: &str) -> Option<Expr> {
    let low = fold(t);
    let low = low.trim().trim_start_matches("the ").trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("bb ").trim_start_matches("eb ").trim_start_matches("b flat ").trim_start_matches("e flat ");
    let low = low.replace("sax", "saxophone").replace("saxophoneophone", "saxophone");
    let name = one_of(&low, &[("French horn", "horn|french horn|horn in f|f horn"), ("clarinet in A", "a clarinet|clarinet in a"), ("trumpet", "cornet|flugelhorn|trumpet in b flat"), ("clarinet", "b flat clarinet|clarinet in b flat"), ("English horn", "cor anglais|english horn"), ("double bass", "bass guitar|contrabass|electric bass|upright bass")]).unwrap_or(&low);
    TRANSPOSING.iter().find(|i| i.0 == name).map(|i| Expr::str(i.0))
}
pub fn is_instrument(e: &Expr) -> bool {
    TRANSPOSING.iter().any(|i| Some(i.0) == e.as_str())
}

// ---------- time ----------

/// Names of note values in the USA and in Britain, and how many quarters they last, in 1/64.
pub const VALUES: &[(&str, &str, i64)] = &[
    ("double whole note", "breve", 512), ("whole note", "semibreve", 256), ("half note", "minim", 128), ("quarter note", "crotchet", 64), ("eighth note", "quaver", 32), ("sixteenth note", "semiquaver", 16), ("thirty-second note", "demisemiquaver", 8), ("sixty-fourth note", "hemidemisemiquaver", 4),
];
/// `dotted quarter note`, `quaver`, `1/8 note`, `eighth note triplet`: the name in American English.
pub fn read_value(t: &str) -> Option<Expr> {
    let low = fold(t);
    let mut low = low.trim().trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("one ").trim_end_matches(" note").trim_end_matches(" notes").to_string();
    let mut look = "";
    for (w, l) in [("double dotted ", "double-dotted "), ("double-dotted ", "double-dotted "), ("dotted ", "dotted ")] {
        if let Some(r) = low.strip_prefix(w) { (low, look) = (r.into(), l); break }
    }
    for w in [" note triplets", " note triplet", " triplets", " triplet"] {
        if let Some(r) = low.strip_suffix(w) { (low, look) = (r.into(), "triplet "); break }
    }
    if let Some(r) = low.strip_prefix("triplet ") { (low, look) = (r.into(), "triplet ") }
    let w = match low.as_str() { "1/1" | "full" => "whole", "1/2" => "half", "1/4" | "4th" => "quarter", "1/8" | "8th" => "eighth", "1/16" | "16th" => "sixteenth", "1/32" | "32nd" => "thirty-second", "1/64" | "64th" => "sixty-fourth", w => w };
    let w = w.strip_suffix('s').unwrap_or(w);
    VALUES.iter().find(|v| v.1 == w || v.0.strip_suffix(" note") == Some(w)).map(|v| Expr::str(format!("{look}{}", v.0)))
}
/// Quarters as a fraction.
pub fn quarters(t: &str) -> Option<(i64, i64)> {
    let (look, (p, q)) = [("double-dotted ", (7, 4)), ("dotted ", (3, 2)), ("triplet ", (2, 3))].into_iter().find_map(|(l, f)| Some((t.strip_prefix(l)?, f))).unwrap_or((t, (1, 1)));
    VALUES.iter().find(|v| v.0 == look).map(|v| (v.2 * p, 64 * q))
}
pub fn is_value(e: &Expr) -> bool {
    e.as_str().and_then(quarters).is_some()
}
pub fn read_bpm(t: &str) -> Option<Expr> {
    let low = fold(t);
    let low = low.trim().trim_start_matches("a tempo of ").trim_start_matches("tempo ").trim_end_matches("beats per minute").trim_end_matches("beats a minute").trim_end_matches("bpm").trim();
    unit::exact(low).filter(is_bpm)
}
pub fn is_bpm(e: &Expr) -> bool {
    e.as_rat().is_some_and(|x| (10.0..=1000.0).contains(&x.to_f64()))
}
pub fn said_bpm(e: &Expr) -> String {
    format!("{} beats a minute", crate::sound::plain(e))
}
/// `4/4`, `6/8`, `waltz time`
pub fn read_meter(t: &str) -> Option<Expr> {
    let low = fold(t);
    let low = low.trim().trim_end_matches(" time signature").trim_end_matches(" time");
    let low = match low { "waltz" => "3/4", "common" => "4/4", "cut" | "alla breve" => "2/2", l => l };
    let (a, b) = low.split_once('/')?;
    Some(list([Expr::from(a.trim().parse::<i64>().ok()?), Expr::from(b.trim().parse::<i64>().ok()?)])).filter(is_meter)
}
pub fn is_meter(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([a, b]) if a.as_i64().is_some_and(|a| (1..=32).contains(&a)) && matches!(b.as_i64(), Some(1 | 2 | 4 | 8 | 16 | 32)))
}
pub fn said_meter(e: &Expr) -> String {
    e.args().iter().map(|x| x.to_string()).collect::<Vec<_>>().join("/")
}

// ---------- sounds ----------

pub const WAVES: &[(&str, &str)] = &[("sine", "sine|sinus|pure|sine wave|pure tone"), ("square", "square|square wave"), ("triangle", "triangle|triangle wave|triangular"), ("sawtooth", "sawtooth|saw|saw tooth|sawtooth wave|saw wave"), ("plucked", "plucked|pluck|guitar|string")];
pub fn read_wave(t: &str) -> Option<Expr> {
    one_of(fold(t).trim(), WAVES).map(Expr::str)
}
pub fn is_wave(e: &Expr) -> bool {
    WAVES.iter().any(|w| Some(w.0) == e.as_str())
}
pub fn read_noise(t: &str) -> Option<Expr> {
    let t = fold(t);
    let t = t.trim().trim_end_matches(" noise");
    one_of(t, &[("white", "white"), ("pink", "pink"), ("brown", "brown|red|brownian")]).map(Expr::str)
}
pub fn is_noise(e: &Expr) -> bool {
    matches!(e.as_str(), Some("white" | "pink" | "brown"))
}
/// A frequency that can be a tone here, 440 hz.
pub fn read_pitch(t: &str) -> Option<Expr> {
    let t = t.trim();
    unit::read(t.strip_prefix("a ").unwrap_or(t)).filter(is_pitch)
}
pub fn hertz(e: &Expr) -> Option<f64> {
    let a = e.args_of("Quantity")?;
    let (u, of) = (unit::of(e)?, unit::unit("Hz")?);
    (u.dim == of.dim).then_some(quod_area::draw::num(&a[0])? * u.factor.to_f64())
}
/// A time in seconds.
pub fn secs(e: &Expr) -> Option<f64> {
    let (u, of) = (unit::of(e)?, unit::unit("s")?);
    (u.dim == of.dim).then_some(quod_area::draw::num(&e.args_of("Quantity")?[0])? * u.factor.to_f64())
}
pub fn is_pitch(e: &Expr) -> bool {
    hertz(e).is_some_and(|f| f > 0.0 && f <= 100_000.0)
}
pub fn read_pitches(t: &str) -> Option<Expr> {
    let v: Vec<&str> = t.split(" and ").flat_map(|t| t.split(',')).map(str::trim).filter(|t| !t.is_empty()).collect();
    // A unit at the end counts for all
    let last = read_pitch(v.last()?)?;
    let end = last.args().get(1)?.as_str()?.to_string();
    (v.len() > 1 && v.len() < 9).then(|| v.iter().map(|w| read_pitch(w).or_else(|| Some(unit::quantity(unit::exact(w)?, &end)).filter(is_pitch))).collect::<Option<Vec<_>>>()).flatten().map(Expr::list)
}
pub fn are_pitches(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| v.len() > 1 && v.len() < 9 && v.iter().all(is_pitch))
}
pub fn said_pitches(e: &Expr) -> String {
    e.args().iter().map(|q| format!("{} {}", crate::sound::plain(&q.args()[0]), text(&q.args()[1]))).collect::<Vec<_>>().join(" and ")
}
/// Strings of an instrument from the lowest place on the page to the highest, and what people call the tuning.
pub const TUNINGS: &[(&str, &str, &str)] = &[
    ("guitar", "E2 A2 D3 G3 B3 E4", "guitar|standard guitar|acoustic guitar|electric guitar|standard|6 string guitar|classical guitar"), ("drop D guitar", "D2 A2 D3 G3 B3 E4", "drop d|drop d guitar|guitar drop d|guitar in drop d"),
    ("bass guitar", "E1 A1 D2 G2", "bass|bass guitar|electric bass|4 string bass|double bass"), ("five-string bass", "B0 E1 A1 D2 G2", "5 string bass|five string bass|5-string bass"), ("ukulele", "G4 C4 E4 A4", "ukulele|uke|soprano ukulele"),
    ("violin", "G3 D4 A4 E5", "violin|fiddle"), ("viola", "C3 G3 D4 A4", "viola"), ("cello", "C2 G2 D3 A3", "cello|violoncello"), ("mandolin", "G3 D4 A4 E5", "mandolin"), ("banjo", "G4 D3 G3 B3 D4", "banjo|5 string banjo|five string banjo"),
];
pub fn read_tuning(t: &str) -> Option<Expr> {
    let low = fold(t);
    let low = low.trim().trim_start_matches("a ").trim_start_matches("the ");
    TUNINGS.iter().find(|x| x.2.split('|').any(|w| w == low)).map(|x| Expr::str(x.0))
}
pub fn is_tuning(e: &Expr) -> bool {
    TUNINGS.iter().any(|x| Some(x.0) == e.as_str())
}
pub fn read_fretted(t: &str) -> Option<Expr> {
    match fold(t).trim() { "guitar" | "the guitar" => Some("guitar"), "ukulele" | "the ukulele" | "uke" => Some("ukulele"), _ => None }.map(Expr::str)
}
pub fn is_fretted(e: &Expr) -> bool {
    matches!(e.as_str(), Some("guitar" | "ukulele"))
}
pub fn tuning(name: &str) -> Vec<Note> {
    TUNINGS.iter().find(|x| x.0 == name).map_or(vec![], |x| x.1.split(' ').filter_map(Note::of).collect())
}
