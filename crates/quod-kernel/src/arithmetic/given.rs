//! What follows from given equations, and from the principal minors of a matrix.
use super::arith::{plus, split, times};
use super::poly::Kernels;
use super::simplify::cost;
use crate::registry::Out;
use crate::{Cx, Grade, Kind, Stop};
use quod_expr::{sym, Expr, Sym};
use quod_num::Rat;
use quod_poly::{Basis, Order, Poly};

/// `e` with what is 0 by the given equations taken away, where that makes it shorter: `a^2 + b` is 8 if `a^2 + b == 8`.
/// The remainder on division by a basis differs from `e` by multiples of these zeros alone, so nothing has to be checked.
pub(super) fn reduced(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    let zeros: Vec<Expr> = cx.facts().all().iter().filter_map(|c| c.pred.args_if(sym::EQUAL).filter(|a| a.len() == 2 && !a[0].is_list()).map(|a| Expr::fn2(sym::PLUS, a[0].clone(), Expr::fn2(sym::TIMES, Expr::from(-1), a[1].clone())))).collect();
    if zeros.is_empty() || zeros.len() > 16 {
        return Ok(e.clone());
    }
    let mut zero = vec![];
    for z in zeros {
        zero.push(cx.value(&z)?);
    }
    walk(cx, e, &zero, 0)
}
fn walk(cx: &mut Cx, e: &Expr, zero: &[Expr], deep: u32) -> Result<Expr, Stop> {
    if e.is_atom() && e.as_sym().is_none() || deep > 60 || e.bloom() == 0 {
        return Ok(e.clone());
    }
    let mut e = e.clone();
    if !e.is_atom() {
        let v = (0..e.len()).map(|k| walk(cx, &e.at(k).expect("a part"), zero, deep + 1)).collect::<Result<Vec<_>, _>>()?;
        if (0..e.len()).any(|k| e.at(k).as_ref() != Some(&v[k])) {
            e = cx.value(&e.with_args(v))?;
        }
    }
    if e.is_list() || matches!(e.head_sym(), Some(sym::EQUAL | sym::UNEQUAL | sym::LESS | sym::GREATER | sym::LESS_EQUAL | sym::GREATER_EQUAL | sym::AND | sym::OR | sym::NOT)) {
        return Ok(e);
    }
    let (r, _) = cx.trial(20_000_000, |cx| {
        let mut k = Kernels::default();
        for x in zero.iter().chain([&e]) {
            if !k.see(cx, x)? {
                return Ok(None);
            }
        }
        let mut ps = vec![];
        for x in zero {
            match k.fraction(x) {
                Some((n, d)) if !d.is_zero() => ps.push(n),
                _ => return Ok(None),
            }
        }
        let Some((n, d)) = k.fraction(&e) else { return Ok(None) };
        let vars = ps.iter().chain([&n, &d]).map(Poly::nvars).max().unwrap_or(0);
        let mut best: Option<Expr> = None;
        for order in [Order::Grevlex, Order::Lex] {
            let Some(b) = Basis::new(&ps, vars, order, 200, false).filter(|b| !b.is_all()) else { continue };
            let (Some(n), Some(d)) = (b.rest(&n), b.rest(&d)) else { continue };
            if d.is_zero() {
                continue;
            }
            let (n, d) = (k.write(cx, &n)?, k.write(cx, &d)?);
            let under = super::poly::raise(cx, &d, &Expr::from(-1))?;
            let v = times(cx, &[n, under])?;
            if best.as_ref().is_none_or(|b| cost(&v) < cost(b)) {
                best = Some(v);
            }
        }
        Ok(best)
    })?;
    Ok(match r.and_then(|r| r.0) {
        Some(v) if cost(&v) < cost(&e) => v,
        _ => e,
    })
}
/// `ArcTan[u] + ArcTan[1/u]` is `Pi/2` or `-Pi/2`, by the sign of `u`, and `ArcSin[u] + ArcCos[u]` is `Pi/2`.
pub(super) fn arcs(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    let Some(v) = e.args_if(sym::PLUS) else { return Ok(e.clone()) };
    let mut v = v.to_vec();
    let arc = |t: &Expr| {
        let (k, r) = split(t);
        let h = r.head_name().filter(|h| matches!(*h, "ArcTan" | "ArcCot" | "ArcSin" | "ArcCos" | "ArcSec" | "ArcCsc") && r.len() == 1)?;
        Some((k.expr(), h.to_string(), r.args()[0].clone()))
    };
    let half = |k: &Expr, s: i64| Expr::of(sym::TIMES, vec![Expr::frac(s, 2), k.clone(), Expr::symbol(sym::PI)]);
    'again: loop {
        for i in 0..v.len() {
            let Some((k, h, u)) = arc(&v[i]) else { continue };
            for j in i + 1..v.len() {
                cx.spend(4)?;
                let Some((_, g, w)) = arc(&v[j]).filter(|x| x.0 == k) else { continue };
                let sum = match (&*h, &*g) {
                    ("ArcSin", "ArcCos") | ("ArcCos", "ArcSin") | ("ArcSec", "ArcCsc") | ("ArcCsc", "ArcSec") if u == w => half(&k, 1),
                    ("ArcTan" | "ArcCot", "ArcTan" | "ArcCot") => {
                        let p = if h == g { times(cx, &[u.clone(), w])?.is_int(1) } else { u == w };
                        let sign = |cx: &mut Cx, op| cx.decide(&Expr::fn2(op, u.clone(), Expr::from(0))) == Some(true);
                        if !p {
                            continue;
                        } else if sign(cx, sym::GREATER) {
                            half(&k, 1)
                        } else if sign(cx, sym::LESS) {
                            half(&k, -1)
                        } else {
                            continue;
                        }
                    }
                    _ => continue,
                };
                v.remove(j);
                v[i] = cx.value(&sum)?;
                continue 'again;
            }
        }
        return plus(cx, &v);
    }
}

