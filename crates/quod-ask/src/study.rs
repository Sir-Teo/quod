//! What can be said about a function of one variable, each statement with its own grade.
use crate::adapt::in_words;
use crate::found::*;
use crate::page::*;
use crate::{depth, Brain};
use quod_check as check;
use quod_engine::arith::{add, canon, div, i, infinity, mul, neg, s, sub, subst};
use quod_engine::{conditions, names, numeric, simplify as sp, solve};
use quod_expr::Expr;

// ---------- parts of the line ----------
fn holds(e: &Expr, x: &Expr, v: f64) -> Option<bool> {
    let at = |t: &Expr| if quod_engine::arith::is_infinite(t) { Some(f64::INFINITY) } else if quod_engine::arith::is_neg_infinity(t) { Some(f64::NEG_INFINITY) } else { numeric::at(t, x, v) };
    let a = e.args();
    match e.head_name() {
        Some("And") => a.iter().try_fold(true, |s, t| Some(s & holds(t, x, v)?)),
        Some("Or") => a.iter().try_fold(false, |s, t| Some(s | holds(t, x, v)?)),
        Some("Not") => holds(a.first()?, x, v).map(|b| !b),
        Some("Inequality") => a.windows(3).step_by(2).try_fold(true, |s, w| Some(s & compare(w[1].as_sym()?.name(), at(&w[0])?, at(&w[2])?)?)),
        Some(h) => a.windows(2).try_fold(true, |s, w| Some(s & compare(h, at(&w[0])?, at(&w[1])?)?)),
        None if e.is_sym("True") => Some(true),
        None if e.is_sym("False") => Some(false),
        None => None,
    }
}
fn compare(h: &str, a: f64, b: f64) -> Option<bool> {
    Some(match h {
        "Less" => a < b,
        "LessEqual" => a <= b,
        "Greater" => a > b,
        "GreaterEqual" => a >= b,
        "Equal" => a == b,
        "Unequal" => a != b,
        _ => return None,
    })
}
/// The part of the line that a condition such as x < -2 || x > 2 describes. None when it is not that simple.
pub fn number_line(e: &Expr) -> Option<Body> {
    let x = match &e.variables()[..] {
        [x] => x.clone(),
        _ => return None,
    };
    let mut ends: Vec<(f64, Expr)> = vec![];
    let mut plain = true;
    // The ends are the constants that x is compared with
    e.any(&mut |t| {
        if matches!(t.head_name(), Some("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal" | "Unequal" | "Inequality")) {
            for a in t.args() {
                match numeric::real(a) {
                    Some(v) if v.is_finite() => ends.push((v, a.clone())),
                    Some(_) => {}
                    None => plain &= *a == x || a.as_sym().is_some() || quod_engine::arith::is_infinite(a) || quod_engine::arith::is_neg_infinity(a),
                }
            }
        }
        false
    });
    if !plain || ends.is_empty() || ends.len() > 60 {
        return None;
    }
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    ends.dedup_by(|a, b| a.0 == b.0);
    let n = ends.len();
    let gap = |k: usize| match k {
        0 => ends[0].0 - 1.0,
        k if k == n => ends[n - 1].0 + 1.0,
        k => (ends[k - 1].0 + ends[k].0) / 2.0,
    };
    let mut out: Vec<Span> = vec![];
    let mut open: Option<Span> = None;
    let begin = |k: Option<usize>, closed| Span { from: k.map(|k| ends[k].0), from_text: k.map_or("-infinity".into(), |k| ends[k].1.to_string()), to: None, to_text: "infinity".into(), from_closed: closed, to_closed: false };
    for k in 0..=n {
        // the piece before the k-th end, then the end itself
        if holds(e, &x, gap(k))? {
            open.get_or_insert_with(|| begin(k.checked_sub(1), false));
        } else if let Some(mut s) = open.take() {
            // it stopped at the end before
            (s.to, s.to_text, s.to_closed) = (Some(ends[k - 1].0), ends[k - 1].1.to_string(), true);
            out.push(s);
        }
        if k < n {
            let here = holds(e, &x, ends[k].0)?;
            if let (false, Some(mut s)) = (here, open.take_if(|_| !here)) {
                (s.to, s.to_text, s.to_closed) = (Some(ends[k].0), ends[k].1.to_string(), false);
                out.push(s);
            }
            if here {
                open.get_or_insert_with(|| begin(Some(k), true));
            }
        }
    }
    out.extend(open);
    Some(Body::NumberLine(out))
}

