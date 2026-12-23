//! Derivatives, integrals, limits, sums, decimals and equations: functions with an algorithm of their own around the old one.
use crate::claims;
use crate::old::{ask, judge, search, R};
use quod_check as check;
use quod_engine::{arith::{canon, is_infinite}, numeric};
use quod_expr::{sym, Expr, Sym};
use quod_integrate::{continuous_on, integrate, Antiderivative, Continuity, Outcome, Proof as Sure};
use quod_kernel::{attr::*, Basis, Cx, Found, Function, Kind, Out, Stop};
use quod_num::{work, Rat};

type F = Result<Found, Stop>;

/// `{x, ...}` with a name in front.
fn range(e: &Expr) -> Option<(&Expr, &[Expr])> {
    let v = e.args_if(sym::LIST)?;
    v.first().filter(|x| x.as_sym().is_some()).map(|x| (x, &v[1..]))
}
/// The value of `body`, in which `x` is a name of its own, whatever value it has outside. Returns the name that now stands
/// for it.
fn within(cx: &mut Cx, x: &Expr, body: &Expr) -> Result<(Expr, Expr), Stop> {
    if cx.value(x)? == *x {
        return Ok((x.clone(), cx.value(body)?));
    }
    let y = Expr::sym(&format!("{}'", x.as_sym().map_or("x", |s| s.name())));
    Ok((y.clone(), cx.value(&body.subst_raw(x, &y))?))
}

