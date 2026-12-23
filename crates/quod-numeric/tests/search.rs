//! Roots, minimisation, fitting and linear programs: known answers and hostile cases.
use quod_expr::{parse, Expr};
use quod_num::Rat;
use quod_numeric::lp::{self, Outcome, Problem, Rel, Row};
use quod_numeric::opt::{self, Nature, Scope};
use quod_numeric::{ask, global, roots, Grade, Iv, Kind, Mat, Program};
use std::f64::consts::PI;

fn w(s: &str) -> Expr {
    parse(s).unwrap()
}
fn ws(s: &str) -> Vec<Expr> {
    s.split(';').map(w).collect()
}
fn vars(s: &str) -> Vec<Expr> {
    s.split(' ').map(w).collect()
}
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} vs {b}");
}

#[test]
fn bracketed_roots() {
    let r = roots::bracketed(&|x| x * x - 2.0, 0.0, 2.0).unwrap();
    close(r.x[0], 2f64.sqrt(), 3e-16);
    assert!(r.iterations < 20);
    close(roots::bracketed(&|x: f64| x.cos() - x, 1.0, 0.0).unwrap().x[0], 0.7390851332151607, 2e-16);
    close(roots::bracketed(&|x: f64| (x - 0.3).powi(9), -5.0, 1.0).unwrap().x[0], 0.3, 1e-15);
    close(roots::bracketed(&|x: f64| x.powi(3), -1.0, 2.0).unwrap().x[0], 0.0, 1e-100);
    // A pole or a jump is not a root.
    assert_eq!(roots::bracketed(&|x| 1.0 / x, -1.0, 2.0).unwrap_err().kind, Kind::NoAnswer);
    assert_eq!(roots::bracketed(&|x: f64| x.tan(), 1.0, 2.0).unwrap_err().kind, Kind::NoAnswer);
    assert_eq!(roots::bracketed(&|x: f64| if x < 0.7 { -1.0 } else { 1.0 }, 0.0, 2.0).unwrap_err().kind, Kind::NoAnswer);
    assert!(roots::bracketed(&|x| x * x + 1.0, -1.0, 1.0).is_err());
    assert!(roots::bracketed(&|x: f64| x.sqrt() - 1.0, -3.0, 4.0).is_err());
}
#[test]
fn newton_and_certificates() {
    let r = ask::find_root(&ws("x^2 + y^2 == 4; Exp[x] + y == 1"), &vars("x y"), &[1.0, -1.0]).unwrap();
    let b = r.bounds.unwrap();
    assert_eq!(r.status.grade, Grade::Enclosed);
    assert!(b[0].contains(1.004168738474659) && b[0].width() < 1e-14 && b[1].width() < 1e-14, "{b:?}");
    // A double root cannot be proved simple, and is reported as an estimate only.
    let r = ask::find_root(&ws("(x - 1)^2"), &vars("x"), &[3.0]).unwrap();
    assert!(r.bounds.is_none() && r.status.grade == Grade::Estimate && (r.x[0] - 1.0).abs() < 1e-6);
    // No real root: refuse, whatever the start.
    for x in [0.0, 0.5, 3.0, -100.0] {
        assert!(ask::find_root(&ws("x^2 + 1"), &vars("x"), &[x]).is_err(), "{x}");
        assert!(ask::find_root(&ws("Exp[x]"), &vars("x"), &[x]).map_or(true, |r| r.x[0] < -600.0), "{x}");
    }
    assert!(ask::find_root(&ws("x + y"), &vars("x y"), &[0.0, 0.0]).is_err());
    assert!(ask::find_root(&ws("Log[x]"), &vars("x"), &[-1.0]).is_err());
    assert!(ask::find_root(&ws("x"), &vars("x"), &[f64::NAN]).is_err());
}
#[test]
fn every_root_in_a_box() {
    let all = |e: &str, v: &str, b: &[(f64, f64)]| ask::all_roots(&ws(e), &vars(v), b).unwrap();
    let r = all("Sin[x]", "x", &[(-10.0, 10.0)]);
    assert!(r.complete && r.roots.len() == 7, "{:?}", r);
    r.roots.iter().enumerate().for_each(|(k, x)| assert!(x[0].contains((k as f64 - 3.0) * PI) && x[0].width() < 1e-14 || k != 3 && (x[0].mid() - (k as f64 - 3.0) * PI).abs() < 1e-14));
    let r = all("Exp[x] - x^4", "x", &[(-10.0, 10.0)]);
    assert!(r.complete && r.roots.len() == 3);
    assert!(r.roots[2][0].contains(8.613169456441398) || (r.roots[2][0].mid() - 8.613169456441398).abs() < 2e-15);
    let r = all("x^2 + 1", "x", &[(-1e6, 1e6)]);
    assert!(r.complete && r.roots.is_empty() && r.status.why.contains("no root"));
    // Wilkinson-like: 1..10
    let p: Vec<String> = (1..=10).map(|k| format!("(x - {k})")).collect();
    let r = all(&p.join(" "), "x", &[(0.0, 11.0)]);
    assert!(r.complete && r.roots.len() == 10 && r.roots.iter().enumerate().all(|(k, x)| x[0].contains(k as f64 + 1.0)));
    // Root on the edge of the range, and one hair outside it
    let r = all("x (x - 2)", "x", &[(0.0, 1.0)]);
    assert!(r.roots.len() == 1 && r.status.why.contains("edge"));
    let r = all("x - 2", "x", &[(0.0, 1.9999)]);
    assert!(r.roots.is_empty() && r.complete);
    // A double root is left undecided, never claimed and never dropped.
    let r = all("(x - 1)^2 (x + 2)", "x", &[(-5.0, 5.0)]);
    assert!(!r.complete && r.roots.len() == 1 && r.undecided.len() == 1 && r.undecided[0][0].contains(1.0));
    // A pole is not a root, though the sign changes there.
    let r = all("1/(x - 1/3)", "x", &[(0.0, 1.0)]);
    assert!(r.roots.is_empty() && !r.complete);
    // Domain edges: Sqrt[x] = 1/2 and Log
    let r = all("Sqrt[x] - 1/2", "x", &[(-1.0, 4.0)]);
    assert!(r.complete && r.roots.len() == 1 && r.roots[0][0].contains(0.25));
    // With complex steps x = -1 would count too, so the answer states its reading.
    let r = all("Abs[Sqrt[x]] - 1", "x", &[(-4.0, 4.0)]);
    assert!(r.roots.len() == 1 && r.status.why.contains("real number"), "{r:?}");
    assert!(!all("x^2 - 1", "x", &[(-4.0, 4.0)]).status.why.contains("real number"));
    // Himmelblau's gradient: nine critical points
    let r = all("4 x (x^2 + y - 11) + 2 (x + y^2 - 7); 2 (x^2 + y - 11) + 4 y (x + y^2 - 7)", "x y", &[(-5.0, 5.0), (-5.0, 5.0)]);
    assert!(r.complete && r.roots.len() == 9, "{} {:?}", r.roots.len(), r.undecided);
    // Budget exhaustion is admitted.
    let p = Program::compile(&ws("Sin[1/x]"), &vars("x")).unwrap();
    let r = roots::all_roots(&p, &[Iv::new(0.0, 1.0)], 500).unwrap();
    assert!(!r.complete && r.status.why.contains("work limit"));
    assert!(roots::all_roots(&p, &[Iv::new(0.0, f64::INFINITY)], 500).is_err());
}

