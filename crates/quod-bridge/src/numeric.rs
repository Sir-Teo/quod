//! Functions with values in every kind of number: the real cube root, and all of `quod_special`. Values
//! of a decimal argument come from here through the kernel, bounds and plots as well.
use crate::special::Special;
use quod_code::{Elementary, Func, Numeric};
use quod_expr::{sym, Expr};
use quod_num::{c64, ComplexBall, Iv, Rat, RealBall, C64};

/// The middle of a box, where it says enough. A part that is far smaller than the other is 0; a value that may be 0 and is
/// not known to be has no machine number.
pub fn middle(z: &ComplexBall) -> Option<C64> {
    if !z.is_finite() || z.contains_zero() && !z.is_zero() {
        return None;
    }
    let (re, im) = z.to_f64();
    let small = |b: &RealBall, other: f64| b.contains_zero() || b.to_f64().abs() < 1e-17 * other.abs();
    let v = c64(if small(&z.re, im) { 0.0 } else { re }, if small(&z.im, re) { 0.0 } else { im });
    (v.re.is_finite() && v.im.is_finite() && (z.is_zero() || v != c64(0.0, 0.0))).then_some(v)
}
/// The real cube root.
fn cbrt(x: &RealBall) -> RealBall {
    let root = |x: &RealBall| (&x.ln() * &RealBall::rat(&Rat::frac(1, 3))).exp();
    match x.bounds() {
        Some((lo, hi)) if lo.is_zero() && hi.is_zero() => x.clone(),
        Some((lo, _)) if !lo.is_neg() && !lo.is_zero() => root(x),
        Some((_, hi)) if hi.is_neg() => -root(&-x.clone()),
        _ => RealBall::unknown(),
    }
}
pub static CBRT: Elementary = Elementary::new("Cbrt", f64::cbrt)
    .iv(|x| Iv::new(x.lo().cbrt().next_down().next_down(), x.hi().cbrt().next_up().next_up()))
    .ball(cbrt)
    .complex(|z| c64(if z.im == 0.0 { z.re.cbrt() } else { f64::NAN }, 0.0))
    .complex_ball(|z| if z.is_real() { cbrt(&z.re).into() } else { ComplexBall::unknown() })
    .slope("1/(3 Cbrt[x]^2)", known);
