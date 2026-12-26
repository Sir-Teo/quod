//! Missions, people on the Moon, launches, where far probes are, and how large things are beside each other.
use crate::base::*;
use crate::things;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const MISSIONS: &str = include_str!("../data/missions.txt");
const LAUNCHES: &str = include_str!("../data/launches.txt");
/// Name, mean radius in km, half of the long axis of the orbit in millions of km: NASA Planetary Fact Sheets.
const PLANETS: [(&str, f64, f64); 8] = [("Mercury", 2439.7, 57.909), ("Venus", 6051.8, 108.210), ("Earth", 6371.0, 149.598), ("Mars", 3389.5, 227.956), ("Jupiter", 69911.0, 778.479), ("Saturn", 58232.0, 1432.041), ("Uranus", 25362.0, 2867.043), ("Neptune", 24622.0, 4514.953)];

// ---------- missions ----------

fn find(t: &str) -> Option<[&'static str; 12]> {
    let p = plain(t);
    let p = [" mission", " spacecraft", " space probe", " probe", " satellite", " rover", " flight"].iter().find_map(|w| p.strip_suffix(w)).unwrap_or(&p);
    let p = ["space probe ", "spacecraft ", "nasas ", "mission "].iter().find_map(|w| p.strip_prefix(w)).unwrap_or(p);
    if p.is_empty() { return None }
    rows(MISSIONS).find(|r| plain(r[0]) == p).or_else(|| rows(MISSIONS).find(|r| r[1].split('|').any(|a| plain(a) == p)))
}
pub fn is(e: &Expr) -> bool { e.as_str().and_then(find).is_some() }
pub fn read(t: &str) -> Option<Expr> { find(t).map(|r| text(r[0])) }
/// Names of these missions are something else as well.
const OTHER: &[&str] = &["kepler", "galileo", "juno", "dawn", "phoenix", "spirit", "opportunity", "curiosity", "perseverance", "viking", "parker", "mir", "magellan", "lucy", "hera", "psyche", "gaia", "euclid", "dart", "juice", "insight", "messenger", "pathfinder", "huygens", "voyager", "challenger", "rosetta", "cassini", "webb", "percy", "galileo probe", "euclid", "tess", "hubble", "ingenuity", "zarya", "parker", "salyut"];
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    rows(MISSIONS).for_each(|r| r[1].split('|').chain([r[0]]).for_each(&mut *f))
}
pub fn read_alone(t: &str) -> Option<Expr> {
    if OTHER.contains(&plain(t).as_str()) && !["hubble", "voyager", "cassini", "rosetta", "salyut", "tess"].contains(&plain(t).as_str()) { return None }
    find(t).map(|r| Expr::call("MissionFacts", vec![text(r[0])]))
}
pub fn is_told(e: &Expr) -> bool {
    e.args_of("MissionFacts").is_some() || e.is_list() && e.args().get(1).and_then(|r| r.args_of("Rule")).is_some_and(|r| r[0].as_str() == Some("launched"))
}
fn one(cx: &mut Cx, e: &Expr) -> R<[&'static str; 12]> {
    let Some(r) = e.as_str().and_then(find) else { return cx.refuse(No::Input, say!("{e} is not in the table here, which has the best-known missions", e)) };
    source(cx, "General Catalog of Artificial Space Objects, Jonathan McDowell", "launches", "CC BY 4.0");
    source(cx, "NASA", "pages of the missions", "public domain");
    Ok(r)
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let r = one(cx, &a[0])?;
    let mut v = vec![rule("name", text(r[0])), rule("launched", day_of(r[3]).map_or(Expr::null(), date))];
    for (k, e) in [("by", r[2]), ("rocket", r[4]), ("crew", r[5]), ("what it did", r[6])] { if !e.is_empty() { v.push(rule(k, text(e))) } }
    cx.note("The day of the launch is by universal time");
    done(list(v))
}
pub fn launched(cx: &mut Cx, a: &[Expr]) -> R {
    let r = one(cx, &a[0])?;
    cx.note(say!("{what}. The day is by universal time", what = r[6].trim_end_matches('.')));
    done(day_of(r[3]).map_or(Expr::null(), date))
}
pub fn crew(cx: &mut Cx, a: &[Expr]) -> R {
    let r = one(cx, &a[0])?;
    if r[0] == "International Space Station" || r[0] == "Mir" || r[0] == "Tiangong" { return cx.refuse(No::Unsupported, "The crew changes every few months, and the table here does not follow it") }
    if r[5].is_empty() { return cx.refuse(No::Undefined, say!("Nobody was on board of {n}", n = r[0])) }
    done(list(r[5].split(", ").map(text).collect()))
}
pub fn rocket(cx: &mut Cx, a: &[Expr]) -> R {
    let r = one(cx, &a[0])?;
    done(text(r[4]))
}
pub fn launches(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0], 1957, 2026)?;
    let Some(r) = rows(LAUNCHES).find(|r| r[0].parse() == Ok(y)) else { return cx.refuse(No::Unsupported, "This year is not in the table") };
    source(cx, "General Catalog of Artificial Space Objects, Jonathan McDowell", "launches to orbit or beyond, 24 December 2026", "CC BY 4.0");
    let n = |k: usize| r[k].parse::<i64>().unwrap_or(0);
    cx.note(say!("Rockets sent to orbit or beyond, all over the world. {f} of them failed", f = n(2)));
    if y == 2026 { cx.note("Up to 24 December 2026") }
    done(Expr::from(n(1)))
}
pub fn launch_plot(cx: &mut Cx, _: &[Expr]) -> R {
    source(cx, "General Catalog of Artificial Space Objects, Jonathan McDowell", "launches to orbit or beyond, 24 December 2026", "CC BY 4.0");
    cx.note("Rockets sent to orbit or beyond in each year, failures included. 2026 is up to 24 December");
    let v = rows(LAUNCHES).map(|r| list(vec![sized(r[0], ""), sized(r[1], "")])).collect();
    done(Expr::call("ListLinePlot", vec![list(v), Expr::call("Rule", vec![Expr::sym("AxesLabel"), list(vec![text("year"), text("launches")])])]))
}

