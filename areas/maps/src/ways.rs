//! Ways between places, and the size of the Earth.
use crate::geodesic::*;
use crate::place::*;
use crate::shapes::country_at;
use quod_area::draw::num;
use quod_area::unit::{exact, quantity};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// A length in metres.
fn metres(e: &Expr) -> f64 {
    quod_area::unit::of(e).map_or(0.0, |u| e.args_of("Quantity").and_then(|a| num(&a[0])).unwrap_or(0.0) * u.factor.to_f64())
}
const SIDES: [&str; 16] = ["north", "north-north-east", "north-east", "east-north-east", "east", "east-south-east", "south-east", "south-south-east", "south", "south-south-west", "south-west", "west-south-west", "west", "west-north-west", "north-west", "north-north-west"];
fn compass(d: f64) -> &'static str {
    SIDES[(d.rem_euclid(360.0) / 22.5).round() as usize % 16]
}
fn two(cx: &mut Cx, a: &[Expr]) -> R<(Place, Place, Between)> {
    let (p, q) = (place(cx, &a[0])?, place(cx, &a[1])?);
    let w = between(p.at, q.at);
    Ok((p, q, w))
}
/// Two places of the tables are known to a hundredth of a degree, so a way of a few kilometres means nothing.
fn close(cx: &mut Cx, p: &Place, q: &Place, w: &Between) -> R<()> {
    if w.metres < 2000.0 && !(p.exact && q.exact) { cx.refuse(No::Input, say!("{a} and {b} are the same place here, or too close to each other for this table, which has places to a kilometre", a = p.name, b = q.name)) } else { Ok(()) }
}
pub fn distance(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q, w) = two(cx, a)?;
    if p.exact && q.exact && w.metres == 0.0 { return done(km(0.0, true)) }
    close(cx, &p, &q, &w)?;
    cx.note(say!("From {a} to {b} as the crow flies, over the ellipsoid WGS84. By road or rail it is farther", a = p.name, b = q.name));
    if w.metres > 1.995e7 { cx.note("The two lie almost opposite each other, so ways in other directions are nearly as short") }
    let miles = w.metres / 1609.344;
    cx.note(say!("{n} miles, or {m} nautical miles", n = rounded(miles, if miles < 10.0 { 1 } else { 0 }), m = rounded(w.metres / 1852.0, if miles < 10.0 { 1 } else { 0 })));
    if let (Some(x), Some(y)) = (&p.land, &q.land) {
        if crate::lands::meet(x, y) { cx.note("The two countries have a common border, so between them there is no distance at all") }
    }
    done(km(w.metres, p.exact && q.exact))
}
pub fn to_equator(cx: &mut Cx, a: &[Expr]) -> R {
    let p = place(cx, &a[0])?;
    let w = between(p.at, [0.0, p.at[1]]);
    cx.note(say!("From {name} straight along its meridian, {miles} miles", name = p.name, miles = rounded(w.metres / 1609.344, 0)));
    done(km(w.metres, p.exact))
}
pub fn direction(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q, w) = two(cx, a)?;
    close(cx, &p, &q, &w)?;
    if p.at[0].abs() == 90.0 { return cx.refuse(No::Undefined, say!("At a pole every direction is {side}", side = if p.at[0] > 0.0 { "south" } else { "north" })) }
    let d = w.from.rem_euclid(360.0);
    cx.note(say!("Towards the {side}, counted from north over east, on the shortest way from {a} to {b}", side = compass(d), a = p.name, b = q.name));
    if w.metres > 3e5 { cx.note(say!("The direction changes on the way: at the end it is {d}°, towards the {side}", d = rounded(w.to.rem_euclid(360.0), 1), side = compass(w.to))) }
    done(quantity(rounded(d, 1), "deg"))
}
pub fn destination(cx: &mut Cx, a: &[Expr]) -> R {
    let p = place(cx, &a[0])?;
    let (m, d) = (metres(&a[1]), a[2].args_of("Quantity").and_then(|a| num(&a[0])).unwrap_or(0.0));
    if m > 4e7 { return cx.refuse(No::Input, "That is more than once around the Earth, which is 40,000 km. Take a shorter way") }
    let (q, _) = arrive(p.at, d, m);
    whose(cx, q);
    cx.note(say!("Straight on from {name}, starting towards {d}° from north over east", name = p.name, d = rounded(d, 1)));
    done(position(q, if p.exact { 5 } else { 2 }))
}
/// Says which country it is, if it is one.
fn whose(cx: &mut Cx, p: P) {
    source(cx, "Natural Earth", "outlines of countries, 1:50 million, edition 5.2", "public domain");
    match country_at(p).0 { Some(c) => cx.note(say!("There lies {name}", name = crate::lands::the(c.name))), None => cx.note("There is the sea, or an island too small for the map here") }
}
pub fn midpoint(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q, w) = two(cx, a)?;
    close(cx, &p, &q, &w)?;
    let (m, _) = arrive(p.at, w.from, w.metres / 2.0);
    cx.note(say!("On the shortest way from {a} to {b}, {d} from each", a = p.name, b = q.name, d = km(w.metres / 2.0, false)));
    whose(cx, m);
    done(position(m, 2))
}
pub fn antipode(cx: &mut Cx, a: &[Expr]) -> R {
    let p = place(cx, &a[0])?;
    let q = [-p.at[0], if p.at[0].abs() == 90.0 { 0.0 } else if p.at[1] > 0.0 { p.at[1] - 180.0 } else { p.at[1] + 180.0 }];
    cx.note(say!("Straight through the middle of the Earth from {name}", name = p.name));
    whose(cx, q);
    done(position(q, if p.exact { 5 } else { 2 }))
}
pub fn coordinates(cx: &mut Cx, a: &[Expr]) -> R {
    let p = place(cx, &a[0])?;
    if p.exact { return done(position(p.at, 5)) }
    if let Some(t) = p.thing.map(crate::things::thing) {
        let l: Vec<&str> = t.lands.iter().filter_map(|c| crate::lands::name(c)).collect();
        cx.note(match l.len() { 0 => say!("About the middle of {name}", name = t.the()), 1 => say!("About the middle of {name}, in {land}", name = t.the(), land = crate::lands::the(l[0])), _ => say!("About the middle of {name}. It lies in {lands}", name = t.the(), lands = l.join(", ")) });
    } else {
        cx.note(say!("{name}, to a hundredth of a degree, about a kilometre", name = p.name));
    }
    done(position(p.at, 2))
}
/// Degrees, minutes and seconds.
pub fn sixty(cx: &mut Cx, a: &[Expr]) -> R {
    let p = place(cx, &a[0])?;
    let n = |x: f64, s: [&str; 2]| { let t = (x.abs() * 3600.0).round() as i64; format!("{}° {}′ {}″ {}", t / 3600, t / 60 % 60, t % 60, s[usize::from(x < 0.0)]) };
    if !p.exact { cx.note(say!("{name}, to about a kilometre", name = p.name)) }
    done(Expr::str(format!("{}, {}", n(p.at[0], ["N", "S"]), n(p.at[1], ["E", "W"]))))
}

