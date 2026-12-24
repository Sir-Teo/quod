//! Towns, days and clocks: what the other areas know about them, asked by name.
use crate::series::{Body, BODIES};
use crate::time::*;
use quod_area::unit::quantity;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn text(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
/// A number with a few places, as a fraction, so that it prints as it is meant.
pub fn rounded(x: f64, places: i32) -> Expr {
    let ten = 10f64.powi(places);
    Expr::frac((x * ten).round() as i64, ten as i64)
}
pub fn with(x: f64, places: i32, u: &str) -> Expr {
    quantity(rounded(x, places), u)
}

// ---------- places ----------

/// `Berlin`, `Paris, France`, `New York`; or `52.5, 13.4` and `52.5 N 13.4 E` for any other place.
pub fn read_place(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('"').trim();
    let low = t.to_lowercase().replace('°', " ");
    if low.contains(|c: char| c.is_ascii_digit()) {
        let mut v = vec![];
        for w in low.split([' ', ',']).filter(|w| !w.is_empty()) {
            let side = w.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-'));
            let n = quod_area::unit::exact(&w[..w.len() - side.len()]);
            match (n, side) {
                (Some(n), "" | "n" | "e") => v.push(n),
                (Some(n), "s" | "w") => v.push(Expr::rat(-&n.as_rat()?)),
                (None, "s" | "w") => { let n = v.pop()?; v.push(Expr::rat(-&n.as_rat()?)) }
                (None, "n" | "e") if !v.is_empty() => {}
                _ => return None,
            }
        }
        return Some(Expr::list(v)).filter(is_place);
    }
    // What stands beside a place in such questions and is none itself
    const NOT: &str = " and in to time now between is it am pm at from on of noon midnight today tomorrow tonight yesterday next last this week month year evening morning night day the a my here me when what where sun moon january february march april june july august september october november december jan feb mar apr jun jul aug sep sept oct nov dec spring summer autumn fall winter mercury venus mars jupiter saturn uranus neptune planet planets sunrise sunset visible sky eclipse full monday tuesday wednesday thursday friday saturday sunday ";
    let word = |w: &str| w.starts_with(char::is_alphabetic) && w.chars().all(|c| c.is_alphabetic() || matches!(c, '\'' | '-' | '.' | ',' | '’')) && !NOT.contains(&format!(" {} ", w.trim_end_matches(',').to_lowercase()));
    (!t.is_empty() && low != "new" && !t.ends_with(',') && t.matches(',').count() < 2 && t.split_whitespace().count() < 5 && t.split_whitespace().all(word)).then(|| Expr::str(t))
}
pub fn is_place(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.trim().is_empty()) || matches!(e.args_of("List"), Some([a, b]) if [(a, 90.0), (b, 180.0)].iter().all(|(x, m)| quod_area::draw::num(x).is_some_and(|x| x.abs() <= *m)))
}
pub fn said_place(e: &Expr) -> String {
    match e.args_of("List") { Some([a, b]) => { let n = |x: &Expr| quod_area::draw::num(x).unwrap_or(0.0); format!("latitude {}, longitude {}", n(a), n(b)) } _ => e.as_str().unwrap_or("").into() }
}
pub struct Place {
    pub name: String,
    pub spot: Spot,
    /// What the area of clocks may know the place by; nothing where only degrees were given.
    zones: Vec<String>,
}
const SPACE: &str = "Fitted to the planetary ephemeris DE440 (Park, Folkner, Williams, Boggs 2021)";
/// The source behind everything here.
pub fn jpl(cx: &mut Cx) {
    let mut s = Source::new("NASA/JPL", SPACE);
    (s.licence, s.valid, s.retrieved) = ("free to use with credit".into(), Some("1900 to 2100".into()), "2026-12-24".into());
    cx.source(Arc::new(s));
}
pub fn place(cx: &mut Cx, e: &Expr) -> R<Place> {
    let deg = |x: &Expr| quod_area::draw::num(x).unwrap_or(0.0);
    if let Some([a, b]) = e.args_of("List") {
        return Ok(Place { name: said_place(e), spot: Spot { lat: deg(a), lon: deg(b) }, zones: vec![] });
    }
    if e.as_str() == Some(HERE) {
        return cx.refuse(No::Input, "Say where: this is another time in every town. Write, for example, sunrise in Berlin");
    }
    let v = match cx.attempt(&Expr::call("CityPosition", vec![e.clone()]), 5_000_000)? {
        Ok(v) => v,
        Err(why) => { let why = why.text(&|e| e.as_str().map_or_else(|| e.to_string(), String::from)).trim_end_matches('.').to_string(); return cx.refuse(No::Input, say!("{why}. Latitude and longitude work for every place, as in sunrise at 52.5, 13.4", why)) }
    };
    let Some([said, land, lat, lon]) = v.args_of("List") else { return cx.refuse(No::Input, say!("The town {e} is not known here", e)) };
    let (said, land) = (said.as_str().unwrap_or("").to_string(), land.as_str().unwrap_or("").to_string());
    let bare = said.split(',').next().unwrap_or("").to_string();
    Ok(Place { zones: vec![e.as_str().unwrap_or("").into(), said.clone(), bare, land], name: said, spot: Spot { lat: deg(lat), lon: deg(lon) } })
}
/// The place that stands for "nobody said where".
pub const HERE: &str = "here";

// ---------- days and clocks ----------

