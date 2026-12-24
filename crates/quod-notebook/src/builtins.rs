//! Names offered while typing, with how each is used. Only functions the engine has.

/// (name, usage, what it does)
pub const BUILTINS: &[(&str, &str, &str)] = &[
    ("Abs", "Abs[x]", "absolute value"),
    ("And", "p && q", "both are true"),
    ("Apart", "Apart[expr, x]", "split into partial fractions"),
    ("Apply", "f @@ list", "use the elements of a list as arguments"),
    ("ArcCos", "ArcCos[x]", "inverse cosine"),
    ("ArcSin", "ArcSin[x]", "inverse sine"),
    ("ArcTan", "ArcTan[x]", "inverse tangent"),
    ("Array", "Array[f, n]", "list of f[1] to f[n]"),
    ("Binomial", "Binomial[n, k]", "ways to choose k of n"),
    ("Block", "Block[{x = 1}, body]", "temporary values for global names"),
    ("Cancel", "Cancel[expr]", "cancel common factors"),
    ("Cases", "Cases[list, pattern]", "elements that match a pattern"),
    ("Ceiling", "Ceiling[x]", "round up"),
    ("Clear", "Clear[x, y]", "forget definitions"),
    ("Coefficient", "Coefficient[poly, x, n]", "coefficient of x^n"),
    ("CoefficientList", "CoefficientList[poly, x]", "all coefficients, constant first"),
    ("Collect", "Collect[expr, x]", "group by powers of x"),
    ("Conjugate", "Conjugate[z]", "complex conjugate"),
    ("Cos", "Cos[x]", "cosine, x in radians"),
    ("Cosh", "Cosh[x]", "hyperbolic cosine"),
    ("Count", "Count[list, pattern]", "how many elements match"),
    ("Cross", "Cross[u, v]", "cross product of vectors"),
    ("D", "D[f, x]", "derivative; D[f, {x, n}] for the nth"),
    ("DSolve", "DSolve[y'[x] == y[x], y, x]", "solve a differential equation"),
    ("Denominator", "Denominator[expr]", "bottom of a fraction"),
    ("Det", "Det[m]", "determinant of a matrix"),
    ("DiagonalMatrix", "DiagonalMatrix[{a, b}]", "matrix with this diagonal"),
    ("Divisors", "Divisors[n]", "all divisors of n"),
    ("Do", "Do[body, {k, 1, n}]", "repeat for each k"),
    ("Dot", "a . b", "matrix or vector product"),
    ("Eigenvalues", "Eigenvalues[m]", "eigenvalues of a matrix"),
    ("Eigenvectors", "Eigenvectors[m]", "eigenvectors of a matrix"),
    ("Erf", "Erf[x]", "error function"),
    ("EulerPhi", "EulerPhi[n]", "numbers up to n that share no factor with it"),
    ("EvenQ", "EvenQ[n]", "is n even?"),
    ("Exp", "Exp[x]", "e to the x"),
    ("Expand", "Expand[expr]", "multiply out"),
    ("Exponent", "Exponent[poly, x]", "degree in x"),
    ("Factor", "Factor[poly]", "write as a product"),
    ("FactorInteger", "FactorInteger[n]", "prime factors with exponents"),
    ("Factorial", "n!", "product of 1 to n"),
    ("Fibonacci", "Fibonacci[n]", "nth Fibonacci number"),
    ("FindRoot", "FindRoot[eqn, {x, start}]", "numerical root near a point"),
    ("Floor", "Floor[x]", "round down"),
    ("Fold", "Fold[f, start, list]", "combine a list step by step"),
    ("FoldList", "FoldList[f, start, list]", "all steps of Fold"),
    ("For", "For[i = 0, i < n, i++, body]", "loop with a counter"),
    ("FreeQ", "FreeQ[expr, x]", "does x not appear?"),
    ("FullSimplify", "FullSimplify[expr]", "simplify, trying harder"),
    ("Function", "Function[x, body]", "unnamed function; also body with # and &"),
    ("FunctionDomain", "FunctionDomain[f, x]", "where f is a real number"),
    ("GCD", "GCD[a, b]", "greatest common divisor"),
    ("Gamma", "Gamma[x]", "gamma function"),
    ("GroebnerBasis", "GroebnerBasis[{p, q}, {x, y}]", "canonical basis of an ideal"),
    ("IdentityMatrix", "IdentityMatrix[n]", "n by n identity matrix"),
    ("If", "If[test, yes, no]", "choose by a condition"),
    ("Im", "Im[z]", "imaginary part"),
    ("Integrate", "Integrate[f, {x, a, b}]", "integral; leave out a and b for an antiderivative"),
    ("Inverse", "Inverse[m]", "inverse matrix"),
    ("LCM", "LCM[a, b]", "least common multiple"),
    ("Limit", "Limit[f, x -> a]", "limit as x approaches a"),
    ("LinearSolve", "LinearSolve[m, b]", "solve m.x == b"),
    ("Log", "Log[x]", "natural logarithm; Log[b, x] to base b"),
    ("Manipulate", "Manipulate[expr, {a, 0, 10}]", "move inputs and watch the result"),
    ("Map", "f /@ list", "apply f to each element"),
    ("MatrixRank", "MatrixRank[m]", "rank of a matrix"),
    ("Max", "Max[a, b]", "largest"),
    ("Mean", "Mean[list]", "average"),
    ("Median", "Median[list]", "middle value"),
    ("MemberQ", "MemberQ[list, x]", "is x in the list?"),
    ("Min", "Min[a, b]", "smallest"),
    ("Mod", "Mod[m, n]", "remainder of m divided by n"),
    ("Module", "Module[{x = 1}, body]", "code with its own variables"),
    ("N", "N[expr, digits]", "decimal value"),
    ("NIntegrate", "NIntegrate[f, {x, a, b}]", "numerical integral"),
    ("NSolve", "NSolve[eqn, x]", "decimal solutions"),
    ("Nest", "Nest[f, x, n]", "apply f n times"),
    ("NestList", "NestList[f, x, n]", "all steps of Nest"),
    ("NextPrime", "NextPrime[n]", "smallest prime above n"),
    ("Norm", "Norm[v]", "length of a vector"),
    ("Not", "!p", "the opposite"),
    ("NullSpace", "NullSpace[m]", "vectors that m sends to zero"),
    ("Numerator", "Numerator[expr]", "top of a fraction"),
    ("OddQ", "OddQ[n]", "is n odd?"),
    ("Or", "p || q", "at least one is true"),
    ("Out", "%", "an earlier result: % the last, %7 or Out[7] number 7"),
    ("Plot", "Plot[f, {x, a, b}]", "graph of f; Plot[{f, g}, ...] for several"),
    ("PolynomialGCD", "PolynomialGCD[p, q]", "greatest common divisor of polynomials"),
    ("PolynomialQuotient", "PolynomialQuotient[p, q, x]", "polynomial division"),
    ("PolynomialRemainder", "PolynomialRemainder[p, q, x]", "remainder of polynomial division"),
    ("Prime", "Prime[n]", "nth prime"),
    ("PrimeQ", "PrimeQ[n]", "is n prime?"),
    ("Print", "Print[expr]", "show something while running"),
    ("Product", "Product[f, {k, 1, n}]", "product over k"),
    ("Quotient", "Quotient[m, n]", "whole part of m/n"),
    ("Range", "Range[n]", "list 1 to n; Range[a, b, step]"),
    ("Re", "Re[z]", "real part"),
    ("Reduce", "Reduce[ineq, x]", "solve an inequality"),
    ("ReplaceAll", "expr /. x -> 2", "substitute"),
    ("Return", "Return[x]", "leave a function with this value"),
    ("Reverse", "Reverse[list]", "list in opposite order"),
    ("Round", "Round[x]", "nearest whole number"),
    ("RowReduce", "RowReduce[m]", "reduced row echelon form"),
    ("Select", "Select[list, test]", "elements that pass a test"),
    ("Series", "Series[f, {x, 0, n}]", "power series up to degree n"),
    ("Sign", "Sign[x]", "1, 0 or -1"),
    ("Simplify", "Simplify[expr]", "find a simpler form"),
    ("Sin", "Sin[x]", "sine, x in radians"),
    ("Sinh", "Sinh[x]", "hyperbolic sine"),
    ("Solve", "Solve[eqn, x]", "exact solutions; Solve[{e1, e2}, {x, y}]"),
    ("Sort", "Sort[list]", "put in order"),
    ("Sqrt", "Sqrt[x]", "square root"),
    ("StandardDeviation", "StandardDeviation[list]", "sample standard deviation"),
    ("Sum", "Sum[f, {k, 1, n}]", "sum over k; n may be Infinity"),
    ("Switch", "Switch[x, a, r1, b, r2]", "first case that matches"),
    ("Table", "Table[f, {k, 1, n}]", "list of f for each k"),
    ("Tan", "Tan[x]", "tangent, x in radians"),
    ("TangentLine", "TangentLine[f, x, a]", "tangent to f at x = a"),
    ("Tanh", "Tanh[x]", "hyperbolic tangent"),
    ("Together", "Together[expr]", "one fraction"),
    ("Total", "Total[list]", "sum of the elements"),
    ("Tr", "Tr[m]", "trace of a matrix"),
    ("Transpose", "Transpose[m]", "swap rows and columns"),
    ("TrigExpand", "TrigExpand[expr]", "expand sines and cosines of sums"),
    ("TrigReduce", "TrigReduce[expr]", "powers of sines as multiple angles"),
    ("Variance", "Variance[list]", "sample variance"),
    ("Which", "Which[t1, r1, t2, r2]", "first result whose test is true"),
    ("While", "While[test, body]", "repeat while true"),
    ("With", "With[{x = 1}, body]", "constants put into the body"),
];

