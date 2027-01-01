//! Plain English in, one fact out, or nothing when the question isn't ours.

use crate::answer::*;
use crate::chem::{self, Unit};
use crate::data::*;
use crate::facts::*;
use crate::names::{self, norm, Thing};
use crate::value::{decimal, magnitude, number, plain, pow10, with_unit, Value};
use quod_area::unit;
use quod_num::{Int, Rat};

/// phrase, key, and whether the phrase alone marks the question as ours
const PHRASES: &[(&str, &str, bool)] = &[
    ("population density", "popdensity", true),
    ("urban population", "urban", true),
    ("urbanization rate", "urban", true),
    ("percent urban", "urban", true),
    ("population", "population", true),
    ("number of people", "population", true),
    ("pop", "population", false),
    ("inhabitants", "population", true),
    ("gdp per capita ppp", "gdppcppp", true),
    ("gdp ppp per capita", "gdppcppp", true),
    ("ppp gdp per capita", "gdppcppp", true),
    ("gdp per capita by purchasing power", "gdppcppp", true),
    ("gdp per capita", "gdppc", true),
    ("gdp per person", "gdppc", true),
    ("gdp per head", "gdppc", true),
    ("per capita gdp", "gdppc", true),
    ("gross domestic product per capita", "gdppc", true),
    ("gdp ppp", "gdpppp", true),
    ("ppp gdp", "gdpppp", true),
    ("gdp by purchasing power", "gdpppp", true),
    ("purchasing power parity gdp", "gdpppp", true),
    ("gdp growth rate", "growth", true),
    ("gdp growth", "growth", true),
    ("economic growth", "growth", true),
    ("nominal gdp", "gdp", true),
    ("national gdp", "gdp", true),
    ("national income per capita", "gni", true),
    ("gross domestic product", "gdp", true),
    ("gdp", "gdp", true),
    ("gni per capita", "gni", true),
    ("income per capita", "gni", true),
    ("per capita income", "gni", true),
    ("female life expectancy", "lifef", true),
    ("life expectancy of women", "lifef", true),
    ("life expectancy for women", "lifef", true),
    ("male life expectancy", "lifem", true),
    ("life expectancy of men", "lifem", true),
    ("life expectancy for men", "lifem", true),
    ("life expectancy at birth", "life", true),
    ("life expectancy", "life", true),
    ("lifespan", "life", false),
    ("fertility rate", "fertility", true),
    ("births per woman", "fertility", true),
    ("children per woman", "fertility", true),
    ("birth rate", "birth", true),
    ("death rate", "death", true),
    ("mortality rate", "death", true),
    ("child mortality rate", "childmort", true),
    ("child mortality", "childmort", true),
    ("under 5 mortality", "childmort", true),
    ("infant mortality rate", "infant", true),
    ("infant mortality", "infant", true),
    ("literacy rate", "literacy", true),
    ("literacy", "literacy", true),
    ("unemployment rate", "unemployment", true),
    ("unemployment", "unemployment", true),
    ("inflation rate", "inflation", false),
    ("inflation", "inflation", false),
    ("gini index", "gini", true),
    ("gini coefficient", "gini", true),
    ("gini", "gini", false),
    ("income inequality", "gini", true),
    ("internet users", "internet", true),
    ("internet access", "internet", true),
    ("internet usage", "internet", true),
    ("co2 emissions per capita", "co2", true),
    ("co2 emissions per person", "co2", true),
    ("carbon emissions per capita", "co2", true),
    ("co2 emissions", "co2total", true),
    ("carbon dioxide emissions", "co2total", true),
    ("carbon emissions", "co2total", true),
    ("access to electricity", "electricity", true),
    ("electricity access", "electricity", true),
    ("health spending", "health", true),
    ("health expenditure", "health", true),
    ("healthcare spending", "health", true),
    ("land area", "landarea", false),
    ("surface area", "area", false),
    ("total area", "area", false),
    ("area", "area", false),
    ("exchange rate", "exchange", false),
    ("capital city", "capital", true),
    ("capital", "capital", true),
    ("currency", "currency", false),
    ("money used", "currency", false),
    ("calling code", "phone", false),
    ("dialing code", "phone", false),
    ("dialling code", "phone", false),
    ("country code", "phone", false),
    ("phone code", "phone", false),
    ("official languages", "official", false),
    ("official language", "official", false),
    ("national language", "official", false),
    ("languages spoken", "languages", false),
    ("language spoken", "languages", false),
    ("languages", "languages", false),
    ("language", "languages", false),
    ("neighbouring countries", "neighbours", false),
    ("neighboring countries", "neighbours", false),
    ("neighbours", "neighbours", false),
    ("neighbors", "neighbours", false),
    ("countries bordering", "neighbours", false),
    ("countries border", "neighbours", false),
    ("bordering countries", "neighbours", false),
    ("land borders", "neighbours", false),
    ("borders", "neighbours", false),
    ("continent", "continent", false),
    ("internet domain", "tld", false),
    ("top level domain", "tld", false),
    ("iso code", "iso", false),
    ("coordinates", "coords", false),
    ("latitude and longitude", "coords", false),
    ("latitude", "coords", false),
    ("longitude", "coords", false),
    ("atomic number", "z", true),
    ("proton number", "z", true),
    ("number of protons", "z", true),
    ("chemical symbol", "symbol", false),
    ("element symbol", "symbol", false),
    ("symbol", "symbol", false),
    ("standard atomic weight", "weight", true),
    ("relative atomic mass", "weight", true),
    ("atomic weight", "weight", true),
    ("atomic mass", "weight", true),
    ("electron configuration", "config", true),
    ("electronic configuration", "config", true),
    ("electronegativity", "en", true),
    ("melting point", "mp", true),
    ("melting temperature", "mp", true),
    ("freezing point", "mp", true),
    ("boiling point", "bp", true),
    ("boiling temperature", "bp", true),
    ("periodic table group", "group", false),
    ("group number", "group", false),
    ("group", "group", false),
    ("period", "period", false),
    ("block", "block", false),
    ("state of matter", "state", false),
    ("phase", "state", false),
    ("year of discovery", "discovered", false),
    ("discovery date", "discovered", false),
    ("discovery", "discovered", false),
    ("molar mass", "molar", true),
    ("molar weight", "molar", true),
    ("molecular weight", "molar", true),
    ("molecular mass", "molar", true),
    ("formula weight", "molar", true),
    ("formula mass", "molar", true),
    ("mass of one mole", "molar", true),
    ("mass percent composition", "composition", true),
    ("percentage composition", "composition", true),
    ("percent composition", "composition", true),
    ("mass composition", "composition", true),
    ("elemental composition", "composition", true),
    ("chemical formula", "formula", true),
    ("molecular formula", "formula", true),
    ("formula", "formula", false),
    ("mean density", "density", false),
    ("density", "density", false),
    ("mass", "mass", false),
    ("weight", "mass", false),
    ("mean radius", "radius", false),
    ("radius", "radius", false),
    ("diameter", "diameter", false),
    ("acceleration due to gravity", "gravity", false),
    ("gravitational acceleration", "gravity", false),
    ("surface gravity", "gravity", false),
    ("gravity", "gravity", false),
    ("escape velocity", "escape", true),
    ("escape speed", "escape", true),
    ("orbital period", "orbit", true),
    ("length of year", "orbit", false),
    ("year length", "orbit", false),
    ("rotation period", "rotation", true),
    ("rotational period", "rotation", true),
    ("length of day", "daylen", false),
    ("day length", "daylen", false),
    ("number of moons", "moons", true),
    ("moons", "moons", false),
    ("mean temperature", "temperature", false),
    ("surface temperature", "temperature", false),
    ("average temperature", "temperature", false),
    ("temperature", "temperature", false),
    ("orbital eccentricity", "ecc", true),
    ("eccentricity", "ecc", false),
    ("orbital inclination", "incl", true),
    ("axial tilt", "tilt", true),
    ("obliquity", "tilt", false),
    ("tilt", "tilt", false),
    ("atmospheric pressure", "pressure", false),
    ("surface pressure", "pressure", false),
    ("perihelion", "perihelion", false),
    ("aphelion", "aphelion", false),
    ("albedo", "albedo", false),
    ("luminosity", "luminosity", false),
    ("orbital velocity", "orbvel", true),
    ("orbital speed", "orbvel", true),
];

const LEAD: &[&str] = &[
    "what", "whats", "which", "is", "are", "was", "were", "tell", "me", "show", "give", "find", "get", "please", "do", "does", "did", "you", "know", "can", "current", "currently", "latest",
    "present", "total", "average", "value", "of", "in", "for", "on", "at", "a", "an", "how", "much", "many", "has", "have", "about", "it", "there", "be", "estimated", "approximate", "country",
    "city", "look", "up", "compare", "compute", "calculate", "from",
];
const TAIL: &[&str] = &["now", "today", "please", "is", "are", "was", "were", "of", "in", "have", "has", "does", "right", "currently", "for", "country", "on", "do", "a", "an", "what", "there", "like", "as"];

/// Words a mathematics question may hold where a name would stand.
const MATHS: &[&str] = &[
    "cube", "cone", "sphere", "circle", "square", "triangle", "ellipse", "cylinder", "rectangle", "function", "curve", "region", "matrix", "set", "group", "sample", "variance", "deviation", "normal",
    "distribution", "convergence", "series", "wave", "sine", "sin", "cos", "tan", "gains", "letter", "letters", "polygon", "pyramid", "hexagon", "pentagon", "torus", "disk", "ball", "sector",
    "parabola", "hyperbola", "model", "bacteria", "rabbits", "growth", "object", "body", "particle", "string", "rod", "x", "y", "n", "f", "p",
];

#[derive(Clone)]
struct Words {
    /// normalised word, and which piece of the original it came from
    w: Vec<(String, usize)>,
    raw: Vec<String>,
    /// whether a comma followed it
    comma: Vec<bool>,
}

impl Words {
    fn new(s: &str) -> Words {
        let raw: Vec<String> = s.split_whitespace().map(|t| t.trim_end_matches(['?', '!', ',', ';', ':']).to_string()).collect();
        let w = raw.iter().enumerate().flat_map(|(i, t)| norm(t).split(' ').filter(|x| !x.is_empty()).map(|x| (x.to_string(), i)).collect::<Vec<_>>()).collect();
        let comma = s.split_whitespace().map(|t| t.ends_with(',')).collect();
        Words { w, raw, comma }
    }
    fn text(&self) -> String {
        self.join(0, self.w.len())
    }
    fn join(&self, a: usize, b: usize) -> String {
        self.w[a..b].iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(" ")
    }
    fn original(&self, a: usize, b: usize) -> String {
        let mut at: Vec<usize> = self.w[a..b].iter().map(|x| x.1).collect();
        at.dedup();
        at.iter().map(|&i| self.raw[i].as_str()).collect::<Vec<_>>().join(" ")
    }
    fn trim(&self, mut a: usize, mut b: usize) -> (usize, usize) {
        // "atomic number of In": an element, not a filler word
        if b > a && b == self.w.len() && b > 1 && matches!(self.raw[self.w[b - 1].1].as_str(), "In" | "At" | "Be" | "As") {
            return (b - 1, b);
        }
        while a < b && LEAD.contains(&self.w[a].0.as_str()) {
            a += 1;
        }
        while a < b && TAIL.contains(&self.w[b - 1].0.as_str()) {
            b -= 1;
        }
        (a, b)
    }
    fn find(&self, phrase: &str) -> Option<(usize, usize)> {
        let p: Vec<&str> = phrase.split(' ').collect();
        (0..(self.w.len() + 1).saturating_sub(p.len())).find(|&i| p.iter().enumerate().all(|(k, x)| self.w[i + k].0 == *x)).map(|i| (i, i + p.len()))
    }
    fn cut(&mut self, a: usize, b: usize) {
        self.w.drain(a..b);
    }
}

