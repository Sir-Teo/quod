//! Tests a result by means that do not depend on how it was found. The checker sees the
//! question as it was typed wherever it can read it, so an evaluator bug cannot hide.
use crate::answer::Answer;
use crate::arith::*;
use crate::natural::main_var;
use crate::series::{limit, limit_evidence, tried, Evidence, Side};
use crate::verdict::Verdict;
use crate::{cases, conditions::tidy_condition, discrete, integrate, numeric, ode, simplify as sp, solve};
use quod_check::{self as check, Proof};
use quod_expr::{Expr, Node};
use quod_num::{prime, Int, Rat};

fn no_check() -> Verdict {
    Verdict::unverified("This kind of result has no independent check yet")
}
fn no_luck() -> Verdict {
    Verdict::unverified("No independent check succeeded")
}
/// Is the result `r` equal to `a`, the question as typed?
pub fn equal(a: &Expr, r: &Expr, how: &str) -> Verdict {
    if let Some(p) = check::equal(a, r) {
        return Verdict::proved(p, how);
    }
    if same_atoms(a, r) {
        return Verdict::none("Quod could not simplify this further");
    }
    if a.variables().is_empty() && r.variables().is_empty() {
        if let Some(v) = numeric::ball(&sub(a, r), &[], 400) {
            return if v.contains_zero() {
                Verdict::checked("Agrees with a separate evaluation of the input to more than 80 digits")
            } else {
                Verdict::against("A separate evaluation disagrees with this result, so do not rely on it")
            };
        }
    }
    match numeric::agree(a, r) {
        Some(1) => Verdict::checked("Agrees with a separate machine-precision evaluation"),
        Some(n) => Verdict::checked(format!("Agrees with the input at {n} sample points; no exact proof was found")),
        None => no_luck(),
    }
}
/// Made of the same numbers and names, ignoring signs and ones: nothing was simplified.
fn same_atoms(a: &Expr, b: &Expr) -> bool {
    fn go(e: &Expr, v: &mut Vec<String>) {
        match e.node() {
            Node::Fn(h, a) if matches!(h.as_sym().map(|h| h.name()), Some("Plus" | "Times" | "Subtract" | "Minus" | "List")) => a.iter().for_each(|t| go(t, v)),
            Node::Fn(h, a) => {
                v.push(h.to_string());
                a.iter().for_each(|t| go(t, v));
            }
            _ => v.push(e.to_string().trim_start_matches('-').to_string()),
        }
    }
    let list = |e| {
        let mut v = vec![];
        go(e, &mut v);
        v.retain(|t| t != "1");
        v.sort();
        v
    };
    list(a) == list(b)
}
pub fn conj(e: &Expr) -> Vec<Expr> {
    match (e.head_name(), e.args()) {
        // 1 <= x < 5 inside a list is an And of its own
        (Some("List" | "And"), v) => v.iter().flat_map(conj).collect(),
        (Some("Inequality"), v) if v.len() > 2 && v.len() % 2 == 1 => v.windows(3).step_by(2).map(|w| Expr::apply(w[1].clone(), vec![w[0].clone(), w[2].clone()])).collect(),
        _ => vec![e.clone()],
    }
}
/// lhs - rhs, left for the checker to work out.
pub fn difference(q: &Expr) -> Expr {
    q.args_of("Equal").filter(|a| a.len() == 2).map_or(q.clone(), |a| Expr::call("Subtract", a.to_vec()))
}
/// Is this a relation that is no equation?
pub fn relation(q: &Expr) -> bool {
    matches!(q.head_name(), Some("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Unequal"))
}
/// Of the call `Solve[...]` with the solutions `r`: the statements that there are no others, the strongest one first. Where
/// no domain was given these are one about complex numbers and one about real ones.
pub fn no_others(a: &[Expr], r: &Expr) -> Vec<Whole> {
    let (mut limits, eqs): (Vec<Expr>, Vec<Expr>) = conj(&a[0]).into_iter().filter(|q| !q.is_sym("True")).partition(relation);
    let vars = a.get(1).map_or_else(|| a[0].variables(), |v| v.args_of("List").map_or(vec![v.clone()], |v| v.to_vec()));
    let Some(list) = r.args_of("List").and_then(|v| v.iter().map(|t| t.args_of("List")?.iter().map(|r| r.args_of("Rule").map(|r| (r[0].clone(), r[1].clone()))).collect()).collect::<Option<Vec<Vec<_>>>>()) else { return vec![] };
    let domains = match a.get(2).map(solve::domain) {
        None => vec!["Complexes", "Reals"],
        Some(None) => return vec![],
        Some(Some(d)) => {
            limits.extend(d.sign.iter().flat_map(|h| vars.iter().map(|x| Expr::call(h, vec![x.clone(), i(0)]))));
            vec![match d.field { solve::Field::Complex => "Complexes", solve::Field::Real => "Reals", solve::Field::Rational => "Rationals", solve::Field::Integer => "Integers" }]
        }
    };
    let eqs: Vec<Expr> = eqs.iter().map(difference).collect();
    domains.into_iter().map(|domain| Whole { eqs: eqs.clone(), limits: limits.clone(), vars: vars.clone(), list: list.clone(), domain }).collect()
}
/// The statement that a list holds every solution.
pub struct Whole {
    eqs: Vec<Expr>,
    limits: Vec<Expr>,
    vars: Vec<Expr>,
    list: Vec<Vec<(Expr, Expr)>>,
    pub domain: &'static str,
}
impl Whole {
    pub fn claim(&self) -> Expr {
        check::all_solutions_claim(&self.eqs, &self.limits, &self.vars, &self.list, self.domain)
    }
    pub fn prove(&self, given: &[Expr]) -> Option<Proof> {
        check::all_solutions(&self.eqs, &self.limits, &self.vars, &self.list, self.domain, given)
    }
}
pub fn put_raw(e: &Expr, rules: &[Expr]) -> Expr {
    rules.iter().fold(e.clone(), |g, t| g.subst_raw(&t.args()[0], &t.args()[1]))
}
fn put(e: &Expr, rules: &[Expr]) -> Expr {
    rules.iter().fold(e.clone(), |g, t| subst(&g, &t.args()[0], &t.args()[1]))
}
/// Is v, a decimal, close to a root of f? Judged by the size of a Newton step.
fn near_root(f0: &Expr, x: &Expr, v: numeric::C) -> bool {
    let at = |t: numeric::C| numeric::eval(f0, &[(x.clone(), t)]).filter(|v| v.finite());
    let h = 1e-6 * (1.0 + v.abs());
    let (Some(r), Some(a), Some(b)) = (at(v), at(v.add(numeric::c(h, 0.0))), at(v.add(numeric::c(-h, 0.0)))) else {
        // The function may stop at the root, as Sqrt[x] does at 0
        return at(v).is_some_and(|r| r.abs() < 1e-9);
    };
    let slope = a.add(b.scale(-1.0)).scale(0.5 / h).abs();
    r.abs() < 1e-13 || r.abs() <= slope * 1e-6 * (1.0 + v.abs()) || slope < 1e-3 && r.abs() < 1e-10
}
fn shown_digits(v: f64, err: f64) -> f64 {
    if !(err > 0.0 && v.is_finite() && v != 0.0) {
        return v;
    }
    let places = (-err.log10()).floor().clamp(0.0, 17.0) as usize;
    format!("{v:.places$}").parse().unwrap_or(v)
}

