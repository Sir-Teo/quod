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
        for (q, want) in [("Integrate[x^2 E^(-x^2),{x,0,Infinity}]", "Sqrt[Pi]/4"), ("Integrate[x^2 E^(-x^2),{x,-Infinity,Infinity}]", "Sqrt[Pi]/2"), ("Integrate[x^(3/2) E^(-3x),{x,0,Infinity}]", "Sqrt[3]*Sqrt[Pi]/36")] {
            let r = ask(q);
            assert!(r.value.is_some_and(|v| v.to_string() == want) && !r.notes.iter().any(|n| n.contains("decimal")), "{q}");
        }
        // Waves that nearly cancel: Sqrt[Pi] E^-25, with no digits that are not known
        let v = ask("NIntegrate[Exp[-x^2] Cos[10 x],{x,-Infinity,Infinity}]").result.and_then(|v| v.as_real()).unwrap();
        assert!((v / 2.4615739584615114e-11 - 1.0).abs() < 1e-3 && v.to_string().len() < 23, "{v}");
        // Only numbers have a value there, and still it is a curve
        for q in ["Plot[x[t]/.NDSolve[{x'[t]==-x[t],x[0]==1},x,{t,0,3}],{t,0,3}]", "f[x_?NumericQ]:=FindRoot[y^3+y==x,{y,1}][[1,2]];Plot[f[x],{x,0,3}]", "Plot[Abs[1/(1-w^2+0.2 I w)],{w,0,3}]", "Plot[Abs[Gamma[1/2+I x]],{x,0,3}]"] {
            assert_eq!(ask(q).value.and_then(|v| v.head_name().map(String::from)).as_deref(), Some("Graphics"), "{q}");
        }
    });
}
/// What a law says of powers must be what its density says; the numbers must scatter as it does.
#[test]
fn laws_with_powers_and_random_numbers() {
    on_big_stack(|| {
        let mut s = quod_bridge::session();
        for (law, density, from, powers) in [
            ("LogNormalDistribution[0,1/2]", "Exp[-Log[x]^2/(2/4)]/(Sqrt[2 Pi] x/2)", "0", 4),
            ("WeibullDistribution[2,3]", "2/3 (x/3) Exp[-(x/3)^2]", "0", 4),
            ("RayleighDistribution[2]", "x/4 Exp[-x^2/8]", "0", 4),
            ("LaplaceDistribution[1,1/2]", "Exp[-2 Abs[x-1]]", "-Infinity", 4),
            ("LogisticDistribution[1,1/3]", "3 Exp[-3 Abs[x-1]]/(1+Exp[-3 Abs[x-1]])^2", "-Infinity", 4),
            ("ParetoDistribution[2,6]", "6 2^6/x^7", "2", 3),
            ("FRatioDistribution[4,14]", "PDF[FRatioDistribution[4,14],x]", "0", 3),
        ] {
            for k in 1..=powers {
                let q = format!("Abs[N[Expectation[x^{k},Distributed[x,{law}]]]/(NIntegrate[x^{k} {density},{{x,{from},1}}]+NIntegrate[x^{k} {density},{{x,1,Infinity}}])-1]<10^-6");
                let q = if from == "2" { q.replace(",1}]+NIntegrate", ",3}]+NIntegrate").replace("{x,1,", "{x,3,") } else { q };
                assert_eq!(reply(&mut s, &q).unwrap_or_else(|m| panic!("{q}: {m}")).value.unwrap().to_string(), "True", "{q}");
            }
            let q = format!("SeedRandom[5];v=RandomVariate[{law},20000];Table[c=Quantile[{law},q/4.];Abs[Length[Select[v,#<=c&]]/20000.-q/4]<0.015,{{q,3}}]");
            assert_eq!(reply(&mut s, &q).unwrap_or_else(|m| panic!("{q}: {m}")).value.unwrap().to_string(), "{True, True, True}", "{q}");
        }
        for (q, want) in [
            ("v=RandomVariate[CauchyDistribution[1,2],20000];Abs[Length[Select[v,#<=3&]]/20000.-3/4]<0.015", "True"),
            ("v=RandomVariate[NegativeBinomialDistribution[4,1/3],40000];Abs[Mean[v]-8.]<0.15&&Abs[Variance[v]-24.]<1.5", "True"),
            ("Expectation[x^2,Distributed[x,NegativeBinomialDistribution[4,1/3]]]", "88"),
            ("Expectation[x,Distributed[x,LogNormalDistribution[0,1]]]", "Sqrt[E]"),
            ("Expectation[x,Distributed[x,CauchyDistribution[0,1]]]", "The expected value does not exist: the integral with the power 1 diverges"),
            ("Expectation[x^3,Distributed[x,ParetoDistribution[1,3]]]", "The expected value does not exist: the integral with the power 3 diverges"),
        ] {
            let got = match reply(&mut s, q) { Ok(r) => r.value.map_or(r.words.unwrap_or_default(), |v| v.to_string()), Err(m) => m };
            assert_eq!(got, want, "{q}");
        }
    });
}
#[test]
fn best_points_under_conditions() {
    on_big_stack(|| {
        let mut s = quod_bridge::session();
        // f, conditions, the best value: linear, on a circle, a product, Rosenbrock's valley, whole numbers
        for (q, want) in [
            ("NMaximize[{3x+4y,x+2y<=14,3x-y>=0,x-y<=2},{x,y}]", 34.0),
            ("NMinimize[{(x-1)^2+(y-2)^2,x^2+y^2<=1},{x,y}]", 6.0 - 2.0 * 5f64.sqrt()),
            ("NMaximize[{x y z,x+y+z==3,x>0,y>0,z>0},{x,y,z}]", 1.0),
            ("NMinimize[{100(y-x^2)^2+(1-x)^2,x^2+y^2<=2},{x,y}]", 0.0),
            ("NMinimize[{x[1]^2+x[2]^2,x[1]+x[2]>=1},{x[1],x[2]}]", 0.5),
            ("NMinimize[{(x-7/2)^2+(y-1/3)^2,Element[{x,y},Integers],0<=x<=10,0<=y<=10},{x,y}]", 13.0 / 36.0),
            ("FindMaximum[{Sum[-p[i] Log[p[i]],{i,3}],p[1]+p[2]+p[3]==1},{{p[1],.2},{p[2],.3},{p[3],.4}}]", 3f64.ln()),
        ] {
            let v = reply(&mut s, q).unwrap_or_else(|m| panic!("{q}: {m}")).value.unwrap();
            let got = v.args()[0].as_real().unwrap_or_else(|| panic!("{q}: {v}"));
            assert!((got - want).abs() < 1e-8, "{q}: {v}");
        }
        for (q, want) in [("NMinimize[{-x,x+y<=1},{x,y}]", "no best value"), ("NMinimize[{x+y,x^2+y^2==-1},{x,y}]", "No point was found")] {
            let said = reply(&mut s, q).map_or_else(|m| m, |r| r.words.unwrap_or_default());
            assert!(said.contains(want), "{q}: {said}");
        }
    });
}
#[test]
fn units_by_their_names() {
    on_big_stack(|| {
        for (q, want) in [
            ("Quantity[5,\"Kilonewtons\"/\"Meters\"]", "Quantity[5, \"kN/m\"]"),
            ("Quantity[9,\"Meters\"/\"Seconds\"^2]", "Quantity[9, \"m/s^2\"]"),
            ("Quantity[9,\"MetersPerSecondSquared\"]", "Quantity[9, \"m/s^2\"]"),
            ("Quantity[2,\"SquareKilometers\"]", "Quantity[2, \"km^2\"]"),
            ("Quantity[2,\"DegreesCelsius\"]", "Quantity[2, \"°C\"]"),
            ("Quantity[2,\"KilowattHours\"]", "Quantity[2, \"kWh\"]"),
            ("Quantity[2,\"PoundsForce\"/\"Inches\"^2]", "Quantity[2, \"lbf/in^2\"]"),
            ("Quantity[3,\"Days\"]", "Quantity[3, \"days\"]"),
            ("Quantity[3,\"Sheep\"]", "Quantity[3, \"Sheep\"]"),
            ("Quantity[3,\"MHz\"]", "Quantity[3, \"MHz\"]"),
            ("Quantity[3,\"Volts\"*\"Amperes\"]", "Quantity[3, \"A*V\"]"),
            ("UnitConvert[Quantity[21.,\"N\"],\"Kilonewtons\"]", "Quantity[0.021, \"kN\"]"),
            ("UnitConvert[Quantity[25.,\"DegreesCelsius\"],\"Kelvins\"]", "Quantity[298.15, \"K\"]"),
            ("UnitConvert[Quantity[1,\"Joules\"],\"Kilowatts\" \"Hours\"]", "Quantity[1/3600000, \"h*kW\"]"),
            ("UnitConvert[Quantity[1.5,\"m\"],\"s\"]", "These two units do not measure the same"),
        ] {
            let got = match reply(&mut quod_bridge::session(), q) { Ok(r) => r.value.map_or(String::new(), |v| v.to_string()), Err(m) => m };
            assert_eq!(got, want, "{q}");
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
#[test]
fn conditions_about_numbers_are_not_said() {
    let e = |s: &str| quod_expr::parse(s).unwrap();
    let all = [e("10.5!=0"), e("Quantity[4,\"m\"]!=0"), e("x!=0"), e("0.!=0")];
    let said: Vec<String> = quod_bridge::reply::grouped(&all).iter().map(|c| c.to_string()).collect();
    assert_eq!(said, ["x != 0", "0. != 0"]);
}
