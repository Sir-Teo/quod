//! From what was typed to a statement. The formulas stay as they were typed. A word that is not known here makes the whole
//! sentence unread; it is never taken apart into letters.
use crate::statement::*;
use quod_expr::{Expr, Node};
use quod_num::Rat;
use std::sync::Arc;

mod nested;

#[derive(Clone, PartialEq, Debug)]
pub enum Reading {
    /// The statement, and whether words like `prove` or `if` say that it is one
    Claim(Statement, bool),
    /// The word that has no meaning here, and as in a claim
    Unread(String, bool),
    /// It can be read in two ways: the two sentences
    Two(String, String),
    /// `there are infinitely many primes`, or that there are not
    Primes(bool),
    /// Another statement settles it
    By(&'static By),
    /// "For every" and "there is", one inside the other
    Nested(crate::quant::Nested),
    /// What can be said where nothing is proved here
    Open(&'static str),
    /// It is wrong, and this is an example
    Fails(&'static str),
}
/// A sentence that is no formula, and the statement that stands behind it
#[derive(PartialEq, Debug)]
pub struct By {
    /// The statement that is proved
    pub proved: &'static str,
    /// The sentence, and what the proved statement says about it
    pub reading: &'static str,
    pub says: &'static str,
    /// It follows, and not: its opposite does
    pub yes: bool,
    pub notes: &'static [&'static str],
}
const EVEN: By = By {
    proved: "if p is prime and p is even then p = 2", reading: "there are only finitely many even primes", says: "every even prime is 2, so there is only one", yes: true,
    notes: &["2 divides every even number.", "Only 1 and the prime itself divide a prime. So if 2 divides it, it is 2."],
};
const NEXT: By = By {
    proved: "n + 1 is a whole number and n + 1 > n for every natural number n", reading: "there is no largest natural number", says: "for every natural number n, n + 1 is a whole number above it", yes: true,
    notes: &["Take any natural number n. Then n + 1 is one too, and it is larger. So no n is the largest."],
};
const ODD: By = By {
    proved: "2*n + 1 is odd and 2*n + 1 > n for every natural number n", reading: "there are infinitely many odd numbers", says: "for every natural number n, 2n + 1 is odd and above it", yes: true,
    notes: &["Take any natural number n. Then 2n + 1 is odd, and it is larger. So no odd number is the last one."],
};
const EVENS: By = By {
    proved: "2*n + 2 is even and 2*n + 2 > n for every natural number n", reading: "there are infinitely many even numbers", says: "for every natural number n, 2n + 2 is even and above it", yes: true,
    notes: &["Take any natural number n. Then 2n + 2 is even, and it is larger. So no even number is the last one."],
};
const NESTED: &str = "Here one part says \"for every\" and another \"there is\", and which of them comes first makes a difference: every number has a larger one, but no number is larger than all. Quod does not settle such statements yet. It does settle those that say only \"for every\" or only \"there is\".";
/// Why a piece could not be read
#[derive(Debug)]
enum Stop { Word(String), No, Kind(&'static str) }
type Got<T> = Result<T, Stop>;

/// None if this is no statement
pub fn read(text: &str) -> Option<Reading> {
    if let Some((a, b)) = endless(text) { return Some(Reading::Two(a, b)) }
    let rooted = rooted(text);
    if let Some((a, Some(b))) = &rooted { return Some(Reading::Two(a.clone(), b.clone())) }
    let text = rooted.as_ref().map_or(text, |r| &r.0);
    let every = that_is(text);
    let text = every.as_deref().unwrap_or(text);
    let counted = counted(text);
    let text = counted.as_deref().unwrap_or(text);
    let leaves = [" has remainder ", " has a remainder of ", " has the remainder ", " leaves a remainder of ", " leaves the remainder "].iter().find(|w| text.contains(**w)).map(|w| text.replacen(*w, " leaves remainder ", 1));
    let text = leaves.as_deref().unwrap_or(text);
    let chosen = chosen(text);
    let text = chosen.as_deref().unwrap_or(text);
    let mut t = tidy(text);
    let mut asked = false;
    if t.contains('|') { t = bars(&t); }
    if let Some(e) = strip_end_low(&t, &[" prove it", " prove this", " can you prove it", " can you prove this", " proof"]) { t = e; asked = true; }
    for w in ["prove by induction that ", "prove by induction: ", "prove by induction ", "show by induction that ", "prove that ", "prove: ", "prove ", "show that ", "show: ", "is it true that ", "is it right that ", "is it correct that ", "true or false: ", "true or false, ", "can you prove that ", "does it hold that ", "proof that ", "verify that "] {
        if let Some(r) = strip(&t, w) { t = r; asked = true; break }
    }
    for (a, b) in [("is there ", "there is "), ("are there ", "there are ")] { if let Some(r) = strip(&t, a) { t = format!("{b}{r}"); } }
    if let Some(r) = famous(&t.to_ascii_lowercase()) { return Some(r) }
    if let Some(r) = named(&t.to_ascii_lowercase()).filter(|_| asked) { t = r.into(); }
    // `the triangle inequality |a + b| <= |a| + |b|`: what is written counts, and not the name
    if let Some(r) = ["the triangle inequality ", "triangle inequality ", "the am-gm inequality ", "bernoulli's inequality "].iter().find_map(|w| strip(&t, w)).filter(|r| r.contains(['<', '>', '≤', '≥'])) { t = r; }
    if let Some(r) = parity(&t) { t = r; asked = true; }
    if let Some(r) = is_every(&t.replacen(" always ", " ", 1)) { t = r; asked = true; if let Some(r) = famous(&t.to_ascii_lowercase()) { return Some(r) } }
    let low = t.to_ascii_lowercase();
    if ["for all ", "for every ", "for each ", "for any "].iter().any(|w| low.starts_with(w)) && [" there is ", " there exists ", " there are "].iter().any(|w| low.contains(w)) || low.contains(" for some ") || low.starts_with("between ") && low.contains(" there is ") { if let Some(r) = quantified(&t) { return Some(r) } }
    if let Some(r) = t.strip_suffix(" irrational").filter(|r| asked && ROOTS.iter().any(|w| strip(r, w).is_some()) && !r.ends_with(" is") && !r.ends_with(" is not")) { t = format!("{r} is irrational"); }
    t = ordered(&t);
    for (a, b) in [(" is never negative", " >= 0"), (" is not negative", " >= 0"), (" is never positive", " <= 0"), (" is not positive", " <= 0"), (" is always ", " is ")] { if t.contains(a) && !t.starts_with("if ") { t = t.replace(a, b); } }
    if t.contains("sum of ") { t = t.replace("sum of first ", "sum of the first ").replace(" equals ", " is ").replace(" is equal to ", " is "); }
    if let Some(r) = unnamed(&t) { t = r; }
    if let Some((e, p)) = strip(&t, "is ").as_deref().and_then(|r| r.split_once(" always ")) { t = format!("{e} is {p}"); asked = true; if let Some(r) = famous(&t.to_ascii_lowercase()) { return Some(r) } }
    // `no even number above 2 is prime` says it of every one
    if let Some(r) = strip(&t, "no ").filter(|r| r.matches(" is ").count() == 1 && !r.contains(" is not ")) { t = format!("every {}", r.replace(" is ", " is not ")); }
    if let Some(r) = squares(&t) { t = r; asked = true; }
    // The opposite of a sentence, once or twice
    let mut not = false;
    loop {
        if let Some(r) = ["it is not true that ", "it isn't true that ", "it is false that ", "it is wrong that ", "it is not the case that ", "it is not so that ", "not true: ", "false: "].iter().find_map(|w| strip(&t, w)) { t = r; }
        else if let Some(r) = strip(&t, "not every ") { t = format!("every {r}"); }
        else if let Some(r) = strip(&t, "not all ") { t = format!("all {r}"); }
        else if let Some(r) = strip_end(&t, &[" is not true", " is false", " is wrong"]).filter(|r| relation(r).is_some() || r.contains(" is ")) { t = r; }
        else { break }
        (asked, not) = (true, !not);
    }
    if let Some(r) = strip(&t, "is ").filter(|r| relation(r).is_some() || r.contains(" for all ") || r.contains(" for every ")) { t = r; asked = true; }
    if let Some(r) = strip_end(&t, &[" is true", " true"]) { t = r; }
    if let Some(k) = t.find(" true for ") { t.replace_range(k..k + 5, ""); }
    // P = NP is no statement about N times P, and AB = BA may speak of matrices
    if let Some(w) = t.split(|c: char| !c.is_alphanumeric()).find(|w| w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase())) { return asked.then(|| Reading::Unread(w.into(), true)) }
    // Every letter stands for a real number here
    if t.to_ascii_lowercase().split(' ').any(|w| w == "complex") { return Some(Reading::Unread("complex".into(), asked || t.contains(" for ") || t.starts_with("for "))) }
    // a(0) and a(n) are values of a function and no products
    if let Some(a) = crate::recursion::applied(&t) { return Some(Reading::Unread(format!("{a}(...)"), asked || t.starts_with("if "))) }
    let mut r = Reader { letters: vec![], given: vec![], asked, fresh: vec!["n", "m", "k", "j"], any: vec![], every: false, same: None, there: false, stronger: None, unless: false };
    match r.sentence(&t) {
        Ok(claim) => {
            if let Some((a, b)) = two_ways(&t) { return Some(Reading::Two(a, b)) }
            let given = std::mem::take(&mut r.given);
            match r.finish(claim, given) {
                Ok(mut s) => {
                    // log is said for more than one base. What holds of it for each of them is a sum of logarithms on either side
                    if s.has(LOG) && bare_log(&t) && !any_base(&s) { return Some(Reading::Unread("log".into(), r.asked)) }
                    // `unless` and `or` may say more than they have to. That matters only where the two readings differ
                    if let Some(claim) = r.stronger.take() {
                        let more = Statement { claim, given: s.given[..s.given.len() - usize::from(r.unless)].to_vec(), ..s.clone() };
                        if crate::refute::search(&s).found.is_none() && crate::refute::search(&more).found.is_some() { return Some(Reading::Two(s.say(false), more.say(false))) }
                    }
                    if not { s = s.opposite(); }
                    Some(Reading::Claim(s, r.asked))
                }
                Err(Stop::Word(w)) if r.asked => Some(Reading::Unread(w, true)), Err(Stop::Kind(w)) => Some(Reading::Open(w)), Err(_) => None }
        }
        Err(Stop::Kind(w)) => if w == NESTED && !not { quantified(&t) } else { None }.or(Some(Reading::Open(w))),
        Err(Stop::Word(w)) if r.asked || known_function(&w) => Some(Reading::Unread(w, r.asked)),
        _ => None,
    }
}
/// What stands before a statement that is to be shown
const TO_SHOW: [&str; 7] = ["prove that ", "show that ", "is it true that ", "prove: ", "prove ", "is ", "does "];
fn bare(t: &str) -> String {
    let t = calm(t).split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase();
    TO_SHOW.iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t).to_string()
}
/// `every positive number has a square root` in letters. If the kind of number is missing there are two sentences: below 0 there
/// is none among the real numbers
fn rooted(t: &str) -> Option<(String, Option<String>)> {
    let t = bare(t);
    let r = ["every ", "each ", "any ", "all "].iter().find_map(|w| t.strip_prefix(w))?;
    let (who, what) = [" has a ", " have a ", " has an ", " have an ", " is a ", " is the ", " has ", " have ", " are "].iter().find_map(|w| r.split_once(w))?;
    let sort = |w: &str| Some(match w { "real " | "" => ("real", "y"), "natural " => ("natural", "k"), "whole " | "integer " => ("whole", "k"), _ => return None });
    let (root, n) = [("square root", 2), ("cube root", 3), ("third root", 3), ("fourth root", 4), ("fifth root", 5)].iter().find_map(|(w, n)| {
        let r = what.strip_suffix('s').unwrap_or(what);
        r.strip_suffix(w).map(|r| (r.to_string(), *n))
    }).or_else(|| ["square of a real number", "square of a number", "square of a real"].contains(&what).then(|| ("real ".to_string(), 2))).or_else(|| ["perfect square", "square", "square number", "perfect squares", "squares", "square numbers"].contains(&what).then(|| ("natural ".to_string(), 2)))?;
    let (kind, k) = sort(&root)?;
    // "every real number x >= 0 has a real square root"
    let who = [("x > 0", "positive "), ("x >= 0", "non-negative "), ("x ≥ 0", "non-negative "), ("x < 0", "negative "), ("x", "")].iter().find_map(|(w, k)| who.strip_suffix(w).filter(|r| r.ends_with(' ')).map(|r| format!("{k}{}", r.trim()))).unwrap_or(who.into());
    let who = who.strip_suffix('s').unwrap_or(&who);
    let (of, x, more) = match who {
        "number" => ("real", "x", None),
        "real number" => ("real", "x", Some("")),
        "positive number" | "positive real number" | "positive real" => ("real", "x", Some(" > 0")),
        "non-negative number" | "nonnegative number" | "non-negative real number" | "nonnegative real number" => ("real", "x", Some(" >= 0")),
        "negative number" | "negative real number" => ("real", "x", Some(" < 0")),
        "natural number" => ("natural", "n", Some("")),
        "integer" | "whole number" => ("whole", "n", Some("")),
        _ => return None,
    };
    let say = |more: &str| format!("for every {of} number {x}{more} there is a {kind} number {k} with {k}^{n} = {x}");
    Some(match more { Some(m) => (say(m), None), None if n % 2 == 1 => (say(""), None), None => (say(""), Some(say(" >= 0"))) })
}
/// `every number that is divisible by 4 and by 6 is divisible by 12`
fn that_is(t: &str) -> Option<String> {
    let t = bare(t);
    let r = ["every ", "each ", "any ", "a "].iter().find_map(|w| t.strip_prefix(w))?;
    let (kind, r) = [("number", ""), ("integer", ""), ("whole number", ""), ("natural number", " for every natural number n")].iter().find_map(|(w, k)| Some((*k, r.strip_prefix(w)?)))?;
    let r = [" that is ", " which is "].iter().find_map(|w| r.strip_prefix(w))?;
    let (a, b) = r.split_once(" is ")?;
    if !adjective(a) || !adjective(b) || b.contains(" that ") { return None }
    let each = |p: &str| p.replace(" and by ", " and divisible by ").split(" and ").map(|p| format!("n is {p}")).collect::<Vec<_>>().join(" and ");
    Some(format!("if {} then {}{kind}", each(a.trim_end_matches(',')), each(b)))
}
/// `1 + 1/2 + 1/4 + ... < 2` is right for every sum that ends, and wrong for the one without end, which is 2
fn endless(t: &str) -> Option<(String, String)> {
    let t = bare(&t.replace('…', "..."));
    let (sum, rest) = t.split_once("...")?;
    let rest = rest.trim();
    if !["<", ">", "≤", "≥", "is less than ", "is below ", "is above ", "is at most "].iter().any(|w| rest.starts_with(w)) || rest.contains("...") { return None }
    let v: Vec<Rat> = sum.trim().strip_suffix('+')?.split('+').map(|p| quod_expr::parse_math(p.trim()).ok().and_then(|e| value(&e, &Values::new()))).collect::<Option<_>>()?;
    if v.len() < 3 || v.iter().any(Rat::is_zero) { return None }
    let r = &v[1] / &v[0];
    if !r.num().is_one() || v.windows(2).any(|w| &w[1] / &w[0] != r) { return None }
    let q = r.den();
    // The powers begin with q^0 or with q^1
    let (c, from) = if v[0].is_one() { (v[0].clone(), 0) } else { (&v[0] / &r, 1) };
    if !c.is_int() { return None }
    Some((format!("{sum}... + {c}/{q}^n {rest} for every natural number n"), format!("sum of {c}/{q}^k for k = {from} to infinity {rest}")))
}
/// A sentence with both "for every" and "there is"
fn quantified(t: &str) -> Option<Reading> {
    let low = format!(" {}", t.to_ascii_lowercase());
    match nested::read(t) {
        Some(Ok(n)) => Some(Reading::Nested(n)),
        Some(Err(w)) => Some(Reading::Unread(w, true)),
        None => [" there is ", " there exists ", " there are "].iter().any(|w| low.contains(w)).then_some(Reading::Open(NESTED)),
    }
}
/// "if a number is divisible by 4 then it is even": the number gets a name
fn unnamed(t: &str) -> Option<String> {
    let r = strip(t, "if ")?;
    let (kind, r) = [("a number is ", ""), ("a whole number is ", " for every whole number n"), ("an integer is ", " for every whole number n"), ("a natural number is ", " for every natural number n")].iter().find_map(|(w, k)| Some((*k, strip(&r, w)?)))?;
    let (a, b) = r.split_once(" then ")?;
    let (who, b) = [("n", "it is "), ("n^2", "its square is "), ("n^3", "its cube is ")].iter().find_map(|(n, w)| Some((*n, strip(b, w)?)))?;
    let other = |t: &str| t.split(|c: char| !c.is_alphabetic()).any(|w| w == "it" || w == "its" || w == "n");
    (!other(a) && !other(&b)).then(|| format!("if n is {} then {who} is {b}{kind}", a.trim_end_matches(',')))
}
/// "the sum of k^2 from k = 1 to n" and "for k = 1 to n" have an equals sign that claims nothing
fn counted(t: &str) -> Option<String> {
    let after = t.find("sum of ")? + 7;
    let (at, word) = [" from ", " for "].iter().filter_map(|w| Some((after + t[after..].find(w)?, *w))).min()?;
    let mut c = t[at + word.len()..].chars();
    let k = c.next().filter(|k| k.is_ascii_alphabetic())?;
    let r = c.as_str().trim_start();
    let r = r.strip_prefix('=').or(r.strip_prefix("from ").filter(|_| word == " for "))?;
    // The letter that counts has to stand in the term
    let mine = t[after..at].split(|c: char| !c.is_ascii_alphabetic()).any(|w| w.len() == 1 && w.starts_with(k));
    (mine && r.contains(" to ")).then(|| format!("{} from {}", &t[..at], r.trim_start()))
}
/// One line of a proof: its claim, and the letters in it that are not among the known ones
pub fn line(text: &str, known: &[Letter]) -> Result<(Claim, Vec<Letter>), String> {
    let mut t = tidy(text);
    if t.contains('|') { t = bars(&t); }
    if t.to_ascii_lowercase().starts_with("if ") { t = t.replacen(", then ", " then ", 1); }
    if let Some(w) = t.split(|c: char| !c.is_alphanumeric()).find(|w| w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase())) { return Err(format!("The word \"{w}\" was not understood")) }
    if let Some((a, b)) = two_ways(&t) { return Err(format!("This can be read in two ways: {a}, or {b}. Write the one that you mean")) }
    let mut r = Reader { letters: known.to_vec(), given: vec![], asked: true, fresh: vec![], any: vec![], every: false, same: None, there: false, stronger: None, unless: false };
    let no = |e: Stop| match e { Stop::Kind(w) => w.into(), Stop::Word(w) => format!("The word \"{w}\" was not understood"), Stop::No => "This was not understood. Write one claim on a line, such as \"n = 2k + 1\" or \"n^2 is odd\"".to_string() };
    // `if p then q`: q, or p does not hold
    let when = strip(&t, "if ").and_then(|r| r.split_once(" then ").map(|(p, q)| (p.to_string(), q.to_string())));
    let claim = if let Some((p, q)) = when { let (p, q) = (r.claim(&p).map_err(no)?, r.claim(&q).map_err(no)?); Claim::Or(vec![p.negated(), q]) } else {
        // a = 2k + 1, b = 2m + 1
        let v = split(&t, ", ").into_iter().map(|p| r.claim(strip(p, "and ").as_deref().unwrap_or(p))).collect::<Got<Vec<_>>>().map_err(no)?;
        let mut v: Vec<Claim> = v.into_iter().flat_map(|c| if let Claim::And(v) = c { v } else { vec![c] }).collect();
        if v.len() == 1 { v.remove(0) } else { Claim::And(v) }
    };
    if !r.given.is_empty() || r.stronger.is_some() || r.there { return Err("Write a claim about the letters that stand above".into()) }
    let s = r.finish(claim, vec![]).map_err(no)?;
    Ok((s.claim, s.letters.into_iter().filter(|l| !known.iter().any(|k| k.name == l.name)).collect()))
}
/// `a whole number`, `real numbers`: a kind of number and nothing else
pub fn kind(t: &str) -> Option<Sort> { noun(article(&t.to_ascii_lowercase())).ok().filter(|n| n.1.is_empty() && t.to_ascii_lowercase().contains("number") || t.contains("integer")).map(|n| n.0.unwrap_or(Sort::Real)) }
/// Can this stand behind `it is`?
pub fn adjective(t: &str) -> bool { ["even", "odd", "divisible", "a multiple", "positive", "negative", "zero", "prime", "a prime", "a whole", "an integer", "above", "below", "at least", "at most", "greater", "less", "larger", "smaller", "not "].iter().any(|w| t.to_ascii_lowercase().starts_with(w)) }
/// `every square is not negative`, `squares are never negative`: the square of any real number
fn squares(t: &str) -> Option<String> {
    let t = t.to_ascii_lowercase().replace("perfect square", "square");
    let r = ["every ", "all ", "each ", "any ", "a ", "the "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let r = r.strip_prefix("squares").or(r.strip_prefix("square"))?;
    let r = [" of a real number", " of any real number", " of every real number", " of real numbers", " of a number", " of any number", " of every number", " of numbers"].iter().find_map(|w| r.strip_prefix(w)).unwrap_or(r);
    let sign = match r.replace(" are ", " is ").replace(" can't be ", " is never ").replace(" cannot be ", " is never ").replace(" always ", " ").trim() {
        "is not negative" | "is never negative" | "is nonnegative" | "is non-negative" | "is at least 0" | "is at least zero" | "is positive or zero" | "is zero or positive" => ">=",
        "is positive" | "is above 0" | "is greater than 0" => ">",
        "is negative" => "<",
        "is not positive" | "is never positive" => "<=",
        _ => return None,
    };
    Some(format!("x^2 {sign} 0 for every real number x"))
}
/// Sentences about all primes, which have a proof of their own or none so far
fn famous(t: &str) -> Option<Reading> {
    let t = t.trim_start_matches("that ").replace("prime numbers", "primes").replace("prime number", "prime").replace("infinitely many", "infinite").replace("an infinite number of", "infinite");
    Some(match t.as_str() {
        "infinite primes" | "there are infinite primes" | "there are infinite many primes" | "there is no largest prime" | "there is no greatest prime" | "there is no biggest prime" | "there is no last prime" | "the number of primes is infinite" | "the primes are infinite" | "primes are infinite" | "the primes never end" | "there are not only finitely many primes" | "there is always a larger prime" => Reading::Primes(true),
        "there are finitely many primes" | "there are only finitely many primes" | "there is a largest prime" | "there is a greatest prime" | "there is a biggest prime" | "the number of primes is finite" | "there are not infinite primes" => Reading::Primes(false),
        "there are infinite even primes" | "infinite even primes" | "there is always a larger even prime" => Reading::By(&By { reading: "there are infinitely many even primes", yes: false, ..EVEN }),
        "there are finitely many even primes" | "there are only finitely many even primes" | "there are not infinite even primes" | "there is only one even prime" | "there is just one even prime" | "2 is the only even prime" | "the only even prime is 2" => Reading::By(&EVEN),
        "there is no largest natural number" | "there is no greatest natural number" | "there is no biggest natural number" | "there is no largest number" | "there is no biggest number" | "there is no greatest number" | "there is no largest whole number" | "there is no largest integer" | "there are infinite natural numbers" | "the natural numbers never end" => Reading::By(&NEXT),
        "there are infinite odd numbers" | "there is no largest odd number" | "there is no biggest odd number" => Reading::By(&ODD),
        "there are infinite even numbers" | "there is no largest even number" | "there is no biggest even number" => Reading::By(&EVENS),
        "there is a largest natural number" | "there is a greatest natural number" | "there is a biggest natural number" | "there is a largest number" | "there is a biggest number" | "there is a greatest number" | "there is a largest whole number" | "there is a largest integer" => Reading::By(&By { reading: "there is a largest natural number", yes: false, ..NEXT }),
        "for every natural number n there is a prime greater than n" | "for every natural number n there is a prime larger than n" | "for every natural number n there is a prime above n" | "for every n there is a prime greater than n" | "for every n there is a prime above n" | "for every number there is a larger prime" => Reading::Primes(true),
        "the sum of two irrational numbers is irrational" | "the sum of two irrational numbers is always irrational" | "irrational plus irrational is irrational" => Reading::Fails("√2 and -√2 are irrational, and their sum is 0"),
        "the difference of two irrational numbers is irrational" | "the difference of two irrational numbers is always irrational" => Reading::Fails("√2 is irrational, and √2 - √2 is 0"),
        "the product of two irrational numbers is irrational" | "the product of two irrational numbers is always irrational" | "irrational times irrational is irrational" => Reading::Fails("√2 is irrational, and √2 · √2 is 2"),
        "the sum of two irrational numbers is rational" => Reading::Fails("√2 is irrational, and √2 + √2 = √8 is so too"),
        "the sum of a rational and an irrational number is irrational" | "the sum of a rational number and an irrational number is irrational" | "rational plus irrational is irrational" => Reading::Open("It is right, but no proof file is written here for it. The reason: if r and r + x are fractions, then x = (r + x) - r is one too, because the difference of two fractions is a fraction. So where x is irrational, r + x is as well."),
        "every natural number greater than 1 has a prime divisor" | "every natural number above 1 has a prime divisor" | "every integer greater than 1 has a prime divisor" | "every integer greater than 1 has a prime factor" | "every number greater than 1 has a prime factor" | "every number above 1 has a prime factor" => Reading::Open("It is right, but no proof file is written here for it. The reason: take the smallest divisor of the number that is above 1. A divisor of it would be a smaller one of the number, so there is none, and it is prime."),
        "there are infinite odd primes" | "infinite odd primes" => Reading::Open("It is right, but no single proof of it is written here. Two that are: there are infinitely many primes, and every even prime is 2. So all primes but one are odd."),
        "there are infinite twin primes" | "there are infinite prime twins" | "there are infinite pairs of twin primes" | "there are only finitely many twin primes" => Reading::Open("Whether there are infinitely many pairs of primes such as 11 and 13 is an old question. Many believe so, and nobody has a proof so far."),
        "there is an odd perfect number" | "there is no odd perfect number" | "every perfect number is even" | "all perfect numbers are even" => Reading::Open("Nobody has found an odd perfect number, and nobody has proved so far that there is none."),
        "the riemann hypothesis" | "the riemann hypothesis is" => Reading::Open("Nobody has proved or refuted the hypothesis of Riemann so far."),
        _ => return None,
    })
}
/// Rules that people ask for by name, as formulas
fn named(t: &str) -> Option<&'static str> {
    Some(match t.trim_start_matches("the ") {
        "triangle inequality" => "|x + y| <= |x| + |y| for all real x and y",
        "reverse triangle inequality" => "|x - y| >= |x| - |y| for all real x and y",
        "am-gm inequality" | "am gm inequality" | "am-gm" | "inequality of arithmetic and geometric means" | "inequality of the arithmetic and geometric mean" => "(a + b)/2 >= sqrt(a*b) for a >= 0 and b >= 0",
        "bernoulli inequality" | "bernoulli's inequality" => "if x >= 0 and n is a natural number then (1 + x)^n >= 1 + n*x",
        _ => return None,
    })
}
/// `odd times odd is odd`, `even + odd = odd`
fn parity(t: &str) -> Option<String> {
    let t = t.to_ascii_lowercase();
    let w: Vec<&str> = t.split(' ').collect();
    let [a, op, b, is, c] = w[..] else { return None };
    let kind = |w: &str| w == "odd" || w == "even";
    let op = match op { "+" | "plus" | "and" => "sum", "-" | "minus" => "difference", "*" | "x" | "times" => "product", _ => return None };
    let not = is == "isn't";
    (kind(a) && kind(b) && kind(c) && (not || ["is", "=", "equals", "gives", "makes"].contains(&is))).then(|| format!("the {op} of a {a} number and a {b} number is {}{c}", if not { "not " } else { "" }))
}
const ROOTS: &[&str] = &["sqrt(", "sqrt ", "the square root of ", "square root of ", "root of "];
/// `is every prime odd`, `are all multiples of 4 even`, `is the sum of two odd numbers even`: where the noun ends, `is` belongs
fn is_every(t: &str) -> Option<String> {
    let low = t.to_ascii_lowercase();
    let r = ["is ", "are "].iter().find_map(|w| low.strip_prefix(w))?;
    let r = &t[t.len() - r.len()..];
    // `is the square of every even number divisible by 4` asks it of one that may be any
    let one = ["the square of ", "the cube of ", "the double of "].iter().find_map(|w| r.strip_prefix(w).and_then(|n| ["every ", "each ", "any "].iter().find_map(|e| n.strip_prefix(e))).map(|n| format!("{w}{} {n}", if n.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" })));
    let r = one.as_deref().unwrap_or(r);
    // `is sqrt(2) irrational`
    if let Some((s, w)) = r.rsplit_once(' ').filter(|(s, w)| (*w == "irrational" || *w == "rational") && ROOTS.iter().any(|r| strip(s, r).is_some())) { return Some(format!("{s} is {w}")) }
    let all = ["every ", "each ", "any ", "all "].iter().find_map(|w| strip(r, w));
    let many = all.is_none() && ["the sum of ", "the product of ", "the difference of ", "the square of ", "the cube of "].iter().any(|w| strip(r, w).is_some()) && [" two ", " three ", " four ", " five ", " a ", " an ", " any "].iter().any(|w| r.contains(w));
    if all.is_none() && !many || r.contains(" is ") { return None }
    let at = r.match_indices(' ').map(|m| m.0).filter(|k| (adjective(&r[k + 1..]) || strip(&r[k + 1..], "the sum of two prime").is_some() || strip(&r[k + 1..], "a sum of two prime").is_some()) && (many || all.as_ref().is_some_and(|a| a.len() + k > r.len() && noun(&a[..a.len() + k - r.len()]).is_ok()))).last()?;
    Some(format!("{} is {}", &r[..at], &r[at + 1..]))
}
/// `for n below 20`, `for all x greater than 2`: a sign for the words behind a letter
fn ordered(t: &str) -> String {
    let t = &spaced(t);
    let w: Vec<&str> = t.split(' ').collect();
    let (mut out, mut k): (Vec<&str>, usize) = (vec![], 0);
    let letter = |t: &str| t.len() == 1 && t.starts_with(|c: char| c.is_ascii_alphabetic());
    while k < w.len() {
        out.push(w[k]);
        k += 1;
        if !letter(w[k - 1]) { continue }
        let words: [(&[&str], &str); 14] = [(&["greater", "than", "or", "equal", "to"], ">="), (&["less", "than", "or", "equal", "to"], "<="), (&["not", "equal", "to"], "!="), (&["different", "from"], "!="), (&["not"], "!="), (&["below"], "<"), (&["less", "than"], "<"), (&["smaller", "than"], "<"), (&["above"], ">"), (&["greater", "than"], ">"), (&["larger", "than"], ">"), (&["bigger", "than"], ">"), (&["at", "least"], ">="), (&["at", "most"], "<=")];
        if let Some((v, sign)) = words.iter().find(|(v, _)| w[k..].starts_with(v) && w.get(k + v.len()).is_some_and(|n| { let n = n.trim_end_matches([',', ':']); letter(n) || n.starts_with(|c: char| c == '-' || c.is_ascii_digit()) && n.parse::<f64>().is_ok() })) { out.push(sign); k += v.len(); }
    }
    out.join(" ")
}
/// `for all real x y x + y = y + x` as `for all real x, y: x + y = y + x`
fn spaced(t: &str) -> String {
    const KINDS: &[&str] = &["real", "natural", "whole", "integer", "integers", "number", "numbers", "reals", "rational", "positive", "negative"];
    let mut w: Vec<String> = t.split(' ').map(str::to_string).collect();
    let mut k = 1;
    while k < w.len() {
        k += 1;
        if !(["all", "every", "any", "each"].contains(&&*w[k - 1].to_ascii_lowercase()) && w[k - 2].eq_ignore_ascii_case("for")) { continue }
        while w.get(k).is_some_and(|x| KINDS.contains(&&**x)) { k += 1; }
        let single = |x: &str| x.len() == 1 && x.starts_with(|c: char| c.is_ascii_alphabetic());
        let run = w[k..].iter().enumerate().take_while(|(i, x)| single(x) && !w[k..k + i].contains(x)).count();
        let (last, next) = (k + run, w.get(k + run).cloned().unwrap_or_default());
        let ends = |x: &str| x.strip_suffix([':', ',']).is_some_and(single);
        if run > 1 && w[k..last].contains(&next) { w[last - 1].push(':'); } else if !(run > 0 && ends(&next)) { continue }
        // Up to the last letter, which has its sign
        let to = if ends(&w[last - 1]) { last - 1 } else { last };
        for x in &mut w[k..to] { x.push(','); }
    }
    w.join(" ")
}
fn known_function(w: &str) -> bool { ["sin", "cos", "tan", "log", "exp"].contains(&w) }

/// Without the sign at the end of a sentence. `is even!` is said with force, `n!` and `2^n + n!` end with a factorial
pub(crate) fn calm(t: &str) -> &str {
    const SIGNS: [char; 3] = ['?', '.', ' '];
    let mut end = t.trim().trim_end_matches(SIGNS);
    while let Some(e) = end.strip_suffix('!').filter(|e| e.chars().rev().take_while(|c| c.is_alphabetic()).count() > 1) { end = e.trim_end_matches(SIGNS); }
    end
}
fn tidy(t: &str) -> String {
    let end = calm(t);
    let mut s = end.replace('…', "...").replace(" => ", " implies ").replace(" ⇒ ", " implies ").replace("·", "*").replace('−', "-").replace("√(", "sqrt(");
    while let Some(k) = s.find('√') {
        let rest: String = s[k + '√'.len_utf8()..].chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
        s = format!("{}sqrt({rest}){}", &s[..k], &s[k + '√'.len_utf8() + rest.len()..]);
    }
    if !s.contains("if and only if ") { s = s.replace(" only if ", " implies "); }
    if t.trim_end().ends_with("...") { s += "..."; }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// |x| |y| with words for the bars. A bar closes if something stands before it, unless there is a space before it and none behind
fn bars(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let (mut out, mut open, mut closed) = (String::new(), 0, false);
    for (k, x) in c.iter().enumerate() {
        if *x != '|' { out.push(*x); if *x != ' ' { closed = false; } continue }
        let before = c[..k].iter().rev().find(|x| **x != ' ');
        let apart = k > 0 && c[k - 1] == ' ' && c.get(k + 1).is_some_and(|x| *x != ' ');
        if open > 0 && !apart && (closed || before.is_some_and(|x| x.is_alphanumeric() || *x == ')')) { out.push(')'); open -= 1; closed = true; } else { out += if closed || before.is_some_and(|x| x.is_ascii_digit() || *x == ')') { "*abs(" } else { "abs(" }; open += 1; closed = false; }
    }
    if open == 0 { out } else { t.into() }
}
fn strip(t: &str, w: &str) -> Option<String> { (t.is_char_boundary(w.len()) && t.len() > w.len() && t[..w.len()].eq_ignore_ascii_case(w)).then(|| t[w.len()..].trim().to_string()) }
/// The same whatever the case, and without the stop before it
fn strip_end_low(t: &str, ws: &[&str]) -> Option<String> { let low = t.to_ascii_lowercase(); ws.iter().find_map(|w| low.strip_suffix(w)).map(|r| t[..r.len()].trim_end_matches(['.', ',', ':', ';', ' ']).to_string()) }
fn strip_end(t: &str, ws: &[&str]) -> Option<String> { ws.iter().find_map(|w| t.strip_suffix(w)).map(|t| t.trim().to_string()) }
/// Pieces of t between the word, outside of brackets
fn split<'a>(t: &'a str, w: &str) -> Vec<&'a str> {
    let (mut out, mut depth, mut from, mut k) = (vec![], 0i32, 0, 0);
    while k < t.len() {
        if !t.is_char_boundary(k) { k += 1; continue }
        match t.as_bytes()[k] { b'(' => depth += 1, b')' => depth -= 1, _ => {} }
        if depth == 0 && t[k..].starts_with(w) { out.push(t[from..k].trim()); k += w.len(); from = k; } else { k += 1; }
    }
    out.push(t[from..].trim());
    out
}
/// Properties that a noun can bring with it: `odd primes`
#[derive(Clone, Copy, PartialEq, Debug)]
enum Prop { Than(Rel, i64), Rest(i64, i64), Prime }
impl Prop {
    fn of(self, x: &Expr) -> Claim { match self { Prop::Than(r, n) => Claim::Rel(r, x.clone(), n.into()), Prop::Rest(by, rest) => Claim::Rest { of: x.clone(), by, rest, never: false }, Prop::Prime => Claim::Prime(x.clone()) } }
}
/// `whole numbers`, `positive odd number`, `primes`, `multiples of 6`: what kind of number, and what is said of it. Err is the word that is not known
fn noun(t: &str) -> Result<(Option<Sort>, Vec<Prop>), String> {
    let (mut sort, mut with) = (None, vec![]);
    let mut words = t.split(' ').filter(|w| !w.is_empty());
    while let Some(w) = words.next() {
        match w.to_ascii_lowercase().as_str() {
            "number" | "numbers" => {}
            "whole" | "integer" | "integers" => sort = Some(Sort::Whole),
            "natural" => sort = Some(Sort::Natural),
            "real" => sort = Some(Sort::Real),
            "positive" => with.push(Prop::Than(Rel::Gt, 0)),
            "negative" => with.push(Prop::Than(Rel::Lt, 0)),
            "nonzero" | "non-zero" => with.push(Prop::Than(Rel::Ne, 0)),
            "even" => with.push(Prop::Rest(2, 0)),
            "odd" => with.push(Prop::Rest(2, 1)),
            // `prime other than 2`, `whole number above 5`
            "other" | "different" | "greater" | "larger" | "bigger" | "less" | "smaller" | "above" | "below" | "except" => {
                let rel = match w { "other" | "different" | "except" => Rel::Ne, "less" | "smaller" | "below" => Rel::Lt, _ => Rel::Gt };
                let n = if ["above", "below", "except"].contains(&w) { words.next() } else { words.next().filter(|t| ["than", "from"].contains(t)).and_then(|_| words.next()) };
                with.push(Prop::Than(rel, n.and_then(|n| n.parse().ok()).ok_or(w)?));
            }
            "prime" | "primes" => with.push(Prop::Prime),
            // `prime between 24 and 28`: without the ends
            "between" => {
                let mut end = || words.next().and_then(|n| n.parse::<i64>().ok());
                let (a, b) = (end(), words.next().filter(|w| *w == "and").and_then(|_| words.next()).and_then(|n| n.parse::<i64>().ok()));
                let (Some(a), Some(b)) = (a, b) else { return Err(w.into()) };
                with.extend([Prop::Than(Rel::Gt, a.min(b)), Prop::Than(Rel::Lt, a.max(b))]);
            }
            "divisible" => { let m = words.next().filter(|w| *w == "by").and_then(|_| words.next()).and_then(|m| m.parse().ok()).filter(|m| (1..1000).contains(m)).ok_or(w)?; with.push(Prop::Rest(m, 0)) }
            "multiple" | "multiples" => { let m = words.next().filter(|w| *w == "of").and_then(|_| words.next()).and_then(|m| m.parse().ok()).filter(|m| (1..1000).contains(m)).ok_or(w)?; with.push(Prop::Rest(m, 0)) }
            _ => return Err(w.into()),
        }
    }
    if with.contains(&Prop::Prime) { sort = Some(Sort::Natural) } else if sort.is_none() && with.iter().any(|p| matches!(p, Prop::Rest(..))) { sort = Some(Sort::Whole) }
    if sort == Some(Sort::Whole) && with.contains(&Prop::Than(Rel::Gt, 0)) { sort = Some(Sort::Natural) }
    Ok((sort, with))
}
fn article(t: &str) -> &str { ["a ", "an ", "the ", "some ", "at least one "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t).trim() }
const SIGNS: [(&str, Rel); 11] = [("<=", Rel::Le), (">=", Rel::Ge), ("!=", Rel::Ne), ("=/=", Rel::Ne), ("==", Rel::Eq), ("≤", Rel::Le), ("≥", Rel::Ge), ("≠", Rel::Ne), ("=", Rel::Eq), ("<", Rel::Lt), (">", Rel::Gt)];
/// The first sign of order or equality outside of brackets
fn relation(t: &str) -> Option<(usize, &'static str, Rel)> {
    let mut depth = 0;
    for (k, c) in t.char_indices() {
        match c { '(' | '[' | '{' => depth += 1, ')' | ']' | '}' => depth -= 1, _ => {} }
        // Not the arrow of a rule or a definition
        if depth == 0 { if let Some((s, r)) = SIGNS.iter().find(|s| t[k..].starts_with(s.0)) { return if t[..k].ends_with([':', '-', '/']) { None } else { Some((k, s, *r)) } } }
    }
    None
}
/// `1/2x`: is x below the line or beside it?
fn two_ways(t: &str) -> Option<(String, String)> {
    let b: Vec<char> = t.chars().collect();
    let text = |v: &[char]| v.iter().collect::<String>();
    for k in 0..b.len() {
        if b[k] != '/' { continue }
        let skip = |mut j: usize| { while b.get(j) == Some(&' ') { j += 1 } j };
        let from = skip(k + 1);
        let mut j = from;
        let factor = |mut j: usize| {
            let start = j;
            if b.get(j) == Some(&'(') {
                let mut d = 0;
                while j < b.len() { d += match b[j] { '(' => 1, ')' => -1, _ => 0 }; j += 1; if d == 0 { break } }
            } else if b.get(j).is_some_and(char::is_ascii_digit) { while b.get(j).is_some_and(|c| c.is_ascii_digit() || *c == '.') { j += 1 } } else {
                while b.get(j).is_some_and(|c| c.is_alphabetic()) { j += 1 }
                // A function with its bracket is one factor, `xy` are two
                if j - start > 1 { if ["sqrt", "ln", "log", "exp", "sin", "cos", "tan"].contains(&text(&b[start..j]).to_ascii_lowercase().as_str()) && b.get(j) == Some(&'(') { let mut d = 0; while j < b.len() { d += match b[j] { '(' => 1, ')' => -1, _ => 0 }; j += 1; if d == 0 { break } } } else { j = start + 1 } }
            }
            if j > start && b.get(j) == Some(&'^') { j += 1; let mut d = 0; while j < b.len() && (d > 0 || b[j].is_alphanumeric() || b[j] == '(') { d += match b[j] { '(' => 1, ')' => -1, _ => 0 }; j += 1; if d == 0 && !b.get(j).is_some_and(|c| c.is_ascii_digit()) { break } } }
            j
        };
        j = factor(j);
        let first = j;
        let next = skip(j);
        // Words such as `for`, `then` and `is` are no factors
        let word: String = b[next.min(b.len())..].iter().take_while(|c| c.is_alphabetic()).collect();
        if next >= b.len() || !(b[next].is_alphabetic() || b[next] == '(' || (b[next].is_ascii_digit() && next > j)) || word.len() > 2 || ["or", "is", "if"].contains(&word.as_str()) { continue }
        let end = factor(next);
        // What stands above the line
        let mut s = k;
        while s > 0 && b[s - 1] == ' ' { s -= 1 }
        let mut d = 0;
        while s > 0 { let c = b[s - 1]; if d == 0 && !(c.is_alphanumeric() || c == ')' || c == '^' || c == '.') { break } d += match c { ')' => 1, '(' => -1, _ => 0 }; if d < 0 { break } s -= 1; }
        let (above, below, beside) = (text(&b[s..k]), text(&b[from..first]), text(&b[next..end]));
        let (left, right) = (text(&b[..s]), text(&b[end..]));
        let above = above.trim();
        return Some((format!("{left}({above}/{below}) {beside}{right}"), format!("{left}{above}/({below} {beside}){right}")));
    }
    None
}

struct Reader {
    letters: Vec<Letter>,
    given: Vec<Claim>,
    asked: bool,
    fresh: Vec<&'static str>,
    /// Letters for `a number`, of which nobody said what kind of number it is
    any: Vec<Arc<str>>,
    /// Some letters are said to stand for every number
    every: bool,
    /// The subject that several properties share, as in `every whole number is even or odd`: it stands for one number and not for two
    same: Option<(String, Option<Expr>)>,
    /// The sentence says that there are such letters
    there: bool,
    /// What `unless` and `either ... or` say if they mean more than they have to, and whether the last condition comes from `unless`
    stronger: Option<Claim>,
    unless: bool,
}
impl Reader {
    fn letter(&mut self, n: &str, sort: Sort) { if let Some(l) = self.letters.iter_mut().find(|l| *l.name == *n) { l.sort = sort } else { self.letters.push(Letter { name: n.into(), sort }) } }
    fn sentence(&mut self, t: &str) -> Got<Claim> {
        let low = t.to_ascii_lowercase();
        for w in ["for all ", "for every ", "for any ", "for each ", "for "] {
            if !low.starts_with(w) { continue }
            self.asked = true;
            // Up to a comma or colon outside of the list of letters
            let rest = &t[w.len()..];
            let Some(end) = rest.char_indices().filter(|c| c.1 == ',' || c.1 == ':').map(|c| c.0).filter(|k| groups(&rest[..*k]).is_some()).last() else {
                // `for all whole numbers n at least one of ...`: up to the first word that is no letter any more
                let end = rest.match_indices(' ').map(|m| m.0).find(|k| rest[..*k].split(' ').count() > 1 && groups(&rest[..*k]).is_some_and(|v| v.iter().all(|g| g.more.is_empty())) && !["and ", ", ", "with ", "where ", "such ", "above ", "<", ">", "=", "!", "≤", "≥", "≠", "+", "-", "*", "/", "^"].iter().any(|w| rest[k + 1..].starts_with(w)));
                let end = end.ok_or(Stop::No)?;
                self.whose(&rest[..end])?;
                return self.sentence(rest[end..].trim());
            };
            self.whose(&rest[..end])?;
            return self.sentence(rest[end + 1..].trim());
        }
        if low.starts_with("if ") {
            self.asked = true;
            let k = low.find(" then ").ok_or(Stop::No)?;
            let given = self.conditions(t[3..k].trim_end_matches(','))?;
            self.given.extend(given);
            return self.sentence(t[k + 6..].trim());
        }
        for w in ["there is ", "there are ", "there exists ", "there exist "] { if low.starts_with(w) { return self.there_is(&t[w.len()..]) } }
        if let Some((q, p)) = strip(t, "unless ").and_then(|r| r.split_once(", ").map(|(q, p)| (q.to_string(), p.to_string()))) { return self.unless(&p, &q) }
        for w in [" for all ", " for every ", " for any ", " for each ", " unless ", " if and only if ", " iff ", " exactly when ", " implies ", " whenever ", " if ", " for "] {
            let Some(k) = low.rfind(w) else { continue };
            if w == " unless " { return self.unless(&t[..k], &t[k + w.len()..]) }
            if [" if and only if ", " iff ", " exactly when "].contains(&w) {
                self.asked = true;
                let (p, q) = (self.claim(&t[..k])?, self.claim(&t[k + w.len()..])?);
                return Ok(Claim::Iff(Box::new(p), Box::new(q)));
            }
            let rest = &t[k + w.len()..];
            if w == " implies " {
                self.asked = true;
                let given = self.conditions(&t[..k])?;
                self.given.extend(given);
                return self.sentence(rest.trim());
            }
            if w == " if " || w == " whenever " { self.asked = true; let g = self.conditions(rest)?; self.given.extend(g); } else if w == " for " {
                // `for positive a and b`, `for whole n`
                if groups(rest).is_some_and(|v| v[0].sort.is_some() || !v[0].with.is_empty()) {
                    self.asked = true;
                    self.whose(rest)?;
                    return self.sentence(t[..k].trim().trim_end_matches(','));
                }
                if relation(rest).is_none() && !rest.contains(" not ") { continue }
                self.asked = true;
                let g = self.conditions(rest)?;
                self.given.extend(g);
            } else { self.asked = true; self.whose(rest)?; }
            return self.sentence(t[..k].trim().trim_end_matches(','));
        }
        self.claim(t)
    }
    /// P unless Q: P, if Q does not hold. Whether it also says that P fails where Q holds, nobody can tell from the words
    fn unless(&mut self, p: &str, q: &str) -> Got<Claim> {
        self.asked = true;
        let q = self.claim(q)?;
        let p = self.claim(p.trim_end_matches(','))?;
        self.stronger = Some(Claim::Iff(Box::new(p.clone()), Box::new(q.negated())));
        self.unless = true;
        self.given.push(q.negated());
        Ok(p)
    }
    /// `a whole number n with n^2 = 49`, `no real x with x^2 = -1`, `an even prime number`
    fn there_is(&mut self, t: &str) -> Got<Claim> {
        self.asked = true;
        let (none, t) = match strip(t, "no ") { Some(r) => (true, r), None => (false, article(t).to_string()) };
        let (who, what) = [" with ", " such that ", " so that ", " for which ", " where "].iter().find_map(|w| t.split_once(w)).unwrap_or((&t, ""));
        // "for every x there is y" and "if a < b then there is an x between them" speak of a y for every x. A statement here is about all
        // of its letters or says that there are such letters, and it must not be taken for the second
        if !none && (self.every || !self.letters.is_empty() || !self.given.is_empty()) || [" for all ", " for every ", " for any ", " for each "].iter().any(|w| format!(" {t}").to_ascii_lowercase().contains(w)) { return Err(Stop::Kind(NESTED)) }
        let before: Vec<Arc<str>> = self.letters.iter().map(|l| l.name.clone()).collect();
        let mut says = vec![];
        match groups(who).filter(|v| v.iter().all(|g| g.more.is_empty())) {
            Some(v) => {
                let given = std::mem::take(&mut self.given);
                self.whose(who)?;
                says.append(&mut self.given);
                if !what.is_empty() { says.extend(self.conditions(what)?); }
                self.given.splice(0..0, given);
                // `there is y with x*y = 1`: nobody said for which x
                let mine = |x: &Arc<str>| v.iter().any(|g| g.names.iter().any(|n| **n == **x)) || none && (self.every || before.contains(x));
                if !says.iter().flat_map(Claim::formulas).flat_map(symbols).all(|x| mine(&x)) { return Err(Stop::Kind("The sentence says that there is one letter, and speaks of another one without a word about it. Say for both that there are such numbers, as in \"there are whole numbers a and b with 3a + 5b = 1\", or put a number in the place of the other letter.")) }
            }
            None => {
                let (sort, with) = noun(who).map_err(Stop::Word)?;
                // `a whole number with n^2 = 49`: the letter is the one that is spoken of
                let c = if what.is_empty() { vec![] } else { let given = std::mem::take(&mut self.given); let c = self.conditions(what)?; self.given = given; c };
                let mut v: Vec<Arc<str>> = vec![];
                for x in c.iter().flat_map(Claim::formulas).flat_map(symbols) { if !v.contains(&x) { v.push(x); } }
                let x = match &v[..] { [] => self.new_letter(Sort::Real)?, [x] => Expr::sym(x), _ => return Err(Stop::No) };
                self.letter(&x.to_string(), sort.unwrap_or(Sort::Real));
                says.extend(with.iter().map(|p| p.of(&x)));
                if !what.is_empty() { says.extend(self.conditions(what)?); }
            }
        }
        if says.is_empty() { return Err(Stop::No) }
        self.there = !none;
        if none { let last = says.pop().ok_or(Stop::No)?; self.given.append(&mut says); return Ok(last.negated()) }
        Ok(if says.len() == 1 { says.remove(0) } else { Claim::And(says) })
    }
    fn whose(&mut self, t: &str) -> Got<()> {
        self.every = true;
        for g in groups(t).ok_or(Stop::No)? {
            for n in &g.names {
                // Without a kind it is decided by what is said about it
                if let Some(sort) = g.sort { self.letter(n, sort); }
                self.given.extend(g.with.iter().map(|p| p.of(&Expr::sym(n))));
            }
            if !g.more.is_empty() { let more = self.conditions(&g.more)?; self.given.extend(more); }
        }
        Ok(())
    }
    fn conditions(&mut self, t: &str) -> Got<Vec<Claim>> {
        let list = t.replace(", and ", " and ").replace(", or ", " or ");
        if let Some((c, more)) = self.some_of(&list)? {
            let mut out = vec![c];
            if let Some(more) = more { out.extend(self.conditions(&more)?); }
            return Ok(out);
        }
        if split(&list, " or ").len() > 1 {
            // `x = 1, x = 2 or x = 3`: the comma may mean `and` or `or`
            return if list.contains(", ") { Err(Stop::No) } else { Ok(vec![self.claim(&list)?]) };
        }
        let mut out = vec![];
        for p in pieces(&list.replace(", ", " and "), " and ") {
            // `x is an integer`, and `m and n are whole numbers`, of which each got its own `is`
            if let Some((n, what)) = p.split_once(" is ").filter(|p| p.0.chars().count() == 1) {
                let what = what.trim_start_matches("an ").trim_start_matches("a ").trim_end_matches('s').to_ascii_lowercase();
                if let Some(s) = match what.as_str() { "natural number" | "natural" => Some(Sort::Natural), "whole number" | "integer" => Some(Sort::Whole), "real number" | "real" => Some(Sort::Real), _ => None } { self.letter(n, s); continue }
            }
            out.push(self.claim(&p)?);
        }
        Ok(out)
    }

    /// `at least one of a, b and c is even`, `exactly one of ...`, `neither a nor b is even`, `none of ...`, `both a^2 and b^2 are even`;
    /// and what follows behind another `and`
    fn some_of(&mut self, t: &str) -> Got<Option<(Claim, Option<String>)>> {
        let Some((how, r)) = ["at least one of ", "exactly one of ", "neither ", "none of ", "both "].iter().find_map(|w| Some((*w, strip(t, w)?))) else { return Ok(None) };
        let Some((at, w)) = [" is ", " are ", " divides ", " divide ", " leaves "].iter().filter_map(|w| Some((r.find(w)?, *w))).min() else { return Ok(None) };
        let (who, what) = (r[..at].replace(" nor ", ",").replace(" and ", ",").replace(" or ", ","), &r[at + w.len()..]);
        let who: Vec<&str> = who.split(',').map(str::trim).filter(|p| !p.is_empty()).collect();
        // The words speak of each of them, and `both are not even` of nobody knows whom
        if who.len() < 2 || what.starts_with("not ") { return Err(Stop::No) }
        let (what, more) = match what.split_once(" and ").filter(|(_, m)| verb(m).is_some() || relation(m).is_some()) { Some((a, b)) => (a, Some(b.to_string())), None => (what, None) };
        let w = match w { " are " => " is ", " divide " => " divides ", w => w };
        self.asked = true;
        let v: Vec<Claim> = who.iter().map(|p| self.claim(&format!("{p}{w}{what}"))).collect::<Got<_>>()?;
        Ok(Some((match how { "at least one of " => Claim::Or(v), "exactly one of " => Claim::One(v), "both " => Claim::And(v), _ => Claim::And(v.iter().map(Claim::negated).collect()) }, more)))
    }

    // ---------- one claim ----------
    fn claim(&mut self, t: &str) -> Got<Claim> {
        let t = t.trim();
        if let Some((c, more)) = self.some_of(&t.replace(", and ", " and "))? {
            let Some(more) = more else { return Ok(c) };
            return Ok(Claim::And(vec![c, self.claim(&more)?]));
        }
        if let Some((a, b)) = ["one of "].iter().find_map(|w| strip(t, w)).filter(|r| r.contains(" is ")).map(|r| (format!("at least one of {r}"), format!("exactly one of {r}"))) {
            let (c, more) = (self.claim(&a)?, self.claim(&b)?);
            self.stronger = Some(more);
            return Ok(c);
        }
        if let Some(r) = t.split_once("either ").filter(|p| p.0.is_empty() || p.0.ends_with(" is ")).map(|(a, b)| format!("{a}{b}")) {
            let c = self.claim(&r)?;
            if let Claim::Or(v) = &c { self.stronger = Some(Claim::One(v.clone())); }
            return Ok(c);
        }
        if let Some((a, b)) = t.split_once(" are not both ").or_else(|| t.split_once(" are not all ")) { return Ok(self.claim(&format!("{a} are {b}"))?.negated()) }
        // `(x > 0 or y > 0)`
        if let Some(inside) = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|i| split(i, " or ").len() + split(i, " and ").len() > 2 && !i.contains(") (")) { return self.claim(inside) }
        for (w, or) in [(" or ", true), (" and ", false)] {
            let v = pieces(t, w);
            if v.len() < 2 || !or && ["the ", "sum of ", "product of ", "difference of ", "half ", "twice "].iter().any(|w| t.to_ascii_lowercase().starts_with(w)) { continue }
            // `n is not divisible by 2 or 3`: by neither of them
            let neither = or && not(&v[0]) && split(t, w)[1..].iter().all(|p| verb(p).is_none());
            let first = subject_of(&v[0]);
            if first.is_some() && v.iter().all(|p| subject_of(p) == first) { self.same = first.map(|s| (s.to_string(), None)); }
            let v = v.iter().map(|p| self.claim(p)).collect::<Got<Vec<_>>>()?;
            self.same = None;
            return Ok(if or && !neither { Claim::Or(v) } else { Claim::And(v) });
        }
        if let Some((a, b)) = t.split_once(" does not divide ") { return Ok(self.claim(&format!("{a} divides {b}"))?.negated()) }
        let low = t.to_ascii_lowercase();
        if let Some(k) = low.find(" divides ") {
            self.asked = true;
            let Some(m) = t[..k].trim().parse::<i64>().ok().filter(|m| (1..1000).contains(m)) else {
                let a = self.about(t[..k].trim())?;
                return Ok(Claim::Divides(a, self.about(t[k + 9..].trim())?));
            };
            return self.is_a(t[k + 9..].trim(), false, &format!("divisible by {m}"));
        }
        if let Some((s, never, what)) = [(" is never ", true), (" is not ", true), (" never ", true), (" are not ", true), (" are never ", true), (" is always ", false), (" are always ", false), (" are ", false), (" is ", false), (" leaves ", false)].iter().find_map(|(w, n)| { let k = low.find(w)?; let r = &t[k + w.len()..]; Some((t.get(..k)?, *n, if w.contains("leaves") || *w == " never " { format!("leaves {}", strip(r, "leaves ").unwrap_or(r.into())) } else { r.to_string() })) }) {
            let c = self.is_a(s.trim(), never, what.trim())?;
            self.asked = true;
            return Ok(c);
        }
        if let Some((n, z)) = t.split_once(" not ") { let (a, b) = (self.formula(n)?, self.formula(z)?); return Ok(Claim::Rel(Rel::Ne, a, b)) }
        // a < b <= c
        let mut list = vec![];
        let mut rest = t;
        while let Some((k, s, r)) = relation(rest) { list.push((self.formula(&rest[..k])?, Some(r))); rest = &rest[k + s.len()..]; }
        if list.is_empty() || list.len() > 3 { return Err(Stop::No) }
        list.push((self.formula(rest)?, None));
        let mut v: Vec<Claim> = list.windows(2).map(|w| Claim::Rel(w[0].1.unwrap(), w[0].0.clone(), w[1].0.clone())).collect();
        Ok(if v.len() == 1 { v.remove(0) } else { Claim::And(v) })
    }
    fn is_a(&mut self, s: &str, never: bool, what: &str) -> Got<Claim> {
        let num = |t: &str| t.trim().parse::<i64>().ok().filter(|n| (1..10_000).contains(n)).ok_or(Stop::No);
        for (w, r) in [("greater than or equal to ", Rel::Ge), ("less than or equal to ", Rel::Le), ("above ", Rel::Gt), ("greater than ", Rel::Gt), ("larger than ", Rel::Gt), ("bigger than ", Rel::Gt), ("below ", Rel::Lt), ("less than ", Rel::Lt), ("smaller than ", Rel::Lt), ("at least ", Rel::Ge), ("at most ", Rel::Le)] {
            if let Some(t) = strip(what, w).filter(|_| !never) { return Ok(Claim::Rel(r, self.about(s)?, self.formula(&t)?)) }
        }
        let typed = what;
        let low = what.to_ascii_lowercase();
        let what = low.as_str();
        match what { "positive" => return Ok(Claim::Rel(if never { Rel::Le } else { Rel::Gt }, self.about(s)?, Expr::from(0))), "negative" => return Ok(Claim::Rel(if never { Rel::Ge } else { Rel::Lt }, self.about(s)?, Expr::from(0))), "zero" | "0" => return Ok(Claim::Rel(if never { Rel::Ne } else { Rel::Eq }, self.about(s)?, Expr::from(0))), _ => {} }
        if ["irrational", "rational", "an irrational number", "a rational number", "a fraction"].contains(&what) && ROOTS.iter().any(|w| strip(s, w).is_some()) || what == "irrational" && !never || what == "rational" && never {
            let not = (what.contains("irrational")) == never;
            let k = s.to_ascii_lowercase();
            let k = ROOTS.iter().find_map(|w| k.strip_prefix(w)).ok_or(Stop::Word("irrational".into()))?;
            let c = Claim::NoRoot(k.trim_end_matches(')').trim().parse().ok().filter(|k| (0..1_000_000).contains(k)).ok_or(Stop::Word("irrational".into()))?);
            return Ok(if not { c.negated() } else { c });
        }
        let e = self.about(s)?;
        let rest = |of, by, rest| Ok(Claim::Rest { of, by, rest, never });
        // Of the form 3k + 2: the letter is any whole number
        if let Some(f) = what.strip_prefix("of the form ") {
            let f: String = f.chars().filter(|c| !matches!(c, ' ' | '*')).collect();
            let digits = f.find(|c: char| !c.is_ascii_digit()).unwrap_or(f.len());
            let (m, more) = f.split_at(digits);
            let more = more.strip_prefix(|c: char| c.is_ascii_alphabetic()).ok_or(Stop::No)?;
            let (m, r) = (num(m)?, if more.is_empty() { 0 } else { more.parse::<i64>().map_err(|_| Stop::No)? });
            return rest(e, m, r.rem_euclid(m));
        }
        if let Some(r) = what.strip_prefix("leaves remainder ") {
            let (r, m) = r.split_once(" when divided by ").ok_or(Stop::No)?;
            let (r, m) = (r.trim().parse::<i64>().map_err(|_| Stop::No)?, num(m)?);
            return if (0..m).contains(&r) { rest(e, m, r) } else { Err(Stop::No) };
        }
        if let Some(m) = ["divisible by ", "a multiple of ", "multiples of "].iter().find_map(|w| what.strip_prefix(w)) {
            if m.trim().parse::<i64>().is_ok() { return rest(e, num(m)?, 0) }
            let c = Claim::Divides(self.formula(&typed[typed.len() - m.len()..])?, e);
            return Ok(if never { c.negated() } else { c });
        }
        match what {
            "even" | "an even number" | "even numbers" => rest(e, 2, 0),
            "odd" | "an odd number" | "odd numbers" => rest(e, 2, 1),
            "prime" | "a prime" | "a prime number" | "primes" | "prime numbers" => Ok(if never { Claim::Prime(e).negated() } else { Claim::Prime(e) }),
            "a whole number" | "an integer" | "whole numbers" | "integers" | "whole" => Ok(if never { Claim::Whole(e).negated() } else { Claim::Whole(e) }),
            "a sum of two primes" | "the sum of two primes" | "the sum of two prime numbers" if !never => Ok(Claim::TwoPrimes(e)),
            // `the sum of the first n odd numbers is n^2`
            w if w.split(|c: char| !c.is_alphabetic()).all(|w| w.len() < 2) => {
                // `the sum of k^2 from 1 to n is ...` claims something, whatever is said around it
                self.asked |= e.head_name() == Some(DOTS);
                Ok(Claim::Rel(if never { Rel::Ne } else { Rel::Eq }, e, self.formula(typed)?))
            }
            _ => Err(Stop::Word(what.split(' ').rfind(|w| !w.is_empty()).unwrap_or(what).into())),
        }
    }
    fn new_letter(&mut self, sort: Sort) -> Got<Expr> {
        let n = self.fresh.iter().find(|n| !self.letters.iter().map(|l| &l.name).chain(&self.any).any(|l| **l == ***n)).ok_or(Stop::No)?.to_string();
        self.letter(&n, sort);
        Ok(Expr::sym(&n))
    }
    fn about(&mut self, s: &str) -> Got<Expr> {
        if let Some((_, Some(e))) = self.same.as_ref().filter(|m| m.0 == s) { return Ok(e.clone()) }
        let e = self.subject(s)?;
        if let Some((_, known)) = self.same.as_mut().filter(|m| m.0 == s) { *known = Some(e.clone()); }
        Ok(e)
    }
    /// What a sentence speaks about: a formula, or `the sum of two odd numbers`
    fn subject(&mut self, s: &str) -> Got<Expr> {
        let low = s.to_ascii_lowercase();
        let t = low.trim_start_matches("the ");
        if t.starts_with("sum of ") && t.contains(" from ") && t.contains(" to ") { return self.formula(s) }
        let call = |h: &str, v: Vec<Expr>| Expr::call(h, v);
        let kind = |me: &mut Self, w: &str| -> Got<Expr> {
            let (sort, with) = noun(article(w.trim())).map_err(Stop::Word)?;
            let x = me.new_letter(sort.unwrap_or(Sort::Whole))?;
            if sort.is_none() { me.any.extend(me.letters.pop().map(|l| l.name)); }
            me.given.extend(with.iter().map(|p| p.of(&x)));
            Ok(x)
        };
        // `half of an even number`, `twice the sum of two odd numbers`, `twice n`
        for (w, by) in [("half of ", Rat::frac(1, 2)), ("half ", Rat::frac(1, 2)), ("a third of ", Rat::frac(1, 3)), ("twice ", 2.into()), ("double ", 2.into()), ("two times ", 2.into()), ("three times ", 3.into()), ("triple ", 3.into()), ("four times ", 4.into()), ("cube of ", 0.into())] {
            let Some(r) = t.strip_prefix(w) else { continue };
            let x = if noun(article(r)).is_ok() && article(r) != r { kind(self, r)? } else { self.subject(&s[s.len() - r.len()..])? };
            return Ok(if by.is_zero() { call("Power", vec![x, 3.into()]) } else { call("Times", vec![Expr::rat(by), x]) });
        }
        // `the square of n + 1` has no noun
        let thing = |me: &mut Self, w: &str| if noun(article(w.trim())).is_ok() { kind(me, w) } else { me.formula(&s[w.as_ptr() as usize - low.as_ptr() as usize..][..w.len()]) };
        for (w, op) in [(" times ", "Times"), (" plus ", "Plus"), (" minus ", "Minus")] {
            let Some((a, b)) = t.split_once(w).filter(|(a, b)| [a, b].iter().all(|x| x.starts_with("a ") && x.len() > 2 || x.starts_with("an ") || noun(x).is_err())) else { continue };
            let (x, y) = (thing(self, a)?, thing(self, b)?);
            return Ok(if op == "Minus" { call("Plus", vec![x, call("Times", vec![(-1).into(), y])]) } else { call(op, vec![x, y]) });
        }
        for (w, op) in [("sum of ", "Plus"), ("product of ", "Times"), ("difference of ", "Minus"), ("square of ", "Square")] {
            let Some(r) = t.strip_prefix(w).filter(|r| !r.starts_with("the first ")) else { continue };
            if op == "Square" { let x = thing(self, r)?; return Ok(call("Power", vec![x, 2.into()])) }
            let count = |w: &str| match w { "two" => Some(2), "three" => Some(3), "four" => Some(4), "five" => Some(5), _ => None };
            let mut v = vec![];
            if let Some((n, what)) = r.split_once(' ').and_then(|(n, w)| Some((count(n)?, w))) {
                if let Some(what) = what.strip_prefix("consecutive ") {
                    let x = kind(self, what)?;
                    let step = if what.starts_with("even") || what.starts_with("odd") { 2 } else { 1 };
                    v.push(x.clone());
                    for k in 1..n { v.push(call("Plus", vec![x.clone(), (k * step).into()])); }
                } else { for _ in 0..n { v.push(kind(self, what)?); } }
            } else {
                let (a, b) = r.split_once(" and ").ok_or(Stop::No)?;
                v = vec![thing(self, a)?, thing(self, &r[r.len() - b.len()..])?];
            }
            return Ok(if op == "Minus" { call("Plus", vec![v[0].clone(), call("Times", vec![(-1).into(), v[1].clone()])]) } else { call(op, v) });
        }
        if let Some(r) = ["every ", "each ", "all ", "any "].iter().find_map(|w| low.strip_prefix(w)) {
            self.asked = true;
            // `every n is even`: the letter as it was typed
            if r.len() == 1 && r != "a" { return self.formula(&s[low.len() - 1..]) }
            let x = kind(self, r)?;
            return Ok(x);
        }
        self.formula(s)
    }
    fn formula(&mut self, t: &str) -> Got<Expr> {
        let t = t.trim();
        let body = strip(t, "the ").unwrap_or(t.into());
        if let Some(r) = strip(&body, "sum of the first ") {
            let (n, what) = r.split_once(' ').ok_or(Stop::No)?;
            let k = Expr::sym("k#");
            let two = |a: i64| Expr::call("Plus", vec![Expr::call("Times", vec![2.into(), k.clone()]), a.into()]);
            let term = match what { "odd numbers" | "odd natural numbers" => two(-1), "even numbers" => Expr::call("Times", vec![2.into(), k.clone()]), "whole numbers" | "natural numbers" | "numbers" => k.clone(), "squares" | "square numbers" | "cubes" | "cube numbers" => Expr::call("Power", vec![k.clone(), if what.starts_with('s') { 2.into() } else { 3.into() }]), _ => return Err(Stop::Word(what.into())) };
            let n = self.formula(n)?;
            self.asked = true;
            return Ok(Expr::call(DOTS, vec![term, Expr::call("List", vec![k, 1.into(), n]), Expr::str(t)]));
        }
        if let Some(r) = strip(&body, "sum of ").or(strip(&body, "sum ")) {
            let (what, r) = r.split_once(" from ").ok_or(Stop::No)?;
            let (from, to) = r.split_once(" to ").ok_or(Stop::No)?;
            let term = self.formula(what)?;
            let (from, to) = (self.formula(from)?, self.formula(to)?);
            let v: Vec<Arc<str>> = symbols(&term).into_iter().filter(|x| !symbols(&to).contains(x)).collect();
            let [k] = &v[..] else { return Err(Stop::No) };
            let term = term.subst_raw(&Expr::sym(k), &Expr::sym("k#"));
            return Ok(Expr::call(DOTS, vec![term, Expr::call("List", vec![Expr::sym("k#"), from, to]), Expr::str(t)]));
        }
        if t.contains("...") { return self.dots(t) }
        // the cube root of 2, log base 2 of 8
        let root = ["cube root of ", "third root of ", "fourth root of ", "4th root of ", "fifth root of ", "5th root of ", "cbrt("].iter().position(|w| strip(&body, w).is_some());
        if let Some(k) = root {
            let words = ["cube root of ", "third root of ", "fourth root of ", "4th root of ", "fifth root of ", "5th root of ", "cbrt"];
            let of = self.formula(&strip(&body, words[k]).ok_or(Stop::No)?)?;
            return Ok(Expr::call("Power", vec![of, Expr::rat(Rat::frac(1, [3, 3, 4, 4, 5, 5, 3][k]))]));
        }
        let e = quod_expr::parse_math(t).map_err(|e| {
            let w = e.msg.split(['“', '”']).nth(1).unwrap_or("").to_string();
            if w.is_empty() { Stop::No } else { Stop::Word(w) }
        })?;
        // The exponent 1/3 is one number
        let e = e.rebuild(&|_| false, &mut |t| match t.args_of("Power") { Some([b, n]) if !n.is_atom() => match value(n, &Values::new()) { Some(r) => Expr::call("Power", vec![b.clone(), Expr::rat(r)]), None => t }, _ => t });
        // x^(1/2) is the same root
        let half = Rat::frac(1, 2);
        let e = e.rebuild(&|_| false, &mut |t| match t.args_of("Power") { Some([b, n]) if n.as_rat().is_some_and(|r| r == half) => Expr::call("Sqrt", vec![b.clone()]), Some([b, n]) if b.is_sym("E") => Expr::call(EXP, vec![n.clone()]), _ => match t.args_of(LOG) {
            // The logarithm to the base b is ln(x)/ln(b)
            Some([b, x]) => { let ln = |t: &Expr| Expr::call(LOG, vec![t.clone()]); Expr::call("Times", vec![ln(x), Expr::call("Power", vec![ln(b), (-1).into()])]) }
            _ => t,
        } });
        let e = if e.any(&mut |t| matches!(t.head_name(), Some(EXP | LOG))) { e.rebuild(&|_| false, &mut |t| if t.is_sym("E") { Expr::call(EXP, vec![1.into()]) } else { t }) } else { e };
        check(&e)?;
        Ok(e)
    }
    /// 1 + 3 + 5 + ... + (2n - 1): the last term is the rule, and the first terms have to fit it. More may be added behind it
    fn dots(&mut self, t: &str) -> Got<Expr> {
        let v = split(t, "+");
        let k = v.iter().position(|p| *p == "...").filter(|k| *k > 0 && k + 2 <= v.len()).ok_or(Stop::No)?;
        if k + 2 < v.len() {
            let from = v[k + 2].as_ptr() as usize - t.as_ptr() as usize;
            let sum = self.dots(t[..from].trim_end().trim_end_matches('+').trim_end())?;
            let mut all = vec![sum];
            for p in &v[k + 2..] { all.push(self.formula(p)?); }
            return Ok(Expr::call("Plus", all));
        }
        let last = self.formula(v[k + 1])?;
        let first: Vec<Expr> = v[..k].iter().map(|p| self.formula(p)).collect::<Got<_>>()?;
        let names = symbols(&last);
        // 1 + r + r^2 + ... + r^n: the first terms fit for numbers in the place of r, and only one letter counts
        let fits = |n: &Arc<str>, s: i64| (0..3i64).all(|round| {
            let mut at: Values = names.iter().enumerate().map(|(j, x)| (x.clone(), Rat::frac(3 + 4 * j as i64 + round, 1 + round))).collect();
            first.iter().enumerate().all(|(j, e)| { at.insert(n.clone(), Rat::from(s + j as i64)); let v = value(&last, &at); at.remove(n); v.is_some_and(|v| Some(v) == value(e, &at)) })
        });
        let found: Vec<(&Arc<str>, i64)> = names.iter().filter_map(|n| Some((n, (0..=1).find(|s| fits(n, *s))?))).collect();
        let [(n, from)] = found[..] else { return Err(Stop::No) };
        let term = last.subst_raw(&Expr::sym(n), &Expr::sym("k#"));
        self.letter(n, Sort::Natural);
        Ok(Expr::call(DOTS, vec![term, Expr::call("List", vec![Expr::sym("k#"), from.into(), Expr::sym(n)]), Expr::str(t)]))
    }

    fn finish(&mut self, claim: Claim, given: Vec<Claim>) -> Got<Statement> {
        let all = || given.iter().chain([&claim]);
        // Who says `even` speaks of whole numbers. Who says `is a whole number` asks whether it is one, and only n and its neighbours are whole then
        let (mut whole, mut asks) = (vec![], false);
        for c in all() { c.each(&mut |c| match c { Claim::Rest { of: e, .. } | Claim::Prime(e) | Claim::TwoPrimes(e) => whole.extend(symbols(e)), Claim::Divides(a, b) => { whole.extend(symbols(a)); whole.extend(symbols(b)) } Claim::Whole(_) => asks = true, _ => {} }); }
        let counted = |x: &str| matches!(x.as_bytes(), [b'i'..=b'n', ..]);
        // "if n^2 is an integer then n is an integer" would say nothing about whole n
        let wanted = |x: &Arc<str>| matches!(&claim, Claim::Whole(e) if e.as_sym().is_some_and(|s| *s.name() == **x));
        let mut letters: Vec<Letter> = vec![];
        for e in all().flat_map(Claim::formulas) {
            check(e)?;
            for x in symbols(e) {
                if letters.iter().any(|l| l.name == x) { continue }
                let said = self.letters.iter().find(|l| l.name == x).map(|l| l.sort);
                let sort = said.unwrap_or(if whole.contains(&x) || asks && counted(&x) && !self.any.contains(&x) && !wanted(&x) { Sort::Whole } else { Sort::Real });
                letters.push(Letter { name: x, sort });
            }
        }
        // The ends of sums are counted, and exponents too if nobody said more. 2^x may be meant for every x
        let real = |x: &str| matches!(x.as_bytes(), [b'r'..=b'z', ..]);
        let from_0 = |x: &Arc<str>| given.iter().any(|g| matches!(g, Claim::Rel(Rel::Gt | Rel::Ge, a, b) if a.as_sym().is_some_and(|s| *s.name() == **x) && b.as_rat().is_some_and(|r| !r.is_neg())));
        let below_0 = |x: &Arc<str>| given.iter().any(|g| matches!(g, Claim::Rel(r, a, b) if a.as_sym().is_some_and(|s| *s.name() == **x) && (matches!(r, Rel::Lt | Rel::Le) || b.as_rat().is_some_and(|b| b.is_neg()))));
        for e in all().flat_map(Claim::formulas) { e.any(&mut |t| {
            let (n, sum) = match (t.head_name(), t.args()) { (Some(FACTORIAL), [n]) => (Some(n.clone()), true), (Some("Power"), [_, n]) => (Some(n.clone()), false), (Some(DOTS), [_, r, _]) => (r.args().get(2).cloned(), true), _ => (None, false) };
            for x in n.iter().flat_map(symbols) { if let Some(l) = letters.iter_mut().find(|l| l.name == x) {
                let said = self.letters.iter().find(|l| l.name == x).map(|l| l.sort);
                if said.is_none() && !sum && below_0(&x) { l.sort = Sort::Whole; }
                else if sum || said.is_none() && !real(&x) || l.sort == Sort::Whole && from_0(&x) { l.sort = Sort::Natural }
            } }
            false
        }); }
        // Who asks for primes "for n below 20" counts, and does not think of numbers below 0
        for l in &mut letters { if l.sort == Sort::Whole && counted(&l.name) && !self.letters.iter().any(|x| x.name == l.name) && all().any(|c| { let mut prime = false; c.each(&mut |c| if let Claim::Prime(e) = c { prime |= e.as_sym().is_none() && symbols(e).contains(&l.name) }); prime }) && given.iter().any(|g| matches!(g, Claim::Rel(Rel::Lt | Rel::Le, a, b) if a.as_sym().is_some_and(|s| *s.name() == *l.name) && b.as_rat().is_some_and(|r| !r.is_neg()))) { l.sort = Sort::Natural; } }
        // n! has a meaning here for natural numbers only
        let real = |x: &Arc<str>| letters.iter().any(|l| l.name == *x && l.sort == Sort::Real);
        if all().flat_map(Claim::formulas).any(|e| e.any(&mut |t| t.args_of(FACTORIAL).is_some_and(|a| symbols(&a[0]).iter().any(real)))) { return Err(Stop::Kind("n! is read here for natural numbers n only, and this speaks of real ones.")) }
        Ok(Statement { there: self.there, letters, given, added: 0, claim })
    }
}
/// Letters with their kind, what is said of each, and a condition
struct Group { sort: Option<Sort>, with: Vec<Prop>, names: Vec<String>, more: String }
/// `real x and natural n`: several lists of letters, each with its kind
fn groups(t: &str) -> Option<Vec<Group>> {
    let t = ["every ", "all ", "any ", "each "].iter().find_map(|w| strip(t, w)).unwrap_or(t.trim().into());
    for w in [" with ", " where ", " such that "] {
        let Some((all, more)) = t.split_once(w) else { continue };
        let mut v = groups(all)?;
        let last = v.last_mut().filter(|l| l.more.is_empty())?;
        last.more = more.into();
        return Some(v);
    }
    if let Some(one) = letters_of(&t) { return Some(vec![one]) }
    [" and ", ", "].iter().flat_map(|w| t.match_indices(w)).find_map(|(k, w)| {
        let (first, more) = (letters_of(&t[..k])?, groups(&t[k + w.len()..])?);
        (first.sort.is_some() && more[0].sort.is_some()).then(|| std::iter::once(first).chain(more).collect())
    })
}
/// `real numbers a and b`, `odd n`, `primes p`, `positive a`, `a, b`
fn letters_of(t: &str) -> Option<Group> {
    // As many words as belong to a noun
    let t = t.trim();
    let ends = || t.match_indices(' ').map(|m| m.0);
    let k = ends().filter(|k| noun(&t[..*k]).is_ok()).last().map_or(0, |k| k + 1);
    let (sort, with) = noun(&t[..k]).ok()?;
    let rest = t[k..].trim();
    // `n above 2` and `x > 0` keep their condition
    let (list, more) = match relation(rest) { Some((k, _, _)) => (rest[..k].trim(), rest), None => (rest, "") };
    let mut names = vec![];
    for p in list.replace(" and ", ",").split(',').map(str::trim).filter(|p| !p.is_empty()) {
        if p.chars().count() > 2 || !p.chars().next()?.is_alphabetic() { return None }
        names.push(p.to_string());
    }
    (!names.is_empty()).then_some(Group { sort, with, names, more: more.into() })
}
/// Where the verb of a claim begins
fn verb(p: &str) -> Option<usize> { [" is ", " are ", " leaves ", " never ", " divides ", " does ", " not "].iter().filter_map(|w| p.find(w)).chain(relation(p).map(|r| r.0)).min() }
fn not(p: &str) -> bool { p.contains(" not ") || p.contains(" never ") }
/// Pieces of t between the word, where each gets what it shares with its neighbours: `a and b > 0`, `n is even or odd`,
/// `n is divisible by 4 and 6`, `n leaves remainder 0 or 1 when divided by 4`
fn pieces(t: &str, w: &str) -> Vec<String> {
    let mut v: Vec<String> = split(t, w).into_iter().map(String::from).collect();
    // What stands before the verb of the last one belongs to all letters before it. `a and b are odd`: one after the other is odd
    for k in (0..v.len().saturating_sub(1)).rev() {
        let letter = |p: &str| p.chars().count() <= 2 && p.starts_with(char::is_alphabetic);
        let next = v[k + 1].clone();
        if let Some(at) = verb(&next).filter(|at| letter(v[k].trim_start_matches("both ")) && letter(next[..*at].trim())) { v[k] = format!("{}{}", v[k].trim_start_matches("both "), &next[at..]); }
    }
    let divided = v.last().and_then(|p| p.find(" when divided by ").map(|k| p[k..].to_string()));
    for k in 1..v.len() {
        if verb(&v[k]).is_some() || verb(&v[k - 1]).is_none() { continue }
        let (before, p) = (v[k - 1].clone(), v[k].clone());
        // `not divisible by 2 and 3` is said of both and of each, and `is 1 or is not 2 or 3` in two ways as well: not read
        if not(&before) && (w == " and " || !not(&v[0])) { continue }
        let number = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
        v[k] = if let (Some(d), Some(at)) = (&divided, before.find("remainder ").filter(|_| number(p.trim_end_matches(divided.as_deref().unwrap_or(""))))) {
            if !before.ends_with(d.as_str()) { v[k - 1] = format!("{before}{d}"); }
            format!("{}{}{d}", &before[..at + 10], p.trim_end_matches(d.as_str()))
        } else if let Some(at) = before.rfind(" by ").filter(|_| number(p.trim_start_matches("by "))) {
            format!("{} by {}", &before[..at], p.trim_start_matches("by "))
        } else if let Some(at) = before.find(" is ") { format!("{} is {p}", &before[..at]) } else { p };
    }
    // `are` for one of them
    if w == " and " || w == " or " { for p in &mut v { *p = p.replacen(" are both ", " is ", 1).replacen(" are ", " is ", 1); } }
    v
}
/// What `every whole number is even` speaks about
fn subject_of(p: &str) -> Option<&str> { p.find(" is ").map(|k| p[..k].trim()) }
/// The letters of a formula, in the order in which they are written
pub fn symbols(e: &Expr) -> Vec<Arc<str>> {
    let mut out: Vec<Arc<str>> = vec![];
    fn go(e: &Expr, out: &mut Vec<Arc<str>>) {
        if let Some(s) = e.as_sym() { let n: Arc<str> = s.name().into(); if !n.ends_with('#') && !out.contains(&n) { out.push(n); } }
        if let Node::Fn(..) = e.node() { e.args().iter().for_each(|a| go(a, out)); }
    }
    go(e, &mut out);
    out
}
/// Is there a `log` without a base?
/// C(n, 2) is n (n - 1)/2, and log_b(x) is written log_b (x), as the reader of formulas knows it
fn chosen(t: &str) -> Option<String> {
    let mut out = t.to_string();
    let mut from = 0;
    while let Some(k) = out[from..].find("C(").map(|k| from + k) {
        from = k + 2;
        if out[..k].ends_with(char::is_alphanumeric) { continue }
        let Some((n, r)) = out[k + 2..].split_once(')').map(|x| x.0).and_then(|i| i.split_once(',')) else { continue };
        let (n, r) = (n.trim().to_string(), r.trim().to_string());
        // Numbers alone are counted by the older readers
        let Some(r) = r.parse::<i64>().ok().filter(|r| (0..=6).contains(r) && n.contains(char::is_alphabetic) && !n.contains('(')) else { continue };
        let end = k + 2 + out[k + 2..].find(')')? + 1;
        let top = (0..r).map(|j| if j == 0 { format!("({n})") } else { format!("({n} - {j})") }).collect::<Vec<_>>().join("*");
        let new = if r == 0 { "1".to_string() } else { format!("({top}/{})", (1..=r).product::<i64>()) };
        out.replace_range(k..end, &new);
    }
    let mut k = 0;
    while let Some(j) = out[k..].find("log_").map(|j| k + j + 4) {
        k = j;
        let b = out[j..].as_bytes();
        if b.first().is_some_and(u8::is_ascii_lowercase) && b.get(1) == Some(&b'(') { out.insert(j + 1, ' '); }
    }
    (out != t).then_some(out)
}
fn bare_log(t: &str) -> bool {
    let t = t.to_ascii_lowercase();
    t.match_indices("log").any(|(k, _)| !t[..k].ends_with(|c: char| c.is_alphabetic()) && !t[k + 3..].starts_with(['_', '1', '2']) && !t[k + 3..].trim_start().starts_with("base "))
}
/// Whether each side is a sum of logarithms times numbers and letters. Then another base above 1 changes both sides by the same factor
fn any_base(s: &Statement) -> bool {
    s.all_claims().all(|c| { let mut good = true; c.each(&mut |c| good &= match c {
        Claim::Rel(_, a, b) if [a, b].iter().any(|e| e.any(&mut |t| t.head_name() == Some(LOG))) => {
            let mut g = quod_poly::convert::Gens::default();
            [a, b].iter().all(|e| quod_poly::convert::to_poly(e, &mut g).is_some_and(|p| {
                let logs: Vec<bool> = g.all().iter().map(|t| t.head_name() == Some(LOG)).collect();
                p.terms().all(|(m, _)| m.iter().zip(&logs).filter(|x| *x.1).map(|x| *x.0).sum::<u32>() == 1)
            })) && g.all().iter().all(|t| t.head_name() == Some(LOG) && !t.args()[0].any(&mut |t| t.head_name() == Some(LOG)) || t.as_sym().is_some())
        }
        c => c.formulas().iter().all(|e| !e.any(&mut |t| t.head_name() == Some(LOG))),
    }); good })
}
/// A formula that stands alone, as in `the function x^3 + x`
pub(crate) fn formula(t: &str) -> Option<Expr> {
    let mut r = Reader { letters: vec![], given: vec![], asked: false, fresh: vec![], any: vec![], every: false, same: None, there: false, stronger: None, unless: false };
    r.formula(&tidy(t)).ok()
}
/// Only what has a meaning here
fn check(e: &Expr) -> Got<()> {
    if e.as_rat().is_some() { return Ok(()) }
    if let Some(s) = e.as_sym() { return match s.name() { "E" => Err(Stop::Word("e".into())), "Pi" => Err(Stop::Word("pi".into())), n if n.ends_with('#') || may_be_letter(n) => Ok(()), n => Err(Stop::Word(n.to_string())) } }
    match (e.head_name(), e.args()) {
        (Some("Plus" | "Times"), a) => a.iter().try_for_each(check),
        (Some("Power"), [b, n]) => { check(b)?; if n.as_rat().is_some_and(|r| !r.is_int() && r.den().to_i64().is_none_or(|d| d > 12)) { return Err(Stop::Word(quod_expr::powers(&e.to_string()))) } check(n) }
        (Some("Sqrt" | "Abs" | FACTORIAL | EXP | LOG | "Sin" | "Cos" | "Tan"), [a]) => check(a),
        (Some(DOTS), [t, r, _]) => { check(t)?; r.args().iter().try_for_each(check) }
        (Some(h), _) => Err(Stop::Word(h.to_ascii_lowercase())),
        _ => Err(Stop::Word(e.to_string())),
    }
}
