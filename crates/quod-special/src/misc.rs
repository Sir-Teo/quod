//! Elliptic integrals, polylogarithms, Lambert W and theta functions.
use crate::gamma::{gamma, hurwitz, zeta};
use crate::hyper::touches_int;
use crate::Mag;
use crate::ball::*;
use crate::{exhausted, prec, Complex, Real};
use quod_num::{work, Int};

type C = Complex;

/// Arithmetic-geometric mean M(1, b) for Re b >= 0, and the sum 2^(n-1) c_n^2 for n >= 1 with
/// c_{n+1} = (a_n - b_n)/2.
///
/// With principal roots |a_{n+1} - b_{n+1}| = |sqrt a_n - sqrt b_n|^2 / 2 <= |a_n - b_n|/2, so the
/// limit is within |a_n - b_n| of a_n, and the rest of the sum is below 2^(n-1) |c_n|^2.
fn agm1(b: &C) -> (C, C) {
    let p = prec() as f64;
    let real = b.is_real();
    let (mut a, mut b, mut s) = (C::one(), b.clone(), C::zero());
    if b.is_zero() {
        return (C::zero(), C::unknown());
    }
    for n in 1i64.. {
        let c = (&a - &b).mul_2k(-1);
        let t = c.sqr().mul_2k(n - 1);
        s = &s + &t;
        let m = (&a + &b).mul_2k(-1);
        // sqrt(a) sqrt(b), not sqrt(ab): both lie in the right half-plane, which is the right choice.
        b = &a.sqrt() * &b.sqrt();
        a = m;
        let d = (&a - &b).abs_up();
        if d.log2() < a.abs_up().log2() - p || d <= a.radius().add(b.radius()).shl(2) || exhausted() || !a.is_finite() {
            return (a.plus_error_like(d, real), s.plus_error_like(t.abs_up(), real));
        }
    }
    unreachable!()
}
/// Arithmetic-geometric mean a M(1, b/a), analytic in b/a off the negative axis.
pub fn agm(a: &C, b: &C) -> C {
    if a.is_zero() || b.is_zero() {
        return C::zero();
    }
    let q = b / a;
    if q.re.is_pos() || q.re.is_zero() {
        return a * &agm1(&q).0;
    }
    // One step by hand: with s = sqrt q and Re s > 0, 2s/(1 + s^2) has real part
    // 2 Re s (1 + |s|^2) / |1 + s^2|^2 > 0, so the next pair is in range.
    let (s, m) = (q.sqrt(), q.add_i(1).mul_2k(-1));
    if !s.re.is_pos() { C::unknown() } else { &(a * &m) * &agm1(&(&s / &m)).0 }
}
/// Complete elliptic integral K(m) = pi / (2 M(1, sqrt(1 - m))); on the cut m > 1 from below.
pub fn elliptic_k(m: &C) -> C {
    &C::real(pi().mul_2k(-1)) / &agm1(&(&C::one() - m).sqrt()).0
}
/// E(m) = K(m) (1 - m/2 - sum_{n>=1} 2^(n-1) c_n^2) (DLMF 19.8.6).
pub fn elliptic_e(m: &C) -> C {
    if m.as_i64() == Some(1) {
        return C::one();
    }
    let (g, s) = agm1(&(&C::one() - m).sqrt());
    &(&C::real(pi().mul_2k(-1)) / &g) * &(&(&C::one() - &m.mul_2k(-1)) - &s)
}

