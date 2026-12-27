//! What the functions of statements do: tables, questions of always and never, other ways to write it, maps.
use crate::form;
use crate::read;
use crate::sat;
use crate::stmt::{not, on, rows, S};
use quod_area::{draw::Picture, say, Cx, No, Out, R};
use quod_expr::Expr;

/// With so many letters every case is looked at; with more a search with a log says what it can.
const ROWS: usize = 12;
/// With so many letters the shortest form is looked for.
const LEAST: usize = 8;

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn text(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(k), v])
}
pub fn items(e: &Expr) -> Vec<Expr> {
    (0..e.len()).filter_map(|k| e.at(k)).collect()
}
/// A sentence with figures, and the call that found them.
pub fn findings(name: &str, a: &[Expr], says: String, rest: Vec<(&str, Expr)>) -> R {
    let call = Expr::call("Hold", vec![Expr::call(name, a.to_vec())]);
    let v = [("Says", text(says))].into_iter().chain(rest).map(|(k, v)| rule(k, v)).collect();
    done(Expr::call("Findings", vec![call, Expr::list(v)]))
}
pub fn is(e: &Expr) -> bool {
    S::of(e).is_some()
}
/// More than a letter or a value
pub fn compound(e: &Expr) -> bool {
    e.as_sym().is_none() && is(e)
}
pub fn are_values(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && e.len().is_power_of_two() && items(e).iter().all(|x| x.is_sym("True") || x.is_sym("False") || matches!(x.as_i64(), Some(0 | 1)))
}
pub fn are_letters(e: &Expr) -> bool {
    e.is_list() && items(e).iter().all(|x| x.as_sym().is_some() || x.as_str().is_some())
}
pub fn are_numbers(e: &Expr) -> bool {
    e.is_list() && items(e).iter().all(|x| x.as_i64().is_some_and(|k| k >= 0))
}
fn open(cx: &mut Cx, e: &Expr) -> R<(S, Vec<String>)> {
    match S::of(e) {
        Some((_, n)) if n.len() > 60 => cx.refuse(No::Unsupported, "A statement can have up to 60 letters here"),
        Some(s) => Ok(s),
        None => cx.refuse(No::Input, say!("{e} is no statement of letters with and, or, not, implies and iff", e)),
    }
}
fn all(cx: &mut Cx, s: &S, n: usize, most: usize) -> R<Vec<bool>> {
    if n > most { return cx.refuse(No::Unsupported, say!("With {n} letters there are too many cases for this. Up to {most} letters can be done", n, most)) }
    cx.spend((s.size() as u64 * 4) << n)?;
    Ok(rows(s, n))
}
fn case(names: &[String], on: impl Fn(usize) -> bool) -> String {
    let v: Vec<String> = names.iter().enumerate().map(|(k, n)| format!("{n} is {}", if on(k) { "true" } else { "false" })).collect();
    match v.split_last() { Some((l, r)) if !r.is_empty() => format!("{} and {l}", r.join(", ")), _ => v.concat() }
}
/// "Either p or q" often means one of the two alone.
fn or_both(cx: &mut Cx, s: &S) {
    if matches!(s, S::Or(v) if v.len() == 2) { cx.note("\"Or\" is also true where both parts are. For one of the two and not both, write xor, or add: but not both") }
}
/// "true in 3 of 8 cases"
fn often(r: &[bool]) -> String {
    let n = r.iter().filter(|b| **b).count();
    if r.len() == 1 { return format!("{} in the only case there is", n == 1) }
    match n { 0 => format!("false in every one of the {} cases", r.len()), n if n == r.len() => format!("true in all {n} cases"), n => format!("true in {n} of {} cases", r.len()) }
}

