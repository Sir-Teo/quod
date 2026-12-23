//! Exact units and quantity arithmetic. Every factor is a defined ratio, not a measurement.
//!
//! Unit symbols are case-sensitive SI symbols with the systematic prefixes, so mW is a milliwatt
//! and MW a megawatt, Mb a megabit and MB a megabyte. Full names (kilowatt, Miles) ignore case.
//! An all-lowercase or all-uppercase spelling of a symbol (KM, kw, MPH) is accepted only when it
//! has a single reading; otherwise the user is asked which one was meant.
use quod_num::{Int, Rat};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Exponents of metre, kilogram, second, ampere, kelvin, mole, candela, byte.
pub type Dim = [i32; 8];
const BASE: [&str; 8] = ["m", "kg", "s", "A", "K", "mol", "cd", "B"];
const ONE: Dim = [0; 8];
const L: Dim = [1, 0, 0, 0, 0, 0, 0, 0];
const M: Dim = [0, 1, 0, 0, 0, 0, 0, 0];
const T: Dim = [0, 0, 1, 0, 0, 0, 0, 0];
const I: Dim = [0, 0, 0, 1, 0, 0, 0, 0];
const K: Dim = [0, 0, 0, 0, 1, 0, 0, 0];
const N: Dim = [0, 0, 0, 0, 0, 1, 0, 0];
const J: Dim = [0, 0, 0, 0, 0, 0, 1, 0];
const B: Dim = [0, 0, 0, 0, 0, 0, 0, 1];
const AR: Dim = [2, 0, 0, 0, 0, 0, 0, 0];
const VO: Dim = [3, 0, 0, 0, 0, 0, 0, 0];
const EN: Dim = [2, 1, -2, 0, 0, 0, 0, 0];
const PW: Dim = [2, 1, -3, 0, 0, 0, 0, 0];
const FO: Dim = [1, 1, -2, 0, 0, 0, 0, 0];
const PR: Dim = [-1, 1, -2, 0, 0, 0, 0, 0];
const SP: Dim = [1, 0, -1, 0, 0, 0, 0, 0];
const HZ: Dim = [0, 0, -1, 0, 0, 0, 0, 0];
const VT: Dim = [2, 1, -3, -1, 0, 0, 0, 0];
const OH: Dim = [2, 1, -3, -2, 0, 0, 0, 0];
const CH: Dim = [0, 0, 1, 1, 0, 0, 0, 0];
const FA: Dim = [-2, -1, 4, 2, 0, 0, 0, 0];
/// Named dimensions, for results and messages; the symbol is used when no unit was asked for.
#[rustfmt::skip]
const KINDS: &[(Dim, &str, &str)] = &[
    (L, "length", "m"), (M, "mass", "kg"), (T, "time", "s"), (I, "electric current", "A"), (K, "temperature", "K"),
    (N, "amount of substance", "mol"), (J, "luminous intensity", "cd"), (B, "amount of data", "B"), (AR, "area", "m^2"),
    (VO, "volume", "m^3"), (SP, "speed", "m/s"), ([1, 0, -2, 0, 0, 0, 0, 0], "acceleration", "m/s^2"), (FO, "force", "N"),
    (EN, "energy", "J"), (PW, "power", "W"), (PR, "pressure", "Pa"), (HZ, "frequency", "Hz"), (CH, "electric charge", "C"), (FA, "capacitance", "farad"),
    (VT, "voltage", "V"), (OH, "electrical resistance", "Ω"), ([0, 0, -1, 0, 0, 0, 0, 1], "data rate", "B/s"),
    ([3, 1, -2, 0, 0, 0, 0, 0], "torque or energy", "J"), ([-3, 1, 0, 0, 0, 0, 0, 0], "density", "kg/m^3"),
    ([1, 1, -1, 0, 0, 0, 0, 0], "momentum", "kg*m/s"), (ONE, "pure number", ""),
];
const SI: &str = "E P T G M k h da d c m µ μ u n p f a";
const DATA: &str = "k M G T P E Ki Mi Gi Ti Pi Ei";
#[rustfmt::skip]
const PREFIXES: &[(&str, &str, i32)] = &[
    ("E", "exa", 18), ("P", "peta", 15), ("T", "tera", 12), ("G", "giga", 9), ("M", "mega", 6), ("k", "kilo", 3),
    ("h", "hecto", 2), ("da", "deca", 1), ("d", "deci", -1), ("c", "centi", -2), ("m", "milli", -3), ("µ", "micro", -6),
    ("μ", "micro", -6), ("u", "micro", -6), ("n", "nano", -9), ("p", "pico", -12), ("f", "femto", -15), ("a", "atto", -18),
    ("Ki", "kibi", 10), ("Mi", "mebi", 20), ("Gi", "gibi", 30), ("Ti", "tebi", 40), ("Pi", "pebi", 50), ("Ei", "exbi", 60),
];
/// Symbols, names (ignoring case; "s" plurals are added), factor to SI, dimension, allowed prefixes.
#[rustfmt::skip]
const UNITS: &[(&str, &str, &str, Dim, &str)] = &[
    ("m", "meter metre", "1", L, SI), ("in", "inch inches", "254/10000", L, ""), ("ft", "foot feet", "3048/10000", L, ""),
    ("yd", "yard", "9144/10000", L, ""), ("mi", "mile", "1609344/1000", L, ""), ("nmi", "nauticalmile", "1852", L, ""),
    ("au", "astronomicalunit", "149597870700", L, ""), ("ly", "lightyear", "9460730472580800", L, ""),
    ("Å", "angstrom ångström", "1/10000000000", L, ""), ("micron", "micron", "1/1000000", L, ""),
    ("g", "gram gramme", "1/1000", M, SI), ("t", "tonne metricton", "1000", M, "k M G"),
    ("lb lbs", "pound", "45359237/100000000", M, ""), ("oz", "ounce", "45359237/1600000000", M, ""),
    ("st", "stone", "635029318/100000000", M, ""), ("ton", "ton shortton", "90718474/100000", M, ""),
    ("s sec", "second secs", "1", T, SI), ("min", "minute mins", "60", T, ""), ("h hr", "hour hrs", "3600", T, ""),
    ("d", "day", "86400", T, ""), ("wk", "week", "604800", T, ""), ("yr", "year yrs", "31557600", T, ""),
    ("A", "ampere amp", "1", I, SI), ("K", "kelvin", "1", K, "m µ μ u n"), ("mol", "mole", "1", N, SI),
    ("cd", "candela", "1", J, SI),
    ("ha", "hectare", "10000", AR, ""), ("acre", "acre", "40468564224/10000000", AR, ""),
    ("sqft", "", "9290304/100000000", AR, ""), ("sqin", "", "64516/100000000", AR, ""), ("sqm", "", "1", AR, ""),
    ("sqmi", "", "2589988110336/1000000", AR, ""), ("sqkm", "", "1000000", AR, ""),
    ("L l", "liter litre", "1/1000", VO, SI), ("gal", "gallon", "3785411784/1000000000000", VO, ""),
    ("qt", "quart", "946352946/1000000000000", VO, ""), ("pt", "pint", "473176473/1000000000000", VO, ""),
    ("cup", "cup", "2365882365/10000000000000", VO, ""), ("floz", "fluidounce", "295735295625/10000000000000000", VO, ""),
    ("tbsp", "tablespoon", "1478676478125/100000000000000000", VO, ""),
    ("tsp", "teaspoon", "492892159375/100000000000000000", VO, ""),
    ("", "ukgallon", "454609/100000000", VO, ""), ("", "ukquart", "454609/400000000", VO, ""), ("", "ukpint", "454609/800000000", VO, ""),
    ("", "ukfluidounce", "454609/16000000000", VO, ""), ("", "metriccup", "1/4000", VO, ""),
    ("J", "joule", "1", EN, SI), ("cal", "", "4184/1000", EN, "k"), ("Cal", "", "4184", EN, ""),
    ("Wh", "watthour", "3600", EN, SI), ("eV", "electronvolt", "1602176634/10000000000000000000000000000", EN, SI),
    ("BTU Btu", "britishthermalunit", "105505585262/100000000", EN, ""),
    ("W", "watt", "1", PW, SI), ("hp", "horsepower", "37284993579113511/50000000000000", PW, ""),
    ("N", "newton", "1", FO, SI), ("lbf", "poundforce", "44482216152605/10000000000000", FO, ""),
    ("Pa", "pascal", "1", PR, SI), ("bar", "bar", "100000", PR, "m k M"), ("atm", "atmosphere", "101325", PR, ""),
    ("psi", "", "8896443230521/1290320000", PR, ""), ("mmHg", "", "133322387415/1000000000", PR, ""),
    ("Torr torr", "", "101325/760", PR, ""),
    ("mph", "", "44704/100000", SP, ""), ("kph kmh", "", "5/18", SP, ""), ("kn", "knot", "463/900", SP, ""),
    ("Hz", "hertz", "1", HZ, SI), ("V", "volt", "1", VT, SI), ("Ω ohm", "ohm", "1", OH, SI), ("", "coulomb", "1", CH, SI),
    // C alone is a degree Celsius, but nobody writes milli-degrees as mC
    ("mC", "", "1/1000", CH, ""), ("uC µC μC", "", "1/1000000", CH, ""), ("nC", "", "1/1000000000", CH, ""), ("pC", "", "1/1000000000000", CH, ""),
    ("°C degC", "celsius", "1", K, ""), ("C", "", "1", K, ""), ("°F degF F", "fahrenheit", "5/9", K, ""),
    // F alone is a degree Fahrenheit
    ("", "farad", "1", FA, SI), ("mF", "", "1/1000", FA, ""), ("uF µF μF", "", "1/1000000", FA, ""), ("nF", "", "1/1000000000", FA, ""), ("pF", "", "1/1000000000000", FA, ""),
    ("H", "henry", "1", [2, 1, -2, -2, 0, 0, 0, 0], "m µ μ u n"), ("T", "tesla", "1", [0, 1, -2, -1, 0, 0, 0, 0], "m µ μ u n"),
    ("B", "byte", "1", B, DATA), ("KB", "", "1000", B, ""), ("b bit", "bit", "1/8", B, DATA),
];
/// Spellings made of several words, joined before a unit expression is read.
#[rustfmt::skip]
const PHRASES: &[(&str, &str)] = &[
    ("nautical mile", "nauticalmile"), ("light year", "lightyear"), ("light-year", "lightyear"), ("fluid ounce", "fluidounce"),
    ("fl oz", "floz"), ("fl. oz.", "floz"), ("astronomical unit", "astronomicalunit"), ("metric ton", "metricton"),
    ("short ton", "shortton"), ("pound force", "poundforce"), ("pound-force", "poundforce"), ("watt hour", "watthour"),
    ("watt-hour", "watthour"), ("british thermal unit", "britishthermalunit"), ("degrees ", ""), ("degree ", ""),
    ("° c", "°C"), ("° f", "°F"), ("miles per hour", "mph"), ("kilometers per hour", "kph"), ("kilometres per hour", "kph"),
    ("km/h", "kph"), ("metric cup", "metriccup"),
];
/// Names for the two sizes of gallon, quart, pint and fluid ounce.
const SIZES: &[(&str, &str)] = &[
    ("imperial", "uk"), ("british", "uk"), ("uk", "uk"), ("UK", "uk"), ("Imperial", "uk"), ("British", "uk"), ("us", ""), ("US", ""), ("american", ""), ("American", ""), ("U.S.", ""), ("u.s.", ""),
];
fn rat(t: &str) -> Rat {
    Rat::parse(t).unwrap()
}
#[derive(Clone)]
struct Unit {
    sym: String,
    long: String,
    f: Rat,
    d: Dim,
    /// Kelvin at zero of this scale: the offset of °C and °F.
    off: Rat,
}
/// The factor of a prefix: binary ones (Ki, Mi) are powers of 2.
fn scale(p: &(&str, &str, i32)) -> Rat {
    if p.0.ends_with('i') { Rat::from(Int::ONE.shl(p.2 as usize)) } else { Rat::from(10).pow(p.2 as i64) }
}
struct Tables {
    syms: HashMap<String, Vec<Unit>>,
    names: HashMap<String, Unit>,
}
fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let (mut syms, mut names) = (HashMap::<String, Vec<Unit>>::new(), HashMap::new());
        for &(ss, ns, f, d, pre) in UNITS {
            let off = match ns {
                "celsius" => rat("27315/100"),
                "fahrenheit" => rat("45967/180"), // 459.67 * 5/9
                _ if ss == "C" => rat("27315/100"),
                _ => Rat::zero(),
            };
            let long = ns.split(' ').next().filter(|n| !n.is_empty()).unwrap_or(match ss {
                "cal" => "calorie",
                "Cal" => "food Calorie (kilocalorie)",
                "KB" => "kilobyte",
                "C" => "celsius",
                _ => ss.split(' ').next().unwrap(),
            });
            let base = Unit { sym: ss.split(' ').next().unwrap().into(), long: long.into(), f: rat(f), d, off };
            let pres: Vec<&(&str, &str, i32)> = PREFIXES.iter().filter(|p| pre.split(' ').any(|q| q == p.0)).collect();
            for s in ss.split(' ').filter(|s| !s.is_empty()) {
                syms.entry(s.into()).or_default().push(Unit { sym: s.into(), ..base.clone() });
                for p in &pres {
                    let sym = format!("{}{s}", p.0);
                    let u = Unit { sym: sym.clone(), long: format!("{}{}", p.1, base.long), f: &base.f * &scale(p), ..base.clone() };
                    syms.entry(sym).or_default().push(u);
                }
            }
            for n in ns.split(' ').filter(|n| !n.is_empty()) {
                let mut bare = vec![n.to_string()];
                if !n.ends_with('s') && !n.ends_with("et") && !matches!(n, "celsius" | "fahrenheit" | "hertz") {
                    bare.push(format!("{n}s"));
                }
                for form in &bare {
                    names.entry(form.clone()).or_insert(base.clone());
                    for p in pres.iter().filter(|p| p.0 != "μ" && p.0 != "u") {
                        let u = Unit { long: format!("{}{}", p.1, base.long), f: &base.f * &scale(p), ..base.clone() };
                        names.entry(format!("{}{form}", p.1)).or_insert(u);
                    }
                }
            }
        }
        Tables { syms, names }
    })
}
/// One word of a unit expression: Ok(None) when it is no unit at all, Err when it is a near miss.
fn word(w: &str, notes: &mut Vec<String>) -> Result<Option<Unit>, String> {
    let t = tables();
    if let Some(v) = t.syms.get(w) {
        return Ok(v.first().cloned());
    }
    let lo = w.to_lowercase();
    if lo.trim_end_matches('s') == "calorie" || lo.starts_with("kilocalorie") {
        let kilo = lo.starts_with("kilo");
        if !kilo && w.chars().all(|c| c.is_uppercase()) {
            return Err(format!("{w} could mean the small calorie (cal, 4.184 J) or the food Calorie (Cal, 4184 J). Write cal or kcal"));
        }
        let food = !kilo && w.starts_with('C');
        let u = if food { &t.syms["Cal"][0] } else { &t.syms[if kilo { "kcal" } else { "cal" }][0] };
        if !kilo {
            note(notes, if food { "A Calorie (capital C) is the food Calorie: 1 Cal = 1 kcal = 4184 J." } else {
                "A calorie (small c) is 4.184 J. Food labels count Calories (capital C), which are kilocalories: write Cal or kcal for those."
            });
        }
        return Ok(Some(Unit { sym: w.into(), ..u.clone() }));
    }
    if let Some(u) = t.names.get(&lo) {
        return Ok(Some(Unit { sym: w.into(), ..u.clone() }));
    }
    let mut cand: Vec<&Unit> = t.syms.iter().filter(|(k, _)| k.to_lowercase() == lo).flat_map(|(_, v)| v).collect();
    cand.sort_by(|a, b| a.sym.cmp(&b.sym));
    let plain = w.chars().count() > 1 && (w == lo || w == w.to_uppercase());
    if plain && cand.len() == 1 {
        note(notes, &format!("{w} was read as {} ({}); unit symbols are case-sensitive.", cand[0].sym, cand[0].long));
        return Ok(Some(cand[0].clone()));
    }
    if cand.is_empty() {
        return Ok(None);
    }
    let opts: Vec<String> = cand.iter().map(|u| format!("{} ({})", u.sym, u.long)).collect();
    Err(format!("{w} is not a unit symbol: unit symbols are case-sensitive. Did you mean {}?", opts.join(" or ")))
}
fn note(notes: &mut Vec<String>, n: &str) {
    if !notes.iter().any(|m| m == n) {
        notes.push(n.into());
    }
}
/// A quantity being computed: value in SI units, dimension, and the units written for it.
#[derive(Clone)]
struct Q {
    v: Rat,
    d: Dim,
    /// The single unit this quantity was written in, while it is still one (2 ft, kg).
    unit: Option<Unit>,
    has_unit: bool,
    affine: bool,
}
fn num(v: Rat) -> Q {
    Q { v, d: ONE, unit: None, has_unit: false, affine: false }
}
fn kind(d: &Dim) -> String {
    KINDS.iter().find(|k| k.0 == *d).map_or_else(|| format!("a quantity in {}", si_unit(d)), |k| k.1.into())
}
/// "kg*m^2/s^3"
fn si_unit(d: &Dim) -> String {
    let part = |s: i32| -> Vec<String> {
        (0..8).filter(|&k| d[k] * s > 0).map(|k| if d[k].abs() == 1 { BASE[k].into() } else { format!("{}^{}", BASE[k], d[k].abs()) }).collect()
    };
    let (up, down) = (part(1), part(-1));
    let up = if up.is_empty() { "1".into() } else { up.join("*") };
    match down.len() {
        0 => up,
        1 => format!("{up}/{}", down[0]),
        _ => format!("{up}/({})", down.join("*")),
    }
}
struct Parser<'a> {
    toks: Vec<Tok>,
    at: usize,
    notes: &'a mut Vec<String>,
}
#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(Rat),
    Word(String),
    Op(char),
}
fn lex(s: &str) -> Option<Vec<Tok>> {
    let mut s = format!(" {} ", s.trim());
    for (a, b) in [("×", "*"), ("·", "*"), ("⋅", "*"), ("÷", "/"), ("−", "-"), ("²", "^2"), ("³", "^3"), (" per ", " / "), (" times ", " * "),
        (" plus ", " + "), (" minus ", " - "), (" divided by ", " / "), (" squared", "^2"), (" cubed", "^3"), (" square ", " sq "), (" cubic ", " cu ")] {
        s = s.replace(a, b);
    }
    for (a, b) in PHRASES {
        s = s.replace(a, b);
    }
    for (a, b) in SIZES {
        for u in ["gallon", "quart", "pint", "fluidounce", "floz", "cup"] {
            s = s.replace(&format!(" {a} {u}"), &format!(" {}{u}", if u == "cup" { "" } else { b }));
        }
    }
    s = s.replace("ukfloz", "ukfluidounce");
    let c: Vec<char> = s.chars().collect();
    let (mut out, mut k) = (vec![], 0);
    while k < c.len() {
        let ch = c[k];
        if ch.is_whitespace() {
            k += 1;
        } else if ch.is_ascii_digit() || ch == '.' && c.get(k + 1).is_some_and(|d| d.is_ascii_digit()) {
            let st = k;
            while k < c.len() && (c[k].is_ascii_digit() || c[k] == '.' || c[k] == ',' && c.get(k + 1).is_some_and(|d| d.is_ascii_digit())) {
                k += 1;
            }
            let mut v = Rat::parse(&c[st..k].iter().filter(|&&d| d != ',').collect::<String>())?;
            if k + 1 < c.len() && c[k] == 'e' && (c[k + 1].is_ascii_digit() || c[k + 1] == '-' && c.get(k + 2).is_some_and(|d| d.is_ascii_digit())) {
                let st = k + 1;
                k += 2;
                while k < c.len() && c[k].is_ascii_digit() {
                    k += 1;
                }
                let e: i64 = c[st..k].iter().collect::<String>().parse().ok().filter(|e: &i64| e.abs() <= 400)?;
                v = &v * &Rat::from(10).pow(e);
            }
            out.push(Tok::Num(v));
        } else if "+-*/^()".contains(ch) {
            out.push(Tok::Op(ch));
            k += 1;
        } else if ch.is_alphabetic() || "°µμΩÅ".contains(ch) {
            let st = k;
            while k < c.len() && (c[k].is_alphabetic() || "°µμΩÅ".contains(c[k])) {
                k += 1;
            }
            out.push(Tok::Word(c[st..k].iter().collect()));
        } else {
            return None;
        }
    }
    Some(out)
}
type R = Result<Q, String>;
impl Parser<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }
    fn expr(&mut self) -> Option<R> {
        let mut a = self.term()?;
        while let Some(Tok::Op(o @ ('+' | '-'))) = self.peek().cloned() {
            self.at += 1;
            let b = self.term()?;
            a = (|| {
                let (a, b) = (a?, b?);
                if a.d != b.d {
                    return Err(format!("Can't {} {} and {}: they are different kinds of quantity", if o == '+' { "add" } else { "subtract" }, kind(&a.d), kind(&b.d)));
                }
                if a.affine || b.affine {
                    return Err("Temperatures on the Celsius or Fahrenheit scale can't be added or subtracted directly, because their zero is arbitrary. Convert to kelvin first".into());
                }
                let v = if o == '+' { &a.v + &b.v } else { &a.v - &b.v };
                Ok(Q { v, unit: a.unit.or(b.unit), has_unit: a.has_unit || b.has_unit, ..a })
            })();
        }
        Some(a)
    }
    fn term(&mut self) -> Option<R> {
        let mut a = self.tight()?;
        while let Some(Tok::Op(o @ ('*' | '/'))) = self.peek().cloned() {
            self.at += 1;
            let b = self.tight()?;
            a = mul(a, b, o == '/', false);
        }
        Some(a)
    }
    /// Juxtaposition binds tighter than * and /, so 100 km / 2 h is 50 km/h.
    fn tight(&mut self) -> Option<R> {
        let mut a = self.power()?;
        while matches!(self.peek(), Some(Tok::Num(_) | Tok::Word(_) | Tok::Op('('))) {
            let number = matches!(self.peek(), Some(Tok::Num(_)));
            let b = self.power()?;
            a = match (a, b) {
                (Ok(a), Ok(b)) if number && a.has_unit => self.more(a, b)?,
                (a, b) => mul(a, b, false, true),
            };
        }
        Some(a)
    }
    /// A number straight after a unit goes on with the same amount: 5 feet 7 inches, 5 feet 7. It is never a factor.
    fn more(&mut self, a: Q, n: Q) -> Option<R> {
        const NEXT: &[(&str, &str)] = &[("ft", "in"), ("st", "lb"), ("lb", "oz"), ("h", "min"), ("min", "s")];
        let was = a.unit.as_ref().map_or(String::new(), |u| u.sym.clone());
        let b = if matches!(self.peek(), Some(Tok::Word(_))) {
            let u = self.power()?;
            mul(Ok(n), u, false, true)
        } else {
            let t = &tables().syms;
            let next = a.unit.as_ref().and_then(|u| NEXT.iter().find(|p| t[p.0][0].f == u.f && t[p.0][0].d == u.d)).map(|p| &t[p.1][0]);
            let Some(u) = next else { return Some(Err(format!("I can't tell what the {} after {was} measures. Write its unit, or * for a product", decimal(&n.v)))) };
            note(self.notes, &format!("The {} after {was} is read as {} {}", decimal(&n.v), decimal(&n.v), if u.sym == "in" { "inches".into() } else { format!("{}s", u.long) }));
            Ok(Q { v: &n.v * &u.f, d: u.d, unit: Some(u.clone()), has_unit: true, affine: false })
        };
        Some(b.and_then(|b| {
            if a.d != b.d {
                return mul(Ok(a), Ok(b), false, true);
            }
            match (&a.unit, &b.unit) {
                (Some(u), Some(w)) if u.f > w.f && !a.affine && !b.affine => Ok(Q { v: &a.v + &b.v, unit: Some(w.clone()), ..a }),
                _ => Err("Two amounts of the same kind stand side by side. Write + between them for a sum, or * for a product".into()),
            }
        }))
    }
    fn power(&mut self) -> Option<R> {
        let neg = self.peek() == Some(&Tok::Op('-'));
        if neg {
            self.at += 1;
        }
        let mut a = self.atom()?;
        if self.peek() == Some(&Tok::Op('^')) {
            self.at += 1;
            let sg = if self.peek() == Some(&Tok::Op('-')) { self.at += 1; -1 } else { 1 };
            let Some(Tok::Num(e)) = self.peek().cloned() else { return None };
            self.at += 1;
            let e = e.to_i64().filter(|e| e.abs() <= 12)? * sg;
            a = a.and_then(|q| {
                if q.affine {
                    return Err("A Celsius or Fahrenheit temperature can't be raised to a power. Convert to kelvin first".into());
                }
                Ok(Q { v: q.v.pow(e), d: q.d.map(|x| x * e as i32), unit: None, has_unit: q.has_unit, affine: false })
            });
        }
        Some(if neg { a.map(|q| Q { v: -q.v, ..q }) } else { a })
    }
    fn atom(&mut self) -> Option<R> {
        match self.peek().cloned()? {
            Tok::Num(v) => {
                self.at += 1;
                Some(Ok(num(v)))
            }
            Tok::Op('(') => {
                self.at += 1;
                let a = self.expr()?;
                (self.peek() == Some(&Tok::Op(')'))).then(|| self.at += 1)?;
                Some(a)
            }
            Tok::Word(w) => {
                self.at += 1;
                // "sq ft" and "cu m"
                if let (Some(n), Some(Tok::Word(_))) = (match w.as_str() { "sq" => Some(2), "cu" => Some(3), _ => None }, self.peek()) {
                    let a = self.atom()?;
                    return Some(a.map(|q| Q { v: q.v.pow(n), d: q.d.map(|x| x * n as i32), unit: None, ..q }));
                }
                Some(match word(&w, self.notes) {
                    Ok(Some(u)) => Ok(Q { v: u.f.clone(), d: u.d, affine: !u.off.is_zero(), unit: Some(u), has_unit: true }),
                    Ok(None) => return None,
                    Err(m) => Err(m),
                })
            }
            Tok::Op(_) => None,
        }
    }
}
/// a*b or a/b; `side` when they were written side by side, as in 20 °C.
fn mul(a: R, b: R, div: bool, side: bool) -> R {
    let (a, b) = (a?, b?);
    // 20 °C is a temperature on its own; in a product it would silently mean a kelvin difference.
    if a.affine || b.affine && (a.has_unit || div || !side) {
        return Err("Celsius and Fahrenheit temperatures can't be multiplied or divided, because their zero is arbitrary. Convert to kelvin first".into());
    }
    let v = if div {
        if b.v.is_zero() {
            return Err("Division by zero".into());
        }
        &a.v / &b.v
    } else {
        &a.v * &b.v
    };
    let mut d = a.d;
    for k in 0..8 {
        d[k] += if div { -b.d[k] } else { b.d[k] };
    }
    let unit = match (a.has_unit, b.has_unit) {
        (true, false) => a.unit,
        (false, true) if !div => b.unit,
        _ => None,
    };
    Ok(Q { v, d, unit, has_unit: a.has_unit || b.has_unit, affine: a.affine || b.affine })
}
/// Read a quantity expression. None when some word is not a unit, so the text is not one.
fn read(s: &str, notes: &mut Vec<String>) -> Option<(R, Vec<Tok>)> {
    let toks = lex(s)?;
    if toks.is_empty() {
        return None;
    }
    let mut p = Parser { toks: toks.clone(), at: 0, notes };
    let q = p.expr()?;
    (p.at == p.toks.len()).then_some((q, toks))
}
/// A unit expression such as "m", "miles per hour", "kg*m/s^2": (factor to SI, kelvin offset, dimension).
fn unit(t: &str, notes: &mut Vec<String>) -> Option<Result<(Rat, Rat, Dim), String>> {
    let (q, toks) = read(t, notes)?;
    // a number that is not an exponent (or the 1 of 1/s): not a unit
    let exponent = |k: usize| k > 0 && toks[k - 1] == Tok::Op('^') || k == 0 && toks[0] == Tok::Num(Rat::one()) && toks.get(1) == Some(&Tok::Op('/'));
    if (0..toks.len()).any(|k| matches!(toks[k], Tok::Num(_)) && !exponent(k)) {
        return None;
    }
    Some(q.and_then(|q| {
        if !q.has_unit {
            return Err(format!("{} is not a unit", t.trim()));
        }
        let off = q.unit.filter(|u| q.affine && !u.off.is_zero()).map(|u| u.off);
        match off {
            Some(o) => Ok((q.v, o, q.d)),
            None if q.affine => Err("Celsius and Fahrenheit can only be used on their own, not inside a compound unit".into()),
            None => Ok((q.v, Rat::zero(), q.d)),
        }
    }))
}
pub struct Converted {
    pub value: Rat,
    pub from: String,
    pub to: String,
    pub factor: Rat,
    pub offset: bool,
    /// How the units were read, for the user: informal spellings accepted, which calorie.
    pub notes: Vec<String>,
}
/// Convert v from one unit to another. None when either side is not a unit at all;
/// an error when the units measure different things, a spelling is ambiguous (mw, MM),
/// or a temperature is below absolute zero.
pub fn convert(v: &Rat, from: &str, to: &str) -> Option<Result<Converted, String>> {
    let mut notes = vec![];
    let a = unit(from, &mut notes)?;
    let b = unit(to, &mut notes)?;
    let ((a, ao, ad), (b, bo, bd)) = match (a, b) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(m), _) | (_, Err(m)) => return Some(Err(m)),
    };
    if ad != bd {
        return Some(Err(format!("{} measures {} and {} measures {}, so one can't be converted to the other", from.trim(), kind(&ad), to.trim(), kind(&bd))));
    }
    let si = &(v * &a) + &ao;
    if ad == K && si.is_neg() {
        let zero = &(-&ao) / &a;
        return Some(Err(format!("{} {} is below absolute zero, which is {} {}; no temperature is colder", v, from.trim(), decimal(&zero), from.trim())));
    }
    let offset = !ao.is_zero() || !bo.is_zero();
    Some(Ok(Converted { value: &(&si - &bo) / &b, from: from.trim().into(), to: to.trim().into(), factor: &a / &b, offset, notes }))
}
fn decimal(r: &Rat) -> String {
    if (r * &Rat::from(1_000_000)).is_int() { format!("{}", r.to_f64()) } else { r.to_string() }
}
/// The result of `calculate`: an exact quantity.
pub struct Calculated {
    /// The value, exactly, measured in `unit` (2 m + 3 ft gives 3524/1250, that is 2.9144, m).
    pub value: Rat,
    /// The unit of `value`: the one asked for after "in" or "to"; otherwise the first unit of the input
    /// that measures the same thing; otherwise the SI unit, such as N or kg*m/s^2. Empty for a pure number.
    pub unit: String,
    /// What the result measures: "force", "length", or "a quantity in kg*m^2/s".
    pub kind: String,
    /// The same quantity in SI base units: value and unit (15 and "kg*m/s^2").
    pub si: (Rat, String),
    /// How the input was read, for the user: informal spellings accepted, which calorie.
    pub notes: Vec<String>,
}
/// Exact arithmetic on quantities with units: + - * / ^, numbers in decimal or e notation, and an
/// optional "in <unit>" or "to <unit>" at the end. "5 kg * 3 m/s^2 in N" is 15 N; "60 mph * 2.5 h in
/// miles" is 150 mi. Writing two things side by side multiplies them more tightly than * and /, so
/// "100 km / 2 h" is 50 km/h.
///
/// None when the text is not clearly a quantity expression: it contains a word that is not a unit,
/// or no unit at all. An error explains mismatched dimensions, ambiguous unit spellings, Celsius or
/// Fahrenheit used in arithmetic, and temperatures below absolute zero.
pub fn calculate(src: &str) -> Option<Result<Calculated, String>> {
    let mut notes = vec![];
    let s = src.trim().trim_end_matches(['?', '.', '=']).trim();
    let s = s.strip_prefix("what is ").or(s.strip_prefix("convert ")).or(s.strip_prefix("calculate ")).unwrap_or(s);
    // The last " in " or " to " that is followed by a unit is the target, so "5 in in cm" works.
    let mut split = None;
    for sep in [" in ", " to ", " into ", " as "] {
        for k in (0..s.len()).filter(|&k| s.is_char_boundary(k) && s[k..].starts_with(sep)) {
            if split.is_none_or(|(j, _): (usize, usize)| k > j) {
                if let Some(Ok(_)) = unit(&s[k + sep.len()..], &mut vec![]) {
                    split = Some((k, sep.len()));
                }
            }
        }
    }
    let (lhs, target) = match split {
        Some((k, n)) => (&s[..k], Some(s[k + n..].trim())),
        None => (s, None),
    };
    let (q, toks) = read(lhs, &mut notes)?;
    if !toks.iter().any(|t| matches!(t, Tok::Word(_))) {
        return None;
    }
    let q = match q {
        Ok(q) => q,
        Err(m) => return Some(Err(m)),
    };
    let lone = q.affine && q.unit.as_ref().is_some_and(|u| !u.off.is_zero());
    // A single temperature on an offset scale is a value on that scale: 20 °C is 293.15 K.
    let si_v = match (&q.unit, lone) {
        (Some(u), true) => {
            let n = &q.v / &u.f;
            &(&n * &u.f) + &u.off
        }
        _ => q.v.clone(),
    };
    if q.d == K && si_v.is_neg() {
        return Some(Err(format!("{} is below absolute zero; no temperature is colder", lhs.trim())));
    }
    let (value, unit) = match target {
        Some(t) => {
            let (f, off, d) = unit(t, &mut notes)?.ok()?;
            if d != q.d {
                return Some(Err(format!("{} is {}, but {t} measures {}, so it can't be given in {t}", lhs.trim(), article(&kind(&q.d)), kind(&d))));
            }
            (&(&si_v - &off) / &f, t.to_string())
        }
        None => {
            let first = toks.iter().find_map(|t| match t {
                Tok::Word(w) => word(w, &mut vec![]).ok().flatten().filter(|u| u.d == q.d && u.off.is_zero()),
                _ => None,
            });
            match (lone, first) {
                (true, _) => (si_v.clone(), "K".into()),
                (false, Some(u)) => (&q.v / &u.f, u.sym),
                (false, None) => (q.v.clone(), KINDS.iter().find(|k| k.0 == q.d).map_or_else(|| si_unit(&q.d), |k| k.2.into())),
            }
        }
    };
    Some(Ok(Calculated { value, unit, kind: kind(&q.d), si: (si_v, if q.d == ONE { String::new() } else { si_unit(&q.d) }), notes }))
}
fn article(k: &str) -> String {
    if k.starts_with("a ") { k.into() } else if k.starts_with(['a', 'e', 'i', 'o', 'u']) { format!("an {k}") } else { format!("a {k}") }
}
/// Constants that are exact by definition in the SI: name, value, unit, dimension.
#[rustfmt::skip]
pub const CONSTANTS: &[(&str, &str, &str, Dim)] = &[
    ("speed of light", "299792458", "m/s", SP),
    ("standard gravity", "980665/100000", "m/s^2", [1, 0, -2, 0, 0, 0, 0, 0]),
    ("planck constant", "662607015/1000000000000000000000000000000000000000000", "J*s", [2, 1, -1, 0, 0, 0, 0, 0]),
    ("boltzmann constant", "1380649/100000000000000000000000000000", "J/K", [2, 1, -2, 0, -1, 0, 0, 0]),
    ("elementary charge", "1602176634/10000000000000000000000000000", "A*s", CH),
    ("avogadro constant", "602214076000000000000000", "1/mol", [0, 0, 0, 0, 0, -1, 0, 0]),
];
/// A named constant: value in SI, its unit.
pub fn constant(name: &str) -> Option<(Rat, &'static str, &'static str)> {
    let n = name.trim().trim_start_matches("the ").to_lowercase().replace("planck's", "planck").replace("avogadro's number", "avogadro constant");
    CONSTANTS.iter().find(|c| c.0 == n).map(|c| (rat(c.1), c.2, c.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn conv(v: &str, a: &str, b: &str) -> Result<String, String> {
        convert(&rat(v), a, b).ok_or("not units")?.map(|c| c.value.to_string())
    }
    fn calc(s: &str) -> Result<String, String> {
        calculate(s).ok_or("not a quantity")?.map(|c| format!("{} {}", c.value, c.unit).trim().into())
    }
    #[test]
    fn symbols_are_case_sensitive() {
        assert_eq!(conv("100", "mW", "W").unwrap(), "1/10");
        assert_eq!(conv("1", "MW", "W").unwrap(), "1000000");
        assert_eq!(conv("3", "Mm", "km").unwrap(), "3000");
        assert_eq!(conv("3", "mm", "m").unwrap(), "3/1000");
        assert_eq!(conv("100", "Mb/s", "MB/s").unwrap(), "25/2");
        assert_eq!(conv("1", "Tb", "GB").unwrap(), "125");
        assert_eq!(conv("1", "kb", "B").unwrap(), "125");
        assert_eq!(conv("1", "KB", "B").unwrap(), "1000");
        assert_eq!(conv("1", "KiB", "B").unwrap(), "1024");
        assert_eq!(conv("1", "Kilometers", "m").unwrap(), "1000");
        assert_eq!(conv("2", "KM", "m").unwrap(), "2000");
        assert_eq!(conv("1", "KG", "g").unwrap(), "1000");
        assert_eq!(conv("60", "MPH", "mph").unwrap(), "60");
        assert_eq!(conv("1", "kwh", "J").unwrap(), "3600000");
        for (a, b) in [("mw", "W"), ("MM", "m"), ("mb", "B"), ("M", "km"), ("Km", "m"), ("CAL", "J")] {
            assert!(conv("1", a, b).unwrap_err().contains("mean"), "{a}");
        }
        assert!(convert(&Rat::one(), "apples", "m").is_none());
        assert!(convert(&Rat::one(), "x", "y").is_none());
        // every symbol has one reading
        for (s, v) in &tables().syms {
            assert_eq!(v.len(), 1, "{s} has two readings");
        }
    }
    #[test]
    fn temperatures_and_calories() {
        assert_eq!(conv("100", "C", "F").unwrap(), "212");
        assert_eq!(conv("-40", "°F", "°C").unwrap(), "-40");
        assert_eq!(conv("0", "K", "C").unwrap(), "-5463/20");
        assert!(conv("-300", "C", "K").unwrap_err().contains("absolute zero"));
        assert!(conv("-1", "K", "C").unwrap_err().contains("absolute zero"));
        assert_eq!(conv("1", "Calorie", "J").unwrap(), "4184");
        assert_eq!(conv("1", "Cal", "kcal").unwrap(), "1");
        let c = convert(&Rat::one(), "calorie", "J").unwrap().unwrap();
        assert!(c.value == rat("4184/1000") && c.notes[0].contains("Food"));
        assert_eq!(conv("1", "mol", "mmol").unwrap(), "1000");
        assert_eq!(conv("1", "cd", "mcd").unwrap(), "1000");
    }
    #[test]
    fn quantity_arithmetic() {
        assert_eq!(calc("5 kg * 3 m/s^2 in N").unwrap(), "15 N");
        assert_eq!(calc("5 kg * 3 m/s^2").unwrap(), "15 N");
        assert_eq!(calc("2 m + 3 ft").unwrap(), "3643/1250 m");
        assert_eq!(calc("60 mph * 2.5 h in miles").unwrap(), "150 miles");
        assert_eq!(calc("100 km / 2 h in km/h").unwrap(), "50 km/h");
        assert_eq!(calc("5 in in cm").unwrap(), "127/10 cm");
        assert_eq!(calc("2 kW * 3 h to kWh").unwrap(), "6 kWh");
        assert_eq!(calc("1.5e3 g + 2 kg").unwrap(), "3500 g");
        assert!(calc("2 * 20 °C").is_err() && calc("20 °C / 2").is_err());
        assert_eq!(calc("9.81 N / kg * 70 kg").unwrap(), "6867/10 N");
        assert_eq!(calc("1 Mb/s * 8 s in kB").unwrap(), "1000 kB");
        assert_eq!(calc("(3 m)^2 in sq ft").unwrap().split(' ').next_back(), Some("ft"));
        assert_eq!(calc("20 °C in F").unwrap(), "68 F");
        assert!(calc("2 m + 3 s").unwrap_err().contains("length and time"));
        assert!(calc("5 kg in m").unwrap_err().contains("mass"));
        assert!(calc("20 C + 5 C").unwrap_err().contains("kelvin"));
        assert!(calc("2 mw + 1 W").unwrap_err().contains("mean"));
        assert!(calculate("2 + 3").is_none() && calculate("x^2 + 1").is_none() && calculate("sin(2 m)").is_none());
        assert!(calculate("solve x in m").is_none());
    }
}
