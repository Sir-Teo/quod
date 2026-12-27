//! Help, completion, manual, credits and the score of coverage: other ways to read the same table.
use crate::read::wording;
use crate::table::{Does, Table};
use std::fmt::Write;

/// The help for a name in any language that has one: signatures, how to ask, examples, laws, where to read it up.
pub fn help(t: &Table, name: &str) -> Option<String> {
    let mut s = String::new();
    if !t.has(name) {
        return None;
    }
    for f in t.named(name).map(|k| t.at(k)) {
        _ = writeln!(s, "{}\n    {}   ({})", f.shown(), f.usage, t.areas.iter().find(|a| a.name == f.area).map_or("", |a| a.title));
        f.phrases.iter().take(3).for_each(|(_, p)| _ = writeln!(s, "    ask: {}", wording(p, &f.names(), &|k| sample(t, f.holes()[k].1))));
        if matches!(f.does, Does::Column(..) | Does::Rows(_) | Does::Top(..) | Does::Where(..)) {
            if let Some(k) = f.params.first().and_then(|p| t.kinds[p.kind].facts.as_ref()) {
                _ = writeln!(s, "    from: {}", k.sources.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join("; "));
            }
            continue;
        }
        f.entry.examples.iter().for_each(|(q, a)| _ = writeln!(s, "    {q}\n      {a}"));
        f.entry.laws.iter().for_each(|l| _ = writeln!(s, "    always: {l}"));
        if !f.entry.cite.is_empty() {
            _ = writeln!(s, "    see: {}", f.entry.cite);
        }
        if matches!(f.does, Does::Planned) && !f.usage.starts_with("not offered") {
            _ = if f.off.is_empty() { writeln!(s, "    cannot be computed yet") } else { writeln!(s, "    off until {} has read it, because a mistake could hurt somebody", f.off) };
        }
    }
    Some(s)
}
fn sample(t: &Table, k: usize) -> String {
    let k = &t.kinds[k];
    k.def.samples.first().map(|s| s.0.to_string()).or(k.facts.as_ref().and_then(|f| Some(f.rows().rows.first()?[0].to_string()))).unwrap_or(format!("({})", k.name.to_lowercase()))
}
/// Every pack of facts with source, licence and date: the page of credits.
pub fn credits(t: &Table) -> Vec<String> {
    t.kinds.iter().filter_map(|k| Some((k, k.facts.as_ref()?))).flat_map(|(k, f)| f.sources.iter().map(move |s| format!("{}: {}, {}, {} ({} rows)", k.name, s.name, s.licence, s.retrieved, f.rows().rows.len()))).collect()
}
/// Per area: names, planned names, wordings, laws, questions with an answer, how many are reviewed.
pub fn score(t: &Table) -> Vec<(&'static str, [usize; 6])> {
    t.areas.iter().map(|a| {
        let of = || t.of_area(a.name).map(|k| t.at(k));
        let planned = of().filter(|f| matches!(f.does, Does::Planned)).count();
        (a.name, [of().count(), planned, of().map(|f| f.phrases.len()).sum(), a.all().map(|e| e.laws.len()).sum(), a.all().map(|e| e.examples.len()).sum(), of().filter(|f| f.reviewed).count()])
    }).collect()
}
