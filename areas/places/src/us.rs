//! Towns, counties, ZIP codes and area codes of the United States.
use crate::base::*;
use crate::regions;
use quod_area::{pack, say, Cx, No, Pack, R};
use quod_expr::Expr;

static TOWNS: Pack = pack!("towns.txt");
static COUNTIES: Pack = pack!("counties.txt");
static ZIPS: Pack = pack!("zips.txt");
static PHONES: Pack = pack!("phones.txt");
const CENSUS: &str = "US Census Bureau";
const FREE: &str = "public domain";

// ---------- towns ----------

/// A name that can be a town: some words, no number, and none that stands for something else in such questions.
pub fn read_town(t: &str) -> Option<Expr> {
    let p = plain(t);
    let w: Vec<&str> = p.split(' ').collect();
    let bad = ["what", "where", "which", "how", "my", "me", "a", "all", "each", "every", "this", "that", "number", "area", "zip", "code", "state", "country", "it", "there"];
    (p.len() > 1 && w.len() < 6 && !w.iter().any(|x| bad.contains(x)) && p.chars().all(|c| c.is_alphabetic() || c == ' ')).then(|| Expr::str(t.trim()))
}
pub fn is_town(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.chars().any(char::is_alphabetic))
}
/// "austin", "austin texas", "austin, tx": the rows it can be, the largest first, and the state if one was said.
fn towns(t: &str) -> (Vec<[&'static str; 11]>, Option<&'static str>) {
    let p = plain(t);
    let p = match p.strip_prefix("st ") { Some(r) => format!("saint {r}"), None => p };
    let same = |n: &str, p: &str| { let n = plain(n); n == p || n.strip_prefix("st ").is_some_and(|r| p.strip_prefix("saint ") == Some(r)) };
    let p = match p.as_str() { "nyc" | "new york city" => "new york".into(), "la" => "los angeles".into(), "philly" => "philadelphia".into(), "vegas" => "las vegas".into(), "sf" => "san francisco".into(), "washington dc" | "washington d c" => "washington dc".into(), _ => p };
    let w: Vec<&str> = p.split(' ').collect();
    for cut in (1..w.len()).rev() {
        let (n, s) = (w[..cut].join(" "), w[cut..].join(" "));
        let state = regions::all().iter().take(51).find(|r| plain(r.name) == s || r.abbr.to_lowercase() == s);
        if let Some(r) = state {
            let v: Vec<_> = rows(&TOWNS).filter(|x| x[1] == r.abbr && same(x[0], &n)).collect();
            if !v.is_empty() || cut == 1 || s.len() == 2 { return (v, Some(r.name)) }
        }
    }
    (rows(&TOWNS).filter(|x| same(x[0], &p)).collect(), None)
}
fn town(cx: &mut Cx, e: &Expr) -> R<[&'static str; 11]> {
    let (v, said) = towns(arg(e));
    let Some(t) = v.first() else { return cx.refuse(No::Input, match said { Some(s) => say!("There is no town {e} with 1000 people or more in the table here for {s}", e, s), None => say!("There is no town of the name {e} with 1000 people or more in the United States in the table here", e) }) };
    if said.is_none() && v.len() > 1 {
        cx.note(say!("The largest of this name is meant, in {state}. There are others in {more}. Add the state for one of them", state = name(t[1]), more = v[1..].iter().take(5).map(|x| name(x[1])).collect::<Vec<_>>().join(", ")));
    }
    source(cx, CENSUS, "cities and towns, estimates of July 2025", FREE);
    Ok(*t)
}
fn name(abbr: &str) -> &'static str {
    regions::all().iter().take(51).find(|r| r.abbr == abbr).map_or("", |r| r.name)
}
fn state(cx: &mut Cx, e: &Expr) -> R<&'static regions::Region> {
    match regions::state(e) { Some(r) => { if r.abbr == "GA" { cx.note("The state of the United States is meant, and not the country Georgia") } Ok(r) } None => cx.refuse(No::Input, say!("{e} is no state of the United States", e)) }
}
pub fn towns_of(cx: &mut Cx, a: &[Expr]) -> R {
    let r = state(cx, &a[0])?;
    let n = count(cx, &a[1], 100)?;
    source(cx, CENSUS, "cities and towns, estimates of July 2025", FREE);
    cx.note("People inside the borders of the town itself, without its suburbs. Estimates for 1 July 2025");
    done(Expr::list(rows(&TOWNS).filter(|x| x[1] == r.abbr).take(n).map(|x| rule(x[0], number(x[2]))).collect()))
}
pub fn largest(cx: &mut Cx, a: &[Expr]) -> R {
    let r = state(cx, &a[0])?;
    source(cx, CENSUS, "cities and towns, estimates of July 2025", FREE);
    let v: Vec<_> = rows(&TOWNS).filter(|x| x[1] == r.abbr).take(2).collect();
    let Some(t) = v.first() else { return cx.refuse(No::Unsupported, say!("There is no town of {name} here", name = r.name)) };
    cx.note(say!("It has {n} people inside its own borders, by the estimate for 1 July 2025", n = number(t[2])));
    if let Some(u) = v.get(1) { cx.note(say!("Next comes {name} with {n}", name = u[0], n = number(u[2]))) }
    text(t[0])
}

