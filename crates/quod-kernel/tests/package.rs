//! How another crate adds functions. docs/FOUNDATION.md walks through this file.
use quod_expr::{sym, Expr};
use quod_kernel::{session, Basis, Cx, Found, Function, Grade, Kernel, Kind, Out, Package, Registry, Stop, CORE};
use quod_num::Rat;

pub const PACKAGE: Package = Package {
    name: "samples",
    version: "1",
    prelude: "",
    functions: &[
        Function::new("Harmonic", "Harmonic[n] is 1 + 1/2 + ... + 1/n").args(1, 1).run(Basis::Exact, harmonic).examples(&[("Harmonic[4]", "25/12")]),
        Function::new("PowerRule", "PowerRule[x^n, x] is an antiderivative")
            .args(2, 2)
            .search(power_rule, |a, v, claim| *claim == Expr::fn2(sym::EQUAL, Expr::fn2(sym::D, v.clone(), a[1].clone()), a[0].clone()))
            .examples(&[("PowerRule[x^2, x]", "x^3/3")]),
    ],
};
/// A definition: exact, and nothing to prove.
fn harmonic(cx: &mut Cx, a: &[Expr]) -> Result<Out, Stop> {
    let Some(n) = a[0].as_int() else { return Ok(Out::Same) };
    let Some(n) = n.to_i64().filter(|n| (0..=100_000).contains(n)) else {
        return cx.refuse(Kind::Unsupported, "Harmonic needs a whole number from 0 to 100000");
    };
    let mut s = Rat::from(0);
    for k in 1..=n {
        cx.spend(8 + s.den().bits() as u64 / 8)?;
        s = &s + &Rat::from(k).recip();
    }
    Ok(Out::Done(Expr::rat(s)))
}
/// A search: whatever it finds is shown to the checker, and only a proof about this very question counts as one.
fn power_rule(_: &mut Cx, a: &[Expr]) -> Result<Found, Stop> {
    let (b, n) = a[0].base_exp();
    let Some(m) = n.as_rat().map(|n| &n + &Rat::from(1)).filter(|m| !m.is_zero() && b == a[1]) else { return Ok(Found::Nothing) };
    let v = Expr::of(sym::TIMES, vec![Expr::rat(m.recip()), Expr::fn2(sym::POWER, b, Expr::rat(m))]);
    Ok(match quod_check::derivative(&v, &a[1], &a[0]) {
        Some(proof) => Found::Proved(v, proof),
        None => Found::Weak(v, Basis::Unchecked),
    })
}

#[test]
fn a_package_from_outside() {
    let reg = Registry::new(&[CORE, PACKAGE]).unwrap();
    let mut k = Kernel::new(reg.clone());
    for f in PACKAGE.functions {
        for (question, answer) in f.shown() {
            let want = session().input(answer).unwrap();
            assert_eq!(k.input(question).unwrap().value().unwrap(), want.value().unwrap(), "{question}");
        }
    }
    assert_eq!(k.input("Harmonic[10]").unwrap().grade(), Grade::Exact);
    assert_eq!(k.input("Harmonic[-1]").unwrap().value().unwrap_err().kind, Kind::Unsupported);
    assert_eq!(k.input("Harmonic[1, 2]").unwrap().value().unwrap_err().kind, Kind::Input);
    assert_eq!(k.input("PowerRule[x^2, x]").unwrap().grade(), Grade::Proved);
    // The condition comes from the argument, and Harmonic did not have to know about it.
    assert_eq!(k.input("Harmonic[2 x/x]").unwrap().show(), "3/2\n  valid when  x != 0");
    // Two packages may not define the same name.
    assert!(Registry::new(&[CORE, PACKAGE, PACKAGE]).is_err());
}
