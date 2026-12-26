//! Earthquakes, volcanoes and the ages of the Earth.
use quod_area::draw::{num, Picture};
use quod_area::unit::{exact, quantity};
use quod_area::{fold, pack, say, Cx, No, Out, Pack, Say, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

static QUAKES: Pack = pack!("quakes.txt");
static DEADLY: Pack = pack!("deadly.txt");
static VOLCANOES: Pack = pack!("volcanoes.txt");
static ERUPTIONS: Pack = pack!("eruptions.txt");
const AGES: &str = include_str!("ages.txt");

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn rounded(x: f64, places: i32) -> Expr {
    let ten = 10f64.powi(places);
    Expr::frac((x * ten).round() as i64, ten as i64)
}
pub fn source(cx: &mut Cx, who: &str, what: &str, licence: &str) {
    let mut s = Source::new(who, what);
    (s.licence, s.retrieved) = (licence.into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}
/// The rows of a table, with at least so many columns.
pub fn rows(t: &'static str, n: usize) -> impl Iterator<Item = Vec<&'static str>> {
    t.lines().filter(|l| !l.starts_with('#')).map(move |l| { let mut v: Vec<&str> = l.split('\t').collect(); v.resize(n.max(v.len()), ""); v })
}
pub fn plain(t: &str) -> String {
    let t = fold(t).replace(['.', '\'', '’'], "");
    let t = t.replace(|c: char| !c.is_alphanumeric(), " ").split_whitespace().collect::<Vec<_>>().join(" ");
    t.strip_prefix("the ").map(str::to_string).unwrap_or(t)
}

// ---------- how strong ----------

pub fn is_magnitude(e: &Expr) -> bool {
    num(e).is_some_and(|m| (-3.0..=99.0).contains(&m)) && e.args_of("Quantity").is_none()
}
fn joule(m: f64) -> f64 {
    10f64.powf(1.5 * m + 4.8)
}
/// Fault lines are only so long: what is above 10 is a slip of the pen or a film.
fn strength(cx: &Cx, e: &Expr) -> R<f64> {
    match num(e) { Some(m) if m <= 10.0 => Ok(m), _ => cx.refuse(No::Undefined, "No earthquake has such a magnitude. The strongest ever measured had 9.5, in Chile in 1960, and no fault is long enough for much more than 10") }
}
pub fn energy(cx: &mut Cx, a: &[Expr]) -> R {
    let m = strength(cx, &a[0])?;
    let j = joule(m);
    // A ton of TNT is 4.184e9 J by definition; the bomb of Hiroshima had about 15,000 of them
    let tnt = j / 4.184e9;
    cx.note(say!("The energy that leaves as waves, by log E = 1.5 M + 4.8. Most of the energy of an earthquake breaks and heats the rock"));
    let e = j.log10().floor();
    cx.note(say!("That is {n} * 10^{e} joules, as much as {t} tonnes of TNT. One step of magnitude is 32 times the energy", n = rounded(j / 10f64.powf(e), 2), e = e as i64, t = three(tnt)));
    done(quantity(three(j), "J"))
}
/// Three digits that count.
fn three(x: f64) -> Expr {
    let x: f64 = format!("{x:.2e}").parse().unwrap_or(x);
    if (100.0..1e18).contains(&x) { Expr::from(x as i64) } else { Expr::real(x) }
}
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (strength(cx, &a[0])?, strength(cx, &a[1])?);
    let (p, q) = (p.max(q), p.min(q));
    if p == q { return cx.refuse(No::Input, "Both have the same magnitude, so they are equally strong") }
    cx.note(say!("Magnitude {p} against magnitude {q}. The scale is made of powers: one step is 10 times the swing of the ground, and 32 times the energy", p = rounded(p, 2), q = rounded(q, 2)));
    done(Expr::list(vec![rule("the ground swings more by a factor of", three(10f64.powf(p - q))), rule("the energy is larger by a factor of", three(joule(p) / joule(q)))]))
}
/// What people notice, by the U.S. Geological Survey's comparison of magnitude and intensity.
pub fn felt(cx: &mut Cx, a: &[Expr]) -> R {
    let m = strength(cx, &a[0])?;
    let t = match m {
        m if m < 3.0 => "hardly anybody feels it; instruments record it",
        m if m < 4.0 => "a few people feel it, mostly on upper floors; it is like a passing truck",
        m if m < 5.0 => "many feel it; dishes and windows rattle, at most small damage",
        m if m < 6.0 => "everybody feels it; plaster falls, badly built houses are damaged",
        m if m < 7.0 => "badly built houses are damaged heavily, well built ones a little to moderately",
        _ => "heavy damage; many buildings collapse near it",
    };
    cx.note("Near the place under which the earthquake begins. It depends as much on the depth, the ground and the buildings as on the magnitude");
    done(Expr::str(t))
}
pub fn how_many(cx: &mut Cx, _: &[Expr]) -> R {
    usgs(cx);
    let since = |lo: f64, hi: f64| rows(QUAKES.text(), 6).filter(|r| &r[0][..4] >= "1973" && &r[0][..4] <= "2025" && r[1].parse::<f64>().is_ok_and(|m| (lo..hi).contains(&m))).count() as f64 / 53.0;
    let (great, major) = (since(8.0, 11.0), since(7.0, 8.0));
    cx.note("Counted from 1973 to 2025, as an average of a year. Smaller ones are far more, about ten times as many for each step down");
    // 7397 of magnitude 6 and more in these years, by the count of the same catalog
    done(Expr::list(vec![rule("magnitude 8 and more", rounded(great, 1)), rule("magnitude 7 to 7.9", rounded(major, 1)), rule("magnitude 6 to 6.9", rounded(7397.0 / 53.0 - great - major, 0))]))
}
fn usgs(cx: &mut Cx) {
    source(cx, "U.S. Geological Survey", "ANSS Comprehensive Earthquake Catalog, magnitude 7 and more since 1900", "public domain");
}

// ---------- the strongest, the deadliest, the highest ----------

const KINDS: [(&str, &str, &str); 3] = [("earthquake", "strongest", "deadliest"), ("eruption", "strongest", "deadliest"), ("volcano", "highest", "highest")];
/// "strongest earthquakes in japan since 1950", "deadliest eruption ever", "volcanoes in italy": what, by what, where, the
/// first and the last year, how many. In phrases these would be hundreds.
pub fn read_top(t: &str) -> Option<Expr> {
    let t = plain(t);
    let mut w: Vec<&str> = t.split(' ').collect();
    while w.first().is_some_and(|x| matches!(*x, "what" | "which" | "whats" | "was" | "were" | "is" | "are" | "s" | "the" | "list" | "of" | "show" | "me" | "name" | "top" | "how" | "strong" | "large" | "big" | "world" | "worlds")) {
        // "how strong is an earthquake" is another question
        if w[0] == "how" && !w.contains(&"strongest") && !w.contains(&"largest") && !w.contains(&"biggest") { return None }
        w.remove(0);
    }
    let (mut what, mut by, mut place, mut from, mut to, mut count, mut one) = (None, None, String::new(), -9999i64, 9999i64, None, false);
    let mut k = 0;
    while k < w.len() {
        let (x, next) = (w[k], w.get(k + 1).copied().unwrap_or(""));
        k += 1;
        let year = |t: &str| t.parse::<i64>().ok().filter(|y| t.len() >= 3 && (100..=2100).contains(y));
        match x {
            "earthquake" | "earthquakes" | "quake" | "quakes" | "eruption" | "eruptions" | "volcano" | "volcanoes" | "volcanos" => {
                one = !x.ends_with('s');
                let n = if x.contains("quake") { 0 } else if x.starts_with("erup") { 1 } else { 2 };
                if what.replace(n).is_some() { return None }
            }
            "volcanic" if next.starts_with("eruption") => {}
            "strongest" | "largest" | "biggest" | "greatest" | "most" if x != "most" || next == "powerful" => { if x == "most" { k += 1 } if by.replace(1).is_some() { return None } }
            "deadliest" | "worst" => if by.replace(2).is_some() { return None },
            "highest" | "tallest" => if by.replace(3).is_some() { return None },
            "ever" | "recorded" | "world" | "worlds" | "history" | "known" | "all" | "time" | "magnitude" | "measured" => {}
            "in" | "of" | "near" | "since" | "after" | "before" | "from" | "between" | "on" | "until" => {
                if x == "in" && matches!(next, "history" | "recorded") { continue }
                let next = if next == "the" { k += 1; w.get(k).copied().unwrap_or("") } else { next };
                if let Some(y) = year(next) {
                    k += 1;
                    match x {
                        "since" => from = y,
                        "after" => from = y + 1,
                        "before" | "until" => to = if x == "before" { y - 1 } else { y },
                        "from" | "between" => { from = y; let z = w.get(k + 1).and_then(|z| year(z))?; if !matches!(w[k], "to" | "and" | "until") { return None } to = z; k += 2 }
                        _ => (from, to) = (y, y),
                    }
                } else if matches!(x, "in" | "of" | "near" | "on") {
                    let mut end = k;
                    while end < w.len() && !matches!(w[end], "in" | "since" | "after" | "before" | "from" | "between" | "ever" | "until") { end += 1 }
                    let p = w[k..end].join(" ");
                    k = end;
                    if p.is_empty() || !place.is_empty() || p.contains(|c: char| c.is_ascii_digit()) { return None }
                    if !matches!(p.as_str(), "world" | "earth" | "all time" | "whole world" | "history") { place = p }
                } else { return None }
            }
            _ => {
                let n = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"].iter().position(|n| *n == x && !n.is_empty()).map(|n| n as i64).or_else(|| x.parse().ok().filter(|n| (1..=50).contains(n)));
                match (n, year(x)) { (Some(n), _) if count.is_none() => count = Some(n), (None, Some(y)) if from == -9999 && to == 9999 => (from, to) = (y, y), _ => return None }
            }
        }
    }
    let what = what?;
    // A bare word such as "earthquakes" asks for nothing in particular
    if by.is_none() && place.is_empty() && from == -9999 && to == 9999 { return None }
    if by.is_none() && one { return None }
    let by = match (what, by) { (2, None | Some(3)) => "highest", (0 | 1, None | Some(1)) => "strongest", (0 | 1, Some(2)) => "deadliest", (2, Some(1)) if from == -9999 && to == 9999 => "highest", _ => return None };
    let n = count.unwrap_or(if one { 1 } else { 10 });
    Some(Expr::call("GroundRanking", vec![Expr::str(KINDS[what].0), Expr::str(by), Expr::str(if place.is_empty() { "the world" } else { &place }), Expr::from(from), Expr::from(to), Expr::from(n)]))
}
pub fn is_top(e: &Expr) -> bool {
    // As it is asked, and as it is answered: with a day in each name, or with the height of each volcano
    let row = |r: &Expr| r.args_of("Rule").is_some_and(|r| r[0].as_str().is_some_and(|n| r[1].args_of("Quantity").is_some_and(|q| q[1].as_str() == Some("m")) || r[1].as_rat().is_some() && n.contains(", ")));
    e.args_of("GroundRanking").is_some_and(|a| a.len() == 6) || e.is_list() && !e.args().is_empty() && e.args().iter().all(row)
}
pub fn said_top(e: &Expr) -> String {
    let Some(a) = e.args_of("GroundRanking") else { return e.args().iter().filter_map(|r| { let (n, x) = (r.args().first()?.as_str()?, r.args().get(1)?); Some(match x.args_of("Quantity") { Some(q) => format!("{n} = {} {}", q[0].as_rat()?.to_f64(), q.get(1)?.as_str()?), None => format!("{n} = {}", x.as_rat()?.to_f64()) }) }).collect::<Vec<_>>().join("; ") };
    let t = |k: usize| a.get(k).and_then(Expr::as_str).unwrap_or("");
    let n = |k: usize| a.get(k).and_then(Expr::as_i64).unwrap_or(1);
    let many = match (t(0), n(5)) { (w, 1) => w.to_string(), ("volcano", n) => format!("{n} volcanoes"), (w, n) => format!("{n} {w}s") };
    let many = match many.split_once(' ') { Some((n, w)) => format!("{n} {} {w}", t(1)), None => format!("{} {many}", t(1)) };
    let place = if matches!(t(2), "" | "the world") { String::new() } else { format!(" in {}", title(t(2))) };
    let years = match (n(3), n(4)) { (-9999, 9999) => String::new(), (a, b) if a == b => format!(" in {a}"), (a, 9999) => format!(" since {a}"), (-9999, b) => format!(" until {b}"), (a, b) => format!(" from {a} to {b}") };
    format!("the {many}{place}{years}")
}
fn title(t: &str) -> String {
    t.split(' ').map(|w| if matches!(w, "of" | "and" | "the") { w.to_string() } else { let mut c = w.chars(); c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }).collect::<Vec<_>>().join(" ")
}
pub fn is_what(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| KINDS.iter().any(|k| k.0 == t))
}
pub fn is_order(e: &Expr) -> bool {
    matches!(e.as_str(), Some("strongest" | "deadliest" | "highest"))
}
fn year_of(t: &str) -> i64 {
    let (sign, t) = t.strip_prefix('-').map_or((1, t), |t| (-1, t));
    sign * t.split('-').next().and_then(|y| y.parse::<i64>().ok()).unwrap_or(0)
}
fn day(t: &str) -> String {
    if let Some(y) = t.strip_prefix('-') { return format!("{y} BC") }
    let v: Vec<&str> = t.split('-').collect();
    let month = |m: &str| m.parse::<usize>().ok().and_then(|m| super::air::MONTHS.get(m.wrapping_sub(1))).copied().unwrap_or("");
    match v[..] { [y, m] => format!("{} {y}", month(m)), [y, m, d] => format!("{} {} {y}", d.trim_start_matches('0'), month(m)), _ => t.to_string() }
}
/// The two letters and the name of a country, or nothing for "the world". The world of places is that of the area `maps`.
fn country(cx: &mut Cx, t: &str) -> R<Option<(String, String)>> {
    let v = cx.value(&Expr::call("CountryPosition", vec![Expr::str(t)]))?;
    Ok(match v.args() { [n, c, ..] => Some((c.as_str().unwrap_or("").to_string(), n.as_str().unwrap_or("").to_string())), _ => None })
}
/// What ranks it, its name with the day, the figure, and where it is with a short name for the map.
type Found = (f64, String, Expr, [f64; 2], String);
pub fn top(cx: &mut Cx, a: &[Expr]) -> R {
    done(Expr::list(ranked(cx, a)?.into_iter().map(|x| rule(x.1, x.2)).collect()))
}
pub fn on_map(cx: &mut Cx, a: &[Expr]) -> R {
    let v = if a[0].is_list() { named(cx, a[0].args())? } else { ranked(cx, a[0].args())? };
    let v = v.into_iter().map(|x| rule(x.4, Expr::list(x.3.map(Expr::real).to_vec()))).collect();
    Ok(Out::Eval(Expr::call("GeoMarks", vec![Expr::list(v)])))
}
/// The rows of a list that is worked out already, by their names.
fn named(cx: &mut Cx, rows: &[Expr]) -> R<Vec<Found>> {
    let names: Vec<&str> = rows.iter().filter_map(|r| r.args().first()?.as_str()).collect();
    for (what, by) in [("earthquake", "strongest"), ("earthquake", "deadliest"), ("eruption", "strongest"), ("eruption", "deadliest"), ("volcano", "highest")] {
        let v: Vec<Found> = table(what, by, &|_, _, _| true).into_iter().filter(|x| names.contains(&x.1.as_str())).collect();
        if v.len() >= names.len() { return Ok(v) }
    }
    cx.refuse(No::Input, "These are not from the tables here, so their places are not known")
}
/// All rows of one table whose day, country and name fit.
fn table(what: &str, by: &str, fits: &dyn Fn(&str, &str, &str) -> bool) -> Vec<Found> {
    let at = |t: &str| t.split_once(' ').map_or([0.0; 2], |(a, b)| [a, b].map(|x| x.parse().unwrap_or(0.0)));
    match (what, by) {
        ("earthquake", "strongest") => rows(QUAKES.text(), 6).filter(|r| fits(r[0], r[4], r[5])).filter_map(|r| Some((r[1].parse().ok()?, format!("{}, {}", day(r[0]), r[5]), exact(r[1])?, at(r[2]), format!("{} in {}", r[1], year_of(r[0]))))).collect(),
        ("earthquake", _) => rows(DEADLY.text(), 6).filter(|r| fits(r[0], r[3], r[4])).filter_map(|r| Some((r[2].parse().ok()?, format!("{}, {}", day(r[0]), r[4]), exact(r[2])?, at(r[5]), year_of(r[0]).to_string()))).collect(),
        ("eruption", _) => {
            let (cell, least) = if by == "deadliest" { (4, 1000.0) } else { (3, 6.0) };
            rows(ERUPTIONS.text(), 6).filter(|r| fits(r[0], r[2], r[1])).filter_map(|r| { let v: f64 = r[cell].parse().ok()?; (v >= least).then_some(())?; Some((v, format!("{}, {}", flip(r[1]), day(r[0])), exact(r[cell])?, at(r[5]), flip(r[1]))) }).collect()
        }
        _ => rows(VOLCANOES.text(), 6).filter(|r| fits("", r[1], r[0])).filter_map(|r| Some((r[3].parse().ok()?, flip(r[0]), quantity(exact(r[3])?, "m"), at(r[2]), flip(r[0])))).collect(),
    }
}
fn ranked(cx: &mut Cx, a: &[Expr]) -> R<Vec<Found>> {
    let (what, by, place) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""), a[2].as_str().unwrap_or(""));
    let (from, to, n) = (a[3].as_i64().unwrap_or(-9999), a[4].as_i64().unwrap_or(9999), a[5].as_i64().unwrap_or(10));
    if !(1..=50).contains(&n) { return cx.refuse(No::Input, "Ask for up to 50 of them") }
    let whole = matches!(place, "" | "world" | "the world");
    let land = if whole { None } else { country(cx, place)? };
    let word = plain(place);
    let years = |t: &str| t.is_empty() || (from..=to).contains(&year_of(t));
    let fits = |t: &str, code: &str, name: &str| years(t) && (whole || land.as_ref().is_some_and(|l| l.0 == code) || land.is_none() && plain(name).split(' ').collect::<Vec<_>>().windows(word.split(' ').count()).any(|w| w.join(" ") == word));
    match (what, by) {
        ("earthquake", "strongest") => {
            usgs(cx);
            if to < 1900 { return cx.refuse(No::Unsupported, "Magnitudes are measured since about 1900, and the table here begins there. Ask for the deadliest earthquakes, which go back further") }
            if from < 1900 { cx.note("Since 1900; before that nobody measured them") }
        }
        ("earthquake", _) => {
            source(cx, "NOAA NCEI", "Global Significant Earthquake Database, 10,000 deaths and more, doi 10.7289/V5TD9V7K", "public domain");
            cx.note("With the deaths by fires and by the wave that followed. Old numbers are estimates, and sources differ widely, for Haiti in 2010 from 100,000 to 316,000");
        }
        ("eruption", _) => {
            source(cx, "NOAA NCEI", "Global Significant Volcanic Eruptions Database, doi 10.7289/V5JW8BSH", "public domain");
            cx.note(if by == "deadliest" { "Those with 1000 deaths and more. Old numbers are estimates" } else { "By the volcanic explosivity index, 0 to 8, those of 6 and more in the last 6000 years. One step is about ten times as much ash" });
        }
        _ => {
            volcano_source(cx);
            cx.note("Volcanoes that were active in the last 10,000 years or so");
        }
    }
    let mut v = table(what, by, &fits);
    if v.is_empty() {
        if land.is_none() && !whole { return cx.refuse(No::Input, say!("No country and no place of the table here is called {place}. Ask for a country, such as Japan", place = title(place))) }
        return cx.refuse(No::Undefined, match (what, by) { ("earthquake", "strongest") => Say::from("The table has no earthquake of magnitude 7 or more there in these years"), ("volcano", _) => Say::from("The table has no volcano there that was active in the last 10,000 years"), _ => Say::from("The table has none there in these years") });
    }
    if let Some((_, n)) = &land { if what != "volcano" { cx.note(say!("In {n} or in the sea near it", n)) } }
    // The table is in the order of time, and of two that are equal the later one is better known
    v.reverse();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let more = v.len() as i64 - n;
    if by == "strongest" && more > 0 && n == 1 && v[0].0 == v[1].0 {
        let same = v.iter().take_while(|x| x.0 == v[0].0).count();
        cx.note(say!("{n} others were equally strong", n = same as i64 - 1));
    }
    let mut seen = std::collections::HashSet::new();
    v.retain(|x| seen.insert(x.1.clone()));
    v.truncate(n as usize);
    Ok(v)
}

