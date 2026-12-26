//! States, provinces, cantons and so on.
use crate::base::*;
use quod_area::draw::Picture;
use quod_area::unit::{exact, quantity};
use quod_area::{pack, say, Cx, No, Pack, R};
use quod_expr::Expr;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Land { pub code: &'static str, pub name: &'static str, pub word: &'static str }
pub struct Region { pub name: &'static str, pub also: Vec<&'static str>, pub abbr: &'static str, sort: &'static str, pub land: usize, sure: bool }
/// Names only; the figures are in a pack in the same order.
fn table() -> &'static (Vec<Land>, Vec<Region>) {
    static ALL: OnceLock<(Vec<Land>, Vec<Region>)> = OnceLock::new();
    ALL.get_or_init(|| {
        let (mut lands, mut v) = (vec![], vec![]);
        for l in include_str!("regions.names").lines() {
            if let Some([code, name, word]) = l.strip_prefix('=').map(|l| l.split('|').collect::<Vec<_>>()).as_deref() { lands.push(Land { code, name, word }); continue }
            let mut w = l.split('|');
            let head = w.next().unwrap_or("");
            let (name, sort) = head.trim_start_matches('!').split_once('~').unwrap_or((head.trim_start_matches('!'), ""));
            let (abbr, also): (Vec<&str>, Vec<&str>) = w.partition(|x| x.starts_with('#'));
            v.push(Region { name, also, abbr: abbr.first().map_or("", |a| &a[1..]), sort, land: lands.len() - 1, sure: !head.starts_with('!') });
        }
        (lands, v)
    })
}
pub fn all() -> &'static [Region] { &table().1 }
fn lands() -> &'static [Land] { &table().0 }
impl Region {
    pub fn country(&self) -> &'static Land { &lands()[self.land] }
    fn word(&self) -> &'static str { if self.sort.is_empty() { self.country().word } else { self.sort } }
    fn full(&self) -> String { format!("{}, {}", self.name, self.country().name) }
}
fn plural(w: &str) -> String {
    match w.strip_suffix('y') { Some(r) => format!("{r}ies"), None => format!("{w}s") }
}

// ---------- what is typed ----------

