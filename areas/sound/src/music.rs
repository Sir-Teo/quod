//! Notes as frequencies, tempo and the length of notes, tunings, and pictures: a keyboard, the circle of fifths, a grip on a
//! guitar.
use crate::read::{hertz, secs, quarters, text, tuning};
use crate::sound::{lasts, octave_said, pitch};
use crate::theory::{by_midi, chord, interval, key, list, names, note, rule, Key, Note, CHORDS, SCALES};
use quod_area::draw::{num, Picture};
use quod_area::tables::{Column, Table};
use quod_area::{say, unit, Cx, No, Out, Say, R};
use quod_expr::Expr;
use std::f64::consts::TAU;

fn hz(f: f64) -> Expr {
    unit::quantity(round(f, 3), "Hz")
}
fn round(x: f64, places: i32) -> Expr {
    let ten = 10f64.powi(places);
    let r = (x * ten).round() / ten;
    if r.fract() == 0.0 { Expr::from(r as i64) } else { Expr::real(r) }
}
/// The frequency of A4: 440 Hz, or what somebody tunes to.
fn reference(cx: &mut Cx, e: &Expr) -> R<f64> {
    match hertz(e) { Some(a) if (380.0..=500.0).contains(&a) => Ok(a / 440.0), _ => cx.refuse(No::Input, "The A above middle C lies between 380 and 500 Hz in every tuning in use, and at 440 Hz in most") }
}
pub fn frequency(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, by) = (note(cx, &a[0])?, reference(cx, &a[1])?);
    octave_said(cx, &n);
    cx.note("In equal temperament, where each semitone multiplies the frequency by the twelfth root of 2. C4 is middle C");
    Ok(Out::Done(hz(pitch(n.midi() as f64) * by)))
}
pub fn nearest(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, by) = (hertz(&a[0]).unwrap_or(0.0), reference(cx, &a[1])?);
    let m = 69.0 + 12.0 * (f / (440.0 * by)).log2();
    if !(0.0..=135.5).contains(&m) { return cx.refuse(No::Unsupported, "Notes have names here from C-1 at 8.2 Hz up to about 20 000 Hz") }
    let n = by_midi(m.round() as i32, false);
    let off = 100.0 * (m - m.round());
    let cents = round(off, 1);
    let mut v = vec![rule("note", n.expr()), rule("cents away", cents), rule("the note itself", hz(pitch(n.midi() as f64) * by))];
    if n.sharps != 0 { v.insert(1, rule("also called", by_midi(n.midi(), n.sharps > 0).expr())) }
    if off.abs() >= 0.05 { cx.note(if off > 0.0 { "The tone is a little higher than the note. A semitone has 100 cents, and most people hear a difference from about 5" } else { "The tone is a little lower than the note. A semitone has 100 cents, and most people hear a difference from about 5" }) }
    Ok(Out::Done(list(v)))
}
pub fn midi(cx: &mut Cx, a: &[Expr]) -> R {
    let n = note(cx, &a[0])?;
    octave_said(cx, &n);
    if !(0..=127).contains(&n.midi()) { return cx.refuse(No::Undefined, "MIDI has numbers for the notes from C-1 to G9") }
    cx.note("Middle C is C4 here and has the number 60. Some makers, Yamaha among them, call the same key C3");
    Ok(Out::Done(Expr::from(n.midi() as i64)))
}
pub fn from_midi(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = a[0].as_i64().filter(|m| (0..=127).contains(m)) else { return cx.refuse(No::Input, "MIDI counts the notes from 0 to 127") };
    let n = by_midi(m as i32, false);
    Ok(Out::Done(list([rule("note", n.expr()), rule("frequency", hz(pitch(m as f64)))])))
}
pub fn piano_key(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[0].as_i64().filter(|k| (1..=88).contains(k)) else { return cx.refuse(No::Input, "A piano has the keys 1 to 88, from A0 to C8") };
    let n = by_midi(k as i32 + 20, false);
    Ok(Out::Done(list([rule("note", n.expr()), rule("frequency", hz(pitch(n.midi() as f64)))])))
}
pub fn cents(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, q] = [&a[0], &a[1]].map(|e| hertz(e).unwrap_or(0.0));
    if !(p > 0.0 && q > 0.0) { return cx.refuse(No::Input, "This needs two frequencies above 0") }
    cx.note("100 cents are a semitone, 1200 an octave");
    Ok(Out::Done(round(1200.0 * (q / p).log2(), 2)))
}
pub fn overtones(cx: &mut Cx, a: &[Expr]) -> R {
    let n = note(cx, &a[0])?;
    octave_said(cx, &n);
    let Some(count) = a[1].as_i64().filter(|n| (1..=32).contains(n)) else { return cx.refuse(No::Input, "Up to 32 overtones are listed") };
    let f = pitch(n.midi() as f64);
    let rows: Vec<(f64, Note, f64)> = (1..=count).map(|k| { let m = n.midi() as f64 + 12.0 * (k as f64).log2(); (k as f64 * f, by_midi(m.round() as i32, false), 100.0 * (m - m.round())) }).collect();
    let col = |cx: &mut Cx, name: &str, v: Vec<Expr>| Column::of(cx, name, &list(v));
    let table = vec![
        col(cx, "number", (1..=count).map(Expr::from).collect())?, col(cx, "frequency", rows.iter().map(|r| hz(r.0)).collect())?,
        col(cx, "nearest note", rows.iter().map(|r| r.1.expr()).collect())?, col(cx, "cents away", rows.iter().map(|r| Expr::from(r.2.round() as i64)).collect())?,
    ];
    cx.note("Number 1 is the note itself. A string or a pipe sounds all of these at once, and how strong each is makes the colour of the tone");
    Ok(Out::Done(Table::new(table).expr(cx)?))
}
/// The purest forms of the twelve steps, with the smallest numbers.
const JUST: [(i64, i64); 13] = [(1, 1), (16, 15), (9, 8), (6, 5), (5, 4), (4, 3), (45, 32), (3, 2), (8, 5), (5, 3), (9, 5), (15, 8), (2, 1)];
/// The pure ratio of so many semitones, octaves and all.
fn pure(semitones: i32) -> (i64, i64) {
    let (p, q) = JUST[semitones.rem_euclid(12) as usize];
    let p = p << semitones.div_euclid(12);
    if p % 2 == 0 && q % 2 == 0 { (p / 2, q / 2) } else { (p, q) }
}
fn cents_of((p, q): (i64, i64)) -> f64 {
    1200.0 * (p as f64 / q as f64).log2()
}
/// How large an interval is on a piano and in its pure form.
pub fn interval_cents(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(i) = interval(&a[0]) else { return cx.refuse(No::Input, "This needs an interval, such as a perfect fifth") };
    let piano = 100 * i.2;
    let mut v = vec![rule("on a piano, in cents", Expr::from(piano as i64))];
    if i.0.starts_with("augmented") && i.0 != "augmented fourth" || i.0.starts_with("diminished") && i.0 != "diminished fifth" {
        cx.note("100 cents are a semitone. The pure forms of augmented and diminished intervals are told in several ways, so none is given");
        return Ok(Out::Done(list(v)));
    }
    let r = pure(i.2);
    v.extend([rule("pure, in cents", round(cents_of(r), 2)), rule("pure ratio", Expr::str(format!("{}:{}", r.0, r.1))), rule("the piano is wider by", round(piano as f64 - cents_of(r), 2))]);
    cx.note("100 cents are a semitone, 1200 an octave. A piano is tuned in equal steps; an interval is pure if its frequencies are as small whole numbers");
    if matches!(i.2 % 12, 1 | 2 | 6 | 10 | 11) { cx.note("There is more than one pure form of this interval, and this is the usual one with 2, 3 and 5") }
    Ok(Out::Done(list(v)))
}
/// What is left over after twelve pure fifths, and between four of them and a pure third.
pub fn commas(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Pythagorean: by so much twelve pure fifths go beyond seven octaves. Syntonic: by so much four pure fifths go beyond two octaves and a pure major third. 100 cents are a semitone");
    Ok(Out::Done(list([("Pythagorean comma", (531_441, 524_288)), ("syntonic comma", (81, 80))].map(|(n, r)| rule(n, list([rule("cents", round(cents_of(r), 2)), rule("ratio", Expr::str(format!("{}:{}", r.0, r.1)))]))))))
}
/// How often two notes of a piano swell in a second, because their overtones miss each other a little.
pub fn interval_beats(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (note(cx, &a[0])?, note(cx, &a[1])?);
    if p.octave.is_none() || q.octave.is_none() { return cx.refuse(No::Input, "Say in which octave the notes are, such as A3 and E4: an octave higher they beat twice as fast") }
    let (low, high) = (p.midi().min(q.midi()), p.midi().max(q.midi()));
    if low == high { return cx.refuse(No::Input, "This needs two different notes") }
    let (n, d) = pure(high - low);
    let (f, g) = (pitch(low as f64), pitch(high as f64));
    cx.note(say!("Overtone {n} of the lower note and overtone {d} of the higher one would be the same if the interval were pure, {n}:{d}", n, d));
    cx.note("In equal temperament with A4 at 440 Hz. This is what a tuner of pianos counts");
    Ok(Out::Done(unit::quantity(round((n as f64 * f - d as f64 * g).abs(), 3), "Hz")))
}
/// The same twelve steps in three tunings.
pub fn tunings(cx: &mut Cx, _: &[Expr]) -> R {
    const FIFTHS: [(i64, i64); 13] = [(1, 1), (256, 243), (9, 8), (32, 27), (81, 64), (4, 3), (729, 512), (3, 2), (128, 81), (27, 16), (16, 9), (243, 128), (2, 1)];
    let names = ["unison", "minor second", "major second", "minor third", "major third", "perfect fourth", "augmented fourth", "perfect fifth", "minor sixth", "major sixth", "minor seventh", "major seventh", "octave"];
    let ratio = |v: &[(i64, i64)]| list(v.iter().map(|r| Expr::str(format!("{}:{}", r.0, r.1))));
    let cent = |v: &[(i64, i64)]| list(v.iter().map(|r| round(1200.0 * (r.0 as f64 / r.1 as f64).log2(), 1)));
    let table = [("interval", list(names.map(Expr::str))), ("just", ratio(&JUST)), ("just, cents", cent(&JUST)), ("Pythagorean", ratio(&FIFTHS)), ("Pythagorean, cents", cent(&FIFTHS)), ("equal, cents", list((0..13).map(|k| Expr::from(100 * k as i64))))]
        .into_iter().map(|(n, v)| Column::of(cx, n, &v)).collect::<R<Vec<_>>>()?;
    cx.note("Just intonation has several forms; this one takes the smallest numbers with 2, 3 and 5. Pythagoras used pure fifths only. A piano is tuned in equal steps, so its fifths are 2 cents too small and its major thirds 14 cents too large");
    Ok(Out::Done(Table::new(table).expr(cx)?))
}

