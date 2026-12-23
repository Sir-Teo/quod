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
/// Searches for patterns, and functions that look through large expressions.
const SEARCHES: &[&str] = &[
    "While[True,MatchQ[Range[30],{a___,b___,c___,d___,e___,q_,q_}]]",
    "SetAttributes[f,Orderless];f[a___,b___,c___,x_,x_]:=1;f@@Range[200]",
    "SetAttributes[f,{Flat,Orderless}];f[x_,y_,z_,x_]:=1;f@@Range[200]",
    "SetAttributes[f,Flat];f[x_,y_,z_,x_]:=1;f@@Range[300]",
    "MatchQ[Range[60],{OrderlessPatternSequence[a__,b__,c__],x_,x_}]",
    "MatchQ[Range[3000],{(x_|y_)..,1}]",
    "MatchQ[Range[300],{Longest[a___],Shortest[b___],c:Repeated[_,{2,5}],a___}]",
    "l=Range[300000];While[True,{Cases[l,_?EvenQ],Count[l,x_/;x>3],Position[l,_Symbol],DeleteCases[l,_Integer],FreeQ[l,q],MemberQ[l,q],FirstCase[l,q],FirstPosition[l,q]}]",
    "l=Table[a[i]->i,{i,30000}];While[True,{Table[a[i],{i,3000}]/.Dispatch[l],Replace[Table[a[i],{i,3000}],l,{1}]}]",
    "l=Table[a[i,x_]->x,{i,3000}];While[True,Table[a[i,i],{i,3000}]/.l]",
    "Range[300000]//.n_Integer:>n+1",
    "x//.x->g[x]",
    "Range[100000]//.{a___,b_,c___,d_,e___}/;b>d:>{a,d,c,b,e}",
    "ReplaceList[Range[3000],{a___,b___,c___}->{b}]",
    "MatchQ[Table[i->i,{i,3000}],KeyValuePattern[{0->_,_->_}]]",
    "Attributes[h]={Flat,Orderless,OneIdentity};h[a_.,b_.,c_.,a_]:=1;h@@Range[100]",
    "t=Nest[g[#,#]&,x,40];While[True,Cases[t,_g,Infinity]]",
    "t=Nest[g[#,1]&,x,100000];While[True,{Position[t,x],Replace[t,x->y,Infinity]}]",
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
    "f[g[x_]]^=x;f[g[x_]]^:=x+1;g/:h[g[x_]]:=x;g/:h[g[x_]]=x+1;While[True,h[g[f[g[1]]]]]",
    "Do[f[i][x_]=i,{i,100000}]",
    "i=0;While[True,i++;++i;i--;--i;i+=2;i-=1;i*=2;i/=2]",
    "For[i=0,i>-1,i++,Which[i<0,1,i>=0,2];Switch[i,-1,a,_Symbol,b,_,c]]",
    "While[True,Product[i,{i,1000},{j,3}]]",
    "Table[i+j+k,{i,1000},{j,i},{k,j}]",
    "While[True,{Check[1/0,2],Quiet[1/0],Identity[3],Composition[Identity,Head][x],RightComposition[Head,AtomQ][x],UnsameQ[a,b],TrueQ[a],Head[a],AtomQ[a]}]",
    "While[True,x=1;Clear[x];x=2;ClearAll[x];x=3;Remove[x];x=4;x=.;f[1]=2;f[1]=.;g/:f[g]=2;g/:f[g]=.]",
    "While[True,SetAttributes[f,Flat];Attributes[f];ClearAttributes[f,Flat];Protect[f];Unprotect[f]]",
    "Do[f[i]=i;f[i][1]=i;g/:f[g[i]]=i,{i,3000}];v=1;While[True,{OwnValues[v],DownValues[f],SubValues[f],UpValues[g],ValueQ[f[2]]}]",
    "Options[f]=Table[a[i]->i,{i,3000}];f[OptionsPattern[]]:=OptionValue[a[7]];While[True,f[];Options[f];SetOptions[f,a[1]->2];FilterRules[{a[1]->2},Options[f]]]",
    "Default[f]=3;f[x_.]:=x;f::a=\"no\";While[True,{f[],Default[f],f::a,MessageName[f,\"b\"],Message[f::a,1]}]",
    "While[True,Catch[Throw[1,a],a];Do[Return[1,Do],{i,3}]]",
    "While[True,PrimeQ[2^607-1]]",
    "While[True,Clear[\"zz*\"]]",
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
fn searches() {
    all(SEARCHES);
}
#[test]
fn programs() {
    all(PROGRAMS);
}
#[test]
fn every_function_is_tried() {
    let mut seen = std::collections::HashSet::new();
    for l in [NUMBERS, LISTS, SEARCHES, PROGRAMS].concat() {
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