/// Every name, and whether it means the region also when nothing else is said.
fn index() -> &'static HashMap<String, Vec<(usize, bool)>> {
    static BY: OnceLock<HashMap<String, Vec<(usize, bool)>>> = OnceLock::new();
    BY.get_or_init(|| {
        let mut m: HashMap<String, Vec<(usize, bool)>> = HashMap::new();
        for (k, r) in all().iter().enumerate() {
            m.entry(plain(r.name)).or_default().push((k, r.sure));
            for a in &r.also { m.entry(plain(a)).or_default().push((k, !a.starts_with('!'))) }
        }
        m
    })
}
const WORDS: &[&str] = &["state", "province", "region", "county", "canton", "prefecture", "voivodeship", "governorate", "territory", "autonomous community", "district", "federal state", "federal district", "union territory", "country"];
/// A region by its name; `asked` where the question says that a region is meant, so that Georgia is the state.
pub fn find(t: &str, asked: bool) -> Option<usize> {
    let up = t.trim();
    // Two capitals: "TX". Small ones are words: "in", "or", "me", "hi"
    if up.len() == 2 && up.chars().all(|c| c.is_ascii_uppercase()) { return all().iter().position(|r| r.abbr == up).filter(|k| asked || !matches!(all()[*k].abbr, "IN" | "OR" | "ME" | "HI" | "OK" | "PA" | "MA" | "ID" | "OH" | "AL" | "DE" | "CA" | "CO" | "LA" | "AR" | "MD" | "MT" | "SC" | "PI" | "NE" | "ND" | "MO" | "IL" | "GA" | "MN")) }
    let t = plain(t);
    let one = |t: &str, asked: bool| index().get(t).and_then(|v| v.iter().find(|x| x.1).or(v.first().filter(|_| asked))).map(|x| x.0);
    if let Some(k) = one(&t, asked) { return Some(k) }
    // "texas state", "state of georgia", "province of limburg"
    let bare = WORDS.iter().find_map(|w| { let w = plain(w); t.strip_prefix(&format!("{w} of ")).map(|r| r.trim_start_matches("the ").to_string()).or(t.strip_suffix(&format!(" {w}")).map(String::from)) });
    if let Some(k) = bare.and_then(|b| one(&b, true)) { return Some(k) }
    // "texas united states", "limburg netherlands", "georgia usa"
    lands().iter().enumerate().find_map(|(l, land)| {
        let also: &[&str] = match land.code { "US" => &["usa", "us", "america"], "GB" => &["uk"], "CZ" => &["czechia"], _ => &[] };
        let r = std::iter::once(plain(land.name)).chain(also.iter().map(|a| a.to_string())).find_map(|n| t.strip_suffix(&format!(" {n}")).map(String::from))?;
        let r = r.trim_end_matches(" in").to_string();
        index().get(&r)?.iter().map(|x| x.0).find(|k| all()[*k].land == l)
    })
}
fn given(e: &Expr) -> Option<usize> {
    e.as_str().and_then(|t| find(t, true))
}
pub fn is_region(e: &Expr) -> bool { given(e).is_some() }
/// A name that is a state and also a town or a country is one here only with a word that says so: "new york state".
pub fn read_region(t: &str) -> Option<Expr> { read_card(t).filter(|_| t.len() > 1) }
/// Where only a state can be meant, because towns have no capital and no neighbours. Georgia and Niger are countries first.
pub fn read_named(t: &str) -> Option<Expr> {
    find(t, true).filter(|_| t.len() > 1 && !matches!(plain(t).as_str(), "georgia" | "niger")).map(|k| Expr::str(all()[k].full()))
}
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    all().iter().for_each(|r| { f(r.name); r.also.iter().for_each(|a| f(a)) })
}
pub fn read_alone(t: &str) -> Option<Expr> { read_card(t).map(|r| Expr::call("RegionCard", vec![r])) }
pub fn read_card(t: &str) -> Option<Expr> {
    find(t, false).map(|k| Expr::str(all()[k].full()))
}
pub fn is_state(e: &Expr) -> bool { given(e).is_some_and(|k| all()[k].country().code == "US") }
/// Only a state of the United States: "georgia" is one here, and so is "TX".
pub fn read_state(t: &str) -> Option<Expr> {
    find(t, true).or_else(|| find(&format!("{t} usa"), true)).filter(|k| all()[*k].country().code == "US").map(|k| Expr::str(all()[k].full()))
}
pub fn state(e: &Expr) -> Option<&'static Region> {
    given(e).map(|k| &all()[k]).filter(|r| r.country().code == "US")
}
const FOLK: &[(&str, &str)] = &[("us", "US"), ("usa", "US"), ("u s", "US"), ("u s a", "US"), ("america", "US"), ("united states of america", "US"), ("american", "US"), ("canadian", "CA"), ("australian", "AU"), ("uk", "GB"), ("great britain", "GB"), ("british", "GB"), ("german", "DE"), ("austrian", "AT"), ("swiss", "CH"), ("french", "FR"), ("italian", "IT"), ("spanish", "ES"), ("dutch", "NL"), ("holland", "NL"), ("polish", "PL"), ("czechia", "CZ"), ("czech", "CZ"), ("swedish", "SE"), ("finnish", "FI"), ("hungarian", "HU"), ("romanian", "RO"), ("bulgarian", "BG"), ("turkish", "TR"), ("indian", "IN"), ("chinese", "CN"), ("japanese", "JP"), ("south korean", "KR"), ("korean", "KR"), ("korea", "KR"), ("indonesian", "ID"), ("vietnamese", "VN"), ("brazilian", "BR"), ("mexican", "MX"), ("argentine", "AR"), ("argentinian", "AR"), ("south african", "ZA"), ("nigerian", "NG"), ("egyptian", "EG"), ("iranian", "IR"), ("turkiye", "TR")];
fn land_of(t: &str) -> Option<usize> {
    let t = plain(t);
    let code = FOLK.iter().find(|f| f.0 == t).map(|f| f.1);
    lands().iter().position(|l| Some(l.code) == code || plain(l.name) == t)
}
pub fn is_land(e: &Expr) -> bool { e.as_str().is_some_and(|t| land_of(t).is_some()) }
pub fn read_land(t: &str) -> Option<Expr> { land_of(t).map(|k| Expr::str(lands()[k].name)) }

