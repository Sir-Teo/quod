//! The tables of this area, their names and their sources. `tools/build.py` makes them.
use quod_area::{pack, Cx, No, Pack, R};
use quod_expr::Source;
use quod_num::Rat;
use std::sync::{Arc, OnceLock};

/// Months are counted from the year 0.
pub struct Series {
    pub name: &'static str,
    pub monthly: bool,
    /// The first month, or the first year.
    first: i64,
    values: Vec<&'static str>,
}
impl Series {
    fn of(l: &'static str) -> Option<Series> {
        let [name, kind, first, values] = l.split('|').collect::<Vec<_>>()[..] else { return None };
        Some(Series { name, monthly: kind == "m", first: count(first)?, values: values.split(' ').collect() })
    }
    /// The value, and whether it is an estimate.
    pub fn at(&self, k: i64) -> Option<(Rat, bool)> {
        let t = self.values.get(usize::try_from(k - self.first).ok()?)?;
        Some((quod_area::unit::number(t.trim_end_matches('e'))?, t.ends_with('e')))
    }
    pub fn first(&self) -> i64 {
        self.first
    }
    pub fn last(&self) -> i64 {
        self.first + self.values.len() as i64 - 1
    }
}
/// `2015-06` as a month, `2015` as a year.
fn count(t: &str) -> Option<i64> {
    match t.split_once('-') { Some((y, m)) => Some(y.parse::<i64>().ok()? * 12 + m.parse::<i64>().ok()? - 1), None => t.parse().ok() }
}
/// Consumer prices and prices of goods.
pub fn series(name: &str, monthly: bool) -> Option<&'static Series> {
    static ALL: OnceLock<Vec<Series>> = OnceLock::new();
    ALL.get_or_init(|| include_str!("series.txt").lines().filter_map(Series::of).collect()).iter().find(|s| s.name == name && s.monthly == monthly)
}
static RATES: Pack = pack!("rates.deflate");
/// Units of a currency for one euro, the average of each month or year. Only called inside of a calculation, because the
/// browser fetches this table when it is needed.
pub fn rates(cx: &Cx, code: &str, monthly: bool) -> R<&'static Series> {
    static TEXT: OnceLock<Option<Vec<Series>>> = OnceLock::new();
    cx.spend(200_000)?;
    let all = TEXT.get_or_init(|| {
        let (size, b) = RATES.bytes().split_first_chunk::<4>()?;
        let text: &'static str = String::from_utf8(quod_area::flate::inflate(b, u32::from_le_bytes(*size) as usize).ok()?).ok()?.leak();
        Some(text.lines().filter_map(Series::of).collect())
    });
    match all.iter().flatten().find(|s| s.name == code && s.monthly == monthly) {
        Some(s) => Ok(s),
        None => cx.refuse(No::Unsupported, "The European Central Bank publishes no reference rate for this currency, and Quod has no other table"),
    }
}

