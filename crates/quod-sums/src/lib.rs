//! Sums, recurrences, transforms and holonomic functions.
//!
//! * [`sums::sum`]: finite and infinite sums; [`asym::convergence`] and
//!   [`asym::power_series`]: convergence with the test that decides it.
//!   [`nested`] takes several ranges, steps and value lists; [`parts`] sums harmonic and
//!   Fibonacci numbers; [`facts`] works out what each answer needs to hold.
//! * [`prove::prove_sum`], [`prove::prove_identity`]: sum identities by creative telescoping,
//!   with a certificate that [`prove::SumProof::verify`] checks by substitution.
//! * [`rsolve::rsolve`]: recurrences, divide-and-conquer recurrences included.
//! * [`guess`]: formulas and recurrences fitted to data, always labelled as guesses.
//! * [`laplace`], [`fourier`], [`ztransform`]: transforms, inverses, Fourier series and
//!   initial value problems.
//! * [`holonomic`]: functions given by linear differential equations: proofs of identities,
//!   explicit Taylor series, rigorous evaluation. [`branch`] finds how far along the real
//!   line such an answer reaches.
//!
//! Every answer is an [`Outcome`]: a value with a status (exact, enclosed, estimate or
//! refused), one sentence saying why, conditions, and notes. [`call`] accepts the usual
//! Wolfram Language calls. All work runs under operation budgets.
#![forbid(unsafe_code)]
pub mod apart;
pub mod asym;
pub mod branch;
pub mod closed;
pub mod facts;
pub mod fourier;
pub mod guess;
pub mod holonomic;
pub mod hyper;
pub mod laplace;
pub mod nested;
pub mod num;
pub mod outcome;
pub mod parts;
pub mod pieces;
pub mod prove;
pub mod quasi;
pub mod rf;
pub mod rsolve;
pub mod sums;
pub mod util;
pub mod ztransform;

pub use outcome::{Outcome, Status};
use quod_expr::{Expr, Node};

