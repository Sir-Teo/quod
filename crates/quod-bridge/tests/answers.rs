//! End-to-end questions: what is printed, and how strongly it is claimed.
use quod_bridge::reply::{reply, Reply};
use quod_kernel::Grade;

fn on_big_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().stack_size(1 << 29).spawn(f).unwrap().join().unwrap();
}
fn ask(q: &str) -> Reply {
    reply(&mut quod_bridge::session(), q).unwrap_or_else(|e| panic!("{q}: {e}"))
}
fn check(cases: &'static [(&str, &str, Grade)]) {
    on_big_stack(move || {
        let bad: Vec<String> = cases
            .iter()
            .filter_map(|(q, want, grade)| {
                let a = ask(q);
                (a.shown() != *want || a.grade != *grade).then(|| format!("{q}\n  want {want} [{grade:?}]\n  got  {} [{:?}]", a.shown(), a.grade))
            })
            .collect();
        assert!(bad.is_empty(), "\n{}", bad.join("\n"));
    });
}
use Grade::*;

#[test]
fn calculus() {
    check(&[
        ("integrate x^2 sin x", "2*x*Sin[x] + (2 - x^2)*Cos[x]", Proved),
        ("integrate x^2 from 0 to 1", "1/3", Certified),
        ("∫ x/(1+x^4) dx", "ArcTan[x^2]/2", Proved),
        ("integral of ln(x)", "x*Log[x] - x", Proved),
        ("integrate e^(-x^2) from -infinity to infinity", "Sqrt[Pi]", Checked),
        ("integrate |x| from -1 to 2", "5/2", Certified),
        ("Integrate[Sin[x]^4*Cos[x]^4, {x, 1, 2}]", "(3 + 3*Cos[1]*Sin[1] + 2*Cos[1]*Sin[1]^3 - 24*Cos[1]*Sin[1]^5 + 16*Cos[1]*Sin[1]^7 - 3*Cos[2]*Sin[2] - 2*Cos[2]*Sin[2]^3 + 24*Cos[2]*Sin[2]^5 - 16*Cos[2]*Sin[2]^7)/128", Certified),
        ("derivative of x^x", "x^x*(Log[x] + 1)", Proved),
        ("d/dx tan(3x)", "3*Sec[3*x]^2", Proved),
        ("derivative of x^3 at x = 2", "12", Exact),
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
        ("solve x^2 > 4", "x < -2 || x > 2", Certified),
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
        ("30 digits of pi", "3.14159265358979323846264338328", Certified),
        ("60 mph to m/s", "60 mph = 26.8224 m/s", Exact),
        ("sin(30 degrees)", "1/2", Proved),
        ("is 2^127-1 prime", "True", Exact),
        ("square root of 2 plus 3 squared", "9 + Sqrt[2]", Proved),
    ]);
}
/// Places where a careless system claims too much.
#[test]
fn never_overclaims() {
    check(&[
        ("limit of |x|/x as x -> 0", "The limit does not exist", Unverified),
        ("limit of floor(x) as x -> 2", "The limit does not exist", Unverified),
        ("solve sin(x) = 2", "There are no real solutions", Proved),
        ("solve x = x + 1", "There are no solutions", Proved),
        ("simplify sqrt(x^2)", "Abs[x]", Certified),
        ("sum of 2^k for k = 0 to infinity", "This sum diverges: it grows without bound", Unverified),
    ]);
    on_big_stack(|| {
        let a = ask("integrate 1/x^2 from -1 to 1");
        assert!(a.shown().contains("diverges") && a.grade == NoClaim, "{}", a.shown());
        for q in ["sqrt(x^2) = x", "arcsin(sin(x)) = x", "ln(x^2) = 2 ln(x)", "solve |x| = x", "series of |x|"] {
            let a = ask(q);
            assert!(a.result.is_none() && a.grade == NoClaim, "{q}: {}", a.shown());
        }
        let a = ask("Cancel[(x^2-1)/(x-1)]");
        assert_eq!((a.shown(), a.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>()), ("x + 1".into(), vec!["x - 1 != 0".to_string()]));
        for q in ["who is the president", "hello world", "5 kg to miles", "integrate"] {
            assert!(reply(&mut quod_bridge::session(), q).is_err(), "{q}");
        }
    });
}
/// Sums and products by a formula, for ends of every kind, and equations in decimals.
#[test]
fn sums_products_and_decimals() {
    check(&[
        ("Product[k,{k,3,n}]", "n!/2", Certified),
        ("Product[k,{k,0,n}]", "0", Certified),
        ("Product[2k-1,{k,1,n}]", "2^(-n)*(2*n)!/n!", Certified),
        ("Product[1-1/k^2,{k,2,n}]", "(n + 1)/(2*n)", Certified),
        ("Product[x^k,{k,1,n}]", "x^(n*(n + 1)/2)", Certified),
        ("Product[x+k,{k,0,n-1}]", "Gamma[n + x]/Gamma[x]", Certified),
        ("Product[n-k+1,{k,1,n}]", "n!", Checked),
        ("Product[1/k,{k,1,Infinity}]", "0", Certified),
        ("Product[(k^2+1)/2,{k,1,Infinity}]", "Infinity", Certified),
        // Factors below 0 at the start decide the sign, and nothing says it.
        ("Product[k-5/2,{k,1,Infinity}]", "Product found no answer to this question.", NoClaim),
        ("Sum[k,{k,1,Pi}]", "6", Exact),
        ("Sum[k,{k,1/2,30000}]", "450000000", Certified),
        ("Sum[2^(-Abs[k]),{k,-Infinity,Infinity}]", "3", Checked),
        // Minus infinity and infinity do not add up.
        ("Sum[k,{k,-Infinity,Infinity}]", "No closed form was found for this sum.", NoClaim),
        ("Sum[-k,{k,1,Infinity}]", "The series diverges to minus infinity", Unverified),
        // 0^0 has no value, whether the terms are added up or a formula was found.
        ("Sum[0^k,{k,0,3}]", "One of the terms has no value, so the sum has none", Exact),
        ("Sum[0^k,{k,0,n}]", "One of the terms has no value, so the sum has none", Checked),
        ("Sum[0^k,{k,1,n}]", "0", Certified),
        ("Sum[k,{k,3/2,n}]", "n*(n + 1)/2 - 3/8", Proved),
        ("Product[0,{k,1,n}]", "0", Certified),
        ("Sum[k,{k,n,2n}]", "3*n*(n + 1)/2", Certified),
        ("Sum[2^k,{k,n,2n}]", "2*2^(2*n) - 2^n", Certified),
        ("Sum[Binomial[2n,k],{k,0,2n}]", "4^n", Checked),
        ("NSolve[x^2==2,x]", "{{x -> -1.4142135623730951}, {x -> 1.4142135623730951}}", Checked),
        ("NSolve[{x+y==3,x-y==1/3},{x,y}]", "{{x -> 1.6666666666666667, y -> 1.3333333333333333}}", Checked),
        ("NSolve[Sin[x]==1/2,x]", "{{x -> 0.5235987755982989 + 6.283185307179586*C[1]}, {x -> 2.6179938779914944 + 6.283185307179586*C[1]}}", Checked),
        ("NIntegrate[1/x,{x,0,1}]", "This integral diverges: the integrand blows up near x = 0", NoClaim),
    ]);
    // It converges for some x only, wherever it starts.
    on_big_stack(|| {
        for q in ["Sum[x^k,{k,0,Infinity}]", "Sum[x^k,{k,n,Infinity}]"] {
            let a = ask(q);
            assert!(a.conditions.iter().any(|c| c.to_string() == "Abs[x] < 1"), "{q}: {:?}", a.conditions);
        }
    });
}
/// (1 + 1/n)^(n x) was 1 once: 1^(Infinity x) is no limit.
#[test]
fn limits_with_letters() {
    check(&[
        ("Limit[(1+1/n)^(n x),n->Infinity]", "E^x", Checked),
        ("Limit[(1+Sin[1/n])^(n y),n->Infinity]", "E^y", Checked),
        ("Limit[(1+a x)^(b/x),x->0]", "E^(a*b)", Checked),
        ("Limit[Cos[a x]^(b/x^2),x->0]", "E^(-a^2*b/2)", Checked),
        ("Limit[(1-1/n)^(n y+z),n->Infinity]", "E^(-y)", Checked),
        ("Limit[x^y,x->1]", "1", Checked),
        ("Limit[n^(1/n),n->Infinity]", "1", Checked),
    ]);
}
#[test]
fn functions_from_numbers() {
    on_big_stack(|| {
        for (q, want) in [
            ("NDSolveValue[{x''[t]==-x[t],x[0]==1,x'[0]==0},{x[1.],x'[1.]},{t,0,10}]", vec![0.5403023058681398, -0.8414709848078965]),
            ("s=NDSolve[{x''[t]==-x[t],x[0]==1,x'[0]==0},x,{t,0,10}];{x[2.],x''[2.]}/.s[[1]]", vec![-0.4161468365471424, 0.4161468365471424]),
            ("f=ParametricNDSolveValue[{y'[x]==a y[x],y[0]==1},y[1],{x,0,2},{a}];{f[1.],f[2]}", vec![std::f64::consts::E, 7.38905609893065]),
            ("g=Interpolation[{1,4,9,16,25}];{g'[3],g''[5/2],g'[2.5]}", vec![6.0, 2.0, 5.0]),
        ] {
            let a = ask(q).result.unwrap_or_else(|| panic!("{q}"));
            let a: Vec<f64> = a.args().iter().map(|v| v.as_real().or(v.as_rat().map(|r| r.to_f64())).unwrap()).collect();
            assert!(a.len() == want.len() && a.iter().zip(&want).all(|(a, w)| (a - w).abs() < 2e-5), "{q}: {a:?}");
        }
        // Only numbers have a value there, and still it is a curve
        for q in ["Plot[x[t]/.NDSolve[{x'[t]==-x[t],x[0]==1},x,{t,0,3}],{t,0,3}]", "f[x_?NumericQ]:=FindRoot[y^3+y==x,{y,1}][[1,2]];Plot[f[x],{x,0,3}]"] {
            assert_eq!(ask(q).value.and_then(|v| v.head_name().map(String::from)).as_deref(), Some("Graphics"), "{q}");
        }
    });
}
#[test]
fn one_side_of_an_equation_is_a_list() {
    check(&[("Solve[{x+y-3,x-y-1}==0,{x,y}]", "{{x -> 2, y -> 1}}", Proved), ("Solve[D[x^2+y^2-l(x+y-1),{{x,y,l}}]==0,{x,y,l}]", "{{x -> 1/2, y -> 1/2, l -> 1}}", Proved)]);
}
#[test]
fn language() {
    on_big_stack(|| {
        assert_eq!(ask("x^2 + y^3 /. {x -> 3, y -> a}").shown(), "a^3 + 9");
        assert_eq!(ask("x=2; If[x>1,{x,x^2},0]").shown(), "{2, 4}");
    });
}
