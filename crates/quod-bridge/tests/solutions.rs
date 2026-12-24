//! Solutions keep to the domain of the equation as it was typed, a badge covers the whole claim, and a number that is 0
//! without looking like it is still 0. Each line of solutions.tsv: question, what is shown, grade, conditions.
use quod_bridge::reply::{name, reply};
use quod_kernel::Kernel;

#[test]
fn as_typed_and_as_sure_as_said() {
    let table = quod_bridge::registry(&[]).unwrap();
    let run = move || {
        let mut wrong = vec![];
        for l in include_str!("solutions.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let q = l.split('\t').next().unwrap();
            let got = match reply(&mut Kernel::new(table.clone()), q) {
                Ok(r) => {
                    // What is not certain has to say so.
                    let open = r.reason.contains("did not confirm") || r.notes.iter().any(|n| n.contains("may be others") || n.contains("may be other solutions"));
                    assert!(!(open && matches!(name(r.grade), "proved" | "exact" | "certified")), "{q} claims more than it explains");
                    let when: Vec<String> = r.conditions.iter().map(|c| c.to_string()).collect();
                    format!("{q}\t{}\t{}\t{}", r.shown(), name(r.grade), when.join("; "))
                }
                Err(e) => format!("{q}\t{e}\trefused\t"),
            };
            if got.trim_end() != l.trim_end() {
                wrong.push(format!("want {l}\ngot  {got}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    };
    std::thread::Builder::new().stack_size(256 << 20).spawn(run).unwrap().join().unwrap();
}
