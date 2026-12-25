//! Changes one thing in a good file, many times. Most of the damaged files must be refused; those that are accepted with a new
//! sentence are printed, so that a person can read whether the sentence is true.
//!
//!     cargo test --release -p quod-proof --test damage -- --ignored --nocapture
use quod_proof::{check, Limits};
use std::collections::{BTreeMap, BTreeSet};

/// The same numbers on every machine (xorshift)
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn of<'a>(&mut self, all: &[&'a str]) -> &'a str { all[self.below(all.len())] }
}

/// The parts of a text between spaces, brackets and line ends, and those signs themselves
fn cut(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        // A label is one part: what stands in it decides nothing
        let label = rest.strip_prefix('"').and_then(|r| r.find('"')).map(|n| n + 2);
        let end = label.unwrap_or_else(|| rest.find([' ', '(', ')', '\n']).map_or(rest.len(), |n| n.max(1)));
        parts.push(&rest[..end]);
        rest = &rest[end..];
    }
    parts
}

fn damaged(text: &str, random: &mut Random) -> String {
    let lines: Vec<&str> = text.lines().collect();
    match random.below(10) {
        // A line is missing, stands twice, or changes places with another
        0 => {
            let n = random.below(lines.len());
            lines.iter().enumerate().filter(|(m, _)| *m != n).map(|(_, l)| format!("{l}\n")).collect()
        }
        1 => {
            let mut lines = lines;
            let (a, b) = (1 + random.below(lines.len() - 1), 1 + random.below(lines.len() - 1));
            lines.swap(a, b);
            lines.join("\n")
        }
        // One name, number or bracket becomes another one that stands in the file, or a common one, or is missing
        kind => {
            let mut parts = cut(text);
            let words: BTreeSet<&str> = parts.iter().copied().filter(|p| !p.trim().is_empty()).collect();
            let words: Vec<&str> = words.into_iter().collect();
            let common = ["0", "1", "2", "-1", "3", "1/2", "+", "*", "^", "=", "=>", "&", "|", "~", "<", "<=", "all", "some", "the", "fun", "inv", "False", "Pos", "Real", "Nat", "i"];
            let place = loop {
                let n = random.below(parts.len());
                if !parts[n].trim().is_empty() { break n }
            };
            parts[place] = match kind {
                2 => "",
                3 | 4 => random.of(&common),
                _ => random.of(&words),
            };
            parts.concat()
        }
    }
}

/// Files, files that were accepted, and the new sentences with how often each came
fn damage(times: usize, seed: u64) -> (usize, usize, BTreeMap<String, (usize, String)>) {
    let mut random = Random(seed);
    let (mut files, mut accepted, mut new) = (0, 0, BTreeMap::new());
    for folder in ["good", "told"] {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../proof").join(folder);
        let mut all: Vec<_> = std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path()).collect();
        all.sort();
        for path in all.iter().filter(|f| f.extension().is_some_and(|e| e == "proof")) {
            let text = std::fs::read_to_string(path).unwrap();
            // Remarks carry nothing that could be damaged
            let text: String = text.lines().map(|l| format!("{}\n", if l.contains('"') { l } else { l.split('#').next().unwrap().trim_end() })).collect();
            let sentences = |text: &str| check(text, &Limits::default()).map(|all| all.iter().map(|s| s.to_string()).collect::<Vec<_>>());
            // Without the last line, which counts steps and names axioms
            let essence = |s: &String| s.lines().filter(|l| !l.starts_with("  ")).collect::<Vec<_>>().join("\n");
            let known: BTreeSet<String> = sentences(&text).expect("a good file").iter().map(essence).collect();
            for _ in 0..times {
                let broken = damaged(&text, &mut random);
                if broken == text { continue }
                files += 1;
                let Ok(shown) = sentences(&broken) else { continue };
                accepted += 1;
                for s in shown.iter().map(essence).filter(|s| !known.contains(s)) {
                    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
                    new.entry(s).or_insert((0, name)).0 += 1;
                }
            }
        }
    }
    (files, accepted, new)
}

#[test]
fn damaged_files_get_an_answer() {
    let (files, accepted, _) = damage(100, 1);
    assert!(files > 1_000 && accepted < files / 2, "{accepted} of {files} damaged files are accepted");
}

/// Twenty files and more than 5,000 damages to each
#[test]
#[ignore = "takes a minute, and its result has to be read"]
fn a_hundred_thousand_damaged_files() {
    let (files, accepted, new) = damage(6_000, 20_261_225);
    for (sentence, (times, file)) in &new { println!("-- {file}, {times} times\n{sentence}"); }
    println!("{files} damaged files, {accepted} accepted, {} new sentences", new.len());
    assert!(files >= 100_000);
}
