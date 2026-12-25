//! Countries: their borders, coasts, highest and lowest points.
use crate::place::*;
use quod_area::unit::{exact, quantity};
use quod_area::{pack, say, Cx, No, Pack, R};
use quod_expr::Expr;

static LANDS: Pack = pack!("lands.txt");
struct Row { code: &'static str, name: &'static str, borders: Vec<(&'static str, &'static str)>, coast: &'static str, high: [&'static str; 2], low: [&'static str; 2], mean: &'static str }
fn rows() -> impl Iterator<Item = Row> {
    LANDS.text().lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
        let [code, name, b, coast, h, hm, w, wm, mean] = l.split('\t').collect::<Vec<_>>()[..] else { return None };
        Some(Row { code, name, borders: b.split(' ').filter(|x| x.len() > 2).map(|x| x.split_at(2)).collect(), coast, high: [h, hm], low: [w, wm], mean })
    })
}
pub fn name(code: &str) -> Option<&'static str> {
    rows().find(|r| r.code == code).map(|r| r.name)
}
pub fn is_code(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.len() == 2 && t.bytes().all(|b| b.is_ascii_uppercase()))
}
pub fn read_code(t: &str) -> Option<Expr> {
    let e = Expr::str(t.trim().to_uppercase());
    // "UK" is not in the standard, and everybody writes it
    is_code(&e).then(|| if e.as_str() == Some("UK") { Expr::str("GB") } else { e })
}
pub fn of_code(cx: &mut Cx, a: &[Expr]) -> R {
    let code = a[0].as_str().unwrap_or("");
    match name(code) { Some(n) => { book(cx); done(Expr::str(n)) } None => cx.refuse(No::Input, say!("No country here has the two letters {code}", code)) }
}
/// With "the" where it belongs.
pub fn the(n: &str) -> String {
    let the = ["United", "Netherlands", "Philippines", "Bahamas", "Gambia", "Maldives", "Democratic", "Republic", "Central", "Dominican", "British", "Cayman", "Cook", "Falkland", "Faroe", "Marshall", "Northern", "Solomon", "Turks", "U.S.", "Comoros", "Seychelles"].iter().any(|w| n.starts_with(w));
    if the { format!("the {n}") } else { n.into() }
}
fn book(cx: &mut Cx) {
    source(cx, "CIA World Factbook", "borders, coasts and heights of countries, last edition, February 2026", "public domain")
}
fn country(cx: &mut Cx, e: &Expr) -> R<Land> {
    match land(cx, e.as_str().unwrap_or(""))? { Some(l) => Ok(l), None => cx.refuse(No::Input, say!("There is no country of the name {e} here", e)) }
}
fn row(cx: &mut Cx, e: &Expr) -> R<Row> {
    let l = country(cx, e)?;
    match rows().find(|r| r.code == l.code) { Some(r) => { book(cx); Ok(r) } None => cx.refuse(No::Unsupported, say!("There are no figures for {name} here", name = the(&l.name))) }
}
/// The border of two countries in km, as both files of the Factbook have it.
fn border(a: &str, b: &str) -> Vec<&'static str> {
    let one = |a: &str, b: &str| rows().find(|r| r.code == a).and_then(|r| r.borders.iter().find(|x| x.0 == b).map(|x| x.1));
    let mut v: Vec<_> = one(a, b).into_iter().chain(one(b, a)).collect();
    v.dedup();
    v
}
fn km(t: &str) -> Expr {
    exact(t).map_or(Expr::null(), |v| quantity(v, "km"))
}
pub fn neighbours(cx: &mut Cx, a: &[Expr]) -> R {
    let l = country(cx, &a[0])?;
    if l.beside.is_empty() { cx.note(say!("{name} has no border on land", name = l.name)); return done(Expr::list(vec![])) }
    let mut v: Vec<(&str, Option<&str>)> = l.beside.iter().filter_map(|c| Some((name(c)?, border(&l.code, c).first().copied()))).collect();
    v.sort_by(|a, b| { let n = |x: Option<&str>| x.and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0); n(b.1).total_cmp(&n(a.1)) });
    book(cx);
    if v.iter().any(|x| x.1.is_none()) { cx.note("Where no length stands, the source has none") }
    if l.code == "FR" { cx.note("With its regions overseas France borders Brazil and Suriname as well") }
    done(Expr::list(v.into_iter().map(|(n, x)| match x { Some(x) => rule(n, km(x)), None => Expr::str(n) }).collect()))
}
pub fn border_length(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (country(cx, &a[0])?, country(cx, &a[1])?);
    if p.code == q.code { return cx.refuse(No::Input, "These are two names of one country") }
    let v = border(&p.code, &q.code);
    book(cx);
    match v[..] {
        [] => cx.refuse(No::Undefined, say!("{a} and {b} have no border on land with each other", a = the(&p.name), b = the(&q.name))),
        [x] => done(km(x)),
        [x, y, ..] => { cx.note(say!("The source has {x} with the one country and {y} with the other", x = km(x), y = km(y))); done(km(x)) }
    }
}
pub fn touches(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (country(cx, &a[0])?, country(cx, &a[1])?);
    if p.code == q.code { return cx.refuse(No::Input, "These are two names of one country") }
    let yes = p.beside.contains(&q.code) || !border(&p.code, &q.code).is_empty();
    if yes { if let Some(x) = border(&p.code, &q.code).first() { book(cx); cx.note(say!("The border is {x} long", x = km(x))) } } else { cx.note("On land. Borders in the sea are not counted here") }
    done(Expr::sym(if yes { "True" } else { "False" }))
}
pub fn coast(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    if r.coast.is_empty() { return cx.refuse(No::Unsupported, say!("There is no figure for the coast of {name} here", name = the(r.name))) }
    if r.coast == "0" {
        cx.note(if matches!(r.code, "KZ" | "UZ" | "AZ" | "TM") { say!("{name} has no coast at an ocean, but one at the Caspian Sea or the Aral Sea, which count as lakes here", name = r.name) } else { say!("{name} is landlocked", name = the(r.name)) });
    } else {
        cx.note("The finer one measures, the longer a coast becomes, so other sources have other figures; compare only figures of one source");
    }
    done(km(r.coast))
}
fn point(cx: &mut Cx, e: &Expr, high: bool) -> R {
    if e.as_str() == Some("World") {
        book(cx);
        cx.note(if high { "Above the sea level. Mauna Kea is higher from its foot on the sea floor" } else { "On dry land. The rock under the Denman Glacier in Antarctica lies more than 3500 m below the sea level, and the Challenger Deep in the Pacific Ocean 10,924 m" });
        let (n, m) = if high { ("Mount Everest", 8849) } else { ("Dead Sea", -431) };
        return done(Expr::list(vec![rule(n, quantity(Expr::from(m), "m"))]));
    }
    let r = row(cx, e)?;
    let [n, m] = if high { r.high } else { r.low };
    let Some(v) = exact(m) else { return cx.refuse(No::Unsupported, say!("There is no figure for this in {name} here", name = the(r.name))) };
    if !high && m == "0" { cx.note("The level of the sea") }
    if !r.mean.is_empty() { cx.note(say!("On average {name} lies {m} m above the sea", name = the(r.name), m = r.mean)) }
    match (r.code, high) {
        ("NL", true) => cx.note("Mount Scenery is on Saba in the Caribbean. In Europe it is the Vaalserberg, 322 m"),
        ("DK", true) => cx.note("In Denmark itself. In the kingdom it is Gunnbjørn Fjeld in Greenland, 3694 m"),
        ("AU", true) => cx.note("On the mainland. Mawson Peak on Heard Island, 2745 m, belongs to Australia too"),
        _ => {}
    }
    done(Expr::list(vec![rule(n, quantity(v, "m"))]))
}
pub fn highest(cx: &mut Cx, a: &[Expr]) -> R {
    point(cx, &a[0], true)
}
pub fn lowest(cx: &mut Cx, a: &[Expr]) -> R {
    point(cx, &a[0], false)
}
/// Countries without a coast at an ocean, of the world or of a continent.
pub fn landlocked(cx: &mut Cx, a: &[Expr]) -> R {
    let place = a[0].as_str().and_then(crate::things::part).unwrap_or("the world");
    let mut v = vec![];
    for r in rows().filter(|r| r.coast == "0") {
        if place == "the world" || land(cx, r.name)?.is_some_and(|l| l.part == place) { v.push(r.name) }
    }
    v.sort_unstable();
    book(cx);
    cx.note(say!("{n} of them. Coasts at the Caspian Sea, a lake, do not count. Liechtenstein and Uzbekistan have only neighbours without a coast as well", n = v.len() as i64));
    done(Expr::list(v.into_iter().map(Expr::str).collect()))
}
pub fn meet(a: &str, b: &str) -> bool {
    !border(a, b).is_empty()
}
