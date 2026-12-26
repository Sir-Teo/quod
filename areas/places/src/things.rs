//! Buildings, towers, monuments, bridges, dams, tunnels, canals, ships and aircraft.
use crate::base::*;
use quod_area::{pack, say, Cx, No, Out, Pack, R};
use quod_expr::Expr;
use std::collections::HashMap;
use std::sync::OnceLock;

/// The letter of the table, one, many, the figure they are ordered by.
const SORTS: [(char, &str, &str, usize); 13] = [('b', "building", "buildings", 1), ('t', "tower", "towers", 1), ('k', "mast", "masts", 1), ('m', "monument", "monuments", 1), ('s', "statue", "statues", 1), ('w', "Ferris wheel", "Ferris wheels", 1), ('r', "bridge", "bridges", 3), ('d', "dam", "dams", 1), ('u', "tunnel", "tunnels", 3), ('c', "canal", "canals", 3), ('y', "railway", "railways", 3), ('p', "ship", "ships", 3), ('a', "aircraft", "aircraft", 4)];
pub struct Name { sort: char, pub name: &'static str, also: Vec<&'static str> }
fn names() -> &'static [Name] {
    static ALL: OnceLock<Vec<Name>> = OnceLock::new();
    ALL.get_or_init(|| include_str!("things.names").lines().filter_map(|l| { let mut w = l[1..].split('|'); Some(Name { sort: l.chars().next()?, name: w.next()?, also: w.collect() }) }).collect())
}
fn index() -> &'static HashMap<String, usize> {
    static BY: OnceLock<HashMap<String, usize>> = OnceLock::new();
    BY.get_or_init(|| names().iter().enumerate().rev().flat_map(|(k, n)| std::iter::once(&n.name).chain(&n.also).map(move |w| (plain(w), k))).collect())
}
/// Names that mean something else when nothing says that a building, a ship or a plane is meant.
const OTHER: &[&str] = &["747", "737", "707", "727", "757", "767", "777", "787", "estonia", "parthenon", "pantheon", "sphinx", "endurance", "fram", "mayflower", "bismarck", "musashi", "yamato", "pharos", "vasa", "tirpitz", "shard", "gherkin", "jumbo", "tristar", "mriya", "aqua line", "spitfire", "blackbird", "x 1", "x 15", "q1", "manic 5", "manic 5 dam", "gerd", "beagle", "atomium", "coliseum", "moskva", "britannic", "bay bridge", "notre dame", "an 2", "b 2", "c 5", "c 17", "f 15", "f 16", "f 22", "f 35", "f 14", "b 29", "b 17", "b 52", "b52", "f16", "f22", "f35", "a300", "a330", "a340", "golden gate", "itaipu", "mahanakhon", "varso"];
pub fn find(t: &str, asked: bool) -> Option<usize> {
    let p = plain(t);
    if let Some(k) = index().get(&p) { return Some(*k).filter(|_| asked || !OTHER.contains(&p.as_str())) }
    // "the ship titanic", "titanic ship", "boeing 747 plane", "hoover dam in nevada" without its last words
    ["ship", "plane", "aircraft", "airplane", "building", "tower", "bridge", "dam", "tunnel", "statue", "liner", "skyscraper"].iter().find_map(|w| { let r = p.strip_prefix(&format!("{w} ")).or(p.strip_suffix(&format!(" {w}")))?; index().get(r).copied() })
}
fn given(e: &Expr, sorts: &str) -> Option<usize> {
    e.as_str().and_then(|t| find(t, true)).filter(|k| sorts.contains(names()[*k].sort))
}
pub const ALL: &str = "btkmswrducypa";
pub const HIGH: &str = "btkmswrda";
pub const LONG: &str = "rducypam";
pub const FLOORS: &str = "bt";
pub const FIXED: &str = "btkmswrducy";
pub const SHIPS: &str = "p";
pub const PLANES: &str = "a";
pub fn is(e: &Expr, sorts: &str) -> bool { given(e, sorts).is_some() }
pub fn read(t: &str, sorts: &str) -> Option<Expr> {
    find(t, true).filter(|k| sorts.contains(names()[*k].sort)).map(|k| Expr::str(names()[k].name))
}
/// For the index: a text without one of these is none of this kind.
pub fn every(f: &mut dyn FnMut(&str)) {
    names().iter().for_each(|n| { f(n.name); n.also.iter().for_each(|a| f(a)) })
}
pub fn read_alone(t: &str) -> Option<Expr> { find(t, false).map(|k| Expr::call("LandmarkCard", vec![Expr::str(names()[k].name)])) }
fn is_name(e: &Expr) -> bool { e.as_str().is_some_and(|t| names().iter().any(|n| n.name == t)) }

