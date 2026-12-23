//! The language itself: the evaluator, definitions, scoping, control and patterns.
pub(crate) mod defs;
pub(crate) mod eval;
pub(crate) mod lower;
mod order;
mod pat;

use crate::prov::{guard, Basis::*, Prov, Val};
use crate::registry::{attr::*, f, later, Function, Out, Package};
use crate::{Cx, Kind, Stop};
use quod_expr::{flag, sym, Expr};
use quod_num::work;

type R = Result<Out, Stop>;
const NAMES: u32 = HOLD_ALL;

pub const PACKAGE: Package = Package { name: "language", version: env!("CARGO_PKG_VERSION"), functions: FUNCTIONS, prelude: "" };

const FUNCTIONS: &[Function] = &[
    later("Clear", "Clear[f] forgets the definitions of f"),
    later("ClearAll", "ClearAll[f] forgets the definitions and attributes of f"),
    later("Unset", "x =. forgets the value of x"),
    later("SetAttributes", "SetAttributes[f, a] gives f the attribute a"),
    later("ClearAttributes", "ClearAttributes[f, a] takes the attribute a from f"),
    later("UpSet", "f[g[x]] ^= v is a definition kept with g"),
    later("UpSetDelayed", "f[g[x]] ^:= v is a definition kept with g"),
    later("TagSet", "g /: f[g[x]] = v is a definition kept with g"),
    later("TagSetDelayed", "g /: f[g[x]] := v is a definition kept with g"),
    later("For", "For[start, test, step, body] is a loop"),
    f("Rule", "a -> b replaces a by b"),
    f("RuleDelayed", "a :> b replaces a by b, evaluated after the replacement").attrs(HOLD_REST),
    f("Blank", "_ stands for any expression"),
    f("BlankSequence", "__ stands for one or more expressions"),
    f("BlankNullSequence", "___ stands for any number of expressions"),
    f("Pattern", "x_ gives the matching expression the name x").attrs(HOLD_FIRST),
    f("PatternTest", "p?f matches p where f gives True").attrs(HOLD_REST),
    f("Condition", "p /; c matches p where c is True").attrs(HOLD_ALL),
    f("Function", "Function[x, body] or body& is a function without a name").attrs(HOLD_ALL),
    f("Hold", "Hold[e] keeps e unevaluated").attrs(HOLD_ALL),
    f("HoldComplete", "HoldComplete[e] keeps e exactly as it is").attrs(HOLD_COMPLETE),
    f("If", "If[c, a, b] gives a if c is True and b if it is False").attrs(HOLD_REST).args(2, 4).core(),
    f("CompoundExpression", "a; b does a, then gives b").attrs(NAMES).core(),
    f("Set", "x = v gives x the value v").attrs(HOLD_FIRST | ACTS).args(2, 2).core(),
    f("SetDelayed", "x := v evaluates v each time x is used").attrs(HOLD_ALL | ACTS).args(2, 2).core(),
    f("Module", "Module[{x = v}, body] has variables of its own").attrs(HOLD_ALL).args(2, 2).core(),
    f("With", "With[{x = v}, body] puts v in place of x").attrs(HOLD_ALL).args(2, 2).core(),
    f("Block", "Block[{x = v}, body] gives x another value for a while").attrs(HOLD_ALL).args(2, 2).core(),
    f("While", "While[c, body] repeats body while c is True").attrs(HOLD_ALL).args(1, 2).core(),
    f("Do", "Do[body, {i, a, b}] repeats body").attrs(HOLD_ALL).args(2, 2).core(),
    f("Table", "Table[e, {i, a, b}] lists values").attrs(HOLD_ALL).args(2, 2).core().examples(&[("Table[i^2,{i,3}]", "{1,4,9}")]),
    f("Sum", "Sum[e, {i, a, b}] adds values").attrs(HOLD_ALL).args(2, 2).core().examples(&[("Sum[i,{i,10}]", "55")]),
    f("Catch", "Catch[e] gives what e throws").attrs(HOLD_ALL).args(1, 1).core(),
    f("Break", "Break[] leaves a loop").attrs(ACTS).args(0, 0).core(),
    f("Continue", "Continue[] starts the next round of a loop").attrs(ACTS).args(0, 0).core(),
    f("Evaluate", "Evaluate[e] is evaluated even where arguments are held").args(1, 1).core(),
    f("And", "a && b").attrs(HOLD_ALL).core(),
    f("Or", "a || b").attrs(HOLD_ALL).core(),
    f("SameQ", "a === b").run(Exact, |_, a| Ok(Out::Done(Expr::bool(a.windows(2).all(|w| w[0] == w[1]))))),
    f("Throw", "Throw[v] gives v to the nearest Catch").attrs(ACTS | GENERIC).args(1, 1).run(Exact, |_, a| Err(Stop::Throw(a[0].clone()))),
    f("Return", "Return[v] leaves a definition").attrs(ACTS | GENERIC).args(0, 1).run(Exact, |_, a| Err(Stop::Return(a.first().cloned().unwrap_or_default()))),
    f("ReleaseHold", "evaluates what is held").attrs(GENERIC).args(1, 1).run(Exact, |_, a| Ok(Out::Eval(match a[0].args_if(sym::HOLD) {
        Some([x]) => x.clone(),
        Some(v) => Expr::of(sym::SEQUENCE, v.to_vec()),
        None => a[0].clone(),
    }))),
    f("ReplaceAll", "e /. rules").args(2, 2).parts(replace).examples(&[("x^2/.x->3", "9"), ("x^2/.{{x->3},{x->4}}", "{9,16}")]),
];