const ROSEN: &str = "(1 - x)^2 + 100 (y - x^2)^2";
#[test]
fn local_minimisers() {
    let r = ask::minimize_from(&w(ROSEN), &vars("x y"), &[-1.2, 1.0]).unwrap();
    let c = r.proof.unwrap();
    assert!(c.nature == Nature::Minimum && c.at.x[0].contains(1.0) && c.at.x[1].contains(1.0) && c.value.contains(0.0));
    assert_eq!(r.min.scope, Scope::Local);
    assert!(r.min.iterations < 100);
    let p = Program::compile(&[w(ROSEN)], &vars("x y")).unwrap();
    let m = opt::nelder_mead(&|x| p.eval1(x), &[-1.2, 1.0], &[], 5000).unwrap();
    close(m.x[0], 1.0, 1e-6);
    // Bounds: the constrained minimum lies on x = 1/2, y = 1/4
    let m = opt::bfgs(&|x| p.grad(x), &[-1.2, 1.0], &[(-2.0, 0.5), (-2.0, 2.0)], 1000).unwrap();
    close(m.x[0], 0.5, 1e-12);
    close(m.x[1], 0.25, 1e-7);
    // Wood's function in four variables
    let wood = "100 (b - a^2)^2 + (1 - a)^2 + 90 (d - c^2)^2 + (1 - c)^2 + 10 (b + d - 2)^2 + (b - d)^2/10";
    let r = ask::minimize_from(&w(wood), &vars("a b c d"), &[-3.0, -1.0, -3.0, -1.0]).unwrap();
    r.min.x.iter().for_each(|x| close(*x, 1.0, 1e-6));
    // Saddles and maxima are recognised, not called minima.
    let q = Program::compile(&[w("x^2 - y^2")], &vars("x y")).unwrap();
    assert_eq!(opt::certify_critical(&q, &[0.0, 0.0]).unwrap().nature, Nature::Saddle);
    let q = Program::compile(&[w("Cos[x]")], &vars("x")).unwrap();
    assert_eq!(opt::certify_critical(&q, &[0.0]).unwrap().nature, Nature::Maximum);
    assert!(opt::certify_critical(&q, &[1.0]).is_err());
    // Starting exactly on a saddle or an inflection must not be reported as a minimum.
    let r = ask::minimize_from(&w("x^4 - 2 x^2 + y^2"), &vars("x y"), &[0.0, 1.0]).unwrap();
    assert!((r.min.value + 1.0).abs() < 1e-12 && r.proof.unwrap().nature == Nature::Minimum);
    // A flat minimum exists but cannot be proved by second derivatives.
    let r = ask::minimize_from(&w("(x - 1)^4 + y^4"), &vars("x y"), &[3.0, 1.0]).unwrap();
    assert!((r.min.x[0] - 1.0).abs() < 1e-2 && r.min.status.grade == Grade::Estimate);
    // No minimum at all
    assert_eq!(ask::minimize_from(&w("x^3"), &vars("x"), &[1.0]).unwrap_err().kind, Kind::NoAnswer);
    assert_eq!(ask::minimize_from(&w("-x^2 - y^2"), &vars("x y"), &[1.0, 0.3]).unwrap_err().kind, Kind::NoAnswer);
    assert!(ask::minimize_from(&w("Log[x]"), &vars("x"), &[-1.0]).is_err());
    // A corner needs the derivative-free search.
    let r = ask::minimize_from(&w("Abs[x - 1/3] + Abs[y + 2]"), &vars("x y"), &[1.0, 1.0]).unwrap();
    close(r.min.x[0], 1.0 / 3.0, 1e-5);
    assert!(r.proof.is_none());
}
#[test]
fn global_minima_are_proved() {
    let g = |e: &str, v: &str, r: &[(f64, f64)]| ask::minimize_in(&w(e), &vars(v), r).unwrap();
    // Rastrigin: about 100 local minima, one global
    let m = g("20 + x^2 + y^2 - 10 Cos[2 Pi x] - 10 Cos[2 Pi y]", "x y", &[(-5.12, 4.0), (-5.12, 4.0)]);
    assert!(m.settled && m.scope == Scope::Global && m.value.contains(0.0) && m.regions.len() == 1, "{m:?}");
    // Six-hump camel: two global minima at -1.0316284534898774
    let m = g("(4 - 21/10 x^2 + x^4/3) x^2 + x y + (-4 + 4 y^2) y^2", "x y", &[(-3.0, 3.0), (-2.0, 2.0)]);
    assert!(m.settled && m.value.contains(-1.0316284534898774) && m.regions.len() == 2, "{m:?}");
    let m = g(ROSEN, "x y", &[(-2.0, 2.0), (-2.0, 2.0)]);
    assert!(m.settled && m.value.contains(0.0));
    // On the edge, one-dimensional, with a corner, and partly undefined
    let m = g("x", "x", &[(2.0, 3.0)]);
    assert!(m.settled && m.x == [2.0] && m.value.contains(2.0));
    let m = g("Abs[x - 1/3] + x/2", "x", &[(-1.0, 1.0)]);
    assert!(m.settled && (m.x[0] - 1.0 / 3.0).abs() < 1e-8);
    let m = g("Sqrt[x] + x", "x", &[(-1.0, 1.0)]);
    assert!(m.value.contains(0.0) && m.value.lo() >= -1e-6, "{m:?}");
    let m = g("Sin[x] + Sin[10 x/3]", "x", &[(2.7, 7.5)]);
    assert!(m.settled && (m.value.mid() + 1.899599349152114).abs() < 1e-8 && (m.x[0] - 5.145735).abs() < 1e-4);
    // A starved search still tells the truth.
    let p = Program::compile(&[w("(4 - 21/10 x^2 + x^4/3) x^2 + x y + (-4 + 4 y^2) y^2")], &vars("x y")).unwrap();
    let m = global::minimize(&p, &[Iv::new(-3.0, 3.0); 2], 1e-9, 3).unwrap();
    assert!(!m.settled && m.value.contains(-1.0316284534898774) && m.scope == Scope::BestFound);
    assert!(ask::minimize_in(&w("x"), &vars("x"), &[(0.0, f64::INFINITY)]).is_err());
    assert!(ask::minimize_in(&w("Sqrt[-1 - x^2]"), &vars("x"), &[(0.0, 1.0)]).is_err());
    let m = opt::multi_start(&|x| Program::compile(&[w("x^2 - 10 Cos[2 Pi x]")], &vars("x")).unwrap().grad(x), &[(-5.0, 4.0)], 20).unwrap();
    assert!(m.scope == Scope::BestFound && (m.value + 10.0).abs() < 1e-12 && m.status.why.contains("not proof"));
}
#[test]
fn nonlinear_fit_matches_nist_certified_values() {
    // NIST StRD "Misra1a"
    let y = [10.07, 14.73, 17.94, 23.93, 29.61, 35.18, 40.02, 44.82, 50.76, 55.05, 61.01, 66.40, 75.47, 81.78];
    let x = [77.6, 114.9, 141.1, 190.8, 239.9, 289.0, 332.8, 378.4, 434.8, 477.3, 536.8, 593.1, 689.1, 760.0];
    let d: Vec<Vec<f64>> = x.iter().zip(&y).map(|(x, y)| vec![*x, *y]).collect();
    for start in [[500.0, 1e-4], [250.0, 5e-4]] {
        let f = ask::fit(&w("a (1 - Exp[-b x])"), &vars("x"), &vars("a b"), &d, &start).unwrap();
        close(f.params[0] / 2.3894212918e2, 1.0, 1e-9);
        close(f.params[1] / 5.5015643181e-4, 1.0, 1e-9);
        close(f.sum_sq / 1.2455138894e-1, 1.0, 1e-9);
        let e = f.std_errors.unwrap();
        close(e[0] / 2.7070075241, 1.0, 1e-7);
        close(e[1] / 7.2668688436e-6, 1.0, 1e-7);
    }
    // Only the product a b matters: say so instead of inventing errors.
    let f = ask::fit(&w("a b x"), &vars("x"), &vars("a b"), &[vec![1.0, 2.0], vec![2.0, 4.0], vec![3.0, 6.1]], &[1.0, 1.0]).unwrap();
    assert!(f.std_errors.is_none() && f.status.why.contains("do not determine"));
    assert!(ask::fit(&w("a x + b"), &vars("x"), &vars("a b"), &[vec![1.0, 2.0]], &[1.0, 1.0]).is_err());
    let r = opt::levenberg_marquardt(&|p| (vec![p[0] - 3.0, 0.0], Mat::from_rows(&[vec![1.0], vec![0.0]]).unwrap()), &[0.0], 100).unwrap();
    close(r.params[0], 3.0, 1e-14);
}

