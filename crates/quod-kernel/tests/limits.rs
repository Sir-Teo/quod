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
    for l in [NUMBERS, LISTS, PROGRAMS].concat() {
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
