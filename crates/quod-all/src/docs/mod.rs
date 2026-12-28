//! The documentation, written from the entries themselves: `quod-all docs <folder>`. A page for every name, for every guide
//! and tutorial, examples by topic, two indexes and a file for the search. Everything on them is read here and worked out
//! here, so nobody can write something about a function that is not so. The pages are plain HTML and say everything without
//! JavaScript; web/docs.js makes the examples live.
//!
//! What an author does for a good page stands in docs/AREAS.md.
mod guide;
pub mod html;
pub mod run;
pub mod sheet;
pub mod show;
mod site;
mod topics;
mod tutorial;
pub use sheet::{sheet, State};
pub use site::{build, jobs, Site};

use std::path::{Path, PathBuf};

/// The folder of the guides and tutorials in this checkout.
pub fn sources() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}
/// Writes the pages, and takes away what an earlier run left there.
pub fn write(site: &Site, to: &Path) -> std::io::Result<()> {
    for f in ["ref", "rule", "guide", "tutorial", "examples"] {
        match std::fs::remove_dir_all(to.join(f)) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e), _ => std::fs::create_dir_all(to.join(f))? }
    }
    site.files.iter().try_for_each(|(name, text)| std::fs::write(to.join(name), text))
}
/// The help of the terminal for a name, or the names that are close to it.
pub fn help(name: &str) -> Result<String, String> {
    let s = crate::shared();
    if let Some(p) = sheet(s, name) {
        return Ok(p.text());
    }
    if let Some(r) = s.reader.table.rule(name) {
        let hint = if r.hint.is_empty() { String::new() } else { format!("    As a hint: {}\n", html::sentence(r.hint)) };
        return Ok(format!("{name}, a step of a working\n    {}\n{hint}", html::sentence(r.usage)));
    }
    let all = sheet::names(s);
    let small = name.to_lowercase();
    let mut v: Vec<&str> = all.iter().filter(|n| n.to_lowercase() == small).copied().collect();
    v.extend(all.iter().filter(|n| slip(&n.to_lowercase(), &small)).take(5));
    v.extend(quod_ask::close(name, all.iter().copied()));
    v.extend(all.iter().filter(|n| small.len() > 2 && n.to_lowercase().contains(&small)).take(8));
    let mut seen = std::collections::HashSet::new();
    v.retain(|n| seen.insert(*n));
    Err(if v.is_empty() { format!("There is no function called {name}") } else { format!("There is no function called {name}. Did you mean {}?", v.join(", ")) })
}
/// One letter is wrong, missing or too many, or two have changed places.
fn slip(a: &str, b: &str) -> bool {
    let (mut a, mut b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    for _ in 0..2 {
        while a.last().is_some() && a.last() == b.last() {
            (a.pop(), b.pop());
        }
        (a.reverse(), b.reverse());
    }
    a.len() < 2 && b.len() < 2 || a.len() == 2 && a.iter().eq(b.iter().rev())
}
#[test]
fn slips_of_the_finger() {
    assert!(slip("sort", "srot") && slip("sort", "sor") && slip("sort", "sorrt") && slip("sort", "sart") && slip("sort", "sort"));
    assert!(!slip("sort", "tros") && !slip("sort", "soaks") && !slip("sort", "s"));
}
