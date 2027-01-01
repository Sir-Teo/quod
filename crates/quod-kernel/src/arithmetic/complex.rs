//! Real and imaginary parts, absolute values, angles.
use super::arith::{plus, power, split, times};
use super::digits::{self, Constant};
use super::elementary::call;
use super::number::{C, N};
use crate::registry::Out;
use crate::{Cx, Kind, Stop};
use quod_code::Elementary;
use quod_expr::{flag, sym, Expr};
use quod_num::{ComplexBall, Rat, RealBall};

type R = Result<Out, Stop>;
type Pair = (Expr, Expr);

fn sign_ball(x: &RealBall) -> RealBall {
    x.sign().map_or_else(|| &RealBall::zero().plus_error(quod_num::Mag::pow2(0)) * &RealBall::one(), |s| RealBall::from(s as i64))
}
fn step_ball(x: &RealBall) -> RealBall {
    let half = RealBall::from(1).mul_2k(-1);
    x.sign().map_or_else(|| half.plus_error(quod_num::Mag::pow2(-1)), |s| RealBall::from((s >= 0) as i64))
}
fn arg_ball(z: &ComplexBall) -> RealBall {
    if z.contains_zero() { RealBall::unknown() } else { RealBall::atan2(&z.im, &z.re) }
}
pub(super) static ABS: Elementary = Elementary::new("Abs", f64::abs).iv(|x| x.abs()).ball(|x| x.abs()).complex_ball(|z| z.abs().into()).slope("Sign[x]", super::numeric);
pub(super) static SIGN: Elementary = Elementary::new("Sign", |x| if x == 0.0 { 0.0 } else { x.signum() }).iv(|x| x.sign()).ball(sign_ball).complex_ball(|z| if z.is_real() { sign_ball(&z.re).into() } else { z / &z.abs().into() });
pub(super) static UNIT_STEP: Elementary = Elementary::new("UnitStep", |x| if x >= 0.0 { 1.0 } else { x.min(0.0) * 0.0 }).ball(step_ball);
pub(super) static RE: Elementary = Elementary::new("Re", |x| x).iv(|x| x).ball(|x| x.clone()).complex_ball(|z| z.re.clone().into()).slope("1", super::numeric);
pub(super) static IM: Elementary = Elementary::new("Im", |_| 0.0).iv(|_| 0.0.into()).ball(|_| RealBall::zero()).complex_ball(|z| z.im.clone().into()).slope("0", super::numeric);
pub(super) static CONJUGATE: Elementary = Elementary::new("Conjugate", |x| x).iv(|x| x).ball(|x| x.clone()).complex_ball(|z| z.conj()).slope("1", super::numeric);
pub(super) static ARG: Elementary = Elementary::new("Arg", |x| if x > 0.0 { 0.0 } else if x < 0.0 { std::f64::consts::PI } else { f64::NAN }).ball(|x| arg_ball(&x.clone().into())).complex_ball(|z| arg_ball(z).into());