// ---------- figures ----------

static THINGS: Pack = pack!("things.txt");
/// Countries, height, height with the antenna, length, span or wingspan, floors, opened or launched or first flight,
/// first voyage or in service, sunk, a remark.
type Row = [&'static str; 11];
fn one(cx: &mut Cx, e: &Expr, sorts: &str) -> R<(&'static Name, Row)> {
    let Some(k) = given(e, sorts) else { return cx.refuse(No::Input, say!("{e} is not in the table here, which has the best-known ones only", e)) };
    source(cx, "Wikidata", "buildings, bridges, ships and aircraft; compared with Wikipedia where it was in doubt", "CC0 1.0");
    let f = rows(&THINGS).nth(k).unwrap_or([""; 11]);
    if !f[9].is_empty() { cx.note(say!("{what}", what = sentence(f[9]))) }
    Ok((&names()[k], f))
}
fn sentence(t: &str) -> String {
    t[..1].to_uppercase() + &t[1..]
}
fn figure(cx: &mut Cx, e: &Expr, sorts: &str, c: usize, what: &'static str) -> R {
    let (n, f) = one(cx, e, sorts)?;
    if f[c].is_empty() && n.sort == 'a' { return cx.refuse(No::Unsupported, say!("There is no single figure for the {what} of {name} here, because its models differ", what, name = n.name)) }
    if f[c].is_empty() { return cx.refuse(No::Unsupported, say!("There is no figure for the {what} of {name} here", what, name = n.name)) }
    if c == 1 && !f[2].is_empty() { cx.note(say!("Up to the tip of its antenna it is {x}", x = sized(f[2], "m"))) }
    if c == 1 && n.sort == 'r' { cx.note("The highest point of the bridge, which is the top of its towers as a rule, and not the height of the road above the water") }
    if c == 4 && n.sort == 'r' { cx.note("The longest part between two supports") }
    done(if c == 3 && f[c].len() > 4 && !f[c].contains('.') { quantity_km(f[c]) } else { sized(f[c], "m") })
}
/// 57090 m is said as 57.09 km.
fn quantity_km(t: &str) -> Expr {
    quod_area::unit::quantity(Expr::frac(t.parse().unwrap_or(0), 1000), "km")
}
pub fn height(cx: &mut Cx, a: &[Expr]) -> R { figure(cx, &a[0], HIGH, 1, "height") }
pub fn length(cx: &mut Cx, a: &[Expr]) -> R { figure(cx, &a[0], LONG, 3, "length") }
pub fn span(cx: &mut Cx, a: &[Expr]) -> R { figure(cx, &a[0], "r", 4, "span") }
pub fn wings(cx: &mut Cx, a: &[Expr]) -> R { figure(cx, &a[0], PLANES, 4, "wingspan") }
pub fn floors(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, f) = one(cx, &a[0], FLOORS)?;
    if f[5].is_empty() { return cx.refuse(No::Unsupported, say!("There is no number of floors of {name} here", name = n.name)) }
    cx.note("Floors above the ground. Counts differ a little by what is counted as a floor");
    done(number(f[5]))
}
pub fn opened(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, f) = one(cx, &a[0], FIXED)?;
    if f[6].is_empty() { return cx.refuse(No::Unsupported, say!("There is no single date for {name} here", name = n.name)) }
    cx.note(if f[6].len() > 4 { "The day it was opened or finished; the work on it began before" } else { "The year it was opened or finished; the work on it began before" });
    text(date(f[6]))
}
fn lands(f: &Row) -> Vec<&'static str> {
    f[0].split(' ').filter_map(|c| Some(land(c)?.0)).collect()
}
pub fn place(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, f) = one(cx, &a[0], FIXED)?;
    let v = lands(&f);
    if v.is_empty() { return cx.refuse(No::Unsupported, say!("The table here does not say where {name} is", name = n.name)) }
    if n.name == "Crimean Bridge" { cx.note("Between Russia and the Crimea, which belongs to Ukraine by international law and has been held by Russia since 2014") }
    if n.name.starts_with("Laykyun") { return text(v[0]) }
    text(v.join(" and "))
}
pub fn sunk(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, f) = one(cx, &a[0], SHIPS)?;
    if f[8].is_empty() { return cx.refuse(No::Unsupported, match n.name {
        "HMS Victory" | "Cutty Sark" | "USS Constitution" | "Fram" | "Cruiser Aurora" | "USS Missouri" | "RMS Queen Mary" | "Queen Elizabeth 2" | "USS Nautilus" => say!("{name} did not sink. It can be visited today", name = n.name),
        "Endurance" => say!("Endurance was crushed by the ice of the Weddell Sea in 1915. There is no exact day in the table here"),
        _ => say!("The table here knows of no sinking of {name}", name = n.name),
    }) }
    match n.name { "Titanic" => cx.note("In the night after it had hit an iceberg, late on 14 April"), "Vasa" => cx.note("On its first voyage, still in the harbour of Stockholm"), "Santa María" => cx.note("It ran aground off Haiti"), "Mary Rose" => cx.note("By the calendar of that time"), "Costa Concordia" => cx.note("It struck a rock, lay down at the shore and was taken away in 2014"), _ => {} }
    text(date(f[8]))
}
pub fn launched(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, f) = one(cx, &a[0], SHIPS)?;
    if !f[7].is_empty() { cx.note(say!("Its first voyage or service began: {when}", when = date(f[7]))) }
    if f[6].is_empty() { return cx.refuse(No::Unsupported, say!("There is no day on which {name} was launched here", name = n.name)) }
    text(date(f[6]))
}
pub fn voyage(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, f) = one(cx, &a[0], SHIPS)?;
    if f[7].is_empty() { return cx.refuse(No::Unsupported, say!("The table here has no day for the first voyage of {name}", name = n.name)) }
    if !f[6].is_empty() { cx.note(say!("It was launched on {when}", when = date(f[6]))) }
    text(date(f[7]))
}
pub fn flight(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, f) = one(cx, &a[0], PLANES)?;
    if f[6].is_empty() { return cx.refuse(No::Unsupported, say!("There is no first flight of {name} here", name = n.name)) }
    if !f[7].is_empty() { cx.note(say!("In service since {when}", when = date(f[7]))) }
    text(date(f[6]))
}
pub fn card(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, f) = one(cx, &a[0], ALL)?;
    let word = SORTS.iter().find(|s| s.0 == n.sort).map_or("", |s| s.1);
    let mut v = vec![rule("name", Expr::str(n.name)), rule("what", Expr::str(word))];
    let mut put = |what: &str, t: &str, e: Expr| if !t.is_empty() { v.push(rule(what, e)) };
    let l = lands(&f).join(" and ");
    put("country", &l, Expr::str(&l));
    put("height", f[1], sized(f[1], "m"));
    put("height with its antenna", f[2], sized(f[2], "m"));
    put("length", f[3], if f[3].len() > 4 && !f[3].contains('.') { quantity_km(f[3]) } else { sized(f[3], "m") });
    put(if n.sort == 'a' { "wingspan" } else { "longest span" }, f[4], sized(f[4], "m"));
    put("floors", f[5], number(f[5]));
    let when = match n.sort { 'p' => ["launched", "first voyage", "sank"], 'a' => ["first flight", "in service since", ""], _ => ["opened or finished", "", ""] };
    for (w, t) in when.into_iter().zip([f[6], f[7], f[8]]) { put(w, t, Expr::str(date(t))) }
    done(Expr::list(v))
}