// ---------- people on the Moon ----------

const WALKERS: [(&str, i64, &str); 12] = [("Neil Armstrong", 11, "July 1969"), ("Buzz Aldrin", 11, "July 1969"), ("Pete Conrad", 12, "November 1969"), ("Alan Bean", 12, "November 1969"), ("Alan Shepard", 14, "February 1971"), ("Edgar Mitchell", 14, "February 1971"), ("David Scott", 15, "July 1971"), ("James Irwin", 15, "July 1971"), ("John Young", 16, "April 1972"), ("Charles Duke", 16, "April 1972"), ("Eugene Cernan", 17, "December 1972"), ("Harrison Schmitt", 17, "December 1972")];
fn moon_source(cx: &mut Cx) { source(cx, "NASA", "Who has walked on the Moon, science.nasa.gov", "public domain") }
pub fn walkers(cx: &mut Cx, _: &[Expr]) -> R {
    moon_source(cx);
    cx.note("In the order in which they stepped out. Nobody has walked there since December 1972. The four of Artemis II flew round the Moon in April 2026 without landing");
    done(list(WALKERS.iter().map(|w| rule(w.0, text(format!("Apollo {}, {}", w.1, w.2)))).collect()))
}
pub fn walker_count(cx: &mut Cx, _: &[Expr]) -> R {
    moon_source(cx);
    cx.note("All of them on the six landings of Apollo, from July 1969 to December 1972");
    done(Expr::from(12))
}
pub fn walker(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].as_i64() == Some(-1) {
        moon_source(cx);
        cx.note("He went up the ladder last, on 14 December 1972. Harrison Schmitt had been the last to step out, three days before");
        return done(text("Eugene Cernan"));
    }
    let k = match a[0].as_i64() { Some(n @ 1..=12) => n as usize, _ => return cx.refuse(No::Undefined, "Twelve people have walked on the Moon so far") };
    let w = WALKERS[k - 1];
    moon_source(cx);
    cx.note(say!("With Apollo {n} in {when}", n = w.1, when = w.2));
    if k == 12 { cx.note("He was the last to step out. Eugene Cernan was the last to leave the Moon, on 14 December 1972") }
    done(text(w.0))
}
pub fn first_landing(cx: &mut Cx, _: &[Expr]) -> R {
    moon_source(cx);
    cx.note("Apollo 11 with Neil Armstrong and Buzz Aldrin, while Michael Collins stayed in orbit. In Europe the first step was on 21 July. Luna 9 had been the first soft landing without people, on 3 February 1966");
    done(date([1969, 7, 20]))
}

