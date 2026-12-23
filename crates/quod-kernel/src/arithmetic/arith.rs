//! Sums, products and powers in normal form. A stand-in for `quod_engine::arith`, which moves here unchanged except that
//! every rewrite that is not true everywhere says so through `Cx::need`.
use crate::{Cond, Cx, Kind, Stop};
use quod_expr::{cmp, flag, sym, Expr, Node};
use quod_num::Rat;
use std::cmp::Ordering;

/// The difference, and where it is defined. `None` if there is none.
pub(crate) fn sub(a: &Expr, b: &Expr) -> Option<(Expr, Vec<Cond>)> {
    let mut cx = Cx::bare();
    let m = times(&mut cx, &[Expr::from(-1), b.clone()]).ok()?;
    let d = plus(&mut cx, &[a.clone(), m]).ok()?;
    Some((d, cx.conditions()))
}
enum Num {
    Exact(Rat),
    Real(f64),
}
fn num(e: &Expr) -> Option<Num> {
    match e.node() {
        Node::Int(_) | Node::Rat(_) => e.as_rat().map(Num::Exact),
        Node::Real(x) => Some(Num::Real(*x)),
        _ => None,
    }
}
/// As a machine number, if it fits. A number that is not 0 does not become 0.
fn float(cx: &Cx, n: &Num) -> Result<f64, Stop> {
    let (x, zero) = match n {
        Num::Exact(r) => (r.to_f64(), r.is_zero()),
        Num::Real(r) => (*r, true),
    };
    if x == 0.0 && !zero { small(cx) } else { Ok(x) }
}
fn small<T>(cx: &Cx) -> Result<T, Stop> {
    cx.refuse(Kind::Undefined, "The machine numbers here are too close to 0. Use N[expr, digits] for numbers without this limit")
}
/// An infinity or `Indeterminate`, or something that contains one: terms like it may not cancel.
fn infinite(e: &Expr) -> bool {
    e.flags() & flag::INFINITE != 0
}
/// Certainly infinite or without a value, whatever its variables are.
fn is_infinite(e: &Expr) -> bool {
    let part = |e: &Expr| e.is(sym::INFINITY) || e.is(sym::COMPLEX_INFINITY) || e.is(sym::INDETERMINATE);
    infinite(e) && (part(e) || matches!(e.head_sym(), Some(sym::PLUS | sym::TIMES)) && e.args().iter().any(part))
}
/// What a term of a sum says about its size.
#[derive(PartialEq, Clone, Copy)]
enum Size {
    Finite,
    Up,
    Down,
    /// Infinite in no direction.
    Around,
    /// `Indeterminate`.
    Lost,
    /// Contains an infinity in a place where that need not matter: `f[Infinity]`.
    Unknown,
}
fn size(e: &Expr) -> Size {
    if !infinite(e) {
        return Size::Finite;
    }
    match (e.as_sym(), e.args_if(sym::TIMES)) {
        (Some(sym::INFINITY), _) => Size::Up,
        (Some(sym::COMPLEX_INFINITY), _) => Size::Around,
        (Some(sym::INDETERMINATE), _) => Size::Lost,
        (_, Some(v)) if v.iter().any(|x| x.is(sym::INDETERMINATE)) => Size::Lost,
        (_, Some([k, x])) if x.is(sym::INFINITY) => match k.as_rat().map(|k| k.is_neg()).or(k.as_real().map(|k| k < 0.0)) {
            Some(down) => if down { Size::Down } else { Size::Up },
            None => Size::Unknown,
        },
        _ => Size::Unknown,
    }
}
/// The numbers of a sum or product as one, and the rest.
fn fold(v: &[Expr], unit: i64, exact: fn(&Rat, &Rat) -> Rat, real: fn(f64, f64) -> f64) -> (Expr, Vec<&Expr>) {
    let (mut x, mut y, mut rest) = (Rat::from(unit), None::<f64>, vec![]);
    for e in v {
        match num(e) {
            Some(Num::Exact(r)) => x = exact(&x, &r),
            Some(Num::Real(r)) => y = Some(y.map_or(r, |y| real(y, r))),
            None => rest.push(e),
        }
    }
    (y.map_or_else(|| Expr::rat(x.clone()), |y| Expr::real(real(y, x.to_f64()))), rest)
}
fn flat(h: quod_expr::Sym, v: &[Expr]) -> Vec<Expr> {
    v.iter().flat_map(|e| e.args_if(h).map_or(std::slice::from_ref(e), |a| a)).cloned().collect()
}
fn finite(cx: &mut Cx, e: &Expr) -> Result<(), Stop> {
    if let Some(x) = e.as_real() {
        cx.machine();
        if !x.is_finite() {
            return cx.refuse(Kind::Undefined, "The machine numbers here are too large. Use N[expr, digits] for numbers without this limit");
        }
    }
    Ok(())
}
pub fn plus(cx: &mut Cx, v: &[Expr]) -> Result<Expr, Stop> {
    let v = flat(sym::PLUS, v);
    let (c, rest) = fold(&v, 0, |a, b| a + b, |a, b| a + b);
    finite(cx, &c)?;
    let (mut c, mut rest) = (c, rest);
    if rest.iter().any(|e| infinite(e)) {
        let n = |s: Size| rest.iter().filter(|e| size(e) == s).count();
        let (up, down, around) = (n(Size::Up), n(Size::Down), n(Size::Around));
        if n(Size::Lost) > 0 || around > 0 && up + down + around > 1 || up > 0 && down > 0 {
            return Ok(Expr::symbol(sym::INDETERMINATE));
        }
        if up + down + around > 0 {
            // Infinity + Infinity + 1 is Infinity.
            c = Expr::from(0);
            let mut seen = false;
            rest.retain(|e| matches!(size(e), Size::Finite | Size::Unknown) || !std::mem::replace(&mut seen, true));
        }
    }
    let mut t: Vec<(Expr, Rat)> = rest
        .into_iter()
        .map(|e| match e.args_if(sym::TIMES) {
            Some([k, r @ ..]) if k.as_rat().is_some() && !infinite(e) => (if r.len() == 1 { r[0].clone() } else { Expr::of(sym::TIMES, r.to_vec()) }, k.as_rat().unwrap()),
            _ => (e.clone(), Rat::from(1)),
        })
        .collect();
    t.sort_by(|a, b| cmp(&a.0, &b.0));
    let mut out: Vec<(Expr, Rat)> = vec![];
    for (e, k) in t {
        match out.last_mut() {
            // What may be infinite does not cancel.
            Some(l) if l.0 == e && !infinite(&e) => {
                l.1 = &l.1 + &k;
                if l.1.is_zero() {
                    cx.needs(&e, &[])?;
                    out.pop();
                }
            }
            _ => out.push((e, k)),
        }
    }
    let mut r: Vec<Expr> = if c.is_int(0) { vec![] } else { vec![c] };
    r.extend(out.into_iter().map(|(e, k)| {
        if k == Rat::from(1) {
            return e;
        }
        let mut f = vec![Expr::rat(k)];
        f.extend_from_slice(e.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(&e)));
        Expr::of(sym::TIMES, f)
    }));
    Ok(one_or(sym::PLUS, r, 0))
}
fn one_or(h: quod_expr::Sym, mut r: Vec<Expr>, unit: i64) -> Expr {
    match r.len() {
        0 => Expr::from(unit),
        1 => r.remove(0),
        _ => Expr::of(h, r),
    }
}
pub fn times(cx: &mut Cx, v: &[Expr]) -> Result<Expr, Stop> {
    let v = flat(sym::TIMES, v);
    let mut bits = 0;
    for e in &v {
        if let Some(k) = e.as_int().map(|k| k.bits() as u64).filter(|k| *k > 64) {
            cx.spend(quod_num::Int::mul_cost(bits, k))?;
            bits += k;
        }
    }
    let (c, rest) = fold(&v, 1, |a, b| a * b, |a, b| a * b);
    finite(cx, &c)?;
    if c.as_real() == Some(0.0) && !v.iter().any(|e| e.is_int(0) || e.as_real() == Some(0.0)) {
        return small(cx);
    }
    if c.is_int(0) {
        if rest.iter().any(|e| is_infinite(e)) {
            return Ok(Expr::symbol(sym::INDETERMINATE));
        }
        if rest.iter().any(|e| infinite(e)) {
            // 0 f[Infinity] is 0 only if f has a finite value there.
            return Ok(Expr::of(sym::TIMES, std::iter::once(&c).chain(rest).cloned().collect()));
        }
        rest.iter().try_for_each(|e| cx.needs(e, &[]))?;
        return Ok(c);
    }
    if rest.iter().any(|e| e.is(sym::INDETERMINATE)) {
        return Ok(Expr::symbol(sym::INDETERMINATE));
    }
    if rest.iter().any(|e| e.is(sym::COMPLEX_INFINITY)) && rest.len() == 1 {
        return Ok(rest[0].clone());
    }
    if let [e] = rest[..] {
        // Only the sign of a number matters to an infinity.
        if e.is(sym::INFINITY) && !c.is_int(1) {
            let down = c.as_rat().map_or_else(|| c.as_real().is_some_and(|c| c < 0.0), |c| c.is_neg());
            if c.as_real() == Some(0.0) {
                return Ok(Expr::symbol(sym::INDETERMINATE));
            }
            return Ok(if down { Expr::fn2(sym::TIMES, Expr::from(-1), e.clone()) } else { e.clone() });
        }
    }
    let mut t: Vec<(Expr, Expr)> = rest.into_iter().map(|e| e.base_exp()).collect();
    t.sort_by(|a, b| cmp(&a.0, &b.0));
    let mut out: Vec<(Expr, Expr)> = vec![];
    let mut lost = vec![];
    // Exponents that were added up, and where their sum stands in `out`.
    let mut added: Vec<(usize, Expr)> = vec![];
    let neg = |x: &Expr| x.as_rat().is_some_and(|r| r.is_neg());
    for (b, x) in t {
        let at = out.len().wrapping_sub(1);
        match out.last_mut() {
            Some(l) if l.0 == b && !(infinite(&b) && [&l.1, &x].iter().any(|x| x.as_rat().is_none_or(|r| r.is_neg()))) => {
                let s = plus(cx, &[l.1.clone(), x.clone()])?;
                // Was the product undefined at b = 0 in a way that the result no longer shows?
                if s.as_rat().is_some_and(|s| !s.is_neg()) && [&l.1, &x].iter().any(|x| x.as_rat().is_none() || neg(x)) {
                    lost.push(Expr::fn2(sym::UNEQUAL, b.clone(), Expr::from(0)));
                }
                if s.is_int(0) {
                    cx.needs(&b, &[])?;
                }
                if added.last().is_none_or(|a| a.0 != at) {
                    added.push((at, l.1.clone()));
                }
                added.push((at, x));
                l.1 = s;
            }
            Some(l) if l.0 == b && is_infinite(&b) => return Ok(Expr::symbol(sym::INDETERMINATE)),
            _ => out.push((b, x)),
        }
    }
    for (at, x) in &added {
        // One that is negative says all there is to say.
        if !neg(x) && added.iter().any(|a| a.0 == *at && neg(&a.1)) {
            continue;
        }
        // With a sum that is not a number the same question stays open: x^a x^b is undefined at 0 where x^(a+b) may not be.
        let (b, s) = &out[*at];
        if s.as_rat().is_none() {
            cx.needs(&Expr::fn2(sym::POWER, b.clone(), x.clone()), &[Expr::fn2(sym::POWER, b.clone(), s.clone())])?;
        }
    }
    out.retain(|t| !t.1.is_int(0) || infinite(&t.0));
    for p in lost {
        cx.need(p)?;
    }
    let mut r: Vec<Expr> = if c.is_int(1) { vec![] } else { vec![c] };
    r.extend(out.into_iter().map(|(b, x)| if x.is_int(1) { b } else { Expr::fn2(sym::POWER, b, x) }));
    Ok(one_or(sym::TIMES, r, 1))
}
pub fn power(cx: &mut Cx, b: &Expr, x: &Expr) -> Result<Option<Expr>, Stop> {
    match (num(b), num(x)) {
        (Some(Num::Exact(p)), Some(Num::Exact(q))) if q.is_int() => {
            if p.is_zero() && !(q > Rat::zero()) {
                let v = if q.is_zero() { sym::INDETERMINATE } else { sym::COMPLEX_INFINITY };
                return Ok(Some(Expr::symbol(v)));
            }
            let Some(n) = q.to_i64() else { return cx.refuse(Kind::Budget, "This power is too large to write down") };
            let bits = p.num().bits().max(p.den().bits()) as u64;
            // Ask for the room before starting, not when memory is gone.
            let _room = cx.reserve(bits.saturating_mul(n.unsigned_abs()) / 8)?;
            // Squarings up to half the size of the result, each half as large as the next: twice the last one.
            let last = bits.saturating_mul(n.unsigned_abs()) / 2;
            cx.spend(quod_num::Int::mul_cost(last, last).saturating_mul(4))?;
            let r = Rat::new(p.num().pow(n.unsigned_abs()), p.den().pow(n.unsigned_abs()));
            return Ok(Some(Expr::rat(if n < 0 { r.recip() } else { r })));
        }
        (Some(p), Some(q)) if !matches!((&p, &q), (Num::Exact(_), Num::Exact(_))) => {
            let (p, q) = (float(cx, &p)?, float(cx, &q)?);
            if p == 0.0 && q <= 0.0 {
                return Ok(Some(Expr::symbol(if q == 0.0 { sym::INDETERMINATE } else { sym::COMPLEX_INFINITY })));
            }
            let r = p.powf(q);
            if r.is_nan() {
                return Ok(None);
            }
            if r == 0.0 && p != 0.0 {
                return small(cx);
            }
            let r = Expr::real(r);
            finite(cx, &r)?;
            return Ok(Some(r));
        }
        _ => {}
    }
    if x.is_int(1) {
        return Ok(Some(b.clone()));
    }
    if x.is_int(0) && infinite(b) {
        return Ok(is_infinite(b).then(|| Expr::symbol(sym::INDETERMINATE)));
    }
    if x.is_int(0) {
        cx.needs(b, &[])?;
        cx.need(Expr::fn2(sym::UNEQUAL, b.clone(), Expr::from(0)))?;
        return Ok(Some(Expr::from(1)));
    }
    let n = x.as_rat().filter(|r| r.is_int());
    match (b.args_if(sym::POWER), b.args_if(sym::TIMES), n) {
        (Some([c, y]), _, Some(_)) => {
            let e = times(cx, &[y.clone(), x.clone()])?;
            let r = if e.is_int(1) { c.clone() } else { Expr::fn2(sym::POWER, c.clone(), e) };
            // Defined where c^y was, and c^(x y) may be in more places.
            cx.needs(b, std::slice::from_ref(&r))?;
            Ok(Some(r))
        }
        (_, Some(f), Some(_)) => {
            let v: Result<Vec<Expr>, Stop> = f.iter().map(|t| Ok(power(cx, t, x)?.unwrap_or_else(|| Expr::fn2(sym::POWER, t.clone(), x.clone())))).collect();
            Ok(Some(times(cx, &v?)?))
        }
        _ => Ok(None),
    }
}
/// How two numbers compare. Machine numbers that differ only in their last bits count as equal, as in Wolfram.
pub fn compare(cx: &mut Cx, a: &Expr, b: &Expr) -> Option<Ordering> {
    match (num(a)?, num(b)?) {
        (Num::Exact(x), Num::Exact(y)) => Some(x.cmp(&y)),
        (x, y) => {
            cx.machine();
            let (Ok(a), Ok(b)) = (float(cx, &x), float(cx, &y)) else { return exactly(&x, &y) };
            if !(a.is_finite() && b.is_finite()) {
                return exactly(&x, &y);
            }
            let (x, y) = (a, b);
            if (x - y).abs() <= x.abs().max(y.abs()) * (0.5f64).powi(46) { Some(Ordering::Equal) } else { x.partial_cmp(&y) }
        }
    }
}
/// For numbers that do not fit into machine numbers.
fn exactly(x: &Num, y: &Num) -> Option<Ordering> {
    let f = |n: &Num| match n {
        Num::Exact(r) => Some(r.clone()),
        Num::Real(r) => Rat::from_f64(*r),
    };
    Some(f(x)?.cmp(&f(y)?))
}
