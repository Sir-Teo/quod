//! Special functions to any number of digits, with proof of every digit.
//!
//! Each value is computed in ball arithmetic: a high-precision midpoint and a radius that covers
//! rounding, uncertainty in the arguments, and the part of every series that was left out. The
//! bound used for each truncation is stated, with its source, next to the code and in
//! [`Info::method`]. Precision grows automatically until the requested digits are certain.
//!
//! What a result means:
//! * **exact** ([`Enclosure::is_exact`], or [`exact`] returning an expression): the value itself.
//! * **enclosure** ([`eval`], [`eval_expr`], [`decimal`]): the true value lies in the stated ball.
//! * **estimate** ([`fast`]): ordinary floating point with an error estimate, for plots and
//!   quadrature. Not a proof.
//! * **refused** ([`Why`]): no value, with a one-sentence reason.
//!
//! Conventions follow Mathematica, including the side from which branch cuts are continuous. Where
//! they are disputed (`Zeta[s, a]` with a <= 0, 0^0) the answer is a refusal.
#![forbid(unsafe_code)]
// Constants such as 3.1416 are deliberate upper bounds.
#![allow(clippy::approx_constant)]
mod ball;
mod bessel;
mod decimal;
mod exact;
mod expint;
mod expr;
mod fast;
mod gamma;
mod hyper;
mod misc;

pub use ball::{bernoulli, budget_left, catalan, euler_gamma, exhausted, ln2, pi, prec, with_budget, with_prec, zeta3, Complex, Mag, Real};
pub use decimal::{decimal, decimal_expr, format, Decimal};
pub use exact::exact;
pub use expr::eval_expr;
pub use fast::{fast, Fast};

use bessel::{airy, bessel, Airy, Kind};
use quod_num::{work, Ball, Rat};
use std::fmt;

type C = Complex;

/// An argument. Only `Exact`, `Complex` and `Refine` can be evaluated to any number of digits.
#[derive(Clone)]
pub enum Arg<'a> {
    Exact(Rat),
    /// re + im i
    Complex(Rat, Rat),
    /// Some real number in this ball.
    Ball(Ball),
    /// Some real number between these bounds, for example an isolating interval.
    Interval(Rat, Rat),
    /// A number that can be enclosed as tightly as needed: called with a precision in bits.
    Refine(&'a dyn Fn(usize) -> Option<Complex>),
}
impl From<Rat> for Arg<'_> {
    fn from(r: Rat) -> Self {
        Arg::Exact(r)
    }
}
impl From<i64> for Arg<'_> {
    fn from(n: i64) -> Self {
        Arg::Exact(Rat::from(n))
    }
}
impl Arg<'_> {
    fn get(&self) -> C {
        match self {
            Arg::Exact(r) => C::real(Real::rat(r)),
            Arg::Complex(a, b) => C::rat(a, b),
            Arg::Ball(b) => C::real(Real::from_ball(b)),
            Arg::Interval(a, b) => C::real(Real::interval(a, b)),
            Arg::Refine(f) => f(prec()).unwrap_or_else(C::unknown),
        }
    }
    fn fixed_width(&self) -> bool {
        match self {
            Arg::Ball(b) => !b.rad.is_zero(),
            Arg::Interval(a, b) => a != b,
            _ => false,
        }
    }
    /// The exact rational value, if it is one.
    fn rational(&self) -> Option<Rat> {
        match self {
            Arg::Exact(r) => Some(r.clone()),
            Arg::Complex(r, i) if i.is_zero() => Some(r.clone()),
            Arg::Interval(a, b) if a == b => Some(a.clone()),
            _ => None,
        }
    }
}

/// Why there is no value. `Display` gives the sentence to show.
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    UnknownFunction(String),
    /// Wrong number or kind of arguments.
    BadArguments(String),
    /// The function is infinite here.
    Pole(String),
    /// The function has no agreed or finite value here.
    Undefined(String),
    /// The value cannot be written down.
    TooBig,
    /// The work limit was reached.
    Budget,
    /// More precision did not settle it; the value may be exactly zero or on a boundary.
    Undecided(String),
    /// The given interval is too wide or touches a singularity.
    TooWide,
}
impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Why::UnknownFunction(n) => write!(f, "I don't know a special function called {n}."),
            Why::BadArguments(s) | Why::Pole(s) | Why::Undefined(s) | Why::Undecided(s) => f.write_str(s),
            Why::TooBig => f.write_str("This number, or a step on the way to it, is too large or too close to zero to write down."),
            Why::Budget => f.write_str("This would take more work than the limit allows; ask for fewer digits or a smaller argument."),
            Why::TooWide => f.write_str("The input is only known to lie in an interval, and that interval is too wide here to say anything useful."),
        }
    }
}
impl std::error::Error for Why {}