/// The parts of a question: `typed` is what the checker is shown, `args` the evaluated arguments.
pub struct Question<'a> {
    pub head: &'a str,
    pub typed: &'a [Expr],
    pub args: &'a [Expr],
    pub warned: bool,
}
/// The variables of a derivative and how often each is used.
pub fn orders(specs: &[Expr]) -> Option<Vec<(Expr, u32)>> {
    specs.iter().map(|x| match x.args_of("List") {
        Some([x, n]) => Some((x.clone(), u32::try_from(n.as_i64()?).ok()?)),
        Some(_) => None,
        None => Some((x.clone(), 1)),
    }).collect()
}
pub fn verify(q: &Question, r: &Expr, out: &mut Answer) -> Verdict {
    let (h, a) = (q.head, q.args);
    let first = q.typed.first().cloned().unwrap_or(i(0));
    match (h, a) {
        ("Integrate", [_, x]) if x.args_of("List").is_none() => {
            if let Some(p) = check::derivative(r, x, &first) {
                return Verdict::proved(p, "Differentiating the answer gives back the integrand, confirmed exactly by the checker");
            }
            if cases::has(&a[0], x) && cases::integral_proved(r, &a[0], x) {
                return Verdict::checked("On every piece, differentiating the answer gives back the integrand, confirmed by the checker, and the pieces meet without a jump");
            }
            match check::diff(r, x).and_then(|d| numeric::agree(&d, &first)) {
                Some(n) => Verdict::checked(format!("Its derivative matches the integrand at {n} sample points; no exact proof was found")),
                None => no_luck(),
            }
        }
        ("Integrate" | "NIntegrate", [f0, sp]) => match sp.args_of("List") {
            Some([x, p, t]) => definite(h, &first, f0, x, p, t, r, out),
            _ => no_check(),
        },
        ("D", [_, specs @ ..]) if !specs.is_empty() => {
            let Some(list) = orders(specs) else { return no_check() };
            let how = "The checker's own differentiator gives an equal expression";
            if let [(x, n)] = &list[..] {
                if let Some(p) = check::nth_derivative(&first, x, *n, r) {
                    return Verdict::proved(p, how);
                }
                if cases::has(&a[0], x) && cases::slopes_proved(&a[0], x, *n, r) {
                    return Verdict::checked("The checker's own differentiator gives the same formula on every piece");
                }
            }
            let g = list.iter().try_fold(first, |g, (x, n)| (0..*n).try_fold(g, |g, _| check::diff(&g, x)));
            match g {
                Some(g) if !same_atoms(&g, r) => equal(&g, r, how),
                Some(g) if check::equal(&g, r).is_some() => Verdict::checked("The checker's own differentiator gives the same expression"),
                _ => Verdict::unverified("The checker does not know every derivative in this result"),
            }
        }
        ("Series", [f0, s]) => match s.args_of("List") {
            Some([x, p, n]) => expansion(f0, x, p, n, r, out),
            _ => no_check(),
        },
        ("Factor", _) if q.warned => match check::equal(&first, r) {
            Some(p) if !p.is_trivial() => Verdict::checked("The product equals the input, but the search for factors stopped early"),
            _ => Verdict::unverified("The search for factors stopped before it could finish"),
        },
        ("Simplify" | "FullSimplify", _) if q.warned => Verdict::unverified("The assumptions given were not used"),
        ("Simplify" | "FullSimplify" | "Expand" | "Factor" | "Together" | "Cancel" | "Apart" | "TrigExpand" | "TrigReduce" | "TrigFactor" | "ExpandAll" | "Collect" | "Normal", [_, ..]) => {
            equal(&first, r, "The checker proved the answer equal to the input")
        }
        ("Limit", [_, rule, opt @ ..]) => {
            let Some([x, p]) = rule.args_of("Rule") else { return no_check() };
            let from = opt.first().map(|o| o.to_string()).unwrap_or_default();
            let side = if from.contains("Above") { Side::Right } else if from.contains("Below") { Side::Left } else { Side::Both };
            limit_verdict(&first, x, p, side, r, out)
        }
        ("Solve", [e, rest @ ..]) => solutions(&first, e, rest, r, out),
        ("Reduce", [e, ..]) => {
            // Compare truth of both sides on a grid, and just beside every number in the answer
            let Some(x) = main_var(e) else { return no_check() };
            let mut ts: Vec<f64> = (-400..400).map(|k| k as f64 * 0.0517 + 0.0031).collect();
            r.any(&mut |t| {
                if t.variables().is_empty() {
                    if let Some(v) = numeric::real(t).filter(|v| v.is_finite()) {
                        ts.extend([1e-7, 1e-3, 1.0, 1e3].iter().flat_map(|h| [v - h, v + h]));
                        if t.as_rat().is_some_and(|q| q.is_int()) {
                            ts.push(v);
                        }
                    }
                }
                false
            });
            let mut n = 0;
            for t in ts {
                let side = |c: &Expr| numeric::truth(c, &[(x.clone(), numeric::c(t, 0.0))]);
                match (side(&first), side(r)) {
                    (Some(a), Some(b)) if a == b => n += 1,
                    (None, Some(false)) => n += 1,
                    _ => return no_luck(),
                }
            }
            Verdict::checked(format!("The answer and the original inequality agree at {n} test values"))
        }
        ("Sum", [f0, sp]) => match sp.args_of("List") {
            Some([k, lo, hi]) => sum(f0, k, lo, hi, r, out),
            _ => no_check(),
        },
        ("DSolve", [e, y, x]) if y.is_list() => several(e, y, x, r),
        ("DSolve", [e, y, x]) => differential(&first, e, y, x, r, out),
        ("TangentLine", [f0, x, p]) => {
            let Some([_, l]) = r.args_of("Equal") else { return no_check() };
            let at = |e: &Expr| check::zero(&e.subst_raw(x, p));
            let g = Expr::call("Subtract", vec![f0.clone(), l.clone()]);
            let slope = check::diff(&g, x).and_then(|d| at(&d));
            match at(&g).zip(slope).and_then(|(a, b)| Proof::all(vec![a, b])) {
                Some(p) => Verdict::proved(p, "The line meets the curve at the point and has the same slope there, both exactly"),
                None => Verdict::unverified("Built from the value and the derivative at the point"),
            }
        }
        ("Eigenvectors" | "Eigensystem", [m]) => eigenvectors(m, r, h == "Eigensystem"),
        ("Det" | "Inverse" | "LinearSolve" | "Eigenvalues" | "Dot", _) => matrices(h, a, r),
        ("FactorInteger", [n]) => {
            let pairs: Option<Vec<(Int, u32)>> = r.args().iter().map(|t| match t.args() {
                [p, k] => Some((p.as_int()?.clone(), u32::try_from(k.as_i64()?).ok()?)),
                _ => None,
            }).collect();
            if let Some(p) = n.as_int().zip(pairs.as_ref()).and_then(|(n, f0)| check::factorization(n, f0)) {
                return Verdict::proved(p, "The factors multiply back to the number, and each was proved prime");
            }
            if !factorization_complete(n, r) {
                return no_luck();
            }
            let sure = r.args().iter().filter_map(|t| t.args().first()?.as_int()).all(|p| prime::certify(p) == Some(true));
            Verdict::checked(if sure {
                "The factors multiply back exactly, and a primality certificate was found for each"
            } else {
                "The factors multiply back exactly, and each passes the Baillie-PSW primality test, which is not a proof"
            })
        }
        ("PrimeQ", [n]) => {
            let Some(n) = n.as_int() else { return no_check() };
            match check::primality(n) {
                Some((b, p)) if r.is_sym(if b { "True" } else { "False" }) => {
                    Verdict::proved(p, if b { "Decided by a deterministic primality test" } else { "A witness shows that the number is composite" })
                }
                Some(_) => Verdict::against("The checker's own test disagrees with this result, so do not rely on it"),
                None if !r.is_sym("True") => no_luck(),
                None if prime::certify(n) == Some(true) => Verdict::checked("A primality certificate was found; the checker cannot read those yet"),
                None => Verdict::checked("Passes the Baillie-PSW primality test, which is not a proof at this size"),
            }
        }
        ("GCD" | "LCM", ns) if ns.len() > 1 => bezout(h, ns, r).unwrap_or_else(no_luck),
        ("N", [_, rest @ ..]) => digits(&first, r, !rest.is_empty()),
        _ => no_check(),
    }
}

