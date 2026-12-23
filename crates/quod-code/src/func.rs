//! Numeric functions: what they are, and the few that programs cannot do without.
use crate::scalar::polar;
use crate::{compile, nonzero, Shared};
use quod_expr::{sym, Expr};
use quod_num::{c64, constant, ComplexBall, Iv, Rat, RealBall, C64};
use std::sync::{Arc, OnceLock};

/// A numeric function of any number of arguments, in each kind of number its author can do it in.
///
/// A trait and not a struct of functions, so that a kind of number added later gets a default and breaks nobody, and so
/// that a function made while Quod runs (an interpolation, the solution of a differential equation) can be one too.
pub trait Numeric: Send + Sync {
    fn name(&self) -> &str;
    /// Anything that is not finite means: no real value here. 0.0 means that the true value for exactly these arguments is
    /// 0; a value too small for a machine number is NaN ([`crate::nonzero`] does that). Whoever computes with the result
    /// has no other way to know: `1/f[x]` would become infinite and `f[x] == 0` true.
    fn real(&self, x: &[f64]) -> f64;
    /// Bounds that contain the value. `None`: cannot do it. Never an estimate.
    fn ball(&self, _: &[RealBall]) -> Option<RealBall> {
        None
    }
    fn iv(&self, _: &[Iv]) -> Option<Iv> {
        None
    }
    /// The principal value. No bounds. For 0 the same holds as in `real`.
    fn complex(&self, _: &[C64]) -> Option<C64> {
        None
    }
    fn complex_ball(&self, _: &[ComplexBall]) -> Option<ComplexBall> {
        None
    }
    /// The derivative in argument `k`, as a program in all the arguments.
    fn partial(&self, _k: usize) -> Option<Shared> {
        None
    }
    /// The same for a call with `n` arguments, where a function takes more or fewer.
    fn partial_of(&self, k: usize, _n: usize) -> Option<Shared> {
        self.partial(k)
    }
}
/// A function in a program.
#[derive(Clone)]
pub enum Func {
    Known(&'static dyn Numeric),
    Made(Arc<dyn Numeric>),
}
impl std::ops::Deref for Func {
    type Target = dyn Numeric;
    fn deref(&self) -> &(dyn Numeric + 'static) {
        match self {
            Func::Known(f) => *f,
            Func::Made(f) => &**f,
        }
    }
}
impl std::fmt::Debug for Func {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.name())
    }
}
/// Finds the function for a head and a number of arguments.
pub type Known<'a> = &'a dyn Fn(&Expr, usize) -> Option<Func>;

