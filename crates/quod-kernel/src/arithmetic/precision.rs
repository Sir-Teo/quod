//! How exact a number is, and changing that: digits, rounding, fractions near a decimal, continued fractions.
use super::digits::{self, Constant};
use super::number::{log10, round_to, N};
use super::R;
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{flag, sym, Expr, Node};
use quod_num::{Int, Rat};

pub(super) const FUNCTIONS: &[Function] = &[
    f("Precision", "how many digits of a number are certain: Infinity for an exact one").args(1, 1).run(Exact, |_, a| Ok(Out::Done(match least(&a[0]) {
        None => Expr::symbol(sym::INFINITY),
        Some(None) => Expr::sym("MachinePrecision"),
        Some(Some(d)) => Expr::from(d as i64),
    }))).examples(&[("Precision[1/3]", "Infinity"), ("Precision[N[Pi,20]]", "20"), ("Precision[2.5]", "MachinePrecision")]),
    f("Accuracy", "how many digits after the point are certain: Infinity for an exact number").args(1, 1).run(Exact, |cx, a| {
        let mut worst: Option<f64> = None;
        a[0].visit(&mut |t| {
            let (r, d) = match t.node() {
                Node::Real(x) => (Rat::from_f64(*x).unwrap_or(Rat::zero()), DIGITS),
                Node::Dec(r, d) => (r.clone(), *d as f64),
                _ => return t.flags() & flag::INEXACT != 0,
            };
            // A machine 0 is certain up to the smallest machine number.
            let v = if r.is_zero() { 307.65 } else { d - log10(&r.abs()) };
            worst = Some(worst.map_or(v, |w| w.min(v)));
            false
        });
        cx.spend(a[0].size())?;
        Ok(Out::Done(match worst {
            None => Expr::symbol(sym::INFINITY),
            Some(v) => {
                cx.machine();
                Expr::real(v)
            }
        }))
    }).examples(&[("Accuracy[7]", "Infinity"), ("Round[Accuracy[N[100,20]]]", "18")]),
    f("SetPrecision", "SetPrecision[x, d] takes x as it is and gives it d digits; SetPrecision[x, Infinity] makes a fraction of it").args(2, 2).run(Exact, |cx, a| set(cx, a, false))
        .examples(&[("SetPrecision[0.25,Infinity]", "1/4"), ("Precision[SetPrecision[2,30]]", "30")]),
    f("SetAccuracy", "SetAccuracy[x, a] takes x as it is and gives it a digits after the point").args(2, 2).run(Exact, |cx, a| set(cx, a, true)).examples(&[("Precision[SetAccuracy[100,20]]", "22")]),
    f("$MachinePrecision", "how many digits a machine number has").args(0, 0),
    f("$MachineEpsilon", "the distance from 1 to the next machine number").args(0, 0),
    f("Chop", "Chop[e, d] puts 0 in place of inexact numbers smaller than d, or 10^-10").args(1, 2).run(Exact, |cx, a| {
        let d = match a.get(1).map(N::of) {
            None => Rat::new(1.into(), Int::from(10).pow(10)),
            Some(Some(N::Exact(r) | N::Dec(r, _))) => r,
            Some(Some(N::Real(x))) => Rat::from_f64(x).unwrap_or(Rat::zero()),
            Some(None) => return Ok(Out::Same),
        };
        if a[0].flags() & flag::INEXACT == 0 {
            return Ok(Out::Done(a[0].clone()));
        }
        cx.spend(4 * a[0].size())?;
        let mut small = false;
        let r = a[0].rebuild_with(&|t| (t.flags() & flag::INEXACT == 0).then(|| t.clone()), &mut |t| {
            let less = match t.node() {
                Node::Real(x) => Rat::from_f64(*x).is_some_and(|x| x.abs() < d),
                Node::Dec(r, _) => r.abs() < d,
                _ => false,
            };
            small |= less;
            if less { 0.into() } else { t }
        });
        // That it is 0 was decided here and not found out.
        cx.machine();
        Ok(if small { Out::Eval(r) } else { Out::Done(r) })
    }).examples(&[("Chop[{1.5,1.*10^-12}]", "{1.5,0}"), ("Chop[0.001,0.01]", "0")]),
    f("Rationalize", "Rationalize[x] is a fraction with a small denominator near the decimal x; Rationalize[x, d] the simplest one no farther away than d").args(1, 2).run(Exact, rationalize)
        .examples(&[("Rationalize[0.25]", "1/4"), ("Rationalize[Pi,1/100]", "22/7"), ("Rationalize[0.3+x]", "3/10+x")]),
    f("RealDigits", "RealDigits[x, b, n] gives the first n digits of x in base b, and how many of them stand before the point; repeating digits of a fraction are in a list of their own").attrs(LISTABLE).args(1, 4).run(Exact, real_digits)
        .examples(&[("RealDigits[19/7]", "{{2,{7,1,4,2,8,5}},1}"), ("RealDigits[Pi,10,5]", "{{3,1,4,1,5},1}"), ("RealDigits[1/4]", "{{2,5},0}")]),
    f("ContinuedFraction", "ContinuedFraction[x, n] gives the first n terms of the continued fraction of x; terms that repeat are in a list of their own").attrs(LISTABLE).args(1, 2).run(Exact, continued)
        .examples(&[("ContinuedFraction[45/16]", "{2,1,4,3}"), ("ContinuedFraction[Sqrt[7]]", "{2,{1,1,1,4}}"), ("ContinuedFraction[Pi,5]", "{3,7,15,1,292}")]),
    f("FromContinuedFraction", "FromContinuedFraction[{a, b, c}] is a + 1/(b + 1/c)").args(1, 1).run(Exact, from_continued)
        .examples(&[("FromContinuedFraction[{2,1,4,3}]", "45/16"), ("FromContinuedFraction[{1,{2}}]", "Sqrt[2]")]),
    f("Convergents", "Convergents[x, n] lists the first n fractions of the continued fraction of x, each nearer than the last").args(1, 2).run(Exact, |cx, a| {
        if !a[0].is_list() {
            return Ok(match continued(cx, a)? {
                Out::Done(v) if v.args().last().is_none_or(|l| !l.is_list()) => Out::Eval(Expr::call("Convergents", vec![v])),
                Out::Done(_) => return cx.refuse(Kind::Input, "This continued fraction never ends. Say how many fractions there are to be, as in Convergents[Sqrt[2], 5]"),
                o => o,
            });
        }
        let v: Option<Vec<Int>> = (0..a[0].len()).map(|k| a[0].at(k)?.as_int().cloned()).collect();
        let Some(v) = v else {
            let part = |k: usize| Expr::call("FromContinuedFraction", vec![Expr::list((0..=k).map(|j| a[0].at(j).unwrap()).collect())]);
            if (0..a[0].len()).any(|k| a[0].at(k).unwrap().is_list()) {
                return cx.refuse(Kind::Input, "This continued fraction never ends");
            }
            cx.spend((a[0].len() * a[0].len()) as u64)?;
            return Ok(Out::Eval(Expr::list((0..a[0].len()).map(part).collect())));
        };
        // Numerators and denominators follow the same rule: the last times the term, and the one before.
        let (mut p, mut q) = ((Int::from(0), Int::from(1)), (Int::from(1), Int::from(0)));
        let mut out = vec![];
        for t in v {
            cx.spend(8 + p.1.bits() as u64 / 32)?;
            p = (p.1.clone(), &(&t * &p.1) + &p.0);
            q = (q.1.clone(), &(&t * &q.1) + &q.0);
            if q.1.is_zero() {
                return cx.refuse(Kind::Undefined, "One of these fractions has the denominator 0");
            }
            // p q' - p' q is 1 or -1 all along, so the two have no common divisor
            out.push(Expr::rat(Rat::coprime(p.1.clone(), q.1.clone())));
        }
        Ok(Out::Done(Expr::list(out)))
    }).examples(&[("Convergents[{2,1,4,3}]", "{2,3,14/5,45/16}"), ("Convergents[Pi,4]", "{3,22/7,333/106,355/113}")]),
];
/// Digits of a machine number, as `Accuracy` counts them.
const DIGITS: f64 = 15.954589770191003;

