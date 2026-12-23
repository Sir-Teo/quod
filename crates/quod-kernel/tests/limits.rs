//! A program ends soon after its time is up, whatever it is doing. Units cannot promise that: only the clock can, and it is
//! asked only by what charges the meter. So every function of the table is run here on something large.
use quod_kernel::{Kind, Registry};
use quod_num::work::Limits;
use std::sync::Arc;
use std::time::{Duration, Instant};

const CLOCK: Duration = Duration::from_millis(150);
/// How much later the end may be. It has to hold on a busy machine and without optimisation.
const LATE: Duration = Duration::from_millis(1000);

fn all(t: &[&str]) {
    let mut bad = vec![];
    for src in t {
        let mut k = quod_kernel::session();
        for l in src.split('\n') {
            let e = quod_expr::parse(l).unwrap_or_else(|e| panic!("{l}: {}", e.msg));
            let start = Instant::now();
            let lim = Limits { bytes: Some(1 << 30), late: Some(Arc::new(move || start.elapsed() > CLOCK)), ..Default::default() };
            let r = k.answer(&e, lim);
            // Writing the result down is not part of the evaluation, but a person waits for it too.
            r.show();
            let t = start.elapsed();
            if t > CLOCK + LATE {
                bad.push(format!("{l}: {t:?}"));
            }
            if let Err(r) = r.value() {
                assert_eq!(r.kind, Kind::Budget, "{l}: {}", r.text);
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}
const NUMBERS: &[&str] = &[
    "s=0;Do[s=s+a[i],{i,30000}]",
    "s=1;Do[s=s*a[i],{i,30000}]",
    "f[x_]:=f[x+x*a];f[1]",
    "s=0;Do[s=s+1/i^30,{i,300000}]",
    "x=3;While[True,x=x*x-1]",
    "x=3^200001;While[True,{Sqrt[x^2+1],x>x+1,Abs[-x],EvenQ[x]}]",
    "x=2^300000;While[True,x=(x+1)/(x-1)]",
    "3^3000000",
    "1/3^3000000+x",
    "x=3^1000000;y=2^900000+1;While[True,{x/y,Sqrt[x],x/y>1/3}]",
    "x=1.5;While[True,x=Sin[x]+Cos[x]+Exp[-x^2]+Log[2+x^2]-Subtract[x,1]/Divide[x,3]+Minus[x]]",
    "l=Table[i+0.5,{i,30000}];While[True,Sqrt[l*l]]",
    "p=1;Do[p=p*(x+i),{i,30000}];While[True,p/.x->1]",
    "t=x;While[True,t=(t+1)^2;Integrate[t,x]]",
    "t=x+y;While[True,t=(t+x)*(t+z);Simplify[(t-1)/(t+1)]]",
    "t=0;Do[t=t+a[i],{i,1000}];While[True,Simplify[t/x]]",
    "x=3^20001;While[True,{Mod[x^2,x+7],Quotient[x^3,x-1],GCD[x+1,x^2-1],LCM[x,x+2],Floor[x/7],Ceiling[x/7],Round[x/7],IntegerPart[x/7],FractionalPart[x/7]}]",
    "n=10^30;While[True,n=n+1;{PrimeQ[n^3+2],OddQ[n],IntegerQ[n/3],NumberQ[n],NumericQ[Sqrt[n]]}]",
    "n=1;While[True,n=2*n;{N[Pi,n],N[Sin[1]+ArcTan[2]+Gamma[1/3],n]}]",
    "t=1;While[True,t=t+Sqrt[2+t];{N[t,30],Floor[t],Sign[t-3],Max[t,3,Pi],Min[t,E]}]",
    "z=1;While[True,z=(z+I)^2/3;{Re[z],Im[z],Conjugate[z],Arg[z],Abs[z],Surd[-27,3],CubeRoot[z]}]",
    "t=x;While[True,t=t+Pi*n+ArcSin[x]/2;{Sin[t],Cos[t],Tan[t],Cot[t],Sec[t],Csc[t]}]",
    "t=x;While[True,t=t+I*n;{Sinh[t],Cosh[t],Tanh[t],Coth[t],Sech[t],Csch[t]}]",
    "t=x;While[True,t=t^2/2+Sqrt[3];{ArcSin[t],ArcCos[t],ArcTan[t],ArcCot[t],ArcSec[t],ArcCsc[t],ArcTan[t,x]}]",
    "t=x;While[True,t=t^2/2+Sqrt[3];{ArcSinh[t],ArcCosh[t],ArcTanh[t],ArcCoth[t],ArcSech[t],ArcCsch[t]}]",
    "l=Table[i/7,{i,100000}];While[True,{Total[l],Max[l],Min[l]}]",
];
const ALGEBRA: &[&str] = &[
    "n=1;While[True,n=n*2;{Factorial[n],Factorial2[n],Gamma[n/2],Binomial[3*n,n]}]",
    "t=x;While[True,t=t+1/(t+1);{Sign[t],Re[t],Im[t],Conjugate[t],Arg[t],ComplexExpand[Re[(x+I*y)^5*t]],Max[t,x,3],Min[t,x]}]",
    "Expand[(a+b+c+d+e+f)^60]",
    "ExpandAll[Sin[(a+b+c+d)^40]*(a-b)^50]",
    "t=x;While[True,t=1/(t+y)+z/(t-y);{Together[t],Cancel[t],Numerator[t],Denominator[t],Exponent[t,x],PolynomialQ[t,x],Variables[t]}]",
    "p=Expand[(x+y+z+1)^20];While[True,{Collect[p,x],Coefficient[p,x,3],CoefficientList[p,{x,y}],Exponent[p,z],FactorTerms[2*p],Variables[p]}]",
    "n=1;While[True,n=n+1;{p=Expand[(x+y+2)^n],q=Expand[(x-y^2+1)^n]};{PolynomialGCD[p*(x+z),q*(x+z)],PolynomialLCM[p,q],Resultant[p,q,x],Discriminant[p+q,x]}]",
    "n=1;While[True,n=2*n;{p=x^n+3*x+1,q=x^3+7*x+2};{PolynomialQuotient[p,q,x],PolynomialRemainder[p,q,x],PolynomialMod[p,7]}]",
    "n=1;While[True,n=n+1;{TrigExpand[Sin[n*x+y]*Cos[n*y]],TrigReduce[(Sin[x]+Cos[y])^n]}]",
    "t=x;While[True,t=t^2*y^z*(x+1);{PowerExpand[Log[t]+Sqrt[t]],LogExpand[Log[t]],LogCombine[Log[t]+Log[x]+y]}]",
    "Simplify[Expand[(Sin[x]+Cos[x]+a+b)^12]]",
    "FullSimplify[Expand[(Sin[x]+Cos[y]+E^x+Log[z])^6]/(1+Tan[x])]",
    "t=Sin[x];While[True,t=t^2+Cos[2*x]*Log[x+t];{Simplify[t],FullSimplify[t,x>0],LeafCount[t]}]",
    "FullSimplify[Sum[Sqrt[i]*Sin[i*x],{i,60}]]",
    "t=x;While[True,t=Abs[t-1]+Max[t,y];PiecewiseExpand[t]]",
    "t=0;Do[t=Piecewise[{{t+i,a[i]>0}},i],{i,3000}];PiecewiseExpand[t]",
    "While[True,Refine[{Element[(n^2+n)/2,Integers],Mod[n^3,7],(-1)^(n*(n+1))},Element[n,Integers]&&n>3]]",
    "Factor[x^900-1]",
    "Factor[x^300+x^2+1]",
    "Factor[Expand[(x^40+y+1)*(x^30+y^30+z)*(z^10-x+3)]]",
    "p=1;Do[p=p/(x+i^2*y),{i,40}];Apart[p,x]",
    "n=1;While[True,n=n+1;Apart[1/(x^n-1)]]",
    "t=Sin[x];While[True,t=t*Cos[x+y]+Sin[y]^2;{TrigFactor[t],TrigToExp[t],ExpToTrig[E^t],FunctionExpand[Sin[Pi/64]*t+Gamma[x+3]]}]",
    "p=True;Do[p=p&&a[i]+a[i+1]>i,{i,300}];While[True,Refine[Abs[a[1]+a[7]]+Floor[a[3]/2],p]]",
];
const LISTS: &[&str] = &[
    "l=Range[300000];While[True,Length[Map[g,l]]]",
    "l=Range[300000];While[True,Fold[Plus,0,l]]",
    "l=Table[g[i],{i,30000}];While[True,{l===Table[g[i],{i,30000}],l[[1]],l/.x->1,h[l]}]",
    "While[True,Catch[Throw[Range[100000]]]]",
    "Nest[{#,#,1}&,x,10^9]",
    "Table[Table[i,{i,1000}],{j,1000000}]",
    "While[True,Sum[g[i],{i,30000}]]",
    "s={};Do[s={s,x/x},{i,100000}];While[True,s=s/.x->x+1]",
    "s=0;Do[s=s+c[i]/c[i],{i,100000}]",
    "l=Table[a[i]->i,{i,3000}];While[True,Table[a[i],{i,3000}]/.l]",
];
const PROGRAMS: &[&str] = &[
    "Do[f[i,x_]=i,{i,100000}]",
    "f[{a___,b_,c___,d_,e___}]:=1/;b+d==0;f[Range[30000]]",
    "f[x_]:=1/;x>i;s=0;Do[s=s+f[a[i]],{i,30000}]",
    "f[x_,y_]:=f[{x,y},{y,x}];f[1,2]",
    "Do[f[i]=i,{i,3000}];While[True,f[u]]",
    "f[x_]:=2/;x>3;While[True,g[Table[f[u+i],{i,1000}]]]",
    "While[True,With[{y=x},Function[z,z+y]][1];Module[{y=x},y];Block[{y=x},y]]",
    "s=1;While[True,s=If[u>s,s+1,s]]",
    "r=Hold[1];While[True,r=Hold[Evaluate[r]];ReleaseHold[r]]",
    "f[x_]:=Return[g[x]];While[True,f[1]&&f[2]||Not[f[3]]]",
    "While[True,Do[If[i>3,Break[],Continue[]],{i,10}]]",
    "While[True,Assuming[x>0,{Abs[x*y],x+y==1,x+y!=1,x<y,x<=y,x>=y,Element[x*y,Reals],ConditionalExpression[1,y>x]}]]",
    "p=True;Do[p=p&&a[i]>i,{i,3000}];While[True,Assuming[p,Sqrt[a[1]^2]]]",
];
#[test]
fn numbers() {
    all(NUMBERS);
}
#[test]
fn algebra() {
    all(ALGEBRA);
}
#[test]
fn lists() {
    all(LISTS);
}
#[test]
fn programs() {
    all(PROGRAMS);
}
#[test]
fn every_function_is_tried() {
    let mut seen = std::collections::HashSet::new();
    for l in [NUMBERS, ALGEBRA, LISTS, PROGRAMS].concat() {
        quod_expr::parse(l).unwrap().visit(&mut |t| {
            seen.extend(t.head_sym().map(|s| s.name().to_string()));
            true
        });
    }
    let r = Registry::new(&[]).unwrap();
    // Those that are not written yet refuse everything.
    let later = |n: &str| quod_kernel::session().input(&format!("{n}[x]")).unwrap().value().is_err_and(|r| r.kind == Kind::Unsupported);
    let missing: Vec<&str> = r.all().filter(|f| !f.is_inert() && !seen.contains(f.name()) && !later(f.name())).map(|f| f.name()).collect();
    assert!(missing.is_empty(), "nothing here uses {missing:?}");
}