// ---------- which lies farther ----------

pub fn read_side(t: &str) -> Option<Expr> {
    let t = plain(t);
    ["north", "south", "east", "west"].iter().find(|s| t == **s || t.strip_prefix(**s).is_some_and(|r| matches!(r, "ern" | "erly"))).map(|s| Expr::str(*s))
}
pub fn is_side(e: &Expr) -> bool {
    matches!(e.as_str(), Some("north" | "south" | "east" | "west"))
}
/// How far `p` is on that side of `q`, in degrees.
fn beyond(p: &Place, q: &Place, side: &Expr) -> f64 {
    let east = { let d = (p.at[1] - q.at[1]).rem_euclid(360.0); if d > 180.0 { d - 360.0 } else { d } };
    match side.as_str() { Some("north") => p.at[0] - q.at[0], Some("south") => q.at[0] - p.at[0], Some("east") => east, _ => -east }
}
fn compared(cx: &mut Cx, a: &Expr, b: &Expr, side: &Expr) -> R<(Place, Place, f64)> {
    let (p, q) = (place(cx, a)?, place(cx, b)?);
    let d = beyond(&p, &q, side);
    if d.abs() < 0.015 && !(p.exact && q.exact) { return cx.refuse(No::Undefined, say!("{a} and {b} lie equally far {side}, as exactly as the table has them", a = p.name, b = q.name, side)) }
    cx.note(say!("{a}: {x}. {b}: {y}", a = p.name, x = degrees(p.at), b = q.name, y = degrees(q.at)));
    if matches!(side.as_str(), Some("east" | "west")) { cx.note("East and west by the shorter way around the Earth") }
    Ok((p, q, d))
}
pub fn further(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q, d) = compared(cx, &a[1], &a[2], &a[0])?;
    cx.note(say!("By {d}° of {what}", d = rounded(d.abs(), 2), what = if matches!(a[0].as_str(), Some("north" | "south")) { "latitude" } else { "longitude" }));
    done(Expr::str(if d > 0.0 { p.name } else { q.name }))
}
pub fn is_beyond(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, _, d) = compared(cx, &a[0], &a[2], &a[1])?;
    done(Expr::sym(if d > 0.0 { "True" } else { "False" }))
}

