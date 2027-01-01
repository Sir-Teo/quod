//! Every event and every scene has specimens beside its rules: `read` and `twin` (nearly the same words, another answer) have to come out,
//! and `refuse` must not be answered.
use quod_story::{read, Outcome};

fn files() -> Vec<String> {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    ["events", "scenes"].iter().flat_map(|d| std::fs::read_dir(here.join(d)).unwrap()).map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap()).collect()
}
fn said(o: &Outcome) -> String {
    match o {
        Outcome::Answer(r) => r.found.as_ref().unwrap().text.join(" and "),
        Outcome::Two(..) => "two readings".into(),
        Outcome::Open(w, _) => format!("open: {w}"),
        Outcome::Clash(w, _) => format!("clash: {w}"),
        Outcome::NotRead { why, .. } => format!("not read: {why}"),
        Outcome::NotStory => "no story".into(),
    }
}
/// The number, and the unit if the specimen names one
fn same(got: &str, want: &str) -> bool {
    got == want || got.split(' ').next() == Some(want)
}
#[test]
fn specimens() {
    let (mut n, mut bad) = (0, vec![]);
    for f in files() {
        for l in f.lines() {
            let Some((how, rest)) = l.split_once(' ') else { continue };
            if !["read", "twin", "refuse"].contains(&how) { continue }
            let (story, want) = rest.split_once(" => ").unwrap_or_else(|| panic!("no result: {l}"));
            let o = read(story);
            let answered = matches!(o, Outcome::Answer(_));
            let got = said(&o);
            n += 1;
            if if how == "refuse" { answered } else { !answered || !same(&got, want) } { bad.push(format!("{how} {story}\n   want {want}, got {got}")) }
        }
    }
    assert!(n > 500, "only {n} specimens");
    assert!(bad.is_empty(), "{} of {n}:\n{}", bad.len(), bad.join("\n"));
}
