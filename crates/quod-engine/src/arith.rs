//! Canonical forms for sums, products and powers. Every rewrite here is valid on the
//! principal branch for all complex values, except where a comment says "real".
use crate::funcs;
use crate::numeric;
use quod_expr::{cmp, Expr, Node};
use quod_num::{prime, work, Int, Rat};
use std::collections::HashMap;

pub fn i(n: i64) -> Expr {
    Expr::from(n)
}
pub fn q(a: i64, b: i64) -> Expr {
    Expr::frac(a, b)
}
pub fn s(name: &str) -> Expr {
    Expr::sym(name)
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
    times(vec![a.clone(), power(b, &i(-1))])
}
pub fn neg(a: &Expr) -> Expr {
    times(vec![i(-1), a.clone()])
}
pub fn powi(a: &Expr, n: i64) -> Expr {
    power(a, &i(n))
}
pub fn sqrt(a: &Expr) -> Expr {
    power(a, &q(1, 2))
}
pub fn exp(a: &Expr) -> Expr {
    power(&s("E"), a)
}
pub fn f(name: &str, a: &Expr) -> Expr {
    funcs::apply(name, vec![a.clone()])
}
pub fn log(a: &Expr) -> Expr {
    f("Log", a)
}
pub fn infinity() -> Expr {
    s("Infinity")
}
pub fn is_infinite(e: &Expr) -> bool {
    e.is_sym("Infinity") || e.is_sym("ComplexInfinity") || is_neg_infinity(e)
}
pub fn is_neg_infinity(e: &Expr) -> bool {
    e.args_of("Times").is_some_and(|a| a.len() == 2 && a[0].is_int(-1) && a[1].is_sym("Infinity"))
}

// ---------- numbers ----------
pub fn num_f64(e: &Expr) -> f64 {
    match e.node() {
        Node::Int(n) => n.to_f64(),
        Node::Rat(r) | Node::Dec(r, _) => r.to_f64(),
        Node::Real(x) => *x,
        _ => f64::NAN,
    }
}
/// Round a decimal back to its stated precision so digits do not pile up.
fn dec(r: Rat, d: u32) -> Expr {
    if r.is_zero() {
        return i(0);
    }
    let bits = r.num().bits() as i64 - r.den().bits() as i64;
    let k = d as i64 + 5 - (bits as f64 * 0.30103) as i64;
    let u = Rat::from(10).pow(k);
    Expr::dec(Rat::from((r * &u + Rat::frac(1, 2)).floor()) / u, d)
}
fn num_op(a: &Expr, b: &Expr, fr: fn(&Rat, &Rat) -> Rat, ff: fn(f64, f64) -> f64) -> Expr {
    if let (Some(x), Some(y)) = (a.as_rat(), b.as_rat()) {
        return Expr::rat(fr(&x, &y));
    }
    match (a.node(), b.node()) {
        (Node::Dec(x, m), Node::Dec(y, n)) => dec(fr(x, y), *m.min(n)),
        (Node::Dec(x, m), _) if b.as_rat().is_some() => dec(fr(x, &b.as_rat().unwrap()), *m),
        (_, Node::Dec(y, m)) if a.as_rat().is_some() => dec(fr(&a.as_rat().unwrap(), y), *m),
        _ => Expr::real(ff(num_f64(a), num_f64(b))),
    }
}
pub fn num_add(a: &Expr, b: &Expr) -> Expr {
    num_op(a, b, |x, y| x + y, |x, y| x + y)
}
pub fn num_mul(a: &Expr, b: &Expr) -> Expr {
    if a.is_int(0) || b.is_int(0) {
        return i(0);
    }
    num_op(a, b, |x, y| x * y, |x, y| x * y)
}
/// Many exact numbers put together two by two: one after the other, the last ones would all meet a very long one.
fn together(mut v: Vec<Expr>, start: Expr, op: fn(&Expr, &Expr) -> Expr) -> Expr {
    while v.len() > 1 {
        let mut next = Vec::with_capacity(v.len() / 2 + 1);
        for p in v.chunks(2) {
            let bits = |e: &Expr| e.as_rat().map_or(0, |r| r.num().bits() + r.den().bits()) as u64 / 64;
            // Finding what cancels takes one division for every two bits.
            if !work::spend(4 + p.iter().map(|e| bits(e) * (4 + 32 * bits(e))).sum::<u64>()) {
                return start;
            }
            next.push(if let [a, b] = p { op(a, b) } else { p[0].clone() });
        }
        v = next;
    }
    v.pop().map_or(start.clone(), |n| op(&n, &start))
}
fn is_inexact(e: &Expr) -> bool {
    matches!(e.node(), Node::Real(_))
}