/// The precision of the least exact number in `e`: `None` if all are exact, `Some(None)` for machine numbers.
fn least(e: &Expr) -> Option<Option<u32>> {
    let mut r: Option<Option<u32>> = None;
    e.visit(&mut |t| {
        match t.node() {
            Node::Real(_) => r = Some(None),
            Node::Dec(_, d) => r = Some(match r {
                None => Some(*d),
                Some(o) => o.map(|o| o.min(*d)),
            }),
            _ if t.as_packed().is_some() => r = r.or(Some(None)),
            _ => {}
        }
        t.flags() & flag::INEXACT != 0
    });
    r
}
fn set(cx: &mut Cx, a: &[Expr], after: bool) -> R {
    let (e, d) = (&a[0], &a[1]);
    if d.is_sym("MachinePrecision") {
        return Ok(Out::Eval(Expr::fn1(sym::N, e.clone())));
    }
    let most = quod_expr::MOST_DIGITS as i64;
    let d = match d.as_i64().or_else(|| d.as_real().map(|x| x.round() as i64)) {
        Some(d) if after || (1..=most).contains(&d) => Some(d),
        None if d.is(sym::INFINITY) => None,
        None if d.bloom() != 0 => return Ok(Out::Same),
        _ => return cx.refuse(Kind::Input, format!("{} is no number of digits", d.text(60).0)),
    };
    cx.spend(4 * e.size())?;
    let digits = |r: &Rat| {
        let d = d?;
        Some(if after && !r.is_zero() { d + log10(&r.abs()).floor() as i64 } else { d })
    };
    let give = |r: &Rat| match digits(r) {
        None => Some(Expr::rat(r.clone())),
        Some(_) if r.is_zero() => Some(0.into()),
        Some(d) => (1..=most).contains(&d).then(|| Expr::dec(r.clone(), d as u32)),
    };
    let mut bad = None;
    let mut padded = false;
    let r = e.rebuild_with(&|_| None, &mut |t| {
        let r = match t.node() {
            Node::Real(x) => Rat::from_f64(*x),
            Node::Dec(r, k) => {
                padded |= digits(r).is_none_or(|d| d > *k as i64);
                Some(r.clone())
            }
            Node::Int(_) | Node::Rat(_) if d.is_some() => t.as_rat(),
            _ => return t,
        };
        match r.as_ref().and_then(give) {
            Some(e) => e,
            None => {
                bad = Some(t.clone());
                t
            }
        }
    });
    if let Some(b) = bad {
        return cx.refuse(Kind::Undefined, format!("{} cannot be given this many digits", b.text(60).0));
    }
    if e.flags() & flag::INEXACT != 0 {
        // The digits beyond those that were known are taken for certain because somebody asked for it.
        cx.rests_on(if padded { Unchecked } else { Machine });
    }
    // Exponents and the numbers in exact formulas: `N` knows which of them to leave alone.
    if e.flags() & flag::INEXACT == 0 && !e.is_number() {
        return Ok(match d {
            Some(d) if !after => Out::Eval(Expr::fn2(sym::N, e.clone(), d.into())),
            None => Out::Done(e.clone()),
            // How many digits stand before the point has to be known first.
            Some(d) => match bounds(cx, e, 20)? {
                Some((lo, hi)) if lo == hi || log10(&lo.abs()).floor() == log10(&hi.abs()).floor() => Out::Eval(Expr::fn2(sym::N, e.clone(), (d + log10(&lo.abs()).floor() as i64).into())),
                _ => Out::Same,
            },
        });
    }
    Ok(Out::Eval(r))
}

