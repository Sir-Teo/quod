//! The tables, unpacked on first use.

use crate::pack::{self, Series};
use crate::value::{decimal, pow10, Form, Value};
use quod_num::{Int, Rat};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Where a fact comes from, with the credit its licence asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub id: &'static str,
    pub name: &'static str,
    pub licence: &'static str,
    pub url: &'static str,
    /// day the data was fetched
    pub retrieved: &'static str,
}

const GOT: &str = "2026-12-23";
static SOURCES: [Source; 12] = [
    Source { id: "codata", name: "CODATA 2022 recommended values (Mohr, Newell, Taylor, Tiesinga, arXiv:2409.03787)", licence: "CC BY 4.0", url: "https://arxiv.org/abs/2409.03787", retrieved: GOT },
    Source { id: "si", name: "SI Brochure, 9th edition (BIPM)", licence: "CC BY 4.0", url: "https://www.bipm.org/en/publications/si-brochure", retrieved: GOT },
    Source { id: "iau", name: "International Astronomical Union, resolution B2 of 2012 and the Julian year", licence: "definition, free to quote", url: "https://www.iau.org", retrieved: GOT },
    Source { id: "ciaaw", name: "IUPAC standard atomic weights 2024 (CIAAW)", licence: "individual figures quoted as facts", url: "https://ciaaw.org/atomic-weights.htm", retrieved: GOT },
    Source { id: "wikidata", name: "Wikidata", licence: "CC0 1.0", url: "https://www.wikidata.org", retrieved: GOT },
    Source { id: "pubchem", name: "PubChem periodic table (US National Library of Medicine)", licence: "US government data, no restriction by NCBI", url: "https://pubchem.ncbi.nlm.nih.gov/periodic-table/", retrieved: GOT },
    Source { id: "jpl", name: "NASA/JPL Solar System Dynamics", licence: "NASA data, free to use with credit", url: "https://ssd.jpl.nasa.gov/planets/phys_par.html", retrieved: GOT },
    Source { id: "nssdc", name: "NASA Planetary Fact Sheet (D. R. Williams, NSSDCA)", licence: "US government work, public domain", url: "https://nssdc.gsfc.nasa.gov/planetary/factsheet/", retrieved: GOT },
    Source { id: "worldbank", name: "World Bank, World Development Indicators", licence: "CC BY 4.0", url: "https://data.worldbank.org", retrieved: GOT },
    Source { id: "geonames", name: "GeoNames", licence: "CC BY 4.0", url: "https://www.geonames.org", retrieved: GOT },
    Source { id: "europa", name: "European Union, EU countries (european-union.europa.eu)", licence: "CC BY 4.0", url: "https://european-union.europa.eu/principles-countries-history/eu-countries_en", retrieved: "2026-12-26" },
    Source { id: "quod", name: "worked out by Quod", licence: "MIT", url: "https://github.com/Sir-Teo/quod", retrieved: GOT },
];

/// Every source used, for a credits page.
pub fn sources() -> &'static [Source] {
    &SOURCES
}

pub(crate) fn source(id: &str) -> Source {
    let id = if id.starts_with("jpl") { "jpl" } else { id };
    *SOURCES.iter().find(|s| s.id == id).unwrap_or(&SOURCES[11])
}

fn rows(k: usize) -> impl Iterator<Item = &'static str> {
    static T: [OnceLock<String>; 6] = [const { OnceLock::new() }; 6];
    T[k].get_or_init(|| pack::text(k)).lines()
}

fn names(s: &'static str) -> Vec<&'static str> {
    s.split('|').collect()
}

macro_rules! table {
    ($f:ident, $t:ty, $make:expr) => {
        pub(crate) fn $f() -> &'static [$t] {
            static T: OnceLock<Vec<$t>> = OnceLock::new();
            T.get_or_init($make)
        }
    };
}

/// A physical constant as printed by its source.
#[derive(Debug)]
pub struct Constant {
    /// full name first, then other names
    pub names: Vec<&'static str>,
    pub symbol: &'static str,
    /// as printed: "6.67430(15)e-11", "299792458", "4.135667696...e-15" (exact, digits cut)
    pub printed: &'static str,
    pub unit: &'static str,
    pub source: Source,
}

impl Constant {
    pub(crate) fn read(&self) -> (Value, Form) {
        let (mut v, f) = Value::printed(self.printed, self.unit).expect("checked by tests");
        if f == Form::Plain {
            v = Value::exact(v.mid, self.unit); // every plain figure in the table is exact
        }
        (v, f)
    }
    /// The value; its range is one standard uncertainty either way, zero when exact.
    pub fn value(&self) -> Value {
        self.read().0
    }
    /// Fixed by definition (possibly with digits cut off in print).
    pub fn is_exact(&self) -> bool {
        self.read().1 != Form::PlusMinus
    }
}

