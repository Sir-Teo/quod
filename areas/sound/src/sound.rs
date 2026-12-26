//! Sounds. One is kept as what is heard and not as thousands of numbers: `Sound[{{"sine", 440, 0, 1, 3/10}}]` is a wave, its
//! frequency in hertz, when it begins, how long it lasts, and how loud it is, from 0 to 1. The samples are worked out when
//! somebody plays it or looks at it. A recording is `Sound[samples, rate]`.
use crate::read::{hertz, secs, is_noise, is_wave, quarters, text, tuning};
use crate::theory::{chord, key, list, note, rule, Note};
use quod_area::draw::{num, Picture};
use quod_area::{Random, say, series::Series, unit, Cx, No, Out, Say, R};
use quod_expr::{Data, Expr};
use std::f64::consts::TAU;

/// Longer than this is not kept, and longer than [`PLAYED`] not worked out for the page.
const LONGEST: f64 = 600.0;
const PLAYED: f64 = 60.0;
const LOUD: f64 = 0.3;

pub fn plain(e: &Expr) -> String {
    let Some(x) = num(e) else { return e.to_string() };
    let t = format!("{x:.3}");
    t.trim_end_matches('0').trim_end_matches('.').into()
}
struct Part {
    wave: String,
    /// Where it begins and where it ends: the same but for a sweep.
    f: [f64; 2],
    start: f64,
    long: f64,
    loud: f64,
}
fn number(x: f64) -> Expr {
    // Six digits behind the point are finer than any ear, and a third of a second is no long fraction
    let r = (x * 1e6).round() / 1e6;
    if r.fract() == 0.0 && r.abs() < 1e9 { Expr::from(r as i64) } else { Expr::real(r) }
}
impl Part {
    fn of(e: &Expr) -> Option<Part> {
        let [w, f, start, long, loud] = e.args_of("List")? else { return None };
        let wave = w.as_str()?.to_string();
        let f = if let Some([a, b]) = f.args_of("List") { [num(a)?, num(b)?] } else { [num(f)?; 2] };
        let p = Part { f, start: num(start)?, long: num(long)?, loud: num(loud)?, wave };
        let known = if is_noise(w) { p.f == [0.0; 2] } else { (is_wave(w) || p.wave == "sweep" || p.wave == "bell") && p.f.iter().all(|f| (1.0..=20_000.0).contains(f)) };
        (known && p.start >= 0.0 && p.long > 0.0 && p.start + p.long <= LONGEST && (0.0..=1.0).contains(&p.loud)).then_some(p)
    }
    fn expr(&self) -> Expr {
        let f = if self.f[0] == self.f[1] { number(self.f[0]) } else { list(self.f.map(number)) };
        list([Expr::str(self.wave.as_str()), f, number(self.start), number(self.long), number(self.loud)])
    }
}
fn made(v: Vec<Part>) -> Out {
    Out::Done(Expr::call("Sound", vec![list(v.iter().map(Part::expr))]))
}
fn parts(e: &Expr) -> Option<Vec<Part>> {
    let [v] = e.args_of("Sound")? else { return None };
    if v.is_empty() || v.len() > 2000 { return None }
    v.args().iter().map(Part::of).collect()
}
fn samples(e: &Expr) -> Option<(&[f64], f64)> {
    let [v, r] = e.args_of("Sound")? else { return None };
    match v.as_packed()?.data() { Data::F64(v) => Some((v, num(r)?)), _ => None }
}
fn no<T>(cx: &Cx) -> R<T> {
    cx.refuse(No::Input, "This is no sound. play 440 Hz makes one")
}
pub fn length(e: &Expr) -> Option<f64> {
    if let Some((v, r)) = samples(e) { return Some(v.len() as f64 / r) }
    parts(e).map(|v| v.iter().map(|p| p.start + p.long).fold(0.0, f64::max))
}
pub fn short(e: &Expr) -> String {
    let s = length(e).unwrap_or(0.0);
    let long = plain(&Expr::real((s * 100.0).round() / 100.0));
    let Some(v) = parts(e) else { return format!("a recording of {long} s") };
    let one = &v[0];
    let of = match one.wave.as_str() {
        _ if v.len() > 1 => format!("a sound of {} tones", v.len()),
        w if one.f == [0.0; 2] => format!("{w} noise"),
        "sweep" => format!("a tone from {} Hz to {} Hz", plain(&number(one.f[0])), plain(&number(one.f[1]))),
        w => format!("a {} tone of {} Hz", w, plain(&number((one.f[0] * 100.0).round() / 100.0))),
    };
    format!("{of}, {long} s")
}
/// `Sound[{part, ...}]`, `Sound[{sound, sound}]` one after the other, and `Sound[samples, rate]`.
pub fn sound(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20 * a[0].len() as u64)?;
    let rate = a[1].as_i64().unwrap_or(-1);
    if rate == 0 {
        if a[0].args().first().is_some_and(|s| s.head_name() == Some("Sound")) { return join(cx, a[0].args()) }
        let e = Expr::call("Sound", vec![a[0].clone()]);
        return match parts(&e) { Some(v) => Ok(made(v)), None => cx.refuse(No::Input, "A sound is a list of tones such as {\"sine\", 440, 0, 1, 0.3}: the wave, its frequency in hertz up to 20 000, when it begins, how long it lasts in seconds, and how loud it is from 0 to 1. Samples need the number that there are in a second behind them") };
    }
    if !(1..=400_000).contains(&rate) { return cx.refuse(No::Input, "The number of samples in a second is from 1 to 400 000") }
    if a[0].len() as f64 > LONGEST * rate as f64 { return cx.refuse(No::Unsupported, "A sound can last up to ten minutes") }
    if a[0].as_packed().is_some_and(|p| matches!(p.data(), Data::F64(_))) && !a[0].is_empty() { return Ok(Out::Done(Expr::call("Sound", vec![a[0].clone(), a[1].clone()]))) }
    match (0..a[0].len()).map(|k| num(&a[0].at(k)?)).collect::<Option<Vec<_>>>() {
        Some(v) if !v.is_empty() => Ok(Out::Done(Expr::call("Sound", vec![Expr::reals(v), a[1].clone()]))),
        _ => cx.refuse(No::Input, "The samples of a sound are numbers from -1 to 1"),
    }
}
fn seconds(cx: &Cx, e: &Expr) -> R<f64> {
    match secs(e) {
        Some(t) if t > 0.0 && t <= LONGEST => Ok(t),
        _ => cx.refuse(No::Unsupported, "A sound lasts longer than nothing and up to ten minutes"),
    }
}
fn heard(cx: &mut Cx, f: f64) -> R<f64> {
    if f > 20_000.0 { return cx.refuse(No::Unsupported, "People hear up to about 20 000 Hz, and no higher tone is made here") }
    if f < 1.0 { return cx.refuse(No::Unsupported, "A tone has a frequency of 1 Hz or more") }
    if f < 30.0 { cx.note("So deep a tone is felt more than heard, and small loudspeakers do not play it") }
    if f > 12_000.0 { cx.note("Many people do not hear so high a tone. If there is nothing to hear, do not turn it up: it can be loud all the same") }
    Ok(f)
}

