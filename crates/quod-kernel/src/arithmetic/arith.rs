//! Sums, products and powers in normal form. Every rewrite that is not true everywhere says so through `Cx::need`.
//!
//! A sum is a number, then terms, each with a number in front, sorted, no two alike. A product is a number, `I`, roots of
//! numbers, then powers, sorted, no two with the same base. The root of a number is a product of powers of different
//! prime numbers with exponents between 0 and 1, primes with the same exponent under one root: `Sqrt[2]/2`, not
//! `1/Sqrt[2]`. A root of -1 is `(-1)^r` with `0 < r < 1`, and `I` for 1/2.
use super::digits::{self, Constant};
use super::number::{C, N};
use crate::{Cond, Cx, Kind, Stop};
use quod_expr::{cmp, flag, sym, Expr};
use quod_num::{work, Int, Rat};
use std::cmp::Ordering;

/// The difference, and where it is defined. `None` if there is none.
pub(crate) fn sub(a: &Expr, b: &Expr) -> Option<(Expr, Vec<Cond>)> {
    let mut cx = Cx::bare();
    let m = times(&mut cx, &[Expr::from(-1), b.clone()]).ok()?;
    let d = plus(&mut cx, &[a.clone(), m]).ok()?;
    Some((d, cx.conditions()))
}
/// `x`, for a value that is not 0. What is below the normal machine numbers has lost digits, or all of them.
pub(crate) fn normal(cx: &Cx, x: f64) -> Result<f64, Stop> {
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
/// What looking at, copying and sorting `n` terms costs.
fn charge(cx: &Cx, n: usize) -> Result<(), Stop> {
    if n > 4 { cx.spend(n as u64 * (8 + 2 * n.ilog2() as u64)) } else { Ok(()) }
}
fn flat(h: quod_expr::Sym, v: &[Expr]) -> Vec<Expr> {
    v.iter().flat_map(|e| e.args_if(h).map_or(std::slice::from_ref(e), |a| a)).cloned().collect()
}
/// The number that a term is a multiple of, and the rest.
pub(crate) fn split(e: &Expr) -> (C, Expr) {
    if let Some(c) = C::of(e) {
        return (c, Expr::from(1));
    }
    let Some(v) = e.args_if(sym::TIMES) else { return (C::int(1), e.clone()) };
    let Some(mut c) = v.first().and_then(C::of) else { return (C::int(1), e.clone()) };
    let mut k = 1;
    if c.is_real() && v.get(1).is_some_and(|x| x.is(sym::I)) {
        (c, k) = (C { re: N::int(0), im: c.re }, 2);
    }
    (c, one_or(sym::TIMES, v[k..].to_vec(), 1))
}
/// The value of a formula without names, beside a number that is not exact. Most terms have names, and that is seen first.
fn beside(cx: &mut Cx, e: &Expr) -> Result<Option<C>, Stop> {
    if e.flags() & (flag::INFINITE | flag::OBJ) != 0 || e.as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s)) {
        return Ok(None);
    }
    let Some(c) = Constant::new(cx, e) else { return Ok(None) };
    digits::machine(cx, &c)
}
/// The digits a constant is needed with beside `c`, if `c` is not exact.
fn decimals(c: &C) -> Option<Option<u32>> {
    match (&c.re, &c.im) {
        (N::Real(_), _) | (_, N::Real(_)) => Some(None),
        (N::Dec(_, a), N::Dec(_, b)) => Some(Some(*a.max(b))),
        (N::Dec(_, d), _) | (_, N::Dec(_, d)) => Some(Some(*d)),
        _ => None,
    }
}
fn known(cx: &mut Cx, e: &Expr, d: Option<u32>) -> Result<Option<C>, Stop> {
    match d {
        None => beside(cx, e),
        Some(d) => match Constant::new(cx, e) {
            Some(c) => digits::decimals(cx, &c, d.saturating_add(3)),
            None => Ok(None),
        },
    }
}
/// The most frequent case: two numbers, of which one is a machine number, and the other that or a short integer.
fn two(v: &[Expr]) -> Option<(f64, f64)> {
    let [a, b] = v else { return None };
    let short = |e: &Expr| e.as_i64().filter(|n| n.unsigned_abs() < 1 << 53).map(|n| n as f64);
    match (a.as_real(), b.as_real()) {
        (Some(x), Some(y)) => Some((x, y)),
        (Some(x), None) => Some((x, short(b)?)),
        (None, Some(y)) => Some((short(a)?, y)),
        _ => None,
    }
}
pub fn plus(cx: &mut Cx, v: &[Expr]) -> Result<Expr, Stop> {
    if let Some(x) = two(v).map(|(x, y)| x + y).filter(|x| x.is_finite()) {
        charge(cx, 2)?;
        cx.machine();
        return Ok(Expr::real(x));
    }
    if let Some(r) = grown(cx, v)? {
        remember(cx, &r);
        return Ok(r);
    }
    let v = flat(sym::PLUS, v);
    charge(cx, v.len())?;
    let mut c = C::int(0);
    let mut t: Vec<(C, Expr)> = vec![];
    // Terms like this may not cancel, and stay whole.
    let mut wild = vec![];
    for e in &v {
        if let Some(n) = C::of(e) {
            c = c.add(cx, &n)?;
        } else if infinite(e) {
            wild.push(e.clone());
        } else {
            t.push(split(e));
        }
    }
    if !wild.is_empty() {
        let n = |s: Size| wild.iter().filter(|e| size(e) == s).count();
        let (up, down, around) = (n(Size::Up), n(Size::Down), n(Size::Around));
        if n(Size::Lost) > 0 || around > 0 && up + down + around > 1 || up > 0 && down > 0 {
            return Ok(Expr::symbol(sym::INDETERMINATE));
        }
        if up + down + around > 0 {
            // Infinity + Infinity + 1 is Infinity.
            c = C::int(0);
            let mut seen = false;
            wild.retain(|e| size(e) == Size::Unknown || !std::mem::replace(&mut seen, true));
            t.retain(|(k, e)| !digits::is_constant(cx, &Expr::of(sym::TIMES, vec![k.expr(), e.clone()])));
        }
    }
    if t.len() > 1 {
        t.sort_by(|a, b| cmp(&a.1, &b.1));
    }
    let mut out: Vec<(C, Expr)> = vec![];
    for (k, e) in t {
        match out.last_mut() {
            Some(l) if l.1 == e => {
                l.0 = l.0.add(cx, &k)?;
                if l.0.is_zero() {
                    cx.needs(&e, &[])?;
                    // 0. x is 0., and makes a machine number of the sum.
                    if !l.0.is_exact() {
                        c = c.add(cx, &C::real(N::Real(0.0)))?;
                    }
                    out.pop();
                }
            }
            _ => out.push((k, e)),
        }
    }
    if let Some(d) = decimals(&c).filter(|_| !out.is_empty()) {
        let mut rest = vec![];
        for (k, e) in out {
            match known(cx, &e, d)? {
                Some(x) => {
                    let x = k.mul(cx, &x)?;
                    c = c.add(cx, &x)?;
                }
                None => rest.push((k, e)),
            }
        }
        out = rest;
    }
    let mut r = c.terms();
    r.extend(out.into_iter().map(|(k, e)| times_number(k, e)));
    if !wild.is_empty() {
        r.extend(wild);
        r.sort_by(cmp);
    } else if r.iter().any(|e| C::of(e).is_none() && digits::nameless(e)) {
        // The numbers among the terms may cancel though no two of them do.
        let (of, rest): (Vec<Expr>, Vec<Expr>) = r.iter().cloned().partition(digits::nameless);
        if (2..SUM).contains(&of.len()) && digits::vanishes(cx, &Expr::of(sym::PLUS, of)) {
            r = rest;
        }
    }
    let r = one_or(sym::PLUS, r, 0);
    remember(cx, &r);
    Ok(r)
}
/// Sums from here on are worth remembering, and that many of them, for a loop that adds to several.
const SUM: usize = 16;
const SUMS: usize = 4;
fn remember(cx: &mut Cx, r: &Expr) {
    if r.len() >= SUM && r.head().is(sym::PLUS) && r.flags() & (flag::INFINITE | flag::INEXACT) == 0 {
        let known = &mut cx.st_mut().sums;
        known.truncate(SUMS - 1);
        known.insert(0, r.clone());
    }
}
/// A few terms more for a sum that was made here a moment ago, and so is in order: they are put where they belong.
fn grown(cx: &mut Cx, v: &[Expr]) -> Result<Option<Expr>, Stop> {
    let [a, b] = v else { return Ok(None) };
    let known = &mut cx.st_mut().sums;
    let Some((k, sum, more)) = known.iter().enumerate().find_map(|(k, s)| if s.ptr_eq(a) { Some((k, a, b)) } else { s.ptr_eq(b).then_some((k, b, a)) }) else { return Ok(None) };
    let more = more.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(more));
    if more.len() > SUMS || more.iter().any(|e| e.flags() & (flag::INFINITE | flag::INEXACT) != 0) {
        return Ok(None);
    }
    known.remove(k);
    cx.spend(32 * more.len() as u64 + sum.len() as u64)?;
    let mut t = sum.args().to_vec();
    let lead = t.iter().take_while(|e| C::of(e).is_some()).count();
    let mut c = C::int(0);
    for e in t.drain(..lead).filter_map(|e| C::of(&e)) {
        c = c.add(cx, &e)?;
    }
    for e in more {
        if let Some(n) = C::of(e) {
            c = c.add(cx, &n)?;
            continue;
        }
        let (k, x) = split(e);
        match t.binary_search_by(|y| cmp(&split(y).1, &x)) {
            Ok(at) => {
                let k = split(&t[at]).0.add(cx, &k)?;
                if k.is_zero() {
                    cx.needs(&x, &[])?;
                    t.remove(at);
                } else {
                    t[at] = times_number(k, x);
                }
            }
            Err(at) => t.insert(at, times_number(k, x)),
        }
    }
    t.splice(0..0, c.terms());
    Ok(Some(one_or(sym::PLUS, t, 0)))
}
/// `k e`, for an `e` that is no number and has none in front.
pub(super) fn times_number(k: C, e: Expr) -> Expr {
    if k.is(1) {
        return e;
    }
    let mut f = coefficient(&k);
    f.extend_from_slice(e.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(&e)));
    Expr::of(sym::TIMES, f)
}
/// The factors a number is written with in a product.
fn coefficient(k: &C) -> Vec<Expr> {
    match k.expr() {
        e if e.is_int(1) => vec![],
        e => e.args_if(sym::TIMES).map_or_else(|| vec![e.clone()], |v| v.to_vec()),
    }
}
fn one_or(h: quod_expr::Sym, mut r: Vec<Expr>, unit: i64) -> Expr {
    match r.len() {
        0 => Expr::from(unit),
        1 => r.remove(0),
        _ => Expr::of(h, r),
    }
}
/// Roots of numbers in a product, taken apart into powers of numbers without common factors.
struct Roots {
    /// The exponent of -1.
    unit: Rat,
    of: Vec<(Int, Rat)>,
}
/// Work spent on finding the prime factors of a number under a root. What is not found stays together, which is right too.
const FACTORING: u64 = 3_000_000;
/// Longer numbers are not taken apart: a single trial division costs too much.
const LONGEST: usize = 4096;
/// Numbers from here on are worth remembering: the elements of `l/Sqrt[n]` all ask for the factors of `n`.
const LONG: usize = 24;
fn factors(cx: &mut Cx, n: &Int) -> Vec<(Int, u32)> {
    if n.bits() > LONGEST {
        return vec![(n.clone(), 1)];
    }
    if n.bits() < LONG {
        return quod_num::prime::factor_with(n, FACTORING).0;
    }
    let known = &mut cx.st_mut().factored;
    if let Some((_, v)) = known.iter().find(|x| x.0 == *n) {
        return v.clone();
    }
    let v = quod_num::prime::factor_with(n, FACTORING).0;
    if !quod_num::work::stopped() {
        known.truncate(7);
        known.insert(0, (n.clone(), v.clone()));
    }
    v
}
impl Roots {
    fn new() -> Roots {
        Roots { unit: Rat::zero(), of: vec![] }
    }
    fn put(&mut self, cx: &mut Cx, n: &Int, q: &Rat) {
        if n.is_one() {
            return;
        }
        for (p, k) in factors(cx, n) {
            let q = q * &Rat::from(k as i64);
            match self.of.iter_mut().find(|x| x.0 == p) {
                Some(x) => x.1 = &x.1 + &q,
                None => self.of.push((p, q)),
            }
        }
    }
    /// `b^q` for a `b` other than 0.
    fn power(&mut self, cx: &mut Cx, b: &Rat, q: &Rat) {
        if b.is_neg() {
            self.unit = &self.unit + q;
        }
        self.put(cx, &b.num().abs(), q);
        self.put(cx, b.den(), &-q);
    }
    /// Whole powers go into the number `c` in front; what is left is written down.
    fn finish(mut self, cx: &mut Cx, c: &mut C) -> Result<Vec<Expr>, Stop> {
        let mut groups: Vec<(Rat, Int)> = vec![];
        for (p, q) in self.of {
            let k = q.floor();
            if !k.is_zero() {
                let whole = exact_power(cx, &Rat::from(p.clone()), &k)?;
                *c = c.mul(cx, &C::real(N::Exact(whole)))?;
            }
            let q = q - Rat::from(k);
            if q.is_zero() {
                continue;
            }
            match groups.iter_mut().find(|g| g.0 == q) {
                Some(g) => g.1 = cx.afford(g.1.try_mul(&p))?,
                None => groups.push((q, p)),
            }
        }
        if self.unit != Rat::zero() && c.is_exact() && c.re.is(0) {
            // I is a root of -1 as well.
            (*c, self.unit) = (C::real(c.im.clone()), self.unit + Rat::frac(1, 2));
        }
        let half = &self.unit / &Rat::from(2);
        let mut t = &(&half - &Rat::from(half.floor())) * &Rat::from(2);
        if t >= Rat::from(1) {
            (*c, t) = (c.neg(), t - Rat::from(1));
        }
        let mut v = vec![];
        if t == Rat::frac(1, 2) {
            *c = c.mul(cx, &C::i())?;
        } else if !t.is_zero() {
            v.push(Expr::fn2(sym::POWER, Expr::from(-1), Expr::rat(t)));
        }
        v.extend(groups.into_iter().map(|(q, p)| Expr::fn2(sym::POWER, Expr::int(p), Expr::rat(q))));
        v.sort_by(cmp);
        Ok(v)
    }
}
pub fn times(cx: &mut Cx, v: &[Expr]) -> Result<Expr, Stop> {
    if let Some(x) = two(v).map(|(x, y)| x * y).filter(|x| x.is_normal()) {
        charge(cx, 2)?;
        cx.machine();
        return Ok(Expr::real(x));
    }
    let v = flat(sym::TIMES, v);
    charge(cx, v.len())?;
    let (mut c, mut roots, mut rest) = (C::int(1), Roots::new(), vec![]);
    for e in &v {
        if let Some(n) = C::of(e) {
            c = c.mul(cx, &n)?;
        } else if let Some((b, q)) = e.args_if(sym::POWER).and_then(|a| Some((a[0].as_rat()?, a.get(1)?.as_rat()?))).filter(|x| !x.0.is_zero()) {
            roots.power(cx, &b, &q);
        } else {
            rest.push(e.clone());
        }
    }
    if c.is_zero() {
        let c = c.expr();
        if rest.iter().any(is_infinite) {
            return Ok(Expr::symbol(sym::INDETERMINATE));
        }
        if rest.iter().any(infinite) {
            // 0 f[Infinity] is 0 only if f has a finite value there.
            return Ok(Expr::of(sym::TIMES, std::iter::once(c).chain(rest).collect()));
        }
        rest.iter().try_for_each(|e| cx.needs(e, &[]))?;
        return Ok(c);
    }
    if rest.iter().any(|e| e.is(sym::INDETERMINATE)) {
        return Ok(Expr::symbol(sym::INDETERMINATE));
    }
    let mut r = roots.finish(cx, &mut c)?;
    if let Some(d) = decimals(&c).filter(|_| !rest.is_empty() || !r.is_empty()) {
        for e in r.drain(..).chain(std::mem::take(&mut rest)).collect::<Vec<_>>() {
            match known(cx, &e, d)? {
                Some(x) => c = c.mul(cx, &x)?,
                None => rest.push(e),
            }
        }
    }
    let endless = |e: &Expr| e.is(sym::INFINITY) || e.is(sym::COMPLEX_INFINITY);
    if rest.iter().any(endless) {
        if let Some(v) = unbounded(cx, &c, &r, &rest)? {
            return Ok(v);
        }
    }
    let mut t: Vec<(Expr, Expr)> = rest.iter().map(|e| e.base_exp()).collect();
    if t.len() > 1 {
        t.sort_by(|a, b| cmp(&a.0, &b.0));
    }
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
    // Powers that came together may be something simpler: 2^x 2^(1 - x), E^(I Pi/3) E^(2 I Pi/3), a^x a^(2 - x).
    let mut more = false;
    let mut last = usize::MAX;
    for (at, _) in &added {
        if std::mem::replace(&mut last, *at) == *at {
            continue;
        }
        let (b, s) = &mut out[*at];
        if !s.is_int(0) && !s.is_int(1) {
            if let Some(v) = power(cx, b, s)? {
                (*b, *s, more) = (v, Expr::from(1), true);
            }
        }
    }
    out.retain(|t| !t.1.is_int(0) || infinite(&t.0));
    for p in lost {
        cx.need(p)?;
    }
    if c.is(-1) && r.is_empty() && !more {
        if let [(b, x)] = &out[..] {
            if let Some(v) = b.args_if(sym::PLUS).filter(|_| x.is_int(1) && !infinite(b)) {
                // -(a + b) is -a - b, or a - (a + b) would not be -b.
                charge(cx, v.len())?;
                return Ok(Expr::of(sym::PLUS, v.iter().map(|t| {
                    let (k, e) = split(t);
                    if e.is_int(1) { k.neg().expr() } else { times_number(k.neg(), e) }
                }).collect()));
            }
        }
    }
    let mut f = coefficient(&c);
    f.append(&mut r);
    f.extend(out.into_iter().map(|(b, x)| if x.is_int(1) { b } else { Expr::fn2(sym::POWER, b, x) }));
    if more { times(cx, &f) } else { Ok(one_or(sym::TIMES, f, 1)) }
}
/// A product in which something infinite stands, if nothing in it has a name.
fn unbounded(cx: &mut Cx, c: &C, roots: &[Expr], rest: &[Expr]) -> Result<Option<Expr>, Stop> {
    let (big, small): (Vec<&Expr>, Vec<&Expr>) = rest.iter().partition(|e| e.is(sym::INFINITY) || e.is(sym::COMPLEX_INFINITY));
    let mut minus = c.re.is_neg();
    for e in &small {
        let Some(k) = (if infinite(e) { None } else { Constant::new(cx, e) }) else { return Ok(None) };
        match digits::sign(&k) {
            Some(s) => minus ^= s < 0,
            None => return Ok(None),
        }
    }
    if big.iter().any(|e| e.is(sym::COMPLEX_INFINITY)) {
        return Ok(Some(Expr::symbol(sym::COMPLEX_INFINITY)));
    }
    let up = Expr::symbol(sym::INFINITY);
    let turned = roots.iter().any(|r| r.args()[0].is_int(-1));
    if c.is_real() && !turned {
        return Ok(Some(if minus { Expr::fn2(sym::TIMES, Expr::from(-1), up) } else { up }));
    }
    if c.re.is(0) && !turned {
        let down = c.im.is_neg() ^ minus;
        let mut f = if down { vec![Expr::from(-1)] } else { vec![] };
        f.extend([Expr::symbol(sym::I), up]);
        return Ok(Some(Expr::of(sym::TIMES, f)));
    }
    cx.refuse(Kind::Unsupported, "An infinity in this direction has no name here")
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
    Ok(super::complex::abs(cx, e)?.unwrap_or_else(|| Expr::fn1(sym::ABS, e.clone())))
}
/// `z^n` for an exact complex number other than 0.
fn gauss_power(cx: &mut Cx, z: &C, n: &Int) -> Result<C, Stop> {
    // Powers of I go round.
    if z.re.is(0) && z.im.exact().is_some_and(|r| r.abs().is_one()) {
        let k = n.div_floor(&Int::from(4)).1.to_i64().unwrap_or(0);
        let k = if z.im.is_neg() { (4 - k) % 4 } else { k };
        return Ok(match k {
            0 => C::int(1),
            1 => C::i(),
            2 => C::int(-1),
            _ => C::i().neg(),
        });
    }
    let Some(k) = n.abs().to_u64().filter(|k| *k < 1 << 40) else { return cx.refuse(Kind::Budget, "This power is too large to write down") };
    let mut r = C::int(1);
    for i in (0..64 - k.leading_zeros()).rev() {
        cx.spend(8)?;
        r = r.mul(cx, &r)?;
        if k >> i & 1 == 1 {
            r = r.mul(cx, z)?;
        }
    }
    if n.is_neg() { r.inv(cx) } else { Ok(r) }
}
/// The principal root of an exact complex number, if it is one itself: 2 + I for 3 + 4 I.
fn gauss_root(cx: &mut Cx, z: &C) -> Result<Option<C>, Stop> {
    let (Some(a), Some(b)) = (z.re.exact(), z.im.exact()) else { return Ok(None) };
    let two = Int::from(2);
    let square = cx.afford(cx.afford(a.try_mul(a))?.try_add(&cx.afford(b.try_mul(b))?))?;
    let Some(m) = exact_root(cx, &square, &two)? else { return Ok(None) };
    let half = &(&m + a) / &Rat::from(2);
    if !(half > Rat::zero()) {
        return Ok(None);
    }
    let Some(x) = exact_root(cx, &half, &two)? else { return Ok(None) };
    let y = &(b / &x) / &Rat::from(2);
    Ok(Some(C { re: N::Exact(x), im: N::Exact(y) }))
}
/// A power of an exact number other than 0 with a fraction as exponent.
fn root(cx: &mut Cx, b: &C, q: &Rat) -> Result<Option<Expr>, Stop> {
    let mut r = Roots::new();
    let mut c = C::int(1);
    match b.as_rat() {
        Some(p) => r.power(cx, p, q),
        None if b.re.is(0) => {
            // (I m)^q, where I is (-1)^(1/2) and -I is (-1)^(-1/2)
            let m = b.im.exact().unwrap();
            let h = q / &Rat::from(2);
            r.unit = if m.is_neg() { -&h } else { h };
            r.power(cx, &m.abs(), q);
        }
        None => {
            if *q.den() != Int::from(2) {
                return Ok(None);
            }
            return match gauss_root(cx, b)? {
                Some(z) => Ok(Some(gauss_power(cx, &z, q.num())?.expr())),
                None => Ok(None),
            };
        }
    }
    let v = r.finish(cx, &mut c)?;
    let mut f = coefficient(&c);
    f.extend(v);
    Ok(Some(one_or(sym::TIMES, f, 1)))
}
/// Everything that is known about powers and roots is here, so that `Sqrt[4]`, `4^(1/2)` and what a rewrite makes of them
/// are the same. `None`: the power stands for itself.
pub fn power(cx: &mut Cx, b: &Expr, x: &Expr) -> Result<Option<Expr>, Stop> {
    let v = power_of(cx, b, x)?;
    Ok(v.filter(|v| v.args_if(sym::POWER).is_none_or(|a| a[0] != *b || a[1] != *x)))
}
fn power_of(cx: &mut Cx, b: &Expr, x: &Expr) -> Result<Option<Expr>, Stop> {
    let named = |s| Ok(Some(Expr::symbol(s)));
    if b.is(sym::INDETERMINATE) || x.is(sym::INDETERMINATE) {
        return named(sym::INDETERMINATE);
    }
    let (m, n) = (C::of(b), C::of(x));
    if let (Some(p), Some(q)) = (&m, &n) {
        if p.is_exact() && q.is_exact() {
            if let Some(q) = q.as_rat() {
                if p.is_zero() {
                    return Ok(Some(if q.is_zero() { Expr::symbol(sym::INDETERMINATE) } else if q.is_neg() { Expr::symbol(sym::COMPLEX_INFINITY) } else { Expr::from(0) }));
                }
                return Ok(match (p.as_rat(), q.is_int()) {
                    (Some(p), true) => Some(Expr::rat(exact_power(cx, p, q.num())?)),
                    (None, true) => Some(gauss_power(cx, p, q.num())?.expr()),
                    _ => root(cx, p, q)?,
                });
            }
        } else if let (N::Real(_) | N::Exact(_), N::Real(_) | N::Exact(_), true) = (&p.re, &q.re, p.is_real() && q.is_real()) {
            let (p, q) = (p.re.float(cx)?, q.re.float(cx)?);
            if p == 0.0 && q <= 0.0 {
                return named(if q == 0.0 { sym::INDETERMINATE } else { sym::COMPLEX_INFINITY });
            }
            let r = p.powf(q);
            if r.is_normal() || p == 0.0 && r == 0.0 {
                cx.machine();
                return Ok(Some(Expr::real(r)));
            }
        }
    }
    if let Some(y) = x.as_real().filter(|_| b.is(sym::E)).map(f64::exp).filter(|y| y.is_normal()) {
        cx.machine();
        return Ok(Some(Expr::real(y)));
    }
    if (b.flags() | x.flags()) & flag::INEXACT != 0 {
        if let Some(v) = digits::inexact(cx, &Expr::fn2(sym::POWER, b.clone(), x.clone()))? {
            return Ok(Some(v.expr()));
        }
    }
    if x.is_int(1) {
        return Ok(Some(b.clone()));
    }
    // 0^x is 0 to the right of the imaginary axis, infinite to the left, and nothing on it.
    if b.is_int(0) && x.bloom() == 0 {
        if let Some(z) = Constant::new(cx, x).and_then(|c| c.enclose(200)) {
            match z.re.sign() {
                Some(s) if s > 0 => return Ok(Some(b.clone())),
                Some(s) if s < 0 => return named(sym::COMPLEX_INFINITY),
                Some(_) => return named(sym::INDETERMINATE),
                None => {}
            }
        }
    }
    if (b.flags() | x.flags()) & flag::INFINITE != 0 {
        if let Some(v) = endless(cx, b, x)? {
            return Ok(Some(v));
        }
        if x.is_int(0) {
            return Ok(is_infinite(b).then(|| Expr::symbol(sym::INDETERMINATE)));
        }
        return Ok(None);
    }
    if x.is_int(0) {
        cx.needs(b, &[])?;
        cx.need(Expr::fn2(sym::UNEQUAL, b.clone(), Expr::from(0)))?;
        return Ok(Some(Expr::from(1)));
    }
    if b.is_int(1) {
        cx.needs(x, &[])?;
        return Ok(Some(b.clone()));
    }
    if b.is(sym::E) {
        return exponential(cx, x);
    }
    if let Some(m) = m.as_ref().filter(|m| m.is_exact() && !m.is_zero()) {
        if let Some(v) = to_a_name(cx, b, m, x)? {
            return Ok(Some(v));
        }
    }
    if let Some([c, y]) = b.args_if(sym::POWER) {
        let q = x.as_rat();
        let whole = q.as_ref().is_some_and(|q| q.is_int());
        let real = |e: &Expr| Expr::fn2(sym::ELEMENT, e.clone(), Expr::symbol(sym::REALS));
        if whole || cx.decide(&Expr::of(sym::AND, vec![Expr::fn2(sym::GREATER, c.clone(), Expr::from(0)), real(y)])) == Some(true) {
            let e = times(cx, &[y.clone(), x.clone()])?;
            let r = match power(cx, c, &e)? {
                Some(r) => r,
                None => Expr::fn2(sym::POWER, c.clone(), e),
            };
            // Defined where c^y was, and c^(x y) may be in more places.
            cx.needs(b, std::slice::from_ref(&r))?;
            return Ok(Some(r));
        }
        // (c^2)^(1/2) is Abs[c] for real c, which the result then depends on.
        if let (Some(q), Some(k)) = (q, y.as_int().filter(|k| k.is_even())) {
            if cx.decide(&real(c)) == Some(true) {
                let e = &q * &Rat::from(k.clone());
                let c = if e.is_int() && e.num().is_even() { c.clone() } else { abs(cx, c)? };
                let r = Expr::fn2(sym::POWER, c, Expr::rat(e));
                let r = match power(cx, &r.args()[0], &r.args()[1])? {
                    Some(v) => v,
                    None => r,
                };
                cx.needs(b, std::slice::from_ref(&r))?;
                return Ok(Some(r));
            }
        }
    }
    let Some(f) = b.args_if(sym::TIMES) else { return Ok(None) };
    let raise = |cx: &mut Cx, t: &Expr| Ok::<_, Stop>(power(cx, t, x)?.unwrap_or_else(|| Expr::fn2(sym::POWER, t.clone(), x.clone())));
    if x.as_int().is_some() {
        let v: Result<Vec<Expr>, Stop> = f.iter().map(|t| raise(cx, t)).collect();
        return Ok(Some(times(cx, &v?)?));
    }
    // A positive number can always be taken out: (4 x)^(1/2) = 2 x^(1/2).
    let (mut out, mut stay) = (vec![], vec![]);
    for t in f {
        match N::of(t) {
            Some(n) if !n.is_neg() => out.push(t.clone()),
            Some(n) if !n.is(-1) => {
                out.push(n.neg().expr());
                stay.push(Expr::from(-1));
            }
            Some(_) => stay.push(t.clone()),
            None => match Constant::new(cx, t).and_then(|c| digits::sign(&c)) {
                Some(1) => out.push(t.clone()),
                // Where something is known about x and it is real, x^2 comes out of (x^2 y)^(1/2)
                _ if !cx.facts().all().is_empty() && comes_out(cx, t, x) => out.push(t.clone()),
                _ => stay.push(t.clone()),
            },
        }
    }
    if out.is_empty() {
        return Ok(None);
    }
    let mut v = out.iter().map(|t| raise(cx, t)).collect::<Result<Vec<Expr>, Stop>>()?;
    if !stay.is_empty() {
        let s = times(cx, &stay)?;
        v.push(raise(cx, &s)?);
    }
    Ok(Some(times(cx, &v)?))
}
/// Is `t` an even power of a real number whose power `x` has no root left?
fn comes_out(cx: &mut Cx, t: &Expr, x: &Expr) -> bool {
    let (Some([b, k]), Some(q)) = (t.args_if(sym::POWER), x.as_rat()) else { return false };
    let Some(k) = k.as_int().filter(|k| k.is_even()) else { return false };
    (&q * &Rat::from(k.clone())).is_int() && cx.decide(&Expr::fn2(sym::ELEMENT, b.clone(), Expr::symbol(sym::REALS))) == Some(true)
}
/// Powers of infinities, and powers with one as exponent, as far as they have a value.
fn endless(cx: &mut Cx, b: &Expr, x: &Expr) -> Result<Option<Expr>, Stop> {
    let named = |s| Ok(Some(Expr::symbol(s)));
    let zero = || Ok(Some(Expr::from(0)));
    let sign = |cx: &Cx, e: &Expr| N::of(e).map(|n| if n.is_zero() { 0 } else if n.is_neg() { -1 } else { 1 }).or_else(|| digits::sign(&Constant::new(cx, e)?));
    match (size(b), size(x)) {
        (Size::Up | Size::Around, Size::Finite) => match sign(cx, x) {
            Some(1) => Ok(Some(b.clone())),
            Some(-1) => zero(),
            _ => Ok(None),
        },
        (Size::Down, Size::Finite) => match x.as_int() {
            Some(n) if n.is_neg() => zero(),
            Some(n) if n.is_even() && !n.is_zero() => named(sym::INFINITY),
            Some(n) if !n.is_zero() => Ok(Some(b.clone())),
            _ => Ok(None),
        },
        (Size::Finite, s @ (Size::Up | Size::Down)) => {
            let Some(p) = sign(cx, b) else { return Ok(None) };
            if p == 0 {
                return if s == Size::Up { zero() } else { named(sym::COMPLEX_INFINITY) };
            }
            let m = if p > 0 { b.clone() } else { times(cx, &[Expr::from(-1), b.clone()])? };
            let less = plus(cx, &[m, Expr::from(-1)])?;
            let grows = match sign(cx, &less) {
                Some(0) => return named(sym::INDETERMINATE),
                Some(k) => (k > 0) == (s == Size::Up),
                None => return Ok(None),
            };
            if !grows { zero() } else { named(if p > 0 { sym::INFINITY } else { sym::COMPLEX_INFINITY }) }
        }
        (Size::Up, Size::Up) => named(sym::INFINITY),
        (Size::Up | Size::Down | Size::Around, Size::Down) => zero(),
        (Size::Finite, Size::Around) | (Size::Around | Size::Down, Size::Up | Size::Around) | (Size::Up, Size::Around) => named(sym::INDETERMINATE),
        _ => Ok(None),
    }
}
/// `E^x`: logarithms and multiples of `I Pi` in the exponent are taken out.
fn exponential(cx: &mut Cx, x: &Expr) -> Result<Option<Expr>, Stop> {
    let v = x.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(x));
    let (mut out, mut stay) = (vec![], vec![]);
    charge(cx, v.len())?;
    for t in v {
        let (k, r) = split(t);
        if let Some([u]) = r.args_if(sym::LOG).filter(|a| a.len() == 1) {
            let k = k.expr();
            let p = match power(cx, u, &k)? {
                Some(p) => p,
                None => Expr::fn2(sym::POWER, u.clone(), k),
            };
            cx.needs(&r, std::slice::from_ref(&p))?;
            out.push(p);
        } else if r.is(sym::PI) && k.re.is(0) && k.im.exact().is_some() {
            let p = Expr::fn2(sym::POWER, Expr::from(-1), k.im.expr());
            out.push(power(cx, &p.args()[0], &p.args()[1])?.unwrap_or(p));
        } else {
            stay.push(t.clone());
        }
    }
    if out.is_empty() {
        return Ok(None);
    }
    match stay.len() {
        0 => {}
        1 if stay[0].is_int(1) => out.push(Expr::symbol(sym::E)),
        1 => out.push(Expr::fn2(sym::POWER, Expr::symbol(sym::E), stay.remove(0))),
        _ => out.push(Expr::fn2(sym::POWER, Expr::symbol(sym::E), Expr::of(sym::PLUS, stay))),
    }
    times(cx, &out).map(Some)
}
/// An exact number `m` other than 0, to a power with a name in it.
fn to_a_name(cx: &mut Cx, b: &Expr, m: &C, x: &Expr) -> Result<Option<Expr>, Stop> {
    // 2^(1 + x) is 2 2^x.
    if let Some([k, rest @ ..]) = x.args_if(sym::PLUS) {
        if let Some(whole) = k.as_rat() {
            let r = one_or(sym::PLUS, rest.to_vec(), 0);
            // Roots of complex numbers stay, and would come together with the rest again.
            let (k, r) = if m.as_rat().is_some() || whole.is_int() {
                (k.clone(), r)
            } else {
                let n = whole.floor();
                if n.is_zero() {
                    return Ok(None);
                }
                (Expr::int(n.clone()), plus(cx, &[Expr::rat(whole - &Rat::from(n)), r])?)
            };
            let k = &k;
            let p = power(cx, b, k)?.unwrap_or_else(|| Expr::fn2(sym::POWER, b.clone(), k.clone()));
            let q = power(cx, b, &r)?.unwrap_or_else(|| Expr::fn2(sym::POWER, b.clone(), r));
            return times(cx, &[p, q]).map(Some);
        }
    }
    match m.as_rat() {
        // (1/2)^x is 2^(-x).
        Some(p) if p.num().is_one() => {
            let y = times(cx, &[Expr::from(-1), x.clone()])?;
            let n = Expr::int(p.den().clone());
            Ok(Some(power(cx, &n, &y)?.unwrap_or_else(|| Expr::fn2(sym::POWER, n, y))))
        }
        Some(p) if *p == Rat::from(-1) => {
            let (k, r) = split(x);
            let Some(k) = k.as_rat().filter(|k| k.is_int() && !k.is_one()) else {
                return Ok(cx.even(x).map(|even| if even { 1.into() } else { (-1).into() }));
            };
            if cx.decide(&Expr::fn2(sym::ELEMENT, r.clone(), Expr::symbol(sym::INTEGERS))) != Some(true) {
                return Ok(None);
            }
            Ok(Some(if k.num().is_even() { Expr::from(1) } else { Expr::fn2(sym::POWER, b.clone(), r) }))
        }
        _ => Ok(None),
    }
}
/// How two numbers compare. Numbers that are not exact count as equal where they differ only in digits that are not certain,
/// as in Wolfram.
pub fn compare(cx: &mut Cx, a: &Expr, b: &Expr) -> Option<Ordering> {
    let (x, y) = (N::of(a)?, N::of(b)?);
    match (&x, &y) {
        // Without the budget for it nothing is known.
        (N::Exact(x), N::Exact(y)) => Some(x.num().try_mul(y.den())?.cmp(&y.num().try_mul(x.den())?)),
        (N::Real(_), _) | (_, N::Real(_)) => {
            cx.machine();
            let (Ok(a), Ok(b)) = (x.float(cx), y.float(cx)) else { return exactly(&x, &y) };
            if !(a.is_finite() && b.is_finite()) {
                return exactly(&x, &y);
            }
            if (a - b).abs() <= a.abs().max(b.abs()) * (0.5f64).powi(46) { Some(Ordering::Equal) } else { a.partial_cmp(&b) }
        }
        _ => {
            // At least one unit of the last digit that is written, so that rounding there makes no difference.
            let e = |n: &N| if let N::Dec(r, d) = n { r.abs() * Rat::from(10) / Rat::from(Int::from(10).pow(*d as u64)) } else { Rat::zero() };
            let o = exactly(&x, &y)?;
            let (N::Exact(p) | N::Dec(p, _), N::Exact(q) | N::Dec(q, _)) = (&x, &y) else { return Some(o) };
            Some(if (p - q).abs() <= e(&x) + e(&y) { Ordering::Equal } else { o })
        }
    }
}
/// For numbers that do not fit into machine numbers.
fn exactly(x: &N, y: &N) -> Option<Ordering> {
    let f = |n: &N| match n {
        N::Exact(r) | N::Dec(r, _) => Some(r.clone()),
        N::Real(r) => Rat::from_f64(*r),
    };
    Some(f(x)?.cmp(&f(y)?))
}