/// Split a term into numeric coefficient and the rest.
pub fn split_coef(t: &Expr) -> (Expr, Expr) {
    if t.is_number() {
        return (t.clone(), i(1));
    }
    if let Some(a) = t.args_of("Times") {
        if a[0].is_number() {
            let rest = if a.len() == 2 { a[1].clone() } else { Expr::call("Times", a[1..].to_vec()) };
            return (a[0].clone(), rest);
        }
    }
    (i(1), t.clone())
}
fn with_coef(c: Expr, rest: Expr) -> Expr {
    if c.is_int(0) {
        return i(0);
    }
    if rest.is_int(1) {
        return c;
    }
    if c.is_int(1) {
        return rest;
    }
    if let Some(a) = rest.args_of("Times") {
        let mut v = vec![c];
        v.extend_from_slice(a);
        return Expr::call("Times", v);
    }
    // -(a + b) distributes, so that x - (x + 1) cancels.
    if c.is_int(-1) {
        if let Some(a) = rest.args_of("Plus") {
            return plus(a.iter().map(neg).collect());
        }
    }
    Expr::call("Times", vec![c, rest])
}
/// (a, b) if e is the exact complex number a + b I with b nonzero.
fn gaussian(e: &Expr) -> Option<(Rat, Rat)> {
    let im = |t: &Expr| -> Option<Rat> {
        if t.is_sym("I") {
            return Some(Rat::one());
        }
        match t.args_of("Times") {
            Some([c, j]) if j.is_sym("I") => c.as_rat(),
            _ => None,
        }
    };
    match e.args_of("Plus") {
        Some([a, b]) => Some((a.as_rat()?, im(b)?)),
        _ => im(e).map(|b| (Rat::zero(), b)),
    }
}
fn gauss_expr(a: Rat, b: Rat) -> Expr {
    plus(vec![Expr::rat(a), times(vec![Expr::rat(b), s("I")])])
}
fn gauss_pow(g: &(Rat, Rat), n: i64) -> (Rat, Rat) {
    let mut r = (Rat::one(), Rat::zero());
    for _ in 0..n.abs() {
        r = gauss_mul(&r, g);
    }
    if n < 0 {
        let d = &r.0 * &r.0 + &r.1 * &r.1;
        r = (&r.0 / &d, -(&r.1 / &d));
    }
    r
}
fn gauss_mul(x: &(Rat, Rat), y: &(Rat, Rat)) -> (Rat, Rat) {
    (&x.0 * &y.0 - &x.1 * &y.1, &x.0 * &y.1 + &x.1 * &y.0)
}
/// Real value of a constant expression, used when machine numbers are involved.
fn const_real(e: &Expr) -> Option<f64> {
    if e.variables().is_empty() { numeric::real(e) } else { None }
}

