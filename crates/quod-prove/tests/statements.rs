//! The statements of tests/proofs.tsv: the forty of the plan come out as wanted, nothing false is ever called proved, and most of
//! the true ones are proved. Every accepted file is asked for its sentence again.
use quod_prove::{judge, laws, Outcome};
use std::time::{Duration, Instant};

#[allow(dead_code)]
#[path = "../examples/lemmas.rs"]
mod lemmas;

fn part(title: &str) -> Vec<&'static str> {
    let all = include_str!("../../../tests/proofs.tsv").split("\n## ").find(|p| p.starts_with(title)).expect("a part of the file");
    all.lines().skip(1).filter(|l| !l.is_empty() && !l.starts_with('#')).collect()
}
fn word(o: &Outcome) -> &'static str {
    match o {
        Outcome::Proved(_) => "proved",
        Outcome::TrueIf(..) => "true if",
        Outcome::Follows(..) => "follows",
        Outcome::False(..) | Outcome::Fails(_) | Outcome::Apart(_) | Outcome::Tried(false, _) => "false",
        Outcome::DoesNotFollow { .. } => "does not follow",
        Outcome::Shown(..) | Outcome::Tried(true, _) => "shown",
        Outcome::Refuted(..) => "refuted",
        Outcome::CannotTell(_) | Outcome::Said(_) => "cannot tell",
        Outcome::Unread(_) => "not read",
        Outcome::AskedBack(..) => "asked back",
    }
}
/// The answer in a word, and the longest that one took. In a build without optimisation nothing is said about time
fn asked(t: &str, slow: &mut Vec<String>) -> &'static str {
    let start = Instant::now();
    let j = judge(t);
    if start.elapsed() > Duration::from_secs(2) && !cfg!(debug_assertions) { slow.push(t.into()); }
    let Some(j) = j else { return "no statement" };
    if let Outcome::Proved(f) | Outcome::TrueIf(_, f) | Outcome::Follows(_, f) | Outcome::Shown(_, Some(f)) | Outcome::Refuted(_, f) = &j.outcome {
        let said = quod_proof::check(&f.text, &quod_proof::Limits::default()).expect("the checker accepts the file");
        assert_eq!(said, [f.said.clone()], "{t}");
        // A file with suppositions is never called proved
        assert_eq!(said[0].ifs.is_empty(), !matches!(j.outcome, Outcome::Follows(..)), "{t}");
        assert!(f.text.is_ascii() && quod_prove::lean::lean(&f.text).is_some(), "{t}");
    }
    word(&j.outcome)
}
#[test]
fn the_forty_of_the_plan() {
    let (all, mut slow, mut other) = (part("the 40"), vec![], vec![]);
    assert_eq!(all.len(), 40);
    for l in all {
        let f: Vec<&str> = l.split('\t').collect();
        // These two need figures. The door has them: crates/quod-all/tests/proofs.rs
        let figures = f[0] == "a source says" || f[1].starts_with("Germany");
        let w = asked(f[1], &mut slow);
        if w != if figures { "no statement" } else { f[0] } { other.push(format!("{}: {w}, not {}", f[1], f[0])); }
    }
    assert!(other.is_empty() && slow.is_empty(), "{other:#?} longer than two seconds: {slow:#?}");
}
#[test]
fn nothing_false_is_proved() {
    let (all, mut slow) = (part("false"), vec![]);
    assert_eq!(all.len(), 200);
    let said: Vec<_> = all.iter().map(|t| (*t, asked(t, &mut slow))).filter(|(_, w)| ["proved", "true if", "follows"].contains(w)).collect();
    assert!(said.is_empty(), "{said:#?}");
    let found = all.iter().filter(|t| asked(t, &mut slow) == "false").count();
    assert!(found >= 195 && slow.is_empty(), "numbers for {found} of 200; longer than two seconds: {slow:#?}");
}
#[test]
fn most_of_what_is_true_is_proved() {
    let (all, mut slow) = (part("true"), vec![]);
    assert_eq!(all.len(), 200);
    let (yes, no): (Vec<_>, Vec<_>) = all.iter().map(|t| (*t, asked(t, &mut slow))).partition(|(_, w)| ["proved", "true if"].contains(w));
    assert!(no.iter().all(|(_, w)| *w != "false"), "{no:#?}");
    assert!(yes.len() >= 195 && slow.is_empty(), "{} of 200; not proved: {no:#?}; longer than two seconds: {slow:#?}", yes.len());
}
/// If and only if, unless, exactly one, neither, there is, divides, primes, roots, absolute values, physics in words
#[test]
fn the_second_slice() {
    let (yes, no, mut slow) = (part("the second slice: true"), part("the second slice: false"), vec![]);
    assert_eq!((yes.len(), no.len()), (100, 100));
    let ask = |v: Vec<&'static str>, slow: &mut Vec<String>, good: &[&str], bad: &[&str]| {
        let all: Vec<_> = v.into_iter().map(|t| (t, asked(t, slow))).collect();
        let wrong: Vec<_> = all.iter().filter(|(_, w)| bad.contains(w)).collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
        all.iter().filter(|(_, w)| good.contains(w)).count()
    };
    let (yes_words, no_words) = (["proved", "true if", "follows", "shown"], ["false", "does not follow", "refuted"]);
    let (y, n) = (ask(yes, &mut slow, &yes_words, &no_words), ask(no, &mut slow, &no_words, &yes_words));
    assert!(y == 100 && n >= 97 && slow.is_empty(), "{y} true ones shown, {n} false ones refused; longer than two seconds: {slow:#?}");
}
/// Each has its answer in the table. No false one is proved, whatever the table says
#[test]
fn the_later_slices() {
    let mut slow = vec![];
    let (wrong_for_true, wrong_for_false) = (["false", "does not follow", "refuted", ""], ["proved", "true if", "follows", "shown"]);
    for (title, least, bad) in [("the third slice: true", 80, wrong_for_true), ("the third slice: false", 80, wrong_for_false), ("the fourth slice: true", 30, wrong_for_true), ("the fourth slice: false", 15, wrong_for_false), ("the fifth slice: true", 40, wrong_for_true), ("the fifth slice: false", 200, wrong_for_false), ("the sixth slice: true", 300, wrong_for_true), ("the sixth slice: false", 428, wrong_for_false), ("the seventh slice: true", 157, wrong_for_true), ("the seventh slice: false", 347, wrong_for_false), ("the eighth slice: true", 126, wrong_for_true), ("the eighth slice: false", 327, wrong_for_false)] {
        let list: Vec<_> = part(title).into_iter().map(|l| l.split_once('\t').expect("an answer and a statement")).collect();
        assert!(list.len() >= least, "{title}: {}", list.len());
        let wrong: Vec<_> = list.iter().map(|(w, t)| (*w, asked(t, &mut slow), *t)).filter(|(w, said, _)| w != said || bad.contains(said)).collect();
        assert!(wrong.is_empty(), "{title}: {wrong:#?}");
    }
    assert!(slow.is_empty(), "longer than two seconds: {slow:#?}");
}
/// Without the signs of the keyboard u and n stand for union and intersection, but only between sets
#[test]
fn sets_without_their_signs() {
    let list = part("sets as a keyboard");
    assert_eq!(list.len(), 5);
    for l in list { let (w, t) = l.split_once('\t').expect("an answer and a statement"); assert_eq!(asked(t, &mut vec![]), w, "{t}"); }
}
/// In `F = 3 m` the m is a mass and no metre, and a rule that can be read in two ways is asked back
#[test]
fn what_may_be_meant_otherwise() {
    for (t, w) in [
        ("by Newton's second law: if F = 3 m then a = 3", "follows"), ("by Newton's second law: if F = 3 m then a = 4", "does not follow"),
        ("by kinetic energy: if v is 3 m/s and m is 2 kg then K = 9 J", "follows"), ("why has 2 kg at 3 m/s an energy of 10 J", "does not follow"),
        ("there are infinitely many primes", "proved"), ("there are only finitely many primes", "refuted"),
        ("half of an even number is a whole number", "proved"), ("half of an even number is even", "false"),
        ("sqrt(x^2) = |x|", "proved"), ("sqrt(x^2) = x", "false"), ("sqrt(x)^2 = x", "true if"),
    ] {
        assert_eq!(asked(t, &mut vec![]), w, "{t}");
    }
}
/// The lemmas stand in the repository as text, because that is what people and other checkers read
#[test]
fn the_lemmas_are_what_the_program_writes() {
    assert!(lemmas::make() == include_str!("../src/lemmas.proof"), "run: cargo run -p quod-prove --example lemmas > crates/quod-prove/src/lemmas.proof");
}
/// A law is only as good as its wording. When a person has compared one with its source, the name and the day go into laws.txt
#[test]
fn the_laws_say_who_has_read_them() {
    assert_eq!(laws::book().len(), 29);
    for l in laws::book() {
        assert!(["law", "definition", "model"].contains(&l.kind.as_str()) && [&l.says, &l.holds, &l.source, &l.read_by].iter().all(|t| !t.is_empty()) && l.revision > 0, "{}", l.name);
    }
}
/// Without one of the laws that an answer names, it does not follow any more
#[test]
fn every_law_that_is_named_is_needed() {
    let Some(Outcome::Follows(given, f)) = judge("work to bring 2 kg from rest to 3 m/s is 9 J").map(|j| j.outcome) else { panic!() };
    assert_eq!(given.len(), 6);
    for g in f.text.lines().filter(|l| l.contains(" as ") && l.ends_with('"') && !l.contains("\"unit: ")) {
        let id = g.split(' ').next().unwrap();
        let without: String = f.text.lines().filter(|l| *l != g).map(|l| format!("{l}\n")).collect();
        assert!(quod_proof::check(&without, &quod_proof::Limits::default()).is_err(), "{id} is not needed");
    }
}
/// Dividing by 0 has no value. An answer may not depend on which one somebody gives it
#[test]
fn nothing_is_said_about_one_over_zero() {
    for t in ["1/0 = 0", "is it true that x/x = 1", "is it true that x (1/x) = 1", "is it true that 0 (1/x) = 0", "is it true that 1/0 = 1/0", "is it true that x/0 = 0"] {
        let w = judge(t).map_or("no statement", |j| word(&j.outcome));
        assert!(!["proved", "follows"].contains(&w), "{t}: {w}");
    }
}
/// The steps can be right and the sentence another one than was asked. Then only the reading can show it
#[test]
fn what_is_read_is_what_was_said() {
    let (mut slow, mut other) = (vec![], vec![]);
    for l in part("said and read") {
        let f: Vec<&str> = l.split('\t').collect();
        let (w, j) = (asked(f[1], &mut slow), judge(f[1]));
        let reading = j.map_or(String::new(), |j| j.reading);
        if w != f[0] || !reading.contains(f[2]) { other.push(format!("{}: {w}, not {}: {reading}", f[1], f[0])); }
    }
    assert!(other.is_empty() && slow.is_empty(), "{other:#?} longer than two seconds: {slow:#?}");
}
/// What says nothing is not called proved without a word, and a law that nothing rests on is not named as if it did
#[test]
fn nothing_hollow() {
    let hollow = |t: &str| quod_prove::hollow(judge(t).expect(t).statement.as_ref().expect(t));
    for t in ["if x > 2 and x < 1 then x = 7", "a^3 > b^3 if a > b > 0 and a < 0", "if x^2 = -1 then x = 5"] { assert!(hollow(t), "{t}"); }
    for t in ["if x > 1 then x > 0", "x^2 >= 0", "if x^2 = 4 then x = 2 or x = -2"] { assert!(!hollow(t), "{t}"); }
    let reading = |t: &str| judge(t).expect(t).reading;
    assert!(reading("by friction: work to bring m from rest to v is m v^2/2").contains("Not needed for it: sliding friction"));
    assert!(!reading("by Newton's second law: F = m a").contains("Not needed"));
    assert!(reading("by Newton's second law: if F > 0 then a > 0").contains("if F > 0, then a > 0"));
}
/// The axiom `either` speaks of a statement p. In the Lean file it stays one, also if the question calls a number p
#[test]
fn a_number_called_p_is_no_statement() {
    let Some(Outcome::Proved(f)) = quod_prove::judge("if p is prime and p is even then p = 2").map(|j| j.outcome) else { panic!("not proved") };
    assert!(f.text.contains("\nletter p\n") && f.text.contains(" ax either"));
    let lean = quod_prove::lean::lean(&f.text).expect("a file");
    assert!(lean.contains("(∀ (b0 : Prop), ((Quod.or b0) (Quod.not b0))) := Quod.ax_either"));
}
