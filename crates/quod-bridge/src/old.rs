//! Calls into the old engine: its built-in functions with arguments that the kernel has evaluated.
use quod_check as check;
use quod_engine::answer::{Answer, Grade};
use quod_engine::verdict::Verdict;
use quod_engine::{arith::canon, diff, verify, Engine};
use quod_expr::{sym, Expr, Node};
use quod_kernel::{Basis, Cx, Found, Kind, Out, Step, Stop};
use quod_num::Rat;

pub type R = Result<Out, Stop>;

/// The old engine's value of the call, with its caveats, or `None` if it leaves the call as it is.
pub fn ask(cx: &mut Cx, name: &str, a: &[Expr]) -> Result<Option<(Expr, Vec<String>)>, Stop> {
    let mut failed = None;
    let (r, said) = {
        // Names and functions of the user are none of its business: their values come from here.
        let mut host = |e: &Expr| cx.value(e).map_err(|s| failed = Some(s)).ok();
        let mut en = Engine::hosted(&mut host);
        (en.lend(name, a), std::mem::take(&mut en.warnings))
    };
    if let Some(s) = failed {
        return Err(s);
    }
    // The meter of the kernel may have run out, or somebody pressed stop.
    cx.spend(200)?;
    match r {
        Ok(v) => Ok(v.map(|v| (v, said))),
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
fn done(cx: &mut Cx, v: Expr, a: &[Expr]) -> R {
    if machine_made(&v, a) {
        cx.machine();
    }
    Ok(Out::Eval(v))
}
/// Lists, strings, tests and whole numbers: the rule is the definition.
pub fn define(cx: &mut Cx, name: &str, a: &[Expr]) -> R {
    match ask(cx, name, a)? {
        Some((v, said)) => {
            said.iter().for_each(|s| cx.note(format!("{s}.")));
            done(cx, v, a)
        }
        None => Ok(Out::Same),
    }
}
/// The same for functions that take a list apart. A name that may still stand for a list is left alone.
pub fn list(cx: &mut Cx, name: &str, a: &[Expr]) -> R {
    // `Flatten` counts levels.
    let odd = name == "Flatten" && a.get(1).is_some_and(|n| n.as_i64().is_none() && !n.is(sym::INFINITY));
    if odd || a.first().is_some_and(|x| cx.is_open(x)) { Ok(Out::Same) } else { define(cx, name, a) }
}
/// Functions that are given a function first and then a list.
pub fn over(cx: &mut Cx, name: &str, a: &[Expr]) -> R {
    // `Array` counts, and takes no list of counts.
    let odd = name == "Array" && a.get(1).is_some_and(|n| n.as_i64().is_none());
    if odd || a.get(1).is_some_and(|x| cx.is_open(x)) { Ok(Out::Same) } else { define(cx, name, a) }
}
/// Mathematical functions: what they become is an identity, so it is shown to the checker, and the result is as good as
/// what the checker says.
pub fn function(cx: &mut Cx, name: &str, a: &[Expr]) -> R {
    if a.iter().any(has_real) {
        // The numeric form of the entry has better manners: it never says 0 for a number that is only small.
        let numbers = a.iter().all(|x| x.as_real().is_some() || x.as_rat().is_some());
        let x: Vec<f64> = a.iter().filter_map(|x| x.as_real().or_else(|| x.as_rat().map(|r| r.to_f64()))).collect();
        if numbers && crate::numeric::find(name).is_some_and(|f| f.real(&x).is_finite()) {
            return Ok(Out::Same);
        }
    }
    let Some((v, _)) = ask(cx, name, a)? else { return Ok(Out::Same) };
    if machine_made(&v, a) {
        return done(cx, v, a);
    }
    let call = Expr::call(name, a.to_vec());
    if let Some(p) = check::equal(&call, &v) {
        p.conditions().iter().try_for_each(|c| cx.need(c.clone()))?;
    } else if !inverse(name, a, &v) {
        let verdict = verify::equal(&call, &v, "");
        if verdict.is_contradicted() {
            return cx.refuse(Kind::Unsupported, "Two ways of computing this value disagree, so it is not shown");
        }
        cx.rests_on(if verdict.grade() == Grade::Checked { Basis::Sampled } else { Basis::Unchecked });
    }
    Ok(Out::Eval(v))
}
/// Is `v` the angle that the inverse function means? It is if it lies in the right range and has the right sine, by the
/// definition of these functions.
fn inverse(name: &str, a: &[Expr], v: &Expr) -> bool {
    let ([x], Some(of)) = (a, name.strip_prefix("Arc").filter(|f| matches!(*f, "Sin" | "Cos" | "Tan"))) else { return false };
    let r = if v.is_int(0) { Some(Rat::zero()) } else { canon(&Expr::fn2(sym::TIMES, v.clone(), Expr::fn2(sym::POWER, Expr::symbol(sym::PI), Expr::from(-1)))).as_rat() };
    let half = Rat::frac(1, 2);
    let inside = r.is_some_and(|r| match of {
        "Sin" => r.abs() <= half,
        "Cos" => !r.is_neg() && r <= Rat::one(),
        _ => r.abs() < half,
    });
    inside && check::equal(&Expr::call(of, vec![v.clone()]), x).is_some()
}
/// Anything that looks for an answer: the value, what an independent test says about it, and the conditions.
pub fn search(cx: &mut Cx, name: &str, a: &[Expr]) -> Result<Found, Stop> {
    let Some((v, said)) = ask(cx, name, a)? else { return Ok(Found::Nothing) };
    judge(cx, name, a, v, &said)
}
/// Another way to write the first argument. If there is no better one, it is its own.
pub fn form(cx: &mut Cx, name: &str, a: &[Expr]) -> Result<Found, Stop> {
    if let [e, p] = a {
        // `name[e, x]` for other functions is a question about `x`.
        if name.ends_with("Simplify") {
            return Ok(Found::Again(Expr::call("Assuming", vec![p.clone(), Expr::call(name, vec![e.clone()])])));
        }
    }
    let Some((v, said)) = ask(cx, name, a)? else { return Ok(Found::Nothing) };
    // Unchanged after a search that gave up is not the same as finished.
    if v == a[0] && said.is_empty() { Ok(Found::Again(v)) } else { judge(cx, name, a, v, &said) }
}
pub fn judge(cx: &mut Cx, name: &str, a: &[Expr], v: Expr, said: &[String]) -> Result<Found, Stop> {
    let args: Vec<Expr> = a.iter().map(canon).collect();
    let mut out = Answer::new("");
    let verdict = verify::verify(&verify::Question { head: name, typed: a, args: &args, warned: !said.is_empty() }, &v, &mut out);
    // An outer limit may have ended the test in the middle.
    cx.spend(200)?;
    said.iter().filter(|s| out.words.as_ref() != Some(s)).for_each(|s| cx.note(format!("{s}.")));
    grade(cx, a, v, verdict, out)
}
pub fn grade(cx: &mut Cx, a: &[Expr], v: Expr, verdict: Verdict, out: Answer) -> Result<Found, Stop> {
    if verdict.is_contradicted() {
        return cx.refuse(Kind::Unsupported, out.words.unwrap_or("A value was found, but an independent test disagrees with it, so it is not shown".into()));
    }
    for c in out.conditions.iter().chain(&verdict.conditions) {
        cx.need(c.clone())?;
    }
    out.words.iter().chain(&out.notes).for_each(|n| cx.note(n.clone()));
    if cx.explains() {
        out.steps.iter().for_each(|s| cx.step(step(s)));
    }
    // The test may have cut a decimal down to the digits it can vouch for.
    let v = out.result.filter(|r| v.as_real().is_some() && r.as_real().is_some()).unwrap_or(v);
    let sampled = verdict.grade() == Grade::Checked;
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
