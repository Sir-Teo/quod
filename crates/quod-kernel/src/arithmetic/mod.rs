//! Numbers, powers, elementary functions, simplification and polynomials.
pub mod arith;
mod simplify;

use crate::prov::Basis::*;
use crate::registry::{attr::*, f, later, Function, Out, Package};
use crate::{Cx, Stop};
use quod_expr::{sym, Expr};
use simplify::{integrate, simplify};

type R = Result<Out, Stop>;

pub const PACKAGE: Package = Package { name: "arithmetic", version: env!("CARGO_PKG_VERSION"), functions: FUNCTIONS, prelude: "" };

const FUNCTIONS: &[Function] = &[
    later("AddTo", "x += v adds v to x"),
    later("SubtractFrom", "x -= v subtracts v from x"),
    later("TimesBy", "x *= v multiplies x by v"),
    later("DivideBy", "x /= v divides x by v"),
    later("Increment", "x++ adds 1 to x"),
    later("Decrement", "x-- subtracts 1 from x"),
    later("PreIncrement", "++x adds 1 to x"),
    later("PreDecrement", "--x subtracts 1 from x"),
    f("Plus", "a + b").attrs(LISTABLE | NUMERIC | FLAT | ORDERLESS | CANONICAL | ONE_IDENTITY).run(Exact, |cx, a| arith::plus(cx, a).map(Out::Done)).examples(&[("x+1+x", "1+2*x")]),
    f("Times", "a b").attrs(LISTABLE | NUMERIC | FLAT | ORDERLESS | CANONICAL | ONE_IDENTITY).run(Exact, |cx, a| arith::times(cx, a).map(Out::Done)).examples(&[("x*3*x", "3*x^2")]),
    f("Power", "a^b").attrs(LISTABLE | NUMERIC).args(2, 2).run(Exact, |cx, a| Ok(arith::power(cx, &a[0], &a[1])?.map_or(Out::Same, Out::Done))),
    f("Subtract", "a - b").attrs(LISTABLE).args(2, 2).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::PLUS, a[0].clone(), Expr::fn2(sym::TIMES, Expr::from(-1), a[1].clone()))))),
    f("Minus", "-a").attrs(LISTABLE).args(1, 1).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::TIMES, Expr::from(-1), a[0].clone())))),
    f("Divide", "a / b").attrs(LISTABLE).args(2, 2).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::TIMES, a[0].clone(), Expr::fn2(sym::POWER, a[1].clone(), Expr::from(-1)))))),
    f("Sqrt", "the square root").attrs(LISTABLE).args(1, 1).run(Exact, sqrt).examples(&[("Sqrt[4]", "2")]),
    f("Abs", "the absolute value").attrs(LISTABLE | NUMERIC).args(1, 1).run(Exact, abs),
    f("Sin", "the sine").args(1, 1).derivative(&["Cos[#]&"]).numeric(&quod_code::SIN).run(Exact, |_, a| Ok(if a[0].is_int(0) { Out::Done(Expr::from(0)) } else { Out::Same })),
    f("Cos", "the cosine").args(1, 1).derivative(&["-Sin[#]&"]).numeric(&quod_code::COS).run(Exact, |_, a| Ok(if a[0].is_int(0) { Out::Done(Expr::from(1)) } else { Out::Same })),
    f("Log", "the natural logarithm").args(1, 1).derivative(&["1/#&"]).numeric(&quod_code::LOG).domain("# != 0 &").run(Exact, |_, a| Ok(if a[0].is_int(1) { Out::Done(Expr::from(0)) } else { Out::Same })),
    f("Exp", "Exp[x] is E^x").args(1, 1).derivative(&["Exp[#]&"]).numeric(&quod_code::EXP).run(Exact, exp).examples(&[("Exp[0]", "1")]),
    f("EvenQ", "is it an even number?").args(1, 1).run(Exact, |_, a| Ok(Out::Done(Expr::bool(a[0].as_int().is_some_and(|n| n.is_even()))))),
    f("Simplify", "writes a quotient in lowest terms").args(1, 1).search(simplify, |a, v, claim| *claim == Expr::fn2(sym::EQUAL, a[0].clone(), v.clone())),
    f("Integrate", "an antiderivative of a polynomial").args(2, 2).search(integrate, |a, v, claim| {
        *claim == Expr::fn2(sym::EQUAL, Expr::fn2(sym::D, v.clone(), a[1].clone()), a[0].clone())
    }).examples(&[("Integrate[x^2,x]", "x^3/3")]),
];

fn sqrt(cx: &mut Cx, a: &[Expr]) -> R {
    let half = Expr::frac(1, 2);
    if let Some(r) = a[0].as_int().filter(|n| !n.is_neg()).map(|n| n.root(2)) {
        if &r * &r == *a[0].as_int().unwrap() {
            return Ok(Out::Done(Expr::int(r)));
        }
    }
    if let Some([b, n]) = a[0].args_if(sym::POWER) {
        // True for real b, which the result then depends on.
        if n.is_int(2) && cx.decide(&Expr::fn2(sym::ELEMENT, b.clone(), Expr::symbol(sym::REALS))) == Some(true) {
            return Ok(Out::Eval(Expr::fn1(sym::ABS, b.clone())));
        }
    }
    Ok(arith::power(cx, &a[0], &half)?.map_or(Out::Eval(Expr::fn2(sym::POWER, a[0].clone(), half)), Out::Done))
}
fn abs(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(r) = a[0].as_rat() {
        return Ok(Out::Done(Expr::rat(r.abs())));
    }
    if cx.decide(&Expr::fn2(sym::GREATER_EQUAL, a[0].clone(), Expr::from(0))) == Some(true) {
        return Ok(Out::Done(a[0].clone()));
    }
    if cx.decide(&Expr::fn2(sym::LESS, a[0].clone(), Expr::from(0))) == Some(true) {
        return Ok(Out::Eval(Expr::fn2(sym::TIMES, Expr::from(-1), a[0].clone())));
    }
    Ok(Out::Same)
}
fn exp(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].args_if(sym::LOG) {
        Some([x]) => {
            cx.needs(&a[0], &[])?;
            Ok(Out::Done(x.clone()))
        }
        _ if a[0].is_int(0) => Ok(Out::Done(Expr::from(1))),
        _ => Ok(Out::Same),
    }
}
