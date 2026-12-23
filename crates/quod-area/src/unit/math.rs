//! Arithmetic with quantities, and with values that are known only up to an error.
use super::*;
use crate::{Cx, No, Out, R};

fn parts(cx: &Cx, q: &Expr) -> R<(Expr, String, Unit)> {
    match (q.args(), of(q)) {
        ([v, u], Some(k)) => Ok((v.clone(), u.as_str().unwrap_or("").into(), k)),
        _ => cx.refuse(No::Input, format!("The unit in {q} is not known here")),
    }
}
fn alike(cx: &Cx, a: (&str, &Unit), b: (&str, &Unit)) -> R<()> {
    if a.1.dim != b.1.dim {
        return cx.refuse(No::Input, format!("{} and {} are units of different things", a.0, b.0));
    }
    if a.1.coin != b.1.coin {
        return cx.refuse(No::Input, format!("{} and {} need a rate of exchange and its day", a.0, b.0));
    }
    Ok(())
}
fn amounts(cx: &Cx, v: &[(&str, &Unit)]) -> R<()> {
    match v.iter().find(|u| !u.1.zero.is_zero()) {
        Some(u) => cx.refuse(No::Input, format!("{} counts from a 0 of its own, so this has no meaning. Convert it to K first", u.0)),
        None => Ok(()),
    }
}
/// The unit of the larger one, so that the order of the two makes no difference. A temperature on a scale takes a
/// difference in kelvin; two of them cannot be added.
pub fn plus(cx: &mut Cx, a: &[Expr]) -> R {
    let ((v, u, x), (w, t, y)) = (parts(cx, &a[0])?, parts(cx, &a[1])?);
    alike(cx, (&u, &x), (&t, &y))?;
    let first = match (x.zero.is_zero(), y.zero.is_zero()) {
        (false, false) => return cx.refuse(No::Input, format!("{} and {} are two places on a scale: add a difference in K, or convert both to K", a[0], a[1])),
        (true, true) => (&x.factor, x.pi, &u) >= (&y.factor, y.pi, &t),
        (p, _) => !p,
    };
    let ((v, u, x), (w, y)) = if first { ((v, u, x), (w, y)) } else { ((w, t, y), (v, x)) };
    let step = Unit { zero: Rat::from(0), ..x.clone() };
    let sum = Expr::call("Plus", vec![v, step.show(y.base(w))]);
    Ok(Out::Done(quantity(cx.value(&sum)?, &u)))
}
pub fn times(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u, x) = parts(cx, &a[1])?;
    amounts(cx, &[(&u, &x)])?;
    Ok(Out::Eval(quantity(Expr::call("Times", vec![a[0].clone(), v]), &u)))
}
/// The unit written with every name once, the positive powers first.
fn joined(v: &[(String, i32)]) -> String {
    let mut m: Vec<(String, i32)> = vec![];
    for (n, p) in v {
        match m.iter_mut().find(|x| x.0 == *n) { Some(x) => x.1 += p, None => m.push((n.clone(), *p)) }
    }
    let show = |x: &(String, i32)| if x.1.abs() == 1 { x.0.clone() } else { format!("{}^{}", x.0, x.1.abs()) };
    let up: Vec<_> = m.iter().filter(|x| x.1 > 0).map(show).collect();
    let down: String = m.iter().filter(|x| x.1 < 0).map(|x| format!("/{}", show(x))).collect();
    format!("{}{down}", if up.is_empty() && !down.is_empty() { "1".into() } else { up.join("*") })
}
fn product(v: Expr, f: Vec<(String, i32)>) -> Expr {
    let name = joined(&f);
    match unit(&name) {
        // km/m is a number
        Some(u) if u.dim == NONE => u.base(v),
        _ => quantity(v, &name),
    }
}
pub fn both(cx: &mut Cx, a: &[Expr]) -> R {
    let ((v, u, x), (w, t, y)) = (parts(cx, &a[0])?, parts(cx, &a[1])?);
    amounts(cx, &[(&u, &x), (&t, &y)])?;
    if x.coin.is_some() && y.coin.is_some() {
        alike(cx, (&u, &Unit { dim: y.dim, ..x }), (&t, &y))?;
    }
    let f = factors(&u).into_iter().chain(factors(&t)).flatten().collect();
    Ok(Out::Eval(product(Expr::call("Times", vec![v, w]), f)))
}
pub fn power(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u, x) = parts(cx, &a[0])?;
    amounts(cx, &[(&u, &x)])?;
    let f = factors(&u).unwrap_or_default();
    let Some((p, q)) = a[1].as_rat().and_then(|r| Some((i32::try_from(r.num().to_i64()?).ok()?, i32::try_from(r.den().to_i64()?).ok()?))) else {
        return cx.refuse(No::Input, format!("A quantity can only be raised to a number, and {} is none", a[1]));
    };
    if p.abs() > 8 || f.iter().any(|x| x.1 * p % q != 0) {
        return cx.refuse(No::Input, format!("{u} to the power {} is no unit", a[1]));
    }
    Ok(Out::Eval(product(Expr::call("Power", vec![v, a[1].clone()]), f.into_iter().map(|x| (x.0, x.1 * p / q)).collect())))
}
pub fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u, x) = parts(cx, &a[0])?;
    let to = a[1].as_str().unwrap_or("");
    let Some(y) = unit(to) else { return cx.refuse(No::Input, format!("The unit {to} is not known here")) };
    alike(cx, (&u, &x), (to, &y))?;
    Ok(Out::Done(quantity(cx.value(&y.show(x.base(v)))?, to)))
}
/// Both in base units, for comparing.
fn sides(cx: &mut Cx, a: &[Expr]) -> R<(Expr, Expr)> {
    let ((v, u, x), (w, t, y)) = (parts(cx, &a[0])?, parts(cx, &a[1])?);
    alike(cx, (&u, &x), (&t, &y))?;
    Ok((x.base(v), y.base(w)))
}
macro_rules! compare {
    ($($f:ident $how:literal),*) => { $(pub fn $f(cx: &mut Cx, a: &[Expr]) -> R {
        let (x, y) = sides(cx, a)?;
        Ok(Out::Eval(Expr::call($how, vec![x, y])))
    })* };
}
compare!(less "Less", at_most "LessEqual", greater "Greater", at_least "GreaterEqual", equal "Equal", unequal "Unequal");
/// A function of the number that leaves the unit alone.
macro_rules! inside {
    ($($f:ident $how:literal),*) => { $(pub fn $f(cx: &mut Cx, a: &[Expr]) -> R {
        let (v, u, x) = parts(cx, &a[0])?;
        amounts(cx, &[(&u, &x)])?;
        Ok(Out::Eval(quantity(Expr::call($how, vec![v]), &u)))
    })* };
}
inside!(abs "Abs", round "Round", floor "Floor", ceiling "Ceiling");
pub fn sign(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u, x) = parts(cx, &a[0])?;
    amounts(cx, &[(&u, &x)])?;
    Ok(Out::Eval(Expr::call("Sign", vec![v])))
}
/// A list of nothing but quantities, which sorts by how much they are.
pub fn is_list(e: &Expr) -> bool {
    e.is_list() && e.len() > 0 && e.as_packed().is_none() && e.args().iter().all(is)
}
/// From the least to the most. Quantities of different things have no order.
fn ordered(cx: &mut Cx, l: &Expr) -> R<Option<Vec<Expr>>> {
    let (_, u, first) = parts(cx, &l.args()[0])?;
    let mut v = vec![];
    for q in l.args() {
        let (n, t, x) = parts(cx, q)?;
        alike(cx, (&u, &first), (&t, &x))?;
        v.push((cx.value(&x.base(n))?, q.clone()));
    }
    // Numbers are compared as they are; anything else, Sqrt[2] or an unknown, has to be decided.
    let whole: Option<Vec<Rat>> = v.iter().map(|x| x.0.as_rat()).collect();
    cx.spend(20 * v.len() as u64)?;
    if let Some(k) = whole {
        let mut v: Vec<(Rat, Expr)> = k.into_iter().zip(v).map(|(k, x)| (k, x.1)).collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        return Ok(Some(v.into_iter().map(|x| x.1).collect()));
    }
    let mut out: Vec<(Expr, Expr)> = vec![];
    for x in v {
        let (mut lo, mut hi) = (0, out.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            match cx.decide(&Expr::call("LessEqual", vec![out[mid].0.clone(), x.0.clone()])) {
                Some(true) => lo = mid + 1,
                Some(false) => hi = mid,
                None => return Ok(None),
            }
        }
        out.insert(lo, x);
    }
    Ok(Some(out.into_iter().map(|x| x.1).collect()))
}
pub fn sort(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(ordered(cx, &a[0])?.map_or(Out::Same, |v| Out::Done(Expr::list(v))))
}
pub fn max(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(ordered(cx, &a[0])?.and_then(|v| v.last().cloned()).map_or(Out::Same, Out::Done))
}
pub fn min(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(ordered(cx, &a[0])?.and_then(|v| v.first().cloned()).map_or(Out::Same, Out::Done))
}
pub fn median(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = ordered(cx, &a[0])? else { return Ok(Out::Same) };
    let k = v.len() / 2;
    Ok(if v.len() % 2 == 1 { Out::Done(v[k].clone()) } else { Out::Eval(Expr::call("Mean", vec![Expr::list(vec![v[k - 1].clone(), v[k].clone()])])) })
}

