use quod_expr::{parse, Expr};
use quod_integrate::{diff, integrate, value, Antiderivative, Outcome, Proof, DEFAULT_BUDGET, SPECIAL};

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
/// (kind, integrand): E elementary, N not elementary, ? not settled.
fn corpus() -> Vec<(char, &'static str)> {
    let l = include_str!("corpus.txt").lines().filter_map(|l| l.split_once(" | ").filter(|p| p.0.len() == 1));
    l.map(|(k, f)| (k.chars().next().unwrap(), f)).collect()
}

/// Every line of the corpus on a small budget: nothing wrong, and most of it solved.
#[test]
fn corpus_has_no_wrong_answer() {
    let all = corpus();
    assert!(all.len() >= 480);
    let work = |odd: usize| {
        let (mut solved, mut denied) = (0, 0);
        for (_, (kind, f)) in corpus().into_iter().enumerate().filter(|p| p.0 % 2 == odd) {
            match integrate(&parse(f).unwrap(), &x(), 500_000) {
                Outcome::Found(a) => {
                    assert!(!(a.elementary && kind == 'N'), "{f} claimed elementary: {}", a.antiderivative);
                    solved += 1;
                }
                Outcome::NotElementary { reason, .. } => {
                    assert!(kind != 'E', "{f} wrongly denied: {reason}");
                    denied += 1;
                }
                Outcome::GaveUp { .. } => {}
            }
        }
        (solved, denied)
    };
    let h = std::thread::spawn(move || work(1));
    let (a, b) = work(0);
    let (c, d) = h.join().unwrap();
    println!("solved {} denied {} of {}", a + c, b + d, all.len());
    assert!(a + c >= 330 && b + d >= 70, "{} {}", a + c, b + d);
}

/// F(b) - F(a) against integrals computed by mpmath's quadrature (25 digits).
#[test]
fn definite_values() {
    const T: &[(&str, f64, f64, f64)] = &[
        ("1/(1+x^3)", 0.0, 2.0, 1.0900017302284605),
        ("1/(x^4+1)", 0.0, 1.0, 0.86697298733991104),
        ("(x^4-3*x^2+6)/(x^6-5*x^4+5*x^2+4)", 1.0, 2.0, 2.819842099193151),
        ("Sqrt[Tan[x]]", 0.1, 1.0, 0.70620130938868036),
        ("1/(x*Sqrt[1-x^2])", 0.25, 0.75, 1.2680716076716549),
        ("Sqrt[x^2+x+1]", 0.0, 3.0, 6.6429939471451628),
        ("1/(2+Cos[x])", 0.0, 3.0, 1.6726765374986524),
        ("Exp[2*x]*Sin[3*x]", 0.0, 1.0, 2.0792936613211628),
        ("ArcSin[x]^2", 0.0, 0.5, 0.043977521021127795),
        ("Log[x+Sqrt[x^2+1]]", 0.0, 2.0, 1.651202972857831),
        ("x*ArcTan[x]^2", 1.0, 2.0, 1.47684152696101),
        ("1/(x^2*Sqrt[x^2+4])", 1.0, 3.0, 0.25855438808628165),
        ("Sec[x]^3", 0.0, 1.0, 2.0543329332562487),
        ("(x-1)/((x+1)*Sqrt[x^3+x^2+x])", 1.0, 2.0, 0.065432194617975009),
        ("1/((x^2+1)*Sqrt[1-x^2])", 0.0, 0.5, 0.48416959165156248),
        ("Cosh[x]^2*Sinh[x]*x", 0.0, 1.0, 0.65266738973517713),
        ("Log[x]^3/x^2", 1.0, 4.0, 0.31315011258770084),
        ("(x-1)/Sqrt[x^4+x^2+1]*0+x^3/(x^4+1)^2", 0.0, 1.0, 0.125),
        ("1/(1+x^(1/3))", 1.0, 8.0, 2.7163953243244931),
    ];
    for (f, a, b, want) in T {
        let r = found(f);
        assert!(r.elementary, "{f}");
        assert!(!r.jumps.iter().any(|j| a < j && j < b), "{f} jumps: {}", r.antiderivative);
        // a removable singularity at an end point: step a little inside
        let at = |t: f64, s: f64| value(&r.antiderivative, &[(x(), t)]).or_else(|| value(&r.antiderivative, &[(x(), t + s)])).unwrap();
        let got = at(*b, -1e-9) - at(*a, 1e-9);
        assert!((got - want).abs() < 1e-7, "{f}: {got} {want} {}", r.antiderivative);
    }
}