/// The list of a card, and not that of a state, which begins in the same way.
pub fn is_card(e: &Expr) -> bool {
    is_told(e, "LandmarkCard", &["what"]) && (!e.is_list() || e.args()[1].args_of("Rule").is_some_and(|r| r[1].as_str().is_some_and(|t| SORTS.iter().any(|s| s.1 == t))))
}

// ---------- the tallest and the longest ----------

const PARTS: [&str; 7] = ["the world", "Africa", "Asia", "Europe", "North America", "South America", "Oceania"];
/// Countries whose tallest building is surely in the table. For others the list would be a guess.
const SURE: &[(&str, &str)] = &[("US", "usa|united states|us|america|u s|united states of america"), ("CN", "china"), ("AE", "united arab emirates|uae|dubai"), ("MY", "malaysia"), ("SA", "saudi arabia"), ("KR", "south korea|korea"), ("TW", "taiwan"), ("RU", "russia"), ("VN", "vietnam"), ("KW", "kuwait"), ("EG", "egypt"), ("AU", "australia"), ("JP", "japan"), ("GB", "united kingdom|uk|great britain|britain|england"), ("PL", "poland"), ("CL", "chile"), ("DE", "germany"), ("ES", "spain")];
fn part(t: &str) -> Option<&'static str> {
    let t = plain(t);
    if matches!(t.as_str(), "world" | "earth" | "whole world" | "all") { return Some(PARTS[0]) }
    PARTS.iter().find(|p| plain(p) == t).copied().or_else(|| SURE.iter().find(|s| s.0.to_lowercase() == t && s.0 != "US" || s.1.split('|').any(|w| w == t)).and_then(|s| Some(land(s.0)?.0)))
}
/// The same without the pack, for the moment when a question is read.
fn part_said(t: &str) -> Option<String> {
    let t = plain(t);
    if matches!(t.as_str(), "world" | "earth" | "whole world") { return Some(PARTS[0].into()) }
    if let Some(p) = PARTS.iter().find(|p| plain(p) == t) { return Some(p.to_string()) }
    // Any other place is passed on, so that the answer can say what is missing
    (t.split(' ').count() < 5 && t.chars().all(|c| c.is_alphabetic() || c == ' ')).then_some(t)
}
pub fn read_top(t: &str) -> Option<Expr> {
    let w = asked(t);
    if w.len() < 2 || w.len() > 14 { return None }
    let (mut n, mut from, mut by, mut sort, mut place, mut one) = (None, 1, "", None, PARTS[0].to_string(), false);
    let mut k = 0;
    while k < w.len() {
        let x = w[k].as_str();
        k += 1;
        match x {
            "tallest" | "highest" | "biggest" | "largest" => by = "height",
            "longest" => by = "length",
            "suspension" if w.get(k).is_some_and(|x| x.starts_with("bridge")) => by = "span",
            "suspension" | "tall" | "ever" | "built" | "is" | "are" | "ferris" | "s" | "road" | "railway" | "rail" | "in" | "of" | "on" | "the" if !matches!(x, "in" | "of" | "on") => { if matches!(x, "road" | "railway" | "rail") { return None } }
            "in" | "of" | "on" => {
                let mut end = w.len();
                while end > k && matches!(w[end - 1].as_str(), "by" | "height" | "length" | "is" | "are" | "what" | "right" | "now" | "today") { end -= 1 }
                place = part_said(&w[k..end].join(" "))?;
                break;
            }
            "world" | "worlds" | "today" | "currently" => {}
            "european" | "asian" | "african" | "american" => place = match x { "european" => "Europe", "asian" => "Asia", "african" => "Africa", _ => "united states" }.into(),
            _ => {
                if let Some(m) = many(x) { match m { Many::Nth(i) => { from = i; one = true } Many::Count(i) => n = Some(i) } continue }
                let x = if x.starts_with("skyscraper") { x.replace("skyscraper", "building") } else if x == "structure" { "building".into() } else { x.to_string() };
                let s = SORTS.iter().find(|s| s.1.to_lowercase().split(' ').next_back() == Some(&x) || s.2.to_lowercase().split(' ').next_back() == Some(&x))?;
                if sort.replace(s).is_some() || "pay".contains(s.0) { return None }
                one |= s.1.ends_with(&x) ;
            }
        }
    }
    let s = sort?;
    if by.is_empty() { return None }
    // The largest bridge or tunnel is the longest one; "longest building" is not in the table
    let by = match (s.3, by) { (3, "height") if !w.iter().any(|x| x == "highest" || x == "tallest") => "length", (1, "length") | (3, "height") => return None, _ => by };
    Some(Expr::call("TopThings", vec![Expr::str(s.1), Expr::str(place), Expr::from(n.unwrap_or(if one { 1 } else { 10 })), Expr::from(from), Expr::str(by)]))
}
pub fn is_top(e: &Expr) -> bool {
    let row = |r: &Expr| r.args_of("Rule").is_some_and(|r| r[1].args_of("Quantity").is_some() && is_name(&r[0]));
    e.args_of("TopThings").is_some_and(|a| a.len() == 5) || e.is_list() && !e.is_empty() && e.args().iter().all(row)
}
pub fn said_top(e: &Expr) -> String {
    let Some(a) = e.args_of("TopThings") else { return e.to_string() };
    let n = |k: usize| a.get(k).and_then(Expr::as_i64).unwrap_or(1);
    let t = |k: usize| a.get(k).map_or("", arg);
    let s = SORTS.iter().find(|s| s.1 == t(0)).unwrap_or(&SORTS[0]);
    let word = if t(4) == "height" { if s.0 == 'd' { "highest" } else { "tallest" } } else { "longest" };
    let nth = if n(3) > 1 { format!("number {} of the ", n(3)) } else { "the ".into() };
    format!("{nth}{}{word} {} of {}{}", if n(2) > 1 { format!("{} ", n(2)) } else { String::new() }, if n(2) > 1 || n(3) > 1 { s.2 } else { s.1 }, t(1), if t(4) == "span" { " by span" } else { "" })
}
pub fn is_sort(e: &Expr) -> bool { e.as_str().is_some_and(|t| SORTS.iter().any(|s| s.1 == t && !"pay".contains(s.0))) }
pub fn read_sort(t: &str) -> Option<Expr> { let t = plain(t); SORTS.iter().find(|s| plain(s.1) == t || plain(s.2) == t).map(|s| Expr::str(s.1)) }
pub fn is_by(e: &Expr) -> bool { matches!(e.as_str(), Some("height" | "length" | "span")) }
/// How many of the list are surely complete: from there on a list would have gaps.
fn full(sort: char, by: &str) -> usize {
    match (sort, by) { ('b', _) => 17, ('t', _) => 5, ('d', _) => 7, ('r', "span") => 2, ('r', _) => 1, ('u', _) => 3, ('s', _) => 2, ('w', _) => 2, _ => 1 }
}
/// Towns whose tallest building is surely in the table.
const TOWNS: &[(&str, &str)] = &[("new york", "One World Trade Center"), ("new york city", "One World Trade Center"), ("nyc", "One World Trade Center"), ("manhattan", "One World Trade Center"), ("chicago", "Willis Tower"), ("los angeles", "Wilshire Grand Center"), ("san francisco", "Salesforce Tower"), ("london", "The Shard"), ("frankfurt", "Commerzbank Tower"), ("madrid", "Torre de Cristal"), ("warsaw", "Varso Tower"), ("moscow", "Federation Tower"), ("beijing", "CITIC Tower"), ("shanghai", "Shanghai Tower"), ("hong kong", "International Commerce Centre"), ("taipei", "Taipei 101"), ("tokyo", "Azabudai Hills Mori JP Tower"), ("seoul", "Lotte World Tower"), ("kuala lumpur", "Merdeka 118"), ("santiago", "Gran Torre Santiago")];
pub fn top(cx: &mut Cx, a: &[Expr]) -> R {
    let s = SORTS.iter().find(|s| Some(s.1) == a[0].as_str()).unwrap_or(&SORTS[0]);
    let (n, from) = (count(cx, &a[2], 100)?, count(cx, &a[3], 100)?);
    let by = arg(&a[4]);
    if let Some(t) = TOWNS.iter().find(|t| s.0 == 'b' && t.0 == plain(arg(&a[1]))).filter(|_| from == 1) {
        if n > 1 { cx.note("The tallest one. For the next ones of a town the table has gaps"); cx.incomplete() }
        let h = height(cx, &[Expr::str(t.1)])?;
        let Out::Done(h) = h else { return Ok(h) };
        return done(Expr::list(vec![rule(t.1, h)]));
    }
    let Some(p) = part(arg(&a[1])) else { return cx.refuse(No::Unsupported, say!("The table here has the best-known {many} only, so it cannot say which one is first in {place}. It can for the world, for a continent, and for the tallest building in {list}", many = s.2, place = arg(&a[1]), list = SURE.iter().filter_map(|s| Some(land(s.0)?.0)).collect::<Vec<_>>().join(", "))) };
    let world = p == PARTS[0];
    let whole = PARTS.contains(&p);
    if !world && !matches!(s.0, 'b') { return cx.refuse(No::Unsupported, say!("The table here has the best-known {many} only. It can name the first ones of the world, but not of {place}", many = s.2, place = the(p))) }
    let c = match by { "span" => 4, "length" => 3, _ => 1 };
    let here = |f: &Row| world || f[0].split(' ').filter_map(land).any(|l| if whole { l.1 == p } else { l.0 == p });
    let size = |f: &Row| f[c].parse::<f64>().unwrap_or(0.0);
    let mut v: Vec<(&Name, Row)> = names().iter().zip(rows(&THINGS)).filter(|(m, f)| m.sort == s.0 && here(f) && !f[c].is_empty() && !f[9].contains("being built") && !matches!(m.name, "Lake Pontchartrain Causeway" | "Tokyo Bay Aqua-Line")).collect();
    v.sort_by(|a, b| size(&b.1).total_cmp(&size(&a.1)));
    let most = if world { full(s.0, by) } else { 1 };
    if from > most || v.is_empty() { return cx.refuse(No::Unsupported, say!("The table here has the best-known {many} only and is sure of the first {most} here", many = s.2, most)) }
    source(cx, "Wikidata", "buildings, bridges, ships and aircraft; compared with Wikipedia where it was in doubt", "CC0 1.0");
    if from - 1 + n > most { cx.note(if most == 1 { say!("Only the first one. Below it the table has gaps") } else { say!("The first {most}. Below them the table has gaps", most) }); cx.incomplete() }
    match s.0 {
        'b' => cx.note("Buildings with floors to live or work in, up to the top of the building without antennas. Finished ones only"),
        't' => cx.note("Towers for broadcasting and looking out, which are no buildings with floors to live in"),
        'r' if by == "span" => cx.note("By the longest part between two supports, which is how suspension bridges are compared"),
        'r' => cx.note("A viaduct for trains between Suzhou and Shanghai. The longest bridge over water of one piece is the Lake Pontchartrain Causeway in Louisiana, 38.4 km"),
        'u' => cx.note("Tunnels for trains. The longest one for cars is the Lærdal Tunnel in Norway, 24.5 km. Tunnels of underground railways and for water can be longer"),
        'd' => cx.note("Finished dams that people built, from the foot to the top"),
        's' => cx.note("The statue without its base"),
        _ => {}
    }
    done(Expr::list(v[from - 1..].iter().take(n.min(most + 1 - from)).map(|(m, f)| rule(m.name, if c == 3 { quantity_km(f[3].split('.').next().unwrap_or("")) } else { sized(f[c], "m") })).collect()))
}
