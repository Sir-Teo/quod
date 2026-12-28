//! Certificates: a result with a file that shows it, which a small separate program checks. Primes, factorisations, greatest
//! common divisors, identities, derivatives, antiderivatives, limits, sums, ideals and sums of squares, balances with interest,
//! chances of at least one success, shared birthdays and means, the only solutions of equations, statements that are always true.
//!
//! Typical questions: solve x + y = 3 and x - y = 1 with proof | proof that p -> q is equivalent to not q -> not p |
//! proof that 1000 at 5% for 10 years is 1628.89 | prove the birthday problem | mean of 2, 4 and 9 with proof |
//! certificate for 2^127 - 1 is prime | certificate that 6 is the gcd of 12 and 18 | proof that the
//! derivative of 1/x is -1/x^2 | sum of k^2 with proof | write x^2 + 2x + 5 as a sum of squares | certificate for the limit of
//! (x^2 - 4)/(x - 2) at 2
//! Truth: `quod-proof` reads every file before it is given out; a second checker in Python and Lean 4 read them in the tests
//! Traps: a condition such as "x is not 0" stands in the statement itself; a certificate that is not found says nothing about the
//! truth; certificates for formulas are for fractions of polynomials, and formulas with sines, exponentials or logarithms are refused;
//! what a file about interest or chance supposes stands in its first note
//! Later: inequalities with several letters by regions, factors of polynomials that cannot be split further, the steps of a page
//! as a file
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Exact, Cx, Entry, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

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

const STEPS: &str = "the rule from one step to the next stands in the file as a condition, and every step is worked out in fractions; proof/FORMAT.md of this program";
/// 1000, $1,000, 1000 dollars. The file is about the number alone
fn amount(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace(',', "");
    let t = t.trim_start_matches(['$', '€', '£']).trim_end_matches(['$', '€', '£']);
    let t = [" dollars", " euros", " euro", " pounds", " usd", " eur", " gbp"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t).trim();
    if !t.starts_with(|c: char| c.is_ascii_digit()) || !t.chars().all(|c| c.is_ascii_digit() || c == '.') { return None }
    Rat::parse(t).map(Expr::rat)
}
fn is_amount(e: &Expr) -> bool { exact(e).is_some_and(|r| !r.is_neg()) }
/// 0.05 in a call means 5/100, as it is written
fn exact(e: &Expr) -> Option<Rat> { e.as_rat().or_else(|| if e.is_number() { Rat::parse(&e.to_string()) } else { None }) }
/// 5% and 0.05 are the same rate
fn part(e: &Expr) -> Option<Rat> {
    let r = match (e.head_name(), e.args()) { (Some("Quantity"), [n, u]) if u.as_str() == Some("%") => &exact(n)? * &Rat::frac(1, 100), _ => exact(e)? };
    (!r.is_neg() && r <= Rat::one()).then_some(r)
}
fn rate(t: &str) -> Option<Expr> {
    let t = t.trim();
    let n = ["%", " percent", " per cent"].iter().find_map(|w| t.strip_suffix(w))?;
    part(&Expr::rat(&Rat::parse(n.trim())? * &Rat::frac(1, 100))).map(Expr::rat)
}
fn said_rate(e: &Expr) -> String { part(e).map(|r| { let p = &r * &100.into(); if p.is_int() { format!("{p}%") } else { format!("{}%", p.to_f64()) } }).unwrap_or_default() }
fn balance(cx: &mut Cx, a: &[Expr], more: &[Expr]) -> R {
    let Some(r) = part(&a[1]) else { return cx.refuse(No::Input, "A rate is a part of a whole, such as 5%") };
    made(cx, "balance", &[&[a[0].clone(), Expr::rat(r), a[2].clone()], more].concat())
}
/// A file has a few lines for every step
fn is_steps(e: &Expr) -> bool { e.as_i64().is_some_and(|n| (1..=120).contains(&n)) }
fn numbers(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches('{').trim_end_matches('}').replace(" and ", ", ");
    let v = t.split(',').map(str::trim).filter(|w| !w.is_empty()).map(|w| { let (sign, w) = w.strip_prefix('-').map_or((1, w), |w| (-1, w)); amount(w)?.as_rat().map(|r| Expr::rat(&r * &sign.into())) }).collect::<Option<Vec<_>>>()?;
    (v.len() > 1).then(|| Expr::call("List", v))
}
fn is_numbers(e: &Expr) -> bool { e.head_name() == Some("List") && e.args().len() > 1 && e.args().iter().all(|x| exact(x).is_some()) }