#[test]
fn proofs_carry_reasons_and_special_forms() {
    for (f, head) in [
        ("Exp[x^2]", "Erfi"),
        ("Exp[-x^2]", "Erf"),
        ("Exp[x]/x", "ExpIntegralEi"),
        ("1/Log[x]", "LogIntegral"),
        ("Sin[x]/x", "SinIntegral"),
        ("Cos[x]/x", "CosIntegral"),
        ("Sin[x^2]", "FresnelS"),
        ("Cos[x^2]", "FresnelC"),
        ("Log[1-x]/x", "PolyLog"),
        ("x Tan[x]", "PolyLog"),
        ("1/Sqrt[1-x^4]", "EllipticF"),
        ("Sqrt[1+Sin[x]^2]", "EllipticE"),
        ("Exp[x^3]", "Gamma"),
        ("(1+x^3)^(1/4)", "Hypergeometric2F1"),
    ] {
        let Outcome::NotElementary { reason, special_form: Some(a) } = run(f) else { panic!("{f}: {:?}", run(f)) };
        assert!(reason.len() > 40 && !reason.contains('\u{1}'), "{f}: {reason}");
        assert!(a.antiderivative.any(&mut |t| t.head_name() == Some(head)), "{f}: {}", a.antiderivative);
        assert!(!a.elementary && SPECIAL.contains(&head));
    }
    for f in ["x^x", "1/Sqrt[1+x^3]", "Sqrt[x^3-x]", "Exp[Exp[x]]", "Exp[x] Log[x]", "Exp[x]/(1+x)", "Log[Log[x]]", "Exp[x^2]+x^3"] {
        assert!(matches!(run(f), Outcome::NotElementary { .. }), "{f}: {:?}", run(f));
    }
}

/// Integrands that look like the impossible ones and are not.
#[test]
fn lookalikes_are_not_denied() {
    for f in [
        "x Exp[x^2]",
        "(1+2 x^2) Exp[x^2]",
        "Exp[x] (1/x - 1/x^2)",
        "Exp[x+Exp[x]]",
        "1/(x Log[x])",
        "1/Log[x] - 1/Log[x]^2",
        "Sin[x]/x^2 - Cos[x]/x",
        "Exp[x] (Log[x] + 1/x)",
        "x^x (1 + Log[x])",
        "x^2/Sqrt[1+x^3]",
        "x/Sqrt[1-x^4]",
        "x/Sqrt[1+x^4]",
        "(3 x^2-1)/Sqrt[x^3-x]",
        "(x^2-1)/((x^2+1) Sqrt[1+x^4])",
        "2 x Cos[x^2]",
        "Log[x]/x",
        "Cos[Log[x]]",
        "Exp[Sqrt[x]]",
        "Tan[x] + x Sec[x]^2",
        "(1-x^3)^(-1/3)",
        "Exp[-1/x]/x^2",
    ] {
        let a = found(f);
        assert!(a.elementary, "{f}: {}", a.antiderivative);
    }
}

