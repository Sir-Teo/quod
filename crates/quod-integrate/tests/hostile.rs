//! Failures found by an adversarial pass, kept as tests. Every number is from mpmath
//! (25 digits, quadrature of the integrand split at its kinks), never from this crate.
use quod_expr::{parse, Expr};
use quod_integrate::{continuous_on, integrate, value, Antiderivative, Continuity, Outcome, Proof, DEFAULT_BUDGET};
use quod_num::Rat;

fn x() -> Expr {
    Expr::sym("x")
}
fn run(f: &str) -> Outcome {
    integrate(&parse(f).unwrap(), &x(), DEFAULT_BUDGET)
}
fn found(f: &str) -> Antiderivative {
    match run(f) {
        Outcome::Found(a) => a,
        r => panic!("{f}: {r:?}"),
    }
}
fn at(a: &Antiderivative, t: f64) -> f64 {
    value(&a.antiderivative, &[(x(), t)]).unwrap_or_else(|| panic!("{} at {t}", a.antiderivative))
}
fn on(a: &Antiderivative, l: (i64, i64), r: (i64, i64)) -> Continuity {
    continuous_on(&a.antiderivative, &x(), &Rat::frac(l.0, l.1), &Rat::frac(r.0, r.1))
}

/// |x - 100| and friends used to be answered with the sign that holds near zero, unconditionally.
#[test]
fn kinks_far_from_zero_and_fast_waves() {
    const T: &[(&str, f64, f64, f64)] = &[
        ("Sqrt[(x-100)^2]", 90.0, 120.0, 250.0),
        ("Abs[x-50]", 40.0, 70.0, 250.0),
        ("Abs[x^2-900]", 0.0, 40.0, 21333.333333333333),
        ("Sqrt[(x^2-2500)^2]", -60.0, 60.0, 177333.33333333333),
        ("Abs[x-200] x", 190.0, 220.0, 52333.333333333333),
        ("Abs[Abs[x]-3]", -4.0, 5.0, 11.5),
        ("Abs[x-1]+Abs[x-2]+Abs[x-3]", 0.0, 4.0, 14.0),
        ("Abs[x^3-8]", 0.0, 3.0, 20.25),
        ("Sqrt[x^2 (x-45)^2]", -1.0, 50.0, 15814.5),
        ("Abs[x-10^9]", 999999990.0, 1000000020.0, 250.0),
        ("Sqrt[(Log[x]-20)^2]/x", 1.0, 1e10, 204.57788692511076),
        ("Exp[-Abs[x]]", -1.0, 2.0, 1.496785275591945),
        ("1/(Abs[x]+Abs[x^2+2 x+10])", -2.0, 2.0, 0.33962739252040072),
        ("Sin[21 x]^2", 0.0, 1.0, 0.51091097080851945),
        ("Sin[50 x] Cos[3 x] x", 0.0, 1.0, 0.019318250234252567),
        ("Log[x^2]/Log[x]", 2.0, 3.0, 2.0),
        ("1/(5+4 Sin[x])", -20.0, 20.0, 13.186709379490271),
        ("Sin[x/7] Cos[x/11]", 0.0, 30.0, 10.050849211621965),
        ("Exp[100 x] Exp[-99 x]", 0.0, 1.0, 1.7182818284590452),
        ("Sec[40 x]^2", 0.0, 0.03, 0.064303790553157973),
        ("Exp[1000 x] x", 0.0, 0.01, 0.19823919215326045),
    ];
    for &(f, l, r, want) in T {
        let a = found(f);
        let got = at(&a, r) - at(&a, l);
        assert!((got - want).abs() < 1e-8 * (1.0 + want.abs()), "{f}: {got} not {want}, {}", a.antiderivative);
        assert!(a.jumps.is_empty(), "{f}: {:?}", a.jumps);
    }
}

/// log(x^2) = 2 log x in disguise is not a new function, and sin^2 + cos^2 - 1 is not a constant
/// to be divided by. These had false "theorems" of impossibility.
#[test]
fn disguised_dependence_is_not_denied() {
    for f in [
        "Log[x^2]/Log[x]", "Log[x,x^2]", "Log[x^2]^2/Log[x]", "(Log[x^2]-2 Log[x])/Log[x]", "(Sin[1]^2+Cos[1]^2-1)(1+x^4)^(1/4)", "Log[Exp[x]]/x", "Log[3^x 2^x] x",
        "Log[Exp[x] x]-x-Log[x]", "(2^(1/3) 4^(1/3)-2) Exp[x^3]", "Log[Exp[2x]] Log[Exp[x]]", "(Sqrt[x^2]-x)/Log[x]",
        "Exp[100 x]/(1+Exp[x])", "Exp[100 x] Exp[Exp[x]]", "(Sin[42 x]-2 Sin[21 x] Cos[21 x])/x", "Exp[65 I x]/Cos[65 x]",
    ] {
        assert!(!matches!(run(f), Outcome::NotElementary { .. }), "{f}");
    }
    for f in ["(Sin[1]^2+Cos[1]^2-1)(1+x^4)^(1/4)", "(Sin[a]^2+Cos[a]^2-1) Exp[x^2]", "((-1)^(2/3)-(-1)^(1/3)+1) Exp[x^2]"] {
        let a = found(f);
        assert!(a.antiderivative.is_int(0) && a.proof == Proof::Proved, "{f}: {a:?}");
    }
}

