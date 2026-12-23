//! The cases of `semantics.tsv`, which says how to read it.
use quod_expr::Expr;
use quod_kernel::session;
use quod_num::work::Limits;

fn last(inputs: &[&str]) -> Result<Expr, String> {
    let mut k = session();
    let mut out = Err("no input".to_string());
    for i in inputs {
        out = quod_expr::parse(i).map_err(|e| format!("cannot be read: {}", e.msg)).and_then(|e| {
            // Work and memory are limited and time is not, so the outcome is the same on every machine.
            let r = k.answer(&e, Limits { units: Some(200_000_000), bytes: Some(1 << 30), ..Default::default() });
            r.value().cloned().map_err(|r| format!("refused, {:?}: {}", r.kind, r.text))
        });
    }
    out
}
#[test]
fn cases() {
    let (mut wrong, mut early, mut done, mut waiting) = (vec![], vec![], 0, 0);
    for line in include_str!("semantics.tsv").lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, waits, want, inputs @ ..] = &f[..] else { panic!("this line has too few fields: {line}") };
        assert!(!inputs.is_empty() && (waits.is_empty() || waits.parse::<u32>().is_ok()), "{line}");
        let got = last(inputs);
        let ok = match (&got, *want) {
            // Text that cannot be read is not a refusal by the kernel.
            (Err(t), "REFUSED") => t.starts_with("refused"),
            (Ok(v), w) if w != "REFUSED" => {
                let w = quod_expr::parse(w).unwrap_or_else(|e| panic!("{name}: {}", e.msg));
                *v == w || last(&[&w.to_string()]).is_ok_and(|w| *v == w)
            }
            _ => false,
        };
        match (ok, waits.is_empty()) {
            (true, true) => done += 1,
            (false, false) => waiting += 1,
            (true, false) => early.push(format!("{name} passes now, but is listed as waiting for package {waits}: empty the second field")),
            (false, true) => {
                let got: String = got.map_or_else(|e| e, |v| v.to_string()).chars().take(200).collect();
                wrong.push(format!("{name}: {}\n   want {want}\n   got  {got}", inputs.join("  then  ")));
            }
        }
    }
    println!("{done} cases pass, {waiting} wait for later work");
    assert!(wrong.is_empty() && early.is_empty(), "\n{}", [wrong, early].concat().join("\n"));
}
