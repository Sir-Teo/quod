//! Exact unit conversion. Every factor is a defined ratio, not a measurement.
use quod_num::Rat;

/// Exponents of metre, kilogram, second, ampere, kelvin, byte.
pub type Dim = [i32; 6];
const L: Dim = [1, 0, 0, 0, 0, 0];
const M: Dim = [0, 1, 0, 0, 0, 0];
const T: Dim = [0, 0, 1, 0, 0, 0];
const A: Dim = [2, 0, 0, 0, 0, 0];
const V: Dim = [3, 0, 0, 0, 0, 0];
const E: Dim = [2, 1, -2, 0, 0, 0];
const P: Dim = [2, 1, -3, 0, 0, 0];
const F: Dim = [1, 1, -2, 0, 0, 0];
const PR: Dim = [-1, 1, -2, 0, 0, 0];
const SP: Dim = [1, 0, -1, 0, 0, 0];
const K: Dim = [0, 0, 0, 0, 1, 0];
const B: Dim = [0, 0, 0, 0, 0, 1];
#[rustfmt::skip]
const UNITS: &[(&str, &str, Dim)] = &[
    ("m meter meters metre metres", "1", L), ("km kilometer kilometers kilometre kilometres", "1000", L),
    ("cm centimeter centimeters centimetre centimetres", "1/100", L), ("mm millimeter millimeters millimetre millimetres", "1/1000", L),
    ("um micrometer micrometers micron microns", "1/1000000", L), ("nm nanometer nanometers", "1/1000000000", L),
    ("in inch inches", "254/10000", L), ("ft foot feet", "3048/10000", L), ("yd yard yards", "9144/10000", L),
    ("mi mile miles", "1609344/1000", L), ("nmi nauticalmile nauticalmiles", "1852", L), ("au", "149597870700", L),
    ("ly lightyear lightyears", "9460730472580800", L),
    ("kg kilogram kilograms", "1", M), ("g gram grams", "1/1000", M), ("mg milligram milligrams", "1/1000000", M),
    ("t tonne tonnes", "1000", M), ("lb lbs pound pounds", "45359237/100000000", M), ("oz ounce ounces", "45359237/1600000000", M),
    ("st stone", "635029318/100000000", M), ("ton tons", "90718474/100000", M),
    ("s sec second seconds", "1", T), ("ms millisecond milliseconds", "1/1000", T), ("min minute minutes", "60", T),
    ("h hr hour hours", "3600", T), ("day days", "86400", T), ("week weeks", "604800", T), ("year years", "31557600", T),
    ("acre acres", "40468564224/10000000", A), ("ha hectare hectares", "10000", A),
    ("sqft", "9290304/100000000", A), ("sqm", "1", A), ("sqmi", "2589988110336/1000000", A),
    ("l liter liters litre litres", "1/1000", V), ("ml milliliter milliliters millilitre millilitres", "1/1000000", V),
    ("gal gallon gallons", "3785411784/1000000000000", V), ("qt quart quarts", "946352946/1000000000000", V),
    ("pt pint pints", "473176473/1000000000000", V), ("cup cups", "2365882365/10000000000000", V),
    ("floz", "295735295625/10000000000000000", V), ("tbsp tablespoon tablespoons", "1478676478125/100000000000000000", V),
    ("tsp teaspoon teaspoons", "492892159375/100000000000000000", V),
    ("j joule joules", "1", E), ("kj kilojoule kilojoules", "1000", E), ("cal calorie calories", "4184/1000", E),
    ("kcal kilocalorie kilocalories", "4184", E), ("kwh", "3600000", E), ("wh", "3600", E),
    ("ev electronvolt electronvolts", "1602176634/10000000000000000000000000000", E),
    ("btu", "105505585262/100000000", E),
    ("w watt watts", "1", P), ("kw kilowatt kilowatts", "1000", P), ("mw megawatt megawatts", "1000000", P),
    ("n newton newtons", "1", F), ("lbf", "44482216152605/10000000000000", F),
    ("pa pascal pascals", "1", PR), ("kpa", "1000", PR), ("bar bars", "100000", PR), ("atm atmosphere atmospheres", "101325", PR),
    ("mph", "44704/100000", SP), ("kph kmh", "5/18", SP), ("knot knots kt", "463/900", SP),
    ("k kelvin", "1", K), ("c celsius", "1", K), ("f fahrenheit", "5/9", K),
    ("byte bytes", "1", B), ("bit bits", "1/8", B), ("kb kilobyte kilobytes", "1000", B), ("mb megabyte megabytes", "1000000", B),
    ("gb gigabyte gigabytes", "1000000000", B), ("tb terabyte terabytes", "1000000000000", B),
    ("kib", "1024", B), ("mib", "1048576", B), ("gib", "1073741824", B),
];
/// Constants that are exact by definition in the SI: name, value, unit, dimension.
#[rustfmt::skip]
pub const CONSTANTS: &[(&str, &str, &str, Dim)] = &[
    ("speed of light", "299792458", "m/s", SP),
    ("standard gravity", "980665/100000", "m/s^2", [1, 0, -2, 0, 0, 0]),
    ("planck constant", "662607015/1000000000000000000000000000000000000000000", "J*s", [2, 1, -1, 0, 0, 0]),
    ("boltzmann constant", "1380649/100000000000000000000000000000", "J/K", [2, 1, -2, 0, -1, 0]),
    ("elementary charge", "1602176634/10000000000000000000000000000", "A*s", [0, 0, 1, 1, 0, 0]),
    ("avogadro constant", "602214076000000000000000", "1/mol", [0; 6]),
];
fn rat(t: &str) -> Rat {
    match t.split_once('/') {
        Some((a, b)) => Rat::new(quod_num::Int::parse(a).unwrap(), quod_num::Int::parse(b).unwrap()),
        None => Rat::from(quod_num::Int::parse(t).unwrap()),
    }
}
/// A unit expression such as "m", "miles per hour", "kg*m/s^2": (factor to SI, offset, dimension).
fn unit(t: &str) -> Option<(Rat, Rat, Dim)> {
    let t = t.trim().replace(" per ", "/").replace('°', "").replace("degrees ", "").replace("fluid ounces", "floz").replace("fluid ounce", "floz")
        .replace("nautical mile", "nauticalmile").replace("light year", "lightyear").replace('²', "^2").replace('³', "^3");
    let single = |u: &str| -> Option<(Rat, Dim)> {
        let u = u.trim();
        // MB is a megabyte and mW a milliwatt, but otherwise case does not matter
        let lo = u.to_lowercase();
        UNITS.iter().find(|x| x.0.split(' ').any(|n| n == lo)).map(|x| (rat(x.1), x.2))
    };
    if let Some((f, d)) = single(&t) {
        let off = match t.trim().to_lowercase().as_str() {
            "c" | "celsius" => rat("27315/100"),
            "f" | "fahrenheit" => rat("45967/180"), // 459.67 * 5/9
            _ => Rat::zero(),
        };
        return Some((f, off, d));
    }
    let (mut f, mut d, mut sg) = (Rat::one(), [0; 6], 1);
    let mut cur = String::new();
    for ch in t.chars().chain(['*']) {
        if ch != '*' && ch != '/' {
            cur.push(ch);
            continue;
        }
        let mut c = cur.trim().to_string();
        let mut e = 1;
        if let Some((a, b)) = c.clone().split_once('^') {
            c = a.trim().into();
            e = b.trim().parse::<i32>().ok().filter(|e| e.abs() < 10)?;
        }
        for (w, n) in [("square ", 2), ("cubic ", 3)] {
            if let Some(r) = c.clone().strip_prefix(w) {
                c = r.into();
                e = n;
            }
        }
        let (g, h) = if c == "1" && sg == 1 { (Rat::one(), [0; 6]) } else { single(&c)? };
        f = f * g.pow((sg * e) as i64);
        for k in 0..6 {
            d[k] += sg * e * h[k];
        }
        sg = if ch == '/' { -1 } else { sg };
        cur.clear();
    }
    Some((f, Rat::zero(), d))
}
pub struct Converted {
    pub value: Rat,
    pub from: String,
    pub to: String,
    pub factor: Rat,
    pub offset: bool,
}
pub fn convert(v: &Rat, from: &str, to: &str) -> Option<Result<Converted, String>> {
    let (a, ao, ad) = unit(from)?;
    let (b, bo, bd) = unit(to)?;
    if ad != bd {
        return Some(Err(format!("{} and {} measure different things, so they can't be converted", from.trim(), to.trim())));
    }
    let si = v * &a + ao.clone();
    let offset = !ao.is_zero() || !bo.is_zero();
    Some(Ok(Converted { value: (si - bo) / b.clone(), from: from.trim().into(), to: to.trim().into(), factor: a / b, offset }))
}
/// A named constant: value in SI, its unit.
pub fn constant(name: &str) -> Option<(Rat, &'static str, &'static str)> {
    let n = name.trim().trim_start_matches("the ").to_lowercase().replace("planck's", "planck").replace("avogadro's number", "avogadro constant");
    CONSTANTS.iter().find(|c| c.0 == n).map(|c| (rat(c.1), c.2, c.0))
}
