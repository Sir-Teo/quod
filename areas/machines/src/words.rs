//! A system as text. A line is an equation (`x' = v`, `k = 50`, `x(0) = 1`, `when x < 0: v = -0.8 v`, `every 0.1: u = 1 - x`),
//! a part (`mass m 2 kg`) or a chain of blocks (`step -> e -> pid 2 1 0 -> y`).
use crate::sim::{Letter, Sample, System, When};
use crate::{blocks, parts};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

pub fn math(t: &str) -> Option<Expr> {
    let t = t.trim().replace('−', "-").replace(['′', '’'], "'");
    if t.is_empty() || t.contains('=') { return None }
    // Unknown words come back as letters, and a letter without a value is refused later on
    quod_expr::parse_words(&t).ok()
}
pub fn is_name(t: &str) -> bool {
    t.len() < 24 && t.starts_with(|c: char| c.is_ascii_alphabetic()) && t.chars().all(|c| c.is_ascii_alphanumeric()) && !matches!(t, "E" | "I" | "Pi" | "t" | "D" | "N")
}
#[derive(Default)]
pub struct Told {
    rates: Vec<(String, usize, Expr)>,
    fixed: Vec<(String, Expr)>,
    starts: Vec<(String, usize, Expr)>,
    whens: Vec<(String, Expr, Expr, Vec<(String, Expr)>)>,
    samples: Vec<(Expr, Vec<(String, Expr)>)>,
    pub parts: Vec<parts::Part>,
    pub chains: Vec<Vec<String>>,
    pub until: Option<Expr>,
}
pub enum Wrong {
    Line(String),
}
fn sets(t: &str) -> Option<Vec<(String, Expr)>> {
    t.split(" and ").flat_map(|p| p.split(',')).map(|p| { let (a, b) = p.split_once('=')?; let a = a.trim().trim_start_matches("set "); (is_name(a)).then_some(())?; Some((a.to_string(), math(b)?)) }).collect()
}
fn equation(l: &str, out: &mut Told) -> Option<()> {
    let low = l.to_lowercase();
    if let Some(r) = low.strip_prefix("when ").or_else(|| low.strip_prefix("if ")) {
        let r = &l[l.len() - r.len()..];
        let (c, s) = r.split_once(':').or_else(|| r.split_once(" then ")).or_else(|| r.split_once(','))?;
        let c = c.replace("<=", "<").replace(">=", ">").replace('≤', "<").replace('≥', ">").replace(" falls below ", "<").replace(" rises above ", ">").replace(" is below ", "<").replace(" is above ", ">");
        let (a, b, up) = c.split_once('<').map(|(a, b)| (a, b, false)).or_else(|| c.split_once('>').map(|(a, b)| (a, b, true)))?;
        let (a, b) = (math(a)?, math(b)?);
        out.whens.push(if up { (c.clone(), b, a, sets(s)?) } else { (c.clone(), a, b, sets(s)?) });
        return Some(());
    }
    if let Some(r) = low.strip_prefix("every ") {
        let r = &l[l.len() - r.len()..];
        let (dt, s) = r.split_once(':').or_else(|| r.split_once(','))?;
        out.samples.push((math(dt.trim().trim_end_matches(" s").trim_end_matches(" seconds"))?, sets(s)?));
        return Some(());
    }
    if let Some(r) = low.strip_prefix("until ").or_else(|| low.strip_prefix("for ")) {
        let r = r.trim_start_matches("t = ").trim_end_matches(" seconds").trim_end_matches(" s");
        out.until = Some(math(r)?);
        return Some(());
    }
    let (a, b) = l.split_once('=')?;
    let (a, b) = (a.trim().replace(['′', '’'], "'").replace("dot", "'"), math(b.trim_start_matches('='))?);
    // dx/dt is x'
    let a = a.strip_prefix('d').and_then(|r| r.strip_suffix("/dt")).filter(|n| is_name(n)).map_or(a.clone(), |n| format!("{n}'"));
    let (head, start) = match a.strip_suffix("(0)") { Some(h) => (h, true), None => (a.trim_end_matches("(t)"), false) };
    let name = head.trim_end_matches('\'');
    let order = head.len() - name.len();
    if !is_name(name) || order > 6 { return None }
    if start { out.starts.push((name.into(), order, b)) } else if order > 0 { out.rates.push((name.into(), order, b)) } else { out.fixed.push((name.into(), b)) }
    Some(())
}
pub fn told(t: &str) -> Result<Told, Wrong> {
    let mut out = Told::default();
    let flat = t.replace(['→', '⟶'], "->");
    let mut lines: Vec<String> = vec![];
    for l in flat.split(['\n', ';']) {
        // A comma separates two equations, but not the two things that an event sets
        let low = l.trim().to_lowercase();
        if low.starts_with("when ") || low.starts_with("every ") || low.starts_with("if ") || l.contains("->") { lines.push(l.trim().into()); continue }
        let mut deep = 0;
        let mut one = String::new();
        for c in l.chars() { match c { '(' | '[' | '{' => deep += 1, ')' | ']' | '}' => deep -= 1, _ => {} } if c == ',' && deep == 0 { lines.push(std::mem::take(&mut one).trim().into()) } else { one.push(c) } }
        lines.push(one.trim().into());
    }
    for l in lines.iter().map(|l| l.split(" # ").next().unwrap_or("").trim().trim_start_matches("and ").trim_start_matches("a ").trim_start_matches("with ")).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if l.contains("->") {
            let c: Vec<String> = l.split("->").map(|b| b.trim().to_string()).collect();
            if c.len() < 2 || c.iter().any(String::is_empty) { return Err(Wrong::Line(l.into())) }
            out.chains.push(c);
        } else if let Some(p) = parts::part(l) {
            out.parts.push(p);
        } else if equation(l, &mut out).is_none() {
            return Err(Wrong::Line(l.into()));
        }
    }
    Ok(out)
}
/// `k (20 - T)` is a product if k is a letter of the system, and `x(t)` is x.
fn products(e: &Expr, names: &[String]) -> Expr {
    if e.is_atom() { return e.clone() }
    let a: Vec<Expr> = e.args().iter().map(|a| products(a, names)).collect();
    match e.head_name() { Some(h) if a.len() == 1 && a[0].is_sym("t") && names.iter().any(|n| n == h) => Expr::sym(h), Some(h) if a.len() == 1 && names.iter().any(|n| n == h) => Expr::call("Times", vec![Expr::sym(h), a[0].clone()]), _ => e.with_args(a) }
}
impl Told {
    fn tidy(&mut self) {
        let names: Vec<String> = self.rates.iter().map(|x| x.0.clone()).chain(self.fixed.iter().map(|x| x.0.clone())).collect();
        let fix = |e: &mut Expr| *e = products(e, &names);
        self.rates.iter_mut().for_each(|x| fix(&mut x.2));
        self.fixed.iter_mut().for_each(|x| fix(&mut x.1));
        self.starts.iter_mut().for_each(|x| fix(&mut x.2));
        self.whens.iter_mut().for_each(|w| { fix(&mut w.1); fix(&mut w.2); w.3.iter_mut().for_each(|x| fix(&mut x.1)) });
        self.samples.iter_mut().for_each(|w| w.1.iter_mut().for_each(|x| fix(&mut x.1)));
    }
}
/// A text that was meant as a system, right or wrong: the answer then says which line is at fault. Other texts, such as the
/// name of a gem or a game of chess, belong to other areas.
pub fn may_be(t: &str) -> bool {
    t.contains(['=', ';']) || t.contains("->") || t.contains('→') || told(t).is_ok_and(|s| !s.parts.is_empty())
}
/// Equations alone, which only a word such as simulate makes a system of this area.
pub fn is_equations(t: &str) -> bool {
    (5..2000).contains(&t.len()) && !is_system(t) && told(t).is_ok_and(|s| !s.rates.is_empty())
}
/// Whether a text is a system, for the reader of questions: every line has to be understood, and something has to change.
pub fn is_system(t: &str) -> bool {
    if t.len() > 4000 || t.len() < 5 { return false }
    let Ok(s) = told(t) else { return false };
    // y' = 2y alone is a question for differential equations
    let own = !s.whens.is_empty() || !s.samples.is_empty() || s.rates.len() > 0 && !s.fixed.is_empty();
    own && (!s.rates.is_empty() || !s.parts.is_empty()) || s.parts.len() > 1 && s.parts.iter().any(parts::Part::stores) || !s.chains.is_empty() && s.chains.iter().flatten().any(|b| blocks::is_block(b)) && s.chains.iter().flatten().all(|b| blocks::is_block(b) || is_name(b.trim_start_matches(['-', '+']).trim()))
}
fn put(e: &Expr, by: &[(String, Expr)]) -> Expr {
    by.iter().find(|x| e.is_sym(&x.0)).map_or_else(|| if e.is_atom() { e.clone() } else { e.with_args(e.args().iter().map(|a| put(a, by)).collect()) }, |x| x.1.clone())
}
pub fn system(cx: &mut Cx, t: &str) -> R<System> {
    let mut told = match told(t) { Ok(t) => t, Err(Wrong::Line(l)) => return cx.refuse(No::Input, say!("This line is not understood: {l}. A line is an equation such as x' = v, a part such as mass m 2 kg, or blocks such as step -> e -> 1/(s+1) -> y", l)) };
    told.tidy();
    let mut s = System::default();
    if let Some(e) = &told.until { s.until = Some(crate::sim::number(cx, e)?) }
    parts::add(cx, &told.parts, &mut s)?;
    blocks::add(cx, &told.chains, &mut s)?;
    // Letters with a value are put into one another first
    let mut known: Vec<(String, Expr)> = vec![];
    let mut open = told.fixed.clone();
    for (k, x) in open.iter().enumerate() { if open[..k].iter().any(|y| y.0 == x.0) || told.rates.iter().any(|r| r.0 == x.0) { return cx.refuse(No::Input, say!("{n} is given twice: too many equations", n = x.0.as_str())) } }
    while !open.is_empty() {
        let free = open.iter().position(|x| x.1.variables().iter().all(|v| !open.iter().any(|o| v.is_sym(&o.0))));
        let Some(k) = free else { return cx.refuse(No::Unsupported, say!("These letters depend on each other in a ring: {names}. Solve them for one another first", names = open.iter().map(|o| o.0.as_str()).collect::<Vec<_>>().join(", "))) };
        let (n, e) = open.remove(k);
        let e = put(&e, &known);
        // What moves is shown as well
        if !e.variables().is_empty() { s.shown.push((n.clone(), String::new(), e.clone())) }
        known.push((n, e));
    }
    let mut names: Vec<String> = vec![];
    for (n, order, e) in &told.rates {
        if names.contains(n) || s.states.iter().any(|l| l.name == *n) { return cx.refuse(No::Input, say!("There are two equations for how {n} changes: too many equations", n = n.as_str())) }
        names.push(n.clone());
        // x'' = ... needs a letter for x'
        let speed = |k: usize| if k == 0 { n.clone() } else { format!("{n}{}", ["", "Speed", "Rate2", "Rate3", "Rate4", "Rate5"][k]) };
        let e = lower(e, n, &speed);
        for k in 0..*order {
            let start = match told.starts.iter().find(|x| x.0 == *n && x.1 == k) { Some(x) => put(&x.2, &known), None => { cx.note(say!("No start is given for {n}, so it begins at 0", n = format!("{n}{}", "'".repeat(k)))); Expr::from(0) } };
            s.states.push(Letter { name: speed(k), unit: String::new(), start, rate: if k + 1 == *order { put(&e, &known) } else { Expr::sym(&speed(k + 1)) } });
        }
    }
    for (n, ..) in &told.starts { if !names.contains(n) { return cx.refuse(No::Input, say!("{n} has a start, but nothing says how it changes: too few equations. Add {n}' = ...", n = n.as_str())) } }
    let all = |cx: &Cx, v: &[(String, Expr)]| -> R<Vec<(String, Expr)>> { for (k, x) in v.iter().enumerate() { if v[..k].iter().any(|y| y.0 == x.0) { return cx.refuse(No::Input, say!("One event sets {n} to two values", n = x.0.as_str())) } if known.iter().any(|k| k.0 == x.0) { return cx.refuse(No::Input, say!("{n} has a fixed value, so an event cannot change it. Write {n}' = 0 and {n}(0) = ... instead", n = x.0.as_str())) } } Ok(v.iter().map(|x| (x.0.clone(), put(&x.1, &known))).collect()) };
    for (_, a, b, v) in &told.whens { let set = all(cx, v)?; s.whens.push(When { less: put(a, &known), more: put(b, &known), set }) }
    for (dt, v) in &told.samples { let set = all(cx, v)?; s.samples.push(Sample { every: put(dt, &known), set }) }
    Ok(s)
}
/// x' on the right side is the letter for the speed.
fn lower(e: &Expr, n: &str, speed: &dyn Fn(usize) -> String) -> Expr {
    if let quod_expr::Node::Fn(h, a) = e.node() {
        if h.head_name() == Some("Derivative") && a.first().is_some_and(|x| x.is_sym(n)) { if let Some(k) = h.args().first().and_then(Expr::as_i64) { return Expr::sym(&speed(k as usize)) } }
    }
    if e.is_atom() { e.clone() } else { e.with_args(e.args().iter().map(|a| lower(a, n, speed)).collect()) }
}
// ---------- the shared form ----------
fn rule(a: Expr, b: Expr) -> Expr {
    Expr::call("Rule", vec![a, b])
}
pub fn model(s: &System) -> Expr {
    let all = || Expr::list(vec![Expr::call("Times", vec![Expr::from(-1), Expr::sym("Infinity")]), Expr::sym("Infinity")]);
    let unit = |u: &str| if u.is_empty() || quod_area::unit::unit(u).is_none() { vec![] } else { vec![rule(Expr::str("unit"), Expr::str(u))] };
    let mut letters: Vec<Expr> = s.states.iter().map(|l| { let mut a = unit(&l.unit); a.push(rule(Expr::str("start"), l.start.clone())); Expr::list(vec![Expr::str(&l.name), all(), Expr::list(a)]) }).collect();
    letters.extend(s.shown.iter().map(|x| Expr::list(vec![Expr::str(&x.0), all(), Expr::list(unit(&x.1))])));
    let sets = |v: &[(String, Expr)]| Expr::list(v.iter().map(|x| rule(Expr::sym(&x.0), x.1.clone())).collect());
    let mut r: Vec<Expr> = s.states.iter().map(|l| Expr::call("Equal", vec![Expr::apply(Expr::call("Derivative", vec![Expr::from(1)]), vec![Expr::sym(&l.name)]), l.rate.clone()])).collect();
    r.extend(s.shown.iter().map(|x| Expr::call("Equal", vec![Expr::sym(&x.0), x.2.clone()])));
    r.extend(s.whens.iter().map(|w| Expr::call("WhenEvent", vec![Expr::call("Less", vec![w.less.clone(), w.more.clone()]), sets(&w.set)])));
    r.extend(s.samples.iter().map(|w| Expr::call("Sampled", vec![w.every.clone(), sets(&w.set)])));
    Expr::call("Model", vec![Expr::list(letters), Expr::list(r), Expr::list(s.until.map(|u| rule(Expr::str("time"), Expr::real(u))).into_iter().collect())])
}
pub fn of_model(cx: &Cx, e: &Expr) -> R<System> {
    let bad = |cx: &Cx, r: &Expr| cx.refuse(No::Unsupported, say!("A model in time has relations x' = ..., x = ..., WhenEvent and Sampled; this is something else: {r}", r));
    let [letters, relations, about] = e.args() else { return bad(cx, e) };
    let said = |l: &Expr, k: &str| l.args().iter().find_map(|r| r.args_of("Rule").filter(|r| r[0].as_str() == Some(k)).map(|r| r[1].clone()));
    let unit = |n: &str| letters.args().iter().find(|l| l.args()[0].as_str() == Some(n)).and_then(|l| said(&l.args()[2], "unit")).and_then(|u| u.as_str().map(String::from)).unwrap_or_default();
    let start = |n: &str| letters.args().iter().find(|l| l.args()[0].as_str() == Some(n)).and_then(|l| said(&l.args()[2], "start"));
    let sets = |v: &Expr| -> Option<Vec<(String, Expr)>> { v.args().iter().map(|r| r.args_of("Rule").and_then(|r| Some((r[0].as_sym()?.name().to_string(), r[1].clone())))).collect() };
    let mut s = System { until: said(about, "time").as_ref().and_then(quod_area::draw::num), ..System::default() };
    for r in relations.args() {
        match (r.head_name(), r.args()) {
            (Some("Equal"), [l, v]) => match l.node() {
                quod_expr::Node::Fn(h, a) if h.args_of("Derivative").is_some_and(|k| k.len() == 1 && k[0].as_i64() == Some(1)) && a.len() == 1 && a[0].as_sym().is_some() => {
                    let n = a[0].to_string();
                    let Some(start) = start(&n) else { return cx.refuse(No::Input, say!("{n} has no start", n)) };
                    s.states.push(Letter { unit: unit(&n), name: n, start, rate: v.clone() });
                }
                _ => match l.as_sym() { Some(x) => s.shown.push((x.name().to_string(), unit(x.name()), v.clone())), None => return bad(cx, r) },
            },
            (Some("WhenEvent"), [c, v]) => match (c.head_name(), c.args(), sets(v)) { (Some("Less"), [a, b], Some(set)) => s.whens.push(When { less: a.clone(), more: b.clone(), set }), (Some("Greater"), [a, b], Some(set)) => s.whens.push(When { less: b.clone(), more: a.clone(), set }), _ => return bad(cx, r) },
            (Some("Sampled"), [dt, v]) => match sets(v) { Some(set) => s.samples.push(Sample { every: dt.clone(), set }), None => return bad(cx, r) },
            _ => return bad(cx, r),
        }
    }
    // Letters that are only names for something are put in where they are used
    let names: Vec<(String, Expr)> = s.shown.iter().map(|x| (x.0.clone(), x.2.clone())).collect();
    for _ in 0..names.len() { s.states.iter_mut().for_each(|l| l.rate = put(&l.rate, &names)); s.shown.iter_mut().for_each(|x| x.2 = put(&x.2, &names)); s.whens.iter_mut().for_each(|w| { w.less = put(&w.less, &names); w.more = put(&w.more, &names); w.set.iter_mut().for_each(|x| x.1 = put(&x.1, &names)) }); s.samples.iter_mut().for_each(|w| w.set.iter_mut().for_each(|x| x.1 = put(&x.1, &names))) }
    Ok(s)
}
/// A text or a model.
pub fn open(cx: &mut Cx, e: &Expr) -> R<System> {
    match e.as_str() { Some(t) => { let t = t.to_string(); system(cx, &t) } None if e.args_of("Model").is_some() => of_model(cx, e), None => cx.refuse(No::Input, "A system is a text such as mass m 2 kg; spring m wall 50 N/m, or a Model") }
}
