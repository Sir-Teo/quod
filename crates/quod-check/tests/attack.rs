//! Hand-written attacks: false claims in every rule, next to true ones close by. The comment
//! on each group says why a careless rule would accept them.
use quod_check as check;
use quod_check::Kind;
use quod_expr::{parse, Expr};
use quod_num::{Int, Rat};
use std::cmp::Ordering;

fn p(s: &str) -> Expr {
    parse(s).unwrap_or_else(|e| panic!("{s}: {}", e.msg))
}
fn eq(a: &str, b: &str) -> bool {
    check::equal(&p(a), &p(b)).is_some()
}
fn refuse(cases: &[(&str, &str)]) {
    let bad: Vec<String> = cases.iter().filter(|(a, b)| eq(a, b) || eq(b, a)).map(|(a, b)| format!("{a} = {b}")).collect();
    assert!(bad.is_empty(), "accepted\n{}", bad.join("\n"));
}
fn accept(cases: &[(&str, &str)]) {
    let bad: Vec<String> = cases.iter().filter(|(a, b)| !eq(a, b) || !eq(b, a)).map(|(a, b)| format!("{a} = {b}")).collect();
    assert!(bad.is_empty(), "refused\n{}", bad.join("\n"));
}
fn mat(s: &str) -> Vec<Vec<Expr>> {
    p(s).args().iter().map(|r| r.args().to_vec()).collect()
}