// ---------- far probes ----------

/// Distance from the Sun in au as a + b t + c t^2 with t in thousands of days from 25 November 2025, fitted to JPL Horizons of 2015 to 2030.
const PROBES: [(&str, [f64; 3]); 5] = [("Voyager 1", [168.8543, 9.7478, -0.0044]), ("Voyager 2", [141.3555, 8.6865, 0.0011]), ("Pioneer 10", [139.777, 6.8382, -0.0078]), ("Pioneer 11", [115.9481, 6.3878, -0.0099]), ("New Horizons", [63.2714, 7.8312, -0.0501])];
fn probe(t: &str) -> Option<&'static (&'static str, [f64; 3])> {
    let n = find(t)?[0];
    PROBES.iter().find(|p| p.0 == n)
}
pub fn is_probe(e: &Expr) -> bool { e.as_str().and_then(probe).is_some() }
pub fn read_probe(t: &str) -> Option<Expr> { probe(t).map(|p| text(p.0)) }
pub fn probe_distance(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((name, c)) = a[0].as_str().and_then(probe) else { return cx.refuse(No::Input, "Known are Voyager 1 and 2, Pioneer 10 and 11 and New Horizons") };
    let d = given(cx, &a[1])?;
    let t = (julian(d) - 2461000.0) / 1000.0;
    if !(-3.9..=1.48).contains(&t) { return cx.refuse(No::Unsupported, "The path is known here from April 2015 to December 2029") }
    let au = c[0] + c[1] * t + c[2] * t * t;
    source(cx, "NASA/JPL Horizons", "paths of the probes, 25 December 2026", "NASA data, free to use with credit");
    cx.note("From the Sun. The Earth goes round the Sun, so from the Earth it is up to one astronomical unit nearer or farther in the course of a year");
    if name.starts_with("Pioneer") { cx.note("Nobody hears from it any more. This is where it must be") }
    let km = au * 149597870.7;
    done(list(vec![rule("name", text(*name)), rule("on", date(d)), rule("distance from the Sun", about(au, if au >= 100.0 { 4 } else { 3 }, "au")), rule("in km", about(km, 4, "km")), rule("a radio signal needs", about(km / 299792.458 / 3600.0, 3, "h")), rule("moves away with", about((c[1] + 2.0 * c[2] * t) / 1000.0 * 149597870.7 / 86400.0, 3, "km/s"))]))
}

// ---------- journeys ----------