/// Answers a question about constants, elements, compounds, reactions, planets, countries or
/// cities. `None`: not a question for this crate. `Some(Err)`: ours, but it can't be answered,
/// with the reason and near misses. Never panics; the work is bounded for any input.
pub fn ask(text: &str) -> Option<Result<FactAnswer, String>> {
    let mut t = text.trim();
    if t.is_empty() || t.len() > 2000 {
        return None;
    }
    const POLITE: [&str; 14] = [
        "hey", "hi", "hello", "please", "can you tell me", "could you tell me", "can you show me", "do you know", "i want to know", "i would like to know", "i'd like to know", "i need to know", "i need", "search for",
    ];
    while let Some(r) = strip_word(t, &POLITE).or(t.get(..3).filter(|h| h.eq_ignore_ascii_case("hi,")).map(|_| &t[3..])) {
        t = r.trim_start();
    }
    let tidy = chem::tidy(t);
    if let Some((a, b)) = chem::find_arrow(&tidy) {
        // "10 g NaCl -> moles" is a conversion
        if matches!(tidy[b..].trim(), "mol" | "moles" | "g" | "grams" | "kg" | "atoms" | "molecules") {
            return amount(&format!("{} to {}", &tidy[..a], &tidy[b..]));
        }
        return equation(&tidy);
    }
    if t.len() > 300 {
        return None;
    }
    if let Some(r) = strip_word(&tidy, &["balance the equation", "balance equation", "balance"]) {
        let sides = chem::split_side(r);
        let ours = sides.len() > 1 && sides.iter().all(|s| chem::resolve(&chem::split_coefficient(s).1).is_ok());
        return ours.then(|| Err("Write the products too, after an arrow: C3H8 + O2 -> CO2 + H2O".into()));
    }
    if t.contains(['=', '|', ';', '"', '\\', '_', '@', '#', '<', '>', '~', '$']) {
        return None;
    }
    // There are towns called River and Lake City, and nobody means them by this
    if let Some(x) = strip_word(t, &["where is the", "where is a", "where is"]).filter(|x| ["river", "lake", "mountain", "island", "city", "town", "village", "street", "beach"].contains(&x.trim().trim_end_matches('?').to_lowercase().as_str())) {
        return Some(Err(format!("Which {}? Add its name", x.trim().trim_end_matches('?').to_lowercase())));
    }
    if let Some(r) = amount(t) {
        return Some(r);
    }
    let mut w = Words::new(t);
    if w.w.is_empty() || w.w.len() > 25 {
        return None;
    }
    if w.w.iter().any(|x| matches!(x.0.as_str(), "eu" | "european" | "euro" | "eurozone" | "schengen")) {
        if let Some(r) = crate::unions::ask(&w.text()) {
            return Some(r);
        }
    }
    if let Some(r) = constant_question(&w) {
        return Some(r);
    }
    let mut short = w.clone();
    if let Some(u) = trailing_unit(&mut short) {
        if let Some(r) = constant_question(&short) {
            return Some(r.map(|mut a| {
                a.notes.extend(asked_unit(&u, a.value.as_ref()));
                a
            }));
        }
    }
    if let Some(r) = distance(&w) {
        return r;
    }
    if let Some(r) = share(&w) {
        return Some(r);
    }
    if let Some(r) = ranking(&w) {
        return Some(r);
    }
    rewrite(&mut w);
    if let Some(r) = element_by_number(&w) {
        return Some(r);
    }
    // the longest phrase wins, then the one with the longest text
    let hit = PHRASES.iter().filter_map(|p| Some((p, w.find(p.0)?))).max_by_key(|(p, (a, b))| (b - a, p.0.len()));
    match hit {
        Some((p, at)) => property(&w, p, at),
        None => misspelt(&w).or_else(|| bare(&w)),
    }
}

fn strip_word<'a>(s: &'a str, heads: &[&str]) -> Option<&'a str> {
    heads.iter().find_map(|h| {
        let head = s.get(..h.len())?;
        let rest = &s[h.len()..];
        (head.eq_ignore_ascii_case(h) && rest.starts_with([' ', ':'])).then(|| rest.trim_start_matches([' ', ':']))
    })
}

// ---------------------------------------------------------------- everyday wordings

/// "how many people live in X" and friends, turned into "population X".
fn rewrite(w: &mut Words) {
    const R: &[(&str, &str, &str)] = &[
        ("how many people live in", "", "population"),
        ("how many people are in", "", "population"),
        ("how many people are there in", "", "population"),
        ("how many people does", "have", "population"),
        ("how big is", "", "size"),
        ("how large is", "", "size"),
        ("how heavy is", "", "mass"),
        ("how massive is", "", "mass"),
        ("how much does", "weigh", "mass"),
        ("how dense is", "", "density"),
        ("how hot is", "", "temperature"),
        ("how cold is", "", "temperature"),
        ("how warm is", "", "temperature"),
        ("how strong is gravity on", "", "gravity"),
        ("how many moons does", "have", "moons"),
        ("how many moons has", "", "moons"),
        ("how long is a year on", "", "orbital period"),
        ("how long is one year on", "", "orbital period"),
        ("how long is a day on", "", "length of day"),
        ("how long is one day on", "", "length of day"),
        ("how long do people live in", "", "life expectancy"),
        ("how rich is", "", "gdp per capita"),
        ("where is", "", "continent"),
        ("where is", "located", "continent"),
        ("when was", "discovered", "discovery"),
        ("what language is spoken in", "", "language"),
        ("what languages are spoken in", "", "languages"),
        ("what language do they speak in", "", "language"),
        ("what language do people speak in", "", "language"),
        ("what currency does", "use", "currency"),
        ("what money does", "use", "currency"),
        ("which countries border", "", "borders"),
        ("what countries border", "", "borders"),
        ("what countries does", "border", "borders"),
        ("at what temperature does", "melt", "melting point"),
        ("at what temperature does", "boil", "boiling point"),
        ("at what temperature does", "freeze", "freezing point"),
        ("what is symbol for", "", "symbol"),
        ("how many protons does", "have", "atomic number"),
        ("how many protons are in", "", "atomic number"),
        ("how many electrons does", "have", "atomic number"),
        ("how populous is", "", "population"),
        ("how populated is", "", "population"),
    ];
    if let (Some((a, _)), Some((k, end))) = (w.find("gdp").or(w.find("gni")).or(w.find("co2 emissions")), w.find("per capita").or(w.find("per person"))) {
        if end == w.w.len() && k > a + 2 {
            let tail: Vec<_> = w.w.drain(k..).collect();
            let at = a + if w.w[a].0 == "co2" { 2 } else { 1 };
            w.w.splice(at..at, tail);
        }
    }
    let hit = R.iter().filter(|r| w.find(r.0).is_some_and(|x| x.0 == 0) && (r.1.is_empty() || w.w.last().is_some_and(|x| x.0 == r.1))).max_by_key(|r| r.0.len() + 100 * !r.1.is_empty() as usize);
    let Some((head, tail, to)) = hit else { return };
    if !tail.is_empty() {
        w.w.pop();
    }
    let n = head.split(' ').count();
    let at = w.w[0].1;
    // "how big": land for a country, radius for a planet
    let to = if *to == "size" {
        let (a, b) = w.trim(n.min(w.w.len()), w.w.len());
        if names::body(&w.join(a, b)).is_some() { "radius" } else { "area" }
    } else {
        to
    };
    w.w.splice(0..n.min(w.w.len()), to.split(' ').map(|x| (x.to_string(), at)));
}

// ---------------------------------------------------------------- one property of one or more things

/// Every kind of thing the words can name, for this key.
fn things(key: &str, words: &str, original: &str) -> Result<Vec<Thing>, String> {
    let mut v = Vec::new();
    let n = norm(words);
    let only = |k: &str| n.starts_with(&format!("{k} ")) || n.ends_with(&format!(" {k}"));
    if supports(key, 'b') && !only("element") {
        v.extend(names::body(words).map(Thing::Body));
    }
    if supports(key, 'e') && !only("planet") {
        let gas = if matches!(key, "density" | "mp" | "bp" | "state") { n.strip_suffix(" gas") } else { None };
        let e = names::element(gas.unwrap_or(words), original, true);
        // "co" and "hf" may be cobalt and hafnium or carbon monoxide and hydrogen fluoride
        if let Some(e) = e.filter(|e| supports(key, 'x') && e.symbol != original && !chem::is_element_name(e.name, original) && e.symbol.eq_ignore_ascii_case(original)) {
            let (f, _) = chem::resolve(original)?;
            if f.atoms.len() == 1 {
                v.push(Thing::Element(e));
            }
        } else {
            v.extend(e.map(Thing::Element));
        }
    }
    if supports(key, 'c') {
        v.extend(names::country(words)?.map(Thing::Country));
    }
    if supports(key, 't') && v.is_empty() {
        v.extend(names::city(original)?.map(Thing::City));
    }
    if supports(key, 'x') && v.is_empty() {
        if let Ok((f, mut note)) = chem::resolve(original) {
            if let Some(e) = elements().iter().find(|e| f.atoms.len() > 1 && e.symbol != original && e.symbol.eq_ignore_ascii_case(original)) {
                note = Some(format!("Capital letters matter: {original} is a compound, {} is {}", e.symbol, e.name));
            }
            v.push(Thing::Compound(f, note));
        }
    }
    Ok(v)
}

fn one_thing(key: &str, words: &str, original: &str) -> Result<Option<Thing>, String> {
    let mut v = things(key, words, original)?;
    if v.len() > 1 {
        if key == "mass" {
            return Ok(Some(v.remove(0))); // "mass of mercury": the planet; an element has an atomic weight
        }
        let n = original.trim();
        return Err(format!("{n} is a planet and an element. Ask for 'planet {n}' or 'element {n}'."));
    }
    Ok(v.pop())
}

fn label(key: &str) -> String {
    let long = match key {
        "z" => "atomic number",
        "weight" => "atomic weight",
        "molar" => "molar mass",
        "mp" => "melting point",
        "bp" => "boiling point",
        "en" => "electronegativity",
        "config" => "electron configuration",
        "size" => "size",
        k => indicator(k).map_or(k, |i| i.name),
    };
    long.into()
}

/// Names that would have worked, close to what was typed. The `cities` are a pack, and are looked through only where a figure
/// was asked for, not for every word that is still being typed.
fn suggestions(key: &str, words: &str, cities: bool) -> Vec<String> {
    let mut all: Vec<&str> = Vec::new();
    if supports(key, 'c') {
        all.extend(countries().iter().flat_map(|c| c.names.iter().copied()));
    }
    if supports(key, 'e') {
        all.extend(elements().iter().map(|e| e.name));
    }
    if supports(key, 'b') {
        all.extend(names::BODIES);
    }
    if supports(key, 'x') {
        all.extend(substances().iter().flat_map(|s| s.names.iter().copied()));
    }
    let mut near = names::nearest(words, all.into_iter());
    if cities && near.is_empty() && supports(key, 't') {
        near = names::nearest_city(words, |c| c.population.len() > 6);
    }
    near.into_iter().map(String::from).collect()
}

/// "carbon-14", "iron-56": an isotope, when the first part is an element.
fn isotope(s: &str) -> Option<String> {
    let (n, a) = s.rsplit_once(['-', ' '])?;
    let e = elements().iter().find(|e| chem::is_element_name(e.name, n) || e.symbol == n)?;
    let ok = a.len() < 4 && a.parse::<u32>().is_ok_and(|a| a >= e.z as u32);
    ok.then(|| format!("{}-{a} is an isotope. The tables here have elements as they are found, the normal mixture of isotopes: ask for {} alone.", e.name, e.name))
}