// ---------- tempo ----------

fn bpm(cx: &Cx, e: &Expr) -> R<f64> {
    match num(e).filter(|x| *x > 0.0) { Some(x) => Ok(x), None => cx.refuse(No::Input, "This needs a tempo in beats per minute") }
}
fn ms(t: f64) -> Expr {
    unit::quantity(round(1000.0 * t, 2), "ms")
}
pub fn times(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bpm(cx, &a[0])?;
    let v = ["half note", "quarter note", "dotted eighth note", "eighth note", "triplet eighth note", "sixteenth note", "thirty-second note"];
    let mut rows: Vec<Expr> = v.iter().filter_map(|n| Some(rule(n.replace("triplet eighth note", "eighth note of a triplet"), ms(lasts(n, b)?)))).collect();
    rows.push(rule("bar of 4/4", unit::quantity(round(240.0 / b, 4), "s")));
    cx.note("The beat is a quarter note. These are the times to set on a delay so that its echo falls on the beat");
    Ok(Out::Done(list(rows)))
}
pub fn note_time(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bpm(cx, &a[1])?;
    match lasts(text(&a[0]), b) { Some(t) => { cx.note("The beat is a quarter note"); Ok(Out::Done(ms(t))) } None => cx.refuse(No::Input, "This needs the value of a note, such as a dotted quarter note") }
}
fn bar(cx: &Cx, e: &Expr) -> R<f64> {
    match e.args_of("List") { Some([a, b]) => match (num(a), num(b)) { (Some(a), Some(b)) => Ok(4.0 * a / b), _ => cx.refuse(No::Input, "This needs a time signature such as 4/4") }, _ => cx.refuse(No::Input, "This needs a time signature such as 4/4") }
}
fn beat_said(cx: &mut Cx, e: &Expr) {
    cx.note(say!("In {meter} with a quarter note as the beat", meter = Expr::str(crate::read::said_meter(e))));
}
pub fn bars_time(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), b, q) = (num(&a[0]).filter(|n| *n > 0.0), bpm(cx, &a[1])?, bar(cx, &a[2])?) else { return cx.refuse(No::Input, "This needs a number of bars above 0") };
    beat_said(cx, &a[2]);
    Ok(Out::Done(unit::quantity(round(n * q * 60.0 / b, 3), "s")))
}
pub fn beats_in_bar(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([n, d]) = a[0].args_of("List") else { return cx.refuse(No::Input, "This needs a time signature, such as 4/4") };
    let (n, d) = (n.as_i64().unwrap_or(4), d.as_i64().unwrap_or(4));
    let one = crate::read::VALUES.iter().find(|v| v.2 * d == 256).map_or("note", |v| v.0);
    let mut v = vec![rule("notes counted", Expr::from(n)), rule("each a", Expr::str(one))];
    // Six, nine and twelve go in groups of three
    if n > 3 && n % 3 == 0 && d >= 8 {
        let big = crate::read::VALUES.iter().find(|v| v.2 * d == 512).map_or("note", |v| v.0);
        v.push(rule("beats that are felt", Expr::from(n / 3)));
        cx.note(say!("A compound time: three {small}s make one beat, a dotted {big}. In slow music all {n} are counted", small = one, big, n));
    }
    Ok(Out::Done(list(v)))
}
pub fn bars_in(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(t), b, q) = (secs(&a[0]), bpm(cx, &a[1])?, bar(cx, &a[2])?) else { return cx.refuse(No::Input, "This needs a time") };
    beat_said(cx, &a[2]);
    Ok(Out::Done(round(t * b / 60.0 / q, 3)))
}
pub fn bpm_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), Some(t), q) = (num(&a[0]).filter(|n| *n > 0.0), secs(&a[1]).filter(|t| *t > 0.0), bar(cx, &a[2])?) else { return cx.refuse(No::Input, "This needs a number of bars and the time they take") };
    beat_said(cx, &a[2]);
    Ok(Out::Done(round(n * q * 60.0 / t, 2)))
}
/// How much higher something sounds that is played faster.
pub fn faster(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (bpm(cx, &a[0])?, bpm(cx, &a[1])?);
    cx.note("As with a record or a tape that runs at another speed. Programs can also change the tempo and leave the pitch as it is");
    Ok(Out::Done(list([rule("faster by", unit::quantity(round(100.0 * (q / p - 1.0), 2), "percent")), rule("semitones higher", round(12.0 * (q / p).log2(), 2))])))
}
/// Italian words for a tempo and the usual beats a minute, by the list in the English Wikipedia, article Tempo, read on 25 December 2026.
pub const MARKS: &[(&str, &str, i64, i64)] = &[
    ("grave", "very slow and solemn", 24, 40), ("largo", "slow and broad", 40, 66), ("larghetto", "rather slow and broad", 44, 66), ("lento", "slow", 40, 60), ("adagio", "slow with great expression", 44, 76), ("adagietto", "slightly faster than adagio", 46, 80),
    ("andante", "at a walking pace", 56, 108), ("andantino", "slightly faster than andante", 80, 108), ("moderato", "at a moderate speed", 108, 120), ("allegretto", "moderately fast", 112, 120), ("allegro", "fast and bright", 120, 156), ("vivace", "lively and fast", 156, 176),
    ("presto", "very fast", 168, 200), ("prestissimo", "extremely fast", 200, 0),
];
/// For the index: a text without one of these is none of this kind.
pub fn mark_names(f: &mut dyn FnMut(&str)) {
    MARKS.iter().for_each(|m| f(m.0))
}
pub fn read_mark(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    MARKS.iter().find(|m| m.0 == t.trim()).map(|m| Expr::str(m.0))
}
pub fn is_mark(e: &Expr) -> bool {
    MARKS.iter().any(|m| Some(m.0) == e.as_str())
}
const ROUGH: &str = "These borders are rough: composers, times and books differ";
pub fn mark(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = MARKS.iter().find(|m| Some(m.0) == a[0].as_str()) else { return cx.refuse(No::Input, "This needs a tempo marking such as allegro") };
    cx.note(ROUGH);
    Ok(Out::Done(Expr::str(if m.3 == 0 { format!("{}, {} beats per minute and more", m.1, m.2) } else { format!("{}, about {} to {} beats per minute", m.1, m.2, m.3) })))
}
pub fn marks_at(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bpm(cx, &a[0])?;
    let v: Vec<Expr> = MARKS.iter().filter(|m| b >= m.2 as f64 && (m.3 == 0 || b <= m.3 as f64)).map(|m| Expr::str(m.0)).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, "So slow a tempo has no usual name here") }
    cx.note(ROUGH);
    Ok(Out::Done(list(v)))
}
pub fn in_another(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(p), Some(q)) = (quarters(text(&a[0])), quarters(text(&a[1]))) else { return cx.refuse(No::Input, "This needs two values of notes, such as an eighth note and a half note") };
    Ok(Out::Done(Expr::frac(q.0 * p.1, q.1 * p.0)))
}
pub fn value_name(cx: &mut Cx, a: &[Expr]) -> R {
    let t = text(&a[0]);
    let Some(q) = quarters(t) else { return cx.refuse(No::Input, "This needs the value of a note, such as a quarter note or a crotchet") };
    let (look, base) = ["double-dotted ", "dotted ", "triplet "].iter().find_map(|l| Some((*l, t.strip_prefix(l)?))).unwrap_or(("", t));
    let british = crate::read::VALUES.iter().find(|v| v.0 == base).map_or("", |v| v.1);
    Ok(Out::Done(list([rule("American", Expr::str(t)), rule("British", Expr::str(format!("{look}{british}"))), rule("beats of a quarter note", Expr::frac(q.0, q.1))])))
}

