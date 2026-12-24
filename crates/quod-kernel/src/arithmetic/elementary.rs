//! Trigonometric and hyperbolic functions, their inverses, and logarithms: numbers of every kind, and exact values.
use super::arith::{plus, power, split, times};
use super::digits::{self, Constant};
use super::number::C;
use super::numeric;
use crate::registry::Out;
use crate::{Cx, Stop};
use quod_code::{Elementary, Numeric, Shared};
use quod_expr::{flag, sym, Expr, Sym};
use quod_num::{ComplexBall, Int, Iv, Rat, RealBall};
use std::sync::{Arc, OnceLock};

type R = Result<Out, Stop>;
type RB = RealBall;
type CB = ComplexBall;

// ---------- numbers ----------
fn one() -> RB {
    RB::from(1)
}
fn hyp(x: &RB) -> (RB, RB) {
    let (s, c) = CB::new(RB::zero(), x.clone()).sin_cos();
    (s.im, c.re)
}
/// 1 - x^2, where it is not certainly negative.
fn rest(x: &RB) -> Option<RB> {
    let y = &one() - &x.sqr();
    (!y.is_neg()).then(|| y.sqrt_nonneg())
}
fn asin(x: &RB) -> RB {
    rest(x).map_or_else(RB::unknown, |y| RB::atan2(x, &y))
}
fn acos(x: &RB) -> RB {
    rest(x).map_or_else(RB::unknown, |y| RB::atan2(&y, x))
}
fn asinh(x: &RB) -> RB {
    let v = (&x.abs() + &x.sqr().add_i(1).sqrt()).ln();
    if x.is_neg() { -v } else if x.sign().is_some() { v } else { (x + &x.sqr().add_i(1).sqrt()).ln() }
}
fn acosh(x: &RB) -> RB {
    let y = x.sqr().add_i(-1);
    if y.is_neg() || x.is_neg() { RB::unknown() } else { (x + &y.sqrt_nonneg()).ln() }
}
fn atanh(x: &RB) -> RB {
    let (a, b) = (x.add_i(1), &one() - x);
    if a.is_pos() && b.is_pos() { (&a / &b).ln().mul_2k(-1) } else { RB::unknown() }
}
/// On the real axis inside the domain by the real function, which keeps real values real; else by logarithms.
fn mostly(z: &CB, real: fn(&RB) -> RB, other: fn(&CB) -> CB) -> CB {
    if z.is_real() {
        let r = real(&z.re);
        if r.is_finite() {
            return r.into();
        }
    }
    other(z)
}
fn casin(z: &CB) -> CB {
    // -I Log[I z + Sqrt[1 - z^2]]
    mostly(z, asin, |z| -(&z.mul_im() + &(&CB::one() - &z.sqr()).sqrt()).ln().mul_im())
}
fn cacos(z: &CB) -> CB {
    mostly(z, acos, |z| &CB::real(quod_num::constant::pi().mul_2k(-1)) - &casin(z))
}
fn catan(z: &CB) -> CB {
    // I/2 (Log[1 - I z] - Log[1 + I z])
    mostly(z, |x| x.atan(), |z| {
        let w = z.mul_im();
        (&(&CB::one() - &w).ln() - &(&CB::one() + &w).ln()).mul_im().mul_2k(-1)
    })
}
fn casinh(z: &CB) -> CB {
    mostly(z, asinh, |z| (z + &z.sqr().add_i(1).sqrt()).ln())
}
fn cacosh(z: &CB) -> CB {
    mostly(z, acosh, |z| (z + &(&z.add_i(1).sqrt() * &z.add_i(-1).sqrt())).ln())
}
fn catanh(z: &CB) -> CB {
    mostly(z, atanh, |z| (&z.add_i(1).ln() - &(&CB::one() - z).ln()).mul_2k(-1))
}
fn chyp(z: &CB) -> (CB, CB) {
    if z.is_real() {
        let (s, c) = hyp(&z.re);
        return (s.into(), c.into());
    }
    let (s, c) = z.mul_im().sin_cos();
    (-s.mul_im(), c)
}
fn half_turn(x: f64) -> f64 {
    if x == 0.0 { std::f64::consts::FRAC_PI_2 } else { (1.0 / x).atan() }
}
macro_rules! functions {
    ($($id:ident $name:literal $real:expr, $ball:expr, $complex:expr, $slope:literal $(, $iv:expr)?;)*) => {
        $(pub(super) static $id: Elementary = Elementary::new($name, $real).ball($ball).complex_ball($complex).slope($slope, numeric)$(.iv($iv))?;)*
    };
}
functions! {
    TAN "Tan" f64::tan, |x| { let (s, c) = x.sin_cos(); &s / &c }, |z| { let (s, c) = z.sin_cos(); &s / &c }, "Sec[x]^2", |x| x.tan();
    COT "Cot" |x| 1.0 / x.tan(), |x| { let (s, c) = x.sin_cos(); &c / &s }, |z| { let (s, c) = z.sin_cos(); &c / &s }, "-Csc[x]^2", |x| x.cos().div(x.sin());
    SEC "Sec" |x| 1.0 / x.cos(), |x| x.cos().inv(), |z| z.cos().inv(), "Sec[x] Tan[x]", |x| x.cos().inv();
    CSC "Csc" |x| 1.0 / x.sin(), |x| x.sin().inv(), |z| z.sin().inv(), "-Csc[x] Cot[x]", |x| x.sin().inv();
    ARCSIN "ArcSin" f64::asin, asin, casin, "1/Sqrt[1-x^2]", |x| x.asin();
    ARCCOS "ArcCos" f64::acos, acos, cacos, "-1/Sqrt[1-x^2]", |x| x.acos();
    ARCTAN "ArcTan" f64::atan, |x| x.atan(), catan, "1/(1+x^2)", |x| x.atan();
    ARCCOT "ArcCot" half_turn, |x| if x.is_zero() { quod_num::constant::pi().mul_2k(-1) } else { x.inv().atan() }, |z| if z.is_zero() { quod_num::constant::pi().mul_2k(-1).into() } else { catan(&z.inv()) }, "-1/(1+x^2)";
    ARCSEC "ArcSec" |x| (1.0 / x).acos(), |x| acos(&x.inv()), |z| cacos(&z.inv()), "1/(x^2 Sqrt[1-1/x^2])", |x| x.inv().acos();
    ARCCSC "ArcCsc" |x| (1.0 / x).asin(), |x| asin(&x.inv()), |z| casin(&z.inv()), "-1/(x^2 Sqrt[1-1/x^2])", |x| x.inv().asin();
    SINH "Sinh" f64::sinh, |x| hyp(x).0, |z| chyp(z).0, "Cosh[x]", |x| x.sinh();
    COSH "Cosh" f64::cosh, |x| hyp(x).1, |z| chyp(z).1, "Sinh[x]", |x| x.cosh();
    TANH "Tanh" f64::tanh, |x| { let (s, c) = hyp(x); &s / &c }, |z| { let (s, c) = chyp(z); &s / &c }, "Sech[x]^2", |x| x.tanh();
    COTH "Coth" |x| 1.0 / x.tanh(), |x| { let (s, c) = hyp(x); &c / &s }, |z| { let (s, c) = chyp(z); &c / &s }, "-Csch[x]^2", |x| x.tanh().inv();
    SECH "Sech" |x| 1.0 / x.cosh(), |x| hyp(x).1.inv(), |z| chyp(z).1.inv(), "-Sech[x] Tanh[x]", |x| x.cosh().inv();
    CSCH "Csch" |x| 1.0 / x.sinh(), |x| hyp(x).0.inv(), |z| chyp(z).0.inv(), "-Csch[x] Coth[x]", |x| x.sinh().inv();
    ARCSINH "ArcSinh" f64::asinh, asinh, casinh, "1/Sqrt[1+x^2]", |x| x.asinh();
    ARCCOSH "ArcCosh" f64::acosh, acosh, cacosh, "1/(Sqrt[x-1] Sqrt[x+1])", |x| x.acosh();
    ARCTANH "ArcTanh" f64::atanh, atanh, catanh, "1/(1-x^2)", |x| x.atanh();
    ARCCOTH "ArcCoth" |x| (1.0 / x).atanh(), |x| atanh(&x.inv()), |z| catanh(&z.inv()), "1/(1-x^2)", |x| x.inv().atanh();
    ARCSECH "ArcSech" |x| (1.0 / x).acosh(), |x| acosh(&x.inv()), |z| cacosh(&z.inv()), "-1/(x^2 Sqrt[1/x-1] Sqrt[1/x+1])", |x| x.inv().acosh();
    ARCCSCH "ArcCsch" |x| (1.0 / x).asinh(), |x| asinh(&x.inv()), |z| casinh(&z.inv()), "-1/(x^2 Sqrt[1+1/x^2])", |x| x.inv().asinh();
}
/// A slope in the first or second of two arguments, x and y.
fn slope(made: &OnceLock<Option<Shared>>, f: &str) -> Option<Shared> {
    made.get_or_init(|| quod_code::compile(&[quod_expr::parse(f).ok()?], &[Expr::sym("x"), Expr::sym("y")], &numeric).ok().map(Arc::new)).clone()
}
/// `ArcTan[x]`, and `ArcTan[x, y]`, the angle of the point (x, y).
pub(super) struct Angle;
impl Numeric for Angle {
    fn name(&self) -> &str {
        "ArcTan"
    }
    fn real(&self, x: &[f64]) -> f64 {
        match x {
            [x, y] if *x == 0.0 && *y == 0.0 => f64::NAN,
            // -0. would be the other side of the cut.
            [x, y] => quod_code::nonzero((y + 0.0).atan2(*x + 0.0)),
            _ => ARCTAN.real(x),
        }
    }
    fn ball(&self, x: &[RB]) -> Option<RB> {
        if let [x, y] = x { (!(x.contains_zero() && y.contains_zero())).then(|| RB::atan2(y, x)) } else { Numeric::ball(&ARCTAN, x) }
    }
    fn iv(&self, x: &[Iv]) -> Option<Iv> {
        if x.len() == 1 { Numeric::iv(&ARCTAN, x) } else { None }
    }
    fn complex_ball(&self, x: &[CB]) -> Option<CB> {
        match x {
            [x, y] if x.is_real() && y.is_real() => self.ball(&[x.re.clone(), y.re.clone()]).map(CB::from),
            [x, y] => {
                // -I Log[(x + I y)/Sqrt[x^2 + y^2]]
                let r = (&x.sqr() + &y.sqr()).sqrt();
                (!r.contains_zero()).then(|| -(&(x + &y.mul_im()) / &r).ln().mul_im())
            }
            _ => Numeric::complex_ball(&ARCTAN, x),
        }
    }
    fn partial_of(&self, k: usize, n: usize) -> Option<Shared> {
        static MADE: [OnceLock<Option<Shared>>; 2] = [const { OnceLock::new() }; 2];
        if n == 1 { ARCTAN.partial(0) } else { slope(&MADE[k], ["-y/(x^2+y^2)", "x/(x^2+y^2)"][k]) }
    }
}
pub(super) static ANGLE: Angle = Angle;
/// `Log[x]`, and `Log[b, x]`, which the evaluator writes as a quotient.
pub(super) struct Logarithm;
impl Logarithm {
    fn both<T>(x: &[T], one: impl Fn(&T) -> Option<T>, div: impl Fn(T, T) -> Option<T>) -> Option<T> {
        if let [b, x] = x { div(one(x)?, one(b)?) } else { one(&x[0]) }
    }
}
impl Numeric for Logarithm {
    fn name(&self) -> &str {
        "Log"
    }
    fn real(&self, x: &[f64]) -> f64 {
        Logarithm::both(x, |x| Some(quod_code::LOG.real(&[*x])), |a, b| Some(if b.is_finite() { a / b } else { f64::NAN })).unwrap()
    }
    fn ball(&self, x: &[RB]) -> Option<RB> {
        Logarithm::both(x, |x| Some(x.ln()), |a, b| (!b.contains_zero()).then(|| &a / &b))
    }
    fn iv(&self, x: &[Iv]) -> Option<Iv> {
        Logarithm::both(x, |x| Some(x.ln()), |a, b| Some(a.div(b)))
    }
    fn complex(&self, x: &[quod_num::C64]) -> Option<quod_num::C64> {
        Logarithm::both(x, |x| Numeric::complex(&quod_code::LOG, &[*x]), |a, b| Some(a / b))
    }
    fn complex_ball(&self, x: &[CB]) -> Option<CB> {
        Logarithm::both(x, |x| Some(x.ln()), |a, b| (!b.contains_zero()).then(|| &a / &b))
    }
    fn partial_of(&self, k: usize, n: usize) -> Option<Shared> {
        static MADE: [OnceLock<Option<Shared>>; 2] = [const { OnceLock::new() }; 2];
        if n == 1 { quod_code::LOG.partial(0) } else { slope(&MADE[k], ["-Log[y]/(x*Log[x]^2)", "1/(y*Log[x])"][k]) }
    }
}
pub(super) static LOGARITHM: Logarithm = Logarithm;

