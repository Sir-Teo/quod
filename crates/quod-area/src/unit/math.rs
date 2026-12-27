//! Arithmetic with quantities, and with values that are known only up to an error.
use super::*;
use super::table::{SMALL, SMALL_OR_BIT, SMALL_SAID};
use crate::{say, Cx, No, Out, R};

fn parts(cx: &Cx, q: &Expr) -> R<(Expr, String, Unit)> {
    match (q.args(), of(q)) {
        ([v, u], Some(k)) => Ok((v.clone(), u.as_str().unwrap_or("").into(), k)),
        _ => cx.refuse(No::Input, say!("The unit in {q} is not known here", q = q.to_string())),
    }
}
fn alike(cx: &Cx, a: (&str, &Unit), b: (&str, &Unit)) -> R<()> {
    if a.1.dim != b.1.dim {
        return cx.refuse(No::Input, say!("{a} and {b} are units of different things", a = a.0, b = b.0));
    }
    if a.1.coin != b.1.coin {
        return cx.refuse(No::Input, say!("{a} and {b} need a rate of exchange and its day", a = a.0, b = b.0));
    }
    Ok(())
}
fn amounts(cx: &Cx, v: &[(&str, &Unit)]) -> R<()> {
    match v.iter().find(|u| !u.1.zero.is_zero()) {
        Some(u) => cx.refuse(No::Input, say!("{unit} counts from a 0 of its own, so this has no meaning. Convert it to K first", unit = u.0)),
        None => Ok(()),
    }
}
/// The unit of the larger one, so that the order of the two makes no difference. A temperature on a scale takes a
/// difference in kelvin; two of them cannot be added.
pub fn plus(cx: &mut Cx, a: &[Expr]) -> R {
    let ((v, u, x), (w, t, y)) = (parts(cx, &a[0])?, parts(cx, &a[1])?);
    alike(cx, (&u, &x), (&t, &y))?;
    let first = match (x.zero.is_zero(), y.zero.is_zero()) {
        (false, false) => return cx.refuse(No::Input, say!("{a} and {b} are two places on a scale: add a difference in K, or convert both to K", a = a[0], b = a[1])),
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
    let show = |x: &(String, i32)| match x.1.abs() {
        WHOLE => x.0.clone(),
        p if p % WHOLE == 0 => format!("{}^{}", x.0, p / WHOLE),
        p => format!("{}^({}/{})", x.0, p / gcd(p, WHOLE), WHOLE / gcd(p, WHOLE)),
    };
    let up: Vec<_> = m.iter().filter(|x| x.1 > 0).map(show).collect();
    let down: String = m.iter().filter(|x| x.1 < 0).map(|x| format!("/{}", show(x))).collect();
    format!("{}{down}", if up.is_empty() && !down.is_empty() { "1".into() } else { up.join("*") })
}
fn product(mut v: Expr, mut f: Vec<(String, i32)>) -> Expr {
    // 30 minutes at 700 kcal/h are 350 kcal and not 21000 kcal*minutes/h
    let pair = |f: &[(String, i32)]| (1..f.len()).flat_map(|j| (0..j).map(move |i| (i, j))).find_map(|(i, j)| {
        let (x, y) = (unit(&f[i].0)?, unit(&f[j].0)?);
        (f[i].0 != f[j].0 && (f[i].1 > 0) != (f[j].1 > 0) && x.dim == y.dim && x.coin == y.coin).then(|| (i, j, x.scale(), y.scale()))
    });
    while let Some((i, j, x, y)) = pair(&f) {
        let (_, p) = f.remove(j);
        let power = |b: Expr, n: i32| Expr::call("Power", vec![b, Expr::frac(n as i64, WHOLE as i64)]);
        v = Expr::call("Times", vec![v, power(y, p), power(x, -p)]);
        f[i].1 += p;
    }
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
        return cx.refuse(No::Input, say!("A quantity can only be raised to a number, and {n} is none", n = a[1]));
    };
    if p.abs() > 99 || q > 99 || f.iter().any(|x| x.1 * p % q != 0 || (x.1 * p / q).abs() >= 9 * WHOLE) {
        return cx.refuse(No::Input, say!("{u} to the power {n} is no unit", u, n = a[1]));
    }
    Ok(Out::Eval(product(Expr::call("Power", vec![v, a[1].clone()]), f.into_iter().map(|x| (x.0, x.1 * p / q)).collect())))
}
pub fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u, x) = parts(cx, &a[0])?;
    let to = a[1].as_str().unwrap_or("");
    let Some(y) = unit(to) else { return cx.refuse(No::Input, say!("The unit {to} is not known here", to)) };
    alike(cx, (&u, &x), (to, &y))?;
    // A place on a scale of temperature, and not a difference of two
    if !x.zero.is_zero() || !y.zero.is_zero() {
        let k = cx.value(&x.base(v.clone()))?;
        if k.as_rat().is_some_and(|k| k.is_neg()) || k.as_real().is_some_and(|k| k < 0.0) {
            return cx.refuse(No::Input, "Nothing is colder than absolute zero, which is 0 K, -273.15 °C or -459.67 °F");
        }
    }
    // Who writes mb for megabytes may well mean bytes with b
    let small = |u: &str| SMALL.contains(&u);
    if small(&u) && to == "b" || small(to) && u == "b" {
        return cx.refuse(No::Input, SMALL_OR_BIT);
    }
    if small(&u) != small(to) {
        cx.note(SMALL_SAID);
    }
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
/// Of an angle in any unit. A formula has its angles as numbers already; a definition has them as they were given.
macro_rules! turns {
    ($($f:ident $how:literal),*) => { $(pub fn $f(cx: &mut Cx, a: &[Expr]) -> R {
        let (v, u, x) = parts(cx, &a[0])?;
        if x.dim != made("rad") {
            return cx.refuse(No::Input, say!("{how} needs an angle or a number, and {u} is no unit of angle", how = $how, u));
        }
        Ok(Out::Eval(Expr::call($how, vec![x.base(v)])))
    })* };
}
turns!(sin "Sin", cos "Cos", tan "Tan");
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
// The rules are those of the propagation of errors to the first order (JCGM 100:2008, 5.1.2 and 5.2.2). An error is kept as
// the shares of the measurements it comes from, each a slope times a standard error. Shares of one measurement add up with
// their signs; the shares of different ones, which are taken as independent, by their squares.
type Shares = Vec<(Expr, Expr)>;
fn number(cx: &mut Cx, e: Expr) -> R<Expr> {
    let v = cx.value(&e)?;
    if v.is_number() { Ok(v) } else { cx.value(&Expr::call("N", vec![v])) }
}
/// The value and the shares. One that nobody has evaluated is a measurement of its own.
fn shares(cx: &mut Cx, e: &Expr) -> R<(Expr, Shares)> {
    let (v, s) = (e.args()[0].clone(), e.args()[1].clone());
    let from = match e.args().get(2) {
        None => vec![(cx.fresh()?, s)],
        Some(x) if x.as_str().is_some() => vec![(x.clone(), s)],
        Some(l) => l.args().iter().map(|x| (x.args()[0].clone(), x.args()[1].clone())).collect(),
    };
    Ok((v, from))
}
/// `Around` of the value and what the measurements contribute: every share times the slope it is met with.
fn result(cx: &mut Cx, v: Expr, parts: Vec<(Expr, Shares)>) -> R {
    let v = number(cx, v)?;
    let mut all: std::collections::BTreeMap<String, Vec<Expr>> = Default::default();
    for (slope, from) in parts {
        let slope = number(cx, slope)?;
        for (n, s) in from {
            cx.spend(10)?;
            all.entry(n.as_str().unwrap_or("").into()).or_default().push(Expr::call("Times", vec![slope.clone(), s]));
        }
    }
    let mut from = vec![];
    for (n, s) in all {
        let s = number(cx, Expr::call("Plus", s))?;
        if !s.as_rat().is_some_and(|s| s.is_zero()) && s.as_real() != Some(0.0) {
            from.push(Expr::list(vec![Expr::str(n), s]));
        }
    }
    let square = |x: &Expr| Expr::call("Power", vec![x.args()[1].clone(), Expr::from(2)]);
    let s = match &from[..] {
        [] => Expr::from(0),
        [x] => number(cx, Expr::call("Abs", vec![x.args()[1].clone()]))?,
        v => number(cx, Expr::call("Sqrt", vec![Expr::call("Plus", v.iter().map(square).collect())]))?,
    };
    let e = Expr::call("Around", vec![v, s, Expr::list(from)]);
    if is_around(&e) { Ok(Out::Done(e)) } else { cx.refuse(No::Undefined, "The error has no size at this place") }
}
fn float(e: &Expr) -> Option<f64> {
    e.as_real().or_else(|| e.as_rat().map(|r| r.to_f64()))
}
pub fn around(cx: &mut Cx, a: &[Expr]) -> R {
    let e = Expr::call("Around", a.to_vec());
    if !is_around(&e) && !(a.get(2).is_some_and(|n| n.as_str().is_some()) && is_around(&Expr::call("Around", a[..2].to_vec()))) {
        return cx.refuse(No::Input, "Around takes a number and its error, which cannot be less than 0, and perhaps a name for the measurement");
    }
    let (v, from) = shares(cx, &e)?;
    let r = result(cx, v, vec![(Expr::from(1), from)])?;
    if let (Out::Done(r), Some(l)) = (&r, a.get(2)) {
        let (x, y) = (float(&r.args()[1]).unwrap_or(f64::NAN), float(&a[1]).unwrap_or(f64::NAN));
        if l.is_list() && (x - y).abs() > 1e-9 * x.abs().max(y.abs()) {
            return cx.refuse(No::Input, "These shares do not make this error: it is the root of the sum of their squares");
        }
    }
    Ok(r)
}
pub fn around_plus(cx: &mut Cx, x: &[Expr]) -> R {
    let ((a, s), (b, t)) = (shares(cx, &x[0])?, shares(cx, &x[1])?);
    result(cx, Expr::call("Plus", vec![a, b]), vec![(Expr::from(1), s), (Expr::from(1), t)])
}
pub fn around_times(cx: &mut Cx, x: &[Expr]) -> R {
    let ((a, s), (b, t)) = (shares(cx, &x[0])?, shares(cx, &x[1])?);
    result(cx, Expr::call("Times", vec![a.clone(), b.clone()]), vec![(b, s), (a, t)])
}
pub fn around_shift(cx: &mut Cx, x: &[Expr]) -> R {
    let (a, s) = shares(cx, &x[1])?;
    result(cx, Expr::call("Plus", vec![x[0].clone(), a]), vec![(Expr::from(1), s)])
}
pub fn around_scale(cx: &mut Cx, x: &[Expr]) -> R {
    let (a, s) = shares(cx, &x[1])?;
    result(cx, Expr::call("Times", vec![x[0].clone(), a]), vec![(x[0].clone(), s)])
}
pub fn around_power(cx: &mut Cx, x: &[Expr]) -> R {
    let (a, s) = shares(cx, &x[0])?;
    if a.as_rat().is_some_and(|a| a.is_zero()) && x[1].as_rat().is_none_or(|n| n < Rat::from(1)) {
        return cx.refuse(No::Undefined, say!("{a} to the power {n} has no error of the first order, because the value is 0", a = x[0], n = x[1]));
    }
    if x[1].as_int().is_none() && float(&a).is_some_and(|a| a < 0.0) {
        return cx.refuse(No::Undefined, say!("{a} to the power {n} is no real number", a = x[0], n = x[1]));
    }
    let power = |n: Expr| Expr::call("Power", vec![a.clone(), n]);
    let slope = Expr::call("Times", vec![x[1].clone(), power(Expr::call("Plus", vec![x[1].clone(), Expr::from(-1)]))]);
    result(cx, power(x[1].clone()), vec![(slope, s)])
}
/// A function of one measurement, and its slope, both as formulas in `a`.
fn along(cx: &mut Cx, x: &Expr, value: &str, slope: &str) -> R {
    let (a, s) = shares(cx, x)?;
    let read = |f: &str| quod_expr::parse(f).expect("a formula of this file").subst_raw(&Expr::sym("a"), &a);
    result(cx, read(value), vec![(read(slope), s)])
}
macro_rules! one {
    ($($f:ident $v:literal $s:literal),*) => { $(pub fn $f(cx: &mut Cx, x: &[Expr]) -> R {
        along(cx, &x[0], $v, $s)
    })* };
}
one!(around_sin "Sin[a]" "Cos[a]", around_cos "Cos[a]" "-Sin[a]", around_tan "Tan[a]" "Sec[a]^2", around_arctan "ArcTan[a]" "1/(1 + a^2)", around_exp "Exp[a]" "Exp[a]");
pub fn around_log(cx: &mut Cx, x: &[Expr]) -> R {
    if float(&x[0].args()[0]).is_none_or(|a| a <= 0.0) {
        return cx.refuse(No::Undefined, say!("Log needs a value above 0, and {a} is not", a = x[0]));
    }
    along(cx, &x[0], "Log[a]", "1/a")
}
/// `9.43 ± 0.31`: two digits of the error, as many places of the value.
pub fn around_text(e: &Expr) -> String {
    let (Some(v), Some(s)) = (e.args().first().and_then(float), e.args().get(1).and_then(float)) else { return e.to_string() };
    if s == 0.0 || !s.is_finite() || !v.is_finite() {
        return format!("{} ± 0", e.args()[0]);
    }
    let places = 1 - format!("{s:.1e}").split_once('e').and_then(|x| x.1.parse::<i32>().ok()).unwrap_or(0);
    // A half goes away from 0, as everywhere here
    let up = |x: f64| { let y = x * 10f64.powi(places); if y.abs() < 1e15 { y.round() / 10f64.powi(places) } else { x } };
    let round = |x: f64| if places >= 0 { format!("{:.*}", places as usize, up(x)) } else { let u = 10f64.powi(-places); format!("{:.0}", (x / u).round() * u) };
    let (mut v, mut s) = (round(v), round(s));
    while s.contains('.') && s.ends_with('0') && v.ends_with('0') || s.ends_with('.') {
        s.pop();
        v.pop();
    }
    format!("{v} ± {s}")
}
