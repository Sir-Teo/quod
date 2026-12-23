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
/// A new kernel inside a function has none of the user's definitions, assumptions or limits, and forgets every
/// condition: `cx.value` is the way. State that belongs to a thread makes a result depend on what ran before it.
#[test]
fn no_second_kernel_and_no_hidden_state() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    // Where thread-local state is allowed, and what it is.
    let allowed = [
        ("quod-num", "budgets, and tables of constants and primes"),
        ("quod-expr/src/expr.rs", "expressions waiting to be dropped"),
        ("quod-poly/src/factor.rs", "whether factoring gave up, read by its caller"),
        ("quod-engine", "the old evaluator"),
        ("quod-wasm", "the one session of a page"),
        ("quod-special/src/real.rs", "its own precision and budget, until it uses those of quod-num, and tables of constants"),
        ("quod-reals/src/budget.rs", "the budget of one question, until it uses that of quod-num"),
        ("quod-reals/src/modp.rs", "a table of primes"),
        ("quod-sums/src/rf.rs", "the budget of one question, until it uses that of quod-num"),
        ("quod-notebook/src/host.rs", "the one session of a page"),
        ("quod-work/src/real.rs", "the budget of one report and signs already found, both reset when a report starts"),
    ];
    let mut files = vec![];
    for c in std::fs::read_dir(crates).unwrap().map(|e| e.unwrap().path().join("src")).filter(|p| p.is_dir()) {
        sources(&c, &mut files);
    }
    let mut bad = vec![];
    for f in files {
        let name = f.strip_prefix(crates).unwrap().to_string_lossy().replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap();
        for (n, line) in text.lines().enumerate().filter(|l| !l.1.trim_start().starts_with("//")) {
            let kernel = !["quod-kernel/", "quod-cli/", "quod-wasm/"].iter().any(|c| name.starts_with(c)) && (line.contains("Kernel::new(") || line.contains("quod_kernel::session("));
            let state = line.contains("thread_local!") && !allowed.iter().any(|a| name.starts_with(a.0)) || line.contains("static mut ");
            if kernel || state {
                bad.push(format!("{name}:{}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}