/// A proved enclosure: the true value lies in the box `re` x `im`.
#[derive(Clone, Debug)]
pub struct Enclosure {
    pub re: Real,
    pub im: Real,
    /// Significant digits that are certain, for each nonzero part (or, if `small_part`, relative
    /// to the modulus of the value).
    /// Fewer than asked for, possibly 0, when an input is an interval or a rounded decimal.
    pub digits: usize,
    /// One part could not be told apart from zero; it is still enclosed.
    pub small_part: bool,
    /// The value itself, when it is a known rational number.
    pub exact: Option<Rat>,
    /// How the error was bounded, with its source.
    pub method: &'static str,
}
impl Enclosure {
    fn of_rational(v: Rat, digits: usize) -> Enclosure {
        let re = with_prec((digits as f64 * std::f64::consts::LOG2_10) as usize + 64, || Real::rat(&v));
        Enclosure { re, im: Real::zero(), digits, small_part: false, exact: Some(v), method: "exact value" }
    }
    pub fn is_exact(&self) -> bool {
        self.exact.is_some() || self.re.is_exact() && self.im.is_exact()
    }
    pub fn is_real(&self) -> bool {
        self.im.is_zero()
    }
    pub fn contains(&self, re: &Rat, im: &Rat) -> bool {
        self.re.contains(re) && self.im.contains(im)
    }
    pub fn to_f64(&self) -> (f64, f64) {
        (self.re.to_f64(), self.im.to_f64())
    }
    /// The real part as a `quod_num` ball with `p` fractional bits, if the value is real.
    pub fn to_ball(&self, p: usize) -> Option<Ball> {
        if self.is_real() { self.re.to_ball(p) } else { None }
    }
}

/// One supported function.
pub struct Info {
    pub name: &'static str,
    /// Other accepted names.
    pub aliases: &'static [&'static str],
    /// Allowed argument counts.
    pub arity: &'static [usize],
    /// Argument names and meaning, in words.
    pub about: &'static str,
    /// How the truncation error is bounded, with its source.
    pub method: &'static str,
}
const M_GAMMA: &str = "Stirling's series; the error is at most the first omitted term times sec(arg z/2)^(2n) (DLMF 5.11(ii))";
const M_EM: &str = "Euler-Maclaurin summation; the remainder integral is bounded term by term (Johansson 2014)";
const M_SERIES: &str = "Convergent series with a geometric tail bound, or an asymptotic series with a remainder bound from Taylor's theorem (Johansson 2016; Olver)";
const M_WALK: &str = "Hypergeometric series with a geometric tail bound, linear transformations (DLMF 15.8), or Taylor steps of the differential equation with a majorant bound";
const M_AGM: &str = "Arithmetic-geometric mean; the distance to the limit is at most the current gap (DLMF 19.8)";
const M_W: &str = "Newton's method, then a contraction proof that exactly one root lies in the ball, on the stated branch (Corless et al. 1996)";
const M_LI: &str = "Defining series, expansion in log z with zeta values, or inversion formulas, each with a geometric tail bound (DLMF 25.12)";
const M_CONST: &str = "A fast series whose tail is bounded by its last term";
const M_THETA: &str = "The defining q-series; terms fall faster than a geometric series, which bounds the tail (DLMF 20.2)";

