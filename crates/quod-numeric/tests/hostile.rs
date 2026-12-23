//! Questions that once got a wrong or overconfident answer. Truths from mpmath (40 digits) or
//! by hand; each group says what used to go wrong.
#![allow(clippy::excessive_precision)]
use quod_expr::{parse, Expr};
use quod_num::Rat;
use quod_numeric::lp::Outcome;
use quod_numeric::opt::{Nature, Scope};
use quod_numeric::{ask, roots, Grade, Iv, Kind, Program};
use std::f64::consts::{FRAC_PI_2, PI};

fn w(s: &str) -> Expr {
    parse(s).unwrap()
}
fn ws(s: &str) -> Vec<Expr> {
    s.split(';').filter(|s| !s.trim().is_empty()).map(w).collect()
}
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a:?} vs {b:?}");
}
fn int(f: &str, a: &str, b: &str) -> quod_numeric::R<ask::Value> {
    ask::integrate(&w(f), &w("x"), &w(a), &w(b))
}
/// Right to the claimed error (doubled: it is an estimate), and the claim is useful.
fn int_is(f: &str, a: &str, b: &str, truth: f64) {
    let v = int(f, a, b).unwrap_or_else(|e| panic!("{f}: {e}"));
    assert!((v.value - truth).abs() <= 2.0 * v.error + 1e-15 * truth.abs(), "{f}: {v:?} but {truth:?}");
    assert!(v.error <= 1e-6 * truth.abs().max(1e-25), "{f}: {v:?}");
}