// ---------- figures ----------

static FIGURES: Pack = pack!("regions.txt");
static SHAPES: Pack = pack!("shapes.txt");
/// Capital, people, year, km², day of joining, largest town, km² of land, neighbours.
fn row(k: usize) -> [&'static str; 11] {
    rows(&FIGURES).nth(k).unwrap_or([""; 11])
}
fn one(cx: &mut Cx, e: &Expr) -> R<(usize, &'static Region, [&'static str; 11])> {
    let Some(k) = given(e) else { return cx.refuse(No::Input, say!("There is no state, province or region of the name {e} in the table here", e)) };
    let r = &all()[k];
    let same: Vec<&str> = index().get(&plain(r.name)).map_or(vec![], |v| v.iter().filter(|x| x.0 != k).map(|x| all()[x.0].country().name).collect());
    if !same.is_empty() { cx.note(say!("{name} in {land} is meant. There is one in {other} too", name = r.name, land = the(r.country().name), other = same.join(", "))) }
    cited(cx, r.country().code == "US");
    Ok((k, r, row(k)))
}
fn cited(cx: &mut Cx, us: bool) {
    if us { source(cx, "US Census Bureau", "population estimates of July 2025 and Gazetteer of 2025", "public domain") }
    source(cx, "Wikidata", "states, provinces and regions of countries", "CC0 1.0");
}
fn none(cx: &mut Cx, what: &'static str, r: &Region) -> R {
    cx.refuse(No::Unsupported, say!("There is no {what} of {name} here", what, name = r.name))
}
pub fn capital(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, r, f) = one(cx, &a[0])?;
    match (r.name, r.country().code) {
        ("District of Columbia", _) => return cx.refuse(No::Undefined, "The District of Columbia is no state and has no capital: it is itself Washington, the capital of the United States"),
        ("Castile and León", _) => return cx.refuse(No::Undefined, "No law names a capital of Castile and León. Its government and parliament are in Valladolid"),
        ("North Holland", _) => cx.note("Haarlem, and not Amsterdam, which is the capital of the country"),
        ("Chandigarh", _) => {}
        _ => {}
    }
    if f[0].is_empty() { return cx.refuse(No::Undefined, say!("{name} has no capital here: it is a city itself", name = r.name)) }
    if f[0].contains('|') { cx.note("Two towns share this") }
    text(f[0].replace('|', " and "))
}
fn year(cx: &mut Cx, r: &Region, f: &[&str; 11]) {
    if r.country().code == "US" { cx.note("Estimate for 1 July 2025") } else { cx.note(say!("Count or estimate of {year}", year = f[2])) }
}
pub fn population(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, r, f) = one(cx, &a[0])?;
    if f[1].is_empty() { return none(cx, "population", r) }
    year(cx, r, &f);
    done(number(f[1]))
}
pub fn area(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, r, f) = one(cx, &a[0])?;
    if f[3].is_empty() { return none(cx, "area", r) }
    if !f[6].is_empty() { cx.note(say!("With its lakes, rivers and coastal waters. The land alone is {land}", land = sized(f[6], "km^2"))) }
    // The Census Bureau has moved the border in the Gulf farther out since the older lists were made
    if r.name == "Florida" { cx.note("By the Gazetteer of 2025, with the sea up to the border of the state. Older lists have 170,312 km², or 65,758 square miles") }
    done(sized(f[3], "km^2"))
}
pub fn density(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, r, f) = one(cx, &a[0])?;
    let ground = if f[6].is_empty() { f[3] } else { f[6] };
    let (Some(n), Some(k)) = (exact(f[1]), exact(ground)) else { return none(cx, "population or area", r) };
    year(cx, r, &f);
    if !f[6].is_empty() { cx.note("Divided by the land without the water") }
    let d = n.as_rat().zip(k.as_rat()).map_or(0.0, |(n, k)| n.to_f64() / k.to_f64());
    done(quantity(Expr::frac((d * 10.0).round() as i64, 10), "1/km^2"))
}
pub fn country_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, r, _) = one(cx, &a[0])?;
    cx.note(say!("{name} is {a} {word}", name = r.name, a = if r.word().starts_with(['a', 'e', 'i', 'o']) { "an" } else { "a" }, word = r.word()));
    text(r.country().name)
}
const DRAWN: [&str; 5] = ["US", "CA", "AU", "BR", "ZA"];
pub fn neighbours(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, r, f) = one(cx, &a[0])?;
    if !DRAWN.contains(&r.country().code) { return cx.refuse(No::Unsupported, say!("The borders inside {land} are not here yet. They are for the United States, Canada, Australia, Brazil and South Africa", land = the(r.country().name))) }
    source(cx, "Natural Earth", "outlines of states and provinces, 1:50 million", "public domain");
    if f[7].is_empty() { cx.note(say!("{name} has no border on land with another {word}", name = r.name, word = r.country().word)) } else { cx.note(say!("Inside {land}, on land", land = the(r.country().name))) }
    match r.name { "Michigan" => cx.note("In the lakes it meets Illinois and Minnesota too"), "Arizona" | "Colorado" => cx.note("Arizona and Colorado meet in one point only, the Four Corners"), "New Mexico" | "Utah" => cx.note("New Mexico and Utah meet in one point only, the Four Corners"), "New York" => cx.note("In the sea it meets Rhode Island too"), _ => {} }
    done(texts(f[7].split(' ').filter_map(|k| Some(all()[k.parse::<usize>().ok()?].name))))
}
pub fn touch(cx: &mut Cx, a: &[Expr]) -> R {
    let ((p, r, f), (q, s, _)) = (one(cx, &a[0])?, one(cx, &a[1])?);
    if p == q { return cx.refuse(No::Input, "These are two names of one state") }
    if [r, s].iter().any(|r| !DRAWN.contains(&r.country().code)) { return cx.refuse(No::Unsupported, "The borders of these regions are not here yet. They are for the United States, Canada, Australia, Brazil and South Africa") }
    if r.land != s.land { return cx.refuse(No::Unsupported, "Borders are known here only between the states of one country") }
    source(cx, "Natural Earth", "outlines of states and provinces, 1:50 million", "public domain");
    cx.note("On land. A border in a lake or in one point only does not count");
    done(Expr::bool(f[7].split(' ').any(|k| k.parse() == Ok(q))))
}
pub fn card(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, r, f) = one(cx, &a[0])?;
    let mut v = vec![rule("name", Expr::str(r.name)), rule("what", Expr::str(format!("{} of {}", r.word(), the(r.country().name))))];
    if !r.abbr.is_empty() { v.push(rule("short", Expr::str(r.abbr))) }
    if !f[0].is_empty() { v.push(rule("capital", Expr::str(f[0].replace('|', " and ")))) }
    if let Some((t, n)) = f[5].split_once('=') { v.push(rule("largest town", Expr::str(t))); let _ = n; }
    if !f[1].is_empty() { year(cx, r, &f); v.push(rule("population", number(f[1]))) }
    if !f[3].is_empty() { v.push(rule("area", sized(f[3], "km^2"))) }
    if !f[4].is_empty() { v.push(rule("joined the United States", Expr::str(date(f[4])))) }
    done(Expr::list(v))
}
pub fn short(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, r, _) = one(cx, &a[0])?;
    text(r.abbr)
}
pub fn joined(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, r, f) = one(cx, &a[0])?;
    if f[4].is_empty() { return cx.refuse(No::Undefined, "The District of Columbia is no state. It was founded in 1790 as the seat of the government") }
    let before = rows(&FIGURES).take(51).enumerate().filter(|(j, x)| *j != k && !x[4].is_empty() && x[4] < f[4]).count();
    cx.note(match r.name {
        "Delaware" | "Pennsylvania" | "New Jersey" | "Georgia" | "Connecticut" | "Massachusetts" | "Maryland" | "South Carolina" | "New Hampshire" | "Virginia" | "New York" | "North Carolina" | "Rhode Island" => say!("One of the first thirteen states: the day on which it accepted the constitution, as number {n}", n = before + 1),
        "North Dakota" | "South Dakota" => say!("Both Dakotas joined on this day as numbers 39 and 40, and nobody noted which was first"),
        _ => say!("As state number {n}", n = before + 1),
    });
    text(date(f[4]))
}