/// The heads understood by [`call`].
pub const HEADS: [&str; 20] = [
    "Sum", "SumConvergence", "RSolve", "RSolveValue", "LaplaceTransform", "InverseLaplaceTransform", "FourierTransform", "InverseFourierTransform", "ZTransform", "InverseZTransform", "FourierSeries",
    "LaplaceSolve", "FindSequenceFunction", "FindLinearRecurrence", "FindRecurrence", "ProveSum", "ProveHolonomic", "DifferentialEquationOf", "PowerSeries", "HolonomicN",
];
/// {k, lo, hi} or k
fn range(e: &Expr) -> Option<(Expr, Expr, Expr)> {
    match e.args_of("List")? {
        [k, hi] => Some((k.clone(), Expr::frac(1, 1), hi.clone())),
        [k, lo, hi] => Some((k.clone(), lo.clone(), hi.clone())),
        _ => None,
    }
}
/// Answer one call such as `Sum[1/k^2, {k, 1, Infinity}]`. None if the head is not one of
/// [`HEADS`]; a wrong argument list is a refusal that shows the right one.
///
/// Heads that Wolfram Language does not have:
/// `LaplaceSolve[eqs, y, t]`, `FindRecurrence[data]`, `ProveSum[lhs == rhs, n]` with lhs a
/// Sum, `ProveHolonomic[lhs == rhs, x]`, `DifferentialEquationOf[f, x]`,
/// `PowerSeries[f, x, n]` and `HolonomicN[f, x -> value, digits]`.
pub fn call(e: &Expr) -> Option<Outcome> {
    let h = e.head_name().filter(|h| HEADS.contains(h))?;
    let a = e.args();
    // equations and data come first in these; elsewhere the first argument is a formula
    let data = h.starts_with("Find");
    let equations = matches!(h, "RSolve" | "RSolveValue" | "LaplaceSolve" | "ProveSum" | "ProveHolonomic");
    if let Some(why) = a.iter().enumerate().find_map(|(i, x)| defect(x, i > 0 || data || equations)) {
        return Some(Outcome::refused(why).read(e.to_string()));
    }
    if !data && a.first().is_some_and(|f| f.any(&mut |x| matches!(x.node(), Node::Real(_) | Node::Dec(..)))) {
        return Some(Outcome::refused("the formula contains rounded decimals; write them as fractions, 1/2 instead of 0.5, to get an exact answer").read(e.to_string()));
    }
    let mut o = answer(h, a, e);
    // what the parameters in the denominators of a formula must avoid
    let variables: Option<Vec<&Expr>> = match h {
        "RSolve" | "RSolveValue" => Some(vec![]),
        "LaplaceTransform" | "InverseLaplaceTransform" | "FourierTransform" | "InverseFourierTransform" | "ZTransform" | "InverseZTransform" => Some(a[1..].iter().take(2).collect()),
        "FourierSeries" => Some(a[1].args().iter().take(1).chain(&a[2..]).collect()),
        "LaplaceSolve" | "PowerSeries" => Some(a[2..].iter().chain(&a[1..2]).collect()),
        _ => None,
    };
    if let (Some(skip), Some(v), Status::Exact) = (variables, &o.value, o.status) {
        let more = facts::missing(v, &o.conditions, &skip);
        o.conditions.extend(more);
    }
    o.conditions = facts::simplest(o.conditions);
    if o.read.is_empty() {
        o.read = e.to_string();
    }
    let broken = |x: &Expr| x.is_sym("Indeterminate") || x.is_sym("ComplexInfinity");
    Some(match &o.value {
        Some(v) if !broken(v) && v.any(&mut |x| broken(x)) => Outcome::refused("the calculation ran into an undefined value").read(o.read),
        _ => o,
    })
}
/// Input that is not a formula: undefined values, stray truth values and lists, division by 0.
/// `top` marks the places where lists, equations and infinite limits belong.
fn defect(e: &Expr, top: bool) -> Option<String> {
    let Node::Fn(h, a) = e.node() else {
        return match e.as_sym().map(|s| s.name()) {
            Some(n @ ("Indeterminate" | "ComplexInfinity" | "Infinity" | "Undefined")) => Some(format!("{n} is not a number, so it cannot be part of the formula")),
            Some(n @ ("True" | "False")) => Some(format!("{n} is a truth value, not a number")),
            _ => None,
        };
    };
    let name = h.as_sym().map_or("", |s| s.name());
    if top {
        let limit = |x: &Expr| x.is_sym("Infinity") || util::neg(x).is_sym("Infinity");
        if name == "List" {
            return a.iter().filter(|x| !limit(x)).find_map(|x| defect(x, true));
        }
        if matches!(name, "Equal" | "And" | "Rule") {
            return a.iter().find_map(|x| defect(x, true));
        }
    }
    match (name, &a[..]) {
        ("List", _) => Some(format!("a list stands where a number is needed: {e}")),
        ("Equal" | "Unequal" | "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "And" | "Or" | "Not" | "Rule", _) => Some(format!("{e} stands where a number is needed")),
        ("Sum" | "Product", [f, r @ ..]) => defect(f, false).or_else(|| r.iter().find_map(|r| defect(r, true))),
        ("Piecewise" | "If" | "Boole", _) => None,
        ("HypergeometricPFQ", [p, q, x]) => defect(p, true).or_else(|| defect(q, true)).or_else(|| defect(x, false)),
        ("Divide", [_, y]) if util::tidy(y).is_int(0) => Some(format!("{e} divides by 0")),
        ("Power", [b, x]) if util::tidy(b).is_int(0) && util::tidy(x).as_rat().is_some_and(|x| x.is_neg()) => Some("the input divides by 0".into()),
        _ => a.iter().find_map(|x| defect(x, false)),
    }
}
fn answer(h: &str, a: &[Expr], e: &Expr) -> Outcome {
    let usage = |s: &str| Outcome::refused(format!("expected {s}")).read(e.to_string());
    let sym = |e: &Expr| e.as_sym().is_some();
    match (h, a) {
        ("Sum", [f, k]) if sym(k) => match sums::indefinite(f, k) {
            Some(v) => Outcome::exact(v, "stepping the index by one changes the result by exactly the summand"),
            None => Outcome::refused("no closed form was found whose step is the summand"),
        }
        .read(format!("a function of {k} whose step is {f}")),
        ("Sum", [f, r @ ..]) if !r.is_empty() && r.iter().all(|r| r.args_of("List").is_some()) => nested::sum(f, r),
        ("Sum", _) => usage("Sum[f, {k, lo, hi}]"),
        ("SumConvergence", [f, k]) if sym(k) => {
            let mut c = asym::convergence(f, k);
            let r = format!("whether the sum of {f} over {k} up to Infinity converges");
            if c.kind == asym::Kind::Unknown {
                // a power series in one of the other symbols
                let ps = f.variables().into_iter().filter(|x| x != k).map(|x| (asym::power_series(f, k, &x), x)).find(|p| p.0.is_ok());
                if let Some((Ok(p), x)) = ps {
                    return Outcome::exact(p.interval, p.reason).when(p.needs).note(format!("as a power series in real {x} around {} with radius of convergence {}", p.center, p.radius)).read(r);
                }
                if let Some(v) = f.variables().iter().find(|x| *x != k) {
                    c.reason = format!("{}, and it is not a power series in {v} whose radius could be found", c.reason);
                }
            }
            let why = if c.kind == asym::Kind::Unknown { c.reason.clone() } else { format!("{}: {}", c.test, c.reason) };
            match c.kind {
                asym::Kind::Absolute => Outcome::exact(Expr::bool(true), why).note("the convergence is absolute"),
                asym::Kind::Conditional => Outcome::exact(Expr::bool(true), why).note("the convergence is conditional: without the signs the series diverges"),
                asym::Kind::Diverges => Outcome::exact(Expr::bool(false), why),
                asym::Kind::Depends => match c.condition {
                    Some(q) => Outcome::exact(q, why),
                    None => Outcome::refused(why),
                },
                asym::Kind::Unknown => Outcome::refused(why),
            }
            .when(c.needs)
            .read(r)
        }
        ("SumConvergence", _) => usage("SumConvergence[f, k]"),
        ("RSolve" | "RSolveValue", [q, f, n]) if sym(n) => rsolve::rsolve(q, f, n),
        ("RSolve" | "RSolveValue", _) => usage("RSolve[{equation, starting values}, a[n], n]"),
        ("LaplaceTransform", [f, t, s]) => laplace::laplace(f, t, s),
        ("LaplaceTransform", _) => usage("LaplaceTransform[f, t, s]"),
        ("InverseLaplaceTransform", [f, s, t]) => laplace::inverse_laplace(f, s, t),
        ("InverseLaplaceTransform", _) => usage("InverseLaplaceTransform[F, s, t]"),
        ("LaplaceSolve", [q, y, t]) if sym(t) => laplace::laplace_solve(q, y, t),
        ("LaplaceSolve", _) => usage("LaplaceSolve[{equation, starting values}, y[t], t]"),
        ("FourierTransform", [f, t, w]) => fourier::fourier(f, t, w),
        ("FourierTransform", [f, t, w, r]) => match r.args_of("Rule").filter(|r| r[0].is_sym("FourierParameters")).and_then(|r| r[1].args_of("List")) {
            Some([p, q]) => fourier::fourier_with(f, t, w, &util::tidy(p), &util::tidy(q)),
            _ => usage("FourierTransform[f, t, w, FourierParameters -> {a, b}]"),
        },
        ("FourierTransform", _) => usage("FourierTransform[f, t, w]"),
        ("InverseFourierTransform", [f, w, t]) => fourier::inverse_fourier(f, w, t),
        ("InverseFourierTransform", _) => usage("InverseFourierTransform[F, w, t]"),
        ("ZTransform", [f, n, z]) => ztransform::ztransform(f, n, z),
        ("ZTransform", _) => usage("ZTransform[f, n, z]"),
        ("InverseZTransform", [f, z, n]) => ztransform::inverse_ztransform(f, z, n),
        ("InverseZTransform", _) => usage("InverseZTransform[F, z, n]"),
        ("FourierSeries", [f, r, n]) if sym(n) && range(r).is_some() => {
            let (t, lo, hi) = range(r).unwrap();
            fourier::fourier_series_outcome(f, &t, &lo, &hi, n)
        }
        ("FourierSeries", _) => usage("FourierSeries[f, {t, lo, hi}, n], where the function has period hi - lo"),
        ("FindSequenceFunction", [d, n]) => match guess::read_data(d) {
            Ok(v) => guess::find_sequence_function(&v, 1, n),
            Err(e) => Outcome::refused(e),
        },
        ("FindSequenceFunction", _) => usage("FindSequenceFunction[{a1, a2, ...}, n]"),
        ("FindLinearRecurrence" | "FindRecurrence", [d]) => {
            let linear = h == "FindLinearRecurrence";
            match guess::read_data(d) {
                Err(e) => Outcome::refused(e),
                Ok(v) => match guess::find_recurrence(&v, 1).filter(|r| !linear || r.c.iter().all(|c| c.as_constant().is_some())) {
                    None => Outcome::refused("no linear recurrence of small size fits all the data with terms left over as a test"),
                    Some(r) => {
                        let why = format!("this is a guess fitted to the data: {} equations fix the coefficients and {} more agree, but no finite list proves a recurrence", r.fitted, r.tested);
                        let k = r.order();
                        let v = if linear {
                            // the kernel {c1, c2, ...} of a(n) = c1 a(n-1) + c2 a(n-2) + ...
                            let l = r.c[k].as_constant().unwrap();
                            Expr::list((1..=k).map(|j| Expr::rat(-(r.c[k - j].as_constant().unwrap() / l.clone()))).collect())
                        } else {
                            r.expr(&Expr::sym("a"), &Expr::sym("n"))
                        };
                        Outcome::estimate(v, why)
                    }
                },
            }
            .read(format!("a linear recurrence for {d}, with the first term at index 1"))
        }
        ("FindLinearRecurrence" | "FindRecurrence", _) => usage("a list of exact numbers"),
        ("ProveSum", [q, n]) if sym(n) => match q.args_of("Equal").map(|q| (q[0].args_of("Sum"), q)) {
            Some((Some([f, r]), [_, rhs])) if range(r).is_some() => {
                let (k, lo, hi) = range(r).unwrap();
                prove::outcome(f, &k, &lo, &hi, n, rhs)
            }
            _ => usage("ProveSum[Sum[f, {k, lo, hi}] == closed form, n]"),
        },
        ("ProveSum", _) => usage("ProveSum[Sum[f, {k, lo, hi}] == closed form, n]"),
        ("ProveHolonomic", [q, x]) => match q.args_of("Equal") {
            Some([l, r]) => holonomic::prove_identity(l, r, x).0,
            _ => usage("ProveHolonomic[lhs == rhs, x]"),
        },
        ("ProveHolonomic", _) => usage("ProveHolonomic[lhs == rhs, x]"),
        ("DifferentialEquationOf", [f, x]) => holonomic::differential_equation(f, x),
        ("DifferentialEquationOf", _) => usage("DifferentialEquationOf[f, x]"),
        ("PowerSeries", [f, x, n]) => holonomic::power_series(f, x, n),
        ("PowerSeries", _) => usage("PowerSeries[f, x, n]"),
        ("HolonomicN", [f, r, d]) => match (r.args_of("Rule"), d.as_i64()) {
            (Some([x, v]), Some(d)) if d > 0 => match util::tidy(v).as_rat() {
                Some(v) => holonomic::evaluate(f, x, &v, d as usize),
                None => Outcome::refused("the point must be a whole number or a fraction"),
            },
            _ => usage("HolonomicN[f, x -> value, digits]"),
        },
        _ => usage("HolonomicN[f, x -> value, digits]"),
    }
}
