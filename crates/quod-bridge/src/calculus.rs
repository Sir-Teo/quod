//! Derivatives, integrals, limits, sums, decimals and equations: functions with an algorithm of their own around the search.
use crate::{claims, endless, pieces, products};
use crate::old::{ask, judge, search, step, R};
use quod_check as check;
use quod_engine::{arith::{canon, is_infinite}, numeric, settle::{zero, Zero}, solve::{one_form, real_only}};
use quod_expr::{sym, Expr, Sym};
use quod_integrate::{continuous_on, integrate, Antiderivative, Continuity, Outcome, Proof as Sure};
use quod_kernel::{attr::*, Basis, Case, Grade, Cx, Found, Function, Kind, Out, Span, Stop};
use quod_num::{work, Rat};

type F = Result<Found, Stop>;

/// `{x, ...}` with a name in front.
fn range(e: &Expr) -> Option<(&Expr, &[Expr])> {
    let v = e.args_if(sym::LIST)?;
    v.first().filter(|x| x.as_sym().is_some()).map(|x| (x, &v[1..]))
}
/// `e` with `y` in place of `x`, also in names that were given a formula in `x`: with `u := x^2`, `u` is `y^2` here.
pub fn renamed(cx: &Cx, e: &Expr, x: &Expr, y: &Expr) -> Expr {
    let named = e.any(&mut |t| t != x && t.as_sym().or(t.head_sym()).is_some_and(|s| !cx.is_built_in(s)));
    if named { Expr::call("Block", vec![Expr::list(vec![Expr::fn2(sym::SET, x.clone(), y.clone())]), e.clone()]) } else { e.subst_raw(x, y) }
}
/// The call in which every variable of a range is a name of its own, whatever value it has or is assumed to have outside,
/// and `x -> a` too.
fn own_names(cx: &mut Cx, a: &[Expr]) -> Result<Vec<Expr>, Stop> {
    let mut a = a.to_vec();
    for j in 1..a.len() {
        let of = |e: &Expr| range(e).filter(|r| !r.1.is_empty()).map(|r| r.0.clone()).or_else(|| e.args_if(sym::RULE).map(|r| r[0].clone()).filter(|x| x.as_sym().is_some_and(|s| !cx.is_built_in(s))));
        let Some(x) = of(&a[j]) else { continue };
        if cx.value(&x)? != x || a[j].len() == 3 && cx.assumes(&x) {
            let y = Expr::sym(&format!("{}'", x.as_sym().map_or("x", |s| s.name())));
            // The bounds of this range and of those before it are outside.
            let own = a[j].args().iter().enumerate().map(|(k, t)| if k == 0 { y.clone() } else { t.clone() }).collect();
            a[j] = a[j].with_args(own);
            (j + 1..a.len()).chain([0]).for_each(|k| a[k] = renamed(cx, &a[k], &x, &y));
        }
    }
    Ok(a)
}
/// `body` as one expression for all `x` of the range, or nothing, and then a note says why. Numbers in it that are equal
/// look equal then: `x^(Sqrt[3 + 2 Sqrt[2]] - 2 - Sqrt[2])` is `1/x`.
fn all_at_once(cx: &mut Cx, body: &Expr, x: &Expr, given: &[Expr], span: Span) -> Result<Option<Expr>, Stop> {
    Ok(one_formula(cx, body, x, given, span)?.map_err(|why| cx.note(why)).ok())
}
/// The same, or why there is none.
pub(crate) fn one_formula(cx: &mut Cx, body: &Expr, x: &Expr, given: &[Expr], span: Span) -> Result<Result<Expr, String>, Stop> {
    let mut r = cx.at_once(body, x, given, span)?;
    if let (Err(_), Span::Whole) = (&r, span) {
        // For whole numbers these questions can be written as arithmetic.
        let same = quod_engine::cases::spelled(body, x);
        if same != *body {
            r = cx.at_once(&same, x, given, span)?;
        }
    }
    Ok(r.map(|e| one_form(&e)))
}
/// `lo <= x <= hi`, as far as that is known.
pub(crate) fn between(x: &Expr, lo: &Expr, hi: &Expr) -> Vec<Expr> {
    let is = |h: Sym, e: &Expr| (numeric::real(e).is_some() && !is_infinite(e)).then(|| Expr::fn2(h, x.clone(), e.clone()));
    let forward = is_infinite(hi) || numeric::real(lo).zip(numeric::real(hi)).is_none_or(|(a, b)| a <= b);
    if forward { is(sym::GREATER_EQUAL, lo).into_iter().chain(is(sym::LESS_EQUAL, hi)).collect() } else { is(sym::GREATER_EQUAL, hi).into_iter().chain(is(sym::LESS_EQUAL, lo)).collect() }
}

// ---------- derivatives ----------
/// The derivative of a function of the table in its argument `k`, at `a`.
fn slope(cx: &Cx, h: Sym, a: &[Expr], k: usize) -> Option<Expr> {
    let d = quod_expr::parse(cx.slopes(h, a.len())?[k]).ok()?;
    (d.head_sym() == Some(sym::FUNCTION)).then(|| Expr::apply(d, a.to_vec()))
}
/// Has the engine no formula for the derivative of `h`? It has them for elementary functions and for Erf.
fn no_old_slope(h: Sym) -> bool {
    !quod_engine::names::known(h.name()) || matches!(h.name(), "Gamma" | "Factorial" | "Binomial")
}
fn derive(cx: &mut Cx, a: &[Expr]) -> F {
    let body = match a.get(1).map(|s| range(s).map_or(s, |r| r.0)).filter(|x| x.as_sym().is_some()) {
        // Taken for functions of a real variable, these have a slope; as functions of a complex one they have none.
        Some(x) if a[0].any(&mut |t| t.contains(x) && matches!(t.head_name(), Some("Conjugate" | "Re" | "Im" | "Arg"))) => {
            cx.need(Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS)))?;
            all_at_once(cx, &a[0], x, &[], Span::Line)?
        }
        Some(x) => all_at_once(cx, &a[0], x, &[], Span::Line)?,
        None => Some(cx.value(&a[0])?),
    };
    let Some(body) = body else { return Ok(Found::Nothing) };
    if body != a[0] {
        return Ok(Found::Again(Expr::of(sym::D, std::iter::once(body).chain(a[1..].iter().cloned()).collect())));
    }
    let f = &a[0];
    if a.len() > 2 {
        let inner = Expr::call("D", a[..2].to_vec());
        return Ok(Found::Again(Expr::call("D", [vec![inner], a[2..].to_vec()].concat())));
    }
    // D[f, {{x, y}}] is the list of the derivatives, and D[f, {{x, y}, 2}] the list of those of them.
    if let Some([v, n @ ..]) = a[1].args_if(sym::LIST).filter(|v| v.first().is_some_and(Expr::is_list) && v.len() < 3) {
        let xs = v.args().to_vec();
        let Some(n) = n.first().map_or(Some(1), |n| n.as_i64()).filter(|n| (0..=20).contains(n)) else { return Ok(Found::Nothing) };
        if n == 0 {
            return Ok(Found::Again(f.clone()));
        }
        fn each(f: &Expr, xs: &[Expr]) -> Expr {
            match f.args_if(sym::LIST) {
                Some(v) => Expr::list(v.iter().map(|f| each(f, xs)).collect()),
                None => Expr::list(xs.iter().map(|x| Expr::fn2(sym::D, f.clone(), x.clone())).collect()),
            }
        }
        let once = each(f, &xs);
        return Ok(Found::Again(if n == 1 { once } else { Expr::fn2(sym::D, once, Expr::list(vec![Expr::list(xs), Expr::from(n - 1)])) }));
    }
    let Some((x, n)) = a.get(1).map(|s| range(s).map_or((s.clone(), Some(1)), |(x, r)| (x.clone(), if let [n] = r { n.as_i64() } else { None }))) else { return Ok(Found::Nothing) };
    match n {
        Some(0) => return Ok(Found::Again(f.clone())),
        Some(1) if a[1].is_list() => return Ok(Found::Again(Expr::fn2(sym::D, f.clone(), x))),
        _ => {}
    }
    // The order of two derivatives of an unknown function does not matter, and the one of the names is always the same.
    if let (Some([g, y]), Some(1)) = (f.args_of("D"), n) {
        if y.as_sym().is_some() && x.to_string() < y.to_string() {
            return Ok(Found::Again(Expr::fn2(sym::D, Expr::fn2(sym::D, g.clone(), x), y.clone())));
        }
    }
    // Functions that only the table knows stand for themselves while the old rules are applied around them.
    let mut names: Vec<(Expr, Expr)> = vec![];
    f.visit(&mut |t| {
        let ours = t.contains(&x) && (moving(t, &x).is_some() || t.head_sym().is_some_and(|h| cx.slopes(h, t.len()).is_some() && no_old_slope(h)));
        if ours && !names.iter().any(|n| n.0 == *t) {
            names.push((t.clone(), Expr::apply(Expr::sym(&format!("\u{1}f{}", names.len())), vec![x.clone()])));
        }
        !ours
    });
    if let (false, Some(k @ 2..)) = (names.is_empty(), n) {
        let once = Expr::fn2(sym::D, f.clone(), x.clone());
        return Ok(Found::Again(Expr::fn2(sym::D, once, Expr::list(vec![x, Expr::from(k - 1)]))));
    }
    // Where cases meet there may be no slope.
    let hide = |only: bool| f.rebuild_with(&|t| names.iter().find(|n| n.0 == *t && !(only && moving(t, &x).is_none())).map(|n| n.1.clone()), &mut |t| t);
    for c in quod_engine::cases::derivatives(&hide(true), &[(x.clone(), n.unwrap_or(1) as u32)]).1 {
        quod_engine::conditions::tidy_condition(&c).into_iter().try_for_each(|c| cx.need(c))?;
    }
    let Some((v, said)) = ask(cx, "D", &[hide(false), a[1].clone()])? else { return Ok(Found::Nothing) };
    if names.is_empty() {
        // Terms may cancel once products are multiplied out.
        let v = Some(quod_engine::simplify::expand(&v)).filter(|w| v.head_sym() == Some(sym::PLUS) && w.leaves() < v.leaves()).unwrap_or(v);
        // `Conjugate'` and the like have no formula, and would be asked about again.
        if v.any(&mut |t| t.head().args_of("Derivative").is_some() && matches!(t.args(), [f] if f.as_sym().is_some_and(|s| cx.is_built_in(s)))) {
            return Ok(Found::Nothing);
        }
        if cx.explains() && n == Some(1) {
            cx.step(step(&quod_engine::diff::steps(f, &x)));
        }
        return judge(cx, "D", a, v, &said);
    }
    // The chain rule for each of them.
    let stuck = std::cell::Cell::new(false);
    let back = |t: &Expr| -> Option<Expr> {
        if let Some(n) = names.iter().find(|n| n.1 == *t) {
            return Some(n.0.clone());
        }
        let d = t.head();
        let g = d.args().first().filter(|_| d.head().head_name() == Some("Derivative"))?.clone();
        let call = &names.iter().find(|n| *n.1.head() == g)?.0;
        if let Some([t, lo, hi]) = moving(call, &x) {
            // What the ends add, and the slope under the integral sign.
            let (f, d) = (&call.args()[0], |e: &Expr| Expr::fn2(sym::D, e.clone(), x.clone()));
            let end = |e: &Expr, k: i64| if e.contains(&x) { Expr::of(sym::TIMES, vec![Expr::from(k), f.subst_raw(t, e), d(e)]) } else { Expr::from(0) };
            let under = if f.contains(&x) { Expr::fn2(sym::INTEGRATE, d(f), call.args()[1].clone()) } else { Expr::from(0) };
            return Some(Expr::of(sym::PLUS, vec![end(hi, 1), end(lo, -1), under]));
        }
        let h = call.head_sym()?;
        let terms: Option<Vec<Expr>> = (0..call.len()).filter(|j| call.args()[*j].contains(&x)).map(|j| {
            let u = &call.args()[j];
            let s = slope(cx, h, call.args(), j)?;
            Some(if *u == x { s } else { Expr::fn2(sym::TIMES, s, Expr::fn2(sym::D, u.clone(), x.clone())) })
        }).collect();
        stuck.set(stuck.get() || terms.is_none());
        Some(terms.map_or_else(|| t.clone(), |v| Expr::of(sym::PLUS, v)))
    };
    let v = v.rebuild_with(&back, &mut |t| t);
    if stuck.get() {
        return Ok(Found::Nothing);
    }
    let v = cx.value(&v)?;
    if let (Some(p), true) = (check::derivative(f, &x, &v), n == Some(1)) {
        return Ok(Found::Proved(v, p));
    }
    let agrees = n == Some(1) && slopes_agree(cx, f, &x, &v);
    Ok(Found::Weak(v, if agrees { Basis::Sampled } else { Basis::Unchecked }))
}
/// The range of an integral that has `x` in its ends or its integrand.
fn moving<'a>(e: &'a Expr, x: &Expr) -> Option<&'a [Expr; 3]> {
    let [_, r] = e.args_if(sym::INTEGRATE)? else { return None };
    r.args_if(sym::LIST)?.try_into().ok().filter(|r: &&[Expr; 3]| r[0] != *x && r[0].as_sym().is_some())
}
/// Does `d` agree with difference quotients of `f` at several points? Other variables get fixed values.
fn slopes_agree(cx: &Cx, f: &Expr, x: &Expr, d: &Expr) -> bool {
    let vars: Vec<Expr> = std::iter::once(x.clone()).chain(f.variables().into_iter().filter(|v| v != x)).collect();
    let Ok(p) = cx.compile(&[f.clone(), d.clone()], &vars) else { return false };
    let mut good = 0;
    for t in [0.37, 0.81, 1.43, 2.19, 3.31] {
        let at = |t: f64| {
            let v: Vec<f64> = vars.iter().enumerate().map(|(k, _)| if k == 0 { t } else { 0.3 + 0.41 * k as f64 }).collect();
            p.run(&v).filter(|v| v.iter().all(|y| y.is_finite()))
        };
        let h = 1e-4;
        // Two step widths cancel the first error term.
        let (Some(a), Some(b), Some(c), Some(e), Some(m)) = (at(t + h), at(t - h), at(t + 2.0 * h), at(t - 2.0 * h), at(t)) else { continue };
        let q = (8.0 * (a[0] - b[0]) - (c[0] - e[0])) / (12.0 * h);
        if (q - m[1]).abs() > 1e-6 * (1.0 + m[1].abs() + m[0].abs()) {
            return false;
        }
        good += 1;
    }
    good >= 2
}
/// `f'` as a function, where there is a formula for it.
fn primed(cx: &mut Cx, head: &Expr, a: &[Expr]) -> R {
    let (Some(n), [f]) = (head.args_of("Derivative"), a) else { return Ok(Out::Same) };
    let Some(n) = n.iter().map(|n| n.as_i64().filter(|n| (0..=50).contains(n))).collect::<Option<Vec<_>>>().filter(|n| !n.is_empty()) else { return Ok(Out::Same) };
    if n.iter().all(|n| *n == 0) {
        return Ok(Out::Eval(f.clone()));
    }
    if let (Some([range, d, more @ ..]), [n]) = (f.args_of("InterpolatingFunction"), &n[..]) {
        let n = n + more.first().and_then(Expr::as_i64).unwrap_or(0);
        return Ok(Out::Done(Expr::call("InterpolatingFunction", vec![range.clone(), d.clone(), n.into()])));
    }
    let xs: Vec<Expr> = (0..n.len()).map(|k| Expr::sym(&if k == 0 { "\u{1}x".to_string() } else { format!("\u{1}x{k}") })).collect();
    let call = Expr::apply(f.clone(), xs.clone());
    let known = f.as_sym().is_some_and(|s| cx.is_built_in(s));
    if !known && cx.as_body(&call, &xs)? == call {
        return Ok(Out::Same);
    }
    let by = xs.iter().zip(&n).filter(|x| *x.1 > 0).map(|(x, n)| Expr::list(vec![x.clone(), Expr::from(*n)]));
    let d = cx.as_body(&Expr::of(sym::D, std::iter::once(call).chain(by).collect()), &xs)?;
    if d.any(&mut |t| matches!(t.head_name(), Some("D" | "Derivative")) || t.head().head_name() == Some("Derivative")) {
        return Ok(Out::Same);
    }
    let d = xs.iter().enumerate().fold(d, |d, (k, x)| d.subst_raw(x, &Expr::fn1(sym::SLOT, Expr::from(k as i64 + 1))));
    Ok(Out::Eval(Expr::fn1(sym::FUNCTION, d)))
}

