//! The functions of the old engine that need nothing but their arguments: one line each.
use crate::calculus::unknown;
use crate::claims;
use crate::numeric::CBRT;
use crate::old::{define, function, search};
use quod_expr::{sym, Expr};
use quod_kernel::{attr::LISTABLE, Basis::Exact, Function};

/// Name, numbers of arguments, usage, examples.
macro_rules! rows {
    ($id:ident $($n:literal $lo:literal $hi:tt $usage:literal $($q:literal => $a:literal),*;)*) => {
        pub const $id: &[Function] = &[$(
            Function::new($n, $usage).args($lo, rows!(@ $hi)).attrs(LISTABLE).run(Exact, |cx, a| define(cx, $n, a)).examples(&[$(($q, $a)),*])
        ),*];
    };
    (@ any) => { usize::MAX };
    (@ $n:literal) => { $n };
}
rows! { TESTS
    "Divisible" 2 2 "Divisible[n, m]: is n a multiple of m?" "Divisible[12,4]" => "True";
}
rows! { WHOLE
    "Prime" 1 2 "Prime[n] is the n-th prime number" "Prime[10]" => "29";
    "PrimePi" 1 2 "how many prime numbers there are up to x" "PrimePi[100]" => "25";
    "NextPrime" 1 2 "the next prime number" "NextPrime[13]" => "17";
    "Divisors" 1 1 "the numbers that divide n" "Divisors[12]" => "{1,2,3,4,6,12}";
    "DivisorSigma" 2 2 "DivisorSigma[k, n] is the sum of the k-th powers of the divisors" "DivisorSigma[1,6]" => "12";
    "EulerPhi" 1 1 "how many numbers up to n share no factor with n" "EulerPhi[12]" => "4";
    "MoebiusMu" 1 1 "0 if a square divides n, and otherwise 1 or -1 for an even or odd number of prime factors" "MoebiusMu[30]" => "-1";
    "PowerMod" 3 3 "PowerMod[a, b, m] is the remainder of a^b on division by m" "PowerMod[2,10,7]" => "2";
    "Fibonacci" 1 2 "the Fibonacci numbers 1, 1, 2, 3, 5, ..." "Fibonacci[10]" => "55";
}
pub const CUBE_ROOT: &[Function] = &[Function::new("Cbrt", "the real cube root").args(1, 1).numeric(&CBRT).derivative(&["1/(3 Cbrt[#]^2)&"]).domain("Element[#, Reals] &")
    .run(Exact, |cx, a| function(cx, "Cbrt", a)).examples(&[("Cbrt[-8]", "-2")])];
macro_rules! names {
    ($($n:literal)*) => { &[$(Function::new($n, "a name that other functions understand")),*] };
}
/// They have no rule and are not free for other uses.
pub const NAMES: &[Function] = names!["Integer" "Real" "Rational" "Complex" "String" "Symbol" "All" "Automatic" "None" "Direction" "FromAbove" "FromBelow" "C" "O" "Out" "Slot" "SlotSequence" "Sequence"];
/// Searches: name, arguments, attributes, the variables among the arguments, usage, what proves an answer, examples.
macro_rules! searches {
    ($($n:literal $lo:literal $hi:tt $attrs:expr, $vars:expr, $proof:expr, $usage:literal $($q:literal => $a:literal),*;)*) => {
        pub const SEARCHES: &[Function] = &[$(
            Function::new($n, $usage).args($lo, rows!(@ $hi)).attrs($attrs).search(|cx, a| {
                // A name that has a value has been replaced by it, and then the question is about something else.
                let of: fn(&[Expr]) -> &[Expr] = $vars;
                of(a).iter().try_for_each(|x| unknown(cx, x))?;
                search(cx, $n, a)
            }, $proof).examples(&[$(($q, $a)),*])
        ),*];
    };
}
searches! {
    "Normal" 1 1 0, |_| &[], claims::never, "a series without its remainder" "Normal[Series[Exp[x],{x,0,2}]]" => "1+x+x^2/2";
    "GroebnerBasis" 2 3 0, |a| a[1].args_if(sym::LIST).unwrap_or(&a[1..2]), claims::never, "a Groebner basis for the given order of the variables" "GroebnerBasis[{x+y-1,x-y},{x,y}]" => "{2 y-1,2 x-1}";
    "TangentLine" 3 3 0, |a| &a[1..2], claims::tangent, "TangentLine[f, x, a] is the tangent of the graph of f at x = a" "TangentLine[x^2,x,1]" => "y==2 x-1";
    "Series" 2 2 0, |a| a[1].args_if(sym::LIST).and_then(|r| r.get(..1)).unwrap_or(&[]), claims::never, "Series[f, {x, a, n}] is the expansion of f about x = a up to order n";
    "CharacteristicPolynomial" 2 2 0, |a| &a[1..2], claims::never, "CharacteristicPolynomial[m, x] is Det[m - x I]" "Expand[CharacteristicPolynomial[{{1,2},{3,4}},x]]" => "x^2-5 x-2";
    "FactorInteger" 1 1 LISTABLE, |_| &[], claims::factor_integer, "the prime factors and their exponents" "FactorInteger[12]" => "{{2,2},{3,1}}";
}
/// With decimals in the matrix there is another method than with exact numbers.
macro_rules! eigen {
    ($($n:literal, $proof:expr, $usage:literal $($q:literal => $a:literal),*;)*) => {
        pub const EIGEN: &[Function] = &[$(
            Function::new($n, $usage).args(1, 1).search(|cx, a| match crate::matrices::eigen(cx, a, $n)? {
                Some(r) => Ok(r),
                None => search(cx, $n, a),
            }, $proof).examples(&[$(($q, $a)),*])
        ),*];
    };
}
eigen! {
    "Eigenvalues", claims::eigenvalues, "the eigenvalues" "Sort[Eigenvalues[{{2,0},{0,3}}]]" => "{2,3}";
    "Eigenvectors", claims::never, "the eigenvectors";
    "Eigensystem", claims::never, "the eigenvalues and eigenvectors";
}
