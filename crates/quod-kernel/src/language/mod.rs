//! The language itself: the evaluator, definitions, scoping, control and patterns.
pub(crate) mod defs;
pub(crate) mod eval;
pub(crate) mod lower;
pub(crate) mod fit;
mod checks;
mod desk;
mod more;
mod order;
pub(crate) mod pat;
mod random;
mod search;
pub(crate) mod session;
mod trace;
pub(crate) mod view;

use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out, Package, Resume};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr, Sym};
use search::{scan, turned, Want::{self, Count, FirstCase, FirstPosition, Free, Match, Member, Position}};

type R = Result<Out, Stop>;
const NAMES: u32 = HOLD_ALL;

pub const PACKAGE: Package = Package { name: "language", version: env!("CARGO_PKG_VERSION"), functions: &ALL, prelude: more::PRELUDE };

/// The tables of this folder in one.
const ALL: [Function; FUNCTIONS.len() + session::FUNCTIONS.len() + random::FUNCTIONS.len() + more::FUNCTIONS.len() + checks::FUNCTIONS.len() + desk::FUNCTIONS.len() + trace::FUNCTIONS.len()] =
    crate::registry::joined(&[FUNCTIONS, session::FUNCTIONS, random::FUNCTIONS, &more::FUNCTIONS, checks::FUNCTIONS, desk::FUNCTIONS, trace::FUNCTIONS]);