/// Differentiate random elementary functions: the derivative has an elementary integral by
/// construction, so NotElementary would be a false theorem.
fn derivatives_never_denied(n: usize, seed: u64, budget: u64, curves: bool) -> (usize, usize) {
    let mut s = seed;
    let mut r = move |k: u64| {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) % k
    };
    fn gen(r: &mut dyn FnMut(u64) -> u64, d: u64) -> String {
        if d == 0 || r(5) == 0 {
            return match r(4) {
                0 => format!("({} + x)", 1 + r(4)),
                1 => format!("({} x)", 1 + r(3)),
                2 => format!("(x^2 + {})", 1 + r(3)),
                _ => "x".into(),
            };
        }
        let a = gen(r, d - 1);
        match r(12) {
            0 => format!("Exp[{a}]"),
            1 => format!("Log[{a}]"),
            2 => format!("Sin[{a}]"),
            3 => format!("Cos[{a}]"),
            4 => format!("ArcTan[{a}]"),
            5 => format!("Sqrt[{a}]"),
            6 => format!("1/({a})"),
            7 => format!("({a})^2"),
            8 | 9 => format!("({a} + {})", gen(r, d - 1)),
            _ => format!("({a} * {})", gen(r, d - 1)),
        }
    }
    // r1 y + c Log[A + B y] and friends on y^2 = p of degree 3 or 4, or with an exponential
    let curve = |r: &mut dyn FnMut(u64) -> u64| {
        let mut p = |d: u64| (0..=d).map(|k| format!("({}) x^{k}", r(7) as i64 - 3)).collect::<Vec<_>>().join("+");
        let (a, b, c, d, e) = (p(1), p(2), p(3), p(1), p(4));
        match (a.len() + b.len() + r(5) as usize) % 5 {
            0 => format!("({a})/({b}) Sqrt[{c}] + Log[({d}) + 2 Sqrt[{c}]]"),
            1 => format!("({a}) Sqrt[{e}]/x + ArcTan[({d})/Sqrt[{e}]]"),
            2 => format!("({a})/({b}) Exp[({c})/(x+1)] + Log[{b}]"),
            3 => format!("({a}) Log[{b}]/x + Log[{b}]^2 + ({d})/Log[x]"),
            _ => format!("Log[({d}) + Sqrt[{c}]] ({a}) + Sqrt[{c}]/({b})"),
        }
    };
    let (mut ok, mut seen) = (0, 0);
    while seen < n {
        let src = if curves { curve(&mut r) } else { gen(&mut r, 3) };
        let f = diff(&quod_integrate::canon(&parse(&src).unwrap()), &x()).unwrap();
        if !f.contains(&x()) || f.any(&mut |t| t.args_of("Power").is_some_and(|a| a[0].is_int(0))) {
            continue;
        }
        seen += 1;
        match integrate(&f, &x(), budget) {
            Outcome::Found(_) => ok += 1,
            Outcome::NotElementary { reason, .. } => panic!("{f} = D[{src}] denied: {reason}"),
            Outcome::GaveUp { reason } => println!("open: D[{src}] = {f}: {reason}"),
        }
    }
    (ok, seen)
}
#[test]
fn random_derivatives() {
    let (ok, n) = derivatives_never_denied(60, 0x1234_5678_9abc_def1, 1_000_000, false);
    assert!(ok * 10 >= n * 9, "{ok} of {n}");
}
#[test]
#[ignore]
fn random_derivatives_long() {
    let seed = std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(99);
    println!("{:?}", derivatives_never_denied(400, seed, 6_000_000, std::env::var("CURVES").is_ok()));
}

