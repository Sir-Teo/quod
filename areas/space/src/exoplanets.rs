//! Planets of other stars, as the Open Exoplanet Catalogue had them in October 2023.
use crate::base::*;
use quod_area::{pack, say, Cx, No, Pack, R};
use quod_expr::Expr;

static TABLE: Pack = pack!("../data/exoplanets.txt");
type Row = [&'static str; 12];
const DATED: &str = "The table is of October 2023, so planets found since then are missing";

fn all() -> impl Iterator<Item = Row> { rows(TABLE.text()) }
/// The star is the name without the letter of the planet.
fn star(name: &str) -> &str {
    name.rsplit_once(' ').filter(|x| x.1.len() == 1).map_or(name, |x| x.0)
}
/// Letters of the alphabet and digits alone, so that `trappist 1e`, `TRAPPIST-1 e` and `kepler22b` are found.
fn bare(t: &str) -> String {
    let t = plain(t);
    let t = t.strip_prefix("planet ").or(t.strip_prefix("exoplanet ")).or(t.strip_prefix("star ")).unwrap_or(&t).replace("alpha centauri c", "proxima centauri").replace("fifty one pegasi", "51 peg").replace("51 pegasi", "51 peg");
    let t = if t == "proxima" || t == "proxima b" { t.replace("proxima", "proxima centauri") } else { t };
    t.chars().filter(|c| c.is_alphanumeric()).collect()
}
/// Do these letters and digits begin like a name of the catalogue? Nearly every question has digits, and none of them may
/// fetch the table for nothing.
/// Catalogues, and constellations as they stand behind a number: 51 Pegasi b.
const LISTS: &str = " bd blg cfbds cfbdsir cfhtwiroph chxr coconuts corot corotid dmpp epic g gaia gj gl gliese gsc hatp hats hd hip hr ic itg k kelt kepler kic kmt koi kps l lhs lkca lp lspmj ltt lupustr mascara moa moabin mu ngc ngts nsvs ogle ogletr oph pds ph pots pr psi psoj psr psrb psrj qatar ross roxs sand sdssj simp sr sweeps tap tcpj tic toi trappist tres tvlm tyc ukirt usco uscoctio v vhs wasp wd wendelstein wise wiseaj wisej wolf wts xo ybp yses ";
/// For the index: a text without one of these is none of this kind.
pub fn lists(f: &mut dyn FnMut(&str)) {
    LISTS.split_whitespace().for_each(&mut *f);
    "aquarii ari arietis boo bootis cancri cet ceti cma cnc com cygni del delphini dra draconis eri eridani her herculis leonis lyn lyncis mass peg pegasi rxs sex sextantis um uma umi majoris minoris vir virginis lspm lupus cfhtwir sdss tcp usco".split(' ').for_each(f)
}
fn like_one(p: &str) -> bool {
    const PLACES: [&str; 23] = ["and", "aquarii", "ari", "boo", "cancri", "cet", "cma", "cnc", "com", "cygni", "del", "dra", "eri", "her", "leonis", "lyn", "mass", "peg", "rxs", "sex", "um", "ursaemin", "vir"];
    let Some(k) = p.find(|c: char| c.is_ascii_digit()) else { return ["proxima", "tauceti", "teegarden", "kapteyn", "betapic"].iter().any(|n| p.starts_with(n)) };
    if k > 0 { return LISTS.contains(&format!(" {} ", &p[..k])) }
    let after = p.trim_start_matches(|c: char| c.is_ascii_digit());
    PLACES.iter().any(|n| after.starts_with(n)) || p.strip_prefix("2m").is_some_and(|r| r.len() > 4 && r.bytes().take(4).all(|b| b.is_ascii_digit()))
}
pub fn planet(t: &str) -> Option<Row> {
    let p = bare(t);
    // Without a look into the packed table where the text cannot be one of these names
    if p.len() < 4 || p.len() > 24 || !p.ends_with(|c: char| c.is_ascii_lowercase()) || !like_one(&p) { return None }
    all().find(|r| bare(r[0]) == p)
}
fn system(t: &str) -> Option<Vec<Row>> {
    let p = bare(t);
    let p = p.strip_suffix("system").unwrap_or(&p);
    if p.len() < 4 || p.len() > 24 || !like_one(p) { return None }
    let v: Vec<Row> = all().filter(|r| star(r[0]) != r[0] && bare(star(r[0])) == p).collect();
    (!v.is_empty()).then_some(v)
}
pub fn is_planet(e: &Expr) -> bool { e.as_str().and_then(planet).is_some() }
pub fn read_planet(t: &str) -> Option<Expr> { planet(t).map(|r| text(r[0])) }
pub fn is_star(e: &Expr) -> bool { e.as_str().and_then(system).is_some() }
pub fn read_star(t: &str) -> Option<Expr> { system(t).map(|v| text(star(v[0][0]))) }
pub fn read_alone(t: &str) -> Option<Expr> {
    planet(t).map(|r| Expr::call("ExoplanetFacts", vec![text(r[0])])).or_else(|| system(t).map(|v| Expr::call("PlanetsOf", vec![text(star(v[0][0]))])))
}
pub fn is_told(e: &Expr) -> bool {
    let first = || e.args().first().and_then(|r| r.args_of("Rule")).and_then(|r| r[0].as_str()).and_then(planet);
    e.args_of("ExoplanetFacts").or(e.args_of("PlanetsOf")).is_some() || e.is_list() && first().is_some() || e.is_list() && e.args().get(1).and_then(|r| r.args_of("Rule")).is_some_and(|r| r[0].as_str() == Some("star"))
}
fn cite(cx: &mut Cx) {
    source(cx, "Open Exoplanet Catalogue", "planets of other stars, October 2023", "MIT");
    cx.note(DATED);
    cx.note("A figure far from that of a second catalogue, exoplanet.eu, is left out");
}
fn how(t: &str) -> &'static str {
    match t { "t" => "it darkens its star when it passes in front", "v" => "it makes its star sway", "l" => "its gravity bent the light of a star behind", "i" => "it was photographed", "p" => "it shifts the beat of its star", "a" => "its star wobbles in place", _ => "it stirs the dust around its star" }
}
/// The light that a planet gets, against that of the Earth.
fn warmth(r: &Row) -> Option<f64> {
    let n = |k: usize| r[k].parse::<f64>().ok().filter(|x| *x > 0.0);
    Some(crate::things::shine(n(10)?, n(9)?) / n(4)?.powi(2))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(r) = a[0].as_str().and_then(planet) else { return cx.refuse(No::Input, "This planet is not in the table here, which ends in October 2023. Names look like Kepler-22 b") };
    let mut v = vec![rule("name", text(r[0])), rule("star", text(star(r[0])))];
    for (k, name, unit) in [(1, "mass in Earths", ""), (2, "radius in Earths", ""), (3, "year", "days"), (4, "distance from its star", "au"), (5, "temperature", "K"), (8, "distance from us", "ly")] {
        if !r[k].is_empty() { v.push(rule(name, sized(r[k], unit))) }
    }
    if let Some(w) = warmth(&r) { v.push(rule("light it gets, Earth = 1", round(w, 2))) }
    if !r[6].is_empty() { v.push(rule("found in", sized(r[6], ""))) }
    if !r[7].is_empty() { v.push(rule("found because", text(how(r[7])))) }
    cite(cx);
    if r[7] == "v" && !r[1].is_empty() { cx.note("The mass is the least that it can be, for most planets found this way") }
    if !r[5].is_empty() { cx.note("The temperature is worked out from the light of the star, without the warmth that air would hold") }
    if r[0].starts_with("Proxima Centauri") && !r[0].ends_with('b') || r[0].starts_with("Kapteyn") || r[0].starts_with("tau Ceti") { cx.note("Not all astronomers are sure that this planet exists") }
    done(list(v))
}
pub fn of_star(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut v) = a[0].as_str().and_then(system) else { return cx.refuse(No::Input, "No planet of this star is in the table here, which ends in October 2023. That does not mean that it has none") };
    v.sort_by(|a, b| { let n = |r: &Row| r[3].parse::<f64>().unwrap_or(f64::MAX); n(a).total_cmp(&n(b)) });
    cite(cx);
    cx.note(say!("{n} known, from the inside to the outside, with the time that each takes for one round", n = v.len() as i64));
    done(list(v.iter().map(|r| rule(r[0], if r[3].is_empty() { text("not known") } else { sized(r[3], "days") })).collect()))
}
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = a[0].as_str().and_then(system) else { return cx.refuse(No::Input, "No planet of this star is in the table here, which ends in October 2023. That does not mean that it has none") };
    cite(cx);
    if v.len() == 1 { cx.note(say!("It is called {n}", n = v[0][0])) }
    done(Expr::from(v.len() as i64))
}
pub fn number(cx: &mut Cx, _: &[Expr]) -> R {
    source(cx, "NASA", "Exoplanets, science.nasa.gov/exoplanets, December 2026", "public domain");
    cx.note("Confirmed planets of other stars. New ones come every week. Of 5,287 of them, those found up to October 2023, the figures are here");
    done(text("more than 6,300"))
}
/// Small planets that get about as much light as the Earth, nearest first.
pub fn mild(cx: &mut Cx, a: &[Expr]) -> R {
    let n = crate::base::count(cx, &a[0], 40)?;
    let mut v: Vec<(f64, Row)> = all().filter_map(|r| {
        let small = r[2].parse::<f64>().map(|x| x <= 1.8).or_else(|_| r[1].parse::<f64>().map(|x| x <= 5.0)).unwrap_or(false);
        let (near, far) = zone(r[10].parse().ok()?, r[9].parse().ok()?)?;
        let d: f64 = r[4].parse().ok()?;
        // The planet of Kapteyn's star was most likely the turning of the star itself
        (small && !r[0].starts_with("Kapteyn") && (near..=far).contains(&d)).then_some((r[8].parse().ok()?, r))
    }).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    cite(cx);
    cx.note("Planets of at most 1.8 radii or, where the radius is not known, 5 masses of the Earth, at a distance from their star where water could stay liquid under a fitting air. Nobody knows whether any of them has air, water or life. The number is the distance from us");
    done(list(v.into_iter().take(n).map(|(_, r)| rule(r[0], sized(r[8], "ly"))).collect()))
}
/// The edges of the zone in au, by Kopparapu and others (2014): runaway greenhouse and maximum greenhouse, for a planet like the Earth.
pub fn zone(radius: f64, kelvin: f64) -> Option<(f64, f64)> {
    if !(2600.0..=7200.0).contains(&kelvin) || radius <= 0.0 { return None }
    let t = kelvin - 5780.0;
    let edge = |c: [f64; 5]| (crate::things::shine(radius, kelvin) / c.iter().rev().fold(0.0, |s, c| s * t + c)).sqrt();
    Some((edge([1.107, 1.332e-4, 1.58e-8, -8.308e-12, -1.931e-15]), edge([0.356, 6.171e-5, 1.698e-9, -3.198e-12, -5.575e-16])))
}
pub fn habitable(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(r), Some(k)) = (float(&a[0]), si(&a[1])) else { return cx.refuse(No::Input, "This needs a radius in Suns and a temperature") };
    let Some((near, far)) = zone(r, k) else { return cx.refuse(No::Unsupported, "The formula holds for stars from 2600 to 7200 K") };
    cx.note("Where water could stay liquid on a planet like the Earth: from where the oceans would boil away to where even thick air of carbon dioxide no longer keeps them warm. The limits depend on the air, so they are rough");
    done(list(vec![rule("from", about(near, 3, "au")), rule("to", about(far, 3, "au"))]))
}
pub fn habitable_of(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[0].as_str().unwrap_or("");
    let sun = crate::things::find(name).filter(|t| t.name == "Sun").map(|_| ("1", "5772"));
    let star = crate::things::find(name).filter(|t| t.sort == crate::things::Sort::Star).map(|t| (t.f[7], t.f[6]));
    let host = || system(name).map(|v| (v[0][10], v[0][9]));
    let have = |x: &(&str, &str)| !x.0.is_empty() && !x.1.is_empty();
    let Some((r, k)) = sun.or(star.filter(have)).or_else(host).filter(have) else { return cx.refuse(No::Unsupported, "The size and the temperature of this star are not both in the table here") };
    habitable(cx, &[sized(r, ""), sized(k, "K")])
}
pub fn is_sunlike(e: &Expr) -> bool {
    e.as_str().and_then(crate::things::find).is_some_and(|t| t.name == "Sun" || t.sort == crate::things::Sort::Star) || is_star(e)
}
pub fn read_sunlike(t: &str) -> Option<Expr> {
    if ["our star", "the solar system", "our solar system", "solar system"].contains(&t.trim()) { return Some(text("Sun")) }
    crate::things::find(t).map(|x| text(x.name)).filter(is_sunlike).or_else(|| read_star(t))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_with_figures_are_looked_up_and_sums_are_not() {
        let lost: Vec<&str> = all().map(|r| r[0]).filter(|n| n.contains(|c: char| c.is_ascii_digit()) && bare(n).len() < 25 && !like_one(&bare(n))).collect();
        assert!(lost.is_empty(), "{lost:?}");
        for t in ["3/4 + 5/6", "is 97 prime", "2 m 30 cm", "x^2 + 1 = 0", "average of 4, 8, 15", "5 feet in cm", "12 volts and 3 ohm", "sqrt(50)", "1010 in binary", "2x + 3 = 7"] { assert!(!like_one(&bare(t)), "{t}") }
    }
}