// ---------- tables ----------
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, names) = open(cx, &a[0])?;
    let n = names.len();
    if n > 6 { return cx.refuse(No::Input, say!("A table for {n} letters has {rows} rows, which nobody reads. StatementStatus says whether it is always true, and BooleanTable gives the values alone", n, rows = Expr::int(quod_num::Int::from(2).pow(n as u64)))) }
    let r = all(cx, &s, n, 6)?;
    let mut parts = vec![];
    s.parts(&mut parts);
    match a[1].as_str() {
        Some("All") => {}
        Some("Last") => parts.retain(|p| *p == s),
        _ => return cx.refuse(No::Input, "Columns can be \"All\", with every part of the statement, or \"Last\", with the statement alone"),
    }
    let Some(sign) = (match a[2].as_str() { Some("TF") => Some(["F", "T"]), Some("10") => Some(["0", "1"]), Some("words") => Some(["false", "true"]), _ => None }) else {
        return cx.refuse(No::Input, "Signs can be \"TF\", \"10\" or \"words\"");
    };
    if parts.is_empty() { parts.push(s.clone()) }
    let bold = |t: String| Expr::call("Style", vec![text(t), Expr::sym("Bold")]);
    let own = |p: &S| !matches!(p, S::Var(_));
    let mut grid = vec![Expr::list(names.iter().cloned().chain(parts.iter().filter(|p| own(p)).map(|p| p.text(&names, false))).map(bold).collect())];
    for k in 0..r.len() {
        let on = |j: usize| on(k, j, n);
        grid.push(Expr::list((0..n).map(on).chain(parts.iter().filter(|p| own(p)).map(|p| p.at(&on))).map(|b| text(sign[b as usize])).collect()));
    }
    let what = match r.iter().filter(|b| **b).count() { 0 => "so it can never be true: a contradiction", k if k == r.len() => "so it is always true: a tautology", _ => "so it depends on the letters" };
    cx.note(say!("The statement is {often}, {what}", often = often(&r), what));
    or_both(cx, &s);
    done(Expr::call("Grid", vec![Expr::list(grid), Expr::call("Rule", vec![Expr::sym("Frame"), Expr::sym("All")]), Expr::call("Rule", vec![Expr::sym("Alignment"), Expr::sym("Center")])]))
}

