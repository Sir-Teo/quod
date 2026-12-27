//! What people type about steam, damp air, pipes, pumps and engines: any number of values with their units and names in any
//! order. Everything becomes one list, `{"pressure" -> 10 bar, "temperature" -> 250 °C}`, and a word that nothing here knows
//! makes the whole text one that is not understood.
use quod_area::unit::{self, quantity, typed};
use quod_area::{fold, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Units as they are typed, in small letters and without powers and brackets: (spelling, unit, what it measures).
const UNITS: &[(&str, &str, &str)] = &[
    ("bar bara", "bar", "p"), ("mbar", "mbar", "p"), ("hpa", "hPa", "p"), ("kpa", "kPa", "p"), ("mpa", "MPa", "p"), ("pa", "Pa", "p"), ("atm", "atm", "p"), ("psi psia", "psi", "p"), ("barg", "bar", "g"), ("psig", "psi", "g"), ("mmhg", "mmHg", "p"), ("inhg", "inHg", "p"),
    ("c \u{b0}c degc celsius degrees \u{b0} degreesc degreescelsius centigrade deg", "degC", "t"), ("f \u{b0}f degf fahrenheit degreesf degreesfahrenheit", "degF", "t"), ("k kelvin", "K", "t"),
    ("kj/kg", "kJ/kg", "h"), ("j/kg", "J/kg", "h"), ("mj/kg", "MJ/kg", "h"), ("btu/lb btu/lbm", "BTU/lb", "h"), ("kcal/kg", "kcal/kg", "h"),
    ("kj/kgk kj/kg/k kj/kg-k kj/kg*k", "kJ/(kg*K)", "s"), ("j/kgk j/kg/k j/kg-k j/kg*k", "J/(kg*K)", "s"),
    ("kg/m3", "kg/m^3", "d"), ("g/cm3", "g/cm^3", "d"), ("lb/ft3", "lb/ft^3", "d"), ("m3/kg", "m^3/kg", "v"), ("l/kg", "L/kg", "v"),
    ("l/s", "L/s", "q"), ("l/min lpm", "L/min", "q"), ("l/h", "L/h", "q"), ("ml/s", "mL/s", "q"), ("m3/h", "m^3/h", "q"), ("m3/s", "m^3/s", "q"), ("m3/min", "m^3/min", "q"), ("gpm gal/min", "gal/min", "q"), ("gph gal/h", "gal/h", "q"), ("cfm ft3/min", "ft^3/min", "q"), ("cfs ft3/s", "ft^3/s", "q"),
    ("kg/s", "kg/s", "m"), ("kg/h", "kg/h", "m"), ("t/h", "t/h", "m"), ("lb/h", "lb/h", "m"), ("lb/s", "lb/s", "m"), ("g/s", "g/s", "m"),
    ("m", "m", "l"), ("cm", "cm", "l"), ("mm", "mm", "l"), ("km", "km", "l"), ("in", "in", "l"), ("ft", "ft", "l"), ("mi", "mi", "l"),
    ("m/s", "m/s", "u"), ("ft/s fps", "ft/s", "u"), ("km/h", "km/h", "u"),
    ("w", "W", "w"), ("kw", "kW", "w"), ("mw", "MW", "w"), ("hp", "hp", "w"), ("rpm", "1/min", "r"), ("%", "", "%"),
    ("kg", "kg", "k"), ("g", "g", "k"), ("t", "t", "k"), ("lb", "lb", "k"), ("l", "L", "o"), ("m3", "m^3", "o"), ("gal", "gal", "o"),
    ("mpas", "mPa*s", "y"), ("pas pa*s", "Pa*s", "y"), ("cp", "mPa*s", "y"), ("min", "min", "z"), ("h", "h", "z"), ("s", "s", "z"),
];
/// Names of units that are words, one by one.
fn plain(w: &str) -> &str {
    match w {
        "litre" | "litres" | "liter" | "liters" => "l", "metre" | "metres" | "meter" | "meters" => "m", "millimetre" | "millimetres" | "millimeter" | "millimeters" => "mm", "centimetres" | "centimeters" => "cm",
        "inch" | "inches" => "in", "foot" | "feet" => "ft", "second" | "seconds" | "sec" => "s", "minute" | "minutes" | "mins" => "min", "hour" | "hours" | "hr" => "h", "gallon" | "gallons" => "gal", "bars" => "bar",
        "pounds" | "lbs" | "pound" => "lb", "kilograms" | "kilogram" | "kilos" => "kg", "tonnes" | "tonne" | "tons" => "t", "percent" => "%", "kilowatt" | "kilowatts" => "kw", "atmospheres" | "atmosphere" => "atm", "horsepower" => "hp", "watts" | "watt" => "w",
        _ => w,
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    /// A plain number.
    Bare(Expr),
    /// A value and what it measures.
    Of(Expr, &'static str),
    Word(String),
}
/// The text as numbers with their units, and words in small letters.
pub fn tokens(t: &str) -> Vec<Tok> {
    let t = fold(t).replace('\u{2212}', "-").replace(['\u{b3}'], "3").replace(['\u{b2}'], "2").replace(['^', '(', ')', '?', ';'], "").replace(['=', ':', '"'], " ").replace(" per ", "/").replace("cubic metres", "m3").replace("cubic meters", "m3").replace("cubic feet", "ft3")
        .replace("90 degree elbow", "elbow").replace("45 degree elbow", "half-elbow").replace("mm hg", "mmhg").replace("half inch", "1/2 in").replace("three quarter inch", "3/4 in").replace("quarter inch", "1/4 in").replace("degree ", "degrees ").replace(" litres/", " l/").replace(" liters/", " l/").replace(" gallons/", " gal/").replace("/hour", "/h").replace("/minute", "/min").replace("/second", "/s").replace("/hr", "/h").replace("relative humidity", "rh");
    // 10bar and 3/4in are two words each, 1,000 is one
    let mut w: Vec<String> = vec![];
    for p in t.split_whitespace() {
        let p = p.trim_end_matches([',', '.']);
        // DN100 is DN 100
        let p = p.strip_prefix("dn").filter(|r| r.starts_with(|c: char| c.is_ascii_digit())).map_or(p, |r| { w.push("dn".into()); r });
        let body = p.trim_start_matches('-');
        let k = if body.starts_with(|c: char| c.is_ascii_digit() || c == '.') { p.len() - body.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '/')).len() } else { 0 };
        w.extend([&p[..k], &p[k..]].iter().filter(|s| !s.is_empty()).map(|s| plain(s).to_string()));
    }
    let (mut out, mut k) = (vec![], 0);
    while k < w.len() {
        let Some(mut n) = typed(&w[k]).and_then(|n| n.as_rat()) else { out.push(Tok::Word(w[k].clone())); k += 1; continue };
        k += 1;
        // 1 1/2 in
        if let Some(f) = w.get(k).filter(|f| f.contains('/') && n >= Rat::one()).and_then(|f| typed(f)).and_then(|f| f.as_rat()).filter(|f| *f < Rat::one() && *f > Rat::zero()) { n = &n + &f; k += 1 }
        let found = (1..=3).rev().filter(|j| k + j <= w.len()).find_map(|j| {
            let u = w[k..k + j].concat();
            UNITS.iter().find(|x| x.0.split(' ').any(|s| s == u)).map(|x| (j, x))
        });
        // DN 40 in 50 m of pipe: "in" is a word there
        let small = matches!(out.last(), Some(Tok::Word(l)) if l == "dn");
        match found.filter(|f| !(small && f.1.0 == "in")) {
            None => out.push(if small { Tok::Of(quantity(Expr::rat(n), "mm"), "l") } else { Tok::Bare(Expr::rat(n)) }),
            Some((j, (_, _, "%"))) => { k += j; out.push(Tok::Of(Expr::rat(&n * &Rat::frac(1, 100)), "%")) }
            // A gauge begins at the pressure of the air
            Some((j, (_, u, "g"))) => { k += j; out.push(Tok::Of(above_vacuum(n, u), "p")) }
            Some((j, (_, u, what))) => {
                k += j;
                let gauge = *what == "p" && w.get(k).is_some_and(|g| g == "gauge");
                k += gauge as usize;
                out.push(Tok::Of(if gauge { above_vacuum(n, u) } else { quantity(Expr::rat(n), u) }, what))
            }
        }
    }
    out
}
fn above_vacuum(n: Rat, u: &str) -> Expr {
    let one = unit::unit(u).map_or(1.0, |u| u.factor.to_f64());
    quantity(crate::places(n.to_f64() + 101325.0 / one, 3), u)
}

// ---------- lists of named values ----------

pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
/// A quantity in base units, a plain number as it is.
pub fn si(e: &Expr) -> Option<f64> {
    let Some([v, _]) = e.args_of("Quantity") else { return quod_area::draw::num(e) };
    let u = unit::of(e)?;
    Some(quod_area::draw::num(v)? * u.factor.to_f64() + u.zero.to_f64()).filter(|x| x.is_finite())
}
pub fn get<'e>(case: &'e Expr, name: &str) -> Option<&'e Expr> {
    case.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(name)).map(|r| &r[1])
}
pub fn num(case: &Expr, name: &str) -> Option<f64> {
    get(case, name).and_then(si)
}
pub fn text<'e>(case: &'e Expr, name: &str) -> &'e str {
    get(case, name).and_then(Expr::as_str).unwrap_or("")
}
/// The value, or a sentence that says what is missing.
pub fn need(cx: &Cx, case: &Expr, name: &'static str) -> R<f64> {
    match num(case, name) { Some(x) => Ok(x), None => cx.refuse(No::Input, quod_area::say!("The {name} is missing", name)) }
}
/// Somebody who types psi, inches or Fahrenheit gets such units back.
pub fn american(case: &Expr) -> bool {
    // Pipes are sold in inches in many countries, so inches alone say little beside litres and metres
    let (mut us, mut inch, mut other) = (false, false, false);
    case.any(&mut |e| { match e.args_of("Quantity").and_then(|a| a[1].as_str()) { Some("psi" | "degF" | "ft" | "gal/min" | "gal" | "ft^3/min" | "ft/s" | "lb" | "lb/h" | "lb/s" | "BTU/lb" | "inHg" | "hp") => us = true, Some("in") => inch = true, Some(_) => other = true, None => {} } false });
    us || inch && !other
}
/// The names that a list may have, each with a unit that says what it measures. "" is a plain number, "words" a text.
pub type Names = &'static [(&'static str, &'static str)];
pub fn is_case(e: &Expr, names: Names) -> bool {
    let Some(v) = e.args_of("List") else { return false };
    !v.is_empty() && v.iter().enumerate().all(|(k, r)| {
        let Some([n, x]) = r.args_of("Rule") else { return false };
        let Some(want) = n.as_str().and_then(|n| names.iter().find(|w| w.0 == n)) else { return false };
        !v[..k].iter().any(|o| o.args_of("Rule").is_some_and(|o| o[0] == *n)) && match want.1 {
            "words" => x.as_str().is_some(),
            "fittings" => x.args_of("List").is_some_and(|l| !l.is_empty() && l.iter().all(|f| matches!(f.args_of("List"), Some([n, w]) if w.as_str().is_some() && n.as_int().is_some_and(|n| n.to_i64().is_some_and(|n| (1..1000).contains(&n)))))),
            "" => quod_area::draw::num(x).is_some(),
            u => unit::is(x) && unit::of(x).map(|u| u.dim) == unit::unit(u).map(|u| u.dim) && si(x).is_some_and(|x| x >= 0.0),
        }
    })
}
/// `pressure 10 bar, temperature 250 °C`, in words that the readers here take back.
pub fn said(e: &Expr) -> String {
    let one = |v: &Expr| match (v.args_of("Quantity"), v.args_of("List")) {
        (Some([n, u]), _) => format!("{} {}", plainly(n), match u.as_str() { Some("1/min") => "rpm", Some("degC") => "\u{b0}C", Some("degF") => "\u{b0}F", u => u.unwrap_or("") }),
        (_, Some(l)) => l.iter().filter_map(|f| Some(format!("{} {}", f.args().first()?, f.args().get(1)?.as_str()?))).collect::<Vec<_>>().join(" and "),
        _ => v.as_str().map_or_else(|| plainly(v), String::from),
    };
    let part = |r: &[Expr]| {
        let n = r[0].as_str().unwrap_or("");
        match (n, r[1].as_rat()) {
            ("form" | "fluid", _) => one(&r[1]),
            ("humidity" | "efficiency" | "turbine" | "pump", Some(x)) => format!("{n} {} %", plainly(&Expr::rat(&x * &Rat::from(100)))),
            _ => format!("{n} {}", one(&r[1])),
        }
    };
    e.args().iter().filter_map(|r| r.args_of("Rule")).map(part).collect::<Vec<_>>().join(", ")
}
/// 1.5 and not 3/2, if that is short.
fn plainly(n: &Expr) -> String {
    match n.as_rat() { Some(r) => { let x = format!("{}", r.to_f64()); if x.len() < 9 { x } else { n.to_string() } } None => n.to_string() }
}
/// Puts names to the values of a text. `class` says what a value without a name is, `label` what a word before or behind a
/// value says it is; words of neither sort have to be in `quiet`.
struct Sorter {
    out: Vec<(&'static str, Expr)>,
}
impl Sorter {
    fn put(&mut self, name: &'static str, v: Expr) -> Option<()> {
        // Air ducts with 5 m/s air: the same thing said twice is no contradiction
        if let Some(o) = self.out.iter().find(|o| o.0 == name) { return (o.1 == v).then_some(()) }
        self.out.push((name, v));
        Some(())
    }
    fn has(&self, name: &str) -> bool {
        self.out.iter().any(|o| o.0 == name)
    }
    fn done(self) -> Expr {
        Expr::list(self.out.into_iter().map(|(n, v)| rule(n, v)).collect())
    }
}
const QUIET: &str = "at and of with a an the in is has have for , & under when from by to on it its if that where some";
fn quiet(w: &str, more: &str) -> bool {
    QUIET.split(' ').chain(more.split(' ')).any(|q| q == w)
}

// ---------- water and steam ----------

pub const STEAM: Names = &[("form", "words"), ("pressure", "Pa"), ("temperature", "K"), ("quality", ""), ("enthalpy", "J/kg"), ("entropy", "J/(kg*K)"), ("density", "kg/m^3"), ("volume", "m^3/kg")];
pub fn is_steam(e: &Expr) -> bool {
    // Nothing known is a state too: that of a chart without a point in it
    e.args_of("List").is_some_and(<[Expr]>::is_empty) || is_case(e, STEAM) && e.args().len() > 1 && matches!(text(e, "form"), "water" | "steam" | "boiling water" | "saturated steam" | "wet steam") && num(e, "quality").is_none_or(|x| x >= 0.0)
        || is_case(e, STEAM) && get(e, "form").is_none() && num(e, "quality").is_none_or(|x| x >= 0.0)
}
/// `steam at 10 bar and 250 C`, `saturated water at 100 c`, `wet steam 10 bar x = 0.9`. One of the words water and steam has
/// to be there, so that a question about something else is not taken for one about steam.
pub fn steam(t: &str) -> Option<Expr> {
    let v = tokens(t);
    let words: Vec<&str> = v.iter().filter_map(|t| if let Tok::Word(w) = t { Some(&w[..]) } else { None }).collect();
    let any = |l: &[&str]| words.iter().any(|w| l.contains(w));
    // "saturated liquid" is water that just boils
    if !any(&["steam", "water", "vapour", "vapor", "h2o"]) && !(any(&["saturated"]) && any(&["liquid"])) { return None }
    // "steam at 10 bar density" asks for the density, and is no state
    if v.iter().rev().map_while(|t| if let Tok::Word(w) = t { Some(&w[..]) } else { None }).any(|w| ["enthalpy", "entropy", "density", "volume"].contains(&w)) { return None }
    let gas = any(&["steam", "vapour", "vapor"]);
    let full = any(&["saturated", "dry", "saturation"]);
    let form = if any(&["wet"]) { "wet steam" } else if gas && full { "saturated steam" } else if gas { "steam" } else if full || any(&["boiling"]) { "boiling water" } else { "water" };
    let mut s = Sorter { out: vec![("form", Expr::str(form))] };
    let label = |w: &str| match w { "quality" | "dryness" | "x" | "fraction" => Some("quality"), _ => None };
    let mut next = None;
    for (k, tok) in v.iter().enumerate() {
        match tok {
            Tok::Word(w) => {
                if let Some(l) = label(w) { next = Some(l); continue }
                if !quiet(w, "steam water vapour vapor h2o saturated saturation dry superheated wet boiling liquid pressure temperature enthalpy entropy density specific volume absolute abs h s p t v state conditions compressed subcooled hot cold pure") { return None }
            }
            Tok::Of(e, c) => s.put(match *c { "p" => "pressure", "t" => "temperature", "h" => "enthalpy", "s" => "entropy", "d" => "density", "v" => "volume", "%" => "quality", _ => return None }, e.clone())?,
            Tok::Bare(e) => {
                let after = v.get(k + 1).is_some_and(|w| matches!(w, Tok::Word(w) if label(w).is_some()));
                if next.take() != Some("quality") && !after { return None }
                s.put("quality", e.clone())?
            }
        }
    }
    Some(s.done()).filter(is_steam).filter(|e| e.args().len() > 1)
}

/// The same without the word, where the question has it elsewhere: `steam enthalpy at 10 bar`.
pub fn steam_values(t: &str) -> Option<Expr> {
    steam(t).or_else(|| Some(Expr::list(steam(&format!("water {t}"))?.args().iter().filter(|r| !r.args_of("Rule").is_some_and(|r| r[0].as_str() == Some("form"))).cloned().collect())))
}
pub fn sort(t: &str) -> Option<Expr> {
    Some(Expr::str(match t.trim().to_lowercase().trim_end_matches("'s") { "steam" | "water vapour" | "water vapor" => "steam", "saturated steam" => "saturated steam", "water" | "liquid water" => "water", _ => return None }))
}

// ---------- damp air ----------

pub const AIR: Names = &[("temperature", "K"), ("humidity", ""), ("wet bulb", "K"), ("dew point", "K"), ("humidity ratio", ""), ("pressure", "Pa"), ("height", "m"), ("flow", "m^3/s")];
pub fn is_air(e: &Expr) -> bool {
    is_case(e, AIR) && get(e, "temperature").is_some() && num(e, "humidity").is_none_or(|x| x >= 0.0) && num(e, "humidity ratio").is_none_or(|x| (0.0..1.0).contains(&x))
}
/// `air at 25 C and 50% humidity`, `30 C, wet bulb 22 C at 1500 m`, `1000 m3/h of air at 30 c 60%`
pub fn air(t: &str) -> Option<Expr> {
    let t = t.to_lowercase().replace("wet bulb", "wetbulb").replace("wet-bulb", "wetbulb").replace("dew point", "dewpoint").replace("dry bulb", "drybulb").replace("dry-bulb", "drybulb").replace("sea level", "sealevel").replace("humidity ratio", "ratio").replace("g/kg", "gkg");
    let mut s = Sorter { out: vec![] };
    let mut last = "";
    let v = tokens(&t);
    for (k, tok) in v.iter().enumerate() {
        match tok {
            Tok::Word(w) => match &w[..] {
                "wetbulb" => last = "wet bulb",
                "dewpoint" => last = "dew point",
                "drybulb" | "temperature" => last = "",
                "ratio" => last = "humidity ratio",
                "dry" => s.put("humidity", Expr::from(0))?,
                "saturated" => s.put("humidity", Expr::from(1))?,
                "gkg" if k > 0 => {}
                w if quiet(w, "air humid moist damp humidity rh relative pressure altitude height above sealevel high outside inside outdoor indoor outdoors indoors room") => {}
                _ => return None,
            },
            Tok::Of(e, "t") => {
                let after = matches!(v.get(k + 1), Some(Tok::Word(w)) if w == "wetbulb" || w == "dewpoint") && s.has("temperature") && !matches!(v.get(k + 2), Some(Tok::Of(_, "t")));
                let name = if after { if v[k + 1] == Tok::Word("wetbulb".into()) { "wet bulb" } else { "dew point" } } else if last.is_empty() || last == "humidity ratio" { "temperature" } else { last };
                last = "";
                s.put(name, e.clone())?
            }
            Tok::Of(e, "%") => s.put("humidity", e.clone())?,
            Tok::Of(e, "p") => s.put("pressure", e.clone())?,
            Tok::Of(e, "l") => s.put("height", e.clone())?,
            Tok::Of(e, "q") => s.put("flow", e.clone())?,
            // 8 g/kg
            Tok::Bare(e) if v.get(k + 1) == Some(&Tok::Word("gkg".into())) => s.put("humidity ratio", Expr::rat(&e.as_rat()? * &Rat::frac(1, 1000)))?,
            Tok::Bare(e) if last == "humidity ratio" => { last = ""; s.put("humidity ratio", e.clone())? }
            _ => return None,
        }
    }
    if ["humidity", "wet bulb", "dew point", "humidity ratio"].iter().filter(|n| s.has(n)).count() > 1 || s.has("pressure") && s.has("height") { return None }
    Some(s.done()).filter(is_air)
}
/// The same with how damp it is.
pub fn damp_air(t: &str) -> Option<Expr> {
    air(t).filter(is_damp)
}
/// To ask for the humidity makes sense only where it is not given.
pub fn is_unknown(e: &Expr) -> bool { is_damp(e) && get(e, "humidity").is_none() }
pub fn is_damp(e: &Expr) -> bool {
    is_air(e) && ["humidity", "wet bulb", "dew point", "humidity ratio"].iter().any(|n| get(e, n).is_some())
}

// ---------- pipes ----------

pub const PIPE: Names = &[("fluid", "words"), ("flow", "m^3/s"), ("speed", "m/s"), ("length", "m"), ("diameter", "m"), ("drop", "Pa"), ("material", "words"), ("roughness", "m"), ("temperature", "K"), ("rise", "m"), ("fall", "m"), ("fittings", "fittings"), ("density", "kg/m^3"), ("viscosity", "Pa*s")];
/// The roughness of new pipes in mm, and what people call them. EPANET 2.2 User Manual, table 3.2, in thousandths of a foot.
pub const MATERIALS: &[(&str, &str, f64)] = &[
    ("plastic", "plastic pvc pe pex hdpe polyethylene pvc-u cpvc smooth hose garden", 0.005), ("steel", "steel", 0.15), ("galvanized iron", "galvanized galvanised iron", 0.5), ("cast iron", "cast", 0.85),
];
/// What a bend or a valve costs in units of v^2/(2 g). EPANET 2.2 User Manual, table 3.3.
pub const FITTINGS: &[(&str, &str, f64)] = &[
    ("elbow", "elbow elbows bend bends", 0.9), ("half elbow", "half-elbow half-elbows", 0.4), ("globe valve", "globe", 10.0), ("angle valve", "angle", 5.0), ("check valve", "check", 2.5), ("gate valve", "gate", 0.2), ("tee", "tee tees", 1.8), ("entrance", "entrance inlet", 0.5), ("exit", "exit outlet", 1.0),
];
pub fn is_pipe(e: &Expr) -> bool {
    is_case(e, PIPE) && ["speed", "length", "diameter"].iter().all(|n| num(e, n).is_none_or(|x| x > 0.0)) && (get(e, "material").is_none() || MATERIALS.iter().any(|m| m.0 == text(e, "material")))
        && matches!(text(e, "fluid"), "" | "water" | "air") && get(e, "fittings").is_none_or(|f| f.args().iter().all(|p| FITTINGS.iter().any(|x| p.args()[1].as_str() == Some(x.0))))
}
/// `3 L/s in 50 m of 40 mm steel pipe with 4 elbows`, `2 bar drop over 30 m, 20 mm pipe`
pub fn pipe(t: &str) -> Option<Expr> {
    let mut s = Sorter { out: vec![] };
    let (mut last, mut sizes, mut fit, mut count) = ("", vec![], vec![], None::<Expr>);
    // Another fluid is known by its density and its viscosity; "density 900" means kg/m^3
    let (mut other, mut dense) = (false, false);
    let v = tokens(&t.to_lowercase().replace("cast iron", "cast").replace("pressure drop", "drop").replace("garden hose", "hose").replace("per metre", "1 m long").replace("per meter", "1 m long").replace("per foot", "1 ft long"));
    let word = |k: usize| match v.get(k) { Some(Tok::Word(w)) => &w[..], _ => "" };
    let mut used = 0;
    for (k, tok) in v.iter().enumerate() {
        match tok {
            // It has named the value before it
            Tok::Word(_) if k > 0 && k == used => continue,
            Tok::Word(w) => {
                if let Some(m) = MATERIALS.iter().find(|m| m.1.split(' ').any(|x| x == w)) {
                    if !(w == "iron" && s.has("material")) { s.put("material", Expr::str(m.0))? }
                } else if let Some(f) = FITTINGS.iter().find(|f| f.1.split(' ').any(|x| x == w)) {
                    fit.push(Expr::list(vec![count.take().unwrap_or(Expr::from(1)), Expr::str(f.0)]));
                } else {
                    match &w[..] {
                        "diameter" | "dn" | "bore" | "id" => last = "diameter",
                        "long" | "length" => last = "length",
                        "rise" | "rising" | "uphill" | "up" | "higher" | "climbs" => last = "rise",
                        "fall" | "falls" | "falling" | "downhill" | "down" | "lower" => last = "fall",
                        "oil" | "fluid" | "liquid" | "glycerine" | "glycerin" | "honey" | "syrup" | "milk" => other = true,
                        "density" => dense = true,
                        "roughness" => last = "roughness",
                        "water" => s.put("fluid", Expr::str("water"))?,
                        "air" => s.put("fluid", Expr::str("air"))?,
                        w if quiet(w, "pipe pipes pipeline tube duct ducts no more than most least max maximum laminar drop loss pressure flow flowing flows speed velocity through over along inside internal inner temperature viscosity valve valves fittings wide new line which") => {}
                        _ => return None,
                    }
                }
                continue;
            }
            Tok::Of(e, "q") => s.put("flow", e.clone())?,
            Tok::Of(e, "u") => s.put("speed", e.clone())?,
            Tok::Of(e, "p") => s.put("drop", e.clone())?,
            Tok::Of(e, "t") => s.put("temperature", e.clone())?,
            Tok::Of(e, "d") => s.put("density", e.clone())?,
            Tok::Of(e, "y") => s.put("viscosity", e.clone())?,
            Tok::Of(e, "l") => {
                let name = if !last.is_empty() { last } else {
                    used = k + 1;
                    match word(k + 1) { "long" | "length" => "length", "diameter" | "bore" | "id" | "wide" | "internal" | "inner" => "diameter", "rise" | "uphill" | "up" | "higher" => "rise", "fall" | "downhill" | "down" | "lower" => "fall", _ => { used = 0; "" } }
                };
                if name.is_empty() { sizes.push(e.clone()) } else { s.put(name, e.clone())? }
            }
            Tok::Bare(e) if e.as_int().is_some() && FITTINGS.iter().any(|f| f.1.split(' ').any(|x| x == word(k + 1))) => { count = Some(e.clone()); }
            Tok::Bare(e) if dense && si(e).is_some_and(|x| x >= 10.0) => { dense = false; s.put("density", quantity(e.clone(), "kg/m^3"))? }
            _ => return None,
        }
        last = "";
    }
    if !fit.is_empty() { s.put("fittings", Expr::list(fit))? }
    // Two lengths without a name: a pipe is longer than it is wide
    sizes.sort_by(|a, b| si(a).partial_cmp(&si(b)).unwrap_or(std::cmp::Ordering::Equal));
    for e in sizes.iter() {
        let name = match (s.has("diameter"), s.has("length")) { (false, false) if sizes.len() == 1 && si(e)? > 1.5 => "length", (false, _) => "diameter", (true, false) => "length", _ => return None };
        s.put(name, e.clone())?;
    }
    if other && !s.has("viscosity") || s.has("rise") && s.has("fall") { return None }
    Some(s.done()).filter(is_pipe)
}

/// One value alone, in the units that plumbers use too: 400 gpm, 3/4 in.
fn only(t: &str, what: &str) -> Option<Expr> {
    match &tokens(t)[..] { [Tok::Of(e, c)] if *c == what => Some(e.clone()), _ => None }
}
/// A pressure as a gauge shows it, counted from the vacuum from here on.
pub fn a_gauge(t: &str) -> Option<Expr> {
    let v = tokens(t);
    let t = fold(t);
    match &v[..] { [Tok::Of(e, "p")] if ["gauge", "barg", "psig"].iter().any(|w| t.contains(w)) => Some(e.clone()), _ => None }
}
/// What drives a jet is the pressure above that of the air, whether somebody writes gauge behind it or not.
pub fn a_push(t: &str) -> Option<Expr> {
    let t = fold(t);
    if t.contains("abs") { return None }
    only(&t.replace("barg", "bar").replace("psig", "psi").replace("overpressure", "").replace("gauge", "").replace("water pressure", "").replace("pressure", ""), "p")
}
pub fn a_flow(t: &str) -> Option<Expr> { only(t, "q") }
pub fn a_width(t: &str) -> Option<Expr> { only(t, "l").filter(is_width) }
pub fn a_speed(t: &str) -> Option<Expr> { only(t, "u") }
pub fn is_push(e: &Expr) -> bool { is_case(&Expr::list(vec![rule("drop", e.clone())]), PIPE) }
pub fn is_flow(e: &Expr) -> bool { is_case(&Expr::list(vec![rule("flow", e.clone())]), PIPE) }
pub fn is_speed(e: &Expr) -> bool { is_case(&Expr::list(vec![rule("speed", e.clone())]), PIPE) }
pub fn is_width(e: &Expr) -> bool { is_case(&Expr::list(vec![rule("diameter", e.clone())]), PIPE) && si(e).is_some_and(|x| x > 0.0) }

// ---------- pumps, tanks and engines ----------

pub const PUMP: Names = &[("flow", "m^3/s"), ("head", "m"), ("pressure", "Pa"), ("efficiency", ""), ("speed", "1/s"), ("new speed", "1/s"), ("power", "W"), ("temperature", "K"), ("height", "m"), ("loss", "m"), ("suction", "m"), ("flooded", "m"), ("time", "s")];
fn is_part(e: &Expr, name: &str) -> bool {
    num(e, name).is_none_or(|x| x > 0.0 && x <= 1.0)
}
pub fn is_pump(e: &Expr) -> bool {
    is_case(e, PUMP) && num(e, "efficiency").is_none_or(|x| x > 0.0)
}
/// `10 m3/h to 20 m at 60 %`, `400 gpm 48 ft 45 kW 1800 rpm to 3600 rpm`, `suction lift 3 m, loss 1 m, 20 c`
pub fn pump(t: &str) -> Option<Expr> {
    let mut s = Sorter { out: vec![] };
    let mut last = "";
    let v = tokens(&t.to_lowercase().replace("friction loss", "loss").replace("suction lift", "suction").replace("flooded suction", "flooded").replace("suction head", "flooded").replace("above the pump", "flooded").replace("above pump", "flooded").replace("below the pump", "suction").replace("below pump", "suction").replace("above sea level", "altitude").replace("a pump", "pump"));
    let mut used = 0;
    for (k, tok) in v.iter().enumerate() {
        let next = match v.get(k + 1) { Some(Tok::Word(w)) => &w[..], _ => "" };
        match tok {
            Tok::Word(_) if k > 0 && k == used => continue,
            Tok::Word(w) => {
                match &w[..] {
                    "loss" | "losses" | "friction" => last = "loss",
                    "suction" | "lift" | "suck" => last = "suction",
                    "flooded" => last = "flooded",
                    "altitude" => last = "height",
                    w if quiet(w, "pump pumps pumping needed water head high height up efficiency efficient power flow flowing speed running runs increased decreased slowed sped changed new uphill hydraulic kw into tank raises lifts raise pumps level surface open") => {}
                    _ => return None,
                }
                continue;
            }
            Tok::Of(e, "q") => s.put("flow", e.clone())?,
            Tok::Of(e, "p") => s.put("pressure", e.clone())?,
            Tok::Of(e, "%") => s.put("efficiency", e.clone())?,
            Tok::Of(e, "w") => s.put("power", e.clone())?,
            Tok::Of(e, "t") => s.put("temperature", e.clone())?,
            Tok::Of(e, "z") => s.put("time", e.clone())?,
            Tok::Of(e, "r") => { let n = if s.has("speed") { "new speed" } else { "speed" }; s.put(n, e.clone())? }
            Tok::Of(e, "l") => {
                let behind = match next { "altitude" => "height", "loss" => "loss", "suction" => "suction", "flooded" => "flooded", _ => "" };
                if last.is_empty() && !behind.is_empty() { used = k + 1 }
                s.put(if !last.is_empty() { last } else if behind.is_empty() { "head" } else { behind }, e.clone())?
            }
            Tok::Bare(e) if last.is_empty() && num_between(e) => s.put("efficiency", e.clone())?,
            _ => return None,
        }
        last = "";
    }
    Some(s.done()).filter(is_pump)
}
fn num_between(e: &Expr) -> bool {
    si(e).is_some_and(|x| x > 0.0 && x <= 1.0)
}

pub const VENTURI: Names = &[("inlet", "m"), ("throat", "m"), ("drop", "Pa"), ("density", "kg/m^3"), ("coefficient", "")];
pub fn is_venturi(e: &Expr) -> bool {
    is_case(e, VENTURI) && is_part(e, "coefficient") && ["inlet", "throat", "drop"].iter().all(|n| num(e, n).is_some_and(|x| x > 0.0))
}
/// `100 mm inlet 50 mm throat 20 kPa`: of two widths without a name the smaller one is the throat.
pub fn venturi(t: &str) -> Option<Expr> {
    let mut s = Sorter { out: vec![] };
    let (mut last, mut used, mut sizes) = ("", 0, vec![]);
    let v = tokens(t);
    let name_of = |w: &str| match w { "inlet" | "pipe" | "entrance" => "inlet", "throat" | "narrow" | "constriction" => "throat", _ => "" };
    for (k, tok) in v.iter().enumerate() {
        match tok {
            Tok::Word(_) if k > 0 && k == used => continue,
            Tok::Word(w) => {
                if !name_of(w).is_empty() { last = name_of(w) } else if matches!(&w[..], "coefficient" | "cd") { last = "coefficient" } else if !quiet(w, "water diameter diameters pressure difference drop differential shows shown reads measured dp discharge flowing carrying meter density wide") { return None }
                continue;
            }
            Tok::Of(e, "l") => {
                let behind = match v.get(k + 1) { Some(Tok::Word(w)) => name_of(w), _ => "" };
                if last.is_empty() && !behind.is_empty() { used = k + 1 }
                match if last.is_empty() { behind } else { last } { "" => sizes.push(e.clone()), n => s.put(n, e.clone())? }
            }
            Tok::Of(e, "p") => s.put("drop", e.clone())?,
            Tok::Of(e, "d") => s.put("density", e.clone())?,
            Tok::Bare(e) if last == "coefficient" => s.put("coefficient", e.clone())?,
            _ => return None,
        }
        last = "";
    }
    sizes.sort_by(|a, b| si(b).partial_cmp(&si(a)).unwrap_or(std::cmp::Ordering::Equal));
    for e in sizes { let n = if s.has("inlet") { "throat" } else { "inlet" }; s.put(n, e)? }
    Some(s.done()).filter(is_venturi)
}

pub const TANK: Names = &[("hole", "m"), ("height", "m"), ("diameter", "m"), ("pressure", "Pa"), ("coefficient", "")];
pub fn is_tank(e: &Expr) -> bool {
    is_case(e, TANK) && is_part(e, "coefficient") && ["hole", "height", "diameter"].iter().all(|n| num(e, n).is_none_or(|x| x > 0.0)) && get(e, "hole").is_some()
}
/// `a 1 cm hole 2 m below the water`, `1 m diameter 2 m high tank through a 5 cm hole`
pub fn tank(t: &str) -> Option<Expr> {
    let mut s = Sorter { out: vec![] };
    let (mut last, mut used) = ("", 0);
    let v = tokens(t);
    let name_of = |w: &str| Some(match w { "hole" | "opening" | "orifice" | "outlet" | "nozzle" | "drain" => "hole", "deep" | "high" | "tall" | "below" | "above" | "head" | "depth" | "height" => "height", "diameter" | "wide" | "across" => "diameter", _ => return None });
    for (k, tok) in v.iter().enumerate() {
        match tok {
            Tok::Word(_) if k <= used && k > 0 => continue,
            Tok::Word(w) => {
                match &w[..] {
                    "coefficient" | "cd" => last = "coefficient",
                    w if name_of(w).is_some() => last = name_of(w)?,
                    w if quiet(w, "tank barrel cylinder cylindrical water round circular through below above surface level full filled bottom side large discharge under pressure pipe") => {}
                    _ => return None,
                }
                continue;
            }
            Tok::Of(e, "l") => {
                // A word behind the value names it: 1 cm round hole, 2 m of water above
                let behind = || v[k + 1..].iter().take(4).map_while(|t| if let Tok::Word(w) = t { Some(&w[..]) } else { None }).enumerate().find_map(|(j, w)| Some((k + 1 + j, name_of(w)?)));
                let name = if last.is_empty() { let (j, n) = behind()?; used = j; n } else { last };
                s.put(name, e.clone())?
            }
            Tok::Of(e, "p") => s.put("pressure", e.clone())?,
            Tok::Bare(e) if last == "coefficient" => s.put("coefficient", e.clone())?,
            _ => return None,
        }
        last = "";
    }
    Some(s.done()).filter(is_tank)
}

pub const PLANT: Names = &[("pressure", "Pa"), ("temperature", "K"), ("condenser", "Pa"), ("condenser temperature", "K"), ("turbine", ""), ("pump", "")];
pub fn is_plant(e: &Expr) -> bool {
    is_case(e, PLANT) && is_part(e, "turbine") && is_part(e, "pump") && get(e, "pressure").is_some() && (get(e, "condenser").is_some() != get(e, "condenser temperature").is_some())
}
/// `80 bar 500 C, condenser 0.1 bar`, `boiler 80 bar 500 c condenser 45 c turbine 85%`: the first values are those of the boiler.
pub fn plant(t: &str) -> Option<Expr> {
    let mut s = Sorter { out: vec![] };
    let mut last = "";
    for tok in tokens(&t.to_lowercase().replace("isentropic", "")) {
        match tok {
            Tok::Word(w) => {
                match &w[..] {
                    "condenser" | "exhaust" | "condensing" => last = "condenser",
                    "turbine" => last = "turbine",
                    "pump" => last = "pump",
                    "boiler" | "inlet" => last = "",
                    w if quiet(w, "steam pressure temperature efficiency between live superheated water") => {}
                    _ => return None,
                }
            }
            Tok::Of(e, "p") => { let n = if last == "condenser" || s.has("pressure") { "condenser" } else { "pressure" }; s.put(n, e)? }
            Tok::Of(e, "t") => { let n = if last == "condenser" || s.has("temperature") { "condenser temperature" } else { "temperature" }; s.put(n, e)? }
            Tok::Of(e, "%") => s.put(if last == "pump" { "pump" } else { "turbine" }, e)?,
            Tok::Bare(e) if num_between(&e) && matches!(last, "turbine" | "pump") => s.put(if last == "pump" { "pump" } else { "turbine" }, e)?,
            _ => return None,
        }
    }
    Some(s.done()).filter(is_plant)
}

pub const PRESS: Names = &[("flow", "m^3/s"), ("mass flow", "kg/s"), ("from", "Pa"), ("to", "Pa"), ("temperature", "K"), ("efficiency", ""), ("ratio", "")];
pub fn is_press(e: &Expr) -> bool {
    is_case(e, PRESS) && is_part(e, "efficiency") && (get(e, "to").is_some() || get(e, "ratio").is_some()) && num(e, "ratio").is_none_or(|r| r > 0.0)
}
/// `100 m3/h of air from 1 to 8 bar at 20 C with 75 %`
pub fn press(t: &str) -> Option<Expr> {
    let mut s = Sorter { out: vec![] };
    let (v, mut bare, mut ratio) = (tokens(t), None, false);
    for (k, tok) in v.iter().enumerate() {
        match tok {
            Tok::Word(w) if w == "ratio" => ratio = true,
            Tok::Word(w) if quiet(w, "air pressure compressor compressed efficiency isentropic flow free inlet starting begins up efficient") => {}
            Tok::Of(e, "q") => s.put("flow", e.clone())?,
            Tok::Of(e, "m") => s.put("mass flow", e.clone())?,
            Tok::Of(e, "t") => s.put("temperature", e.clone())?,
            Tok::Of(e, "%") => s.put("efficiency", e.clone())?,
            Tok::Of(e, "p") => {
                // 1 to 8 bar
                if let Some(b) = bare.take() { s.put("from", quantity(b, e.args().get(1)?.as_str()?))? }
                let n = if s.has("from") || matches!(k.checked_sub(1).map(|k| &v[k]), Some(Tok::Word(w)) if w == "to") && !v[k + 1..].iter().any(|t| matches!(t, Tok::Of(_, "p"))) { "to" } else { "from" };
                s.put(n, e.clone())?
            }
            Tok::Bare(e) if ratio => { ratio = false; s.put("ratio", e.clone())? }
            Tok::Bare(e) if bare.is_none() => bare = Some(e.clone()),
            _ => return None,
        }
    }
    if bare.is_some() { return None }
    Some(s.done()).filter(is_press)
}

pub const BOILER: Names = &[("mass", "kg"), ("mass flow", "kg/s"), ("pressure", "Pa"), ("temperature", "K"), ("feed", "K")];
pub fn is_boiler(e: &Expr) -> bool {
    is_case(e, BOILER) && (get(e, "pressure").is_some() || get(e, "temperature").is_some()) && (get(e, "mass").is_some() != get(e, "mass flow").is_some())
}
/// `10 kg of steam at 8 bar from water at 15 C`, `500 kg/h steam 8 bar feed water 60 c`
pub fn boiler(t: &str) -> Option<Expr> {
    let mut s = Sorter { out: vec![] };
    let (mut feed, mut steam) = (false, false);
    for tok in tokens(t) {
        match tok {
            Tok::Word(w) => match &w[..] {
                "water" | "feed" | "feedwater" => feed = true,
                "steam" => { feed = false; steam = true }
                w if quiet(w, "saturated superheated dry boiler produce make into") => {}
                _ => return None,
            },
            Tok::Of(e, "k") => s.put("mass", e)?,
            Tok::Of(e, "m") => s.put("mass flow", e)?,
            Tok::Of(e, "p") => s.put("pressure", e)?,
            Tok::Of(e, "t") => s.put(if feed { "feed" } else { "temperature" }, e)?,
            _ => return None,
        }
    }
    Some(s.done()).filter(|e| steam && is_boiler(e))
}

/// `from 100 to 200 C`, `1 to 10 bar`: both ends of a table.
pub fn ends(t: &str) -> Option<Expr> {
    let v: Vec<Tok> = tokens(t).into_iter().filter(|t| !matches!(t, Tok::Word(w) if quiet(w, "between") && w != "in")).collect();
    let (a, b) = match &v[..] {
        [Tok::Bare(a), Tok::Of(b, "p" | "t")] => (quantity(a.clone(), b.args().get(1)?.as_str()?), b.clone()),
        [Tok::Of(a, x @ ("p" | "t")), Tok::Of(b, y)] if x == y => (a.clone(), b.clone()),
        _ => return None,
    };
    Some(Expr::list(vec![a, b])).filter(is_ends)
}
pub fn is_ends(e: &Expr) -> bool {
    let like = |e: &Expr, u: &str| unit::is(e) && unit::of(e).map(|u| u.dim) == unit::unit(u).map(|u| u.dim);
    matches!(e.args_of("List"), Some([a, b]) if ["Pa", "K"].iter().any(|u| like(a, u) && like(b, u)) && matches!((si(a), si(b)), (Some(x), Some(y)) if x >= 0.0 && y > x))
}
/// Two streams of air: `1000 m3/h at 30 C 60% with 2000 m3/h at 15 C 40%`; without flows they are equal parts.
pub fn two_airs(t: &str) -> Option<Expr> {
    let t = t.to_lowercase();
    [" with ", " and ", " to ", " into "].iter().find_map(|w| t.match_indices(w).find_map(|(k, _)| Some(Expr::list(vec![damp_air(&t[..k])?, damp_air(&t[k + w.len()..])?])))).filter(is_two_airs)
}
pub fn is_two_airs(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([a, b]) if is_damp(a) && is_damp(b))
}
pub fn said_two(e: &Expr) -> String {
    e.args().iter().map(said).collect::<Vec<_>>().join(" and ")
}
/// The same where the second may be only a temperature: air that is only warmed keeps its water.
pub fn from_to(t: &str) -> Option<Expr> {
    let t = t.to_lowercase();
    let t = t.trim().strip_prefix("from ").map_or(t.clone(), String::from).replace(" from ", " ");
    t.match_indices(" to ").find_map(|(k, w)| Some(Expr::list(vec![air(&t[..k])?, air(&t[k + w.len()..])?]))).filter(is_from_to)
}
pub fn is_from_to(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([a, b]) if is_air(a) && is_air(b))
}
