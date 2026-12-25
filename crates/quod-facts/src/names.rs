//! Turning words into things we have facts about, and suggesting near misses.

use crate::chem;
use crate::data::*;
use crate::towns;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Normalised name to the thing, built once.
fn country_index() -> &'static HashMap<String, &'static Country> {
    static I: OnceLock<HashMap<String, &'static Country>> = OnceLock::new();
    I.get_or_init(|| countries().iter().flat_map(|c| c.names.iter().map(move |n| (norm(n), c)).chain([(c.iso3.to_lowercase(), c)].into_iter().filter(|c| c.0 != "vat"))).collect())
}

pub(crate) fn constant_index() -> &'static HashMap<String, &'static Constant> {
    static I: OnceLock<HashMap<String, &'static Constant>> = OnceLock::new();
    I.get_or_init(|| constants().iter().rev().flat_map(|c| c.names.iter().map(move |n| (norm(n), c))).collect())
}

/// Marks for the names in `city_index`: most words of a question are no city, and the table need not be unpacked to see it.
/// Written by `cargo run -p quod-facts --example marks`.
static MARKS: &[u8] = include_bytes!("../data/cities.marks");
/// Every name a city is filed under.
#[doc(hidden)]
pub fn city_names() -> Vec<String> {
    let mut v: Vec<String> = city_index().keys().cloned().collect();
    v.sort();
    v
}
/// "new york city" is filed under "new york" too.
fn city_index() -> &'static HashMap<String, Vec<&'static City>> {
    static I: OnceLock<HashMap<String, Vec<&'static City>>> = OnceLock::new();
    I.get_or_init(|| {
        let mut m: HashMap<String, Vec<&City>> = HashMap::new();
        for c in cities() {
            for n in [norm(c.name), norm(c.ascii)] {
                for k in [n.strip_suffix(" city").unwrap_or(&n).to_string(), n.clone()] {
                    let v = m.entry(k).or_default();
                    if !v.last().is_some_and(|x| std::ptr::eq(*x, c)) {
                        v.push(c);
                    }
                }
            }
        }
        m
    })
}

/// Everything a misspelling could have meant, already normalised, without the cities: their table is a pack, and most words
/// that are not known are no city.
fn normal(s: &'static str) -> &'static str {
    static I: OnceLock<HashMap<&'static str, String>> = OnceLock::new();
    let all = I.get_or_init(|| {
        let c = countries().iter().flat_map(|c| c.names.iter().copied());
        c.chain(substances().iter().flat_map(|s| s.names.iter().copied())).chain(constants().iter().flat_map(|c| c.names.iter().copied())).map(|n| (n, norm(n))).collect()
    });
    all.get(s).map_or(s, |x| x)
}

/// The cities whose names are closest, among those that will do.
pub(crate) fn nearest_city(word: &str, fits: impl Fn(&City) -> bool) -> Vec<&'static str> {
    static I: OnceLock<Vec<String>> = OnceLock::new();
    let normal = I.get_or_init(|| cities().iter().map(|c| norm(c.name).to_lowercase()).collect());
    among(word, cities().iter().zip(normal).filter(|c| fits(c.0)).map(|(c, n)| (c.name, n.as_str())))
}

/// Lower case, no accents or punctuation, no "the".
pub(crate) fn norm(s: &str) -> String {
    let mut o = String::new();
    let own: Vec<char> = s.replace(['\u{2019}', '`'], "'").chars().collect();
    let mut skip = false;
    for (i, &c) in own.iter().enumerate() {
        if std::mem::take(&mut skip) {
            continue;
        }
        // "France's", "Planck's constant"
        if c == '\'' && matches!(own.get(i + 1), Some('s' | 'S')) && !own.get(i + 2).is_some_and(|x| x.is_alphanumeric()) {
            skip = true;
            continue;
        }
        let digit = |i: Option<usize>| i.and_then(|i| own.get(i)).is_some_and(char::is_ascii_digit);
        let start = i == 0 || own[i - 1].is_whitespace();
        match c {
            // "7.9" is not 79, and "-5" is not 5
            '.' if digit(i.checked_sub(1)) && digit(Some(i + 1)) => o.push('.'),
            '-' | '\u{2212}' if start && digit(Some(i + 1)) => o.push('-'),
            '\'' | '.' | 'ʻ' | '\u{0300}'..='\u{036f}' => {}
            '&' => o.push_str(" and "),
            '-' | '–' | ',' | '/' | '(' | ')' => o.push(' '),
            c if c.is_ascii() => o.push(c.to_ascii_lowercase()),
            c => {
                // "İ" becomes "i" and a loose dot
                for l in c.to_lowercase().filter(|l| !('\u{0300}'..='\u{036f}').contains(l)) {
                    o.push_str(fold(l).unwrap_or(""));
                    if fold(l).is_none() {
                        o.push(l);
                    }
                }
            }
        }
    }
    let w: Vec<&str> = o.split_whitespace().filter(|w| *w != "the").map(|w| if w == "st" { "saint" } else { w }).collect();
    w.join(" ")
}

