//! Shooting stars: the night in which the Earth is at the thickest part of each stream.
use crate::base::*;
use quod_area::{Cx, No, R};
use quod_expr::Expr;

/// The Sun's longitude at the best time (J2000, IAU Meteor Data Center); meteors an hour in a dark sky, days in which some fall,
/// speed in km/s and the body the dust comes from (NASA). Empty where NASA gives no figure.
struct Shower { name: &'static str, also: &'static str, sun: f64, rate: &'static str, span: &'static str, speed: &'static str, from: &'static str, inside: &'static str }
const fn s(name: &'static str, also: &'static str, sun: f64, rate: &'static str, span: &'static str, speed: &'static str, from: &'static str, inside: &'static str) -> Shower {
    Shower { name, also, sun, rate, span, speed, from, inside }
}
const ALL: [Shower; 13] = [
    s("Quadrantids", "quadrantid", 283.1, "about 120", "", "40.4", "asteroid 2003 EH1", "Bo\u{f6}tes"),
    s("Lyrids", "lyrid|april lyrids", 32.3, "about 18", "14 to 30 April", "49", "comet C/1861 G1 Thatcher", "Lyra"),
    s("Eta Aquariids", "eta aquariid|eta aquarids|eta aquarid|aquariids|aquarids|may aquariids", 45.7, "10 to 50, more in the south", "19 April to 28 May", "65.4", "Halley's Comet", "Aquarius"),
    s("Southern Delta Aquariids", "delta aquariids|delta aquarids|delta aquariid|delta aquarid|southern delta aquarids", 127.6, "about 25", "12 July to 23 August", "41", "perhaps comet 96P/Machholz", "Aquarius"),
    s("Alpha Capricornids", "capricornids|alpha capricornid", 125.8, "", "", "", "", "Capricornus"),
    s("Perseids", "perseid|tears of st lawrence|tears of saint lawrence|august shooting stars|august meteors", 140.1, "50 to 100", "17 July to 24 August", "59", "comet Swift-Tuttle", "Perseus"),
    s("Draconids", "draconid|giacobinids", 195.4, "", "", "", "comet Giacobini-Zinner", "Draco"),
    s("Orionids", "orionid", 208.0, "about 20", "2 October to 7 November", "66", "Halley's Comet", "Orion"),
    s("Southern Taurids", "taurids|taurid", 221.6, "", "", "", "comet Encke", "Taurus"),
    s("Northern Taurids", "", 227.3, "", "", "", "", "Taurus"),
    s("Leonids", "leonid", 235.0, "about 15", "6 to 30 November", "69.7", "comet Tempel-Tuttle", "Leo"),
    s("Geminids", "geminid|december shooting stars|december meteors", 262.0, "about 150", "4 to 17 December", "35", "asteroid Phaethon", "Gemini"),
    s("Ursids", "ursid", 270.5, "", "", "", "comet Tuttle", "Ursa Minor"),
];
fn find(t: &str) -> Option<&'static Shower> {
    let p = plain(t);
    let p = [" meteor showers", " meteor shower", " meteors", " shower", " shooting stars"].iter().find_map(|w| p.strip_suffix(w)).unwrap_or(&p);
    ALL.iter().find(|x| plain(x.name) == p || !p.is_empty() && x.also.split('|').any(|a| a == p))
}
pub fn is(e: &Expr) -> bool { e.as_str().and_then(find).is_some() }
pub fn read(t: &str) -> Option<Expr> { find(t).map(|x| text(x.name)) }
/// The longitude of the Sun against the stars of 2000, to a hundredth of a degree (Astronomical Almanac, low precision).
fn sun(jd: f64) -> f64 {
    let n = jd - 2451545.0;
    let g = (357.528 + 0.9856003 * n).to_radians();
    (280.460 + 0.9856474 * n + 1.915 * g.sin() + 0.020 * (2.0 * g).sin() - 50.29 / 3600.0 * n / 365.25).rem_euclid(360.0)
}
/// The moment in a year at which the Sun is there.
fn moment(x: &Shower, y: i64) -> f64 {
    let first = julian([y, 1, 1]);
    // The Quadrantids begin the year, and no other stream is near its end
    let mut t = first + (x.sun - sun(first)).rem_euclid(360.0) / 0.9856;
    for _ in 0..6 { t += (x.sun - sun(t) + 180.0).rem_euclid(360.0) - 180.0; }
    t
}
/// The evening of the night that is nearest to the moment, by universal time.
fn evening(t: f64) -> [i64; 3] { civil(t - 0.5) }
fn night(t: f64) -> String {
    let (a, b) = (evening(t), civil(julian(evening(t)) + 1.0));
    if a[1] == b[1] { format!("{} to {} {}", a[2], b[2], MONTHS[a[1] as usize - 1]) } else { format!("{} {} to {} {}", a[2], MONTHS[a[1] as usize - 1], b[2], MONTHS[b[1] as usize - 1]) }
}
fn moon(cx: &mut Cx, t: f64) -> R<Option<Expr>> {
    let e = cx.value(&Expr::call("MoonPhase", vec![date(civil(julian(evening(t)) + 1.0))]))?;
    Ok(e.args().iter().find_map(|r| r.args_of("Rule").filter(|r| r[0].as_str() == Some("lit")).map(|r| r[1].clone())))
}
fn cite(cx: &mut Cx) {
    source(cx, "IAU Meteor Data Center", "where the Earth meets each stream", "facts, free to use");
    source(cx, "NASA", "meteor showers, science.nasa.gov", "public domain");
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(x) = a[0].as_str().and_then(find) else { return cx.refuse(No::Input, "This shower is not in the table here") };
    let y = year(cx, &a[1], 1950, 2100)?;
    let t = moment(x, y);
    let mut v = vec![rule("name", text(x.name)), rule("best night", text(format!("{} {y}", night(t))))];
    if let Some(m) = moon(cx, t)? { v.push(rule("Moon lit", m)) }
    for (k, e) in [("meteors an hour", x.rate), ("some fall from", x.span)] { if !e.is_empty() { v.push(rule(k, text(e))) } }
    if !x.speed.is_empty() { v.push(rule("speed", sized(x.speed, "km/s"))) }
    if !x.from.is_empty() { v.push(rule("dust of", text(x.from))) }
    v.push(rule("seem to come from", text(x.inside)));
    cite(cx);
    cx.note("From the evening of the first day to the morning of the second. The best time is known to about half a day, so the nights beside it can be as good");
    if !x.rate.is_empty() { cx.note("The number holds for a clear dark sky without the Moon. From a town it is far smaller") }
    done(list(v))
}
pub fn of_year(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0], 1950, 2100)?;
    let mut v: Vec<(f64, &Shower)> = ALL.iter().map(|x| (moment(x, y), x)).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    for (t, x) in v {
        let lit = moon(cx, t)?.and_then(|m| m.args().first().and_then(Expr::as_i64)).map(|p| format!(", Moon {p} % lit")).unwrap_or_default();
        out.push(rule(x.name, text(format!("{}{lit}", night(t)))));
    }
    cite(cx);
    cx.note("The night in which most fall, from evening to morning. The best three are the Quadrantids, the Perseids and the Geminids. A bright Moon hides the faint ones");
    done(list(out))
}
pub fn next(cx: &mut Cx, a: &[Expr]) -> R {
    let d = given(cx, &a[0])?;
    let y = year(cx, &Expr::from(d[0]), 1950, 2099)?;
    let from = julian(d);
    let best = [y, y + 1].into_iter().flat_map(|y| ALL.iter().map(move |x| (moment(x, y), x, y))).filter(|(t, ..)| julian(evening(*t)) >= from).min_by(|a, b| a.0.total_cmp(&b.0));
    match best { Some((_, x, y)) => facts(cx, &[text(x.name), Expr::from(y)]), None => cx.refuse(No::Unsupported, "None was found") }
}
/// "next perseids": the stream of this year if its night is still to come.
pub fn next_of(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(x) = a[0].as_str().and_then(find) else { return cx.refuse(No::Input, "This shower is not in the table here") };
    let d = given(cx, &a[1])?;
    let y = year(cx, &Expr::from(d[0]), 1950, 2099)?;
    facts(cx, &[a[0].clone(), Expr::from(if julian(evening(moment(x, y))) >= julian(d) { y } else { y + 1 })])
}
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    ALL.iter().for_each(|x| x.also.split('|').chain([x.name]).for_each(&mut *f))
}
pub fn read_alone(t: &str) -> Option<Expr> {
    let p = plain(t);
    let (name, y) = match p.rsplit_once(' ') { Some((n, y)) if y.len() == 4 && y.bytes().all(|b| b.is_ascii_digit()) => (n.strip_suffix(" in").unwrap_or(n), Some(y.parse::<i64>().ok()?)), _ => (p.as_str(), None) };
    Some(Expr::call("MeteorShower", [text(find(name)?.name)].into_iter().chain(y.map(Expr::from)).collect()))
}
pub fn is_told(e: &Expr) -> bool {
    e.args_of("MeteorShower").is_some() || e.is_list() && e.args().get(1).and_then(|r| r.args_of("Rule")).is_some_and(|r| r[0].as_str() == Some("best night"))
}
pub fn said(e: &Expr) -> String {
    let y = e.args().get(1).and_then(Expr::as_i64).map(|y| format!(", {y}")).unwrap_or_default();
    if e.is_list() { e.to_string() } else { format!("{}{y}", crate::things::said(e)) }
}