// ---------- counties ----------

const PART: [&str; 6] = ["county", "parish", "borough", "census area", "municipality", "planning region"];
fn bare(n: &str) -> String {
    let n = plain(n);
    PART.iter().find_map(|w| n.strip_suffix(&format!(" {w}")).map(String::from)).unwrap_or(n)
}
pub fn read_county(t: &str) -> Option<Expr> {
    let p = plain(t);
    let w: Vec<&str> = p.split(' ').collect();
    let k = w.iter().position(|x| matches!(*x, "county" | "parish"))?;
    // "cook county illinois", and nothing before it that is no name
    (k > 0 && k < 5 && !["what", "which", "a", "in", "of", "every", "largest", "how"].contains(&w[k - 1]) && !["what", "which", "how", "is", "population", "area"].contains(&w[0]) && (w.len() == k + 1 || regions::find(&w[k + 1..].join(" "), true).is_some_and(|r| r < 51) || w.len() == k + 2 && regions::all()[..51].iter().any(|r| r.abbr.to_lowercase() == w[k + 1]))).then(|| Expr::str(t.trim()))
}
pub fn is_county(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_county(t).is_some())
}
pub fn county(cx: &mut Cx, a: &[Expr]) -> R {
    let p = plain(arg(&a[0]));
    let w: Vec<&str> = p.split(' ').collect();
    let k = w.iter().position(|x| matches!(*x, "county" | "parish")).unwrap_or(w.len());
    let (n, s) = (w[..k].join(" "), w.get(k + 1..).map_or(String::new(), |s| s.join(" ")));
    let mut v: Vec<_> = rows(&COUNTIES).filter(|x| bare(x[0]) == n && (s.is_empty() || x[1].to_lowercase() == s || plain(name(x[1])) == s)).collect();
    v.sort_by_key(|x| -x[2].parse::<i64>().unwrap_or(0));
    let Some(c) = v.first() else { return cx.refuse(No::Input, say!("There is no county {e} in the United States", e = a[0])) };
    if v.len() > 1 { cx.note(say!("The largest of this name is meant. There are others in {more}", more = v[1..].iter().take(8).map(|x| name(x[1])).collect::<Vec<_>>().join(", "))) }
    source(cx, CENSUS, "counties, estimates of July 2025 and Gazetteer of 2025", FREE);
    cx.note("Estimate for 1 July 2025; the area is with the water");
    done(Expr::list(vec![rule("name", Expr::str(c[0])), rule("state", Expr::str(name(c[1]))), rule("population", number(c[2])), rule("area", sized(c[3], "km^2"))]))
}
pub fn counties(cx: &mut Cx, a: &[Expr]) -> R {
    let r = state(cx, &a[0])?;
    source(cx, CENSUS, "counties, 2025", FREE);
    let v: Vec<&str> = rows(&COUNTIES).filter(|x| x[1] == r.abbr).map(|x| x[0]).collect();
    cx.note(say!("{name} has {n}", name = r.name, n = v.len()));
    match r.abbr { "CT" => cx.note("Since 2022 the Census Bureau counts by nine planning regions there instead of the eight old counties"), "VA" => cx.note("With the independent towns, which belong to no county: 95 counties and 38 towns"), "MD" | "MO" | "NV" => cx.note("One of them is a town that belongs to no county"), _ => {} }
    done(texts(v))
}
pub fn county_count(cx: &mut Cx, a: &[Expr]) -> R {
    let r = state(cx, &a[0])?;
    source(cx, CENSUS, "counties, 2025", FREE);
    let n = rows(&COUNTIES).filter(|x| x[1] == r.abbr).count();
    // In Virginia and three other states towns stand beside the counties and are none
    let real = rows(&COUNTIES).filter(|x| x[1] == r.abbr && !x[0].ends_with(" city") && x[0] != "Carson City").count();
    match r.abbr {
        "LA" => cx.note("They are called parishes there"),
        "AK" => cx.note("Boroughs, and census areas where there is no borough: together they stand for the counties"),
        "CT" => { cx.note("Planning regions, by which the Census Bureau counts since 2022. The eight old counties have no government"); }
        "DC" => cx.note("The District of Columbia is counted as one"),
        _ if real != n => cx.note(say!("Besides, {k} independent towns belong to no county", k = n - real)),
        _ => {}
    }
    done(Expr::from(real as i64))
}
pub fn town_state(cx: &mut Cx, a: &[Expr]) -> R {
    let t = town(cx, &a[0])?;
    text(name(t[1]))
}
pub fn town_county(cx: &mut Cx, a: &[Expr]) -> R {
    let t = town(cx, &a[0])?;
    let all: Vec<_> = rows(&COUNTIES).collect();
    let v: Vec<&str> = t[3].split(' ').filter_map(|k| Some(all.get(k.parse::<usize>().ok()?)?[0])).collect();
    match (v.len(), t[0]) {
        (0, _) => return cx.refuse(No::Unsupported, say!("The county of {name} is not in the table here", name = t[0])),
        (1, _) => {}
        (_, "New York") => cx.note("Manhattan, Brooklyn, Queens, the Bronx and Staten Island are a county each"),
        _ => cx.note("It lies in more than one county. The one with most of its people is named first"),
    }
    cx.note(say!("{town} in {state}", town = t[0], state = name(t[1])));
    done(if v.len() == 1 { Expr::str(v[0]) } else { texts(v) })
}

