//! How another crate adds functions. docs/FOUNDATION.md walks through this file.
use quod_expr::{sym, Expr};
use quod_kernel::{session, Basis, Cx, Found, Function, Grade, Kernel, Kind, Out, Package, Registry, Stop};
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
        Function::new("SolveLinear", "SolveLinear[a x == b, x] gives the solutions, by cases if they depend on names")
            .args(2, 2)
            .run(Basis::Exact, solve_linear)
            .examples(&[("SolveLinear[2 x == 6, x]", "{{x -> 3}}")]),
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
/// An answer by cases. Which of them holds is for the assumptions to say, now or when the names get values.
fn solve_linear(cx: &mut Cx, a: &[Expr]) -> Result<Out, Stop> {
    if a[0].is(sym::TRUE) || a[0].is(sym::FALSE) {
        // Every x, or none.
        return Ok(Out::Done(Expr::list(if a[0].is(sym::TRUE) { vec![Expr::list(vec![])] } else { vec![] })));
    }
    let (Some([l, r]), x) = (a[0].args_if(sym::EQUAL), &a[1]) else { return Ok(Out::Same) };
    let d = Expr::fn2(sym::PLUS, l.clone(), Expr::fn2(sym::TIMES, (-1).into(), r.clone()));
    let c = cx.value(&Expr::call("CoefficientList", vec![d, x.clone()]))?;
    let c: Vec<Expr> = (0..c.len()).filter_map(|k| c.at(k)).collect();
    // Without x there is still the question whether 0 == c.
    let (b, m) = match &c[..] {
        [] => (0.into(), 0.into()),
        [b] => (b.clone(), 0.into()),
        [b, m] => (b.clone(), m.clone()),
        _ => return cx.refuse(Kind::Unsupported, "SolveLinear needs a linear equation"),
    };
    let b = cx.value(&Expr::fn2(sym::TIMES, (-1).into(), b))?;
    let root = Expr::fn2(sym::TIMES, b.clone(), Expr::fn2(sym::POWER, m.clone(), (-1).into()));
    let case = |v: Expr, e: Expr| Expr::list(vec![v, Expr::fn2(sym::UNEQUAL, e, 0.into())]);
    let one = Expr::list(vec![Expr::list(vec![Expr::fn2(sym::RULE, x.clone(), root)])]);
    let cases = Expr::list(vec![case(one, m), case(Expr::list(vec![]), b)]);
    Ok(Out::Eval(Expr::fn2(sym::PIECEWISE, cases, Expr::list(vec![Expr::list(vec![])]))))
}

#[test]
fn answers_by_cases() {
    let reg = Registry::new(&[PACKAGE]).unwrap();
    for (question, answer) in [
        ("SolveLinear[a x == b, x]", "Piecewise[{{{{x -> b/a}}, a != 0}, {{}, b != 0}}, {{}}]"),
        ("SolveLinear[a x == b, x] /. a -> 0", "Piecewise[{{{}, b != 0}}, {{}}]"),
        ("SolveLinear[a x == b, x] /. {a -> 2, b -> 5}", "{{x -> 5/2}}"),
        ("SolveLinear[a x == b, x] /. {a -> 0, b -> 5}", "{}"),
        ("SolveLinear[a x == b, x] /. {a -> 0, b -> 0}", "{{}}"),
        ("SolveLinear[a x == b + x, x] /. a -> 1", "Piecewise[{{{}, b != 0}}, {{}}]"),
        ("Assuming[a > 0, SolveLinear[a x == b, x]]", "{{x -> b/a}}\n  valid when  a > 0"),
        ("Assuming[a > 0, SolveLinear[-a x == b, x]]", "{{x -> -b/a}}\n  valid when  a > 0"),
        ("Assuming[a < 1 && b > 2, SolveLinear[(a - 1) x == b, x]]", "{{x -> b/(a - 1)}}\n  valid when  a < 1"),
        ("SolveLinear[x == x, x]", "{{}}"),
        ("SolveLinear[x == x + 1, x]", "{}"),
        // Pi/4 is what ArcTan[1] is, so nothing depends on a case here.
        ("SolveLinear[(ArcTan[1] - Pi/4) x == 1, x]", "{}"),
    ] {
        assert_eq!(Kernel::new(reg.clone()).input(question).unwrap().show(), answer, "{question}");
    }
    let r = Kernel::new(reg).input("SolveLinear[x^2 == 4, x]").unwrap();
    assert_eq!(r.value().unwrap_err().kind, Kind::Unsupported);
}
#[test]
fn a_package_from_outside() {
    let reg = Registry::new(&[PACKAGE]).unwrap();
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
    assert!(Registry::new(&[PACKAGE, PACKAGE]).is_err());
}
