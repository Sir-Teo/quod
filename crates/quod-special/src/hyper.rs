//! Hypergeometric functions.
//!
//! * `pfq`: the convergent series, tail bounded by a geometric series (Johansson, "Computing
//!   hypergeometric functions rigorously", 2016, section 2).
//! * `u_star`: the asymptotic series of the Tricomi function U, with the error bound derived below.
//! * 2F1 anywhere: linear transformations (DLMF 15.8), or, when those degenerate, analytic
//!   continuation by rigorously bounded Taylor steps of the differential equation.
use crate::gamma::{gamma, rgamma};
use crate::mag::Mag;
use crate::{exhausted, prec, Complex, Real};

type C = Complex;

/// Upper bound for |a + k| / |b + k| over all k >= n (needs Re b + n > 0): 1 + |a - b|/(Re b + n).
fn ratio_bound(a: &C, b: &C, n: i64) -> Mag {
    let low = b.re.add_i(n);
    if !low.is_pos() {
        return Mag::INF;
    }
    let d = a - b;
    if d.is_zero() { Mag::pow2(0) } else { Mag::pow2(0).add(d.abs_up().div(low.abs_low())) }
}

/// Sum over k of (a1)_k ... (ap)_k / ((b1)_k ... (bq)_k) z^k / k!.
///
/// Tail bound: once term N is the first one left out, consecutive terms shrink at least by
/// c = |z| prod(1 + |a_i - b_i|/(Re b_i + N)) / prod(rest), so the rest is below |t_N|/(1 - c).
pub fn pfq(a: &[C], b: &[C], z: &C) -> C {
    let p = prec() as f64;
    let (mut t, mut s, mut k) = (C::one(), C::one(), 0i64);
    let one = C::one();
    let mut pairs: Vec<&C> = b.iter().collect();
    pairs.push(&one);
    let zu = z.abs_up();
    let real = z.is_real() && a.iter().chain(b).all(|x| x.is_real());
    loop {
        let mut n = z.clone();
        for x in a {
            n = &n * &x.add_i(k);
        }
        if n.is_zero() {
            return s; // the series terminates
        }
        let mut d = C::from(k + 1);
        for x in b {
            d = &d * &x.add_i(k);
        }
        t = &(&t * &n) / &d;
        k += 1;
        if exhausted() || !t.is_finite() {
            return C::unknown();
        }
        let tl = t.abs_up();
        if tl.log2() < (s.re.log2_f64().max(s.im.log2_f64()) - p).max(s.radius().log2() - 4.0) {
            let mut c = zu;
            for (i, y) in pairs.iter().enumerate() {
                c = c.mul(match a.get(i) {
                    Some(x) => ratio_bound(x, y, k),
                    None => {
                        let low = y.re.add_i(k);
                        if low.is_pos() { Mag::pow2(0).div(low.abs_low()) } else { Mag::INF }
                    }
                });
            }
            let gap = Mag::pow2(0).sub_dn(c);
            if c < Mag::pow2(0) && gap > Mag::pow2(-7) {
                return s.plus_error_like(tl.div(gap), real);
            }
        }
        s = &s + &t;
    }
}