fn unknown(key: &str, original: &str, near: &[String]) -> String {
    if let Some(s) = isotope(original).filter(|_| supports(key, 'e')) {
        return s;
    }
    if supports(key, 'c') {
        if let Some(p) = names::part_of(original) {
            return format!("{original} is {p}.");
        }
        if let Some(b) = names::body(original) {
            return format!("{} isn't a country. The {} here is for countries only.", article(b).replacen("the", "The", 1), label(key));
        }
    }
    let kind = if supports(key, 'c') {
        if supports(key, 't') { "country, territory, city or town of 15,000 people" } else { "country or territory" }
    } else if supports(key, 'x') {
        "formula or substance"
    } else if supports(key, 'e') && supports(key, 'b') {
        "element, planet or large moon"
    } else if supports(key, 'e') {
        "element"
    } else {
        "planet or large moon"
    };
    let mut s = format!("I don't know a {kind} called '{original}'.");
    if supports(key, 'x') && near.is_empty() && original.len() < 6 && original.chars().all(|c| c.is_ascii_lowercase()) {
        s += " If it is a formula, capital letters matter: NaCl, not nacl.";
    }
    if kind.starts_with('e') {
        s = s.replacen(" a e", " an e", 1);
    }
    if !near.is_empty() {
        s += &format!(" Did you mean {}?", near.join(" or "));
    }
    s
}

fn years(w: &mut Words) -> (Vec<i32>, bool) {
    let mut ys = Vec::new();
    let mut span = false;
    let mut i = 0;
    while i < w.w.len() {
        let t = w.w[i].0.clone();
        let y = t.parse::<i32>().ok().filter(|y| t.len() == 4 && *y >= 1000);
        if let Some(y) = y {
            ys.push(y);
            let mut a = i;
            while a > 0 && matches!(w.w[a - 1].0.as_str(), "in" | "from" | "between" | "to" | "and" | "since" | "until" | "year" | "during" | "for" | "of") {
                span |= matches!(w.w[a - 1].0.as_str(), "from" | "between" | "since" | "until");
                a -= 1;
            }
            w.cut(a, i + 1);
            i = a;
        } else {
            i += 1;
        }
    }
    for p in ["over time", "over years", "by year", "history", "historical", "trend", "timeline", "each year", "per year"] {
        if let Some((a, b)) = w.find(p) {
            w.cut(a, b);
            span = true;
        }
    }
    (ys, span)
}

/// Takes "in celsius" off the end.
fn trailing_unit(w: &mut Words) -> Option<String> {
    const UNITS: [&str; 48] = [
        "thousands", "millions", "billions",
        "m/s", "km/s", "mph", "km/h", "m/s2", "g/cm3", "kg/m3", "kg/mol", "ev", "mev", "joules", "celsius", "kelvin", "fahrenheit", "c", "f", "k", "kg", "kilograms", "grams", "g", "pounds", "lbs", "tons", "tonnes", "km", "kilometers", "kilometres", "miles", "meters", "metres", "feet",
        "hours", "days", "years", "months", "dollars", "usd", "euros", "euro", "percent", "km2", "acres", "hectares", "g/mol",
    ];
    let n = w.w.len();
    // "km/s" is one word as typed and two once normalised
    if let Some(k) = (1..n).find(|&k| n - k <= 3 && w.w[k - 1].0 == "in" && w.w[k].1 == w.w[n - 1].1) {
        let u = w.raw[w.w[k].1].to_lowercase().replace('^', "");
        if k >= 2 && UNITS.contains(&u.as_str()) {
            w.cut(k - 1, n);
            return Some(u);
        }
    }
    if n >= 3 && w.w[n - 2].0 == "in" && (UNITS.contains(&w.w[n - 1].0.as_str())) {
        let u = w.w[n - 1].0.clone();
        w.cut(n - 2, n);
        return Some(u);
    }
    if n >= 4 && w.w[n - 3].0 == "in" && matches!((w.w[n - 2].0.as_str(), w.w[n - 1].0.as_str()), ("square", "miles" | "kilometers" | "kilometres" | "km") | ("us", "dollars") | ("degrees", "celsius" | "fahrenheit")) {
        let u = if w.w[n - 2].0 == "degrees" { w.w[n - 1].0.clone() } else { w.join(n - 2, n) };
        w.cut(n - 3, n);
        return Some(u);
    }
    None
}

/// From a unit of ours to one asked for: the exact factor. A ton of a mountain or a bridge is a metric one.
fn factor(own: &str, u: &str) -> Option<Rat> {
    let read = |u: &str| unit::unit(&match u { "tons" => "tonne", "square miles" => "mi^2", u => u }.replace("m2", "m^2").replace("m3", "m^3"));
    let (a, b) = (read(own)?, read(u)?);
    let plain = |u: &unit::Unit| u.zero.is_zero() && u.pi == 0 && u.coin.is_none();
    (a.dim == b.dim && a.dim != unit::NONE && plain(&a) && plain(&b)).then(|| &a.factor / &b.factor)
}

/// The answer in the unit asked for, or that it isn't converted.
fn asked_unit(u: &str, v: Option<&Value>) -> Option<String> {
    let v = v.filter(|v| !v.unit.is_empty())?;
    let own = v.unit.to_lowercase().replace('^', "");
    let same = match u {
        "celsius" | "c" => own == "k" || own == "°c",
        "kelvin" | "k" => own == "k",
        "kilograms" => own == "kg",
        "grams" => own == "g",
        "kilometers" | "kilometres" => own == "km",
        "meters" | "metres" => own == "m",
        "dollars" | "usd" | "us dollars" => own == "us$",
        "percent" => own == "%",
        "square kilometers" | "square kilometres" | "square km" => own == "km2",
        "years" | "days" | "hours" => own.starts_with(&u[..1]),
        u => own == u,
    };
    if same {
        return None;
    }
    if let Some(k) = factor(&own, u) {
        let x = v.scale(&k, &u.replace("km2", "km^2").replace("m3", "m^3"));
        if !x.is_exact() {
            // sources far apart would leave one digit; the figure itself has more
            let digits = (magnitude(&x.mid) + x.places() + 1).clamp(3, 30) as usize;
            return Some(format!("That is about {}.", with_unit(&number(&x.mid, digits), &x.unit)));
        }
        // an exact figure may still need more digits than anyone wants
        let whole = (&x.mid * &pow10(14 - magnitude(&x.mid))).is_int();
        return Some(format!("That is {}{}.", if whole { "" } else { "about " }, with_unit(&plain(&x.mid, if whole { 15 } else { 8 }), &x.unit)));
    }
    if let Some(k) = match u {
        "thousands" => Some(3),
        "millions" => Some(6),
        "billions" => Some(9),
        _ => None,
    } {
        return Some(format!("That is {} {} {}.", plain(&(&v.mid * &pow10(-k)), 4), u.trim_end_matches('s'), v.unit));
    }
    let zero = Rat::frac(27315, 100);
    if matches!(u, "fahrenheit" | "f") && matches!(own.as_str(), "k" | "°c") {
        let c = if own == "k" { &v.mid - &zero } else { v.mid.clone() };
        return Some(format!("That is {} °F.", plain(&(&(&c * &Rat::frac(9, 5)) + &Rat::from(32)), 6)));
    }
    if matches!(u, "kelvin" | "k") && own == "°c" {
        return Some(format!("That is {} K.", plain(&(&v.mid + &zero), 6)));
    }
    Some(format!("You asked for {u}. The figure is given in {}, and isn't converted here.", v.unit))
}

fn property(w: &Words, p: &(&str, &str, bool), at: (usize, usize)) -> Option<Result<FactAnswer, String>> {
    let (_, key, strong) = *p;
    let key = match key {
        "life" if ["women", "woman", "females", "female", "girls"].iter().any(|x| w.find(x).is_some()) => "lifef",
        "life" if ["men", "man", "males", "male", "boys"].iter().any(|x| w.find(x).is_some()) => "lifem",
        k => k,
    };
    let mut w = w.clone();
    // "capital of", "population in": someone is naming a thing
    let named = w.w.get(at.1).is_some_and(|x| matches!(x.0.as_str(), "of" | "in" | "for" | "on"));
    let compare = w.find("compare").is_some() || w.find("comparison").is_some();
    w.w.splice(at.0..at.1, [("\u{1}".to_string(), 0)]);
    // "mass of the sun vs mass of the earth"
    while let Some((a, b)) = w.find(p.0) {
        w.cut(a, b);
    }
    if let (Some((a, b)), true) = (w.find("around sun"), matches!(key, "orbit" | "orbvel")) {
        w.cut(a, b);
    }
    if key.len() > 4 && key.starts_with("life") {
        w.w.retain(|x| !["women", "woman", "females", "female", "girls", "men", "man", "males", "male", "boys"].contains(&x.0.as_str()));
    }
    let unit = trailing_unit(&mut w);
    let (ys, span) = if supports(key, 'c') { years(&mut w) } else { (vec![], false) };
    let k = w.w.iter().position(|x| x.0 == "\u{1}")?;
    let (l, r) = (w.trim(0, k), w.trim(k + 1, w.w.len()));
    let (a, b) = match (l.0 < l.1, r.0 < r.1) {
        (true, false) => l,
        (false, true) => r,
        _ => return None,
    };
    let (words, original) = (w.join(a, b), w.original(a, b));
    let original = clean_original(&original);
    if words.contains('\u{1}') {
        return None;
    }
    let (key, extra) = match key {
        "infant" => {
            let c = names::country(&words).ok()??;
            return Some(Err(format!("The data here has deaths under the age of five, not under one. Ask for 'child mortality of {}'.", c.names[0])));
        }
        "official" => {
            let c = names::country(&words).ok()??;
            return Some(Err(format!("The data here lists the languages in use, without saying which are official. Ask for 'languages of {}'.", c.names[0])));
        }
        "co2total" => ("co2", Some("Per person; the country's total isn't in the data here.")),
        k => (k, None),
    };
    let done = |r: Result<FactAnswer, String>| {
        Some(r.map(|mut a| {
            if let Some(u) = &unit {
                a.notes.extend(asked_unit(u, a.value.as_ref()));
            }
            a.notes.extend(extra.map(String::from));
            a
        }))
    };
    // "glucose (C6H12O6)": the same thing once more in brackets
    if let Some((n, r)) = original.strip_suffix(')').and_then(|o| o.split_once(" (")) {
        let one = |t: &str| one_thing(key, &t.to_lowercase(), t).ok().flatten();
        if let (Some(a), Some(b)) = (one(n.trim()), one(r.trim())) {
            if same(&a, &b) {
                return done(fact(key, &a, ys.first().copied()));
            }
        }
    }
    match one_thing(key, &words, &original) {
        Err(e) => return Some(Err(e)),
        Ok(Some(t)) => {
            if let (Thing::Country(c), Some(i)) = (&t, indicator(key)) {
                let single = ys.len() == 1 && !span;
                if span || ys.len() > 1 {
                    return done(series_fact(i, c, ys.iter().min().copied(), if ys.len() > 1 { ys.iter().max().copied() } else { None }));
                }
                return done(fact(key, &t, if single { Some(ys[0]) } else { None }));
            }
            if let (Thing::Element(e), "mass", true) = (&t, key, words.ends_with(" atom")) {
                return done(atom_mass(e));
            }
            if !ys.is_empty() || span {
                return Some(Err("The figures here for that have no year-by-year record.".into()));
            }
            return done(fact(key, &t, None));
        }
        Ok(None) => {}
    }
    // several things?
    if let Some(list) = split_list(&w, a, b) {
        if let Some(x) = ["total", "average", "combined", "sum"].iter().find(|x| w.find(x).is_some()) {
            let known = list.iter().any(|(n, o)| one_thing(key, n, &clean_original(o)).is_ok_and(|t| t.is_some()));
            return known.then(|| Err(format!("I can compare these, but not work out a {x}. Leave out '{x}' to see the figures side by side.")));
        }
        let found: Vec<Option<Thing>> = list.iter().map(|(n, o)| one_thing(key, n, &clean_original(o)).ok().flatten()).collect();
        if found.iter().all(Option::is_some) {
            if ys.len() > 1 || span {
                return Some(Err("Comparing over several years isn't available. Ask for one year, or for one country over time.".into()));
            }
            // "calcium phosphate, Ca3(PO4)2" is one thing with two names, and nothing is compared with itself
            let mut all: Vec<Thing> = vec![];
            for t in found.into_iter().flatten() {
                if !all.iter().any(|x| same(x, &t)) {
                    all.push(t);
                }
            }
            if let [t] = &all[..] {
                return done(fact(key, t, ys.first().copied()));
            }
            return done(comparison(key, &all, ys.first().copied()));
        }
        if found.iter().any(Option::is_some) && (strong || compare) {
            let i = found.iter().position(Option::is_none)?;
            return Some(Err(unknown(key, &list[i].1, &suggestions(key, &list[i].0, true))));
        }
    }
    let ws: Vec<&str> = words.split(' ').collect();
    if ws.iter().any(|x| MATHS.contains(x)) || original.contains(['(', '[', '{', '^', '+', '*', '/']) && !supports(key, 'x') {
        return None;
    }
    if let Some(e) = isotope(&original).filter(|_| strong && supports(key, 'e')) {
        return Some(Err(e));
    }
    let near = if words.len() >= 4 { suggestions(key, &words, strong) } else { vec![] };
    let plain_words = ws.len() <= 4 && ws.iter().all(|x| x.chars().all(char::is_alphabetic));
    if key == "mass" || key == "density" || key == "mp" || key == "bp" || key == "state" {
        if let (Some(s), true) = (chem::named(&words), plain_words) {
            return Some(Err(if key == "mass" {
                format!("How much {}? Ask for its molar mass, or the mass of an amount such as 2 mol of {}.", s.names[0], s.names[0])
            } else {
                format!("The tables here have the {} of elements only, not of {}.", label(key), s.names[0])
            }));
        }
    }
    if supports(key, 'x') && strong && (named || !near.is_empty() || !plain_words) {
        let e = match chem::resolve(&original) {
            Err(e) if isotope(&original).is_none() && (!plain_words || original.chars().any(|c| c.is_ascii_digit()) || (original.len() < 6 && original.chars().any(|c| c.is_ascii_uppercase()))) => e,
            _ => unknown(key, &original, &[]),
        };
        return Some(Err(if near.is_empty() { e } else { format!("{e} Did you mean {}?", near.join(" or ")) }));
    }
    if (strong && plain_words && named) || (!near.is_empty() && words.len() >= 5 && plain_words) {
        return Some(Err(unknown(key, &original, &near)));
    }
    None
}

