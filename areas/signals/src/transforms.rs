//! The usual pairs of the transforms. Every row was worked out again by SymPy.
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

const LAPLACE: &[[&str; 3]] = &[
    ["f(t), t > 0", "F(s)", "where"], ["1", "1/s", "s > 0"], ["t", "1/s²", "s > 0"], ["tⁿ", "n!/sⁿ⁺¹", "s > 0"], ["√t", "√π/(2 s^(3/2))", "s > 0"], ["e^(-a t)", "1/(s + a)", "s > -a"], ["t e^(-a t)", "1/(s + a)²", "s > -a"],
    ["sin(ω t)", "ω/(s² + ω²)", "s > 0"], ["cos(ω t)", "s/(s² + ω²)", "s > 0"], ["sinh(a t)", "a/(s² - a²)", "s > |a|"], ["cosh(a t)", "s/(s² - a²)", "s > |a|"], ["e^(-a t) sin(ω t)", "ω/((s + a)² + ω²)", "s > -a"], ["e^(-a t) cos(ω t)", "(s + a)/((s + a)² + ω²)", "s > -a"],
    ["step at t = a > 0", "e^(-a s)/s", "s > 0"], ["impulse at t = a > 0", "e^(-a s)", "all s"], ["f'(t)", "s F(s) - f(0)", ""], ["f''(t)", "s² F(s) - s f(0) - f'(0)", ""], ["integral of f from 0 to t", "F(s)/s", ""], ["e^(-a t) f(t)", "F(s + a)", ""], ["t f(t)", "-F'(s)", ""],
];
const FOURIER: &[[&str; 3]] = &[
    ["f(t)", "F(ω) = 1/√(2π) ∫ f(t) e^(iωt) dt", "where"], ["impulse at t = 0", "1/√(2π)", ""], ["1", "√(2π) δ(ω)", ""], ["e^(-a t²)", "e^(-ω²/(4a))/√(2a)", "a > 0"], ["e^(-a|t|)", "√(2/π) a/(a² + ω²)", "a > 0"], ["1/(t² + a²)", "√(π/2) e^(-a|ω|)/a", "a > 0"], ["1 from -a to a, else 0", "√(2/π) sin(a ω)/ω", "a > 0"],
    ["cos(b t)", "√(π/2) (δ(ω - b) + δ(ω + b))", "b real"], ["f(t - a)", "e^(iaω) F(ω)", ""], ["f'(t)", "-iω F(ω)", ""], ["f(a t)", "F(ω/a)/|a|", "a not 0"],
];
const Z: &[[&str; 3]] = &[
    ["x(n), n = 0, 1, 2, ...", "X(z)", "where"], ["1 at n = 0, else 0", "1", "all z"], ["1", "z/(z - 1)", "|z| > 1"], ["n", "z/(z - 1)²", "|z| > 1"], ["n²", "z (z + 1)/(z - 1)³", "|z| > 1"], ["aⁿ", "z/(z - a)", "|z| > |a|"], ["n aⁿ", "a z/(z - a)²", "|z| > |a|"], ["1/n!", "e^(1/z)", "z not 0"],
    ["sin(ω n)", "z sin(ω)/(z² - 2 z cos(ω) + 1)", "|z| > 1"], ["cos(ω n)", "z (z - cos(ω))/(z² - 2 z cos(ω) + 1)", "|z| > 1"], ["x(n - 1), with x(-1) = 0", "X(z)/z", ""], ["x(n + 1)", "z X(z) - z x(0)", ""],
];
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let t = match a[0].as_str().map(quod_area::fold).as_deref() {
        Some("laplace") => LAPLACE,
        Some("fourier") => { cx.note("Books differ in the sign of the exponent and in the factor. With e^(-iωt) put -ω for ω; without 1/√(2π) in front multiply F by √(2π)"); FOURIER }
        Some("z") => Z,
        _ => return cx.refuse(No::Input, "There are tables for laplace, fourier or z"),
    };
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(t.iter().map(|r| Expr::list(r.map(Expr::str).to_vec())).collect())])))
}
pub fn is_wave(e: &Expr) -> bool { matches!(e.as_str(), Some("square" | "triangle" | "sawtooth")) }
pub fn wave(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim()).replace('-', " ");
    let t = t.trim_start_matches("a ").trim_end_matches(" function").trim_end_matches(" wave").trim_end_matches(" signal");
    Some(Expr::str(match t { "square" | "rectangular" => "square", "triangle" | "triangular" => "triangle", "sawtooth" | "saw tooth" | "saw" => "sawtooth", _ => return None }))
}
/// All three are odd: the square is 1 on (0, π), the triangle has its top at π/2, the sawtooth is x/π between -π and π.
pub fn waves(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[1].as_i64().filter(|n| (1..=100).contains(n)) else { return cx.refuse(No::Input, "The number of terms is a whole number from 1 to 100") };
    let shape = a[0].as_str().unwrap_or("");
    let pi = Expr::sym("Pi");
    let terms = (1..=n).map(|k| {
        let sign = if k % 2 == 1 { 1 } else { -1 };
        let (m, c, power) = match shape { "square" => (2 * k - 1, Expr::frac(4, 2 * k - 1), 1), "triangle" => (2 * k - 1, Expr::frac(8 * sign, (2 * k - 1) * (2 * k - 1)), 2), _ => (k, Expr::frac(2 * sign, k), 1) };
        Expr::call("Times", vec![c, Expr::call("Power", vec![pi.clone(), Expr::from(-power)]), Expr::call("Sin", vec![Expr::call("Times", vec![Expr::from(m), Expr::sym("x")])])])
    }).collect();
    let rule = match shape { "square" => "4/π times sin(n x)/n for n = 1, 3, 5, ...", "triangle" => "8/π² times sin(n x)/n² for n = 1, 3, 5, ..., with the signs + and - in turn", _ => "2/π times sin(n x)/n for n = 1, 2, 3, ..., with the signs + and - in turn" };
    cx.note(say!("It goes on for ever: {rule}. These are the first {n} terms", rule, n));
    if shape != "triangle" { cx.note("Beside a jump the sum shoots over by about 9% of the jump, however many terms are taken (Gibbs)") }
    let v = cx.value(&Expr::call("Plus", terms))?;
    Ok(Out::Done(v))
}
