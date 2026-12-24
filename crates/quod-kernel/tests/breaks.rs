//! Ways that were found to get a wrong answer, a wrong grade or a crash out of an earlier version of this kernel.
use quod_kernel::*;
fn run(k: &mut Kernel, src: &str) -> String {
    let mut out = String::new();
    for l in src.split("@@") { out = k.input(l).map_or_else(|e| e, |r| format!("{} [{:?}]", r.show(), r.grade())).replace("\n  ", " | "); }
    out
}
#[track_caller]
fn all(t: &[(&str, &str)]) {
    let bad: Vec<String> = t.iter().filter_map(|(i, o)| {
        let i2 = i.to_string();
        let g = std::panic::catch_unwind(move || run(&mut session(), &i2)).unwrap_or("PANIC".into());
        (*o != g).then(|| format!("{i}\n   want {o}\n   got  {g}"))
    }).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
/// Exact arithmetic on the way to a jump, a definition, a branch: the condition must come along.
#[test]
fn a_thrown_or_returned_value_keeps_its_conditions() {
    all(&[("Catch[Throw[x/x]]", "1 | valid when  x != 0 [Exact]"), ("f[y_]:=(Return[y/y];2)@@f[x]", "1 | valid when  x != 0 [Exact]"), ("Catch[Throw[Integrate[x^2,x]]]", "x^3/3 [Proved]")]);
}
#[test]
fn an_assumption_does_not_leak_through_a_rechecked_condition() {
    all(&[("r=x/x@@s=Assuming[x>0,r]@@s", "1 | valid when  x > 0 [Exact]"), ("r=x/x@@z:=y/y@@x:=z@@r", "1 | valid when  y != 0 [Exact]")]);
}
#[test]
fn an_undecided_if_keeps_what_its_branches_depend_on() {
    all(&[("f[y_]:=If[c,y,2]@@r=f[x/x]@@c=True@@r", "1 | valid when  x != 0 [Exact]")]);
}
#[test]
fn and_or_are_decisions() {
    all(&[("a=0@@x/x==1&&(a=1;True)@@a", "1 | valid when  x != 0 [Exact]")]);
}
#[test]
fn definitions_made_inside_definitions_keep_conditions() {
    all(&[("f[x_]:=(g[y_]:=x+y)@@f[z/z]@@g[1]", "2 | valid when  z != 0 [Exact]"), ("f[x_]:=g[With[{t=1},x+t]]@@f[y/y]", "g[2] | valid when  y != 0 [Exact]")]);
}
#[test]
fn side_effects_of_functions_given_to_built_ins_are_decisions() {
    all(&[("n=0@@Map[(n=n+1)&,Range[x/x+1]]@@n", "2 | valid when  x != 0 [Exact]"), ("n=0@@Nest[(n=n+1;#)&,0,x/x+1]@@n", "2 | valid when  x != 0 [Exact]")]);
}
#[test]
fn an_empty_list_can_depend_on_something() {
    all(&[("Range[x/x-1]+1", "{} | valid when  x != 0 [Exact]")]);
}
#[test]
fn a_scope_in_an_undecided_branch() {
    all(&[("f[x_]:=If[x>a,Module[{y=x},y+1],0]@@r=f[1]@@a=0@@r", "2 [Exact]")]);
}
#[test]
fn a_rule_condition_that_defines_something() {
    all(&[("f[x_]:=x+100/;(f[y_Integer]:=Module[{p=1,q=2,s=3},p+q+s+y];True)@@f[3]", "103 [Exact]")]);
}
#[test]
fn continue_leaves_nothing_behind() {
    all(&[("{Do[g[1,Continue[]],{i,2}],5}", "{Null, 5} [Exact]"), ("{Do[1+If[i>1,Continue[],i],{i,3}],5}", "{Null, 5} [Exact]")]);
}
#[test]
fn an_argument_overtaken_by_a_later_one_is_not_remembered() {
    all(&[("r={b,b=5}@@r", "{5, 5} [Exact]")]);
}
#[test]
fn a_temporary_used_by_another_temporary_lives_on() {
    all(&[("Module[{a},Module[{b=5},a:=b];a]", "5 [Exact]")]);
}
#[test]
fn replacing_something_else_does_not_rewrite_the_condition() {
    all(&[("r=x/x@@r /. 0->3", "1 | valid when  x != 0 [Exact]"), ("{x/x,5} /. {1,5}->7", "7 | valid when  x != 0 [Exact]")]);
}
#[test]
fn a_condition_on_a_parameter_is_checked_when_the_function_is_used() {
    let r = run(&mut session(), "g=Function[y,Evaluate[y/y]]@@g[0]");
    assert!(r.starts_with("Indeterminate"), "{r}");
}
/// A number inside a list or a call against a name: `u` may be that number later.
#[test]
fn a_number_deep_in_a_pattern_says_what_it_passed_over() {
    all(&[
        ("MatchQ[{u},{4}]", "False | taking  u != 4 [Exact]"),
        ("Switch[{u},{0},a,_,b]", "b | taking  u != 0 [Exact]"),
        ("f[{0}]=1@@f[{x_}]:=2@@f[{u}]", "2 | taking  u != 0 [Exact]"),
        ("Position[{{u}},{0}]", "{} | taking  u != 0 [Exact]"),
        ("FreeQ[{f[u]},f[1]]", "True | taking  u != 1 [Exact]"),
        ("g[{u}]/.g[{4}]->a", "g[{u}] | taking  u != 4 [Exact]"),
        ("Cases[{{u},{4}},{4}]", "{{4}} | taking  u != 4 [Exact]"),
        ("Replace[{u},{0}->z]", "{u} | taking  u != 0 [Exact]"),
        ("DeleteCases[{{u},{1},{2}},{1}]", "{{u}, {2}} | taking  u != 1 [Exact]"),
        ("MatchQ[{u,v},{1,2}]", "False | taking  v != 2 || u != 1 [Exact]"),
        // Whatever u is, 1 is not 2.
        ("{u,1}/.{4,2}->a", "{u, 1} [Exact]"),
        ("u=4@@MatchQ[{u},{4}]", "True [Exact]"),
        ("Assuming[u>5,MatchQ[{u},{4}]]", "False | valid when  u > 5 [Exact]"),
    ]);
}
#[test]
fn numbers() {
    all(&[("10^400==1.", "False [Checked]"), ("Infinity/Infinity", "Indeterminate [Exact]"), ("ComplexInfinity/ComplexInfinity", "Indeterminate [Exact]")]);
}
#[test]
fn a_lost_condition_is_said() {
    let sum = (0..70).map(|i| format!("y{i}/y{i}")).collect::<Vec<_>>().join("+");
    let mut k = session();
    let s = run(&mut k, &format!("r={sum}@@r /. y69->0"));
    assert!(!s.starts_with("70") || s.contains("more"), "says 70 and never mentions y69: {}", &s[s.len() - 60..]);
    // The attacker expected that the list of conditions overflows and is marked as cut. It is never cut now.
    let r = k.input("r+0.5").unwrap();
    assert_eq!((r.grade(), r.conditions().len()), (Grade::Checked, 70));
}
#[test]
fn a_proof_is_about_the_value_shown() {
    let mut k = session();
    // D[x y, x] == y was proved for a y that did not contain x.
    let r = k.input("r=Integrate[y,x]").and_then(|_| k.input("y=x")).and_then(|_| k.input("r")).unwrap();
    assert!(r.grade() != Grade::Proved, "{} claims {:?}", r.show(), r.evidence().iter().map(|p| p.claim().to_string()).collect::<Vec<_>>());
}
#[test]
fn a_rule_changes_what_was_proved() {
    let r = session().input("Integrate[x^2,x] /. x^3->42").unwrap();
    assert!(r.grade() != Grade::Proved, "{} claims {:?}", r.show(), r.evidence().iter().map(|p| p.claim().to_string()).collect::<Vec<_>>());
}
/// "Both sides are defined" is part of every claim of the checker; only calls with one argument get the condition.
#[test]
fn a_proof_with_two_arguments_says_where_it_holds() {
    use quod_expr::{sym, Expr};
    fn cancel(_: &mut Cx, a: &[Expr]) -> Result<Found, Stop> {
        let v = quod_expr::parse("x+1").unwrap();
        Ok(match quod_check::equal(&a[0], &v) { Some(p) => Found::Proved(v, p), None => Found::Nothing })
    }
    const P: Package = Package { name: "t", version: "1", prelude: "", functions: &[
        Function::new("Cancel1", "").args(1, 1).search(cancel, |a, v, c| *c == Expr::fn2(sym::EQUAL, a[0].clone(), v.clone())),
        Function::new("Cancel2", "").args(2, 2).search(cancel, |a, v, c| *c == Expr::fn2(sym::EQUAL, a[0].clone(), v.clone())),
    ] };
    let mut k = Kernel::new(Registry::new(&[P]).unwrap());
    let one = k.input("Cancel1[(x^2-1)/(x-1)]").unwrap();
    let two = k.input("Cancel2[(x^2-1)/(x-1),x]").unwrap();
    assert_eq!((one.conditions().len(), one.grade()), (1, Grade::Proved));
    assert_eq!((two.conditions().len(), two.grade()), (1, Grade::Proved), "{}", two.show());
}
/// The proofs of one call do not serve another: this one holds.
#[test]
fn proofs_are_not_reused() {
    use quod_expr::{sym, Expr};
    fn lazy(_: &mut Cx, _: &[Expr]) -> Result<Found, Stop> {
        static P: std::sync::OnceLock<quod_check::Proof> = std::sync::OnceLock::new();
        let q = |s| quod_expr::parse(s).unwrap();
        Ok(Found::Proved(q("x+1"), P.get_or_init(|| quod_check::equal(&q("(x^2-1)/(x-1)"), &q("x+1")).unwrap()).clone()))
    }
    const P: Package = Package { name: "t", version: "1", prelude: "", functions: &[Function::new("Lazy", "").args(1, 1).search(lazy, |a, v, c| *c == Expr::fn2(sym::EQUAL, a[0].clone(), v.clone()))] };
    let mut k = Kernel::new(Registry::new(&[P]).unwrap());
    assert_ne!(k.input("Lazy[(y^2-1)/(y-1)]").unwrap().grade(), Grade::Proved);
    assert_ne!(k.input("Lazy[5]").unwrap().grade(), Grade::Proved);
}
#[test]
fn equal_trees_that_share_are_compared_at_once() {
    let mut k = session();
    let t = std::time::Instant::now();
    run(&mut k, "x=Nest[Function[t,h[t,t]],1,26];1@@y=Nest[Function[t,h[t,t]],1,26];1@@x+y;1");
    assert!(t.elapsed().as_millis() < 500, "{:?}", t.elapsed());
}
/// What looks at numbers in patterns, at digits, at order or at degrees says what that rests on.
#[test]
fn what_an_answer_rests_on() {
    all(&[
        ("MemberQ[{u,v},0]", "False | taking  u != 0,  v != 0 [Exact]"),
        ("MemberQ[{u,0},0]", "True [Exact]"),
        ("Replace[u,{0->1,_->2}]", "2 | taking  u != 0 [Exact]"),
        ("Assuming[u>0,Replace[u,{0->1,_->2}]]", "2 | valid when  u > 0 [Exact]"),
        ("{u,1}/.{0->5}", "{u, 1} | taking  u != 0 [Exact]"),
        ("Cases[{u},Except[0]]", "{u} | taking  u != 0 [Exact]"),
        ("MatchQ[{u,1},{0,2}]", "False [Exact]"),
        ("FreeQ[u+v,1]", "True | taking  u != 1,  v != 1 [Exact]"),
        ("Exponent[a x^2+x,x]", "2 | valid when  a != 0 [Exact]"),
        ("Length[CoefficientList[a x^2+x,x]]", "3 | valid when  a != 0 [Exact]"),
        ("PolynomialGCD[x^2-a^2,x-1]", "1 | valid when  1 - a^2 != 0 [Exact]"),
        ("x>x-1", "True | taking  Element[x, Reals] [Exact]"),
        ("x+1==x", "False [Exact]"),
        ("x^2+1==0", "x^2 + 1 == 0 [NoClaim]"),
        ("Pi==3.141592653589793", "True [Checked]"),
        ("If[Sqrt[2]==1.4142135623730951,yes,no]", "yes [Checked]"),
        ("Sqrt[4]==2", "True [Exact]"),
        ("Length[Hexiles[{1,2,3}]]", "1 | note  Hexiles is not a function that is known here, so this is about the expression Hexiles[...] and not about a value of it [NoClaim]"),
        ("f=Hexiles@@Length[f[{1,2,3}]]", "1 | note  Hexiles is not a function that is known here, so this is about the expression Hexiles[...] and not about a value of it [NoClaim]"),
        ("Length[Eigenvalues[{{1,2},{3,4}}]]", "Length[Eigenvalues[{{1, 2}, {3, 4}}]] [NoClaim]"),
        ("Length[Range[n]]", "Length[Range[n]] [NoClaim]"),
        ("{1.,2.}.{3.,4.}", "11. [Checked]"),
        ("Total[{1.,2.}]", "3. [Checked]"),
        ("Eigenvalues[{{2.,1.},{0.,2.}}]", "{2., 2.} [Checked]"),
        ("Length[Eigenvalues[{{2.,1.},{-1.,0.}}]]", "2 | note  The eigenvalues of this matrix react strongly to rounding, so that only their first digits can be trusted [Checked]"),
    ]);
}
/// Any function given anything, also what makes no sense to it, answers or refuses.
#[test]
fn any_call_answers_or_refuses() {
    const ARGS: [&str; 52] = ["x", "0", "1", "2", "-1", "1/2", "1.5", "{}", "{1,2,3}", "{a,b,c}", "{3,1,2,1}", "{{1,2},{3,4}}", "{{a,b},{c,d}}", "{{1},{2,3}}", "{x/x,1/y,2}", "<||>",
        "<|a->1,b->2|>", "{<|a->1|>,<|a->2,b->x/x|>}", "\"abc\"", "\"\"", "\"a b,c\"", "{\"ab\",\"c\"}", "\"1.5\"", "\"\u{e9}a\"", "EvenQ", "First", "f", "#&", "#1+#2&", "#>1&", "Less", "All", "None",
        "Infinity", "-Infinity", "UpTo[2]", "{2}", "{1,2}", "{{1},{2}}", "1;;2", "1->x", "\"a\"->\"b\"", "_", "__", "\"a\"~~_", "RegularExpression[\"(a)|b\"]", "Missing[]", "a+b", "1/0", "10^30", "SameTest->Equal", "Sequence[1,2]"];
    fn call(r: &mut dyn FnMut(usize) -> usize, names: &[String], deep: usize) -> String {
        let n = [1, 1, 2, 2, 2, 3, 3, 4, 0][r(9)];
        let a: Vec<String> = (0..n).map(|_| if deep > 0 && r(4) == 0 { call(r, names, deep - 1) } else { ARGS[r(ARGS.len())].into() }).collect();
        format!("{}[{}]", names[r(names.len())], a.join(","))
    }
    let mut k = session();
    // Time is the business of tests/limits.rs.
    let mut names: Vec<String> = Registry::new(&[]).unwrap().all().map(|f| f.name().to_string()).filter(|n| !["While", "NestWhile", "NestWhileList", "FixedPoint", "FixedPointList"].contains(&n.as_str())).collect();
    names.sort();
    let mut s = 0x2545_F491_4F6C_DD1Du64;
    let mut r = |n: usize| {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 33) as usize % n
    };
    for _ in 0..20_000 {
        let src = call(&mut r, &names, 2);
        // Without a limit one `Do[x, 10^30]` takes minutes.
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if let Ok(e) = quod_expr::parse(&src) {
                k.answer(&e, quod_num::work::Limits { units: Some(20_000_000), bytes: Some(1 << 30), ..Default::default() }).show();
            }
        }));
        assert!(done.is_ok(), "{src}");
    }
}
