//! What is asked about a name that runs over a range: see ranges.tsv.
use quod_kernel::Kernel;

#[test]
fn ranges() {
    let run = || {
        let mut bad = vec![];
        for l in include_str!("ranges.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let v: Vec<&str> = l.split('\t').collect();
            let ask = |q: &str| Kernel::new(quod_bridge::registry(&[]).unwrap()).input(q).unwrap_or_else(|e| panic!("{q}: {e}"));
            let r = ask(v[0]);
            let given: Vec<String> = r.conditions().iter().map(|c| c.pred.to_string()).collect();
            let got = r.value().map(|e| e.to_string()).map_err(|r| r.text.clone());
            let ok = match (v[1], &got) {
                (want, Err(t)) => want.strip_prefix('!').is_some_and(|w| t.contains(w)),
                ("-", Ok(_)) => ["Sum", "Integrate", "Series", "Limit"].contains(&r.value().unwrap().head_name().unwrap_or("")),
                (want, Ok(t)) => ask(want).value().map(|e| e.to_string()).as_ref() == Ok(t) || want == t,
            };
            if !ok || given.join("; ") != v.get(2).copied().unwrap_or("") {
                bad.push(format!("{}\n    {got:?} {given:?}", v[0]));
            }
        }
        assert!(bad.is_empty(), "\n{}", bad.join("\n"));
    };
    std::thread::Builder::new().stack_size(256 << 20).spawn(run).unwrap().join().unwrap();
}