// ---------- integrals ----------
fn found(cx: &mut Cx, f: &Expr, x: &Expr, a: Antiderivative) -> F {
    a.conditions.into_iter().try_for_each(|c| cx.covers(c))?;
    if !a.jumps.is_empty() {
        let v: Vec<String> = a.jumps.iter().map(|j| format!("{j}")).collect();
        cx.note(format!("This formula jumps at {x} = {} although the integrand is continuous there, so do not subtract its values across that point.", v.join(", ")));
    }
    let v = a.antiderivative;
    Ok(match check::derivative(&v, x, f) {
        Some(p) => {
            cx.because(sym::INTEGRATE, Grade::Proved, "Differentiating the answer gives back the integrand, confirmed exactly by the checker");
            working(cx, f, x, &v);
            Found::Proved(v, p)
        }
        None => {
            if a.proof == Sure::ProvedWithDefinitions {
                cx.note("The derivative of this answer is the integrand, by the known derivatives of the special functions in it.");
            }
            Found::Weak(v, Basis::Sampled)
        }
    })
}
/// The rules that a person would use, where they lead to the same formula as the method that found it.
fn working(cx: &mut Cx, f: &Expr, x: &Expr, v: &Expr) {
    if !cx.explains() {
        return;
    }
    let (Some((w, s)), None) = work::limited(100_000_000, || quod_engine::integrate::integrate(f, x)) else { return };
    if canon(&w) == canon(v) {
        cx.step(step(&s));
    } else if check::equal(&w, v).is_some() {
        cx.step(step(&s));
        cx.step(step(&quod_engine::diff::Step::new("Write it in another way", w, v.clone(), vec![])));
    }
}
/// quod-integrate first. The budget is what is left of the meter, at most its own default. The integrand arrives as it was
/// typed: only here it is known that `x` runs over a range.
fn integral(cx: &mut Cx, a: &[Expr]) -> F {
    if let Some([o, p]) = a[a.len() - 1].args_if(sym::RULE).filter(|_| a.len() > 2) {
        if o.is_sym("Assumptions") {
            return Ok(Found::Again(Expr::call("Assuming", vec![p.clone(), Expr::call("Integrate", a[..a.len() - 1].to_vec())])));
        }
        if o.is_sym("GenerateConditions") || o.is_sym("PrincipalValue") && p.is(sym::FALSE) {
            return Ok(Found::Again(Expr::call("Integrate", a[..a.len() - 1].to_vec())));
        }
        if let (true, true, [x, lo, hi]) = (o.is_sym("PrincipalValue") && p.is(sym::TRUE), a.len() == 3, a[1].args_if(sym::LIST).unwrap_or_default()) {
            let (lo, hi) = (cx.value(lo)?, cx.value(hi)?);
            return Ok(match crate::families::principal(cx, &a[0], x, &lo, &hi)? { Some(v) => Found::Weak(v, Basis::Certified), None => Found::Nothing });
        }
        return cx.refuse(Kind::Unsupported, format!("Integrate does not know the option {}", o.text(60).0));
    }
    if let (2, Some((xs, region))) = (a.len(), crate::region::spec(&a[1])) {
        return crate::region::integral(cx, &a[0], &xs, &region);
    }
    if let (true, Some((f, xs, region))) = (a.len() > 2, crate::region::masked(cx, a)?) {
        return crate::region::integral(cx, &f, &xs, &region);
    }
    let mut now = own_names(cx, a)?;
    if a.len() > 2 {
        // The last variable is the innermost, and its integral is the integrand of the others.
        let inner = Expr::call("Integrate", vec![now[0].clone(), now[now.len() - 1].clone()]);
        return Ok(Found::Again(Expr::call("Integrate", [vec![inner], now[1..now.len() - 1].to_vec()].concat())));
    }
    now[1] = match range(&now[1]).filter(|r| !r.1.is_empty()).map(|(x, r)| (x.clone(), r.to_vec())) {
        Some((x, r)) => {
            let r = r.iter().map(|e| { let e = cx.with_assumed(e, &[])?; cx.value(&e) }).collect::<Result<Vec<_>, _>>()?;
            Expr::list(std::iter::once(x).chain(r).collect())
        }
        None => cx.value(&now[1])?,
    };
    let (x, given) = match now[1].args_if(sym::LIST) {
        Some([x, lo, hi]) => (x.clone(), between(x, lo, hi)),
        Some([x, ..]) => (x.clone(), vec![]),
        _ => (now[1].clone(), vec![]),
    };
    if x.as_sym().is_none() || is_infinite(&x) {
        return cx.refuse(Kind::Input, format!("{} is not a variable", x.text(60).0));
    }
    let ends = match now[1].args_if(sym::LIST) {
        Some([_, lo, hi]) => Some((lo.clone(), hi.clone())),
        _ => None,
    };
    let ends = ends.as_ref().map(|(p, q)| (p, q));
    if let Some(v) = pieces::mass(cx, &now[0], &x, ends)? {
        return Ok(Found::Again(v));
    }
    if let Some((lo, hi)) = ends {
        if let Some(v) = pieces::integral(cx, &now[0], &x, lo, hi, &given)? {
            return Ok(Found::Again(v));
        }
        if let Some(v) = pieces::corners(cx, &now[0], &x, lo, hi)? {
            return Ok(Found::Again(v));
        }
    }
    if ends.is_none_or(|(p, q)| p.as_rat().is_none() || q.as_rat().is_none()) && now[0].any(&mut |t| matches!(t.head_name(), Some("Floor" | "Ceiling" | "Mod")) && t.contains(&x)) {
        if let Some(v) = pieces::floors(cx, &now[0], &x, ends)? {
            return Ok(v);
        }
    }
    let span = if now[1].is_list() { Span::Interval } else { Span::Function };
    let Some(body) = all_at_once(cx, &now[0], &x, &given, span)? else { return Ok(Found::Nothing) };
    // The value at the step itself does not matter here.
    now[0] = body.rebuild_with(&|_| None, &mut |t| if t.head().is_sym("HeavisideTheta") && t.contains(&x) { Expr::call("UnitStep", t.args().to_vec()) } else { t });
    if now != a {
        // The same question with its parts worked out: a proof is about that one.
        return Ok(Found::Again(Expr::call("Integrate", now)));
    }
    if a[0].any(&mut |t| t.head_sym() == Some(sym::INTEGRATE)) {
        return Ok(Found::Nothing);
    }
    let f = &a[0];
    if let Some((x, r)) = range(&a[1]) {
        let [lo, hi] = r else { return cx.refuse(Kind::Input, "A definite integral needs a range such as {x, 0, 1}") };
        return definite(cx, a, f, x, lo, hi);
    }
    let x = a[1].args_if(sym::LIST).and_then(|r| r.first()).unwrap_or(&a[1]);
    if x.as_sym().is_none() {
        return cx.refuse(Kind::Input, format!("{} is not a variable", x.text(60).0));
    }
    // x |x|/2 says more than a quotient with x below, which has no value at 0.
    if quod_engine::cases::has(f, x) && !quod_engine::cases::chooses(f, x) {
        if let r @ Found::Proved(..) = search(cx, "Integrate", a)? {
            return Ok(r);
        }
    }
    let r = integrate(f, x, quod_integrate::DEFAULT_BUDGET.min(work::left() / 4));
    cx.spend(200)?;
    let none = match r {
        Outcome::Found(v) => return found(cx, f, x, v),
        Outcome::NotElementary { reason, special_form } => {
            cx.note(reason);
            if let Some(v) = special_form {
                return found(cx, f, x, v);
            }
            true
        }
        Outcome::GaveUp { .. } => false,
    };
    let r = search(cx, "Integrate", a)?;
    // The old rules know no theorem. An elementary answer against one would be an error somewhere, and is not shown.
    if let (true, Found::Weak(..)) = (none, &r) {
        return Ok(Found::Nothing);
    }
    if let Found::Proved(v, _) | Found::Weak(v, _) = &r {
        working(cx, f, x, v);
    }
    Ok(r)
}
fn definite(cx: &mut Cx, a: &[Expr], f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> F {
    if lo != hi && ![lo, hi].iter().any(|e| e.any(&mut |t| t.is(sym::INFINITY) || t.is(sym::COMPLEX_INFINITY) || t.is(sym::INDETERMINATE))) {
        if let Some(v) = by_ends(cx, f, x, lo, hi)? {
            return Ok(v);
        }
    }
    if let Some(v) = crate::improper::improper(cx, f, x, lo, hi, false)? {
        return Ok(v);
    }
    if let Some(v) = endless::over_line(cx, f, x, lo, hi)? {
        return Ok(v);
    }
    // A quotient of polynomials between two numbers is a matter of its antiderivative. Otherwise the families may use a
    // part of the time, and what comes after them has the rest
    let bounded = ![lo, hi].iter().any(|e| e.any(&mut |t| t.is(sym::INFINITY)));
    let rational = !f.any(&mut |t| t.contains(x) && t != x && !t.is_atom() && !matches!(t.head_sym(), Some(sym::PLUS | sym::TIMES)) && !t.args_if(sym::POWER).is_some_and(|p| p[1].as_i64().is_some()));
    let take = |cx: &mut Cx, part: u64, how: fn(&mut Cx, &Expr, &Expr, &Expr, &Expr) -> Result<Option<crate::families::Closed>, Stop>| -> Result<Option<Found>, Stop> {
        let ran = work::within(work::Limits { units: Some(work::left() / 3 * part), ..Default::default() }, || how(cx, f, x, lo, hi));
        cx.spend(0)?;
        let Some(v) = (if ran.why.is_some() { None } else { ran.value? }) else { return Ok(None) };
        if v.needs.iter().any(|c| cx.decide(c) == Some(false)) { return Ok(None); }
        v.needs.into_iter().try_for_each(|c| cx.covers(c))?;
        cx.note(v.how);
        Ok(Some(Found::Weak(v.value, Basis::Certified)))
    };
    if !(bounded && rational) {
        if let Some(v) = take(cx, 1, crate::families::closed)? { return Ok(v); }
    }
    // A power of x beside one of E: where the search ends in a decimal value, the Gamma function has a formula
    let (e, rest): (Vec<&Expr>, Vec<&Expr>) = f.args_if(sym::TIMES).unwrap_or_default().iter().partition(|t| t.args_if(sym::POWER).is_some_and(|p| p[0].is(sym::E)));
    if !e.is_empty() && rest.iter().any(|t| t.contains(x)) {
        if let Some(v) = crate::improper::improper(cx, f, x, lo, hi, true)? {
            return Ok(v);
        }
    }
    if let Some(v) = take(cx, 2, crate::families::divided)? { return Ok(v); }
    Ok(match search(cx, "Integrate", a)? {
        // What was proved is that an antiderivative was differentiated back and has these values at the ends. That it is
        // continuous between them comes from interval arithmetic, not from the checker.
        Found::Proved(v, p) => {
            p.conditions().iter().try_for_each(|c| cx.covers(c.clone()))?;
            Found::Weak(v, Basis::Certified)
        }
        r => r,
    })
}
/// Made of functions that have a value and a derivative for every complex number.
fn entire(e: &Expr, x: &Expr) -> bool {
    let mut fine = true;
    e.visit(&mut |t| {
        if !t.contains(x) {
            return false;
        }
        fine &= match (t.head_sym(), t.args()) {
            (None, _) => t.is_atom(),
            (Some(sym::PLUS | sym::TIMES), _) => true,
            (Some(sym::POWER), [b, k]) => k.as_i64().is_some_and(|k| k >= 0) || b.is(sym::E) || b.as_rat().is_some_and(|b| !b.is_zero() && !b.is_neg()),
            (Some(h), [_]) => matches!(h.name(), "Sin" | "Cos" | "Sinh" | "Cosh" | "Exp" | "Erf" | "Erfc" | "Erfi" | "SinIntegral" | "FresnelS" | "FresnelC"),
            _ => false,
        };
        fine
    });
    fine
}
/// F(q) - F(p), if F is proved to be an antiderivative and shown to be continuous from p to q.
fn by_ends(cx: &mut Cx, f: &Expr, x: &Expr, p: &Expr, q: &Expr) -> Result<Option<Found>, Stop> {
    let (Outcome::Found(big) | Outcome::NotElementary { special_form: Some(big), .. }) = integrate(f, x, (quod_integrate::DEFAULT_BUDGET / 4).min(work::left() / 8)) else { return Ok(None) };
    cx.spend(200)?;
    let Some(proof) = check::derivative(&big.antiderivative, x, f) else { return Ok(None) };
    if !entire(&big.antiderivative, x) {
        let around = |e: &Expr| e.as_rat().map(|r| (r.clone(), r)).or_else(|| {
            let b = numeric::ball_const(e, 64)?;
            let unit = Rat::from(2).pow(-64);
            Some((&Rat::from(b.lo()) * &unit, &Rat::from(b.hi()) * &unit))
        });
        let (Some(a), Some(b)) = (around(p), around(q)) else { return Ok(None) };
        if !matches!(continuous_on(&big.antiderivative, x, &a.0.clone().min(b.0.clone()), &a.1.max(b.1)), Continuity::Proved) {
            return Ok(None);
        }
    }
    cx.spend(200)?;
    let end = |r: &Expr| big.antiderivative.subst_raw(x, r);
    let raw = Expr::fn2(sym::PLUS, end(q), Expr::fn2(sym::TIMES, Expr::from(-1), end(p)));
    let v = cx.value(&raw)?;
    if v.any(&mut |t| t.is_sym("Indeterminate") || t.is_sym("ComplexInfinity") || t.is_sym("Infinity")) {
        return Ok(None);
    }
    // Conditions about the variable are settled by the continuity; others stay.
    for c in big.conditions.iter().chain(proof.conditions()).filter(|c| !c.contains(x)) {
        cx.covers(c.clone())?;
    }
    // A shorter form, if it is certain to be the same number.
    let v = ask(cx, "Simplify", std::slice::from_ref(&v))?.map(|s| s.0).filter(|s| s.leaves() < v.leaves() && check::equal(&v, s).is_some()).unwrap_or(v);
    cx.because(sym::INTEGRATE, Grade::Certified, format!("The antiderivative {} was proved, and it has no jump between the ends", big.antiderivative.text(200).0));
    Ok(Some(Found::Weak(v, Basis::Certified)))
}
/// The integral with t = x^k, where Sin or Cos of c x^k is what makes it hard.
fn waves(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> Result<Option<Found>, Stop> {
    let mut k: Option<Expr> = None;
    f.visit(&mut |t| {
        if let (Some("Sin" | "Cos"), [u]) = (t.head_name(), t.args()) {
            u.visit(&mut |p| { if let Some([b, e]) = p.args_if(sym::POWER) { if b == x && e.as_rat().is_some() && k.is_none() { k = Some(e.clone()); } } true });
        }
        true
    });
    let (Some(k), Some(a)) = (k, crate::tool::value_of(cx, lo)?) else { return Ok(None) };
    let (Some(p), true) = (k.as_rat(), a >= 0.0) else { return Ok(None) };
    let u = Expr::sym("\u{1}u");
    let with = &[("ff", f), ("xx", x), ("uu", &u), ("kk", &k)];
    let Some(g) = crate::tool::found(cx, "Simplify[PowerExpand[(ff /. xx -> uu^(1/kk)) uu^(1/kk - 1)/Abs[kk]]]", with)? else { return Ok(None) };
    let down = p.to_f64() < 0.0;
    let mut ends = vec![];
    for e in [lo, hi] {
        ends.push(if e.is_int(0) && down { Expr::symbol(sym::INFINITY) } else if e.is(sym::INFINITY) && down { Expr::from(0) } else if e.is(sym::INFINITY) { e.clone() } else { cx.value(&Expr::fn2(sym::POWER, e.clone(), k.clone()))? });
    }
    if down { ends.reverse(); }
    let r = match crate::decimals::quadrature(cx, &g, &u, &ends[0], &ends[1]) { Ok(Some(r)) => Ok(r), _ => search(cx, "NIntegrate", &[g, Expr::list(vec![u, ends[0].clone(), ends[1].clone()])]) };
    Ok(match r { Ok(v @ (Found::Weak(..) | Found::Proved(..))) => Some(v), _ => None })
}
fn quadrature(cx: &mut Cx, a: &[Expr]) -> F {
    let (a, digits) = crate::numbers::precision(cx, &crate::numbers::without_hints(a))?;
    if a.len() < 2 {
        return cx.refuse(Kind::Input, "NIntegrate needs a range such as {x, 0, 1}");
    }
    if let (2, Some((xs, region))) = (a.len(), crate::region::spec(&a[1])) {
        let Some(ps) = crate::region::pieces(cx, &region, &xs)? else { return Ok(Found::Nothing) };
        return crate::region::decimals(cx, &a[0], &ps, &xs);
    }
    let a = own_names(cx, &a)?;
    if a.len() > 2 {
        let mut v = vec![];
        for r in &a[1..] {
            let Some((x, [lo, hi])) = range(r) else { return cx.refuse(Kind::Input, "Every variable of NIntegrate needs a range such as {x, 0, 1}") };
            v.push((x.clone(), lo.clone(), hi.clone()));
        }
        let xs: Vec<Expr> = v.iter().map(|v| v.0.clone()).collect();
        return crate::region::decimals(cx, &a[0], &[crate::region::boxed(v)], &xs);
    }
    let Some((x, [lo, hi])) = range(&a[1]).map(|(x, r)| (x.clone(), r)) else { return cx.refuse(Kind::Input, "NIntegrate needs a range such as {x, 0, 1}") };
    let (lo, hi) = (cx.value(lo)?, cx.value(hi)?);
    let Some(f) = all_at_once(cx, &a[0], &x, &between(&x, &lo, &hi), Span::Interval)? else { return Ok(Found::Nothing) };
    if let Some(n) = digits {
        return crate::numbers::sharp(cx, &f, &x, &lo, &hi, n);
    }
    let mut worth = |f: &Expr| match crate::decimals::quadrature(cx, f, &x, &lo, &hi)? {
        Some(v) => Ok(v),
        None => match search(cx, "NIntegrate", &[f.clone(), Expr::list(vec![x.clone(), lo.clone(), hi.clone()])]) {
            // Functions that only the table knows, such as BesselJ
            Ok(Found::Nothing) | Err(Stop::Refuse(_)) if f.any(&mut |t| t.contains(&x) && t.head_sym().is_some_and(|h| !matches!(h, sym::PLUS | sym::TIMES | sym::POWER)) && t.len() > 1) => {
                let xs = [x.clone()];
                crate::region::decimals(cx, f, &[crate::region::boxed(vec![(x.clone(), lo.clone(), hi.clone())])], &xs)
            }
            // A tail such as 1/(x Log[x]^2) is seen on the scale of the logarithm
            Err(Stop::Refuse(r)) if hi.is(sym::INFINITY) && f.any(&mut |t| t.head_name() == Some("Log")) && crate::tool::value_of(cx, &lo)?.is_some_and(|v| v > 0.0) => {
                let u = Expr::sym("\u{1}u");
                let g = crate::tool::found(cx, "Simplify[PowerExpand[(ff /. xx -> E^uu) E^uu]]", &[("ff", f), ("xx", &x), ("uu", &u)])?;
                let from = cx.value(&Expr::fn1(sym::LOG, lo.clone()))?;
                let v = match g { Some(g) => search(cx, "NIntegrate", &[g, Expr::list(vec![u, from, hi.clone()])]), None => Ok(Found::Nothing) };
                match v { Ok(v @ (Found::Weak(..) | Found::Proved(..))) => Ok(v), _ => Err(Stop::Refuse(r)) }
            }
            // Sin[1/x] near 0 and Sin[x^2] far out: with the power as the letter the waves are even
            Err(Stop::Refuse(r)) => match waves(cx, f, &x, &lo, &hi)? { Some(v) => Ok(v), None => Err(Stop::Refuse(r)) },
            r => r,
        },
    };
    let r = worth(&f)?;
    // What is above and below the axis may cancel. But a function that only looks like 0 because its values are too small
    // for machine numbers, or because it is not 0 between two of the points alone, has no integral that is 0.
    let zero = |r: &Found| matches!(r, Found::Weak(v, _) if v.as_real().is_some_and(|v| v.abs() < f64::MIN_POSITIVE) || v.is_int(0));
    if zero(&r) && !f.is_int(0) && f.as_real() != Some(0.0) && zero(&worth(&Expr::call("Abs", vec![f]))?) {
        return cx.refuse(Kind::Undefined, "All values of this function that were tried are too close to 0 for machine numbers, so its integral cannot be told from 0");
    }
    Ok(r)
}

// ---------- limits, series, sums ----------
fn limit(cx: &mut Cx, a: &[Expr]) -> F {
    if a.len() < 2 {
        return Ok(Found::Nothing);
    }
    let mut now = own_names(cx, a)?;
    for e in &mut now[1..] {
        *e = cx.with_assumed(e, &[])?;
        *e = cx.value(e)?;
    }
    if let (Some(v), false) = (now[0].args_if(sym::LIST), now[1..].iter().any(|x| x.is_list())) {
        let all = v.iter().map(|f| Expr::call("Limit", [vec![f.clone()], now[1..].to_vec()].concat())).collect();
        return Ok(Found::Again(Expr::list(all)));
    }
    if now.iter().any(|x| x.is_list()) {
        return Ok(if now == a { Found::Nothing } else { Found::Again(Expr::call("Limit", now)) });
    }
    match now[1].args_if(sym::RULE) {
        Some([x, _]) => {
            x.args_if(sym::LIST).unwrap_or(std::slice::from_ref(x)).iter().try_for_each(|x| unknown(cx, x))?;
            if x.as_sym().is_some() {
                let Some(body) = all_at_once(cx, &now[0], &x.clone(), &[], Span::Near)? else { return Ok(Found::Nothing) };
                now[0] = body;
            } else if x.is_list() {
                return crate::several::limit(cx, &now);
            }
        }
        _ => now[0] = cx.value(&now[0])?,
    }
    if now != a {
        return Ok(Found::Again(Expr::call("Limit", now)));
    }
    if let Some(o) = a.get(2) {
        match o.args_if(sym::RULE) {
            Some([n, p]) if n.is_sym("Assumptions") => return Ok(Found::Again(Expr::call("Assuming", vec![p.clone(), Expr::call("Limit", a[..2].to_vec())]))),
            Some([n, d]) if n.is_sym("Direction") && (matches!(d.as_str(), Some("FromAbove" | "FromBelow" | "TwoSided" | "Reals")) || d.is_sym("FromAbove") || d.is_sym("FromBelow") || d.is_int(1) || d.is_int(-1) || d.is(sym::REALS)) => {}
            _ => return cx.refuse(Kind::Unsupported, format!("Limit does not know what to do with {}", o.text(60).0)),
        }
    }
    let mut found = search(cx, "Limit", a)?;
    let mut other = None;
    if let (Found::Weak(v, _) | Found::Proved(v, _), Some([x, to])) = (&found, a[1].args_if(sym::RULE)) {
        other = crate::forms::contradicted(cx, &a[0], x, to, a.get(2), v)?;
        if other.is_some() { found = Found::Nothing; }
    }
    // What depends on the sign of a letter: the limit of ArcTan[k x] with k > 0
    if let (Found::Nothing, Some([x, to])) = (&found, a[1].args_if(sym::RULE)) {
        let mut needs = vec![];
        if let Some(up) = crate::improper::is_up(to) {
            if let Some(v) = crate::improper::limit(cx, &a[0], x, up, &mut needs)? {
                needs.into_iter().try_for_each(|c| cx.covers(c))?;
                return Ok(Found::Weak(v, Basis::Certified));
            }
        }
        if a[0].contains(&Expr::sym("I")) {
            if let Some(v) = crate::improper::complex_limit(cx, &a[0], x, to, &a[2..])? {
                cx.because(Sym::new("Limit"), Grade::Checked, "Found from the limits of the real and of the imaginary part");
                return Ok(Found::Weak(v, Basis::Sampled));
            }
        }
        if a.len() == 2 {
            match crate::forms::limit(cx, &a[0], x, to)? { Found::Nothing => {} v => return Ok(v) }
        }
    }
    if let Some(why) = other { return cx.refuse(Kind::Undefined, why); }
    Ok(found)
}
fn expansion(cx: &mut Cx, a: &[Expr]) -> F {
    if a.len() > 2 {
        return crate::forms::several(cx, a);
    }
    let Some([x, _, _]) = a[1].args_if(sym::LIST) else { return cx.refuse(Kind::Input, "Write series as Series[f, {x, a, n}]") };
    unknown(cx, x)?;
    if x.as_sym().is_some() {
        let Some(body) = all_at_once(cx, &a[0], x, &[], Span::Near)? else { return Ok(Found::Nothing) };
        if body != a[0] {
            return Ok(Found::Again(Expr::call("Series", vec![body, a[1].clone()])));
        }
    }
    let r = search(cx, "Series", a)?;
    if let (Found::Nothing, [_, at, n]) = (&r, a[1].args()) {
        if let Some(n) = n.as_i64() {
            let at = cx.value(at)?;
            if let Some(v) = crate::forms::series(cx, &a[0], x, &at, n)? {
                return Ok(Found::Weak(v, Basis::Sampled));
            }
        }
    }
    Ok(r)
}
/// More terms than this are not worked out one by one.
const TERMS: i128 = 10_000_000;
/// Sums and products over a range that is not a short run of whole numbers, and several ranges.
fn add_up(cx: &mut Cx, name: &str, a: &[Expr]) -> F {
    if let Some([o, v]) = a[a.len() - 1].args_if(sym::RULE).filter(|_| a.len() > 2) {
        if o.is_sym("Assumptions") {
            return Ok(Found::Again(Expr::call("Assuming", vec![v.clone(), Expr::call(name, a[..a.len() - 1].to_vec())])));
        }
        return match (name, v.as_str(), a[1].args_if(sym::LIST)) {
            ("Sum", Some("Abel"), Some([k, lo, hi])) if o.is_sym("Regularization") && a.len() == 3 => { let (lo, hi) = (cx.value(lo)?, cx.value(hi)?); crate::forms::abel(cx, &a[0], k, &lo, &hi) }
            _ => cx.refuse(Kind::Unsupported, format!("{name} does not know the option {}. It knows Regularization -> \"Abel\" for one range", o.text(60).0)),
        };
    }
    if a.len() > 2 {
        // The last range is the innermost, and may use the variables of the others.
        let inner = Expr::call(name, vec![a[0].clone(), a[a.len() - 1].clone()]);
        return Ok(Found::Again(Expr::call(name, [vec![inner], a[1..a.len() - 1].to_vec()].concat())));
    }
    let typed = a;
    let a = own_names(cx, a)?;
    let Some((k, r)) = range(&a[1]).map(|(k, r)| (k.clone(), r.to_vec())) else { return cx.refuse(Kind::Input, format!("{name} needs a range such as {{k, 1, n}}")) };
    let r: Vec<Expr> = r.iter().map(|x| cx.value(x)).collect::<Result<_, _>>()?;
    let (lo, hi) = match &r[..] {
        [hi] => (Expr::from(1), hi.clone()),
        [lo, hi] => (lo.clone(), hi.clone()),
        [lo, hi, step] if step.as_i64().is_some_and(|s| s > 0) => {
            // Every `step`-th number: counted from 0 the steps are 1.
            let n = Expr::call("Floor", vec![Expr::call("Divide", vec![Expr::call("Subtract", vec![hi.clone(), lo.clone()]), step.clone()])]);
            let at = Expr::fn2(sym::PLUS, lo.clone(), Expr::fn2(sym::TIMES, step.clone(), k.clone()));
            let n = cx.value(&n)?;
            return Ok(Found::Again(Expr::call(name, vec![a[0].subst_raw(&k, &at), Expr::list(vec![k, Expr::from(0), n])])));
        }
        _ => return cx.refuse(Kind::Unsupported, format!("{name} works with ranges in steps of 1")),
    };
    let whole = lo.as_i64().zip(hi.as_i64());
    if is_infinite(&lo) && !is_infinite(&hi) {
        // Counted from the other end.
        let back = |e: &Expr| Expr::fn2(sym::TIMES, Expr::from(-1), e.clone());
        return Ok(Found::Again(Expr::call(name, vec![a[0].subst_raw(&k, &back(&k)), Expr::list(vec![k, back(&hi), back(&lo)])])));
    }
    if whole.is_none() && !is_infinite(&hi) {
        // From 1/2 to Pi: the index goes up in steps of 1 as long as it is not above the end.
        let far = cx.value(&Expr::call("Subtract", vec![hi.clone(), lo.clone()]))?;
        let steps = if far.variables().is_empty() { cx.value(&Expr::call("Floor", vec![far]))? } else { far };
        if steps.as_i64().is_some() {
            let at = Expr::fn2(sym::PLUS, lo.clone(), k.clone());
            return Ok(Found::Again(Expr::call(name, vec![a[0].subst_raw(&k, &at), Expr::list(vec![k, Expr::from(0), steps])])));
        }
    }
    // Fibonacci numbers are powers of the golden ratio. The formula is compared with the first terms
    let golden = |t: &Expr| matches!(t.head_name(), Some("Fibonacci" | "LucasL")) && t.len() == 1 && t.contains(&k);
    if name == "Sum" && hi.is(sym::INFINITY) && a[0].any(&mut |t| golden(t)) {
        if let Some(v) = crate::forms::golden(cx, &a[0], &k, &lo)? { return Ok(Found::Weak(v, Basis::Sampled)); }
    }
    // (2 k + 1)!! = (2 k + 1)!/(2^k k!)
    let twice = |u: &Expr| quod_engine::simplify::simplify(&quod_engine::simplify::expand(&Expr::call("Subtract", vec![u.clone(), Expr::fn2(sym::TIMES, 2.into(), k.clone())]))).as_i64();
    let single = a[0].rebuild_with(&|_| None, &mut |t| match t.args_of("Factorial2").map(|u| (&u[0], twice(&u[0]))) {
        Some((_, Some(0))) => crate::tool::put("2^kk kk!", &[("kk", &k)]),
        Some((_, Some(1))) => crate::tool::put("(2 kk + 1)!/(2^kk kk!)", &[("kk", &k)]),
        Some((_, Some(-1))) => crate::tool::put("(2 kk)!/(2^kk kk!)", &[("kk", &k)]),
        _ => t,
    });
    if single != a[0] && lo.as_i64().is_some_and(|l| l >= 0) {
        return Ok(Found::Again(Expr::call(name, vec![single, Expr::list([vec![k], r].concat())])));
    }
    let count = whole.map(|(p, q)| (q as i128 - p as i128 + 1).max(0));
    // Term by term, as the definition says.
    let one_by_one = |cx: &mut Cx| {
        if let Some(n) = count.filter(|n| *n > TERMS) {
            return cx.refuse(Kind::Budget, format!("{n} terms are too many to work out one by one, and no formula was found"));
        }
        let terms = Expr::call("Table", vec![a[0].clone(), Expr::list([vec![k.clone()], r.clone()].concat())]);
        Ok(Found::Again(Expr::call("Apply", vec![Expr::sym(if name == "Sum" { "Plus" } else { "Times" }), terms])))
    };
    if count.is_some_and(|n| n <= 1000) {
        return one_by_one(cx);
    }
    let mut given = vec![Expr::fn2(sym::ELEMENT, k.clone(), Expr::symbol(sym::INTEGERS))];
    given.extend((!is_infinite(&lo)).then(|| Expr::fn2(sym::GREATER_EQUAL, k.clone(), lo.clone())));
    given.extend((!is_infinite(&hi)).then(|| Expr::fn2(sym::LESS_EQUAL, k.clone(), hi.clone())));
    if lo.as_i64().is_none() {
        given.remove(0);
    }
    // 0^k is 0 where k is above 0 in the whole range.
    let mut gone = vec![];
    a[0].any(&mut |t| {
        gone.extend(t.args_if(sym::POWER).filter(|p| p[0].is_int(0) && p[1].contains(&k)).map(|p| (t.clone(), p[1].clone())));
        false
    });
    let mut a = a.clone();
    for (t, e) in gone {
        if cx.case(&Expr::fn2(sym::GREATER, e, Expr::from(0)), &given)?.is(sym::TRUE) {
            a[0] = a[0].subst_raw(&t, &Expr::from(0));
        }
    }
    if let ("Sum", None) = (name, count) {
        if let Some(v) = pieces::sum(cx, &a[0], &k, &lo, &hi, &given)? {
            return Ok(Found::Again(v));
        }
    }
    if is_infinite(&lo) {
        // Both halves have to have a value.
        let half = |f: Expr| Expr::call(name, vec![f, Expr::list(vec![k.clone(), Expr::from(0), hi.clone()])]);
        let left = a[0].subst_raw(&k, &Expr::fn2(sym::PLUS, Expr::from(-1), Expr::fn2(sym::TIMES, Expr::from(-1), k.clone())));
        let v = [cx.value(&half(a[0].clone()))?, cx.value(&half(left))?];
        let open = v.iter().any(|v| v.any(&mut |t| t.head_name() == Some(name)));
        if open {
            return Ok(Found::Nothing);
        }
        let v = cx.value(&Expr::of(if name == "Sum" { sym::PLUS } else { sym::TIMES }, v.to_vec()))?;
        if v.is(sym::INDETERMINATE) {
            cx.note("The two halves pull against each other without a limit, so this has no value.");
            return Ok(Found::Nothing);
        }
        return Ok(Found::Again(v));
    }
    if let ("Sum", None, true) = (name, count, lo.is_int(0) && hi.as_sym().is_some()) {
        if let Some(v) = pieces::alternating(cx, &a[0], &k, &hi)? {
            return Ok(v);
        }
    }
    let Some(f) = all_at_once(cx, &a[0], &k, &given, Span::Whole)? else { return if count.is_some() { one_by_one(cx) } else { Ok(Found::Nothing) } };
    let (lo, hi) = (cx.with_assumed(&lo, &[])?, cx.with_assumed(&hi, &[])?);
    if is_infinite(&hi) || is_infinite(&lo) {
        if name == "Product" && f.is_int(1) {
            return Ok(Found::Again(f));
        }
        let r = Expr::list(vec![k.clone(), lo.clone(), hi]);
        return Ok(match name {
            "Sum" => match search(cx, name, &[f.clone(), r.clone()])? {
                Found::Nothing if f.any(&mut |t| t.head_name() == Some("Zeta")) => Some(crate::forms::zetas(cx, &f, &k, &lo, &r.args()[2])?),
                Found::Nothing => crate::sums::sum(cx, &f, &r)?,
                v => Some(v),
            },
            _ => endless::product(cx, &f, &k, &lo)?,
        }.unwrap_or(Found::Nothing));
    }
    // A formula for every upper limit, where the terms do not depend on it. It is worth more than one for this number,
    // because it can be compared with sums that were added up.
    let n = if hi.as_sym().is_some() { hi.clone() } else { Expr::sym("\u{1}n") };
    let found = if name == "Sum" { ask(cx, name, &[f.clone(), Expr::list(vec![k.clone(), lo.clone(), n.clone()])])? } else { products::formula(cx, &f, &k, &lo, &n)?.map(|v| (v, vec![])) };
    let Some((v, said)) = found else {
        if name == "Sum" {
            if let Some(v) = crate::sums::sum(cx, &f, &Expr::list(vec![k.clone(), lo.clone(), hi.clone()]))? {
                if count.is_none() {
                    whole_range(cx, &lo, &hi, &lo)?;
                }
                return Ok(v);
            }
        }
        return if count.is_some() { one_by_one(cx) } else { Ok(Found::Nothing) };
    };
    let none = Expr::from((name == "Product") as i64);
    let at = |t: &Expr| v.subst_raw(&n, t);
    let put = |c: &Expr| c.subst_raw(&n, &hi);
    // If nothing in the call had to be worked out, a proof is about the call itself.
    let as_typed = n == hi && f == typed[0] && typed[1].args() == [k.clone(), lo.clone(), hi.clone()];
    let Some(low) = lo.as_i64() else {
        whole_range(cx, &lo, &hi, &lo)?;
        // What the proof asks of the upper end is part of that.
        if let Some(p) = Some(()).filter(|_| name == "Sum").and_then(|_| check::sum(&v, &f, &k, &lo, &n)) {
            if as_typed {
                return Ok(Found::Proved(v, p));
            }
            p.conditions().iter().filter(|c| !c.contains(&n)).try_for_each(|c| cx.covers(c.clone()))?;
            return Ok(Found::Weak(put(&v), Basis::Certified));
        }
        return judge(cx, name, &[f, Expr::list(vec![k, lo, hi.clone()])], put(&v), &said);
    };
    if !agrees(cx, name, &f, &k, low, &n, &v)? {
        return if count.is_some() { one_by_one(cx) } else { Ok(Found::Nothing) };
    }
    if count.is_none() {
        let below = Expr::from(low - 1);
        let empty = cx.attempt_formula(&at(&below), 100_000)?.is_ok_and(|w| w == none);
        whole_range(cx, &lo, &hi, if empty { &below } else { &lo })?;
    }
    if name == "Sum" {
        if let Some(p) = check::sum(&v, &f, &k, &lo, &n) {
            if as_typed {
                return Ok(Found::Proved(v, p));
            }
            p.conditions().iter().filter(|c| count.is_none() || !c.contains(&n)).try_for_each(|c| cx.covers(put(c)))?;
            return Ok(Found::Weak(put(&v), Basis::Certified));
        }
    } else if let Some((first, step)) = check::equal(&at(&lo), &f.subst_raw(&k, &lo)).zip(check::equal(&v, &Expr::fn2(sym::TIMES, at(&Expr::fn2(sym::PLUS, n.clone(), Expr::from(-1))), f.subst_raw(&k, &n)))) {
        // Each factor more takes the formula from one upper limit to the next, if that needs nothing of the limit.
        let after = [Expr::fn2(sym::ELEMENT, n.clone(), Expr::symbol(sym::INTEGERS)), Expr::fn2(sym::GREATER, n.clone(), lo.clone())];
        let (moving, fixed): (Vec<&Expr>, Vec<&Expr>) = first.conditions().iter().chain(step.conditions()).partition(|c| c.contains(&n));
        let mut always = true;
        for c in moving {
            always = always && cx.case(c, &after)?.is(sym::TRUE);
        }
        if always {
            fixed.into_iter().try_for_each(|c| cx.covers(c.clone()))?;
            cx.because(Sym::new(name), Grade::Certified, "Proved for one upper limit after the other: the first factor is right, and each factor more takes the formula to the next");
            return Ok(Found::Weak(put(&v), Basis::Certified));
        }
    }
    said.iter().for_each(|s| cx.note(format!("{s}.")));
    cx.note(if name == "Sum" { "The formula was compared with sums that were added up term by term." } else { "The formula was compared with products that were multiplied out." });
    Ok(Found::Weak(put(&v), Basis::Sampled))
}
/// A formula counts the terms, and stands for something else between two whole numbers: k from 1 to 5/2 stops at 2.
fn whole_range(cx: &mut Cx, lo: &Expr, hi: &Expr, least: &Expr) -> Result<(), Stop> {
    let end = if lo.as_i64().is_some() { hi.clone() } else { cx.value(&Expr::call("Subtract", vec![hi.clone(), lo.clone()]))? };
    cx.covers(Expr::call("GreaterEqual", vec![hi.clone(), least.clone()]))?;
    cx.covers(Expr::fn2(sym::ELEMENT, end, Expr::symbol(sym::INTEGERS)))
}
/// How many upper limits a formula is tried with.
const TRIES: i64 = 12;
/// Does the formula `v` for the sum of `f` from `low` to `n` give what adding the terms gives, for the first few `n`?
fn agrees(cx: &mut Cx, name: &str, f: &Expr, k: &Expr, low: i64, n: &Expr, v: &Expr) -> Result<bool, Stop> {
    let h = if name == "Sum" { sym::PLUS } else { sym::TIMES };
    for hi in low..low + TRIES {
        let terms: Vec<Expr> = (low..=hi).map(|j| f.subst_raw(k, &Expr::from(j)).subst_raw(n, &Expr::from(hi))).collect();
        let (Ok(a), Ok(b)) = (cx.attempt(&Expr::of(h, terms), 2_000_000)?, cx.attempt_formula(&v.subst_raw(n, &Expr::from(hi)), 2_000_000)?) else { return Ok(false) };
        if a != b && check::equal(&a, &b).is_none() && numeric::agree(&a, &b).is_none() {
            return Ok(false);
        }
    }
    Ok(true)
}

// ---------- equations ----------
const EVERYWHERE: &str = "True wherever both sides are defined";
/// Is this something one can solve for? A name that has a value has been replaced by it.
pub fn unknown(cx: &Cx, x: &Expr) -> Result<(), Stop> {
    if x.as_str().is_some() || numeric::real(x).is_some() { cx.refuse(Kind::Input, format!("{} is not a variable", x.text(60).0)) } else { Ok(()) }
}
/// A name in an argument that arrives as it was typed, and that the answer speaks about.
fn free(cx: &mut Cx, x: &Expr) -> Result<(), Stop> {
    let v = cx.value(x)?;
    if v == *x { Ok(()) } else { cx.refuse(Kind::Input, format!("{0} has the value {1} already. Use another name, or {0} =. first", x.text(60).0, v.text(60).0)) }
}
/// The first argument while nothing is taken for granted about the unknowns. Without that, `x^2 + 1 == 0` would already be
/// False when it arrives, because names stand for real numbers unless told otherwise.
fn open(cx: &mut Cx, e: &Expr, unknowns: &[Expr]) -> Result<Expr, Stop> {
    let any = unknowns.iter().filter(|x| x.as_sym().is_some()).map(|x| Expr::fn2(sym::ELEMENT, x.clone(), Expr::sym("Complexes"))).collect();
    cx.with_assumed(&Expr::call("Assuming", vec![Expr::list(any), e.clone()]), unknowns)
}
/// The answer to the question with its first argument worked out, if that makes another question of it. What the value
/// needs of the unknowns, as `x^3/x` needs `x != 0` to be `x^2`, takes away solutions. Where the equation is another one
/// for some values of the unknown, each is asked about where it applies.
fn asked(cx: &mut Cx, name: &str, a: &[Expr], unknowns: Vec<Expr>) -> Result<Option<Expr>, Stop> {
    let e = open(cx, &a[0], &unknowns)?;
    if let ([x], 2..) = (&unknowns[..], a.len()) {
        if let Some(mut cases) = Some(x).filter(|x| x.as_sym().is_some()).map(|x| cx.over(&e, x, &[], Span::Unknown)).transpose()?.and_then(|r| r.ok()) {
            if cases.len() > 1 {
                return by_cases(cx, name, a, x, cases).map(Some);
            }
            let c = cases.remove(0);
            return if c.value == a[0] && c.needs.is_empty() { Ok(None) } else { restricted(cx, name, c.value, c.needs, a, &unknowns).map(Some) };
        }
    }
    let (v, needs) = cx.about(&e, &unknowns)?;
    if v == a[0] && needs.is_empty() { Ok(None) } else { restricted(cx, name, v, needs, a, &unknowns).map(Some) }
}
/// The solutions of `q` for which `needs` holds.
fn restricted(cx: &mut Cx, name: &str, q: Expr, needs: Vec<Expr>, a: &[Expr], unknowns: &[Expr]) -> Result<Expr, Stop> {
    let call = |q: Expr| Expr::call(name, [vec![q], a[1..].to_vec()].concat());
    if needs.is_empty() || q.is(sym::FALSE) {
        return Ok(call(q));
    }
    if q.is(sym::TRUE) && name != "Reduce" {
        needs.into_iter().try_for_each(|c| cx.need(c))?;
        return Ok(call(q));
    }
    let found = |v: &Expr| !v.any(&mut |t| t.head_name() == Some(name));
    // Relations can be part of the question.
    let (plain, others): (Vec<Expr>, Vec<Expr>) = needs.iter().cloned().partition(|c| name == "Reduce" || c.len() == 2 && quod_engine::verify::relation(c));
    if !plain.is_empty() {
        let v = cx.value(&call(Expr::list([quod_engine::verify::conj(&q), plain].concat())))?;
        if found(&v) {
            return if others.is_empty() { Ok(v) } else { fitting(cx, &v, &others, unknowns) };
        }
    }
    let v = cx.value(&call(q))?;
    if name == "Reduce" {
        return Ok(Expr::of(sym::AND, [needs, vec![v]].concat()));
    }
    if found(&v) {
        return fitting(cx, &v, &needs, unknowns);
    }
    needs.into_iter().try_for_each(|c| cx.need(c))?;
    Ok(v)
}
/// Of a list of solutions those for which `needs` holds. Where that is open, it is said of the solution.
fn fitting(cx: &mut Cx, all: &Expr, needs: &[Expr], unknowns: &[Expr]) -> Result<Expr, Stop> {
    let mut out = vec![];
    'next: for s in all.args_if(sym::LIST).unwrap_or(&[]) {
        let mut left = vec![];
        for c in needs {
            let at = s.args().iter().filter_map(|r| r.args_if(sym::RULE)).fold(c.clone(), |c, r| c.subst_raw(&r[0], &r[1]));
            let at = open(cx, &at, unknowns)?;
            let t = cx.value(&at)?;
            if t.is(sym::FALSE) {
                continue 'next;
            }
            if !t.is(sym::TRUE) {
                left.push(t);
            }
        }
        out.push(if left.is_empty() { s.clone() } else { cx.under(s.clone(), left) });
    }
    Ok(Expr::list(out))
}
/// The solutions of each case that lie where it applies.
fn by_cases(cx: &mut Cx, name: &str, a: &[Expr], x: &Expr, cases: Vec<Case>) -> Result<Expr, Stop> {
    let mut out: Vec<Expr> = vec![];
    for c in cases.into_iter().filter(|c| !c.value.is(sym::FALSE)) {
        let when = if let [w] = &c.when[..] { w.clone() } else { Expr::of(sym::AND, c.when.clone()) };
        if name == "Reduce" {
            let v = if c.value.is(sym::TRUE) && c.needs.is_empty() { c.value } else { restricted(cx, name, c.value, c.needs, &[a[0].clone(), x.clone()], &[x.clone()])? };
            let v = cx.value(&v)?;
            if v.head_name() == Some(name) {
                return cx.refuse(Kind::Unsupported, format!("No method was found where {}", when.text(80).0));
            }
            out.push(Expr::fn2(sym::AND, when, v));
            continue;
        }
        let point = c.when.iter().find_map(|w| w.args_if(sym::EQUAL).filter(|e| e[0] == *x && e[1].is_number()).map(|e| e[1].clone()));
        let found = match (point, c.value.is(sym::TRUE)) {
            (Some(p), true) => Expr::list(vec![Expr::list(vec![Expr::fn2(sym::RULE, x.clone(), p)])]),
            (None, true) => return cx.refuse(Kind::Unsupported, format!("The equation holds wherever {}, so its solutions cannot be listed. Reduce can describe them", when.text(80).0)),
            _ => {
                let v = restricted(cx, name, c.value, c.needs, a, std::slice::from_ref(x))?;
                cx.value(&v)?
            }
        };
        for s in found.args_if(sym::LIST).unwrap_or(&[Expr::null()]) {
            let Some([r]) = s.args_if(sym::LIST) else { return cx.refuse(Kind::Unsupported, format!("No method was found where {}", when.text(80).0)) };
            let t = cx.value(&when.subst_raw(x, &r.args()[1]))?;
            if t.is(sym::TRUE) {
                out.push(s.clone());
            } else if !t.is(sym::FALSE) {
                return cx.refuse(Kind::Unsupported, format!("It could not be decided whether {} holds for the solution {}", when.text(80).0, r.text(80).0));
            }
        }
    }
    Ok(if name == "Reduce" { Expr::of(sym::OR, out) } else { Expr::list(out) })
}
/// A system with decimals, for which there is no method of its own: solved with the fractions that the decimals stand for, if
/// that gives every unknown a number. Whether a system has *no* solution hangs on the last digit, so that is not said.
fn as_typed(cx: &mut Cx, a: &[Expr]) -> Result<Option<Expr>, Stop> {
    if a.len() < 2 || a[0].flags() & quod_expr::flag::INEXACT == 0 || !a[0].is_list() {
        return Ok(None);
    }
    let fraction = |t: &Expr| t.as_real().and_then(|x| quod_num::Rat::parse(&format!("{x}"))).map(Expr::rat);
    let exact = a[0].rebuild_with(&fraction, &mut |t| t);
    if exact.flags() & quod_expr::flag::INEXACT != 0 {
        return Ok(None);
    }
    let v = cx.value(&Expr::call("N", vec![Expr::call("Solve", [vec![exact], a[1..].to_vec()].concat())]))?;
    let numbers = |s: &Expr| s.is_list() && !s.is_empty() && s.args().iter().all(|r| r.args_if(sym::RULE).is_some_and(|r| r[1].variables().is_empty()));
    Ok(Some(v).filter(|v| v.is_list() && !v.is_empty() && v.args().iter().all(numbers) && v.args()[0].len() == unknowns(a).len()))
}
/// Tests of a number that no method for equations reads.
pub fn tested(e: &Expr) -> bool {
    e.any(&mut |t| matches!(t.head_name(), Some("EvenQ" | "OddQ" | "IntegerQ" | "PrimeQ")))
}
/// The parts of a statement without such tests, and those with one.
fn tests(e: &Expr) -> Option<(Vec<Expr>, Vec<Expr>)> {
    let v = e.args_if(sym::AND).or(e.args_if(sym::LIST)).map_or(vec![e.clone()], |v| v.to_vec());
    let (t, rest): (Vec<Expr>, Vec<Expr>) = v.into_iter().partition(tested);
    (!t.is_empty()).then_some((rest, t))
}
/// The solutions of `rest` that pass the tests, each tried by putting it in.
fn sifted(cx: &mut Cx, name: &str, rest: Vec<Expr>, tests: Vec<Expr>, a: &[Expr]) -> F {
    let no = |cx: &Cx| cx.refuse(Kind::Unsupported, "Such a test can only be tried on single numbers, and what else is said here does not leave a list of them");
    if rest.is_empty() || a.len() < 2 {
        return no(cx);
    }
    // A test of the unknown itself is passed by whole numbers only.
    let whole = |x: &Expr| tests.iter().any(|t| matches!(t.head_name(), Some("EvenQ" | "OddQ" | "IntegerQ" | "PrimeQ")) && t.args() == std::slice::from_ref(x));
    let domain = a.get(2).cloned().or_else(|| unknowns(a).iter().all(whole).then(|| Expr::symbol(sym::INTEGERS)));
    let found = cx.value(&Expr::call("Solve", [vec![Expr::list(rest), a[1].clone()], domain.into_iter().collect()].concat()))?;
    let Some(all) = found.args_if(sym::LIST) else { return no(cx) };
    let mut out = vec![];
    for s in all {
        let at = s.args().iter().filter_map(|r| r.args_if(sym::RULE)).fold(Expr::of(sym::AND, tests.clone()), |c, r| c.subst_raw(&r[0], &r[1]));
        if !at.variables().is_empty() || at.any(&mut |t| t.head_name() == Some("C")) {
            return no(cx);
        }
        match cx.value(&at)? {
            t if t.is(sym::TRUE) => out.push(s.clone()),
            t if t.is(sym::FALSE) => {}
            _ => return no(cx),
        }
    }
    Ok(Found::Again(match name {
        "Reduce" => Expr::of(sym::OR, out.iter().map(|s| Expr::of(sym::AND, s.args().iter().map(|r| Expr::of(sym::EQUAL, r.args().to_vec())).collect())).collect()),
        _ => Expr::list(out),
    }))
}
/// `{a, b} == 0` as `{a == 0, b == 0}`: a list is compared with one value in each of its places.
fn threaded(q: &Expr) -> Option<Expr> {
    if let Some(v) = q.args_if(sym::AND).or(q.args_if(sym::LIST)) {
        return v.iter().any(|q| threaded(q).is_some()).then(|| Expr::list(v.iter().map(|q| threaded(q).unwrap_or_else(|| q.clone())).collect()));
    }
    let [l, r] = q.args_if(sym::EQUAL)? else { return None };
    if let (Some(l), Some(r)) = (l.args_if(sym::LIST), r.args_if(sym::LIST)) {
        return (l.len() == r.len() && !l.is_empty()).then(|| Expr::list(l.iter().zip(r).map(|(l, r)| { let q = Expr::fn2(sym::EQUAL, l.clone(), r.clone()); threaded(&q).unwrap_or(q) }).collect()));
    }
    let (v, one, turned) = match (l.args_if(sym::LIST), r.args_if(sym::LIST)) { (Some(v), None) => (v, r, false), (None, Some(v)) => (v, l, true), _ => return None };
    let e = |x: &Expr| if turned { Expr::fn2(sym::EQUAL, one.clone(), x.clone()) } else { Expr::fn2(sym::EQUAL, x.clone(), one.clone()) };
    Some(Expr::list(v.iter().map(|x| threaded(&e(x)).unwrap_or_else(|| e(x))).collect()))
}
/// An equation with a list on one side and an unknown beside no list on the other: taken apart it would say x == 1 && x == 2 for
/// x == {1, 2}. With x alone the list is the answer; nothing else of this kind is about numbers.
fn beside_lists(q: &Expr, xs: &[Expr], inside: bool) -> Option<Option<(Expr, Expr)>> {
    if let Some(v) = q.args_if(sym::AND).or(q.args_if(sym::LIST)) { return v.iter().find_map(|q| beside_lists(q, xs, inside || v.len() > 1)); }
    let [l, r] = q.args_if(sym::EQUAL)? else { return None };
    let has = |e: &Expr| xs.iter().any(|x| e.contains(x));
    match (l.args_if(sym::LIST), r.args_if(sym::LIST)) {
        // {{x, 2 x}, {3 x, 4 x}} == {5, 6} puts a row beside a number
        (Some(a), Some(b)) => if a.len() != b.len() { None } else if a.iter().zip(b).any(|(a, b)| a.is_list() != b.is_list()) { Some(None) } else { a.iter().zip(b).find_map(|(a, b)| beside_lists(&Expr::fn2(sym::EQUAL, a.clone(), b.clone()), xs, true)) },
        (Some(_), None) | (None, Some(_)) => {
            let (v, one) = if l.is_list() { (l, r) } else { (r, l) };
            if !has(one) { return None; }
            Some((!inside && xs.len() == 1 && *one == xs[0] && !has(v)).then(|| (one.clone(), v.clone())))
        }
        _ => None,
    }
}
/// `Solve[l == r (mod m), x]`, where the brackets read as r times m times a letter: the same with `Modulus -> m`.
pub fn congruence(e: &Expr) -> Option<Expr> {
    let letter = Expr::sym("mod");
    let [q, x] = e.args_of("Solve").or(e.args_of("Reduce"))? else { return None };
    let [l, r] = q.args_if(sym::EQUAL)? else { return None };
    let mut sum = r.args_if(sym::PLUS).map_or(vec![r.clone()], |v| v.to_vec());
    let last = sum.last_mut()?;
    let mut fs = last.args_if(sym::TIMES)?.to_vec();
    let m = match fs.iter().position(|f| *f == letter) {
        Some(j) if j > 0 && j + 2 == fs.len() => { fs.remove(j); fs.pop()? }
        None => match fs.pop()?.args_if(sym::TIMES)? { [w, m] if *w == letter && !fs.is_empty() => m.clone(), _ => return None },
        _ => return None,
    };
    *last = if fs.len() == 1 { fs.remove(0) } else { Expr::of(sym::TIMES, fs) };
    let r = if sum.len() == 1 { sum.remove(0) } else { Expr::of(sym::PLUS, sum) };
    let fine = m.as_i64().is_some_and(|m| m > 1) && [l, &r, x].iter().all(|e| !e.contains(&letter));
    fine.then(|| Expr::call("Solve", vec![Expr::fn2(sym::EQUAL, l.clone(), r), x.clone(), Expr::fn2(sym::RULE, Expr::sym("Modulus"), m)]))
}
fn solve(cx: &mut Cx, name: &str, a: &[Expr]) -> F {
    let letter = Expr::sym("mod");
    if a[0].contains(&letter) && !a[1..].iter().any(|v| v.contains(&letter)) && cx.value(&letter)? == letter {
        return match congruence(&Expr::call(name, a.to_vec())) {
            Some(e) => Ok(Found::Again(e)),
            None => cx.refuse(Kind::Input, "Here mod would be a letter that the rest is multiplied by. Write a congruence as Solve[3 x == 5, x, Modulus -> 7]"),
        };
    }
    // Two unknowns and one equation leave a condition such as Element[1/3 - 3 y/2, Integers], which may never hold.
    if name == "Solve" && matches!(a, [_, v, d] if v.args().len() > 1 && d.is_sym("Integers")) && crate::reals::is_statement(a) {
        if let Ok(Found::Weak(v, b)) = crate::reals::reduce(cx, a) {
            if v.is(sym::FALSE) {
                cx.note("There are no solutions among the whole numbers");
                return Ok(Found::Weak(Expr::list(vec![]), b));
            }
            if let Some(v) = crate::within::rules(&v, &unknowns(a)) {
                if v.any(&mut |t| t.head_name() == Some("C")) { cx.note("C[1] and its like stand for any whole numbers."); }
                return Ok(Found::Weak(v, b));
            }
        }
    }
    let v = if a.len() > 1 { unknowns(a) } else { a[0].variables() };
    for x in &v {
        let x = if a.len() > 1 { x.clone() } else { cx.value(x)? };
        unknown(cx, &x)?;
    }
    let unknowns_of = |a: &[Expr]| if a.len() > 1 { unknowns(a) } else { a[0].variables() };
    if let Some(e) = asked(cx, name, a, v)? {
        return Ok(Found::Again(e));
    }
    match beside_lists(&a[0], &unknowns_of(a), false) {
        Some(Some((x, v))) if a.len() < 3 => return Ok(Found::Again(if name == "Reduce" { Expr::fn2(sym::EQUAL, x, v) } else { Expr::list(vec![Expr::list(vec![Expr::fn2(sym::RULE, x, v)])]) })),
        Some(_) => return cx.refuse(Kind::Unsupported, format!("{name} looks for numbers, and here a list would have to equal a number. For a matrix A and a list b, LinearSolve[A, b] gives the x with A.x == b, and LinearSolve[A, B] the matrix")),
        None => {}
    }
    if let Some(q) = threaded(&a[0]) {
        return Ok(Found::Again(Expr::call(name, [vec![q], a[1..].to_vec()].concat())));
    }
    if let Some((rest, tests)) = tests(&a[0]) {
        return sifted(cx, name, rest, tests, a);
    }
    if name != "Reduce" && (a[0].is(sym::TRUE) || a[0].is(sym::FALSE)) {
        cx.note(if a[0].is(sym::TRUE) { EVERYWHERE } else { "There are no solutions" });
        return Ok(Found::Again(Expr::list(if a[0].is(sym::TRUE) { vec![Expr::list(vec![])] } else { vec![] })));
    }
    if name == "Reduce" && (a[0].is(sym::TRUE) || a[0].is(sym::FALSE)) {
        return Ok(Found::Again(a[0].clone()));
    }
    let over_integers = a.get(2).is_some_and(|d| d.is_sym("Integers"));
    if name == "Solve" && !over_integers {
        if let Some(v) = crate::within::lambert(cx, a)? {
            // A name that few know, so its value stands beside it
            let mut near = vec![];
            for r in v.args().iter().filter_map(|s| s.args().first().and_then(|r| r.args_if(sym::RULE))) {
                if let Some(d) = crate::tool::value_of(cx, &r[1])? { near.push(format!("{d:.10}")); }
            }
            if !near.is_empty() { cx.note(format!("As decimals: {} = {}. ProductLog[z] is the w with w E^w = z", a[1], near.join(" and "))); }
            return Ok(Found::Weak(v, Basis::Certified));
        }
    }
    if name == "Reduce" && over_integers {
        let r = if crate::reals::is_statement(a) { crate::reals::reduce(cx, a) } else { Ok(Found::Nothing) };
        if let Ok(Found::Weak(..) | Found::Proved(..)) = r { return r; }
        return match crate::within::points(cx, &a[0], &unknowns(a), false)? {
            Found::Weak(v, b) => Ok(Found::Weak(Expr::of(sym::OR, v.args().iter().map(|s| Expr::of(sym::AND, s.args().iter().map(|r| Expr::of(sym::EQUAL, r.args().to_vec())).collect())).collect()), b)),
            _ if r.is_err() => r,
            _ => cx.refuse(Kind::Unsupported, "Over the whole numbers Reduce solves linear and quadratic equations of two unknowns, and tries what lies in a range: give bounds such as 0 < x < 100"),
        };
    }
    if name == "Reduce" && crate::reals::is_statement(a) {
        if let r @ (Found::Weak(..) | Found::Proved(..)) = crate::reals::reduce(cx, a)? {
            return Ok(r);
        }
    }
    let (v, said) = match ask(cx, name, a)? {
        Some(r) => r,
        None if name == "Reduce" => {
            return match crate::reals::reduce(cx, a)? {
                Found::Nothing => crate::within::reduce(cx, a),
                r => Ok(r),
            };
        }
        None => match as_typed(cx, a)? {
            Some(v) => (v, vec![]),
            None => return crate::within::other(cx, name, a),
        },
    };
    if name == "Reduce" {
        return judge(cx, name, a, v, &said);
    }
    // One solution that asks nothing of the unknowns: everything solves it.
    let all = v.is(sym::TRUE);
    let v = if all { Expr::list(vec![Expr::list(vec![])]) } else { v };
    let (complete, all_real) = claims::accounted(a).unwrap_or((false, false));
    // The decimals of NSolve are those of solutions that are looked at as they are.
    let r = judge(cx, if name == "NSolve" { "Solve" } else { name }, a, v, &said)?;
    if !complete && !all_real && !all && !matches!(r, Found::Proved(..)) {
        cx.incomplete();
    }
    if let Found::Proved(v, p) = &r {
        // The proof may cover less than the method, and then the answer says so.
        if claims::whole(a, v, p.claim()) == Some(true) {
            let list: Vec<Vec<Expr>> = v.args().iter().map(|s| s.args().to_vec()).collect();
            cx.note(if v.is_empty() { "There are no real solutions" } else { real_only(&list) });
        }
    }
    if let (Found::Proved(v, _) | Found::Weak(v, _), [_, x], true, false) = (&r, a, all_real, complete) {
        let settled = matches!(&r, Found::Proved(v, p) if claims::solutions(a, v, p.claim()));
        if v.is_list() && v.is_empty() && x.as_sym().is_some() && !settled {
            // The method looked at real numbers only, so the answer speaks of them only.
            cx.need(Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS)))?;
            return Ok(Found::Again(Expr::call(name, vec![a[0].clone(), x.clone(), Expr::symbol(sym::REALS)])));
        }
    }
    let (v, rounded) = match &r {
        Found::Proved(v, _) | Found::Weak(v, _) if name == "NSolve" => (v, cx.value(&Expr::fn1(sym::N, v.clone()))?),
        _ => return Ok(r),
    };
    Ok(match r {
        _ if *v == rounded => r,
        Found::Weak(_, b) => Found::Weak(rounded, b),
        _ => Found::Weak(rounded, Basis::Machine),
    })
}
/// y[2] in the place of y[x]: the solution at x, and then its value there.
pub fn elsewhere(cx: &mut Cx, name: &str, a: &[Expr]) -> Result<Option<Found>, Stop> {
    let [_, y, x] = a else { return Ok(None) };
    let ([at], true) = (y.args(), y.head().as_sym().is_some() && !y.is_list() && !x.is_list()) else { return Ok(None) };
    if at == x { return Ok(None); }
    let at = cx.value(at)?;
    if at == *x { return Ok(Some(Found::Again(Expr::call(name, vec![a[0].clone(), Expr::apply(y.head().clone(), vec![x.clone()]), x.clone()])))); }
    let v = cx.value(&Expr::call(name, vec![a[0].clone(), Expr::apply(y.head().clone(), vec![x.clone()]), x.clone()]))?;
    let Some(all) = v.args_if(sym::LIST) else { return Ok(Some(Found::Nothing)) };
    let mut out = vec![];
    for s in all {
        let Some([r]) = s.args_if(sym::LIST) else { return Ok(Some(Found::Nothing)) };
        let Some([_, f]) = r.args_if(sym::RULE) else { return Ok(Some(Found::Nothing)) };
        out.push(Expr::list(vec![Expr::fn2(sym::RULE, y.clone(), f.subst_raw(x, &at))]));
    }
    Ok(Some(Found::Again(Expr::list(out))))
}
fn differential(cx: &mut Cx, a: &[Expr]) -> F {
    let xs = a[2].args_if(sym::LIST).map_or(vec![a[2].clone()], |v| v.to_vec());
    xs.iter().try_for_each(|x| unknown(cx, x))?;
    if let Some(v) = elsewhere(cx, "DSolve", a)? { return Ok(v); }
    let e = open(cx, &a[0], &xs)?;
    let v = one_form(&cx.value(&e)?);
    if v != a[0] {
        return Ok(Found::Again(Expr::call("DSolve", [vec![v], a[1..].to_vec()].concat())));
    }
    match search(cx, "DSolve", a)? {
        Found::Nothing => crate::differential::more(cx, a),
        r => Ok(r),
    }
}
/// Constants compared: by an exact proof or by intervals that separate them. Anything with a name in it is the kernel's.
fn domain_of(cx: &mut Cx, a: &[Expr]) -> F {
    // As it was typed, because x/x becomes 1, and as it is evaluated, because only that knows what f[x] means.
    let x = a.get(1).cloned().or_else(|| a[0].variables().first().cloned()).unwrap_or(Expr::symbol(sym::NULL));
    free(cx, &x)?;
    let v = cx.value(&a[0])?;
    let c = quod_engine::conditions::conditions(&[&a[0], &canon(&a[0]), &v]);
    cx.note("Collected from every denominator, logarithm and root; not independently verified.");
    Ok(Found::Weak(match c.len() {
        0 => Expr::bool(true),
        1 => c[0].clone(),
        _ => Expr::of(sym::AND, c),
    }, Basis::Unchecked))
}
fn find_root(cx: &mut Cx, a: &[Expr]) -> F {
    // {x, 2}, {y, 1} one after the other
    let start = |e: &Expr| e.args_if(sym::LIST).is_some_and(|v| v.len() >= 2 && v[0].as_sym().is_some());
    if a.len() > 2 && a[1..].iter().filter(|e| start(e)).count() > 1 {
        let (starts, rest): (Vec<Expr>, Vec<Expr>) = a[1..].iter().cloned().partition(start);
        return Ok(Found::Again(Expr::call("FindRoot", [vec![a[0].clone(), Expr::list(starts)], rest].concat())));
    }
    let (a, digits) = crate::numbers::precision(cx, &crate::numbers::without_hints(a))?;
    let a = &a[..];
    if a.len() != 2 {
        return cx.refuse(Kind::Input, "FindRoot needs an equation and a starting point such as {x, 1}");
    }
    if a[1].args_if(sym::LIST).is_some_and(|v| v.first().is_some_and(|x| x.is_list())) {
        return crate::decimals::roots(cx, a);
    }
    let Some((x, starts)) = range(&a[1]).map(|(x, r)| (x.clone(), r)).filter(|r| !r.1.is_empty()) else { return cx.refuse(Kind::Input, "FindRoot needs a starting point such as {x, 1}") };
    free(cx, &x)?;
    let starts = starts.iter().map(|s| cx.value(s)).collect::<Result<Vec<_>, _>>()?;
    let start = starts[0].clone();
    // An equation asks where the difference of its sides is 0.
    let f = match a[0].args_if(sym::EQUAL) {
        Some([l, r]) => Expr::call("Subtract", vec![l.clone(), r.clone()]),
        _ => a[0].clone(),
    };
    let Some(f) = all_at_once(cx, &f, &x, &[], Span::Interval)? else { return Ok(Found::Nothing) };
    let complex = |e: &Expr| e.any(&mut |t| t.is(sym::I));
    if digits.is_some() || starts.len() != 1 || complex(&start) || complex(&f) {
        return crate::numbers::zero(cx, &x, &f, &starts, digits);
    }
    let Some((v, _)) = ask(cx, "FindRoot", &[f.clone(), Expr::list(vec![x.clone(), start])])? else { return crate::numbers::zero(cx, &x, &f, &starts, None) };
    let at = v.args().first().and_then(|r| numeric::real(r.args().get(1)?));
    // A search ends as happily where the function has a hole.
    let (g, mut needs) = cx.about(&a[0], std::slice::from_ref(&x))?;
    needs.extend(cx.domain(&g));
    let hole = |c: &&Expr| {
        let Some([l, r]) = c.args_if(sym::UNEQUAL) else { return false };
        at.and_then(|t| numeric::at(&quod_engine::arith::sub(l, r), &x, t)).is_some_and(|d| d.abs() < 1e-7)
    };
    if let Some(c) = needs.iter().find(hole) {
        return cx.refuse(Kind::Unsupported, format!("The search ended at {}, where the function has no value, because it needs {}. Another starting point may lead to a solution", v.args()[0].text(60).0, c.text(80).0));
    }
    let how = at.and_then(|t| zero(&canon(&quod_engine::solve::residual(&f)), &x, t)).map(|z| z.1);
    match how {
        Some(Zero::Exact) => cx.note("The function is exactly 0 there."),
        Some(Zero::Crosses | Zero::Seen) => cx.note("The function changes its sign there."),
        Some(Zero::Touches) => cx.note("The function comes down to 0 there, to 90 digits, and turns back without changing its sign."),
        None => {}
    }
    Ok(Found::Weak(v, if matches!(how, Some(Zero::Exact | Zero::Crosses | Zero::Seen)) { Basis::Machine } else { Basis::Unchecked }))
}
/// Variables of the ranges, which an answer does not speak about.
pub fn bound(a: &[Expr]) -> Vec<Expr> {
    a.iter().skip(1).filter_map(|s| range(s).filter(|r| !r.1.is_empty()).map(|r| r.0.clone())).collect()
}
/// The variable of `x -> a`.
fn approaching(a: &[Expr]) -> Vec<Expr> {
    a.get(1).and_then(|r| r.args_if(sym::RULE)?.first().cloned()).into_iter().collect()
}
pub fn expanding(a: &[Expr]) -> Vec<Expr> {
    a.get(1).and_then(|r| r.args_if(sym::LIST)?.first().cloned()).into_iter().collect()
}
pub fn unknowns(a: &[Expr]) -> Vec<Expr> {
    a.get(1).map_or(vec![], |v| v.args_if(sym::LIST).map_or(vec![v.clone()], |v| v.to_vec()))
}
fn reduced(a: &[Expr]) -> Vec<Expr> {
    [if a.len() > 1 { unknowns(a) } else { a[0].variables() }, crate::reals::quantified(a)].concat()
}
/// The variables of `{x, 1}` and of `{{x, 1}, {y, 2}}`.
fn started(a: &[Expr]) -> Vec<Expr> {
    let Some([first, ..]) = a.get(1).and_then(|s| s.args_if(sym::LIST)) else { return vec![] };
    if first.is_list() { a[1].args().iter().filter_map(|s| s.args().first().cloned()).collect() } else { vec![first.clone()] }
}
fn rising(cx: &mut Cx, a: &[Expr]) -> Result<Out, Stop> {
    let (x, n) = (&a[0], &a[1]);
    let plus = |k: Expr| Expr::fn2(sym::PLUS, x.clone(), k);
    if let Some(k) = n.as_i64().filter(|k| (0..=2000).contains(k) && (*k <= 50 || x.as_rat().is_some())) {
        cx.spend(20 * k as u64)?;
        return Ok(Out::Eval(Expr::of(sym::TIMES, (0..k).map(|j| plus(Expr::from(j))).collect())));
    }
    // Where Gamma[a] is infinite the quotient says nothing.
    let pole = x.as_rat().is_some_and(|x| x.is_int() && x.num().signum() <= 0);
    if pole || x.as_rat().is_none() && x.as_real().is_none() || n.as_rat().is_none() && n.as_real().is_none() {
        return Ok(Out::Same);
    }
    let gamma = |e: Expr| Expr::call("Gamma", vec![e]);
    Ok(Out::Eval(Expr::fn2(sym::TIMES, gamma(plus(n.clone())), Expr::fn2(sym::POWER, gamma(x.clone()), Expr::from(-1)))))
}
const fn f(name: &'static str, usage: &'static str) -> Function {
    Function::new(name, usage)
}
pub const FUNCTIONS: &[Function] = &[
    f("D", "D[f, x] is the derivative; D[f, {x, n}] the n-th, and D[f, {{x, y}}] the list for several variables").args(2, usize::MAX).attrs(HOLD_FIRST | CASES).search(derive, claims::derivative).examples(&[("D[Sin[x^2],x]", "2 x Cos[x^2]"), ("D[BesselJ[0,x],x]", "(BesselJ[-1,x]-BesselJ[1,x])/2")]),
    f("Derivative", "f'[x] is the derivative of f at x").on_head(primed).examples(&[("Sin'[x]", "Cos[x]"), ("Derivative[1,2][#1^2 #2^3&][x,y]", "12 x y")]),
    f("Integrate", "Integrate[f, x] is an antiderivative; Integrate[f, {x, a, b}] the integral from a to b").args(2, usize::MAX).attrs(HOLD_ALL | CASES).nearly().covers().binds(bound).search(integral, claims::antiderivative).examples(&[("Integrate[x Exp[x],x]", "(x-1) E^x"), ("Integrate[Sin[x],{x,0,Pi}]", "2")]),
    f("NIntegrate", "NIntegrate[f, {x, a, b}] is the integral as a decimal, also over several ranges or a region: NIntegrate[f, Element[{x, y}, Disk[]]]").args(2, usize::MAX).attrs(HOLD_ALL | CASES).nearly().covers().binds(bound).search(quadrature, claims::never),
    f("Limit", "Limit[f, x -> a]; Limit[f, x -> a, Direction -> \"FromAbove\"] from the right").args(1, 3).attrs(HOLD_ALL | CASES).nearly().binds(approaching).search(limit, claims::never).examples(&[("Limit[Sin[x]/x,x->0]", "1")]),
    f("Series", "Series[f, {x, a, n}] is the expansion of f about x = a up to order n; Series[f, {x, a, n}, {y, b, m}] in two letters").args(2, usize::MAX).attrs(HOLD_FIRST | CASES).nearly().binds(expanding).search(expansion, claims::never).examples(&[("Normal[Series[Exp[x],{x,0,2}]]", "1+x+x^2/2")]),
    f("Sum", "Sum[f, {k, a, b}] adds f for k from a to b").args(2, usize::MAX).attrs(HOLD_ALL | CASES).covers().binds(bound).search(|cx, a| Ok(match add_up(cx, "Sum", a)? { Found::Weak(v, b) => Found::Weak(crate::forms::reflected(cx, v)?, b), r => r }), claims::sum).examples(&[("Sum[k,{k,1,n}]", "n (n+1)/2")]),
    f("Product", "Product[f, {k, a, b}] multiplies f for k from a to b").args(2, usize::MAX).attrs(HOLD_ALL | CASES).covers().binds(bound).search(|cx, a| add_up(cx, "Product", a), claims::never).examples(&[("Product[k,{k,1,5}]", "120")]),
    f("Solve", "Solve[equation, x] looks for exact solutions").args(1, 3).attrs(HOLD_FIRST).binds(unknowns).search(|cx, a| solve(cx, "Solve", a), claims::solutions).examples(&[("Solve[x^2==4,x]", "{{x->-2},{x->2}}")]),
    f("Pochhammer", "Pochhammer[a, n] is a (a + 1) ... (a + n - 1), or Gamma[a + n]/Gamma[a] for an n that is not whole").args(2, 2).run(Basis::Taught, rising)
        .examples(&[("Pochhammer[3,4]", "360"), ("Pochhammer[x,2]", "x (1+x)"), ("Pochhammer[1/2,1/2]", "1/Sqrt[Pi]")]),
    f("MoreDigits", "MoreDigits[Solve[equation, x], n] is what Solve, NSolve, Roots or Eigenvalues finds, and decimals in it get n digits. N[Solve[...], n] asks for it").args(2, 2).attrs(HOLD_FIRST | CASES).binds(|a| vec![a[0].clone()]).search(crate::numbers::more_digits, claims::never)
        .examples(&[("ToString[MoreDigits[Solve[x^3-x-1==0,x,Reals],20]]", "\"{{x -> 1.3247179572447460260}}\"")]),
    f("Roots", "the solutions of an equation").args(1, 3).attrs(HOLD_FIRST).binds(unknowns).search(|cx, a| solve(cx, "Roots", a), claims::solutions).examples(&[("Roots[x^2==4,x]", "{{x->-2},{x->2}}")]),
    f("NSolve", "NSolve[equation, x] looks for solutions as decimals").args(1, 3).attrs(HOLD_FIRST).binds(unknowns).search(|cx, a| solve(cx, "NSolve", a), claims::solutions),
    f("Reduce", "Reduce[inequality, x] describes all solutions").args(1, 3).attrs(HOLD_FIRST).binds(reduced).search(|cx, a| solve(cx, "Reduce", a), claims::never).examples(&[("Reduce[x^2<4,x]", "-2<x<2")]),
    f("DSolve", "DSolve[equation, y[x], x] solves a differential equation").args(3, 3).attrs(HOLD_FIRST).search(differential, claims::ode).examples(&[("DSolve[{y'[x]==y[x],y[0]==1},y[x],x]", "{{y[x]->E^x}}")]),
    f("NRoots", "NRoots[equation, x] are the zeros of a polynomial as decimals, joined by ||").args(2, 2).search(|cx, a| Ok(match crate::tool::found(cx, "NSolve[qq, xx]", &[("qq", &a[0]), ("xx", &a[1])])?.as_ref().and_then(|v| v.args_if(sym::LIST)) {
        Some(v) => Found::Weak(Expr::of(sym::OR, v.iter().map(|s| Expr::of(sym::EQUAL, s.args()[0].args().to_vec())).collect()), Basis::Machine),
        None => Found::Nothing,
    }), claims::never).examples(&[("NRoots[x^2==4,x]", "x==-2.||x==2.")]),
    f("FindRoot", "FindRoot[f, {x, x0}] looks for a zero near x0, which may be complex; FindRoot[f, {x, x0, a, b}] between a and b").args(2, usize::MAX).attrs(HOLD_ALL).binds(started).search(find_root, claims::never),
    f("FunctionDomain", "FunctionDomain[f, x] says for which real x the function has a real value").args(1, 2).attrs(HOLD_ALL).binds(|a| a.iter().flat_map(|e| e.variables()).collect()).search(domain_of, claims::never).examples(&[("FunctionDomain[Log[x],x]", "x>0")]),
];
