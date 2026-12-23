//! Certificates must pass their own check and fail once anything in them is changed.
use quod_expr::{parse, Expr};
use quod_num::Rat;
use quod_sums::holonomic::{self, evaluate, taylor_recurrence};
use quod_sums::prove::{prove_identity, prove_sum, SumProof};
use quod_sums::{call, guess, rf, Status};

fn p(s: &str) -> Expr {
    parse(s).unwrap_or_else(|e| panic!("{s}: {e:?}"))
}
fn ask(s: &str) -> quod_sums::Outcome {
    call(&p(s)).unwrap()
}
fn proof(f: &str, lo: &str, hi: &str) -> SumProof {
    prove_sum(&p(f), &p("k"), &p(lo), &p(hi), &p("n")).unwrap_or_else(|e| panic!("{f}: {e}"))
}

#[test]
fn sum_certificates() {
    for (f, lo, hi) in [
        ("Binomial[n,k]", "0", "n"),
        ("Binomial[n,k]^2", "0", "n"),
        ("Binomial[n,k]^2 Binomial[n+k,k]^2", "0", "n"),
        ("Binomial[a,k] Binomial[b,n-k]", "0", "n"),
        ("(-1)^k Binomial[2n,k]^3", "0", "2n"),
        ("k k!", "1", "n"),
        ("1/Binomial[n,k]", "0", "n"),
        ("Binomial[n-k,k]", "0", "n"),
    ] {
        let q = proof(f, lo, hi);
        assert!(!q.verify().unwrap().is_empty(), "{f}");
        let one = p("1");
        let more = |e: &Expr| quod_sums::util::add(e, &one);
        type Change<'a> = (&'a str, Box<dyn Fn(&mut SumProof) + 'a>);
        let changes: Vec<Change> = vec![
            ("certificate", Box::new(|q| q.certificate = more(&q.certificate))),
            ("recurrence", Box::new(|q| q.recurrence[0] = more(&q.recurrence[0]))),
            ("boundary", Box::new(|q| q.boundary = more(&q.boundary))),
            ("initial", Box::new(|q| q.initial[0] = more(&q.initial[0]))),
            ("summand", Box::new(|q| q.summand = p("k^2+3"))),
            ("range", Box::new(|q| q.hi = p("n-1"))),
        ];
        for (what, change) in changes {
            let mut bad = q.clone();
            change(&mut bad);
            assert!(bad.verify().is_err(), "{f}: a changed {what} was accepted");
        }
        // without a closed form the starting values carry the proof
        let mut bad = q.clone();
        (bad.closed, bad.initial) = (None, vec![]);
        assert!(bad.verify().is_err() || q.recurrence.len() == 1, "{f}: missing starting values were accepted");
        if q.closed.is_some() {
            let mut bad = q.clone();
            bad.closed = Some(more(q.closed.as_ref().unwrap()));
            assert!(bad.verify().is_err(), "{f}: a wrong closed form was accepted");
            bad.closed = Some(quod_sums::util::mul(&p("2"), q.closed.as_ref().unwrap()));
            assert!(bad.verify().is_err(), "{f}: twice the closed form was accepted");
        }
    }
}
#[test]
fn given_identities() {
    let go = |f: &str, hi: &str, claim: &str| prove_identity(&p(f), &p("k"), &p("0"), &p(hi), &p("n"), &p(claim));
    // Vandermonde, Dixon, Chu, Knuth's old sum
    assert!(go("Binomial[n,k]^2", "n", "Binomial[2n,n]").is_ok());
    assert!(go("(-1)^k Binomial[2n,k]^3", "2n", "(-1)^n (3n)!/n!^3").is_ok());
    assert!(go("Binomial[a,k] Binomial[b,n-k]", "n", "Binomial[a+b,n]").is_ok());
    assert!(go("Binomial[2k,k] Binomial[2n-2k,n-k]", "n", "4^n").is_ok());
    assert!(go("Binomial[n,k]^2", "n", "Binomial[2n,n]+n").is_err());
    assert!(go("Binomial[n,k]", "n", "2^n+KroneckerDelta[n,7]").is_err());
    assert!(go("(-1)^k Binomial[2n,k]^3", "2n", "(3n)!/n!^3").is_err());
    // right for n <= 4 only
    let o = ask("ProveSum[Sum[1,{k,1,n}]==n+n(n-1)(n-2)(n-3)(n-4),n]");
    assert_eq!((o.status, o.value.unwrap().to_string()), (Status::Exact, "False".into()));
    assert!(o.reason.contains('5') || o.notes.iter().any(|n| n.contains('5')), "{}", o.reason);
}
#[test]
fn identity_certificates() {
    let x = p("x");
    for (l, r) in [("Sin[x]^2+Cos[x]^2", "1"), ("Sin[2x]", "2 Sin[x] Cos[x]"), ("x BesselJ[0,x]+x BesselJ[2,x]", "2 BesselJ[1,x]"), ("ArcTan[x/Sqrt[1-x^2]]", "ArcSin[x]"), ("Log[x^2]", "2 Log[x]")] {
        let (o, q) = holonomic::prove_identity(&p(l), &p(r), &x);
        assert_eq!(o.value.unwrap().to_string(), "True", "{l}: {}", o.reason);
        let q = q.unwrap();
        q.verify().unwrap();
        let mut bad = q.clone();
        bad.rhs = p("x^40+Cosh[x]");
        assert!(bad.verify().is_err(), "{l}");
        let mut bad = q.clone();
        bad.count = 0;
        assert!(bad.verify().is_err(), "{l}");
        let mut bad = q.clone();
        bad.ode[0] = bad.ode[0].add(&rf::con(1));
        assert!(bad.verify().is_err(), "{l}");
        assert!(taylor_recurrence(&q.ode).need() <= q.count);
    }
    // equal through x^19, different at x^20
    let (o, q) = holonomic::prove_identity(&p("Exp[x]"), &p("Exp[x]+x^20/10^30"), &x);
    assert!(q.is_none());
    assert_eq!((o.status, o.value.unwrap().to_string()), (Status::Exact, "False".into()));
}
#[test]
fn digits() {
    // mpmath 1.3, 60 digits
    for (f, x, d, want) in [
        ("BesselJ[0,x]", (10, 1), 40, "-0.2459357644513483351977608624853287538296"),
        ("Exp[x]", (1, 1), 50, "2.7182818284590452353602874713526624977572470937000"),
        ("ArcTan[x]", (3, 1), 30, "1.24904577239825442582991707728"),
        ("Log[x]", (10, 1), 30, "2.30258509299404568401799145468"),
        ("AiryAi[x]", (1, 1), 30, "0.135292416312881415524147423515"),
    ] {
        let o = evaluate(&p(f), &p("x"), &Rat::frac(x.0, x.1), d);
        assert_eq!((o.status, o.value.unwrap().to_string().as_str()), (Status::Enclosed, want), "{f}");
    }
}
#[test]
fn guesses_say_so() {
    let data = |s: &str| guess::read_data(&p(s)).unwrap();
    let o = guess::find_sequence_function(&data("{1,2,5,14,42,132,429,1430}"), 1, &p("n"));
    assert_eq!(o.status, Status::Estimate);
    assert!(o.reason.contains("guess"));
    // one wrong term at the end must break the pattern
    let o = guess::find_sequence_function(&data("{1,2,5,14,42,132,429,1431}"), 1, &p("n"));
    assert_eq!(o.status, Status::Refused, "{:?}", o.value);
    let r = guess::find_recurrence(&data("{1,1,2,3,5,8,13,21}"), 1).unwrap();
    assert!(r.order() == 2 && r.tested > 0);
    assert!(guess::find_recurrence(&data("{3,1,4,1,5,9,2,6,5,3}"), 1).is_none());
}
#[test]
fn bad_input() {
    for s in [
        "Sum[]", "Sum[1/k]", "Sum[1/k,{k}]", "Sum[1/k,{k,1,2,3,4}]", "Sum[k,{2,1,n}]", "Sum[1/0,{k,1,n}]", "Sum[Indeterminate,{k,1,n}]", "Sum[{1,k},{k,1,n}]", "Sum[k==1,{k,1,n}]", "Sum[0.5^k,{k,0,Infinity}]",
        "Sum[k,{k,1/2,2}]", "Sum[1/(k-n)!,{k,Infinity,1}]", "RSolve[a[n]]", "RSolve[1==1,a[n],n]", "RSolve[{a[n+1]==a[n],a[0]==1,a[0]==2},a[n],n]", "RSolve[a[n+1]==a[n]^2,a[n],n]", "RSolve[a[n+1]==a[n],a[n],2]",
        "LaplaceTransform[t]", "LaplaceTransform[t,t,t]", "LaplaceTransform[s,t,s]", "LaplaceTransform[t,2,s]", "LaplaceTransform[Infinity,t,s]", "InverseLaplaceTransform[1/s,s,s]", "InverseLaplaceTransform[1/(s-s),s,t]",
        "FourierTransform[Exp[t],t,w]", "FourierTransform[t,t,w,3]", "FourierTransform[t,t,w,FourierParameters->{1}]", "FourierSeries[t,{t,1,1},n]", "FourierSeries[t,t,n]", "ZTransform[n!,n,z]", "ZTransform[z,n,z]",
        "LaplaceSolve[y[t]==1,y[t],t]", "LaplaceSolve[{},y[t],t]", "LaplaceSolve[{y'[t]==1,y''[t]==2},y[t],t]", "FindSequenceFunction[{},n]", "FindSequenceFunction[{1,2,x,4,5},n]", "FindSequenceFunction[7,n]",
        "ProveSum[1==1,n]", "ProveSum[Sum[k,{k,1,n}],n]", "ProveHolonomic[x,x]", "ProveHolonomic[Tan[x]==Tan[x],x]", "PowerSeries[BesselJ[x],x,n]", "HolonomicN[Sin[x],x->1,0]", "HolonomicN[Sin[x],x->Pi,20]", "HolonomicN[1/x,x->0,20]",
        "HolonomicN[Exp[x],x->1,1000000000]", "SumConvergence[1/k]", "SumConvergence[Tan[k],k]", "PowerSeries[Sin[x],x+1,n]", "DifferentialEquationOf[x,2]",
    ] {
        let o = ask(s);
        assert_eq!(o.status, Status::Refused, "{s}: {:?}", o.value.map(|v| v.to_string()));
        assert!(o.reason.len() > 8, "{s}");
    }
    assert!(call(&p("Sin[x]")).is_none() && call(&p("x")).is_none());
}
#[test]
fn budgets_end_big_requests() {
    for s in [
        "Sum[Binomial[n,k]^9 Binomial[n+k,k]^9,{k,0,n}]",
        "Sum[1/Product[k+j,{j,1,60}],{k,1,n}]",
        "ProveHolonomic[Sin[x]^9 Cos[2x]^9==AiryAi[x]^5 BesselJ[3,x]^4,x]",
        "InverseLaplaceTransform[1/((s^2+a s+b)^9 (s^2+c s+d)^9),s,t]",
        "RSolve[a[n+9]==x a[n+8]+y a[n+3]+z a[n]+n^9 3^n,a[n],n]",
    ] {
        let o = ask(s);
        assert!(o.status == Status::Refused || o.value.is_some(), "{s}");
    }
}
