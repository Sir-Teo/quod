//! Numerical roots to full double precision: all roots of a polynomial, certified by
//! disjoint inclusion disks, and real roots of other functions, certified by a change of
//! sign in interval arithmetic.
use crate::arith::*;
use crate::numeric::{self, C};
use quod_expr::Expr;
use quod_num::{work, Ball, Int, Rat};

fn cadd(a: C, b: C) -> C {
    numeric::c(a.re + b.re, a.im + b.im)
}
fn csub(a: C, b: C) -> C {
    numeric::c(a.re - b.re, a.im - b.im)
}
fn cmul(a: C, b: C) -> C {
    numeric::c(a.re * b.re - a.im * b.im, a.re * b.im + a.im * b.re)
}
fn cinv(a: C) -> C {
    let d = a.re * a.re + a.im * a.im;
    numeric::c(a.re / d, -a.im / d)
}
/// A complex number with p fractional bits.
#[derive(Clone, PartialEq)]
struct Fix(Int, Int);
type CBall = (Ball, Ball);
fn bmul(a: &CBall, b: &CBall) -> CBall {
    (a.0.mul(&b.0).sub(&a.1.mul(&b.1)), a.0.mul(&b.1).add(&a.1.mul(&b.0)))
}
/// Upper and lower bound for |z|, in units of 2^-p.
fn size(z: &CBall) -> (Int, Int) {
    let m = (&z.0.mid * &z.0.mid + &z.1.mid * &z.1.mid).root(2);
    let r = &z.0.rad + &z.1.rad + Int::ONE;
    (&m + &r, (&m - &r).max(Int::ZERO))
}
/// a / b as floats, scaled so that neither overflows.
fn ratio(a: &Fix, b: &Fix) -> C {
    let s = b.0.bits().max(b.1.bits()).saturating_sub(500);
    let g = |x: &Int| x.shr(s).to_f64();
    let (n, d) = (numeric::c(g(&a.0), g(&a.1)), numeric::c(g(&b.0), g(&b.1)));
    let k = d.re.abs().max(d.im.abs());
    cmul(numeric::c(n.re / k, n.im / k), cinv(numeric::c(d.re / k, d.im / k)))
}
fn log2(x: &Int) -> f64 {
    let s = x.bits().saturating_sub(60);
    x.abs().shr(s).to_f64().log2() + s as f64
}
/// Starting points on circles whose radii come from the Newton polygon of the coefficients.
fn starts(c: &[Int]) -> Vec<(f64, f64)> {
    let pts: Vec<(usize, f64)> = c.iter().enumerate().filter(|t| !t.1.is_zero()).map(|(k, v)| (k, log2(v))).collect();
    let mut hull: Vec<(usize, f64)> = vec![];
    for p in pts {
        while hull.len() >= 2 {
            let (a, b) = (hull[hull.len() - 2], hull[hull.len() - 1]);
            if (b.1 - a.1) * (p.0 - a.0) as f64 <= (p.1 - a.1) * (b.0 - a.0) as f64 { hull.pop(); } else { break }
        }
        hull.push(p);
    }
    let mut out = vec![];
    for w in hull.windows(2) {
        let m = w[1].0 - w[0].0;
        let r = (w[0].1 - w[1].1) / m as f64; // log2 of the radius
        out.extend((0..m).map(|j| (r, 2.0 * std::f64::consts::PI * j as f64 / m as f64 + 0.7 + w[0].0 as f64)));
    }
    out
}
/// Simultaneous (Aberth) iteration in floating point, on the polynomial scaled to unit size.
fn float_stage(c: &[Int]) -> (f64, Vec<C>) {
    let n = c.len() - 1;
    let l: Vec<f64> = c.iter().map(|v| if v.is_zero() { f64::NEG_INFINITY } else { log2(v) }).collect();
    let s = (l[0] - l[n]) / n as f64;
    let top = l.iter().enumerate().map(|(k, v)| v + s * k as f64).fold(f64::MIN, f64::max);
    let a: Vec<f64> = l.iter().enumerate().map(|(k, v)| (v + s * k as f64 - top).exp2() * c[k].signum() as f64).collect();
    // p'/p, through the reversed polynomial outside the unit circle
    let slope = |z: C| {
        let big = z.abs() > 1.0;
        let w = if big { cinv(z) } else { z };
        let (mut p, mut d) = (numeric::c(0.0, 0.0), numeric::c(0.0, 0.0));
        for k in 0..=n {
            d = cadd(cmul(d, w), p);
            p = cadd(cmul(p, w), numeric::c(a[if big { k } else { n - k }], 0.0));
        }
        if p.abs() == 0.0 {
            return None;
        }
        let q = cmul(d, cinv(p));
        Some(if big { cmul(w, csub(numeric::c(n as f64, 0.0), cmul(w, q))) } else { q })
    };
    let mut z: Vec<C> = starts(c).into_iter().map(|(r, t)| {
        let r = (r - s).clamp(-500.0, 500.0).exp2();
        numeric::c(r * t.cos(), r * t.sin())
    }).collect();
    for _ in 0..400 {
        if !work::spend(4 * (n * n) as u64) {
            break;
        }
        let mut mv = 0.0f64;
        for k in 0..n {
            let Some(q) = slope(z[k]) else { continue };
            let sum = (0..n).filter(|&j| j != k).fold(numeric::c(0.0, 0.0), |a, j| cadd(a, cinv(csub(z[k], z[j]))));
            let st = cinv(csub(q, sum));
            if st.finite() {
                z[k] = csub(z[k], st);
                mv = mv.max(st.abs() / z[k].abs().max(1e-300));
            }
        }
        if mv < 1e-14 {
            break;
        }
    }
    (s, z)
}
/// x * f, for a float f of moderate size.
fn scale(x: &Int, f: f64) -> Int {
    let k = Int::from((f * 2f64.powi(50)).clamp(-9e18, 9e18) as i64);
    (x * &k).shr(50)
}
/// All roots of a squarefree polynomial (coefficients lowest first), correctly rounded or
/// nearly so. Real roots are exactly real and the others come in exact conjugate pairs.
/// The flag says that isolating disks proved the list complete; None if nothing usable was found.
pub fn polynomial(cs: &[Rat]) -> Option<(Vec<C>, bool)> {
    let l = cs.iter().fold(Int::ONE, |a, r| a.lcm(r.den()));
    let mut c: Vec<Int> = cs.iter().map(|r| r.num() * &(&l / r.den())).collect();
    let zeros = c.iter().take_while(|v| v.is_zero()).count();
    c.drain(..zeros);
    let n = c.len().checked_sub(1)?;
    let mut out = vec![numeric::c(0.0, 0.0); zeros.min(1)];
    if n == 0 {
        return Some((out, zeros <= 1));
    }
    let (s, z) = float_stage(&c);
    let even = c.iter().skip(1).step_by(2).all(|v| v.is_zero());
    // Enough fractional bits to resolve the smallest root
    let low = starts(&c).iter().map(|t| t.0).fold(0.0, f64::min);
    let mut p = 128 + (-low) as usize;
    let to_fix = |z: &C, p: usize| {
        let g = |v: f64| Rat::from_f64(if v.is_finite() { v } else { 0.0 }).map_or(Int::ZERO, |r| {
            let e = s.floor();
            let r = r * Rat::from_f64((s - e).exp2()).unwrap();
            let sh = p as i64 + e as i64;
            if sh >= 0 { &r.num().shl(sh as usize) / r.den() } else { r.num() / &r.den().shl(-sh as usize) }
        });
        Fix(g(z.re), g(z.im))
    };
    let mut z: Vec<Fix> = z.iter().map(|t| to_fix(t, p)).collect();
    for _ in 0..if n > 150 { 1 } else { 6 } {
        if n <= 150 {
            aberth(&c, &mut z, p);
        }
        // What a stopped search leaves is thrown away.
        if work::stopped() {
            return None;
        }
        if let Some(r) = certify(&c, &z, p, even) {
            out.extend(r);
            sort(&mut out);
            return Some((out, zeros <= 1));
        }
        z.iter_mut().for_each(|t| *t = Fix(t.0.shl(p), t.1.shl(p)));
        p *= 2;
    }
    // Not certified: usable only as rough values.
    let (s, z) = float_stage(&c);
    let k = s.exp2();
    out.extend(z.iter().map(|t| numeric::c(t.re * k, if t.im.abs() < 1e-11 * t.abs() { 0.0 } else { t.im * k })));
    sort(&mut out);
    if out.iter().all(|t| t.finite()) { Some((out, false)) } else { None }
}
fn sort(z: &mut [C]) {
    // Conjugate pairs have equal real parts, so they end up next to each other.
    z.sort_by(|a, b| a.re.total_cmp(&b.re).then(a.im.abs().total_cmp(&b.im.abs())).then(a.im.total_cmp(&b.im)));
}
/// Aberth steps in fixed point until the updates vanish.
fn aberth(c: &[Int], z: &mut [Fix], p: usize) {
    let n = c.len() - 1;
    // Floating-point copies serve all but the closest pairs of roots.
    let unit = 2f64.powi(p.min(1000) as i32);
    let float = |a: &Fix| if p <= 1000 { numeric::c(a.0.to_f64() / unit, a.1.to_f64() / unit) } else { numeric::c(f64::NAN, 0.0) };
    let mut approx: Vec<C> = z.iter().map(float).collect();
    let mul = |a: &Fix, b: &Fix| Fix((&a.0 * &b.0 - &a.1 * &b.1).shr(p), (&a.0 * &b.1 + &a.1 * &b.0).shr(p));
    for _ in 0..60 {
        let mut done = true;
        for k in 0..n {
            let words = (p / 64 + 1) as u64;
            if !work::spend(n as u64 * (100 + 8 * words * words)) {
                return;
            }
            let (mut v, mut d) = (Fix(Int::ZERO, Int::ZERO), Fix(Int::ZERO, Int::ZERO));
            for a in c.iter().rev() {
                d = mul(&d, &z[k]);
                d = Fix(&d.0 + &v.0, &d.1 + &v.1);
                v = mul(&v, &z[k]);
                v.0 = &v.0 + &a.shl(p);
            }
            let m = &d.0 * &d.0 + &d.1 * &d.1;
            if m.is_zero() {
                z[k].0 = &z[k].0 + &Int::ONE.shl(p / 2);
                done = false;
                continue;
            }
            // Newton step w = v/d, corrected by the pull of the other roots
            let w = Fix(&(&v.0 * &d.0 + &v.1 * &d.1).shl(p) / &m, &(&v.1 * &d.0 - &v.0 * &d.1).shl(p) / &m);
            let mut t = numeric::c(1.0, 0.0);
            let wf = float(&w);
            for j in (0..n).filter(|&j| j != k) {
                let g = csub(approx[k], approx[j]);
                if g.finite() && g.abs() > 1e-6 * approx[k].abs() && g.abs() > 1e-100 {
                    t = csub(t, cmul(wf, cinv(g)));
                    continue;
                }
                let g = Fix(&z[k].0 - &z[j].0, &z[k].1 - &z[j].1);
                if g == Fix(Int::ZERO, Int::ZERO) {
                    continue;
                }
                t = csub(t, ratio(&w, &g));
            }
            let f = cinv(t);
            let f = if f.finite() && f.abs() < 1000.0 { f } else { numeric::c(1.0, 0.0) };
            let st = Fix(scale(&w.0, f.re) - scale(&w.1, f.im), scale(&w.0, f.im) + scale(&w.1, f.re));
            let big = st.0.bits().max(st.1.bits());
            done &= big + 80 < z[k].0.bits().max(z[k].1.bits()) || big <= 8;
            z[k] = Fix(&z[k].0 - &st.0, &z[k].1 - &st.1);
            approx[k] = float(&z[k]);
        }
        if done {
            return;
        }
    }
}
/// The disk |t - z| <= n |f(z)/f'(z)| always holds a root. If the n disks are disjoint, each
/// holds exactly one, and one whose mirror image meets no other disk holds a real root.
fn certify(c: &[Int], z: &[Fix], p: usize, even: bool) -> Option<Vec<C>> {
    let n = z.len();
    let mut rad = vec![];
    for t in z {
        let b = |x: &Int| Ball { mid: x.clone(), rad: Int::ZERO, p };
        let words = (p / 64 + 1) as u64;
        if !work::spend(c.len() as u64 * (200 + 16 * words * words)) {
            return None;
        }
        let t: CBall = (b(&t.0), b(&t.1));
        let zero = || (Ball::from_i64(0, p), Ball::from_i64(0, p));
        let (mut v, mut d) = (zero(), zero());
        for a in c.iter().rev() {
            d = bmul(&d, &t);
            d = (d.0.add(&v.0), d.1.add(&v.1));
            v = bmul(&v, &t);
            v.0 = v.0.add(&Ball::int(a, p));
        }
        let (hi, lo) = (size(&v).0, size(&d).1);
        if lo.is_zero() {
            return None;
        }
        let r = &(&hi * &Int::from(n)).shl(p) / &lo + Int::ONE;
        // Tight enough for every bit of a double
        if r.bits() + 58 > t.0.mid.bits().max(t.1.mid.bits()) {
            return None;
        }
        rad.push(r);
    }
    let apart = |a: &Fix, b: &Fix, r: &Int| {
        let (x, y) = (&a.0 - &b.0, &a.1 - &b.1);
        &x * &x + &y * &y > r * r
    };
    let mut done = vec![false; n];
    let mut out = vec![];
    let f = |x: &Int, r: &Int| if even && x.abs() <= *r { 0.0 } else { Rat::new(x.clone(), Int::ONE.shl(p)).to_f64() };
    for k in 0..n {
        if (0..k).any(|j| !apart(&z[k], &z[j], &(&rad[k] + &rad[j]))) {
            return None;
        }
        if done[k] {
            continue;
        }
        let bar = Fix(z[k].0.clone(), -&z[k].1);
        match (0..n).filter(|&j| !apart(&bar, &z[j], &(&rad[k] + &rad[j]))).collect::<Vec<_>>()[..] {
            [j] if j == k => out.push(numeric::c(f(&z[k].0, &rad[k]), 0.0)),
            [j] => {
                done[j] = true;
                let t = numeric::c(f(&z[k].0, &rad[k]), f(&z[k].1.abs(), &rad[k]));
                out.extend([numeric::c(t.re, -t.im), t]);
            }
            _ => return None,
        }
    }
    Some(out)
}

