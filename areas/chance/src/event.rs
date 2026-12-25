//! Chances of two events A and B: `P(A) = 0.5, P(B) = 0.6, independent, P(A or B)`. Everything that such a question gives is an
//! equation between P(A), P(B) and P(A and B), so they are solved together, and what cannot be settled is said to be open.
use crate::read::{is_chance, percent, rule, s};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// `c + x P(A) + y P(B) + z P(A and B)`
type Form = [Rat; 4];
fn form(v: [i64; 4]) -> Form {
    v.map(Rat::from)
}
/// "a and not b": which event stands for it, or two if it is a chance of one given another.
fn read(t: &str) -> Option<(Form, Option<Form>)> {
    let one = |t: &str| {
        let t = t.trim();
        let (not, t) = match t.strip_prefix("not ").or(t.strip_suffix('\'')).or(t.strip_suffix("^c")) { Some(t) => (true, t), None => (false, t) };
        match t { "a" => Some((0, not)), "b" => Some((1, not)), _ => None }
    };
    let both = |x: bool, y: bool| match (x, y) { (false, false) => [0, 0, 0, 1], (false, true) => [0, 1, 0, -1], (true, false) => [0, 0, 1, -1], (true, true) => [1, -1, -1, 1] };
    let alone = |k: usize, not: bool| { let mut v = [not as i64, 0, 0, 0]; v[k + 1] = if not { -1 } else { 1 }; v };
    let pair = |p: &str| { let (x, y) = t.split_once(p)?; let (x, y) = (one(x)?, one(y)?); (x.0 != y.0).then_some((x, y)) };
    let order = |(x, y): ((usize, bool), (usize, bool))| if x.0 == 0 { (x.1, y.1) } else { (y.1, x.1) };
    if let Some(p) = pair(" and ") { let (x, y) = order(p); return Some((form(both(x, y)), None)) }
    // A or B is whatever is not neither
    if let Some(p) = pair(" or ") { let (x, y) = order(p); let v = both(!x, !y); return Some((form([1 - v[0], -v[1], -v[2], -v[3]]), None)) }
    if let Some(p) = pair(" given ") { let (x, y) = order(p); return Some((form(both(x, y)), Some(form(alone(p.1.0, p.1.1))))) }
    one(t).map(|(k, not)| (form(alone(k, not)), None))
}
const LINKS: &[(&str, &str)] = &[("mutually exclusive", "exclusive"), ("disjoint", "exclusive"), ("incompatible", "exclusive"), ("not independent", "dependent"), ("independent", "independent")];
/// The whole question as a call: `EventChance[{"a" -> 1/2, "b" -> 3/5, "independent"}, "a or b"]`
pub fn question(t: &str) -> Option<Expr> {
    let (facts, asked) = parts(t)?;
    // Three chances and no question: what else they fix is the chance of either
    let asked = asked.or_else(|| facts.iter().any(|f| f.args_of("Rule").is_some_and(|r| r[0].as_str() == Some("a and b"))).then(|| s("a or b")));
    Some(Expr::call("EventChance", vec![Expr::list(facts), asked?])).filter(is_question)
}
/// `P(A) = 0.5 and P(B) = 0.6, independent`
pub fn read_facts(t: &str) -> Option<Expr> {
    parts(t).filter(|p| p.1.is_none()).map(|p| Expr::list(p.0)).filter(is_facts)
}
/// `P(A or B)`
pub fn read_event(t: &str) -> Option<Expr> {
    parts(t).filter(|p| p.0.is_empty())?.1
}
/// What is given, and what is asked for.
fn parts(t: &str) -> Option<(Vec<Expr>, Option<Expr>)> {
    let mut t = fold(t.trim()).replace('\u{2229}', " and ").replace('\u{222a}', " or ").replace(['|', '\u{2223}'], " given ").replace(['\u{ac}', '~'], "not ").replace('\u{2019}', "'").replace("pr(", "p(").replace("prob(", "p(").replace("probability of ", "").replace("p (", "p(");
    if !t.contains("p(") || t.len() > 300 { return None }
    let mut given = vec![];
    for (w, name) in LINKS {
        if t.contains(w) { t = t.replacen(w, " ", 1); given.push(s(name)); break }
    }
    let (mut facts, mut asked, mut rest) = (vec![], None, String::new());
    while let Some(k) = t.find("p(") {
        rest += &t[..k];
        let (inner, more) = t[k + 2..].split_once(')')?;
        let name = inner.split_whitespace().collect::<Vec<_>>().join(" ");
        read(&name)?;
        let more = more.trim_start();
        let value = more.strip_prefix(['=', ':']).or(more.strip_prefix("is ")).unwrap_or(more).trim_start();
        let n = value.find(|c: char| !(c.is_ascii_digit() || "./%".contains(c))).unwrap_or(value.len());
        // The full stop at the end of a sentence is no part of a number
        let number = value[..n].trim_end_matches('.');
        if number.is_empty() {
            if asked.replace(name).is_some() { return None }
            t = value.into();
        } else {
            facts.push(rule(&name, quod_area::unit::number(number.trim_end_matches('%')).map(|r| if number.ends_with('%') { &r / &Rat::from(100) } else { r }).map(Expr::rat)?));
            t = value[number.len()..].into();
        }
        if t.contains("p(") { rest.push(' ') }
    }
    rest += &format!(" {t}");
    let known = |w: &str| ["", "and", "if", "find", "what", "whats", "is", "calculate", "the", "events", "event", "two", "a", "b", "are", "given", "that", "with", "for", "let", "then", "where", "suppose", "determine", "compute"].contains(&w);
    if !rest.split(|c: char| c.is_whitespace() || ",;.?:=".contains(c)).all(known) { return None }
    facts.extend(given);
    Some((facts, asked.map(|a| s(&a))))
}
/// What it gives: `{"P(A or B)" -> 4/5}`
fn answer(e: &Expr) -> Option<Rat> {
    let [r] = e.args_of("List")? else { return None };
    let [n, p] = r.args_of("Rule")? else { return None };
    p.as_rat().filter(|_| n.as_str().is_some_and(|n| n.starts_with("P(")))
}
pub fn is_question(e: &Expr) -> bool {
    answer(e).is_some() || matches!(e.args_of("EventChance"), Some([f, a]) if is_facts(f) && is_event(a))
}
pub fn is_event(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read(t).is_some())
}
pub fn is_facts(e: &Expr) -> bool {
    let one = |x: &Expr| LINKS.iter().any(|l| x.as_str() == Some(l.1)) || matches!(x.args_of("Rule"), Some([n, p]) if is_event(n) && p.as_rat().is_some());
    e.args_of("List").is_some_and(|v| !v.is_empty() && v.len() < 8 && v.iter().all(one))
}
fn named(t: &str) -> String {
    format!("P({})", t.split(' ').map(|w| if matches!(w, "a" | "b" | "a'" | "b'") { w.to_uppercase() } else { w.into() }).collect::<Vec<_>>().join(" "))
}
pub fn said_event(e: &Expr) -> String {
    named(e.as_str().unwrap_or(""))
}
pub fn said_facts(facts: &Expr) -> String {
    let v: Vec<String> = facts.args().iter().map(|f| match f.args_of("Rule") { Some([n, p]) => format!("{} = {p}", named(n.as_str().unwrap_or(""))), _ => match f.as_str() { Some("exclusive") => "A and B mutually exclusive".into(), t => format!("A and B {}", t.unwrap_or("")) } }).collect();
    v.join(", ")
}
/// Rows that say `form = 0`, brought into steps. `None` if they contradict each other.
fn solve(mut rows: Vec<Form>) -> Option<Vec<Form>> {
    let mut done: Vec<Form> = vec![];
    for k in 1..4 {
        let Some(j) = rows.iter().position(|r| !r[k].is_zero()) else { continue };
        let r = rows.swap_remove(j);
        let f = r[k].recip();
        let r = r.map(|x| &x * &f);
        for q in rows.iter_mut().chain(done.iter_mut()) { *q = less(q, &r, k) }
        done.push(r);
    }
    rows.iter().all(|r| r[0].is_zero()).then_some(done)
}
fn less(q: &Form, r: &Form, k: usize) -> Form {
    let f = q[k].clone();
    [0, 1, 2, 3].map(|j| &q[j] - &(&f * &r[j]))
}
/// The value of a form, if the rows settle it.
fn value(rows: &[Form], f: &Form) -> Option<Rat> {
    let mut f = f.clone();
    for r in rows { if let Some(k) = (1..4).find(|k| !r[*k].is_zero()) { f = less(&f, r, k) } }
    f[1..].iter().all(Rat::is_zero).then(|| f[0].clone())
}
/// 1/8 as "1 in 8"
pub fn one_in(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(100)?;
    match answer(&a[0]) { Some(p) if !p.is_zero() => Ok(Out::Done(s(&crate::ask::one_in(&p)))), _ => cx.refuse(No::Undefined, "What never happens is not one in any number") }
}
pub fn chance(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1000)?;
    let (Some(asked), facts) = (a[1].as_str().and_then(read), a[0].args()) else { return Ok(Out::Same) };
    let (mut rows, mut link) = (vec![], "");
    for f in facts {
        let Some([n, p]) = f.args_of("Rule") else { link = f.as_str().unwrap_or(""); continue };
        let (Some(name), Some(x)) = (n.as_str(), p.as_rat()) else { return Ok(Out::Same) };
        if !is_chance(p) { return cx.refuse(No::Input, say!("{name} = {p} is no chance: a chance lies between 0 and 1", name = named(name), p = p.clone())) }
        let Some((top, under)) = read(name) else { return Ok(Out::Same) };
        // P(A given B) = q says P(A and B) = q P(B)
        let under = under.unwrap_or(form([1, 0, 0, 0]));
        rows.push([0, 1, 2, 3].map(|k| &top[k] - &(&x * &under[k])));
    }
    let against = "These chances cannot all be true at once";
    if link == "exclusive" { rows.push(form([0, 0, 0, 1])) }
    let Some(mut v) = solve(rows.clone()) else { return cx.refuse(No::Input, against) };
    if link == "independent" {
        for (k, other) in [(1, 2), (2, 1)] {
            let mut own = form([0, 0, 0, 0]);
            own[k] = Rat::one();
            if let Some(x) = value(&v, &own) {
                let mut r = form([0, 0, 0, 1]);
                r[other] = -&x;
                rows.push(r);
            }
        }
        v = match solve(rows) { Some(v) => v, None => return cx.refuse(No::Input, "These chances do not fit two independent events") };
        cx.note("Independent: P(A and B) = P(A) P(B)");
    }
    // Each of the four things that can happen has a chance of 0 or more
    for (t, name) in [("a and b", "A and B"), ("a and not b", "A without B"), ("not a and b", "B without A"), ("not a and not b", "neither A nor B")] {
        if let Some(x) = read(t).and_then(|f| value(&v, &f.0)).filter(Rat::is_neg) {
            return cx.refuse(No::Input, say!("{against}: {name} would have the chance {x}", against, name, x = Expr::rat(x)));
        }
    }
    let open = "What is given does not settle this. Say whether A and B are independent or mutually exclusive, or give P(A and B)";
    let Some(top) = value(&v, &asked.0) else { return cx.refuse(No::Input, open) };
    let p = match asked.1 {
        None => top,
        Some(u) => match value(&v, &u) { None => return cx.refuse(No::Input, open), Some(u) if u.is_zero() => return cx.refuse(No::Undefined, "The condition never happens, so there is no chance under it"), Some(u) => &top / &u },
    };
    if p.is_neg() || p > Rat::one() { return cx.refuse(No::Input, against) }
    if a[1].as_str().is_some_and(|t| t.contains(" or ")) { cx.note("P(A or B) = P(A) + P(B) - P(A and B), so that both together are not counted twice") }
    cx.note(say!("That is {p}", p = percent(p.to_f64())));
    Ok(Out::Done(Expr::list(vec![rule(&named(a[1].as_str().unwrap_or("")), Expr::rat(p))])))
}