// ---------- equations ----------
/// `x + y = 3 and x - y = 1`: equations between formulas with letters
fn equations(t: &str) -> Option<Expr> {
    let v = t.trim().trim_start_matches('{').trim_end_matches('}').replace(" and ", ", ").split(',').map(str::trim).filter(|p| !p.is_empty()).map(|p| {
        let (a, b) = p.split_once('=').filter(|(a, b)| !a.ends_with(['<', '>', '!']) && !b.contains('='))?;
        Some(Expr::call("Equal", vec![quod_expr::parse_math(a.trim()).ok()?, quod_expr::parse_math(b.trim()).ok()?]))
    }).collect::<Option<Vec<_>>>()?;
    Some(Expr::call("List", v)).filter(is_equations)
}
fn unknowns(e: &Expr) -> Vec<Expr> {
    let mut v: Vec<Expr> = vec![];
    e.any(&mut |t| { if t.as_sym().is_some_and(|s| s.to_string().chars().count() == 1 && !["E", "I"].contains(&s.name())) && !v.contains(t) { v.push(t.clone()); } false });
    v.sort_by_key(|x| x.to_string());
    v
}
fn is_equations(e: &Expr) -> bool { e.head_name() == Some("List") && (1..=6).contains(&e.args().len()) && e.args().iter().all(|q| q.args_of("Equal").is_some_and(|a| a.len() == 2)) && (1..=6).contains(&unknowns(e).len()) }
/// `x = 2 or x = 3`, `x = 2 and y = 1`: each solution as its equations. `x = 2 and x = -2` are two solutions as well
fn claimed(t: &str) -> Option<Expr> {
    let v = t.split(" or ").map(equations).collect::<Option<Vec<_>>>()?;
    let v = match &v[..] { [one] if one.args().len() > 1 && one.args().iter().all(|q| q.args()[0] == one.args()[0].args()[0]) => one.args().iter().map(|q| Expr::call("List", vec![q.clone()])).collect(), _ => v };
    Some(Expr::call("List", v)).filter(is_claimed)
}
fn is_values(e: &Expr) -> bool { is_equations(e) && e.args().iter().enumerate().all(|(k, q)| q.args()[0].as_sym().is_some() && q.args()[1].as_rat().is_some() && !e.args()[..k].iter().any(|o| o.args()[0] == q.args()[0])) }
fn is_claimed(e: &Expr) -> bool { e.head_name() == Some("List") && !e.args().is_empty() && e.args().iter().all(is_values) }
/// {{x -> 2, y -> 1}} or {{x == 2, y == 1}} as the values of these letters
fn values(solved: &Expr, letters: &[Expr]) -> Option<Expr> {
    let one = |s: &Expr| letters.iter().map(|x| s.args().iter().find(|r| matches!(r.head_name(), Some("Rule" | "Equal")) && r.args()[0] == *x).map(|r| r.args()[1].clone())).collect::<Option<Vec<_>>>().map(|v| Expr::call("List", v));
    (solved.head_name() == Some("List")).then(|| solved.args().iter().map(one).collect::<Option<Vec<_>>>())?.map(|v| Expr::call("List", v))
}
fn solutions(cx: &mut Cx, a: &[Expr]) -> R {
    let letters = unknowns(&a[0]);
    let solved = match a.get(1) { Some(s) => s.clone(), None => cx.value(&Expr::call("Solve", vec![a[0].clone(), Expr::call("List", letters.clone()), Expr::sym("Reals")]))? };
    let Some(v) = values(&solved, &letters) else { return cx.refuse(No::Input, "A certificate needs a value for every letter, and only so many solutions") };
    made(cx, "solutions", &[a[0].clone(), Expr::call("List", letters), v])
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
    // ---------- equations, statements ----------
    Entry::kind("PlainEquations", "one or more equations between formulas: x + y = 3 and x - y = 1", is_equations).read(equations).samples(&[("x + y = 3 and x - y = 1", "{x + y == 3, x - y == 1}"), ("x^2 = 4", "{x^2 == 4}")]),
    Entry::kind("ClaimedSolutions", "values for letters: x = 2 and y = 1, or x = 2 or x = 3", is_claimed).read(claimed).samples(&[("x = 2 or x = 3", "{{x == 2}, {x == 3}}"), ("x = 2 and y = 1", "{{x == 2, y == 1}}"), ("x = 2 and x = -2", "{{x == 2}, {x == -2}}")]),
    Entry::run("SolutionCertificate[equations: PlainEquations] -> Certificate", "the solutions of equations among the real numbers, with a proof that they fit and that there are no others. For solutions that are fractions", Exact, solutions).cite(FORMAT)
        .ask(&["solve {equations} with (proof|a proof|certificate|a certificate)", "(certificate|proof) (of|for) the (solution|solutions) of {equations}", "(solution|solutions) of {equations} with (proof|a proof|certificate|a certificate)"])
        .examples(&[("StringTake[Last[SolutionCertificate[{x + y == 3, x - y == 1}]], 12]", "\"quod proof 1\""), ("First[SolutionCertificate[{x^2 - 5 x + 6 == 0}]]", "\"for every number x: x^2 - 5*x + 6 = 0 if and only if (x = 2 or x = 3)\""), ("SolutionCertificate[{x^2 == 2}]", "refused fractions")]),
    Entry::run("SolutionClaimCertificate[equations: PlainEquations, claimed: ClaimedSolutions] -> Certificate", "a proof that equations have the solutions that somebody says and no others", Exact, solutions).cite(FORMAT)
        .ask(&["(prove|certificate|proof) that {claimed} is the only solution (of|to) {equations}", "(prove|certificate|proof) that {claimed} are the only solutions (of|to) {equations}", "(prove|certificate|proof) that {equations} has (only|exactly) the (solution|solutions) {claimed}"])
        .examples(&[("StringTake[Last[SolutionClaimCertificate[{x + y == 3, x - y == 1}, {{x == 2, y == 1}}]], 12]", "\"quod proof 1\""), ("SolutionClaimCertificate[{x^2 == 4}, {{x == 2}}]", "refused false for x = -2"), ("SolutionClaimCertificate[{(x^2 - 1)/(x - 1) == 2}, {{x == 1}}]", "refused no value")]),
    Entry::run("StatementCertificate[s: Text] -> Certificate", "a proof of a statement in words and signs, as the page of proofs reads it", Exact, |cx, a| made(cx, "says", a)).cite(FORMAT)
        .examples(&[("StringTake[Last[StatementCertificate[\"n^3 - n is divisible by 6 for every integer n\"]], 12]", "\"quod proof 1\""), ("StatementCertificate[\"x^2 > x for all real x\"]", "refused false")]),
    Entry::run("TautologyCertificate[s: SureStatement] -> Certificate", "a proof that a statement of letters is true whatever the letters stand for", Exact, |cx, a| made(cx, "always true", a)).cite(FORMAT)
        .ask(&["(certificate|proof|prove) that {s} is (a tautology|always true)", "(certificate|proof) for the tautology {s}"])
        .examples(&[("StringTake[Last[TautologyCertificate[p || !p]], 12]", "\"quod proof 1\""), ("First[TautologyCertificate[p || !p]]", "\"whatever p stands for: p or not p\""), ("TautologyCertificate[p || q]", "refused false for p false and q false")]),
    Entry::means("EquivalenceCertificate[a: SureStatement, b: SureStatement] -> Certificate", "a proof that two statements of letters are true in the same cases", "TautologyCertificate[Equivalent[a, b]]").cite(FORMAT)
        .ask(&["(certificate|proof|prove) that {a} is (equivalent to|the same as|logically equivalent to) {b}", "(certificate|proof) that {a} and {b} are (equivalent|logically equivalent)"])
        .examples(&[("StringTake[Last[EquivalenceCertificate[Implies[p, q], Implies[!q, !p]]], 12]", "\"quod proof 1\"")]),
    // ---------- money, chance, means ----------
    Entry::kind("PlainAmount", "a sum of money or a plain number: 1000, $1,000, 1000 euros", is_amount).read(amount).samples(&[("$1,000", "1000"), ("12.50", "25/2")]),
    Entry::kind("YearlyRate", "interest for a year: 5%, 3.5 percent; in a call also 0.05", |e| part(e).is_some()).read(rate).said(said_rate).samples(&[("5%", "1/20"), ("2.5 percent", "1/40")]),
    Entry::kind("StepCount", "how many years, tries or people: 1 to 120", is_steps).read(|t| t.trim().parse::<i64>().ok().map(Expr::from).filter(is_steps)).samples(&[("10", "10"), ("4", "4")]),
    Entry::kind("PlainNumbers", "at least two plain numbers: 2, 4 and 9", is_numbers).read(numbers).samples(&[("2, 4 and 9", "{2, 4, 9}"), ("1, 2.5", "{1, 5/2}")]),
    Entry::run("BalanceCertificate[amount: PlainAmount, rate: YearlyRate, years: StepCount, paid: Number = 0] -> Certificate", "a balance with interest once a year, worked out year by year, with a proof. What is paid in comes at the end of every year; below 0 it is taken out", Exact, |cx, a| balance(cx, a, &a[3..])).cite(STEPS)
        .ask(&["(certificate|proof) (of|for) {amount} at {rate} [(interest|compound interest)] [a year] for {years} years", "{amount} at {rate} [(interest|compound interest)] [a year] for {years} years with (proof|a proof|certificate|a certificate)", "compound interest on {amount} at {rate} for {years} years with (proof|a proof|certificate|a certificate)"])
        .examples(&[("StringTake[Last[BalanceCertificate[1000, 1/20, 3]], 12]", "\"quod proof 1\""), ("First[BalanceCertificate[1000, 1/20, 3]]", "\"1000 at 5% a year is 1157.625 after 3 years\""), ("First[BalanceCertificate[1000, 0.05, 2, -100]]", "\"1000 at 5% a year, with 100 taken out at the end of every year, is 897.5 after 2 years\""), ("BalanceCertificate[1000, 0.05, 121]", "refused 1 to 120")]),
    Entry::run("BalanceClaimCertificate[amount: PlainAmount, rate: YearlyRate, years: StepCount, claimed: PlainAmount] -> Certificate", "a proof that a balance with interest is what somebody says, to the decimals that are given", Exact, |cx, a| balance(cx, a, &[Expr::from(0), a[3].clone()])).cite(STEPS)
        .ask(&["(prove|verify|certificate|proof) that {amount} at {rate} [(interest|compound interest)] [a year] (for|after) {years} years (is|gives|grows to|becomes|makes) {claimed}"])
        .examples(&[("StringTake[Last[BalanceClaimCertificate[1000, 0.05, 10, 1628.89]], 12]", "\"quod proof 1\""), ("First[BalanceClaimCertificate[1000, 0.05, 10, 1628.89]]", "\"1000 at 5% a year is about 1628.89 after 10 years\""), ("BalanceClaimCertificate[1000, 0.05, 10, 1500]", "refused is about 1628.89")]),
    Entry::run("AtLeastOnceCertificate[p: Share, n: StepCount] -> Certificate", "the chance of at least one success in a row of tries that have nothing to do with each other, with a proof", Exact, |cx, a| made(cx, "at least once", a)).cite(STEPS)
        .ask(&["(certificate|proof) (of|for) the (chance|probability) of at least one success in {n} tries with [a] [(chance|probability)] {p} [each]", "(chance|probability) of at least one success in {n} tries with [a] [(chance|probability)] {p} [each] with (proof|a proof)"])
        .examples(&[("StringTake[Last[AtLeastOnceCertificate[1/6, 4]], 12]", "\"quod proof 1\""), ("First[AtLeastOnceCertificate[1/6, 4]]", "\"the chance of at least one success in 4 tries with the chance 1/6 each is 671/1296\""), ("AtLeastOnceCertificate[1/6, 0]", "refused 1 to 120")]),
    Entry::means("SixCertificate[n: StepCount] -> Certificate", "the chance of at least one six in some rolls of a die, with a proof", "AtLeastOnceCertificate[1/6, n]").taken("The die is fair: every side has the chance 1/6.").cite(STEPS)
        .ask(&["(certificate|proof|prove) (of|for|) the (chance|probability) of at least one (six|6) in {n} (rolls|throws|rolls of a die|throws of a die|dice rolls)", "(chance|probability) of at least one (six|6) in {n} (rolls|throws|rolls of a die|throws of a die|dice rolls) with (proof|a proof|certificate|a certificate)"])
        .examples(&[("StringTake[Last[SixCertificate[4]], 12]", "\"quod proof 1\""), ("StringTake[First[SixCertificate[4]], -8]", "\"671/1296\"")]),
    Entry::run("BirthdayCertificate[n: StepCount = 23] -> Certificate", "the chance that some people share a birthday, with a proof", Exact, |cx, a| made(cx, "birthdays", a)).taken("365 days, all equally likely.").cite(STEPS)
        .ask(&["(prove|proof of|certificate for) the birthday (problem|paradox) [for {n} people]", "(proof|certificate) (of|for) the (chance|probability) that {n} people share a birthday"])
        .examples(&[("StringTake[Last[BirthdayCertificate[]], 12]", "\"quod proof 1\""), ("First[BirthdayCertificate[23]]", "\"the chance that at least two of 23 people share a birthday is about 0.507297, and that is more than one half\""), ("First[BirthdayCertificate[2]]", "\"the chance that at least two of 2 people share a birthday is 1/365\""), ("BirthdayCertificate[0]", "refused 1 to 120")]),
    Entry::run("MeanCertificate[list: PlainNumbers] -> Certificate", "the mean of some numbers, with a proof that the differences from it add up to 0 and that their squares are smallest together", Exact, |cx, a| made(cx, "mean", a)).cite(FORMAT)
        .ask(&["(mean|average) of {list} with (proof|a proof|certificate|a certificate)", "(certificate|proof) (of|for) the (mean|average) of {list}"])
        .examples(&[("StringTake[Last[MeanCertificate[{2, 4, 9}]], 12]", "\"quod proof 1\""), ("First[MeanCertificate[{2, 4, 9}]]", "\"the mean of 2, 4, 9 is 5\"")]),
    Entry::run("MeanClaimCertificate[list: PlainNumbers, claimed: PlainAmount] -> Certificate", "a proof that the mean of some numbers is what somebody says", Exact, |cx, a| made(cx, "mean", a)).cite(FORMAT)
        .ask(&["(prove|verify|certificate|proof) that the (mean|average) of {list} is {claimed}"])
        .examples(&[("StringTake[Last[MeanClaimCertificate[{2, 4, 9}, 5]], 12]", "\"quod proof 1\""), ("First[MeanClaimCertificate[{2, 4, 9}, 5]]", "\"the mean of 2, 4, 9 is 5\""), ("MeanClaimCertificate[{2, 4, 9}, 6]", "refused is 5")]),
    // ---------- the files ----------
    Entry::run("ProofFile[certificate: Certificate] -> Text", "the proof file of a certificate", Exact, |_, a| Ok(Out::Done(a[0].args()[2].clone()))).cite(FORMAT)
        .examples(&[("StringLength[ProofFile[IdentityCertificate[a + b, b + a]]]", "141")]),
    Entry::run("LeanFile[certificate: Certificate] -> Text", "a certificate as a file for Lean 4, a proof checker of other people", Exact, |cx, a| made(cx, "lean", &a[0].args()[2..])).cite("written step by step from the proof file; read by Lean 4 in the tests")
        .examples(&[("StringTake[LeanFile[IdentityCertificate[a + b, b + a]], {-9, -2}]", "\"uodProof\"")]),
    Entry::run("CheckProofFile[file: Text] -> Text", "what the checker says about a proof file: the sentence that it proves, or the line in which it is wrong", Exact, |cx, a| made(cx, "check", a)).cite(FORMAT)
        .examples(&[("StringLength[CheckProofFile[ProofFile[IdentityCertificate[a + b, b + a]]]]", "68"), ("StringTake[CheckProofFile[\"nothing\"], 7]", "\"REFUSED\""), ("StringTake[CheckProofFile[ProofFile[IdentityCertificate[(a + b)^2, a^2 + 2 a b + b^2]]], 6]", "\"PROVED\"")]),
]);
