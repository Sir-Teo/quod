//! Statements with sine, cosine and tangent. What is shown of them follows from the addition formulas, and the answer says so:
//! the formulas stand in the proof file as suppositions with their names. A statement is wrong if its sides are far apart for
//! some numbers, and that is worked out with rounded values.
use crate::statement::*;
use crate::term::{fun, name, number, Term};
use crate::ways::{angles::{laws, Turns}, Prover};
use crate::write::{questions, Book, Fact, Writer};
use crate::{accept, laws::Given, with_conditions, with_numbers, File, Judged, Outcome};
use quod_expr::Expr;
use quod_num::{Int, Rat};
use std::sync::Arc;

/// The numbers that are tried for each letter
fn tried(letters: usize) -> Vec<Rat> {
    let mut v: Vec<Rat> = [(1, 1), (2, 1), (1, 2), (-1, 1), (3, 1), (0, 1), (-2, 1), (5, 1), (7, 3)].iter().map(|(a, b)| Rat::frac(*a, *b)).collect();
    // With one letter alone there is time to go all around the circle in small steps
    if letters == 1 { v.extend((-90..=90).map(|k| Rat::frac(k, 14))); }
    v
}

pub(crate) fn settle(s: Statement, asked: bool) -> Judged {
    let done = |s: Statement, outcome| Judged { reading: s.say(false), statement: Some(s), asked, outcome };
    if s.there { return done(s, Outcome::CannotTell("Whether there is a number with this sine or cosine needs more than the addition formulas.".into())) }
    let (apart, fits) = look(&s);
    if let Some(how) = apart { return done(s, Outcome::Apart(how)) }
    if let Some(how) = exactly(&s) { return done(s, Outcome::Fails(how)) }
    let mut t = with_conditions(whole(&s));
    let n = t.added;
    t.given[..n].sort_by_key(|c| std::cmp::Reverse(c.say().len()));
    // What is said already, or follows from what is said, is no new condition
    let mut k = 0;
    while k < t.added {
        let c = t.given.remove(k);
        let one = Statement { claim: c.clone(), added: 0, ..t.clone() };
        if follows(&one, true).is_some() { t.added -= 1; } else { t.given.insert(k, c); k += 1; }
    }
    if !fits || t.added > 0 && !look(&t).1 { return done(s, Outcome::CannotTell("I found no numbers that fit the conditions, so I say nothing about it.".into())) }
    let Some(Some((mut given, f))) = follows(&t, false) else {
        return done(s, Outcome::CannotTell("I found no numbers for which the two sides are apart, and no way to it from the addition formulas.".into()));
    };
    let said = Statement { claim: s.claim.clone(), given: t.given[..t.added].iter().chain(&s.given).cloned().collect(), added: t.added, ..s };
    // tan(x) = sin(x)/cos(x) needs nothing: it holds for any two functions, because that is what the tangent is
    if given.is_empty() { let c = t.given[..t.added].to_vec(); return done(said, if c.is_empty() { Outcome::Proved(f) } else { Outcome::TrueIf(c, f) }) }
    for c in &t.given[..t.added] { given.insert(0, Given { kind: "condition".into(), name: "every division has a value".into(), says: c.say(), more: String::new() }); }
    done(said, Outcome::Follows(given, f))
}
/// Numbers for which the sides are far apart, and whether any numbers fit the conditions
fn look(s: &Statement) -> (Option<String>, bool) {
    let n = s.letters.len();
    if n > 3 { return (None, true) }
    let (mut fits, shown) = (false, |x: f64| { let t = format!("{x:.4}"); if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t } });
    let list = tried(n);
    for k in 0..list.len().pow(n as u32) {
        let v: Vec<Rat> = (0..n).map(|j| list[k / list.len().pow(j as u32) % list.len()].clone()).collect();
        if s.letters.iter().zip(&v).any(|(l, v)| l.sort != Sort::Real && !v.is_int() || l.sort == Sort::Natural && v.is_neg()) { continue }
        let at: Values = s.letters.iter().map(|l| l.name.clone()).zip(v).collect();
        // Nothing is said about a place where a side has no value
        let has = s.all_claims().all(|c| c.formulas().iter().all(|e| rough(e, &at).is_some_and(|x| x.abs() < 1e6)));
        if !has || !s.given.iter().all(|g| g.roughly(&at) == Some(true)) { continue }
        fits = true;
        let Some(c) = failing(&s.claim, &at) else { continue };
        let place = if at.is_empty() { String::new() } else { format!("For {} ", crate::statement::list(&at.iter().map(|(x, v)| format!("{x} = {v}")).collect::<Vec<_>>())) };
        let how = match c {
            Claim::Rel(_, a, b) => {
                let (a, b) = (rough(a, &at).unwrap_or(0.0), rough(b, &at).unwrap_or(0.0));
                if shown(a) == shown(b) && (a - b).abs() > 1e-9 || (a - b).abs() < 1e-3 && a != b { continue }
                if a == b { format!("both sides are about {}", shown(a)) } else { format!("the left side is about {} and the right side about {}", shown(a), shown(b)) }
            }
            _ => "it does not hold".to_string(),
        };
        let how = if place.is_empty() { how[..1].to_uppercase() + &how[1..] } else { format!("{place}{how}") };
        return (Some(format!("{how}. Angles are in radians")), true);
    }
    (None, fits)
}
/// An angle with a sine and a cosine that are fractions, for which the statement is wrong: sin(x) < 1 for x = pi/2. Rounded
/// values cannot show this, because the sides are not far apart; here nothing is rounded
fn exactly(s: &Statement) -> Option<String> {
    let [x] = &s.letters[..] else { return None };
    if x.sort != Sort::Real { return None }
    let r = |a: i64, b: i64| Rat::frac(a, b);
    // sin(2 x) and cos(4 x) speak of the angle 2 x, which is as free as x
    let mut unit = 0i64;
    for e in s.all_claims().flat_map(Claim::formulas) { e.any(&mut |t| { if let (Some("Sin" | "Cos" | "Tan"), [a]) = (t.head_name(), t.args()) { if let Some((n, _)) = linear(a, &x.name) { unit = Int::from(unit).gcd(&Int::from(n)).to_i64().unwrap_or(1); } } false }); }
    if unit == 0 { return None }
    let thirds = [(3, 4, 5), (4, 3, 5), (5, 12, 13), (12, 5, 13), (8, 15, 17), (15, 8, 17), (7, 24, 25), (24, 7, 25)];
    let points = [(0, 1), (1, 0), (0, -1), (-1, 0)].iter().enumerate().map(|(k, (a, b))| (Some(r(k as i64, 2 * unit)), (r(*a, 1), r(*b, 1)))).chain([(1, 1), (1, -1), (-1, 1), (-1, -1)].iter().flat_map(|(p, q)| thirds.iter().map(move |(a, b, d)| (None, (Rat::frac(p * a, *d), Rat::frac(q * b, *d))))));
    for (place, at) in points {
        let put = |e: &Expr| e.rebuild(&|_| false, &mut |t| match (t.head_name(), t.args()) {
            (Some(h @ ("Sin" | "Cos" | "Tan")), [a]) => match turned(a, &x.name, unit, &at) {
                Some((s, c)) => match h { "Sin" => Expr::rat(s), "Cos" => Expr::rat(c), _ if !c.is_zero() => Expr::rat(&s / &c), _ => t },
                None => t,
            },
            _ => t,
        });
        let none = Values::new();
        let one = Statement { claim: s.claim.map(&put), given: s.given.iter().map(|c| c.map(&put)).collect(), ..s.clone() };
        if !one.given.iter().all(|c| c.holds(&none) == Some(true)) || one.claim.holds(&none) != Some(false) { continue }
        let who = match place { Some(p) => format!("For {} = {}", x.name, match (p.num().to_string().as_str(), p.den().to_string().as_str()) { ("0", _) => "0".into(), ("1", "1") => "pi".into(), ("1", d) => format!("pi/{d}"), (n, "1") => format!("{n} pi"), (n, d) => format!("{n} pi/{d}") }), None => { let u = if unit == 1 { x.name.to_string() } else { format!("{unit} {}", x.name) }; format!("There is an angle {u} with sin({u}) = {} and cos({u}) = {}, because the squares of these two add up to 1. For it", at.0, at.1) } };
        let how = crate::sides(&one.claim, &none).map_or("it does not hold".to_string(), |(a, b)| if a == b { format!("both sides are {a}") } else { format!("the left side is {a} and the right side is {b}") });
        return Some(format!("{who} {how}"));
    }
    None
}
/// n and k of an angle n x + k pi/2
fn linear(a: &Expr, x: &str) -> Option<(i64, i64)> {
    let a = a.rebuild(&|_| false, &mut |t| if t.is_sym("Pi") { Expr::sym("pp") } else { t });
    let f = |u: i64, v: i64| value(&a, &[(Arc::from(x), Rat::from(u)), (Arc::from("pp"), Rat::from(v))].into_iter().collect());
    let (n, k) = (f(1, 0)?, f(0, 2)?);
    if !f(0, 0)?.is_zero() || f(3, 2) != Some(&(&n * &Rat::from(3)) + &k) || f(1, 4) != Some(&n + &(&k * &Rat::from(2))) || f(2, 0) != Some(&n * &Rat::from(2)) { return None }
    Some((n.to_i64().filter(|n| n.abs() <= 12)?, k.to_i64()?))
}
/// Sine and cosine of n x + k pi/2, for the angle `unit` x with these
fn turned(a: &Expr, x: &str, unit: i64, (s, c): &(Rat, Rat)) -> Option<(Rat, Rat)> {
    let (n, k) = linear(a, x)?;
    let (n, k) = (n / unit, k.rem_euclid(4));
    let add = |a: &(Rat, Rat), b: &(Rat, Rat)| (&(&a.0 * &b.1) + &(&a.1 * &b.0), &(&a.1 * &b.1) - &(&a.0 * &b.0));
    let one = (if n < 0 { -s } else { s.clone() }, c.clone());
    let start = [(0, 1), (1, 0), (0, -1), (-1, 0)][k as usize];
    Some((0..n.abs()).fold((Rat::from(start.0), Rat::from(start.1)), |p, _| add(&p, &one)))
}
/// The part of a claim that fails there
fn failing<'a>(c: &'a Claim, at: &Values) -> Option<&'a Claim> {
    match c {
        Claim::And(v) => v.iter().find_map(|c| failing(c, at)),
        c => (c.roughly(at) == Some(false)).then_some(c),
    }
}
/// tan(x) is sin(x)/cos(x)
fn whole(s: &Statement) -> Statement {
    let put = |c: &Claim| c.map(&mut |e| e.rebuild(&|_| false, &mut |t| match t.args_of("Tan") {
        Some([a]) => Expr::call("Times", vec![Expr::call("Sin", vec![a.clone()]), Expr::call("Power", vec![Expr::call("Cos", vec![a.clone()]), (-1).into()])]),
        _ => t,
    }));
    Statement { claim: put(&s.claim), given: s.given.iter().map(put).collect(), ..s.clone() }
}
/// The file, and which of the formulas it needs. `only`: whether there is a proof, without a file
#[allow(clippy::type_complexity)]
fn follows(s: &Statement, only: bool) -> Option<Option<(Vec<Given>, File)>> {
    let (l, sine, cosine) = s.lower_angles()?;
    let goal = l.whole(s);
    let free: Vec<Arc<str>> = [&sine, &cosine].iter().filter_map(|t| t.as_name()).map(Arc::from).collect();
    let mut letters = l.letters.clone();
    for x in &mut letters { if free.contains(&x.0) { x.1 = "(-> num num)".into(); } }
    // The formulas speak of x and y
    for x in ["x", "y"] { if !letters.iter().any(|l| *l.0 == *x) { letters.push((x.into(), "num".into())); } }
    let mut w = Writer::new(Book::shared(), letters)?;
    let laws = laws(&sine, &cosine);
    let facts: Vec<Fact> = laws.iter().map(|(t, l)| w.labelled(t, l)).collect();
    let mut notes = vec![];
    let turns = Turns { s: sine.clone(), c: cosine.clone() };
    let c = with_numbers(&mut w, &goal, &mut |w, q| {
        let mut p = Prover::new(w);
        p.turns = Some(turns.clone());
        facts.iter().for_each(|f| p.know(f));
        let f = p.solve(q);
        notes.append(&mut p.notes);
        f
    })?;
    if only { return Some(None) }
    let used = w.rests_on(&c, &facts);
    let need: Vec<usize> = (0..facts.len()).filter(|k| used[*k]).collect();
    let c = need.iter().rev().fold(c, |c, k| w.rule_im(&facts[*k].says, &c));
    let e = c.says.clone();
    let c = w.rule_mp(&c, &need.iter().map(|k| &facts[*k]).collect::<Vec<_>>());
    let means = match questions(&e).0 { Some(q) => Some(with_numbers(&mut w, &q, &mut |w, q| { let mut p = Prover::new(w); p.turns = Some(turns.clone()); p.solve(q) })?), None => None };
    // Two functions of which all of this holds: 0 and 1. That sine and cosine are such functions too is what is supposed
    let at = [(free[0].clone(), fun("ua", &number(0))), (free[1].clone(), fun("ua", &number(1)))];
    let values: Vec<(Arc<str>, Term)> = at.into_iter().filter(|(x, _)| need.iter().any(|k| laws[*k].0.has(&name(x)))).collect();
    let holds: Vec<Fact> = need.iter().map(|k| Prover::new(&mut w).solve(&values.iter().fold(laws[*k].0.clone(), |t, (x, v)| t.put(x, v)))).collect::<Option<_>>()?;
    let given: Vec<(Term, String)> = need.iter().map(|k| (laws[*k].0.clone(), laws[*k].1.to_string())).collect();
    let roots: Vec<(String, String)> = l.roots.iter().map(|r| (r.name.to_string(), say(&r.of))).collect();
    let words = |t: &str| [(&sine, "sin("), (&cosine, "cos(")].iter().fold(t.to_string(), |t, (f, w)| f.as_name().map_or(t.clone(), |f| t.replace(&format!("{f}["), w))).replace(']', ")");
    let mut notes: Vec<String> = notes.iter().map(|n| crate::with_names(&words(n), &roots)).collect();
    if s.has("Tan") { notes.insert(0, "tan(x) means sin(x)/cos(x).".into()); }
    let example = (holds, values);
    let used: Vec<Arc<str>> = free.iter().filter(|x| e.has(&name(x))).cloned().collect();
    let f = accept(&w, &s.say(false), &given, &used, &c, means.as_ref(), None, (!need.is_empty()).then_some(&example), notes)?;
    let given = need.iter().map(|k| Given { kind: "supposed".into(), name: laws[*k].1.into(), says: if formula(&laws[*k].0).of::<1>("Real").is_some() { String::new() } else { words(&crate::term::say(&formula(&laws[*k].0))) }, more: String::new() }).collect();
    Some(Some((given, f)))
}
/// The formula of a law without `for every real number x`
fn formula(t: &Term) -> Term {
    if let Some((_, b)) = t.binds("all") { return formula(&b) }
    if let Some([_, q]) = t.of("=>") { return formula(q) }
    t.clone()
}