fn fold(c: char) -> Option<&'static str> {
    Some(match c {
        'à'..='å' | 'ā' | 'ă' | 'ą' | 'ǎ' | 'ạ' | 'ả' | 'ấ'..='ặ' => "a",
        'æ' => "ae",
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'ď' | 'đ' | 'ð' | 'ḍ' | 'ḏ' => "d",
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' | 'ẹ'..='ệ' => "e",
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
        'ĥ' | 'ħ' | 'ḩ' | 'ḥ' | 'ḫ' => "h",
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' | 'ỉ' | 'ị' => "i",
        'ķ' | 'ḳ' => "k",
        'ĺ' | 'ļ' | 'ľ' | 'ł' => "l",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'ơ' | 'ọ'..='ợ' => "o",
        'œ' => "oe",
        'ŕ' | 'ŗ' | 'ř' => "r",
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' | 'ṣ' => "s",
        'ß' => "ss",
        'ţ' | 'ť' | 'ț' | 'ṭ' | 'ŧ' => "t",
        'þ' => "th",
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ư' | 'ụ'..='ự' => "u",
        'ŵ' => "w",
        'ý' | 'ÿ' | 'ŷ' | 'ỳ'..='ỹ' => "y",
        'ź' | 'ż' | 'ž' | 'ẓ' => "z",
        'ə' => "a",
        _ => return None,
    })
}

/// Edits needed to turn a into b, counting a swap of neighbours as one; gives up above `max`.
pub(crate) fn distance(a: &str, b: &str, max: usize) -> Option<usize> {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > max || a.len() > 60 {
        return None;
    }
    let mut p2 = vec![0; b.len() + 1];
    let mut p: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut c = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            c[j] = (p[j - 1] + (a[i - 1] != b[j - 1]) as usize).min(p[j] + 1).min(c[j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                c[j] = c[j].min(p2[j - 2] + 1);
            }
        }
        p2 = std::mem::replace(&mut p, c);
    }
    Some(p[b.len()]).filter(|d| *d <= max)
}

/// How many slips we forgive when suggesting: none in short words.
pub(crate) fn slack(len: usize) -> usize {
    match len {
        0..=3 => 0,
        4..=5 => 1,
        6..=10 => 2,
        _ => 3,
    }
}