// ---------- one volcano ----------

fn volcano_source(cx: &mut Cx) {
    source(cx, "NOAA NCEI", "Global Volcano Locations Database", "public domain");
}
/// "Ruiz, Nevado del" is Nevado del Ruiz.
fn flip(t: &str) -> String {
    t.split_once(", ").map_or(t.to_string(), |(a, b)| format!("{b} {a}"))
}
/// A name is looked up when the answer is worked out; here only what surely is none is sent away.
pub fn read_name(t: &str) -> Option<Expr> {
    let p = plain(t);
    let not = |w: &str| matches!(w, "volcano" | "volcanoes" | "volcanic" | "eruption" | "eruptions" | "highest" | "tallest" | "biggest" | "largest" | "strongest" | "deadliest" | "worst" | "greatest" | "most" | "last" | "latest" | "next" | "active" | "in" | "how" | "many" | "a" | "an" | "my" | "what" | "which" | "world" | "ever" | "this" | "supervolcano");
    (p.len() > 2 && p.split(' ').count() < 5 && !p.split(' ').any(not) && p.chars().all(|c| c.is_alphabetic() || c == ' ')).then(|| Expr::str(t.trim()))
}
pub fn is_name(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.trim().is_empty())
}
fn find(t: &str) -> Vec<Vec<&'static str>> {
    let t = plain(t);
    let words: Vec<&str> = t.split(' ').filter(|w| !matches!(*w, "mount" | "mt" | "volcano" | "volcan")).collect();
    let t = match words.join(" ").as_str() { "fuji" => "fujisan".to_string(), "krakatoa" => "krakatau".into(), "phlegraean fields" => "campi flegrei".into(), "asama" => "asamayama".into(), "saint helens" => "st helens".into(), "pelée" => "pelee".into(), t => t.to_string() };
    let of = |r: &Vec<&str>| plain(&flip(r[0]));
    let all = || rows(VOLCANOES.text(), 6);
    let v: Vec<_> = all().filter(|r| of(r) == t).collect();
    if v.is_empty() && t.len() > 3 { all().filter(|r| of(r).split(' ').any(|w| w == t)).collect() } else { v }
}
pub fn volcano(cx: &mut Cx, a: &[Expr]) -> R {
    let v = find(a[0].as_str().unwrap_or(""));
    let r = match &v[..] {
        [r] => r,
        [] => return cx.refuse(No::Input, say!("There is no volcano of the name {name} in the table here, which has those that were active in the last 10,000 years", name = a[0])),
        v => { let l = v.iter().take(8).map(|r| flip(r[0])).collect::<Vec<_>>().join(", "); return cx.refuse(No::Input, say!("There are several volcanoes of this name: {list}. Say which one", list = l)) }
    };
    volcano_source(cx);
    let name = plain(r[0]);
    let mut out = vec![rule("volcano", Expr::str(flip(r[0])))];
    if let Some((_, n)) = (!r[1].is_empty()).then(|| country(cx, r[1])).transpose()?.flatten() { out.push(rule("country", Expr::str(n))) }
    if let Some(h) = exact(r[3]) { out.push(rule("height", quantity(h, "m"))) }
    out.push(rule("form", Expr::str(r[4])));
    let last = match r[5] { "1964" => "in 1964 or later", "1900" => "between 1900 and 1963", "1800" => "between 1800 and 1899", "1700" => "between 1700 and 1799", "1500" => "between 1500 and 1699", "1" => "between the years 1 and 1499", "BC" => "before our era, in the last 10,000 years", _ => "" };
    if !last.is_empty() { out.push(rule("last known eruption", Expr::str(last))) } else { cx.note("When it last erupted is not known") }
    let great: Vec<_> = rows(ERUPTIONS.text(), 5).filter(|e| plain(e[1]) == name).map(|e| format!("{}{}{}", day(e[0]), if e[3].is_empty() { String::new() } else { format!(", explosivity {}", e[3]) }, if e[4].is_empty() { String::new() } else { format!(", {} deaths", e[4]) })).collect();
    if !great.is_empty() {
        source(cx, "NOAA NCEI", "Global Significant Volcanic Eruptions Database, doi 10.7289/V5JW8BSH", "public domain");
        out.push(rule("great eruptions", Expr::list(great.into_iter().map(Expr::str).collect())));
    }
    cx.note("Whether it is erupting today is not known here. The observatory of the country says it");
    done(Expr::list(out))
}

