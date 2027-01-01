//! Calls into the engine with arguments that the kernel has evaluated: its searches, its rules for functions, and its tests of
//! what was found.
use quod_check as check;
use quod_engine::answer::Answer;
use quod_engine::verdict::{Grade, Verdict};
use quod_engine::{arith::canon, diff, searches, verify};
use quod_expr::{sym, Expr, Node, Sym};
use quod_kernel::{Basis, Cx, Found, Kind, Out, Step, Stop};

pub type R = Result<Out, Stop>;

/// What the search of this name finds, with its caveats, or `None`.
pub fn ask(cx: &mut Cx, name: &str, a: &[Expr]) -> Result<Option<(Expr, Vec<String>)>, Stop> {
    let (args, mut said): (Vec<Expr>, _) = (a.iter().map(canon).collect(), vec![]);
    let (r, stopped) = quod_num::work::limited(searches::WORK, || searches::search(name, &args, &mut said));
    // The meter of the kernel may have run out, or somebody pressed stop.
    cx.spend(200)?;
    match stopped.map_or(r, Err) {
        Ok(v) => Ok(v.filter(|v| !(v.head_name() == Some(name) && v.args() == args)).map(|v| (v, said))),
        Err(text) => {
            let kind = if text.starts_with("This integral diverges") { Kind::Undefined } else if text.contains("stopped") || text.contains("too long") { Kind::Budget } else { Kind::Input };
            cx.refuse(kind, text)
        }
    }
}
fn has_real(e: &Expr) -> bool {
    e.any(&mut |t| matches!(t.node(), Node::Real(_)))
}
/// The value was computed here with machine numbers, and not just moved.
fn machine_made(v: &Expr, a: &[Expr]) -> bool {
    v.any(&mut |t| matches!(t.node(), Node::Real(_)) && !a.iter().any(|x| x.contains(t)))
}
/// Mathematical functions: what they become is an identity, so it is shown to the checker, and the result is as good as
/// what the checker says.
pub fn function(cx: &mut Cx, name: &str, a: &[Expr]) -> R {
    if a.iter().any(has_real) {
        // The numeric form of the entry has better manners: it never says 0 for a number that is only small.
        return Ok(Out::Same);
    }
    let args: Vec<Expr> = a.iter().map(canon).collect();
    let v = canon(&Expr::call(name, args.clone()));
    cx.spend(200)?;
    if v == Expr::call(name, args) {
        return Ok(Out::Same);
    }
    let call = Expr::call(name, a.to_vec());
    if let Some(p) = check::equal(&call, &v) {
        p.conditions().iter().try_for_each(|c| cx.need(c.clone()))?;
    } else {
        let verdict = verify::equal(&call, &v, "");
        if verdict.is_contradicted() {
            return cx.refuse(Kind::Unsupported, "Two ways of computing this value disagree, so it is not shown");
        }
        cx.rests_on(if verdict.grade() == Grade::Checked { Basis::Sampled } else { Basis::Unchecked });
    }
    Ok(Out::Eval(v))
}
/// Anything that looks for an answer: the value, what an independent test says about it, and the conditions.
pub fn search(cx: &mut Cx, name: &str, a: &[Expr]) -> Result<Found, Stop> {
    let Some((v, said)) = ask(cx, name, a)? else { return Ok(Found::Nothing) };
    judge(cx, name, a, v, &said)
}
pub fn judge(cx: &mut Cx, name: &str, a: &[Expr], v: Expr, said: &[String]) -> Result<Found, Stop> {
    let args: Vec<Expr> = a.iter().map(canon).collect();
    let mut out = Answer::default();
    let verdict = verify::verify(&verify::Question { head: name, typed: a, args: &args, warned: !said.is_empty() }, &v, &mut out);
    // An outer limit may have ended the test in the middle.
    cx.spend(200)?;
    out.notes.splice(0..0, said.iter().filter(|s| out.words.as_ref() != Some(s)).map(|s| format!("{s}.")));
    // Where it is proved that no solution is missing, the doubts of the search are settled
    if name == "Solve" && verdict.grade() == Grade::Proved {
        out.notes.retain(|n| !n.contains("there may be others"));
    }
    grade(cx, name, a, v, verdict, out)
}
/// The condition in its shortest form, and `None` for one that always holds: `Abs[s] != 0` says `s != 0`, and
/// `E^(m^2/2) != 0` nothing.
fn needed(cx: &mut Cx, c: &Expr) -> Result<Option<Expr>, Stop> {
    if let Some([l, z]) = c.args_if(sym::UNEQUAL).filter(|a| a[1].is_int(0)) {
        if l.args_if(sym::POWER).is_some_and(|a| a[0].is(sym::E)) {
            return Ok(None);
        }
        if let Some([u]) = l.args_if(sym::ABS) {
            return needed(cx, &Expr::fn2(sym::UNEQUAL, u.clone(), z.clone()));
        }
    }
    Ok(if c.variables().is_empty() && cx.value(c)?.is(sym::TRUE) { None } else { Some(c.clone()) })
}
fn grade(cx: &mut Cx, name: &str, a: &[Expr], v: Expr, verdict: Verdict, out: Answer) -> Result<Found, Stop> {
    if verdict.is_contradicted() {
        return cx.refuse(Kind::Unsupported, out.words.unwrap_or("A value was found, but an independent test disagrees with it, so it is not shown".into()));
    }
    // What a vector was divided by must not be 0
    let mut divided = vec![];
    if matches!(name, "Eigenvectors" | "Eigensystem") {
        v.visit(&mut |t| { if let Some([b, k]) = t.args_if(sym::POWER) { if k.as_rat().is_some_and(|k| k.is_neg()) && !b.variables().is_empty() { divided.push(Expr::fn2(sym::UNEQUAL, b.clone(), 0.into())); } } true });
    }
    for c in out.conditions.iter().chain(&verdict.conditions).chain(&divided) {
        let Some(c) = &needed(cx, c)? else { continue };
        // A derivative that is not defined somewhere is no matter of the formula for it.
        if name == "D" { cx.need(c.clone())? } else { cx.covers(c.clone())? }
    }
    out.words.iter().chain(&out.notes).for_each(|n| cx.note(n.clone()));
    if cx.explains() {
        out.steps.iter().for_each(|s| cx.step(step(s)));
    }
    // The test may have cut a decimal down to the digits it can vouch for.
    let v = out.result.filter(|r| v.as_real().is_some() && r.as_real().is_some()).unwrap_or(v);
    let sampled = verdict.grade() == Grade::Checked;
    let says = match verdict.grade() { Grade::Proved => quod_kernel::Grade::Proved, Grade::Checked => quod_kernel::Grade::Checked, _ => quod_kernel::Grade::Unverified };
    cx.because(Sym::new(name), says, verdict.reason.clone());
    Ok(match verdict.into_proof() {
        Some(p) => Found::Proved(v, p),
        None => {
            let b = if !sampled { Basis::Unchecked } else if machine_made(&v, a) { Basis::Machine } else { Basis::Sampled };
            Found::Weak(v, b)
        }
    })
}
/// The old derivations carry finished sentences.
pub fn step(s: &diff::Step) -> Step {
    let mut t = Step::new("text", s.lhs.clone(), s.rhs.clone()).with(Expr::str(s.rule.clone()));
    t.inner = s.kids.iter().map(step).collect();
    t
}
/// What the checker says about a value that the kernel worked out by rules: a proof, the reason and the conditions,
/// nothing, or that the value is wrong. `args` are the arguments with their values.
pub fn confirm(e: &Expr, args: &[Expr], v: &Expr) -> Result<Option<(quod_check::Proof, String, Vec<Expr>)>, String> {
    let name = e.head_name().unwrap_or("");
    let mut out = Answer::default();
    let (verdict, stopped) = quod_num::work::limited(60_000_000, || match (name, args) {
        ("Less" | "Greater" | "LessEqual" | "GreaterEqual" | "Equal" | "Unequal", _) => verify::comparison(e, v),
        ("Integrate" | "NIntegrate", [_, s]) if s.args_of("List").is_some_and(|s| s.len() == 3) && verify::undefined_piece(&e.args()[0], &s.args()[0], &s.args()[1], &s.args()[2]) != Some(false) => None,
        _ if quod_engine::answer::readable(e) => {
            let sum = if e.variables().is_empty() { check::arithmetic(e, v) } else { None };
            let p = sum.or_else(|| check::equal(e, v)).filter(|p| !p.is_trivial())?;
            Some(Verdict::proved(p, "The checker worked it out again and agrees"))
        }
        _ => Some(verify::verify(&verify::Question { head: name, typed: e.args(), args, warned: false }, v, &mut out)),
    });
    let Some(verdict) = verdict.filter(|_| stopped.is_none()) else { return Ok(None) };
    if verdict.is_contradicted() {
        return Err("A value was found, but an independent test disagrees with it, so it is not shown".into());
    }
    // A proof about real numbers is none for "There are no solutions".
    let less = out.words.as_deref() == Some("There are no real solutions");
    // Of an integral between two ends the checker saw the antiderivative. That nothing breaks between them it did not.
    let ends = matches!(name, "Integrate" | "NIntegrate") && args.get(1).is_some_and(|r| r.is_list());
    if verdict.grade() != Grade::Proved || less || ends {
        return Ok(None);
    }
    let (why, when) = (verdict.reason.clone(), out.conditions.iter().chain(&verdict.conditions).cloned().collect());
    Ok(verdict.into_proof().map(|p| (p, why, when)))
}
