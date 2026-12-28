//! The examples of all pages, worked out: many at a time, each by itself, as the page of the program answers them.
use super::show::{self, How, Shown};
use crate::{door, everyday};
use quod_host::{gate, System};
use std::collections::HashMap;
use std::sync::Arc;

pub type Answers = HashMap<String, Arc<Shown>>;

pub struct Job {
    pub text: String,
    pub how: How,
    /// The answer that it has to have, in the words of tests/ask/everyday.tsv.
    pub want: Option<&'static str>,
}
/// Pages with examples stand one folder below the first page of the documentation, so what an answer links to is the same for all.
pub fn all(s: &System, jobs: &[Job]) -> Answers {
    let cx = everyday::context();
    let one = |Job { text, how, want }: &Job| {
        let mut brain = s.kernel();
        // Examples that work with files get the ones that the gate lends
        brain.lend_outside(Arc::new(quod_host::shelf::Shelf::example()));
        let page = door::open(s, text, &cx, &mut brain).0.finish(&mut brain);
        Shown { unlike: unlike(s, text, &page), wrong: want.is_some_and(|w| everyday::judge(&page, w).0 != everyday::How::Right), ..show::page(&page, *how) }
    };
    let all = gate::each(jobs, |job| {
        // A picture has so many seconds, and they may not do. So there is a second try
        let shown = Some(one(job)).filter(|a| !a.is_empty()).unwrap_or_else(|| one(job));
        (job.text.clone(), Arc::new(shown))
    });
    all.into_iter().collect()
}
/// A page reads a line of the language as the notebook does, or one of the two is mistaken. Compared is what a page calls a
/// plain result; equations and the like have forms of their own there.
fn unlike(s: &System, text: &str, page: &quod_ask::Page) -> Option<String> {
    if !text.contains('[') {
        return None;
    }
    let mut k = s.kernel();
    k.lend_outside(Arc::new(quod_host::shelf::Shelf::example()));
    let r = k.input(text).ok()?;
    let a = page.answer.as_ref().filter(|a| a.title == "Result");
    match (r.value(), a.map(|a| &a.lines[..])) {
        (Ok(v), None) if page.problem.is_some() => Some(v.to_string()),
        (Err(m), Some(_)) => Some(format!("no: {}", m.text)),
        (Ok(v), Some([l])) => l.math.as_ref().filter(|m| *m != v && m.head_name() == v.head_name() && !v.any(&mut |t| t.as_real().is_some())).map(|_| v.to_string()),
        _ => None,
    }
}
