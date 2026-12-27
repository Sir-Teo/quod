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
