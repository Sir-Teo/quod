//! Looking one fact up: which sources have it, whether they agree, what it means.

use crate::answer::*;
use crate::chem;
use crate::data::*;
use crate::names::{country, country_name, is_state_of_its_own, place, Thing};
use crate::value::{fixed, magnitude, plain, with_unit, words, Value};
use quod_num::Rat;

/// A World Bank series: our key, its code, name, unit, decimals shown, and what it counts.
pub(crate) struct Indicator {
    pub key: &'static str,
    pub code: &'static str,
    pub name: &'static str,
    pub unit: &'static str,
    pub places: i32,
    pub what: &'static str,
}

const fn i(key: &'static str, code: &'static str, name: &'static str, unit: &'static str, places: i32, what: &'static str) -> Indicator {
    Indicator { key, code, name, unit, places, what }
}

pub(crate) static INDICATORS: [Indicator; 26] = [
    i("population", "SP.POP.TOTL", "population", "people", 0, "everyone living there in the middle of the year, whatever their citizenship"),
    i("gdp", "NY.GDP.MKTP.CD", "GDP", "US$", 0, "value of everything produced in the year, at that year's prices and exchange rates"),
    i("gdppc", "NY.GDP.PCAP.CD", "GDP per capita", "US$", 0, "GDP divided by the mid-year population, at that year's prices and exchange rates"),
    i("gdpppp", "NY.GDP.MKTP.PP.CD", "GDP by purchasing power", "international $", 0, "GDP converted at the rate that makes local prices comparable"),
    i("gdppcppp", "NY.GDP.PCAP.PP.CD", "GDP per capita by purchasing power", "international $", 0, "GDP per person, converted at the rate that makes local prices comparable"),
    i("gni", "NY.GNP.PCAP.CD", "GNI per capita", "US$", 0, "income of residents per person, Atlas method"),
    i("growth", "NY.GDP.MKTP.KD.ZG", "GDP growth", "%", 1, "yearly change of GDP with inflation removed"),
    i("life", "SP.DYN.LE00.IN", "life expectancy at birth", "years", 1, "years a newborn would live if death rates stayed as they were that year"),
    i("lifef", "SP.DYN.LE00.FE.IN", "female life expectancy at birth", "years", 1, "years a newborn girl would live if death rates stayed as they were that year"),
    i("lifem", "SP.DYN.LE00.MA.IN", "male life expectancy at birth", "years", 1, "years a newborn boy would live if death rates stayed as they were that year"),
    i("fertility", "SP.DYN.TFRT.IN", "fertility rate", "births per woman", 2, "children a woman would have at that year's birth rates"),
    i("birth", "SP.DYN.CBRT.IN", "birth rate", "births per 1000 people", 1, "live births in the year"),
    i("death", "SP.DYN.CDRT.IN", "death rate", "deaths per 1000 people", 1, "deaths in the year"),
    i("childmort", "SH.DYN.MORT", "under-5 mortality", "deaths per 1000 live births", 1, "children who die before their fifth birthday"),
    i("literacy", "SE.ADT.LITR.ZS", "adult literacy rate", "%", 1, "people of 15 and over who can read and write a short simple statement"),
    i("urban", "SP.URB.TOTL.IN.ZS", "urban population share", "%", 1, "share of people living in towns and cities, as each country defines them"),
    i("unemployment", "SL.UEM.TOTL.ZS", "unemployment rate", "%", 1, "share of the labour force without work but looking for it (ILO model)"),
    i("inflation", "FP.CPI.TOTL.ZG", "inflation", "%", 1, "yearly change of consumer prices"),
    i("gini", "SI.POV.GINI", "Gini index", "", 1, "inequality of income or spending: 0 is equal, 100 is one person having it all"),
    i("internet", "IT.NET.USER.ZS", "internet users", "%", 1, "share of people who used the internet in the last three months"),
    i("co2", "EN.GHG.CO2.PC.CE.AR5", "CO2 emissions per person", "t per person", 2, "carbon dioxide from fuels and industry, without land use"),
    i("electricity", "EG.ELC.ACCS.ZS", "access to electricity", "%", 1, "share of people with electricity"),
    i("health", "SH.XPD.CHEX.GD.ZS", "health spending", "% of GDP", 1, "current health expenditure"),
    i("landarea", "AG.LND.TOTL.K2", "land area", "km^2", 0, "area without inland water"),
    i("popdensity", "EN.POP.DNST", "population density", "people per km^2", 1, "mid-year population over land area"),
    i("exchange", "PA.NUS.FCRF", "exchange rate", "per US$", 4, "local currency for one US dollar, average of the year"),
];

pub(crate) fn indicator(key: &str) -> Option<&'static Indicator> {
    INDICATORS.iter().find(|i| i.key == key)
}

/// "3.162 trillion US$", "82.9 years", "68,605,616 people"
pub(crate) fn show_indicator(i: &Indicator, v: &Value) -> String {
    let n = if i.unit.contains('$') && magnitude(&v.mid) >= 6 {
        words(&v.mid).unwrap_or_else(|| plain(&v.mid, 4))
    } else if i.places == 0 && v.lo != v.hi {
        // a rounded yearly figure: no more digits than it has
        let q = -magnitude(&(&v.hi - &v.lo));
        fixed(&v.mid, q.min(0))
    } else {
        fixed(&v.mid, i.places)
    };
    with_unit(&n, &v.unit)
}

fn unit_of(i: &Indicator, c: &Country) -> String {
    // Bulgaria's latest rate, for 2025, is in the money it used until the end of that year.
    let money = if c.iso2 == "BG" { "BGN" } else { c.currency };
    if i.key == "exchange" { format!("{money} per US$") } else { i.unit.into() }
}

const LOOKED_UP: &str = "Read from the source named below; Quod can't check it against the world.";
const AGREE: &str = "Read from the sources named below, which agree; Quod can't check it against the world.";
const DISAGREE: &str = "The sources named below don't agree, so the range covers all of them.";