/// What a numerical search for real roots found.
pub struct Found {
    /// Exact values where one could be confirmed, otherwise decimals.
    pub roots: Vec<Expr>,
    /// Places where the function seems to touch zero without a proof that it does.
    pub touching: Vec<f64>,
    /// There were more roots than are listed.
    pub more: bool,
}
pub const RANGE: f64 = 50.0;
const MOST: usize = 40;
/// Real roots in [-RANGE, RANGE], from sign changes and from points where the graph touches zero.
pub fn search(e: &Expr, x: &Expr) -> Found {
    let mut found = Found { roots: vec![], touching: vec![], more: false };
    if e.variables().iter().any(|v| v != x) {
        return found;
    }
    let g = |t: f64| numeric::at(e, x, t);
    let n = 20_000;
    let pt = |k: i32| -RANGE + 2.0 * RANGE * k as f64 / n as f64 + 1.234e-7;
    // Where rounding may have flipped the sign, intervals decide it.
    let sample = |t: f64| g(t).map(|v| if v.abs() < 1e-12 { sign_at(e, x, t).map_or(v, |s| v.abs().max(1e-300) * s as f64) } else { v });
    let v: Vec<Option<f64>> = (0..=n).map(|k| sample(pt(k))).collect();
    let mut hits: Vec<(f64, Expr)> = vec![];
    for k in 0..n {
        let (a, b) = (pt(k), pt(k + 1));
        let (Some(fa), Some(fb)) = (v[k as usize], v[k as usize + 1]) else { continue };
        if fa == 0.0 || fa * fb < 0.0 {
            if let Some(r) = crossing(e, x, a, b, fa) {
                hits.push(r);
            }
            continue;
        }
        // Three samples of one sign with the middle one closest to zero: look for a double root.
        let Some(Some(fc)) = v.get(k as usize + 2) else { continue };
        if fb != 0.0 && fb * fc > 0.0 && fb.abs() < fa.abs() && fb.abs() <= fc.abs() {
            let r = lowest(&g, a, pt(k + 2));
            let size = fa.abs().max(fc.abs());
            if g(r).is_some_and(|v| v.abs() < (1e-7 * size.min(1.0)).max(1e-15)) {
                match exact_near(e, x, r, 1e-3) {
                    Some(q) => hits.push((r, q)),
                    None if definite_sign(e, x, r) != Some(true) => found.touching.push(r),
                    None => {}
                }
            }
        }
    }
    hits.dedup_by(|a, b| a.1 == b.1 || (a.0 - b.0).abs() < 1e-12 * (1.0 + b.0.abs()));
    if hits.len() > MOST {
        found.more = true;
        hits.sort_by(|a, b| a.0.abs().total_cmp(&b.0.abs()));
        hits.truncate(MOST);
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    found.roots = hits.into_iter().map(|h| h.1).collect();
    found
}
/// Sign of e at a point, by interval arithmetic: Some(0) only when exact.
fn sign_at(e: &Expr, x: &Expr, t: f64) -> Option<i32> {
    let r = Rat::from_f64(t)?;
    [140, 500].into_iter().find_map(|p| numeric::ball(e, &[(x.clone(), Ball::rat(&r, p))], p)?.sign())
}
/// Is e certainly nonzero of one sign on a small interval around t?
fn definite_sign(e: &Expr, x: &Expr, t: f64) -> Option<bool> {
    let w = 1e-9 * (1.0 + t.abs());
    let b = Ball::interval(&Rat::from_f64(t - w)?, &Rat::from_f64(t + w)?, 200);
    Some(numeric::ball(e, &[(x.clone(), b)], 200)?.sign().is_some_and(|s| s != 0))
}
/// The root between a and b, where e changes sign; None at a pole or a jump.
fn crossing(e: &Expr, x: &Expr, a: f64, b: f64, fa: f64) -> Option<(f64, Expr)> {
    let g = |t: f64| numeric::at(e, x, t);
    let (mut lo, mut hi) = (a, b);
    for _ in 0..80 {
        let m = (lo + hi) / 2.0;
        if m <= lo || m >= hi {
            break;
        }
        let v = g(m)?;
        if v == 0.0 {
            (lo, hi) = (m, m);
            break;
        }
        if fa.signum() * v < 0.0 { hi = m } else { lo = m }
    }
    let mut r = if fa == 0.0 { a } else { (lo + hi) / 2.0 };
    // Rounding can hide the true crossing, so confirm it with intervals and otherwise start over.
    let mut proved = false;
    if let (Some(sa), Some(sb)) = (sign_at(e, x, a), sign_at(e, x, b)) {
        if sa * sb >= 0 && sa != 0 && sb != 0 {
            return None;
        }
        let w = (r.abs() * 2f64.powi(-52)).max(1e-300);
        (lo, hi) = (r - w, r + w);
        if sa * sb < 0 && !(sign_at(e, x, lo) == Some(sa) && sign_at(e, x, hi) == Some(sb)) {
            (lo, hi) = (a, b);
            for _ in 0..90 {
                let m = (lo + hi) / 2.0;
                if m <= lo || m >= hi {
                    break;
                }
                match sign_at(e, x, m) {
                    Some(0) => (lo, hi) = (m, m),
                    Some(t) if t == sb => hi = m,
                    Some(_) => lo = m,
                    None => break,
                }
            }
        }
        r = (lo + hi) / 2.0;
        // Defined on the whole bracket means continuous there, so the change of sign is a root.
        let q = Ball::interval(&Rat::from_f64(lo)?, &Rat::from_f64(hi)?, 300);
        proved = numeric::ball(e, &[(x.clone(), q)], 300).is_some();
    }
    if let Some(q) = exact_near(e, x, r, 1e-9) {
        return Some((r, q));
    }
    let v = g(r)?.abs();
    // Without intervals: a small value, and a slope steep enough that rounding does not matter.
    let slope = || {
        let h = 1e-6 * (1.0 + r.abs());
        Some((g(r + h)? - g(r - h)?).abs() / h)
    };
    if proved || v < 1e-6 * (1.0 + r.abs()) && slope().is_some_and(|s| s > 1e-6 && v * 1e9 <= s) {
        return Some((r, Expr::real(r)));
    }
    None
}
/// Minimum of |g| on [a, b] by golden section.
fn lowest(g: &impl Fn(f64) -> Option<f64>, mut a: f64, mut b: f64) -> f64 {
    let f = |t: f64| g(t).map_or(f64::MAX, f64::abs);
    let k = 0.618_033_988_749_894_9;
    for _ in 0..60 {
        let (p, q) = (b - k * (b - a), a + k * (b - a));
        if f(p) < f(q) { b = q } else { a = p }
    }
    (a + b) / 2.0
}
/// A simple exact number near t at which e is provably zero.
fn exact_near(e: &Expr, x: &Expr, t: f64, tol: f64) -> Option<Expr> {
    let near = |v: f64| (v - t).abs() <= tol * (1.0 + t.abs());
    let mut c = vec![];
    if near(0.0) {
        c.push(i(0));
    }
    c.extend((1..=12i64).filter(|d| near((t * *d as f64).round() / *d as f64)).map(|d| q((t * d as f64).round() as i64, d)));
    c.extend(fraction(t, 1000).filter(|r| near(r.to_f64())).map(Expr::rat));
    let u = t / std::f64::consts::PI;
    c.extend((1..=12i64).filter(|d| near((u * *d as f64).round() / *d as f64 * std::f64::consts::PI)).map(|d| mul(&q((u * d as f64).round() as i64, d), &s("Pi"))));
    let mut seen: Vec<Expr> = vec![];
    for r in c {
        if !seen.contains(&r) {
            let v = subst(e, x, &r);
            if v.is_int(0) || numeric::eval(&v, &[]).is_some_and(|v| v.finite() && v.abs() < 1e-6) && quod_check::prove_zero(&v) {
                return Some(r);
            }
            seen.push(r);
        }
    }
    None
}
/// Best continued-fraction approximation with a denominator up to `most`.
fn fraction(t: f64, most: i64) -> Option<Rat> {
    let (mut p, mut q, mut v) = ((1i64, 0i64), (0i64, 1i64), t);
    for _ in 0..20 {
        let a = v.floor();
        if a.abs() > 1e9 {
            break;
        }
        let a1 = a as i64;
        let (np, nq) = (a1.checked_mul(p.0)?.checked_add(p.1)?, a1.checked_mul(q.0)?.checked_add(q.1)?);
        if nq > most {
            break;
        }
        (p, q) = ((np, p.0), (nq, q.0));
        if (v - a).abs() < 1e-12 {
            break;
        }
        v = 1.0 / (v - a);
    }
    if q.0 > 0 { Some(Rat::frac(p.0, q.0)) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn roots(c: &[i64]) -> Vec<C> {
        let (r, ok) = polynomial(&c.iter().map(|k| Rat::from(*k)).collect::<Vec<_>>()).unwrap();
        assert!(ok, "{c:?}");
        r
    }
    #[test]
    fn polynomial_roots_are_exact_to_the_last_bits() {
        // x^3 - 3x + 1 has the roots 2 cos(2 pi k/9)
        let r = roots(&[1, -3, 0, 1]);
        for (z, k) in r.iter().zip([4.0, 2.0, 1.0]) {
            assert_eq!(z.im, 0.0);
            assert!((z.re - 2.0 * (2.0 * std::f64::consts::PI * k / 9.0).cos()).abs() < 1e-15);
        }
        // x^4 + x + 1 is real, so its roots pair up exactly
        let r = roots(&[1, 1, 0, 0, 1]);
        assert!(r.chunks(2).all(|p| p[0].re == p[1].re && p[0].im == -p[1].im && p[0].im != 0.0));
        // x^4 + 3x^2 + 1 has only imaginary roots
        assert!(roots(&[1, 0, 3, 0, 1]).iter().all(|z| z.re == 0.0 && z.im != 0.0));
        // Roots thirty orders of magnitude apart: x^3 - 10^20 x + 1
        let r = polynomial(&[Rat::from(1), Rat::from(Int::from(10).pow(20)) * Rat::from(-1), Rat::zero(), Rat::from(1)]).unwrap();
        assert_eq!(r.0.iter().map(|z| z.re).collect::<Vec<_>>(), [-1e10, 1e-20, 1e10]);
    }
    #[test]
    fn clusters_are_resolved() {
        // (x - 1)^3 = 10^-30
        let mut c = [Rat::from(-1), Rat::from(3), Rat::from(-3), Rat::from(1)];
        c[0] = c[0].clone() - Rat::from(10).pow(-30);
        let (r, ok) = polynomial(&c).unwrap();
        assert!(ok);
        assert_eq!(r.iter().filter(|z| z.im == 0.0).count(), 1);
        assert!(r.iter().all(|z| ((z.re - 1.0).hypot(z.im) - 1e-10).abs() < 1e-15), "{r:?}");
    }
    fn real(t: &str) -> Vec<String> {
        search(&quod_expr::parse(t).unwrap(), &s("x")).roots.iter().map(|r| r.to_string()).collect()
    }
    #[test]
    fn real_searches() {
        assert_eq!(real("Sin[x]-x"), ["0"]);
        assert_eq!(real("Cos[x]-1+x^2/2"), ["0"]);
        assert_eq!(real("2^x-x^2")[1..], ["2", "4"]);
        assert_eq!(real("Tan[x]/x").len(), 30, "no poles");
        assert!(real("1/(x-1/3)").is_empty());
        assert_eq!(real("Cos[x]-x"), ["0.7390851332151607"]);
    }
}
