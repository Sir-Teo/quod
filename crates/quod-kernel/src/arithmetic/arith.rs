//! Sums, products and powers in normal form. A stand-in for `quod_engine::arith`, which moves here unchanged except that
//! every rewrite that is not true everywhere says so through `Cx::need`.
use crate::{Cond, Cx, Kind, Stop};
use quod_expr::{cmp, flag, sym, Expr, Node};
use quod_num::{work, Int, Rat};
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
    match n {
        Num::Exact(r) if r.is_zero() => Ok(0.0),
        Num::Exact(r) => normal(cx, r.to_f64()),
        Num::Real(r) => Ok(*r),
    }
}
/// `x`, for a value that is not 0. What is below the normal machine numbers has lost digits, or all of them.
fn normal(cx: &Cx, x: f64) -> Result<f64, Stop> {
    if x.abs() < f64::MIN_POSITIVE { small(cx) } else { Ok(x) }
}
pub(crate) fn small<T>(cx: &Cx) -> Result<T, Stop> {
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
fn fold<'a>(cx: &mut Cx, v: &'a [Expr], sum: bool) -> Result<(Expr, Vec<&'a Expr>), Stop> {
    let real = |cx: &Cx, a: f64, b: f64| if sum { Ok(a + b) } else if a == 0.0 || b == 0.0 { Ok(a * b) } else { normal(cx, a * b) };
    let (mut x, mut y, mut rest) = (Rat::from(if sum { 0 } else { 1 }), None::<f64>, vec![]);
    for e in v {
        match num(e) {
            Some(Num::Exact(r)) => x = cx.afford(if sum { x.try_add(&r) } else { x.try_mul(&r) })?,
            Some(Num::Real(r)) => y = Some(y.map_or(Ok(r), |y| real(cx, y, r))?),
            None => rest.push(e),
        }
    }
    let c = match y {
        None => Expr::rat(x),
        // Beside a number of ordinary size something tiny does not matter.
        Some(y) if sum && y.abs() >= f64::MIN_POSITIVE => Expr::real(y + x.to_f64()),
        Some(y) => {
            let x = float(cx, &Num::Exact(x))?;
            Expr::real(real(cx, y, x)?)
        }
    };
    if let Some(x) = c.as_real() {
        cx.machine();
        if !x.is_finite() {
            return large(cx);
        }
    }
    Ok((c, rest))
}
/// What looking at, copying and sorting `n` terms costs.
fn charge(cx: &Cx, n: usize) -> Result<(), Stop> {
    if n > 4 { cx.spend(n as u64 * (8 + 2 * n.ilog2() as u64)) } else { Ok(()) }
}
fn flat(h: quod_expr::Sym, v: &[Expr]) -> Vec<Expr> {
    v.iter().flat_map(|e| e.args_if(h).map_or(std::slice::from_ref(e), |a| a)).cloned().collect()
}
fn large<T>(cx: &Cx) -> Result<T, Stop> {
    cx.refuse(Kind::Undefined, "The machine numbers here are too large. Use N[expr, digits] for numbers without this limit")
}
pub fn plus(cx: &mut Cx, v: &[Expr]) -> Result<Expr, Stop> {
    let v = flat(sym::PLUS, v);
    charge(cx, v.len())?;
    let (mut c, mut rest) = fold(cx, &v, true)?;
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
                l.1 = cx.afford(l.1.try_add(&k))?;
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
    charge(cx, v.len())?;
    let (c, rest) = fold(cx, &v, false)?;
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
        cx.spend(added.len() as u64)?;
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
    // Powers of a number may have come together to a number: 2^(1/2) 2^(3/2).
    let mut more = false;
    for (at, _) in &added {
        let (b, s) = &mut out[*at];
        if b.as_rat().is_some() && s.as_rat().is_some_and(|s| !s.is_zero()) {
            if let Some(v) = power(cx, b, s)? {
                (*b, *s, more) = (v, Expr::from(1), true);
            }
        }
    }
    out.retain(|t| !t.1.is_int(0) || infinite(&t.0));
    for p in lost {
        cx.need(p)?;
    }
    let mut r: Vec<Expr> = if c.is_int(1) { vec![] } else { vec![c] };
    r.extend(out.into_iter().map(|(b, x)| if x.is_int(1) { b } else { Expr::fn2(sym::POWER, b, x) }));
    if more { times(cx, &r) } else { Ok(one_or(sym::TIMES, r, 1)) }
}
/// `p^n` for a number that may be too large to write down.
fn exact_power(cx: &mut Cx, p: &Rat, n: &Int) -> Result<Rat, Stop> {
    let bits = p.num().bits().max(p.den().bits()) as u64;
    // -1, 0 and 1 have powers of any size.
    let n = if bits <= 1 && p.is_int() { Some(if n.is_even() { 2 * n.signum() as i64 } else { n.signum() as i64 }) } else { n.to_i64() };
    let Some(n) = n else { return cx.refuse(Kind::Budget, "This power is too large to write down") };
    // Ask for the room before starting, not when memory is gone. The last squaring is known beforehand too.
    let last = bits.saturating_mul(n.unsigned_abs());
    let _room = cx.reserve(last / 8)?;
    let cost = Int::mul_cost(last / 2, last / 2);
    if cost > work::left() {
        cx.spend(cost)?;
    }
    cx.afford(p.try_pow(n))
}
/// The positive number whose power with exponent `k` is `p` > 0, if there is one among the fractions.
fn exact_root(cx: &mut Cx, p: &Rat, k: &Int) -> Result<Option<Rat>, Stop> {
    let mut r = vec![];
    for n in [p.num(), p.den()] {
        if n.is_one() {
            r.push(Int::ONE);
            continue;
        }
        let Some(k) = k.to_u64().filter(|k| *k < n.bits() as u64) else { return Ok(None) };
        let x = cx.afford(n.try_root(k))?;
        if cx.afford(x.try_pow(k))? != *n {
            return Ok(None);
        }
        r.push(x);
    }
    let d = r.pop().unwrap();
    Ok(Some(Rat::new(r.pop().unwrap(), d)))
}
/// `Abs[e]` in normal form.
pub fn abs(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    if let Some(r) = e.as_rat() {
        return Ok(Expr::rat(r.abs()));
    }
    if cx.decide(&Expr::fn2(sym::GREATER_EQUAL, e.clone(), Expr::from(0))) == Some(true) {
        return Ok(e.clone());
    }
    if cx.decide(&Expr::fn2(sym::LESS, e.clone(), Expr::from(0))) == Some(true) {
        return times(cx, &[Expr::from(-1), e.clone()]);
    }
    Ok(Expr::fn1(sym::ABS, e.clone()))
}
/// Everything that is known about powers and roots is here, so that `Sqrt[4]`, `4^(1/2)` and what a rewrite makes of them
/// are the same. `None`: the power stands for itself.
pub fn power(cx: &mut Cx, b: &Expr, x: &Expr) -> Result<Option<Expr>, Stop> {
    match (num(b), num(x)) {
        (Some(Num::Exact(p)), Some(Num::Exact(q))) if p.is_zero() && !(q > Rat::zero()) => {
            return Ok(Some(Expr::symbol(if q.is_zero() { sym::INDETERMINATE } else { sym::COMPLEX_INFINITY })));
        }
        (Some(Num::Exact(p)), Some(Num::Exact(_))) if p.is_zero() => return Ok(Some(Expr::from(0))),
        (Some(Num::Exact(p)), Some(Num::Exact(q))) if q.is_int() => {
            return Ok(Some(Expr::rat(exact_power(cx, &p, q.num())?)));
        }
        // The principal root of a negative number is not real.
        (Some(Num::Exact(p)), Some(Num::Exact(q))) if !p.is_neg() => {
            return Ok(match exact_root(cx, &p, q.den())? {
                Some(r) => Some(Expr::rat(exact_power(cx, &r, q.num())?)),
                None => None,
            });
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
            cx.machine();
            if !r.is_finite() {
                return large(cx);
            }
            return Ok(Some(Expr::real(if p == 0.0 { r } else { normal(cx, r)? })));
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
    if let Some([c, two]) = b.args_if(sym::POWER) {
        // True for real c, which the result then depends on.
        if two.is_int(2) && *x == Expr::frac(1, 2) && cx.decide(&Expr::fn2(sym::ELEMENT, c.clone(), Expr::symbol(sym::REALS))) == Some(true) {
            return abs(cx, c).map(Some);
        }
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
        (Num::Exact(x), Num::Exact(y)) => {
            cx.spend(Int::mul_cost(x.num().bits().max(y.num().bits()) as u64, x.den().bits().max(y.den().bits()) as u64)).ok()?;
            Some(x.cmp(&y))
        }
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
