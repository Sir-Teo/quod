//! Whole numbers into primes: a search, whose answer the checker of the program proves.
use quod_area::{Area, Basis, Claim, Cx, Entry, Found, No, R};
use quod_expr::Expr;
use quod_num::Int;

pub const AREA: Area = Area::new("factors", "Factors of whole numbers", &[
    Entry::search("PrimeFactors[n: Integer] -> List", "the primes that multiply to n, with how often each occurs", factors, Claim::Whole("FactorInteger[n] == value"))
        .ask(&["prime (factors|factorization|factorisation) of {n}", "(factor|factorise|factorize) {n}"])
        .examples(&[("prime factors of 360", "{{2, 3}, {3, 2}, {5, 1}}"), ("factor 97", "{{97, 1}}"), ("PrimeFactors[0]", "refused every prime")])
        .cards(&[("How many different ones", "Length[#]")]),
]);
/// Trial division, which is enough to show how a search is written.
fn factors(cx: &mut Cx, a: &[Expr]) -> R<Found> {
    let Some(n) = a[0].as_int() else { return Ok(Found::Nothing) };
    if n.is_zero() {
        return cx.refuse(No::Undefined, "0 is divisible by every prime, so it has no factors in this sense");
    }
    let Some(mut m) = n.abs().to_i64().filter(|m| *m < 1 << 40) else { return cx.refuse(No::Unsupported, "Only numbers below 2^40 are factored here") };
    let mut v = vec![];
    if n.is_neg() || m == 1 {
        v.push((if n.is_neg() { -1 } else { 1 }, 1));
    }
    let mut p = 2;
    while p * p <= m {
        cx.spend(8)?;
        let mut k = 0;
        while m % p == 0 {
            (m, k) = (m / p, k + 1);
        }
        if k > 0 {
            v.push((p, k));
        }
        p += 1;
    }
    if m > 1 {
        v.push((m, 1));
    }
    Ok(Found::Answer(Expr::list(v.into_iter().map(|(p, k)| Expr::list(vec![Expr::int(Int::from(p)), Expr::from(k)])).collect()), Basis::Exact))
}
