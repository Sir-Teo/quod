//! Stories with their answers. Each was worked out by hand; those with "refuse" lie close to one that is answered, but say
//! too little, and must not be answered.
use quod_story::{read, Outcome};

#[test]
fn stories() {
    let (mut told, mut open, mut bad) = (0, 0, vec![]);
    for l in include_str!("stories.tsv").lines().filter(|l| !l.starts_with('#')) {
        let (story, want) = l.split_once('\t').unwrap();
        let got = match read(story) { Outcome::Answer(r) => Some(r.found.as_ref().unwrap().text.join(" and ")), _ => None };
        if want == "refuse" { open += 1 } else { told += 1 }
        if got.as_deref() != Some(want).filter(|w| *w != "refuse") { bad.push(format!("{story}\n   want {want}, got {got:?}")) }
    }
    assert!(told > 150 && open > 30, "{told} answers, {open} refusals");
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}
