//! Numbers, powers, elementary functions, simplification and polynomials.
pub mod arith;
pub(crate) mod digits;
pub(crate) mod number;
mod classical;
mod complex;
mod counting;
mod elementary;
mod given;
mod integers;
mod interval;
pub(crate) mod poly;
mod precision;
mod primes;
mod roots;
mod simplify;
mod transform;

use crate::data::seq::said;
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out, Package};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr, Sym};
use std::collections::HashMap;
use std::sync::OnceLock;
use number::{C, N};
use simplify::integrate;

type R = Result<Out, Stop>;

pub const PACKAGE: Package = Package { name: "arithmetic", version: env!("CARGO_PKG_VERSION"), functions: &ALL, prelude: interval::PRELUDE };

/// The tables of this folder in one.
const ALL: [Function; FUNCTIONS.len() + classical::FUNCTIONS.len() + counting::FUNCTIONS.len() + precision::FUNCTIONS.len() + interval::FUNCTIONS.len() + primes::FUNCTIONS.len()] = crate::registry::joined(&[FUNCTIONS, classical::FUNCTIONS, counting::FUNCTIONS, precision::FUNCTIONS, interval::FUNCTIONS, primes::FUNCTIONS]);

const FUNCTIONS: &[Function] = &[
    f("Plus", "a + b").attrs(LISTABLE | NUMERIC | FLAT | ORDERLESS | CANONICAL | ONE_IDENTITY).run(Exact, |cx, a| arith::plus(cx, a).map(Out::Done)).examples(&[("x+1+x", "1+2*x")]),
    f("Times", "a b").attrs(LISTABLE | NUMERIC | FLAT | ORDERLESS | CANONICAL | ONE_IDENTITY).run(Exact, |cx, a| arith::times(cx, a).map(Out::Done)).examples(&[("x*3*x", "3*x^2")]),
    f("Power", "a^b").attrs(LISTABLE | NUMERIC | ONE_IDENTITY).args(2, usize::MAX).run(Exact, |cx, a| match a {
        [b, x] => Ok(arith::power(cx, b, x)?.map_or(Out::Same, Out::Done)),
        // a^b^c is a^(b^c).
        _ => Ok(Out::Eval(Expr::fn2(sym::POWER, a[0].clone(), Expr::of(sym::POWER, a[1..].to_vec())))),
    }).examples(&[("Power[2,3,2]", "512")]),
    f("Subtract", "a - b").attrs(LISTABLE).args(2, 2).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::PLUS, a[0].clone(), Expr::fn2(sym::TIMES, Expr::from(-1), a[1].clone()))))),
    f("Minus", "-a").attrs(LISTABLE).args(1, 1).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::TIMES, Expr::from(-1), a[0].clone())))),
    f("Divide", "a / b").attrs(LISTABLE).args(2, 2).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::TIMES, a[0].clone(), Expr::fn2(sym::POWER, a[1].clone(), Expr::from(-1)))))),
    f("Sqrt", "the square root").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| root(cx, &a[0], 2)).examples(&[("Sqrt[4]", "2"), ("Sqrt[8]", "2*Sqrt[2]")]),
    f("Surd", "Surd[x, n] is the real n-th root of x").attrs(LISTABLE).args(2, 2).run(Exact, surd).examples(&[("Surd[-8,3]", "-2")]),
    f("CubeRoot", "the real cube root").attrs(LISTABLE).args(1, 1).run(Exact, |_, a| Ok(Out::Eval(Expr::call("Surd", vec![a[0].clone(), 3.into()])))).examples(&[("CubeRoot[-8]", "-2")]),
    f("Exp", "Exp[x] is E^x").attrs(NUMERIC | LISTABLE).args(1, 1).derivative(&["Exp[#]&"]).numeric(&quod_code::EXP).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::POWER, Expr::symbol(sym::E), a[0].clone())))).examples(&[("Exp[0]", "1"), ("Exp[I Pi]", "-1")]),
    f("Log", "Log[x] is the natural logarithm, Log[b, x] the one to base b").args(1, 2).derivative(&["1/#&"]).numeric(&elementary::LOGARITHM).domain("# != 0 &").run(Exact, elementary::log).examples(&[("Log[E^2]", "2"), ("Log[2,8]", "3")]),
    f("Log2", "the logarithm to base 2").attrs(LISTABLE | NUMERIC).args(1, 1).domain("# != 0 &").run(Exact, |cx, a| to_base(cx, &a[0], 2, f64::log2)).examples(&[("Log2[8]", "3"), ("Log2[1/4]", "-2")]),
    f("Log10", "the logarithm to base 10").attrs(LISTABLE | NUMERIC).args(1, 1).domain("# != 0 &").run(Exact, |cx, a| to_base(cx, &a[0], 10, f64::log10)).examples(&[("Log10[1000]", "3")]),
    f("Sin", "the sine").args(1, 1).derivative(&["Cos[#]&"]).numeric(&quod_code::SIN).run(Exact, |cx, a| elementary::circular(cx, Sym::new("Sin"), a, &quod_code::SIN)).examples(&[("Sin[Pi/6]", "1/2")]),
    f("Cos", "the cosine").args(1, 1).derivative(&["-Sin[#]&"]).numeric(&quod_code::COS).run(Exact, |cx, a| elementary::circular(cx, Sym::new("Cos"), a, &quod_code::COS)).examples(&[("Cos[Pi]", "-1")]),
    f("Tan", "the tangent").args(1, 1).derivative(&["Sec[#]^2&"]).numeric(&elementary::TAN).domain("Cos[#] != 0 &").run(Exact, |cx, a| elementary::circular(cx, Sym::new("Tan"), a, &elementary::TAN)).examples(&[("Tan[Pi/4]", "1")]),
    f("Cot", "the cotangent").args(1, 1).derivative(&["-Csc[#]^2&"]).numeric(&elementary::COT).domain("Sin[#] != 0 &").run(Exact, |cx, a| elementary::circular(cx, Sym::new("Cot"), a, &elementary::COT)),
    f("Sec", "1/Cos").args(1, 1).derivative(&["Sec[#] Tan[#]&"]).numeric(&elementary::SEC).domain("Cos[#] != 0 &").run(Exact, |cx, a| elementary::circular(cx, Sym::new("Sec"), a, &elementary::SEC)),
    f("Csc", "1/Sin").args(1, 1).derivative(&["-Csc[#] Cot[#]&"]).numeric(&elementary::CSC).domain("Sin[#] != 0 &").run(Exact, |cx, a| elementary::circular(cx, Sym::new("Csc"), a, &elementary::CSC)),
    f("Sinh", "the hyperbolic sine").args(1, 1).derivative(&["Cosh[#]&"]).numeric(&elementary::SINH).run(Exact, |cx, a| elementary::hyperbolic(cx, Sym::new("Sinh"), a, &elementary::SINH)),
    f("Cosh", "the hyperbolic cosine").args(1, 1).derivative(&["Sinh[#]&"]).numeric(&elementary::COSH).run(Exact, |cx, a| elementary::hyperbolic(cx, Sym::new("Cosh"), a, &elementary::COSH)),
    f("Tanh", "the hyperbolic tangent").args(1, 1).derivative(&["Sech[#]^2&"]).numeric(&elementary::TANH).run(Exact, |cx, a| elementary::hyperbolic(cx, Sym::new("Tanh"), a, &elementary::TANH)),
    f("Coth", "the hyperbolic cotangent").args(1, 1).derivative(&["-Csch[#]^2&"]).numeric(&elementary::COTH).domain("# != 0 &").run(Exact, |cx, a| elementary::hyperbolic(cx, Sym::new("Coth"), a, &elementary::COTH)),
    f("Sech", "1/Cosh").args(1, 1).derivative(&["-Sech[#] Tanh[#]&"]).numeric(&elementary::SECH).run(Exact, |cx, a| elementary::hyperbolic(cx, Sym::new("Sech"), a, &elementary::SECH)),
    f("Csch", "1/Sinh").args(1, 1).derivative(&["-Csch[#] Coth[#]&"]).numeric(&elementary::CSCH).domain("# != 0 &").run(Exact, |cx, a| elementary::hyperbolic(cx, Sym::new("Csch"), a, &elementary::CSCH)),
    f("ArcSin", "the angle from -Pi/2 to Pi/2 with this sine").args(1, 1).derivative(&["1/Sqrt[1-#^2]&"]).numeric(&elementary::ARCSIN).run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcSin"), a, &elementary::ARCSIN)).examples(&[("ArcSin[1/2]", "1/6*Pi")]),
    f("ArcCos", "the angle from 0 to Pi with this cosine").args(1, 1).derivative(&["-1/Sqrt[1-#^2]&"]).numeric(&elementary::ARCCOS).run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcCos"), a, &elementary::ARCCOS)).examples(&[("ArcCos[-1]", "Pi")]),
    f("ArcCot", "ArcTan[1/x]").args(1, 1).derivative(&["-1/(1+#^2)&"]).numeric(&elementary::ARCCOT).run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcCot"), a, &elementary::ARCCOT)),
    f("ArcSec", "ArcCos[1/x]").args(1, 1).derivative(&["1/(#^2 Sqrt[1-1/#^2])&"]).numeric(&elementary::ARCSEC).domain("# != 0 &").run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcSec"), a, &elementary::ARCSEC)),
    f("ArcCsc", "ArcSin[1/x]").args(1, 1).derivative(&["-1/(#^2 Sqrt[1-1/#^2])&"]).numeric(&elementary::ARCCSC).domain("# != 0 &").run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcCsc"), a, &elementary::ARCCSC)),
    f("ArcSinh", "the inverse of Sinh").args(1, 1).derivative(&["1/Sqrt[1+#^2]&"]).numeric(&elementary::ARCSINH).run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcSinh"), a, &elementary::ARCSINH)),
    f("ArcCosh", "the inverse of Cosh").args(1, 1).derivative(&["1/(Sqrt[#-1] Sqrt[#+1])&"]).numeric(&elementary::ARCCOSH).run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcCosh"), a, &elementary::ARCCOSH)),
    f("ArcTanh", "the inverse of Tanh").args(1, 1).derivative(&["1/(1-#^2)&"]).numeric(&elementary::ARCTANH).domain("#^2 != 1 &").run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcTanh"), a, &elementary::ARCTANH)),
    f("ArcCoth", "ArcTanh[1/x]").args(1, 1).derivative(&["1/(1-#^2)&"]).numeric(&elementary::ARCCOTH).domain("#^2 != 1 && # != 0 &").run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcCoth"), a, &elementary::ARCCOTH)),
    f("ArcSech", "ArcCosh[1/x]").args(1, 1).derivative(&["-1/(#^2 Sqrt[1/#-1] Sqrt[1/#+1])&"]).numeric(&elementary::ARCSECH).domain("# != 0 &").run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcSech"), a, &elementary::ARCSECH)),
    f("ArcCsch", "ArcSinh[1/x]").args(1, 1).derivative(&["-1/(#^2 Sqrt[1+1/#^2])&"]).numeric(&elementary::ARCCSCH).domain("# != 0 &").run(Exact, |cx, a| elementary::inverse(cx, Sym::new("ArcCsch"), a, &elementary::ARCCSCH)),
    f("ArcTan", "ArcTan[x] is the angle from -Pi/2 to Pi/2 with this tangent, ArcTan[x, y] the angle of the point (x, y)").args(1, 2).derivative(&["1/(1+#^2)&"]).numeric(&elementary::ANGLE).domain("#^2 + 1 != 0 &").run(Exact, elementary::arctan).examples(&[("ArcTan[1]", "1/4*Pi"), ("ArcTan[-1,0]", "Pi")]),
    // Numbers in the complex plane.
    f("Abs", "the absolute value").args(1, 1).numeric(&complex::ABS).derivative(&["Sign[#]&"]).run(Exact, abs).examples(&[("Abs[3+4I]", "5")]),
    f("Sign", "-1, 0 or 1 for real numbers, x/Abs[x] for others").args(1, 1).numeric(&complex::SIGN).run(Exact, complex::sign).examples(&[("Sign[-Pi]", "-1")]),
    // Any number of arguments, for patterns such as `Complex[__]`.
    f("Complex", "Complex[a, b] is the number a + b I").attrs(NUMERIC).run(Exact, |_, a| Ok(match a.iter().map(N::of).collect::<Option<Vec<N>>>().as_deref() {
        Some([x, y]) => Out::Done(C::new(x.clone(), y.clone()).expr()),
        _ => Out::Same,
    })).examples(&[("Complex[1,2]", "1+2I"), ("2+3I/.Complex[a_,b_]:>Complex[a,-b]", "2-3I")]),
    f("Rational", "Rational[p, q] is the fraction p/q of two integers").attrs(NUMERIC).run(Exact, |_, a| Ok(match a {
        [p, q] if p.as_int().is_some() && q.as_int().is_some() => Out::Eval(Expr::fn2(sym::TIMES, p.clone(), Expr::fn2(sym::POWER, q.clone(), Expr::from(-1)))),
        _ => Out::Same,
    })).examples(&[("Rational[6,8]", "3/4"), ("3/4/.Rational[p_,q_]:>{p,q}", "{3,4}")]),
    f("Positive", "is it a number above 0?").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| side(cx, &a[0], sym::GREATER)).examples(&[("Positive[{3,0,-Pi}]", "{True,False,False}")]),
    f("Negative", "is it a number below 0?").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| side(cx, &a[0], sym::LESS)).examples(&[("Negative[{3,0,-Pi}]", "{False,False,True}")]),
    f("NonNegative", "is it 0 or a number above?").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| side(cx, &a[0], sym::GREATER_EQUAL)).examples(&[("NonNegative[{3,0,-Pi}]", "{True,True,False}")]),
    f("NonPositive", "is it 0 or a number below?").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| side(cx, &a[0], sym::LESS_EQUAL)).examples(&[("NonPositive[{3,0,-Pi}]", "{False,True,True}")]),
    f("Re", "the real part").args(1, 1).numeric(&complex::RE).run(Exact, |cx, a| complex::part(cx, "Re", a)).examples(&[("Re[2+3I]", "2")]),
    f("Im", "the imaginary part").args(1, 1).numeric(&complex::IM).run(Exact, |cx, a| complex::part(cx, "Im", a)).examples(&[("Im[2+3I]", "3")]),
    f("Conjugate", "a - b I for a + b I").args(1, 1).numeric(&complex::CONJUGATE).run(Exact, |cx, a| complex::part(cx, "Conjugate", a)).examples(&[("Conjugate[2+3I]", "2-3I")]),
    f("Arg", "the angle of a complex number, above -Pi and up to Pi").args(1, 1).numeric(&complex::ARG).domain("# != 0 &").run(Exact, |cx, a| complex::part(cx, "Arg", a)).examples(&[("Arg[-1]", "Pi")]),
    f("ComplexExpand", "ComplexExpand[e] is e as real and imaginary part, for real names").args(1, 2).run(Exact, |cx, a| match &a[..] {
        [x] if x.is_list() => Ok(Out::Eval(Expr::fn2(sym::MAP, Expr::sym("ComplexExpand"), x.clone()))),
        _ => complex::expand(cx, a),
    }).examples(&[("ComplexExpand[(x+I y)^2]", "x^2-y^2+2 I x y"), ("ComplexExpand[Re[(x+I y)^2],{}]", "x^2-y^2")]),
    f("N", "N[e] in machine numbers, N[e, d] with d digits, all of them certain").args(1, 2).run(Certified, numbers).examples(&[("N[1/4]", "0.25"), ("N[Pi]", "3.141592653589793")]),
    // Whole numbers.
    f("EvenQ", "is it an even number?").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| is(cx, a, "EvenQ")),
    f("OddQ", "is it an odd number?").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| is(cx, a, "OddQ")),
    f("IntegerQ", "is it a whole number?").args(1, 1).run(Exact, |cx, a| is(cx, a, "IntegerQ")),
    f("Boole", "1 for True and 0 for False").attrs(LISTABLE).args(1, 1).run(Exact, |_, a| Ok(match a[0].as_sym() {
        Some(sym::TRUE) => Out::Done(1.into()),
        Some(sym::FALSE) => Out::Done(0.into()),
        _ => Out::Same,
    })).examples(&[("Boole[{2>1,1>2}]", "{1,0}")]),
    f("Sinc", "Sinc[x] is Sin[x]/x, and 1 at 0").args(1, 1).attrs(LISTABLE).run(Exact, complex::sinc).examples(&[("Sinc[{0,Pi/2}]", "{1,2/Pi}")]),
    f("UnitStep", "0 for negative numbers and 1 from 0 on").args(1, usize::MAX).numeric(&complex::UNIT_STEP).run(Exact, complex::unit_step).examples(&[("UnitStep[{-1,0,Pi}]", "{0,1,1}"), ("UnitStep[1,-1]", "0")]),
    f("NumberQ", "is it a number written out?").args(1, 1).run(Exact, |cx, a| is(cx, a, "NumberQ")),
    f("NumericQ", "is it a number, as Sin[1] is?").args(1, 1).run(Exact, |cx, a| is(cx, a, "NumericQ")).examples(&[("NumericQ[Sin[1]]", "True")]),
    f("PrimeQ", "is it a prime number? PrimeQ[z, GaussianIntegers -> True] asks among the numbers a + b I with whole a and b").attrs(LISTABLE).args(1, 2).run(Exact, |cx, a| match primes::gaussian(cx, a, "PrimeQ")? {
        Some(true) => Ok(said("With[{$r=Abs[Re[a1]],$i=Abs[Im[a1]]},If[$r==0||$i==0,PrimeQ[$r+$i]&&Mod[$r+$i,4]==3,PrimeQ[$r^2+$i^2]]]", a)),
        Some(false) => is_prime(cx, &a[..1]),
        None => Ok(Out::Same),
    }).examples(&[("PrimeQ[97]", "True")]),
    f("Mod", "Mod[m, n] is the remainder of m divided by n, with the sign of n").args(2, 3).numeric(&integers::MOD).domain("#2 != 0 &").run(Exact, integers::modulo).examples(&[("Mod[-1,3]", "2")]),
    f("Quotient", "the whole part of m/n").attrs(LISTABLE | NUMERIC).args(2, 3).domain("#2 != 0 &").run(Exact, integers::quotient).examples(&[("Quotient[-7,2]", "-4")]),
    f("Floor", "the greatest whole number up to x").args(1, 2).numeric(&integers::FLOOR).run(Exact, |cx, a| integers::rounded(cx, sym::FLOOR, a)).examples(&[("Floor[-5/2]", "-3")]),
    f("Ceiling", "the least whole number from x on").args(1, 2).numeric(&integers::CEILING).run(Exact, |cx, a| integers::rounded(cx, sym::CEILING, a)).examples(&[("Ceiling[Pi]", "4")]),
    f("Round", "the nearest whole number; halves go to the even one").args(1, 2).numeric(&integers::ROUND).run(Exact, |cx, a| integers::rounded(cx, Sym::new("Round"), a)).examples(&[("Round[5/2]", "2")]),
    f("IntegerPart", "x without the digits after the point").args(1, 1).numeric(&integers::TRUNCATE).run(Exact, |cx, a| integers::rounded(cx, Sym::new("IntegerPart"), a)).examples(&[("IntegerPart[-5/2]", "-2")]),
    f("FractionalPart", "x - IntegerPart[x]").args(1, 1).numeric(&integers::FRACTION).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::PLUS, a[0].clone(), Expr::fn2(sym::TIMES, Expr::from(-1), Expr::call("IntegerPart", a.to_vec())))))).examples(&[("FractionalPart[-5/2]", "-1/2")]),
    f("Max", "the greatest of the arguments").numeric(&integers::MAX).whole_lists().run(Exact, |cx, a| integers::extreme(cx, a, true)).examples(&[("Max[1,Pi,3]", "Pi"), ("Max[{1,{5}},2]", "5")]),
    f("Min", "the least of the arguments").numeric(&integers::MIN).whole_lists().run(Exact, |cx, a| integers::extreme(cx, a, false)).examples(&[("Min[{1,Pi},3]", "1")]),
    f("GCD", "the greatest common divisor").attrs(LISTABLE | NUMERIC).run(Exact, |cx, a| integers::divisors(cx, a, true)).examples(&[("GCD[12,18]", "6")]),
    f("LCM", "the least common multiple").attrs(LISTABLE | NUMERIC).run(Exact, |cx, a| integers::divisors(cx, a, false)).examples(&[("LCM[4,6]", "12")]),
    f("Factorial", "n!").args(1, 1).numeric(&integers::FACTORIAL).run(Exact, |cx, a| integers::factorial(cx, a, 0)).examples(&[("5!", "120")]),
    f("Factorial2", "n!! is n (n - 2) (n - 4) ...").attrs(LISTABLE | NUMERIC).args(1, 1).run(Exact, integers::factorial2).examples(&[("7!!", "105")]),
    f("Gamma", "Gamma[n] is (n - 1)! for whole numbers").args(1, 1).numeric(&integers::GAMMA).run(Exact, |cx, a| integers::factorial(cx, a, -1)).examples(&[("Gamma[5]", "24"), ("Gamma[1/2]", "Sqrt[Pi]")]),
    f("Binomial", "n choose k").attrs(LISTABLE | NUMERIC).args(2, 2).run(Exact, integers::binomial).examples(&[("Binomial[5,2]", "10")]),
    // Polynomials and their quotients.
    f("Expand", "multiplies out; Expand[e, x] leaves what is free of x as it is, Expand[e, Modulus -> n] takes the coefficients modulo n").args(1, 2).run(Exact, |cx, a| match a.get(1) {
        None => map(cx, a, &poly::expand),
        Some(o) if o.args_if(sym::RULE).is_some_and(|r| r[0].is_sym("Modulus")) => Ok(said("PolynomialMod[Expand[a1],Last[a2]]", a)),
        Some(o) if o.args_if(sym::RULE).is_some() || o.head_name() == Some("DomainOf") => Ok(Out::Same),
        Some(x) => map(cx, a, &|cx, e| poly::expand_in(cx, e, x)),
    }).examples(&[("Expand[(x+1)^2]", "1+2x+x^2")]),
    f("ExpandAll", "multiplies out everywhere").args(1, 1).run(Exact, |cx, a| map(cx, a, &poly::expand_all)).examples(&[("ExpandAll[Sin[x(x+1)]]", "Sin[x+x^2]")]),
    f("Factor", "writes a polynomial or a quotient as a product").args(1, 1).run(Exact, |cx, a| map(cx, a, &poly::factor)).examples(&[("Factor[x^2-1]", "(x-1)*(x+1)")]),
    f("FactorTerms", "takes the common number out").args(1, 1).run(Exact, |cx, a| map(cx, a, &poly::factor_terms)).examples(&[("FactorTerms[2x+4]", "2*(x+2)")]),
    f("Together", "writes sums of quotients over one denominator").args(1, 1).run(Exact, |cx, a| map(cx, a, &poly::together)).examples(&[("Together[1/x+1/y]", "(x+y)/(x*y)")]),
    f("Cancel", "cancels common factors").args(1, 1).run(Exact, |cx, a| map(cx, a, &poly::cancel)),
    f("Apart", "Apart[e] and Apart[e, x] write a quotient as a sum of simple ones").args(1, 2).run(Exact, |cx, a| map(cx, a, &|cx, e| poly::apart(cx, e, a.get(1)))).examples(&[("Apart[1/(x^2-1)]", "1/2/(x-1)-1/2/(x+1)")]),
    f("Numerator", "what stands above the line").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| Ok(Out::Done(poly::sides(cx, &a[0])?.0))).examples(&[("Numerator[2x/y]", "2*x")]),
    f("Denominator", "what stands below the line").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| Ok(Out::Done(poly::sides(cx, &a[0])?.1))).examples(&[("Denominator[2x/y]", "y")]),
    f("Collect", "Collect[e, x] puts terms with the same power of x together, Collect[e, x, f] applies f to what they are multiplied with").args(2, 3).run(Exact, |cx, a| map(cx, a, &|cx, e| poly::collect(cx, e, list(&a[1]), a.get(2)))).examples(&[("Collect[a x+b x+c,x]", "c+(a+b)*x")]),
    f("Coefficient", "Coefficient[e, x, n] is what x^n is multiplied with").args(2, 3).run(Exact, poly::coefficient).examples(&[("Coefficient[(x+1)^3,x,2]", "3")]),
    f("CoefficientList", "the coefficients, beginning with that of x^0; CoefficientList[p, x, n] makes n of them").args(2, 3).run(Exact, |cx, a| if a.len() > 2 { Ok(said("PadRight[CoefficientList[a1,a2],Flatten[{a3}]]", a)) } else { Ok(Out::Done(poly::coefficient_list(cx, &a[0], list(&a[1]))?)) }).examples(&[("CoefficientList[(x+1)^2,x]", "{1,2,1}")]),
    f("Exponent", "the highest power of x").args(2, 3).run(Exact, poly::exponent).examples(&[("Exponent[x^3+x,x]", "3")]),
    f("PolynomialQ", "PolynomialQ[e, x] says whether e is written as a polynomial in x, PolynomialQ[e] in all names of it").args(1, 2).run(Exact, |cx, a| {
        let names = match a.get(1) {
            Some(x) => list(x).to_vec(),
            None => {
                let mut v: Vec<Expr> = vec![];
                a[0].visit(&mut |t| { if t.as_sym().is_some_and(|s| !cx.is_built_in(s)) && !v.contains(t) { v.push(t.clone()) } true });
                v
            }
        };
        Ok(Out::Done(Expr::bool(poly::is_polynomial(cx, &a[0], &names)?)))
    }).examples(&[("PolynomialQ[x^2+y,x]", "True")]),
    f("Variables", "the names a polynomial is written in").args(1, 1).run(Exact, |cx, a| Ok(Out::Done(poly::variables(cx, &a[0])?))).examples(&[("Variables[x+y^2]", "{x,y}")]),
    f("PolynomialGCD", "the greatest common divisor of polynomials").args(1, usize::MAX).run(Exact, |cx, a| poly::gcd(cx, a, false)).examples(&[("PolynomialGCD[x^2-1,x^2+2x+1]", "x+1")]),
    f("PolynomialLCM", "the least common multiple of polynomials").args(1, usize::MAX).run(Exact, |cx, a| poly::gcd(cx, a, true)).examples(&[("PolynomialLCM[x,x y]", "x*y")]),
    f("PolynomialQuotient", "PolynomialQuotient[p, q, x]").args(3, 3).run(Exact, |cx, a| Ok(Out::Done(poly::divide(cx, &a[0], &a[1], &a[2])?.0))).examples(&[("PolynomialQuotient[x^2+1,x-1,x]", "x+1")]),
    f("PolynomialRemainder", "PolynomialRemainder[p, q, x]").args(3, 3).run(Exact, |cx, a| Ok(Out::Done(poly::divide(cx, &a[0], &a[1], &a[2])?.1))).examples(&[("PolynomialRemainder[x^2+1,x-1,x]", "2")]),
    f("PolynomialMod", "the coefficients modulo a number, or the remainder by a polynomial").args(2, 2).run(Exact, poly::reduce).examples(&[("PolynomialMod[5x+7,3]", "2*x+1")]),
    f("Resultant", "Resultant[p, q, x] is 0 where p and q have a common root").args(3, 3).run(Exact, |cx, a| Ok(poly::resultant(cx, &a[0], &a[1], &a[2])?.map_or(Out::Same, Out::Done))).examples(&[("Resultant[x^2-1,x-a,x]", "a^2-1")]),
    f("Discriminant", "Discriminant[p, x] is 0 where p has a double root; Discriminant[p, x, Modulus -> n] is taken modulo n").args(2, 3).run(Exact, |cx, a| if let Some(o) = a.get(2) {
        match o.args_if(sym::RULE) {
            Some([k, n]) if k.is_sym("Modulus") && n.as_i64().is_some_and(|n| n >= 0) => Ok(said(if n.is_int(0) { "Discriminant[a1,a2]" } else { "PolynomialMod[Discriminant[a1,a2],Last[a3]]" }, a)),
            _ => cx.refuse(Kind::Unsupported, "Discriminant knows the option Modulus, a whole number"),
        }
    } else { Ok(poly::discriminant(cx, &a[0], &a[1])?.map_or(Out::Same, Out::Done)) }).examples(&[("Discriminant[a x^2+b x+c,x]", "b^2-4 a c")]),
    // Other forms of the same thing.
    f("SymmetricPolynomial", "SymmetricPolynomial[k, {x, y, ...}] is the sum of all products of k of these").args(2, 2).run(Exact, |cx, a| match (a[0].as_i64(), a[1].args_if(sym::LIST)) {
        (Some(k), Some(v)) if k >= 0 && k as usize <= v.len() => Ok(said("Total[Apply[Times,Subsets[a2,{a1}],{1}]]", a)),
        (Some(_), Some(_)) => cx.refuse(Kind::Input, "There are not so many names, so there is no product of them"),
        _ => Ok(Out::Same),
    }).examples(&[("SymmetricPolynomial[2,{x,y,z}]", "x*y+x*z+y*z")]),
    f("SymmetricReduction", "SymmetricReduction[f, {x, y}, {p, q}] writes f in p = x + y and q = x y, and gives what is left that is not symmetric").args(2, 3).run(Exact, poly::symmetric).examples(&[("SymmetricReduction[x^2+y^2,{x,y},{p,q}]", "{p^2-2*q,0}")]),
    f("FromCoefficientRules", "FromCoefficientRules[{{2, 0} -> 1, {0, 1} -> 3}, {x, y}] is x^2 + 3 y").args(2, 2).run(Exact, |cx, a| {
        let names = list(&a[1]).len();
        let Some(rules) = a[0].args_if(sym::LIST) else { return if cx.is_open(&a[0]) { Ok(Out::Same) } else { cx.refuse(Kind::Input, "FromCoefficientRules needs a list of rules such as {2} -> 1") } };
        if rules.iter().any(|r| r.args_if(sym::RULE).is_none_or(|r| !r[0].is_list() || r[0].len() != names)) {
            return cx.refuse(Kind::Input, format!("Every rule needs a list of {names} exponents, as in {{2}} -> 1"));
        }
        Ok(said("Total[Map[Last[#] Times@@(Flatten[{a2}]^First[#])&,a1]]", a))
    }).examples(&[("FromCoefficientRules[{{2}->1,{0}->3},x]", "x^2+3")]),
    f("FactorSquareFreeList", "the factors of a polynomial by how often they occur, each without a square, with the number in front first").args(1, 1).run(Exact, |cx, a| poly::square_free(cx, &a[0], true)).examples(&[("FactorSquareFreeList[2 (x+1)^2 (x^2-1)]", "{{2,1},{x-1,1},{x+1,3}}")]),
    f("FactorSquareFree", "a polynomial as a product of powers of factors without a square, which are not split further").args(1, 1).run(Exact, |cx, a| poly::square_free(cx, &a[0], false)).examples(&[("FactorSquareFree[x^3-x^2-x+1]", "(x-1)^2*(x+1)")]),
    f("PolynomialExtendedGCD", "PolynomialExtendedGCD[p, q, x] is {g, {s, t}} with s p + t q == g, the greatest common divisor").args(3, 3).run(Exact, |cx, a| if a[2].as_sym().is_some() { poly::extended(cx, a) } else { Ok(Out::Same) }).examples(&[("PolynomialExtendedGCD[x+1,x-1,x]", "{1,{1/2,-1/2}}")]),
    f("PositiveDefiniteMatrixQ", "is x . m . x greater than 0 for every x but 0?").args(1, 1).run(Exact, |cx, a| given::definite(cx, a, "PositiveDefiniteMatrixQ", |s| s == [true, false, false])).examples(&[("PositiveDefiniteMatrixQ[{{2,1},{1,2}}]", "True"), ("PositiveDefiniteMatrixQ[{{1,2},{2,1}}]", "False")]),
    f("PositiveSemidefiniteMatrixQ", "is x . m . x never less than 0?").args(1, 1).run(Exact, |cx, a| given::definite(cx, a, "PositiveSemidefiniteMatrixQ", |s| !s[2])).examples(&[("PositiveSemidefiniteMatrixQ[{{1,1},{1,1}}]", "True")]),
    f("NegativeDefiniteMatrixQ", "is x . m . x less than 0 for every x but 0?").args(1, 1).run(Exact, |cx, a| given::definite(cx, a, "NegativeDefiniteMatrixQ", |s| s == [false, false, true])).examples(&[("NegativeDefiniteMatrixQ[{{-2,1},{1,-2}}]", "True")]),
    f("NegativeSemidefiniteMatrixQ", "is x . m . x never greater than 0?").args(1, 1).run(Exact, |cx, a| given::definite(cx, a, "NegativeSemidefiniteMatrixQ", |s| !s[0])).examples(&[("NegativeSemidefiniteMatrixQ[{{-1,1},{1,-1}}]", "True")]),
    f("IndefiniteMatrixQ", "is x . m . x greater than 0 for some x and less than 0 for another?").args(1, 1).run(Exact, |cx, a| given::definite(cx, a, "IndefiniteMatrixQ", |s| s[0] && s[2])).examples(&[("IndefiniteMatrixQ[{{1,2},{2,1}}]", "True")]),
    f("Root", "Root[f, k] is the k-th root of the polynomial f, as in Root[#^3 - 2 &, 1]: the real ones come first, from the least to the greatest, then the others by their real parts").args(2, 2).run(Exact, roots::root).examples(&[("Root[#^2-2&,2]", "Sqrt[2]")]),
    f("ToRadicals", "writes Root[f, k] in square roots and the like, where that is possible").args(1, 1).run(Exact, roots::to_radicals).examples(&[("ToRadicals[Root[2#-1&,1]]", "1/2")]),
    f("RootReduce", "a number made of roots in one way: rational, with one square root, or as Root[f, k]").attrs(LISTABLE).args(1, 1).run(Exact, roots::reduced).examples(&[("RootReduce[7/3]", "7/3")]),
    f("TrigExpand", "takes sums and multiples of angles apart").args(1, 1).run(Exact, |cx, a| transform::run(cx, &a[0], transform::trig_expand)).examples(&[("TrigExpand[Sin[x+y]]", "Cos[y]Sin[x]+Cos[x]Sin[y]")]),
    f("TrigReduce", "writes products of sines and cosines as sums").args(1, 1).run(Exact, |cx, a| transform::run(cx, &a[0], transform::trig_reduce)).examples(&[("TrigReduce[Sin[x]^2]", "1/2-Cos[2x]/2")]),
    f("TrigFactor", "writes sums of sines and cosines as products").args(1, 1).run(Exact, |cx, a| transform::run(cx, &a[0], transform::trig_factor)).examples(&[("TrigFactor[1-Cos[x]]", "2Sin[x/2]^2")]),
    f("TrigToExp", "writes trigonometric functions and their inverses with E^x and Log").args(1, 1).run(Exact, |cx, a| transform::run(cx, &a[0], transform::to_exp)).examples(&[("TrigToExp[Cosh[x]]", "E^x/2+E^(-x)/2")]),
    f("ExpToTrig", "writes E^x with Cosh and Sinh, or Cos and Sin").args(1, 1).run(Exact, |cx, a| transform::run(cx, &a[0], transform::from_exp)).examples(&[("ExpToTrig[E^(I x)]", "Cos[x]+I Sin[x]")]),
    f("PowerExpand", "takes powers and logarithms of products apart, for positive names").args(1, 2).run(Exact, |cx, a| under(a, "PowerExpand").map_or_else(|| transform::run(cx, &a[0], |cx, e| transform::power_expand(cx, e, false, false)), Ok)).examples(&[("PowerExpand[Log[x y]]", "Log[x]+Log[y]")]),
    f("LogExpand", "takes logarithms of products and powers apart, for positive names").args(1, 2).run(Exact, |cx, a| under(a, "LogExpand").map_or_else(|| transform::run(cx, &a[0], |cx, e| transform::power_expand(cx, e, true, false)), Ok)).examples(&[("LogExpand[Log[x^2 y]]", "2Log[x]+Log[y]")]),
    f("LogCombine", "writes sums of logarithms as one, for positive names").args(1, 2).run(Exact, |cx, a| under(a, "LogCombine").map_or_else(|| transform::run(cx, &a[0], |cx, e| transform::log_combine(cx, e, false)), Ok)).examples(&[("LogCombine[Log[x]+2Log[y]]", "Log[x y^2]")]),
    f("FunctionExpand", "writes functions in simpler ones").args(1, 2).run(Exact, |cx, a| under(a, "FunctionExpand").map_or_else(|| transform::run(cx, &a[0], transform::function_expand), Ok)).examples(&[("FunctionExpand[Sin[Pi/8]]", "Sqrt[2-Sqrt[2]]/2"), ("FunctionExpand[Gamma[x+1]]", "x Gamma[x]")]),
    f("Simplify", "Simplify[e, p] looks for the shortest form of e, where p holds; ComplexityFunction -> f measures with f").attrs(CASES).args(1, 4).search(|cx, a| simplify::simplify(cx, a, false), simplify::says),
    f("FullSimplify", "like Simplify, with more ways and more time").attrs(CASES).args(1, 4).search(|cx, a| simplify::simplify(cx, a, true), simplify::says).examples(&[("FullSimplify[(E^x+E^(-x))/2]", "Cosh[x]")]),
    f("LeafCount", "how many numbers and names a formula is made of").attrs(GENERIC).args(1, 1).run(Exact, |_, a| Ok(Out::Done(simplify::leaves(&a[0]).into()))).examples(&[("LeafCount[1+x^2]", "5")]),
    f("Integrate", "an antiderivative of a polynomial").attrs(HOLD_ALL | CASES).args(2, 2).search(integrate, |a, v, claim| {
        *claim == Expr::fn2(sym::EQUAL, Expr::fn2(sym::D, v.clone(), a[1].clone()), a[0].clone())
    }).examples(&[("Integrate[x^2,x]", "x^3/3")]),
];

