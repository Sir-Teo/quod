//! Functions with values in every kind of number: the elementary ones that the kernel does not have yet, and all of
//! `quod_special`. Values of a decimal argument come from here through the kernel, bounds and plots as well.
use crate::special::Special;
use quod_code::{nonzero, standard, Elementary, Func, Numeric};
use quod_expr::Expr;
use quod_num::{c64, constant, ComplexBall, Int, Iv, Rat, RealBall, C64};

type B = RealBall;
type C = ComplexBall;

/// The middle of a box, where it says enough. A part that is far smaller than the other is 0; a value that may be 0 and is
/// not known to be has no machine number.
pub fn middle(z: &C) -> Option<C64> {
    if !z.is_finite() || z.contains_zero() && !z.is_zero() {
        return None;
    }
    let (re, im) = z.to_f64();
    let small = |b: &B, other: f64| b.contains_zero() || b.to_f64().abs() < 1e-17 * other.abs();
    let v = c64(if small(&z.re, im) { 0.0 } else { re }, if small(&z.im, re) { 0.0 } else { im });
    (v.re.is_finite() && v.im.is_finite() && (z.is_zero() || v != c64(0.0, 0.0))).then_some(v)
}
fn point(z: C64) -> C {
    C::new(B::f64(z.re), B::f64(z.im))
}
fn ln1(z: &C) -> C {
    z.add_i(1).ln()
}
fn asin(z: &C) -> C {
    -(&z.mul_im() + &(&C::one() - &z.sqr()).sqrt()).ln().mul_im()
}
fn acosh(z: &C) -> C {
    (z + &(&z.add_i(-1).sqrt() * &z.add_i(1).sqrt())).ln()
}
fn atan(z: &C) -> C {
    let w = z.mul_im();
    (&ln1(&-w.clone()) - &ln1(&w)).mul_im().mul_2k(-1)
}
fn quarter() -> C {
    C::real(constant::pi().mul_2k(-1))
}
fn exps(z: &C) -> (C, C) {
    (z.exp(), (-z.clone()).exp())
}
/// The real branch where there is one, from the complex formula: its imaginary part is 0 there.
fn real(f: fn(&C) -> C, inside: bool, x: &B) -> B {
    if inside { f(&C::real(x.clone())).re } else { B::unknown() }
}
fn within(x: &B, lo: Option<i64>, hi: Option<i64>) -> bool {
    x.bounds().is_some_and(|(a, b)| lo.is_none_or(|l| a >= Rat::from(l)) && hi.is_none_or(|h| b <= Rat::from(h)))
}
/// The real cube root.
fn cbrt(x: &B) -> B {
    let root = |x: &B| (&x.ln() * &B::rat(&Rat::frac(1, 3))).exp();
    match x.bounds() {
        Some((lo, hi)) if lo.is_zero() && hi.is_zero() => x.clone(),
        Some((lo, _)) if !lo.is_neg() && !lo.is_zero() => root(x),
        Some((_, hi)) if hi.is_neg() => -root(&-x.clone()),
        _ => B::unknown(),
    }
}
macro_rules! elementary {
    ($($id:ident $n:literal $real:expr, $iv:expr, $ball:expr, $cball:expr, $slope:literal;)*) => {
        $(pub static $id: Elementary = Elementary::new($n, $real).iv($iv).ball($ball).complex(|z| middle(&($cball as fn(&C) -> C)(&point(z))).unwrap_or(c64(f64::NAN, f64::NAN))).complex_ball($cball).slope($slope, known);)*
        const ELEMENTARY: &[&Elementary] = &[$(&$id),*];
    };
}
elementary! {
    TAN "Tan" f64::tan, |x| x.tan(), |x| { let (s, c) = x.sin_cos(); &s / &c }, |z| { let (s, c) = z.sin_cos(); &s / &c }, "1/Cos[x]^2";
    COT "Cot" |x| x.cos() / x.sin(), |x| x.cos().div(x.sin()), |x| { let (s, c) = x.sin_cos(); &c / &s }, |z| { let (s, c) = z.sin_cos(); &c / &s }, "-1/Sin[x]^2";
    SEC "Sec" |x| 1.0 / x.cos(), |x| x.cos().inv(), |x| x.cos().inv(), |z| z.cos().inv(), "Sin[x]/Cos[x]^2";
    CSC "Csc" |x| 1.0 / x.sin(), |x| x.sin().inv(), |x| x.sin().inv(), |z| z.sin().inv(), "-Cos[x]/Sin[x]^2";
    ARCSIN "ArcSin" f64::asin, |x| x.asin(), |x| real(asin, within(x, Some(-1), Some(1)), x), asin, "1/Sqrt[1-x^2]";
    ARCCOS "ArcCos" f64::acos, |x| x.acos(), |x| real(|z| &quarter() - &asin(z), within(x, Some(-1), Some(1)), x), |z| &quarter() - &asin(z), "-1/Sqrt[1-x^2]";
    ARCTAN "ArcTan" f64::atan, |x| x.atan(), |x| x.atan(), |z| if z.is_real() { C::real(z.re.atan()) } else { atan(z) }, "1/(1+x^2)";
    SINH "Sinh" f64::sinh, |x| x.sinh(), |x| quod_num::sinh_cosh(x).0, |z| { let (a, b) = exps(z); (&a - &b).mul_2k(-1) }, "Cosh[x]";
    COSH "Cosh" f64::cosh, |x| x.cosh(), |x| quod_num::sinh_cosh(x).1, |z| { let (a, b) = exps(z); (&a + &b).mul_2k(-1) }, "Sinh[x]";
    TANH "Tanh" f64::tanh, |x| x.tanh(), |x| { let (s, c) = quod_num::sinh_cosh(x); &s / &c }, |z| { let (a, b) = exps(z); &(&a - &b) / &(&a + &b) }, "1/Cosh[x]^2";
    ARCSINH "ArcSinh" f64::asinh, |x| x.asinh(), |x| (x + &x.sqr().add_i(1).sqrt()).ln(), |z| (z + &z.sqr().add_i(1).sqrt()).ln(), "1/Sqrt[1+x^2]";
    ARCCOSH "ArcCosh" f64::acosh, |x| x.acosh(), |x| real(acosh, within(x, Some(1), None), x), acosh, "1/Sqrt[x^2-1]";
    ARCTANH "ArcTanh" f64::atanh, |x| x.atanh(), |x| (&x.add_i(1) / &(-x.add_i(-1))).ln().mul_2k(-1), |z| (&ln1(z) - &ln1(&-z.clone())).mul_2k(-1), "1/(1-x^2)";
    CBRT "Cbrt" f64::cbrt, |x| Iv::new(x.lo().cbrt().next_down().next_down(), x.hi().cbrt().next_up().next_up()), cbrt, |z| if z.is_real() { C::real(cbrt(&z.re)) } else { C::unknown() }, "1/(3 Cbrt[x]^2)";
}
/// Rounding, parts and comparison: exact where the argument leaves no choice.
pub struct Pieces {
    name: &'static str,
    of: fn(&[f64]) -> f64,
    exact: fn(&[Rat]) -> Option<Rat>,
    iv: fn(&[Iv]) -> Option<Iv>,
    /// Does it only jump, so that two equal values at the ends of a ball are the values in between?
    steps: bool,
}
impl Numeric for Pieces {
    fn name(&self) -> &str {
        self.name
    }
    fn real(&self, x: &[f64]) -> f64 {
        let y = (self.of)(x);
        // The machine formula may round to 0, or to the wrong side of a step.
        match x.iter().map(|x| Rat::from_f64(*x)).collect::<Option<Vec<_>>>().and_then(|x| (self.exact)(&x)) {
            Some(r) if r.is_zero() => 0.0,
            Some(r) => nonzero(r.to_f64()),
            None => if y.is_finite() { f64::NAN } else { y },
        }
    }
    fn ball(&self, x: &[B]) -> Option<B> {
        let ends: Vec<(Rat, Rat)> = x.iter().map(|b| b.bounds()).collect::<Option<_>>()?;
        let lo = (self.exact)(&ends.iter().map(|e| e.0.clone()).collect::<Vec<_>>())?;
        let hi = (self.exact)(&ends.iter().map(|e| e.1.clone()).collect::<Vec<_>>())?;
        (lo == hi && (self.steps || ends.iter().all(|e| e.0 == e.1))).then(|| B::rat(&lo))
    }
    fn iv(&self, x: &[Iv]) -> Option<Iv> {
        (self.iv)(x)
    }
}
fn whole(n: Int) -> Option<Rat> {
    Some(Rat::from(n))
}
/// Half to the even side.
fn round(r: &Rat) -> Int {
    let d = r + &Rat::frac(1, 2);
    let f = d.floor();
    if d.is_int() && !f.is_even() { f - Int::ONE } else { f }
}
fn modulo(x: &Rat, m: &Rat) -> Option<Rat> {
    (!m.is_zero()).then(|| x - &(m * &Rat::from((x / m).floor())))
}
macro_rules! pieces {
    ($($id:ident $n:literal $steps:literal $of:expr, $exact:expr, $iv:expr;)*) => {
        $(pub static $id: Pieces = Pieces { name: $n, of: $of, exact: $exact, iv: $iv, steps: $steps };)*
        const PIECES: &[&Pieces] = &[$(&$id),*];
    };
}
pieces! {
    FLOOR "Floor" true |x| x[0].floor(), |x| whole(x[0].floor()), |x| Some(x[0].floor());
    CEILING "Ceiling" true |x| x[0].ceil(), |x| whole(-(-&x[0]).floor()), |x| Some(x[0].ceil());
    ROUND "Round" true |x| x[0].round(), |x| whole(round(&x[0])), |_| None;
    INTEGER_PART "IntegerPart" true |x| x[0].trunc(), |x| whole(if x[0].is_neg() { -(-&x[0]).floor() } else { x[0].floor() }), |_| None;
    FRACTIONAL_PART "FractionalPart" false |x| x[0].fract(), |x| Some(if x[0].is_neg() { &x[0] + &Rat::from((-&x[0]).floor()) } else { &x[0] - &Rat::from(x[0].floor()) }), |_| None;
    SIGN "Sign" true |x| if x[0] == 0.0 { 0.0 } else { x[0].signum() }, |x| Some(Rat::from(if x[0].is_zero() { 0 } else if x[0].is_neg() { -1 } else { 1 })), |x| Some(x[0].sign());
    MOD "Mod" false |x| x[0].rem_euclid(x[1]), |x| if x.len() == 2 { modulo(&x[0], &x[1]) } else { None }, |_| None;
    MAX "Max" false |x| x.iter().copied().fold(f64::NEG_INFINITY, f64::max), |x| x.iter().max().cloned(), |x| x.iter().copied().reduce(|a, b| a.max(b));
    MIN "Min" false |x| x.iter().copied().fold(f64::INFINITY, f64::min), |x| x.iter().min().cloned(), |x| x.iter().copied().reduce(|a, b| a.min(b));
}
/// The numeric function of this name, from this crate.
pub fn find(name: &str) -> Option<&'static dyn Numeric> {
    let own = ELEMENTARY.iter().map(|f| *f as &dyn Numeric).chain(PIECES.iter().map(|f| *f as &dyn Numeric));
    own.chain(crate::special::ALL.iter().map(|f| *f as &dyn Numeric)).find(|f| f.name() == name)
}
/// For the derivatives of these functions.
pub fn known(h: &Expr, n: usize) -> Option<Func> {
    standard(h, n).or_else(|| find(h.as_sym()?.name()).filter(|f| Special::arity(f.name()).is_none_or(|a| a.contains(&n))).map(Func::Known))
}