// ---------- making sounds ----------

pub fn tone(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, long) = (heard(cx, hertz(&a[0]).unwrap_or(0.0))?, seconds(cx, &a[1])?);
    Ok(made(vec![Part { wave: text(&a[2]).into(), f: [f; 2], start: 0.0, long, loud: LOUD }]))
}
pub fn tones(cx: &mut Cx, a: &[Expr]) -> R {
    let long = seconds(cx, &a[1])?;
    let f = a[0].args().iter().map(|f| heard(cx, hertz(f).unwrap_or(0.0))).collect::<R<Vec<_>>>()?;
    if let [p, q] = f[..] {
        let d = (p - q).abs();
        if d > 0.0 && d < 20.0 { cx.note(say!("Two tones so close together are heard as one that grows louder and softer {n} times a second", n = number((d * 100.0).round() / 100.0))) }
    }
    let loud = (0.9 / f.len() as f64).min(LOUD);
    Ok(made(f.iter().map(|f| Part { wave: "sine".into(), f: [*f; 2], start: 0.0, long, loud }).collect()))
}
pub fn noise(cx: &mut Cx, a: &[Expr]) -> R {
    let long = seconds(cx, &a[1])?;
    match text(&a[0]) {
        "white" => cx.note("White noise has the same strength at every frequency"),
        "pink" => cx.note("Pink noise has the same strength in every octave, so it falls by 3 dB from one octave to the next"),
        _ => cx.note("Brown noise falls by 6 dB from one octave to the next. It is named after Robert Brown and not after the colour"),
    }
    Ok(made(vec![Part { wave: text(&a[0]).into(), f: [0.0; 2], start: 0.0, long, loud: 0.2 }]))
}
pub fn sweep(cx: &mut Cx, a: &[Expr]) -> R {
    let f = [heard(cx, hertz(&a[0]).unwrap_or(0.0))?, heard(cx, hertz(&a[1]).unwrap_or(0.0))?];
    let long = seconds(cx, &a[2])?;
    if f[0] == f[1] { return cx.refuse(No::Input, "A sweep goes from one frequency to another") }
    cx.note("Every octave takes the same time");
    Ok(made(vec![Part { wave: "sweep".into(), f, start: 0.0, long, loud: LOUD }]))
}
fn piano(f: f64, start: f64, long: f64, loud: f64) -> Part {
    Part { wave: "plucked".into(), f: [f; 2], start, long, loud }
}
/// Equal temperament from an A4 of 440 Hz.
pub fn pitch(midi: f64) -> f64 {
    440.0 * ((midi - 69.0) / 12.0).exp2()
}
pub fn play_note(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, long) = (note(cx, &a[0])?, seconds(cx, &a[1])?);
    octave_said(cx, &n);
    let f = heard(cx, pitch(n.midi() as f64))?;
    Ok(made(vec![Part { wave: text(&a[2]).into(), f: [f; 2], start: 0.0, long, loud: LOUD }]))
}
pub fn octave_said(cx: &mut Cx, n: &Note) {
    if n.octave.is_none() { cx.note(say!("Without an octave the one from middle C upwards is taken: {note}", note = Note { octave: Some(4), ..*n }.expr())) }
}
/// Notes from the first upwards: one without an octave is the next such note above the one before.
fn climbing(v: &[Note]) -> Vec<i32> {
    let mut last = 59;
    v.iter().map(|n| {
        let m = if n.octave.is_some() { n.midi() } else { let m = n.midi(); if m < last { m + 12 * ((last - m + 11) / 12) } else { m } };
        last = m;
        m
    }).collect()
}
pub fn play_notes(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args().iter().map(|e| note(cx, e)).collect::<R<Vec<_>>>()?;
    let beat = 60.0 / num(&a[1]).unwrap_or(120.0);
    // A melody goes the near way: each note without an octave is the nearest such to the one before
    let mut last: Option<i32> = None;
    let mut out = vec![];
    for (k, n) in v.iter().enumerate() {
        let m = match (n.octave, last) { (None, Some(l)) => { let c = n.midi(); c + 12 * ((l - c) as f64 / 12.0).round() as i32 }, _ => n.midi() };
        last = Some(m);
        out.push(piano(heard(cx, pitch(m as f64))?, k as f64 * beat, 1.5 * beat, LOUD));
    }
    if v.iter().any(|n| n.octave.is_none()) { cx.note("A note without an octave is played as the one nearest to the note before it") }
    Ok(made(out))
}
pub fn play_chord(cx: &mut Cx, a: &[Expr]) -> R {
    let c = chord(cx, &a[0])?;
    let v = c.sounding();
    // First one after the other, then together
    let (step, loud) = (0.35, 0.9 / v.len() as f64 * 0.8);
    let after = step * v.len() as f64 + 0.15;
    let mut out: Vec<Part> = v.iter().enumerate().map(|(k, m)| piano(pitch(*m as f64), k as f64 * step, 0.6, LOUD)).collect();
    out.extend(v.iter().map(|m| piano(pitch(*m as f64), after, 2.0, loud.min(LOUD))));
    cx.note("First the notes one after the other, then all together");
    Ok(made(out))
}
pub fn play_chords(cx: &mut Cx, a: &[Expr]) -> R {
    let bar = 240.0 / num(&a[1]).unwrap_or(120.0);
    let mut out = vec![];
    for (k, c) in a[0].args().iter().enumerate() {
        let v = chord(cx, c)?.sounding();
        out.extend(v.iter().map(|m| piano(pitch(*m as f64), k as f64 * bar, bar, (0.7 / v.len() as f64).min(LOUD))));
    }
    cx.note("Each chord lasts four beats");
    Ok(made(out))
}
pub fn play_scale(cx: &mut Cx, a: &[Expr]) -> R {
    let k = key(cx, &a[0])?;
    let mut v = climbing(&k.notes());
    v.push(v[0] + 12);
    Ok(made(v.iter().enumerate().map(|(k, m)| piano(pitch(*m as f64), 0.35 * k as f64, 0.6, LOUD)).collect()))
}
pub fn play_interval(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(i) = crate::theory::interval(&a[0]) else { return cx.refuse(No::Input, "This needs an interval, such as a perfect fifth") };
    cx.note("From middle C: first one note after the other, then both together");
    let f = [60, 60 + i.2].map(|m| pitch(m as f64));
    Ok(made(vec![piano(f[0], 0.0, 0.8, LOUD), piano(f[1], 0.6, 0.8, LOUD), piano(f[0], 1.4, 1.8, LOUD), piano(f[1], 1.4, 1.8, LOUD)]))
}
pub fn play_strings(cx: &mut Cx, a: &[Expr]) -> R {
    let v = tuning(text(&a[0]));
    if v.is_empty() { return cx.refuse(No::Input, "This needs an instrument with strings, such as a guitar or a violin") }
    Ok(made(v.iter().enumerate().map(|(k, n)| piano(pitch(n.midi() as f64), 1.5 * k as f64, 2.0, LOUD)).collect()))
}
pub fn metronome(cx: &mut Cx, a: &[Expr]) -> R {
    let beat = 60.0 / num(&a[0]).unwrap_or(60.0);
    let Some([n, _]) = a[1].args_of("List") else { return cx.refuse(No::Input, "This needs a time signature such as 4/4") };
    let n = n.as_i64().unwrap_or(4) as usize;
    let long = seconds(cx, &a[2])?;
    let count = ((long / beat).ceil() as usize).max(1);
    if count > 2000 { return cx.refuse(No::Unsupported, "That is more than 2000 clicks. Take a shorter time") }
    cx.note("A page is no steady clock for an hour of practice: this is one sound of the length that was asked for");
    Ok(made((0..count).map(|k| Part { wave: "bell".into(), f: [if k % n == 0 { 1500.0 } else { 1000.0 }; 2], start: k as f64 * beat, long: 0.05, loud: 0.4 }).collect()))
}
/// Morse at so many words a minute: a dot lasts 1.2 s divided by it, a dash three dots.
pub fn morse(cx: &mut Cx, a: &[Expr]) -> R {
    let code = cx.value(&Expr::call("MorseCode", vec![a[0].clone()]))?;
    let Some(code) = code.as_str().map(String::from) else { return cx.refuse(No::Input, "These signs have no Morse code") };
    let Some(speed) = num(&a[1]).filter(|s| (1.0..=60.0).contains(s)) else { return cx.refuse(No::Input, "Morse is sent with 1 to 60 words a minute") };
    let dot = 1.2 / speed;
    let (mut at, mut out) = (0.0, vec![]);
    for c in code.chars() {
        let n = match c { '.' | '\u{b7}' => 1.0, '-' | '\u{2212}' | '\u{2013}' => 3.0, ' ' => { at += 2.0 * dot; continue } _ => { at += 2.0 * dot; continue } };
        out.push(Part { wave: "sine".into(), f: [600.0; 2], start: at, long: n * dot, loud: LOUD });
        at += (n + 1.0) * dot;
    }
    if out.is_empty() || at > LONGEST || out.len() > 2000 { return cx.refuse(No::Input, "This text is empty or too long to be sent") }
    cx.note(Say::raw(format!("In Morse: {code}")));
    Ok(made(out))
}
/// The two tones of each key of a telephone.
pub fn dial(cx: &mut Cx, a: &[Expr]) -> R {
    let t: Vec<char> = text(&a[0]).chars().filter(|c| !matches!(c, ' ' | '-' | '(' | ')')).collect();
    const KEYS: [&str; 4] = ["123A", "456B", "789C", "*0#D"];
    const LOW: [f64; 4] = [697.0, 770.0, 852.0, 941.0];
    const HIGH: [f64; 4] = [1209.0, 1336.0, 1477.0, 1633.0];
    let mut out = vec![];
    for (k, c) in t.iter().enumerate() {
        let Some((i, j)) = KEYS.iter().enumerate().find_map(|(i, r)| Some((i, r.find(*c)?))) else { return cx.refuse(No::Input, "A telephone has the keys 0 to 9, * and #, and A to D on some") };
        for f in [LOW[i], HIGH[j]] { out.push(Part { wave: "sine".into(), f: [f; 2], start: 0.2 * k as f64, long: 0.12, loud: LOUD }) }
    }
    if out.is_empty() || t.len() > 40 { return cx.refuse(No::Input, "This needs the keys that are pressed, up to 40 of them") }
    if let [c] = t[..] { cx.note(Say::raw(format!("The key {c} is {} Hz and {} Hz together", out[0].f[0], out[1].f[0]))) }
    Ok(made(out))
}
/// `Play[Sin[2 Pi 440 t], {t, 0, 1}]`: the values of a formula as a sound.
pub fn play_formula(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([x, lo, hi]) = a[1].args_of("List") else { return cx.refuse(No::Input, "This needs a formula and its time, as in Play[Sin[2 Pi 440 t], {t, 0, 1}]") };
    let ends = [cx.value(&Expr::call("N", vec![lo.clone()]))?, cx.value(&Expr::call("N", vec![hi.clone()]))?].map(|e| num(&e));
    let [Some(lo), Some(hi)] = ends else { return cx.refuse(No::Input, "The times are plain numbers of seconds") };
    if !(hi > lo && hi - lo <= PLAYED) { return cx.refuse(No::Unsupported, "A formula can be played for up to a minute") }
    const RATE: usize = 22_050;
    let n = ((hi - lo) * RATE as f64).round() as usize;
    cx.spend(200 * n as u64)?;
    let f = Expr::call("N", vec![a[0].clone()]);
    let program = match cx.compile(&[a[0].clone()], std::slice::from_ref(x)).or_else(|_| cx.compile(&[f], std::slice::from_ref(x))) { Ok(p) => p, Err(e) => return cx.refuse(No::Input, say!("{part} is no formula that can be played: it needs a number for every time", part = e)) };
    let v = (0..n).map(|k| program.run(&[lo + k as f64 / RATE as f64]).and_then(|v| v.first().copied()).filter(|x: &f64| x.is_finite())).collect::<Option<Vec<f64>>>();
    let Some(mut v) = v else { return cx.refuse(No::Undefined, "The formula has no value at some of these times") };
    let most = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if most > 1.0 {
        v.iter_mut().for_each(|x| *x /= most);
        cx.note("The values go beyond -1 and 1, so all of them were made smaller by the same factor");
    }
    Ok(Out::Done(Expr::call("Sound", vec![Expr::reals(v), Expr::from(RATE as i64)])))
}

