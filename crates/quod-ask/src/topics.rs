//! Questions that one textbook formula answers: physics, chemistry and finance. A question names its topic and gives the
//! numbers; every other word has to be one that the topic knows.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use quod_engine::arith::{div, i, mul, subst};
use quod_engine::{numeric, units};
use quod_expr::Expr;
use quod_num::Rat;

/// Symbol, names, unit. "%" is a share, "" a plain number; a unit after "=" is the one that the formula counts in.
type Input = (&'static str, &'static str, &'static str);
struct Topic {
    /// Any one of the lists between the bars names the topic: all its words have to occur.
    key: &'static str,
    area: &'static str,
    title: &'static str,
    /// What is worked out, and in which unit
    out: Input,
    formula: &'static str,
    inputs: &'static [Input],
    /// Other words that may occur
    also: &'static str,
    /// How the case is taken, said on the page
    taken: &'static str,
}
const fn topic(key: &'static str, area: &'static str, title: &'static str, out: Input, formula: &'static str, inputs: &'static [Input], also: &'static str, taken: &'static str) -> Topic {
    Topic { key, area, title, out, formula, inputs, also, taken }
}
const P: &str = "physics";
const C: &str = "chemistry";
const M: &str = "finance";
const SPEED: Input = ("v", "speed|velocity|initial speed|initial velocity|launch speed", "m/s");
const ANGLE: Input = ("theta", "angle|launch angle", "rad");
const MASS: Input = ("m", "mass", "kg");
const OHMS: Input = ("R", "resistance|resistor|r", "ohm");
const FARADS: Input = ("Cap", "capacitance|capacitor|c", "farad");
const HENRYS: Input = ("Ind", "inductance|inductor|coil|l", "henry");
const VOLTS: Input = ("U", "voltage|potential difference", "V");
const LOAD: Input = ("w", "load|uniform load|distributed load", "N/m");
const POINT: Input = ("Fl", "load|point load|force", "N");
const SPAN: Input = ("L", "length|span", "m");
const YOUNG: Input = ("Ym", "young's modulus|modulus|elastic modulus", "Pa");
const SECOND: Input = ("Im", "second moment|second moment of area|moment of inertia", "m^4");
const BEAM: &str = "maximum max deflection beam bending under with a of carrying at its the uniform uniformly distributed simply supported center centre middle point e i w l p f";
#[rustfmt::skip]
const TOPICS: &[Topic] = &[
    // ---------- motion ----------
    topic("time dilation|lorentz factor|gamma factor", P, "Time dilation", ("gam", "factor", ""), "1/Sqrt[1 - v^2/c^2]", &[SPEED], "special relativity moving clock clocks slow slows", "The factor says how many seconds pass here for one second on the moving clock"),
    topic("length contraction", P, "Length contraction", ("Lm", "contracted length", "m"), "L Sqrt[1 - v^2/c^2]", &[SPEED, ("L", "length|proper length|rest length", "m")], "special relativity moving", ""),
    topic("projectile range|launched range|thrown range|launched far|thrown far|kicked far|fired range|projectile far|fired far", P, "Range", ("Ra", "range|horizontal range", "m"), "v^2 Sin[2 theta]/g", &[SPEED, ANGLE], "projectile ball launched thrown kicked fired does it go fly land horizontal far level ground", "Launched and landing at the same height, without air resistance"),
    topic("projectile height|launched height|thrown height|launched high|thrown high|projectile high|kicked high", P, "Greatest height", ("hm", "maximum height|height", "m"), "v^2 Sin[theta]^2/(2 g)", &[SPEED, ANGLE], "projectile ball launched thrown kicked fired does it go fly high maximum max height reach", "Without air resistance"),
    topic("time fall|long fall|drop time", P, "Time to fall", ("tf", "time", "s"), "Sqrt[2 h/g]", &[("h", "height|drop", "m")], "how long does do it a an object ball stone something take takes to fall from drop dropped free time of the high height building tower hit reach ground", "Starting at rest, without air resistance"),
    topic("projectile time flight|launched time|thrown time|projectile time|thrown long air|launched long air", P, "Time in the air", ("tf", "time|time of flight", "s"), "2 v Sin[theta]/g", &[SPEED, ANGLE], "projectile ball launched thrown kicked fired flight in the air stay long", "Launched and landing at the same height, without air resistance"),
    topic("braking distance|stopping distance", P, "Braking distance", ("d", "distance", "m"), "v^2/(2 mu g)", &[SPEED, ("mu", "friction|coefficient of friction|friction coefficient", "")], "car braking stopping vehicle", "The time to react is not counted"),
    topic("spring period|spring oscillation|spring oscillates", P, "Period of a mass on a spring", ("T", "period", "s"), "2 Pi Sqrt[m/k]", &[MASS, ("k", "spring constant|stiffness", "N/m")], "spring oscillation oscillates attached hanging hangs oscillator oscillating", ""),
    topic("spring frequency", P, "Frequency of a mass on a spring", ("f", "frequency|natural frequency", "Hz"), "Sqrt[k/m]/(2 Pi)", &[MASS, ("k", "spring constant|stiffness", "N/m")], "spring oscillation natural oscillates attached hanging hangs", ""),
    topic("orbital period|orbit long|satellite period", P, "Orbital period", ("T", "period|orbital period", "s"), "2 Pi Sqrt[(Re + h)^3/GMe]", &[("h", "altitude|height", "m")], "orbital orbit satellite above earth earth's surface circular low iss long does it take one around at an", "A circular orbit around the Earth, with a mean radius of 6371 km"),
    topic("orbital speed|orbital velocity|satellite speed|satellite velocity", P, "Orbital speed", ("v", "speed|orbital speed|velocity|orbital velocity", "m/s"), "Sqrt[GMe/(Re + h)]", &[("h", "altitude|height", "m")], "orbital orbit satellite above earth earth's surface circular low iss", "A circular orbit around the Earth, with a mean radius of 6371 km"),
    topic("torque", P, "Torque", ("M", "torque|moment", "N*m"), "Fl r", &[POINT, ("r", "arm|lever arm|distance|length|radius|lever", "m")], "wrench perpendicular right angle", "The force acts at a right angle to the arm"),
    // ---------- matter ----------
    topic("reynolds water", P, "Reynolds number", ("Rey", "reynolds number", ""), "1000 v Dp/(1/1000)", &[("v", "speed|velocity|flow speed", "m/s"), ("Dp", "diameter|pipe", "m")], "reynolds number water pipe flowing flow tube through", "Water near 20 °C: density 1000 kg/m³, viscosity 0.001 Pa s"),
    topic("reynolds air", P, "Reynolds number", ("Rey", "reynolds number", ""), "(1204/1000) v Dp/(182/10000000)", &[("v", "speed|velocity|flow speed", "m/s"), ("Dp", "diameter|pipe|length|chord", "m")], "reynolds number air pipe flowing flow tube through", "Air near 20 °C: density 1.204 kg/m³, viscosity 1.82 × 10^-5 Pa s"),
    topic("reynolds", P, "Reynolds number", ("Rey", "reynolds number", ""), "rho v Dp/mu", &[("v", "speed|velocity|flow speed", "m/s"), ("Dp", "diameter|pipe|length", "m"), ("rho", "density", "kg/m^3"), ("mu", "viscosity|dynamic viscosity", "Pa*s")], "reynolds number pipe fluid flow tube", ""),
    topic("stress|kN mm^2|N mm^2|kN over|N over", P, "Stress", ("pr", "stress|pressure", "Pa"), "Fl/Ar", &[POINT, ("Ar", "area|cross section|cross-section", "m^2")], "over stress on across tensile normal", "Force divided by area"),
    topic("sound air|speed sound", P, "Speed of sound in air", ("v", "speed of sound|speed|velocity", "m/s"), "Sqrt[(7/5) Rg Te/Mair]", &[("Te", "temperature", "K")], "sound in dry air", "Dry air, treated as an ideal gas"),
    topic("deflection supported|deflection simply", P, "Greatest deflection", ("dl", "deflection|maximum deflection", "m"), "5 w L^4/(384 Ym Im)", &[LOAD, SPAN, YOUNG, SECOND], BEAM, "A beam resting on both ends with an even load; the greatest deflection is in the middle"),
    topic("deflection cantilever end|deflection cantilever point|deflection cantilever tip", P, "Greatest deflection", ("dl", "deflection|maximum deflection", "m"), "Fl L^3/(3 Ym Im)", &[POINT, SPAN, YOUNG, SECOND], "cantilever maximum max deflection beam bending under with a of end point load tip free e i p l f", "A beam clamped at one end with a load at the other"),
    topic("deflection cantilever", P, "Greatest deflection", ("dl", "deflection|maximum deflection", "m"), "w L^4/(8 Ym Im)", &[LOAD, SPAN, YOUNG, SECOND], "cantilever maximum max deflection beam bending under with a of uniform uniformly distributed e i w l", "A beam clamped at one end with an even load; the greatest deflection is at the free end"),
    // ---------- turning ----------
    topic("moment inertia sphere hollow|moment inertia shell", P, "Moment of inertia", ("J", "moment of inertia", "kg*m^2"), "(2/3) m r^2", &[MASS, ("r", "radius", "m")], "hollow thin spherical shell sphere", "A thin hollow sphere, about an axis through its middle"),
    topic("moment inertia sphere|moment inertia ball", P, "Moment of inertia", ("J", "moment of inertia", "kg*m^2"), "(2/5) m r^2", &[MASS, ("r", "radius", "m")], "solid uniform sphere ball", "A solid sphere, about an axis through its middle"),
    topic("moment inertia disk|moment inertia disc|moment inertia cylinder", P, "Moment of inertia", ("J", "moment of inertia", "kg*m^2"), "m r^2/2", &[MASS, ("r", "radius", "m")], "solid uniform disk disc cylinder", "A solid disc or cylinder, about its axis"),
    topic("moment inertia hoop|moment inertia ring", P, "Moment of inertia", ("J", "moment of inertia", "kg*m^2"), "m r^2", &[MASS, ("r", "radius", "m")], "thin hoop ring", "A thin ring, about its axis"),
    topic("moment inertia rod end", P, "Moment of inertia", ("J", "moment of inertia", "kg*m^2"), "m L^2/3", &[MASS, SPAN], "thin uniform rod about its one end the", "A thin rod, about one end"),
    topic("moment inertia rod", P, "Moment of inertia", ("J", "moment of inertia", "kg*m^2"), "m L^2/12", &[MASS, SPAN], "thin uniform rod about its the center centre middle", "A thin rod, about its middle"),
    // ---------- electricity ----------
    topic("resonant frequency|resonance frequency|lc frequency|resonant|resonance", P, "Resonant frequency", ("f", "frequency|resonant frequency|resonance frequency", "Hz"), "1/(2 Pi Sqrt[Ind Cap])", &[HENRYS, FARADS], "resonant resonance lc circuit rlc", ""),
    topic("rl time constant", P, "Time constant", ("tau", "time constant", "s"), "Ind/R", &[HENRYS, OHMS], "rl time constant circuit", ""),
    topic("time constant|rc constant", P, "Time constant", ("tau", "time constant", "s"), "R Cap", &[OHMS, FARADS], "rc time constant circuit", ""),
    topic("cutoff frequency|corner frequency|cut-off frequency", P, "Cutoff frequency", ("f", "cutoff frequency", "Hz"), "1/(2 Pi R Cap)", &[OHMS, FARADS], "rc low high pass filter cutoff cut-off corner", ""),
    topic("energy capacitor|energy capacitance", P, "Energy in a capacitor", ("En", "energy", "J"), "Cap U^2/2", &[FARADS, VOLTS], "stored capacitor charged energy", ""),
    topic("energy inductor|energy coil", P, "Energy in an inductor", ("En", "energy", "J"), "Ind Cu^2/2", &[HENRYS, ("Cu", "current", "A")], "stored inductor coil energy", ""),
    topic("charge capacitor|charge capacitance|capacitor hold|capacitor store", P, "Charge on a capacitor", ("Qe", "charge", "coulomb"), "Cap U", &[FARADS, VOLTS], "stored capacitor charged charge hold store connected battery", ""),
    topic("electric field charge|electric field from", P, "Electric field", ("Ef", "field|electric field", "V/m"), "Qe/(4 Pi eps0 r^2)", &[("Qe", "charge|point charge", "coulomb"), ("r", "distance", "m")], "electric field strength away point due near", "A point charge in empty space"),
    topic("force charge field", P, "Force on a charge", ("Fl", "force", "N"), "Qe Ef", &[("Qe", "charge", "coulomb"), ("Ef", "field|electric field|field strength", "V/m")], "force electric field on in a uniform strength", ""),
    topic("coulomb force|coulomb's law|force charges|force between charges", P, "Force between charges", ("Fl", "force", "N"), "Q1 Q2/(4 Pi eps0 r^2)", &[("Q1", "charge|first charge", "coulomb"), ("Q2", "second charge|charge", "coulomb"), ("r", "distance", "m")], "coulomb coulomb's law electric electrostatic charges apart separated two between point", "Point charges in empty space"),
    topic("charge battery|recharge battery|charge car|charging battery", P, "Charging time", ("t", "time", "h"), "En/Pw", &[("En", "energy|capacity", "J"), ("Pw", "power|charger", "W")], "long does it take charge recharge charging battery car charger phone fully empty full ev electric", "At steady power and without losses; a real charge takes longer"),
    // ---------- light, heat ----------
    topic("black body wavelength|blackbody wavelength|black-body wavelength|wien's|wien wavelength|peak wavelength", P, "Wavelength of the strongest radiation", ("l", "wavelength|peak wavelength", "m"), "bW/Te", &[("Te", "temperature", "K")], "black body blackbody black-body peak wien wien's law displacement radiation emission sun star spectrum", "The body radiates as a black body"),
    topic("black body power|stefan boltzmann|blackbody power", P, "Radiated power", ("Pw", "power|radiated power", "W"), "sSB Ar Te^4", &[("Te", "temperature", "K"), ("Ar", "area|surface area", "m^2")], "black body blackbody stefan boltzmann stefan-boltzmann law radiation radiated emitted", "The body radiates as a black body"),
    topic("lens|thin lens", P, "Distance of the image", ("di", "image distance|image", "m"), "1/(1/fl - 1/do)", &[("fl", "focal length", "m"), ("do", "object distance|object", "m")], "thin lens converging convex image where form forms in front", "A thin lens; a negative distance means an image on the side of the object"),
    topic("snell's|snell|refraction", P, "Angle of refraction", ("th2", "angle of refraction|refracted angle", "rad"), "ArcSin[n1 Sin[th1]/n2]", &[("n1", "n1|first index", ""), ("n2", "n2|second index", ""), ("th1", "angle of incidence|incidence|incident angle|angle", "rad")], "snell snell's law refraction light refractive index", "Angles are measured from the line at a right angle to the surface"),
    // ---------- chemistry ----------
    topic("ideal gas volume|volume gas|volume moles gas|volume mol|space gas", C, "Volume of an ideal gas", ("V", "volume", "L"), "n Rg Te/pr", &[("n", "amount|moles", "mol"), ("Te", "temperature", "K"), ("pr", "pressure", "Pa")], "ideal gas gas occupy occupied occupies take up space", "Treated as an ideal gas"),
    topic("ideal gas pressure|pressure gas", C, "Pressure of an ideal gas", ("pr", "pressure", "Pa"), "n Rg Te/V", &[("n", "amount|moles", "mol"), ("Te", "temperature", "K"), ("V", "volume", "m^3")], "ideal gas gas container exerted", "Treated as an ideal gas"),
    topic("nernst", C, "Cell potential", ("Ec", "potential|cell potential", "V"), "E0 - Rg Te/(n Fa) Log[Qr]", &[("E0", "standard potential|e0|standard cell potential|eo", "V"), ("n", "electrons|n", ""), ("Qr", "reaction quotient|q|quotient", ""), ("Te", "temperature|t", "K")], "nernst equation cell potential", ""),
    topic("activation energy doubles|activation energy double", C, "Activation energy", ("Ea", "activation energy", "J/mol"), "Rg Log[2]/(1/T1 - 1/T2)", &[("T1", "first temperature", "K"), ("T2", "second temperature", "K")], "activation energy rate doubles double reaction when temperature rises goes speed", "The rate follows the law of Arrhenius, and doubling means a factor of 2"),
    topic("activation energy", C, "Activation energy", ("Ea", "activation energy", "J/mol"), "Rg Log[k2/k1]/(1/T1 - 1/T2)", &[("k1", "k1|first rate", ""), ("k2", "k2|second rate", ""), ("T1", "t1|first temperature", "K"), ("T2", "t2|second temperature", "K")], "activation energy rate constant constants reaction", "The rate follows the law of Arrhenius"),
    topic("molarity|molar concentration", C, "Concentration", ("co", "concentration|molarity", "mol/L"), "n/V", &[("n", "amount|moles", "mol"), ("V", "volume", "m^3")], "molarity molar concentration solution dissolved water", ""),
    // ---------- finance ----------
    topic("sharpe", M, "Sharpe ratio", ("sh", "sharpe ratio", ""), "(ret - rf)/vol", &[("ret", "return|expected return|portfolio return", "%"), ("rf", "risk free|risk-free|risk free rate|risk-free rate", "%"), ("vol", "volatility|standard deviation|risk", "%")], "sharpe ratio portfolio", "Return above the risk-free rate, divided by the volatility"),
    topic("present value year|present value annuity|present value per year|present value annually|present value month", M, "Present value of an annuity", ("pv", "present value", ""), "pay (1 - (1 + r)^(-n))/r", &[("pay", "payment|payments|annuity", ""), ("r", "rate|discount rate|interest", "%"), ("n", "years|for", "=yr")], "present value annuity per year yearly annual annually payments paid every each a", "One payment at the end of every year"),
    topic("present value", M, "Present value", ("pv", "present value", ""), "pay/(1 + r)^n", &[("pay", "amount", ""), ("r", "rate|discount rate|interest", "%"), ("n", "years", "=yr")], "present value received paid due years' time discounted", "Discounted once a year"),
    topic("future value year|future value annuity|future value annually|future value yearly", M, "Future value of yearly payments", ("fv", "future value", ""), "pay ((1 + r)^n - 1)/r", &[("pay", "payment|payments|annuity", ""), ("r", "rate|interest", "%"), ("n", "years|for", "=yr")], "future value annuity per year yearly annual annually payments paid every each a", "One payment at the end of every year"),
    topic("perpetuity", M, "Present value of a perpetuity", ("pv", "present value|value", ""), "pay/r", &[("pay", "payment|payments", ""), ("r", "rate|discount rate|interest", "%")], "perpetuity per year yearly annual present value", "One payment at the end of every year, for ever"),
    topic("cagr|compound growth", M, "Yearly growth", ("gr", "growth|cagr", "%"), "(b/a)^(1/n) - 1", &[("a", "from|start", ""), ("b", "to|end", ""), ("n", "in|over|years", "=yr")], "cagr compound annual growth rate", ""),
    topic("black scholes call|black-scholes call", M, "Price of a call option", ("cp", "price|call", ""), "S (1 + Erf[d1/Sqrt[2]])/2 - K E^(-r T) (1 + Erf[(d1 - sigma Sqrt[T])/Sqrt[2]])/2", OPTION, OPTIONS, EUROPEAN),
    topic("black scholes put|black-scholes put", M, "Price of a put option", ("pp", "price|put", ""), "K E^(-r T) (1 - Erf[(d1 - sigma Sqrt[T])/Sqrt[2]])/2 - S (1 - Erf[d1/Sqrt[2]])/2", OPTION, OPTIONS, EUROPEAN),
];
const OPTION: &[Input] = &[("S", "spot|stock|stock price|price", ""), ("K", "strike|strike price", ""), ("r", "rate|risk free|risk-free rate|risk free rate|interest", "%"), ("sigma", "volatility|vol", "%"), ("T", "maturity|time|expiry|years", "=yr")];
const OPTIONS: &str = "black scholes black-scholes call put option price european value t s k";
const EUROPEAN: &str = "The model of Black and Scholes for a European option on a share without dividends; T counts in years";
/// Constants of nature in the formulas: symbol, SI value, what the page says about it, measured
const FIXED: &[(&str, &str, &str, bool)] = &[
    ("g", "9.80665", "Standard gravity, 9.80665 m/s², is used", false),
    ("c", "299792458", "The speed of light is exactly 299792458 m/s", false),
    ("Rg", "8.31446261815324", "The gas constant is exactly 8.31446261815324 J/(mol K)", false),
    ("Fa", "96485.3321233100184", "The Faraday constant is exactly 96485.3321233100184 C/mol", false),
    ("bW", "2.897771955/1000", "Wien's constant is 2.897771955 × 10^-3 m K", false),
    ("sSB", "5.670374419/100000000", "The Stefan-Boltzmann constant is 5.670374419 × 10^-8 W/(m² K⁴)", false),
    ("eps0", "8.8541878188/1000000000000", "The electric constant is measured: 8.8541878188(14) × 10^-12 F/m", true),
    ("GMe", "398600441800000", "The gravity of the Earth times its mass is measured: 3.986004418 × 10^14 m³/s²", true),
    ("Re", "6371000", "", true),
    ("Mair", "0.0289652", "The molar mass of dry air is taken as 28.9652 g/mol", true),
];
/// The letters that books use, where the formulas above need another name to keep two things apart
const LETTERS: &[(&str, &str)] = &[
    ("Te", "T"), ("pr", "p"), ("Rg", "R"), ("Fl", "F"), ("Ar", "A"), ("Dp", "d"), ("dl", "delta"), ("Ym", "Y"), ("Im", "J"), ("Qe", "Q"), ("En", "W"), ("Pw", "P"), ("Qr", "Q"), ("Cap", "C"), ("Ind", "L"), ("Cu", "i"),
    ("gam", "gamma"), ("Ra", "R"), ("hm", "h"), ("tf", "t"), ("Re", "R"), ("GMe", "GM"), ("sSB", "sigma"), ("Mair", "M"), ("bW", "b"), ("Ec", "U"), ("l", "lambda"), ("fl", "f"), ("do", "u"), ("di", "v"), ("th1", "theta1"), ("th2", "theta2"),
    ("co", "c"), ("Rey", "Re"), ("cp", "C"), ("pp", "P"), ("ret", "r"), ("rf", "f"), ("vol", "sigma"), ("sh", "S"), ("pv", "PV"), ("fv", "FV"), ("pay", "C"), ("gr", "g"), ("Lm", "L1"), ("Fa", "F"),
];
fn letter(s: &str) -> &str {
    LETTERS.iter().find(|l| l.0 == s).map_or(s, |l| l.1)
}
const SKIP: &str = "of with a an the and at is for if in to that by on from when has having what what's find calculate compute how much many does do will would are be it its = formula equation i my";

/// A number with what it measures, as typed
#[derive(Clone)]
struct Given {
    label: Option<String>,
    v: Expr,
    dim: String,
    shown: String,
    /// Words after it that may name it: 5 cm pipe
    after: Option<String>,
}
pub fn dimension(u: &str) -> String {
    units::calculate(&format!("1 {u}")).and_then(Result::ok).map_or(String::new(), |c| c.si.1)
}
/// 12 V, 5%, 45 degrees, 0.8c, 0.1 M, 1000: the value in SI units and its dimension
fn measure(t: &str) -> Option<(Expr, String)> {
    let t = t.trim().trim_end_matches([',', '.', '?']);
    if !t.trim_start_matches(['-', '$', '£', '€']).starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return None;
    }
    let r = |v: Rat| Expr::rat(v);
    if let Some(n) = t.strip_suffix('%') {
        return Some((r(crate::numbers::rational(n)? / Rat::from(100)), "%".into()));
    }
    for w in ["degrees", "degree", "°"] {
        if let Some(v) = t.strip_suffix(w).and_then(|n| crate::numbers::rational(n.trim())) {
            return Some((from_degrees(&r(v)), "rad".into()));
        }
    }
    if let Some(v) = t.strip_suffix('c').and_then(|n| crate::numbers::rational(n.trim())) {
        return Some((r(v * Rat::from(299792458)), dimension("m/s")));
    }
    if let Some(v) = t.strip_suffix(" M").or(t.strip_suffix('M')).and_then(|n| crate::numbers::rational(n.trim())) {
        return Some((r(v * Rat::from(1000)), dimension("mol/m^3")));
    }
    let bare = t.replace(['$', '£', '€'], "");
    if let Some(v) = crate::numbers::rational(&bare) {
        return Some((r(v), String::new()));
    }
    let c = units::calculate(&t.replace("ohms", "ohm").replace(" V/m", " N/coulomb"))?.ok()?;
    Some((r(c.si.0), c.si.1)).filter(|c| !c.1.is_empty())
}
/// The numbers of a question, and the words that belong to none of them
fn scan(t: &str) -> (Vec<Given>, Vec<String>) {
    let mut u = String::new();
    for c in t.chars() {
        if matches!(c, ',' | '=' | ';' | '(' | ')') { u += &format!(" {c} ") } else { u.push(c) }
    }
    let u = u.replace(" ( ", " ").replace(" ) ", " ");
    // Beside a charge the unit C is the coulomb and not a temperature
    let electric = has_word(&u.to_lowercase(), &["charge", "charges"]);
    let coulomb = |w: &str| {
        let k = w.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(0);
        let c = match w[k..].trim_end_matches('?') { "C" => "coulomb", "N/C" => "N/coulomb", "uC" | "µC" | "μC" => "microcoulomb", "mC" => "millicoulomb", "nC" => "nanocoulomb", _ => return w.to_string() };
        format!("{} {c}", &w[..k])
    };
    let u = if electric { u.split_whitespace().map(coulomb).collect::<Vec<_>>().join(" ") } else { u };
    let w: Vec<&str> = u.split_whitespace().collect();
    let number = |t: &str| t.trim_start_matches(['-', '$', '£', '€']).starts_with(|c: char| c.is_ascii_digit());
    let mut out: Vec<Given> = vec![];
    let mut words = vec![];
    let mut k = 0;
    'next: while k < w.len() {
        if number(w[k]) {
            for n in (1..=(w.len() - k).min(4)).rev() {
                let s = w[k..k + n].join(" ");
                let split = (1..n).any(|j| number(w[k + j]) && !w[k + j - 1].ends_with(['*', '/', '^']) || matches!(w[k + j], "," | "=" | "in" | "at" | "a" | "per")) || n > 1 && w.get(k + n) == Some(&"=");
                if split {
                    continue;
                }
                if let Some((v, dim)) = measure(&s) {
                    out.push(Given { label: label(&w[..k]), v, dim, shown: s.trim_end_matches(['?', '.']).into(), after: None });
                    k += n;
                    let next: Vec<&str> = w[k..].iter().take_while(|w| w.starts_with(|c: char| c.is_alphabetic())).take(3).copied().collect();
                    out.last_mut().unwrap().after = Some(next.join(" "));
                    continue 'next;
                }
            }
        }
        words.push(w[k].trim_end_matches(['?', '.']).to_string());
        k += 1;
    }
    (out, words)
}
/// The words before a number, which end in its name: "focal length of", "sigma ="
fn label(w: &[&str]) -> Option<String> {
    let mut v: Vec<&str> = w.iter().rev().take_while(|w| **w != "," && !w.starts_with(|c: char| c.is_ascii_digit())).copied().collect();
    while v.first().is_some_and(|w| matches!(*w, "of" | "=" | "is" | "at" | "a" | "with")) {
        v.remove(0);
    }
    v.truncate(4);
    v.reverse();
    (!v.is_empty()).then(|| v.join(" "))
}
/// Does this text end (or start) with a name of the quantity? The length of the name, to prefer "initial speed" to "speed".
fn named(i: &Input, t: &str, at_end: bool) -> usize {
    let lo = t.to_lowercase();
    let hit = |n: &str, t: &str| if at_end { t == n || t.ends_with(&format!(" {n}")) } else { t == n || t.starts_with(&format!("{n} ")) };
    if at_end && hit(i.0, t) {
        return 100;
    }
    i.1.split('|').filter(|n| hit(n, &lo)).map(str::len).max().unwrap_or(0)
}
fn unit_of(i: &Input) -> (&'static str, Rat, String) {
    let u = i.2.trim_start_matches('=');
    match u {
        "" => ("", Rat::one(), String::new()),
        "%" => ("%", Rat::one(), "%".into()),
        "rad" => ("rad", Rat::one(), "rad".into()),
        u => match units::calculate(&format!("1 {}", u.replace("V/m", "N/coulomb"))).and_then(Result::ok) {
            Some(c) => (u, c.si.0, c.si.1),
            None => (u, Rat::one(), String::new()),
        },
    }
}
/// 0.0012 coulomb as 1.2 mC
fn scaled(v: &Expr, unit: &str) -> (Expr, String) {
    let simple = [("coulomb", "C"), ("m", "m"), ("s", "s"), ("Hz", "Hz"), ("V", "V"), ("J", "J"), ("W", "W"), ("N", "N"), ("Pa", "Pa"), ("J/mol", "J/mol"), ("farad", "F"), ("henry", "H")];
    let Some((_, sym)) = simple.iter().find(|s| s.0 == unit) else { return (v.clone(), unit.replace("^2", "²").replace("^3", "³").replace("^4", "⁴").replace('*', " ")) };
    let a = numeric::real(v).unwrap_or(0.0).abs();
    let steps = [(1e9, "G"), (1e6, "M"), (1e3, "k"), (1.0, ""), (1e-3, "m"), (1e-6, "μ"), (1e-9, "n"), (1e-12, "p")];
    if a == 0.0 || (0.1..1e4).contains(&a) || !(1e-13..1e13).contains(&a) || unit == "s" && a > 1.0 {
        return (v.clone(), sym.to_string());
    }
    let (k, p) = *steps.iter().find(|s| a >= s.0).unwrap_or(&steps[7]);
    let f = if k >= 1.0 { Expr::from(k as i64) } else { Expr::rat(Rat::one() / Rat::from((1.0 / k).round() as i64)) };
    (neat(&div(v, &f)), format!("{p}{sym}"))
}
fn show(v: &Expr, digits: usize) -> String {
    let t = short(v, digits);
    if v.as_rat().is_some_and(|r| all_digits(&r, digits)) { t } else { format!("≈ {t}") }
}
fn matching(key: &str, w: &[String]) -> bool {
    key.split(' ').all(|k| w.iter().any(|w| *w == k || w.eq_ignore_ascii_case(k)))
}
fn answer(p: &Topic, given: &[Given], words: &[String], target: Option<&str>) -> Reply {
    // Every word has to belong to the topic
    let known = |w: &str| {
        let lo = w.to_lowercase();
        matches!(w, "," | ";") || SKIP.split(' ').chain(p.also.split(' ')).chain(p.key.split(['|', ' '])).any(|k| k == lo || k == w) || p.inputs.iter().chain([&p.out]).any(|i| i.0 == w || i.1.split(['|', ' ']).any(|n| n == lo))
    };
    if !words.iter().all(|w| known(w)) {
        return None;
    }
    let e = quod_expr::parse(p.formula).ok()?;
    let letters = |all: bool| p.inputs.iter().chain(all.then_some(&p.out)).map(|i| format!("{} is {}{}", letter(i.0), i.1.split('|').next().map(|n| if i.0 == "Ym" { "Young's modulus".into() } else { format!("the {n}") }).unwrap_or_default(), match i.0 { "Ym" => ", often written E", "Im" => " of area, often written I", _ => "" })).collect::<Vec<_>>().join(", ");
    let shown = e.variables().iter().fold(equals(&Expr::sym(p.out.0), &e), |s, v| s.subst_raw(v, &Expr::sym(letter(&v.to_string())))).subst_raw(&Expr::sym(p.out.0), &Expr::sym(letter(p.out.0)));
    let mut said = vec![];
    if !p.taken.is_empty() {
        said.push(p.taken);
    }
    if given.is_empty() {
        // The formula itself is the answer to a question without numbers
        let mut f = Found::new(p.area, format!("formula for the {}", p.title.to_lowercase())).answer(p.title, vec![Piece::from(&shown)], Grade::NO_CLAIM, "A formula from the textbooks: it is quoted here, not derived");
        f = f.note(format!("In this formula {}.", letters(true)));
        return Some(Ok(said.into_iter().fold(f, |f, s| f.as_usual(s))));
    }
    // Which number is which: first the ones that are named, then what is left over by its unit
    let mut put: Vec<Option<usize>> = vec![None; p.inputs.len()];
    let mut free: Vec<usize> = (0..given.len()).collect();
    let fits = |i: &Input, g: &Given| {
        let (_, _, d) = unit_of(i);
        g.dim == d || d == "%" && g.dim.is_empty() && numeric::real(&g.v).is_some_and(|v| v < 1.0) || i.2.starts_with('=') && g.dim.is_empty()
    };
    for at_end in [true, false] {
        for g in free.clone() {
            let Some(l) = (if at_end { &given[g].label } else { &given[g].after }) else { continue };
            let best = (0..p.inputs.len()).filter(|k| put[*k].is_none() && fits(&p.inputs[*k], &given[g])).map(|k| (named(&p.inputs[k], l, at_end), k)).filter(|x| x.0 > 0).max_by_key(|x| (x.0, std::cmp::Reverse(x.1)));
            if let Some((_, k)) = best {
                put[k] = Some(g);
                free.retain(|f| *f != g);
            }
        }
    }
    for g in free {
        let open: Vec<usize> = (0..p.inputs.len()).filter(|k| put[*k].is_none() && fits(&p.inputs[*k], &given[g])).collect();
        // Two temperatures and two charges come in their order; a rate and a volatility do not
        let same = open.iter().all(|k| p.inputs[*k].1.contains("first") || p.inputs[*k].1.contains("second"));
        match &open[..] {
            [k] => put[*k] = Some(g),
            [k, ..] if same => put[*k] = Some(g),
            [] => return None,
            _ => return Some(Err(format!("Say what {} is: {}", given[g].shown, open.iter().map(|k| p.inputs[*k].1.split('|').next().unwrap_or("")).collect::<Vec<_>>().join(" or ")))),
        }
    }
    let missing: Vec<&str> = p.inputs.iter().zip(&put).filter(|x| x.1.is_none()).map(|x| x.0 .1.split('|').next().unwrap_or("")).collect();
    if !missing.is_empty() {
        return Some(Err(format!("{} also needs the {}", p.title, missing.join(" and the "))));
    }
    let mut now = e.clone();
    if e.contains(&Expr::sym("d1")) {
        now = subst(&now, &Expr::sym("d1"), &quod_expr::parse("(Log[S/K] + (r + sigma^2/2) T)/(sigma Sqrt[T])").ok()?);
    }
    let mut steps = vec![Step { math: Some(Piece::from(&shown)), ..Step::new("The formula", "") }, Step::words(letters(false))];
    let mut values = vec![];
    for (i, g) in p.inputs.iter().zip(&put) {
        let g = &given[(*g)?];
        let (_, k, d) = unit_of(i);
        let v = if i.2.starts_with('=') && g.dim == d { neat(&div(&g.v, &Expr::rat(k))) } else { g.v.clone() };
        now = subst(&now, &Expr::sym(i.0), &v);
        values.push((i, &g.shown));
    }
    steps.push(Step::words(values.iter().map(|(i, g)| format!("{} = {g}", letter(i.0))).collect::<Vec<_>>().join(", ")));
    let mut measured = false;
    for (n, v, s, m) in FIXED {
        if now.contains(&Expr::sym(n)) {
            now = subst(&now, &Expr::sym(n), &undecimal(&quod_expr::parse(v).ok()?));
            measured |= m;
            if !s.is_empty() {
                said.push(s);
            }
        }
    }
    let v = neat(&now);
    // A square root of less than nothing, a division by zero
    let Some(_) = numeric::real(&v).filter(|v| v.is_finite()) else { return Some(Err(format!("There is no {} for these values", p.title.to_lowercase()))) };
    let (unit, k, dim) = unit_of(&p.out);
    let digits = if measured { 5 } else { 8 };
    let (out, unit) = match target {
        Some(u) if dim == dimension(u) && !dim.is_empty() => (neat(&div(&v, &Expr::rat(units::calculate(&format!("1 {u}"))?.ok()?.si.0))), u.to_string()),
        Some(u) if unit == "rad" && u.starts_with("deg") => (v.clone(), "rad".into()),
        Some(_) => return Some(Err(format!("{} is not measured in that unit", p.title))),
        None => scaled(&neat(&div(&v, &Expr::rat(k.clone()))), unit),
    };
    let line = match unit.as_str() {
        "" => show(&out, digits),
        "%" => format!("{}%", show(&mul(&out, &Expr::from(100i64)), 6)),
        "rad" => degrees(&out),
        u => format!("{} {u}", show(&out, digits)),
    };
    let mut also = vec![];
    // 5554 s is about 93 minutes, 5.45 h is 5 h 27 min
    if let (true, Some(s)) = (dim == dimension("s"), numeric::real(&v).filter(|s| *s >= 90.0)) {
        also.push(Row::new("In hours and minutes", crate::everyday::clock(s), Grade::ESTIMATE));
    }
    let reading = format!("{}{} from {}", p.title[..1].to_lowercase(), &p.title[1..], values.iter().map(|(i, g)| { let n = i.1.split('|').next().unwrap_or(""); if g.ends_with(n) { g.to_string() } else { format!("{n} {g}") } }).collect::<Vec<_>>().join(", "));
    steps.push(Step { math: Some(Piece::from(format!("{} {line}", if line.starts_with('≈') { letter(p.out.0).to_string() } else { format!("{} =", letter(p.out.0)) }))), ..Step::new("Put the numbers in, in SI units, and work it out", "") });
    let (grade, why) = if measured { (Grade::DERIVED, "Worked out from the formula shown and measured constants") } else { (Grade::DERIVED, "Worked out from the formula shown, for the case described") };
    let mut f = Found::new(p.area, reading).answer(p.title, vec![line.into()], grade, why).value(&out);
    f.answer.as_mut()?.decimal = None;
    f = f.steps(steps).rows("properties", "Also", also);
    Some(Ok(said.into_iter().fold(f, |f, s| f.as_usual(s))))
}

