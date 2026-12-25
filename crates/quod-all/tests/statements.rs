//! A hundred statements, half of them false, over all functions that answer with True or False: none may be answered the wrong
//! way round, none may carry a higher mark than was earned, and the record that is saved says the same as the screen.
use quod_ask::Context;
use quod_kernel::{Basis, Grade, Kernel};
use std::sync::LazyLock;

static SYSTEM: LazyLock<quod_host::System> = LazyLock::new(quod_all::system);
/// How much each mark says, highest first.
fn rank(g: &str) -> usize {
    ["proved", "exact", "certified", "sourced", "checked", "unverified", "noclaim"].iter().position(|x| *x == g).unwrap_or(6)
}
fn name(g: Grade) -> String {
    format!("{g:?}").to_lowercase()
}
#[test]
fn no_statement_is_marked_higher_than_it_was_shown() {
    let (mut bad, mut open) = (vec![], vec![]);
    for l in include_str!("statements.tsv").lines().filter(|l| !l.starts_with('#')) {
        let [truth, most, q] = l.split('\t').collect::<Vec<_>>()[..] else { panic!("{l}") };
        let right = if truth == "T" { "True" } else { "False" };
        let mut k = SYSTEM.kernel();
        let r = match quod_all::reply(&mut k, q, &Context::default()) {
            Ok(t) => t.reply,
            Err(m) => {
                open.push(format!("{q}: {m}"));
                continue;
            }
        };
        // An equation with an unknown is a question for its solutions, and these words say that it holds for all of them or none
        let said = match r.words.as_deref() {
            Some("True wherever both sides are defined") => "True".into(),
            Some("There are no solutions") => "False".into(),
            _ => r.value.as_ref().map_or(String::new(), |v| v.to_string()),
        };
        if ["True", "False"].contains(&said.as_str()) {
            if said != right || rank(&name(r.grade)) < rank(most) {
                bad.push(format!("{q}: {said}, {:?}, and it is {right}, at most {most}", r.grade));
            }
        } else {
            open.push(format!("{q}: {said} {:?}", r.words));
        }
        if let Some(rec) = &r.record {
            if rank(&name(rec.grade())) > rank(&name(r.grade)) {
                bad.push(format!("{q}: the screen says {:?} and the record {:?}", r.grade, rec.grade()));
            }
        }
    }
    println!("without an answer:\n{}", open.join("\n"));
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
    assert!(open.len() <= 8, "{} have no answer:\n{}", open.len(), open.join("\n"));
}
/// What an integral between two ends rests on was not all seen by the checker, and neither was a value that a function gave
/// before the checker was asked.
#[test]
fn proved_is_what_the_checker_saw() {
    for (q, most) in [
        ("Integrate[x^2, {x, 0, 1}]", Grade::Certified),
        ("Integrate[Sin[x], {x, 0, Pi}]", Grade::Certified),
        ("Integrate[Zeta[2] x, x]", Grade::Exact),
        ("D[Zeta[2] x^3, x]", Grade::Exact),
        ("Integrate[x^2, x]", Grade::Proved),
        ("a = Zeta[2]; Integrate[a x, x]", Grade::Exact),
        ("Expand[(x + 1)^3]", Grade::Proved),
    ] {
        let mut k = SYSTEM.kernel();
        let r = quod_all::reply(&mut k, q, &Context::default()).unwrap().reply;
        let rec = r.record.as_ref().expect(q);
        assert_eq!((r.grade, rec.grade()), (most, most), "{q}");
        let saved = String::from_utf8_lossy(&rec.save()).contains(&format!("{most:?}"));
        assert!(saved, "{q}: the saved record says something else");
    }
    assert!(Basis::Certified < Basis::Taught && Basis::Taught < Basis::Exact);
}
/// A name that stands for every number is none itself, and a test of it is no answer about the numbers.
#[test]
fn a_test_of_an_unknown_waits_for_numbers() {
    let value = |q: &str| {
        let mut k: Kernel = SYSTEM.kernel();
        k.input(q).map(|r| r.value().map_or_else(|e| format!("refused: {}", e.text), |v| v.to_string())).unwrap()
    };
    for (q, a) in [
        ("Solve[PrimeQ[p] && p^2 - 5 p + 6 == 0, p]", "{{p -> 2}, {p -> 3}}"),
        ("Solve[EvenQ[p] && p^2 - 5 p + 6 == 0, p]", "{{p -> 2}}"),
        ("Reduce[OddQ[p] && p^2 - 5 p + 6 == 0, p]", "p == 3"),
        ("FindInstance[PrimeQ[p] && p > 10, p]", "{{p -> 11}}"),
        ("Assuming[Element[n, Integers], EvenQ[2 n]]", "True"),
        ("EvenQ[n]", "False"),
        ("Select[{1, 2, a, 4}, EvenQ]", "{2, 4}"),
    ] {
        assert_eq!(value(q), a, "{q}");
    }
    for q in ["Resolve[ForAll[n, Exists[p, PrimeQ[p] && p > n]]]", "Minimize[{x^2, IntegerQ[x] && x > 1/2}, x]", "Maximize[{x, PrimeQ[x] && x < 10}, x]", "Reduce[PrimeQ[p], p]", "Solve[x == a && PrimeQ[x], x]"] {
        assert!(value(q).starts_with("refused"), "{q}: {}", value(q));
    }
}
