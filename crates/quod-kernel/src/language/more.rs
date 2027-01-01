//! What packages and scripts use around the language proper: names, confirmations, other ways to write a loop or a call,
//! and what a program asks about the system it runs on.
use super::session::{clock, seconds};
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out, Resume};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr, Sym};

type R = Result<Out, Stop>;

macro_rules! prelude {
    ($os:literal) => {
        concat!("$Context=\"Global`\";$ContextPath=$Packages={\"System`\",\"Global`\"};$RecursionLimit=Infinity;$IterationLimit=Infinity;$HistoryLength=Infinity;$Line=1;$MaxExtraPrecision=50.;$MessageList={};$InputFileName=\"\";$ScriptCommandLine={};$KernelID=0;$KernelCount=0;$ProcessorCount=1;$Notebooks=False;$CharacterEncoding=\"UTF-8\";$VersionNumber=13.;$ReleaseNumber=0;$Version=\"Quod ", env!("CARGO_PKG_VERSION"), "\";$OperatingSystem=\"", $os, "\"")
    };
}
pub(super) const PRELUDE: &str = if cfg!(windows) { prelude!("Windows") } else if cfg!(target_os = "macos") { prelude!("MacOSX") } else { prelude!("Unix") };

/// Other names for what is done one after the other here. The value is the same.
macro_rules! alone {
    ($($n:literal $as:literal $lo:literal $usage:literal $q:literal => $a:literal;)*) => {
        const ALONE: &[Function] = &[$(f($n, $usage).attrs(HOLD_ALL).args($lo, usize::MAX).run(Exact, |_, a| {
            let a = a.iter().filter(|x| !x.args_if(sym::RULE).is_some_and(|r| r[0].is_sym("Method") || r[0].is_sym("DistributedContexts"))).cloned().collect();
            Ok(Out::Eval(Expr::call($as, a)))
        }).examples(&[($q, $a)])),*];
    };
}
alone! {
    "ParallelTable" "Table" 2 "ParallelTable[e, {i, n}] is Table[e, {i, n}]; everything runs in one thread here" "ParallelTable[i^2,{i,3}]" => "{1,4,9}";
    "ParallelDo" "Do" 2 "ParallelDo[e, {i, n}] is Do[e, {i, n}]; everything runs in one thread here" "ParallelDo[i,{i,3}]" => "Null";
    "ParallelSum" "Sum" 2 "ParallelSum[e, {i, n}] is Sum[e, {i, n}]; everything runs in one thread here" "ParallelSum[i,{i,4}]" => "10";
    "ParallelProduct" "Product" 2 "ParallelProduct[e, {i, n}] is Product[e, {i, n}]; everything runs in one thread here" "ParallelProduct[i,{i,4}]" => "24";
    "ParallelMap" "Map" 2 "ParallelMap[f, l] is Map[f, l]; everything runs in one thread here" "ParallelMap[#+1&,{1,2}]" => "{2,3}";
    "ParallelArray" "Array" 2 "ParallelArray[f, n] is Array[f, n]; everything runs in one thread here" "ParallelArray[#^2&,3]" => "{1,4,9}";
    "Parallelize" "Identity" 1 "Parallelize[e] is e; everything runs in one thread here" "Parallelize[Map[#+1&,{1,2}]]" => "{2,3}";
    "ParallelEvaluate" "List" 1 "ParallelEvaluate[e] is {e}; everything runs in one thread here" "ParallelEvaluate[1+1]" => "{2}";
}
/// There is only one thread, so there is nothing to share or to start.
macro_rules! nothing {
    ($($n:literal $value:expr, $usage:literal;)*) => {
        const NOTHING: &[Function] = &[$(f($n, $usage).attrs(HOLD_ALL).run(Exact, |_, _| Ok(Out::Done($value)))),*];
    };
}
nothing! {
    "DistributeDefinitions" Expr::list(vec![]), "DistributeDefinitions[f] has nothing to do here: everything runs in one thread and knows f";
    "SetSharedVariable" Expr::null(), "SetSharedVariable[x] has nothing to do here: everything runs in one thread";
    "SetSharedFunction" Expr::null(), "SetSharedFunction[f] has nothing to do here: everything runs in one thread";
    "LaunchKernels" Expr::list(vec![]), "LaunchKernels[] starts nothing here: everything runs in one thread";
    "CloseKernels" Expr::list(vec![]), "CloseKernels[] has nothing to end here: everything runs in one thread";
    "Label" Expr::null(), "Label[t] is a place among statements to which Goto[t] goes";
    "PrintTemporary" Expr::null(), "PrintTemporary[e] would show e for a while; here only results are shown";
}
/// Words that other functions read.
macro_rules! words {
    ($($n:literal $usage:literal;)*) => { const WORDS: &[Function] = &[$(f($n, $usage)),*]; };
}
words! {
    "HoldFirst" "an attribute: the first argument is not worked out before the call";
    "HoldRest" "an attribute: the arguments after the first are not worked out before the call";
    "HoldAll" "an attribute: no argument is worked out before the call";
    "HoldAllComplete" "an attribute: the arguments stay exactly as they are";
    "SequenceHold" "an attribute: a Sequence among the arguments stays";
    "Flat" "an attribute: f[f[a, b], c] is f[a, b, c]";
    "Orderless" "an attribute: the order of the arguments does not matter";
    "OneIdentity" "an attribute: for patterns, f[x] is x";
    "Listable" "an attribute: f[{a, b}] is {f[a], f[b]}";
    "NumericFunction" "an attribute: f of numbers is a number";
    "Protected" "an attribute: there can be no new definitions";
    "Locked" "an attribute: the attributes can't be changed any more";
    "NHoldAll" "an attribute: N leaves all arguments as they are";
    "NHoldFirst" "an attribute: N leaves the first argument as it is";
    "NHoldRest" "an attribute: N leaves the arguments after the first as they are";
    "Constant" "an attribute: the name stands for a number that does not change";
    "ReadProtected" "an attribute: Definition does not show the definitions";
    "Temporary" "an attribute: a name that is needed for a while only";
    "Heads" "Heads -> True: also look at the functions, not only at their arguments";
    "SameTest" "SameTest -> f: two things are the same where f says so";
    "TestID" "TestID -> t gives a VerificationTest a name";
    "TimeConstraint" "TimeConstraint -> t: stop after t seconds";
    "MemoryConstraint" "MemoryConstraint -> b: stop at b bytes";
    "Assumptions" "Assumptions -> c: take c for granted";
    "Method" "Method -> \"name\" names a way to work something out; Quod mostly chooses its own and says so";
}
/// Names with a value that a program may change.
const fn open(name: &'static str, usage: &'static str) -> Function {
    f(name, usage).settable()
}
pub(super) const FUNCTIONS: [Function; ALONE.len() + NOTHING.len() + WORDS.len() + OWN.len()] = crate::registry::joined(&[ALONE, NOTHING, WORDS, OWN]);