fn finish(kind: &'static str, reading: String, rs: Vec<Receipt>, show: impl Fn(&Value) -> String) -> Result<FactAnswer, String> {
    let (v, means, clash, far) = combine(&rs).ok_or_else(|| format!("The sources here have no figure for the {reading}."))?;
    let shown: Vec<(Rat, String)> = rs.iter().filter_map(|r| r.number.as_ref()).map(|n| (n.mid.clone(), show(n))).collect();
    let mut text = shown[0].1.clone();
    if far {
        let (a, b) = (shown.iter().min().unwrap(), shown.iter().max().unwrap());
        if a.1 != b.1 {
            text += &format!(", but sources range from {} to {}", a.1, b.1);
        }
    }
    let why = if clash.is_some() {
        DISAGREE
    } else if rs.len() > 1 {
        AGREE
    } else {
        LOOKED_UP
    };
    let mut a = FactAnswer::new(kind, reading, text, Status::Sourced, why);
    a.valid = rs[0].valid.clone();
    a.value = Some(v);
    a.range_means = means;
    a.notes.extend(clash);
    a.receipts = rs;
    Ok(a)
}

fn text_fact(kind: &'static str, reading: String, text: String, valid: &str, rs: Vec<Receipt>) -> FactAnswer {
    let mut a = FactAnswer::new(kind, reading, text, Status::Sourced, if rs.len() > 1 { AGREE } else { LOOKED_UP });
    a.valid = valid.into();
    a.receipts = rs;
    a
}

/// Looks up `key` for a thing. The caller has made sure the kinds fit (see `supports`).
pub(crate) fn fact(key: &str, t: &Thing, year: Option<i32>) -> Result<FactAnswer, String> {
    match t {
        Thing::Country(c) => country_fact(key, c, year),
        Thing::City(c) => city_fact(key, c),
        Thing::Element(e) => element_fact(key, e),
        Thing::Body(b) => body_fact(key, b),
        Thing::Compound(f, note) => compound_fact(key, f, note.clone()),
    }
}

const COUNTRY_KEYS: [&str; 9] = ["area", "capital", "currency", "phone", "languages", "neighbours", "continent", "tld", "iso"];
const CITY_KEYS: [&str; 3] = ["population", "coords", "continent"];
const ELEMENT_KEYS: [&str; 17] =
    ["z", "symbol", "weight", "group", "period", "block", "config", "en", "mp", "bp", "density", "state", "category", "discovered", "molar", "composition", "mass"];
const BODY_KEYS: [&str; 22] = [
    "mass", "radius", "diameter", "density", "gravity", "escape", "orbit", "rotation", "daylen", "moons", "temperature", "ecc", "incl", "tilt", "pressure", "perihelion",
    "aphelion", "albedo", "luminosity", "orbvel", "sundistance", "area",
];
const COMPOUND_KEYS: [&str; 3] = ["molar", "formula", "composition"];

pub(crate) fn supports(key: &str, kind: char) -> bool {
    match kind {
        'c' => COUNTRY_KEYS.contains(&key) || indicator(key).is_some(),
        't' => CITY_KEYS.contains(&key),
        'e' => ELEMENT_KEYS.contains(&key),
        'b' => BODY_KEYS.contains(&key) && key != "area",
        _ => COMPOUND_KEYS.contains(&key),
    }
}

// ---------------------------------------------------------------- countries

/// Total area from up to three sources, the middle one first. The World Bank's figure for a
/// few countries (Canada, Norway, Bermuda) is far above the others, so no source leads by rank.
pub(crate) fn areas(c: &Country, claim: &str) -> Vec<Receipt> {
    let mut rs = Vec::new();
    for (a, s) in c.areas.iter().zip(["geonames", "wikidata"]) {
        if !a.is_empty() {
            rs.extend(printed(claim, a, "km^2", "undated", s));
        }
    }
    if let Some((y, v)) = latest("AG.SRF.TOTL.K2", c.iso2) {
        rs.extend(printed(claim, v, "km^2", &y.to_string(), "worldbank"));
    }
    if rs.len() == 3 {
        let m = |r: &Receipt| r.number.as_ref().map(|v| v.mid.clone());
        let mut order = [0, 1, 2];
        order.sort_by_key(|&i| m(&rs[i]));
        rs.swap(0, order[1]);
    }
    rs
}