/// Lambert W, branch k: Newton's method for a guess, then a proof that a disc around it holds
/// exactly one root of w e^w = z, then W + log W = log z + 2 pi i k (Corless et al., 1996) to
/// prove that the root belongs to branch k.
pub fn lambert_w(k: i64, z: &C) -> C {
    if z.is_zero() {
        return if k == 0 { C::zero() } else { C::unknown() };
    }
    let e1 = C::real(Real::one().exp());
    let real_axis = z.is_real();
    // 1 + e z decides between the real and the complex part of branches 0 and -1.
    let q = (&(&e1 * z) + &C::one()).re;
    let on_real = real_axis && match q.sign() {
        Some(s) => s > 0 && (k == 0 || k == -1 && z.re.is_neg()),
        None => return C::unknown(),
    };
    let lz = z.ln();
    let l1 = &lz + &C::new(Real::zero(), pi().mul_i(2 * k));
    let near = q.abs_up().log2() < -1.5 && z.im.abs_up().log2() < -1.5;
    let root = || (&(&e1 * z) + &C::one()).mul_2k(1).sqrt();
    let series = |r: &C| &(r - &C::one()) - &r.sqr().div_i(3);
    let edge = |s: i64| if on_real { s.min(0) == k } else { k == if z.im.is_neg() { 1 } else { -1 } };
    let far = || &l1 - &if on_real { C::real(l1.re.abs().ln()) } else { l1.ln() };
    let first = if k == 0 && near {
        series(&root())
    } else if near && edge(-1) {
        series(&-root())
    } else if k == 0 && z.abs_up().log2() < -8.0 {
        z.clone()
    } else if k == 0 && z.abs_up().log2() < 1.0 {
        // log(1 + z) is close to W near 0
        z.add_i(1).ln().scale(&Real::frac(4, 5))
    } else if on_real && k == -1 {
        let l = (-&z.re).ln();
        C::real(&l - &(-&l).ln())
    } else {
        far()
    };
    // Newton's method may be led to another branch, which the proof rejects; then try elsewhere.
    let starts = [first, series(&root()), series(&-root()), far(), l1.clone()];
    let best = starts.into_iter().map(|w| w.real_if(on_real)).filter(|w| w.is_finite()).map(|w| w_from(k, z, &l1, on_real, w)).find(|w| w.is_finite());
    best.unwrap_or_else(C::unknown)
}
/// Newton iteration from w, then the proof; unknown if it fails.
fn w_from(k: i64, z: &C, l1: &C, on_real: bool, mut w: C) -> C {
    let p = prec() as f64;
    let mut last = f64::INFINITY;
    for i in 0..100 {
        w = w.mid();
        // Halley step for w - z e^-w = 0
        let g = &w - &(z * &(-&w).exp());
        let w1 = w.add_i(1);
        if w1.contains_zero() || !g.is_finite() {
            w = &w + &C::frac(1, 1 << 20);
            continue;
        }
        let d = &g / &(&w1 - &(&(&w.add_i(2) * &g) / &w1.mul_2k(1)));
        let l = d.mid().abs_up().log2() - w.abs_up().log2();
        if !d.is_finite() || exhausted() {
            return C::unknown();
        }
        w = &w - &d;
        if l < -p * 0.9 || i > 30 && l >= last {
            break;
        }
        last = l;
    }
    let w = w.mid();
    // g(w) = w - z e^-w has the same roots; g' = 1 + z e^-w.
    let ew = z * &(-&w).exp();
    let (g, dg) = (&w - &ew, ew.add_i(1));
    let y = dg.mid().inv();
    let r = (&y * &g).abs_up().shl(1).add(w.abs_up().shl(-(prec() as i64)));
    let disc = w.plus_error(r);
    let spread = &C::one() - &(&y * &(&(z * &(-&disc).exp()) + &C::one()));
    if !(spread.abs_up() < Mag::pow2(-1)) {
        return C::unknown();
    }
    if on_real {
        // Unique root in a disc symmetric about the axis, so it is real; its side of -1 names the branch.
        let v = w.re.plus_error(r);
        let side = v.add_i(1).sign();
        return if side == Some(if k == 0 { 1 } else { -1 }) { C::real(v) } else { C::unknown() };
    }
    let n = &(&disc + &disc.ln()) - l1;
    if n.im.is_finite() && n.im.abs_up() < Mag::pow2(0) { disc } else { C::unknown() }
}