macro_rules! infos { ($($n:literal $al:tt $ar:tt $m:ident $ab:literal;)*) => { &[$(Info { name: $n, aliases: &$al, arity: &$ar, about: $ab, method: $m }),*] } }
/// Everything [`eval`] accepts.
pub const FUNCTIONS: &[Info] = infos![
    "Gamma" [] [1, 2, 3] M_GAMMA "Gamma[z]; Gamma[a, z] is the upper incomplete function; Gamma[a, x, y] the difference";
    "LogGamma" [] [1] M_GAMMA "log of Gamma, continuous from the positive axis";
    "Factorial" [] [1] M_GAMMA "z! = Gamma[z + 1]";
    "GammaRegularized" [] [2] M_SERIES "Gamma[a, z] / Gamma[a]";
    "PolyGamma" ["Digamma"] [1, 2] M_EM "PolyGamma[z] is the digamma function; PolyGamma[n, z] its n-th derivative";
    "HarmonicNumber" [] [1] M_EM "1 + 1/2 + ... + 1/n, extended to all numbers";
    "Beta" [] [2, 3] M_GAMMA "Beta[a, b]; Beta[z, a, b] is the incomplete function";
    "Binomial" [] [2] M_GAMMA "Gamma[n + 1]/(Gamma[k + 1] Gamma[n - k + 1])";
    "BetaRegularized" [] [3] M_WALK "Beta[z, a, b] / Beta[a, b]";
    "Erf" [] [1] M_SERIES "error function";
    "Erfc" [] [1] M_SERIES "1 - Erf[z], accurate when tiny";
    "Erfi" [] [1] M_SERIES "imaginary error function";
    "FresnelS" [] [1] M_SERIES "integral of sin(pi t^2/2)";
    "FresnelC" [] [1] M_SERIES "integral of cos(pi t^2/2)";
    "ExpIntegralEi" ["Ei"] [1] M_SERIES "exponential integral Ei, real for real z";
    "ExpIntegralE" [] [2] M_SERIES "ExpIntegralE[n, z]";
    "LogIntegral" ["Li"] [1] M_SERIES "logarithmic integral li(z) = Ei(log z)";
    "SinIntegral" ["Si"] [1] M_SERIES "integral of sin(t)/t";
    "CosIntegral" ["Ci"] [1] M_SERIES "cosine integral";
    "SinhIntegral" ["Shi"] [1] M_SERIES "integral of sinh(t)/t";
    "CoshIntegral" ["Chi"] [1] M_SERIES "hyperbolic cosine integral";
    "Zeta" ["RiemannZeta"] [1, 2] M_EM "Riemann zeta; Zeta[s, a] is the Hurwitz function for a > 0";
    "HurwitzZeta" [] [2] M_EM "sum of (k + a)^-s with principal powers";
    "DirichletEta" [] [1] M_EM "1 - 2^-s + 3^-s - ...";
    "DirichletBeta" [] [1] M_EM "1 - 3^-s + 5^-s - ...";
    "PolyLog" [] [2] M_LI "PolyLog[s, z]; order 2 is the dilogarithm";
    "BesselJ" [] [2] M_SERIES "BesselJ[order, z]";
    "BesselY" [] [2] M_SERIES "BesselY[order, z]";
    "BesselI" [] [2] M_SERIES "BesselI[order, z]";
    "BesselK" [] [2] M_SERIES "BesselK[order, z]";
    "AiryAi" [] [1] M_SERIES "Airy function Ai";
    "AiryBi" [] [1] M_SERIES "Airy function Bi";
    "AiryAiPrime" [] [1] M_SERIES "derivative of Ai";
    "AiryBiPrime" [] [1] M_SERIES "derivative of Bi";
    "Hypergeometric0F1" [] [2] M_SERIES "0F1(; b; z)";
    "Hypergeometric1F1" [] [3] M_SERIES "Kummer's 1F1(a; b; z)";
    "Hypergeometric2F1" [] [4] M_WALK "Gauss's 2F1(a, b; c; z)";
    "EllipticK" [] [1] M_AGM "complete elliptic integral of the parameter m = k^2";
    "EllipticE" [] [1] M_AGM "complete elliptic integral of the second kind, parameter m = k^2";
    "ArithmeticGeometricMean" ["AGM"] [2] M_AGM "common limit of repeated arithmetic and geometric means";
    "ProductLog" ["LambertW"] [1, 2] M_W "solution w of w e^w = z; ProductLog[k, z] is branch k";
    "EllipticTheta" [] [3] M_THETA "EllipticTheta[a, z, q] for a = 1, 2, 3, 4 and |q| < 1";
    "Pi" [] [0] M_CONST "Pi by Machin's formula";
    "EulerGamma" [] [0] M_EM "Euler's constant, as -digamma(1)";
    "Catalan" [] [0] M_CONST "Catalan's constant";
    "Zeta3" ["Apery"] [0] M_CONST "Apery's constant Zeta[3]";
];
/// Look a function up by name or alias.
pub fn info(name: &str) -> Option<&'static Info> {
    FUNCTIONS.iter().find(|f| f.name == name || f.aliases.contains(&name))
}