fn country_fact(key: &str, c: &'static Country, year: Option<i32>) -> Result<FactAnswer, String> {
    let name = c.names[0];
    if let Some(i) = indicator(key) {
        return indicator_fact(i, c, year);
    }
    if year.is_some() {
        return Err(format!("There is no year-by-year record here for the {key} of {name}. Ask without a year for the current one."));
    }
    let none = |what: &str| Err(format!("The sources here give no {what} for {name}."));
    match key {
        "area" => {
            let r = format!("area of {name}");
            let rs = areas(c, &r);
            let mut a = finish("country", r, rs, |v| with_unit(&fixed(&v.mid, if magnitude(&v.mid) < 1 { 2 } else { 0 }), "km^2"))?;
            if a.range_means == SPREAD {
                a.notes.push("Areas differ with what is counted: inland water, coastal sea, overseas parts, and disputed land.".into());
                if a.receipts.len() > 2 {
                    a.notes.push("The figure shown is the middle one of the three.".into());
                }
            }
            Ok(a)
        }
        "capital" => {
            if c.capital.is_empty() && c.capitals.is_empty() {
                return none("capital");
            }
            let r = format!("capital of {name}");
            let mut rs = Vec::new();
            let said: Vec<(&str, &str)> = c.capitals.iter().map(|x| x.split_once('=').unwrap_or((x, ""))).collect();
            let list = said.iter().map(|(n, r)| if r.is_empty() { n.to_string() } else { format!("{n} ({r})") }).collect::<Vec<_>>().join(", ");
            if !said.is_empty() {
                rs.push(receipt(&r, list.clone(), None, "", "current entry", "wikidata"));
            }
            if !c.capital.is_empty() {
                rs.push(receipt(&r, c.capital.into(), None, "", "current entry", "geonames"));
            }
            let mut text = if said.len() > 1 { list } else { said.first().map_or(c.capital, |x| x.0).to_string() };
            if let [(n, role)] = said[..] {
                if !role.is_empty() {
                    text = format!("{n} ({role})");
                }
            }
            let mut a = text_fact("country", r, text, "current", rs);
            let same = |x: &str, y: &str| {
                let (x, y) = (crate::names::norm(x), crate::names::norm(y));
                x == y || x.contains(&y) || y.contains(&x)
            };
            if said.len() > 1 {
                a.notes.push(format!("{name} has no single capital: the roles are divided."));
            }
            if c.iso2 == "IL" {
                a.notes.push("Disputed: it is the seat of Israel's government, but most countries don't recognise it as the capital and keep their embassies elsewhere.".into());
            }
            if said.len() == 1 && !c.capital.is_empty() && !same(said[0].0, c.capital) {
                a.reason = "The two sources name different places; both are shown.".into();
                a.notes.push(format!("GeoNames gives {}, Wikidata {}. It may be another spelling, a renamed city or a recent move.", c.capital, said[0].0));
            }
            Ok(a)
        }
        _ => {
            let (what, text) = match key {
                "currency" => ("currency", format!("{} ({})", c.currency_name, c.currency)),
                "phone" => ("calling code", format!("+{}", c.phone.replace(" and ", " and +"))),
                "languages" => (
                    "languages",
                    c.languages.iter().map(|l| l.strip_prefix('+').map_or(l.to_string(), |n| format!("and {n} more"))).collect::<Vec<_>>().join(", "),
                ),
                "neighbours" => ("neighbours", c.neighbours.iter().map(|n| country_name(n)).collect::<Vec<_>>().join(", ")),
                "continent" => ("continent", c.continent.into()),
                "tld" => ("internet domain", c.tld.into()),
                "iso" => ("ISO country code", format!("{} / {}", c.iso2, c.iso3)),
                _ => return none("such fact"),
            };
            if matches!(text.as_str(), "" | "+" | " ()") || c.is_group() {
                return if key == "neighbours" && !c.is_group() {
                    let r = format!("neighbours of {name}");
                    let mut a = text_fact("country", r.clone(), "none: no land border with another country".into(), "current", vec![receipt(&r, "empty list".into(), None, "", "current entry", "geonames")]);
                    a.notes.extend(border_note(c.iso2).map(String::from));
                    Ok(a)
                } else {
                    none(what)
                };
            }
            let r = format!("{what} of {name}");
            let euro = key == "currency" && c.iso2 == "BG";
            let rs = vec![receipt(&r, text.clone(), None, "", "current entry", if euro { "wikidata" } else { "geonames" })];
            let mut a = text_fact("country", r, text, "current", rs);
            if euro {
                a.notes.push("Since 1 January 2026; before that the lev (BGN).".into());
            }
            if key == "neighbours" {
                a.notes.extend(border_note(c.iso2).map(String::from));
            }
            a.notes.extend(name_note(c.iso2, key).map(String::from));
            if key == "languages" {
                a.notes.push("Languages in use as GeoNames lists them, most used first; not all are official.".into());
            }
            Ok(a)
        }
    }
}

/// What was changed by hand in GeoNames' list of borders (see data/DATA-LICENSES.md).
fn border_note(iso2: &str) -> Option<&'static str> {
    Some(match iso2 {
        "AL" | "RS" => "GeoNames also lists the border between Albania and Serbia, which is Kosovo's; Kosovo has its own entry here.",
        "CU" | "US" => "GeoNames also lists the fence of the United States naval base at Guantanamo Bay, which is on Cuban land; it is left out here.",
        "BW" | "ZM" => "The border between Botswana and Zambia, about 150 m long at Kazungula, isn't in GeoNames and was added by hand.",
        "CN" | "HK" | "MO" => "Hong Kong and Macao are parts of China with entries of their own; their borders with the mainland were added by hand.",
        _ => return None,
    })
}

/// One figure of all states and of the world, for areas that compare countries: name, continent, number, and the year, which
/// is 0 where the source gives none. The world comes with an empty continent.
pub fn states(key: &str) -> Option<Vec<(&'static str, &'static str, Rat, i32)>> {
    let i = indicator(if key == "area" { "landarea" } else { key })?;
    let one = |c: &'static Country| {
        let (y, v) = if key == "area" { areas(c, "area").into_iter().find_map(|r| r.number).map(|v| (0, v))? } else { indicator_value(i, c, None).ok()? };
        Some((c.names[0], if c.is_group() { "" } else { c.continent }, v.mid, y))
    };
    Some(countries().iter().filter(|c| is_state_of_its_own(c) || c.iso2 == "1W").filter_map(one).collect())
}
/// The figures of one country year by year, oldest first.
pub fn years(key: &str, name: &str) -> Option<Vec<(i32, Rat)>> {
    let c = country(name).ok()??;
    let v = series(indicator(key)?.code, c.iso2, "")?;
    Some(v.into_iter().map(|(y, v)| (y, v.mid)).collect())
}

/// Two names that mislead, and continents that are a matter of agreement.
fn name_note(iso2: &str, key: &str) -> Option<&'static str> {
    Some(match (iso2, key) {
        ("TR", "continent") => "Most of Turkey lies in Asia, about 3 % of it, with half of Istanbul, in Europe.",
        ("RU", "continent") => "The capital and most of the people are in Europe, about three quarters of the land in Asia.",
        ("KZ", "continent") => "A part in the west, beyond the Ural river, is counted as Europe.",
        ("EG", "continent") => "The Sinai peninsula lies in Asia.",
        ("GE" | "AZ" | "AM" | "CY", "continent") => "Which continent it belongs to is a matter of agreement: the border between Europe and Asia is drawn in more than one way here.",
        ("ID", "continent") => "The part on the island of New Guinea is often counted as Oceania.",
        ("GE", _) => "This is the country in the Caucasus, not the state of the USA.",
        _ => return None,
    })
}

/// Figure for a country and the year it is for.
pub(crate) fn indicator_value(i: &Indicator, c: &Country, year: Option<i32>) -> Result<(i32, Value), String> {
    let name = c.names[0];
    let unit = unit_of(i, c);
    let last = latest(i.code, c.iso2);
    match year {
        None => {
            if let Some((y, v)) = last {
                return Ok((y, Value::exact(figure(v), &unit)));
            }
            if let ("population", Some((p, y))) = (i.key, c.population.split_once('@')) {
                return Ok((y.parse().unwrap_or(0), Value::exact(figure(p), &unit)));
            }
            Err(format!("The World Bank data here has no {} for {name}.", i.name))
        }
        Some(y) => {
            if let Some((l, v)) = last {
                if l == y {
                    return Ok((y, Value::exact(figure(v), &unit)));
                }
                if y > l {
                    return Err(format!("There is no figure for {y}: the data for {name} ends in {l}. A forecast would be a guess."));
                }
            }
            if !has_history(i.code) {
                return Err(format!("Only the latest {} is kept here, not the one for {y}.", i.name));
            }
            let s = series(i.code, c.iso2, &unit).unwrap_or_default();
            match s.iter().find(|x| x.0 == y) {
                Some(x) => Ok(x.clone()),
                None => match s.first() {
                    Some(f) if y < f.0 => Err(format!("The data for {name} starts in {}, so there is no {} for {y}.", f.0, i.name)),
                    _ => Err(format!("The World Bank data has no {} for {name} in {y}.", i.name)),
                },
            }
        }
    }
}