// ---------- towns around, time in the air ----------

pub fn nearby(cx: &mut Cx, a: &[Expr]) -> R {
    let p = place(cx, &a[0])?;
    let (m, people) = (metres(&a[1]), a[2].as_i64().unwrap_or(0));
    if !(1000.0..=2_000_000.0).contains(&m) { return cx.refuse(No::Input, "Ask for the towns within 1 to 2000 km of a place") }
    if people < 0 { return cx.refuse(No::Input, "A town cannot have fewer than 0 people") }
    // The kernel measures on a sphere, which is up to 0.6 % off
    let v = cx.value(&Expr::call("TownsNear", vec![Expr::real(p.at[0]), Expr::real(p.at[1]), Expr::real(m / 1000.0 * 1.007), Expr::from(people)]))?;
    let mut t: Vec<([f64; 2], i64, &str)> = v.args().iter().filter_map(|r| { let r = r.args(); Some(([num(&r[2])?, num(&r[3])?], r[4].as_i64()?, r[0].as_str()?)) }).collect();
    t.sort_by_key(|x| std::cmp::Reverse(x.1));
    // The table has the districts of large cities as towns of their own. They lie where such a city needs its room, with 4000 people to a square kilometre
    let part = |k: usize| t[..k].iter().take_while(|c| c.1 > 2 * t[k].1).any(|c| {
        let (n, e) = ((c.0[0] - t[k].0[0]) * 111.2, (c.0[1] - t[k].0[1]) * 111.2 * c.0[0].to_radians().cos());
        (n * n + e * e) * std::f64::consts::PI < c.1 as f64 / 4000.0
    });
    let far = |k: usize| between(p.at, t[k].0).metres;
    let mut near: Vec<(f64, &str)> = (0..t.len()).filter(|k| !part(*k)).map(|k| (far(k), t[k].2)).filter(|x| x.0 <= m && x.0 > 700.0).take(21).collect();
    if near.is_empty() { return cx.refuse(No::Undefined, say!("There is no town with {n} people or more within {d} of {name}", n = people, d = a[1].clone(), name = p.name)) }
    cx.note(if near.len() > 20 { say!("The 20 largest towns with {p} people or more, the largest first, as the crow flies from {name}", p = people, name = p.name) } else { say!("Towns with {p} people or more, the largest first, as the crow flies from {name}", p = people, name = p.name) });
    cx.note("Districts of a large city are left out");
    near.truncate(20);
    done(Expr::list(near.into_iter().map(|x| rule(x.1, km(x.0, false))).collect()))
}
pub fn is_people(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (0..=100_000_000).contains(&n))
}
pub fn read_people(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches("people").trim_end_matches("inhabitants").trim().replace(',', "");
    let (n, k) = match t.strip_suffix(" million") { Some(n) => (n, 1_000_000), None => (t.as_str(), 1) };
    let n = &exact(n)?.as_rat()? * &quod_num::Rat::from(k);
    Some(Expr::rat(n)).filter(is_people)
}
pub fn flight(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q, w) = two(cx, a)?;
    close(cx, &p, &q, &w)?;
    if w.metres < 1.5e5 { return cx.refuse(No::Undefined, say!("{a} and {b} are only {d} apart, and hardly anybody flies that", a = p.name, b = q.name, d = km(w.metres, false))) }
    let minutes = (w.metres / 1000.0 / 850.0 * 60.0 + 30.0) / 5.0;
    cx.note(say!("An estimate for a flight without a stop: {d} at 850 km/h, and half an hour for climbing and landing. Timetables differ by an hour or two, because of the wind and of detours", d = km(w.metres, false)));
    done(quantity(Expr::frac(minutes.round() as i64 * 5, 60), "h"))
}

// ---------- the Earth ----------

