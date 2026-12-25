//! Sound: how fast, how long, how loud; echoes, moving sources, strings and pipes. And waves on water.
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::unit::{self, number, quantity, typed};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::{PI, TAU};

const GAS: f64 = 8.314_462_618_153_24;
/// Gases that behave nearly like ideal ones: names, molar mass in g/mol (IUPAC 2021), ratio of the heat capacities by the
/// kinetic theory, 7/5 for two atoms and 5/3 for one.
const GASES: [(&str, f64, f64); 9] = [("air", 28.9652, 1.4), ("helium", 4.0026, 5.0 / 3.0), ("nitrogen", 28.014, 1.4), ("oxygen", 31.998, 1.4), ("hydrogen", 2.016, 1.4), ("neon", 20.180, 5.0 / 3.0), ("argon", 39.95, 5.0 / 3.0), ("krypton", 83.798, 5.0 / 3.0), ("xenon", 131.29, 5.0 / 3.0)];
const SOLIDS: [&str; 23] = ["steel", "iron", "aluminium", "aluminum", "copper", "glass", "wood", "concrete", "ice", "gold", "silver", "lead", "brass", "diamond", "rubber", "granite", "stone", "rock", "oak", "titanium", "solids", "a solid", "metal"];
pub fn read_medium(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = match l.as_str() { "dry air" | "atmosphere" => "air", "seawater" | "sea" | "ocean" | "salt water" | "ocean water" | "saltwater" => "sea water", "fresh water" | "freshwater" => "water", "helium gas" => "helium", "hydrogen gas" => "hydrogen", "oxygen gas" => "oxygen", l => l };
    Some(text(l)).filter(is_medium)
}
pub fn is_medium(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t == "water" || t == "sea water" || GASES.iter().any(|g| g.0 == t) || SOLIDS.contains(&t) || ["carbon dioxide", "vacuum", "space"].contains(&t))
}
pub fn read_tone(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = [" sound wave", " sound", " tone", " note", " sine wave", " wave"].iter().find_map(|w| l.strip_suffix(w)).unwrap_or(&l);
    let (n, u) = [("khz", "kHz"), ("mhz", "MHz"), ("hz", "Hz"), ("hertz", "Hz")].iter().find_map(|(w, u)| Some((l.strip_suffix(w)?.trim(), *u)))?;
    typed(&n.replace(',', "")).filter(|n| n.as_rat().is_some()).map(|n| quantity(n, u)).filter(is_tone)
}
/// Up to here it can only be sound; above it radio waves are what people ask about.
pub fn is_tone(e: &Expr) -> bool {
    is(e, "Hz") && si_of(e).is_some_and(|f| f > 0.0 && f < 1e5)
}
fn si_of(e: &Expr) -> Option<f64> {
    Some(quod_area::draw::num(&e.args_of("Quantity")?[0])? * unit::of(e)?.factor.to_f64())
}
/// In metres per second. `kelvin` is the temperature.
fn speed(cx: &mut Cx, medium: &Expr, kelvin: f64) -> R<f64> {
    let (m, t) = (medium.as_str().unwrap_or("air"), kelvin - 273.15);
    if let Some(g) = GASES.iter().find(|g| g.0 == m) {
        if !(-100.0..=200.0).contains(&t) { return cx.refuse(No::Unsupported, "The simple law of the ideal gas is good enough here from -100 to 200 °C") }
        return Ok((g.2 * GAS * kelvin / g.1 * 1000.0).sqrt());
    }
    match m {
        // Marczak (1997), pure water under the pressure of the air
        "water" if (0.0..=95.0).contains(&t) => Ok([2.787_860e-9, -1.398_845e-6, 3.287_156e-4, -5.799_136e-2, 5.038_813, 1402.385].iter().fold(0.0, |s, c| s * t + c)),
        // Medwin (1975) with 35 g of salt per kilogram, at the surface
        "sea water" if (0.0..=35.0).contains(&t) => Ok(1449.2 + 4.6 * t - 0.055 * t * t + 0.000_29 * t.powi(3)),
        "water" => cx.refuse(No::Input, "This is known here for liquid water from 0 to 95 °C"),
        "sea water" => cx.refuse(No::Input, "This is known here for sea water from 0 to 35 °C"),
        "carbon dioxide" => cx.refuse(No::Unsupported, "Carbon dioxide is not close enough to an ideal gas for the simple law, and there is no table for it here"),
        "vacuum" | "space" => cx.refuse(No::Input, "There is no sound in a vacuum: nothing is there that could swing"),
        _ => cx.refuse(No::Unsupported, "In a solid sound has several speeds: along a bar, through a block, and sideways, and they depend on how the material was made. With its stiffness and its density you get the speed along a bar: BarSoundSpeed"),
    }
}
/// How the speed is said to have come about.
fn told(cx: &mut Cx, medium: &Expr, kelvin: f64) {
    let t = of(kelvin - 273.15, 4, "degC");
    match medium.as_str().unwrap_or("air") {
        "sea water" => cx.note(say!("In sea water of {t} with 35 g of salt per kilogram, near the surface", t)),
        "water" => cx.note(say!("In pure water of {t}", t)),
        "air" => cx.note(say!("In dry air of {t}; moist air is faster by up to 0.4 %. The pressure does not matter", t)),
        g => cx.note(say!("In {g} of {t}, by the law of the ideal gas", g, t)),
    }
}
pub fn speed_of_sound(cx: &mut Cx, a: &[Expr]) -> R {
    let t = si(cx, &a[1])?;
    let v = speed(cx, &a[0], t)?;
    told(cx, &a[0], t);
    done(of(v, 4, "m/s"))
}
pub fn wavelength(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, t) = (above(cx, &a[0])?, si(cx, &a[2])?);
    let v = speed(cx, &a[1], t)?;
    told(cx, &a[1], t);
    cx.note(say!("As sound, which goes {v} there. A radio wave of this frequency is {w} long", v = of(v, 4, "m/s"), w = length(C / f, 4)));
    let l = v / f;
    done(if (0.1..1.0).contains(&l) { of(l, 4, "m") } else { length(l, 4) })
}
pub fn tone_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, t) = (above(cx, &a[0])?, si(cx, &a[2])?);
    let f = speed(cx, &a[1], t)? / l;
    told(cx, &a[1], t);
    if !(20.0..=20_000.0).contains(&f) { cx.note("People hear tones from about 20 Hz to 20 kHz, so this one is not heard") }
    done(hertz(f, 4))
}
pub fn lightning(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, t) = (above(cx, &a[0])?, si(cx, &a[1])?);
    let v = speed(cx, &text("air"), t)?;
    cx.note(say!("The flash is seen at once, and thunder goes {v} in air of {t}: about 3 seconds for a kilometre, 5 for a mile. Thunder is seldom heard from farther than 15 to 20 km. The distance is no safety: whoever hears thunder can be struck. Go into a solid house or a closed car, and stay there for 30 minutes after the last thunder", v = of(v, 4, "m/s"), t = of(t - 273.15, 4, "degC")));
    done(list(vec![rule("distance", length(v * s, 3)), rule("in miles", of(v * s / 1609.344, 3, "mi"))]))
}
pub fn thunder_delay(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, t) = (above(cx, &a[0])?, si(cx, &a[1])?);
    let v = speed(cx, &text("air"), t)?;
    cx.note(say!("Sound goes {v} in air of {t}; the flash is seen at once. Thunder is seldom heard from farther than 15 to 20 km", v = of(v, 4, "m/s"), t = of(t - 273.15, 4, "degC")));
    done(of(d / v, 3, "s"))
}
pub fn echo(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, t) = (above(cx, &a[0])?, si(cx, &a[2])?);
    let v = speed(cx, &a[1], t)?;
    told(cx, &a[1], t);
    cx.note(say!("The sound goes {v}, there and back, so half the time counts", v = of(v, 4, "m/s")));
    done(length(v * s / 2.0, 4))
}