/// Joined-up spelling of the entity, as typed, without a possessive or a leading article.
fn clean_original(s: &str) -> String {
    let mut s = s.trim();
    for e in ["'s", "\u{2019}s"] {
        s = s.strip_suffix(e).unwrap_or(s);
    }
    for a in ["the ", "The ", "a ", "an "] {
        s = s.strip_prefix(a).unwrap_or(s);
    }
    s.into()
}

fn split_list(w: &Words, a: usize, b: usize) -> Option<Vec<(String, String)>> {
    let mut out = Vec::new();
    let mut s = a;
    for i in a..=b {
        let comma = i > a && i < b && {
            let j = w.w[i - 1].1;
            j != w.w[i].1 && i > s && w.comma[j]
        };
        let sep = i == b || matches!(w.w[i].0.as_str(), "and" | "vs" | "versus" | "or" | "with");
        if sep || comma {
            let (x, y) = w.trim(s, i);
            if x < y {
                out.push((w.join(x, y), w.original(x, y)));
            }
            s = if sep { i + 1 } else { i };
        }
    }
    (2..=12).contains(&out.len()).then_some(out)
}

/// Two names of one thing: iron and Fe, water and H2O. Two countries are never one.
fn same(a: &Thing, b: &Thing) -> bool {
    match (a, b) {
        (Thing::Country(a), Thing::Country(b)) => a.names[0] == b.names[0],
        (Thing::Element(a), Thing::Element(b)) => a.name == b.name,
        (Thing::Body(a), Thing::Body(b)) => a == b,
        (Thing::Compound(a, _), Thing::Compound(b, _)) => a.text == b.text,
        _ => false,
    }
}
fn comparison(key: &str, ts: &[Thing], year: Option<i32>) -> Result<FactAnswer, String> {
    let facts: Vec<FactAnswer> = ts.iter().map(|t| fact(key, t, year)).collect::<Result<_, _>>()?;
    let name = |t: &Thing| match t {
        Thing::Country(c) => c.names[0].to_string(),
        Thing::City(c) => c.name.to_string(),
        Thing::Element(e) => e.name.to_string(),
        Thing::Body(b) => article(b),
        Thing::Compound(f, _) => f.text.clone(),
    };
    let r = &facts[0].reading;
    let what = r.strip_suffix(&format!(" of {}", name(&ts[0]))).or(r.split(" of ").next()).unwrap_or("").to_string();
    let reading = format!("{what}: {}", ts.iter().map(name).collect::<Vec<_>>().join(", "));
    let mut a = FactAnswer::new("comparison", reading, String::new(), Status::Derived, "The figures are sourced; the comparison is worked out from their ranges.");
    a.table = Some(Table {
        columns: vec!["".into(), what.clone(), "valid".into()],
        rows: ts.iter().zip(&facts).map(|(t, f)| vec![name(t), f.text.clone(), f.valid.clone()]).collect(),
    });
    let mut order: Vec<usize> = (0..ts.len()).filter(|&i| facts[i].value.is_some()).collect();
    if order.len() == ts.len() && facts.iter().all(|f| f.value.as_ref().unwrap().unit == facts[0].value.as_ref().unwrap().unit) {
        let v = |i: usize| facts[i].value.as_ref().unwrap();
        order.sort_by(|&i, &j| v(j).mid.cmp(&v(i).mid));
        let (hi, lo) = (order[0], order[order.len() - 1]);
        let settled = v(hi).lo > v(lo).hi;
        // 30 °C isn't twice as hot as 15 °C
        a.text = match v(hi).div(v(lo), "").filter(|_| v(lo).unit != "°C") {
            Some(r) if v(lo).lo > Rat::zero() && settled => {
                let t = format!("{} has {} times the {what} of {}", name(&ts[hi]), times(&r), name(&ts[lo]));
                a.value = Some(r);
                a.range_means = "from the ranges of the two figures".into();
                t
            }
            _ if settled => format!("{} is highest and {} lowest", name(&ts[hi]), name(&ts[lo])),
            _ => "too close to call: the ranges of the figures overlap".into(),
        };
        if indicator(key).is_some_and(|i| matches!(i.key, "gdp" | "gdppc" | "gni" | "exchange")) {
            a.notes.push("Money is converted at market exchange rates, which move from year to year.".into());
        }
    } else {
        a.text = ts.iter().zip(&facts).map(|(t, f)| format!("{}: {}", name(t), f.text)).collect::<Vec<_>>().join("; ");
        a.status = Status::Sourced;
        a.reason = "Read from the sources named below; Quod can't check them against the world.".into();
    }
    if facts.iter().any(|f| f.status == Status::Estimate) {
        a.status = Status::Estimate;
        a.reason = "One of the figures is itself an estimate: see its notes.".into();
        for n in facts.iter().filter(|f| f.status == Status::Estimate).map(|f| &f.reason) {
            if !a.notes.contains(n) {
                a.notes.push(n.clone());
            }
        }
    }
    let mut dates: Vec<&str> = facts.iter().map(|f| f.valid.as_str()).collect();
    dates.sort_unstable();
    dates.dedup();
    if dates.len() > 1 {
        a.notes.push(format!("The figures are for different dates: {}.", dates.join(", ")));
    }
    a.valid = dates.join(", ");
    a.receipts = facts.into_iter().flat_map(|f| f.receipts).collect();
    Ok(a)
}

// ---------------------------------------------------------------- names alone, slips in the property

/// "popluation of France": the thing is known and the property nearly is.
fn misspelt(w: &Words) -> Option<Result<FactAnswer, String>> {
    let k = w.w.iter().rposition(|x| matches!(x.0.as_str(), "of" | "in"))?;
    let (l, r) = (w.trim(0, k), w.trim(k + 1, w.w.len()));
    if l.0 >= l.1 || r.0 >= r.1 || l.1 - l.0 > 3 {
        return None;
    }
    let p = w.join(l.0, l.1);
    if p.len() < 5 || MATHS.contains(&p.as_str()) {
        return None;
    }
    let near = names::nearest(&p, PHRASES.iter().map(|x| x.0));
    let hit = near.iter().find(|n| {
        let key = PHRASES.iter().find(|x| x.0 == **n).unwrap().1;
        one_thing(key, &w.join(r.0, r.1), &clean_original(&w.original(r.0, r.1))).is_ok_and(|t| t.is_some())
    })?;
    Some(Err(format!("I don't know '{p}'. Did you mean '{hit} of {}'?", clean_original(&w.original(r.0, r.1)))))
}

fn card(mut a: FactAnswer, facts: Vec<(&str, Result<FactAnswer, String>)>) -> FactAnswer {
    let mut rows = Vec::new();
    for (n, f) in facts {
        if let Ok(f) = f {
            rows.push(vec![n.to_string(), f.text, f.valid]);
            for r in f.receipts {
                if !a.receipts.iter().any(|x| x.source == r.source && x.claim == r.claim) {
                    a.receipts.push(r);
                }
            }
        }
    }
    a.table = Some(Table { columns: vec!["".into(), "".into(), "valid".into()], rows });
    a
}

/// The whole input is the name of a thing, and nothing else.
fn bare(w: &Words) -> Option<Result<FactAnswer, String>> {
    let (a, b) = {
        // "what is gold", "tell me about france"
        let (a, _) = w.trim(0, w.w.len());
        (a, w.w.len())
    };
    if a >= b || b - a > 6 {
        return None;
    }
    let (words, original) = (w.join(a, b), clean_original(&w.original(a, b)));
    const VERBS: [&str; 26] = [
        "integrate", "derivative", "differentiate", "solve", "factor", "simplify", "expand", "plot", "graph", "limit", "sum", "series", "roots", "derive", "integral", "convert", "mean", "median",
        "sqrt", "log", "ln", "exp", "sin", "cos", "tan", "prove",
    ];
    if VERBS.contains(&w.w[a].0.as_str()) || original.contains(['*', '/', '[', '{', '^', '!', '%']) {
        return None;
    }
    let letters = original.chars().all(|c| c.is_alphabetic() || " '-.,\u{2019}".contains(c));
    let capitals = original.chars().filter(|c| c.is_ascii_uppercase()).count();
    if !letters || (words.len() < 4 && !matches!(words.as_str(), "tin" | "sun")) || (capitals > 1 && substances().iter().any(|s| s.formula == original)) {
        // "H2O", "C6H12O6", "NaCl", "UK": only what is in the tables, typed the usual way
        if original.len() < 2 || original.contains(' ') {
            return None;
        }
        if capitals >= 2 && letters {
            if let Ok(Some(c)) = names::country(&words) {
                return Some(Ok(country_card(c)));
            }
        }
        let typed = chem::tidy(&original);
        let s = substances().iter().find(|s| s.formula == typed).or_else(|| {
            // "co2", "h2so4": a digit makes it a formula, not a word
            let mut hits = substances().iter().filter(|s| typed.len() > 2 && s.formula.eq_ignore_ascii_case(&typed) && typed.contains(|c: char| c.is_ascii_digit()));
            hits.next().filter(|a| hits.all(|b| b.formula == a.formula))
        })?;
        return (s.formula.len() >= 3).then(|| compound_card(s.formula, None))?;
    }
    if let Some(b) = names::body(&words) {
        if names::element(&words, "", false).is_some() {
            return Some(Err(format!("{original} is a planet and an element. Ask for 'planet {original}' or 'element {original}'.")));
        }
        return Some(Ok(body_card(b)));
    }
    if let Some(e) = names::element(&words, "", false) {
        return Some(Ok(element_card(e)));
    }
    match names::country(&words) {
        Ok(Some(c)) => return Some(Ok(country_card(c))),
        Err(e) => return Some(Err(e)),
        Ok(None) => {}
    }
    if let Some(s) = chem::named(&words) {
        return compound_card(s.formula, Some(&words));
    }
    None
}