// ---------- values ----------
pub(super) fn call(h: &str, x: Expr) -> Expr {
    Expr::fn1(Sym::new(h), x)
}
/// The value for an argument that is a number of limited precision, where the function has no real machine value.
pub(super) fn number(cx: &mut Cx, h: Sym, a: &[Expr], f: &dyn Numeric) -> Result<Option<Expr>, Stop> {
    if !a.iter().any(|x| x.flags() & flag::INEXACT != 0) || !a.iter().all(|x| C::of(x).is_some()) {
        return Ok(None);
    }
    if let Some(x) = a.iter().map(|x| x.as_real().or_else(|| x.as_rat().map(|r| r.to_f64()))).collect::<Option<Vec<f64>>>() {
        // The kernel does this faster. A value that is not finite may be a complex one, or too large.
        if f.real(&x).is_finite() {
            return Ok(None);
        }
    }
    Ok(digits::inexact(cx, &Expr::of(h, a.to_vec()))?.map(|c| c.expr()))
}
fn rat(a: i64, b: i64) -> Expr {
    Expr::frac(a, b)
}
fn root(a: i64) -> Expr {
    Expr::fn2(sym::POWER, a.into(), rat(1, 2))
}
/// `(a + b Sqrt[c])/d`, or the square root of it.
fn surd(cx: &mut Cx, a: i64, b: i64, c: i64, d: i64, rooted: bool) -> Result<Expr, Stop> {
    let r = power(cx, &c.into(), &rat(1, 2))?.unwrap_or_else(|| root(c));
    let t = times(cx, &[b.into(), r])?;
    let s = plus(cx, &[a.into(), t])?;
    let s = if rooted { power(cx, &s, &rat(1, 2))?.unwrap_or_else(|| Expr::fn2(sym::POWER, s, rat(1, 2))) } else { s };
    let v = times(cx, &[rat(1, d), s])?;
    // Two terms are written with the denominator in each.
    if d != 1 && !rooted {
        if let [k, p] = v.args() {
            if let Some(t) = p.args_if(sym::PLUS) {
                let t = t.iter().map(|x| times(cx, &[k.clone(), x.clone()])).collect::<Result<Vec<_>, _>>()?;
                return plus(cx, &t);
            }
        }
    }
    Ok(v)
}
/// Exact values at `r Pi` for `0 <= r <= 1/4`.
fn table(cx: &mut Cx, h: Sym, r: &Rat) -> Result<Option<Expr>, Stop> {
    let k = &(r * &Rat::from(60));
    let Some(k) = k.to_i64().filter(|_| k.is_int()) else { return Ok(None) };
    let infinite = || Expr::symbol(sym::COMPLEX_INFINITY);
    let mut v = |a, b, c, d, rooted| surd(cx, a, b, c, d, rooted).map(Some);
    match (h.name(), k) {
        ("Sin" | "Tan", 0) => v(0, 0, 2, 1, false),
        ("Cos" | "Sec", 0) => v(1, 0, 2, 1, false),
        ("Cot" | "Csc", 0) => Ok(Some(infinite())),
        ("Sin", 5) => {
            let v = [times(cx, &[rat(1, 4), root(6)])?, times(cx, &[rat(-1, 4), root(2)])?];
            plus(cx, &v).map(Some)
        }
        ("Cos", 5) => {
            let v = [times(cx, &[rat(1, 4), root(6)])?, times(cx, &[rat(1, 4), root(2)])?];
            plus(cx, &v).map(Some)
        }
        ("Tan", 5) => v(2, -1, 3, 1, false),
        ("Cot", 5) => v(2, 1, 3, 1, false),
        ("Sec", 5) => plus(cx, &[root(6), Expr::fn2(sym::TIMES, (-1).into(), root(2))]).map(Some),
        ("Csc", 5) => plus(cx, &[root(6), root(2)]).map(Some),
        ("Sin", 6) => v(-1, 1, 5, 4, false),
        ("Cos", 6) => v(10, 2, 5, 4, true),
        ("Tan", 6) => v(25, -10, 5, 5, true),
        ("Cot", 6) => v(5, 2, 5, 1, true),
        ("Sec", 6) => v(50, -10, 5, 5, true),
        ("Csc", 6) => v(1, 1, 5, 1, false),
        ("Sin", 10) => v(1, 0, 2, 2, false),
        ("Cos", 10) => v(0, 1, 3, 2, false),
        ("Tan", 10) => v(0, 1, 3, 3, false),
        ("Cot", 10) => v(0, 1, 3, 1, false),
        ("Sec", 10) => v(0, 2, 3, 3, false),
        ("Csc", 10) => v(2, 0, 2, 1, false),
        ("Sin", 12) => v(10, -2, 5, 4, true),
        ("Cos", 12) => v(1, 1, 5, 4, false),
        ("Tan", 12) => v(5, -2, 5, 1, true),
        ("Cot", 12) => v(25, 10, 5, 5, true),
        ("Sec", 12) => v(-1, 1, 5, 1, false),
        ("Csc", 12) => v(50, 10, 5, 5, true),
        ("Sin" | "Cos", 15) => v(0, 1, 2, 2, false),
        ("Tan" | "Cot", 15) => v(1, 0, 2, 1, false),
        ("Sec" | "Csc", 15) => v(0, 1, 2, 1, false),
        _ => Ok(None),
    }
}
const CO: [(&str, &str); 6] = [("Sin", "Cos"), ("Cos", "Sin"), ("Tan", "Cot"), ("Cot", "Tan"), ("Sec", "Csc"), ("Csc", "Sec")];
fn co(h: Sym) -> Sym {
    Sym::new(CO.iter().find(|c| c.0 == h.name()).unwrap().1)
}
fn is_cosine(h: Sym) -> bool {
    matches!(h.name(), "Cos" | "Sec")
}
/// `h[r Pi]`: brought to an angle from 0 to 45 degrees.
fn at_pi(cx: &mut Cx, h: Sym, r: &Rat) -> Result<Expr, Stop> {
    let period = Rat::from(if matches!(h.name(), "Tan" | "Cot") { 1 } else { 2 });
    let half = Rat::frac(1, 2);
    let mut r = r - &(&Rat::from((r / &period).floor()) * &period);
    let mut minus = false;
    if period == Rat::from(1) {
        if r > half {
            (r, minus) = (Rat::from(1) - r, true);
        }
    } else if is_cosine(h) {
        if r > Rat::from(1) {
            r = Rat::from(2) - r;
        }
        if r > half {
            (r, minus) = (Rat::from(1) - r, true);
        }
    } else {
        if r >= Rat::from(1) {
            (r, minus) = (r - Rat::from(1), true);
        }
        if r > half {
            r = Rat::from(1) - r;
        }
    }
    let (h, r) = if r > Rat::frac(1, 4) { (co(h), half - r) } else { (h, r) };
    let v = match table(cx, h, &r)? {
        Some(v) => v,
        None => {
            let x = times(cx, &[Expr::rat(r), Expr::symbol(sym::PI)])?;
            Expr::fn1(h, x)
        }
    };
    if minus { times(cx, &[Expr::from(-1), v]) } else { Ok(v) }
}
/// `r` if `e` is `r Pi`.
pub(super) fn turns(e: &Expr) -> Option<Rat> {
    let (k, r) = split(e);
    if k.is_zero() { Some(Rat::zero()) } else if r.is(sym::PI) { k.as_rat().cloned() } else { None }
}
/// Does the first term that is no number have a minus sign? Of `u` and `-u` one does.
pub(super) fn looks_negative(e: &Expr) -> bool {
    let e = e.args_if(sym::PLUS).map_or(e, |a| a.iter().find(|t| C::of(t).is_none()).unwrap_or(&a[0]));
    let c = split(e).0;
    c.re.is_neg() || c.re.is_zero() && c.im.is_neg()
}
/// `y` if `e` is `I y`, for an exact `I`.
fn imaginary(cx: &mut Cx, e: &Expr) -> Result<Option<Expr>, Stop> {
    let (k, r) = split(e);
    if !k.re.is(0) || k.is_real() {
        return Ok(None);
    }
    times(cx, &[k.im.expr(), r]).map(Some)
}
fn minus(cx: &mut Cx, v: Expr) -> Result<Out, Stop> {
    Ok(Out::Eval(times(cx, &[Expr::from(-1), v])?))
}
fn square(cx: &mut Cx, u: &Expr) -> Result<Expr, Stop> {
    Ok(power(cx, u, &2.into())?.unwrap_or_else(|| Expr::fn2(sym::POWER, u.clone(), 2.into())))
}
/// Sine and cosine of an inverse function, right for all complex values: Cos[ArcSin[u]] = Sqrt[1 - u^2].
fn undone(cx: &mut Cx, x: &Expr) -> Result<Option<(Expr, Expr)>, Stop> {
    let [u] = x.args() else { return Ok(None) };
    let neg = |cx: &mut Cx, e: Expr| times(cx, &[Expr::from(-1), e]);
    let sqrt = |e: Expr| Expr::fn2(sym::POWER, e, rat(1, 2));
    let inv = |e: Expr| Expr::fn2(sym::POWER, e, Expr::from(-1));
    Ok(Some(match x.head_sym().map_or("", |s| s.name()) {
        h @ ("ArcSin" | "ArcCos" | "ArcCsc" | "ArcSec") => {
            let u = if matches!(h, "ArcCsc" | "ArcSec") { power(cx, u, &(-1).into())?.unwrap_or_else(|| inv(u.clone())) } else { u.clone() };
            let q = square(cx, &u)?;
            let q = neg(cx, q)?;
            let other = sqrt(plus(cx, &[Expr::from(1), q])?);
            if matches!(h, "ArcSin" | "ArcCsc") { (u, other) } else { (other, u) }
        }
        "ArcTan" => {
            let q = square(cx, u)?;
            let c = Expr::fn2(sym::POWER, plus(cx, &[Expr::from(1), q])?, rat(-1, 2));
            (Expr::fn2(sym::TIMES, u.clone(), c.clone()), c)
        }
        _ => return Ok(None),
    }))
}
/// Sin, Cos, Tan, Cot, Sec and Csc.
pub(super) fn circular(cx: &mut Cx, h: Sym, a: &[Expr], f: &dyn Numeric) -> R {
    let x = &a[0];
    if let Some(v) = number(cx, h, a, f)? {
        return Ok(Out::Done(v));
    }
    if a[0].as_real().is_some() {
        return Ok(Out::Same);
    }
    if x.is(sym::INDETERMINATE) {
        return Ok(Out::Done(x.clone()));
    }
    if x.flags() & flag::INFINITE != 0 {
        return Ok(Out::Same);
    }
    if let Some(r) = turns(x) {
        let v = at_pi(cx, h, &r)?;
        return Ok(if v.args().first() == Some(x) && v.head().is(h) { Out::Same } else { Out::Done(v) });
    }
    if looks_negative(x) {
        let v = Expr::fn1(h, times(cx, &[Expr::from(-1), x.clone()])?);
        return if is_cosine(h) { Ok(Out::Eval(v)) } else { minus(cx, v) };
    }
    if let Some(y) = imaginary(cx, x)? {
        // Sin[I y] = I Sinh[y]
        let (g, k) = match h.name() {
            "Sin" => ("Sinh", 1),
            "Cos" => ("Cosh", 0),
            "Tan" => ("Tanh", 1),
            "Cot" => ("Coth", -1),
            "Sec" => ("Sech", 0),
            _ => ("Csch", -1),
        };
        return turned(cx, k, call(g, y));
    }
    if let Some(v) = x.args_if(sym::PLUS) {
        for (k, t) in v.iter().enumerate() {
            let Some(r) = turns(t).map(|r| r * Rat::from(2)).filter(|r| r.is_int() && !r.is_zero()) else { continue };
            let n = r.num().div_floor(&Int::from(4)).1.to_i64().unwrap();
            let u = v.iter().enumerate().filter(|x| x.0 != k).map(|x| x.1.clone()).collect::<Vec<_>>();
            let u = plus(cx, &u)?;
            // Two quarters change the sign, except of Tan and Cot; one makes the other function of it.
            let g = if n % 2 == 1 { co(h) } else { h };
            let neg = match (h.name(), n) {
                ("Tan" | "Cot", 1 | 3) => true,
                ("Tan" | "Cot", _) => false,
                ("Sin" | "Csc", n) => n >= 2,
                (_, n) => n == 1 || n == 2,
            };
            let v = Expr::fn1(g, u);
            return if neg { minus(cx, v) } else { Ok(Out::Eval(v)) };
        }
    }
    // Whole multiples of Pi, where the factor is a name.
    let v = x.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(x));
    for (k, t) in v.iter().enumerate() {
        let Some(f) = t.args_if(sym::TIMES).filter(|f| f.iter().any(|x| x.is(sym::PI))) else { continue };
        let n: Vec<Expr> = f.iter().filter(|x| !x.is(sym::PI)).cloned().collect();
        let n = times(cx, &n)?;
        if cx.decide(&Expr::fn2(sym::ELEMENT, n.clone(), Expr::symbol(sym::INTEGERS))) != Some(true) {
            continue;
        }
        let u = v.iter().enumerate().filter(|x| x.0 != k).map(|x| x.1.clone()).collect::<Vec<_>>();
        let u = plus(cx, &u)?;
        let v = Expr::fn1(h, u);
        return Ok(Out::Eval(if matches!(h.name(), "Tan" | "Cot") { v } else { Expr::fn2(sym::TIMES, Expr::fn2(sym::POWER, (-1).into(), n), v) }));
    }
    if h.name() == "Cot" && x.head_sym().is_some_and(|s| s.name() == "ArcCot") || h.name() == "Tan" && x.args_if(sym::ARCTAN).is_some_and(|a| a.len() == 1) {
        cx.needs(x, &x.args()[..1])?;
        return Ok(Out::Done(x.args()[0].clone()));
    }
    if let Some((s, c)) = undone(cx, x)? {
        let inv = |e: Expr| Expr::fn2(sym::POWER, e, Expr::from(-1));
        let v = match h.name() {
            "Sin" => s,
            "Cos" => c,
            "Tan" => Expr::fn2(sym::TIMES, s, inv(c)),
            "Cot" => Expr::fn2(sym::TIMES, c, inv(s)),
            "Sec" => inv(c),
            _ => inv(s),
        };
        cx.needs(x, &x.args()[..1])?;
        return Ok(Out::Eval(v));
    }
    // The angles of a triangle add up to Pi, and the like.
    if digits::nameless(x) && x.leaves() <= 200 && x.any(&mut |t| t.head_sym().is_some_and(|h| h.name().starts_with("Arc"))) {
        let zero = |g: &str| digits::vanishes(cx, &call(g, x.clone()));
        let (up, down) = match h.name() {
            "Sin" => ("Sin", ""),
            "Cos" => ("Cos", ""),
            "Tan" => ("Sin", "Cos"),
            "Cot" => ("Cos", "Sin"),
            "Sec" => ("", "Cos"),
            _ => ("", "Sin"),
        };
        if !up.is_empty() && zero(up) {
            return Ok(Out::Done(Expr::from(0)));
        }
        if !down.is_empty() && zero(down) {
            return Ok(Out::Done(Expr::symbol(sym::COMPLEX_INFINITY)));
        }
    }
    Ok(Out::Same)
}
/// `I^k e` for k = -1, 0, 1.
fn turned(cx: &mut Cx, k: i64, e: Expr) -> R {
    Ok(match k {
        0 => Out::Eval(e),
        1 => Out::Eval(Expr::fn2(sym::TIMES, Expr::symbol(sym::I), e)),
        _ => Out::Eval(times(cx, &[Expr::from(-1), Expr::symbol(sym::I), e])?),
    })
}
/// Sinh, Cosh, Tanh, Coth, Sech and Csch.
pub(super) fn hyperbolic(cx: &mut Cx, h: Sym, a: &[Expr], f: &dyn Numeric) -> R {
    let x = &a[0];
    if let Some(v) = number(cx, h, a, f)? {
        return Ok(Out::Done(v));
    }
    if a[0].as_real().is_some() {
        return Ok(Out::Same);
    }
    let even = matches!(h.name(), "Cosh" | "Sech");
    if x.is_int(0) {
        return Ok(Out::Done(match h.name() {
            "Coth" | "Csch" => Expr::symbol(sym::COMPLEX_INFINITY),
            _ => Expr::from(even as i64),
        }));
    }
    if x.is(sym::INDETERMINATE) {
        return Ok(Out::Done(x.clone()));
    }
    if x.is(sym::INFINITY) {
        return Ok(Out::Done(match h.name() {
            "Sinh" | "Cosh" => x.clone(),
            "Tanh" | "Coth" => Expr::from(1),
            _ => Expr::from(0),
        }));
    }
    if looks_negative(x) {
        let v = Expr::fn1(h, times(cx, &[Expr::from(-1), x.clone()])?);
        return if even { Ok(Out::Eval(v)) } else { minus(cx, v) };
    }
    if x.flags() & flag::INFINITE != 0 {
        return Ok(Out::Same);
    }
    if let Some(y) = imaginary(cx, x)? {
        let (g, k) = match h.name() {
            "Sinh" => ("Sin", 1),
            "Cosh" => ("Cos", 0),
            "Tanh" => ("Tan", 1),
            "Coth" => ("Cot", -1),
            "Sech" => ("Sec", 0),
            _ => ("Csc", -1),
        };
        return turned(cx, k, call(g, y));
    }
    // Sinh[n Log[b]] is (b^n - b^-n)/2.
    let (n, l) = split(x);
    if let (Some(b), Some(n)) = (l.args_if(sym::LOG).filter(|b| b.len() == 1), n.as_rat().filter(|n| n.is_int())) {
        cx.needs(x, b)?;
        let e = |n: Rat, k: i64| Expr::fn2(sym::TIMES, rat(k, 2), Expr::fn2(sym::POWER, b[0].clone(), Expr::rat(n)));
        let minus = -n;
        let (s, c) = (Expr::fn2(sym::PLUS, e(n.clone(), 1), e(minus.clone(), -1)), Expr::fn2(sym::PLUS, e(n.clone(), 1), e(minus, 1)));
        let inv = |e: Expr| Expr::fn2(sym::POWER, e, Expr::from(-1));
        return Ok(Out::Eval(match h.name() {
            "Sinh" => s,
            "Cosh" => c,
            "Tanh" => Expr::fn2(sym::TIMES, s, inv(c)),
            "Coth" => Expr::fn2(sym::TIMES, c, inv(s)),
            "Sech" => inv(c),
            _ => inv(s),
        }));
    }
    let [u] = x.args() else { return Ok(Out::Same) };
    let v = match (h.name(), x.head_sym().map_or("", |s| s.name())) {
        ("Sinh", "ArcSinh") | ("Cosh", "ArcCosh") | ("Tanh", "ArcTanh") | ("Coth", "ArcCoth") | ("Sech", "ArcSech") | ("Csch", "ArcCsch") => u.clone(),
        ("Cosh", "ArcSinh") => {
            let q = square(cx, u)?;
            Expr::fn2(sym::POWER, plus(cx, &[Expr::from(1), q])?, rat(1, 2))
        }
        ("Sinh", "ArcCosh") => {
            let f = [-1, 1].map(|k| plus(cx, &[Expr::from(k), u.clone()]).map(|s| Expr::fn2(sym::POWER, s, rat(1, 2))));
            let [p, q] = f;
            Expr::fn2(sym::TIMES, p?, q?)
        }
        _ => return Ok(Out::Same),
    };
    cx.needs(x, std::slice::from_ref(u))?;
    Ok(Out::Eval(v))
}
/// What an inverse function undoes.
fn forward(h: Sym) -> Sym {
    Sym::new(&h.name()[3..])
}
fn is_real(cx: &mut Cx, e: &Expr) -> bool {
    cx.decide(&Expr::fn2(sym::ELEMENT, e.clone(), Expr::symbol(sym::REALS))) == Some(true)
}
/// ArcSin and all the others, circular and hyperbolic.
pub(super) fn inverse(cx: &mut Cx, h: Sym, a: &[Expr], f: &dyn Numeric) -> R {
    let x = &a[0];
    if let Some(v) = number(cx, h, a, f)? {
        return Ok(Out::Done(v));
    }
    if a[0].as_real().is_some() {
        return Ok(Out::Same);
    }
    let name = h.name();
    let circular = !name.ends_with('h');
    let pi = |cx: &mut Cx, r: Rat| times(cx, &[Expr::rat(r), Expr::symbol(sym::PI)]);
    if x.is(sym::INDETERMINATE) {
        return Ok(Out::Done(x.clone()));
    }
    if x.flags() & flag::INFINITE != 0 {
        let down = split(x).0.is(-1) && split(x).1.is(sym::INFINITY);
        if !x.is(sym::INFINITY) && !down {
            return Ok(Out::Same);
        }
        let s = if down { -1 } else { 1 };
        return Ok(Out::Done(match name {
            "ArcTan" => pi(cx, Rat::frac(s, 2))?,
            "ArcCot" | "ArcCsc" | "ArcCoth" | "ArcCsch" => Expr::from(0),
            "ArcSec" => pi(cx, Rat::frac(1, 2))?,
            "ArcSinh" => x.clone(),
            "ArcCosh" if !down => x.clone(),
            _ => return Ok(Out::Same),
        }));
    }
    if circular {
        if let Some(r) = angle(cx, h, x)? {
            return Ok(Out::Done(pi(cx, r)?));
        }
    } else if x.is_int(0) && matches!(name, "ArcSinh" | "ArcTanh") {
        return Ok(Out::Done(x.clone()));
    } else if x.is_int(1) && matches!(name, "ArcCosh" | "ArcSech") {
        return Ok(Out::Done(Expr::from(0)));
    } else if name == "ArcCosh" {
        // On [-1, 1] it is I ArcCos[x].
        if let Some(r) = angle(cx, Sym::new("ArcCos"), x)? {
            let v = [Expr::symbol(sym::I), pi(cx, r)?];
            return Ok(Out::Done(times(cx, &v)?));
        }
    }
    if (x.is_int(1) || x.is_int(-1)) && matches!(name, "ArcTanh" | "ArcCoth") {
        return Ok(Out::Done(times(cx, &[x.clone(), Expr::symbol(sym::INFINITY)])?));
    }
    if x.is_int(0) && matches!(name, "ArcSec" | "ArcCsc" | "ArcCsch") {
        return Ok(Out::Done(Expr::symbol(sym::COMPLEX_INFINITY)));
    }
    // ArcCot and ArcCoth are odd too, but for ArcCot[0] = Pi/2.
    if looks_negative(x) {
        let y = times(cx, &[Expr::from(-1), x.clone()])?;
        match name {
            "ArcSin" | "ArcTan" | "ArcCsc" | "ArcSinh" | "ArcTanh" | "ArcCsch" | "ArcCoth" => return minus(cx, Expr::fn1(h, y)),
            "ArcCot" if digits::is_constant(cx, x) => return minus(cx, Expr::fn1(h, y)),
            "ArcCos" | "ArcSec" if digits::is_constant(cx, x) => {
                let v = times(cx, &[Expr::from(-1), Expr::fn1(h, y)])?;
                return Ok(Out::Eval(Expr::fn2(sym::PLUS, Expr::symbol(sym::PI), v)));
            }
            _ => {}
        }
    }
    if let Some(y) = imaginary(cx, x)? {
        let g = match name {
            "ArcSin" => "ArcSinh",
            "ArcTan" => "ArcTanh",
            "ArcSinh" => "ArcSin",
            "ArcTanh" => "ArcTan",
            _ => return Ok(Out::Same),
        };
        return turned(cx, 1, call(g, y));
    }
    // Back from where a function led, if the argument is in the range of the inverse.
    let Some(u) = x.args().first().filter(|_| x.len() == 1).cloned() else { return Ok(Out::Same) };
    let same = x.head_sym() == Some(forward(h));
    let v = match name {
        "ArcSinh" | "ArcTanh" | "ArcCoth" | "ArcCsch" if same && is_real(cx, &u) => u,
        "ArcCosh" | "ArcSech" if same && is_real(cx, &u) => call("Abs", u),
        "ArcSin" | "ArcCos" | "ArcTan" | "ArcCot" | "ArcSec" | "ArcCsc" if same => match back(cx, name, &u)? {
            Some(v) => v,
            None => return Ok(Out::Same),
        },
        _ => return Ok(Out::Same),
    };
    cx.needs(x, std::slice::from_ref(&v))?;
    Ok(Out::Eval(v))
}
/// `ArcSin[Sin[u]]` and the like: `u` moved into the range of the inverse, if that can be decided.
fn back(cx: &mut Cx, name: &str, u: &Expr) -> Result<Option<Expr>, Stop> {
    let pi = Expr::symbol(sym::PI);
    let half = Expr::fn2(sym::TIMES, rat(1, 2), pi.clone());
    let from_zero = matches!(name, "ArcCos" | "ArcSec");
    // A constant is brought there first.
    let mut v = u.clone();
    if let Some(z) = Constant::new(cx, u).and_then(|c| c.enclose(80)).filter(|z| z.is_real()) {
        let t = z.re.to_f64() / std::f64::consts::PI;
        if t.abs() > 1e9 {
            return Ok(None);
        }
        let shift = |cx: &mut Cx, k: i64, minus: bool| {
            let s = times(cx, &[Expr::from(-k), pi.clone()])?;
            let d = plus(cx, &[u.clone(), s])?;
            if minus { times(cx, &[Expr::from(-1), d]) } else { Ok(d) }
        };
        v = if from_zero {
            let k = 2 * (t / 2.0).round() as i64;
            shift(cx, k, t < k as f64)?
        } else {
            let k = t.round() as i64;
            shift(cx, k, k % 2 != 0 && matches!(name, "ArcSin" | "ArcCsc"))?
        };
    }
    let (lo, hi) = if from_zero { (Expr::from(0), pi) } else { (times(cx, &[Expr::from(-1), half.clone()])?, half) };
    let le = |a: &Expr, b: &Expr| Expr::fn2(if matches!(name, "ArcTan" | "ArcCot") { sym::LESS } else { sym::LESS_EQUAL }, a.clone(), b.clone());
    Ok((cx.decide(&Expr::of(sym::AND, vec![le(&lo, &v), le(&v, &hi)])) == Some(true)).then_some(v))
}
/// `r` if `h[x]` is exactly `r Pi`, for an inverse circular function and a number `x`.
fn angle(cx: &mut Cx, h: Sym, x: &Expr) -> Result<Option<Rat>, Stop> {
    if !matches!(x.head_sym(), None | Some(sym::PLUS | sym::TIMES | sym::POWER)) || x.leaves() > 30 {
        return Ok(None);
    }
    let Some(c) = Constant::new(cx, &Expr::fn1(h, x.clone())) else { return Ok(None) };
    let Some(z) = c.enclose(80).filter(|z| z.is_real()) else { return Ok(None) };
    let t = z.re.to_f64() / std::f64::consts::PI * 60.0;
    let k = t.round();
    if (t - k).abs() > 1e-9 {
        return Ok(None);
    }
    // The candidate is as good as certain; now it is proved.
    let r = Rat::frac(k as i64, 60);
    let v = at_pi(cx, forward(h), &r)?;
    Ok((v == *x || C::of(&v).is_none() && quod_check::equal(&v, x).is_some()).then_some(r))
}
/// `Log[x]`, and `Log[b, x]`.
pub(super) fn log(cx: &mut Cx, a: &[Expr]) -> R {
    if let [b, x] = a {
        if a.iter().any(|e| e.flags() & flag::INEXACT != 0) {
            // Rounded once, not three times.
            if let Some(v) = digits::inexact(cx, &Expr::of(sym::LOG, a.to_vec()))? {
                return Ok(Out::Done(v.expr()));
            }
        }
        let l = |e: &Expr| Expr::fn1(sym::LOG, e.clone());
        return Ok(Out::Eval(Expr::fn2(sym::TIMES, l(x), Expr::fn2(sym::POWER, l(b), Expr::from(-1)))));
    }
    let x = &a[0];
    if let Some(v) = number(cx, sym::LOG, a, &quod_code::LOG)? {
        return Ok(Out::Done(v));
    }
    let l = |e: Expr| Expr::fn1(sym::LOG, e);
    let turn = |r: Rat| Expr::of(sym::TIMES, vec![Expr::rat(r), Expr::symbol(sym::I), Expr::symbol(sym::PI)]);
    match x.as_sym() {
        Some(sym::E) => return Ok(Out::Done(Expr::from(1))),
        Some(sym::INFINITY | sym::COMPLEX_INFINITY) => return Ok(Out::Done(Expr::symbol(sym::INFINITY))),
        Some(sym::INDETERMINATE) => return Ok(Out::Done(x.clone())),
        _ => {}
    }
    if x.flags() & flag::INFINITE != 0 {
        return Ok(Out::Same);
    }
    if x.is_int(0) {
        return minus(cx, Expr::symbol(sym::INFINITY));
    }
    if let Some(r) = x.as_rat() {
        if r.is_one() {
            return Ok(Out::Done(Expr::from(0)));
        }
        if r.is_neg() {
            return Ok(Out::Eval(Expr::fn2(sym::PLUS, turn(Rat::from(1)), l(Expr::rat(-r)))));
        }
        if r < Rat::from(1) {
            return minus(cx, l(Expr::rat(r.recip())));
        }
        // Log[8] = 3 Log[2]
        let (n, d) = (r.num(), r.den());
        let k = [n, d].iter().filter(|n| !n.is_one()).flat_map(|n| if n.bits() <= 256 { quod_num::prime::factor_with(n, 300_000).0 } else { vec![(Int::from(2), 1)] }).fold(Int::from(0), |g, (_, k)| g.gcd(&Int::from(k as i64)));
        if k > Int::ONE {
            let k = k.to_u64().unwrap();
            let b = Rat::new(n.root(k), d.root(k));
            if b.pow(k as i64) == r {
                return Ok(Out::Eval(Expr::fn2(sym::TIMES, Expr::from(k as i64), l(Expr::rat(b)))));
            }
        }
        return Ok(Out::Same);
    }
    if let Some([b, k]) = x.args_if(sym::POWER) {
        if b.is_int(-1) && k.as_rat().is_some() {
            return Ok(Out::Eval(turn(k.as_rat().unwrap())));
        }
        // For b > 0 and a real exponent. For E^x that is taken for granted, and said.
        let c = Expr::of(sym::AND, vec![Expr::fn2(sym::GREATER, b.clone(), Expr::from(0)), Expr::fn2(sym::ELEMENT, k.clone(), Expr::symbol(sym::REALS))]);
        if (b.is(sym::E) || k.as_rat().is_some()) && cx.decide(&c) == Some(true) {
            return Ok(Out::Eval(Expr::fn2(sym::TIMES, k.clone(), l(b.clone()))));
        }
        if b.is(sym::E) && digits::is_constant(cx, k) {
            return complex_exponent(cx, k);
        }
        return Ok(Out::Same);
    }
    let (k, rest) = split(x);
    if k.re.is(0) && !k.is_real() && (rest.is_int(1) || Constant::new(cx, &rest).and_then(|c| digits::sign(&c)) == Some(1)) {
        let m = times(cx, &[if k.im.is_neg() { k.im.neg().expr() } else { k.im.expr() }, rest])?;
        return Ok(Out::Eval(Expr::fn2(sym::PLUS, turn(Rat::frac(if k.im.is_neg() { -1 } else { 1 }, 2)), l(m))));
    }
    if k.re.is_neg() && k.is_real() && Constant::new(cx, x).and_then(|c| digits::sign(&c)) == Some(-1) {
        let m = times(cx, &[Expr::from(-1), x.clone()])?;
        return Ok(Out::Eval(Expr::fn2(sym::PLUS, turn(Rat::from(1)), l(m))));
    }
    Ok(Out::Same)
}
/// `Log[E^z]` for a number `z = a + I b` in formulas: the angle is brought between -Pi and Pi.
fn complex_exponent(cx: &mut Cx, z: &Expr) -> R {
    let Some((_, im)) = super::complex::parts(cx, z)? else { return Ok(Out::Same) };
    let Some(b) = Constant::new(cx, &im).and_then(|c| c.enclose(80)).filter(|z| z.is_real()) else { return Ok(Out::Same) };
    let k = (b.re.to_f64() / std::f64::consts::TAU).round();
    if k.abs() > 1e9 {
        return Ok(Out::Same);
    }
    let pi = Expr::symbol(sym::PI);
    let shift = |cx: &mut Cx, t: Expr| {
        let s = times(cx, &[Expr::from(-2 * k as i64), t, pi.clone()])?;
        Ok::<_, Stop>(s)
    };
    let s = shift(cx, Expr::from(1))?;
    let angle = plus(cx, &[im, s])?;
    let down = times(cx, &[Expr::from(-1), pi.clone()])?;
    let ok = Expr::of(sym::AND, vec![Expr::fn2(sym::LESS, down, angle.clone()), Expr::fn2(sym::LESS_EQUAL, angle, pi.clone())]);
    if cx.decide(&ok) != Some(true) {
        return Ok(Out::Same);
    }
    let s = shift(cx, Expr::symbol(sym::I))?;
    Ok(Out::Eval(Expr::fn2(sym::PLUS, z.clone(), s)))
}
/// `ArcTan[x, y]`: the angle of the point (x, y).
pub(super) fn arctan(cx: &mut Cx, a: &[Expr]) -> R {
    let [x, y] = a else { return inverse(cx, sym::ARCTAN, a, &ANGLE) };
    if let Some(v) = number(cx, sym::ARCTAN, a, &ANGLE)? {
        return Ok(Out::Done(v));
    }
    let mut is = |op: Sym, e: &Expr| cx.decide(&Expr::fn2(op, e.clone(), Expr::from(0))) == Some(true);
    let pi = |r: Rat| Expr::fn2(sym::TIMES, Expr::rat(r), Expr::symbol(sym::PI));
    if is(sym::EQUAL, x) {
        let up = if is(sym::GREATER, y) { 1 } else if is(sym::LESS, y) { -1 } else if is(sym::EQUAL, y) { 0 } else { return Ok(Out::Same) };
        return Ok(Out::Eval(if up == 0 { Expr::symbol(sym::INDETERMINATE) } else { pi(Rat::frac(up, 2)) }));
    }
    let angle = Expr::fn1(sym::ARCTAN, Expr::fn2(sym::TIMES, y.clone(), Expr::fn2(sym::POWER, x.clone(), Expr::from(-1))));
    if is(sym::GREATER, x) {
        return Ok(Out::Eval(angle));
    }
    if is(sym::LESS, x) {
        for (op, s) in [(sym::GREATER_EQUAL, 1), (sym::LESS, -1)] {
            if is(op, y) {
                return Ok(Out::Eval(Expr::fn2(sym::PLUS, angle, pi(Rat::from(s)))));
            }
        }
    }
    Ok(Out::Same)
}