fn planet(t: &str) -> Option<&'static (&'static str, f64, f64)> {
    let p = plain(t);
    let p = p.strip_prefix("planet ").unwrap_or(&p);
    PLANETS.iter().find(|x| x.0.eq_ignore_ascii_case(p))
}
pub fn is_goal(e: &Expr) -> bool { e.as_str().is_some_and(|t| t == "Moon" || t != "Earth" && planet(t).is_some_and(|p| p.0 == t)) }
pub fn read_goal(t: &str) -> Option<Expr> {
    if plain(t) == "moon" { return Some(text("Moon")) }
    planet(t).filter(|p| p.0 != "Earth").map(|p| text(p.0))
}
const TRIPS: [(&str, &str); 6] = [("Mercury", "Mariner 10 took about 5 months in 1973 and 1974, with a swing past Venus"), ("Mars", "Perseverance took 203 days, from 30 July 2020 to 18 February 2021"), ("Jupiter", "Juno took nearly 5 years, from 5 August 2011 to 4 July 2016"), ("Saturn", "Cassini took nearly 7 years, from 15 October 1997 to 1 July 2004"), ("Uranus", "Voyager 2 took 8 and a half years, from 20 August 1977 to 24 January 1986"), ("Neptune", "Voyager 2 took 12 years, from 20 August 1977 to 25 August 1989")];
pub fn trip(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[0].as_str().unwrap_or("");
    if name == "Moon" {
        source(cx, "NASA", "Apollo 11 mission overview, nasa.gov", "public domain");
        cx.note("Apollo 11 left on 16 July 1969 and was in orbit round the Moon on 19 July. Probes that save fuel take weeks or months");
        return done(quod_area::unit::quantity(Expr::from(3), "days"));
    }
    let Some(p) = planet(name) else { return cx.refuse(No::Input, "This needs the Moon or a planet") };
    source(cx, "NASA", "Planetary Fact Sheets", "public domain");
    let days = std::f64::consts::PI * (((p.2 + 149.598) * 1e9 / 2.0).powi(3) / 1.32712440018e20).sqrt() / 86400.0;
    cx.note("On the path that needs the least fuel, half an ellipse from the orbit of the Earth to the other one. More fuel or a swing past another planet makes it shorter");
    if let Some(t) = TRIPS.iter().find(|t| t.0 == p.0) { cx.note(t.1) }
    done(if days > 730.0 { about(days / 365.25, 3, "yr") } else { about(days, 3, "days") })
}

// ---------- sizes ----------

/// The name of a ball and its radius in km.
/// For the index: a text without one of these is none of this kind.
pub fn ball_names(f: &mut dyn FnMut(&str)) {
    PLANETS.iter().for_each(|p| f(p.0));
    things::names(f)
}
fn ball(t: &str) -> Option<(&'static str, f64)> {
    planet(t).map(|p| (p.0, p.1)).or_else(|| things::find(t).and_then(|x| Some((x.name, things::radius(x)?))))
}
pub fn is_ball(e: &Expr) -> bool { e.as_str().and_then(ball).is_some() }
pub fn read_ball(t: &str) -> Option<Expr> {
    let one = |t: &str| ball(t).map(|b| text(b.0));
    let t = t.trim();
    one(t).or_else(|| t.strip_suffix('s').and_then(one)).or_else(|| t.strip_suffix("ies").and_then(|t| one(&format!("{t}y"))))
}
fn cite_balls(cx: &mut Cx) {
    source(cx, "NASA", "Planetary Fact Sheets; JPL, sizes of moons and small bodies", "public domain");
    source(cx, "Wikidata", "sizes of stars; the Sun: IAU 2015", "CC0 1.0");
}
pub fn fill(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(x), Some(y)) = (a[0].as_str().and_then(ball), a[1].as_str().and_then(ball)) else { return cx.refuse(No::Input, "The size of one of the two is not in the table here") };
    let n = (y.1 / x.1).powi(3);
    cite_balls(cx);
    cx.note(say!("By volume, as if the small ones were melted down. As whole balls with gaps between them about two thirds of that. Side by side {k} of them make the width", k = round(y.1 / x.1, 3)));
    if n < 1.0 { return cx.refuse(No::Undefined, say!("{a} is larger than {b}", a = x.0, b = y.0)) }
    done(round(n, 3))
}
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(x), Some(y)) = (a[0].as_str().and_then(ball), a[1].as_str().and_then(ball)) else { return cx.refuse(No::Input, "The size of one of the two is not in the table here") };
    let (big, small) = if x.1 >= y.1 { (x, y) } else { (y, x) };
    cite_balls(cx);
    done(list(vec![rule(format!("diameter of {}", big.0), about(2.0 * big.1, 4, "km")), rule(format!("diameter of {}", small.0), about(2.0 * small.1, 4, "km")), rule("times as wide", round(big.1 / small.1, 3)), rule("times the volume", round((big.1 / small.1).powi(3), 3))]))
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(x), Some(y)) = (a[0].as_str().and_then(ball), a[1].as_str().and_then(ball)) else { return cx.refuse(No::Input, "The size of one of the two is not in the table here") };
    let (big, small) = if x.1 >= y.1 { (x, y) } else { (y, x) };
    let r = small.1 / big.1;
    if r < 0.002 { return cx.refuse(No::Unsupported, say!("Beside {b} a dot for {s} would be too small to see: {b} is {k} times as wide", b = big.0, s = small.0, k = round(1.0 / r, 3))) }
    let n = |x: f64| Expr::real((x * 10000.0).round() / 10000.0);
    let at = |x: f64, y: f64| list(vec![n(x), n(y)]);
    cite_balls(cx);
    cx.note(say!("To scale. {b} is {k} times as wide", b = big.0, k = round(1.0 / r, 3)));
    let place = 1.15 + r;
    done(Expr::call("Graphics", vec![list(vec![
        Expr::call("RGBColor", vec![text("#d98200")]), Expr::call("Disk", vec![at(0.0, 0.0), n(1.0)]),
        Expr::call("RGBColor", vec![text("#3b78b5")]), Expr::call("Disk", vec![at(place, 0.0), n(r)]),
        Expr::call("GrayLevel", vec![n(0.3)]), Expr::call("Text", vec![text(big.0), at(0.0, -1.15)]), Expr::call("Text", vec![text(small.0), at(place, -r - 0.15)]),
    ])]))
}