fn indicator_fact(i: &'static Indicator, c: &'static Country, year: Option<i32>) -> Result<FactAnswer, String> {
    let name = c.names[0];
    let (y, v) = indicator_value(i, c, year)?;
    let r = format!("{} of {name}{}", i.name, year.map_or(String::new(), |y| format!(" in {y}")));
    let means = if v.lo == v.hi { NONE_STATED } else { "the source states no uncertainty; the range is only the rounding of the stored yearly figure" };
    let from_wb = latest(i.code, c.iso2).is_some();
    let mut rs = vec![receipt(&r, with_unit(&plain(&v.mid, 12), &v.unit), Some(v), means, &y.to_string(), if from_wb { "worldbank" } else { "wikidata" })];
    if from_wb {
        rs[0].claim = format!("{r} ({})", i.code);
    }
    if let ("population", true, None, Some((p, wy))) = (i.key, from_wb, year, c.population.split_once('@')) {
        let wy: i32 = wy.parse().unwrap_or(0);
        if (wy - y).abs() <= 1 {
            let w = Value::exact(figure(p), "people");
            rs.push(receipt(&r, with_unit(&plain(&w.mid, 12), "people"), Some(w), NONE_STATED, &wy.to_string(), "wikidata"));
        }
    }
    let mut a = finish("country", r, rs, |v| show_indicator(i, v))?;
    a.valid = y.to_string();
    a.notes.push(format!("{} means {}.", i.name, i.what));
    a.notes.extend(name_note(c.iso2, i.key).map(String::from));
    let years: Vec<&str> = a.receipts.iter().map(|r| r.valid.as_str()).collect();
    if years.windows(2).any(|p| p[0] != p[1]) {
        a.notes.push(format!("The sources' figures are for different years: {}.", years.join(" and ")));
    }
    if year.is_none() && y < 2023 {
        a.notes.push(format!("This is the latest figure there is, and it is from {y}."));
    }
    if year.is_none() && !c.is_group() && !matches!(i.key, "exchange") && from_wb {
        let mine = figure(latest(i.code, c.iso2).unwrap().1);
        let all: Vec<Rat> = countries().iter().filter(|c| !c.is_group()).filter_map(|c| Some(figure(latest(i.code, c.iso2)?.1))).collect();
        let above = all.iter().filter(|x| **x > mine).count();
        a.notes.push(format!("Number {} of {} countries and territories, from the highest down.", above + 1, all.len()));
    }
    if year.is_none() {
        a.series = series(i.code, c.iso2, &unit_of(i, c)).unwrap_or_default();
    }
    Ok(a)
}

/// Yearly figures from `from` to `to`.
pub(crate) fn series_fact(i: &'static Indicator, c: &'static Country, from: Option<i32>, to: Option<i32>) -> Result<FactAnswer, String> {
    let name = c.names[0];
    if !has_history(i.code) {
        return Err(format!("Only the latest {} is kept here, not earlier years.", i.name));
    }
    let unit = unit_of(i, c);
    let mut s = series(i.code, c.iso2, &unit).unwrap_or_default();
    s.retain(|x| from.is_none_or(|f| x.0 >= f) && to.is_none_or(|t| x.0 <= t));
    let (Some(a), Some(b)) = (s.first().cloned(), s.last().cloned()) else {
        return Err(format!("The World Bank data has no {} for {name} in those years.", i.name));
    };
    let r = format!("{} of {name}, {} to {}", i.name, a.0, b.0);
    let mut out = text_fact("country", r.clone(), format!("{} in {}, {} in {}", show_indicator(i, &a.1), a.0, show_indicator(i, &b.1), b.0), &format!("{} to {}", a.0, b.0), vec![receipt(
        &format!("{r} ({})", i.code),
        format!("{} yearly figures", s.len()),
        None,
        "",
        &format!("{} to {}", a.0, b.0),
        "worldbank",
    )]);
    let step = s.len().div_ceil(12).max(1);
    let rows = s.iter().rev().step_by(step).map(|(y, v)| vec![y.to_string(), show_indicator(i, v)]).collect::<Vec<_>>().into_iter().rev().collect();
    out.table = Some(Table { columns: vec!["year".into(), i.name.into()], rows });
    if b.0 > a.0 && a.1.lo > Rat::zero() && !matches!(i.key, "growth" | "inflation") {
        if let Some(k) = b.1.div(&a.1, "") {
            out.notes.push(format!("That is {} times the first figure.", k.show()));
        }
    }
    out.notes.push(format!("{} means {}.", i.name, i.what));
    out.series = s;
    Ok(out)
}

// ---------------------------------------------------------------- cities

