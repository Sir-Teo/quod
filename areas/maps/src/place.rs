//! Places: what people type, and where it lies.
use crate::geodesic::P;
use crate::things;
use quod_area::draw::num;
use quod_area::unit::{exact, quantity};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::{Expr, Source};
use quod_num::Rat;
use std::sync::Arc;

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
/// A number with so many decimal places, as a fraction, so that it prints as it is meant.
pub fn rounded(x: f64, places: i32) -> Expr {
    let ten = 10f64.powi(places);
    Expr::frac((x * ten).round() as i64, ten as i64)
}
/// Metres as kilometres: whole ones, or to the metre if both ends were given in degrees.
pub fn km(m: f64, fine: bool) -> Expr {
    quantity(rounded(m / 1000.0, if fine { 3 } else { 0 }), "km")
}
pub fn source(cx: &mut Cx, who: &str, what: &str, licence: &str) {
    let mut s = Source::new(who, what);
    (s.licence, s.retrieved) = (licence.into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}

// ---------- what is typed ----------

/// "52.5, 13.4", "40.7 N 74 W", "N 40° 42' 46\" W 74° 0' 22\"": latitude and longitude in degrees.
pub fn read_degrees(t: &str) -> Option<[Expr; 2]> {
    let mut t = t.to_lowercase();
    for (a, b) in [("latitude", ""), ("longitude", ""), ("degrees", "°"), ("deg", "°"), ("north", "n"), ("south", "s"), ("east", "e"), ("west", "w"), ("\u{2032}", "'"), ("\u{2019}", "'"), ("''", "\""), ("\u{2033}", "\""), ("\u{201d}", "\""), ("º", "°"), ("\u{2212}", "-")] {
        t = t.replace(a, b);
    }
    // Degrees, minutes and seconds of one angle, its side, and whether a further number belongs to it
    let (mut all, mut now, mut side, mut more): (Vec<Rat>, Vec<Rat>, Option<char>, bool) = (vec![], vec![], None, false);
    let close = |now: &mut Vec<Rat>, side: &mut Option<char>, all: &mut Vec<Rat>| {
        let v = now.iter().enumerate().fold(Rat::from(0), |s, (k, x)| &s + &(x * &Rat::frac(1, [1, 60, 3600][k.min(2)])));
        // "13.4 E 52.5 N" is turned round
        let at = if matches!(side, Some('n' | 's')) { 0 } else { all.len() };
        all.insert(at, if matches!(side.take(), Some('s' | 'w')) { -&v } else { v });
        now.clear();
    };
    let mut rest = t.trim();
    while let Some(c) = rest.chars().next() {
        let n = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-'))).unwrap_or(rest.len());
        if n > 0 {
            if !more && !now.is_empty() { close(&mut now, &mut side, &mut all) }
            let v = exact(&rest[..n])?.as_rat()?;
            if !now.is_empty() && !(Rat::from(0)..Rat::from(60)).contains(&v) { return None }
            now.push(v);
        } else {
            match c {
                'n' | 's' | 'e' | 'w' if side.is_some() || now.is_empty() && !more => { if !now.is_empty() { close(&mut now, &mut side, &mut all) } side = Some(c) }
                'n' | 's' | 'e' | 'w' => { side = Some(c); close(&mut now, &mut side, &mut all) }
                ',' | ';' if !now.is_empty() => close(&mut now, &mut side, &mut all),
                ' ' | '°' | '\'' | '"' | ',' | ';' => {}
                _ => return None,
            }
        }
        more = if n > 0 { false } else { match c { '°' | '\'' => true, ' ' => more, _ => false } };
        rest = &rest[if n > 0 { n } else { c.len_utf8() }..];
        if all.len() > 2 || now.len() > 3 { return None }
    }
    if !now.is_empty() { close(&mut now, &mut side, &mut all) }
    let v: [Rat; 2] = all.try_into().ok()?;
    let v = v.map(Expr::rat);
    is_degrees(&v[0], &v[1]).then_some(v)
}
fn is_degrees(a: &Expr, b: &Expr) -> bool {
    [(a, 90.0), (b, 180.0)].iter().all(|(x, m)| num(x).is_some_and(|x| x.abs() <= *m))
}
/// Words that stand beside a place in such questions, or belong to the sky and to other subjects, and are no place.
const NOT: &str = " and in to at from of on is it a my here me home the there where how when what which who sun moon star stars galaxy mercury venus earth mars jupiter saturn uranus neptune pluto point points line plane origin center centre circle sphere ball car train plane planet planets space horizon map way road school work next last this that by per or with not no vector vectors light sound sea level equator ground surface each other both sirius andromeda iss word words string strings number numbers set sets vertex vertices node nodes side sides atom atoms electron country place somewhere anywhere nowhere bed sleep zero hash ";
/// A town, a mountain, a country, or latitude and longitude. A name is looked up when the answer is worked out, because the
/// tables with the names are fetched only then.
pub fn read_place(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('"').trim();
    let low = t.to_lowercase();
    let low = low.strip_prefix("the ").unwrap_or(&low);
    if let Some(lat) = match low { "north pole" => Some(90), "south pole" => Some(-90), _ => None } { return Some(Expr::ints(vec![lat, 0])) }
    if low.contains(|c: char| c.is_ascii_digit()) { return read_degrees(low).filter(|_| !low.starts_with(['(', '{'])).map(|v| Expr::list(v.to_vec())) }
    if let Some(k) = things::find(t) { return Some(Expr::str(things::own_name(k))) }
    let word = |w: &str| w.starts_with(char::is_alphabetic) && w.chars().all(|c| c.is_alphabetic() || matches!(c, '\'' | '-' | '.' | ',' | '\u{2019}')) && !NOT.contains(&format!(" {} ", w.trim_end_matches(',').to_lowercase()));
    if matches!(low, "city" | "town" | "cities" | "towns" | "one" | "two") { return None }
    (low.len() > 1 && !t.ends_with(',') && t.matches(',').count() < 3 && low.split_whitespace().count() < 5 && low.split_whitespace().all(|w| word(w) || matches!(w, "of" | "and" | "the") && low.split_whitespace().count() > 2 && low.split_whitespace().next() != Some(w))).then(|| Expr::str(&t[t.len() - low.len()..]))
}
pub fn is_place(e: &Expr) -> bool {
    at(e).as_str().is_some_and(|t| !t.trim().is_empty()) || matches!(at(e).args_of("List"), Some([a, b]) if is_degrees(a, b))
}
/// What `GeoPosition[...]` holds, the name in what `FeatureCard` tells, or the thing itself.
pub fn at(e: &Expr) -> &Expr {
    if let Some([v]) = e.args_of("GeoPosition") { return v }
    match e.args_of("List").and_then(|l| l.first()?.args_of("Rule")) { Some([k, name]) if k.as_str() == Some("name") => name, _ => e }
}
pub fn said_place(e: &Expr) -> String {
    match at(e).args_of("List") { Some([a, b]) => degrees([num(a).unwrap_or(0.0), num(b).unwrap_or(0.0)]), _ => at(e).as_str().unwrap_or("").into() }
}
/// 52.52° N, 13.41° E
pub fn degrees(p: P) -> String {
    let n = |x: f64, s: [&str; 2]| { let t = format!("{:.4}", x.abs()); format!("{}° {}", t.trim_end_matches('0').trim_end_matches('.'), s[usize::from(x < 0.0)]) };
    format!("{}, {}", n(p[0], ["N", "S"]), n(p[1], ["E", "W"]))
}
pub fn is_position(e: &Expr) -> bool {
    matches!(e.args_of("GeoPosition"), Some([v]) if matches!(v.args_of("List"), Some([a, b]) if is_degrees(a, b)))
}
pub fn read_position(t: &str) -> Option<Expr> {
    let t = t.trim();
    if !t.contains(['°', 'N', 'S', 'E', 'W', 'n', 's', 'e', 'w']) { return None }
    read_degrees(t).map(|v| Expr::call("GeoPosition", vec![Expr::list(v.to_vec())]))
}
pub fn position(p: P, places: i32) -> Expr {
    Expr::call("GeoPosition", vec![Expr::list(vec![rounded(p[0], places), rounded(p[1], places)])])
}

// ---------- where it lies ----------

pub struct Place {
    pub name: String,
    pub at: P,
    /// Given in degrees, and so as exact as they are.
    pub exact: bool,
    /// The two letters of the country, if a country was named.
    pub land: Option<String>,
    pub thing: Option<usize>,
}
pub struct Land {
    pub name: String,
    pub code: String,
    pub part: String,
    pub capital: String,
    pub at: Option<P>,
    pub beside: Vec<String>,
}
/// A country by any of its names.
pub fn land(cx: &mut Cx, name: &str) -> R<Option<Land>> {
    let v = cx.value(&Expr::call("CountryPosition", vec![Expr::str(name)]))?;
    let Some([n, c, p, k, a, b, l]) = v.args_of("List") else { return Ok(None) };
    let t = |e: &Expr| e.as_str().unwrap_or("").to_string();
    if t(c) == "GE" { cx.note("This is the country Georgia. For the state in the United States, name a town in it, such as Atlanta") }
    Ok(Some(Land { name: t(n), code: t(c), part: t(p), capital: t(k), at: num(a).zip(num(b)).map(|(a, b)| [a, b]), beside: l.args().iter().map(t).collect() }))
}
pub fn place(cx: &mut Cx, e: &Expr) -> R<Place> {
    if let Some([a, b]) = at(e).args_of("List") {
        let p = [num(a).unwrap_or(0.0), num(b).unwrap_or(0.0)];
        return Ok(Place { name: degrees(p), at: p, exact: true, land: None, thing: None });
    }
    let name = at(e).as_str().unwrap_or("").trim();
    if let Some(k) = things::find(name) {
        let t = things::thing(k);
        let Some(p) = t.at else { return cx.refuse(No::Unsupported, say!("There is no single point for {name} here", name = t.name)) };
        things::cited(cx, t);
        return Ok(Place { name: t.the(), at: p, exact: false, land: None, thing: Some(k) });
    }
    // "Monaco" and "Singapore" are both, and lie at the same place
    if let Some(l) = land(cx, name)? {
        let Some(p) = l.at else { return cx.refuse(No::Unsupported, say!("There is no town here that stands for {name}. Name a town in it", name = l.name)) };
        if l.capital != l.name { cx.note(say!("{name} is taken at its capital, {capital}. For another place in it, name a town", name = l.name, capital = l.capital)) }
        return Ok(Place { name: if l.capital == l.name { l.name } else { format!("{}, {}", l.capital, l.name) }, at: p, exact: false, land: Some(l.code), thing: None });
    }
    // "Ontario" is a town in California as well, and hardly anybody means that one
    if let Some((state, capital, within)) = crate::states::find(name) {
        cx.note(say!("{name} is taken at its capital, {capital}. For another place in it, name a town", name = state, capital));
        return place(cx, &Expr::str(format!("{capital}, {within}")));
    }
    let v = match cx.attempt(&Expr::call("CityPosition", vec![Expr::str(name)]), 5_000_000)? {
        Ok(v) => v,
        Err(why) => { let why = why.text(&|e| e.as_str().map_or_else(|| e.to_string(), String::from)).trim_end_matches('.').to_string(); return cx.refuse(No::Input, say!("{why}. Latitude and longitude work for every place, as in 52.5 N 13.4 E", why)) }
    };
    match v.args_of("List") {
        Some([said, _, a, b, _]) => Ok(Place { name: said.as_str().unwrap_or("").into(), at: [num(a).unwrap_or(0.0), num(b).unwrap_or(0.0)], exact: false, land: None, thing: None }),
        _ => cx.refuse(No::Input, say!("The place {e} is not known here", e)),
    }
}
pub fn plain(t: &str) -> String {
    let t = fold(t).replace(['-', '\u{2019}', '\'', '.', ','], " ");
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    t.strip_prefix("the ").map(String::from).unwrap_or(t)
}