// ---------- sources that move ----------

fn below(cx: &Cx, v: f64, c: f64) -> R<()> {
    if v < c { Ok(()) } else { cx.refuse(No::Input, "This is as fast as sound or faster. Such a source outruns its own waves, and a listener hears a boom and no shifted tone") }
}
pub fn doppler(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, v, t) = (above(cx, &a[0])?, above(cx, &a[1])?, si(cx, &a[2])?);
    let c = speed(cx, &text("air"), t)?;
    below(cx, v, c)?;
    told(cx, &text("air"), t);
    cx.note(say!("The source moves straight towards you or away from you, and you stand still. Sound goes {c}", c = of(c, 4, "m/s")));
    done(list(vec![rule("coming nearer", hertz(f / (1.0 - v / c), 4)), rule("going away", hertz(f / (1.0 + v / c), 4))]))
}
pub fn doppler_moving(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, v, t) = (above(cx, &a[0])?, above(cx, &a[1])?, si(cx, &a[2])?);
    let c = speed(cx, &text("air"), t)?;
    if v >= c { return cx.refuse(No::Input, "Who runs away as fast as sound hears nothing of what is behind") }
    told(cx, &text("air"), t);
    cx.note("The source stands still, and the listener moves straight towards it or away from it");
    done(list(vec![rule("moving towards it", hertz(f * (1.0 + v / c), 4)), rule("moving away", hertz(f * (1.0 - v / c), 4))]))
}
pub fn mach(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, t) = (above(cx, &a[0])?, si(cx, &a[1])?);
    let c = speed(cx, &text("air"), t)?;
    let m = v / c;
    cx.note(say!("In air of {t}, where sound goes {c}. High up it is colder and the same speed is a higher Mach number", t = of(t - 273.15, 4, "degC"), c = of(c, 4, "m/s")));
    let mut out = vec![rule("Mach number", digits(m, 4))];
    if m > 1.0 { out.push(rule("half angle of the cone of the boom", degrees((1.0 / m).asin(), 4))) }
    done(list(out))
}
pub fn mach_speed(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, t) = (above(cx, &a[0])?, si(cx, &a[1])?);
    let v = m * speed(cx, &text("air"), t)?;
    let high = m * speed(cx, &text("air"), 216.65)? * 3.6;
    cx.note(say!("In air of {t}. In the cold air at 11 km, -56.5 °C, it is {w}", t = of(t - 273.15, 4, "degC"), w = of(high, 4, "km/h")));
    done(list(vec![rule("speed", of(v * 3.6, 4, "km/h")), rule("in metres per second", of(v, 4, "m/s")), rule("in miles per hour", of(v / 0.44704, 4, "mph"))]))
}

