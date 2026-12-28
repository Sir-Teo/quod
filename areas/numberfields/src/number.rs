//! Single numbers with roots in them: norm and trace, algebraic integers, the degree of the field that they make.
use crate::tool::*;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

/// a + b Sqrt[n] as a, b and n
type Two = (Rat, Rat, Int);
fn add(x: Two, y: Two, sign: i64) -> Option<Two> {
    let n = if x.1.is_zero() { y.2 } else if y.1.is_zero() || x.2 == y.2 { x.2 } else { return None };
    let k = Rat::frac(sign, 1);
    Some((&x.0 + &(&k * &y.0), &x.1 + &(&k * &y.1), n))
}
fn times(x: Two, y: Two) -> Option<Two> {
    if y.1.is_zero() { return Some((&x.0 * &y.0, &x.1 * &y.0, x.2)) }
    if x.1.is_zero() { return times(y, x) }
    // i √3 is √(-3), but √(-2) √(-3) is -√6
    let sign = Rat::frac(if x.2.is_neg() && y.2.is_neg() { -1 } else { 1 }, 1);
    (x.0.is_zero() && y.0.is_zero()).then(|| (Rat::zero(), &sign * &(&x.1 * &y.1), &x.2 * &y.2))
}
fn parts(e: &Expr) -> Option<Two> {
    if let Some(r) = e.as_rat() { return Some((r, Rat::zero(), Int::ZERO)) }
    if e.is_sym("I") { return Some((Rat::zero(), Rat::one(), i(-1))) }
    match (e.head_name()?, e.args()) {
        ("Complex", [a, b]) => Some((a.as_rat()?, b.as_rat()?, i(-1))),
        ("Sqrt", [n]) => root_of(n),
        ("Power", [n, k]) if k.as_rat() == Some(Rat::frac(1, 2)) => root_of(n),
        ("Plus", v) => v.iter().try_fold((Rat::zero(), Rat::zero(), Int::ZERO), |s, x| add(s, parts(x)?, 1)),
        ("Times", v) => v.iter().try_fold((Rat::one(), Rat::zero(), Int::ZERO), |s, x| times(s, parts(x)?)),
        ("Subtract", [a, b]) => add(parts(a)?, parts(b)?, -1),
        ("Minus", [a]) => times(parts(a)?, (Rat::frac(-1, 1), Rat::zero(), Int::ZERO)),
        ("Divide", [a, b]) => times(parts(a)?, (&Rat::one() / &b.as_rat().filter(|r| !r.is_zero())?, Rat::zero(), Int::ZERO)),
        _ => None,
    }
}
fn root_of(n: &Expr) -> Option<(Rat, Rat, Int)> {
    let r = n.as_rat()?;
    Some((Rat::zero(), &Rat::one() / &Rat::from(r.den().clone()), r.num() * r.den()))
}
pub fn is_quadratic(e: &Expr) -> bool {
    parts(e).is_some_and(|(_, b, n)| !b.is_zero() && root(&n).is_none())
}
/// a and b of a + b √n with whole a and b
pub fn whole_in(e: &Expr, n: &Int) -> Option<(Int, Int)> {
    let (a, b, m) = parts(e)?;
    if !a.den().is_one() || !b.den().is_one() { return None }
    if b.is_zero() { return Some((a.num().clone(), Int::ZERO)) }
    let (q, r) = m.divrem(n);
    if !r.is_zero() || q.is_neg() || q.is_zero() { return None }
    Some((a.num().clone(), b.num() * &root(&q)?))
}
/// Whole numbers, fractions, i and what roots and the four operations make of them
pub fn is_algebraic(e: &Expr) -> bool {
    match (e.head_name(), e.args()) {
        (Some("Plus" | "Times" | "Subtract" | "Minus" | "Divide" | "Sqrt"), v) => !v.is_empty() && v.iter().all(is_algebraic),
        (Some("Power"), [b, n]) => is_algebraic(b) && fraction(n),
        (Some("Complex"), _) => true,
        _ => e.as_rat().is_some() || e.is_sym("I") || e.is_sym("GoldenRatio"),
    }
}
/// 1/3, however the reader writes it down
fn fraction(e: &Expr) -> bool {
    e.as_rat().is_some() || matches!(e.head_name(), Some("Divide" | "Times" | "Minus" | "Power")) && e.args().iter().all(fraction)
}
pub fn is_adjoined(e: &Expr) -> bool {
    e.is_list() && (1..=4).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).is_some_and(|x| is_algebraic(&x)))
}
pub fn said_adjoined(e: &Expr) -> String {
    format!("Q({})", (0..e.len()).filter_map(|k| e.at(k)).map(|x| x.to_string()).collect::<Vec<_>>().join(", "))
}
/// The smallest polynomial and its degree
fn least(cx: &mut Cx, z: &Expr) -> R<(Expr, i64)> {
    let x = Expr::sym("x");
    let z = &z.subst_raw(&Expr::sym("GoldenRatio"), &ask(cx, "(1 + Sqrt[5])/2", &[])?);
    let p = ask(cx, "MinimalPolynomial[zz, xx]", &[("zz", z), ("xx", &x)])?;
    if p.any(&mut |t| t.head_name() == Some("MinimalPolynomial")) { return cx.refuse(No::Unsupported, say!("No polynomial with whole coefficients that is 0 at {z} was found here", z = z.to_string())) }
    let n = ask(cx, "Exponent[pp, xx]", &[("pp", &p), ("xx", &x)])?;
    match n.as_i64() { Some(n) => Ok((p, n)), None => cx.refuse(No::Unsupported, "The degree of this number could not be worked out") }
}
pub fn norm(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, y, n)) = parts(&a[0]) else { return cx.refuse(No::Input, "This is for numbers a + b √n, such as 3 + 2 i or 1 + √2") };
    let v = &(&x * &x) - &(&(&y * &y) * &Rat::from(n.clone()));
    if n == i(-1) {
        let r = ask(cx, "Sqrt[vv]", &[("vv", &Expr::rat(v.clone()))])?;
        cx.note(say!("The number times its conjugate. Its distance from 0 is the root of that, {r}, which is the norm of a vector", r))
    }
    else { cx.note(say!("The number times the one with the other sign before the root: a^2 - {n} b^2 for a + b √{n}", n = if n.is_neg() { format!("({n})") } else { n.to_string() })) }
    done(Expr::rat(v))
}
pub fn trace(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, ..)) = parts(&a[0]) else { return cx.refuse(No::Input, "This is for numbers a + b √n, such as 3 + 2 i or 1 + √2") };
    cx.note("The number and the one with the other sign before the root, added");
    done(Expr::rat(&x + &x))
}
pub fn integer(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, n) = least(cx, &a[0])?;
    let k = ask(cx, "Coefficient[pp, xx, nn]", &[("pp", &p), ("xx", &Expr::sym("x")), ("nn", &Expr::from(n))])?;
    let yes = k.is_int(1);
    let says = if yes { format!("Yes: it solves {p} = 0, a polynomial with whole coefficients that begins with 1") } else { format!("No: the smallest polynomial with whole coefficients that is 0 there is {p}, and it begins with {k} and not with 1") };
    findings("AlgebraicIntegerQ", a, says.replace('*', " "), vec![("Algebraic integer", Expr::bool(yes)), ("Smallest polynomial", p), ("Degree", Expr::from(n))])
}
/// The degree of Q(a, b, ...) over Q. For two numbers a + k b makes the whole field for all k but at most (m - 1)(n - 1) of
/// them, m and n being the degrees: among one more than that there is one that does, and none has a larger degree.
pub fn degree(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = (0..a[0].len()).filter_map(|k| a[0].at(k));
    let Some(mut z) = v.next() else { return cx.refuse(No::Input, "This needs one number at least") };
    let (mut p, mut n) = least(cx, &z)?;
    for w in v {
        let m = least(cx, &w)?.1;
        let (tries, mut best) = ((n - 1) * (m - 1) + 1, (z.clone(), p.clone(), n));
        if tries > 12 || n * m > 24 { return cx.refuse(No::Unsupported, "The degree of a field like this is worked out here up to 24, and for numbers of small degree") }
        for k in 1..=tries {
            let t = ask(cx, "aa + kk bb", &[("aa", &z), ("kk", &Expr::from(k)), ("bb", &w)])?;
            let (q, d) = least(cx, &t)?;
            if d > best.2 { best = (t, q, d) }
            if d == n * m { break }
        }
        (z, p, n) = best;
    }
    if n > 1 { cx.note(say!("The same field is made by one number alone, {z}, whose smallest polynomial is {p}", z = z.to_string(), p = p.to_string())) } else { cx.note("What is put in are fractions already, so the field is Q itself") }
    done(Expr::from(n))
}
