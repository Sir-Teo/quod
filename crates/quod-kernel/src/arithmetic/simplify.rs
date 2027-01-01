//! The shortest form of a formula, and antiderivatives of polynomials.
//!
//! `Simplify` is a search: every rewriting in `WAYS` is tried on the shortest formulas found so far, from the inside to the
//! outside, and the shortest result is taken. All ways are identities. Still the winner is compared with the question once
//! more, by the checker or at points with certified numbers, and is not given if that fails.
use super::arith;
use super::digits::{self, Constant};
use super::number::C;
use super::{given, poly};
use super::transform::{self as tr, add, mul, walk, E};
use crate::language::view;
use crate::prov::{Basis, Basis::*, Prov, Why};
use crate::{Cond, Cx, Found, Kind, Span, Stop};
use quod_check::Proof;
use quod_expr::{flag, sym, Expr, Node, Sym};
use quod_num::work::{self, with_prec};
use quod_num::{ComplexBall, Int, Rat};
use quod_poly::convert::{from_poly, to_poly, Gens};
use quod_poly::Poly;
use std::collections::{HashMap, HashSet};

/// Is this what a proof for `Simplify` has to say?
pub(super) fn says(a: &[Expr], v: &Expr, claim: &Expr) -> bool {
    *claim == Expr::fn2(sym::EQUAL, a[0].clone(), v.clone())
}
/// `LeafCount`: heads count too, and a fraction or a complex number as three.
pub(super) fn leaves(e: &Expr) -> i64 {
    count(e, &|e| match e.node() {
        Node::Rat(_) => Ok(3),
        _ if view::complex(e) => Ok(3),
        _ if e.is_atom() => Ok(1),
        _ => Err(view::grouped(e)),
    })
}
/// `leaf` gives the measure of a leaf, or the parts of anything else as a call.
fn count(e: &Expr, leaf: &dyn Fn(&Expr) -> Result<i64, Expr>) -> i64 {
    if e.leaves() > 10_000 {
        return count_shared(e, leaf);
    }
    let (mut n, mut todo) = (0i64, vec![e.clone()]);
    while let Some(e) = todo.pop() {
        if !work::spend(2) {
            break;
        }
        let e = match leaf(&e) {
            Ok(k) => {
                n = n.saturating_add(k);
                continue;
            }
            Err(e) => e,
        };
        todo.push(e.head().clone());
        todo.extend((0..e.len()).filter_map(|k| e.at(k)));
    }
    n
}
/// The same where a part that occurs in many places is looked at once.
fn count_shared(e: &Expr, leaf: &dyn Fn(&Expr) -> Result<i64, Expr>) -> i64 {
    let mut done: HashMap<Expr, i64> = HashMap::new();
    let mut todo = vec![(e.clone(), false)];
    while let Some((e, ready)) = todo.pop() {
        if done.contains_key(&e) || !work::spend(8) {
            continue;
        }
        let seen = match leaf(&e) {
            Ok(n) => {
                done.insert(e, n);
                continue;
            }
            Err(e) => e,
        };
        let parts: Vec<Expr> = std::iter::once(seen.head().clone()).chain((0..seen.len()).filter_map(|k| seen.at(k))).collect();
        if ready {
            let n = parts.iter().fold(0i64, |n, t| n.saturating_add(done.get(t).copied().unwrap_or(1)));
            done.insert(e, n);
        } else {
            todo.push((e, true));
            todo.extend(parts.into_iter().map(|t| (t, false)));
        }
    }
    done.get(e).copied().unwrap_or(i64::MAX)
}
/// The measure of `Simplify`: leaves, and digits of numbers. A minus sign counts.
pub(crate) fn cost(e: &Expr) -> i64 {
    let int = |n: &Int| if n.is_zero() { 1 } else { (n.bits() as f64 * std::f64::consts::LOG10_2) as i64 + 1 + n.is_neg() as i64 };
    count(e, &|e| match e.node() {
        Node::Int(_) => Ok(int(&e.as_int().unwrap())),
        Node::Rat(_) => {
            let r = e.as_rat().unwrap();
            Ok(int(r.num()) + int(r.den()) + 1)
        }
        Node::Real(_) | Node::Dec(..) => Ok(2),
        _ if e.is_atom() => Ok(1),
        _ => Err(e.clone()),
    })
}

