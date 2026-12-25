//! When: meetings, talks, rooms, the order of jobs, projects and tournaments.
use crate::certify::pierced;
use crate::read::*;
use quod_area::{draw::Picture, unit::quantity};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn done(v: Vec<Expr>) -> R {
    Ok(Out::Done(list(v)))
}
fn text(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
fn window(a: &Rat, b: &Rat) -> String {
    format!("{} to {}", hour(a), hour(b))
}
/// The parts of the day between all beginnings and ends, with who is there.
fn parts(v: &Free) -> Vec<((Rat, Rat), Vec<usize>)> {
    let mut t: Vec<&Rat> = v.iter().flat_map(|p| p.1.iter().flat_map(|s| [&s.0, &s.1])).collect();
    t.sort();
    t.dedup();
    let who = |a: &Rat, b: &Rat| (0..v.len()).filter(|k| v[*k].1.iter().any(|s| s.0 <= *a && *b <= s.1)).collect::<Vec<_>>();
    let mut out: Vec<((Rat, Rat), Vec<usize>)> = vec![];
    for w in t.windows(2) {
        let k = who(w[0], w[1]);
        match out.last_mut() { Some(l) if l.1 == k => l.0 .1 = w[1].clone(), _ => out.push(((w[0].clone(), w[1].clone()), k)) }
    }
    out
}
pub fn meet(cx: &mut Cx, a: &[Expr]) -> R {
    let v = spans(&a[0]).unwrap_or_default();
    cx.spend((20 * v.len() * v.len()) as u64)?;
    let p = parts(&v);
    let all: Vec<_> = p.iter().filter(|x| x.1.len() == v.len()).collect();
    cx.note("Times are taken as typed, in one time zone; an end that comes before the beginning, as in 9 to 5, is in the afternoon");
    if !all.is_empty() {
        let long = all.iter().map(|x| &x.0 .1 - &x.0 .0).max().unwrap_or_else(Rat::zero);
        return done(vec![rule("everybody can", text(all.iter().map(|x| window(&x.0 .0, &x.0 .1)).collect::<Vec<_>>().join(", "))), rule("longest", text(format!("{} h", hour(&long))))]);
    }
    let most = p.iter().map(|x| x.1.len()).max().unwrap_or(0);
    let mut out = vec![rule("everybody can", text("never"))];
    if most > 1 {
        out.extend(p.iter().filter(|x| x.1.len() == most).map(|x| rule(window(&x.0 .0, &x.0 .1), text(format!("all but {}", (0..v.len()).filter(|k| !x.1.contains(k)).map(|k| v[k].0.as_str()).collect::<Vec<_>>().join(", "))))));
        cx.note(say!("At most {most} of {n} are free at the same time", most, n = v.len()));
    }
    done(out)
}
fn name(v: &Free, k: usize) -> String {
    let s = &v[k].1[0];
    if v[k].0.is_empty() { window(&s.0, &s.1) } else { format!("{} ({})", v[k].0, window(&s.0, &s.1)) }
}
fn one_each(cx: &Cx, v: &Free) -> R<()> {
    if v.iter().any(|x| x.1.len() != 1) { cx.refuse(No::Input, "Each of them has one beginning and one end") } else { Ok(()) }
}
pub fn talks(cx: &mut Cx, a: &[Expr]) -> R {
    let v = spans(&a[0]).unwrap_or_default();
    one_each(cx, &v)?;
    let t: Vec<(Rat, Rat)> = v.iter().map(|x| x.1[0].clone()).collect();
    let mut order: Vec<usize> = (0..t.len()).collect();
    order.sort_by(|x, y| t[*x].1.cmp(&t[*y].1));
    let mut take: Vec<usize> = vec![];
    for k in order { if take.last().is_none_or(|l| t[*l].1 <= t[k].0) { take.push(k) } }
    let ends: Vec<Rat> = take.iter().map(|k| t[*k].1.clone()).collect();
    if !pierced(&t, &take, &ends) { return cx.refuse(No::Unsupported, "The separate check did not accept the plan") }
    cx.note(say!("More is not possible: just before {ends} every one of them is under way at least once, and nobody can be in two at the same moment. One may begin when another ends", ends = ends.iter().map(hour).collect::<Vec<_>>().join(", ")));
    done(vec![rule("at most", (take.len() as i64).into()), rule("go to", text(take.iter().map(|k| name(&v, *k)).collect::<Vec<_>>().join(", ")))])
}
pub fn rooms(cx: &mut Cx, a: &[Expr]) -> R {
    let v = spans(&a[0]).unwrap_or_default();
    one_each(cx, &v)?;
    let p = parts(&v);
    let Some(busy) = p.iter().rev().max_by_key(|x| x.1.len()) else { return cx.refuse(No::Input, "There is nothing to plan") };
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|x, y| v[*x].1[0].0.cmp(&v[*y].1[0].0));
    let mut room: Vec<Vec<usize>> = vec![];
    for k in order {
        match room.iter_mut().find(|r| r.last().is_some_and(|l| v[*l].1[0].1 <= v[k].1[0].0)) { Some(r) => r.push(k), None => room.push(vec![k]) }
    }
    if room.len() != busy.1.len() { return cx.refuse(No::Unsupported, "The separate check did not accept the plan") }
    let mut out = vec![rule("rooms", (room.len() as i64).into())];
    out.extend(room.iter().enumerate().map(|(k, r)| rule(format!("room {}", k + 1), text(r.iter().map(|k| name(&v, *k)).collect::<Vec<_>>().join(", ")))));
    cx.note(say!("Fewer are not enough: from {t} {n} of them go on at the same time", t = window(&busy.0 .0, &busy.0 .1), n = busy.1.len()));
    done(out)
}

