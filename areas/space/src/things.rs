//! Stars, galaxies and nebulae, moons, comets and asteroids, the Sun, the Milky Way and the dwarf planets: one name, one row.
use crate::base::*;
use quod_area::{pack, say, Cx, No, Pack, R};
use quod_expr::Expr;
use std::collections::HashMap;
use std::sync::OnceLock;

/// The page fetches it when a question may name one of them.
static THINGS: Pack = pack!("../data/things.txt");
/// Its parts, each with its sources in the first line.
fn part(k: usize) -> &'static str { THINGS.text().split("\n\n").nth(k).unwrap_or("") }
pub fn stars() -> &'static str { part(0) }
pub const KM_LY: f64 = 9.4607304725808e12;
const KM_AU: f64 = 149597870.7;
/// The radius of the Sun as the IAU has fixed it (2015, Resolution B3), in km, and its mass in kg.
pub const SUN_KM: f64 = 695700.0;
const SUN_KG: f64 = 1.988416e30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort { Star, Deep, Moon, Comet, Asteroid, Other }
use Sort::*;
#[derive(Clone, Copy)]
pub struct Thing { pub sort: Sort, pub name: &'static str, also: &'static str, pub f: [&'static str; 12] }

pub fn all() -> &'static [Thing] {
    static ALL: OnceLock<Vec<Thing>> = OnceLock::new();
    ALL.get_or_init(|| {
        let of = |t: &'static str, sort: Sort| rows(t).map(move |f| Thing { sort, name: f[0], also: f[1], f });
        let deep = rows(part(1)).map(|f| Thing { sort: Deep, name: if f[2].is_empty() { f[0] } else { f[2] }, also: f[1], f });
        let small = rows(part(3)).map(|f| Thing { sort: if f[0] == "c" { Comet } else { Asteroid }, name: f[1], also: f[2], f });
        of(part(4), Other).chain(of(stars(), Star)).chain(deep).chain(of(part(2), Moon)).chain(small).collect()
    })
}
fn index() -> &'static HashMap<String, usize> {
    static BY: OnceLock<HashMap<String, usize>> = OnceLock::new();
    BY.get_or_init(|| {
        let mut m = HashMap::new();
        for (k, t) in all().iter().enumerate() {
            for n in [t.name, t.f[0]].into_iter().chain(t.also.split('|')).filter(|n| n.len() > 1) { m.entry(plain(n)).or_insert(k); }
        }
        m
    })
}
/// The word for the sort may stand before or behind: "the star vega", "titan moon", "orion nebula".
pub fn find(t: &str) -> Option<&'static Thing> {
    let p = plain(t);
    if p.is_empty() || p.len() > 60 { return None }
    let at = |p: &str| index().get(p).map(|k| &all()[*k]);
    // "Encke's comet"
    if let Some(x) = p.strip_suffix("s comet").and_then(at).filter(|x| x.sort == Comet) { return Some(x) }
    if let Some(x) = at(&p) { return Some(x) }
    [("star", Star), ("moon", Moon), ("comet", Comet), ("asteroid", Asteroid), ("galaxy", Deep), ("nebula", Deep), ("cluster", Deep)].iter().find_map(|(w, s)| {
        let r = p.strip_prefix(*w).or_else(|| p.strip_suffix(*w))?.trim();
        at(r).filter(|x| x.sort == *s).or_else(|| all().iter().find(|x| x.sort == *s && plain(x.name) == r))
    })
}
pub fn is(e: &Expr, sorts: &[Sort]) -> bool {
    e.as_str().and_then(find).is_some_and(|t| sorts.is_empty() || sorts.contains(&t.sort))
}
pub fn read(t: &str, sorts: &[Sort]) -> Option<Expr> {
    find(t).filter(|x| sorts.is_empty() || sorts.contains(&x.sort)).map(|x| text(x.name))
}
/// Words that mean something else as well, so that alone they need a word more.
const OTHER: &[&str] = &["sun", "moon", "earth moon", "atlas", "apollo", "iris", "flora", "juno", "pan", "hydra", "helene", "mimosa", "maia", "electra", "icarus", "potato", "faye", "holmes", "hartley 2", "manger", "galaxy", "luna", "lich", "ran", "musica", "libertas", "fang", "polis", "sham", "ain", "nash", "chara", "peacock", "bode", "psyche", "ida", "larissa", "pandora", "lovejoy", "ison", "hale", "olbers", "tuttle", "navi", "copernicus", "cervantes", "lmc", "smc", "1i", "2i", "3i", "eros", "duende", "styx", "mira", "proxima"];
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    all().iter().for_each(|t| t.also.split('|').chain([t.name, t.f[0]]).filter(|n| n.len() > 1).for_each(&mut *f))
}
pub fn read_alone(t: &str) -> Option<Expr> {
    let p = plain(t);
    if OTHER.contains(&p.as_str()) || p.len() < 3 && !p.starts_with('m') { return None }
    find(t).map(|x| Expr::call("SpaceFacts", vec![text(x.name)]))
}
/// A list of [`facts`], known by its second line.
pub fn is_told(e: &Expr) -> bool {
    let key = |k: usize| e.args().get(k).and_then(|r| r.args_of("Rule")).and_then(|r| r[0].as_str());
    e.args_of("SpaceFacts").is_some() || e.is_list() && key(0) == Some("name") && key(1) == Some("what it is")
}
pub fn said(e: &Expr) -> String {
    if e.is_list() { return e.to_string() }
    let first = e.args().first();
    first.and_then(|a| a.as_str().or_else(|| a.args_of("Rule")?.get(1)?.as_str())).unwrap_or("").into()
}

