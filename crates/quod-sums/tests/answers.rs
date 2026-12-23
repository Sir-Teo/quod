//! Expected answers for a long list of calls. 716 of the 814 values were compared with mpmath,
//! independently of this crate: finite sums added term by term, series summed, transforms
//! integrated, recurrences and differential equations substituted back. The rest are refusals
//! (57) and answers without an automatic comparison, such as impulses, growth rates and
//! verdicts, which were read by hand. A later review completed the conditions of 45 rows.
//! Columns: call, status, value, conditions.
use quod_expr::parse;

fn part(i: usize) {
    let mut bad = vec![];
    for l in include_str!("answers.tsv").lines().skip(i).step_by(3) {
        let c: Vec<&str> = l.split('\t').collect();
        let o = quod_sums::call(&parse(c[0]).unwrap()).unwrap();
        let v = o.value.as_ref().map_or("-".into(), |v| v.to_string());
        let s = format!("{:?}", o.status);
        let w = o.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ; ");
        assert!(!o.reason.is_empty() && !o.read.is_empty(), "{l}");
        assert_eq!(o.value.is_none(), s == "Refused", "{l}");
        if (s.as_str(), v.as_str(), w.as_str()) != (c[1], c[2], c[3]) {
            bad.push(format!("{}\n  was {} {} {}\n  now {s} {v} {w}", c[0], c[1], c[2], c[3]));
        }
    }
    assert!(bad.is_empty(), "{} changed\n{}", bad.len(), bad.join("\n"));
}
#[test]
fn answers_1() {
    part(0);
}
#[test]
fn answers_2() {
    part(1);
}
#[test]
fn answers_3() {
    part(2);
}