const OWN: &[Function] = &[
    open("$RecursionLimit", "how deep definitions may call each other: here as deep as time and memory allow, whatever the number"),
    open("$IterationLimit", "how often one definition may lead to the next: here as often as time allows, whatever the number"),
    open("$HistoryLength", "how many results are kept for %"),
    open("$MaxExtraPrecision", "how many more digits than wanted a program may use; here as many are used as are needed"),
    f("$MessageList", "the names of the messages that this input has sent"),
    f("$InputFileName", "the file that is being read, and otherwise an empty text"),
    f("$ScriptCommandLine", "the name of the script and what was typed after it"),
    f("$KernelID", "0, because everything runs in one thread here"),
    f("$KernelCount", "0, because everything runs in one thread here"),
    f("$ProcessorCount", "1, because everything runs in one thread here"),
    f("$Notebooks", "False: no program here can open a notebook"),
    f("$CharacterEncoding", "how texts are written to files"),
    f("$VersionNumber", "13, the edition of the Wolfram Language whose names are meant here. $Version says which Quod this is"),
    f("$ReleaseNumber", "the second part of $VersionNumber"),
    f("$Version", "which Quod this is"),
    f("$OperatingSystem", "\"Unix\", \"MacOSX\" or \"Windows\""),

    // ---------- names ----------
    f("Symbol", "Symbol[\"x\"] is the name x").args(1, 1).run(Exact, |cx, a| {
        let Some(n) = a[0].as_str() else { return if cx.is_open(&a[0]) || a[0].as_sym().is_some() { Ok(Out::Same) } else { cx.refuse(Kind::Input, format!("Symbol needs a text with a name, and {} is none", a[0].text(60).0)) } };
        if !is_name(n) {
            return cx.refuse(Kind::Input, format!("{} cannot be a name", a[0].text(60).0));
        }
        let e = Expr::sym(n);
        Ok(Out::Eval(cx.kernel()?.in_context(&e)))
    }).examples(&[("Symbol[\"x\"]", "x")]),
    f("SymbolName", "SymbolName[x] is the name x as a text, without its context").args(1, 1).run(Exact, |cx, a| match a[0].as_sym() {
        Some(s) => {
            let n = s.to_string();
            Ok(Out::Done(Expr::str(n.rsplit('`').next().unwrap_or(&n))))
        }
        None if cx.is_open(&a[0]) => Ok(Out::Same),
        None => cx.refuse(Kind::Input, format!("SymbolName needs a name, and {} is none", a[0].text(60).0)),
    }).examples(&[("SymbolName[x]", "\"x\"")]),
    f("NameQ", "NameQ[\"x\"]: is there such a name?").args(1, 1).run(Exact, |cx, a| {
        let Some(n) = a[0].as_str().map(str::to_string) else { return Ok(Out::Same) };
        let there = !cx.kernel()?.known_names(&n)?.is_empty();
        Ok(Out::Done(Expr::bool(there)))
    }).examples(&[("NameQ[\"Sin\"]", "True")]),
    f("Unique", "Unique[x] is a new name such as x$1, and Unique[\"x\"] one such as x1").args(0, 1).run(Exact, |cx, a| {
        fn new(cx: &mut Cx, x: Option<&Expr>) -> Result<Expr, Stop> {
            let stem = match x.map(|x| (x.as_sym(), x.as_str())) {
                None => "$",
                Some((Some(s), _)) => return Ok(Expr::symbol(s.temporary(cx.fresh()?))),
                Some((_, Some(t))) if is_name(t) => t,
                _ => return cx.refuse(Kind::Input, format!("Unique needs a name, and {} is none", x.unwrap().text(60).0)),
            };
            loop {
                let s = Sym::new(&format!("{stem}{}", cx.fresh()?));
                if !cx.kernel()?.knows(s) {
                    return Ok(cx.kernel()?.in_context(&Expr::symbol(s)));
                }
            }
        }
        Ok(Out::Done(match a.first().and_then(|x| x.args_if(sym::LIST)) {
            Some(v) => Expr::list(v.iter().map(|x| new(cx, Some(x))).collect::<Result<_, _>>()?),
            None => new(cx, a.first())?,
        }))
    }).examples(&[("Unique[x]===Unique[x]", "False")]),
    f("Messages", "the texts f::name of f, as rules").attrs(HOLD_ALL).args(1, 1).run(Exact, |cx, a| cx.kernel()?.values_of("Messages", a)),
    f("DefaultValues", "the values Default[f] of f, as rules").attrs(HOLD_ALL).args(1, 1).run(Exact, |cx, a| cx.kernel()?.values_of("DefaultValues", a)),
    f("NValues", "the definitions N[f[...]] of f, as rules").attrs(HOLD_ALL).args(1, 1).run(Exact, |cx, a| cx.kernel()?.values_of("NValues", a)),
    f("FormatValues", "the definitions Format[f[...]] of f, as rules").attrs(HOLD_ALL).args(1, 1).run(Exact, |cx, a| cx.kernel()?.values_of("FormatValues", a)),
    f("Definition", "Definition[f] is the text of all definitions of f").attrs(HOLD_ALL).args(1, 1).run(Exact, definition),
    f("FullDefinition", "FullDefinition[f] is the text of all definitions of f").attrs(HOLD_ALL).args(1, 1).run(Exact, definition),
    open("SyntaxInformation", "SyntaxInformation[f] = {...} tells an editor how f is called; it changes no value").attrs(HOLD_ALL),
    f("OptionQ", "is it a rule, or a list of rules, as options are?").args(1, 1).run(Exact, |cx, a| {
        fn is(e: &Expr) -> bool {
            matches!(e.head_sym(), Some(sym::RULE | sym::RULE_DELAYED)) && e.len() == 2 || e.args_if(sym::LIST).is_some_and(|v| v.iter().all(is))
        }
        cx.spend(a[0].size())?;
        Ok(Out::Done(Expr::bool(is(&a[0]))))
    }).examples(&[("OptionQ[a->1]", "True")]),
    f("BooleanQ", "is it True or False?").args(1, 1).run(Exact, |_, a| Ok(Out::Done(Expr::bool(a[0].is(sym::TRUE) || a[0].is(sym::FALSE))))).examples(&[("BooleanQ[True]", "True")]),
    f("ByteCount", "about how many bytes the expression takes").args(1, 1).run(Sampled, |_, a| Ok(Out::Done(Expr::from(16 * a[0].size().min(1 << 58) as i64)))),
    f("Defer", "Defer[e] keeps e as it was typed, and is written as e").attrs(HOLD_ALL),

    f("Signature", "1 if an even number of swaps puts the elements in order, -1 if it is odd, and 0 if two are the same").args(1, 1).run(Exact, |cx, a| {
        if !a[0].is_list() {
            return if cx.is_open(&a[0]) { Ok(Out::Same) } else { cx.refuse(Kind::Input, "Signature needs a list") };
        }
        let v: Vec<Expr> = (0..a[0].len()).filter_map(|k| a[0].at(k)).collect();
        cx.spend(32 * v.len() as u64 * (v.len() as u64 + 1).ilog2().max(1) as u64)?;
        let mut at: Vec<usize> = (0..v.len()).collect();
        at.sort_by(|i, j| quod_expr::cmp(&v[*i], &v[*j]));
        if at.windows(2).any(|w| v[w[0]] == v[w[1]]) {
            return Ok(Out::Done(Expr::from(0)));
        }
        // A cycle of n elements takes n - 1 swaps.
        let (mut seen, mut swaps) = (vec![false; v.len()], 0);
        for k in 0..v.len() {
            let mut j = k;
            while !std::mem::replace(&mut seen[j], true) {
                j = at[j];
                swaps += (j != k) as usize;
            }
        }
        Ok(Out::Done(Expr::from(if swaps % 2 == 0 { 1 } else { -1 })))
    }).examples(&[("Signature[{2,1,3}]", "-1"), ("Signature[{1,1}]", "0")]),

    // ---------- confirmations ----------
    f("Enclose", "Enclose[e, f] is e, or f of what went wrong if a Confirm in it found a failure").attrs(HOLD_FIRST).args(1, 3).run(Exact, |_, a| {
        let tag = a.get(2).cloned().unwrap_or_else(|| Expr::sym("Enclose"));
        let f = a.get(1).cloned().unwrap_or_else(|| Expr::symbol(sym::IDENTITY));
        // What `Catch` calls gets the tag as well.
        let f = Expr::fn1(sym::FUNCTION, Expr::apply(f, vec![Expr::fn1(sym::SLOT, Expr::from(1))]));
        Ok(Out::Eval(Expr::of(sym::CATCH, vec![a[0].clone(), tag, f])))
    }).examples(&[("Enclose[Confirm[3]+1]", "4"), ("Enclose[Confirm[$Failed]+1,0&]", "0")]),
    f("Confirm", "Confirm[e, info] is e, unless e is a failure: then the Enclose around it ends").attrs(GENERIC).args(1, 3).run(Exact, |cx, a| {
        let bad = cx.value(&Expr::call("FailureQ", vec![a[0].clone()]))?.is(sym::TRUE) || a[0].args_if(sym::MISSING).is_some();
        confirmed(cx, "Confirm", !bad, a, 1)
    }),
    f("ConfirmBy", "ConfirmBy[e, f, info] is e if f[e] is True, and otherwise the Enclose around it ends").args(2, 4).run(Exact, |cx, a| {
        let ok = cx.value(&Expr::apply(a[1].clone(), vec![a[0].clone()]))?.is(sym::TRUE);
        confirmed(cx, "ConfirmBy", ok, a, 2)
    }).examples(&[("Enclose[ConfirmBy[4,EvenQ]]", "4")]),
    f("ConfirmMatch", "ConfirmMatch[e, p, info] is e if it matches p, and otherwise the Enclose around it ends").args(2, 4).run(Exact, |cx, a| {
        let ok = cx.value(&Expr::fn2(sym::MATCHQ, a[0].clone(), a[1].clone()))?.is(sym::TRUE);
        confirmed(cx, "ConfirmMatch", ok, a, 2)
    }).examples(&[("Enclose[ConfirmMatch[4,_Integer]]", "4")]),
    f("ConfirmAssert", "ConfirmAssert[test, info] goes on if the test is True, and otherwise the Enclose around it ends").args(1, 3).run(Exact, |cx, a| {
        let ok = a[0].is(sym::TRUE);
        confirmed(cx, "ConfirmAssert", ok, a, 1).map(|_| Out::Done(Expr::null()))
    }),
    f("ConfirmQuiet", "ConfirmQuiet[e] is e if it sends no message, and otherwise the Enclose around it ends").attrs(HOLD_ALL).args(1, 4).run(Exact, |_, a| {
        Ok(Out::Eval(Expr::fn2(sym::QUIET, Expr::fn2(sym::CHECK, a[0].clone(), Expr::call("Confirm", [vec![Expr::symbol(sym::FAILED)], a[1..].iter().skip(1).cloned().collect()].concat())), Expr::sym("All"))))
    }),

    // ---------- calls ----------
    f("ApplyTo", "x //= f is x = f[x]").attrs(HOLD_FIRST | ACTS).args(2, 2).run(Exact, |_, a| {
        Ok(Out::Eval(Expr::fn2(sym::SET, a[0].clone(), Expr::apply(a[1].clone(), vec![a[0].clone()]))))
    }),
    f("Splice", "{a, Splice[{b, c}], d} is {a, b, c, d}").args(1, 2),
    f("Operate", "Operate[p, f[x]] is p[f][x]").args(2, 3).run(Exact, |cx, a| {
        let Some(n) = a.get(2).map_or(Some(1), |n| n.as_i64()).filter(|n| (0..=64).contains(n)) else { return cx.refuse(Kind::Input, "Operate needs a number of heads from 0 to 64 as its third argument") };
        fn go(p: &Expr, e: &Expr, n: i64) -> Expr {
            match n {
                0 => Expr::apply(p.clone(), vec![e.clone()]),
                _ if e.is_atom() => e.clone(),
                _ => Expr::apply(go(p, e.head(), n - 1), e.args().to_vec()),
            }
        }
        cx.spend(a[1].len() as u64)?;
        Ok(Out::Eval(go(&a[0], &a[1], n)))
    }).examples(&[("Operate[p,f[x,y]]", "p[f][x,y]")]),
    f("Curry", "Curry[f][x][y] is f[x, y], and Curry[f, n] takes n arguments one after the other").args(1, 3).on_head(|cx, h, a| curried(cx, h, a, &[1, 2])).examples(&[("Curry[f][x][y]", "f[x,y]")]),
    f("OperatorApplied", "OperatorApplied[f][x][y] is f[y, x], and OperatorApplied[f, n] takes n arguments in their order").args(1, 3).on_head(|cx, h, a| curried(cx, h, a, &[2, 1])).examples(&[("OperatorApplied[f][x][y]", "f[y,x]")]),
    f("CurryApplied", "CurryApplied[f, n][x][y]... is f[x, y, ...] with n arguments, given one after the other; CurryApplied[f, {2, 1}] takes them the other way round").args(1, 3).on_head(|cx, h, a| match (h.args(), a) {
        ([n], [f]) if n.as_i64().is_some() || n.is_list() => Ok(Out::Eval(Expr::call("CurryApplied", vec![f.clone(), n.clone()]))),
        ([_], _) => cx.refuse(Kind::Input, "CurryApplied needs the number of arguments, such as CurryApplied[f, 2]"),
        _ => curried(cx, h, a, &[]),
    }).examples(&[("CurryApplied[f,2][x][y]", "f[x,y]"), ("CurryApplied[f,{2,1}][x][y]", "f[y,x]")]),
    f("ReverseApplied", "ReverseApplied[f][x, y, ...] is f[..., y, x]; ReverseApplied[f, n] turns only the first n round").args(1, 2).on_head(|cx, h, a| {
        let n = match h.args().get(1).map(|n| n.as_i64().and_then(|n| usize::try_from(n).ok())) {
            None => a.len(),
            Some(Some(n)) if n <= a.len() => n,
            _ => return cx.refuse(Kind::Input, format!("{h} needs a number of arguments that is not above the {} that are there", a.len())),
        };
        let v = a[..n].iter().rev().chain(&a[n..]).cloned().collect();
        Ok(Out::Eval(Expr::apply(h.args()[0].clone(), v)))
    }).examples(&[("ReverseApplied[f][a,b,c]", "f[c,b,a]"), ("ReverseApplied[f,2][a,b,c]", "f[b,a,c]")]),
    f("Distribute", "Distribute[f[a+b, c]] is f[a, c] + f[b, c]; Distribute[e, g] does it for g in place of the sum").args(1, 5).run(Exact, distribute).examples(&[("Distribute[f[a+b,c]]", "f[a,c]+f[b,c]")]),
    f("ReplaceAt", "ReplaceAt[e, rule, n] uses the rule on part n of e").args(3, 3).run(Exact, |_, a| {
        let f = Expr::fn1(sym::FUNCTION, Expr::fn2(sym::REPLACE, Expr::fn1(sym::SLOT, Expr::from(1)), a[1].clone()));
        Ok(Out::Eval(Expr::call("MapAt", vec![f, a[0].clone(), a[2].clone()])))
    }).examples(&[("ReplaceAt[{1,2,3},n_:>10 n,2]", "{1,20,3}")]),
    f("FlattenAt", "FlattenAt[l, n] takes the brackets off part n of l").args(2, 2).run(Exact, |_, a| {
        let f = Expr::fn1(sym::FUNCTION, Expr::fn2(sym::APPLY, Expr::symbol(sym::SEQUENCE), Expr::fn1(sym::SLOT, Expr::from(1))));
        Ok(Out::Eval(Expr::call("MapAt", vec![f, a[0].clone(), a[1].clone()])))
    }).examples(&[("FlattenAt[{a,{b,c},{d}},2]", "{a,b,c,{d}}")]),
    f("Discard", "Discard[l, f] leaves out the elements for which f is True").attrs(OPERATOR_LAST).args(2, 3).run(Exact, |_, a| {
        let not = Expr::fn2(sym::COMPOSITION, Expr::symbol(sym::NOT), a[1].clone());
        Ok(Out::Eval(Expr::of(sym::SELECT, [vec![a[0].clone(), not], a[2..].to_vec()].concat())))
    }).examples(&[("Discard[{1,2,3},EvenQ]", "{1,3}")]),

    // ---------- saying and waiting ----------
    f("Monitor", "Monitor[e, m] is e; m, which would show how far it is, is not shown here").attrs(HOLD_ALL).args(2, 3).run(Exact, |_, a| Ok(Out::Eval(a[0].clone()))).examples(&[("Monitor[1+1,x]", "2")]),
    f("EchoLabel", "EchoLabel[t][e] shows t and e, and gives e").args(1, 1).on_head(|_, h, a| Ok(Out::Eval(Expr::call("Echo", vec![a[0].clone(), h.args()[0].clone()])))),
    f("EchoFunction", "EchoFunction[f][e] shows f[e], and gives e; EchoFunction[t, f] with a word in front").args(1, 2).on_head(|_, h, a| {
        let (f, label) = (h.args()[h.len() - 1].clone(), if h.len() == 2 { h.args()[0].clone() } else { Expr::str("") });
        Ok(Out::Eval(Expr::call("Echo", vec![a[0].clone(), label, f])))
    }),
    f("SessionTime", "the seconds since the session began").args(0, 0).run(Machine, |cx, _| Ok(Out::Done(Expr::real(clock(cx)?)))),
    f("Pause", "Pause[t] waits for t seconds, where there is a clock").args(1, 1).run(Exact, |cx, a| {
        let Some(t) = seconds(&a[0]) else { return cx.refuse(Kind::Input, "Pause needs a number of seconds") };
        #[cfg(not(target_arch = "wasm32"))]
        if let Ok(start) = clock(cx) {
            while clock(cx)? - start < t {
                std::thread::sleep(std::time::Duration::from_secs_f64((t + start - clock(cx)?).clamp(0.0, 0.005)));
                cx.spend(1 << 16)?;
            }
            let end = clock(cx)?;
            cx.st_mut().session.waited += end - start;
        }
        let _ = t;
        Ok(Out::Done(Expr::null()))
    }).examples(&[("Pause[0]", "Null")]),
    f("Once", "Once[e] works e out the first time only, and then gives what it was").attrs(HOLD_FIRST).args(1, 2).run(Exact, |cx, a| {
        if let Some(v) = cx.kernel()?.session().once.get(&a[0]) {
            return Ok(Out::Eval(v.clone()));
        }
        Ok(Out::Then(a[0].clone(), Box::new(First(a[0].clone()))))
    }).examples(&[("Once[1+1]", "2")]),
    f("Quit", "Quit[] ends a script").args(0, 1).run(Exact, quit),
    f("Exit", "Exit[n] ends a script, with the number n for the system").args(0, 1).run(Exact, quit),
    f("NotebookDirectory", "NotebookDirectory[] is the folder of the file that is being read").args(0, 0).run(Exact, |cx, _| {
        let name = cx.value(&Expr::sym("$InputFileName"))?;
        match name.as_str().filter(|n| !n.is_empty()) {
            Some(n) => Ok(Out::Done(Expr::str(n.rfind(['/', '\\']).map_or("", |k| &n[..=k])))),
            None => cx.refuse(Kind::Input, "This does not come from a file, so it has no folder"),
        }
    }),
    f("Assert", "Assert[test] says so if the test is not True, once On[Assert] was used; before that nothing happens").attrs(HOLD_COMPLETE).args(1, 2).run(Exact, |cx, a| {
        if !cx.kernel()?.session().asserts {
            return Ok(Out::Done(Expr::null()));
        }
        Ok(Out::Then(a[0].clone(), Box::new(Asserted(a.to_vec()))))
    }).examples(&[("Assert[1==1]", "Null")]),
];

