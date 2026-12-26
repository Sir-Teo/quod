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
use quod_num::Int;

const FORMAT: &str = "proof/FORMAT.md of this program: ten rules, checked by quod-proof and a second time by proof/second/check.py";
const PRATT: &str = "V. R. Pratt, Every prime has a succinct certificate, SIAM Journal on Computing 4 (1975); proved from the axioms in the file";

/// A whole number as people write it, also as 2^127 - 1
fn number(e: &Expr) -> Option<Int> {
    if let Some(r) = e.as_rat() { return r.is_int().then(|| r.num().clone()) }
    match (e.head_name()?, e.args()) {
        ("Plus", a) => a.iter().map(number).try_fold(Int::from(0), |s, n| Some(&s + &n?)),
        ("Times", a) => a.iter().map(number).try_fold(Int::from(1), |s, n| Some(&s * &n?)),
        ("Power", [b, n]) => { let (b, n) = (number(b)?, n.as_i64().filter(|n| (0..=2000).contains(n))?); (b.bits() < 200).then(|| b.pow(n as u64)) }
        _ => None,
    }
}
fn read_number(t: &str) -> Option<Expr> {
    if !t.chars().all(|c| c.is_ascii_digit() || " +-*^()".contains(c)) || !t.contains(|c: char| c.is_ascii_digit()) { return None }
    number(&quod_expr::parse(t).ok()?).map(|n| Expr::rat(n.into()))
}
fn is_whole(e: &Expr) -> bool { e.as_rat().is_some_and(|r| r.is_int()) }
/// A statement about numbers alone is a calculation. These certificates are about formulas
fn about(cx: &mut Cx, what: &str, a: &[Expr]) -> R {
    if !a[0].any(&mut |t| t.as_sym().is_some_and(|s| s.to_string().chars().count() < 3)) { return cx.refuse(No::Input, "There is no letter in this formula") }
    made(cx, what, a)
}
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