const FUNCTIONS: &[Function] = &[
    f("Clear", "Clear[f] forgets the definitions of f, and Clear[\"tmp*\"] those of all names that begin with tmp").attrs(HOLD_ALL | ACTS).run(Exact, |cx, a| cx.kernel()?.clear(a, false)),
    f("ClearAll", "ClearAll[f] forgets the definitions, attributes and options of f").attrs(HOLD_ALL | ACTS).run(Exact, |cx, a| cx.kernel()?.clear(a, true)),
    f("Remove", "Remove[f] forgets everything about f").attrs(HOLD_ALL | ACTS).run(Exact, |cx, a| cx.kernel()?.clear(a, true)),
    f("Unset", "x =. forgets the value of x, and f[2] =. one definition").attrs(HOLD_FIRST | ACTS).args(1, 1).core(),
    f("TagUnset", "g /: f[g[x]] =. forgets a definition kept with g").attrs(HOLD_ALL | ACTS).args(2, 2).core(),
    f("UpSet", "f[g[x]] ^= v is a definition kept with g").attrs(HOLD_FIRST | ACTS | SEQ_HOLD).args(2, 2).core(),
    f("UpSetDelayed", "f[g[x]] ^:= v is a definition kept with g").attrs(HOLD_ALL | ACTS | SEQ_HOLD).args(2, 2).core(),
    f("TagSet", "g /: f[g[x]] = v is a definition kept with g").attrs(HOLD_ALL | ACTS | SEQ_HOLD).args(3, 3).core(),
    f("TagSetDelayed", "g /: f[g[x]] := v is a definition kept with g").attrs(HOLD_ALL | ACTS | SEQ_HOLD).args(3, 3).core(),
    f("Increment", "x++ adds 1 to x and gives the old value").attrs(HOLD_FIRST | ACTS).args(1, 1).core(),
    f("Decrement", "x-- subtracts 1 from x and gives the old value").attrs(HOLD_FIRST | ACTS).args(1, 1).core(),
    f("PreIncrement", "++x adds 1 to x and gives the new value").attrs(HOLD_FIRST | ACTS).args(1, 1).core(),
    f("PreDecrement", "--x subtracts 1 from x and gives the new value").attrs(HOLD_FIRST | ACTS).args(1, 1).core(),
    f("AddTo", "x += v adds v to x").attrs(HOLD_FIRST | ACTS).args(2, 2).core(),
    f("SubtractFrom", "x -= v subtracts v from x").attrs(HOLD_FIRST | ACTS).args(2, 2).core(),
    f("TimesBy", "x *= v multiplies x by v").attrs(HOLD_FIRST | ACTS).args(2, 2).core(),
    f("DivideBy", "x /= v divides x by v").attrs(HOLD_FIRST | ACTS).args(2, 2).core(),
    f("Attributes", "how f treats its arguments").attrs(HOLD_ALL).args(1, 1).run(Exact, |cx, a| cx.kernel()?.attributes(a)).examples(&[("Attributes[Plus]", "{Flat, Listable, NumericFunction, OneIdentity, Orderless, Protected}")]),
    f("SetAttributes", "SetAttributes[f, a] gives f the attribute a").attrs(HOLD_FIRST | ACTS).args(2, 2).run(Exact, |cx, a| cx.kernel()?.set_attributes(a, true)),
    f("ClearAttributes", "ClearAttributes[f, a] takes the attribute a from f").attrs(HOLD_FIRST | ACTS).args(2, 2).run(Exact, |cx, a| cx.kernel()?.set_attributes(a, false)),
    f("Protect", "Protect[f] keeps f as it is").attrs(HOLD_ALL | ACTS).run(Exact, |cx, a| cx.kernel()?.protect(a, true)),
    f("Unprotect", "Unprotect[f] allows changes to f again").attrs(HOLD_ALL | ACTS).run(Exact, |cx, a| cx.kernel()?.protect(a, false)),
    f("OwnValues", "the value of a name, as a rule").attrs(HOLD_ALL).args(1, 1).run(Exact, |cx, a| cx.kernel()?.values_of("OwnValues", a)),
    f("DownValues", "the definitions of f[...], as rules").attrs(HOLD_ALL).args(1, 1).run(Exact, |cx, a| cx.kernel()?.values_of("DownValues", a)),
    f("SubValues", "the definitions of f[...][...], as rules").attrs(HOLD_ALL).args(1, 1).run(Exact, |cx, a| cx.kernel()?.values_of("SubValues", a)),
    f("UpValues", "the definitions for calls with g among the arguments, as rules").attrs(HOLD_ALL).args(1, 1).run(Exact, |cx, a| cx.kernel()?.values_of("UpValues", a)),
    f("ValueQ", "does the name or the call have a value?").attrs(HOLD_ALL).args(1, 1).run(Exact, value_q),
    f("Options", "Options[f] are the options of f and their default values").args(1, 2).run(Exact, |cx, a| cx.kernel()?.options(a)),
    f("SetOptions", "SetOptions[f, a -> 1] changes a default value").attrs(ACTS).args(1, usize::MAX).run(Exact, |cx, a| cx.kernel()?.set_options(a)),
    f("OptionValue", "OptionValue[a] is the value of the option a in a definition with OptionsPattern[]").args(1, 3).run(Exact, |cx, a| cx.kernel()?.option_value(a)),
    f("FilterRules", "FilterRules[rules, Options[f]] keeps the rules that f knows").args(2, 2).run(Exact, filter_rules).examples(&[("FilterRules[{a->1,b->2},{b->0}]", "{b->2}")]),
    f("Default", "Default[f] is what x_. stands for in f[x_.] when it is missing").args(1, 3).run(Exact, |cx, a| cx.kernel()?.default_value(a)).examples(&[("Default[Times]", "1")]),
    f("MessageName", "f::name is a text that belongs to f").attrs(HOLD_FIRST | FORM).args(2, 2).run(Exact, |cx, a| Ok(cx.kernel()?.text_of(a).map_or(Out::Same, Out::Done))),
    f("Message", "Message[f::name, x] shows the text f::name with x put in place of `1`").attrs(HOLD_FIRST).args(1, usize::MAX).run(Exact, message),
    f("Rule", "a -> b replaces a by b").attrs(SEQ_HOLD),
    f("RuleDelayed", "a :> b replaces a by b, evaluated after the replacement").attrs(HOLD_REST | SEQ_HOLD),
    f("TwoWayRule", "a <-> b"),
    f("Dispatch", "Dispatch[rules] is another way to write a list of rules; long lists are fast without it").args(1, 1).run(Exact, |_, a| Ok(Out::Done(a[0].clone()))),
    f("Blank", "_ stands for any expression"),
    f("BlankSequence", "__ stands for one or more expressions"),
    f("BlankNullSequence", "___ stands for any number of expressions"),
    f("Pattern", "x_ gives the matching expression the name x").attrs(HOLD_FIRST),
    f("PatternTest", "p?f matches p where f gives True").attrs(HOLD_REST),
    f("Condition", "p /; c matches p where c is True").attrs(HOLD_ALL),
    f("Alternatives", "p | q matches what p or q matches"),
    f("Except", "Except[p] matches what p does not match, and Except[p, q] what q matches and p does not"),
    f("Repeated", "p.. matches one or more that match p"),
    f("RepeatedNull", "p... matches any number that match p"),
    f("Optional", "x_:v matches an argument that may be missing, and then stands for v"),
    f("PatternSequence", "PatternSequence[p, q] matches a p followed by a q"),
    f("OrderlessPatternSequence", "OrderlessPatternSequence[p, q] matches p and q in any order"),
    f("Longest", "Longest[p] tries the longest sequence first"),
    f("Shortest", "Shortest[p] tries the shortest sequence first"),
    f("OptionsPattern", "OptionsPattern[] matches options such as a -> 1"),
    f("KeyValuePattern", "KeyValuePattern[{a -> x_}] matches associations and lists of rules with these keys"),
    f("Verbatim", "Verbatim[p] matches p itself"),
    f("HoldPattern", "HoldPattern[p] matches like p and keeps it unevaluated").attrs(HOLD_ALL),
    f("Function", "Function[x, body] or body& is a function without a name").attrs(HOLD_ALL),
    f("Hold", "Hold[e] keeps e unevaluated").attrs(HOLD_ALL),
    f("HoldForm", "HoldForm[e] keeps e unevaluated and is written as e").attrs(HOLD_ALL),
    f("Unevaluated", "f[Unevaluated[e]] gives e to f as it is").attrs(HOLD_COMPLETE),
    f("HoldComplete", "HoldComplete[e] keeps e exactly as it is").attrs(HOLD_COMPLETE),
    f("If", "If[c, a, b] gives a if c is True and b if it is False").attrs(HOLD_REST).args(2, 4).core(),
    f("CompoundExpression", "a; b does a, then gives b").attrs(NAMES).core(),
    f("Set", "x = v gives x the value v").attrs(HOLD_FIRST | ACTS | SEQ_HOLD).args(2, 2).core(),
    f("SetDelayed", "x := v evaluates v each time x is used").attrs(HOLD_ALL | ACTS | SEQ_HOLD).args(2, 2).core(),
    f("Module", "Module[{x = v}, body] has variables of its own").attrs(HOLD_ALL).args(2, 2).core(),
    f("With", "With[{x = v}, body] puts v in place of x").attrs(HOLD_ALL).args(2, usize::MAX).core(),
    f("Block", "Block[{x = v}, body] gives x another value for a while").attrs(HOLD_ALL).args(2, 2).core(),
    f("While", "While[c, body] repeats body while c is True").attrs(HOLD_ALL).args(1, 2).core(),
    f("For", "For[start, test, step, body] is a loop").attrs(HOLD_ALL).args(3, 4).core(),
    f("Do", "Do[body, {i, a, b}] repeats body").attrs(HOLD_ALL).args(2, usize::MAX).core(),
    f("Table", "Table[e, {i, a, b}] lists values").attrs(HOLD_ALL).args(2, usize::MAX).core().examples(&[("Table[i^2,{i,3}]", "{1,4,9}"), ("Table[i+j,{i,2},{j,2}]", "{{2,3},{3,4}}")]),
    f("Sum", "Sum[e, {i, a, b}] adds values").attrs(HOLD_ALL).args(2, usize::MAX).core().examples(&[("Sum[i,{i,10}]", "55")]),
    f("Product", "Product[e, {i, a, b}] multiplies values").attrs(HOLD_ALL).args(2, usize::MAX).core().examples(&[("Product[i,{i,5}]", "120")]),
    f("Which", "Which[t1, a, t2, b] gives the value after the first test that is True").attrs(HOLD_ALL).core().examples(&[("Which[1>2,a,2>1,b]", "b")]),
    f("Switch", "Switch[e, p1, a, p2, b] gives the value after the first form that e matches").attrs(HOLD_REST).args(3, usize::MAX).core().examples(&[("Switch[3,_Symbol,a,_Integer,b]", "b")]),
    f("Catch", "Catch[e] gives what e throws, and Catch[e, form] what it throws with a tag that matches form").attrs(HOLD_FIRST).args(1, 3).core(),
    f("Check", "Check[e, v] gives v if something went wrong with e, and Check[e, v, f::a] if that was this message").attrs(HOLD_ALL).args(2, usize::MAX).core(),
    f("Quiet", "Quiet[e] does not show the notes that e gives, and Quiet[e, f::a] not this message").attrs(HOLD_ALL).args(1, 3).core(),
    f("Goto", "Goto[t] goes to Label[t] among the statements around it").attrs(HOLD_FIRST | ACTS).args(1, 1).core(),
    f("Abort", "Abort[] ends the whole computation; its value is $Aborted").attrs(ACTS).args(0, 0).core(),
    f("CheckAbort", "CheckAbort[e, v] gives v if Abort[] was used in e").attrs(HOLD_ALL).args(2, 2).core(),
    f("AbortProtect", "AbortProtect[e] finishes e before an Abort[] in it counts").attrs(HOLD_FIRST).args(1, 1).core(),
    f("WithCleanup", "WithCleanup[e, last] does last after e, also if e is left by Throw or the like").attrs(HOLD_ALL).args(2, 3).core(),
    f("Nothing", "vanishes from a list: {1, Nothing, 2} is {1, 2}").on_head(|_, h, _| Ok(Out::Done(h.clone()))),
    f("General", "General::name is the text of a message that has no text of its own"),
    f("Format", "Format[f[x_]] := e says how Print and ToString write f[x]").args(1, 2).run(Exact, |_, a| Ok(Out::Done(a[0].clone()))),
    f("Break", "Break[] leaves a loop").attrs(ACTS).args(0, 0).core(),
    f("Continue", "Continue[] starts the next round of a loop").attrs(ACTS).args(0, 0).core(),
    f("Evaluate", "Evaluate[e] is evaluated even where arguments are held").args(1, 1).core(),
    f("And", "a && b").attrs(HOLD_ALL).core(),
    f("Or", "a || b").attrs(HOLD_ALL).core(),
    f("SameQ", "a === b").run(Exact, |_, a| Ok(Out::Done(Expr::bool(a.windows(2).all(|w| w[0] == w[1]))))),
    f("UnsameQ", "a =!= b").run(Exact, |cx, a| {
        // No two of them are the same.
        cx.spend(8 * a.len() as u64)?;
        let mut seen = std::collections::HashSet::new();
        Ok(Out::Done(Expr::bool(a.iter().all(|x| seen.insert(x)))))
    }),
    f("TrueQ", "is it True?").args(1, 1).run(Exact, |cx, a| {
        if cx.is_open(&a[0]) || !a[0].is(sym::TRUE) && !a[0].is(sym::FALSE) {
            cx.st_mut().used.join(&eval::Kernel::undecided(&a[0], true));
        }
        Ok(Out::Done(Expr::bool(a[0].is(sym::TRUE))))
    }),
    f("Head", "Head[f[x]] is f").args(1, 2).run(Exact, |cx, a| Ok(match a {
        [e, f] => Out::Eval(Expr::apply(f.clone(), vec![view::head(e).clone()])),
        _ if a[0].as_sym().is_none() && cx.is_open(&a[0]) => Out::Same,
        _ => Out::Eval(view::head(&a[0]).clone()),
    })).examples(&[("Head[{1,2}]", "List")]),
    f("AtomQ", "does it have no parts?").args(1, 1).run(Exact, |_, a| Ok(Out::Done(Expr::bool(view::is_atom(&a[0]))))),
    f("Identity", "Identity[e] is e").attrs(GENERIC).args(1, 1).run(Exact, |_, a| Ok(Out::Done(a[0].clone()))),
    f("Composition", "(f @* g)[x] is f[g[x]]").attrs(GENERIC | FORM | FLAT | ONE_IDENTITY).run(Exact, |_, a| Ok(composed(a, sym::COMPOSITION))).on_head(|_, f, a| {
        Ok(Out::Eval(f.args().iter().rev().fold(Expr::of(sym::SEQUENCE, a.to_vec()), |x, f| Expr::apply(f.clone(), vec![x]))))
    }).examples(&[("Composition[f,g][x]", "f[g[x]]")]),
    f("RightComposition", "(f /* g)[x] is g[f[x]]").attrs(GENERIC | FORM | FLAT | ONE_IDENTITY).run(Exact, |_, a| Ok(composed(a, sym::RIGHT_COMPOSITION))).on_head(|_, f, a| {
        Ok(Out::Eval(f.args().iter().fold(Expr::of(sym::SEQUENCE, a.to_vec()), |x, f| Expr::apply(f.clone(), vec![x]))))
    }).examples(&[("RightComposition[f,g][x]", "g[f[x]]")]),
    f("Throw", "Throw[v] gives v to the nearest Catch, and Throw[v, tag] to the nearest one for that tag").attrs(ACTS | GENERIC).args(1, 2).run(Exact, |_, a| Err(Stop::Throw(a[0].clone(), a.get(1).cloned()))),
    f("Return", "Return[v] leaves a definition, and Return[v, Module] the nearest Module").attrs(ACTS | GENERIC).args(0, 2).run(Exact, |_, a| Err(Stop::Return(a.first().cloned().unwrap_or_default(), a.get(1).cloned()))),
    f("ReleaseHold", "evaluates what is held").attrs(GENERIC).args(1, 1).run(Exact, |_, a| Ok(Out::Eval(match (a[0].head_sym(), a[0].args()) {
        (Some(sym::HOLD | sym::HOLD_FORM | sym::HOLD_COMPLETE | sym::HOLD_PATTERN), [x]) => x.clone(),
        (Some(sym::HOLD | sym::HOLD_FORM | sym::HOLD_COMPLETE | sym::HOLD_PATTERN), v) => Expr::of(sym::SEQUENCE, v.to_vec()),
        _ => a[0].clone(),
    }))),
    f("MatchQ", "MatchQ[e, p]: does e match the pattern p?").args(1, 2).run(Exact, |cx, a| scan(cx, a, Match)).on_head(turned).examples(&[("MatchQ[{1,2},{_Integer..}]", "True")]),
    f("Cases", "Cases[e, p] lists the elements that match p, and Cases[e, p -> r] what the rule makes of them").attrs(STANDS).args(1, 5).run(Exact, |cx, a| scan(cx, a, Want::Cases)).on_head(turned).examples(&[("Cases[{1,a,2},_Integer]", "{1,2}")]),
    f("Count", "Count[e, p] is how many elements match p").attrs(STANDS).args(1, 4).run(Exact, |cx, a| scan(cx, a, Count)).on_head(turned).examples(&[("Count[{1,a,2},_Integer]", "2")]),
    f("Position", "Position[e, p] lists the places of the parts that match p").attrs(STANDS).args(1, 5).run(Exact, |cx, a| scan(cx, a, Position)).on_head(turned).examples(&[("Position[{a,b,a},a]", "{{1},{3}}")]),
    f("FirstCase", "FirstCase[e, p, d] is the first element that matches p, or d if there is none").attrs(HOLD_REST | STANDS).args(1, 5).run(Exact, |cx, a| first(cx, a, FirstCase)).on_head(turned).examples(&[("FirstCase[{a,1,2},_Integer]", "1")]),
    f("FirstPosition", "FirstPosition[e, p, d] is the place of the first part that matches p").attrs(HOLD_REST | STANDS).args(1, 5).run(Exact, |cx, a| first(cx, a, FirstPosition)).on_head(turned).examples(&[("FirstPosition[{a,1,2},_Integer]", "{2}")]),
    f("DeleteCases", "DeleteCases[e, p] leaves out the elements that match p").attrs(STANDS).args(1, 5).run(Exact, search::delete_cases).on_head(turned).examples(&[("DeleteCases[{1,a,2},_Integer]", "{a}")]),
    f("FreeQ", "FreeQ[e, p]: does no part of e match p?").args(1, 4).run(Exact, |cx, a| scan(cx, a, Free)).on_head(turned).examples(&[("FreeQ[a+b,c]", "True")]),
    f("MemberQ", "MemberQ[e, p]: does an element of e match p?").attrs(STANDS).args(1, 4).run(Exact, |cx, a| scan(cx, a, Member)).on_head(turned).examples(&[("MemberQ[{1,2},2]", "True")]),
    f("ReplaceAll", "e /. rules").args(1, 2).parts(search::replace_all).on_head(turned).examples(&[("x^2/.x->3", "9"), ("{1,a}/.n_Integer->n+1", "{2,a}")]),
    f("ReplaceRepeated", "e //. rules uses the rules until nothing changes any more; MaxIterations -> n stops after n rounds").attrs(GENERIC).args(1, 3).run(Exact, search::replace_repeated).on_head(turned).examples(&[("f[f[x]]//.f[y_]->y", "x")]),
    f("Replace", "Replace[e, rules] uses the rules on e as a whole, and Replace[e, rules, levels] on the parts there").args(1, 4).run(Exact, search::replace).on_head(turned).examples(&[("Replace[{1,x},x->2,{1}]", "{1,2}")]),
    f("ReplaceList", "ReplaceList[e, rules] lists the results of all ways in which the rules fit e").attrs(STANDS).args(1, 3).run(Exact, search::replace_list).on_head(turned).examples(&[("ReplaceList[{a,b},{x__,y__}->{y,x}]", "{{b,a}}")]),
];

