//! Rewriting between forms: angles taken apart and put together, exponentials, logarithms and powers taken apart where that is
//! allowed, functions written in simpler ones. Every step is an identity; what it needs is stated.
use super::elementary::call;
use super::number::C;
use super::poly::{expand, factor, raise};
use super::arith::{plus, split, times};
use crate::registry::Out;
use crate::{Cx, Stop};
use quod_expr::{flag, sym, Expr};
use quod_num::{Int, Rat};

pub(super) type E = Result<Expr, Stop>;
type R = Result<Out, Stop>;

fn rat(a: i64, b: i64) -> Expr {
    Expr::frac(a, b)
}
pub(super) fn add(cx: &mut Cx, v: &[Expr]) -> E {
    if let [x] = v { Ok(x.clone()) } else { plus(cx, v) }
}
pub(super) fn mul(cx: &mut Cx, v: &[Expr]) -> E {
    if let [x] = v { Ok(x.clone()) } else { times(cx, v) }
}
fn neg(cx: &mut Cx, e: &Expr) -> E {
    times(cx, &[(-1).into(), e.clone()])
}
fn over(cx: &mut Cx, a: &Expr, b: &Expr) -> E {
    let b = raise(cx, b, &(-1).into())?;
    times(cx, &[a.clone(), b])
}
/// `e` from the inside to the outside, every part in normal form before `f` sees it. Held parts and the cases of
/// `If` and `Piecewise` stay as they are.
pub(super) fn walk(cx: &mut Cx, e: &Expr, f: &mut dyn FnMut(&mut Cx, &Expr) -> Result<Option<Expr>, Stop>) -> E {
    let mut failed = None;
    let keep = |t: &Expr| matches!(t.head_sym(), Some(sym::FUNCTION | sym::HOLD | sym::HOLD_FORM | sym::HOLD_COMPLETE | sym::IF | sym::PIECEWISE));
    let mut held = std::collections::HashMap::<Expr, Expr>::new();
    let v = e.rebuild(&keep, &mut |t| {
        if failed.is_some() || t.is_atom() {
            return t;
        }
        let r = (|| {
            cx.spend(8)?;
            if let Some(v) = held.get(&t) {
                return Ok(v.clone());
            }
            let n = match (t.head_sym(), t.args()) {
                (Some(sym::PLUS), a) => plus(cx, a)?,
                (Some(sym::TIMES), a) => times(cx, a)?,
                (Some(sym::POWER), [b, x]) => raise(cx, b, x)?,
                (Some(sym::LIST), _) => t.clone(),
                _ => cx.value(&t)?,
            };
            let v = f(cx, &n)?.unwrap_or(n);
            held.insert(t.clone(), v.clone());
            Ok(v)
        })();
        r.unwrap_or_else(|s| {
            failed = Some(s);
            t
        })
    });
    failed.map_or(Ok(v), Err)
}