// ---------- changing sounds ----------

fn all(cx: &Cx, a: &[Expr]) -> R<Vec<Vec<Part>>> {
    match a.iter().map(parts).collect::<Option<Vec<_>>>() { Some(v) => Ok(v), None => cx.refuse(No::Unsupported, "Recordings cannot be put together with other sounds yet, only tones, notes and noise") }
}
pub fn join(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut out, mut at) = (vec![], 0.0);
    for v in all(cx, a)? {
        let long = v.iter().map(|p| p.start + p.long).fold(0.0, f64::max);
        out.extend(v.into_iter().map(|p| Part { start: p.start + at, ..p }));
        at += long;
    }
    whole(cx, out, at)
}
fn whole(cx: &Cx, v: Vec<Part>, long: f64) -> R {
    if long > LONGEST || v.len() > 2000 { cx.refuse(No::Unsupported, "Together that would be longer than ten minutes or more than 2000 tones") } else { Ok(made(v)) }
}
pub fn join_two(cx: &mut Cx, a: &[Expr]) -> R {
    join(cx, a)
}
pub fn mix(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Part> = all(cx, a)?.into_iter().flatten().collect();
    whole(cx, v, 0.0)
}
pub fn repeat(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[1].as_i64().filter(|n| (1..=1000).contains(n)) else { return cx.refuse(No::Input, "A sound is repeated 1 to 1000 times") };
    if length(&a[0]).unwrap_or(0.0) * n as f64 > LONGEST { return cx.refuse(No::Unsupported, "Together that would be longer than ten minutes or more than 2000 tones") }
    join(cx, &vec![a[0].clone(); n as usize])
}
pub fn louder(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(g) = num(&a[1]).filter(|g| *g >= 0.0) else { return cx.refuse(No::Input, "This needs a factor of 0 or more: 2 makes the wave twice as high") };
    const CUT: &str = "Louder than 1 a wave would be cut off. Take a smaller factor";
    if let Some((v, r)) = samples(&a[0]) {
        if g > 1.0 && v.iter().any(|x| x.abs() * g > 1.0) { return cx.refuse(No::Unsupported, CUT) }
        return Ok(Out::Done(Expr::call("Sound", vec![Expr::reals(v.iter().map(|x| x * g).collect()), number(r)])));
    }
    let Some(mut v) = parts(&a[0]) else { return no(cx) };
    if v.iter().any(|p| p.loud * g > 1.0) { return cx.refuse(No::Unsupported, CUT) }
    v.iter_mut().for_each(|p| p.loud *= g);
    Ok(made(v))
}
pub fn shift(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut v) = parts(&a[0]) else { return cx.refuse(No::Unsupported, "The pitch of a recording cannot be changed yet, only that of tones and notes") };
    let Some(n) = num(&a[1]).filter(|n| n.abs() <= 60.0) else { return cx.refuse(No::Input, "This needs a number of semitones up to 60, below 0 for down") };
    for p in v.iter_mut().filter(|p| p.f != [0.0; 2]) {
        p.f = p.f.map(|f| f * (n / 12.0).exp2());
        for f in p.f { heard(cx, f)?; }
    }
    Ok(made(v))
}
pub fn trim(cx: &mut Cx, a: &[Expr]) -> R {
    let long = length(&a[0]).unwrap_or(0.0);
    let (Some(from), Some(to)) = (secs(&a[1]), secs(&a[2])) else { return no(cx) };
    if !(0.0 <= from && from < to && from < long) { return cx.refuse(No::Input, say!("The part has to lie inside of the sound, which lasts {t}", t = unit::quantity(number(long), "s"))) }
    let (v, rate) = render(cx, &a[0])?;
    let at = |t: f64| ((t * rate).round() as usize).min(v.len());
    Ok(Out::Done(Expr::call("Sound", vec![Expr::reals(v[at(from)..at(to)].to_vec()), number(rate)])))
}
pub fn reverse(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut v, rate) = render(cx, &a[0])?;
    v.reverse();
    Ok(Out::Done(Expr::call("Sound", vec![Expr::reals(v), number(rate)])))
}
pub fn fade(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut v, rate) = render(cx, &a[0])?;
    let t = seconds(cx, &a[1])?;
    let n = ((t * rate) as usize).min(v.len() / 2).max(1);
    let last = v.len() - 1;
    for k in 0..n {
        let g = k as f64 / n as f64;
        v[k] *= g;
        v[last - k] *= g;
    }
    Ok(Out::Done(Expr::call("Sound", vec![Expr::reals(v), number(rate)])))
}