fn city_fact(key: &str, c: &City) -> Result<FactAnswer, String> {
    let p = crate::towns::full(c);
    let when = if c.updated.is_empty() { "the count has no date".into() } else { format!("GeoNames entry last edited in {}; the count itself has no date", c.updated) };
    match key {
        "population" => {
            let r = format!("population of the city {p}");
            let v = Value::exact(figure(c.population), "people");
            let rs = vec![receipt(&r, with_unit(&plain(&v.mid, 12), "people"), Some(v), NONE_STATED, &when, "geonames")];
            let mut a = finish("city", r, rs, |v| with_unit(&fixed(&v.mid, 0), "people"))?;
            a.status = Status::Estimate;
            a.reason = "City counts depend on where the city limits are drawn, and this one has no date.".into();
            if crate::names::is_state(c.name) || crate::names::is_state(c.name.trim_end_matches(" City")) {
                a.notes.push("The city, not the US state.".into());
            }
            let more: Vec<String> = cities().iter().filter(|x| x.name == c.name && (x.lat, x.lon) != (c.lat, c.lon)).map(|x| format!("{} ({})", place(x), fixed(&figure(x.population), 0))).take(4).collect();
            if !more.is_empty() {
                a.notes.push(format!("Other cities of that name: {}.", more.join("; ")));
            }
            Ok(a)
        }
        "coords" => {
            let r = format!("coordinates of {p}");
            let h = |s: &str, a: char, b: char| format!("{}° {}", s.trim_start_matches('-'), if s.starts_with('-') { b } else { a });
            let t = format!("{}, {}", h(c.lat, 'N', 'S'), h(c.lon, 'E', 'W'));
            Ok(text_fact("city", r.clone(), t.clone(), "current", vec![receipt(&r, t, None, "", "current entry", "geonames")]))
        }
        _ => {
            let r = format!("country of {p}");
            let t = country_name(c.country).to_string();
            Ok(text_fact("city", r.clone(), t.clone(), "current", vec![receipt(&r, t, None, "", "current entry", "geonames")]))
        }
    }
}

/// Great-circle distance on a sphere of the Earth's mean radius. The Earth's flattening
/// moves true distances by up to 0.56% either way; coordinates here are to 0.01 degree.
pub(crate) fn city_distance(a: &City, b: &City) -> FactAnswer {
    if (a.name, a.lat, a.lon) == (b.name, b.lat, b.lon) {
        let r = format!("distance between {} and {}", place(a), place(b));
        let t = "0 km: both are the same place";
        return text_fact("city", r.clone(), t.into(), "current", vec![receipt(&r, t.into(), None, "", "current entry", "geonames")]);
    }
    let rad = |s: &str| s.parse::<f64>().unwrap_or(0.0).to_radians();
    let (p1, l1, p2, l2) = (rad(a.lat), rad(a.lon), rad(b.lat), rad(b.lon));
    let h = ((p2 - p1) / 2.0).sin().powi(2) + p1.cos() * p2.cos() * ((l2 - l1) / 2.0).sin().powi(2);
    let d = 2.0 * 6371.0084 * h.sqrt().min(1.0).asin();
    let e = d * 0.0057 + 1.6;
    let r = |x: f64| Rat::from((x.round() as i64).max(0));
    let v = Value { mid: r(d), lo: r(d - e), hi: r(d + e + 1.0), unit: "km".into() };
    let reading = format!("distance between {} and {}", place(a), place(b));
    let mut out = FactAnswer::new("city", reading, format!("about {} km", fixed(&v.mid, if d > 100.0 { -1 } else { 0 })), Status::Estimate, "Computed for a round Earth from city-centre coordinates; the range allows for the real shape.");
    out.range_means = "allows 0.57% for the Earth's flattening and 1.6 km for rounded coordinates".into();
    out.valid = "current".into();
    out.steps = vec![format!("{}: {}, {}", a.name, a.lat, a.lon), format!("{}: {}, {}", b.name, b.lat, b.lon), "haversine formula, Earth's mean radius 6371.0084 km".into()];
    out.value = Some(v);
    out.notes.push("Straight line over the surface, not by road.".into());
    for c in [a, b] {
        out.receipts.push(receipt(&format!("coordinates of {}", place(c)), format!("{}, {}", c.lat, c.lon), None, "", "current entry", "geonames"));
    }
    out
}

// ---------------------------------------------------------------- elements

fn celsius(v: &Value) -> String {
    let c = &v.mid - &Rat::frac(27315, 100);
    format!("{} K ({} °C)", plain(&v.mid, 7), plain(&c, 6))
}