#[test]
fn undefined_integrands_are_refused() {
    for f in ["0/0", "0^0 x", "0 x/0", "(x-x)/(x-x)", "(x-x)^0", "x + 0/0", "0 Log[0]", "x Log[1-1]", "Tan[Pi/2] x", "x/Sin[Pi]", "x/(Sqrt[2]^2-2)", "1/Log[1]", "Log[1, x]"] {
        let r = run(f);
        assert!(matches!(&r, Outcome::GaveUp { reason } if reason.contains("undefined")), "{f}: {r:?}");
    }
}

/// Points where e^x buries everything else say nothing about the other side of x = 1000.
#[test]
fn unseen_sides_are_not_claimed() {
    for f in ["Abs[x-1000] Exp[x]", "Sqrt[(x-1000)^2] Exp[x]"] {
        if let Outcome::Found(a) = run(f) {
            assert!(a.proof == Proof::Proved || a.conditions.iter().any(|c| c.to_string() == "x < 1000"), "{f}: {a:?}");
        }
    }
}

/// Where the integrand is not real the answer must say which part of the line it is for.
#[test]
fn half_lines_are_conditions() {
    for (f, l, r, want) in [("(x^3)^(1/3)", 1.0, 2.0, 1.5), ("Sqrt[x^3]/x", 1.0, 4.0, 14.0 / 3.0), ("x^x (1+Log[x])+Abs[x]", 1.0, 2.0, 4.5), ("Sin[x] ArcTan[Sqrt[Sec[x] - 1]]", 0.0, 1.0, 0.2191592214911871)] {
        let a = found(f);
        assert!(!a.conditions.is_empty(), "{f}: {a:?}");
        assert!((at(&a, r) - at(&a, l) - want).abs() < 1e-9, "{f}: {a:?}");
    }
}

/// Every step between -7 and 7 is listed.
#[test]
fn steps_are_listed() {
    let pi = std::f64::consts::PI;
    for (f, t) in [("Sqrt[1+Sin[x]]", 1.5 * pi), ("Sqrt[1-Sin[x]]", pi / 2.0), ("Sqrt[1+Sin[2 x]]", 0.75 * pi), ("(Cos[x]^4)^(1/4)", pi / 2.0), ("Abs[Sin[x]]", pi)] {
        let a = found(f);
        let step = (at(&a, t + 1e-4) - at(&a, t - 1e-4)).abs() > 0.01;
        assert_eq!(step, a.jumps.iter().any(|j| (j - t).abs() < 1e-3), "{f}: {a:?}");
        if step {
            let c = on(&a, ((t * 1000.0) as i64 - 500, 1000), ((t * 1000.0) as i64 + 500, 1000));
            assert!(matches!(&c, Continuity::Breaks(v) if v.iter().any(|j| (j - t).abs() < 0.01)), "{f}: {c:?}");
        }
    }
}

#[test]
fn continuity_is_proved_or_not_claimed() {
    for (f, l, r) in [
        ("1/(2+Cos[x])", (-100, 1), (100, 1)), ("Sqrt[1+x^4]", (0, 1), (3, 1)), ("x Log[x]", (1, 9), (5, 1)), ("Sin[x]/x", (-3, 1), (4, 1)), ("Exp[x^2]", (-2, 1), (2, 1)),
        ("1/(x^3+1)", (0, 1), (9, 1)), ("Sqrt[x]", (0, 1), (4, 1)),
    ] {
        let a = match run(f) {
            Outcome::Found(a) | Outcome::NotElementary { special_form: Some(a), .. } => a,
            r => panic!("{f}: {r:?}"),
        };
        assert_eq!(on(&a, l, r), Continuity::Proved, "{f}: {}", a.antiderivative);
    }
    // a pole, a logarithm's edge, a tangent beyond the sampled range, a complex stretch
    for (f, l, r, t) in [("1/x^2", (-1, 1), (2, 1), 0.0), ("1/(x-1)", (0, 1), (3, 1), 1.0), ("Sec[x]^2", (100, 1), (103, 1), 102.10176124166829), ("Sqrt[1-x^2]", (0, 1), (2, 1), 1.0)] {
        let a = found(f);
        let c = on(&a, l, r);
        assert!(matches!(&c, Continuity::Breaks(v) if v.iter().any(|b| (b - t).abs() < 0.01)), "{f}: {c:?}");
    }
    // letters and sums over roots are never claimed
    let c = continuous_on(&parse("a x").unwrap(), &x(), &Rat::from(0), &Rat::from(1));
    assert!(matches!(c, Continuity::Unsettled(_)));
}

/// This one took half a minute, all of it in the check.
#[test]
fn long_root_sums_are_checked_quickly() {
    let t = std::time::Instant::now();
    for f in ["1/(x^59+x+1)", "1/(x^97-1)", "x^50/(x^101+3 x+5)"] {
        assert!(matches!(run(f), Outcome::Found(_)), "{f}");
    }
    assert!(t.elapsed().as_secs() < 30, "{:?}", t.elapsed());
}