// ---------- loudness ----------

/// `60 dB`, `85 dB(A)`, `60 decibels`.
pub fn read_level(t: &str) -> Option<Expr> {
    let l = low(t);
    let n = [" db(a)", "db(a)", " dba", "dba", " decibels", " decibel", " db", "db"].iter().find_map(|w| l.strip_suffix(w))?;
    number(n.trim()).map(Expr::rat).filter(is_level)
}
pub fn is_level(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| (-200.0..=250.0).contains(&r.to_f64()))
}
pub fn said_level(e: &Expr) -> String {
    format!("{e} dB")
}
/// `60 db and 63 db`, `60 + 63 + 65 decibels`: at least two.
pub fn read_levels(t: &str) -> Option<Expr> {
    let l = low(t);
    if !l.contains("db") && !l.contains("decibel") { return None }
    let v: Option<Vec<Expr>> = l.replace(" and ", ",").replace(" plus ", ",").split([',', '+']).filter(|p| !p.trim().is_empty()).map(|p| read_level(p).or_else(|| number(p.trim()).map(Expr::rat).filter(is_level))).collect();
    v.map(Expr::list).filter(is_levels)
}
/// `80 db plus 80 db` as a whole question. Decibels are no numbers that can be added.
pub fn read_sum(t: &str) -> Option<Expr> {
    let l = low(t);
    if !l.contains(" plus ") && !l.contains('+') { return None }
    read_levels(t).map(|v| Expr::call("AddLevels", vec![v]))
}
/// The call, or what comes out of it.
pub fn is_sum(e: &Expr) -> bool {
    e.args_of("AddLevels").is_some_and(|a| a.len() == 1 && is_levels(&a[0])) || e.as_str().and_then(|t| t.strip_suffix(" dB")).is_some_and(|n| number(n).is_some())
}
pub fn is_levels(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| l.len() > 1 && l.iter().all(is_level))
}
pub fn said_levels(e: &Expr) -> String {
    e.args_of("List").map_or(String::new(), |l| l.iter().map(said_level).collect::<Vec<_>>().join(" and "))
}
fn decibels(x: f64) -> Expr {
    let t = format!("{x:.2}");
    text(format!("{} dB", if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.') } else { &t }))
}
pub fn add_levels(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args().iter().map(|e| si(cx, e)).collect::<R<Vec<f64>>>()?;
    cx.note("Decibels do not add like numbers: the powers of the sounds add, which holds for sounds that have nothing to do with each other");
    done(decibels(10.0 * v.iter().map(|l| 10f64.powf(l / 10.0)).sum::<f64>().log10()))
}
pub fn many_levels(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, l) = (si(cx, &a[0])?, si(cx, &a[1])?);
    if n < 1.0 { return cx.refuse(No::Input, "This needs at least one source") }
    cx.note("Twice as many sources of the same strength are 3 dB more, ten times as many 10 dB");
    done(decibels(l + 10.0 * n.log10()))
}
pub fn level_far(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, x, y) = (si(cx, &a[0])?, above(cx, &a[1])?, above(cx, &a[2])?);
    cx.note("In the open, for a source that is small against both distances: 6 dB less for twice the distance. Walls and the ground throw sound back, so indoors it falls less. A long source such as a busy road falls by 3 dB");
    done(decibels(l - 20.0 * (y / x).log10()))
}
pub fn compare_levels(cx: &mut Cx, a: &[Expr]) -> R {
    let d = si(cx, &a[0])? - si(cx, &a[1])?;
    cx.note("How loud it seems is a rule of thumb: 10 dB more are heard as about twice as loud, for tones in the middle of the range and above 40 dB");
    done(list(vec![rule("difference", decibels(d)), rule("times the intensity", digits(10f64.powf(d / 10.0), 4)), rule("times the sound pressure", digits(10f64.powf(d / 20.0), 4)), rule("times as loud to the ear, about", digits(2f64.powf(d / 10.0), 2))]))
}
/// The quietest sound that is counted from (ISO 1683).
const PRESSURE: f64 = 2e-5;
pub fn level_means(cx: &mut Cx, a: &[Expr]) -> R {
    let l = si(cx, &a[0])?;
    cx.note("For sound in air, counted from 20 µPa and from 10^-12 W/m^2, which is about the quietest that people hear");
    done(list(vec![rule("intensity", of(10f64.powf(l / 10.0) * 1e-12, 4, "W/m^2")), rule("sound pressure", near(PRESSURE * 10f64.powf(l / 20.0), 4, &[("Pa", 1.0), ("mPa", 1e-3), ("µPa", 1e-6)]))]))
}
pub fn read_strength(t: &str) -> Option<Expr> {
    unit::read(t.trim()).filter(is_strength)
}
pub fn is_strength(e: &Expr) -> bool {
    is(e, "Pa") || is(e, "W/m^2")
}
pub fn level_of(cx: &mut Cx, a: &[Expr]) -> R {
    let x = above(cx, &a[0])?;
    let p = is(&a[0], "Pa");
    cx.note(if p { "Counted from 20 µPa, as for sound in air" } else { "Counted from 10^-12 W/m^2, as for sound in air" });
    done(decibels(if p { 20.0 * (x / PRESSURE).log10() } else { 10.0 * (x / 1e-12).log10() }))
}
/// NIDCD, the page about hearing loss from noise: names, what it is, from, to.
const LOUD: [(&str, &str, i64, i64); 6] = [
    ("conversation;talking;normal conversation;speech;speaking", "normal conversation", 60, 70),
    ("movie theater;cinema;movie;film", "a movie theater", 74, 104),
    ("motorcycle;motorbike;motorcycles;dirt bike;motorbikes", "motorcycles and dirt bikes", 80, 110),
    ("concert;concerts;rock concert;headphones;music through headphones;sporting event;sports event;stadium", "music through headphones at maximum volume, sporting events and concerts", 94, 110),
    ("siren;sirens;ambulance;police siren;fire engine;ambulance siren", "sirens", 110, 129),
    ("fireworks;firework;fireworks show", "a fireworks show", 140, 160),
];
pub fn read_loud(t: &str) -> Option<Expr> {
    let l = low(t);
    LOUD.iter().find(|r| r.0.split(';').any(|n| n == l)).map(|r| text(r.1))
}
pub fn is_loud(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| LOUD.iter().any(|r| r.1 == t))
}
fn nidcd(cx: &mut Cx) {
    source(cx, "National Institute on Deafness and Other Communication Disorders (NIH): Noise-Induced Hearing Loss", "average levels of familiar sounds".into(), "public domain, work of the US government");
}
pub fn how_loud(cx: &mut Cx, a: &[Expr]) -> R {
    nidcd(cx);
    let Some(r) = LOUD.iter().find(|r| Some(r.1) == a[0].as_str()) else { return cx.refuse(No::Input, "This sound is not in the table here") };
    cx.note(say!("For {what}, in decibels that are weighted like the ear hears; how near you are matters much", what = r.1));
    done(text(format!("{} to {} dB(A)", r.2, r.3)))
}
pub fn familiar(cx: &mut Cx, _: &[Expr]) -> R {
    nidcd(cx);
    done(list(LOUD.iter().map(|r| rule(r.1, text(format!("{} to {} dB(A)", r.2, r.3)))).collect()))
}