/// Is this FactorInteger result a complete factorization into primes? Every listed base must
/// pass the primality test (proved below 3.3e24, Baillie-PSW above; see `prime::certify` for a
/// proof) and the product must be n.
fn factorization_complete(n: &Expr, r: &Expr) -> bool {
    let Some(n) = n.as_rat() else { return false };
    let Some(v) = r.args_of("List") else { return false };
    let mut prod = Rat::one();
    for t in v {
        let Some([p, k]) = t.args_of("List") else { return false };
        let (Some(p), Some(k)) = (p.as_int(), k.as_i64()) else { return false };
        if !(p.is_one() || *p == Int::from(-1) || prime::is_prime(p) == Some(true)) {
            return false;
        }
        prod = prod * Rat::from(p.clone()).pow(k);
    }
    prod == n
}

/// Is there a denominator with cases that is 0 in one whole piece of the range, such as Floor[x] from 0 to 1? Dividing it
/// away hides that. `None` if that is not known.
pub fn undefined_piece(typed: &Expr, x: &Expr, p: &Expr, t: &Expr) -> Option<bool> {
    let mut below = vec![];
    typed.visit(&mut |e| {
        match (e.head_name(), e.args()) {
            (Some("Power"), [b, n]) if cases::has(b, x) && n.as_rat().is_some_and(|n| n.is_neg()) => below.push(b.clone()),
            (Some("Divide"), [_, b]) if cases::has(b, x) => below.push(b.clone()),
            _ => {}
        }
        true
    });
    for b in below {
        if cases::pieces(&canon(&b), x, p, t)?.iter().any(|c| sp::is_zero(&c.f)) {
            return Some(true);
        }
    }
    Some(false)
}
#[allow(clippy::too_many_arguments)]
fn definite(h: &str, typed: &Expr, f0: &Expr, x: &Expr, p: &Expr, t: &Expr, r: &Expr, out: &mut Answer) -> Verdict {
    let lim = |e: &Expr| if is_neg_infinity(e) { Some(f64::NEG_INFINITY) } else if is_infinite(e) { Some(f64::INFINITY) } else { numeric::real(e) };
    let rep = if h == "Integrate" { integrate::definite_report(f0, x, p, t) } else { integrate::Report { value: integrate::Definite::Unknown, conditions: vec![], tested: 0 } };
    if let integrate::Definite::Value(v, st, cont) = rep.value {
        let big = st.first().map(|s| s.rhs.clone());
        out.steps = st;
        out.conditions.extend(rep.conditions);
        if v != *r && check::equal(&v, r).is_none() {
            return no_luck();
        }
        let anti = big.as_ref().and_then(|big| check::derivative(big, x, typed));
        if let (true, Some(big), Some(d)) = (cont, &big, &anti) {
            let ends = Expr::call("Subtract", vec![subst(big, x, t), subst(big, x, p)]);
            if let Some(p2) = check::equal(&ends, r) {
                let blows = [p, t].iter().any(|e| numeric::real(e).is_some_and(|v| numeric::at(typed, x, v).is_none()));
                let how = if blows {
                    "The antiderivative was differentiated back exactly, shown continuous up to and including the end points, where the integrand itself may be unbounded, and evaluated at both"
                } else {
                    "The antiderivative was differentiated back exactly, shown continuous on the interval, and evaluated at both ends"
                };
                return Proof::all(vec![d.clone(), p2]).map_or_else(no_luck, |p| Verdict::proved(p, how));
            }
        }
        if !v.variables().is_empty() || typed.variables().iter().any(|y| y != x) || lim(p).is_none() || lim(t).is_none() {
            return match (rep.tested, anti) {
                (0, _) => Verdict::unverified("This holds only under conditions that could not be tested numerically"),
                (n, Some(_)) => Verdict::checked(format!("The antiderivative is proved, and the formula matches numerical integration at {n} random parameter values")),
                (n, None) => Verdict::checked(format!("The formula matches numerical integration at {n} random parameter values")),
            };
        }
    }
    let (Some(lo), Some(hi)) = (lim(p), lim(t)) else { return no_check() };
    let exact = !r.any(&mut |t| matches!(t.node(), Node::Real(_)));
    let q = match numeric::integral(typed, x, lo, hi) {
        Ok(q) => q,
        Err(e) => {
            out.notes.push(e.reason(x));
            return no_luck();
        }
    };
    let Some(v) = numeric::eval(r, &[]) else { return no_luck() };
    let gap = v.add(q.val.scale(-1.0)).abs();
    if gap > 1e-9 * q.mass + 4.0 * q.err {
        return Verdict::against("A separate numerical integration gives a different value, so do not rely on this");
    }
    if exact {
        return Verdict::checked("Numerical integration by a separate method gives the same value");
    }
    out.result = Some(numeric::complex_expr(numeric::c(shown_digits(v.re, q.err.max(4e-16 * v.abs())), shown_digits(v.im, q.err.max(4e-16 * v.abs())))));
    match numeric::enclose_integral(typed, x, p, t) {
        Some((a, b)) if v.im == 0.0 && a <= v.re + q.err && v.re - q.err <= b => {
            if h == "Integrate" {
                out.notes.push("No closed form was found, so this is a decimal value.".into());
            }
            Verdict::checked(format!("Guaranteed to lie between {a} and {b} by interval arithmetic"))
        }
        _ => {
            if h == "Integrate" {
                out.notes.push("No closed form was found, so this is a decimal value.".into());
            }
            Verdict::checked(format!("Computed numerically, with an estimated error of {:.0e}", q.err.max(4e-16 * v.abs())))
        }
    }
}