#[test]
fn hostile_input_is_refused_not_fatal() {
    let gave = |f: &str| {
        let t = std::time::Instant::now();
        let r = integrate(&parse(f).unwrap(), &x(), 2_000_000);
        assert!(t.elapsed().as_secs() < 20, "{f} took {:?}", t.elapsed());
        r
    };
    for f in ["0.5 x", "x + Infinity", "{x, 1}", "x == 1", "1/(x - x)", "Log[0] x", "True", "\"x\" x", "Foo[x]", "Abs[Foo[x]] + x", "x[2]", "Floor[x]", "Sin[x, 2]", "Exp[]", "0^x/0"] {
        let r = gave(f);
        assert!(matches!(&r, Outcome::GaveUp { reason } if reason.len() > 20), "{f}: {r:?}");
    }
    // huge or deep input must come back, whatever the answer
    let deep = format!("{}x{}", "Sin[".repeat(60), "]".repeat(60));
    let nest = format!("{}x{}", "Sqrt[1+".repeat(40), "]".repeat(40));
    let wide = (1..200).map(|k| format!("Sin[{k} x]/x^{k}")).collect::<Vec<_>>().join("+");
    let sum = (1..60).map(|k| format!("1/(x+{k})")).collect::<Vec<_>>().join("+");
    for f in [&deep, &nest, &wide, &sum] {
        gave(f);
    }
    let mut tower = x();
    for _ in 0..1500 {
        tower = Expr::call("Sin", vec![tower]);
    }
    assert!(matches!(integrate(&tower, &x(), DEFAULT_BUDGET), Outcome::GaveUp { .. }));
    for f in ["x^(10^9)", "(1+x)^(10^6)", "(1+x)^(-300)", "Sin[x]^300", "Exp[x^50]", "(x^200+x+1)^-1", "x^(10^30)", "Exp[10^40 x]", "(x^2+1)^(1/1000)", "1/(x^97-1)", "Tan[x]^90", "Log[x]^80"] {
        gave(f);
    }
    // not a variable
    for v in ["Pi", "E", "I"] {
        assert!(matches!(integrate(&parse("x").unwrap(), &Expr::sym(v), DEFAULT_BUDGET), Outcome::GaveUp { .. }));
    }
    assert!(matches!(integrate(&parse("x").unwrap(), &parse("x+1").unwrap(), DEFAULT_BUDGET), Outcome::GaveUp { .. }));
}

#[test]
fn zero_budget_gives_up() {
    for b in [0, 1, 10, 100, 1000] {
        let r = integrate(&parse("Exp[x] Sin[x]/(1+x^2) + Sqrt[Tan[x]]").unwrap(), &x(), b);
        assert!(!matches!(r, Outcome::Found(_)), "{b}");
    }
}

#[test]
fn constants_and_other_letters() {
    let a = integrate(&parse("a t").unwrap(), &Expr::sym("t"), DEFAULT_BUDGET);
    let Outcome::Found(a) = a else { panic!() };
    assert_eq!(a.antiderivative.to_string(), "a*t^2/2");
    assert_eq!(found("7").antiderivative.to_string(), "7*x");
    assert_eq!(found("0").antiderivative.to_string(), "0");
    assert_eq!(found("Sin[3]").proof, Proof::Proved);
    let p = found("1/(a x^2 + b x + c)");
    assert!(p.proof.is_proof() && p.conditions.len() == 1, "{p:?}");
    // the method line never uses a letter the integrand has already
    assert!(!found("Sin[Sqrt[x]] u").method.contains("u ="));
    // generic exponent: the exception is a condition
    let p = found("x^n");
    assert!(p.conditions.iter().any(|c| c.head_name() == Some("Unequal")), "{p:?}");
}

/// Answers valid on part of the line say so; answers with jumps list them.
#[test]
fn regions_and_jumps_are_reported() {
    let a = found("Sqrt[1+Cos[x]]");
    let step = |t: f64| (value(&a.antiderivative, &[(x(), t + 1e-6)]).unwrap() - value(&a.antiderivative, &[(x(), t - 1e-6)]).unwrap()).abs();
    let pi = std::f64::consts::PI;
    assert_eq!(step(pi) > 0.1, a.jumps.iter().any(|t| (t - pi).abs() < 1e-3), "{a:?}");
    let a = found("1/(2+Cos[x])");
    let j = |t: f64| value(&a.antiderivative, &[(x(), t)]).unwrap();
    // increasing integrand: either continuous across Pi or the jump is listed
    assert!(j(3.2) > j(3.1) || a.jumps.iter().any(|t| (t - std::f64::consts::PI).abs() < 0.01), "{a:?}");
}