pub(super) fn unit_step(cx: &mut Cx, a: &[Expr]) -> R {
    if a.len() > 1 {
        return Ok(Out::Eval(Expr::of(sym::TIMES, a.iter().map(|x| Expr::call("UnitStep", vec![x.clone()])).collect())));
    }
    let on = Expr::fn2(sym::GREATER_EQUAL, a[0].clone(), zero());
    Ok(cx.decide(&on).map_or(Out::Same, |on| Out::Done((on as i64).into())))
}
/// `Sin[x]/x`, and 1 at 0, so that everything that knows pieces works with it.
pub(super) fn sinc(cx: &mut Cx, a: &[Expr]) -> R {
    let x = &a[0];
    let share = Expr::fn2(sym::TIMES, Expr::call("Sin", vec![x.clone()]), Expr::fn2(sym::POWER, x.clone(), Expr::from(-1)));
    let off = Expr::fn2(sym::UNEQUAL, x.clone(), zero());
    Ok(match cx.decide(&off) {
        Some(true) => Out::Eval(share),
        Some(false) => Out::Done(if x.flags() & flag::INEXACT == 0 { 1.into() } else { Expr::real(1.0) }),
        None => Out::Eval(Expr::call("Piecewise", vec![Expr::list(vec![Expr::list(vec![share, off])]), 1.into()])),
    })
}
fn zero() -> Expr {
    Expr::from(0)
}
fn negative(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    times(cx, &[Expr::from(-1), e.clone()])
}
fn raise(cx: &mut Cx, b: &Expr, x: &Expr) -> Result<Expr, Stop> {
    Ok(power(cx, b, x)?.unwrap_or_else(|| Expr::fn2(sym::POWER, b.clone(), x.clone())))
}
fn is_real(cx: &mut Cx, e: &Expr) -> bool {
    cx.decide(&Expr::fn2(sym::ELEMENT, e.clone(), Expr::symbol(sym::REALS))) == Some(true)
}
fn product(cx: &mut Cx, (a, b): &Pair, (c, d): &Pair) -> Result<Pair, Stop> {
    let mut sum = |x: [&Expr; 2], y: [&Expr; 2], minus: i64| {
        let p = times(cx, &x.map(|e| e.clone()))?;
        let q = times(cx, &[Expr::from(minus), y[0].clone(), y[1].clone()])?;
        plus(cx, &[p, q])
    };
    Ok((sum([a, c], [b, d], -1)?, sum([a, d], [b, c], 1)?))
}
/// Real and imaginary part, as formulas that are real. `None` where they are not found; nothing is guessed.
pub(crate) fn parts(cx: &mut Cx, e: &Expr) -> Result<Option<Pair>, Stop> {
    cx.spend(4)?;
    if e.depth() > 200 || e.flags() & (flag::INFINITE | flag::OBJ) != 0 {
        return Ok(None);
    }
    if let Some(c) = C::of(e) {
        return Ok(Some((c.re.expr(), c.im.expr())));
    }
    if is_real(cx, e) {
        return Ok(Some((e.clone(), zero())));
    }
    let a = e.args();
    let Some(h) = e.head_sym() else { return Ok(None) };
    match (h, a) {
        (sym::PLUS, _) => {
            let (mut re, mut im) = (vec![], vec![]);
            for t in a {
                let Some((x, y)) = parts(cx, t)? else { return Ok(None) };
                re.push(x);
                im.push(y);
            }
            return Ok(Some((plus(cx, &re)?, plus(cx, &im)?)));
        }
        (sym::TIMES, _) => {
            let mut p = (Expr::from(1), zero());
            for t in a {
                let Some(q) = parts(cx, t)? else { return Ok(None) };
                p = product(cx, &p, &q)?;
            }
            return Ok(Some(p));
        }
        (sym::POWER, [b, x]) => {
            if b.is(sym::E) {
                let Some((u, v)) = parts(cx, x)? else { return Ok(None) };
                let m = raise(cx, b, &u)?;
                let (c, s) = turn(cx, &v)?;
                return Ok(Some((times(cx, &[m.clone(), c])?, times(cx, &[m, s])?)));
            }
            if let Some(n) = x.as_i64().filter(|n| n.unsigned_abs() <= 64) {
                let Some((u, v)) = parts(cx, b)? else { return Ok(None) };
                let (mut p, mut q) = ((Expr::from(1), zero()), (u, v));
                let mut k = n.unsigned_abs();
                while k > 0 {
                    if k & 1 == 1 {
                        p = product(cx, &p, &q)?;
                    }
                    k >>= 1;
                    if k > 0 {
                        q = product(cx, &q.clone(), &q)?;
                    }
                }
                if n < 0 {
                    let (u, v) = (raise(cx, &p.0, &2.into())?, raise(cx, &p.1, &2.into())?);
                    let m = plus(cx, &[u, v])?;
                    let m = raise(cx, &m, &Expr::from(-1))?;
                    p = (times(cx, &[p.0, m.clone()])?, times(cx, &[Expr::from(-1), p.1, m])?);
                }
                return Ok(Some(p));
            }
            // |b|^r (cos(r arg b) + I sin(r arg b))
            if !is_real(cx, x) || b.is_int(0) {
                return Ok(None);
            }
            let (Some(m), Some(t)) = (modulus(cx, b)?, angle(cx, b)?) else { return Ok(None) };
            let m = raise(cx, &m, x)?;
            let t = times(cx, &[x.clone(), t])?;
            let (c, s) = turn(cx, &t)?;
            return Ok(Some((times(cx, &[m.clone(), c])?, times(cx, &[m, s])?)));
        }
        (sym::LOG, [z]) => {
            let (Some(m), Some(t)) = (modulus(cx, z)?, angle(cx, z)?) else { return Ok(None) };
            return Ok(Some((cx.value(&Expr::fn1(sym::LOG, m))?, t)));
        }
        (sym::ABS, [_]) => return Ok(Some((e.clone(), zero()))),
        _ => {}
    }
    let [z] = a else { return Ok(None) };
    match h.name() {
        "Re" | "Im" | "Arg" => return Ok(Some((e.clone(), zero()))),
        "Conjugate" => {
            let Some((x, y)) = parts(cx, z)? else { return Ok(None) };
            return Ok(Some((x, negative(cx, &y)?)));
        }
        "Sin" | "Cos" | "Sinh" | "Cosh" | "Tan" | "Cot" | "Tanh" | "Coth" => {}
        _ => return Ok(None),
    }
    let Some((x, y)) = parts(cx, z)? else { return Ok(None) };
    let mut f = |h: &str, x: &Expr| cx.value(&call(h, x.clone()));
    // Everything from the sines and cosines of x and y, and of twice them for the quotients.
    let v = match h.name() {
        "Sin" => [[f("Sin", &x)?, f("Cosh", &y)?], [f("Cos", &x)?, f("Sinh", &y)?]],
        "Cos" => [[f("Cos", &x)?, f("Cosh", &y)?], [Expr::fn2(sym::TIMES, Expr::from(-1), f("Sin", &x)?), f("Sinh", &y)?]],
        "Sinh" => [[f("Sinh", &x)?, f("Cos", &y)?], [f("Cosh", &x)?, f("Sin", &y)?]],
        "Cosh" => [[f("Cosh", &x)?, f("Cos", &y)?], [f("Sinh", &x)?, f("Sin", &y)?]],
        g => {
            let (x, y) = (times(cx, &[2.into(), x])?, times(cx, &[2.into(), y])?);
            let mut f = |h: &str, x: &Expr| cx.value(&call(h, x.clone()));
            let (sx, cx2, sy, cy) = if g == "Tan" || g == "Cot" { (f("Sin", &x)?, f("Cos", &x)?, f("Sinh", &y)?, f("Cosh", &y)?) } else { (f("Sinh", &x)?, f("Cosh", &x)?, f("Sin", &y)?, f("Cos", &y)?) };
            // Tan: (sin 2x + I sinh 2y)/(cos 2x + cosh 2y). Cot: (sin 2x - I sinh 2y)/(cosh 2y - cos 2x).
            let (a, b, im) = match g {
                "Tan" | "Tanh" => (cx2, cy, 1),
                "Cot" => (negative(cx, &cx2)?, cy, -1),
                _ => (cx2, negative(cx, &cy)?, -1),
            };
            let d = plus(cx, &[a, b])?;
            let d = raise(cx, &d, &Expr::from(-1))?;
            [[sx, d.clone()], [times(cx, &[Expr::from(im), sy])?, d]]
        }
    };
    Ok(Some((times(cx, &v[0])?, times(cx, &v[1])?)))
}
/// Cosine and sine of a real angle.
fn turn(cx: &mut Cx, t: &Expr) -> Result<Pair, Stop> {
    Ok((cx.value(&Expr::fn1(sym::COS, t.clone()))?, cx.value(&Expr::fn1(sym::SIN, t.clone()))?))
}
fn modulus(cx: &mut Cx, z: &Expr) -> Result<Option<Expr>, Stop> {
    if is_real(cx, z) {
        return super::arith::abs(cx, z).map(Some);
    }
    let Some((x, y)) = parts(cx, z)? else { return Ok(None) };
    let (u, v) = (raise(cx, &x, &2.into())?, raise(cx, &y, &2.into())?);
    let s = plus(cx, &[u, v])?;
    raise(cx, &s, &Expr::frac(1, 2)).map(Some)
}
fn angle(cx: &mut Cx, z: &Expr) -> Result<Option<Expr>, Stop> {
    let mut is = |op, e: &Expr| cx.decide(&Expr::fn2(op, e.clone(), zero())) == Some(true);
    if is(sym::GREATER, z) {
        return Ok(Some(zero()));
    }
    if is(sym::LESS, z) {
        return Ok(Some(Expr::symbol(sym::PI)));
    }
    if is_real(cx, z) {
        return Ok(Some(call("Arg", z.clone())));
    }
    let Some((x, y)) = parts(cx, z)? else { return Ok(None) };
    let v = cx.value(&Expr::fn2(sym::ARCTAN, x, y))?;
    Ok((!v.is(sym::INDETERMINATE)).then_some(v))
}
/// `Abs[e]` in normal form, or `None` if it stands for itself.
pub(crate) fn abs(cx: &mut Cx, e: &Expr) -> Result<Option<Expr>, Stop> {
    if let Some(c) = C::of(e) {
        return Ok(Some(match (&c.re, &c.im) {
            _ if c.is_real() => if c.re.is_neg() { c.re.neg().expr() } else { c.re.expr() },
            (N::Exact(a), N::Exact(b)) => raise(cx, &Expr::rat(a * a + b * b), &Expr::frac(1, 2))?,
            _ => return Ok(digits::inexact(cx, &Expr::fn1(sym::ABS, e.clone()))?.map(|c| c.expr())),
        }));
    }
    if e.is(sym::INFINITY) || e.is(sym::COMPLEX_INFINITY) {
        return Ok(Some(Expr::symbol(sym::INFINITY)));
    }
    if e.is(sym::INDETERMINATE) {
        return Ok(Some(e.clone()));
    }
    if e.args_if(sym::ABS).is_some() {
        return Ok(Some(e.clone()));
    }
    if cx.decide(&Expr::fn2(sym::GREATER_EQUAL, e.clone(), zero())) == Some(true) {
        return Ok(Some(e.clone()));
    }
    if cx.decide(&Expr::fn2(sym::LESS_EQUAL, e.clone(), zero())) == Some(true) {
        return negative(cx, e).map(Some);
    }
    if let Some([b, k]) = e.args_if(sym::POWER) {
        // |b^k| = |b|^k for real k, and |b^z| = b^Re(z) for b > 0.
        if k.as_int().is_some() || is_constant_root(e) {
            let m = abs(cx, b)?.unwrap_or_else(|| Expr::fn1(sym::ABS, b.clone()));
            return raise(cx, &m, k).map(Some);
        }
        if b.is(sym::E) {
            if let Some((u, _)) = parts(cx, k)? {
                return raise(cx, b, &u).map(Some);
            }
        }
    }
    if let Some(v) = e.args_if(sym::TIMES) {
        let (k, _) = split(e);
        if !k.is(1) {
            // Numbers go out: Abs[-2 I x] = 2 Abs[x].
let n = if v[1].is(sym::I) { 2 } else { 1 };
            let m = abs(cx, &k.expr())?.unwrap_or_else(|| Expr::fn1(sym::ABS, k.expr()));
            let r = times(cx, &v[n..])?;
            let r = abs(cx, &r)?.unwrap_or_else(|| Expr::fn1(sym::ABS, r));
            return times(cx, &[m, r]).map(Some);
        }
        let known: Vec<bool> = v.iter().map(|t| is_constant_root(t) || Constant::new(cx, t).and_then(|c| digits::sign(&c)).is_some() || t.args_if(sym::POWER).is_some_and(|a| a[0].is(sym::E))).collect();
        if known.contains(&true) {
            let (mut out, mut stay) = (vec![], vec![]);
            for (t, k) in v.iter().zip(known) {
                if k { out.push(abs(cx, t)?.unwrap_or_else(|| Expr::fn1(sym::ABS, t.clone()))) } else { stay.push(t.clone()) }
            }
            if !stay.is_empty() {
                let r = times(cx, &stay)?;
                out.push(abs(cx, &r)?.unwrap_or_else(|| Expr::fn1(sym::ABS, r)));
            }
            return times(cx, &out).map(Some);
        }
    }
    if digits::is_constant(cx, e) {
        if let Some((x, y)) = parts(cx, e)? {
            if !y.is_int(0) {
                let (u, v) = (raise(cx, &x, &2.into())?, raise(cx, &y, &2.into())?);
                let s = plus(cx, &[u, v])?;
                return raise(cx, &s, &Expr::frac(1, 2)).map(Some);
            }
        }
    }
    Ok(None)
}
/// `(-1)^(1/3)` and `2^(1/3)`.
fn is_constant_root(e: &Expr) -> bool {
    e.args_if(sym::POWER).is_some_and(|a| a[0].as_rat().is_some() && a[1].as_rat().is_some())
}
pub(super) fn sign(cx: &mut Cx, a: &[Expr]) -> R {
    let x = &a[0];
    if let Some(c) = C::of(x) {
        if c.is_real() {
            return Ok(Out::Done(Expr::from(if c.re.is_zero() { 0 } else if c.re.is_neg() { -1 } else { 1 })));
        }
        return Ok(Out::Eval(Expr::fn2(sym::TIMES, x.clone(), Expr::fn2(sym::POWER, Expr::fn1(sym::ABS, x.clone()), Expr::from(-1)))));
    }
    if x.is(sym::INFINITY) {
        return Ok(Out::Done(Expr::from(1)));
    }
    for (op, v) in [(sym::GREATER, 1), (sym::LESS, -1), (sym::EQUAL, 0)] {
        if cx.decide(&Expr::fn2(op, x.clone(), zero())) == Some(true) {
            cx.needs(x, &[])?;
            return Ok(Out::Done(Expr::from(v)));
        }
    }
    // Sign[-2 x] = -Sign[x]
    let (k, r) = split(x);
    if k.is_real() && !k.is(1) {
        let v = call("Sign", r);
        return Ok(Out::Eval(if k.re.is_neg() { Expr::fn2(sym::TIMES, Expr::from(-1), v) } else { v }));
    }
    Ok(Out::Same)
}
/// Are the parts of a formula seen at once: sums, and products with numbers?
fn plain(e: &Expr) -> bool {
    match (e.head_sym(), e.args()) {
        (Some(sym::PLUS), a) => a.iter().all(plain),
        (Some(sym::TIMES), _) => {
            let (_, r) = split(e);
            r.head_sym() != Some(sym::PLUS) && !r.contains_sym(sym::I)
        }
        _ => !e.contains_sym(sym::I),
    }
}
/// Re, Im, Conjugate and Arg.
pub(super) fn part(cx: &mut Cx, h: &str, a: &[Expr]) -> R {
    let x = &a[0];
    if x.is(sym::INDETERMINATE) {
        return Ok(Out::Done(x.clone()));
    }
    let c = C::of(x);
    if h == "Arg" {
        return match &c {
            Some(c) if c.is_zero() => cx.refuse(Kind::Undefined, "0 has no angle"),
            Some(c) if !c.is_exact() && !c.is_real() => Ok(digits::inexact(cx, &call(h, x.clone()))?.map_or(Out::Same, |c| Out::Done(c.expr()))),
            _ if c.is_none() && !digits::is_constant(cx, x) && !plain(x) => Ok(Out::Same),
            _ => Ok(match angle(cx, x)? {
                Some(v) if v.args() != a => {
                    cx.needs(x, &[])?;
                    Out::Done(v)
                }
                _ => Out::Same,
            }),
        };
    }
    if let Some(c) = c {
        return Ok(Out::Done(match h {
            "Re" => c.re.expr(),
            "Im" => c.im.expr(),
            _ => c.conj().expr(),
        }));
    }
    if h == "Conjugate" {
        if let Some([y]) = x.args_of("Conjugate") {
            return Ok(Out::Done(y.clone()));
        }
        if is_real(cx, x) {
            return Ok(Out::Done(x.clone()));
        }
        // Through sums, products and whole powers.
        return Ok(match (x.head_sym(), x.args()) {
            (Some(s @ (sym::PLUS | sym::TIMES)), v) => Out::Eval(Expr::of(s, v.iter().map(|t| call(h, t.clone())).collect())),
            (Some(sym::POWER), [b, k]) if k.as_int().is_some() || b.is(sym::E) => {
                if b.is(sym::E) { Out::Eval(Expr::fn2(sym::POWER, b.clone(), call(h, k.clone()))) } else { Out::Eval(Expr::fn2(sym::POWER, call(h, b.clone()), k.clone())) }
            }
            (Some(sym::POWER), [b, k]) if b.is_int(-1) && k.as_rat().is_some() => Out::Eval(Expr::fn2(sym::POWER, b.clone(), negative(cx, k)?)),
            _ => Out::Same,
        });
    }
    if plain(x) || digits::is_constant(cx, x) {
        if let Some((u, v)) = parts(cx, x)? {
            let v = if h == "Re" { u } else { v };
            cx.needs(x, std::slice::from_ref(&v))?;
            return Ok(Out::Done(v));
        }
    }
    // What is certain can be said about a part of it: Re[z + 1] = 1 + Re[z].
    if let Some(v) = x.args_if(sym::PLUS) {
        let mut known = vec![];
        let mut stay = vec![];
        for t in v {
            match parts(cx, t)? {
                Some((u, w)) => known.push(if h == "Re" { u } else { w }),
                None => stay.push(t.clone()),
            }
        }
        if !known.is_empty() {
            known.push(call(h, plus(cx, &stay)?));
            return Ok(Out::Eval(Expr::of(sym::PLUS, known)));
        }
    }
    let (k, r) = split(x);
    if !k.is(1) {
        let k = k.expr();
        // Re[k z] for a real or an imaginary number k
        let (u, v) = (C::of(&k).unwrap(), |h: &str| call(h, r.clone()));
        let t = |n: N, e: Expr| Expr::fn2(sym::TIMES, n.expr(), e);
        return Ok(Out::Eval(if h == "Re" {
            Expr::fn2(sym::PLUS, t(u.re, v("Re")), t(u.im.neg(), v("Im")))
        } else {
            Expr::fn2(sym::PLUS, t(u.re, v("Im")), t(u.im, v("Re")))
        }));
    }
    Ok(Out::Same)
}
/// `ComplexExpand[e]`: `a + I b` with real formulas `a` and `b`, all names being real unless they are assumed to be not.
pub(super) fn expand(cx: &mut Cx, a: &[Expr]) -> R {
    let x = &a[0];
    if let Some(v) = a.get(1) {
        // `ComplexExpand[e, {z}]`: these names stand for complex numbers. Their `Re` and `Im` would lose that as soon as they are out of here
        let one = |z: &Expr| x.contains(z);
        if let Some(z) = if v.is_list() { v.args().iter().find(|z| one(z)) } else { Some(v).filter(|z| one(z)) } {
            return cx.refuse(Kind::Unsupported, format!("Names stand for real numbers here. Write u + I v for the complex number {}, with real u and v", z.text(40).0));
        }
        if x.is_list() {
            return Ok(Out::Eval(Expr::list((0..x.len()).filter_map(|k| x.at(k)).map(|x| Expr::call("ComplexExpand", vec![x, v.clone()])).collect())));
        }
    }
    let whole = |cx: &mut Cx, x: &Expr| -> Result<Option<Expr>, Stop> {
        Ok(match parts(cx, x)? {
            Some((u, v)) => {
                let (u, v) = (super::poly::expand(cx, &u)?, super::poly::expand(cx, &v)?);
                let v = times(cx, &[Expr::symbol(sym::I), v])?;
                Some(plus(cx, &[u, v])?)
            }
            None => None,
        })
    };
    // Abs, Re and the others of something complex are formulas in its parts.
    let inner = match (x.head_sym().map(|s| s.name()), x.args()) {
        (Some("Abs"), [z]) => modulus(cx, z)?,
        (Some("Arg"), [z]) => angle(cx, z)?,
        (Some("Re"), [z]) => parts(cx, z)?.map(|p| p.0),
        (Some("Im"), [z]) => parts(cx, z)?.map(|p| p.1),
        _ => None,
    };
    if let Some(v) = inner {
        return Ok(Out::Done(super::poly::expand(cx, &v)?));
    }
    // The same inside of a formula: Abs[x + I y]^2
    let mut inside: Vec<Expr> = vec![];
    x.visit(&mut |t| {
        if t != x && t.len() == 1 && matches!(t.head_sym().map(|s| s.name()), Some("Abs" | "Arg" | "Re" | "Im")) && !inside.contains(t) { inside.push(t.clone()); }
        true
    });
    let mut y = x.clone();
    for t in inside {
        let z = &t.args()[0];
        let v = match t.head_sym().map(|s| s.name()) {
            _ if is_real(cx, z) => None,
            Some("Abs") => modulus(cx, z)?,
            Some("Arg") => angle(cx, z)?,
            Some("Re") => parts(cx, z)?.map(|p| p.0),
            _ => parts(cx, z)?.map(|p| p.1),
        };
        if let Some(v) = v { y = y.subst_raw(&t, &v); }
    }
    if y != *x {
        return Ok(Out::Eval(Expr::call("ComplexExpand", [vec![y], a[1..].to_vec()].concat())));
    }
    if let Some(v) = whole(cx, x)? {
        return Ok(Out::Done(v));
    }
    if x.head_sym() == Some(sym::PLUS) {
        let mut out = vec![];
        for t in x.args() {
            out.push(whole(cx, t)?.unwrap_or_else(|| t.clone()));
        }
        return Ok(Out::Done(plus(cx, &out)?));
    }
    Ok(Out::Done(x.clone()))
}
/// The product with a rational number, for the other files.
pub(super) fn scaled(cx: &mut Cx, e: &Expr, r: &Rat) -> Result<Expr, Stop> {
    times(cx, &[Expr::rat(r.clone()), e.clone()])
}