fn limit_verdict(f0: &Expr, x: &Expr, p: &Expr, side: Side, r: &Expr, out: &mut Answer) -> Verdict {
    if r.is_sym("Indeterminate") {
        out.words = Some("The limit does not exist".into());
        if is_infinite(p) {
            out.notes.push("It keeps oscillating without settling on a value.".into());
        } else {
            let g = |sd| limit(f0, x, p, sd).and_then(|r| r.ok());
            if let (Side::Both, Some(l), Some(t)) = (side, g(Side::Left), g(Side::Right)) {
                out.notes.push(if l.is_sym("Indeterminate") && t.is_sym("Indeterminate") {
                    "It keeps oscillating without settling on a value.".into()
                } else {
                    format!("From the left it tends to {l}; from the right it tends to {t}.")
                });
            }
        }
        return Verdict::unverified("Found from the behaviour near the point; not independently verified");
    }
    // Other letters get a number each
    let seen = if f0.variables().iter().all(|v| v == x) { "" } else { "With a number in the place of each letter: " };
    match limit_evidence(&tried(f0, x), x, &tried(p, x), side, &tried(r, x)) {
        Evidence::Enclosed { shells, .. } => Verdict::checked(format!("{seen}Interval arithmetic on {shells} nested neighbourhoods closes in on this value")),
        Evidence::Sampled { points, .. } => Verdict::checked(format!("{seen}{points} values, including the worst found near each distance, approach this limit")),
        Evidence::Against(_) => {
            out.words = Some("This limit could not be determined".into());
            out.result = None;
            Verdict::none("A value was found, but numbers close to the point contradict it").contradicted()
        }
        Evidence::Unclear => Verdict::unverified("Found by comparing growth rates (Gruntz's algorithm); the numerical test was inconclusive"),
    }
}