/// Bounds of the number that `e` stands for, about `d` digits apart; both are the same for a number written out.
fn bounds(cx: &mut Cx, e: &Expr, d: usize) -> Result<Option<(Rat, Rat)>, Stop> {
    if let Some(n) = N::of(e) {
        return Ok(match n {
            N::Exact(r) => Some((r.clone(), r)),
            N::Real(x) => {
                cx.machine();
                Rat::from_f64(x).map(|r| {
                    let h = &r.abs() * &Rat::new(1.into(), Int::from(1).shl(53));
                    (&r - &h, &r + &h)
                })
            }
            N::Dec(r, k) => {
                let h = &r.abs() / &Rat::from(Int::from(10).pow(k as u64));
                Some((&r - &h, &r + &h))
            }
        });
    }
    if !digits::is_constant(cx, e) {
        return Ok(None);
    }
    let Some(c) = Constant::new(cx, e) else { return Ok(None) };
    let bits = 40 + d * 10 / 3;
    cx.spend(bits as u64 * 40)?;
    let z = c.enclose(bits);
    cx.spend(0)?;
    Ok(z.filter(|z| z.is_real()).and_then(|z| z.re.bounds()))
}
/// The fraction with the smallest denominator from `lo` to `hi`.
fn simplest(cx: &Cx, lo: &Rat, hi: &Rat) -> Result<Rat, Stop> {
    if hi.is_neg() {
        return Ok(-simplest_up(cx, &-hi, &-lo)?);
    }
    if lo.is_neg() || lo.is_zero() { Ok(Rat::zero()) } else { simplest_up(cx, lo, hi) }
}
fn simplest_up(cx: &Cx, lo: &Rat, hi: &Rat) -> Result<Rat, Stop> {
    // Along the continued fraction, as long as both have the same terms.
    let (mut lo, mut hi, mut terms) = (lo.clone(), hi.clone(), vec![]);
    loop {
        cx.spend(8 + lo.den().bits() as u64 / 16)?;
        let f = lo.floor();
        if lo.is_int() {
            terms.push(f);
            break;
        }
        if Rat::from(f.clone()) < Rat::from(hi.floor()) {
            terms.push(f + Int::ONE);
            break;
        }
        let g = Rat::from(f.clone());
        terms.push(f);
        (lo, hi) = ((&hi - &g).recip(), (&lo - &g).recip());
    }
    Ok(terms.into_iter().rev().fold(None, |r: Option<Rat>, t| Some(match r {
        None => t.into(),
        Some(r) => Rat::from(t) + r.recip(),
    })).unwrap())
}
fn rationalize(cx: &mut Cx, a: &[Expr]) -> R {
    let within = match a.get(1) {
        None => None,
        Some(d) => match N::of(d) {
            Some(N::Exact(r) | N::Dec(r, _)) if !r.is_neg() => Some(r),
            Some(N::Real(x)) if x >= 0.0 => Rat::from_f64(x),
            _ if d.bloom() != 0 => return Ok(Out::Same),
            _ => return cx.refuse(Kind::Input, format!("{} is no distance", d.text(60).0)),
        },
    };
    // A number as a whole, if it is one.
    if let Some(d) = within.as_ref().filter(|d| !d.is_zero()) {
        let digits = (12.0 - log10(d)).max(12.0) as usize;
        if let Some((lo, hi)) = bounds(cx, &a[0], digits)? {
            let (lo, hi) = match N::of(&a[0]) {
                // The number as it is written, and not all that it may stand for.
                Some(N::Real(x)) => {
                    let r = Rat::from_f64(x).unwrap();
                    (&r - d, &r + d)
                }
                Some(N::Dec(r, _)) => (&r - d, &r + d),
                _ => (&hi - d, &lo + d),
            };
            return Ok(if lo > hi { Out::Same } else { Out::Done(Expr::rat(simplest(cx, &lo, &hi)?)) });
        }
    }
    if a[0].flags() & flag::INEXACT == 0 && within.is_none() {
        return Ok(Out::Done(a[0].clone()));
    }
    cx.spend(16 * a[0].size())?;
    cx.machine();
    let mut stop = None;
    let r = a[0].rebuild_with(&|t| (t.flags() & flag::INEXACT == 0).then(|| t.clone()), &mut |t| {
        let x = match t.node() {
            Node::Real(x) => Rat::from_f64(*x),
            Node::Dec(r, _) => Some(r.clone()),
            _ => None,
        };
        let Some(x) = x else { return t };
        match &within {
            Some(d) => simplest(cx, &(&x - d), &(&x + d)).map_or_else(|s| { stop = Some(s); t }, Expr::rat),
            None => near(&x).map_or(t, Expr::rat),
        }
    });
    if let Some(s) = stop {
        return Err(s);
    }
    Ok(Out::Eval(r))
}
/// A fraction p/q that is nearer than 10^-4/q^2, which happens by chance only once in some thousand decimals.
fn near(x: &Rat) -> Option<Rat> {
    let (mut p, mut q) = ((Int::from(0), Int::from(1)), (Int::from(1), Int::from(0)));
    let mut rest = x.clone();
    for _ in 0..64 {
        let t = rest.floor();
        p = (p.1.clone(), &(&t * &p.1) + &p.0);
        q = (q.1.clone(), &(&t * &q.1) + &q.0);
        let c = Rat::new(p.1.clone(), q.1.clone());
        let far = &(x - &c).abs() * &Rat::from(&(&q.1 * &q.1) * &Int::from(10_000));
        if far < Rat::one() {
            // A long denominator is what any decimal has.
            return (q.1.bits() < 40).then_some(c);
        }
        rest = (&rest - &Rat::from(t)).recip();
    }
    None
}