// ---------- angles ----------
const CIRCULAR: [&str; 6] = ["Sin", "Cos", "Tan", "Cot", "Sec", "Csc"];
const HYPERBOLIC: [&str; 6] = ["Sinh", "Cosh", "Tanh", "Coth", "Sech", "Csch"];
/// Which of the six it is, of angles or of the hyperbola, and its argument.
fn trig(e: &Expr) -> Option<(bool, usize, &Expr)> {
    let (h, [x]) = (e.head_sym()?, e.args()) else { return None };
    let at = |v: &[&str; 6]| v.iter().position(|s| *s == h.name());
    at(&CIRCULAR).map(|k| (false, k, x)).or_else(|| at(&HYPERBOLIC).map(|k| (true, k, x)))
}
pub(super) fn has_trig(e: &Expr) -> bool {
    e.any(&mut |t| trig(t).is_some())
}
/// One of the six from sine and cosine.
fn from_both(cx: &mut Cx, k: usize, s: &Expr, c: &Expr) -> E {
    match k {
        0 => Ok(s.clone()),
        1 => Ok(c.clone()),
        2 => over(cx, s, c),
        3 => over(cx, c, s),
        4 => raise(cx, c, &(-1).into()),
        _ => raise(cx, s, &(-1).into()),
    }
}
/// Largest multiple of an angle that is taken apart.
const MULTIPLE: i64 = 100;
/// Sine and cosine of `u`, or the hyperbolic ones, in those of its terms without whole factors.
fn both(cx: &mut Cx, u: &Expr, hyp: bool) -> Result<(Expr, Expr), Stop> {
    let (mut s, mut c) = (Expr::from(0), Expr::from(1));
    let (sin, cos) = if hyp { ("Sinh", "Cosh") } else { ("Sin", "Cos") };
    let sign: i64 = if hyp { 1 } else { -1 };
    for t in u.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(u)) {
        let (k, r) = split(t);
        let n = k.as_rat().map_or(Int::ONE, |k| k.num().clone());
        let n = n.to_i64().filter(|n| n.abs() <= MULTIPLE && !r.is_int(1) && !r.is(sym::PI)).unwrap_or(1);
        let base = times(cx, &[rat(1, n), t.clone()])?;
        let (p, q) = (cx.value(&call(sin, base.clone()))?, cx.value(&call(cos, base))?);
        // (q + i p)^n
        let (mut a, mut b) = (vec![], vec![]);
        let m = n.unsigned_abs();
        let mut choose = Int::ONE;
        for j in 0..=m {
            let mut v = vec![Expr::int(if (j / 2) % 2 == 1 && !hyp { -&choose } else { choose.clone() })];
            if j > 0 {
                v.push(raise(cx, &p, &(j as i64).into())?);
            }
            if m > j {
                v.push(raise(cx, &q, &((m - j) as i64).into())?);
            }
            let v = times(cx, &v)?;
            if j % 2 == 1 { a.push(v) } else { b.push(v) }
            choose = &(&choose * &Int::from((m - j) as i64)) / &Int::from(j as i64 + 1);
        }
        let (mut a, b) = (add(cx, &a)?, add(cx, &b)?);
        if n < 0 {
            a = neg(cx, &a)?;
        }
        let sum = |cx: &mut Cx, v: [[&Expr; 2]; 2], sign: i64| {
            let x = times(cx, &[v[0][0].clone(), v[0][1].clone()])?;
            let y = times(cx, &[sign.into(), v[1][0].clone(), v[1][1].clone()])?;
            let e = plus(cx, &[x, y])?;
            expand(cx, &e)
        };
        (s, c) = (sum(cx, [[&s, &b], [&c, &a]], 1)?, sum(cx, [[&c, &b], [&s, &a]], sign)?);
    }
    Ok((s, c))
}
pub(super) fn trig_expand(cx: &mut Cx, e: &Expr) -> E {
    let v = walk(cx, e, &mut |cx, t| {
        let Some((hyp, k, u)) = trig(t) else { return Ok(None) };
        let (c, r) = split(u);
        if u.args_if(sym::PLUS).is_none() && (c.as_rat().is_none_or(|c| c.num().abs().is_one()) || r.is_int(1) || r.is(sym::PI)) {
            return Ok(None);
        }
        let (s, c) = both(cx, u, hyp)?;
        from_both(cx, k, &s, &c).map(Some)
    })?;
    expand(cx, &v)
}
/// A product of sines and cosines as a sum. A term is a factor, an angle with its function, and the same for the hyperbola;
/// 0 is a sine and 1 a cosine, and the cosine of 0 stands for nothing.
#[derive(Clone, PartialEq)]
struct Wave {
    k: Expr,
    of: [(usize, Expr); 2],
}
fn waves(cx: &mut Cx, v: Vec<Wave>, fam: usize, k: usize, u: &Expr) -> Result<Vec<Wave>, Stop> {
    let mut out: Vec<Wave> = vec![];
    for w in v {
        cx.spend(16 + out.len() as u64)?;
        let (j, x) = w.of[fam].clone();
        let minus = neg(cx, u)?;
        let (sum, dif) = (plus(cx, &[x.clone(), u.clone()])?, plus(cx, &[x, minus])?);
        // sin x sin u = (cos(x-u) - cos(x+u))/2, and so on; for the hyperbola the sign of the first turns.
        let hyp = fam == 1;
        let (g, a, b): (usize, i64, i64) = match (j, k) {
            (0, 0) => if hyp { (1, 1, -1) } else { (1, -1, 1) },
            (1, 1) => (1, 1, 1),
            (0, 1) => (0, 1, 1),
            _ => (0, 1, -1),
        };
        for (f, mut y) in [(a, sum), (b, dif)] {
            let mut f = f;
            if super::elementary::looks_negative(&y) {
                y = neg(cx, &y)?;
                f = if g == 0 { -f } else { f };
            }
            if g == 0 && y.is_int(0) {
                continue;
            }
            let k = times(cx, &[rat(f, 2), w.k.clone()])?;
            let mut of = w.of.clone();
            of[fam] = (g, y);
            match out.iter_mut().find(|o| o.of == of) {
                Some(o) => o.k = plus(cx, &[o.k.clone(), k])?,
                None => out.push(Wave { k, of }),
            }
        }
        out.retain(|w| !w.k.is_int(0));
    }
    Ok(out)
}
pub(super) fn trig_reduce(cx: &mut Cx, e: &Expr) -> E {
    let e = expand(cx, e)?;
    let v = walk(cx, &e, &mut |cx, t| {
        let v = t.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(t));
        let count = |t: &Expr| match (t.args_if(sym::POWER), trig(t)) {
            (_, Some((_, 0 | 1, _))) => 1,
            (Some([b, n]), _) if matches!(trig(b), Some((_, 0 | 1, _))) => n.as_i64().filter(|n| (1..=MULTIPLE).contains(n)).unwrap_or(0),
            _ => 0,
        };
        if v.iter().map(count).sum::<i64>() < 2 {
            return Ok(None);
        }
        let none = || (1, Expr::from(0));
        let mut w = vec![Wave { k: 1.into(), of: [none(), none()] }];
        let mut rest = vec![];
        for t in v {
            let n = count(t);
            if n == 0 {
                rest.push(t.clone());
                continue;
            }
            let (hyp, k, u) = trig(t.args_if(sym::POWER).map_or(t, |a| &a[0])).unwrap();
            for _ in 0..n {
                w = waves(cx, w, hyp as usize, k, u)?;
            }
        }
        let mut out = vec![];
        for w in w {
            let mut f = vec![w.k];
            for ((k, u), names) in w.of.into_iter().zip([CIRCULAR, HYPERBOLIC]) {
                if !(k == 1 && u.is_int(0)) {
                    f.push(cx.value(&call(names[k], u))?);
                }
            }
            f.extend(rest.iter().cloned());
            out.push(times(cx, &f)?);
        }
        add(cx, &out).map(Some)
    })?;
    expand(cx, &v)
}
/// Even powers of one of sine and cosine written in the other: `which` goes.
pub(super) fn pythagoras(cx: &mut Cx, e: &Expr, which: usize) -> E {
    let v = walk(cx, e, &mut |cx, t| {
        let Some([b, n]) = t.args_if(sym::POWER) else { return Ok(None) };
        let (Some((hyp, k, u)), Some(n)) = (trig(b), n.as_i64().filter(|n| (2..=MULTIPLE).contains(n))) else { return Ok(None) };
        if k != which {
            return Ok(None);
        }
        let other = cx.value(&call(if hyp { HYPERBOLIC } else { CIRCULAR }[1 - k], u.clone()))?;
        let sq = raise(cx, &other, &2.into())?;
        // sin^2 = 1 - cos^2, cos^2 = 1 - sin^2, sinh^2 = cosh^2 - 1, cosh^2 = 1 + sinh^2
        let (one, s) = match (hyp, k) {
            (false, _) => (1, -1),
            (true, 0) => (-1, 1),
            _ => (1, 1),
        };
        let sq = times(cx, &[s.into(), sq])?;
        let sum = plus(cx, &[one.into(), sq])?;
        let p = raise(cx, &sum, &(n / 2).into())?;
        if n % 2 == 0 { Ok(Some(p)) } else { times(cx, &[p, b.clone()]).map(Some) }
    })?;
    expand(cx, &v)
}
/// Tan, Cot, Sec and Csc as quotients of Sin and Cos.
pub(super) fn in_sines(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let Some((hyp, k @ 2.., u)) = trig(t) else { return Ok(None) };
        let names = if hyp { HYPERBOLIC } else { CIRCULAR };
        from_both(cx, k, &call(names[0], u.clone()), &call(names[1], u.clone())).map(Some)
    })
}
/// `sin/cos` as `tan`, `1/cos` as `sec`.
pub(super) fn in_all_six(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let Some(v) = t.args_if(sym::TIMES).or_else(|| t.args_if(sym::POWER).map(|_| std::slice::from_ref(t))) else { return Ok(None) };
        // The parts were rewritten already: `Sec` is `Cos` below.
        let mut v = v.to_vec();
        for t in &mut v {
            let (b, n) = t.base_exp();
            if let (Some((hyp, k @ (4 | 5), u)), Some(n)) = (trig(&b), n.as_i64()) {
                *t = Expr::fn2(sym::POWER, call(if hyp { HYPERBOLIC } else { CIRCULAR }[5 - k], u.clone()), (-n).into());
            }
        }
        let mut hit = false;
        for i in 0..v.len() {
            let (b, n) = v[i].base_exp();
            let (Some((hyp, k @ (0 | 1), u)), Some(n)) = (trig(&b), n.as_i64().filter(|n| *n < 0)) else { continue };
            let names = if hyp { HYPERBOLIC } else { CIRCULAR };
            hit = true;
            let top = call(names[1 - k], u.clone());
            let j = v.iter().position(|x| x.base_exp().0 == top && x.base_exp().1.as_i64().is_some_and(|m| m > 0));
            let (m, j) = j.map_or((0, 0), |j| (v[j].base_exp().1.as_i64().unwrap(), j));
            let both = m.min(-n);
            let quotient = cx.value(&call(names[if k == 1 { 2 } else { 3 }], u.clone()))?;
            let inverse = cx.value(&call(names[if k == 1 { 4 } else { 5 }], u.clone()))?;
            let (p, q) = (raise(cx, &quotient, &both.into())?, raise(cx, &inverse, &(-n - both).into())?);
            v[i] = times(cx, &[p, q])?;
            if m > 0 {
                v[j] = raise(cx, &top, &(m - both).into())?;
            }
        }
        if hit { mul(cx, &v).map(Some) } else { Ok(None) }
    })
}
/// Two sines or cosines with factors of the same size as a product.
fn pairs(cx: &mut Cx, e: &Expr) -> Result<Option<Expr>, Stop> {
    let Some([a, b]) = e.args_if(sym::PLUS) else { return Ok(None) };
    let ((k, x), (l, y)) = (split(a), split(b));
    let (Some(k), Some(l)) = (k.as_rat(), l.as_rat()) else { return Ok(None) };
    if k.abs() != l.abs() {
        return Ok(None);
    }
    let same = k == l;
    let half = |cx: &mut Cx, x: &Expr, y: &Expr, s: i64| {
        let y = times(cx, &[s.into(), y.clone()])?;
        let v = plus(cx, &[x.clone(), y])?;
        let v = times(cx, &[rat(1, 2), v])?;
        expand(cx, &v)
    };
    let write = |cx: &mut Cx, f: &[(&str, &Expr)], c: &Rat| {
        let mut v = vec![Expr::rat(c.clone())];
        for (h, u) in f {
            v.push(cx.value(&call(h, (*u).clone()))?);
        }
        times(cx, &v).map(Some)
    };
    let two = Rat::from(2);
    // 1 + cos u = 2 cos(u/2)^2, 1 - cos u = 2 sin(u/2)^2; cosh u + 1 = 2 cosh(u/2)^2, cosh u - 1 = 2 sinh(u/2)^2
    if x.is_int(1) {
        let Some((hyp, 1, u)) = trig(&y) else { return Ok(None) };
        let u = half(cx, u, &0.into(), 1)?;
        let h = if hyp { HYPERBOLIC } else { CIRCULAR }[same as usize];
        let c = if hyp && !same { l * &two } else { k * &two };
        return write(cx, &[(h, &u), (h, &u)], &c);
    }
    let (Some((hyp, i @ (0 | 1), u)), Some((hyp2, j @ (0 | 1), v))) = (trig(&x), trig(&y)) else { return Ok(None) };
    if hyp != hyp2 || i != j {
        return Ok(None);
    }
    let (p, q) = (half(cx, u, v, 1)?, half(cx, u, v, -1)?);
    let c = k * &two;
    let [s, c2] = if hyp { ["Sinh", "Cosh"] } else { ["Sin", "Cos"] };
    match (i, same) {
        (0, true) => write(cx, &[(s, &p), (c2, &q)], &c),
        (0, false) => write(cx, &[(c2, &p), (s, &q)], &c),
        (_, true) => write(cx, &[(c2, &p), (c2, &q)], &c),
        _ => write(cx, &[(s, &p), (s, &q)], &if hyp { c } else { -c }),
    }
}
/// The shortest of several products.
pub(super) fn trig_factor(cx: &mut Cx, e: &Expr) -> E {
    if !has_trig(e) {
        return factor(cx, e);
    }
    let mut best: Option<Expr> = None;
    let mut forms = vec![e.clone(), trig_expand(cx, e)?, trig_reduce(cx, e)?];
    for w in 0..2 {
        let v = pythagoras(cx, &forms[1].clone(), w)?;
        forms.push(v);
    }
    for f in forms {
        let f = factor(cx, &f)?;
        let f = walk(cx, &f, &mut |cx, t| if t.args_if(sym::PLUS).is_some() { pairs(cx, t) } else { Ok(None) })?;
        // A product of more parts first, then the shorter one.
        let rank = |e: &Expr| (e.args_if(sym::PLUS).is_some(), e.leaves());
        if best.as_ref().is_none_or(|b| rank(&f) < rank(b)) {
            best = Some(f);
        }
    }
    Ok(best.unwrap())
}

