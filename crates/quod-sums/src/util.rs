//! Building and lightly tidying expressions. `tidy` is deliberately small: it collects like
//! terms and powers so results read well, and never applies a rule that needs an assumption.
use quod_expr::{cmp, Expr, Node};
use quod_num::{prime, Int, Rat};

pub fn n(k: i64) -> Expr {
    Expr::from(k)
}
pub fn sym(s: &str) -> Expr {
    Expr::sym(s)
}
pub fn call(h: &str, a: &[&Expr]) -> Expr {
    tidy1(Expr::call(h, a.iter().map(|x| (*x).clone()).collect()))
}
pub fn add(a: &Expr, b: &Expr) -> Expr {
    call("Plus", &[a, b])
}
pub fn sub(a: &Expr, b: &Expr) -> Expr {
    add(a, &neg(b))
}
pub fn neg(a: &Expr) -> Expr {
    mul(&n(-1), a)
}
pub fn mul(a: &Expr, b: &Expr) -> Expr {
    call("Times", &[a, b])
}
pub fn div(a: &Expr, b: &Expr) -> Expr {
    mul(a, &pow(b, &n(-1)))
}
pub fn pow(a: &Expr, b: &Expr) -> Expr {
    call("Power", &[a, b])
}
pub fn powi(a: &Expr, k: i64) -> Expr {
    pow(a, &n(k))
}
pub fn sqrt(a: &Expr) -> Expr {
    pow(a, &Expr::frac(1, 2))
}
pub fn exp(a: &Expr) -> Expr {
    pow(&sym("E"), a)
}
pub fn sum(v: Vec<Expr>) -> Expr {
    tidy1(Expr::call("Plus", v))
}
pub fn product(v: Vec<Expr>) -> Expr {
    tidy1(Expr::call("Times", v))
}
pub fn eq(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Equal", vec![a.clone(), b.clone()])
}
/// Multiply out products and small powers of sums, then collect.
pub fn expand(e: &Expr) -> Expr {
    let e = map(e, &expand);
    let mut fs = vec![];
    for f in e.args_of("Times").map_or(vec![e.clone()], |v| v.to_vec()) {
        match f.args_of("Power").and_then(|p| Some((p[0].args_of("Plus")?, p[1].as_i64()?))) {
            Some((_, k @ 2..=8)) => (0..k).for_each(|_| fs.push(f.args()[0].clone())),
            _ => fs.push(f),
        }
    }
    if !fs.iter().any(|f| f.args_of("Plus").is_some()) || fs.len() == 1 {
        return e;
    }
    let mut acc = vec![n(1)];
    for f in fs {
        let ts = f.args_of("Plus").map_or(vec![f.clone()], |v| v.to_vec());
        if acc.len() * ts.len() > 400 {
            return e;
        }
        let s = sum(acc.iter().flat_map(|p| ts.iter().map(|t| mul(p, t))).collect());
        acc = s.args_of("Plus").map_or(vec![s.clone()], |v| v.to_vec());
    }
    sum(acc)
}
fn map(e: &Expr, f: &dyn Fn(&Expr) -> Expr) -> Expr {
    match e.node() {
        Node::Fn(h, a) => tidy1(Expr::apply(h.clone(), a.iter().map(f).collect())),
        _ => e.clone(),
    }
}
/// Replace `x` by `v` and collect.
pub fn subst(e: &Expr, x: &Expr, v: &Expr) -> Expr {
    tidy(&e.subst_raw(x, v))
}
/// Collect like terms and powers everywhere.
pub fn tidy(e: &Expr) -> Expr {
    map(e, &tidy)
}
/// Numeric coefficient and the rest of a term.
pub fn coeff(e: &Expr) -> (Rat, Expr) {
    if let Some(r) = e.as_rat() {
        return (r, n(1));
    }
    if let Some(a) = e.args_of("Times") {
        if let Some(r) = a[0].as_rat() {
            let rest = if a.len() == 2 { a[1].clone() } else { Expr::call("Times", a[1..].to_vec()) };
            return (r, rest);
        }
    }
    (Rat::one(), e.clone())
}
fn scaled(r: Rat, t: &Expr) -> Expr {
    if r.is_zero() {
        return n(0);
    }
    if t.is_int(1) {
        return Expr::rat(r);
    }
    if r.is_one() {
        return t.clone();
    }
    let mut v = vec![Expr::rat(r)];
    match t.args_of("Times") {
        Some(a) => v.extend(a.iter().cloned()),
        None => v.push(t.clone()),
    }
    Expr::call("Times", v)
}
fn tidy1(e: Expr) -> Expr {
    let Node::Fn(h, a) = e.node() else { return e };
    let Some(name) = h.as_sym().map(|s| s.name()) else { return e };
    match (name, &a[..]) {
        ("Plus", _) => {
            let mut c = Rat::zero();
            let mut ts: Vec<(Expr, Rat)> = vec![];
            let flat = a.iter().flat_map(|x| x.args_of("Plus").map_or(std::slice::from_ref(x), |v| v));
            for t in flat {
                let (r, t) = coeff(t);
                if t.is_int(1) {
                    c = c + r;
                } else if let Some(p) = ts.iter_mut().find(|p| p.0 == t) {
                    p.1 = &p.1 + &r;
                } else {
                    ts.push((t, r));
                }
            }
            ts.retain(|t| !t.1.is_zero());
            ts.sort_by(|a, b| cmp(&a.0, &b.0));
            let mut v: Vec<Expr> = if c.is_zero() { vec![] } else { vec![Expr::rat(c)] };
            v.extend(ts.into_iter().map(|(t, r)| scaled(r, &t)));
            match v.len() {
                0 => n(0),
                1 => v.pop().unwrap(),
                _ => Expr::call("Plus", v),
            }
        }
        ("Times", _) => times(a),
        ("Power", [b, x]) => power(b, x),
        ("Sqrt", [x]) => power(x, &Expr::frac(1, 2)),
        ("Exp", [x]) => power(&sym("E"), x),
        ("Subtract", [x, y]) => sub(x, y),
        ("Divide", [x, y]) => div(x, y),
        ("Log", [x]) if x.is_int(1) => n(0),
        ("Log", [x]) if x.is_sym("E") => n(1),
        ("Log", [x]) if x.as_rat().is_some_and(|r| r.num().is_one()) => neg(&Expr::call("Log", vec![Expr::int(x.as_rat().unwrap().den().clone())])),
        ("ArcSin" | "ArcTan", [x]) if inverse_trig(name, x).is_some() => inverse_trig(name, x).unwrap(),
        ("Erfc", [x]) if x.is_int(0) => n(1),
        ("Abs", [x]) if x.as_rat().is_some() => Expr::rat(x.as_rat().unwrap().abs()),
        ("ArcCos", [x]) if x.is_int(0) || inverse_trig("ArcSin", x).is_some() => sub(&mul(&Expr::frac(1, 2), &sym("Pi")), &tidy(&call("ArcSin", &[x]))),
        ("Sin" | "Sinh" | "ArcTan" | "ArcSin" | "Tan" | "Erf" | "Tanh" | "ArcTanh" | "ArcSinh", [x]) if x.is_int(0) => n(0),
        ("Cos" | "Cosh" | "BesselJ0", [x]) if x.is_int(0) => n(1),
        ("Sin", [x]) if odd_arg(x) => neg(&call("Sin", &[&flip(x)])),
        ("Sinh" | "ArcTan" | "ArcSin" | "Erf" | "Erfi" | "Tanh" | "Tan" | "Cot" | "Coth", [x]) if odd_arg(x) => neg(&call(name, &[&flip(x)])),
        ("Sign", [x]) if odd_arg(x) && x.as_rat().is_none() => neg(&call("Sign", &[&flip(x)])),
        ("Cos" | "Cosh" | "Abs", [x]) if odd_arg(x) => call(name, &[&flip(x)]),
        ("Sin" | "Cos", [x]) if coeff(x).1.is_sym("Pi") && (coeff(x).0 * Rat::from(2)).is_int() => {
            let q = (coeff(x).0 * Rat::from(2)).num().div_floor(&Int::from(4)).1.to_i64().unwrap();
            let q = if name == "Sin" { q } else { q + 1 };
            n([0, 1, 0, -1][q.rem_euclid(4) as usize])
        }
        ("Sin" | "Cos", [x]) if coeff(x).1.is_sym("Pi") && [3, 4, 6].iter().any(|d| coeff(x).0.den() == &Int::from(*d)) => {
            // sine at k Pi/12
            let k = (coeff(x).0 * Rat::from(12)).to_i64().unwrap_or(0) + if name == "Cos" { 6 } else { 0 };
            let (k, s) = if k.rem_euclid(24) >= 12 { (k.rem_euclid(12), -1) } else { (k.rem_euclid(12), 1) };
            let root = |r: i64| mul(&Expr::frac(s, 2), &sqrt(&n(r)));
            match k.min(12 - k) {
                2 => Expr::frac(s, 2),
                3 => root(2),
                4 => root(3),
                _ => e,
            }
        }
        ("Factorial", [x]) if x.as_i64().is_some_and(|k| (0..=200).contains(&k)) => {
            Expr::int(Int::factorial(x.as_i64().unwrap() as u64))
        }
        ("Gamma", [x]) if x.as_i64().is_some_and(|k| (1..=200).contains(&k)) => {
            Expr::int(Int::factorial(x.as_i64().unwrap() as u64 - 1))
        }
        ("Gamma", [x]) if x.as_rat().is_some_and(|r| r.den() == &Int::from(2) && r.abs() < Rat::from(60)) => {
            let r = x.as_rat().unwrap();
            let (mut c, mut t) = (Rat::one(), Rat::frac(1, 2));
            while t < r {
                c = &c * &t;
                t = &t + &Rat::one();
            }
            while t > r {
                t = &t - &Rat::one();
                c = &c / &t;
            }
            mul(&Expr::rat(c), &sqrt(&sym("Pi")))
        }
        ("HarmonicNumber", [x, r @ ..]) if r.len() < 2 && x.as_i64().is_some_and(|k| (0..=200).contains(&k)) && r.iter().all(|m| m.as_i64().is_some_and(|m| (1..=20).contains(&m))) => {
            let m = r.first().map_or(1, |m| m.as_i64().unwrap());
            Expr::rat((1..=x.as_i64().unwrap()).fold(Rat::zero(), |s, i| s + Rat::from(i).pow(-m)))
        }
        ("Pochhammer", [_, y]) if y.is_int(0) => n(1),
        ("Binomial", [_, y]) if y.is_int(0) => n(1),
        ("Binomial", [x, y]) if x.as_i64().is_some_and(|k| (0..=400).contains(&k)) && y.as_i64().is_some() => {
            Expr::int(binomial(x.as_i64().unwrap(), y.as_i64().unwrap()))
        }
        ("UnitStep" | "HeavisideTheta", [x]) if x.as_rat().is_some_and(|r| !r.is_zero()) => n(!x.as_rat().unwrap().is_neg() as i64),
        _ => e,
    }
}
/// ArcSin and ArcTan where the angle is a simple multiple of Pi.
fn inverse_trig(name: &str, x: &Expr) -> Option<Expr> {
    let (r, u) = coeff(x);
    let square = &r * &r * match (u.as_rat(), u.args_of("Power")) {
        (Some(_), _) => Rat::one(),
        (_, Some([b, e])) if e.as_rat() == Some(Rat::frac(1, 2)) => b.as_rat()?,
        _ => return None,
    };
    let t = |a: i64, b| Some(mul(&Expr::rat(Rat::frac(if r.is_neg() { -a } else { a }, b)), &sym("Pi")));
    let is = |a, b| square == Rat::frac(a, b);
    if name == "ArcSin" {
        if is(1, 4) { t(1, 6) } else if is(1, 2) { t(1, 4) } else if is(3, 4) { t(1, 3) } else if is(1, 1) { t(1, 2) } else { None }
    } else if is(1, 3) {
        t(1, 6)
    } else if is(1, 1) {
        t(1, 4)
    } else if is(3, 1) {
        t(1, 3)
    } else {
        None
    }
}
/// -x with the sign pushed into a sum, so that flipping always ends.
fn flip(x: &Expr) -> Expr {
    x.args_of("Plus").map_or_else(|| neg(x), |a| sum(a.iter().map(neg).collect()))
}
fn odd_arg(x: &Expr) -> bool {
    match x.args_of("Plus") {
        Some(a) => a.iter().all(|t| coeff(t).0.is_neg()),
        None => coeff(x).0.is_neg(),
    }
}
/// Binomial[a, m] as (-1)^m Pochhammer[-a, m]/m! where a is a parameter or a fraction: right
/// for every a and every whole m >= 0, and its growth in k can be read off.
pub fn falling(e: &Expr, k: &Expr) -> Expr {
    let quod_expr::Node::Fn(h, v) = e.node() else { return e.clone() };
    if let (Some("Binomial"), [a, m]) = (e.head_name(), &v[..]) {
        if !a.contains(k) && m.contains(k) && a.as_i64().is_none() {
            return product(vec![pow(&n(-1), m), call("Pochhammer", &[&neg(a), m]), powi(&call("Factorial", &[m]), -1)]);
        }
    }
    if e.any(&mut |x| x.head_name() == Some("Binomial")) { tidy(&Expr::apply(h.clone(), v.iter().map(|x| falling(x, k)).collect())) } else { e.clone() }
}
pub fn binomial(a: i64, b: i64) -> Int {
    if b < 0 || b > a {
        return Int::ZERO;
    }
    let mut r = Int::ONE;
    for i in 0..b.min(a - b) {
        r = r * Int::from(a - i) / Int::from(i + 1);
    }
    r
}
fn times(a: &[Expr]) -> Expr {
    let mut c = Rat::one();
    let mut fs: Vec<(Expr, Expr)> = vec![];
    let mut todo: Vec<Expr> = a.iter().rev().cloned().collect();
    while let Some(f) = todo.pop() {
        if let Some(v) = f.args_of("Times") {
            todo.extend(v.iter().rev().cloned());
        } else if let Some(r) = f.as_rat() {
            c = c * r;
        } else {
            let (b, x) = f.base_exp();
            if let Some(p) = fs.iter_mut().find(|p| p.0 == b) {
                p.1 = add(&p.1, &x);
            } else {
                fs.push((b, x));
            }
        }
    }
    if c.is_zero() {
        return n(0);
    }
    let mut v: Vec<Expr> = vec![];
    for (b, x) in fs {
        let p = power(&b, &x);
        for q in p.args_of("Times").map_or(vec![p.clone()], |v| v.to_vec()) {
            match q.as_rat() {
                Some(r) => c = c * r,
                None => v.push(q),
            }
        }
    }
    // r * b^x with b an integer whose power divides r: fold 2^n * 2 only when it stays short.
    if v.is_empty() {
        return Expr::rat(c);
    }
    if c.is_zero() {
        return n(0);
    }
    if v.iter().any(|p| v.iter().filter(|q| q.base_exp().0 == p.base_exp().0).count() > 1) && v.len() < 40 {
        v.push(Expr::rat(c));
        return times(&v);
    }
    v.sort_by(cmp);
    let t = if v.len() == 1 { v.pop().unwrap() } else { Expr::call("Times", v) };
    if let (Some(a), false) = (t.args_of("Plus"), c.is_one()) {
        if a.iter().all(|x| (&coeff(x).0 * &c).is_int()) {
            return sum(a.iter().map(|x| scaled(&coeff(x).0 * &c, &coeff(x).1)).collect());
        }
    }
    scaled(c, &t)
}
fn power(b: &Expr, x: &Expr) -> Expr {
    if x.is_int(0) || b.is_int(1) {
        return n(1);
    }
    if x.is_int(1) {
        return b.clone();
    }
    let raw = |b: &Expr, x: &Expr| Expr::call("Power", vec![b.clone(), x.clone()]);
    let rx = x.as_rat();
    if let (Some(r), Some(q)) = (b.as_rat(), &rx) {
        if r.is_zero() {
            return if q.is_neg() { raw(b, x) } else { n(0) };
        }
        if let Some(k) = q.to_i64() {
            return if k.abs() < 20_000 { Expr::rat(r.pow(k)) } else { raw(b, x) };
        }
        if let Some(e) = root(&r, q) {
            return e;
        }
        return raw(b, x);
    }
    if let Some(k) = rx.as_ref().and_then(|r| r.to_i64()) {
        if b.is_sym("I") {
            return [n(1), sym("I"), n(-1), Expr::call("Times", vec![n(-1), sym("I")])][k.rem_euclid(4) as usize].clone();
        }
        if let Some([c, y]) = b.args_of("Power") {
            return power(c, &mul(y, x));
        }
        if let Some(a) = b.args_of("Times") {
            return times(&a.iter().map(|f| power(f, x)).collect::<Vec<_>>());
        }
    }
    if b.is_sym("E") {
        // e^(log u) = u, e^(c log u) = u^c
        if let Some([u]) = x.args_of("Log") {
            return u.clone();
        }
        let (c, t) = coeff(x);
        if let Some([u]) = t.args_of("Log") {
            return power(u, &Expr::rat(c));
        }
    }
    if let (Some([c, y]), Some(q)) = (b.args_of("Power"), &rx) {
        // (c^y)^q = c^(y q) for c > 0 rational and y rational
        if let (Some(c), Some(y)) = (c.as_rat(), y.as_rat()) {
            if !c.is_neg() {
                return power(&Expr::rat(c), &Expr::rat(&y * q));
            }
        }
    }
    raw(b, x)
}
/// r^q for non-integer q with small denominators: pull out perfect powers.
fn root(r: &Rat, q: &Rat) -> Option<Expr> {
    if r.is_neg() {
        if q.den() != &Int::from(2) {
            return None;
        }
        // (-r)^(m/2) = i^m r^(m/2)
        let m = q.num().div_floor(&Int::from(4)).1.to_i64()?;
        return Some(times(&[power(&sym("I"), &n(m)), power(&Expr::rat(r.abs()), &Expr::rat(q.clone()))]));
    }
    if r.num().bits() > 80 || r.den().bits() > 80 {
        return None;
    }
    let mut c = Rat::one();
    let mut left: Vec<(Rat, Int)> = vec![]; // (exponent, base)
    for (part, s) in [(r.num(), 1), (r.den(), -1)] {
        let (fs, ok) = prime::factor(part);
        if !ok {
            return None;
        }
        for (p, k) in fs {
            if p.is_one() {
                continue;
            }
            let e = q * &Rat::from(s * k as i64);
            let w = e.floor();
            c = c * Rat::from(p.clone()).pow(w.to_i64()?);
            let f = &e - &Rat::from(w);
            if !f.is_zero() {
                match left.iter_mut().find(|l| l.0 == f) {
                    Some(l) => l.1 = &l.1 * &p,
                    None => left.push((f, p)),
                }
            }
        }
    }
    let mut v: Vec<Expr> = left.into_iter().map(|(e, b)| Expr::call("Power", vec![Expr::int(b), Expr::rat(e)])).collect();
    v.sort_by(cmp);
    if v.is_empty() {
        return Some(Expr::rat(c));
    }
    let t = if v.len() == 1 { v.pop().unwrap() } else { Expr::call("Times", v) };
    Some(scaled(c, &t))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(s: &str) -> String {
        tidy(&quod_expr::parse(s).unwrap()).to_string()
    }
    #[test]
    fn tidying() {
        for (a, b) in [
            ("a - b + a", "2*a - b"),
            ("x*x^2/x", "x^2"),
            ("Sqrt[8]", "2*Sqrt[2]"),
            ("Sqrt[2]*Sqrt[2]", "2"),
            ("Sqrt[-4]", "2*I"),
            ("Exp[2 Log[x]]", "x^2"),
            ("Gamma[5/2]", "3*Sqrt[Pi]/4"),
            ("Sin[3 Pi/2]", "-1"),
            ("Cos[Pi]", "-1"),
            ("(2 x)^3", "8*x^3"),
            ("Sin[-x]", "-Sin[x]"),
            ("0*x + 3", "3"),
            ("(x-1)(-1)", "1 - x"),
        ] {
            assert_eq!(t(a), b, "{a}");
        }
    }
}
