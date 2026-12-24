//! Indefinite integration whose every answer is checked by differentiation.
//!
//! The engine is the parallel Risch method (Risch-Norman; Bronstein's "Poor man's
//! integrator"; Blake, arXiv 2609.25616, for radicals) over towers of logarithms,
//! exponentials, trigonometric pairs, inverse functions and square or higher roots, driven by
//! a budgeted search over changes of variable. Where no elementary antiderivative exists the
//! crate says so only when it has a proof (`liouville.rs` lists the theorems).
//!
//! What each answer is worth:
//! * exact and proved: `Proof::Proved` (the independent checker differentiated the answer) and
//!   `Proof::ProvedWithDefinitions` (the derivatives of Erf, ArcCosh, ... come from this crate);
//! * evidence: `Proof::Checked`, F' = f at the stated number of points, to about nine digits;
//! * a theorem: `Outcome::NotElementary`, for general values of any parameters;
//! * refused: `Outcome::GaveUp`, with one sentence saying why.
//!
//! An antiderivative is unique up to a constant on each interval where it is continuous.
//! `conditions` name the part of the line an answer is for, and `jumps` lists steps that were
//! seen. For a definite integral ask [`continuous_on`], which answers `Proved` only from
//! rigorous enclosures (`quod_num::Ball`), and then subtract the endpoint values.
//!
//! ```
//! use quod_expr::{parse, Expr};
//! use quod_integrate::{integrate, Outcome};
//! let x = Expr::sym("x");
//! let Outcome::Found(a) = integrate(&parse("x Exp[x]").unwrap(), &x, 1_000_000) else { panic!() };
//! assert_eq!(a.antiderivative.to_string(), "(x - 1)*E^x");
//! assert!(a.proof.is_proof());
//! let r = integrate(&parse("Exp[x^2]").unwrap(), &x, 1_000_000);
//! assert!(matches!(r, Outcome::NotElementary { special_form: Some(_), .. }));
//! ```
#![forbid(unsafe_code)]
mod fp;
mod liouville;
mod linear;
mod num;
mod ops;
mod pmint;
mod pretty;
mod range;
mod rational;
mod search;
mod special;
mod tower;
mod verify;

pub use ops::{canon, diff, SPECIAL};
pub use range::{continuous_on, Continuity};
pub use verify::Proof;

use quod_expr::Expr;
use std::rc::Rc;

/// A default for interactive use: usually a few milliseconds, several seconds at worst.
pub const DEFAULT_BUDGET: u64 = 60_000_000;

/// An antiderivative that has passed at least one check.
#[derive(Clone, Debug)]
pub struct Antiderivative {
    pub antiderivative: Expr,
    /// One line in plain words.
    pub method: String,
    /// Where F' = f was established: `Unequal[a, 0]`, `Greater[x, 0]`, ..., or
    /// `Element[f, Reals]` for wherever the integrand is real.
    pub conditions: Vec<Expr>,
    pub proof: Proof,
    /// False if special functions such as Erf occur.
    pub elementary: bool,
    /// Points where this formula jumps although the integrand is continuous there. Found by
    /// sampling between -7 and 7 and at zeros of arguments of roots, logarithms and absolute
    /// values; not searched with parameters or special functions. So a listed point is a
    /// warning, but an empty list is no guarantee: ask [`continuous_on`] about an interval
    /// before subtracting endpoint values.
    pub jumps: Vec<f64>,
}
#[derive(Clone, Debug)]
pub enum Outcome {
    Found(Antiderivative),
    /// Proved: no elementary antiderivative exists. A special-function form may still.
    NotElementary { reason: String, special_form: Option<Antiderivative> },
    /// Nothing found and nothing proved. The text says which limit was reached.
    GaveUp { reason: String },
}

