//! The curves that have a name: how people call them, their formula, and what their letters mean.

/// Where to look for a letter before the search begins. Letters that only stretch or move the curve are worked out, not
/// searched: for given others the best ones follow at once.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    /// It stretches or moves the curve up.
    Out,
    /// So much for each step of x, up or down.
    Rate,
    /// The same, only above 0.
    Pace,
    /// A place on the axis of x.
    Place,
    /// A place above 0.
    Above,
    /// Many times the largest x.
    Barrier,
    /// A length along x.
    Width,
    /// A number without a unit, above 0.
    Shape,
    /// Of a wave: an angle, and how many turns.
    Phase,
    Wave,
    /// Of a formula that somebody typed.
    Any,
}
use Look::*;
pub struct Curve {
    pub name: &'static str,
    /// Other names, folded, without dashes and without "curve" or "model" behind them.
    pub words: &'static str,
    pub form: &'static str,
    /// The same for people: `{a}` is the number, `{+a}` the number with its sign as a term, `{-a}` with the other one.
    pub text: &'static str,
    pub letters: &'static [(&'static str, Look, &'static str)],
    /// What every x has to be: "" for anything, ">" above 0, "!" not 0, "0" not below 0
    pub domain: &'static str,
    pub usage: &'static str,
}
const fn c(name: &'static str, words: &'static str, form: &'static str, text: &'static str, letters: &'static [(&'static str, Look, &'static str)], domain: &'static str, usage: &'static str) -> Curve {
    Curve { name, words, form, text, letters, domain, usage }
}
pub const CURVES: &[Curve] = &[
    c("line", "linear|straight line|straight|first degree|least squares line|best fit line|linear regression", "a x + b", "y = {a} x{+b}", &[("a", Out, "slope"), ("b", Out, "intercept, y at x = 0")], "", "a steady rise or fall"),
    c("parabola", "quadratic|second degree|second order|square", "a x^2 + b x + c", "y = {a} x^2{+b} x{+c}", &[("a", Out, "in front of x^2"), ("b", Out, "in front of x"), ("c", Out, "y at x = 0")], "", "one bend, as a ball that is thrown"),
    c("cubic", "third degree|third order", "a x^3 + b x^2 + c x + d", "y = {a} x^3{+b} x^2{+c} x{+d}", &[("a", Out, "in front of x^3"), ("b", Out, "in front of x^2"), ("c", Out, "in front of x"), ("d", Out, "y at x = 0")], "", "two bends"),
    c("proportional", "line through the origin|line through origin|through the origin|through origin|through zero|direct proportion|directly proportional|proportionality", "a x", "y = {a} x", &[("a", Out, "y for each x")], "", "a line through (0, 0)"),
    c("inverse proportion", "inversely proportional|inverse|inverse proportional", "a/x", "y = {a}/x", &[("a", Out, "x times y")], "!", "twice the x, half the y"),
    c("exponential", "exponential growth|exponential decay|exp|decay|geometric growth|half life|compound growth", "a Exp[b x]", "y = {a} e^({b} x)", &[("a", Out, "y at x = 0"), ("b", Rate, "rate for each x")], "", "the same percentage for each step: interest, bacteria, radioactive decay"),
    c("exponential with a floor", "exponential with offset|exponential with constant|exponential plus constant|exponential plus offset|decay with offset|decay to a constant|cooling|newton's cooling|newtons cooling|newton cooling", "a Exp[-b x] + c", "y = {a} e^(-{b} x){+c}", &[("a", Out, "distance from the level at x = 0"), ("b", Pace, "rate for each x"), ("c", Out, "level in the end")], "", "coming closer to a level: tea that cools down"),
    c("double exponential", "biexponential|bi exponential|two phase decay|two exponentials", "a Exp[-b x] + c Exp[-d x]", "y = {a} e^(-{b} x){+c} e^(-{d} x)", &[("a", Out, "share of the first part"), ("b", Pace, "rate of the first part"), ("c", Out, "share of the second part"), ("d", Pace, "rate of the second part")], "", "a fast and a slow decay together"),
    c("stretched exponential", "kohlrausch|weibull decay", "a Exp[-(x/b)^c]", "y = {a} e^(-(x/{b})^{c})", &[("a", Out, "y at x = 0"), ("b", Above, "time scale"), ("c", Shape, "stretch, 1 for a plain decay")], "0", "a decay that slows down"),
    c("power", "power trend|allometric|freundlich|log log|scaling", "a x^b", "y = {a} x^{b}", &[("a", Out, "y at x = 1"), ("b", Any, "exponent")], ">", "twice the x, always the same multiple of y"),
    c("logarithmic", "log|logarithm|natural log|ln", "a + b Log[x]", "y = {a}{+b} ln(x)", &[("a", Out, "y at x = 1"), ("b", Out, "more for each 2.718-fold x")], ">", "fast at first, then ever slower"),
    c("square root", "root|sqrt", "a + b Sqrt[x]", "y = {a}{+b} √x", &[("a", Out, "y at x = 0"), ("b", Out, "in front of the root")], "0", "the time of a fall against the height"),
    c("hyperbola", "hyperbolic|reciprocal|reciprocal x", "a + b/x", "y = {a}{+b}/x", &[("a", Out, "level for large x"), ("b", Out, "in front of 1/x")], "!", "fixed costs that are shared"),
    c("logistic", "logistic growth|s shaped|s|sigmoid|sigmoidal|population growth|limited growth", "a/(1 + Exp[-b (x - c)])", "y = {a}/(1 + e^(-{b} (x{-c})))", &[("a", Out, "upper limit"), ("b", Rate, "steepness"), ("c", Place, "place of the middle")], "", "growth up to a limit"),
    c("gompertz", "gompertz growth|tumour growth|tumor growth", "a Exp[-b Exp[-c x]]", "y = {a} e^(-{b} e^(-{c} x))", &[("a", Out, "upper limit"), ("b", Shape, "how far below the limit it begins"), ("c", Pace, "rate for each x")], "", "growth up to a limit, with the steep part early"),
    c("saturating", "saturation|exponential saturation|exponential rise|charging|charging capacitor|capacitor charging|monomolecular", "a (1 - Exp[-b x])", "y = {a} (1 - e^(-{b} x))", &[("a", Out, "limit"), ("b", Pace, "rate for each x")], "", "from 0 towards a limit: a capacitor that is charged"),
    c("von bertalanffy", "bertalanffy|fish growth", "a (1 - Exp[-b (x - c)])", "y = {a} (1 - e^(-{b} (x{-c})))", &[("a", Out, "length in the end"), ("b", Pace, "rate for each x"), ("c", Place, "x at which it would be 0")], "", "the length of fish against their age"),
    c("michaelis menten", "michaelis|enzyme kinetics|enzyme|langmuir|monod|binding|one site binding|km and vmax|hyperbolic saturation", "a x/(b + x)", "y = {a} x/({b} + x)", &[("a", Out, "Vmax, the limit"), ("b", Above, "Km, x at half of the limit")], "0", "the speed of an enzyme against what it works on"),
    c("hill", "hill equation|cooperative binding", "a x^c/(b^c + x^c)", "y = {a} x^{c}/({b}^{c} + x^{c})", &[("a", Out, "limit"), ("b", Above, "x at half of the limit"), ("c", Shape, "Hill coefficient")], "0", "binding where one helps the next"),
    c("dose response", "4pl|four parameter logistic|4 parameter logistic|sigmoidal dose response|dose|ic50|ec50|elisa|inhibition", "d + (a - d)/(1 + (x/b)^c)", "y = {d} + ({a}{-d})/(1 + (x/{b})^{c})", &[("a", Out, "y without a dose"), ("b", Above, "EC50 or IC50, the dose of half the effect"), ("c", Shape, "steepness"), ("d", Out, "y at very high doses")], "0", "effect against dose, from one level to another"),
    c("gauss", "gaussian|bell|bell shaped|normal|gaussian peak|gauss peak|peak", "a Exp[-(x - b)^2/(2 c^2)]", "y = {a} e^(-(x{-b})^2/(2·{c}^2))", &[("a", Out, "height of the peak"), ("b", Place, "place of the peak"), ("c", Width, "width, the standard deviation")], "", "a single peak"),
    c("gauss with a floor", "gaussian with offset|gauss with offset|gaussian with baseline|gaussian plus constant|gaussian with constant", "a Exp[-(x - b)^2/(2 c^2)] + d", "y = {a} e^(-(x{-b})^2/(2·{c}^2)){+d}", &[("a", Out, "height above the floor"), ("b", Place, "place of the peak"), ("c", Width, "width, the standard deviation"), ("d", Out, "floor")], "", "a single peak on a level"),
    c("lorentz", "lorentzian|cauchy|lorentzian peak|resonance", "a/(1 + ((x - b)/c)^2)", "y = {a}/(1 + ((x{-b})/{c})^2)", &[("a", Out, "height of the peak"), ("b", Place, "place of the peak"), ("c", Width, "half of the width at half height")], "", "a peak with long tails: a spectral line"),
    c("sine", "sin|sinusoidal|sine wave|sinus|cosine|wave|seasonal|periodic|harmonic", "a Sin[b x + c] + d", "y = {a} sin({b} x{+c}){+d}", &[("a", Out, "amplitude"), ("b", Wave, "2π over the period"), ("c", Phase, "phase"), ("d", Out, "middle")], "", "what comes back: tides, seasons, sound"),
    c("arrhenius", "", "a Exp[-b/x]", "y = {a} e^(-{b}/x)", &[("a", Out, "limit for large x"), ("b", Barrier, "activation energy over the gas constant")], ">", "the speed of a reaction against the temperature in kelvin"),
];
pub fn find(t: &str) -> Option<&'static Curve> {
    CURVES.iter().find(|c| c.name == t || c.words.split('|').any(|w| w == t))
}
/// Of a curve that is a sum of powers.
pub fn degree(name: &str) -> Option<usize> {
    match name { "line" => Some(1), "parabola" => Some(2), "cubic" => Some(3), _ => name.strip_prefix("degree ")?.parse().ok() }
}