fn solutions(typed: &Expr, e: &Expr, rest: &[Expr], r: &Expr, out: &mut Answer) -> Verdict {
    let Ok(Some(sol)) = solve::request(e, rest) else { return no_check() };
    out.steps = sol.steps;
    out.conditions.extend(sol.conditions.iter().cloned());
    out.notes.extend(sol.notes);
    // The question as typed, where it has the same shape as the evaluated one
    let mut eqs = if e.is_sym("True") || e.is_sym("False") || conj(typed).len() == conj(e).len() { conj(typed) } else { conj(e) };
    if eqs.len() > 1 {
        eqs.retain(|q| !q.is_sym("True"));
    }
    let raw: Vec<Expr> = eqs.iter().filter(|q| !relation(q)).map(difference).collect();
    let res: Vec<Expr> = raw.iter().map(canon).collect();
    if sol.everywhere || r.is_sym("True") {
        out.words = Some("True wherever both sides are defined".into());
        out.result = Some(Expr::bool(true));
        return match raw.iter().map(check::zero).collect::<Option<Vec<_>>>().and_then(Proof::all) {
            Some(p) => Verdict::proved(p, "The checker proved that both sides are equal"),
            None => no_luck(),
        };
    }
    let var = match rest.first().map(|v| v.args_of("List").map_or(vec![v.clone()], |v| v.to_vec())) {
        Some(v) if v.len() == 1 => Some(v[0].clone()),
        _ => None,
    };
    let real = rest.get(1).is_some_and(|d| !d.is_sym("Complexes"));
    let asked: Vec<Expr> = std::iter::once(typed.clone()).chain(rest.iter().cloned()).collect();
    let others = || no_others(&asked, r).iter().find_map(|w| Some((w.domain, w.prove(&sol.conditions)?)));
    if sol.list.is_empty() {
        out.words = Some(match (sol.complete, sol.conditions.is_empty()) {
            (true, true) => "There are no solutions",
            (true, false) => "There are no solutions under the conditions shown",
            _ => "No real solutions were found",
        }.into());
        // A constant difference rules out complex solutions too.
        for g in &raw {
            let c = sp::simplify(&sp::expand(&canon(g)));
            if c.variables().is_empty() {
                if let Some(p) = check::equal(g, &c).zip(check::never_zero(&c)).and_then(|(a, b)| Proof::all(vec![a, b])) {
                    out.words = Some("There are no solutions".into());
                    return Verdict::proved(p, "The two sides always differ by the same nonzero amount");
                }
            }
        }
        if let Some((domain, p)) = others() {
            let only = !real && domain != "Complexes";
            let when = if sol.conditions.is_empty() { "" } else { " under the conditions shown" };
            out.words = Some(format!("There are no {}solutions{when}", if only { "real " } else { "" }));
            return Verdict::proved(p, if only { "The checker followed the equation to every place where a real solution could be, and there is none" } else { "The checker followed the equation to every place where a solution could be, and there is none" });
        }
        for g in &raw {
            // A fraction is zero only where its numerator is
            let (top, den) = sp::numden(&sp::together(&canon(g)));
            let fraction = || Proof::all(vec![check::equal(g, &div(&top, &den))?, check::never_zero(&top)?]);
            if let Some(p) = check::never_zero(g).or_else(fraction) {
                if !real {
                    out.words = Some("There are no real solutions".into());
                }
                return Verdict::proved(p, "The two sides never meet at any real value");
            }
        }
        return Verdict::unverified(if sol.complete { "The method used accounts for every solution, but the checker could not confirm that there are none" } else { "The method that applies found none; that is not a proof that none exist" });
    }
    let (complete, all_real) = (sol.complete, sol.all_real);
    if sol.approx {
        let ok = var.as_ref().is_some_and(|x| {
            r.args().iter().all(|t| t.args().iter().all(|rule| numeric::eval(&rule.args()[1], &[]).is_some_and(|v| res.iter().all(|g| near_root(g, x, v)))))
        });
        out.notes.retain(|n| !n.contains("may be others") && !n.contains("were searched for"));
        out.notes.push(if complete {
            "These are all the solutions, as decimals. No expression in square roots was found.".into()
        } else if all_real {
            "These are all the real solutions, as decimals.".into()
        } else {
            "These are the real solutions found by a numerical search between -50 and 50; there may be others.".into()
        });
        return if ok { Verdict::checked("Substituting each value back leaves a residual near zero") } else { no_luck() };
    }
    let c1 = Expr::call("C", vec![i(1)]);
    if r.any(&mut |t| *t == c1) {
        out.notes.push("C[1] stands for any integer.".into());
    }
    let mut proofs = vec![];
    for t in r.args() {
        for q in &eqs {
            let one = if relation(q) { related(q, t.args(), &sol.conditions) } else { satisfies(q, t.args(), out).or_else(|| satisfies_under(q, t.args(), &sol.conditions)) };
            match one {
                Some(p) => proofs.push(p),
                None => {
                    let near = res.iter().all(|g| r.args().iter().all(|t| numeric::agree(&put(g, t.args()), &i(0)).is_some()));
                    let plain = !eqs.iter().any(relation) && sol.conditions.is_empty();
                    return if near && plain { Verdict::checked("Each solution satisfies the equation numerically") } else { no_luck() };
                }
            }
        }
    }
    let Some(each) = Proof::all(proofs) else { return no_luck() };
    // Where the unknowns may be anything, nothing can be missing.
    if sol.list.iter().any(|t| t.is_empty()) {
        return Verdict::proved(each, "The equation holds whatever the unknowns are");
    }
    if let Some((domain, p)) = others() {
        if let Some(p) = Proof::all(vec![each, p]) {
            let only = if !real && domain != "Complexes" { "real " } else { "" };
            return Verdict::proved(p, format!("Each solution satisfies the {}, and the checker confirmed that there are no other {only}solutions", if raw.len() > 1 { "equations" } else { "equation" }));
        }
    }
    let each_one = "It is proved that each solution satisfies the equation";
    match (complete, all_real) {
        (true, _) => Verdict::checked(format!("{each_one}. The method used finds every solution, but the checker did not confirm that there are no others")),
        (_, true) => Verdict::checked(format!("{each_one}. The method used finds every real solution, but the checker did not confirm that there are no others")),
        _ => {
            out.notes.push("Each solution shown is exact. There may be others.".into());
            Verdict::unverified(format!("{each_one}. Whether there are others is not known"))
        }
    }
}
/// A relation that has to hold for a solution: by itself, because two sides never meet, or because the answer says so.
fn related(q: &Expr, rules: &[Expr], conditions: &[Expr]) -> Option<Proof> {
    let at = put_raw(q, rules);
    holds(&at).or_else(|| {
        let [a, b] = at.args_of("Unequal")? else { return None };
        check::never_zero(&Expr::call("Subtract", vec![a.clone(), b.clone()]))
    }).or_else(|| {
        // In the words of the condition: `a != 0` for `x != 0` at x -> a.
        let same = |c: &&Expr| c.head_name() == at.head_name() && c.args().len() == 2 && check::prove_zero(&sub(&sub(&at.args()[0], &at.args()[1]), &sub(&c.args()[0], &c.args()[1])));
        check::given(conditions.iter().find(|c| at.args().len() == 2 && (*c == &at || same(c))).map(|_| &at)?)
    })
}
/// Is the relation between constants true?
fn holds(q: &Expr) -> Option<Proof> {
    use std::cmp::Ordering::*;
    let ps: Option<Vec<Proof>> = q.args().windows(2).map(|w| {
        let (o, p) = check::order(&w[0], &w[1])?;
        matches!((q.head_name()?, o), ("Less" | "LessEqual" | "Unequal", Less) | ("Greater" | "GreaterEqual" | "Unequal", Greater) | ("LessEqual" | "GreaterEqual" | "Equal", Equal)).then_some(p)
    }).collect();
    Proof::all(ps?)
}
/// What a list of rules has to satisfy to be a solution of `q`: any one of these lists of equations is enough.
pub fn goals(q: &Expr, rules: &[Expr]) -> Vec<Vec<(Expr, Expr)>> {
    let (res, zero, c1) = (&solve::residual(q), i(0), Expr::call("C", vec![i(1)]));
    let mut out = vec![vec![(put_raw(&difference(q), rules), zero.clone())], vec![(put(res, rules), zero.clone())]];
    // Families r + C[1] p: the base value works, and shifting x by p changes nothing.
    if let [rule] = rules {
        let (x, t) = (&rule.args()[0], &rule.args()[1]);
        if t.contains(&c1) {
            let base = subst(t, &c1, &zero);
            let p = sp::expand(&sub(&subst(t, &c1, &i(1)), &base));
            // Members of a family can hit a zero of the denominator, so the numerator is tested and a condition says so
            let (top, den) = sp::numden(res);
            let g = if den.contains(x) { top } else { res.clone() };
            out.push(vec![(t.clone(), add(&base, &mul(&c1, &p))), (subst(&g, x, &base), zero), (g.subst_raw(x, &add(x, &p)), g)]);
        }
    }
    out
}
fn satisfies(q: &Expr, rules: &[Expr], out: &mut Answer) -> Option<Proof> {
    let prove = |g: &Vec<(Expr, Expr)>| Proof::all(g.iter().map(|(a, b)| if b.is_int(0) { check::zero(a) } else { check::equal(a, b) }).collect::<Option<_>>()?);
    let (k, p) = goals(q, rules).iter().enumerate().find_map(|(k, g)| Some((k, prove(g)?)))?;
    let den = sp::numden(&solve::residual(q)).1;
    if k == 2 && den.contains(&rules[0].args()[0]) && check::never_zero(&put_raw(&den, rules)).is_none() {
        for c in tidy_condition(&Expr::call("Unequal", vec![den, i(0)])) {
            if !out.conditions.contains(&c) {
                out.conditions.push(c);
            }
        }
    }
    Some(p)
}
/// The same where a parameter is not negative, as `Sqrt[a^2] == a` for `a >= 0`.
fn satisfies_under(q: &Expr, rules: &[Expr], conditions: &[Expr]) -> Option<Proof> {
    let mut given = vec![];
    let all = not_negative(&put_raw(&difference(q), rules), conditions, &mut given)?;
    Proof::all(all.iter().map(check::zero).chain(given.iter().map(check::given)).collect::<Option<_>>()?)
}
/// `e` with 0 and with `E^p` for each `p` that is said to be at least 0: together all such `p`. None if nothing is said.
pub fn not_negative(e: &Expr, conditions: &[Expr], used: &mut Vec<Expr>) -> Option<Vec<Expr>> {
    for c in conditions {
        if matches!(c.head_name(), Some("GreaterEqual" | "Greater")) && c.args().len() == 2 && c.args()[1].is_int(0) && c.args()[0].as_sym().is_some() && e.contains(&c.args()[0]) && !used.contains(c) {
            used.push(c.clone());
        }
    }
    (1..=3).contains(&used.len()).then(|| {
        used.iter().map(|c| &c.args()[0]).fold(vec![e.clone()], |all, p| {
            let e_to = Expr::call("Power", vec![s("E"), p.clone()]);
            all.iter().flat_map(|e| [e.subst_raw(p, &i(0)), e.subst_raw(p, &e_to)]).collect()
        })
    })
}
/// The remainder of a series must shrink faster than the last power that was kept.
fn expansion(f0: &Expr, x: &Expr, p: &Expr, degree: &Expr, r: &Expr, out: &mut Answer) -> Verdict {
    let n = canon(&sp::map(r, &|t| t.args_of("O").map(|_| i(0))));
    let Some(at) = numeric::real(p).filter(|p| p.is_finite()) else { return no_check() };
    let e1 = |h: f64| Some((numeric::at(f0, x, at + h)? - numeric::at(&n, x, at + h)?).abs());
    let degree = degree.as_i64().unwrap_or(1).clamp(1, 40) as i32;
    let good = |s: f64| e1(0.1 * s).zip(e1(0.05 * s)).map(|(a, b)| b <= 2.0 * a / 2f64.powi(degree) + 1e-13);
    match (good(1.0), good(-1.0)) {
        (Some(true), Some(false)) => {
            out.notes.push(format!("This expansion holds only for {x} above {p}."));
            no_check()
        }
        (Some(true), _) | (None, Some(true)) => Verdict::checked("The error shrinks at the expected rate as the point is approached"),
        _ => no_check(),
    }
}
fn sum(f0: &Expr, k: &Expr, lo: &Expr, hi: &Expr, r: &Expr, out: &mut Answer) -> Verdict {
    if is_infinite(r) {
        out.words = r.is_sym("Infinity").then(|| "This sum diverges: it grows without bound".into());
        return Verdict::unverified("Found from a formula for the partial sums; not independently verified");
    }
    if hi.as_sym().is_some() && !is_infinite(hi) {
        if let Some(p) = check::sum(r, f0, k, lo, hi) {
            return Verdict::proved(p, "Proved by induction: the first term matches and each further term adds exactly the right amount");
        }
        // With cases there is no induction yet, but the first terms can be added up.
        let real = |e: &Expr, x: &Expr, v: i64| numeric::at(e, x, v as f64);
        if let Some(l) = lo.as_i64().filter(|_| cases::has(f0, k)) {
            let mut total = 0.0;
            let agrees = |j: i64| {
                total += real(f0, k, j)?;
                Some((real(r, hi, j)? - total).abs() <= 1e-9 * (1.0 + total.abs())).filter(|ok| *ok)
            };
            if (l..l + 200).map_while(agrees).count() == 200 {
                // An empty sum is 0, which the formula may say as well.
                let from = if real(r, hi, l - 1).is_some_and(|v| v.abs() < 1e-12) { l - 1 } else { l };
                out.conditions.push(Expr::call("GreaterEqual", vec![hi.clone(), i(from)]));
                return Verdict::checked("Adding the terms one by one gives the same value for the first 200 upper limits");
            }
        }
        return no_luck();
    }
    if let (Some(p), Some(t)) = (lo.as_i64(), hi.as_i64()) {
        return match check::finite_sum(r, f0, k, p, t) {
            Some(p) => Verdict::proved(p, "Added term by term by the checker"),
            None if t - p < 2000 => {
                let all = plus((p..=t).map(|j| subst(f0, k, &i(j))).collect());
                match numeric::agree(&all, r) {
                    Some(_) => Verdict::checked("Adding the terms numerically gives the same value"),
                    None => no_luck(),
                }
            }
            None => no_luck(),
        };
    }
    let (true, Some(l)) = (hi.is_sym("Infinity"), lo.as_i64()) else { return no_luck() };
    if !r.variables().is_empty() {
        out.notes.push("This closed form holds where the series converges.".into());
        return no_luck();
    }
    match (numeric::sum_infinite(f0, k, l), numeric::real(r)) {
        (Ok(q), Some(v)) if (v - q.val.re).abs() <= 10.0 * q.err + 1e-8 * q.mass => Verdict::checked("Adding the terms numerically, with an estimate of the tail, gives the same value"),
        (Ok(_), Some(_)) => Verdict::against("Adding the terms numerically gives a different value, so do not rely on this"),
        (Err(e), _) => {
            out.notes.push(e.reason(k));
            no_luck()
        }
        _ => no_luck(),
    }
}