// ---------- the ways ----------
/// When a way is worth trying.
#[derive(Clone, Copy, PartialEq)]
enum For {
    Any,
    /// There are sines, cosines or the like.
    Trig,
    /// There are exponentials.
    Exp,
    Logs,
    /// Roots, or powers with a name in the exponent.
    Roots,
    /// `n!` and what belongs to it.
    Factorials,
    /// A number in which something may be found.
    Constant,
}
/// A way, for `Simplify` too or only for `FullSimplify`, and whether it may only be taken where it needs no new condition.
struct Way {
    of: For,
    full: bool,
    sure: bool,
    run: fn(&mut Cx, &Expr) -> E,
}
const fn way(of: For, full: bool, sure: bool, run: fn(&mut Cx, &Expr) -> E) -> Way {
    Way { of, full, sure, run }
}
const WAYS: &[Way] = &[
    way(For::Any, false, false, poly::together),
    way(For::Any, false, false, poly::factor),
    way(For::Any, false, false, poly::expand),
    way(For::Any, false, false, over_expanded),
    way(For::Any, false, false, |cx, e| poly::apart(cx, e, None)),
    way(For::Any, false, false, poly::factor_terms),
    way(For::Any, false, false, collected),
    way(For::Any, false, false, grouped),
    way(For::Any, false, false, spread),
    way(For::Any, false, true, squares),
    way(For::Any, false, true, given::arcs),
    way(For::Trig, false, false, |cx, e| tr::pythagoras(cx, e, 0)),
    way(For::Trig, false, false, |cx, e| tr::pythagoras(cx, e, 1)),
    way(For::Trig, false, false, tr::in_sines),
    way(For::Trig, false, false, tr::in_all_six),
    way(For::Trig, false, false, tr::trig_reduce),
    way(For::Trig, false, false, tr::trig_expand),
    way(For::Trig, false, false, half_angles),
    way(For::Trig, false, false, tr::trig_factor),
    way(For::Trig, true, false, |cx, e| {
        let v = tr::to_exp(cx, e)?;
        let v = poly::together(cx, &v)?;
        tr::from_exp(cx, &v)
    }),
    way(For::Trig, false, false, phase),
    way(For::Trig, false, false, exponential),
    way(For::Exp, false, false, hyperbolic),
    way(For::Exp, true, false, tr::from_exp),
    way(For::Logs, false, true, |cx, e| tr::log_combine(cx, e, true)),
    way(For::Logs, false, true, |cx, e| tr::power_expand(cx, e, true, true)),
    way(For::Roots, false, true, |cx, e| tr::power_expand(cx, e, false, true)),
    way(For::Roots, false, true, one_root),
    way(For::Roots, false, false, squares_out),
    way(For::Roots, false, false, no_roots_below),
    way(For::Factorials, false, false, tr::function_expand),
    way(For::Constant, false, false, recognized),
];
fn fits(cx: &Cx, w: &Way, e: &Expr, trig: bool) -> bool {
    let has = |f: &dyn Fn(&Expr) -> bool| e.any(&mut |t| f(t));
    match w.of {
        For::Any => !e.is_atom(),
        For::Trig => trig,
        For::Exp => has(&|t| t.args_if(sym::POWER).is_some_and(|a| a[0].is(sym::E))),
        For::Logs => has(&|t| t.head_sym() == Some(sym::LOG)),
        For::Roots => has(&|t| t.args_if(sym::POWER).is_some_and(|a| a[1].as_int().is_none() && !a[0].is(sym::E))),
        For::Factorials => has(&|t| t.head_sym().is_some_and(|h| matches!(h.name(), "Factorial" | "Gamma" | "Binomial"))),
        For::Constant => e.bloom() == 0 && !e.is_atom() || digits::is_constant(cx, e) && C::of(e).is_none(),
    }
}
/// A quotient with both sides multiplied out.
fn over_expanded(cx: &mut Cx, e: &Expr) -> E {
    let v = poly::together(cx, e)?;
    let (n, d) = poly::sides(cx, &v)?;
    let (n, d) = (poly::expand(cx, &n)?, poly::expand(cx, &d)?);
    let d = poly::raise(cx, &d, &(-1).into())?;
    arith::times(cx, &[n, d])
}
/// Ordered by the name that shortens most.
fn collected(cx: &mut Cx, e: &Expr) -> E {
    let v = poly::variables(cx, e)?;
    let mut best = e.clone();
    for x in v.args().iter().take(6) {
        let v = poly::collect(cx, e, std::slice::from_ref(x), None)?;
        if cost(&v) < cost(&best) {
            best = v;
        }
    }
    Ok(best)
}
/// Two terms at a time over one denominator or with common factors, where the whole sum has none.
fn grouped(cx: &mut Cx, e: &Expr) -> E {
    let Some(v) = e.args_if(sym::PLUS).filter(|v| (3..=8).contains(&v.len())) else { return Ok(e.clone()) };
    let mut v = v.to_vec();
    let mut i = 0;
    while i < v.len() {
        let mut j = i + 1;
        while j < v.len() {
            let s = arith::plus(cx, &[v[i].clone(), v[j].clone()])?;
            let f = poly::factor(cx, &s)?;
            if cost(&f) < cost(&v[i]).saturating_add(cost(&v[j])) {
                v[i] = f;
                v.remove(j);
                j = i + 1;
            } else {
                j += 1;
            }
        }
        i += 1;
    }
    add(cx, &v)
}
/// Numbers multiplied into sums: `2 (a + 2)` as `2 a + 4`.
fn spread(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let Some([k, rest @ ..]) = t.args_if(sym::TIMES).filter(|v| C::of(&v[0]).is_some()) else { return Ok(None) };
        // A number goes into a sum above, and what is left of its denominator into one below.
        let r = k.as_rat();
        let up = |x: &Expr| x.args_if(sym::PLUS).is_some();
        let down = |x: &Expr| x.args_if(sym::POWER).is_some_and(|a| a[1].is_int(-1) && up(&a[0]));
        let mut v = rest.to_vec();
        let mut left = k.clone();
        let mut hit = false;
        if let Some(r) = r.filter(|r| !r.is_int()) {
            if let Some(i) = v.iter().position(down) {
                let d = arith::times(cx, &[Expr::int(r.den().clone()), v[i].args()[0].clone()])?;
                let d = poly::expand(cx, &d)?;
                v[i] = poly::raise(cx, &d, &(-1).into())?;
                left = Expr::int(r.num().clone());
                hit = true;
            }
        }
        if let Some(i) = v.iter().position(up).filter(|_| !left.is_int(1)) {
            let mut s = vec![];
            for t in v[i].args() {
                s.push(arith::times(cx, &[left.clone(), t.clone()])?);
            }
            v[i] = arith::plus(cx, &s)?;
            left = 1.into();
            hit = true;
        }
        v.push(left);
        if hit { arith::times(cx, &v).map(Some) } else { Ok(None) }
    })
}
/// Hyperbolic functions as exponentials, `Cosh[x] + Sinh[x]` as `E^x`.
fn exponential(cx: &mut Cx, e: &Expr) -> E {
    if !e.any(&mut |t| t.head_sym().is_some_and(|h| matches!(h.name(), "Sinh" | "Cosh" | "Tanh" | "Coth" | "Sech" | "Csch"))) {
        return Ok(e.clone());
    }
    let v = tr::to_exp(cx, e)?;
    poly::expand(cx, &v)
}
/// `2 Sin[x] Cos[x]` as `Sin[2 x]`: the smallest products only.
fn half_angles(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let Some(v) = t.args_if(sym::TIMES) else { return Ok(None) };
        for (a, b, h) in [("Sin", "Cos", "Sin"), ("Sinh", "Cosh", "Sinh")] {
            let find = |h: &str| v.iter().filter_map(|t| { let (b, n) = t.base_exp(); let n = n.as_i64()?; (b.head_sym()?.name() == h).then(|| (b.args()[0].clone(), n)) }).collect::<Vec<_>>();
            for (x, n) in find(a) {
                let Some((_, m)) = find(b).into_iter().find(|f| f.0 == x && (f.1 > 0) == (n > 0)) else { continue };
                // (sin x cos x)^k = (sin 2x)^k/2^k
                let k = if n > 0 { n.min(m) } else { n.max(m) };
                let y = arith::times(cx, &[2.into(), x.clone()])?;
                let mut f = vec![poly::raise(cx, &tr_call(h, y), &k.into())?, Expr::rat(Rat::frac(1, 2).pow(k))];
                for t in v {
                    let (b2, n2) = t.base_exp();
                    let ours = b2.head_sym().is_some_and(|s| s.name() == a || s.name() == b) && b2.args() == [x.clone()];
                    f.push(if ours { poly::raise(cx, &b2, &(n2.as_i64().unwrap() - k).into())? } else { t.clone() });
                }
                return arith::times(cx, &f).map(Some);
            }
        }
        Ok(None)
    })
}
fn tr_call(h: &str, x: Expr) -> Expr {
    super::elementary::call(h, x)
}
/// Shifted angles: `Sin[Pi/2 - x]` where the argument is a sum that factors.
fn phase(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let [x] = t.args() else { return Ok(None) };
        if x.args_if(sym::PLUS).is_none() || !tr::has_trig(t) {
            return Ok(None);
        }
        let y = poly::expand(cx, x)?;
        if y == *x { Ok(None) } else { cx.value(&t.with_args(vec![y])).map(Some) }
    })
}
/// Even powers of absolute values without them, for real numbers.
fn squares(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let Some([b, n]) = t.args_if(sym::POWER) else { return Ok(None) };
        let (Some([x]), Some(0)) = (b.args_if(sym::ABS), n.as_i64().map(|n| n % 2)) else { return Ok(None) };
        cx.need(Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS)))?;
        poly::raise(cx, x, n).map(Some)
    })
}
/// `E^x + E^-x` as `2 Cosh[x]`, and the same with other exponents, in every sum.
fn hyperbolic(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let Some(v) = t.args_if(sym::PLUS) else { return Ok(None) };
        let mut v: Vec<Expr> = v.to_vec();
        let exponent = |t: &Expr| -> Option<(C, Expr, Expr)> {
            // The factor, the exponent, and the rest.
            let (k, r) = arith::split(t);
            let f = r.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(&r)).to_vec();
            let i = f.iter().position(|x| x.args_if(sym::POWER).is_some_and(|a| a[0].is(sym::E)))?;
            let x = f[i].args()[1].clone();
            let rest: Vec<Expr> = f.into_iter().enumerate().filter(|y| y.0 != i).map(|y| y.1).collect();
            Some((k, x, Expr::of(sym::TIMES, rest)))
        };
        let mut hit = false;
        let mut i = 0;
        while i < v.len() {
            let Some((k, x, r)) = exponent(&v[i]) else {
                i += 1;
                continue;
            };
            let minus = arith::times(cx, &[(-1).into(), x.clone()])?;
            let minus = poly::expand(cx, &minus)?;
            let other = (i + 1..v.len()).find_map(|j| exponent(&v[j]).filter(|o| o.1 == minus && o.2 == r).map(|o| (j, o.0)));
            i += 1;
            let Some((j, l)) = other else { continue };
            let h = if l == k { "Cosh" } else if l == k.neg() { "Sinh" } else { continue };
            let h = cx.value(&tr_call(h, x))?;
            let r = arith::times(cx, r.args())?;
            v[i - 1] = arith::times(cx, &[2.into(), k.expr(), h, r])?;
            v.remove(j);
            hit = true;
        }
        if hit { add(cx, &v).map(Some) } else { Ok(None) }
    })
}
/// `Sqrt[a] Sqrt[b]` as `Sqrt[a b]` where one of them is not negative.
fn one_root(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let Some(v) = t.args_if(sym::TIMES) else { return Ok(None) };
        let mut v = v.to_vec();
        let mut hit = false;
        let mut i = 0;
        while i < v.len() {
            let (a, p) = v[i].base_exp();
            let mut j = i + 1;
            let mut base = a;
            while p.as_int().is_none() && j < v.len() {
                let (b, q) = v[j].base_exp();
                let same = q == p;
                let turned = !same && matches!((p.as_rat(), q.as_rat()), (Some(p), Some(q)) if p == -&q);
                if !(same || turned) || base.is(sym::E) || b.is(sym::E) {
                    j += 1;
                    continue;
                }
                let positive = |cx: &mut Cx, x: &Expr, zero: bool| cx.decide(&Expr::fn2(if zero { sym::GREATER_EQUAL } else { sym::GREATER }, x.clone(), 0.into())) == Some(true);
                // a^p b^-p = (a/b)^p needs b > 0.
                if !(positive(cx, &b, same) || same && positive(cx, &base, true)) {
                    j += 1;
                    continue;
                }
                let b = if same { b } else { poly::raise(cx, &b, &(-1).into())? };
                let m = arith::times(cx, &[base.clone(), b])?;
                base = poly::factor(cx, &m)?;
                v.remove(j);
                hit = true;
            }
            if hit && p.as_int().is_none() {
                v[i] = poly::raise(cx, &base, &p)?;
            }
            i += 1;
        }
        if hit { mul(cx, &v).map(Some) } else { Ok(None) }
    })
}
/// `Sqrt[x^2 y]` as `Abs[x] Sqrt[y]`: what is never negative for real numbers comes out of the root.
fn squares_out(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let Some([b, r]) = t.args_if(sym::POWER).filter(|a| a[1].as_rat().is_some_and(|r| !r.is_int())) else { return Ok(None) };
        let Some(v) = b.args_if(sym::TIMES) else { return Ok(None) };
        let even = |t: &Expr| t.args_if(sym::POWER).filter(|a| a[1].as_i64().is_some_and(|n| n % 2 == 0)).map(|a| (a[0].clone(), a[1].clone()));
        let (out, rest): (Vec<&Expr>, Vec<&Expr>) = v.iter().partition(|t| even(t).is_some());
        if out.is_empty() {
            return Ok(None);
        }
        let mut all = vec![];
        for (x, n) in out.into_iter().filter_map(even) {
            cx.need(Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS)))?;
            let n = arith::times(cx, &[n, r.clone()])?;
            let x = cx.value(&Expr::fn1(sym::ABS, x))?;
            all.push(poly::raise(cx, &x, &n)?);
        }
        if !rest.is_empty() {
            let rest = arith::times(cx, &rest.into_iter().cloned().collect::<Vec<_>>())?;
            all.push(poly::raise(cx, &rest, r)?);
        }
        arith::times(cx, &all).map(Some)
    })
}
/// `1/(a + b Sqrt[c])` as `(a - b Sqrt[c])/(a^2 - b^2 c)`.
fn no_roots_below(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let Some([d, n]) = t.args_if(sym::POWER) else { return Ok(None) };
        let (Some([a, b]), true) = (d.args_if(sym::PLUS), n.is_int(-1)) else { return Ok(None) };
        let root = |t: &Expr| t.any(&mut |t| t.args_if(sym::POWER).is_some_and(|a| a[1].as_rat().is_some_and(|r| r.den().to_i64() == Some(2))));
        if !root(a) && !root(b) {
            return Ok(None);
        }
        let m = arith::times(cx, &[(-1).into(), b.clone()])?;
        let top = arith::plus(cx, &[a.clone(), m])?;
        let low = arith::times(cx, &[d.clone(), top.clone()])?;
        let low = poly::expand(cx, &low)?;
        if low.is_int(0) || cx.decide(&Expr::fn2(sym::UNEQUAL, top.clone(), 0.into())) != Some(true) {
            return Ok(None);
        }
        let low = poly::raise(cx, &low, &(-1).into())?;
        arith::times(cx, &[top, low]).map(Some)
    })
}
/// The number a constant is, if it is a fraction or `p + q Sqrt[r]`: guessed from its digits, then checked.
fn recognized(cx: &mut Cx, e: &Expr) -> E {
    let same = |cx: &mut Cx, v: &Expr| -> Result<bool, Stop> {
        let (d, _) = match arith::sub(e, v) {
            Some(d) => d,
            None => return Ok(false),
        };
        cx.spend(1000)?;
        Ok(d.is_int(0) || quod_check::zero(&d).is_some())
    };
    if quod_check::zero(e).is_some() {
        return Ok(0.into());
    }
    let Some(z) = Constant::new(cx, e).and_then(|c| c.enclose(300)).filter(|z| z.is_real()) else { return Ok(e.clone()) };
    let Some(x) = z.re.mid_rat() else { return Ok(e.clone()) };
    if let Some(r) = near(&x, 200) {
        let r = Expr::rat(r);
        if same(cx, &r)? {
            return Ok(r);
        }
    }
    // The square root of a + b Sqrt[c] is Sqrt[p] + Sqrt[q] if a^2 - b^2 c is a square.
    walk(cx, e, &mut |cx, t| {
        let Some([b, x]) = t.args_if(sym::POWER) else { return Ok(None) };
        let (Some([a, s]), Some(x)) = (b.args_if(sym::PLUS), x.as_rat()) else { return Ok(None) };
        let (a, s) = if a.as_rat().is_some() { (a, s) } else { (s, a) };
        let (Some(p), true) = (a.as_rat(), x.den().to_i64() == Some(2)) else { return Ok(None) };
        let q = arith::times(cx, &[s.clone(), s.clone()])?;
        let Some(q) = q.as_rat() else { return Ok(None) };
        let d = poly::raise(cx, &Expr::rat(&(&p * &p) - &q), &Expr::frac(1, 2))?;
        let Some(d) = d.as_rat() else { return Ok(None) };
        let half = Rat::frac(1, 2);
        let (m, n) = (&(&p + &d) * &half, &(&p - &d) * &half);
        if m.is_neg() || n.is_neg() {
            return Ok(None);
        }
        let r = |cx: &mut Cx, r: Rat| poly::raise(cx, &Expr::rat(r), &Expr::frac(1, 2));
        let (m, n) = (r(cx, m)?, r(cx, n)?);
        let minus = Constant::new(cx, s).and_then(|c| digits::sign(&c)) == Some(-1);
        let n = arith::times(cx, &[if minus { -1 } else { 1 }.into(), n])?;
        let v = arith::plus(cx, &[m, n])?;
        let v = poly::raise(cx, &v, &Expr::rat(&x * &Rat::from(2)))?;
        poly::expand(cx, &v).map(Some)
    })
}
/// The fraction with small numbers next to `x`, if there is one that is much nearer than chance allows.
fn near(x: &Rat, bits: usize) -> Option<Rat> {
    let (mut a, mut p, mut q) = (x.clone(), (Int::ONE, Int::ZERO), (Int::ZERO, Int::ONE));
    for _ in 0..60 {
        let k = a.floor();
        p = (&(&k * &p.0) + &p.1, p.0);
        q = (&(&k * &q.0) + &q.1, q.0);
        let r = Rat::new(p.0.clone(), q.0.clone());
        let d = (&r - x).abs();
        if d.is_zero() || d.den().bits() > d.num().bits() + bits {
            return (q.0.bits() < 60).then_some(r);
        }
        if q.0.bits() > 60 {
            return None;
        }
        a = (&a - &Rat::from(k)).recip();
    }
    None
}