fn element_fact(key: &str, e: &'static Element) -> Result<FactAnswer, String> {
    let who = format!("{} ({})", e.name, e.symbol);
    // PubChem's table is curated and leads; Wikidata has a few stray figures, such as aluminium boiling at 2327 °C
    let pair = |r: &str, v: [&str; 2], unit: &str| -> Vec<Receipt> {
        v.iter().zip(["wikidata", "pubchem"]).rev().filter(|(v, _)| !v.is_empty()).filter_map(|(v, s)| printed(r, v, unit, "undated", s)).collect()
    };
    let simple = |what: &str, text: String, src: &str| {
        let r = format!("{what} of {who}");
        text_fact("element", r.clone(), text.clone(), "", vec![receipt(&r, text, None, "", "current entry", src)])
    };
    match key {
        "z" | "symbol" | "group" | "period" | "block" => {
            let (what, text) = match key {
                "z" => ("atomic number", e.z.to_string()),
                "symbol" => ("symbol", e.symbol.to_string()),
                "group" if e.group.is_empty() => ("group", "no agreed group (IUPAC has not settled which f-block elements belong to group 3)".into()),
                "group" => ("group", e.group.to_string()),
                "period" => ("period", e.period.to_string()),
                _ => ("block", format!("{}-block", e.block)),
            };
            let mut a = FactAnswer::new("element", format!("{what} of {who}"), text.clone(), Status::Exact, "Part of the definition of the element and the layout of the periodic table.");
            if let Ok(n) = text.parse::<i64>() {
                a.value = Some(Value::exact(Rat::from(n), ""));
                a.range_means = "exact".into();
            }
            a.receipts.push(receipt(&a.reading.clone(), text, None, "", "current", if matches!(key, "z" | "symbol") { "ciaaw" } else { "quod" }));
            Ok(a)
        }
        "weight" | "mass" | "molar" => {
            let r = format!("standard atomic weight of {who}");
            let w = chem::atomic_weight(e.z)?;
            let mut rs: Vec<Receipt> = printed(&r, e.weight, "", "2024", "ciaaw").into_iter().collect();
            if let Some(n) = rs[0].number.as_mut() {
                n.mid = w.mid.clone();
            }
            let mut a = finish("element", r, rs, |v| v.show())?;
            if e.weight.starts_with('[') {
                a.text = e.abridged.split("+-").next().unwrap_or_default().into();
                a.reason = "IUPAC gives a range because the mixture of isotopes differs from sample to sample.".into();
                a.notes.push(format!("The figure shown is IUPAC's conventional value for everyday use, {}.", e.abridged.replace("+-", " ± ")));
            }
            a.notes.push("In grams this is the mass of one mole of atoms.".into());
            if key != "weight" && chem::DIATOMIC.contains(&e.z) {
                let f = chem::parse_formula(&format!("{}2", e.symbol))?;
                a.notes.push(format!("This is for single atoms. As a substance {} is {}: {}.", e.name, f.text, chem::molar_mass(&f)?.value.show()));
            }
            if key != "weight" {
                a.text += " g/mol";
                if let Some(v) = a.value.as_mut() {
                    v.unit = "g/mol".into();
                }
            }
            Ok(a)
        }
        "config" => {
            let mut a = simple("electron configuration", e.config.into(), "wikidata");
            if e.z == 103 {
                a.notes.push("Other tables give [Rn] 5f14 6d1 7s2; calculations favour 7p1 because of relativity.".into());
            }
            if e.z > 103 {
                a.notes.push("Predicted by calculation: too few atoms have been made to measure it.".into());
                a.status = Status::Estimate;
                a.reason = "A calculated value, not a measured one.".into();
            }
            Ok(a)
        }
        "en" => finish("element", format!("electronegativity of {who}"), pair(&format!("electronegativity of {who} (Pauling scale)"), e.electronegativity, ""), |v| format!("{} (Pauling scale)", plain(&v.mid, 6))),
        "mp" | "bp" => {
            let (what, v) = if key == "mp" { ("melting point", e.melting) } else { ("boiling point", e.boiling) };
            let mut a = finish("element", format!("{what} of {who}"), pair(&format!("{what} of {who}"), v, "K"), celsius)?;
            a.notes.push(match (key, e.z) {
                ("mp", 2) => "Helium stays liquid at normal pressure however cold; it freezes only above about 25 atmospheres.".into(),
                ("mp", 6 | 33) => format!("At normal pressure {} turns straight into gas; it melts only under pressure.", e.name),
                _ => "At normal pressure.".to_string(),
            });
            Ok(a)
        }
        "density" => {
            let r = format!("density of {who}");
            let mut rs: Vec<Receipt> = printed(&r, e.density[1], "g/cm^3", "undated", "pubchem").into_iter().collect();
            for p in e.density[0].split('|').filter(|x| !x.is_empty()) {
                let (v, phase) = p.split_once('@').unwrap_or((p, ""));
                if !phase.is_empty() && phase != e.state && !rs.is_empty() {
                    continue; // the liquid's density says nothing about the solid's
                }
                rs.extend(printed(&r, v, "g/cm^3", "undated", "wikidata"));
            }
            let mut a = finish("element", r, rs, |v| with_unit(&plain(&v.mid, 6), "g/cm^3"))?;
            a.notes.push(match (e.z, e.state) {
                (6, _) => "Graphite is about 2.26, diamond about 3.51.".into(),
                (_, "gas") => "As a gas near 0 °C and normal pressure.".to_string(),
                _ => "Near room temperature.".into(),
            });
            Ok(a)
        }
        "state" => Ok(simple("state at room temperature", e.state.into(), "pubchem")),
        "category" => Ok(simple("family", e.category.into(), "pubchem")),
        "discovered" => {
            let t = if e.discovered == "ancient" { "known since ancient times".into() } else { e.discovered.to_string() };
            let mut a = simple("discovery", t, "pubchem");
            a.notes.push("Discovery dates are sometimes disputed: isolating an element and recognising it can be years apart.".into());
            Ok(a)
        }
        "composition" => Err(format!("{} is an element, so it is 100% {}.", e.name, e.name)),
        _ => Err(format!("The tables here don't have that for {}.", e.name)),
    }
}

/// Average mass of one atom: the atomic weight times the atomic mass constant.
pub(crate) fn atom_mass(e: &'static Element) -> Result<FactAnswer, String> {
    let mu = constants().iter().find(|c| c.names[0] == "atomic mass constant").ok_or("missing constant")?;
    let v = chem::atomic_weight(e.z)?.mul(&mu.value(), "kg");
    let mut a = FactAnswer::new("element", format!("average mass of one atom of {} ({})", e.name, e.symbol), v.show(), Status::Derived, "The atomic weight times the atomic mass constant.");
    a.value = Some(v);
    a.range_means = NORMAL.into();
    a.notes.push("An average over the normal mixture of isotopes; no single atom need weigh exactly this.".into());
    a.receipts.extend(printed(&format!("standard atomic weight of {}", e.name), e.weight, "", "2024", "ciaaw"));
    a.receipts.extend(constant_fact(mu).receipts);
    Ok(a)
}

// ---------------------------------------------------------------- compounds

fn compound_fact(key: &str, f: &chem::Formula, note: Option<String>) -> Result<FactAnswer, String> {
    match key {
        "formula" => {
            let what = note.as_deref().and_then(|n| n.split(" is ").next()).unwrap_or(&f.text).to_string();
            let mut a = FactAnswer::new("compound", format!("chemical formula of {what}"), f.text.clone(), Status::Sourced, "From Quod's own table of common substances, compared with PubChem or Wikidata when it was made.");
            a.receipts.push(receipt(&a.reading.clone(), f.text.clone(), None, "", "current", "quod"));
            a.notes.push(format!("One unit holds {}.", chem::count_text(f)));
            a.notes.extend(note.filter(|n| n.contains("main substance")));
            Ok(a)
        }
        _ => {
            let m = chem::molar_mass(f)?;
            let mut a = FactAnswer::new("compound", format!("molar mass of {}", f.text), m.value.show(), Status::Derived, "Added up from IUPAC atomic weights; right for any normal sample if those are.");
            a.range_means = NORMAL.into();
            a.valid = "2024 atomic weights".into();
            let mut rows = Vec::new();
            for (s, n, w, c) in &m.parts {
                let pct = Rat::from(100);
                rows.push(vec![s.to_string(), plain(n, 12), w.show(), c.show(), format!("{}%", fixed(&(&(&c.mid * &pct) / &m.value.mid), 2))]);
            }
            a.table = Some(Table { columns: ["element", "atoms", "atomic weight", "g/mol", "share of mass"].map(String::from).to_vec(), rows });
            if key == "composition" {
                a.reading = format!("mass composition of {}", f.text);
                a.text = m.parts.iter().map(|(s, _, _, c)| format!("{s} {}%", fixed(&(&(&c.mid * &Rat::from(100)) / &m.value.mid), 2))).collect::<Vec<_>>().join(", ");
                a.notes.push(format!("Molar mass {}.", m.value.show()));
            } else {
                a.value = Some(m.value.clone());
            }
            a.steps = vec![format!("{} = {}", m.parts.iter().map(|(s, n, w, _)| format!("{} × {} ({s})", plain(n, 12), w.show())).collect::<Vec<_>>().join(" + "), m.value.show())];
            if f.charge != 0 {
                a.steps.push(format!("the charge {} is counted as {} electron(s) {}", if f.charge > 0 { format!("+{}", f.charge) } else { f.charge.to_string() }, f.charge.abs(), if f.charge > 0 { "missing" } else { "extra" }));
            }
            if f.atoms.keys().any(|z| *z > 118) {
                a.notes.push("D and T are hydrogen-2 and hydrogen-3; their masses come from CODATA 2022.".into());
                a.receipts.push(receipt("masses of the deuteron, triton and electron", "see the constants".into(), None, SIGMA, "2022 adjustment", "codata"));
            }
            for (z, _) in f.atoms.iter().filter(|x| *x.0 <= 118) {
                let e = &elements()[*z as usize - 1];
                a.receipts.extend(printed(&format!("standard atomic weight of {}", e.name), e.weight, "", "2024", "ciaaw"));
            }
            a.notes.extend(note);
            Ok(a)
        }
    }
}

