//! Light canonical arithmetic on expressions, plus a differentiator that also knows the
//! special functions. Every rewrite here holds for all complex values (principal branches).
use quod_expr::{cmp, Expr, Node};
use quod_num::{prime, Int, Rat};

pub fn i(n: i64) -> Expr {
    Expr::from(n)
}
pub fn q(a: i64, b: i64) -> Expr {
    Expr::frac(a, b)
}
pub fn s(n: &str) -> Expr {
    Expr::sym(n)
}
pub fn add(a: &Expr, b: &Expr) -> Expr {
    plus(vec![a.clone(), b.clone()])
}
pub fn sub(a: &Expr, b: &Expr) -> Expr {
    plus(vec![a.clone(), neg(b)])
}
pub fn mul(a: &Expr, b: &Expr) -> Expr {
    times(vec![a.clone(), b.clone()])
}
pub fn div(a: &Expr, b: &Expr) -> Expr {
    times(vec![a.clone(), powi(b, -1)])
}
pub fn neg(a: &Expr) -> Expr {
    times(vec![i(-1), a.clone()])
}
pub fn powi(a: &Expr, n: i64) -> Expr {
    pow(a, &i(n))
}
pub fn sqrt(a: &Expr) -> Expr {
    pow(a, &q(1, 2))
}
pub fn exp(a: &Expr) -> Expr {
    pow(&s("E"), a)
}
pub fn log(a: &Expr) -> Expr {
    if a.is_int(1) {
        return i(0);
    }
    if a.is_sym("E") {
        return i(1);
    }
    f("Log", a)
}
pub fn f(h: &str, a: &Expr) -> Expr {
    if let (Some(r), "Abs") = (a.as_rat(), h) {
        return Expr::rat(r.abs());
    }
    Expr::call(h, vec![a.clone()])
}
/// Numeric coefficient and the rest.
pub fn split_coef(t: &Expr) -> (Rat, Expr) {
    if let Some(r) = t.as_rat() {
        return (r, i(1));
    }
    if let Some(a) = t.args_of("Times") {
        if let Some(r) = a[0].as_rat() {
            return (r, if a.len() == 2 { a[1].clone() } else { Expr::call("Times", a[1..].to_vec()) });
        }
    }
    (Rat::one(), t.clone())
}
pub fn plus(v: Vec<Expr>) -> Expr {
    let mut num = Rat::zero();
    let mut ts: Vec<(Expr, Rat)> = vec![];
    let mut st: Vec<Expr> = v.into_iter().rev().collect();
    while let Some(t) = st.pop() {
        if let Some(a) = t.args_of("Plus") {
            st.extend(a.iter().rev().cloned());
            continue;
        }
        let (c, r) = split_coef(&t);
        if r.is_int(1) {
            num = num + c;
        } else if let Some(k) = ts.iter().position(|x| x.0 == r) {
            ts[k].1 = &ts[k].1 + &c;
        } else {
            ts.push((r, c));
        }
    }
    let mut out: Vec<Expr> = vec![];
    if !num.is_zero() {
        out.push(Expr::rat(num));
    }
    let mut rest: Vec<Expr> = ts.into_iter().filter(|t| !t.1.is_zero()).map(|(r, c)| scaled(c, r)).collect();
    rest.sort_by(cmp);
    out.extend(rest);
    match out.len() {
        0 => i(0),
        1 => out.pop().unwrap(),
        _ => Expr::call("Plus", out),
    }
}
fn scaled(c: Rat, r: Expr) -> Expr {
    if c.is_one() {
        return r;
    }
    if let Some(a) = r.args_of("Times") {
        let mut v = vec![Expr::rat(c)];
        v.extend_from_slice(a);
        return Expr::call("Times", v);
    }
    Expr::call("Times", vec![Expr::rat(c), r])
}
pub fn times(v: Vec<Expr>) -> Expr {
    let mut num = Rat::one();
    let mut fs: Vec<(Expr, Expr)> = vec![];
    let mut st: Vec<Expr> = v.into_iter().rev().collect();
    while let Some(t) = st.pop() {
        if let Some(a) = t.args_of("Times") {
            st.extend(a.iter().rev().cloned());
            continue;
        }
        if let Some(r) = t.as_rat() {
            if r.is_zero() {
                return i(0);
            }
            num = num * r;
            continue;
        }
        let (b, e) = t.base_exp();
        match fs.iter().position(|x| x.0 == b) {
            Some(k) => fs[k].1 = add(&fs[k].1, &e),
            None => fs.push((b, e)),
        }
    }
    let mut rest = vec![];
    let mut again = false;
    for (b, e) in fs {
        let p = pow(&b, &e);
        again |= p.args_of("Times").is_some() || (p.is_number());
        match p.as_rat() {
            Some(r) => num = num * r,
            None => rest.push(p),
        }
    }
    if again && rest.iter().any(|t| t.args_of("Times").is_some()) {
        rest.push(Expr::rat(num));
        return times(rest);
    }
    if num.is_zero() {
        return i(0);
    }
    rest.sort_by(cmp);
    if rest.is_empty() {
        return Expr::rat(num);
    }
    if num == Rat::from(-1) && rest.len() == 1 {
        if let Some(a) = rest[0].args_of("Plus") {
            return plus(a.iter().map(neg).collect());
        }
    }
    let r = if rest.len() == 1 { rest.pop().unwrap() } else { Expr::call("Times", rest) };
    scaled(num, r)
}
/// c^e for rational c > 0 with perfect powers taken out; None if already reduced.
fn rat_pow(c: &Rat, e: &Rat) -> Option<Expr> {
    if let Some(n) = e.to_i64() {
        return if n.abs() <= 4096 && (!c.is_zero() || n > 0) { Some(Expr::rat(c.pow(n))) } else { None };
    }
    if c.is_zero() {
        return if e.is_neg() { None } else { Some(i(0)) };
    }
    if c.is_neg() {
        if *e == Rat::frac(1, 2) {
            return Some(times(vec![s("I"), sqrt(&Expr::rat(-c))]));
        }
        return None;
    }
    if c.num().bits() + c.den().bits() > 100 {
        return None;
    }
    let mut out = Rat::one();
    let mut left: Vec<(Rat, Int)> = vec![]; // (exponent in (0,1), base)
    for (part, sg) in [(c.num(), 1i64), (c.den(), -1)] {
        for (p, k) in prime::factor(part).0 {
            if p.is_one() {
                continue;
            }
            let ex = e * &Rat::from(sg * k as i64);
            let w = ex.floor();
            out = out * Rat::from(p.clone()).pow(w.to_i64()?);
            let r = ex - Rat::from(w);
            if !r.is_zero() {
                match left.iter_mut().find(|t| t.0 == r) {
                    Some(t) => t.1 = &t.1 * &p,
                    None => left.push((r, p)),
                }
            }
        }
    }
    let v: Vec<Expr> = left.into_iter().map(|(r, b)| Expr::call("Power", vec![Expr::int(b), Expr::rat(r)])).collect();
    if out.is_one() && v.len() == 1 && v[0].args()[0].as_rat().as_ref() == Some(c) {
        return None;
    }
    let mut w = vec![Expr::rat(out)];
    w.extend(v);
    w.retain(|t| !t.is_int(1));
    w.sort_by(cmp);
    Some(match w.len() {
        0 => i(1),
        1 => w.pop().unwrap(),
        _ => Expr::call("Times", w),
    })
}
pub fn pow(b: &Expr, e: &Expr) -> Expr {
    if e.is_int(0) || b.is_int(1) {
        return i(1);
    }
    if e.is_int(1) {
        return b.clone();
    }
    if let Some(r) = e.as_rat() {
        if let Some(c) = b.as_rat() {
            if let Some(v) = rat_pow(&c, &r) {
                return v;
            }
        }
        if let Some(n) = r.to_i64() {
            if b.is_sym("I") {
                return [i(1), s("I"), i(-1), neg(&s("I"))][n.rem_euclid(4) as usize].clone();
            }
            if let Some([b2, e2]) = b.args_of("Power") {
                return pow(b2, &mul(e2, e));
            }
            if let Some(a) = b.args_of("Times") {
                return times(a.iter().map(|t| pow(t, e)).collect());
            }
        } else {
            // positive numeric content comes out of any root
            let (c, rest) = split_coef(b);
            if !c.is_one() && !rest.is_int(1) {
                if !c.is_neg() {
                    return mul(&pow(&Expr::rat(c), e), &pow(&rest, e));
                } else if c != Rat::from(-1) {
                    return mul(&pow(&Expr::rat(-&c), e), &pow(&neg(&rest), e));
                }
            }
            // sqrt(b^2k) stays put, sqrt(1/b) stays put: both depend on the branch
        }
    }
    if b.is_sym("E") {
        // e^(k log u) = u^k
        let (mut out, mut rest) = (vec![], vec![]);
        for t in e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec()) {
            let (c, r) = split_coef(&t);
            match r.args_of("Log") {
                Some([u]) => out.push(pow(u, &Expr::rat(c))),
                _ => rest.push(t),
            }
        }
        if !out.is_empty() {
            let r = plus(rest);
            if !r.is_int(0) {
                out.push(Expr::call("Power", vec![b.clone(), r]));
            }
            return times(out);
        }
    }
    Expr::call("Power", vec![b.clone(), e.clone()])
}
/// Rebuild with the constructors above and one spelling per function.
pub fn canon(e: &Expr) -> Expr {
    let Node::Fn(h, a) = e.node() else { return e.clone() };
    let a: Vec<Expr> = a.iter().map(canon).collect();
    match (h.as_sym().map_or("", |s| s.name()), &a[..]) {
        ("Plus", _) => plus(a),
        ("Times", _) => times(a),
        ("Power", [b, n]) => pow(b, n),
        ("Sqrt", [u]) => sqrt(u),
        ("Cbrt", [u]) if u.as_rat().is_some_and(|r| !r.is_neg()) => pow(u, &q(1, 3)),
        ("Exp", [u]) => exp(u),
        ("Minus", [u]) => neg(u),
        ("Subtract", [u, v]) => sub(u, v),
        ("Divide", [u, v]) => div(u, v),
        ("Log", [b, u]) => div(&log(u), &log(b)),
        ("Log", [u]) => log(u),
        // the angle of the point (u, v), u > 0
        ("ArcTan", [u, v]) if u.as_rat().is_some_and(|r| !r.is_neg() && !r.is_zero()) => f("ArcTan", &div(v, u)),
        ("Abs", [u]) => f("Abs", u),
        ("Coth", [u]) => powi(&f("Tanh", u), -1),
        ("Sech", [u]) => powi(&f("Cosh", u), -1),
        ("Csch", [u]) => powi(&f("Sinh", u), -1),
        _ => Expr::apply(h.clone(), a),
    }
}
/// Is e real for every real value of its letters? (Sufficient, not necessary.)
fn surely_real(e: &Expr) -> bool {
    match e.node() {
        Node::Int(_) | Node::Rat(_) => true,
        Node::Sym(y) => !matches!(y.name(), "I" | "Infinity" | "ComplexInfinity" | "Indeterminate" | "True" | "False" | "Null"),
        Node::Fn(_, a) => match (e.head_name(), &a[..]) {
            (Some("Power"), [b, n]) => surely_real(b) && (n.as_i64().is_some() || surely_real(n) && surely_positive(b)),
            (Some("Plus" | "Times" | "Sin" | "Cos" | "Tan" | "Sinh" | "Cosh" | "Tanh" | "ArcTan" | "ArcSinh" | "Abs"), a) => a.iter().all(surely_real),
            _ => false,
        },
        _ => false,
    }
}
fn surely_positive(b: &Expr) -> bool {
    b.is_sym("E") || b.is_sym("Pi") || b.as_rat().is_some_and(|r| !r.is_neg() && !r.is_zero()) || b.args_of("Power").is_some_and(|a| surely_positive(&a[0]) && surely_real(&a[1]))
}
/// log(b^u) = u log b for a positive number b and real u.
pub fn plain_logs(e: &Expr) -> Expr {
    map(e, &|t| {
        let [b, u] = t.args_of("Log")?.first()?.args_of("Power")? else { return None };
        (surely_positive(b) && surely_real(u)).then(|| mul(u, &log(b)))
    })
}
pub fn subst(e: &Expr, from: &Expr, to: &Expr) -> Expr {
    fn go(e: &Expr, from: &Expr, to: &Expr) -> Expr {
        if e == from {
            return to.clone();
        }
        if !e.contains(from) {
            return e.clone();
        }
        match e.node() {
            Node::Fn(h, a) => rebuild(h, a.iter().map(|t| go(t, from, to)).collect()),
            _ => e.clone(),
        }
    }
    go(e, from, to)
}
/// Apply a head to canonical arguments.
pub fn rebuild(h: &Expr, a: Vec<Expr>) -> Expr {
    match (h.as_sym().map_or("", |s| s.name()), &a[..]) {
        ("Plus", _) => plus(a),
        ("Times", _) => times(a),
        ("Power", [b, n]) => pow(b, n),
        ("Log", [u]) => log(u),
        _ => Expr::apply(h.clone(), a),
    }
}
/// Bottom-up rewriting.
pub fn map(e: &Expr, g: &dyn Fn(&Expr) -> Option<Expr>) -> Expr {
    let r = match e.node() {
        Node::Fn(h, a) => rebuild(h, a.iter().map(|t| map(t, g)).collect()),
        _ => e.clone(),
    };
    g(&r).unwrap_or(r)
}
pub fn has(e: &Expr, hs: &[&str]) -> bool {
    e.any(&mut |t| t.head_name().is_some_and(|h| hs.contains(&h)))
}

