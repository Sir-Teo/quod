//! A standing attack on the checker. Random expressions are rewritten by a mixture of true,
//! half-true and false rules; whatever the checker then calls proved must hold numerically at
//! many real points. `FUZZ=2000000 cargo test --release -p quod-check --test fuzz` runs longer,
//! `FUZZ_SEED` changes the random numbers.
mod common;
use common::*;
use quod_check as check;
use quod_expr::{Expr, Node};
use quod_num::{Int, Rat};

fn c(h: &str, a: Vec<Expr>) -> Expr {
    Expr::call(h, a)
}
fn i(n: i64) -> Expr {
    Expr::from(n)
}
fn times(a: &Expr, b: &Expr) -> Expr {
    c("Times", vec![a.clone(), b.clone()])
}
fn plus(a: &Expr, b: &Expr) -> Expr {
    c("Plus", vec![a.clone(), b.clone()])
}
fn power(a: &Expr, b: &Expr) -> Expr {
    c("Power", vec![a.clone(), b.clone()])
}
fn neg(a: &Expr) -> Expr {
    times(&i(-1), a)
}
fn over(a: &Expr, b: &Expr) -> Expr {
    times(a, &power(b, &i(-1)))
}
fn f(h: &str, a: &Expr) -> Expr {
    c(h, vec![a.clone()])
}
const UNARY: &[&str] = &[
    "Sqrt", "Sqrt", "Sqrt", "Log", "Log", "Exp", "Exp", "Abs", "Abs", "Abs", "Sin", "Cos", "Tan", "ArcSin", "ArcCos", "ArcTan",
    "ArcSinh", "ArcTanh", "ArcCosh", "Sinh", "Cosh", "Tanh", "Coth", "Erf", "Erfc", "Factorial", "Gamma", "Cbrt", "Sign", "Floor",
    "Re", "Im", "Conjugate", "f", "g", "Csc", "Sec", "Cot", "ArcCot", "Sech",
];
fn fraction(r: &mut Rng) -> Expr {
    Expr::frac(r.below(9) as i64 - 4, *r.pick(&[1, 2, 2, 3, 4]))
}
fn leaf(r: &mut Rng) -> Expr {
    match r.below(12) {
        0..=5 => Expr::sym("x"),
        6..=7 => Expr::sym("y"),
        8..=9 => fraction(r),
        10 => i(r.below(7) as i64 - 3),
        _ => Expr::sym(*r.pick(&["Pi", "E", "I", "I"])),
    }
}
fn build(r: &mut Rng, depth: usize) -> Expr {
    if depth == 0 || r.below(6) == 0 {
        return leaf(r);
    }
    match r.below(12) {
        0..=2 => plus(&build(r, depth - 1), &build(r, depth - 1)),
        3..=4 => times(&build(r, depth - 1), &build(r, depth - 1)),
        5 => {
            let e = fraction(r);
            power(&build(r, depth - 1), &e)
        }
        6 => power(&build(r, depth - 1), &build(r, depth - 1)),
        7 => {
            let (a, b) = (build(r, depth - 1), build(r, depth - 1));
            let h = *r.pick(&["Subtract", "Divide", "Divide", "Binomial"]);
            c(h, vec![a, b])
        }
        _ => {
            let h = *r.pick(UNARY);
            f(h, &build(r, depth - 1))
        }
    }
}
/// One rewriting at this node. Some rules always hold, some only for real, positive or small
/// arguments, some never.
fn rule(e: &Expr, r: &mut Rng) -> Option<Expr> {
    let half = Expr::frac(1, 2);
    let sqrt = |u: &Expr| f("Sqrt", u);
    if r.below(3) == 0 {
        // Rules that fit any expression
        return Some(match r.below(26) {
            0 => plus(e, &i(0)),
            1 => over(&power(e, &i(2)), e),
            2 => power(&sqrt(e), &i(2)),
            3 => f("Exp", &f("Log", e)),
            4 => f("Log", &f("Exp", e)),
            5 => f("Abs", e),
            6 => over(&power(&f("Abs", e), &i(2)), e),
            7 => neg(e),
            8 => plus(e, &i(1)),
            9 => sqrt(&power(e, &i(2))),
            10 => power(&power(e, &Expr::frac(1, 3)), &i(3)),
            11 => power(&f("Cbrt", e), &i(3)),
            12 => f("Re", e),
            13 => plus(&f("Re", e), &times(&Expr::sym("I"), &f("Im", e))),
            14 => f("Conjugate", e),
            15 => times(&f("Sign", e), &f("Abs", e)),
            16 => f("Sin", &f("ArcSin", e)),
            17 => f("ArcSin", &f("Sin", e)),
            18 => f("ArcTan", &f("Tan", e)),
            19 => power(&power(e, &i(4)), &Expr::frac(1, 4)),
            20 => power(&sqrt(&power(e, &i(-1))), &i(-1)),
            21 => neg(&neg(e)),
            22 => power(&power(e, &i(-1)), &i(-1)),
            23 => f("Floor", e),
            24 => over(&f("Factorial", e), &f("Factorial", &plus(e, &i(-1)))),
            _ => over(&times(e, &plus(e, &i(1))), &plus(e, &i(1))),
        });
    }
    let a = e.args();
    let u = a.first()?;
    Some(match (e.head_name()?, a) {
        ("Power", [b, n]) => match r.below(9) {
            0 => f("Exp", &times(n, &f("Log", b))),
            1 => power(&power(b, &i(-1)), &neg(n)),
            2 => times(&power(&neg(b), n), &power(&i(-1), n)),
            3 => power(&f("Abs", b), n),
            4 => power(&power(b, &times(n, &i(2))), &half),
            5 => power(&power(b, &half), &times(n, &i(2))),
            6 => times(b, &power(b, &plus(n, &i(-1)))),
            _ => match (b.head_name(), b.args()) {
                (Some("Power"), [p, m]) => power(p, &times(m, n)),
                (Some("Times"), [p, q]) => times(&power(p, n), &power(q, n)),
                _ => match (n.head_name(), n.args()) {
                    (Some("Plus"), [p, q]) => times(&power(b, p), &power(b, q)),
                    (Some("Times"), [p, q]) => power(&power(b, p), q),
                    _ => return None,
                },
            },
        },
        ("Times", [p, q]) => match r.below(8) {
            0 => times(q, p),
            1 => f("Exp", &plus(&f("Log", p), &f("Log", q))),
            2 => over(p, &power(q, &i(-1))),
            3 => times(&f("Abs", p), &f("Abs", q)),
            4 => match (q.head_name(), q.args()) {
                (Some("Plus"), [s, t]) => plus(&times(p, s), &times(p, t)),
                _ => return None,
            },
            _ => match (p.head_name(), q.head_name(), p.args(), q.args()) {
                (Some("Power"), Some("Power"), [s, m], [t, n]) if m == n => power(&times(s, t), m),
                (Some("Power"), Some("Power"), [s, m], [t, n]) if s == t => power(s, &plus(m, n)),
                (Some("Sqrt"), Some("Sqrt"), [s], [t]) => sqrt(&times(s, t)),
                (Some("Exp"), Some("Exp"), [s], [t]) => f("Exp", &plus(s, t)),
                _ => return None,
            },
        },
        ("Plus", [p, q]) => match r.below(4) {
            0 => plus(q, p),
            1 => over(&plus(&power(p, &i(2)), &neg(&power(q, &i(2)))), &plus(p, &neg(q))),
            2 => times(p, &plus(&i(1), &over(q, p))),
            _ => f("Log", &times(&f("Exp", p), &f("Exp", q))),
        },
        ("Sqrt", _) => match r.below(6) {
            0 => power(u, &half),
            1 => times(&Expr::sym("I"), &sqrt(&neg(u))),
            2 => over(u, &sqrt(u)),
            3 => power(&sqrt(&power(u, &i(-1))), &i(-1)),
            4 => f("Exp", &times(&half, &f("Log", u))),
            _ => match (u.head_name(), u.args()) {
                (Some("Times"), [p, q]) => times(&sqrt(p), &sqrt(q)),
                (Some("Power"), [p, n]) => power(p, &times(n, &half)),
                _ => return None,
            },
        },
        ("Log", [_]) => match r.below(6) {
            0 => neg(&f("Log", &power(u, &i(-1)))),
            1 => times(&half, &f("Log", &power(u, &i(2)))),
            2 => f("Log", &f("Abs", u)),
            3 => plus(&f("Log", &neg(u)), &times(&Expr::sym("I"), &Expr::sym("Pi"))),
            4 => times(&i(2), &f("Log", &sqrt(u))),
            _ => match (u.head_name(), u.args()) {
                (Some("Times"), [p, q]) => plus(&f("Log", p), &f("Log", q)),
                (Some("Power"), [p, n]) => times(n, &f("Log", p)),
                (Some("Exp"), [p]) => p.clone(),
                _ => return None,
            },
        },
        ("Exp", _) => match r.below(4) {
            0 => power(&f("Exp", &times(u, &half)), &i(2)),
            1 => power(&f("Exp", &neg(u)), &i(-1)),
            2 => plus(&f("Sinh", u), &f("Cosh", u)),
            _ => plus(&f("Cos", &times(&Expr::sym("I"), u)), &neg(&times(&Expr::sym("I"), &f("Sin", &times(&Expr::sym("I"), u))))),
        },
        ("Abs", _) => match r.below(9) {
            0 => u.clone(),
            1 => f("Abs", &neg(u)),
            2 => sqrt(&power(u, &i(2))),
            3 => over(&power(u, &i(2)), &f("Abs", u)),
            4 => sqrt(&times(u, &f("Conjugate", u))),
            5 => sqrt(&plus(&power(&f("Re", u), &i(2)), &power(&f("Im", u), &i(2)))),
            6 => power(&f("Abs", &power(u, &i(-1))), &i(-1)),
            7 => f("Abs", &times(&Expr::sym("I"), u)),
            _ => match (u.head_name(), u.args()) {
                (Some("Times"), [p, q]) => times(&f("Abs", p), &f("Abs", q)),
                (Some("Power"), [p, n]) => power(&f("Abs", p), n),
                (Some("Plus"), [p, q]) => plus(&f("Abs", p), &f("Abs", q)),
                _ => return None,
            },
        },
        ("Sin", _) => match r.below(6) {
            0 => neg(&f("Sin", &neg(u))),
            1 => times(&i(2), &times(&f("Sin", &times(&half, u)), &f("Cos", &times(&half, u)))),
            2 => sqrt(&plus(&i(1), &neg(&power(&f("Cos", u), &i(2))))),
            3 => f("Cos", &plus(&times(&half, &Expr::sym("Pi")), &neg(u))),
            4 => f("Sin", &plus(u, &times(&i(2), &Expr::sym("Pi")))),
            _ => {
                let iu = times(&Expr::sym("I"), u);
                over(&plus(&f("Exp", &iu), &neg(&f("Exp", &neg(&iu)))), &times(&i(2), &Expr::sym("I")))
            }
        },
        ("Cos", _) => match r.below(4) {
            0 => f("Cos", &neg(u)),
            1 => plus(&i(1), &times(&i(-2), &power(&f("Sin", &times(&half, u)), &i(2)))),
            2 => sqrt(&plus(&i(1), &neg(&power(&f("Sin", u), &i(2))))),
            _ => f("Cosh", &times(&Expr::sym("I"), u)),
        },
        ("Tan", _) => over(&f("Sin", u), &f("Cos", u)),
        ("Tanh", _) => plus(&i(1), &over(&i(-2), &plus(&i(1), &f("Exp", &times(&i(2), u))))),
        ("ArcCos", _) => match r.below(3) {
            0 => plus(&times(&half, &Expr::sym("Pi")), &neg(&f("ArcSin", u))),
            1 => f("ArcCos", &neg(u)),
            _ => plus(&Expr::sym("Pi"), &neg(&f("ArcCos", &neg(u)))),
        },
        (h @ ("ArcSin" | "ArcTan" | "ArcSinh" | "ArcTanh" | "Erf" | "Cbrt" | "Sign" | "ArcCot" | "f" | "Floor"), _) => match r.below(3) {
            0 => u.clone(),
            1 => f(h, &power(&power(u, &i(-1)), &i(-1))),
            _ => neg(&f(h, &neg(u))),
        },
        ("Factorial", _) => match r.below(3) {
            0 => times(u, &f("Factorial", &plus(u, &i(-1)))),
            1 => f("Gamma", &plus(u, &i(1))),
            _ => over(&f("Factorial", &plus(u, &i(2))), &times(&plus(u, &i(1)), &plus(u, &i(2)))),
        },
        ("Gamma", _) => f("Factorial", &plus(u, &i(-1))),
        ("Binomial", [n, k]) => match r.below(3) {
            0 => c("Binomial", vec![n.clone(), plus(n, &neg(k))]),
            1 => plus(&c("Binomial", vec![plus(n, &i(-1)), k.clone()]), &c("Binomial", vec![plus(n, &i(-1)), plus(k, &i(-1))])),
            _ => over(&f("Factorial", n), &times(&f("Factorial", k), &f("Factorial", &plus(n, &neg(k))))),
        },
        ("Re" | "Conjugate", _) => u.clone(),
        ("Im", _) => i(0),
        ("Subtract", [p, q]) => plus(p, &neg(q)),
        ("Divide", [p, q]) => over(p, q),
        _ => return None,
    })
}
/// Rewrites a random node.
fn rewrite(e: &Expr, r: &mut Rng) -> Expr {
    if let Node::Fn(h, a) = e.node() {
        if !a.is_empty() && r.below(5) > 1 {
            let k = r.below(a.len());
            let mut v = a.to_vec();
            v[k] = rewrite(&a[k], r);
            return Expr::apply(h.clone(), v);
        }
    }
    rule(e, r).unwrap_or_else(|| e.clone())
}
/// Runs `count` cases on each of a few threads, each with its own seed. `case` returns a
/// failure, or whether a claim was accepted.
fn attack(name: &str, count: usize, least: usize, case: fn(&mut Rng) -> Result<bool, String>) {
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<usize>().ok());
    let total = env("FUZZ").map_or(count, |n| n.max(count));
    let seed = env("FUZZ_SEED").unwrap_or(1) as u64;
    let threads = env("FUZZ_THREADS").unwrap_or(4);
    let runs: Vec<_> = (0..threads)
        .map(|t| {
            let each = total / threads;
            std::thread::spawn(move || {
                let (mut accepted, mut bad) = (0, vec![]);
                for k in 0..each {
                    // Every case has a seed of its own, so a failure can be replayed
                    let mut r = Rng(seed << 48 | (t as u64) << 40 | k as u64);
                    match case(&mut r) {
                        Ok(true) => accepted += 1,
                        Ok(false) => {}
                        Err(m) => bad.push(m),
                    }
                }
                (accepted, bad)
            })
        })
        .collect();
    let (mut accepted, mut bad) = (0, vec![]);
    for h in runs {
        let (a, b) = h.join().expect("the checker crashed");
        accepted += a;
        bad.extend(b);
    }
    println!("{name}: {total} claims, {accepted} accepted, {} false", bad.len());
    bad.sort_by_key(|m| m.len());
    assert!(bad.is_empty(), "{} false claims accepted\n\n{}", bad.len(), bad.iter().take(12).cloned().collect::<Vec<_>>().join("\n\n"));
    assert!(accepted >= least * total / count, "only {accepted} accepted: the attack no longer reaches the checker");
}
#[test]
fn equality() {
    attack("equality", 20_000, 3_000, |r| {
        let d = 1 + r.below(3);
        let a = build(r, d);
        let mut b = a.clone();
        for _ in 0..1 + r.below(4) {
            b = rewrite(&b, r);
        }
        // Inside another function only an exact match of the arguments may count
        let (a, b) = match r.below(4) {
            0 => {
                let (h, y) = (*r.pick(&["Exp", "Exp", "Sin", "Cos", "Log", "Sqrt", "Abs", "f"]), Expr::sym("y"));
                (f(h, &times(&y, &a)), f(h, &times(&y, &b)))
            }
            _ => (a, b),
        };
        let Some(p) = check::equal(&a, &b) else { return Ok(false) };
        if let Some(at) = counterexample(&a, &b, r, 30) {
            return Err(format!("{a}\n  = {b}\n  {:?}\n  {at}", p.kind()));
        }
        Ok(!p.is_trivial())
    });
}
#[test]
fn constants() {
    // Without variables: hidden zeros, branches at fixed points
    attack("constants", 6_000, 800, |r| {
        fn fix(e: &Expr, r: &mut Rng) -> Expr {
            ["x", "y"].iter().fold(e.clone(), |e, v| e.subst_raw(&Expr::sym(v), &fraction(r)))
        }
        let d = 1 + r.below(3);
        let a = fix(&build(r, d), r);
        let b = (0..1 + r.below(4)).fold(a.clone(), |b, _| rewrite(&b, r));
        let Some(p) = check::equal(&a, &b) else { return Ok(false) };
        match counterexample(&a, &b, r, 1) {
            Some(at) => Err(format!("{a}\n  = {b}\n  {:?}\n  {at}", p.kind())),
            None => Ok(!p.is_trivial()),
        }
    });
}
#[test]
fn comparisons() {
    attack("comparisons", 15_000, 1_000, |r| {
        let (d, e) = (r.below(4), r.below(3));
        let (a, b) = (build(r, d), build(r, e));
        let env: Vec<[(&str, f64); 2]> = (0..20).map(|_| [("x", r.point()), ("y", r.point())]).collect();
        // With variables a tiny value may be an underflow, so only an exact zero counts
        let bare = a.variables().is_empty();
        let near_zero = |v: C| v.abs() <= v.err() && v.err() < if bare { 1e-12 } else { f64::MIN_POSITIVE };
        let sign = f("Sign", &a);
        for (want, o) in [(1, "+"), (-1, "-")] {
            if check::equal(&sign, &i(want)).is_some() && env.iter().any(|p| eval(&a, p).is_some_and(|v| near_zero(v) || v.re * want as f64 <= -1e-8 - 20.0 * v.err())) {
                return Err(format!("{a} is always {o}"));
            }
        }
        if check::never_zero(&a).is_some() && env.iter().any(|p| eval(&a, p).is_some_and(near_zero)) {
            return Err(format!("{a} is never zero"));
        }
        let Some((o, _)) = check::order(&a, &b) else { return Ok(false) };
        for p in &env {
            if let (Some(u), Some(v)) = (eval(&a, p), eval(&b, p)) {
                let flat = |v: C| v.im.abs() <= v.ei;
                let wrong = if flat(u) && flat(v) { u.re.partial_cmp(&v.re) != Some(o) } else { true };
                // Equal at an isolated point is not less
                let tie = u.err() + v.err() == 0.0 && (u.re, u.im) == (v.re, v.im) && o != std::cmp::Ordering::Equal;
                if tie || wrong && differ(u, v) || o == std::cmp::Ordering::Equal && differ(u, v) {
                    return Err(format!("{a}\n  {o:?} {b}\n  {p:?}\n  {u:?}\n  {v:?}"));
                }
            }
        }
        Ok(true)
    });
}
/// f'(t) by central differences, if two step sizes agree.
fn slope(e: &Expr, t: f64, y: f64) -> Option<C> {
    let at = |d: f64| eval(e, &[("x", t + d), ("y", y)]);
    let est = |h: f64| -> Option<C> {
        let (a, b, c, d) = (at(-2.0 * h)?, at(-h)?, at(h)?, at(2.0 * h)?);
        Some(real(8.0).mul(c.add(b.neg())).add(a.add(d.neg())).mul(real(1.0 / (12.0 * h))))
    };
    let (u, v) = (est(2e-3)?, est(1e-3)?);
    let gap = (u.re - v.re).hypot(u.im - v.im);
    (gap < 1e-7 * (1.0 + u.abs()) && v.err() < 1e-6 * (1.0 + v.abs())).then_some(v)
}
#[test]
fn derivatives() {
    attack("derivatives", 12_000, 2_500, |r| {
        let x = Expr::sym("x");
        let d = 1 + r.below(3);
        let big = build(r, d);
        let Some(d) = check::diff(&big, &x) else { return Ok(false) };
        let g = (0..r.below(4)).fold(d, |g, _| rewrite(&g, r));
        if check::derivative(&big, &x, &g).is_none() {
            return Ok(false);
        }
        for _ in 0..12 {
            let (t, y) = (r.unit() * 6.0 - 3.0, r.point());
            if let (Some(u), Some(v)) = (slope(&big, t, y), eval(&g, &[("x", t), ("y", y)])) {
                if (u.re - v.re).hypot(u.im - v.im) > 1e-5 * (1.0 + u.abs() + v.abs()) + 20.0 * v.err() {
                    return Err(format!("D[{big}, x]\n  = {g}\n  at x = {t}, y = {y}\n  {u:?}\n  {v:?}"));
                }
            }
        }
        Ok(true)
    });
}
#[test]
fn sums_and_roots() {
    attack("sums and roots", 10_000, 800, |r| {
        let (n, k, x) = (Expr::sym("n"), Expr::sym("k"), Expr::sym("x"));
        if r.below(2) == 0 {
            // s(n) - s(n-1) written by hand, then damaged
            let piece = |r: &mut Rng, v: &Expr| match r.below(6) {
                0 => power(v, &i(1 + r.below(3) as i64)),
                1 => power(&i(2), v),
                2 => f("Factorial", v),
                3 => power(&plus(v, &i(1 + r.below(3) as i64)), &i(-1)),
                4 => power(&x, v),
                _ => times(v, &power(&i(-1), v)),
            };
            let w = Expr::sym("w");
            let s = plus(&times(&fraction(r), &piece(r, &w)), &piece(r, &w));
            let lo = r.below(4) as i64;
            let at = |v: &Expr| s.subst_raw(&w, v);
            let mut big = plus(&at(&n), &neg(&at(&i(lo - 1))));
            let mut term = plus(&at(&k), &neg(&at(&plus(&k, &i(-1)))));
            match r.below(5) {
                0 => term = rewrite(&term, r),
                1 => big = rewrite(&big, r),
                2 => term = plus(&term, &times(&plus(&n, &neg(&k)), &fraction(r))),
                3 => big = plus(&big, &fraction(r)),
                _ => {}
            }
            if check::sum(&big, &term, &k, &i(lo), &n).is_none() {
                return Ok(false);
            }
            for _ in 0..4 {
                let v = r.point();
                let mut acc = Some(real(0.0));
                for m in lo..lo + 6 {
                    for j in lo..=m {
                        let t = eval(&term, &[("k", j as f64), ("n", m as f64), ("x", v)]);
                        acc = if j == lo { t } else { acc.zip(t).map(|(a, t)| a.add(t)) };
                    }
                    if let (Some(a), Some(b)) = (acc, eval(&big, &[("n", m as f64), ("x", v)])) {
                        if differ(a, b) {
                            return Err(format!("Sum[{term}, {{k, {lo}, n}}]\n  = {big}\n  n = {m}, x = {v}\n  {a:?}\n  {b:?}"));
                        }
                    }
                }
            }
            return Ok(true);
        }
        let size = 1 + r.below(3);
        let mut rs: Vec<Expr> = (0..size)
            .map(|_| match r.below(4) {
                0 => Expr::sym("y"),
                1 => plus(&i(1), &f("Sqrt", &i(2 + r.below(3) as i64))),
                2 => times(&Expr::sym("I"), &fraction(r)),
                _ => fraction(r),
            })
            .collect();
        let mut lead = if r.below(3) == 0 { Expr::sym("y") } else { fraction(r) };
        let poly = rs.iter().fold(lead.clone(), |p, t| times(&p, &plus(&x, &neg(t))));
        // Expand by hand once, so the comparison is not of a product with itself
        let poly = match r.below(3) {
            0 => plus(&poly, &fraction(r)),
            1 => over(&times(&poly, &x), &x),
            _ => poly,
        };
        match r.below(4) {
            0 => rs[0] = rewrite(&rs[0], r),
            1 => lead = rewrite(&lead, r),
            2 => drop(rs.pop()),
            _ => {}
        }
        let Some(p) = check::roots(&poly, &lead, &x, &rs) else { return Ok(false) };
        for _ in 0..6 {
            let y = r.point();
            let env = [("x", r.point()), ("y", y)];
            let fails = |c: &Expr| eval(&c.args()[0], &env).is_none_or(|v| v.abs() <= v.err());
            if p.conditions().iter().any(fails) {
                continue;
            }
            let prod = rs.iter().fold(lead.clone(), |p, t| times(&p, &plus(&x, &neg(t))));
            let zero_lead = eval(&lead, &env).is_some_and(|v| v.abs() == 0.0);
            let off = eval(&poly, &env).zip(eval(&prod, &env)).is_some_and(|(u, v)| differ(u, v));
            let miss = rs.iter().any(|t| eval(&poly.subst_raw(&x, t), &env).is_some_and(|v| differ(v, real(0.0))));
            if zero_lead || off || miss {
                return Err(format!("{poly}\n  = {lead} * product over {rs:?} in x\n  {env:?}"));
            }
        }
        Ok(true)
    });
}
#[test]
fn matrices_and_integers() {
    attack("matrices and integers", 10_000, 2_000, |r| {
        let small = |r: &mut Rng| r.below(9) as i64 - 4;
        if r.below(2) == 0 {
            // Random products of random numbers, primes or not
            let mut fs: Vec<(Int, u32)> = vec![];
            for _ in 0..1 + r.below(3) {
                let p = *r.pick(&[2i64, 3, 5, 7, 9, 11, 15, 561, 7919, 2047, 1_000_003, 1_000_000_007, 25_326_001, 3_215_031_751]);
                if !fs.iter().any(|q| q.0 == Int::from(p)) {
                    fs.push((Int::from(p), 1 + r.below(3) as u32));
                }
            }
            let mut n = fs.iter().fold(Int::ONE, |a, (p, e)| a * p.pow(*e as u64));
            if r.below(5) == 0 {
                n = n + Int::ONE;
            }
            let prime = |p: &Int| {
                let p = p.to_i64().unwrap();
                p > 1 && (2..).take_while(|d| d * d <= p).all(|d| p % d != 0)
            };
            let truth = fs.iter().fold(Int::ONE, |a, (p, e)| a * p.pow(*e as u64)) == n && fs.iter().all(|(p, _)| prime(p));
            let got = check::factorization(&n, &fs).is_some();
            return if got == truth { Ok(got) } else { Err(format!("{n} = {fs:?} judged {got}")) };
        }
        let w = 1 + r.below(4);
        let m: Vec<Vec<i64>> = (0..w).map(|_| (0..w).map(|_| small(r)).collect()).collect();
        fn det(m: &[Vec<i64>]) -> i64 {
            if m.is_empty() {
                return 1;
            }
            (0..m.len())
                .map(|j| {
                    let rest: Vec<Vec<i64>> = m[1..].iter().map(|row| row.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, v)| *v).collect()).collect();
                    (if j % 2 == 0 { 1 } else { -1 }) * m[0][j] * det(&rest)
                })
                .sum()
        }
        let d = det(&m);
        // A symbolic entry in one corner takes the other method: det is linear in it
        let symbolic = r.below(2) == 0;
        let mut e: Vec<Vec<Expr>> = m.iter().map(|row| row.iter().map(|v| i(*v)).collect()).collect();
        let guess = d + if r.below(2) == 0 { 0 } else { small(r) };
        let mut want = i(guess);
        if symbolic {
            let rest: Vec<Vec<i64>> = m[1..].iter().map(|row| row[1..].to_vec()).collect();
            e[0][0] = plus(&e[0][0], &Expr::sym("x"));
            want = plus(&want, &times(&i(det(&rest)), &Expr::sym("x")));
        }
        let got = check::determinant(&e, &want).is_some();
        if got == (guess == d) { Ok(got) } else { Err(format!("Det[{m:?}] = {guess} judged {got}, truth {d}")) }
    });
}
#[test]
fn exact_arithmetic() {
    attack("exact arithmetic", 15_000, 1_500, |r| {
        // Small whole numbers, where i64 arithmetic is a complete referee
        let (a, b) = (r.below(41) as i64 - 20, r.below(41) as i64 - 20);
        let gcd = |mut a: i64, mut b: i64| {
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a.abs()
        };
        let choose = |n: i64, k: i64| (0..k).fold(1i64, |p, j| p * (n - j) / (j + 1));
        let (h, truth): (&str, Option<i64>) = match r.below(9) {
            0 => ("Mod", (b != 0).then(|| a - b * (a as f64 / b as f64).floor() as i64)),
            1 => ("Quotient", (b != 0).then(|| (a as f64 / b as f64).floor() as i64)),
            2 => ("GCD", Some(gcd(a, b))),
            3 => ("LCM", Some(if a * b == 0 { 0 } else { (a * b).abs() / gcd(a, b) })),
            4 => ("Binomial", (b >= 0).then(|| choose(a, b)).or((a >= 0).then_some(0))),
            5 => ("Max", Some(a.max(b))),
            6 => ("Subtract", Some(a - b)),
            7 => ("Power", match (a, b) {
                (0, _) => (b > 0).then_some(0),
                (1 | -1, _) => Some(a.pow(b.unsigned_abs() as u32)),
                _ => (0..=12).contains(&b).then(|| a.pow(b as u32)),
            }),
            _ => ("Min", Some(a.min(b))),
        };
        let guess = truth.unwrap_or(0) + if r.below(2) == 0 { 0 } else { r.below(5) as i64 - 2 };
        let e = c(h, vec![i(a), i(b)]);
        let got = check::arithmetic(&e, &i(guess)).is_some();
        if got && truth != Some(guess) {
            return Err(format!("{e} = {guess}, truth {truth:?}"));
        }
        if !got && truth == Some(guess) {
            return Err(format!("{e} = {guess} refused"));
        }
        // Decimal enclosures of square roots, checked by squaring
        let (n, d) = (2 + r.below(50) as i64, 10i64.pow(r.below(6) as u32));
        let m = ((n as f64).sqrt() * d as f64).round() as i64 + r.below(3) as i64 - 1;
        let ok = |m: i64| (m as i128 - 1).pow(2) <= n as i128 * (d as i128).pow(2) && n as i128 * (d as i128).pow(2) <= (m as i128 + 1).pow(2);
        let got2 = check::enclosure(&f("Sqrt", &i(n)), &Rat::frac(m, d), &Rat::frac(1, d)).is_some();
        if got2 && !ok(m) {
            return Err(format!("Sqrt[{n}] within 1/{d} of {m}/{d}"));
        }
        Ok(got && got2)
    });
}
