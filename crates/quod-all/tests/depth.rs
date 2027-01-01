//! The depth measurement of `docs/DEPTH.md`: the lists stay as they were frozen, and no answer in them is wrong unless its
//! fault is known. Refusals do not fail: they are counted by `quod-all depth`.
use quod_all::depth::{self, How};
use std::collections::BTreeSet;

fn frozen() -> BTreeSet<String> {
    let text = std::fs::read_to_string(depth::folder().join("frozen.tsv")).expect("tests/depth/frozen.tsv");
    text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(String::from).collect()
}

#[test]
fn the_lists_are_as_they_were_frozen() {
    let tasks = depth::tasks();
    let bad: Vec<String> = tasks.iter().filter_map(|t| depth::unusable(t).map(|why| format!("{}: {why}", t.input))).collect();
    assert!(bad.is_empty(), "{} tasks cannot be judged:\n{}", bad.len(), bad.join("\n"));
    // Within one list. Whoever writes a later one has not seen the earlier ones and may hit upon the same task
    let mut met = BTreeSet::new();
    let twice: Vec<&str> = tasks.iter().filter(|t| !met.insert((&t.list, &t.input))).map(|t| t.input.as_str()).collect();
    assert!(twice.is_empty(), "asked twice: {twice:?}");
    let now: BTreeSet<String> = depth::files().iter().map(|(list, field, text)| format!("{list}/{field}\t{}\t{}", tasks.iter().filter(|t| t.list == *list && t.field == *field).count(), depth::print(text))).collect();
    let was: BTreeSet<String> = frozen().into_iter().filter(|l| !l.starts_with("known\t")).collect();
    let other = |a: &BTreeSet<String>, b: &BTreeSet<String>| a.difference(b).cloned().collect::<Vec<_>>().join("\n");
    assert!(now == was, "a frozen list was changed. It is only corrected when its truth is false, with the reason in docs/DEPTH.md.\nNow:\n{}\nFrozen:\n{}", other(&now, &was), other(&was, &now));
}

#[test]
fn nothing_is_wrong_that_is_not_known() {
    quod_num::work::set_clock(quod_num::Busy::seconds);
    let (tasks, known, allowed) = (depth::tasks(), depth::known(), frozen());
    // The list of known faults only loses lines: each has to stand among those that were frozen with their list
    let new: Vec<String> = known.keys().map(|q| format!("known\t{}", depth::print(q))).zip(known.keys()).filter(|(p, _)| !allowed.contains(p)).map(|(p, q)| format!("{p}  {q}")).collect();
    assert!(new.is_empty(), "known.tsv may only shrink. Repair these, or let the question be refused:\n{}", new.join("\n"));
    let lost: Vec<&String> = known.keys().filter(|q| !tasks.iter().any(|t| t.input == **q)).collect();
    assert!(lost.is_empty(), "known faults without a task: {lost:?}");
    let told = depth::ask(&tasks);
    let wrong: Vec<String> = told.iter().filter(|t| t.how == How::Wrong && !known.contains_key(&t.task.input)).map(|t| format!("{}/{}: {}\n   says {}\n   right {}", t.task.list, t.task.field, t.task.input, t.said, t.task.want)).collect();
    let gone: Vec<&str> = told.iter().filter(|t| t.how != How::Wrong && known.contains_key(&t.task.input)).map(|t| t.task.input.as_str()).collect();
    println!("{}", depth::table(&told));
    assert!(wrong.is_empty(), "{} new wrong answers. If one is true and only short of what was asked, tests/depth/short.tsv is the place:\n{}", wrong.len(), wrong.join("\n"));
    assert!(gone.is_empty(), "no longer wrong, so take the line out of tests/depth/known.tsv: {gone:?}");
}