fn country_card(c: &'static Country) -> FactAnswer {
    let t = Thing::Country(c);
    let a = FactAnswer::new("country", c.names[0].into(), if c.is_group() { c.names[0].into() } else { format!("{}: {}", c.names[0], c.continent) }, Status::Sourced, "Read from the sources named below; Quod can't check them against the world.");
    let keys = [
        ("capital", "capital"), ("population", "population"), ("area", "area"), ("GDP", "gdp"), ("GDP per capita", "gdppc"), ("life expectancy", "life"), ("currency", "currency"),
        ("languages", "languages"), ("neighbours", "neighbours"),
    ];
    let mut a = card(a, keys.iter().map(|(n, k)| (*n, fact(k, &t, None))).collect());
    if c.iso2 == "GE" {
        a.notes.push("The country, not the US state.".into());
    }
    a
}

fn element_card(e: &'static Element) -> FactAnswer {
    let t = Thing::Element(e);
    let a = FactAnswer::new("element", format!("the element {}", e.name), format!("{}: element {}, {}", e.name, e.z, e.symbol), Status::Sourced, "Read from the sources named below; Quod can't check them against the world.");
    let keys = [
        ("atomic number", "z"), ("atomic weight", "weight"), ("group", "group"), ("period", "period"), ("electron configuration", "config"), ("family", "category"), ("state", "state"),
        ("melting point", "mp"), ("boiling point", "bp"), ("density", "density"), ("electronegativity", "en"), ("discovery", "discovered"),
    ];
    card(a, keys.iter().map(|(n, k)| (*n, fact(k, &t, None))).collect())
}

fn body_card(b: &'static str) -> FactAnswer {
    let t = Thing::Body(b);
    let a = FactAnswer::new("body", article(b), article(b).replacen("the", "The", 1), Status::Sourced, "Read from the sources named below; Quod can't check them against the world.");
    let keys = [
        ("mass", "mass"), ("mean radius", "radius"), ("density", "density"), ("surface gravity", "gravity"), ("escape velocity", "escape"), ("mean distance from the Sun", "sundistance"),
        ("orbital period", "orbit"), ("rotation period", "rotation"), ("moons", "moons"), ("mean temperature", "temperature"),
    ];
    card(a, keys.iter().map(|(n, k)| (*n, fact(k, &t, None))).collect())
}

fn compound_card(formula: &str, name: Option<&str>) -> Option<Result<FactAnswer, String>> {
    let f = chem::parse_formula(formula).ok()?;
    let known: Vec<&str> = substances().iter().filter(|s| s.formula == formula).map(|s| s.names[0]).collect();
    Some(fact("molar", &Thing::Compound(f.clone(), None), None).map(|mut a| {
        a.reading = name.map_or(f.text.clone(), |n| format!("the substance {n}"));
        a.text = format!("{}{}, {}", name.map_or(String::new(), |n| format!("{n} is ")), f.text, a.text);
        if name.is_none() {
            a.text = format!("{}: {}", known.join(" or "), a.text);
        }
        if let Some((_, Some(n))) = name.and_then(|n| chem::resolve(n).ok()).filter(|x| x.1.as_ref().is_some_and(|n| n.contains("main substance"))) {
            a.notes.push(n);
        }
        if name.is_some() && known.len() > 1 {
            a.notes.push(format!("These share the formula {}: {}.", f.text, known.join(", ")));
        }
        a
    }))
}

// ---------------------------------------------------------------- constants

fn constant_question(w: &Words) -> Option<Result<FactAnswer, String>> {
    let (a, b) = w.trim(0, w.w.len());
    if a >= b || b - a > 12 {
        return None;
    }
    // a constant's own name may start with a word we would trim, so try both
    let t = w.join(a, b);
    let mut forms = vec![t.clone(), w.text()];
    if let Some((x, y)) = t.split_once(" of ") {
        let y = y.strip_prefix("a ").or(y.strip_prefix("an ")).unwrap_or(y);
        forms.push(format!("{y} {x}"));
    }
    if let Some(x) = t.strip_suffix(" value") {
        forms.push(x.into());
    }
    let find = |f: &str| names::constant_index().get(f).copied();
    if let Some(c) = forms.iter().find_map(|f| find(f)) {
        return Some(Ok(constant_fact(c)));
    }
    // "plank constant": only when it says it is a constant
    let ends = t.ends_with("constant") || t.ends_with("constnat") || t.ends_with("number");
    if ends && t.len() >= 12 && b - a >= 2 && b - a <= 4 {
        let near = names::nearest(&t, constants().iter().flat_map(|c| c.names.iter().copied()));
        // another real constant, such as Catalan's, must not be taken for a slip
        if !near.is_empty() && names::distance(&norm(near[0]), &t, 2).is_some() {
            return Some(Err(format!("I don't know the '{}'. Did you mean the {}?", w.original(a, b), near[0])));
        }
    }
    None
}

fn element_by_number(w: &Words) -> Option<Result<FactAnswer, String>> {
    let (a, b) = w.trim(0, w.w.len());
    let t = w.join(a, b);
    for p in ["element with atomic number ", "element has atomic number ", "element number ", "element ", "atomic number "] {
        if let Some(n) = t.strip_prefix(p).and_then(|r| r.parse::<u32>().ok()) {
            return Some(match elements().get((n as usize).wrapping_sub(1)) {
                Some(e) => Ok(element_card(e)),
                None => Err(format!("There is no element {n}: the known ones run from 1 to 118.")),
            });
        }
    }
    for p in ["element with symbol ", "element has symbol ", "element is ", "element with chemical symbol ", "element has chemical symbol "] {
        if t.starts_with(p) {
            let o = w.raw.last()?;
            return Some(match elements().iter().find(|e| e.symbol.eq_ignore_ascii_case(o) || e.name == norm(o)) {
                Some(e) => Ok(element_card(e)),
                None => Err(format!("No element has the symbol '{o}'.")),
            });
        }
    }
    None
}

// ---------------------------------------------------------------- distances

fn distance(w: &Words) -> Option<Option<Result<FactAnswer, String>>> {
    let mut w = w.clone();
    if let Some(u) = trailing_unit(&mut w) {
        return distance(&w).map(|o| {
            o.map(|r| {
                r.map(|mut a| {
                    a.notes.extend(asked_unit(&u, a.value.as_ref()));
                    a
                })
            })
        });
    }
    let t = w.text();
    // "munich hamburg distance" has the word behind the places
    let (start, end) = if let Some((a, b)) = w.find("distance") {
        if a > 0 && b == w.w.len() { (0, a) } else { (b, w.w.len()) }
    } else if t.starts_with("how far is ") || t.starts_with("how far away is ") {
        (w.find("is")?.1, w.w.len())
    } else {
        return None;
    };
    if t.contains("distance between points") {
        return Some(None);
    }
    let rest: Vec<usize> = (start..end).collect();
    let mut parts: Vec<(usize, usize)> = Vec::new();
    let mut s = start;
    for &i in &rest {
        // "Kinshasa, Democratic Republic of the Congo" is one place
        if matches!(w.w[i].0.as_str(), "to" | "from" | "between" | "and") || (i == s && w.w[i].0 == "of") {
            parts.push((s, i));
            s = i + 1;
        }
    }
    parts.push((s, end));
    let mut parts: Vec<(usize, usize)> = parts.into_iter().map(|(a, b)| w.trim(a, b)).filter(|(a, b)| a < b).collect();
    // The manhattan distance is another one, and so is any that a word here does not know
    const SAID: &str = "what what's whats is the a find calculate compute work out give show tell me can you please i want need know approximate approximately average mean shortest straight straight-line line direct air flight flying geographic great circle great-circle as crow flies how many much long far big km kilometres kilometers kilometer miles mile mi m metres meters light years light-years in of and driving road travel actual total exact current";
    if parts.len() == 2 && start > 0 && !(0..start - 1).all(|k| SAID.split(' ').any(|x| x == w.w[k].0)) {
        return None;
    }
    // "mars distance from the sun": what stands before the word is one of the two, and never left out
    if parts.len() == 1 && end == w.w.len() {
        let (a, b) = w.trim(0, w.find("distance").map_or(0, |d| d.0));
        let (a, b) = if a < b && matches!(w.w[b - 1].0.as_str(), "mean" | "average") { w.trim(a, b - 1) } else { (a, b) };
        // "how many km is the distance from ..."
        if a < b && unit::unit(&w.join(a, b)).is_none() {
            parts.push((a, b));
        }
    }
    let name = |p: &(usize, usize)| (w.join(p.0, p.1), clean_original(&w.original(p.0, p.1)));
    // Two places side by side, if there is only one way to cut the words in two
    if let [(a, b)] = parts[..] {
        let cuts: Vec<usize> = (a + 1..b).filter(|k| [(a, *k), (*k, b)].iter().all(|p| matches!(names::city(&name(p).1), Ok(Some(_))))).collect();
        if let [k] = cuts[..] {
            parts = vec![(a, k), (k, b)];
        }
    }
    let two = match parts.as_slice() {
        [a] => (name(a), ("earth".to_string(), "Earth".to_string())),
        [a, b] => (name(a), name(b)),
        _ => return Some(None),
    };
    if let (Some(a), Some(b)) = (names::body(&two.0 .0), names::body(&two.1 .0)) {
        let has = |x: &str| a == x || b == x;
        let other = |x: &str| if a == x { b } else { a };
        return Some(Some(if a == b {
            Err(format!("Both ends are {}.", article(a)))
        } else if has("Moon") && has("Earth") {
            Ok(moon_distance())
        } else if has("Sun") && other("Sun") == "Moon" {
            Err("The Moon travels with the Earth, so its distance from the Sun is the Earth's to within 0.3%. Ask for the distance from the Earth to the Sun.".into())
        } else if has("Sun") {
            body_fact("sundistance", other("Sun"))
        } else if moon_of(a) == Some(b) || moon_of(b) == Some(a) {
            Err(format!("The planet tables here don't have the distance between {} and {}.", article(a), article(b)))
        } else {
            Err(format!("The distance between {} and {} changes all the time as they move. Ask how far each is from the Sun.", article(a), article(b)))
        }));
    }
    if parts.len() != 2 {
        return Some(None);
    }
    let city = |x: &(String, String)| names::city(&x.1);
    Some(match (city(&two.0), city(&two.1)) {
        (Err(e), _) | (_, Err(e)) => Some(Err(e)),
        (Ok(Some(a)), Ok(Some(b))) => Some(Ok(city_distance(&a, &b))),
        (Ok(None), Ok(None)) => None,
        (Ok(a), _) => {
            let x = if a.is_none() { &two.0 } else { &two.1 };
            if let Ok(Some(c)) = names::country(&x.0) {
                return Some(Some(Err(format!("{} is a country; name a city to measure from.", c.names[0]))));
            }
            let near = names::nearest_city(&x.0, |_| true);
            let hint = if near.is_empty() { String::new() } else { format!(" Did you mean {}?", near.join(" or ")) };
            Some(Err(format!("I don't know a town of 15,000 people called '{}'.{hint}", x.1)))
        }
    })
}

// ---------------------------------------------------------------- share of an element in a compound

