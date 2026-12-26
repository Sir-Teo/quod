//! The proofs line by line of tests/sheets.tsv: no wrong line is ever said to follow, every right line above it is, and whole
//! proofs come out complete, with a file that the checker accepts for the statement itself.
use quod_prove::sheet::{sheet, Mark, Sheet};

fn part(title: &str) -> Vec<(&'static str, Sheet)> {
    let all = include_str!("../../../tests/sheets.tsv").split("\n## ").find(|p| p.starts_with(title)).expect("a part of the file");
    all.lines().skip(1).filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| { let (s, t) = l.split_once(" | ").expect("a line below the statement"); (l, sheet(&t.replace(" | ", "\n"), s)) }).collect()
}
fn holds(m: Mark) -> bool { matches!(m, Mark::Follows | Mark::Given | Mark::Part | Mark::Word) }

#[test]
fn wrong_lines_do_not_follow() {
    let all = part("wrong lines");
    assert!(all.len() > 110);
    let mut against = 0;
    for (l, s) in &all {
        assert_eq!(s.stop, None, "{l}");
        let [above @ .., last] = &s.lines[..] else { panic!("no lines: {l}") };
        assert!(!holds(last.mark), "{l}\n{last:?}");
        assert!(!s.complete && s.file.is_none(), "{l}");
        against += usize::from(last.mark == Mark::Wrong);
        // What it rests on was no lucky misreading of the lines above
        if last.mark == Mark::Wrong { assert!(above.iter().all(|l| holds(l.mark)), "{l}\n{above:?}"); }
    }
    // For most of them there are numbers
    assert!(against * 100 >= all.len() * 90, "{against} of {}", all.len());
}
/// A proof with something wrong, missing or supposed without right in it, however near its end is
#[test]
fn what_is_not_whole_is_not_complete() {
    let all = part("never complete");
    assert!(all.len() > 60);
    for (l, s) in &all { assert!(!s.complete && s.file.is_none() && (s.stop.is_some() || !s.open.is_empty()), "{l}\n{:?}", s.lines); }
}
#[test]
fn whole_proofs_are_complete() {
    for (l, s) in part("whole proofs") {
        for x in &s.lines { assert!(holds(x.mark), "{l}\n{x:?}"); }
        if !s.own { println!("by the machine: {l}"); }
        // The lines of the pupil are the proof in the file, with a lemma for "every fraction can be reduced"
        assert!(s.own || !l.contains("irrational"), "{l}");
        assert!(s.complete && s.open.is_empty(), "{l}\n{:?}", s.open);
        let f = s.file.expect("a file");
        assert_eq!(quod_proof::check(&f.text, &quod_proof::Limits::default()).expect("accepted"), [f.said.clone()], "{l}");
        assert!(quod_prove::lean::lean(&f.text).is_some(), "{l}");
        // It is the statement that is proved, not something near it
        let (first, _) = l.split_once(" | ").expect("a statement");
        if let Some(quod_prove::Outcome::Proved(g) | quod_prove::Outcome::TrueIf(_, g)) = quod_prove::judge(first).map(|j| j.outcome) {
            // The page proves equations between all numbers without saying that they are real
            let bare = |t: &str| { let mut t = t.to_string(); while let Some(k) = t.find(" is real then ") { let from = t[..k].rfind("if ").expect("a condition"); t.replace_range(from..k + 14, ""); } t };
            assert_eq!(bare(&f.said.then), bare(&g.said.then), "{l}");
        }
    }
}
/// Every whole proof without one of its lines: it may stay complete, but only with a file; and no line behind may turn wrong
#[test]
fn a_missing_line_makes_nothing_wrong() {
    for (l, _) in part("whole proofs") {
        let v: Vec<&str> = l.split(" | ").collect();
        for k in 1..v.len() {
            let rest: Vec<&str> = v[1..].iter().enumerate().filter(|(j, _)| j + 1 != k).map(|(_, l)| *l).collect();
            let s = sheet(&rest.join("\n"), v[0]);
            assert_eq!(s.complete, s.file.is_some(), "{l} without {}", v[k]);
            // Without the head of a part the lines below it stand somewhere else
            if v.get(k + 1).is_some_and(|l| l.starts_with('=')) { continue }
            let heads = ["case", "suppose", "start", "step", "from", "by", "base"];
            if !heads.iter().any(|h| v[k].to_lowercase().starts_with(h)) { assert!(s.lines.iter().all(|l| l.mark != Mark::Wrong), "{l} without {}\n{:?}", v[k], s.lines); }
        }
    }
}