/// Work allowed for one evaluation, in rough units of a machine-word multiplication: a few seconds.
pub const DEFAULT_BUDGET: u64 = 5_000_000_000;

/// Evaluate a special function so that `digits` significant digits are certain.
pub fn eval(name: &str, args: &[Arg], digits: usize) -> Result<Enclosure, Why> {
    eval_with_budget(name, args, digits, DEFAULT_BUDGET)
}
/// The function on boxes of complex numbers, to the working precision of the meter: a box with every value it takes there,
/// or `None` where nothing is known, as beside a pole.
pub fn enclose(name: &str, args: &[Complex]) -> Option<Complex> {
    let f = info(name).filter(|f| f.arity.contains(&args.len()))?;
    if !args.iter().all(|x| x.is_finite()) {
        return None;
    }
    // Poles, and arguments that must be whole, are known by the same rules as for a single value.
    let boxes: Vec<_> = args.iter().map(|x| move |_| Some(x.clone())).collect();
    let points: Vec<Arg> = args.iter().zip(&boxes).map(|(x, b)| exact_arg(x).unwrap_or(Arg::Refine(b))).collect();
    if let Some(r) = check_call(f, &points, 1).ok()? {
        return Some(Complex::real(Real::rat(&r)));
    }
    let v = call(f.name, args);
    (v.is_finite() && !work::stopped()).then_some(v)
}
pub fn eval_with_budget(name: &str, args: &[Arg], digits: usize, budget: u64) -> Result<Enclosure, Why> {
    with_budget(budget, || eval_here(name, args, digits))
}
fn eval_here(name: &str, args: &[Arg], digits: usize) -> Result<Enclosure, Why> {
    let f = info(name).ok_or_else(|| Why::UnknownFunction(name.into()))?;
    // Refinable arguments that turn out to be exact get the same checks as exact ones.
    let args: Vec<Arg> = args
        .iter()
        .map(|a| match a {
            Arg::Refine(_) => with_prec(64, || exact_arg(&a.get())).unwrap_or_else(|| a.clone()),
            a => a.clone(),
        })
        .collect();
    let args = &args[..];
    check_call(f, args, digits)?;
    // A rational value (zeros included) is returned as such; no precision could prove a zero.
    if let Some(q) = args.iter().map(|a| a.rational()).collect::<Option<Vec<_>>>() {
        if let Some(v) = exact(f.name, &q).and_then(|e| e.as_rat()) {
            return Ok(Enclosure::of_rational(v, digits));
        }
    }
    let r = refine(digits, args.iter().any(|a| a.fixed_width()), f.method, || {
        if let ("Gamma", [Arg::Exact(r)], true) = (f.name, args, prec() > 600) {
            return gamma::gamma_rational(r);
        }
        let v: Vec<C> = args.iter().map(|a| a.get()).collect();
        if v.iter().all(|x| x.is_finite()) { call(f.name, &v) } else { C::unknown() }
    });
    // Numbers of more than 2^50 bits are unknown to the arithmetic, and arguments this large are what leads to them.
    let huge = args.iter().any(|a| a.get().abs_up().log2() > 40.0);
    r.map_err(|e| match e {
        Why::Undecided(_) if huge => Why::TooBig,
        Why::Undecided(_) => Why::Undecided(format!("I could not pin down this value of {}: the arguments may sit on a pole, a zero or a branch cut, or be too extreme for my methods.", f.name)),
        e => e,
    })
}
/// Raise the precision until `f` delivers.
pub(crate) fn refine(digits: usize, fixed: bool, method: &'static str, f: impl Fn() -> C) -> Result<Enclosure, Why> {
    let want = digits as f64 * std::f64::consts::LOG2_10 + 3.0;
    let done = |v: C, digits: usize, small_part: bool| Enclosure { re: v.re, im: v.im, digits, small_part, exact: None, method };
    let mut p = want as usize + 40;
    let mut near_zero = 0;
    let mut best: Option<(f64, C)> = None;
    for round in 0..40 {
        let v = with_prec(p, &f);
        if exhausted() {
            // The value itself is still a proved enclosure if it is finite, but not to `digits`.
            return Err(Why::Budget);
        }
        let part = |x: &Real| if x.is_zero() { f64::INFINITY } else if x.contains_zero() { 0.0 } else { x.rel_bits() };
        let bits = part(&v.re).min(part(&v.im));
        if bits >= want {
            return Ok(done(v, digits, false));
        }
        if fixed {
            if v.is_finite() && best.as_ref().is_none_or(|b| bits > b.0) {
                best = Some((bits, v));
            }
            if round < 2 {
                p = p * 3 / 2 + 60;
                continue;
            }
            let (bits, v) = best.ok_or(Why::TooWide)?;
            return Ok(done(v, ((bits - 3.0).max(0.0) / std::f64::consts::LOG2_10) as usize, false));
        }
        if !v.is_finite() {
            if p > 30 * (want as usize + 100) {
                return Err(Why::Undecided("I could not separate this value from a special point.".into()));
            }
            p = 2 * p + 20;
            continue;
        }
        let whole = v.abs_up().log2() - v.radius().log2();
        if whole >= want && bits <= 0.0 && !v.is_real() {
            // The value is known, but one part of it is relatively tiny or zero.
            near_zero += 1;
            if near_zero > 2 {
                return Ok(done(v, digits, true));
            }
            p += p / 2 + 40;
            continue;
        }
        if bits <= 0.0 {
            if v.abs_up().log2() < -1e13 {
                return Err(Why::TooBig);
            }
            if p > 40 * (want as usize + 100) {
                return Err(Why::Undecided("I could not tell this value apart from zero, even with much more precision.".into()));
            }
            p = 2 * p + 20;
        } else {
            p += (want - bits) as usize + 12 + 4 * round;
        }
    }
    Err(Why::Undecided("More precision did not settle this value.".into()))
}