// ---------- strings, pipes, rooms ----------

pub fn read_line_weight(t: &str) -> Option<Expr> {
    unit::read(t.trim()).filter(is_line_weight)
}
pub fn is_line_weight(e: &Expr) -> bool {
    is(e, "kg/m")
}
pub fn string_tone(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, f, m) = (above(cx, &a[0])?, above(cx, &a[1])?, above(cx, &a[2])?);
    let v = (f / m).sqrt();
    cx.note(say!("Waves go {v} along the string. For an ideal string that is held at both ends; the overtones are twice, three times and so on as high", v = of(v, 4, "m/s")));
    done(hertz(v / (2.0 * l), 4))
}
/// The lowest tone of a string whose wave speed is known.
pub fn string_at(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, v) = (above(cx, &a[0])?, above(cx, &a[1])?);
    cx.note("For a string that is held at both ends: half a wave fits on it. The overtones are twice, three times and so on as high");
    done(hertz(v / (2.0 * l), 4))
}
/// What people hear at best, and what becomes of it with the years.
pub fn audible(cx: &mut Cx, a: &[Expr]) -> R {
    let f = above(cx, &a[0])?;
    cx.note("People hear from about 20 Hz to 20 kHz when they are young. The upper end falls with age: many adults hear nothing above 15 to 17 kHz");
    done(text(if f < 20.0 { "no: it is too low, infrasound" } else if f > 20_000.0 { "no: it is too high, ultrasound" } else if f > 15_000.0 { "only for young ears" } else { "yes" }))
}
pub fn read_pipe(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = l.strip_suffix(" pipe").or(l.strip_suffix(" tube")).unwrap_or(&l);
    Some(text(match l { "open" | "open open" | "open ended" | "open-ended" | "flute" => "open", "open at both ends" | "open on both ends" | "open at both sides" | "open at each end" => "open", "closed at one end" | "closed on one end" | "closed at the end" | "open at one end" | "closed at one side" | "stopped at one end" | "closed" | "stopped" | "half open" | "half-open" | "half closed" | "one end closed" | "gedackt" | "clarinet" => "closed", _ => return None }))
}
pub fn is_pipe(e: &Expr) -> bool {
    matches!(e.as_str(), Some("open" | "closed"))
}
pub fn pipe_tones(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, t) = (above(cx, &a[0])?, si(cx, &a[2])?);
    let c = speed(cx, &text("air"), t)?;
    let open = a[1].as_str() == Some("open");
    told(cx, &text("air"), t);
    cx.note(if open { "Open at both ends: all multiples of the lowest tone. The air swings a little beyond each open end, by about 0.6 of its radius, so a real pipe sounds somewhat lower" } else { "Closed at one end: only the odd multiples of the lowest tone, which is an octave below that of an open pipe. The air swings a little beyond the open end, by about 0.6 of its radius, so a real pipe sounds somewhat lower" });
    let (first, steps) = if open { (c / (2.0 * l), [1, 2, 3, 4]) } else { (c / (4.0 * l), [1, 3, 5, 7]) };
    done(list(steps.iter().map(|k| rule(&if *k == 1 { "lowest tone".to_string() } else { format!("{k} times") }, hertz(first * *k as f64, 4))).collect()))
}
/// `256 and 260 hz`: the unit after the second belongs to both.
pub fn read_tones(t: &str) -> Option<Expr> {
    let (a, b) = [" and ", ", ", " & "].iter().find_map(|s| t.split_once(s))?;
    let y = read_tone(b)?;
    let x = read_tone(a).or_else(|| number(a.trim()).map(|n| quantity(Expr::rat(n), y.args_of("Quantity").and_then(|q| q[1].as_str()).unwrap_or("Hz"))))?;
    Some(list(vec![x, y])).filter(is_tones)
}
pub fn is_tones(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| l.len() == 2 && l.iter().all(is_tone))
}
pub fn said_tones(e: &Expr) -> String {
    e.args_of("List").map_or(String::new(), |l| l.iter().map(|q| q.args_of("Quantity").map_or(String::new(), |q| format!("{} {}", q[0], q[1].as_str().unwrap_or("")))).collect::<Vec<_>>().join(" and "))
}
pub fn beats(cx: &mut Cx, a: &[Expr]) -> R {
    let l = a[0].args_of("List").unwrap_or(&[]);
    let (x, y) = (above(cx, &l[0])?, above(cx, &l[1])?);
    cx.note("The loudness swells and fades this many times a second. Above about 15 Hz it is heard as roughness and no longer as beats");
    done(hertz_low((x - y).abs()))
}
fn hertz_low(f: f64) -> Expr {
    if f < 1000.0 { of(f, 6, "Hz") } else { hertz(f, 6) }
}
pub fn read_standing(t: &str) -> Option<Expr> {
    if matches!(low(t).as_str(), "string" | "rope" | "guitar string" | "violin string") { Some(text("string")) } else { read_pipe(t) }
}
pub fn is_standing(e: &Expr) -> bool {
    e.as_str() == Some("string") || is_pipe(e)
}
/// The two outermost shapes of a standing wave, with its knots.
pub fn standing_plot(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1000)?;
    let what = a[0].as_str().unwrap_or("string");
    let Some(n) = a[1].as_i64().filter(|n| (1..=12).contains(n)) else { return cx.refuse(No::Input, "The number of the tone has to be a whole number from 1 to 12") };
    // Quarter waves over the length, and where the wave begins
    let (quarters, start) = match what { "string" => (2 * n, 0.0), "open" => (2 * n, PI / 2.0), _ => (2 * n - 1, 0.0) };
    let k = quarters as f64 * PI / 2.0;
    let shape = |s: f64| (0..=240).map(|i| i as f64 / 240.0).map(|x| [x, s * 0.12 * (k * x + start).sin()]).collect::<Vec<_>>();
    let mut p = Picture::new([-0.05, 1.05], [-0.24, 0.24]);
    match what {
        "string" => p = p.line([[0.0, -0.05], [0.0, 0.05]], "ink", 3.0).line([[1.0, -0.05], [1.0, 0.05]], "ink", 3.0),
        w => { p = p.line([[0.0, 0.15], [1.0, 0.15]], "ink", 2.0).line([[0.0, -0.15], [1.0, -0.15]], "ink", 2.0); if w == "closed" { p = p.line([[0.0, -0.15], [0.0, 0.15]], "ink", 2.0) } }
    }
    p = p.line(shape(1.0), "series1", 2.0).line(shape(-1.0), "series1", 1.0);
    let mut knots = 0;
    for j in 0..=quarters {
        let x = (j as f64 * PI - start) / k;
        if (-1e-9..=1.0 + 1e-9).contains(&x) { knots += 1; p = p.disc([x, 0.0], 0.008, "series2") }
    }
    let waves = Expr::frac(quarters, 4);
    let v = Expr::call("Round", vec![Expr::sym("v")]);
    let name = match what { "string" => "a string", "open" => "a pipe that is open at both ends", _ => "a pipe that is closed at one end" };
    p = p.text([0.5, -0.21], format!("{waves} wavelengths fit in"), "ink", 0).slider("number of the tone", n as f64, [1.0, 12.0], &[("#2", v)]);
    done(p.say(say!("Tone number {n} of {name}: {waves} wavelengths fit into the length. Points at rest: {knots}", n, name, waves, knots = knots as i64)).done())
}

