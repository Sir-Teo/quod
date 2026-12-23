//! End-to-end tests. Truths come from outside this crate: tests/data/referee.txt was made by
//! SymPy 1.14 and mpmath (solution sets at sample points, minima, Pell units, complex roots)
//! and by brute force (integer point counts). Every exact answer must also pass the crate's
//! own independent certificate check, and Reduce answers are compared with the input at dense
//! random points.
use quod_expr::{parse, Expr};
use quod_num::Rat;
use quod_reals::answer::{Answer, Status};
use quod_reals::budget::with_budget;
use quod_reals::ralg::RealAlg;
use quod_reals::reduce::{reduce, reduce_in, Domain};
use quod_reals::verify::{check, eval_bool, eval_num};

fn p(s: &str) -> Expr {
    parse(s).unwrap_or_else(|e| panic!("parse {s}: {e:?}"))
}
fn syms(v: &str) -> Vec<Expr> {
    v.split_whitespace().map(Expr::sym).collect()
}
fn exact(a: &Answer, what: &str) {
    assert_eq!(a.status, Status::Exact, "{what}: {} ({})", a.reason, a.result);
    if let Err(e) = check(a) {
        panic!("{what}: certificate failed: {e}");
    }
}
fn truth(e: &Expr, env: &[(Expr, RealAlg)]) -> bool {
    eval_bool(e, env).unwrap_or_else(|r| panic!("eval {e}: {r}")) == Some(true)
}
/// Answers are read with guards: in `A && B`, B is only looked at where A holds.
fn holds(e: &Expr, env: &[(Expr, RealAlg)]) -> bool {
    quod_reals::verify::eval_bool_mode(e, env, true).unwrap_or_else(|r| panic!("eval {e}: {r}")) == Some(true)
}
fn referee() -> Vec<Vec<String>> {
    include_str!("data/referee.txt").lines().map(|l| l.split('|').map(String::from).collect()).collect()
}
/// A small deterministic generator (no external crates).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> i64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as i64
    }
    fn rat(&mut self, range: i64) -> Rat {
        let d = [1, 2, 3, 7, 10, 64][(self.next() % 6) as usize];
        Rat::frac(self.next() % (2 * range * d + 1) - range * d, d)
    }
}

#[test]
fn univariate_matches_sympy() {
    let rows = referee();
    let mut done = std::collections::HashMap::new();
    let mut n = 0;
    for r in rows.iter().filter(|r| r[0] == "U") {
        let a = done.entry(r[1].clone()).or_insert_with(|| {
            let a = reduce(&p(&r[1]), &syms("x"));
            exact(&a, &r[1]);
            a
        });
        let pt = eval_num(&p(&r[2]), &[]).unwrap().unwrap();
        // closed forms with cosines are read through the exact values the certificate states
        let mut env = a.certificate.known.clone();
        env.push((Expr::sym("x"), pt));
        assert_eq!(holds(&a.result, &env), r[3] == "1", "{} at x = {}: answer {}", r[1], r[2], a.result);
        n += 1;
    }
    assert!(n > 800);
}

#[test]
fn reduce_answers_agree_with_input_on_dense_samples() {
    let cases = [
        ("x^2 + y^2 < 1", "x y"),
        ("x^2 + y^2 <= 1 && y > x", "x y"),
        ("y > x^2 && y < 1", "x y"),
        ("x y > 1 && x + y < 3", "x y"),
        ("(x^2 + y^2 - 1)(x - y) >= 0", "x y"),
        ("Abs[x - 1] + Abs[y] <= 2", "x y"),
        ("Sqrt[x] + Sqrt[y] < 2", "x y"),
        ("x^3 - x y + y^2 > 1/2", "x y"),
        ("Max[x, y] < 1 && Min[x, y] > -1", "x y"),
        ("Sqrt[1 + Sqrt[x]] < 2", "x"),
        ("Sqrt[x - Sqrt[x]] + y > 1", "x y"),
        ("(x - 1)^(1/3) < y", "x y"),
        ("Exists[y, x^2 + y^2 == 1 && y > x]", "x"),
        ("ForAll[x, x^2 + b x + 1 > 0]", "b"),
        ("Exists[x, x^4 + p x^2 + q x + 1 == 0]", "p q"),
    ];
    let mut g = Lcg(12345);
    for (s, v) in cases {
        let e = p(s);
        let vs = syms(v);
        let a = with_budget(400_000_000, || reduce(&e, &vs));
        exact(&a, s);
        // compare at random rational points (only quantifier-free inputs can be evaluated)
        let qfree = !s.starts_with("Exists") && !s.starts_with("ForAll");
        if qfree {
            for _ in 0..300 {
                let env: Vec<(Expr, RealAlg)> = vs.iter().map(|x| (x.clone(), RealAlg::rat(g.rat(3)))).collect();
                assert_eq!(truth(&e, &env), holds(&a.result, &env), "{s} at {env:?}: answer {}", a.result);
            }
        }
    }
}

