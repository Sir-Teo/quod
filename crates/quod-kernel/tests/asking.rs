//! What a built-in may ask of the kernel, and what the kernel adds to the result without being asked.
use quod_expr::{sym, Expr};
use quod_kernel::*;
use quod_num::work::Limits;
use std::sync::Arc;

fn show(k: &mut Kernel, s: &str) -> String {
    k.input(s).map_or_else(|e| e, |r| format!("{} [{:?}]", r.show().replace("\n  ", " | "), r.grade()))
}
#[track_caller]
fn all(package: Package, t: &[(&str, &str)]) {
    let reg = Registry::new(&[CORE, package]).unwrap();
    let bad: Vec<String> = t.iter().filter_map(|(i, want)| {
        let mut k = Kernel::new(reg.clone());
        let got = i.split(" ;; ").fold(String::new(), |_, s| show(&mut k, s));
        (got != *want).then(|| format!("{i}\n   want {want}\n   got  {got}"))
    }).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
const fn package(functions: &'static [Function]) -> Package {
    Package { name: "asking", version: "1", functions, prelude: "" }
}

#[test]
fn values() {
    // `At[f, x]` waits for `f[x]`; `Lazy[e]` forgets the error; `Twice[e]` ignores the value and asks again.
    const P: Package = package(&[
        Function::new("At", "").args(2, 2).run(Basis::Exact, |cx, a| Ok(Out::Done(Expr::list(vec![cx.value(&Expr::apply(a[0].clone(), vec![a[1].clone()]))?])))),
        Function::new("Lazy", "").args(1, 1).attrs(attr::HOLD_ALL).run(Basis::Exact, |cx, a| {
            let _ = cx.value(&a[0]);
            Ok(Out::Done(Expr::from(0)))
        }),
        Function::new("Deep", "").args(1, 1).run(Basis::Exact, |cx, a| match a[0].as_i64() {
            Some(0) => Ok(Out::Done(Expr::from(0))),
            Some(n) => Ok(Out::Done(cx.value(&Expr::call("Deep", vec![(n - 1).into()]))?)),
            None => Ok(Out::Same),
        }),
    ]);
    all(P, &[
        ("f[x_]:=x^2 ;; At[f,3]", "{9} [Exact]"),
        ("Module[{y=2},At[Function[t,t+y],1]]", "{3} [Exact]"),
        // Conditions, grades and assignments made on the way are not lost.
        ("At[Function[t,t/t],x]", "{1} | valid when  x != 0 [Exact]"),
        ("At[Function[t,n=t],x/x];n", "1 | valid when  x != 0 [Exact]"),
        ("At[Function[t,(n=1;t)],x/x] ;; n", "1 | valid when  x != 0 [Exact]"),
        ("At[Sin,1.]", "{0.8414709848078965} [Checked]"),
        ("At[Function[t,Integrate[t^2,t]],x]", "{x^3/3} [Proved]"),
        ("f[t_/;t/t==1]:=5 ;; At[f,x]", "{5} | valid when  x != 0 [Exact]"),
        // A call that has no value is one that says so.
        ("At[Function[t,t],0/0]", "{Indeterminate} [Exact]"),
        ("Lazy[1+1]", "0 [Exact]"),
        // Leaving is not an error that a built-in may keep to itself.
        ("Catch[At[Throw,5]]", "5 [Exact]"),
        ("Catch[Lazy[Throw[x/x]]]", "1 | valid when  x != 0 [Exact]"),
        ("Lazy[Sin[1,2]]", "Sin takes 1 argument but was given 2 [NoClaim]"),
        ("Do[If[i==2,Lazy[Break[]]];n=i,{i,5}];n", "1 [Exact]"),
        ("Deep[15]", "0 [Exact]"),
        ("Deep[17]", "Functions that evaluate functions are nested too deeply here [NoClaim]"),
        ("Deep[17] ;; 1+1", "2 [Exact]"),
    ]);
}
#[test]
fn attempts() {
    // The value of the first argument, or the second if it cannot be had for the work the third allows.
    const P: Package = package(&[Function::new("Try", "").args(3, 3).attrs(attr::HOLD_ALL).run(Basis::Exact, |cx, a| {
        let units = a[2].as_i64().unwrap() as u64;
        match cx.attempt(&a[0], units)? {
            Ok(v) => Ok(Out::Done(v)),
            Err(_) => Ok(Out::Eval(a[1].clone())),
        }
    })]);
    all(P, &[
        ("Try[1+1,0,1000000]", "2 [Exact]"),
        ("Try[While[True],7,1000000]", "7 [Checked]"),
        ("Try[Sin[1,2],7,1000000]", "7 [Checked]"),
        ("Try[Try[While[True],While[True],1000],7,1000000]", "7 [Checked]"),
        ("Try[(n=1;While[True]),n,1000000]", "1 [Checked]"),
        ("Catch[Try[Throw[3],7,1000000]]", "3 [Exact]"),
    ]);
    // What the caller allowed is not the function's to catch.
    let mut k = Kernel::new(Registry::new(&[CORE, P]).unwrap());
    let q = quod_expr::parse("Try[While[True],7,1000000000000000]").unwrap();
    let r = k.answer(&q, Limits { units: Some(1_000_000), ..Default::default() });
    assert_eq!(r.value().unwrap_err().kind, Kind::Budget);
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let press = stop.clone();
    let t = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(100));
        press.store(true, std::sync::atomic::Ordering::Relaxed);
    });
    let r = k.answer(&q, Limits { cancel: Some(stop), ..Default::default() });
    t.join().unwrap();
    assert_eq!(r.value().unwrap_err().kind, Kind::Cancelled);
}
#[test]
fn searches() {
    const P: Package = package(&[
        // Answers may be written as anybody would write them; the kernel puts them in normal form.
        Function::new("Raw", "").args(1, 1).search(|_, a| Ok(Found::Weak(Expr::fn2(sym::PLUS, a[0].clone(), Expr::fn2(sym::PLUS, 1.into(), 1.into())), Basis::Certified)), |_, _, _| false),
        Function::new("Asks", "").args(1, 1).search(|_, a| Ok(Found::Weak(Expr::call("Asks", a.to_vec()), Basis::Certified)), |_, _, _| false),
        // Both roots of x^2 = a, one of them only where a is not 0.
        Function::new("Roots", "").args(1, 1).search(|cx, a| {
            let r = Expr::call("Sqrt", vec![a[0].clone()]);
            let other = cx.under(Expr::fn2(sym::TIMES, (-1).into(), r.clone()), [Expr::fn2(sym::UNEQUAL, a[0].clone(), 0.into())]);
            Ok(Found::Weak(Expr::list(vec![r, other]), Basis::Certified))
        }, |_, _, _| false),
        // Tried numbers first, then brought a proof: the numbers do not matter any more.
        Function::new("Tried", "").args(1, 1).search(|cx, a| {
            cx.machine();
            Ok(quod_check::equal(&a[0], &a[0]).map_or(Found::Nothing, |p| Found::Proved(a[0].clone(), p)))
        }, |a, v, c| *c == Expr::fn2(sym::EQUAL, a[0].clone(), v.clone())),
        Function::new("Total", "").args(3, 3).attrs(attr::HOLD_ALL).binds(|a| vec![a[1].clone()]).search(|_, _| Ok(Found::Weak(1.into(), Basis::Certified)), |_, _, _| false),
    ]);
    all(P, &[
        ("Raw[3]", "5 [Certified]"),
        ("Asks[3]", "Asks[3] [NoClaim]"),
        ("Asks[3]+1", "1 + Asks[3] [NoClaim]"),
        ("Roots[4]", "{2, -2} [Certified]"),
        ("Roots[0]", "{0, Indeterminate} | note  The value depended on a condition that does not hold here: 0 != 0 [Certified]"),
        ("Total[1/x,x,1/y]", "1 | valid when  y != 0 [Certified]"),
    ]);
    let mut k = Kernel::new(Registry::new(&[CORE, P]).unwrap());
    let r = k.input("r=Roots[a]").unwrap();
    assert_eq!([r.conditions_of(0).len(), r.conditions_of(1).len()], [0, 1]);
    // A proof that both sides are the same thing proves nothing.
    assert_eq!(k.input("Tried[x+1]").unwrap().grade(), Grade::Unverified);
}
#[test]
fn heads_and_numbers() {
    struct Hypot;
    impl quod_code::Numeric for Hypot {
        fn name(&self) -> &str {
            "Hypot"
        }
        fn real(&self, x: &[f64]) -> f64 {
            x[0].hypot(x[1])
        }
    }
    const P: Package = package(&[
        Function::new("Line", "Line[a, b][x] is a x + b").args(2, 2).on_head(|_, h, a| match (h.args(), a) {
            ([p, q], [x]) => Ok(Out::Eval(Expr::fn2(sym::PLUS, Expr::fn2(sym::TIMES, p.clone(), x.clone()), q.clone()))),
            _ => Ok(Out::Same),
        }),
        Function::new("Hypot", "").args(2, 2).numeric(&Hypot),
        // The value of a formula in x at 0.5, compiled.
        Function::new("Half", "").args(1, 1).run(Basis::Machine, |cx, a| match cx.compile(a, &[Expr::sym("x")]) {
            Ok(p) => Ok(p.run(&[0.5f64]).map_or(Out::Same, |v| Out::Done(Expr::real(v[0])))),
            Err(e) => cx.refuse(Kind::Unsupported, format!("{e} has no numbers")),
        }),
    ]);
    all(P, &[
        ("Line[2,1][5]", "11 [Exact]"),
        ("Line[x/x,1][5]", "6 | valid when  x != 0 [Exact]"),
        ("Map[Line[2,b],{1,2}]", "{b + 2, b + 4} [Exact]"),
        ("Line[2,1][5,6]", "Line[2, 1][5, 6] [NoClaim]"),
        ("Hypot[3.,4]", "5. [Checked]"),
        ("Hypot[3,4]", "Hypot[3, 4] [NoClaim]"),
        ("Hypot[3.,y]", "Hypot[3., y] [NoClaim]"),
        ("Hypot[{3.,6.},{4,8}]", "{5., 10.} [Checked]"),
        ("Half[Hypot[3,8 x]]", "5. [Checked]"),
        ("Half[g[x]]", "g[x] has no numbers [NoClaim]"),
        ("Log[2.5]", "0.9162907318741551 [Checked]"),
        ("Log[0]", "Indeterminate | note  The value depended on a condition that does not hold here: 0 != 0 [Exact]"),
    ]);
}
#[test]
fn sources_and_steps() {
    const P: Package = package(&[
        Function::new("Height", "").args(1, 1).run(Basis::Exact, |cx, _| {
            cx.source(Arc::new(Source::new("atlas", "a height")));
            Ok(Out::Done(Expr::from(8849)))
        }),
        Function::new("Slowly", "").args(1, 1).run(Basis::Exact, |cx, a| {
            let v = cx.explain(|cx| {
                if cx.explains() {
                    cx.step(Step::new("look", a[0].clone(), a[0].clone()));
                }
                let v = cx.value(&Expr::fn2(sym::PLUS, a[0].clone(), 1.into()))?;
                Ok((v.clone(), Step::new("add-one", a[0].clone(), v).with(1.into())))
            })?;
            Ok(Out::Done(v))
        }),
    ]);
    all(P, &[("Height[x]/2", "8849/2 | sources  atlas: a height [Sourced]"), ("If[Height[x]>1,1,2]", "1 | sources  atlas: a height [Sourced]"), ("Height[x]+0.5", "8849.5 | sources  atlas: a height [Checked]")]);
    let mut k = Kernel::new(Registry::new(&[CORE, P]).unwrap());
    assert!(k.input("Slowly[2]").unwrap().steps().is_empty());
    k.explain(true);
    let r = k.input("Slowly[2]").unwrap();
    let [s] = r.steps() else { panic!("{:?}", r.steps()) };
    assert_eq!((s.rule, s.inner.len(), s.to.to_string().as_str(), s.with.len()), ("add-one", 1, "3", 1));
    assert!(k.input("1+1").unwrap().steps().is_empty());
}
#[test]
fn preludes() {
    const F: &[Function] = &[Function::new("Double", "twice"), Function::new("Zero", "0 at 0")];
    const fn with(prelude: &'static str) -> Package {
        Package { name: "p", version: "1", functions: F, prelude }
    }
    let reg = Registry::new(&[CORE, with("Double[x_]:=2 x;Zero[0]=0")]).unwrap();
    for mut k in [Kernel::new(reg.clone()), Kernel::new(reg.clone()).fork()] {
        assert_eq!(show(&mut k, "{Double[a],Zero[0],Zero[1]}"), "{2*a, 0, Zero[1]} [Exact]");
        // The same protection as for everything else in the table, once the package has been read.
        assert_eq!(show(&mut k, "Double[x_]:=3 x"), "Double is built in and can't be redefined [NoClaim]");
    }
    for bad in ["Double[x_]:=", "Sin[1,2]", "Double[x_]=y/y"] {
        assert!(Registry::new(&[CORE, with(bad)]).is_err(), "{bad}");
    }
}
/// `t$1` in two sessions are two variables.
#[test]
fn variables_of_other_sessions() {
    let mut one = session();
    let r = one.input("Module[{t},t]").unwrap();
    assert_eq!(r.show(), "t$1");
    let bytes = r.save();
    let mut two = session();
    let _ = two.input("m=Module[{t},t]").unwrap();
    let old = Saved::load(&bytes, &two).unwrap();
    let diff = Expr::call("Subtract", vec![old.get("value").unwrap().clone(), Expr::sym("m")]);
    assert_ne!(two.eval(&diff).unwrap().expr().to_string(), "0");
    assert!(two.input("t$1").is_err() && two.input("t$x").is_ok());
    // Kernels made from one another count together.
    let (mut a, mut b) = (two.fork(), two.fork());
    let (x, y) = (a.input("Module[{t},t]").unwrap(), b.input("Module[{t},t]").unwrap());
    assert_ne!(x.value().unwrap(), y.value().unwrap());
}
