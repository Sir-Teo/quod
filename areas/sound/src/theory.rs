//! Notes, intervals, chords and scales with their names. A name is a letter and what is done to it, so C# and Db stay two
//! notes, though a piano has one key for both.
use crate::read::said_key;
use quod_area::{say, Cx, No, Out, Say, R};
use quod_expr::Expr;

pub const LETTERS: [char; 7] = ['C', 'D', 'E', 'F', 'G', 'A', 'B'];
const STEPS: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

/// `letter` counts from C, `sharps` is negative for flats, `octave` is as in C4, the middle C, and may be left open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Note {
    pub letter: i32,
    pub sharps: i32,
    pub octave: Option<i32>,
}
impl Note {
    /// `C#4`, `Bb`, `F##`: the way in which the language keeps one.
    pub fn of(t: &str) -> Option<Note> {
        let mut c = t.chars();
        let letter = LETTERS.iter().position(|l| Some(*l) == c.clone().next())? as i32;
        c.next();
        let rest = c.as_str();
        let marks = rest.len() - rest.trim_start_matches(['#', 'b']).len();
        let (marks, octave) = rest.split_at(marks);
        let sharps = match marks { "" => 0, "#" => 1, "##" => 2, "b" => -1, "bb" => -2, _ => return None };
        let octave = if octave.is_empty() { None } else { Some(octave.parse::<i32>().ok().filter(|o| (-1..=10).contains(o) && !octave.starts_with('+'))?) };
        Some(Note { letter, sharps, octave })
    }
    pub fn name(&self) -> String {
        let marks = if self.sharps < 0 { "b" } else { "#" }.repeat(self.sharps.unsigned_abs() as usize);
        format!("{}{marks}{}", LETTERS[self.letter as usize], self.octave.map_or(String::new(), |o| o.to_string()))
    }
    pub fn expr(&self) -> Expr {
        Expr::str(self.name())
    }
    /// The key of a piano as MIDI counts them, 60 for C4. Without an octave the fourth is taken.
    pub fn midi(&self) -> i32 {
        12 * (self.octave.unwrap_or(4) + 1) + STEPS[self.letter as usize] + self.sharps
    }
    pub fn class(&self) -> i32 {
        self.midi().rem_euclid(12)
    }
    /// So many letters and so many semitones higher. More than two sharps or flats are written as the plain neighbour.
    pub fn up(&self, letters: i32, semitones: i32) -> Note {
        let k = self.letter + letters;
        let (letter, octaves) = (k.rem_euclid(7), k.div_euclid(7));
        let natural = STEPS[letter as usize] + 12 * octaves - STEPS[self.letter as usize];
        let n = Note { letter, sharps: self.sharps + semitones - natural, octave: self.octave.map(|o| o + octaves) };
        if n.sharps.abs() > 2 { n.plain() } else { n }
    }
    /// The same key of the piano under its usual name: at most one sharp or flat, C# and F# with sharps, Eb, Ab and Bb with flats.
    pub fn plain(&self) -> Note {
        let m = Note { octave: Some(self.octave.unwrap_or(4)), ..*self }.midi();
        Note { octave: self.octave.map(|_| m.div_euclid(12) - 1), ..by_midi(m, false) }
    }
    pub fn plainer(self) -> Note {
        if self.sharps.abs() > 1 { self.plain() } else { self }
    }
}
/// A key of the piano by its usual name, or with a flat wherever there is one.
pub fn by_midi(m: i32, flats: bool) -> Note {
    const USUAL: [(i32, i32); 12] = [(0, 0), (0, 1), (1, 0), (2, -1), (2, 0), (3, 0), (3, 1), (4, 0), (5, -1), (5, 0), (6, -1), (6, 0)];
    let (letter, sharps) = USUAL[m.rem_euclid(12) as usize];
    let (letter, sharps) = if flats && sharps > 0 { (letter + 1, -1) } else { (letter, sharps) };
    Note { letter, sharps, octave: Some(m.div_euclid(12) - 1) }
}

// ---------- intervals ----------

/// Name, letters and semitones above the lower note.
pub const INTERVALS: &[(&str, i32, i32)] = &[
    ("unison", 0, 0), ("minor second", 1, 1), ("major second", 1, 2), ("minor third", 2, 3), ("major third", 2, 4), ("perfect fourth", 3, 5), ("augmented fourth", 3, 6), ("diminished fifth", 4, 6),
    ("perfect fifth", 4, 7), ("minor sixth", 5, 8), ("major sixth", 5, 9), ("minor seventh", 6, 10), ("major seventh", 6, 11), ("octave", 7, 12), ("minor ninth", 8, 13), ("major ninth", 8, 14),
    ("minor tenth", 9, 15), ("major tenth", 9, 16), ("perfect eleventh", 10, 17), ("perfect twelfth", 11, 19), ("two octaves", 14, 24),
    ("augmented unison", 0, 1), ("diminished second", 1, 0), ("augmented second", 1, 3), ("diminished third", 2, 2), ("augmented third", 2, 5), ("diminished fourth", 3, 4), ("augmented fifth", 4, 8), ("diminished sixth", 5, 7), ("augmented sixth", 5, 10), ("diminished seventh", 6, 9), ("augmented seventh", 6, 12), ("diminished octave", 7, 11),
];
pub fn interval(e: &Expr) -> Option<(&'static str, i32, i32)> {
    let t = e.as_str()?;
    INTERVALS.iter().find(|i| i.0 == t).copied()
}
/// So many semitones by the usual letters: 6 is an augmented fourth.
fn letters_for(semitones: i32) -> i32 {
    const LETTERS_UP: [i32; 12] = [0, 1, 1, 2, 2, 3, 3, 4, 5, 5, 6, 6];
    7 * semitones.div_euclid(12) + LETTERS_UP[semitones.rem_euclid(12) as usize]
}