// ---------- what is known ----------

fn cite(cx: &mut Cx, t: &Thing) {
    match t.sort {
        Star => {
            source(cx, "IAU Catalog of Star Names", "names, constellations and brightness, compared with the list of 25 December 2026 at exopla.net/star-names", "CC BY");
            source(cx, "Wikidata", "distance, temperature, size and mass of stars", "CC0 1.0");
        }
        Deep if t.f[7] == "w" => source(cx, "Wikidata", "distance and brightness", "CC0 1.0"),
        Deep => source(cx, "NASA", "Hubble's Messier Catalog, science.nasa.gov", "public domain"),
        Moon => source(cx, "NASA/JPL Solar System Dynamics", "size, orbit and discovery of moons; periods from the satellite fact sheets of NASA", "NASA data, free to use with credit"),
        Comet | Asteroid => source(cx, "NASA/JPL Small-Body Database", "size, orbit and discovery", "NASA data, free to use with credit"),
        Other => source(cx, "NASA", "facts on the Sun, dwarf planets and the Milky Way, science.nasa.gov", "public domain"),
    }
}
/// The thing that was meant, its sources and its remark.
fn one(cx: &mut Cx, e: &Expr) -> R<&'static Thing> {
    let Some(t) = e.as_str().and_then(find) else { return cx.refuse(No::Input, say!("{e} is not in the table here, which has the best-known stars, galaxies, nebulae, moons, comets and asteroids", e)) };
    cite(cx, t);
    if t.sort == Star && !t.f[9].is_empty() { cx.note(say!("{what}", what = t.f[9])) }
    Ok(t)
}
fn number(t: &str) -> Option<f64> {
    t.parse().ok()
}
/// The facts of the bodies of their own kind: `diameter=2377 km;moons=5;discovered="1930"`.
fn others(t: &Thing) -> Vec<(&'static str, Expr)> {
    t.f[3].split(';').filter_map(|p| p.split_once('=')).map(|(k, v)| (k, match (v.strip_prefix('"'), v.split_once(' ')) {
        (Some(w), _) => text(w.trim_end_matches('"')),
        (_, Some((n, u))) => sized(n, u),
        _ => sized(v, ""),
    })).collect()
}
pub fn constellation(abbr: &str) -> &'static str {
    crate::figures::find(abbr).map_or("", |c| c.name)
}
fn light(t: &Thing) -> Option<f64> {
    number(match t.sort { Star => t.f[4], Deep => t.f[6], _ => "" })
}
/// Per second and Sun: radius and temperature give the light, against 5772 K.
pub fn shine(radius: f64, kelvin: f64) -> f64 {
    radius * radius * (kelvin / 5772.0).powi(4)
}
/// All that a row has, each with its name.
fn known(t: &Thing) -> Vec<(&'static str, Expr)> {
    let f = &t.f;
    let mut v: Vec<(&'static str, Expr)> = Vec::new();
    let mut put = |k: &'static str, given: &str, e: Expr| if !given.is_empty() { v.push((k, e)) };
    match t.sort {
        Star => {
            put("what it is", "x", text(if t.name.starts_with("Sagittarius A") { "black hole" } else if t.name == "Crab Pulsar" { "neutron star" } else { "star" }));
            put("constellation", f[2], text(constellation(f[2])));
            put("brightness", f[3], sized(f[3], ""));
            put("distance", f[4], sized(f[4], "ly"));
            put("spectral type", f[5], text(f[5]));
            put("surface temperature", f[6], sized(f[6], "K"));
            put("radius in Suns", f[7], sized(f[7], ""));
            put("mass in Suns", f[8], sized(f[8], ""));
            if let (Some(r), Some(k)) = (number(f[7]), number(f[6])) { put("light in Suns", "x", round(shine(r, k), 2)) }
        }
        Deep => {
            put("what it is", "x", text(f[3]));
            put("number", if f[2].is_empty() { "" } else { f[0] }, text(f[0]));
            put("constellation", f[4], text(constellation(f[4])));
            put("brightness", f[5], sized(f[5], ""));
            put("distance", f[6], sized(f[6], "ly"));
        }
        Moon => {
            put("what it is", "x", text(if t.name == "Moon" { "the moon of the Earth".into() } else { format!("moon of {}", f[2]) }));
            put("diameter", "x", about(2.0 * number(f[3]).unwrap_or(0.0), 4, "km"));
            put("mass", f[4], sized(f[4], "kg"));
            put("mean distance from its planet", f[5], sized(f[5], "km"));
            put("period", f[6], sized(f[6], "days"));
            put("discovered", f[7], text(format!("{} by {}", f[7], f[8])));
        }
        Comet | Asteroid => {
            put("what it is", "x", text(match t.name { "Ceres" => "dwarf planet, the largest body between Mars and Jupiter", "'Oumuamua" => "visitor from another star", "Comet Borisov" | "Comet 3I/ATLAS" => "comet from another star", _ if t.sort == Comet => "comet", _ => "asteroid" }));
            put("diameter", f[3], sized(f[3], "km"));
            put("period", f[4], sized(f[4], "yr"));
            put("nearest to the Sun", f[5], sized(f[5], "au"));
            put("mean distance from the Sun", if number(f[7]).is_some_and(|a| a > 0.0) { "x" } else { "" }, sized(f[7], "au"));
            put("one turn", f[6], sized(f[6], "h"));
            let when = day_of(f[8]);
            put("last near the Sun", f[8], text(when.map(day_text).unwrap_or_default()));
            let by = if f[11].is_empty() { String::new() } else { format!(" by {}", turned(f[11])) };
            put("discovered", f[10], text(format!("{}{by}", turned_day(f[10]))));
        }
        Other => { v.push(("what it is", text(f[2]))); v.extend(others(t)) }
    }
    v
}
/// "Piazzi, G." is said as "G. Piazzi".
fn turned(t: &str) -> String {
    t.split_once(", ").filter(|_| !t.contains(" and ")).map_or(t.into(), |(a, b)| format!("{b} {a}"))
}
fn turned_day(t: &str) -> String {
    let w: Vec<&str> = t.split(' ').collect();
    match w[..] { [y, m, d] => format!("{} {} {y}", d.trim_start_matches('0'), MONTHS.iter().find(|x| x.starts_with(m)).unwrap_or(&m)), _ => t.into() }
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let t = one(cx, &a[0])?;
    let mut v = vec![rule("name", text(t.name))];
    v.extend(known(t).into_iter().map(|(k, e)| rule(k, e)));
    done(list(v))
}

// ---------- one figure ----------

/// What people call a figure, and the names under which the lists above have it.
const ASKED: &[(&str, &[&str], &[&str])] = &[
    ("brightness", &["brightness", "magnitude", "apparent magnitude", "visual magnitude"], &["brightness"]),
    ("temperature", &["temperature", "surface temperature", "heat"], &["surface temperature"]),
    ("size", &["size", "diameter", "width"], &["diameter", "radius in Suns"]),
    ("radius", &["radius"], &["diameter", "radius in Suns"]),
    ("mass", &["mass", "weight"], &["mass", "mass in Suns"]),
    ("type", &["type", "spectral type", "spectral class", "star type", "kind", "class"], &["spectral type", "what it is"]),
    ("period", &["period", "orbital period", "orbit time", "year"], &["period", "time for one round about it", "time in which the Sun goes round once"]),
    ("discovery", &["discovery", "discoverer", "discovery date"], &["discovered"]),
    ("light", &["luminosity", "light output", "power"], &["light in Suns"]),
    ("age", &["age"], &["age"]),
    ("day", &["day length", "rotation period", "length of a day", "rotation"], &["one turn", "length of a day"]),
];
pub fn is_quality(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| ASKED.iter().any(|q| q.0 == t))
}
pub fn read_quality(t: &str) -> Option<Expr> {
    let p = plain(t);
    ASKED.iter().find(|q| q.1.contains(&p.as_str())).map(|q| text(q.0))
}
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let t = one(cx, &a[0])?;
    let want = a[1].as_str().unwrap_or("");
    let Some(q) = ASKED.iter().find(|q| q.0 == want) else { return cx.refuse(No::Input, "Ask for the brightness, temperature, size, mass, type, period, discovery, light or age") };
    if want == "mass" && t.sort == Deep || want == "size" && t.sort == Deep { return cx.refuse(No::Unsupported, say!("There is no figure for the {q} of {n} here", q = want, n = t.name)) }
    let have = known(t);
    let Some((k, v)) = q.2.iter().find_map(|k| have.iter().find(|h| h.0 == *k)) else {
        return cx.refuse(No::Unsupported, match (want, t.sort) {
            ("discovery", Star | Other) => say!("{n} was seen before anybody wrote such things down, or the table has no name for it", n = t.name),
            _ => say!("There is no figure for the {q} of {n} here", q = want, n = t.name),
        });
    };
    let v = v.clone();
    match (want, *k) {
        ("brightness", _) => cx.note(seen(number(if t.sort == Star { t.f[3] } else { t.f[5] }).unwrap_or(0.0))),
        ("size" | "radius", "radius in Suns") => {
            let r = number(t.f[7]).unwrap_or(0.0);
            cx.note(say!("Its radius is {r} times that of the Sun", r = v));
            return done(about(r * SUN_KM * if want == "size" { 2.0 } else { 1.0 }, 3, "km"));
        }
        ("radius", _) => return done(Expr::call("Quantity", vec![Expr::call("Divide", vec![v.args()[0].clone(), Expr::from(2)]), v.args()[1].clone()])).map(|o| match o { quod_area::Out::Done(e) => quod_area::Out::Eval(e), o => o }),
        ("mass", "mass in Suns") => {
            let m = number(t.f[8]).unwrap_or(0.0);
            cx.note(say!("That is {m} times the mass of the Sun", m = v));
            return done(about(m * SUN_KG, 3, "kg"));
        }
        ("temperature", _) if t.name == "Sun" => cx.note("That is the surface that we see. In the middle it is about 15 million degrees Celsius"),
        ("light", _) => cx.note("Times the light of the Sun, from its radius and its temperature, so only roughly"),
        _ => {}
    }
    done(v)
}
/// What a brightness means for the eye.
pub fn seen(m: f64) -> &'static str {
    match m {
        m if m < 1.5 => "Smaller numbers are brighter. This is among the brightest in the night sky",
        m if m < 4.0 => "Smaller numbers are brighter. This is seen from a town",
        m if m < 6.0 => "Smaller numbers are brighter. This is seen without help where the night is really dark",
        m if m < 9.5 => "Smaller numbers are brighter. This needs binoculars",
        _ => "Smaller numbers are brighter. This needs a telescope",
    }
}
pub fn distance(cx: &mut Cx, a: &[Expr]) -> R {
    let t = one(cx, &a[0])?;
    if let Some(ly) = light(t) {
        if ly > 1e8 { cx.note("By the time that its light was on the way, in a universe that grows") } else if t.sort == Deep { cx.note("Distances of this kind are known to some per cent") }
        let given = if t.sort == Star { t.f[4] } else { t.f[6] };
        let when = rule("its light left", text(format!("{} years ago", said_big(ly))));
        return done(list(vec![rule("distance", sized(given, "ly")), rule("in km", about(ly * KM_LY, 3, "km")), rule("in miles", about(ly * KM_LY / 1.609344, 3, "miles")), when]));
    }
    match t.sort {
        Star | Deep => cx.refuse(No::Unsupported, say!("There is no distance of {n} here", n = t.name)),
        Moon if t.name == "Moon" => { cx.note("On average. It goes from about 356,500 to 406,700 km"); done(sized(t.f[5], "km")) }
        Moon => { cx.note(say!("From {p}, on average. From the Earth it changes all the time", p = t.f[2])); done(sized(t.f[5], "km")) }
        Comet | Asteroid => {
            let Some(q) = number(t.f[5]) else { return cx.refuse(No::Unsupported, "There is no orbit of it here") };
            cx.note("Its distance from the Earth changes every day and is not worked out here. This is its orbit around the Sun");
            let mut v = vec![rule("nearest to the Sun", sized(t.f[5], "au"))];
            if let Some(far) = number(t.f[7]).filter(|a| *a > 0.0).map(|a| 2.0 * a - q) { v.push(rule("farthest from the Sun", about(far, 3, "au"))) }
            done(list(v))
        }
        Other if t.name == "Sun" => { cx.note("On average"); done(about(KM_AU, 4, "km")) }
        Other => match others(t).into_iter().find(|o| o.0.starts_with("mean distance")) {
            Some((_, v)) => { cx.note("From the Sun, on average. From the Earth it is up to one astronomical unit more or less"); let au = float(&v.args()[0]).unwrap_or(0.0); done(list(vec![rule("mean distance from the Sun", v), rule("in km", about(au * KM_AU, 3, "km"))])) }
            None => cx.refuse(No::Undefined, "We live in it: the Sun is about 26,000 light years from the middle of the Milky Way"),
        },
    }
}
/// 2500000 is said as "2.5 million".
fn said_big(x: f64) -> String {
    let (n, w) = if x >= 1e9 { (x / 1e9, " billion") } else if x >= 1e6 { (x / 1e6, " million") } else { (x, "") };
    if w.is_empty() && x >= 1000.0 { let i = x.round() as i64; return format!("{},{:03}", i / 1000, i % 1000) }
    let t = format!("{n:.1}");
    format!("{}{w}", t.strip_suffix(".0").unwrap_or(&t))
}
/// How long a journey there would take at a speed.
pub fn journey(cx: &mut Cx, a: &[Expr]) -> R {
    let t = one(cx, &a[0])?;
    let Some(v) = si(&a[1]).filter(|v| *v > 0.0) else { return cx.refuse(No::Input, "This needs a speed, such as 17 km/s") };
    if v > 299792458.0 { return cx.refuse(No::Undefined, "Nothing travels faster than light") }
    let km = match (light(t), t.name) { (Some(ly), _) => ly * KM_LY, (_, "Moon") => 384400.0, (_, "Sun") => KM_AU, _ => return cx.refuse(No::Unsupported, say!("There is no fixed distance of {n} here", n = t.name)) };
    let days = km * 1000.0 / v / 86400.0;
    cx.note("At this speed all the way, without start and landing, by the clocks on the Earth");
    done(if days > 730.0 { about(days / 365.25, 3, "yr") } else if days > 2.0 { about(days, 3, "days") } else { about(days * 24.0, 3, "h") })
}
pub fn in_constellation(cx: &mut Cx, a: &[Expr]) -> R {
    let t = one(cx, &a[0])?;
    let c = match t.sort { Star => t.f[2], Deep => t.f[4], _ => return cx.refuse(No::Undefined, say!("{n} moves through the constellations", n = t.name)) };
    let c = crate::figures::find(c).ok_or(()).or_else(|()| cx.refuse(No::Unsupported, "The table has no constellation for it"))?;
    cx.note(say!("In English {what}", what = c.english));
    done(text(c.name))
}