pub struct Coin {
    pub code: &'static str,
    /// As it stands in a sentence: `German marks`.
    pub name: &'static str,
    pub words: &'static str,
    /// Units for one euro, fixed when the country took the euro, and the year.
    pub fixed: Option<(&'static str, i64)>,
}
const fn coin(code: &'static str, name: &'static str, words: &'static str) -> Coin {
    Coin { code, name, words, fixed: None }
}
/// Council Regulation (EC) No 2866/98 and its later amendments, one for each country.
const fn old(code: &'static str, name: &'static str, words: &'static str, rate: &'static str, year: i64) -> Coin {
    Coin { code, name, words, fixed: Some((rate, year)) }
}
/// The first of several owners of a word is the one that people mean: dollars are those of the United States.
pub const COINS: &[Coin] = &[
    coin("EUR", "euros", "euro|euros|eur|€"),
    coin("USD", "US dollars", "dollar|dollars|usd|us dollar|us dollars|american dollar|american dollars|buck|bucks|$|us$"),
    coin("GBP", "British pounds", "pound|pounds|gbp|quid|british pound|british pounds|pound sterling|pounds sterling|sterling|english pounds|uk pounds|£"),
    coin("JPY", "Japanese yen", "yen|jpy|japanese yen|¥"),
    coin("CHF", "Swiss francs", "swiss franc|swiss francs|chf|sfr"),
    coin("CAD", "Canadian dollars", "canadian dollar|canadian dollars|cad|c$"),
    coin("AUD", "Australian dollars", "australian dollar|australian dollars|aud|a$"),
    coin("NZD", "New Zealand dollars", "new zealand dollar|new zealand dollars|nzd|nz$|nz dollar|nz dollars"),
    coin("CNY", "Chinese yuan", "yuan|cny|rmb|renminbi|chinese yuan"),
    coin("INR", "Indian rupees", "rupee|rupees|inr|indian rupee|indian rupees|₹|rs"),
    coin("SEK", "Swedish kronor", "swedish krona|swedish kronor|sek|swedish crowns"),
    coin("NOK", "Norwegian kroner", "norwegian krone|norwegian kroner|nok|norwegian crowns"),
    coin("DKK", "Danish kroner", "danish krone|danish kroner|dkk|danish crowns"),
    coin("ISK", "Icelandic kronur", "icelandic krona|icelandic kronur|isk"),
    coin("PLN", "Polish zloty", "zloty|zlotys|zlotych|pln|polish zloty"),
    coin("CZK", "Czech koruna", "koruna|korunas|czk|czech koruna|czech crowns|czech korunas"),
    coin("HUF", "Hungarian forints", "forint|forints|huf|hungarian forint|hungarian forints"),
    coin("RON", "Romanian lei", "romanian leu|romanian lei|ron|lei|leu"),
    coin("TRY", "Turkish lira", "turkish lira|turkish liras|try|tl|₺"),
    coin("RUB", "Russian roubles", "ruble|rubles|rouble|roubles|rub|russian rubles|russian roubles"),
    coin("ILS", "Israeli shekels", "shekel|shekels|ils|israeli shekel|israeli shekels"),
    coin("ZAR", "South African rand", "rand|rands|zar|south african rand"),
    coin("BRL", "Brazilian reais", "real|reais|brl|brazilian real|brazilian reais"),
    coin("MXN", "Mexican pesos", "mexican peso|mexican pesos|mxn"),
    coin("ARS", "Argentine pesos", "argentine peso|argentine pesos|ars"),
    coin("KRW", "South Korean won", "won|krw|korean won|south korean won"),
    coin("SGD", "Singapore dollars", "singapore dollar|singapore dollars|sgd|s$"),
    coin("HKD", "Hong Kong dollars", "hong kong dollar|hong kong dollars|hkd|hk$"),
    coin("TWD", "Taiwan dollars", "taiwan dollar|taiwan dollars|twd|nt$"),
    coin("THB", "Thai baht", "baht|thb|thai baht"),
    coin("MYR", "Malaysian ringgit", "ringgit|myr|malaysian ringgit"),
    coin("IDR", "Indonesian rupiah", "rupiah|idr|indonesian rupiah"),
    coin("PHP", "Philippine pesos", "philippine peso|philippine pesos|php"),
    coin("MAD", "Moroccan dirhams", "moroccan dirham|moroccan dirhams|mad"),
    coin("DZD", "Algerian dinars", "algerian dinar|algerian dinars|dzd"),
    old("DEM", "German marks", "deutsche mark|deutsche marks|deutschmark|deutschmarks|d-mark|d-marks|german mark|german marks|dem|dm|mark|marks", "1.95583", 1999),
    old("FRF", "French francs", "french franc|french francs|frf|franc|francs", "6.55957", 1999),
    old("ITL", "Italian lire", "italian lira|italian lire|lire|itl", "1936.27", 1999),
    old("ESP", "Spanish pesetas", "peseta|pesetas|esp|spanish peseta|spanish pesetas", "166.386", 1999),
    old("NLG", "Dutch guilders", "guilder|guilders|dutch guilder|dutch guilders|nlg", "2.20371", 1999),
    old("BEF", "Belgian francs", "belgian franc|belgian francs|bef", "40.3399", 1999),
    old("LUF", "Luxembourg francs", "luxembourg franc|luxembourg francs|luf", "40.3399", 1999),
    old("ATS", "Austrian schillings", "schilling|schillings|austrian schilling|austrian schillings|ats", "13.7603", 1999),
    old("FIM", "Finnish markka", "markka|markkas|finnish mark|finnish marks|finnish markka|fim", "5.94573", 1999),
    old("IEP", "Irish pounds", "irish pound|irish pounds|punt|punts|iep", "0.787564", 1999),
    old("PTE", "Portuguese escudos", "escudo|escudos|portuguese escudo|portuguese escudos|pte", "200.482", 1999),
    old("GRD", "Greek drachmas", "drachma|drachmas|drachmae|greek drachma|greek drachmas|grd", "340.750", 2001),
    old("SIT", "Slovenian tolars", "tolar|tolars|slovenian tolar|slovenian tolars", "239.640", 2007),
    old("CYP", "Cypriot pounds", "cypriot pound|cypriot pounds|cyprus pound|cyprus pounds|cyp", "0.585274", 2008),
    old("MTL", "Maltese lira", "maltese lira|maltese liri|mtl", "0.429300", 2008),
    old("SKK", "Slovak koruna", "slovak koruna|slovak korunas|slovak crowns|skk", "30.1260", 2009),
    old("EEK", "Estonian kroons", "kroon|kroons|estonian kroon|estonian kroons|eek", "15.6466", 2011),
    old("LVL", "Latvian lats", "lats|latvian lats|lvl", "0.702804", 2014),
    old("LTL", "Lithuanian litas", "litas|lithuanian litas|ltl", "3.45280", 2015),
    old("HRK", "Croatian kuna", "kuna|kunas|croatian kuna|croatian kunas|hrk", "7.53450", 2023),
    old("BGN", "Bulgarian leva", "lev|leva|bulgarian lev|bulgarian leva|bgn", "1.95583", 2026),
];
pub fn by_code(code: &str) -> Option<&'static Coin> {
    COINS.iter().find(|c| c.code == if code == "$" { "USD" } else { code })
}
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    COINS.iter().map(|c| c.words).chain(GOODS.iter().map(|g| g.words)).chain(crate::ask::EVERY.iter().map(|e| e.1)).chain(crate::pay::PIECES.iter().map(|p| p.0)).for_each(|w| w.split('|').for_each(&mut *f));
    ["inflation", "cpi", "price", "prices", "salary", "wage", "income", "cost"].into_iter().for_each(f)
}
pub fn by_word(w: &str) -> Option<&'static Coin> {
    COINS.iter().find(|c| c.words.split('|').any(|x| x == w))
}