fn bad(s: &str) -> Why {
    Why::BadArguments(s.into())
}
fn small_int(r: &Option<Rat>, lo: i64, hi: i64) -> Option<i64> {
    r.as_ref()?.to_i64().filter(|n| (lo..=hi).contains(n))
}
/// Reject calls with no value; return the value when it is an obvious rational.
fn check_call(f: &Info, args: &[Arg], digits: usize) -> Result<Option<Rat>, Why> {
    if !f.arity.contains(&args.len()) {
        return Err(Why::BadArguments(format!("{} takes {} argument(s), not {}.", f.name, f.arity.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" or "), args.len())));
    }
    if !(1..=1_000_000).contains(&digits) {
        return Err(bad("The number of digits must be between 1 and 1000000."));
    }
    let q: Vec<Option<Rat>> = args.iter().map(|a| a.rational()).collect();
    let (zero, one) = (Rat::zero(), Rat::one());
    let is = |i: usize, v: &Rat| q.get(i).is_some_and(|x| x.as_ref() == Some(v));
    let nonpos = |x: &Option<Rat>| x.as_ref().is_some_and(|r| r.is_int() && r <= &zero);
    let pole = |s: &str| Err(Why::Pole(s.into()));
    // Is the real part of an argument above a bound? None when not known.
    let above = |i: usize, v: &Rat| match &args[i] {
        Arg::Exact(r) | Arg::Complex(r, _) => Some(r > v),
        a => with_prec(96, || (&a.get().re - &Real::rat(v)).sign()).map(|s| s > 0),
    };
    match (f.name, args.len()) {
        ("Gamma" | "LogGamma" | "PolyGamma", 1) if nonpos(&q[0]) => {
            return pole("This function is infinite at zero and at the negative integers.");
        }
        ("Binomial", 2) if q[0].as_ref().is_some_and(|r| nonpos(&Some(r + &one))) => {
            return pole("At the negative whole numbers this has no single value.");
        }
        ("Factorial" | "HarmonicNumber", 1) if q[0].as_ref().is_some_and(|r| nonpos(&Some(r + &one))) => {
            return pole("This function is infinite at the negative integers.");
        }
        ("Gamma" | "GammaRegularized", n) if n >= 2 => {
            if f.name == "GammaRegularized" && nonpos(&q[0]) && !is(1, &zero) {
                return Ok(Some(zero));
            }
            if n == 3 && q[1].is_some() && q[1] == q[2] && !is(1, &zero) {
                return Ok(Some(zero));
            }
            if (1..n).any(|i| is(i, &zero)) && above(0, &zero) == Some(false) {
                return pole("The incomplete gamma function is infinite at 0 unless its order has a positive real part.");
            }
        }
        ("PolyGamma", 2) => {
            if small_int(&q[0], 0, 100_000).is_none() {
                return Err(bad("The first argument of PolyGamma counts derivatives, so it must be a whole number 0, 1, 2, ..."));
            }
            if nonpos(&q[1]) {
                return pole("PolyGamma is infinite at zero and at the negative integers.");
            }
        }
        ("Beta", 2) if nonpos(&q[0]) || nonpos(&q[1]) => {
            return pole("Beta is infinite, or has no single value, when an argument is zero or a negative integer.");
        }
        ("Beta" | "BetaRegularized", 3) => {
            if nonpos(&q[1]) || f.name == "BetaRegularized" && nonpos(&q[2]) {
                return pole("The incomplete beta function is infinite, or has no single value, for this parameter.");
            }
            if is(0, &zero) {
                return match above(1, &zero) {
                    Some(false) => pole("The incomplete beta function is infinite at 0 unless its first parameter is positive."),
                    known => Ok(known.map(|_| zero)),
                };
            }
            if let (Some(a), Some(b), "BetaRegularized") = (&q[1], &q[2], f.name) {
                if nonpos(&Some(a + b)) {
                    return pole("BetaRegularized is infinite when its parameters add up to zero or a negative integer, because it divides by Beta[a, b] = 0.");
                }
            }
            if is(0, &one) && above(2, &zero) == Some(false) {
                return pole("The incomplete beta function is infinite at 1 unless its second parameter is positive.");
            }
        }
        ("Erf" | "Erfi" | "FresnelS" | "FresnelC" | "SinIntegral" | "SinhIntegral" | "LogIntegral", 1) if is(0, &zero) => return Ok(Some(zero)),
        ("Erfc", 1) if is(0, &zero) => return Ok(Some(one)),
        ("ExpIntegralEi" | "CosIntegral" | "CoshIntegral", 1) if is(0, &zero) => return pole("This integral diverges to minus infinity at 0."),
        ("LogIntegral", 1) if is(0, &one) => return pole("The logarithmic integral diverges to minus infinity at 1."),
        ("ExpIntegralE", 2) if is(1, &zero) => match (&q[0], above(0, &one)) {
            (Some(n), Some(true)) => return Ok(Some((n - &one).recip())),
            (_, Some(false)) => return pole("ExpIntegralE is infinite at 0 unless its order exceeds 1."),
            _ => {}
        },
        ("Zeta" | "HurwitzZeta", n) => {
            if is(0, &one) {
                return pole("The zeta function is infinite at s = 1.");
            }
            if n == 1 {
                if let Some(s) = small_int(&q[0], -1_000_000_000, 0) {
                    if s == 0 {
                        return Ok(Some(Rat::frac(-1, 2)));
                    }
                    if s % 2 == 0 {
                        return Ok(Some(zero));
                    }
                }
            } else {
                // Mathematica sums ((k + a)^2)^(-s/2) here, which for Re a <= 0 is the same only when s is even.
                let even = q[0].as_ref().is_some_and(|r| (r / &Rat::from(2)).is_int()) && !nonpos(&q[1]);
                if f.name == "Zeta" && !even && above(1, &zero) != Some(true) {
                    return Err(Why::Undefined("Conventions for Zeta[s, a] disagree unless a is positive; HurwitzZeta uses principal powers.".into()));
                }
                // The term 0^-s is harmless when s is negative (or 0, by continuity in a).
                let whole = q[0].as_ref().is_some_and(|r| r.is_int() && r <= &zero);
                if nonpos(&q[1]) && !whole && above(0, &zero) != Some(false) {
                    return pole("The Hurwitz zeta sum contains a division by zero when a is zero or a negative integer.");
                }
            }
        }
        ("PolyLog", 2) => {
            if is(1, &zero) {
                return Ok(Some(zero));
            }
            if is(1, &one) && above(0, &one) == Some(false) {
                return pole("The polylogarithm is infinite at z = 1 unless its order exceeds 1.");
            }
        }
        ("BesselJ" | "BesselI", 2) if is(1, &zero) => match &q[0] {
            Some(v) if v.is_zero() => return Ok(Some(one)),
            Some(v) if v.is_int() || !v.is_neg() => return Ok(Some(zero)),
            _ => match above(0, &zero) {
                Some(true) => return Ok(Some(zero)),
                Some(false) => return pole("This Bessel function is infinite, or undefined, at 0 for this order."),
                None => {}
            },
        },
        // Y of order -n - 1/2 is J of order n + 1/2 up to sign.
        ("BesselY", 2) if is(1, &zero) && q[0].as_ref().is_some_and(|v| v.is_neg() && (v + &Rat::frac(1, 2)).is_int()) => return Ok(Some(zero)),
        ("BesselY" | "BesselK", 2) if is(1, &zero) => return pole("This Bessel function is infinite at 0."),
        ("Hypergeometric0F1", 2) if nonpos(&q[0]) => return Err(Why::Undefined("The series divides by zero when b is zero or a negative integer.".into())),
        ("Hypergeometric1F1", 3) if nonpos(&q[1]) => ends_first(&[&q[0]], &q[1])?,
        ("Hypergeometric2F1", 4) => {
            if nonpos(&q[2]) {
                ends_first(&[&q[0], &q[1]], &q[2])?;
            }
            if is(3, &one) && !nonpos(&q[0]) && !nonpos(&q[1]) {
                let gap = with_prec(96, || (&args[2].get().re - &(&args[0].get().re + &args[1].get().re)).sign());
                let exact = q[..3].iter().all(|x| x.is_some()) && q[2].as_ref() == Some(&(q[0].as_ref().unwrap() + q[1].as_ref().unwrap()));
                if exact || gap.is_some_and(|s| s <= 0) {
                    return pole("2F1 is infinite, or has no limit, at z = 1 unless c > a + b.");
                }
            }
        }
        ("EllipticK", 1) if is(0, &one) => return pole("EllipticK is infinite at m = 1."),
        ("ProductLog", n) => {
            if n == 2 && small_int(&q[0], -1 << 40, 1 << 40).is_none() {
                return Err(bad("The first argument of ProductLog numbers the branch, so it must be a whole number."));
            }
            if is(n - 1, &zero) {
                return if n == 1 || is(0, &zero) { Ok(Some(zero)) } else { pole("Only the principal branch of ProductLog is finite at 0.") };
            }
        }
        ("EllipticTheta", 3) => {
            if small_int(&q[0], 1, 4).is_none() {
                return Err(bad("The first argument of EllipticTheta must be 1, 2, 3 or 4."));
            }
            let big = match &args[2] {
                Arg::Complex(a, b) => a * a + b * b >= one,
                _ => q[2].as_ref().is_some_and(|r| r.abs() >= one),
            };
            if big {
                return Err(Why::Undefined("Theta functions need |q| < 1; the series diverges otherwise.".into()));
            }
        }
        ("ArithmeticGeometricMean", 2) => {
            if let (Some(a), Some(b)) = (&q[0], &q[1]) {
                if a.is_zero() || b.is_zero() {
                    return Ok(Some(zero));
                }
                if a.is_neg() != b.is_neg() {
                    return Err(Why::Undefined("The arithmetic-geometric mean has no single value for numbers of opposite sign.".into()));
                }
            }
        }
        _ => {}
    }
    Ok(None)
}
/// With a lower parameter c = -m the series is defined only if it stops before term m + 1.
fn ends_first(upper: &[&Option<Rat>], c: &Option<Rat>) -> Result<(), Why> {
    let zero = Rat::zero();
    let c = c.as_ref().unwrap();
    if upper.iter().any(|a| a.as_ref().is_some_and(|a| a.is_int() && *a <= zero && a > c)) {
        return Ok(());
    }
    Err(Why::Undefined("The lower parameter is zero or a negative integer, so the series divides by zero (or its value is a matter of convention).".into()))
}

