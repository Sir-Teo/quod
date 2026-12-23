//! May the end-point values of an antiderivative be subtracted? By the fundamental theorem
//! that needs F continuous on the closed interval. Interval arithmetic (`quod_num::Ball`)
//! proves it piece by piece: on a piece where no denominator, logarithm argument or even
//! root argument can reach zero, F is a composition of continuous real functions.
use crate::num;
use quod_expr::{Expr, Node};
use quod_num::{Ball, Rat};

#[derive(Clone, Debug, PartialEq)]
pub enum Continuity {
    /// Proved with rigorous enclosures: real and continuous on the whole closed interval.
    Proved,
    /// F jumps, blows up or stops being real near these points (numerical evidence).
    Breaks(Vec<f64>),
    /// Nothing wrong was seen, but there is no proof near these points.
    Unsettled(Vec<f64>),
}
/// Bits after the binary point.
const P: usize = 70;
/// Enclosures computed at most.
const TRIES: usize = 1000;

/// A real continuous function on the piece: with an enclosure, or without one (Free).
#[derive(Clone)]
enum V {
    In(Ball),
    Free,
}
use V::*;
fn pos(b: &Ball) -> bool {
    b.sign() == Some(1)
}
fn one() -> Ball {
    Ball::from_i64(1, P)
}
fn exp(b: &Ball) -> Option<Ball> {
    if b.hi().shr(P).to_i64()? > 700 { None } else { b.exp() }
}
/// None: not proved to be real and continuous here.
fn enclose(e: &Expr, x: &Expr, at: &Ball) -> Option<V> {
    if e == x {
        return Some(In(at.clone()));
    }
    if let Some(r) = e.as_rat() {
        return Some(In(Ball::rat(&r, P)));
    }
    let a = match e.node() {
        Node::Sym(s) => {
            return match s.name() {
                "Pi" => Some(In(Ball::pi(P))),
                "E" => Some(In(one().exp()?)),
                _ => None,
            }
        }
        Node::Fn(_, a) => a,
        _ => return None,
    };
    let h = e.head_name()?;
    if let ("Power", [b, n]) = (h, &a[..]) {
        if b.is_sym("E") {
            return Some(match enclose(n, x, at)? {
                In(u) => In(exp(&u)?),
                Free => Free,
            });
        }
        let b = enclose(b, x, at)?;
        if let Some(n) = n.as_i64() {
            return match b {
                In(b) if n.abs() <= 400 => Some(In(b.powi(n)?)),
                Free if n >= 0 => Some(Free),
                _ => None,
            };
        }
        let In(b) = b else { return None };
        if let Some(r) = n.as_rat() {
            let (k, m) = (r.den().to_i64().filter(|k| *k <= 60)?, r.num().to_i64().filter(|m| m.abs() <= 400)?);
            return Some(In(b.root(k as u64)?.powi(m)?));
        }
        let In(u) = enclose(n, x, at)? else { return None };
        return Some(In(exp(&u.mul(&b.ln()?))?));
    }
    let v: Vec<V> = a.iter().map(|t| enclose(t, x, at)).collect::<Option<_>>()?;
    if matches!(h, "Plus" | "Times") {
        let mut r: Option<Ball> = None;
        for t in &v {
            let In(t) = t else { return Some(Free) };
            r = Some(match r {
                None => t.clone(),
                Some(r) if h == "Plus" => r.add(t),
                Some(r) => r.mul(t),
            });
        }
        return r.map(In);
    }
    match (h, &v[..]) {
        ("PolyLog", [_, In(z)]) if pos(&one().sub(z)) => return Some(Free),
        ("Gamma", [In(s), In(z)]) if pos(s) && pos(z) => return Some(Free),
        ("Hypergeometric2F1", [_, _, In(c), In(z)]) if pos(c) && pos(&one().sub(z)) => return Some(Free),
        ("EllipticF" | "EllipticE", [p, In(m)]) => {
            let s2 = match p {
                In(p) => p.sin().powi(2)?,
                Free => Ball::interval(&Rat::zero(), &Rat::one(), P),
            };
            return pos(&one().sub(&m.mul(&s2))).then_some(Free);
        }
        _ => {}
    }
    let [u] = &v[..] else { return None };
    if matches!(h, "Erf" | "Erfi" | "SinIntegral" | "SinhIntegral" | "FresnelS" | "FresnelC") {
        return Some(Free);
    }
    let In(u) = u else { return matches!(h, "Sin" | "Cos" | "Sinh" | "Cosh" | "Tanh" | "ArcTan" | "ArcSinh" | "Abs" | "Exp").then_some(Free) };
    let cosh = |sg: bool| -> Option<Ball> {
        let (p, m) = (exp(u)?, exp(&u.neg())?);
        (if sg { p.sub(&m) } else { p.add(&m) }).div(&Ball::from_i64(2, P))
    };
    let asinh = |u: &Ball| u.add(&u.powi(2)?.add(&one()).sqrt()?).ln();
    let atanh = |u: &Ball| one().add(u).div(&one().sub(u))?.ln()?.div(&Ball::from_i64(2, P));
    Some(In(match h {
        "Exp" => exp(u)?,
        "Sqrt" => u.sqrt()?,
        "Log" => u.ln()?,
        "Abs" => match u.sign() {
            Some(s) if s < 0 => u.neg(),
            Some(_) => u.clone(),
            None => u.powi(2)?.sqrt()?,
        },
        "Sin" => u.sin(),
        "Cos" => u.cos(),
        "Tan" => u.sin().div(&u.cos())?,
        "Cot" => u.cos().div(&u.sin())?,
        "Sec" => u.cos().inv()?,
        "Csc" => u.sin().inv()?,
        "Sinh" => cosh(true)?,
        "Cosh" => cosh(false)?,
        "Tanh" => cosh(true)?.div(&cosh(false)?)?,
        "ArcTan" => u.atan(),
        "ArcCot" => u.inv()?.atan(),
        "ArcSin" => u.asin()?,
        "ArcCos" => u.acos()?,
        "ArcSec" => u.inv()?.acos()?,
        "ArcCsc" => u.inv()?.asin()?,
        "ArcSinh" => if u.mid.is_neg() { asinh(&u.neg())?.neg() } else { asinh(u)? },
        "ArcCosh" if !u.sub(&one()).lo().is_neg() => u.add(&u.powi(2)?.sub(&one()).sqrt()?).ln()?,
        "ArcTanh" => atanh(u)?,
        "ArcCoth" => atanh(&u.inv()?)?,
        "ExpIntegralEi" if !u.contains_zero() => return Some(Free),
        "CosIntegral" | "CoshIntegral" if pos(u) => return Some(Free),
        "LogIntegral" if pos(u) && !u.sub(&one()).contains_zero() => return Some(Free),
        _ => return None,
    }))
}
/// Is the formula `big` real and continuous for x in [a, b]? If it is, and big' = f inside
/// except at finitely many points, then the integral of f from a to b is big(b) - big(a).
pub fn continuous_on(big: &Expr, x: &Expr, a: &Rat, b: &Rat) -> Continuity {
    let (a, b) = if a <= b { (a.clone(), b.clone()) } else { (b.clone(), a.clone()) };
    let (lo, hi) = (a.to_f64(), b.to_f64());
    let w = hi - lo;
    if big.variables().iter().any(|v| v != x) || big.contains(&Expr::sym("I")) || crate::ops::has(big, &["RootSum"]) {
        return Continuity::Unsettled(vec![(lo + hi) / 2.0]); // letters, I, sums over roots
    }
    let known = !crate::ops::has(big, crate::ops::SPECIAL);
    if known {
        // where the formula is not even real there is nothing to prove
        let complex = |v: f64| num::eval(big, &[(x.clone(), v)]).is_some_and(|z| z.finite() && z.im.abs() > 1e-6 * z.abs() + 1e-9);
        let pts: Vec<(f64, bool)> = (0..=100).map(|k| lo + w * (k as f64 + 0.137) / 100.3).map(|v| (v, complex(v))).collect();
        let mut edges = vec![];
        for p in pts.windows(2).filter(|p| p[0].1 != p[1].1) {
            let (mut l, mut r) = (p[0].0, p[1].0);
            for _ in 0..45 {
                let m = (l + r) / 2.0;
                if complex(m) == p[0].1 { l = m } else { r = m }
            }
            edges.push((l + r) / 2.0);
        }
        if edges.is_empty() && pts[0].1 {
            edges.push((lo + hi) / 2.0);
        }
        if !edges.is_empty() {
            edges.truncate(40);
            return Continuity::Breaks(edges);
        }
    }
    let full = &b - &a;
    let tiny = &full * &Rat::frac(1, 1 << 24);
    let half = Rat::frac(1, 2);
    // widest pieces first
    let (mut todo, mut stuck, mut tries) = (std::collections::VecDeque::from([(a.clone(), b.clone())]), Vec::<(Rat, Rat)>::new(), 0);
    while let Some((l, r)) = todo.pop_front() {
        tries += 1;
        if tries <= TRIES && enclose(big, x, &Ball::interval(&l, &r, P)).is_some() {
            continue;
        }
        if tries > TRIES || &r - &l <= tiny {
            stuck.push((l, r));
            continue;
        }
        let m = (&l + &r) * &half;
        todo.push_back((l, m.clone()));
        todo.push_back((m, r));
    }
    stuck.sort_by(|p, q| p.0.cmp(&q.0));
    let mut open: Vec<(Rat, Rat)> = vec![];
    for (l, r) in stuck {
        match open.last_mut() {
            Some(o) if o.1 == l => o.1 = r,
            _ => open.push((l, r)),
        }
    }
    if open.is_empty() {
        return Continuity::Proved;
    }
    // None outside [a, b] or drowned in rounding errors; Some(None) where the formula is not real
    let val = |v: f64| {
        let r = (lo <= v && v <= hi).then(|| num::eval_err(big, &[(x.clone(), v)]))?;
        match r {
            Some((w, e)) if w.is_real() => (e < 1e-4 * (1.0 + w.abs())).then_some(Some(w.re)),
            _ => Some(None),
        }
    };
    let mut bad = vec![];
    let mut near = vec![];
    for (l, r) in open {
        let (l, r) = (l.to_f64(), r.to_f64());
        let mid = (l + r) / 2.0;
        near.push(mid);
        if !known {
            continue;
        }
        let side = |s: f64| (val(if s < 0.0 { l } else { r } + s * 1e-4 * w), val(if s < 0.0 { l } else { r } + s * 1e-6 * w));
        let (p, q) = (side(-1.0), side(1.0));
        let grows = |t: &(Option<Option<f64>>, Option<Option<f64>>)| match t {
            (Some(Some(far)), Some(Some(close))) => (far - close).abs() > 0.03 * (1.0 + far.abs()),
            (_, Some(None)) => true,
            _ => false,
        };
        let jump = match (p.1, q.1) {
            (Some(Some(u)), Some(Some(v))) => (u - v).abs() > 0.01 * (1.0 + u.abs().min(v.abs())),
            _ => false,
        };
        if jump {
            // halve towards the step
            let y = |v: f64| val(v).flatten();
            let (mut l, mut r) = (l - 1e-6 * w, r + 1e-6 * w);
            for _ in 0..20 {
                let m = l + 0.4987 * (r - l);
                let (Some(a), Some(b), Some(c)) = (y(l), y(m), y(r)) else { break };
                if (b - a).abs() > (c - b).abs() { r = m } else { l = m }
            }
            bad.push((l + r) / 2.0);
        } else if grows(&p) || grows(&q) {
            bad.push(mid);
        }
    }
    near.truncate(40);
    bad.truncate(40);
    if bad.is_empty() { Continuity::Unsettled(near) } else { Continuity::Breaks(bad) }
}