// ---------- samples ----------

/// One period of a wave with only those overtones that are below half the sampling rate, so that nothing false is heard.
fn period(wave: &str, f: f64, rate: f64) -> Vec<f64> {
    let most = ((rate / 2.0 / f) as usize).clamp(1, 200);
    let of = |k: usize| match wave {
        "square" if k % 2 == 1 => 4.0 / std::f64::consts::PI / k as f64,
        "triangle" if k % 2 == 1 => 8.0 / std::f64::consts::PI.powi(2) / (k * k) as f64 * if k % 4 == 1 { 1.0 } else { -1.0 },
        "sawtooth" => 2.0 / std::f64::consts::PI / k as f64 * if k % 2 == 1 { 1.0 } else { -1.0 },
        _ => 0.0,
    };
    (0..2049).map(|j| (1..=most).map(|k| { let a = of(k); if a == 0.0 { 0.0 } else { a * (TAU * ((j * k) % 2048) as f64 / 2048.0).sin() } }).sum()).collect()
}
/// All samples and how many there are in a second.
fn render(cx: &mut Cx, e: &Expr) -> R<(Vec<f64>, f64)> {
    if let Some((v, r)) = samples(e) {
        cx.spend(v.len() as u64)?;
        return Ok((v.to_vec(), r));
    }
    let Some(v) = parts(e) else { return no(cx) };
    let long = length(e).unwrap_or(0.0);
    if long > PLAYED { return cx.refuse(No::Unsupported, "Only sounds of up to a minute are worked out in full. Take a shorter time") }
    let high = v.iter().any(|p| p.f[0].max(p.f[1]) > 5000.0 || p.f == [0.0; 2] || p.wave == "square" || p.wave == "sawtooth");
    let rate = if high { 44_100.0 } else { 22_050.0 };
    let n = (long * rate).round().max(1.0) as usize;
    let work: f64 = v.iter().map(|p| p.long * rate * if p.wave == "plucked" { 90.0 } else { 25.0 }).sum();
    cx.spend(work as u64 + 500_000)?;
    let _room = cx.room(8 * n as u64)?;
    let mut out = vec![0.0; n];
    for (k, p) in v.iter().enumerate() {
        let (from, count) = ((p.start * rate).round() as usize, (p.long * rate).round() as usize);
        let line = if matches!(p.wave.as_str(), "square" | "triangle" | "sawtooth") { period(&p.wave, p.f[0], rate) } else { vec![] };
        let hiss = if p.f == [0.0; 2] { rushing(&p.wave, count, k as u64) } else { vec![] };
        let (rise, fall) = ((0.008f64).min(p.long / 4.0) * rate, (0.03f64).min(p.long / 4.0) * rate);
        let turns = |t: f64| if p.f[0] == p.f[1] { p.f[0] * t } else { let r = (p.f[1] / p.f[0]).ln(); p.f[0] * p.long / r * ((t / p.long * r).exp() - 1.0) };
        for (j, x) in out.iter_mut().skip(from).take(count).enumerate() {
            let t = j as f64 / rate;
            let y = match p.wave.as_str() {
                "sine" | "sweep" => (TAU * turns(t)).sin(),
                "bell" => (TAU * turns(t)).sin() * (-60.0 * t).exp(),
                // A string: the higher overtones die away sooner
                "plucked" => (1..=6).filter(|k| p.f[0] * (*k as f64) < rate / 2.0).map(|k| { let k = k as f64; (TAU * p.f[0] * k * t).sin() / k * (-(0.9 + 1.1 * k) * t).exp() }).sum::<f64>() * 0.62,
                _ if !hiss.is_empty() => hiss[j.min(hiss.len() - 1)],
                _ => { let at = (p.f[0] * t).fract() * 2048.0; let i = at as usize; line[i] + (line[i + 1] - line[i]) * at.fract() }
            };
            // Without this a loudspeaker clicks where a tone begins and ends
            let edge = (j as f64 / rise).min((count - j) as f64 / fall).min(1.0);
            *x += p.loud * edge * y;
        }
    }
    let most = out.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if most > 1.0 { out.iter_mut().for_each(|x| *x /= most) }
    Ok((out, rate))
}
/// Noise from numbers that are the same every time.
fn rushing(colour: &str, n: usize, k: u64) -> Vec<f64> {
    let mut r = Random::new(k, "noise");
    let mut white = || 2.0 * r.unit() - 1.0;
    match colour {
        "white" => (0..n).map(|_| white()).collect(),
        // Sixteen values of which each is renewed half as often as the one before (Voss and McCartney)
        "pink" => {
            let mut rows = [0.0; 16];
            for x in &mut rows { *x = white() }
            (1..=n).map(|j| { rows[(j.trailing_zeros() as usize).min(15)] = white(); (rows.iter().sum::<f64>() + white()) / 5.0 }).map(|x| x.clamp(-1.0, 1.0)).collect()
        }
        _ => {
            let mut x = 0.0;
            (0..n).map(|_| { x = 0.998 * x + 0.06 * white(); f64::clamp(x, -1.0, 1.0) }).collect()
        }
    }
}
/// The samples as a series in time, which the functions about signals take.
pub fn data(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, rate) = render(cx, &a[0])?;
    Ok(Out::Eval(Expr::call("TimeSeries", vec![Expr::reals(v), list([Expr::from(0i64), Expr::frac(1, rate as i64)])])))
}
/// The other way: a series with even steps as a sound.
pub fn from_series(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20 * a[0].args().get(1).map_or(0, Expr::len) as u64)?;
    let Some(s) = Series::of(&a[0]) else { return no(cx) };
    let Some(rate) = s.step.map(|s| (1.0 / s).round()).filter(|r| (1.0..=400_000.0).contains(r)) else { return cx.refuse(No::Input, "A sound needs values that follow each other in equal steps, at least one a second") };
    if s.values.is_empty() || s.values.iter().any(|x| !x.is_finite()) { return cx.refuse(No::Input, "A sound needs a value at every step") }
    Ok(Out::Done(Expr::call("Sound", vec![Expr::reals(s.values), Expr::from(rate as i64)])))
}
pub fn duration(cx: &mut Cx, a: &[Expr]) -> R {
    match length(&a[0]) { Some(t) => Ok(Out::Done(unit::quantity(number(t), "s"))), None => no(cx) }
}
pub fn rate(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, r) = render(cx, &a[0])?;
    Ok(Out::Done(unit::quantity(number(r), "Hz")))
}
/// WAV: 16 bits, one channel.
pub fn wav(v: &[f64], rate: f64) -> Vec<u8> {
    let (n, rate) = (2 * v.len() as u32, rate as u32);
    let mut b = Vec::with_capacity(44 + 2 * v.len());
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    b.extend(rate.to_le_bytes());
    b.extend((2 * rate).to_le_bytes());
    b.extend(b"\x02\0\x10\0data");
    b.extend(n.to_le_bytes());
    for x in v { b.extend(((x.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes()) }
    b
}
pub fn save(cx: &mut Cx, a: &[Expr]) -> R {
    let path = text(&a[0]).to_string();
    if !path.to_lowercase().ends_with(".wav") { return cx.refuse(No::Input, "Sounds are saved as WAV, so the name of the file ends with .wav") }
    let (v, rate) = render(cx, &a[1])?;
    let b = wav(&v, rate);
    if a[2].is_sym("True") { cx.replace(&path, &b)? } else { cx.write(&path, &b)? }
    Ok(Out::Done(Expr::str(path)))
}
fn base64(b: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 { s.push(if k > c.len() { '=' } else { SIGNS[(n >> (18 - 6 * k) & 63) as usize] as char }) }
    }
    s
}

// ---------- pictures ----------

/// The whole sound: how far the wave goes up and down, and what the page needs to play it.
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, rate) = render(cx, &a[0])?;
    let long = v.len() as f64 / rate;
    let most = v.iter().fold(0.05f64, |m, x| m.max(x.abs()));
    let mut p = Picture::new([0.0, long], [-1.25 * most, 1.15 * most]).option("stretch", Expr::bool(true)).option("sound", Expr::str(base64(&wav(&v, rate))));
    p = p.line([[0.0, 0.0], [long, 0.0]], "faint", 1.0);
    let columns = 360.min(v.len());
    if v.len() <= 800 {
        p = p.line(v.iter().enumerate().map(|(k, x)| [k as f64 / rate, *x]), "series1", 1.5);
    } else {
        let part = |k: usize| &v[k * v.len() / columns..(k + 1) * v.len() / columns];
        let at = |k: usize| (k as f64 + 0.5) / columns as f64 * long;
        let up = (0..columns).map(|k| [at(k), part(k).iter().fold(0.0f64, |m, x| m.max(*x))]);
        let down = (0..columns).rev().map(|k| [at(k), part(k).iter().fold(0.0f64, |m, x| m.min(*x))]);
        p = p.area(up.chain(down).collect::<Vec<_>>(), "series1");
    }
    for k in 0..=4 {
        let t = long * k as f64 / 4.0;
        p = p.text([t, -1.22 * most], if k == 4 { format!("{} s", plain(&Expr::real(t))) } else { plain(&Expr::real(t)) }, "dim", if k == 0 { 1 } else if k == 4 { -1 } else { 0 });
    }
    Ok(Out::Done(p.say(say!("The wave of {what} over its whole length", what = Expr::str(short(&a[0])))).done()))
}
/// A few swings from where the sound is loudest, so that its shape can be seen.
pub fn closer(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, rate) = render(cx, &a[0])?;
    let low = parts(&a[0]).map_or(400.0, |p| p.iter().map(|p| if p.f == [0.0; 2] { 1000.0 } else { p.f[0].min(p.f[1]) }).fold(f64::MAX, f64::min));
    let n = ((4.0 / low * rate) as usize).clamp(8, 4000).min(v.len());
    let loudest = (0..v.len()).max_by(|a, b| v[*a].abs().total_cmp(&v[*b].abs())).unwrap_or(0);
    let from = (loudest.saturating_sub(n / 4)).min(v.len() - n);
    let part = &v[from..from + n];
    let most = part.iter().fold(0.05f64, |m, x| m.max(x.abs()));
    let long = 1000.0 * n as f64 / rate;
    let mut p = Picture::new([0.0, long], [-1.35 * most, 1.15 * most]).option("stretch", Expr::bool(true)).line([[0.0, 0.0], [long, 0.0]], "faint", 1.0);
    p = p.line(part.iter().enumerate().map(|(k, x)| [1000.0 * k as f64 / rate, *x]), "series1", 1.5);
    for k in 0..=4 {
        let t = long * k as f64 / 4.0;
        p = p.text([t, -1.32 * most], if k == 4 { format!("{t:.1} ms") } else { format!("{t:.1}") }, "dim", if k == 0 { 1 } else if k == 4 { -1 } else { 0 });
    }
    Ok(Out::Done(p.say(say!("{t} ms of the wave, drawn large", t = Expr::real((long * 10.0).round() / 10.0))).done()))
}
/// How long a note value lasts at a tempo, in quarters of a beat: used by the tables of times as well.
pub fn lasts(value: &str, bpm: f64) -> Option<f64> {
    let (p, q) = quarters(value)?;
    Some(60.0 / bpm * p as f64 / q as f64)
}
/// The rows for a table that names the notes of an instrument with their frequencies.
pub fn strings(cx: &mut Cx, a: &[Expr]) -> R {
    let v = tuning(text(&a[0]));
    if v.is_empty() { return cx.refuse(No::Input, "This needs an instrument with strings, such as a guitar or a violin") }
    cx.note("From the string that is written first, with an A4 of 440 Hz");
    let hz = |n: &Note| unit::quantity(Expr::real((pitch(n.midi() as f64) * 100.0).round() / 100.0), "Hz");
    Ok(Out::Done(list(v.iter().map(|n| rule(n.name(), hz(n))))))
}