table!(constants, Constant, || rows(0)
    .map(|l| {
        let f: Vec<&'static str> = l.split('\t').collect();
        Constant { names: names(f[0]), symbol: f[1], printed: f[2], unit: f[3], source: source(f[4]) }
    })
    .collect());

/// An element. Empty strings mean the sources give nothing.
#[derive(Debug)]
pub struct Element {
    pub z: u8,
    pub symbol: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub period: &'static str,
    pub block: &'static str,
    pub category: &'static str,
    /// at room temperature
    pub state: &'static str,
    /// as printed: "55.845(2)", "[1.00784,1.00811]", or "" when no stable isotopes set one
    pub weight: &'static str,
    /// the conventional short value, "1.0080+-0.0002"
    pub abridged: &'static str,
    /// for elements without a standard weight: mass number of a long-lived isotope
    pub mass_number: &'static str,
    pub config: &'static str,
    /// (Wikidata, PubChem)
    pub electronegativity: [&'static str; 2],
    pub melting: [&'static str; 2],
    pub boiling: [&'static str; 2],
    pub density: [&'static str; 2],
    pub discovered: &'static str,
}

table!(elements, Element, || rows(1)
    .map(|l| {
        let f: Vec<&'static str> = l.split('\t').collect();
        Element {
            z: f[0].parse().unwrap_or(0),
            symbol: f[1],
            name: f[2],
            group: f[3],
            period: f[4],
            block: f[5],
            category: f[6],
            state: f[7],
            weight: f[8],
            abridged: f[9],
            mass_number: f[10],
            config: f[11],
            electronegativity: [f[12], f[13]],
            melting: [f[14], f[15]],
            boiling: [f[16], f[17]],
            density: [f[18], f[19]],
            discovered: f[20],
        }
    })
    .collect());

pub use area_solutions::formula::{substances, Substance};

#[derive(Debug)]
pub(crate) struct Planet {
    pub body: &'static str,
    pub prop: &'static str,
    pub source: &'static str,
    pub printed: &'static str,
    pub unit: &'static str,
}

table!(planets, Planet, || rows(2)
    .map(|l| {
        let f: Vec<&'static str> = l.split('\t').collect();
        Planet { body: f[0], prop: f[1], source: f[2], printed: f[3], unit: f[4] }
    })
    .collect());

#[derive(Debug)]
pub struct Country {
    pub iso2: &'static str,
    pub iso3: &'static str,
    /// usual English name first, then other names
    pub names: Vec<&'static str>,
    pub continent: &'static str,
    /// GeoNames
    pub capital: &'static str,
    /// Wikidata, each "City" or "City=role"
    pub capitals: Vec<&'static str>,
    /// km^2 (GeoNames, Wikidata)
    pub areas: [&'static str; 2],
    /// Wikidata "number@year"
    pub population: &'static str,
    pub currency: &'static str,
    pub currency_name: &'static str,
    pub phone: &'static str,
    pub tld: &'static str,
    /// GeoNames, each with its name. None is left out
    pub languages: Vec<&'static str>,
    pub neighbours: Vec<&'static str>,
}

impl Country {
    /// The world and the European Union are in the tables but are not countries.
    pub fn is_group(&self) -> bool {
        matches!(self.iso2, "1W" | "EU")
    }
}

table!(countries, Country, || rows(3)
    .map(|l| {
        let f: Vec<&'static str> = l.split('\t').collect();
        let list = |s: &'static str| s.split('|').filter(|x| !x.is_empty()).collect::<Vec<_>>();
        let mut n = vec![f[2]];
        n.extend(list(f[3]));
        Country {
            iso2: f[0],
            iso3: f[1],
            names: n,
            continent: f[4],
            capital: f[5],
            capitals: list(f[6]),
            areas: [f[7], f[8]],
            population: f[9],
            currency: f[10],
            currency_name: f[11],
            phone: f[12],
            tld: f[13],
            languages: list(f[14]),
            neighbours: list(f[15]),
        }
    })
    .collect());

#[derive(Clone, Debug)]
pub struct City {
    pub name: &'static str,
    pub ascii: &'static str,
    /// iso2
    pub country: &'static str,
    pub population: &'static str,
    /// degrees, to a hundredth
    pub lat: &'static str,
    pub lon: &'static str,
    pub capital: bool,
    /// year the GeoNames entry was last edited, which isn't a census year; empty for a smaller town
    pub updated: &'static str,
    /// "Ohio;OH", and the zone whose time is kept there; both only from the table of towns
    pub part: &'static str,
    pub zone: &'static str,
}
impl City {
    pub(crate) fn people(&self) -> u64 {
        self.population.parse().unwrap_or(0)
    }
}

table!(cities, City, || rows(4)
    .map(|l| {
        let f: Vec<&'static str> = l.split('\t').collect();
        City { name: f[0], ascii: f[1], country: f[2], population: f[3], lat: f[4], lon: f[5], capital: f[6] == "c", updated: f[7], part: "", zone: "" }
    })
    .collect());

/// indicator -> per country (year, printed value)
fn latest_table() -> &'static HashMap<&'static str, Vec<Option<(i32, &'static str)>>> {
    static T: OnceLock<HashMap<&'static str, Vec<Option<(i32, &'static str)>>>> = OnceLock::new();
    T.get_or_init(|| {
        let mut m = HashMap::new();
        let mut it = rows(5);
        while let Some(h) = it.next() {
            let Some((code, top)) = h.split_once('\t') else { break };
            let top: i32 = top.parse().unwrap_or(0);
            let v = (0..countries().len())
                .map(|_| {
                    let c = it.next().filter(|c| !c.is_empty())?;
                    Some(match c.split_once('@') {
                        Some((v, back)) => (top - back.parse::<i32>().unwrap_or(0), v),
                        None => (top, c),
                    })
                })
                .collect();
            m.insert(code, v);
        }
        m
    })
}

fn index(iso2: &str) -> Option<usize> {
    countries().iter().position(|c| c.iso2 == iso2)
}

/// Latest year with a figure, as published.
pub(crate) fn latest(code: &str, iso2: &str) -> Option<(i32, &'static str)> {
    *latest_table().get(code)?.get(index(iso2)?)?
}

fn history_table() -> &'static HashMap<String, Vec<Option<Series>>> {
    static T: OnceLock<HashMap<String, Vec<Option<Series>>>> = OnceLock::new();
    T.get_or_init(|| pack::history(countries().len()))
}

/// Yearly figures, each with the half-unit range of its rounding.
pub(crate) fn series(code: &str, iso2: &str, unit: &str) -> Option<Vec<(i32, Value)>> {
    let s = history_table().get(code)?.get(index(iso2)?)?.as_ref()?;
    let half = Rat::frac(1, 2);
    Some(
        s.values
            .iter()
            .enumerate()
            .filter_map(|(i, v)| {
                let (m, q) = (*v)?;
                let u = pow10(q);
                let mid = &Rat::from(Int::from(m)) * &u;
                let h = &u * &half;
                Some((s.first + i as i32, Value { lo: &mid - &h, hi: &mid + &h, mid, unit: unit.into() }))
            })
            .collect(),
    )
}

pub(crate) fn has_history(code: &str) -> bool {
    history_table().contains_key(code)
}

pub(crate) fn figure(s: &str) -> Rat {
    decimal(s).map_or(Rat::zero(), |x| x.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_whole() {
        assert_eq!(elements().len(), 118);
        assert!(elements().iter().enumerate().all(|(i, e)| e.z as usize == i + 1));
        assert!(constants().len() > 250 && constants().iter().all(|c| Value::printed(c.printed, "").is_some()));
        assert_eq!(countries().len(), 252);
        assert!(cities().len() > 5000);
        assert!(planets().iter().all(|p| p.prop == "parent" || Value::printed(p.printed, "").is_some()));
        assert!(countries().iter().all(|c| c.neighbours.iter().all(|n| index(n).is_some())));
    }

    /// A list of languages is never cut, and each has a name
    #[test]
    fn every_language_is_named() {
        for c in countries() { assert!(c.languages.iter().all(|l| l.starts_with(char::is_alphabetic)), "{} {:?}", c.iso2, c.languages) }
        let of = |iso: &str| countries().iter().find(|c| c.iso2 == iso).expect("a country").languages.join(", ");
        assert_eq!(of("CH"), "German, French, Italian, Romansh");
        assert!(countries().iter().any(|c| c.iso2 == "ZA" && c.languages.len() > 9));
    }
    #[test]
    fn latest_values_equal_the_table() {
        let t = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/data/latest.tsv")).unwrap();
        let mut n = 0;
        for l in t.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = l.split('\t').collect();
            let (y, v) = latest(f[0], f[1]).unwrap();
            assert_eq!((y.to_string().as_str(), v), (f[2], f[3]), "{l}");
            n += 1;
        }
        let have: usize = latest_table().values().map(|v| v.iter().flatten().count()).sum();
        assert_eq!(n, have);
    }
}