// ---------- exponentials ----------
fn e_to(cx: &mut Cx, x: &Expr) -> E {
    raise(cx, &Expr::symbol(sym::E), x)
}
/// The inverse functions as logarithms: the principal values on the whole plane.
const INVERSE: [(&str, &str); 12] = [
    ("ArcSin", "-I Log[I x+Sqrt[1-x^2]]"),
    ("ArcCos", "Pi/2+I Log[I x+Sqrt[1-x^2]]"),
    ("ArcTan", "I/2 Log[1-I x]-I/2 Log[1+I x]"),
    ("ArcCot", "I/2 Log[1-I/x]-I/2 Log[1+I/x]"),
    ("ArcSec", "Pi/2+I Log[I/x+Sqrt[1-1/x^2]]"),
    ("ArcCsc", "-I Log[I/x+Sqrt[1-1/x^2]]"),
    ("ArcSinh", "Log[x+Sqrt[1+x^2]]"),
    ("ArcCosh", "Log[x+Sqrt[x-1] Sqrt[x+1]]"),
    ("ArcTanh", "-1/2 Log[1-x]+1/2 Log[1+x]"),
    ("ArcCoth", "-1/2 Log[1-1/x]+1/2 Log[1+1/x]"),
    ("ArcSech", "Log[Sqrt[1/x-1] Sqrt[1/x+1]+1/x]"),
    ("ArcCsch", "Log[Sqrt[1+1/x^2]+1/x]"),
];
/// A formula in `x`, with `u` for `x`.
fn put(cx: &mut Cx, f: &str, u: &Expr) -> E {
    let f = quod_expr::parse(f).unwrap().rebuild_with(&|t| t.as_sym().is_some_and(|s| s.name() == "x").then(|| u.clone()), &mut |e| e);
    cx.value(&f)
}
pub(super) fn to_exp(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        if let Some((hyp, k, u)) = trig(t) {
            let i = Expr::symbol(sym::I);
            let x = if hyp { u.clone() } else { times(cx, &[i.clone(), u.clone()])? };
            let y = neg(cx, &x)?;
            let (a, b) = (e_to(cx, &x)?, e_to(cx, &y)?);
            let half = |cx: &mut Cx, f: Expr, g: Expr| {
                let v = [times(cx, &[f, a.clone()])?, times(cx, &[g, b.clone()])?];
                plus(cx, &v)
            };
            let c = half(cx, rat(1, 2), rat(1, 2))?;
            let s = if hyp { half(cx, rat(1, 2), rat(-1, 2))? } else {
                let (p, q) = (times(cx, &[rat(-1, 2), i.clone()])?, times(cx, &[rat(1, 2), i])?);
                half(cx, p, q)?
            };
            return from_both(cx, k, &s, &c).map(Some);
        }
        let Some((_, f)) = t.head_sym().and_then(|h| INVERSE.iter().find(|x| x.0 == h.name())).filter(|_| t.len() == 1) else { return Ok(None) };
        put(cx, f, &t.args()[0]).map(Some)
    })
}
pub(super) fn from_exp(cx: &mut Cx, e: &Expr) -> E {
    walk(cx, e, &mut |cx, t| {
        let x = match t.args_if(sym::POWER) {
            Some([b, x]) if b.is(sym::E) => x.clone(),
            // 2^x is E^(x Log[2])
            Some([b, x]) if b.as_rat().is_some_and(|b| !b.is_neg() && !b.is_zero()) && C::of(x).is_none() => {
                let l = cx.value(&Expr::fn1(sym::LOG, b.clone()))?;
                times(cx, &[l, x.clone()])?
            }
            _ => return Ok(None),
        };
        if C::of(&x).is_some_and(|x| x.is_real()) {
            return Ok(None);
        }
        let v = [cx.value(&call("Cosh", x.clone()))?, cx.value(&call("Sinh", x))?];
        plus(cx, &v).map(Some)
    })
}

