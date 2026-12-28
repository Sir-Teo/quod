//! Ways of working that are neither a sum nor a product: two who work together, two who meet, a mixture, a clock, a number that
//! somebody thinks of. Each looks at the facts alone and takes them only if all of them have a place.
use super::lex::{is, join, one, Units};
use super::parse::{Fact, Kind, Story};
use super::solve::{num, thing, zero, Out, Show};
use quod_num::Rat;

/// "Two trains": as many as there are speeds or times, so the number says nothing new
fn parallel<'a>(s: &'a Story, of: &dyn Fn(&Fact) -> bool) -> Vec<&'a Fact> {
    let n = Rat::from(s.facts.iter().filter(|f| of(f)).count() as i64);
    s.facts.iter().filter(|f| !(thing(&f.u).is_some() && f.is_amount() && f.v == n && f.rel == 0 && f.link.is_none())).collect()
}
type Steps = Vec<(String, String)>;
pub const WAYS: &[(&str, fn(&Story) -> Option<Out>)] = &[("work", work), ("legs of a way", average), ("meeting", meeting), ("mixture", mixture), ("clock", clock), ("legs", legs), ("interest", interest), ("same", same), ("snail", snail), ("number", number), ("percent", percent), ("mean", mean), ("growth", growth), ("split", split)];