// ---------- the ages of the Earth ----------

/// Rank, name, begin and end in million years ago with their margins, and the larger age.
struct Age { rank: &'static str, name: &'static str, from: [&'static str; 2], to: [&'static str; 2], of: &'static str }
fn ages() -> impl Iterator<Item = Age> {
    rows(AGES, 7).map(|r| Age { rank: r[0], name: r[1], from: [r[2], r[3]], to: [r[4], r[5]], of: r[6] })
}
fn ics(cx: &mut Cx) {
    source(cx, "International Commission on Stratigraphy", "International Chronostratigraphic Chart 2026-06, Cohen et al. 2013, updated", "CC BY 4.0");
}
fn age(t: &str) -> Option<Age> {
    let t = plain(t);
    let bare = [" period", " era", " epoch", " eon", " age", " times"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(&t);
    let t = match bare { "ice age" | "tertiary" => return None, "palaeozoic" => "paleozoic", "palaeogene" => "paleogene", "palaeocene" => "paleocene", "archaean" => "archean", "late cretaceous" => "upper cretaceous", "late jurassic" => "upper jurassic", "early jurassic" => "lower jurassic", "early cretaceous" => "lower cretaceous", b => b };
    ages().find(|a| plain(a.name) == t)
}
/// For the index: a text without one of these is none of this kind.
pub fn age_names(f: &mut dyn FnMut(&str)) {
    ages().map(|a| a.name).chain(["palaeozoic", "palaeogene", "palaeocene", "archaean"]).for_each(f)
}
pub fn read_age(t: &str) -> Option<Expr> {
    age(t).map(|a| Expr::str(a.name))
}
pub fn is_age(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| age(t).is_some())
}
/// "201.4 ± 0.2 million years ago", "11,700 years ago", "today".
fn ago(v: [&str; 2]) -> String {
    let x: f64 = v[0].parse().unwrap_or(0.0);
    if x == 0.0 { return "today".into() }
    if x < 1.0 { return format!("{} years ago", thousands((x * 1e6).round() as i64)) }
    format!("{}{} million years ago", v[0], if v[1].is_empty() { String::new() } else { format!(" ± {}", v[1]) })
}
fn thousands(n: i64) -> String {
    let t = n.to_string();
    let mut out = String::new();
    for (k, c) in t.chars().enumerate() { if k > 0 && (t.len() - k) % 3 == 0 { out.push(',') } out.push(c) }
    out
}
fn period_word(a: &Age) -> String {
    a.rank.to_lowercase()
}
pub fn span(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(g) = a[0].as_str().and_then(age) else { return cx.refuse(No::Input, "There is no age of the Earth of this name. Ask for one such as Jurassic, Pleistocene or Mesozoic") };
    ics(cx);
    let (f, t): (f64, f64) = (g.from[0].parse().unwrap_or(0.0), g.to[0].parse().unwrap_or(0.0));
    let long = f - t;
    let mut v = vec![rule("began", Expr::str(ago(g.from))), rule(if t == 0.0 { "goes on until" } else { "ended" }, Expr::str(ago(g.to)))];
    v.push(rule("lasted", Expr::str(if long < 1.0 { format!("{} years", thousands((long * 1e6).round() as i64)) } else { format!("{} million years", Expr::real((long * 100.0).round() / 100.0)).replace(". ", " ") })));
    let inside: Vec<&str> = ages().filter(|x| x.of.replace("Upper", "Upper ").replace("Lower", "Lower ").replace("Middle", "Middle ") == g.name).map(|x| x.name).collect();
    if !inside.is_empty() { v.push(rule("parts, the latest first", Expr::str(inside.join(", ")))) }
    cx.note(match g.of { "" => say!("The {name} is an {rank}", name = g.name, rank = period_word(&g)), of => say!("The {name} is {rank} of the {of}", name = g.name, rank = match g.rank { "Eon" | "Era" | "Epoch" | "Age" => format!("an {}", period_word(&g)), _ => format!("a {}", period_word(&g)) }, of = of.replace("Upper", "Late ").replace("Lower", "Early ").replace("Middle", "Middle ")) });
    done(Expr::list(v))
}
/// Millions of years ago: "66 million years ago", "4.5 billion years", "10,000 years ago".
pub fn read_ago(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = t.trim_start_matches("about ").trim_end_matches(" ago").trim();
    let (n, k) = [(" million years", 1i64, 1i64), (" billion years", 1000, 1), (" thousand years", 1, 1000), (" years", 1, 1_000_000), (" mya", 1, 1), (" ma", 1, 1), (" myr", 1, 1)].iter().find_map(|(e, a, b)| Some((t.strip_suffix(e)?, (*a, *b))))?;
    let n = exact(&n.replace(',', ""))?.as_rat()?;
    Some(Expr::rat(&n * &quod_num::Rat::frac(k.0, k.1))).filter(is_ago)
}
pub fn is_ago(e: &Expr) -> bool {
    num(e).is_some_and(|x| (0.001..=14_000.0).contains(&x)) && e.args_of("Quantity").is_none()
}
pub fn said_ago(e: &Expr) -> String {
    let x = num(e).unwrap_or(0.0);
    if x < 1.0 { format!("{} years ago", thousands((x * 1e6).round() as i64)) } else { format!("{x} million years ago") }
}
/// Millions of years ago, what it was, other words for it, and who found the date.
const EVENTS: [(f64, &str, &str, &str); 24] = [
    (4567.3, "the first solid grains of the Solar System form", "solar system form|solar system formed|birth of the solar system|beginning of the solar system", "Connelly et al., Science 338 (2012)"),
    (4540.0, "the Earth forms, within 50 million years or so", "earth form|earth formed|earth born|formation of the earth|birth of the earth|earth created", "Dalrymple, Geol. Soc. London Spec. Publ. 190 (2001)"),
    (4510.0, "the Moon forms", "moon form|moon formed|formation of the moon", "Barboni et al., Science Advances 3 (2017)"),
    (3430.0, "the oldest reefs of microbes that are generally accepted, in Australia", "life begin|life start|life on earth begin|life on earth start|beginning of life|origin of life|first life|life begin on earth|life start on earth", "Allwood et al., Nature 441 (2006)"),
    (2400.0, "oxygen begins to gather in the air", "oxygen|great oxidation event|great oxygenation event|oxygen appear in the atmosphere", "Lyons, Reinhard, Planavsky, Nature 506 (2014)"),
    (717.0, "a frozen Earth: ice reaches the tropics, for more than 50 million years", "snowball earth", "Macdonald et al., Science 327 (2010)"),
    (538.8, "animals of many kinds appear: the Cambrian explosion begins", "cambrian explosion|first animals with shells", "International Chronostratigraphic Chart 2026-06"),
    (443.1, "the first of the five great extinctions, at the end of the Ordovician", "ordovician extinction|first mass extinction", "International Chronostratigraphic Chart 2026-06"),
    (375.0, "fish with limbs, such as Tiktaalik, live in shallow water", "tiktaalik|first animals on land|fish leave the water|animals leave the water", "Daeschler, Shubin, Jenkins, Nature 440 (2006)"),
    (372.0, "a great extinction in the late Devonian, mostly in the sea", "devonian extinction|late devonian extinction", "International Chronostratigraphic Chart 2026-06"),
    (251.9, "the greatest extinction of all, at the end of the Permian, by eruptions in Siberia", "permian extinction|great dying|the great dying|largest mass extinction|greatest mass extinction|end permian extinction", "Burgess, Bowring, Shen, PNAS 111 (2014)"),
    (231.0, "the oldest dinosaurs that are known, in Argentina", "first dinosaurs|dinosaurs appear|dinosaurs first appear|dinosaurs evolve|dinosaurs begin", "Martínez et al., Science 331 (2011)"),
    (201.6, "a great extinction at the end of the Triassic; afterwards the dinosaurs spread", "triassic extinction|end triassic extinction", "Blackburn et al., Science 340 (2013)"),
    (66.0, "a great extinction: an asteroid strikes at Chicxulub in Mexico, and the dinosaurs die out, except the birds", "cretaceous extinction|extinction of the dinosaurs|extinction of dinosaurs|end of the dinosaurs|asteroid that killed the dinosaurs|asteroid hit earth|asteroid hit the earth|chicxulub impact|last mass extinction", "Renne et al., Science 339 (2013)"),
    (55.9, "a sudden warm time: the Earth warms by about 5 degrees in a few thousand years", "petm|paleocene eocene thermal maximum", "Westerhold et al., Science 369 (2020)"),
    (5.97, "the Mediterranean Sea begins to dry up, until 5.33 million years ago", "mediterranean dry up|messinian salinity crisis|mediterranean sea dry up", "Krijgsman et al., Nature 400 (1999)"),
    (3.18, "Lucy lives, an early relative of man in Ethiopia", "lucy live|lucy", "Walter, Geology 22 (1994)"),
    (2.58, "the ice ages of the Quaternary begin", "first ice age|ice ages begin|first ice age|ice age begin|ice age start|quaternary glaciation", "International Chronostratigraphic Chart 2026-06"),
    (0.315, "the oldest bones of Homo sapiens that are known, in Morocco", "homo sapiens appear|first humans|humans appear|modern humans appear|first homo sapiens|humans first appear|homo sapiens evolve|humans evolve", "Richter et al., Nature 546 (2017)"),
    (0.0739, "Toba in Sumatra erupts, the greatest eruption of the last million years or so", "toba erupt|toba eruption|eruption of toba", "Storey, Roberts, Saidin, PNAS 109 (2012)"),
    (0.04, "the last Neanderthals disappear from Europe", "neanderthals die out|neanderthals disappear|neanderthals become extinct|neanderthals go extinct|last neanderthals|extinction of the neanderthals", "Higham et al., Nature 512 (2014)"),
    (0.0265, "the ice of the last ice age is largest, until about 19,000 years ago", "last glacial maximum|height of the last ice age|coldest time of the last ice age", "Clark et al., Science 325 (2009)"),
    (0.0117, "the last ice age ends and the Holocene begins", "last ice age|last ice age end|end of the last ice age|ice age end|end of the ice age|ice age|the ice age|last glacial period end", "International Chronostratigraphic Chart 2026-06"),
    (0.0042, "the latest age begins, the Meghalayan, with a long drought", "meghalayan begin", "International Chronostratigraphic Chart 2026-06"),
];
pub fn read_event(t: &str) -> Option<Expr> {
    let t = plain(t);
    EVENTS.iter().find(|e| e.2.split('|').any(|w| plain(w) == t || t.strip_prefix("did ") == Some(w))).map(|e| Expr::str(e.2.split('|').next().unwrap_or("")))
}
pub fn is_event(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| EVENTS.iter().any(|e| e.2.split('|').next() == Some(t)))
}
fn cited(cx: &mut Cx, who: &str) {
    if who.starts_with("International") { ics(cx) } else { cx.source(Arc::new(Source::new(who, "the date"))) }
}
pub fn when(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((n, t, _, who)) = EVENTS.iter().find(|e| e.2.split('|').next() == a[0].as_str()) else { return cx.refuse(No::Input, "This is not among the events here") };
    cited(cx, who);
    cx.note(say!("{t}", t = capital(t)));
    done(Expr::str(said_ago(&Expr::real(*n)).replace(". million", " million")))
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}
/// The age that a time belongs to, and what is known to have happened about then.
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let x = num(&a[0]).unwrap_or(0.0);
    ics(cx);
    let mut v = vec![];
    // Within a twentieth of the time: 65 million years, as the older books say, is the same extinction
    for (n, t, _, who) in EVENTS.iter().filter(|e| (e.0 - x).abs() <= 0.05 * x) {
        cited(cx, who);
        v.push(rule(said_ago(&Expr::real(*n)), Expr::str(*t)));
    }
    if v.is_empty() && x < 4568.0 { cx.note("No event of that time is in the short list here, only the age that it belongs to") }
    let edge = |t: &str| t.parse::<f64>().unwrap_or(0.0);
    let inside: Vec<Age> = ages().filter(|g| g.rank != "Super-Eon" && edge(g.to[0]) <= x && x <= edge(g.from[0])).collect();
    for r in ["Eon", "Era", "Period", "Epoch", "Age"] {
        let mut n: Vec<&Age> = inside.iter().filter(|g| g.rank == r).collect();
        n.sort_by(|a, b| edge(b.from[0]).total_cmp(&edge(a.from[0])));
        if !n.is_empty() { v.push(rule(r.to_lowercase(), Expr::str(n.iter().map(|g| g.name).collect::<Vec<_>>().join(", then ")))) }
    }
    if v.is_empty() { return cx.refuse(No::Undefined, "That is before the Earth was there. The oldest grains of the Solar System are 4567 million years old") }
    done(Expr::list(v))
}
/// Two bands: all the time of the Earth, and below it the last eighth, with its periods.
pub fn timeline(cx: &mut Cx, _: &[Expr]) -> R {
    ics(cx);
    let edge = |t: &str| t.parse::<f64>().unwrap_or(0.0);
    let tint = ["tint1", "tint2", "tint3", "tint4"];
    let mut p = Picture::new([0.0, 416.0], [-6.0, 396.0]);
    let band = |p: Picture, x: f64, wide: f64, from: f64, to: f64, h: f64, y0: f64, names: Vec<Age>, marks: bool| -> Picture {
        let y = |t: f64| y0 + h * (from - t) / (from - to);
        names.iter().enumerate().fold(p, |p, (k, g)| {
            let (a, b) = (y(edge(g.from[0]).min(from)), y(edge(g.to[0])));
            let q = p.area([[x, a], [x + wide, a], [x + wide, b], [x, b]], tint[k % 4]).line([[x, a], [x + wide, a], [x + wide, b], [x, b], [x, a]], "dim", 0.8);
            let q = if b - a > 13.0 { q.text([x + wide / 2.0, (a + b) / 2.0 - 5.0], g.name, "ink", 0) } else { q };
            if marks { q.text([x + wide + 5.0, a - 5.0], format!("{}", edge(g.from[0])), "dim", 1) } else { q }
        })
    };
    let of = |r: &str| -> Vec<Age> { let mut v: Vec<Age> = ages().filter(|g| g.rank == r).collect(); v.sort_by(|a, b| edge(b.from[0]).total_cmp(&edge(a.from[0]))); v };
    p = band(p, 0.0, 96.0, 4567.0, 0.0, 380.0, 0.0, of("Eon"), true);
    p = band(p, 178.0, 78.0, 538.8, 0.0, 380.0, 0.0, of("Era").into_iter().filter(|g| edge(g.from[0]) < 540.0).collect(), false);
    p = band(p, 256.0, 104.0, 538.8, 0.0, 380.0, 0.0, of("Period").into_iter().filter(|g| edge(g.from[0]) < 540.0).collect(), true);
    let top = 380.0 * (4567.0 - 538.8) / 4567.0;
    p = p.line([[140.0, top], [178.0, 0.0]], "dim", 0.8).line([[96.0, 380.0], [178.0, 380.0]], "dim", 0.8);
    cx.note("Begin of each age in million years ago. The left band is the whole time of the Earth, the right one the last 539 million years, enlarged");
    done(p.option("stretch", Expr::sym("False")).say("The ages of the Earth, the latest at the top").done())
}
