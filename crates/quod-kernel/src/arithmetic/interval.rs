//! Numbers of which only the bounds are known: `Interval[{1, 2}]` is every number from 1 to 2.
//!
//! The ends are worked out exactly. If one of them was a decimal, the results are rounded outwards at the end, so that the
//! true number never gets lost.
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{flag, sym, Expr};
use quod_num::Rat;

type R<T> = Result<T, Stop>;
type Span = (Expr, Expr);

pub(super) const FUNCTIONS: &[Function] = &[
    f("Interval", "Interval[{1, 2}] is a number of which only the bounds 1 and 2 are known; Interval[{1, 2}, {5, 6}] lies in one of the two").attrs(FORM).run(Exact, |cx, a| {
        let Some(v) = spans(cx, a)? else { return Ok(Out::Same) };
        let v = joined(cx, v)?;
        Ok(if v.args() == a { Out::Same } else { Out::Done(v) })
    }).examples(&[("Interval[{1,2}]+Interval[{3,5}]", "Interval[{4,7}]"), ("Interval[{-1,2}]^2", "Interval[{0,4}]")]),
    f("IntervalArithmetic", "how sums, products, powers and functions of an Interval are worked out").args(2, 2).run(Exact, arithmetic),
    f("IntervalUnion", "IntervalUnion[a, b] is what lies in one of the intervals or in both").run(Exact, |cx, a| {
        let mut all = vec![];
        for x in a {
            let Some(v) = of(cx, x)? else { return Ok(Out::Same) };
            all.extend(v);
        }
        Ok(Out::Done(joined(cx, all)?))
    }).examples(&[("IntervalUnion[Interval[{1,3}],Interval[{2,5}]]", "Interval[{1,5}]")]),
    f("IntervalIntersection", "IntervalIntersection[a, b] is what lies in both intervals").args(1, usize::MAX).run(Exact, |cx, a| {
        let mut left: Option<Vec<Span>> = None;
        for x in a {
            let Some(v) = of(cx, x)? else { return Ok(Out::Same) };
            left = Some(match left {
                None => v,
                Some(old) => {
                    let mut both = vec![];
                    for p in &old {
                        for q in &v {
                            let (lo, hi) = (end(cx, "Max", &[p.0.clone(), q.0.clone()])?, end(cx, "Min", &[p.1.clone(), q.1.clone()])?);
                            if at_most(cx, &lo, &hi)? {
                                both.push((lo, hi));
                            }
                        }
                    }
                    both
                }
            });
        }
        Ok(Out::Done(joined(cx, left.unwrap_or_default())?))
    }).examples(&[("IntervalIntersection[Interval[{1,3}],Interval[{2,5}]]", "Interval[{2,3}]")]),
    f("IntervalMemberQ", "IntervalMemberQ[interval, x]: does the number, or the whole interval x, lie in the interval?").args(2, 2).run(Exact, |cx, a| {
        let (Some(v), Some(x)) = (of(cx, &a[0])?, of(cx, &a[1])?) else { return Ok(Out::Same) };
        for p in &x {
            let mut inside = false;
            for q in &v {
                inside |= at_most(cx, &q.0, &p.0)? && at_most(cx, &p.1, &q.1)?;
            }
            if !inside {
                return Ok(Out::Done(Expr::bool(false)));
            }
        }
        Ok(Out::Done(Expr::bool(true)))
    }).examples(&[("IntervalMemberQ[Interval[{1,3}],2]", "True")]),
];
/// What the numbers of the machine are, and the arithmetic of intervals. Its definitions are kept with `Interval`, so that whoever adds numbers pays nothing for them.
/// Without a condition or a test, which would make the kernel look at every expression again and again: what an interval has
/// nothing to say to comes back from `arithmetic` as it was.
pub(super) const PRELUDE: &str = "$MachinePrecision=15.954589770191003;$MachineEpsilon=2.220446049250313*^-16;\
Interval/:(h:Plus|Times)[a___,b_Interval,c___]:=IntervalArithmetic[h,{a,b,c}];\
Interval/:Power[a_Interval,b_]:=IntervalArithmetic[Power,{a,b}];Interval/:Power[a_,b_Interval]:=IntervalArithmetic[Exp,{a,b}];\
Interval/:(h:Log|Abs|Sin|Cos|ArcTan|Sinh|Tanh)[a_Interval]:=IntervalArithmetic[h,{a}];\
Interval/:Min[a_Interval]:=First[First[a]];Interval/:Max[a_Interval]:=Last[Last[a]];\
Interval/:(h:Less|LessEqual|Greater|GreaterEqual)[a_Interval,b_]:=IntervalArithmetic[h,{a,b}];\
Interval/:(h:Less|LessEqual|Greater|GreaterEqual)[a_,b_Interval]:=IntervalArithmetic[h,{a,b}];";

