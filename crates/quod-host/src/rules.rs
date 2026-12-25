//! The rules that a working names. Each is an entry with a sentence, and each is at work in an example: in one that its
//! author wrote for it, or else in the first one of its area whose working names it. So the page of a rule shows it as it is
//! used, and a rule that nothing uses is found.
use crate::page::limits;
use crate::System;
use quod_area::Body;
use quod_kernel::Step;
use std::sync::Arc;

/// The examples of an area with the rules that their workings name, those of the rules themselves first. An area without rules has
/// none: most have no working to show, and all of theirs would have to be worked out to find that.
pub fn at_work(s: &System, area: &str) -> Vec<(&'static str, Vec<&'static str>)> {
    let t = &s.reader.table;
    let Some(a) = t.areas.iter().find(|a| a.name == area) else { return vec![] };
    let of_rules = |r: bool| a.entries.iter().filter(move |e| matches!(e.body, Body::Rule(..)) == r).flat_map(|e| e.examples).map(|e| e.0);
    if !a.entries.iter().any(|e| matches!(e.body, Body::Rule(..))) {
        return vec![];
    }
    of_rules(true).chain(of_rules(false)).filter_map(|q| {
        let call = if q.contains('[') { quod_expr::parse(q).ok()? } else { s.reader.read(q).readings.first()?.expr.clone() };
        let mut k = s.kernel();
        k.lend_outside(Arc::new(crate::shelf::Shelf::example()));
        k.explain(true);
        let mut v = vec![];
        lines(s, k.answer(&call, limits(100_000_000)).steps(), &mut v);
        (!v.is_empty()).then_some((q, v))
    }).collect()
}
fn lines(s: &System, steps: &[Step], out: &mut Vec<&'static str>) {
    for x in steps {
        out.extend(s.reader.table.rule(x.rule).map(|r| r.sig));
        lines(s, &x.inner, out);
    }
}
/// The names in quotes that the text of a program hands to `step` and to `Line::new` as the rule: also those of a branch that
/// no example takes. A name that is kept in a variable is seen when it is used, by the gate.
pub fn named(source: &str) -> Vec<&str> {
    let mut v = vec![];
    for (k, w) in source.match_indices(".step(").chain(source.match_indices("Line::new(")) {
        let (mut depth, rest) = (0, &source[k + w.len()..]);
        // A name that opens a list of arguments ends at the first comma outside of brackets
        let end = rest.char_indices().find(|(_, c)| { depth += match c { '(' | '{' | '[' => 1, ')' | '}' | ']' => -1, _ => 0 }; depth < 0 || depth == 0 && *c == ',' }).map_or(rest.len(), |x| x.0);
        v.extend(rest[..end].split('"').skip(1).step_by(2).filter(|n| n.starts_with(char::is_uppercase) && n.chars().all(char::is_alphanumeric)));
    }
    v
}
#[test]
fn names_are_found_in_both_branches() {
    let t = r#"cx.step(if s < f(0, 1) { "Below" } else { "Above" }, put("Not", x), y); cx.line(Line { x, ..Line::new("Other", a, b) }); cx.step(rule, "No", v)"#;
    assert_eq!(named(t), ["Below", "Above", "Other"]);
}