fn lp(obj: &str, max: bool, cond: &str, v: &str, int: &str) -> ask::LpAnswer {
    let ints = if int.is_empty() { vec![] } else { vars(int) };
    ask::linear_program(&w(obj), max, &ws(cond), &vars(v), &ints).unwrap()
}
fn best(a: &ask::LpAnswer) -> (Vec<String>, String) {
    match &a.solved.outcome {
        Outcome::Optimal { x, value, .. } => (x.iter().map(|x| x.to_string()).collect(), value.to_string()),
        o => panic!("{o:?}"),
    }
}
#[test]
fn linear_programs() {
    let a = lp("3 x + 5 y", true, "x <= 4; 2 y <= 12; 3 x + 2 y <= 18; x >= 0; y >= 0", "x y", "");
    assert_eq!(best(&a), (vec!["2".into(), "6".into()], "36".into()));
    assert_eq!(a.solved.status.grade, Grade::Exact);
    // Shadow price of 3x + 2y <= 18 is 1; the other two are limits on single variables.
    assert!(matches!(&a.solved.outcome, Outcome::Optimal { dual, unique: true, .. } if dual[0] == Rat::one()));
    let a = lp("x + y", false, "x + 2 y >= 1; 3 x + y >= 1; x - y == 1/7", "x y", "");
    assert_eq!(best(&a).1, "5/7");
    assert!(matches!(lp("x", true, "x >= 1; x <= 0", "x", "").solved.outcome, Outcome::Infeasible { .. }));
    assert!(matches!(lp("x", true, "x + y >= 1; x + y <= 0", "x y", "").solved.outcome, Outcome::Infeasible { proof } if proof.len() == 2));
    assert!(matches!(lp("x + y", true, "x - y <= 3", "x y", "").solved.outcome, Outcome::Unbounded { .. }));
    // Equally good points are admitted; decimals are read as written.
    let a = lp("x + y", true, "x + y <= 0.3; x >= 0; y >= 0", "x y", "");
    assert!(matches!(&a.solved.outcome, Outcome::Optimal { unique: false, value, .. } if *value == Rat::frac(3, 10)));
    assert!(lp("x", true, "0 <= x < 5", "x", "").not_attained);
    // Whole numbers: rounding the fractional optimum (15/4, 9/4) would be wrong.
    let a = lp("5 x + 4 y", true, "6 x + 4 y <= 24; x + 2 y <= 6; x >= 0; y >= 0", "x y", "x y");
    assert_eq!(best(&a), (vec!["4".into(), "0".into()], "20".into()));
    assert!(matches!(lp("x", true, "2 x == 1; x >= 0; x <= 9", "x", "x").solved.outcome, Outcome::Infeasible { .. }));
    // Beale's example cycles under the plain rule.
    let a = lp("-3/4 a + 150 b - 1/50 c + 6 d", false, "1/4 a - 60 b - 1/25 c + 9 d <= 0; 1/2 a - 90 b - 1/50 c + 3 d <= 0; c <= 1; a >= 0; b >= 0; c >= 0; d >= 0", "a b c d", "");
    assert_eq!(best(&a).1, "-1/20");
    // Klee-Minty cube in 8 dimensions
    let n = 8;
    let rows = (0..n)
        .map(|i| Row { a: (0..n).map(|j| Rat::from(if j < i { 1i64 << (i - j + 1) } else { (i == j) as i64 })).collect(), rel: Rel::Le, b: Rat::from(5i64.pow(i as u32 + 1)) })
        .collect();
    let p = Problem::new(true, (0..n).map(|j| Rat::from(1i64 << (n - 1 - j))).collect(), rows);
    let s = lp::solve(&p, lp::WORK).unwrap();
    assert!(matches!(s.outcome, Outcome::Optimal { value, .. } if value == Rat::from(5i64.pow(8))));
    assert_eq!(lp::solve(&p, 10).unwrap_err().kind, Kind::Budget);
    // Certificates are independent of the solver: wrong multipliers prove nothing.
    assert!(lp::dual_bound(&p, &p.c, &vec![Rat::one(); n]).is_none());
    assert!(ask::linear_program(&w("x y"), true, &[], &vars("x y"), &[]).is_err());
    assert!(ask::linear_program(&w("x"), true, &ws("x != 3"), &vars("x"), &[]).is_err());
}