/// What has to be 0 if the solution {y[x] -> f} satisfies `q`, which mentions `y` as a function.
pub fn ode_goal(q: &Expr, y: &Expr, x: &Expr, solution: &Expr) -> Option<Expr> {
    plug(&difference(q), y, x, solution.args().first()?.args().get(1)?)
}
/// y[p] and y^(n)[p], for any p, from the formula for y[x] and the checker's differentiator
fn plug(e: &Expr, y: &Expr, x: &Expr, sol: &Expr) -> Option<Expr> {
    let Node::Fn(h, a) = e.node() else { return Some(e.clone()) };
    if h == y {
        return Some(sol.subst_raw(x, a.first()?));
    }
    if let Node::Fn(d, g) = h.node() {
        if d.head_name() == Some("Derivative") && g.first() == Some(y) {
            let n = d.args().first()?.as_i64()?;
            return Some((0..n).try_fold(sol.clone(), |t, _| check::diff(&t, x))?.subst_raw(x, a.first()?));
        }
    }
    Some(Expr::apply(h.clone(), a.iter().map(|t| plug(t, y, x, sol)).collect::<Option<_>>()?))
}
/// The question whether the only solution shown is the only one there is, for the checker.
pub struct Family {
    equation: Expr,
    ys: Vec<Expr>,
    x: Expr,
    starts: Vec<(usize, Expr, Expr)>,
    sol: Expr,
}
impl Family {
    fn of(&self) -> check::Curves<'_> {
        check::Curves { equation: &self.equation, ys: &self.ys, x: &self.x, starts: &self.starts }
    }
    pub fn claim(&self) -> Expr {
        self.of().claim(&self.sol)
    }
    fn prove(&self) -> Option<Proof> {
        self.of().only(&self.sol)
    }
}
/// For one equation, with values at one point or none, and one solution `{y[x] -> f}`. `y` is the name of the function.
pub fn family(eqs: &[Expr], y: &Expr, x: &Expr, r: &Expr) -> Option<Family> {
    // y[p], y'[p]...: which derivative, and p
    let place = |t: &Expr| -> Option<(usize, Expr)> {
        let Node::Fn(h, a) = t.node() else { return None };
        let p = a.first().filter(|_| a.len() == 1)?.clone();
        if h == y {
            return Some((0, p));
        }
        let Node::Fn(d, g) = h.node() else { return None };
        let of = d.head_name() == Some("Derivative") && d.args().len() == 1 && g.first() == Some(y);
        Some((d.args().first().filter(|_| of)?.as_i64().and_then(|n| usize::try_from(n).ok())?, p))
    };
    let [sol] = r.args() else { return None };
    let sol = sol.args().first()?.args().get(1)?.clone();
    let (mut equation, mut order, mut starts) = (None, 0, vec![]);
    for q in eqs {
        let mut here = false;
        q.visit(&mut |t| {
            here |= place(t).is_some_and(|p| p.1 == *x);
            !here
        });
        if here {
            let e = sp::map(&difference(q), &|t| place(t).filter(|p| p.1 == *x).map(|p| slot(p.0)));
            e.visit(&mut |t| {
                order = (0..=9).find(|k| *t == slot(*k)).map_or(order, |k| order.max(k));
                true
            });
            if equation.replace(e).is_some() {
                return None;
            }
        } else {
            let [a, b] = q.args_of("Equal")? else { return None };
            let ((k, p), v) = place(a).map(|p| (p, b)).or_else(|| place(b).map(|p| (p, a)))?;
            starts.push((k, p, v.clone()));
        }
    }
    let equation = equation.filter(|e| !e.contains(y))?;
    Some(Family { equation, ys: (0..=order).map(slot).collect(), x: x.clone(), starts, sol })
}
fn slot(k: usize) -> Expr {
    Expr::sym(&format!("\u{1}y{k}"))
}
fn differential(typed: &Expr, e: &Expr, y: &Expr, x: &Expr, r: &Expr, out: &mut Answer) -> Verdict {
    let y0 = if let Node::Fn(h, _) = y.node() { h.clone() } else { y.clone() };
    let Some(sol) = ode::with_conditions(&conj(e), &y0, x) else { return no_check() };
    out.steps = sol.steps;
    out.conditions.extend(sol.conditions);
    out.notes.extend(sol.notes);
    if r.args().is_empty() {
        out.words = Some("No solution of the equation meets all the conditions".into());
        return Verdict::unverified("Found while fitting the constants; not independently verified");
    }
    if !sol.complete {
        out.notes.push("There may be other solutions.".into());
    }
    let eqs = if conj(typed).len() == conj(e).len() { conj(typed) } else { conj(e) };
    let ps: Option<Vec<Proof>> = r.args().iter().flat_map(|s| eqs.iter().map(move |q| (s, q))).map(|(s, q)| {
        let g = ode_goal(q, &y0, x, s)?;
        check::zero(&g).or_else(|| check::zero(&canon(&g)))
    }).collect();
    let Some(each) = ps.and_then(Proof::all) else { return no_luck() };
    let of = if eqs.len() > 1 { "Each solution satisfies the equation and each condition exactly" } else { "Each solution satisfies the equation exactly" };
    match family(&eqs, &y0, x, r).and_then(|f| f.prove()).and_then(|p| Proof::all(vec![each, p])) {
        Some(p) => Verdict::proved(p, format!("{of}, and the checker proved that there are no others")),
        None if sol.complete => Verdict::checked(format!("{of}, and that is proved. The method used finds every solution, but the checker did not confirm that there are no others")),
        None => Verdict::checked(format!("{of}, and that is proved. There may be others")),
    }
}