/// z^a U(a, b, z) from its asymptotic series, or None if |z| is too small for this precision.
///
/// U*(z) = sum_{k<n} (a)_k (a-b+1)_k / k! (-z)^-k + e_n. With c = b - a - 1 and
/// U = 1/Gamma(a) int e^(-zt) t^(a-1) (1+t)^c dt along a ray of angle phi, Taylor's theorem bounds
/// the remainder of (1+t)^c by |(-c)_n|/n! |t|^n cos(w)^(Re c - n) e^(|Im c| pi) when n >= Re c,
/// where w = max(0, |phi| - pi/2). Choosing |phi| = |arg z| up to pi/2 and splitting the excess
/// evenly beyond that gives, for n >= max(Re c, 1 - Re a) and |arg z| <= pi,
///   |e_n| <= |term n| * g^(-(2n + Re(a - c))/2) * e^(pi(5/2 |Im a| + |Im c|)),
/// with g = 1 if Re z >= 0 and g = (1 + |Im z|/|z|)/2 otherwise.
pub fn u_star(a: &C, b: &C, z: &C) -> Option<C> {
    let p = prec() as f64;
    if a.radius().max(b.radius()) > Mag::pow2(-8) || !z.is_finite() {
        return None;
    }
    let g = if z.re.is_neg() || z.re.contains_zero() && !z.re.is_zero() {
        // Floating-point logarithms this large are too coarse for the margin below.
        let coarse = !(z.abs_up().log2().abs() < 1e9);
        if coarse && z.im.contains_zero() && !z.im.is_zero() {
            return None;
        }
        // A ball across the negative axis may continue analytically past arg z = pi.
        let s = if coarse {
            0.0
        } else if z.im.contains_zero() && !z.im.is_zero() {
            -(z.im.abs_up().log2() - z.abs_low().log2()).exp2()
        } else {
            (z.im.abs_low().log2() - z.abs_up().log2()).exp2()
        };
        // Rounded down through a floating-point margin.
        (1.0 + s) / 2.0 * (1.0 - 1e-6)
    } else {
        1.0
    };
    // The smallest term is about e^(-|z| g); do not start a hopeless sum.
    if !(g > 0.25) {
        return None;
    }
    let l2 = z.abs_low().log2();
    if l2 < 60.0 && l2.exp2() * g * 1.4427 < p * 0.98 {
        return None;
    }
    let (a1, zi) = (&(a - b).add_i(1), &-z.inv());
    let g_inv = Mag::from_f64(1.0 / g);
    let (af, cf) = (a.re.to_f64(), b.re.to_f64() - a.re.to_f64() - 1.0);
    let nmin = cf.max(1.0 - af).max(1.0).ceil() + 1.0;
    if nmin > 1e7 || !((af - cf).abs() < 1e9) {
        return None;
    }
    let im = a.im.abs_up().shl(1).add(a.im.abs_up().shl(-1)).add((&b.im - &a.im).abs_up());
    let ef = Mag::pow2(0).add(im.mul(Mag::from_f64(3.1416)).expm1());
    let real = z.is_real() && a.is_real() && b.is_real();
    let (mut t, mut s, mut k) = (C::one(), C::one(), 0i64);
    let mut best = f64::INFINITY;
    loop {
        t = &(&t * &(&a.add_i(k) * &a1.add_i(k))) * zi;
        t = t.div_i(k + 1);
        if t.is_zero() {
            return Some(s);
        }
        if exhausted() || !t.is_finite() {
            return None;
        }
        k += 1;
        let l = t.abs_up().log2();
        let n = k as f64;
        // The exponent n + (Re a - Re c)/2 rounded up.
        let up = (n + (af - cf) / 2.0).ceil().max(0.0) as u64 + 1;
        if n >= nmin {
            let e = t.abs_up().mul(ef).mul(if g == 1.0 { Mag::pow2(0) } else { g_inv.pow(up) });
            if e.log2() < -p + s.abs_up().log2().min(0.0) {
                // For complex z the ray integrals are complex even when parameters are real.
                return Some(s.plus_error_like(e, real && g == 1.0));
            }
            let m = e.log2();
            if m > best + 12.0 {
                return None;
            }
            best = best.min(m);
        } else if l > 40.0 * p {
            return None;
        }
        s = &s + &t;
    }
}

fn all_real(v: &[&C]) -> bool {
    v.iter().all(|x| x.is_real())
}
/// Is z at most a non-positive integer (exactly)?
pub fn nonpos_int(z: &C) -> Option<i64> {
    z.as_i64().filter(|n| *n <= 0)
}

/// Does the ball contain an integer?
pub fn touches_int(z: &C) -> bool {
    z.im.contains_zero()
        && z.re.mid_floor().is_none_or(|n| {
            let d = &z.re - &Real::int(&n);
            d.contains_zero() || d.add_i(-1).contains_zero()
        })
}

