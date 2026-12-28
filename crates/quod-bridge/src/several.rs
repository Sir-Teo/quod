//! Limits in several variables: `Limit[f, {x, y} -> {a, b}]`. A value is given where the function is continuous, where a bound
//! proves it, or where the variables come in only as one quantity; two ways to the point with two values prove that there is
//! none. Everything else is refused.
use crate::old::ask;
use crate::sums::F;
use quod_engine::arith::{add, canon, div, i, is_infinite, is_neg_infinity, mul, power, s, sub, subst, times};
use quod_engine::{numeric, simplify as sp};
use quod_expr::{sym, Expr, Sym};
use quod_kernel::{Basis, Cx, Found, Grade, Kind, Stop};
use quod_num::Rat;

const CONTINUOUS: &str = "The function is continuous at the point, so its value there is the limit";
const BOUND: &str = "A bound shows it: next to the denominator every term that is left is of higher order";
const ONE: &str = "The variables come in as one quantity only, and this is the limit in that one";
const PRODUCT: &str = "One factor stays bounded and the others go to 0, or every part has a limit of its own";

type Limit = Option<(Expr, &'static str)>;

pub fn limit(cx: &mut Cx, a: &[Expr]) -> F {
    let to = a[1].args().iter().map(|e| e.args_if(sym::LIST).map(|v| v.to_vec())).collect::<Option<Vec<_>>>();
    let Some([xs, p]) = to.as_deref() else { return cx.refuse(Kind::Input, "Write a limit in several variables as Limit[f, {x, y} -> {a, b}]") };
    if xs.is_empty() || xs.len() != p.len() || xs.iter().enumerate().any(|(k, x)| x.as_sym().is_none() || xs[..k].contains(x)) {
        return cx.refuse(Kind::Input, "A limit in several variables needs as many numbers as variables, as in Limit[f, {x, y} -> {a, b}]");
    }
    if a.len() > 2 || p.iter().any(|p| is_infinite(p) || is_neg_infinity(p) || p.is_sym("ComplexInfinity")) {
        return cx.refuse(Kind::Unsupported, "Limits in several variables work here at a finite point and from all sides together");
    }
    let Some(f) = cx.quietly(&a[0], 50_000_000)? else { return cx.refuse(Kind::Unsupported, "The function could not be worked out as one formula in these variables") };
    if let Some(v) = f.args_if(sym::LIST) {
        return Ok(Found::Again(Expr::list(v.iter().map(|f| Expr::call("Limit", vec![f.clone(), a[1].clone()])).collect())));
    }
    // The point becomes the origin.
    let moved = xs.iter().zip(p).fold(canon(&f), |f, (x, p)| if p.is_int(0) { f } else { f.subst_raw(x, &add(x, p)) });
    let g = canon(&moved);
    let short = sp::together(&g);
    let g = if short.leaves() < g.leaves() { short } else { g };
    let mut found = value(cx, &g, xs, 0)?;
    let mut steady = vec![];
    if found.is_none() {
        // The value on a straight line is the only one possible.
        for w in ways(xs) {
            let along = canon(&xs.iter().zip(&w).fold(renamed(&g, xs), |g, (x, t)| g.subst_raw(&own(x), t)));
            let bad = |e: &Expr| ["ComplexInfinity", "Indeterminate", "Infinity"].iter().any(|n| e.contains(&s(n)));
            if bad(&along) {
                continue;
            }
            let t = s("\u{1}t");
            let l = if along.contains(&t) {
                let from = Expr::fn2(sym::RULE, s("Direction"), Expr::str("FromAbove"));
                match ask(cx, "Limit", &[along, Expr::fn2(sym::RULE, t, i(0)), from])? {
                    Some((l, _)) => l,
                    None => continue,
                }
            } else {
                along
            };
            let shown = |w: &[Expr]| xs.iter().zip(w).zip(p).map(|((x, e), p)| format!("{x} = {}", canon(&add(&subst(e, &s("\u{1}t"), &s("t")), p)).text(60).0)).collect::<Vec<_>>().join(", ");
            if l.is_sym("Indeterminate") {
                return none(cx, format!("On the way {} with t to 0 the function does not settle.", shown(&w)));
            }
            let first: Option<&(Vec<Expr>, Expr)> = steady.first();
            if let Some((v, m)) = first.filter(|(_, m)| differ(m, &l)) {
                return none(cx, format!("On the way {} with t to 0 from above the function tends to {}, on the way {} to {}.", shown(v), m.text(60).0, shown(&w), l.text(60).0));
            }
            steady.push((w, l));
        }
        if let Some((_, l)) = steady.first().filter(|(_, l)| !l.is_int(0) && !is_infinite(l) && !is_neg_infinity(l)) {
            found = bound(&g, xs, l).then(|| (l.clone(), BOUND));
        }
    }
    let Some((v, why)) = found else {
        return cx.refuse(Kind::Unsupported, match steady.first() {
            Some((_, l)) if steady.len() > 2 && steady.iter().all(|(_, m)| m == l) => format!("On every way to the point that was tried the function tends to {}, but nothing here proves that it does so on all of them", l.text(60).0),
            _ => "Neither a proof of a value nor two ways to the point with different values were found".into(),
        });
    };
    let basis = if why == ONE { Basis::Sampled } else { Basis::Certified };
    cx.because(Sym::new("Limit"), if why == ONE { Grade::Checked } else { Grade::Certified }, why);
    Ok(Found::Weak(v, basis))
}
fn none(cx: &mut Cx, how: String) -> F {
    cx.note("The limit does not exist");
    cx.note(how);
    cx.because(Sym::new("Limit"), Grade::Checked, "Two ways to the point that do not agree rule a limit out");
    Ok(Found::Weak(s("Indeterminate"), Basis::Sampled))
}
/// Certainly two different values?
fn differ(a: &Expr, b: &Expr) -> bool {
    let ends = |e: &Expr| (is_infinite(e) || is_neg_infinity(e)) as i32 * if is_neg_infinity(e) { -1 } else { 1 };
    match (ends(a), ends(b)) {
        (0, 0) => numeric::sign(&sub(a, b)).is_some_and(|s| s != 0),
        (p, q) => p != q,
    }
}
fn own(x: &Expr) -> Expr {
    s(&format!("\u{1}{x}"))
}
fn renamed(g: &Expr, xs: &[Expr]) -> Expr {
    xs.iter().fold(g.clone(), |g, x| g.subst_raw(x, &own(x)))
}
/// Ways into the origin, in t from above: along the axes and between them, and curves that touch them.
fn ways(xs: &[Expr]) -> Vec<Vec<Expr>> {
    let n = xs.len();
    let t = s("\u{1}t");
    let c = |k: i64, e: i64| mul(&i(k), &power(&t, &i(e)));
    let mut out: Vec<Vec<Expr>> = vec![];
    for sign in [1, -1] {
        out.extend((0..n).map(|k| (0..n).map(|j| if j == k { c(sign, 1) } else { i(0) }).collect()));
    }
    if n == 1 {
        return out;
    }
    out.push(vec![c(1, 1); n]);
    out.extend([[1, -1], [1, 2], [2, 1], [-1, -1], [-1, 1], [1, 5]].map(|k| (0..n).map(|j| c(k[j % 2], 1)).collect()));
    for (p, q) in [(1, 2), (2, 1), (1, 3), (3, 1), (2, 3), (3, 2), (1, 4), (4, 1)] {
        for k in [1, -1] {
            out.push((0..n).map(|j| if j % 2 == 0 { c(k, p) } else { c(1, q) }).collect());
            out.push((0..n).map(|j| if j % 2 == 0 { c(1, p) } else { c(k, q) }).collect());
        }
    }
    for (k, q) in [(-1, 2), (-1, 3), (1, 2), (1, 3)] {
        out.push((0..n).map(|j| if j % 2 == 0 { c(1, 1) } else { add(&c(k, 1), &c(1, q)) }).collect());
    }
    out
}
fn origin(e: &Expr, xs: &[Expr]) -> Expr {
    canon(&xs.iter().fold(e.clone(), |e, x| e.subst_raw(x, &i(0))))
}
fn moves(e: &Expr, xs: &[Expr]) -> bool {
    xs.iter().any(|x| e.contains(x))
}
/// Is e continuous at the origin, where it has a value there and next to it?
fn continuous(e: &Expr, xs: &[Expr]) -> bool {
    if !moves(e, xs) {
        return !["ComplexInfinity", "Indeterminate", "Infinity"].iter().any(|n| e.contains(&s(n)));
    }
    if xs.contains(e) {
        return true;
    }
    let sign = |e: &Expr| numeric::sign(&origin(e, xs));
    match (e.head_name(), e.args()) {
        (Some("Plus" | "Times"), a) => a.iter().all(|t| continuous(t, xs)),
        (Some("Power"), [b, k]) => {
            continuous(b, xs) && continuous(k, xs) && match k.as_rat() {
                Some(k) if k.is_int() && !k.is_neg() => true,
                Some(k) if k.is_int() => sign(b).is_some_and(|s| s != 0),
                Some(k) if !k.is_neg() => sign(b).is_some_and(|s| s >= 0),
                _ => b.is_sym("E") || sign(b) == Some(1),
            }
        }
        (Some("Log"), [u]) => continuous(u, xs) && sign(u) == Some(1),
        (Some("Sin" | "Cos" | "Sinh" | "Cosh" | "Tanh" | "ArcTan" | "ArcSinh" | "Erf" | "Abs" | "Exp"), [u]) => continuous(u, xs),
        (Some("Tan" | "Sec"), [u]) => continuous(u, xs) && sign(&Expr::call("Cos", vec![u.clone()])).is_some_and(|s| s != 0),
        (Some("Cot" | "Csc"), [u]) => continuous(u, xs) && sign(&Expr::call("Sin", vec![u.clone()])).is_some_and(|s| s != 0),
        (Some("ArcSin" | "ArcCos"), [u]) => continuous(u, xs) && sign(&sub(&i(1), &mul(u, u))) == Some(1),
        _ => false,
    }
}
fn bounded(e: &Expr) -> bool {
    match (e.head_name(), e.args()) {
        (Some("Sin" | "Cos" | "Tanh" | "ArcTan" | "Erf"), [_]) => true,
        (Some("Power"), [b, k]) => bounded(b) && k.as_rat().is_some_and(|k| k.is_int() && !k.is_neg()),
        _ => false,
    }
}
/// The limit at the origin, if it can be shown.
fn value(cx: &mut Cx, g: &Expr, xs: &[Expr], depth: usize) -> Result<Limit, Stop> {
    cx.spend(2000)?;
    if continuous(g, xs) {
        return Ok(Some((origin(g, xs), CONTINUOUS)));
    }
    if depth > 6 {
        return Ok(None);
    }
    if bound(g, xs, &i(0)) {
        return Ok(Some((i(0), BOUND)));
    }
    if let Some(v) = as_one(cx, g, xs)? {
        return Ok(Some((v, ONE)));
    }
    let finite = |v: &(Expr, &str)| !is_infinite(&v.0) && !is_neg_infinity(&v.0);
    let weaker = |a: &'static str, b: &'static str| if a == ONE || b == ONE { ONE } else { PRODUCT };
    if let Some(t) = g.args_of("Plus") {
        let mut sum = (i(0), PRODUCT);
        for t in t {
            let Some((v, why)) = value(cx, t, xs, depth + 1)?.filter(finite) else { return Ok(None) };
            sum = (add(&sum.0, &v), weaker(sum.1, why));
        }
        return Ok(Some(sum));
    }
    if let Some(t) = g.args_of("Times") {
        let (wild, rest): (Vec<Expr>, Vec<Expr>) = t.iter().cloned().partition(|t| bounded(t) && !continuous(t, xs));
        if !wild.is_empty() {
            return Ok(value(cx, &times(rest), xs, depth + 1)?.filter(|v| v.0.is_int(0)).map(|v| (i(0), weaker(v.1, PRODUCT))));
        }
        // What is continuous can be set apart from the rest.
        let (tame, rest): (Vec<Expr>, Vec<Expr>) = t.iter().cloned().partition(|t| moves(t, xs) && continuous(t, xs));
        if !tame.is_empty() && !rest.is_empty() {
            if let Some((v, why)) = value(cx, &times(rest), xs, depth + 1)?.filter(finite) {
                return Ok(Some((mul(&v, &origin(&times(tame), xs)), weaker(why, PRODUCT))));
            }
        }
    }
    Ok(None)
}
/// The terms of a polynomial with real coefficients: the coefficient's sign and the exponents.
fn terms(e: &Expr, xs: &[Expr]) -> Option<Vec<(i32, Expr, Vec<i64>)>> {
    let e = sp::expand(e);
    let ts = e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec());
    ts.iter().filter(|t| !t.is_int(0)).map(|t| {
        let mut c = i(1);
        let mut k = vec![0; xs.len()];
        for f in t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec()) {
            let (b, n) = f.args_of("Power").map_or((f.clone(), Some(1)), |p| (p[0].clone(), p[1].as_i64()));
            match xs.iter().position(|x| *x == b) {
                Some(j) => k[j] += n.filter(|n| *n > 0)?,
                None if moves(&f, xs) => return None,
                None => c = mul(&c, &f),
            }
        }
        Some((numeric::sign(&c)?, c, k))
    }).collect()
}
/// Is g - l at most a sum of terms that go to 0? For g = n/d^r, where d >= c (x^p + y^q) with even p and q: then
/// |x^i y^j| <= C d^(i/p + j/q), which over d^r goes to 0 if the exponent is above r.
fn bound(g: &Expr, xs: &[Expr], l: &Expr) -> bool {
    let fs = g.args_of("Times").map_or(vec![g.clone()], |v| v.to_vec());
    let below = |t: &Expr| t.args_of("Power").and_then(|p| Some((p[0].clone(), p[1].as_rat().filter(|r| r.is_neg())?))).filter(|p| moves(&p.0, xs));
    let (d, n): (Vec<Expr>, Vec<Expr>) = fs.into_iter().partition(|t| below(t).is_some());
    let [d] = &d[..] else { return false };
    let Some((d, r)) = below(d) else { return false };
    let r = -r;
    let mut n = times(n);
    if !l.is_int(0) {
        let Some(k) = r.to_i64() else { return false };
        n = sub(&n, &mul(l, &power(&d, &i(k))));
    }
    let (Some(d), Some(n)) = (terms(&d, xs), terms(&n, xs)) else { return false };
    let pure = |t: &(i32, Expr, Vec<i64>), j: usize| t.2.iter().enumerate().all(|(k, e)| (*e > 0) == (k == j));
    let even = d.iter().all(|t| t.0 > 0 && t.2.iter().any(|e| *e > 0) && t.2.iter().all(|e| e % 2 == 0));
    // a x^2 + b x y + c y^2 with b^2 < 4 a c
    let form = || {
        let [a, c] = [0, 1].map(|j| d.iter().find(|t| pure(t, j) && t.2[j] == 2 && t.0 > 0).map(|t| t.1.clone()));
        let b = d.iter().find(|t| t.2 == [1, 1]).map(|t| t.1.clone());
        match (a, b, c) {
            (Some(a), Some(b), Some(c)) => numeric::sign(&sub(&times(vec![i(4), a, c]), &mul(&b, &b))) == Some(1),
            _ => false,
        }
    };
    if !even && !(xs.len() == 2 && d.len() == 3 && form()) {
        return false;
    }
    let least: Vec<Option<i64>> = (0..xs.len()).map(|j| d.iter().filter(|t| pure(t, j)).map(|t| t.2[j]).min()).collect();
    n.iter().all(|(_, _, k)| {
        let size = k.iter().zip(&least).filter(|(k, _)| **k > 0).map(|(k, m)| m.map(|m| Rat::frac(*k, m))).try_fold(Rat::zero(), |s, t| t.map(|t| s + t));
        size.is_some_and(|s| s > r)
    })
}
/// Where g depends on x and y only through one quantity u(x, y), such as x^2 + y^2 or x y, the limit in u is the limit.
fn as_one(cx: &mut Cx, g: &Expr, xs: &[Expr]) -> Result<Option<Expr>, Stop> {
    let mut us: Vec<Expr> = vec![];
    g.any(&mut |t| {
        let several = |t: &Expr| xs.iter().filter(|x| t.contains(x)).count() > 1;
        if t.head_name().is_some_and(|h| !matches!(h, "Plus" | "Times")) {
            for u in t.args().iter().filter(|u| several(u) && continuous(u, xs)) {
                if !us.contains(u) {
                    us.push(u.clone());
                }
            }
        }
        false
    });
    let one = s("\u{1}u");
    for u in us.into_iter().take(6) {
        cx.spend(2000)?;
        let mut h = canon(&g.subst_raw(&u, &one));
        if moves(&h, xs) {
            // u = x w: put u/w for x, where the rest w is not 0
            let Some(f) = u.args_of("Times") else { continue };
            let Some(x) = f.iter().find(|f| xs.contains(f)) else { continue };
            let w = canon(&div(&u, x));
            if w.contains(x) {
                continue;
            }
            h = sp::simplify(&canon(&g.subst_raw(x, &div(&one, &w))));
            if moves(&h, xs) {
                continue;
            }
        }
        let at = origin(&u, xs);
        let above = terms(&u, xs).is_some_and(|t| t.iter().all(|t| t.0 > 0 && t.2.iter().all(|e| e % 2 == 0)));
        let mut a = vec![h, Expr::fn2(sym::RULE, one.clone(), at.clone())];
        if above && at.is_int(0) {
            a.push(Expr::fn2(sym::RULE, s("Direction"), Expr::str("FromAbove")));
        }
        if let Some((v, _)) = ask(cx, "Limit", &a)? {
            if !v.is_sym("Indeterminate") && !v.contains(&one) {
                return Ok(Some(v));
            }
        }
    }
    Ok(None)
}