fn on_line(z: C64, f: fn(f64) -> f64) -> C64 {
    c64(if z.im == 0.0 { f(z.re) } else { f64::NAN }, 0.0)
}
fn erf(x: f64, c: bool) -> f64 {
    quod_special::fast(if c { "Erfc" } else { "Erf" }, &[x]).map_or(f64::NAN, |v| v.value)
}
/// By Newton's method, for the smaller of `Erf` and `Erfc`, which both keep their digits near 0.
fn unerf(x: f64) -> f64 {
    if !(-1.0..=1.0).contains(&x) || x.abs() == 1.0 {
        return f64::NAN;
    }
    if x.abs() > 0.5 {
        return x.signum() * unerfc(1.0 - x.abs());
    }
    let mut z = x * 0.886_226_925_452_758;
    for _ in 0..8 {
        z -= (erf(z, false) - x) * 0.886_226_925_452_758 * (z * z).exp();
    }
    if x == 0.0 { 0.0 } else { quod_code::nonzero(z) }
}
fn unerfc(y: f64) -> f64 {
    if !(0.0..=2.0).contains(&y) || y == 0.0 || y == 2.0 {
        return f64::NAN;
    }
    if (0.5..=1.5).contains(&y) {
        return unerf(1.0 - y);
    }
    if y > 1.0 {
        return -unerfc(2.0 - y);
    }
    // Erfc[z] is about E^(-z^2)/(z Sqrt[Pi]), so its logarithm is nearly straight in z^2.
    let l = -y.ln();
    let mut z = (l - 0.5 * (3.2 * l).ln().max(0.0)).max(0.1).sqrt();
    for _ in 0..12 {
        let v = erf(z, true);
        z += (v.ln() + l) * v * 0.886_226_925_452_758 * (z * z).exp();
    }
    z
}
/// A box around the place where `Erf` or `Erfc` has the values of `x`: a guess, and the proof that these functions, which only
/// rise or only fall, pass the values between its ends.
fn unerf_ball(x: &RealBall, c: bool) -> RealBall {
    let name = if c { "Erfc" } else { "Erf" };
    let at = |z: &RealBall| quod_special::enclose(name, &[ComplexBall::real(z.clone())]).map(|v| v.re);
    let find = |x: &Rat| -> Option<(Rat, Rat)> {
        let want = RealBall::rat(x);
        // Near 1 and -1 a machine number has lost what matters: how far it is from there.
        let rest = if x.is_neg() { x + &Rat::from(1) } else { &Rat::from(1) - x }.to_f64();
        let start = match () { _ if c => unerfc(x.to_f64()), _ if rest > 0.5 => unerf(x.to_f64()), _ if x.is_neg() => -unerfc(rest), _ => unerfc(rest) };
        let mut z = RealBall::f64(Some(start).filter(|z| z.is_finite())?);
        let half = &quod_num::constant::pi().sqrt().mul_2k(-1);
        let mut digits = 40;
        while digits < 2 * quod_num::work::prec() {
            let step = &(&(&at(&z)? - &want) * half) * &z.sqr().exp();
            z = if c { &z + &step } else { &z - &step }.mid();
            digits *= 2;
        }
        let z = z.mid_rat()?;
        // Near its ends the function is so flat that as many digits are lost as the value is near to them.
        let lost = (-(if c { x.to_f64() } else { rest }).log2()).max(0.0) as i64;
        let wide = &(if z.is_zero() { Rat::from(1) } else if z.is_neg() { -&z } else { z.clone() }) * &Rat::from(2).pow(24 + lost - quod_num::work::prec() as i64);
        let (lo, hi) = (&z - &wide, &z + &wide);
        let sign = |z: &Rat| (&at(&RealBall::rat(z))? - &want).sign();
        let (a, b) = (sign(&lo)?, sign(&hi)?);
        (a == if c { 1 } else { -1 } && b == -a).then_some((lo, hi))
    };
    let Some((a, b)) = x.bounds() else { return RealBall::unknown() };
    if !c && a.is_zero() && b.is_zero() {
        return RealBall::zero();
    }
    let ends = if a == b { find(&a).map(|r| (r.clone(), r)) } else { find(&a).zip(find(&b)) };
    ends.map_or_else(RealBall::unknown, |(p, q)| if c { RealBall::interval(&q.0, &p.1) } else { RealBall::interval(&p.0, &q.1) })
}
pub static INVERSE_ERF: Elementary = Elementary::new("InverseErf", unerf).ball(|x| unerf_ball(x, false)).complex(|z| on_line(z, unerf)).complex_ball(|z| if z.is_real() { unerf_ball(&z.re, false).into() } else { ComplexBall::unknown() }).slope("Sqrt[Pi]/2 Exp[InverseErf[x]^2]", known);
pub static INVERSE_ERFC: Elementary = Elementary::new("InverseErfc", unerfc).ball(|x| unerf_ball(x, true)).complex(|z| on_line(z, unerfc)).complex_ball(|z| if z.is_real() { unerf_ball(&z.re, true).into() } else { ComplexBall::unknown() }).slope("-Sqrt[Pi]/2 Exp[InverseErfc[x]^2]", known);
/// The kernel leaves the size of a complex number to bounds; a point of a picture needs its machine number only.
static SIZE: Elementary = Elementary::new("Abs", f64::abs).complex(|z| c64(z.re.hypot(z.im), 0.0));
/// A formula as a function of machine numbers, where everything in it is known to one.
pub fn points(e: &Expr, vars: &[Expr]) -> Option<std::sync::Arc<dyn Fn(&[f64]) -> f64 + Send + Sync>> {
    let mut split = |t: Expr| match t.args_if(sym::COMPLEX) {
        Some([a, b]) => Expr::fn2(sym::PLUS, a.clone(), Expr::fn2(sym::TIMES, b.clone(), Expr::symbol(sym::I))),
        _ => t,
    };
    let e = e.rebuild(&|_| false, &mut split);
    let p = quod_code::compile(std::slice::from_ref(&e), vars, &|h, n| if n == 1 && h.is_sym("Abs") { Some(Func::Known(&SIZE)) } else { known(h, n) }).ok()?;
    if !e.contains_sym(sym::I) {
        return Some(std::sync::Arc::new(move |x| p.run(x).map_or(f64::NAN, |v| v[0])));
    }
    // The size of a sum of waves: complex on the way, and real in the end or no value
    Some(std::sync::Arc::new(move |x| p.run(&x.iter().map(|x| C64::from(*x)).collect::<Vec<_>>()).filter(|v| v[0].im == 0.0).map_or(f64::NAN, |v| v[0].re)))
}
#[test]
fn the_size_of_a_sum_of_waves() {
    let e = quod_expr::parse("Abs[1 + E^(2 I x) + E^(-2 I x/3)/2]").unwrap();
    let f = points(&e, &[Expr::sym("x")]).unwrap();
    let x = 0.7f64;
    let (a, b) = (2.0 * x, -2.0 * x / 3.0);
    let want = (1.0 + a.cos() + b.cos() / 2.0).hypot(a.sin() + b.sin() / 2.0);
    let got = f(&[x]);
    assert!((got - want).abs() < 1e-14, "{got}, not {want}");
    assert!(points(&quod_expr::parse("E^(I x)").unwrap(), &[Expr::sym("x")]).unwrap()(&[x]).is_nan());
}
/// The numeric functions of this crate, and behind them the kernel's: for the derivatives and rules of the special functions.
pub fn known(h: &Expr, n: usize) -> Option<Func> {
    let name = h.as_sym()?.name();
    let own = crate::special::ALL.iter().map(|f| *f as &dyn Numeric).find(|f| f.name() == name).filter(|_| Special::arity(name).is_none_or(|a| a.contains(&n)));
    let one = [&CBRT, &INVERSE_ERF, &INVERSE_ERFC].into_iter().find(|f| n == 1 && f.name() == name);
    own.or(one.map(|f| f as &dyn Numeric)).map(Func::Known).or_else(|| quod_kernel::numeric(h, n))
}
