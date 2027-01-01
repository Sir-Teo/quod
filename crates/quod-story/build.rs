//! Joins the files of `data/` into two tables, one of words and one of events. A new file is found by itself.
use std::{env, fs, path::Path};
fn join(dir: &str, out: &str) {
    println!("cargo:rerun-if-changed=data/{dir}");
    let mut files: Vec<_> = fs::read_dir(Path::new("data").join(dir)).expect("the folder of data").map(|f| f.expect("a file").path()).filter(|p| p.extension().is_some_and(|e| e == "txt")).collect();
    files.sort();
    let mut s = String::new();
    for f in files {
        println!("cargo:rerun-if-changed={}", f.display());
        for line in fs::read_to_string(&f).expect("text").lines() {
            // The sentences that show how a word is read are for the tests only
            let line = line.trim_end();
            if line.is_empty() || line.starts_with('#') || dir != "words" && ["read ", "twin ", "refuse "].iter().any(|p| line.starts_with(p)) { continue }
            s.push_str(line);
            s.push('\n');
        }
    }
    // A line that is not finished goes on in the next one
    if dir == "scenes" { s = s.replace("\n  ", " ") }
    fs::write(Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join(out), s).expect("written");
}
fn main() {
    join("words", "words.txt");
    join("events", "events.txt");
    join("scenes", "scenes.txt");
}