/// `h[e, p]` is `h[e]` where `p` holds.
fn under(a: &[Expr], h: &str) -> Option<Out> {
    let [e, p] = a else { return None };
    Some(Out::Eval(Expr::fn2(sym::ASSUMING, p.clone(), Expr::fn1(Sym::new(h), e.clone()))))
}
/// The elements of a list, or the one thing that stands for one.
fn list(e: &Expr) -> &[Expr] {
    e.args_if(sym::LIST).unwrap_or(std::slice::from_ref(e))
}
fn map(cx: &mut Cx, a: &[Expr], f: &dyn Fn(&mut Cx, &Expr) -> Result<Expr, Stop>) -> R {
    Ok(Out::Done(poly::each(cx, &a[0], f)?))
}
/// A name is no number, so these say False of it. Not where it stands for every number, or where something is said about it.
fn is(cx: &mut Cx, a: &[Expr], h: &str) -> R {
    if integers::is_number(cx, a, h) || !cx.varies(&a[0]) {
        if matches!(h, "EvenQ" | "OddQ" | "PrimeQ") && a[0].as_sym().is_some_and(|s| !cx.is_built_in(s)) {
            cx.note(format!("{h} is False for a name without a value, because that is no number"));
        }
        return Ok(Out::Done(Expr::bool(integers::is_number(cx, a, h))));
    }
    let of = |d: &str| Expr::fn2(sym::ELEMENT, a[0].clone(), Expr::sym(d));
    let whole = matches!(h, "EvenQ" | "OddQ" | "IntegerQ" | "PrimeQ").then(|| cx.decide(&of("Integers"))).flatten();
    let is = match h {
        _ if whole == Some(false) => whole,
        "IntegerQ" => whole,
        "EvenQ" => cx.even(&a[0]),
        "OddQ" => cx.even(&a[0]).map(|e| !e),
        "PrimeQ" => cx.decide(&of("Primes")),
        _ => None,
    };
    Ok(is.map_or(Out::Same, |b| Out::Done(Expr::bool(b))))
}
fn is_prime(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].as_int().is_some() { integers::is_prime(cx, a) } else { is(cx, a, "PrimeQ") }
}
/// Whoever asks for 10 digits gets 10 that are right.
fn numbers(cx: &mut Cx, a: &[Expr]) -> R {
    // A root is known by its number among all of them, and gets its digits from the radicals
    if a[0].any(&mut |t| t.head_name() == Some("Root") && t.len() == 2) {
        let e = cx.value(&Expr::call("ToRadicals", vec![a[0].clone()]))?;
        if !e.any(&mut |t| t.head_name() == Some("Root")) {
            return Ok(Out::Eval(Expr::call("N", std::iter::once(e).chain(a[1..].iter().cloned()).collect())));
        }
    }
    let d = match a.get(1) {
        None => None,
        Some(d) if d.head_name() == Some("MachinePrecision") || d.as_sym().is_some_and(|s| s.name() == "MachinePrecision") => None,
        Some(d) => match d.as_i64().filter(|d| (1..=quod_expr::MOST_DIGITS as i64).contains(d)) {
            Some(d) => Some(d as u32),
            None if cx.is_open(d) => return Ok(Out::Same),
            None => return cx.refuse(Kind::Input, format!("{} is no number of digits", d.text(60).0)),
        },
    };
    Ok(Out::Eval(digits::numbers(cx, &a[0], d)?))
}
fn root(cx: &mut Cx, x: &Expr, n: i64) -> R {
    let r = Expr::frac(1, n);
    Ok(arith::power(cx, x, &r)?.map_or_else(|| Out::Eval(Expr::fn2(sym::POWER, x.clone(), r)), Out::Done))
}
/// A machine number at once, so that `Log10[1000.]` is 3 and not nearly 3.
fn to_base(cx: &mut Cx, x: &Expr, b: i64, f: fn(f64) -> f64) -> R {
    if let Some(v) = x.as_real().filter(|v| *v > 0.0).map(f).filter(|v| v.is_finite() && *v != 0.0) {
        cx.machine();
        return Ok(Out::Done(Expr::real(v)));
    }
    Ok(Out::Eval(Expr::fn2(sym::LOG, b.into(), x.clone())))
}
/// On which side of 0 is it? A number that is not real is on none.
fn side(cx: &mut Cx, x: &Expr, op: Sym) -> R {
    let zero = |op, x: &Expr| Expr::fn2(op, x.clone(), 0.into());
    let known = cx.decide(&zero(op, x)).or_else(|| cx.decide(&Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS))).filter(|real| !real));
    Ok(known.map_or(Out::Same, |b| Out::Done(Expr::bool(b))))
}
/// The real root: that of a negative number is negative, and there is none for an even n.
fn surd(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, Some(n)) = (&a[0], a[1].as_i64().filter(|n| *n > 0)) else { return Ok(Out::Same) };
    let le = Expr::fn2(sym::LESS, x.clone(), Expr::from(0));
    match cx.decide(&le) {
        Some(true) if n % 2 == 0 => cx.refuse(Kind::Undefined, format!("{} has no real root of order {n}", x.text(60).0)),
        Some(true) => {
            let y = arith::times(cx, &[Expr::from(-1), x.clone()])?;
            Ok(Out::Eval(Expr::fn2(sym::TIMES, Expr::from(-1), Expr::fn2(sym::POWER, y, Expr::frac(1, n)))))
        }
        Some(false) => root(cx, x, n),
        None => Ok(Out::Same),
    }
}
fn abs(cx: &mut Cx, a: &[Expr]) -> R {
    // Beside itself it says nothing new, and what was looked at does not matter.
    Ok(match complex::abs(cx, &a[0])? {
        Some(v) if v.args_if(sym::ABS).is_none_or(|x| x != a) => {
            cx.needs(&a[0], std::slice::from_ref(&v))?;
            Out::Done(v)
        }
        _ => Out::Same,
    })
}
/// The numeric function for a head and a number of arguments, among those of this package.
pub fn numeric(h: &Expr, n: usize) -> Option<quod_code::Func> {
    static ALL: OnceLock<HashMap<Sym, &'static Function>> = OnceLock::new();
    let all = ALL.get_or_init(|| FUNCTIONS.iter().filter(|f| f.numeric.is_some()).map(|f| (Sym::new(f.name), f)).collect());
    all.get(&h.as_sym()?).filter(|f| f.takes(n))?.numeric.map(quod_code::Func::Known)
}
