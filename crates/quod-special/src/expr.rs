//! Rigorous evaluation of constant expressions that mix elementary and special functions.
use crate::complex::sinh_cosh;
use crate::real::*;
use crate::{call, check_call, exact_arg, info, refine, Arg, Complex, Enclosure, Real, Why, DEFAULT_BUDGET};
use quod_expr::{Expr, Node};
use quod_num::Rat;

type C = Complex;

/// Enclose a constant expression such as `Gamma[1/3] + Sqrt[Pi] Zeta[3]` to `digits` digits.
/// Knows arithmetic, powers, elementary functions and everything in [`crate::FUNCTIONS`].
pub fn eval_expr(e: &Expr, digits: usize) -> Result<Enclosure, Why> {
    enclose(e, digits, DEFAULT_BUDGET)
}
pub(crate) fn enclose(e: &Expr, digits: usize, budget: u64) -> Result<Enclosure, Why> {
    if !(1..=1_000_000).contains(&digits) {
        return Err(Why::BadArguments("The number of digits must be between 1 and 1000000.".into()));
    }
    with_budget(budget, || enclose_here(e, digits))
}
fn enclose_here(e: &Expr, digits: usize) -> Result<Enclosure, Why> {
    screen(e, 0)?;
    if let Some((re, im)) = gaussian(e) {
        if im.is_zero() {
            return Ok(Enclosure::of_rational(re, digits));
        }
    }
    // Decimals carry only so many digits, and so does the result.
    let rounded = e.any(&mut |x| matches!(x.node(), Node::Real(_) | Node::Dec(..)));
    refine(digits, rounded, "Ball arithmetic: every operation widens the error bound enough to keep the true value inside", || go(e))
}
/// Exact value re + im i of simple arithmetic on rationals and I.
fn gaussian(e: &Expr) -> Option<(Rat, Rat)> {
    if let Some(r) = e.as_rat() {
        return Some((r, Rat::zero()));
    }
    if e.is_sym("I") {
        return Some((Rat::zero(), Rat::one()));
    }
    let mul = |(a, b): (Rat, Rat), (c, d): (Rat, Rat)| (&a * &c - &b * &d, &a * &d + &b * &c);
    match (e.head_name()?, e.args()) {
        ("Plus", a) => a.iter().try_fold((Rat::zero(), Rat::zero()), |(x, y), t| gaussian(t).map(|(p, q)| (x + p, y + q))),
        ("Times", a) => a.iter().try_fold((Rat::one(), Rat::zero()), |s, t| Some(mul(s, gaussian(t)?))),
        ("Power", [b, n]) => {
            let (b, n) = (gaussian(b)?, n.as_i64()?);
            // Powers of powers could grow without limit.
            let bits = b.0.num().bits() + b.0.den().bits();
            if n.abs() > 64 || bits > 10_000 || !b.1.is_zero() || b.0.is_zero() && n <= 0 {
                return None;
            }
            Some((b.0.pow(n), Rat::zero()))
        }
        _ => None,
    }
}
const ELEMENTARY: &[&str] = &[
    "Sqrt", "Exp", "Sin", "Cos", "Tan", "Cot", "Sec", "Csc", "Sinh", "Cosh", "Tanh", "Coth", "Sech", "Csch",
    "ArcSin", "ArcCos", "ArcTan", "ArcCot", "ArcSec", "ArcCsc", "ArcSinh", "ArcCosh", "ArcTanh", "ArcCoth", "ArcSech", "ArcCsch", "Abs", "Re", "Im", "Conjugate", "Log",
];
/// Find unknown names, wrong argument counts and poles before any numerical work.
fn screen(e: &Expr, depth: usize) -> Result<(), Why> {
    if depth > 200 {
        return Err(Why::BadArguments("This expression is nested too deeply.".into()));
    }
    let a = match e.node() {
        Node::Int(_) | Node::Rat(_) | Node::Dec(..) => return Ok(()),
        Node::Real(x) if x.is_finite() => return Ok(()),
        Node::Sym(s) if matches!(s.name(), "E" | "I" | "Degree" | "GoldenRatio") || info(s.name()).is_some_and(|f| f.arity == [0]) => return Ok(()),
        Node::Fn(_, a) => a,
        _ => return Err(Why::BadArguments(format!("{e} is not a number."))),
    };
    a.iter().try_for_each(|x| screen(x, depth + 1))?;
    let Some(h) = e.head_name() else { return Err(Why::BadArguments(format!("{e} is not a number."))) };
    // Exact zeros in the wrong place, told apart from values that are merely hard.
    let is = |i: usize, re: i64, im: i64| gaussian(&a[i]).is_some_and(|z| z == (Rat::from(re), Rat::from(im)));
    let pole = |s: &str| Err(Why::Pole(s.into()));
    match (h, a.len()) {
        ("Power", 2) if is(0, 0, 0) => match gaussian(&a[1]) {
            Some((re, _)) if re.is_neg() => return pole("This divides by zero."),
            Some((re, _)) if re.is_zero() => return Err(Why::Undefined("Zero to the power zero has no agreed value.".into())),
            _ => {}
        },
        ("Log", _) if (0..a.len()).any(|i| is(i, 0, 0)) => return pole("The logarithm of zero is infinite."),
        ("Log", 2) if is(0, 1, 0) => return pole("A logarithm to base 1 divides by zero."),
        ("Cot" | "Csc" | "Coth" | "Csch" | "ArcSec" | "ArcCsc" | "ArcSech" | "ArcCsch", 1) if is(0, 0, 0) => return pole("This function is infinite at 0."),
        ("ArcTanh" | "ArcCoth", 1) if is(0, 1, 0) || is(0, -1, 0) => return pole("This function is infinite at 1 and -1."),
        ("ArcTan" | "ArcCot", 1) if is(0, 0, 1) || is(0, 0, -1) => return pole("This function is infinite at i and -i."),
        _ => {}
    }
    match (h, a.len()) {
        ("Plus" | "Times", _) | ("Power" | "Log", 2) => return Ok(()),
        (_, 1) if ELEMENTARY.contains(&h) => return Ok(()),
        _ => {}
    }
    let f = info(h).ok_or_else(|| Why::UnknownFunction(h.into()))?;
    let other = |_: usize| None;
    let args: Vec<Arg> = a.iter().map(|x| gaussian(x).map_or(Arg::Refine(&other), |(r, i)| Arg::Complex(r, i))).collect();
    check_call(f, &args, 1).map(|_| ())
}
fn go(e: &Expr) -> C {
    match e.node() {
        Node::Int(n) => return C::real(Real::int(n)),
        Node::Rat(r) => return C::real(Real::rat(r)),
        // Known to half a unit in the last digit, or in the last bit.
        Node::Dec(r, d) => {
            let x = Real::rat(r);
            let last = (x.log2_f64() * std::f64::consts::LOG10_2 + 1e-9).floor() as i64 + 1 - *d as i64;
            return C::real(if x.is_zero() { x } else { x.plus_error(Real::from(10).powi(last).mul_2k(-1).abs_up()) });
        }
        Node::Real(x) => {
            let x = Real::f64(*x);
            return C::real(x.plus_error(x.abs_up().shl(-53)));
        }
        Node::Sym(s) => {
            return match s.name() {
                "E" => C::real(Real::one().exp()),
                "I" => C::i(),
                "Degree" => C::real(pi().div_i(180)),
                "GoldenRatio" => C::real(Real::from(5).sqrt().add_i(1).mul_2k(-1)),
                n => call(n, &[]),
            }
        }
        _ => {}
    }
    let (Some(h), a) = (e.head_name(), e.args()) else { return C::unknown() };
    match (h, a) {
        ("Plus", _) => return a.iter().fold(C::zero(), |s, x| &s + &go(x)),
        ("Times", _) => return a.iter().fold(C::one(), |s, x| &s * &go(x)),
        ("Power", [b, w]) if b.is_sym("E") => return go(w).exp(),
        ("Power", [b, w]) => {
            let (b, w) = (go(b), go(w));
            return if b.is_zero() && w.is_zero() { C::unknown() } else { b.pow(&w) };
        }
        ("Log", [b, x]) => return &go(x).ln() / &go(b).ln(),
        _ => {}
    }
    let v: Vec<C> = a.iter().map(go).collect();
    if v.iter().any(|x| !x.is_finite()) || exhausted() {
        return C::unknown();
    }
    if v.len() == 1 && ELEMENTARY.contains(&h) {
        return elementary(h, &v[0]);
    }
    let Some(f) = info(h) else { return C::unknown() };
    // Exact special points inside a larger expression, such as Erf[0] or Gamma[Cos[Pi]].
    let args: Vec<Arg> = v.iter().map(|c| exact_arg(c).unwrap_or(Arg::Refine(&|_| None))).collect();
    match check_call(f, &args, 1) {
        Ok(Some(r)) => C::real(Real::rat(&r)),
        Ok(None) => call(f.name, &v),
        Err(_) => C::unknown(),
    }
}
fn elementary(h: &str, x: &C) -> C {
    let one = C::one();
    let real = x.is_real();
    // sinh and cosh of a complex number through sin and cos of i x
    let sh_ch = |x: &C| {
        if x.is_real() {
            let (s, c) = sinh_cosh(&x.re);
            return (C::real(s), C::real(c));
        }
        let (s, c) = x.mul_im().sin_cos();
        (-s.mul_im(), c)
    };
    let atanh = |x: &C| (&(&one + x).ln() - &(&one - x).ln()).mul_2k(-1);
    let asinh = |x: &C| (x + &x.sqr().add_i(1).sqrt()).ln();
    match h {
        "Sqrt" => x.sqrt(),
        "Exp" => x.exp(),
        "Log" => x.ln(),
        "Sin" => x.sin(),
        "Cos" => x.cos(),
        "Tan" => { let (s, c) = x.sin_cos(); &s / &c }
        "Cot" => { let (s, c) = x.sin_cos(); &c / &s }
        "Sec" => x.cos().inv(),
        "Csc" => x.sin().inv(),
        "Sinh" => sh_ch(x).0,
        "Cosh" => sh_ch(x).1,
        "Tanh" => { let (s, c) = sh_ch(x); &s / &c }
        "Coth" => { let (s, c) = sh_ch(x); &c / &s }
        "Sech" => sh_ch(x).1.inv(),
        "Csch" => sh_ch(x).0.inv(),
        "ArcCot" if x.is_zero() => C::real(pi().mul_2k(-1)),
        "ArcCot" => elementary("ArcTan", &x.inv()),
        "ArcSec" => elementary("ArcCos", &x.inv()),
        "ArcCsc" => elementary("ArcSin", &x.inv()),
        "ArcCoth" => elementary("ArcTanh", &x.inv()),
        "ArcSech" => elementary("ArcCosh", &x.inv()),
        "ArcCsch" => elementary("ArcSinh", &x.inv()),
        "ArcTan" if real => C::real(x.re.atan()),
        "ArcTan" => -atanh(&x.mul_im()).mul_im(),
        "ArcTanh" => atanh(x),
        "ArcSin" | "ArcCos" => {
            let w = &(&one - x) * &(&one + x);
            let s = if real && !w.re.is_neg() {
                C::real(if w.re.is_zero() { pi().mul_2k(-1).mul_i(x.re.sign().unwrap_or(0) as i64) } else { Real::atan2(&x.re, &w.re.sqrt()) })
            } else {
                -(&x.mul_im() + &w.sqrt()).ln().mul_im()
            };
            if h == "ArcSin" { s } else { &C::real(pi().mul_2k(-1)) - &s }
        }
        "ArcSinh" => if x.re.is_neg() { -asinh(&-x) } else { asinh(x) },
        "ArcCosh" => (x + &(&x.add_i(-1).sqrt() * &x.add_i(1).sqrt())).ln(),
        "Abs" => C::real(x.abs()),
        "Re" => C::real(x.re.clone()),
        "Im" => C::real(x.im.clone()),
        "Conjugate" => x.conj(),
        _ => C::unknown(),
    }
}
