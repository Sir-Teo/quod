//! Inputs written to break the crate. The values in `adversary.tsv` were compared with an
//! independent evaluation by mpmath or SymPy at several points; verdicts on convergence and
//! impulses were checked by hand. The tests below fix single
//! answers that used to be wrong, too confident, or endless.
//! Columns: call, status, value, conditions.
use quod_expr::parse;
use quod_sums::{call, Outcome, Status};

fn ask(s: &str) -> Outcome {
    call(&parse(s).unwrap_or_else(|e| panic!("{s}: {e:?}"))).unwrap()
}
fn line(o: &Outcome) -> (String, String) {
    let c: Vec<String> = o.conditions.iter().map(|c| c.to_string()).collect();
    (o.value.as_ref().map_or("-".into(), |v| v.to_string()), c.join(" ; "))
}
fn part(i: usize) {
    let mut bad = vec![];
    for l in include_str!("adversary.tsv").lines().skip(i).step_by(2) {
        let c: Vec<&str> = l.split('\t').collect();
        let o = ask(c[0]);
        let (v, w) = line(&o);
        let s = format!("{:?}", o.status);
        if (s.as_str(), v.as_str(), w.as_str()) != (c[1], c[2], c[3]) {
            bad.push(format!("{}\n  was {} {} {}\n  now {s} {v} {w}", c[0], c[1], c[2], c[3]));
        }
    }
    assert!(bad.is_empty(), "{} changed\n{}", bad.len(), bad.join("\n"));
}
#[test]
fn rows_1() {
    part(0);
}
#[test]
fn rows_2() {
    part(1);
}
/// An answer may not reach past the point where a formula changes its branch.
#[test]
fn branches() {
    for (s, value, when) in [
        ("ProveHolonomic[Sqrt[x^2]==x,x]", "True", "x > 0"),
        ("ProveHolonomic[Log[x^2]==2Log[x],x]", "True", "x > 0"),
        ("ProveHolonomic[ArcTan[x]+ArcTan[1/x]==Pi/2,x]", "True", "x > 0"),
        ("ProveHolonomic[ArcTan[2x/(1-x^2)]==2ArcTan[x],x]", "True", "x > -1 ; x < 1"),
        ("ProveHolonomic[Sin[x]^2+Cos[x]^2==1,x]", "True", ""),
        ("HolonomicN[ArcTan[1/x],x->-1,20]", "-0.78539816339744830962", ""),
        ("HolonomicN[Sqrt[x^2],x->-2,5]", "2.0000", ""),
        ("HolonomicN[1/(1-x),x->2,5]", "-1.0000", ""),
    ] {
        let o = ask(s);
        assert_eq!(line(&o), (value.into(), when.into()), "{s}: {}", o.reason);
    }
    // both ends are found by a search, just inside 1/Sqrt[2]
    let o = ask("ProveHolonomic[ArcSin[2x Sqrt[1-x^2]]==2ArcSin[x],x]");
    assert_eq!(o.conditions.len(), 2, "{:?}", line(&o));
    // the series at 0 does not know the function beyond its singular point
    for s in ["HolonomicN[Log[x],x->-2,20]", "HolonomicN[EllipticK[x],x->2,20]", "HolonomicN[x^(1/3),x->-8,20]"] {
        assert_eq!(ask(s).status, Status::Refused, "{s}");
    }
    let o = ask("PowerSeries[ArcTan[1/x],x,n]");
    assert!(o.value.is_none() || o.notes.iter().any(|n| n.contains("< 1.000000") && n.contains("branch")), "{:?}", o.notes);
}
/// A sum whose terms are infinite somewhere says so, or names the condition.
#[test]
fn terms_must_exist() {
    for (s, when) in [
        ("Sum[1/(k-x),{k,1,n}]", "x <= 0 || NotElement[x, Integers]"),
        ("Sum[x^k,{k,0,n}]", "x != 1"),
        ("Sum[1/(a k+b)^2,{k,0,Infinity}]", "NotElement[-b/a, Integers]"),
        ("Sum[Pochhammer[a,k]/k!,{k,0,n}]", "a + n >= 0 || NotElement[a, Integers]"),
        ("ProveSum[Sum[x^k,{k,0,n}]==(1-x^(n+1))/(1-x),n]", "x != 1"),
        ("RSolve[{a[n+1]==r a[n]+c,a[0]==p},a[n],n]", "r != 1"),
        ("FourierSeries[Cos[a t],{t,-Pi,Pi},n]", "NotElement[a, Integers]"),
        ("InverseLaplaceTransform[Exp[-a Sqrt[s]]/s,s,t]", "a > 0"),
    ] {
        let o = ask(s);
        assert!(line(&o).1.contains(when), "{s}: {:?}", line(&o));
    }
    for s in ["Sum[1/(k^2-4),{k,1,Infinity}]", "Sum[1/k^2,{k,-3,3}]", "Sum[1/(k-3),{k,1,n}]"] {
        let o = ask(s);
        assert!(o.status == Status::Refused || line(&o).1.contains('n'), "{s}: {:?}", line(&o));
    }
}
/// Starting values are used or refused, never dropped in silence.
#[test]
fn starting_values() {
    let o = ask("RSolve[{a[n+1]==0,a[0]==5},a[n],n]");
    assert_eq!(line(&o), ("0".into(), "n >= 1".into()));
    for s in ["RSolve[{a[n]==3,a[0]==4},a[n],n]", "RSolve[{a[n+1]==2a[n],a[1/2]==1},a[n],n]", "RSolve[{a[n+2]==a[n+1],a[0]==1,a[1]==5,a[2]==6},a[n],n]", "LaplaceSolve[{y'[t]==1,y[0]==0,y[0]==1},y[t],t]"] {
        assert_eq!(ask(s).status, Status::Refused, "{s}");
    }
}
/// `False` is claimed as exact only when fractions or enclosures show the difference.
#[test]
fn refutations() {
    for s in ["ProveSum[Sum[10^20+k-k,{k,1,n}]==n 10^20+1/10^20,n]", "ProveSum[Sum[Sqrt[k],{k,1,n}]==2/3 n^(3/2),n]", "ProveSum[Sum[Binomial[n,k],{k,0,n}]==2^n+n(n-1)(n-2)(n-3)(n-4)(n-5)(n-6),n]"] {
        let o = ask(s);
        assert_eq!((o.status, line(&o).0.as_str()), (Status::Exact, "False"), "{s}");
    }
    for s in ["ProveSum[Sum[Fibonacci[k]^2,{k,1,n}]==Fibonacci[n]Fibonacci[n+1],n]", "ProveSum[Sum[k HarmonicNumber[k],{k,1,n}]==n(n+1)/2 HarmonicNumber[n]-n(n-1)/4,n]"] {
        let o = ask(s);
        assert_eq!((o.status, line(&o).0.as_str()), (Status::Exact, "True"), "{s}");
    }
}
/// Notes may not claim an ordinary integral where there is none.
#[test]
fn distributions_are_named() {
    for s in ["FourierTransform[Abs[t],t,w]", "FourierTransform[Sign[t],t,w]", "FourierTransform[t^2,t,w]", "FourierTransform[Cos[3t],t,w]"] {
        assert!(ask(s).reason.contains("distributions"), "{s}");
    }
    assert!(ask("FourierTransform[1/t^2,t,w]").notes.iter().any(|n| n.contains("finite part")));
    assert!(ask("FourierTransform[1/t,t,w]").notes.iter().any(|n| n.contains("principal value")));
    assert!(ask("FourierSeries[Sin[t]^2,{t,-Pi,Pi},n]").notes.iter().any(|n| n.contains("a_2 = -1/2")));
}
/// Each of these once ran for minutes or used up the memory.
#[test]
fn large_requests_end() {
    for s in ["Sum[Binomial[n,1000 k],{k,0,n}]", "Sum[k^1000/2^k,{k,1,Infinity}]", "Sum[k^50 x^k,{k,0,n}]", "HolonomicN[Exp[x],x->10^6,20]", "HolonomicN[AiryAi[x],x->1000,20]"] {
        let o = ask(s);
        assert_eq!(o.status, Status::Refused, "{s}: {:?}", line(&o));
    }
}