fn real_digits(cx: &mut Cx, a: &[Expr]) -> R {
    let base = match a.get(1) {
        None => 10,
        Some(b) => match b.as_i64() {
            Some(b) if (2..=1 << 31).contains(&b) => b,
            Some(b) => return cx.refuse(Kind::Input, format!("{b} is no base for digits")),
            None => return Ok(Out::Same),
        },
    };
    let len = match a.get(2) {
        None => None,
        Some(n) if n.is_sym("Automatic") => None,
        Some(n) => match n.as_i64() {
            Some(n) if n >= 0 => Some(n as usize),
            Some(_) => return cx.refuse(Kind::Input, "A number of digits is not negative"),
            None => return Ok(Out::Same),
        },
    };
    if a.len() == 4 {
        return cx.refuse(Kind::Unsupported, "RealDigits begins with the first digit that is not 0 here");
    }
    let b = Int::from(base);
    let list = |d: Vec<Int>, more: Option<Vec<Int>>, e: i64| {
        let mut v: Vec<Expr> = d.into_iter().map(Expr::int).collect();
        v.extend(more.map(|m| Expr::list(m.into_iter().map(Expr::int).collect())));
        Out::Done(Expr::list(vec![Expr::list(v), e.into()]))
    };
    // The digits of n/d from the first that is not 0.
    let start = |r: &Rat| {
        let mut e = (log10(r) / (base as f64).log10()).floor() as i64 + 1;
        let power = |e: i64| if e >= 0 { Rat::from(b.pow(e as u64)) } else { Rat::from(b.pow(-e as u64)).recip() };
        while *r >= power(e) {
            e += 1;
        }
        while *r < power(e - 1) {
            e -= 1;
        }
        // Between 1/b and 1.
        (r / &power(e), e)
    };
    let first = |cx: &Cx, r: &Rat, n: usize| -> Result<(Vec<Int>, i64), Stop> {
        let (x, e) = start(r);
        let _room = cx.reserve(16 * n as u64)?;
        cx.spend((n as u64 / 16 + 1) * (n as u64 / 16 + 8))?;
        let k = cx.afford(b.try_pow(n as u64))?;
        let all = (&x * &Rat::from(k)).floor();
        let mut d = crate::data::digits_of(cx, &all, &b)?;
        let lead = n - d.len().min(n);
        d = std::iter::repeat_n(Int::from(0), lead).chain(d).collect();
        Ok((d, e))
    };
    let x = &a[0];
    if let Some(r) = x.as_rat().filter(|_| matches!(x.node(), Node::Int(_) | Node::Rat(_))) {
        let r = r.abs();
        if r.is_zero() {
            return Ok(list(vec![0.into(); len.unwrap_or(1)], None, if len.is_some() { 0 } else { 1 }));
        }
        if let Some(n) = len {
            let (d, e) = first(cx, &r, n)?;
            return Ok(list(d, None, e));
        }
        // Long division until a remainder comes again.
        let (y, e) = start(&r);
        let (den, mut rest) = (y.den().clone(), y.num().clone());
        let (mut d, mut seen) = (vec![], std::collections::HashMap::new());
        while !rest.is_zero() {
            cx.spend(16 + den.bits() as u64 / 8)?;
            if let Some(k) = seen.insert(rest.clone(), d.len()) {
                let more = d.split_off(k);
                return Ok(list(d, Some(more), e));
            }
            let (q, m) = (&rest * &b).divrem(&den);
            d.push(q);
            rest = m;
        }
        return Ok(list(d, None, e));
    }
    if let Some(n) = N::of(x) {
        let (r, known) = match n {
            N::Real(v) => {
                cx.machine();
                (Rat::from_f64(v), if base == 10 { 16 } else { (53.0 / (base as f64).log2()).ceil() as usize })
            }
            N::Dec(r, d) => (Some(r), (d as f64 / (base as f64).log10()).floor() as usize),
            N::Exact(_) => unreachable!("above"),
        };
        let Some(r) = r.map(|r| r.abs()) else { return cx.refuse(Kind::Input, "This is no number with digits") };
        let n = len.unwrap_or(known);
        if r.is_zero() {
            return Ok(list(vec![0.into(); n], None, 0));
        }
        let r = if base == 10 { round_to(&r, known.max(1) as u32) } else { r };
        let (mut d, e) = first(cx, &r, n.min(known))?;
        if n > known {
            // Nobody knows these.
            let mut v: Vec<Expr> = d.drain(..).map(Expr::int).collect();
            v.resize(n, Expr::symbol(sym::INDETERMINATE));
            return Ok(Out::Done(Expr::list(vec![Expr::list(v), e.into()])));
        }
        return Ok(list(d, None, e));
    }
    if x.bloom() != 0 || x.as_str().is_some() {
        return Ok(Out::Same);
    }
    let Some(n) = len else { return cx.refuse(Kind::Input, format!("Say how many digits of {} there are to be, as in RealDigits[Pi, 10, 20]", x.text(60).0)) };
    let mut want = (n as f64 * (base as f64).log10()) as usize + 10;
    for _ in 0..4 {
        let Some((lo, hi)) = bounds(cx, x, want)? else { return cx.refuse(Kind::Unsupported, format!("{} is not known to be a real number", x.text(60).0)) };
        let (lo, hi) = if hi.is_neg() { (-hi, -lo) } else { (lo, hi) };
        if !lo.is_neg() && !lo.is_zero() {
            let (p, q) = (first(cx, &lo, n)?, first(cx, &hi, n)?);
            if p == q {
                return Ok(list(p.0, None, p.1));
            }
        }
        want = want * 2 + 20;
    }
    cx.refuse(Kind::Budget, format!("The digits of {} could not be made certain", x.text(60).0))
}