/// Year, month, day of a `DateObject`, and its time if it has one.
pub fn numbers(e: &Expr) -> Vec<i64> {
    match e.args() { [v] if v.is_list() => (0..v.len()).filter_map(|k| v.at(k)?.as_i64()).collect(), _ => vec![] }
}
fn within(cx: &Cx, y: i64) -> R<()> {
    if YEARS.contains(&y) { Ok(()) } else { cx.refuse(No::Unsupported, "The positions of Sun, Moon and planets are known here for the years 1900 to 2100") }
}
/// The day that is asked for.
pub fn day(cx: &Cx, e: &Expr) -> R<[i64; 3]> {
    match numbers(e)[..] { [y, m, d, ..] => { within(cx, y)?; Ok([y, m, d]) } _ => cx.refuse(No::Input, "This needs a day, such as 24 december 2026") }
}
/// A moment in universal time. A day alone is taken at noon, and that is said.
pub fn moment(cx: &mut Cx, e: &Expr) -> R<f64> {
    match numbers(e)[..] {
        [y, m, d] => { within(cx, y)?; cx.note("For noon of this day in universal time"); Ok(midnight(y, m, d) + 0.5) }
        [y, m, d, h, min, s] => { within(cx, y)?; Ok(midnight(y, m, d) + (h * 3600 + min * 60 + s) as f64 / 86400.0) }
        _ => cx.refuse(No::Input, "This needs a day, such as 24 december 2026"),
    }
}
/// The year of a `YearNumber`: a number, or the year of today.
pub fn year(cx: &Cx, e: &Expr) -> R<i64> {
    let y = e.as_i64().or_else(|| numbers(e).first().copied());
    match y { Some(y) => { within(cx, y)?; Ok(y) } None => cx.refuse(No::Input, "This needs a year, such as 2027") }
}
pub fn date(v: [i64; 6]) -> Expr {
    Expr::call("DateObject", vec![Expr::ints(v.to_vec())])
}
/// The clocks of a place. Where they are not known, everything is said in universal time.
pub struct Clock { zone: Option<String> }
impl Clock {
    pub fn new(cx: &mut Cx, p: &Place, y: i64) -> R<Clock> {
        // The area of clocks works for these years
        if (2000..=2099).contains(&y) {
            for z in &p.zones {
                if cx.attempt(&local(z, [y, 1, 15, 12, 0, 0]), 2_000_000)?.is_ok_and(|v| numbers(&v).len() == 6) {
                    return Ok(Clock { zone: Some(z.clone()) });
                }
            }
        }
        cx.note(if p.zones.is_empty() { "In universal time (UTC), because degrees alone do not say which clocks are in use there" } else { "In universal time (UTC): the clocks of this place are not known here for this year" });
        Ok(Clock { zone: None })
    }
    /// The date and time that the clocks there show, to the minute.
    pub fn at(&self, cx: &mut Cx, ut: f64) -> R<[i64; 6]> {
        let u = civil(ut, 60);
        let Some(z) = &self.zone else { return Ok(u) };
        let v = cx.value(&local(z, u))?;
        numbers(&v).try_into().or_else(|_| cx.refuse(No::Unsupported, "The time of this place cannot be worked out"))
    }
    /// The moments among these that fall on a day by the clocks there.
    pub fn on(&self, cx: &mut Cx, d: [i64; 3], all: Vec<(f64, bool)>) -> R<Vec<([i64; 6], bool, f64)>> {
        let mut out = vec![];
        for (t, up) in all {
            let l = self.at(cx, t)?;
            if l[..3] == d { out.push((l, up, t)) }
        }
        Ok(out)
    }
    /// Between which moments a day there certainly lies.
    pub fn around(&self, [y, m, d]: [i64; 3]) -> (f64, f64) {
        let t = midnight(y, m, d);
        if self.zone.is_some() { (t - 14.0 / 24.0, t + 36.0 / 24.0) } else { (t, t + 1.0) }
    }
}
fn local(zone: &str, u: [i64; 6]) -> Expr {
    Expr::call("LocalTime", vec![Expr::str(zone), date(u)])
}
/// `8:15`
pub fn clock(v: [i64; 6]) -> String {
    format!("{}:{:02}", v[3], v[4])
}
/// `7 h 42 min`
pub fn length(days: f64) -> String {
    let m = (days * 1440.0).round() as i64;
    if m < 60 { format!("{m} min") } else { format!("{} h {} min", m / 60, m % 60) }
}

// ---------- bodies ----------

pub fn read_body(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let low = low.strip_prefix("the ").or_else(|| low.strip_prefix("planet ")).unwrap_or(&low);
    match low {
        "sun" => Some(Expr::str("Sun")),
        "moon" => Some(Expr::str("Moon")),
        n => read_planet(n),
    }
}
pub fn read_planet(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let low = low.strip_prefix("the planet ").or_else(|| low.strip_prefix("planet ")).unwrap_or(&low);
    BODIES.iter().find(|b| **b != "Earth" && b.to_lowercase() == low).map(|b| Expr::str(*b))
}
pub fn is_body(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| body(t).is_some())
}
pub fn is_planet(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| matches!(body(t), Some(Body::Planet(_))))
}
pub fn body(t: &str) -> Option<Body> {
    match t { "Sun" => Some(Body::Sun), "Moon" => Some(Body::Moon), n => BODIES.iter().position(|b| *b == n && n != "Earth").map(Body::Planet) }
}
pub fn the(cx: &Cx, e: &Expr) -> R<(Body, &'static str)> {
    match e.as_str().and_then(body) {
        Some(Body::Sun) => Ok((Body::Sun, "the Sun")),
        Some(Body::Moon) => Ok((Body::Moon, "the Moon")),
        Some(Body::Planet(k)) => Ok((Body::Planet(k), BODIES[k])),
        None => cx.refuse(No::Input, "This is known for the Sun, the Moon, Mercury, Venus, Mars, Jupiter, Saturn, Uranus and Neptune"),
    }
}
