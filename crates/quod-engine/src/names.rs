//! The names that mean something to the algorithms here and to the reader of questions, and what it says about a result that
//! one of them is left in it. The table of functions, with their arguments, is the kernel's.
use quod_expr::{Expr, Node};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Mathematical functions, whose unevaluated form is a value, as Sin[1] is, and structure and programming.
const PLAIN: &str = "Sin Cos Tan Cot Sec Csc ArcSin ArcCos Sinh Cosh Tanh ArcSinh ArcCosh ArcTanh Exp Sqrt Cbrt Abs Sign IntegerPart FractionalPart Factorial Re Im Conjugate Arg Minus ArcTan \
    Log Floor Ceiling Round Gamma Fibonacci Erf Binomial Subtract Divide Divisible Mod Quotient PowerMod Plus Times GCD LCM Max Min Power Piecewise UnitStep Boole List \
    Sequence Hold Alternatives And Or SameQ UnsameQ CompoundExpression Print StringJoin Join Union Clear Dot Which Equal Unequal Less Greater LessEqual GreaterEqual \
    Intersection Complement Part Derivative Switch Rule RuleDelayed Set SetDelayed AddTo SubtractFrom TimesBy DivideBy Pattern Condition PatternTest ReplaceAll ReplaceRepeated \
    MatchQ MemberQ FreeQ MapApply MapIndexed Take Drop Append Prepend ConstantArray Position Module With Block MapThread Array GroupBy MaximalBy MinimalBy SortBy Tuples \
    Integer Real Rational Complex String Symbol All Automatic None Direction FromAbove FromBelow Not Increment Decrement HoldForm ReleaseHold Evaluate Identity HoldPattern \
    Verbatim Length Rest Most Reverse Accumulate Head StringLength ToString StringReverse ToUpperCase ToLowerCase Characters ToExpression IntegerQ NumberQ NumericQ ListQ AtomQ \
    StringQ EvenQ OddQ PrimeQ Positive Negative C Counts If While Optional Except Sort First Last Flatten DeleteDuplicates Tally Differences Permutations Subsets Throw Cases \
    Count DeleteCases Map Apply Select Fold FoldList FixedPoint Range Catch Function Nest NestList NestWhile For Partition O Return Out Slot SlotSequence Blank BlankSequence \
    BlankNullSequence Break Continue RandomInteger RandomReal";
/// What should have computed something, as Integrate should.
const OPERATIONS: &str = "Assuming D Integrate Sum Product NIntegrate Table Do Limit Solve NSolve Roots Reduce Simplify FullSimplify Expand ExpandAll Factor Series N Apart DSolve Coefficient \
    FindRoot CoefficientList Exponent GroebnerBasis Collect Plot PolynomialGCD PolynomialLCM PolynomialQuotient PolynomialRemainder TangentLine Together Cancel TrigExpand \
    TrigReduce TrigFactor Numerator Denominator Normal Det Inverse RowReduce MatrixRank NullSpace Tr IdentityMatrix DiagonalMatrix Eigenvalues Eigenvectors Eigensystem \
    FunctionDomain FactorInteger EulerPhi MoebiusMu Prime PrimePi Divisors Mean Median Variance StandardDeviation Total CharacteristicPolynomial MatrixPower LinearSolve Cross \
    DivisorSigma NextPrime Transpose Norm Rationalize FromDigits IntegerDigits";
/// Operations that nothing here can do or read. Left in a result, they mean the same.
const OTHERS: &str = "Minimize Maximize NMinimize NMaximize MinValue MaxValue ArgMin ArgMax FindMinimum FindMaximum NDSolve NDSolveValue DSolveValue RSolve RecurrenceTable Refine FunctionExpand \
    ComplexExpand PowerExpand LaplaceTransform InverseLaplaceTransform FourierTransform InverseFourierTransform ZTransform Residue FindInstance Resolve Eliminate SolveAlways \
    NSum NProduct NLimit Fit FindFit Interpolation Expectation Probability Plot3D ContourPlot ParametricPlot ListPlot Manipulate";
/// Mathematical functions that have a value here at most, and no rules; a derivative of one is not a result.
const FOREIGN: &str = "Sech Csch Coth Zeta BesselJ BesselY BesselI BesselK Erfc Erfi PolyLog LogGamma Beta Hypergeometric2F1 Hypergeometric1F1 LegendreP ChebyshevT ChebyshevU HermiteH LaguerreL AiryAi AiryBi \
    ExpIntegralEi ExpIntegralE SinIntegral CosIntegral EllipticK EllipticE EllipticF ProductLog PolyGamma Digamma StruveH FresnelS FresnelC LerchPhi DirichletEta \
    HarmonicNumber";
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    Operation,
    Other,
}
fn kind(name: &str) -> Option<Kind> {
    static T: OnceLock<HashMap<&'static str, Kind>> = OnceLock::new();
    let all = [(OTHERS, Kind::Other), (OPERATIONS, Kind::Operation), (PLAIN, Kind::Plain)];
    T.get_or_init(|| all.iter().flat_map(|(ns, k)| ns.split(' ').map(|n| (n, *k))).collect()).get(name).copied()
}
/// Does the reader or an algorithm know this name?
pub fn known(name: &str) -> bool {
    kind(name).is_some_and(|k| k != Kind::Other)
}
/// True when e still contains an operation that was returned undone: an unevaluated
/// Integrate, Solve, Minimize, Assuming and the like, or the derivative of a known function
/// that Quod could not differentiate. Unevaluated mathematical functions (Sin[1], Zeta[3]) and
/// unknown user functions are values, not undone work.
pub fn is_unevaluated(e: &Expr) -> bool {
    let Node::Fn(h, a) = e.node() else { return false };
    let undone = match h.as_sym().map(|s| s.name()) {
        Some("Hold" | "HoldForm") => return false, // held on purpose
        Some(n) => kind(n).is_some_and(|k| k != Kind::Plain),
        // Derivative[n][f] applied to arguments
        None => match h.node() {
            Node::Fn(d, g) if d.head_name() == Some("Derivative") && !a.is_empty() => {
                g.first().and_then(|f| f.as_sym()).is_some_and(|f| known(f.name()) || FOREIGN.split(' ').any(|w| w == f.name()))
            }
            _ => false,
        },
    };
    undone || is_unevaluated(h) || a.iter().any(is_unevaluated)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_name_the_engine_handles_is_known() {
        let src = [include_str!("funcs.rs"), include_str!("numeric.rs"), include_str!("searches.rs")].concat();
        for lit in src.split('"').skip(1).step_by(2) {
            let name = lit.chars().next().is_some_and(|c| c.is_ascii_uppercase()) && lit.chars().all(|c| c.is_ascii_alphanumeric());
            if name && !quod_expr::is_constant(lit) {
                assert!(known(lit) || FOREIGN.split(' ').any(|w| w == lit), "{lit} is handled but not in the lists");
            }
        }
    }
    #[test]
    fn unevaluated_operations() {
        let u = |t: &str| is_unevaluated(&quod_expr::parse(t).unwrap());
        for t in ["Minimize[x^2, x]", "NDSolve[y'[x] == y[x], y, x]", "Derivative[1][Zeta][x]", "Assuming[x > 0, Sqrt[x^2]]", "1 + Integrate[f[x], x]", "Derivative[2][Sin][x]"] {
            assert!(u(t), "{t}");
        }
        for t in ["Sin[1]", "Zeta[3]", "f[x]", "Derivative[1][f][x]", "Hold[Integrate[x, x]]", "{1, x -> 2}"] {
            assert!(!u(t), "{t}");
        }
    }
}