// ---------- always, never, sometimes ----------
/// A case in which the statement is true, or none. "None" was seen in the table, or its log was read by the checker.
fn witness(cx: &mut Cx, s: &S, n: usize) -> R<Option<Vec<bool>>> {
    if n <= ROWS {
        let r = all(cx, s, n, ROWS)?;
        return Ok(r.iter().position(|b| *b).map(|k| (0..n).map(|j| on(k, j, n)).collect()));
    }
    let (c, m) = sat::clauses(s, n);
    let mut stop = None;
    let mut pay = |k: u64| cx.spend(k).map_err(|e| stop = Some(e)).is_ok();
    let found = match sat::solve(&c, m, &mut pay) {
        sat::Answer::Case(mut v) => { v.truncate(n); if s.at(&|k| v[k]) { Some(Some(v)) } else { None } }
        sat::Answer::Never(log) => sat::refutes(&c, &log, &mut pay).filter(|yes| *yes).map(|_| None),
        sat::Answer::Stopped => None,
    };
    match (found, stop) { (Some(f), _) => Ok(f), (None, Some(e)) => Err(e), _ => cx.refuse(No::Unsupported, "The search and the check of it do not agree, so nothing is said") }
}
pub fn status(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, names) = open(cx, &a[0])?;
    let n = names.len();
    let claim = a[1].as_str().unwrap_or("");
    if !matches!(claim, "" | "tautology" | "contradiction" | "satisfiable" | "contingent") { return cx.refuse(No::Input, "The second argument can be \"tautology\", \"contradiction\", \"satisfiable\" or \"contingent\"") }
    let (yes, no) = (witness(cx, &s, n)?, witness(cx, &not(s.clone()), n)?);
    let (kind, word) = match (&yes, &no) { (_, None) => ("tautology", "always true, a tautology"), (None, _) => ("contradiction", "never true, a contradiction"), _ => ("contingent", "true in some cases and false in others") };
    let holds = match claim { "satisfiable" => yes.is_some(), c => c == kind };
    let count = if n <= ROWS { Some(all(cx, &s, n, ROWS)?) } else { None };
    let mut says = if claim.is_empty() { format!("It is {word}") } else { format!("{}: it is {word}", if holds { "Yes" } else { "No" }) };
    or_both(cx, &s);
    let mut rest = vec![];
    if let Some(r) = &count { rest.push(("Cases", text(often(r)))) } else { says += ". A search looked at it, and a second program read its reasons" }
    if let Some(v) = &yes { if no.is_some() || claim == "satisfiable" { rest.push(("True for example if", text(case(&names, |k| v[k])))) } }
    if let (Some(v), true) = (&no, yes.is_some()) { rest.push(("False for example if", text(case(&names, |k| v[k])))) }
    findings("StatementStatus", a, says, rest)
}
pub fn same(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, names) = open(cx, &Expr::call("Equivalent", a.to_vec()))?;
    let both = |e: &Expr| S::of(&Expr::call("And", vec![e.clone(), Expr::call("Or", names.iter().map(|n| Expr::sym(n)).chain([Expr::bool(true)]).collect())]));
    // Both in terms of the letters of both
    let (Some((S::And(x), _)), Some((S::And(y), _))) = (both(&a[0]), both(&a[1])) else { return cx.refuse(No::Input, "These are no statements") };
    let (x, y) = (x[0].clone(), y[0].clone());
    match witness(cx, &S::Xor(vec![x.clone(), y.clone()]), names.len())? {
        None => findings("SameStatement", a, "Yes: they are equivalent, both true or both false in every case".into(), vec![("Cases", text(if names.len() <= ROWS { format!("all {}", 1u64 << names.len()) } else { "a search with a checked log".into() }))]),
        Some(v) => {
            let word = |s: &S| text(if s.at(&|k| v[k]) { "true" } else { "false" });
            findings("SameStatement", a, format!("No: they differ if {}", case(&names, |k| v[k])), vec![("The first is then", word(&x)), ("The second is then", word(&y))])
        }
    }
}
pub fn argument(cx: &mut Cx, a: &[Expr]) -> R {
    let given = items(&a[0]);
    if given.is_empty() { return cx.refuse(No::Input, "An argument needs at least one statement that is given: ArgumentCheck[{p, Implies[p, q]}, q]") }
    let whole = Expr::call("Implies", vec![Expr::call("And", given.iter().cloned().chain([Expr::bool(true)]).collect()), a[1].clone()]);
    let (s, names) = open(cx, &whole)?;
    match witness(cx, &not(s), names.len())? {
        None => {
            let all = Expr::call("And", given.iter().cloned().chain([Expr::bool(true)]).collect());
            let (g, m) = open(cx, &all)?;
            let empty = witness(cx, &g, m.len())?.is_none();
            findings("ArgumentCheck", a, if empty { "It is valid, but only because what is given can never all be true".into() } else { "It is valid: whenever everything that is given is true, the conclusion is true as well".into() }, vec![])
        }
        Some(v) => findings("ArgumentCheck", a, format!("It is not valid: if {}, all that is given is true and the conclusion is false", case(&names, |k| v[k])), vec![]),
    }
}
/// The first so many cases that make it true, each a list of True and False for the letters in the order of the alphabet.
pub fn instances(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut s, names) = open(cx, &a[0])?;
    let Some(want) = a[1].as_i64().filter(|n| (1..=1000).contains(n)) else { return cx.refuse(No::Input, "It can give from 1 to 1000 cases") };
    let mut out = vec![];
    while out.len() < want as usize {
        let Some(v) = witness(cx, &s, names.len())? else { break };
        out.push(Expr::list(v.iter().map(|b| Expr::bool(*b)).collect()));
        let other = S::Or(v.iter().enumerate().map(|(k, b)| if *b { S::Not(Box::new(S::Var(k))) } else { S::Var(k) }).collect());
        s = S::And(vec![s, other]);
    }
    cx.note(say!("The letters are in the order {names}", names = names.join(", ")));
    done(Expr::list(out))
}
pub fn when(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, names) = open(cx, &a[0])?;
    let r = all(cx, &s, names.len(), 6)?;
    let v: Vec<Expr> = (0..r.len()).filter(|k| r[*k]).map(|k| Expr::list(names.iter().enumerate().map(|(j, n)| Expr::call("Rule", vec![Expr::sym(n), Expr::bool(on(k, j, names.len()))])).collect())).collect();
    if v.is_empty() { cx.note("It is never true, so the list is empty") }
    done(Expr::list(v))
}

