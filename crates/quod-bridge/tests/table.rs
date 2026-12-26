//! The table checks itself: what an entry says about its function must agree with what the function does.
use quod_code::Program;
use quod_expr::{parse, Expr};
use quod_kernel::{Function, Kernel, Registry};
use quod_num::work::{self, Limits};
use quod_num::{Iv, Rat, RealBall};
use std::sync::{Arc, LazyLock};

static TABLE: LazyLock<Arc<Registry>> = LazyLock::new(|| quod_bridge::registry(&[]).unwrap());
fn entries() -> Vec<&'static Function> {
    quod_kernel::PACKAGES.iter().chain(quod_bridge::PACKAGES).flat_map(|p| p.functions).collect()
}
fn close(a: &Expr, b: &Expr) -> bool {
    let number = |e: &Expr| e.as_real().or(e.as_rat().map(|r| r.to_f64()));
    match (number(a), number(b)) {
        (Some(x), Some(y)) => (a.flags() | b.flags()) & quod_expr::flag::INEXACT != 0 && (x - y).abs() <= 1e-12 * y.abs(),
        _ => a.head() == b.head() && a.len() == b.len() && !a.is_atom() && a.args().iter().zip(b.args().iter()).all(|(x, y)| x == y || close(x, y)),
    }
}
/// Numbers with short and long names, both signs, whole, half and otherwise.
fn numbers() -> Vec<Rat> {
    [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (3, 1), (1, 2), (-1, 2), (3, 2), (-5, 2), (1, 3), (-2, 7), (17, 8), (-31, 10), (23, 5), (9, 1)].iter().map(|&(a, b)| Rat::frac(a, b)).collect()
}
/// Every choice of `n` of them, thinned out to a hundred or so.
fn choices(n: usize) -> Vec<Vec<Rat>> {
    let mut x = numbers();
    if n == 1 {
        // Some functions are real between 0 and 1 only.
        x.extend([(3, 4), (1, 5), (5, 7)].iter().map(|&(a, b)| Rat::frac(a, b)));
    }
    let total = x.len().pow(n as u32);
    let step = if total <= 100 { 1 } else { total / 100 | 1 };
    (0..total).step_by(step).map(|mut k| (0..n).map(|_| { let r = x[k % x.len()].clone(); k /= x.len(); r }).collect()).collect()
}
/// `f` at `bits` of precision, as long as it takes little work: these tests want many points, not hard ones.
fn quick<T>(bits: u32, f: impl FnOnce() -> Option<T>) -> Option<T> {
    let r = work::within(Limits { units: Some(3_000_000), ..Default::default() }, || work::with_prec(bits, f));
    r.value.filter(|_| r.why.is_none())
}
fn body(rule: &str, n: usize) -> (Expr, Vec<Expr>) {
    let v: Vec<Expr> = (1..=n).map(|k| Expr::sym(&format!("x{k}"))).collect();
    let call = Expr::apply(parse(rule).unwrap_or_else(|e| panic!("{rule}: {}", e.msg)), v.clone());
    // Beta reduction by hand: the arguments are names.
    let slots = |t: &Expr| t.args_of("Slot").and_then(|s| Some(v[usize::try_from(s.first()?.as_i64()?).ok()? - 1].clone()));
    (call.head().args()[0].rebuild_with(&slots, &mut |t| t), v)
}
/// How many arguments the numeric form is asked about: all it takes, up to four.
fn arities(f: &Function) -> Vec<usize> {
    let (lo, hi) = f.arity();
    (lo.max(1)..=hi.min(4)).filter(|n| TABLE.numeric(&Expr::sym(f.name()), *n).is_some()).collect()
}
fn on_a_big_stack(f: fn()) {
    std::thread::Builder::new().stack_size(1 << 28).spawn(f).unwrap().join().unwrap()
}
#[test]
fn examples() {
    on_a_big_stack(|| {
        let mut bad = vec![];
        // One that the kernel has a function of the same name for is only asked where that has nothing to say.
        for f in entries().into_iter().filter(|f| TABLE.get(quod_expr::Sym::new(f.name())).is_some_and(|g| g.usage() == f.usage())) {
            for (q, a) in f.shown() {
                // Inputs of one line each; the last one is the example.
                let ask = |s: &str| {
                    let mut k = Kernel::new(TABLE.clone());
                    let mut r = Err("nothing asked".to_string());
                    for l in s.lines() {
                        r = k.input(l).and_then(|r| r.value().cloned().map_err(|e| e.text.clone()));
                    }
                    r
                };
                match (ask(q), ask(a)) {
                    (Ok(x), Ok(y)) if x == y || close(&x, &y) => {}
                    (x, y) => bad.push(format!("{q} is {}, not {}", x.map_or_else(|e| e, |e| e.to_string()), y.map_or_else(|e| e, |e| e.to_string()))),
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    });
}
#[test]
fn every_function_has_an_example_or_a_reason() {
    // Decimals and pictures are compared elsewhere; the others stand for themselves.
    let without = ["NIntegrate", "NSolve", "FindRoot", "Series", "Eigenvectors", "Eigensystem", "Plot", "RandomInteger", "RandomReal", "PhysicalConstant"];
    for f in quod_bridge::PACKAGES.iter().flat_map(|p| p.functions) {
        assert!(!f.shown().is_empty() || f.is_inert() || without.contains(&f.name()), "{} has no example", f.name());
        assert!(!f.usage().is_empty(), "{} has no usage", f.name());
    }
}
/// What the evaluator that the kernel took over from could be asked: names, fewest and most arguments, 9 for any number.
#[rustfmt::skip]
const BEFORE: &[(&str, usize, usize)] = &[
    ("Sin Cos Tan Cot Sec Csc ArcSin ArcCos Sinh Cosh Tanh ArcSinh ArcCosh ArcTanh Exp Sqrt Cbrt Abs Sign IntegerPart FractionalPart Factorial Re Im Conjugate Arg Minus", 1, 1),
    ("ArcTan Log Floor Ceiling Round Gamma Fibonacci Erf", 1, 2),
    ("Binomial Subtract Divide Divisible", 2, 2),
    ("Assuming", 2, 2),
    ("Mod Quotient", 2, 3),
    ("PowerMod", 3, 3),
    ("Plus Times GCD LCM Max Min", 0, 9),
    ("Power", 2, 9),
    ("Piecewise", 1, 2),
    ("UnitStep", 1, 9),
    ("Boole", 1, 1),
    ("D Integrate Sum Product NIntegrate Table Do", 2, 9),
    ("Limit Solve NSolve Roots Reduce Simplify FullSimplify Expand ExpandAll Factor Series N Apart", 1, 3),
    ("DSolve Coefficient", 2, 3),
    ("FindRoot CoefficientList Exponent", 2, 2),
    ("GroebnerBasis Collect", 2, 3),
    ("Plot", 2, 9),
    ("PolynomialGCD PolynomialLCM", 2, 9),
    ("PolynomialQuotient PolynomialRemainder", 2, 3),
    ("TangentLine", 3, 3),
    ("Together Cancel TrigExpand TrigReduce TrigFactor Numerator Denominator Normal Det Inverse RowReduce MatrixRank NullSpace Tr IdentityMatrix DiagonalMatrix", 1, 1),
    ("Eigenvalues Eigenvectors Eigensystem FunctionDomain", 1, 2),
    ("FactorInteger EulerPhi MoebiusMu Prime PrimePi Divisors Mean Median Variance StandardDeviation Total", 1, 2),
    ("CharacteristicPolynomial MatrixPower LinearSolve Cross DivisorSigma", 2, 2),
    ("NextPrime Transpose Norm Rationalize FromDigits", 1, 2),
    ("IntegerDigits", 1, 3),
    ("List Sequence Hold Alternatives And Or SameQ UnsameQ CompoundExpression Print StringJoin Join Union Clear Dot Which", 0, 9),
    ("Equal Unequal Less Greater LessEqual GreaterEqual Intersection Complement Part Derivative Switch", 1, 9),
    ("Rule RuleDelayed Set SetDelayed AddTo SubtractFrom TimesBy DivideBy Pattern Condition PatternTest ReplaceAll ReplaceRepeated MatchQ MemberQ FreeQ MapApply MapIndexed Take Drop Append Prepend ConstantArray Position Module With Block", 2, 2),
    ("MapThread Array GroupBy MaximalBy MinimalBy", 2, 3),
    ("SortBy Tuples", 1, 2),
    ("Integer Real Rational Complex String Symbol All Automatic None Direction FromAbove FromBelow", 0, 9),
    ("Not Increment Decrement HoldForm ReleaseHold Evaluate Identity HoldPattern Verbatim Length Rest Most Reverse Accumulate Head StringLength ToString StringReverse ToUpperCase ToLowerCase Characters ToExpression IntegerQ NumberQ NumericQ ListQ AtomQ StringQ EvenQ OddQ PrimeQ Positive Negative C Counts", 1, 1),
    ("If", 2, 4),
    ("While Optional Except Sort First Last Flatten DeleteDuplicates Tally Differences Permutations Subsets Throw", 1, 2),
    ("Cases Count DeleteCases Map Apply Select Fold FoldList FixedPoint Range Catch Function", 1, 3),
    ("Nest NestList", 3, 3),
    ("NestWhile", 3, 6),
    ("For", 3, 4),
    ("Partition", 2, 4),
    ("O", 1, 2),
    ("Return Out Slot SlotSequence Blank BlankSequence BlankNullSequence", 0, 1),
    ("Break Continue", 0, 0),
    ("RandomInteger RandomReal", 0, 2),
];
/// Nothing of it is lost. Fewer numbers of arguments are taken only where it did not look at the others, which is worse than
/// saying so, or left the call as it was.
#[test]
fn nothing_that_could_be_asked_is_lost() {
    let all = entries();
    let mut bad = vec![];
    for (name, lo, hi) in BEFORE.iter().flat_map(|(ns, lo, hi)| ns.split(' ').map(move |n| (n, *lo, *hi))) {
        let ours: Vec<(usize, usize)> = all.iter().filter(|f| f.name() == name).map(|f| f.arity()).collect();
        let lost: Vec<usize> = (lo..=hi.min(lo + 4)).filter(|n| !ours.iter().any(|a| a.0 <= *n && *n <= a.1)).collect();
        let ignored = ["Eigenvalues", "Eigenvectors", "Eigensystem", "FactorInteger", "EulerPhi", "MoebiusMu", "Divisors", "DeleteDuplicates", "Transpose", "N", "Expand", "ExpandAll", "Factor", "Apart", "DSolve", "Series", "Plot", "Catch", "Throw",
            // It took these and left them as they were; the division guessed the variable.
            "Mean", "Median", "Variance", "StandardDeviation", "Switch", "MapThread", "SortBy", "Map", "Apply", "Select", "Fold", "FoldList", "FixedPoint", "PolynomialQuotient", "PolynomialRemainder", "Fibonacci", "Prime", "PrimePi"];
        if !lost.is_empty() && !(ignored.contains(&name) && !ours.is_empty()) {
            bad.push(format!("{name} with {lost:?} arguments"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
/// An argument that a function does not know must not be passed over in silence.
#[test]
fn no_argument_is_ignored() {
    on_a_big_stack(|| {
        let mut bad = vec![];
        for f in quod_bridge::PACKAGES.iter().flat_map(|p| p.functions).filter(|f| f.arity().1 < usize::MAX) {
            for (q, _) in f.shown() {
                let e = parse(q).unwrap();
                if e.head_name() != Some(f.name()) || e.len() == f.arity().1 || f.name().ends_with("Simplify") {
                    continue;
                }
                let mut k = Kernel::new(TABLE.clone());
                // `Simplify` takes assumptions there, and `odd` is a statement that may be true.
                let odd = Expr::sym("odd");
                let more = Expr::apply(e.head().clone(), [e.args().to_vec(), vec![odd.clone()]].concat());
                let (x, y) = (k.answer(&e, Limits::default()), k.answer(&more, Limits::default()));
                if y.value().is_ok_and(|y| x.value() == Ok(y)) {
                    bad.push(format!("{more} is the same as {e}"));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    });
}
/// By the mean value theorem `f(x+h) - f(x-h)` is `2h` times a value of the derivative between the two points. Both sides
/// are bounds that are certain, so a formula whose bounds miss the quotient is wrong.
#[test]
fn derivatives_agree_with_certain_slopes() {
    on_a_big_stack(|| {
        let (mut bad, mut tested, mut untested) = (vec![], 0, vec![]);
        for f in entries().into_iter().filter(|f| f.numbers().is_some() && !f.derivatives().is_empty()) {
            let n = f.derivatives().len();
            let known = |h: &Expr, n: usize| TABLE.numeric(h, n);
            assert!(known(&Expr::sym(f.name()), n).is_some(), "{} has slopes for {n} arguments and no values", f.name());
            for (k, rule) in f.derivatives().iter().enumerate().filter(|r| *r.1 != "None") {
                let (d, v) = body(rule, n);
                let call = Expr::apply(Expr::sym(f.name()), v.clone());
                let p: Program = quod_code::compile(&[call, d], &v, &known).unwrap_or_else(|e| panic!("{} has a slope that cannot be computed: {e}", f.name()));
                let h = Rat::from(2).pow(-30);
                let mut hits = 0;
                for x in choices(n) {
                    if hits >= 12 {
                        break;
                    }
                    let at = |d: &Rat| -> Vec<RealBall> { x.iter().enumerate().map(|(j, r)| RealBall::rat(&if j == k { r + d } else { r.clone() })).collect() };
                    let near: Vec<RealBall> = x.iter().enumerate().map(|(j, r)| if j == k { RealBall::interval(&(r - &h), &(r + &h)) } else { RealBall::rat(r) }).collect();
                    let run = |a: &[RealBall], j: usize| quick(160, || p.run(a)).map(|v| v[j].clone()).filter(|b| b.is_finite());
                    let (Some(a), Some(b), Some(s)) = (run(&at(&-&h), 0), run(&at(&h), 0), run(&near, 1)) else { continue };
                    let q = &(&b - &a) * &RealBall::rat(&Rat::from(2).pow(29));
                    let (Some((lo, hi)), Some((u, w))) = (q.bounds(), s.bounds()) else { continue };
                    if hi < u || w < lo {
                        bad.push(format!("{} in argument {} at {x:?}: the slope is in [{}, {}], the formula says [{}, {}]", f.name(), k + 1, lo.to_f64(), hi.to_f64(), u.to_f64(), w.to_f64()));
                    }
                    // Bounds that say little prove little.
                    if &hi - &lo < Rat::frac(1, 1000) && &w - &u < Rat::frac(1, 1000) {
                        hits += 1;
                    }
                }
                tested += 1;
                if hits < 3 {
                    untested.push(format!("{} in argument {}", f.name(), k + 1));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert!(untested.is_empty(), "too few points with sharp bounds for {}", untested.join(", "));
        assert!(tested > 50, "{tested}");
    });
}
#[test]
fn domains_agree_with_values() {
    on_a_big_stack(|| {
        let mut bad = vec![];
        for f in entries().into_iter().filter(|f| f.numbers().is_some()) {
            for n in arities(f) {
                let mut k = Kernel::new(TABLE.clone());
                // The highest slot says how many arguments the predicate speaks about.
                let mut top = 0;
                if !f.domain_text().is_empty() {
                    parse(f.domain_text()).unwrap().visit(&mut |t| {
                        top = top.max(t.args_of("Slot").and_then(|s| s.first()?.as_i64()).unwrap_or(0) as usize);
                        true
                    });
                }
                let speaks = top == n;
                for x in choices(n) {
                    let args: Vec<Expr> = x.iter().map(|r| Expr::rat(r.clone())).collect();
                    let inside = !speaks || {
                        let r = k.answer(&Expr::apply(parse(f.domain_text()).unwrap(), args.clone()), Limits::default());
                        match r.value().map(|v| v.to_string()).as_deref() {
                            Ok("True") => true,
                            Ok("False") => false,
                            v => panic!("the domain of {} says {v:?} at {x:?}", f.name()),
                        }
                    };
                    // Real or complex, computed with bounds that are certain.
                    let ball = quick(64, || f.numbers().unwrap().complex_ball(&x.iter().map(|r| quod_num::ComplexBall::real(RealBall::rat(r))).collect::<Vec<_>>()));
                    let value = f.numbers().unwrap().real(&x.iter().map(|r| r.to_f64()).collect::<Vec<_>>());
                    let has = ball.is_some_and(|b| b.is_finite()) || value.is_finite();
                    // A function may be unable to compute a value that exists; one that computes where there is none is wrong.
                    if has && !inside {
                        bad.push(format!("{}{x:?} has the value {value} outside its domain", f.name()));
                    }
                    // Derivatives of an order that is not whole exist, and there is no method for them.
                    let missing = f.name() == "PolyGamma" && n == 2 && !(x[0].is_int() && !x[0].is_neg());
                    if inside && !has && speaks && !missing {
                        bad.push(format!("{}{x:?} has no value inside its domain", f.name()));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} disagreements\n{}", bad.len(), bad[..bad.len().min(60)].join("\n"));
    });
}
#[test]
fn bounds_contain_values() {
    on_a_big_stack(|| {
        let (mut bad, mut seen) = (vec![], 0);
        for f in entries().into_iter().filter(|f| f.numbers().is_some()) {
            let num = f.numbers().unwrap();
            for n in arities(f) {
                for (c, x) in choices(n).into_iter().enumerate().filter(|c| c.0 % 3 == 0 || n == 1) {
                    let near = Rat::frac(1 + (c % 4) as i64, 16);
                    let (lo, hi): (Vec<Rat>, Vec<Rat>) = x.iter().map(|r| (r - &near, r + &near)).unzip();
                    let wide = quick(64, || num.iv(&lo.iter().zip(&hi).map(|(a, b)| Iv::new(a.to_f64().next_down(), b.to_f64().next_up())).collect::<Vec<_>>()));
                    let ball = quick(64, || num.ball(&lo.iter().zip(&hi).map(|(a, b)| RealBall::interval(a, b)).collect::<Vec<_>>())).filter(|b| b.is_finite()).and_then(|b| b.bounds());
                    for t in 0..=4 {
                        let at: Vec<Rat> = lo.iter().zip(&hi).enumerate().map(|(j, (a, b))| a + &(&(b - a) * &Rat::frac((t + j as i64) % 5, 4))).collect();
                        let point = quick(64, || num.ball(&at.iter().map(RealBall::rat).collect::<Vec<_>>())).filter(|b| b.is_finite()).and_then(|b| b.bounds());
                        let machine = num.real(&at.iter().map(|r| r.to_f64()).collect::<Vec<_>>());
                        // All of these are binary fractions, so the machine was asked about the same point.
                        let exact = at.iter().all(|r| Rat::from_f64(r.to_f64()).as_ref() == Some(r));
                        let Some((u, w)) = &point else {
                            continue;
                        };
                        seen += 1;
                        let (p, q) = (u.to_f64(), w.to_f64());
                        if exact && machine.is_finite() && !(p - 1e-9 * (1.0 + p.abs()) <= machine && machine <= q + 1e-9 * (1.0 + q.abs())) {
                            bad.push(format!("{}{at:?} is {machine}, and between {p} and {q} by its bounds", f.name()));
                        }
                        if machine == 0.0 && exact && !(u.is_zero() && w.is_zero()) && !(u <= &Rat::zero() && w >= &Rat::zero()) {
                            bad.push(format!("{}{at:?} says 0 and is not", f.name()));
                        }
                        if ball.as_ref().is_some_and(|(a, b)| w < a || b < u) {
                            bad.push(format!("the ball of {} around {x:?} misses its value {p} at {at:?}", f.name()));
                        }
                        if wide.is_some_and(|i| q < i.lo() || i.hi() < p) {
                            bad.push(format!("the interval of {} around {x:?} misses its value {p} at {at:?}", f.name()));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} disagreements\n{}", bad.len(), bad[..bad.len().min(60)].join("\n"));
        assert!(seen > 2000, "{seen}");
    });
}
