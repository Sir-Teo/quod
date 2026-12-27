//! Waiting in line. People come at random at a steady rate, being served takes a random time, and whoever came first goes
//! first. Then A. Erlang's formulas (1917) hold in the long run, and here they are worked out in fractions.
use crate::{draw::*, read::*};
use quod_area::forms::figure;
use quod_area::tables::{Column, Table};
use quod_area::{fold, say, unit, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Fractions get longer with every desk.
const EXACT: i64 = 60;
const TIMES: [(&str, i64, &[&str]); 5] = [("s", 1, &["second", "seconds", "sec", "s"]), ("min", 60, &["minute", "minutes", "min", "mins"]), ("h", 3600, &["hour", "hours", "h", "hr"]), ("d", 86400, &["day", "days"]), ("wk", 604800, &["week", "weeks"])];

/// 10 an hour, 10 customers per hour, one every 5 minutes, takes 5 minutes, 5 minutes each: how many in a time.
pub fn rate(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.replace('/', " per ");
    let gone = ["customers", "customer", "calls", "call", "people", "persons", "person", "patients", "patient", "cars", "jobs", "job", "requests", "request", "arrivals", "arrive", "arrives", "clients", "client", "guests", "visitors", "trucks", "ships", "orders", "tickets", "passengers", "students", "about", "at", "on", "average", "a", "an", "each", "takes", "take", "it", "every", "one", "per", "comes", "come", "come", "in", "of", "can", "be", "served", "serves", "to", "serve", "lasts", "the", "for", "is", "are", "enter", "enters", "service", "server", "agent", "agents", "handles", "handled", "machine", "clerk"];
    let w: Vec<&str> = t.split_whitespace().collect();
    // "every 5 minutes", "takes 5 minutes", "5 minutes" is a time for one; "10 an hour" and "10 per hour" are many in a time
    let left: Vec<&str> = w.iter().copied().filter(|w| !gone.contains(w)).collect();
    let time = |u: &str| TIMES.iter().find(|x| x.2.contains(&u));
    let count = |n: &str| Some(match n { "two" => Rat::from(2), "three" => Rat::from(3), "four" => Rat::from(4), "five" => Rat::from(5), "ten" => Rat::from(10), "half" => Rat::frac(1, 2), _ => unit::exact(n)?.as_rat()? }).filter(|n| !n.is_neg() && !n.is_zero());
    let every = w.contains(&"every");
    let of = |n: Rat, u: &str| Expr::call("Quantity", vec![Expr::rat(n), s(format!("1/{u}"))]);
    match left[..] {
        [n] => count(n).filter(|_| w.len() == 1).map(Expr::rat).or_else(|| {
            // 5min; an hour each; one an hour
            let k = n.find(|c: char| c.is_alphabetic())?;
            let u = time(&n[k..])?;
            if k == 0 { return Some(of(Rat::one(), u.0)) }
            Some(of(count(&n[..k])?.recip(), u.0))
        }),
        [n, u] => {
            let (n, u) = (count(n)?, time(u)?);
            // The word right before the time tells: 10 an hour, 10 calls per hour
            let before = w[..w.len()].iter().position(|x| time(x).is_some()).and_then(|k| k.checked_sub(1)).map(|k| w[k])?;
            Some(of(if !every && ["a", "an", "per"].contains(&before) { n } else { n.recip() }, u.0))
        }
        // 3 every 10 minutes
        [m, n, u] if every || t.contains(" in ") || t.contains(" per ") => { let (m, n, u) = (count(m)?, count(n)?, time(u)?); Some(of(&m * &n.recip(), u.0)) }
        _ => None,
    }
}
pub fn is_rate(e: &Expr) -> bool {
    let v = match e.args_of("Quantity") { Some([v, u]) if u.as_str().is_some_and(|u| TIMES.iter().any(|x| u == x.0 || u.strip_prefix("1/") == Some(x.0))) => v, None => e, _ => return false };
    num(v).is_some_and(|x| x > 0.0 && x < 1e12)
}
pub fn said_rate(e: &Expr) -> String {
    let Some([v, u]) = e.args_of("Quantity") else { return e.to_string() };
    let u = u.as_str().unwrap_or("");
    match u.strip_prefix("1/").and_then(|u| TIMES.iter().find(|x| x.0 == u)) { Some(x) => format!("{v} per {}", x.2[0]), None => format!("{v} {u}") }
}
/// So many in a second, or in the time that nobody named.
fn per(e: &Expr) -> Option<(Rat, bool)> {
    let Some([v, u]) = e.args_of("Quantity") else { return exact(e).map(|x| (x, false)) };
    let (v, u) = (exact(v)?, u.as_str()?);
    Some(match u.strip_prefix("1/") { Some(u) => (&v * &Rat::frac(1, TIMES.iter().find(|x| x.0 == u)?.1), true), None => ((&v * &Rat::from(TIMES.iter().find(|x| x.0 == u)?.1)).recip(), true) })
}
pub fn time(t: &str) -> Option<Expr> {
    unit::exact(t.trim()).filter(|e| num(e).is_some()).or_else(|| unit::read(t).filter(is_time))
}
pub fn is_time(e: &Expr) -> bool {
    e.args_of("Quantity").is_some() && unit::of(e).is_some_and(|u| unit::unit("s").is_some_and(|x| x.dim == u.dim))
}
fn seconds(e: &Expr) -> Option<Rat> {
    Some(&exact(e.args_of("Quantity")?.first()?)? * &unit::of(e).filter(|_| is_time(e))?.factor)
}
struct Queue {
    /// Who comes and who one desk can serve, in the same time.
    come: Rat,
    serve: Rat,
    desks: i64,
    /// Seconds in the unit of the answers, or none for plain numbers.
    unit: Option<(&'static str, i64)>,
}
fn chance(p: &Rat, exact: bool) -> Expr {
    if exact { Expr::rat(p.clone()) } else { Expr::real(p.to_f64()) }
}
impl Queue {
    /// How much work comes in, in desks.
    fn load(&self) -> Rat {
        &self.come * &self.serve.recip()
    }
    fn busy(&self) -> Rat {
        &self.load() * &Rat::frac(1, self.desks)
    }
    fn time(&self, t: &Rat) -> Expr {
        match self.unit { Some((u, k)) => Expr::call("Quantity", vec![chance(&(t * &Rat::frac(1, k)), self.desks <= EXACT), s(u)]), None => chance(t, self.desks <= EXACT) }
    }
    fn text(&self, t: &Rat) -> String {
        match self.unit { Some((u, k)) => {
            let t = t.to_f64() / k as f64;
            let name = TIMES.iter().find(|x| x.0 == u).map_or("", |x| x.2[1]);
            if u == "min" && t < 1.0 { format!("{} seconds", figure(t * 60.0)) } else if u == "min" && t >= 120.0 { format!("{} hours", figure(t / 60.0)) } else { format!("{} {name}", figure(t)) }
        } None => format!("{} of your unit of time", figure(t.to_f64())) }
    }
    /// The chance to wait at all.
    fn wait(&self) -> Rat {
        let b = lost(&self.load(), self.desks);
        &b * &(&Rat::one() - &(&self.busy() * &(&Rat::one() - &b))).recip()
    }
    /// The mean time in line.
    fn line(&self) -> Rat {
        &self.wait() * &(&(&self.serve * &Rat::from(self.desks)) - &self.come).recip()
    }
}
/// Erlang's first formula: the share of calls that find all `c` lines taken.
fn lost(load: &Rat, c: i64) -> Rat {
    let mut b = Rat::one();
    let rough = c > EXACT;
    for k in 1..=c {
        let x = load * &b;
        b = &x * &(&Rat::from(k) + &x).recip();
        if rough { b = Rat::from_f64(b.to_f64()).unwrap_or(b) }
    }
    b
}
fn desks(cx: &mut Cx, e: &Expr) -> R<i64> {
    match e.as_i64() { Some(k) if (1..=2000).contains(&k) => { cx.spend(300 * k as u64)?; Ok(k) } _ => cx.refuse(No::Input, "The number of desks is a whole number from 1 to 2,000") }
}
fn rates(cx: &mut Cx, a: &Expr, b: &Expr) -> R<(Rat, Rat, Option<(&'static str, i64)>)> {
    let (Some((come, x)), Some((serve, y))) = (per(a), per(b)) else { return cx.refuse(No::Input, "A rate is a number in a time, such as 10 an hour, or a time for one, such as every 6 minutes") };
    if x != y { return cx.refuse(No::Input, "One of these two has a time and the other has none. Say both as in: 10 an hour, and 4 minutes each") }
    if [a, b].iter().any(|e| e.any(&mut |t| t.as_real().is_some())) { cx.rests_on(Basis::Machine) }
    if come.num().bits() > 200 || come.den().bits() > 200 || serve.num().bits() > 200 || serve.den().bits() > 200 { return cx.refuse(No::Unsupported, "These numbers have too many digits") }
    // Days between two arrivals are not told in minutes
    let short = serve.to_f64().max(come.to_f64()) >= 1.0 / 7200.0;
    let u = if !x { None } else if short { Some(("min", 60)) } else if come.to_f64() > 1.0 / 172_800.0 { Some(("h", 3600)) } else { Some(("d", 86400)) };
    Ok((come, serve, u))
}
fn open(cx: &mut Cx, a: &[Expr]) -> R<Queue> {
    let (come, serve, unit) = rates(cx, &a[0], &a[1])?;
    let q = Queue { come, serve, desks: desks(cx, &a[2])?, unit };
    if q.desks > EXACT { cx.rests_on(Basis::Machine) }
    if q.busy() >= Rat::one() {
        let need = q.load().to_f64().floor() + 1.0;
        return cx.refuse(No::Undefined, say!("More people come than can be served, or just as many: the desks would be busy {busy} of the time. The line grows without end, so there is no mean waiting time. It takes at least {need} desks", busy = percent(q.busy().to_f64()), need = need as i64));
    }
    Ok(q)
}
fn conditions(cx: &mut Cx) {
    cx.note("This holds in the long run, if people come independently of each other at a rate that stays the same, if the times of serving vary at random as in an exponential distribution, and if nobody gives up. At a rush hour the line is longer");
}
pub fn figures(cx: &mut Cx, a: &[Expr]) -> R {
    let q = open(cx, a)?;
    let (wait, line, serve) = (q.wait(), q.line(), q.serve.recip());
    let all = &line + &serve;
    conditions(cx);
    let says = format!("On average people wait {} in line, with {} at work {} of the time", q.text(&line), if q.desks == 1 { "the one desk".into() } else { format!("each of the {} desks", q.desks) }, percent(q.busy().to_f64()));
    let small = |r: Rat| chance(&r, q.desks <= EXACT);
    let share = |r: &Rat| s(percent(r.to_f64()));
    crate::trend::result("Findings", "QueueFigures", a, vec![
        rule("Says", s(says)), rule("busy", share(&q.busy())), rule("have to wait", share(&wait)), rule("mean time in line", q.time(&line)), rule("mean time in all", q.time(&all)),
        rule("people in line on average", small(&q.come * &line)), rule("people there on average", small(&q.come * &all)), rule("nobody there", share(&empty(&q))),
    ])
}
/// The share of the time without anybody.
fn empty(q: &Queue) -> Rat {
    // Nobody there is as likely as one desk taken, divided by the load, and so on down from all desks
    let (load, mut term, mut sum) = (q.load(), Rat::one(), Rat::one());
    for k in 1..q.desks {
        term = &(&term * &load) * &Rat::frac(1, k);
        sum = &sum + &term;
        if q.desks > EXACT { (term, sum) = (Rat::from_f64(term.to_f64()).unwrap_or(term), Rat::from_f64(sum.to_f64()).unwrap_or(sum)) }
    }
    let last = &(&(&term * &load) * &Rat::frac(1, q.desks)) * &(&Rat::one() - &q.busy()).recip();
    (&sum + &last).recip()
}
pub fn time_in_line(cx: &mut Cx, a: &[Expr]) -> R {
    let q = open(cx, a)?;
    conditions(cx);
    Ok(Out::Done(q.time(&q.line())))
}
pub fn wait_chance(cx: &mut Cx, a: &[Expr]) -> R {
    let q = open(cx, a)?;
    conditions(cx);
    let w = q.wait();
    let t = match a[3].args_of("Quantity") {
        Some(_) => match seconds(&a[3]) { Some(t) if q.unit.is_some() => t, _ => return cx.refuse(No::Input, "The rates have no unit of time, so the waiting time cannot have one") },
        None => match exact(&a[3]) { Some(t) if t.is_zero() || q.unit.is_none() => t, _ => return cx.refuse(No::Input, "Say the waiting time with its unit, such as 5 minutes") },
    };
    if t.is_neg() { return cx.refuse(No::Input, "A waiting time is not below 0") }
    if t.is_zero() { return Ok(Out::Done(chance(&w, q.desks <= EXACT))) }
    let free = &(&q.serve * &Rat::from(q.desks)) - &q.come;
    let e = cx.value(&Expr::call("Times", vec![Expr::rat(w), Expr::call("Exp", vec![Expr::rat(-&(&free * &t))])]))?;
    Ok(Out::Done(e))
}
/// The fewest desks that are not busy all the time. Counted in fractions: 100 an hour at 3 minutes each are exactly 5 desks of work,
/// and 5 desks are not enough for that.
fn fewest(cx: &mut Cx, come: &Rat, serve: &Rat) -> R<i64> {
    match (come * &serve.recip()).floor().to_i64() { Some(k) if k < 1000 => Ok(k + 1), _ => cx.refuse(No::Unsupported, "This would take more than 1,000 desks") }
}
/// What one desk more would do.
pub fn desks_table(cx: &mut Cx, a: &[Expr]) -> R {
    let (come, serve, unit) = rates(cx, &a[0], &a[1])?;
    let least = fewest(cx, &come, &serve)?;
    cx.spend(3000 * least as u64)?;
    let all: Vec<Queue> = (least..least + 6).map(|desks| Queue { come: come.clone(), serve: serve.clone(), desks, unit }).collect();
    // Where hardly anybody waits any more, one more desk says nothing
    let all: Vec<Queue> = { let k = all.iter().position(|q| q.wait().to_f64() < 0.002).map_or(all.len(), |k| k + 1); all.into_iter().take(k).collect() };
    let u = unit.map_or("", |u| u.0);
    let div = unit.map_or(1.0, |u| u.1 as f64);
    let list = |f: &dyn Fn(&Queue) -> f64| all.iter().map(f).collect::<Vec<_>>();
    cx.note(say!("At least {least} are needed, or the line grows without end. The time in line falls quickly with the first one more, and hardly after that", least));
    conditions(cx);
    cx.rests_on(Basis::Machine);
    let c = vec![Column::of(cx, "desks", &Expr::ints(all.iter().map(|q| q.desks).collect()))?, Column::floats("busy", "%", list(&|q| 100.0 * q.busy().to_f64())), Column::floats("have to wait", "%", list(&|q| 100.0 * q.wait().to_f64())), Column::floats("mean time in line", u, list(&|q| q.line().to_f64() / div)), Column::floats("people in line", "", list(&|q| (&q.come * &q.line()).to_f64()))];
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
/// What an ordinary question about staff wants to hear.
pub fn staff(cx: &mut Cx, a: &[Expr]) -> R {
    let (come, serve, unit) = rates(cx, &a[0], &a[1])?;
    let least = fewest(cx, &come, &serve)?;
    cx.spend(3000 * least as u64)?;
    conditions(cx);
    if least >= EXACT { cx.rests_on(Basis::Machine) }
    let at = |desks: i64| Queue { come: come.clone(), serve: serve.clone(), desks, unit };
    let (one, two) = (at(least), at(least + 1));
    let says = format!("At least {least}, or the line grows without end. With {least} people wait {} on average, with {} it is {}", one.text(&one.line()), least + 1, two.text(&two.line()));
    crate::trend::result("Findings", "QueueStaff", a, vec![
        rule("Says", s(says)), rule("fewest desks", Expr::from(least)), rule("busy", s(percent(one.busy().to_f64()))), rule("mean time in line", one.time(&one.line())), rule("time in line with one more", two.time(&two.line())),
    ])
}
/// The fewest desks with a mean time in line of at most this.
pub fn desks_for(cx: &mut Cx, a: &[Expr]) -> R {
    let (come, serve, unit) = rates(cx, &a[0], &a[1])?;
    let t = if unit.is_some() { seconds(&a[2]) } else { exact(&a[2]) };
    let Some(t) = t.filter(|t| !t.is_neg() && !t.is_zero()) else { return cx.refuse(No::Input, "Say how long people may wait on average, such as 2 minutes. Without any waiting it would take desks without end") };
    let mut desks = (come.to_f64() / serve.to_f64()).floor().max(1.0) as i64;
    loop {
        if desks > 1000 { return cx.refuse(No::Unsupported, "This would take more than 1,000 desks") }
        cx.spend(600 * desks as u64)?;
        let q = Queue { come: come.clone(), serve: serve.clone(), desks, unit };
        if q.busy() < Rat::one() && q.line() <= t {
            conditions(cx);
            if desks > EXACT { cx.rests_on(Basis::Machine) }
            cx.note(say!("With {desks} the mean time in line is {line}. Some people wait longer than the mean", desks, line = q.text(&q.line())));
            return Ok(Out::Done(Expr::from(desks)));
        }
        desks += 1;
    }
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let q = open(cx, a)?;
    let at = |b: f64| { let x = Queue { come: Rat::from_f64(b * q.serve.to_f64() * q.desks as f64).unwrap_or(Rat::one()), serve: q.serve.clone(), desks: q.desks, unit: q.unit }; x.line().to_f64() / q.unit.map_or(1.0, |u| u.1 as f64) };
    cx.spend(100_000 * q.desks as u64)?;
    let now = [100.0 * q.busy().to_f64(), at(q.busy().to_f64())];
    let end = (0.5 * (1.0 + q.busy().to_f64())).clamp(0.9, 0.98);
    let line: Vec<[f64; 2]> = (1..=90).map(|k| k as f64 / 90.0 * end).map(|b| [100.0 * b, at(b)]).collect();
    let f = Frame::new([0.0, 100.0], line.iter().map(|q| q[1]).chain([0.0]), &|t| format!("{t}%")).line(&line, "series1", 2.5).dots(&[now], "ink").name(0, &match q.unit { Some((u, _)) => format!("mean time in line, in {u}"), None => "mean time in line".into() }, "series1");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(f.p.say(say!("The mean time in line against how busy the desks are, from 0% to 100%. The dot is your case, {busy} busy. Near 100% the line grows without end", busy = percent(q.busy().to_f64()))).done()))
}
/// F. Pollaczek (1930) and A. Khinchine (1932): one desk, and times of serving with any spread.
pub fn general(cx: &mut Cx, a: &[Expr]) -> R {
    let (come, serve, unit) = rates(cx, &a[0], &a[1])?;
    let m = serve.recip();
    let spread = if num(&a[2]) == Some(0.0) { Some(Rat::zero()) } else if unit.is_some() { seconds(&a[2]) } else { exact(&a[2]) };
    let Some(sd) = spread.filter(|x| !x.is_neg()) else { return cx.refuse(No::Input, "The spread is the standard deviation of the times of serving, in the same kind of unit. 0 means that all take equally long") };
    let busy = &come * &m;
    if busy >= Rat::one() { return cx.refuse(No::Undefined, "More people come than can be served, or just as many. The line grows without end, so there is no mean waiting time") }
    cx.note("This holds in the long run for one desk, if people come independently of each other at a rate that stays the same. The times of serving can have any distribution with this mean and spread");
    let q = Queue { come, serve, desks: 1, unit };
    let second = &(&m * &m) + &(&sd * &sd);
    Ok(Out::Done(q.time(&(&(&q.come * &second) * &(&Rat::from(2) * &(&Rat::one() - &busy)).recip()))))
}
/// Whoever finds no room goes away.
pub fn limited(cx: &mut Cx, a: &[Expr]) -> R {
    let (come, serve, unit) = rates(cx, &a[0], &a[1])?;
    let c = desks(cx, &a[2])?;
    let Some(room) = a[3].as_i64().filter(|k| (c..=500).contains(k)) else { return cx.refuse(No::Input, say!("The room counts everybody, also those being served. It is a whole number from {c} to 500", c)) };
    let load = &come * &serve.recip();
    let (mut term, mut p) = (Rat::one(), vec![Rat::one()]);
    cx.spend(room as u64 * 2000)?;
    for k in 1..=room {
        term = &(&term * &load) * &Rat::frac(1, k.min(c));
        if room > EXACT { term = Rat::from_f64(term.to_f64()).unwrap_or(term) }
        p.push(term.clone());
    }
    let f: Vec<f64> = p.iter().map(Rat::to_f64).collect();
    let sum = p.iter().fold(Rat::zero(), |a, b| &a + b);
    let away = &p[room as usize] * &sum.recip();
    let total: f64 = f.iter().sum();
    if !total.is_finite() { return cx.refuse(No::Unsupported, "These numbers are too large for this calculation") }
    let line: f64 = f.iter().enumerate().map(|(k, p)| (k as f64 - c as f64).max(0.0) * p).sum::<f64>() / total;
    let inside: f64 = f.iter().enumerate().map(|(k, p)| k as f64 * p).sum::<f64>() / total;
    let come_in = come.to_f64() * (1.0 - away.to_f64());
    let q = Queue { come, serve, desks: c, unit };
    let wait = line / come_in / q.unit.map_or(1.0, |u| u.1 as f64);
    cx.rests_on(Basis::Machine);
    cx.note("This holds in the long run, if people come independently of each other at a rate that stays the same, and if the times of serving vary at random as in an exponential distribution");
    crate::trend::result("Findings", "QueueWithRoom", a, vec![
        rule("Says", s(format!("{} of those who come find no room and go away again", percent(away.to_f64())))), rule("turned away", chance(&away, room <= EXACT)), rule("mean time in line", match q.unit { Some((u, _)) => Expr::call("Quantity", vec![Expr::real(wait), s(u)]), None => Expr::real(wait) }), rule("people in line on average", Expr::real(line)), rule("people there on average", Expr::real(inside)),
    ])
}
fn traffic(cx: &mut Cx, e: &Expr) -> R<Rat> {
    if e.as_real().is_some() { cx.rests_on(Basis::Machine) }
    match exact(e) { Some(x) if !x.is_neg() && x.to_f64() < 2000.0 && x.den().bits() < 100 => Ok(x), _ => cx.refuse(No::Input, "The traffic is a number from 0 to 2,000: how many lines are taken on average, if there are enough") }
}
pub fn erlang_b(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, c) = (traffic(cx, &a[0])?, desks(cx, &a[1])?);
    if c > EXACT { cx.rests_on(Basis::Machine) }
    cx.note("The share of calls that find every line taken and are lost, if nobody tries again");
    Ok(Out::Done(chance(&lost(&x, c), c <= EXACT)))
}
pub fn erlang_c(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, c) = (traffic(cx, &a[0])?, desks(cx, &a[1])?);
    if x >= Rat::from(c) { return cx.refuse(No::Undefined, say!("This much traffic needs more than {c} desks. The line would grow without end", c)) }
    if c > EXACT { cx.rests_on(Basis::Machine) }
    cx.note("The share of calls that have to wait, if everybody waits until it is their turn");
    let q = Queue { come: x, serve: Rat::one(), desks: c, unit: None };
    Ok(Out::Done(chance(&q.wait(), c <= EXACT)))
}
pub fn erlang_lines(cx: &mut Cx, a: &[Expr]) -> R {
    let x = traffic(cx, &a[0])?;
    let Some(most) = num(&a[1]).filter(|p| *p > 0.0 && *p < 1.0) else { return cx.refuse(No::Input, "The share of lost calls is between 0 and 1, such as 1%") };
    let (load, mut b) = (x.to_f64(), 1.0);
    cx.spend(100_000)?;
    for k in 1..=5000 {
        b = load * b / (k as f64 + load * b);
        if b <= most { cx.note(say!("With {k} lines {share} of the calls are lost", k, share = percent(b))); cx.rests_on(Basis::Machine); return Ok(Out::Done(Expr::from(k))) }
    }
    cx.refuse(No::Unsupported, "This would take more than 5,000 lines")
}
/// J. Little (1961): as many are there as come in the time that one stays.
pub fn little(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((come, x)), Some(t)) = (per(&a[0]), seconds(&a[1]).or_else(|| exact(&a[1]))) else { return cx.refuse(No::Input, "This takes how many come in a time, and how long each stays: 10 an hour, and 30 minutes") };
    if x != is_time(&a[1]) { return cx.refuse(No::Input, "One of these two has a unit of time and the other has none") }
    if t.is_neg() { return cx.refuse(No::Input, "A time is not below 0") }
    if a.iter().any(|e| e.any(&mut |t| t.as_real().is_some())) { cx.rests_on(Basis::Machine) }
    cx.note("This holds in the long run for anything where as many go as come, whatever the chances are");
    Ok(Out::Done(Expr::rat(&come * &t)))
}
