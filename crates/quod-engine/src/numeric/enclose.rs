//! Rigorous integrals: Taylor expansions whose coefficients are balls.
//!
//! On a panel with midpoint m the integrand is its Taylor polynomial at m plus a Lagrange
//! remainder, and the remainder's coefficient is enclosed over the whole panel. Every
//! rounding error is inside the balls, so the final interval contains the true integral.
use super::ball;
use crate::arith::*;
use quod_expr::Expr;
use quod_num::{Ball, Int, Rat};

const P: usize = 160;
/// Order of the remainder term; even, so that its sign on the panel is known.
const N: usize = 14;
type Jet = Vec<Ball>;

fn zero(p: usize) -> Ball {
    Ball::from_i64(0, p)
}
fn is_zero(b: &Ball) -> bool {
    b.sign() == Some(0)
}
fn over(b: &Ball, k: usize) -> Ball {
    b.mul(&Ball::rat(&Rat::frac(1, k as i64), b.p))
}
fn times_int(b: &Ball, k: i64) -> Ball {
    b.mul(&Ball::from_i64(k, b.p))
}
/// Coefficient k of the product, using only a[from..].
fn conv(a: &Jet, b: &Jet, k: usize, from: usize) -> Ball {
    let mut r = zero(a[0].p);
    for j in from..=k {
        if !is_zero(&a[j]) && !is_zero(&b[k - j]) {
            r = r.add(&a[j].mul(&b[k - j]));
        }
    }
    r
}
/// (1/k) sum_{j=1..k} j u_j w_{k-j}: coefficient k of the integral of u' w.
fn chain(u: &Jet, w: &Jet, k: usize) -> Ball {
    let mut r = zero(u[0].p);
    for j in 1..=k {
        if !is_zero(&u[j]) {
            r = r.add(&times_int(&u[j].mul(&w[k - j]), j as i64));
        }
    }
    over(&r, k)
}
fn jmul(a: &Jet, b: &Jet) -> Jet {
    (0..a.len()).map(|k| conv(a, b, k, 0)).collect()
}
fn jadd(a: &Jet, b: &Jet) -> Jet {
    a.iter().zip(b).map(|(x, y)| x.add(y)).collect()
}
fn jneg(a: &Jet) -> Jet {
    a.iter().map(|x| x.neg()).collect()
}
fn konst(c: Ball, n: usize) -> Jet {
    let z = zero(c.p);
    std::iter::once(c).chain(std::iter::repeat_n(z, n - 1)).collect()
}
fn jinv(a: &Jet) -> Option<Jet> {
    let r = a[0].inv()?;
    let mut v = vec![r.clone()];
    for k in 1..a.len() {
        v.push(zero(r.p));
        v[k] = conv(a, &v, k, 1).mul(&r).neg();
    }
    Some(v)
}
/// u^r for a constant exponent; `v0` is the value of u0^r.
fn jpow(u: &Jet, r: &Ball, v0: Ball) -> Option<Jet> {
    let u0 = u[0].inv()?;
    let mut v = vec![v0];
    for k in 1..u.len() {
        let mut t = zero(r.p);
        for j in 1..=k {
            if !is_zero(&u[j]) {
                let c = times_int(r, j as i64).sub(&Ball::from_i64((k - j) as i64, r.p));
                t = t.add(&c.mul(&u[j]).mul(&v[k - j]));
            }
        }
        v.push(over(&t, k).mul(&u0));
    }
    Some(v)
}
fn jexp(u: &Jet) -> Option<Jet> {
    if u[0].hi().shr(u[0].p) > Int::from(1000) {
        return None;
    }
    let mut v = vec![u[0].exp()?];
    for k in 1..u.len() {
        let t = chain(u, &v, k);
        v.push(t);
    }
    Some(v)
}
fn jln(u: &Jet) -> Option<Jet> {
    antider(u, &jinv(u)?, u[0].ln()?)
}
fn sincos(u: &Jet) -> (Jet, Jet) {
    let (mut s, mut c) = (vec![u[0].sin()], vec![u[0].cos()]);
    for k in 1..u.len() {
        let (a, b) = (chain(u, &c, k), chain(u, &s, k).neg());
        s.push(a);
        c.push(b);
    }
    (s, c)
}
/// The function with value v0 whose derivative is u' w.
fn antider(u: &Jet, w: &Jet, v0: Ball) -> Option<Jet> {
    Some(std::iter::once(v0).chain((1..u.len()).map(|k| chain(u, w, k))).collect())
}
/// Taylor coefficients of e, given those of x. None where e may fail to be analytic.
fn jet(e: &Expr, x: &Expr, at: &Jet) -> Option<Jet> {
    let (n, p) = (at.len(), at[0].p);
    if e == x {
        return Some(at.clone());
    }
    if !e.contains(x) {
        return Some(konst(ball(e, &[], p)?, n));
    }
    let a = e.args();
    let sub = |t: &Expr| jet(t, x, at);
    let one = konst(Ball::from_i64(1, p), n);
    // (1 + s u^2)^(-1/2)
    let root = |u: &Jet, k: i64, s: i64| {
        let q = jadd(&konst(Ball::from_i64(k, p), n), &jmul(u, u).iter().map(|b| times_int(b, s)).collect());
        jpow(&q, &Ball::rat(&Rat::frac(-1, 2), p), q[0].sqrt()?.inv()?)
    };
    match (e.head_name()?, a.len()) {
        ("Plus", _) => a[1..].iter().try_fold(sub(&a[0])?, |s, t| Some(jadd(&s, &sub(t)?))),
        ("Times", _) => a[1..].iter().try_fold(sub(&a[0])?, |s, t| Some(jmul(&s, &sub(t)?))),
        ("Power", 2) if a[0].is_sym("E") => jexp(&sub(&a[1])?),
        ("Power", 2) => {
            let u = sub(&a[0])?;
            if a[1].contains(x) {
                return jexp(&jmul(&sub(&a[1])?, &jln(&u)?));
            }
            if let Some(m) = a[1].as_i64() {
                let mut r = one;
                for i in (0..64 - m.unsigned_abs().leading_zeros()).rev() {
                    r = jmul(&r, &r);
                    if m.unsigned_abs() >> i & 1 == 1 {
                        r = jmul(&r, &u);
                    }
                }
                r[0] = u[0].powi(m.unsigned_abs() as i64)?; // tighter for even powers
                return if m < 0 { jinv(&r) } else { Some(r) };
            }
            let y = Expr::sym("\u{1}b");
            let v0 = ball(&Expr::call("Power", vec![y.clone(), a[1].clone()]), &[(y, u[0].clone())], p)?;
            jpow(&u, &ball(&a[1], &[], p)?, v0)
        }
        ("Sqrt", 1) => {
            let u = sub(&a[0])?;
            jpow(&u, &Ball::rat(&Rat::frac(1, 2), p), u[0].sqrt()?)
        }
        ("Exp", 1) => jexp(&sub(&a[0])?),
        ("Log", 1) => jln(&sub(&a[0])?),
        (h @ ("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc"), 1) => {
            let (s, c) = sincos(&sub(&a[0])?);
            Some(match h {
                "Sin" => s,
                "Cos" => c,
                "Tan" => jmul(&s, &jinv(&c)?),
                "Cot" => jmul(&c, &jinv(&s)?),
                "Sec" => jinv(&c)?,
                _ => jinv(&s)?,
            })
        }
        (h @ ("Sinh" | "Cosh" | "Tanh"), 1) => {
            let u = jexp(&sub(&a[0])?)?;
            let v = jinv(&u)?;
            let half = |j: Jet| j.iter().map(|b| over(b, 2)).collect::<Jet>();
            let (s, c) = (jadd(&u, &jneg(&v)), jadd(&u, &v));
            Some(match h {
                "Sinh" => half(s),
                "Cosh" => half(c),
                _ => jmul(&s, &jinv(&c)?),
            })
        }
        (h, 1) => {
            let u = sub(&a[0])?;
            let y = Expr::sym("\u{1}b");
            let v0 = || ball(&Expr::call(h, vec![y.clone()]), &[(y.clone(), u[0].clone())], p);
            let w = match h {
                "ArcTan" => jinv(&jadd(&one, &jmul(&u, &u)))?,
                "ArcTanh" => jinv(&jadd(&one, &jneg(&jmul(&u, &u))))?,
                "ArcSin" => root(&u, 1, -1)?,
                "ArcCos" => jneg(&root(&u, 1, -1)?),
                "ArcSinh" => root(&u, 1, 1)?,
                "ArcCosh" => root(&u, -1, 1)?,
                "Erf" => {
                    let g = jexp(&jneg(&jmul(&u, &u)))?;
                    let k = Ball::from_i64(2, p).div(&Ball::pi(p).sqrt()?)?;
                    g.iter().map(|b| b.mul(&k)).collect()
                }
                "Abs" => return match u[0].sign()? {
                    1 => Some(u),
                    -1 => Some(jneg(&u)),
                    _ => None,
                },
                _ => return None,
            };
            antider(&u, &w, v0()?)
        }
        _ => None,
    }
}