// ---------- ZIP codes ----------

pub fn read_zip(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = t.split_once('-').filter(|(_, r)| r.len() == 4 && r.bytes().all(|b| b.is_ascii_digit())).map_or(t, |x| x.0);
    ((3..9).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_digit())).then(|| Expr::str(t))
}
pub fn is_zip(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| (3..9).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_digit()))
}
/// Code, state, towns and county of every ZIP code with an area. The towns with a real share of the land stand with `;` between
/// them, the largest share first. A `;` in front says that
/// most of the land is in none of them.
fn zips() -> impl Iterator<Item = (String, [&'static str; 3])> {
    let mut head = "";
    ZIPS.text().lines().skip(1).flat_map(move |l| {
        if let Some(h) = l.strip_prefix('=') { head = h; return vec![] }
        let c: Vec<&'static str> = l.split('\t').collect();
        let [ends, s, t, k] = c[..] else { return vec![] };
        ends.split(' ').map(|e| (format!("{head}{e}"), [s, t, k])).collect()
    })
}
fn shares(t: &str) -> impl Iterator<Item = &str> { t.split(';').filter(|x| !x.is_empty()) }
pub fn zip(cx: &mut Cx, a: &[Expr]) -> R {
    let z = arg(&a[0]);
    if z.len() != 5 { return cx.refuse(No::Input, "A ZIP code of the United States has five digits, as in 94110. Postcodes of other countries are not here yet") }
    source(cx, CENSUS, "ZIP Code Tabulation Areas of 2020", FREE);
    let Some((_, [s, t, k])) = zips().find(|x| x.0 == z) else {
        return cx.refuse(No::Input, say!("There is no area for the ZIP code {z} in the table here. It may not exist, or stand for post boxes or one large building", z));
    };
    cx.note("By the area that the Census Bureau draws for a ZIP code. The post office can write another name of a place in the address");
    // The post writes one of the towns, which need not be the one with the most land
    if z == "90210" { cx.note("In an address this code is written Beverly Hills, though the larger part of its land is in the city of Los Angeles") }
    let mut v = vec![];
    const OUTSIDE: &str = "Most of its land is in no town that the Census Bureau counts as one: it is country, or belongs to a township";
    let towns: Vec<&str> = shares(t).collect();
    if towns.len() < 2 && !t.starts_with(';') {
        if t.is_empty() { cx.note(OUTSIDE) } else { v.push(rule("town", Expr::str(t))) }
    } else {
        if t.starts_with(';') { cx.note(OUTSIDE) }
        if towns.len() > 1 { cx.note("More than one town has a real share of its land. The one with the largest share stands first") }
        v.push(rule(if t.starts_with(';') { "partly in" } else { "towns" }, texts(towns)));
    }
    v.push(rule("county", Expr::str(k)));
    v.push(rule("state", Expr::str(name(s))));
    done(Expr::list(v))
}
pub fn zips_of(cx: &mut Cx, a: &[Expr]) -> R {
    let t = town(cx, &a[0])?;
    source(cx, CENSUS, "ZIP Code Tabulation Areas of 2020", FREE);
    let v: Vec<_> = zips().filter(|x| x.1[0] == t[1] && shares(x.1[1]).any(|n| n == t[0])).collect();
    if v.is_empty() { return cx.refuse(No::Unsupported, say!("No ZIP code has a real share of its area in {name}, or it is one for post boxes only", name = t[0])) }
    cx.note(say!("ZIP codes with a real share of their area in {town}, {state}: {n}. Those of post boxes and single buildings have no area and are not among them", town = t[0], state = name(t[1]), n = v.len()));
    let mixed: Vec<&str> = v.iter().filter(|x| x.1[1] != t[0]).map(|x| x.0.as_str()).collect();
    if !mixed.is_empty() && mixed.len() < 21 { cx.note(say!("Shared with other towns or with the land around: {codes}", codes = mixed.join(", "))) } else if !mixed.is_empty() { cx.note(say!("{k} of them are shared with other towns or with the land around", k = mixed.len())) }
    let v: Vec<String> = v.into_iter().map(|x| x.0).collect();
    done(texts(v))
}

// ---------- telephone ----------

pub fn read_phone(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("+1").trim().trim_matches(['(', ')']);
    (t.len() == 3 && t.bytes().all(|b| b.is_ascii_digit())).then(|| Expr::str(t))
}
pub fn is_phone(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_phone(t).is_some() && t.len() == 3)
}
fn phones(cx: &mut Cx) -> impl Iterator<Item = [&'static str; 11]> + Clone + use<> {
    source(cx, "libphonenumber", "places of telephone numbers, +1", "Apache License 2.0");
    rows(&PHONES)
}
/// The state in full, or the province or island as it stands there.
fn place(s: &'static str) -> &'static str {
    if s.len() == 2 { name(s) } else { s }
}
pub fn phone(cx: &mut Cx, a: &[Expr]) -> R {
    let c = arg(&a[0]);
    let Some(p) = phones(cx).find(|x| x[0] == c) else {
        return cx.refuse(No::Input, match c {
            "800" | "888" | "877" | "866" | "855" | "844" | "833" | "822" => say!("{c} stands for no place: calls to it are free for the caller", c),
            "900" => say!("900 stands for no place: calls to it cost more"),
            "555" => say!("555 is no area code. It stands in films, because hardly any real number has it"),
            _ => say!("There is no area code {c} in the table here, which has those of the United States, Canada and the Caribbean", c),
        });
    };
    let t: Vec<&str> = p[2].split(';').filter(|x| !x.is_empty()).collect();
    let more = if p[2].starts_with(';') { &t[..] } else { &t[1.min(t.len())..] };
    if !more.is_empty() { cx.note(say!("Among others with {more}", more = more.join(", "))) }
    // Without a town in front the code belongs to a part of the state, or to all of it
    if !p[2].starts_with(';') && !t.is_empty() { return text(format!("{}, {}", t[0], place(p[1]))) }
    if phones(cx).filter(|x| x[1] == p[1]).count() > 1 { cx.note(say!("In a part of {state}, which has more area codes", state = place(p[1]))) }
    text(place(p[1]))
}
pub fn phones_of(cx: &mut Cx, a: &[Expr]) -> R {
    let t = arg(&a[0]);
    let all = phones(cx);
    let whole = regions::find(t, false).map(|k| &regions::all()[k]);
    if let Some(r) = whole.filter(|r| ["US", "CA"].contains(&r.country().code)) {
        let v: Vec<&str> = all.clone().filter(|x| place(x[1]) == r.name).map(|x| x[0]).collect();
        if !v.is_empty() { cx.note(say!("All of {name}", name = r.name)); return done(texts(v)) }
    }
    // Towns of Canada and the Caribbean are not in the list of the Census Bureau
    let p = plain(t);
    let known = towns(t).0.first().copied();
    let has = |x: &[&str; 11], n: &str| x[2].split(';').any(|w| plain(w) == n);
    let v: Vec<[&str; 11]> = match known { Some(k) => all.filter(|x| x[1] == k[1] && has(x, &plain(k[0]))).collect(), None => all.filter(|x| has(x, &p) || plain(x[1]) == p).collect() };
    if v.is_empty() {
        return cx.refuse(No::Unsupported, match known { Some(k) => say!("The table here names only the larger towns of an area code, and {town} is not among them. For all codes of {state} ask for the state", town = k[0], state = name(k[1])), None => say!("There is no town {t} in the table here, which has the United States, Canada and the Caribbean", t) });
    }
    cx.note(say!("In {state}. A town can have more codes than the table shows", state = place(v[0][1])));
    done(if v.len() == 1 { Expr::str(v[0][0]) } else { texts(v.iter().map(|x| x[0])) })
}