/// A system of equations: the solution is put into each of them.
fn several(e: &Expr, ys: &Expr, x: &Expr, r: &Expr) -> Verdict {
    let [s] = r.args() else { return no_luck() };
    let name = |y: &Expr| if let Node::Fn(h, _) = y.node() { h.clone() } else { y.clone() };
    let zero = |q: &Expr| {
        let g = ys.args().iter().zip(s.args()).try_fold(difference(q), |g, (y, s)| plug(&g, &name(y), x, s.args().get(1)?))?;
        check::zero(&g).or_else(|| check::zero(&canon(&g)))
    };
    if s.len() != ys.len() || !conj(e).iter().all(|q| zero(q).is_some()) { return no_luck() }
    Verdict::checked("The solution satisfies each equation and each condition exactly, and that is proved. The method used finds every solution, but the checker did not confirm that there are no others")
}
/// m . v = l v for each vector and its eigenvalue, and all vectors are independent.
fn eigenvectors(m: &Expr, r: &Expr, both: bool) -> Verdict {
    let Some(m) = discrete::matrix(m) else { return no_check() };
    let (l, v) = match r.args() {
        [l, v] if both => (l.args().to_vec(), discrete::matrix(v)),
        _ if both => return no_luck(),
        _ => (discrete::eigenvalues(&m).map_or(vec![], |l| l.0), discrete::matrix(r)),
    };
    // Equal eigenvalues stand together, once their vectors are worked out
    let mut order: Vec<&Expr> = vec![];
    l.iter().for_each(|x| if !order.contains(&x) { order.extend(l.iter().filter(|y| *y == x)) });
    let Some(v) = v.filter(|v| v.len() == m.len() && order.len() == m.len()) else { return no_luck() };
    let stretched = |v: &[Expr], l: &Expr| check::linear_solution(&m, v, &v.iter().map(|x| canon(&mul(l, x))).collect::<Vec<_>>()).is_some();
    let at: Vec<_> = Expr::list(m.concat()).variables().into_iter().enumerate().map(|(k, x)| (x, numeric::c(0.7319 + 1.1713 * k as f64, 0.0))).collect();
    let apart = discrete::det(&v).and_then(|d| numeric::eval(&d, &at)).is_some_and(|d| d.re.hypot(d.im) > 1e-9);
    if apart && v.iter().zip(order).all(|(v, l)| stretched(v, l)) {
        return Verdict::checked("The matrix times each vector is exactly the vector times its eigenvalue, and the vectors are independent");
    }
    no_luck()
}
fn matrices(h: &str, a: &[Expr], r: &Expr) -> Verdict {
    let m = |k: usize| a.get(k).and_then(discrete::matrix);
    let found = match h {
        "Det" => m(0).and_then(|m| check::determinant(&m, r)).map(|p| (p, "The checker computed the determinant again and agrees")),
        "Inverse" => m(0).zip(discrete::matrix(r)).and_then(|(m, v)| check::inverse(&m, &v)).map(|p| (p, "Multiplying the matrix by the answer gives the identity exactly")),
        "Dot" => m(0).zip(m(1)).zip(discrete::matrix(r)).and_then(|((a, b), c)| check::product(&a, &b, &c)).map(|p| (p, "The checker multiplied the matrices again and agrees")),
        "LinearSolve" => m(0).zip(r.args_of("List")).zip(a.get(1).and_then(|b| b.args_of("List"))).and_then(|((m, x), b)| check::linear_solution(&m, x, b)).map(|p| (p, "Multiplying the matrix by the answer gives the right-hand side exactly")),
        _ => m(0).zip(r.args_of("List")).and_then(|(m, v)| check::eigenvalues(&m, v)).map(|p| (p, "The characteristic polynomial factors exactly over these values")),
    };
    if let Some((p, how)) = found {
        return Verdict::proved(p, how);
    }
    if let ("Eigenvalues", Some(m), Some(v)) = (h, m(0), r.args_of("List")) {
        let x = s("\u{1}l");
        let p = discrete::char_poly(&m, &x);
        if v.len() == m.len() && p.variables() == [x.clone()] && v.iter().all(|t| numeric::eval(t, &[]).is_some_and(|t| near_root(&p, &x, t))) {
            return Verdict::checked("Each value is a root of the characteristic polynomial, tested numerically");
        }
    }
    no_luck()
}