/// "percent of carbon in CO2", "how much carbon is in glucose"
fn share(w: &Words) -> Option<Result<FactAnswer, String>> {
    let t = w.text();
    const HEADS: [&str; 9] =
        ["mass percent of ", "mass percentage of ", "percent by mass of ", "percentage of ", "percent of ", "mass fraction of ", "how much ", "percent ", "percentage "];
    let head = HEADS.iter().find_map(|h| t.find(h).filter(|i| *i == 0 || t[..*i].split(' ').all(|x| x.is_empty() || LEAD.contains(&x))).map(|i| i + h.len()))?;
    let n = t[..head].split_whitespace().count();
    let k = (n..w.w.len()).find(|&i| w.w[i].0 == "in")?;
    let (a, b) = (w.trim(n, k), w.trim(k + 1, w.w.len()));
    if a.0 >= a.1 || b.0 >= b.1 {
        return None;
    }
    let e = names::element(&w.join(a.0, a.1), &w.original(a.0, a.1), true)?;
    let (f, note) = chem::resolve(&clean_original(&w.original(b.0, b.1))).ok()?;
    let m = match chem::molar_mass(&f) {
        Ok(m) => m,
        Err(x) => return Some(Err(x)),
    };
    let reading = format!("share of the mass of {} that is {}", f.text, e.name);
    let Some((_, _, _, c)) = m.parts.iter().find(|p| p.0 == e.symbol) else {
        // Real gold has traces of other things in it, which its symbol does not tell
        if m.parts.len() == 1 {
            return Some(Err(format!("{} is an element, so by its formula there is no {} in it. How much is in a real piece depends on where it comes from, and is in no table here", f.text, e.name)));
        }
        return Some(Ok(FactAnswer::new("compound", reading, format!("none: {} contains no {}", f.text, e.name), Status::Exact, "Counted from the formula.")));
    };
    if m.parts.len() == 1 {
        return Some(Ok(FactAnswer::new("compound", reading, format!("100%: {} is made of {} only", f.text, e.name), Status::Exact, "Counted from the formula.")));
    }
    // x/(x+y) with x and y in ranges: the ends are at opposite corners
    let hundred = Rat::from(100);
    let rest = (&m.value.lo - &c.lo, &m.value.hi - &c.hi);
    let pct = |x: &Rat, y: &Rat| &(x * &hundred) / &(x + y);
    let v = Value { mid: &(&c.mid * &hundred) / &m.value.mid, lo: pct(&c.lo, &rest.1), hi: pct(&c.hi, &rest.0), unit: "%".into() };
    let mut a = FactAnswer::new("compound", reading, v.show(), Status::Derived, "Added up from IUPAC atomic weights; right for any normal sample if those are.");
    a.steps = vec![format!("{} / {}", c.show(), m.value.show())];
    a.value = Some(v);
    a.range_means = NORMAL.into();
    a.valid = "2024 atomic weights".into();
    a.notes.extend(note);
    a.receipts = fact("molar", &Thing::Compound(f, None), None).map(|x| x.receipts).unwrap_or_default();
    Some(Ok(a))
}

// ---------------------------------------------------------------- rankings

/// Words that add nothing to a ranking question.
const FILLER: [&str; 34] = [
    "by", "with", "that", "all", "ranked", "ranking", "list", "sorted", "order", "world", "worlds", "earth", "people", "populous", "populated", "moons", "sun", "to", "and", "territories", "territory",
    "countries", "country", "nations", "nation", "cities", "planet", "planets", "elements", "element", "solar", "system", "one", "capita",
];
const PLACES: [(&str, &str); 16] = [
    ("north america", "North America"), ("north american", "North America"), ("south america", "South America"), ("south american", "South America"), ("africa", "Africa"), ("african", "Africa"),
    ("asia", "Asia"), ("asian", "Asia"), ("europe", "Europe"), ("european", "Europe"), ("oceania", "Oceania"), ("oceanian", "Oceania"), ("antarctica", "Antarctica"), ("americas", "America"),
    ("america", "America"), ("american", "America"),
];
const ORDINALS: [(&str, &str); 9] =
    [("second", "2nd"), ("third", "3rd"), ("fourth", "4th"), ("fifth", "5th"), ("sixth", "6th"), ("seventh", "7th"), ("eighth", "8th"), ("ninth", "9th"), ("tenth", "10th")];
const NUMBERS: [&str; 11] = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];

/// Every word has to be understood: a dropped one ("European", "in 2000") would change the answer.
fn ranking(w: &Words) -> Option<Result<FactAnswer, String>> {
    let has = |x: &str| w.w.iter().any(|y| y.0 == x);
    let kind = if has("cities") || (has("city") && !has("capital")) {
        't'
    } else if has("countries") || has("country") || has("nations") || has("nation") {
        'c'
    } else if has("planet") || has("planets") {
        'b'
    } else if has("element") || has("elements") {
        'e'
    } else {
        return None;
    };
    const UP: [&str; 12] = ["largest", "biggest", "highest", "most", "top", "greatest", "richest", "heaviest", "densest", "hottest", "farthest", "longest"];
    const DOWN: [&str; 11] = ["smallest", "lowest", "least", "poorest", "bottom", "lightest", "coldest", "closest", "nearest", "shortest", "fewest"];
    let sort = |x: &str| UP.contains(&x) || DOWN.contains(&x);
    let mut found = w.w.iter().filter(|x| sort(&x.0));
    let first = found.next()?.0.clone();
    let word = if matches!(first.as_str(), "top" | "bottom") { found.next().map_or(first, |x| x.0.clone()) } else { first }; // "top 10 smallest"
    let up = UP.contains(&word.as_str());
    let hit = PHRASES.iter().filter_map(|p| Some((p, w.find(p.0)?))).max_by_key(|(p, (a, b))| (b - a, p.0.len()));
    let key = match (hit, word.as_str(), kind) {
        (Some((p, _)), _, 't') if p.1 != "population" => return None,
        (_, "largest" | "biggest" | "most" | "smallest" | "top" | "bottom" | "highest" | "greatest", 't') => "population",
        (Some((p, _)), _, _) => p.1,
        (None, "richest" | "poorest", 'c') => "gdppc",
        (None, "most" | "least" | "fewest", 'c') if has("populous") || has("populated") || has("people") => "population",
        (None, "largest" | "biggest" | "smallest", 'c') => "area",
        (None, "largest" | "biggest" | "smallest", 'b') => "radius",
        (None, "heaviest" | "lightest", 'b') => "mass",
        (None, "heaviest" | "lightest", 'e') => "weight",
        (None, "densest", 'b' | 'e') => "density",
        (None, "densest", 'c') => "popdensity",
        (None, "hottest" | "coldest", 'b') => "temperature",
        (None, "closest" | "nearest" | "farthest", 'b') if has("sun") => "sundistance",
        (None, "most" | "fewest", 'b') if has("moons") => "moons",
        _ => return None,
    };
    let key = match key {
        "co2total" => return Some(Err("The data here has CO2 per person only, not each country's total. Ask for 'co2 emissions per person'.".into())),
        "life" if has("women") || has("woman") => "lifef",
        "life" if has("men") || has("man") => "lifem",
        k => k,
    };

    // take out everything understood; what stays is a condition we'd be ignoring
    let mut left = w.clone();
    if let Some((p, _)) = hit {
        let (a, b) = left.find(p.0)?;
        left.cut(a, b);
    }
    if left.raw.iter().any(|r| r.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit()) && (r.starts_with('-') || r.contains('.'))) {
        return Some(Err("How many? Give a whole number, such as top 5.".into()));
    }
    let (ys, span) = years(&mut left);
    if span || ys.len() > 1 {
        return Some(Err("A ranking is for one year. Ask for one, such as 'in 2000'.".into()));
    }
    let year = ys.first().copied();
    let place = PLACES.iter().find_map(|p| {
        let (a, b) = left.find(p.0)?;
        left.cut(a, b);
        Some(p.1)
    });
    let mut nth = 0;
    let mut count = None;
    let mut rest: Vec<String> = Vec::new();
    for (x, _) in &left.w {
        let x = x.as_str();
        if let Some(k) = ORDINALS.iter().position(|o| o.0 == x || o.1 == x) {
            nth = k + 1;
        } else if let Some(n) = x.parse::<usize>().ok().or(NUMBERS.iter().position(|n| *n == x).filter(|n| *n > 1)) {
            if count.is_some() {
                rest.push(x.into());
            }
            count = Some(n);
        } else if !(sort(x) || FILLER.contains(&x) || LEAD.contains(&x) || TAIL.contains(&x) || (key.starts_with("life") && matches!(x, "women" | "woman" | "men" | "man"))) {
            rest.push(x.into());
        }
    }
    let within = if rest.is_empty() || kind != 't' {
        None
    } else {
        match names::country(&rest.join(" ")) {
            Err(e) => return Some(Err(e)),
            Ok(Some(c)) if !c.is_group() => {
                rest.clear();
                Some(c)
            }
            _ => None,
        }
    };
    if kind == 't' && !up {
        return Some(Err("The table here has only capitals and cities of 100,000 people or more, so it can't tell which city is smallest.".into()));
    }
    if !rest.is_empty() {
        let maths = rest.iter().any(|x| MATHS.contains(&x.as_str()) || matches!(x.as_str(), "array" | "vector" | "sequence" | "tuple"));
        let what = match kind {
            'c' => "countries",
            't' => "cities",
            'b' => "planets",
            _ => "elements",
        };
        return (!maths).then(|| Err(format!("I can rank {what} by {}, but I don't know what to do with '{}'. Leaving it out would change the question.", label(key), rest.join(" "))));
    }
    let n = match count {
        Some(n) if !(1..=300).contains(&n) => return Some(Err("Ask for between 1 and 300.".into())),
        Some(n) => n,
        None if matches!(kind, 'c' | 't') => 10,
        None => 5,
    };
    if year.is_some() && (kind != 'c' || key == "area") {
        return Some(Err("The figures here for that have no year-by-year record.".into()));
    }
    let here = |continent: &str| place.is_none_or(|p| continent == p || (p == "America" && continent.ends_with(p)));
    if place.is_some() && matches!(kind, 'b' | 'e') {
        return None;
    }
    // "country" means a state unless territories are asked for
    let all = has("territories") || has("territory");
    let mut skipped = 0;
    let mut rows: Vec<(String, Value, String, String)> = Vec::new();
    let (what, src);
    match kind {
        'c' => {
            let area = indicator("landarea").unwrap();
            let i = match key {
                "area" => area,
                k => indicator(k)?,
            };
            what = if key == "area" { "area".to_string() } else { i.name.to_string() };
            if key == "exchange" {
                return Some(Err("Exchange rates don't rank countries: a rate depends on how the currency unit was chosen.".into()));
            }
            for c in countries().iter().filter(|c| (names::is_state_of_its_own(c) || (all && !c.is_group() && c.iso2 != "AQ")) && here(c.continent)) {
                let v = if key == "area" {
                    areas(c, "area").into_iter().find_map(|r| r.number).map(|v| (0, v)).ok_or(String::new())
                } else {
                    indicator_value(i, c, year)
                };
                match v {
                    Ok((_, v)) if key == "area" => rows.push((c.names[0].into(), v.clone(), with_unit(&plain(&v.mid, 12), "km^2"), "undated".into())),
                    Ok((y, v)) => rows.push((c.names[0].into(), v.clone(), show_indicator(i, &v), y.to_string())),
                    Err(_) => skipped += 1,
                }
            }
            src = "worldbank";
        }
        't' => {
            what = "population".into();
            let there = |iso2: &str| place.is_none() || countries().iter().any(|c| c.iso2 == iso2 && here(c.continent));
            for c in cities().iter().filter(|c| within.is_none_or(|w| w.iso2 == c.country) && there(c.country)) {
                let v = Value::exact(figure(c.population), "people");
                if !v.mid.is_zero() {
                    rows.push((if within.is_some() { c.name.into() } else { names::place(c) }, v.clone(), v.show(), "undated".into()));
                }
            }
            src = "geonames";
        }
        'b' => {
            const P: [&str; 8] = ["Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune"];
            what = body_keys(key)?.4.to_string();
            for b in P {
                match body_fact(key, b) {
                    Ok(f) => rows.push((b.into(), f.value.clone()?, f.text, f.valid)),
                    Err(_) => skipped += 1,
                }
            }
            src = "jpl";
        }
        _ => {
            what = label(key);
            if !matches!(key, "weight" | "mp" | "bp" | "density" | "en") {
                return None;
            }
            for e in elements() {
                match fact(key, &Thing::Element(e), None) {
                    Ok(f) => rows.push((e.name.into(), f.value.clone()?, f.text, f.valid)),
                    Err(_) => skipped += 1,
                }
            }
            src = if key == "weight" { "ciaaw" } else { "wikidata" };
        }
    }
    if nth >= rows.len() {
        let when = year.map_or(String::new(), |y| format!(" for {y}"));
        return Some(Err(if rows.is_empty() { format!("There are no figures for that here{when}.") } else { format!("Only {} have a figure here{when}.", rows.len()) }));
    }
    rows.sort_by(|a, b| if up { b.1.mid.cmp(&a.1.mid) } else { a.1.mid.cmp(&b.1.mid) });
    let total = rows.len();
    let many = has("countries") || has("nations") || has("planets") || has("elements") || has("top") || has("cities");
    let group = match kind {
        'c' if all => "countries and territories",
        'c' => "countries",
        't' => "cities",
        'b' => "planets",
        _ => "elements",
    };
    let many = many && nth == 0;
    let n = n.max(nth + 1);
    let shown: Vec<_> = rows.iter().take(n).collect();
    let when = year.map_or(String::new(), |y| format!(" in {y}"));
    let from = format!("{}{} first", if nth > 0 { format!("{} from the ", ORDINALS[nth - 1].0) } else { String::new() }, if up { "highest" } else { "lowest" });
    let from = if nth > 0 { from.replace(" first", "") } else { from };
    let reading = format!("{group} by {what}{when}, {from}{}", place.or(within.map(|c| c.names[0])).map_or(String::new(), |p| format!(", {p}")));
    let text = if many { shown.iter().take(if shown.len() > 10 { 3 } else { 10 }).map(|r| r.0.as_str()).collect::<Vec<_>>().join(", ") + if shown.len() > 10 { ", ..." } else { "" } } else { format!("{}: {}", rows[nth].0, rows[nth].2) };
    let mut a = FactAnswer::new("ranking", reading.clone(), text, Status::Derived, "The figures are sourced; only the sorting is Quod's.");
    if !many {
        a.value = Some(rows[nth].1.clone());
        a.range_means = "of the one named".into();
        a.valid = rows[nth].3.clone();
    }
    let mut ys: Vec<&str> = shown.iter().map(|r| r.3.as_str()).collect();
    ys.sort_unstable();
    ys.dedup();
    if many {
        a.valid = ys.join(", ");
    }
    if ys.len() > 1 {
        a.notes.push("The latest figures are not all for the same year.".into());
    }
    if rows.get(n).is_some_and(|next| next.1.overlaps(&rows[n - 1].1) && next.1.lo != next.1.hi) || shown.windows(2).any(|p| p[0].1.overlaps(&p[1].1) && p[0].1.lo != p[0].1.hi) {
        a.notes.push("Some neighbours in the list are closer than their ranges, so their order isn't certain.".into());
    }
    if skipped > 0 {
        a.notes.push(format!("{total} were compared; {skipped} without a figure are left out."));
    }
    if kind == 'c' && !all {
        a.notes.push("Counted: the 193 members of the United Nations, its observers Vatican City and Palestine, Kosovo and Taiwan. Say 'countries and territories' to include places such as Greenland.".into());
    }
    if place.is_some() {
        a.notes.push("Each country counts for one continent, as GeoNames assigns them: Russia is in Europe, Turkey in Asia, Timor-Leste in Oceania.".into());
    }
    if key == "weight" {
        a.text += &format!(" (of the {total} elements with a standard atomic weight)");
        a.notes.push("Elements without one, such as every element after uranium, are radioactive and made or found only as particular isotopes. The highest atomic number is 118, oganesson.".into());
    }
    if kind == 't' {
        a.status = Status::Estimate;
        a.reason = "City counts depend on where the city limits are drawn, and these have no date.".into();
        a.notes.push("Only capitals and cities of 100,000 people or more are in the table.".into());
    }
    if key == "area" && hit.is_none() {
        a.notes.push("Read as size by area. For people, ask for the largest population.".into());
    }
    a.table = Some(Table { columns: vec!["".into(), "name".into(), what, "valid".into()], rows: shown.iter().enumerate().map(|(i, r)| vec![(i + 1).to_string(), r.0.clone(), r.2.clone(), r.3.clone()]).collect() });
    a.receipts.push(receipt(&reading, format!("{total} figures"), None, "", &year.map_or("latest for each".into(), |y| y.to_string()), src));
    if kind == 'c' && year.is_none() && matches!(key, "area" | "population") {
        a.receipts.push(receipt(&reading, "where the World Bank has none".into(), None, "", "latest for each", "wikidata"));
    }
    if key == "area" {
        a.receipts.push(receipt(&reading, "the middle one of up to three figures is used".into(), None, "", "current entries", "geonames"));
        a.notes.push("Sources disagree on some areas; ask for one country's area to see each figure.".into());
    }
    if kind == 'e' && key != "weight" {
        a.receipts.push(receipt(&reading, format!("{total} figures"), None, "", "latest for each", "pubchem"));
    }
    Some(Ok(a))
}