// ---------------------------------------------------------------- planets and moons

/// key -> (JPL property, factor to its unit), (fact sheet property, factor to the same unit), unit
pub(crate) fn body_keys(key: &str) -> Option<(&'static str, &'static str, Rat, &'static str, &'static str)> {
    let one = Rat::one;
    Some(match key {
        "mass" => ("mass", "mass", one(), "kg", "mass"),
        "radius" => ("mean radius", "mean radius", one(), "km", "mean radius"),
        "density" => ("density", "density", one(), "g/cm^3", "mean density"),
        "gravity" => ("gravity", "gravity", one(), "m/s^2", "surface gravity"),
        "escape" => ("escape velocity", "escape velocity", one(), "km/s", "escape velocity"),
        "orbit" => ("orbital period", "orbital period", Rat::frac(100, 36525), "yr", "orbital period"),
        "rotation" => ("rotation period", "rotation period", Rat::frac(1, 24), "d", "rotation period"),
        "albedo" => ("albedo", "", one(), "", "geometric albedo"),
        "daylen" => ("", "length of day", one(), "h", "length of day"),
        "moons" => ("", "number of moons", one(), "", "number of moons"),
        "temperature" => ("", "mean temperature", one(), "°C", "mean temperature"),
        "ecc" => ("", "orbital eccentricity", one(), "", "orbital eccentricity"),
        "incl" => ("", "orbital inclination", one(), "degrees", "orbital inclination"),
        "tilt" => ("", "axial tilt", one(), "degrees", "axial tilt"),
        "pressure" => ("", "surface pressure", one(), "bar", "surface pressure"),
        "perihelion" => ("", "perihelion", one(), "km", "closest distance to the Sun"),
        "aphelion" => ("", "aphelion", one(), "km", "farthest distance from the Sun"),
        "orbvel" => ("", "orbital velocity", one(), "km/s", "orbital speed"),
        "sundistance" => ("", "distance from the sun", one(), "km", "mean distance from the Sun"),
        "luminosity" => ("", "luminosity", one(), "W", "luminosity"),
        _ => return None,
    })
}

fn row(b: &str, prop: &str, src: &str) -> Option<&'static Planet> {
    planets().iter().find(|p| p.body == b && p.prop == prop && p.source.starts_with(src))
}

pub(crate) fn body_fact(key: &str, b: &'static str) -> Result<FactAnswer, String> {
    let (jp, np, k, unit, what) = match key {
        "diameter" => {
            let mut a = body_fact("radius", b)?;
            a.reading = format!("mean diameter of {}", article(b));
            let v = a.value.take().ok_or("no radius")?.scale(&Rat::from(2), "km");
            a.text = v.show();
            a.value = Some(v);
            a.status = Status::Derived;
            a.reason = "Twice the mean radius from the source named below.".into();
            return Ok(a);
        }
        _ => body_keys(key).ok_or("That isn't in the planet tables here.")?,
    };
    let (np, unit, what) = if key == "temperature" && b == "Sun" { ("effective temperature", "K", "effective temperature (of the visible surface)") } else { (np, unit, what) };
    let r = format!("{what} of {}", article(b));
    let mut rs = Vec::new();
    let mut derived = false;
    // moons and the Sun: the mass follows from GM, which spacecraft measure directly
    if key == "mass" {
        if let Some(gm) = row(b, "gm", "jpl") {
            let g = constants().iter().find(|c| c.printed.starts_with("6.67430")).ok_or("missing constant")?.value();
            let gm_v = Value::printed(gm.printed, "").ok_or("unreadable figure")?.0;
            if let Some(m) = gm_v.scale(&Rat::from(1_000_000_000), "").div(&g, "kg") {
                derived = true;
                rs.push(receipt(&format!("GM of {}, divided by G = 6.67430(15) × 10^-11", article(b)), format!("{} km^3/s^2", as_printed(gm.printed)), Some(m), "the uncertainties of GM and of the gravitational constant G together", "current entry", "jpl"));
            }
        }
    }
    if let Some(p) = row(b, jp, "jpl") {
        rs.extend(printed(&r, p.printed, unit, "current entry", "jpl"));
    }
    if let Some(p) = row(b, np, "nssdc") {
        if let Some(mut x) = printed(&r, p.printed, p.unit, "current entry", "nssdc") {
            if rs.is_empty() && key == "orbit" {
                x.number = x.number.map(|v| Value { unit: "days".into(), ..v });
            } else if rs.is_empty() && key == "rotation" {
                x.number = x.number.map(|v| Value { unit: "h".into(), ..v });
            } else {
                x.number = x.number.map(|v| v.scale(&k, unit));
            }
            if key == "moons" {
                x.number = x.number.map(|v| Value::exact(v.mid, ""));
            }
            rs.push(x);
        }
    }
    if rs.is_empty() {
        return Err(format!("The planet tables here have no {what} for {}.", article(b)));
    }
    let retro = key == "rotation" && rs[0].number.as_ref().is_some_and(|v| v.mid.is_neg());
    if retro {
        for x in &mut rs {
            x.number = x.number.take().map(|v| {
                let u = v.unit.clone();
                v.scale(&Rat::from(-1), &u)
            });
        }
    }
    let days = Rat::frac(36525, 100);
    let mut a = finish("body", r, rs, |v| match key {
        "moons" => plain(&v.mid, 6),
        "orbit" if v.unit == "yr" && v.mid < Rat::from(3) => format!("{} days ({} years)", fixed(&(&v.mid * &days), 2), plain(&v.mid, 6)),
        "orbit" if v.unit == "yr" => format!("{} years", plain(&v.mid, 5)),
        "rotation" if v.unit == "d" && v.mid < Rat::from(3) => format!("{} hours ({} days)", fixed(&(&v.mid * &Rat::from(24)), 2), plain(&v.mid, 5)),
        "sundistance" | "perihelion" | "aphelion" => with_unit(&words(&v.mid).unwrap_or_else(|| plain(&v.mid, 6)), "km"),
        _ if v.unit == "d" => format!("{} days", plain(&v.mid, 6)),
        _ if v.unit == "h" => format!("{} hours", plain(&v.mid, 6)),
        _ => with_unit(&plain(&v.mid, 6), &v.unit),
    })?;
    if derived {
        a.status = Status::Derived;
        a.reason = "Worked out as GM / G from the measured product GM and CODATA's G.".into();
        a.text = a.value.as_ref().map_or(String::new(), Value::show);
    }
    if retro {
        a.notes.push("It turns backwards compared with its orbit.".into());
    }
    match key {
        "gravity" if a.range_means == SPREAD => a.notes.push("The fact sheet's figure includes the outward push of the planet's spin at the equator; JPL's doesn't.".into()),
        "radius" => {
            if let Some(p) = row(b, "equatorial radius", "jpl") {
                a.notes.push(format!("Mean radius. At the equator it is {} km.", as_printed(p.printed)));
            }
        }
        "moons" => a.notes.push("Known moons as the fact sheet counts them; new small ones are still being found.".into()),
        "sundistance" => {
            if let (Some(p), Some(q)) = (row(b, "perihelion", "nssdc"), row(b, "aphelion", "nssdc")) {
                let w = |p: &Planet| words(&figure(p.printed)).unwrap_or_default();
                a.notes.push(format!("The mean. Along the orbit it goes from {} to {} km.", w(p), w(q)));
            }
        }
        "temperature" if matches!(b, "Jupiter" | "Saturn" | "Uranus" | "Neptune") => a.notes.push("Where the pressure is 1 bar; there is no solid surface.".into()),
        _ => {}
    }
    Ok(a)
}