pub fn horizon(cx: &mut Cx, a: &[Expr]) -> R {
    let h = metres(&a[0]);
    if h > 4e8 { return cx.refuse(No::Input, "From so far away one sees half of the Earth") }
    if h <= 0.0 { return cx.refuse(No::Input, "Say how high the eyes are, such as 1.7 m for somebody who stands on a beach") }
    let line = (2.0 * MEAN * h + h * h).sqrt();
    // The air bends the light, as if the Earth were larger by 7/6
    let bent = (7.0 / 3.0 * MEAN * h).sqrt();
    cx.note(say!("On a straight line from {h} above the sea, to where it touches a round Earth of 6371 km", h = a[0].clone()));
    if h < 12000.0 { cx.note(say!("One really sees a little farther, about {d}, because the air bends the light", d = quantity(rounded(bent / 1000.0, 1), "km"))) }
    done(quantity(rounded(line / 1000.0, if line < 1e6 { 1 } else { 0 }), "km"))
}
pub fn circumference(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Around the equator. Over the poles it is 40,007.863 km, because the Earth is a little flat");
    cx.note("From the ellipsoid WGS84, 24,901.461 miles");
    done(quantity(rounded(2.0 * std::f64::consts::PI * A / 1000.0, 3), "km"))
}
pub fn radius(cx: &mut Cx, a: &[Expr]) -> R {
    let b = latitude(cx, &a[0])?.to_radians();
    let (p, q) = (A * (A * b.cos()), A * (1.0 - F) * (A * (1.0 - F) * b.sin()));
    let r = (p.hypot(q)) / (A * b.cos()).hypot(A * (1.0 - F) * b.sin());
    cx.note("From the centre of the Earth to the level of the sea, on the ellipsoid WGS84: 6378.137 km at the equator, 6356.752 km at the poles, 6371.009 km on average");
    done(quantity(rounded(r / 1000.0, 3), "km"))
}
/// "50 degrees north", "35 S", or a place.
fn latitude(cx: &mut Cx, e: &Expr) -> R<f64> {
    match num(e) { Some(x) => Ok(x), None => Ok(place(cx, e)?.at[0]) }
}
pub fn is_latitude(e: &Expr) -> bool {
    num(e).is_some_and(|x| x.abs() <= 90.0)
}
pub fn read_latitude(t: &str) -> Option<Expr> {
    let t = plain(&t.replace('.', "\u{1}")).replace('\u{1}', ".");
    let t = t.replace("latitude", "").replace("degrees", "").replace("degree", "").replace('°', "");
    let t = t.trim();
    if t == "equator" { return Some(Expr::from(0)) }
    if let Some(p) = t.strip_suffix("pole") { return match p.trim() { "north" => Some(Expr::from(90)), "south" => Some(Expr::from(-90)), _ => None } }
    let south = t.ends_with("south") || t.ends_with('s');
    let n = exact(t.trim_end_matches("south").trim_end_matches("north").trim_end_matches(['n', 's']).trim())?.as_rat()?;
    Some(Expr::rat(if south { -&n } else { n })).filter(is_latitude)
}
/// Metres of a degree of longitude and of latitude.
fn degree_at(lat: f64) -> [f64; 2] {
    let b = lat.to_radians();
    let w = 1.0 - E2 * b.sin().powi(2);
    [A * b.cos() / w.sqrt(), A * (1.0 - E2) / w.powf(1.5)].map(f64::to_radians)
}
pub fn degree(cx: &mut Cx, a: &[Expr]) -> R {
    let lat = num(&a[0]).unwrap_or(0.0);
    let d = degree_at(lat);
    cx.note(say!("At a latitude of {lat}°, on the ellipsoid WGS84. A degree of longitude shrinks to nothing at the poles, and a degree of latitude hardly changes", lat = rounded(lat, 4)));
    done(Expr::list(vec![rule("one degree of longitude", km(d[0], true)), rule("one degree of latitude", km(d[1], true))]))
}
pub fn degrees_long(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("On the ellipsoid WGS84. A degree of longitude shrinks towards the poles; ask for it at a latitude, as in: length of one degree of longitude at 60 N");
    let mean = between([0.0, 0.0], [90.0, 0.0]).metres / 90.0;
    done(Expr::list(vec![rule("one degree of latitude, on average", km(mean, true)), rule("at the equator", km(degree_at(0.0)[1], true)), rule("at the poles", km(degree_at(90.0)[1], true)), rule("one degree of longitude at the equator", km(degree_at(0.0)[0], true))]))
}
pub fn is_corners(e: &Expr) -> bool {
    e.is_list() && (3..=10_000).contains(&e.args().len()) && e.args().iter().all(|p| (p.is_list() || p.args_of("GeoPosition").is_some()) && is_place(p))
}
pub fn surface(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20_000 * a[0].len() as u64)?;
    let mut v = vec![];
    for p in a[0].args() { v.push(place(cx, p)?.at) }
    let (s, l) = area(&v);
    if s.abs() < 1e-3 { return cx.refuse(No::Undefined, "These places lie on one line, so there is no area between them") }
    cx.note(say!("Inside the shortest lines from each corner to the next, on the ellipsoid WGS84. The way around is {l}", l = km(l, true)));
    if s.abs() > 1.2e14 { cx.note("The smaller side of the line is taken") }
    done(quantity(rounded(s.abs() / 1e6, 3), "km^2"))
}

