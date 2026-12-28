//! Limits with factorials and Gamma, limits in several variables, roots and what only looks like one, equations over whole
//! numbers, start values, and digits that are claimed. The truths in calculation.tsv come from mpmath with 50 digits, or were
//! worked out by hand, before this ran.
use quod_engine::{arith::canon, numeric};
use quod_expr::{parse, Expr};
use quod_kernel::{Grade, Kernel, Record};
use quod_num::work::Limits;

fn on_a_big_stack(f: fn()) {
    std::thread::Builder::new().stack_size(256 << 20).spawn(f).unwrap().join().unwrap();
}
fn ask(q: &str) -> Record {
    let mut k = Kernel::new(quod_bridge::registry(&[]).unwrap());
    k.answer(&parse(q).unwrap_or_else(|e| panic!("{q}: {}", e.msg)), Limits { units: Some(3_000_000_000), ..Default::default() })
}
/// What is wrong with the answer to `q`, if anything is. `want` is a value, `none` where there is no limit, or `refused`.
fn fault(q: &str, want: &str) -> Option<String> {
    let r = ask(q);
    let head = q.split('[').next().unwrap();
    let v = match r.value() {
        Ok(v) if v.head_name() == Some(head) => Err("left as it is".to_string()),
        Ok(v) => Ok(v.clone()),
        Err(e) => Err(e.text.clone()),
    };
    if let Some(w) = want.strip_prefix('?') {
        return if v.is_err() { None } else { fault(q, w) };
    }
    let bad = |got: String| Some(format!("{q}: {got} instead of {want}"));
    let v = match (want, v) {
        ("refused", Err(_)) => return None,
        ("none", Ok(v)) if v.is_sym("Indeterminate") => return None,
        (_, Err(e)) => return bad(format!("nothing ({e})")),
        (_, Ok(v)) => v,
    };
    let want_ = canon(&parse(want).unwrap());
    // {x -> 2} is the root 2
    let v = if head == "FindRoot" { v.args()[0].args()[1].clone() } else { v };
    let near = |a: &Expr, b: &Expr| numeric::real(a).zip(numeric::real(b)).is_some_and(|(a, b)| (a - b).abs() <= 1e-14 * b.abs().max(if head == "FindRoot" { 1e-6 * b.abs().max(1e-3) } else { 1.0 }));
    (canon(&v) != want_ && !(want != "none" && want != "refused" && near(&v, &want_))).then(|| bad(v.to_string()).unwrap())
}
#[test]
fn values() {
    on_a_big_stack(|| {
        let mut bad = vec![];
        for l in include_str!("calculation.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let (q, want) = l.split_once('\t').unwrap_or_else(|| panic!("{l}"));
            bad.extend(fault(q, want));
        }
        assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
    });
}
/// What is refused says why, in words about the question.
#[test]
fn running_away_is_said() {
    on_a_big_stack(|| {
        for q in ["FindRoot[Tanh[x]-1,{x,1}]", "FindRoot[Exp[-x],{x,1}]", "FindRoot[1/x^2,{x,3}]", "FindRoot[{Tanh[x]==1,y==2},{{x,1},{y,1}}]"] {
            let r = ask(q);
            let text = &r.value().unwrap_err().text;
            assert!(text.starts_with("No root was found"), "{q}: {text}");
        }
    });
}
/// Digits are promised only where bounds or a change of sign vouch for them.
#[test]
fn digits() {
    on_a_big_stack(|| {
        // mpmath: the zero of the slope of the sum of squares, with 50 digits
        let r = ask("FindFit[{{1,2.1},{2,7.8},{3,18.5},{4,31}},a x^b,{a,b},x]");
        let v: Vec<f64> = r.value().unwrap().args().iter().map(|r| r.args()[1].as_real().unwrap()).collect();
        assert!((v[0] - 2.1810203932219731).abs() < 1e-12 && (v[1] - 1.9189685117757961).abs() < 1e-12 && r.grade() == Grade::Certified, "{v:?} {:?}", r.grade());
        let r = ask("FindMaximum[x Exp[-x],{x,2}]");
        let at = r.value().unwrap().args()[1].args()[0].args()[1].as_real().unwrap();
        assert!((at - 1.0).abs() < 1e-14 && !r.because().unwrap().contains("every digit"), "{at} {:?}", r.because());
        // A double root of a system has lost half of its digits.
        let r = ask("FindRoot[{x y==1,x+y==2},{{x,3},{y,0.1}}]");
        assert!(r.grade() == Grade::Checked && !r.because().unwrap().contains("15 digits"), "{:?}", r.because());
    });
}