/// What one part of a sum or product costs, in units of the meter.
const PART: u64 = 15;
pub fn plus(args: Vec<Expr>) -> Expr {
    work::spend(PART * (args.len() as u64 + 1));
    let mut num = i(0);
    let mut terms: Vec<(Expr, Expr)> = vec![];
    let mut idx: HashMap<Expr, usize> = HashMap::new();
    let mut stack: Vec<Expr> = args.into_iter().rev().collect();
    let (mut pinf, mut ninf, mut cinf) = (false, false, false);
    let (mut exact, many) = (vec![], stack.len() > 16);
    while let Some(t) = stack.pop() {
        if let Some(a) = t.args_of("Plus") {
            stack.extend(a.iter().rev().cloned());
        } else if many && t.as_rat().is_some() {
            exact.push(t);
        } else if t.is_number() {
            num = num_add(&num, &t);
        } else if t.is_sym("Indeterminate") {
            return t;
        } else if t.is_sym("Infinity") {
            pinf = true;
        } else if t.is_sym("ComplexInfinity") {
            cinf = true;
        } else if is_neg_infinity(&t) {
            ninf = true;
        } else {
            let (c, r) = split_coef(&t);
            match idx.get(&r) {
                Some(&k) => terms[k].0 = num_add(&terms[k].0, &c),
                None => {
                    idx.insert(r.clone(), terms.len());
                    terms.push((c, r));
                }
            }
        }
    }
    if many {
        num = together(exact, num, num_add);
    }
    if (pinf && ninf) || (cinf && (pinf || ninf)) {
        return s("Indeterminate");
    }
    if cinf {
        return s("ComplexInfinity");
    }
    if pinf {
        return infinity();
    }
    if ninf {
        return Expr::call("Times", vec![i(-1), infinity()]);
    }
    let mut out: Vec<Expr> = vec![];
    for (c, r) in terms {
        if c.is_int(0) {
            continue;
        }
        let t = with_coef(c, r);
        if is_inexact(&num) {
            if let Some(v) = const_real(&t) {
                num = num_add(&num, &Expr::real(v));
                continue;
            }
        }
        out.push(t);
    }
    if out.iter().any(|t| t.args_of("Plus").is_some()) {
        out.push(num);
        return plus(out);
    }
    out.sort_by(cmp);
    if !num.is_int(0) || out.is_empty() {
        out.insert(0, num);
    }
    if out.len() == 1 { out.pop().unwrap() } else { Expr::call("Plus", out) }
}

