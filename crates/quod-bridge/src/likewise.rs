//! Functions that are said in one line with others: people know them by name from elsewhere.
use quod_expr::{sym, Expr};
use quod_kernel::{attr::*, Basis, Cx, Function, Kind, Out, Stop};

/// The formula with the arguments in the places `#1`, `#2`, ...
fn put(s: &str, a: &[Expr]) -> Expr {
    let slot = |t: &Expr| a.get(usize::try_from(t.args_if(sym::SLOT)?.first()?.as_i64()? - 1).ok()?).cloned();
    quod_expr::parse(s).expect("a formula of this file").rebuild_with(&slot, &mut |t| t)
}
fn whole(a: &[Expr], s: &str) -> Result<Out, Stop> {
    Ok(if a[0].as_int().is_some_and(|n| !n.is_zero()) { Out::Eval(put(s, a)) } else { Out::Same })
}
fn lists(cx: &mut Cx, a: &[Expr], name: &str, s: &str) -> Result<Out, Stop> {
    if a[0].is_list() && a[0].len() > 0 {
        return Ok(Out::Eval(put(s, a)));
    }
    if cx.is_open(&a[0]) { Ok(Out::Same) } else { cx.refuse(Kind::Input, format!("{name} needs a list")) }
}
/// SparseArray[rules, sizes, else]: the whole table. The first rule for a place counts, as in `Replace`.
fn sparse(cx: &mut Cx, a: &[Expr]) -> Result<Out, Stop> {
    let no = |cx: &mut Cx, why: &str| cx.refuse(Kind::Input, format!("{why}, such as SparseArray[{{{{1, 1}} -> 2, {{2, 3}} -> 5}}, {{3, 3}}]"));
    let rules = match &a[0] {
        l if l.is_list() && l.at(0).is_none_or(|r| !matches!(r.head_name(), Some("Rule" | "RuleDelayed"))) && a.len() == 1 => return Ok(Out::Done(l.clone())),
        l if l.is_list() => crate::decimals::elements(l).unwrap(),
        r => vec![r.clone()],
    };
    let whole = |e: &Expr| -> Option<Vec<usize>> {
        let v = if e.is_list() { crate::decimals::elements(e)? } else { vec![e.clone()] };
        v.iter().map(|k| k.as_i64().and_then(|k| usize::try_from(k).ok()).filter(|k| *k > 0)).collect()
    };
    // Places by their numbers, and whole diagonals; `None` for a pattern
    let mut fixed: Vec<(Option<Vec<usize>>, bool, Option<Vec<usize>>, Expr)> = vec![];
    for r in &rules {
        let (Some("Rule" | "RuleDelayed"), [at, v]) = (r.head_name(), r.args()) else { return no(cx, "SparseArray needs rules from places to values") };
        fixed.push(match at.args_of("Band") {
            Some([from]) => (whole(from), true, None, v.clone()),
            Some([from, to]) => (whole(from), true, whole(to), v.clone()),
            _ => (whole(at), false, None, v.clone()),
        });
    }
    let sizes = match a.get(1).filter(|s| !s.is_sym("Automatic")) {
        Some(s) => whole(s),
        None => fixed.iter().map(|r| r.0.clone().filter(|_| !r.1)).collect::<Option<Vec<_>>>().filter(|v| v.windows(2).all(|w| w[0].len() == w[1].len()))
            .and_then(|v| v.into_iter().reduce(|a, b| a.iter().zip(&b).map(|(a, b)| *a.max(b)).collect())),
    };
    let Some(sizes) = sizes else { return no(cx, "SparseArray needs the sizes of the table") };
    let count = sizes.iter().try_fold(1usize, |c, k| c.checked_mul(*k)).filter(|c| *c <= 4_000_000);
    let Some(count) = count else { return cx.refuse(Kind::Budget, "This table is too large: every place of it is kept here, also the empty ones") };
    cx.spend(4 * count as u64)?;
    let _room = cx.reserve(16 * count as u64)?;
    let place = |at: &[usize]| (at.len() == sizes.len() && at.iter().zip(&sizes).all(|(k, n)| *k <= *n)).then(|| at.iter().zip(&sizes).fold(0, |s, (k, n)| s * n + k - 1));
    let mut cells: Vec<Option<Expr>> = vec![None; count];
    let mut patterns = vec![];
    for (rule, (at, band, to, v)) in rules.iter().zip(fixed) {
        match at {
            None if band => return no(cx, "Band needs the place where the diagonal starts"),
            None => patterns.push(rule.clone()),
            // What a pattern before it says comes first
            Some(_) if !patterns.is_empty() => patterns.push(if band { return cx.refuse(Kind::Unsupported, "Put the diagonals before the patterns here") } else { rule.clone() }),
            Some(mut at) => {
                let Some(mut k) = place(&at) else { return no(cx, "A place lies outside of the table") };
                let list = band.then(|| crate::decimals::elements(&v)).flatten();
                for j in 0.. {
                    let v = match &list { Some(l) => l.get(j).cloned(), None => Some(v.clone()) };
                    let Some(v) = v else { break };
                    cells[k].get_or_insert(v);
                    at.iter_mut().for_each(|k| *k += 1);
                    let inside = band && to.as_ref().is_none_or(|t| at.iter().zip(t).all(|(k, t)| k <= t));
                    match place(&at).filter(|_| inside) { Some(n) => k = n, None => break }
                }
            }
        }
    }
    let other = a.get(2).cloned().unwrap_or(Expr::from(0));
    if !patterns.is_empty() {
        let mut all = patterns;
        all.push(Expr::fn2(sym::RULE, Expr::call("Blank", vec![]), other.clone()));
        let all = Expr::list(all);
        for (k, c) in cells.iter_mut().enumerate().filter(|c| c.1.is_none()) {
            let mut rest = k;
            let mut at: Vec<Expr> = sizes.iter().rev().map(|n| { let j = rest % n; rest /= n; Expr::from(j as i64 + 1) }).collect();
            at.reverse();
            let at = if at.len() == 1 { at.pop().unwrap() } else { Expr::list(at) };
            *c = Some(cx.value(&Expr::call("Replace", vec![at, all.clone()]))?);
        }
    }
    let mut v: Vec<Expr> = cells.into_iter().map(|c| c.unwrap_or_else(|| other.clone())).collect();
    for n in sizes.iter().skip(1).rev() {
        v = v.chunks(*n).map(|r| Expr::list(r.to_vec())).collect();
    }
    Ok(Out::Eval(Expr::list(v)))
}
const fn f(name: &'static str, usage: &'static str, n: usize) -> Function {
    Function::new(name, usage).args(n, n)
}
pub const FUNCTIONS: &[Function] = &[
    Function::new("SparseArray", "SparseArray[{{i, j} -> v, Band[{1, 2}] -> w}, {n, m}] is the table with these values and 0 elsewhere; it is kept as an ordinary table").args(1, 3).run(Basis::Exact, sparse)
        .examples(&[("SparseArray[{{1,1}->2,{2,3}->5},{2,3}]", "{{2,0,0},{0,0,5}}"), ("SparseArray[{Band[{1,1}]->-2,Band[{1,2}]->1,Band[{2,1}]->1},{3,3}]", "{{-2,1,0},{1,-2,1},{0,1,-2}}"), ("SparseArray[{{i_,i_}->1,{i_,j_}/;Abs[i-j]==1->x},{3,3}]", "{{1,x,0},{x,1,x},{0,x,1}}"), ("SparseArray[{3->a}]", "{0,0,a}")]),
    Function::new("Band", "Band[{i, j}] is the diagonal from this place on, in the rules of SparseArray").args(1, 2),
    f("DSolveValue", "DSolveValue[equations, y[x], x] is the formula itself where DSolve has rules, and with y for y[x] the function", 3).attrs(HOLD_ALL).run(Basis::Exact, |cx, a| {
            // Asked for y and not for y[x]: the function itself, so that its derivatives and values can be taken
            if a[1].as_sym().is_none() {
                return Ok(Out::Eval(put("ReplaceAll[#2,First[DSolve[#1,#2,#3]]]", a)));
            }
            let v = cx.value(&put("ReplaceAll[#2[#3],First[DSolve[#1,#2[#3],#3]]]", a))?;
            Ok(Out::Done(Expr::call("Function", vec![Expr::list(vec![a[2].clone()]), v])))
        })
        .examples(&[("DSolveValue[{y'[x]==y[x],y[0]==1},y[x],x]", "E^x"), ("f=DSolveValue[{y'[x]==y[x],y[0]==1},y,x];{f[2],f'[0]}", "{E^2,1}")]),
    f("NProbability", "NProbability[event, Distributed[x, d]] is Probability in decimals", 2).attrs(HOLD_ALL).run(Basis::Exact, |_, a| Ok(Out::Eval(put("N[Probability[#1,#2]]", a)))).examples(&[("NProbability[x<1/4,Distributed[x,UniformDistribution[{0,1}]]]", "0.25")]),
    f("NExpectation", "NExpectation[f, Distributed[x, d]] is Expectation in decimals", 2).attrs(HOLD_ALL).run(Basis::Exact, |_, a| Ok(Out::Eval(put("N[Expectation[#1,#2]]", a)))).examples(&[("NExpectation[x^2,Distributed[x,PoissonDistribution[1/2]]]", "0.75")]),
    f("NProduct", "NProduct[f, {k, a, b}] is Product in decimals", 2).attrs(HOLD_ALL).run(Basis::Exact, |_, a| Ok(Out::Eval(put("N[Product[#1,#2]]", a)))).examples(&[("NProduct[k/2,{k,1,3}]", "0.75")]),
    f("NArgMin", "NArgMin[f, x], NArgMin[{f, conditions}, {x, y}]: where NMinimize finds the least value", 2).attrs(HOLD_ALL).run(Basis::Exact, |_, a| Ok(Out::Eval(put("ReplaceAll[#2,Last[NMinimize[#1,#2]]]", a)))).examples(&[("NArgMin[{x^2+y,x>=1,y>=2,x+y<=9},{x,y}][[2]]", "2.")]),
    f("NArgMax", "NArgMax[f, x], NArgMax[{f, conditions}, {x, y}]: where NMaximize finds the greatest value", 2).attrs(HOLD_ALL).run(Basis::Exact, |_, a| Ok(Out::Eval(put("ReplaceAll[#2,Last[NMaximize[#1,#2]]]", a)))).examples(&[("NArgMax[{x+y,x<=1,y<=2},{x,y}]", "{1.,2.}")]),
    f("NMinValue", "NMinValue[f, x] is the least value that NMinimize finds", 2).attrs(HOLD_ALL).run(Basis::Exact, |_, a| Ok(Out::Eval(put("Replace[NMinimize[#1,#2],{v_,_}:>v]", a)))).examples(&[("NMinValue[{x^2+1,0<=x<=3},x]", "1.")]),
    f("NMaxValue", "NMaxValue[f, x] is the greatest value that NMaximize finds", 2).attrs(HOLD_ALL).run(Basis::Exact, |_, a| Ok(Out::Eval(put("Replace[NMaximize[#1,#2],{v_,_}:>v]", a)))).examples(&[("NMaxValue[{x(1-x),0<=x<=1},x]", "0.25")]),
    f("FindMinValue", "FindMinValue[f, {x, x0}] is the value of the low point that FindMinimum finds", 2).attrs(HOLD_ALL).run(Basis::Exact, |_, a| Ok(Out::Eval(put("Replace[FindMinimum[#1,#2],{v_,_}:>v]", a)))).examples(&[("Round[FindMinValue[(x-1)^2+2,{x,0}]]", "2")]),
    f("FindMaxValue", "FindMaxValue[f, {x, x0}] is the value of the high point that FindMaximum finds", 2).attrs(HOLD_ALL).run(Basis::Exact, |_, a| Ok(Out::Eval(put("Replace[FindMaximum[#1,#2],{v_,_}:>v]", a)))).examples(&[("Round[FindMaxValue[5-(x-1)^2,{x,0}]]", "5")]),
    f("PrimeNu", "PrimeNu[n] is the number of different primes in n", 1).attrs(LISTABLE).run(Basis::Exact, |_, a| if a[0].is_int(1) { Ok(Out::Done(Expr::from(0))) } else { whole(a, "Length[FactorInteger[Abs[#1]]]") }).examples(&[("PrimeNu[{1,12,30}]", "{0,2,3}")]),
    f("PrimeOmega", "PrimeOmega[n] is the number of primes in n, each as often as it occurs", 1).attrs(LISTABLE).run(Basis::Exact, |_, a| if a[0].is_int(1) { Ok(Out::Done(Expr::from(0))) } else { whole(a, "If[Abs[#1]==1,0,Total[FactorInteger[Abs[#1]][[All,2]]]]") }).examples(&[("PrimeOmega[{1,12,32}]", "{0,3,5}")]),
    f("LiouvilleLambda", "LiouvilleLambda[n] is (-1)^PrimeOmega[n]", 1).attrs(LISTABLE).run(Basis::Exact, |_, a| whole(a, "(-1)^PrimeOmega[#1]")).examples(&[("LiouvilleLambda[{1,2,12}]", "{1,-1,-1}")]),
    f("MangoldtLambda", "MangoldtLambda[n] is Log[p] where n is a power of the prime p, and otherwise 0", 1).attrs(LISTABLE).run(Basis::Exact, |_, a| whole(a, "If[PrimeNu[#1]==1,Log[FactorInteger[Abs[#1]][[1,1]]],0]")).examples(&[("MangoldtLambda[{1,8,12}]", "{0,Log[2],0}")]),
    f("CarmichaelLambda", "CarmichaelLambda[n] is the least m with a^m = 1 modulo n for every a without a common factor with n", 1).attrs(LISTABLE)
        .run(Basis::Exact, |_, a| whole(a, "If[Abs[#1]==1,1,Apply[LCM,Map[Function[q,If[q[[1]]==2&&q[[2]]>2,2^(q[[2]]-2),q[[1]]^(q[[2]]-1) (q[[1]]-1)]],FactorInteger[Abs[#1]]]]]")).examples(&[("CarmichaelLambda[{1,8,15,561}]", "{1,2,4,80}")]),
    f("UnitBox", "UnitBox[x] is 1 for x from -1/2 to 1/2 and otherwise 0", 1).attrs(LISTABLE).run(Basis::Exact, |_, a| Ok(Out::Eval(put("Piecewise[{{1,-1/2<=#1<=1/2}},0]", a)))).examples(&[("UnitBox[{0,1/2,1}]", "{1,1,0}")]),
    f("UnitTriangle", "UnitTriangle[x] is 1-Abs[x] for x from -1 to 1 and otherwise 0", 1).attrs(LISTABLE).run(Basis::Exact, |_, a| Ok(Out::Eval(put("Piecewise[{{1-Abs[#1],-1<=#1<=1}},0]", a)))).examples(&[("UnitTriangle[{0,-1/4,2}]", "{1,3/4,0}")]),
    f("Ramp", "Ramp[x] is x where x is positive and otherwise 0", 1).attrs(LISTABLE).run(Basis::Exact, |_, a| Ok(Out::Eval(put("Piecewise[{{#1,#1>=0}},0]", a)))).examples(&[("Ramp[{-2,3}]", "{0,3}")]),
    f("Haversine", "Haversine[x] is (1-Cos[x])/2", 1).attrs(LISTABLE).run(Basis::Exact, |_, a| Ok(Out::Eval(put("(1-Cos[#1])/2", a)))).examples(&[("Haversine[Pi/3]", "1/4")]),
    f("InverseHaversine", "InverseHaversine[x] is 2 ArcSin[Sqrt[x]]", 1).attrs(LISTABLE).run(Basis::Exact, |_, a| Ok(Out::Eval(put("2 ArcSin[Sqrt[#1]]", a)))).examples(&[("InverseHaversine[1/4]", "Pi/3")]),
    f("HankelH1", "HankelH1[n, x] is BesselJ[n, x] + I BesselY[n, x]", 2).run(Basis::Exact, |_, a| Ok(Out::Eval(put("BesselJ[#1,#2]+I BesselY[#1,#2]", a)))).examples(&[("Re[HankelH1[0,1.5]]==BesselJ[0,1.5]", "True")]),
    f("HankelH2", "HankelH2[n, x] is BesselJ[n, x] - I BesselY[n, x]", 2).run(Basis::Exact, |_, a| Ok(Out::Eval(put("BesselJ[#1,#2]-I BesselY[#1,#2]", a)))).examples(&[("Im[HankelH2[0,1.5]]==-BesselY[0,1.5]", "True")]),
    f("MeanFilter", "MeanFilter[l, r] is the mean of the neighbours up to r places away, fewer at the ends", 2).run(Basis::Exact, |cx, a| lists(cx, a, "MeanFilter", "Table[Mean[#1[[Max[1,i-#2];;Min[Length[#1],i+#2]]]],{i,Length[#1]}]")).examples(&[("MeanFilter[{1,2,6},1]", "{3/2,3,4}")]),
    f("TrimmedMean", "TrimmedMean[l, f] is the mean without the Floor[f n] smallest and as many of the largest of the n numbers", 2).run(Basis::Exact, |cx, a| lists(cx, a, "TrimmedMean", "Mean[Sort[#1][[1+Floor[#2 Length[#1]];;Length[#1]-Floor[#2 Length[#1]]]]]")).examples(&[("TrimmedMean[{100,1,2,3,-7},1/5]", "2")]),
    Function::new("Entropy", "Entropy[l] is the entropy of how often the elements of a list occur, with the natural logarithm; Entropy[b, l] takes the logarithm to the base b").args(1, 2)
        .run(Basis::Exact, |cx, a| if let (1, r @ Out::Eval(_)) = (a.len(), crate::chance::figure(cx, "Entropy", a)?) { Ok(r) } else { lists(cx, &[a[a.len() - 1].clone(), if a.len() == 2 { a[0].clone() } else { Expr::symbol(sym::E) }], "Entropy", "Simplify[-Total[Map[Function[p,p Log[p]],Values[Counts[#1]]/Length[#1]]]/Log[#2]]") }).examples(&[("Entropy[2,{1,1,2,3}]", "3/2"), ("Entropy[{a,b}]", "Log[2]")]),
    f("HypergeometricPFQ", "HypergeometricPFQ[{a, ...}, {b, ...}, x]: the functions with at most two numbers above and one below, by their own names", 3).run(Basis::Exact, |cx, a| {
        let (up, down) = (a[0].args(), a[1].args());
        let v = [up, down, &a[2..]].concat();
        Ok(Out::Eval(put(match (up.len(), down.len()) {
            (0, 0) => "Exp[#1]",
            (1, 0) => "(1-#2)^(-#1)",
            (0, 1) => "Hypergeometric0F1[#1,#2]",
            (1, 1) => "Hypergeometric1F1[#1,#2,#3]",
            (2, 1) => "Hypergeometric2F1[#1,#2,#3,#4]",
            _ => return cx.refuse(Kind::Unsupported, "HypergeometricPFQ is there for at most two numbers above and one below"),
        }, &v)))
    }).examples(&[("HypergeometricPFQ[{},{},x]", "E^x"), ("HypergeometricPFQ[{1,1},{2},1/2]==Hypergeometric2F1[1,1,2,1/2]", "True")]),
];
