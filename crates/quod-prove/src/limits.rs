//! Limits by their definition: "the limit of (2n + 1)/n is 2", "1/n converges to 0", "n^2 goes to infinity", "the limit of 1/x as x
//! goes to infinity is 0". The words are replaced by what they mean, a sentence with "for every" and "there is". At a number the
//! certificate for limits does it. "It has no limit" is such a sentence too: whatever number is named, there is a distance that
//! the values do not keep to.
use crate::quant::{self, Form, Nested};
use crate::sentence::{self, symbols};
use crate::statement::*;
use crate::{certify, Judged, Outcome};
use quod_expr::Expr;
use quod_num::Rat;

#[derive(Clone, PartialEq, Debug)]
enum Goal { Number(Rat), Infinity, Some, None }
fn infinite(t: &str) -> bool { ["infinity", "∞", "inf", "+infinity", "+∞"].contains(&t) }
/// `as n goes to infinity`: the letter, and the number if it is one
fn way(t: &str) -> Option<(String, Option<Expr>)> {
    let (x, to) = [" goes to ", " tends to ", " approaches ", "->", "→"].iter().find_map(|w| t.split_once(w))?;
    let (x, to) = (x.trim(), to.trim());
    let mut c = x.chars();
    if !c.next().is_some_and(char::is_alphabetic) || c.next().is_some() { return None }
    Some((x.into(), if infinite(to) { None } else { Some(sentence::formula(to)?).filter(|e| e.as_rat().is_some()) }.map_or_else(|| infinite(to).then_some(None), |e| Some(Some(e)))?))
}
/// What is said of the limit at the end of the sentence, without a number
const NONE: [&str; 12] = [" does not have a limit", " has no limit", " does not converge", " diverges", " is divergent", " does not exist", " is not convergent", " do not converge", " have no limit", " doesn't converge", " doesn't exist", " doesn't have a limit"];
const SOME: [&str; 7] = [" converges", " is convergent", " has a limit", " exists", " converge", " have a limit", " exist"];
/// The formula, `x goes to a`, and what the limit is said to be
fn split(t: &str) -> Option<(String, Option<String>, Goal)> {
    let goal = |t: &str| if infinite(t) { Some(Goal::Infinity) } else { Some(Goal::Number(crate::statement::value(&sentence::formula(t)?, &Values::new())?)) };
    // `as x goes to 1, x^2 goes to 1` is the same as `x^2 goes to 1 as x goes to 1`
    if let Some((to, f)) = t.strip_prefix("as ").or(t.strip_prefix("when ")).or(t.strip_prefix("if ")).and_then(|r| r.split_once(", ")).filter(|p| way(p.0).is_some()) { return split(&format!("{f} as {to}")).filter(|s| s.1.as_deref() == Some(to)) }
    let bare = |f: &str| ["the sequence ", "sequence ", "the values of ", "the limit of ", "the function "].iter().find_map(|w| f.strip_prefix(w)).unwrap_or(f).trim().to_string();
    // `(-1)^n has no limit`, `1/x has no limit as x goes to 0`, `the limit of 1/x at 0 does not exist`
    let (front, back) = t.split_once(" as ").map_or((t, None), |(a, b)| (a, Some(b)));
    for (words, is) in [(&NONE[..], Goal::None), (&SOME[..], Goal::Some)] {
        let ends = |t: &str| words.iter().find_map(|w| t.strip_suffix(w)).map(String::from);
        if let Some(f) = ends(front) { return match f.rsplit_once(" at ") { Some((f, a)) if back.is_none() => Some((bare(f), Some(format!("@{a}")), is)), _ => Some((bare(&f), back.map(String::from), is)) } }
        if let Some(to) = back.and_then(ends) { return Some((bare(front), Some(to), is)) }
        if let Some((f, a)) = t.rsplit_once(" at ") { if let Some(f) = ends(f) { return Some((bare(&f), Some(format!("@{a}")), is)) } }
    }
    if let Some(r) = ["the limit of ", "limit of ", "lim ", "the limit as "].iter().find_map(|w| t.strip_prefix(w)) {
        let (what, l) = [" is equal to ", " equals ", " is ", " = "].iter().filter_map(|w| r.rfind(w).map(|k| (k, w.len()))).max().map(|(k, n)| (r[..k].trim(), r[k + n..].trim()))?;
        let what = what.strip_prefix("the sequence ").unwrap_or(what);
        // `the limit of 5/n^3 is 0 as n goes to infinity`
        if let Some((l, to)) = l.split_once(" as ") { return Some((what.into(), Some(to.trim().into()), goal(l.trim())?)) }
        // `lim x->3 (2x + 1)`, `lim as n goes to infinity of 1/n`
        let (f, to) = if let Some((f, to)) = what.rsplit_once(" as ").or(what.rsplit_once(" for ")) { (f, Some(to)) }
            else if t.starts_with("lim ") || t.starts_with("the limit as ") { let w = what.trim_start_matches("as "); if let Some((to, f)) = w.split_once(" of ") { (f, Some(to)) } else { let k = w.find("->").map(|k| k + 2).or(w.find('→').map(|k| k + 3))?; let end = w[k..].trim_start(); let skip = k + w[k..].len() - end.len(); let e = skip + end.find(' ')?; (&w[e..], Some(&w[..e])) } }
            else { (what, None) };
        return Some((f.trim().into(), to.map(|t| t.trim().to_string()), goal(l)?));
    }
    let r = bare(t);
    let (f, l) = [" converges to ", " converge to ", " goes to ", " go to ", " tends to ", " tend to ", " approaches ", " approach "].iter().filter_map(|w| r.split_once(w)).min_by_key(|p| p.0.len())?;
    let (l, to) = l.split_once(" as ").map_or((l, None), |(l, to)| (l, Some(to.trim().to_string())));
    // `n goes to 5` alone is no statement
    if sentence::formula(f)?.as_sym().is_some() && to.is_none() && r == t { return None }
    Some((f.trim().into(), to, goal(l.trim())?))
}
/// The number that the values come near to, if they do: a guess that the proof has to confirm
fn guess(f: &Expr, x: &str) -> Option<Rat> {
    let at = |k: i64| value(f, &Values::from([(x.into(), Rat::from(k))]));
    // A fraction with small numbers, so near that the rest is about 1/k
    let (a, b) = (at(400)?.to_f64(), at(499)?.to_f64());
    if (a - b).abs() > 0.02 { return None }
    (1..=60).find_map(|d| { let l = Rat::frac((b * d as f64).round() as i64, d); let off = |k: i64, v: f64| (v - l.to_f64()).abs() * k as f64; (off(499, b) <= off(400, a) * 1.02 + 1e-9 && off(499, b) < 60.0 && (b - l.to_f64()).abs() < 0.12 / d as f64).then_some(l) })
}
pub fn judge(text: &str) -> Option<Judged> {
    // Every question of the program comes by here
    let low = text.to_lowercase();
    if text.len() > 200 || !["lim", "converge", "goes to", "tends to", "approach", "diverge", "divergent", "go to", "tend to"].iter().any(|w| low.contains(w)) { return None }
    let t = crate::sentence::calm(&low);
    let t = ["prove that ", "prove ", "show that ", "is it true that ", "verify that ", "does ", "is "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let t = t.strip_suffix(" by definition").or(t.strip_suffix(" by the definition")).unwrap_or(t);
    let (f, to, goal) = split(&t)?;
    // `the sequence a_n = 1/n`
    let f = match f.split_once('=') { Some((l, r)) if l.trim().ends_with("_n") || l.trim().ends_with("(n)") => r.trim().to_string(), _ => f };
    let e = sentence::formula(&f)?;
    let names = symbols(&e);
    let (x, at) = match to { Some(to) => match to.strip_prefix('@') { Some(a) => (names.first()?.to_string(), Some(sentence::formula(a.trim().trim_start_matches("x = ").trim_start_matches("x="))?).filter(|e| e.as_rat().is_some())), None => way(&to)? }, None => ("n".into(), None) };
    // A limit without `as` is one of a sequence, and that has the letter n
    if names.len() != 1 || *names[0] != *x { return None }
    let done = |reading: String, outcome| Some(Judged { reading, statement: None, asked: true, outcome });
    if let Some(a) = at {
        let reading = |l: &Rat| format!("the limit of {} as {x} approaches {} is {l}", say(&e), say(&a));
        let none = || format!("{} has no limit as {x} approaches {}", say(&e), say(&a));
        if goal == Goal::Infinity { return None }
        // The limit that there is, or a proof that there is none
        match (certify::limit(&e, &Expr::sym(&x), &a, None), goal) {
            (Ok((l1, _, f)), Goal::Number(l)) if l1 == l => return done(reading(&l), Outcome::Proved(f)),
            (Ok((_, _, f)), Goal::Some) => return done(format!("{} has a limit as {x} approaches {}", say(&e), say(&a)), Outcome::Proved(f)),
            (Ok((l1, _, mut f)), g) => {
                f.notes.push(match &g { Goal::Number(l) => format!("A formula has only one limit at a place, so {l} is not the limit."), _ => "So there is a limit.".into() });
                return done(if let Goal::Number(l) = &g { reading(l) } else { none() }, Outcome::Refuted(reading(&l1), f));
            }
            (Err(why), g) => {
                let j = no_limit(&e, &x, Some(&a.as_rat()?));
                let says = match &g { Goal::Number(l) => reading(l), Goal::None => none(), _ => format!("{} has a limit as {x} approaches {}", say(&e), say(&a)) };
                match j.map(|j| j.outcome) { Some(Outcome::Proved(f)) => return done(says, if g == Goal::None { Outcome::Proved(f) } else { Outcome::Refuted(none(), f) }), _ => return done(says, Outcome::CannotTell(why)) }
            }
        }
    }
    let counted = matches!(x.as_bytes(), [b'i'..=b'n']);
    let letter = |n: &str, sort| Letter { name: n.into(), sort };
    let (sx, big) = (if counted { Sort::Natural } else { Sort::Real }, if counted { "N" } else { "M" });
    let from = |claim| Form::Some(vec![letter(big, sx)], vec![], Box::new(Form::All(vec![letter(&x, sx)], vec![Claim::Rel(Rel::Gt, Expr::sym(&x), Expr::sym(big))], Box::new(Form::Say(claim)))));
    let near = |l: &Rat| {
        let d = if l.is_zero() { e.clone() } else { Expr::call("Plus", vec![e.clone(), Expr::rat(-l.clone())]) };
        Form::All(vec![letter("e", Sort::Real)], vec![Claim::Rel(Rel::Gt, Expr::sym("e"), 0.into())], Box::new(from(Claim::Rel(Rel::Lt, Expr::call("Abs", vec![d]), Expr::sym("e")))))
    };
    let says = |l: &Rat| format!("{} comes as near to {l} as you like when {x} grows", say(&e));
    let means = |l: &Rat| format!("That the limit is {l} means: whatever small distance e somebody names, from some number {big} on all values are nearer to {l} than e.");
    // Whether there is a limit at all, or another one than was said
    let wrong = match &goal { Goal::Number(l) => guess(&e, &x).is_none_or(|g| g != *l), Goal::Some | Goal::None => true, Goal::Infinity => guess(&e, &x).is_some() };
    if wrong {
        let what = match &goal { Goal::Number(l) => says(l), Goal::Some => format!("{} has a limit when {x} grows", say(&e)), Goal::Infinity => format!("{} grows above every bound when {x} grows", say(&e)), _ => format!("{} has no limit when {x} grows", say(&e)) };
        if let Some(l) = guess(&e, &x) {
            if let Outcome::Proved(mut f) | Outcome::TrueIf(_, mut f) = quant::judge(&Nested { forms: vec![near(&l)] }).outcome {
                f.notes.insert(0, means(&l));
                if let Goal::Number(m) = &goal { f.notes.push(format!("A sequence has only one limit, so {m} is not the limit.")); }
                return done(what, if goal == Goal::Some { Outcome::Proved(f) } else { Outcome::Refuted(format!("its limit is {l}"), f) });
            }
        }
        if let Some(Judged { reading, outcome: Outcome::Proved(f), .. }) = no_limit(&e, &x, None).filter(|_| goal != Goal::Infinity) { return done(if goal == Goal::None { format!("{what}: {reading}") } else { what }, if goal == Goal::None { Outcome::Proved(f) } else { Outcome::Refuted("there is no limit".into(), f) }) }
        if matches!(goal, Goal::Some | Goal::None) { return done(what, Outcome::CannotTell("I found neither a number that it comes near to nor a proof that there is none.".into())) }
    }
    let (form, says, means) = match goal {
        Goal::Number(l) => (near(&l), says(&l), means(&l)),
        _ => (Form::All(vec![letter("B", Sort::Real)], vec![], Box::new(from(Claim::Rel(Rel::Gt, e.clone(), Expr::sym("B"))))),
            format!("{} grows above every bound when {x} grows", say(&e)), format!("To go to infinity means: whatever large number B somebody names, from some number {big} on all values are above B.")),
    };
    let mut j = quant::judge(&Nested { forms: vec![form] });
    // Where the formula has no value there is nothing to say
    j.outcome = match j.outcome { Outcome::TrueIf(_, f) => Outcome::Proved(f), o => o };
    if let Outcome::Proved(f) | Outcome::Refuted(_, f) = &mut j.outcome { f.notes.insert(0, means); }
    j.reading = format!("{says}: {}", j.reading);
    Some(j)
}
/// For every number L there is a distance e, so that however far out (or however near to `at`) there is a value at least e away from L
fn no_limit(f: &Expr, x: &str, at: Option<&Rat>) -> Option<Judged> {
    let counted = matches!(x.as_bytes(), [b'i'..=b'n']);
    let letter = |n: &str, sort| Letter { name: n.into(), sort };
    let (sym, above) = (Expr::sym, |a: Expr, b: Expr| Claim::Rel(Rel::Gt, a, b));
    let away = |f: &Expr| Claim::Rel(Rel::Ge, Expr::call("Abs", vec![Expr::call("Plus", vec![f.clone(), Expr::call("Times", vec![(-1).into(), sym("L")])])]), sym("e"));
    let mut notes = vec!["To have no limit means: whatever number L somebody names, there is a distance e so that the values do not stay nearer to L than e, however far one goes.".to_string()];
    let inner = match at {
        None => {
            let (big, sort) = if counted { ("N", Sort::Natural) } else { ("M", Sort::Real) };
            Form::All(vec![letter(big, sort)], vec![], Box::new(Form::Some(vec![letter(x, sort)], vec![above(sym(x), sym(big))], Box::new(Form::Say(away(f))))))
        }
        Some(a) => {
            let d = if a.is_zero() { sym(x) } else { Expr::call("Plus", vec![sym(x), Expr::rat(-a.clone())]) };
            // |x - a| is x - a on the right and a - x on the left
            let bars = f.any(&mut |t| t.head_name() == Some("Abs"));
            let side = |s: i64| f.rebuild(&|_| false, &mut |t| match t.args_of("Abs") {
                Some([u]) => { let v = |k: i64| value(u, &Values::from([(x.into(), a + &Rat::from(k))])); match (v(1), v(-1), v(2)) { (Some(p), Some(q), Some(r)) if p == -q.clone() && r == &p * &Rat::from(2) && !p.is_zero() => if p.is_neg() != (s < 0) { Expr::call("Times", vec![(-1).into(), u.clone()]) } else { u.clone() }, _ => t } }
                _ => t,
            });
            let claim = if bars {
                let (r, l) = (side(1), side(-1));
                if [&r, &l].iter().any(|f| f.any(&mut |t| t.head_name() == Some("Abs"))) { return None }
                notes.push(format!("To the right of {a} the formula is {}, to the left of it {}.", say(&r), say(&l)));
                Claim::Or(vec![Claim::And(vec![above(d.clone(), 0.into()), away(&r)]), Claim::And(vec![above(0.into(), d.clone()), away(&l)])])
            } else { away(f) };
            let near = vec![Claim::Rel(Rel::Ne, sym(x), Expr::rat(a.clone())), Claim::Rel(Rel::Lt, Expr::call("Abs", vec![d]), sym("s"))];
            Form::All(vec![letter("s", Sort::Real)], vec![above(sym("s"), 0.into())], Box::new(Form::Some(vec![letter(x, Sort::Real)], near, Box::new(Form::Say(claim)))))
        }
    };
    let form = Form::All(vec![letter("L", Sort::Real)], vec![], Box::new(Form::Some(vec![letter("e", Sort::Real)], vec![above(sym("e"), 0.into())], Box::new(inner))));
    let (form, _) = form.with_conditions();
    let mut f = form.prove()?;
    f.notes.splice(0..0, notes);
    Some(Judged { reading: form.say(), statement: None, asked: true, outcome: Outcome::Proved(f) })
}