// ---------- the search ----------
struct Search<'a> {
    full: bool,
    /// `ComplexityFunction`.
    measure: Option<&'a Expr>,
    /// What was found for parts, and the assumptions it took.
    memo: HashMap<Expr, (Expr, Prov)>,
    /// Units of work for all of it.
    left: u64,
}
struct Form {
    e: Expr,
    cost: i64,
    needs: Prov,
    tried: bool,
}
impl Search<'_> {
    fn cost(&self, cx: &mut Cx, e: &Expr) -> Result<i64, Stop> {
        // Shared parts count each time, so this can be any number. Below a limit the sums made with it are safe.
        let Some(f) = self.measure else { return Ok(cost(e).min(1 << 60)) };
        let v = cx.value(&Expr::apply(f.clone(), vec![e.clone()]))?;
        match Constant::new(cx, &v).and_then(|c| c.enclose(64)).and_then(|z| z.re.mid_rat()) {
            // Fractions of a point count.
            Some(r) => Ok((r * Rat::from(1000)).floor().to_i64().unwrap_or(i64::MAX).clamp(-1 << 60, 1 << 60)),
            None => cx.refuse(Kind::Input, format!("ComplexityFunction has to give a number, and gave {}", v.text(60).0)),
        }
    }
    /// The best form of `e` whose parts are simple already.
    fn best(&mut self, cx: &mut Cx, e: &Expr) -> Result<(Expr, Prov), Stop> {
        if e.is_atom() || e.flags() & (flag::INFINITE | flag::OBJ) != 0 {
            return Ok((e.clone(), Prov::NONE));
        }
        let first = self.cost(cx, e)?;
        let mut forms = vec![Form { e: e.clone(), cost: first, needs: Prov::NONE, tried: false }];
        let mut seen: HashSet<Expr> = [e.clone()].into();
        let rounds = if self.full { 40 } else { 10 };
        let exact = e.flags() & flag::INEXACT == 0;
        for _ in 0..rounds {
            // The shortest that has not been tried, unless it is much longer than the best.
            let least = forms.iter().map(|f| f.cost).min().unwrap();
            let far = |c: i64| c > 2 * least + if self.measure.is_some() { 40_000 } else { 40 };
            let Some(i) = (0..forms.len()).filter(|i| !forms[*i].tried && !far(forms[*i].cost)).min_by_key(|i| forms[*i].cost) else { break };
            forms[i].tried = true;
            if self.left == 0 {
                break;
            }
            let (e, needs) = (forms[i].e.clone(), forms[i].needs.clone());
            let trig = tr::has_trig(&e);
            let ways: Vec<&Way> = WAYS.iter().filter(|w| (self.full || !w.full) && (exact || w.of != For::Constant) && fits(cx, w, &e, trig)).collect();
            for w in ways {
                let (r, units) = cx.trial(self.left.min(if self.full { 30_000_000 } else { 5_000_000 }), |cx| (w.run)(cx, &e))?;
                self.left -= units.min(self.left);
                let Some((v, d)) = r else { continue };
                // Whoever asks for a simpler form does not ask for less than there was.
                let known = |c: &crate::Cond| c.why != Why::Rewrite;
                if w.sure && !d.whole().conds().into_iter().all(known) || !seen.insert(v.clone()) {
                    continue;
                }
                let mut n = needs.clone();
                n.join(&d);
                let cost = self.cost(cx, &v)?;
                forms.push(Form { e: v, cost, needs: n, tried: false });
            }
        }
        // Of two that are equally long, the one without names says more
        let best = forms.into_iter().min_by_key(|f| (f.cost, f.e.bloom() != 0)).unwrap();
        Ok((best.e, best.needs))
    }
    fn run(&mut self, cx: &mut Cx, e: &Expr) -> Result<(Expr, Prov), Stop> {
        // Only the whole is searched if there is much of it.
        if e.leaves() > if self.full { 2000 } else { 400 } {
            return self.best(cx, e);
        }
        let mut used = Prov::NONE;
        let v = walk(cx, e, &mut |cx, t| {
            // Of names and numbers alone nothing shorter can be made than the normal form.
            let flat = matches!(t.head_sym(), Some(sym::PLUS | sym::TIMES | sym::POWER)) && t.args().iter().all(|x| x.is_atom());
            if t.is_list() || flat && t.bloom() != 0 && self.measure.is_none() {
                return Ok(None);
            }
            if !self.memo.contains_key(t) {
                // Terms with angles first among themselves: the others would be in the way.
                let (a, b): (Vec<Expr>, Vec<Expr>) = t.args_if(sym::PLUS).unwrap_or(&[]).iter().cloned().partition(tr::has_trig);
                let v = if a.len() > 1 && !b.is_empty() {
                    let a = arith::plus(cx, &a)?;
                    let (a, mut p) = self.best(cx, &a)?;
                    let t = arith::plus(cx, &[vec![a], b].concat())?;
                    let (v, q) = self.best(cx, &t)?;
                    p.join(&q);
                    (v, p)
                } else {
                    self.best(cx, t)?
                };
                self.memo.insert(t.clone(), v);
            }
            let (v, p) = &self.memo[t];
            used.join(p);
            Ok(Some(v.clone()))
        })?;
        // Simple parts may hide what they have in common.
        let whole = self.best(cx, e)?;
        Ok(if self.cost(cx, &whole.0)? < self.cost(cx, &v)? { whole } else { (v, used) })
    }
}
pub(super) fn simplify(cx: &mut Cx, a: &[Expr], full: bool) -> Result<Found, Stop> {
    let (mut given, mut measure) = (None, None);
    for x in &a[1..] {
        match x.args_if(sym::RULE) {
            Some([l, r]) if l.as_sym().is_some_and(|s| s.name() == "ComplexityFunction") => measure = (r.as_sym().is_none_or(|s| s.name() != "Automatic")).then_some(r),
            Some([l, r]) if l.as_sym().is_some_and(|s| s.name() == "Assumptions") => given = Some(r),
            Some([l, _]) => return cx.refuse(Kind::Unsupported, format!("{l} is no option here; ComplexityFunction and Assumptions are")),
            _ if given.is_none() => given = Some(x),
            _ => return cx.refuse(Kind::Input, "Write several assumptions as one, joined by &&"),
        }
    }
    let run = |cx: &mut Cx| {
        let e = cx.value(&a[0])?;
        let mut s = Search { full, measure, memo: HashMap::new(), left: if full { 1_500_000_000 } else { 150_000_000 } };
        // Equations that are given come first; from there on it is a question about the shorter form
        let r = given::reduced(cx, &e)?;
        let got = if r == e { simple(cx, &mut s, &a[0], &e, 0)? } else { simple(cx, &mut s, &r, &r, 0)? };
        Ok(match got.how {
            How::Proof(p) => Found::Proved(got.v, p),
            How::Basis(b) => Found::Weak(got.v, b),
        })
    };
    match given {
        Some(p) => cx.assuming(p, run),
        None => run(cx),
    }
}