// ---------- other ways to write it ----------
/// The result says the same as the question in every case, or it is not given.
fn same_as(cx: &mut Cx, s: &S, r: &[bool], names: &[String]) -> R {
    if rows(s, names.len()) != r { return cx.refuse(No::Unsupported, "The result was compared with the statement case by case and does not agree, so it is not given") }
    done(s.expr(names))
}
pub fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, names) = open(cx, &a[0])?;
    let n = names.len();
    let r = all(cx, &s, n, ROWS)?;
    let flat = form::inward(&form::plain(&s), false);
    let how = a[1].as_str().unwrap_or("").to_uppercase();
    if cx.explains() && matches!(how.as_str(), "DNF" | "CNF" | "NNF") {
        let p = form::plain(&s);
        if p != s { cx.step("ArrowsAway", s.expr(&names), p.expr(&names)) }
        if flat != p { cx.step("DeMorganLaw", p.expr(&names), flat.expr(&names)) }
    }
    let long = "This form would have thousands of parts. BooleanMinimize looks for a short one";
    let out = match how.as_str() {
        "DNF" | "CNF" => {
            let and = how == "CNF";
            cx.spend(200_000)?;
            let Some(v) = form::spread(&flat, and) else { return cx.refuse(No::Unsupported, long) };
            let out = form::write(&v, and);
            if out != flat { cx.step("DistributiveLaw", flat.expr(&names), out.expr(&names)) }
            out
        }
        "NNF" => flat,
        "FULLDNF" | "FULLCNF" => form::write(&form::full(&r, n, how == "FULLCNF"), how == "FULLCNF"),
        "ANF" => form::sum(&form::parity(&r, n)),
        "NAND" | "NOR" => form::gates(&flat, how == "NAND"),
        // Only "and" and "not", or only "or" and "not"
        "AND" | "OR" => only(&flat, how == "AND"),
        _ => return cx.refuse(No::Input, "The form can be \"DNF\", \"CNF\", \"NNF\", \"FullDNF\", \"FullCNF\", \"ANF\", \"NAND\", \"NOR\", \"AND\" or \"OR\""),
    };
    if out.size() > 4000 { return cx.refuse(No::Unsupported, long) }
    same_as(cx, &out, &r, &names)
}
fn only(s: &S, and: bool) -> S {
    let no = |v: &[S]| v.iter().map(|x| not(only(x, and))).collect::<Vec<_>>();
    match s {
        S::Or(v) if and => S::Not(Box::new(S::And(no(v)))),
        S::And(v) if !and => S::Not(Box::new(S::Or(no(v)))),
        S::And(v) => S::And(v.iter().map(|x| only(x, and)).collect()),
        S::Or(v) => S::Or(v.iter().map(|x| only(x, and)).collect()),
        s => s.clone(),
    }
}
pub fn minimize(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, names) = open(cx, &a[0])?;
    let r = all(cx, &s, names.len(), LEAST)?;
    let and = match a[1].as_str() { Some("DNF") => false, Some("CNF") => true, _ => return cx.refuse(No::Input, "The form can be \"DNF\", an or of ands, or \"CNF\", an and of ors") };
    cx.spend(5_000_000)?;
    let Some((v, sure)) = form::least(&r, names.len(), and, &mut 40_000_000) else { return cx.refuse(No::Unsupported, "Too many ways to write this statement were found to compare them all") };
    if !sure { cx.note("Not every choice of parts was compared, so there may be a shorter form") }
    same_as(cx, &form::write(&v, and), &r, &names)
}
pub fn simplify(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, names) = open(cx, &a[0])?;
    let r = all(cx, &s, names.len(), LEAST)?;
    cx.spend(5_000_000)?;
    let Some((out, _)) = form::simplest(&s, &r, names.len(), &mut 40_000_000) else { return cx.refuse(No::Unsupported, "Too many ways to write this statement were found to compare them all") };
    if cx.explains() && out != s {
        let (p, flat) = (form::plain(&s), form::inward(&form::plain(&s), false));
        if flat == out {
            if p != s { cx.step("ArrowsAway", s.expr(&names), p.expr(&names)) }
            if p != flat { cx.step("DeMorganLaw", p.expr(&names), flat.expr(&names)) }
        } else {
            cx.step("SameTable", s.expr(&names), out.expr(&names));
        }
    }
    cx.note(say!("Both are {often}", often = often(&r)));
    same_as(cx, &out, &r, &names)
}
/// "if it rains, then the ground is wet" has texts where a statement has letters.
fn clauses(e: &Expr) -> Option<(String, String)> {
    let [a, b] = e.args() else { return None };
    Some((a.as_str()?.into(), b.as_str()?.into()))
}
fn sentence(t: String) -> R {
    let mut c = t.chars();
    done(text(c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())))
}
pub fn negate(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some((p, q)) = clauses(&a[0]) {
        cx.note("\"If p, then q\" fails only where p is true and q is false");
        return sentence(format!("{p}, and {}", read::opposite(&q)));
    }
    if let Some(t) = a[0].as_str() { return sentence(read::negated(t)) }
    let (s, names) = open(cx, &a[0])?;
    let out = match &s {
        // What school teaches: "p and not q" is where "if p then q" fails
        S::Then(p, q) => form::join(true, vec![(**p).clone(), form::inward(&form::plain(q), true)]),
        s => form::inward(&form::plain(s), true),
    };
    let r = all(cx, &not(s), names.len(), ROWS)?;
    same_as(cx, &out, &r, &names)
}
/// The statement as "if p then q"
fn arrow(cx: &mut Cx, e: &Expr) -> R<(S, S, Vec<String>)> {
    match open(cx, e)? {
        (S::Then(p, q), n) => Ok((*p, *q, n)),
        _ => cx.refuse(No::Input, "Only a statement of the form \"if p then q\" has a converse, an inverse and a contrapositive"),
    }
}
fn then(p: S, q: S, names: &[String]) -> R {
    done(S::Then(Box::new(p), Box::new(q)).expr(names))
}
pub fn converse(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("The converse need not be true where the statement is");
    if let Some((p, q)) = clauses(&a[0]) { return sentence(format!("if {q}, then {p}")) }
    let (p, q, n) = arrow(cx, &a[0])?;
    then(q, p, &n)
}
pub fn inverse(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("The inverse says the same as the converse, and need not be true where the statement is");
    if let Some((p, q)) = clauses(&a[0]) { return sentence(format!("if {}, then {}", read::opposite(&p), read::opposite(&q))) }
    let (p, q, n) = arrow(cx, &a[0])?;
    then(not(p), not(q), &n)
}
pub fn contrapositive(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("The contrapositive says the same as the statement: both are true or both are false");
    if let Some((p, q)) = clauses(&a[0]) { return sentence(format!("if {}, then {}", read::opposite(&q), read::opposite(&p))) }
    let (p, q, n) = arrow(cx, &a[0])?;
    then(not(q), not(p), &n)
}
/// Letters from a list, or p, q, r
fn letters(cx: &mut Cx, e: &Expr, n: usize) -> R<Vec<String>> {
    if e.is_empty() { return Ok(if n <= 4 { ["p", "q", "r", "s"][..n].iter().map(|t| t.to_string()).collect() } else { (1..=n).map(|k| format!("x{k}")).collect() }) }
    let v: Vec<String> = items(e).iter().filter_map(|x| x.as_sym().map(|s| s.name().to_string()).or(x.as_str().map(String::from))).collect();
    let mut sorted = v.clone();
    sorted.sort();
    sorted.dedup();
    if v.len() != n || sorted.len() != n { return cx.refuse(No::Input, say!("This needs {n} different letters", n)) }
    Ok(v)
}
pub fn from_table(cx: &mut Cx, a: &[Expr]) -> R {
    let truth = |e: &Expr| match e.as_i64() { Some(1) => Some(true), Some(0) => Some(false), _ => e.as_sym().and_then(|s| match s.name() { "True" => Some(true), "False" => Some(false), _ => None }) };
    let Some(r) = items(&a[0]).iter().map(truth).collect::<Option<Vec<bool>>>() else { return cx.refuse(No::Input, "The values are True and False, or 1 and 0") };
    let n = r.len().trailing_zeros() as usize;
    if r.len() != 1 << n || n == 0 || n > LEAST { return cx.refuse(No::Input, "A table has 2, 4, 8, 16 ... values, one for each case, for up to 8 letters") }
    let names = letters(cx, &a[1], n)?;
    cx.spend(5_000_000)?;
    let Some((out, _)) = form::simplest(&form::write(&form::full(&r, n, false), false), &r, n, &mut 40_000_000) else { return cx.refuse(No::Unsupported, "Too many ways to write this were found to compare them all") };
    cx.note(say!("The rows are taken as in a truth table: the letters {names} all true first, all false last", names = names.join(", ")));
    same_as(cx, &out, &r, &names)
}
pub fn minterms(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[1].len();
    if n == 0 || n > LEAST { return cx.refuse(No::Input, "Name the letters, from 1 to 8 of them: BooleanMinterms[{1, 3}, {a, b}]") }
    let names = letters(cx, &a[1], n)?;
    let Some(m) = items(&a[0]).iter().map(|k| k.as_i64().filter(|k| (0..1 << n).contains(k))).collect::<Option<Vec<i64>>>() else { return cx.refuse(No::Input, say!("With {n} letters the minterms have the numbers from 0 to {most}", n, most = (1i64 << n) - 1)) };
    // Number k as people write it: the first letter is the highest bit, and 1 is true
    let r: Vec<bool> = (0..1usize << n).map(|k| m.contains(&(((1 << n) - 1 - k) as i64))).collect();
    cx.spend(8 << n)?;
    same_as(cx, &form::write(&form::full(&r, n, false), false), &r, &names)
}