// ---------- numbers with an error ----------
// `Around[v, s]` is a value and its standard error. The rules are those of the propagation of errors to the first order
// (JCGM 100:2008, 5.1.2). Every mention counts as a measurement of its own: `a - a` is 0 with an error, and not 0.
/// A formula in `a`, `b` for the values and `s`, `t` for the errors.
fn spread(cx: &mut Cx, value: &str, error: &str, with: [&Expr; 4]) -> R {
    let read = |f: &str| {
        let f = quod_expr::parse(f).expect("a formula of this file");
        f.rebuild_with(&|x| x.as_sym().and_then(|n| ["a", "b", "s", "t"].iter().position(|k| *k == n.name())).map(|k| with[k].clone()), &mut |x| x)
    };
    let (v, s) = (cx.value(&read(value))?, cx.value(&read(error))?);
    // An error like Sqrt[5]/10 says less than 0.22
    let s = if s.is_number() { s } else { cx.value(&Expr::call("N", vec![s]))? };
    let e = Expr::call("Around", vec![v, s]);
    if is_around(&e) { Ok(Out::Done(e)) } else { cx.refuse(No::Undefined, "The error has no size at this place") }
}
fn float(e: &Expr) -> Option<f64> {
    e.as_real().or_else(|| e.as_rat().map(|r| r.to_f64()))
}
fn both_of(e: &Expr) -> (&Expr, &Expr) {
    (&e.args()[0], &e.args()[1])
}
pub fn around(cx: &mut Cx, a: &[Expr]) -> R {
    let e = Expr::call("Around", a.to_vec());
    if is_around(&e) { Ok(Out::Done(e)) } else { cx.refuse(No::Input, "Around takes a number and its error, which cannot be less than 0") }
}
macro_rules! two {
    ($($f:ident $v:literal $s:literal),*) => { $(pub fn $f(cx: &mut Cx, x: &[Expr]) -> R {
        let ((a, s), (b, t)) = (both_of(&x[0]), both_of(&x[1]));
        spread(cx, $v, $s, [a, b, s, t])
    })* };
}
two!(around_plus "a + b" "Sqrt[s^2 + t^2]", around_times "a b" "Sqrt[(b s)^2 + (a t)^2]");
pub fn around_shift(cx: &mut Cx, x: &[Expr]) -> R {
    let (a, s) = both_of(&x[1]);
    spread(cx, "a + b", "s", [a, &x[0], s, s])
}
pub fn around_scale(cx: &mut Cx, x: &[Expr]) -> R {
    let (a, s) = both_of(&x[1]);
    spread(cx, "a b", "Abs[b] s", [a, &x[0], s, s])
}
pub fn around_power(cx: &mut Cx, x: &[Expr]) -> R {
    let (a, s) = both_of(&x[0]);
    if a.as_rat().is_some_and(|a| a.is_zero()) && x[1].as_rat().is_none_or(|n| n < Rat::from(1)) {
        return cx.refuse(No::Undefined, format!("{} to the power {} has no error of the first order, because the value is 0", x[0], x[1]));
    }
    if x[1].as_int().is_none() && float(a).is_some_and(|a| a < 0.0) {
        return cx.refuse(No::Undefined, format!("{} to the power {} is no real number", x[0], x[1]));
    }
    spread(cx, "a^b", "Abs[b a^(b - 1)] s", [a, &x[1], s, s])
}
macro_rules! one {
    ($($f:ident $v:literal $s:literal),*) => { $(pub fn $f(cx: &mut Cx, x: &[Expr]) -> R {
        let (a, s) = both_of(&x[0]);
        spread(cx, $v, $s, [a, a, s, s])
    })* };
}
one!(around_sin "N[Sin[a]]" "Abs[Cos[a]] s", around_cos "N[Cos[a]]" "Abs[Sin[a]] s", around_exp "N[Exp[a]]" "Exp[a] s");
pub fn around_log(cx: &mut Cx, x: &[Expr]) -> R {
    let (a, s) = both_of(&x[0]);
    if float(a).is_none_or(|a| a <= 0.0) {
        return cx.refuse(No::Undefined, format!("Log needs a value above 0, and {} is not", x[0]));
    }
    spread(cx, "N[Log[a]]", "s/a", [a, a, s, s])
}