// ---------- chords ----------

/// How a chord is written, its name in words, and its notes: letters and semitones above the root.
pub const CHORDS: &[(&str, &str, &[(i32, i32)])] = &[
    ("", "major", &[(0, 0), (2, 4), (4, 7)]), ("m", "minor", &[(0, 0), (2, 3), (4, 7)]), ("7", "dominant seventh", &[(0, 0), (2, 4), (4, 7), (6, 10)]),
    ("maj7", "major seventh", &[(0, 0), (2, 4), (4, 7), (6, 11)]), ("m7", "minor seventh", &[(0, 0), (2, 3), (4, 7), (6, 10)]), ("dim", "diminished", &[(0, 0), (2, 3), (4, 6)]),
    ("dim7", "diminished seventh", &[(0, 0), (2, 3), (4, 6), (6, 9)]), ("m7b5", "half-diminished seventh", &[(0, 0), (2, 3), (4, 6), (6, 10)]), ("aug", "augmented", &[(0, 0), (2, 4), (4, 8)]),
    ("sus4", "suspended fourth", &[(0, 0), (3, 5), (4, 7)]), ("sus2", "suspended second", &[(0, 0), (1, 2), (4, 7)]), ("6", "major sixth", &[(0, 0), (2, 4), (4, 7), (5, 9)]), ("m6", "minor sixth", &[(0, 0), (2, 3), (4, 7), (5, 9)]),
    ("5", "power chord", &[(0, 0), (4, 7)]), ("add9", "added ninth", &[(0, 0), (2, 4), (4, 7), (8, 14)]), ("madd9", "minor with an added ninth", &[(0, 0), (2, 3), (4, 7), (8, 14)]), ("6/9", "sixth with a ninth", &[(0, 0), (2, 4), (4, 7), (5, 9), (8, 14)]),
    ("9", "dominant ninth", &[(0, 0), (2, 4), (4, 7), (6, 10), (8, 14)]), ("maj9", "major ninth", &[(0, 0), (2, 4), (4, 7), (6, 11), (8, 14)]), ("m9", "minor ninth", &[(0, 0), (2, 3), (4, 7), (6, 10), (8, 14)]),
    ("mMaj7", "minor with a major seventh", &[(0, 0), (2, 3), (4, 7), (6, 11)]), ("aug7", "augmented seventh", &[(0, 0), (2, 4), (4, 8), (6, 10)]), ("7sus4", "seventh with a suspended fourth", &[(0, 0), (3, 5), (4, 7), (6, 10)]),
    ("7b5", "seventh with a flat fifth", &[(0, 0), (2, 4), (4, 6), (6, 10)]), ("7b9", "seventh with a flat ninth", &[(0, 0), (2, 4), (4, 7), (6, 10), (8, 13)]), ("7#9", "seventh with a sharp ninth", &[(0, 0), (2, 4), (4, 7), (6, 10), (8, 15)]),
    ("11", "dominant eleventh", &[(0, 0), (2, 4), (4, 7), (6, 10), (8, 14), (10, 17)]), ("m11", "minor eleventh", &[(0, 0), (2, 3), (4, 7), (6, 10), (8, 14), (10, 17)]), ("13", "dominant thirteenth", &[(0, 0), (2, 4), (4, 7), (6, 10), (8, 14), (12, 21)]),
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chord {
    pub root: Note,
    /// Its place in [`CHORDS`].
    pub sort: usize,
    pub bass: Option<Note>,
}
impl Chord {
    /// `F#m7`, `C/E`
    pub fn of(t: &str) -> Option<Chord> {
        let k = t.len().min(1) + t.get(1..)?.len() - t.get(1..)?.trim_start_matches(['#', 'b']).len();
        let (root, rest) = t.split_at(k);
        let root = Note::of(root)?;
        if let Some(sort) = CHORDS.iter().position(|c| c.0 == rest) {
            return Some(Chord { root, sort, bass: None });
        }
        let (sort, bass) = rest.split_once('/')?;
        Some(Chord { root, sort: CHORDS.iter().position(|c| c.0 == sort)?, bass: Some(Note::of(bass).filter(|n| n.octave.is_none())?) })
    }
    pub fn name(&self) -> String {
        format!("{}{}{}", self.root.name(), CHORDS[self.sort].0, self.bass.map_or(String::new(), |b| format!("/{}", b.name())))
    }
    /// From the lowest on.
    pub fn notes(&self) -> Vec<Note> {
        let v: Vec<Note> = CHORDS[self.sort].2.iter().map(|s| self.root.up(s.0, s.1)).collect();
        match self.bass { Some(b) => [b].into_iter().chain(v.into_iter().filter(|n| *n != b)).collect(), None => v }
    }
    pub fn up(&self, letters: i32, semitones: i32) -> Chord {
        Chord { root: self.root.up(letters, semitones).plainer(), bass: self.bass.map(|b| b.up(letters, semitones).plainer()), ..*self }
    }
    /// The same with places on a keyboard: the root in the fourth octave, everything else above, a bass note below.
    pub fn sounding(&self) -> Vec<i32> {
        let root = Note { octave: Some(4), ..self.root };
        let mut v: Vec<i32> = CHORDS[self.sort].2.iter().map(|s| root.midi() + s.1).collect();
        if let Some(b) = self.bass { v.insert(0, Note { octave: Some(3), ..b }.midi()) }
        v
    }
}

// ---------- scales and keys ----------

type Steps = &'static [(i32, i32)];
/// Every scale upwards, as letters and semitones above its first note.
pub const SCALES: &[(&str, Steps)] = &[
    ("major", &[(0, 0), (1, 2), (2, 4), (3, 5), (4, 7), (5, 9), (6, 11)]), ("minor", &[(0, 0), (1, 2), (2, 3), (3, 5), (4, 7), (5, 8), (6, 10)]), ("harmonic minor", &[(0, 0), (1, 2), (2, 3), (3, 5), (4, 7), (5, 8), (6, 11)]),
    ("melodic minor", &[(0, 0), (1, 2), (2, 3), (3, 5), (4, 7), (5, 9), (6, 11)]), ("dorian", &[(0, 0), (1, 2), (2, 3), (3, 5), (4, 7), (5, 9), (6, 10)]), ("phrygian", &[(0, 0), (1, 1), (2, 3), (3, 5), (4, 7), (5, 8), (6, 10)]),
    ("lydian", &[(0, 0), (1, 2), (2, 4), (3, 6), (4, 7), (5, 9), (6, 11)]), ("mixolydian", &[(0, 0), (1, 2), (2, 4), (3, 5), (4, 7), (5, 9), (6, 10)]), ("locrian", &[(0, 0), (1, 1), (2, 3), (3, 5), (4, 6), (5, 8), (6, 10)]),
    ("major pentatonic", &[(0, 0), (1, 2), (2, 4), (4, 7), (5, 9)]), ("minor pentatonic", &[(0, 0), (2, 3), (3, 5), (4, 7), (6, 10)]), ("blues", &[(0, 0), (2, 3), (3, 5), (4, 6), (4, 7), (6, 10)]),
    ("whole tone", &[(0, 0), (1, 2), (2, 4), (3, 6), (4, 8), (5, 10)]), ("chromatic", &[(0, 0), (0, 1), (1, 2), (1, 3), (2, 4), (3, 5), (3, 6), (4, 7), (4, 8), (5, 9), (5, 10), (6, 11)]),
];
/// A first note and a scale, kept as `{"D", "minor"}`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub root: Note,
    pub scale: usize,
}
impl Key {
    pub fn of(e: &Expr) -> Option<Key> {
        let [r, s] = e.args_of("List")? else { return None };
        let s = s.as_str()?;
        Some(Key { root: Note::of(r.as_str()?).filter(|n| n.octave.is_none())?, scale: SCALES.iter().position(|x| x.0 == s)? })
    }
    pub fn expr(&self) -> Expr {
        Expr::list(vec![self.root.expr(), Expr::str(SCALES[self.scale].0)])
    }
    pub fn name(&self) -> String {
        format!("{} {}", self.root.name(), SCALES[self.scale].0)
    }
    pub fn notes(&self) -> Vec<Note> {
        SCALES[self.scale].1.iter().map(|s| self.root.up(s.0, s.1)).collect()
    }
    /// Sharps in front of the staff, negative for flats. Only for major and minor.
    pub fn sharps(&self) -> i32 {
        const FIFTHS: [i32; 7] = [0, 2, 4, -1, 1, 3, 5];
        FIFTHS[self.root.letter as usize] + 7 * self.root.sharps - if self.scale == 0 { 0 } else { 3 }
    }
}
pub fn list(v: impl IntoIterator<Item = Expr>) -> Expr {
    Expr::list(v.into_iter().collect())
}
pub fn rule(a: impl Into<String>, b: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(a.into()), b])
}
pub fn names(v: &[Note]) -> String {
    v.iter().map(Note::name).collect::<Vec<_>>().join(" ")
}
pub fn note(cx: &Cx, e: &Expr) -> R<Note> {
    e.as_str().and_then(Note::of).map_or_else(|| cx.refuse(No::Input, "This needs a note, such as A4 or C#"), Ok)
}
pub fn chord(cx: &Cx, e: &Expr) -> R<Chord> {
    e.as_str().and_then(Chord::of).map_or_else(|| cx.refuse(No::Input, "This needs a chord, such as Am7 or C major"), Ok)
}
pub fn key(cx: &Cx, e: &Expr) -> R<Key> {
    Key::of(e).map_or_else(|| cx.refuse(No::Input, "This needs a key or a scale, such as D minor"), Ok)
}
fn major_or_minor(cx: &Cx, e: &Expr) -> R<Key> {
    let k = key(cx, e)?;
    if k.scale > 1 { cx.refuse(No::Unsupported, say!("This is about keys in major and minor, and {key} is another scale", key = Expr::str(said_key(e)))) } else { Ok(k) }
}