pub fn times(args: Vec<Expr>) -> Expr {
    work::spend(PART * (args.len() as u64 + 1));
    let mut c = i(1);
    let mut groups: Vec<(Expr, Vec<Expr>)> = vec![];
    let mut idx: HashMap<Expr, usize> = HashMap::new();
    let mut stack: Vec<Expr> = args.into_iter().rev().collect();
    let mut icount = 0i64;
    let mut inf = 0;
    let (mut exact, many) = (vec![], stack.len() > 16);
    while let Some(t) = stack.pop() {
        if let Some(a) = t.args_of("Times") {
            stack.extend(a.iter().rev().cloned());
        } else if many && t.as_rat().is_some() {
            exact.push(t);
        } else if t.is_number() {
            c = num_mul(&c, &t);
        } else if t.is_sym("Indeterminate") {
            return t;
        } else if t.is_sym("Infinity") {
            inf = inf.max(1);
        } else if t.is_sym("ComplexInfinity") {
            inf = 2;
        } else if t.is_sym("I") {
            icount += 1;
        } else {
            let (b, e) = t.base_exp();
            match idx.get(&b) {
                Some(&k) => groups[k].1.push(e),
                None => {
                    idx.insert(b.clone(), groups.len());
                    groups.push((b, vec![e]));
                }
            }
        }
    }
    if many {
        c = together(exact, c, num_mul);
    }
    if inf > 0 {
        if c.is_int(0) {
            return s("Indeterminate");
        }
        if inf == 2 {
            return s("ComplexInfinity");
        }
        let mut sign = num_f64(&c).signum();
        let mut rest = vec![];
        for (b, es) in groups {
            let t = power(&b, &plus(es));
            match const_real(&t) {
                Some(v) if v != 0.0 => sign *= v.signum(),
                _ => rest.push(t),
            }
        }
        rest.push(infinity());
        if sign < 0.0 {
            rest.insert(0, i(-1));
        }
        return if rest.len() == 1 { rest.pop().unwrap() } else { Expr::call("Times", rest) };
    }
    if c.is_int(0) {
        return i(0);
    }
    if icount & 2 != 0 {
        c = num_mul(&c, &i(-1));
    }
    // (1 + I)(2 - I): exact complex factors multiply out
    if groups.iter().any(|(b, es)| es.iter().all(|e| e.as_i64().is_some_and(|n| n.abs() <= 200)) && b.args_of("Plus").is_some() && gaussian(b).is_some()) {
        if let Some(r) = c.as_rat() {
            let mut z = if icount & 1 == 1 { (Rat::zero(), r) } else { (r, Rat::zero()) };
            let mut rest = vec![];
            for (b, es) in groups {
                match gaussian(&b).filter(|_| b.args_of("Plus").is_some()) {
                    Some(g) if es.iter().all(|e| e.as_i64().is_some_and(|n| n.abs() <= 200)) => {
                        let n: i64 = es.iter().map(|e| e.as_i64().unwrap()).sum();
                        z = gauss_mul(&z, &gauss_pow(&g, n));
                    }
                    _ => rest.push(power(&b, &plus(es))),
                }
            }
            let g = gauss_expr(z.0, z.1);
            if rest.is_empty() {
                return g;
            }
            if g.args_of("Plus").is_none() {
                rest.push(g);
                return times(rest);
            }
            rest.push(g);
            rest.sort_by(cmp);
            return Expr::call("Times", rest);
        }
    }
    let mut out: Vec<Expr> = vec![];
    let mut again = false;
    for (b, es) in groups {
        let merged = es.len() > 1;
        let t = if merged { power(&b, &plus(es)) } else if es[0].is_int(1) { b.clone() } else { Expr::call("Power", vec![b.clone(), es[0].clone()]) };
        if t.is_number() || t.args_of("Times").is_some() || t.is_sym("I") || is_infinite(&t) || t.is_sym("Indeterminate") || (merged && t.base_exp().0 != b) {
            again = true;
        }
        out.push(t);
    }
    if icount & 1 == 1 {
        out.push(s("I"));
    }
    // sqrt(2) sqrt(3) = sqrt(6): positive integer radicands with the same exponent merge.
    let mut by_exp: Vec<(Rat, Int, usize)> = vec![];
    let mut k = 0;
    while k < out.len() {
        let (b, e) = out[k].base_exp();
        if let (Some(n), Some(r)) = (b.as_int(), e.as_rat()) {
            if !n.is_neg() && !r.is_int() {
                if let Some(x) = by_exp.iter_mut().find(|x| x.0 == r) {
                    x.1 = &x.1 * n;
                    x.2 += 1;
                } else {
                    by_exp.push((r, n.clone(), 1));
                }
                out.remove(k);
                continue;
            }
        }
        k += 1;
    }
    for (r, n, count) in by_exp {
        let t = if count == 1 { Expr::call("Power", vec![Expr::int(n), Expr::rat(r)]) } else { power(&Expr::int(n), &Expr::rat(r)) };
        again |= t.is_number() || t.args_of("Times").is_some();
        out.push(t);
    }
    if again {
        out.push(c);
        return times(out);
    }
    if is_inexact(&c) {
        let mut rest = vec![];
        for t in out {
            match const_real(&t) {
                Some(v) => c = num_mul(&c, &Expr::real(v)),
                None => rest.push(t),
            }
        }
        out = rest;
    }
    out.sort_by(cmp);
    match out.len() {
        0 => c,
        1 => with_coef(c, out.pop().unwrap()),
        _ => with_coef(c, Expr::call("Times", out)),
    }
}

