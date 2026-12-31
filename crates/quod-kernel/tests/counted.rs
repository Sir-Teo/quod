//! A function that runs over lists counts its arguments first. One too many would otherwise give its shape to the answer:
//! `Sin[2, {}]` was `{}`.
use quod_expr::Expr;
use quod_kernel::{attr, Kind, Registry};
use quod_num::work::Limits;

#[test]
fn one_argument_too_many_is_refused() {
    let table = Registry::new(&[]).unwrap();
    let mut bad = vec![];
    let mut seen = 0;
    for f in table.all() {
        let name = f.name();
        let hi = f.arity().1;
        if f.attributes() & attr::LISTABLE == 0 || hi == usize::MAX || f.is_inert() {
            continue;
        }
        seen += 1;
        for more in ["7", "{}", "{1, 2}", "<|1 -> 2|>"] {
            for first in ["2", "{2, 3}", "{}"] {
                let mut a = vec![quod_expr::parse(first).unwrap()];
                a.resize(hi, Expr::from(2));
                a.push(quod_expr::parse(more).unwrap());
                let e = Expr::call(name, a);
                let r = quod_kernel::session().answer(&e, Limits { units: Some(10_000_000), ..Default::default() });
                match r.value() {
                    Err(r) if r.kind == Kind::Input => {}
                    r => bad.push(format!("{e}: {r:?}")),
                }
            }
        }
    }
    assert!(seen > 50, "{seen} functions");
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}
