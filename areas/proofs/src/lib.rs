//! Certificates: a result with a file that shows it, which a small separate program checks. Primes, factorisations, greatest
//! common divisors, identities, derivatives, antiderivatives, limits, sums, ideals and sums of squares.
//!
//! Typical questions: certificate for 2^127 - 1 is prime | certificate that 6 is the gcd of 12 and 18 | proof that the
//! derivative of 1/x is -1/x^2 | sum of k^2 with proof | write x^2 + 2x + 5 as a sum of squares | certificate for the limit of
//! (x^2 - 4)/(x - 2) at 2
//! Truth: `quod-proof` reads every file before it is given out; a second checker in Python and Lean 4 read them in the tests
//! Traps: a condition such as "x is not 0" stands in the statement itself; a certificate that is not found says nothing about the
//! truth; the checker has no sine, exponential function or logarithm, so formulas with them are refused
//! Later: inequalities with several letters by regions, factors of polynomials that cannot be split further, the steps of a page
//! as a file
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Exact, Cx, Entry, No, Out, R};
use quod_expr::Expr;

const FORMAT: &str = "proof/FORMAT.md of this program: ten rules, checked by quod-proof and a second time by proof/second/check.py";
const PRATT: &str = "V. R. Pratt, Every prime has a succinct certificate, SIAM Journal on Computing 4 (1975); proved from the axioms in the file";

/// Asks for a certificate. What is no proof is refused by the checker and never comes here
fn made(cx: &mut Cx, what: &str, things: &[Expr]) -> R {
    let e = Expr::call("List", [Expr::str(what)].into_iter().chain(things.iter().cloned()).collect());
    Ok(Out::Done(cx.certify(&e)?))
}
fn is_certificate(e: &Expr) -> bool { e.head_name() == Some("Certificate") && e.args().len() == 3 && e.args()[0].as_str().is_some() && e.args()[2].as_str().is_some() }
/// The function for which this is the slope, as the program finds it. The checker looks at it again
fn antiderivative(cx: &mut Cx, a: &[Expr]) -> R {
    let f = cx.value(&Expr::call("Integrate", vec![a[0].clone(), a[1].clone()]))?;
    made(cx, "derivative", &[f, a[0].clone(), a[1].clone()])
}
fn derivative(cx: &mut Cx, a: &[Expr]) -> R {
    let f = cx.value(&Expr::call("D", vec![a[0].clone(), a[1].clone()]))?;
    made(cx, "derivative", &[a[0].clone(), f, a[1].clone()])
}
fn sum(cx: &mut Cx, a: &[Expr]) -> R {
    let [f, k, from, n] = [0, 1, 2, 3].map(|k| a[k].clone());
    if n.as_sym().is_none() || k.as_sym() == n.as_sym() { return cx.refuse(No::Input, "The sum has to go up to a letter, such as n") }
    let s = cx.value(&Expr::call("Sum", vec![f.clone(), Expr::call("List", vec![k.clone(), from.clone(), n.clone()])]))?;
    made(cx, "sum", &[f, k, Expr::call("List", vec![from, n]), s])
}
fn text(cx: &mut Cx, a: &[Expr], k: usize) -> R {
    if !is_certificate(&a[0]) { return cx.refuse(No::Input, "This is no certificate") }
    Ok(Out::Done(a[0].args()[k].clone()))
}