/// n^(p/q) for positive n: (outside, inside) with n^(p/q) = outside * inside^(1/q)-style radical.
fn int_root(n: &Int, r: &Rat) -> Expr {
    // Whole powers move outside so the remaining exponent lies in (0, 1).
    let whole = r.floor();
    let fr = r - &Rat::from(whole.clone());
    let (p, qd) = (fr.num().clone(), fr.den().to_i64().unwrap_or(0));
    let raw = || Expr::call("Power", vec![Expr::int(n.clone()), Expr::rat(r.clone())]);
    let (Some(p), true, Some(w)) = (p.to_i64(), qd > 0, whole.to_i64()) else { return raw() };
    if n.bits() > 4000 || p > 200 || w.abs() > 10_000 {
        return raw();
    }
    let outside = Rat::from(n.clone()).pow(w);
    let np = n.pow(p as u64);
    let (fs, _) = if n.bits() <= 80 { prime::factor(n) } else { (vec![(n.clone(), 1)], true) };
    let root = np.root(qd as u64);
    if root.pow(qd as u64) == np {
        return Expr::rat(outside * Rat::from(root));
    }
    let (mut out, mut inside) = (Int::ONE, vec![]);
    for (f, k) in &fs {
        let t = *k as i64 * p;
        out = out * f.pow((t / qd) as u64);
        if t % qd != 0 {
            inside.push((f.clone(), t % qd));
        }
    }
    // 4^(1/6) = 2^(1/3): reduce the common exponent.
    let g = inside.iter().fold(qd, |g, (_, k)| Int::from(g).gcd(&Int::from(*k)).to_i64().unwrap());
    let e = inside.iter().map(|(_, k)| k / g).min().unwrap_or(1);
    let all_same = inside.iter().all(|(_, k)| k / g == e);
    let (base, ex) = if all_same {
        (inside.iter().fold(Int::ONE, |a, (f, _)| a * f), Rat::frac(e, qd / g))
    } else {
        (inside.iter().fold(Int::ONE, |a, (f, k)| a * f.pow((k / g) as u64)), Rat::frac(1, qd / g))
    };
    with_coef(Expr::rat(outside * Rat::from(out)), Expr::call("Power", vec![Expr::int(base), Expr::rat(ex)]))
}
fn rat_pow(b: &Rat, r: &Rat) -> Expr {
    if b.is_neg() {
        // (-n)^r = (-1)^r n^r on the principal branch
        let k = r - &Rat::from((r / &Rat::from(2)).floor()) * &Rat::from(2); // in [0, 2)
        let (sign, k) = if k >= Rat::one() { (i(-1), k - Rat::one()) } else { (i(1), k) };
        let unit = if k.is_zero() {
            i(1)
        } else if k == Rat::frac(1, 2) {
            s("I")
        } else {
            Expr::call("Power", vec![i(-1), Expr::rat(k)])
        };
        return times(vec![sign, unit, rat_pow(&b.abs(), r)]);
    }
    if b.is_int() {
        return int_root(b.num(), r);
    }
    times(vec![int_root(b.num(), r), int_root(b.den(), &-r)])
}
pub fn positive_const(e: &Expr) -> bool {
    e.variables().is_empty() && !e.contains(&s("I")) && numeric::sign(e) == Some(1)
}