// ---------- the signs of a symmetric matrix ----------
/// Of `x . m . x`: is it above 0 for some `x`, is it 0 for some `x` other than 0 whose product with the matrix is 0, is it below 0?
/// Exact for exact numbers. A matrix that is not symmetric has the same values as half the sum with its transpose.
pub(super) fn definite(cx: &mut Cx, a: &[Expr], name: &'static str, test: fn([bool; 3]) -> bool) -> Result<Out, Stop> {
    let n = a[0].len();
    let square = a[0].is_list() && n > 0 && (0..n).all(|k| a[0].at(k).is_some_and(|r| r.is_list() && r.len() == n));
    if !square {
        return if cx.is_open(&a[0]) { Ok(Out::Same) } else { Ok(Out::Done(Expr::bool(false))) };
    }
    let at = |i: usize, j: usize| a[0].at(i).and_then(|r| r.at(j)).expect("a square matrix");
    cx.spend((n * n) as u64 * 4)?;
    let rational: Option<Vec<Vec<Rat>>> = (0..n).map(|i| (0..n).map(|j| Some((at(i, j).as_rat()? + at(j, i).as_rat()?) * Rat::frac(1, 2))).collect()).collect();
    let Some(mut m) = rational else {
        // Numbers such as Sqrt[2], or names about which something is known: the leading minors decide the two strict cases
        let want = match name {
            "PositiveDefiniteMatrixQ" => 1,
            "NegativeDefiniteMatrixQ" => -1,
            _ => return Ok(Out::Same),
        };
        if n > 8 || a[0].flags() & quod_expr::flag::INEXACT != 0 {
            return Ok(Out::Same);
        }
        let sum = |i: usize, j: usize| Expr::fn2(sym::PLUS, at(i, j), Expr::fn1(Sym::new("Conjugate"), at(j, i)));
        let mut all = true;
        for k in 1..=n {
            let part = Expr::list((0..k).map(|i| Expr::list((0..k).map(|j| Expr::fn2(sym::TIMES, Expr::from(want), sum(i, j))).collect())).collect());
            let d = cx.value(&Expr::call("Det", vec![part]))?;
            match cx.decide(&Expr::fn2(sym::GREATER, d, Expr::from(0))) {
                Some(true) => {}
                Some(false) => return Ok(Out::Done(Expr::bool(false))),
                None => all = false,
            }
        }
        return Ok(if all { Out::Done(Expr::bool(true)) } else { Out::Same });
    };
    // The leading minors as they are found by elimination: each is the one before it times the next pivot
    let (mut signs, mut minors, mut whole) = ([0usize; 3], vec![], true);
    let mut minor = Rat::one();
    let mut left: Vec<usize> = (0..n).collect();
    while !left.is_empty() {
        cx.spend((left.len() * left.len()) as u64 * 8)?;
        let k = left.iter().position(|i| !m[*i][*i].is_zero());
        whole &= k == Some(0);
        let Some(k) = k else {
            // Only zeros on the diagonal: another entry gives one value of each sign
            let pair = left.iter().flat_map(|i| left.iter().map(move |j| (*i, *j))).find(|(i, j)| !m[*i][*j].is_zero());
            let Some((i, j)) = pair else {
                signs[1] += left.len();
                break;
            };
            // Row and column j added to i
            for t in 0..n {
                let x = m[j][t].clone();
                m[i][t] = &m[i][t] + &x;
            }
            for t in 0..n {
                let x = m[t][j].clone();
                m[t][i] = &m[t][i] + &x;
            }
            continue;
        };
        let p = left.remove(k);
        let d = m[p][p].clone();
        signs[if d.is_neg() { 2 } else { 0 }] += 1;
        minor = &minor * &d;
        minors.push(minor.clone());
        for i in &left {
            let f = &m[*i][p] / &d;
            if f.is_zero() {
                continue;
            }
            for j in &left {
                m[*i][*j] = &m[*i][*j] - &(&f * &m[p][*j]);
            }
        }
        if !quod_num::work::spend(1) {
            return cx.refuse(Kind::Budget, "The signs of this matrix could not be found in the time allowed");
        }
    }
    if whole && minors.len() == n && n <= 6 {
        let list = minors.iter().map(Rat::to_string).collect::<Vec<_>>().join(", ");
        cx.because(Sym::new(name), Grade::Exact, format!("The leading minors were worked out exactly: {list}"));
    }
    Ok(Out::Done(Expr::bool(test(signs.map(|k| k > 0)))))
}
