//! Sums and integrals over functions made of pieces, where the kernel's own list of cases does not reach: the place where the
//! pieces meet has another name in it, there are more pieces than one can list, as in `Floor[x]`, or all of the mass sits in
//! one point, as in `DiracDelta[x - a]`.
use crate::decimals::elements;
use quod_expr::{sym, Expr, Sym};
use quod_kernel::{Basis, Cx, Found, Stop};
use quod_num::Rat;
use quod_poly::convert::{self, Gens};

fn n(k: i64) -> Expr {
    Expr::from(k)
}
fn times(v: Vec<Expr>) -> Expr {
    Expr::of(sym::TIMES, v)
}
fn plus(v: Vec<Expr>) -> Expr {
    Expr::of(sym::PLUS, v)
}
fn minus(e: &Expr) -> Expr {
    times(vec![n(-1), e.clone()])
}
fn call(h: &str, a: &[&Expr]) -> Expr {
    Expr::call(h, a.iter().map(|e| (*e).clone()).collect())
}
/// `If[c, a, b]`
pub fn choose(c: Expr, a: Expr, b: Expr) -> Expr {
    Expr::of(sym::IF, vec![c, a, b])
}
/// The coefficients of `e` as a polynomial in `x`, the constant one first. That the last one is not 0 is not claimed where
/// it has names in it. `None`: `e` is no polynomial in `x`.
pub fn coefficients(cx: &mut Cx, e: &Expr, x: &Expr) -> Result<Option<Vec<Expr>>, Stop> {
    let mut g = Gens::default();
    let p = convert::to_poly(e, &mut g);
    cx.spend(0)?;
    let k = g.index(x);
    let Some(p) = p.filter(|_| g.all().iter().all(|t| t == x || !t.contains(x))) else { return Ok(None) };
    let mut c: Vec<Vec<(Vec<u32>, Rat)>> = vec![vec![]];
    for (m, r) in p.terms() {
        let (mut m, n) = (m.clone(), m.get(k).map_or(0, |n| *n as usize));
        if n > 200 {
            return Ok(None);
        }
        if n > 0 {
            m[k] = 0;
        }
        c.resize(c.len().max(n + 1), vec![]);
        c[n].push((m, r.clone()));
    }
    let g = g.all().to_vec();
    c.into_iter().map(|c| {
        let term = |(m, r): (Vec<u32>, Rat)| times(std::iter::once(Expr::rat(r)).chain(m.iter().zip(&g).filter(|t| *t.0 > 0).map(|(n, t)| Expr::fn2(sym::POWER, t.clone(), Expr::from(*n as i64)))).collect());
        cx.value(&plus(c.into_iter().map(term).collect()))
    }).collect::<Result<_, _>>().map(Some)
}
/// `c1` and `c0` of `c1 x + c0`. `None`: `e` is no such thing.
fn line(cx: &mut Cx, e: &Expr, x: &Expr) -> Result<Option<(Expr, Expr)>, Stop> {
    Ok(coefficients(cx, e, x)?.and_then(|c| if let [b, a] = &c[..] { Some((a.clone(), b.clone())) } else { None }))
}
/// `f` with the integrals and sums in it worked out that have `x` in them: their own names are not ours to put things in.
/// `None`: one of them stays.
fn open(cx: &mut Cx, f: &Expr, x: &Expr, given: &[Expr]) -> Result<Option<Expr>, Stop> {
    let binds = |t: &Expr| t.contains(x) && (matches!(t.head_name(), Some("D" | "Limit" | "Series")) || t.args().iter().any(|r| r.args_if(sym::LIST).is_some_and(|r| r.len() > 1 && r[0].as_sym().is_some())));
    let mut inner = vec![];
    f.visit(&mut |t| {
        let b = binds(t);
        if b && !inner.contains(t) {
            inner.push(t.clone());
        }
        !b
    });
    let mut f = f.clone();
    for t in inner {
        let v = cx.case(&t, given)?;
        if v.any(&mut |t| binds(t)) {
            return Ok(None);
        }
        f = with(&f, &t, &v);
    }
    Ok(Some(f))
}
/// `If[u > 0, a, b]`, with 0 belonging to `a` or not. A single point does not matter under an integral.
struct Split {
    u: Expr,
    zero: bool,
    a: Expr,
    b: Expr,
}
enum Piece {
    Two(Split),
    /// `a` where `u` is 0, and `b` elsewhere.
    Point { u: Expr, a: Expr, b: Expr },
}
/// A question in the form of a `Piece` with `a` and `b`; those joined by `&&` and `||` are asked one after the other.
fn question(c: &Expr, a: &Expr, b: &Expr) -> Option<Piece> {
    let test = choose;
    let rest = |h: Sym, v: &[Expr]| if v.len() == 1 { v[0].clone() } else { Expr::of(h, v.to_vec()) };
    match (c.head_sym()?, c.args()) {
        (sym::AND, [p, more @ ..]) if !more.is_empty() => question(p, &test(rest(sym::AND, more), a.clone(), b.clone()), b),
        (sym::OR, [p, more @ ..]) if !more.is_empty() => question(p, a, &test(rest(sym::OR, more), a.clone(), b.clone())),
        (sym::NOT, [p]) => question(p, b, a),
        (h @ (sym::LESS | sym::LESS_EQUAL | sym::GREATER | sym::GREATER_EQUAL | sym::EQUAL | sym::UNEQUAL), v) if v.len() >= 2 => {
            if v.len() > 2 {
                return question(&Expr::fn2(h, v[0].clone(), v[1].clone()), &test(Expr::of(h, v[1..].to_vec()), a.clone(), b.clone()), b);
            }
            let u = plus(vec![v[0].clone(), minus(&v[1])]);
            Some(match h {
                sym::GREATER | sym::GREATER_EQUAL => Piece::Two(Split { u, zero: h == sym::GREATER_EQUAL, a: a.clone(), b: b.clone() }),
                // u < 0 is where neither u > 0 nor u == 0.
                sym::LESS | sym::LESS_EQUAL => Piece::Two(Split { u, zero: h == sym::LESS, a: b.clone(), b: a.clone() }),
                sym::EQUAL => Piece::Point { u, a: a.clone(), b: b.clone() },
                _ => Piece::Point { u, a: b.clone(), b: a.clone() },
            })
        }
        _ => None,
    }
}
/// What this function is in pieces.
fn pieces(t: &Expr) -> Option<Piece> {
    let two = |u: Expr, zero: bool, a: Expr, b: Expr| Some(Piece::Two(Split { u, zero, a, b }));
    let more = |h: &str, v: &[Expr]| if v.len() == 1 { v[0].clone() } else { Expr::call(h, v.to_vec()) };
    match (t.head_name()?, t.args()) {
        ("If", [c, a, b]) => question(c, a, b),
        ("Boole", [c]) => question(c, &n(1), &n(0)),
        ("Which", [c, a, rest @ ..]) if !rest.is_empty() => question(c, a, &if rest[0].is(sym::TRUE) { rest[1].clone() } else { Expr::of(sym::WHICH, rest.to_vec()) }),
        ("Piecewise", [l, d]) => {
            let l = elements(l)?;
            let [v, c] = &elements(l.first()?)?[..] else { return None };
            question(c, v, &if l.len() == 1 { d.clone() } else { Expr::fn2(sym::PIECEWISE, Expr::list(l[1..].to_vec()), d.clone()) })
        }
        ("UnitStep", [u, more @ ..]) => two(u.clone(), true, if more.is_empty() { n(1) } else { Expr::call("UnitStep", more.to_vec()) }, n(0)),
        ("HeavisideTheta", [u, more @ ..]) => two(u.clone(), false, if more.is_empty() { n(1) } else { Expr::call("HeavisideTheta", more.to_vec()) }, n(0)),
        ("Abs", [u]) => two(u.clone(), true, u.clone(), minus(u)),
        ("Sign", [u]) => two(u.clone(), false, n(1), choose(Expr::fn2(sym::EQUAL, u.clone(), n(0)), n(0), n(-1))),
        (h @ ("Max" | "Min"), [a, rest @ ..]) if !rest.is_empty() => {
            let b = more(h, rest);
            let d = plus(vec![a.clone(), minus(&b)]);
            if h == "Max" { two(d, true, a.clone(), b) } else { two(d, true, b, a.clone()) }
        }
        ("KroneckerDelta", [u]) => Some(Piece::Point { u: u.clone(), a: n(1), b: n(0) }),
        ("KroneckerDelta", [u, v, rest @ ..]) => Some(Piece::Point { u: plus(vec![u.clone(), minus(v)]), a: if rest.is_empty() { n(1) } else { Expr::call("KroneckerDelta", [&[v.clone()], rest].concat()) }, b: n(0) }),
        _ => None,
    }
}
/// The first part of `f` whose pieces meet at a place that has another name in it, or that only this file knows about.
fn first(cx: &mut Cx, f: &Expr, x: &Expr) -> Result<Option<(Expr, Piece, Expr, Expr)>, Stop> {
    let mut all = vec![];
    f.visit(&mut |t| {
        if t.contains(x) && !t.is_atom() {
            if let Some(p) = pieces(t) {
                all.push((t.clone(), p));
            }
        }
        all.len() < 20
    });
    for (t, p) in all {
        let (Piece::Two(Split { u, .. }) | Piece::Point { u, .. }) = &p;
        let own = matches!(t.head_name(), Some("KroneckerDelta" | "HeavisideTheta"));
        if !u.contains(x) || !own && u.variables().len() < 2 {
            continue;
        }
        if let Some((c1, c0)) = line(cx, u, x)? {
            return Ok(Some((t, p, c1, c0)));
        }
    }
    Ok(None)
}
fn with(f: &Expr, t: &Expr, v: &Expr) -> Expr {
    f.rebuild_with(&|s| (s == t).then(|| v.clone()), &mut |s| s)
}
fn sign(cx: &mut Cx, c: &Expr) -> Option<bool> {
    let is = |cx: &mut Cx, h| cx.decide(&Expr::fn2(h, c.clone(), n(0))) == Some(true);
    if is(cx, sym::GREATER) { Some(true) } else if is(cx, sym::LESS) { Some(false) } else { None }
}
fn below(cx: &mut Cx, a: &Expr, b: &Expr) -> Result<(), Stop> {
    let infinite = |e: &Expr| e.any(&mut |t| t.is(sym::INFINITY));
    if infinite(a) || infinite(b) { Ok(()) } else { cx.covers(Expr::fn2(sym::LESS_EQUAL, a.clone(), b.clone())) }
}
/// The integral as one of its parts below and above the place where two pieces meet, wherever this is: a place outside of the
/// range is moved to its nearer end.
pub fn integral(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr, given: &[Expr]) -> Result<Option<Expr>, Stop> {
    let before = f;
    let Some(f) = &open(cx, f, x, given)? else { return Ok(None) };
    let Some((t, p, c1, c0)) = first(cx, f, x)? else {
        return Ok((f != before).then(|| call("Integrate", &[f, &Expr::list(vec![x.clone(), lo.clone(), hi.clone()])])));
    };
    let part = |f: Expr, lo: &Expr, hi: &Expr| if f.is_int(0) { n(0) } else { call("Integrate", &[&f, &Expr::list(vec![x.clone(), lo.clone(), hi.clone()])]) };
    let (low, high) = match &p {
        Piece::Point { b, .. } => return Ok(Some(part(cx.value(&with(f, &t, b))?, lo, hi))),
        Piece::Two(s) => match sign(cx, &c1) {
            Some(true) => (&s.b, &s.a),
            Some(false) => (&s.a, &s.b),
            None => return Ok(None),
        },
    };
    below(cx, lo, hi)?;
    let at = times(vec![n(-1), c0, Expr::fn2(sym::POWER, c1, n(-1))]);
    let m = cx.value(&call("Min", &[&call("Max", &[&at, lo]), hi]))?;
    let (low, high) = (cx.value(&with(f, &t, low))?, cx.value(&with(f, &t, high))?);
    Ok(Some(plus(vec![part(low, lo, &m), part(high, &m, hi)])))
}
/// The integral of a formula with the size of a polynomial in it, such as `Abs[x^2 - 2]`, between two numbers: cut where the
/// polynomial is 0, if all of these places are known exactly.
pub fn corners(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> Result<Option<Expr>, Stop> {
    let mut sizes: Vec<Expr> = vec![];
    f.visit(&mut |t| {
        if t.head_sym() == Some(sym::ABS) && t.contains(x) && !sizes.contains(t) {
            sizes.push(t.clone());
        }
        true
    });
    if sizes.is_empty() || sizes.len() > 3 || f.variables().iter().any(|v| v != x) || ![lo, hi].iter().all(|e| e.variables().is_empty() && !e.any(&mut |t| t.is(sym::INFINITY))) {
        return Ok(None);
    }
    let less = |cx: &mut Cx, a: &Expr, b: &Expr| cx.decide(&Expr::fn2(sym::LESS, a.clone(), b.clone()));
    if less(cx, lo, hi) != Some(true) {
        return Ok(None);
    }
    let mut cuts = vec![];
    for a in &sizes {
        let u = &a.args()[0];
        if coefficients(cx, u, x)?.is_none_or(|c| c.len() < 3 || c.iter().any(|c| c.as_rat().is_none())) {
            return Ok(None);
        }
        let Some(all) = cx.quietly(&Expr::call("Solve", vec![Expr::fn2(sym::EQUAL, u.clone(), n(0)), x.clone(), Expr::symbol(sym::REALS)]), 50_000_000)?.and_then(|l| elements(&l)) else { return Ok(None) };
        for s in all {
            let Some(r) = s.args().first().and_then(|r| r.args_if(sym::RULE)).map(|r| r[1].clone()).filter(|r| r.variables().is_empty() && r.flags() & quod_expr::flag::INEXACT == 0) else { return Ok(None) };
            match (less(cx, lo, &r), less(cx, &r, hi)) {
                (Some(true), Some(true)) => if !cuts.contains(&r) { cuts.push(r) },
                (None, _) | (_, None) => return Ok(None),
                _ => {}
            }
        }
    }
    let mut at = vec![];
    for c in cuts {
        let Some(v) = crate::tool::value_of(cx, &c)? else { return Ok(None) };
        at.push((v, c));
    }
    at.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ends: Vec<Expr> = std::iter::once(lo.clone()).chain(at.into_iter().map(|c| c.1)).chain([hi.clone()]).collect();
    let mut out = vec![];
    for w in ends.windows(2) {
        let (Some(a), Some(b)) = (crate::tool::value_of(cx, &w[0])?, crate::tool::value_of(cx, &w[1])?) else { return Ok(None) };
        let Some(mid) = quod_num::Rat::from_f64((a + b) / 2.0).map(Expr::rat) else { return Ok(None) };
        let mut g = f.clone();
        for a in &sizes {
            let u = &a.args()[0];
            // Between two neighbours of all zeros it has one sign.
            g = match cx.decide(&Expr::fn2(sym::GREATER, u.subst_raw(x, &mid), n(0))) {
                Some(true) => g.subst_raw(a, u),
                Some(false) => g.subst_raw(a, &times(vec![n(-1), u.clone()])),
                None => return Ok(None),
            };
        }
        out.push(call("Integrate", &[&g, &Expr::list(vec![x.clone(), w[0].clone(), w[1].clone()])]));
    }
    Ok(Some(plus(out)))
}
/// The same for a sum from `lo` to `hi`. The formulas of both parts are made for whole numbers at the ends, which these are.
pub fn sum(cx: &mut Cx, f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, given: &[Expr]) -> Result<Option<Expr>, Stop> {
    let (endless, down) = (hi.is(sym::INFINITY), lo.any(&mut |t| t.is(sym::INFINITY)));
    if !endless && (down || hi.any(&mut |t| t.is(sym::INFINITY))) {
        return Ok(None);
    }
    let int = |e: &Expr| Expr::fn2(sym::ELEMENT, e.clone(), Expr::symbol(sym::INTEGERS));
    let before = f;
    // What has to be so for the whole anyway may be used for the sums inside.
    let mut given = given.to_vec();
    if !endless && f.any(&mut |t| t.head_sym() == Some(sym::SUM)) {
        given.extend([int(hi), Expr::fn2(sym::GREATER_EQUAL, hi.clone(), lo.clone())]);
    }
    let Some(f) = &open(cx, f, k, &given)? else { return Ok(None) };
    let Some((t, p, c1, c0)) = first(cx, f, k)? else {
        if f != before && !endless {
            cx.covers(int(hi))?;
        }
        return Ok((f != before).then(|| call("Sum", &[f, &Expr::list(vec![k.clone(), lo.clone(), hi.clone()])])));
    };
    let at = cx.value(&times(vec![n(-1), c0, Expr::fn2(sym::POWER, c1.clone(), n(-1))]))?;
    let range = |lo: &Expr, hi: &Expr| Expr::list(vec![k.clone(), lo.clone(), hi.clone()]);
    if !endless {
        let before = cx.value(&plus(vec![lo.clone(), n(-1)]))?;
        cx.covers(Expr::fn2(sym::GREATER_EQUAL, hi.clone(), before))?;
        cx.covers(int(hi))?;
    }
    let s = match p {
        Piece::Point { a, b, .. } => {
            let c = Expr::fn2(sym::UNEQUAL, c1.clone(), n(0));
            if cx.decide(&c) != Some(true) {
                cx.covers(c)?;
            }
            let all = with(f, &t, &b);
            let all = if cx.value(&all)?.is_int(0) { n(0) } else { call("Sum", &[&all, &range(lo, hi)]) };
            match cx.decide(&int(&at)) {
                Some(false) => return Ok(Some(all)),
                Some(true) => {}
                None => cx.need(int(&at))?,
            }
            let extra = plus(vec![with(f, &t, &a).subst_raw(k, &at), minus(&with(f, &t, &b).subst_raw(k, &at))]);
            let extra = cx.value(&extra)?;
            let mut when = vec![];
            when.extend((!down).then(|| Expr::fn2(sym::LESS_EQUAL, lo.clone(), at.clone())));
            when.extend((!endless).then(|| Expr::fn2(sym::LESS_EQUAL, at.clone(), hi.clone())));
            let extra = if when.is_empty() { extra } else { choose(Expr::of(sym::AND, when), extra, n(0)) };
            return Ok(Some(plus(vec![all, extra])));
        }
        Piece::Two(_) if down => return Ok(None),
        Piece::Two(s) => s,
    };
    let Some(up) = sign(cx, &c1) else { return Ok(None) };
    // The first whole number of the upper part: the least one above `at`, or from `at` on.
    let own = up == s.zero;
    let start = if own { Expr::fn1(sym::CEILING, at) } else { plus(vec![Expr::fn1(sym::FLOOR, at), n(1)]) };
    let from = call("Max", &[&start, lo]);
    let m = cx.value(&if endless { from } else { call("Min", &[&from, &plus(vec![hi.clone(), n(1)])]) })?;
    let (low, high) = if up { (&s.b, &s.a) } else { (&s.a, &s.b) };
    let (low, high) = (cx.value(&with(f, &t, low))?, cx.value(&with(f, &t, high))?);
    // Each part from `p` to `q`, for any two whole numbers with p <= q. A formula that gives 0 for q = p - 1 holds for a part
    // without terms as well.
    let (p, q) = (Expr::sym("\u{1}p"), Expr::sym("\u{1}q"));
    let mut out = vec![];
    for (f, a, b) in [(low, lo.clone(), plus(vec![m.clone(), n(-1)])), (high, m, hi.clone())] {
        if f.is_int(0) {
            continue;
        }
        let from = if a.as_i64().is_some() { a.clone() } else { p.clone() };
        let to = if b.is(sym::INFINITY) { b.clone() } else { q.clone() };
        let mut given = vec![int(&p), int(&q), Expr::fn2(sym::LESS_EQUAL, from.clone(), to.clone())];
        given.extend(lo.as_i64().map(|_| Expr::fn2(sym::LESS_EQUAL, lo.clone(), p.clone())));
        let v = cx.case(&call("Sum", &[&f, &range(&from, &to)]), &given)?;
        if v.any(&mut |t| matches!(t.head_name(), Some("Sum" | "ConditionalExpression")) || t.flags() & quod_expr::flag::INFINITE != 0) {
            return Ok(None);
        }
        if to == q {
            let none = cx.case(&Expr::fn1(sym::SIMPLIFY, v.subst_raw(&q, &plus(vec![from, n(-1)]))), &given[..2])?;
            if !none.is_int(0) {
                return Ok(None);
            }
        }
        out.push(v.subst_raw(&p, &a).subst_raw(&q, &b));
    }
    Ok(Some(Expr::fn1(sym::SIMPLIFY, plus(out))))
}

/// The sum of `c (-1)^k Binomial[n, k]` over all `k` is `c (1 - 1)^n`: 0, and `c` for n = 0.
pub fn alternating(cx: &mut Cx, f: &Expr, k: &Expr, top: &Expr) -> Result<Option<Found>, Stop> {
    let v = f.args_if(sym::TIMES).unwrap_or(&[]);
    let sign = |t: &Expr| t.args_if(sym::POWER).is_some_and(|p| p[0].is_int(-1) && p[1] == *k);
    let choose = |t: &Expr| t.args_of("Binomial").is_some_and(|b| b[0] == *top && b[1] == *k);
    let c: Vec<Expr> = v.iter().filter(|t| !sign(t) && !choose(t)).cloned().collect();
    if c.len() + 2 != v.len() || !v.iter().any(sign) || !v.iter().any(choose) || c.iter().any(|c| c.contains(k)) {
        return Ok(None);
    }
    cx.covers(Expr::fn2(sym::GREATER_EQUAL, top.clone(), n(0)))?;
    cx.covers(Expr::fn2(sym::ELEMENT, top.clone(), Expr::symbol(sym::INTEGERS)))?;
    let v = cx.value(&times([c, vec![call("KroneckerDelta", &[top])]].concat()))?;
    cx.note("By the binomial theorem this is (1 - 1)^n.");
    Ok(Some(Found::Weak(v, Basis::Certified)))
}

// ---------- Floor ----------
/// An antiderivative of a polynomial in `x` and `Floor[a x + b]`: with `j` for the floor it is one on each step, and what the
/// whole steps before add up to is a polynomial in their number.
fn flight(cx: &mut Cx, f: &Expr, x: &Expr) -> Result<Option<Expr>, Stop> {
    let mut floors: Vec<Expr> = vec![];
    f.visit(&mut |t| {
        if t.head_sym() == Some(sym::FLOOR) && t.contains(x) && !floors.contains(t) {
            floors.push(t.clone());
        }
        true
    });
    let ([fl], Some([u])) = (&floors[..], floors.first().map(|f| f.args())) else { return Ok(None) };
    let u = cx.value(&Expr::fn1(sym::EXPAND, u.clone()))?;
    let Some((a, b)) = line(cx, &u, x)? else { return Ok(None) };
    if a.as_rat().is_none() {
        cx.covers(Expr::fn2(sym::UNEQUAL, a.clone(), n(0)))?;
    }
    // In the variable y = a x + b the steps have the length 1.
    let (j, y) = (Expr::sym("\u{1}j"), Expr::sym("\u{1}y"));
    let per = Expr::fn2(sym::POWER, a, n(-1));
    let back = times(vec![plus(vec![y.clone(), minus(&b)]), per.clone()]);
    let g = cx.value(&Expr::fn1(sym::EXPAND, times(vec![per, with(f, fl, &j).subst_raw(x, &back)])))?;
    let Some(c) = coefficients(cx, &g, &y)? else { return Ok(None) };
    let mut most = c.len() + 1;
    for c in &c {
        let Some(c) = coefficients(cx, c, &j)? else { return Ok(None) };
        most = most.max(c.len() + 1);
    }
    most += c.len();
    if most > 24 {
        return Ok(None);
    }
    let h = plus(c.iter().enumerate().map(|(k, c)| times(vec![c.clone(), Expr::frac(1, k as i64 + 1), Expr::fn2(sym::POWER, y.clone(), n(k as i64 + 1))])).collect());
    let on = |y0: &Expr, j0: &Expr| h.subst_raw(&y, y0).subst_raw(&j, j0);
    // The sums of the first 0, 1, 2, ... steps, and from their differences the polynomial through them.
    let (mut s, mut rows) = (n(0), vec![n(0)]);
    for k in 0..most as i64 {
        s = cx.value(&Expr::fn1(sym::EXPAND, plus(vec![s, on(&n(k + 1), &n(k)), minus(&on(&n(k), &n(k)))])))?;
        rows.push(s.clone());
    }
    let (mut all, mut binomial) = (vec![], n(1));
    for k in 0..rows.len() {
        all.push(times(vec![rows[0].clone(), binomial.clone()]));
        binomial = times(vec![binomial, plus(vec![j.clone(), n(-(k as i64))]), Expr::frac(1, k as i64 + 1)]);
        rows = rows.windows(2).map(|w| cx.value(&Expr::fn1(sym::EXPAND, plus(vec![w[1].clone(), minus(&w[0])])))).collect::<Result<_, _>>()?;
    }
    let v = cx.value(&Expr::fn1(sym::EXPAND, plus([vec![h.clone(), minus(&on(&j, &j))], all].concat())))?;
    let v = cx.value(&Expr::fn1(sym::EXPAND, v.subst_raw(&y, &u)))?;
    Ok(Some(v.subst_raw(&j, &Expr::fn1(sym::FLOOR, u))))
}
/// The same for sums of such polynomials, and of terms without steps.
fn stairs(cx: &mut Cx, f: &Expr, x: &Expr) -> Result<Option<Expr>, Stop> {
    let f = f.rebuild_with(&|_| None, &mut |t| match (t.head_name(), t.args()) {
        (Some("Ceiling"), [u]) if t.contains(x) => minus(&Expr::fn1(sym::FLOOR, minus(u))),
        (Some("Mod"), [u, m]) if u.contains(x) && !m.contains(x) => plus(vec![u.clone(), times(vec![n(-1), m.clone(), Expr::fn1(sym::FLOOR, times(vec![u.clone(), Expr::fn2(sym::POWER, m.clone(), n(-1))]))])]),
        _ => t,
    });
    if let Some(v) = flight(cx, &f, x)? {
        return Ok(Some(v));
    }
    let f = cx.value(&Expr::fn1(sym::EXPAND, f))?;
    let mut out = vec![];
    for t in f.args_if(sym::PLUS).unwrap_or(&[]) {
        let steps = t.any(&mut |t| t.head_sym() == Some(sym::FLOOR) && t.contains(x));
        let v = if steps { flight(cx, t, x)? } else { Some(call("Integrate", &[t, x])) };
        let Some(v) = v else { return Ok(None) };
        out.push(v);
    }
    Ok((!out.is_empty()).then(|| plus(out)))
}
/// `Integrate[Floor[x], {x, p, q}]` for any ends, by an antiderivative without jumps.
pub fn floors(cx: &mut Cx, f: &Expr, x: &Expr, ends: Option<(&Expr, &Expr)>) -> Result<Option<Found>, Stop> {
    let Some(v) = stairs(cx, f, x)? else { return Ok(None) };
    if let Some((p, q)) = ends {
        if p.any(&mut |t| t.is(sym::INFINITY)) || q.any(&mut |t| t.is(sym::INFINITY)) {
            return Ok(None);
        }
        let v = cx.value(&plus(vec![v.subst_raw(x, q), minus(&v.subst_raw(x, p))]))?;
        return Ok(Some(Found::Weak(v, Basis::Sampled)));
    }
    cx.note("This antiderivative is continuous, and its derivative is the integrand everywhere but where Floor jumps.");
    Ok(Some(Found::Weak(v, Basis::Sampled)))
}

// ---------- mass in one point ----------
/// The integral of `g DiracDelta[u]` and of its derivatives, with `u = c (x - r)`: `g` at `r`, over the size of `c`.
pub fn mass(cx: &mut Cx, f: &Expr, x: &Expr, ends: Option<(&Expr, &Expr)>) -> Result<Option<Expr>, Stop> {
    if !f.any(&mut |t| t.is_sym("DiracDelta")) {
        return Ok(None);
    }
    let f = cx.value(&Expr::fn1(sym::EXPAND, f.clone()))?;
    let mut out = vec![];
    for t in f.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(&f)) {
        let v = t.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(t));
        // The order of the derivative and the argument.
        let point = |f: &Expr| match f.args() {
            [u] if f.head().is_sym("DiracDelta") => Some((0, u.clone())),
            [u] if f.head().head().head_name() == Some("Derivative") && f.head().args().first().is_some_and(|d| d.is_sym("DiracDelta")) => Some((f.head().head().args().first()?.as_i64()?, u.clone())),
            _ => None,
        };
        let at: Vec<usize> = (0..v.len()).filter(|k| v[*k].contains(x) && point(&v[*k]).is_some()).collect();
        let whole = |t: &Expr| match ends {
            None => call("Integrate", &[t, x]),
            Some((p, q)) => call("Integrate", &[t, &Expr::list(vec![x.clone(), p.clone(), q.clone()])]),
        };
        let [k] = at[..] else {
            if t.any(&mut |t| t.is_sym("DiracDelta")) {
                return Ok(None);
            }
            out.push(whole(t));
            continue;
        };
        let (order, u) = point(&v[k]).unwrap();
        let g = times(v.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, f)| f.clone()).collect());
        // At a jump or a corner of the rest there is no value to take.
        if quod_engine::cases::has(&g, x) || g.any(&mut |t| t.is_sym("DiracDelta") || t.is_sym("HeavisideTheta") || t.is_sym("Floor")) || !(0..=20).contains(&order) {
            return Ok(None);
        }
        let mut zeros = vec![];
        match line(cx, &u, x)? {
            Some((c, d)) => zeros.push((cx.value(&times(vec![n(-1), d, Expr::fn2(sym::POWER, c.clone(), n(-1))]))?, c)),
            None if order == 0 && ends.is_some() => {
                // Every zero counts, with the slope there.
                let Some(all) = coefficients(cx, &u, x)?.filter(|_| u.variables().len() == 1) else { return Ok(None) };
                let roots = cx.value(&Expr::call("Solve", vec![Expr::fn2(sym::EQUAL, u.clone(), n(0)), x.clone(), Expr::symbol(sym::REALS)]))?;
                let Some(l) = elements(&roots) else { return Ok(None) };
                let d = cx.value(&Expr::fn2(sym::D, u.clone(), x.clone()))?;
                for s in &l {
                    let Some(r) = s.args().first().and_then(|r| r.args_if(sym::RULE)).map(|r| r[1].clone()) else { return Ok(None) };
                    let slope = cx.value(&d.subst_raw(x, &r))?;
                    if cx.decide(&Expr::fn2(sym::UNEQUAL, slope.clone(), n(0))) != Some(true) {
                        return Ok(None);
                    }
                    zeros.push((r, slope));
                }
                // As many zeros as the degree: there are no others.
                if zeros.len() + 1 != all.len() {
                    return Ok(None);
                }
            }
            None => return Ok(None),
        }
        for (r, c) in zeros {
            if cx.decide(&Expr::fn2(sym::UNEQUAL, c.clone(), n(0))) != Some(true) {
                cx.need(Expr::fn2(sym::UNEQUAL, c.clone(), n(0)))?;
            }
            // By parts, once for each derivative: that of DiracDelta[c (x - r)] is c times DiracDelta'.
            let d = if order == 0 { g.clone() } else { Expr::fn2(sym::D, g.clone(), Expr::list(vec![x.clone(), n(order)])) };
            let d = cx.value(&d)?;
            if d.any(&mut |t| t.head_sym() == Some(sym::D)) {
                return Ok(None);
            }
            let v = cx.value(&d.subst_raw(x, &r))?;
            if v.any(&mut |t| t.is(sym::INFINITY) || t.is(sym::INDETERMINATE) || t.is(sym::COMPLEX_INFINITY)) {
                return cx.refuse(quod_kernel::Kind::Undefined, format!("The integrand has no value at {} = {}, where all of the mass is", x.text(20).0, r.text(60).0));
            }
            let v = cx.value(&times(vec![n(if order % 2 == 0 { 1 } else { -1 }), v, Expr::fn2(sym::POWER, Expr::fn1(sym::ABS, c.clone()), n(-1)), Expr::fn2(sym::POWER, c, n(-order))]))?;
            let Some((p, q)) = ends else {
                // On the right of the point, and nothing on its left. A derivative would leave more than a step.
                if order > 0 {
                    return Ok(None);
                }
                out.push(times(vec![v, Expr::call("HeavisideTheta", vec![plus(vec![x.clone(), minus(&r)])])]));
                continue;
            };
            let mut inside = vec![];
            for (a, b) in [(p, &r), (&r, q)] {
                if a.any(&mut |t| t.is(sym::INFINITY)) || b.any(&mut |t| t.is(sym::INFINITY)) {
                    continue;
                }
                let c = Expr::fn2(sym::LESS, a.clone(), b.clone());
                match cx.decide(&c) {
                    Some(true) => {}
                    Some(false) if cx.decide(&Expr::fn2(sym::EQUAL, a.clone(), b.clone())) == Some(true) => return cx.refuse(quod_kernel::Kind::Undefined, "All of the mass is at an end of the range, and how much of it counts is a matter of definition"),
                    Some(false) => inside.push(Expr::symbol(sym::FALSE)),
                    None => {
                        cx.need(Expr::fn2(sym::UNEQUAL, r.clone(), if std::ptr::eq(b, &r) { p.clone() } else { q.clone() }))?;
                        inside.push(c);
                    }
                }
            }
            if inside.iter().any(|c| c.is(sym::FALSE)) {
                continue;
            }
            out.push(if inside.is_empty() { v } else { choose(if inside.len() == 1 { inside[0].clone() } else { Expr::of(sym::AND, inside) }, v, n(0)) });
        }
    }
    Ok(Some(plus(out)))
}