/// `x` as (p + s Sqrt[d]) / q with whole numbers.
fn quadratic(x: &Expr) -> Option<(Int, i64, Int, Int)> {
    let root = |e: &Expr| -> Option<(Rat, Rat)> {
        let (c, r) = match e.args_if(sym::TIMES) {
            Some([c, r]) => (c.as_rat()?, r),
            _ => (Rat::one(), e),
        };
        let [b, h] = r.args_if(sym::POWER)? else { return None };
        match h.as_rat()? {
            h if h == Rat::frac(1, 2) => Some((c, b.as_rat()?)),
            h if h == Rat::frac(-1, 2) => Some((c, b.as_rat()?.recip())),
            _ => None,
        }
    };
    let (a, (c, d)) = match x.args_if(sym::PLUS) {
        Some([a, r]) => (a.as_rat()?, root(r)?),
        _ => (Rat::zero(), root(x)?),
    };
    if d.is_neg() {
        return None;
    }
    // c Sqrt[d] = s Sqrt[c^2 d], over a common denominator q.
    let s = if c.is_neg() { -1 } else { 1 };
    let e = &(&c * &c) * &d;
    let q = a.den().lcm(e.den());
    let (a, e) = (&a * &Rat::from(q.clone()), &e * &Rat::from(&q * &q));
    Some((a.num().clone(), s, e.num().clone(), q))
}
fn continued(cx: &mut Cx, a: &[Expr]) -> R {
    let most = match a.get(1) {
        None => None,
        Some(n) => match n.as_i64() {
            Some(n) if n > 0 => Some(n as usize),
            Some(_) => return cx.refuse(Kind::Input, "A continued fraction has at least one term"),
            None => return Ok(Out::Same),
        },
    };
    let x = &if a[0].bloom() == 0 { super::poly::expand(cx, &a[0])? } else { a[0].clone() };
    let done = |v: Vec<Int>| Ok(Out::Done(Expr::list(v.into_iter().map(Expr::int).collect())));
    if let Some(r) = x.as_rat().filter(|_| matches!(x.node(), Node::Int(_) | Node::Rat(_))) {
        let (mut v, mut n, mut d) = (vec![], r.num().clone(), r.den().clone());
        while !d.is_zero() && most.is_none_or(|m| v.len() < m) {
            cx.spend(8 + d.bits() as u64 / 16)?;
            let (q, m) = n.div_floor(&d);
            v.push(q);
            (n, d) = (d, m);
        }
        return done(v);
    }
    if let Some((mut p, s, d, mut q)) = quadratic(x) {
        // The method of Lagrange, for (p + Sqrt[d])/q where q divides d - p^2.
        if s < 0 {
            (p, q) = (-p, -q);
        }
        let mut d = d;
        if !(&(&d - &(&p * &p)) % &q).is_zero() {
            let k = q.abs();
            (p, d, q) = (&p * &k, &d * &(&k * &k), &q * &k);
        }
        let root = d.root(2);
        let (mut v, mut seen) = (vec![], std::collections::HashMap::new());
        loop {
            cx.spend(32 + d.bits() as u64)?;
            if most.is_some_and(|m| v.len() == m) {
                return done(v);
            }
            if most.is_none() {
                if let Some(k) = seen.insert((p.clone(), q.clone()), v.len()) {
                    let again = v.split_off(k);
                    let mut v: Vec<Expr> = v.into_iter().map(Expr::int).collect();
                    v.push(Expr::list(again.into_iter().map(Expr::int).collect()));
                    return Ok(Out::Done(Expr::list(v)));
                }
            }
            // The root lies strictly between `root` and the number after it.
            let t = if q.is_neg() { (&(&p + &root) + &Int::ONE).div_floor(&q).0 } else { (&p + &root).div_floor(&q).0 };
            p = &(&t * &q) - &p;
            q = &(&d - &(&p * &p)) / &q;
            v.push(t);
        }
    }
    let written = N::of(x).is_some();
    if !written && most.is_none() {
        if x.bloom() != 0 {
            return Ok(Out::Same);
        }
        return cx.refuse(Kind::Input, format!("Say how many terms for {} there are to be, as in ContinuedFraction[Pi, 10]", x.text(60).0));
    }
    let mut want = most.unwrap_or(0) + 20;
    for _ in 0..6 {
        let Some((lo, hi)) = bounds(cx, x, want)? else {
            return if x.bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Unsupported, format!("{} is not known to be a real number", x.text(60).0)) };
        };
        // The terms that both ends have in common belong to every number between them.
        let (mut u, mut w, mut v) = ((lo.num().clone(), lo.den().clone()), (hi.num().clone(), hi.den().clone()), vec![]);
        while !u.1.is_zero() && !w.1.is_zero() && most.is_none_or(|m| v.len() < m) {
            cx.spend(16 + u.1.bits() as u64 / 8)?;
            let (p, q) = (u.0.div_floor(&u.1), w.0.div_floor(&w.1));
            if p.0 != q.0 {
                break;
            }
            v.push(p.0);
            (u, w) = ((u.1, p.1), (w.1, q.1));
        }
        if written || most.is_some_and(|m| v.len() == m) {
            return done(v);
        }
        want = want * 2;
    }
    cx.refuse(Kind::Budget, format!("The terms for {} could not be made certain", x.text(60).0))
}
fn from_continued(cx: &mut Cx, a: &[Expr]) -> R {
    let l = &a[0];
    if !l.is_list() {
        return if cx.is_open(l) { Ok(Out::Same) } else { cx.refuse(Kind::Input, "FromContinuedFraction needs a list of terms") };
    }
    let mut v: Vec<Expr> = (0..l.len()).map(|k| l.at(k).unwrap()).collect();
    cx.spend(16 * v.len() as u64)?;
    if v.is_empty() {
        return Ok(Out::Done(Expr::symbol(sym::INFINITY)));
    }
    let up = |t: &Expr, r: Expr| Expr::fn2(sym::PLUS, t.clone(), Expr::fn2(sym::POWER, r, (-1).into()));
    if v.last().is_some_and(|x| x.is_list()) {
        // y = (p y + r)/(q y + s), where the matrix is the product of those of the terms that repeat.
        let again = v.pop().unwrap();
        let terms: Option<Vec<Int>> = (0..again.len()).map(|k| again.at(k)?.as_int().filter(|n| !n.is_neg() && !n.is_zero()).cloned()).collect();
        let Some(terms) = terms.filter(|t| !t.is_empty()) else { return cx.refuse(Kind::Input, "The terms that repeat have to be positive whole numbers") };
        let (mut p, mut r, mut q, mut s) = (Int::ONE, Int::ZERO, Int::ZERO, Int::ONE);
        for t in &terms {
            cx.spend(16 + p.bits() as u64 / 16)?;
            (p, r) = (&(&p * t) + &r, p);
            (q, s) = (&(&q * t) + &s, q);
        }
        let b = &p - &s;
        let disc = &(&b * &b) + &(&(&q * &r) * &Int::from(4));
        let y = Expr::fn2(sym::TIMES, Expr::rat(Rat::new(1.into(), &q * &Int::from(2))), Expr::fn2(sym::PLUS, Expr::int(b), Expr::fn1(sym::SQRT, Expr::int(disc))));
        let mut y = cx.value(&Expr::fn1(sym::EXPAND, y))?;
        for t in v.iter().rev() {
            // With the root in the numerator at every step.
            y = match quadratic(&y) {
                Some((a, s, d, k)) => {
                    let n = &(&a * &a) - &d;
                    let (c, m) = (Rat::new(&k * &a, n.clone()), Rat::new(&(-&k) * &Int::from(s), n));
                    cx.value(&Expr::of(sym::PLUS, vec![t.clone(), Expr::rat(c), Expr::fn2(sym::TIMES, Expr::rat(m), Expr::fn1(sym::SQRT, Expr::int(d)))]))?
                }
                None => cx.value(&up(t, y))?,
            };
        }
        return Ok(Out::Done(y));
    }
    if let Some(t) = v.iter().map(|x| x.as_rat()).collect::<Option<Vec<Rat>>>() {
        // r = p/q, brought to lowest terms only once.
        let (mut p, mut q) = (Int::ONE, Int::ZERO);
        for t in t.iter().rev() {
            cx.spend(16 + (p.bits() as u64 / 64) * (1 + t.num().bits() as u64 / 64))?;
            // 1/0 is infinite, and 1 over that is 0.
            if p.is_zero() {
                return cx.refuse(Kind::Undefined, "This continued fraction divides by 0");
            }
            (p, q) = (&(t.num() * &p) + &(t.den() * &q), t.den() * &p);
        }
        cx.spend((p.bits() as u64 / 64).pow(2))?;
        return Ok(Out::Done(Expr::rat(Rat::new(p, q))));
    }
    let last = v.pop().unwrap();
    Ok(Out::Eval(v.iter().rev().fold(last, |r, t| up(t, r))))
}