// ---------- jobs one after the other ----------
pub fn order(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut v, units) = measured(&a[0]).unwrap_or_default();
    // When it is due in the unit of how long it takes
    let Some((by, u)) = even([&quantity(1.into(), &units[0]), &quantity(1.into(), &units[1])]) else { return cx.refuse(No::Input, "How long a job takes and when it is due are both times") };
    if units[0] == u { v.iter_mut().for_each(|x| x.1[1] = &x.1[1] * &by[1]) }
    v.sort_by(|x, y| x.1[1].cmp(&y.1[1]));
    let (mut now, mut late, mut out) = (Rat::zero(), (Rat::zero(), 0, Rat::zero()), vec![]);
    let mut lines = vec![];
    for (k, (n, x)) in v.iter().enumerate() {
        now = &now + &x[0];
        let l = &now - &x[1];
        if l > late.0 { late = (l.clone(), k, now.clone()) }
        lines.push(rule(n.as_str(), text(format!("ready at {}, due at {}{}", sized(&now, &u), sized(&x[1], &u), if l > Rat::zero() { format!(", {} late", sized(&l, &u)) } else { String::new() }))));
    }
    out.push(rule("order", text(v.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", "))));
    out.push(rule("all in time", text(if late.0.is_zero() { "yes" } else { "no" })));
    out.extend(lines);
    if late.0.is_zero() { cx.note("What is due first comes first. Times are counted from now, and one job is done at a time") } else {
        out.push(rule("largest delay", quantity(tidy(&late.0), &u)));
        cx.note(say!("No order has a smaller largest delay: {who} take {t} together, and none of them is due after {d}", who = v[..=late.1].iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", "), t = sized(&late.2, &u), d = sized(&v[late.1].1[1], &u)));
    }
    done(out)
}