/// Special functions this crate can return. `quod-check` does not know their derivatives,
/// so `diff` below supplies the defining ones (Abramowitz & Stegun conventions).
pub const SPECIAL: &[&str] = &[
    "Erf", "Erfi", "ExpIntegralEi", "LogIntegral", "SinIntegral", "CosIntegral", "PolyLog", "FresnelS", "FresnelC",
    "EllipticF", "EllipticE", "Gamma", "SinhIntegral", "CoshIntegral", "Hypergeometric2F1",
];
/// Outer derivative of a one-argument function.
fn outer(h: &str, u: &Expr) -> Option<Expr> {
    let sq = powi(u, 2);
    Some(match h {
        "Log" => powi(u, -1),
        "Sin" => f("Cos", u),
        "Cos" => neg(&f("Sin", u)),
        "Tan" => powi(&f("Cos", u), -2),
        "Cot" => neg(&powi(&f("Sin", u), -2)),
        "Sec" => mul(&f("Sec", u), &f("Tan", u)),
        "Csc" => neg(&mul(&f("Csc", u), &f("Cot", u))),
        "Sinh" => f("Cosh", u),
        "Cosh" => f("Sinh", u),
        "Tanh" => powi(&f("Cosh", u), -2),
        "ArcSin" => pow(&sub(&i(1), &sq), &q(-1, 2)),
        "ArcCos" => neg(&pow(&sub(&i(1), &sq), &q(-1, 2))),
        "ArcTan" => powi(&add(&i(1), &sq), -1),
        "ArcCot" => neg(&powi(&add(&i(1), &sq), -1)),
        "ArcSec" => mul(&powi(u, -2), &pow(&sub(&i(1), &powi(u, -2)), &q(-1, 2))),
        "ArcCsc" => neg(&mul(&powi(u, -2), &pow(&sub(&i(1), &powi(u, -2)), &q(-1, 2)))),
        "ArcSinh" => pow(&add(&i(1), &sq), &q(-1, 2)),
        "ArcCosh" => mul(&pow(&sub(u, &i(1)), &q(-1, 2)), &pow(&add(u, &i(1)), &q(-1, 2))),
        "ArcTanh" | "ArcCoth" => powi(&sub(&i(1), &sq), -1),
        "Abs" => mul(u, &powi(&f("Abs", u), -1)),
        "Sign" | "Floor" => i(0),
        "Erf" => times(vec![i(2), pow(&s("Pi"), &q(-1, 2)), exp(&neg(&sq))]),
        "Erfi" => times(vec![i(2), pow(&s("Pi"), &q(-1, 2)), exp(&sq)]),
        "ExpIntegralEi" => div(&exp(u), u),
        "LogIntegral" => powi(&log(u), -1),
        "SinIntegral" => div(&f("Sin", u), u),
        "CosIntegral" => div(&f("Cos", u), u),
        "SinhIntegral" => div(&f("Sinh", u), u),
        "CoshIntegral" => div(&f("Cosh", u), u),
        "FresnelS" => f("Sin", &times(vec![q(1, 2), s("Pi"), sq])),
        "FresnelC" => f("Cos", &times(vec![q(1, 2), s("Pi"), sq])),
        _ => return None,
    })
}
/// d e / d x, or None if a rule is missing.
pub fn diff(e: &Expr, x: &Expr) -> Option<Expr> {
    if e == x {
        return Some(i(1));
    }
    if !e.contains(x) {
        return Some(i(0));
    }
    let a = e.args();
    match (e.head_name()?, a) {
        ("Plus", _) => Some(plus(a.iter().map(|t| diff(t, x)).collect::<Option<Vec<_>>>()?)),
        ("Times", _) => {
            let mut out = vec![];
            for k in 0..a.len() {
                if a[k].contains(x) {
                    let mut v: Vec<Expr> = a.to_vec();
                    v[k] = diff(&a[k], x)?;
                    out.push(times(v));
                }
            }
            Some(plus(out))
        }
        ("Power", [b, n]) => {
            if !n.contains(x) {
                return Some(times(vec![n.clone(), pow(b, &sub(n, &i(1))), diff(b, x)?]));
            }
            let t = if b.contains(x) { times(vec![n.clone(), diff(b, x)?, powi(b, -1)]) } else { i(0) };
            Some(mul(e, &add(&mul(&diff(n, x)?, &log(b)), &t)))
        }
        ("PolyLog", [n, u]) if !n.contains(x) => {
            let m = sub(n, &i(1));
            let l = if m.is_int(1) { neg(&log(&sub(&i(1), u))) } else { Expr::call("PolyLog", vec![m, u.clone()]) };
            Some(times(vec![l, diff(u, x)?, powi(u, -1)]))
        }
        ("Gamma", [n, u]) if !n.contains(x) => Some(times(vec![i(-1), pow(u, &sub(n, &i(1))), exp(&neg(u)), diff(u, x)?])),
        ("EllipticF", [p, m]) if !m.contains(x) => {
            Some(mul(&diff(p, x)?, &pow(&sub(&i(1), &mul(m, &powi(&f("Sin", p), 2))), &q(-1, 2))))
        }
        ("EllipticE", [p, m]) if !m.contains(x) => {
            Some(mul(&diff(p, x)?, &sqrt(&sub(&i(1), &mul(m, &powi(&f("Sin", p), 2))))))
        }
        // z F' = b ((1 - z)^(-a) - F) when c = b + 1
        ("Hypergeometric2F1", [a, b, c, z]) if sub(c, b).is_int(1) && !a.contains(x) && !b.contains(x) => {
            let g = sub(&pow(&sub(&i(1), z), &neg(a)), e);
            Some(times(vec![b.clone(), g, diff(z, x)?, powi(z, -1)]))
        }
        ("RootSum", _) => crate::rational::root_sum_derivative(e, x),
        (h, [u]) => Some(mul(&outer(h, u)?, &diff(u, x)?)),
        _ => None,
    }
}