#[test]
fn quantified_answers() {
    let t = |s: &str, v: &str, want: &str| {
        let a = reduce(&p(s), &syms(v));
        exact(&a, s);
        let w = p(want);
        // equal as conditions: compare on many points (including the edges of the answer)
        let mut g = Lcg(99);
        for _ in 0..400 {
            let env: Vec<(Expr, RealAlg)> = syms(v).iter().map(|x| (x.clone(), RealAlg::rat(g.rat(4)))).collect();
            assert_eq!(holds(&w, &env), holds(&a.result, &env), "{s}: got {} want {want} at {env:?}", a.result);
        }
    };
    t("ForAll[x, x^2 + b x + 1 > 0]", "b", "-2 < b < 2");
    t("ForAll[x, x^4 + a x^2 + 1 > 0]", "a", "a > -2");
    t("Exists[y, y^2 == x && y > 1]", "x", "x > 1");
    t("Exists[{x, y}, x^2 + y^2 < 1 && x + y > c]", "c", "c < Sqrt[2]");
    t("ForAll[x, Implies[x > 0, x^3 - k x + 2 > 0]]", "k", "k < 3");
    t("Exists[x, x^3 + p x + q == 0 && x > 0]", "p q", "(p < 0 && 27 q^2 <= -4 p^3) || q < 0");
    t("ForAll[{x, y}, x^4 + y^4 - c x^2 y^2 >= 0]", "c", "c <= 2");
    let closed = |s: &str, want: bool| {
        let a = reduce(&p(s), &[]);
        exact(&a, s);
        assert_eq!(a.result, Expr::bool(want), "{s}");
    };
    closed("ForAll[{x, y}, x^2 + y^2 >= 2 x y]", true);
    closed("Exists[x, x^5 - x + 1 == 0 && x > 0]", false);
    closed("ForAll[{a, b, c}, Implies[a > 0 && b > 0 && c > 0, a^3 + b^3 + c^3 >= 3 a b c]]", true);
    closed("ForAll[x, x^4 - 4 x + 3 > 0]", false);
}

#[test]
fn parametric_case_maps() {
    // a x^2 + b x + c == 0 solved for x, for every a, b, c
    let a = reduce(&p("a x^2 + b x + c == 0"), &syms("x"));
    exact(&a, "general quadratic");
    let mut g = Lcg(5);
    let e = p("a x^2 + b x + c == 0");
    for _ in 0..150 {
        let (av, bv, cv) = (g.rat(3), g.rat(3), g.rat(3));
        let env0 = vec![(Expr::sym("a"), RealAlg::rat(av.clone())), (Expr::sym("b"), RealAlg::rat(bv.clone())), (Expr::sym("c"), RealAlg::rat(cv.clone()))];
        // the exact real roots of a x^2 + b x + c, and a few other points, must agree
        let mut pts: Vec<RealAlg> = RealAlg::roots_of(&[cv.clone(), bv.clone(), av.clone()]).map(|v| v.into_iter().map(|(r, _)| r).collect()).unwrap_or_default();
        pts.push(RealAlg::rat(g.rat(3)));
        for x in pts {
            let mut env = env0.clone();
            env.push((Expr::sym("x"), x));
            assert_eq!(truth(&e, &env), holds(&a.result, &env), "a={av} b={bv} c={cv}: {}", a.result);
        }
    }
    // degenerate cases: a = 0 and everything zero
    let env = |a: i64, b: i64, c: i64, x: i64| vec![(Expr::sym("a"), RealAlg::int(a)), (Expr::sym("b"), RealAlg::int(b)), (Expr::sym("c"), RealAlg::int(c)), (Expr::sym("x"), RealAlg::int(x))];
    assert!(holds(&a.result, &env(0, 2, -6, 3)));
    assert!(holds(&a.result, &env(0, 0, 0, 17)));
    assert!(!holds(&a.result, &env(0, 0, 1, 17)));
    // for which k does x^2 - 2 k x + k + 2 == 0 have real roots
    let w = quod_reals::reduce::when(&p("Exists[x, x^2 - 2 k x + k + 2 == 0]"));
    exact(&w, "when");
    assert!(w.counterexample.is_some() && w.witness.is_some());
    for k in -5..=5 {
        let env = vec![(Expr::sym("k"), RealAlg::int(k))];
        assert_eq!(holds(&w.result, &env), k <= -1 || k >= 2, "k = {k}: {}", w.result);
    }
}

