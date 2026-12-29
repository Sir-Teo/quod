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
pub const WAYS: &[(&str, fn(&Story) -> Option<Out>)] = &[("work", work), ("legs of a way", average), ("meeting", meeting), ("mixture", mixture), ("clock", clock), ("legs", legs), ("interest", interest), ("same", same), ("snail", snail), ("number", number), ("percent", percent), ("mean", mean), ("growth", growth), ("split", split), ("two kinds", kinds), ("team", team), ("ages", ages), ("later", later), ("relations", relations), ("level", level), ("net", net), ("trade", trade), ("profit", profit), ("full", full), ("rest", rest), ("pace", pace), ("gap", gap), ("differ", differ), ("saved", saved), ("basis", basis), ("other", other), ("again", again), ("posts", posts), ("overlap", overlap), ("strikes", strikes), ("times more", times_more)];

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
    // "One painter needs 6 hours and another needs 3": the one is no number to work with
    let f: Vec<&Fact> = parallel(s, &|f| unit(f, "s")).into_iter().filter(|f| !(thing(&f.u).is_some() && f.v.is_one() && f.link.is_none() && f.rel == 0)).collect();
    let time = s.ask.u.as_ref() == Some(&one("s"));
    let done = |f: &Fact| is(f.verb, "need take fill empty drain paint build finish clean wash dig mow plough do pack print pump load unload cut repair type pick harvest bake make");
    let joint = s.ask.has("together both all jointly") || s.ask.says("open at") || told(s, "together both all") || s.ask.has("all");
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
    // One way and one time, said in two sentences
    if let ([d, t], true) = (&s.facts[..], s.ask.u.as_ref() == Some(&speed)) { if unit(d, "m") && unit(t, "s") && d.line != t.line && !s.facts.iter().any(|f| f.has("back return")) { let v = &d.v / &t.v; let show = Show(s); return out(v, speed, "Speed", vec![(format!("{}; {}", d.said, t.said), format!("{} / {}", show.text(&d.v, &d.u), show.text(&t.v, &t.u)))]) } }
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
    let chase = !told(s, "towards toward opposite") && told(s, "catch catches caught chases chase chasing overtake overtakes behind ahead follows following");
    let across = told(s, "towards toward opposite meet meets apart other") && !told(s, "same direction");
    if chase == across && !told(s, "same direction") { return None }
    let net = if chase || told(s, "direction") && !told(s, "opposite") { (&a.v - &b.v).abs() } else { &a.v + &b.v };
    if net.is_zero() { return None }
    let mut steps = vec![(if chase { "How much faster one is than the other" } else { "Both speeds together" }.to_string(), show.text(&net, &a.u))];
    let faster_behind = || {
        // The one who is ahead has to be the slower one
        let ahead = s.facts.iter().find(|f| f.speed() && f.part == gap.part)?;
        // "A cat runs after a mouse that is 30 m ahead": the first one is behind
        if gap.has("after") && gap.has("ahead") { return Some(a.v > b.v) }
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
    if s.facts.iter().any(|f| f.rel != 0 || f.said.contains("every ")) || s.ask.has("second third fourth fifth sixth seventh eighth ninth tenth") { return None }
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
    for f in rest.iter().copied() {
        let slot = if unit(f, "s") { sum = &sum + &f.v; steps.push((f.said.clone(), show.text(&f.v, &f.u))); continue } else if unit(f, "m") { &mut way } else if f.speed() { &mut speed } else { return None };
        if slot.replace(f).is_some() { return None }
    }
    match (way, speed) { (None, None) => {} (Some(d), Some(v)) => { let t = &d.v / &v.v; steps.push((v.said.clone(), format!("{} / {} = {}", show.text(&d.v, &d.u), show.text(&v.v, &v.u), show.text(&t, &one("s"))))); sum = &sum + &t } _ => return None }
    // From the time of leaving to that of coming, or back
    let ends = |w: &str| is(w, "arrive arrives end ends finish finished over ready done back there home land lands reach reaches") ;
    let gone = s.ask.says("go out") || s.ask.says("burn out");
    let ends = |w: &str| ends(w) || gone && w == "go";
    let starts = |w: &str| !(gone && w == "go") && is(w, "ago leave leaves start starts set begin begins depart go get put wake");
    // Whoever leaves home does not come there
    let leaves = s.ask.has("leave go");
    let ends = |w: &str| ends(w) && !(leaves && w == "home");
    let (to_end, to_start) = (s.ask.words.iter().any(|w| ends(w) && s.ask.has(w)), s.ask.words.iter().any(|w| starts(w) && s.ask.has(w)));
    if s.ask.has("ago") && !is(a.verb, "show be") { return None }
    let by_start = gone && a.has("light lit") || is(a.verb, "leave start begin go depart drive travel put fall set ride run walk fly open come take begin fly");
    // "It closes at 18:00 and opens 10 hours earlier. When does it open?"
    let moved: Vec<&&Fact> = rest.iter().filter(|f| f.has("earlier later sooner")).collect();
    let shifted = match (&moved[..], rest.len()) { ([], _) => None, ([f], 1) if f.verb != a.verb && !f.verb.is_empty() && s.ask.words.iter().any(|w| super::parse::verb(w) == Some(f.verb)) && !s.ask.words.iter().any(|w| super::parse::verb(w) == Some(a.verb)) => Some(f.has("later")), _ => return None };
    if let Some(later) = shifted { return told_time(&show, a, &sum, later, steps) }
    let forward = match (to_end, to_start) { (true, false) => by_start || !a.has("be there arrive arrives arrived until by"), (false, true) => false, _ => return None };
    // "School begins at 8": one has to be there before
    if to_end && !forward { return None }
    told_time(&show, a, &sum, forward, steps)
}
/// So long before or after a time of day
fn told_time(show: &Show, a: &Fact, sum: &Rat, forward: bool, mut steps: Steps) -> Option<Out> {
    let day = Rat::from(1440);
    let m = sum / &Rat::from(60);
    let v = if forward { &a.v + &m } else { &a.v - &m };
    let mut notes = vec![];
    let turned = if v.is_neg() { notes.push("That is on the day before.".to_string()); &v + &day } else if v >= day { notes.push("That is on the next day.".to_string()); &v - &day } else { v.clone() };
    if turned.is_neg() || turned >= day || !turned.is_int() { return None }
    steps.push((String::new(), format!("{} {} {} = {}", face(&a.v), if forward { "+" } else { "−" }, show.text(sum, &one("s")), face(&turned))));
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
    // "How many legs do the cows have": the hens have some too, but nobody asked for those
    let named = |f: &Fact| s.ask.label.iter().any(|l| f.u.contains_key(l));
    let some = s.facts.iter().any(named);
    for f in s.facts.iter() {
        let has = thing(&f.u).filter(|_| f.is_amount() && f.rel == 0 && f.link.is_none() && f.sign == 0)?;
        if some && !named(f) { continue }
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
/// All that may be said around the steps from a number to a result
const KNOWN: &str = "i you we he she they a an the of to by from with and then now when if so that this which it them my your his her what whats what's is was are be number result answer product sum total end finally first next after start started think thinks thought choose chooses chose pick picks picked have has had find did do does will would must \
    multiply multiplied multiplies times add adds added adding plus increase increased subtract subtracts subtracted minus take takes away divide divides divided get gets got gives give equals equal obtain makes make find calculate determine unknown certain secret as called";
/// "I think of a number, multiply it by 3 and subtract 5. I get 22."
fn number(s: &Story) -> Option<Out> {
    if !s.facts[0].words.iter().any(|w| w == "number") && !s.ask.has("number") || s.ask.noun.is_some() { return None }
    // "Halve it", "square it", "its half": a word that is not known here may be one more step
    if !s.facts.iter().flat_map(|f| &f.words).chain(&s.ask.words).all(|w| is(w, KNOWN) || s.facts.iter().any(|f| f.words.windows(2).any(|x| x[0] == *w && is(&x[1], "think thinks thought choose chooses chose pick picks picked")))) { return None }
    let mut ops: Vec<(char, Rat)> = vec![];
    let mut end = None;
    for f in &s.facts {
        if !f.u.is_empty() || f.link.is_some() || f.rel != 0 || end.is_some() || f.asks { return None }
        let near = |l: &[&str]| l.iter().any(|w| f.near[0].iter().take(3).any(|x| x == w) || f.near[1].iter().take(2).any(|x| x == w) && w.ends_with("ed"));
        let op = if f.kind == Kind::Times { '×' } else if f.kind == Kind::Share { if !ops.is_empty() { return None } '×' }
            else if near(&["multiply", "multiplied", "times", "multiplies"]) { '×' } else if near(&["add", "adds", "added", "plus", "increase", "increased"]) { '+' } else if near(&["subtract", "subtracts", "subtracted", "minus", "take away"]) { '−' } else if near(&["divide", "divides", "divided"]) { ':' } else if near(&["get", "is", "gives", "equals", "obtain", "are", "makes"]) { '=' } else { return None };
        // "Increased by 20 %" is a fifth more, and not a fifth
        if op == '=' { end = Some(f.v.clone()) } else if f.kind == Kind::Share && f.sign != 0 && f.said.contains(" by ") { return None } else { ops.push((op, f.v.clone())) }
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
    let turned = s.ask.has("reduced reduce increase increased rise rose risen fall fallen fell drop dropped cheaper dearer change changed grow grown grew decrease decreased more less down up raise raised save saved lost gained discount");
    let turned = turned || f.len() == 2 && f[0].part == f[1].part && f[0].near[0].first().is_some_and(|w| w == "from") && f[1].near[0].first().is_some_and(|w| w == "to") && f[0].verb != "be";
    if let ([a, b], true) = (&f[..], turned) {
        // The same thing at two times, and not one thing and another
        if a.u != b.u || share || !(b.has("now today later then") || b.has("it") || f[1].verb == "rise" || a.part == b.part && a.near[0].first().is_some_and(|w| w == "from") && b.near[0].first().is_some_and(|w| w == "to")) || a.has("now today") { return None }
        let v = &(&b.v - &a.v) / &a.v;
        let down = v.is_neg();
        if s.ask.has("reduced reduce fall fallen fell drop dropped cheaper decrease decreased less save saved lost discount") && !down || s.ask.has("increase increased rise rose risen dearer grow grown grew more raise raised gained") && down { return None }
        let steps = vec![(format!("{}; {}", a.said, b.said), format!("({} − {}) / {}", num(&b.v), num(&a.v), num(&a.v)))];
        return out(v.abs(), one("%"), if down { "Less" } else { "More" }, steps);
    }
    // A raise of 80 for whom 2500 was paid
    if let ([a, b], true) = (&f[..], s.ask.says("is that") || s.ask.says("is it")) { if a.u == b.u && a.part != b.part && b.v < a.v && (b.sign != 0 || b.has("raise discount tip rise more extra off")) && b.near[0].first().is_some_and(|w| w == "of" || w == "get") { let v = &b.v / &a.v; return out(v.clone(), if share { Units::new() } else { one("%") }, "Share", vec![(format!("{}; {}", a.said, b.said), format!("{} / {} = {}", show.text(&b.v, &b.u), show.text(&a.v, &a.u), num(&v)))]) } }
    if turned { return None }
    // Out of 25 questions 21; 300 ml of juice with 700 ml of water
    if let [a, b] = &f[..] { if a.near[0].first().is_some_and(|w| w == "of") && a.said.to_lowercase().starts_with("o") && a.part == b.part && b.v < a.v && (b.u.is_empty() || b.u == a.u) { let v = &b.v / &a.v; return out(v.clone(), if share { Units::new() } else { one("%") }, "Share", vec![(a.said.clone(), format!("{} / {} = {}", num(&b.v), num(&a.v), num(&v)))]) } }
    if f.len() > 2 && !f[0].u.is_empty() && f.iter().all(|x| x.u == f[0].u && x.line == f[0].line && !x.asks && x.sign == 0) {
        let hit: Vec<&Fact> = f.iter().filter(|f| f.label.iter().any(|l| s.ask.label.contains(l) && !f.u.contains_key(l))).collect();
        let [h] = hit[..] else { return None };
        let all = f.iter().fold(zero(), |x, f| &x + &f.v);
        let v = &h.v / &all;
        return out(v.clone(), if share { Units::new() } else { one("%") }, "Share", vec![("All of them".into(), format!("{} = {}", f.iter().map(|f| num(&f.v)).collect::<Vec<_>>().join(" + "), num(&all))), (h.said.clone(), format!("{} / {} = {}", num(&h.v), num(&all), num(&v)))]);
    }
    if told(s, "mix mixed mixture") && f.iter().all(|x| x.u == f[0].u && thing(&x.u).is_none() && !x.u.is_empty()) {
        let hit: Vec<&Fact> = f.iter().filter(|f| f.label.iter().any(|l| s.ask.label.contains(l))).collect();
        let [h] = hit[..] else { return None };
        let all = f.iter().fold(zero(), |x, f| &x + &f.v);
        let v = &h.v / &all;
        return out(v.clone(), if share { Units::new() } else { one("%") }, "Share", vec![("All of it".into(), show.text(&all, &h.u)), (h.said.clone(), format!("{} / {} = {}", show.text(&h.v, &h.u), show.text(&all, &h.u), num(&v)))]);
    }
    if let ([a, b], true) = (&f[..], f[0].out_of) { let v = &a.v / &b.v; return out(v.clone(), if share { Units::new() } else { one("%") }, "Share", vec![(a.said.clone(), format!("{} / {} = {}", num(&a.v), num(&b.v), num(&v)))]) }
    // 40 pencils, 15 are sharp
    if let [a, b] = &f[..] { if b.u.is_empty() && b.verb == "be" && thing(&a.u).is_some() && b.v < a.v && b.label.iter().any(|l| s.ask.label.contains(l)) { let v = &b.v / &a.v; return out(v.clone(), if share { Units::new() } else { one("%") }, "Share", vec![(a.said.clone(), show.text(&a.v, &a.u)), (b.said.clone(), format!("{} / {} = {}", num(&b.v), num(&a.v), num(&v)))]) } }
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
    // "In three games" counts what was listed
    let n = s.facts.len() as i64 - 1;
    let f: Vec<&Fact> = s.facts.iter().enumerate().filter(|(k, f)| !(*k as i64 == n && n > 1 && f.v == Rat::from(n) && thing(&f.u).is_some() && f.u != s.facts[0].u)).map(|x| x.1).collect();
    let f = &f;
    if !s.ask.has("average") || s.ask.has("speed fast") || f.len() < 2 || f.len() == 2 && (!s.ask.says("on average") || f[0].line != f[1].line || f[0].v == f[1].v) { return None }
    let u = f.iter().find(|f| !f.u.is_empty()).map_or(Units::new(), |f| f.u.clone());
    if !f.iter().all(|x| x.is_amount() && x.link.is_none() && x.rel == 0 && !x.asks && (x.u == u || x.u.is_empty()) && x.verb == f[0].verb) { return None }
    let show = Show(s);
    let sum = f.iter().fold(zero(), |x, f| &x + &f.v);
    let n = Rat::from(f.len() as i64);
    let steps = vec![("Together".to_string(), format!("{} = {}", f.iter().map(|f| num(&show.pair(&f.v, &u, false).0)).collect::<Vec<_>>().join(" + "), show.text(&sum, &u)))];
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
/// Rabbits and chickens, adults and children: two numbers of which the sum and another sum are known
fn kinds(s: &Story) -> Option<Out> {
    let show = Show(s);
    if s.facts.iter().any(|f| f.kind != Kind::Amount || f.rel != 0 || f.asks) || s.ask.not { return None }
    let limb = s.facts.iter().find(|f| thing(&f.u).is_some_and(|n| is(n, "leg foot wheel")));
    let (names, each, count, sum): (Vec<String>, Vec<Rat>, &Fact, Rat) = if let Some(l) = limb {
        let list: Vec<&str> = if l.u.contains_key("wheel") { WHEELS } else { LEGS }.split(' ').collect();
        let mut names: Vec<String> = s.facts.iter().flat_map(|f| f.label.iter()).filter(|l| list.contains(&l.as_str())).cloned().collect();
        names.sort();
        names.dedup();
        names.retain(|n| !is(n, "farmer person bird"));
        let each = names.iter().map(|n| list.chunks(2).find(|x| x[0] == n).and_then(|x| x[1].parse::<i64>().ok()).map(Rat::from)).collect::<Option<Vec<_>>>()?;
        let rest: Vec<&Fact> = s.facts.iter().filter(|f| !std::ptr::eq(*f, l)).collect();
        let [c] = rest[..] else { return None };
        (names, each, c, l.v.clone())
    } else {
        // 12 for adults and 7 for children; 30 people paid 285
        let price = |f: &Fact| f.link.is_none() && !f.u.contains_key("a day") && (f.u.is_empty() || f.u.contains_key("$")) && (f.near[1].first().is_some_and(|w| w == "for") || f.soft.is_some() || f.u.len() == 2 || is(f.verb, "pay cost") && !f.label.is_empty());
        let (p, rest): (Vec<&Fact>, Vec<&Fact>) = s.facts.iter().partition(|f| price(f));
        let [a, b] = p[..] else { return None };
        let name = |f: &Fact| f.soft.clone().or_else(|| f.u.iter().find(|x| *x.1 < 0).map(|x| x.0.clone())).or_else(|| f.label.last().cloned());
        let (count, sum) = match rest[..] {
            [t] if t.u == one("$") => { let (n, u) = t.link.clone()?; if thing(&u).is_none() { return None } (t, (n, t.v.clone())) }
            [n, t] if t.u == one("$") && thing(&n.u).is_some() && n.link.is_none() && t.link.is_none() => (n, (n.v.clone(), t.v.clone())),
            _ => return None,
        };
        let mut c = count.clone();
        c.v = sum.0;
        return two(s, &show, [name(a)?, name(b)?], [a.v.clone(), b.v.clone()], (&c.v, &sum.1), &c.said);
    };
    let ([a, b], [x, y]) = (&names[..], &each[..]) else { return None };
    if thing(&count.u).is_none() || count.link.is_some() || a == b || count.u.contains_key(a) || count.u.contains_key(b) { return None }
    two(s, &show, [a.clone(), b.clone()], [x.clone(), y.clone()], (&count.v, &sum), &count.said)
}
fn two(s: &Story, _show: &Show, names: [String; 2], each: [Rat; 2], (n, t): (&Rat, &Rat), said: &str) -> Option<Out> {
    let of = |k: usize| s.ask.label.contains(&names[k]) || s.ask.u.as_ref() == Some(&one(&names[k]));
    if of(0) == of(1) || each[0] == each[1] { return None }
    let (k, o) = if of(0) { (0, 1) } else { (1, 0) };
    let v = &(t - &(&each[o] * n)) / &(&each[k] - &each[o]);
    let other = n - &v;
    if !v.is_int() || v.is_neg() || other.is_neg() { return None }
    let steps = vec![(said.to_string(), format!("x + y = {}, {} × x + {} × y = {}", num(n), num(&each[k]), num(&each[o]), num(t))), ("If all were of the other kind".into(), format!("{} × {} = {}", num(n), num(&each[o]), num(&(n * &each[o])))), (String::new(), format!("({} − {}) / ({} − {}) = {}", num(t), num(&(n * &each[o])), num(&each[k]), num(&each[o]), num(&v)))];
    let mut o = out(v, one(&names[k]), "Result", steps)?;
    o.notes.push(format!("The other {} are of the other kind.", num(&other)));
    Some(o)
}
/// 8 machines make 400 parts in 5 hours: as much for every machine and hour
fn team(s: &Story) -> Option<Out> {
    let show = Show(s);
    if s.facts.iter().any(|f| f.kind != Kind::Amount || f.rel != 0 || f.rate() || f.soft.is_some()) || s.facts.iter().any(|f| !f.asks && f.line > 0) { return None }
    // Who works, what is made, and how long it takes
    let sort = |asks: bool| -> Option<[Option<(Rat, Units)>; 3]> {
        let mut o = [None, None, None];
        let all = s.facts.iter().filter(|f| f.asks == asks).flat_map(|f| std::iter::once((f.v.clone(), f.u.clone())).chain(f.link.clone()));
        for (v, u) in all {
            let k = if u == one("s") || u == one("month") { 2 } else if u.is_empty() || u.contains_key("$") { return None } else if thing(&u).is_some() && !is(&thing(&u)?.to_string(), "") && worker(&u) { 0 } else { 1 };
            if o[k].replace((v, u)).is_some() { return None }
        }
        Some(o)
    };
    let ([Some(w), Some(p), Some(t)], q) = (sort(false)?, sort(true)?) else { return None };
    let fit = |a: &Option<(Rat, Units)>, b: &(Rat, Units)| a.as_ref().is_none_or(|a| a.1 == b.1);
    if !fit(&q[0], &w) || !fit(&q[1], &p) || !fit(&q[2], &t) || s.ask.u.is_none() { return None }
    let one_each = &(&p.0 / &w.0) / &t.0;
    let (v, u) = match (&q[0], &q[1], &q[2]) {
        (Some(w), None, Some(t2)) => (&(&one_each * &w.0) * &t2.0, p.1.clone()),
        (Some(w), Some(p), None) => (&p.0 / &(&one_each * &w.0), t.1.clone()),
        (None, Some(p), Some(t2)) => (&p.0 / &(&one_each * &t2.0), w.1.clone()),
        _ => return None,
    };
    if s.ask.u.as_ref() != Some(&u) { return None }
    let size = show.pair(&Rat::one(), &t.1, false).0.recip();
    let steps = vec![(s.facts[0].said.clone(), format!("{} / ({} × {}) = {}", show.text(&p.0, &p.1), show.text(&w.0, &w.1), show.text(&t.0, &t.1), num(&(&one_each * &size)))), ("So much is done by one of them in one unit of time".into(), String::new()), (String::new(), show.text(&v, &u))];
    out(v, u, "Result", steps)
}
pub(super) fn worker(u: &Units) -> bool {
    thing(u).is_some_and(|n| is(n, "worker person man woman machine printer painter hen chicken cat cow horse gardener pump tap baker cook builder robot elf student pupil child tailor farmer bee pipe oven truck tractor carpenter employee typist gnome painter dog"))
}
/// In how many years, or how many years ago, one is so many times as old as the other
fn ages(s: &Story) -> Option<Out> {
    let [a, b, k] = &s.facts[..] else { return None };
    let age = |f: &Fact| f.kind == Kind::Amount && !f.asks && f.link.is_none() && f.rel == 0 && f.verb == "be" && (f.u.is_empty() || f.u == one("month"));
    if !age(a) || !age(b) || k.kind != Kind::Times || !k.asks || !s.ask.has("old age") || !s.ask.has("year years when") { return None }
    let years = |f: &Fact| if f.u.is_empty() { f.v.clone() } else { &f.v / &Rat::from(12) };
    let (a, b) = (years(a), years(b));
    let (old, young) = if a > b { (a, b) } else { (b, a) };
    if k.v <= Rat::one() { return None }
    // old + x = k (young + x)
    let x = &(&old - &(&k.v * &young)) / &(&k.v - &Rat::one());
    let ago = s.ask.has("ago");
    if x.is_zero() || x.is_neg() != ago || (&young + &x).is_neg() || ago != s.ask.has("was were") { return None }
    let steps = vec![(k.said.clone(), format!("{} + x = {} × ({} + x)", num(&old), num(&k.v), num(&young))), (String::new(), format!("x = {}", num(&x))), ("A check".into(), format!("{} = {} × {}", num(&(&old + &x)), num(&k.v), num(&(&young + &x))))];
    out(&x.abs() * &Rat::from(12), one("month"), if ago { "Years ago" } else { "In so many years" }, steps)
}
/// How old somebody is in five years, or when somebody else is twenty
fn later(s: &Story) -> Option<Out> {
    let show = Show(s);
    let year = one("month");
    if s.ask.u.as_ref() != Some(&year) || !s.ask.has("old") { return None }
    let (told, asks): (Vec<&Fact>, Vec<&Fact>) = s.facts.iter().partition(|f| !f.asks);
    let [w] = asks[..] else { return None };
    let mut now: Vec<(&Vec<String>, Rat)> = vec![];
    let mut steps = vec![];
    for f in told {
        if f.link.is_some() || f.verb != "be" { return None }
        let to = if f.than.is_empty() { now.last() } else { now.iter().find(|p| f.than.iter().any(|t| p.0.contains(t))) }.map(|p| p.1.clone());
        let v = match (&f.kind, f.rel) {
            (Kind::Amount, 0) if f.u == year => f.v.clone(),
            (Kind::Amount, r) if f.u == year => &to? + &(&f.v * &Rat::from(r as i64)),
            (Kind::Times, 0) => &to? * &f.v,
            _ => return None,
        };
        steps.push((f.said.clone(), show.text(&v, &year)));
        now.push((&f.label, v));
    }
    if w.kind != Kind::Amount || w.u != year || w.rel != 0 || now.is_empty() { return None }
    let who = |l: &[String]| { let v: Vec<&Rat> = now.iter().filter(|p| p.0.iter().any(|n| l.contains(n))).map(|p| &p.1).collect(); match v[..] { [v] => Some(v.clone()), _ => None } };
    // "When Lena is 20": the words behind "when" say who
    let (whose, by) = if let Some(k) = s.ask.words.iter().position(|w| w == "when") {
        let (before, after) = s.ask.words.split_at(k);
        let v = who(after)?;
        (before.to_vec(), &w.v - &v)
    } else { (s.ask.words.clone(), if s.ask.has("ago") { -&w.v } else if s.ask.has("in after") { w.v.clone() } else { return None }) };
    let me = match who(&whose) { Some(v) => v, None if whose.iter().any(|w| is(w, "she he")) => now.last()?.1.clone(), None if whose.iter().any(|w| w == "i") && now.len() == 1 => now[0].1.clone(), _ => return None };
    let v = &me + &by;
    if v.is_neg() { return None }
    steps.push((w.said.clone(), format!("{} {} {} = {}", num(&show.pair(&me, &year, true).0), if by.is_neg() { "−" } else { "+" }, num(&show.pair(&by.abs(), &year, true).0), show.text(&v, &year))));
    out(v, year, "Age", steps)
}
/// How much each of several has: one fact is one equation, and as many equations as names have one solution
fn relations(s: &Story) -> Option<Out> {
    if !s.facts.iter().any(|f| !f.than.is_empty() || (f.rel != 0 || f.kind == Kind::Times) && !f.label.is_empty()) || s.ask.not { return None }
    let show = Show(s);
    let year = one("month");
    // What is known of a later or an earlier year is for others
    let f: Vec<&Fact> = s.facts.iter().filter(|f| !f.asks).collect();
    if s.facts.iter().any(|f| f.asks && !(f.kind == Kind::Amount && f.u == year)) { return None }
    let shift = match s.facts.iter().filter(|f| f.asks).collect::<Vec<_>>()[..] { [] => zero(), [t] if s.ask.says("in") && !s.ask.has("when") => t.v.clone(), _ => return None };
    let mut names: Vec<String> = f.iter().flat_map(|f| f.than.iter().cloned()).collect();
    let speaks = |l: &String| s.ask.label.contains(l) || l == "me" && s.ask.has("i me") || s.ask.u.as_ref() == Some(&one(l));
    // The name of a fact: the one word of it that other facts or the question know as well, else its only name
    let of = |f: &Fact| -> Option<Option<String>> {
        let named = f.label.iter().any(|l| !f.u.contains_key(l) && speaks(l));
        let own: Vec<&String> = f.label.iter().filter(|l| !f.u.contains_key(*l) || f.rel != 0 && !named).collect();
        let known: Vec<&&String> = own.iter().filter(|l| speaks(l) || s.facts.iter().any(|g| !std::ptr::eq(g, f) && (g.than.contains(l) || g.label.contains(l) && !g.u.contains_key(**l)))).collect();
        if own.is_empty() && f.words.first().is_some_and(|w| w == "i") { return Some(Some("me".into())) }
        match (&known[..], &own[..]) { ([n], _) => Some(Some(n.to_string())), ([], [n]) => Some(Some(n.to_string())), ([], []) => Some(None), _ => None }
    };
    let whole = |f: &Fact| f.has("together altogether total sum both all share");
    // Two who need so many hours each are quicker together, and that is no sum
    if s.facts.iter().any(|f| f.u == one("s")) && s.ask.has("together both") { return None }
    // "A book costs 5 more and a bag 10 more": than the pen, or than the book?
    if f.windows(2).any(|w| w.iter().all(|f| f.kind == Kind::Amount && f.rel != 0 && f.than.is_empty()) && w[0].line == w[1].line) { return None }
    if s.facts.iter().any(|f| f.has("price") && f.kind != Kind::Amount) && !s.facts.iter().any(|f| f.u.contains_key("$")) { return None }
    let mut rows: Vec<(Vec<(String, Rat)>, Rat, &str)> = vec![];
    let mut sum: Option<(&Fact, Rat)> = None;
    let mut u: Option<Units> = None;
    let mut last: Option<String> = None;
    for f in &f {
        if f.soft.is_some() || f.rate() || matches!(f.kind, Kind::Clock | Kind::Shape(_)) || f.sign != 0 && !is(f.verb, "get earn collect save find pay") { return None }
        if f.kind == Kind::Amount && !f.u.is_empty() {
            let free = f.rel != 0 && thing(&f.u).is_some();
            if !free { if u.as_ref().is_some_and(|u| *u != f.u && !(thing(u).is_some() && thing(&f.u).is_some())) { return None } u.get_or_insert(f.u.clone()); }
        }
        // Both of them, or all of them, stand with the sum
        let both = f.kind == Kind::Amount && f.rel == 0 && f.label.iter().filter(|l| !f.u.contains_key(*l)).count() > 1 && is(f.verb, "share have be collect own weigh cost");
        if both && sum.is_none() && f.than.is_empty() && f.label.iter().filter(|l| s.facts.iter().any(|g| !std::ptr::eq(g, *f) && (g.than.contains(l) || g.label.contains(l)))).count() > 1 { sum = Some((f, f.v.clone())); continue }
        let me = of(f)?;
        let k = Rat::one();
        if f.than.is_empty() && f.kind == Kind::Amount && f.rel == 0 {
            let first = (sum.is_none() && f.kind == Kind::Amount && f.rel == 0) && (std::ptr::eq(*f, *s.facts.iter().find(|g| !g.asks).as_ref()?) || s.facts.iter().any(|g| g.part == f.part && g.rel != 0)) && thing(&f.u).is_some() && me.as_ref().is_none_or(|m| !speaks(m) && !names.contains(m)) || thing(&f.u).is_some_and(|n| is(n, "pupil person student child animal")) && s.facts.iter().any(|g| g.part == f.part && g.rel != 0);
            if whole(f) || f.link.is_some() || first {
                if sum.replace((f, f.v.clone())).is_some() { return None }
                // "My sister and I have 48 books together. She has 12 more"
                if f.has("i") { last = me; }
                continue;
            }
            let me = me?;
            names.push(me.clone());
            rows.push((vec![(me.clone(), k)], f.v.clone(), &f.said));
            last = Some(me);
            continue;
        }
        // "Her father is 38 cm taller": than the one before
        let before: Vec<String> = last.iter().cloned().collect();
        let [to] = (if f.than.is_empty() { &before[..] } else { &f.than[..] }) else { return None };
        let me = match me { Some(m) => m, None if f.has("he she it that this") => last.clone()?, None => return None };
        if me == *to { return None }
        names.push(me.clone());
        let (factor, plus) = match (&f.kind, f.rel) { (Kind::Times, 0) => (f.v.clone(), zero()), (Kind::Amount, r) if r != 0 => (k.clone(), &f.v * &Rat::from(r as i64)), (Kind::Share, r) if r != 0 => (&k + &(&f.v * &Rat::from(r as i64)), zero()), _ => return None };
        rows.push((vec![(me.clone(), k), (to.clone(), -&factor)], plus, &f.said));
        last = Some(me);
    }
    names.sort();
    names.dedup();
    if let Some((f, v)) = &sum {
        if f.link.as_ref().is_some_and(|l| l.0 != Rat::from(names.len() as i64)) { return None }
        rows.push((names.iter().map(|n| (n.clone(), Rat::one())).collect(), v.clone(), &f.said));
    }
    if rows.len() != names.len() || names.len() < 2 || names.len() > 5 { return None }
    // As many equations as names: elimination
    let one_at = |a: usize, b: usize| if a == b { Rat::one() } else { zero() };
    let mut m: Vec<Vec<Rat>> = rows.iter().enumerate().map(|(row, (l, v, _))| names.iter().map(|n| l.iter().filter(|x| x.0 == *n).fold(zero(), |a, x| &a + &x.1)).chain([v.clone()]).chain((0..rows.len()).map(|k| one_at(row, k))).collect()).collect();
    for c in 0..names.len() {
        let p = (c..m.len()).find(|r| !m[*r][c].is_zero())?;
        m.swap(c, p);
        let d = m[c][c].clone();
        for x in &mut m[c] { *x = &*x / &d }
        let row = m[c].clone();
        for (_, r) in m.iter_mut().enumerate().filter(|(k, _)| *k != c) { let k = r[c].clone(); for (x, y) in r.iter_mut().zip(&row) { *x = &*x - &(&k * y) } }
    }
    let of = |n: usize| m[n][names.len()].clone();
    let u = u.unwrap_or_default();
    if (0..names.len()).any(|n| of(n).is_neg() || thing(&u).is_some() && !of(n).is_int()) { return None }
    let cap = |n: &str| crate::found::capital(n);
    let term = |k: &Rat, n: &str, first: bool| format!("{}{}{}", if k.is_neg() { if first { "−" } else { " − " } } else if first { "" } else { " + " }, if k.abs().is_one() { String::new() } else { format!("{} × ", num(&k.abs())) }, cap(n));
    let val = |v: &Rat| num(&show.pair(v, &u, false).0);
    let mut steps: Steps = rows.iter().map(|(l, v, said)| (said.to_string(), match &l[..] {
        [a, b] if b.1.is_neg() => format!("{} = {}{}", cap(&a.0), term(&b.1.abs(), &b.0, true), if v.is_zero() { String::new() } else { format!(" {} {}", if v.is_neg() { "−" } else { "+" }, val(&v.abs())) }),
        l => format!("{} = {}", l.iter().enumerate().map(|(k, x)| term(&x.1, &x.0, k == 0)).collect::<String>(), val(v)),
    })).collect();
    steps.push(("Together".into(), names.iter().enumerate().map(|(k, n)| format!("{} = {}", cap(n), val(&of(k)))).collect::<Vec<_>>().join(", ")));
    let hit: Vec<usize> = (0..names.len()).filter(|k| speaks(&names[*k])).collect();
    let (v, title) = match hit[..] {
        _ if s.ask.has("together altogether total both") && !s.ask.has("than") && shift.is_zero() && sum.is_none() => ((0..names.len()).fold(zero(), |a, k| &a + &of(k)), "Altogether".to_string()),
        [] if s.ask.has("he she") && last.is_some() => { let k = names.iter().position(|n| Some(n) == last.as_ref())?; (of(k), cap(&names[k])) }
        [k] if !s.ask.has("more less fewer older younger taller shorter") => (of(k), cap(&names[k])),
        [a, b] if s.ask.has("more less fewer older younger taller shorter") && s.ask.has("than") && shift.is_zero() => ((&of(a) - &of(b)).abs(), "The difference".into()),
        _ => return None,
    };
    if !shift.is_zero() {
        if u != year { return None }
        steps.push((s.ask.said.clone(), format!("{} + {}", val(&v), val(&shift))));
    }
    // A number that the answer does not depend on is one that was not understood
    if title != "Altogether" {
        let of: Vec<usize> = if hit.is_empty() { last.iter().filter_map(|l| names.iter().position(|n| n == l)).collect() } else { hit.clone() };
        if (0..rows.len()).any(|r| of.iter().all(|k| m[*k][names.len() + 1 + r].is_zero())) { return None }
    }
    // The unit that is asked for, if it is one of the names
    let u = match s.ask.u.as_ref() { Some(w) if thing(w).is_some_and(|n| names.iter().any(|x| x == n)) => w.clone(), Some(w) if *w != u && thing(w).is_none() => return None, _ => u };
    out(&v + &shift, u, &title, steps)
}
/// Three quarters full, 20 litres out, and half full
fn level(s: &Story) -> Option<Out> {
    let show = Show(s);
    if !s.ask.has("hold capacity full big contain fit") || s.facts.iter().any(|f| f.asks) { return None }
    let full: Vec<&Fact> = s.facts.iter().filter(|f| f.kind == Kind::Share && f.rel == 0 && f.has("full")).collect();
    let rest: Vec<&Fact> = s.facts.iter().filter(|f| f.kind != Kind::Share).collect();
    let ([a, b], [x]) = (&full[..], &rest[..]) else { return None };
    if s.facts.len() != 3 || !x.is_amount() || x.link.is_some() || x.rel != 0 || a.line > b.line { return None }
    let up = if x.sign > 0 || is(x.verb, "add pour fill put") { 1 } else if x.sign < 0 || is(x.verb, "take use pump") { -1 } else { return None };
    let d = &(&b.v - &a.v) * &Rat::from(up);
    if d.is_neg() || d.is_zero() { return None }
    let v = &x.v / &d;
    let steps = vec![(a.said.clone(), num(&a.v)), (b.said.clone(), format!("|{} − {}| = {} of it are {}", num(&b.v), num(&a.v), num(&d), show.text(&x.v, &x.u))), (String::new(), format!("{} / {} = {}", show.text(&x.v, &x.u), num(&d), show.text(&v, &x.u)))];
    out(v, x.u.clone(), "All of it", steps)
}
/// Several amounts of the same, added up or taken away, before one rate turns them into what is asked for
fn net(s: &Story) -> Option<Out> {
    let show = Show(s);
    if s.facts.iter().any(|f| f.kind != Kind::Amount || f.rel != 0 || f.asks) || s.ask.not || s.ask.has("more left") || s.facts.iter().any(|f| f.out_of) { return None }
    let (r, a): (Vec<&Fact>, Vec<&Fact>) = s.facts.iter().partition(|f| f.rate() || f.speed() || f.soft.is_some() || f.link.is_some());
    let [r] = r[..] else { return None };
    let first = a.first()?;
    // "He had 8 and sold 3 for 6 dollars each": the price stands with the 3, and is for these alone
    if a.iter().any(|f| f.part == r.part && (f.verb != first.verb || first.line != f.line)) && first.part != r.part { return None }
    if a.len() < 2 || a.iter().any(|f| f.u != first.u || f.u.is_empty()) { return None }
    let mut sum = zero();
    let mut line = String::new();
    for (k, f) in a.iter().enumerate() {
        let down = k > 0 && first.verb == "be" && (f.sign < 0 || is(f.verb, "take need use occupy fill"));
        // "Adults pay 12 and children 7. How many adult tickets": who asks for one of them does not want the sum
        if a.iter().any(|f| f.label.iter().any(|l| !f.u.contains_key(l) && s.ask.label.contains(l))) && !a.iter().all(|f| f.label.iter().any(|l| s.ask.label.contains(l))) { return None }
        // Of two amounts that only are there nobody knows whether they go together
        if k > 0 && !down && (f.verb != first.verb || f.verb == "be") { return None }
        sum = if down { &sum - &f.v } else { &sum + &f.v };
        line += &format!("{}{}", if k == 0 { "" } else if down { " − " } else { " + " }, num(&show.pair(&f.v, &f.u, false).0));
    }
    if sum.is_neg() || sum.is_zero() { return None }
    let one_ = Fact { v: sum.clone(), said: "Together".into(), ..(*first).clone() };
    let o = super::solve::chain(&Story { notes: vec![], facts: vec![one_, r.clone()], ask: s.ask.clone() })?;
    let steps = std::iter::once((a.iter().map(|f| f.said.as_str()).collect::<Vec<_>>().join("; "), format!("{line} = {}", show.text(&sum, &first.u)))).chain(o.steps.into_iter().skip(1)).collect();
    Some(Out { steps, ..o })
}
/// He had 8 and sold 3 of them for 6 dollars each: what came in is the price of these 3
fn trade(s: &Story) -> Option<Out> {
    let [all, n, p] = &s.facts[..] else { return None };
    let money = one("$");
    let sold = n.verb == "sell";
    if !unit_of(all) || !unit_of(n) || all.u != n.u || all.sign != 0 || !is(all.verb, "be") || !(sold || n.verb == "buy") || sold && n.v > all.v || all.part == n.part || p.part != n.part || p.kind != Kind::Amount || p.asks || p.rel != 0 || p.link.is_some() || p.u != join(&money, &n.u, -1) { return None }
    // What is left, what is there in the end and what was gained are other questions
    if s.ask.u.as_ref() != Some(&money) || s.ask.not || s.ask.has("left now still remain remains remaining have has total altogether profit loss gain each more change") || !s.ask.has(if sold { "get got gets receive received earn earned make made take" } else { "pay paid spend spent cost" }) { return None }
    let v = &n.v * &p.v;
    let show = Show(s);
    let steps = vec![(all.said.clone(), format!("{}, and the price is for {} of them", show.text(&all.v, &all.u), num(&n.v))), (n.said.clone(), format!("{} × {} = {}", num(&n.v), num(&p.v), show.text(&v, &money)))];
    out(v, money, if sold { "Money for them" } else { "Altogether" }, steps)
}
fn unit_of(f: &Fact) -> bool { f.is_amount() && !f.asks && f.link.is_none() && f.rel == 0 && thing(&f.u).is_some() && !f.out_of }
/// Bought for so much and sold for so much
fn profit(s: &Story) -> Option<Out> {
    let show = Show(s);
    let (a, b, n) = match &s.facts[..] { [a, b] => (a, b, None), [a, b, n] if n.asks && n.is_amount() && thing(&n.u).is_some_and(|n| a.label.iter().any(|l| l == n)) => (a, b, Some(n)), _ => return None };
    let coin = |f: &Fact, v: &str| f.is_amount() && f.u == one("$") && f.link.is_none() && f.soft.is_none() && f.rel == 0 && f.verb == v;
    if !coin(a, "buy") || !coin(b, "sell") || !s.ask.has("profit gain loss earn make made lose lost") { return None }
    let d = &b.v - &a.v;
    if d.is_neg() != s.ask.has("loss lose lost") && !d.is_zero() { return None }
    let mut steps = vec![(format!("{}; {}", a.said, b.said), format!("{} − {} = {}", num(&b.v), num(&a.v), show.text(&d, &a.u)))];
    let title = if d.is_neg() { "Loss" } else { "Profit" };
    if let Some(n) = n { let v = &d.abs() * &n.v; steps.push((n.said.clone(), format!("{} × {} = {}", num(&n.v), num(&d.abs()), show.text(&v, &a.u)))); return (s.ask.noun.is_none()).then(|| out(v, a.u.clone(), title, steps)).flatten() }
    if s.ask.noun.as_deref() != Some("percent") { return out(d.abs(), a.u.clone(), title, steps) }
    let v = &d.abs() / &a.v;
    steps.push(("Percent of what was paid".into(), format!("{} / {} = {}", num(&d.abs()), num(&a.v), num(&v))));
    out(v, one("%"), title, steps)
}
/// 80 % full with 48 passengers: the 48 are the 80 %
fn full(s: &Story) -> Option<Out> {
    let [x, y] = &s.facts[..] else { return None };
    let (a, p) = if y.kind == Kind::Share { (x, y) } else { (y, x) };
    if p.kind != Kind::Share || !p.has("full") || a.part != p.part || !a.is_amount() || a.rel != 0 || a.link.is_some() || !(s.ask.has("hold capacity fit") || s.ask.u.as_ref() == Some(&one("seat"))) || s.ask.has("empty free") { return None }
    let v = &a.v / &p.v;
    let show = Show(s);
    let u = if thing(&a.u).is_some() { s.ask.u.clone().filter(|u| thing(u).is_some())? } else { a.u.clone() };
    if thing(&u).is_some() && !v.is_int() { return None }
    let steps = vec![(a.said.clone(), format!("{} / {} = {}", show.text(&a.v, &a.u), num(&p.v), num(&v)))];
    out(v, u, "Altogether", steps)
}
/// 14 of 20 won, and the rest lost
fn rest(s: &Story) -> Option<Out> {
    let [a, b, ..] = &s.facts[..] else { return None };
    // Of 32 pupils 3/8 come by bike, and the others walk
    if let ([a, b, c], true) = (&s.facts[..], !s.ask.not) {
        let walks = s.ask.words.iter().any(|w| super::parse::verb(w) == Some(c.verb)) && c.verb != "be" && c.verb != b.verb || s.ask.has("others rest");
        if walks && a.is_amount() && a.link.is_none() && thing(&a.u).is_some() && b.kind == Kind::Share && b.rel == 0 && c.kind == Kind::Share && c.v.is_one() && !s.facts.iter().any(|f| f.asks) && b.v < c.v {
            let v = &a.v * &(&c.v - &b.v);
            return out(v.clone(), a.u.clone(), "The others", vec![(format!("{}; {}", a.said, c.said), format!("{} × (1 − {}) = {}", num(&a.v), num(&b.v), num(&v)))]);
        }
    }
    let more = &s.facts[2..];
    if !a.out_of || a.part != b.part || more.len() > 1 || more.iter().any(|f| f.kind != Kind::Share || !f.v.is_one()) || s.facts.iter().any(|f| f.asks) || s.ask.noun.as_deref().is_some_and(|n| is(n, "percent share")) { return None }
    let same = |f: &Fact| s.ask.words.iter().any(|w| super::parse::verb(w) == Some(f.verb)) && f.verb != "be" || f.label.iter().any(|l| s.ask.label.contains(l) && !b.u.contains_key(l));
    let others = s.ask.not && same(a) || s.ask.has("left other others rest otherwise missing") || more.iter().any(same) && !same(a);
    if !others { return None }
    let v = &b.v - &a.v;
    let steps = vec![(a.said.clone(), format!("{} − {} = {}", num(&b.v), num(&a.v), num(&v)))];
    out(v, b.u.clone(), "The others", steps)
}
/// 240 euros for 8 days: how much each day
fn pace(s: &Story) -> Option<Out> {
    let show = Show(s);
    let [x, t, d] = &s.facts[..] else { return None };
    let time = |f: &Fact| unit(f, "s") || unit(f, "month");
    if !x.is_amount() || x.link.is_some() || x.rel != 0 || time(x) || !time(t) || t.asks || !d.asks || d.u != t.u || !d.unit.as_ref().is_some_and(|u| u.size == d.v) || t.near[0].first().is_none_or(|w| !is(w, "in for within over")) || s.ask.u.as_ref() != Some(&x.u) || !s.ask.has("each every per day week month hour a") { return None }
    let v = &(&x.v / &t.v) * &d.v;
    let steps = vec![(x.said.clone(), show.text(&x.v, &x.u)), (t.said.clone(), format!("{} / {} = {}", show.text(&x.v, &x.u), num(&(&t.v / &d.v)), show.text(&v, &x.u)))];
    out(v, x.u.clone(), "Each time", steps)
}
/// From 35 to 62: nothing else is asked
fn gap(s: &Story) -> Option<Out> {
    let [f] = &s.facts[..] else { return None };
    if !f.gap || f.link.is_some() || s.ask.u.as_ref() != Some(&f.u) || !s.ask.has("much many far") { return None }
    out(f.v.clone(), f.u.clone(), "The difference", vec![(f.said.clone(), Show(s).text(&f.v, &f.u))])
}
/// How much taller is Tom
fn differ(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let plain = |f: &Fact| f.is_amount() && f.link.is_none() && f.rel == 0 && f.sign == 0 && !f.asks && (!f.label.is_empty() || f.has("today now")) && !f.out_of;
    let up = s.ask.has("more taller older longer heavier higher bigger larger warmer faster wider deeper dearer");
    if !plain(a) || !plain(b) || a.u != b.u || a.u.is_empty() || a.verb != b.verb || !(up || s.ask.has("less fewer shorter younger lighter lower smaller colder cheaper cooler")) || !s.ask.has("much many") || s.ask.has("need needs percent times") { return None }
    // The one that is asked for by name has to be the larger one, or the smaller one
    let named = |f: &Fact| s.ask.words.iter().position(|w| f.label.iter().any(|l| l == w));
    let first = match (named(a), named(b)) { (Some(x), Some(y)) if x != y => if x < y { a } else { b }, (Some(_), None) => a, (None, Some(_)) => b, (None, None) if s.ask.has("it") && b.has("today now") && a.verb == "be" => b, _ => return None };
    let other = if std::ptr::eq(first, a) { b } else { a };
    let v = if up { &first.v - &other.v } else { &other.v - &first.v };
    if v.is_neg() || v.is_zero() { return None }
    let show = Show(s);
    let of = |v: &Rat| num(&show.pair(v, &a.u, false).0);
    let steps = vec![(format!("{}; {}", a.said, b.said), format!("{} − {} = {}", of(&(if up { &first.v } else { &other.v }).clone()), of(&(if up { &other.v } else { &first.v }).clone()), show.text(&v, &a.u)))];
    out(v, a.u.clone(), "The difference", steps)
}
/// 5 years, and the uncle is 7 times as old: how much older he is
fn times_more(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let up = s.ask.has("much") && s.ask.has("older taller longer heavier higher bigger larger faster wider deeper dearer") || s.ask.says("how many more");
    let named = |f: &Fact| s.ask.words.iter().position(|w| f.label.contains(w));
    if !up || !a.is_amount() || a.asks || a.link.is_some() || a.rel != 0 || a.sign != 0 || a.u.is_empty() || b.kind != Kind::Times || b.rel != 0 || b.asks || b.sign != 0 || a.verb != b.verb || b.v <= Rat::one() || s.ask.has("need needs percent times together") { return None }
    if !b.than.is_empty() && !b.than.iter().any(|t| a.label.contains(t)) { return None }
    match (named(a), named(b)) { (None, Some(_)) => {} (Some(x), Some(y)) if y < x => {} _ => return None }
    let show = Show(s);
    let (x, v) = (&a.v * &b.v, &a.v * &(&b.v - &Rat::one()));
    let of = |v: &Rat| num(&show.pair(v, &a.u, false).0);
    let steps = vec![(a.said.clone(), show.text(&a.v, &a.u)), (b.said.clone(), format!("{} × {} = {}", num(&b.v), of(&a.v), show.text(&x, &a.u))), (String::new(), format!("{} − {} = {}", of(&x), of(&a.v), show.text(&v, &a.u)))];
    out(v, a.u.clone(), "The difference", steps)
}
/// 3 strokes in 6 seconds: from the first to the last there are two waits, and not three
fn strikes(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    const RINGS: &str = "strike strikes struck chime chimes chimed toll tolls tolled";
    let (t, u) = a.link.as_ref()?;
    let one = Rat::one();
    if !a.has(RINGS) || !(b.has(RINGS) || s.ask.has(RINGS)) || a.u != super::lex::one("time") || *u != super::lex::one("s") || !b.asks || !(b.kind == Kind::Times || b.u == a.u) || b.link.is_some() || a.v <= one || b.v <= one || !a.v.is_int() || !b.v.is_int() || s.ask.u.as_ref() != Some(u) { return None }
    let show = Show(s);
    let (n, m) = (&a.v - &one, &b.v - &one);
    let wait = t / &n;
    let v = &wait * &m;
    let steps = vec![(a.said.clone(), format!("{} waits between the strokes, {} / {} = {} each", num(&n), show.text(t, u), num(&n), show.text(&wait, u))), (b.said.clone(), format!("{} waits, {} × {} = {}", num(&m), num(&m), show.text(&wait, u), show.text(&v, u)))];
    Some(Out { notes: vec!["The time was counted from the first stroke to the last one.".into()], ..out(v, u.clone(), "Time", steps)? })
}
/// 18 learn French, 15 Spanish and 6 both
fn overlap(s: &Story) -> Option<Out> {
    let [n, a, b, both] = &s.facts[..] else { return None };
    let plain = |f: &Fact| f.is_amount() && f.link.is_none() && f.rel == 0 && !f.asks && (f.u.is_empty() || f.u == n.u);
    if !both.has("both") || a.has("both") || b.has("both") || n.has("both") || a.has("only") || b.has("only") || ![n, a, b, both].iter().all(|f| plain(f)) || thing(&n.u).is_none() || a.v > n.v || b.v > n.v || both.v > a.v || both.v > b.v { return None }
    let some = &(&a.v + &b.v) - &both.v;
    if some > n.v { return None }
    let mut steps = vec![("Whoever is in both was counted twice".to_string(), format!("{} + {} − {} = {}", num(&a.v), num(&b.v), num(&both.v), num(&some)))];
    if s.ask.has("neither none no not") {
        let v = &n.v - &some;
        steps.push((n.said.clone(), format!("{} − {} = {}", num(&n.v), num(&some), num(&v))));
        return out(v, n.u.clone(), "Neither", steps);
    }
    if s.ask.says("at least one") || s.ask.has("either or") { return out(some, n.u.clone(), "At least one", steps) }
    None
}
/// 30 % off, and how much is saved; 80 euros after a cut of 20 %, and how much the cut was
fn saved(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let (a, b) = if a.is_amount() { (a, b) } else { (b, a) };
    let asked = super::solve::moves(&s.ask).or_else(|| s.ask.has("discount").then_some(-1))?;
    if !a.is_amount() || a.link.is_some() || a.asks || a.rel != 0 || a.u.is_empty() || thing(&a.u).is_some_and(|n| n != "$") || b.kind != Kind::Share || b.asks || b.per.is_some() || s.ask.noun.as_deref().is_some_and(|n| is(n, "percent share")) || s.ask.u.as_ref().is_some_and(|u| *u != a.u) { return None }
    let up = match super::solve::way(b) { (true, false) => 1, (false, true) => -1, _ if b.sign != 0 && !b.has("get") => b.sign, _ => return None };
    if asked != 0 && asked != up { return None }
    // "It costs 340 euros. It was reduced by 15 %": is that the price before it or after it?
    if a.has("costs is") && !a.has("now") && b.part != a.part && b.has("was has had been were") { return None }
    let show = Show(s);
    // Is the amount what it was before, or what it is after?
    let after = b.has("after") && b.part == a.part && b.near[0].iter().any(|w| w == "after") || a.has("now") || a.near[0].first().is_some_and(|w| w == "to");
    let before = !after && a.part < b.part && !b.has("after");
    let first = s.facts[0].is_amount() && b.near[0].first().is_some_and(|w| w == "by");
    let before = before || !after && a.part == b.part && (b.rel != 0 || first) && !b.has("after");
    let k = &Rat::one() + &(&b.v * &Rat::from(up as i64));
    if before == after || k.is_zero() || k.is_neg() || super::solve::once(&s.facts, &s.ask) && before { return None }
    let title = if asked == -1 && s.ask.has("save saved saving savings") { "Saved" } else { "The difference" };
    if before { let v = &a.v * &b.v; return out(v.clone(), a.u.clone(), title, vec![(format!("{}; {}", a.said, b.said), format!("{} × {} = {}", num(&b.v), show.text(&a.v, &a.u), show.text(&v, &a.u)))]) }
    let old = &a.v / &k;
    let v = &old * &b.v;
    out(v.clone(), a.u.clone(), title, vec![(format!("{}; {}", a.said, b.said), format!("before it was {} / {} = {}", show.text(&a.v, &a.u), num(&k), show.text(&old, &a.u))), (String::new(), format!("{} × {} = {}", num(&b.v), show.text(&old, &a.u), show.text(&v, &a.u)))])
}
/// A post every 2.5 m: one more than there are gaps, if both ends have one
fn posts(s: &Story) -> Option<Out> {
    let n = s.ask.u.as_ref().and_then(thing)?;
    let f: Vec<&Fact> = s.facts.iter().filter(|f| !(f.v.is_one() && f.unit.is_none())).collect();
    let [a, b] = f[..] else { return None };
    let every = |f: &Fact| f.near[0].first().is_some_and(|w| w == "every") && f.is_amount() && unit(f, "m") && f.link.is_none();
    let (gap, all) = if every(a) { (a, b) } else if every(b) { (b, a) } else { return None };
    if !is(n, "post tree pole lamp lantern light plant bush pillar stake flag marker sign") || !unit(all, "m") || all.link.is_some() || every(all) { return None }
    let k = &all.v / &gap.v;
    if !k.is_int() { return None }
    let show = Show(s);
    let mut steps = vec![(format!("{}; {}", gap.said, all.said), format!("{} / {} = {} gaps", show.text(&all.v, &all.u), show.text(&gap.v, &gap.u), num(&k)))];
    if told(s, "around circle circular square round pond lake") { return out(k, one(n), "Around it", steps) }
    let v = &k + &Rat::one();
    steps.push(("With one at each end".into(), format!("{} + 1 = {}", num(&k), num(&v))));
    let sure = told(s, "end ends start beginning starting");
    let notes = if sure { vec![] } else { vec![format!("This is with one at both ends. Without the last one, or around a closed line, there are {}.", num(&k))] };
    Some(Out { notes, ..out(v, one(n), "With both ends", steps)? })
}
/// It rises by 3.5 % to 2587.50, or was sold for 5 % more than somebody paid: what the share was taken of
fn basis(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let (a, b) = if a.is_amount() { (a, b) } else { (b, a) };
    if !a.is_amount() || a.asks || a.link.is_some() || a.u.is_empty() || b.kind != Kind::Share || b.per.is_some() || b.asks { return None }
    let to = a.near[0].first().is_some_and(|w| w == "to") && a.part == b.part && b.near[0].first().is_some_and(|w| w == "by");
    let same = |f: &Fact| f.words.iter().skip_while(|w| *w != "than").any(|w| super::parse::verb(w).is_some_and(|v| v != "be" && s.ask.words.iter().any(|a| super::parse::verb(a) == Some(v))));
    let than = b.has("than") && b.rel != 0 && b.verb != a.verb && same(b);
    let before = s.ask.has("before original originally earlier previously") || s.ask.says("at first");
    let way = if than { b.rel } else if to && before { if is(b.verb, "fall drop sink decrease shrink reduce go") && !b.has("up") { -1 } else if is(b.verb, "rise increase grow climb raise go") { 1 } else { return None } } else { return None };
    let x = &Rat::one() + &(&b.v * &Rat::from(way as i64));
    if x.is_zero() || x.is_neg() { return None }
    let v = &a.v / &x;
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Before", vec![(format!("{}; {}", a.said, b.said), format!("{} / {} = {}", show.text(&a.v, &a.u), num(&x), show.text(&v, &a.u)))])
}
/// The sum or the product of two numbers and one of them
fn other(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let two = a.link.as_ref().is_some_and(|l| l.0 == Rat::from(2) && l.1 == one("number"));
    if !two || !a.u.is_empty() || !b.u.is_empty() || !b.is_amount() || b.rel != 0 || b.link.is_some() || !s.ask.has("other second") || !(b.has("one") || b.has("first")) { return None }
    let (v, sign) = if a.has("sum") { (&a.v - &b.v, "−") } else if a.has("product") && !b.v.is_zero() { (&a.v / &b.v, "/") } else { return None };
    out(v.clone(), Units::new(), "The other", vec![(format!("{}; {}", a.said, b.said), format!("{} {sign} {} = {}", num(&a.v), num(&b.v), num(&v)))])
}
/// One comes every 12 minutes and the other every 18: when both come together again
fn again(s: &Story) -> Option<Out> {
    let f = &s.facts;
    if f.len() < 2 || !(s.ask.has("together") || s.ask.says("same time")) || !(s.ask.has("again next") || told(s, "same")) || !f.iter().all(|x| x.is_amount() && !x.asks && x.link.is_none() && x.u == f[0].u && x.v.is_int() && x.near[0].first().is_some_and(|w| w == "every")) || f[0].u != one("s") { return None }
    let gcd = |mut a: Rat, mut b: Rat| { while !b.is_zero() { let r = &a - &(&b * &Rat::from((&a / &b).floor())); (a, b) = (b, r); } a };
    let v = f.iter().skip(1).fold(f[0].v.clone(), |x, y| &(&x * &y.v) / &gcd(x.clone(), y.v.clone()));
    let show = Show(s);
    let steps = f.iter().map(|x| (x.said.clone(), format!("{} = {} × {}", show.text(&v, &x.u), num(&(&v / &x.v)), show.text(&x.v, &x.u)))).collect();
    out(v, one("s"), "After", steps)
}
