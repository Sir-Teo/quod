//! Limits by their definition: "the limit of (2n + 1)/n is 2", "1/n converges to 0", "n^2 goes to infinity", "the limit of 1/x as x
//! goes to infinity is 0". The words are replaced by what they mean, a sentence with "for every" and "there is". At a number the
//! certificate for limits does it.
use crate::quant::{self, Form, Nested};
use crate::sentence::{self, symbols};
use crate::statement::*;
use crate::{certify, Judged, Outcome};
use quod_expr::Expr;
use quod_num::Rat;

#[derive(Clone, PartialEq, Debug)]
enum Goal { Number(Rat), Infinity, Some }
fn infinite(t: &str) -> bool { ["infinity", "∞", "inf", "+infinity", "+∞"].contains(&t) }
/// `as n goes to infinity`: the letter, and the number if it is one
fn way(t: &str) -> Option<(String, Option<Expr>)> {
    let (x, to) = [" goes to ", " tends to ", " approaches ", "->", "→"].iter().find_map(|w| t.split_once(w))?;
    let (x, to) = (x.trim(), to.trim());
    let mut c = x.chars();
    if !c.next().is_some_and(char::is_alphabetic) || c.next().is_some() { return None }
    Some((x.into(), if infinite(to) { None } else { Some(sentence::formula(to)?).filter(|e| e.as_rat().is_some()) }.map_or_else(|| infinite(to).then_some(None), |e| Some(Some(e)))?))
}
/// The formula, `x goes to a`, and what the limit is said to be
fn split(t: &str) -> Option<(String, Option<String>, Goal)> {
    let goal = |t: &str| if infinite(t) { Some(Goal::Infinity) } else { Some(Goal::Number(crate::statement::value(&sentence::formula(t)?, &Values::new())?)) };
    if let Some(r) = ["the limit of ", "limit of ", "lim ", "the limit as "].iter().find_map(|w| t.strip_prefix(w)) {
        let (what, l) = [" is equal to ", " equals ", " is ", " = "].iter().filter_map(|w| r.rfind(w).map(|k| (k, w.len()))).max().map(|(k, n)| (r[..k].trim(), r[k + n..].trim()))?;
        let what = what.strip_prefix("the sequence ").unwrap_or(what);
        // `lim x->3 (2x + 1)`, `lim as n goes to infinity of 1/n`
        let (f, to) = if let Some((f, to)) = what.rsplit_once(" as ").or(what.rsplit_once(" for ")) { (f, Some(to)) }
            else if t.starts_with("lim ") || t.starts_with("the limit as ") { let w = what.trim_start_matches("as "); if let Some((to, f)) = w.split_once(" of ") { (f, Some(to)) } else { let k = w.find("->").map(|k| k + 2).or(w.find('→').map(|k| k + 3))?; let end = w[k..].trim_start(); let skip = k + w[k..].len() - end.len(); let e = skip + end.find(' ')?; (&w[e..], Some(&w[..e])) } }
            else { (what, None) };
        return Some((f.trim().into(), to.map(|t| t.trim().to_string()), goal(l)?));
    }
    let r = t.strip_prefix("the sequence ").or(t.strip_prefix("sequence "));
    let named = r.is_some();
    let r = r.unwrap_or(t);
    let (f, l, sure) = if let Some((f, l)) = r.split_once(" converges to ") { (f, l, true) } else if let Some((f, l)) = [" goes to ", " tends to ", " approaches "].iter().filter_map(|w| r.split_once(w)).min_by_key(|p| p.0.len()) { (f, l, named || l.contains(" as ")) } else if let Some(f) = r.strip_suffix(" converges").or(r.strip_suffix(" is convergent")) { return Some((f.trim().into(), None, Goal::Some)) } else { return None };
    if !sure { return None }
    let (l, to) = l.split_once(" as ").map_or((l, None), |(l, to)| (l, Some(to.trim().to_string())));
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
    if text.len() > 200 || !["lim", "converge", "goes to", "tends to", "approaches"].iter().any(|w| low.contains(w)) { return None }
    let t = low.trim().trim_end_matches(['.', '?', '!']).trim();
    let t = ["prove that ", "prove ", "show that ", "is it true that ", "verify that ", "does ", "is "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let t = t.strip_suffix(" by definition").or(t.strip_suffix(" by the definition")).unwrap_or(t).replace(" converge to ", " converges to ");
    let (f, to, goal) = split(&t)?;
    let e = sentence::formula(&f)?;
    let names = symbols(&e);
    let (x, at) = match to { Some(to) => way(&to)?, None => ("n".into(), None) };
    // A limit without `as` is one of a sequence, and that has the letter n
    if names.len() != 1 || *names[0] != *x { return None }
    let done = |reading: String, outcome| Some(Judged { reading, statement: None, asked: true, outcome });
    if let Some(a) = at {
        let Goal::Number(l) = goal else { return None };
        let reading = |l: &Rat| format!("the limit of {} as {x} approaches {} is {l}", say(&e), say(&a));
        return done(reading(&l), match certify::limit(&e, &Expr::sym(&x), &a, None) {
            Ok((l1, _, f)) => if l1 == l { Outcome::Proved(f) } else { let mut f = f; f.notes.push(format!("A formula has only one limit at a place, so {l} is not the limit.")); Outcome::Refuted(reading(&l1), f) },
            Err(why) => Outcome::CannotTell(why),
        });
    }
    let counted = matches!(x.as_bytes(), [b'i'..=b'n']);
    let letter = |n: &str, sort| Letter { name: n.into(), sort };
    let (sx, big) = (if counted { Sort::Natural } else { Sort::Real }, if counted { "N" } else { "M" });
    let from = |claim| Form::Some(vec![letter(big, sx)], vec![], Box::new(Form::All(vec![letter(&x, sx)], vec![Claim::Rel(Rel::Gt, Expr::sym(&x), Expr::sym(big))], Box::new(Form::Say(claim)))));
    let goal = if goal == Goal::Some { match guess(&e, &x) { Some(l) => Goal::Number(l), None => return done(format!("the sequence {} converges", say(&e)), Outcome::CannotTell("I found no number that it comes near to.".into())) } } else { goal };
    let (form, says, means) = match goal {
        Goal::Number(l) => {
            let d = if l.is_zero() { e.clone() } else { Expr::call("Plus", vec![e.clone(), Expr::rat(-l.clone())]) };
            (Form::All(vec![letter("e", Sort::Real)], vec![Claim::Rel(Rel::Gt, Expr::sym("e"), 0.into())], Box::new(from(Claim::Rel(Rel::Lt, Expr::call("Abs", vec![d]), Expr::sym("e"))))),
                format!("{} comes as near to {l} as you like when {x} grows", say(&e)), format!("That the limit is {l} means: whatever small distance e somebody names, from some number {big} on all values are nearer to {l} than e."))
        }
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