/// In `f @* g` and `f /* g` the function that does nothing can be left out.
fn composed(a: &[Expr], h: Sym) -> Out {
    let v: Vec<Expr> = a.iter().filter(|f| !f.is(sym::IDENTITY)).cloned().collect();
    match &v[..] {
        [] => Out::Done(Expr::symbol(sym::IDENTITY)),
        [f] => Out::Done(f.clone()),
        _ if v.len() < a.len() => Out::Done(Expr::of(h, v)),
        _ => Out::Same,
    }
}
fn value_q(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(s) = a[0].as_sym() {
        let yes = cx.kernel()?.has_value(s);
        return Ok(Out::Done(Expr::bool(yes)));
    }
    if a[0].is_atom() {
        return Ok(Out::Done(Expr::bool(false)));
    }
    Ok(Out::Then(a[0].clone(), Box::new(Valued(a[0].clone()))))
}
struct Valued(Expr);
impl Resume for Valued {
    fn resume(self: Box<Self>, _: &mut Cx, v: Expr) -> R {
        Ok(Out::Done(Expr::bool(v != self.0)))
    }
}
/// The pattern of `FirstCase` is evaluated, and the default only if it is needed.
fn first(cx: &mut Cx, a: &[Expr], want: Want) -> R {
    match a {
        // Said here, because a question that waits for the pattern can't be handed back any more.
        [e, ..] if cx.is_open(e) => Ok(Out::Same),
        [e, p, rest @ ..] => Ok(Out::Then(Expr::list(vec![p.clone()]), Box::new(First(e.clone(), rest.to_vec(), want)))),
        _ => Ok(Out::Same),
    }
}
struct First(Expr, Vec<Expr>, Want);
impl Resume for First {
    fn resume(self: Box<Self>, cx: &mut Cx, p: Expr) -> R {
        let a: Vec<Expr> = [self.0].into_iter().chain(p.args().iter().cloned()).chain(self.1).collect();
        scan(cx, &a, self.2)
    }
}
fn filter_rules(cx: &mut Cx, a: &[Expr]) -> R {
    if cx.is_open(&a[0]) || cx.is_open(&a[1]) && a[1].as_sym().is_none() {
        return Ok(Out::Same);
    }
    let name = |e: &Expr| e.as_str().map(str::to_string).unwrap_or_else(|| e.to_string());
    let of = |e: &Expr| if matches!(e.head_sym(), Some(sym::RULE | sym::RULE_DELAYED)) { name(&e.args()[0]) } else { name(e) };
    let wanted: std::collections::HashSet<String> = a[1].args_if(sym::LIST).unwrap_or(std::slice::from_ref(&a[1])).iter().map(of).collect();
    cx.spend(8 * a[0].len() as u64)?;
    Ok(Out::Done(Expr::list(a[0].args().iter().filter(|r| wanted.contains(&of(r))).cloned().collect())))
}
fn message(cx: &mut Cx, a: &[Expr]) -> R {
    let text = match a[0].args_if(sym::MESSAGE_NAME) {
        Some(v) if v.len() == 2 => cx.kernel()?.text_of(v),
        _ => return cx.refuse(Kind::Input, "A message has a name such as f::bad"),
    };
    let text = match text {
        None => cx.kernel()?.text_of(&[Expr::sym("General"), a[0].args()[1].clone()]),
        t => t,
    };
    if session::is_off(cx, &a[0]) {
        return Ok(Out::Done(Expr::null()));
    }
    let mut text = text.map_or_else(|| a[0].to_string(), |t| t.as_str().map_or_else(|| t.to_string(), str::to_string));
    for (k, x) in a[1..].iter().enumerate() {
        let x = cx.shown(x, 200)?;
        text = text.replace(&format!("`{}`", k + 1), &x).replacen("``", &x, 1);
    }
    cx.sent(a[0].clone(), text)?;
    Ok(Out::Done(Expr::null()))
}
