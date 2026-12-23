//! Small builders that produce tidy expressions (numbers folded, sums and products flat,
//! square factors pulled out of surds) without needing the engine's simplifier.
use quod_expr::Expr;
use quod_num::{Int, Rat};

pub fn num(r: Rat) -> Expr {
    Expr::rat(r)
}
pub fn int(n: i64) -> Expr {
    Expr::from(n)
}
pub fn sym(s: &str) -> Expr {
    Expr::sym(s)
}
pub fn call(h: &str, a: Vec<Expr>) -> Expr {
    Expr::call(h, a)
}
pub fn add(v: Vec<Expr>) -> Expr {
    let mut c = Rat::zero();
    let mut out = vec![];
    for t in v {
        if let Some(a) = t.args_of("Plus") {
            for u in a {
                match u.as_rat() {
                    Some(r) => c = &c + &r,
                    None => out.push(u.clone()),
                }
            }
        } else {
            match t.as_rat() {
                Some(r) => c = &c + &r,
                None => out.push(t),
            }
        }
    }
    if !c.is_zero() {
        out.insert(0, num(c));
    }
    match out.len() {
        0 => int(0),
        1 => out.pop().unwrap(),
        _ => call("Plus", out),
    }
}
pub fn mul(v: Vec<Expr>) -> Expr {
    let mut c = Rat::one();
    let mut out = vec![];
    for t in v {
        let parts = t.args_of("Times").map_or(vec![t.clone()], |a| a.to_vec());
        for u in parts {
            match u.as_rat() {
                Some(r) => c = &c * &r,
                None => out.push(u),
            }
        }
    }
    if c.is_zero() {
        return int(0);
    }
    if out.is_empty() {
        return num(c);
    }
    if c.is_one() && out.len() == 1 {
        return out.pop().unwrap();
    }
    if out.len() == 1 && (-&c).is_one() {
        if let Some(a) = out[0].args_of("Plus") {
            return add(a.iter().map(neg).collect());
        }
    }
    if !c.is_one() {
        out.insert(0, num(c));
    }
    call("Times", out)
}
pub fn neg(e: &Expr) -> Expr {
    match e.args_of("Plus") {
        Some(a) => add(a.iter().map(neg).collect()),
        None => mul(vec![int(-1), e.clone()]),
    }
}
pub fn sub(a: &Expr, b: &Expr) -> Expr {
    add(vec![a.clone(), neg(b)])
}
pub fn pow(b: &Expr, e: Expr) -> Expr {
    if e.is_int(1) {
        return b.clone();
    }
    if e.is_int(0) {
        return int(1);
    }
    if let (Some(x), Some(k)) = (b.as_rat(), e.as_i64()) {
        if !(x.is_zero() && k < 0) {
            return num(x.pow(k));
        }
    }
    call("Power", vec![b.clone(), e])
}
pub fn div(a: &Expr, b: &Expr) -> Expr {
    match b.as_rat() {
        Some(r) if !r.is_zero() => mul(vec![num(r.recip()), a.clone()]),
        _ => mul(vec![a.clone(), pow(b, int(-1))]),
    }
}
/// Largest s with s^k dividing n (trial division to 10^4, then an exact k-th power test).
pub fn kth_part(n: &Int, k: u32) -> (Int, Int) {
    let mut n = n.abs();
    let (mut out, mut rest) = (Int::ONE, Int::ONE);
    let mut p = 2i64;
    while p < 10_000 && !n.is_one() {
        let pi = Int::from(p);
        let mut e = 0;
        while n.divrem(&pi).1.is_zero() {
            n = &n / &pi;
            e += 1;
        }
        out = &out * &pi.pow((e / k) as u64);
        rest = &rest * &pi.pow((e % k) as u64);
        p += if p == 2 { 1 } else { 2 };
    }
    let r = n.root(k as u64);
    if r.pow(k as u64) == n {
        out = &out * &r;
    } else {
        rest = &rest * &n;
    }
    (out, rest)
}
/// The real k-th root of a rational, as c * m^(1/k) with m a k-th-power-free integer.
pub fn root_rat(r: &Rat, k: u32) -> Expr {
    if r.is_zero() || k == 1 {
        return num(r.clone());
    }
    let neg = r.is_neg();
    // r = n/d = n d^(k-1) / d^k
    let d = r.den();
    let m = r.num().abs() * d.pow(k as u64 - 1);
    let (o, rest) = kth_part(&m, k);
    let c = Rat::new(o, d.clone());
    let c = if neg { -c } else { c };
    if rest.is_one() {
        return num(c);
    }
    mul(vec![num(c), pow(&Expr::from(rest), num(Rat::frac(1, k as i64)))])
}
pub fn sqrt_rat(r: &Rat) -> Expr {
    root_rat(r, 2)
}
pub fn sqrt(e: &Expr) -> Expr {
    match e.as_rat() {
        Some(r) if !r.is_neg() => sqrt_rat(&r),
        _ => pow(e, num(Rat::frac(1, 2))),
    }
}
/// Polynomial with rational coefficients (lowest degree first) in the expression x.
pub fn poly(cs: &[Rat], x: &Expr) -> Expr {
    let mut t = vec![];
    for (i, c) in cs.iter().enumerate().rev() {
        if !c.is_zero() {
            t.push(mul(vec![num(c.clone()), pow(x, int(i as i64))]));
        }
    }
    add(t)
}
/// Read a chain such as 0 < x <= y < z, which arrives as (0 < x && x <= y) < z, as the
/// comparisons it stands for: a statement has no size, so nothing else can be meant.
pub fn unchain(e: &Expr) -> Expr {
    if e.is_atom() {
        return e.clone();
    }
    let a: Vec<Expr> = e.args().iter().map(unchain).collect();
    let order = |e: &Expr| matches!(e.head_name(), Some("Less" | "LessEqual" | "Greater" | "GreaterEqual"));
    if let (true, Some(v)) = (order(e) && a.len() > 1, a.first().and_then(|f| f.args_of("And"))) {
        if let Some(mid) = v.last().filter(|l| order(l)).and_then(|l| l.args().last()) {
            let mut parts = v.to_vec();
            let rest: Vec<Expr> = std::iter::once(mid.clone()).chain(a[1..].iter().cloned()).collect();
            parts.push(Expr::call(e.head_name().unwrap(), rest));
            return Expr::call("And", parts);
        }
    }
    match e.head_name() {
        Some(h) => Expr::call(h, a),
        None => e.clone(),
    }
}
pub fn and(v: Vec<Expr>) -> Expr {
    let mut out = vec![];
    for e in v {
        if e.is_sym("True") {
            continue;
        }
        if e.is_sym("False") {
            return Expr::bool(false);
        }
        match e.args_of("And") {
            Some(a) => out.extend(a.iter().cloned()),
            None => {
                if !out.contains(&e) {
                    out.push(e)
                }
            }
        }
    }
    match out.len() {
        0 => Expr::bool(true),
        1 => out.pop().unwrap(),
        _ => call("And", out),
    }
}
pub fn or(v: Vec<Expr>) -> Expr {
    let mut out = vec![];
    for e in v {
        if e.is_sym("False") {
            continue;
        }
        if e.is_sym("True") {
            return Expr::bool(true);
        }
        match e.args_of("Or") {
            Some(a) => out.extend(a.iter().cloned()),
            None => {
                if !out.contains(&e) {
                    out.push(e)
                }
            }
        }
    }
    match out.len() {
        0 => Expr::bool(false),
        1 => out.pop().unwrap(),
        _ => call("Or", out),
    }
}
