//! School mathematics, from the first sums to the last year before university: names, wordings and workings around what the
//! kernel can do. Nothing here integrates or solves on its own.
//!
//! Typical questions: area between x^2 and x | range of sqrt(4-x^2) | tangent to x^3 at 2 | express 84 as a product of prime
//! factors | express 3 sin x + 4 cos x in the form R sin(x+a) | sum of the first 20 terms of 3, 7, 11
//! Truth: SymPy, worked examples of schoolbooks, and laws; every example was compared with one of them
//! Traps: `a(n)` read as a product; letters that are units; degrees or radians; an area is no signed integral; a tangent at a
//! corner; a list of numbers that goes on in more than one way
//! Later: Integral equations, implicit regions, functions of two variables, sketches of sines with degrees below them
#![forbid(unsafe_code)]
mod algebra;
mod curves;
mod exercises;
mod numbers;
mod read;
mod tool;
mod triangle;
use quod_area::{Area, Basis, Entry};

const EXACT: Basis = Basis::Exact;
pub const AREA: Area = Area::new("school", "School mathematics", &[
    // ---------- what people write ----------
    Entry::kind("Curve", "a formula, or a curve such as y = x^2", read::is_curve).read(read::curve).said(read::said_equation)
        .samples(&[("x^2", "x^2"), ("y = x^3 - 3x", "x^3 - 3 x"), ("sin x", "Sin[x]"), ("1/x", "1/x")]),
    Entry::value("CurvePoint", "a point of a curve, CurvePoint[x, y]").short(|e| read::said_point(&quod_expr::Expr::list(e.args().to_vec()))).formed(|e| e.len() == 2).samples(&[("(1, 2)", "CurvePoint[1, 2]")]),
    Entry::kind("TriangleGiven", "three sides or angles of a triangle by their letters", triangle::is_given).read(triangle::given).said(triangle::said).samples(&[("a = 5, A = 30, B = 45", "{\"a\" -> 5, \"A\" -> 30, \"B\" -> 45}"), ("sides 5 and 7 angle 60", "{\"a\" -> 5, \"b\" -> 7, \"C\" -> 60}")]),
    Entry::kind("CurveLetter", "the variable of a curve, or Automatic", read::is_letter).samples(&[("x", "x"), ("t", "t")]),
    Entry::kind("RealValue", "a real number, also written as pi/4 or sqrt 2", read::is_real).read(read::number).samples(&[("0", "0"), ("2", "2"), ("pi/4", "Pi/4"), ("-3/2", "-3/2")]),
    Entry::kind("ShownCurves", "a curve or a list of them", read::are_curves).samples(&[("x^2", "x^2"), ("{x^2, x}", "{x^2, x}")]),
    Entry::kind("WindowEnd", "an end of a picture, or Automatic", read::is_end).samples(&[("-1", "-1"), ("2", "2")]),
    Entry::kind("ImplicitCurve", "an equation in x and y", read::is_implicit).read(read::implicit).said(read::said_equation).samples(&[("x^2 + y^2 = 25", "x^2 + y^2 == 25"), ("x y = 1", "x y == 1")]),
    Entry::kind("FirstAndRatio", "the first term and the common ratio", read::is_pair).read(read::first_ratio).said(read::said_ratio).samples(&[("a = 8, r = 1/2", "{8, 1/2}"), ("first term 9 and common ratio 1/3", "{9, 1/3}")]),
    Entry::kind("LimitedCurve", "a formula and where its variable lies", read::is_limited).read(read::limited).said(read::said_limited).samples(&[("x^2 for -1 < x < 3", "{x^2, -1 < x < 3}"), ("x^2 from -1 to 3", "{x^2, -1 <= x <= 3}")]),
    Entry::kind("Equation", "an equation, or a formula that is to be 0", read::is_equation).read(read::equation).said(read::said_equation).samples(&[("x^2 = 4", "x^2 == 4"), ("2x + 3 = 11", "2 x + 3 == 11")]),
    Entry::kind("Equations", "two or more equations", read::are_equations).read(read::equations).said(read::said_list).samples(&[("2x + 3y = 12, x - y = 1", "{2 x + 3 y == 12, x - y == 1}")]),
    Entry::kind("AngleEquation", "an equation with a sine, a cosine or a tangent", read::is_wave).read(read::wave).said(read::said_equation).samples(&[("sin x = 1/2", "Sin[x] == 1/2"), ("tan x = 1", "Tan[x] == 1")]),
    Entry::kind("AngleEnd", "an angle in degrees or in radians", read::is_angle).read(read::angle).samples(&[("0", "0"), ("360", "360"), ("360°", "Quantity[360, \"deg\"]"), ("2 pi", "2 Pi")]),
    Entry::kind("PlanePoint", "a point of the plane", read::is_pair).read(read::pair).said(read::said_point).samples(&[("(1, 2)", "{1, 2}"), ("(3, 9)", "{3, 9}")]),
    Entry::kind("PlanePoints", "two or more points", read::are_places).read(read::places).said(read::said_points).samples(&[("(0, 1), (1, 2) and (2, 5)", "{{0, 1}, {1, 2}, {2, 5}}")]),
    Entry::kind("OpenPoint", "a point with a letter in it", read::is_open_pair).read(read::open_pair).said(read::said_point).samples(&[("(2, k)", "{2, k}")]),
    Entry::kind("CurvePlace", "a place on a curve: x = 3 or (3, 9)", read::is_place).read(read::place).said(read::said_point).samples(&[("3", "3"), ("x = 1", "1"), ("(3, 9)", "{3, 9}")]),
    Entry::kind("Shift", "how far something moves to the right and up", read::is_shift).read(read::shift).said(read::said_point).samples(&[("(2, 3)", "{2, 3}"), ("3 to the right and 1 down", "{3, -1}"), ("2 units left", "{-2, 0}")]),
    Entry::kind("Arrow", "a vector", read::is_arrow).read(read::arrow).said(read::said_point).samples(&[("(1, 2)", "{1, 2}"), ("(1, 2, 3)", "{1, 2, 3}")]),
    Entry::kind("LetterValues", "values for letters", read::are_values).read(read::values).said(read::said_list).samples(&[("x = 3", "{x -> 3}")]),
    Entry::kind("NumberSequence", "the first numbers of a sequence, or its rule in n", read::is_sequence).read(read::sequence).said(read::said_list).samples(&[("3, 7, 11", "{3, 7, 11}"), ("8, 4, 2", "{8, 4, 2}"), ("3n + 2", "3 n + 2")]),
    Entry::kind("SeriesTerm", "the term of a sum, a formula in n, k, r or i", read::is_term).read(read::term).samples(&[("1/n^2", "1/n^2"), ("1/2^n", "2^-n"), ("r", "r")]),
    Entry::kind("Recursion", "the next term from the last one, and the first", read::is_recursion).read(read::recursion).said(read::said_recursion).samples(&[("u_{n+1} = 2u_n + 1, u_1 = 3", "{2 u + 1, {1, 3}}")]),
    Entry::kind("SlopeRule", "how steep a solution is at x and y: y' = x + y", read::is_slope_rule).read(read::slope_rule).said(|e| format!("y' = {e}")).samples(&[("y' = x + y", "x + y"), ("dy/dx = 2x", "2 x")]),
    Entry::kind("StartValue", "where a solution begins: y(0) = 1", read::is_pair).read(read::start_value).said(|e| format!("y({}) = {}", e.args()[0], e.args()[1])).samples(&[("y(0) = 1", "{0, 1}"), ("y(1) = 1/2", "{1, 1/2}")]),
    Entry::kind("PolePlace", "a place in the plane of complex numbers, with the letter if it is given", read::is_pole_place).read(read::pole_place).said(read::said_place).samples(&[("i", "I"), ("z = 2", "{z, 2}"), ("0", "0")]),
    Entry::kind("CountOfTerms", "how many, or which one: 4, four or 4th", read::is_count).read(read::count).samples(&[("4", "4"), ("ten", "10"), ("10th", "10")]),
    Entry::kind("SeriesEnd", "so many terms, or up to a power", read::is_extent).read(read::extent).samples(&[("four", "4"), ("x^3", "x^3")]),
    Entry::kind("BinomialPower", "a power of a sum of two terms", read::is_binomial).read(read::binomial).samples(&[("(1 + x)^5", "(1 + x)^5"), ("(1 - 2x)^(-1)", "(1 - 2 x)^-1")]),
    Entry::kind("FormShape", "R sin(x + a) and the like, or one square", read::is_shape).read(read::shape).said(read::said_text).samples(&[("R sin(x + a)", "\"R sin(x + a)\""), ("R cos(x - a)", "\"R cos(x - a)\"")]),
    Entry::kind("LogSum", "a sum of logarithms", read::is_logs).read(read::logs).samples(&[("ln x + 2 ln y", "Log[x] + 2 Log[y]")]),
    Entry::kind("LogFormula", "a formula with a logarithm", read::is_log).read(read::log).samples(&[("ln(x^2 y)", "Log[x^2 y]")]),
    Entry::kind("SumOfAngles", "a sine, cosine or tangent of a sum or a multiple", read::is_sum_wave).read(read::sum_wave).samples(&[("sin(a + b)", "Sin[a + b]"), ("cos 2x", "Cos[2 x]")]),
    Entry::kind("ComplexNumber", "a number such as 3 + 4i", read::is_complex).read(read::complex).samples(&[("3 + 4i", "3 + 4 I"), ("1 + i", "1 + I")]),
    Entry::kind("FunctionRules", "functions with names: f(x) = 2x + 1", read::are_definitions).read(read::definitions).said(read::said_list).samples(&[("f(x) = 2x + 1, g(x) = x^2", "{f[x] -> 2 x + 1, g[x] -> x^2}")]),
    Entry::kind("FunctionTask", "what is asked of functions with names: fg(3), f^-1(5) or f(x) = 8", read::is_wanted).read(read::wanted).said(read::said_text).samples(&[("f(4)", "\"f(4)\""), ("f^-1(5)", "\"f^-1(5)\"")]),
    Entry::kind("WrittenSum", "a sum as it was typed, with x for times", read::is_sum).read(read::sum).said(read::said_text).samples(&[("3 + 4 x 5", "\"3 + 4 x 5\""), ("34 x 27", "\"34 x 27\"")]),
    Entry::kind("PowerOfLetter", "what something is proportional to: x, x^2 or the square of x", read::is_power).read(read::power).samples(&[("x", "x"), ("the square of x", "x^2")]),
    Entry::kind("KnownPair", "y = 12 when x = 4", read::is_known).read(read::known).said(read::said_list).samples(&[("y = 12 when x = 4", "{y -> 12, x -> 4}")]),
    Entry::kind("SoughtValue", "y when x = 10", read::is_sought).read(read::sought).said(read::said_sought).samples(&[("y when x = 10", "{y, x -> 10}")]),
    Entry::kind("Rounding", "how a number was rounded", read::is_rounding).read(read::rounding).said(read::said_text).samples(&[("1 decimal place", "\"1 decimal place\""), ("nearest 10", "\"nearest 10\"")]),
    Entry::kind("MotionLaw", "the place, speed or acceleration by the time", read::is_course).read(read::course).said(read::said_equation).samples(&[("s = t^3 - 2t", "s == t^3 - 2 t"), ("v = 3t^2", "v == 3 t^2")]),
    Entry::kind("PlanePath", "x and y by a third letter", read::is_path).read(read::path).said(read::said_path).samples(&[("x = t^2, y = t^3", "{t^2, t^3}")]),
    Entry::kind("GraphAxis", "the x-axis, the y-axis or both", read::is_axis).read(read::axis).said(read::said_axis).samples(&[("x-axis", "\"x\""), ("y axis", "\"y\"")]),
    Entry::kind("DerivativeRule", "the power, product, quotient or chain rule", read::is_rule).read(read::rule).said(read::said_text).samples(&[("chain rule", "\"chain rule\""), ("product rule", "\"product rule\"")]),
    Entry::kind("Letters", "a letter, or a list of them", read::is_letters).read(read::letters).samples(&[("y", "y")]),
    Entry::kind("PriceOrNumber", "an amount with a unit, or a plain number", exercises::is_price).read(exercises::price).samples(&[("£40", "Quantity[40, \"GBP\"]"), ("200", "200"), ("4 cm", "Quantity[4, \"cm\"]")]),
    Entry::kind("ChangesInTurn", "percentages up and down, one after the other", exercises::are_changes).read(exercises::changes).said(exercises::said_changes).samples(&[("rises 10% then falls 10%", "{1/10, -1/10}"), ("reduced by 25%", "{-1/4}"), ("20% off", "{-1/5}")]),
    Entry::kind("WrittenRatio", "a ratio such as 7:3", exercises::is_ratio).read(exercises::ratio).said(exercises::said_ratio).samples(&[("7:3", "{7, 3}"), ("2:3:5", "{2, 3, 5}")]),
    Entry::kind("MapScale", "the scale of a map: 1:50000", exercises::is_scale).read(exercises::scale).said(|e| format!("1:{e}")).samples(&[("1:50000", "50000"), ("1:200", "200")]),
    Entry::kind("FrequencyTable", "values with how often they occur: 1:3, 2:5", exercises::are_frequencies).read(exercises::frequencies).said(exercises::said_frequencies).samples(&[("1:3, 2:5, 3:2", "{{1, 3}, {2, 5}, {3, 2}}")]),
    Entry::kind("TurnAngle", "how far something is turned, and which way", exercises::is_turn).read(exercises::turn).said(exercises::said_turn).samples(&[("90 degrees clockwise", "Quantity[-90, \"deg\"]"), ("90° anticlockwise", "Quantity[90, \"deg\"]")]),
    Entry::kind("Bearing", "a direction from 000 to 360 degrees, clockwise from north", exercises::is_bearing).read(exercises::bearing).samples(&[("070", "70"), ("225°", "225")]),
    Entry::kind("TwoOfRightTriangle", "two of the opposite side, the adjacent side and the hypotenuse", exercises::is_ratio_sides).read(exercises::ratio_sides).said(exercises::said_rules).samples(&[("opposite is 3 and adjacent is 4", "{\"opposite\" -> 3, \"adjacent\" -> 4}")]),
    Entry::kind("QuadraticLetters", "a, b and c of a x^2 + b x + c", exercises::is_abc).read(exercises::abc).said(exercises::said_rules).samples(&[("a=1 b=-5 c=6", "{\"a\" -> 1, \"b\" -> -5, \"c\" -> 6}"), ("a=2 b=1 c=3", "{\"a\" -> 2, \"b\" -> 1, \"c\" -> 3}")]),
    Entry::kind("MotionLetters", "three of s, u, v, a and t", exercises::is_suvat).read(exercises::suvat).said(exercises::said_rules).samples(&[("u=10 a=2 t=5", "{\"u\" -> 10, \"a\" -> 2, \"t\" -> 5}"), ("s=12, u=2, v=4", "{\"s\" -> 12, \"u\" -> 2, \"v\" -> 4}")]),
    Entry::kind("ArithmeticLetters", "first term, difference and number of terms: a, d and n", exercises::is_adn).read(exercises::adn).said(exercises::said_rules).samples(&[("a=5, d=3, n=20", "{\"a\" -> 5, \"d\" -> 3, \"n\" -> 20}")]),
    Entry::kind("GeometricLetters", "first term, ratio and number of terms: a, r and n", exercises::is_arn).read(exercises::arn).said(exercises::said_rules).samples(&[("a=3, r=2, n=5", "{\"a\" -> 3, \"r\" -> 2, \"n\" -> 5}")]),
    Entry::kind("SumEnd", "where a sum ends: a whole number, a letter or n = 20", read::is_sum_end).read(read::sum_end).samples(&[("20", "20"), ("n", "n"), ("n = 20", "20")]),
    // ---------- the first years ----------
    Entry::run("StepByStep[sum: WrittenSum] -> Number", "a sum worked out in the right order: brackets, powers, times and divided by, plus and minus", EXACT, numbers::order)
        .ask(&["(bodmas|bidmas|pemdas|order of operations) (for|of|) {sum}", "(use|using) (bodmas|bidmas|pemdas) (to calculate|to work out|to find|on|for|) {sum}", "{sum} (step by step|with steps|using bodmas|using bidmas|using pemdas|in the right order|in the correct order)"])
        .taken("Division and multiplication from left to right, and a power before a minus sign.")
        .examples(&[("StepByStep[\"3 + 4 x 5\"]", "23"), ("bodmas 3 + 4 x 5", "23"), ("StepByStep[\"3+4*(2-7)^2\"]", "103"), ("order of operations 20 - 12 / 4 + 1", "18")]).cite("BIDMAS as in GCSE Mathematics; values by SymPy"),
    Entry::run("WrittenMethod[sum: WrittenSum] -> Integer", "long multiplication, or column addition, line by line", EXACT, numbers::written)
        .ask(&["(column method|long multiplication|column multiplication|column addition) (for|of|) {sum}", "{sum} (using|by|with) (long multiplication|column addition|column method)"])
        .examples(&[("long multiplication 34 x 27", "918"), ("column addition 345 + 678", "1023"), ("WrittenMethod[\"128 x 306\"]", "39168")]).cite("Values by SymPy"),
    Entry::run("PrimeProduct[n: Integer] -> Text", "a whole number as a product of prime numbers", EXACT, numbers::primes)
        .ask(&["(write|express|) {n} as a product of (its|) (prime factors|primes|prime numbers|powers of primes)", "{n} (written|expressed) as a product of (its|) (prime factors|primes)", "product of prime factors of {n}", "prime factor tree (of|for) {n}", "(break|split) {n} (down|) into (its|) (prime factors|primes)"])
        .examples(&[("express 84 as a product of its prime factors", "\"2^2 × 3 × 7\""), ("PrimeProduct[360]", "\"2^3 × 3^2 × 5\""), ("PrimeProduct[1]", "refused above 1")]).cite("SymPy, factorint"),
    Entry::means("SquareNumbersUpTo[n: Integer] -> List", "the square numbers up to a limit, the limit included", "Table[k^2, {k, 1, Floor[Sqrt[n]]}]").valid(&["n > 0", "n < 10^9"])
        .ask(&["square numbers (up to|to) {n}", "squares up to {n}"]).examples(&[("square numbers up to 100", "{1, 4, 9, 16, 25, 36, 49, 64, 81, 100}"), ("SquareNumbersUpTo[24]", "{1, 4, 9, 16}")]).cite("OEIS A000290"),
    Entry::means("CubeNumbersUpTo[n: Integer] -> List", "the cube numbers up to a limit, the limit included", "Select[Table[k^3, {k, 1, 1000}], # <= n &]").valid(&["n > 0", "n < 10^9"])
        .ask(&["cube numbers (up to|to) {n}", "cubes up to {n}"]).examples(&[("cube numbers up to 125", "{1, 8, 27, 64, 125}"), ("CubeNumbersUpTo[124]", "{1, 8, 27, 64}")]).cite("OEIS A000578"),
    Entry::run("PowerForm[n: Number, base: Number] -> Text", "a number as a power of another", EXACT, numbers::as_power)
        .ask(&["(write|express|) {n} as a power of {base}"]).examples(&[("write 8 as a power of 2", "\"2^3\""), ("PowerForm[1/9, 3]", "\"3^(-2)\""), ("PowerForm[8, 4]", "\"4^(3/2)\""), ("10 as a power of 3", "refused no power")]).cite("Values by SymPy"),
    Entry::run("ValueBeforeIncrease[v: Number, p: Share] -> Number", "what it was before it rose by so many percent", EXACT, numbers::before_rise)
        .ask(&["(reverse percentage|reverse percentage:|original price|original value|original amount|original number|price before|value before) (if|when|of|is|was|) {v} after (an|a|) {p} (increase|rise|markup)", "{v} after (an|a|) {p} (increase|rise) & (original price|original value|original amount)"])
        .examples(&[("reverse percentage 60 after a 20% increase", "50"), ("ValueBeforeIncrease[230, 15/100]", "200")]).laws(&["ValueBeforeIncrease[v, p] (1 + p) == v"]).cite("Values by SymPy"),
    Entry::run("ValueBeforeDecrease[v: Number, p: Share] -> Number", "what it was before it fell by so many percent", EXACT, numbers::before_fall)
        .ask(&["(reverse percentage|reverse percentage:|original price|original value|original amount|original number|price before|value before) (if|when|of|is|was|) {v} after (an|a|) {p} (decrease|reduction|discount|fall|sale)", "{v} after (an|a|) {p} (decrease|reduction|discount) & (original price|original value|original amount)"])
        .examples(&[("original price if 68 after a 15% reduction", "80"), ("ValueBeforeDecrease[45, 1/4]", "60"), ("ValueBeforeDecrease[5, 1]", "refused nothing is left")]).cite("Values by SymPy"),
    Entry::run("RecurringDecimal[x: Number] -> Text", "a fraction as a decimal, with the digits that repeat in brackets", EXACT, numbers::recurring).ask(&["(write|express|convert|turn|change|) {x} (as|to|in|into) a (recurring|repeating) decimal"]).examples(&[("write 5/6 as a recurring decimal", "\"0.8(3)\""), ("RecurringDecimal[22/7]", "\"3.(142857)\""), ("RecurringDecimal[-3/8]", "\"-0.375\"")]).cite("OEIS A020806 for 1/7; values by SymPy"),
    Entry::means("PascalRow[n: Integer] -> List", "a row of Pascal's triangle", "Table[Binomial[n, k], {k, 0, n}]").valid(&["n >= 0", "n <= 500"]).taken("The row with the single 1 at the top is row 0.").ask(&["(pascal's|pascals|pascal) triangle row {n}", "row {n} (of|in) (pascal's|pascals|pascal) triangle"]).examples(&[("pascal's triangle row 5", "{1, 5, 10, 10, 5, 1}")]).cite("OEIS A007318"),
    Entry::means("FibonacciStart[n: CountOfTerms] -> List", "the first Fibonacci numbers, from 1, 1", "Table[Fibonacci[k], {k, 1, n}]").valid(&["n <= 1000"]).ask(&["(fibonacci|fibonacci sequence|fibonacci numbers) first {n} (terms|numbers|)", "first {n} (terms of the fibonacci sequence|terms of fibonacci|numbers of the fibonacci sequence)"]).examples(&[("fibonacci sequence first 10 terms", "{1, 1, 2, 3, 5, 8, 13, 21, 34, 55}")]).cite("OEIS A000045"),
    Entry::run("RoundingBounds[x: RealValue, how: Rounding] -> List", "between which numbers a rounded number lay", EXACT, numbers::bounds)
        .ask(&["(bounds|upper and lower bounds|upper and lower bound|lower and upper bounds|upper bound|lower bound|error interval) (of|for) {x} (rounded to|to|correct to|given to) {how}", "(bounds|upper and lower bounds|error interval) (of|for|if|when) {x} (is|was) (rounded to|correct to|given to) {how}", "(rounding|rounded|) {x} to {how} (bounds|upper and lower bounds|lower and upper bounds|error interval)"])
        .examples(&[("upper and lower bound of 3.4 rounded to 1 decimal place", "{\"Lower bound\" -> 67/20, \"Upper bound\" -> 69/20}"), ("RoundingBounds[350, \"nearest 10\"]", "{\"Lower bound\" -> 345, \"Upper bound\" -> 355}"),
            ("RoundingBounds[100, \"1 significant figure\"]", "{\"Lower bound\" -> 95, \"Upper bound\" -> 150}"), ("RoundingBounds[3.45, \"1 decimal place\"]", "refused more digits")]).cite("GCSE Mathematics, bounds; values by hand and SymPy"),
    Entry::run("DirectProportion[y: Variable, p: PowerOfLetter, known: KnownPair, sought: SoughtValue] -> List", "y = k x, or k times a power, from one pair of values", EXACT, numbers::direct)
        .ask(&["{y} is (directly proportional|proportional) to {p} and {known} (find|and find|what is) {sought}", "{y} varies (directly as|as) {p} and {known} (find|and find|what is) {sought}"])
        .examples(&[("y is directly proportional to x, y=12 when x=4, find y when x=10", "{\"y for every x\" -> 3 x, \"y\" -> 30}"), ("DirectProportion[y, x^2, {y -> 18, x -> 3}, {y, x -> 5}]", "{\"y for every x\" -> 2 x^2, \"y\" -> 50}"),
            ("DirectProportion[y, x, {y -> 12, x -> 4}, {x, y -> 21}]", "{\"y for every x\" -> 3 x, \"x\" -> 7}")]).cite("Values by SymPy"),
    Entry::run("InverseProportion[y: Variable, p: PowerOfLetter, known: KnownPair, sought: SoughtValue] -> List", "y = k/x, or k over a power, from one pair of values", EXACT, numbers::inverse)
        .ask(&["{y} is inversely proportional to {p} and {known} (find|and find|what is) {sought}", "{y} varies inversely (as|with) {p} and {known} (find|and find|what is) {sought}"])
        .examples(&[("y is inversely proportional to x and y=6 when x=2, find y when x=3", "{\"y for every x\" -> 12/x, \"y\" -> 4}"), ("InverseProportion[y, x^2, {y -> 2, x -> 3}, {y, x -> 6}]", "{\"y for every x\" -> 18/x^2, \"y\" -> 1/2}")]).cite("Values by SymPy"),
    // ---------- exercises in the words of schoolbooks ----------
    Entry::run("OverallChange[changes: ChangesInTurn] -> List", "several percentages one after the other as one", EXACT, exercises::overall)
        .ask(&["[(a|an)] [(price|value|number|amount|quantity|salary|population|cost)] {changes} [(what is|find|then what is)] (overall|total|net|combined) [percentage] change", "(overall|total|net|combined) [percentage] change (after|of|if|when|for) [(a|an)] [(price|value|number|amount|quantity|salary|population|cost)] {changes}", "successive percentage changes {changes}"])
        .examples(&[("a price rises 10% then falls 10%, what is the overall change", "{\"Overall change\" -> \"1% less\", \"Multiplier\" -> 99/100}"), ("OverallChange[{1/5, 1/5}]", "{\"Overall change\" -> \"44% more\", \"Multiplier\" -> 36/25}"), ("OverallChange[{1/4, -1/5}]", "{\"Overall change\" -> \"no change\", \"Multiplier\" -> 1}")]).cite("Values by SymPy"),
    Entry::run("AfterChanges[price: PriceOrNumber, changes: ChangesInTurn] -> Any", "what comes out after percentages up or down", EXACT, exercises::after_changes)
        .ask(&["(new price|sale price|final price|new value|final value|price now) (of|if|when|for) {price} {changes}"])
        .examples(&[("new price of £40 reduced by 25%", "Quantity[30, \"GBP\"]"), ("AfterChanges[200, {1/10, -1/10}]", "198")]).laws(&["AfterChanges[price, changes] == price (OverallChange[changes][[2]] /. Rule[a_, b_] -> b)"]).cite("Values by SymPy"),
    Entry::means("PriceOfThing[thing: Words, price: PriceOrNumber, changes: ChangesInTurn] -> Any", "the same for a thing with a price", "AfterChanges[price, changes]")
        .ask(&["[(a|an)] {thing} (costs|cost|is priced at|was|sells for) {price} [(and|but|it)] {changes} [(find|what is|what is its|how much is)] (new price|sale price|final price|price now|new cost|it now|new value|final value)"])
        .examples(&[("a jumper costs £40 and is reduced by 25%, what is the new price", "Quantity[30, \"GBP\"]")]).cite("Values by SymPy"),
    Entry::run("Depreciated[price: PriceOrNumber, p: Share, n: Integer] -> Any", "a value that loses the same percentage every year", EXACT, exercises::yearly_loss)
        .ask(&["(depreciation|depreciate|depreciates|depreciated value|value after depreciation) [of] {price} (at|by|with|of|losing) {p} (per year|a year|each year|every year|per annum|yearly|annually) (for|after|over) {n} years", "{price} (depreciates|depreciating|loses) [(by|at)] {p} [of its value] (per year|a year|each year|every year|per annum) & (for|after|over|value after) {n} years"])
        .examples(&[("depreciation 12000 at 15% per year for 3 years", "14739/2"), ("Depreciated[1000, 1/10, 0]", "1000")]).laws(&["n < 1 || Depreciated[price, p, n] == Depreciated[price, p, n - 1] (1 - p)"]).cite("Values by SymPy"),
    Entry::run("ShareInRatio[total: PriceOrNumber, ratio: WrittenRatio] -> List", "an amount shared in a ratio", EXACT, exercises::shared)
        .ask(&["(share|split|divide) {total} [(in|into|in the ratio|as)] {ratio}", "{total} (in the ratio|in ratio|split|shared|divided) {ratio}", "ratio {ratio} (of|for) {total}"])
        .examples(&[("split 200 in the ratio 7:3", "{140, 60}"), ("ShareInRatio[Quantity[90, \"GBP\"], {2, 3, 4}]", "{Quantity[20, \"GBP\"], Quantity[30, \"GBP\"], Quantity[40, \"GBP\"]}")]).laws(&["Total[ShareInRatio[total, ratio]] == total"]).cite("Values by SymPy"),
    Entry::run("ScaleFactor[from: PriceOrNumber, to: PriceOrNumber] -> Number", "how many times as large one length is as the other", EXACT, exercises::scale_factor)
        .ask(&["scale factor [(of enlargement|of the enlargement)] (from|between) {from} (to|and) {to}"]).examples(&[("scale factor from 4 cm to 10 cm", "5/2"), ("ScaleFactor[Quantity[2, \"m\"], Quantity[50, \"cm\"]]", "1/4"), ("ScaleFactor[Quantity[2, \"m\"], 5]", "refused same kind")]).laws(&["from <= 0 || to <= 0 || ScaleFactor[from, to] ScaleFactor[to, from] == 1"]).cite("Values by hand"),
    Entry::run("RealDistance[map: Length, scale: MapScale] -> Length", "how far it is in nature, from a map", EXACT, exercises::real_distance)
        .ask(&["[map] scale {scale} & [map distance] {map} & (real distance|actual distance|real length|actual length|real distance in km)", "(how far|real distance|actual distance|real length) [(is|of|for)] {map} on a map [(with|of|at)] [(scale|a scale of|the scale)] {scale}"])
        .examples(&[("scale 1:50000 map distance 4 cm real distance", "Quantity[2, \"km\"]"), ("RealDistance[Quantity[3, \"cm\"], 200]", "Quantity[6, \"m\"]")]).cite("Values by hand"),
    Entry::run("MapDistance[real: Length, scale: MapScale] -> Length", "how long a distance is on a map", EXACT, exercises::map_distance)
        .ask(&["[how long is] {real} on a map [(with|of|at)] [(scale|a scale of|the scale)] {scale} [(in cm|in centimetres)] map distance", "map distance (of|for) {real} [(on a map|at|with)] [(of|with)] [(scale|a scale of|the scale)] {scale}"])
        .examples(&[("map distance for 5 km at scale 1:25000", "Quantity[20, \"cm\"]")]).laws(&["RealDistance[MapDistance[real, scale], scale] == real"]).cite("Values by hand"),
    Entry::run("FrequencyMean[table: FrequencyTable] -> Number", "the mean of values with their frequencies", EXACT, exercises::frequency_mean)
        .ask(&["(mean|average) (from|of|for) [a] [frequency] table [with] {table}", "(mean|average) (from|of|for) [a] frequency table [with] {table}"]).examples(&[("mean from frequency table 1:3, 2:5, 3:2", "19/10"), ("FrequencyMean[{{4, 0}, {5, 0}}]", "refused All frequencies are 0")]).cite("Values by SymPy"),
    Entry::run("MissingTriangleAngle[first: AngleEnd, second: AngleEnd] -> Angle", "the angle that is missing in a triangle", EXACT, exercises::third_angle)
        .ask(&["(missing|third|other|last|remaining|unknown) angle in triangle [(with|has|whose)] [(two|the)] [angles] [(of|are)] {first} and {second}"])
        .taken("The angles are in degrees.").examples(&[("find the missing angle in a triangle with angles 50 and 60", "Quantity[70, \"deg\"]"), ("MissingTriangleAngle[90, 45]", "Quantity[45, \"deg\"]"), ("MissingTriangleAngle[100, 90]", "refused no such triangle")]).cite("Euclid, Elements I.32"),
    Entry::run("SidesFromExterior[angle: AngleEnd] -> Integer", "how many sides a regular polygon has, from its exterior angle", EXACT, exercises::sides_from_outer)
        .ask(&["number of sides of [a] regular polygon with exterior angle {angle}", "(how many sides|number of sides) [(does it have|has it|does the polygon have)] & [each] exterior angle [of] [(a|the)] [regular] [polygon] [(is|of|with|=)] {angle}", "(how many sides|number of sides) [(does|has|of)] [a] [regular] polygon [have] [(with|whose|if)] [an] exterior angle [(of|is)] {angle}"])
        .taken("The angle is in degrees.").examples(&[("the exterior angle of a regular polygon is 40, how many sides", "9"), ("SidesFromExterior[72]", "5"), ("SidesFromExterior[25]", "refused no whole number"), ("SidesFromExterior[180]", "refused between 0 and 180")]).cite("Values by hand; Euclid, Elements I.32"),
    Entry::run("SidesFromInterior[angle: AngleEnd] -> Integer", "how many sides a regular polygon has, from its interior angle", EXACT, exercises::sides_from_inner)
        .ask(&["number of sides of [a] regular polygon with interior angle {angle}", "(how many sides|number of sides) [(does it have|has it|does the polygon have)] & [each] interior angle [of] [(a|the)] [regular] [polygon] [(is|of|with|=)] {angle}", "(how many sides|number of sides) [(does|has|of)] [a] [regular] polygon [have] [(with|whose|if)] [an] interior angle [(of|is)] {angle}"])
        .taken("The angle is in degrees.").examples(&[("interior angle of a regular polygon is 150, how many sides", "12"), ("SidesFromInterior[60]", "3"), ("SidesFromInterior[100]", "refused no whole number")]).cite("Values by hand; Euclid, Elements I.32"),
    Entry::run("AngleFromSides[given: TwoOfRightTriangle] -> Angle", "an acute angle of a right triangle from two sides, named as they are seen from it", Basis::Machine, exercises::right_angle_side)
        .ask(&["angle [(if|when|where|with|given)] {given}", "{given} [(find|what is)] angle"])
        .examples(&[("find the angle if opposite is 3 and adjacent is 4", "Quantity[36.869898, \"deg\"]"), ("AngleFromSides[{\"opposite\" -> 1, \"hypotenuse\" -> 2}]", "Quantity[30, \"deg\"]"), ("AngleFromSides[{\"adjacent\" -> 5, \"hypotenuse\" -> 4}]", "refused longest side")]).cite("Values by mpmath"),
    Entry::run("BackBearing[bearing: Bearing] -> Text", "the bearing of the way back", EXACT, exercises::back_bearing)
        .ask(&["(back bearing|reverse bearing|reciprocal bearing) (of|from|for|to) {bearing}", "bearing [is] {bearing} [what is] (back bearing|reverse bearing)"])
        .examples(&[("back bearing of 070", "\"250°\""), ("the bearing is 070, what is the back bearing", "\"250°\""), ("BackBearing[225]", "\"045°\"")]).cite("Values by hand"),
    Entry::run("RotatedPoint[p: PlanePoint, turn: TurnAngle, centre: PlanePoint = {0, 0}] -> Any", "a point turned about another", EXACT, exercises::rotated)
        .ask(&["(rotate|turn) {p} [(by|through)] {turn} [(about|around)] [(origin|the origin)]", "(rotate|turn) {p} [(about|around)] [(origin|the origin)] (by|through) {turn}", "(rotate|turn) {p} [(by|through)] {turn} (about|around) {centre}", "(rotate|turn) {p} (about|around) {centre} (by|through) {turn}"])
        .examples(&[("rotate (3,4) 90 degrees clockwise about the origin", "CurvePoint[4, -3]"), ("RotatedPoint[{2, 1}, Quantity[180, \"deg\"], {1, 1}]", "CurvePoint[0, 1]"), ("RotatedPoint[{2, 0}, Quantity[60, \"deg\"]]", "CurvePoint[1, Sqrt[3]]")]).cite("SymPy, Point.rotate"),
    Entry::run("EnlargedPoint[p: PlanePoint, k: RealValue, centre: PlanePoint = {0, 0}] -> Any", "a point after an enlargement", EXACT, exercises::enlarged)
        .ask(&["enlarge {p} (by|with) [(a|the)] [scale] [factor] [of] {k} [(about|from|centre|with centre|center|with center)] [(origin|the origin)]", "enlarge {p} (by|with) [(a|the)] [scale] [factor] [of] {k} (about|from|centre|with centre|center|with center) {centre}"])
        .examples(&[("enlarge (2,3) by scale factor 2 about the origin", "CurvePoint[4, 6]"), ("EnlargedPoint[{3, 5}, -1/2, {1, 1}]", "CurvePoint[0, -1]")]).cite("SymPy, Point.scale"),
    Entry::run("PerpendicularSlope[line: Curve] -> Number", "the gradient of a line at a right angle to another", EXACT, exercises::upright_slope)
        .ask(&["(gradient|slope) (of|for) [(a|any)] line [(that is|which is)] (perpendicular|at right angles|normal) to {line}", "perpendicular (gradient|slope) (of|to|for) {line}"])
        .examples(&[("what is the gradient of a line perpendicular to y = 3x + 1", "-1/3"), ("PerpendicularSlope[2 x + 3 y == 6]", "3/2"), ("PerpendicularSlope[x == 4]", "0"), ("PerpendicularSlope[5]", "refused no gradient"), ("PerpendicularSlope[x^2]", "refused no straight line")]).cite("Values by SymPy, Line.perpendicular_line"),
    Entry::run("PythagorasOf[a: RealValue, b: RealValue] -> List", "the third side of a right triangle, for both ways the two numbers can be meant", EXACT, exercises::pythagoras)
        .ask(&["(pythagoras|pythagorean theorem|pythagoras theorem|pythagoras' theorem|pythagoras's theorem) [(for|with|of|sides)] {a} [and] {b}"])
        .examples(&[("pythagoras 5 12", "{\"Hypotenuse, if these are the two short sides\" -> 13, \"Short side, if 12 is the hypotenuse\" -> Sqrt[119]}"), ("PythagorasOf[1, 1]", "{\"Hypotenuse, if these are the two short sides\" -> Sqrt[2]}")]).cite("Euclid, Elements I.47; values by SymPy"),
    Entry::run("QuadraticFormula[given: QuadraticLetters] -> List", "a x^2 + b x + c = 0 from its three numbers", EXACT, exercises::formula)
        .ask(&["quadratic formula [(with|for|if|when|where)] {given}", "solve [(quadratic|quadratic equation|a quadratic|a quadratic equation)] [(with|where|if|when)] {given}"])
        .examples(&[("quadratic formula a=1 b=-5 c=6", "{{x -> 2}, {x -> 3}}"), ("QuadraticFormula[{\"a\" -> 1, \"b\" -> 2, \"c\" -> 5}]", "{{x -> -1 - 2 I}, {x -> -1 + 2 I}}"), ("QuadraticFormula[{\"a\" -> -2, \"b\" -> 4, \"c\" -> -2}]", "{{x -> 1}}"), ("QuadraticFormula[{\"a\" -> 0, \"b\" -> 4, \"c\" -> -2}]", "refused not quadratic")]).cite("SymPy, solve"),
    Entry::run("SteadyMotion[given: MotionLetters] -> List", "three of s, u, v, a and t give the other two, for a steady acceleration", EXACT, exercises::steady)
        .ask(&["(suvat|suvat equations|equations of motion|kinematics) [(with|for|if|when|where)] {given}", "[(if|given|with|when|a body has|suvat)] {given} [(find|what is|work out|calculate)] (u|v|s|a|t|the time|the distance|the displacement|the acceleration|the final velocity|the final speed|the initial velocity|the initial speed)"])
        .examples(&[("suvat u=10 a=2 t=5", "{\"v\" -> 20, \"s\" -> 75}"), ("SteadyMotion[{\"u\" -> 20, \"a\" -> -10, \"s\" -> 15}]", "{\"v\" -> 10, \"t\" -> 1, \"or v\" -> -10, \"or t\" -> 3}"), ("u=0, a=8, s=16, find v", "{\"v\" -> 16, \"t\" -> 2}"),
            ("SteadyMotion[{\"s\" -> 12, \"u\" -> 3, \"a\" -> 0}]", "{\"v\" -> 3, \"t\" -> 4}"), ("SteadyMotion[{\"u\" -> 10, \"a\" -> -10, \"s\" -> 6}]", "refused never gets there"), ("SteadyMotion[{\"u\" -> 5, \"v\" -> 1, \"a\" -> 2}]", "refused time would be below 0")]).cite("Values by SymPy, solve"),
    Entry::run("TimesAtRest[law: MotionLaw] -> List", "when a body stands still, from its place or its velocity", EXACT, exercises::at_rest)
        .ask(&["(when|at what time|at what times|times when) is [(it|the particle|the body|the object|particle|body|object)] (at rest|stationary|momentarily at rest|instantaneously at rest) [(if|for)] {law}", "[(a particle has|a particle moves with|a body has|if|when|given|a particle has displacement|a particle has velocity)] {law} (when|at what time|at what times|find when|find the time when|find the times when) [(is it|is the particle|it is|the particle is|is it momentarily|is the particle momentarily)] (at rest|stationary)"])
        .examples(&[("a particle has s = t^3 - 6t^2 + 9t, when is it at rest", "{t == 1, t == 3}"), ("TimesAtRest[v == t^2 - 4]", "{t == 2}"), ("TimesAtRest[v == t + 1]", "{}")]).cite("SymPy, solve"),
    Entry::run("VelocityThen[law: MotionLaw, t: CurvePlace] -> Any", "the velocity at a time, from the place or the velocity as a formula", EXACT, exercises::velocity_then)
        .ask(&["velocity (at|when|after) t = {t} (if|for|when|given) {law}", "velocity (when|at|after) {t} (if|for|when|given) {law}", "[(if|when|given|a particle has|a particle moves with)] {law} [(find|what is)] velocity (when|at|after) {t}"]).examples(&[("s = 5t^2, find the velocity when t = 3", "30"), ("VelocityThen[v == 3 t^2 + 1, 2]", "13")]).cite("SymPy, diff"),
    Entry::run("DerivativeAndTurns[f: Curve, x: CurveLetter = Automatic] -> List", "the derivative and the points where it is 0", EXACT, exercises::slope_and_turns)
        .ask(&["(differentiate|derivative of) {f} and (find|hence find|find the coordinates of) [(its|any|all)] (turning points|turning point|stationary points|stationary point|critical points|maximum and minimum points)"])
        .examples(&[("differentiate x^3 - 3x and find the turning points", "{\"Derivative\" -> 3 x^2 - 3, \"Local maximum\" -> CurvePoint[-1, 2], \"Local minimum\" -> CurvePoint[1, -2]}")]).cards(&[("Graph", "CurveView[f, x]")]).cite("SymPy, solveset and diff"),
    Entry::run("FirstTerms[n: CountOfTerms, s: NumberSequence] -> List", "the first terms of a sequence from its rule", EXACT, numbers::first_terms)
        .ask(&["[(list|write down|write out|write|find|what are|give)] first {n} (terms|numbers) of {s}", "[(list|write down|write out|write|find|what are|give)] first {n} (terms|numbers) of sequence [(with|whose|given by)] [nth term] {s}"])
        .examples(&[("list the first 5 terms of n^2 + 1", "{2, 5, 10, 17, 26}"), ("write down the first five terms of 4n - 1", "{3, 7, 11, 15, 19}"), ("FirstTerms[4, {3, 6, 12}]", "{3, 6, 12, 24}")]).cite("Values by SymPy"),
    Entry::means("SeriesFromStep[given: ArithmeticLetters] -> List", "sum and last term of an arithmetic series from a, d and n", "ArithmeticSeries[\"a\" /. given, \"d\" /. given, \"n\" /. given]")
        .ask(&["sum of [an] arithmetic (series|sequence|progression) [(with|where|if|when)] {given}"]).examples(&[("sum of an arithmetic series with a=5, d=3, n=20", "{\"Sum\" -> 670, \"Last term\" -> 62}")]).cite("Values by SymPy"),
    Entry::means("SeriesFromRatio[given: GeometricLetters] -> List", "sum and last term of a geometric series from a, r and n", "GeometricSeries[\"a\" /. given, \"r\" /. given, \"n\" /. given]")
        .ask(&["sum of [a] geometric (series|sequence|progression) [(with|where|if|when)] {given}"]).examples(&[("sum of a geometric series with a=3, r=2, n=5", "{\"Sum\" -> 93, \"Last term\" -> 48}")]).cite("Values by SymPy"),
    Entry::means("CurvesMeet[f: Equation, g: Equation] -> List", "where two lines or curves meet", "SimultaneousEquations[{f, g}]")
        .ask(&["where {f} meets {g}", "[(line|curve|the line|the curve|where does|find where|where does the line|where does the curve)] {f} (meets|meet|intersects|intersect|cuts|cut|crosses) [(circle|curve|line|parabola|the circle|the curve|the line|the parabola)] {g}", "{f} and {g} (solve simultaneously|simultaneously|solve the simultaneous equations)"])
        .examples(&[("line x + y = 3 meets circle x^2 + y^2 = 5", "{{x -> 2, y -> 1}, {x -> 1, y -> 2}}"), ("CurvesMeet[y == x + 1, y == x]", "{}")]).cite("SymPy, solve"),
    // ---------- sequences and sums ----------
    Entry::run("SequenceTerm[n: CountOfTerms, s: NumberSequence] -> Number", "one term of a sequence", EXACT, numbers::term)
        .ask(&["{n} term (of|in) {s}", "term (number|) {n} of {s}"]).examples(&[("10th term of 3n+2", "32"), ("SequenceTerm[20, {3, 7, 11}]", "79"), ("8th term of 3, 6, 12", "384"), ("SequenceTerm[6, {1, 4, 9, 16}]", "36"), ("SequenceTerm[9, {1, 1, 2, 3, 5}]", "refused how they go on")]).cite("Values by SymPy"),
    Entry::run("NextTerms[s: NumberSequence, n: CountOfTerms = 1] -> Any", "how a sequence goes on", EXACT, numbers::next)
        .ask(&["next {n} (terms|numbers) (of|in|after) {s}", "{n} more (terms|numbers) (of|in|after) {s}", "(what|) (comes|) next (term|number|) (in|of|after) {s}"]).examples(&[("next three terms of 5, 9, 13", "{17, 21, 25}"), ("what comes next in 3, 6, 12", "24"), ("NextTerms[{1, 4, 9, 16}, 2]", "{25, 36}"), ("NextTerms[{2, 3, 5, 7, 11}]", "refused how they go on"), ("next term of 3, 6", "refused Give at least three")]).cite("Values by SymPy; OEIS A000290"),
    Entry::run("NthTermRule[s: NumberSequence] -> Formula", "the n-th term of a sequence as a formula", EXACT, numbers::rule_of)
        .ask(&["nth term (of|for|) {s}", "(quadratic nth term|quadratic nth term rule|nth term rule|nth term formula) (of|for|) {s}", "(rule|formula) for nth term of {s}"]).examples(&[("nth term of 3, 7, 11", "4 n - 1"), ("quadratic nth term of 3, 8, 15, 24", "n^2 + 2 n"), ("NthTermRule[{3, 6, 12}]", "3 2^(n - 1)")]).cite("SymPy, interpolate"),
    Entry::run("SequenceSum[n: CountOfTerms, s: NumberSequence] -> Number", "the sum of the first terms of a sequence", EXACT, numbers::sum_first)
        .ask(&["sum of (first|) {n} terms of {s}", "{s} sum of (first|) {n} terms", "(add|add up|total) (the|) first {n} terms of {s}"])
        .examples(&[("sum of the first 20 terms of 3, 7, 11", "820"), ("geometric sequence 3, 6, 12 sum of first 10 terms", "3069"), ("SequenceSum[100, n]", "5050"), ("SequenceSum[5, {1, 4, 9, 16}]", "55")]).cite("Values by SymPy"),
    Entry::run("SumToInfinity[s: NumberSequence] -> Number", "what the sum of a geometric sequence comes to without an end", EXACT, numbers::sum_all)
        .ask(&["sum to infinity (of|for) {s}", "sum of all terms of {s}", "sum of (infinite|endless) (series|sequence) {s}"]).examples(&[("sum to infinity of 8, 4, 2", "16"), ("SumToInfinity[{9, -3, 1}]", "27/4"), ("SumToInfinity[{1, 2, 4}]", "refused no limit"), ("SumToInfinity[{3, 5, 7}]", "refused geometric")]).cite("Values by SymPy"),
    Entry::run("GeometricLimit[given: FirstAndRatio] -> Number", "the same from {first term, ratio}", EXACT, numbers::sum_ratio)
        .ask(&["sum to infinity (with|if|when|of a geometric series with|where|) {given}"]).examples(&[("sum to infinity a=8 r=1/2", "16"), ("GeometricLimit[{5, 1}]", "refused no limit"), ("GeometricLimit[{12, -1/3}]", "9")]).cite("Values by SymPy"),
    Entry::run("InfiniteSum[f: SeriesTerm] -> Number", "the sum over 1, 2, 3 and so on", EXACT, numbers::series)
        .ask(&["(sum of|infinite sum of|sum of the series|infinite series) {f}", "sum of {f} (to infinity|for all n|from 1 to infinity)"])
        .examples(&[("sum of 1/n^2", "Pi^2/6"), ("sum of 1/2^n", "1"), ("InfiniteSum[1/n]", "refused no limit"), ("sum of 1/(n(n+1))", "1")]).cite("Euler 1735 for Pi^2/6; SymPy, summation"),
    Entry::run("SumBetween[f: SeriesTerm, from: CurvePlace, to: SumEnd] -> Any", "a sum from one number to another, or to a letter", EXACT, numbers::sum_between)
        .ask(&["(sum of|sum) {f} (from|for) {from} to {to}", "(sum of|sum) {f} (for|where|with) (r|k|n|i) (from|between|=) {from} (to|and) {to}"]).examples(&[("sum of r from 1 to n", "n (n + 1)/2"), ("SumBetween[k^2, 1, n]", "n (n + 1) (2 n + 1)/6"), ("SumBetween[n^3, 1, n]", "n^2 (n + 1)^2/4"), ("sum of 2n+1 from n=1 to n=20", "440")]).cite("SymPy, summation"),
    Entry::run("ArithmeticSeries[a: Number, d: Number, n: CountOfTerms] -> List", "sum and last term from first term and common difference", EXACT, numbers::arithmetic)
        .ask(&["sum of (an|) arithmetic (series|sequence|progression) & first term {a} & common difference {d} & {n} terms"]).examples(&[("sum of arithmetic series first term 3 common difference 4 20 terms", "{\"Sum\" -> 820, \"Last term\" -> 79}"), ("ArithmeticSeries[10, -3/2, 8]", "{\"Sum\" -> 38, \"Last term\" -> -1/2}")]).cite("Values by SymPy"),
    Entry::run("GeometricSeries[a: Number, r: Number, n: CountOfTerms] -> List", "sum and last term from first term and common ratio", EXACT, numbers::geometric)
        .ask(&["sum of (a|) geometric (series|sequence|progression) & first term {a} & common ratio {r} & {n} terms"]).examples(&[("sum of geometric series first term 3 common ratio 2 10 terms", "{\"Sum\" -> 3069, \"Last term\" -> 1536}"), ("GeometricSeries[5, 1, 4]", "{\"Sum\" -> 20, \"Last term\" -> 5}"), ("GeometricSeries[81, 1/3, 5]", "{\"Sum\" -> 121, \"Last term\" -> 1}")]).cite("Values by SymPy"),
    Entry::run("CommonDifference[s: NumberSequence] -> Number", "the step of an arithmetic sequence", EXACT, numbers::difference)
        .ask(&["common difference (of|in) {s}"]).examples(&[("common difference of 3, 7, 11", "4"), ("CommonDifference[{5, 7/2, 2}]", "-3/2"), ("common difference of 3, 6, 12", "refused not equal")]).cite("Values by hand"),
    Entry::run("CommonRatio[s: NumberSequence] -> Number", "the factor of a geometric sequence", EXACT, numbers::ratio)
        .ask(&["common ratio (of|in) {s}"]).examples(&[("common ratio of 3, 6, 12", "2"), ("CommonRatio[{8, -4, 2}]", "-1/2"), ("common ratio of 3, 7, 11", "refused not equal")]).cite("Values by hand"),
    Entry::run("SequenceKind[s: NumberSequence] -> Text", "is a sequence arithmetic, geometric or quadratic?", EXACT, numbers::sort)
        .ask(&["is {s} (arithmetic or geometric|geometric or arithmetic|an arithmetic sequence|a geometric sequence|arithmetic|geometric)", "(kind|type) of sequence is {s}"])
        .examples(&[("is 2,4,8 arithmetic or geometric", "\"geometric\""), ("SequenceKind[{3, 7, 11}]", "\"arithmetic\""), ("SequenceKind[{1, 4, 9, 16}]", "\"neither: it is quadratic\""), ("SequenceKind[{5, 5, 5}]", "\"both: all terms are equal\"")]).cite("Values by hand"),
    Entry::run("TermNumber[s: NumberSequence, v: Number] -> Integer", "at which place of a sequence a number stands", EXACT, numbers::place)
        .ask(&["which term of {s} (is|equals|has the value) {v}", "(position|place) of {v} in the sequence {s}"]).examples(&[("which term of 3, 7, 11 is 99", "25"), ("TermNumber[n^2 + 1, 50]", "7"), ("TermNumber[{3, 7, 11}, 100]", "refused no term")]).cite("Values by SymPy"),
    Entry::run("SequenceHas[v: Number, s: NumberSequence] -> Truth", "is a number a term of a sequence?", EXACT, numbers::has)
        .ask(&["is {v} (in|a term of|a term in|part of|a number in|a member of) (the|) sequence {s}", "is {v} a term of {s}", "does {v} (appear in|occur in|belong to) (the|) (sequence|) {s}"]).examples(&[("is 50 in the sequence 3n+2", "True"), ("SequenceHas[51, 3 n + 2]", "False"), ("is 2 a term of 3n+2", "False")]).cite("Values by SymPy"),
    Entry::run("RecursionTerms[rule: Recursion, n: CountOfTerms] -> List", "the first terms where each is made from the last", EXACT, numbers::by_rule)
        .ask(&["{rule} (find|) (first|) {n} terms", "first {n} terms of {rule}"]).examples(&[("u_{n+1}=2u_n+1, u_1=3 first 5 terms", "{3, 7, 15, 31, 63}"), ("RecursionTerms[{u + n, {1, 1}}, 6]", "{1, 2, 4, 7, 11, 16}")]).cite("Values by SymPy, rsolve; OEIS A000124"),
    Entry::run("IterationTable[f: Curve, start: RealValue, n: CountOfTerms = 5, x: CurveLetter = Automatic] -> List", "x, f(x), f(f(x)) and so on, as decimals", Basis::Machine, numbers::iterate)
        .ask(&["(iterate|iteration|fixed point iteration) (of|for|) {f} (from|starting at|starting from|with x0 =|x0 =|start|starting with) {start}", "(iterate|iteration|fixed point iteration) (of|for|) {f} (from|starting at|starting from|with x0 =|x0 =|start|starting with) {start} {n} (times|steps|iterations)"])
        .examples(&[("Abs[IterationTable[Cos[x], 1, 40][[41]] - 0.7390851332] < 10^-6", "True"), ("IterationTable[x/2 + 1, 0, 3]", "{0., 1., 1.5, 1.75}"), ("IterationTable[x^2, 10, 20]", "refused leave the numbers")]).cite("OEIS A003957 for x = cos x"),
    Entry::run("LinearRecurrence[factors: List, start: List, n: Integer] -> List", "the terms of a sequence whose next term is made of the last ones", EXACT, numbers::recurrence)
        .examples(&[("LinearRecurrence[{1, 1}, {1, 1}, 10]", "{1, 1, 2, 3, 5, 8, 13, 21, 34, 55}"), ("LinearRecurrence[{2, -1}, {3, 7}, 5]", "{3, 7, 11, 15, 19}")]).cite("OEIS A000045"),
    // ---------- angles in degrees ----------
    Entry::means("SinDegrees[x: Number] -> Number", "the sine of an angle in degrees", "Sin[x Pi/180]").examples(&[("SinDegrees[30]", "1/2"), ("SinDegrees[60]", "Sqrt[3]/2")]).cite("Values by SymPy"),
    Entry::means("CosDegrees[x: Number] -> Number", "the cosine of an angle in degrees", "Cos[x Pi/180]").examples(&[("CosDegrees[60]", "1/2"), ("CosDegrees[180]", "-1")]).cite("Values by SymPy"),
    Entry::means("TanDegrees[x: Number] -> Number", "the tangent of an angle in degrees", "Tan[x Pi/180]").examples(&[("TanDegrees[45]", "1"), ("TanDegrees[60]", "Sqrt[3]")]).valid(&["Cos[x Pi/180] != 0"]).cite("Values by SymPy"),
    Entry::means("ArcSinDegrees[x: Number] -> Number", "the angle from -90 to 90 degrees with this sine", "180 ArcSin[x]/Pi").valid(&["-1 <= x <= 1"]).examples(&[("ArcSinDegrees[1/2]", "30"), ("ArcSinDegrees[-1]", "-90")]).cite("Values by SymPy"),
    Entry::means("ArcCosDegrees[x: Number] -> Number", "the angle from 0 to 180 degrees with this cosine", "180 ArcCos[x]/Pi").valid(&["-1 <= x <= 1"]).examples(&[("ArcCosDegrees[1/2]", "60"), ("ArcCosDegrees[-1]", "180")]).cite("Values by SymPy"),
    Entry::means("ArcTanDegrees[x: Number] -> Number", "the angle between -90 and 90 degrees with this tangent", "180 ArcTan[x]/Pi").examples(&[("ArcTanDegrees[1]", "45"), ("ArcTanDegrees[-Sqrt[3]]", "-60")]).cite("Values by SymPy"),
    Entry::run("DMSString[angle: AngleEnd] -> Text", "an angle in degrees, minutes and seconds", Basis::Machine, numbers::dms).ask(&["{angle} (degrees|) in degrees minutes and seconds"]).taken("A plain number is taken as degrees.")
        .examples(&[("DMSString[12.5125]", "\"12° 30′ 45″\""), ("DMSString[-3/4]", "\"-0° 45′ 0″\""), ("12.5125 degrees in degrees minutes and seconds", "\"12° 30′ 45″\"")]).cite("A minute is 1/60 degree and a second 1/60 minute: SI Brochure, table 8"),
    Entry::run("FromDMS[parts: List] -> Number", "the angle in degrees from degrees, minutes and seconds", EXACT, numbers::from_dms).examples(&[("FromDMS[{12, 30, 45}]", "1001/80"), ("FromDMS[{-3, 30}]", "-7/2"), ("FromDMS[{1, 75}]", "refused below 60")]).cite("SI Brochure, table 8"),
    Entry::means("AngleVector[angle: AngleEnd] -> List", "the vector of length 1 in this direction", "{Cos[angle], Sin[angle]}").ask(&["unit vector at {angle}"]).taken("A plain number is an angle in radians. It is measured from the x-axis, against the clock.").examples(&[("AngleVector[Pi/6]", "{Sqrt[3]/2, 1/2}"), ("unit vector at 90°", "{0, 1}")]).cite("Values by SymPy"),
    Entry::means("CirclePoints[n: Integer] -> List", "points at equal distances on a circle with radius 1", "Table[{Cos[Pi (2 k + 1)/n - Pi/2], Sin[Pi (2 k + 1)/n - Pi/2]}, {k, 0, n - 1}]").valid(&["n > 0", "n <= 1000"]).taken("The lowest side is level; against the clock from its right end.").ask(&["{n} (equally spaced|) points on a circle"])
        .examples(&[("CirclePoints[3]", "{{Sqrt[3]/2, -1/2}, {0, 1}, {-Sqrt[3]/2, -1/2}}"), ("CirclePoints[4]", "{{1/Sqrt[2], -1/Sqrt[2]}, {1/Sqrt[2], 1/Sqrt[2]}, {-1/Sqrt[2], 1/Sqrt[2]}, {-1/Sqrt[2], -1/Sqrt[2]}}")]).cite("Values by SymPy"),
    Entry::means("SquareWave[x: Number] -> Number", "1 and -1 in turn, with the period 1", "(-1)^Floor[2 x]").examples(&[("SquareWave[1/4]", "1"), ("SquareWave[3/4]", "-1"), ("SquareWave[0]", "1")]).cite("Weisstein, Square Wave, MathWorld"),
    Entry::means("TriangleWave[x: Number] -> Number", "up and down in straight lines, with the period 1", "1 - 4 Abs[1/2 - Mod[x + 1/4, 1]]").examples(&[("TriangleWave[1/4]", "1"), ("TriangleWave[1/8]", "1/2"), ("TriangleWave[3/4]", "-1"), ("TriangleWave[0]", "0")]).cite("Weisstein, Triangle Wave, MathWorld"),
    Entry::means("SawtoothWave[x: Number] -> Number", "from 0 to 1 again and again", "x - Floor[x]").examples(&[("SawtoothWave[7/4]", "3/4"), ("SawtoothWave[-1/4]", "3/4")]).cite("Weisstein, Sawtooth Wave, MathWorld"),
    Entry::means("LogisticSigmoid[x: Number] -> Number", "1/(1 + E^-x)", "1/(1 + E^-x)").examples(&[("LogisticSigmoid[0]", "1/2"), ("LogisticSigmoid[Log[3]]", "3/4")]).laws(&["LogisticSigmoid[Log[3]] + LogisticSigmoid[-Log[3]] == 1"]).cite("DLMF, or any book on logistic regression; values by SymPy"),
    Entry::planned("AnglePath[turns: List] -> List", "the path of somebody who goes one step after each turn"),
    Entry::run("SolveAngles[equation: AngleEquation, from: AngleEnd, to: AngleEnd, x: CurveLetter = Automatic] -> List", "all solutions between two angles, both ends included", EXACT, curves::angles)
        .ask(&["solve {equation} (for|between|from|over|in the range|in the interval|on) (x|) (between|from|in|) {from} (to|and) {to}", "(x|angles|all angles|all x|values of x) (between|from) {from} (and|to) {to} (with|where|for which|such that|so that) {equation}"])
        .examples(&[("solve sin x = 0.5 for 0 to 360", "{Quantity[30, \"deg\"], Quantity[150, \"deg\"]}"), ("SolveAngles[Cos[x] == 1/2, 0, 2 Pi]", "{Pi/3, 5 Pi/3}"), ("SolveAngles[Tan[x] == 1, 0, 360]", "{Quantity[45, \"deg\"], Quantity[225, \"deg\"]}"),
            ("SolveAngles[Sin[2 x] == Cos[x], 0, 2 Pi]", "{Pi/6, Pi/2, 5 Pi/6, 3 Pi/2}"), ("SolveAngles[Sin[x] == 0, 10, 50]", "refused degrees or in radians"), ("SolveAngles[Sin[x] == 2, 0, 360]", "{}"), ("solve sin(x+30) = 0.5 for 0 to 360", "{Quantity[0, \"deg\"], Quantity[120, \"deg\"], Quantity[360, \"deg\"]}"), ("SolveAngles[Sin[x + Pi/6] == 1/2, 0, 360]", "refused pi beside the angle")]).cards(&[("Graph", "AngleView[equation, from, to, x]")]).cite("SymPy, solveset"),
    Entry::run("AngleView[equation: AngleEquation, from: AngleEnd, to: AngleEnd, x: CurveLetter = Automatic] -> Any", "both sides of an equation between two angles, as a picture", EXACT, curves::angle_view).examples(&[("AngleView[Sin[x] == 1/2, 0, 360] /. Hold[Plot[{f_, g_}, r_]] -> {f, g, r}", "{Sin[Pi x/180], 1/2, {x, 0, 360}}"), ("AngleView[Cos[x] == 0, 0, 2 Pi]", "Hold[Plot[{Cos[x], 0}, {x, 0, 2 Pi}]]")]).cite("A picture, not a value"),
    Entry::means("SolveInDegrees[equation: AngleEquation] -> List", "all solutions from 0° to 360°", "SolveAngles[equation, Quantity[0, \"deg\"], Quantity[360, \"deg\"]]").taken("Every full turn more gives another solution.")
        .ask(&["solve {equation} in degrees"]).examples(&[("solve sin x = 1/2 in degrees", "{Quantity[30, \"deg\"], Quantity[150, \"deg\"]}")]).cards(&[("Graph", "AngleView[equation, 0, 360]")]).cite("SymPy, solveset"),
    Entry::means("SingleAngles[f: SumOfAngles] -> Formula", "a sine or cosine of a sum or a multiple in terms of the single angles", "TrigExpand[f]").ask(&["expand {f}", "(double angle formula|addition formula|compound angle formula) (for|of) {f}", "{f} in terms of single angles"])
        .examples(&[("expand sin(a+b)", "Cos[b] Sin[a] + Cos[a] Sin[b]"), ("SingleAngles[Sin[2 x]]", "2 Cos[x] Sin[x]")]).cite("DLMF 4.21.2 and 4.21.27"),
    Entry::run("WrittenAs[f: Curve, shape: FormShape, x: CurveLetter = Automatic] -> Any", "a sine and a cosine as one wave, or a quadratic with one square", EXACT, algebra::in_form)
        .ask(&["(write|express|put|) {f} in form {shape}", "(write|express|) {f} as {shape}"])
        .examples(&[("WrittenAs[3 Sin[x] + 4 Cos[x], \"R sin(x + a)\"]", "{\"Form\" -> 5 Sin[x + ArcTan[4/3]], \"R\" -> 5, \"a\" -> ArcTan[4/3], \"a in degrees\" -> 53.1301}"), ("WrittenAs[Sin[x] - Sqrt[3] Cos[x], \"R sin(x - a)\"]", "{\"Form\" -> 2 Sin[x - Pi/3], \"R\" -> 2, \"a\" -> Pi/3, \"a in degrees\" -> 60}"),
            ("write x^2-6x+2 in the form (x+a)^2+b", "(x - 3)^2 - 7")]).cards(&[("Graph", "CurveView[f, x]")]).cite("Values by SymPy"),
    Entry::run("WaveParts[f: Curve, x: CurveLetter = Automatic] -> List", "amplitude, period and middle line of one wave", EXACT, curves::swing)
        .ask(&["(amplitude|amplitude and period|period and amplitude|midline|amplitude period and midline) of {f}"]).examples(&[("amplitude of 3 sin(2x)+1", "{\"Amplitude\" -> 3, \"Period\" -> Pi, \"Middle value\" -> 1, \"Highest value\" -> 4, \"Lowest value\" -> -2}"),
            ("WaveParts[3 Sin[x] + 4 Cos[x]]", "{\"Amplitude\" -> 5, \"Period\" -> 2 Pi, \"Middle value\" -> 0, \"Highest value\" -> 5, \"Lowest value\" -> -5}"), ("amplitude of tan x", "refused no amplitude"), ("amplitude of x^2", "refused not one wave")]).cards(&[("Graph", "CurveView[f, x]")]).cite("Values by SymPy"),
    Entry::run("SineRule[given: TriangleGiven] -> List", "a triangle from a side, the angle opposite to it and one more side or angle", Basis::Machine, triangle::sine_rule).ask(&["(sine rule|law of sines|sin rule) (with|for|if|when|) {given}", "(triangle|) (with|) {given} (find the angles|find the angle|find the sides|find the missing side|) (using|by|with) (sine rule|law of sines|sin rule)", "(side a|side b|side c|angle A|angle B|angle C|the angles) (using|by|with) (sine rule|law of sines|sin rule) {given}", "(use|using) (sine rule|law of sines|sin rule) (to|) (find|) (a|b|c|the angles|the angle|the sides|the missing side|) (when|if|with|given|for|where) {given}"])
        .examples(&[("sine rule a=5, A=30, B=45", "{\"b\" -> 5 Sqrt[2], \"C\" -> Quantity[105, \"deg\"], \"c\" -> 5 (Sqrt[2] + Sqrt[6])/2}"), ("SineRule[{\"a\" -> 5, \"b\" -> 5 Sqrt[3], \"A\" -> 30}]", "{\"B\" -> Quantity[60, \"deg\"], \"or B\" -> Quantity[120, \"deg\"]}"),
            ("SineRule[{\"a\" -> 1, \"b\" -> 3, \"A\" -> 30}]", "refused no such triangle"), ("SineRule[{\"a\" -> 5, \"b\" -> 7, \"C\" -> 60}]", "refused cosine rule"), ("SineRule[{\"A\" -> 45, \"B\" -> 45, \"c\" -> 2}]", "{\"C\" -> Quantity[90, \"deg\"], \"a\" -> Sqrt[2], \"b\" -> Sqrt[2]}")]).cite("DLMF 4.42.4; values by SymPy"),
    Entry::run("CosineRule[given: TriangleGiven] -> List", "a side from two sides and the angle between them, or the angles from three sides", Basis::Machine, triangle::cosine_rule).ask(&["(cosine rule|law of cosines|cos rule) (with|for|if|when|) {given}", "(triangle|) (with|) {given} (find the angles|find the angle|find the sides|find the missing side|) (using|by|with) (cosine rule|law of cosines|cos rule)", "(side a|side b|side c|angle A|angle B|angle C|the angles) (using|by|with) (cosine rule|law of cosines|cos rule) {given}", "(use|using) (cosine rule|law of cosines|cos rule) (to|) (find|) (a|b|c|the angles|the angle|the sides|the missing side|) (when|if|with|given|for|where) {given}"])
        .examples(&[("cosine rule sides 5 and 7 angle 60", "{\"c\" -> Sqrt[39]}"), ("CosineRule[{\"a\" -> 3, \"b\" -> 4, \"C\" -> 90}]", "{\"c\" -> 5}"), ("CosineRule[{\"a\" -> 7, \"b\" -> 5, \"c\" -> 3}]", "{\"A\" -> Quantity[120, \"deg\"], \"B\" -> Quantity[38.213211, \"deg\"], \"C\" -> Quantity[21.786789, \"deg\"]}"), ("CosineRule[{\"a\" -> 1, \"b\" -> 2, \"c\" -> 3}]", "refused no such triangle")]).cite("DLMF 4.42.5; values by mpmath"),
    // ---------- polynomials and formulas ----------
    Entry::run("CompletedSquare[f: Curve, x: CurveLetter = Automatic] -> Formula", "a quadratic written with one square", EXACT, algebra::square).ask(&["complete the square (in|of|for|) {f}", "{f} with the square completed", "(write|express|put|) {f} (in|into) (completed square form|vertex form|turning point form)"])
        .examples(&[("complete the square x^2+6x+1", "(x + 3)^2 - 8"), ("CompletedSquare[2 x^2 - 8 x + 3]", "2 (x - 2)^2 - 5"), ("CompletedSquare[x^3]", "refused quadratic")]).laws(&["Expand[CompletedSquare[f, x] - f] == 0"]).cite("Values by SymPy"),
    Entry::run("PolynomialDegree[f: Curve] -> Integer", "the highest power", EXACT, algebra::degree).ask(&["degree of {f}"]).examples(&[("degree of x^3+2x", "3"), ("PolynomialDegree[x^2 y^3 + x^4]", "5"), ("PolynomialDegree[(x + 1)^2 - x^2]", "1")]).cite("SymPy, Poly.total_degree"),
    Entry::run("FactorList[f: Curve] -> List", "the factors with how often they occur, the number in front first", EXACT, algebra::factor_list).ask(&["list of factors of {f}"]).laws(&["Expand[Times @@ (Power @@@ FactorList[f]) - f] === 0"]).examples(&[("FactorList[2 x^3 - 2 x]", "{{2, 1}, {x, 1}, {x - 1, 1}, {x + 1, 1}}"), ("FactorList[(x + 1)^3 (x - 2)]", "{{1, 1}, {x - 2, 1}, {x + 1, 3}}")]).cite("Values by SymPy, factor_list"),
    Entry::planned("FactorSquareFree[f: Formula] -> Formula", "factored only as far as repeated factors go"),
    Entry::planned("FactorSquareFreeList[f: Formula] -> List", "the same as a list"),
    Entry::known("CoefficientRules[f: Formula, letters: Any] -> List", "exponents with their coefficients").examples(&[("CoefficientRules[x^2 + 3 y, {x, y}]", "{{2, 0} -> 1, {0, 1} -> 3}")]),
    Entry::planned("FromCoefficientRules[rules: List, letters: Any] -> Formula", "the polynomial from such rules"),
    Entry::planned("CoefficientArrays[f: Any, letters: Any] -> List", "the coefficients of equations as arrays"),
    Entry::known("Variables[f: Formula] -> List", "the letters of a polynomial").ask(&["(variables|letters) (in|of) {f}"]).examples(&[("Variables[x^2 + 3 y]", "{x, y}")]),
    Entry::known("PolynomialQ[f: Formula, letters: Variable] -> Truth", "is it a polynomial?").ask(&["is {f} a polynomial in {letters}"]).examples(&[("PolynomialQ[x + Sin[x], x]", "False")]),
    Entry::planned("PolynomialExtendedGCD[p: Formula, q: Formula, x: Variable] -> List", "the greatest common divisor and how it is made of the two"),
    Entry::run("PolynomialQuotientRemainder[p: Curve, q: Curve, x: CurveLetter = Automatic] -> List", "quotient and remainder of a division", EXACT, algebra::both_parts).ask(&["quotient and remainder (when|of) {p} (is divided by|divided by|by) {q}"])
        .examples(&[("PolynomialQuotientRemainder[x^3 + 2 x^2 - 5 x + 1, x + 1, x]", "{x^2 + x - 6, 7}"), ("PolynomialQuotientRemainder[x^2, 0, x]", "refused divided by 0")]).laws(&["Expand[PolynomialQuotientRemainder[p, q, x] . {q, 1} - p] == 0"]).cite("SymPy, div"),
    Entry::run("LongDivision[p: Curve, q: Curve, x: CurveLetter = Automatic] -> List", "written division of polynomials, one term of the quotient after the other", EXACT, algebra::long_division)
        .ask(&["(polynomial long division|long division|polynomial division|algebraic long division|algebraic division) (of|for|) {p} (by|divided by) {q}", "(divide|) {p} by {q} (using|by|with) (polynomial long division|long division|algebraic long division|polynomial division)"])
        .examples(&[("long division of x^3+2x^2-5x+1 by x+1", "{\"Quotient\" -> x^2 + x - 6, \"Remainder\" -> 7}"), ("LongDivision[x^4 - 1, x^2 + x]", "{\"Quotient\" -> x^2 - x + 1, \"Remainder\" -> -x - 1}"), ("LongDivision[x, x^2]", "{\"Quotient\" -> 0, \"Remainder\" -> x}")]).cite("SymPy, div"),
    Entry::run("DivisionRemainder[p: Curve, q: Curve, x: CurveLetter = Automatic] -> Any", "the remainder of one polynomial divided by another", EXACT, algebra::remainder)
        .ask(&["remainder (when|if) {p} (is divided by|divided by) {q}", "remainder of {p} (divided by|by) {q}", "remainder theorem {p} (divided by|by) {q}"]).examples(&[("remainder when x^3-2x+5 is divided by x-2", "9"), ("DivisionRemainder[x^4 + 1, x^2 + x, x]", "1 - x")]).cite("SymPy, rem"),
    Entry::run("FactorQ[q: Curve, p: Curve, x: CurveLetter = Automatic] -> Truth", "does one polynomial divide another?", EXACT, algebra::is_factor)
        .ask(&["is {q} a factor of {p}", "(prove|verify|check|) (that|) {q} is a factor of {p}"]).examples(&[("is x-1 a factor of x^3-6x^2+11x-6", "True"), ("show that x-2 is a factor of x^3-8", "True"), ("FactorQ[x + 1, x^3 - 8]", "False")]).cite("SymPy, rem"),
    Entry::run("FactorTheorem[p: Curve, x: CurveLetter = Automatic] -> Formula", "factors found by trying the divisors of the last number", EXACT, algebra::by_theorem)
        .ask(&["factor theorem (for|of|on|) {p}", "(use|using) factor theorem (for|of|on|to factorise|to factorize) {p}", "(factorise|factorize|factor) {p} (using|by|with) (the|) factor theorem"]).examples(&[("factor theorem x^3-6x^2+11x-6", "(x - 1) (x - 2) (x - 3)"), ("FactorTheorem[2 x^3 + x^2 - 13 x + 6]", "(x - 2) (x + 3) (2 x - 1)")]).cite("SymPy, factor"),
    Entry::run("PartialFractions[f: Curve, x: CurveLetter = Automatic] -> Formula", "a fraction as a sum of simpler ones", EXACT, algebra::partial)
        .ask(&["partial fractions (of|for|) {f}", "(express|write|split|resolve|decompose|) {f} (in|into|as|using) partial fractions"]).examples(&[("express (5x+1)/((x-1)(x+2)) in partial fractions", "2/(x - 1) + 3/(x + 2)"), ("PartialFractions[1/((x + 1) (x - 2))]", "1/(3 (x - 2)) - 1/(3 (x + 1))"), ("PartialFractions[x^2]", "refused below the line")]).cite("SymPy, apart"),
    Entry::run("BinomialExpansion[f: BinomialPower, terms: SeriesEnd = 0, x: CurveLetter = Automatic] -> Any", "a power of a sum multiplied out by the binomial theorem", EXACT, algebra::binomial)
        .ask(&["binomial expansion (of|for|) {f}", "(binomial expansion|expansion|series expansion) (of|for|) {f} (up to|as far as|to|up to and including) {terms}", "(expand|) {f} (up to|as far as|up to and including) {terms}", "first {terms} terms (of|in) (the|) (binomial expansion|expansion) of {f}", "first {terms} terms (of|in) {f}", "expand {f} (using|by|with) (the|) binomial (theorem|expansion)"])
        .examples(&[("binomial expansion of (1+x)^5", "1 + 5 x + 10 x^2 + 10 x^3 + 5 x^4 + x^5"), ("first four terms of (1+x)^(1/2)", "ConditionalExpression[1 + x/2 - x^2/8 + x^3/16, Abs[x] < 1]"), ("binomial expansion of (1-2x)^(-1) up to x^3", "ConditionalExpression[1 + 2 x + 4 x^2 + 8 x^3, 2 Abs[x] < 1]"),
            ("BinomialExpansion[(2 - 3 x)^7, 3]", "128 - 1344 x + 6048 x^2")]).cite("DLMF 4.6.7; SymPy, series"),
    Entry::run("SplitLogarithm[f: LogFormula] -> Formula", "a logarithm of a product, a quotient or a power as a sum of logarithms", EXACT, algebra::spread)
        .ask(&["expand {f}", "(write|express|) {f} (as a sum of logs|as a sum of logarithms|as separate logs|in terms of single logs)"]).examples(&[("expand ln(x^2 y)", "ConditionalExpression[2 Log[x] + Log[y], x > 0 && y > 0]"), ("SplitLogarithm[Log[Sqrt[a]/b]]", "ConditionalExpression[Log[a]/2 - Log[b], a > 0 && b > 0]")]).cite("DLMF 4.8.1 to 4.8.5"),
    Entry::run("SingleLogarithm[f: LogSum] -> Formula", "a sum of logarithms as one", EXACT, algebra::join).ask(&["(write|express|combine|) {f} (as|into) (a|one|) (single logarithm|single log|one logarithm|one log|logarithm)", "condense {f}"]).examples(&[("write log x + 2 log y as a single logarithm", "ConditionalExpression[Log[x y^2], x > 0 && y > 0]"), ("SingleLogarithm[Log[12] - Log[4]]", "Log[3]"), ("SingleLogarithm[Log[x] + 1]", "refused one logarithm")]).cite("DLMF 4.8.1 to 4.8.5"),
    Entry::means("FractionOver[p: Curve, q: Curve] -> Any", "one formula over another, with everything cancelled", "Simplify[p/q]").ask(&["(simplify|) {p} over {q}"]).examples(&[("simplify x^2-9 over x+3", "ConditionalExpression[x - 3, x + 3 != 0]")]).cite("SymPy, cancel"),
    Entry::run("Substituted[f: Curve, values: LetterValues] -> Any", "a formula with numbers put in", EXACT, algebra::substitute)
        .ask(&["substitute {values} (into|in) {f}", "(put|plug) {values} (into|in) {f}"]).examples(&[("substitute x=3 into 2x^2-5", "13"), ("Substituted[3 a + 2 b, {a -> 4, b -> 5}]", "22"), ("Substituted[x^2, {z -> 1}]", "refused no z")]).cite("Values by SymPy"),
    Entry::run("FunctionValue[functions: FunctionRules, wanted: FunctionTask] -> Any", "values, chains, inverses and equations of functions with names", EXACT, algebra::work_out)
        .ask(&["(if|given|given that|when|with|let|for|) {functions} (find|work out|what is|evaluate|solve|calculate|then find|then) {wanted}", "(composite function|composition|) {wanted} (if|when|where|given|given that|for|with) {functions}"])
        .examples(&[("f(x)=2x+1, g(x)=x^2, find fg(3)", "19"), ("f(x)=2x+1, g(x)=x^2, find gf(3)", "49"), ("f(x)=2x+3 find f^-1(x)", "(x - 3)/2"), ("f(x)=x^2-1 solve f(x)=8", "{-3, 3}"), ("f(x)=x^3-3x find f'(2)", "9"), ("FunctionValue[{f[x] -> x^2}, \"f^-1(4)\"]", "refused no inverse")]).cite("Values by SymPy"),
    Entry::run("HornerForm[f: Formula] -> Formula", "multiplied out from the inside, for quick calculation", EXACT, algebra::horner).ask(&["horner form of {f}"]).examples(&[("HornerForm[3 x^2 + 2 x + 1]", "1 + x (2 + 3 x)"), ("HornerForm[x^3 - 6 x + 5]", "5 + x (-6 + x^2)")]).cite("SymPy, horner"),
    Entry::run("InterpolatingPolynomial[points: List, x: Any = x] -> Formula", "the polynomial through given points", EXACT, algebra::through).examples(&[("InterpolatingPolynomial[{{0, 1}, {1, 2}, {2, 5}}, x]", "x^2 + 1"), ("InterpolatingPolynomial[{1, 4, 9}, 5]", "25")]).cite("SymPy, interpolate"),
    Entry::means("PolynomialThrough[points: PlanePoints] -> Formula", "the polynomial of the lowest degree through points", "InterpolatingPolynomial[points, x]").ask(&["(polynomial|cubic|curve) (through|that passes through|passing through|that goes through) {points}"]).examples(&[("polynomial through (0,1), (1,2), (2,5), (3,16)", "x^3 - 2 x^2 + 2 x + 1")]).cards(&[("Graph", "CurveView[#]")]).cite("SymPy, interpolate"),
    Entry::run("ParabolaThrough[points: PlanePoints] -> Any", "the parabola through three points", EXACT, algebra::parabola).ask(&["(parabola|quadratic|equation of the parabola|equation of the quadratic|quadratic equation|equation of parabola) (through|that passes through|passing through|that goes through|with points) {points}"])
        .examples(&[("equation of parabola through (0,1),(1,2),(2,5)", "y == x^2 + 1"), ("ParabolaThrough[{{0, 0}, {1, 1}, {2, 2}}]", "refused straight line")]).cards(&[("Graph", "CurveView[#]")]).cite("SymPy, interpolate"),
    Entry::known("TrueQ[e: Any] -> Truth", "is it exactly True?").examples(&[("TrueQ[2 > 1]", "True")]),
    // ---------- equations ----------
    Entry::run("SolveByFactors[equation: Equation, x: CurveLetter = Automatic] -> List", "an equation solved by taking it apart into factors", EXACT, algebra::by_factors).ask(&["solve {equation} (by|using|with) (factorising|factorisation|factorizing|factoring|factorization)"])
        .examples(&[("solve x^2-7x+12=0 by factorising", "{{x -> 3}, {x -> 4}}"), ("SolveByFactors[2 x^2 == 5 x + 3]", "{{x -> -1/2}, {x -> 3}}"), ("SolveByFactors[x^2 - 6 x + 9 == 0]", "{{x -> 3}}"), ("SolveByFactors[x^2 - 2 == 0]", "refused quadratic formula"), ("SolveByFactors[x^3 == x]", "{{x -> -1}, {x -> 0}, {x -> 1}}")]).cards(&[("Graph", "CurveView[equation[[1]] - equation[[2]], x]")]).cite("SymPy, factor and solveset"),
    Entry::run("SimultaneousEquations[equations: Equations] -> List", "two or more equations at once, two linear ones with every step", EXACT, algebra::together)
        .ask(&["(solve the|solve|) (simultaneous equations|simultaneous) {equations}", "solve {equations} (simultaneously|by elimination|using elimination|by substitution)"])
        .examples(&[("simultaneous equations 2x+3y=12, x-y=1", "{x == 3, y == 2}"), ("SimultaneousEquations[{x + y == 5, x y == 6}]", "{{x -> 3, y -> 2}, {x -> 2, y -> 3}}"), ("SimultaneousEquations[{x + y == 1, x + y == 2}]", "{}")]).cite("SymPy, solve"),
    Entry::run("SolutionCount[e: Curve, x: CurveLetter = Automatic] -> Text", "how many real solutions an equation has", EXACT, algebra::nature)
        .ask(&["how many (real|) (solutions|roots) does {e} have", "number of (real|) (solutions|roots) of {e}", "nature of (the|) roots of {e}", "how many times does {e} (cross|cut|meet) (the|) (x-axis|x axis)"])
        .examples(&[("how many solutions does x^2+2x+5=0 have", "\"no real solution, but two complex ones\""), ("nature of the roots of x^2-6x+9=0", "\"one real solution, which counts twice\""), ("SolutionCount[x^3 - 3 x]", "\"3 different real solutions\""), ("SolutionCount[x^2 + 3 x + 1]", "\"two different real solutions\"")]).cite("SymPy, discriminant and solveset"),
    Entry::run("RootSumProduct[e: Curve, x: CurveLetter = Automatic] -> List", "sum and product of the roots of a quadratic equation, without solving it", EXACT, algebra::vieta)
        .ask(&["(sum and product|product and sum|sum|product) of (the|) (roots|solutions) of {e}"]).examples(&[("sum and product of the roots of 2x^2-3x+5=0", "{\"Sum of the roots\" -> 3/2, \"Product of the roots\" -> 5/2}")]).cite("Values by SymPy"),
    Entry::run("QuadraticFromRoots[p: Number, q: Number] -> Any", "an equation with two given solutions", EXACT, algebra::from_roots)
        .ask(&["(quadratic|quadratic equation|equation) (with|whose|that has|having) (roots|solutions) (are|) {p} and {q}"]).examples(&[("quadratic with roots 2 and -3", "x^2 + x - 6 == 0"), ("QuadraticFromRoots[1/2, 4]", "x^2 - 9 x/2 + 2 == 0")]).cite("Values by SymPy"),
    Entry::run("SolveValues[equations: Any, letters: Letters, domain: Any = Complexes] -> List", "the solutions without the names of the letters", EXACT, algebra::solve_values).examples(&[("SolveValues[x^2 == 4, x]", "{-2, 2}"), ("SolveValues[{x + y == 5, x - y == 1}, {x, y}]", "{{3, 2}}")]).cite("SymPy, solve"),
    Entry::run("NSolveValues[equations: Any, letters: Letters, domain: Any = Complexes] -> List", "the same as decimals", Basis::Machine, algebra::solve_numbers).examples(&[("Abs[First[NSolveValues[x^3 == 2, x, Reals]] - 2^(1/3)] < 10^-9", "True")]).cite("SymPy, nsolve"),
    Entry::run("Eliminate[equations: Any, letters: Letters] -> Any", "equations without these letters", EXACT, algebra::eliminate).examples(&[("Eliminate[{x == t + 1, y == t^2}, t]", "2 x - x^2 + y - 1 == 0")]).cite("SymPy, groebner"),
    Entry::means("Eliminated[letters: Letters, equations: Equations] -> Any", "two equations without a letter", "Eliminate[equations, letters]").ask(&["eliminate {letters} from {equations}"]).examples(&[("eliminate t from x = t + 1, y = t^2", "2 x - x^2 + y - 1 == 0")]).cite("SymPy, groebner"),
    Entry::run("AddSides[equation: Equation, what: Formula] -> Any", "the same added to both sides", EXACT, algebra::add).ask(&["add {what} to both sides of {equation}"]).examples(&[("add 3 to both sides of 2x-3=7", "2 x == 10")]).cite("Values by hand"),
    Entry::run("SubtractSides[equation: Equation, what: Formula] -> Any", "the same taken from both sides", EXACT, algebra::subtract).ask(&["(subtract|take) {what} from both sides of {equation}"]).examples(&[("subtract 5 from both sides of x+5=12", "x == 7")]).cite("Values by hand"),
    Entry::run("MultiplySides[equation: Equation, what: Formula] -> Any", "both sides times the same, with its condition", EXACT, algebra::multiply).ask(&["multiply both sides of {equation} by {what}"]).examples(&[("multiply both sides of x/4=5 by 4", "x == 20"), ("MultiplySides[x == 1, 0]", "refused destroys")]).cite("Values by hand"),
    Entry::run("DivideSides[equation: Equation, what: Formula] -> Any", "both sides divided by the same, with its condition", EXACT, algebra::divide).ask(&["divide both sides of {equation} by {what}"]).examples(&[("divide both sides of 3x=12 by 3", "x == 4"), ("DivideSides[a x == b, a]", "ConditionalExpression[x == b/a, a != 0]")]).cite("Values by hand"),
    Entry::planned("SolveAlways[equations: Any, letters: Any] -> List", "values of the other letters that make it true for all values of these"),
    Entry::planned("ApplySides[f: Any, equation: Any] -> Any", "the same function of both sides"),
    // ---------- lines, points and curves ----------
    Entry::run("LineThrough[p: PlanePoint, q: PlanePoint] -> Any", "the equation of the line through two points", EXACT, algebra::line_through).ask(&["(line|equation of the line|equation of a line|straight line|equation of the straight line) (through|between|joining|passing through|that passes through) {p} and {q}"])
        .examples(&[("LineThrough[{1, 2}, {3, 8}]", "y == 3 x - 1"), ("LineThrough[{2, 1}, {2, 5}]", "x == 2"), ("LineThrough[{1, 1}, {1, 1}]", "refused the same")]).cards(&[("Graph", "CurveNear[#, x, p]")]).cite("SymPy, Line.equation"),
    Entry::run("Slope[p: PlanePoint, q: PlanePoint] -> Number", "how steep the line through two points is", EXACT, algebra::slope).ask(&["(slope|gradient) (of the line|of|) (through|between|joining) {p} and {q}"]).examples(&[("Slope[{1, 2}, {3, 8}]", "3"), ("Slope[{2, 1}, {2, 5}]", "refused no slope")]).cite("SymPy, Line.slope"),
    Entry::means("Midpoint[p: PlanePoint, q: PlanePoint] -> List", "the point half way", "(p + q)/2").ask(&["midpoint (of|between) {p} and {q}"]).examples(&[("Midpoint[{1, 2}, {3, 8}]", "{2, 5}")]).cite("SymPy, Segment.midpoint"),
    Entry::run("LiesOnCurve[p: PlanePoint, f: Curve] -> Truth", "is a point on a line or a curve?", EXACT, algebra::lies_on)
        .ask(&["is {p} on (the|) (line|curve|graph|circle|parabola|graph of) {f}", "is {p} a point (on|of) {f}", "does {p} lie on {f}", "does {f} (go|pass) through {p}"]).examples(&[("is (1,2) on the line y=3x-1", "True"), ("does (3,4) lie on x^2+y^2=25", "True"), ("LiesOnCurve[{1, 3}, 3 x - 1]", "False")]).cards(&[("Graph", "CurveNear[f, x, p]")]).cite("Values by hand"),
    Entry::run("MissingLetter[k: Variable, p: OpenPoint, f: Curve] -> List", "the letter in a point or a curve, so that the point lies on the curve", EXACT, algebra::missing)
        .ask(&["{k} (if|when|such that|so that|given that|given) {p} (lies on|is on) {f}", "{k} (if|when|such that|given that) {f} (passes|goes) through {p}"]).examples(&[("find k if (2,k) lies on y=x^2+1", "{k == 5}"), ("MissingLetter[k, {k, 9}, x^2]", "{k == -3, k == 3}"), ("MissingLetter[k, {k, -1}, x^2]", "refused no such")]).cite("SymPy, solve"),
    Entry::run("CrossesAxes[f: Curve, axis: GraphAxis] -> List", "where a curve meets the axes", EXACT, algebra::crossings)
        .ask(&["(where|at which points|at what points) does {f} (cross|cut|meet|intersect|hit) {axis}", "points where {f} (crosses|cuts|meets|intersects) {axis}", "does {f} (cross|cut|meet|intersect|hit) {axis} (and where|)"]).examples(&[("where does y=x^2-5x+6 cross the x axis", "{\"Crossing with the x-axis\" -> CurvePoint[2, 0], \"Crossing with the x-axis\" -> CurvePoint[3, 0]}"),
            ("where does 2x+3y=12 cross the axes", "{\"Crossing with the x-axis\" -> CurvePoint[6, 0], \"Crossing with the y-axis\" -> CurvePoint[0, 4]}"), ("CrossesAxes[1/x, \"y\"]", "{\"Meets the y-axis\" -> \"nowhere\"}")]).cards(&[("Graph", "CurveView[f, x]")]).cite("SymPy, solve"),
    Entry::run("ParallelVectorsQ[a: Arrow, b: Arrow] -> Truth", "do two vectors have the same or the opposite direction?", EXACT, algebra::same_direction).ask(&["are {a} and {b} parallel", "is {a} parallel to {b}"]).examples(&[("are (1,2) and (2,4) parallel", "True"), ("ParallelVectorsQ[{1, 2, 3}, {2, 4, 7}]", "False"), ("ParallelVectorsQ[{0, 0}, {1, 2}]", "refused no direction")]).cite("SymPy, Matrix.rank"),
    Entry::run("PerpendicularVectorsQ[a: Arrow, b: Arrow] -> Truth", "do two vectors stand at a right angle?", EXACT, algebra::right_angle).ask(&["are {a} and {b} (perpendicular|orthogonal|at right angles)", "is {a} (perpendicular|orthogonal) to {b}"]).examples(&[("are (1,2) and (-2,1) perpendicular", "True"), ("PerpendicularVectorsQ[{1, 2, 3}, {3, 0, 1}]", "False")]).cite("SymPy, Matrix.dot"),
    Entry::means("VectorBetween[p: Arrow, q: Arrow] -> List", "the vector from one point to another", "q - p").valid(&["Length[p] == Length[q]"]).ask(&["(vector|displacement vector|position vector) from {p} to {q}"]).examples(&[("vector from (1,2) to (4,6)", "{3, 4}")]).cite("Values by hand"),
    Entry::means("VectorLine[p: Arrow, q: Arrow] -> Any", "a line through two points as a vector equation", "r == p + t (q - p)").valid(&["Length[p] == Length[q]", "p != q"]).taken("The letter t runs over all real numbers, with t = 0 at the first point and t = 1 at the second.").ask(&["(vector equation|parametric equation|parametric equations) (of the line|of a line|of line) (through|between) {p} and {q}"])
        .examples(&[("vector equation of the line through (1,2,3) and (4,5,6)", "r == {1 + 3 t, 2 + 3 t, 3 + 3 t}")]).cite("Values by hand"),
    Entry::run("MovedCurve[f: Curve, by: Shift, x: CurveLetter = Automatic] -> Any", "a curve shifted by a vector", EXACT, curves::moved).ask(&["(translate|shift|move) {f} (by|) (vector|) {by}", "{f} (translated|shifted|moved) by (vector|) {by}"]).examples(&[("translate y=x^2 by (2,3)", "y == (x - 2)^2 + 3")]).cards(&[("Graph", "CurveNear[{f, #}, x, by]")]).cite("Values by SymPy"),
    Entry::run("MirroredCurve[f: Curve, axis: GraphAxis, x: CurveLetter = Automatic] -> Any", "a curve mirrored in an axis", EXACT, curves::mirrored).ask(&["(reflect|mirror) {f} in {axis}", "(reflection of|) {f} (reflected in|in) {axis}"]).examples(&[("reflect y=x^2-4x in the y-axis", "y == x^2 + 4 x"), ("MirroredCurve[x^2 - 4 x, \"x\"]", "y == 4 x - x^2")]).cards(&[("Graph", "CurveView[{f, #}, x]")]).cite("Values by SymPy"),
    Entry::run("StretchedCurve[f: Curve, k: RealValue, axis: GraphAxis, x: CurveLetter = Automatic] -> Any", "a curve stretched by a factor in the direction of an axis", EXACT, curves::stretched).ask(&["(stretch|) {f} (stretched|) by (scale factor|factor|a factor of|) {k} (parallel to|in the direction of|along) {axis}"]).examples(&[("stretch y=x^2+1 by scale factor 3 parallel to the y-axis", "y == 3 x^2 + 3"), ("StretchedCurve[x^2, 2, \"x\"]", "y == x^2/4")]).cards(&[("Graph", "CurveView[{f, #}, x]")]).cite("Values by SymPy"),
    Entry::means("CircleOnDiameter[p: PlanePoint, q: PlanePoint] -> Any", "the circle whose diameter ends at two points", "(x - (p[[1]] + q[[1]])/2)^2 + (y - (p[[2]] + q[[2]])/2)^2 == ((p[[1]] - q[[1]])^2 + (p[[2]] - q[[2]])^2)/4").valid(&["p != q"]).ask(&["(circle|equation of the circle|equation of a circle) (with|whose|on) diameter (from|between|ends at|) {p} (and|to) {q}"]).examples(&[("equation of the circle with diameter (1,2) and (5,6)", "(x - 3)^2 + (y - 4)^2 == 8")]).cards(&[("Graph", "CurveView[#]")]).cite("SymPy, Circle.equation"),
    Entry::run("TableOfValues[f: Curve, from: RealValue, to: RealValue, step: RealValue = 1, x: CurveLetter = Automatic] -> List", "a table of x and y for drawing a graph", EXACT, curves::table)
        .ask(&["table of values (for|of) {f} (from|between|for) {from} (to|and) {to}", "table of values (for|of) {f} (from|between|for) {from} (to|and) {to} (in steps of|step|with step) {step}"])
        .examples(&[("table of values for y=x^2 from -3 to 3", "{\"x\" -> {-3, -2, -1, 0, 1, 2, 3}, \"y\" -> {9, 4, 1, 0, 1, 4, 9}}"), ("TableOfValues[1/x, 0, 1, 1/2]", "{\"x\" -> {0, 1/2, 1}, \"y\" -> {\"none\", 2, 1}}")]).cards(&[("Graph", "CurveView[f, x, from, to]")]).cite("Values by SymPy"),
    Entry::run("CurveView[f: ShownCurves, x: CurveLetter = Automatic, from: WindowEnd = Automatic, to: WindowEnd = Automatic] -> Any", "the picture of one or more curves", EXACT, curves::view).examples(&[("Head[CurveView[x^2, x, 0, 1]]", "Hold"), ("CurveView[y == x^2, x, 0, 1]", "Hold[Plot[x^2, {x, 0, 1}]]"), ("CurveView[{x^2, y == x}]", "Hold[Plot[{x^2, x}, {x, -6, 6}]]")]).cite("A picture, not a value"),
    Entry::run("CurveNear[curves: ShownCurves, x: CurveLetter, at: CurvePlace] -> Any", "the picture of curves around a place", EXACT, curves::near).examples(&[("CurveNear[{x^2, y == x}, x, 2]", "Hold[Plot[{x^2, x}, {x, -1, 5}]]"), ("CurveNear[{x^2 + y^2 == 4, x == 2}, x, {2, 0}]", "Hold[ContourPlot[{x^2 + y^2 == 4, x == 2}, {x, -4, 4}, {y, -4, 4}]]")]).cite("A picture, not a value"),
    // ---------- what a function is like ----------
    Entry::run("FunctionRange[f: Curve, x: CurveLetter = Automatic, y: Variable = y] -> Any", "the values that a function takes", EXACT, curves::range).ask(&["range of {f}", "(image|set of values) of {f}"])
        .examples(&[("range of sqrt(4-x^2)", "0 <= y <= 2"), ("range of e^x + 1", "y > 1"), ("range of 3 sin x - 1", "-4 <= y <= 2"), ("range of (x+1)/(x-2)", "y != 1"), ("range of x^2 - 4x + 7", "y >= 3"), ("FunctionRange[Sin[x] + Cos[x], x, y]", "-Sqrt[2] <= y <= Sqrt[2]"), ("FunctionRange[Log[x^2 + 1], x, y]", "y >= 0"), ("FunctionRange[x Sin[x], x, y]", "refused could not be found")])
        .cards(&[("Graph", "CurveView[f, x]")]).cite("SymPy, function_range"),
    Entry::run("FunctionRange[f: LimitedCurve, x: CurveLetter = Automatic, y: Variable = y] -> Any", "the values that a function takes on a part of the axis", EXACT, curves::range).ask(&["range of {f}"])
        .examples(&[("range of x^2 for -1<x<3", "0 <= y < 9"), ("range of x^2 from -1 to 3", "0 <= y <= 9"), ("FunctionRange[{1/x, x > 2}]", "0 < y < 1/2")]).cite("SymPy, function_range"),
    Entry::run("DomainAndRange[f: Curve, x: CurveLetter = Automatic] -> List", "what may be put in, and what comes out", EXACT, curves::both).ask(&["(domain and range|range and domain) of {f}"]).examples(&[("domain and range of sqrt(x-3)", "{\"Domain\" -> x >= 3, \"Range\" -> y >= 0}"), ("DomainAndRange[x^2]", "{\"Domain\" -> Element[x, Reals], \"Range\" -> y >= 0}")]).cards(&[("Graph", "CurveView[f, x]")]).cite("SymPy, continuous_domain and function_range"),
    Entry::run("FunctionParity[f: Curve, x: CurveLetter = Automatic] -> Text", "is a function even, odd or neither?", EXACT, curves::parity).ask(&["is {f} (even or odd|odd or even|an even function|an odd function|an even or odd function|even odd or neither)", "even or odd (function|) {f}"]).examples(&[("even or odd function x^3", "\"odd\""), ("FunctionParity[x^2 + Cos[x]]", "\"even\""), ("FunctionParity[x^2 + x]", "\"neither\"")]).cards(&[("Graph", "CurveView[f, x]")]).cite("Values by SymPy"),
    Entry::run("FunctionPeriod[f: Curve, x: CurveLetter = Automatic] -> Number", "after which distance a function repeats", EXACT, curves::period).ask(&["period of {f}"]).examples(&[("period of sin(2x)", "Pi"), ("FunctionPeriod[Sin[x]^2, x]", "Pi"), ("FunctionPeriod[Sin[2 x] + Cos[3 x], x]", "2 Pi"), ("FunctionPeriod[Tan[3 x], x]", "Pi/3"), ("FunctionPeriod[Sin[x/2] + Sin[x/3], x]", "12 Pi"), ("period of x^2", "refused could not be found")]).cards(&[("Graph", "CurveView[f, x]")]).cite("SymPy, periodicity"),
    Entry::run("FunctionInjective[f: Curve, x: CurveLetter = Automatic] -> Truth", "does it take each value at most once?", EXACT, curves::injective).ask(&["is {f} (one-to-one|one to one|injective|a one-to-one function|invertible)", "(is|does) {f} (have an inverse|has an inverse)"]).examples(&[("is x^3 one-to-one", "True"), ("is x^2 injective", "False"), ("FunctionInjective[E^(2 x) + 1]", "True"), ("FunctionInjective[Sin[x]]", "False"), ("FunctionInjective[(x + 1)/(x - 2)]", "True")]).cards(&[("Graph", "CurveView[f, x]")]).cite("Values by SymPy, solveset"),
    Entry::run("FunctionSurjective[f: Curve, x: CurveLetter = Automatic] -> Truth", "does it take every real value?", EXACT, curves::surjective).ask(&["is {f} (onto|surjective)"]).examples(&[("is x^3 surjective", "True"), ("is x^2 onto", "False"), ("FunctionSurjective[Log[x]]", "True"), ("FunctionSurjective[1/x]", "False")]).cards(&[("Graph", "CurveView[f, x]")]).cite("SymPy, function_range"),
    Entry::means("FunctionBijective[f: Curve, x: CurveLetter = Automatic] -> Truth", "does it take every real value exactly once?", "FunctionInjective[f, x] && FunctionSurjective[f, x]").ask(&["is {f} (bijective|a bijection)"]).examples(&[("is x^3 bijective", "True"), ("is 1/x bijective", "False"), ("FunctionBijective[E^x]", "False")]).cite("SymPy, function_range"),
    Entry::planned("FunctionMonotonicity[f: Formula, x: Variable] -> Any", "does it only rise, or only fall?").ask(&["is {f} (monotonic|increasing|decreasing)"]),
    Entry::planned("FunctionConvexity[f: Formula, x: Variable] -> Any", "does it bend only one way?").ask(&["is {f} (convex|concave)"]),
    Entry::planned("FunctionContinuous[f: Formula, x: Variable] -> Truth", "is it continuous wherever it is defined?").ask(&["is {f} continuous"]),
    Entry::planned("FunctionDiscontinuities[f: Formula, x: Variable] -> Any", "where it may jump").ask(&["(discontinuities|jumps) of {f}"]),
    Entry::planned("FunctionSingularities[f: Formula, x: Variable] -> Any", "where it may have no value or no derivative").ask(&["singularities of {f}"]),
    Entry::planned("FunctionPoles[f: Formula, x: Variable] -> List", "where it goes to infinity like a power, and which").ask(&["poles of {f}"]),
    Entry::planned("InverseFunction[f: Any] -> Any", "the function that undoes another").ask(&["inverse (function|) of {f}"]),
    Entry::run("InflectionPoints[f: Curve, x: CurveLetter = Automatic] -> List", "where the way it bends changes", EXACT, curves::inflection).ask(&["(inflection points|inflection point|points of inflection|point of inflection) of {f}"]).examples(&[("inflection points of x^3-3x", "{CurvePoint[0, 0]}"), ("InflectionPoints[x^4, x]", "{}"), ("InflectionPoints[x Abs[x]]", "{CurvePoint[0, 0]}"), ("InflectionPoints[Abs[x^2 - 4]]", "{}"), ("InflectionPoints[x^4 - 6 x^2, x]", "{CurvePoint[-1, -5], CurvePoint[1, -5]}")]).cards(&[("Graph", "CurveView[f, x]")]).cite("SymPy, solveset and diff"),
    Entry::run("StationaryPoints[f: Curve, x: CurveLetter = Automatic] -> List", "where the slope is 0, and what is there; corners where the curve turns too", EXACT, curves::stationary).ask(&["(stationary points|stationary point|critical points|critical point|extrema|local extrema|turning points|turning point|maxima and minima|maximum and minimum points) of {f}", "{f} [(find|has)] [the coordinates of] (stationary points|stationary point|critical points|turning points|turning point|maxima and minima)", "where is (maximum|minimum|turning point|highest point|lowest point|vertex) of {f}", "(at which points|at what points|where) is gradient of {f} (zero|0|equal to zero|equal to 0)"])
        .examples(&[("stationary points of y=x^3-6x^2+9x+1", "{\"Local maximum\" -> CurvePoint[1, 5], \"Local minimum\" -> CurvePoint[3, 1]}"), ("turning point of x^2-6x+5", "{\"Local minimum\" -> CurvePoint[3, -4]}"), ("StationaryPoints[x^3, x]", "{\"Level point where the curve goes on in the same direction\" -> CurvePoint[0, 0]}"), ("StationaryPoints[x E^-x, x]", "{\"Local maximum\" -> CurvePoint[1, 1/E]}"), ("turning point of |x-2|+1", "{\"Local minimum\" -> CurvePoint[2, 1]}"), ("StationaryPoints[Abs[x^2 - 4]]", "{\"Local minimum\" -> CurvePoint[-2, 0], \"Local maximum\" -> CurvePoint[0, 4], \"Local minimum\" -> CurvePoint[2, 0]}"), ("StationaryPoints[(3 x + 3)/(2 x + 2)]", "refused level line")])
        .cards(&[("Graph", "CurveView[f, x]")]).cite("SymPy, solveset and diff"),
    Entry::run("TangentAt[f: Curve, at: CurvePlace, x: CurveLetter = Automatic] -> Any", "the line that touches a curve at a place", EXACT, curves::tangent)
        .ask(&["(tangent|tangent line|equation of the tangent|equation of the tangent line|equation of tangent) (to|of|for) {f} (at|where|when) {at}", "(tangent|equation of the tangent) (at|where|when) {at} (to|of|for) {f}"])
        .examples(&[("tangent to x^3 at 2", "y == 12 x - 16"), ("equation of the tangent to y=x^2 at (3,9)", "y == 6 x - 9"), ("tangent to the circle x^2+y^2=25 at (3,4)", "y == 25/4 - 3 x/4"), ("TangentAt[x^2 + y^2 == 25, {5, 0}]", "x == 5"), ("TangentAt[Abs[x], 0]", "refused no slope"), ("TangentAt[x^2, {3, 8}]", "refused not on the curve")])
        .cards(&[("Graph", "CurveNear[{f, #}, x, at]")]).cite("SymPy, diff and idiff"),
    Entry::run("NormalAt[f: Curve, at: CurvePlace, x: CurveLetter = Automatic] -> Any", "the line at a right angle to the tangent", EXACT, curves::normal)
        .ask(&["(normal|normal line|equation of the normal|equation of the normal line|equation of normal) (to|of|for) {f} (at|where|when) {at}", "(normal|equation of the normal) (at|where|when) {at} (to|of|for) {f}"])
        .examples(&[("equation of the normal to y=x^3 at x=1", "y == 4/3 - x/3"), ("NormalAt[x^2, 0]", "x == 0"), ("NormalAt[x^2 + y^2 == 25, {3, 4}]", "y == 4 x/3")]).cards(&[("Graph", "CurveNear[{f, #}, x, at]")]).cite("SymPy, diff"),
    Entry::known("TangentLine[f: Formula, x: Variable, at: Number] -> Formula", "the line that touches a curve at a point").examples(&[("TangentLine[x^2, x, 3]", "y == 6 x - 9")]),
    Entry::means("NormalLine[f: Formula, x: Variable, at: Number] -> Any", "the line at a right angle to the tangent", "NormalAt[f, at, x]").examples(&[("NormalLine[x^2, x, 1]", "y == 3/2 - x/2")]).cite("SymPy, diff"),
    Entry::run("SlopeAt[f: Curve, at: CurvePlace, x: CurveLetter = Automatic] -> Number", "how steep a curve is at a place", EXACT, curves::gradient)
        .ask(&["(gradient|slope|steepness|rate of change|instantaneous rate of change|gradient of the tangent|slope of the tangent) (of|to) {f} (at|where|when) {at}"])
        .examples(&[("gradient of x^2 at x=3", "6"), ("gradient of the curve y=x^3 at (2,8)", "12"), ("rate of change of x^2 at 3", "6"), ("SlopeAt[x^2 + x y + y^2 == 7, {1, 2}]", "-4/5"), ("SlopeAt[x^(1/3), 0]", "refused no slope")]).cards(&[("Graph", "CurveNear[{f, TangentAt[f, at, x]}, x, at]")]).cite("SymPy, diff and idiff"),
    Entry::run("DirectionAt[f: Curve, at: CurvePlace, x: CurveLetter = Automatic] -> Text", "does a curve rise or fall at a place?", EXACT, curves::rising)
        .ask(&["is {f} (increasing|decreasing|rising|falling|increasing or decreasing) (at|when|where) {at}"]).examples(&[("is x^3-3x+2 increasing at x=2", "\"increasing\""), ("DirectionAt[x^2, -1]", "\"decreasing\""), ("DirectionAt[x^2, 0]", "\"neither: the slope is 0 there\"")]).cards(&[("Graph", "CurveNear[f, x, at]")]).cite("SymPy, diff"),
    Entry::run("AverageValue[f: Curve, from: RealValue, to: RealValue, x: CurveLetter = Automatic] -> Number", "the mean of a function between two places", EXACT, curves::mean).ask(&["(average value|mean value) of {f} (from|between|over) {from} (to|and) {to}"]).examples(&[("average value of x^2 from 0 to 3", "3"), ("AverageValue[Sin[x], 0, Pi]", "2/Pi")]).cards(&[("Graph", "CurveView[f, x, from, to]")]).cite("SymPy, integrate"),
    Entry::means("AverageValue[f: Formula, x: Variable, from: Number, to: Number] -> Number", "the same, with the variable in the second place", "AverageValue[f, from, to, x]").examples(&[("AverageValue[x^2, x, 0, 3]", "3")]).cite("SymPy, integrate"),
    Entry::run("FirstPrinciples[f: Curve, x: CurveLetter = Automatic] -> Formula", "the derivative from its definition as a limit", EXACT, curves::principles)
        .ask(&["(differentiate|derivative of|gradient of|) {f} (from|by|using) first principles", "(first principles derivative|derivative from first principles|differentiation from first principles) (of|for|) {f}"])
        .examples(&[("differentiate 3x^2 from first principles", "6 x"), ("derivative of x^3 from first principles", "3 x^2"), ("FirstPrinciples[1/x]", "-1/x^2")]).cite("SymPy, limit"),
    Entry::run("DerivativeByRule[f: Curve, rule: DerivativeRule, x: CurveLetter = Automatic] -> Formula", "the derivative with the parts that a rule needs", EXACT, curves::by_rule)
        .ask(&["(differentiate|derivative of|) {f} (using|by|with|use) {rule}"]).examples(&[("differentiate (3x+1)^5 using the chain rule", "15 (3 x + 1)^4"), ("DerivativeByRule[x^2, \"product rule\"]", "refused not a product")]).cite("SymPy, diff"),
    Entry::means("ChainRuleOf[f: Curve] -> Formula", "the derivative of a function of a function", "DerivativeByRule[f, \"chain rule\"]").ask(&["chain rule (for|of|on|with|) {f}", "(differentiate|derivative of) {f} chain rule", "(use|using|with|by) chain rule (to|) (differentiate|derivative of|find derivative of) {f}"]).examples(&[("chain rule (3x+1)^5", "15 (3 x + 1)^4"), ("chain rule sin(x^2)", "2 x Cos[x^2]")]).cite("SymPy, diff"),
    Entry::means("ProductRuleOf[f: Curve] -> Formula", "the derivative of a product", "DerivativeByRule[f, \"product rule\"]").ask(&["product rule (for|of|on|with|) {f}", "(differentiate|derivative of) {f} product rule", "(use|using|with|by) product rule (to|) (differentiate|derivative of|find derivative of) {f}"]).examples(&[("product rule x^2 sin x", "x (2 Sin[x] + x Cos[x])")]).cite("SymPy, diff"),
    Entry::means("QuotientRuleOf[f: Curve] -> Formula", "the derivative of a quotient", "DerivativeByRule[f, \"quotient rule\"]").ask(&["quotient rule (for|of|on|with|) {f}", "(differentiate|derivative of) {f} quotient rule", "(use|using|with|by) quotient rule (to|) (differentiate|derivative of|find derivative of) {f}"]).examples(&[("quotient rule x/(x+1)", "1/(x + 1)^2")]).cite("SymPy, diff"),
    Entry::planned("Dt[f: Formula] -> Any", "the derivative where every letter may change"),
    Entry::run("ImplicitD[equation: ImplicitCurve, y: Variable = y, x: Variable = x] -> Any", "the slope of a curve that is given by an equation", EXACT, algebra::implicit).ask(&["implicit derivative of {equation}", "dy/dx (if|when|for|given|where|from) {equation}", "(implicitly differentiate|implicit differentiation of|implicit differentiation) {equation}", "differentiate {equation} implicitly"])
        .examples(&[("find dy/dx if x^2+xy+y^2=7", "ConditionalExpression[-(2 x + y)/(x + 2 y), x + 2 y != 0]"), ("implicit derivative of x^2+y^2=25", "ConditionalExpression[-x/y, 2 y != 0]")]).cards(&[("Graph", "CurveView[equation]")]).cite("SymPy, idiff"),
    Entry::run("ParametricSlope[curve: PlanePath] -> Any", "dy/dx where x and y are given by a third letter", EXACT, algebra::parametric).ask(&["dy/dx (if|when|for|given|where|from) {curve}", "(parametric|parametric equations|if|when|given|) {curve} (find|then|what is|) dy/dx"]).examples(&[("find dy/dx when x=t^2, y=t^3", "ConditionalExpression[3 t/2, 2 t != 0]")]).cite("SymPy, diff"),
    Entry::run("DifferenceQuotient[f: Curve, x: CurveLetter = Automatic, h: Variable = h] -> Formula", "the slope of a secant: (f(x + h) - f(x))/h", EXACT, curves::quotient).ask(&["difference quotient (of|for) {f}"]).examples(&[("difference quotient of x^2", "ConditionalExpression[2 x + h, h != 0]"), ("DifferenceQuotient[x^3, x, h]", "ConditionalExpression[3 x^2 + 3 x h + h^2, h != 0]")]).cite("Values by SymPy"),
    // ---------- limits, sums ----------
    Entry::known("NSum[f: Held, range: Held] -> Any", "a sum as a decimal").examples(&[("Abs[NSum[1/k^2, {k, 1, Infinity}] - Pi^2/6] < 10^-6", "True")]),
    Entry::planned("DiscreteLimit[f: Formula, to: Any] -> Any", "the limit of a sequence"),
    Entry::planned("SeriesData[x: Any, at: Any, coefficients: List, first: Integer, last: Integer, steps: Integer] -> Any", "a series with the order of what is left out"),
    Entry::planned("InverseSeries[s: Any] -> Any", "the series of the function that undoes another"),
    Entry::means("TaylorPolynomial[f: Formula, x: Variable, at: Number, n: Integer] -> Formula", "the polynomial that fits best near a point", "Normal[Series[f, {x, at, n}]]").valid(&["n >= 0", "n <= 200"]).ask(&["taylor polynomial of {f} of (degree|order) {n} (at|around) {at}"]).examples(&[("TaylorPolynomial[Sin[x], x, 0, 5]", "x - x^3/6 + x^5/120"), ("TaylorPolynomial[Log[x], x, 1, 2]", "x - 1 - (x - 1)^2/2")]).cite("DLMF 4.19.1; SymPy, series"),
    Entry::run("Residue[f: Formula, at: PolePlace] -> Any", "the coefficient of 1/(z - a) in the series at a pole", EXACT, curves::residue).ask(&["residue of {f} at {at}"]).examples(&[("residue of 1/(z^2+1) at i", "-I/2"), ("Residue[E^z/z^3, {z, 0}]", "1/2"), ("Residue[z^2, {z, 1}]", "0"), ("Residue[(z^2 + 1)/((z - 1)^2 (z + 2)), {z, 1}]", "4/9"), ("Residue[Sqrt[z], {z, 0}]", "refused branch")]).cite("Values by SymPy, residue"),
    Entry::planned("PadeApproximant[f: Formula, at: List] -> Formula", "a quotient of polynomials that fits best near a point"),
    Entry::planned("Asymptotic[f: Formula, to: Any = Infinity] -> Formula", "what a function comes down to near a point or far out").ask(&["asymptotic behaviour of {f}"]),
    Entry::run("RecurrenceTable[equations: Any, a: Any, range: Any] -> List", "the terms that a rule and a beginning give", EXACT, numbers::recurrence_table).examples(&[("RecurrenceTable[{a[n + 1] == 2 a[n] + 1, a[1] == 3}, a, {n, 1, 5}]", "{3, 7, 15, 31, 63}"), ("RecurrenceTable[{f[n] == f[n - 1] + f[n - 2], f[1] == 1, f[2] == 1}, f, {n, 3, 8}]", "{2, 3, 5, 8, 13, 21}"), ("RecurrenceTable[{a[n + 1] == n a[n], a[1] == 1}, a, {n, 5}]", "{1, 1, 2, 6, 24}"), ("RecurrenceTable[{a[n + 2] == a[n], a[1] == 1}, a, {n, 1, 5}]", "refused beginning")]).cite("OEIS A000225, A000045, A000142"),
    Entry::planned("DiscreteConvolve[f: Formula, g: Formula, n: Variable, m: Variable] -> Any", "the sum of f(k) g(m - k) over all k"),
    Entry::run("Wronskian[functions: List, x: Variable = x] -> Formula", "the determinant that shows whether functions are independent", EXACT, algebra::wronskian).ask(&["wronskian of {functions}"]).examples(&[("Wronskian[{Sin[x], Cos[x]}, x]", "-1"), ("Wronskian[{E^x, E^(2 x)}, x]", "E^(3 x)")]).cite("SymPy, wronskian"),
    // ---------- complex numbers ----------
    Entry::run("ModulusArgument[z: ComplexNumber] -> List", "length and angle of a complex number", EXACT, algebra::polar).ask(&["(modulus and argument|argument and modulus|mod and arg|modulus argument form|modulus|argument) of {z}", "{z} in (modulus-argument form|modulus argument form)"]).taken("The argument lies between -Pi, left out, and Pi.")
        .examples(&[("modulus and argument of 1+i", "{\"Modulus\" -> Sqrt[2], \"Argument\" -> Pi/4, \"Argument in degrees\" -> 45}"), ("ModulusArgument[-1 - I Sqrt[3]]", "{\"Modulus\" -> 2, \"Argument\" -> -2 Pi/3, \"Argument in degrees\" -> -120}"), ("argument of -1", "{\"Modulus\" -> 1, \"Argument\" -> Pi, \"Argument in degrees\" -> 180}"), ("ModulusArgument[-5]", "{\"Modulus\" -> 5, \"Argument\" -> Pi, \"Argument in degrees\" -> 180}"), ("ModulusArgument[0]", "{\"Modulus\" -> 0, \"Argument\" -> \"none, for the number 0\"}")]).cite("SymPy, arg"),
    // ---------- integrals and what they measure ----------
    Entry::run("AreaUnder[f: Curve, from: RealValue, to: RealValue, x: CurveLetter = Automatic] -> Number", "the area between a curve and the x-axis; what lies below counts as well", EXACT, curves::under)
        .ask(&["area under {f} (from|between) {from} (to|and) {to}", "(area|total area) (between|bounded by|enclosed by) {f} and (the|) (x-axis|x axis) (from|between) {from} (to|and) {to}"])
        .examples(&[("area under x^2 from 0 to 3", "9"), ("AreaUnder[x^3, -1, 1]", "1/2"), ("AreaUnder[Sin[x], 0, 2 Pi]", "4")]).cards(&[("Graph", "CurveView[f, x, from, to]")]).cite("SymPy, integrate"),
    Entry::run("AreaAboveAxis[f: Curve, x: CurveLetter = Automatic] -> Number", "the area that a curve encloses above the x-axis", EXACT, curves::above).ask(&["area (under|below) {f} above (the|) (x-axis|x axis)", "area above (the|) (x-axis|x axis) (and|) (under|below) {f}"]).examples(&[("area under the curve y=4-x^2 above the x axis", "32/3"), ("AreaAboveAxis[x^3 - x]", "1/4"), ("AreaAboveAxis[x^2 + 1]", "refused do not enclose")]).cards(&[("Graph", "CurveView[f, x]")]).cite("SymPy, integrate"),
    Entry::run("AreaBetween[f: Curve, g: Curve, x: CurveLetter = Automatic] -> Number", "the area that two curves enclose", EXACT, curves::between).ask(&["area (between|enclosed by|bounded by|enclosed between) {f} and {g}"]).examples(&[("area between x^2 and x", "1/6"), ("AreaBetween[x^3, x]", "1/2"), ("AreaBetween[x^2, 2 x, x]", "4/3"), ("AreaBetween[x, x + 1]", "refused do not enclose")]).cards(&[("Graph", "CurveView[{f, g}, x]")]).cite("SymPy, integrate"),
    Entry::run("AreaBetween[f: Curve, g: Curve, from: RealValue, to: RealValue, x: CurveLetter = Automatic] -> Number", "the area between two curves from one place to another", EXACT, curves::between_ends).ask(&["area between {f} and {g} from {from} to {to}"]).examples(&[("area between y=sin x and y=cos x from 0 to pi/4", "Sqrt[2] - 1"), ("AreaBetween[Sin[x], Cos[x], 0, Pi/2]", "2 Sqrt[2] - 2")]).cards(&[("Graph", "CurveView[{f, g}, x, from, to]")]).cite("SymPy, integrate"),
    Entry::means("AreaToAxis[f: Curve] -> Number", "the whole area that a curve encloses with the x-axis", "AreaBetween[f, 0]").ask(&["area (between|enclosed by|bounded by) {f} and (the|) (x-axis|x axis)"]).examples(&[("area between the curve y=x^2-4 and the x axis", "32/3")]).cards(&[("Graph", "CurveView[f]")]).cite("SymPy, integrate"),
    Entry::run("ArcLength[f: Curve, from: RealValue, to: RealValue, x: CurveLetter = Automatic] -> Number", "the length of a curve", EXACT, curves::length).ask(&["(arc length|length of the curve|length) (of|) {f} (from|between) {from} (to|and) {to}"]).examples(&[("arc length of y = 2x^(3/2)/3 from 0 to 3", "14/3"), ("ArcLength[3 x/4, 0, 4]", "5")]).cards(&[("Graph", "CurveView[f, x, from, to]")]).cite("SymPy, integrate"),
    Entry::means("ArcLength[f: Formula, x: Variable, from: Number, to: Number] -> Number", "the same, with the variable in the second place", "ArcLength[f, from, to, x]").examples(&[("ArcLength[3 x/4, x, 0, 4]", "5")]).cite("SymPy, integrate"),
    Entry::run("VolumeOfRevolution[f: Curve, from: RealValue, to: RealValue, x: CurveLetter = Automatic] -> Number", "the volume of a curve that turns around the x-axis", EXACT, curves::volume).ask(&["volume of revolution of {f} (from|between) {from} (to|and) {to}", "volume (generated|formed|) (when|if|by) {f} (is|) (rotated|revolved|turned) (about|around) (the|) (x-axis|x axis) (from|between) {from} (to|and) {to}", "(rotate|revolve|turn) {f} (about|around) (x-axis|x axis) (from|between) {from} (to|and) {to} (volume|find the volume)"]).examples(&[("volume of revolution of sqrt(x) from 0 to 4", "8 Pi"), ("volume when y=x^2 is rotated about the x-axis from 0 to 2", "32 Pi/5")]).cards(&[("Graph", "CurveView[f, x, from, to]")]).cite("SymPy, integrate"),
    Entry::means("VolumeOfRevolution[f: Formula, x: Variable, from: Number, to: Number] -> Number", "the same, with the variable in the second place", "VolumeOfRevolution[f, from, to, x]").examples(&[("VolumeOfRevolution[Sqrt[x], x, 0, 4]", "8 Pi")]).cite("SymPy, integrate"),
    Entry::run("VelocityOf[s: MotionLaw] -> Any", "the velocity of a motion s(t)", EXACT, curves::velocity).ask(&["velocity (if|when|for|given|from|of) {s}", "(if|when|given|a particle has|a particle moves with|) {s} (find|then|what is|) velocity"]).examples(&[("velocity if s=t^3-2t", "v == 3 t^2 - 2"), ("VelocityOf[a == 3]", "refused integral")]).cite("SymPy, diff"),
    Entry::run("AccelerationOf[s: MotionLaw] -> Any", "the acceleration of a motion s(t) or v(t)", EXACT, curves::acceleration).ask(&["acceleration (if|when|for|given|from|of) {s}", "(if|when|given|a particle has|a particle moves with|) {s} (find|then|what is|) acceleration"]).examples(&[("acceleration if s=t^3-2t", "a == 6 t"), ("acceleration if v=3t^2", "a == 6 t")]).cite("SymPy, diff"),
    Entry::run("DisplacementOf[v: MotionLaw, from: CurvePlace, to: CurvePlace] -> Number", "how far from the start a motion v(t) ends", EXACT, curves::displacement).ask(&["displacement (if|when|for|given|from|of) {v} from {from} to {to}", "(if|when|given|) {v} (find|then|what is|) displacement (from|between) {from} (to|and) {to}"]).examples(&[("displacement if v=3t^2 from t=0 to t=2", "8"), ("DisplacementOf[v == t - 1, 0, 2]", "0")]).cite("SymPy, integrate"),
    Entry::planned("Area[region: Any] -> Any", "the area of a region"),
    Entry::planned("Volume[region: Any] -> Any", "the volume of a region"),
    Entry::planned("ContourIntegrate[f: Held, path: Any] -> Any", "an integral along a path in the complex plane"),
    Entry::planned("NContourIntegrate[f: Held, path: Any] -> Number", "the same as a decimal"),
    Entry::planned("LineIntegrate[f: Held, path: Any] -> Any", "an integral along a curve"),
    Entry::planned("SurfaceIntegrate[f: Held, surface: Any] -> Any", "an integral over a surface"),
    Entry::planned("IntegrateChangeVariables[integral: Held, u: Any, rule: Any] -> Any", "an integral with another letter"),
    Entry::planned("BisectionSteps[f: Formula, x: Variable, from: Number, to: Number] -> Any", "a zero, found by halving, with every step").ask(&["bisection (method|) (for|of) {f} (on|from) {from} to {to}"]),
    Entry::planned("NewtonSteps[f: Formula, x: Variable, start: Number] -> Any", "a zero, found with tangents, with every step").ask(&["newton's method (for|on) {f} (starting at|from) {start}"]),
    Entry::planned("TrapezoidSteps[f: Formula, x: Variable, from: Number, to: Number, parts: Integer] -> Any", "an integral from trapezoids, with every step").ask(&["(trapezoidal rule|trapezoid rule) (for|on) {f} from {from} to {to} with {parts} (parts|steps|intervals)"]),
    Entry::planned("SimpsonSteps[f: Formula, x: Variable, from: Number, to: Number, parts: Integer] -> Any", "an integral from parabolas, with every step").ask(&["(simpson's rule|simpson rule) (for|on) {f} from {from} to {to} with {parts} (parts|steps|intervals)"]),
    Entry::run("EulerSteps[slope: SlopeRule, start: StartValue, step: RealValue, n: CountOfTerms] -> List", "a solution of y' = f(x, y) followed in small steps along its slope", Basis::Machine, numbers::euler)
        .ask(&["(euler method|euler's method|eulers method) [for] {slope} & [(with|where)] {start} & [with] [step] [size] h = {step} & [and] {n} steps", "(euler method|euler's method|eulers method) [for] {slope} & [(with|where)] {start} & [with] step [size] [of] {step} & [and] {n} steps"])
        .examples(&[("euler's method for y' = x + y, y(0) = 1, step 0.1, 5 steps", "{\"y at x = 0.5\" -> 1.72102, \"Steps\" -> {CurvePoint[0., 1.], CurvePoint[0.1, 1.1], CurvePoint[0.2, 1.22], CurvePoint[0.3, 1.362], CurvePoint[0.4, 1.5282], CurvePoint[0.5, 1.72102]}}"), ("EulerSteps[1/x, {0, 1}, 1/2, 3]", "refused no value")]).cite("Values by Python with fractions"),
    // ---------- sets of numbers, and options ----------
    Entry::planned("PositiveReals -> Any", "the real numbers above 0"),
    Entry::planned("PositiveIntegers -> Any", "1, 2, 3 and so on"),
    Entry::planned("NonNegativeIntegers -> Any", "0, 1, 2, 3 and so on"),
    Entry::planned("Trig -> Truth", "option: may identities of sine and cosine be used?"),
    Entry::planned("TransformationFunctions -> Any", "option: which changes of form are tried"),
    Entry::planned("GenerateConditions -> Truth", "option: are conditions given with the answer?"),
    Entry::planned("PrincipalValue -> Truth", "option: are poles inside an integral allowed, in the sense of Cauchy?"),
    // ---------- the lines of a working ----------
    Entry::rule("Differentiate", "the derivative", "f_", "D[f, x]"),
    Entry::rule("DifferentiateTwice", "the second derivative", "f_", "D[f, {x, 2}]"),
    Entry::rule("DifferentiateByX", "the derivative by x, with y held still", "f_", "D[f, x]"),
    Entry::rule("DifferentiateByY", "the derivative by y, with x held still", "f_", "D[f, y]"),
    Entry::rule("DifferentiateXByT", "the derivative of x by the third letter", "x_", "D[x, t]"),
    Entry::rule("DifferentiateYByT", "the derivative of y by the third letter", "y_", "D[y, t]"),
    Entry::rule("DifferentiateByTime", "the derivative by the time", "s_", "D[s, t]"),
    Entry::rule("OneByTheOther", "dy/dx is one derivative divided by the other", "a_/b_", "a/b"),
    Entry::rule("SlopeThere", "the slope at this place", "f_", "f"),
    Entry::rule("SlopeOfCurve", "the slope is minus one derivative divided by the other", "-a_/b_", "-a/b"),
    Entry::rule("SlopeOfLine", "slope: up divided by along", "(d_ - b_)/(c_ - a_)", "(d - b)/(c - a)"),
    Entry::rule("LineFromSlope", "the line with this slope through the point", "y - b_ == m_ (x - a_)", "y == m x - m a + b"),
    Entry::rule("RightAngle", "the slope at a right angle is -1 divided by it", "m_", "-1/m"),
    Entry::rule("LevelWhere", "the slope is 0 here", "f_ == 0", "x == a"),
    Entry::rule("ValuesTaken", "the values y for which there is an x", "y == f_", "y"),
    Entry::rule("CrossesAxis", "here the curve meets the axis", "f_ == 0", "x == a"),
    Entry::rule("Piece", "the integral of this piece", "Integrate[f_, x]", "F"),
    Entry::rule("PieceBelow", "this piece lies below, so its area counts without the minus sign", "Integrate[f_, x]", "F"),
    Entry::rule("Difference", "the difference of the two", "{f_, g_}", "f - g"),
    Entry::rule("Amplitude", "the amplitude is the number before the wave, without its sign", "Abs[a_]", "a"),
    Entry::rule("AmplitudeOfTwo", "the amplitude of a sine and a cosine together", "Sqrt[a_^2 + b_^2]", "r"),
    Entry::rule("PeriodOfWave", "a full turn divided by the number before the variable", "2 Pi/Abs[b_]", "2 Pi/b"),
    Entry::rule("CompareWaves", "compare with the addition formula", "a_ Sin[x] + b_ Cos[x]", "R Sin[x + t]"),
    Entry::rule("SquareAndAdd", "square both and add: that gives R", "Sqrt[a_^2 + b_^2]", "R"),
    Entry::rule("DivideThem", "divide one by the other: that gives the angle", "Tan[a_]", "a"),
    Entry::rule("ValueABitFurther", "the value a step h further", "f_", "f"),
    Entry::rule("TakeAway", "take the value at x away", "a_ - b_", "c"),
    Entry::rule("DivideByStep", "divide by the step", "a_/h", "b"),
    Entry::rule("StepToZero", "let the step go to 0", "a_", "b"),
    Entry::rule("FirstPart", "the first part and its derivative", "u_", "D[u, x]"),
    Entry::rule("SecondPart", "the second part and its derivative", "v_", "D[v, x]"),
    Entry::rule("AboveLine", "what stands above the line, and its derivative", "u_", "D[u, x]"),
    Entry::rule("BelowLine", "what stands below the line, and its derivative", "v_", "D[v, x]"),
    Entry::rule("InnerPart", "the inner function and its derivative", "u_", "D[u, x]"),
    Entry::rule("OuterPart", "the outer function and its derivative", "g_", "D[g, u]"),
    Entry::rule("ProductRule", "product rule: (u v)' = u v' + v u'", "u_ v_", "u dv + v du"),
    Entry::rule("QuotientRule", "quotient rule: (u/v)' = (v u' - u v')/v^2", "u_/v_", "(v du - u dv)/v^2"),
    Entry::rule("ChainRule", "chain rule: outer derivative times inner derivative", "f_", "D[f, x]"),
    Entry::rule("PowerRule", "power rule: x^n gives n x^(n - 1)", "x^n_", "n x^(n - 1)"),
    Entry::rule("Tidy", "written more simply", "a_", "a"),
    Entry::rule("Sideways", "further to the right by a: x becomes x - a", "f_", "f"),
    Entry::rule("Upwards", "higher by b: add b", "f_", "f + b"),
    Entry::rule("MirrorX", "mirrored in the x-axis: the sign of y changes", "f_", "-f"),
    Entry::rule("MirrorY", "mirrored in the y-axis: x becomes -x", "f_", "f"),
    Entry::rule("PutIn", "put the values in", "f_", "f"),
    Entry::rule("WorkedOut", "worked out", "a_", "a"),
    Entry::rule("Apply", "put into the function", "f_", "f"),
    Entry::rule("SolveForInput", "which x has this value?", "f_ == y", "x == g"),
    Entry::rule("OneSide", "bring everything to one side", "e_", "f"),
    Entry::rule("IntoFactors", "take it apart into factors", "e_", "f"),
    Entry::rule("FactorIsZero", "a product is 0 where one of its factors is 0", "e_", "f"),
    Entry::rule("SolveThis", "solve the equation", "e_", "e"),
    Entry::rule("ZeroOfDivisor", "where the divisor is 0", "a_ == 0", "x == b"),
    Entry::rule("RemainderTheorem", "the remainder is the value there", "f_", "r"),
    Entry::rule("DivideOut", "divide", "a_/b_", "c"),
    Entry::rule("DivideByFactor", "divide by this factor", "f_", "g"),
    Entry::rule("FactorRest", "factor the rest", "f_", "g"),
    Entry::rule("TryDivisor", "try a divisor of the last number", "f_", "f"),
    Entry::rule("FactorBelow", "factor what stands below the line", "f_", "g"),
    Entry::rule("TopHeavy", "the top has too high a degree, so divide first", "f_", "q"),
    Entry::rule("CoverUp", "cover this factor up and put its zero into the rest", "x == a_", "c"),
    Entry::rule("BinomialFormula", "the binomial theorem", "(a_ + b_)^n_", "s"),
    Entry::rule("BinomialTerm", "one term", "Binomial[n_, k_] a_^(n_ - k_) b_^k_", "c"),
    Entry::rule("LogRules", "products become sums, quotients differences, powers factors", "Log[a_ b_]", "Log[a] + Log[b]"),
    Entry::rule("TakeOutFactor", "take the number before the square out", "f_", "g"),
    Entry::rule("HalfTheMiddle", "half of the number before x", "b_", "b/2"),
    Entry::rule("AddAndTakeAway", "add its square and take it away again", "f_", "g"),
    Entry::rule("Discriminant", "the discriminant b^2 - 4 a c", "b_^2 - 4 a_ c_", "d"),
    Entry::rule("SumOfRoots", "the sum is -b/a", "-b_/a_", "s"),
    Entry::rule("ProductOfRoots", "the product is c/a", "c_/a_", "p"),
    Entry::rule("FactorsFromRoots", "multiply out", "(x - p_) (x - q_)", "f"),
    Entry::rule("GoesThrough", "test: it goes through this point", "f_", "y"),
    Entry::rule("LeftSide", "the left side", "a_", "a"),
    Entry::rule("RightSide", "the right side", "a_", "a"),
    Entry::rule("SetYToZero", "on the x-axis y is 0", "e_", "x"),
    Entry::rule("SetXToZero", "on the y-axis x is 0", "e_", "y"),
    Entry::rule("DotProduct", "the dot product", "a_ . b_", "c"),
    Entry::rule("MultiplyEquation", "multiply the equation, so that a letter falls away", "e_", "e"),
    Entry::rule("SubtractEquations", "subtract one from the other", "{e_, f_}", "g"),
    Entry::rule("AddEquations", "add the two equations", "{e_, f_}", "g"),
    Entry::rule("PutBack", "put it into the first equation", "e_", "y"),
    Entry::rule("Modulus", "the modulus is the distance from 0", "Sqrt[a_^2 + b_^2]", "r"),
    Entry::rule("Argument", "the argument is the angle from the positive axis", "a_", "b"),
    Entry::rule("CommonDifference", "the common difference", "b_ - a_", "d"),
    Entry::rule("CommonRatio", "the common ratio", "b_/a_", "r"),
    Entry::rule("PutInNumber", "put the number of the term in", "f_", "f"),
    Entry::rule("ArithmeticSum", "the sum is n/2 (2 a + (n - 1) d)", "n_/2 (2 a_ + (n_ - 1) d_)", "s"),
    Entry::rule("GeometricSum", "the sum is a (1 - r^n)/(1 - r)", "a_ (1 - r_^n_)/(1 - r_)", "s"),
    Entry::rule("AddTerms", "add the terms", "Sum[f_, n_]", "s"),
    Entry::rule("SumToInfinity", "the sum is a/(1 - r), because r^n goes to 0", "a_/(1 - r_)", "s"),
    Entry::rule("SolveForPlace", "for which n is this the term?", "f_ == v_", "n == k"),
    Entry::rule("NextTerm", "the next term", "f_", "t"),
    Entry::rule("PowerFirst", "powers and roots first", "a_^b_", "c"),
    Entry::rule("TimesNext", "then times and divided by", "a_ b_", "c"),
    Entry::rule("PlusLast", "plus and minus last", "a_ + b_", "c"),
    Entry::rule("NowItIs", "now it is", "a_", "b"),
    Entry::rule("Multiplier", "the multiplier", "1 + p_", "m"),
    Entry::rule("DivideByMultiplier", "divide by the multiplier", "v_/m_", "w"),
    Entry::rule("FindConstant", "put the known pair in", "e_", "k == c"),
    Entry::rule("FormulaNow", "so the formula is", "e_", "f"),
    Entry::rule("HalfAUnit", "half of the last place", "a_", "a/2"),
    Entry::rule("DivideByPrime", "divide by a prime number", "n_/p_", "m"),
    Entry::rule("TimesOneDigit", "times one digit", "a_ b_", "c"),
    Entry::rule("AddColumn", "add one column", "a_ + b_", "c"),
    Entry::rule("AddLines", "add the lines", "a_ + b_", "c"),
    Entry::rule("AllAngles", "all solutions in radians, with any whole number C[1]", "e_", "x == a"),
    Entry::rule("AnglesBetween", "those between the ends", "a_", "b"),
    Entry::rule("MeanFormula", "the mean is the integral divided by the length", "f_", "Integrate[f, {x, a, b}]"),
    Entry::rule("LengthFormula", "the length is the integral of Sqrt[1 + f'(x)^2]", "f_", "Integrate[Sqrt[1 + f^2], {x, a, b}]"),
    Entry::rule("VolumeFormula", "the volume is Pi times the integral of f(x)^2", "f_", "Integrate[f^2, {x, a, b}]"),
    Entry::rule("Integral", "the integral", "Integrate[f_, x]", "F"),
    Entry::rule("StretchY", "every y becomes k y", "f_", "k f"),
    Entry::rule("StretchX", "x becomes x/k", "f_", "f"),
    Entry::rule("DivideLeading", "divide the leading terms, and take that many times the divisor away", "a_ - b_ c_", "r"),
    Entry::rule("SineRuleSide", "sine rule: a/sin A = b/sin B", "a_ Sin[b_]/Sin[c_]", "d"),
    Entry::rule("SineRuleAngle", "sine rule for the sine of the angle", "a_ Sin[b_]/c_", "d"),
    Entry::rule("SecondTriangle", "180 degrees less the angle has the same sine", "180 - a_", "b"),
    Entry::rule("ThirdAngle", "the angles are 180 degrees together", "180 - a_ - b_", "c"),
    Entry::rule("CosineRuleSide", "cosine rule: c^2 = a^2 + b^2 - 2 a b cos C", "a_^2 + b_^2 - 2 a_ b_ Cos[c_]", "d"),
    Entry::rule("CosineRuleAngle", "cosine rule for the cosine of the angle", "(a_^2 + b_^2 - c_^2)/(2 a_ b_)", "d"),
    Entry::rule("RootOfSquare", "the square root of it", "Sqrt[a_]", "b"),
]);