// ---------- logarithms and powers ----------
fn positive(e: &Expr) -> Expr {
    Expr::fn2(sym::GREATER, e.clone(), 0.into())
}
/// `(a b)^c = a^c b^c`, `(a^b)^c = a^(b c)`, `Log[a b] = Log[a] + Log[b]` and `Log[a^b] = b Log[a]`, for positive bases and
/// real exponents, which become conditions. One factor may be anything. `sure`: only what needs no new condition.
pub(super) fn power_expand(cx: &mut Cx, e: &Expr, logs_only: bool, sure: bool) -> E {
    /// The factors of a base with their exponents, the number as one of them.
    fn factors(cx: &mut Cx, b: &Expr, sure: bool) -> Result<Vec<(Expr, Expr)>, Stop> {
        let sums = b.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(b)).iter().any(|t| t.base_exp().0.args_if(sym::PLUS).is_some());
        let b = if sums { factor(cx, b)? } else { b.clone() };
        let (mut out, mut open, mut number) = (vec![], vec![], vec![]);
        for t in b.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(&b)) {
            let (x, k) = match t.args_if(sym::POWER) {
                _ if super::digits::is_constant(cx, t) => {
                    number.push(t.clone());
                    continue;
                }
                Some([x, k]) => (x.clone(), k.clone()),
                _ => (t.clone(), 1.into()),
            };
            let real = Expr::fn2(sym::ELEMENT, k.clone(), Expr::symbol(sym::REALS));
            let known = (x.is(sym::E) || cx.decide(&positive(&x)) == Some(true)) && (!sure || cx.decide(&real) == Some(true));
            if known {
                cx.need(real)?;
                out.push((x, k));
            } else if sure {
                open.push((t.clone(), 1.into()));
            } else {
                cx.need(real)?;
                open.push((x, k));
            }
        }
        let number = mul(cx, &number)?;
        let plain = number.is_int(1) || cx.decide(&positive(&number)) == Some(true);
        if sure && !open.is_empty() {
            let mut v: Vec<Expr> = open.into_iter().map(|f| f.0).collect();
            if !plain {
                v.push(number.clone());
            }
            out.push((mul(cx, &v)?, 1.into()));
            if !plain {
                return Ok(out);
            }
        } else {
            if !(plain && matches!(&open[..], [(_, k)] if k.is_int(1))) {
                for (x, _) in &open {
                    cx.need(positive(x))?;
                }
            }
            out.extend(open);
        }
        if !number.is_int(1) {
            out.insert(0, (number, 1.into()));
        }
        Ok(out)
    }
    // Is there something to take apart?
    let apart = |b: &Expr| b.args_if(sym::TIMES).is_some() || b.args_if(sym::POWER).is_some();
    walk(cx, e, &mut |cx, t| match (t.head_sym(), t.args()) {
        (Some(sym::POWER), [b, x]) if !logs_only && x.as_int().is_none() && !super::digits::is_constant(cx, b) && apart(b) => {
            let f = factors(cx, b, sure)?;
            if f.len() == 1 && f[0].0 == *b {
                return Ok(None);
            }
            let mut out = vec![];
            for (g, k) in f {
                let y = times(cx, &[k, x.clone()])?;
                out.push(raise(cx, &g, &y)?);
            }
            mul(cx, &out).map(Some)
        }
        (Some(sym::ABS), [x]) if !logs_only && !sure => {
            cx.need(Expr::fn2(sym::GREATER_EQUAL, x.clone(), 0.into()))?;
            Ok(Some(x.clone()))
        }
        (Some(sym::LOG), [b]) if !super::digits::is_constant(cx, b) && apart(b) => {
            let f = factors(cx, b, sure)?;
            if f.len() == 1 && f[0].0 == *b {
                return Ok(None);
            }
            let mut out = vec![];
            for (g, k) in f {
                let l = cx.value(&Expr::fn1(sym::LOG, g))?;
                out.push(times(cx, &[k, l])?);
            }
            add(cx, &out).map(Some)
        }
        _ => Ok(None),
    })
}
/// Logarithms with rational factors in a sum as one logarithm. `sure`: only where that needs no new condition.
pub(super) fn log_combine(cx: &mut Cx, e: &Expr, sure: bool) -> E {
    walk(cx, e, &mut |cx, t| {
        let Some(v) = t.args_if(sym::PLUS) else { return Ok(None) };
        let (mut logs, mut rest): (Vec<(Rat, Expr)>, Vec<Expr>) = (vec![], vec![]);
        for t in v {
            let (k, r) = split(t);
            match (k.as_rat(), r.args_if(sym::LOG)) {
                (Some(k), Some([x])) if !sure || cx.decide(&positive(x)) == Some(true) => logs.push((k.clone(), x.clone())),
                _ => rest.push(t.clone()),
            }
        }
        if logs.len() < 2 {
            return Ok(None);
        }
        // The common factor goes in front, so that no roots appear.
        let l = logs.iter().fold(Int::ONE, |l, (k, _)| l.lcm(k.den()));
        let g = logs.iter().fold(Int::ZERO, |g, (k, _)| g.gcd(&(k * &Rat::from(l.clone())).num().abs()));
        let c = Rat::new(g, l);
        let mut p = vec![];
        for (k, x) in logs {
            if !sure && C::of(&x).is_none() {
                cx.need(positive(&x))?;
            }
            p.push(raise(cx, &x, &Expr::rat(&k / &c))?);
        }
        let p = mul(cx, &p)?;
        let p = cx.value(&Expr::fn1(sym::LOG, p))?;
        rest.push(times(cx, &[Expr::rat(c), p])?);
        add(cx, &rest).map(Some)
    })
}

