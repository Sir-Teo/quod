//! `tests.tsv` has a text and what it becomes: "= text" is the question in Quod's words, "! text" a refusal with the form that works, and "-"
//! says that this is no notation of another program and goes on as it is.
use super::*;

fn said(t: &str) -> String {
    match notation(&t.replace('⏎', "\n")) {
        None => "-".into(),
        Some(Notation::To(s)) => format!("= {}", s.text.replace('\n', "\\n")),
        Some(Notation::Stop(_, form)) => format!("! {}", form.unwrap_or_default()),
    }
}
#[test]
fn texts_become_what_they_mean() {
    let (mut n, mut bad) = (0, vec![]);
    for l in include_str!("tests.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with("# ")) {
        let (text, want) = l.split_once('\t').unwrap_or((l, "?"));
        let got = said(text);
        n += 1;
        if got.trim() != want.trim() { bad.push(format!("{text}\t{got}")) }
    }
    assert!(n > 200 && bad.is_empty(), "{} of {n}:\n{}", bad.len(), bad.join("\n"));
}
/// A question in Quod's language or in words is not read a second time as something else.
#[test]
fn what_it_becomes_stays_as_it_is() {
    for l in include_str!("tests.tsv").lines().filter(|l| !l.starts_with("# ")) {
        let Some(q) = l.split_once("\t= ").map(|x| x.1).filter(|q| !q.starts_with("matlab")) else { continue };
        if let Some(Notation::To(s)) = notation(q) { assert!(words::math(&s.text) == words::math(q) || s.text == *q, "{q} becomes {}", s.text) }
        assert!(!matches!(notation(q), Some(Notation::Stop(..))), "{q}");
    }
}
#[test]
fn every_line_of_the_table_is_read() {
    let lines = include_str!("../../data/notation.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).count();
    assert_eq!(table().rows.len(), lines);
    for (n, r) in &table().rows { assert!(r.to.starts_with('~') || quod_expr::parse(r.to).is_ok(), "{n:?} {}", r.to) }
}