// ---------- projects ----------
struct Path {
    begin: Vec<Rat>,
    end: Rat,
    /// How long each can wait without holding up the end.
    slack: Vec<Rat>,
    /// One chain without a gap, from the beginning to the end.
    chain: Vec<usize>,
}
fn schedule(cx: &Cx, t: &Tasks) -> R<Path> {
    let n = t.len();
    let (mut order, mut placed) = (vec![], vec![false; n]);
    while order.len() < n {
        let Some(k) = (0..n).find(|k| !placed[*k] && t[*k].2.iter().all(|b| placed[*b])) else {
            // Follow what is waited for until somebody comes twice
            let mut at = (0..n).find(|k| !placed[*k]).unwrap_or(0);
            let mut seen = vec![at];
            loop {
                at = t[at].2.iter().copied().find(|b| !placed[*b]).unwrap_or(at);
                if let Some(p) = seen.iter().position(|s| *s == at) {
                    seen.push(at);
                    return cx.refuse(No::Undefined, say!("These wait for each other, so none can begin: {c}", c = seen[p..].iter().map(|k| t[*k].0.as_str()).collect::<Vec<_>>().join(" waits for ")));
                }
                seen.push(at);
            }
        };
        placed[k] = true;
        order.push(k);
    }
    let mut begin = vec![Rat::zero(); n];
    for k in &order { begin[*k] = t[*k].2.iter().map(|b| &begin[*b] + &t[*b].1).max().unwrap_or_else(Rat::zero) }
    let ready = |k: usize| &begin[k] + &t[k].1;
    let end = (0..n).map(ready).max().unwrap_or_else(Rat::zero);
    let mut latest = vec![end.clone(); n];
    for k in order.iter().rev() { for b in &t[*k].2 { let l = &latest[*k] - &t[*k].1; if l < latest[*b] { latest[*b] = l } } }
    let slack = (0..n).map(|k| &latest[k] - &ready(k)).collect();
    let mut chain = vec![(0..n).find(|k| ready(*k) == end).unwrap_or(0)];
    while let Some(b) = t[chain[chain.len() - 1]].2.iter().copied().find(|b| ready(*b) == begin[chain[chain.len() - 1]]) { chain.push(b) }
    chain.reverse();
    Ok(Path { slack, end, chain, begin })
}
pub fn project(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, u) = tasks(&a[0]).unwrap_or_default();
    cx.spend((40 * t.len() * t.len()) as u64)?;
    let p = schedule(cx, &t)?;
    // The chain is a reason that nobody has to believe: each waits for the one before, and together they take this long
    let together = p.chain.iter().fold(Rat::zero(), |s, k| &s + &t[*k].1);
    if together != p.end || p.chain.windows(2).any(|w| !t[w[1]].2.contains(&w[0])) { return cx.refuse(No::Unsupported, "The separate check did not accept the plan") }
    let mut out = vec![rule("takes", quantity(tidy(&p.end), &u)), rule("critical path", text(p.chain.iter().map(|k| t[*k].0.as_str()).collect::<Vec<_>>().join(" \u{2192} ")))];
    out.extend((0..t.len()).map(|k| rule(t[k].0.as_str(), text(format!("from {} to {}{}", tidy(&p.begin[k]), sized(&(&p.begin[k] + &t[k].1), &u), if p.slack[k].is_zero() { String::new() } else { format!(", can wait {}", sized(&p.slack[k], &u)) })))));
    cx.note("It cannot be shorter: on the critical path each waits for the one before it. Everything else can go on beside it, if there are enough people");
    done(out)
}
pub fn bars(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, u) = tasks(&a[0]).unwrap_or_default();
    if t.len() > 40 { return cx.refuse(No::Unsupported, "Up to 40 tasks fit into one picture") }
    let p = schedule(cx, &t)?;
    let (n, end) = (t.len() as f64, p.end.to_f64().max(1e-9));
    let wide = t.iter().map(|x| x.0.chars().count()).max().unwrap_or(1) as f64;
    let left = -end * (0.02 * wide).clamp(0.06, 0.5);
    let mut g = Picture::new([left, end * 1.04], [-1.0, n + 0.3]).option("stretch", Expr::bool(true));
    let step = [1.0, 2.0, 5.0].iter().flat_map(|s| (-3..6).map(move |k| s * 10f64.powi(k))).filter(|s| end / s <= 10.0).fold(f64::INFINITY, f64::min);
    let mut x = 0.0;
    while x <= end * 1.0001 {
        g = g.line([[x, 0.0], [x, n]], "faint", 1.0).text([x, -0.6], format!("{}", (x * 1000.0).round() / 1000.0), "dim", 0);
        x += step;
    }
    for (k, x) in t.iter().enumerate() {
        let (y, b, d) = (n - k as f64 - 0.5, p.begin[k].to_f64(), x.1.to_f64());
        let bar = |from: f64, to: f64| [[from, y - 0.3], [to, y - 0.3], [to, y + 0.3], [from, y + 0.3]];
        let critical = p.slack[k].is_zero();
        g = g.text([-end * 0.01, y], x.0.as_str(), "ink", -1).area(bar(b, b + d), if critical { "series2" } else { "series1" }).mark(&x.0, say!("{n}, from {a} to {b}", n = x.0.as_str(), a = tidy(&p.begin[k]), b = tidy(&(&p.begin[k] + &x.1))), None);
        if !critical { let s = p.slack[k].to_f64(); g = g.line([[b + d, y], [b + d + s, y]], "dim", 1.0) }
    }
    Ok(Out::Done(g.say(say!("{n} tasks as bars over {end}; those of the critical path have the other colour, and a thin line shows how long a task can wait", n = t.len(), end = quantity(tidy(&p.end), &u))).done()))
}

