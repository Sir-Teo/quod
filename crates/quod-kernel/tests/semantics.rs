//! What evaluation has to give: the cases in the folder `semantics`, one file for each part of the kernel, one case per
//! line, the fields separated by tabs.
//!
//!   name    waits    answer    first input    second input ...
//!
//! All inputs of a case are given to one new kernel. `answer` is what the last one gives, as the Wolfram Language has it
//! where docs/FOUNDATION.md does not decide otherwise. It is compared after evaluating it in a new kernel, so the order
//! in which a sum is written does not matter. REFUSED means that no value may be given.
//!
//! `waits` is empty for cases that must pass. A number is the work package of docs/FOUNDATION.md that will make the case
//! pass; until then it has to fail, and the test complains when it does not. Then empty the field.
//!
//! `QUOD_CASES=file cargo test --test semantics` tries the cases in another file instead, for example many random ones from
//! scripts/random-data.py.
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
const FILES: [&str; 11] = [
    include_str!("semantics/language.tsv"),
    include_str!("semantics/wolfram.tsv"),
    include_str!("semantics/data.tsv"),
    include_str!("semantics/arithmetic.tsv"),
    include_str!("semantics/assume.tsv"),
    include_str!("semantics/random.tsv"),
    include_str!("semantics/values.tsv"),
    include_str!("semantics/sympy.tsv"),
    include_str!("semantics/session.tsv"),
    include_str!("semantics/tutorial.tsv"),
    include_str!("semantics/forms.tsv"),
];
#[test]
fn cases() {
    let (mut wrong, mut early, mut done, mut waiting) = (vec![], vec![], 0, 0);
    let other = std::env::var("QUOD_CASES").ok().map(|f| std::fs::read_to_string(f).expect("a readable file"));
    let files = other.as_deref().map_or(FILES.to_vec(), |f| vec![f]);
    for line in files.iter().flat_map(|f| f.lines()).filter(|l| !l.starts_with('#')) {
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
    // Cases are added, never dropped.
    assert!(other.is_some() || done + waiting >= 5640, "only {} cases are left", done + waiting);
}