pub fn power(b: &Expr, e: &Expr) -> Expr {
    let raw = || Expr::call("Power", vec![b.clone(), e.clone()]);
    if e.is_int(1) || b.is_sym("Indeterminate") {
        return b.clone();
    }
    if e.is_int(0) {
        return if b.is_int(0) || is_infinite(b) { s("Indeterminate") } else { i(1) };
    }
    if b.is_int(1) {
        return if is_infinite(e) { s("Indeterminate") } else { i(1) };
    }
    if b.is_int(0) {
        return match numeric::sign_real(e) {
            Some(1) => i(0),
            Some(-1) => s("ComplexInfinity"),
            _ => raw(),
        };
    }
    if is_infinite(b) {
        return match numeric::sign_real(e) {
            Some(-1) => i(0),
            Some(1) if b.is_sym("Infinity") => infinity(),
            Some(1) if is_neg_infinity(b) && e.as_int().is_some() => {
                if e.as_int().unwrap().is_even() { infinity() } else { b.clone() }
            }
            _ => s("ComplexInfinity"),
        };
    }
    if e.is_sym("Infinity") || is_neg_infinity(e) {
        let up = e.is_sym("Infinity");
        return match const_real(b) {
            Some(v) if v > 1.0 => if up { infinity() } else { i(0) },
            Some(v) if v > 0.0 && v < 1.0 => if up { i(0) } else { infinity() },
            _ => raw(),
        };
    }
    // Machine numbers
    if is_inexact(b) || is_inexact(e) {
        if let (Some(x), Some(y)) = (const_real(b), const_real(e)) {
            if x > 0.0 || y == y.trunc() {
                return Expr::real(x.powf(y));
            }
            let (m, t) = ((-x).powf(y), std::f64::consts::PI * y);
            return plus(vec![Expr::real(m * t.cos()), times(vec![Expr::real(m * t.sin()), s("I")])]);
        }
    }
    if let Some(n) = e.as_int() {
        if let Some(r) = b.as_rat() {
            let k = n.to_i64().filter(|k| usize::try_from(k.unsigned_abs()).unwrap_or(usize::MAX).saturating_mul(r.num().bits().max(r.den().bits())) < 20_000_000);
            return k.map_or_else(raw, |k| Expr::rat(r.pow(k)));
        }
        if let (Node::Dec(r, d), Some(k)) = (b.node(), n.to_i64().filter(|k| k.abs() < 10_000)) {
            return dec(r.pow(k), *d);
        }
        if b.is_sym("I") {
            return match n.div_floor(&Int::from(4)).1.to_i64().unwrap() {
                0 => i(1),
                1 => s("I"),
                2 => i(-1),
                _ => neg(&s("I")),
            };
        }
        if let (Some(g), Some(k)) = (gaussian(b), n.to_i64().filter(|k| k.abs() <= 200)) {
            let (x, y) = gauss_pow(&g, k);
            return gauss_expr(x, y);
        }
        if let Some([c, d]) = b.args_of("Power") {
            return power(c, &mul(d, e));
        }
        if let Some(a) = b.args_of("Times") {
            return times(a.iter().map(|t| power(t, e)).collect());
        }
        return raw();
    }
    if b.is_sym("E") {
        return exp_canonical(e);
    }
    if let Some(r) = e.as_rat() {
        if let Some(x) = b.as_rat() {
            let v = rat_pow(&x, &r);
            return v;
        }
        if let Some(a) = b.args_of("Times") {
            // Positive constants split off on every branch.
            let (mut out, mut keep) = (vec![], vec![]);
            for t in a {
                if let Some(x) = t.as_rat() {
                    if x.abs().is_one() {
                        keep.push(t.clone());
                    } else {
                        out.push(Expr::rat(x.abs()));
                        if x.is_neg() {
                            keep.push(i(-1));
                        }
                    }
                } else if t.variables().is_empty() && positive_const(t) {
                    out.push(t.clone());
                } else {
                    keep.push(t.clone());
                }
            }
            if !out.is_empty() {
                let mut v: Vec<Expr> = out.iter().map(|t| power(t, e)).collect();
                v.push(power(&times(keep), e));
                return times(v);
            }
        }
        if let Some([c, d]) = b.args_of("Power") {
            if positive_const(c) && d.variables().is_empty() && !d.contains(&s("I")) {
                return power(c, &mul(d, e));
            }
        }
    }
    raw()
}
fn exp_canonical(e: &Expr) -> Expr {
    let raw = |e: &Expr| Expr::call("Power", vec![s("E"), e.clone()]);
    let terms = e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec());
    let (mut out, mut keep) = (vec![], vec![]);
    for t in terms {
        let fs = t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec());
        // e^(a log u) = u^a by definition of the principal power
        if let Some(k) = fs.iter().position(|x| x.args_of("Log").is_some_and(|a| a.len() == 1)) {
            let u = fs[k].args()[0].clone();
            let rest = times(fs.iter().enumerate().filter(|(j, _)| *j != k).map(|x| x.1.clone()).collect());
            out.push(power(&u, &rest));
            continue;
        }
        if t.contains(&s("I")) && t.contains(&s("Pi")) {
            let c = div(&t, &mul(&s("I"), &s("Pi")));
            if let Some(r) = c.as_rat() {
                let ang = mul(&Expr::rat(r), &s("Pi"));
                let (co, si) = (f("Cos", &ang), f("Sin", &ang));
                if co.head_name() != Some("Cos") && si.head_name() != Some("Sin") {
                    out.push(plus(vec![co, mul(&s("I"), &si)]));
                    continue;
                }
            }
        }
        keep.push(t);
    }
    if out.is_empty() {
        return raw(e);
    }
    let k = plus(keep);
    if !k.is_int(0) {
        out.push(if k.is_int(1) { s("E") } else { raw(&k) });
    }
    times(out)
}

/// Rebuild an expression bottom-up in canonical form, without user definitions.
pub fn canon(e: &Expr) -> Expr {
    match e.node() {
        // What comes out is not used once the limit is reached.
        Node::Fn(..) if !work::spend(4) => e.clone(),
        Node::Fn(h, a) => {
            let v: Vec<Expr> = a.iter().map(canon).collect();
            match h.as_sym() {
                Some(n) => funcs::apply(n.name(), v),
                None => Expr::apply(canon(h), v),
            }
        }
        _ => e.clone(),
    }
}
pub fn subst(e: &Expr, from: &Expr, to: &Expr) -> Expr {
    canon(&e.subst_raw(from, to))
}
