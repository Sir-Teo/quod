//! The answer layer. Evaluates a request, then tries to verify the result with an
//! independent method and says how far that went. A grade is a claim about this result,
//! never about the engine in general.
use crate::arith::*;
use crate::diff::{self, Step};
use crate::eval::Engine;
use crate::natural::{interpret, main_var, Request};
use crate::{discrete, integrate, numeric, simplify as sp, solve, units};
use quod_check as check;
use quod_expr::{to_mathml, to_tex, Expr, Node};
use quod_num::{prime, Rat};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grade {
    /// An exact argument was completed by the checker.
    Proved,
    /// Agrees with an independent numerical test; not a proof.
    Checked,
    /// No independent check applies or none succeeded.
    Unverified,
    /// Nothing was claimed: the input itself, a picture, or a definition.
    NoClaim,
}
impl Grade {
    pub fn name(self) -> &'static str {
        match self {
            Grade::Proved => "proved",
            Grade::Checked => "checked",
            Grade::Unverified => "unverified",
            Grade::NoClaim => "none",
        }
    }
}
use Grade::*;
pub struct Plot {
    pub x: Expr,
    pub from: f64,
    pub to: f64,
    /// label, samples (None where the function has no real value)
    pub curves: Vec<(String, Vec<Option<f64>>)>,
}
pub struct Related {
    pub title: String,
    pub result: Expr,
    pub grade: Grade,
    pub query: String,
}
pub struct Answer {
    pub title: String,
    pub input: Option<Expr>,
    pub result: Option<Expr>,
    /// A result that is best read as words
    pub words: Option<String>,
    pub grade: Grade,
    pub reason: String,
    pub decimal: Option<Expr>,
    pub conditions: Vec<Expr>,
    pub notes: Vec<String>,
    pub steps: Vec<Step>,
    pub related: Vec<Related>,
    pub plot: Option<Plot>,
    pub printed: Vec<String>,
}
impl Answer {
    fn new(title: &str) -> Answer {
        Answer {
            title: title.into(), input: None, result: None, words: None, grade: Unverified, reason: String::new(), decimal: None,
            conditions: vec![], notes: vec![], steps: vec![], related: vec![], plot: None, printed: vec![],
        }
    }
}
type Verdict = (Grade, String);
fn proved(r: impl Into<String>) -> Verdict {
    (Proved, r.into())
}
fn eqn(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Equal", vec![a.clone(), b.clone()])
}