/// Kummer's function 1F1(a; b; z).
pub fn f11(a: &C, b: &C, z: &C) -> C {
    if z.is_zero() || a.is_zero() {
        return C::one();
    }
    let ba = b - a;
    if ba.is_zero() {
        return z.exp();
    }
    if nonpos_int(a).is_some() {
        return pfq(&[a.clone()], &[b.clone()], z);
    }
    let real = all_real(&[a, b, z]);
    if let Some(v) = f11_large(a, b, z) {
        return v.real_if(real);
    }
    if z.re.is_neg() {
        // Kummer's transformation avoids cancellation on the left.
        return &z.exp() * &pfq(&[ba], &[b.clone()], &-z);
    }
    pfq(&[a.clone()], &[b.clone()], z)
}
/// DLMF 13.2.41: 1F1/Gamma(b) = e^(-+ i pi a) U(a,b,z)/Gamma(b-a) + e^(+-i pi (b-a)) e^z U(b-a,b,e^(+-i pi) z)/Gamma(a).
fn f11_large(a: &C, b: &C, z: &C) -> Option<C> {
    let ba = &(b - a);
    let (u, v) = (u_star(a, b, z)?, u_star(ba, b, &-z)?);
    // This choice of sign keeps arg(e^(+-i pi) z) in [-pi, pi].
    let up = match z.im.sign()? {
        0 => z.re.is_pos(),
        s => s < 0,
    };
    let sg = if up { 1 } else { -1 };
    let l = z.ln();
    let ipi = C::new(Real::zero(), crate::pi().mul_i(sg));
    // e^(-+i pi a) z^-a U*(a,b,z) and e^(+-i pi(b-a)) (e^(+-i pi) z)^(a-b) e^z U* = z^(a-b) e^z U*
    let x = &(&(-&(a * &(&l + &ipi))).exp() * &u) * &rgamma(ba);
    let y = &(&(z - &(ba * &l)).exp() * &v) * &rgamma(a);
    Some(&(&x + &y) * &gamma(b))
}
/// 0F1(; b; z).
pub fn f01(b: &C, z: &C) -> C {
    if z.is_zero() {
        return C::one();
    }
    // 0F1(;b;z) = e^(-2w) 1F1(b - 1/2; 2b - 1; 4w) with w = sqrt z (DLMF 13.6.9)
    if z.abs_low().log2() * 0.5 + 2.0 > (prec() as f64 * 0.6).log2() {
        let w = z.sqrt();
        let b2 = b.mul_2k(1).add_i(-1);
        if nonpos_int(&b2).is_none() {
            if let Some(v) = f11_large(&(b - &C::frac(1, 2)), &b2, &w.mul_2k(2)) {
                return (&(-w.mul_2k(1)).exp() * &v).real_if(all_real(&[b, z]));
            }
        }
    }
    pfq(&[], &[b.clone()], z)
}