/// A common divisor that is an integer combination of the numbers is the greatest one.
/// For the least common multiple L, the same test is applied to L/n.
fn bezout(h: &str, ns: &[Expr], r: &Expr) -> Option<Verdict> {
    let typed = Expr::call(h, ns.to_vec());
    let p = check::arithmetic(&typed, r)?;
    Some(Verdict::proved(p, if h == "GCD" { "The checker found the same greatest common divisor" } else { "The checker found the same least common multiple" }))
}

/// Every digit that is shown must be right.
fn digits(typed: &Expr, r: &Expr, asked: bool) -> Verdict {
    let power = |q: &Rat, d: i64| {
        let mag = q.abs().to_f64().log10().floor();
        if mag.is_finite() { Some(Rat::from(10).pow(mag as i64 + 1 - d)) } else { None }
    };
    match r.node() {
        Node::Dec(q, d) if !q.is_zero() => {
            if let Some(p) = power(q, *d as i64).and_then(|u| check::enclosure(typed, q, &u)) {
                return Verdict::proved(p, "Interval arithmetic confirms every digit shown");
            }
        }
        Node::Real(v) if *v != 0.0 => {
            if let Some(q) = Rat::from_f64(*v) {
                if power(&q, 13).and_then(|u| check::enclosure(typed, &q, &u)).is_some() {
                    return Verdict::checked("Machine precision; interval arithmetic confirms at least 13 digits");
                }
            }
        }
        _ => {
            if let Some(p) = r.as_rat().and_then(|_| check::arithmetic(typed, r)) {
                return Verdict::proved(p, "Exact");
            }
        }
    }
    Verdict::unverified(if asked { "The digits could not be confirmed independently" } else { "Machine-precision arithmetic" })
}
/// Constants compared with <, ==, and so on.
pub fn comparison(e: &Expr, r: &Expr) -> Option<Verdict> {
    if e.args().len() > 2 && e.head_name() == Some("Unequal") {
        return None; // means that all of them differ
    }
    if r.is_sym("True") {
        return holds(e).map(|p| Verdict::proved(p, "Decided by an exact proof of equality or by intervals that separate the two sides"));
    }
    // One link of the chain that fails is enough
    e.args().windows(2).find_map(|w| {
        let link = Expr::call(e.head_name()?, w.to_vec());
        let (_, p) = check::order(&w[0], &w[1])?;
        holds(&link).is_none().then(|| Verdict::proved(p, "Decided by an exact proof of equality or by intervals that separate the two sides"))
    })
}
