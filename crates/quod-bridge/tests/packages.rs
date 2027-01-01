//! Transforms, recurrences, least values, integrals, differential equations and matrices, compared with mpmath: see
//! scripts/mpmath-cases.py. And what these functions say about their answers.
use quod_expr::Expr;
use quod_kernel::{Grade, Kernel, Record, Registry};
use quod_num::work::Limits;
use std::sync::{Arc, LazyLock};

static TABLE: LazyLock<Arc<Registry>> = LazyLock::new(|| quod_bridge::registry(&[]).unwrap());

fn ask(k: &mut Kernel, q: &str) -> Record {
    k.answer(&quod_expr::parse(q).unwrap_or_else(|e| panic!("{q}: {}", e.msg)), Limits { bytes: Some(1 << 30), ..Default::default() })
}
/// The numbers in it, real and imaginary parts one after the other.
fn numbers(k: &mut Kernel, e: &Expr, out: &mut Vec<f64>) -> Result<(), String> {
    if e.is_list() {
        return (0..e.len()).try_for_each(|i| numbers(k, &e.at(i).unwrap(), out));
    }
    for part in ["Re", "Im"] {
        let v = k.eval(&Expr::fn1(quod_expr::Sym::new("N"), Expr::call(part, vec![e.clone()]))).map_err(|r| r.text)?;
        out.push(v.expr().as_real().or(v.expr().as_i64().map(|n| n as f64)).ok_or(format!("{} is no number", e.text(200).0))?);
    }
    Ok(())
}
#[test]
fn as_mpmath_has_it() {
    compare(include_str!("packages.tsv"), false);
}
#[test]
fn as_sympy_has_it() {
    compare(include_str!("fields.tsv"), false);
}
/// Differential equations, functions of matrices, integrals, limits, sums, minima and numerics: scripts/depth-cases.py.
#[test]
fn as_scipy_has_it() {
    compare(include_str!("depth.tsv"), true);
}
fn compare(table: &'static str, exact: bool) {
    std::thread::Builder::new().stack_size(1 << 28).spawn(move || {
        let mut bad = vec![];
        let started = std::time::Instant::now();
        for l in table.lines().filter(|l| !l.starts_with('#')) {
            let [q, want, near] = l.split('\t').collect::<Vec<_>>()[..] else { panic!("{l}") };
            let mut k = Kernel::new(TABLE.clone());
            let near: f64 = near.parse().unwrap();
            let r = ask(&mut k, q);
            let said = r.show();
            let (mut x, mut y) = (vec![], vec![]);
            // An integral has a formula here, not the decimals of a quadrature
            if exact && q.contains("Integrate[") && !q.contains("NIntegrate") && r.value().is_ok_and(|v| v.flags() & quod_expr::flag::INEXACT != 0) {
                bad.push(format!("{q} is given as {said} only"));
            }
            let seen = r.value().map_err(|r| r.text.clone()).cloned().and_then(|v| numbers(&mut k, &v, &mut x));
            let w = ask(&mut k, want).value().unwrap().clone();
            numbers(&mut k, &w, &mut y).unwrap();
            let size = y.iter().fold(1e-3f64, |m, y| m.max(y.abs()));
            if seen.is_err() || x.len() != y.len() || x.iter().zip(&y).any(|(x, y)| (x - y).abs() > near * size) {
                bad.push(format!("{q}\n   want {want}\n   got  {said} {}", seen.err().unwrap_or_default()));
            }
        }
        println!("{:?}", started.elapsed());
        assert!(bad.is_empty(), "\n{}", bad.join("\n"));
    }).unwrap().join().unwrap();
}
/// The value or the refusal, the conditions, and the grade.
fn all(t: &[(&str, &str, &str, Grade)]) {
    let bad: Vec<String> = t.iter().filter_map(|(q, value, conds, grade)| {
        let r = ask(&mut Kernel::new(TABLE.clone()), q);
        let got = r.value().map_or_else(|e| e.text.clone(), |v| v.to_string());
        let c = r.conditions().iter().map(|c| c.pred.to_string()).collect::<Vec<_>>().join(", ");
        ((&got[..], &c[..], r.grade()) != (*value, *conds, *grade)).then(|| format!("{q}\n   want {value} if {conds} {grade:?}\n   got  {got} if {c} {:?}", r.grade()))
    }).collect();
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}
#[test]
fn integrals_to_infinity_say_when_they_hold() {
    use Grade::*;
    all(&[
        ("Integrate[Exp[-a x],{x,0,Infinity}]", "1/a", "a > 0", Certified),
        ("Integrate[Exp[a x],{x,0,Infinity}]", "-1/a", "a < 0", Certified),
        // Where it diverges there is no formula.
        ("Assuming[a<0,Integrate[Exp[-a x],{x,0,Infinity}]]", "Integrate[E^(-a*x), {x, 0, Infinity}]", "", NoClaim),
        ("Integrate[Exp[-a x^2+b x],{x,-Infinity,Infinity}]", "Sqrt[Pi]*E^(b^2/(4*a))/Sqrt[a]", "a > 0", Certified),
        ("Integrate[1/(x^2+a^2),{x,0,Infinity}]", "Pi/(2*Abs[a])", "a != 0", Certified),
        // Found by residues, and then added up.
        ("Integrate[Cos[x]/(1+x^2),{x,-Infinity,Infinity}]", "Pi/E", "", Checked),
        ("Integrate[Cos[a x]/(b^2+x^2)^2,{x,-Infinity,Infinity}]/.b->2", "Pi*(4*Abs[a] + 2)*E^(-2*Abs[a])/32", "", Checked),
        ("Integrate[Sin[x]^2/x^2,{x,-Infinity,Infinity}]", "Pi", "", Checked),
        ("Integrate[1/x^a,{x,1,Infinity}]", "-1/(1 - a)", "a > 1", Checked),
        ("Integrate[1/x,{x,1,Infinity}]", "This integral diverges: the area grows without bound", "", NoClaim),
    ]);
}
#[test]
fn least_values_and_statements() {
    use Grade::*;
    all(&[
        ("Minimize[x^2-2x,x]", "{-1, {x -> 1}}", "", Certified),
        ("Minimize[x,x]", "{-Infinity, {}}", "", Certified),
        ("Maximize[{x,x<1},x]", "{1, {}}", "", Certified),
        ("Minimize[{x^2,x>1&&x<0},x]", "{Infinity, {}}", "", Certified),
        ("Minimize[{x,x^2+1>0&&x>3},x]", "{3, {}}", "", Certified),
        ("Resolve[ForAll[x,x^2+1>0]]", "True", "", Certified),
        ("Resolve[ForAll[x,x^2>0]]", "False", "", Certified),
        ("Resolve[Exists[x,x^2==2&&x<0]]", "True", "", Certified),
        ("x=5;Resolve[ForAll[x,x^2>=0]]", "x has a value already, or is no name, so a statement cannot speak about all or some of its values", "", NoClaim),
        ("FindInstance[x^2<0,x]", "{}", "", Certified),
        ("FindInstance[x^2+y^2==3,{x,y},Integers]", "{}", "", Certified),
        ("Reduce[x^2>4,x]", "x < -2 || x > 2", "", Certified),
    ]);
}
#[test]
fn decimals_are_never_called_certain_without_a_reason() {
    use Grade::*;
    all(&[
        ("NIntegrate[1/x,{x,0,1}]", "This integral diverges: the integrand blows up near x = 0", "", NoClaim),
        ("NIntegrate[1/x,{x,-1,1}]", "This integral diverges: the integrand blows up near x = 0", "", NoClaim),
        ("LinearProgramming[{-1,-1},{{1,1}},{1}]", "There is no least value: it can be made as small as one likes", "", NoClaim),
        ("LinearProgramming[{1,1},{{1,1},{-1,-1}},{3,-1}]", "No point satisfies all conditions", "", NoClaim),
        ("Interpolation[{1,4,9,16}][5/2]", "25/4", "", Exact),
        ("FindSequenceFunction[{1,4,9,16,25},n]", "n^2", "", Unverified),
        ("MatrixExp[{{0,1},{-1,0}}]", "{{Cos[1], Sin[1]}, {-Sin[1], Cos[1]}}", "", Exact),
    ]);
    let r = ask(&mut Kernel::new(TABLE.clone()), "NDSolve[{y'[x]==y[x]^2,y[0]==1},y,{x,0,2}]");
    // The solution ends at x = 1, and the answer says so.
    assert!(r.notes()[0].starts_with("Only up to x = 0.99999"), "{:?}", r.notes());
    for q in ["FindMinimum[(x-1)^2+Sin[x],{x,0}]", "NMinimize[Sin[10x]+x^2,x]", "Fit[{1,3,2,5},{1,x},x]", "SingularValueList[{{1.,2.},{3.,4.}}]", "MatrixExp[{{1.,2.},{3.,4.}}]", "Fourier[{1,2,3}]"] {
        let g = ask(&mut Kernel::new(TABLE.clone()), q).grade();
        assert!(matches!(g, Checked | Certified) && (g == Checked || q.starts_with("FindMinimum")), "{q}: {g:?}");
    }
}
/// These crates had clocks of their own once. Now the limits of a question reach into them.
#[test]
fn the_limits_of_a_question_hold_for_all_packages() {
    let mut bad = vec![];
    for q in [
        "Resolve[ForAll[{x,y,z},Exists[{u,v},x u^3+y v^3+z u v+x y z>0&&u^2+v^2<x^2+z^4]]]",
        "RSolve[a[n+3]==(n^2+1)a[n+2]+(n^3+7)a[n+1]+(n^5+n+1)a[n],a[n],n]",
        "NIntegrate[Sin[1000000 x]^2 Exp[Sin[x^3]],{x,0,1000}]",
        "NMinimize[Sum[(x[i]-x[i+1]^2)^2+Sin[37 x[i]],{i,12}],Table[x[i],{i,13}]]",
        "NDSolve[{y''[x]==-10^8 y[x],y[0]==1,y'[0]==0},y,{x,0,1000}]",
        "MatrixExp[Table[Sin[i j]+0.,{i,250},{j,250}]]",
        "SingularValueDecomposition[Table[Sin[i j]+0.,{i,250},{j,250}]]",
        "Fourier[Table[Sin[i]+0.,{i,30011}]]",
        "FindFit[Table[{i,Sin[i/7]+0.},{i,4000}],a Sin[b x]+c Cos[d x]+e,{a,b,c,d,e},x]",
        "Factor[Expand[(x^12-2)(x^12-3)(x^12-5)(x^12-7)],Extension->{Sqrt[2],Sqrt[3],Sqrt[5],Sqrt[7]}]",
        "SeriesCoefficient[Tan[Sin[x]],{x,0,1500}]",
        "Integrate[Cos[x]/(x^20+x+1),{x,-Infinity,Infinity}]",
        "Product[(k^12+k+1)/(k^12+k+3),{k,1,Infinity}]",
        "CDF[BinomialDistribution[10^7,1/3],3333333]",
        "Quantile[PoissonDistribution[10^9],1/3]",
        "RandomVariate[GammaDistribution[2,3],10^8]",
        "Minors[Table[1/(i+j+x),{i,16},{j,16}],8]",
        "Expectation[x^3000,Distributed[x,BinomialDistribution[3000,1/3]]]",
        "PositiveDefiniteMatrixQ[Table[1/(i+j+1),{i,300},{j,300}]]",
        "Integrate[Floor[x]^300 x^300,{x,0,b}]",
        "Sum[Max[i,j,k,l],{i,1,n},{j,1,n},{k,1,n},{l,1,n}]",
        "Curl[Table[Nest[Sin[#+x y z]&,x,14],{3}],{x,y,z},\"Spherical\"]",
    ] {
        let start = quod_num::Busy::start();
        let own = start.clone();
        let lim = Limits { bytes: Some(1 << 30), late: Some(Arc::new(move || own.took().as_millis() > 300)), ..Default::default() };
        let r = Kernel::new(TABLE.clone()).answer(&quod_expr::parse(q).unwrap(), lim);
        println!("{:?} {q}: {}", start.took(), r.show().chars().take(100).collect::<String>());
        if start.took().as_millis() > 2000 {
            bad.push(format!("{q} took {:?}: {}", start.took(), r.show().chars().take(200).collect::<String>()));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}
/// A rule passed over because nobody knows whether `x > 0` gives no value to a question about many `x`: either the cases
/// are told apart, or the question is refused.
#[test]
fn an_undecided_rule_is_no_answer_about_a_whole_range() {
    for (q, right) in [("Integrate[f[x],{x,-1,1}]", "1/2"), ("NIntegrate[f[x],{x,-1,1}]", "0.5"), ("Limit[f[x],x->2]", "2"), ("Solve[f[x]==2,x]", "{{x->2}}"), ("Plot[f[x],{x,-1,1}][[0]]", "Graphics"), ("(y[2]/.NDSolve[{y'[x]==f[x],y[0]==1},y,{x,0,2}][[1]])>1.5", "True")] {
        let mut k = Kernel::new(TABLE.clone());
        let _ = ask(&mut k, "f[x_]:=x/;x>0;f[x_]:=0");
        let r = ask(&mut k, q);
        let good = r.value().map_or(true, |v| r.conditions().is_empty() && v.to_string() == quod_expr::parse(right).unwrap().to_string());
        assert!(good, "{q}: {}", r.show());
    }
    all(&[
        ("f[x_]:=x/;x>0;f[x_]:=0;Assuming[x>0,Integrate[f[x],{x,0,1}]]", "1/2", "", Grade::Checked),
        ("f[x_]:=x/;x>0;f[x_]:=0;Sum[f[k],{k,-3,3}]", "6", "", Grade::Exact),
        ("f[x_]:=If[x>0,x,0];Integrate[f[x],{x,-1,1}]", "1/2", "", Grade::Checked),
        ("f[0]=5;f[x_]:=x;Integrate[f[x],{x,0,1}]", "1/2", "", Grade::Certified),
        // This answer is about x itself, so it tells the cases apart, and where they meet there is no slope.
        ("f[x_]:=x/;x>0;f[x_]:=0;D[f[x],x]", "Piecewise[{{1, x > 0}}, 0]", "x != 0", Grade::Checked),
    ]);
}
