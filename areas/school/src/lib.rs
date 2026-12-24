//! School mathematics: names, wordings and cards for what the kernel can do, and small functions around it. Nothing here
//! integrates or solves on its own.
//!
//! Typical questions: area between x^2 and x | range of sqrt(4-x^2) | tangent to x^3 at 2 | complete the square x^2+6x+1
//! | sum of 1/n^2
//! Truth: The checker itself (derivative of the integral, substitution); SymPy for the rest; the corpora of the present
//! Ask chain as a lock
//! Traps: `a(n)` read as a product; letters that are units; conditions lost between card and answer; claims for `search`
//! entries must mention all arguments
//! Later: Integral equations, implicit regions, better search for closed forms
#![forbid(unsafe_code)]
use quod_area::{Area, Entry};

pub const AREA: Area = Area::new("school", "School mathematics", &[
    // ---------- angles in degrees ----------
    Entry::planned("SinDegrees[x: Number] -> Number", "the sine of an angle in degrees"),
    Entry::planned("CosDegrees[x: Number] -> Number", "the cosine of an angle in degrees"),
    Entry::planned("TanDegrees[x: Number] -> Number", "the tangent of an angle in degrees"),
    Entry::planned("ArcSinDegrees[x: Number] -> Number", "the angle in degrees with this sine"),
    Entry::planned("ArcCosDegrees[x: Number] -> Number", "the angle in degrees with this cosine"),
    Entry::planned("ArcTanDegrees[x: Number] -> Number", "the angle in degrees with this tangent"),
    Entry::planned("DMSString[angle: Any] -> Text", "an angle in degrees, minutes and seconds").ask(&["{angle} (degrees|) in degrees minutes and seconds"]),
    Entry::planned("FromDMS[parts: List] -> Number", "the angle in degrees from degrees, minutes and seconds"),
    Entry::planned("AngleVector[angle: Any] -> List", "the vector of length 1 in this direction").ask(&["unit vector at {angle}"]),
    Entry::planned("AnglePath[turns: List] -> List", "the path of somebody who goes one step after each turn"),
    Entry::planned("CirclePoints[n: Integer] -> List", "points at equal distances on a circle").ask(&["{n} (equally spaced|) points on a circle"]),
    Entry::planned("SquareWave[x: Number] -> Number", "1 and -1 in turn, with the period 1"),
    Entry::planned("TriangleWave[x: Number] -> Number", "up and down in straight lines, with the period 1"),
    Entry::planned("SawtoothWave[x: Number] -> Number", "from 0 to 1 again and again"),
    Entry::planned("LogisticSigmoid[x: Number] -> Number", "1/(1 + E^-x)"),
    // ---------- polynomials ----------
    Entry::planned("CompletedSquare[f: Formula] -> Formula", "a quadratic written with one square").ask(&["complete the square (in|of|for|) {f}", "{f} with the square completed"]),
    Entry::planned("PolynomialDegree[f: Formula] -> Integer", "the highest power").ask(&["degree of {f}"]),
    Entry::planned("FactorList[f: Formula] -> List", "the factors with how often they occur").ask(&["list of factors of {f}"]),
    Entry::planned("FactorSquareFree[f: Formula] -> Formula", "factored only as far as repeated factors go"),
    Entry::planned("FactorSquareFreeList[f: Formula] -> List", "the same as a list"),
    Entry::known("CoefficientRules[f: Formula, letters: Any] -> List", "exponents with their coefficients").examples(&[("CoefficientRules[x^2 + 3 y, {x, y}]", "{{2, 0} -> 1, {0, 1} -> 3}")]),
    Entry::planned("FromCoefficientRules[rules: List, letters: Any] -> Formula", "the polynomial from such rules"),
    Entry::planned("CoefficientArrays[f: Any, letters: Any] -> List", "the coefficients of equations as arrays"),
    Entry::known("Variables[f: Formula] -> List", "the letters of a polynomial").ask(&["(variables|letters) (in|of) {f}"]).examples(&[("Variables[x^2 + 3 y]", "{x, y}")]),
    Entry::known("PolynomialQ[f: Formula, letters: Variable] -> Truth", "is it a polynomial?").ask(&["is {f} a polynomial in {letters}"]).examples(&[("PolynomialQ[Sin[x] + x, x]", "False")]),
    Entry::planned("PolynomialQuotientRemainder[p: Formula, q: Formula, x: Variable] -> List", "quotient and remainder of a division").ask(&["(polynomial|) long division of {p} by {q} in {x}"]),
    Entry::planned("PolynomialExtendedGCD[p: Formula, q: Formula, x: Variable] -> List", "the greatest common divisor and how it is made of the two"),
    Entry::planned("HornerForm[f: Formula] -> Formula", "multiplied out from the inside, for quick calculation").ask(&["horner form of {f}"]),
    Entry::planned("InterpolatingPolynomial[points: List, x: Any = x] -> Formula", "the polynomial through given points").ask(&["polynomial through {points}"]),
    Entry::known("TrueQ[e: Any] -> Truth", "is it exactly True?").examples(&[("TrueQ[2 > 1]", "True")]),
    // ---------- equations ----------
    Entry::planned("SolveValues[equations: Any, letters: Any] -> List", "the solutions without the names of the letters"),
    Entry::planned("NSolveValues[equations: Any, letters: Any] -> List", "the same as decimals"),
    Entry::planned("Eliminate[equations: Any, letters: Any] -> Any", "equations without these letters").ask(&["eliminate {letters} from {equations}"]),
    Entry::planned("SolveAlways[equations: Any, letters: Any] -> List", "values of the other letters that make it true for all values of these"),
    Entry::planned("AddSides[equation: Any, what: Any] -> Any", "the same added to both sides").ask(&["add {what} to both sides of {equation}"]),
    Entry::planned("SubtractSides[equation: Any, what: Any] -> Any", "the same taken from both sides").ask(&["subtract {what} from both sides of {equation}"]),
    Entry::planned("MultiplySides[equation: Any, what: Any] -> Any", "both sides times the same, with its condition").ask(&["multiply both sides of {equation} by {what}"]),
    Entry::planned("DivideSides[equation: Any, what: Any] -> Any", "both sides divided by the same, with its condition").ask(&["divide both sides of {equation} by {what}"]),
    Entry::planned("ApplySides[f: Any, equation: Any] -> Any", "the same function of both sides"),
    // ---------- what a function is like ----------
    Entry::planned("FunctionRange[f: Formula, x: Variable, y: Any = y] -> Any", "the values that a function takes").ask(&["range of {f}"]),
    Entry::planned("FunctionPeriod[f: Formula, x: Variable] -> Number", "after which distance a function repeats").ask(&["period of {f}"]),
    Entry::planned("FunctionInjective[f: Formula, x: Variable] -> Truth", "does it take each value at most once?").ask(&["is {f} (one-to-one|injective)"]),
    Entry::planned("FunctionSurjective[f: Formula, x: Variable] -> Truth", "does it take every real value?").ask(&["is {f} (onto|surjective)"]),
    Entry::planned("FunctionBijective[f: Formula, x: Variable] -> Truth", "does it take every real value exactly once?").ask(&["is {f} (bijective|a bijection)"]),
    Entry::planned("FunctionMonotonicity[f: Formula, x: Variable] -> Any", "does it only rise, or only fall?").ask(&["is {f} (monotonic|increasing|decreasing)"]),
    Entry::planned("FunctionConvexity[f: Formula, x: Variable] -> Any", "does it bend only one way?").ask(&["is {f} (convex|concave)"]),
    Entry::planned("FunctionContinuous[f: Formula, x: Variable] -> Truth", "is it continuous wherever it is defined?").ask(&["is {f} continuous"]),
    Entry::planned("FunctionDiscontinuities[f: Formula, x: Variable] -> Any", "where it may jump").ask(&["(discontinuities|jumps) of {f}"]),
    Entry::planned("FunctionSingularities[f: Formula, x: Variable] -> Any", "where it may have no value or no derivative").ask(&["singularities of {f}"]),
    Entry::planned("FunctionPoles[f: Formula, x: Variable] -> List", "where it goes to infinity like a power, and which").ask(&["poles of {f}"]),
    Entry::planned("InverseFunction[f: Any] -> Any", "the function that undoes another").ask(&["inverse (function|) of {f}"]),
    Entry::planned("InflectionPoints[f: Formula, x: Variable] -> List", "where the way it bends changes").ask(&["inflection points of {f}"]),
    Entry::planned("StationaryPoints[f: Formula, x: Variable] -> List", "where the slope is 0, and what is there").ask(&["(stationary points|critical points|extrema|turning points) of {f}"]),
    Entry::known("TangentLine[f: Formula, x: Variable, at: Number] -> Formula", "the line that touches a curve at a point").ask(&["tangent (line|) (to|of) {f} at {at}"]).examples(&[("TangentLine[x^2, x, 3]", "y == 6 x - 9")]),
    Entry::planned("NormalLine[f: Formula, x: Variable, at: Number] -> Formula", "the line at a right angle to the tangent").ask(&["normal (line|) (to|of) {f} at {at}"]),
    Entry::planned("AverageValue[f: Formula, x: Variable, from: Number, to: Number] -> Number", "the mean of a function between two places").ask(&["average value of {f} from {from} to {to}"]),
    // ---------- lines and points ----------
    Entry::planned("LineThrough[p: List, q: List] -> Any", "the equation of the line through two points").ask(&["(line|equation of the line) through {p} and {q}"]),
    Entry::planned("Slope[p: List, q: List] -> Number", "how steep the line through two points is").ask(&["slope (of the line|) (through|between) {p} and {q}"]),
    Entry::planned("Midpoint[p: List, q: List] -> List", "the point half way").ask(&["midpoint (of|between) {p} and {q}"]),
    // ---------- limits, sums, derivatives ----------
    Entry::planned("Dt[f: Formula] -> Any", "the derivative where every letter may change"),
    Entry::planned("ImplicitD[equation: Any, y: Any = y, x: Any = x] -> Any", "the slope of a curve that is given by an equation").ask(&["implicit derivative of {equation}"]),
    Entry::planned("DifferenceQuotient[f: Formula, x: Variable, h: Any = h] -> Formula", "the slope of a secant: (f(x + h) - f(x))/h").ask(&["difference quotient of {f}"]),
    Entry::known("NSum[f: Held, range: Held] -> Any", "a sum as a decimal").examples(&[("Abs[NSum[1/k^2, {k, 1, Infinity}] - Pi^2/6] < 10^-6", "True")]),
    Entry::planned("DiscreteLimit[f: Formula, to: Any] -> Any", "the limit of a sequence"),
    Entry::planned("SeriesData[x: Any, at: Any, coefficients: List, first: Integer, last: Integer, steps: Integer] -> Any", "a series with the order of what is left out"),
    Entry::planned("InverseSeries[s: Any] -> Any", "the series of the function that undoes another"),
    Entry::planned("TaylorPolynomial[f: Formula, x: Variable, at: Number, n: Integer] -> Formula", "the polynomial that fits best near a point").ask(&["taylor polynomial of {f} of (degree|order) {n} (at|around) {at}"]),
    Entry::planned("Residue[f: Formula, at: List] -> Any", "the coefficient of 1/(z - a) in the series at a pole"),
    Entry::planned("PadeApproximant[f: Formula, at: List] -> Formula", "a quotient of polynomials that fits best near a point"),
    Entry::planned("Asymptotic[f: Formula, to: Any = Infinity] -> Formula", "what a function comes down to near a point or far out").ask(&["asymptotic behaviour of {f}"]),
    Entry::planned("LinearRecurrence[factors: List, start: List, n: Integer] -> List", "the terms of a sequence whose next term is made of the last ones"),
    Entry::planned("RecurrenceTable[equations: Any, a: Any, range: Any] -> List", "the terms that a rule and a beginning give"),
    Entry::planned("DiscreteConvolve[f: Formula, g: Formula, n: Variable, m: Variable] -> Any", "the sum of f(k) g(m - k) over all k"),
    Entry::planned("Wronskian[functions: List, x: Any = x] -> Formula", "the determinant that shows whether functions are independent").ask(&["wronskian of {functions}"]),
    // ---------- integrals and what they measure ----------
    Entry::planned("AreaBetween[f: Formula, g: Formula, x: Variable] -> Number", "the area that two curves enclose").ask(&["area between {f} and {g}"]),
    Entry::planned("ArcLength[f: Formula, x: Variable, from: Number, to: Number] -> Number", "the length of a curve").ask(&["(arc length|length of the curve) (of|) {f} from {from} to {to}"]),
    Entry::planned("VolumeOfRevolution[f: Formula, x: Variable, from: Number, to: Number] -> Number", "the volume of a curve that turns around the x-axis").ask(&["volume of revolution of {f} from {from} to {to}"]),
    Entry::planned("Area[region: Any] -> Any", "the area of a region"),
    Entry::planned("Volume[region: Any] -> Any", "the volume of a region"),
    Entry::planned("ContourIntegrate[f: Held, path: Any] -> Any", "an integral along a path in the complex plane"),
    Entry::planned("NContourIntegrate[f: Held, path: Any] -> Number", "the same as a decimal"),
    Entry::planned("LineIntegrate[f: Held, path: Any] -> Any", "an integral along a curve"),
    Entry::planned("SurfaceIntegrate[f: Held, surface: Any] -> Any", "an integral over a surface"),
    Entry::planned("IntegrateChangeVariables[integral: Held, u: Any, rule: Any] -> Any", "an integral with another letter"),
    // ---------- methods shown step by step ----------
    Entry::planned("BisectionSteps[f: Formula, x: Variable, from: Number, to: Number] -> Any", "a zero, found by halving, with every step").ask(&["bisection (method|) (for|of) {f} (on|from) {from} to {to}"]),
    Entry::planned("NewtonSteps[f: Formula, x: Variable, start: Number] -> Any", "a zero, found with tangents, with every step").ask(&["newton's method (for|on) {f} (starting at|from) {start}"]),
    Entry::planned("TrapezoidSteps[f: Formula, x: Variable, from: Number, to: Number, parts: Integer] -> Any", "an integral from trapezoids, with every step").ask(&["(trapezoidal rule|trapezoid rule) (for|on) {f} from {from} to {to} with {parts} (parts|steps|intervals)"]),
    Entry::planned("SimpsonSteps[f: Formula, x: Variable, from: Number, to: Number, parts: Integer] -> Any", "an integral from parabolas, with every step").ask(&["(simpson's rule|simpson rule) (for|on) {f} from {from} to {to} with {parts} (parts|steps|intervals)"]),
    Entry::planned("EulerSteps[slope: Formula, start: List, step: Number, n: Integer] -> Any", "a solution of y' = f(x, y) in small steps"),
    // ---------- sets of numbers, and options ----------
    Entry::planned("PositiveReals -> Any", "the real numbers above 0"),
    Entry::planned("PositiveIntegers -> Any", "1, 2, 3 and so on"),
    Entry::planned("NonNegativeIntegers -> Any", "0, 1, 2, 3 and so on"),
    Entry::planned("Trig -> Truth", "option: may identities of sine and cosine be used?"),
    Entry::planned("TransformationFunctions -> Any", "option: which changes of form are tried"),
    Entry::planned("GenerateConditions -> Truth", "option: are conditions given with the answer?"),
    Entry::planned("PrincipalValue -> Truth", "option: are poles inside an integral allowed, in the sense of Cauchy?"),
]);
