//! Compiled formulas: values, slopes, bounds, cases, and holes that must not be filled.
use quod_code::*;
use quod_expr::{parse, Expr};
use quod_num::{c64, ComplexBall, Iv, RealBall, C64};
use std::sync::{Arc, OnceLock};

fn program(s: &str) -> Program {
    compile(&[parse(s).unwrap()], &[Expr::sym("x")], &known).unwrap_or_else(|e| panic!("{s}: {e}"))
}
/// `x^n`, standing for `BesselJ[n, x]`: two arguments and a slope in the second only.
struct Two;
impl Numeric for Two {
    fn name(&self) -> &str {
        "Two"
    }
    fn real(&self, x: &[f64]) -> f64 {
        if x[1] == 0.0 && x[0] > 0.0 { 0.0 } else { quod_code::nonzero(x[1].powf(x[0])) }
    }
    fn partial(&self, k: usize) -> Option<Shared> {
        static P: OnceLock<Shared> = OnceLock::new();
        (k == 1).then(|| P.get_or_init(|| Arc::new(compile(&[parse("n Two[n-1,x]").unwrap()], &[Expr::sym("n"), Expr::sym("x")], &known).unwrap())).clone())
    }
}
/// A function made while the program runs.
struct Table(Vec<f64>);
impl Numeric for Table {
    fn name(&self) -> &str {
        "Table"
    }
    fn real(&self, x: &[f64]) -> f64 {
        let k = x[0].floor() as usize;
        if k + 1 >= self.0.len() { f64::NAN } else { self.0[k] + (x[0] - k as f64) * (self.0[k + 1] - self.0[k]) }
    }
}
fn known(h: &Expr, n: usize) -> Option<Func> {
    match n {
        2 if h.is_sym("Two") => Some(Func::Known(&Two)),
        1 if h.head().is_sym("Interp") => Some(Func::Made(Arc::new(Table(vec![0.0, 1.0, 4.0, 9.0])))),
        _ => standard(h, n),
    }
}
const FORMULAS: &[&str] = &[
    "Exp[x^2]+Log[x^2]", "Pi x+E", "E^x", "x^(1/3)", "x^x", "Sqrt[x]", "Sin[x]Cos[x]", "Max[x,1,x^2]", "Min[x,1]", "Abs[x-1]", "If[x<1/2,x,1-x]", "2^x", "Log[x]/Log[2]", "x-1/x",
    "If[1/4<x<=1/2||x>=1,3,4]", "If[!(x==1/2),Sin[x],7]", "x^0", "EulerGamma x+Catalan GoldenRatio Degree", "x^-3",
];
#[test]
fn every_kind_of_number_agrees() {
    for s in FORMULAS {
        let p = program(s);
        for x in [0.25, 0.3, 0.7, 1.9, 5.5] {
            let v = p.run(&[x]).unwrap()[0];
            let z = p.run(&[C64::from(x)]).unwrap()[0];
            assert!((z.re - v).abs() <= 1e-13 * (1.0 + v.abs()) && z.im == 0.0, "{s} at {x}: {v} {z}");
            let b = p.run(&[RealBall::f64(x)]).unwrap()[0].clone();
            let i = p.run(&[Iv::from(x)]).unwrap()[0];
            let w = p.run(&[ComplexBall::from(RealBall::f64(x))]).unwrap()[0].clone();
            assert!((b.to_f64() - v).abs() <= 1e-13 * (1.0 + v.abs()), "{s} at {x}");
            assert!((w.to_f64().0 - v).abs() <= 1e-13 * (1.0 + v.abs()), "{s} at {x}");
            let (lo, hi) = b.bounds().unwrap();
            assert!(i.lo() <= hi.to_f64() && lo.to_f64() <= i.hi() && i.width() <= 1e-12 * (1.0 + v.abs()), "{s} at {x}: {i} does not meet the ball");
        }
    }
}
#[test]
fn slopes_agree_with_differences() {
    for s in FORMULAS {
        let p = program(s);
        for x in [0.3, 0.7, 1.9] {
            let d = p.run(&[Dual(x, 1.0)]).unwrap()[0].1;
            let f = |x: f64| p.run(&[x]).unwrap()[0];
            assert!((d - (f(x + 1e-6) - f(x - 1e-6)) / 2e-6).abs() < 1e-5 * (1.0 + d.abs()), "{s} at {x}: {d}");
        }
    }
    let d = program("Two[3,x]+Exp[2x]").run(&[Dual(2.0f64, 1.0)]).unwrap()[0].clone();
    assert!((d.0 - 8.0 - 4f64.exp()).abs() < 1e-12 && (d.1 - 12.0 - 2.0 * 4f64.exp()).abs() < 1e-9, "{d:?}");
    // The slope of a slope.
    let d = program("x^3").run(&[Dual(Dual(2.0f64, 1.0), Dual(1.0, 0.0))]).unwrap()[0].clone();
    assert_eq!((d.0 .0, d.0 .1, d.1 .1), (8.0, 12.0, 12.0));
}
#[test]
fn holes_stay_holes() {
    for (s, x) in [("1/x", 0.0), ("Log[x]", 0.0), ("Log[x]", -1.0), ("x^0", 0.0), ("0.^x", 0.0), ("x^x", 0.0), ("x^(1/2)", -1.0), ("x*10.^300", 1e300), ("Exp[x]", 1000.0), ("1/Exp[-x]", 1000.0), ("Interp[1][x]", 9.0)] {
        assert_eq!(program(s).run(&[x]), None, "{s} at {x}");
        if s != "Interp[1][x]" && !s.contains("10.") && !s.contains("Exp") {
            assert!(program(s).run(&[Iv::from(x)]).is_none() && program(s).run(&[RealBall::f64(x)]).is_none(), "{s} at {x}");
        }
    }
    assert_eq!(program("1/x").run(&[Iv::new(-1.0, 1.0)]), None);
    // Corners and jumps have no slope; next to them there is one.
    for s in ["Abs[x]", "Max[x,0]", "If[x>0,1/x,0]"] {
        assert_eq!(program(s).run(&[Dual(0.0f64, 1.0)]), None, "{s}");
        assert!(program(s).run(&[Dual(0.5f64, 1.0)]).is_some(), "{s}");
    }
    // What is too small for a machine number is not 0. Bounds can tell.
    for (s, x) in [("Exp[x]", -1000.0), ("Exp[x]", -745.0), ("1/Exp[x]", -1000.0), ("E^(-x^2)", 40.0), ("x*x", 1e-200), ("x^2", 1e-200), ("x^-2", 1e200), ("x^3.5", 1e-100), ("x/10^400", 1.0), ("1/x", 1.7e308), ("Exp[-x]*Exp[x-1]", 750.0)] {
        assert_eq!(program(s).run(&[x]), None, "{s} at {x}");
        assert_eq!(program(s).run(&[C64::from(x)]), None, "{s} at {x}");
        assert!(program(s).run(&[RealBall::f64(x)]).is_some_and(|b| b[0].sign() == Some(1)), "{s} at {x}");
    }
    assert_eq!(program("x*x").run(&[c64(1e-200, 1e-200)]), None);
    // The same results where they are 0 or not small.
    for s in ["Sin[x]", "x*x", "x^3.5", "0*Exp[x]", "Exp[x]-1", "Log[1+x]", "Cos[x]-1", "x/10^300"] {
        assert_eq!(program(s).run(&[0.0]), Some(vec![0.0]), "{s}");
        assert_eq!(program(s).run(&[c64(0.0, 0.0)]), Some(vec![c64(0.0, 0.0)]), "{s}");
    }
    // A hole in the branch that is not taken does no harm.
    assert_eq!(program("If[x>0,1/x,0]").run(&[0.0f64]).unwrap()[0], 0.0);
    // No bounds are known: refused, not guessed.
    assert!(program("Two[2,x]").run(&[Iv::new(0.0, 1.0)]).is_none());
}
#[test]
fn cases_and_made_functions() {
    let q = program("If[x<1/2,x,1-x]");
    let v = q.run(&[Iv::new(0.25, 0.75)]).unwrap()[0];
    assert!(v.lo() <= 0.25 && v.hi() >= 0.75 && q.has_cases());
    assert_eq!(program("Interp[1][x]").run(&[1.5f64]).unwrap()[0], 2.5);
    assert_eq!(program("I x").run(&[c64(0.0, 1.0)]).unwrap()[0], c64(-1.0, 0.0));
    let z = program("x^(1/3)").run(&[c64(-8.0, 0.0)]).unwrap()[0];
    assert!((z.re - 1.0).abs() < 1e-14 && (z.im - 3f64.sqrt()).abs() < 1e-14);
    assert_eq!(compile(&[parse("1+Foo[x]").unwrap()], &[Expr::sym("x")], &standard).unwrap_err().to_string(), "Foo[x]");
}
#[test]
fn shared_parts_and_many_constants() {
    let p = program("Exp[x^2]+Log[x^2]");
    assert_eq!(p.len(), 5, "x^2 is computed once");
    // Used to compare each constant with all others.
    let sum = Expr::call("Plus", (1..100_000).map(|k| Expr::fn2(quod_expr::sym::TIMES, Expr::frac(k, 100_003), Expr::sym("x"))).collect());
    let t = std::time::Instant::now();
    let p = compile(&[sum], &[Expr::sym("x")], &standard).unwrap();
    assert!((p.run(&[1.0]).unwrap()[0] - 99_999.0 * 50_000.0 / 100_003.0).abs() < 1e-4);
    assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
}
