//! Exact values and automatic simplifications of built-in functions.
use crate::arith::*;
use crate::numeric;
use quod_expr::{Expr, Node};
use quod_num::{Int, Rat};

/// Canonical value of `name[args]`; unknown functions are returned unchanged.
pub fn apply(name: &str, a: Vec<Expr>) -> Expr {
    match (name, a.len()) {
        ("Plus", _) => return plus(a),
        ("Times", _) => return times(a),
        ("Power", 2) => return power(&a[0], &a[1]),
        ("Power", 3..) => return power(&a[0], &apply("Power", a[1..].to_vec())),
        ("Subtract", 2) => return sub(&a[0], &a[1]),
        ("Divide", 2) => return div(&a[0], &a[1]),
        ("Minus", 1) => return neg(&a[0]),
        ("Sqrt", 1) => return sqrt(&a[0]),
        ("Exp", 1) => return exp(&a[0]),
        ("Cbrt", 1) => {
            // Real cube root, unlike x^(1/3) on the principal branch
            if numeric::sign_real(&a[0]) == Some(-1) {
                return neg(&power(&neg(&a[0]), &q(1, 3)));
            }
            return power(&a[0], &q(1, 3));
        }
        _ => {}
    }
    let v = match a.len() {
        1 => unary(name, &a[0]),
        2 => binary(name, &a[0], &a[1]),
        _ => None,
    };
    v.or_else(|| nary(name, &a)).unwrap_or_else(|| Expr::call(name, a))
}

