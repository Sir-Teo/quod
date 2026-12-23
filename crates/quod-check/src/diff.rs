//! A deliberately plain differentiator, separate from the engine's.
use quod_expr::{Expr, Node};

fn c(h: &str, a: &[&Expr]) -> Expr {
    Expr::call(h, a.iter().map(|x| (*x).clone()).collect())
}
fn mul(a: Expr, b: Expr) -> Expr {
    if a.is_int(0) || b.is_int(0) {
        return Expr::from(0);
    }
    if a.is_int(1) {
        return b;
    }
    if b.is_int(1) {
        return a;
    }
    Expr::call("Times", vec![a, b])
}
fn pow(a: &Expr, n: i64) -> Expr {
    Expr::call("Power", vec![a.clone(), Expr::from(n)])
}
fn add(a: Expr, b: Expr) -> Expr {
    if a.is_int(0) {
        return b;
    }
    if b.is_int(0) {
        return a;
    }
    Expr::call("Plus", vec![a, b])
}
fn neg(a: Expr) -> Expr {
    mul(Expr::from(-1), a)
}
/// d e / d x as an unsimplified expression; None if a rule is missing.
pub fn diff(e: &Expr, x: &Expr) -> Option<Expr> {
    let (zero, one) = (Expr::from(0), Expr::from(1));
    if e == x {
        return Some(one);
    }
    if !e.contains(x) {
        return Some(zero);
    }
    let Node::Fn(h, a) = &**e else { return Some(zero) };
    let name = h.as_sym().map_or("", |s| s.name());
    let chain = |outer: Expr| Some(mul(outer, diff(&a[0], x)?));
    match (name, &a[..]) {
        ("Plus", _) => a.iter().try_fold(zero, |s, t| Some(add(s, diff(t, x)?))),
        ("Times", _) => {
            let mut s = zero;
            for i in 0..a.len() {
                let d = diff(&a[i], x)?;
                let t = a.iter().enumerate().filter(|(j, _)| *j != i).fold(d, |p, (_, f)| mul(p, f.clone()));
                s = add(s, t);
            }
            Some(s)
        }
        ("Power", [b, n]) => {
            if !n.contains(x) {
                let m = Expr::call("Plus", vec![n.clone(), Expr::from(-1)]);
                let m = n.as_rat().map_or(m, |r| Expr::rat(r - quod_num::Rat::one()));
                return Some(mul(mul(n.clone(), c("Power", &[b, &m])), diff(b, x)?));
            }
            let lb = if b.is_sym("E") { one } else { c("Log", &[b]) };
            // (b^n)' = b^n (n' log b + n b'/b)
            let t = add(mul(diff(n, x)?, lb), mul(mul(n.clone(), diff(b, x)?), pow(b, -1)));
            Some(mul(e.clone(), t))
        }
        ("Sqrt", [u]) => chain(mul(Expr::frac(1, 2), pow(&c("Sqrt", &[u]), -1))),
        ("Exp", [_]) => chain(e.clone()),
        ("Log", [u]) => chain(pow(u, -1)),
        ("Log", [b, u]) => {
            diff(&mul(c("Log", &[u]), pow(&c("Log", &[b]), -1)), x)
        }
        ("Sin", [u]) => chain(c("Cos", &[u])),
        ("Cos", [u]) => chain(neg(c("Sin", &[u]))),
        ("Tan", [u]) => chain(pow(&c("Cos", &[u]), -2)),
        ("Cot", [u]) => chain(neg(pow(&c("Sin", &[u]), -2))),
        ("Sec", [u]) => chain(mul(c("Sec", &[u]), c("Tan", &[u]))),
        ("Csc", [u]) => chain(neg(mul(c("Csc", &[u]), c("Cot", &[u])))),
        ("ArcTan", [u]) => chain(pow(&add(one, pow(u, 2)), -1)),
        ("ArcSin", [u]) => chain(pow(&c("Sqrt", &[&add(one, neg(pow(u, 2)))]), -1)),
        ("ArcCos", [u]) => chain(neg(pow(&c("Sqrt", &[&add(one, neg(pow(u, 2)))]), -1))),
        ("Sinh", [u]) => chain(c("Cosh", &[u])),
        ("Cosh", [u]) => chain(c("Sinh", &[u])),
        ("Tanh", [u]) => chain(pow(&c("Cosh", &[u]), -2)),
        ("ArcSinh", [u]) => chain(pow(&c("Sqrt", &[&add(one, pow(u, 2))]), -1)),
        ("ArcTanh", [u]) => chain(pow(&add(one, neg(pow(u, 2))), -1)),
        ("Erf", [u]) => {
            let g = c("Exp", &[&neg(pow(u, 2))]);
            chain(mul(mul(Expr::from(2), pow(&c("Sqrt", &[&Expr::sym("Pi")]), -1)), g))
        }
        ("Abs", [u]) => chain(mul(u.clone(), pow(&c("Abs", &[u]), -1))),
        ("Integrate", [f, v]) if v == x => Some(f.clone()),
        (n, [u]) if !KNOWN.contains(&n) => {
            // Unknown function: f'(u) u'
            let (k, f) = match &**h {
                Node::Fn(d, f) if d.head_name() == Some("Derivative") && f.len() == 1 => (d.args()[0].as_i64()? + 1, f[0].clone()),
                _ => (1, h.clone()),
            };
            let d = Expr::apply(Expr::apply(Expr::call("Derivative", vec![Expr::from(k)]), vec![f]), vec![u.clone()]);
            chain(d)
        }
        _ => None,
    }
}
/// Built-in functions with no rule here: refuse rather than treat them as unknown.
const KNOWN: &[&str] = &[
    "List", "Equal", "Integrate", "Sum", "Limit", "D", "Floor", "Ceiling", "Round", "Sign", "Factorial", "Gamma", "Det",
    "ArcCosh", "Function", "Rule", "Max", "Min", "Mod",
];
