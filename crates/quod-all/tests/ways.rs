//! Sentences in which everything hangs on which number is which, as the web page reads them.
use quod_all::{door::open, everyday::{context, judge, How}};
use quod_ask::Grade;

/// `tests/ways.tsv`: the truths were worked out before the first run.
#[test]
fn nothing_is_read_the_wrong_way_round() {
    let s = quod_all::system();
    let (mut wrong, mut n) = (vec![], 0);
    for l in include_str!("../../../tests/ways.tsv").lines().filter(|l| !l.starts_with('#')) {
        let (q, want) = l.split_once('\t').unwrap_or_else(|| panic!("{l}"));
        n += 1;
        let p = open(&s, q, &context(), &mut s.kernel()).0.page;
        let silent = p.answer.is_none() && p.problem.is_some();
        let good = want.split(" || ").any(|w| match w {
            "refuse" => silent,
            "guess" => silent || p.answer.as_ref().is_some_and(|a| a.grade == Grade::NO_CLAIM),
            w => matches!(judge(&p, w).0, How::Right),
        });
        if !good { wrong.push(format!("{q}\n    wants {want}, says {}", judge(&p, want).1)) }
    }
    assert!(wrong.is_empty() && n > 80, "{} of {n}:\n{}", wrong.len(), wrong.join("\n"));
}
/// A word that was replaced by another may be the wrong one, so what comes of it has no grade.
#[test]
fn a_guess_has_no_grade() {
    let s = quod_all::system();
    for q in ["integrte x^2 from 0 to 3", "derivitive of x^3", "factr 360"] {
        let mut brain = s.kernel();
        // The cards that come later do not bring the grade back
        let p = open(&s, q, &context(), &mut brain).0.finish(&mut brain);
        if let Some(a) = &p.answer { assert!(p.reading.corrected.iter().all(|(a, b)| quod_ask::sure(a, b)) || a.grade == Grade::NO_CLAIM, "{q}: {:?}", a.grade) }
    }
}
/// What a wording left out hangs on the sentence and the question made from it, and on nothing that was asked before.
#[test]
fn what_is_left_out_comes_from_the_sentence() {
    let left = quod_ask::left("blue paper costs 12 plus 12 vat", "12 plus 12");
    assert!(left.iter().any(|w| w == "blue paper"), "{left:?}");
    let polite = quod_ask::left("please tell me blue paper costs 12 plus 12 vat?", "12 plus 12");
    assert!(!polite.is_empty() && polite.iter().all(|w| !w.contains("please")), "{polite:?}");
    for from in ["12 + 12", "12 plus 12", "costs 12"] { assert_eq!(quod_ask::left(from, "12 plus 12"), Vec::<String>::new(), "{from}") }
}
/// The part of a statement is asked for its answer alone. Questions like it are not looked for, because that goes through the examples of all
/// entries, and "what percent of 80 is 12" would have to wait for them.
#[test]
fn a_part_brings_no_questions_like_it() {
    let s = quod_all::system();
    let whole = open(&s, "what percent of 80", &context(), &mut s.kernel()).0.page.problem.expect("a refusal");
    let part = quod_all::door::part(&s, "what percent of 80", &context(), &mut s.kernel()).page.problem.expect("a refusal");
    assert!(!whole.nearest.is_empty() && part.nearest.is_empty(), "{:?}, {:?}", whole.nearest, part.nearest);
    assert!(matches!(judge(&open(&s, "what percent of 80 is 12", &context(), &mut s.kernel()).0.page, "15%").0, How::Right));
}