/// Rules with literal left sides. Conditions are rewritten together with the value they belong to, element by element.
fn replace(cx: &mut Cx, a: &[Val]) -> R {
    let r = a[1].expr();
    if !r.is_list() || r.is_empty() || r.args().iter().any(|x| !x.is_list()) {
        return replace_by(cx, &a[0], &a[1]);
    }
    // A list of lists of rules, as an equation solver gives, asks for one result for each of them.
    let mut out = Vec::with_capacity(r.len());
    for (k, x) in r.args().iter().enumerate() {
        match replace_by(cx, &a[0], &Val::new(x.clone(), a[1].prov().part(k)))? {
            Out::Eval(v) => out.push(v),
            _ => return Ok(Out::Same),
        }
    }
    Ok(Out::Eval(guard(Expr::list(out), a[1].prov().level())))
}
fn replace_by(cx: &mut Cx, e: &Val, by: &Val) -> R {
    let rules = by.expr().args_if(sym::LIST).unwrap_or(std::slice::from_ref(by.expr()));
    if rules.iter().any(|r| cx.is_open(r)) {
        // It may still become a rule.
        return Ok(Out::Same);
    }
    if let Some(r) = rules.iter().find(|r| !matches!((r.head_sym(), r.len()), (Some(sym::RULE | sym::RULE_DELAYED), 2))) {
        return cx.refuse(Kind::Input, format!("{} is not a rule such as x -> 2", r.text(60).0));
    }
    cx.spend(rules.len() as u64)?;
    if rules.iter().any(|r| r.args()[0].flags() & flag::PATTERN != 0) {
        return cx.refuse(Kind::Unsupported, "Rules with patterns are not part of the new kernel yet");
    }
    fn go(e: &Expr, rules: &[&Expr]) -> Expr {
        let known = |e: &Expr| {
            work::spend(rules.len() as u64);
            rules.iter().find(|r| r.args()[0] == *e).map(|r| r.args()[1].clone())
        };
        e.rebuild_with(&known, &mut |e| e)
    }
    // A condition says which values the names in it may have. Replacing a name, or `f[1]` for an unknown `f`, says more
    // about them, and the condition is read again. Replacing 0 by 3 changes the value and says nothing about names.
    let names = |e: &Expr| e.head().as_sym().is_some_and(|s| !cx.is_built_in(s));
    let meaning: Vec<&Expr> = rules.iter().filter(|r| { let l = &r.args()[0]; l.as_sym().is_some_and(|s| !cx.is_built_in(s)) || !l.args().is_empty() && names(l) }).collect();
    let rules: Vec<&Expr> = rules.iter().collect();
    fn deep(e: &Expr, p: &Prov, rules: &[&Expr], meaning: &[&Expr], rp: &Prov) -> Expr {
        if p.has_parts() && e.is_list() && !rules.iter().any(|r| r.args()[0] == *e || r.args()[0].is(sym::LIST)) {
            let v = (0..e.len()).map(|k| deep(&e.at(k).unwrap(), &p.part(k), rules, meaning, rp)).collect();
            return guard(Expr::list(v), p.level());
        }
        let w = p.whole();
        let q = w.conds().iter().fold(w.unconditional(), |q, c| {
            let p = Prov::cond(go(&c.pred, meaning), c.why);
            // To replace a call is to look at it.
            let call = c.call.as_ref().filter(|f| !rules.iter().any(|r| r.args()[0].any(&mut |t| t == *f)));
            q.and(&call.map_or(p.clone(), |f| p.open(&go(f, rules))))
        });
        guard(go(e, rules), q.and(rp))
    }
    Ok(Out::Eval(deep(e.expr(), e.prov(), &rules, &meaning, &by.prov().whole())))
}
