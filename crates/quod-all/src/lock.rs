//! How the questions of every area are read today, kept in a file per area, so that a new area cannot change them unseen.
use quod_expr::Expr;
use quod_host::System;
use std::collections::BTreeMap;

fn joined(v: impl Iterator<Item = String>) -> String {
    let mut v: Vec<String> = v.collect();
    v.sort();
    v.join(" ; ")
}
/// Per area `question <tab> readings <tab> titles of the cards`, and names that several rows of tables share.
pub fn readings(s: &System) -> BTreeMap<&'static str, String> {
    let t = &s.reader.table;
    let mut out = BTreeMap::new();
    for a in &t.areas {
        let mut text = String::new();
        for (q, _) in a.entries.iter().flat_map(|e| e.examples_of()).filter(|q| !q.0.contains('[')) {
            let p = s.ask(q);
            let all = p.answers.iter().flat_map(|x| x.also.iter().chain([&x.line.code])).chain(p.more.iter().map(|m| &m.1)).map(Expr::to_string);
            text += &format!("{q}\t{}\t{}\n", joined(all), joined(p.answers.iter().flat_map(|x| &x.cards).map(|c| c.title.clone())));
        }
        if !text.is_empty() {
            out.insert(a.name, text);
        }
    }
    let mut names: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for k in &t.kinds {
        for (n, rows) in k.facts.iter().flat_map(|f| &f.rows().names) {
            names.entry(n).or_default().extend(rows.iter().filter_map(|r| Some(format!("{} ({})", k.facts.as_ref()?.rows().rows[*r][0], k.name))));
        }
    }
    out.insert("shared", names.into_iter().filter(|n| n.1.len() > 1).map(|(n, v)| format!("{n}\t{}\n", joined(v.into_iter()))).collect());
    out
}
/// The folder of an area. What the contract itself brings is in quod-area.
pub fn folder(area: &str) -> std::path::PathBuf {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if crate::AREAS.iter().any(|a| a.name == area) { here.join("../../areas").join(area) } else { here.join("../quod-area/kept").join(area) }
}
/// `shared` stands beside the settled words.
pub fn file(area: &str) -> std::path::PathBuf {
    if area == "shared" { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("shared.tsv") } else { folder(area).join("readings.tsv") }
}
