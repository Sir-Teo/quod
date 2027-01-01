//! Every unit that the program knows. The first evaluator, the everyday questions and the areas all read this table, so a
//! factor stands in one place. Each factor is a definition (SI brochure, 9th edition; NIST SP 811; the international yard
//! and pound of 1959; BIPM and IAU for the astronomical ones); only the dalton is a measurement (CODATA 2022).

const SI: &str = "E P T G M k h da d c m µ μ u n p f a";
const DATA: &str = "k M G T P E Ki Mi Gi Ti Pi Ei";
/// Symbol, name and power: of 2 for those that end with i, else of 10.
pub const PREFIXES: &[(&str, &str, i32)] = &[
    ("E", "exa", 18), ("P", "peta", 15), ("T", "tera", 12), ("G", "giga", 9), ("M", "mega", 6), ("k", "kilo", 3), ("h", "hecto", 2), ("da", "deca", 1),
    ("d", "deci", -1), ("c", "centi", -2), ("m", "milli", -3), ("µ", "micro", -6), ("μ", "micro", -6), ("u", "micro", -6), ("n", "nano", -9), ("p", "pico", -12),
    ("f", "femto", -15), ("a", "atto", -18), ("Ki", "kibi", 10), ("Mi", "mebi", 20), ("Gi", "gibi", 30), ("Ti", "tebi", 40), ("Pi", "pebi", 50), ("Ei", "exbi", 60),
];
/// Symbols as they are written; names, which may be written with capitals and with an s; the factor, `pi` or `/pi` behind
/// it for multiples of that; what it is made of; the prefixes that people use with it.
pub const UNITS: &[(&str, &str, &str, &str, &str)] = &[
    // Length
    ("m", "meter metre", "1", "m", SI), ("in", "inch inches", "254/10000", "m", ""), ("ft", "foot feet", "3048/10000", "m", ""), ("yd yds", "yard", "9144/10000", "m", ""),
    ("mi", "mile", "1609344/1000", "m", ""), ("nmi", "nauticalmile", "1852", "m", ""), ("micron", "micron", "1/1000000", "m", ""), ("Å", "angstrom ångström", "1/10000000000", "m", ""),
    ("au", "astronomicalunit", "149597870700", "m", ""), ("ly", "lightyear", "9460730472580800", "m", ""), ("", "lightsecond", "299792458", "m", ""), ("", "lightminute", "17987547480", "m", ""), ("", "lighthour", "1079252848800", "m", ""), ("pc", "parsec", "96939420213600000/pi", "m", "k M G"),
    ("mil thou", "", "254/10000000", "m", ""), ("", "fathom", "18288/10000", "m", ""), ("", "furlong", "201168/1000", "m", ""),
    // Mass
    ("g", "gram gramme", "1/1000", "kg", SI), ("t", "tonne metricton", "1000", "kg", "k M G"), ("lb lbs", "pound", "45359237/100000000", "kg", ""), ("oz", "ounce", "45359237/1600000000", "kg", ""),
    ("st", "stone", "635029318/100000000", "kg", ""), ("ton", "ton shortton", "90718474/100000", "kg", ""), ("", "longton", "10160469088/10000000", "kg", ""),
    ("ct", "carat", "2/10000", "kg", ""), ("", "slug", "45359237/100000000 980665/100000 10000/3048", "kg", ""),
    ("u Da", "dalton", "0.00000000000000000000000000166053906892", "kg", ""),
    // Time
    ("s sec", "second secs", "1", "s", SI), ("min", "minute mins", "60", "s", ""), ("h hr", "hour hrs", "3600", "s", ""), ("d", "day", "86400", "s", ""), ("wk", "week", "604800", "s", ""),
    ("yr", "year yrs", "31557600", "s", ""), ("", "fortnight", "1209600", "s", ""), ("", "month", "2629800", "s", ""),
    // The other base units, light and angles
    ("A", "ampere amp", "1", "A", SI), ("K", "kelvin", "1", "K", "m µ μ u n"), ("mol", "mole", "1", "mol", SI), ("cd", "candela", "1", "cd", SI),
    ("lm", "lumen", "1", "cd rad2", ""), ("lx", "lux", "1", "cd rad2 m-2", "k m"), ("", "footcandle", "1000000/92903.04", "cd rad2 m-2", ""),
    ("rad", "radian", "1", "rad", "m µ μ u"), ("° deg", "degree", "1/180 pi", "rad", ""), ("arcmin", "arcminute", "1/10800 pi", "rad", ""), ("arcsec", "arcsecond", "1/648000 pi", "rad", ""),
    ("gon", "gradian", "1/200 pi", "rad", ""), ("rev", "turn revolution", "2 pi", "rad", ""), ("rpm", "", "1/30 pi", "rad s-1", ""), ("sr", "steradian", "1", "rad2", ""),
    // Area and volume
    ("ha", "hectare", "10000", "m2", ""), ("acre", "acre", "40468564224/10000000", "m2", ""), ("sqm", "", "1", "m2", ""), ("sqkm", "", "1000000", "m2", ""), ("sqin", "", "64516/100000000", "m2", ""),
    ("sqft", "", "9290304/100000000", "m2", ""), ("sqmi", "", "2589988110336/1000000", "m2", ""),
    ("L l", "liter litre", "1/1000", "m3", SI), ("cc", "", "1/1000000", "m3", ""), ("gal", "gallon", "3785411784/1000000000000", "m3", ""), ("qt", "quart", "946352946/1000000000000", "m3", ""),
    ("pt", "pint", "473176473/1000000000000", "m3", ""), ("cup", "cup", "2365882365/10000000000000", "m3", ""), ("floz", "fluidounce", "295735295625/10000000000000000", "m3", ""),
    ("tbsp", "tablespoon", "1478676478125/100000000000000000", "m3", ""), ("tsp", "teaspoon", "492892159375/100000000000000000", "m3", ""), ("bbl", "", "158987294928/1000000000000", "m3", ""),
    ("", "ukgallon ukgal imperialgallon", "454609/100000000", "m3", ""), ("", "ukquart ukqt imperialquart", "454609/400000000", "m3", ""), ("", "ukpint ukpt imperialpint", "454609/800000000", "m3", ""), ("", "ukfluidounce ukfloz imperialfluidounce", "454609/16000000000", "m3", ""),
    ("", "metriccup", "1/4000", "m3", ""),
    // Speed and frequency
    ("mph", "", "44704/100000", "m s-1", ""), ("kph kmh", "", "5/18", "m s-1", ""), ("kn", "knot", "463/900", "m s-1", ""), ("Hz", "hertz", "1", "s-1", SI), ("Bq", "becquerel", "1", "s-1", SI),
    ("Ci", "curie", "37000000000", "s-1", "m µ μ u n p"),
    // Force, pressure, energy, power
    ("N", "newton", "1", "kg m s-2", SI), ("Nm", "", "1", "kg m2 s-2", "M k m c"), ("lbft ftlb ftlbs", "", "44482216152605/10000000000000 3048/10000", "kg m2 s-2", ""), ("lbf", "poundforce", "44482216152605/10000000000000", "kg m s-2", ""), ("kgf", "", "980665/100000", "kg m s-2", ""), ("dyn", "dyne", "1/100000", "kg m s-2", ""),
    ("Pa", "pascal", "1", "kg m-1 s-2", SI), ("bar", "bar", "100000", "kg m-1 s-2", "m k M"), ("atm", "atmosphere", "101325", "kg m-1 s-2", ""), ("psi", "", "8896443230521/1290320000", "kg m-1 s-2", "k"),
    ("mmHg", "", "133322387415/1000000000", "kg m-1 s-2", ""), ("inHg", "", "133322387415/1000000000 254/10", "kg m-1 s-2", ""), ("Torr torr", "", "101325/760", "kg m-1 s-2", ""),
    ("J", "joule", "1", "kg m2 s-2", SI), ("cal", "", "4184/1000", "kg m2 s-2", "k"), ("Cal", "", "4184", "kg m2 s-2", ""), ("Wh", "watthour", "3600", "kg m2 s-2", SI),
    ("eV", "electronvolt", "0.0000000000000000001602176634", "kg m2 s-2", SI), ("BTU Btu", "britishthermalunit", "105505585262/100000000", "kg m2 s-2", ""), ("erg", "erg", "1/10000000", "kg m2 s-2", ""),
    ("W", "watt", "1", "kg m2 s-3", SI), ("hp", "horsepower", "37284993579113511/50000000000000", "kg m2 s-3", ""), ("", "metrichorsepower", "73549875/100000", "kg m2 s-3", ""),
    // Electricity and radiation
    ("C", "coulomb", "1", "A s", SI), ("Ah", "amperehour amphour", "3600", "A s", "m k"), ("V", "volt", "1", "kg m2 s-3 A-1", SI), ("Ω ohm", "ohm", "1", "kg m2 s-3 A-2", SI),
    ("S", "siemens", "1", "kg-1 m-2 s3 A2", SI), ("F", "farad", "1", "kg-1 m-2 s4 A2", SI), ("H", "henry", "1", "kg m2 s-2 A-2", "m µ μ u n"), ("T", "tesla", "1", "kg s-2 A-1", "m µ μ u n"),
    ("", "gauss", "1/10000", "kg s-2 A-1", ""), ("Wb", "weber", "1", "kg m2 s-2 A-1", "m µ μ u"), ("Gy", "gray", "1", "m2 s-2", "m µ μ u"), ("Sv", "sievert", "1", "m2 s-2", "m µ μ u"),
    // Temperatures on a scale with a 0 of their own
    ("°C degC", "celsius", "1", "K", ""), ("°F degF", "fahrenheit", "5/9", "K", ""),
    // Data, parts
    ("bit b", "bit", "1", "bit", DATA), ("B", "byte", "8", "bit", DATA), ("KB", "", "8000", "bit", ""), ("bps", "", "1", "bit s-1", DATA),
    // As people type them: nobody has a thousandth of a bit
    ("kb", "", "8000", "bit", ""), ("mb", "", "8000000", "bit", ""), ("gb", "", "8000000000", "bit", ""), ("tb", "", "8000000000000", "bit", ""), ("mbit", "", "1000000", "bit", ""), ("gbit", "", "1000000000", "bit", ""), ("mbps", "", "1000000", "bit s-1", ""), ("gbps", "", "1000000000", "bit s-1", ""),
    ("%", "percent", "1/100", "", ""), ("ppm", "", "1/1000000", "", ""), ("ppb", "", "1/1000000000", "", ""),
    // Some amount of whatever currency the arguments are in, and what people write without saying whose dollars they mean
    ("XXX", "", "1", "money", ""), ("$", "", "1", "money", ""),
];
/// In small letters these are taken as bytes, and the answer says so.
pub const SMALL: [&str; 4] = ["kb", "mb", "gb", "tb"];
pub const SMALL_SAID: &str = "kb, mb and gb are taken as bytes, as most people mean them. For bits write kbit, Mbit or Mb";
pub const SMALL_OR_BIT: &str = "b is the bit and B the byte, eight times as much. Write bits or bytes";
pub const COINS: &str = "EUR USD GBP JPY CNY INR CHF CAD AUD NZD SEK NOK DKK PLN CZK HUF RON BGN TRY RUB UAH ILS ZAR EGP NGN KES BRL MXN ARS CLP COP KRW IDR MYR PHP SGD THB VND HKD TWD SAR AED PKR BDT";
/// Units of several words, written as one before they are looked up.
pub const PHRASES: &[(&str, &str)] = &[
    ("mils", "mil"), ("nautical mile", "nauticalmile"), ("light year", "lightyear"), ("light-year", "lightyear"), ("light second", "lightsecond"), ("light-second", "lightsecond"), ("light minute", "lightminute"), ("light-minute", "lightminute"), ("light hour", "lighthour"), ("light-hour", "lighthour"), ("fluid ounce", "fluidounce"), ("fl oz", "floz"), ("fl. oz.", "floz"),
    ("astronomical unit", "astronomicalunit"), ("metric ton", "metricton"), ("short ton", "shortton"), ("long ton", "longton"), ("pound force", "poundforce"), ("pound-force", "poundforce"),
    ("lb-ft", "lbft"), ("lb ft", "lbft"), ("ft-lb", "ftlb"), ("ft lb", "ftlb"), ("foot pounds", "ftlb"), ("foot-pounds", "ftlb"), ("pound feet", "lbft"), ("pound-feet", "lbft"), ("watt hour", "watthour"), ("watt-hour", "watthour"), ("ampere hour", "amperehour"), ("amp hour", "amphour"), ("british thermal unit", "britishthermalunit"),
    ("miles per hour", "mph"), ("kilometers per hour", "kph"), ("kilometres per hour", "kph"), ("km/h", "kph"), ("metric cup", "metriccup"), ("metric horsepower", "metrichorsepower"),
];
/// Who says so, for the two sizes of gallon, quart, pint and fluid ounce.
pub const SIZES: &[(&str, &str)] = &[
    ("imperial", "uk"), ("british", "uk"), ("uk", "uk"), ("UK", "uk"), ("Imperial", "uk"), ("British", "uk"), ("us", ""), ("US", ""), ("american", ""), ("American", ""), ("U.S.", ""), ("u.s.", ""),
];