// ---------------------------------------------------------------- amounts of substance

/// "10 g", "0.5 kg", "2 mol" at the start of the words; amount in g or mol.
fn quantity(num: &str, unit: &str) -> Option<(Rat, Unit)> {
    let n = decimal(&num.replace(',', ""))?.0;
    let (k, u) = match unit {
        "g" | "gram" | "grams" | "gm" => ((1, 1), Unit::Gram),
        "kg" | "kilogram" | "kilograms" => ((1000, 1), Unit::Gram),
        "mg" | "milligram" | "milligrams" => ((1, 1000), Unit::Gram),
        "mol" | "mole" | "moles" | "mols" => ((1, 1), Unit::Mole),
        "mmol" | "millimole" | "millimoles" => ((1, 1000), Unit::Mole),
        "kmol" => ((1000, 1), Unit::Mole),
        _ => return None,
    };
    Some((&n * &Rat::frac(k.0, k.1), u))
}

/// Breaks "10g" into "10 g".
fn unglue(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    for t in s.split_whitespace() {
        let t = t.trim_end_matches(['?', '!', ',', ';', ':']);
        let d = t.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ',');
        let n = &t[..t.len() - d.len()];
        if !n.is_empty() && !d.is_empty() && quantity(n, d).is_some() {
            out.extend([n.to_string(), d.to_string()]);
        } else {
            out.push(t.to_string());
        }
    }
    out
}

/// "how many moles are in 10 g of NaCl", "mass of 2 mol of water", "10 g of NaCl to moles"
fn amount(t: &str) -> Option<Result<FactAnswer, String>> {
    let w = unglue(t);
    let k = (0..w.len().saturating_sub(2)).find(|&i| quantity(&w[i], &w[i + 1].to_lowercase()).is_some())?;
    let (q, u) = quantity(&w[k], &w[k + 1].to_lowercase())?;
    let mut a = k + 2;
    let of = w[a].eq_ignore_ascii_case("of");
    a += of as usize;
    let stop = |x: &str| matches!(x.to_lowercase().as_str(), "in" | "to" | "into" | "is" | "are" | "contain" | "contains" | "as" | "equals" | "has" | "have");
    let b = (a..w.len()).find(|&i| stop(&w[i])).unwrap_or(w.len());
    let name = clean_original(&w[a..b].join(" "));
    let others: Vec<String> = w[..k].iter().chain(&w[b..]).map(|x| x.to_lowercase()).collect();
    let wants = |xs: &[&str]| others.iter().any(|o| xs.contains(&o.as_str()));
    // "1 kg ice at 0 c in 200 g water at 40 c" is about more than the one amount
    if others.iter().any(|o| o.parse::<f64>().is_ok()) {
        return None;
    }
    // How much of one thing takes part in a reaction with another is not an amount of the other
    if others.iter().any(|o| ["neutrali", "react", "dissol", "produc", "burn", "combust", "need", "releas", "yield", "precipit", "titrat"].iter().any(|v| o.starts_with(v))) {
        return None;
    }
    let target = if wants(&["molecules", "molecule", "particles", "units"]) {
        "molecules"
    } else if wants(&["atoms"]) {
        "atoms"
    } else if wants(&["mol", "moles", "mole", "mols"]) {
        "mol"
    } else if wants(&["g", "gram", "grams", "kg", "mg", "kilograms", "milligrams", "mass", "weight", "weigh"]) {
        "g"
    } else if of && k == 0 && b == w.len() {
        if u == Unit::Gram { "mol" } else { "g" }
    } else {
        return None;
    };
    if name.is_empty() {
        return None;
    }
    if let Some(e) = elements().iter().find(|e| chem::is_element_name(e.name, &name) && chem::DIATOMIC.contains(&e.z)) {
        return Some(Err(format!("Do you mean single {} atoms ({}) or the usual molecules ({}2)? Write the formula.", e.name, e.symbol, e.symbol)));
    }
    let (f, note) = match chem::resolve(&name) {
        Ok(x) => x,
        Err(e) => {
            let near = suggestions("molar", &name, false);
            return if !near.is_empty() {
                Some(Err(format!("I don't know '{name}'. Did you mean {}?", near.join(" or "))))
            } else if e.contains(" could be ") || of && name.chars().any(|c| c.is_ascii_uppercase()) {
                Some(Err(e))
            } else {
                None
            };
        }
    };
    if q <= Rat::zero() {
        return Some(Err("The amount must be greater than zero.".into()));
    }
    let unit = if u == Unit::Gram { "g" } else { "mol" };
    let given = Value::exact(q.clone(), unit);
    let m = match chem::molar_mass(&f) {
        Ok(m) => m.value,
        Err(e) if !(u == Unit::Mole && matches!(target, "molecules" | "atoms")) => return Some(Err(e)),
        Err(_) => Value::exact(Rat::one(), "g/mol"),
    };
    let moles = if u == Unit::Mole { given.clone() } else { given.div(&m, "mol")? };
    let na = constants().iter().find(|c| c.printed == "6.02214076e23")?.value();
    let per: Rat = f.atoms.values().fold(Rat::zero(), |a, x| &a + x);
    let mut exact = u == Unit::Mole;
    let (v, step) = match target {
        "mol" => (moles.clone(), format!("{} / {} = {}", given.show(), m.show(), moles.show())),
        "g" => {
            exact = u == Unit::Gram;
            let g = if u == Unit::Gram { given.clone() } else { moles.mul(&m, "g") };
            let step = format!("{} × {} = {}", moles.show(), m.show(), g.show());
            if wants(&["kg", "kilograms"]) {
                (g.scale(&Rat::frac(1, 1000), "kg"), step)
            } else if wants(&["mg", "milligrams"]) {
                (g.scale(&Rat::from(1000), "mg"), step)
            } else {
                (g, step)
            }
        }
        _ => {
            let n = moles.mul(&na, target);
            let n = if target == "atoms" { n.scale(&per, target) } else { n };
            (n.clone(), format!("{} × 6.02214076 × 10^23{} = {}", moles.show(), if target == "atoms" { format!(" × {} atoms each", plain(&per, 6)) } else { String::new() }, n.show()))
        }
    };
    let what = match target {
        "mol" => "amount in moles",
        "g" => "mass",
        x => x,
    };
    let reading = format!("{what} {} {} of {}", if target == "molecules" || target == "atoms" { "in" } else { "of" }, with_unit(&plain(&q, 12), unit), f.text);
    let mut out = FactAnswer::new("amount", reading, v.show(), if exact { Status::Exact } else { Status::Derived }, if exact { "Only the definition of the mole is used." } else { "Worked out from IUPAC atomic weights; right for any normal sample if those are." });
    if !exact {
        out.steps.push(format!("molar mass of {}: {}", f.text, m.show()));
        out.receipts = fact("molar", &Thing::Compound(f.clone(), None), None).map(|x| x.receipts).unwrap_or_default();
        out.valid = "2024 atomic weights".into();
    }
    out.steps.push(step);
    out.range_means = if exact { "exact".into() } else { NORMAL.into() };
    out.notes.push(format!("{} is taken as exact, as typed.", with_unit(&plain(&q, 12), unit)));
    out.notes.extend(note);
    out.value = Some(v);
    if target == "molecules" || target == "atoms" {
        out.receipts.push(receipt("Avogadro constant", "6.02214076 × 10^23 1/mol".into(), Some(na), "exact by definition", "current definition", "codata"));
    }
    Some(Ok(out))
}