#[test]
fn absolute_values() {
    // |u|^2 = u^2 needs a real u, and roots, logarithms and inverse sines of real numbers
    // need not be real
    refuse(&[
        ("Abs[Sqrt[-1-x^2]]^2", "-1-x^2"),
        ("Abs[Sqrt[x-2]]^2", "x-2"),
        ("Abs[(-1-x^2)^(1/4)]^4", "-1-x^2"),
        ("Abs[E^Sqrt[-1-x^2]]^2", "E^(2 Sqrt[-1-x^2])"),
        ("Abs[Log[x]]^2", "Log[x]^2"),
        ("Abs[Log[-2]]^2", "Log[-2]^2"),
        ("Abs[ArcSin[x]]^2", "ArcSin[x]^2"),
        ("Abs[ArcSin[2]]^2", "ArcSin[2]^2"),
        ("Abs[ArcTanh[x]]^2", "ArcTanh[x]^2"),
        ("Abs[ArcCosh[x]]^2", "ArcCosh[x]^2"),
        ("Abs[x^y]^2", "x^(2y)"),
        ("Abs[(-2)^x]^2", "(-2)^(2x)"),
        ("Abs[f[x]]^2", "f[x]^2"),
        ("Abs[C[1]]^2", "C[1]^2"),
        ("Abs[I x]^2", "-x^2"),
        ("Abs[1+I]^2", "2I"),
        ("Abs[x]", "x"),
        ("Abs[x+y]", "Abs[x]+Abs[y]"),
        ("Abs[Sin[Sqrt[x]]]^2", "Sin[Sqrt[x]]^2"),
        ("Abs[E^(I x)]", "E^(I x)"),
        ("Abs[x^2-1]", "x^2-1"),
        ("Conjugate[f[x]]", "f[x]"),
        ("Conjugate[Sqrt[x]]", "Sqrt[x]"),
        ("Re[Sqrt[x]]", "Sqrt[x]"),
        ("Im[Log[x]]", "0"),
        ("Sign[x]", "1"),
        // 0^y = 0 for y > 0, although e^(y Log[u]) is never zero
        ("Sign[(x^2)^y]", "1"),
        ("Sign[Abs[x]^Abs[y]]", "1"),
        ("Sign[(x^2)^Tan[-2]]", "1"),
        ("Sign[(x^2)^(-y)/(1+(x^2)^(-y))]", "1"),
        ("Sign[Binomial[E,x]^2]", "1"),
        ("Sign[x]", "Abs[x]/x + 1"),
    ]);
    accept(&[
        ("Abs[x]^2", "x^2"),
        ("Abs[x-3]^2", "(x-3)^2"),
        ("Abs[-x]", "Abs[x]"),
        ("Abs[3-x]", "Abs[x-3]"),
        ("Abs[x^2+1]", "x^2+1"),
        ("Abs[x^2+x+1]", "x^2+x+1"),
        ("Abs[E^x]", "E^x"),
        ("Abs[2+Sin[x]]", "2+Sin[x]"),
        ("Abs[E^(I x)]", "1"),
        ("Abs[x+I y]^2", "x^2+y^2"),
        ("Abs[3+4I]", "5"),
        ("Abs[1/(x+I)]^2", "1/(x^2+1)"),
        ("Abs[Sqrt[x^2+1]]^2", "x^2+1"),
        ("Abs[Log[x^2+1]]^2", "Log[x^2+1]^2"),
        ("Abs[ArcTan[x]]^2", "ArcTan[x]^2"),
        ("Abs[ArcSin[Sin[x]]]^2", "ArcSin[Sin[x]]^2"),
        ("Abs[Sqrt[x-2]^2]", "Abs[x-2]"),
        ("Abs[Sqrt[2]-1]", "Sqrt[2]-1"),
        ("Abs[1-Sqrt[2]]", "Sqrt[2]-1"),
        ("Conjugate[x+I y]", "x-I y"),
        ("Re[(1+I x)^2]", "1-x^2"),
        ("Sign[x^2+1]", "1"),
        ("Sign[(x^2+1)^y]", "1"),
    ]);
}
#[test]
fn roots_and_powers() {
    refuse(&[
        ("Sqrt[x^2]", "x"),
        ("Sqrt[x]Sqrt[y]", "Sqrt[x y]"),
        ("Sqrt[1/x]", "1/Sqrt[x]"),
        ("Sqrt[-x]", "I Sqrt[x]"),
        ("Sqrt[-1]Sqrt[-1]", "1"),
        ("(x^3)^(1/3)", "x"),
        ("(x^2)^(1/4)", "Sqrt[x]"),
        ("(x^y)^2", "x^(y^2)"),
        ("(x^2)^y", "x^(2y)"),
        ("(-8)^(1/3)", "-2"),
        ("((-8)^2)^(1/6)", "(-8)^(1/3)"),
        ("(x y)^n", "x^n y^n"),
        ("(-1)^(2n)", "1"),
        ("(-1)^n", "Cos[n Pi]"),
        ("x^0.5", "Sqrt[x]"),
        ("Sqrt[Sin[x]^2]", "Sin[x]"),
        ("Sqrt[1-Sin[x]^2]", "Cos[x]"),
        // Exponents that would wrap around in 32 bits
        ("x (((x^256)^256)^256)^256", "x"),
        // The keys differ by the factor Sqrt[1/x]^2 = 1/x, which reduction turns into a
        // denominator
        ("E^(y Sqrt[1/x])", "E^(y/Sqrt[1/x])"),
        ("Sin[y Sqrt[1/x]]", "Sin[y/Sqrt[1/x]]"),
        ("Cos[y (1/x)^(1/3)]", "Cos[y (1/x)^(-2/3)]"),
        ("Cbrt[x]^2", "x^(2/3)"),
    ]);
    accept(&[
        ("Sqrt[x]^2", "x"),
        ("Sqrt[x-2]^2", "x-2"),
        ("Sqrt[4x]", "2Sqrt[x]"),
        ("Sqrt[x/9]", "Sqrt[x]/3"),
        ("Sqrt[E^(2x)]", "E^x"),
        ("Sqrt[E^(2x) y]", "E^x Sqrt[y]"),
        ("Sqrt[Sqrt[2]]", "2^(1/4)"),
        ("Sqrt[Pi x]", "Sqrt[Pi]Sqrt[x]"),
        ("Sqrt[-4]", "2I"),
        ("(-8)^(1/3)", "1+I Sqrt[3]"),
        ("Sqrt[x]/x", "1/Sqrt[x]"),
        ("x^y x^(-y)", "1"),
        ("(2^x)^2", "4^x"),
        ("E^(y/Sqrt[x])", "E^(y Sqrt[x]/x)"),
        ("1/(Sqrt[2]+Sqrt[3])", "Sqrt[3]-Sqrt[2]"),
        ("Cbrt[8]", "2"),
        ("Cbrt[-8]", "-2"),
        ("2^300", "(2^100)^3"),
    ]);
}
#[test]
fn logarithms_and_exponentials() {
    refuse(&[
        ("Log[x^2]", "2 Log[x]"),
        ("Log[x y]", "Log[x]+Log[y]"),
        ("Log[1/x]", "-Log[x]"),
        ("Log[-x]", "Log[x]+I Pi"),
        ("Log[E^(I x)]", "I x"),
        ("Log[E^(5 I)]", "5 I"),
        ("Log[E^Sqrt[x]]", "Sqrt[x]"),
        ("Log[E^f[x]]", "f[x]"),
        // E^x makes the kernel e^(x/2), whose logarithm is x/2 and not x
        ("Log[E^(x/2)]+E^x", "x+E^x"),
        ("Log[E^(x/2) y]+E^x", "x+Log[y]+E^x"),
        ("Log[(-2)(-3)]", "Log[-2]+Log[-3]"),
        ("Log[Sqrt[x]]", "Log[x]/2 + 1"),
        ("Log[x,y]", "Log[y,x]"),
        ("E^(2 Pi I x)", "1"),
        ("(E^x)^y", "E^(x+y)"),
        ("E^(I Pi/3)", "-1/2+I Sqrt[3]/2"),
        ("Log[2]+Log[3]", "Log[5]"),
    ]);
    accept(&[
        ("E^(Log[x]/2)", "Sqrt[x]"),
        ("Log[E^x]", "x"),
        ("Log[2^x]", "x Log[2]"),
        ("Log[E^(x/2) y]+E^x", "x/2+Log[y]+E^x"),
        ("Log[E^3 x]", "3+Log[x]"),
        ("Log[2 x]", "Log[2]+Log[x]"),
        ("Log[-3]", "Log[3]+I Pi"),
        ("Log[Sqrt[2]]", "Log[2]/2"),
        ("Log[2,8]", "3"),
        ("E^(I Pi/3)", "1/2+I Sqrt[3]/2"),
        ("x^y", "E^(y Log[x])"),
        ("E^(x+I y)", "E^x(Cos[y]+I Sin[y])"),
    ]);
}
#[test]
fn trigonometry() {
    refuse(&[
        ("ArcSin[Sin[x]]", "x"),
        ("ArcSin[Sin[3]]", "3"),
        ("ArcTan[Tan[x]]", "x"),
        ("ArcTan[x]+ArcTan[1/x]", "Pi/2"),
        ("ArcCos[-x]", "ArcCos[x]"),
        // Odd except at 0, where ArcCot[0] = Pi/2
        ("ArcCot[-x]", "-ArcCot[x]"),
        ("Sin[x]", "Sin[x+Pi]"),
        ("Sin[n Pi]", "0"),
        ("Cos[x/2]", "Sqrt[(1+Cos[x])/2]"),
        ("Tan[x/2]", "Sin[x]/(1+Cos[x]) + 1"),
        ("Sin[Pi/4]", "Sqrt[3]/2"),
        ("Cos[Pi/7]", "9/10"),
        ("Cosh[x]", "Cos[x]"),
        ("ArcTan[1/2]+ArcTan[1/3]", "Pi/3"),
    ]);
    accept(&[
        ("Sin[x+2Pi]", "Sin[x]"),
        ("Cos[Pi/2-x]", "Sin[x]"),
        ("Tan[x/2]", "Sin[x]/(1+Cos[x])"),
        ("ArcSin[x]+ArcCos[x]", "Pi/2"),
        ("ArcSin[-x]", "-ArcSin[x]"),
        ("Cosh[I x]", "Cos[x]"),
        ("Sin[I x]", "I Sinh[x]"),
        ("Coth[x]", "1/Tanh[x]"),
        ("Sech[x]^2", "1-Tanh[x]^2"),
        ("Sin[45 Degree]", "Sqrt[2]/2"),
        ("Erfc[x]", "1-Erf[x]"),
    ]);
}
#[test]
fn factorials_and_poles() {
    refuse(&[
        ("(n+1)!", "n!"),
        ("(-1)!", "1"),
        ("(-3)!/(-3)!", "1"),
        ("Gamma[0]", "Gamma[0]"),
        ("Gamma[n]", "n!"),
        ("(2n)!", "2^n n!"),
        ("Binomial[n,k]", "Binomial[n,k+1]"),
        ("Binomial[-1,-1]", "0"),
        ("Binomial[n,-1]", "1"),
        ("Gamma[1/2]", "Pi"),
    ]);
    accept(&[
        ("Gamma[n+1]", "n!"),
        ("(n+2)!/n!", "(n+1)(n+2)"),
        ("(n+1/2)!", "(n+1/2)(n-1/2)!"),
        ("Gamma[1/2]", "Sqrt[Pi]"),
        ("Gamma[5/2]", "3Sqrt[Pi]/4"),
        ("Binomial[n,2]", "n(n-1)/2"),
        ("Binomial[-2,3]", "-4"),
        ("Binomial[n,k]", "Binomial[n,n-k]"),
    ]);
    // Pascal's rule fails at n = 0, k = 0 when Binomial[-1,-1] is taken as 1
    let q = check::equal(&p("Binomial[n,k]"), &p("Binomial[n-1,k]+Binomial[n-1,k-1]")).unwrap();
    assert!(q.conditions().contains(&p("n - 1 > -1")), "{:?}", q.conditions());
    assert!(check::equal(&p("Binomial[n,1]"), &p("n")).unwrap().conditions().is_empty());
}
#[test]
fn things_without_a_value() {
    refuse(&[
        ("Infinity", "Infinity"),
        ("Infinity-Infinity", "0"),
        ("0 Infinity", "0"),
        ("Indeterminate", "Indeterminate"),
        ("ComplexInfinity/ComplexInfinity", "1"),
        ("DirectedInfinity[1]-DirectedInfinity[1]", "0"),
        ("1/0", "1/0"),
        ("0/0", "1"),
        ("0^0", "1"),
        ("(x-x)^0", "1"),
        ("0/(x-x)", "0"),
        ("Log[0]", "Log[0]"),
        ("Log[x-x]", "Log[0]"),
        ("0^x", "0"),
        ("Tan[Pi/2]", "Tan[Pi/2]"),
        ("Cot[0]-Cot[0]", "0"),
        // 0/0 in disguise: Sqrt[3+2Sqrt[2]] = 1+Sqrt[2]
        ("(Sqrt[3+2Sqrt[2]]-1-Sqrt[2])/(Sqrt[3+2Sqrt[2]]-1-Sqrt[2])", "1"),
        ("Log[Sqrt[3+2Sqrt[2]]-1-Sqrt[2]]-Log[Sqrt[3+2Sqrt[2]]-1-Sqrt[2]]", "0"),
    ]);
}
#[test]
fn heads_that_are_not_functions() {
    refuse(&[
        ("RandomReal[]", "RandomReal[]"),
        ("RandomInteger[9]-RandomInteger[9]", "0"),
        ("O[x]-O[x]", "0"),
        ("x+O[x^2]", "O[x^2]+x"),
        ("Sin[1,2]", "Sin[1,2]"),
        ("Power[]", "Power[]"),
        ("Sqrt[x,y]-Sqrt[x,y]", "0"),
        ("Log[1,2,3]", "Log[1,2,3]"),
        ("If[x>0,1,2]", "If[x>0,1,2]"),
        ("SomethingNew[x]-SomethingNew[x]", "0"),
        ("\"a\"", "\"a\""),
        ("0.5", "0.5"),
        ("0.5", "1/2"),
        ("0.1+0.2", "0.3"),
        ("x+1.0", "x+1"),
        ("{1,2}", "{1,2,3}"),
        ("{1,2}", "{2,1}"),
        ("{1,2}+{1,2}", "{2,4}"),
        ("True", "True"),
        ("f[x]", "g[x]"),
        ("f[x]", "f[y]"),
        ("f[x,y]", "f[y,x]"),
        ("f'[x]", "f[x]"),
        ("Floor[x]", "x"),
        ("Zeta[x]", "Zeta[x+1]"),
        ("Integrate[x,{x,0,1}]", "1"),
    ]);
    accept(&[
        ("f[(x+1)^2]", "f[x^2+2x+1]"),
        ("f'[2x]/2+f'[2x]/2", "f'[x+x]"),
        ("C[1] x + C[1]", "C[1](x+1)"),
        ("Zeta[x+x]", "Zeta[2x]"),
        ("Floor[7/2]", "3"),
        ("Mod[-7,3]", "2"),
        ("{x+x,1}", "{2x,3/3}"),
    ]);
}
#[test]
fn resources() {
    // Nothing here may hang, overflow the stack of an ordinary thread, or panic
    let nest = |h: &str, n: usize| (0..n).fold(Expr::sym("x"), |e, _| Expr::call(h, vec![e]));
    for n in [150, 5000] {
        for h in ["Sin", "Sqrt", "Exp", "Log", "Abs", "f", "Factorial"] {
            let e = nest(h, n);
            let _ = check::equal(&e, &nest(h, n + 1));
            let _ = check::diff(&e, &Expr::sym("x"));
            assert!(check::arithmetic(&e, &Expr::from(1)).is_none());
            std::mem::forget(e);
        }
    }
    let t = std::time::Instant::now();
    for (a, b) in [
        ("(a+b+c+d+e1+f1)^40", "0"),
        ("(1+x)^5000", "0"),
        ("((1+x+y)^30)^30", "1"),
        ("9^9^9", "0"),
        ("10^10^10-1", "0"),
        ("(x+1/3)^400-(x+1/7)^400", "0"),
        ("E^(10^9)", "0"),
        ("Sin[10^50]", "0"),
        ("Sin[1000x]", "0"),
        ("(10^6)!", "0"),
        ("(2^257-1)^(1/2)", "0"),
        ("Sqrt[(10^40+7)(10^41+9)]", "0"),
        ("1/(x^(1/7)+y^(1/11)+x^(1/13)+1)-1/(x^(1/5)+y^(1/3))", "0"),
    ] {
        assert!(!eq(a, b), "{a} = {b}");
    }
    assert!(t.elapsed().as_secs() < 60, "{:?}", t.elapsed());
}
#[test]
fn derivatives() {
    let x = Expr::sym("x");
    let ok = |a: &str, b: &str| check::derivative(&p(a), &x, &p(b)).is_some();
    for (a, b) in [
        ("Coth[x]", "-Csch[x]^2"),
        ("Sech[x]", "-Sech[x]Tanh[x]"),
        ("Csch[x]", "-Csch[x]Coth[x]"),
        ("ArcCot[x]", "-1/(1+x^2)"),
        ("ArcCos[x]", "-1/Sqrt[1-x^2]"),
        ("ArcCosh[x]", "1/(Sqrt[x-1]Sqrt[x+1])"),
        ("ArcTanh[x]", "1/(1-x^2)"),
        ("ArcCoth[x]", "1/(1-x^2)"),
        ("Erfc[x]", "-2E^(-x^2)/Sqrt[Pi]"),
        ("Abs[x]", "x/Abs[x]"),
        ("Abs[x^2-1]", "2x(x^2-1)/Abs[x^2-1]"),
        ("Log[Abs[x-a]]", "1/(x-a)"),
        ("f[x^2]", "2x f'[x^2]"),
        ("f'[x]", "f''[x]"),
        ("x^2/2-x Pi", "x-Pi"),
        ("E^(I x)", "I E^(I x)"),
        ("Integrate[g[x],x]", "g[x]"),
        ("Log[2,x]", "1/(x Log[2])"),
    ] {
        assert!(ok(a, b), "D[{a}] = {b}");
        assert!(!ok(a, &format!("{b}+1")), "D[{a}] = {b} + 1");
        assert!(!ok(a, &format!("2({b})")), "D[{a}] = 2 ({b})");
    }
    for (a, b) in [
        ("Abs[E^(I x)]", "I E^(I x)"),
        ("Abs[I x]", "-x/Abs[I x]"),
        ("Abs[Sqrt[x]]", "1/(2Abs[Sqrt[x]])"),
        ("Abs[f[x]]", "f[x]f'[x]/Abs[f[x]]"),
        ("ArcCosh[x]", "1/Sqrt[x^2-1]"),
        ("Log[x^2]", "2 Log[x]/x"),
        ("x^x", "x x^(x-1)"),
        ("Integrate[g[t],{t,0,x}]", "0"),
        ("ArcSin[Sin[x]]", "1"),
    ] {
        assert!(!ok(a, b), "accepted D[{a}] = {b}");
    }
    // No rule means no answer, not a formal derivative of a function that has a real one
    for h in ["Zeta", "Gamma", "Conjugate", "Re", "Im", "Arg", "Sign", "Floor", "Ceiling", "Round", "RandomReal", "PrimeQ", "If", "Not", "Haversine", "Factorial", "Max", "ArcSec", "BesselJ", "List2"] {
        assert!(check::diff(&Expr::call(h, vec![x.clone()]), &x).is_none(), "{h}");
    }
    assert!(check::diff(&p("Derivative[1][Zeta][x]"), &x).is_none());
    // Only a variable can vary
    for v in ["Pi", "E", "I", "2", "x^2", "Infinity", "x+y"] {
        assert!(check::diff(&p("Sin[Pi] E^2 + x^2"), &p(v)).is_none(), "{v}");
    }
    let q = check::nth_derivative(&p("Sin[x]"), &x, 2, &p("-Sin[x]")).unwrap();
    assert_eq!((q.kind(), q.claim()), (Kind::Derivative, &p("D[Sin[x],{x,2}] == -Sin[x]")));
}
#[test]
fn sums() {
    let sum = |s: &str, f: &str, lo: &str| check::sum(&p(s), &p(f), &p("k"), &p(lo), &p("n"));
    assert!(sum("n(n+1)/2", "k", "1").is_some());
    assert!(sum("(x^(n+1)-1)/(x-1)", "x^k", "0").is_some());
    assert!(sum("n/(n+1)", "1/(k(k+1))", "1").is_some());
    assert!(sum("(n+1)!-1", "k k!", "1").is_some());
    let q = sum("n(n+1)/2", "k", "1").unwrap();
    assert_eq!((q.claim(), q.conditions()), (&p("Sum[k,{k,1,n}] == n(n+1)/2"), &[p("n >= 0")][..]));
    // The summand changes with n, so earlier terms change too: the truth is n^2(n+1)/2 - n^2 + n
    assert!(sum("n(n+1)(2n+1)/6 - n(n+1)/2 + n", "k n - n + 1", "1").is_none());
    assert!(sum("n(n+1)/2 + 1", "k", "1").is_none());
    assert!(sum("n(n+1)/2", "k", "0").is_some());
    assert!(sum("n(n+1)/2", "k", "2").is_none());
    assert!(sum("k", "k", "1").is_none());
    assert!(sum("n(n+1)/2", "k", "n").is_none());
    assert!(check::sum(&p("n"), &p("1"), &p("n"), &p("1"), &p("n")).is_none());
    assert!(check::finite_sum(&p("55"), &p("k"), &p("k"), 1, 10).is_some());
    assert!(check::finite_sum(&p("56"), &p("k"), &p("k"), 1, 10).is_none());
    assert!(check::finite_sum(&p("0"), &p("k"), &p("k"), 5, 1).is_none());
    assert!(check::finite_sum(&p("0"), &p("k"), &p("k"), i64::MIN, i64::MAX).is_none());
}
#[test]
fn roots() {
    let x = p("x");
    let roots = |f: &str, lead: &str, rs: &[&str]| check::roots(&p(f), &p(lead), &x, &rs.iter().map(|r| p(r)).collect::<Vec<_>>());
    assert!(roots("x^2-5x+6", "1", &["2", "3"]).unwrap().conditions().is_empty());
    assert_eq!(roots("a x-a", "a", &["1"]).unwrap().conditions(), &[p("a != 0")]);
    assert!(roots("(y^2+1)(x-1)", "y^2+1", &["1"]).unwrap().conditions().is_empty());
    assert!(roots("x^2+1", "1", &["I", "-I"]).is_some());
    // 0 = 0 (x - 5) is true and says nothing about roots
    assert!(roots("0", "0", &["5"]).is_none());
    assert!(roots("0", "a-a", &["5"]).is_none());
    assert!(roots("x^2", "1", &["0"]).is_none());
    assert!(roots("x^2-1", "x+1", &["1"]).is_none());
    assert!(roots("x^2-x", "1", &["x", "1"]).is_none());
    // Undefined at the claimed root 1
    assert!(roots("x (x-1)^2/(x-1)", "1", &["0", "1"]).is_none());
    assert!(check::never_zero(&p("(x+1)-x")).is_some());
    assert!(check::never_zero(&p("x^2+1")).is_some());
    assert!(check::never_zero(&p("Tanh[x]-1")).is_some()); // for real x
    assert!(check::never_zero(&p("Cos[x]-1")).is_none());
    assert!(check::never_zero(&p("2(x+3)-(2x+6)")).is_none());
    assert!(check::never_zero(&p("a-b")).is_none());
    assert!(check::never_zero(&p("(x^2)^y")).is_none());
    assert!(check::never_zero(&p("(x^2+1)^y")).is_some());
    assert!(check::never_zero(&p("(x^2)^Tan[-2]")).is_none());
    assert!(check::never_zero(&p("Binomial[E,x]")).is_none());
}
#[test]
fn order() {
    let cmp = |a: &str, b: &str| check::order(&p(a), &p(b)).map(|r| r.0);
    assert_eq!(cmp("Pi", "22/7"), Some(Ordering::Less));
    assert_eq!(cmp("E^Pi", "Pi^E"), Some(Ordering::Greater));
    assert_eq!(cmp("Sqrt[8]", "2Sqrt[2]"), Some(Ordering::Equal));
    assert_eq!(cmp("x+1", "x"), Some(Ordering::Greater));
    assert_eq!(cmp("x", "y"), None);
    assert_eq!(cmp("x^2", "0"), None);
    // Both shifted by i, and the difference is still real
    assert_eq!(cmp("I", "Pi+I"), None);
    assert_eq!(cmp("Sqrt[-2]", "1"), None);
    // Equal in disguise: where it is not found out they may not be called Less or Greater
    assert_eq!(cmp("Sqrt[3+2Sqrt[2]]", "1+Sqrt[2]"), Some(Ordering::Equal));
    assert_eq!(cmp("4ArcTan[1/5]-ArcTan[1/239]", "Pi/4"), Some(Ordering::Equal));
    assert_eq!(cmp("ArcSinh[1]", "Log[1+Sqrt[2]]"), None);
    let near = |v: &str, e: i64| check::enclosure(&p("Pi"), &Rat::parse(v).unwrap(), &Rat::from(10).pow(-e)).is_some();
    assert!(near("3.14159265358979323846", 20));
    assert!(!near("3.14159265358979323848", 20));
    assert!(!near("3.16", 2) && near("3.14", 2));
    assert!(check::enclosure(&p("Sqrt[-2]"), &Rat::from(1), &Rat::from(5)).is_none());
}
#[test]
fn exact_arithmetic() {
    let ok = |a: &str, b: &str| check::arithmetic(&p(a), &p(b)).is_some();
    for (a, b) in [
        ("1/3+1/6", "1/2"),
        ("2^100", "1267650600228229401496703205376"),
        ("20!", "2432902008176640000"),
        ("Binomial[50,25]", "126410606437752"),
        ("GCD[84,-36]", "12"),
        ("LCM[4,6,10]", "60"),
        ("Mod[-7,3]", "2"),
        ("Mod[7,-3]", "-2"),
        ("Mod[-1/2,1/3]", "1/6"),
        ("Quotient[-7,3]", "-3"),
        ("Floor[-7/2]", "-4"),
        ("Ceiling[-7/2]", "-3"),
        ("Round[5/2]", "2"),
        ("Round[-7/2]", "-4"),
        ("Mean[{1,2,4}]", "7/3"),
        ("Total[{1,2,4}]", "7"),
        ("PowerMod[3,100,7]", "4"),
        ("Fibonacci[90]", "2880067194370816120"),
        ("PrimeQ[2^61-1]", "True"),
        ("PrimeQ[3215031751]", "False"),
        ("PrimeQ[2^257-1]", "False"),
        ("3 < 4", "True"),
        ("{2+2,EvenQ[3]}", "{4,False}"),
    ] {
        assert!(ok(a, b), "{a} = {b}");
    }
    for (a, b) in [
        ("1/3+1/6", "1/3"),
        ("GCD[84,36]", "4"),
        ("2^10", "1000"),
        ("0^0", "1"),
        ("1/0", "0"),
        ("Mod[5,0]", "5"),
        ("PrimeQ[561]", "True"),
        ("PrimeQ[1]", "True"),
        ("0.1+0.2", "3/10"),
        ("9^9^9", "1"),
        ("(-1)!", "1"),
        ("Binomial[-1,-1]", "0"),
        ("Sqrt[4]", "2.0"),
        ("Mean[{}]", "0"),
        ("Pi", "22/7"),
    ] {
        assert!(!ok(a, b), "accepted {a} = {b}");
    }
}
#[test]
fn integers() {
    let n = |s: &str| Int::parse(s).unwrap();
    let f = |m: &str, fs: &[(&str, u32)]| check::factorization(&n(m), &fs.iter().map(|(p, e)| (n(p), *e)).collect::<Vec<_>>()).is_some();
    assert!(f("360", &[("2", 3), ("3", 2), ("5", 1)]));
    assert!(f("-6", &[("-1", 1), ("2", 1), ("3", 1)]));
    assert!(f("18446744073709551617", &[("274177", 1), ("67280421310721", 1)]));
    assert!(f("1", &[]) && f("1", &[("1", 1)]));
    // Not prime, not the product, repeated, zero, sign lost
    assert!(!f("360", &[("8", 1), ("9", 1), ("5", 1)]));
    assert!(!f("360", &[("2", 3), ("3", 2)]));
    assert!(!f("4", &[("2", 1), ("2", 1)]));
    assert!(!f("0", &[("0", 1)]) && !f("0", &[]));
    assert!(!f("-6", &[("2", 1), ("3", 1)]) && !f("6", &[("-2", 1), ("-3", 1)]));
    assert!(!f("6", &[("2", 1), ("3", 1), ("1", 1)]));
    assert!(!f("6", &[("2", 1), ("3", 1), ("5", 0)]));
    assert!(!f("2", &[("2", u32::MAX)]));
    let m = "231584178474632390847141970017375815706539969331281128078915168015826259279871";
    assert!(!f(m, &[(m, 1)]));
    let prime = |s: &str| check::primality(&n(s)).map(|r| r.0);
    assert_eq!(prime(m), Some(false)); // 2^257 - 1
    assert_eq!(prime("170141183460469231731687303715884105727"), None); // 2^127 - 1 is prime, but beyond the theorem
    assert_eq!(prime("3317044064679887385961981"), None); // passes all 13 bases, yet composite
    assert_eq!(prime("318665857834031151167461"), Some(false)); // passes the first 12
    assert_eq!((prime("2"), prime("1"), prime("0"), prime("-7")), (Some(true), Some(false), Some(false), Some(false)));
}
#[test]
fn matrices() {
    let (m, r) = (mat("{{1,2},{3,4}}"), mat("{{-2,1},{3/2,-1/2}}"));
    assert!(check::inverse(&m, &r).is_some());
    assert!(check::inverse(&m, &mat("{{-2,1},{3/2,1/2}}")).is_none());
    assert!(check::inverse(&mat("{{a,b},{c,d}}"), &mat("{{d/(a d-b c),-b/(a d-b c)},{-c/(a d-b c),a/(a d-b c)}}")).is_some());
    // One-sided inverses, wrong shapes, ragged and empty tables
    assert!(check::inverse(&mat("{{1,0}}"), &mat("{{1},{0}}")).is_none());
    assert!(check::inverse(&m, &mat("{{1,2},{3}}")).is_none());
    assert!(check::inverse(&[], &[]).is_none() && check::determinant(&[], &p("1")).is_none());
    assert!(check::determinant(&[vec![]], &p("1")).is_none() && check::eigenvalues(&[], &[]).is_none());
    assert!(check::determinant(&m, &p("-2")).is_some() && check::determinant(&m, &p("2")).is_none());
    assert!(check::determinant(&mat("{{0,1},{1,0}}"), &p("-1")).is_some());
    assert!(check::determinant(&mat("{{a,b,c},{d,e1,f1},{g,h,k}}"), &p("a(e1 k-f1 h)-b(d k-f1 g)+c(d h-e1 g)")).is_some());
    assert!(check::determinant(&mat("{{a,b,c},{d,e1,f1},{g,h,k}}"), &p("a(e1 k-f1 h)+b(d k-f1 g)+c(d h-e1 g)")).is_none());
    assert!(check::linear_solution(&m, &[p("1"), p("2")], &[p("5"), p("11")]).is_some());
    assert!(check::linear_solution(&m, &[p("2"), p("1")], &[p("5"), p("11")]).is_none());
    assert!(check::linear_solution(&m, &[p("1")], &[p("5"), p("11")]).is_none());
    assert!(check::product(&m, &r, &mat("{{1,0},{0,1}}")).is_some());
    let v = [p("(5+Sqrt[33])/2"), p("(5-Sqrt[33])/2")];
    assert!(check::eigenvalues(&m, &v).is_some());
    assert!(check::eigenvalues(&m, &[p("7"), p("-2")]).is_none());
    assert!(check::eigenvalues(&m, &v[..1]).is_none());
    assert!(check::eigenvalues(&mat("{{0,-1},{1,0}}"), &[p("I"), p("-I")]).is_some());
}
#[test]
fn evidence() {
    let kind = |a: &str, b: &str| check::equal(&p(a), &p(b)).map(|q| q.kind());
    // An echo of the question proves nothing about it
    for (a, b) in [("Sin[x]", "Sin[x]"), ("x+1", "1+x"), ("Sqrt[x]", "x^(1/2)"), ("-x/3", "-(1/3) x"), ("a/b", "b^(-1) a"), ("Exp[x]", "E^x"), ("{x,1}", "{x,1}")] {
        assert_eq!(kind(a, b), Some(Kind::Trivial), "{a} = {b}");
    }
    for (a, b) in [("x+x", "2x"), ("6/3", "2"), ("2*3", "6"), ("(x+1)^2", "x^2+2x+1"), ("Sin[x]^2+Cos[x]^2", "1"), ("{x,2}", "{x,1+1}")] {
        assert_eq!(kind(a, b), Some(Kind::Identity), "{a} = {b}");
    }
    let q = check::equal(&p("x+x"), &p("2x")).unwrap();
    assert_eq!(q.claim(), &p("x+x == 2x"));
    assert!(check::arithmetic(&p("7"), &p("7")).unwrap().is_trivial());
    assert_eq!(check::arithmetic(&p("3+4"), &p("7")).unwrap().kind(), Kind::Arithmetic);
    // Several proofs together, and none at all
    let t = check::equal(&p("x"), &p("x")).unwrap();
    assert_eq!(check::Proof::all(vec![q.clone(), t.clone()]).unwrap().kind(), Kind::Identity);
    assert!(check::Proof::all(vec![t.clone(), t]).unwrap().is_trivial());
    assert!(check::Proof::all(vec![]).is_none());
}
/// Numbers made of roots: equal ones however they are written, and close ones that differ.
#[test]
fn hidden_zeros() {
    accept(&[
        ("Sqrt[3+2Sqrt[2]]", "1+Sqrt[2]"),
        ("Sqrt[5+2Sqrt[6]]", "Sqrt[2]+Sqrt[3]"),
        ("(2+Sqrt[5])^(1/3)-(Sqrt[5]-2)^(1/3)", "1"),
        ("Cos[Pi/5]", "(1+Sqrt[5])/4"),
        ("Cos[2Pi/7]+Cos[4Pi/7]+Cos[6Pi/7]", "-1/2"),
        ("x Sqrt[3+2Sqrt[2]]", "x+Sqrt[2] x"),
        ("Sqrt[16-2Sqrt[29]+2Sqrt[55-10Sqrt[29]]]", "Sqrt[22+2Sqrt[5]]-Sqrt[11+2Sqrt[29]]+Sqrt[5]"),
        ("Cos[ArcSin[3/5]]", "4/5"),
        ("Sin[ArcCos[3/5]+ArcCos[4/5]]", "1"),
        ("Cos[Pi-ArcCos[3/5]-ArcCos[4/5]]", "0"),
        ("Sin[2ArcTan[x]]", "2x/(1+x^2)"),
        ("Tan[ArcTan[5]/2]", "(Sqrt[26]-1)/5"),
        ("ArcSin[1/2]", "Pi/6"),
        ("ArcTan[-Sqrt[3]]", "-Pi/3"),
        ("ArcCos[-Sqrt[2]/2]", "3Pi/4"),
        ("Cos[ArcSin[2]]", "I Sqrt[3]"),
    ]);
    refuse(&[
        ("Sqrt[3+2Sqrt[2]]", "1+Sqrt[2]+10^-300"),
        ("Sqrt[10^400+1]", "10^200"),
        ("Sqrt[10^40+1]+Sqrt[10^40+3]", "2Sqrt[10^40+2]"),
        ("Cos[Pi/5]", "(1+Sqrt[5])/4+10^-90"),
        ("Pi", "2143^(1/4)/22^(1/4)"),
        ("ArcSin[Sin[x]]", "x"),
        ("Sin[ArcTan[x]/2]", "Sin[ArcTan[x]]/2"),
        ("ArcSin[Sin[3]]", "3"),
        ("Cos[ArcSin[x]]", "-Sqrt[1-x^2]"),
    ]);
}
#[test]
fn powers_with_logarithms_above() {
    let same = |a: &str, b: &str| check::prove_equal(&p(a), &p(b));
    for (a, b) in [
        ("3^(Log[2]/Log[3/2])", "2^(1+Log[2]/Log[3/2])"),
        ("4 4^(2Log[2]/Log[5/4])-5^(2Log[2]/Log[5/4])", "0"),
        ("3^(100Log[2]/Log[3])", "2^100"),
    ] {
        assert!(same(a, b), "{a} = {b}");
    }
    for (a, b) in [
        ("4 4^(2Log[2]/Log[5/4])+5^(2Log[2]/Log[5/4])", "0"),
        ("-3^(Log[2]/Log[3/2])", "2^(1+Log[2]/Log[3/2])"),
        ("3^(Log[2]/Log[3/2])", "2^(2+Log[2]/Log[3/2])"),
        ("2^I", "2^(-I)"),
        ("(-1)^(1/3)", "1"),
    ] {
        assert!(!same(a, b), "{a} is not {b}");
    }
}