// ---------- tournaments ----------
pub fn rounds(cx: &mut Cx, a: &[Expr]) -> R {
    let names: Vec<String> = match (&a[0], a[0].args_of("List")) {
        (_, Some(l)) => l.iter().map(|n| n.as_str().map_or_else(|| n.to_string(), String::from)).collect(),
        (n, _) => (1..=n.as_i64().unwrap_or(0).min(41)).map(|k| k.to_string()).collect(),
    };
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    if !(2..=40).contains(&names.len()) || sorted.len() < names.len() { return cx.refuse(No::Input, "A schedule needs from 2 to 40 teams, each with its own name") }
    let mut v: Vec<Option<&str>> = names.iter().map(|n| Some(n.as_str())).collect();
    if v.len() % 2 == 1 { v.push(None) }
    let n = v.len();
    let twice = a[1].is_sym("True");
    let mut out = vec![];
    for r in 0..n - 1 {
        let mut games = vec![];
        let mut rest = None;
        for k in 0..n / 2 {
            let (x, y) = if k == 0 && r % 2 == 1 { (v[n - 1 - k], v[k]) } else { (v[k], v[n - 1 - k]) };
            match (x, y) { (Some(x), Some(y)) => games.push((x, y)), (x, y) => rest = x.or(y) }
        }
        out.push((games, rest));
        // The first stays, the others move on by one
        v[1..].rotate_right(1);
    }
    let line = |g: &[(&str, &str)], back: bool, rest: Option<&str>| text(format!("{}{}", g.iter().map(|(x, y)| if back { format!("{y} \u{2013} {x}") } else { format!("{x} \u{2013} {y}") }).collect::<Vec<_>>().join(", "), rest.map_or(String::new(), |r| format!("; {r} rests"))));
    let mut all: Vec<Expr> = out.iter().enumerate().map(|(k, (g, r))| rule(format!("round {}", k + 1), line(g, false, *r))).collect();
    if twice { all.extend(out.iter().enumerate().map(|(k, (g, r))| rule(format!("round {}", k + n), line(g, true, *r)))) }
    let games = names.len() * (names.len() - 1) / 2;
    cx.note(say!("Everybody meets everybody {t}: {g} games in {r} rounds, and nobody plays twice in a round", t = if twice { "twice, once on each side" } else { "once" }, g = if twice { 2 * games } else { games }, r = all.len()));
    done(all)
}