/// Names that begin with the given letters, then names that contain them. Case is ignored
/// after the exact matches.
pub fn complete(prefix: &str) -> Vec<&'static (&'static str, &'static str, &'static str)> {
    if prefix.is_empty() {
        return vec![];
    }
    let p = prefix.to_lowercase();
    let mut v: Vec<_> = BUILTINS.iter().filter(|b| b.0.to_lowercase().contains(&p)).collect();
    v.sort_by_key(|b| (!b.0.starts_with(prefix), !b.0.to_lowercase().starts_with(&p), b.0.len(), b.0));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_is_sorted_and_usable() {
        assert!(BUILTINS.windows(2).all(|w| w[0].0 < w[1].0));
        for b in BUILTINS {
            assert!(quod_expr::parse(&b.1.replace('%', "x")).is_ok(), "{}", b.1);
        }
        assert_eq!(complete("Int")[0].0, "Integrate");
        assert_eq!(complete("solve").iter().map(|b| b.0).collect::<Vec<_>>(), ["Solve", "DSolve", "NSolve", "LinearSolve"]);
    }
    /// Offering a function that neither the kernel nor what stands behind it has would be a false promise.
    #[test]
    fn the_engine_knows_every_name() {
        fn read(d: &std::path::Path) -> String {
            let Ok(files) = std::fs::read_dir(d) else { return std::fs::read_to_string(d).unwrap_or_default() };
            files.filter_map(|f| Some(read(&f.ok()?.path()))).collect()
        }
        let src = ["kernel", "bridge", "engine"].map(|c| read(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../quod-{c}/src")))).concat();
        for b in BUILTINS.iter().filter(|b| b.0 != "Manipulate") {
            assert!(src.contains(&format!("\"{}\"", b.0)), "{}", b.0);
        }
    }
}