// ---------- the last check ----------
enum How {
    Proof(Proof),
    Basis(Basis),
}
impl How {
    fn basis(&self) -> Basis {
        if let How::Basis(b) = self { *b } else { Certified }
    }
}
struct Got {
    v: Expr,
    how: How,
}
/// Lists and statements nested deeper than this are left as they are.
const DEEP: u32 = 60;
fn is_statement(e: &Expr) -> bool {
    matches!(e.head_sym(), Some(sym::EQUAL | sym::UNEQUAL | sym::LESS | sym::GREATER | sym::LESS_EQUAL | sym::GREATER_EQUAL | sym::AND | sym::OR | sym::NOT | sym::ELEMENT))
}
/// The shortest form of `e`, which is the value of `asked`, checked against it. Lists part by part, statements by their sides.
fn simple(cx: &mut Cx, s: &mut Search, asked: &Expr, e: &Expr, depth: u32) -> Result<Got, Stop> {
    // The question itself is no less certain than it was.
    let same = |e: &Expr| Got { v: e.clone(), how: How::Basis(Certified) };
    if let Some(a) = e.as_assoc() {
        if depth == DEEP {
            return Ok(same(e));
        }
        let (keys, values): (Vec<Expr>, Vec<Expr>) = (0..a.len()).filter_map(|k| a.nth(k)).map(|(k, x)| (k.clone(), x.clone())).unzip();
        let asked = asked.as_assoc().filter(|b| b.len() == a.len()).map_or_else(|| values.clone(), |b| (0..b.len()).map(|k| b.nth(k).unwrap().1.clone()).collect());
        let g = simple(cx, s, &Expr::list(asked), &Expr::list(values), depth + 1)?;
        let v = Expr::association(keys.into_iter().enumerate().map(|(k, x)| (x, g.v.at(k).unwrap())));
        return Ok(Got { v, how: g.how });
    }
    if e.is_list() || is_statement(e) {
        if depth == DEEP {
            return Ok(same(e));
        }
        let (mut parts, mut basis) = (vec![], Certified);
        let paired = asked.is_list() && e.is_list() && asked.len() == e.len();
        for k in 0..e.len() {
            let x = e.at(k).unwrap();
            let g = simple(cx, s, &if paired { asked.at(k).unwrap() } else { x.clone() }, &x, depth + 1)?;
            basis = basis.min(g.how.basis());
            parts.push(g.v);
        }
        if e.is_list() {
            return Ok(Got { v: Expr::list(parts), how: How::Basis(basis) });
        }
        let v = cx.value(&e.with_args(parts))?;
        if let Some([l, r]) = v.args_if(sym::EQUAL).or(v.args_if(sym::UNEQUAL)) {
            // Both sides may have the same value without the same form.
            if let Some((d, _)) = arith::sub(l, r) {
                let g = simple(cx, s, &d, &d, depth + 1)?;
                if C::of(&g.v).is_some() {
                    let v = cx.value(&v.with_args(vec![g.v, 0.into()]))?;
                    return Ok(Got { v, how: How::Basis(basis.min(g.how.basis())) });
                }
            }
        }
        return Ok(Got { v, how: How::Basis(basis) });
    }
    if let Some(h) = e.head_sym().filter(|h| crate::cx::is_branch(*h)) {
        return Ok(same(&if depth < DEEP { by_cases(cx, s, h, e)? } else { e.clone() }));
    }
    let (v, used) = s.run(cx, e)?;
    if v == *asked {
        return Ok(same(asked));
    }
    let how = if asked.flags() & flag::INEXACT == 0 { quod_check::equal(asked, &v).filter(|p| p.conditions().is_empty()) } else { None };
    let how = match how {
        Some(p) => How::Proof(p),
        None if agree(cx, asked, &v)? == Some(true) => How::Basis(Sampled),
        None => {
            if v != *e {
                cx.note("A shorter form was found, but it could not be checked, so it is not given");
            }
            return Ok(same(e));
        }
    };
    let (new, known): (Vec<Cond>, Vec<Cond>) = used.whole().conds().into_iter().cloned().partition(|c| c.why == Why::Rewrite);
    // The answer has to have a value wherever the question had one.
    let new = new.into_iter().map(|c| c.pred).chain(cx.domain(&v)).collect();
    let new = missing(cx, new, asked)?;
    cx.take_on(&known, new, asked)?;
    Ok(Got { v, how })
}
/// Every case where it holds.
fn by_cases(cx: &mut Cx, s: &Search, h: Sym, e: &Expr) -> E {
    let one = |cx: &mut Cx, v: &Expr, given: &[Expr]| {
        let mut call = vec![v.clone()];
        call.extend(s.measure.map(|f| Expr::fn2(sym::RULE, Expr::symbol(Sym::new("ComplexityFunction")), f.clone())));
        let call = Expr::apply(Expr::symbol(Sym::new(if s.full { "FullSimplify" } else { "Simplify" })), call);
        // Itself if it needs more than is given.
        cx.case(&call, given).map(|w| if w == call { v.clone() } else { w })
    };
    let not = |c: &Expr| Expr::fn1(sym::NOT, c.clone());
    Ok(match (h, e.args()) {
        (sym::IF, [c, x, y]) => {
            let v = [one(cx, c, &[])?, one(cx, x, std::slice::from_ref(c))?, one(cx, y, &[not(c)])?];
            Expr::of(sym::IF, v.to_vec())
        }
        (sym::PIECEWISE, [cases, d @ ..]) => {
            let (mut before, mut out) = (vec![], vec![]);
            for c in cases.args() {
                let [v, c] = c.args() else { return Ok(e.clone()) };
                let w = one(cx, c, &before)?;
                before.push(c.clone());
                out.push(Expr::list(vec![one(cx, v, &before)?, w]));
                *before.last_mut().unwrap() = not(c);
            }
            let mut v = vec![Expr::list(out)];
            if let [d] = d {
                v.push(one(cx, d, &before)?);
            }
            Expr::of(sym::PIECEWISE, v)
        }
        (sym::WHICH, v) if v.len() % 2 == 0 => {
            let (mut before, mut out) = (vec![], vec![]);
            for p in v.chunks(2) {
                out.push(one(cx, &p[0], &before)?);
                before.push(p[0].clone());
                out.push(one(cx, &p[1], &before)?);
                if p[0].is(sym::TRUE) {
                    break;
                }
                *before.last_mut().unwrap() = not(&p[0]);
            }
            Expr::of(sym::WHICH, out)
        }
        _ => e.clone(),
    })
}
/// Those of the conditions `new` that do not follow from what `asked` needs, looked at in sines and cosines of simple angles:
/// where `Cos[x] + Cos[3 x]` is not 0, `Cos[x]` is not.
fn missing(cx: &mut Cx, new: Vec<Expr>, asked: &Expr) -> Result<Vec<Expr>, Stop> {
    fn below(c: &Expr) -> Option<&Expr> {
        c.args_if(sym::UNEQUAL).filter(|a| a[1].is_int(0)).map(|a| &a[0])
    }
    if !new.iter().filter_map(below).any(tr::has_trig) {
        return Ok(new);
    }
    let plain = |cx: &mut Cx, e: &Expr| {
        let r = cx.trial(3_000_000, |cx| {
            let v = tr::trig_expand(cx, e)?;
            let v = tr::in_sines(cx, &v)?;
            let v = tr::pythagoras(cx, &v, 0)?;
            poly::together(cx, &v)
        })?;
        Ok::<_, Stop>(r.0.map(|r| r.0))
    };
    let mut have = vec![];
    for d in cx.domain(asked).iter().filter_map(below) {
        have.extend(plain(cx, d)?);
    }
    let mut keep = vec![];
    for c in new {
        let b = match below(&c) {
            Some(b) => plain(cx, b)?,
            None => None,
        };
        if !b.is_some_and(|b| poly::divides(&b, &have.iter().collect::<Vec<_>>())) {
            keep.push(c);
        }
    }
    Ok(keep)
}
/// Points at which question and answer are compared.
const POINTS: usize = 8;
/// Do both have the same value at points where the assumptions hold? `None`: there were too few such points.
fn agree(cx: &mut Cx, e: &Expr, v: &Expr) -> Result<Option<bool>, Stop> {
    let both = Expr::list(vec![e.clone(), v.clone()]);
    let Some(mut names) = cx.unknowns(e) else { return Ok(None) };
    for x in cx.unknowns(v).unwrap_or_default() {
        if !names.contains(&x) {
            names.push(x);
        }
    }
    // No point that is tried satisfies an equation; what is true without it is true with it
    let facts: Vec<Expr> = cx.facts().all().iter().map(|c| c.pred.clone()).filter(|f| f.head_sym() != Some(sym::EQUAL)).collect();
    for x in facts.iter().flat_map(|f| { let mut v = vec![]; f.visit(&mut |t| { if t.as_sym().is_some_and(|s| !cx.is_built_in(s)) { v.push(t.clone()) } true }); v }) {
        if !names.contains(&x) && !names.iter().any(|n| n.contains(&x)) {
            names.push(x);
        }
    }
    let Ok(p) = cx.compile(&[both.at(0).unwrap(), both.at(1).unwrap()], &names) else { return Ok(None) };
    let complex: Vec<bool> = names.iter().map(|n| facts.iter().any(|f| matches!(f.args_if(sym::ELEMENT), Some([x, d]) if x == n && d.is(sym::COMPLEXES)))).collect();
    let bare = cx.facts().none();
    let (mut good, mut s) = (0, 0x9E37_79B9_7F4A_7C15u64);
    let mut below = |n: u64| {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) % n
    };
    let want = if names.is_empty() { 1 } else { POINTS };
    for round in 0..200 {
        // Small and large, whole and broken, of both signs.
        let at: Vec<Rat> = names.iter().map(|_| {
            let sign = if below(3) == 0 { -1 } else { 1 };
            match (round / 4 + below(2)) % 4 {
                0 => Rat::frac(sign * (1 + below(12) as i64), 1),
                1 => Rat::frac(sign * (1 + below(400) as i64), 97),
                2 => Rat::frac(sign * (1 + below(96) as i64), 97),
                _ => Rat::frac(sign * (1 + below(5000) as i64), 101),
            }
        }).collect();
        cx.spend(500)?;
        let put = |f: &Expr| f.rebuild_with(&|t| names.iter().position(|n| n == t).map(|k| Expr::rat(at[k].clone())), &mut |e| e);
        // The assumptions, decided for numbers.
        let mut fine = true;
        for f in facts.iter().filter(|f| !matches!(f.args_if(sym::ELEMENT), Some([_, d]) if d.is(sym::REALS) || d.is(sym::COMPLEXES))) {
            let r = cx.trial(1_000_000, |cx| cx.value(&put(f)))?.0.map_or(Expr::null(), |r| r.0);
            fine &= r.is(sym::TRUE) || matches!(bare.decide(&r), crate::assume::facts::Truth::Yes(_));
        }
        if !fine {
            continue;
        }
        let z: Vec<ComplexBall> = with_prec(200, || at.iter().zip(&complex).map(|(x, c)| {
            let b = quod_num::RealBall::rat(x);
            if *c { ComplexBall { re: b, im: quod_num::RealBall::rat(&Rat::frac(below(300) as i64 - 150, 83)) } } else { b.into() }
        }).collect());
        let mut told = None;
        for bits in [120, 400] {
            let Some(r) = with_prec(bits, || p.run(&z)) else { continue };
            let d = with_prec(bits, || &r[0] - &r[1]);
            if !d.contains_zero() {
                return Ok(Some(false));
            }
            let size = r[0].abs_up().log2().max(r[1].abs_up().log2()).max(-40.0);
            if d.abs_up().log2() < size - 40.0 {
                told = Some(());
                break;
            }
        }
        cx.spend(0)?;
        if told.is_some() {
            good += 1;
            if good == want {
                return Ok(Some(true));
            }
        }
    }
    Ok(if good >= 3 { Some(true) } else { None })
}
pub(super) fn integrate(cx: &mut Cx, a: &[Expr]) -> Result<Found, Stop> {
    let x = &if a[1].is_list() { a[1].clone() } else { cx.value(&a[1])? };
    if x.is_list() || matches!(x.head_sym(), Some(sym::AND | sym::ELEMENT)) {
        // An integral from one place to another or over a region, which this does not know.
        return Ok(Found::Nothing);
    }
    if x.as_sym().is_none_or(quod_expr::is_constant_sym) {
        return cx.refuse(Kind::Input, format!("{x} is not a variable"));
    }
    let f = &match cx.at_once(&a[0], x, &[], Span::Function)? {
        Ok(f) => f,
        Err(why) => {
            cx.note(why);
            return Ok(Found::Nothing);
        }
    };
    if (f, x) != (&a[0], &a[1]) {
        // The same question with its parts worked out: a proof is about that one.
        return Ok(Found::Again(Expr::fn2(sym::INTEGRATE, f.clone(), x.clone())));
    }
    let mut g = Gens::default();
    let i = g.index(x);
    let Some(p) = to_poly(f, &mut g) else { return Ok(Found::Nothing) };
    if g.all()[1..].iter().any(|e| e.contains(x)) {
        return Ok(Found::Nothing);
    }
    let up = p.terms().fold(Poly::zero(), |s, (m, c)| {
        let k = m.get(i).copied().unwrap_or(0) + 1;
        let mut m = m.clone();
        m.resize(m.len().max(i + 1), 0);
        m[i] = k;
        s.plus(Poly::term(m, c / &Rat::from(k as i64)))
    });
    let v = from_poly(&up, &g);
    let v = if let Some(t) = v.args_if(sym::PLUS) { arith::plus(cx, t)? } else { v };
    Ok(match quod_check::derivative(&v, x, f) {
        Some(p) => Found::Proved(v, p),
        None => Found::Weak(v, Unchecked),
    })
}