// ---------- derivatives ----------
/// The derivative of a function of the table in its argument `k`, at `a`.
fn slope(cx: &Cx, h: Sym, a: &[Expr], k: usize) -> Option<Expr> {
    let d = quod_expr::parse(cx.slopes(h, a.len())?[k]).ok()?;
    (d.head_sym() == Some(sym::FUNCTION)).then(|| Expr::apply(d, a.to_vec()))
}
/// Has the old engine no formula for the derivative of `h`? It has them for elementary functions and for Erf.
fn no_old_slope(h: Sym) -> bool {
    quod_engine::eval::builtin_info(h.name()).is_none() || h.name() == "Gamma"
}
/// Step functions have the slope 0, and none where they jump.
fn jumps(cx: &mut Cx, f: &Expr, x: &Expr) -> Result<(), Stop> {
    let mut at = vec![];
    f.visit(&mut |t| {
        if let ([u], Some(h)) = (t.args(), t.head_name()) {
            if u.contains(x) {
                let whole = |u: Expr| Expr::fn1(sym::NOT, Expr::call("Element", vec![u, Expr::sym("Integers")]));
                match h {
                    "Sign" => at.push(Expr::fn2(sym::UNEQUAL, u.clone(), Expr::from(0))),
                    "Floor" | "Ceiling" => at.push(whole(u.clone())),
                    "Round" => at.push(whole(Expr::of(sym::PLUS, vec![u.clone(), Expr::rat(Rat::frac(1, 2))]))),
                    _ => {}
                }
            }
        }
        true
    });
    at.into_iter().try_for_each(|c| cx.need(c))
}
fn derive(cx: &mut Cx, a: &[Expr]) -> F {
    let f = &a[0];
    if a.len() > 2 {
        let inner = Expr::call("D", a[..2].to_vec());
        return Ok(Found::Again(Expr::call("D", [vec![inner], a[2..].to_vec()].concat())));
    }
    // D[f, {{x, y}}] is the list of the derivatives, and D[f, {{x, y}, 2}] the list of those of them.
    if let Some([v, n @ ..]) = a[1].args_if(sym::LIST).filter(|v| v[0].is_list() && v.len() < 3) {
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
    // Functions that only the table knows stand for themselves while the old rules are applied around them.
    let mut names: Vec<(Expr, Expr)> = vec![];
    f.visit(&mut |t| {
        let ours = t.head_sym().is_some_and(|h| t.contains(&x) && cx.slopes(h, t.len()).is_some() && no_old_slope(h));
        if ours && !names.iter().any(|n| n.0 == *t) {
            names.push((t.clone(), Expr::apply(Expr::sym(&format!("\u{1}f{}", names.len())), vec![x.clone()])));
        }
        !ours
    });
    if let (false, Some(k @ 2..)) = (names.is_empty(), n) {
        let once = Expr::fn2(sym::D, f.clone(), x.clone());
        return Ok(Found::Again(Expr::fn2(sym::D, once, Expr::list(vec![x, Expr::from(k - 1)]))));
    }
    jumps(cx, f, &x)?;
    let hidden = f.rebuild_with(&|t| names.iter().find(|n| n.0 == *t).map(|n| n.1.clone()), &mut |t| t);
    let Some((v, said)) = ask(cx, "D", &[hidden, a[1].clone()])? else { return Ok(Found::Nothing) };
    if names.is_empty() {
        // Terms may cancel once products are multiplied out.
        let v = Some(quod_engine::simplify::expand(&v)).filter(|w| v.head_sym() == Some(sym::PLUS) && w.leaves() < v.leaves()).unwrap_or(v);
        // `Conjugate'` and the like have no formula, and would be asked about again.
        if v.any(&mut |t| t.head().args_of("Derivative").is_some() && matches!(t.args(), [f] if f.as_sym().is_some_and(|s| cx.is_built_in(s)))) {
            return Ok(Found::Nothing);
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
    let xs: Vec<Expr> = (0..n.len()).map(|k| Expr::sym(&if k == 0 { "\u{1}x".to_string() } else { format!("\u{1}x{k}") })).collect();
    let call = Expr::apply(f.clone(), xs.clone());
    let v = cx.value(&call)?;
    let known = f.as_sym().is_some_and(|s| cx.is_built_in(s));
    if v == call && !known {
        return Ok(Out::Same);
    }
    let by = xs.iter().zip(&n).filter(|x| *x.1 > 0).map(|(x, n)| Expr::list(vec![x.clone(), Expr::from(*n)]));
    let d = cx.value(&Expr::of(sym::D, std::iter::once(v).chain(by).collect()))?;
    if d.any(&mut |t| matches!(t.head_name(), Some("D" | "Derivative")) || t.head().head_name() == Some("Derivative")) {
        return Ok(Out::Same);
    }
    let d = xs.iter().enumerate().fold(d, |d, (k, x)| d.subst_raw(x, &Expr::fn1(sym::SLOT, Expr::from(k as i64 + 1))));
    Ok(Out::Eval(Expr::fn1(sym::FUNCTION, d)))
}

// ---------- integrals ----------
fn found(cx: &mut Cx, f: &Expr, x: &Expr, a: Antiderivative) -> F {
    a.conditions.into_iter().try_for_each(|c| cx.need(c))?;
    if !a.jumps.is_empty() {
        let v: Vec<String> = a.jumps.iter().map(|j| format!("{j}")).collect();
        cx.note(format!("This formula jumps at {x} = {} although the integrand is continuous there, so do not subtract its values across that point.", v.join(", ")));
    }
    let v = a.antiderivative;
    Ok(match check::derivative(&v, x, f) {
        Some(p) => Found::Proved(v, p),
        None => {
            if a.proof == Sure::ProvedWithDefinitions {
                cx.note("The derivative of this answer is the integrand, by the known derivatives of the special functions in it.");
            }
            Found::Weak(v, Basis::Sampled)
        }
    })
}
/// quod-integrate first. The budget is what is left of the meter, at most its own default.
fn integral(cx: &mut Cx, a: &[Expr]) -> F {
    if let Some([o, p]) = a[a.len() - 1].args_if(sym::RULE).filter(|_| a.len() > 2) {
        if o.is_sym("Assumptions") {
            return Ok(Found::Again(Expr::call("Assuming", vec![p.clone(), Expr::call("Integrate", a[..a.len() - 1].to_vec())])));
        }
        return cx.refuse(Kind::Unsupported, format!("Integrate does not know the option {}", o.text(60).0));
    }
    if a.len() > 2 {
        // The last variable is the innermost.
        let inner = Expr::call("Integrate", vec![a[0].clone(), a[a.len() - 1].clone()]);
        let v = cx.value(&inner)?;
        if v == inner {
            return Ok(Found::Nothing);
        }
        return Ok(Found::Again(Expr::call("Integrate", [vec![v], a[1..a.len() - 1].to_vec()].concat())));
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
    Ok(r)
}
fn definite(cx: &mut Cx, a: &[Expr], f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> F {
    if lo != hi && ![lo, hi].iter().any(|e| e.any(&mut |t| t.is(sym::INFINITY) || t.is(sym::COMPLEX_INFINITY) || t.is(sym::INDETERMINATE))) {
        if let Some(v) = by_ends(cx, f, x, lo, hi)? {
            return Ok(v);
        }
    }
    if let Some(v) = crate::improper::improper(cx, f, x, lo, hi)? {
        return Ok(v);
    }
    Ok(match search(cx, "Integrate", a)? {
        // What was proved is that an antiderivative was differentiated back and has these values at the ends. That it is
        // continuous between them comes from interval arithmetic, not from the checker.
        Found::Proved(v, p) => {
            p.conditions().iter().try_for_each(|c| cx.need(c.clone()))?;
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
        cx.need(c.clone())?;
    }
    // A shorter form, if it is certain to be the same number.
    let v = ask(cx, "Simplify", std::slice::from_ref(&v))?.map(|s| s.0).filter(|s| s.leaves() < v.leaves() && check::equal(&v, s).is_some()).unwrap_or(v);
    Ok(Some(Found::Weak(v, Basis::Certified)))
}
fn quadrature(cx: &mut Cx, a: &[Expr]) -> F {
    if a.len() > 2 {
        return Ok(Found::Nothing);
    }
    let Some((x, [lo, hi])) = range(&a[1]).map(|(x, r)| (x.clone(), r)) else { return cx.refuse(Kind::Input, "NIntegrate needs a range such as {x, 0, 1}") };
    let (y, f) = within(cx, &x, &a[0])?;
    let (lo, hi) = (cx.value(lo)?, cx.value(hi)?);
    if let Some(v) = crate::decimals::quadrature(cx, &f, &y, &lo, &hi)? {
        return Ok(v);
    }
    search(cx, "NIntegrate", &[f, Expr::list(vec![y, lo, hi])])
}

// ---------- limits, series, sums ----------
fn limit(cx: &mut Cx, a: &[Expr]) -> F {
    if a.len() < 2 || a.iter().any(|x| x.is_list()) {
        return Ok(Found::Nothing);
    }
    if let Some([x, _]) = a[1].args_if(sym::RULE) {
        unknown(cx, x)?;
    }
    if let Some(o) = a.get(2) {
        match o.args_if(sym::RULE) {
            Some([n, p]) if n.is_sym("Assumptions") => return Ok(Found::Again(Expr::call("Assuming", vec![p.clone(), Expr::call("Limit", a[..2].to_vec())]))),
            Some([n, d]) if n.is_sym("Direction") && (matches!(d.as_str(), Some("FromAbove" | "FromBelow" | "TwoSided" | "Reals")) || d.is_sym("FromAbove") || d.is_sym("FromBelow") || d.is_int(1) || d.is_int(-1) || d.is(sym::REALS)) => {}
            _ => return cx.refuse(Kind::Unsupported, format!("Limit does not know what to do with {}", o.text(60).0)),
        }
    }
    search(cx, "Limit", a)
}
/// Sums and products over a range that is not a short run of whole numbers, and several ranges.
fn add_up(cx: &mut Cx, name: &str, a: &[Expr]) -> F {
    if a.len() > 2 {
        // The last range is the innermost, and may use the variables of the others.
        let inner = Expr::call(name, vec![a[0].clone(), a[a.len() - 1].clone()]);
        return Ok(Found::Again(Expr::call(name, [vec![inner], a[1..a.len() - 1].to_vec()].concat())));
    }
    let Some((k, r)) = range(&a[1]).map(|(k, r)| (k.clone(), r.to_vec())) else { return cx.refuse(Kind::Input, format!("{name} needs a range such as {{k, 1, n}}")) };
    let r: Vec<Expr> = r.iter().map(|x| cx.value(x)).collect::<Result<_, _>>()?;
    let whole = |e: &Expr| e.as_i64();
    if name == "Product" && r.iter().all(|e| whole(e).is_some()) {
        let (p, q, d) = match r[..] {
            [ref q] => (1, whole(q).unwrap(), 1),
            [ref p, ref q] => (whole(p).unwrap(), whole(q).unwrap(), 1),
            [ref p, ref q, ref d] => (whole(p).unwrap(), whole(q).unwrap(), whole(d).unwrap()),
            _ => (0, i64::MAX, 1),
        };
        if d > 0 && q.saturating_sub(p) / d < 5000 {
            // Term by term, as the definition says.
            let terms = Expr::call("Table", vec![a[0].clone(), Expr::list([vec![k], r].concat())]);
            return Ok(Found::Again(Expr::call("Apply", vec![Expr::sym("Times"), terms])));
        }
    }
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
    let (j, f) = within(cx, &k, &a[0])?;
    let spec = Expr::list(vec![j.clone(), lo.clone(), hi.clone()]);
    let args = [f.clone(), spec];
    let Some((v, said)) = ask(cx, name, &args)? else {
        if name == "Sum" {
            if let Some(v) = crate::sums::sum(cx, &f, &args[1])? {
                return Ok(v);
            }
        }
        if whole(&lo).is_some() && whole(&hi).is_some() {
            return cx.refuse(Kind::Budget, format!("{} terms are too many to work out one by one, and no formula was found", hi.as_i64().unwrap() as i128 - lo.as_i64().unwrap() as i128 + 1));
        }
        return Ok(Found::Nothing);
    };
    if v.head_name() != Some(name) && !is_infinite(&lo) && !is_infinite(&hi) && whole(&lo).zip(whole(&hi)).is_none() {
        // The formula counts the terms, and stands for something else between two whole numbers: k from 1 to 5/2 stops at 2.
        let end = if whole(&lo).is_some() { hi.clone() } else { cx.value(&Expr::call("Subtract", vec![hi.clone(), lo.clone()]))? };
        cx.need(Expr::call("GreaterEqual", vec![hi.clone(), lo.clone()]))?;
        cx.need(Expr::fn2(sym::ELEMENT, end, Expr::symbol(sym::INTEGERS)))?;
    }
    // If nothing in the call had to be worked out, the checker can be asked about the call itself.
    let same = f == a[0] && a[1].args() == args[1].args();
    if let (true, "Sum", true) = (same, name, hi.as_sym().is_some()) {
        if let Some(p) = check::sum(&v, &f, &j, &lo, &hi) {
            return Ok(Found::Proved(v, p));
        }
    }
    let r = judge(cx, name, &args, v, &said)?;
    Ok(match r {
        // Proved of the call with its parts worked out.
        Found::Proved(v, p) if !same => {
            p.conditions().iter().try_for_each(|c| cx.need(c.clone()))?;
            Found::Weak(v, Basis::Certified)
        }
        r => r,
    })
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
/// The question with its first argument worked out while nothing is taken for granted about the unknowns. Without that,
/// `x^2 + 1 == 0` would already be False when it arrives, because names stand for real numbers unless told otherwise.
fn asked(cx: &mut Cx, name: &str, a: &[Expr], unknowns: Vec<Expr>) -> Result<Option<Expr>, Stop> {
    let any = unknowns.into_iter().filter(|x| x.as_sym().is_some()).map(|x| Expr::fn2(sym::ELEMENT, x, Expr::sym("Complexes"))).collect();
    let mut v = a.to_vec();
    v[0] = cx.value(&Expr::call("Assuming", vec![Expr::list(any), a[0].clone()]))?;
    let e = Expr::call(name, v);
    Ok((e.args() != a).then_some(e))
}
fn solve(cx: &mut Cx, name: &str, a: &[Expr]) -> F {
    let v = if a.len() > 1 { unknowns(a) } else { a[0].variables() };
    for x in &v {
        let x = if a.len() > 1 { x.clone() } else { cx.value(x)? };
        unknown(cx, &x)?;
    }
    if let Some(e) = asked(cx, name, a, v)? {
        return Ok(Found::Again(e));
    }
    if name != "Reduce" && (a[0].is(sym::TRUE) || a[0].is(sym::FALSE)) {
        cx.note(if a[0].is(sym::TRUE) { EVERYWHERE } else { "There are no solutions" });
        return Ok(Found::Again(Expr::list(if a[0].is(sym::TRUE) { vec![Expr::list(vec![])] } else { vec![] })));
    }
    if name == "Reduce" && crate::reals::is_statement(a) {
        if let r @ (Found::Weak(..) | Found::Proved(..)) = crate::reals::reduce(cx, a)? {
            return Ok(r);
        }
    }
    let Some((v, said)) = ask(cx, name, a)? else { return Ok(Found::Nothing) };
    if name == "Reduce" {
        return judge(cx, name, a, v, &said);
    }
    // One solution that asks nothing of the unknowns: everything solves it.
    let all = v.is(sym::TRUE);
    let v = if all { Expr::list(vec![Expr::list(vec![])]) } else { v };
    let (complete, all_real) = claims::accounted(a).unwrap_or((false, false));
    if !complete && !all_real && !all {
        cx.incomplete();
    }
    let r = judge(cx, name, a, v, &said)?;
    if let (Found::Proved(v, _) | Found::Weak(v, _), [_, x], true, false) = (&r, a, all_real, complete) {
        let settled = matches!(&r, Found::Proved(v, p) if claims::solutions(a, v, p.claim()));
        if v.is_list() && v.is_empty() && x.as_sym().is_some() && !settled {
            // The method looked at real numbers only, so the answer speaks of them only.
            cx.need(Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS)))?;
            return Ok(Found::Again(Expr::call(name, vec![a[0].clone(), x.clone(), Expr::symbol(sym::REALS)])));
        }
    }
    Ok(r)
}
fn differential(cx: &mut Cx, a: &[Expr]) -> F {
    unknown(cx, &a[2])?;
    if let Some(e) = asked(cx, "DSolve", a, vec![a[2].clone()])? {
        return Ok(Found::Again(e));
    }
    search(cx, "DSolve", a)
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
    if a[1].args_if(sym::LIST).is_some_and(|v| v.first().is_some_and(|x| x.is_list())) {
        return crate::decimals::roots(cx, a);
    }
    let Some((x, [start])) = range(&a[1]).map(|(x, r)| (x.clone(), r)) else { return cx.refuse(Kind::Input, "FindRoot needs a starting point such as {x, 1}") };
    free(cx, &x)?;
    let f = cx.value(&a[0])?;
    let start = cx.value(start)?;
    let Some((v, _)) = ask(cx, "FindRoot", &[f.clone(), Expr::list(vec![x.clone(), start])])? else { return Ok(Found::Nothing) };
    let near = v.args().first().and_then(|r| numeric::real(r.args().get(1)?)).is_some_and(|t| {
        let g = quod_engine::solve::residual(&f);
        let at = |t: f64| numeric::at(&g, &x, t);
        let h = 1e-7 * (1.0 + t.abs());
        // A change of sign beside the point shows that a zero is there, if the function is continuous.
        at(t - h).zip(at(t + h)).is_some_and(|(a, b)| a * b <= 0.0)
    });
    if near {
        cx.note("The function changes its sign there.");
    }
    Ok(Found::Weak(v, if near { Basis::Machine } else { Basis::Unchecked }))
}
/// Variables of the ranges, which an answer does not speak about.
pub fn bound(a: &[Expr]) -> Vec<Expr> {
    a.iter().skip(1).filter_map(|s| range(s).filter(|r| !r.1.is_empty()).map(|r| r.0.clone())).collect()
}
/// The variable of `x -> a`.
fn approaching(a: &[Expr]) -> Vec<Expr> {
    a.get(1).and_then(|r| r.args_if(sym::RULE)?.first().cloned()).into_iter().collect()
}
fn unknowns(a: &[Expr]) -> Vec<Expr> {
    a.get(1).map_or(vec![], |v| v.args_if(sym::LIST).map_or(vec![v.clone()], |v| v.to_vec()))
}
const fn f(name: &'static str, usage: &'static str) -> Function {
    Function::new(name, usage)
}
pub const FUNCTIONS: &[Function] = &[
    f("D", "D[f, x] is the derivative; D[f, {x, n}] the n-th, and D[f, {{x, y}}] the list for several variables").args(2, usize::MAX).search(derive, claims::derivative).examples(&[("D[Sin[x^2],x]", "2 x Cos[x^2]"), ("D[BesselJ[0,x],x]", "(BesselJ[-1,x]-BesselJ[1,x])/2")]),
    f("Derivative", "f'[x] is the derivative of f at x").on_head(primed).examples(&[("Sin'[x]", "Cos[x]"), ("Derivative[1,2][#1^2 #2^3&][x,y]", "12 x y")]),
    f("Integrate", "Integrate[f, x] is an antiderivative; Integrate[f, {x, a, b}] the integral from a to b").args(2, usize::MAX).nearly().binds(bound).search(integral, claims::antiderivative).examples(&[("Integrate[x Exp[x],x]", "(x-1) E^x"), ("Integrate[Sin[x],{x,0,Pi}]", "2")]),
    f("NIntegrate", "NIntegrate[f, {x, a, b}] is the integral as a decimal").args(2, usize::MAX).attrs(HOLD_ALL).nearly().binds(bound).search(quadrature, claims::never),
    f("Limit", "Limit[f, x -> a]; Limit[f, x -> a, Direction -> \"FromAbove\"] from the right").args(1, 3).nearly().binds(approaching).search(limit, claims::never).examples(&[("Limit[Sin[x]/x,x->0]", "1")]),
    f("Sum", "Sum[f, {k, a, b}] adds f for k from a to b").args(2, usize::MAX).attrs(HOLD_ALL).binds(bound).search(|cx, a| add_up(cx, "Sum", a), claims::sum).examples(&[("Sum[k,{k,1,n}]", "n (n+1)/2")]),
    f("Product", "Product[f, {k, a, b}] multiplies f for k from a to b").args(2, usize::MAX).attrs(HOLD_ALL).binds(bound).search(|cx, a| add_up(cx, "Product", a), claims::never).examples(&[("Product[k,{k,1,5}]", "120")]),
    f("Solve", "Solve[equation, x] looks for exact solutions").args(1, 3).attrs(HOLD_FIRST).binds(unknowns).search(|cx, a| solve(cx, "Solve", a), claims::solutions).examples(&[("Solve[x^2==4,x]", "{{x->-2},{x->2}}")]),
    f("Roots", "the solutions of an equation").args(1, 3).attrs(HOLD_FIRST).binds(unknowns).search(|cx, a| solve(cx, "Roots", a), claims::solutions).examples(&[("Roots[x^2==4,x]", "{{x->-2},{x->2}}")]),
    f("NSolve", "NSolve[equation, x] looks for solutions as decimals").args(1, 3).attrs(HOLD_FIRST).binds(unknowns).search(|cx, a| solve(cx, "NSolve", a), claims::solutions),
    f("Reduce", "Reduce[inequality, x] describes all solutions").args(1, 3).attrs(HOLD_FIRST).binds(unknowns).search(|cx, a| solve(cx, "Reduce", a), claims::never).examples(&[("Reduce[x^2<4,x]", "-2<x<2")]),
    f("DSolve", "DSolve[equation, y[x], x] solves a differential equation").args(3, 3).attrs(HOLD_FIRST).search(differential, claims::ode).examples(&[("DSolve[{y'[x]==y[x],y[0]==1},y[x],x]", "{{y[x]->E^x}}")]),
    f("FindRoot", "FindRoot[f, {x, x0}] looks for a zero near x0").args(2, 2).attrs(HOLD_ALL).search(find_root, claims::never),
    f("FunctionDomain", "FunctionDomain[f, x] says for which real x the function has a real value").args(1, 2).attrs(HOLD_ALL).search(domain_of, claims::never).examples(&[("FunctionDomain[Log[x],x]", "x>0")]),
];