// ---------- functions in simpler ones ----------
/// Cosine of `r Pi` in square roots, by halving angles, for a denominator with a factor of 8 or more.
fn halved(cx: &mut Cx, r: &Rat, d: u32) -> Result<Option<Expr>, Stop> {
    let v = Expr::fn2(sym::TIMES, Expr::rat(r.clone()), Expr::symbol(sym::PI));
    let v = cx.value(&call("Cos", v))?;
    if trig(v.args_if(sym::TIMES).and_then(|a| a.last()).unwrap_or(&v)).is_none() {
        return Ok(Some(v));
    }
    if d == 0 || r.den().bits() > 12 {
        return Ok(None);
    }
    // cos(u) = Sqrt[(1 + cos(2 u))/2] where it is not negative.
    let half = Rat::frac(1, 2);
    let t = r - &(&Rat::from((r * &half).floor()) * &Rat::from(2));
    let t = if t > Rat::from(1) { Rat::from(2) - t } else { t };
    let (t, minus) = if t > half { (Rat::from(1) - t, true) } else { (t, false) };
    let Some(c) = halved(cx, &(&t * &Rat::from(2)), d - 1)? else { return Ok(None) };
    // 1/2 Sqrt[2 + 2 cos]
    let c = times(cx, &[2.into(), c])?;
    let c = expand(cx, &c)?;
    let s = plus(cx, &[2.into(), c])?;
    let s = raise(cx, &s, &rat(1, 2))?;
    times(cx, &[rat(if minus { -1 } else { 1 }, 2), s]).map(Some)
}
/// Whole numbers in an argument that are taken out as factors.
const STEPS: i64 = 50;
pub(super) fn function_expand(cx: &mut Cx, e: &Expr) -> E {
    let shift = |x: &Expr| -> i64 { x.args_if(sym::PLUS).and_then(|a| a.iter().find_map(|t| t.as_i64())).filter(|n| n.abs() <= STEPS).unwrap_or(0) };
    walk(cx, e, &mut |cx, t| match (t.head_sym().map_or("", |h| h.name()), t.args()) {
        ("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc", [u]) => {
            let (_, k, _) = trig(t).unwrap();
            if let Some(r) = super::elementary::turns(u) {
                let Some(c) = halved(cx, &r, 6)? else { return Ok(None) };
                let Some(s) = halved(cx, &(Rat::frac(1, 2) - &r), 6)? else { return Ok(None) };
                return from_both(cx, k, &s, &c).map(Some);
            }
            // Multiples of an inverse function.
            let of = |t: &Expr| split(t).1.head_sym().is_some_and(|h| h.name().starts_with("Arc"));
            if !u.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(u)).iter().all(of) {
                return Ok(None);
            }
            let (s, c) = both(cx, u, false)?;
            from_both(cx, k, &s, &c).map(Some)
        }
        (h @ ("Factorial" | "Gamma"), [x]) => {
            // (x + n)! = (x + n) ... (x + 1) x!
            let n = shift(x);
            if n == 0 {
                return Ok(None);
            }
            let base = plus(cx, &[x.clone(), (-n).into()])?;
            let first = if h == "Factorial" { 1 } else { 0 };
            let mut v = vec![cx.value(&call(h, base.clone()))?];
            for j in 0..n.abs() {
                let k = if n > 0 { j + first } else { -j - 1 + first };
                let f = plus(cx, &[base.clone(), k.into()])?;
                v.push(raise(cx, &f, &n.signum().into())?);
            }
            times(cx, &v).map(Some)
        }
        ("Binomial", [n, k]) => {
            if let Some(k) = k.as_i64().filter(|k| (0..=STEPS).contains(k)) {
                let mut v = vec![Expr::rat(Rat::new(Int::ONE, Int::factorial(k as u64)))];
                for j in 0..k {
                    v.push(plus(cx, &[n.clone(), (-j).into()])?);
                }
                return times(cx, &v).map(Some);
            }
            let one = |cx: &mut Cx, x: &Expr| -> E {
                let x = plus(cx, &[x.clone(), 1.into()])?;
                cx.value(&call("Gamma", x))
            };
            let m = neg(cx, k)?;
            let m = plus(cx, &[n.clone(), m])?;
            let (a, b, c) = (one(cx, n)?, one(cx, k)?, one(cx, &m)?);
            let d = times(cx, &[b, c])?;
            over(cx, &a, &d).map(Some)
        }
        _ => Ok(None),
    })
}
/// The rewriting functions of the table, over lists and both sides of equations.
pub(super) fn run(cx: &mut Cx, e: &Expr, f: fn(&mut Cx, &Expr) -> E) -> R {
    if e.flags() & flag::OBJ != 0 {
        return Ok(Out::Same);
    }
    let v = super::poly::each(cx, e, &f)?;
    Ok(Out::Eval(v))
}