/// Something with a price in the table: its name, how people call it, the unit, how the unit is said, and what it is a price of.
pub struct Good {
    pub name: &'static str,
    pub words: &'static str,
    pub unit: &'static str,
    pub what: &'static str,
}
pub const GOODS: &[Good] = &[
    Good { name: "gold", words: "gold|an ounce of gold|ounce of gold|troy ounce of gold", unit: "dollars per troy ounce", what: "the average price of refined gold in the United States" },
    Good { name: "silver", words: "silver|an ounce of silver|ounce of silver|troy ounce of silver", unit: "dollars per troy ounce", what: "the average price of refined silver in New York" },
    Good { name: "copper", words: "copper|a pound of copper|pound of copper", unit: "cents per pound", what: "the price of copper cathode from producers in the United States" },
    Good { name: "oil", words: "oil|crude|crude oil|barrel of oil|a barrel of oil|petroleum|barrel of crude|barrel of crude oil", unit: "dollars per barrel", what: "the average price at the first sale of crude oil from the United States. Brent and WTI, the prices in the news, are mostly some dollars higher" },
    Good { name: "gasoline", words: "gasoline|gas|petrol|gallon of gas|a gallon of gas|gallon of gasoline|a gallon of gasoline|gallon of petrol|regular gas", unit: "dollars per US gallon", what: "the average price at the pump for regular gasoline in the United States, taxes included" },
];
pub fn good(w: &str) -> Option<&'static Good> {
    GOODS.iter().find(|g| g.words.split('|').any(|x| x == w))
}

fn source(name: &str, claim: &str, licence: &str) -> Arc<Source> {
    let mut s = Source::new(name, claim);
    (s.licence, s.retrieved) = (licence.into(), "2026-12-24".into());
    Arc::new(s)
}
pub fn cite_rates(cx: &mut Cx) {
    cx.source(source("European Central Bank, Data Portal", "euro foreign exchange reference rates, averages of the months (EXR.M..EUR.SP00.A)", "free to use with this source, also at no charge from data.ecb.europa.eu; Quod works out rates between two other currencies through the euro"));
}
pub fn cite_series(cx: &mut Cx, name: &str) {
    const FREE: &str = "US government work, public domain";
    cx.source(match name {
        "US" => source("US Bureau of Labor Statistics", "CPI-U, U.S. city average, all items, not seasonally adjusted (CUUR0000SA0)", "public domain; by way of the open table datasets/cpi-us, PDDL 1.0"),
        "UK" => source("UK Office for National Statistics", "CPI all items (D7BT) since 1988, and before it the long term indicator of prices of consumer goods and services (CDKO)", "Open Government Licence v3.0"),
        "EA" => source("European Central Bank, Data Portal", "HICP of the euro area, all items (HICP.M.U2.N.000000.4D0.INX), by Eurostat", "free to use with this source"),
        "oil" => source("US Energy Information Administration", "U.S. crude oil first purchase price, released 2026-12-01", FREE),
        "gasoline" => source("US Energy Information Administration", "U.S. regular all formulations retail gasoline prices, released 2026-12-22", FREE),
        _ => source("US Geological Survey", "Metal Prices in the United States Through 2010 (SIR 2012-5188) and Mineral Commodity Summaries up to 2026", FREE),
    });
}
