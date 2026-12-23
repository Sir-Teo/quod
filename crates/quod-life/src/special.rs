//! Rigorous values of the functions behind the classical distributions. Every result is a
//! [`Ball`], so the true value is certainly inside it. None means "over budget", never "wrong".
//!
//! Sources: Stirling's series with the alternating error bound (DLMF 5.11.ii), the power series of
//! the incomplete gamma and beta functions (DLMF 8.7.1, 8.17.7 with 8.17.8), Bernoulli numbers
//! from tangent numbers (Brent and Harvey, "Fast computation of Bernoulli, tangent and secant numbers").
use crate::num::{fr, r};
use quod_num::{Ball, Int, Rat};
use std::cell::RefCell;

const MAX_TERMS: usize = 400_000;
const STIRLING_TERMS: usize = 150;

fn one(p: usize) -> Ball {
    Ball::from_i64(1, p)
}
/// b * n / d for a positive integer d.
fn scale(b: &Ball, n: &Int, d: &Int) -> Ball {
    Ball { mid: &b.mid * n / d, rad: &b.rad * &n.abs() / d + Int::from(2), p: b.p }
}
pub fn reprec(b: &Ball, p: usize) -> Ball {
    if p >= b.p {
        return Ball { mid: b.mid.shl(p - b.p), rad: b.rad.shl(p - b.p), p };
    }
    let s = b.p - p;
    Ball { mid: b.mid.shr(s), rad: b.rad.shr(s) + Int::from(2), p }
}
/// Enlarges the ball by the magnitude of `e`.
fn widen(b: &Ball, e: &Ball) -> Ball {
    Ball { mid: b.mid.clone(), rad: &b.rad + &e.mid.abs() + &e.rad, p: b.p }
}
/// Bernoulli numbers B_2, B_4, ... up to index 2 * STIRLING_TERMS.
fn with_bernoulli<T>(f: impl FnOnce(&[Rat]) -> T) -> T {
    thread_local!(static B: RefCell<Vec<Rat>> = const { RefCell::new(Vec::new()) });
    B.with(|b| {
        let mut b = b.borrow_mut();
        if b.is_empty() {
            let n = STIRLING_TERMS;
            let mut t = vec![Int::ONE; n + 1];
            for k in 2..=n {
                t[k] = &t[k - 1] * &Int::from(k - 1);
            }
            for k in 2..=n {
                for j in k..=n {
                    t[j] = &t[j - 1] * &Int::from(j - k) + &t[j] * &Int::from(j - k + 2);
                }
            }
            #[allow(clippy::needless_range_loop)]
            for k in 1..=n {
                let four = Int::ONE.shl(2 * k);
                let v = Rat::new(&Int::from(2 * k) * &t[k], &four * &(&four - &Int::ONE));
                b.push(if k % 2 == 1 { v } else { -v });
            }
        }
        f(&b)
    })
}
/// ln Γ(x) for rational x > 0.
pub fn lngamma(x: &Rat, p: usize) -> Option<Ball> {
    if x <= &r(0) {
        return None;
    }
    let wp = p + 64 + x.num().bits().saturating_sub(x.den().bits());
    let half = x * r(2);
    if half.is_int() && x < &r(2000) {
        // Γ(n) = (n-1)!, Γ(n+1/2) = (2n)! sqrt(π) / (4^n n!)
        let v = if x.is_int() {
            Ball::int(&Int::factorial(x.num().to_u64()? - 1), wp).ln()?
        } else {
            let n = x.floor().to_u64()?;
            let c = Rat::new(Int::factorial(2 * n), Int::factorial(n).shl(2 * n as usize));
            Ball::rat(&c, wp).ln()?.add(&scale(&Ball::pi(wp).ln()?, &Int::ONE, &Int::from(2)))
        };
        return Some(reprec(&v, p));
    }
    let need = Int::from(if wp < 1200 { wp / 4 + 8 } else { wp });
    let shift = (&need - &x.floor()).to_i64()?.max(0);
    let mut prod = one(wp);
    for i in 0..shift {
        let t = x + r(i);
        prod = scale(&prod, t.num(), t.den());
    }
    let z = x + r(shift);
    let zi = Ball::rat(&z.recip(), wp);
    let zi2 = zi.mul(&zi);
    let ln_z = Ball::rat(&z, wp).ln()?;
    let mut s = Ball::rat(&(&z - fr(1, 2)), wp).mul(&ln_z).sub(&Ball::rat(&z, wp));
    s = s.add(&scale(&Ball::pi(wp).add(&Ball::pi(wp)).ln()?, &Int::ONE, &Int::from(2)));
    let done = with_bernoulli(|b| {
        let mut pw = zi.clone();
        for (k, bk) in b.iter().enumerate() {
            let k = k as i64 + 1;
            let c = bk / r(2 * k * (2 * k - 1));
            let t = scale(&pw, c.num(), c.den());
            if t.mid.bits() < 8 {
                // The error is smaller than the first term left out
                s = widen(&s, &t);
                return true;
            }
            s = s.add(&t);
            pw = pw.mul(&zi2);
        }
        false
    });
    if !done {
        return None;
    }
    Some(reprec(&s.sub(&prod.ln()?), p))
}
/// Upper tail of the standard normal distribution at the positive number sqrt(z2).
pub fn normal_tail(z2: &Rat, p: usize) -> Option<Ball> {
    let e = Ball::rat(&(z2 / r(2)), p).sqrt()?.erf()?;
    Some(scale(&one(p).sub(&e), &Int::ONE, &Int::from(2)))
}
/// Φ(z) for a rational z.
pub fn normal_cdf(z: &Rat, p: usize) -> Option<Ball> {
    let q = normal_tail(&(z * z), p)?;
    Some(if z.is_neg() { q } else { one(p).sub(&q) })
}
fn as_bits(b: &Ball) -> i64 {
    // -log2 of exp(b), rounded up, for a negative b
    ((-b.to_f64()).max(0.0) * 1.45).ceil().min(1e9) as i64 + 8
}
/// The regularised incomplete gamma functions P(a, x) and Q(a, x) for rational a > 0, x >= 0.
pub fn gamma_pq(a: &Rat, x: &Rat, p: usize) -> Option<(Ball, Ball)> {
    if x.is_zero() {
        return Some((Ball::from_i64(0, p), one(p)));
    }
    let ln_pre = |wp: usize| -> Option<Ball> {
        let xb = Ball::rat(x, wp);
        Some(Ball::rat(a, wp).mul(&xb.ln()?).sub(&xb).sub(&lngamma(&(a + r(1)), wp)?))
    };
    let size = 64 + a.num().bits().max(x.num().bits()).min(200);
    let down = a.is_int() && x > a;
    let extra = if x > a && !down { as_bits(&ln_pre(96 + size)?) } else { 0 };
    if extra > 60_000 {
        return None;
    }
    let wp = p + size + extra as usize;
    let pre = ln_pre(wp)?.exp()?;
    let (mut n, mut sum);
    if down {
        // Q(a, x) = sum over j < a of x^j e^-x / j!, from the largest term down
        let mut t = scale(&pre, &(a.num() * x.den()), x.num());
        sum = t.clone();
        n = a.num().to_i64()? - 1;
        let (mut left, xn) = (MAX_TERMS, x.num());
        while n > 0 && t.mid.bits() > 4 {
            t = scale(&t, &(&Int::from(n) * x.den()), xn);
            sum = sum.add(&t);
            n -= 1;
            left = left.checked_sub(1)?;
        }
        if n > 0 {
            // Ratios only shrink from here on: geometric tail with ratio n/x
            let q = r(n) / x;
            let k = &q / &(r(1) - &q);
            sum = widen(&sum, &scale(&t, k.num(), k.den()));
        }
        let q = reprec(&sum, p);
        return Some((one(p).sub(&q), q));
    }
    let (mut t, num, den) = (pre.clone(), x.num() * a.den(), x.den());
    sum = t.clone();
    n = 1;
    loop {
        if n as usize * (wp / 64) > 8 * MAX_TERMS {
            return None;
        }
        let bottom = a.num() + &(&Int::from(n) * a.den());
        t = scale(&t, &num, &(&bottom * den));
        sum = sum.add(&t);
        let q = x / &(a + r(n + 1));
        n += 1;
        if t.mid.bits() <= 4 && q < fr(9, 10) {
            sum = widen(&sum, &scale(&t, &Int::from(9), &Int::ONE));
            break;
        }
    }
    let v = reprec(&sum, p);
    Some((v.clone(), one(p).sub(&v)))
}
/// The regularised incomplete beta function I_x(a, b) and its complement, for rational a, b > 0, 0 <= x <= 1.
pub fn beta_inc(a: &Rat, b: &Rat, x: &Rat, p: usize) -> Option<(Ball, Ball)> {
    if x.is_zero() {
        return Some((Ball::from_i64(0, p), one(p)));
    }
    if x.is_one() {
        return Some((one(p), Ball::from_i64(0, p)));
    }
    // Pick the end whose series needs fewer terms.
    let est = |a: &Rat, b: &Rat, x: &Rat| {
        let (a, b, x) = (a.to_f64(), b.to_f64(), x.to_f64());
        let peak = (((a + b) * x - a - 1.0) / (1.0 - x)).max(0.0);
        let bits = p as f64 * 0.7;
        let slow = 1.0 - ((a + b + peak) / (a + 1.0 + peak) * x).max(x).min(1.0);
        peak + (bits / slow).min(2.0 * ((a + peak) * bits).sqrt() + 2.0 * bits / (1.0 - x))
    };
    let y = r(1) - x;
    if est(b, a, &y) < est(a, b, x) {
        let (u, v) = beta_side(b, a, &y, x, p)?;
        return Some((v, u));
    }
    beta_side(a, b, x, &y, p)
}
fn beta_side(a: &Rat, b: &Rat, x: &Rat, y: &Rat, p: usize) -> Option<(Ball, Ball)> {
    let ab = a + b;
    let ln_pre = |wp: usize| -> Option<Ball> {
        let s = Ball::rat(a, wp).mul(&Ball::rat(x, wp).ln()?).add(&Ball::rat(b, wp).mul(&Ball::rat(y, wp).ln()?));
        Some(s.add(&lngamma(&ab, wp)?).sub(&lngamma(&(a + r(1)), wp)?).sub(&lngamma(b, wp)?))
    };
    let size = 64 + ab.num().bits().min(200);
    let extra = if x * (&ab + r(2)) > a + r(1) { as_bits(&ln_pre(96 + size)?) } else { 0 };
    if extra > 60_000 {
        return None;
    }
    let wp = p + size + extra as usize;
    let mut t = ln_pre(wp)?.exp()?;
    let mut sum = t.clone();
    let d = a.den().lcm(b.den());
    let whole = |v: &Rat| (v * Rat::from(d.clone())).num().clone();
    let (mut top, mut bot) = (whole(&ab), whole(&(a + r(1))));
    let mut n = 0usize;
    loop {
        n += 1;
        if n * (wp / 64) > 8 * MAX_TERMS {
            return None;
        }
        t = scale(&t, &(&top * x.num()), &(&bot * x.den()));
        sum = sum.add(&t);
        top = top + &d;
        bot = bot + &d;
        if t.mid.bits() <= 4 {
            // Later ratios lie between this one and x, so a geometric series bounds the tail
            let q = (Rat::new(top.clone(), bot.clone()) * x).max(x.clone());
            if q < r(1) {
                let k = &q / &(r(1) - &q);
                sum = widen(&sum, &scale(&t, k.num(), k.den()));
                break;
            }
        }
    }
    let v = reprec(&sum, p);
    Some((v.clone(), one(p).sub(&v)))
}
/// Solves f(x) = q for an increasing f, starting from f(lo) < q < f(hi). Points are proposed by
/// the Illinois variant of false position (bisection when that stalls), and every comparison is
/// certified, so the solution is certainly between the returned ends.
pub fn invert(q: &Rat, mut lo: Rat, mut hi: Rat, f: &dyn Fn(&Rat, usize) -> Option<Ball>) -> Option<(Rat, Rat)> {
    // Sign and approximate size of f(x) - q; zero when too close to call
    let gap = |x: &Rat| -> Option<f64> {
        for p in [128, 256, 512, 1024] {
            let d = f(x, p)?.sub(&Ball::rat(q, p));
            if d.sign().is_some_and(|s| s != 0) {
                return Some(d.to_f64());
            }
        }
        Some(0.0)
    };
    let (mut glo, mut ghi) = (gap(&lo)?, gap(&hi)?);
    if !(glo < 0.0 && ghi > 0.0) {
        return None;
    }
    let (mut last, mut slow) = (0, false);
    for _ in 0..300 {
        let w = &hi - &lo;
        if &w * Rat::from(Int::ONE.shl(74)) < lo.abs().max(hi.abs()) {
            break;
        }
        let t = if slow { 0.5 } else { (glo / (glo - ghi)).clamp(1e-9, 1.0 - 1e-9) };
        // A point with few digits, so that later evaluations stay cheap
        let bits = 50 + w.den().bits().saturating_sub(w.num().bits());
        let unit = Rat::from(Int::ONE.shl(bits));
        let mid = Rat::from(((&lo + &w * Rat::from_f64(t)?) * &unit).floor()) / unit;
        let g = gap(&mid)?;
        if g == 0.0 {
            // An exact hit cannot be decided; fence it in instead
            let e = (mid.abs() + fr(1, 1 << 30)) / Rat::from(Int::ONE.shl(80));
            let (a, b) = (&mid - &e, &mid + &e);
            return (gap(&a)? < 0.0 && gap(&b)? > 0.0).then_some((a, b));
        }
        let side = if g > 0.0 { 1 } else { -1 };
        if side > 0 {
            (hi, ghi) = (mid, g);
        } else {
            (lo, glo) = (mid, g);
        }
        if side == last {
            // The far end has not moved: halve its weight
            if side > 0 { glo /= 2.0 } else { ghi /= 2.0 }
        }
        last = side;
        slow = !slow && (&hi - &lo) * r(2) > w;
    }
    Some((lo, hi))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Num;
    fn d(f: &dyn Fn(usize) -> Option<Ball>) -> String {
        Num::real("", f).unwrap().dec(14)
    }
    // References: mpmath 1.3.0 at 40 digits.
    #[test]
    fn gamma_function() {
        assert_eq!(d(&|p| lngamma(&fr(1, 3), p)), REF[0]);
        assert_eq!(d(&|p| lngamma(&fr(12345, 7), p)), REF[1]);
        assert_eq!(d(&|p| lngamma(&fr(5, 2), p)), REF[2]);
        assert_eq!(d(&|p| lngamma(&r(1_000_000), p)), REF[3]);
        // The two routes agree
        let (a, b) = (lngamma(&r(1999), 200).unwrap(), lngamma(&r(2000), 200).unwrap());
        assert!(a.add(&Ball::from_i64(1999, 200).ln().unwrap()).sub(&b).contains_zero());
    }
    #[test]
    fn incomplete_gamma() {
        for (k, (a, x)) in [(fr(1, 2), r(3)), (r(10), r(3)), (r(10), r(30)), (fr(25, 2), r(60)), (r(1_000_000), r(1_001_000)), (r(1_000_000), r(999_000))].iter().enumerate() {
            assert_eq!(d(&|p| Some(gamma_pq(a, x, p)?.0)), REF[4 + 2 * k], "P({a},{x})");
            assert_eq!(d(&|p| Some(gamma_pq(a, x, p)?.1)), REF[5 + 2 * k], "Q({a},{x})");
        }
    }
    #[test]
    fn incomplete_beta() {
        for (k, (a, b, x)) in [(fr(1, 2), fr(1, 2), fr(1, 3)), (r(5), fr(1, 2), fr(9, 10)), (r(3), r(40), fr(1, 2)), (r(500_000), r(500_001), fr(499, 1000)), (fr(17, 3), fr(5, 7), fr(1, 10))].iter().enumerate() {
            assert_eq!(d(&|p| Some(beta_inc(a, b, x, p)?.0)), REF[16 + 2 * k], "I({a},{b},{x})");
            assert_eq!(d(&|p| Some(beta_inc(a, b, x, p)?.1)), REF[17 + 2 * k], "1-I({a},{b},{x})");
        }
    }
    const REF: &[&str] = &["0.98542064692777", "11416.476186213", "0.28468287047292", "12815504.569148", "0.98569412156457", "0.01430587843543", "0.0011024881301155", "0.99889751186988", "0.99999287824914", "0.0000071217508628156", "0.99999999999998", "2.2143060629667 × 10^-14", "0.84134478636834", "0.15865521363166", "0.1586552135743", "0.8413447864257", "0.39182655203061", "0.60817344796939", "0.31664291502001", "0.68335708497999", "0.99999999979445", "2.0554580260068 × 10^-10", "0.022804041698683", "0.97719595830132", "0.0000010365081799899", "0.99999896349182"];
}