/// The planet a moon goes round.
pub(crate) fn moon_of(b: &str) -> Option<&'static str> {
    planets().iter().find(|p| p.body == b && p.prop == "parent").map(|p| p.printed)
}

pub(crate) fn article(b: &str) -> String {
    if matches!(b, "Sun" | "Moon" | "Earth") { format!("the {b}") } else { b.into() }
}

pub(crate) fn moon_distance() -> FactAnswer {
    let r = "mean distance from the Earth to the Moon".to_string();
    let p = row("Moon", "distance from the earth", "nssdc").expect("checked by tests");
    let rs = printed(&r, p.printed, "km", "current entry", "nssdc").into_iter().collect();
    let mut a = finish("body", r, rs, |v| with_unit(&plain(&v.mid, 6), "km")).expect("one receipt");
    let f = |x: &str| fixed(&figure(row("Moon", x, "nssdc").map_or("0", |p| p.printed)), 0);
    a.notes.push(format!("The mean. Each month it goes from about {} to {} km.", f("perigee"), f("apogee")));
    a
}

// ---------------------------------------------------------------- constants

pub(crate) fn constant_fact(c: &'static Constant) -> FactAnswer {
    let (v, form) = c.read();
    let name = c.names[0];
    let shown = {
        let (m, e) = c.printed.split_once('e').unwrap_or((c.printed, ""));
        let m = if e.is_empty() && !m.contains(['.', '(']) { fixed(&v.mid, 0) } else { m.to_string() };
        with_unit(&if e.is_empty() { m } else { format!("{m} × 10^{e}") }, c.unit)
    };
    let exact = form != crate::value::Form::PlusMinus;
    let (status, reason) = match (exact, c.source.id) {
        (true, "codata") if matches!(c.printed, "100000" | "101325") => (Status::Exact, "A chosen reference value, exact by agreement."),
        (true, "codata") => (Status::Exact, "Since 2019 the units themselves are defined by fixing constants like this one, so it has no uncertainty."),
        (true, _) => (Status::Exact, "Exact by definition."),
        _ => (Status::Sourced, "Measured, and adjusted together with all other constants by CODATA in 2022."),
    };
    let mut a = FactAnswer::new("constant", if c.symbol.is_empty() { name.into() } else { format!("{name}, {}", c.symbol) }, shown.clone(), status, reason);
    a.range_means = match form {
        crate::value::Form::PlusMinus => SIGMA.into(),
        crate::value::Form::Cut => "exact; the printed digits are cut off and the range covers the rest".into(),
        _ => "exact".into(),
    };
    a.valid = if c.source.id == "codata" { "2022 adjustment".into() } else { "current definition".into() };
    a.receipts.push(receipt(name, shown, Some(v.clone()), &a.range_means.clone(), &a.valid.clone(), c.source.id));
    if form == crate::value::Form::PlusMinus && !v.mid.is_zero() {
        let rel = &(&(&v.hi - &v.lo) / &Rat::from(2)) / &v.mid.abs();
        a.notes.push(format!("(…) gives the uncertainty in the last digits; relative uncertainty {}.", crate::value::number(&rel, 2)));
    }
    if name == "standard acceleration of gravity" {
        a.notes.push("A fixed reference value. Real gravity at the Earth's surface runs from about 9.78 to 9.83 m/s^2.".into());
    }
    a.value = Some(v);
    a
}

/// A ratio, short when its range is far narrower than anyone needs.
pub(crate) fn times(v: &Value) -> String {
    let w = &v.hi - &v.lo;
    if w.is_zero() || magnitude(&w) < magnitude(&v.mid) - 4 { plain(&v.mid, 4) } else { v.show() }
}