#[test]
fn nothing_hides_far_out_on_an_infinite_range() {
    // The range used to be cut at 1000 whatever its start: 1/x^2 from 5000 gave 0.001.
    int_is("1/x^2", "5000", "Infinity", 2e-4);
    int_is("1/x^2", "-Infinity", "-5000", 2e-4);
    int_is("1/x^2", "Infinity", "5000", -2e-4);
    int_is("Exp[-x^2/2]/Sqrt[2 Pi]", "10", "Infinity", 7.6198530241605260660e-24);
    int_is("Exp[-x]", "20", "Infinity", 2.0611536224385578280e-9);
    // Bumps far from the origin came back as 0 with error 0.
    let g = PI.sqrt();
    int_is("Exp[-(x-5000)^2]", "0", "Infinity", g);
    int_is("Exp[-(x-10^6)^2]", "-Infinity", "Infinity", g);
    int_is("Exp[-(x+10^8)^2]", "-Infinity", "0", g);
    int_is("Exp[-x] Log[x]", "0", "Infinity", -0.57721566490153286061);
    int_is("1/(Sqrt[x] (1+x))", "0", "Infinity", PI);
    int_is("Exp[-x] x^10", "0", "Infinity", 3628800.0);
    int_is("Erfc[x]", "0", "Infinity", 1.0 / g);
    // The lower limit is no exact decimal, which costs more digits than were admitted.
    int_is("1/(1+((x+3796000)/0.14)^2)", "-3795999.93", "Infinity", 0.15500082049117269);
    // Overflow inside the formula turned these divergent tails into silent zeros.
    for f in ["1/Sqrt[1+x^2]", "x^9/Sqrt[1+x^20]", "x^2/(1+x^3)", "1/(1+Abs[x])", "Sin[x]"] {
        assert!(int(f, "1", "Infinity").is_err(), "{f}");
    }
    assert!(int("1/Sqrt[1+x^2]", "10^200", "10^201").is_err());
    assert!(int("1/x^2", "Infinity", "Infinity").is_err());
}
#[test]
fn integrals_with_jumps_and_rounding_noise() {
    // The claimed error was a million times too small, or the question refused.
    int_is("Floor[1/x]", "1/10", "1", 1.9289682539682539683);
    int_is("Floor[x]", "0", "100", 4950.0);
    int_is("Mod[x,1]", "0", "10", 5.0);
    int_is("Sign[Sin[x]]", "0", "10", 4.0 * PI - 10.0);
    int_is("Floor[x] Exp[-x]", "0", "Infinity", 1.0 / 1f64.exp_m1());
    assert!(int("1/Floor[x]", "0", "2").is_err());
    // Cancellation in 1 - Cos[x] is part of the error now.
    int_is("(1-Cos[x])/x^2", "0", "1", 0.48638537623532273234);
}
#[test]
fn constants_are_real_and_defined() {
    let c = |s: &str| ask::constant(&w(s));
    for (s, t) in [
        ("ArcTan[-1,0]", PI),
        ("ArcTan[-1,1/10^20]", PI),
        ("Gamma[-3/2]", 2.3632718012073547031),
        ("Sinh[-705]", (-705f64).sinh()),
        ("Erfc[10]", 2.0884875837625447570e-45),
        ("Surd[-8,3]", -2.0),
        ("Cbrt[-27]", -3.0),
        ("ArcCot[-2]", -0.5f64.atan()),
        ("UnitStep[0]", 1.0),
    ] {
        let v = c(s).unwrap_or_else(|e| panic!("{s}: {e}"));
        let slack = 1e-15 * t.abs();
        assert!(v.lo() <= t + slack && v.hi() >= t - slack && v.width() <= 1e-9 * t.abs(), "{s}: {v:?}");
    }
    // 0.1 is one tenth, not the double next to it, so its limits cannot be a single double.
    let tenth = c("0.1").unwrap();
    assert!(tenth.lo() < 0.1 && tenth.hi() >= 0.1 && c("0.5").unwrap().width() == 0.0);
    assert!(c("0.1+0.2-0.3").unwrap().contains(0.0));
    for s in ["0^0", "Gamma[-2]", "ArcTan[0,0]", "Surd[-8,2]", "Surd[8,0]", "Sqrt[Sqrt[2]^2-2]", "Floor[Sqrt[2]^2]", "Exp[1000]/Exp[999]"] {
        assert!(c(s).is_err(), "{s}");
    }
    // 0^x is 0 for x > 0; its range over [0, 1] was called empty.
    let p = Program::compile(&ws("0^x"), &ws("x")).unwrap();
    assert!(p.eval_iv(&[Iv::new(0.0, 1.0)])[0].contains(0.0) && !p.eval_iv(&[Iv::new(0.0, 1.0)])[0].is_ok());
    assert!(p.eval_iv(&[Iv::ZERO])[0].is_empty() && p.eval1(&[0.0]).is_nan());
    // Too large is not the same as "not a real number".
    assert!(c("Exp[1000]/Exp[999]").unwrap_err().why.contains("too large"));
}
#[test]
fn newton_does_not_step_into_nothing() {
    // An all-NaN residual used to count as zero, so points outside the domain were "roots".
    let root = |f: &str, x: f64| ask::find_root(&ws(f), &ws("x"), &[x]);
    close(root("Sqrt[x-1]", 5.0).unwrap().x[0], 1.0, 1e-9);
    assert!(root("x^(1/3)", 1.0).is_ok_and(|r| (0.0..1e-9).contains(&r.x[0])));
    // From next to the top of the sine the first step goes to 1.6e16.
    assert!(root("Sin[x]", FRAC_PI_2).is_err());
    let r = root("(x-1)^3", 0.0).unwrap();
    assert!(r.status.grade == Grade::Estimate && r.status.why.contains("repeated root"));
    // The box around 2 Pi was [5.0, 7.6].
    let p = Program::compile(&ws("Tan[x]"), &ws("x")).unwrap();
    let r = roots::all_roots(&p, &[Iv::new(0.0, 10.0)], 20_000).unwrap();
    assert_eq!(r.roots.len(), 4);
    assert!(r.roots.iter().all(|c| c[0].width() < 1e-13));
}
#[test]
fn second_derivative_bounds_at_a_corner() {
    // The corner of Min has no second derivative; [200, 200] claimed one.
    let p = Program::compile(&ws("Min[x,-x]+100x^2"), &ws("x")).unwrap();
    assert!(!p.hessian_iv(&[Iv::new(-1e-3, 1e-3)])[0][0].is_ok());
    assert!(p.hessian_iv(&[Iv::new(0.5, 1.0)])[0][0].is_ok());
}
#[test]
fn a_low_point_is_not_always_a_minimum() {
    let min = |f: &str, x: f64| ask::minimize_from(&w(f), &ws("x"), &[x]);
    // These used to be "probably a local minimum" somewhere far out or next to a pole.
    for (f, x) in [("Exp[x]", 1.0), ("1/x", 1.0), ("1/x", -1.0), ("ArcTan[x]", 0.0), ("Log[x]", 1.0), ("Tan[x]", 1.0), ("x^3", 0.0)] {
        assert_eq!(min(f, x).unwrap_err().kind, Kind::NoAnswer, "{f}");
    }
    let flat = min("-Exp[-x^2]", 50.0).unwrap();
    assert!(flat.min.status.why.contains("flat"));
    assert_eq!(min("Sqrt[x]", 1.0).unwrap().min.x, [0.0]);
    let m = min("(x-3)^2", 0.0).unwrap();
    assert!(m.proof.is_some_and(|c| c.nature == Nature::Minimum) && m.min.scope == Scope::Local);
    // A pole is not a "work limit".
    let g = ask::minimize_in(&w("1/x"), &ws("x"), &[(-1.0, 1.0)]).unwrap();
    assert!(!g.settled && g.status.why.contains("fall forever"));
    // Squares that overflow are no measure of a fit.
    assert!(ask::fit(&w("a x"), &ws("x"), &ws("a"), &[vec![1.0, 1e200], vec![2.0, 2e200]], &[1.0]).is_err());
}

