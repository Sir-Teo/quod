//! Stories with their answers. Each was worked out by hand; those with "refuse" lie close to one that is answered, but say
//! too little, and must not be answered.
use quod_story::{read, Outcome};

#[test]
fn stories() {
    let (mut told, mut open, mut bad) = (0, 0, vec![]);
    // One file for every topic, so that several people can add to them at once
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut files: Vec<_> = std::fs::read_dir(here.join("stories")).unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    let all: Vec<String> = files.iter().map(|f| std::fs::read_to_string(f).unwrap()).chain([include_str!("stories.tsv").into()]).collect();
    for l in all.iter().flat_map(|t| t.lines()).filter(|l| !l.starts_with('#')) {
        let (story, want) = l.split_once('\t').unwrap();
        let got = match read(story) { Outcome::Answer(r) => Some(r.found.as_ref().unwrap().text.join(" and ")), _ => None };
        if want == "refuse" { open += 1 } else { told += 1 }
        if got.as_deref() != Some(want).filter(|w| *w != "refuse") { bad.push(format!("{story}\n   want {want}, got {got:?}")) }
    }
    assert!(told > 150 && open > 30, "{told} answers, {open} refusals");
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}
