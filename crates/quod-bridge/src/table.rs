//! The functions of the old engine that need nothing but their arguments: one line each.
use crate::claims;
use crate::numeric::*;
use crate::old::{define, form, function, list, over, search};
use quod_kernel::{attr::*, Basis::*, Function};

/// Name, numbers of arguments, usage, examples; the group says how they run.
macro_rules! rows {
    ($id:ident $how:ident $attrs:expr; $($n:literal $lo:literal $hi:tt $usage:literal $($q:literal => $a:literal),*;)*) => {
        pub const $id: &[Function] = &[$(
            Function::new($n, $usage).args($lo, rows!(@ $hi)).attrs($attrs).run(Exact, |cx, a| $how(cx, $n, a)).examples(&[$(($q, $a)),*])
        ),*];
    };
    (@ any) => { usize::MAX };
    (@ $n:literal) => { $n };
}
rows! { LISTS list 0;
    "Range" 1 3 "Range[n] is {1, ..., n}; Range[a, b, step] starts at a" "Range[2,6,2]" => "{2,4,6}";
    "Length" 1 1 "the number of elements" "Length[{a,b}]" => "2";
    "First" 1 2 "the first element" "First[{a,b}]" => "a";
    "Last" 1 2 "the last element" "Last[{a,b}]" => "b";
    "Rest" 1 1 "all but the first element" "Rest[{a,b,c}]" => "{b,c}";
    "Most" 1 1 "all but the last element" "Most[{a,b,c}]" => "{a,b}";
    "Take" 2 2 "Take[l, n] is the first n elements, or the last ones for negative n" "Take[{a,b,c},2]" => "{a,b}";
    "Drop" 2 2 "Drop[l, n] leaves out the first n elements" "Drop[{a,b,c},2]" => "{c}";
    "Append" 2 2 "Append[l, x] puts x at the end" "Append[{a},b]" => "{a,b}";
    "Prepend" 2 2 "Prepend[l, x] puts x in front" "Prepend[{a},b]" => "{b,a}";
    "Join" 0 any "puts lists one after another" "Join[{a},{b,c}]" => "{a,b,c}";
    "Reverse" 1 1 "the elements in the opposite order" "Reverse[{a,b,c}]" => "{c,b,a}";
    "Flatten" 1 2 "removes inner lists; Flatten[l, n] only n levels" "Flatten[{a,{b,{c}}}]" => "{a,b,c}", "Flatten[{a,{b,{c}}},1]" => "{a,b,{c}}";
    "Sort" 1 2 "Sort[l] puts the elements in order; Sort[l, p] uses the comparison p" "Sort[{3,1,2}]" => "{1,2,3}", "Sort[{3,1,2},Greater]" => "{3,2,1}";
    "Union" 0 any "the different elements of lists, in order" "Union[{b,a},{a}]" => "{a,b}";
    "DeleteDuplicates" 1 1 "keeps the first of equal elements" "DeleteDuplicates[{b,a,b}]" => "{b,a}";
    "Intersection" 1 any "the elements that all lists have" "Intersection[{a,b,c},{b,c,d}]" => "{b,c}";
    "Complement" 1 any "the elements of the first list that no other has" "Complement[{a,b,c},{b}]" => "{a,c}";
    "Tally" 1 2 "the different elements and how often they occur" "Tally[{a,b,a}]" => "{{a,2},{b,1}}";
    "Total" 1 2 "the sum of the elements" "Total[{1,2,x}]" => "3+x";
    "Accumulate" 1 1 "the sums of the first elements" "Accumulate[{1,2,3}]" => "{1,3,6}";
    "Differences" 1 2 "each element minus the one before" "Differences[{1,4,9}]" => "{3,5}";
    "Mean" 1 2 "the average" "Mean[{1,2,6}]" => "3";
    "Median" 1 2 "the middle value" "Median[{1,9,2,8}]" => "5";
    "Variance" 1 2 "the variance of a sample, with n - 1 in the denominator" "Variance[{1,2,3}]" => "1";
    "StandardDeviation" 1 2 "the square root of the variance" "StandardDeviation[{1,3,5}]" => "2";
    "Partition" 2 4 "Partition[l, n] cuts a list into pieces of length n" "Partition[{a,b,c,d},2]" => "{{a,b},{c,d}}";
    "Position" 2 2 "where an element occurs" "Position[{a,b,a},a]" => "{{1},{3}}";
    "Permutations" 1 2 "all orders of the elements" "Permutations[{a,b}]" => "{{a,b},{b,a}}";
    "Subsets" 1 2 "all ways to choose elements; Subsets[l, {k}] chooses k" "Subsets[{a,b}]" => "{{},{a},{b},{a,b}}", "Subsets[{a,b,c},{2}]" => "{{a,b},{a,c},{b,c}}";
    "Tuples" 1 2 "Tuples[l, n] is every list of n elements of l" "Tuples[{0,1},2]" => "{{0,0},{0,1},{1,0},{1,1}}";
    "Transpose" 1 1 "rows become columns" "Transpose[{{1,2},{3,4}}]" => "{{1,3},{2,4}}";
    "MemberQ" 2 2 "MemberQ[l, p]: does an element match p?" "MemberQ[{1,2},2]" => "True";
    "Cases" 1 3 "Cases[l, p] is the elements that match p" "Cases[{1,a,2},_Integer]" => "{1,2}";
    "Count" 1 3 "Count[l, p] is how many elements match p" "Count[{1,a,2},_Integer]" => "2";
    "DeleteCases" 1 3 "DeleteCases[l, p] leaves out the elements that match p" "DeleteCases[{1,a,2},_Integer]" => "{a}";
    "Select" 1 3 "Select[l, f] is the elements for which f gives True" "Select[{1,2,3,4},EvenQ]" => "{2,4}";
    "SortBy" 1 2 "SortBy[l, f] sorts by the values of f" "SortBy[{3,-1,2},Abs]" => "{-1,2,3}";
    "GroupBy" 2 3 "GroupBy[l, f] collects the elements with equal values of f" "GroupBy[{1,2,3},EvenQ]" => "{False->{1,3},True->{2}}";
    "MaximalBy" 2 3 "the elements with the greatest value of a function" "MaximalBy[{1,-3,2},Abs]" => "{-3}";
    "MinimalBy" 2 3 "the elements with the smallest value of a function" "MinimalBy[{1,-3,2},Abs]" => "{1}";
    "Counts" 1 1 "the different elements with how often they occur" "Counts[{a,b,a}]" => "{{a,2},{b,1}}";
}
rows! { MAPS over GENERIC;
    "Apply" 1 3 "Apply[f, l] is f with the elements as arguments" "Apply[Plus,{1,2,3}]" => "6";
    "Map" 1 3 "Map[f, l] applies f to every element" "Map[Abs,{-1,2}]" => "{1,2}";
    "MapApply" 2 2 "MapApply[f, l] applies f to the elements of each element" "MapApply[g,{{1,2},{3,4}}]" => "{g[1,2],g[3,4]}";
    "MapIndexed" 2 2 "MapIndexed[f, l] gives f each element and its place" "MapIndexed[g,{a,b}]" => "{g[a,{1}],g[b,{2}]}";
    "MapThread" 2 3 "MapThread[f, {l1, l2}] takes the arguments of f from several lists" "MapThread[g,{{a,b},{c,d}}]" => "{g[a,c],g[b,d]}";
    "Array" 2 3 "Array[f, n] is {f[1], ..., f[n]}" "Array[g,2]" => "{g[1],g[2]}";
}
rows! { REPEATED define GENERIC;
    "NestList" 3 3 "NestList[f, x, n] is {x, f[x], f[f[x]], ...}" "NestList[2 #&,1,3]" => "{1,2,4,8}";
    "FoldList" 1 3 "FoldList[f, x, l] is the results on the way of Fold" "FoldList[Plus,0,{1,2,3}]" => "{0,1,3,6}";
    "FixedPoint" 1 3 "FixedPoint[f, x] applies f until nothing changes" "FixedPoint[Floor[#/2]&,9]" => "0";
    "NestWhile" 3 6 "NestWhile[f, x, t] applies f while t gives True" "NestWhile[#/2&,12,EvenQ]" => "3";
}
rows! { STRUCTURE define 0;
    "ConstantArray" 2 2 "ConstantArray[x, n] is a list of n times x" "ConstantArray[a,3]" => "{a,a,a}";
    "Head" 1 1 "the function at the outside of an expression" "Head[{1}]" => "List";
    "MatchQ" 2 2 "MatchQ[e, p]: does e match the pattern p?" "MatchQ[3,_Integer]" => "True";
    "FreeQ" 2 2 "FreeQ[e, p]: is there no part that matches p?" "FreeQ[x^2,y]" => "True";
    "ReplaceRepeated" 2 2 "e //. rules applies rules until nothing changes" "a//.{a->b,b->3}" => "3";
    "Identity" 1 1 "gives its argument" "Identity[x]" => "x";
    "UnsameQ" 0 any "a =!= b" "a=!=b" => "True";
    "IntegerQ" 1 1 "is it a whole number?" "IntegerQ[3]" => "True";
    "NumberQ" 1 1 "is it a number written out?" "NumberQ[Pi]" => "False";
    "NumericQ" 1 1 "does it have a numeric value?" "NumericQ[Pi]" => "True";
    "ListQ" 1 1 "is it a list?" "ListQ[{}]" => "True";
    "AtomQ" 1 1 "does it have no parts?" "AtomQ[x]" => "True";
    "Positive" 1 1 "is it a positive number?" "Positive[3]" => "True";
    "Negative" 1 1 "is it a negative number?" "Negative[3]" => "False";
    "StringQ" 1 1 "is it text?" "StringQ[\"a\"]" => "True";
    "EvenQ" 1 1 "is it an even number?" "EvenQ[4]" => "True";
    "OddQ" 1 1 "is it an odd number?" "OddQ[4]" => "False";
    "Divisible" 2 2 "Divisible[n, m]: is n a multiple of m?" "Divisible[12,4]" => "True";
    "StringJoin" 0 any "joins texts" "StringJoin[\"a\",\"b\"]" => "\"ab\"";
    "StringLength" 1 1 "the number of characters" "StringLength[\"abc\"]" => "3";
    "StringReverse" 1 1 "the characters in the opposite order" "StringReverse[\"abc\"]" => "\"cba\"";
    "ToUpperCase" 1 1 "in capital letters" "ToUpperCase[\"abc\"]" => "\"ABC\"";
    "ToLowerCase" 1 1 "in small letters" "ToLowerCase[\"ABC\"]" => "\"abc\"";
    "Characters" 1 1 "the list of the characters" "Characters[\"ab\"]" => "{\"a\",\"b\"}";
    "ToString" 1 1 "an expression as text" "ToString[x+1]" => "\"x + 1\"";
    "ToExpression" 1 1 "reads a text as input" "ToExpression[\"1+2\"]" => "3";
}
rows! { WHOLE define 0;
    "IdentityMatrix" 1 1 "the identity matrix with n rows" "IdentityMatrix[2]" => "{{1,0},{0,1}}";
    "DiagonalMatrix" 1 1 "the matrix with these numbers on its diagonal" "DiagonalMatrix[{1,2}]" => "{{1,0},{0,2}}";
    "Tr" 1 1 "the sum of the diagonal" "Tr[{{1,2},{3,4}}]" => "5";
    "Cross" 2 2 "the cross product" "Cross[{1,0,0},{0,1,0}]" => "{0,0,1}";
    "IntegerDigits" 1 3 "the digits of a whole number; IntegerDigits[n, b] in base b" "IntegerDigits[1203]" => "{1,2,0,3}", "IntegerDigits[5,2]" => "{1,0,1}";
    "FromDigits" 1 2 "the number with these digits" "FromDigits[{1,0,1},2]" => "5";
    "Rationalize" 1 2 "a fraction near a decimal number" "Rationalize[0.25]" => "1/4";
    "Prime" 1 2 "Prime[n] is the n-th prime number" "Prime[10]" => "29";
    "PrimePi" 1 2 "how many prime numbers there are up to x" "PrimePi[100]" => "25";
    "NextPrime" 1 2 "the next prime number" "NextPrime[13]" => "17";
    "Divisors" 1 1 "the numbers that divide n" "Divisors[12]" => "{1,2,3,4,6,12}";
    "DivisorSigma" 2 2 "DivisorSigma[k, n] is the sum of the k-th powers of the divisors" "DivisorSigma[1,6]" => "12";
    "EulerPhi" 1 1 "how many numbers up to n share no factor with n" "EulerPhi[12]" => "4";
    "MoebiusMu" 1 1 "0 if a square divides n, and otherwise 1 or -1 for an even or odd number of prime factors" "MoebiusMu[30]" => "-1";
    "PowerMod" 3 3 "PowerMod[a, b, m] is the remainder of a^b on division by m" "PowerMod[2,10,7]" => "2";
    "Quotient" 2 3 "Quotient[a, b] is how often b fits into a" "Quotient[17,5]" => "3";
    "Binomial" 2 2 "Binomial[n, k] is the number of ways to choose k of n things" "Binomial[5,2]" => "10";
    "Fibonacci" 1 2 "the Fibonacci numbers 1, 1, 2, 3, 5, ..." "Fibonacci[10]" => "55";
}
macro_rules! functions {
    ($($n:literal $lo:literal $hi:literal $f:ident [$($d:literal),*] $domain:literal $usage:literal $($q:literal => $a:literal),*;)*) => {
        pub const FUNCTIONS: &[Function] = &[$(
            Function::new($n, $usage).args($lo, $hi).numeric(&$f).derivative(&[$($d),*]).domain($domain).run(Exact, |cx, a| function(cx, $n, a)).examples(&[$(($q, $a)),*])
        ),*];
    };
}
functions! {
    "Sin" 1 1 S ["Cos[#]&"] "" "the sine" "Sin[Pi/6]" => "1/2";
    "Cos" 1 1 K ["-Sin[#]&"] "" "the cosine" "Cos[Pi/3]" => "1/2";
    "Tan" 1 1 TAN ["1/Cos[#]^2&"] "Cos[#] != 0 &" "the tangent" "Tan[Pi/4]" => "1";
    "Cot" 1 1 COT ["-1/Sin[#]^2&"] "Sin[#] != 0 &" "the cotangent" "Cot[Pi/4]" => "1";
    "Sec" 1 1 SEC ["Sec[#] Tan[#]&"] "Cos[#] != 0 &" "1 divided by the cosine" "Sec[0]" => "1";
    "Csc" 1 1 CSC ["-Csc[#] Cot[#]&"] "Sin[#] != 0 &" "1 divided by the sine" "Csc[Pi/2]" => "1";
    "ArcSin" 1 1 ARCSIN ["1/Sqrt[1-#^2]&"] "" "the angle with this sine" "ArcSin[1/2]" => "Pi/6";
    "ArcCos" 1 1 ARCCOS ["-1/Sqrt[1-#^2]&"] "" "the angle with this cosine" "ArcCos[1/2]" => "Pi/3";
    "ArcTan" 1 2 ARCTAN ["1/(1+#^2)&"] "" "the angle with this tangent; ArcTan[x, y] is the direction of the point {x, y}" "ArcTan[1]" => "Pi/4";
    "Sinh" 1 1 SINH ["Cosh[#]&"] "" "the hyperbolic sine" "Sinh[0]" => "0";
    "Cosh" 1 1 COSH ["Sinh[#]&"] "" "the hyperbolic cosine" "Cosh[0]" => "1";
    "Tanh" 1 1 TANH ["1/Cosh[#]^2&"] "" "the hyperbolic tangent" "Tanh[0]" => "0";
    "ArcSinh" 1 1 ARCSINH ["1/Sqrt[1+#^2]&"] "" "the inverse of Sinh" "ArcSinh[0]" => "0";
    "ArcCosh" 1 1 ARCCOSH ["1/(Sqrt[#-1] Sqrt[#+1])&"] "" "the inverse of Cosh" "ArcCosh[1]" => "0";
    "ArcTanh" 1 1 ARCTANH ["1/(1-#^2)&"] "#^2 != 1 &" "the inverse of Tanh" "ArcTanh[0]" => "0";
    "Log" 1 2 L ["1/#&"] "# != 0 &" "Log[x] is the natural logarithm; Log[b, x] is the logarithm to base b" "Log[E^2]" => "2", "Log[2,8]" => "3";
    "Exp" 1 1 X ["Exp[#]&"] "" "Exp[x] is E^x" "Exp[Log[3]]" => "3";
    "Cbrt" 1 1 CBRT ["1/(3 Cbrt[#]^2)&"] "Element[#, Reals] &" "the real cube root" "Cbrt[-8]" => "-2";
}
use quod_code::{COS as K, EXP as X, LOG as L, SIN as S};
rows! { PLAIN function LISTABLE | NUMERIC;
    "Sqrt" 1 1 "the square root" "Sqrt[8]" => "2 Sqrt[2]";
    "Abs" 1 1 "the absolute value" "Abs[-3]" => "3";
    "Re" 1 1 "the real part" "Re[2+3 I]" => "2";
    "Im" 1 1 "the imaginary part" "Im[2+3 I]" => "3";
    "Conjugate" 1 1 "the complex conjugate" "Conjugate[2+3 I]" => "2-3 I";
    "Arg" 1 1 "the angle of a complex number" "Arg[I]" => "Pi/2";
}
macro_rules! pieces {
    ($($n:literal $lo:literal $hi:tt $f:ident $usage:literal $($q:literal => $a:literal),*;)*) => {
        pub const PIECES: &[Function] = &[$(
            Function::new($n, $usage).args($lo, rows!(@ $hi)).numeric(&$f).run(Exact, |cx, a| define(cx, $n, a)).examples(&[$(($q, $a)),*])
        ),*];
    };
}
pieces! {
    "Floor" 1 2 FLOOR "the greatest whole number that is not greater" "Floor[7/2]" => "3";
    "Ceiling" 1 2 CEILING "the smallest whole number that is not smaller" "Ceiling[7/2]" => "4";
    "Round" 1 2 ROUND "the nearest whole number; halves go to the even one" "Round[5/2]" => "2";
    "IntegerPart" 1 1 INTEGER_PART "a number without its fraction" "IntegerPart[-7/2]" => "-3";
    "FractionalPart" 1 1 FRACTIONAL_PART "what is left of a number without its whole part" "FractionalPart[7/2]" => "1/2";
    "Sign" 1 1 SIGN "-1, 0 or 1" "Sign[-3]" => "-1";
    "Mod" 2 3 MOD "Mod[a, b] is the remainder of a on division by b, with the sign of b" "Mod[17,5]" => "2";
}
macro_rules! names {
    ($($n:literal)*) => { &[$(Function::new($n, "a name that other functions understand")),*] };
}
/// They have no rule and are not free for other uses.
pub const NAMES: &[Function] = names!["Integer" "Real" "Rational" "Complex" "String" "Symbol" "All" "Automatic" "None" "Direction" "FromAbove" "FromBelow" "HoldPattern" "Verbatim" "Except" "Optional" "Alternatives" "C" "O" "Out" "Slot" "SlotSequence" "Sequence"];
const fn extreme(name: &'static str, usage: &'static str, f: &'static dyn quod_code::Numeric) -> Function {
    Function::new(name, usage).numeric(f).whole_lists().attrs(FLAT | ORDERLESS)
}
pub const EXTREMES: &[Function] = &[
    extreme("Max", "the greatest", &MAX).run(Exact, |cx, a| define(cx, "Max", a)).examples(&[("Max[1,3,2]", "3"), ("Max[{1,3},2]", "3")]),
    extreme("Min", "the least", &MIN).run(Exact, |cx, a| define(cx, "Min", a)).examples(&[("Min[1,3,2]", "1")]),
];
/// Searches: name, arguments, attributes, usage, what proves an answer, examples.
macro_rules! searches {
    ($($n:literal $lo:literal $hi:tt $attrs:expr, $proof:expr, $($how:ident,)? $usage:literal $($q:literal => $a:literal),*;)*) => {
        pub const SEARCHES: &[Function] = &[$(
            Function::new($n, $usage).args($lo, rows!(@ $hi)).attrs($attrs).search(|cx, a| searches!(@ $($how)?)(cx, $n, a), $proof).examples(&[$(($q, $a)),*])
        ),*];
    };
    (@) => { search };
    (@ $how:ident) => { $how };
}
searches! {
    "Simplify" 1 3 LISTABLE, claims::same, form, "a simpler form" "Simplify[Sin[x]^2+Cos[x]^2]" => "1";
    "FullSimplify" 1 3 0, claims::same, form, "a simpler form" "FullSimplify[Sin[x]^2+Cos[x]^2]" => "1";
    "Expand" 1 3 LISTABLE, claims::same, form, "multiplies out" "Expand[(x+1)^2]" => "1+2 x+x^2";
    "Factor" 1 3 LISTABLE, claims::same, form, "writes a polynomial as a product" "Factor[x^2-1]" => "(x-1) (x+1)";
    "Together" 1 1 LISTABLE, claims::same, form, "puts everything over one denominator" "Together[1/x+1/y]" => "(x+y)/(x y)";
    "Cancel" 1 1 0, claims::same, form, "removes common factors" "Cancel[(x^2-1)/(x-1)]" => "x+1";
    "Apart" 1 2 LISTABLE, claims::same, form, "partial fractions" "Apart[1/(x (x+1))]" => "1/x-1/(x+1)";
    "TrigExpand" 1 1 0, claims::same, form, "sines and cosines of sums and multiples written out" "TrigExpand[Sin[2 x]]" => "2 Sin[x] Cos[x]";
    "TrigReduce" 1 1 0, claims::same, form, "products of sines and cosines written as sums" "TrigReduce[2 Sin[x] Cos[x]]" => "Sin[2 x]";
    "TrigFactor" 1 1 0, claims::same, form, "sines and cosines written as a product" "TrigFactor[Sin[2 x]]" => "2 Sin[x] Cos[x]";
    "Collect" 2 3 0, claims::same, form, "Collect[p, x] sorts by powers of x" "Collect[a x+b x+c,x]" => "c+(a+b) x";
    "Normal" 1 1 0, claims::never, "a series without its remainder" "Normal[Series[Exp[x],{x,0,2}]]" => "1+x+x^2/2";
    "Numerator" 1 1 0, claims::never, "what stands above the line" "Numerator[x/y]" => "x";
    "Denominator" 1 1 0, claims::never, "what stands below the line" "Denominator[x/y]" => "y";
    "CoefficientList" 2 2 0, claims::never, "the coefficients of a polynomial, the constant first" "CoefficientList[1+3 x^2,x]" => "{1,0,3}";
    "Coefficient" 2 3 0, claims::never, "Coefficient[p, x, n] is the number in front of x^n" "Coefficient[1+3 x^2,x,2]" => "3";
    "Exponent" 2 2 0, claims::never, "the highest power of x" "Exponent[1+3 x^2,x]" => "2";
    "PolynomialGCD" 2 any 0, claims::never, "the greatest common divisor of polynomials" "PolynomialGCD[x^2-1,x^2-2 x+1]" => "x-1";
    "PolynomialLCM" 2 any 0, claims::never, "the least common multiple of polynomials" "Expand[PolynomialLCM[x-1,x+1]]" => "x^2-1";
    "PolynomialQuotient" 2 3 0, claims::never, "the quotient of a division of polynomials" "PolynomialQuotient[x^2+1,x+1,x]" => "x-1";
    "PolynomialRemainder" 2 3 0, claims::never, "the remainder of a division of polynomials" "PolynomialRemainder[x^2+1,x+1,x]" => "2";
    "GroebnerBasis" 2 3 0, claims::never, "a Groebner basis for the given order of the variables" "GroebnerBasis[{x+y-1,x-y},{x,y}]" => "{2 y-1,2 x-1}";
    "FindRoot" 2 2 0, claims::never, "FindRoot[f, {x, x0}] looks for a zero near x0";
    "TangentLine" 3 3 0, claims::tangent, "TangentLine[f, x, a] is the tangent of the graph of f at x = a" "TangentLine[x^2,x,1]" => "y==2 x-1";
    "Series" 2 2 0, claims::never, "Series[f, {x, a, n}] is the expansion of f about x = a up to order n";
    "Det" 1 1 0, claims::det, "the determinant" "Det[{{1,2},{3,4}}]" => "-2";
    "Inverse" 1 1 0, claims::inverse, "the inverse matrix" "Inverse[{{1,2},{3,4}}]" => "{{-2,1},{3/2,-1/2}}";
    "Dot" 0 any 0, claims::dot, "the product of matrices or vectors" "{1,2}.{3,4}" => "11";
    "LinearSolve" 2 2 0, claims::linear_solve, "LinearSolve[m, b] solves m.x == b" "LinearSolve[{{2,0},{0,4}},{2,4}]" => "{1,1}";
    "Eigenvalues" 1 1 0, claims::eigenvalues, "the eigenvalues" "Sort[Eigenvalues[{{2,0},{0,3}}]]" => "{2,3}";
    "Eigenvectors" 1 1 0, claims::never, "the eigenvectors";
    "Eigensystem" 1 1 0, claims::never, "the eigenvalues and eigenvectors";
    "CharacteristicPolynomial" 2 2 0, claims::never, "CharacteristicPolynomial[m, x] is Det[m - x I]" "Expand[CharacteristicPolynomial[{{1,2},{3,4}},x]]" => "x^2-5 x-2";
    "RowReduce" 1 1 0, claims::never, "the reduced row echelon form" "RowReduce[{{1,2},{2,4}}]" => "{{1,2},{0,0}}";
    "MatrixRank" 1 1 0, claims::never, "the rank" "MatrixRank[{{1,2},{2,4}}]" => "1";
    "NullSpace" 1 1 0, claims::never, "vectors that span the solutions of m.x == 0" "NullSpace[{{1,2},{2,4}}]" => "{{-2,1}}";
    "MatrixPower" 2 2 0, claims::never, "MatrixPower[m, n]" "MatrixPower[{{1,1},{0,1}},5]" => "{{1,5},{0,1}}";
    "Norm" 1 2 0, claims::never, "the length of a vector" "Norm[{3,4}]" => "5";
    "FactorInteger" 1 1 LISTABLE, claims::factor_integer, "the prime factors and their exponents" "FactorInteger[12]" => "{{2,2},{3,1}}";
    "PrimeQ" 1 1 LISTABLE, claims::prime_q, "is it a prime number?" "PrimeQ[7]" => "True";
    "GCD" 0 any LISTABLE | FLAT | ORDERLESS, claims::gcd, "the greatest common divisor" "GCD[12,18]" => "6";
    "LCM" 0 any LISTABLE | FLAT | ORDERLESS, claims::lcm, "the least common multiple" "LCM[4,6]" => "12";
}