fn lp(max: bool, obj: &str, cond: &str, v: &str, int: &str) -> ask::LpAnswer {
    ask::linear_program(&w(obj), max, &ws(cond), &ws(v), &ws(int)).unwrap()
}
#[test]
fn strict_inequalities_are_strict() {
    // Contradictions through a strict sign were "optimal, as a limit".
    for (c, i) in [("x>1; x<1", ""), ("x>1; x<=1", ""), ("x>=0; x<0", ""), ("x<0; x>=0", "x"), ("x>5/2; x<27/10", "x"), ("2 x == 1", "x"), ("2<1", "")] {
        assert!(matches!(lp(false, "x", c, "x", i).solved.outcome, Outcome::Infeasible { .. }), "{c}");
    }
    assert!(matches!(lp(true, "y", "3 x - 3 y == 1", "x;y", "x;y").solved.outcome, Outcome::Infeasible { .. }));
    let case = |max, obj, c, v, i, value: Rat, limit| {
        let a = lp(max, obj, c, v, i);
        let Outcome::Optimal { value: got, .. } = &a.solved.outcome else { panic!("{c}: {a:?}") };
        assert!(*got == value && a.not_attained == limit, "{c}: {a:?}");
    };
    // The whole number below 3 is 2, not "3 as a limit".
    case(true, "x", "x<3", "x", "x", Rat::from(2), false);
    case(true, "x+y", "2x+4y<7; x>=0; y>=0", "x;y", "x;y", Rat::from(3), false);
    case(true, "x+y", "x+y<1; x>=0; y>=0", "x;y", "", Rat::one(), true);
    // Reached although a strict condition is around
    case(false, "x+y", "x+y<1; x>=0; y>=0", "x;y", "", Rat::zero(), false);
    case(true, "x+y", "x+y<3; x<=1; y<=1", "x;y", "", Rat::from(2), false);
    case(false, "x", "x>=0; y>x", "x;y", "", Rat::zero(), false);
    // The point then satisfies the strict condition itself.
    let Outcome::Optimal { x, .. } = lp(false, "x", "x>=0; y>x", "x;y", "").solved.outcome else { panic!() };
    assert!(x[1] > x[0]);
}
#[test]
fn a_shadow_price_for_every_condition() {
    let price = |a: &ask::LpAnswer| a.prices.iter().map(|p| p.1.to_string()).collect::<Vec<_>>();
    // One more unit of each limit: 36 -> 36, 39, 37
    let a = lp(true, "3 x + 5 y", "x <= 4; 2 y <= 12; 3 x + 2 y <= 18; x >= 0; y >= 0", "x;y", "");
    assert_eq!(price(&a), ["0", "3/2", "1", "0", "0"]);
    let a = lp(true, "3 x + 5 y", "x < 4; 12 > 2 y; 18 >= 3 x + 2 y", "x;y", "");
    // Adding to the right-hand side of a > takes room away.
    assert_eq!(price(&a), ["0", "-3/2", "-1"]);
    let a = lp(false, "10 x + y", "x + y >= 3; x - y >= 1; x >= 0; y >= 0", "x;y", "");
    assert_eq!(price(&a), ["11/2", "9/2", "0", "0"]);
    let a = lp(false, "x + 2 y", "x >= 1; y >= 2; y >= 1", "x;y", "");
    assert_eq!(price(&a), ["1", "2", "0"]);
    // Checked by solving again with the right-hand side moved
    let v = |b: &str| match lp(true, "3 x + 5 y", &format!("x <= 4; 2 y <= {b}; 3 x + 2 y <= 18"), "x;y", "").solved.outcome {
        Outcome::Optimal { value, .. } => value,
        o => panic!("{o:?}"),
    };
    assert_eq!(&v("13") - &v("12"), Rat::frac(3, 2));
}