/// Gauss's 2F1(a, b; c; z), principal branch; on the cut z > 1 the value from below, as in
/// Mathematica. At z = 1 it needs Re(c - a - b) > 0.
pub fn f21(a: &C, b: &C, c: &C, z: &C) -> C {
    if z.is_zero() || a.is_zero() || b.is_zero() {
        return C::one();
    }
    let real = all_real(&[a, b, c, z]) && (Real::one() - &z.re).sign().is_some_and(|s| s >= 0);
    f21_go(a, b, c, z).real_if(real)
}
fn f21_go(a: &C, b: &C, c: &C, z: &C) -> C {
    let series = |a: &C, b: &C, c: &C, z: &C| pfq(&[a.clone(), b.clone()], &[c.clone()], z);
    if nonpos_int(a).is_some() || nonpos_int(b).is_some() {
        return series(a, b, c, z);
    }
    let one = C::one();
    let (ca, cb, w) = (&(c - a), &(c - b), &(&one - z));
    let cab = &(ca - b);
    if w.is_zero() {
        // Gauss's theorem
        if !cab.re.is_pos() {
            return C::unknown();
        }
        return &(&gamma(c) * &gamma(cab)) * &(&rgamma(ca) * &rgamma(cb));
    }
    if ca.is_zero() || cb.is_zero() {
        let e = if ca.is_zero() { b } else { a };
        return w.pow(&-e);
    }
    if nonpos_int(ca).is_some() || nonpos_int(cb).is_some() {
        // Euler: a polynomial times a power
        return &w.pow(cab) * &series(ca, cb, c, z);
    }
    let size = |x: &C| x.abs_up().log2();
    let (l0, lw) = (size(z), size(w));
    let lim = -0.4; // about 0.76
    if l0 <= lim {
        return series(a, b, c, z);
    }
    if l0 - lw <= lim {
        // Pfaff: (1-z)^-a 2F1(a, c-b; c; z/(z-1))
        return &w.pow(&-a) * &series(a, cb, c, &-(z / w));
    }
    let apart = |x: &C| !touches_int(x);
    let conn = |g1: C, x1: C, f1: C, g2: C, x2: C, f2: C| &(&(&g1 * &x1) * &f1) + &(&(&g2 * &x2) * &f2);
    let ab = &(a - b);
    if -l0 <= lim && apart(ab) {
        // 15.8.2, with the inner functions evaluated at 1/z
        let (zi, m) = (z.inv(), &-z);
        let g = &gamma(c);
        return conn(
            &(&(g * &gamma(&-ab)) * &rgamma(b)) * &rgamma(ca), m.pow(&-a), series(a, &(a - c).add_i(1), &ab.add_i(1), &zi),
            &(&(g * &gamma(ab)) * &rgamma(a)) * &rgamma(cb), m.pow(&-b), series(b, &(b - c).add_i(1), &(-ab).add_i(1), &zi),
        );
    }
    if lw <= lim && apart(cab) {
        // 15.8.4
        let g = &gamma(c);
        return conn(
            &(&(g * &gamma(cab)) * &rgamma(ca)) * &rgamma(cb), one.clone(), series(a, b, &(-cab).add_i(1), w),
            &(&(g * &gamma(&-cab)) * &rgamma(a)) * &rgamma(b), w.pow(cab), series(ca, cb, &cab.add_i(1), w),
        );
    }
    f21_walk(a, b, c, z)
}