fn at_most(cx: &mut Cx, a: &Expr, b: &Expr) -> R<bool> {
    let v = cx.value(&Expr::of(sym::LESS_EQUAL, vec![a.clone(), b.clone()]))?;
    if v.is(sym::TRUE) || v.is(sym::FALSE) { Ok(v.is(sym::TRUE)) } else { cx.refuse(Kind::Unsupported, format!("Which of {} and {} is greater could not be decided", a.text(60).0, b.text(60).0)) }
}
fn end(cx: &mut Cx, h: &str, v: &[Expr]) -> R<Expr> {
    cx.value(&Expr::call(h, v.to_vec()))
}
/// The pairs of an `Interval` with the lower end first, or `None` where an end is no real number.
fn spans(cx: &mut Cx, a: &[Expr]) -> R<Option<Vec<Span>>> {
    let mut out = vec![];
    for p in a {
        let (x, y) = match p.args_if(sym::LIST) { Some([x, y]) => (x, y), None => (p, p), _ => return Ok(None) };
        for x in [x, y] {
            let real = x.is(sym::INFINITY) || *x == cx.value(&Expr::fn2(sym::TIMES, (-1).into(), Expr::symbol(sym::INFINITY)))? || cx.value(&Expr::call("NumericQ", vec![x.clone()]))?.is(sym::TRUE);
            if !real {
                return Ok(None);
            }
        }
        out.push(if at_most(cx, x, y)? { (x.clone(), y.clone()) } else { (y.clone(), x.clone()) });
    }
    Ok(Some(out))
}
fn of(cx: &mut Cx, x: &Expr) -> R<Option<Vec<Span>>> {
    match x.args_of("Interval") { Some(v) => spans(cx, v), None => spans(cx, std::slice::from_ref(x)) }
}
/// In order, and those that touch as one.
fn joined(cx: &mut Cx, mut v: Vec<Span>) -> R<Expr> {
    let mut out: Vec<Span> = vec![];
    while !v.is_empty() {
        let mut k = 0;
        for j in 1..v.len() {
            if !at_most(cx, &v[k].0, &v[j].0)? {
                k = j;
            }
        }
        let (lo, hi) = v.swap_remove(k);
        match out.last_mut() {
            Some(l) if at_most(cx, &lo, &l.1)? => l.1 = end(cx, "Max", &[l.1.clone(), hi])?,
            _ => out.push((lo, hi)),
        }
    }
    Ok(Expr::call("Interval", out.into_iter().map(|(a, b)| Expr::list(vec![a, b])).collect()))
}
/// A decimal is the fraction it is stored as.
fn exact(e: &Expr) -> Expr {
    e.rebuild_with(&|t| t.as_real().and_then(Rat::from_f64).map(Expr::rat), &mut |t| t)
}
/// The machine number next to `e` that is not above it, or not below.
fn outward(cx: &mut Cx, e: &Expr, up: bool) -> R<Expr> {
    if !e.variables().is_empty() || e.contains(&Expr::symbol(sym::INFINITY)) {
        return Ok(e.clone());
    }
    let (r, near) = match e.as_rat() {
        Some(r) => (r, false),
        None => {
            let v = cx.value(&Expr::fn2(sym::N, e.clone(), 25.into()))?;
            let Some(r) = v.text(80).0.split('`').next().and_then(Rat::parse) else { return cx.refuse(Kind::Unsupported, "This end of the interval has no decimal value") };
            (r, true)
        }
    };
    let mut x = r.to_f64();
    let beyond = |x: f64| Rat::from_f64(x).is_some_and(|q| if up { q < r || near && q == r } else { q > r || near && q == r });
    if beyond(x) {
        x = if up { x.next_up() } else { x.next_down() };
    }
    Ok(Expr::real(x))
}
fn arithmetic(cx: &mut Cx, a: &[Expr]) -> Result<Out, Stop> {
    let (Some(op), Some(args)) = (a[0].as_sym().map(|s| s.name()), a[1].args_if(sym::LIST)) else { return Ok(Out::Same) };
    let inexact = args.iter().any(|x| x.flags() & flag::INEXACT != 0);
    let (mut parts, mut known, mut other) = (vec![], vec![], vec![]);
    for x in args {
        match of(cx, &exact(x))? {
            Some(v) => { parts.push(v); known.push(x.clone()) }
            None => other.push(x.clone()),
        }
    }
    if !other.is_empty() {
        // x + Interval[{1, 2}] stays, with the numbers in the interval
        if known.len() > 1 && matches!(op, "Plus" | "Times") {
            let sum = cx.value(&Expr::call(op, known))?;
            other.push(sum);
        } else if matches!(op, "Plus" | "Times") {
            other.extend(known);
        } else {
            other = args.to_vec();
        }
        return Ok(Out::Done(Expr::call(if op == "Exp" { "Power" } else { op }, other)));
    }
    if let ("Less" | "LessEqual" | "Greater" | "GreaterEqual", [x, y]) = (op, &parts[..]) {
        let (Some(x), Some(y)) = ((x.first().zip(x.last())), y.first().zip(y.last())) else { return Ok(Out::Same) };
        let ((x, y), equal) = (if op.starts_with("Less") { (x, y) } else { (y, x) }, op.ends_with("Equal"));
        // Every number of the one is below every number of the other, or none is
        let below = |cx: &mut Cx, a: &Expr, b: &Expr, equal: bool| if equal { at_most(cx, a, b) } else { at_most(cx, b, a).map(|r| !r) };
        let is = if below(cx, &x.1.1, &y.0.0, equal)? { Some(true) } else if !below(cx, &x.0.0, &y.1.1, equal)? { Some(false) } else { None };
        return Ok(Out::Done(is.map_or_else(|| Expr::call(op, args.to_vec()), Expr::bool)));
    }
    let mut out = vec![];
    if matches!(op, "Plus" | "Times") {
        let mut so_far = parts.remove(0);
        for p in parts {
            let mut next = vec![];
            for x in &so_far {
                for y in &p {
                    next.push(if op == "Plus" { (end(cx, "Plus", &[x.0.clone(), y.0.clone()])?, end(cx, "Plus", &[x.1.clone(), y.1.clone()])?) } else { product(cx, x, y)? });
                }
            }
            so_far = next;
        }
        out = so_far;
    } else {
        for s in &parts[0] {
            match (op, parts.get(1).map(|v| &v[..])) {
                ("Power", Some([(n, _)])) => power(cx, s, n, &mut out)?,
                ("Exp", Some(to)) => {
                    let grows = at_most(cx, &1.into(), &s.0)?;
                    if at_most(cx, &s.0, &0.into())? {
                        return cx.refuse(Kind::Undefined, "Only a positive number has all powers between two bounds");
                    }
                    for t in to {
                        let e = (end(cx, "Power", &[s.0.clone(), t.0.clone()])?, end(cx, "Power", &[s.0.clone(), t.1.clone()])?);
                        out.push(if grows { e } else { (e.1, e.0) });
                    }
                }
                ("Abs", _) => out.push(size(cx, s)?),
                ("Sin" | "Cos", _) => out.push(wave(cx, s, op)?),
                ("Log", _) if at_most(cx, &s.0, &0.into())? => return cx.refuse(Kind::Undefined, "The logarithm is real for positive numbers only, and this interval has others in it"),
                _ => out.push((end(cx, op, &[s.0.clone()])?, end(cx, op, &[s.1.clone()])?)),
            }
        }
    }
    if inexact {
        for s in &mut out {
            *s = (outward(cx, &s.0, false)?, outward(cx, &s.1, true)?);
        }
    }
    Ok(Out::Done(joined(cx, out)?))
}
fn product(cx: &mut Cx, x: &Span, y: &Span) -> R<Span> {
    let mut v = vec![];
    for a in [&x.0, &x.1] {
        for b in [&y.0, &y.1] {
            // 0 times a bound that does not exist is 0
            v.push(if a.is_int(0) || b.is_int(0) { 0.into() } else { end(cx, "Times", &[a.clone(), b.clone()])? });
        }
    }
    Ok((end(cx, "Min", &v)?, end(cx, "Max", &v)?))
}
fn size(cx: &mut Cx, s: &Span) -> R<Span> {
    let v = [end(cx, "Abs", &[s.0.clone()])?, end(cx, "Abs", &[s.1.clone()])?];
    let around = at_most(cx, &s.0, &0.into())? && at_most(cx, &0.into(), &s.1)?;
    Ok((if around { 0.into() } else { end(cx, "Min", &v)? }, end(cx, "Max", &v)?))
}
fn power(cx: &mut Cx, s: &Span, n: &Expr, out: &mut Vec<Span>) -> R<()> {
    let zero = Expr::from(0);
    let up = !at_most(cx, n, &zero)?;
    if n.is_int(0) {
        out.push((1.into(), 1.into()));
        return Ok(());
    }
    if !up {
        // 1/x, on both sides of 0 by itself
        let minus = cx.value(&Expr::fn2(sym::TIMES, (-1).into(), n.clone()))?;
        let mut v = vec![];
        power(cx, s, &minus, &mut v)?;
        let end_less = Expr::symbol(sym::INFINITY);
        let below = cx.value(&Expr::fn2(sym::TIMES, (-1).into(), end_less.clone()))?;
        for (a, b) in v {
            let one = |cx: &mut Cx, x: &Expr| end(cx, "Power", &[x.clone(), (-1).into()]);
            if !at_most(cx, &a, &zero)? || !at_most(cx, &zero, &b)? {
                out.push((one(cx, &b)?, one(cx, &a)?));
                continue;
            }
            if a.is_int(0) && b.is_int(0) {
                return cx.refuse(Kind::Undefined, "This would divide by 0");
            }
            if !a.is_int(0) {
                out.push((below.clone(), one(cx, &a)?));
            }
            if !b.is_int(0) {
                out.push((one(cx, &b)?, end_less.clone()));
            }
        }
        return Ok(());
    }
    let s = match n.as_int() {
        Some(k) if k.is_even() => size(cx, s)?,
        Some(_) => s.clone(),
        None if at_most(cx, &zero, &s.0)? => s.clone(),
        None => return cx.refuse(Kind::Undefined, "A root of a negative number is not real, and this interval has such numbers in it"),
    };
    out.push((end(cx, "Power", &[s.0, n.clone()])?, end(cx, "Power", &[s.1, n.clone()])?));
    Ok(())
}
/// Sine and cosine reach 1 and -1 where a multiple of Pi/2 lies between the ends.
fn wave(cx: &mut Cx, s: &Span, h: &str) -> R<Span> {
    let endless = |e: &Expr| e.contains(&Expr::symbol(sym::INFINITY));
    if endless(&s.0) || endless(&s.1) {
        return Ok(((-1).into(), 1.into()));
    }
    let mut v = vec![end(cx, h, &[s.0.clone()])?, end(cx, h, &[s.1.clone()])?];
    for (top, value) in [(if h == "Sin" { Expr::frac(1, 4) } else { 0.into() }, 1), (if h == "Sin" { Expr::frac(3, 4) } else { Expr::frac(1, 2) }, -1)] {
        // How many whole turns after `top` begin up to an end
        let mut turns = |x: &Expr| {
            let t = Expr::fn2(sym::PLUS, Expr::of(sym::TIMES, vec![Expr::frac(1, 2), Expr::fn2(sym::POWER, Expr::sym("Pi"), (-1).into()), x.clone()]), Expr::fn2(sym::TIMES, (-1).into(), top.clone()));
            Ok::<_, Stop>((cx.value(&Expr::call("Ceiling", vec![t.clone()]))?, cx.value(&Expr::call("Floor", vec![t]))?))
        };
        let (first, last) = (turns(&s.0)?.0, turns(&s.1)?.1);
        if at_most(cx, &first, &last)? {
            v.push(value.into());
        }
    }
    Ok((end(cx, "Min", &v)?, end(cx, "Max", &v)?))
}