pub fn chord_notes(cx: &mut Cx, a: &[Expr]) -> R {
    let c = chord(cx, &a[0])?;
    if matches!(CHORDS[c.sort].0, "11" | "13") { cx.note("Players often leave the fifth or the ninth out") }
    Ok(Out::Done(list(c.notes().iter().map(Note::expr))))
}
pub fn scale_notes(cx: &mut Cx, a: &[Expr]) -> R {
    let k = key(cx, &a[0])?;
    match SCALES[k.scale].0 {
        "minor" => cx.note("This is the natural minor scale. The harmonic one raises the seventh note, the melodic one the sixth and the seventh on the way up"),
        "melodic minor" => cx.note("Upwards. On the way down it is the natural minor scale in classical music"),
        _ => {}
    }
    if k.notes().iter().any(|n| n.sharps.abs() > 1) {
        let other = Key { root: k.root.plain(), ..k };
        if other.root != k.root { cx.note(say!("It has double sharps or flats; {other} has the same keys on a piano", other = Expr::str(other.name()))) }
    }
    Ok(Out::Done(list(k.notes().iter().map(Note::expr))))
}
/// The chord that some notes are, with every other name that they could have.
pub fn chord_named(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args().iter().map(|e| note(cx, e)).collect::<R<Vec<_>>>()?;
    let mut set: Vec<i32> = v.iter().map(Note::class).collect();
    set.sort_unstable();
    set.dedup();
    if set.len() < 2 { return cx.refuse(No::Input, "A chord has at least two different notes") }
    let mut found: Vec<(bool, usize, Chord)> = vec![];
    for (at, root) in v.iter().enumerate().filter(|(k, n)| v[..*k].iter().all(|m| m.class() != n.class())) {
        for (sort, c) in CHORDS.iter().enumerate() {
            let mut own: Vec<i32> = c.2.iter().map(|s| (root.class() + s.1).rem_euclid(12)).collect();
            own.sort_unstable();
            if own == set {
                let bass = (at > 0).then_some(Note { octave: None, ..v[0] });
                found.push((at > 0, sort, Chord { root: Note { octave: None, ..*root }, sort, bass }));
            }
        }
    }
    // The one that stands on its root, then the commoner sort
    found.sort_by_key(|f| (f.0, f.1));
    let Some((_, _, first)) = found.first() else { return cx.refuse(No::Undefined, "These notes are none of the 29 chords that are known here") };
    if found.len() > 1 { cx.note(say!("The same notes are also called {other}", other = Expr::str(found[1..].iter().take(4).map(|f| f.2.name()).collect::<Vec<_>>().join(", ")))) }
    Ok(Out::Done(Expr::str(format!("{}, {} {}", first.name(), first.root.name(), CHORDS[first.sort].1) + &first.bass.map_or(String::new(), |b| format!(" with {} in the bass", b.name())))))
}
fn all_known(cx: &Cx, e: &Expr) -> R<Vec<Chord>> {
    e.args().iter().map(|c| chord(cx, c)).collect()
}
/// The scales that consist of just these notes; if there is none, those that have them all.
pub fn scales_of(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args().iter().map(|n| note(cx, n)).collect::<R<Vec<_>>>()?;
    let bits = |v: &[Note]| v.iter().fold(0u32, |b, n| b | 1 << n.class());
    let want = bits(&v);
    if want.count_ones() < 4 { return cx.refuse(No::Input, "Give four different notes or more: fewer belong to very many scales") }
    let (mut same, mut more) = (vec![], vec![]);
    for m in 0..12 {
        for scale in (0..SCALES.len()).filter(|k| SCALES[*k].0 != "chromatic") {
            // G# as it was given, and else Ab: a piano has one key for both
            let own = v.iter().find(|n| n.class() == m).copied().unwrap_or_else(|| by_midi(m, false));
            let flat = Key { root: Note { octave: None, ..by_midi(m, true) }, scale };
            let sharp = Key { root: Note { octave: None, ..own }, scale };
            // C# or Db: the one that spells more of the notes as they were given, and then the one with fewer signs
            let fits = |k: &Key| { let n = k.notes(); (v.iter().filter(|x| n.iter().any(|y| (y.letter, y.sharps) == (x.letter, x.sharps))).count(), std::cmp::Reverse(n.iter().map(|x| x.sharps.abs()).sum::<i32>())) };
            let k = if fits(&flat) > fits(&sharp) { flat } else { sharp };
            let has = bits(&k.notes());
            // The first note is the home more often than not
            let order = (k.root.class() != v[0].class(), scale);
            if has == want { same.push((order, k)) } else if scale < 4 && has & want == want { more.push((order, k)) }
        }
    }
    let found = if same.is_empty() { &mut more } else { &mut same };
    if found.is_empty() { return cx.refuse(No::Undefined, "None of the scales that are known here has all of these notes") }
    found.sort_by_key(|x| x.0);
    let v: Vec<Expr> = found.iter().map(|x| Expr::str(x.1.name())).collect();
    cx.note(if same.is_empty() { "Major and minor scales that have all of these notes and others beside them" } else { "Scales of just these notes, those first that begin with the first of them. Which note is the home decides, and the notes alone do not say it" });
    Ok(Out::Done(list(v)))
}
/// The keys to which all of some chords belong, those first that have the first or the last chord as their home.
pub fn key_of(cx: &mut Cx, a: &[Expr]) -> R {
    let v = all_known(cx, &a[0])?;
    if v.len() < 2 { return cx.refuse(No::Input, "This needs two chords or more: a single one belongs to several keys") }
    let mut found: Vec<(usize, Key)> = vec![];
    for root in (0..12).map(|m| Note { octave: None, ..by_midi(m, false) }) {
        for scale in 0..2 {
            let mut k = Key { root, scale };
            // Of F# and Gb the one with fewer signs
            if k.sharps().abs() > 6 { k.root = Note { octave: None, ..by_midi(k.root.midi(), k.root.sharps > 0) } }
            let own: Vec<i32> = k.notes().iter().map(Note::class).collect();
            let fits = |c: &Chord| c.notes().iter().all(|n| own.contains(&n.class()) || scale == 1 && n.class() == (root.class() + 11) % 12 && c.root.class() == (root.class() + 7) % 12);
            if v.iter().all(fits) {
                let home = |c: &Chord| c.root.class() == root.class() && matches!((scale, CHORDS[c.sort].2[1].1), (0, 4) | (1, 3));
                found.push((if home(&v[0]) { 0 } else if v.last().is_some_and(home) { 1 } else { 2 }, k));
            }
        }
    }
    found.sort_by_key(|f| (f.0, f.1.scale, f.1.sharps().abs()));
    if found.is_empty() { return cx.refuse(No::Undefined, "No major or minor key has all of these chords. A song may borrow some from another key") }
    cx.note("The chord on which a song comes to rest tells which of them it is. The one that begins or ends with its own chord stands first here");
    Ok(Out::Done(list(found.iter().map(|f| Expr::str(f.1.name())))))
}
pub fn key_signature(cx: &mut Cx, a: &[Expr]) -> R {
    let k = major_or_minor(cx, &a[0])?;
    let n = k.sharps();
    let order: [i32; 7] = [3, 0, 4, 1, 5, 2, 6];
    let mut v: Vec<Note> = order.iter().map(|l| Note { letter: *l, sharps: n.signum(), octave: None }).collect();
    if n < 0 { v.reverse() }
    if n.abs() > 7 {
        let other = Key { root: k.root.plain(), ..k };
        return cx.refuse(No::Undefined, say!("{key} would need more than seven signs, and nobody writes it. {other} sounds the same", key = Expr::str(k.name()), other = Expr::str(other.name())));
    }
    let word = if n < 0 { "flat" } else { "sharp" };
    Ok(Out::Done(Expr::str(match n.abs() { 0 => "no sharps and no flats".into(), 1 => format!("1 {word}: {}", names(&v[..1])), m => format!("{m} {word}s: {}", names(&v[..m as usize])) })))
}
/// A key by the number of its sharps, or of its flats below zero.
pub fn key_by_signs(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_i64().unwrap_or(99);
    let Ok(n) = i32::try_from(n).map_err(|_| ()).and_then(|n| if n.abs() < 8 { Ok(n) } else { Err(()) }) else { return cx.refuse(No::Input, "A key has at most seven sharps or flats") };
    // Each sharp is a fifth further up
    let root = Note { letter: 0, sharps: 0, octave: None }.up(4 * n, 7 * n);
    let minor = root.up(5, 9);
    Ok(Out::Done(Expr::str(format!("{} major or {} minor", root.name(), minor.name()))))
}
pub fn relative(cx: &mut Cx, a: &[Expr]) -> R {
    let k = major_or_minor(cx, &a[0])?;
    let r = if k.scale == 0 { Key { root: k.root.up(5, 9), scale: 1 } } else { Key { root: k.root.up(2, 3), scale: 0 } };
    cx.note("Relative keys have the same notes and another home. The parallel key has the same home and other notes");
    Ok(Out::Done(Expr::str(r.name())))
}
pub fn chords_in(cx: &mut Cx, a: &[Expr]) -> R {
    let k = major_or_minor(cx, &a[0])?;
    let n = k.notes();
    let numerals = if k.scale == 0 { ["I", "ii", "iii", "IV", "V", "vi", "vii°"] } else { ["i", "ii°", "III", "iv", "v", "VI", "VII"] };
    if k.scale == 1 { cx.note(say!("With the notes of the natural minor scale. Many songs take {fifth} in place of {plain}", fifth = Expr::str(n[4].name()), plain = Expr::str(n[4].name() + "m"))) }
    Ok(Out::Done(list((0..7).map(|i| rule(numerals[i], Expr::str(on_step(&n, i).name()))))))
}
/// The chord of three notes on a step of a scale.
fn on_step(n: &[Note], i: usize) -> Chord {
    let up = |j: usize| (n[(i + j) % 7].class() - n[i].class()).rem_euclid(12);
    let sort = CHORDS[..9].iter().position(|c| c.2.len() == 3 && c.2[1].1 == up(2) && c.2[2].1 == up(4)).unwrap_or(0);
    Chord { root: n[i], sort, bass: None }
}
/// Reads `ii`, `V7`, `bVII`, `4`: the step, how far it is moved, and the rest of the chord if the writing says it.
pub fn numeral(t: &str) -> Option<(usize, i32, Option<usize>)> {
    let moved = match t.chars().next()? { 'b' | '\u{266d}' => -1, '#' | '\u{266f}' => 1, _ => 0 };
    let t = if moved == 0 { t } else { &t[t.chars().next()?.len_utf8()..] };
    if let Some(d) = t.parse::<usize>().ok().filter(|d| (1..8).contains(d) && t.len() == 1) {
        return Some((d - 1, moved, None));
    }
    let k = t.len() - t.trim_start_matches(['I', 'V', 'i', 'v']).len();
    let (n, rest) = t.split_at(k);
    let step = ["I", "II", "III", "IV", "V", "VI", "VII"].iter().position(|x| x.eq_ignore_ascii_case(n))?;
    let low = n.chars().all(char::is_lowercase);
    if !low && !n.chars().all(char::is_uppercase) { return None }
    let sort = match (low, rest) { (false, r) => r, (true, "") => "m", (true, "7") => "m7", (true, "°" | "o" | "dim") => "dim", (true, "°7" | "o7" | "dim7") => "dim7", (true, "ø" | "ø7" | "m7b5") => "m7b5", (true, "9") => "m9", (true, "6") => "m6", _ => return None };
    Some((step, moved, Some(CHORDS.iter().position(|c| c.0 == sort)?)))
}
pub fn progression(cx: &mut Cx, a: &[Expr]) -> R {
    let k = major_or_minor(cx, &a[1])?;
    let n = k.notes();
    let mut v = vec![];
    for t in a[0].args() {
        let Some((step, moved, sort)) = t.as_str().and_then(numeral) else { return cx.refuse(No::Input, "This needs steps of a scale, such as I V vi IV or 1 5 6 4") };
        let plain = on_step(&n, step);
        v.push(Expr::str(Chord { root: n[step].up(0, moved), sort: sort.unwrap_or(plain.sort), bass: None }.name()));
    }
    Ok(Out::Done(list(v)))
}

