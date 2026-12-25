//! The tutorials in docs/tutorials, run from top to bottom by the real engine, and their exercises solved.
//!
//! A cell that is meant to be refused has the attribute `refused=yes`. A cell that waits for the reader's answer has the
//! right one in the attribute `solution`: with it, every line that begins with `check[` has to say "Right", and without it none may.
//! With the solution of a proof its cell has to say that the proof is complete.
#![cfg(feature = "engine")]
use quod_notebook::engine::{reader, Quod};
use quod_notebook::*;
use std::path::{Path, PathBuf};

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/tutorials")
}
/// The lines of an order file without its headings.
fn listed(dir: &Path) -> Vec<String> {
    let t = std::fs::read_to_string(dir.join("order.txt")).unwrap();
    t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(String::from).collect()
}
fn engine() -> Quod {
    Quod { cx: quod_ask::Context::of_locale("en-GB", Some((2026, 12, 24))), ..Quod::default() }
}
/// What a cell answers, in words.
fn said(c: &Cell) -> String {
    let one = |o: &Output| o.error.clone().map(|e| format!("! {e}")).or(o.words.clone()).or(o.result.clone()).unwrap_or_default();
    c.outputs.iter().map(one).collect::<Vec<_>>().join("; ")
}
fn checks(n: &Notebook) -> Vec<(String, String)> {
    n.cells.iter().filter(|c| c.kind == Kind::Code && c.source.starts_with("check[") && !c.source.contains('=')).map(|c| (c.id.clone(), said(c))).collect()
}
/// Names of the sentence that came back as letters: `a*area*of*square*with` is not an answer.
fn echoes(c: &Cell) -> bool {
    let words: Vec<&str> = c.source.split(|x: char| !x.is_alphanumeric()).filter(|w| w.len() > 1 && w.chars().all(char::is_alphabetic)).collect();
    c.outputs.iter().filter_map(|o| o.result.as_deref()).any(|r| r.split('*').filter(|f| words.contains(f)).count() > 2)
}
fn faults(name: &str) -> Vec<String> {
    let mut v = vec![];
    let src = std::fs::read_to_string(folder().join(format!("{name}.quod"))).unwrap();
    let (n, notes) = match parse_with_notes(&src) {
        Ok(r) => r,
        Err(m) => return vec![m],
    };
    v.extend(notes);
    if write(&n, Outputs::Omit) != src {
        v.push("the file is not written as the notebook writes it".into());
    }
    if n.cells.first().is_none_or(|c| c.kind != Kind::Heading(1) || c.source != n.title) {
        v.push("the first cell has to be the title".into());
    }
    if n.cells.get(1).is_none_or(|c| c.kind != Kind::Text) {
        v.push("the second cell has to say what the page is about".into());
    }
    let solutions: Vec<(String, String)> = n.cells.iter().filter_map(|c| Some((c.id.clone(), c.attr("solution")?.to_string()))).collect();
    let mut s = Session::new(n, reader);
    let mut e = engine();
    s.request_all();
    s.run_with(&mut e, || true);
    for k in 0..s.notebook().cells.len() {
        let (status, problem) = (s.status(k), s.problem(k));
        let c = &s.notebook().cells[k];
        if !c.kind.runs() {
            continue;
        }
        let bad = status == Status::Failed || c.outputs.iter().any(|o| o.error.is_some());
        if bad != (c.attr("refused") == Some("yes")) {
            v.push(format!("{}: {} {} {}", c.id, c.source, if bad { "gives" } else { "should be refused and gives" }, problem.map_or(said(c), |p| p.0)));
        } else if !bad && status != Status::Fresh {
            v.push(format!("{}: {} is {}", c.id, c.source, status.name()));
        } else if echoes(c) {
            v.push(format!("{}: {} came back as a product of its words", c.id, c.source));
        }
    }
    v.extend(checks(s.notebook()).into_iter().filter(|c| c.1.starts_with("\"Right")).map(|c| format!("{}: solved before anybody did anything", c.0)));
    if solutions.is_empty() {
        v.push("there is no exercise".into());
    }
    let proofs: Vec<String> = s.notebook().cells.iter().filter(|c| c.attr("look") == Some("proof") && c.attr("solution").is_some()).map(|c| c.id.clone()).collect();
    for (id, text) in solutions {
        s.edit(Edit::Source { id, text }).unwrap();
    }
    s.request_all();
    s.run_with(&mut e, || true);
    let open = s.notebook().cells.iter().filter(|c| proofs.contains(&c.id) && !said(c).contains("The proof is complete"));
    v.extend(open.map(|c| format!("{}: with the solution it says {}", c.id, said(c))));
    v.extend(checks(s.notebook()).into_iter().filter(|c| !c.1.starts_with("\"Right")).map(|c| format!("{}: with the solutions it says {}", c.0, c.1)));
    v
}

#[test]
fn tutorials_run_and_their_exercises_can_be_solved() {
    let names = listed(&folder());
    let mut there: Vec<String> = std::fs::read_dir(folder()).unwrap().filter_map(|f| f.unwrap().file_name().to_str()?.strip_suffix(".quod").map(String::from)).collect();
    there.sort();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(sorted, there, "order.txt names every tutorial once");
    // Each has an engine of its own, so they can run side by side
    let all: Vec<String> = std::thread::scope(|t| {
        let runs: Vec<_> = names.iter().map(|n| (n, std::thread::Builder::new().stack_size(1 << 28).spawn_scoped(t, || faults(n)).unwrap())).collect();
        runs.into_iter().flat_map(|(n, r)| r.join().unwrap().into_iter().map(move |f| format!("{n}: {f}"))).collect()
    });
    assert!(all.is_empty(), "\n{}", all.join("\n"));
}
