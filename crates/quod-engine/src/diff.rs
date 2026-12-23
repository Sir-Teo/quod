//! Differentiation, with a readable derivation.
use crate::arith::*;
use quod_expr::{Expr, Node};

/// One line of a derivation: `lhs = rhs`, justified by `rule` and the child steps.
#[derive(Clone, Debug)]
pub struct Step {
    pub rule: String,
    pub lhs: Expr,
    pub rhs: Expr,
    pub kids: Vec<Step>,
}
impl Step {
    pub fn new(rule: impl Into<String>, lhs: Expr, rhs: Expr, kids: Vec<Step>) -> Step {
        Step { rule: rule.into(), lhs, rhs, kids }
    }
}

/// Derivative of the outer function at u.
pub fn outer(name: &str, u: &Expr) -> Option<Expr> {
    let one = i(1);
    let sq = powi(u, 2);
    Some(match name {
        "Sin" => f("Cos", u),
        "Cos" => neg(&f("Sin", u)),
        "Tan" => powi(&f("Sec", u), 2),
        "Cot" => neg(&powi(&f("Csc", u), 2)),
        "Sec" => mul(&f("Sec", u), &f("Tan", u)),
        "Csc" => neg(&mul(&f("Csc", u), &f("Cot", u))),
        "ArcSin" => power(&sub(&one, &sq), &q(-1, 2)),
        "ArcCos" => neg(&power(&sub(&one, &sq), &q(-1, 2))),
        "ArcTan" => powi(&add(&one, &sq), -1),
        "Sinh" => f("Cosh", u),
        "Cosh" => f("Sinh", u),
        "Tanh" => powi(&f("Cosh", u), -2),
        "ArcSinh" => power(&add(&one, &sq), &q(-1, 2)),
        "ArcCosh" => mul(&power(&sub(u, &one), &q(-1, 2)), &power(&add(u, &one), &q(-1, 2))),
        "ArcTanh" => powi(&sub(&one, &sq), -1),
        "Log" => powi(u, -1),
        "Erf" => times(vec![i(2), power(&s("Pi"), &q(-1, 2)), exp(&neg(&sq))]),
        "Cbrt" => div(&q(1, 3), &powi(&f("Cbrt", u), 2)),
        "Abs" => div(u, &f("Abs", u)),
        "Sign" | "Floor" | "Ceiling" | "Round" => i(0),
        _ => return None,
    })
}
/// Derivative of an unknown function: f'[u], f''[u], ...
fn formal(e: &Expr) -> Option<Expr> {
    let Node::Fn(h, a) = e.node() else { return None };
    let (k, g) = match h.node() {
        Node::Fn(d, g) if d.head_name() == Some("Derivative") && g.len() == 1 => (d.args()[0].as_i64()? + 1, g[0].clone()),
        _ => (1, h.clone()),
    };
    Some(Expr::apply(Expr::apply(Expr::call("Derivative", vec![i(k)]), vec![g]), a.to_vec()))
}
pub fn d(e: &Expr, x: &Expr) -> Expr {
    if e == x {
        return i(1);
    }
    if !e.contains(x) {
        return i(0);
    }
    let a = e.args();
    let inert = || Expr::call("D", vec![e.clone(), x.clone()]);
    match (e.head_name(), a.len()) {
        (Some("Plus"), _) => plus(a.iter().map(|t| d(t, x)).collect()),
        (Some("List" | "Equal"), _) => Expr::apply(s(e.head_name().unwrap()), a.iter().map(|t| d(t, x)).collect()),
        (Some("Times"), _) => plus(
            (0..a.len())
                .filter(|&k| a[k].contains(x))
                .map(|k| {
                    let mut v = a.to_vec();
                    v[k] = d(&a[k], x);
                    times(v)
                })
                .collect(),
        ),
        (Some("Power"), 2) => {
            let (b, n) = (&a[0], &a[1]);
            if !n.contains(x) {
                return times(vec![n.clone(), power(b, &sub(n, &i(1))), d(b, x)]);
            }
            if !b.contains(x) {
                return times(vec![e.clone(), log(b), d(n, x)]);
            }
            mul(e, &add(&mul(&d(n, x), &log(b)), &times(vec![n.clone(), d(b, x), powi(b, -1)])))
        }
        (Some("Integrate"), 2) if a[1] == *x => a[0].clone(),
        _ if crate::cases::is_case(e) && outer(e.head_name().unwrap_or(""), &a[0]).is_none() => crate::cases::derivative(e, x).unwrap_or_else(inert),
        (Some(h), 1) => match outer(h, &a[0]) {
            Some(o) => mul(&o, &d(&a[0], x)),
            None if matches!(h, "Factorial" | "Gamma" | "Sum" | "Det") => inert(),
            None => mul(&formal(e).unwrap(), &d(&a[0], x)),
        },
        (None, 1) => formal(e).map_or_else(inert, |o| mul(&o, &d(&a[0], x))),
        _ => inert(),
    }
}
fn fn_title(h: &str) -> &'static str {
    match h {
        "Sin" => "sine",
        "Cos" => "cosine",
        "Tan" => "tangent",
        "Log" => "logarithm",
        "ArcTan" => "arctangent",
        "ArcSin" => "arcsine",
        "Sinh" | "Cosh" | "Tanh" => "hyperbolic function",
        _ => "function",
    }
}
/// The same derivative as `d`, as a derivation tree.
pub fn steps(e: &Expr, x: &Expr) -> Step {
    let lhs = Expr::call("D", vec![e.clone(), x.clone()]);
    let rhs = d(e, x);
    let mk = |r: &str, k: Vec<Step>| Step::new(r, lhs.clone(), rhs.clone(), k);
    if !e.contains(x) {
        return mk("The derivative of a constant is 0", vec![]);
    }
    if e == x {
        return mk("The derivative of the variable itself is 1", vec![]);
    }
    let a = e.args();
    let sub_steps = |v: Vec<&Expr>| v.into_iter().filter(|t| t.contains(x) && *t != x).map(|t| steps(t, x)).collect::<Vec<_>>();
    match (e.head_name(), a.len()) {
        (Some("Plus"), _) => mk("Differentiate term by term", sub_steps(a.iter().collect())),
        (Some("Times"), _) => {
            let (c, dep): (Vec<&Expr>, Vec<&Expr>) = a.iter().partition(|t| !t.contains(x));
            if !c.is_empty() {
                let rest = times(dep.into_iter().cloned().collect());
                return mk("Move the constant factor outside", sub_steps(vec![&rest]));
            }
            // A quotient reads better as such.
            if dep.iter().any(|t| t.args_of("Power").is_some_and(|p| p[1].as_rat().is_some_and(|r| r.is_neg()))) {
                let (n, den) = crate::simplify::numden(e);
                if den.contains(x) && n.contains(x) {
                    return mk("Quotient rule: (u/v)′ = (u′v − uv′)/v²", sub_steps(vec![&n, &den]));
                }
            }
            mk("Product rule: (uv)′ = u′v + uv′", sub_steps(dep))
        }
        (Some("Power"), 2) => {
            let (b, n) = (&a[0], &a[1]);
            match (b.contains(x), n.contains(x)) {
                (true, false) if b == x => mk("Power rule: (xⁿ)′ = n xⁿ⁻¹", vec![]),
                (true, false) => mk("Chain rule with the power rule: (uⁿ)′ = n uⁿ⁻¹ u′", sub_steps(vec![b])),
                (false, true) if b.is_sym("E") => mk(
                    if n == x { "The exponential function is its own derivative" } else { "Chain rule: (eᵘ)′ = eᵘ u′" },
                    sub_steps(vec![n]),
                ),
                (false, true) => mk("Exponential rule: (aᵘ)′ = aᵘ ln(a) u′", sub_steps(vec![n])),
                _ => {
                    let l = mul(n, &log(b));
                    mk("Logarithmic differentiation: (uᵛ)′ = uᵛ (v ln u)′", sub_steps(vec![&l]))
                }
            }
        }
        (Some(h), 1) if outer(h, &a[0]).is_some() => {
            let t = fn_title(h);
            if a[0] == *x {
                mk(&format!("Standard derivative of the {t}"), vec![])
            } else {
                mk(&format!("Chain rule on the {t}: differentiate outside, then multiply by the inside’s derivative"), sub_steps(vec![&a[0]]))
            }
        }
        _ if crate::cases::is_case(e) => mk("Differentiate in each case separately; where the cases meet has to be looked at on its own", vec![]),
        _ => mk("Definition of the derivative", vec![]),
    }
}
