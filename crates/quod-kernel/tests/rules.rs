//! Rules for packages that the compiler cannot check, checked by reading the source.
use std::path::{Path, PathBuf};

fn sources(d: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()) {
        if e.is_dir() && !e.ends_with("target") {
            sources(&e, out);
        } else if e.extension().is_some_and(|x| x == "rs") {
            out.push(e);
        }
    }
}
/// Every crate forbids `unsafe`. Those that need an exception have it in one file, and docs/FOUNDATION.md says why.
#[test]
fn unsafe_code_is_in_four_files() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let allowed = ["quod-notebook/src/wire.rs", "quod-numeric/src/x86.rs", "quod-unpack/src/wire.rs", "quod-wasm/src/wire.rs"];
    let mut files = vec![];
    sources(crates, &mut files);
    sources(&crates.with_file_name("areas"), &mut files);
    let mut bad = vec![];
    for f in files {
        let name = f.strip_prefix(crates).unwrap_or(&f).to_string_lossy().replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap();
        // The roots of what a crate gives to others or to people; tests and examples are searched for the word.
        let root = name.ends_with("/src/lib.rs") || name.ends_with("/src/main.rs") || name.contains("/src/bin/");
        let own = allowed.iter().any(|a| a.split('/').next() == name.split('/').next());
        if root && !text.contains(if own && name.ends_with("lib.rs") { "#![deny(unsafe_code)]" } else { "#![forbid(unsafe_code)]" }) {
            bad.push(format!("{name} does not forbid it"));
        }
        let word = |l: &str| l.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == concat!("un", "safe") || w == "allow" && l.contains(concat!("un", "safe_code")));
        if !allowed.contains(&name.as_str()) {
            bad.extend(text.lines().enumerate().filter(|(_, l)| !l.trim_start().starts_with("//") && !l.contains('"') && word(l)).map(|(n, l)| format!("{name}:{}: {}", n + 1, l.trim())));
        }
    }
    let text = std::fs::read_to_string(crates.join("../docs/FOUNDATION.md")).unwrap();
    bad.extend(allowed.iter().filter(|a| !text.contains(&format!("`{a}`"))).map(|a| format!("docs/FOUNDATION.md does not say why {a} may")));
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}
/// A new kernel inside a function has none of the user's definitions, assumptions or limits, and forgets every
/// condition: `cx.value` is the way. State that belongs to a thread makes a result depend on what ran before it.
#[test]
fn no_second_kernel_and_no_hidden_state() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    // Where thread-local state is allowed, and what it is.
    let allowed = [
        ("quod-num", "budgets, and tables of constants and primes"),
        ("quod-expr/src/expr.rs", "expressions waiting to be dropped"),
        ("quod-engine/src/integrate.rs", "the last few definite integrals, which are asked for twice: found, then tested"),
        ("quod-wasm/src/wire.rs", "the one session of a page"),
        ("quod-reals/src/modp.rs", "a table of primes"),
        ("quod-notebook/src/wire.rs", "the one session of a page"),
        ("quod-unpack/src/wire.rs", "the one file that is being unpacked"),
        ("quod-prove/src/sheet.rs", "verdicts on the lines of a proof that is being written: a pure function of the line and what stands above it"),
        ("quod-work/src/real.rs", "the budget of one report and signs already found, both reset when a report starts"),
    ];
    let text = std::fs::read_to_string(crates.join("../docs/FOUNDATION.md")).unwrap();
    let silent: Vec<&str> = allowed.iter().map(|a| a.0).filter(|a| !text.contains(&format!("`{a}"))).collect();
    assert!(silent.is_empty(), "docs/FOUNDATION.md does not name {silent:?}");
    let mut files = vec![];
    let areas = crates.with_file_name("areas");
    for c in [crates, &areas].iter().flat_map(|d| std::fs::read_dir(d).unwrap()).map(|e| e.unwrap().path().join("src")).filter(|p| p.is_dir()) {
        sources(&c, &mut files);
    }
    let mut bad = vec![];
    for f in files {
        let name = f.strip_prefix(crates).unwrap_or(&f).to_string_lossy().replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap();
        for (n, line) in text.lines().enumerate().filter(|l| !l.1.trim_start().starts_with("//")) {
            let kernel = !["quod-kernel/", "quod-cli/", "quod-wasm/", "quod-host/src/lib.rs", "quod-bridge/src/lib.rs"].iter().any(|c| name.starts_with(c)) && (line.contains("Kernel::new(") || line.contains("quod_kernel::session("));
            let state = line.contains("thread_local!") && !allowed.iter().any(|a| name.starts_with(a.0)) || line.contains("static mut ");
            if kernel || state {
                bad.push(format!("{name}:{}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}