/// Enclosure of all values of e for x in the ball `at`; second order in its radius.
pub fn cover(e: &Expr, x: &Expr, at: &Ball) -> Option<Ball> {
    let p = at.p;
    let plain = ball(e, &[(x.clone(), at.clone())], p);
    let mid = Ball { mid: at.mid.clone(), rad: Int::ZERO, p };
    let h = Ball { mid: at.rad.clone(), rad: Int::ZERO, p };
    let fine = || {
        let slope = jet(e, x, &vec![at.clone(), h])?.swap_remove(1);
        let c = ball(e, &[(x.clone(), mid)], p)?;
        Some(Ball { rad: &c.rad + &slope.mid.abs() + &slope.rad, ..c })
    };
    match (plain, fine()) {
        (Some(a), Some(b)) => Some(if a.rad <= b.rad { a } else { b }),
        (a, b) => a.or(b),
    }
}
/// One integral over x = lo + w t for t in [t0, t1].
struct Piece<'a> {
    e: &'a Expr,
    lo: Ball,
    w: Ball,
}
impl Piece<'_> {
    /// (enclosure of the integral, enclosure of the values) over [t0, t1].
    fn panel(&self, x: &Expr, t0: &Rat, t1: &Rat) -> Option<Ball> {
        let at = |t: Ball| self.lo.add(&self.w.mul(&t));
        let h = self.w.mul(&Ball::rat(&((t1 - t0) * Rat::frac(1, 2)), P));
        let wide = at(Ball::interval(t0, t1, P));
        let two_h = times_int(&h, 2);
        let crude = ball(self.e, &[(x.clone(), wide.clone())], P).map(|v| v.mul(&two_h));
        let line = |c: Ball, n: usize| {
            let mut j = konst(c, n);
            j[1] = h.clone();
            j
        };
        let fine = || {
            let r = jet(self.e, x, &line(wide.clone(), N + 1))?;
            let c = jet(self.e, x, &line(at(Ball::rat(&((t0 + t1) * Rat::frac(1, 2)), P)), N))?;
            // Odd powers integrate to zero; the N-th coefficient is taken over the whole panel.
            let s = (0..N).step_by(2).fold(over(&r[N], N + 1), |s, k| s.add(&over(&c[k], k + 1)));
            Some(s.mul(&two_h))
        };
        match (fine(), crude) {
            (Some(a), Some(b)) => Some(if a.rad <= b.rad { a } else { b }),
            (a, b) => a.or(b),
        }
    }
}
/// Values of a point or interval of the real line, as exact fractions.
fn bound(b: &Ball, hi: bool) -> Rat {
    Rat::new(if hi { b.hi() } else { b.lo() }, Int::ONE.shl(b.p))
}
/// Can t^k g(t) stay bounded as t -> 0? Rewrites f(1/t)/t^2, the integrand of a tail.
fn inverted(f: &Expr, x: &Expr, t: &Expr) -> Option<Expr> {
    let g = subst(f, x, &powi(t, -1));
    let h = crate::simplify::together(&div(&g, &powi(t, 2)));
    let small = Ball::interval(&Rat::zero(), &Rat::frac(1, 64), P);
    let ok = ball(&h, &[(t.clone(), small)], P).is_some();
    if ok && quod_check::prove_equal(&mul(&h, &powi(t, 2)), &g) { Some(h) } else { None }
}
/// (T, B) with |integral of f from T to infinity| <= B, for terms that decay exponentially:
/// if g'/g <= -c beyond T then the tail of |g| is at most |g(T)|/c.
fn decay(f: &Expr, x: &Expr) -> Option<(Rat, Ball)> {
    let e = crate::simplify::expand(f);
    let ts = e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec());
    if ts.len() > 12 || !quod_check::prove_equal(&e, f) {
        return None;
    }
    let t = s("\u{1}t");
    let mut parts = vec![];
    for u in ts {
        // |sin|, |cos| <= 1 at real arguments, so those factors drop out of a bound.
        let fs = u.args_of("Times").map_or(vec![u.clone()], |v| v.to_vec());
        let real = |p: &Expr| crate::simplify::coeffs(p, x).is_some_and(|c| c.iter().all(|c| ball(c, &[], P).is_some()));
        let osc = |b: &Expr| matches!(b.head_name(), Some("Sin" | "Cos")) && real(&b.args()[0]);
        let g = times(fs.into_iter().filter(|b| { let (b, n) = b.base_exp(); !(osc(&b) && n.as_i64().is_some_and(|n| n > 0)) }).collect());
        let l = crate::simplify::together(&div(&quod_check::diff(&g, x)?, &g));
        if !quod_check::prove_equal(&mul(&l, &g), &quod_check::diff(&g, x)?) {
            return None;
        }
        parts.push((g, l));
    }
    // Is the rational function negative on (0, 1/T] in t = 1/x?
    let negative = |r: &Expr, end: &Rat| -> Option<bool> {
        let (n, d) = crate::simplify::numden(&subst(r, x, &powi(&t, -1)));
        let mut sign = -1;
        for q in [n, d] {
            let mut c = crate::simplify::coeffs(&q, &t)?;
            while c.first()?.is_int(0) {
                c.remove(0); // t > 0
            }
            let v = ball(&crate::simplify::from_coeffs(&c, &t), &[(t.clone(), Ball::interval(&Rat::zero(), end, P))], P)?;
            match v.sign() {
                Some(k) if k != 0 => sign *= k,
                _ => return Some(false),
            }
        }
        Some(sign > 0)
    };
    let mut best: Option<(Rat, Ball)> = None;
    for k in 2..=14 {
        let end = Rat::from(1i64 << k);
        let mut total = Some(zero(P));
        for (g, l) in &parts {
            let c = [1, 8, 128, 2048].into_iter().find(|c| negative(&add(l, &q(1, *c)), &end.recip()) == Some(true));
            let v = c.and_then(|c| Some(times_int(&ball(g, &[(x.clone(), Ball::rat(&end, P))], P)?, c)));
            total = total.zip(v).map(|(s, v)| s.add(&Ball { rad: v.mid.abs() + &v.rad, mid: Int::ZERO, p: P }));
        }
        if let Some(b) = total {
            let small = b.rad.bits() + 100 < P;
            if best.as_ref().is_none_or(|o| b.rad < o.1.rad) {
                best = Some((end, b));
            }
            if small {
                break;
            }
        }
    }
    best
}
/// A guaranteed interval for the integral of f from lo to hi, or None. Every rounding and
/// truncation error is accounted for; an infinite range needs a tail that can be bounded.
/// The interval is returned only when it is narrower than a thousandth of its size or 10^-12.
pub fn enclose_integral(f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> Option<(f64, f64)> {
    if f.variables().iter().any(|v| v != x) || f.leaves() > 400 {
        return None;
    }
    if is_neg_infinity(lo) || lo.is_sym("Infinity") || is_neg_infinity(hi) {
        let g = subst(f, x, &neg(x));
        if is_neg_infinity(lo) && hi.is_sym("Infinity") {
            let ((a, b), (c, d)) = (enclose_integral(&g, x, &i(0), hi)?, enclose_integral(f, x, &i(0), hi)?);
            return Some(((a + c).next_down(), (b + d).next_up()));
        }
        if is_neg_infinity(lo) && !is_neg_infinity(hi) {
            return enclose_integral(&g, x, &neg(hi), &infinity());
        }
        return enclose_integral(f, x, hi, lo).map(|(a, b)| (-b, -a));
    }
    let t = s("\u{1}t");
    let a = ball(lo, &[], P)?;
    let mut extra = zero(P);
    let mut pieces = vec![];
    let tail;
    if hi.is_sym("Infinity") {
        let from = Rat::from(bound(&a, true).floor() + Int::ONE).max(Rat::from(8));
        let to = |end: &Rat| Piece { e: f, lo: a.clone(), w: Ball::rat(end, P).sub(&a) };
        if let Some(g) = inverted(f, x, &t) {
            tail = g;
            pieces.push(to(&from));
            pieces.push(Piece { e: &tail, lo: zero(P), w: Ball::rat(&from.recip(), P) });
        } else {
            let (end, b) = decay(f, x)?;
            if end <= from {
                return None;
            }
            extra = b;
            pieces.push(to(&end));
        }
    } else {
        pieces.push(Piece { e: f, lo: a.clone(), w: ball(hi, &[], P)?.sub(&a) });
    }
    // Always split the panel that contributes the most uncertainty.
    struct Panel {
        k: usize,
        t0: Rat,
        t1: Rat,
        v: Option<Ball>,
        depth: u32,
    }
    let var = |k: usize| if k == 0 { x } else { &t };
    let make = |k: usize, t0: Rat, t1: Rat, depth: u32| Panel { v: pieces[k].panel(var(k), &t0, &t1), k, t0, t1, depth };
    let mut ps: Vec<Panel> = (0..pieces.len()).map(|k| make(k, Rat::zero(), Rat::one(), 0)).collect();
    for _ in 0..400 {
        let size = ps.iter().try_fold((extra.rad.clone(), extra.rad.clone()), |(r, m), p| p.v.as_ref().map(|v| (r + &v.rad, m + v.mid.abs())));
        if size.is_some_and(|(r, m)| r.bits() + 46 < m.bits().max(60)) {
            break;
        }
        let rank = |p: &Panel| p.v.as_ref().map(|v| v.rad.clone());
        let w = (0..ps.len()).max_by(|a, b| match (rank(&ps[*a]), rank(&ps[*b])) {
            (None, None) => ps[*b].depth.cmp(&ps[*a].depth),
            (None, _) => std::cmp::Ordering::Greater,
            (_, None) => std::cmp::Ordering::Less,
            (Some(a), Some(b)) => a.cmp(&b),
        })?;
        let p = ps.swap_remove(w);
        if p.depth > 60 || (p.v.is_none() && p.depth > 45) {
            return None;
        }
        let m = (&p.t0 + &p.t1) * Rat::frac(1, 2);
        ps.push(make(p.k, p.t0, m.clone(), p.depth + 1));
        ps.push(make(p.k, m, p.t1, p.depth + 1));
    }
    let s = ps.iter().try_fold(extra, |s, p| Some(s.add(p.v.as_ref()?)))?;
    let (a, b) = (bound(&s, false).to_f64().next_down().next_down(), bound(&s, true).to_f64().next_up().next_up());
    if b - a <= 1e-3 * a.abs().max(b.abs()) || b - a <= 1e-12 { Some((a, b)) } else { None }
}
