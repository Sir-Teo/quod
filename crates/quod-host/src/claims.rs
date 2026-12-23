//! Does what a search found answer the question? The area names the claim, the checker of the program decides it.
use quod_check::{self as check, Proof};
use quod_expr::Expr;

/// A proof of `claim`, in which the value stands already, if it has one of the shapes that the checker knows. A new shape
/// is added here, once for all areas.
pub fn prove(claim: &Expr) -> Option<Proof> {
    let [a, b] = claim.args_of("Equal")? else { return None };
    match (a.head_name(), a.args()) {
        (Some("D"), [f, x]) if x.as_sym().is_some() => check::derivative(f, x, b),
        // Only a list of pairs is a factorisation: the parts of anything else would look like the empty product
        (Some("FactorInteger"), [n]) if b.is_list() && !b.is_empty() => {
            let f = b.args().iter().map(|p| match p.args() {
                [q, k] if p.is_list() => Some((q.as_int()?.clone(), u32::try_from(k.as_i64()?).ok()?)),
                _ => None,
            }).collect::<Option<Vec<_>>>()?;
            check::factorization(n.as_int()?, &f)
        }
        (Some("PrimeQ"), [n]) => check::primality(n.as_int()?).filter(|p| b.is_sym(if p.0 { "True" } else { "False" })).map(|p| p.1),
        _ => check::equal(a, b),
    }
}