// ---------- moving up and down ----------

/// The way from one home to another with the plainest signs there: `-3` semitones of A minor is F# minor and not Gb minor.
fn way(root: Note, minor: bool, semitones: i32) -> (i32, i32) {
    let to = root.midi() + semitones;
    let of = |flats| Key { root: Note { octave: None, ..by_midi(to, flats) }, scale: minor as usize };
    let (a, b) = (of(false), of(true));
    let to = if b.sharps().abs() < a.sharps().abs() { b.root } else { a.root };
    (letters_between(root, to, semitones), semitones)
}
fn letters_between(a: Note, b: Note, semitones: i32) -> i32 {
    // The letter is known, the octave follows from the semitones
    let near = letters_for(semitones);
    let k = b.letter - a.letter;
    (-1..=1).map(|o| k + 7 * ((near - k).div_euclid(7) + o)).min_by_key(|x| (x - near).abs()).unwrap_or(near)
}
/// `{"up", 2}` in semitones, `{"up", "perfect fifth"}`, `{{"C", "major"}, {"D", "major"}}` from one key to another.
fn moved(cx: &Cx, how: &Expr, home: Note, minor: bool) -> R<(i32, i32)> {
    let Some([a, b]) = how.args_of("List") else { return cx.refuse(No::Input, "This needs a way, such as up 2 or from C to D") };
    if let Some(p) = Key::of(a) {
        let q = key(cx, b)?;
        // The nearer way, up or down
        let s = (q.root.class() - p.root.class() + 5).rem_euclid(12) - 5;
        return Ok((letters_between(p.root, q.root, s), s));
    }
    let sign = if a.as_str() == Some("down") { -1 } else { 1 };
    if let Some(i) = interval(b) { return Ok((sign * i.1, sign * i.2)) }
    match b.as_i64() {
        Some(n) if n.abs() <= 48 => Ok(way(home, minor, sign * n as i32)),
        _ => cx.refuse(No::Input, "Notes are moved by at most four octaves, that is 48 semitones"),
    }
}
pub fn transpose_notes(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args().iter().map(|e| note(cx, e)).collect::<R<Vec<_>>>()?;
    let Some(first) = v.first() else { return cx.refuse(No::Input, "There are no notes here") };
    let (l, s) = moved(cx, &a[1], *first, false)?;
    by(cx, s);
    Ok(Out::Done(list(v.iter().map(|n| n.up(l, s).plainer().expr()))))
}
fn by(cx: &mut Cx, s: i32) {
    let n = s.abs() as i64;
    let which = if s < 0 { "lower" } else { "higher" };
    cx.note(Say::raw(format!("Everything is {n} {} {which}", if n == 1 { "semitone" } else { "semitones" })));
}
pub fn transpose_chords(cx: &mut Cx, a: &[Expr]) -> R {
    let v = all_known(cx, &a[0])?;
    let Some(first) = v.first() else { return cx.refuse(No::Input, "There are no chords here") };
    let (l, s) = moved(cx, &a[1], first.root, CHORDS[first.sort].2[1].1 == 3)?;
    by(cx, s);
    Ok(Out::Done(list(v.iter().map(|c| Expr::str(c.up(l, s).name())))))
}
pub fn capo(cx: &mut Cx, a: &[Expr]) -> R {
    let v = all_known(cx, &a[0])?;
    let Some(n) = a[1].as_i64().filter(|n| (0..=12).contains(n)) else { return cx.refuse(No::Input, "A capo sits on one of the frets 1 to 12") };
    let Some(first) = v.first() else { return cx.refuse(No::Input, "There are no chords here") };
    let (l, s) = way(first.root, CHORDS[first.sort].2[1].1 == 3, n as i32);
    cx.note("These are the chords that are heard while the hand plays the shapes that were given");
    Ok(Out::Done(list(v.iter().map(|c| Expr::str(c.up(l, s).name())))))
}
/// One shape alone, for "capo 3 G shape".
pub fn capo_one(cx: &mut Cx, a: &[Expr]) -> R {
    chord(cx, &a[0])?;
    let Out::Done(v) = capo(cx, &[list([a[0].clone()]), a[1].clone()])? else { return Ok(Out::Same) };
    Ok(Out::Done(v.args()[0].clone()))
}
pub fn capo_for(cx: &mut Cx, a: &[Expr]) -> R {
    let (to, shape) = (major_or_minor(cx, &a[0])?, major_or_minor(cx, &a[1])?);
    let n = (to.root.class() - shape.root.class()).rem_euclid(12);
    if to.scale != shape.scale { return cx.refuse(No::Input, "Both have to be major or both minor: a capo does not change that") }
    if n > 7 { cx.note("So far up the neck few guitars are easy to play; other shapes would bring the capo lower") }
    Ok(Out::Done(Expr::from(n as i64)))
}
/// Instruments whose written C is another note: letters and semitones from the written to the sounding note.
pub const TRANSPOSING: &[(&str, i32, i32)] = &[("trumpet", -1, -2), ("clarinet", -1, -2), ("clarinet in A", -2, -3), ("soprano saxophone", -1, -2), ("alto saxophone", -5, -9), ("tenor saxophone", -8, -14), ("baritone saxophone", -12, -21), ("French horn", -4, -7), ("English horn", -4, -7), ("alto flute", -3, -5), ("bass clarinet", -8, -14), ("piccolo", 7, 12), ("guitar", -7, -12), ("double bass", -7, -12)];
fn on_instrument(cx: &mut Cx, a: &[Expr], back: bool) -> R {
    let n = note(cx, &a[0])?;
    let Some(i) = TRANSPOSING.iter().find(|i| Some(i.0) == a[1].as_str()) else { return cx.refuse(No::Input, "This needs an instrument that is written in another key, such as trumpet or alto saxophone") };
    let sign = if back { -1 } else { 1 };
    Ok(Out::Done(n.up(sign * i.1, sign * i.2).plainer().expr()))
}
pub fn sounding(cx: &mut Cx, a: &[Expr]) -> R {
    on_instrument(cx, a, false)
}
pub fn written(cx: &mut Cx, a: &[Expr]) -> R {
    on_instrument(cx, a, true)
}

