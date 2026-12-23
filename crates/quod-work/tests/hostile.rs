//! Garbage, extremes and traps: no panic, no hang, no false alarm.
use quod_work::{check_work, Report, Status};

fn status(t: &str) -> Vec<Status> {
    check_work(t).lines.iter().map(|l| l.status).collect()
}
/// The report when the first break is not where it should be.
fn wrong(t: &str, want: Option<usize>) -> Option<String> {
    let r = check_work(t);
    (r.first_break != want).then(|| format!("wanted {want:?}\n{}", r.to_text()))
}
#[test]
fn garbage_is_survived() {
    let deep = format!("{}x{} = 1\nx = 1", "(".repeat(3000), ")".repeat(3000));
    let long = "x+".repeat(4000) + "1 = 2";
    let wide = "x = 1\n".repeat(5000);
    for t in [
        "", " ", "\n\n\n", "=", "= =", "= 5", "x =", "= = = =", "((((", "))))", "\\frac{1}{", "\\frac", "$$$$", "**", "∫", "∫ dx", "∫_0^", "d/dx", "[", "]_0^1", "{}", "|x", "||||",
        "x = = 3", "±", "± = ±", "x ± ± 3 = 0", "0/0 = 1", "1/0 = 1/0", "9^9^9^9 = 1", "x^(10^30) = 1\nx = 1", "e^e^e^e^e = 3", "((x)))=3", "\u{1}\u{2}\u{5}", "x_{", "f(f(f(", "sin = 3",
        "log log log", "x'''' = 3", "1e999999999 = 2", "0.00000000000000000001 = 0", "🙂 = 🙃", "x=1;;;;;x=2", "a=b=c=d=e=f", "NaN = NaN", "Infinity = Infinity + 1", "i = 3", "e = 2.718",
        "x < y < z < x", "∅ = x", "=> => =>", "\\begin{aligned}", "\\left( x \\right", "|||x|||=3", "∫_0^1 ∫_0^1 x dx dx = 1", "Integrate[x, x] = 3", "While[True, 1] = 2", "x! = 6\nx = 3", "x^x = 4\nx = 2",
        "sin(x)^7 + cos(3x)^5 = tan(x)/7\nx = arcsin(1/7)\ncos x = 3/7\ntan(2x) = 5",
        "√(x+√(x+√(x+1))) = 3\nx + √(x+√(x+1)) = 9\nx = 5",
        "x^50 + 3x^7 = 11\nx^49 = 11 - 3x^6\nx = 1.03",
        "|x-1| + |x-2| + |x-3| + |x-4| + |x-5| = 9\nx = 3 ± 1.2",
        "e^x + x^2 + sin x = 3\nx = ln(3 - x^2 - sin x)",
        "(a+b+c+d)^12 = a^12\n(a+b+c+d)^11 = a^11",
        "∫ sin(x^2) e^x / ln x dx = cos x + C",
        "d/dx ((4x - 3)^5e^(x^2)) = 2x*(4x - 3)^5e^(x^2) - 2x + 20(4x - 3)^4e^(x^2)",
        "y = e^(e^(x^2))\ny' = e^(e^(x^2)) * x^2\n9^(9^x) = 9^(9^9)\nx = 8",
        "sin(1/x) = 0\nx = 1/π", "x^(1/x) = 0", &deep, &long, &wide,
    ] {
        let clock = std::time::Instant::now();
        let r = check_work(t);
        assert!(clock.elapsed().as_secs() < 15, "slow: {}", &t[..t.len().min(80)]);
        let j = r.to_json();
        assert!(j.starts_with('{') && j.ends_with('}'));
        let _ = r.to_text();
    }
}
#[test]
fn random_symbols_are_survived() {
    // fixed linear congruential generator: the same inputs on every run
    let bits = ["x", "y", "2", "3", "=", "+", "-", "*", "/", "^", "(", ")", "\n", " ", "√", "sin", "ln", "|", "±", "<", "≤", "∫", "dx", "d/dx", ",", "or", "\\frac{", "}", "{", "$", "0", ".5", "f(x)", "'", "so", "x = "];
    let mut s: u64 = 20260707;
    for _ in 0..700 {
        let mut t = String::new();
        for _ in 0..18 {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            t += bits[(s >> 33) as usize % bits.len()];
        }
        let r: Report = check_work(&t);
        for c in r.lines.iter().flat_map(|l| &l.checks).filter(|c| c.status == Status::Breaks) {
            assert!(c.witness.is_some(), "{t}: {}", c.why);
        }
    }
}
/// Right work that a naive checker calls wrong.
#[test]
fn no_false_alarms() {
    let bad: Vec<String> = [
        "log(100) = 2",
        "log(8) = 3",
        "sin(90) = 1",
        "cos(60) = 1/2",
        "1/2x + 3 when x=2\n= 1/4 + 3",
        "arctan(1) = 45°",
        "x^3 = 8\nx = 2",
        "x^3 = -8\nx = -2",
        "cbrt(-8) = -2",
        "√(x^2) = |x|",
        "x^2 = 2\nx ≈ ±1.41",
        "x^2 = 2\nx = ±1.4142",
        "2/3 = 0.667",
        "π = 3.14",
        "x(y-1)=0\nCase 1: x = 0\nCase 2: y = 1",
        "(x-1)(x-2) = 0\nx = 1\nx = 2",
        "(x-1)(x-2)(x-3) = 0\nx = 1\nx = 2\nx = 3",
        "x^2 = x\nx = 0 or x = 1",
        "x^2 = 9, x > 0\nx = 3",
        "x^2 = 9 where x > 0\nx = 3",
        "x^2 = 9\nx = 3 or -3",
        "x^2 = 9\nx = {-3, 3}",
        "x^2 = 9\nx1 = 3, x2 = -3",
        "sin^2 x = 1 - cos^2 x",
        "tan x = 1\nx = π/4 + nπ",
        "e^x = 5\nx = ln 5 ≈ 1.609",
        "2^x = 5\nx = log(5)/log(2) = 2.32",
        "3x = 7\nx = 7/3 = 2 1/3",
        "x/0 = 3",
        "f(x) = x^2\nf(3) = 9\nf'(3) = 6",
        "∫ 1/x dx = ln x + C",
        "∫ 1/x dx = ln|x| + C",
        "∫ 2 sin x cos x dx = sin^2 x + C\n∫ 2 sin x cos x dx = -cos^2 x + C",
        "d/dx |x| = x/|x|",
        "x + 1 = 3\nx = 2\ny = 5",
        "5 = x\nx = 5",
        "x > 2\n2 < x",
        "A = 1/2 bh\nh = 2A/b",
        "E = mc^2\nm = E/c^2",
        "a^2 + b^2 = c^2\nc = √(a^2+b^2)",
        "x^2 + y^2 = 25\ny = ±√(25 - x^2)",
        "(1 + 1/n)^n → e",
        "Simplify 2x + 3x\n5x\nSimplify 7y - y\n6y",
        "1. 2x = 6\n   x = 3\n2. 3x = 12\n   x = 4",
        "a) 2x = 6\nx = 3\nb) x + 1 = 10\nx = 9",
        "x = 3\nCheck: 2(3) + 1 = 7",
        "Solve 2x+1=7\n2x+1-1=7-1\n2x=6\n2x/2=6/2\nx=3",
        "2x + 1 = 7 | -1\n2x = 6 | :2\nx = 3",
        "√x = -2\nx = 4\nCheck: √4 = 2 ≠ -2\nNo solution",
        "0.1 + 0.2 = 0.3",
        "10 / 4 = 2.5",
        "7 / 2 = 3 remainder 1",
        "x^2 - 4 = (x-2)(x+2)",
        "50% of 80 = 40",
        "1,000 + 1 = 1,001",
        "x² ≥ 0\ntrue for all real x",
        "|x| < 3\n-3 < x < 3",
        "x ∈ [1, 2]\n1 ≤ x ≤ 2",
        "ln(x^2) = 4\n2 ln|x| = 4\n|x| = e^2\nx = ±e^2",
        "sinh(x) = (e^x - e^(-x))/2",
        "5! = 120",
        "lim x->0 sin(x)/x = 1",
        "∑ k = n(n+1)/2",
        "∫_0^∞ e^(-x) dx = 1",
        "∫_0^1 1/√x dx = 2",
        "∫_{-1}^1 x^3 dx = 0",
    ]
    .iter()
    .filter_map(|t| wrong(t, None))
    .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
/// Traps where agreeing would be a bluff.
#[test]
fn traps_are_caught() {
    let bad: Vec<String> = [
        ("ln(x^2) = 4\n2 ln x = 4\nx = e^2", 2),
        ("x^2 = x\nx = 1", 2),
        ("√x = -2\nx = 4", 2),
        ("√x = -2\nx = 2", 2),
        ("x = 5\nx^2 = 25\nx = ±5", 3),
        ("a = b\na^2 = ab\na^2 - b^2 = ab - b^2\n(a+b)(a-b) = b(a-b)\na + b = b", 5),
        ("∫_{-1}^1 1/x dx = 0", 1),
        ("0.1 + 0.2 = 0.4", 1),
        ("x^3 = 8\nx = 2\nx = 3", 3),
        ("355/113 = π", 1),
        ("(x^2-1)/(x-1) = 2\nx + 1 = 2\nx = 1", 3),
    ]
    .iter()
    .filter_map(|(t, n)| wrong(t, Some(*n)))
    .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert!(status("√(x^2) = x").contains(&Status::Conditional));
    assert!(status("ax = bx\na = b").contains(&Status::Conditional));
    // nearly equal: never "follows"
    assert!(!status("e^(π√163) = 640320^3 + 744").contains(&Status::Follows));
    assert!(!status("10^40 + 1 = 10^40").contains(&Status::Follows));
}
#[test]
fn after_a_break_lines_are_judged_from_the_line_before() {
    let r = check_work("2x + 3 = 11\n2x = 14\nx = 7");
    assert_eq!(r.first_break, Some(2));
    assert_eq!((r.lines[2].status, r.lines[2].after_break, r.lines[2].compared_to), (Status::Follows, true, Some(2)));
    assert!(!r.lines[1].after_break);
}
#[test]
fn messages_do_not_give_the_answer_away() {
    let r = check_work("2x + 3 = 11\n2x = 14");
    let c = &r.lines[1].checks[0];
    assert!(!c.why.contains("x = 4") && c.lost.is_empty() && !c.witness.as_ref().unwrap().solution, "{c:?}");
}
/// Found by changing one digit or sign in right work: these lines once came back green.
#[test]
fn small_changes_are_not_waved_through() {
    for (t, n) in [
        ("2(x+4) - 2 = 3x + 12 - 2 = 3x + 10", 1),
        ("16 - 10 = -4 < 0", 1),
        ("5 km = 500 m", 1),
        ("17 mod 5 = 5", 1),
        ("x^2 = 49, x = 7", 1),
        ("x - 2√x - 3 = 0\nlet t = √x\nt^2 - 2t - 3 = 0\n(t - 3)(t + 1) = 0\nt = 3 or t = -9", 5),
        ("-2 < 3x + 1 ≤ 7\n-3 < 3x ≤ 7\n-1 < x ≤ 2", 2),
        ("x^2 - 2x - 8 ≤ 0\n(x - 4)(x + 2) ≤ 0\ncritical values x = 4, x = 2", 3),
        ("x - 3 < 2x + 1 < 9\nFrom the left: -4 < x\nFrom the right: x < 4\nSo -6 < x < 4", 4),
        ("f(x) = x^2 - 4x\nf'(x) = 0 when x = 3", 2),
        ("a(t) = 6t\na(2) = 13", 2),
        ("dy/dx = 2x\ny = 2x^2 + C", 2),
        ("∫_1^∞ 1/x dx = 1", 1),
        ("∫_{-2}^{2} √(4 - x^2) dx = 4π", 1),
        ("x/(x-1) = 1/(x-1)\nx = 7", 2),
    ] {
        let r = check_work(t);
        assert_eq!(r.first_break, Some(n), "{}", r.to_text());
    }
    // no counterexample, but no praise either
    for (t, n) in [("(x^2 - 1)/(x - 1) = x + 1 for all x", 1), ("x^6/x^2 = x^3", 1), ("∫_0^∞ sin x dx = 1", 1), ("x^3 - 8 = 0\n(x - 2)^3 = 0", 2), ("2x + 1 = 2x + 5\n1 = 7", 2)] {
        assert_ne!(check_work(t).lines[n - 1].status, Status::Follows, "{t}");
    }
}
/// Function names other than f, g, h: v'(t) was once read as v' times t.
#[test]
fn any_letter_can_name_a_function() {
    for t in [
        "s(t) = t^3\nv(t) = s'(t) = 3t^2\na(t) = v'(t) = 6t\na(2) = 12",
        "P(x) = 100x - x^2\nP'(x) = 100 - 2x\nP'(x) = 0 when x = 50",
        "x(t) = 5 cos(2t)\nx''(t) = -20 cos(2t) = -4x(t)",
        "h(t) = 20t - 5t^2\nh(t) = 15\nt = 1 or t = 3",
        "u = x^2, v = sin x\nu' = 2x, v' = cos x\nu'v + uv' = 2x sin x + x^2 cos x",
        "y = x^2\ny'(3) = 6",
    ] {
        let r = check_work(t);
        assert_eq!(r.first_break, None, "{}", r.to_text());
        assert!(r.lines.iter().all(|l| matches!(l.status, Status::Given | Status::Follows)), "{}", r.to_text());
    }
}
/// Garbled lines that kept the solver busy for minutes.
#[test]
fn large_exponents_do_not_hang() {
    for t in [
        "ln(x^2) = 4so T = nx = 3R/(PV)\nx = e^2",
        "x + y = 10, xy = 21\ny = 10 - x\nx^222 - 10x - 21 = 0",
        "x^2 + y^2 = 25\n2lnx + 2y dy/dx = 0\ndy/dx = -y/x",
        "x^13x^2 + 36 = 2 + 36 = 2 +36 = 2 + 3(x-3)^2 = 7/(x-3)6 = 0\n(x^2 - 4)(x^2 - 9) = 0",
        "2^{θxθxθxθx+1} = 32\nx + 1 d/dx= 16\nx = 15",
        "tan θ = 3/4\nθ = arctan(0.75) ≈ 36.87°",
    ] {
        let clock = std::time::Instant::now();
        check_work(t);
        assert!(clock.elapsed().as_secs() < 8, "slow: {t}");
    }
}
