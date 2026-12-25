//! What a formula of an area rests on: `.rests("W: Work[W, F, s]; Newton2[F, m, a]; Speeding[v, 0, a, t]; Way[s, 0, v, t]")`. The
//! laws stand in `laws.txt`; here they are put together, and the formula has to follow from them. The letters stand for sizes with
//! their units, 2 kg and not 2, so what is shown holds in any units.
use crate::laws::{self, Given, Problem};
use crate::logic::{pos, zero};
use crate::refute::decided;
use crate::sentence::symbols;
use crate::statement::*;
use crate::term::{and, inv, name, not, number, Term};
use crate::File;
use quod_expr::Expr;
use quod_num::Rat;
use std::sync::Arc;

pub struct Rests {
    /// The formulas in the letters of the laws
    pub says: Vec<Claim>,
    pub given: Vec<Given>,
    /// Letters for constants, as they are told: `g = 9.80665 m/s^2`
    pub constants: Vec<String>,
    pub file: File,
}
/// `result`: the name of a relation, whose formula has no left side. Err says what an author has to change
pub fn rests(result: Option<&str>, formulas: &[&str], line: &str) -> Result<Rests, String> {
    let (letter, laws) = match (result, line.split_once(": ")) {
        (Some(_), Some((x, r))) if x.len() < 6 && x.chars().all(char::is_alphanumeric) => (Some(x), r),
        (Some(_), _) => return Err("it begins with the letter that the result has in the laws, as in `W: Work[W, F, s]`".into()),
        (None, _) => (None, line),
    };
    let mut constants = vec![];
    let mut says = vec![];
    for f in formulas {
        let e = quod_expr::parse(f).map_err(|m| format!("{f}: {}", m.msg))?;
        let (a, b) = match (letter, e.args_of("Equal")) { (Some(x), _) => (Expr::sym(x), e), (None, Some([a, b])) => (a.clone(), b.clone()), _ => return Err(format!("{f} is no equation")) };
        says.push(equation(&a, &b, &mut constants).ok_or_else(|| format!("{f} has a function that the laws do not speak of"))?);
    }
    let (mut given, mut labels) = (vec![], vec![]);
    // Steps on the way, for a long calculation: `so v^2 r == G M`
    let mut steps = vec![];
    for item in laws.split(';').map(str::trim).filter(|t| !t.is_empty()) {
        if let Some(t) = item.strip_prefix("so ") {
            let e = quod_expr::parse(t).map_err(|m| format!("{t}: {}", m.msg))?;
            let [a, b] = e.args_of("Equal").ok_or("a step is an equation")? else { return Err("a step is an equation".into()) };
            steps.push(laws::as_term(&equation(a, b, &mut constants).ok_or("a function that nobody knows here")?).ok_or("a formula that a file cannot have")?);
            continue;
        }
        let (what, words) = item.split_once(": ").unwrap_or((item, ""));
        let e = quod_expr::parse(what).map_err(|m| format!("{what}: {}", m.msg))?;
        if let Some([a, b]) = e.args_of("Equal") {
            if words.is_empty() { return Err(format!("say in words what {what} means: `{what}: the way there and back`")) }
            let c = equation(a, b, &mut constants).ok_or("a function that nobody knows here")?;
            labels.push(Given { kind: "supposed".into(), name: words.into(), says: c.say(), more: String::new() });
            given.push(c);
        } else if let Some([x, z]) = e.args_of("Greater").or(e.args_of("Unequal")).filter(|a| a[1].is_int(0) && a[0].as_sym().is_some()) {
            let c = Claim::Rel(if e.head_name() == Some("Greater") { Rel::Gt } else { Rel::Ne }, x.clone(), z.clone());
            labels.push(above(&c));
            given.push(c);
        } else {
            let l = e.head_name().and_then(laws::short).ok_or_else(|| format!("{what} is no law of laws.txt"))?;
            if l.letters.len() != e.args().len() { return Err(format!("{what} has {} letters, and the law has {}: {}", e.args().len(), l.letters.len(), l.letters.join(", "))) }
            let args: Vec<Expr> = e.args().iter().map(|a| plainly(a, &mut constants)).collect::<Option<_>>().ok_or("a function that nobody knows here")?;
            // All letters at once: a law may be used with its own letters in other places
            let put = |x: &Expr| x.rebuild(&|_| false, &mut |t| t.as_sym().map(|s| if s.name() == "Pi" { "pi" } else { s.name() }.to_string()).and_then(|s| l.letters.iter().position(|n| *n == s)).map_or(t.clone(), |k| args[k].clone()));
            let Claim::Rel(r, a, b) = l.claim() else { return Err("a law is an equation".into()) };
            let c = Claim::Rel(r, tidy(&put(&a)), tidy(&put(&b)));
            labels.push(Given { says: c.say(), ..l.given() });
            given.push(c);
        }
    }
    // What is divided by is above 0
    let mut below: Vec<Arc<str>> = vec![];
    for e in says.iter().chain(&given).flat_map(Claim::formulas) { e.any(&mut |t| { if let (Some("Power"), [b, n]) = (t.head_name(), t.args()) { if n.as_i64().is_some_and(|n| n < 0) { for x in symbols(b) { if !below.contains(&x) { below.push(x); } } } } false }); }
    for x in below {
        let c = Claim::Rel(Rel::Gt, Expr::sym(&x), 0.into());
        if !given.contains(&c) { labels.push(above(&c)); given.push(c); }
    }
    // The conditions come first: a law that divides by r speaks of nothing before r > 0 is said
    let mut order: Vec<usize> = (0..given.len()).collect();
    order.sort_by_key(|k| labels[*k].kind != "condition");
    let (given, labels): (Vec<Claim>, Vec<Given>) = order.into_iter().map(|k| (given[k].clone(), labels[k].clone())).unzip();
    let mut letters: Vec<Letter> = vec![];
    for e in given.iter().chain(&says).flat_map(Claim::formulas) { for x in symbols(e) { if !letters.iter().any(|l| l.name == x) { letters.push(Letter { name: x, sort: Sort::Real }); } } }
    let s = Statement { there: false, letters, given, added: 0, claim: if says.len() == 1 { says[0].clone() } else { Claim::And(says.clone()) } };
    let found = fitting(&s);
    // Sizes that people would think of, if there are such
    let values = found.iter().find(|v| v.values().all(|r| *r > Rat::zero())).or(found.first()).ok_or("no numbers fit all of it, so it says nothing")?.clone();
    if let Some(v) = found.iter().find(|v| s.claim.holds(v) == Some(false)) {
        let at = v.iter().map(|(x, r)| format!("{x} = {r}")).collect::<Vec<_>>().join(", ");
        return Err(format!("{} does not follow: {at}", crate::broken(&s.claim, v).unwrap_or(&s.claim).say()));
    }
    let l = s.lower(true).ok_or("a name of a letter that a file cannot have")?;
    let plain = |t: &Term| [2, 3, 4].iter().fold(t.clone(), |t, k| t.swap(&inv(&number(*k)), &number(Rat::frac(1, *k))));
    let given: Vec<(Term, Given)> = l.given.iter().zip(&s.given).zip(labels).map(|((t, c), g)| (match c { Claim::Rel(Rel::Gt, x, _) => pos(&name(x.as_sym().expect("a letter").name())), _ => plain(t) }, g)).collect();
    let goal = says.iter().map(|c| laws::as_term(c).ok_or("a formula that a file cannot have")).collect::<Result<Vec<_>, _>>()?;
    let (last, front) = goal.split_last().ok_or("no formula")?;
    let goal = front.iter().rev().fold(last.clone(), |r, p| and(p, &r));
    let hints = given.iter().filter_map(|g| g.0.of::<1>("Pos").map(|[x]| not(&zero(x)))).chain(steps).collect();
    let count = given.iter().filter(|g| g.1.kind != "condition").count();
    let about = format!("{}\nThe letters are sizes with their units.", says.iter().map(Claim::say).collect::<Vec<_>>().join(" and "));
    let named: Vec<String> = given.iter().map(|g| g.1.name.clone()).collect();
    let p = Problem { units: vec![], given, goal, values: values.iter().map(|(x, r)| (x.to_string(), number(r.clone()))).collect(), hints };
    let (given, file) = p.follows(&about).ok_or("no numbers contradict it, and no way from the laws to it was found")?;
    if given.iter().filter(|g| g.kind != "condition").count() < count {
        let mut left = named;
        for g in &given { if let Some(k) = left.iter().position(|n| *n == g.name) { left.remove(k); } }
        return Err(format!("not needed for it: {}", left.join(", ")));
    }
    Ok(Rests { says, given, constants, file })
}
fn above(c: &Claim) -> Given { Given { kind: "condition".into(), name: c.say(), says: String::new(), more: String::new() } }
fn tidy(e: &Expr) -> Expr { e.rebuild(&|_| false, &mut |t| match (t.head_name(), t.args()) {
    // 0 + a t, and (0 + v) t
    (Some("Plus"), a) => { let v: Vec<Expr> = a.iter().filter(|x| !x.is_int(0)).cloned().collect(); match v.len() { 0 => 0.into(), 1 => v[0].clone(), _ => Expr::call("Plus", v) } }
    _ => t,
}) }
/// The equation in letters: a constant becomes a letter, a root is squared, an angle speaks through its sine S and cosine C
fn equation(a: &Expr, b: &Expr, constants: &mut Vec<String>) -> Option<Claim> {
    let (a, b) = (plainly(a, constants)?, plainly(b, constants)?);
    let square = |e: &Expr| Expr::call("Power", vec![e.clone(), 2.into()]);
    let under = |e: &Expr| -> Option<Expr> { match (e.head_name(), e.args()) {
        (Some("Sqrt"), [x]) => Some(x.clone()),
        (Some("Times"), v) if v.iter().filter(|x| x.head_name() == Some("Sqrt")).count() == 1 => Some(Expr::call("Times", v.iter().map(|x| if x.head_name() == Some("Sqrt") { x.args()[0].clone() } else { square(x) }).collect())),
        _ => None,
    } };
    if let Some(x) = under(&b) { return Some(Claim::Rel(Rel::Eq, square(&a), x)) }
    if let Some([x]) = b.args_of("ArcTan") { return Some(Claim::Rel(Rel::Eq, Expr::sym("S"), Expr::call("Times", vec![Expr::sym("C"), x.clone()]))) }
    let odd = [&a, &b].iter().any(|e| e.any(&mut |t| matches!(t.head_name(), Some(h) if !["Plus", "Times", "Power"].contains(&h))));
    (!odd).then_some(Claim::Rel(Rel::Eq, a, b))
}
fn plainly(e: &Expr, constants: &mut Vec<String>) -> Option<Expr> {
    let mut good = true;
    let mut say = |t: String| if !constants.contains(&t) { constants.push(t) };
    let whole = |t: &Expr| matches!(t.head_name(), Some("Quantity" | "Sin" | "Cos" | "Tan"));
    let e = e.rebuild(&|_| false, &mut |t| {
        if t.is_sym("Pi") { return Expr::sym("pi") }
        if !whole(&t) { return t }
        let two = |x: &Expr| x.args_of("Times").is_some_and(|v| v.len() == 2 && v[0].is_int(2));
        let (s, c) = (Expr::sym("S"), Expr::sym("C"));
        match (t.head_name(), t.args()) {
            (Some("Sin"), [x]) if two(x) => Expr::call("Times", vec![2.into(), s, c]),
            (Some("Sin"), [x]) if x.as_sym().is_some() => s,
            (Some("Cos"), [x]) if x.as_sym().is_some() => c,
            (Some("Tan"), [x]) if x.as_sym().is_some() => Expr::call("Times", vec![s, Expr::call("Power", vec![c, (-1).into()])]),
            (Some("Quantity"), [n, u]) => match u.as_str() {
                Some("m/s^2") => { say(format!("g = {} m/s²", decimal(n))); Expr::sym("g") }
                Some("m^3/(kg*s^2)") => { say("G is the constant of gravitation, 6.67430e-11 m³/(kg s²)".into()); Expr::sym("G") }
                Some("kg/m^3") => { say(format!("rho = {} kg/m³", decimal(n))); Expr::sym("rho") }
                _ => { good = false; t.clone() }
            },
            _ => { good = false; t.clone() }
        }
    });
    good.then_some(e)
}
fn decimal(e: &Expr) -> String { e.as_rat().map_or(e.to_string(), |r| laws::decimal(&r)) }
/// Some sets of numbers for which all that is supposed holds
pub(crate) fn fitting(s: &Statement) -> Vec<Values> {
    let mut found = vec![];
    fill(s, &mut Values::new(), &mut 4000, &mut found);
    found
}
/// Numbers that fit the equations. Letters that an equation decides get their value from it, the others small numbers
fn fill(s: &Statement, at: &mut Values, left: &mut usize, out: &mut Vec<Values>) {
    if *left == 0 || out.len() >= 12 { return }
    *left -= 1;
    // An equation whose letters all have a value has to hold; one with a letter left decides it
    let mut next: Option<(Arc<str>, Vec<Rat>)> = None;
    let mut open: Vec<Arc<str>> = vec![];
    for g in &s.given {
        let mut free: Vec<Arc<str>> = vec![];
        for e in g.formulas() { for x in symbols(e) { if !at.contains_key(&x) && !free.contains(&x) { free.push(x); } } }
        match &free[..] {
            [] => if g.holds(at) != Some(true) { return },
            [x] if next.is_none() && matches!(g, Claim::Rel(Rel::Eq, ..)) => { let one = Statement { given: vec![g.clone()], ..s.clone() }; next = decided(&one, at, x).map(|v| (x.clone(), v)); }
            _ => {}
        }
        if matches!(g, Claim::Rel(Rel::Eq, ..)) { open.extend(free); }
    }
    if let Some((x, v)) = next {
        for r in v { at.insert(x.clone(), r); fill(s, at, left, out); }
        at.remove(&x);
        return;
    }
    // A square is no root afterwards if its letter is chosen first
    let degree = |x: &Arc<str>| s.given.iter().flat_map(Claim::formulas).filter(|e| e.any(&mut |t| t.args_of("Power").is_some_and(|a| a[0].as_sym().is_some_and(|s| *s.name() == **x) && !a[1].is_int(-1)))).count();
    let Some(x) = s.letters.iter().map(|l| &l.name).filter(|x| !at.contains_key(*x)).max_by_key(|x| (degree(x), open.iter().filter(|o| o == x).count())).cloned() else {
        if s.given.iter().all(|g| g.holds(at) == Some(true)) { out.push(at.clone()); }
        return;
    };
    // The third number of a triangle such as 3, 4, 5 has a place here too
    for r in [Rat::from(2), 1.into(), 3.into(), Rat::frac(3, 5), 5.into(), 4.into()] { at.insert(x.clone(), r); fill(s, at, left, out); }
    at.remove(&x);
}
