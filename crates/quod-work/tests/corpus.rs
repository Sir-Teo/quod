//! Worked solutions, half of them with one planted error. `tests/referee.py` confirms the
//! intended verdict of each case with SymPy; this test only compares Quod's report with it.
use quod_work::{check_work, Status};

struct Case {
    id: String,
    text: String,
    /// Line of the planted error.
    expect: Option<usize>,
    /// Line that is true only under a condition: it must be neither green nor red.
    doubt: Option<usize>,
    slip: Option<String>,
}
fn cases(file: &str) -> Vec<Case> {
    let mut out: Vec<Case> = vec![];
    for l in file.lines() {
        if let Some(h) = l.strip_prefix("## ") {
            let w: Vec<&str> = h.split_whitespace().collect();
            let line = |kind: &str| (w[1] == kind).then(|| w[2].parse().unwrap());
            out.push(Case { id: w[0].into(), text: String::new(), expect: line("break"), doubt: line("cond"), slip: w.get(3).map(|s| s.to_string()) });
        } else if !l.starts_with('#') || l.starts_with("##") {
            let c = out.last_mut().unwrap();
            c.text += l;
            c.text.push('\n');
        }
    }
    out
}
fn grade(file: &str, least: usize) {
    let cs = cases(file);
    let (mut red, mut hit, mut planted, mut named, mut nameable) = (vec![], 0, 0, 0, 0);
    let (mut missed, mut wrong_line, mut unnamed) = (vec![], vec![], vec![]);
    let (mut judged, mut unsure) = (0, vec![]);
    for c in &cs {
        let r = check_work(&c.text);
        for l in &r.lines {
            if !matches!(l.status, Status::Prose | Status::Given) {
                judged += 1;
            }
            if matches!(l.status, Status::CannotTell | Status::Conditional) {
                unsure.push(format!("{}:{}", c.id, l.number));
            }
        }
        match (c.expect, r.first_break) {
            (None, None) => {}
            (None, Some(n)) => red.push(format!("{}:{n}", c.id)),
            (Some(n), got) => {
                planted += 1;
                match got {
                    Some(m) if m == n => hit += 1,
                    Some(m) if m < n => red.push(format!("{}:{m}", c.id)),
                    Some(m) => wrong_line.push(format!("{}:{m}", c.id)),
                    None => missed.push(c.id.clone()),
                }
                if let Some(s) = &c.slip {
                    nameable += 1;
                    let got = r.lines.iter().flat_map(|l| &l.checks).find(|k| k.status == Status::Breaks).and_then(|k| k.slip).map(|s| s.id);
                    if got == Some(s.as_str()) { named += 1 } else { unnamed.push(format!("{}: {:?}", c.id, got)) }
                }
            }
        }
        if let Some(n) = c.doubt {
            let got = r.lines.iter().find(|l| l.number == n).map(|l| l.status);
            assert!(matches!(got, Some(Status::Conditional | Status::CannotTell)), "{}: line {n} is {got:?}", c.id);
        }
        // iron rule: every break carries evidence
        for k in r.lines.iter().flat_map(|l| &l.checks).filter(|k| k.status == Status::Breaks) {
            assert!(k.witness.is_some(), "{}: a break without a witness: {}", c.id, k.why);
        }
    }
    println!("{} cases, {planted} with a planted error", cs.len());
    println!("false red: {} {red:?}", red.len());
    println!("first error found on its line: {hit}/{planted}; later line {wrong_line:?}; missed {missed:?}");
    println!("slip named: {named}/{nameable}; {unnamed:?}");
    println!("cannot tell or conditional: {}/{judged} lines {unsure:?}", unsure.len());
    assert!(cs.len() >= least);
    assert!(red.is_empty(), "right work was called wrong: {red:?}");
    assert!(hit * 100 >= planted * 90, "{hit}/{planted}");
}
#[test]
fn planted_errors_are_found_and_right_work_stays_green() {
    grade(include_str!("corpus.txt"), 100);
}
/// Written after the rules above were settled.
#[test]
fn second_set() {
    grade(include_str!("heldout.txt"), 60);
}
#[test]
fn third_set() {
    grade(include_str!("heldout2.txt"), 60);
}
#[test]
fn fourth_set() {
    grade(include_str!("heldout3.txt"), 40);
}
#[test]
fn fifth_set() {
    grade(include_str!("heldout4.txt"), 40);
}
/// First runs of the later sets are recorded in the crate documentation; every case that failed
/// then has been fixed since, so these are regression tests now.
#[test]
fn sixth_set() {
    grade(include_str!("heldout5.txt"), 40);
}
#[test]
fn seventh_set() {
    grade(include_str!("heldout6.txt"), 84);
}
#[test]
fn eighth_set() {
    grade(include_str!("heldout7.txt"), 60);
}
#[test]
fn ninth_set() {
    grade(include_str!("heldout8.txt"), 50);
}
/// Written against the crate by a second reader. On the first run 5 right solutions of 154 were
/// called wrong and 15 errors came back green; both files are regression tests now.
#[test]
fn tenth_set() {
    grade(include_str!("adversary.txt"), 300);
}
/// The same reader after those repairs, in six batches: 12 right solutions of 170 were called
/// wrong when first run, five of them over function names such as v'(t).
#[test]
fn eleventh_set() {
    grade(include_str!("adversary2.txt"), 260);
}