// ---------- lists ----------

fn inside(cx: &mut Cx, e: &Expr) -> R<(&'static Land, Vec<(usize, &'static Region)>)> {
    let Some(l) = e.as_str().and_then(land_of) else { return cx.refuse(No::Input, say!("The states and regions of {e} are not here yet", e)) };
    Ok((&lands()[l], all().iter().enumerate().filter(|x| x.1.land == l).collect()))
}
/// "50 states and 1 federal district"
fn parts(l: &Land, v: &[(usize, &Region)]) -> Vec<(&'static str, i64)> {
    let mut n: Vec<(&'static str, i64)> = vec![(lands().iter().find(|x| x.code == l.code).map_or("", |x| x.word), 0)];
    for (_, r) in v { match n.iter_mut().find(|x| x.0 == r.word()) { Some(x) => x.1 += 1, None => n.push((r.word(), 1)) } }
    n
}
fn told(cx: &mut Cx, l: &Land, v: &[(usize, &Region)]) {
    let n = parts(l, v);
    let t: Vec<String> = n.iter().map(|(w, n)| format!("{n} {}", if *n == 1 { w.to_string() } else { plural(w) })).collect();
    cx.note(say!("{land} has {parts}", land = { let t = the(l.name); t[..1].to_uppercase() + &t[1..] }, parts = t.join(" and ")));
}
pub fn list(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, v) = inside(cx, &a[0])?;
    cited(cx, false);
    told(cx, l, &v);
    // The District of Columbia stands in the table and is no state
    done(texts(v.iter().filter(|x| l.code != "US" || x.1.sort.is_empty()).map(|x| x.1.name)))
}
pub fn how_many(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, v) = inside(cx, &a[0])?;
    cited(cx, false);
    told(cx, l, &v);
    done(Expr::from(parts(l, &v)[0].1))
}
pub fn is_capital(cx: &mut Cx, a: &[Expr]) -> R {
    let ((_, r, f), t) = (one(cx, &a[1])?, arg(&a[0]));
    if f[0].is_empty() || r.name == "Castile and León" { return cx.refuse(No::Undefined, say!("There is no capital of {name} in the table here", name = r.name)) }
    let short = |t: &str| plain(t).replace("saint ", "st ");
    if f[0].split('|').any(|c| short(c) == short(t)) { return done(Expr::bool(true)) }
    // Elsewhere the name can be the same town in another language
    if r.country().code != "US" { return cx.refuse(No::Unsupported, say!("The table here has {c} as the capital of {name}. Whether {t} is another name of it cannot be said here", c = f[0].replace('|', " and "), name = r.name, t)) }
    cx.note(say!("The capital of {name} is {c}", name = r.name, c = f[0]));
    done(Expr::bool(false))
}
pub fn capitals(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, v) = inside(cx, &a[0])?;
    cited(cx, false);
    let f: Vec<_> = rows(&FIGURES).collect();
    done(Expr::list(v.iter().filter(|x| !f[x.0][0].is_empty() && x.1.name != "District of Columbia").map(|x| rule(x.1.name, Expr::str(f[x.0][0].replace('|', " and ")))).collect()))
}
/// "largest state in the us", "3 smallest cantons of switzerland", "most populated us states"
pub fn read_top(t: &str) -> Option<Expr> {
    let w = asked(t);
    if w.len() < 2 || w.len() > 14 { return None }
    let (mut n, mut from, mut by, mut down, mut land, mut one, mut word) = (None, 1, None, false, None, false, false);
    let mut k = 0;
    while k < w.len() {
        let x = w[k].as_str();
        k += 1;
        match x {
            "largest" | "biggest" | "highest" => by = by.or(Some("area")),
            "smallest" | "lowest" => { by = by.or(Some("area")); down = true }
            "most" | "least" if w.get(k).is_some_and(|x| matches!(x.as_str(), "populous" | "populated" | "people" | "inhabitants")) => { by = Some("population"); down = x == "least"; k += 1 }
            "by" | "area" | "size" | "with" | "the" | "is" | "are" | "in" | "of" | "has" | "have" => {}
            "population" | "inhabitants" | "people" => by = Some("population"),
            _ => {
                if let Some(m) = many(x) { match m { Many::Nth(i) => { from = i; one = true } Many::Count(i) => n = Some(i) } continue }
                let s = match x.strip_suffix("ies") { Some(r) => format!("{r}y"), None => x.trim_end_matches('s').to_string() };
                if WORDS.contains(&s.as_str()) && s != "country" { word = true; one |= s == x; continue }
                // The rest up to a "by" or a known word is the country
                let end = (k..=w.len()).rev().find(|e| land_of(&w[k - 1..*e].join(" ")).is_some())?;
                land = land_of(&w[k - 1..end].join(" "));
                k = end;
            }
        }
    }
    if !word { return None }
    let land = land.unwrap_or(0);
    Some(Expr::call("TopRegions", vec![Expr::str(lands()[land].name), Expr::str(by?), Expr::from(n.unwrap_or(if one { 1 } else { 10 })), Expr::from(from), Expr::str(if down { "smallest" } else { "largest" })]))
}
pub fn is_top(e: &Expr) -> bool {
    // As it is asked, and as it is answered
    let row = |r: &Expr| r.args_of("Rule").is_some_and(|r| (r[1].as_i64().is_some() || r[1].args_of("Quantity").is_some()) && r[0].as_str().is_some_and(|n| all().iter().any(|x| x.name == n)));
    e.args_of("TopRegions").is_some_and(|a| a.len() == 5) || e.is_list() && !e.is_empty() && e.args().iter().all(row)
}
pub fn said_top(e: &Expr) -> String {
    let Some(a) = e.args_of("TopRegions") else { return e.to_string() };
    let n = |k: usize| a.get(k).and_then(Expr::as_i64).unwrap_or(1);
    let t = |k: usize| a.get(k).map_or("", arg);
    let word = if t(1) == "area" { t(4) } else if t(4) == "smallest" { "least populated" } else { "most populated" };
    let l = land_of(t(0)).map_or("region", |k| lands()[k].word);
    let nth = if n(3) > 1 { format!("number {} of the ", n(3)) } else { "the ".into() };
    format!("{nth}{}{word} {} of {}", if n(2) > 1 { format!("{} ", n(2)) } else { String::new() }, if n(2) > 1 || n(3) > 1 { plural(l) } else { l.into() }, the(t(0)))
}
pub fn is_by(e: &Expr) -> bool { matches!(e.as_str(), Some("area" | "population")) }
pub fn is_end(e: &Expr) -> bool { matches!(e.as_str(), Some("largest" | "smallest")) }
pub fn top(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, v) = inside(cx, &a[0])?;
    let (n, from) = (count(cx, &a[2], 100)?, count(cx, &a[3], 100)?);
    let (c, unit) = if arg(&a[1]) == "area" { (3, "km^2") } else { (1, "") };
    let f: Vec<_> = rows(&FIGURES).collect();
    let mut w: Vec<(&Region, &str)> = v.iter().filter(|x| x.1.name != "District of Columbia").map(|x| (x.1, f[x.0][c])).collect();
    let bare: Vec<&str> = w.iter().filter(|x| x.1.is_empty()).map(|x| x.0.name).collect();
    if bare.len() * 3 > w.len() { return cx.refuse(No::Unsupported, say!("The areas of the regions of {land} are not here", land = the(l.name))) }
    if !bare.is_empty() { cx.note(say!("There is no figure here for {names}, so the list goes without", names = bare.join(", "))) }
    w.retain(|x| !x.1.is_empty());
    let size = |x: &(&Region, &str)| x.1.parse::<i64>().unwrap_or(0);
    w.sort_by_key(|x| if arg(&a[4]) == "smallest" { size(x) } else { -size(x) });
    if from > w.len() { return cx.refuse(No::Input, say!("There are only {n} of them", n = w.len())) }
    cited(cx, l.code == "US");
    if l.code == "US" { cx.note(if c == 3 { "By the whole area with the water. The District of Columbia is no state and is left out" } else { "Estimates for 1 July 2025. The District of Columbia is no state and is left out" }) } else if c == 1 { let mut y: Vec<&str> = v.iter().map(|x| f[x.0][2]).filter(|y| !y.is_empty()).collect();
        y.sort();
        if let Some((a, b)) = y.first().zip(y.last()) { cx.note(if a == b { say!("Counts or estimates of {year}", year = *a) } else { say!("Counts or estimates of different years, from {a} to {b}, so close ones can stand the wrong way round", a = *a, b = *b) }) } }
    done(Expr::list(w[from - 1..].iter().take(n).map(|(r, x)| rule(r.name, if unit.is_empty() { number(x) } else { sized(x, unit) })).collect()))
}