pub const AREA: Area = Area::new("proofs", "Certificates", &[
    Entry::kind("Certificate", "a result with its proof file", is_certificate).said(|e| e.args().first().and_then(|t| t.as_str().map(String::from)).unwrap_or_default()),
    // ---------- whole numbers ----------
    Entry::run("PrimeCertificate[n: Integer] -> Certificate", "a proof that a number is prime, with the powers that show it", Exact, |cx, a| made(cx, "prime", a)).cite(PRATT)
        .ask(&["(primality|prime) (certificate|proof) (of|for) {n}", "(certificate|proof|proof file) (that|for) {n} is (prime|a prime|a prime number)", "pratt certificate (of|for) {n}", "prove that {n} is (prime|a prime|a prime number)", "certificate of primality (of|for) {n}"])
        .examples(&[("First[PrimeCertificate[97]]", "\"97 is prime\""), ("PrimeCertificate[91]", "refused 7 * 13"), ("First[PrimeCertificate[2^61 - 1]]", "\"2305843009213693951 is prime\""), ("PrimeCertificate[1]", "refused above 1")]),
    Entry::run("FactorCertificate[n: Integer] -> Certificate", "the prime factors of a number, with a proof for each of them", Exact, |cx, a| made(cx, "factors", a)).cite(PRATT)
        .ask(&["(prime factorization|prime factorisation|factorization|factorisation|prime factors) of {n} with (proof|certificate|a proof|a certificate)", "(certificate|proof) (of|for) the (prime factorization|prime factorisation|factorization|factorisation|prime factors) of {n}"])
        .examples(&[("First[FactorCertificate[360]]", "\"360 = 2^3 * 3^2 * 5, and these factors are prime\""), ("FactorCertificate[0]", "refused no prime factors")]),
    Entry::run("GcdCertificate[a: Integer, b: Integer] -> Certificate", "the greatest common divisor as a combination of both numbers, which proves it", Exact, |cx, a| made(cx, "gcd", a)).cite("Euclid, Elements VII.2; the combination is Bezout's; proved from the axioms in the file")
        .ask(&["(gcd|greatest common divisor) of {a} and {b} with (proof|certificate|a proof|a certificate)", "(certificate|proof) (of|for) the (gcd|greatest common divisor) of {a} and {b}"])
        .examples(&[("First[GcdCertificate[12, 18]]", "\"6 is the greatest common divisor of 12 and 18, and 6 = (-1) * 12 + 1 * 18\""), ("GcdCertificate[0, 5]", "refused above 0")]),
    // ---------- formulas ----------
    Entry::run("IdentityCertificate[a: Formula, b: Formula] -> Certificate", "a proof that two formulas are the same wherever both have a value", Exact, |cx, a| made(cx, "same", a)).cite(FORMAT)
        .ask(&["certificate that {a} (equals|is equal to|is the same as) {b}", "certificate for {a} equals {b}"])
        .examples(&[("Length[IdentityCertificate[(a + b)^2, a^2 + 2 a b + b^2]]", "3"), ("IdentityCertificate[(a + b)^2, a^2 + b^2]", "refused false for a = 1")]),
    Entry::run("IdealCertificate[f: Formula, of: List] -> Certificate", "a polynomial written with other polynomials, so that it is 0 wherever they are", Exact, |cx, a| made(cx, "ideal", a)).cite("Buchberger's method finds it; the file has the finished equation")
        .ask(&["(certificate|proof) that {f} (is in|lies in|belongs to) the ideal (of|generated by) {of}", "write {f} as a combination of {of}"])
        .examples(&[("First[IdealCertificate[x^2 - 1, {x - 1}]]", "\"x^2 - 1 = (x + 1) (x - 1)\""), ("IdealCertificate[x + 1, {x^2, y}]", "refused left over")]),
    Entry::run("SquaresCertificate[f: Formula] -> Certificate", "a polynomial as a sum of squares, so that it is never below 0", Exact, |cx, a| made(cx, "squares", a)).cite(FORMAT)
        .ask(&["(write|express) {f} as a sum of squares", "{f} as a sum of squares", "sum of squares (certificate|decomposition) (of|for) {f}", "certificate that {f} is (never negative|never below 0|nonnegative|not negative)"])
        .examples(&[("First[SquaresCertificate[x^2 + 2 x + 5]]", "\"x^2 + 2*x + 5 = (x + 1)^2 + 4\""), ("SquaresCertificate[x^2 - 3]", "refused below 0 for x")]),
    // ---------- limits ----------
    Entry::run("DerivativeCertificate[f: Formula, x: Variable] -> Certificate", "a derivative with a proof from the definition by a limit. For fractions of polynomials", Exact, derivative).cite("the definition with e and s; the rules for limits are proved in the file")
        .ask(&["(certificate|proof) (of|for) the derivative of {f}", "derivative of {f} (with|by|from) (proof|a proof|certificate|a certificate|first principles|the definition)", "prove the derivative of {f}"])
        .examples(&[("First[DerivativeCertificate[x^2, x]]", "\"the derivative of x^2 is 2*x\""), ("DerivativeCertificate[Sin[x], x]", "refused cannot stand in a certificate")]),
    Entry::run("AntiderivativeCertificate[f: Formula, x: Variable] -> Certificate", "an antiderivative with a proof: it is differentiated by the definition", Exact, antiderivative).cite("the definition with e and s; the rules for limits are proved in the file")
        .ask(&["(certificate|proof) (of|for) the (antiderivative|integral|indefinite integral) of {f}", "(antiderivative|integral|indefinite integral) of {f} with (proof|a proof|certificate|a certificate)"])
        .examples(&[("Length[AntiderivativeCertificate[x^2, x]]", "3"), ("AntiderivativeCertificate[1/x, x]", "refused cannot stand in a certificate")]),
    Entry::run("LimitCertificate[f: Formula, x: Variable, at: Number] -> Certificate", "the limit of a fraction of polynomials at a number, by the definition with e and s", Exact, |cx, a| made(cx, "limit", a)).cite("the definition with e and s; the rules for limits are proved in the file")
        .ask(&["(certificate|proof|epsilon delta proof|epsilon-delta proof) (of|for) the limit of {f} (at|as x approaches|as x goes to|as x tends to|as x ->) {at}", "limit of {f} (at|as x approaches|as x goes to|as x tends to|as x ->) {at} (with|by) (proof|a proof|a certificate|the definition|epsilon and delta|epsilon delta|epsilon-delta)"])
        .examples(&[("First[LimitCertificate[(x^2 - 4)/(x - 2), x, 2]]", "\"the limit of (x^2 - 4)/(x - 2) as x approaches 2 is 4\""), ("LimitCertificate[1/x, x, 0]", "refused grows without bound")]),
    Entry::run("SumCertificate[f: Formula, k: Variable, from: Integer = 1, n: Variable = n] -> Certificate", "a formula for a sum up to n, proved by going from n to n + 1", Exact, sum).cite(FORMAT)
        .ask(&["sum of {f} with (proof|a proof|certificate|a certificate)", "(certificate|proof) (of|for) the sum of {f}"])
        .examples(&[("Length[SumCertificate[k^2, k]]", "3"), ("SumCertificate[k^2, k, 1, k]", "refused up to a letter")]),
    // ---------- the files ----------
    Entry::run("ProofFile[certificate: Certificate] -> Text", "the proof file of a certificate", Exact, |cx, a| text(cx, a, 2)).cite(FORMAT)
        .examples(&[("StringLength[ProofFile[IdentityCertificate[a + b, b + a]]] > 50", "True"), ("ProofFile[Certificate[1, 2, 3]]", "refused certificate")]),
    Entry::run("LeanFile[certificate: Certificate] -> Text", "a certificate as a file for Lean 4, a proof checker of other people", Exact, |cx, a| { if !is_certificate(&a[0]) { return cx.refuse(No::Input, "This is no certificate") } made(cx, "lean", &a[0].args()[2..]) }).cite("written step by step from the proof file; read by Lean 4 in the tests")
        .examples(&[("StringContainsQ[LeanFile[IdentityCertificate[a + b, b + a]], \"theorem\"]", "True")]),
    Entry::run("CheckProofFile[file: Text] -> Text", "what the checker says about a proof file: the sentence that it proves, or the line in which it is wrong", Exact, |cx, a| made(cx, "check", a)).cite(FORMAT)
        .examples(&[("StringTake[CheckProofFile[\"nothing\"], 7]", "\"REFUSED\""), ("StringTake[CheckProofFile[ProofFile[IdentityCertificate[a + b, b + a]]], 6]", "\"PROVED\"")]),
]);