// ---------- domains ----------
/// Requirements for every part of e to be a real number: u != 0, u > 0, u >= 0.
fn domain(e: &Expr, out: &mut Vec<Expr>) {
    let mut push = |c: Expr| {
        if !out.contains(&c) {
            out.push(c);
        }
    };
    e.any(&mut |t| {
        let zero = i(0);
        match (t.head_name(), t.args()) {
            (Some("Power"), [b, n]) if !b.is_number() => {
                if let Some(r) = n.as_rat() {
                    if r.den().is_even() {
                        push(Expr::call(if r.is_neg() { "Greater" } else { "GreaterEqual" }, vec![b.clone(), zero]));
                    } else if r.is_neg() {
                        push(Expr::call("Unequal", vec![b.clone(), zero]));
                    }
                }
            }
            (Some("Log"), [u]) => push(Expr::call("Greater", vec![u.clone(), zero])),
            (Some("ArcSin" | "ArcCos"), [u]) => push(Expr::call("LessEqual", vec![i(-1), u.clone(), i(1)])),
            (Some("Tan" | "Sec"), [u]) => push(Expr::call("Unequal", vec![f("Cos", u), zero])),
            (Some("Cot" | "Csc"), [u]) => push(Expr::call("Unequal", vec![f("Sin", u), zero])),
            _ => {}
        }
        false
    });
}
/// Rewrite a requirement in solved form; None when it always holds.
fn tidy_condition(c: &Expr) -> Vec<Expr> {
    let vs = c.variables();
    if vs.is_empty() {
        return vec![];
    }
    let keep = vec![c.clone()];
    if c.head_name() == Some("Unequal") {
        let u = &c.args()[0];
        // A product is nonzero when each factor is
        let g = sp::factor(u);
        if let Some(fs) = g.args_of("Times") {
            return fs.iter().filter(|t| !t.is_number()).flat_map(|t| tidy_condition(&Expr::call("Unequal", vec![t.base_exp().0, i(0)]))).collect();
        }
        let u = &g.base_exp().0;
        if u.base_exp().0.is_sym("E") {
            return vec![];
        }
        if vs.len() == 1 {
            if let Some(r) = solve::solve(u, &vs[0]) {
                if r.complete && !r.approx {
                    let real: Vec<&Expr> = r.roots.iter().filter(|r| numeric::real(r).is_some()).collect();
                    return real.into_iter().map(|r| Expr::call("Unequal", vec![vs[0].clone(), r.clone()])).collect();
                }
            }
        }
        // A sum of a positive number and even powers never vanishes
        if positive(u) {
            return vec![];
        }
        return vec![Expr::call("Unequal", vec![u.clone(), i(0)])];
    }
    if vs.len() == 1 && c.args().len() == 2 {
        if let Some(r) = solve::inequality(c, &vs[0]) {
            return if r.is_sym("True") { vec![] } else { vec![r] };
        }
    }
    if c.args().len() == 2 && positive(&c.args()[0]) {
        return vec![];
    }
    keep
}
/// Obviously positive for real variables.
fn positive(e: &Expr) -> bool {
    if let Some(s) = numeric::sign_real(e) {
        return s > 0;
    }
    let nonneg = |t: &Expr| {
        positive(t) || t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec()).iter().all(|u| {
            let (b, n) = u.base_exp();
            positive(&b) || n.as_i64().is_some_and(|n| n % 2 == 0 && n > 0) || u.head_name() == Some("Abs")
        })
    };
    match (e.head_name(), e.args()) {
        (Some("Power"), [b, _]) if b.is_sym("E") => true,
        (Some("Power"), [b, _]) => positive(b),
        (Some("Cosh"), _) => true,
        (Some("Plus"), a) => a.iter().all(nonneg) && a.iter().any(positive),
        (Some("Times"), a) => a.iter().all(positive),
        _ => false,
    }
}
pub fn conditions(es: &[&Expr]) -> Vec<Expr> {
    let mut raw = vec![];
    for e in es {
        domain(e, &mut raw);
    }
    let mut out: Vec<Expr> = vec![];
    for c in raw {
        for t in tidy_condition(&c) {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    // u > 0 already implies u >= 0 and u != 0
    let strict: Vec<Expr> = out.iter().filter(|c| c.head_name() == Some("Greater")).cloned().collect();
    out.retain(|c| {
        !strict.iter().any(|t| {
            matches!(c.head_name(), Some("GreaterEqual" | "Unequal")) && c.args()[0] == t.args()[0] && {
                let (a, b) = (numeric::real(&c.args()[1]), numeric::real(&t.args()[1]));
                a.zip(b).is_some_and(|(a, b)| a <= b)
            }
        })
    });
    out
}

// ---------- verification ----------
fn equal_verdict(a: &Expr, b: &Expr, how: &str) -> Verdict {
    if check::prove_equal(a, b) {
        return proved(how);
    }
    if a.variables().is_empty() && b.variables().is_empty() {
        let d = sub(a, b);
        if let Some(v) = numeric::ball(&d, &[], 400) {
            if v.contains_zero() {
                return (Checked, "Agrees with a separate evaluation of the input to more than 80 digits".into());
            }
            return (Unverified, "A separate evaluation disagrees with this result, so do not rely on it".into());
        }
    }
    match numeric::agree(a, b) {
        Some(1) => (Checked, "Agrees with a separate machine-precision evaluation".into()),
        Some(n) => (Checked, format!("Agrees with the input at {n} sample points; no exact proof was found")),
        None => (Unverified, "No independent check succeeded".into()),
    }
}
fn derivative_verdict(big: &Expr, x: &Expr, f0: &Expr, how: &str) -> Verdict {
    if check::prove_derivative(big, x, f0) {
        return proved(how);
    }
    match numeric::agree(&diff::d(big, x), f0) {
        Some(n) => (Checked, format!("Its derivative matches at {n} sample points; no exact proof was found")),
        None => (Unverified, "No independent check succeeded".into()),
    }
}
fn verify(h: &str, a: &[Expr], r: &Expr, out: &mut Answer) -> Verdict {
    let none = || (Unverified, "This kind of result has no independent check yet".to_string());
    match (h, a) {
        ("Integrate", [f0, x]) if x.args_of("List").is_none() => {
            derivative_verdict(r, x, f0, "Differentiating the answer gives back the integrand, confirmed exactly by the checker")
        }
        ("Integrate", [f0, sp]) => {
            let Some([x, p, t]) = sp.args_of("List") else { return none() };
            if let integrate::Definite::Value(v, st, cont) = integrate::definite(f0, x, p, t) {
                let big = st.first().map(|s| s.rhs.clone());
                let pieces: Vec<Expr> = st.iter().map(|s| s.lhs.clone()).filter(|l| l.args().get(1).is_some_and(|s| s.args_of("List").is_some())).collect();
                out.steps = st;
                if f0.any(&mut |t| t.head_name() == Some("Abs")) {
                    let lim = |e: &Expr| if is_neg_infinity(e) { Some(f64::NEG_INFINITY) } else { numeric::eval(e, &[]).map(|v| v.re) };
                    let total: Option<f64> = pieces.iter().map(|l| { let r = l.args()[1].args(); Some(numeric::quad(f0, x, lim(&r[1])?, lim(&r[2])?)?.0) }).sum();
                    return match (total, numeric::real(&v)) {
                        (Some(n), Some(v)) if (n - v).abs() <= 1e-7 * (1.0 + v.abs()) => (Checked, "Numerical integration by a separate method gives the same value".into()),
                        _ => none(),
                    };
                }
                if let Some(big) = big {
                    let ends = sub(&subst(&big, x, t), &subst(&big, x, p));
                    let anti = check::prove_derivative(&big, x, f0);
                    if cont && anti && check::prove_equal(&ends, &v) {
                        return proved("The antiderivative was differentiated back exactly, shown continuous on the interval, and evaluated at both ends");
                    }
                    if !v.variables().is_empty() && anti {
                        return (Checked, "The antiderivative is proved; the endpoint formula assumes the integrand has no singularity between the limits".into());
                    }
                }
                let lim = |e: &Expr| if is_neg_infinity(e) { Some(f64::NEG_INFINITY) } else { numeric::eval(e, &[]).map(|v| v.re) };
                if let (Some(p), Some(t), Some(v)) = (lim(p), lim(t), numeric::real(&v)) {
                    if let Some((n, _)) = numeric::quad(f0, x, p, t) {
                        if (n - v).abs() <= 1e-7 * (1.0 + v.abs()) {
                            return (Checked, "Numerical integration by a separate method gives the same value".into());
                        }
                    }
                }
                return none();
            }
            (Checked, "Computed numerically with an error estimate; no closed form was found".into())
        }
        ("D", [f0, x]) => {
            let (x, n) = match x.args_of("List") {
                Some([x, n]) => (x.clone(), n.as_i64().unwrap_or(1)),
                _ => (x.clone(), 1),
            };
            let mut g = f0.clone();
            for _ in 0..n {
                match check::diff(&g, &x) {
                    Some(t) => g = t,
                    None => return none(),
                }
            }
            equal_verdict(&g, r, "The checker's own differentiator gives an equal expression")
        }
        ("Simplify" | "FullSimplify" | "Expand" | "Factor" | "Together" | "Cancel" | "Apart" | "TrigExpand" | "TrigReduce" | "TrigFactor" | "ExpandAll" | "Collect", [e, ..]) => {
            equal_verdict(e, r, "The checker proved the answer equal to the input")
        }
        ("Limit", [f0, rule, opt @ ..]) => {
            let Some([x, p]) = rule.args_of("Rule") else { return none() };
            if r.is_sym("Indeterminate") {
                let g = |sd| crate::series::limit(f0, x, p, sd).and_then(|r| r.ok());
                if !is_infinite(p) {
                    if let (Some(l), Some(t)) = (g(crate::series::Side::Left), g(crate::series::Side::Right)) {
                        out.words = Some("The limit does not exist".into());
                        out.notes.push(if l.is_sym("Indeterminate") && t.is_sym("Indeterminate") {
                            "It keeps oscillating without settling on a value.".into()
                        } else {
                            format!("From the left it tends to {l}; from the right it tends to {t}.")
                        });
                    }
                }
                return (Unverified, "Found from the one-sided behaviour; not independently verified".into());
            }
            let from = opt.first().map(|o| o.to_string()).unwrap_or_default();
            let sides: &[f64] = if from.contains("Above") { &[1.0] } else if from.contains("Below") { &[-1.0] } else if is_infinite(p) { &[1.0] } else { &[1.0, -1.0] };
            let mut good = true;
            for sg in sides {
                let mut errs = vec![];
                for k in 1..=5 {
                    let h = 10f64.powi(-k);
                    let t = if p.is_sym("Infinity") { 1.0 / h } else if is_neg_infinity(p) { -1.0 / h } else { numeric::real(p).unwrap_or(f64::NAN) + sg * h };
                    let Some(v) = numeric::at(f0, x, t) else { continue };
                    errs.push(match numeric::real(r) {
                        Some(l) => (v - l).abs() / (1.0 + l.abs()),
                        None if r.is_sym("Infinity") => 1.0 / v.max(1e-300),
                        None if is_neg_infinity(r) => 1.0 / (-v).max(1e-300),
                        None => return (Unverified, "Not independently verified".into()),
                    });
                }
                good &= errs.len() >= 3 && errs.iter().cloned().fold(f64::MAX, f64::min) < 0.05 && errs[1] <= errs[0] + 1e-9;
            }
            if good { (Checked, "Values of the function close to the point approach this limit".into()) } else { (Unverified, "Found by comparing growth rates (Gruntz's algorithm); the numerical test was inconclusive".into()) }
        }
        ("Solve", [e, ..]) if e.is_sym("True") => {
            out.words = Some("True wherever both sides are defined".into());
            let orig = out.input.as_ref().and_then(|i| i.args().first().cloned());
            match orig.as_ref().and_then(|o| o.args_of("Equal")) {
                Some([a, b]) if check::prove_equal(a, b) => proved("The checker proved that both sides are equal"),
                _ => none(),
            }
        }
        ("Solve", [e, ..]) if e.is_sym("False") => {
            out.words = Some("There are no solutions".into());
            let orig = out.input.as_ref().and_then(|i| i.args().first().cloned());
            match orig.as_ref().and_then(|o| o.args_of("Equal")) {
                Some([a, b]) if numeric::sign_real(&sp::expand(&sub(a, b))).is_some_and(|s| s != 0) => proved("The two sides always differ by the same nonzero amount"),
                _ => none(),
            }
        }
        ("Solve" | "NSolve", [e, x]) if e.args_of("List").is_none() && x.args_of("List").is_none_or(|v| v.len() == 1) => {
            let x = x.args_of("List").map_or(x.clone(), |v| v[0].clone());
            let res = solve::residual(e);
            let Some(sol) = solve::solve(e, &x) else { return none() };
            out.steps = sol.steps;
            if sol.roots.is_empty() && !sol.complete {
                out.words = Some("No real solutions were found".into());
                return (Unverified, "The method that applies found none; that is not a proof that none exist".into());
            }
            if sol.roots.is_empty() && sol.complete {
                out.words = Some("There are no solutions".into());
                return proved("The equation reduces to a nonzero constant");
            }
            if h == "NSolve" || sol.approx {
                let ok = sol.roots.iter().all(|t| numeric::eval(&res, &[(x.clone(), numeric::eval(t, &[]).unwrap_or(numeric::c(f64::NAN, 0.0)))]).is_some_and(|v| v.abs() < 1e-6));
                let poly = sp::coeffs(&sp::numden(&res).0, &x).is_some();
                if poly {
                    out.notes.push("These are all the roots, real and complex, as decimals. No expression in square roots was found.".into());
                } else if !sol.complete {
                    out.notes.push("These are the real solutions found by a numerical search; there may be others.".into());
                }
                return if ok { (Checked, "Substituting each value back leaves a residual near zero".into()) } else { none() };
            }
            let each = sol.roots.iter().all(|t| check::prove_zero(&subst(&res, &x, t)) || check::prove_zero(&res.subst_raw(&x, t)));
            // Families r + C[1] p: the base value works, and shifting x by p changes nothing.
            let c1 = Expr::call("C", vec![i(1)]);
            let each = each
                || sol.roots.iter().all(|t| {
                    let base = subst(t, &c1, &i(0));
                    let p = sp::expand(&sub(&subst(t, &c1, &i(1)), &base));
                    let shifted = res.subst_raw(&x, &add(&x, &p));
                    // Members of a family can hit a zero of the denominator, so test the numerator and say so
                    let (top, den) = sp::numden(&res);
                    if den.contains(&x) && t.contains(&c1) {
                        let c = Expr::call("Unequal", vec![den, i(0)]);
                        let shifted = top.subst_raw(&x, &add(&x, &p));
                        out.conditions.extend(tidy_condition(&c));
                        return check::prove_zero(&subst(&top, &x, &base)) && check::prove_equal(&shifted, &top);
                    }
                    check::prove_zero(&subst(&res, &x, &base)) && (p.is_int(0) || check::prove_equal(&shifted, &res))
                });
            if sol.roots.iter().any(|t| t.contains(&c1)) {
                out.notes.push("C[1] stands for any integer.".into());
            }
            match (each, sol.complete) {
                (true, true) => proved("Each solution satisfies the equation exactly, and together they account for all of its roots"),
                (true, false) => {
                    out.notes.push("Each solution shown is exact. The checker did not prove that there are no others.".into());
                    proved("Each solution satisfies the equation exactly; completeness is not proved")
                }
                _ if sol.roots.iter().all(|t| numeric::agree(&subst(&res, &x, t), &i(0)).is_some()) => {
                    (Checked, "Each solution satisfies the equation numerically".into())
                }
                _ => none(),
            }
        }
        ("Solve", [e, ..]) => {
            let eqs = e.args_of("List").or(e.args_of("And")).map_or(vec![e.clone()], |v| v.to_vec());
            if r.args().is_empty() {
                out.words = Some("There are no solutions".into());
                return (Unverified, "Found by elimination; not independently verified".into());
            }
            let ok = r.args().iter().all(|sol| {
                eqs.iter().all(|q| {
                    let g = sol.args().iter().fold(solve::residual(q), |g, t| subst(&g, &t.args()[0], &t.args()[1]));
                    check::prove_zero(&g)
                })
            });
            if ok { proved("Every solution shown satisfies every equation exactly") } else { none() }
        }
        ("Reduce", [e, ..]) => {
            // Compare truth of both sides on a grid, including near the boundaries
            let Some(x) = main_var(e) else { return none() };
            let mut n = 0;
            for k in -400..400 {
                let t = k as f64 * 0.0517 + 0.0031;
                let side = |c: &Expr| truth(c, &x, t);
                match (side(e), side(r)) {
                    (Some(a), Some(b)) if a == b => n += 1,
                    (None, Some(false)) => n += 1,
                    _ => return none(),
                }
            }
            (Checked, format!("The answer and the original inequality agree at {n} test values"))
        }
        ("Sum", [f0, sp]) => {
            let Some([k, lo, hi]) = sp.args_of("List") else { return none() };
            if r.is_sym("Infinity") {
                out.words = Some("This sum diverges: it grows without bound".into());
                return (Unverified, "Found from a formula for the partial sums; not independently verified".into());
            }
            if hi.as_sym().is_some() && !is_infinite(hi) && check::prove_sum(r, f0, k, lo, hi) {
                return proved("Proved by induction: the first term matches and each further term adds exactly the right amount");
            }
            if let (Some(p), Some(t)) = (lo.as_i64(), hi.as_i64()) {
                if t - p < 2000 {
                    return equal_verdict(&plus((p..=t).map(|j| subst(f0, k, &i(j))).collect()), r, "Added term by term by exact arithmetic");
                }
            }
            if let (true, Some(l), Some(v)) = (hi.is_sym("Infinity"), lo.as_i64(), numeric::real(r)) {
                // Partial sums with Aitken extrapolation
                let part = |n: i64| (l..l + n).map(|j| numeric::at(f0, k, j as f64)).sum::<Option<f64>>();
                if let (Some(a), Some(b), Some(c)) = (part(4000), part(8000), part(16000)) {
                    let den = (c - b) - (b - a);
                    let lim = if den.abs() < 1e-14 { c } else { c - (c - b) * (c - b) / den };
                    if (lim - v).abs() < 1e-5 * (1.0 + v.abs()) {
                        return (Checked, "Adding thousands of terms numerically approaches this value".into());
                    }
                }
            }
            if let (true, false) = (hi.is_sym("Infinity"), r.variables().is_empty()) {
                out.notes.push("This closed form holds where the series converges.".into());
            }
            none()
        }
        ("DSolve", [e, y, x]) => {
            let y0 = if let Node::Fn(h, _) = &**y { h.clone() } else { y.clone() };
            let Some(sol) = r.args().first().and_then(|l| l.args().first()).map(|t| t.args()[1].clone()) else { return none() };
            let eqs = e.args_of("List").map_or(vec![e.clone()], |v| v.to_vec());
            let mut all = true;
            for q in &eqs {
                if let (Some(ode), 1) = (discrete::dsolve(q, &y0, x), eqs.len()) {
                    out.steps = ode.steps;
                }
                let g = discrete::ode_residual(q, &y0, x, &sol);
                all &= check::prove_zero(&g);
            }
            if all { proved("Substituting the solution and its derivatives into the equation gives zero exactly") } else { none() }
        }
        ("TangentLine", _) => (Unverified, "Built from the value and the derivative at the point".into()),
        ("Det", [m]) => match discrete::matrix(m).filter(|m| m.len() <= 6) {
            Some(m) => equal_verdict(&discrete::leibniz(&m), r, "The permutation formula gives the same determinant"),
            None => none(),
        },
        ("Inverse", [m]) => match (discrete::matrix(m), discrete::matrix(r)) {
            (Some(m), Some(v)) => equal_verdict(&discrete::from_matrix(&discrete::dot(&m, &v).unwrap()), &discrete::from_matrix(&discrete::identity(m.len())), "Multiplying the matrix by the answer gives the identity exactly"),
            _ => none(),
        },
        ("LinearSolve", [m, b]) => match (discrete::matrix(m), r.args_of("List"), b.args_of("List")) {
            (Some(m), Some(v), Some(b)) => {
                let p = discrete::dot(&m, &v.iter().map(|t| vec![t.clone()]).collect()).unwrap();
                equal_verdict(&Expr::list(p.into_iter().map(|r| r[0].clone()).collect()), &Expr::list(b.to_vec()), "Multiplying the matrix by the answer gives the right-hand side exactly")
            }
            _ => none(),
        },
        ("Eigenvalues", [m]) => match (discrete::matrix(m), r.args_of("List")) {
            (Some(m), Some(v)) => {
                let x = s("\u{1}l");
                let p = discrete::char_poly(&m, &x);
                let mut mult: Vec<(Expr, u32)> = vec![];
                for t in v {
                    match mult.iter_mut().find(|u| u.0 == *t) {
                        Some(u) => u.1 += 1,
                        None => mult.push((t.clone(), 1)),
                    }
                }
                let lead = i(1);
                let factored = mul(&lead, &times(v.iter().map(|t| sub(&x, t)).collect()));
                if check::prove_equal(&p, &factored) || check::prove_equal(&neg(&p), &factored) {
                    proved("The characteristic polynomial factors exactly over these values")
                } else {
                    (Checked, "Roots of the characteristic polynomial, computed numerically".into())
                }
            }
            _ => none(),
        },
        ("FactorInteger", [n]) => {
            let ps: Vec<(quod_num::Int, i64)> = r.args().iter().filter_map(|t| Some((t.args()[0].as_int()?.clone(), t.args()[1].as_i64()?))).collect();
            let prod = times(ps.iter().map(|(p, k)| powi(&Expr::int(p.clone()), *k)).collect());
            if prod != *n {
                return none();
            }
            if ps.iter().all(|(p, _)| p.abs().is_one() || (prime::is_prime(p) && prime::is_provable_range(p))) {
                proved("The factors multiply back to the number, and each was proved prime")
            } else {
                (Checked, "The factors multiply back exactly; the largest passed strong probable-prime tests, which is not a proof of primality".into())
            }
        }
        ("GCD" | "LCM", ns) if ns.len() > 1 => {
            let v: Option<Vec<quod_num::Int>> = ns.iter().map(|n| n.as_int().cloned()).collect();
            let (Some(v), Some(g)) = (v, r.as_int()) else { return none() };
            let zero = quod_num::Int::ZERO;
            if v.iter().any(|n| n.is_zero()) || g.is_zero() {
                return none();
            }
            // Bezout: a common divisor that is an integer combination is the greatest one.
            // For the least common multiple L, apply the same test to L/n.
            let parts: Vec<quod_num::Int> = if h == "GCD" { v.clone() } else { v.iter().map(|n| g.divrem(n).0).collect() };
            let exact = if h == "GCD" { v.iter().all(|n| n.divrem(g).1 == zero) } else { v.iter().all(|n| g.divrem(n).1 == zero) };
            let target = if h == "GCD" { g.clone() } else { quod_num::Int::ONE };
            let (mut c, mut acc) = (vec![quod_num::Int::ONE], parts[0].clone());
            for p in &parts[1..] {
                let (d, s, t) = acc.xgcd(p);
                c.iter_mut().for_each(|k| *k = &*k * &s);
                c.push(t);
                acc = d;
            }
            let sum = c.iter().zip(&parts).fold(zero, |a, (k, p)| a + k * p);
            if exact && sum.abs() == target.abs() {
                proved(if h == "GCD" { "It divides every number and is an integer combination of them, so no larger divisor exists" } else { "It is a multiple of every number, and the cofactors have no common divisor, so no smaller multiple exists" })
            } else {
                none()
            }
        }
        ("Mean", [l]) => equal_verdict(&div(&plus(l.args().to_vec()), &i(l.args().len() as i64)), r, "Recomputed from the sum and the count"),
        ("PrimeQ", [n]) => match n.as_int() {
            Some(n) if r.is_sym("False") || prime::is_provable_range(n) => proved("Decided by a deterministic primality test"),
            Some(_) => (Checked, "Passed strong probable-prime tests, which is not a proof at this size".into()),
            None => none(),
        },
        ("N", [e, rest @ ..]) => {
            if !rest.is_empty() {
                return proved("Computed with interval arithmetic that encloses the true value, so every digit shown is correct");
            }
            match (numeric::digits(e, 17).and_then(|d| numeric::real(&d)), numeric::real(r)) {
                (Some(a), Some(b)) if (a - b).abs() <= 1e-13 * a.abs() => (Checked, "Matches a guaranteed enclosure to at least 13 digits".into()),
                _ => (Unverified, "Machine-precision arithmetic".into()),
            }
        }
        _ => none(),
    }
}
fn truth(c: &Expr, x: &Expr, t: f64) -> Option<bool> {
    if c.is_sym("True") || c.is_sym("False") {
        return Some(c.is_sym("True"));
    }
    match c.head_name()? {
        "Or" => c.args().iter().map(|p| truth(p, x, t)).try_fold(false, |a, b| Some(a | b?)),
        "And" => c.args().iter().map(|p| truth(p, x, t)).try_fold(true, |a, b| Some(a & b?)),
        h => {
            let v: Option<Vec<f64>> = c.args().iter().map(|e| numeric::at(e, x, t).filter(|v| v.is_finite())).collect();
            let v = v?;
            Some(v.windows(2).all(|w| match h {
                "Less" => w[0] < w[1],
                "Greater" => w[0] > w[1],
                "LessEqual" => w[0] <= w[1],
                "GreaterEqual" => w[0] >= w[1],
                "Unequal" => w[0] != w[1],
                _ => w[0] == w[1],
            }))
        }
    }
}
fn title(h: &str) -> &str {
    match h {
        "D" => "Derivative",
        "Integrate" => "Integral",
        "Limit" => "Limit",
        "Series" => "Series expansion",
        "Solve" | "NSolve" => "Solutions",
        "Reduce" => "Solution set",
        "DSolve" => "Differential equation",
        "Sum" => "Sum",
        "Product" => "Product",
        "Simplify" | "FullSimplify" => "Simplified form",
        "Expand" => "Expanded form",
        "Factor" => "Factored form",
        "Apart" => "Partial fractions",
        "FactorInteger" => "Prime factorization",
        "PrimeQ" => "Primality",
        "Det" => "Determinant",
        "Inverse" => "Inverse matrix",
        "Eigenvalues" => "Eigenvalues",
        "Eigenvectors" => "Eigenvectors",
        "N" => "Decimal value",
        "Plot" => "Plot",
        "TangentLine" => "Tangent line",
        "FunctionDomain" => "Domain",
        _ => "Result",
    }
}

// ---------- plots ----------
const SAMPLES: usize = 801;
fn sample(e: &Expr, x: &Expr, a: f64, b: f64) -> Vec<Option<f64>> {
    (0..SAMPLES).map(|k| numeric::at(e, x, a + (b - a) * k as f64 / (SAMPLES - 1) as f64).filter(|v| v.is_finite())).collect()
}
fn plot_of(es: &[Expr], x: &Expr, a: f64, b: f64) -> Option<Plot> {
    let mut curves = vec![];
    for e in es {
        if e.variables().iter().any(|v| v != x) {
            continue;
        }
        let v = sample(e, x, a, b);
        if v.iter().flatten().count() >= SAMPLES / 20 {
            curves.push((e.to_string(), v));
        }
    }
    if curves.is_empty() { None } else { Some(Plot { x: x.clone(), from: a, to: b, curves }) }
}
/// A window that shows the interesting part: roots if there are any, one or two periods for trig.
fn window(e: &Expr, x: &Expr) -> (f64, f64) {
    if e.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot"))) {
        return (-7.0, 7.0);
    }
    let mut r: Vec<f64> = solve::solve(e, x).map(|v| v.roots.iter().filter_map(numeric::real).filter(|v| v.abs() < 1e4).collect()).unwrap_or_default();
    r.sort_by(f64::total_cmp);
    match (r.first(), r.last()) {
        (Some(a), Some(b)) => {
            let w = if b - a < 1e-9 { 5.0 } else { ((b - a) * 0.25).max(1.0) };
            ((a - w).floor(), (b + w).ceil())
        }
        _ => (-5.0, 5.0),
    }
}

// ---------- the answer ----------
fn no_answer(h: &str) -> String {
    match h {
        "Integrate" => "No closed form was found. That is not a proof that none exists.",
        "Limit" => "This limit could not be determined.",
        "Solve" => "No solution method applied. The equation may be too hard, or it may hold on whole intervals rather than at single values.",
        "DSolve" => "No method applied. Linear equations with constant coefficients, first-order linear equations and separable equations are supported.",
        "Sum" => "No closed form was found for this sum.",
        "Reduce" => "This inequality is outside what can be solved so far.",
        _ => "This stayed unevaluated: the function is unknown or its arguments are not supported.",
    }
    .into()
}
fn unevaluated(h: &str, r: &Expr) -> bool {
    r.any(&mut |t| t.head_name() == Some(h)) && matches!(h, "Integrate" | "Limit" | "Solve" | "DSolve" | "Sum" | "Reduce" | "Series" | "Det" | "Inverse" | "Eigenvalues")
}
fn held_args(en: &mut Engine, h: &str, a: &[Expr]) -> Vec<Expr> {
    a.iter()
        .enumerate()
        .map(|(k, x)| match (h, x.args_of("List")) {
            // Keep the bound variable of {x, a, b} as a name
            ("Sum" | "Plot" | "Product" | "NIntegrate", Some(v)) if k > 0 && !v.is_empty() => {
                Expr::list(v.iter().enumerate().map(|(j, t)| if j == 0 { t.clone() } else { en.run(t).unwrap_or(t.clone()) }).collect())
            }
            _ => en.run(x).unwrap_or(x.clone()),
        })
        .collect()
}
pub fn answer(en: &mut Engine, src: &str) -> Result<Answer, String> {
    match interpret(src)? {
        Request::Math(e) => answer_expr(en, &e, true),
        Request::Convert(v, a, b) => conversion(&v, &a, &b),
        Request::Constant(n, to) => {
            let (v, u, name) = units::constant(&n).unwrap();
            let mut r = match to {
                Some(to) => conversion(&v, u, &to)?,
                None => {
                    let mut r = Answer::new("Physical constant");
                    r.result = Some(Expr::rat(v.clone()));
                    r.words = Some(format!("{} {u}", short(&v)));
                    r
                }
            };
            r.grade = Proved;
            r.reason = "Exact by definition in the International System of Units (SI)".into();
            r.notes.push(format!("{name} = {} {u}, fixed by the SI definition or by convention.", short(&v)));
            Ok(r)
        }
    }
}
fn short(v: &Rat) -> String {
    let e = Expr::rat(v.clone());
    if v.is_int() && v.num().to_string().len() < 16 {
        return v.num().to_string();
    }
    numeric::digits(&e, 12).map_or(e.to_string(), |d| {
        let t = d.to_string();
        match (t.contains('.'), t.contains(['*', 'e', '^', '`'])) {
            (true, false) => t.trim_end_matches('0').trim_end_matches('.').into(),
            _ => t,
        }
    })
}
fn conversion(v: &Rat, a: &str, b: &str) -> Result<Answer, String> {
    let c = units::convert(v, a, b).ok_or("I don't know one of those units")??;
    let mut r = Answer::new("Unit conversion");
    r.words = Some(format!("{} {} = {} {}", short(v), c.from, short(&c.value), c.to));
    r.result = Some(Expr::rat(c.value.clone()));
    r.grade = Proved;
    r.reason = "Exact arithmetic with the legal definitions of both units".into();
    if !c.offset {
        r.notes.push(format!("To go from {} to {}, multiply by exactly {}.", c.from, c.to, c.factor));
    }
    Ok(r)
}
pub fn answer_expr(en: &mut Engine, e: &Expr, extras: bool) -> Result<Answer, String> {
    en.printed.clear();
    let h = e.head_name().unwrap_or("");
    let user = en.is_defined(e);
    let mut out = Answer::new(title(h));
    out.input = Some(e.clone());
    if h == "Plot" {
        let a = held_args(en, h, e.args());
        let [f0, sp] = &a[..] else { return Err("Write plots as Plot[f, {x, a, b}]".into()) };
        let Some([x, p, q]) = sp.args_of("List") else { return Err("Write plots as Plot[f, {x, a, b}]".into()) };
        let (Some(p), Some(q)) = (numeric::real(p), numeric::real(q)) else { return Err("The plot range must be real numbers".into()) };
        if p >= q {
            return Err("The plot range must go from a smaller number to a larger one".into());
        }
        let fs = f0.args_of("List").map_or(vec![f0.clone()], |v| v.to_vec());
        out.plot = plot_of(&fs, x, p, q);
        if out.plot.is_none() {
            return Err("There are no real values to plot in that range".into());
        }
        out.grade = NoClaim;
        out.reason = format!("Sampled at {SAMPLES} points in machine precision; features narrower than the spacing can be missed");
        return Ok(out);
    }
    if h == "FunctionDomain" {
        let f0 = en.run(&e.args()[0])?;
        let c = conditions(&[&e.args()[0], &f0]);
        out.result = Some(match c.len() {
            0 => Expr::bool(true),
            1 => c[0].clone(),
            _ => Expr::call("And", c),
        });
        if out.result.as_ref().unwrap().is_sym("True") {
            out.words = Some("All real numbers".into());
        }
        out.reason = "Collected from every denominator, logarithm and root; not independently verified".into();
        return Ok(out);
    }
    // A bare equation asks either "is this true?" or "for which x?"
    if matches!(h, "Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual") && !user && !e.variables().is_empty() && e.args().len() == 2 {
        let (a, b) = (&e.args()[0], &e.args()[1]);
        if h == "Equal" && check::prove_equal(a, b) {
            out.title = "Identity".into();
            out.result = Some(Expr::bool(true));
            out.words = Some("True wherever both sides are defined".into());
            out.grade = Proved;
            out.reason = "The checker proved that both sides are equal".into();
            out.conditions = conditions(&[a, b]);
            return Ok(out);
        }
        // y = f(x) is a graph
        if let (true, Some(x)) = (h == "Equal" && a.is_sym("y") && !b.contains(a), main_var(b)) {
            if b.variables().len() == 1 {
                let (p, q) = window(b, &x);
                out.title = "Function".into();
                out.result = Some(e.clone());
                out.plot = plot_of(std::slice::from_ref(b), &x, p, q);
                out.grade = NoClaim;
                if extras {
                    let b = en.run(b)?;
                    out.related = related(en, &b);
                }
                return Ok(out);
            }
        }
        let x = main_var(e).unwrap();
        let e2 = Expr::call(if h == "Equal" { "Solve" } else { "Reduce" }, vec![e.clone(), x]);
        return answer_expr(en, &e2, extras);
    }
    let r = match en.run(e) {
        Err(m) if m.starts_with("This integral diverges") => {
            out.words = Some(m);
            out.reason = "Found by examining the integrand near its singular points; not independently verified".into();
            if let Some([x, p, q]) = e.args().get(1).and_then(|s| s.args_of("List")) {
                if let (Some(p), Some(q)) = (numeric::real(p).filter(|v| v.is_finite()), numeric::real(q).filter(|v| v.is_finite())) {
                    out.plot = plot_of(&e.args()[..1], x, p.min(q), p.max(q));
                }
            }
            return Ok(out);
        }
        r => r?,
    };
    let user = user || en.is_defined(e);
    out.printed = std::mem::take(&mut en.printed);
    en.history.push(r.clone());
    if r.is_sym("Null") {
        out.words = Some(if out.printed.is_empty() { "Done".into() } else { out.printed.join("\n") });
        out.grade = NoClaim;
        return Ok(out);
    }
    out.result = Some(r.clone());
    if unevaluated(h, &r) {
        out.words = Some(no_answer(h));
        out.result = None;
        out.grade = NoClaim;
        if h == "Integrate" && e.args().len() == 2 {
            out.plot = main_var(&e.args()[0]).and_then(|x| plot_of(&e.args()[..1], &x, -5.0, 5.0));
        }
        return Ok(out);
    }
    if ["ComplexInfinity", "Indeterminate"].iter().any(|n| r.is_sym(n)) && h != "Limit" {
        out.words = Some("Undefined: this divides by zero or has no single value".into());
        out.reason = "Reported by the evaluator".into();
        return Ok(out);
    }
    let floaty = r.any(&mut |t| matches!(&**t, Node::Real(_)));
    let args = held_args(en, h, e.args());
    let known = title(h) != "Result" || matches!(h, "GCD" | "LCM" | "Mean") || matches!(h, "Together" | "Cancel" | "LinearSolve" | "TrigExpand" | "TrigReduce" | "TrigFactor" | "Collect" | "NSolve");
    let v = if known {
        verify(h, &args, &r, &mut out)
    } else if h == "ReplaceAll" && matches!(e.args()[0].head_name(), Some("D")) && e.args()[1].head_name() == Some("Rule") {
        // derivative at a point
        out.title = "Derivative at a point".into();
        let (d0, rule) = (&e.args()[0], &e.args()[1]);
        let dv = en.run(d0)?;
        out.steps = vec![diff::steps(&d0.args()[0], &rule.args()[0]), Step::new("Substitute the point", dv.clone(), r.clone(), vec![])];
        let v = verify("D", d0.args(), &dv, &mut Answer::new(""));
        let w = equal_verdict(&dv.subst_raw(&rule.args()[0], &rule.args()[1]), &r, &v.1);
        if v.0 == Proved { w } else { v }
    } else if user {
        (Unverified, "Computed by running your definitions; there is no independent check for programs".into())
    } else if floaty {
        (Unverified, "Machine-precision arithmetic".into())
    } else if matches!(h, "Equal" | "Unequal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual") && !floaty && (r.is_sym("True") || r.is_sym("False")) && e.args().iter().all(plain) {
        proved("Decided by an exact proof of equality or by intervals that separate the two sides")
    } else if plain(e) && !r.variables().is_empty() && atoms(e) == atoms(&r) && check::prove_equal(e, &r) {
        out.title = "Expression".into();
        (NoClaim, String::new())
    } else if plain(e) {
        equal_verdict(e, &r, "The checker proved the answer equal to the input")
    } else {
        (Unverified, "Computed by exact arithmetic, but this kind of result has no independent check yet".into())
    };
    (out.grade, out.reason) = v;
    // Decimal companion for exact constants
    if !floaty && r.variables().is_empty() && !matches!(&*r, Node::Dec(..) | Node::Int(_)) {
        out.decimal = numeric::digits(&r, 20).filter(|d| !d.is_int(0));
        // A terminating decimal needs no padding
        if let (Some(q), Some(d)) = (r.as_rat(), out.decimal.clone()) {
            let t = d.to_string();
            let u = t.trim_end_matches('0').trim_end_matches('.');
            if t.contains('.') && Rat::parse(u) == Some(q.clone()) {
                out.decimal = Some(Expr::dec(q, u.trim_start_matches(['-', '0', '.']).chars().filter(|c| c.is_ascii_digit()).count().max(1) as u32));
            }
        }
        if matches!(h, "Solve") {
            let ds: Vec<Expr> = r.args().iter().filter_map(|t| Some(t.args().first()?.args().get(1)?.clone())).filter(|t| t.as_int().is_none()).filter_map(|t| numeric::digits(&t, 12)).collect();
            if !ds.is_empty() && ds.len() <= 8 {
                out.notes.push(format!("Decimal values: {}", ds.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(", ")));
            }
        }
    }
    // Conditions, derivation and picture
    match (h, &args[..]) {
        ("Integrate", [f0, x]) => {
            let (x, range) = match x.args_of("List") {
                Some([x, a, b]) => (x.clone(), Some((a.clone(), b.clone()))),
                _ => (x.clone(), None),
            };
            if range.is_none() {
                out.conditions = conditions(&[f0, &r]);
                if let Some((_, st)) = integrate::integrate(f0, &x) {
                    out.steps = vec![st];
                }
                out.notes.push("Add any constant to get every antiderivative.".into());
                if r.any(&mut |t| t.args_of("Log").is_some_and(|a| a[0].contains(&x) && !positive(&a[0]))) {
                    out.conditions.retain(|c| !(c.head_name() == Some("Greater") || c.head_name() == Some("Less")) || !c.contains(&x));
                    out.notes.push("Where the argument of a logarithm is negative, use ln|u| in place of ln u; the derivative is the same.".into());
                }
            } else {
                out.conditions = conditions(&[&r]);
            }
            let w = match range.as_ref().and_then(|(a, b)| numeric::real(a).zip(numeric::real(b))) {
                Some((a, b)) if a.is_finite() && b.is_finite() => (a.min(b), a.max(b)),
                _ => window(f0, &x),
            };
            let both = if range.is_none() { vec![f0.clone(), r.clone()] } else { vec![f0.clone()] };
            out.plot = plot_of(&both, &x, w.0, w.1);
        }
        ("D", [f0, x]) => {
            out.conditions = conditions(&[f0, &r]);
            if x.args_of("List").is_none() {
                out.steps = vec![diff::steps(f0, x)];
                let w = window(f0, x);
                out.plot = plot_of(&[f0.clone(), r.clone()], x, w.0, w.1);
            }
        }
        ("Simplify" | "FullSimplify" | "Expand" | "Factor" | "Together" | "Cancel" | "Apart", [f0, ..]) => {
            out.conditions = conditions(&[f0, &r]);
            if let ([x], true) = (&r.variables()[..], extras) {
                let w = window(&r, x);
                out.plot = plot_of(std::slice::from_ref(&r), x, w.0, w.1);
            }
        }
        ("Solve", [f0, x]) if f0.args_of("List").is_none() => {
            let extra = std::mem::take(&mut out.conditions);
            out.conditions = conditions(&[&r]);
            out.conditions.extend(extra);
            out.conditions.dedup();
            let x = x.args_of("List").map_or(x.clone(), |v| v[0].clone());
            let g = solve::residual(f0);
            let w = window(&g, &x);
            out.plot = match f0.args_of("Equal") {
                Some([a, b]) if !b.is_number() => plot_of(&[a.clone(), b.clone()], &x, w.0, w.1),
                _ => plot_of(&[g], &x, w.0, w.1),
            };
        }
        ("Limit", [f0, rule, ..]) => {
            if let Some([x, p]) = rule.args_of("Rule") {
                let w = match numeric::real(p) {
                    Some(p) if p.is_finite() => (p - 5.0, p + 5.0),
                    _ if is_neg_infinity(p) => (-50.0, 0.0),
                    _ => (0.0, 50.0),
                };
                out.plot = plot_of(std::slice::from_ref(f0), x, w.0, w.1);
            }
        }
        ("Series", [f0, sp]) => {
            if let Some([x, p, _]) = sp.args_of("List") {
                let n = en.run(&Expr::call("Normal", vec![r.clone()])).unwrap_or(r.clone());
                if let Some(p) = numeric::real(p).filter(|p| p.is_finite()) {
                    out.plot = plot_of(&[f0.clone(), n.clone()], x, p - 4.0, p + 4.0);
                    // The remainder must shrink faster than the last kept power
                    let e1 = |h: f64| Some((numeric::at(f0, x, p + h)? - numeric::at(&n, x, p + h)?).abs());
                    let degree = sp.args()[2].as_i64().unwrap_or(1).clamp(1, 40) as i32;
                    let good = |s: f64| e1(0.1 * s).zip(e1(0.05 * s)).map(|(a, b)| b <= 2.0 * a / 2f64.powi(degree) + 1e-13);
                    match (good(1.0), good(-1.0)) {
                        (Some(true), Some(false)) => out.notes.push(format!("This expansion holds only for {x} above {}.", args[1].args()[1])),
                        (Some(true), _) | (None, Some(true)) => {
                            (out.grade, out.reason) = (Checked, "The error shrinks at the expected rate as the point is approached".into());
                        }
                        _ => {}
                    }
                }
            }
        }
        ("Sum", _) => out.conditions = conditions(&[&r]),
        ("TangentLine", [f0, x, p]) => {
            if let (Some(p), Some([_, l])) = (numeric::real(p), r.args_of("Equal")) {
                out.plot = plot_of(&[f0.clone(), l.clone()], x, p - 4.0, p + 4.0);
                let g = sub(f0, l);
                let at = |e: &Expr| check::prove_zero(&subst(e, x, &args[2]));
                if at(&g) && check::diff(&g, x).is_some_and(|d| at(&d)) {
                    (out.grade, out.reason) = proved("The line meets the curve at the point and has the same slope there, both exactly");
                }
            }
        }
        _ if plain(e) => {
            let (a, b) = (conditions(&[e]), ());
            let _ = b;
            out.conditions = a;
            let vs = r.variables();
            if vs.len() == 1 && !user {
                let w = window(&r, &vs[0]);
                out.plot = plot_of(std::slice::from_ref(&r), &vs[0], w.0, w.1);
            }
            if extras && !user {
                out.related = related(en, &r);
            }
        }
        _ => {}
    }
    // "x < 0 or x > 0" adds nothing next to "x > 0"
    let all = out.conditions.clone();
    out.conditions.retain(|c| c.args_of("Or").is_none_or(|o| !o.iter().any(|p| all.contains(p))));
    out.conditions.truncate(8);
    Ok(out)
}
/// The numbers and names in e, ignoring signs and ones: unchanged means nothing was simplified.
fn atoms(e: &Expr) -> Vec<String> {
    let mut v = vec![];
    fn go(e: &Expr, v: &mut Vec<String>) {
        match &**e {
            Node::Fn(_, a) => a.iter().for_each(|t| go(t, v)),
            _ => v.push(e.to_string().trim_start_matches('-').to_string()),
        }
    }
    go(e, &mut v);
    v.retain(|t| t != "1");
    v.sort();
    v
}
/// Only arithmetic and named functions: the input denotes the same object as the output.
fn plain(e: &Expr) -> bool {
    match &**e {
        Node::Str(_) => false,
        Node::Fn(h, a) => h.as_sym().is_some_and(|h| matches!(h.name(), "Plus" | "Times" | "Power" | "Factorial" | "Binomial" | "Sqrt" | "Exp" | "Subtract" | "Divide" | "Minus" | "Gamma" | "Mod") || numeric::supported(h.name())) && a.iter().all(plain),
        _ => true,
    }
}
/// What else someone who typed this probably wants to know.
fn related(en: &mut Engine, e: &Expr) -> Vec<Related> {
    let mut out = vec![];
    let vs = e.variables();
    let mut ask = |t: &str, h: &str, a: Vec<Expr>| {
        let q = Expr::call(h, a);
        if let Ok(r) = answer_expr(en, &q, false) {
            if let Some(v) = r.result.filter(|v| v != e && r.words.is_none() && !unevaluated(h, v)) {
                // A side result must stand on its own, so conditions or a missing check rule it out
                if v.leaves() < 160 && r.grade != Unverified && !(h == "Solve" && !r.conditions.is_empty() && v.contains(&Expr::call("C", vec![i(1)]))) {
                    let si = sp::simplify(&v);
                    let v = if h == "D" && si.leaves() + 2 < v.leaves() && check::prove_equal(&si, &v) { si } else { v };
                    out.push(Related { title: t.into(), result: v, grade: r.grade, query: q.to_string() });
                }
            }
        }
    };
    if let Some(n) = e.as_int() {
        if n.bits() > 1 && n.bits() < 200 {
            ask("Prime factorization", "FactorInteger", vec![e.clone()]);
        }
        return out;
    }
    if vs.is_empty() || vs.len() > 3 {
        return out;
    }
    let x = main_var(e).unwrap();
    let alt = sp::factor(e);
    let product = alt.args_of("Times").or(alt.args_of("Power")).is_some();
    if alt != *e && product {
        ask("Factored form", "Factor", vec![e.clone()]);
    }
    let ex = sp::expand(e);
    if ex != *e && !sp::numden(e).1.contains(&x) && sp::coeffs(&ex, &x).is_some() {
        ask("Expanded form", "Expand", vec![e.clone()]);
    }
    let si = sp::simplify(e);
    if si != *e && si != ex && !(product && si == alt) {
        ask("Simplified form", "Simplify", vec![e.clone()]);
    }
    ask(if vs.len() == 1 { "Roots" } else { "Zeros" }, "Solve", vec![eqn(e, &i(0)), x.clone()]);
    ask("Derivative", "D", vec![e.clone(), x.clone()]);
    ask("Indefinite integral", "Integrate", vec![e.clone(), x.clone()]);
    ask("Series at 0", "Series", vec![e.clone(), Expr::list(vec![x, i(0), i(5)])]);
    out.retain(|r| r.title != "Series at 0" || sp::coeffs(e, &main_var(e).unwrap()).is_none());
    out
}

// ---------- JSON ----------
fn js(t: &str) -> String {
    let mut o = String::with_capacity(t.len() + 2);
    o.push('"');
    for c in t.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
fn arr(v: impl Iterator<Item = String>) -> String {
    format!("[{}]", v.collect::<Vec<_>>().join(","))
}
fn ex(e: &Expr) -> String {
    let mut t = e.to_string();
    if t.len() > 200_000 {
        t = format!("{}…", t.chars().take(200_000).collect::<String>());
    }
    let big = e.leaves() > 4000;
    format!("{{\"text\":{},\"mathml\":{},\"tex\":{}}}", js(&t), if big { "null".into() } else { js(&to_mathml(e)) }, if big { "null".into() } else { js(&to_tex(e)) })
}
/// A request as a person would say it: a verb, and the mathematics it applies to.
fn reading(e: &Expr) -> String {
    let h = e.head_name().unwrap_or("");
    let verb = match h {
        "Solve" | "NSolve" | "Reduce" => "Solve",
        "DSolve" => "Solve the differential equation",
        "Simplify" | "FullSimplify" => "Simplify",
        "Factor" => "Factor",
        "FactorInteger" => "Factor into primes",
        "Expand" => "Expand",
        "Apart" => "Split into partial fractions",
        "Series" => "Expand in a series",
        "N" => "Decimal value of",
        "Det" => "Determinant of",
        "Inverse" => "Inverse of",
        "Transpose" => "Transpose of",
        "RowReduce" => "Row reduce",
        "Eigenvalues" => "Eigenvalues of",
        "Eigenvectors" => "Eigenvectors of",
        "PrimeQ" => "Is this prime?",
        "TangentLine" => "Tangent line to",
        "FunctionDomain" => "Domain of",
        "Plot" => "Plot",
        "Mean" => "Mean of",
        "Median" => "Median of",
        "Divisors" => "Divisors of",
        _ => return format!("{{\"verb\":null,\"mathml\":{}}}", if e.leaves() < 400 { js(&to_mathml(e)) } else { "null".into() }),
    };
    let what = e.args().first().filter(|w| w.leaves() < 400);
    let mut tail = String::new();
    if matches!(h, "Solve" | "NSolve") {
        if let Some(v) = e.args().get(1) {
            let vs = v.args_of("List").map_or(vec![v.clone()], |v| v.to_vec());
            tail = format!("for {}", vs.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" and "));
        }
    }
    if h == "TangentLine" && e.args().len() == 3 {
        tail = format!("at {} = {}", e.args()[1], e.args()[2]);
    }
    if h == "Series" {
        if let Some([x, a, n]) = e.args().get(1).and_then(|s| s.args_of("List")) {
            tail = format!("at {x} = {a}, up to degree {n}");
        }
    }
    if h == "N" && e.args().len() == 2 {
        tail = format!("to {} digits", e.args()[1]);
    }
    format!("{{\"verb\":{},\"mathml\":{},\"tail\":{}}}", js(verb), what.map_or("null".into(), |w| js(&to_mathml(w))), js(&tail))
}
/// Solutions as equations, factorizations as products: what a person would write.
fn lines(h: &str, r: &Expr) -> Vec<Expr> {
    let rule = |t: &Expr| t.args_of("Rule").filter(|a| a.len() == 2).map(|a| eqn(&a[0], &a[1]));
    match h {
        "Solve" | "NSolve" | "DSolve" => {
            let v: Option<Vec<Expr>> = r.args().iter().map(|sol| {
                let mut q: Vec<Expr> = sol.args_of("List")?.iter().map(rule).collect::<Option<_>>()?;
                Some(if q.len() == 1 { q.pop()? } else { Expr::call("And", q) })
            }).collect();
            v.unwrap_or_default()
        }
        "FactorInteger" => {
            let v: Vec<Expr> = r.args().iter().filter(|t| t.args().len() == 2).map(|t| if t.args()[1].is_int(1) { t.args()[0].clone() } else { Expr::call("Power", t.args().to_vec()) }).collect();
            if v.len() == 1 { v } else { vec![Expr::call("Times", v)] }
        }
        _ => vec![],
    }
}
fn result_js(h: &str, r: &Expr) -> String {
    let l = lines(h, r);
    let body = ex(r);
    format!("{},\"lines\":{}}}", &body[..body.len() - 1], arr(l.iter().take(40).map(|e| js(&to_mathml(e)))))
}
/// Was this line of the derivation confirmed on its own by the checker?
fn step_ok(s: &Step) -> bool {
    match (s.lhs.head_name(), s.lhs.args()) {
        (Some("Integrate"), [f0, x]) if x.args_of("List").is_none() => check::prove_derivative(&s.rhs, x, f0),
        (Some("D"), [f0, x]) if x.args_of("List").is_none() => check::prove_derivative(f0, x, &s.rhs),
        _ => plain(&s.lhs) && plain(&s.rhs) && check::prove_equal(&s.lhs, &s.rhs),
    }
}
/// A rule as an array of text and {mathml} pieces; formulas are marked ⟦like this⟧.
fn rule_js(r: &str) -> String {
    let mut out = vec![];
    for (k, part) in r.split(['⟦', '⟧']).enumerate() {
        match quod_expr::parse(part) {
            Ok(e) if k % 2 == 1 => out.push(format!("{{\"mathml\":{}}}", js(&to_mathml(&e)))),
            _ if part.is_empty() => {}
            _ => out.push(js(part)),
        }
    }
    arr(out.into_iter())
}
fn step_js(s: &Step, depth: u32, left: &mut u32) -> String {
    *left = left.saturating_sub(1);
    let ok = *left > 0 && step_ok(s);
    let kids = if depth < 12 && *left > 0 { arr(s.kids.iter().map(|k| step_js(k, depth + 1, left)).collect::<Vec<_>>().into_iter()) } else { "[]".into() };
    let show = |e: &Expr| js(&to_mathml(e));
    format!("{{\"rule\":{},\"lhs\":{},\"rhs\":{},\"text\":{},\"checked\":{ok},\"leads\":{},\"steps\":{kids}}}", rule_js(&s.rule), show(&s.lhs), show(&s.rhs), js(&format!("{} = {}", s.lhs, s.rhs)), matches!(s.lhs.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual")))
}
pub fn to_json(src: &str, a: &Result<Answer, String>) -> String {
    let a = match a {
        Err(m) => return format!("{{\"ok\":false,\"query\":{},\"error\":{}}}", js(src), js(m)),
        Ok(a) => a,
    };
    let opt = |e: &Option<Expr>| e.as_ref().map_or("null".into(), ex);
    let num = |v: f64| if v.is_finite() { format!("{:.6e}", v) } else { "null".into() };
    let plot = a.plot.as_ref().map_or("null".to_string(), |p| {
        let cs = arr(p.curves.iter().map(|(l, v)| {
            let label = quod_expr::parse(l).map(|e| js(&to_mathml(&e))).unwrap_or("null".into());
            format!("{{\"label\":{},\"mathml\":{label},\"y\":{}}}", js(l), arr(v.iter().map(|y| y.map_or("null".into(), num))))
        }));
        format!("{{\"x\":{},\"from\":{},\"to\":{},\"curves\":{cs}}}", js(&p.x.to_string()), p.from, p.to)
    });
    let mut left = 60;
    format!(
        "{{\"ok\":true,\"query\":{},\"title\":{},\"input\":{},\"result\":{},\"words\":{},\"grade\":{},\"reason\":{},\"decimal\":{},\"conditions\":{},\"notes\":{},\"steps\":{},\"related\":{},\"printed\":{},\"defines\":{},\"reading\":{},\"plot\":{plot}}}",
        js(src),
        js(&a.title),
        opt(&a.input),
        a.result.as_ref().map_or("null".into(), |r| result_js(a.input.as_ref().and_then(|i| i.head_name()).unwrap_or(""), r)),
        a.words.as_ref().map_or("null".into(), |w| js(w)),
        js(a.grade.name()),
        js(&a.reason),
        opt(&a.decimal),
        arr(a.conditions.iter().map(ex)),
        arr(a.notes.iter().map(|n| js(n))),
        arr(a.steps.iter().map(|s| step_js(s, 0, &mut left)).collect::<Vec<_>>().into_iter()),
        arr(a.related.iter().map(|r| format!("{{\"title\":{},\"result\":{},\"grade\":{},\"query\":{}}}", js(&r.title), result_js(r.query.split('[').next().unwrap_or(""), &r.result), js(r.grade.name()), js(&r.query)))),
        arr(a.printed.iter().map(|p| js(p))),
        a.input.as_ref().is_some_and(|e| e.any(&mut |t| matches!(t.head_name(), Some("Set" | "SetDelayed" | "Clear" | "AddTo" | "SubtractFrom" | "TimesBy" | "DivideBy" | "Increment" | "Decrement")))),
        a.input.as_ref().map_or("null".into(), reading),
    )
}

/// How the input so far would be read, as JSON with MathML; used while typing.
pub fn preview(src: &str) -> String {
    match interpret(src) {
        Ok(Request::Math(e)) if e.leaves() < 400 => format!("{{\"ok\":true,\"reading\":{},\"text\":{}}}", reading(&e), js(&e.to_string())),
        Ok(Request::Convert(v, a, b)) => format!("{{\"ok\":true,\"reading\":null,\"text\":{}}}", js(&format!("{} {a} in {b}", short(&v)))),
        Ok(Request::Constant(n, to)) => format!("{{\"ok\":true,\"reading\":null,\"text\":{}}}", js(&to.map_or(n.clone(), |t| format!("{n} in {t}")))),
        Ok(_) => "{\"ok\":false}".into(),
        Err(m) => format!("{{\"ok\":false,\"error\":{}}}", js(&m)),
    }
}