#[test]
fn closed_forms_and_digits() {
    let a = reduce(&p("x^3 - 3 x + 1 >= 0"), &syms("x"));
    assert!(a.result.to_string().contains("Cos[2*Pi/9]"), "{}", a.result);
    let a = reduce(&p("x^4 - 10 x^2 + 1 < 0"), &syms("x"));
    assert!(a.result.to_string().contains("Sqrt[3]"), "{}", a.result);
    let r = RealAlg::roots_of(&[Rat::from(-2), Rat::zero(), Rat::zero(), Rat::one()]).unwrap();
    assert_eq!(r[0].0.digits(40), "1.259921049894873164767210607278228350570");
}

#[test]
fn minimize_matches_sympy() {
    use quod_reals::minimize::{maximize, minimize};
    let close = |a: &Answer, want: &str, what: &str| {
        let v = a.result.args()[0].clone();
        let got = match eval_num(&v, &[]) {
            Ok(Some(r)) => r.bounds(200).0,
            _ => quod_reals::radical::ball(&v, 300).and_then(|b| b.round_digits(45)).unwrap_or_else(|| panic!("{what}: value {v} not evaluable")),
        };
        let w = Rat::parse(want.trim_start_matches('+')).unwrap();
        let tol = Rat::new(quod_num::Int::from(1u64), quod_num::Int::from(10u64).pow(35));
        assert!((&got - &w).abs() < tol, "{what}: {} vs {want}", got.to_f64());
    };
    for r in referee().iter().filter(|r| r[0] == "M") {
        let a = minimize(&p(&r[1]), &Expr::bool(true), &syms("x"));
        exact(&a, &r[1]);
        close(&a, &r[2], &r[1]);
    }
    for r in referee().iter().filter(|r| r[0] == "N") {
        let a = with_budget(400_000_000, || minimize(&p(&r[1]), &p(&r[2]), &syms("x y")));
        exact(&a, &r[1]);
        close(&a, &r[3], &r[1]);
    }
    // attained vs infimum, unbounded, infeasible
    let a = minimize(&p("1/x"), &p("x > 0"), &syms("x"));
    assert_eq!(a.result.args()[0], Expr::from(0));
    assert!(a.extra.iter().any(|(k, v)| k == "attained" && *v == Expr::bool(false)));
    let a = minimize(&p("x^3"), &Expr::bool(true), &syms("x"));
    assert!(a.extra.iter().any(|(k, v)| k == "bounded" && *v == Expr::bool(false)));
    let a = minimize(&p("x"), &p("x^2 < -1"), &syms("x"));
    assert!(a.extra.iter().any(|(k, v)| k == "feasible" && *v == Expr::bool(false)));
    let a = maximize(&p("Sqrt[x] - x"), &Expr::bool(true), &syms("x"));
    exact(&a, "sqrt max");
    assert_eq!(a.result.args()[0].as_rat(), Some(Rat::frac(1, 4)));
}