// ---------------------------------------------------------------- equations

fn equation(t: &str) -> Option<Result<FactAnswer, String>> {
    let named = strip_word(t, &["balance the chemical equation", "balance the equation", "balance equation", "balance the reaction", "balance"]);
    let lower = t.to_lowercase();
    let wants_yield = ["limiting", "how many", "how much", "mass of", "grams of", "moles of", "yield", "what mass"].iter().any(|h| lower.starts_with(h) || lower.starts_with(&format!("what is the {h}")));
    let head = ["what is the limiting reagent", "limiting reagent", "limiting reactant"];
    let body = named.or(strip_word(t, &head).map(|r| strip_word(r, &["in", "of", "for", "when", "if", "is"]).unwrap_or(r))).unwrap_or(t);
    let (a, b) = chem::find_arrow(body)?;
    let arrow = &body[a..b];
    if wants_yield || quantities(&body[..a]) {
        return stoich(body);
    }
    // Without the word "balance", only accept what is plainly chemistry.
    if named.is_none() {
        let pieces: Vec<String> = [&body[..a], &body[b..]].iter().flat_map(|s| chem::split_side(s)).map(|p| chem::split_coefficient(&p).1).collect();
        let parsed: Vec<_> = pieces.iter().map(|p| chem::parse_formula(p).ok()).collect();
        let words = pieces.iter().all(|p| chem::resolve(p).is_ok()) && pieces.iter().any(|p| p.len() > 4 && p.chars().all(|c| c.is_ascii_lowercase() || c == ' '));
        let atoms = |f: &chem::Formula| f.atoms.values().fold(Rat::zero(), |a, x| &a + x);
        let real = parsed.iter().flatten().any(|f| f.atoms.len() > 1 && atoms(f) > Rat::from(1));
        let known = pieces.iter().all(|p| substances().iter().any(|s| s.formula == p));
        let plus = pieces.len() > 2;
        let ok = words || (parsed.iter().all(Option::is_some) && real && (plus || known)) || (!arrow.contains('=') && known);
        let ok = ok && !(arrow.contains('=') && pieces.iter().any(|p| p.contains(' ')) && !words);
        // a formula with a slip in it still deserves an answer
        let slip = plus && !arrow.contains('=') && real && parsed.iter().flatten().count() * 3 >= pieces.len() * 2 && pieces.iter().all(|p| p.starts_with(|c: char| c.is_ascii_uppercase()));
        if !ok && !slip {
            return None;
        }
    }
    if named.is_some() {
        // "balance the equation x^2 = 4" is algebra
        let pieces = [&body[..a], &body[b..]].map(chem::split_side).concat();
        if pieces.iter().all(|p| p.len() == 1 && p.starts_with(|c: char| c.is_ascii_lowercase())) {
            return None;
        }
        if pieces.iter().any(|p| !p.is_empty()) && pieces.iter().all(|p| chem::resolve(&chem::split_coefficient(p).1).is_err() && !p.starts_with(|c: char| c.is_ascii_uppercase() || "([".contains(c))) {
            return None;
        }
    }
    Some(chem::balance(body).map(|b| balance_answer(&b)))
}

fn balance_answer(b: &chem::Balance) -> FactAnswer {
    let c = b.coefficients();
    let names = |f: &[chem::Formula]| f.iter().map(|x| x.text.clone()).collect::<Vec<_>>().join(" + ");
    let reading = format!("balance {} -> {}", names(&b.left), names(&b.right));
    let n = b.independent.len();
    let mut a = FactAnswer::new("equation", reading, b.write(&c), Status::Exact, "Counted again: every element and the charge come out equal on both sides, and no other set of whole numbers works except multiples of this one.");
    let rows = b.recount(&c);
    a.table = Some(Table { columns: ["", "left", "right"].map(String::from).to_vec(), rows: rows.iter().map(|(n, l, r)| vec![n.clone(), plain(l, 15), plain(r, 15)]).collect() });
    if n > 1 {
        a.text = format!("not unique: {} independent balances, for example {}", b.dimension(), b.write(&c));
        a.reason = format!("Every balance was counted again, but atoms alone don't settle the numbers: any mixture of the {n} reactions below works too, and nothing else does.");
        a.steps = b.independent.iter().map(|r| b.write(r)).collect();
        a.notes.push("Which mixture really happens is a question for experiment, not arithmetic.".into());
    }
    match b.given {
        Some(true) => a.notes.push("The coefficients you typed already balance.".into()),
        Some(false) => a.notes.push("The coefficients you typed don't balance; these do.".into()),
        None => {}
    }
    a.notes.push("Balancing doesn't show that the reaction happens.".into());
    a.notes.extend(b.notes.iter().cloned());
    a.valid = "always".into();
    a
}

fn quantities(side: &str) -> bool {
    chem::split_side(side).iter().any(|p| {
        let w = unglue(p);
        w.len() >= 3 && quantity(&w[0], &w[1].to_lowercase()).is_some()
    })
}

/// "10 g H2 + 10 g O2 -> H2O", "how many grams of CO2 from 10 g of C3H8 in C3H8 + O2 -> CO2 + H2O"
fn stoich(t: &str) -> Option<Result<FactAnswer, String>> {
    let (arrow, _) = chem::find_arrow(t)?;
    // everything up to the last connecting word before the equation is the question
    let head = &t[..arrow];
    let cut = [": ", " in the reaction ", " in the equation ", " in ", " for ", " with ", " using ", " given "].iter().filter_map(|s| head.rfind(s).map(|i| i + s.len())).max();
    let (ask, eq) = match cut {
        Some(i) => (&t[..i], &t[i..]),
        None => ("", t),
    };
    let (a, b) = chem::find_arrow(eq)?;
    let mut given: Vec<(String, Rat, Unit)> = Vec::new();
    let mut left = Vec::new();
    let side = if quantities(&eq[..a]) { eq[..a].replace(" and ", " + ") } else { eq[..a].to_string() };
    for p in chem::split_side(&side) {
        let w = unglue(&p);
        match (w.len() >= 3).then(|| quantity(&w[0], &w[1].to_lowercase())).flatten() {
            Some((q, u)) => {
                let f = w[2..].iter().filter(|x| *x != "of").cloned().collect::<Vec<_>>().join(" ");
                given.push((f.clone(), q, u));
                left.push(f);
            }
            None => left.push(p),
        }
    }
    let w = unglue(ask);
    for k in 0..w.len().saturating_sub(2) {
        if let Some((q, u)) = quantity(&w[k], &w[k + 1].to_lowercase()) {
            let i = k + 2 + w[k + 2].eq_ignore_ascii_case("of") as usize;
            given.push((w.get(i)?.clone(), q, u));
        }
    }
    let bal = match chem::balance(&format!("{} -> {}", left.join(" + "), &eq[b..])) {
        Ok(b) => b,
        Err(e) => return Some(Err(e)),
    };
    let same = |name: &str, f: &chem::Formula| chem::resolve(&chem::split_coefficient(name).1).is_ok_and(|(g, _)| g.atoms == f.atoms && g.charge == f.charge);
    let mut have: Vec<Option<(Rat, Unit)>> = vec![None; bal.left.len()];
    for (n, q, u) in &given {
        match bal.left.iter().position(|f| same(n, f)) {
            Some(i) => have[i] = Some((q.clone(), *u)),
            None => return Some(Err(format!("{n} isn't one of the starting substances in the equation."))),
        }
    }
    if given.is_empty() {
        return Some(Err("Give an amount of at least one starting substance, such as 10 g H2 + O2 -> H2O.".into()));
    }
    let y = match chem::stoichiometry(&bal, &have) {
        Ok(y) => y,
        Err(e) => return Some(Err(e)),
    };
    let c = &bal.independent[0];
    let all: Vec<&chem::Formula> = bal.left.iter().chain(&bal.right).collect();
    let k = bal.left.len();
    // which substance is asked about: the first one named in the question whose amount isn't given
    let asked = w.iter().find_map(|x| (0..all.len()).find(|&i| have.get(i).is_none_or(Option::is_none) && same(x, all[i]))).filter(|_| !ask.is_empty());
    let first = w.iter().map(|x| x.to_lowercase()).find(|x| matches!(x.as_str(), "g" | "gram" | "grams" | "mass" | "kg" | "mol" | "mole" | "moles"));
    let in_moles = first.is_some_and(|x| x.starts_with("mol"));
    let pick = |i: usize| if in_moles { &y.moles[i] } else { &y.grams[i] };
    let grams = |i: usize| format!("{} {}", pick(i).show(), all[i].text);
    let text = match asked {
        Some(i) => grams(i),
        None => (k..all.len()).map(grams).collect::<Vec<_>>().join(" + "),
    };
    let amounts = bal.left.iter().zip(&have).filter_map(|(f, h)| h.as_ref().map(|(q, u)| format!("{} {} {}", plain(q, 12), if *u == Unit::Gram { "g" } else { "mol" }, f.text))).collect::<Vec<_>>().join(" and ");
    let verb = if asked.is_some_and(|i| i < k) { "need" } else { "give" };
    let mut out = FactAnswer::new("amount", format!("what {amounts} {verb} in {}", bal.write(c)), text, Status::Derived, "The equation is exact and the masses follow from IUPAC atomic weights, if the reaction runs to completion.");
    if given.len() > 1 {
        out.notes.push(format!("{} runs out first (the limiting reagent).", all[y.limiting].text));
        for (i, l) in y.left_over.iter().enumerate() {
            if let Some(l) = l.as_ref().filter(|_| i != y.limiting) {
                out.notes.push(if l.mid.is_zero() { format!("Nothing is left of {}.", all[i].text) } else { format!("{} of {} is left over.", l.show(), all[i].text) });
            }
        }
    } else if k > 1 {
        out.notes.push("The other starting substances are taken to be plentiful.".into());
    }
    let zero = Int::from(0i64);
    out.table = Some(Table {
        columns: ["", "coefficient", "moles", "grams"].map(String::from).to_vec(),
        rows: (0..all.len()).filter(|&i| c[i] != zero).map(|i| vec![format!("{} {}", all[i].text, if i < k { "used" } else { "made" }), c[i].to_string(), y.moles[i].show(), y.grams[i].show()]).collect(),
    });
    out.steps = vec![format!("balanced: {}", bal.write(c)), format!("{}: {}", all[y.limiting].text, y.moles[y.limiting].show())];
    let i = asked.or(if all.len() == k + 1 { Some(k) } else { None });
    out.value = i.map(|i| pick(i).clone());
    out.range_means = if out.value.is_some() { NORMAL.into() } else { String::new() };
    out.valid = "2024 atomic weights".into();
    out.notes.extend(bal.notes.iter().cloned());
    for f in &all {
        if let Ok(x) = fact("molar", &Thing::Compound((*f).clone(), None), None) {
            for r in x.receipts {
                if !out.receipts.iter().any(|o| o.claim == r.claim) {
                    out.receipts.push(r);
                }
            }
        }
    }
    Some(Ok(out))
}
