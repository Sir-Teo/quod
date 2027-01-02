//! The lists that several authors of a wave write in merge by themselves (.gitattributes): git keeps the lines of both sides
//! and never complains. Whatever two sides can say against each other in them is refused here instead. An area that
//! is twice in crates/quod-areas/Cargo.toml is refused by cargo.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn text(f: &str) -> String {
    std::fs::read_to_string(root().join(f)).unwrap_or_else(|e| panic!("{f}: {e}"))
}
fn lines(t: &str) -> impl Iterator<Item = &str> {
    t.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
}
/// The files that .gitattributes lets merge by themselves.
fn merged() -> BTreeSet<String> {
    text(".gitattributes").lines().filter_map(|l| l.strip_suffix(" merge=union")).map(String::from).collect()
}
/// What stands before the first tab, twice.
fn doubled(t: &str) -> Vec<String> {
    let mut seen: HashMap<&str, &str> = HashMap::new();
    lines(t).filter_map(|l| { let q = l.split('\t').next().unwrap_or(l).trim(); seen.insert(q, l).map(|old| format!("{old}   and   {l}")) }).collect()
}
/// A word that is taken for one area and left to the other in one line, and the other way round in another one; or the same
/// decision twice. Three lines can go round in a circle as well: then the one that stands first in the file decides, and which
/// one that is comes from the merge.
fn two_sides(settled: &str) -> Vec<String> {
    let mut seen: HashMap<(&str, [&str; 2]), &str> = HashMap::new();
    let mut before: HashMap<&str, Vec<[&str; 2]>> = HashMap::new();
    let mut bad: Vec<String> = lines(settled).filter_map(|l| {
        let [word, win, lose, _] = l.split('\t').collect::<Vec<_>>()[..] else { return Some(format!("cannot be read: {l}")) };
        let mut pair = [win, lose];
        pair.sort();
        let twice = seen.insert((word, pair), l).map(|old| format!("{old}   and   {l}"));
        if twice.is_none() { before.entry(word).or_default().push([win, lose]) }
        twice
    }).collect();
    // Whoever loses to nobody that is left goes; those of a circle stay
    for (word, mut left) in before {
        while let Some(k) = left.iter().position(|a| !left.iter().any(|b| b[1] == a[0])) { left.swap_remove(k); }
        if !left.is_empty() { left.sort(); bad.push(format!("{word} goes round in a circle: {left:?}")) }
    }
    bad
}
#[test]
fn no_word_is_settled_for_two_sides() {
    assert_eq!(two_sides(&text("crates/quod-all/settled.tsv")), Vec::<String>::new(), "crates/quod-all/settled.tsv: one of the two lines has to go");
}
/// This question was there twice, with the same answer, before anybody looked.
const TWICE: &[&str] = &["a tank of 100 L fills with 5 L/min and loses 2 L/min, when is it full"];
#[test]
fn no_question_name_or_guide_is_there_twice() {
    let bad: Vec<String> = doubled(&text("tests/ask/everyday.tsv")).into_iter().filter(|l| !TWICE.contains(&l.split('\t').next().unwrap_or(""))).collect();
    assert_eq!(bad, Vec::<String>::new(), "tests/ask/everyday.tsv");
    for f in ["crates/quod-all/src/docs/names.tsv", "docs/guides/order.txt"] {
        assert_eq!(doubled(&text(f)), Vec::<String>::new(), "{f}");
    }
    // In the order of the guides a line with # is the title of a part, and what follows it stands there
    assert_eq!(doubled(&text("docs/guides/order.txt").replace("# ", "")), Vec::<String>::new(), "docs/guides/order.txt");
}
#[test]
fn what_is_planted_is_found() {
    let old = "hex\tcomputing\tstrings\tsix signs\nhex\tcolours\tstrings\ta name\n";
    assert_eq!(two_sides(old), Vec::<String>::new(), "against each other are only two lines about the same two areas");
    assert_eq!(two_sides(&format!("{old}hex\tstrings\tcomputing\tanother author\n")).len(), 1);
    assert_eq!(two_sides(&format!("{old}hex\tcomputing\tstrings\tthe same in other words\n")).len(), 1);
    let circle = two_sides(&format!("{old}hex\tlists\tcomputing\t-\nhex\tstrings\tlists\t-\nset\tlists\tstrings\t-\n"));
    assert!(matches!(&circle[..], [m] if m.starts_with("hex goes round") && m.contains("lists") && !m.contains("set")), "{circle:?}");
    assert_eq!(doubled("# a\n# a\n## b\n\n\n1 + 1\t2\n1 + 2\t3\n"), Vec::<String>::new());
    assert_eq!(doubled("1 + 1\t2\n1 + 2\t3\n1 + 1\t~2\n"), ["1 + 1\t2   and   1 + 1\t~2"]);
}
/// Tables that belong to one crate and one author at a time, or to a test. They do not merge by themselves. A new table that
/// several authors of a wave write in goes into .gitattributes, with a test here; any other one into this list, or it is a
/// folder with a file for each author.
const OWNED: &[&str] = &[
    "crates/quod-all/older.tsv", "crates/quod-all/src/docs/options.tsv", "crates/quod-all/src/docs/subjects.tsv", "crates/quod-all/src/docs/topics.tsv", "crates/quod-all/tests/statements.tsv",
    "crates/quod-area/tests/curves.tsv",
    "crates/quod-bridge/tests/calculation.tsv", "crates/quod-bridge/tests/depth.tsv", "crates/quod-bridge/tests/fields.tsv", "crates/quod-bridge/tests/packages.tsv", "crates/quod-bridge/tests/ranges.tsv", "crates/quod-bridge/tests/solutions.tsv",
    "crates/quod-facts/tests/truth/equations.tsv", "crates/quod-facts/tests/truth/molar.tsv", "crates/quod-facts/tests/truth/worldbank.tsv",
    "crates/quod-kernel/tests/regex.tsv",
    "crates/quod-kernel/tests/semantics/arithmetic.tsv", "crates/quod-kernel/tests/semantics/assume.tsv", "crates/quod-kernel/tests/semantics/data.tsv", "crates/quod-kernel/tests/semantics/forms.tsv", "crates/quod-kernel/tests/semantics/language.tsv", "crates/quod-kernel/tests/semantics/random.tsv",
    "crates/quod-kernel/tests/semantics/session.tsv", "crates/quod-kernel/tests/semantics/sympy.tsv", "crates/quod-kernel/tests/semantics/tutorial.tsv", "crates/quod-kernel/tests/semantics/values.tsv", "crates/quod-kernel/tests/semantics/wolfram.tsv",
    "crates/quod-ask/data/notation.tsv", "crates/quod-ask/src/notation/tests.tsv",
    "crates/quod-story/tests/stories.tsv",
    "crates/quod-sums/tests/adversary.tsv", "crates/quod-sums/tests/answers.tsv",
    "tests/ask/bare.tsv", "tests/ask/electricity.tsv", "tests/ask/figures.tsv", "tests/ask/joined.tsv", "tests/ask/nuclei.tsv", "tests/ask/programs.tsv", "tests/ask/trust-differences.tsv",
    "tests/proofs.tsv", "tests/sheets.tsv", "tests/stories.tsv", "tests/ways.tsv",
];
/// The tables that programs outside of the areas have in them, each with the file that names it.
fn included(folder: &Path, out: &mut BTreeMap<String, String>) {
    for d in std::fs::read_dir(folder).unwrap() {
        let p = d.unwrap().path();
        if p.is_dir() {
            included(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            let t = std::fs::read_to_string(&p).unwrap();
            for part in t.split("include_str!(").chain(t.split("include_bytes!(")) {
                let Some((name, _)) = part.trim_start().strip_prefix('"').and_then(|r| r.split_once('"')) else { continue };
                if name.ends_with(".tsv") {
                    // As the compiler finds it, without `..` in the middle
                    let f = folder.join(name).canonicalize().unwrap_or_else(|e| panic!("{}: {name}: {e}", p.display()));
                    out.insert(f.strip_prefix(root().canonicalize().unwrap()).unwrap().to_str().unwrap().into(), p.display().to_string());
                }
            }
        }
    }
}
#[test]
fn a_new_list_says_how_it_merges() {
    let (mut all, merged) = (BTreeMap::new(), merged());
    included(&root().join("crates"), &mut all);
    let new: Vec<_> = all.iter().filter(|(f, _)| !merged.contains(*f) && !OWNED.contains(&f.as_str())).collect();
    assert!(new.is_empty(), "{new:#?}: does more than one author of a wave write in it? See OWNED in this test");
    let gone: Vec<_> = OWNED.iter().filter(|f| !all.contains_key(**f)).collect();
    assert!(gone.is_empty(), "nobody reads them any more, so they leave the list: {gone:?}");
    // And the list for git names files that are there, the four checked above and the manifest
    assert_eq!(merged.iter().map(|f| f.as_str()).collect::<Vec<_>>(), ["crates/quod-all/settled.tsv", "crates/quod-all/src/docs/names.tsv", "crates/quod-areas/Cargo.toml", "docs/guides/order.txt", "tests/ask/everyday.tsv"], "a list that merges by itself needs a test here");
    merged.iter().for_each(|f| _ = text(f));
}