fn is_name(n: &str) -> bool {
    let word = |w: &str| w.starts_with(|c: char| c.is_alphabetic() || c == '$') && w.chars().all(|c| c.is_alphanumeric() || c == '$');
    n.strip_prefix('`').unwrap_or(n).split('`').all(word)
}
fn definition(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(s) = a[0].as_sym().or_else(|| a[0].as_str().map(Sym::new)) else { return cx.refuse(Kind::Input, format!("{} is not a name", a[0].text(60).0)) };
    Ok(Out::Done(Expr::str(cx.kernel()?.definitions(s)?)))
}
/// The value, or on to the nearest `Enclose` with a `Failure`. `at`: where the information among the arguments is.
fn confirmed(cx: &mut Cx, by: &str, ok: bool, a: &[Expr], at: usize) -> R {
    if ok {
        return Ok(Out::Done(a[0].clone()));
    }
    let info = a.get(at).cloned().unwrap_or_else(Expr::null);
    let what = a[0].text(60).0;
    let text = if by == "ConfirmAssert" { "The test was not True".to_string() } else { format!("{what} was not what was expected") };
    let about = Expr::association([("MessageTemplate", Expr::str(text)), ("ConfirmationType", Expr::str(by)), ("Expression", a[0].clone()), ("Information", info)].map(|(k, v)| (Expr::str(k), v)));
    let _ = cx;
    Err(Stop::Throw(Expr::call("Failure", vec![Expr::str("ConfirmationFailed"), about]), Some(a.get(at + 1).cloned().unwrap_or_else(|| Expr::sym("Enclose")))))
}
/// `h` is `F[f, order, {arguments so far}]`; `order` says which argument of `f` each one in turn becomes.
fn curried(cx: &mut Cx, h: &Expr, a: &[Expr], usual: &[i64]) -> R {
    let order: Vec<i64> = match h.args().get(1) {
        None => usual.to_vec(),
        Some(n) => match (n.as_i64(), n.args_if(sym::LIST)) {
            (Some(n @ 1..=64), _) => (1..=n).collect(),
            (_, Some(v)) => v.iter().filter_map(|x| x.as_i64()).collect(),
            _ => vec![],
        },
    };
    // {2, 3, 1} could be read in two ways, and then nothing is said.
    if order.is_empty() || (0..order.len()).any(|k| usize::try_from(order[k] - 1).ok().and_then(|j| order.get(j)) != Some(&(k as i64 + 1))) {
        return cx.refuse(Kind::Unsupported, format!("{} needs a number of arguments up to 64, or an order in which arguments change places in pairs", h.head()));
    }
    let given: Vec<Expr> = h.args().get(2).map_or(vec![], |v| v.args().to_vec()).into_iter().chain(a.iter().cloned()).collect();
    if given.len() < order.len() {
        let order = Expr::list(order.into_iter().map(Expr::from).collect());
        return Ok(Out::Done(h.with_args(vec![h.args()[0].clone(), order, Expr::list(given)])));
    }
    let v = order.iter().map(|k| given[*k as usize - 1].clone()).chain(given[order.len()..].iter().cloned()).collect();
    Ok(Out::Eval(Expr::apply(h.args()[0].clone(), v)))
}
/// `Distribute[f[...], g, f, gp, fp]`
fn distribute(cx: &mut Cx, a: &[Expr]) -> R {
    let e = &a[0];
    if e.is_atom() || a.get(2).is_some_and(|f| f != e.head()) {
        return Ok(if e.as_sym().is_some() { Out::Same } else { Out::Done(e.clone()) });
    }
    let g = a.get(1).cloned().unwrap_or_else(|| Expr::symbol(sym::PLUS));
    let rows: Vec<Vec<Expr>> = e.args().iter().map(|x| if !x.is_atom() && *x.head() == g { x.args().to_vec() } else { vec![x.clone()] }).collect();
    if rows.iter().all(|r| r.len() == 1) && !e.args().iter().any(|x| !x.is_atom() && *x.head() == g) {
        return Ok(Out::Done(e.clone()));
    }
    let n = rows.iter().try_fold(1u64, |n, r| n.checked_mul(r.len() as u64)).filter(|n| *n <= 1 << 24);
    let Some(n) = n else { return cx.refuse(Kind::Budget, "That would give more than sixteen million terms") };
    cx.spend(8 * n * (rows.len() as u64 + 1))?;
    let _room = cx.reserve(n * 16 * (rows.len() as u64 + 4))?;
    let (outer, inner) = (a.get(3).cloned().unwrap_or(g), a.get(4).cloned().unwrap_or_else(|| e.head().clone()));
    let one = |mut k: u64| {
        let mut v = vec![Expr::null(); rows.len()];
        for (i, r) in rows.iter().enumerate().rev() {
            v[i] = r[(k % r.len() as u64) as usize].clone();
            k /= r.len() as u64;
        }
        Expr::apply(inner.clone(), v)
    };
    Ok(Out::Eval(Expr::apply(outer, (0..n).map(one).collect())))
}
struct First(Expr);
impl Resume for First {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let p = cx.came();
        let v = crate::prov::guard(v, p);
        cx.spend(100 + 8 * v.size())?;
        cx.kernel()?.session().once.insert(self.0, v.clone());
        Ok(Out::Eval(v))
    }
    fn looks(&self) -> bool {
        false
    }
}
struct Asserted(Vec<Expr>);
impl Resume for Asserted {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        if !v.is(sym::TRUE) {
            let tag = self.0.get(1).map_or(String::new(), |t| format!(", {}", t.text(60).0));
            cx.sent(Expr::fn2(sym::MESSAGE_NAME, Expr::sym("Assert"), Expr::str("asrtfl")), format!("The assertion {}{tag} did not hold", self.0[0].text(200).0))?;
        }
        Ok(Out::Done(Expr::null()))
    }
}
fn quit(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a.first().map_or(Some(0), |n| n.as_i64()).and_then(|n| i32::try_from(n).ok()) else { return cx.refuse(Kind::Input, "The number for the system has to be a whole number") };
    cx.kernel()?.session().over = Some(n);
    Err(Stop::Abort)
}