/// A function of one variable put together from plain functions. Where `real` underflows it has no value, and where `real`
/// is 0 only if `ball` says so too.
///
/// ```
/// use quod_code::{standard, Elementary};
/// static ARCTAN: Elementary = Elementary::new("ArcTan", f64::atan).iv(|x| x.atan()).ball(|x| x.atan()).slope("1/(1+x^2)", standard);
/// ```
pub struct Elementary {
    name: &'static str,
    real: fn(f64) -> f64,
    iv: Option<fn(Iv) -> Iv>,
    ball: Option<fn(&RealBall) -> RealBall>,
    complex: Option<fn(C64) -> C64>,
    complex_ball: Option<fn(&ComplexBall) -> ComplexBall>,
    slope: &'static str,
    known: fn(&Expr, usize) -> Option<Func>,
    made: OnceLock<Option<Shared>>,
}
impl Elementary {
    pub const fn new(name: &'static str, real: fn(f64) -> f64) -> Elementary {
        Elementary { name, real, iv: None, ball: None, complex: None, complex_ball: None, slope: "", known: |_, _| None, made: OnceLock::new() }
    }
    pub const fn iv(mut self, f: fn(Iv) -> Iv) -> Self {
        self.iv = Some(f);
        self
    }
    pub const fn ball(mut self, f: fn(&RealBall) -> RealBall) -> Self {
        self.ball = Some(f);
        self
    }
    pub const fn complex(mut self, f: fn(C64) -> C64) -> Self {
        self.complex = Some(f);
        self
    }
    pub const fn complex_ball(mut self, f: fn(&ComplexBall) -> ComplexBall) -> Self {
        self.complex_ball = Some(f);
        self
    }
    /// The derivative as a formula in `x`, with the functions that `known` finds.
    pub const fn slope(mut self, formula: &'static str, known: fn(&Expr, usize) -> Option<Func>) -> Self {
        self.slope = formula;
        self.known = known;
        self
    }
}
impl Numeric for Elementary {
    fn name(&self) -> &str {
        self.name
    }
    fn real(&self, x: &[f64]) -> f64 {
        let y = (self.real)(x[0]);
        // The function was made for all numbers and may not think of the small ones, so 0 is confirmed.
        if y != 0.0 { nonzero(y) } else if self.ball(&[RealBall::f64(x[0])]).is_some_and(|b| b.is_zero()) { 0.0 } else { f64::NAN }
    }
    fn ball(&self, x: &[RealBall]) -> Option<RealBall> {
        self.ball.map(|f| f(&x[0]))
    }
    fn iv(&self, x: &[Iv]) -> Option<Iv> {
        self.iv.map(|f| f(x[0]))
    }
    fn complex(&self, x: &[C64]) -> Option<C64> {
        self.complex.map(|f| f(x[0]))
    }
    fn complex_ball(&self, x: &[ComplexBall]) -> Option<ComplexBall> {
        self.complex_ball.map(|f| f(&x[0]))
    }
    fn partial(&self, _: usize) -> Option<Shared> {
        self.made.get_or_init(|| compile(&[quod_expr::parse(self.slope).ok()?], &[Expr::sym("x")], &self.known).ok().map(Arc::new)).clone()
    }
}
/// A number with a name.
struct Constant(&'static str, f64, fn() -> RealBall);
impl Numeric for Constant {
    fn name(&self) -> &str {
        self.0
    }
    fn real(&self, _: &[f64]) -> f64 {
        self.1
    }
    fn ball(&self, _: &[RealBall]) -> Option<RealBall> {
        Some((self.2)())
    }
    fn iv(&self, _: &[Iv]) -> Option<Iv> {
        // The machine number is the nearest one, or its neighbour.
        Some(Iv::new(self.1.next_down(), self.1.next_up()))
    }
    fn complex(&self, _: &[C64]) -> Option<C64> {
        Some(self.1.into())
    }
    fn complex_ball(&self, x: &[ComplexBall]) -> Option<ComplexBall> {
        debug_assert!(x.is_empty());
        Some((self.2)().into())
    }
}
struct Imaginary;
impl Numeric for Imaginary {
    fn name(&self) -> &str {
        "I"
    }
    fn real(&self, _: &[f64]) -> f64 {
        f64::NAN
    }
    fn complex(&self, _: &[C64]) -> Option<C64> {
        Some(c64(0.0, 1.0))
    }
    fn complex_ball(&self, _: &[ComplexBall]) -> Option<ComplexBall> {
        Some(ComplexBall::i())
    }
}
static PI: Constant = Constant("Pi", std::f64::consts::PI, constant::pi);
static E: Constant = Constant("E", std::f64::consts::E, || RealBall::one().exp());
static GAMMA: Constant = Constant("EulerGamma", 0.577_215_664_901_532_9, constant::euler_gamma);
static CATALAN: Constant = Constant("Catalan", 0.915_965_594_177_219, constant::catalan);
static GOLDEN: Constant = Constant("GoldenRatio", 1.618_033_988_749_895, || RealBall::from(5).sqrt().add_i(1).mul_2k(-1));
static DEGREE: Constant = Constant("Degree", std::f64::consts::PI / 180.0, || constant::pi().div_i(180));
pub static EXP: Elementary = Elementary::new("Exp", f64::exp).iv(|x| x.exp()).ball(|x| x.exp()).complex(|z| polar(z.re.exp(), z.im)).complex_ball(|z| z.exp()).slope("Exp[x]", standard);
/// The principal logarithm.
pub static LOG: Elementary = Elementary::new("Log", f64::ln).iv(|x| x.ln()).ball(|x| x.ln()).complex(ln).complex_ball(|z| z.ln()).slope("1/x", standard);
pub static SIN: Elementary = Elementary::new("Sin", f64::sin).iv(|x| x.sin()).ball(|x| x.sin()).complex(|z| c64(z.re.sin() * z.im.cosh(), z.re.cos() * z.im.sinh())).complex_ball(|z| z.sin()).slope("Cos[x]", standard);
pub static COS: Elementary = Elementary::new("Cos", f64::cos).iv(|x| x.cos()).ball(|x| x.cos()).complex(|z| c64(z.re.cos() * z.im.cosh(), -z.re.sin() * z.im.sinh())).complex_ball(|z| z.cos()).slope("-Sin[x]", standard);
pub(crate) fn ln(z: C64) -> C64 {
    c64(z.re.hypot(z.im).ln(), z.im.atan2(z.re))
}
/// The constants and functions of this crate.
pub fn standard(h: &Expr, n: usize) -> Option<Func> {
    let f: &'static dyn Numeric = match (h.as_sym()?, n) {
        (sym::EXP, 1) => &EXP,
        (sym::LOG, 1) => &LOG,
        (sym::SIN, 1) => &SIN,
        (sym::COS, 1) => &COS,
        (s, 0) => return constant_of(s),
        _ => return None,
    };
    Some(Func::Known(f))
}
pub(crate) fn constant_of(s: quod_expr::Sym) -> Option<Func> {
    Some(Func::Known(match s {
        sym::PI => &PI,
        sym::E => &E,
        sym::EULER_GAMMA => &GAMMA,
        sym::CATALAN => &CATALAN,
        sym::GOLDEN_RATIO => &GOLDEN,
        sym::DEGREE => &DEGREE,
        sym::I => &Imaginary,
        _ => return None,
    }))
}
/// 1/2 and nothing else.
pub(crate) fn is_half(o: &RealBall) -> bool {
    o.is_exact() && o.mid_rat() == Some(Rat::new(1.into(), 2.into()))
}
