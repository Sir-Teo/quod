//! Integrals to infinity of formulas with names in them, such as E^(-a x): the values of an antiderivative at the ends, with
//! the conditions under which they exist.
use quod_check as check;
use quod_engine::numeric::real;
use quod_expr::{sym, Expr};
use quod_integrate::{integrate, Outcome};
use quod_kernel::{Basis, Cx, Found, Stop};
use quod_num::{work, Rat};

type Needs = Vec<Expr>;

fn times(v: Vec<Expr>) -> Expr {
    Expr::of(sym::TIMES, v)
}
fn neg(e: &Expr) -> Expr {
    times(vec![Expr::from(-1), e.clone()])
}
fn power(b: &Expr, k: Expr) -> Expr {
    Expr::fn2(sym::POWER, b.clone(), k)
}
fn factors(e: &Expr) -> Vec<Expr> {
    e.args_if(sym::TIMES).map_or(vec![e.clone()], |v| v.to_vec())
}
/// Under which conditions `c` is positive. `None`: it never is.
fn positive(cx: &mut Cx, c: &Expr) -> Result<Option<Needs>, Stop> {
    let c = cx.value(c)?;
    match cx.decide(&Expr::fn2(sym::GREATER, c.clone(), Expr::from(0))) {
        Some(true) => return Ok(Some(vec![])),
        Some(false) => return Ok(None),
        None => {}
    }
    // `p + 1 > 0` reads best as `p > -1`.
    if let Some([r, u]) = c.args_if(sym::PLUS).filter(|v| v.iter().any(|x| x.as_rat().is_some())) {
        let (r, u) = if r.as_rat().is_some() { (r, u) } else { (u, r) };
        let (k, u) = match u.args_if(sym::TIMES) {
            Some([k, rest @ ..]) if k.as_rat().is_some() => (k.as_rat().unwrap(), times(rest.to_vec())),
            _ => (Rat::one(), u.clone()),
        };
        let bound = Expr::rat(&-&r.as_rat().unwrap() / &k);
        return Ok(Some(vec![cx.value(&Expr::fn2(if k.is_neg() { sym::LESS } else { sym::GREATER }, u, bound))?]));
    }
    // Of a product without its number, and of what stands under a root.
    if let Some([k, rest @ ..]) = c.args_if(sym::TIMES) {
        if k.as_rat().is_some_and(|k| !k.is_neg() && !k.is_zero()) {
            return positive(cx, &times(rest.to_vec()));
        }
        if k.as_rat().is_some() {
            let rest = times(rest.to_vec());
            return Ok(Some(vec![cx.value(&Expr::fn2(sym::LESS, rest, Expr::from(0)))?]));
        }
    }
    if let Some([b, k]) = c.args_if(sym::POWER) {
        if k.as_rat().is_some_and(|k| *k.den() == quod_num::Int::from(2)) || k.is_int(-1) {
            return positive(cx, b);
        }
    }
    Ok(Some(vec![cx.value(&Expr::fn2(sym::GREATER, c, Expr::from(0)))?]))
}
/// The highest power of `x` in a polynomial and what it is multiplied with.
fn leading(cx: &mut Cx, p: &Expr, x: &Expr) -> Result<Option<(i64, Expr)>, Stop> {
    let ok = cx.value(&Expr::call("PolynomialQ", vec![p.clone(), x.clone()]))?;
    if !ok.is(sym::TRUE) {
        return Ok(None);
    }
    let l = cx.value(&Expr::call("CoefficientList", vec![p.clone(), x.clone()]))?;
    let n = l.len();
    Ok(if n < 2 { None } else { l.at(n - 1).map(|c| (n as i64 - 1, c)) })
}
/// The real and the imaginary part are taken as if every letter was a real number, and the answer says so.
fn real_letters(cx: &mut Cx, f: &Expr, x: &Expr) -> Result<(), Stop> {
    f.variables().into_iter().filter(|y| y != x).try_for_each(|y| cx.need(Expr::fn2(sym::ELEMENT, y, Expr::symbol(sym::REALS))))
}
/// How a factor behaves far out.
enum Far {
    /// It has this limit.
    Is(Expr),
    /// It is not larger than some number.
    Bounded,
    /// It grows like this power, or falls if that is negative.
    Power(Rat),
    /// It falls faster than any power grows.
    Falls,
}
fn far(cx: &mut Cx, e: &Expr, x: &Expr, up: bool, needs: &mut Needs) -> Result<Option<Far>, Stop> {
    if !e.contains(x) {
        return Ok(Some(Far::Is(e.clone())));
    }
    if let Some((n, _)) = leading(cx, e, x)? {
        return Ok(Some(Far::Power(Rat::from(n))));
    }
    // The size of E^(a + b I) is E^a for real a and b.
    let i = Expr::sym("I");
    if let Some([b, k]) = e.args_if(sym::POWER).filter(|p| p[0].is(sym::E) && p[1].contains(&i)) {
        let Some(re) = cx.quietly(&Expr::call("ComplexExpand", vec![Expr::call("Re", vec![k.clone()])]), 20_000_000)? else { return Ok(None) };
        real_letters(cx, k, x)?;
        if ["Re", "Im", "Abs", "Arg"].iter().any(|h| re.any(&mut |t| t.head_name() == Some(h))) || re.contains(&i) || leading(cx, k, x)?.is_none() {
            return Ok(None);
        }
        return if re.contains(x) { far(cx, &power(b, re), x, up, needs) } else { Ok(Some(Far::Bounded)) };
    }
    if e.contains(&i) {
        return Ok(None);
    }
    // The coefficient with which the argument goes to infinity.
    let toward = |cx: &mut Cx, p: &Expr| -> Result<Option<Expr>, Stop> { Ok(leading(cx, p, x)?.map(|(n, c)| if up || n % 2 == 0 { c } else { neg(&c) })) };
    Ok(match (e.head_sym(), e.args()) {
        (Some(sym::POWER), [b, k]) if b.is(sym::E) => {
            let Some(c) = toward(cx, k)? else { return Ok(None) };
            let Some(n) = positive(cx, &neg(&c))? else { return Ok(None) };
            needs.extend(n);
            Some(Far::Falls)
        }
        (Some(sym::POWER), [b, k]) => match (leading(cx, b, x)?, k.as_rat()) {
            (Some((n, _)), Some(k)) => Some(Far::Power(&Rat::from(n) * &k)),
            _ => None,
        },
        (Some(sym::SIN | sym::COS), [u]) if leading(cx, u, x)?.is_some() => Some(Far::Bounded),
        (Some(h), [u]) if matches!(h.name(), "ArcTan" | "Erf" | "Erfc" | "SinIntegral") => {
            let Some(c) = toward(cx, u)? else { return Ok(None) };
            // These are odd, so the sign of the number in front can be taken apart.
            let c = cx.value(&c)?;
            let less = cx.decide(&Expr::fn2(sym::LESS, c.clone(), Expr::from(0))) == Some(true)
                || factors(&c).iter().any(|k| k.as_rat().is_some_and(|k| k.is_neg())) && cx.decide(&Expr::fn2(sym::GREATER, c.clone(), Expr::from(0))) != Some(true);
            match positive(cx, &if less { neg(&c) } else { c })? {
                Some(n) => needs.extend(n),
                None => return Ok(None),
            }
            Some(Far::Is(match (h.name(), less) {
                ("ArcTan" | "SinIntegral", _) => times(vec![Expr::frac(if less { -1 } else { 1 }, 2), Expr::symbol(sym::PI)]),
                ("Erf", _) => Expr::from(if less { -1 } else { 1 }),
                _ => Expr::from(if less { 2 } else { 0 }),
            }))
        }
        _ => None,
    })
}
/// The limit of a formula with I in it, for a real `x`: by its real and its imaginary part. Letters stand for real numbers.
pub fn complex_limit(cx: &mut Cx, f: &Expr, x: &Expr, to: &Expr, how: &[Expr]) -> Result<Option<Expr>, Stop> {
    // Cosines and sines of a growing argument have no limit together with what does not fall. A limit is found before this.
    let side = match is_up(to) {
        Some(true) => vec![Expr::fn2(sym::GREATER, x.clone(), Expr::from(0))],
        Some(false) => vec![Expr::fn2(sym::LESS, x.clone(), Expr::from(0))],
        None => vec![],
    };
    let Some(whole) = cx.quietly(&Expr::call("Assuming", vec![Expr::of(sym::AND, [side, vec![Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS))]].concat()), Expr::call("ComplexExpand", vec![Expr::call("ReIm", vec![f.clone()])])]), 200_000_000)? else { return Ok(None) };
    real_letters(cx, f, x)?;
    let Some([re, im]) = whole.args_if(sym::LIST) else { return Ok(None) };
    let i = Expr::sym("I");
    let mut at = vec![];
    for p in [re, im] {
        if p.contains(&i) || ["Re", "Im", "Arg", "ComplexExpand", "ReIm"].iter().any(|h| p.any(&mut |t| t.head_name() == Some(h))) {
            return Ok(None);
        }
        let ask = Expr::call("Limit", [vec![p.clone(), Expr::fn2(sym::RULE, x.clone(), to.clone())], how.to_vec()].concat());
        let v = cx.value(&ask)?;
        if v.any(&mut |t| t.head_name() == Some("Limit")) {
            return Ok(None);
        }
        at.push(v);
    }
    let ends = |v: &Expr| v.contains(&Expr::symbol(sym::INFINITY)) || v.is_sym("ComplexInfinity");
    let none = Expr::sym("Indeterminate");
    Ok(match (&at[0], &at[1]) {
        (a, b) if *a == none && *b == none || *a == none && !ends(b) || *b == none && !ends(a) => Some(none),
        (a, b) if *a == none || *b == none => None,
        (a, b) if !ends(b) => Some(if ends(a) { a.clone() } else { cx.value(&Expr::of(sym::PLUS, vec![a.clone(), times(vec![i, b.clone()])]))? }),
        (a, b) if !ends(a) => Some(cx.value(&times(vec![i, b.clone()]))?),
        _ => None,
    })
}
/// The limit of a sum of products for `x` to infinity, or to minus infinity.
pub fn limit(cx: &mut Cx, e: &Expr, x: &Expr, up: bool, needs: &mut Needs) -> Result<Option<Expr>, Stop> {
    let e = cx.value(&Expr::fn1(sym::EXPAND, e.clone()))?;
    let mut sum = vec![];
    for t in e.args_if(sym::PLUS).map_or(vec![e.clone()], |v| v.to_vec()) {
        let (mut falls, mut p, mut value) = (false, Some(Rat::zero()), Some(vec![]));
        for f in factors(&t) {
            match far(cx, &f, x, up, needs)? {
                None => return Ok(None),
                Some(Far::Is(v)) => {
                    if let Some(l) = &mut value {
                        l.push(v);
                    }
                }
                Some(Far::Bounded) => value = None,
                Some(Far::Power(q)) => {
                    p = p.map(|p| &p + &q);
                    value = None;
                }
                Some(Far::Falls) => falls = true,
            }
        }
        match (falls, p, value) {
            (true, ..) => {}
            (false, Some(p), _) if p.is_neg() => {}
            (false, _, Some(v)) => sum.push(times(v)),
            _ => return Ok(None),
        }
    }
    Ok(Some(Expr::of(sym::PLUS, sum)))
}
/// Continuous for every real `x`: made of polynomials, exponentials, sines, `Erf`, and `ArcTan` of a polynomial.
fn smooth(e: &Expr, x: &Expr) -> bool {
    let mut fine = true;
    e.visit(&mut |t| {
        if !t.contains(x) {
            return false;
        }
        fine &= match (t.head_sym(), t.args()) {
            (None, _) => t.is_atom(),
            (Some(sym::PLUS | sym::TIMES), _) => true,
            (Some(sym::POWER), [b, k]) => b.is(sym::E) || k.as_i64().is_some_and(|k| k >= 0),
            (Some(h), [_]) => matches!(h.name(), "Sin" | "Cos" | "Exp" | "Erf" | "Erfc" | "ArcTan" | "SinIntegral"),
            _ => false,
        };
        fine
    });
    fine
}
pub fn is_up(e: &Expr) -> Option<bool> {
    if e.is(sym::INFINITY) { Some(true) } else { e.args_if(sym::TIMES).filter(|t| t.len() == 2 && t[0].is_int(-1) && t[1].is(sym::INFINITY)).map(|_| false) }
}
/// Is it so for some numbers that satisfy the conditions? `None`: such numbers were found, but not the integral with them.
fn agrees(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr, v: &Expr, needs: &[Expr]) -> Result<Option<bool>, Stop> {
    let mut names: Vec<Expr> = [f, v, lo, hi].iter().flat_map(|e| e.variables()).filter(|y| y != x).collect();
    names.sort_by_key(|n| n.to_string());
    names.dedup();
    // What was supposed holds for the numbers as well: under a > 0 the integral is not asked about a = -3/2.
    let given = cx.value(&Expr::sym("$Assumptions"))?;
    let given: Needs = given.args_if(sym::AND).map_or(vec![given.clone()], |v| v.to_vec()).into_iter().filter(|c| { let v = c.variables(); !v.is_empty() && v.iter().all(|y| names.contains(y)) }).collect();
    let (mut good, mut fit) = (0, false);
    for try_ in [[(3, 2), (5, 3), (7, 4), (9, 5)], [(-3, 2), (5, 3), (-9, 4), (2, 5)], [(5, 2), (-1, 3), (4, 3), (-8, 5)], [(-7, 3), (-9, 4), (-5, 2), (-4, 3)], [(83, 2), (91, 3), (101, 4), (127, 3)]] {
        let put = |e: &Expr| names.iter().zip(try_.iter().cycle()).fold(e.clone(), |e, (y, (p, q))| e.subst_raw(y, &Expr::frac(*p, *q)));
        let mut holds = true;
        for c in needs.iter().chain(&given) {
            holds &= cx.value(&put(c))?.is(sym::TRUE);
        }
        // The large ones are for a > 20, and only there: E^(t^2 s^2/2) is beyond every machine number with them
        if !holds || fit && try_[0].0 == 83 {
            continue;
        }
        fit = true;
        cx.spend(1_000_000)?;
        let Some(want) = real(&put(v)) else { return Ok(Some(false)) };
        let (g, l, h) = (put(f), put(lo), put(hi));
        let Ok(have) = quod_numeric::ask::fading_wave(&g, x, &l, &h).filter(|r| r.is_ok()).unwrap_or_else(|| quod_numeric::ask::integrate(&g, x, &l, &h)) else { continue };
        if (want - have.value).abs() > 1e-6 * (1.0 + want.abs()) {
            return Ok(Some(false));
        }
        good += 1;
    }
    Ok(if good > 0 { Some(true) } else if fit { None } else { Some(false) })
}
/// c x^n E^(-a x^k): the factor, and the exponents.
fn gamma_form(cx: &mut Cx, f: &Expr, x: &Expr) -> Result<Option<(Expr, Expr, Option<(Expr, i64)>)>, Stop> {
    let (mut c, mut n, mut e) = (vec![], vec![Expr::from(0)], None);
    for t in factors(f) {
        if !t.contains(x) {
            c.push(t);
        } else if t == *x {
            n.push(Expr::from(1));
        } else {
            match t.args_if(sym::POWER) {
                Some([b, k]) if b == x && !k.contains(x) => n.push(k.clone()),
                Some([b, k]) if b.is(sym::E) && e.is_none() => {
                    // Only one term.
                    let Some((d, a)) = leading(cx, k, x)? else { return Ok(None) };
                    let rest = cx.value(&Expr::fn1(sym::EXPAND, Expr::fn2(sym::PLUS, k.clone(), neg(&times(vec![a.clone(), power(x, Expr::from(d))])))))?;
                    if rest.contains(x) {
                        return Ok(None);
                    }
                    c.push(power(&Expr::symbol(sym::E), rest));
                    e = Some((neg(&a), d));
                }
                _ => return Ok(None),
            }
        }
    }
    Ok(Some((times(c), cx.value(&Expr::of(sym::PLUS, n))?, e)))
}
/// c p(x) E^(-a x^2 + b x + d) over the whole line, with a polynomial p, and `a`: Sqrt[Pi/a] E^(b^2/(4 a) + d) times the
/// mean of p for a normal distribution with the mean b/(2 a) and the variance 1/(2 a).
fn bell(cx: &mut Cx, f: &Expr, x: &Expr) -> Result<Option<(Expr, Expr)>, Stop> {
    let (mut p, mut e) = (vec![], vec![]);
    for t in factors(f) {
        match t.args_if(sym::POWER) {
            Some([b, k]) if b.is(sym::E) => e.push(k.clone()),
            _ => p.push(t),
        }
    }
    let coefficients = |cx: &mut Cx, p: Expr| -> Result<Option<Vec<Expr>>, Stop> {
        let p = cx.value(&Expr::fn1(sym::EXPAND, p))?;
        let l = Expr::call("CoefficientList", vec![p.clone(), x.clone()]);
        Ok(if cx.value(&Expr::call("PolynomialQ", vec![p, x.clone()]))?.is(sym::TRUE) { cx.value(&l)?.args_if(sym::LIST).map(<[Expr]>::to_vec) } else { None })
    };
    let Some([d, b, a]) = coefficients(cx, Expr::of(sym::PLUS, e))?.and_then(|v| <[Expr; 3]>::try_from(v).ok()) else { return Ok(None) };
    let Some(p) = coefficients(cx, times(p))?.filter(|p| p.len() <= 20) else { return Ok(None) };
    let (a, two) = (cx.value(&neg(&a))?, Expr::from(2));
    let over = power(&times(vec![two, a.clone()]), Expr::from(-1));
    let mean = times(vec![b.clone(), over.clone()]);
    // The means of 1, x, x^2, ...: each from the two before
    let mut m = vec![Expr::from(1), mean.clone()];
    for k in 2..p.len() {
        m.push(cx.value(&Expr::fn2(sym::PLUS, times(vec![mean.clone(), m[k - 1].clone()]), times(vec![Expr::from(k as i64 - 1), over.clone(), m[k - 2].clone()])))?);
    }
    let sum = Expr::of(sym::PLUS, p.into_iter().zip(m).map(|(c, m)| times(vec![c, m])).collect());
    let top = Expr::fn2(sym::PLUS, times(vec![b.clone(), mean, Expr::frac(1, 2)]), d);
    let v = times(vec![power(&times(vec![Expr::symbol(sym::PI), power(&a, Expr::from(-1))]), Expr::frac(1, 2)), power(&Expr::symbol(sym::E), top), sum]);
    Ok(Some((cx.value(&Expr::call("Simplify", vec![v]))?, a)))
}
/// Where the integrand is the same for `a` and `-a`, what was found for `a > 0` holds for every `a` but 0, with `Abs[a]`.
fn either_sign(cx: &mut Cx, f: &Expr, ends: &[&Expr], mut v: Expr, mut needs: Needs) -> Result<(Expr, Needs), Stop> {
    for k in 0..needs.len() {
        let Some((up, y)) = needs[k].args_if(sym::GREATER).map(|a| (true, a)).or(needs[k].args_if(sym::LESS).map(|a| (false, a))).filter(|(_, a)| a[1].is_int(0) && a[0].as_sym().is_some()).map(|(u, a)| (u, a[0].clone())) else { continue };
        if ends.iter().any(|e| e.contains(&y)) || needs.iter().enumerate().any(|(j, c)| j != k && c.contains(&y)) {
            continue;
        }
        let turned = cx.value(&f.subst_raw(&y, &neg(&y)))?;
        if turned != *f && check::equal(&turned, f).is_none() {
            continue;
        }
        let size = Expr::fn1(sym::ABS, y.clone());
        v = cx.value(&v.subst_raw(&y, &if up { size } else { neg(&size) }))?;
        needs[k] = Expr::fn2(sym::UNEQUAL, y, Expr::from(0));
    }
    Ok((v, needs))
}
/// The integral of `f` over `x` from `lo` to `hi`, one of which is infinite or where `f` has a power with a name in it.
/// Without a name in it, it is `plain`, and others are asked first.
pub fn improper(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr, plain: bool) -> Result<Option<Found>, Stop> {
    let (from, to) = (is_up(lo), is_up(hi));
    if from == Some(true) || to == Some(false) || f.variables().iter().all(|y| y == x) != plain || plain && from.is_none() && to.is_none() {
        return Ok(None);
    }
    if from.is_some() || to.is_some() {
        // What does not depend on x stays outside: beside Sqrt[2 Pi] the checker would not see that a derivative is right
        let (inner, outer): (Vec<Expr>, Vec<Expr>) = factors(f).into_iter().partition(|t| t.contains(x));
        let (h, c) = (times(inner), times(outer));
        let r = integrate(&h, x, (quod_integrate::DEFAULT_BUDGET / 4).min(work::left() / 8));
        cx.spend(200)?;
        if let Outcome::Found(big) | Outcome::NotElementary { special_form: Some(big), .. } = r {
            let g = &big.antiderivative;
            if let Some(p) = check::derivative(g, x, &h).filter(|_| smooth(g, x)) {
                let mut needs = vec![];
                let mut ends = vec![];
                for (e, inf) in [(hi, to), (lo, from)] {
                    ends.push(match inf {
                        Some(up) => limit(cx, g, x, up, &mut needs)?,
                        None => Some(g.subst_raw(x, e)),
                    });
                }
                if let [Some(b), Some(a)] = &ends[..] {
                    let mut all = vec![];
                    needs.into_iter().for_each(|c| if !all.contains(&c) { all.push(c) });
                    let needs = all;
                    let v = cx.value(&Expr::call("Simplify", vec![times(vec![c, Expr::fn2(sym::PLUS, b.clone(), neg(a))])]))?;
                    // Two conditions that exclude each other would make this a statement about nothing.
                    if agrees(cx, f, x, lo, hi, &v, &needs)? == Some(false) {
                        return Ok(None);
                    }
                    for c in big.conditions.iter().chain(p.conditions()).filter(|c| !c.contains(x)) {
                        if !cx.case(c, &needs)?.is(sym::TRUE) {
                            cx.covers(c.clone())?;
                        }
                    }
                    let (v, needs) = either_sign(cx, f, &[lo, hi], v, needs)?;
                    needs.into_iter().try_for_each(|c| cx.covers(c))?;
                    return Ok(Some(Found::Weak(v, Basis::Certified)));
                }
            }
        }
    }
    if from.is_some() && to.is_some() {
        if let Some((v, a)) = bell(cx, f, x)? {
            let Some(needs) = positive(cx, &a)? else { return Ok(None) };
            if agrees(cx, f, x, lo, hi, &v, &needs)? != Some(true) {
                return Ok(None);
            }
            needs.into_iter().try_for_each(|c| cx.covers(c))?;
            return Ok(Some(Found::Weak(v, Basis::Sampled)));
        }
    }
    let Some((c, n, e)) = gamma_form(cx, f, x)? else { return Ok(None) };
    let next = cx.value(&Expr::fn2(sym::PLUS, n.clone(), Expr::from(1)))?;
    let (v, tests) = match (e, lo.is_int(0), to) {
        // Gamma[(n + 1)/k] / (k a^((n + 1)/k)), which is how Gamma is defined.
        (Some((a, k)), true, Some(true)) if k > 0 => {
            let s = times(vec![Expr::frac(1, k), next.clone()]);
            (times(vec![c, Expr::frac(1, k), Expr::call("Gamma", vec![s.clone()]), power(&a, neg(&s))]), vec![a, next])
        }
        (None, false, Some(true)) if from.is_none() => (times(vec![Expr::from(-1), c, power(lo, next.clone()), power(&next, Expr::from(-1))]), vec![lo.clone(), neg(&next)]),
        (None, true, None) => (times(vec![c, power(hi, next.clone()), power(&next, Expr::from(-1))]), vec![hi.clone(), next]),
        _ => return Ok(None),
    };
    let mut needs = vec![];
    for t in tests {
        match positive(cx, &t)? {
            Some(n) => needs.extend(n),
            None => return Ok(None),
        }
    }
    let v = cx.value(&v)?;
    if agrees(cx, f, x, lo, hi, &v, &needs)? != Some(true) {
        return Ok(None);
    }
    let (v, needs) = either_sign(cx, f, &[lo, hi], v, needs)?;
    needs.into_iter().try_for_each(|c| cx.covers(c))?;
    Ok(Some(Found::Weak(v, Basis::Sampled)))
}