// ---------- orbits ----------

/// Of the Earth: gravitation times mass in m^3/s^2, and the radius at the equator in m (WGS 84).
const GM: f64 = 3.986004418e14;
const EQUATOR: f64 = 6378137.0;
pub fn hohmann(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(x), Some(y)) = (si(&a[0]), si(&a[1])) else { return cx.refuse(No::Input, "This needs two heights, such as 300 km and 35786 km") };
    if x < 1e5 || y < 1e5 { return cx.refuse(No::Undefined, "Below about 100 km the air stops every satellite") }
    if x == y { return cx.refuse(No::Input, "The two orbits are the same") }
    if x.max(y) > 9e8 { return cx.refuse(No::Undefined, "So far out the Sun pulls a satellite away from the Earth") }
    let (r, s) = (x + EQUATOR, y + EQUATOR);
    let long = (r + s) / 2.0;
    let on = |r: f64| (GM / r).sqrt();
    let path = |r: f64| (GM * (2.0 / r - 1.0 / long)).sqrt();
    let (one, two) = ((path(r) - on(r)).abs(), (on(s) - path(s)).abs());
    cx.note("Heights above the Earth. Two short burns, with half an ellipse between them. Both orbits lie in the same plane and are circles");
    if x > y { cx.note("Going down, both burns brake") }
    done(list(vec![rule("first burn", about(one / 1000.0, 4, "km/s")), rule("second burn", about(two / 1000.0, 4, "km/s")), rule("together", about((one + two) / 1000.0, 4, "km/s")), rule("time between them", about(std::f64::consts::PI * (long.powi(3) / GM).sqrt() / 3600.0, 3, "h"))]))
}
/// One turn of the Earth against the stars, IERS.
pub fn geostationary(cx: &mut Cx, _: &[Expr]) -> R {
    let t = 86164.0905;
    let r = (GM * (t / std::f64::consts::TAU).powi(2)).cbrt();
    cx.note("Above the equator. There a satellite goes round as fast as the Earth turns and stands still in the sky. A signal needs about a quarter of a second up and down");
    done(list(vec![rule("height", about((r - EQUATOR) / 1000.0, 5, "km")), rule("from the middle of the Earth", about(r / 1000.0, 5, "km")), rule("speed", about((GM / r).sqrt() / 1000.0, 4, "km/s")), rule("one round", text("23 h 56 min 4 s"))]))
}