/// Polylogarithm Li_s(z), principal branch; on the cut z > 1 the value from below.
pub fn polylog(s: &C, z: &C) -> C {
    if z.is_zero() {
        return C::zero();
    }
    let one = C::one();
    if z.as_i64() == Some(1) {
        return if s.add_i(-1).re.is_pos() { zeta(s) } else { C::unknown() };
    }
    let real = s.is_real() && z.is_real() && (&one - z).re.is_pos();
    let v = match s.as_i64() {
        Some(1) => -(&one - z).ln(),
        Some(0) => z / &(&one - z),
        Some(n) if n < 0 => return if n > -2000 { li_neg(-n, z) } else { C::unknown() },
        Some(n) if n < 1 << 20 => li_int(n, z),
        _ => li_general(s, z),
    };
    v.real_if(real)
}
/// Li_{-n}(z) = sum_{k=0}^n k! S(n+1, k+1) (-1)^(n-k) (1-z)^(-k-1) (DLMF 25.12, Stirling numbers).
fn li_neg(n: i64, z: &C) -> C {
    let m = n as usize + 1;
    let mut st = vec![Int::ZERO; m + 1];
    st[0] = Int::ONE;
    for i in 1..=m {
        for j in (1..=i).rev() {
            st[j] = &st[j] * &Int::from(j) + &st[j - 1];
        }
        st[0] = Int::ZERO;
        if !work::spend(i as u64 * (400 + st[i / 2].bits() as u64 / 32)) {
            return C::unknown();
        }
    }
    let y = (&C::one() - z).inv();
    let (mut s, mut f) = (C::zero(), Int::factorial(n as u64));
    for k in (0..=n).rev() {
        let c = C::real(Real::int(&(&f * &st[k as usize + 1])));
        s = &(&s + &if (n - k) % 2 == 0 { c } else { -c }) * &y;
        if k > 0 {
            f = f / Int::from(k);
        }
    }
    s
}
/// sum z^k / k^s; the tail is geometric with ratio |z| (1 + 1/K)^max(0, -Re s).
fn li_series(s: &C, z: &C) -> C {
    let p = prec() as f64;
    let real = s.is_real() && z.is_real();
    let l = -z.abs_up().log2();
    let neg = (s.re.radius().f64() - s.re.to_f64()).max(0.0);
    if neg > 1e4 || !(l > 0.0) {
        return C::unknown();
    }
    let n = ((p + 10.0) / l).ceil() + 2.0;
    let n = (n + neg * (n.log2() + 4.0) / l + 8.0 * neg) as usize;
    let (mut t, mut sum) = (C::one(), C::zero());
    let ok = crate::gamma::powers(s, n, |_, v| {
        t = &t * z;
        sum = &sum + &(&t * v);
    });
    if !ok {
        return C::unknown();
    }
    // |k^-s| <= k^neg, and consecutive tail terms shrink at least by c.
    let up = |x: f64| Mag::from_f64(x * (1.0 + 1e-9));
    let c = z.abs_up().mul(up((neg * (1.0 / (n as f64 + 1.0)).ln_1p()).exp()));
    let gap = Mag::pow2(0).sub_dn(c);
    let first = z.abs_up().pow(n as u64 + 1).mul(up((neg * (n as f64 + 1.0).ln()).exp()));
    if gap < Mag::pow2(-10) { C::unknown() } else { sum.plus_error_like(first.div(gap), real) }
}
fn li_int(n: i64, z: &C) -> C {
    if !z.is_finite() || exhausted() {
        return C::unknown();
    }
    if z.as_i64() == Some(1) {
        return zeta(&C::from(n));
    }
    let p = prec() as f64;
    if n > 3 && (p + 8.0) / (n - 1) as f64 <= 8.0 && z.abs_up() <= Mag::pow2(0) {
        // High order: sum_{k > K} |z^k| k^-n <= K^(1-n) / (n-1)
        let k = ((p + 8.0) / (n - 1) as f64).exp2().ceil() as usize + 1;
        let (mut t, mut s) = (C::one(), C::zero());
        crate::gamma::powers(&C::from(n), k, |_, v| {
            t = &t * z;
            s = &s + &(&t * v);
        });
        let e = Real::from(k as i64).powi(1 - n).abs_up();
        return if exhausted() { C::unknown() } else { s.plus_error_like(e, z.is_real()) };
    }
    let l = z.abs_up().log2();
    if l < -0.75 {
        return li_series(&C::from(n), z);
    }
    if l > 0.75 {
        // Li_n(z) + (-1)^n Li_n(1/z) = -(2 pi i)^n/n! B_n(1/2 + log(-z)/(2 pi i)) (DLMF 25.12.4 and Jonquiere)
        if n > 4000 {
            return C::unknown();
        }
        let tpi = C::new(Real::zero(), pi().mul_2k(1));
        let x = &(&(-z).ln() / &tpi) + &C::frac(1, 2);
        let b = &(&bernoulli_poly(n, &x) * &tpi.powi(n)) / &C::real(Real::int(&Int::factorial(n as u64)));
        let r = li_int(n, &z.inv());
        // 1/z lies on the other side of the axis but inside the unit disc, where nothing jumps.
        return if n % 2 == 0 { -(&b + &r) } else { &r - &b };
    }
    if z.re.is_neg() && z.im.abs_up().shl(1) < z.re.abs_low() {
        // Near the negative axis: 2^(1-n) Li_n(z^2) - Li_n(-z), both close to the positive axis.
        return &li_int(n, &z.sqr()).mul_2k(1 - n) - &li_int(n, &-z);
    }
    li_log(n, z)
}
fn bernoulli_poly(n: i64, x: &C) -> C {
    let Some(b) = bernoulli((n as usize / 2).max(1)) else { return C::unknown() };
    // sum C(n,k) B_k x^(n-k), Horner in x
    let (mut s, mut c) = (C::zero(), Int::ONE);
    for k in 0..=n {
        s = &s * x;
        let bk = match k {
            0 => Some(Real::one()),
            1 => Some(Real::frac(-1, 2)),
            _ if k % 2 == 1 => None,
            _ => b.get(k as usize / 2 - 1).map(|(p, q)| Real::ratio(p, q)).or(Some(Real::unknown())),
        };
        if let Some(v) = bk {
            s = &s + &C::real(&v * &Real::int(&c));
        }
        c = &c * &Int::from(n - k) / Int::from(k + 1);
        if exhausted() {
            return C::unknown();
        }
    }
    s
}
/// L^(n-1)/(n-1)! (H_{n-1} - log(-L)) + sum_{k != n-1} zeta(n-k) L^k/k! with L = log z, |L| < 2 pi.
/// For j = k - n >= 0, |zeta(-j)| <= 4 j!/(2 pi)^(j+1), so terms are below
/// 4 |L|^k (k-n)!/(k! (2 pi)^(k-n+1)) and shrink at least by |L|/(2 pi).
fn li_log(n: i64, z: &C) -> C {
    let p = prec() as f64;
    let l = z.ln();
    let real = l.is_real() && l.re.is_neg();
    let c = l.abs_up().div(Mag::from_f64(6.2831));
    let gap = Mag::pow2(0).sub_dn(c);
    if gap < Mag::pow2(-3) {
        return C::unknown();
    }
    let (mut t, mut s, mut k) = (C::one(), C::zero(), 0i64);
    let ml = (-&l).ln();
    loop {
        let v = if k == n - 1 { &t * &(&C::real(crate::gamma::harmonic(n - 1)) - &ml) } else { &t * &zeta(&C::from(n - k)) };
        s = &s + &v;
        k += 1;
        t = (&t * &l).div_i(k);
        if exhausted() || !s.is_finite() {
            return C::unknown();
        }
        if k >= n {
            // log2 of (k-n)! 4/(2 pi)^(k-n+1), rounded up
            let j = k - n;
            let f = (1..=j).fold(2.0, |a, i| a + (i as f64).log2()) - (j + 1) as f64 * 2.6514;
            let e = t.abs_up().mul(Mag::pow2(f.ceil() as i64)).div(gap);
            if e.log2() < (s.abs_up().log2() - p).max(s.radius().log2() - 4.0) {
                return s.plus_error_like(e, real);
            }
        }
    }
}
/// Any order: Li_s(z) = Gamma(1-s)/(2 pi)^(1-s) (i^(1-s) zeta(1-s, x) + i^(s-1) zeta(1-s, 1-x)),
/// x = 1/2 + log(-z)/(2 pi i) (DLMF 25.13.3 rearranged).
fn li_general(s: &C, z: &C) -> C {
    if z.abs_up().log2() < -0.4 {
        return li_series(s, z);
    }
    if touches_int(s) {
        return C::unknown();
    }
    let tpi = C::new(Real::zero(), pi().mul_2k(1));
    let y = &(-z).ln() / &tpi;
    let half = C::frac(1, 2);
    let t = &(&C::one() - s);
    let (sn, cs) = t.mul_2k(-1).sin_cos_pi();
    let rot = &cs + &sn.mul_im();
    let back = &cs - &sn.mul_im();
    let a = &rot * &hurwitz(t, &(&half + &y));
    let b = &back * &hurwitz(t, &(&half - &y));
    &(&gamma(t) * &(-(t * &C::real(pi().mul_2k(1).ln()))).exp()) * &(&a + &b)
}