// ---------- the map ----------

type P = [f64; 2];
fn path(t: &str) -> Vec<P> {
    let (mut out, mut at, mut k, mut v, mut shift) = (vec![], [0i32; 2], 0, 0i32, 0);
    for b in t.bytes() {
        let b = i32::from(b) - 63;
        v |= (b & 31) << shift;
        shift += 5;
        if b < 32 {
            at[k] += if v & 1 == 1 { !(v >> 1) } else { v >> 1 };
            if k == 1 { out.push(at.map(|x| f64::from(x) / 100.0)) }
            (k, v, shift) = (1 - k, 0, 0);
        }
    }
    out
}
/// A cone that touches the Earth between the parallels, so that areas look as they are (H. C. Albers, 1805).
fn cone(code: &str, p: P) -> P {
    let (m, a, b, c) = match code { "US" => (-96.0, 29.5, 45.5, 38.0), "CA" => (-96.0, 50.0, 70.0, 60.0), "AU" => (134.0, -18.0, -36.0, -26.0), "BR" => (-54.0, -2.0, -22.0, -14.0), _ => (24.0, -24.0, -33.0, -29.0) };
    let (a, b, c) = (f64::to_radians(a), f64::to_radians(b), f64::to_radians(c));
    let n = (a.sin() + b.sin()) / 2.0;
    let k = a.cos().powi(2) + 2.0 * n * a.sin();
    let r = |lat: f64| 6371.0 * (k - 2.0 * n * lat.sin()).max(0.0).sqrt() / n;
    let t = n * (((p[0] - m + 540.0).rem_euclid(360.0)) - 180.0).to_radians();
    let r1 = r(p[1].to_radians());
    [r1 * t.sin(), r(c) - r1 * t.cos()]
}
/// Alaska and Hawaii stand below the others, Alaska smaller.
fn put(name: &str, p: P) -> P {
    match name {
        "Alaska" => { let q = cone("CA", [p[0] + 58.0, p[1]]); [q[0] * 0.38 - 1850.0, q[1] * 0.38 - 1430.0] }
        "Hawaii" => { let q = cone("US", [p[0] + 61.0, p[1] + 5.0]); [q[0] - 1050.0, q[1] + 90.0] }
        _ => cone("US", p),
    }
}
pub fn map(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, r, _) = one(cx, &a[0])?;
    let l = r.country();
    if !DRAWN.contains(&l.code) { return cx.refuse(No::Unsupported, say!("There is no map of the regions of {land} here yet. There is one for the United States, Canada, Australia, Brazil and South Africa", land = the(l.name))) }
    drawn(cx, r.land, Some(k))
}
pub fn map_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, v) = inside(cx, &a[0])?;
    if !DRAWN.contains(&l.code) { return cx.refuse(No::Unsupported, say!("There is no map of the regions of {land} here yet. There is one for the United States, Canada, Australia, Brazil and South Africa", land = the(l.name))) }
    drawn(cx, v[0].1.land, None)
}
fn drawn(cx: &mut Cx, land: usize, here: Option<usize>) -> R {
    source(cx, "Natural Earth", "outlines of states and provinces, 1:50 million", "public domain");
    let l = &lands()[land];
    let shapes: Vec<(usize, Vec<Vec<P>>)> = rows(&SHAPES).filter_map(|x| Some((x[0].parse::<usize>().ok()?, x[1]))).filter(|x| all()[x.0].land == land)
        .map(|(k, t)| (k, t.split(' ').map(|t| path(t).into_iter().map(|p| if l.code == "US" { put(all()[k].name, p) } else { cone(l.code, p) }).collect()).collect())).collect();
    cx.spend(shapes.iter().flat_map(|s| &s.1).map(|r| r.len() as u64).sum())?;
    let points = || shapes.iter().flat_map(|s| s.1.iter().flatten());
    let ends = |k: usize| points().fold([f64::MAX, f64::MIN], |[a, b], p| [a.min(p[k]), b.max(p[k])]);
    let (x, y) = (ends(0), ends(1));
    let room = (x[1] - x[0]) * 0.02;
    let mut p = Picture::new([x[0] - room, x[1] + room], [y[0] - room, y[1] + room]);
    let round = |q: &P| [q[0].round(), q[1].round()];
    for (k, rings) in &shapes {
        for r in rings.iter().filter(|r| r.len() > 3) {
            p = p.area(r.iter().map(round), if Some(*k) == here { "tint4" } else { "tint2" }).line(r.iter().map(round), "ink", 0.6);
        }
    }
    // Names from the largest region down, where there is room between those that stand already
    let mut names: Vec<(&Region, &Vec<P>)> = shapes.iter().filter(|s| here.is_none_or(|h| h == s.0)).filter_map(|(k, r)| Some((&all()[*k], r.iter().max_by(|a, b| size(a).total_cmp(&size(b)))?))).collect();
    names.sort_by(|a, b| size(b.1).total_cmp(&size(a.1)));
    let (wide, mut put): (f64, Vec<[P; 2]>) = (x[1] - x[0], vec![]);
    for (r, big) in names {
        let (at, t) = (middle(big), if here.is_none() && !r.abbr.is_empty() { r.abbr } else { r.name });
        let half = [t.chars().count() as f64 * wide * 0.011, wide * 0.017];
        let free = put.iter().all(|[q, h]| (0..2).any(|k| (q[k] - at[k]).abs() > h[k] + half[k]));
        if here.is_none() && (!free || size(big) < wide * 5.6 || at[0] - half[0] < x[0] - room || at[0] + half[0] > x[1] + room) { continue }
        put.push([at, half]);
        p = p.text(round(&at), t, "ink", 0);
    }
    if l.code == "US" { cx.note("Alaska and Hawaii are not at their places, and Alaska is drawn smaller") }
    let title = here.map_or(say!("Map of the {words} of {land}", words = plural(l.word), land = the(l.name)), |k| say!("Map of {land} with {name} marked", land = the(l.name), name = all()[k].name));
    done(p.say(title).done())
}
fn size(r: &[P]) -> f64 {
    r.windows(2).map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1]).sum::<f64>().abs() / 2.0
}
fn middle(r: &[P]) -> P {
    let c = r.windows(2).fold([0.0; 3], |c, w| { let d = w[0][0] * w[1][1] - w[1][0] * w[0][1]; [c[0] + (w[0][0] + w[1][0]) * d, c[1] + (w[0][1] + w[1][1]) * d, c[2] + d] });
    [c[0] / (3.0 * c[2]), c[1] / (3.0 * c[2])]
}
