//! What the program says to thousands of questions, as a file: `quod-all answers FILE`. Made before a change and after it,
//! `diff` shows what the change does to answers, and that nothing else moved. `quod-all retold FILE` is the smaller sister:
//! what the sentences are turned into before anybody works out something.
//!
//! The questions are the examples of the documentation, tests/ask, tests/trust, the statements of tests/proofs.tsv, the proofs of
//! tests/sheets.tsv, tests/stories.tsv, tests/ways.tsv and the specimens of quod-ask. Words behind the file choose:
//! `ask/units`, `trust`, `stories`, `docs` take what begins with them, `1/20` every twentieth, the same ones each time, and
//! `@FILE` the lines of a file.
use crate::docs;
use crate::door;
use quod_host::{gate, System};
use std::collections::BTreeSet;
use std::path::Path;

/// `ask/units` for tests/ask/units.tsv, with the questions of the file. Several questions of one session stay together.
fn files() -> Vec<(String, Vec<String>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests");
    let tables = |folder: &str| {
        let there = std::fs::read_dir(root.join(folder)).into_iter().flatten().flatten();
        let mut v: Vec<String> = there.filter_map(|f| Some(format!("{folder}/{}", f.file_name().to_str()?.strip_suffix(".tsv")?))).collect();
        v.sort();
        v
    };
    // The question is the first column of a table. In front of a statement stands what is wanted, and a sheet has several lines
    let first = |l: &str| l.split('\t').next().unwrap_or(l).replace("\\n", "\n");
    let behind = |l: &str| l.split('\t').nth(1).unwrap_or(l).to_string();
    let sheet = |l: &str| l.replace(" | ", "\n");
    let own: [(&str, &dyn Fn(&str) -> String); 4] = [("proofs", &behind), ("sheets", &sheet), ("stories", &first), ("ways", &first)];
    let names = tables("ask").into_iter().chain(tables("trust")).map(|n| (n, &first as &dyn Fn(&str) -> String)).chain(own.map(|(n, f)| (n.to_string(), f)));
    names.filter_map(|(n, read)| {
        let t = std::fs::read_to_string(root.join(format!("{n}.tsv"))).ok()?;
        let lines = t.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(read).collect();
        Some((n, lines))
    }).chain([("specimens".into(), quod_ask::specimens())]).collect()
}
/// One of so many, by the text itself: another question more or less does not change which ones are taken.
fn drawn(text: &str, of: u64) -> bool {
    text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)) % of == 0
}
/// The questions, each once and sorted. An error names the word that chooses nothing.
pub fn questions(s: &System, only: &[String]) -> Result<Vec<String>, String> {
    let share = only.iter().filter_map(|w| w.strip_prefix("1/")?.parse().ok().filter(|n| *n > 0)).next_back().unwrap_or(1);
    let own = |w: &str| w.strip_prefix('@').map(|f| std::fs::read_to_string(f).map(|t| (w.to_string(), t.lines().filter(|l| !l.trim().is_empty()).map(|l| l.replace("\\n", "\n")).collect())).map_err(|e| format!("{f}: {e}")));
    let parts: Vec<&str> = only.iter().filter(|w| !w.starts_with("1/")).map(String::as_str).collect();
    let mut all = files();
    for f in parts.iter().filter_map(|w| own(w)) {
        all.push(f?)
    }
    // To know the examples of the rules, all workings with rules are worked out: only if they are wanted
    if parts.is_empty() || parts.iter().any(|p| "docs".starts_with(p)) {
        all.push(("docs".into(), docs::jobs(s, &docs::sources()).into_iter().map(|j| j.text).collect()));
    }
    if let Some(p) = parts.iter().find(|p| !all.iter().any(|(n, _)| n.starts_with(**p))) {
        return Err(format!("There are no questions called {p}. There are docs, {}, and 1/20 for every twentieth", all.iter().map(|a| a.0.as_str()).filter(|n| *n != "docs").collect::<Vec<_>>().join(", ")));
    }
    let taken = all.into_iter().filter(|(n, _)| parts.is_empty() || parts.iter().any(|p| n.starts_with(p))).flat_map(|a| a.1);
    Ok(taken.filter(|t| drawn(t, share)).collect::<BTreeSet<_>>().into_iter().collect())
}
/// Several questions in one session, as in tests/ask.
fn session(text: &str) -> impl Iterator<Item = &str> {
    text.split(" ;;; ")
}
fn line(t: &str) -> String {
    t.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t")
}
const FAULT: &str = "a fault of the program";
/// The entries that said a question in other words: "late: stairs". A pattern is its own name
fn said_by(by: &[quod_ask::By]) -> String {
    by.iter().map(|(list, entry)| if entry.is_empty() { list.to_string() } else { format!("{list}: {entry}") }).collect::<Vec<_>>().join("; ")
}
/// One line for each question: the question, who answered, the areas that can read it, who said it in other words, and the whole page.
pub fn answers(s: &System, texts: &[String]) -> Vec<String> {
    let cx = crate::everyday::context();
    let mut v = gate::each(texts, |text| {
        let one = || {
            let mut brain = s.kernel();
            // Examples that work with files get the ones that the gate lends
            brain.lend_outside(std::sync::Arc::new(quod_host::shelf::Shelf::example()));
            let (mut by, mut pages, mut said) = (vec![], vec![], vec![]);
            for q in session(text) {
                let (a, b) = door::open(s, q, &cx, &mut brain);
                by.push(format!("{b:?}"));
                let page = a.finish(&mut brain);
                said.extend(page.reading.by.iter().copied());
                pages.push(page.json().replace('\n', "\\n"));
            }
            (by.join(" "), said_by(&said), pages.join(" ;;; "))
        };
        let areas = || session(text).flat_map(|q| s.reader.read(q).readings).filter_map(|r| r.form).map(|k| s.reader.table.at(k).area).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(" ");
        // Somebody waits for this file: a fault of the program in one question is a line in it, also one that the door catches
        // and the reader alone does not
        let (by, said, pages) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(one)).unwrap_or_else(|_| (FAULT.into(), String::new(), String::new()));
        let areas = std::panic::catch_unwind(std::panic::AssertUnwindSafe(areas)).unwrap_or_else(|_| FAULT.into());
        format!("{}\t{by}\t{areas}\t{said}\t{pages}", line(text))
    });
    v.sort();
    v
}
/// What the first readers make of the sentences: a line for each other wording, with the list it comes from and the note that
/// the page would have. Nothing is evaluated.
pub fn retold(texts: &[String]) -> Vec<String> {
    let texts: BTreeSet<&str> = texts.iter().flat_map(|t| session(t)).collect();
    let texts: Vec<&str> = texts.into_iter().collect();
    gate::each(&texts, |t| {
        let mut out = vec![];
        let mut say = |by: &str, s: quod_ask::Said| out.push(format!("{}\t{by}\t{}\t{}\t{}", line(t), line(&s.text), line(&s.notes.join(" ")), said_by(&s.by.into_iter().collect::<Vec<_>>())));
        let all = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            quod_ask::turned(t).into_iter().for_each(|s| say("turned", s));
            quod_ask::claimed(t).into_iter().for_each(|s| say("claimed", s));
            quod_ask::late(t).into_iter().for_each(|s| say("late", s));
            quod_ask::others(t).into_iter().for_each(|to| say("others", to.into()));
        }));
        if all.is_err() { out.push(format!("{}\t{FAULT}\t\t\t", line(t))) }
        out
    }).concat()
}
