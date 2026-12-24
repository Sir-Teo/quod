//! Numbers that are 0 though nothing in them looks like it: a pivot, a leading coefficient or a denominator may be one.
use quod_kernel::Kernel;

const ROOTS: &str = "(Sqrt[3+2Sqrt[2]]-1-Sqrt[2])";
const LOGS: &str = "(Log[6]-Log[2]-Log[3])";
const ANGLES: &str = "Cos[Pi-ArcCos[3/5]-ArcCos[4/5]]";

fn ask(q: &str) -> String {
    let mut k = Kernel::new(quod_kernel::Registry::new(&[]).unwrap());
    match k.input(q).unwrap().value() {
        Ok(v) => v.to_string(),
        Err(r) => format!("refused: {}", r.text),
    }
}
#[test]
fn hidden_zeros_count_as_zeros() {
    for z in [ROOTS, LOGS, ANGLES] {
        for (q, want) in [
            ("Z", "0"),
            ("Z x+y", "y"),
            ("x^Z", "1"),
            ("Det[{{Z,2},{3,4}}]", "-6"),
            ("MatrixRank[{{Z,1},{0,2}}]", "1"),
            ("NullSpace[{{Z,0},{0,1}}]", "{{1, 0}}"),
            ("Exponent[Z x^2+x,x]", "1"),
            ("CoefficientList[Z x^2+x,x]", "{0, 1}"),
        ] {
            assert_eq!(ask(&q.replace('Z', z)), want, "{q} for {z}");
        }
        let r = ask(&format!("1/{z}"));
        assert!(r.contains("ComplexInfinity") || r.contains("refused"), "1/{z} = {r}");
    }
    // Two rows that are the same, one of them written otherwise.
    assert_eq!(ask("Det[{{Sqrt[3+2Sqrt[2]],1+Sqrt[2]},{1,1}}]"), "0");
    assert_eq!(ask("MatrixRank[{{Sqrt[2]Sqrt[3],1},{Sqrt[6],1}}]"), "1");
}
#[test]
fn numbers_that_are_only_small_are_not_zero() {
    for q in ["Sqrt[2]-141421356237/100000000000", "Log[6]-Log[2]-Log[3]+1/10^30", "Sin[1/10^20]"] {
        assert_ne!(ask(q), "0", "{q}");
    }
    assert_eq!(ask("MatrixRank[{{Sqrt[2]-141421356237/100000000000,1},{0,2}}]"), "2");
}
