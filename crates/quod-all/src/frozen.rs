//! Calls and values as they were saved, so that a notebook of today opens in ten years. `quod-all freeze` adds what is new
//! at the end of a wave. Lines are never changed or taken out: whoever changes the arguments of a name that is in here
//! keeps the old way of writing it as well.
use quod_expr::{parse, wire};
use quod_host::{table::{Chosen, Fit}, System};
use std::{collections::BTreeMap, path::PathBuf};

pub fn file(area: &str) -> PathBuf {
    crate::lock::folder(area).join("frozen.tsv")
}
fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}
fn bytes(t: &str) -> Option<Vec<u8>> {
    (0..t.len()).step_by(2).map(|k| u8::from_str_radix(t.get(k..k + 2)?, 16).ok()).collect()
}
/// Per area `call <tab> saved form`: the samples of its values, and one call of every entry that can be computed.
pub fn calls(s: &System) -> BTreeMap<&'static str, String> {
    let t = &s.reader.table;
    let mut out: BTreeMap<_, String> = BTreeMap::new();
    for a in &t.areas {
        let samples = t.kinds.iter().filter(|k| k.area == a.name).flat_map(|k| k.def.samples.iter().map(|s| s.1).filter(|q| [k.name, "Quantity", "Entity"].iter().any(|n| q.starts_with(n))));
        let names: Vec<&str> = t.forms.iter().filter(|f| f.area == a.name).map(|f| f.name).collect();
        let examples = a.entries.iter().filter_map(|e| e.examples_of().iter().map(|x| x.0).find(|q| q.contains('[') && parse(q).is_ok_and(|e| e.head_name().is_some_and(|h| h == "SolveFor" || names.contains(&h)))));
        for q in samples.chain(examples) {
            if let Ok(e) = parse(q) {
                // One line for each call: the ends of lines and the tabs inside of a text are written with a backslash
                let line = format!("{}\t{}\n", e.to_string().replace('\n', "\\n").replace('\t', "\\t"), hex(&wire::encode(&e)));
                let text = out.entry(a.name).or_default();
                if e.head_name().is_some_and(|h| h != "List") && !text.contains(&line) { *text += &line; }
            }
        }
    }
    out
}
/// What is wrong with the lines of an area: a saved form that is read as something else, or a call that means nothing now.
pub fn faults(s: &System, text: &str) -> Vec<String> {
    let t = &s.reader.table;
    let mut bad = vec![];
    for l in text.lines() {
        let (call, saved) = l.split_once('\t').unwrap_or((l, ""));
        let e = match bytes(saved).and_then(|b| wire::decode(&b).ok()) {
            Some(e) if parse(call).is_ok_and(|w| w == e) => e,
            _ => { bad.push(format!("{call} is not read back from its saved form")); continue }
        };
        let head = e.head_name().unwrap_or("");
        let value = (0..t.kinds.len()).any(|k| (t.kinds[k].name == head || !t.by_name.contains_key(head) && !matches!(t.kinds[k].name, "Any" | "Held" | "Formula")) && t.fit(&e, k) == Fit::Yes);
        let known = t.by_name.contains_key(head) && !matches!(t.choose(head, e.args()), Chosen::Wrong(..)) || s.kernel().input(call).is_ok_and(|r| r.value().is_ok_and(|v| *v != e));
        if !value && !known {
            bad.push(format!("{call} meant something when it was saved, and does not fit now"));
        }
    }
    bad
}
