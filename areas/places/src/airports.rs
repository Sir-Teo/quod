//! Airports with flights by timetable, and their codes.
use crate::base::*;
use quod_area::unit::quantity;
use quod_area::{pack, say, Cx, No, Out, Pack, R};
use quod_expr::Expr;

static AIRPORTS: Pack = pack!("airports.txt");
/// Code, code of four letters, name, town, country, latitude, longitude, height in feet, size.
type Row = [&'static str; 11];

fn code(t: &str) -> bool { t.len() == 3 && t.bytes().all(|b| b.is_ascii_uppercase()) }
/// Codes of large airports that stand for one also when they stand alone; not SIN, MAX or USD.
fn known(t: &str) -> bool {
    code(t) && include_str!("codes.names").trim().as_bytes().chunks(3).any(|c| c == t.as_bytes())
}
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    NICK.iter().for_each(|n| f(n.0))
}
pub fn read_alone(t: &str) -> Option<Expr> { read(t).map(|a| Expr::call("AirportFacts", vec![a])) }
/// "LHR", "JFK airport", "heathrow airport", "airport of lisbon": looked up when the answer is worked out.
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = t.strip_prefix("the ").unwrap_or(t);
    // "KSEA": pilots put a K before the code of an airport in the United States
    if known(t) || t.len() == 4 && t.strip_prefix('K').is_some_and(known) { return Some(Expr::str(format!("{t} airport"))) }
    let low = t.to_lowercase();
    let bare = ["international airport", "intl airport", "airport"].iter().find_map(|w| low.strip_suffix(w)).map(|r| t[..r.len()].trim())
        .or_else(|| ["airport of ", "airport in ", "airport "].iter().find(|w| low.starts_with(*w)).map(|w| t[w.len()..].trim()));
    let bare = match bare { Some(b) => b, None if nick(&plain(t)).is_some() => t, None => return None };
    let first = bare.split(' ').next().unwrap_or("").to_lowercase();
    if bare.is_empty() || bare.split(' ').count() > 6 || ["what", "which", "the", "an", "a", "nearest", "busiest", "largest", "code", "codes", "biggest", "closest", "how", "is", "iata", "where", "from", "distance", "international", "main"].contains(&first.as_str()) { return None }
    Some(Expr::str(format!("{bare} airport")))
}
/// Where only an airport can be meant, any three capitals are a code: "from HNL", which is also the money of Honduras.
pub fn read_end(t: &str) -> Option<Expr> {
    // In small letters too, where no town, country or word is spelt like it
    const TOWNS: &str = "aba aga ala alb ath aus awa bah bel ben bes bla blr blz boo bwa can cay cck cok cxr dar del dza eze fez fra geo gib goa gum hkg hnd hof hun ilo ind inn kim kos lae lao lca lop lux luz man mao mco mex mid ncl ode oss per phl poa reu rho roc san sea sxm syr tak tls tun ufa waw";
    let t = t.trim();
    let small = || Some(t.to_uppercase()).filter(|c| t.chars().all(|c| c.is_ascii_lowercase()) && known(c) && !TOWNS.split(' ').any(|n| n == t));
    read(t).or_else(|| code(t).then(|| t.to_string()).or_else(small).map(|c| Expr::str(format!("{c} airport"))))
}
pub fn is(e: &Expr) -> bool {
    e.as_str().and_then(|t| t.strip_suffix(" airport")).is_some_and(|t| !t.trim().is_empty())
}
/// Names that people use and the table does not have.
fn nick(t: &str) -> Option<&'static str> {
    // Also behind the town: "tokyo haneda", "london heathrow"
    NICK.iter().find(|n| plain(n.0) == t || t.strip_suffix(&plain(n.0)).is_some_and(|r| r.ends_with(' ') && r.split(' ').count() < 5 && !n.0.contains("jfk"))).map(|n| n.1)
}
const NICK: &[(&str, &str)] = &[("heathrow", "LHR"), ("gatwick", "LGW"), ("stansted", "STN"), ("luton", "LTN"), ("o'hare", "ORD"), ("ohare", "ORD"), ("midway", "MDW"), ("laguardia", "LGA"), ("schiphol", "AMS"), ("charles de gaulle", "CDG"), ("roissy", "CDG"), ("orly", "ORY"), ("changi", "SIN"), ("narita", "NRT"), ("haneda", "HND"), ("kansai", "KIX"), ("fiumicino", "FCO"), ("malpensa", "MXP"), ("linate", "LIN"), ("barajas", "MAD"), ("el prat", "BCN"), ("incheon", "ICN"), ("logan", "BOS"), ("dulles", "IAD"), ("sea-tac", "SEA"), ("john f kennedy", "JFK"), ("jfk", "JFK"), ("lax", "LAX"), ("kloten", "ZRH"), ("arlanda", "ARN"), ("gardermoen", "OSL"), ("ben gurion", "TLV"), ("love field", "DAL")];
/// Airports far from the town that people fly to with them, and without its name.
const SERVES: &[(&str, &str)] = &[("EWR", "new york"), ("BGY", "milan"), ("BVA", "paris"), ("BWI", "washington"), ("FLL", "miami")];
fn table(cx: &mut Cx) -> impl Iterator<Item = Row> + Clone + use<> {
    source(cx, "OurAirports", "airports with flights by timetable", "public domain");
    rows(&AIRPORTS)
}
/// Airports that a name fits: a code, a nickname, a name, or a town, the large ones first.
fn fits(cx: &mut Cx, t: &str) -> Vec<Row> {
    let all = table(cx);
    let t = t.trim();
    let t = t.strip_suffix(" airport").unwrap_or(t);
    let p = plain(t);
    if let Some(r) = all.clone().find(|r| Some(r[0]) == nick(&p) || r[0].eq_ignore_ascii_case(t) || r[1].eq_ignore_ascii_case(t)) { return vec![r] }
    // The name of the airport carries the town if that is all that was said: "london"
    let mut v: Vec<Row> = all.clone().filter(|r| town_is(r, &p) || SERVES.contains(&(r[0], p.as_str()))).collect();
    let lands: Vec<&str> = v.iter().map(|r| r[4]).collect();
    // "London Luton Airport" is in Luton and serves London
    v.extend(all.filter(|r| format!(" {} ", plain(r[2])).contains(&format!(" {p} ")) && (lands.is_empty() || lands.contains(&r[4]) && plain(r[2]).starts_with(&p)) && !(town_is(r, &p) || SERVES.contains(&(r[0], p.as_str())))));
    v.sort_by_key(|r| r[8]);
    v
}
/// "san francisco", "london uk", "portland maine" with what stands behind the town.
fn town_is(r: &Row, p: &str) -> bool {
    let t = plain(r[3]);
    let t = match t.as_str() { "washington" => "washington dc", _ => t.as_str() };
    p == t || p.strip_prefix(t).and_then(|x| x.strip_prefix(' ')).is_some_and(|x| land(r[4]).is_some_and(|l| plain(l.0) == x) || x == "city") || t == "washington dc" && p == "washington"
}
fn one(cx: &mut Cx, e: &Expr) -> R<Row> {
    let v = fits(cx, arg(e));
    match v.first() {
        None => cx.refuse(No::Input, say!("There is no airport {name} with flights by timetable in the table here", name = arg(e).trim_end_matches(" airport"))),
        Some(r) => {
            if v.len() > 1 { cx.note(say!("{name} ({code}) is taken. There are also {more}", name = r[2], code = r[0], more = v[1..].iter().take(6).map(|r| format!("{} ({})", r[2], r[0])).collect::<Vec<_>>().join(", "))) }
            Ok(*r)
        }
    }
}
fn place(r: &Row) -> String {
    let l = land(r[4]).map_or(r[4], |l| l.0);
    if r[3].is_empty() || r[3] == l { l.into() } else { format!("{}, {l}", r[3]) }
}
fn spot(r: &Row) -> Expr {
    Expr::list(vec![number(r[5]), number(r[6])])
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let r = one(cx, &a[0])?;
    let mut v = vec![rule("name", Expr::str(r[2])), rule("code", Expr::str(r[0]))];
    if r[1].len() == 4 { v.push(rule("code of pilots (ICAO)", Expr::str(r[1]))) }
    v.push(rule("place", Expr::str(place(&r))));
    if let Ok(f) = r[7].parse::<f64>() { v.push(rule("height above the sea", quantity(Expr::from((f * 0.3048).round() as i64), "m"))) }
    v.push(rule("position", Expr::call("GeoPosition", vec![spot(&r)])));
    done(Expr::list(v))
}
pub fn height(cx: &mut Cx, a: &[Expr]) -> R {
    let r = one(cx, &a[0])?;
    let Ok(f) = r[7].parse::<f64>() else { return cx.refuse(No::Unsupported, say!("The table here has no height for {name}", name = r[2])) };
    cx.note(say!("{name}, {n} feet above the sea", name = r[2], n = number(r[7])));
    done(quantity(Expr::from((f * 0.3048).round() as i64), "m"))
}
pub fn country_of(cx: &mut Cx, a: &[Expr]) -> R {
    let r = one(cx, &a[0])?;
    cx.note(say!("{name} in {place}", name = r[2], place = place(&r)));
    text(land(r[4]).map_or(r[4], |l| l.0))
}
pub fn codes(cx: &mut Cx, a: &[Expr]) -> R {
    let v = fits(cx, arg(&a[0]));
    let Some(r) = v.first() else { return cx.refuse(No::Input, say!("There is no airport {name} with flights by timetable in the table here. Perhaps a larger town near it has one", name = arg(&a[0]).trim_end_matches(" airport"))) };
    if v.len() == 1 { cx.note(say!("{name} in {place}", name = r[2], place = place(r))); return text(r[0]) }
    let other = v.iter().any(|x| x[4] != r[4]);
    if other { cx.note("Towns of this name in different countries") }
    done(Expr::list(v.iter().take(12).map(|r| rule(if other { format!("{} ({})", r[2], place(r)) } else { r[2].into() }, Expr::str(r[0]))).collect()))
}
pub fn inside(cx: &mut Cx, a: &[Expr]) -> R {
    let t = arg(&a[0]);
    let of = country(cx, t)?;
    let all = table(cx);
    let mut v: Vec<Row> = match &of { Some((c, _)) => all.filter(|r| r[4] == c).collect(), None => vec![] };
    if v.is_empty() || t.eq_ignore_ascii_case("singapore") { let w = fits(cx, t); if !w.is_empty() { v = w } }
    if v.is_empty() { return cx.refuse(No::Input, say!("There is no airport in {t} with flights by timetable in the table here", t)) }
    v.sort_by_key(|r| (r[8], r[3]));
    let (n, large) = (v.len(), v.iter().filter(|r| r[8] == "0").count());
    // A country with many is shown by its large ones
    if large > 1 && n > 12 { v.truncate(large.min(60)); }
    v.truncate(60);
    if v.len() < n { cx.note(say!("The {k} large ones first by their towns, of {n} with flights by timetable", k = v.len(), n)); cx.incomplete() } else { cx.note(say!("Airports with flights by timetable: {n}", n)) }
    done(Expr::list(v.iter().map(|r| rule(r[0], Expr::str(if r[3].is_empty() || r[2].contains(r[3]) { r[2].into() } else { format!("{}, {}", r[2], r[3]) }))).collect()))
}
pub fn distance(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (one(cx, &a[0])?, one(cx, &a[1])?);
    if p[0] == q[0] { return cx.refuse(No::Input, "These are the same airport") }
    let v = cx.value(&Expr::call("GeoDistance", vec![spot(&p), spot(&q)]))?;
    let Some(km) = v.args_of("Quantity").and_then(|q| q[0].as_rat()).map(|r| r.to_f64()) else { return cx.refuse(No::Unsupported, "The distance could not be worked out") };
    cx.note(say!("From {a} to {b} as the crow flies", a = p[2], b = q[2]));
    cx.note(say!("That is {n} nautical miles. A plane flies about 850 km in an hour and needs half an hour more to climb and land: about {h} hours", n = Expr::from((km / 1.852).round() as i64), h = Expr::frac(((km / 850.0 + 0.5) * 10.0).round() as i64, 10)));
    done(quantity(Expr::from(km.round() as i64), "km"))
}
/// The time is worked out where flights between towns are.
pub fn time(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (one(cx, &a[0])?, one(cx, &a[1])?);
    if p[0] == q[0] { return cx.refuse(No::Input, "These are the same airport") }
    cx.note(say!("From {a} to {b}", a = p[2], b = q[2]));
    Ok(Out::Done(cx.value(&Expr::call("FlightTime", vec![spot(&p), spot(&q)]))?))
}
/// A town or a country, for the lists of airports.
pub fn read_place(t: &str) -> Option<Expr> {
    let p = plain(t);
    let bad = ["what", "which", "where", "my", "me", "all", "code", "codes", "airport", "airports", "world", "a", "an", "it", "there", "near", "iata", "from"];
    (p.len() > 1 && !known(t.trim()) && p.split(' ').count() < 6 && !p.split(' ').any(|w| bad.contains(&w)) && p.chars().all(|c| c.is_alphabetic() || c == ' ')).then(|| Expr::str(t.trim()))
}
pub fn is_town(e: &Expr) -> bool { is_place(e) && !is(e) }
/// A town where only a flight can be meant; three capitals are the code of an airport.
pub fn read_town(t: &str) -> Option<Expr> { read_place(t).filter(|_| !code(t.trim())) }
pub fn is_place(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.chars().any(char::is_alphabetic))
}
