//! End-to-end questions: what is printed, and how strongly it is claimed.
use quod_engine::answer::{answer, Answer, Grade};
use quod_engine::Engine;

fn on_big_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().stack_size(1 << 29).spawn(f).unwrap().join().unwrap();
}
fn ask(q: &str) -> Answer {
    answer(&mut Engine::new(), q).unwrap_or_else(|e| panic!("{q}: {e}"))
}
fn text(a: &Answer) -> String {
    a.words.clone().or(a.result.as_ref().map(|r| r.to_string())).unwrap_or_default()
}
fn check(cases: &'static [(&str, &str, Grade)]) {
    on_big_stack(move || {
        let bad: Vec<String> = cases
            .iter()
            .filter_map(|(q, want, grade)| {
                let a = ask(q);
                let got = text(&a);
                (got != *want || a.grade() != *grade).then(|| format!("{q}\n  want {want} [{grade:?}]\n  got  {got} [{:?}]", a.grade()))
            })
            .collect();
        assert!(bad.is_empty(), "\n{}", bad.join("\n"));
    });
}
use Grade::*;

#[test]
fn calculus() {
    check(&[
        ("integrate x^2 sin x", "2*x*Sin[x] - x^2*Cos[x] + 2*Cos[x]", Proved),
        ("integrate x^2 from 0 to 1", "1/3", Proved),
        ("∫ x/(1+x^4) dx", "ArcTan[x^2]/2", Proved),
        ("integral of ln(x)", "x*(Log[x] - 1)", Proved),
        ("integrate e^(-x^2) from -infinity to infinity", "Sqrt[Pi]", Checked),
        ("integrate |x| from -1 to 2", "5/2", Checked),
        ("Integrate[Sin[x]^4*Cos[x]^4, {x, 1, 2}]", "(24 + 8*Sin[4] - 9*Sin[8] + Sin[16])/1024", Proved),
        ("derivative of x^x", "x^x*(Log[x] + 1)", Proved),
        ("d/dx tan(3x)", "3*Sec[3*x]^2", Proved),
        ("derivative of x^3 at x = 2", "12", Proved),
        ("limit of (1+1/n)^n as n -> infinity", "E", Checked),
        ("lim x->0 (1-cos x)/x^2", "1/2", Checked),
        ("sum of k^2 from k = 1 to n", "n*(n + 1)*(2*n + 1)/6", Proved),
        ("sum of 1/k^2 for k = 1 to infinity", "Pi^2/6", Checked),
        ("tangent line to x^2 at x = 3", "y == 6*x - 9", Proved),
        ("taylor series of sin(x) at x = 0 to order 5", "x - x^3/6 + x^5/120 + O[x^6]", Checked),
    ]);
}
#[test]
fn equations() {
    check(&[
        ("solve x^2 - 5x + 6 = 0", "{{x -> 2}, {x -> 3}}", Proved),
        ("solve 2x+3y=5, x-y=1", "{{x -> 8/5, y -> 3/5}}", Proved),
        ("solve sin(x) = 1/2", "{{x -> Pi/6 + 2*C[1]*Pi}, {x -> 5*Pi/6 + 2*C[1]*Pi}}", Proved),
        ("solve sqrt(x+3) = x + 1", "{{x -> 1}}", Proved),
        ("solve x^2 > 4", "x < -2 || x > 2", Checked),
        ("solve log(x) < 1", "0 < x < E", Checked),
        ("y' = x y", "{{y[x] -> C[1]*E^(x^2/2)}}", Proved),
        ("DSolve[{y''[x]+y[x]==0,y[0]==1,y'[0]==0},y,x]", "{{y[x] -> Cos[x]}}", Proved),
        ("sin(x)^2 + cos(x)^2 = 1", "True wherever both sides are defined", Proved),
    ]);
}
#[test]
fn numbers_and_algebra() {
    check(&[
        ("0.1 + 0.2", "3/10", Proved),
        ("factor 2^67 - 1", "{{193707721, 1}, {761838257287, 1}}", Proved),
        ("factor x^4 - 1", "(x - 1)*(x + 1)*(x^2 + 1)", Proved),
        ("inverse of {{1,2},{3,4}}", "{{-2, 1}, {3/2, -1/2}}", Proved),
        ("gcd of 12 and 18", "6", Proved),
        ("30 digits of pi", "3.14159265358979323846264338328", Proved),
        ("60 mph to m/s", "60 mph = 26.8224 m/s", Proved),
        ("sin(30 degrees)", "1/2", Proved),
        ("is 2^127-1 prime", "True", Checked),
        ("square root of 2 plus 3 squared", "9 + Sqrt[2]", Proved),
    ]);
}
/// Places where a careless system claims too much.
#[test]
fn never_overclaims() {
    check(&[
        ("integrate 1/x^2 from -1 to 1", "This integral diverges: the integrand blows up near x = 0", Unverified),
        ("limit of |x|/x as x -> 0", "The limit does not exist", Unverified),
        ("limit of floor(x) as x -> 2", "The limit does not exist", Unverified),
        ("solve sin(x) = 2", "There are no real solutions", Proved),
        ("solve x = x + 1", "There are no solutions", Proved),
        ("simplify sqrt(x^2)", "Abs[x]", Checked),
        ("sum of 2^k for k = 0 to infinity", "This sum diverges: it grows without bound", Unverified),
    ]);
    on_big_stack(|| {
        for q in ["sqrt(x^2) = x", "arcsin(sin(x)) = x", "ln(x^2) = 2 ln(x)", "solve |x| = x", "integrate sin(x)/x"] {
            let a = ask(q);
            assert!(a.result.is_none() && a.grade() == NoClaim, "{q}: {}", text(&a));
        }
        assert_ne!(ask("series of |x|").grade(), Checked);
        let a = ask("(x^2-1)/(x-1)");
        assert_eq!(a.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>(), ["x != 1"]);
        for q in ["who is the president", "hello world", "5 kg to miles", "integrate"] {
            assert!(answer(&mut Engine::new(), q).is_err(), "{q}");
        }
    });
}
#[test]
fn language() {
    on_big_stack(|| {
        for (q, want) in [
            ("f[0]=1; f[n_]:=n f[n-1]; f[20]", "2432902008176640000"),
            ("fib[n_]:=fib[n]=If[n<2,n,fib[n-1]+fib[n-2]]; fib[80]", "23416728348467685"),
            ("h[x_ /; x>3]:=big; h[_]:=small; {h[2],h[5]}", "{small, big}"),
            ("x^2 + y^3 /. {x -> 3, y -> a}", "a^3 + 9"),
            ("Cases[{1,x,2,y^2},_Integer]", "{1, 2}"),
            ("Module[{t=0},Do[t+=k,{k,100}];t]", "5050"),
            ("Select[Range[20],PrimeQ]", "{2, 3, 5, 7, 11, 13, 17, 19}"),
            ("Fold[#1+#2&,0,{1,2,3}]", "6"),
            ("Sort[{3,1,2},Greater]", "{3, 2, 1}"),
            ("Block[{x=2},x^2]", "4"),
            ("Catch[Do[If[k^2>50,Throw[k]],{k,100}]]", "8"),
            ("f[x_]:=x^2 Sin[x]; f'[x]", "x^2*Cos[x] + 2*x*Sin[x]"),
        ] {
            let e = quod_expr::parse(q).unwrap();
            assert_eq!(Engine::new().run(&e).unwrap().to_string(), want, "{q}");
        }
        for q in ["r[n_]:=r[n+1]; r[1]", "While[True]"] {
            assert!(Engine::new().run(&quod_expr::parse(q).unwrap()).is_err(), "{q}");
        }
    });
}