fn out(v: Rat, u: Units, title: &str, steps: Steps) -> Option<Out> {
    Some(Out { v, u, title: title.into(), steps, notes: vec![], round: 0 })
}
fn unit(f: &Fact, n: &str) -> bool {
    f.is_amount() && f.link.is_none() && f.u == one(n)
}
fn told(s: &Story, l: &str) -> bool {
    s.facts.iter().any(|f| f.has(l)) || s.ask.has(l)
}
/// Two pipes, two painters: what each does in an hour is added up
fn work(s: &Story) -> Option<Out> {
    let f = parallel(s, &|f| unit(f, "s"));
    let time = s.ask.u.as_ref() == Some(&one("s"));
    let done = |f: &Fact| is(f.verb, "need take fill empty drain paint build finish clean wash dig mow plough do pack print pump load unload cut repair type pick harvest bake make");
    let joint = s.ask.has("together both all jointly") || s.ask.says("open at") || told(s, "together both");
    if !time || f.len() < 2 || !f.iter().all(|f| unit(f, "s") && f.rel == 0 && done(f)) || !joint { return None }
    // Whoever needs three times one after the other is one person, and a pipe that empties works against the others
    let down = |f: &Fact| is(f.verb, "empty drain");
    let against = f.iter().any(|f| down(f)) && !f.iter().all(|f| down(f));
    let show = Show(s);
    let mut rate = zero();
    let mut steps = vec![];
    for f in &f {
        let r = f.v.recip();
        steps.push((f.said.clone(), format!("1/{} of it with every {}", num(&show.pair(&f.v, &f.u, false).0), show.pair(&Rat::one(), &f.u, false).1.trim_end_matches('s'))));
        rate = if against && down(f) { &rate - &r } else { &rate + &r };
    }
    if rate.is_neg() || rate.is_zero() { return None }
    let v = rate.recip();
    let of = |v: &Rat| num(&show.pair(v, &one("s"), false).0);
    steps.push((String::new(), format!("1 / ({}) = {}", f.iter().enumerate().map(|(k, x)| format!("{}1/{}", if k == 0 { "" } else if against && down(x) { " − " } else { " + " }, of(&x.v))).collect::<String>(), show.text(&v, &one("s")))));
    out(v, one("s"), "Together", steps)
}
/// All the way by all the time
fn average(s: &Story) -> Option<Out> {
    let speed = join(&one("m"), &one("s"), -1);
    if s.ask.u.as_ref() != Some(&speed) || s.facts.len() < 3 && !s.facts.iter().any(|f| f.has("back return")) || !(s.ask.has("average") || s.ask.has("overall")) { return None }
    let show = Show(s);
    let (mut way, mut time, mut last) = (zero(), zero(), None::<Rat>);
    let mut steps = vec![];
    let mut k = 0;
    while k < s.facts.len() {
        let part: Vec<&Fact> = s.facts.iter().filter(|f| f.part == s.facts[k].part).collect();
        k += part.len();
        let (mut d, mut t, mut v) = (None, None, None);
        for f in part {
            if let Some((x, u)) = &f.link { if f.u == one("m") && *u == one("s") && d.is_none() && t.is_none() { (d, t) = (Some(f.v.clone()), Some(x.clone())); continue } return None }
            let slot = if f.speed() { &mut v } else if unit(f, "m") { &mut d } else if unit(f, "s") { &mut t } else { return None };
            if slot.replace(f.v.clone()).is_some() { return None }
        }
        let said = &s.facts[k - 1].said;
        // On the way back the way is as long
        if d.is_none() && t.is_none() && s.facts[k - 1].has("back return returns returning") { d = last.clone() }
        let (d, t) = match (d, t, v) { (Some(d), None, Some(v)) => (d.clone(), &d / &v), (None, Some(t), Some(v)) => (&v * &t, t), (Some(d), Some(t), None) => (d, t), _ => return None };
        steps.push((said.clone(), format!("{} in {}", show.text(&d, &one("m")), show.text(&t, &one("s")))));
        (way, time) = (&way + &d, &time + &t);
        last = Some(d);
    }
    if steps.len() < 2 { return None }
    let v = &way / &time;
    steps.push(("All the way by all the time".into(), format!("{} / {}", show.text(&way, &one("m")), show.text(&time, &one("s")))));
    out(v, speed, "Average speed", steps)
}
/// Towards each other the speeds are added, one behind the other they are subtracted
fn meeting(s: &Story) -> Option<Out> {
    let show = Show(s);
    let all = parallel(s, &|f| f.speed());
    let v: Vec<&Fact> = all.iter().copied().filter(|f| f.speed()).collect();
    let rest: Vec<&Fact> = all.iter().copied().filter(|f| !f.speed()).collect();
    let ([a, b], [gap]) = (&v[..], &rest[..]) else { return None };
    let chase = told(s, "catch catches caught chases chase chasing overtake overtakes behind ahead follows following");
    let across = told(s, "towards toward opposite meet meets apart other") && !told(s, "same direction");
    if chase == across && !told(s, "same") { return None }
    let net = if chase || told(s, "same") { (&a.v - &b.v).abs() } else { &a.v + &b.v };
    if net.is_zero() { return None }
    let mut steps = vec![(if chase { "How much faster one is than the other" } else { "Both speeds together" }.to_string(), show.text(&net, &a.u))];
    let faster_behind = || {
        // The one who is ahead has to be the slower one
        let ahead = s.facts.iter().find(|f| f.speed() && f.part == gap.part)?;
        Some(!(ahead.v > a.v || ahead.v > b.v) || gap.has("behind"))
    };
    match (&s.ask.u, unit(gap, "m"), unit(gap, "s")) {
        (Some(u), true, _) if *u == one("s") => {
            if chase && faster_behind() == Some(false) { return None }
            let t = &gap.v / &net;
            steps.push((gap.said.clone(), format!("{} / {}", show.text(&gap.v, &gap.u), show.text(&net, &a.u))));
            out(t, one("s"), "Time", steps)
        }
        (Some(u), _, true) if *u == one("m") && s.ask.has("apart") && !gap.has("later after earlier") | gap.asks => {
            let d = &gap.v * &net;
            steps.push((gap.said.clone(), format!("{} × {}", show.text(&gap.v, &gap.u), show.text(&net, &a.u))));
            out(d, one("m"), "Distance", steps)
        }
        _ => None,
    }
}
/// Salt, acid and alcohol: what is in the parts is in the mixture
fn mixture(s: &Story) -> Option<Out> {
    if !told(s, "mix mixes mixed mixing mixture add added adding pour poured dilute diluted combined combine solution concentration") { return None }
    let show = Show(s);
    let amount = |f: &Fact| f.is_amount() && f.link.is_none() && thing(&f.u).is_none() && !f.u.contains_key("$") && !f.u.is_empty() && f.rel == 0;
    if !s.facts.iter().all(|f| amount(f) || f.kind == Kind::Share && f.rel == 0) { return None }
    // Every amount with the share that stands behind it
    let f = &s.facts;
    let mut pairs: Vec<(usize, Option<usize>)> = vec![];
    let mut alone: Vec<usize> = vec![];
    let mut k = 0;
    while k < f.len() {
        if amount(&f[k]) { let with = f.get(k + 1).filter(|g| g.kind == Kind::Share && g.part == f[k].part && !alone.contains(&k)); pairs.push((k, with.map(|_| k + 1))); k += 1 + with.is_some() as usize } else { alone.push(k); k += 1 }
    }
    let u = f[pairs.first()?.0].u.clone();
    if pairs.iter().any(|p| f[p.0].u != u) { return None }
    let water = |f: &Fact| f.has("water") || f.label.iter().any(|l| l == "water");
    let mut steps = vec![];
    let pure = |f: &Fact, p: &Rat| format!("{} × {} = {}", num(p), show.text(&f.v, &u), show.text(&(&f.v * p), &u));
    let asks_share = matches!(s.ask.noun.as_deref(), Some("percent" | "share")) || s.ask.has("concentration strength percent percentage strong");
    match (&pairs[..], &alone[..]) {
        (v, []) if v.len() > 1 && asks_share => {
            let (mut all, mut inside) = (zero(), zero());
            for (k, p) in v {
                let p = match p { Some(p) => f[*p].v.clone(), None if water(&f[*k]) => zero(), _ => return None };
                steps.push((f[*k].said.clone(), pure(&f[*k], &p)));
                (all, inside) = (&all + &f[*k].v, &inside + &(&f[*k].v * &p));
            }
            let v = &inside / &all;
            steps.push(("What is in it, by all of it".into(), format!("{} / {}", show.text(&inside, &u), show.text(&all, &u))));
            out(v, one("%"), "In the mixture", steps)
        }
        ([(k, Some(p))], ends) if s.ask.u.as_ref() == Some(&u) || s.ask.noun.as_deref() == Some("water") => {
            // So much has to be added that the share is right
            let (v1, p1) = (&f[*k].v, &f[*p].v);
            let (p2, goal) = match ends { [g] if told(s, "water") => (zero(), &f[*g].v), [a, g] => (f[*a].v.clone(), &f[*g].v), _ => return None };
            let (up, down) = (goal - p1, &p2 - goal);
            if down.is_zero() || up.is_zero() { return None }
            let x = &(v1 * &up) / &down;
            if x.is_neg() { return None }
            steps.push((f[*k].said.clone(), pure(&f[*k], p1)));
            steps.push(("With x more, the share has to be right".into(), format!("{} × {} + {} × x = {} × ({} + x)", num(p1), show.text(v1, &u), num(&p2), num(goal), show.text(v1, &u))));
            out(x, u, "To add", steps)
        }
        _ => None,
    }
}
/// The time of day after or before so many hours
fn clock(s: &Story) -> Option<Out> {
    let show = Show(s);
    let at: Vec<&Fact> = s.facts.iter().filter(|f| f.kind == Kind::Clock).collect();
    let rest: Vec<&Fact> = s.facts.iter().filter(|f| f.kind != Kind::Clock).collect();
    if s.facts.iter().any(|f| f.rel != 0) { return None }
    let day = Rat::from(1440);
    if let ([a, b], [], true) = (&at[..], &rest[..], s.ask.u.as_ref() == Some(&one("s")) && !s.ask.has("when")) {
        let mut d = &b.v - &a.v;
        let mut notes = vec![];
        if d.is_neg() { d = &d + &day; notes.push("The second time is on the next day.".to_string()) }
        let v = &d * &Rat::from(60);
        let steps = vec![(a.said.clone(), format!("from {} to {}", face(&a.v), face(&b.v)))];
        return Some(Out { notes, ..out(v, one("s"), "Time", steps)? });
    }
    let [a] = at[..] else { return None };
    if !(s.ask.has("when") || s.ask.says("what time") || s.ask.says("which time")) || rest.is_empty() { return None }
    let (mut sum, mut steps) = (zero(), vec![(a.said.clone(), face(&a.v))]);
    let (mut way, mut speed) = (None, None);
    for f in rest {
        let slot = if unit(f, "s") { sum = &sum + &f.v; steps.push((f.said.clone(), show.text(&f.v, &f.u))); continue } else if unit(f, "m") { &mut way } else if f.speed() { &mut speed } else { return None };
        if slot.replace(f).is_some() { return None }
    }
    match (way, speed) { (None, None) => {} (Some(d), Some(v)) => { let t = &d.v / &v.v; steps.push((v.said.clone(), format!("{} / {} = {}", show.text(&d.v, &d.u), show.text(&v.v, &v.u), show.text(&t, &one("s"))))); sum = &sum + &t } _ => return None }
    // From the time of leaving to that of coming, or back
    let ends = |w: &str| is(w, "arrive arrives end ends finish finished over ready done back there home") ;
    let starts = |w: &str| is(w, "leave leaves start starts set begin begins depart go get put wake");
    let (to_end, to_start) = (s.ask.words.iter().any(|w| ends(w)), s.ask.words.iter().any(|w| starts(w)));
    let by_start = is(a.verb, "leave start begin go depart drive travel put fall set ride run walk fly open come");
    let forward = match (to_end, to_start) { (true, false) => by_start || !a.has("be there arrive arrives arrived until by"), (false, true) => false, _ => return None };
    // "School begins at 8": one has to be there before
    if to_end && !forward { return None }
    let m = &sum / &Rat::from(60);
    let v = if forward { &a.v + &m } else { &a.v - &m };
    let mut notes = vec![];
    let turned = if v.is_neg() { notes.push("That is on the day before.".to_string()); &v + &day } else if v >= day { notes.push("That is on the next day.".to_string()); &v - &day } else { v.clone() };
    if turned.is_neg() || turned >= day || !turned.is_int() { return None }
    steps.push((String::new(), format!("{} {} {} = {}", face(&a.v), if forward { "+" } else { "−" }, show.text(&sum, &one("s")), face(&turned))));
    Some(Out { notes, ..out(turned, one("clock"), "Time", steps)? })
}
/// 7:45
pub fn face(m: &Rat) -> String {
    let m = m.to_i64().unwrap_or(0);
    format!("{}:{:02}", m / 60, m % 60)
}
const LEGS: &str = "chicken 2 hen 2 duck 2 goose 2 bird 2 rooster 2 ostrich 2 turkey 2 person 2 child 2 man 2 woman 2 boy 2 girl 2 farmer 2 parrot 2 penguin 2 cow 4 pig 4 sheep 4 goat 4 horse 4 rabbit 4 dog 4 cat 4 donkey 4 lamb 4 calf 4 pony 4 lion 4 tiger 4 elephant 4 mouse 4 bull 4 fox 4 frog 4 turtle 4 table 4 chair 4 ant 6 beetle 6 bee 6 fly 6 ladybird 6 ladybug 6 insect 6 butterfly 6 spider 8 scorpion 8 octopus 8 snake 0 fish 0 crab 10";
const WHEELS: &str = "car 4 bicycle 2 bike 2 motorbike 2 motorcycle 2 scooter 2 tricycle 3 unicycle 1 cart 4 taxi 4";
pub fn limbs(n: &str) -> bool {
    LEGS.split(' ').chain(WHEELS.split(' ')).any(|x| x == n)
}
/// How many legs, for each animal its own number
fn legs(s: &Story) -> Option<Out> {
    let n = s.ask.noun.as_deref().filter(|n| is(n, "leg foot wheel tyre tire"))?;
    let list: Vec<&str> = if is(n, "leg foot") { LEGS } else { WHEELS }.split(' ').collect();
    let show = Show(s);
    let mut parts = vec![];
    let mut sum = zero();
    for f in s.facts.iter() {
        let has = thing(&f.u).filter(|_| f.is_amount() && f.rel == 0 && f.link.is_none() && f.sign == 0)?;
        let k: i64 = list.chunks(2).find(|x| x[0] == has)?[1].parse().ok()?;
        sum = &sum + &(&f.v * &Rat::from(k));
        parts.push((format!("{} with {k} {} each", show.text(&f.v, &f.u), if is(n, "leg foot") { "legs" } else { "wheels" }), format!("{} × {k} = {}", num(&f.v), num(&(&f.v * &Rat::from(k))))));
    }
    if parts.is_empty() || s.ask.has("left more") { return None }
    out(sum, one(n), "Altogether", parts)
}
fn interest(s: &Story) -> Option<Out> {
    if !told(s, "simple") || !told(s, "interest") { return None }
    let show = Show(s);
    let (mut c, mut p, mut t) = (None, None, None);
    for f in &s.facts {
        let slot = if f.kind == Kind::Share { &mut p } else if unit(f, "month") { &mut t } else if f.is_amount() && (f.u == one("$") || f.u.is_empty()) { &mut c } else { return None };
        if slot.replace(f.v.clone()).is_some() { return None }
    }
    let (c, p, t) = (c?, p?, &t? / &Rat::from(12));
    let i = &(&c * &p) * &t;
    let mut steps = vec![("Simple interest is the same every year".to_string(), format!("{} × {} × {} = {}", num(&c), num(&p), num(&t), show.text(&i, &one("$"))))];
    let only = s.ask.has("interest") && !s.ask.has("total back altogether with");
    if only { return out(i, one("$"), "Interest", steps) }
    let v = &c + &i;
    steps.push((String::new(), format!("{} + {} = {}", num(&c), num(&i), show.text(&v, &one("$")))));
    out(v, one("$"), "Altogether", steps)
}
/// One saves and one spends: when they have the same
fn same(s: &Story) -> Option<Out> {
    if !(s.ask.has("same equal") || s.ask.says("as much as")) || s.ask.u.as_ref() != Some(&one("s")) && s.ask.u.as_ref() != Some(&one("month")) { return None }
    let show = Show(s);
    let [a, r, b, q] = &s.facts[..] else { return None };
    let flat = |f: &Fact| f.is_amount() && f.sign == 0 && f.link.is_none();
    let d = r.u.iter().find(|x| *x.1 < 0)?.0.clone();
    if !flat(a) || !flat(b) || a.u != b.u || !r.rate() || !q.rate() || r.u != q.u || join(&r.u, &one(&d), 1) != a.u || a.line == b.line || r.sign == 0 || q.sign == 0 { return None }
    let of = |f: &Fact| &f.v * &Rat::from(f.sign as i64);
    let (gap, net) = (&b.v - &a.v, &of(r) - &of(q));
    if net.is_zero() { return None }
    let x = &gap / &net;
    if x.is_neg() { return None }
    let steps = vec![(a.said.clone(), show.text(&a.v, &a.u)), (b.said.clone(), show.text(&b.v, &b.u)), ("The gap, and by how much it closes".into(), format!("{} / {}", show.text(&gap.abs(), &a.u), show.text(&(&net.abs() * &r.per.as_ref().map_or(Rat::one(), |p| p.size.clone())), &a.u)))];
    out(x, one(&d), "Time", steps)
}
/// Up by day and back by night: on the last day it is out and does not slide back
fn snail(s: &Story) -> Option<Out> {
    if !s.facts.iter().any(|f| f.said.contains("night")) || s.ask.u.as_ref() != Some(&one("s")) { return None }
    let show = Show(s);
    // What it slides back; of the other two lengths the longer one is the way to the top
    let (mut down, mut rest) = (None, vec![]);
    for f in &s.facts {
        if f.u.get("m") != Some(&1) || f.link.is_some() || f.per.as_ref().is_some_and(|p| !p.name.starts_with("day")) { return None }
        let v = f.per.as_ref().map_or(f.v.clone(), |p| &f.v * &p.size);
        if is(f.verb, "slide slip fall drop sink") { if down.replace(v).is_some() { return None } } else { rest.push(v) }
    }
    rest.sort();
    let ([up, high], Some(down)) = (&rest[..], down) else { return None };
    if high <= up { return None }
    let net = up - &down;
    if net.is_neg() || net.is_zero() { return None }
    let need = &(high - up) / &net;
    let days = if need.is_int() { need } else { &Rat::from(need.floor()) + &Rat::one() };
    let v = &days + &Rat::one();
    let m = |x: &Rat| show.text(x, &one("m"));
    let steps = vec![("Each day and night".to_string(), format!("{} − {} = {}", m(up), m(&down), m(&net))), (format!("After {} days it is within one climb of the top", num(&days)), format!("{} × {} + {} ≥ {}", num(&days), m(&net), m(up), m(high)))];
    Some(Out { notes: vec!["On the last day it is out and does not slide back.".into()], ..out(&v * &Rat::from(86400), one("s"), "Time", steps)? })
}
/// "I think of a number, multiply it by 3 and subtract 5. I get 22."
fn number(s: &Story) -> Option<Out> {
    if !s.facts[0].words.iter().any(|w| w == "number") && !s.ask.has("number") || s.ask.noun.is_some() { return None }
    let mut ops: Vec<(char, Rat)> = vec![];
    let mut end = None;
    for f in &s.facts {
        if !f.u.is_empty() || f.link.is_some() || f.rel != 0 || end.is_some() || f.asks { return None }
        let near = |l: &[&str]| l.iter().any(|w| f.near[0].iter().take(3).any(|x| x == w) || f.near[1].iter().take(2).any(|x| x == w) && w.ends_with("ed"));
        let op = if f.kind == Kind::Times { '×' } else if f.kind == Kind::Share { if !ops.is_empty() { return None } '×' }
            else if near(&["multiply", "multiplied", "times", "multiplies"]) { '×' } else if near(&["add", "adds", "added", "plus", "increase", "increased"]) { '+' } else if near(&["subtract", "subtracts", "subtracted", "minus", "take away"]) { '−' } else if near(&["divide", "divides", "divided"]) { ':' } else if near(&["get", "is", "gives", "equals", "obtain", "are", "makes"]) { '=' } else { return None };
        if op == '=' { end = Some(f.v.clone()) } else { ops.push((op, f.v.clone())) }
    }
    let end = end?;
    if ops.is_empty() { return None }
    let mut v = end.clone();
    let mut steps = vec![(s.facts[0].said.clone(), format!("x {} = {}", ops.iter().map(|(o, n)| format!("{o} {}", num(n))).collect::<Vec<_>>().join(" "), num(&end)))];
    for (o, n) in ops.iter().rev() {
        if n.is_zero() { return None }
        let w = match o { '×' => &v / n, ':' => &v * n, '+' => &v - n, _ => &v + n };
        steps.push((String::new(), format!("{} {} {} = {}", num(&v), match o { '×' => '/', ':' => '×', '+' => '−', _ => '+' }, num(n), num(&w))));
        v = w;
    }
    out(v, Units::new(), "The number", steps)
}
/// By how many percent, and what percentage of all
fn percent(s: &Story) -> Option<Out> {
    let share = s.ask.noun.as_deref() == Some("share");
    if s.ask.noun.as_deref() != Some("percent") && !share || s.facts.len() < 2 || !s.facts.iter().all(|f| f.is_amount() && f.link.is_none() && f.rel == 0) { return None }
    let show = Show(s);
    let f = &s.facts;
    let turned = s.ask.has("reduced reduce increase increased rise rose risen fall fallen fell drop dropped cheaper dearer change changed grow grown grew decrease decreased more less raise raised save saved lost gained");
    if let ([a, b], true) = (&f[..], turned) {
        // The same thing at two times, and not one thing and another
        if a.u != b.u || share || !(b.has("now today later then") || b.has("it") || f[1].verb == "rise") || a.has("now today") { return None }
        let v = &(&b.v - &a.v) / &a.v;
        let down = v.is_neg();
        if s.ask.has("reduced reduce fall fallen fell drop dropped cheaper decrease decreased less save saved lost") && !down || s.ask.has("increase increased rise rose risen dearer grow grown grew more raise raised gained") && down { return None }
        let steps = vec![(format!("{}; {}", a.said, b.said), format!("({} − {}) / {}", num(&b.v), num(&a.v), num(&a.v)))];
        return out(v.abs(), one("%"), if down { "Less" } else { "More" }, steps);
    }
    if turned { return None }
    // 12 boys and 18 girls: the one that is asked for by all
    let hit: Vec<&Fact> = f.iter().filter(|f| f.label.iter().chain(f.u.keys()).any(|l| s.ask.label.contains(l))).collect();
    let [h] = hit[..] else { return None };
    let kinds = f.iter().all(|f| thing(&f.u).is_some()) && f.iter().all(|x| x.u == h.u && x.label != h.label || x.u != h.u || std::ptr::eq(x, h));
    let whole = f.iter().find(|x| x.u != h.u && x.has("of") && x.said.to_lowercase().starts_with("of"));
    if !kinds || whole.is_some() || f.iter().any(|x| thing(&x.u).is_some_and(|n| is(n, "person pupil student guest animal"))) { return None }
    let all = f.iter().fold(zero(), |x, f| &x + &f.v);
    let v = &h.v / &all;
    let steps = vec![("All of them".to_string(), format!("{} = {}", f.iter().map(|f| num(&f.v)).collect::<Vec<_>>().join(" + "), num(&all))), (h.said.clone(), format!("{} / {}", show.text(&h.v, &h.u), num(&all)))];
    out(v, if share { Units::new() } else { one("%") }, "Share", steps)
}
/// "240 on Monday, 180 on Tuesday and 300 on Wednesday, how many on average"
fn mean(s: &Story) -> Option<Out> {
    let f = &s.facts;
    if !s.ask.has("average") || s.ask.has("speed fast") || f.len() < 3 { return None }
    let u = f.iter().find(|f| !f.u.is_empty()).map_or(Units::new(), |f| f.u.clone());
    if !f.iter().all(|x| x.is_amount() && x.link.is_none() && x.rel == 0 && !x.asks && (x.u == u || x.u.is_empty()) && x.verb == f[0].verb) { return None }
    let show = Show(s);
    let sum = f.iter().fold(zero(), |x, f| &x + &f.v);
    let n = Rat::from(f.len() as i64);
    let steps = vec![("Together".to_string(), format!("{} = {}", f.iter().map(|f| num(&f.v)).collect::<Vec<_>>().join(" + "), show.text(&sum, &u)))];
    out(&sum / &n, u, "On average", steps)
}
/// So many percent every year, again and again
fn growth(s: &Story) -> Option<Out> {
    let show = Show(s);
    let (mut c, mut p, mut t): (Option<&Fact>, Option<&Fact>, Option<&Fact>) = (None, None, None);
    for f in &s.facts {
        let slot = if f.kind == Kind::Share { &mut p } else if unit(f, "month") || unit(f, "s") { &mut t } else if f.is_amount() && f.link.is_none() { &mut c } else { return None };
        if slot.replace(f).is_some() { return None }
    }
    let (c, p, t) = (c?, p?, t?);
    if told(s, "simple tax vat") || s.ask.not || s.ask.u.as_ref().is_some_and(|u| *u != c.u && !c.u.is_empty()) || !(s.ask.has("many much big large high there worth left have money") || s.ask.u.as_ref() == Some(&c.u)) { return None }
    let year = super::lex::Unit { u: one("month"), size: Rat::from(12), name: "years".into() };
    let per = p.per.clone().or_else(|| p.has("interest").then_some(year))?;
    if per.u != t.u { return None }
    let n = (&t.v / &per.size).to_i64().filter(|n| (1..200).contains(n))?;
    let down = is(p.verb, "lose drop fall shrink decrease sink reduce evaporate melt");
    if !down && !(is(p.verb, "grow rise increase gain earn get pay put bring save invest deposit be") && (p.sign > 0 || p.has("interest"))) { return None }
    let k = if down { &Rat::one() - &p.v } else { &Rat::one() + &p.v };
    let v = &c.v * &k.pow(n);
    let steps = vec![(p.said.clone(), format!("× {} every time", num(&k))), (t.said.clone(), format!("{} × {}^{n} ≈ {}", num(&c.v), num(&k), show.text(&crate::numbers::round_to(&v, 2), &c.u)))];
    if s.ask.has("interest") { let i = &v - &c.v; return out(i, c.u.clone(), "Interest", steps) }
    out(v, c.u.clone(), "After that", steps)
}
/// 45 singers, twice as many women as men
fn split(s: &Story) -> Option<Out> {
    let show = Show(s);
    let [a, b] = &s.facts[..] else { return None };
    let kind = |f: &Fact| f.label.iter().chain(f.u.keys()).next().cloned();
    if !a.is_amount() || a.rel != 0 || a.sign != 0 || thing(&a.u).is_none() || b.than.len() != 1 || s.ask.not { return None }
    let (one_, other) = (kind(b)?, b.than[0].clone());
    let hit = |n: &String| s.ask.label.contains(n) || s.ask.u.as_ref() == Some(&one(n));
    if one_ == other || hit(&one_) == hit(&other) || a.label.contains(&one_) || a.label.contains(&other) || a.u.contains_key(&one_) { return None }
    let (small, how) = match (&b.kind, b.rel) {
        (Kind::Times, 0) => (&a.v / &(&b.v + &Rat::one()), format!("x + {} × x = {}", num(&b.v), num(&a.v))),
        (Kind::Amount, r) if r != 0 => (&(&a.v - &(&b.v * &Rat::from(r as i64))) / &Rat::from(2), format!("x + (x {} {}) = {}", if r > 0 { "+" } else { "−" }, num(&b.v), num(&a.v))),
        _ => return None,
    };
    let v = if hit(&other) { small.clone() } else { &a.v - &small };
    if !small.is_int() || small.is_neg() { return None }
    let steps = vec![(a.said.clone(), show.text(&a.v, &a.u)), (b.said.clone(), format!("{how}, and so x = {}", num(&small)))];
    let who = if hit(&other) { &other } else { &one_ };
    out(v, if s.ask.u.as_ref() == Some(&one(who)) { one(who) } else { a.u.clone() }, &crate::found::capital(who), steps)
}