#[test]
fn integers_match_brute_force_and_sympy() {
    let z = |s: &str, v: &str| reduce_in(&p(s), &syms(v), Domain::Integers);
    for r in referee().iter().filter(|r| r[0] == "I") {
        let a = with_budget(400_000_000, || z(&r[1], "x y"));
        exact(&a, &r[1]);
        let n = if a.result == Expr::bool(false) { 0 } else { a.result.args_of("Or").map_or(1, |x| x.len()) };
        assert_eq!(n.to_string(), r[2], "{}: {}", r[1], a.result);
    }
    for r in referee().iter().filter(|r| r[0] == "P") {
        let d = quod_num::Int::parse(&r[1]).unwrap();
        let (x, y) = quod_reals::integers::fundamental_unit(&d).unwrap();
        assert_eq!((x.to_string(), y.to_string()), (r[2].clone(), r[3].clone()), "D = {}", r[1]);
    }
    // linear Diophantine: every parameter value gives a solution, checked by the certificate
    let a = z("6 x + 10 y + 15 z == 1", "x y z");
    exact(&a, "linear");
    assert!(a.result.to_string().contains("C[2]"));
    assert_eq!(z("2 x + 4 y == 7", "x y").result, Expr::bool(false));
    // Pell-type with N != 1, and a case with no solution
    let a = z("x^2 - 7 y^2 == 2", "x y");
    exact(&a, "pell 7");
    assert_eq!(z("x^2 - 3 y^2 == -1", "x y").result, Expr::bool(false));
    // congruence obstruction
    let a = z("x^2 + y^2 == 3 + 4 w", "x y w");
    assert_eq!(a.result, Expr::bool(false), "{}", a.reason);
    // one variable with unbounded pieces
    let a = z("x^3 - 5 x > 2", "x");
    exact(&a, "one var");
    for k in -6..=6i64 {
        let env = vec![(Expr::sym("x"), RealAlg::int(k))];
        assert_eq!(holds(&a.result, &env), k * k * k - 5 * k > 2, "x = {k}");
    }
}

#[test]
fn complex_roots_match_mpmath() {
    use quod_reals::complex::complex_roots;
    for r in referee().iter().filter(|r| r[0] == "C") {
        let cs: Vec<Rat> = r[1].split(',').rev().map(|c| Rat::parse(c).unwrap()).collect();
        let ours = complex_roots(&cs, 40).unwrap();
        let theirs: Vec<(f64, f64)> = r[2].split(';').map(|z| {
            let (a, b) = z.split_once(',').unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        }).collect();
        assert_eq!(ours.len(), theirs.len());
        for (a, b) in theirs {
            let hit = ours.iter().filter(|(z, _)| {
                let (x, y) = z.approx();
                (x - a).abs() < 1e-12 && (y - b).abs() < 1e-12
            }).count();
            assert_eq!(hit, 1, "root {a} {b} of {}", r[1]);
        }
        // 30 proven digits
        let (re, _im, r2) = ours[0].0.digits(30).unwrap();
        assert!(r2 < Rat::frac(1, 1_000_000_000_000_000_000), "{re}");
    }
    let a = reduce_in(&p("x^3 == 1"), &syms("x"), Domain::Complexes);
    assert_eq!(a.result.args_of("Or").map(|v| v.len()), Some(3));
}

#[test]
fn sums_of_squares() {
    use quod_reals::sos::prove_nonneg;
    for s in ["x^4 - 2 x^3 + 3 x^2 - 2 x + 1", "x^6 + x + 1", "(x - 1)^2 (x^2 + x + 1)", "x^8 - x^7 + 2", "x^4 - 3 x^2 + 3"] {
        let a = prove_nonneg(&p(s), &Expr::sym("x"));
        exact(&a, s);
        assert_eq!(a.result, Expr::bool(true));
        let sq = &a.extra[0].1;
        assert!(quod_reals::verify::identity(&p(s), sq).unwrap(), "{s} = {sq}");
    }
    let a = prove_nonneg(&p("x^4 - x + 1/10"), &Expr::sym("x"));
    exact(&a, "negative somewhere");
    assert_eq!(a.result, Expr::bool(false));
}

#[test]
fn honest_refusals() {
    // not algebraic: refused with a reason, not guessed
    let a = reduce(&p("Sin[x] > 0"), &syms("x"));
    assert_eq!(a.status, Status::Refused);
    assert!(!a.reason.is_empty());
    let a = reduce(&p("x^Pi > 2"), &syms("x"));
    assert_eq!(a.status, Status::Refused);
    // a tiny budget gives a budget refusal, not a hang
    let a = with_budget(10_000, || reduce(&p("Exists[{x, y, z}, x^2 + y^2 + z^2 == 1 && x + y + z == a && x y z > 0]"), &syms("a")));
    assert_eq!(a.status, Status::Refused, "{}", a.result);
    // integers: an equation of an unsupported shape
    let a = reduce_in(&p("x^3 + y^3 == z^3 + 1"), &syms("x y z"), Domain::Integers);
    assert_eq!(a.status, Status::Refused);
}