// ---------- the map of Karnaugh ----------
pub fn map(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, names) = open(cx, &a[0])?;
    let n = names.len();
    if !(2..=4).contains(&n) { return cx.refuse(No::Unsupported, say!("A map is drawn for 2, 3 or 4 letters, and this statement has {n}", n)) }
    let r = all(cx, &s, n, 4)?;
    cx.spend(200_000)?;
    let Some((v, _)) = form::least(&r, n, false, &mut 10_000_000) else { return cx.refuse(No::Unsupported, "This map could not be worked out") };
    // Neighbours differ in one letter: 00, 01, 11, 10
    let gray = |k: usize| k ^ (k >> 1);
    let (down, right) = (n / 2, n - n / 2);
    let (h, w) = (1usize << down, 1usize << right);
    let row = |i: usize, j: usize| (1usize << n) - 1 - (gray(i) << right | gray(j));
    let (x, y) = (|j: usize| j as f64 * 1.4, |i: usize| -(i as f64) * 1.4);
    let mut p = Picture::new([-1.7, x(w) + 0.3], [y(h) - 0.3, 1.6]);
    for i in 0..=h { p = p.line([[0.0, y(i)], [x(w), y(i)]], "dim", 1.0) }
    for j in 0..=w { p = p.line([[x(j), 0.0], [x(j), y(h)]], "dim", 1.0) }
    let bits = |k: usize, n: usize| (0..n).rev().map(|b| if gray(k) >> b & 1 == 1 { '1' } else { '0' }).collect::<String>();
    for i in 0..h { p = p.text([-0.2, y(i) - 0.7], bits(i, down), "ink", -1) }
    for j in 0..w { p = p.text([x(j) + 0.7, 0.35], bits(j, right), "ink", 0) }
    p = p.text([-0.9, 0.35], names[..down].join(""), "series1", 0).text([x(w) / 2.0, 1.1], names[down..].join(""), "series1", 0);
    for i in 0..h { for j in 0..w { p = p.text([x(j) + 0.7, y(i) - 0.7], if r[row(i, j)] { "1" } else { "0" }, if r[row(i, j)] { "ink" } else { "dim" }, 0) } }
    // Each group as frames around its cells; one that goes over the edge has a frame on both sides
    for (c, t) in v.iter().enumerate() {
        let cells = form::covered(t, n);
        let rows: Vec<usize> = (0..h).filter(|i| (0..w).any(|j| cells.contains(&row(*i, j)))).collect();
        let columns: Vec<usize> = (0..w).filter(|j| (0..h).any(|i| cells.contains(&row(i, *j)))).collect();
        let in_ = 0.1 + 0.06 * (c % 4) as f64;
        for (i0, i1) in runs(&rows) { for (j0, j1) in runs(&columns) {
            let (x0, x1, y0, y1) = (x(j0) + in_, x(j1 + 1) - in_, y(i0) - in_, y(i1 + 1) + in_);
            p = p.line([[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]], ["series1", "series2", "series3", "series5", "series6", "series7", "series8", "series4"][c % 8], 2.0)
                .mark(&format!("group{}-{i0}-{j0}", c + 1), say!("The group {part}", part = form::write(&[*t], false).text(&names, false)), None);
        } }
    }
    let short = form::write(&v, false).text(&names, false);
    done(p.say(say!("The map of {s}: {ones} cells with 1 in {k} groups, which give {short}", s = s.text(&names, false), ones = r.iter().filter(|b| **b).count(), k = v.len(), short)).done())
}
/// Neighbours as one: 0, 1, 3 is 0 to 1 and 3 to 3.
fn runs(v: &[usize]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = vec![];
    for k in v { match out.last_mut() { Some(l) if l.1 + 1 == *k => l.1 = *k, _ => out.push((*k, *k)) } }
    out
}
