//! What may be assumed about a name. Treating `f[u]` as "some function of u" is only right if
//! it is one: a random number, an order symbol or a statement with a wrong number of arguments
//! is not. Anything not listed here is refused.
use quod_expr::Expr;

/// Single-valued numeric functions the normal form keeps as they are, with the number of
/// arguments each takes, and whether real arguments give a real value.
const VALUES: &[(&str, usize, usize, bool)] = &[
    ("ArcCosh", 1, 1, false),
    ("ArcCot", 1, 1, true),
    ("ArcCoth", 1, 1, false),
    ("ArcCsc", 1, 1, false),
    ("ArcCsch", 1, 1, true),
    ("ArcSec", 1, 1, false),
    ("ArcSech", 1, 1, false),
    ("ArcSin", 1, 1, false),
    ("ArcTan", 1, 2, true),
    ("ArcSinh", 1, 1, true),
    ("ArcTanh", 1, 1, false),
    ("Arg", 1, 1, true),
    ("BesselI", 2, 2, false),
    ("BesselJ", 2, 2, false),
    ("BesselK", 2, 2, false),
    ("BesselY", 2, 2, false),
    ("Beta", 2, 2, true),
    ("C", 1, 1, false),
    ("Cbrt", 1, 1, true),
    ("Ceiling", 1, 1, true),
    ("ChebyshevT", 2, 2, false),
    ("ChebyshevU", 2, 2, false),
    ("CosIntegral", 1, 1, false),
    ("EllipticE", 1, 1, false),
    ("EllipticK", 1, 1, false),
    ("Erf", 1, 1, true),
    ("Erfc", 1, 1, true),
    ("Erfi", 1, 1, true),
    ("ExpIntegralEi", 1, 1, true),
    ("Factorial", 1, 1, true),
    ("Factorial2", 1, 1, true),
    ("Fibonacci", 1, 1, true),
    ("Floor", 1, 1, true),
    ("FractionalPart", 1, 1, true),
    ("FresnelC", 1, 1, true),
    ("FresnelS", 1, 1, true),
    ("GCD", 1, 9, true),
    ("Gamma", 2, 2, false),
    ("HarmonicNumber", 1, 1, true),
    ("HermiteH", 2, 2, false),
    ("IntegerPart", 1, 1, true),
    ("LCM", 1, 9, true),
    ("LaguerreL", 2, 2, false),
    ("LegendreP", 2, 2, false),
    ("LogGamma", 1, 1, false),
    ("LogIntegral", 1, 1, false),
    ("LucasL", 1, 1, true),
    ("Max", 1, 99, true),
    ("Min", 1, 99, true),
    ("Mod", 2, 2, true),
    ("Pochhammer", 2, 2, false),
    ("PolyGamma", 1, 2, false),
    ("PolyLog", 2, 2, false),
    ("ProductLog", 1, 1, false),
    ("Quotient", 2, 2, true),
    ("Round", 1, 1, true),
    ("SinIntegral", 1, 1, true),
    ("Zeta", 1, 1, true),
];
/// Functions the normal form or the differentiator rewrites.
const REWRITTEN: &[(&str, usize, usize)] = &[
    ("Abs", 1, 1), ("ArcCos", 1, 1), ("Binomial", 2, 2), ("Conjugate", 1, 1), ("Cos", 1, 1), ("Cosh", 1, 1),
    ("Cot", 1, 1), ("Coth", 1, 1), ("Csc", 1, 1), ("Csch", 1, 1), ("Divide", 2, 2), ("Exp", 1, 1), ("Gamma", 1, 1),
    ("Im", 1, 1), ("Integrate", 2, 2), ("Log", 1, 2), ("Minus", 1, 1), ("Plus", 0, 1 << 30), ("Power", 2, 2),
    ("Re", 1, 1), ("Sec", 1, 1), ("Sech", 1, 1), ("Sign", 1, 1), ("Sin", 1, 1), ("Sinh", 1, 1), ("Sqrt", 1, 1),
    ("Subtract", 2, 2), ("Tan", 1, 1), ("Tanh", 1, 1), ("Times", 0, 1 << 30),
];
/// Symbols that stand for something other than a real number.
const NOT_NUMBERS: &[&str] = &[
    "All", "Automatic", "ComplexInfinity", "Complexes", "False", "Indeterminate", "Infinity", "Integers", "None",
    "Null", "Rationals", "Reals", "True", "Undefined",
];
const CONSTANTS: &[&str] = &["Catalan", "Degree", "E", "EulerGamma", "GoldenRatio", "I", "Pi"];

/// Could this name belong to the user? Built-in names start with a capital letter, so a
/// longer capitalized name that is not listed above is taken for a built-in one this checker
/// does not know, and refused.
pub(crate) fn formal(s: &str) -> bool {
    let mut c = s.chars();
    match (c.next(), c.next()) {
        (Some('$'), _) | (None, _) => false,
        (Some(a), None) => !matches!(a, 'C' | 'D' | 'E' | 'I' | 'K' | 'N' | 'O'),
        (Some(a), _) => !a.is_uppercase(),
    }
}
/// A symbol that stands for a real number (or is one of the constants).
pub(crate) fn number(s: &str) -> bool {
    !NOT_NUMBERS.contains(&s) && !s.starts_with('$')
}
/// A symbol that can vary.
pub(crate) fn variable(x: &Expr) -> bool {
    x.as_sym().is_some_and(|s| number(s.name()) && !CONSTANTS.contains(&s.name()))
}
pub(crate) fn real_for_real(h: &str) -> bool {
    VALUES.iter().any(|v| v.0 == h && v.3)
}
/// `f`, `f'`, `f''`, ... for a name of the user's: the name and the number of derivatives.
pub(crate) fn formal_head(h: &Expr) -> Option<(Expr, i64)> {
    if let Some(s) = h.as_sym() {
        return formal(s.name()).then(|| (h.clone(), 0));
    }
    let quod_expr::Node::Fn(d, f) = h.node() else { return None };
    match (d.args_of("Derivative")?, &f[..]) {
        ([k], [f]) if f.as_sym().is_some_and(|s| formal(s.name())) => Some((f.clone(), k.as_i64().filter(|k| (1..1000).contains(k))?)),
        _ => None,
    }
}
/// Does `h[...]` with `n` arguments have one value that depends on nothing but the arguments?
pub(crate) fn opaque(h: &Expr, n: usize) -> bool {
    formal_head(h).is_some_and(|(_, k)| k == 0 || n == 1)
        || h.as_sym().is_some_and(|s| VALUES.iter().any(|v| v.0 == s.name() && (v.1..=v.2).contains(&n)))
}
/// Is every part of `e` something with a definite meaning here: exact numbers, symbols that
/// stand for numbers, and known functions with the right number of arguments?
pub(crate) fn meaningful(e: &Expr) -> bool {
    match e.node() {
        quod_expr::Node::Fn(h, a) => {
            let known = h.is_sym("List") || opaque(h, a.len()) || h.as_sym().is_some_and(|s| REWRITTEN.iter().any(|v| v.0 == s.name() && (v.1..=v.2).contains(&a.len())));
            known && a.iter().all(meaningful)
        }
        quod_expr::Node::Sym(s) => number(s.name()),
        _ => e.as_rat().is_some(),
    }
}