// ---------- the first of a kind ----------

type Rank = (&'static str, &'static [&'static str], &'static [&'static str]);
/// A name, the words that say how, and what is ordered.
const RANKS: &[Rank] = &[
    ("brightest stars", &["brightest"], &["star"]),
    ("nearest stars", &["nearest", "closest"], &["star"]),
    ("largest stars", &["largest", "biggest"], &["star"]),
    ("heaviest stars", &["heaviest", "most massive"], &["star"]),
    ("hottest stars", &["hottest"], &["star"]),
    ("nearest galaxies", &["nearest", "closest"], &["galaxy"]),
    ("brightest galaxies", &["brightest"], &["galaxy"]),
    ("nearest nebulae", &["nearest", "closest"], &["nebula"]),
    ("brightest nebulae", &["brightest"], &["nebula"]),
    ("largest moons", &["largest", "biggest"], &["moon"]),
    ("largest asteroids", &["largest", "biggest"], &["asteroid"]),
    ("largest comets", &["largest", "biggest"], &["comet"]),
    ("largest constellations", &["largest", "biggest"], &["constellation"]),
    ("smallest constellations", &["smallest"], &["constellation"]),
];
pub fn is_rank(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| RANKS.iter().any(|r| r.0 == t))
}
fn singular(w: &str) -> &str {
    match w { "galaxies" => "galaxy", "nebulae" | "nebulas" => "nebula", w => w.strip_suffix('s').unwrap_or(w) }
}
/// For the index: a text without one of these is none of this kind.
pub fn ranked(f: &mut dyn FnMut(&str)) {
    RANKS.iter().flat_map(|r| r.2).chain([&"nebulae"]).for_each(|w| f(w))
}
/// "the brightest star in the night sky", "10 nearest stars", "second largest moon", "five largest asteroids".
pub fn read_rank(t: &str) -> Option<Expr> {
    const NTH: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    const MANY: [&str; 10] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    let p = plain(t);
    let mut w: Vec<&str> = p.split(' ').collect();
    while w.first().is_some_and(|x| matches!(*x, "what" | "which" | "whats" | "is" | "are" | "s" | "the" | "list" | "of" | "show" | "me" | "name" | "top")) { w.remove(0); }
    // "which galaxy is closest to us"
    if w.len() > 2 && matches!(w[1], "is" | "are") && RANKS.iter().any(|r| r.2.contains(&singular(w[0]))) { w.remove(1); if w[1] == "the" { w.remove(1); } if w.len() > 1 { w.swap(0, 1) } }
    let (mut n, mut nth) = (None, None);
    if let Some(k) = NTH.iter().position(|x| Some(x) == w.first()) { nth = Some(k + 1) } else if let Some(k) = MANY.iter().position(|x| Some(x) == w.first()) { n = Some(k + 1) } else if let Some(k) = w.first().and_then(|x| x.parse::<usize>().ok()).filter(|k| (1..=30).contains(k)) { n = Some(k) }
    if n.is_some() || nth.is_some() { w.remove(0); }
    let p = w.join(" ");
    let r = RANKS.iter().find_map(|r| r.1.iter().find_map(|h| Some((r, p.strip_prefix(*h)?.trim()))).filter(|(r, rest)| r.2.contains(&singular(rest.split(' ').next().unwrap_or("")))))?;
    let (first, rest) = r.1.split_once(' ').unwrap_or((r.1, ""));
    if !matches!(rest, "" | "in the sky" | "in the night sky" | "at night" | "in the solar system" | "in our solar system" | "in the universe" | "in the milky way" | "to earth" | "to the earth" | "to us" | "to the sun" | "to the solar system" | "to the milky way" | "to our solar system" | "known" | "ever found" | "to our galaxy" | "we know" | "in the asteroid belt") { return None }
    let one = singular(first) == first;
    let mut a = vec![text(r.0.0)];
    match (n, nth) { (_, Some(k)) => a.extend([Expr::from(1), Expr::from(k as i64)]), (Some(n), _) => a.push(Expr::from(n as i64)), _ if one => a.push(Expr::from(1)), _ => {} }
    Some(Expr::call("SpaceRanking", a))
}
pub fn is_ranking(e: &Expr) -> bool {
    // All names here begin like that, so a list of "area" and "perimeter" needs no look into the table
    let name = |n: &str| n.starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit() || c == '\'');
    let row = |r: &Expr| r.args_of("Rule").and_then(|r| r[0].as_str()).is_some_and(|n| name(n) && (find(n).is_some() || crate::figures::find(n).is_some()));
    e.args_of("SpaceRanking").is_some() || e.is_list() && !e.is_empty() && e.args().iter().all(row)
}
pub fn said_rank(e: &Expr) -> String {
    let n = |k: usize| e.args().get(k).and_then(Expr::as_i64);
    match (e.args().first().and_then(Expr::as_str), n(1), n(2)) { (Some(r), Some(1), Some(k)) if k > 1 => format!("{r}, number {k}"), (Some(r), Some(n), _) => format!("{r}, {n}"), (Some(r), ..) => r.into(), _ => e.to_string() }
}
pub fn ranking(cx: &mut Cx, a: &[Expr]) -> R {
    let what = a[0].as_str().unwrap_or("");
    let from = count(cx, &a[2], 30)?;
    let pick = |s: Sort, k: usize, unit: &'static str, up: bool, keep: &dyn Fn(&Thing) -> bool| -> Vec<(&'static str, Expr)> {
        let mut v: Vec<(f64, &Thing)> = all().iter().filter(|t| t.sort == s && keep(t)).filter_map(|t| Some((number(t.f[k])?, t))).collect();
        v.sort_by(|a, b| if up { a.0.total_cmp(&b.0) } else { b.0.total_cmp(&a.0) });
        v.into_iter().map(|(_, t)| (t.name, sized(t.f[k], unit))).collect()
    };
    let true_star = |t: &Thing| !t.name.starts_with("Sagittarius A") && t.name != "Crab Pulsar";
    let galaxy = |t: &Thing| t.f[3].contains("galaxy");
    let nebula = |t: &Thing| t.f[3].contains("nebula") || t.f[3].starts_with("what is left");
    // How many of them the table has without a gap
    let (v, most) = match what {
        "brightest stars" => { cx.note("Besides the Sun. The number is the brightness: smaller is brighter. Double stars count as one, as the eye sees them"); (pick(Star, 3, "", true, &|t| t.name != "Alcor"), 20) }
        "nearest stars" => { cx.note("Besides the Sun. Between them are some brown dwarfs, which are no stars"); (pick(Star, 4, "ly", true, &true_star), 12) }
        "largest stars" => { cx.note("The largest of those in the table here, by their radius in Suns. Such sizes are uncertain, and other lists have another order"); (pick(Star, 7, "", false, &true_star), 5) }
        "heaviest stars" => { cx.note("The heaviest of those in the table here, in Suns. Such masses are uncertain"); (pick(Star, 8, "", false, &true_star), 5) }
        "hottest stars" => { cx.note("The hottest of those in the table here"); (pick(Star, 6, "K", false, &true_star), 5) }
        "nearest galaxies" => { cx.note("Of those in the table here. Many small galaxies go with the Milky Way. The nearest large one is the Andromeda Galaxy"); (pick(Deep, 6, "ly", true, &galaxy), 6) }
        "brightest galaxies" => { cx.note("The number is the brightness: smaller is brighter"); (pick(Deep, 5, "", true, &|t| galaxy(t) && !t.name.starts_with("Sagittarius")), 5) }
        "nearest nebulae" => { cx.note("Of those in the table here"); (pick(Deep, 6, "ly", true, &nebula), 5) }
        "brightest nebulae" => { cx.note("The number is the brightness: smaller is brighter"); (pick(Deep, 5, "", true, &nebula), 5) }
        "largest moons" => { cx.note("The figure is the diameter"); (pick(Moon, 3, "km", false, &|_| true).into_iter().map(|(n, _)| (n, about(2.0 * find(n).and_then(radius).unwrap_or(0.0), 4, "km"))).collect(), 30) }
        "largest asteroids" => { cx.note("The figure is the diameter. Ceres is a dwarf planet as well"); (pick(Asteroid, 3, "km", false, &|t| t.name != "Chiron"), 6) }
        "largest comets" => { cx.note("The figure is the diameter of the solid middle. For most comets nobody knows it"); (pick(Comet, 3, "km", false, &|_| true), 3) }
        "largest constellations" => (crate::figures::by_size(true), 88),
        _ => (crate::figures::by_size(false), 88),
    };
    let n = count(cx, &a[1], 30)?.min(most);
    if from > most { return cx.refuse(No::Unsupported, say!("The table here is sure of the first {most} only", most = most as i64)) }
    if let Some(t) = v.first().and_then(|x| find(x.0)) { cite(cx, t) }
    done(list(v.into_iter().take(most).skip(from - 1).take(n).map(|(k, v)| rule(k, v)).collect()))
}