// ---------- pictures ----------

const BLACK: [bool; 12] = [false, true, false, true, false, false, true, false, true, false, true, false];
fn white_place(m: i32) -> f64 {
    // The white keys before it from C on; a black key stands on the border behind the white one before it
    const AT: [f64; 12] = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0];
    7.0 * m.div_euclid(12) as f64 + AT[m.rem_euclid(12) as usize]
}
fn keyboard(cx: &Cx, v: &[(i32, String)], what: &str) -> R {
    let (lo, hi) = (v.iter().map(|x| x.0).min().unwrap_or(60), v.iter().map(|x| x.0).max().unwrap_or(71));
    let (from, to) = (lo.div_euclid(12) * 12, (hi.div_euclid(12) + 1) * 12);
    if to - from > 60 { return cx.refuse(No::Unsupported, "The picture shows up to five octaves") }
    let (from, to) = if to - from < 24 { (from, from + 24) } else { (from, to) };
    let base = white_place(from);
    let wide = white_place(to) - base;
    let mut p = Picture::new([0.0, wide], [0.0, 4.6]);
    let square = |x: f64, y: f64, w: f64, h: f64| [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
    for black in [false, true] {
        for m in (from..to).filter(|m| BLACK[m.rem_euclid(12) as usize] == black) {
            let x = white_place(m) - base;
            let on = v.iter().find(|k| k.0 == m);
            let (x, y, w, h) = if black { (x + 0.2, 1.8, 0.6, 2.7) } else { (x, 0.1, 1.0, 4.4) };
            let s = square(x, y, w, h);
            p = p.area(s, if on.is_some() { if black { "series1" } else { "tint1" } } else if black { "ink" } else { "ground" });
            p = p.line(s.into_iter().chain([s[0]]), "ink", 1.0);
            if let Some((_, name)) = on { p = p.text([x + w / 2.0, if black { 2.0 } else { 0.4 }], name, if black { "ground" } else { "ink" }, 0) }
        }
    }
    Ok(Out::Done(p.say(Say::raw(format!("The keys of a piano, with {what} marked: {}", v.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join(", ")))).done()))
}
/// Notes, the notes of a chord or those of a scale, from middle C or a little below upwards.
pub fn keys(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(c) = a[0].as_str().and_then(crate::theory::Chord::of) {
        let v: Vec<(i32, String)> = c.sounding().into_iter().zip(c.notes().iter().map(|n| n.name())).collect();
        return keyboard(cx, &v, &format!("the chord {}", c.name()));
    }
    if Key::of(&a[0]).is_some() {
        let k = key(cx, &a[0])?;
        let root = Note { octave: Some(4), ..k.root }.midi();
        let v: Vec<(i32, String)> = SCALES[k.scale].1.iter().zip(k.notes()).map(|(s, n)| (root + s.1, n.name())).collect();
        return keyboard(cx, &v, &format!("the scale {}", k.name()));
    }
    let v = a[0].args().iter().map(|e| note(cx, e)).collect::<R<Vec<_>>>()?;
    let v: Vec<(i32, String)> = v.iter().map(|n| (n.midi(), Note { octave: None, ..*n }.name())).collect();
    if v.is_empty() { return cx.refuse(No::Input, "This needs a chord, a scale or some notes") }
    keyboard(cx, &v, "these notes")
}
/// Every key beside those that differ from it in one note. The one that is asked for is marked, with its neighbours.
pub fn circle(cx: &mut Cx, a: &[Expr]) -> R {
    let k = key(cx, &a[0])?;
    if k.scale > 1 { return cx.refuse(No::Unsupported, "The circle of fifths has the keys in major and minor") }
    let mut p = Picture::new([-1.25, 1.25], [-1.25, 1.25]).circle([0.0, 0.0], 1.18, "dim", 1.0).circle([0.0, 0.0], 0.82, "faint", 1.0).circle([0.0, 0.0], 0.46, "dim", 1.0);
    let major = if k.scale == 0 { k.root } else { k.root.up(2, 3) };
    for i in 0..12i32 {
        let turn = TAU * i as f64 / 12.0;
        let at = |r: f64| [r * turn.sin(), r * turn.cos()];
        // Clockwise one sharp more; from the sixth place on it is shorter to count flats
        let n = if i < 7 { i } else { i - 12 };
        let root = Note { letter: 0, sharps: 0, octave: None }.up(4 * n, 7 * n);
        let own = root.class() == major.class();
        let near = [-1, 1].iter().any(|d| (root.class() - major.class() - 7 * d).rem_euclid(12) == 0);
        if own || near { p = p.disc(at(1.0), 0.15, if own { "tint1" } else { "tint3" }).disc(at(0.64), 0.15, if own { "tint1" } else { "tint3" }) }
        let minor = root.up(5, 9);
        p = p.text(at(1.0), root.name(), "ink", 0).text(at(0.64), format!("{}m", minor.name()), "ink", 0).text(at(0.34), if n == 0 { "0".into() } else { format!("{}{}", n.abs(), if n < 0 { "b" } else { "#" }) }, "dim", 0);
    }
    Ok(Out::Done(p.say(say!("The circle of fifths, major keys outside, minor keys inside and the number of sharps or flats in the middle. {key} is marked, with its neighbours", key = Expr::str(k.name()))).done()))
}

// ---------- grips ----------

/// Frets for each string, `None` for one that is not played: the easiest way that has all notes of the chord, no other note,
/// and the root (or the bass note) lowest on a guitar. Tried are all grips over four frets up to the ninth.
fn grip(c: &crate::theory::Chord, strings: &[Note], bass: bool) -> Option<Vec<Option<i32>>> {
    let own: Vec<i32> = c.notes().iter().map(Note::class).collect();
    let low = c.bass.unwrap_or(c.root).class();
    let open: Vec<i32> = strings.iter().map(Note::midi).collect();
    let mut best: Option<(i32, Vec<Option<i32>>)> = None;
    for from in 1..=9 {
        // For each string: silent, open, or a fret from here on that gives a note of the chord
        let choices: Vec<Vec<Option<i32>>> = open.iter().enumerate().map(|(s, m)| {
            let mut v: Vec<Option<i32>> = [0].into_iter().chain(from..from + 4).filter(|f| own.contains(&(m + f).rem_euclid(12))).map(Some).collect();
            if bass && s < 3 { v.push(None) }
            v
        }).collect();
        let mut at = vec![0usize; open.len()];
        if choices.iter().any(Vec::is_empty) { continue }
        'all: loop {
            let g: Vec<Option<i32>> = at.iter().zip(&choices).map(|(k, c)| c[*k]).collect();
            if let Some(cost) = effort(&g, &open, &own, low, bass) {
                if best.as_ref().is_none_or(|b| cost < b.0) { best = Some((cost, g)) }
            }
            let mut s = 0;
            loop {
                if s == at.len() { break 'all }
                at[s] += 1;
                if at[s] < choices[s].len() { break }
                at[s] = 0;
                s += 1;
            }
        }
    }
    best.map(|b| b.1)
}
/// How hard a grip is, or nothing if it is none: silent strings only below the played ones, four fingers with a bar.
fn effort(g: &[Option<i32>], open: &[i32], own: &[i32], low: i32, bass: bool) -> Option<i32> {
    let first = g.iter().position(Option::is_some)?;
    if g[first..].iter().any(Option::is_none) || g.len() - first < 4 { return None }
    let sound: Vec<i32> = g.iter().zip(open).filter_map(|(f, m)| Some((m + (*f)?).rem_euclid(12))).collect();
    if own.iter().any(|n| !sound.contains(n)) || bass && sound[0] != low { return None }
    let held: Vec<i32> = g.iter().flatten().copied().filter(|f| *f > 0).collect();
    let lowest = held.iter().min().copied().unwrap_or(0);
    let highest = held.iter().max().copied().unwrap_or(0);
    // A bar lies over all strings from the first one held at the lowest fret, so none of them can be open
    let at = g.iter().position(|f| *f == Some(lowest)).unwrap_or(0);
    let bar = lowest > 0 && g[at..].iter().all(|f| f.is_some_and(|f| f >= lowest)) && held.iter().filter(|f| **f == lowest).count() > 1;
    let fingers = if bar { 1 + held.iter().filter(|f| **f > lowest).count() } else { held.len() } as i32;
    if fingers > 4 { return None }
    // Neighbours of the same sound are no gain, and every silent string costs
    let doubled = g.windows(2).zip(open.windows(2)).filter(|(g, o)| matches!((g[0], g[1]), (Some(a), Some(b)) if a + o[0] == b + o[1])).count() as i32;
    Some(3 * fingers + if bar { 8 } else { 0 } + 3 * lowest + 2 * (highest - lowest) + 4 * first as i32 + 4 * doubled + held.iter().sum::<i32>())
}
fn gripped(cx: &mut Cx, a: &[Expr]) -> R<(crate::theory::Chord, Vec<Note>, Vec<Option<i32>>)> {
    let (c, strings) = (chord(cx, &a[0])?, tuning(text(&a[1])));
    cx.spend(3_000_000)?;
    if CHORDS[c.sort].2.len() > strings.len() { return cx.refuse(No::Unsupported, "This chord has more notes than the instrument has strings") }
    match grip(&c, &strings, strings.len() > 4) { Some(g) => Ok((c, strings, g)), None => cx.refuse(No::Undefined, say!("No grip with all notes of {chord} was found on the first twelve frets", chord = Expr::str(c.name()))) }
}
fn written(g: &[Option<i32>]) -> String {
    let wide = g.iter().flatten().any(|f| *f > 9);
    g.iter().map(|f| f.map_or("x".into(), |f| f.to_string())).collect::<Vec<_>>().join(if wide { " " } else { "" })
}
pub fn fingering(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, strings, g) = gripped(cx, a)?;
    cx.note(Say::raw(format!("One sign for each string, {}: the number of the fret, 0 for an open string, x for one that is not played. It is worked out from the notes, the easiest grip by a simple rule; books show others as well", names(&strings.iter().map(|n| Note { octave: None, ..*n }).collect::<Vec<_>>()))));
    Ok(Out::Done(Expr::str(written(&g))))
}
pub fn fingering_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, strings, g) = gripped(cx, a)?;
    let n = strings.len();
    let highest = g.iter().flatten().copied().max().unwrap_or(0);
    let from = if highest <= 4 { 1 } else { g.iter().flatten().copied().filter(|f| *f > 0).min().unwrap_or(1) };
    let right = n as f64 - 1.0;
    let mut p = Picture::new([-1.3, right + 1.0], [-1.0, 6.4]);
    for k in 0..n { p = p.line([[k as f64, 0.0], [k as f64, 5.0]], "dim", 1.5) }
    for k in 0..=5 { p = p.line([[0.0, k as f64], [right, k as f64]], "dim", if k == 5 && from == 1 { 5.0 } else { 1.5 }) }
    if from > 1 { p = p.text([-0.6, 4.35], from.to_string(), "ink", 0) }
    for (k, (f, s)) in g.iter().zip(&strings).enumerate() {
        let x = k as f64;
        p = match f {
            None => p.text([x, 5.35], "x", "dim", 0),
            Some(0) => p.circle([x, 5.5], 0.16, "ink", 1.5),
            Some(f) => p.disc([x, 5.5 - (f - from + 1) as f64], 0.32, "series1"),
        };
        if let Some(f) = f { p = p.text([x, -0.7], by_midi(s.midi() + f, c.root.sharps < 0).name().trim_end_matches(|c: char| c.is_ascii_digit()), "ink", 0) }
    }
    Ok(Out::Done(p.say(Say::raw(format!("How {} is held on a {}: {}. The strings from left to right, the nut at the top, the notes that sound below", c.name(), text(&a[1]), written(&g)))).done()))
}
pub fn fret(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, f) = (note(cx, &a[1])?, a[0].as_i64().unwrap_or(-1));
    if !(0..=24).contains(&f) { return cx.refuse(No::Input, "A neck has up to 24 frets") }
    let m = n.up(0, 0);
    Ok(Out::Done(if n.octave.is_some() { by_midi(m.midi() + f as i32, false).expr() } else { Note { octave: None, ..by_midi(m.midi() + f as i32, false) }.expr() }))
}
