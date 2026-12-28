//! `log_2(3) is irrational`, `sqrt(2) + sqrt(8) is rational`: a number made of roots and logarithms, and whether it is a fraction.
use crate::sentence;
use crate::statement::*;
use crate::{prove, Judged, Outcome};
use quod_expr::Expr;
use quod_num::Rat;

/// A fraction that a number may be, if one with a small denominator is as near as floating numbers can see
fn near(x: f64) -> Option<Rat> {
    (1..=720i64).find(|q| { let y = x * *q as f64; y.abs() < 1e9 && (y - y.round()).abs() < 1e-11 * (1.0 + y.abs()) }).map(|q| Rat::frac((x * q as f64).round() as i64, q))
}
/// The file that t is no fraction
fn none(t: &Expr) -> Option<(Statement, crate::File)> {
    let [p, q] = ["p", "q"].map(Expr::sym);
    let over = Expr::call("Times", vec![p, Expr::call("Power", vec![q.clone(), (-1).into()])]);
    let letters = ["p", "q"].map(|n| Letter { name: n.into(), sort: Sort::Whole }).to_vec();
    let s = Statement { there: false, letters, given: vec![Claim::Rel(Rel::Ne, q, 0.into())], added: 0, claim: Claim::Rel(Rel::Ne, t.clone(), over) };
    let fits = Values::from([("p".into(), Rat::from(1)), ("q".into(), Rat::from(1))]);
    let f = prove(&s, false, Some(&fits))?;
    Some((s, f))
}
pub fn judge(text: &str) -> Option<Judged> {
    if text.len() > 120 || !text.to_ascii_lowercase().contains("rational") { return None }
    let t = sentence::calm(text);
    let low = t.to_lowercase();
    let start = ["prove that ", "show that ", "prove ", "is it true that ", "verify that ", "why is ", "is "].iter().find(|w| low.starts_with(**w)).map_or(0, |w| w.len());
    let t = t[start..].trim();
    let (body, says) = [(" is not an irrational number", false), (" is not irrational", false), (" is not a rational number", true), (" is not rational", true), (" is not a fraction", true), (" is an irrational number", true), (" is a rational number", false), (" is irrational", true), (" is rational", false), (" an irrational number", true), (" a rational number", false), (" irrational", true), (" rational", false)]
        .iter().find_map(|(w, b)| { let k = t.len().checked_sub(w.len())?; (t.is_char_boundary(k) && t[k..].eq_ignore_ascii_case(w)).then(|| (&t[..k], *b)) })?;
    let e = sentence::formula(body)?;
    // √k alone has its own statement in natural numbers, with letters it is a question about all of them
    if e.as_rat().is_some() || !sentence::symbols(&e).is_empty() || e.head_name() == Some("Sqrt") && e.args()[0].as_i64().is_some() { return None }
    let value = rough(&e, &Values::new())?;
    let named = say(&e);
    let done = |more: String, statement, outcome| Some(Judged { reading: format!("{named} is {}rational{more}", if says { "ir" } else { "" }), statement, asked: true, outcome });
    if let Some(r) = near(value) {
        let s = Statement { there: false, letters: vec![], given: vec![], added: 0, claim: Claim::Rel(Rel::Eq, e.clone(), Expr::rat(r.clone())) };
        if let Some(f) = prove(&s, false, Some(&Values::new())) {
            return if says { done(String::new(), None, Outcome::Refuted(format!("{named} = {r}, and that is a fraction"), f)) } else { done(format!(": it is {r}"), Some(s), Outcome::Proved(f)) };
        }
    }
    match none(&e) {
        Some((s, f)) if says => { let more = format!(": {}", s.say(false)); done(more, None, Outcome::Proved(f)) }
        Some((_, f)) => done(String::new(), None, Outcome::Refuted(format!("{named} is no fraction p/q of whole numbers"), f)),
        None => done(String::new(), None, Outcome::CannotTell("I have no proof. Found are proofs for a sum of a fraction and up to two square roots, for one root of a higher order, and for a logarithm where a prime divides only one of the two numbers.".into())),
    }
}