// ---------- properties ----------
/// All real zeros of e, exactly, in order; None if it is not certain that these are all.
pub fn zeros(e: &Expr, x: &Expr) -> Option<Vec<Expr>> {
    // Powers like cos(x)^(1/x^2) lead to equations that take very long and have no exact solutions
    if !e.contains(x) || e.any(&mut |t| t.args_of("Power").is_some_and(|a| a[0].contains(x) && a[1].contains(x))) {
        return None;
    }
    let r = solve::exactly(&equals(e, &i(0)), x)?;
    if !r.complete || r.approx || r.everywhere {
        return None;
    }
    let mut v: Vec<(f64, Expr)> = vec![];
    for t in &r.roots {
        if !t.variables().is_empty() {
            return None;
        }
        let (re, im) = numeric::eval(t, &[]).map(|c| (c.re, c.im))?;
        if im.abs() < 1e-12 && defined(e, x, t) && numeric::at(e, x, re).is_none_or(|v| v.abs() < 1e-6 * (1.0 + re.abs()).powi(4)) {
            v.push((re, t.clone()));
        }
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-12);
    Some(v.into_iter().map(|t| t.1).collect())
}
fn list(v: &[Expr], x: &Expr) -> Piece {
    v.iter().map(|r| format!("{x} = {r}")).collect::<Vec<_>>().join(", ").into()
}
/// Conditions of the formula as typed that its tidy form no longer shows: x != 0 for x^3/x.
pub fn lost(f: &Expr, x: &Expr) -> Vec<Expr> {
    missing(f, &canon(f), x)
}
fn missing(f: &Expr, from: &Expr, x: &Expr) -> Vec<Expr> {
    let kept = conditions::conditions(&[from]);
    conditions::conditions(&[f]).into_iter().filter(|c| c.contains(x) && !kept.contains(c)).collect()
}
/// Is there a place where the formula as typed has no value and its simplified form has one?
pub fn narrower(f: &Expr, simple: &Expr, x: &Expr) -> bool {
    !missing(f, simple, x).is_empty()
}
/// Has the formula as typed a value here? A tidy form may have one where it has none.
fn defined(f: &Expr, x: &Expr, at: &Expr) -> bool {
    lost(f, x).iter().all(|c| {
        let c = subst(c, x, at);
        !c.is_sym("False") && c.args_of("Unequal").is_none_or(|p| numeric::real(&sub(&p[0], &p[1])).is_none_or(|v| v.abs() > 1e-12)) && (c.is_sym("True") || c.args_of("Unequal").is_some() || numeric::truth(&c, &[]) != Some(false))
    })
}
/// Where the formula has a real value.
pub fn domain(f: &Expr, x: &Expr) -> Option<(Piece, usize)> {
    let c = conditions::conditions(&[f]);
    let n = tried(f, x, &if c.is_empty() { s("True") } else { Expr::call("And", c.clone()) })?;
    Some((spelled(&c, x), n))
}
/// Compare a condition with where the formula has a real value, on a grid. The number of points, or None after a mismatch.
pub fn tried(f: &Expr, x: &Expr, cond: &Expr) -> Option<usize> {
    let mut n = 0;
    for k in -240..=240 {
        let v = k as f64 / 12.0;
        // The conditions of a formula are met or not at simple fractions, where both can be told apart
        let t = Expr::frac(k, 12);
        let said = cond.args_of("And").map_or(std::slice::from_ref(cond), |a| a).iter().try_fold(true, |s, c| {
            let c = subst(c, x, &t);
            let here = if c.is_sym("True") { true } else if c.is_sym("False") { false } else if let Some([a, b]) = c.args_of("Unequal") { numeric::real(&canon(&sub(a, b)))?.abs() > 1e-12 } else { numeric::truth(&c, &[])? };
            Some(s && here)
        })?;
        if said != numeric::at(f, x, v).is_some_and(f64::is_finite) {
            return None;
        }
        n += 1;
    }
    Some(n)
}
fn spelled(c: &[Expr], x: &Expr) -> Piece {
    match c {
        [] => "all real numbers".into(),
        [c] => c.into(),
        _ => {
            let e = Expr::call("And", c.to_vec());
            // One range is easier to read than its parts
            let r = quod_reals::budget::with_budget(20_000_000, || quod_reals::reduce::reduce(&e, std::slice::from_ref(x)));
            if r.status == quod_reals::answer::Status::Exact { (&r.result).into() } else { e.into() }
        }
    }
}
/// The values that f takes, for formulas that the decision method covers.
pub fn range(f: &Expr, x: &Expr) -> Option<(Piece, String, Expr)> {
    let y = if x.is_sym("y") { s("z") } else { s("y") };
    if f.any(&mut |t| t.head_name().is_some_and(|h| !matches!(h, "Plus" | "Times" | "Power" | "Abs"))) || f.any(&mut |t| t.args_of("Power").is_some_and(|a| a[1].as_rat().is_none())) {
        return None;
    }
    let mut all = lost(f, x);
    all.push(equals(&canon(f), &y));
    let e = Expr::call("Exists", vec![Expr::list(vec![x.clone()]), if all.len() == 1 { all.remove(0) } else { Expr::call("And", all) }]);
    let r = depth::reals(&e, || quod_reals::reduce::reduce(&e, std::slice::from_ref(&y)));
    (r.status == quod_reals::answer::Status::Exact).then(|| (if r.result.is_sym("True") { "all real numbers".into() } else { (&r.result).into() }, r.reason, r.result))
}
/// What a row is about, with the conditions its value holds under.
fn under(what: &str, v: &quod_bridge::reply::Reply) -> String {
    let c: Vec<String> = v.conditions.iter().map(|c| Piece::from(c).text).collect();
    let c: Vec<String> = c.iter().map(|t| if v.conditions.len() > 1 && t.contains(" or ") { format!("({t})") } else { t.clone() }).collect();
    if c.is_empty() { what.into() } else { format!("{what}, where {}", c.join(" and ")) }
}
pub fn properties(f: &Expr, x: &Expr, brain: &mut dyn Brain) -> Vec<Row> {
    let mut out = vec![];
    if let Some((d, _)) = domain(f, x) {
        out.push(Row::new("Domain", d, Grade::CHECKED).ask(format!("domain of {f}")));
    }
    if let Some((r, _, _)) = range(f, x) {
        out.push(Row::new("Range", r, Grade::EXACT).ask(format!("range of {f}")));
    }
    if let Some(z) = zeros(f, x) {
        out.push(Row::new("Real zeros", if z.is_empty() { "none".into() } else { list(&z, x) }, Grade::EXACT).ask(format!("solve {f} = 0")));
    } else if let Ok(a) = if lost(f, x).is_empty() { brain.answer(&call("Solve", &[&equals(f, &i(0)), x])) } else { Err(String::new()) } {
        if let Some(r) = a.result.as_ref().filter(|r| !names::is_unevaluated(r)) {
            out.push(Row::new(under("Zeros", &a), a.words.clone().map(Piece::from).or_else(|| crate::adapt::roots(&Some(a.question.clone()), r).map(|v| v.iter().map(|p| p.text.clone()).collect::<Vec<_>>().join(", ").into())).unwrap_or(r.into()), Grade::of(a.grade)).ask(format!("solve {f} = 0")));
        }
    }
    // x^2 sin(1/x) becomes 0 when 0 is put in, but it has no value there
    let at0 = Some(()).filter(|_| defined(f, x, &i(0)) && numeric::at(f, x, 0.0).is_some_and(f64::is_finite)).and_then(|_| brain.run(&subst(f, x, &i(0))).ok()).filter(|v| numeric::real(v).is_some_and(f64::is_finite));
    if let Some(v) = at0 {
        out.push(Row::new("Crosses the vertical axis at", &v, Grade::EXACT));
    }
    if let Some((word, g)) = symmetry(f, x) {
        out.push(Row::new("Symmetry", word, g));
    }
    if let Some((t, g)) = period(f, x) {
        out.push(Row::new("Repeats every", &t, g));
    }
    out
}
/// A condition as And, Or and relations of one difference to 0, all of them `<`, `<=` or `!=`.
fn links(c: &Expr) -> Expr {
    let a = c.args();
    match c.head_name() {
        Some(h @ ("And" | "Or")) => Expr::call(h, a.iter().map(links).collect()),
        Some("Inequality") => Expr::call("And", a.windows(3).step_by(2).map(|w| links(&Expr::apply(w[1].clone(), vec![w[0].clone(), w[2].clone()]))).collect()),
        Some(h @ ("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Unequal")) if a.len() == 2 => match h {
            "Greater" => call("Less", &[&sub(&a[1], &a[0])]),
            "GreaterEqual" => call("LessEqual", &[&sub(&a[1], &a[0])]),
            _ => call(h, &[&sub(&a[0], &a[1])]),
        },
        Some(h @ ("Less" | "LessEqual" | "Greater" | "GreaterEqual")) if a.len() > 2 => Expr::call("And", a.windows(2).map(|w| links(&Expr::call(h, w.to_vec()))).collect()),
        _ => c.clone(),
    }
}
/// Do two such conditions say the same, part by part?
fn same_set(a: &Expr, b: &Expr) -> bool {
    let (p, q) = (a.args(), b.args());
    a.head_name() == b.head_name() && p.len() == q.len() && match a.head_name() {
        Some("And" | "Or") => p.iter().all(|u| q.iter().any(|v| same_set(u, v))) && q.iter().all(|v| p.iter().any(|u| same_set(u, v))),
        Some("Less" | "LessEqual") => check::prove_equal(&p[0], &q[0]),
        Some("Unequal") => check::prove_equal(&p[0], &q[0]) || check::prove_equal(&p[0], &neg(&q[0])),
        _ => a == b,
    }
}
pub fn symmetry(f: &Expr, x: &Expr) -> Option<(&'static str, Grade)> {
    // What is left out of the line has to be mirrored as well: (x - 1)/(x - 1) is 1 on both sides, but not at 1
    let kept: Vec<Expr> = conditions::conditions(&[f]).into_iter().filter(|c| c.contains(x)).collect();
    let kept = Expr::call("And", kept);
    if !same_set(&links(&kept), &links(&subst(&kept, x, &neg(x)))) {
        return None;
    }
    let f = &canon(f);
    let m = subst(f, x, &neg(x));
    if let Some(p) = check::equal(&m, f) {
        return Some(("even: f(-x) = f(x), a mirror image in the vertical axis", Grade::exact_or_proved(&p)));
    }
    let p = check::equal(&m, &neg(f))?;
    Some(("odd: f(-x) = -f(x), unchanged by half a turn about the origin", Grade::exact_or_proved(&p)))
}
/// A period from the trigonometric parts, proved to be one. It need not be the shortest.
pub fn period(f: &Expr, x: &Expr) -> Option<(Expr, Grade)> {
    if !lost(f, x).is_empty() {
        return None;
    }
    let mut rates: Vec<quod_num::Rat> = vec![];
    let mut fits = true;
    f.any(&mut |t| {
        if let (Some(h), [u]) = (t.head_name(), t.args()) {
            if matches!(h, "Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc") && u.contains(x) {
                match sp::linear(u, x).and_then(|(a, _)| a.as_rat()) {
                    Some(a) if !a.is_zero() => rates.push(a.abs()),
                    _ => fits = false,
                }
            }
        }
        false
    });
    if !fits || rates.is_empty() {
        return None;
    }
    // 2π over the greatest common divisor of the rates; half of it may do as well
    let g = rates.iter().skip(1).fold(rates[0].clone(), |g, r| {
        let d = g.den() * r.den();
        quod_num::Rat::new(quod_num::Int::gcd(&(g.num() * r.den()), &(r.num() * g.den())), d)
    });
    let whole = canon(&div(&mul(&i(2), &pi()), &Expr::rat(g)));
    let half = canon(&mul(&whole, &Expr::frac(1, 2)));
    [half, whole].into_iter().find_map(|t| {
        let moved = quod_engine::simplify::simplify(&sp::trig_expand(&subst(f, x, &add(x, &t))));
        let p = check::equal(&moved, f).or_else(|| check::equal(&subst(f, x, &add(x, &t)), f))?;
        Some((t, Grade::exact_or_proved(&p)))
    })
}
/// Low, high and flat points: every zero of the derivative, told apart by the sign of the derivative on both sides.
pub struct Turn {
    pub x: Expr,
    pub y: Expr,
    pub kind: &'static str,
}
pub fn turns(f: &Expr, x: &Expr, brain: &mut dyn Brain) -> Option<Vec<Turn>> {
    let d = brain.run(&call("D", &[f, x])).ok()?;
    if !d.contains(x) {
        return Some(vec![]);
    }
    let z = zeros(&d, x)?;
    let (_, den) = sp::numden(&d);
    // The sign is tested halfway to the nearest place where it could change
    let mut stops: Vec<f64> = z.iter().filter_map(numeric::real).collect();
    if den.contains(x) {
        stops.extend(zeros(&den, x)?.iter().filter_map(numeric::real));
    }
    if d.any(&mut |t| matches!(t.head_name(), Some("Abs" | "Sign" | "Floor" | "Ceiling" | "Round"))) {
        return None;
    }
    let mut out = vec![];
    for r in z {
        let v = numeric::real(&r)?;
        if !defined(f, x, &r) {
            continue;
        }
        let y = brain.run(&subst(f, x, &r)).ok()?;
        numeric::real(&y).filter(|y| y.is_finite())?;
        let near = stops.iter().map(|t| (t - v).abs()).filter(|d| *d > 1e-9).fold(1.0, f64::min) / 2.0;
        let sign = |t: f64| numeric::at(&d, x, t).filter(|v| *v != 0.0).map(|v| v > 0.0);
        let kind = match (sign(v - near), sign(v + near)) {
            (Some(true), Some(false)) => "local maximum",
            (Some(false), Some(true)) => "local minimum",
            (Some(a), Some(b)) if a == b => "level point, neither high nor low",
            _ => return None,
        };
        out.push(Turn { x: r, y: neat(&y), kind });
    }
    Some(out)
}
pub fn inflections(f: &Expr, x: &Expr, brain: &mut dyn Brain) -> Option<Vec<(Expr, Expr)>> {
    let d = brain.run(&call("D", &[f, x])).ok()?;
    let t = turns(&d, x, brain)?;
    t.into_iter().filter(|t| t.kind.starts_with("local") && defined(f, x, &t.x)).map(|t| Some((t.x.clone(), neat(&brain.run(&subst(f, x, &t.x)).ok()?)))).collect()
}
pub fn asymptotes(f: &Expr, x: &Expr, brain: &mut dyn Brain) -> Vec<Row> {
    let mut out = vec![];
    let g = sp::together(f);
    let (n, d) = sp::numden(&g);
    let rational = !g.any(&mut |t| t.head_name().is_some_and(|h| !matches!(h, "Plus" | "Times" | "Power")) || t.args_of("Power").is_some_and(|a| a[1].as_i64().is_none()));
    if rational && d.contains(x) {
        if let Some(z) = zeros(&d, x) {
            let z: Vec<Expr> = z.into_iter().filter(|r| numeric::real(&subst(&n, x, r)).is_some_and(|v| v.abs() > 1e-12)).collect();
            if !z.is_empty() {
                out.push(Row::new("Vertical asymptotes", list(&z, x), Grade::EXACT));
            }
        }
    }
    let mut limit = |f: &Expr, to: &Expr| {
        let a = brain.answer(&call("Limit", &[f, &call("Rule", &[x, to])])).ok()?;
        a.result.clone().filter(|r| numeric::real(r).is_some_and(f64::is_finite)).map(|r| (r, Grade::of(a.grade)))
    };
    // The numerator has the higher degree: the values leave every line that lies flat, so there is no limit to look for.
    let grows = rational && sp::coeffs(&n, x).zip(sp::coeffs(&d, x)).is_some_and(|(p, q)| p.len() > q.len() && p.iter().chain(&q).all(|c| c.is_number()));
    let (up, down) = if grows { (None, None) } else { (limit(f, &infinity()), limit(f, &neg(&infinity()))) };
    match (&up, &down) {
        (Some((a, g)), Some((b, h))) if a == b => out.push(Row::new("Horizontal asymptote", equals(&s("y"), a), if g == h { *g } else { Grade::CHECKED })),
        _ => {
            for (l, side) in [(&up, "to the right"), (&down, "to the left")] {
                if let Some((a, g)) = l {
                    out.push(Row::new(format!("Horizontal asymptote {side}"), equals(&s("y"), a), *g));
                }
            }
        }
    }
    // A slanted line: the quotient of the division, when it is linear
    if rational && d.contains(x) && up.is_none() {
        if let (Some(p), Some(q)) = (sp::coeffs(&n, x), sp::coeffs(&d, x)) {
            if p.len() == q.len() + 1 && q.len() > 1 {
                let m = div(&p[p.len() - 1], &q[q.len() - 1]);
                let c = div(&sub(&p[p.len() - 2], &mul(&m, &q[q.len() - 2])), &q[q.len() - 1]);
                out.push(Row::new("Slanted asymptote", equals(&s("y"), &neat(&add(&mul(&m, x), &c))), Grade::EXACT));
            }
        }
    }
    out
}
pub fn shape(f: &Expr, x: &Expr, brain: &mut dyn Brain) -> Vec<Row> {
    let mut out = vec![];
    if let Some(t) = turns(f, x, brain) {
        for t in t.iter().take(12) {
            let mut k = t.kind.to_string();
            k[..1].make_ascii_uppercase();
            out.push(Row::new(k, point(&[t.x.clone(), t.y.clone()]), Grade::EXACT));
        }
    }
    if let Some(v) = inflections(f, x, brain) {
        out.extend(v.iter().take(12).map(|(a, b)| Row::new("Inflection point", point(&[a.clone(), b.clone()]), Grade::EXACT)));
    }
    out.extend(asymptotes(f, x, brain));
    out
}
pub fn calculus(f: &Expr, x: &Expr, brain: &mut dyn Brain) -> Vec<Row> {
    let mut out = vec![];
    let d = call("D", &[f, x]);
    if let Ok(a) = brain.answer(&d) {
        if let Some(r) = a.result.as_ref().filter(|r| !names::is_unevaluated(r)) {
            out.push(Row::new(under("Derivative", &a), r, Grade::of(a.grade)).ask(in_words(&d)));
        }
    }
    let n = call("Integrate", &[f, x]);
    let found = brain.answer(&n).ok().and_then(|a| Some((under("Integral, plus any constant", &a), a.result.clone().filter(|r| !names::is_unevaluated(r))?, Grade::of(a.grade))));
    let found = found.or_else(|| {
        let p = crate::depth::rescue(&n, brain)?.answer.filter(|p| p.conditions.is_empty())?;
        Some(("Integral, plus any constant".into(), p.value?, p.grade))
    });
    if let Some((label, r, g)) = found {
        out.push(Row::new(label, &r, g).ask(in_words(&n)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn line(t: &str) -> String {
        match number_line(&quod_expr::parse(t).unwrap()) {
            Some(Body::NumberLine(v)) => v.iter().map(|s| format!("{}{}, {}{}", if s.from_closed { '[' } else { '(' }, s.from_text, s.to_text, if s.to_closed { ']' } else { ')' })).collect::<Vec<_>>().join(" "),
            _ => "none".into(),
        }
    }
    #[test]
    fn spans() {
        for (e, want) in [
            ("x < -2 || x >= 2", "(-infinity, -2) [2, infinity)"),
            ("1 < x <= 3", "(1, 3]"),
            ("x == 2 || x > 5", "[2, 2] (5, infinity)"),
            ("x != 1", "(-infinity, 1) (1, infinity)"),
            ("x <= Sqrt[2] && x > 0", "(0, Sqrt[2]]"),
            ("x^2 < 2", "none"),
        ] {
            assert_eq!(line(e), want, "{e}");
        }
    }
}