fn ode(f: &str, y: &str, y0: &str, t0: f64, t1: f64) -> ask::OdeAnswer {
    ask::ode(&ws(f), &w("t"), &ws(y), t0, &ws(y0), t1, true).unwrap()
}
#[test]
fn pulses_are_not_stepped_over() {
    // The solver took y' = 0 for granted and reported 0, "agreeing to 1e-16".
    for (f, t1, truth) in [("Exp[-1000 (t-5)^2]", 10.0, 0.056049912163979287), ("Exp[-10^6 (t-500)^2]", 1000.0, 0.0017724538509055160)] {
        let r = ode(f, "y", "0", 0.0, t1);
        close(r.run.solution.y_end()[0], truth, 1e-9);
        assert_eq!(r.run.trusted_until, t1);
    }
    // Here only the looser of the two runs missed it, which looked like chaos.
    let r = ode("-3 y + Exp[-10000 (t-8.085)^2]", "y", "-1", 0.0, 20.0).run;
    assert_eq!(r.trusted_until, 20.0, "{}", r.status.why);
    // Backwards too
    close(ode("Exp[-1000 (t-5)^2]", "y", "0", 10.0, 0.0).run.solution.y_end()[0], -0.056049912163979287, 1e-9);
}
#[test]
fn where_the_equation_stops_deciding() {
    // y = 0 is one of many solutions, and was the only one mentioned.
    for f in ["2 Sqrt[Abs[y]]", "Sqrt[y]", "y^(1/3)"] {
        let r = ode(f, "y", "0", 0.0, 2.0).run;
        assert!(r.trusted_until < 1e-3 && r.status.why.contains("branch off"), "{f}: {}", r.status.why);
    }
    // Infinite sensitivity that pulls solutions together, or is passed at speed, is harmless.
    for (f, y0) in [("1 + Sqrt[Abs[y]]", "-1"), ("-Sqrt[Abs[y]] Sign[y]", "1"), ("Abs[y]", "-1")] {
        let r = ode(f, "y", y0, 0.0, 1.0).run;
        assert_eq!(r.trusted_until, 1.0, "{f}: {}", r.status.why);
    }
    // A pole on the way used to be jumped without a word: y = 1 - t is only an answer up to 1.
    let r = ode("-y/(1-t)", "y", "1", 0.0, 2.0).run;
    close(r.trusted_until, 1.0, 1e-3);
    assert!(r.status.why.contains("no value near t = 1.0"), "{}", r.status.why);
    // A jump in the formula is fine.
    let r = ode("Floor[t]", "y", "0", 0.0, 3.5).run;
    close(r.solution.y_end()[0], 4.5, 1e-6);
    assert_eq!(r.trusted_until, 3.5);
}
#[test]
fn trust_is_measured_fairly() {
    // A small unknown next to a large one: the pair (1e9 e^t, chaotic) must not hide the chaos.
    let r = ode("0;10(y-x);x(28-z)-y;x y-8/3 z", "b;x;y;z", "10^9;1;1;1", 0.0, 40.0).run;
    assert!(r.trusted_until < 35.0, "{}", r.trusted_until);
    // Stiff runs were distrusted because of their interpolation, not their values.
    let r = ode("-10^6 (y-Cos[t])", "y", "0", 0.0, 1.0).run;
    close(r.solution.y_end()[0], 0.54030314733795, 1e-7);
    assert_eq!(r.trusted_until, 1.0);
    let p = Program::compile(&ws("y; 1000 (1 - x^2) y - x"), &ws("t;x;y")).unwrap();
    assert_eq!(ask::ode_program(&p, 0.0, &[2.0, 0.0], 2000.0, &Default::default()).unwrap().trusted_until, 2000.0);
    // Both runs leave y = Sin[t] at once and grow like e^(1000 t), which hid their disagreement.
    let r = ode("1000 (y-Sin[t]) + Cos[t]", "y", "0", 0.0, 1.0).run;
    assert!(r.trusted_until < 0.06, "{}", r.trusted_until);
    // Decayed far below the tolerance: the report gives the absolute error.
    let r = ode("-y", "y", "1", 0.0, 50.0).run;
    assert!(r.end_error[0] < 1e-9 && r.status.why.contains("differ by at most"));
    // The length of the range is not the scale of the first step.
    let r = ode("y", "y", "1", 0.0, 1e300).run;
    close(r.solution.t_end(), 708.0, 3.0);
    assert!(r.status.why.contains("10^308"));
}