// ---------- between notes ----------

pub fn between(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (note(cx, &a[0])?, note(cx, &a[1])?);
    let full = p.octave.is_some() && q.octave.is_some();
    // Without octaves the second is the next such note above the first
    let (p, q) = if full { if p.midi() <= q.midi() { (p, q) } else { (q, p) } } else { (Note { octave: Some(4), ..p }, Note { octave: Some(if (q.letter, q.sharps) < (p.letter, p.sharps) { 5 } else { 4 }), ..q }) };
    let (l, s) = (q.letter - p.letter + 7 * (q.octave.unwrap_or(4) - p.octave.unwrap_or(4)), q.midi() - p.midi());
    let named = INTERVALS.iter().find(|i| (i.1, i.2) == (l, s)).map(|i| i.0.to_string()).or_else(|| (l > 7).then(|| INTERVALS.iter().find(|i| (i.1, i.2) == (l % 7, s - 12 * (l / 7))).map(|i| if i.0 == "unison" { format!("{} octaves", l / 7) } else { format!("{} and {} octave{}", i.0, l / 7, if l > 13 { "s" } else { "" }) }))?);
    let Some(named) = named else { return cx.refuse(No::Undefined, say!("There is no usual name for the interval from {a} to {b}", a = p.expr(), b = q.expr())) };
    if !full { cx.note("From the first note up to the next such note") }
    Ok(Out::Done(list([rule("interval", Expr::str(named)), rule("semitones", Expr::from(s as i64))])))
}
pub fn same(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (note(cx, &a[0])?, note(cx, &a[1])?);
    let full = p.octave.is_some() && q.octave.is_some();
    let same = if full { p.midi() == q.midi() } else { p.class() == q.class() };
    if same && (p.letter, p.sharps) != (q.letter, q.sharps) { cx.note("The same key on a piano, and two names: which one is right depends on the key of the music. A singer or a violinist may play them a little apart") }
    Ok(Out::Done(Expr::bool(same)))
}
pub fn above(cx: &mut Cx, a: &[Expr]) -> R {
    step_from(cx, a, 1)
}
pub fn below(cx: &mut Cx, a: &[Expr]) -> R {
    step_from(cx, a, -1)
}
fn step_from(cx: &mut Cx, a: &[Expr], sign: i32) -> R {
    let n = note(cx, &a[0])?;
    let Some(i) = interval(&a[1]) else { return cx.refuse(No::Input, "This needs an interval, such as a perfect fifth") };
    Ok(Out::Done(n.up(sign * i.1, sign * i.2).expr()))
}
pub fn semitones(cx: &mut Cx, a: &[Expr]) -> R {
    match interval(&a[0]) { Some(i) => Ok(Out::Done(Expr::from(i.2 as i64))), None => cx.refuse(No::Input, "This needs an interval, such as a perfect fifth") }
}
pub fn interval_of(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_i64().unwrap_or(-1);
    let v: Vec<&str> = INTERVALS[..21].iter().filter(|i| i.2 as i64 == n).map(|i| i.0).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, "Intervals have names here from 0 to 17 semitones, and for 19 and 24") }
    Ok(Out::Done(Expr::str(if n == 6 { "tritone: augmented fourth or diminished fifth".to_string() } else { v[0].into() })))
}
/// What a note is called elsewhere.
pub fn called(cx: &mut Cx, a: &[Expr]) -> R {
    let n = note(cx, &a[0])?;
    let i = n.letter as usize;
    let marks = |sharp: &str, flat: &str| match n.sharps { 1 => format!(" {sharp}"), 2 => format!(" double {sharp}"), -1 => format!(" {flat}"), -2 => format!(" double {flat}"), _ => String::new() };
    let german = match (n.letter, n.sharps) {
        (6, 0) => "H".into(),
        (6, -1) => "B".into(),
        (6, -2) => "Heses".into(),
        (l, s) if s < 0 => { let c = LETTERS[l as usize]; if matches!(c, 'A' | 'E') { format!("{c}s{}", "es".repeat(-s as usize - 1)) } else { format!("{c}{}", "es".repeat(-s as usize)) } }
        (l, s) => format!("{}{}", if l == 6 { 'H' } else { LETTERS[l as usize] }, "is".repeat(s as usize)),
    };
    let same = [-1, 0, 1].map(|d| (n.letter + d).rem_euclid(7)).into_iter().filter(|l| *l != n.letter).filter_map(|l| {
        let d = (n.class() - STEPS[l as usize] + 6).rem_euclid(12) - 6;
        (d.abs() < 2).then(|| Note { letter: l, sharps: d, octave: None }.name())
    }).collect::<Vec<_>>().join(", ");
    let mut v = vec![
        rule("English", Expr::str(format!("{}{}", LETTERS[i], marks("sharp", "flat")))), rule("German", Expr::str(german)),
        rule("in do re mi", Expr::str(format!("{}{}", ["do", "re", "mi", "fa", "sol", "la", "si"][i], marks("sharp", "flat")))),
    ];
    if !same.is_empty() { v.push(rule("the same key on a piano", Expr::str(same))) }
    if n.letter == 6 { cx.note("In German, Polish and the Scandinavian languages H is the note that is B in English, and B is Bb") }
    Ok(Out::Done(list(v)))
}