pub const AREA: Area = Area::new("proofs", "Certificates", &[
    Entry::value("Certificate", "a result with its proof file: the sentence, the reasons and the file").formed(is_certificate).said(|e| e.args().first().and_then(|t| t.as_str().map(String::from)).unwrap_or_default()).samples(&[("Certificate[\"a\", {}, \"quod proof 1\"]", "Certificate[\"a\", {}, \"quod proof 1\"]")]),
    Entry::kind("WrittenNumber", "a whole number, also as a calculation: 97, 2^127 - 1", is_whole).read(read_number).samples(&[("97", "97"), ("2^7 - 1", "127")]),
    // ---------- whole numbers ----------
    Entry::run("PrimeCertificate[n: WrittenNumber] -> Certificate", "a proof that a number is prime, with the powers that show it", Exact, |cx, a| made(cx, "prime", a)).cite(PRATT)
        .ask(&["(primality|prime) (certificate|proof) (of|for) {n}", "(certificate|proof|proof file) (that|for) {n} is (prime|a prime|a prime number)", "pratt certificate (of|for) {n}", "prove that {n} is (prime|a prime|a prime number)", "certificate of primality (of|for) {n}", "(certificate|proof) (of the primality of|for the primality of) {n}"])
        .examples(&[("StringTake[Last[PrimeCertificate[97]], 12]", "\"quod proof 1\""), ("First[PrimeCertificate[97]]", "\"97 is prime\""), ("PrimeCertificate[91]", "refused 7 * 13"), ("First[PrimeCertificate[2^61 - 1]]", "\"2305843009213693951 is prime\""), ("PrimeCertificate[1]", "refused above 1")]),
    Entry::run("FactorCertificate[n: WrittenNumber] -> Certificate", "the prime factors of a number, with a proof for each of them", Exact, |cx, a| made(cx, "factors", a)).cite(PRATT)
        .ask(&["(prime factorization|prime factorisation|factorization|factorisation|prime factors) of {n} with (proof|certificate|a proof|a certificate)", "(certificate|proof) (of|for) the (prime factorization|prime factorisation|factorization|factorisation|prime factors) of {n}"])
        .examples(&[("StringTake[Last[FactorCertificate[360]], 12]", "\"quod proof 1\""), ("First[FactorCertificate[360]]", "\"360 = 2^3 * 3^2 * 5, and these factors are prime\""), ("FactorCertificate[0]", "refused no prime factors")]),
    Entry::run("GcdCertificate[a: WrittenNumber, b: WrittenNumber] -> Certificate", "the greatest common divisor as a combination of both numbers, which proves it", Exact, |cx, a| made(cx, "gcd", a)).cite("Euclid, Elements VII.2; the combination is Bezout's; proved from the axioms in the file")
        .ask(&["(gcd|greatest common divisor) of {a} and {b} with (proof|certificate|a proof|a certificate)", "(certificate|proof) (of|for) the (gcd|greatest common divisor) of {a} and {b}"])
        .examples(&[("StringTake[Last[GcdCertificate[12, 18]], 12]", "\"quod proof 1\""), ("First[GcdCertificate[12, 18]]", "\"6 is the greatest common divisor of 12 and 18, and 6 = (-1) * 12 + 1 * 18\""), ("GcdCertificate[0, 5]", "refused above 0")]),
    Entry::run("GcdClaimCertificate[g: WrittenNumber, a: WrittenNumber, b: WrittenNumber] -> Certificate", "a proof that a number is the greatest common divisor of two others", Exact, |cx, a| made(cx, "gcd is", a)).cite("Euclid, Elements VII.2; the combination is Bezout's; proved from the axioms in the file")
        .ask(&["(certificate|proof|prove|) that {g} is the (gcd|greatest common divisor) of {a} and {b}", "(certificate|proof|prove|) that the (gcd|greatest common divisor) of {a} and {b} is {g}"])
        .examples(&[("StringTake[Last[GcdClaimCertificate[6, 12, 18]], 12]", "\"quod proof 1\""), ("StringTake[First[GcdClaimCertificate[6, 12, 18]], 45]", "\"6 is the greatest common divisor of 12 and 18\""), ("GcdClaimCertificate[3, 12, 18]", "refused is false")]),
    // ---------- formulas ----------
    Entry::run("IdentityCertificate[a: Formula, b: Formula] -> Certificate", "a proof that two formulas are the same wherever both have a value", Exact, |cx, a| about(cx, "same", a)).cite(FORMAT)
        .ask(&["certificate that {a} (equals|is equal to|is the same as) {b}", "certificate for {a} equals {b}"])
        .examples(&[("StringTake[Last[IdentityCertificate[(a + b)^2, a^2 + 2 a b + b^2]], 12]", "\"quod proof 1\""), ("First[IdentityCertificate[(a + b)^2, a^2 + 2 a b + b^2]]", "\"for all numbers a and b: (a + b)^2 = a^2 + 2*a*b + b^2\""), ("IdentityCertificate[(a + b)^2, a^2 + b^2]", "refused false for a = 1")]),
    Entry::run("IdealCertificate[f: Formula, of: List] -> Certificate", "a polynomial written with other polynomials, so that it is 0 wherever they are", Exact, |cx, a| about(cx, "ideal", a)).cite("Buchberger's method finds it; the file has the finished equation")
        .ask(&["(certificate|proof) that {f} (is in|lies in|belongs to) the ideal (of|generated by) {of}", "write {f} as a combination of {of}"])
        .examples(&[("StringTake[Last[IdealCertificate[x^2 - 1, {x - 1}]], 12]", "\"quod proof 1\""), ("First[IdealCertificate[x^2 - 1, {x - 1}]]", "\"x^2 - 1 = (x + 1) (x - 1)\""), ("IdealCertificate[x + 1, {x^2, y}]", "refused left over")]),
    Entry::run("SquaresCertificate[f: Formula] -> Certificate", "a polynomial as a sum of squares, so that it is never below 0", Exact, |cx, a| about(cx, "squares", a)).cite(FORMAT)
        .ask(&["(write|express) {f} as a sum of squares", "{f} as a sum of squares", "sum of squares (certificate|decomposition) (of|for) {f}", "certificate that {f} is (never negative|never below 0|nonnegative|not negative)"])
        .examples(&[("StringTake[Last[SquaresCertificate[x^2 + 2 x + 5]], 12]", "\"quod proof 1\""), ("First[SquaresCertificate[x^2 + 2 x + 5]]", "\"x^2 + 2*x + 5 = (x + 1)^2 + 4\""), ("SquaresCertificate[x^2 - 3]", "refused below 0 for x")]),
    // ---------- limits ----------
    Entry::run("DerivativeCertificate[f: Formula, x: Variable] -> Certificate", "a derivative with a proof from the definition by a limit. For fractions of polynomials", Exact, derivative).cite("the definition with e and s; the rules for limits are proved in the file")
        .ask(&["(certificate|proof) (of|for) the derivative of {f}", "derivative of {f} with (proof|a proof|certificate|a certificate)", "prove the derivative of {f}"])
        .examples(&[("StringTake[Last[DerivativeCertificate[x^2, x]], 12]", "\"quod proof 1\""), ("First[DerivativeCertificate[x^2, x]]", "\"the derivative of x^2 is 2*x\""), ("DerivativeCertificate[Sin[x], x]", "refused cannot stand in a certificate")]),
    Entry::run("AntiderivativeCertificate[f: Formula, x: Variable] -> Certificate", "an antiderivative with a proof: it is differentiated by the definition", Exact, antiderivative).cite("the definition with e and s; the rules for limits are proved in the file")
        .ask(&["(certificate|proof) (of|for) the (antiderivative|integral|indefinite integral) of {f}", "(antiderivative|integral|indefinite integral) of {f} with (proof|a proof|certificate|a certificate)"])
        .examples(&[("StringTake[Last[AntiderivativeCertificate[x^2, x]], 12]", "\"quod proof 1\""), ("First[AntiderivativeCertificate[x^2, x]]", "\"the derivative of x^3/3 is x^2\""), ("AntiderivativeCertificate[1/x, x]", "refused cannot stand in a certificate")]),
    Entry::run("LimitCertificate[f: Formula, x: Variable, at: Number] -> Certificate", "the limit of a fraction of polynomials at a number, by the definition with e and s", Exact, |cx, a| about(cx, "limit", a)).cite("the definition with e and s; the rules for limits are proved in the file")
        .ask(&["(certificate|proof|epsilon delta proof|epsilon-delta proof) (of|for) the limit of {f} (at|as x approaches|as x goes to|as x tends to|as x ->) {at}", "limit of {f} (at|as x approaches|as x goes to|as x tends to|as x ->) {at} (with|by) (proof|a proof|a certificate|the definition|epsilon and delta|epsilon delta|epsilon-delta)"])
        .examples(&[("StringTake[Last[LimitCertificate[(x^2 - 4)/(x - 2), x, 2]], 12]", "\"quod proof 1\""), ("First[LimitCertificate[(x^2 - 4)/(x - 2), x, 2]]", "\"the limit of (x^2 - 4)/(x - 2) as x approaches 2 is 4\""), ("LimitCertificate[1/x, x, 0]", "refused grows without bound")]),
    Entry::run("DerivativeClaimCertificate[f: Formula, slope: Formula, x: Variable] -> Certificate", "a proof that one formula is the derivative of another one, and that this one is an antiderivative of it", Exact, |cx, a| made(cx, "derivative", a)).cite("the definition with e and s; the rules for limits are proved in the file")
        .ask(&["(prove|verify|certificate|proof|) that the derivative of {f} (is|equals|is equal to) {slope}", "(prove|verify|certificate|proof|) that {f} is an antiderivative of {slope}"])
        .examples(&[("StringTake[Last[DerivativeClaimCertificate[x^3, 3 x^2, x]], 12]", "\"quod proof 1\""), ("First[DerivativeClaimCertificate[x^3, 3 x^2, x]]", "\"the derivative of x^3 is 3*x^2\""), ("DerivativeClaimCertificate[x^3, 2 x^2, x]", "refused is not 2*x^2")]),
    Entry::run("LimitClaimCertificate[f: Formula, x: Variable, at: Number, value: Number] -> Certificate", "a proof that a limit has the value that somebody says", Exact, |cx, a| about(cx, "limit", a)).cite("the definition with e and s; the rules for limits are proved in the file")
        .ask(&["(prove|verify|certificate|proof|) that the limit of {f} (at|as x approaches|as x goes to|as x tends to|as x ->) {at} (is|equals|is equal to) {value}"])
        .examples(&[("StringTake[Last[LimitClaimCertificate[(x^2 - 4)/(x - 2), x, 2, 4]], 12]", "\"quod proof 1\""), ("First[LimitClaimCertificate[(x^2 - 4)/(x - 2), x, 2, 4]]", "\"the limit of (x^2 - 4)/(x - 2) as x approaches 2 is 4\""), ("LimitClaimCertificate[x^2, x, 3, 8]", "refused is 9 and not 8")]),
    Entry::run("SumCertificate[f: Formula, k: Variable, from: Integer = 1, n: Variable = n] -> Certificate", "a formula for a sum up to n, proved by going from n to n + 1", Exact, sum).cite(FORMAT)
        .ask(&["sum of {f} with (proof|a proof|certificate|a certificate)", "(certificate|proof) (of|for) the sum of {f}"])
        .examples(&[("StringTake[Last[SumCertificate[k^2, k]], 12]", "\"quod proof 1\""), ("StringTake[First[SumCertificate[k^2, k]], 30]", "\"for every natural number n: if\""), ("SumCertificate[k^2, k, 1, k]", "refused up to a letter")]),
    // ---------- the files ----------
    Entry::run("ProofFile[certificate: Certificate] -> Text", "the proof file of a certificate", Exact, |_, a| Ok(Out::Done(a[0].args()[2].clone()))).cite(FORMAT)
        .examples(&[("StringLength[ProofFile[IdentityCertificate[a + b, b + a]]]", "141")]),
    Entry::run("LeanFile[certificate: Certificate] -> Text", "a certificate as a file for Lean 4, a proof checker of other people", Exact, |cx, a| made(cx, "lean", &a[0].args()[2..])).cite("written step by step from the proof file; read by Lean 4 in the tests")
        .examples(&[("StringTake[LeanFile[IdentityCertificate[a + b, b + a]], {-9, -2}]", "\"uodProof\"")]),
    Entry::run("CheckProofFile[file: Text] -> Text", "what the checker says about a proof file: the sentence that it proves, or the line in which it is wrong", Exact, |cx, a| made(cx, "check", a)).cite(FORMAT)
        .examples(&[("StringLength[CheckProofFile[ProofFile[IdentityCertificate[a + b, b + a]]]]", "68"), ("StringTake[CheckProofFile[\"nothing\"], 7]", "\"REFUSED\""), ("StringTake[CheckProofFile[ProofFile[IdentityCertificate[(a + b)^2, a^2 + 2 a b + b^2]]], 6]", "\"PROVED\"")]),
]);
