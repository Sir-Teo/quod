//! Functions with values in every kind of number: the real cube root, and all of `quod_special`. Values
//! of a decimal argument come from here through the kernel, bounds and plots as well.
use crate::special::Special;
use quod_code::{Elementary, Func, Numeric};
use quod_expr::Expr;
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
/// The numeric functions of this crate, and behind them the kernel's: for the derivatives and rules of the special functions.
pub fn known(h: &Expr, n: usize) -> Option<Func> {
    let name = h.as_sym()?.name();
    let own = crate::special::ALL.iter().map(|f| *f as &dyn Numeric).find(|f| f.name() == name).filter(|_| Special::arity(name).is_none_or(|a| a.contains(&n)));
    own.or((name == "Cbrt" && n == 1).then_some(&CBRT as &dyn Numeric)).map(Func::Known).or_else(|| quod_kernel::numeric(h, n))
}