/// Continuation along a path by Taylor steps.
///
/// At a point u the solution f(u + h) = sum f_n h^n of z(1-z)f'' + (c - (a+b+1)z)f' - abf = 0 obeys
///   D(n+1)(n+2) f_{n+2} = -((1-2u)n + c - (a+b+1)u)(n+1) f_{n+1} + (n+a)(n+b) f_n,  D = u(1-u).
/// If |f_n| <= M R^-n holds for two consecutive n and A R + B R^2 <= 1, where A and B bound the
/// scaled coefficients from there on, it holds for all later n, which bounds the tail.
fn f21_walk(a: &C, b: &C, c: &C, z: &C) -> C {
    let (zx, zy) = z.to_f64();
    let r = zx.hypot(zy);
    if !r.is_finite() || !z.is_finite() {
        return C::unknown();
    }
    let below = match z.im.sign() {
        Some(s) => s < 0 || s == 0 && zx > 1.0,
        None if zx < 1.0 && !(Real::one() - &z.re).contains_zero() => false,
        None => return C::unknown(),
    };
    let s = if below { -1.0 } else { 1.0 };
    let (mut x, mut y) = if r > 1.0 && zx > 0.0 { (0.0, 0.5 * s) } else { (0.5 * zx / r, 0.5 * zy / r) };
    let pt = |x: f64, y: f64| C::new(Real::f64(x), Real::f64(y));
    let u0 = pt(x, y);
    let s2 = |a: &C, b: &C, c: &C| pfq(&[a.clone(), b.clone()], &[c.clone()], &u0);
    let mut f = s2(a, b, c);
    let mut d = &(&(a * b) / c) * &s2(&a.add_i(1), &b.add_i(1), &c.add_i(1));
    let (mut z, mut c, mut zx, mut zy, mut flipped) = (z.clone(), c.clone(), zx, zy, false);
    let lnr = |x: f64, y: f64| {
        // Largest R with |1-2u| R + R^2 <= |u(1-u)| (floating point; checked rigorously later).
        let dd = x.hypot(y) * (1.0 - x).hypot(y);
        let q = (1.0 - 2.0 * x).hypot(2.0 * y);
        (2.0 * dd / (q + (q * q + 4.0 * dd).sqrt())) * 0.9
    };
    loop {
        if !flipped && (1.0 - x).hypot(y) < 0.5 {
            // In w = 1 - z the equation keeps its form with c replaced by a + b - c + 1, and points
            // close to the singularity keep their relative accuracy.
            flipped = true;
            z = &C::one() - &z;
            c = (&(a + b) - &c).add_i(1);
            d = -d;
            (x, y) = (1.0 - x, -y);
            (zx, zy) = z.to_f64();
        }
        let cap = lnr(x, y);
        let (dx, dy) = (zx - x, zy - y);
        let dist = dx.hypot(dy);
        let last = dist <= 0.5 * cap;
        let u = pt(x, y);
        let h = if last {
            &z - &u
        } else {
            // Short dyadic step, so that u + h stays exact.
            let k = 0.45 * cap / dist;
            let (nx, ny) = (x + k * dx, y + k * dy);
            if (nx, ny) == (x, y) {
                return C::unknown();
            }
            (x, y) = (nx, ny);
            &pt(nx, ny) - &u
        };
        (f, d) = f21_step(a, b, &c, &u, &h, &f, &d, cap);
        if !f.is_finite() || exhausted() {
            return C::unknown();
        }
        if last {
            return f;
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn f21_step(a: &C, b: &C, c: &C, u: &C, h: &C, f0: &C, f1: &C, cap: f64) -> (C, C) {
    let one = C::one();
    let di = (u * &(&one - u)).inv();
    let e1 = &one - &u.mul_2k(1);
    let e0 = c - &(&(a + b).add_i(1) * u);
    let hu = h.abs_up();
    // The Taylor radius used by the bound, with a margin that vanishes for large n.
    let (rad, rad_low) = (Mag::from_f64(cap), Mag::from_f64(cap * (1.0 - 1e-6)));
    let q = hu.div(rad_low); // slightly above |h|/R
    let gap = Mag::pow2(0).sub_dn(q);
    if gap < Mag::pow2(-4) {
        return (C::unknown(), C::unknown());
    }
    let (mut p, mut q0, mut hn) = (f0.clone(), f1.clone(), h.clone()); // f_n, f_{n+1}, h^(n+1)
    let (mut f, mut d) = (&p + &(&q0 * h), q0.clone());
    let mut n = 0i64;
    let bits = prec() as f64;
    loop {
        let t = &(&(&a.add_i(n) * &b.add_i(n)) * &p) - &(&(&e1.mul_i(n) + &e0) * &q0).mul_i(n + 1);
        let t = &(&t * &di) / &C::from((n + 1) * (n + 2));
        p = std::mem::replace(&mut q0, t);
        n += 1;
        // Now p = f_n, q0 = f_{n+1}, hn = h^n.
        let dt = &q0.mul_i(n + 1) * &hn;
        d = &d + &dt;
        let hn1 = &hn * h;
        let ft = &q0 * &hn1;
        f = &f + &ft;
        hn = hn1;
        if exhausted() || !f.is_finite() || !d.is_finite() {
            return (C::unknown(), C::unknown());
        }
        let small = |t: &C, s: &C| t.abs_up().log2() < (s.abs_up().log2() - bits).max(s.radius().log2() - 4.0);
        if n < 8 || !(small(&ft, &f) && small(&dt, &d)) {
            continue;
        }
        let ni = Mag::pow2(0).div(Real::from(n).abs_low());
        let o = Mag::pow2(0);
        let dm = di.abs_up();
        let aa = e1.abs_up().add(e0.abs_up().mul(ni)).mul(dm);
        let bb = o.add(a.abs_up().mul(ni)).mul(o.add(b.abs_up().mul(ni))).mul(dm);
        if aa.mul(rad).add(bb.mul(rad.mul(rad))) > o {
            continue;
        }
        // M q^(n+2)/(1-q) and its derivative, M = max(|f_n| R^n, |f_{n+1}| R^(n+1)).
        let m = p.abs_up().mul(rad.pow(n as u64)).max(q0.abs_up().mul(rad.pow(n as u64 + 1)));
        let k = n as u64 + 2;
        let tail = m.mul(q.pow(k)).div(gap);
        let kk = Mag::from_f64(k as f64 + 1.0);
        let dtail = m.mul(q.pow(k - 1)).mul(kk).div(gap).div(gap).div(rad_low);
        return (f.plus_error(tail), d.plus_error(dtail));
    }
}
