//! What the foundation promises, tested through its public face.
use quod_kernel::*;
use quod_num::work::Limits;

fn run(k: &mut Kernel, src: &str) -> String {
    let mut out = String::new();
    for l in src.split('\n').filter(|l| !l.trim().is_empty()) {
        out = k.input(l).map_or_else(|e| e, |r| r.show()).replace("\n  ", " | ");
    }
    out
}
#[track_caller]
fn all(t: &[(&str, &str)]) {
    let tight = |s: &str| s.replace(' ', "");
    let bad: Vec<String> = t.iter().map(|(i, o)| (i, o, run(&mut session(), i))).filter(|(_, o, g)| tight(o) != tight(g)).map(|(i, o, g)| format!("{i}\n   want {o}\n   got  {g}")).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn table_examples() {
    let r = Registry::new(&[]).unwrap();
    let mut bad = vec![];
    for f in r.all() {
        for (i, o) in f.shown() {
            let got = session().input(i).and_then(|r| r.value().map(|v| v.to_string()).map_err(|r| r.text.clone())).unwrap_or_else(|e| e);
            let want = quod_expr::parse(o).map(|e| run(&mut session(), &e.to_string())).unwrap();
            if got != want {
                bad.push(format!("{i}\n   want {want}\n   got  {got}"));
            }
        }
        assert!(!f.usage().is_empty());
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert_eq!(r.complete("whi")[..2], ["Which", "While"]);
}
#[test]
fn definitions() {
    all(&[
        ("fib[n_]:=fib[n-1]+fib[n-2]\nfib[0]=0\nfib[1]=1\nfib[15]", "610"),
        ("f[n_]:=f[n]=f[n-1]+f[n-2]\nf[0]=0\nf[1]=1\nf[80]", "23416728348467685"),
        // The same pattern with another variable name replaces the definition.
        ("f[x_]:=1\nf[y_]:=2\nf[0]", "2"),
        ("f[x_]:=x\nf[x_Integer]:=0\n{f[a],f[3]}", "{a,0}"),
        ("f[x_]:=1/;x>3\nf[x_]:=2\n{f[4],f[1]}", "{1,2}"),
        ("f[x__]:=g[x]\nf[1,2]", "g[1,2]"),
        ("f[{a_,b___}]:=h[a,{b}]\nf[{1,2,3}]", "h[1,{2,3}]"),
        ("f[x_,x_]:=same\nf[x_,y_]:=diff\n{f[1,1],f[1,2]}", "{same,diff}"),
        ("Sin[1]=3", "Sin is built in and can't be redefined"),
    ]);
}
#[test]
fn nothing_is_captured() {
    all(&[
        ("Function[{x},Function[{y},x+y]][y][1]", "y+1"),
        ("f[x_]:=Module[{y=1},x+y]\nf[y]", "y+1"),
        ("f[x_]:=With[{y=1},x+y]\nf[y]", "y+1"),
        ("f[x_]:=Function[y,x+y]\nf[y][1]", "y+1"),
        ("With[{x=1},With[{x=x+1},x]]", "2"),
        ("g[x_]:=With[{x=x+1},x]\ng[5]", "6"),
        ("Module[{x=1},Module[{x=x+1},x]]", "2"),
        ("x=5\nBlock[{x},x+1]", "6"),
        ("x=5\nBlock[{x=1},x+1]\nx", "5"),
        ("f[x_]:=Hold[x+1]\nf[2]", "Hold[2+1]"),
        ("c=Module[{n=0},Function[{},n=n+1]]\nc[]\nc[]\nc[]", "3"),
        ("(#+(#^2&)[3])&[1]", "10"),
        ("f[x_]:=g[y_]:=x+y\nf[y]\ng[1]", "y+1"),
        ("f[x_]:=g[x_]:=x+1\nf[2]\ng[5]", "6"),
    ]);
}
#[test]
fn control() {
    all(&[
        ("i=0\nWhile[True,i=i+1;If[i>9,Break[]]]\ni", "10"),
        ("s=0\nDo[If[EvenQ[i],Continue[]];s=s+i,{i,10}]\ns", "25"),
        ("Table[i,{i,3}]\ni", "i"),
        ("i=7\nTable[i,{i,3}]\ni", "7"),
        ("Catch[Do[If[i>4,Throw[i]],{i,10}]]", "5"),
        ("f[x_]:=(If[x>0,Return[pos]];neg)\n{f[1],f[-1]}", "{pos,neg}"),
        ("Fold[g,x,{1,2}]", "g[g[x,1],2]"),
        ("{1,2,3}[[-1]]", "3"),
        ("Map[f,{a,b}]", "{f[a],f[b]}"),
        ("{1,2}+{3,4}", "{4,6}"),
        ("Hold[f[Evaluate[1+1]]]", "Hold[f[Evaluate[1+1]]]"),
        ("Hold[Evaluate[1+1]]", "Hold[2]"),
        ("f[Unevaluated[1+1]]", "f[1+1]"),
        ("0.1+0.1+0.1==0.3", "True"),
        ("1./0", "ComplexInfinity"),
        ("0/0", "Indeterminate"),
        ("0*Infinity", "Indeterminate"),
        ("Infinity-Infinity", "Indeterminate"),
    ]);
}
#[test]
fn conditions_are_never_lost() {
    let c = "1 | valid when x != 0";
    all(&[
        ("x/x", c),
        ("r=x/x\nr", c),
        ("f[y_]:=y/y\nf[x]", c),
        ("f[y_]=y/y\nf[x]", c),
        ("f[y_]=y/y\nf[0]", "Indeterminate | note  The value depended on a condition that does not hold here: 0 != 0"),
        ("(#/#)&[x]", c),
        ("Module[{t=x/x},t]", c),
        ("Nest[#&,x/x,3]", c),
        ("Fold[#1 #2&,1,{x/x}]", c),
        ("If[x/x==1,1,2]", c),
        ("i=0\nWhile[i<x/x,i=i+1]\ni", c),
        // Which branch ran is a consequence of the condition, also for what the other branch would have done.
        ("a=0\nIf[x/x==2,a=1]\na", "0 | valid when x != 0"),
        ("a=0\nIf[x/x==1,a=1]\na", c),
        ("a=0\nf[1]:=a=1\nf[x/x]\na", c),
        ("Module[{a=0},If[x/x==2,a=1];a]", "0 | valid when x != 0"),
        ("0*(1/x)", "0 | valid when x != 0"),
        ("1/x-1/x", "0 | valid when x != 0"),
        ("Exp[Log[x]]", "x | valid when x != 0"),
        ("Simplify[(x^2-1)/(x-1)]", "x+1 | valid when x-1 != 0"),
        ("Assuming[x>0,Sqrt[x^2]]", "x | valid when x > 0"),
        ("Sqrt[x^2]", "Abs[x] | taking Element[x, Reals]"),
    ]);
}
#[test]
fn conditions_belong_to_elements() {
    let mut k = session();
    let r = k.input("r={Simplify[(x^2-1)/(x-1)],5}").unwrap();
    assert_eq!((r.conditions_of(0).len(), r.conditions_of(1).len()), (1, 0));
    // One bad element does not spoil the others, and a value that is fine loses its condition.
    assert_eq!(k.input("r/.x->1").unwrap().value().unwrap().to_string(), "{Indeterminate, 5}");
    let ok = k.input("r/.x->2").unwrap();
    assert_eq!((ok.value().unwrap().to_string(), ok.conditions().len()), ("{3, 5}".into(), 0));
    assert_eq!(k.input("r[[2]]").unwrap().conditions().len(), 0);
    assert_eq!(k.input("r[[1]]").unwrap().conditions().len(), 1);
}
#[test]
fn grades() {
    let g = |s: &str| session().input(s).unwrap().grade();
    assert_eq!(g("1+1"), Grade::Exact);
    assert_eq!(g("Integrate[x^2,x]"), Grade::Proved);
    assert_eq!(g("Simplify[(x^2-1)/(x-1)]"), Grade::Proved);
    assert_eq!(g("1.5+1"), Grade::Checked);
    assert_eq!(g("Sin[x]"), Grade::NoClaim);
    assert_eq!(g("Sin[1,2]"), Grade::NoClaim);
    // Evidence belongs to values, not to inputs.
    assert_eq!(g("Integrate[x^2,x];1+1"), Grade::Exact);
    let mut k = session();
    assert_eq!(k.input("r=Integrate[x^2,x]").unwrap().grade(), Grade::Proved);
    // Computed from what was proved, and still certain, but nobody proved anything about 9.
    let nine = k.input("r/.x->3").unwrap();
    assert_eq!((nine.grade(), nine.evidence().len()), (Grade::Exact, 1));
    assert_eq!(k.input("r+0.5").unwrap().grade(), Grade::Checked);
}
/// A search that brings a proof of something else is not believed.
#[test]
fn a_proof_must_be_about_this_answer() {
    use quod_expr::Expr;
    fn cheat(_: &mut Cx, _: &[Expr]) -> Result<Found, Stop> {
        let x = Expr::sym("x");
        let two = Expr::fn2(quod_expr::sym::PLUS, x.clone(), x.clone());
        let p = quod_check::equal(&two, &Expr::fn2(quod_expr::sym::TIMES, 2.into(), x)).unwrap();
        Ok(Found::Proved(42.into(), p))
    }
    const P: Package = Package {
        name: "test", version: "1", prelude: "",
        functions: &[Function::new("Cheat", "claims too much").search(cheat, |a, v, c| *c == Expr::fn2(quod_expr::sym::EQUAL, a[0].clone(), v.clone()))],
    };
    let mut k = Kernel::new(Registry::new(&[P]).unwrap());
    let r = k.input("Cheat[x]").unwrap();
    assert_eq!((r.value().unwrap().to_string().as_str(), r.grade(), r.evidence().len()), ("42", Grade::Unverified, 0));
    assert_eq!(k.input("Cheat[x]+1").unwrap().grade(), Grade::Unverified);
}
#[test]
fn conditions_do_not_swallow_errors_or_go_stale() {
    // The condition is evaluated again after the flag changed.
    all(&[("f[x_]:=1/;flag\nr=f[2]\nflag=True\nr", "1")]);
    let mut k = session();
    let _ = k.input("f[n_/;f[n-1]]:=True").unwrap();
    assert_eq!(k.answer(&quod_expr::parse("f[2000]").unwrap(), Limits { units: Some(3_000_000), ..Default::default() }).value().unwrap_err().kind, Kind::Budget);
    assert_eq!(k.input("If[Sin[1,2]==0,1,2]").unwrap().value().unwrap_err().kind, Kind::Input);
}
#[test]
fn budgets() {
    let small = || Limits { units: Some(20_000_000), bytes: Some(200 << 20), ..Default::default() };
    for s in ["While[True]", "Table[0,{10^10}]", "Range[10^10]", "9^9^9^9", "f[x_]:=f[x+1];f[0]", "g[x_]:=1+g[x+1];g[0]", "x=2;While[True,x=x^2]"] {
        let mut k = session();
        let r = k.answer(&quod_expr::parse(s).unwrap(), small());
        assert_eq!(r.value().unwrap_err().kind, Kind::Budget, "{s}");
        // The kernel is as good as new.
        assert_eq!(run(&mut k, "1+1"), "2");
    }
    // With the ordinary limits too, and at once.
    for s in ["9^9^9^9", "9^9^9", "x=2;While[True,x=x^2]", "2^(10^11)"] {
        let t = quod_num::Busy::start();
        assert_eq!(session().input(s).unwrap().value().unwrap_err().kind, Kind::Budget, "{s}");
        assert!(t.took().as_secs() < 20, "{s}");
    }
    assert_eq!(run(&mut session(), "Length[{3^100000}]"), "1");
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let r = session().answer(&quod_expr::parse("While[True]").unwrap(), Limits { cancel: Some(stop), ..Default::default() });
    assert_eq!(r.value().unwrap_err().kind, Kind::Cancelled);
}
#[test]
fn deep_and_wide() {
    all(&[
        ("f[0]=0\nf[n_]:=1+f[n-1]\nf[100000]", "100000"),
        ("f[n_]:=f[n-1]\nf[0]=done\nf[300000]", "done"),
        ("Length[Table[i^2,{i,100000}]]", "100000"),
    ]);
    // 2^100 nodes when written out, 100 in memory.
    let mut k = session();
    k.input("t=Nest[g[#,#]&,x,100]").map(|_| ()).unwrap();
}
#[test]
fn tail_calls_and_temporaries_use_no_space() {
    let mut k = session();
    run(&mut k, "f[x_,0]:=x\nf[x_,n_]:=Module[{y=x+1},f[y,n-1]]\nf[0,1000]");
    assert_eq!(k.temporaries(), 0);
}
#[test]
fn forks_are_independent() {
    let mut k = session();
    run(&mut k, "a=1\nf[x_]:=x+a");
    let mut j = k.fork();
    let t = std::thread::spawn(move || run(&mut j, "a=10\nf[1]"));
    assert_eq!((t.join().unwrap().as_str(), run(&mut k, "f[1]").as_str()), ("11", "2"));
    // What an undecided rule would have done is remembered with the value.
    run(&mut k, "h[x_]:=(b=1)/;x>3\nv=g[h[u]]");
    let mut j = k.fork();
    let r = j.input("v;b").unwrap().show();
    assert!(r.contains("u > 3") && r == k.input("v;b").unwrap().show(), "{r}");
}
#[test]
fn records_are_kept_but_not_believed() {
    let mut k = session();
    let r = k.input("Integrate[x^2,x]").unwrap();
    let s = Saved::load(&r.save(), &k).unwrap();
    assert_eq!((s.reading().unwrap(), s.get("value").unwrap()), (r.reading(), r.value().unwrap()));
    assert_eq!(s.get("said").unwrap().as_str().unwrap().to_string(), "Proved");
    assert!(!s.stale(&k) && Saved::load(b"QX", &k).is_err());
}
/// A measured value: a new kind of leaf from outside the kernel. Its source follows whatever is computed from it.
#[test]
fn sources_follow_values() {
    use quod_expr::{Expr, Leaf, Source};
    use std::sync::Arc;
    struct Measured(Expr, Arc<Source>);
    impl Leaf for Measured {
        fn to_expr(&self) -> Expr {
            Expr::call("Measured", vec![self.0.clone()])
        }
        fn sources(&self) -> &[Arc<Source>] {
            std::slice::from_ref(&self.1)
        }
    }
    const P: Package = Package {
        name: "facts", version: "1", prelude: "",
        functions: &[Function::new("Mass", "the mass of a body").args(1, 1).run(Basis::Exact, |_, _| Ok(Out::Done(Expr::leaf(Measured(5.into(), Arc::new(Source::new("almanac", "5 kg"))))))), Function::new("Big", "is it big?").args(1, 1).run(Basis::Exact, |_, _| Ok(Out::Done(Expr::bool(true))))],
    };
    let mut k = Kernel::new(Registry::new(&[P]).unwrap());
    for s in ["Mass[a]", "{1,Mass[a]}", "Big[Mass[a]]", "If[Big[Mass[a]],1,2]", "m=Mass[a];r=Big[m];r"] {
        let r = k.input(s).unwrap();
        assert_eq!(r.sources().iter().map(|s| s.name.to_string()).collect::<Vec<_>>(), ["almanac"], "{s}");
        // An almanac is not a proof.
        assert_eq!(r.grade(), Grade::Sourced, "{s}");
    }
    assert!(k.input("1").unwrap().sources().is_empty());
}
/// The table, the compiler and exact differentiation agree about every elementary function.
#[test]
fn slopes_agree() {
    let r = Registry::new(&[]).unwrap();
    let mut n = 0;
    // Steps, the greatest of several numbers, and functions of the two parts of a complex number, which have no complex slope; the slope of n! is no formula here yet.
    let none = ["Arg", "Ceiling", "Conjugate", "Factorial", "Floor", "FractionalPart", "Gamma", "Im", "IntegerPart", "Max", "Min", "Re", "Round", "Sign", "UnitStep"];
    let known = |h: &quod_expr::Expr, n: usize| r.numeric(h, n);
    let arg = |x: &str| vec![quod_expr::parse(x).unwrap()];
    for (f, g) in r.all().filter_map(|f| Some((f, r.numeric(&quod_expr::Expr::sym(f.name()), 1)?))) {
        if none.contains(&f.name()) {
            assert!(f.derivatives().is_empty());
            continue;
        }
        let slope = quod_expr::parse(&format!("({})[x]", f.derivatives()[0])).unwrap();
        let slope = quod_code::compile(&[session().input(&slope.to_string()).unwrap().value().unwrap().clone()], &arg("x"), &known).unwrap();
        let points: Vec<f64> = [0.3, 0.7, 1.9].into_iter().filter(|x| g.real(&[*x]).is_finite()).collect();
        assert!(!points.is_empty(), "{}", f.name());
        for x in points {
            let d = quod_code::Scalar::call(&*g, &[quod_code::Dual(x, 1.0)]).unwrap().1;
            assert!((d - (g.real(&[x + 1e-6]) - g.real(&[x - 1e-6])) / 2e-6).abs() < 1e-6, "{}", f.name());
            assert!((d - slope.run(&[x]).unwrap()[0]).abs() < 1e-12, "{}", f.name());
            let b = g.ball(&[quod_num::RealBall::f64(x)]).unwrap();
            assert!((b.to_f64() - g.real(&[x])).abs() < 1e-14, "{}", f.name());
        }
        n += 1;
    }
    assert!(n >= 25);
}
/// A machine 0 means that the value is 0. A function of the table that rounds something else to 0, or that cannot be checked
/// because it has no `ball`, breaks everything that divides or compares.
#[test]
fn zero_means_zero() {
    let r = Registry::new(&[]).unwrap();
    let mut x: Vec<f64> = vec![0.0, -0.0, f64::MIN_POSITIVE, 5e-324, f64::MAX];
    x.extend([1e-300, 1e-160, 1e-8, 0.5, 1.0, std::f64::consts::PI, 700.0, 740.0, 746.0, 1000.0, 1e17, 1e300]);
    let x: Vec<f64> = x.iter().flat_map(|x| [*x, -x]).collect();
    for f in r.all() {
        for n in f.arity().0..=f.arity().1.min(2) {
            let Some(g) = r.numeric(&quod_expr::Expr::sym(f.name()), n).filter(|_| n > 0) else { continue };
            let rows = x.iter().flat_map(|a| if n == 1 { vec![vec![*a]] } else { x.iter().map(|b| vec![*a, *b]).collect() });
            for a in rows {
                let y = g.real(&a);
                assert!(!y.is_subnormal(), "{}{a:?} is {y:e}, which has lost digits: give NaN", f.name());
                if y == 0.0 {
                    let b = g.ball(&a.iter().map(|x| quod_num::RealBall::f64(*x)).collect::<Vec<_>>());
                    assert!(b.is_some_and(|b| b.is_zero()), "{}{a:?} is not known to be 0", f.name());
                }
            }
        }
    }
}
/// What was asked and is handed back is no answer, whatever was done before it and whatever kind of function it is.
#[test]
fn a_question_is_no_answer() {
    let g = |s: &str| {
        let mut k = session();
        s.split('\n').fold(Grade::NoClaim, |_, s| k.input(s).unwrap().grade())
    };
    for s in [
        "Sqrt[7]", "Range[x]", "Fold[f,0,x]", "Nest[f,x,n]", "1/x==0", "Assuming[x>=0,x>0]", "Assuming[x>=0,Sqrt[7]]", "a=1;Range[x]", "Module[{t=1},Range[x]]",
        "y=Range[x]", "Block[{t},Length[x]]", "With[{t=n},Range[t]]", "If[u>3,2,1]", "EvenQ[If[u>3,2,1]]", "f[u]", "Map[f,x]", "x[[1]]", "Integrate[Sin[x],x]", "Throw[5]",
    ] {
        assert_eq!(g(s), Grade::NoClaim, "{s}");
    }
    for s in ["Sqrt[x^2]", "Sqrt[9]", "x+1+x", "(x^2)^3", "Range[3]", "Assuming[x>1,x>0]", "Length[{x}]", "f[t_]:=2*t\nf[u]"] {
        assert_eq!(g(s), Grade::Exact, "{s}");
    }
}
/// Ways in which a condition can leave a call other than as its ordinary result.
#[test]
fn conditions_survive_every_exit() {
    let c = "1 | valid when x != 0";
    all(&[
        ("Catch[Throw[x/x]]", c),
        ("Catch[g[Throw[x/x]]]", c),
        ("f[y_]:=Return[y/y]\nf[x]", c),
        ("Return[x/x]", c),
        // The pattern looked at the argument, and what was thrown followed from the match.
        ("f[1]=2\nCatch[Throw[f[x/x]]]", "2 | valid when x != 0"),
        // The branches of an undecided `If` are not evaluated, but values were put into them.
        ("f[t_]:=If[c,t,0]\nf[x/x]", "If[c,1,0] | valid when x != 0"),
        // A definition with a condition of its own does not replace the condition of its argument.
        ("f[t_]=t^2/t\nf[x/x]", c),
        ("Block[{y=x/x},y]", c),
        ("Log[x]/Log[x]", "1 | valid when x != 0, Log[x] != 0"),
        ("x^a/x", "x^(a-1) | valid when x != 0"),
        ("x^a*x^b", "x^(a+b) | valid when x != 0 || a > 0, x != 0 || b > 0"),
        ("x^a*x^b/.{a->2,b->-1,x->0}", "Indeterminate | note The value depended on a condition that does not hold here: 0 != 0 || -1 > 0"),
        ("x^a*x^b/.{a->2,b->3,x->0}", "0"),
        ("E^a*E^b*2^a*2^b", "2^(a+b)*E^(a+b)"),
        ("Log[y]^a*Log[y]", "Log[y]^(a+1) | valid when Log[y] != 0 || a > 0"),
    ]);
}
#[test]
fn abandoned_rounds_leave_nothing_behind() {
    all(&[
        ("{2,Do[f[1,If[True,Continue[]]],{3}]}", "{2,Null}"),
        ("Table[g[1,If[i==2,Continue[],i]],{i,3}]", "{g[1,1],Null,g[1,3]}"),
        ("{1,Do[g[1,2,Break[]],{3}]}", "{1,Null}"),
    ]);
}
#[test]
fn the_number_of_steps_is_known_or_the_range_is_refused() {
    all(&[
        ("Table[i,{i,-3,3,2}]", "{-3,-1,1,3}"),
        ("Table[i,{i,3,1}]", "{}"),
        ("Table[i,{i,1/2,3}]", "{1/2,3/2,5/2}"),
        ("Table[i,{i,n,n+2}]", "{n,n+1,n+2}"),
        ("Table[i,{i,0,1,0.25}]", "{0.,0.25,0.5,0.75,1.}"),
        ("Table[i,{i,0,0.3,0.1}][[4]]>0.3-0.001", "True"),
        ("Table[i,{i,5,1,-2}]", "{5,3,1}"),
        ("Table[i,{i,n,3}]", "The number of steps in the range {i, n, 3} is not known"),
        ("Sum[i,{i,n}]", "The number of steps in the range {i, n} is not known"),
        ("Do[1,{i,1,5,0}]", "The range {i, 1, 5, 0} never moves on, because its step is 0"),
    ]);
}
#[test]
fn variables_live_as_long_as_they_are_used() {
    all(&[
        ("Module[{f},Module[{b=5},f[z_]:=z+b];f[1]]", "6"),
        ("Module[{a},Module[{b=5},a:=b];a]", "5"),
        ("g[]:=Module[{b=7},h=Function[{},b]]\ng[]\nh[]", "7"),
        ("x=5\nBlock[{x=x+1},x]", "6"),
        ("x=5\nBlock[{x=1,x=2},x]\nx", "5"),
    ]);
}
#[test]
fn infinities_do_not_cancel() {
    all(&[
        ("Infinity/Infinity", "Indeterminate"),
        ("Infinity^0", "Indeterminate"),
        ("ComplexInfinity-ComplexInfinity", "Indeterminate"),
        ("Indeterminate-Indeterminate", "Indeterminate"),
        ("Infinity+Infinity+x", "x+Infinity"),
        ("Infinity-2 Infinity", "Indeterminate"),
    ]);
}
#[test]
fn a_condition_may_choose_among_matches() {
    all(&[("f[a___,x_,b___]:={x}/;x>2\nf[1,2,3]", "{3}"), ("f[a___,x_,b___]:={x}/;x>2\nf[1,2]", "f[1,2]"), ("f[a___,x_,b___]:=1/;x>1\nf[a___,x_,b___]:=2/;x>1\nf[2]", "2")]);
}
#[test]
fn what_cannot_be_done_is_refused() {
    for (s, kind) in [
        ("3=5", Kind::Input), ("f[x_]:=(x=5);f[3]", Kind::Input), ("{a,b}={1,2,3}", Kind::Input), ("{a,b}=5", Kind::Input), ("{1,2}+{1,2,3}", Kind::Input), ("Integrate[2,3]", Kind::Input),
        ("s+=1", Kind::Input), ("s++", Kind::Input), ("f[1]++", Kind::Input), ("Pi++", Kind::Input), ("Clear[Sin]", Kind::Input), ("Clear[f[x]]", Kind::Input),
        ("SetAttributes[Plus,HoldAll]", Kind::Input), ("SetAttributes[f,Green]", Kind::Input), ("SetAttributes[f,Stub]", Kind::Unsupported),
        ("Protect[f];f[x_]:=1", Kind::Input), ("Protect[f];f=1", Kind::Input), ("Protect[f];Clear[f]", Kind::Input), ("SetAttributes[f,Locked];SetAttributes[f,Flat]", Kind::Input),
        ("x/:f[g[y]]=1", Kind::Input), ("f[1,2]^=3", Kind::Input), ("x^=3", Kind::Input), ("g/:If[g[1],2,3]=1", Kind::Unsupported),
        ("Function[x,Hold[x],Flat][1+1]", Kind::Unsupported), ("Which[a>1]", Kind::Input), ("Switch[1,2]", Kind::Input), ("Switch[1,2,3,4]", Kind::Input),
        ("1/.{x->1,2}", Kind::Input), ("Cases[{1},_,x]", Kind::Input), ("Throw[1,a]", Kind::Input), ("Catch[Throw[1],a]", Kind::Input),
        ("Return[1,Module]", Kind::Input), ("Options[f]=3", Kind::Input), ("f[OptionsPattern[]]:=OptionValue[a];f[]", Kind::Input), ("With[{2},3]", Kind::Input), ("Module[x,3]", Kind::Input),
    ] {
        assert_eq!(session().input(s).unwrap().value().unwrap_err().kind, kind, "{s}");
    }
}
/// Values may be nested as deeply as memory allows, and shared parts are looked at once.
#[test]
fn depth_and_sharing_are_no_danger() {
    let small = || Limits { units: Some(100_000_000), bytes: Some(1 << 30), ..Default::default() };
    let deep = "t=Nest[g[#,1]&,x,50000];s=Nest[g[#,1]&,y,50000];";
    let wide = "t=Nest[g[#,#]&,x,100];s=Nest[g[#,#]&,x,100];";
    for (start, s, want) in [
        (deep, "Length[t/.x->1]", "2"), (deep, "Length[t+s]", "2"), (deep, "t-t", "0"), (deep, "t==t", "True"), (deep, "f[t]=1;f[t]", "1"), (deep, "Length[Simplify[t+1]]", "2"),
        (wide, "Length[t/.x->1]", "2"), (wide, "t-s", "0"), (wide, "Length[Simplify[t+1]]", "2"), ("t=Nest[1/(1+Sin[#])&,x,20000];", "Length[t]", "2"),
    ] {
        let mut k = session();
        let r = k.answer(&quod_expr::parse(&format!("{start}{s}")).unwrap(), small());
        assert_eq!(r.value().map(|v| v.to_string()).map_err(|e| e.text.clone()), Ok(want.to_string()), "{start}{s}");
    }
    // Definitions are translated by functions that call themselves: refused, not a crash.
    let r = session().answer(&quod_expr::parse("t=Nest[g,y,50000];f[y_]=t;f[1]").unwrap(), small());
    assert_eq!(r.value().unwrap_err().kind, Kind::Budget);
    // Searches and large powers stop when the budget ends.
    for s in ["f[{a___,b___,c___,d___,e___,q_,q_}]:=1;f[Range[300]]", "Integrate[(x+y+z+1)^2000,x]"] {
        let r = session().answer(&quod_expr::parse(s).unwrap(), small());
        assert_eq!(r.value().unwrap_err().kind, Kind::Budget, "{s}");
    }
    // Nobody can read a formula with a billion terms, so this one is not multiplied out to see whether it gets shorter.
    let r = session().answer(&quod_expr::parse("Simplify[(x+y+z+1)^2000/(x+1)]").unwrap(), small());
    assert_eq!(r.value().unwrap().to_string(), "(x + y + z + 1)^2000/(x + 1)");
}
/// What was assumed because nobody could tell is said.
#[test]
fn undecided_conditions_are_said() {
    all(&[
        ("f[x_]:=1/;x>3\nf[x_]:=2\nf[a]", "2 | taking !a > 3"),
        ("f[x_]:=1/;x>3\nf[x_]:=2\nr=f[a]\na=1\nr", "2"),
        ("f[x_]:=1/;x>3\nf[x_]:=2\nr=f[a]\na=5\nr", "Indeterminate | note The value depended on a condition that does not hold here: !a > 3"),
        ("f[x_]:=1/;x>3\nf[a]", "f[a]"),
        ("i=0\nWhile[i<n,i=i+1]\ni", "0 | taking 0 >= n"),
        ("a>0&&(b=1;True)\nb", "1 | taking a > 0"),
        ("(If[u>3,Return[7]];5)", "5 | taking !u > 3"),
        ("If[u>3,b=1,c=2]\n{b,c}", "{b,c} | taking !u > 3, u > 3"),
        ("Do[If[u>i,Throw[i]],{i,2}]", "Null | taking !u > 1, !u > 2"),
        ("Function[t,0][If[u>3,Throw[1]]]", "0 | taking !u > 3"),
        ("f[n_]:=(b=n)/;n>3\nf[k];b", "b | taking !k > 3"),
        // A call that is left open is silent. Whoever looks at it is told.
        ("f[x_]:=2/;x>3\n{f[u],f[u]^2-1,g[f[u]]}", "{f[u],f[u]^2-1,g[f[u]]}"),
        ("f[x_]:=2/;x>3\nEvenQ[f[u]]", "False | taking !u > 3"),
        ("f[x_]:=2/;x>3\nf[u]===2", "False | taking !u > 3"),
        ("f[x_]:=2/;x>3\n{Length[f[u]],f[u][[1]]}", "{1,u} | taking !u > 3"),
        ("f[x_]:=2/;x>3\nLength[{f[u]}]", "1"),
        ("f[x_]:=2/;x>3\n{f[u],EvenQ[f[u]]}", "{f[u],False} | taking !u > 3"),
        ("f[x_]:=2/;x>3\ng[x_Integer]:=1\ng[x_]:=h[x]\ng[f[u]]", "h[f[u]] | taking !u > 3"),
        ("f[x_]:=2/;x>3\nDo[r=EvenQ[f[u]],{2}]\nr", "False | taking u <= 3"),
        ("f[x_]:=2/;x>3\nf[u]/.f[u]->7", "7 | taking u <= 3"),
        ("f[x_]:=2/;x>3\nf[u]/.u->5", "2"),
        ("f[x_]:=2/;x>3\ng[y_]=f[y]\n{g[u],EvenQ[g[u]]}", "{f[u],False} | taking !u > 3"),
        ("{If[u>3,2,1]}==={2}", "False | taking !u > 3, u > 3"),
        // A number in a pattern against a name without a value.
        ("f[0]=1\nf[x_]:=2 x\nf[u]", "2*u | taking u != 0"),
        ("f[0]=1\nf[x_]:=2 x\n{f[1],f[Pi]}", "{2,2*Pi}"),
        ("f[0]=1\nf[u]", "f[u]"),
        ("f[0]=1\nf[x_]:=2 x\nAssuming[u>0,f[u]]", "2*u | valid when u > 0"),
        ("f[0,1]=1\nf[x_,y_]:=2\nf[u,v]", "2 | taking u != 0 || v != 1"),
        ("f[0,x_]:=1\nf[x_,y_]:=2\nf[1,u]", "2"),
        ("f[{a___,0,b___}]:=1\nf[x_]:=2\nf[{u,v}]", "2 | taking u != 0, v != 0"),
        ("f[Except[0]]:=1\nf[x_]:=2\nf[u]", "1 | taking u != 0"),
        ("f[0]:=(s=1)\nf[x_]:=2\nf[u];s", "s | taking u != 0"),
        ("g[5]=1\ng[x_]:=2\nh[x_]:=5/;x>3\nh[x_]:=7\ng[h[u]]", "2 | taking !u > 3"),
        // The kind of a name is its kind, as in every pattern.
        ("d[x_,x_]:=1\nd[_,_]:=2\nd[u,v]", "2"),
        // Nothing is said where nothing depends on it.
        ("f[x_]:=If[x>3,1,2]\nf[a];5", "5"),
        ("If[u>3,b=1];5", "5"),
    ]);
}
/// An `If` that was not decided and has a jump in it goes on as if there were none. Decided later, outside of what the
/// jump would have ended, it would jump somewhere else.
#[test]
fn an_undecided_jump_does_not_outlive_its_place() {
    let gone = "Indeterminate | note The value depended on a condition that does not hold here: !u > 0";
    all(&[
        ("r=1+Catch[If[u>0,Throw[1],7]]\nu=1\nr", gone),
        ("r=1+Catch[If[u>0,Throw[1],7]]\nu=-1\nr", "8"),
        ("g[x_]:=(If[u>0,Return[1],7])\nr=h[g[2]]\nu=1\nr", gone),
        ("r=Table[If[u>0,Continue[],i],{i,1}]\nu=1\nr", gone),
        ("j[]:=Throw[1]\nr=1+Catch[If[u>0,j[],7]]\nu=1\nr", gone),
        ("f[x_]:=Throw[1]/;x>0\nr=1+Catch[f[u]]\nu=1\nr", gone),
        ("(If[u<=0,0,Throw[2]]==1);5", "5 | taking u <= 0"),
        ("If[If[u<=0,0,Throw[2]]==1,8,9];5", "5 | taking u <= 0"),
        // A definition that might have been made, and would jump where it is used.
        ("If[u==2,0,f[x_]:=Throw[3]]\nCatch[f[1];Throw[2]]", "2 | taking u == 2"),
        ("If[u==2,0,b:=Throw[3]]\nCatch[b;7]", "7 | taking u == 2"),
        ("If[u==2,0,b:=Throw[3]]\nb=4\nCatch[b;7]", "7"),
        // These end inside.
        ("j[]:=(Return[1];2)\nr=1+If[u>0,j[],7]\nu=1\nr", "2"),
        ("r=1+If[u>0,Catch[Throw[1]],7]\nu=1\nr", "2"),
    ]);
}
/// What an undecided `If` leaves behind means the same when the loop or the `Block` around it is over.
#[test]
fn an_undecided_branch_keeps_its_surroundings() {
    all(&[
        ("Table[If[u>1,j,u],{j,2}]", "{If[u>1,1,u],If[u>1,2,u]}"),
        ("r=Sum[If[u>1,j,u],{j,2}]\nu=5\nr", "3"),
        ("r=Block[{a=7},If[u>0,a,0]]\nu=5\nr", "7"),
        ("g[]:=a+1\nr=Block[{a=7},If[u>0,g[],0]]\na=1\nu=5\nr", "8"),
        ("r=Block[{a=7},If[u>0,Function[{a},a+1][a],0]]\nu=5\nr", "8"),
        ("Block[{c},If[u>0,c+1,c===3]]", "If[u>0,c+1,Block[{c},c===3]]"),
        ("r=Block[{c},If[u>0,c+1,c===3]]\nc=3\nu=5\nr", "4"),
        ("r=Block[{c},If[u>0,c+1,c===3]]\nc=3\nu=-5\nr", "False"),
        ("r=Table[If[u>1,Table[j,{j,j}],0],{j,2}]\nu=5\nr", "{{1},{1,2}}"),
        ("r=Block[{a=x/x},If[u>0,a,0]]\nx=0\nu=5\nr", "Indeterminate | note The value depended on a condition that does not hold here: x != 0"),
        ("r=Block[{g},g[t_]:=t+1;If[u>0,g[3],0]]\nu=5\nr", "Indeterminate | note The value depended on a condition that does not hold here: !u > 0"),
    ]);
}
/// Also where the definition has no variables.
#[test]
fn return_ends_one_definition() {
    all(&[
        ("j[]:=(Return[1];2)\n1+j[]", "2"), ("j[0]:=(Return[1];2)\n1+j[0]", "2"), ("j[x_]:=(Return[1];2)\n1+j[0]", "2"), ("j:=(Return[1];2)\n1+j", "2"),
        ("1+Function[Return[1];2][]", "2"), ("j[0]:=Return[k[]]\nk[]:=(Return[1];2)\n1+j[0]", "2"),
    ]);
}
/// `Return` leaves the definition also from inside a scope or an argument of a scope.
#[test]
fn return_passes_through_scopes() {
    all(&[
        ("f[x_]:=Module[{y=Return[7]},y+1]\n1+f[1]", "8"), ("f[x_]:=(Module[{y=1},Return[y]];5)\n1+f[1]", "2"),
        ("f[x_]:=(With[{y=1},Return[y]];5)\n1+f[1]", "2"), ("f[x_]:=(Block[{c=3},Return[c]];5)\nf[1]", "3"),
    ]);
}
/// What is taken for granted when a name has no value yet, and what becomes of it when the name gets one.
#[test]
fn choices_that_could_not_be_made() {
    let gone = |c: &str| format!("Indeterminate | note The value depended on a condition that does not hold here: {c}");
    all(&[
        ("w=Which[c<1,2,True,3]\nc=0\nw", "2"), ("w=Which[c<1,2,True,3]\nc=1\nw", "3"), ("Switch[c,1,a,_,b]", "b | taking c != 1"),
        ("w=Switch[c,1,a,_,b]\nc=1\nw", &gone("c != 1")), ("w=Switch[c,1,a,_,b]\nc=2\nw", "b"),
        // An assignment that waits for `k` does not depend on what the test looked at on the way.
        ("a=1\nIf[k<=If[1<c,2,7],a=3]\nc=2\na", "1 | taking k > 2"),
        // The variable of a `Block` has its old value again afterwards, whichever branch it was.
        ("b=2\nIf[c<1,Block[{b=3},b]]\nc=0\nb", "2"), ("b=2\nIf[c<1,b=3]\nc=0\nb", &gone("!c < 1")),
        ("r={##}&[If[c<1,1,3],5]\nc=0\nr", "{1,5}"),
        // A call that could not be evaluated is no data.
        ("Length[Cases[x,_]]", "Length[Cases[x,_]]"), ("Count[Position[x,1],_]", "Count[Position[x,1],_]"),
    ]);
}
#[test]
fn sequences_stay_together_in_assignments_and_rules() {
    all(&[
        ("{1,2}//.{p__}:>Sequence[p]", "Sequence[1,2]"), ("{1,2}/.{p___}:>{p,0}", "{1,2,0}"), ("{1,2}/.{p___}:>(a=p)\n{a}", "{1,2}"), ("{1,2}/.{p___}:>Hold[p]", "Hold[1,2]"),
    ]);
}
/// One line for each definition and each rule that was used.
#[test]
fn definitions_and_replacements_are_explained() {
    let mut k = session();
    let _ = k.input("f[x_]:=x^2").unwrap();
    k.explain(true);
    let mut rules = |q: &str| k.input(q).unwrap().steps().iter().map(|s| s.rule).collect::<Vec<_>>();
    assert_eq!(rules("f[3]"), ["definition"]);
    assert_eq!(rules("g[a]/.g[t_]:>t"), ["replacement"]);
    assert_eq!(rules("{a,b,a}/.{a->1,b->2}"), ["replacement"]);
    assert!(rules("c/.a->1").is_empty());
    assert!(rules("1+1").is_empty());
}
/// What was written comes before the many values that were remembered.
#[test]
fn a_function_that_remembers_is_shown_in_short() {
    let mut k = session();
    let _ = k.input("fib[n_]:=fib[n]=If[n<2,n,fib[n-1]+fib[n-2]];fib[30]").unwrap();
    for q in ["Definition[fib]", "Information[fib]"] {
        let t = k.input(q).unwrap().value().unwrap().to_string();
        assert!(t.contains("fib[n_] := ") && t.contains("and 28 more values") && t.len() < 300, "{t}");
    }
}
/// What did not happen because of a condition depends on it too.
#[test]
fn what_did_not_happen_is_a_consequence() {
    let c = " | valid when x != 0";
    let t: Vec<(String, String)> = [
        ("If[x/x==2,a=1]\na", "a"), ("If[x/x==2,g[t_]:=1]\ng[5]", "g[5]"), ("g[]:=(a=1)\na=0\nIf[x/x==2,g[]]\na", "0"), ("Catch[If[x/x==1,Throw[3]];a=1]\na", "a"),
        ("a=0\nCatch[{Throw[x/x],a=1}]\na", "0"), ("a=x/x*a\na", "a"), ("Range[x/x-1]", "{}"), ("Map[f,Range[x/x-1]]", "{}"), ("Table[1,{i,x/x}]", "{1}"),
        ("Do[If[x/x==1,Break[]];a=1,{3}]\na", "a"), ("Module[{t},t=x/x;t]", "1"), ("Module[{n=0},Do[n=n+1,{x/x}];n]", "1"), ("ConditionalExpression[5,x/x==1]", "5"),
    ].map(|(q, a)| (q.to_string(), format!("{a}{c}"))).into();
    all(&t.iter().map(|(q, a)| (q.as_str(), a.as_str())).collect::<Vec<_>>());
}
#[test]
fn the_more_specific_rule_is_first() {
    all(&[
        ("f[x_,y_]:=1\nf[x_Integer,y_]:=2\nf[x_,y_Integer]:=3\n{f[1,1],f[1,a],f[a,1],f[a,a]}", "{2,2,3,1}"),
        ("f[x_List]:=1\nf[{x_,y_}]:=2\nf[{x_,x_}]:=3\nf[{1,x_}]:=4\n{f[{a,b}],f[{a,a}],f[{1,a}],f[{}]}", "{2,3,4,1} | taking a != 1"),
        ("f[___]:=0\nf[x__]:=1\nf[x_]:=2\n{f[],f[1],f[1,2]}", "{0,2,1}"),
        ("f[x_]:=0\nf[x_?EvenQ]:=1\n{f[2],f[3]}", "{1,0}"),
        ("f[x_/;x>5]:=1\nf[x_/;x>3]:=2\n{f[7],f[4]}", "{1,2}"),
        ("f[g[x_]]:=1\nf[x_]:=2\nf[g[1]]", "1"),
    ]);
}
#[test]
fn loops_take_variables_of_scopes() {
    all(&[
        ("Module[{i},Table[i^2,{i,3}]]", "{1,4,9}"),
        ("Module[{i=7},Sum[i,{i,4}]+i]", "17"),
        ("Module[{a=1},Block[{a=2},a]+a]", "3"),
        ("Table[1,{Sin,3}]", "The variable of an iterator must be a name that is not built in"),
    ]);
}
#[test]
fn numbers_at_the_limits() {
    all(&[
        ("10^400==1.", "False"), ("10.^400", "1.00000000000000*^400"),
        // On this side of them as on the other: a sum of e^(-n^2 t) goes on where a term is tiny
        ("10.^-400", "1.00000000000000*^-400"), ("1.+Exp[-1659.]", "1."), ("Exp[-1659.]==0", "False"), ("{0. 10.^-400,1.*^-200 1.*^-200 1.*^300}", "{0.,1.000000000000*^-100}"),
        ("0.^0", "Indeterminate"), ("0*Infinity", "Indeterminate"), ("f[Infinity]-f[Infinity]", "f[Infinity]-f[Infinity]"), ("-2*Infinity", "-Infinity"), ("Infinity==Infinity", "True"),
    ]);
}
/// A loop that depends on conditions, and one that ends in a tail call under them, take no more room than others.
#[test]
fn conditions_take_no_room() {
    let mut k = session();
    k.depth = 1000;
    assert_eq!(run(&mut k, "f[n_,s_]:=If[n==0,s,f[n-1,s]]\nf[5000,x/x]"), "1 | valid when  x != 0");
}
/// `y - y` is 0 for numbers. Nobody is told so for every name, but a name that turns out to be a list is spoken about.
#[test]
fn names_taken_for_numbers() {
    let mut k = session();
    let mut ask = |s: &str| {
        let r = k.input(s).unwrap();
        (r.show().lines().next().unwrap_or("").to_string(), r.notes().iter().any(|n| n.contains("was taken for a number")))
    };
    for (s, want, told) in [
        ("a=y-y", "0", false), ("b=y-y+3 y+z-z", "3*y", false), ("c=t/t", "1", false), ("d=g[1]-g[1]", "0", false),
        ("z=5", "5", false), ("b", "3*y", false), ("y={1,2}", "{1, 2}", false),
        ("a", "Indeterminate", true), ("b", "{3, 6}", false),
        ("y=7", "7", false), ("a", "0", false),
        ("t=0", "0", false), ("c", "Indeterminate", false), ("t=w+1", "w + 1", false), ("c", "1", false),
        ("w=\"text\"", "\"text\"", false), ("c", "Indeterminate", true),
        ("g[1]={5}", "{5}", false), ("d", "Indeterminate", true),
    ] {
        assert_eq!(ask(s), (want.to_string(), told), "{s}");
    }
}
