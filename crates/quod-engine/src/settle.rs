//! Is a search for a root really at one? A function that only gets small looks the same to machine numbers.
use crate::arith::{canon, subst};
use crate::{diff, numeric};
use quod_expr::Expr;
use quod_num::{Ball, Rat};

/// Why a point counts as a zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zero {
    /// The function is exactly 0 at the number that is given.
    Exact,
    /// It has one sign before and the other after, by interval arithmetic, and no gap between.
    Crosses,
    /// The same with machine numbers, for functions that interval arithmetic does not know.
    Seen,
    /// It turns round there, and at that point is 0 to 90 digits.
    Touches,
}
fn at(r: f64) -> Option<Rat> {
    Rat::from_f64(r).filter(|_| r.is_finite())
}
/// The sign of g at u, with as many digits as it takes; `None` if even many do not tell it from 0.
fn sign(g: &Expr, x: &Expr, u: &Rat) -> Option<i32> {
    [256, 1024, 4096].into_iter().find_map(|p| numeric::ball(g, &[(x.clone(), Ball::rat(u, p))], p)?.sign())
}
/// The place between a and b where the sign changes, to about `bits` bits more than a and b differ in.
fn halve(g: &Expr, x: &Expr, (mut a, mut b): (Rat, Rat), bits: usize) -> (Rat, Rat) {
    let Some(left) = sign(g, x, &a) else { return (a, b) };
    for _ in 0..bits {
        let m = &(&a + &b) * &Rat::frac(1, 2);
        match sign(g, x, &m) {
            Some(0) => return (m.clone(), m),
            Some(s) if s == left => a = m,
            Some(_) => b = m,
            None => break,
        }
    }
    (a, b)
}
/// A fraction with a small denominator beside t.
fn plain(t: f64, within: f64) -> Option<Rat> {
    (1..=60).find_map(|d| {
        let n = (t * d as f64).round();
        ((n / d as f64 - t).abs() <= within && n.abs() < 1e15).then(|| Rat::frac(n as i64, d))
    })
}
/// A zero of g next to t, where a search ended, and why it is one.
pub fn zero(g: &Expr, x: &Expr, t: f64) -> Option<(f64, Zero)> {
    // Decimals as they are written: 0.1 is meant as 1/10
    let real = |e: &Expr| e.as_real().and_then(|v| Rat::parse(&format!("{v}"))).map(Expr::rat);
    let g = &canon(&g.rebuild_with(&real, &mut |t| t));
    let exact = |r: &Rat| canon(&subst(g, x, &Expr::rat(r.clone()))).is_int(0).then(|| (r.to_f64(), Zero::Exact));
    let c = at(t)?;
    let size = t.abs().max(1e-300);
    // Close by first: x^2 - 10^-20 has two roots within 10^-9.
    let widths = (0..).map(|k| size * 1e-15 * 30f64.powi(k)).take_while(|h| *h < 1e-6 * size).chain([1e-6 * size]);
    let widths = widths.chain((0..).map(|k| 1e-40 * 1e3f64.powi(k)).take_while(|h| *h < 2e-7).filter(|h| *h > 1e-6 * size));
    for h in widths {
        let w = at(h)?;
        let (a, b) = (&c - &w, &c + &w);
        if let Some(r) = plain(t, h).and_then(|r| exact(&r)) {
            return Some(r);
        }
        if !matches!((sign(g, x, &a), sign(g, x, &b)), (Some(p), Some(q)) if p * q < 0) {
            continue;
        }
        let (a, b) = halve(g, x, (a, b), 80);
        // A pole or a jump changes the sign too, but then there is no enclosure of what lies between.
        numeric::cover(g, x, &Ball::interval(&a, &b, 256 + 2 * (a.den().bits().max(b.den().bits()))))?;
        return Some(((&(&a + &b) * &Rat::frac(1, 2)).to_f64(), Zero::Crosses));
    }
    if let Some(r) = plain(t, 1e-6 * size.max(1.0)).and_then(|r| exact(&r)) {
        return Some(r);
    }
    let slope = diff::d(g, x);
    let wide = 1e-2 * size.max(1.0);
    let height = [t - wide, t + wide].iter().filter_map(|u| numeric::at(g, x, *u)).fold(0.0, |m, v| f64::max(m, v.abs()));
    for h in [1e-9 * size, 1e-6 * size.max(1.0), 1e-4 * size.max(1.0), wide] {
        let w = at(h)?;
        let (a, b) = (&c - &w, &c + &w);
        if !matches!((sign(&slope, x, &a), sign(&slope, x, &b)), (Some(p), Some(q)) if p * q < 0) {
            continue;
        }
        let (a, b) = halve(&slope, x, (a, b), 200);
        let m = &(&a + &b) * &Rat::frac(1, 2);
        // Where the slope is 0 to 2^-200, a double root leaves 2^-400 of the height; x^2 - 10^-40 leaves much more.
        let v = numeric::ball(g, &[(x.clone(), Ball::rat(&m, 512))], 512)?;
        let top = Rat::new(v.mid.abs() + &v.rad, quod_num::Int::ONE.shl(v.p)).to_f64();
        return (top <= 1e-90 * height).then(|| (m.to_f64(), Zero::Touches));
    }
    // What intervals do not know, such as Gamma[x] - 5
    if numeric::ball(g, &[(x.clone(), Ball::rat(&c, 256))], 256).is_none() {
        let v = |u: f64| numeric::at(g, x, u);
        let h = 1e-7 * size;
        let (p, m, q) = (v(t - h)?, v(t)?, v(t + h)?);
        if p * q < 0.0 && m.abs() <= 1e-4 * p.abs().min(q.abs()) {
            return Some((t, Zero::Seen));
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::arith::s;

    fn look(g: &str, t: f64) -> Option<(f64, Zero)> {
        zero(&canon(&quod_expr::parse(g).unwrap_or_else(|e| panic!("{g}: {}", e.msg))), &s("x"), t)
    }
    #[test]
    fn small_is_not_zero() {
        for (g, t) in [
            ("Tanh[x]-1", 19.5), ("Tanh[x]-1", 400.0), ("Erf[x]-1", 6.5), ("1/x", 1e60), ("1/x^2", 1e40), ("E^(-x)", 745.0), ("E^(-x)", 60.0),
            ("x/(x^2+1)", 4.5e60), ("Log[x]/x", 1e20), ("Sqrt[x^2+1]-x", 1e9), ("(1+1/x)^x-E", 1e8), ("ArcTan[x]-Pi/2", 1e18), ("x^2+1/10^12", 0.0), ("x^2+1/10^40", 1e-9), ("(x-Pi)^2+1/10^60", 3.14159266), ("x^2-2x+1+1/10^10", 1.0),
            // The sign changes at a pole and at a jump
            ("1/x", 1e-20), ("1/(x-1)", 1.0), ("Tan[x]", std::f64::consts::FRAC_PI_2), ("Floor[x]-1/2", 1.0),
        ] {
            assert_eq!(look(g, t), None, "{g} at {t}");
        }
    }
    #[test]
    fn zeros() {
        for (g, t, want, why) in [
            ("x^2-2", 1.4142135623730, std::f64::consts::SQRT_2, Zero::Crosses),
            ("x^2", 1e-17, 0.0, Zero::Exact),
            ("(x-1)^4", 1.0 + 1e-9, 1.0, Zero::Exact),
            ("x^2-10^(-20)", 1.0000001e-10, 1e-10, Zero::Crosses),
            ("x^3-10^60", 1.0000000001e20, 1e20, Zero::Crosses),
            ("E^(-x)-10^(-30)", 69.0775527898, 69.07755278982137, Zero::Crosses),
            ("x^2-2Pi x+Pi^2", 3.14159266, std::f64::consts::PI, Zero::Touches),
            ("Cos[x]+1", 3.14159266, std::f64::consts::PI, Zero::Touches),
        ] {
            let (v, how) = look(g, t).unwrap_or_else(|| panic!("{g}: nothing"));
            assert!((v - want).abs() <= 4e-16 * want.abs() && how == why, "{g}: {v} {how:?}");
        }
    }
}