/// "45 degrees", "north-east", "NE": a direction from north over east.
pub fn read_bearing(t: &str) -> Option<Expr> {
    let low = plain(t).replace(' ', "");
    let short = |s: &str| s.split('-').filter_map(|w| w.chars().next()).collect::<String>();
    if let Some(k) = SIDES.iter().position(|s| s.replace('-', "") == low || short(s) == low) { return Some(quantity(Expr::frac(k as i64 * 45, 2), "deg")) }
    let n = low.strip_suffix("degrees").or(low.strip_suffix("degree")).or(low.strip_suffix("deg")).or(low.strip_suffix('°'))?;
    let n = if t.contains('.') { t.trim().split([' ', '°', 'd']).next()? } else { n };
    exact(n.trim()).map(|v| quantity(v, "deg")).filter(is_bearing)
}
pub fn is_bearing(e: &Expr) -> bool {
    matches!(e.args_of("Quantity"), Some([v, u]) if u.as_str() == Some("deg") && num(v).is_some_and(|x| (-360.0..=360.0).contains(&x)))
}
pub fn said_bearing(e: &Expr) -> String {
    let d = e.args_of("Quantity").and_then(|a| num(&a[0])).unwrap_or(0.0);
    format!("{d}° ({})", compass(d))
}
/// "500 km north-east of paris": the whole question, because its words are all fillers or belong to a place.
pub fn read_step(t: &str) -> Option<Expr> {
    let low = t.trim().trim_end_matches('?').to_lowercase();
    let low = ["what is ", "what's ", "what lies ", "where is ", "go "].iter().find_map(|w| low.strip_prefix(w)).unwrap_or(&low).replace(" to the ", " ").replace(" due ", " ").replace(" from ", " of ");
    let (way, start) = low.split_once(" of ")?;
    let mut w = way.split_whitespace();
    let first = w.next()?;
    let cut = first.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(first.len());
    let n = exact(&first[..cut].replace(',', ""))?;
    let unit = if cut < first.len() { &first[cut..] } else { w.next()? };
    let unit = match unit { "km" | "kilometers" | "kilometres" | "kilometer" | "kilometre" => "km", "mi" | "miles" | "mile" => "mi", "m" | "meters" | "metres" => "m", _ => return None };
    let side = read_bearing(&w.collect::<Vec<_>>().join(" "))?;
    let start = start.trim();
    Some(Expr::call("GeoDestination", vec![read_place(start)?, quantity(n, unit), side]))
}
pub fn is_step(e: &Expr) -> bool {
    e.args_of("GeoDestination").is_some_and(|a| a.len() == 3) || e.args_of("GeoPosition").is_some() && is_place(e)
}
pub fn said_step(e: &Expr) -> String {
    let a = e.args_of("GeoDestination").unwrap_or(&[]);
    match a { [p, d, s] => { let d = d.args_of("Quantity").unwrap_or(&[]); format!("{} {}, {} from {}", d.first().map(Expr::to_string).unwrap_or_default(), d.get(1).and_then(Expr::as_str).unwrap_or(""), said_bearing(s), said_place(p)) } _ => said_place(e) }
}
/// `{111319.49, 90}`: metres and degrees.
pub fn is_pair(e: &Expr) -> bool {
    let of = |k: usize, unit: &str| e.at(k).is_some_and(|x| num(&x).is_some() || x.args_of("Quantity").and_then(|q| quod_area::unit::unit(q[1].as_str()?)).zip(quod_area::unit::unit(unit)).is_some_and(|(a, b)| a.dim == b.dim));
    e.is_list() && e.len() == 2 && of(0, "m") && of(1, "deg")
}
