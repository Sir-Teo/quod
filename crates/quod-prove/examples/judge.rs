//! Judges statements, one per line, and writes the proof files into a folder, so that the second checker and Lean can read them:
//!
//!     grep -v '^#' tests/proofs.tsv | cargo run --release -p quod-prove --example judge -- FOLDER
//!     python3 -I proof/second/check.py FOLDER/*.proof
//!     python3 -I proof/lean/judge.py FOLDER/*.proof
//!     lean FOLDER/001.lean
//!
//! In front of a statement may stand what is wanted, with a tab between; lines that come out differently begin with XX.
use quod_prove::{judge, Outcome::*};

fn main() {
    let folder = std::env::args().nth(1);
    let input = std::io::read_to_string(std::io::stdin()).expect("statements");
    let mut count = 0;
    for l in input.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (want, s) = l.split_once('\t').unwrap_or(("", l));
        let s = s.split('\t').next().unwrap_or(s);
        let start = std::time::Instant::now();
        let j = judge(s);
        let time = start.elapsed().as_millis();
        let (word, more) = match j.as_ref().map(|j| &j.outcome) {
            None => ("no statement", String::new()),
            Some(Proved(f) | Follows(_, f)) => (if matches!(j.as_ref().unwrap().outcome, Proved(_)) { "proved" } else { "follows" }, format!("{} steps, condition {:?}, {:?}", f.steps, f.said.condition, f.notes)),
            Some(TrueIf(c, f)) => ("true if", format!("{}; {} steps", c.iter().map(|c| c.say()).collect::<Vec<_>>().join(", "), f.steps)),
            Some(False(v, sides)) => ("false", format!("{v:?} {sides:?}")),
            Some(DoesNotFollow { values, says, .. }) => ("does not follow", format!("{values}: {says}")),
            Some(Fails(t) | Apart(t)) => ("false", t.clone()),
            Some(Shown(v, f)) => ("shown", format!("{v:?}{}", if f.is_some() { ", with a file" } else { "" })),
            Some(Refuted(o, f)) => ("refuted", format!("{} steps: {o} {:?}", f.steps, f.notes)),
            Some(Tried(yes, t)) => (if *yes { "shown" } else { "false" }, t.clone()),
            Some(CannotTell(t) | Said(t)) => ("cannot tell", t.clone()),
            Some(Unread(w)) => ("not read", w.clone()),
            Some(AskedBack(a, b)) => ("asked back", format!("{a} or {b}")),
        };
        println!("{} {time:>5} ms  {want} | {s}  ->  {word}: {more}  [{}]", if want.is_empty() || word == want { "  " } else { "XX" }, j.as_ref().map_or("", |j| &j.reading));
        if let (Some(folder), Some(Proved(f) | TrueIf(_, f) | Follows(_, f) | Refuted(_, f) | Shown(_, Some(f)))) = (&folder, j.as_ref().map(|j| &j.outcome)) {
            count += 1;
            std::fs::write(format!("{folder}/{count:03}.proof"), &f.text).expect("a file in the folder");
            std::fs::write(format!("{folder}/{count:03}.lean"), quod_prove::lean::lean(&f.text).expect("a file for Lean")).expect("a file in the folder");
        }
    }
}
