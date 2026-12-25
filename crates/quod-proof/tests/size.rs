//! What has to be trusted stays small and stands alone
use std::path::Path;

#[test]
fn at_most_1500_lines_and_no_dependency() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut code = 0;
    for file in std::fs::read_dir(folder.join("src")).unwrap() {
        let path = file.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        // Remarks and empty lines help the reader and are not counted. Long lines would be a way to cheat
        code += text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")).count();
        let long = text.lines().find(|l| l.chars().count() > 140);
        assert!(long.is_none(), "{}: a line has more than 140 signs: {long:?}", path.display());
        assert!(!text.contains("quod_") || path.ends_with("main.rs"), "{} uses another crate", path.display());
    }
    assert!(code <= 1_500, "the checker has {code} lines of code");
    let manifest = std::fs::read_to_string(folder.join("Cargo.toml")).unwrap();
    let after = manifest.split("[dependencies]").nth(1).expect("the list of dependencies");
    assert!(after.trim().is_empty() && !manifest.contains("-dependencies"), "a dependency: {after}");
}