/// Jacobi theta functions theta_a(z, q), |q| < 1, with q^(1/4) principal.
/// Consecutive terms from n on shrink at least by |q|^(2n+1) e^(2|Im z|).
pub fn theta(a: i64, z: &C, q: &C) -> C {
    let p = prec() as f64;
    // q^(1/4) is real only when no part of q is negative.
    let real = z.is_real() && q.is_real() && (a > 2 || q.is_zero() || q.re.is_pos());
    let qu = q.abs_up();
    if !(qu < Mag::pow2(0)) {
        return C::unknown();
    }
    let odd = a <= 2;
    let grow = z.im.abs_up().shl(1).expm1().add(Mag::pow2(0));
    let (q2, mut s, mut n) = (q.sqr(), if odd { C::zero() } else { C::one() }, 0i64);
    // Terms q^(n(n+1)) for theta_1, theta_2; q^(n^2) for theta_3, theta_4.
    let mut w = if odd { C::one() } else { q.clone() };
    let mut step = if odd { q2.clone() } else { q * &q2 };
    loop {
        let m = if odd { 2 * n + 1 } else { 2 * n + 2 };
        let arg = z.mul_i(m);
        let (sn, cs) = arg.sin_cos();
        let f = if a == 1 { sn } else { cs };
        let neg = matches!(a, 1) && n % 2 == 1 || a == 4 && n % 2 == 0;
        let v = (&w * &f).mul_2k(1);
        s = if neg { &s - &v } else { &s + &v };
        w = &w * &step;
        step = &step * &q2;
        n += 1;
        // Bound of the next term: 2 |w| e^(m |Im z|); the ratio afterwards is at most c.
        let m = if odd { 2 * n + 1 } else { 2 * n + 2 };
        let e = w.abs_up().shl(1).mul(z.im.abs_up().mul(Real::from(m).abs_up()).expm1().add(Mag::pow2(0)));
        let c = qu.pow(2 * n as u64 + 1).mul(grow);
        let gap = Mag::pow2(0).sub_dn(c);
        if exhausted() || !s.is_finite() {
            return C::unknown();
        }
        if gap > Mag::pow2(-3) {
            let e = e.div(gap);
            if e.log2() < (s.abs_up().log2() - p).max(s.radius().log2() - 4.0) || e.is_zero() {
                let s = s.plus_error_like(e, real);
                return (if odd { &s * &q.sqrt().sqrt() } else { s }).real_if(real);
            }
        }
    }
}