// ---------- moons of a planet ----------

fn counts() -> Vec<(&'static str, i64)> {
    let head = part(2).lines().next().unwrap_or("");
    head.split_once("then: ").map_or("", |h| h.1).split(", ").filter_map(|p| p.split_once(' ')).filter_map(|(a, b)| Some((a, b.parse().ok()?))).collect()
}
const NONE: [&str; 2] = ["Mercury", "Venus"];
pub fn is_mooned(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| NONE.contains(&t) || counts().iter().any(|c| c.0 == t))
}
pub fn read_mooned(t: &str) -> Option<Expr> {
    let p = plain(t);
    let p = p.strip_prefix("planet ").unwrap_or(&p);
    NONE.iter().copied().chain(counts().into_iter().map(|c| c.0)).find(|n| fold_eq(n, p)).map(text)
}
fn fold_eq(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}
pub fn moon_count(cx: &mut Cx, a: &[Expr]) -> R {
    let p = a[0].as_str().unwrap_or("");
    source(cx, "NASA/JPL Solar System Dynamics", "planetary satellites recognized by the IAU", "NASA data, free to use with credit");
    let n = counts().iter().find(|c| c.0 == p).map_or(0, |c| c.1);
    if n > 20 { cx.note("As of 25 December 2026. New small moons are found every year") }
    done(Expr::from(n))
}
pub fn moons(cx: &mut Cx, a: &[Expr]) -> R {
    let p = a[0].as_str().unwrap_or("");
    let n = counts().iter().find(|c| c.0 == p).map_or(0, |c| c.1);
    if n == 0 { return cx.refuse(No::Undefined, say!("{p} has no moon", p)) }
    let v: Vec<Expr> = all().iter().filter(|t| t.sort == Moon && t.f[2] == p).map(|t| rule(t.name, about(2.0 * number(t.f[3]).unwrap_or(0.0), 4, "km"))).collect();
    source(cx, "NASA/JPL Solar System Dynamics", "size, orbit and discovery of moons; periods from the satellite fact sheets of NASA", "NASA data, free to use with credit");
    if n > v.len() as i64 { cx.note(say!("The largest, with their diameters. {n} moons of {p} were known on 25 December 2026", n, p)) } else { cx.note("With their diameters") }
    done(list(v))
}
/// The radius in km of what can be drawn as a ball.
pub fn radius(t: &Thing) -> Option<f64> {
    match t.sort { Star => Some(number(t.f[7])? * SUN_KM), Moon => number(t.f[3]), Comet | Asteroid => Some(number(t.f[3])? / 2.0), Other if t.name != "Milky Way" => others(t).iter().find(|o| o.0 == "diameter").and_then(|o| float(&o.1.args()[0])).map(|d| d / 2.0), _ => None }
}
/// Comets: when they come back.
pub fn returns(cx: &mut Cx, a: &[Expr]) -> R {
    let t = one(cx, &a[0])?;
    let from = julian(given(cx, &a[1])?);
    if t.f[9].is_empty() { return cx.refuse(No::Unsupported, match number(t.f[4]) {
        Some(p) if p > 200.0 => say!("{n} will not come back for a very long time. One round takes it about {p} years", n = t.name, p = round(p, 2)),
        _ if number(t.f[7]).is_none_or(|a| a < 0.0) => say!("{n} does not come back, or not within any time that is known", n = t.name),
        _ => say!("There is no next return of {n} in the table here", n = t.name),
    }) }
    let next: Vec<[i64; 3]> = t.f[9].split(' ').filter_map(day_of).collect();
    let k = next.iter().position(|d| julian(*d) >= from);
    if from < julian([2026, 6, 1]) { return cx.refuse(No::Unsupported, "The table of returns begins in June 2026") }
    let Some(k) = k else { return cx.refuse(No::Unsupported, "The table of returns ends here") };
    source(cx, "NASA/JPL Horizons", "orbits of comets near their next returns", "NASA data, free to use with credit");
    cx.note("The day on which it is nearest to the Sun, worked out ahead by JPL. Around this day it is at its best, but whether it is seen well depends on where the Earth stands");
    if t.name == "Halley's Comet" { cx.note("Seen last in 1986") }
    done(date(next[k]))
}
pub fn dwarfs(cx: &mut Cx, _: &[Expr]) -> R {
    source(cx, "NASA", "Dwarf Planets, science.nasa.gov, and the IAU, Resolution B5 of 2006", "public domain");
    cx.note("In the order of their distance from the Sun. Since 2006 Pluto is one of them: a planet has cleared the space around its orbit, and Pluto has not");
    done(list(["Ceres", "Pluto", "Haumea", "Makemake", "Eris"].map(text).to_vec()))
}
pub fn pluto(cx: &mut Cx, _: &[Expr]) -> R {
    source(cx, "NASA", "Pluto Facts, science.nasa.gov, and the IAU, Resolution B5 of 2006", "public domain");
    cx.note("Since 2006 a planet must have cleared the space around its orbit. Pluto shares it with many bodies of the Kuiper belt, so it is a dwarf planet. The eight planets are Mercury, Venus, Earth, Mars, Jupiter, Saturn, Uranus and Neptune");
    done(text("no, a dwarf planet"))
}
pub fn absolute(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(m), Some(d)) = (float(&a[0]), si(&a[1]).filter(|d| *d > 0.0)) else { return cx.refuse(No::Input, "This needs a magnitude and a distance") };
    done(round(((m - 5.0 * (d / 3.0856775814913673e17).log10()) * 100.0).round() / 100.0, 4))
}
/// "how old is the Sun", but "how old is Vega".
pub fn said_name(e: &Expr) -> String {
    let n = e.as_str().unwrap_or("");
    let the = matches!(n, "Sun" | "Moon" | "Earth" | "Milky Way") || [" Nebula", " Galaxy", " Cluster"].iter().any(|w| n.ends_with(w));
    format!("{}{n}", if the { "the " } else { "" })
}
pub fn next_comets(cx: &mut Cx, a: &[Expr]) -> R {
    let from = julian(given(cx, &a[0])?);
    if !(julian([2026, 6, 1])..julian([2060, 1, 1])).contains(&from) { return cx.refuse(No::Unsupported, "The table of returns goes from June 2026 to 2060") }
    let mut v: Vec<(f64, &str)> = all().iter().filter(|t| t.sort == Comet).filter_map(|t| Some((t.f[9].split(' ').filter_map(day_of).map(julian).find(|d| *d >= from)?, t.name))).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    source(cx, "NASA/JPL Horizons", "orbits of comets near their next returns", "NASA data, free to use with credit");
    cx.note("The day on which each is nearest to the Sun. These are those that come back and are in the table here. Most of them need a telescope. Bright comets mostly come without a warning, and nobody can say when the next one is");
    done(list(v.into_iter().take(6).map(|(d, n)| rule(n, date(civil(d)))).collect()))
}
pub fn from_planet(cx: &mut Cx, a: &[Expr]) -> R {
    let t = one(cx, &a[0])?;
    if Some(t.f[2]) != a[1].as_str() { return cx.refuse(No::Input, say!("{n} goes round {p}, and its distance from any other planet changes all the time", n = t.name, p = t.f[2])) }
    distance(cx, a)
}
