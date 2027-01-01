//! Functions that need nothing but their arguments: one line each.
use crate::calculus::unknown;
use crate::claims;
use crate::numeric::CBRT;
use crate::old::{function, search};
use quod_expr::{sym, Expr};
use quod_kernel::{attr::{N_HOLD_FIRST, N_HOLD_REST}, Basis::Taught, Function};

pub const CUBE_ROOT: &[Function] = &[Function::new("Cbrt", "the real cube root").args(1, 1).numeric(&CBRT).derivative(&["1/(3 Cbrt[#]^2)&"]).domain("Element[#, Reals] &")
    .run(Taught, |cx, a| function(cx, "Cbrt", a)).examples(&[("Cbrt[-8]", "-2")])];
macro_rules! names {
    // The number of a constant C[1] is none to work with.
    ($($n:literal)*) => { &[$(Function::new($n, "a name that other functions understand")),*, Function::new("C", "C[1], C[2] and so on are constants that a solution leaves open").attrs(N_HOLD_FIRST | N_HOLD_REST)] };
}
/// They have no rule and are not free for other uses.
pub const NAMES: &[Function] = names!["Integer" "Real" "String" "Symbol" "All" "Automatic" "None" "Direction" "FromAbove" "FromBelow" "O" "Out" "Slot" "SlotSequence" "Sequence"];
/// Searches: name, arguments, attributes, the variables among the arguments, usage, what proves an answer, examples.
macro_rules! searches {
    ($($n:literal $lo:literal $hi:literal $attrs:expr, $vars:expr, $proof:expr, $usage:literal $($q:literal => $a:literal),*;)*) => {
        pub const SEARCHES: &[Function] = &[$(
            Function::new($n, $usage).args($lo, $hi).attrs($attrs).search(|cx, a| {
                // A name that has a value has been replaced by it, and then the question is about something else.
                let of: fn(&[Expr]) -> &[Expr] = $vars;
                of(a).iter().try_for_each(|x| unknown(cx, x))?;
                search(cx, $n, a)
            }, $proof).examples(&[$(($q, $a)),*])
        ),*];
    };
}
searches! {
    "GroebnerBasis" 2 3 0, |a| a[1].args_if(sym::LIST).unwrap_or(&a[1..2]), claims::never, "GroebnerBasis[{p, q}, {x, y}] is a Groebner basis for this order of the variables; GroebnerBasis[{p, q}, {x}, {t}] the part of it without t" "GroebnerBasis[{x-t^2,y-t^3},{x,y},{t}]" => "{x^3-y^2}", "GroebnerBasis[{x+y-1,x-y},{x,y}]" => "{2 y-1,2 x-1}";
    "TangentLine" 3 3 0, |a| &a[1..2], claims::tangent, "TangentLine[f, x, a] is the tangent of the graph of f at x = a" "TangentLine[x^2,x,1]" => "y==2 x-1";
    "Eigenvalues" 1 1 0, |_| &[], claims::eigenvalues, "the eigenvalues" "Sort[Eigenvalues[{{2,0},{0,3}}]]" => "{2,3}";
    "Eigenvectors" 1 1 0, |_| &[], claims::never, "the eigenvectors";
    "Eigensystem" 1 1 0, |_| &[], claims::never, "the eigenvalues and eigenvectors";
}
