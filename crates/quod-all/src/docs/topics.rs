//! Examples by topic: questions that people really ask, with the answers of the program.
use crate::everyday;
use quod_host::System;

pub struct Topic {
    pub name: &'static str,
    pub title: &'static str,
    pub sentence: &'static str,
    pub group: &'static str,
    /// What is in the group, in a line.
    pub about: &'static str,
    /// Question and answer that it has to have; none for the questions of an author.
    pub questions: Vec<(String, Option<&'static str>)>,
}
const TOPICS: &str = include_str!("topics.tsv");
/// Not more questions of authors than this on one topic: whoever wants them all finds them at the functions.
const MORE: usize = 24;

/// The topics, and what is wrong with their file.
pub fn all(s: &System) -> (Vec<Topic>, Vec<String>) {
    let (mut faults, mut group) = (vec![], ("", ""));
    let mut rows = vec![];
    for l in TOPICS.lines().filter(|l| !l.is_empty()) {
        if let Some(g) = l.strip_prefix("## ") {
            group = g.split_once('\t').unwrap_or_else(|| {
                faults.push(format!("topics.tsv: the group {g} has no line that says what is in it"));
                (g, "")
            });
        } else if !l.starts_with("# ") {
            match l.split('\t').collect::<Vec<_>>()[..] { [a, b, c, d] => rows.push((group, a, b, c, d)), _ => faults.push(format!("topics.tsv: {l} has not four parts")) }
        }
    }
    let questions = everyday::questions();
    // `school@solve ...` begins at this question and ends where another topic begins
    let places: Vec<(&str, &str)> = rows.iter().flat_map(|r| parts(r.4)).filter_map(|p| p.split_once('@')).collect();
    let mut found = vec![0; places.len()];
    let mut of: Vec<(&str, &'static str, &'static str)> = vec![];
    let mut now = "";
    let mut area = "";
    for (a, q, want) in &questions {
        if area != *a {
            (area, now) = (a, a);
        }
        if let Some(k) = places.iter().position(|(x, y)| x == a && y == q) {
            found[k] += 1;
            now = places[k].1;
        }
        of.push((now, q, want));
    }
    places.iter().zip(&found).filter(|p| *p.1 != 1).for_each(|((a, q), _)| faults.push(format!("topics.tsv: {a} has no question \"{q}\"")));
    let topics = rows.into_iter().map(|((group, about), name, title, sentence, from)| {
        let mut v: Vec<(String, Option<&'static str>)> = vec![];
        for p in parts(from) {
            if let Some(a) = p.strip_prefix('+') {
                v.extend(authors(s, a).into_iter().filter(|q| !v.iter().any(|x| x.0 == *q)).take(MORE).map(|q| (q, None)).collect::<Vec<_>>());
                continue;
            }
            let at = p.split_once('@').map_or(p, |x| x.1);
            if !p.contains('@') && !questions.iter().any(|q| q.0 == p) {
                faults.push(format!("topics.tsv: tests/ask/everyday.tsv has no section {p}"));
            }
            v.extend(of.iter().filter(|q| q.0 == at).map(|q| (q.1.to_string(), Some(q.2))));
        }
        Topic { name, title, sentence, group, about, questions: v }
    }).collect();
    (topics, faults)
}
fn parts(t: &'static str) -> impl Iterator<Item = &'static str> {
    t.split(" | ").map(str::trim)
}
/// The questions in words among the examples of an area, one of each entry.
fn authors(s: &System, area: &str) -> Vec<String> {
    let t = &s.reader.table;
    let mut seen: Vec<*const quod_area::Entry> = vec![];
    t.of_area(area).map(|k| t.at(k)).filter(|f| f.off.is_empty()).filter_map(|f| {
        if seen.contains(&std::ptr::from_ref(f.entry)) {
            return None;
        }
        seen.push(f.entry);
        f.entry.examples.iter().find(|(q, a)| !a.starts_with("refused") && !q.contains(['[', '{', '='])).map(|q| q.0.to_string())
    }).collect()
}
/// Words of a question that say nothing about its topic.
pub const COMMON: &[&str] = &["a", "an", "the", "of", "is", "in", "to", "and", "or", "for", "with", "from", "by", "on", "at", "as", "it", "what", "how", "many", "much", "do", "does", "i", "if", "my", "are", "be", "between", "that", "this", "than", "which", "whats", "me", "you"];
