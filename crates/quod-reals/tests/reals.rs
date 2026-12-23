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
/// Answers are read like inputs: a comparison that is undefined is neither true nor false,
/// and `A && B` is false wherever A is.
fn holds(e: &Expr, env: &[(Expr, RealAlg)]) -> bool {
    truth(e, env)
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
        // the bound -x - 2/x equals -3 at both x = 1 and x = 2: a description must not be
        // carried from one cell to another because it agrees at a sample point
        ("x < 1 || 2/(-x) <= y + x", "x y"),
        ("Sqrt[Abs[x] - 1] < 1 && Max[x, y] > Min[x^2, 1]", "x y"),
        ("Sqrt[x] < 2 || x < -5", "x"),
        ("Abs[x - y] + Sign[x] <= 1", "x y"),
        ("If[x > 0, y > x^2, y < -1] || Clip[x, {-1, 1}] == y", "x y"),
        ("1 <= x <= y < 2", "x y"),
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

/// Regressions found by hostile inputs; truths from SymPy/mpmath or brute force, noted inline.
#[test]
fn hostile_regressions() {
    use quod_reals::minimize::minimize;
    // undefined points do not count for or against a quantifier (AM-GM holds)
    let a = reduce(&p("ForAll[{a, b}, Implies[a > 0 && b > 0, Sqrt[a b] <= (a + b)/2]]"), &[]);
    exact(&a, "am-gm");
    assert_eq!(a.result, Expr::bool(true));
    // the same name free and bound
    let a = reduce(&p("x > 0 && Exists[x, x^2 == 2]"), &syms("x"));
    exact(&a, "shadowed");
    assert_eq!(a.result.to_string(), "x > 0");
    // closed numbers: 2^(1/200) reads back, and x^200 == 2 is fast
    let a = reduce(&p("x^200 - 2 == 0"), &syms("x"));
    exact(&a, "x^200");
    assert_eq!(a.result.to_string(), "x == -2^(1/200) || x == 2^(1/200)");
    // a check at a point with three different radicals (Liouville bound, no field tower)
    let a = reduce(&p("Sqrt[CubeRoot[2]] + x - 1/2 >= 2/x - 1"), &syms("x"));
    exact(&a, "radicals");
    assert!(a.certificate.checked.is_some());
    // a field tower that is too large is refused quickly, not after a long wait
    let a = reduce(&p("(5 - x)(Sqrt[3] - Sqrt[x]) >= CubeRoot[2 x]"), &syms("x"));
    assert_eq!(a.status, Status::Refused);
    // minima (mpmath): 3 Sqrt[2] at x = 1; 3; 1/2; x/x is 1 wherever defined
    for (f, want) in [("Sqrt[x^2 + 1] + Sqrt[(x - 3)^2 + 4]", "3*Sqrt[2]"), ("Abs[x - 1] + Abs[x + 2]", "3"), ("Max[x, 1 - x]", "1/2"), ("x/x", "1"), ("5", "5")] {
        let a = minimize(&p(f), &Expr::bool(true), &syms("x"));
        exact(&a, f);
        assert_eq!(a.result.args()[0].to_string(), want, "{f}");
    }
    let a = minimize(&p("x^2"), &p("Element[x, Integers] && x > 1/2"), &syms("x"));
    assert_eq!(a.status, Status::Refused);
    // complexes: the hole at x = 1 stays a hole; Abs is refused rather than misread
    let a = reduce_in(&p("(x^2 - 1)/(x - 1) == 0"), &syms("x"), Domain::Complexes);
    exact(&a, "hole");
    assert_eq!(a.result.to_string(), "x == -1");
    assert_eq!(reduce_in(&p("Abs[x] == 1"), &syms("x"), Domain::Complexes).status, Status::Refused);
    let a = reduce_in(&p("x^30 - x + 1 == 0"), &syms("x"), Domain::Complexes);
    exact(&a, "degree 30");
    assert_eq!(a.result.args_of("Or").map(|v| v.len()), Some(30));
    // FindInstance gives Mathematica's shape
    let a = quod_reals::reduce::find_instance(&p("x^2 == 2 && x > 0"), &syms("x"));
    exact(&a, "find");
    assert_eq!(a.result.to_string(), "{{x -> Sqrt[2]}}");
}

#[test]
fn sums_of_squares_edges() {
    use quod_reals::sos::prove_nonneg;
    for (s, want) in [("x^20 - 20 x + 19", true), ("x^4 - 2 x^2 + 1 + 1/10^12", true), ("x^4 - 2 x^2 + 1 - 1/10^12", false), ("5", true), ("-5", false), ("(x^3 - 3 x + 1)^2 (x^2 + x + 1)", true)] {
        let a = prove_nonneg(&p(s), &Expr::sym("x"));
        exact(&a, s);
        assert_eq!(a.result, Expr::bool(want), "{s}");
        if want && !a.extra.is_empty() {
            assert!(quod_reals::verify::identity(&p(s), &a.extra[0].1).unwrap(), "{s} = {}", a.extra[0].1);
        }
    }
    assert_eq!(prove_nonneg(&p("Abs[x]"), &Expr::sym("x")).status, Status::Refused);
}

fn flat(e: &Expr, h: &str) -> Vec<Expr> {
    e.args_of(h).map_or(vec![e.clone()], |v| v.iter().flat_map(|x| flat(x, h)).collect())
}
/// Integer answers against brute force over a box, with the families evaluated at many values
/// of C[1].
#[test]
fn integer_curves_match_brute_force() {
    let z = |s: &str| with_budget(400_000_000, || reduce_in(&p(s), &syms("x y"), Domain::Integers));
    let cases = [
        "x y == 12",
        "x y + x + y == 5",
        "x^2 - y^2 == 15",
        "1/x + 1/y == 1/2",
        "x^2 - x == y^2 + y",
        "x^2 - 3 y == 1",
        "x^2 + 4 x y + 4 y^2 == 9",
        "x^2 - 4 x y + 4 y^2 + x - 3 y == 1",
        "x^2 - 2 y^2 == 1 && x > 0 && y > 0",
        "x^2 - 2 y^2 == 1 && x > 10 && y != 12",
        "x^2 - 7 y^2 == 2",
        "x^2 - 5 y^2 == -4",
        "3 x^2 - 5 y^2 == 7",
        "x^2 - x y - y^2 == 1",
        "x^2 + 3 x y + y^2 == 5",
        "2 x y + 3 x - 5 y == 4",
        "(x^2 - 4) y == (x - 2)(x + 5)",
        "x y == 0",
        "x^2 + x y + y^2 == 7",
        "x^4 + y^4 == 17",
    ];
    let c = p("C[1]");
    for s in cases {
        let a = z(s);
        exact(&a, s);
        let e = p(s);
        let b = 40i64;
        let mut want = std::collections::BTreeSet::new();
        for x in -b..=b {
            for y in -b..=b {
                if truth(&e, &[(Expr::sym("x"), RealAlg::int(x)), (Expr::sym("y"), RealAlg::int(y))]) {
                    want.insert((x, y));
                }
            }
        }
        // the answer's points in the box: listed points, or each family at the values of C[1]
        // that can reach the box
        let mut got = std::collections::BTreeSet::new();
        let r = a.result.args_of("And").filter(|v| v[0].head_name() == Some("Element")).map_or(a.result.clone(), |v| v[1..].iter().cloned().reduce(|x, y| Expr::call("And", vec![x, y])).unwrap());
        let alts = flat(&r, "Or");
        for alt in alts {
            let parts = flat(&alt, "And");
            let ks: Vec<i64> = if !alt.contains(&c) { vec![0] } else if alt.to_string().contains("Sqrt") { (-8..=8).collect() } else { (-45..=45).collect() };
            for k in ks {
                let at: Vec<Expr> = parts.iter().map(|q| q.subst_raw(&c, &Expr::from(k))).collect();
                let val = |v: &str| at.iter().find_map(|q| q.args_of("Equal").filter(|w| w[0] == Expr::sym(v)).map(|w| w[1].clone()));
                let (Some(xe), Some(ye)) = (val("x"), val("y")) else { panic!("{s}: no values in {alt}") };
                if !at.iter().filter(|q| !q.contains(&Expr::sym("x")) && !q.contains(&Expr::sym("y"))).all(|q| truth(q, &[])) {
                    continue;
                }
                let xv = eval_num(&xe, &[]).unwrap().unwrap();
                let yv = eval_num(&ye.subst_raw(&Expr::sym("x"), &xe), &[]).unwrap().unwrap();
                let (Some(xr), Some(yr)) = (xv.as_rat(), yv.as_rat()) else { panic!("{s}: not rational at C[1] = {k}") };
                assert!(xr.is_int() && yr.is_int(), "{s}: not whole at C[1] = {k}");
                let (xi, yi) = (xr.num().to_i64().unwrap(), yr.num().to_i64().unwrap());
                if xi.abs() <= b && yi.abs() <= b {
                    got.insert((xi, yi));
                }
            }
        }
        assert_eq!(got, want, "{s}: {}", a.result);
    }
    // Pell: the fundamental unit for D = 61 (SymPy diop_DN)
    let a = z("x^2 - 61 y^2 == 1");
    exact(&a, "pell 61");
    assert!(a.result.to_string().contains("1766319049 + 226153980*Sqrt[61]"));
    // large but finite: x^2 + y^2 == 10^6 + 9 has 16 solutions (brute force)
    let a = z("x^2 + y^2 == 10^6 + 9");
    exact(&a, "big circle");
    assert_eq!(a.result.args_of("Or").map(|v| v.len()), Some(16));
    // chains of comparisons: 1 <= x <= y < z <= 5 has 20 integer points
    let a = reduce_in(&p("1 <= x <= y < z <= 5"), &syms("x y z"), Domain::Integers);
    exact(&a, "chain");
    assert_eq!(a.result.args_of("Or").map(|v| v.len()), Some(20));
}