/// An exact ball as an exact argument.
fn exact_arg(c: &C) -> Option<Arg<'static>> {
    if c.is_exact() { Some(Arg::Complex(c.re.mid_rat()?, c.im.mid_rat()?)) } else { None }
}

/// x if its real part is certainly positive, else unknown.
fn positive(x: C) -> C {
    if x.re.is_pos() { x } else { C::unknown() }
}
/// The function at a point, at the current working precision.
fn call(name: &str, a: &[C]) -> C {
    let one = C::one();
    let beta_inc = |z: &C, a: &C, b: &C| &(&z.pow(a) / a) * &hyper::f21(a, &(&one - b), &a.add_i(1), z);
    let k = |x: &C| x.as_i64().unwrap_or(0);
    match (name, a) {
        ("Gamma", [z]) => gamma::gamma(z),
        ("Gamma", [a, z]) => gamma::gamma_upper(a, z),
        ("Gamma", [a, x, y]) => &gamma::gamma_upper(a, x) - &gamma::gamma_upper(a, y),
        ("GammaRegularized", [a, z]) => if z.is_zero() { one } else { &gamma::gamma_upper(a, z) * &gamma::rgamma(a) },
        ("LogGamma", [z]) => gamma::lgamma(z),
        ("Factorial", [z]) => gamma::gamma(&z.add_i(1)),
        ("PolyGamma", [z]) => gamma::digamma(z),
        ("PolyGamma", [n, z]) => if n.is_zero() { gamma::digamma(z) } else { gamma::polygamma(k(n), z) },
        ("HarmonicNumber", [z]) => &gamma::digamma(&z.add_i(1)) + &C::real(euler_gamma()),
        ("Beta", [a, b]) => gamma::beta(a, b),
        ("Beta", [z, a, b]) => if z.as_i64() == Some(1) { gamma::beta(a, &positive(b.clone())) } else { beta_inc(z, a, b) },
        ("Binomial", [n, k]) => &gamma::gamma(&n.add_i(1)) * &(&gamma::rgamma(&k.add_i(1)) * &gamma::rgamma(&(n - k).add_i(1))),
        ("BetaRegularized", [z, a, b]) => if z.as_i64() == Some(1) { one } else { &beta_inc(z, a, b) / &gamma::beta(a, b) },
        ("Erf", [z]) => expint::erf(z),
        ("Erfc", [z]) => expint::erfc(z),
        ("Erfi", [z]) => expint::erfi(z),
        ("FresnelS", [z]) => expint::fresnel(z).1,
        ("FresnelC", [z]) => expint::fresnel(z).0,
        ("ExpIntegralEi", [z]) => expint::ei(z),
        ("ExpIntegralE", [n, z]) => if z.is_zero() { positive(n.add_i(-1)).inv() } else { expint::expint_e(n, z) },
        ("LogIntegral", [z]) => expint::li(z),
        ("SinIntegral", [z]) => expint::si(z),
        ("CosIntegral", [z]) => expint::ci(z),
        ("SinhIntegral", [z]) => expint::shi(z),
        ("CoshIntegral", [z]) => expint::chi(z),
        ("Zeta", [s]) => gamma::zeta(s),
        ("Zeta" | "HurwitzZeta", [s, a]) => gamma::hurwitz(s, a),
        ("DirichletEta", [s]) => gamma::eta(s),
        ("DirichletBeta", [s]) => gamma::dirichlet_beta(s),
        ("PolyLog", [s, z]) => misc::polylog(s, z),
        ("BesselJ", [n, z]) => bessel(Kind::J, n, z),
        ("BesselY", [n, z]) => bessel(Kind::Y, n, z),
        ("BesselI", [n, z]) => bessel(Kind::I, n, z),
        ("BesselK", [n, z]) => bessel(Kind::K, n, z),
        ("AiryAi", [z]) => airy(Airy::Ai, z),
        ("AiryBi", [z]) => airy(Airy::Bi, z),
        ("AiryAiPrime", [z]) => airy(Airy::AiPrime, z),
        ("AiryBiPrime", [z]) => airy(Airy::BiPrime, z),
        ("Hypergeometric0F1", [b, z]) => hyper::f01(b, z),
        ("Hypergeometric1F1", [a, b, z]) => hyper::f11(a, b, z),
        ("Hypergeometric2F1", [a, b, c, z]) => hyper::f21(a, b, c, z),
        ("EllipticK", [m]) => misc::elliptic_k(m),
        ("EllipticE", [m]) => misc::elliptic_e(m),
        ("ArithmeticGeometricMean", [a, b]) => misc::agm(a, b),
        ("ProductLog", [z]) => misc::lambert_w(0, z),
        ("ProductLog", [n, z]) => misc::lambert_w(k(n), z),
        ("EllipticTheta", [n, z, q]) => misc::theta(k(n), z, q),
        ("Pi", []) => C::real(pi()),
        ("EulerGamma", []) => C::real(euler_gamma()),
        ("Catalan", []) => C::real(catalan()),
        ("Zeta3", []) => C::real(zeta3()),
        _ => C::unknown(),
    }
}