/// Integrate f with respect to the symbol x. `budget` counts elementary operations.
pub fn integrate(f: &Expr, x: &Expr, budget: u64) -> Outcome {
    let r = whole(f, x, budget);
    let open = match &r {
        Outcome::Found(_) => false,
        Outcome::NotElementary { special_form, .. } => special_form.is_none(),
        Outcome::GaveUp { .. } => true,
    };
    if !open || f.leaves() > 400 || x.as_sym().is_none() {
        return r;
    }
    match pretty::expand_consts(&ops::canon(f)).args_of("Plus") {
        Some(ts) if ts.len() <= 12 => by_terms(f, ts, x, budget, r),
        _ => r,
    }
}
/// Term by term, when the sum as a whole was not settled.
fn by_terms(f: &Expr, ts: &[Expr], x: &Expr, budget: u64, r: Outcome) -> Outcome {
    let (mut sum, mut cond, mut hard, mut open, mut why) = (vec![], vec![], 0, false, String::new());
    let mut complete = true;
    for t in ts {
        match whole(t, x, budget / ts.len() as u64) {
            Outcome::Found(a) => {
                // a theorem about the sum needs the other parts proved, not just checked
                open |= !a.elementary || !a.proof.is_proof();
                sum.push(a.antiderivative);
                cond.extend(a.conditions);
            }
            Outcome::NotElementary { reason, special_form } => {
                hard += 1;
                why = format!("The part {t} has no elementary antiderivative and all the rest has one. {reason}");
                match special_form {
                    Some(a) => {
                        sum.push(a.antiderivative);
                        cond.extend(a.conditions);
                    }
                    None => complete = false,
                }
            }
            Outcome::GaveUp { .. } => return r,
        }
    }
    let total = if complete { Some(ops::plus(sum)) } else { None };
    let special = total.and_then(|e| {
        let g = ops::plain_logs(&ops::canon(f));
        let (pts, odd) = verify::samples(&g, x);
        let (proof, region) = verify::check(&e, x, &g, f, (&pts, &odd))?;
        cond.retain(|c| c.head_name() == Some("Unequal"));
        cond.extend(region);
        nonzero(&e, &g, x, &mut cond);
        cond.dedup();
        let jumps = match &pts[..] { [p, ..] if g.variables().len() == 1 => verify::jumps(&e, x, &g, p), _ => vec![] };
        Some(Antiderivative { elementary: !ops::has(&e, SPECIAL), antiderivative: e, method: "term by term".into(), conditions: cond, proof, jumps })
    });
    match (r, special) {
        (Outcome::NotElementary { reason, .. }, sp) => Outcome::NotElementary { reason, special_form: sp },
        (_, sp) if hard == 1 && !open => Outcome::NotElementary { reason: why, special_form: sp },
        (_, Some(a)) => Outcome::Found(a),
        (r, None) => r,
    }
}
fn whole(f: &Expr, x: &Expr, budget: u64) -> Outcome {
    let give = |r: &str| Outcome::GaveUp { reason: r.to_string() };
    if x.as_sym().is_none() || quod_expr::is_constant(x.as_sym().unwrap().name()) {
        return give("The variable of integration must be a plain letter.");
    }
    if f.leaves() > 2000 {
        return give("The integrand is too long for this method.");
    }
    fn deeper(e: &Expr, n: usize) -> bool {
        n == 0 || e.args().iter().any(|a| deeper(a, n - 1))
    }
    if deeper(f, 50) {
        return give("The integrand has functions nested too deeply for this method.");
    }
    if f.any(&mut |t| matches!(t.node(), quod_expr::Node::Real(_) | quod_expr::Node::Dec(..) | quod_expr::Node::Str(_))) {
        return give("The integrand contains rounded decimals; exact integration needs exact numbers such as 1/10.");
    }
    const BAD: &[&str] = &["Infinity", "ComplexInfinity", "Indeterminate", "Null", "True", "False"];
    if f.any(&mut |t| BAD.iter().any(|b| t.is_sym(b)) || matches!(t.head_name(), Some("List" | "Equal" | "Rule" | "Less" | "Greater"))) {
        return give("The integrand is not a single formula with finite values.");
    }
    const ONE: &[&str] = &[
        "Exp", "Sqrt", "Sin", "Cos", "Tan", "Cot", "Sec", "Csc", "ArcSin", "ArcCos", "ArcTan", "ArcCot", "ArcSec", "ArcCsc", "Sinh", "Cosh", "Tanh", "Coth",
        "Sech", "Csch", "ArcSinh", "ArcCosh", "ArcTanh", "ArcCoth", "Abs", "Erf",
    ];
    let mut odd = None;
    f.any(&mut |t| {
        if let Some(h) = t.head_name().filter(|h| ONE.contains(h) && t.args().len() != 1 && !(*h == "ArcTan" && t.args().len() == 2)) {
            odd = Some(h.to_string());
        }
        odd.is_some()
    });
    if let Some(h) = odd {
        return give(&format!("{h} takes exactly one input."));
    }
    if undefined(f) {
        return give("Part of the integrand is undefined: a division by zero, 0^0, the logarithm of zero or a tangent at a pole.");
    }
    let g = ops::plain_logs(&ops::canon(f));
    let zero_div = |t: &Expr| t.args_of("Power").is_some_and(|a| a[0].is_int(0) && !a[1].as_rat().is_some_and(|r| !r.is_neg() && !r.is_zero()));
    if g.any(&mut |t| BAD.iter().any(|b| t.is_sym(b)) || zero_div(t) || t.args_of("Log").is_some_and(|a| a.first().is_some_and(|b| b.is_int(0)))) {
        return give("The integrand divides by zero or takes the logarithm of zero, so it is undefined.");
    }
    if !g.contains(x) {
        return Outcome::Found(Antiderivative {
            antiderivative: ops::mul(&g, x),
            method: "constant".into(),
            conditions: vec![],
            proof: Proof::Proved,
            elementary: true,
            jumps: vec![],
        });
    }
    let fuel = tower::Fuel::new(budget);
    let (pts, odd) = verify::samples(&g, x);
    let pts = Rc::new(pts);
    if pts.len() < 4 {
        return give("The integrand could not be evaluated at enough points to check an answer.");
    }
    let small = |p: &verify::Env| num::eval(&g, p).is_some_and(|v| v.abs() < 1e-9) || p.last().is_some_and(|v| v.1.abs() > 1.5);
    if pts.iter().all(small) && quod_check::prove_zero(f) {
        return Outcome::Found(Antiderivative {
            antiderivative: Expr::from(0),
            method: "the integrand is zero".into(),
            conditions: vec![],
            proof: Proof::Proved,
            elementary: true,
            jumps: vec![],
        });
    }
    let mut best: Option<Antiderivative> = None;
    let mut impossible;
    let rank = |a: &Antiderivative| {
        let dom = a.conditions.iter().filter(|c| c.head_name() != Some("Unequal")).count();
        (!a.elementary as usize + ops::has(&a.antiderivative, &["Hypergeometric2F1"]) as usize, dom, !a.proof.is_proof() as usize, !a.jumps.is_empty() as usize, clutter(&a.antiderivative))
    };
    let mut tries = 0;
    {
        let mut accept = |h: search::Hit| -> bool {
            tries += 1;
            for tidy in [true, false] {
                let e = if tidy { tidy_tan(&h.f, x, &pts) } else { ops::plain_logs(&h.f) };
                if let Some((proof, region)) = verify::check(&e, x, &g, f, (&pts, &odd)) {
                    let mut conditions: Vec<Expr> = h.conditions.iter().filter(|c| !c.variables().is_empty()).cloned().collect();
                    conditions.extend(region);
                    nonzero(&e, &g, x, &mut conditions);
                    let mut method = h.how.iter().map(|s| s.as_str()).chain([h.by]).collect::<Vec<_>>().join("; then ");
                    let single = g.variables().len() == 1;
                    let mut jumps = if single { verify::jumps(&e, x, &g, &pts[0]) } else { vec![] };
                    let (mut e, mut proof) = (e, proof);
                    if let Some(m) = pretty::mend_steps(&e, x, &jumps) {
                        if let Some((p, None)) = verify::check(&m, x, &g, f, (&pts, &odd)) {
                            let left = verify::jumps(&m, x, &g, &pts[0]);
                            if left.len() < jumps.len() && (p.is_proof() || !proof.is_proof()) {
                                (e, proof, jumps) = (m, p, left);
                            }
                        }
                    }
                    if ops::has(&e, SPECIAL) {
                        method += ", with special functions";
                    }
                    let a = Antiderivative { elementary: !ops::has(&e, SPECIAL), antiderivative: e, method, conditions, proof, jumps };
                    if best.as_ref().is_none_or(|b| rank(&a) < rank(b)) {
                        best = Some(a);
                    }
                    break;
                }
            }
            match &best {
                Some(b) => {
                    // Good and short enough, or else look a little longer for something nicer.
                    fuel.cap(EXTRA);
                    let r = rank(b);
                    (r.1 == 0 && r.2 == 0 && r.3 == 0 && r.4 <= 25 + 2 * f.leaves()) || tries >= 6 || h.by == search::TABLE
                }
                None => false,
            }
        };
        let mut s = search::Search::new(x, fuel.clone(), &mut accept);
        s.run(&g, pts.clone());
        impossible = s.impossible.take();
    }
    if g.variables().len() > 1 {
        impossible = impossible.map(|r: String| r + " (This is for general values of the parameters; particular values can be exceptions.)");
    }
    match (best, impossible) {
        (Some(a), None) => Outcome::Found(a),
        (Some(a), Some(reason)) if !a.elementary => Outcome::NotElementary { reason, special_form: Some(a) },
        // Both cannot be right; only a proof of the answer outranks a proof of impossibility.
        (Some(a), Some(_)) if a.proof.is_proof() => Outcome::Found(a),
        (Some(_), Some(_)) => give("Two of our methods contradict each other here, so neither result is shown."),
        (None, Some(reason)) => Outcome::NotElementary { reason, special_form: None },
        (None, None) if fuel.left() < 0 => give("The work limit was reached before an antiderivative was found."),
        (None, None) => give("No antiderivative was found, and no proof that none exists."),
    }
}
/// Is there a division by an exact zero, 0^0, log 0 or tan(pi/2)? Looked for before anything
/// is simplified, since 0/0 would otherwise turn into 0.
fn undefined(e: &Expr) -> bool {
    let zero = |b: &Expr| {
        let c = ops::canon(b);
        c.is_int(0) || c.variables().is_empty() && !c.is_number() && num::eval(&c, &[]).is_some_and(|v| v.abs() < 1e-9) && quod_check::prove_zero(b)
    };
    e.any(&mut |t| {
        if t.leaves() > 60 {
            return false;
        }
        match (t.head_name(), t.args()) {
            (Some("Power"), [b, k]) => !k.as_rat().is_some_and(|r| !r.is_neg() && !r.is_zero()) && zero(b),
            (Some("Log"), [u]) => zero(u),
            (Some("Log"), [b, u]) => zero(u) || zero(&ops::sub(b, &Expr::from(1))),
            (Some("Tan" | "Sec"), [u]) => zero(&ops::f("Cos", u)),
            (Some("Cot" | "Csc"), [u]) => zero(&ops::f("Sin", u)),
            (Some("Coth" | "Csch"), [u]) => zero(u),
            _ => false,
        }
    })
}
/// Real value of an elementary formula at a point, None where it is complex, undefined or has
/// a special function. Machine precision, for plots and endpoint tests.
pub fn value(e: &Expr, at: &[(Expr, f64)]) -> Option<f64> {
    if ops::has(e, SPECIAL) || ops::has(e, &["RootSum"]) {
        return None;
    }
    num::real(e, at).filter(|v| v.is_finite())
}
/// Parameters the answer divides by although the integrand does not must not vanish.
fn nonzero(e: &Expr, g: &Expr, x: &Expr, out: &mut Vec<Expr>) {
    let zero = Expr::from(0);
    let dens = |e: &Expr| {
        let mut v: Vec<Expr> = vec![];
        e.any(&mut |t| {
            if let Some([b, k]) = t.args_of("Power") {
                if !b.contains(x) && !b.variables().is_empty() && k.as_rat().is_some_and(|k| k.is_neg()) {
                    // a root vanishes with its content
                    let mut b = b.clone();
                    while let Some(c) = b.args_of("Power").filter(|a| a[1].as_rat().is_some()).map(|a| a[0].clone()) {
                        b = c;
                    }
                    if !v.contains(&b) {
                        v.push(b);
                    }
                }
            }
            false
        });
        v
    };
    let have = dens(g);
    for b in dens(e) {
        let c = Expr::call("Unequal", vec![b.clone(), zero.clone()]);
        if !have.contains(&b) && !out.contains(&c) {
            out.push(c);
        }
    }
}
/// Work allowed for finding a nicer form once an answer is known.
const EXTRA: i64 = 6_000_000;

/// Size, counting nested radicals as extra.
pub(crate) fn clutter(e: &Expr) -> usize {
    let mut n = e.leaves();
    e.any(&mut |t| {
        if let Some([b, k]) = t.args_of("Power") {
            if k.as_rat().is_some_and(|r| !r.is_int()) && b.any(&mut |u| u.args_of("Power").is_some_and(|a| a[1].as_rat().is_some_and(|r| !r.is_int()))) {
                n += 12;
            }
        }
        false
    });
    n
}
fn tidy_tan(e: &Expr, x: &Expr, pts: &[verify::Env]) -> Expr {
    // The common sign at all sample points, if there is one.
    let sign = |a: &Expr| {
        let v: Vec<f64> = pts.iter().filter_map(|p| num::real(a, p)).collect();
        let all = v.iter().all(|w| *w > 0.0) || v.iter().all(|w| *w < 0.0);
        if all && !v.is_empty() && v.len() == pts.len() { Some(v[0]) } else { None }
    };
    let r = pretty::continuous_tan(&pretty::tidy(&ops::plain_logs(e)), x, &sign);
    pretty::finish(&r, x, &sign)
}