/// Coefficient r if e = r Pi.
pub fn pi_multiple(e: &Expr) -> Option<Rat> {
    if e.is_int(0) {
        return Some(Rat::zero());
    }
    if e.is_sym("Pi") {
        return Some(Rat::one());
    }
    match e.args_of("Times") {
        Some([c, p]) if p.is_sym("Pi") => c.as_rat(),
        _ => None,
    }
}
fn sin_pi(r: &Rat) -> Option<Expr> {
    let r = r - &(Rat::from((r / &Rat::from(2)).floor()) * Rat::from(2));
    let (sg, r) = if r >= Rat::one() { (-1, r - Rat::one()) } else { (1, r) };
    let r = if r > Rat::frac(1, 2) { Rat::one() - r } else { r };
    let rt = |n| sqrt(&i(n));
    let v = match (r.num().to_i64()?, r.den().to_i64()?) {
        (0, 1) => i(0),
        (1, 6) => q(1, 2),
        (1, 4) => mul(&q(1, 2), &rt(2)),
        (1, 3) => mul(&q(1, 2), &rt(3)),
        (1, 2) => i(1),
        (1, 12) => mul(&q(1, 4), &sub(&rt(6), &rt(2))),
        (5, 12) => mul(&q(1, 4), &add(&rt(6), &rt(2))),
        (1, 10) => mul(&q(1, 4), &sub(&rt(5), &i(1))),
        (3, 10) => mul(&q(1, 4), &add(&rt(5), &i(1))),
        _ => return None,
    };
    Some(mul(&i(sg), &v))
}
/// Is the leading sign negative, so that an odd or even symmetry should fire?
pub fn looks_negative(e: &Expr) -> bool {
    match e.args_of("Plus") {
        Some(a) => {
            // Judge by the first non-constant term so that exactly one of u, -u qualifies.
            looks_negative(a.iter().find(|t| !t.is_number()).unwrap_or(&a[0]))
        }
        None => {
            let c = split_coef(e).0;
            num_f64(&c) < 0.0
        }
    }
}
const INV: &[(&str, &str)] = &[
    ("Sin", "ArcSin"), ("Cos", "ArcCos"), ("Tan", "ArcTan"), ("Sinh", "ArcSinh"), ("Cosh", "ArcCosh"), ("Tanh", "ArcTanh"),
];
fn unary(h: &str, x: &Expr) -> Option<Expr> {
    if x.is_sym("Indeterminate") {
        return Some(x.clone());
    }
    // Machine numbers evaluate immediately.
    if let Node::Real(v) = &**x {
        if let Some(r) = numeric::unary_f64(h, *v) {
            return Some(r);
        }
    }
    if let Node::Dec(_, d) = &**x {
        if numeric::supported(h) {
            if let Some(r) = numeric::digits(&Expr::call(h, vec![x.clone()]), *d as usize) {
                return Some(r);
            }
        }
    }
    let odd = matches!(h, "Sin" | "Tan" | "Cot" | "Csc" | "ArcSin" | "ArcTan" | "Sinh" | "Tanh" | "ArcSinh" | "ArcTanh" | "Erf");
    let even = matches!(h, "Cos" | "Sec" | "Cosh" | "Abs");
    if (odd || even) && !x.is_number() && !is_infinite(x) && looks_negative(x) {
        let v = f(h, &neg(x));
        return Some(if odd { neg(&v) } else { v });
    }
    if let Some((_, inv)) = INV.iter().find(|(g, _)| *g == h) {
        if let Some([u]) = x.args_of(inv) {
            return Some(u.clone());
        }
    }
    let r = x.as_rat();
    match h {
        "Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc" => {
            if let Some(m) = pi_multiple(x) {
                let sn = sin_pi(&m);
                let cs = sin_pi(&(&m + &Rat::frac(1, 2)));
                return match h {
                    "Sin" => sn,
                    "Cos" => cs,
                    "Tan" => Some(ratio(&sn?, &cs?)),
                    "Cot" => Some(ratio(&cs?, &sn?)),
                    "Sec" => Some(ratio(&i(1), &cs?)),
                    _ => Some(ratio(&i(1), &sn?)),
                };
            }
            // Shift by multiples of pi/2.
            if let Some(a) = x.args_of("Plus") {
                let k = a.iter().position(|t| pi_multiple(t).is_some_and(|m| (m * Rat::from(2)).is_int()))?;
                let n = (pi_multiple(&a[k])? * Rat::from(2)).num().div_floor(&Int::from(4)).1.to_i64()?;
                let u = plus(a.iter().enumerate().filter(|(j, _)| *j != k).map(|t| t.1.clone()).collect());
                let (sn, cs) = (f("Sin", &u), f("Cos", &u));
                return Some(match (h, n) {
                    ("Sin", 0) | ("Cos", 3) => sn,
                    ("Sin", 1) | ("Cos", 0) => cs,
                    ("Sin", 2) | ("Cos", 1) => neg(&sn),
                    ("Sin", _) | ("Cos", _) => neg(&cs),
                    ("Tan", 0 | 2) => f("Tan", &u),
                    ("Tan", _) => neg(&f("Cot", &u)),
                    ("Cot", 0 | 2) => f("Cot", &u),
                    ("Cot", _) => neg(&f("Tan", &u)),
                    ("Sec", _) => div(&i(1), &f("Cos", x)),
                    _ => div(&i(1), &f("Sin", x)),
                });
            }
            match (h, x.head_name()) {
                ("Cos", Some("ArcSin")) | ("Sin", Some("ArcCos")) => Some(sqrt(&sub(&i(1), &powi(&x.args()[0], 2)))),
                ("Tan", Some("ArcSin")) => {
                    let u = &x.args()[0];
                    Some(div(u, &sqrt(&sub(&i(1), &powi(u, 2)))))
                }
                ("Cos", Some("ArcTan")) => Some(power(&add(&i(1), &powi(&x.args()[0], 2)), &q(-1, 2))),
                ("Sin", Some("ArcTan")) => {
                    let u = &x.args()[0];
                    Some(mul(u, &power(&add(&i(1), &powi(u, 2)), &q(-1, 2))))
                }
                _ => None,
            }
        }
        "ArcSin" | "ArcCos" => {
            let table = [
                (i(0), Rat::zero()), (q(1, 2), Rat::frac(1, 6)), (mul(&q(1, 2), &sqrt(&i(2))), Rat::frac(1, 4)),
                (mul(&q(1, 2), &sqrt(&i(3))), Rat::frac(1, 3)), (i(1), Rat::frac(1, 2)),
            ];
            let (neg_x, ax) = if numeric::sign(x) == Some(-1) { (true, neg(x)) } else { (false, x.clone()) };
            let (_, r) = table.iter().find(|(v, _)| *v == ax)?;
            let r = if neg_x { -r } else { r.clone() };
            Some(mul(&Expr::rat(if h == "ArcSin" { r } else { Rat::frac(1, 2) - r }), &s("Pi")))
        }
        "ArcTan" => {
            if x.is_sym("Infinity") || is_neg_infinity(x) {
                return Some(mul(&q(if x.is_sym("Infinity") { 1 } else { -1 }, 2), &s("Pi")));
            }
            let table = [(i(0), i(0)), (i(1), q(1, 4)), (sqrt(&i(3)), q(1, 3)), (mul(&q(1, 3), &sqrt(&i(3))), q(1, 6)),
                (sub(&i(2), &sqrt(&i(3))), q(1, 12)), (add(&i(2), &sqrt(&i(3))), q(5, 12)),
                (sub(&sqrt(&i(2)), &i(1)), q(1, 8)), (add(&sqrt(&i(2)), &i(1)), q(3, 8))];
            let (sg, ax) = if x.is_number() && num_f64(x) < 0.0 { (-1, neg(x)) } else { (1, x.clone()) };
            let (_, r) = table.iter().find(|(v, _)| *v == ax)?;
            Some(times(vec![i(sg), r.clone(), s("Pi")]))
        }
        "Log" => {
            if x.is_int(1) {
                return Some(i(0));
            }
            if x.is_int(0) {
                return Some(neg(&infinity()));
            }
            if x.is_sym("E") {
                return Some(i(1));
            }
            if x.is_sym("Infinity") {
                return Some(infinity());
            }
            if x.is_sym("I") {
                return Some(times(vec![q(1, 2), s("I"), s("Pi")]));
            }
            if let Some([b, e]) = x.args_of("Power") {
                // Exact for constants; for variables it assumes a real exponent, as everywhere in Quod.
                if b.is_sym("E") && !e.contains(&s("I")) {
                    return Some(e.clone());
                }
                if positive_const(b) && e.as_rat().is_some() {
                    return Some(mul(e, &log(b)));
                }
            }
            if let Some(r) = r {
                if r.is_neg() {
                    return Some(add(&log(&Expr::rat(-r)), &mul(&s("I"), &s("Pi"))));
                }
                if r.num().is_one() {
                    return Some(neg(&log(&Expr::int(r.den().clone()))));
                }
                // Perfect powers: log 8 = 3 log 2
                if r.is_int() && r.num().bits() <= 64 {
                    let fs = quod_num::prime::factor(r.num()).0;
                    let g = fs.iter().fold(Int::ZERO, |g, (_, k)| g.gcd(&Int::from(*k)));
                    if g > Int::ONE {
                        return Some(mul(&Expr::int(g.clone()), &log(&Expr::int(r.num().root(g.to_u64()?)))));
                    }
                }
            }
            None
        }
        "Abs" => {
            if let Some(v) = numeric::sign_real(x) {
                return Some(if v < 0 { neg(x) } else { x.clone() });
            }
            if x.is_sym("Infinity") || is_neg_infinity(x) || x.is_sym("ComplexInfinity") {
                return Some(infinity());
            }
            if x.args_of("Abs").is_some() {
                return Some(x.clone());
            }
            if let Some((re, im)) = numeric::complex_parts(x) {
                if !im.is_int(0) {
                    return Some(sqrt(&add(&powi(&re, 2), &powi(&im, 2))));
                }
            }
            let (c, rest) = split_coef(x);
            if !c.is_int(1) && !rest.is_int(1) {
                return Some(mul(&f("Abs", &c), &f("Abs", &rest)));
            }
            if let Some([b, e]) = x.args_of("Power") {
                if e.as_int().is_some_and(|n| n.is_even()) {
                    return Some(x.clone()); // real base
                }
                if b.is_sym("E") {
                    return Some(x.clone()); // real exponent
                }
            }
            None
        }
        "Sign" => numeric::sign_real(x).map(|v| i(v as i64)),
        "Floor" | "Ceiling" | "Round" | "IntegerPart" => {
            let g = |r: &Rat| -> Int {
                match h {
                    "Floor" => r.floor(),
                    "Ceiling" => -(-r).floor(),
                    "IntegerPart" => r.num() / r.den(),
                    _ => {
                        let two = Rat::from(2);
                        let fl = r.floor();
                        let d = (r - &Rat::from(fl.clone())) * two;
                        match d.cmp(&Rat::one()) {
                            std::cmp::Ordering::Less => fl,
                            std::cmp::Ordering::Greater => fl + Int::ONE,
                            _ => if fl.is_even() { fl } else { fl + Int::ONE },
                        }
                    }
                }
            };
            if let Some(r) = r {
                return Some(Expr::int(g(&r)));
            }
            if let Node::Dec(r, _) = &**x {
                return Some(Expr::int(g(r)));
            }
            if x.variables().is_empty() && !x.contains(&s("I")) {
                let b = numeric::ball_const(x, 200)?;
                let one = Int::ONE.shl(b.p);
                let (lo, hi) = (g(&Rat::new(b.lo(), one.clone())), g(&Rat::new(b.hi(), one)));
                if lo == hi {
                    return Some(Expr::int(lo));
                }
            }
            None
        }
        "FractionalPart" => r.map(|r| Expr::rat(&r - &Rat::from(r.num() / r.den()))),
        "Factorial" => {
            if x.is_sym("Infinity") {
                return Some(infinity());
            }
            let r = r?;
            if r.is_int() {
                if r.is_neg() {
                    return Some(s("ComplexInfinity"));
                }
                return r.num().to_u64().filter(|n| *n <= 100_000).map(|n| Expr::int(Int::factorial(n)));
            }
            gamma(&(r + Rat::one()))
        }
        "Gamma" => {
            let r = r?;
            if r.is_int() {
                return Some(if r.num().signum() <= 0 { s("ComplexInfinity") } else { f("Factorial", &Expr::rat(r - Rat::one())) });
            }
            gamma(&r)
        }
        "Sinh" | "Tanh" | "ArcSinh" | "ArcTanh" | "Erf" if x.is_int(0) => Some(i(0)),
        "Tanh" | "Erf" if x.is_sym("Infinity") => Some(i(1)),
        "Tanh" | "Erf" if is_neg_infinity(x) => Some(i(-1)),
        "Cosh" if x.is_int(0) => Some(i(1)),
        "ArcCosh" if x.is_int(1) => Some(i(0)),
        "Sinh" if is_infinite(x) => Some(x.clone()),
        "Cosh" if is_infinite(x) => Some(infinity()),
        "Fibonacci" => {
            let n = x.as_i64().filter(|n| (0..=1_000_000).contains(n))? as u64;
            // Fast doubling
            fn fib(n: u64) -> (Int, Int) {
                if n == 0 {
                    return (Int::ZERO, Int::ONE);
                }
                let (a, b) = fib(n / 2);
                let c = &a * &(&(&b + &b) - &a);
                let d = &a * &a + &b * &b;
                if n % 2 == 0 { (c, d) } else { (d.clone(), c + d) }
            }
            Some(Expr::int(fib(n).0))
        }
        "Re" | "Im" | "Conjugate" | "Arg" => {
            let (re, im) = numeric::complex_parts(x)?;
            Some(match h {
                "Re" => re,
                "Im" => im,
                "Conjugate" => sub(&re, &mul(&s("I"), &im)),
                _ => {
                    let (a, b) = (numeric::sign(&re)?, numeric::sign(&im)?);
                    if a == 0 {
                        mul(&q(b as i64, 2), &s("Pi"))
                    } else {
                        let t = f("ArcTan", &div(&im, &re));
                        if a > 0 { t } else if b >= 0 { add(&t, &s("Pi")) } else { sub(&t, &s("Pi")) }
                    }
                }
            })
        }
        _ => None,
    }
}
fn ratio(a: &Expr, b: &Expr) -> Expr {
    if b.is_int(0) {
        return s("ComplexInfinity");
    }
    // Rationalize so tan(pi/6) prints as sqrt(3)/3.
    crate::simplify::radsimp(&div(a, b))
}
fn gamma(r: &Rat) -> Option<Expr> {
    if *r.den() != Int::from(2) || r.num().bits() > 12 {
        return None;
    }
    // Gamma(1/2) = sqrt(pi), then the recurrence
    let half = Rat::frac(1, 2);
    let (mut c, mut t) = (Rat::one(), r.clone());
    while t > half {
        t = t - Rat::one();
        c = c * &t;
    }
    while t < half {
        c = c / &t;
        t = t + Rat::one();
    }
    Some(mul(&Expr::rat(c), &sqrt(&s("Pi"))))
}
fn binary(h: &str, a: &Expr, b: &Expr) -> Option<Expr> {
    let ints = a.as_int().zip(b.as_int());
    match h {
        "Log" => {
            if let (Some(m), Some(n)) = (a.as_rat(), b.as_rat()) {
                // log_8(4) = 2/3 exactly when both are powers of one number
                let (x, y) = (log(&Expr::rat(m)), log(&Expr::rat(n)));
                return Some(div(&y, &x));
            }
            Some(div(&log(b), &log(a)))
        }
        "Mod" => {
            let (x, y) = (a.as_rat()?, b.as_rat()?);
            if y.is_zero() { return Some(s("Indeterminate")); }
            Some(Expr::rat(&x - &(Rat::from((&x / &y).floor()) * &y)))
        }
        "Quotient" => {
            let (x, y) = (a.as_rat()?, b.as_rat()?);
            if y.is_zero() { return Some(s("ComplexInfinity")); }
            Some(Expr::int((x / y).floor()))
        }
        "Binomial" => {
            if let Some(k) = b.as_i64().filter(|k| *k <= 5000) {
                if k < 0 {
                    return Some(i(0));
                }
                if let Some(n) = a.as_int() {
                    let mut r = Int::ONE;
                    for j in 0..k {
                        r = &r * &(n - &Int::from(j)) / Int::from(j + 1);
                    }
                    return Some(Expr::int(r));
                }
                if k <= 1 {
                    return Some(if k == 0 { i(1) } else { a.clone() });
                }
            }
            None
        }
        "ArcTan" => {
            let (x, y) = (numeric::sign(a)?, numeric::sign(b)?);
            Some(match (x, y) {
                (0, 0) => s("Indeterminate"),
                (0, _) => mul(&q(y as i64, 2), &s("Pi")),
                (1, _) => f("ArcTan", &div(b, a)),
                (_, 0..) => add(&f("ArcTan", &div(b, a)), &s("Pi")),
                _ => sub(&f("ArcTan", &div(b, a)), &s("Pi")),
            })
        }
        "PowerMod" => None,
        "Divisible" => ints.filter(|(_, n)| !n.is_zero()).map(|(m, n)| Expr::bool(m.divrem(n).1.is_zero())),
        _ => None,
    }
}
fn nary(h: &str, a: &[Expr]) -> Option<Expr> {
    match h {
        "GCD" | "LCM" => {
            let mut v = a.iter().map(|x| x.as_int());
            let first = v.next()??.abs();
            v.try_fold(first, |g, x| Some(if h == "GCD" { g.gcd(x?) } else { g.lcm(x?) })).map(Expr::int)
        }
        "Max" | "Min" => {
            let items: Vec<Expr> = a.iter().flat_map(|x| x.args_of("List").map_or(vec![x.clone()], |v| v.to_vec())).collect();
            let mut best = items.first()?.clone();
            for x in &items[1..] {
                let d = if x == &best { 0 } else if is_infinite(x) || is_infinite(&best) {
                    let k = |e: &Expr| if e.is_sym("Infinity") { 1 } else if is_neg_infinity(e) { -1 } else { 0 };
                    k(x) - k(&best)
                } else {
                    numeric::sign_real(&sub(x, &best))?
                };
                if (h == "Max") == (d > 0) && d != 0 {
                    best = x.clone();
                }
            }
            Some(best)
        }
        "PowerMod" if a.len() == 3 => {
            let (b, e, m) = (a[0].as_int()?, a[1].as_int()?, a[2].as_int()?);
            if m.signum() <= 0 { return None; }
            if e.is_neg() {
                let (g, x, _) = b.xgcd(m);
                return if g.is_one() { Some(Expr::int(x.modpow(&-e, m))) } else { None };
            }
            Some(Expr::int(b.modpow(e, m)))
        }
        _ => None,
    }
}