// ---------- waves on water ----------

const G: f64 = 9.80665;
pub fn water_wave(cx: &mut Cx, a: &[Expr]) -> R {
    let l = above(cx, &a[0])?;
    let deep = a[1].is_sym("Infinity");
    let d = if deep { f64::INFINITY } else { above(cx, &a[1])? };
    if l < 0.05 { return cx.refuse(No::Unsupported, "On waves shorter than about 5 cm the surface tension pulls as well, and that is not reckoned here") }
    let x = TAU * d / l;
    let v = (G * l / TAU * x.tanh()).sqrt();
    cx.note(if deep || x > PI { "In deep water, that is deeper than half the wavelength: long waves are faster than short ones" } else { "With the depth: sqrt(g L/(2 pi) tanh(2 pi d/L))" });
    cx.note("For waves that are low against their length. A group of waves in deep water goes only half as fast");
    done(list(vec![rule("speed", of(v, 4, "m/s")), rule("in kilometres per hour", of(v * 3.6, 4, "km/h")), rule("time from crest to crest", of(l / v, 4, "s"))]))
}
pub fn tsunami(cx: &mut Cx, a: &[Expr]) -> R {
    let v = (G * above(cx, &a[0])?).sqrt();
    cx.note("The square root of g times the depth, for waves that are much longer than the water is deep, as tsunamis are. Near the coast they slow down and grow high");
    done(list(vec![rule("speed", of(v * 3.6, 3, "km/h")), rule("in metres per second", of(v, 4, "m/s"))]))
}