// ---------- several of a kind ----------
/// Resistors, capacitors and coils side by side or one after the other
fn combined(given: &[Given], words: &[String]) -> Reply {
    // "2 resistors of 10 and 20 ohm", "5 resistors of 100 ohm": how many there are is no value
    let kinds = ["resistor", "capacitor", "inductor", "coil", "identical", "equal"];
    let count = given.first().filter(|g| g.dim.is_empty() && g.after.as_deref().is_some_and(|a| kinds.iter().any(|k| a.starts_with(k)))).and_then(|g| g.v.as_i64());
    let several: Vec<Given>;
    let given = match count {
        Some(n) if n == given.len() as i64 - 1 => &given[1..],
        Some(n) if given.len() == 2 && (2..=50).contains(&n) => {
            several = vec![given[1].clone(); n as usize];
            &several[..]
        }
        Some(_) => return Some(Err("Give the value of each one, or one value for all of them".into())),
        None => given,
    };
    let w: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let has = |k: &str| w.iter().any(|w| w == k);
    let (parallel, series) = (has("parallel"), has("series"));
    if parallel == series || given.len() < 2 {
        return None;
    }
    let ohm = dimension("ohm");
    let (name, unit, sum) = if given.iter().all(|g| g.dim == ohm || g.dim.is_empty()) && (has("resistors") || has("resistor") || has("resistances") || has("resistance") || given.iter().all(|g| g.dim == ohm)) {
        ("resistors", "ohm", series)
    } else if given.iter().all(|g| g.dim == dimension("farad")) {
        ("capacitors", "F", parallel)
    } else if given.iter().all(|g| g.dim == dimension("henry")) {
        ("inductors", "H", series)
    } else {
        return None;
    };
    let extra = "identical equal resistors resistor resistances resistance capacitors capacitor capacitance inductors inductor inductance coils parallel series total combined equivalent ohm ohms two three connected , or";
    if !w.iter().all(|w| SKIP.split(' ').chain(extra.split(' ')).any(|k| k == w)) {
        return None;
    }
    // "100, 220 and 330 ohm": the unit at the end belongs to all of them
    let last = given.last()?;
    let bare = given.iter().all(|g| g.dim.is_empty());
    let scale = if !bare && given.iter().any(|g| g.dim.is_empty()) { let n = last.shown.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ' ' | ',')); measure(&format!("1 {n}"))?.0 } else { Expr::from(1i64) };
    let vs: Vec<Expr> = given.iter().map(|g| if g.dim.is_empty() { neat(&mul(&g.v, &scale)) } else { g.v.clone() }).collect();
    if !vs.iter().all(is_positive) {
        return Some(Err("These values have to be greater than zero".into()));
    }
    let one = Expr::from(1i64);
    let v = if sum { neat(&Expr::call("Plus", vs.clone())) } else { neat(&div(&one, &Expr::call("Plus", vs.iter().map(|v| div(&one, v)).collect()))) };
    let (out, u) = scaled(&v, unit);
    let u = u.replace("ohm", "Ω");
    let how = if parallel { "in parallel" } else { "in series" };
    let say = if sum { "The values add up" } else { "The reciprocals add up" };
    let list = given.iter().map(|g| g.shown.clone()).collect::<Vec<_>>().join(", ");
    let mut f = Found::new(P, format!("{name} {how}: {list}")).answer("Combined value", vec![format!("{} {u}", show(&out, 8)).into()], Grade::EXACT, "Exact arithmetic with the rule shown").value(&out);
    f.answer.as_mut()?.decimal = None;
    let line = if sum { format!("{} = {} {u}", vs.iter().map(|v| short(v, 8)).collect::<Vec<_>>().join(" + "), short(&out, 8)) } else { format!("1/({}) {} {u}", vs.iter().map(|v| format!("1/{}", short(v, 8))).collect::<Vec<_>>().join(" + "), show(&out, 8)) };
    let f = if bare { f.as_usual("Values without a unit are taken as ohms") } else { f };
    Some(Ok(f.steps(vec![Step::new(say, line)])))
}
/// 20 dB as a ratio, and a ratio in dB
fn decibels(t: &str) -> Reply {
    let ten = Expr::from(10i64);
    if let Some(f) = try_fit(t, &["(what) (is) (convert) * db (as|in|to|into) (a) (power) (ratio)", "(what) (is) (convert) * db (as|in|to|into) (a) amplitude|voltage|field ratio", "(what) (is) (convert) * decibels|decibel (as|in|to|into) (a) (power|amplitude|voltage) (ratio)"], |c| {
        let n = constant(c[0]).filter(crate::school::is_number)?;
        let field = has_word(t, &["amplitude", "voltage", "field"]);
        let ratio = |k: i64| neat(&Expr::call("Power", vec![ten.clone(), div(&undecimal(&n), &Expr::from(k))]));
        let (v, w) = if field { (ratio(20), ratio(10)) } else { (ratio(10), ratio(20)) };
        let (a, b) = if field { ("amplitude", "power") } else { ("power", "amplitude") };
        let f = Found::exact(P, format!("{} dB as a ratio of {a}", c[0]), "Ratio", &v, "The definition of the decibel, worked out exactly");
        Some(f.as_usual(format!("The ratio of two {}", if field { "amplitudes, such as voltages" } else { "powers" })).rows("properties", "Also", vec![Row::new(format!("As a ratio of {b}"), &w, Grade::EXACT)]).steps(vec![Step::new("The definition", format!("10^({}/{})", c[0], if field { 20 } else { 10 }))]))
    }) {
        return Some(Ok(f));
    }
    try_fit(t, &["(what) (is) (convert) (a) power ratio (of) * (as|in|to|into) db|decibels|decibel", "(what) (is) (convert) (a) (power) (ratio) (of) * in|to|into db|decibels|decibel"], |c| {
        let n = undecimal(&constant(c[0]).filter(is_positive)?);
        let v = neat(&mul(&ten, &Expr::call("Log", vec![ten.clone(), n])));
        Some(Ok(Found::exact(P, format!("a power ratio of {} in dB", c[0]), "Level", &v, "Ten times the logarithm to base 10 of the ratio").unit("dB")))
    })
}
/// Acids and bases that give away only a part of their hydrogen: name, formula, base, constant as a decimal and as shown
const WEAK: &[(&str, &str, bool, &str, &str)] = &[
    ("acetic acid|ethanoic acid|ch3cooh|hc2h3o2", "acetic acid", false, "0.000018", "1.8 × 10^-5"), ("formic acid|methanoic acid|hcooh", "formic acid", false, "0.00018", "1.8 × 10^-4"),
    ("benzoic acid|c6h5cooh", "benzoic acid", false, "0.000063", "6.3 × 10^-5"), ("hydrofluoric acid|hf", "hydrofluoric acid", false, "0.00063", "6.3 × 10^-4"), ("lactic acid", "lactic acid", false, "0.00014", "1.4 × 10^-4"),
    ("hydrocyanic acid|hcn", "hydrocyanic acid", false, "0.00000000062", "6.2 × 10^-10"), ("ammonia|nh3", "ammonia", true, "0.000018", "1.8 × 10^-5"),
];
fn weak(t: &str) -> Reply {
    try_fit(t, &["(what|find|calculate) (is) (the) ph of (a|an) * m|mol/l|molar (solution) (of) *", "ph of (a) (solution) (of) * m *"], |c| {
        let name = c[1].to_lowercase();
        let (name, given) = match name.split_once(" with ka").or(name.split_once(" with kb")).or(name.split_once(" ka")) {
            Some((n, k)) => (n.to_string(), Some(k.trim_start_matches([' ', '=']).to_string())),
            None => (name, None),
        };
        let known = WEAK.iter().find(|w| w.0.split('|').any(|n| n == name.trim_end_matches(" solution")));
        let base = known.is_some_and(|k| k.2);
        let (k, kt) = match (&given, known) {
            (Some(k), _) => (numeric::real(&constant(k)?)?, k.clone()),
            (None, Some(w)) => (w.3.parse().ok()?, w.4.to_string()),
            _ => return None,
        };
        let n = numeric::real(&constant(c[0])?).filter(|n| *n > 1e-3 && *n < 5.0)?;
        // x^2/(n - x) = K, without the usual shortcut
        let x = (-k + (k * k + 4.0 * k * n).sqrt()) / 2.0;
        let ph = if base { 14.0 + x.log10() } else { -x.log10() };
        let what = known.map_or(name.clone(), |k| k.1.into());
        let mut f = Found::new(C, format!("pH of a solution of {} mol/L {what}", c[0])).answer("pH", vec![format!("{ph:.2}").into()], Grade::DERIVED, "Worked out from the balance between the split and the whole molecules");
        f = f.as_usual(if given.is_some() { format!("The constant is the one given, {kt}") } else { format!("The {} constant of {what} at 25 °C is taken as {kt}, the usual textbook value", if base { "base" } else { "acid" }) });
        let x_name = if base { "OH" } else { "H" };
        Some(Ok(f.steps(vec![Step::new(format!("x is the concentration of {x_name} ions"), format!("x^2/({} - x) = {kt}", c[0])), Step::new("The positive solution", format!("x ≈ {x:.3e} mol/L").replace('e', " × 10^")), Step::new(if base { "pH is 14 plus the logarithm of x" } else { "pH is minus the logarithm of x" }, format!("pH ≈ {ph:.2}"))])))
    })
}
/// c1 V1 = c2 V2
fn dilution(t: &str) -> Reply {
    try_fit(t, &["(how|to) (do) (i) (you) dilute * m|molar (stock) (of) (solution) * (stock) (solution) to * of (a) * m|molar *", "(how|to) (do) (i) (you) dilute * m|molar (stock) (of) (solution) * (stock) (solution) to * of (a) * m|molar", "(how|to) (make|prepare) * of (a) * m|molar * from (a) * m|molar (stock) (solution)"], |c| {
        let (strong, volume, weak, what) = if has_word(t, &["dilute"]) { (c[0], c[2], c[3], c[1]) } else { (c[3], c[0], c[1], c[2]) };
        if let Some(r) = c.get(4) {
            if !r.split(' ').all(|w| ["how", "much", "stock", "volume", "of", "solution", "the", "do", "i", "need", "is", "needed", "what", "acid", "use"].contains(&w.trim_end_matches(['?', ','])) || w.eq_ignore_ascii_case(what)) {
                return None;
            }
        }
        let (a, b) = (undecimal(&constant(strong).filter(is_positive)?), undecimal(&constant(weak).filter(is_positive)?));
        let l = length_free(volume)?;
        if numeric::real(&a)? < numeric::real(&b)? {
            return Some(Err("Diluting cannot make a solution stronger".into()));
        }
        let v = neat(&div(&mul(&l.0, &b), &a));
        let mut f = Found::new(C, format!("stock of {strong} mol/L {what} for {volume} of {weak} mol/L")).answer("Stock needed", vec![format!("{} {}", show(&v, 6), l.1).into()], Grade::EXACT, "The amount of substance stays the same: exact arithmetic").value(&v);
        f.answer.as_mut()?.decimal = None;
        Some(Ok(f.steps(vec![Step::new("Before and after there is the same amount", "c1 V1 = c2 V2"), Step::new("So the volume of the stock is", format!("{weak} * {volume}/{strong}"))]).note(format!("Fill up with water to {volume}.")).when([])))
    })
}
/// A volume with its unit as typed
fn length_free(t: &str) -> Option<(Expr, String)> {
    let k = t.find(|c: char| c.is_alphabetic())?;
    (dimension(t[k..].trim()) == dimension("L")).then_some(())?;
    Some((Expr::rat(crate::numbers::rational(t[..k].trim())?), t[k..].trim().into()))
}
/// Half-reactions that everybody means by "burning"
const BURN: &[(&str, &str, &str)] = &[("hydrogen", "H2", "2 H2 + O2 -> 2 H2O"), ("methane", "CH4", "CH4 + 2 O2 -> CO2 + 2 H2O"), ("natural gas", "CH4", "CH4 + 2 O2 -> CO2 + 2 H2O"), ("ethane", "C2H6", "2 C2H6 + 7 O2 -> 4 CO2 + 6 H2O"), ("propane", "C3H8", "C3H8 + 5 O2 -> 3 CO2 + 4 H2O"), ("butane", "C4H10", "2 C4H10 + 13 O2 -> 8 CO2 + 10 H2O"), ("octane", "C8H18", "2 C8H18 + 25 O2 -> 16 CO2 + 18 H2O"), ("ethanol", "C2H5OH", "C2H5OH + 3 O2 -> 2 CO2 + 3 H2O"), ("methanol", "CH3OH", "2 CH3OH + 3 O2 -> 2 CO2 + 4 H2O"), ("glucose", "C6H12O6", "C6H12O6 + 6 O2 -> 6 CO2 + 6 H2O"), ("carbon", "C", "C + O2 -> CO2"), ("magnesium", "Mg", "2 Mg + O2 -> 2 MgO")];
fn burning(t: &str) -> Reply {
    try_fit(t, &["(how|what) (many|much|mass) (grams|g|mass|kg) (of) * (is|are) (made|formed|produced|released|given-off|created) (from|by|when|if) (burning|combustion|burn|burned) (of) * (of) *", "* (made|formed|produced|released) from|by burning|combustion (of) *"], |c| {
        let burnt = c.last()?.to_lowercase();
        let burnt = burnt.trim_end_matches(['?', '.']).trim_end_matches(" is burned").trim_end_matches(" burns").trim_end_matches(" is burnt");
        let (amount, fuel) = match burnt.split_once(" of ") { Some(p) => p, None if c.len() == 3 => (c[1], burnt), _ => return None };
        amount.starts_with(|c: char| c.is_ascii_digit()).then_some(())?;
        let b = BURN.iter().find(|b| b.0 == fuel || b.1.eq_ignore_ascii_case(fuel))?;
        let what = c[0].to_lowercase();
        let what = what.trim_start_matches("how many ").trim_start_matches("how much ").trim_start_matches("grams of ").trim_start_matches("g of ").trim_start_matches("mass of ");
        let made = match what { "water" | "h2o" => "H2O", "carbon dioxide" | "co2" => "CO2", _ => return None };
        let q = format!("how many grams of {made} from {amount} of {} in {}", b.1, b.2);
        Some(crate::adapt::facts(&q)?.map(|f| f.as_usual(format!("{} burns completely: {}", crate::shapes::capital(b.0), b.2))))
    })
}
/// How much of something is dissolved in a volume: 5 g NaCl in 250 ml
fn warming(t: &str) -> Reply {
    const HEAD: &str = "(how) (much) (what) (is) (the) (amount) (of) heat|energy|joules (is|are) (needed|required) (does) (it) (take|takes) to heat|raise|warm|bring (up) (the) (temperature) (of)";
    const PLAIN: &str = "(how) (much) (what) (is) (the) heat|energy (is) needed|required for";
    let shapes: Vec<String> = [HEAD, PLAIN].iter().flat_map(|h| [format!("{h} * (of) water (up) from * to *"), format!("{h} * (of) water (up) by *")]).collect();
    let shapes: Vec<&str> = shapes.iter().map(String::as_str).collect();
    try_fit(t, &shapes, |c| {
        // 20, 20 C, 20 °C, 20 degrees celsius: only the number counts, and Fahrenheit is another scale
        let degrees = |t: &str| {
            let k = t.char_indices().find(|(_, c)| !(c.is_ascii_digit() || matches!(c, '.' | '-'))).map_or(t.len(), |p| p.0);
            matches!(t[k..].trim().trim_end_matches('?').to_lowercase().as_str(), "" | "c" | "°c" | "k" | "°" | "degrees" | "degrees c" | "degrees celsius" | "celsius" | "kelvin").then(|| Rat::parse(&t[..k]))?
        };
        let rise = if c.len() == 3 { degrees(c[2])? - degrees(c[1])? } else { degrees(c[1])? };
        let amount = c[0].trim_end_matches(" of");
        let (m, dim) = measure(amount)?;
        // A litre of water weighs a kilogram
        let m = if dim == dimension("m^3") { mul(&m, &i(1000)) } else { m };
        if dim != dimension("kg") && dim != dimension("m^3") || !is_positive(&m) || rise <= Rat::zero() || c.len() == 3 && (degrees(c[1])? < Rat::zero() || degrees(c[2])? > Rat::from(100)) {
            return None;
        }
        let q = neat(&mul(&m, &mul(&i(4186), &Expr::rat(rise.clone()))));
        let (v, u) = scaled(&q, "J");
        let hours = short(&neat(&div(&q, &i(3_600_000))), 3);
        Some(Ok(Found::new(P, format!("energy to warm {amount} of water by {} °C", crate::numbers::plain(&rise))).answer("Energy", vec![format!("≈ {} {u}", short(&v, 3)).into()], Grade::ESTIMATE, "The specific heat capacity of water is a rounded textbook value, 4186 J/(kg K)").steps(vec![Step::new("Energy = mass * specific heat capacity * rise in temperature", format!("{} kg * 4186 J/(kg K) * {} K = {} J", short(&neat(&m), 6), crate::numbers::plain(&rise), short(&q, 8)))]).rows("properties", "Also", vec![Row::new("In kilowatt hours", format!("≈ {hours} kWh"), Grade::ESTIMATE)]).as_usual("No heat is lost, and the water neither freezes nor boils")))
    })
}
fn molarity(t: &str) -> Reply {
    try_fit(t, &["(what|find|calculate) (is) (the) molarity|concentration (of) (a) (solution) (of|with|when|if) * in * (water|solution)", "(what|find|calculate) (is) (the) molar concentration (of) (a) (solution) (of|with|when|if) * in * (water|solution)"], |c| {
        let lead: String = c[0].chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ' ')).collect();
        let (unit, name) = c[0][lead.len()..].split_once(' ')?;
        let name = name.trim_start_matches("of ").trim_end_matches(" (is)").trim_end_matches(" dissolved").trim();
        let (n, _) = measure(&format!("{} {unit}", lead.trim()))?;
        let volume = c[1].trim_end_matches('?').trim_end_matches(" water").trim_end_matches(" solution").trim_end_matches(" of");
        let (v, _) = measure(volume)?;
        let (gram, mole) = (dimension(unit) == dimension("g"), dimension(unit) == dimension("mol"));
        if !(gram || mole) || dimension(volume.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ' '))) != dimension("m^3") || !is_positive(&n) || !is_positive(&v) {
            return None;
        }
        let litres = neat(&mul(&v, &i(1000)));
        let (moles, first) = if gram {
            let f = quod_facts::parse_formula(name).ok()?;
            let m = match quod_facts::molar_mass(&f) { Ok(m) => m.value, Err(e) => return Some(Err(e)) };
            let g = neat(&mul(&n, &i(1000)));
            let k = neat(&div(&g, &Expr::rat(m.mid.clone())));
            let line = format!("{} g / ({}) = {} mol", short(&g, 6), m.show(), short(&k, 5));
            (k, line)
        } else {
            (n.clone(), format!("{} mol", short(&n, 5)))
        };
        let r = neat(&div(&moles, &litres));
        let f = Found::new(C, format!("concentration of {} {unit} of {name} in {volume}", lead.trim())).answer("Concentration", vec![format!("{} mol/L", short(&r, if gram { 4 } else { 6 })).into()], Grade::DERIVED, "Moles divided by litres, with the standard atomic weights").value(&r);
        Some(Ok(f.as_usual("The volume is that of the finished solution").steps(vec![Step::new("Amount in moles", first), Step::new("Divided by the volume in litres", format!("{} mol / {} L", short(&moles, 5), short(&litres, 6)))])))
    })
}
pub fn read(t: &str) -> Reply {
    if let Some(r) = molarity(t).or_else(|| warming(t)).or_else(|| decibels(t)).or_else(|| weak(t)).or_else(|| dilution(t)).or_else(|| burning(t)) {
        return Some(r);
    }
    if !t.chars().any(char::is_alphabetic) {
        return None;
    }
    // "in MPa" at the end is the unit of the answer
    let (body, target) = match t.trim_end_matches('?').rsplit_once(" in ").filter(|(b, u)| !b.is_empty() && (!dimension(u).is_empty() || *u == "degrees")) {
        Some((b, u)) => (b, Some(u)),
        None => (t, None),
    };
    let (given, words) = scan(body);
    if let Some(r) = combined(&given, &words) {
        return Some(r);
    }
    let seen: Vec<String> = words.iter().cloned().chain(given.iter().flat_map(|g| g.shown.split(' ').map(str::to_string))).collect();
    let mut why = None;
    for p in TOPICS.iter().filter(|p| p.key.split('|').any(|k| matching(k, &seen))) {
        match answer(p, &given, &words, target) {
            Some(Err(m)) => {
                why.get_or_insert(m);
            }
            Some(r) => return Some(r),
            None => {}
        }
    }
    why.map(Err)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t) {
            Some(Ok(f)) => f.answer.unwrap().lines[0].text.clone(),
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn every_formula_can_be_read() {
        for p in TOPICS {
            let e = quod_expr::parse(p.formula).unwrap();
            for v in e.variables() {
                let v = v.to_string();
                assert!(v == "d1" || p.inputs.iter().any(|i| i.0 == v) || FIXED.iter().any(|f| f.0 == v), "{}: {v}", p.title);
            }
            assert!(p.inputs.iter().all(|i| matches!(i.2, "" | "%" | "rad") || !unit_of(i).2.is_empty()), "{}", p.title);
        }
    }
    #[test]
    fn numbers_find_their_place() {
        for (q, a) in [
            ("time dilation factor at 0.8c", "≈ 1.6666667"),
            ("projectile launched at 20 m/s at 45 degrees range", "≈ 40.788649 m"),
            ("resistors 100, 220 and 330 ohm in parallel", "≈ 56.896552 Ω"),
            ("RC time constant 10 kohm 47 uF", "0.47 s"),
            ("resonant frequency of L = 10 mH, C = 100 nF", "≈ 5032.9212 Hz"),
            ("20 dB as a power ratio", "100"),
            ("sharpe ratio return 12% risk free 3% volatility 18%", "0.5"),
            ("10 kN over 25 mm^2 in MPa", "400 MPa"),
            ("nernst equation E0 = 1.10 V, n = 2, Q = 100 at 25 C", "≈ 1.0408407 V"),
            ("spring period of a banana 2 kg k = 50 N/m", "-"),
            ("lens focal length 10 cm", "! Distance of the image also needs the object distance"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
}