/// The closest names, best first, at most three.
pub(crate) fn nearest(word: &str, all: impl Iterator<Item = &'static str>) -> Vec<&'static str> {
    let lower: Vec<(&str, String)> = all.map(|n| (n, normal(n).to_lowercase())).collect();
    among(word, lower.iter().map(|n| (n.0, n.1.as_str())))
}
/// The same with the names as they are compared beside them.
fn among<'a>(word: &str, all: impl Iterator<Item = (&'static str, &'a str)>) -> Vec<&'static str> {
    let w = norm(word);
    let max = slack(w.chars().count());
    if max == 0 {
        return vec![];
    }
    let mut hits: Vec<(usize, &'static str)> = all.filter_map(|(n, plain)| Some((distance(&w, plain, max)?, n))).filter(|h| h.0 > 0).collect();
    hits.sort_by_key(|h| h.0);
    hits.dedup_by(|a, b| a.1 == b.1);
    let best = hits.first().map_or(0, |h| h.0);
    hits.into_iter().filter(|h| h.0 <= best + 1).take(3).map(|h| h.1).collect()
}

#[derive(Clone, Debug)]
pub(crate) enum Thing {
    Country(&'static Country),
    City(City),
    Element(&'static Element),
    Body(&'static str),
    Compound(chem::Formula, Option<String>),
}

pub(crate) const BODIES: [&str; 35] = [
    "Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune", "Pluto", "Ceres", "Eris", "Makemake", "Haumea", "Sun", "Moon", "Io", "Europa",
    "Ganymede", "Callisto", "Titan", "Enceladus", "Mimas", "Rhea", "Dione", "Tethys", "Iapetus", "Triton", "Titania", "Oberon", "Umbriel", "Ariel", "Miranda", "Charon",
    "Phobos", "Deimos",
];

/// Names that mean two countries. Answering for one of them would be a guess.
const TWO: [(&str, &str); 5] = [
    ("korea", "South Korea or North Korea"),
    ("congo", "the Democratic Republic of the Congo or the Republic of the Congo"),
    ("virgin islands", "the U.S. Virgin Islands or the British Virgin Islands"),
    ("saint martin", "Saint Martin (French part) or Sint Maarten (Dutch part)"),
    ("guiana", "French Guiana or Guyana"),
];

/// Entries of the country table that aren't states: neither one of the 193 members of the
/// United Nations, nor its observers (Vatican City, Palestine), nor Kosovo or Taiwan.
const TERRITORIES: [&str; 53] = [
    "AI", "AQ", "AS", "AW", "AX", "BL", "BM", "BQ", "BV", "CC", "CK", "CW", "CX", "EH", "FK", "FO", "GF", "GG", "GI", "GL", "GP", "GS", "GU", "HK", "HM", "IM", "IO", "JE", "KY", "MF", "MO", "MP",
    "MQ", "MS", "NC", "NF", "NU", "PF", "PM", "PN", "PR", "RE", "SH", "SJ", "SX", "TC", "TF", "TK", "UM", "VG", "VI", "WF", "YT",
];

pub(crate) fn is_state_of_its_own(c: &Country) -> bool {
    !c.is_group() && !TERRITORIES.contains(&c.iso2)
}

const STATES: [&str; 49] = [
    "alabama", "alaska", "arizona", "arkansas", "california", "colorado", "connecticut", "delaware", "florida", "hawaii", "idaho", "illinois", "indiana", "iowa", "kansas", "kentucky", "louisiana",
    "maine", "maryland", "massachusetts", "michigan", "minnesota", "mississippi", "missouri", "montana", "nebraska", "nevada", "new hampshire", "new jersey", "new mexico", "new york", "north carolina",
    "north dakota", "ohio", "oklahoma", "oregon", "pennsylvania", "rhode island", "south carolina", "south dakota", "tennessee", "texas", "utah", "vermont", "virginia", "washington", "west virginia",
    "wisconsin", "wyoming",
];

pub(crate) fn is_state(s: &str) -> bool {
    STATES.contains(&norm(s).as_str())
}

/// Real places people ask about that are parts of a country in the tables.
pub(crate) fn part_of(s: &str) -> Option<String> {
    let n = norm(s);
    if is_state(&n) {
        return Some("a US state; its people, area, capital and largest towns are known here, and nothing else about it".into());
    }
    if matches!(n.as_str(), "africa" | "asia" | "europe" | "north america" | "south america" | "latin america" | "oceania" | "antarctica" | "middle east") {
        return Some("a region, not one country; the tables here have single countries, the European Union and the world".into());
    }
    matches!(n.as_str(), "england" | "scotland" | "wales" | "northern ireland").then(|| "part of the United Kingdom; the tables here have it only as a whole".into())
}

pub(crate) fn country(s: &str) -> Result<Option<&'static Country>, String> {
    let n = norm(s);
    if n.is_empty() {
        return Ok(None);
    }
    if let Some((_, w)) = TWO.iter().find(|t| t.0 == n) {
        return Err(format!("'{}' could be {w}. Say which one.", s.trim()));
    }
    let find = |n: &str| country_index().get(n).copied();
    if let Some(c) = find(&n) {
        return Ok(Some(c));
    }
    for p in ["republic of ", "kingdom of ", "state of ", "commonwealth of ", "principality of ", "federal republic of ", "sultanate of ", "country of "] {
        if let Some(c) = n.strip_prefix(p).and_then(find) {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

/// Older, English and short names of cities, and how the table spells them.
const CITY_ALIASES: &[(&str, &str)] = &[
    ("nyc", "new york city"), ("barrow alaska", "utqiagvik"), ("la", "los angeles"), ("sf", "san francisco"), ("washington dc", "washington"), ("philly", "philadelphia"), ("kiev", "kyiv"), ("odessa", "odesa"), ("kharkov", "kharkiv"),
    ("lvov", "lviv"), ("bombay", "mumbai"), ("calcutta", "kolkata"), ("madras", "chennai"), ("bangalore", "bengaluru"), ("poona", "pune"), ("benares", "varanasi"), ("baroda", "vadodara"),
    ("peking", "beijing"), ("canton", "guangzhou"), ("saigon", "ho chi minh city"), ("rangoon", "yangon"), ("constantinople", "istanbul"), ("smyrna", "izmir"), ("leningrad", "saint petersburg"),
    ("stalingrad", "volgograd"), ("cologne", "koln"), ("hanover", "hannover"), ("frankfurt", "frankfurt am main"), ("danzig", "gdansk"), ("cracow", "krakow"), ("seville", "sevilla"), ("saragossa", "zaragoza"),
    ("torino", "turin"), ("firenze", "florence"), ("napoli", "naples"), ("milano", "milan"), ("roma", "rome"), ("marrakech", "marrakesh"), ("nur sultan", "astana"),
    ("bruges", "brugge"), ("ghent", "gent"), ("lucerne", "luzern"), ("breslau", "wroclaw"), ("leghorn", "livorno"), ("salonica", "thessaloniki"), ("oporto", "porto"), ("rhodes", "rodos"), ("mecca", "makkah"), ("fez", "fes"), ("cuzco", "cusco"), ("rheims", "reims"),
];
pub(crate) fn other_name(n: &str) -> Option<&'static str> {
    CITY_ALIASES.iter().find(|a| a.0 == n).map(|a| a.1)
}

/// Where the best known place of a name is not the one with the most people, or not by far.
const FIRST: [(&str, &str); 19] = [
    ("barcelona", "ES"), ("valencia", "ES"), ("granada", "ES"), ("toledo", "ES"), ("salamanca", "ES"), ("cambridge", "GB"), ("dover", "GB"), ("york", "GB"), ("orleans", "FR"), ("florence", "IT"), ("venice", "IT"), ("cork", "IE"),
    ("killarney", "IE"), ("interlaken", "CH"), ("queenstown", "NZ"), ("amalfi", "IT"), ("windermere", "GB"), ("keswick", "GB"), ("glastonbury", "GB"),
];
/// The one that is meant by a name alone, from the places of that name, the largest first.
fn meant(n: &str, v: &[City]) -> Option<usize> {
    let known = FIRST.iter().find(|f| f.0 == n).and_then(|f| v.iter().position(|c| c.country == f.1));
    known.or_else(|| match v { [] => None, [a, b, ..] if b.people() * 4 > a.people() && !a.capital => None, _ => Some(0) })
}
/// The question back, where none is.
fn several(v: &[City], say: impl Fn(&City) -> String) -> String {
    let same = v[0].country == v[1].country;
    let fix = if !same { "Add the country." } else if v[0].part != v[1].part { "Add the state." } else { "The tables here can't tell them apart by state or region." };
    let names: Vec<String> = v.iter().take(3).map(|c| format!("{} (at {}, {}; population {})", say(c), c.lat, c.lon, c.population)).collect();
    format!("There is more than one {}, such as {} and {}. {fix}", v[0].name, names[..names.len() - 1].join(", "), names[names.len() - 1])
}

/// Can this be the name of a large city? A no is certain, and neither answer waits for a table: while somebody types sqrt(50),
/// the page must not fetch the towns of the world.
pub fn maybe_city(s: &str) -> bool {
    let n = norm(s);
    let is = |n: &str| quod_data::marked(MARKS, n);
    is(&n) || is(&format!("{n} city")) || n.strip_suffix(" city").is_some_and(is) || other_name(&n).is_some_and(is)
}
/// "Valencia", "Valencia, Spain", "New York". Errors when two sizeable cities share the name and neither is far better known.
pub(crate) fn city(s: &str) -> Result<Option<City>, String> {
    let n = norm(s);
    if n.len() < 2 {
        return Ok(None);
    }
    let find = |n: &str| {
        let (short, alias) = (n.strip_suffix(" city"), other_name(n));
        if ![Some(n), short, alias].into_iter().flatten().any(|n| quod_data::marked(MARKS, n)) {
            return vec![];
        }
        let i = city_index();
        let mut v = i.get(n).or_else(|| i.get(short?)).cloned().unwrap_or_default();
        // "Odessa" is in Texas too, so an alias only adds a candidate
        if let Some(c) = alias.and_then(|a| i.get(a)) {
            v.extend(c);
        }
        v
    };
    let mut hits: Vec<&City> = find(&n);
    if hits.is_empty() {
        // "paris france"
        let w: Vec<&str> = n.split(' ').collect();
        for k in 1..w.len() {
            if let Ok(Some(c)) = country(&w[k..].join(" ")) {
                hits = find(&w[..k].join(" ")).into_iter().filter(|x| x.country == c.iso2).collect();
                if !hits.is_empty() {
                    break;
                }
            }
        }
    }
    let mut hits: Vec<City> = hits.into_iter().cloned().collect();
    hits.sort_by_key(|c| std::cmp::Reverse(c.people()));
    let small = FIRST.iter().any(|f| f.0 == n && hits.iter().all(|c| c.country != f.1));
    if hits.is_empty() || small || meant(&n, &hits).is_none() && hits[0].country == hits[1].country {
        // A smaller one is meant, or the state decides; a state or a region is no town of the same name
        return if hits.is_empty() && part_of(s).is_some() { Ok(None) } else { town(s).map(|t| t.map(|t| t.0)) };
    }
    match meant(&n, &hits) {
        Some(k) => Ok(Some(hits.swap_remove(k))),
        None => Err(several(&hits, place)),
    }
}

/// A town of any size from the larger table, which knows its zone and its state, and the others that share its name.
fn town(s: &str) -> Result<Option<(City, Vec<String>)>, String> {
    if norm(s) == "atlantis" {
        return Err("Atlantis is a legend and lies nowhere. The town of that name in South Africa is known here as Atlantis, South Africa.".into());
    }
    // Where the state or the country was named, the first is meant
    let (mut v, named) = towns::find(s)?;
    let Some(k) = meant(&norm(s), &v).or((named && !v.is_empty()).then_some(0)) else {
        return if v.is_empty() { Ok(None) } else { Err(several(&v, towns::full)) };
    };
    let first = v.remove(k);
    let near = |c: &City| c.people() * 20 >= first.people() || c.people() >= 100_000;
    let others = if named { vec![] } else { v.iter().filter(|c| near(c)).take(3).map(towns::full).collect() };
    Ok(Some((first, others)))
}

/// Where a town lies, for other parts that need to know.
pub struct Position {
    /// With its state, where it has one here, and its country.
    pub name: String,
    pub country: &'static str,
    pub lat: &'static str,
    pub lon: &'static str,
    /// Whose time it keeps: "Europe/Berlin".
    pub zone: &'static str,
    /// Other places of the name that somebody may have meant.
    pub others: Vec<String>,
}
pub fn position(s: &str) -> Result<Option<Position>, String> {
    Ok(town(s)?.map(|(c, others)| Position { name: towns::full(&c), country: country_name(c.country), lat: c.lat, lon: c.lon, zone: c.zone, others }))
}

/// The towns with so many people within so many kilometres of a place, on a sphere, and the kilometres, nearest first. Whoever
/// needs the way to the metre measures it again.
pub fn towns_near(lat: f64, lon: f64, km: f64, people: u64) -> Vec<(Position, u64, f64)> {
    let mut v: Vec<_> = towns::towns().filter(|c| c.people() >= people).filter_map(|c| {
        let (a, b): (f64, f64) = (c.lat.parse().ok()?, c.lon.parse().ok()?);
        let half = |x: f64| (x.to_radians() / 2.0).sin().powi(2);
        let way = 2.0 * 6371.0088 * (half(a - lat) + lat.to_radians().cos() * a.to_radians().cos() * half(b - lon)).sqrt().min(1.0).asin();
        (way <= km).then(|| (Position { name: towns::full(&c), country: country_name(c.country), lat: c.lat, lon: c.lon, zone: c.zone, others: vec![] }, c.people(), way))
    }).collect();
    v.sort_by(|a, b| a.2.total_cmp(&b.2));
    v
}

pub(crate) fn country_name(iso2: &str) -> &'static str {
    countries().iter().find(|c| c.iso2 == iso2).map_or("?", |c| c.names[0])
}

pub(crate) fn place(c: &City) -> String {
    format!("{}, {}", c.name, country_name(c.country))
}

pub(crate) fn element(s: &str, original: &str, symbols: bool) -> Option<&'static Element> {
    let n = norm(s);
    let n = n.strip_prefix("element ").or(n.strip_suffix(" element")).unwrap_or(&n).to_string();
    let n = n.strip_suffix(" metal").or(n.strip_suffix(" atom")).or(n.strip_suffix(" atoms")).unwrap_or(&n);
    if let Ok(z) = n.parse::<u8>() {
        return elements().iter().find(|e| e.z == z).filter(|_| s.to_lowercase().contains("element"));
    }
    let o = original.trim();
    // "CO", "HF" and "NO" are compounds, not badly typed cobalt, hafnium and nobelium
    let slip = o.len() > 1 && !(o.chars().all(|c| c.is_ascii_uppercase()) && chem::parse_formula(o).is_ok());
    elements().iter().find(|e| chem::is_element_name(e.name, n) || (symbols && (e.symbol == o || (slip && e.symbol.eq_ignore_ascii_case(o)))))
}

pub(crate) fn body(s: &str) -> Option<&'static str> {
    let n = norm(s);
    let n = n.strip_prefix("planet ").or(n.strip_suffix(" planet")).or(n.strip_prefix("dwarf planet ")).unwrap_or(&n);
    BODIES.iter().find(|b| b.eq_ignore_ascii_case(n)).copied().or(match n {
        "our moon" | "luna" | "earths moon" => Some("Moon"),
        "our sun" | "sol" => Some("Sun"),
        "our planet" => Some("Earth"),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without its mark a city would not be found, and with too many the table is unpacked for nothing.
    #[test]
    fn every_city_is_marked() {
        let all = city_names();
        assert!(all.iter().all(|n| quod_data::marked(MARKS, n)), "run `cargo run -p quod-facts --example marks`");
        let other = (0..10_000).filter(|k| quod_data::marked(MARKS, &format!("word {k}"))).count();
        assert!(other < 100, "{other} of 10000 words that are no city look like one");
        for w in ["sin x", "plot", "integral", "iron", "france"] {
            assert!(!quod_data::marked(MARKS, w), "{w}");
        }
    }
    #[test]
    fn distances() {
        assert_eq!(distance("frnace", "france", 2), Some(1));
        assert_eq!(distance("kitten", "sitting", 3), Some(3));
        assert_eq!(distance("abc", "xyz", 2), None);
        assert_eq!(norm("Côte d'Ivoire"), "cote divoire");
        assert_eq!(norm("  The  St. Lucia "), "saint lucia");
    }

    #[test]
    fn every_city_alias_leads_somewhere() {
        for (a, b) in CITY_ALIASES {
            assert!(city_index().contains_key(*b) || towns::find(b).is_ok_and(|v| !v.0.is_empty()), "{a} -> {b}");
        }
    }

    #[test]
    fn country_names_are_distinct() {
        let mut seen = std::collections::HashMap::new();
        for c in countries() {
            for n in &c.names {
                if let Some(o) = seen.insert(norm(n), c.iso2) {
                    assert_eq!(o, c.iso2, "{n}");
                }
            }
        }
        assert_eq!(country("Republic of the Congo").unwrap().unwrap().iso2, "CG");
        assert_eq!(country("Republic of China").unwrap().unwrap().iso2, "TW");
        assert!(country("Korea").is_err());
        assert_eq!(country("Kingdom of Sweden").unwrap().unwrap().iso2, "SE");
    }

    #[test]
    fn substance_names_are_distinct() {
        let mut seen = std::collections::HashSet::new();
        for s in substances() {
            for n in &s.names {
                assert!(seen.insert(norm(n)), "{n}");
            }
        }
        assert!(seen.len() > 600);
    }
}
