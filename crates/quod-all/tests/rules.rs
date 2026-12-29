//! Rules for areas that the compiler does not check. docs/AREAS.md gives the reasons.
use quod_host::table::Does;
use std::path::Path;

/// The names on the left side under `[dependencies]`.
fn needs(manifest: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(manifest).unwrap();
    let part = text.split("\n[").find(|p| p.starts_with("dependencies]")).unwrap_or("");
    part.lines().skip(1).filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split(['.', ' ', '=']).next().unwrap().to_string()).collect()
}
/// An area knows the contract and nothing behind it, not even another area: values of others are named by their kinds.
/// So each compiles alone, and the kernel can change without them.
#[test]
fn areas_know_only_the_contract() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let below = ["quod-num", "quod-expr", "quod-code", "quod-poly"];
    // quod-poly is exact algebra on numbers and expressions, and knows nothing of the kernel either
    assert_eq!(needs(&root.join("crates/quod-poly/Cargo.toml")), ["quod-num", "quod-expr"]);
    // The contract also hands on documents, which are data and know nothing but expressions, and the solver of differential
    // equations, which knows numbers; an area does not name these crates itself
    assert_eq!(needs(&root.join("crates/quod-document/Cargo.toml")), ["quod-expr"]);
    assert_eq!(needs(&root.join("crates/quod-numeric/Cargo.toml")), ["quod-num", "quod-expr"]);
    let mut bad: Vec<String> = needs(&root.join("crates/quod-area/Cargo.toml")).into_iter().filter(|n| !below.contains(&n.as_str()) && n != "quod-document" && n != "quod-numeric").map(|n| format!("quod-area needs {n}")).collect();
    for a in quod_all::AREAS {
        let d = root.join("areas").join(a.name);
        let n = needs(&d.join("Cargo.toml"));
        assert!(n.contains(&"quod-area".to_string()), "{}", a.name);
        bad.extend(n.into_iter().filter(|n| n != "quod-area" && !below.contains(&n.as_str())).map(|n| format!("{} needs {n}", a.name)));
        let text = std::fs::read_to_string(d.join("src/lib.rs")).unwrap();
        if !text.starts_with("//!") {
            bad.push(format!("{} does not say in its first line what it is about", a.name));
        }
    }
    assert_eq!(bad, Vec::<String>::new());
}
/// The second reader of stories confirms the first only as long as it shares nothing with it but numbers.
#[test]
fn two_readers_of_stories_share_nothing() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(needs(&root.join("crates/quod-story/Cargo.toml")), ["quod-num"]);
}
/// Every crate that a manifest names for the program itself, in whatever way it is written; not those for tests.
fn named(manifest: &str) -> Vec<String> {
    let mut v: Vec<String> = manifest.split("\n[").filter(|p| !p.starts_with("dev-dependencies")).flat_map(|p| {
        let (head, rest) = p.split_once(']').unwrap_or(("", ""));
        let one = head.rsplit_once("dependencies.").map(|(_, n)| n);
        let list = head.ends_with("dependencies").then(|| rest.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split(['.', ' ', '=']).next()));
        one.into_iter().chain(list.into_iter().flatten()).filter(|n| !n.is_empty()).map(String::from).collect::<Vec<_>>()
    }).collect();
    v.sort();
    v
}
/// The way from `from` to a crate that it must not need, over the crates that it needs.
fn leads(from: &str, to: &dyn Fn(&str) -> bool, read: &dyn Fn(&str) -> String) -> Option<String> {
    let (mut open, mut seen) = (vec![from.to_string()], std::collections::BTreeSet::new());
    while let Some(way) = open.pop() {
        for n in named(&read(way.rsplit(' ').next().unwrap())).into_iter().filter(|n| seen.insert(n.clone())) {
            if to(&n) { return Some(format!("{way} {n}")) }
            open.push(format!("{way} {n}"));
        }
    }
    None
}
/// The algorithms of `quod-engine` are plain functions of their arguments, and `quod-bridge` turns one into the other. A new
/// function of the language goes into the bridge or the kernel: docs/AREAS.md, "Where a new thing goes".
#[test]
fn the_engine_knows_no_kernel_and_no_sentences() {
    let read = |n: &str| std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(n).join("Cargo.toml")).unwrap();
    let above = |n: &str| matches!(n, "quod-kernel" | "quod-bridge" | "quod-areas" | "quod-host" | "quod-ask" | "quod-life" | "quod-facts" | "quod-all") || n.starts_with("area-");
    assert_eq!(leads("quod-engine", &above, &read), None);
    // Planted in each way of writing it, and behind another crate
    for more in ["\n[dependencies.quod-kernel]\nworkspace = true\n", "\n[target.'cfg(unix)'.dependencies]\nquod-kernel = { path = \"../quod-kernel\" }\n"] {
        let with = |n: &str| read(n) + if n == "quod-engine" { more } else { "" };
        assert_eq!(leads("quod-engine", &above, &with).as_deref(), Some("quod-engine quod-kernel"));
    }
    let behind = |n: &str| if n == "quod-num" { "[dependencies]\nquod-ask.workspace = true\n".into() } else { read(n) };
    assert!(leads("quod-engine", &above, &behind).is_some_and(|w| w.ends_with("quod-num quod-ask")));
    let tests = |n: &str| read(n) + if n == "quod-engine" { "\n[dev-dependencies]\nquod-kernel.workspace = true\n" } else { "" };
    assert_eq!(leads("quod-engine", &above, &tests), None);
}
/// Texts of a source that something is compared with and that name an area, `area == "school"`; the name of the crate of an
/// area; and the beginning of the title of one, `area.starts_with("People")`.
fn areas_named(source: &str, names: &[&str]) -> Vec<String> {
    let mut v = vec![];
    for l in source.lines().filter(|l| !l.trim_start().starts_with("//")) {
        v.extend(l.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| w.strip_prefix("area_").is_some_and(|n| names.contains(&n))).map(String::from));
        let part: Vec<&str> = l.split('"').collect();
        for k in (1..part.len().saturating_sub(1)).step_by(2) {
            let (before, word, after) = (part[k - 1].trim_end(), part[k], part[k + 1].trim_start());
            let compared = before.ends_with("==") || before.ends_with("!=") || after.starts_with("==") || after.starts_with("!=") || after.starts_with("=>") || part[k - 1].trim() == "|" || after.starts_with("| ");
            if names.contains(&word) && compared || before.ends_with("area.starts_with(") { v.push(word.to_string()) }
        }
    }
    v
}
/// What the crates between the areas and the page know about single areas stands in `older.tsv` and `settled.tsv`, where a new
/// area adds a line and nobody writes code. These are the words that are compared in code all the same, and how often. The list
/// may only shrink. Some are no areas there: a card, a code, a page of the documentation.
#[test]
fn shared_code_names_no_area() {
    let allowed: std::collections::BTreeMap<&str, usize> = [
        // Two letters may be a mistyped symbol of an element; an exact answer of the older readers goes before a table of
        // school; a person and an airport can have the same three letters; a certificate that somebody asks for is the answer
        ("elements", 1), ("school", 1), ("People", 1), ("proofs", 1),
        // Kinds of cards and cells, a kind of page, an option of a picture
        ("code", 4), ("home", 2), ("layout", 1), ("sound", 1),
    ].into();
    let names: Vec<&str> = quod_all::AREAS.iter().map(|a| a.name).collect();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut open: Vec<_> = ["quod-all/src", "quod-all/build.rs", "quod-host/src", "quod-area/src", "quod-areas/src", "quod-areas/build.rs", "quod-wasm/src", "quod-cli/src", "quod-notebook/src"].iter().map(|d| crates.join(d)).filter(|d| d.exists()).collect();
    let (mut found, mut files) = (std::collections::BTreeMap::<String, usize>::new(), 0);
    while let Some(f) = open.pop() {
        if f.is_dir() { open.extend(std::fs::read_dir(&f).unwrap().map(|e| e.unwrap().path())); continue }
        if f.extension().is_none_or(|e| e != "rs") { continue }
        files += 1;
        areas_named(&std::fs::read_to_string(&f).unwrap(), &names).into_iter().for_each(|w| *found.entry(w).or_default() += 1);
    }
    assert!(files > 50, "{files}");
    let more: Vec<_> = found.iter().filter(|(w, n)| **n > *allowed.get(w.as_str()).unwrap_or(&0)).collect();
    assert!(more.is_empty(), "named more often than allowed: {more:?}. What a shared crate has to know about an area is a line in older.tsv or settled.tsv, or a word of the contract that the area says about itself");
    let fewer: Vec<_> = allowed.iter().filter(|(w, n)| **n > *found.get(**w).unwrap_or(&0)).collect();
    assert!(fewer.is_empty(), "no longer there so often, so the list here gets shorter: {fewer:?}");
    let planted = "if a.area == \"graphs\" { }\n// area == \"graphs\"\nmatch n { \"sky\" | \"food\" => area_maps::AREA }\nlet t = \"graphs\"; p.area.starts_with(\"Peo\")";
    assert_eq!(areas_named(planted, &names), ["graphs", "area_maps", "sky", "food", "Peo"]);
}
/// One owner for every name, unit and kind. A name may have several forms in one area; two areas may share a name only for
/// arguments of different kinds, and then the usage says which is which.
#[test]
fn nothing_is_defined_twice() {
    let s = quod_all::system();
    let t = &s.reader.table;
    let mut bad = vec![];
    for n in t.names() {
        let f: Vec<_> = t.named(n).map(|k| t.at(k)).collect();
        for (k, a) in f.iter().enumerate() {
            for b in f[k + 1..].iter().filter(|b| b.area != a.area && b.prefix == a.prefix && b.params.len() == a.params.len()) {
                let any = |k: usize| t.kinds[k].name == "Any";
                let same = a.params.iter().zip(&b.params).all(|(p, q)| p.kind == q.kind || any(p.kind) || any(q.kind));
                if same && !matches!(a.does, Does::Rows(_)) {
                    bad.push(format!("{} belongs to {} and to {}", a.name, a.area, b.area));
                }
            }
        }
    }
    let mut units = std::collections::HashSet::new();
    for u in quod_area::unit::table::UNITS {
        // One line may give a unit the same symbol and name
        let own: std::collections::BTreeSet<&str> = u.0.split(' ').chain(u.1.split(' ')).filter(|n| !n.is_empty()).collect();
        bad.extend(own.into_iter().filter(|n| !units.insert(*n)).map(|n| format!("the unit {n} is there twice")));
    }
    assert_eq!(bad, Vec::<String>::new());
}
/// A step names the rule that made it, and every such name is an entry with a sentence.
#[test]
fn every_rule_that_is_named_exists() {
    let s = quod_all::system();
    let bad: Vec<String> = quod_all::AREAS.iter().flat_map(|a| quod_all::lock::unknown_rules(&s, a.name)).collect();
    assert_eq!(bad, Vec::<String>::new());
}
/// What was saved once is read for ever.
#[test]
fn saved_calls_still_mean_something() {
    let s = quod_all::system();
    let mut lines = 0;
    for a in &s.reader.table.areas {
        let text = std::fs::read_to_string(quod_all::frozen::file(a.name)).unwrap_or_default();
        lines += text.lines().count();
        assert_eq!(quod_all::frozen::faults(&s, &text), Vec::<String>::new(), "{}", a.name);
    }
    assert!(lines > 100, "{lines}");
}
#[test]
fn a_call_that_changed_is_noticed() {
    let s = quod_all::system();
    let save = |t: &str| format!("{t}\t{}\n", quod_expr::wire::encode(&quod_expr::parse(t).unwrap()).iter().map(|b| format!("{b:02x}")).collect::<String>());
    assert_eq!(quod_all::frozen::faults(&s, &save("VertexCount[Graph[{{1, 2}}]]")).len(), 0);
    assert_eq!(quod_all::frozen::faults(&s, &save("VertexCount[Quantity[2, \"kg\"]]")).len(), 1);
    assert_eq!(quod_all::frozen::faults(&s, &save("Graph[{{1, 2}}]").replace("Graph[{{1, 2}}]", "Graph[{{1, 3}}]")).len(), 1);
}
/// Nobody changes figures by hand where a recipe makes them, and a packed table is the one that stands beside it.
#[test]
fn tables_are_what_their_recipes_make() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |p: &str| std::fs::read_to_string(root.join(p)).map_err(|e| format!("{p}: {e}"));
    let mut seen = 0;
    for a in quod_all::AREAS {
        for f in std::fs::read_dir(root.join("areas").join(a.name).join("src")).unwrap().map(|f| f.unwrap().path()) {
            let table = || std::fs::read_to_string(f.with_extension("tsv")).unwrap_or_default();
            match f.extension().and_then(|e| e.to_str()) {
                Some("recipe") => assert_eq!(quod_data::make::make(&std::fs::read_to_string(&f).unwrap(), &read).unwrap(), table(), "run quod-data make {}", f.display()),
                Some("pack") => assert_eq!(quod_data::unpack(&std::fs::read(&f).unwrap()).unwrap(), table(), "run quod-data pack {}", f.display()),
                Some("tsv") => assert!(table().len() <= quod_data::PLAIN || f.with_extension("pack").exists(), "{} is large: run quod-data pack", f.display()),
                _ => continue,
            }
            seen += 1;
        }
    }
    assert!(seen >= 4);
}
