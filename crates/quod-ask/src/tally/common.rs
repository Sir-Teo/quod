//! Ways of working for stories that everybody meets: a first hour and further ones, what is missing, a share in a ratio, an empty
//! box on the scales. Each looks at what the numbers are and not at the names of things.
use super::lex::{is, one, join, Units};
use super::parse::{Fact, Kind, Story};
use super::solve::{num, thing, Out, Show};
use quod_num::Rat;

type Steps = Vec<(String, String)>;
pub const WAYS: &[(&str, fn(&Story) -> Option<Out>)] = &[("further", further), ("missing", missing), ("to come", to_come), ("spent", spent), ("ratio", ratio), ("born", born), ("speed", speed), ("cheaper by", saving), ("week", week), ("lasts", lasts), ("out of", out_of), ("basket", basket), ("break even", even), ("tare", tare), ("lawn", lawn), ("two parts", parts), ("trips", trips), ("crew", crew), ("fewer", fewer), ("offer", offer), ("catch up", catch_up), ("absent", absent), ("per one", per_one), ("packs", packs), ("bought", bought), ("deed", deed), ("votes", votes), ("commission", commission), ("late", late), ("margin", margin), ("every so often", nth), ("lengths", lengths), ("before", before), ("path", path), ("still to pay", still), ("third piece", third), ("of them", of_them), ("times", times), ("ago", ago), ("pile", pile), ("both kinds", both_kinds), ("whole box", whole_box), ("fewer than", other_way), ("part asked", part_asked), ("shift", shift), ("trade", trade), ("window", window), ("second", second), ("gap", gap), ("rest of", rest_of), ("clocked", clocked), ("laps", laps), ("today", today), ("room for", room_for), ("part of pay", part_of_pay), ("whole number", whole_number), ("daily", daily)];

fn out(v: Rat, u: Units, title: &str, steps: Steps) -> Option<Out> {
    (!v.is_neg() && !v.is_zero()).then(|| Out { v, u, title: title.into(), steps, notes: vec![], round: 0 })
}
fn plain(f: &Fact) -> bool { f.is_amount() && f.link.is_none() && f.rel == 0 }
fn money(f: &Fact) -> bool { plain(f) && f.u == one("$") }
fn time(f: &Fact) -> bool { plain(f) && (f.u == one("s") || f.u == one("month")) }
fn both(a: &Fact, b: &Fact) -> String { if a.said == b.said { a.said.clone() } else { format!("{}; {}", a.said, b.said) } }
fn shares(a: &Fact, l: &[String]) -> bool { a.label.iter().chain(&a.of).chain(a.link.iter().flat_map(|l| l.1.keys())).any(|x| l.contains(x)) }

/// 2 euros for the first hour and 1.50 for every further one
fn further(s: &Story) -> Option<Out> {
    let [a, b, n] = &s.facts[..] else { return None };
    if !money(a) || !a.has("first") || a.has("second") || !b.said.split(' ').any(|w| is(w, "further additional extra next more following other")) || !n.asks || !n.is_amount() || n.link.is_some() || b.rel != 0 || b.kind != Kind::Amount || b.link.is_some() || s.ask.u.as_ref() != Some(&one("$")) { return None }
    let key = b.u.iter().find(|x| *x.1 == -1)?.0.clone();
    let k = if n.u.contains_key(&key) && key != "s" { n.v.clone() } else { let x = n.unit.as_ref().filter(|x| key == "s" || x.name.starts_with(key.as_str()))?; &n.v / &x.size };
    let each = if key == "s" { &b.v * &b.per.as_ref()?.size } else { b.v.clone() };
    if b.u.get("$") != Some(&1) || !k.is_int() || k <= Rat::one() { return None }
    let rest = &k - &Rat::one();
    let v = &a.v + &(&each * &rest);
    let show = Show(s);
    out(v.clone(), one("$"), "Altogether", vec![(a.said.clone(), show.text(&a.v, &a.u)), (b.said.clone(), format!("{} × {} = {}", num(&rest), show.text(&each, &a.u), show.text(&(&each * &rest), &a.u))), (String::new(), show.text(&v, &a.u))])
}
/// What is there is not enough for what it costs
fn missing(s: &Story) -> Option<Out> {
    if !s.ask.has("missing short lack lacks lacking") || s.ask.has("many") || s.facts.len() < 2 || s.facts.len() > 5 || !s.facts.iter().all(|f| money(f) && !f.asks && f.soft.is_none() || f.soft.is_some() && money(f)) { return None }
    let (need, have): (Vec<&Fact>, Vec<&Fact>) = s.facts.iter().partition(|f| f.verb == "cost");
    if need.is_empty() || have.is_empty() || !have.iter().all(|f| is(f.verb, "be save earn get") && f.sign >= 0) { return None }
    let sum = |l: &[&Fact]| l.iter().fold(Rat::zero(), |x, f| &x + &f.v);
    let (n, h) = (sum(&need), sum(&have));
    let show = Show(s);
    let line = |l: &[&Fact], t: &Rat| (l.iter().map(|f| f.said.clone()).collect::<Vec<_>>().join("; "), if l.len() > 1 { format!("{} = {}", l.iter().map(|f| num(&f.v)).collect::<Vec<_>>().join(" + "), show.text(t, &one("$"))) } else { show.text(t, &one("$")) });
    let v = &n - &h;
    out(v.clone(), one("$"), "Missing", vec![line(&need, &n), line(&have, &h), (String::new(), format!("{} − {} = {}", num(&n), num(&h), num(&v)))])
}
/// 350 are ordered, 120 arrive on Monday and 95 on Tuesday: what has arrived is a part of what was ordered
fn to_come(s: &Story) -> Option<Out> {
    let (a, came) = s.facts.split_first()?;
    if !s.ask.has("missing") || !s.ask.has("many") || !plain(a) || thing(&a.u).is_none() || a.asks || !is(a.verb, "order expect need") || came.is_empty() || came.len() > 5 { return None }
    if !came.iter().all(|f| plain(f) && !f.asks && f.line > a.line && is(f.verb, "arrive come") && (f.u.is_empty() || f.u == a.u)) || s.ask.u.as_ref().is_some_and(|u| *u != a.u && !u.is_empty()) { return None }
    let all = came.iter().fold(Rat::zero(), |x, f| &x + &f.v);
    let v = &a.v - &all;
    let show = Show(s);
    let mut said: Vec<String> = vec![];
    came.iter().for_each(|f| if !said.contains(&f.said) { said.push(f.said.clone()) });
    let sum = came.iter().map(|f| num(&f.v)).collect::<Vec<_>>().join(" + ");
    out(v.clone(), a.u.clone(), "Missing", vec![(a.said.clone(), show.text(&a.v, &a.u)), (said.join("; "), if came.len() > 1 { format!("{sum} = {}", num(&all)) } else { sum }), (String::new(), format!("{} − {} = {}", num(&a.v), num(&all), show.text(&v, &a.u)))])
}
/// He had 85 and has 46.50 left: the rest is what was spent, eaten or given away
fn spent(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let left = |f: &Fact| f.verb == "be" && f.has("left") && f.near[1].iter().take(3).any(|w| w == "left");
    if !plain(a) || !plain(b) || a.asks || b.asks || !left(b) || left(a) || a.sign < 0 || a.u != b.u && !b.u.is_empty() || s.ask.has("left percent percentage") || !s.ask.has("much many what") { return None }
    let gone = s.ask.words.iter().filter_map(|w| super::parse::verb(w)).find(|v| is(v, "cost spend pay eat lose give use sell drink buy break throw read"))?;
    if is(gone, "cost pay buy") && a.u != one("$") || s.ask.u.as_ref().is_some_and(|u| *u != a.u) || s.ask.has("each every per") { return None }
    let v = &a.v - &b.v;
    let show = Show(s);
    out(v.clone(), a.u.clone(), "The difference", vec![(both(a, b), format!("{} − {} = {}", show.text(&a.v, &a.u), num(&b.v), show.text(&v, &a.u)))])
}
/// 90 euros in the ratio 4 to 5
fn ratio(s: &Story) -> Option<Out> {
    let f: Vec<&Fact> = s.facts.iter().filter(|f| !f.asks).collect();
    let [a, p, q] = f[..] else { return None };
    if !p.has("ratio") || !a.is_amount() || a.u.is_empty() || p.said != q.said || !p.u.is_empty() || !q.u.is_empty() || !p.is_amount() || !q.is_amount() { return None }
    let most = s.ask.has("older elder bigger larger more greater longer taller");
    if most == s.ask.has("younger smaller less shorter") || p.v == q.v { return None }
    let x = if (p.v > q.v) == most { &p.v } else { &q.v };
    let all = &p.v + &q.v;
    let v = &(&a.v / &all) * x;
    let show = Show(s);
    let mut o = out(v.clone(), a.u.clone(), "This part", vec![(a.said.clone(), format!("{} / ({} + {}) × {} = {}", show.text(&a.v, &a.u), num(&p.v), num(&q.v), num(x), show.text(&v, &a.u)))])?;
    o.notes.push(format!("The {} part is {}.", if most { "larger" } else { "smaller" }, num(x)));
    Some(o)
}
/// How old her mother was when she was born: as many years as lie between them
fn born(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    if !s.ask.has("born birth") || !s.ask.has("old age") || !plain(a) || a.u != one("month") || !shares(b, &s.ask.label) || !shares(a, &s.ask.label) || a.label.iter().any(|x| b.label.contains(x)) { return None }
    let show = Show(s);
    let (v, how) = match b.kind {
        Kind::Times if b.v > Rat::one() => { let o = &a.v * &b.v; (&o - &a.v, format!("{} × {} − {}", num(&b.v), num(&(&a.v / &Rat::from(12))), num(&(&a.v / &Rat::from(12))))) }
        Kind::Amount if b.u == a.u && b.rel == 0 && b.v > a.v && b.link.is_none() => (&b.v - &a.v, format!("{} − {}", show.text(&b.v, &b.u), show.text(&a.v, &a.u))),
        _ => return None,
    };
    out(v.clone(), a.u.clone(), "Age", vec![(both(a, b), format!("{how} = {}", show.text(&v, &a.u)))])
}
/// 12 seconds for 100 m
fn speed(s: &Story) -> Option<Out> {
    let u = join(&one("m"), &one("s"), -1);
    if s.ask.u.as_ref() != Some(&u) || !(s.ask.has("speed") || s.ask.has("fast")) { return None }
    let f: Vec<&Fact> = s.facts.iter().filter(|f| !f.asks).collect();
    let show = Show(s);
    let (way, t, how) = match f[..] {
        [f] if f.is_amount() => match (&f.link, &f.u) {
            (Some((d, w)), v) if *v == one("s") && *w == one("m") => (d.clone(), f.v.clone(), format!("{} / {}", show.text(d, w), show.text(&f.v, v))),
            _ => return None,
        },
        // 40 lengths of 25 m in 20 minutes
        [n, f] if n.is_amount() && thing(&n.u).is_some() && f.u == one("m") && n.said == f.said => { let (t, w) = f.link.as_ref()?; if *w != one("s") { return None } (&n.v * &f.v, t.clone(), format!("{} × {} / {}", num(&n.v), show.text(&f.v, &f.u), show.text(t, w))) }
        _ => return None,
    };
    let v = &way / &t;
    out(v.clone(), u.clone(), "Speed", vec![(f[0].said.clone(), format!("{how} = {}", show.text(&v, &u)))])
}
/// 4.50 each, or 12 for 43.20: so much less for each
fn saving(s: &Story) -> Option<Out> {
    let [a, b, n] = &s.facts[..] else { return None };
    let (n1, u) = b.link.as_ref()?;
    if !s.ask.has("save saved") || !a.is_amount() || a.u != one("$") || b.u != a.u || a.link.is_some() || !n.asks || !n.v.is_one() || n.u != *u || a.has("discount off") || b.has("discount off") { return None }
    let each = &b.v / n1;
    let v = &a.v - &each;
    out(v.clone(), one("$"), "Saved for each", vec![(b.said.clone(), format!("{} / {} = {}", num(&b.v), num(n1), num(&each))), (a.said.clone(), format!("{} − {} = {}", num(&a.v), num(&each), num(&v)))])
}
/// 240 every day, and on Sunday twice as many
fn week(s: &Story) -> Option<Out> {
    let [a, b, w] = &s.facts[..] else { return None };
    let day = Rat::from(86400);
    let n = if b.label.iter().any(|l| is(l, "monday tuesday wednesday thursday friday saturday sunday")) { 1 } else if b.label.iter().any(|l| is(l, "weekend weekends")) { 2 } else { return None };
    if a.kind != Kind::Amount || a.u.get("s") != Some(&-1) || a.u.len() != 2 || a.per.as_ref().is_none_or(|p| p.size != day) || a.link.is_some() || b.kind != Kind::Times || b.label.len() > 2 || !w.asks || w.v != &day * &Rat::from(7) || w.u != one("s") { return None }
    let u = join(&a.u, &one("s"), 1);
    if s.ask.u.as_ref() != Some(&u) { return None }
    let x = &a.v * &day;
    let (few, many) = (&x * &Rat::from(7 - n), &(&x * &b.v) * &Rat::from(n));
    let v = &few + &many;
    out(v.clone(), u, "Altogether", vec![(a.said.clone(), format!("{} × {} = {}", 7 - n, num(&x), num(&few))), (b.said.clone(), format!("{} × {} × {} = {}", n, num(&b.v), num(&x), num(&many))), (String::new(), format!("{} + {} = {}", num(&few), num(&many), num(&v)))])
}
/// 8 % an hour, and so 100 % for so many hours; from 90 % to 60 % in 2 hours, and then on to nothing
fn lasts(s: &Story) -> Option<Out> {
    if s.ask.u.as_ref() != Some(&one("s")) { return None }
    let show = Show(s);
    match &s.facts[..] {
        [p] if p.kind == Kind::Share && p.rel == 0 && p.sign < 0 && s.ask.has("full last") && !p.has("rest remaining left") => {
            let per = p.per.as_ref().filter(|p| p.u == one("s"))?;
            let v = &per.size / &p.v;
            out(v.clone(), one("s"), "Time", vec![(p.said.clone(), format!("100 / {} × {} = {}", num(&(&p.v * &Rat::from(100))), show.text(&per.size, &per.u), show.text(&v, &per.u)))])
        }
        [p, q, t, r] if [p, q, r].iter().all(|f| f.kind == Kind::Share && f.rel == 0) && time(t) && p.said == t.said && q.said == t.said && p.v > q.v && r.asks && s.ask.has("empty") => {
            let v = &(&t.v * &r.v) / &(&p.v - &q.v);
            let h = |x: &Rat| num(&(x * &Rat::from(100)));
            out(v.clone(), t.u.clone(), "Time", vec![(p.said.clone(), format!("{} % in {}", h(&(&p.v - &q.v)), show.text(&t.v, &t.u))), (r.said.clone(), format!("{} / {} × {} = {}", h(&r.v), h(&(&p.v - &q.v)), show.text(&t.v, &t.u), show.text(&v, &t.u)))])
        }
        _ => None,
    }
}
/// 21 right out of 25
fn out_of(s: &Story) -> Option<Out> {
    let [f] = &s.facts[..] else { return None };
    let share = s.ask.noun.as_deref() == Some("share");
    let (n, _) = f.link.as_ref()?;
    if s.ask.noun.as_deref() != Some("percent") && !share || !f.is_amount() || !f.v.is_int() || f.v > *n || !(f.said.to_lowercase().starts_with("out of") || f.said.to_lowercase().starts_with("of ")) || !s.ask.words.iter().any(|w| f.words.contains(w) && !super::parse::small(w)) || s.ask.has("wrong not other rest") && !f.has("wrong") { return None }
    let v = &f.v / n;
    out(v.clone(), if share { Units::new() } else { one("%") }, "Share", vec![(f.said.clone(), format!("{} / {} = {}", num(&f.v), num(n), num(&v)))])
}
/// 3 kg of oranges and 2 kg of bananas for 12.10, and what the oranges cost: the rest is for the bananas
fn basket(s: &Story) -> Option<Out> {
    let [a, b, c, d] = &s.facts[..] else { return None };
    let (n, u) = b.link.as_ref()?;
    if !plain(a) || !b.is_amount() || b.u != one("$") || a.line != b.line || !c.is_amount() || c.u != b.u || c.asks || c.link.as_ref().is_some_and(|l| !l.0.is_one()) || !d.asks || !d.v.is_one() || s.ask.u.as_ref() != Some(&b.u) || n.is_zero() { return None }
    let same = a.u == *u || thing(&a.u).is_some() && thing(u).is_some();
    // One price is that of the first, and the other is asked for
    if !same || !shares(c, &a.label) || shares(c, &b.of) || !shares(b, &s.ask.label) || shares(a, &s.ask.label) { return None }
    let first = &a.v * &c.v;
    let rest = &b.v - &first;
    let v = &rest / n;
    let show = Show(s);
    out(v.clone(), b.u.clone(), "Each", vec![(c.said.clone(), format!("{} × {} = {}", num(&a.v), show.text(&c.v, &c.u), show.text(&first, &c.u))), (both(a, b), format!("{} − {} = {}", num(&b.v), num(&first), num(&rest))), (String::new(), format!("{} / {} = {}", num(&rest), num(n), show.text(&v, &b.u)))])
}
/// From how many rides on a day ticket is cheaper
fn even(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    if !a.is_amount() || !b.is_amount() || a.u != one("$") || b.u != a.u || a.link.is_some() || b.link.is_some() || a.asks || b.asks || !s.ask.has("cheaper pays worthwhile") || !s.ask.has("many") || !s.ask.has("from after on") { return None }
    // What is asked about is the one that is paid once
    let own = |f: &Fact, g: &Fact| f.label.iter().any(|l| s.ask.label.contains(l) && !g.label.contains(l));
    let (once, each) = match (own(a, b), own(b, a)) { (false, true) => (b, a), (true, false) => (a, b), _ => return None };
    let u = s.ask.u.clone().filter(|u| thing(u).is_some())?;
    if once.v <= each.v { return None }
    let q = &once.v / &each.v;
    let v = &Rat::from(q.floor()) + &Rat::one();
    let last = &v - &Rat::one();
    out(v.clone(), u, "From", vec![(each.said.clone(), format!("{} × {} = {}", num(&last), num(&each.v), num(&(&last * &each.v)))), (once.said.clone(), format!("{} × {} = {}, which is more than {}", num(&v), num(&each.v), num(&(&v * &each.v)), num(&once.v)))])
}
/// A box with 12 pens and the empty box on the scales; a bucket that is full, and half full
fn tare(s: &Story) -> Option<Out> {
    let kg = one("kg");
    let show = Show(s);
    let f = &s.facts;
    if s.ask.u.as_ref() != Some(&kg) || f.len() < 2 || !f.iter().any(|x| x.has("empty") || x.has("full")) { return None }
    match &f[..] {
        [a, b, n] if n.asks && n.v.is_one() && a.is_amount() && a.u == kg && plain(b) && b.u == kg && b.has("empty") && !a.has("empty") && b.v < a.v => {
            let (k, u) = a.link.as_ref().filter(|l| l.1 == n.u)?;
            let rest = &a.v - &b.v;
            let v = &rest / k;
            out(v.clone(), kg, "Each", vec![(both(a, b), format!("{} − {} = {}", show.text(&a.v, &a.u), show.text(&b.v, &b.u), show.text(&rest, &a.u))), (String::new(), format!("{} / {} = {}", show.text(&rest, &a.u), show.text(k, u), show.text(&v, &a.u)))])
        }
        [a, b] if plain(a) && plain(b) && a.u == kg && b.u == kg && s.ask.has("empty") && b.said.to_lowercase().contains("half full") && !a.said.to_lowercase().contains("half") && a.v > b.v => {
            let half = &a.v - &b.v;
            let v = &b.v - &half;
            out(v.clone(), kg, "Empty", vec![(both(a, b), format!("half of what is in it: {} − {} = {}", show.text(&a.v, &a.u), show.text(&b.v, &b.u), show.text(&half, &a.u))), (String::new(), format!("{} − {} = {}", show.text(&b.v, &b.u), show.text(&half, &a.u), show.text(&v, &a.u)))])
        }
        _ => None,
    }
}
/// A third of a garden of 20 m by 15 m
fn lawn(s: &Story) -> Option<Out> {
    let (a, p) = match &s.facts[..] { [a, p] => (a, p), _ => return None };
    let Kind::Shape(v) = &a.kind else { return None };
    let u = Units::from([("m".to_string(), 2)]);
    let [x, y] = &v[..] else { return None };
    if p.kind != Kind::Share || p.rel != 0 || p.sign != 0 || p.per.is_some() || s.ask.u.as_ref() != Some(&u) || a.soft.is_some() || !p.said.to_lowercase().contains(" of ") || s.ask.has("rest left remaining not") || !shares(p, &s.ask.label) || p.v >= Rat::one() { return None }
    let all = x * y;
    let v = &all * &p.v;
    let show = Show(s);
    out(v.clone(), u.clone(), "Area", vec![(a.said.clone(), format!("length × width = {}", show.text(&all, &u))), (p.said.clone(), format!("{} × {} = {}", num(&p.v), show.text(&all, &u), show.text(&v, &u)))])
}
/// Two pieces, and one is twice as long as the other, or 2 m longer
fn parts(s: &Story) -> Option<Out> {
    let [a, n, k] = &s.facts[..] else { return None };
    if !plain(a) || a.u.is_empty() || n.v != Rat::from(2) || !n.is_amount() || thing(&n.u).is_none() || n.asks || k.asks || !k.has("other") && !k.has("second") || k.link.is_some() || s.ask.has("both together") { return None }
    let long = s.ask.has("long longer large larger big bigger heavier") && !s.ask.has("short shorter small smaller lighter") && !(s.ask.words.iter().filter(|w| *w == "long").count() == 1 && s.ask.says("how long") && !s.ask.has("longer larger bigger heavier"));
    if long == s.ask.has("short shorter small smaller lighter") { return None }
    let show = Show(s);
    let (small, how) = match (&k.kind, k.rel) {
        (Kind::Times, 0) if k.v > Rat::one() => (&a.v / &(&k.v + &Rat::one()), format!("{} / ({} + 1)", show.text(&a.v, &a.u), num(&k.v))),
        (Kind::Amount, 1) if k.u == a.u && k.v < a.v => (&(&a.v - &k.v) / &Rat::from(2), format!("({} − {}) / 2", show.text(&a.v, &a.u), show.text(&k.v, &k.u))),
        _ => return None,
    };
    let v = if long { &a.v - &small } else { small.clone() };
    let mut st = vec![(both(a, k), format!("the short one: {how} = {}", show.text(&small, &a.u)))];
    if long { st.push((String::new(), format!("{} − {} = {}", show.text(&a.v, &a.u), show.text(&small, &a.u), show.text(&v, &a.u)))) }
    out(v, a.u.clone(), if long { "The longer one" } else { "The shorter one" }, st)
}
/// 14 people and a boat that takes 4
fn trips(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let n = s.ask.u.as_ref().and_then(thing).filter(|n| is(n, "trip crossing ride run journey tour round time"))?;
    if !a.is_amount() || !b.is_amount() || a.u != b.u || a.asks || b.asks || a.link.is_some() || b.link.is_some() || thing(&a.u).is_none() || !is(b.verb, "carry hold take transport fit load") || is(a.verb, "carry hold take transport") || !s.ask.has("need needed needs necessary must take takes") || b.v >= a.v { return None }
    let show = Show(s);
    let v = &a.v / &b.v;
    let mut o = out(v.clone(), one(n), "Trips", vec![(both(a, b), format!("{} / {} = {}", show.text(&a.v, &a.u), num(&b.v), num(&v)))])?;
    if n == "crossing" { o.notes.push("Only the ways over were counted, and not the way back of the empty boat.".into()) }
    o.round = 1;
    Some(o)
}
/// Twice as many hands need half the time
/// Eggs that boil do not share the work
const HANDS: &str = "nurse teacher mason carpenter plumber electrician cleaner cook tailor boy girl child volunteer neighbour neighbor colleague soldier sailor scout roofer miner excavator harvester mower bulldozer crane printer copier 3d-printer scanner";
fn crew(s: &Story) -> Option<Out> {
    let [a, t, b] = &s.facts[..] else { return None };
    if !plain(a) || !time(t) || !plain(b) || a.said != t.said || a.asks || t.asks || !b.asks || !thing(&a.u).is_some_and(|n| is(n, super::parse::CREW) || super::special::worker(&a.u) || is(n, HANDS)) || a.u != b.u || !is(t.verb, "need take build paint clean dig harvest mow plant repair load unload pick") || s.ask.u.as_ref() != Some(&t.u) { return None }
    let all = &a.v * &t.v;
    let v = &all / &b.v;
    let show = Show(s);
    let mut o = out(v.clone(), t.u.clone(), "Time", vec![(a.said.clone(), format!("{} × {} = {} for one alone", num(&a.v), show.text(&t.v, &t.u), show.text(&all, &t.u))), (b.said.clone(), format!("{} / {} = {}", show.text(&all, &t.u), num(&b.v), show.text(&v, &t.u)))])?;
    o.notes.push("Everybody is taken to work equally fast.".into());
    Some(o)
}
/// 1260 for 42 pupils, and two of them are ill: the others pay it
fn fewer(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let (n, u) = a.link.as_ref()?;
    if !a.is_amount() || a.u != one("$") || !plain(b) || b.u != *u || thing(u).is_none() || !b.has("ill sick absent away") || !s.ask.has("each everyone everybody") || !s.ask.has("others rest remaining other now") || b.v >= *n { return None }
    let k = n - &b.v;
    let v = &a.v / &k;
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Each", vec![(b.said.clone(), format!("{} − {} = {}", num(n), num(&b.v), show.text(&k, u))), (a.said.clone(), format!("{} / {} = {}", show.text(&a.v, &a.u), num(&k), show.text(&v, &a.u)))])
}
/// Three for the price of two
fn offer(s: &Story) -> Option<Out> {
    let t = |f: &Fact| f.said.to_lowercase().contains("for the price of");
    let (o, f): (Vec<&Fact>, Vec<&Fact>) = s.facts.iter().partition(|f| t(f));
    let ([n, m], [.., k]) = (&o[..], &f[..]) else { return None };
    let price: Vec<&&Fact> = f.iter().filter(|x| !x.asks && !(x.v.is_one() && f.len() > 2)).collect();
    let [p] = price[..] else { return None };
    if !k.asks || !k.v.is_int() || !n.v.is_int() || !m.v.is_int() || m.v >= n.v || f.len() > 3 || !p.is_amount() || p.u != one("$") || !is(p.verb, "cost be") || p.link.is_some() || s.ask.u.as_ref() != Some(&one("$")) || !is(k.verb, "cost pay") { return None }
    let full = Rat::from((&k.v / &n.v).floor());
    let paid = &(&full * &m.v) + &(&k.v - &(&full * &n.v));
    let v = &paid * &p.v;
    out(v.clone(), one("$"), "Price", vec![(n.said.clone(), format!("{} are paid for of {}", num(&paid), num(&k.v))), (p.said.clone(), format!("{} × {} = {}", num(&paid), num(&p.v), num(&v)))])
}
/// 210 pages in 6 days, and 80 are read after 2: so many a day from now on
fn catch_up(s: &Story) -> Option<Out> {
    let [a, b, c, d] = &s.facts[..] else { return None };
    let (days, u) = a.link.as_ref()?;
    if !a.is_amount() || thing(&a.u).is_none() && a.u != one("m") && a.u != one("$") || b.u != a.u || !plain(b) || !time(c) || c.u != *u || !d.asks || d.u != *u || !d.unit.as_ref().is_some_and(|x| x.size == d.v) || c.v >= *days || b.v >= a.v || !is(a.verb, "want need plan have must be") || s.ask.u.as_ref() != Some(&a.u) || !s.ask.has("now must still need needs has have") { return None }
    let (rest, left) = (&a.v - &b.v, &(days - &c.v) / &d.v);
    let v = &rest / &left;
    let show = Show(s);
    // So many pages a day may be a part of one, and stays as it is
    out(v.clone(), Units::new(), "Each time", vec![(both(a, b), format!("{} − {} = {}", show.text(&a.v, &a.u), num(&b.v), show.text(&rest, &a.u))), (c.said.clone(), format!("{} / {} = {}", num(&rest), num(&left), num(&v)))])
}
/// 12 % of 250 are ill: the others are at work
fn absent(s: &Story) -> Option<Out> {
    let [a, p] = &s.facts[..] else { return None };
    // 4 of 26 are ill
    if plain(a) && thing(&a.u).is_some() && plain(p) && (p.u.is_empty() || p.u == a.u) && p.verb == "be" && (p.has("ill sick absent missing away") && s.ask.has("here present there come came work") && !s.ask.has("ill sick absent missing not") || p.has("empty broken") && s.ask.has("full good whole intact") && !s.ask.has("empty broken not")) && !p.asks && s.ask.has("many") && p.v < a.v {
        let v = &a.v - &p.v;
        let show = Show(s);
        return out(v.clone(), a.u.clone(), "The others", vec![(both(a, p), format!("{} − {} = {}", show.text(&a.v, &a.u), num(&p.v), show.text(&v, &a.u)))]);
    }
    if !plain(a) || thing(&a.u).is_none() || p.kind != Kind::Share || p.rel != 0 || p.asks || !p.has("ill sick absent missing away") || p.verb != "be" || !s.ask.has("work present there healthy well come came") || s.ask.has("ill sick absent missing not") || s.ask.u.as_ref().is_some_and(|u| *u != a.u) { return None }
    let v = &a.v * &(&Rat::one() - &p.v);
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Not absent", vec![(both(a, p), format!("(1 − {}) × {} = {}", num(&p.v), show.text(&a.v, &a.u), show.text(&v, &a.u)))])
}
/// 72 square metres for 864 a month: so much for each
fn per_one(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let area = Units::from([("m".to_string(), 2)]);
    if !plain(a) || a.u != area || a.asks || b.asks || b.kind != Kind::Amount || b.link.is_some() || b.u.get("$") != Some(&1) || b.u.len() != 2 || b.u.get("month") != Some(&-1) || !(s.ask.says("per square metre") || s.ask.says("per square meter") || s.ask.says("for each square metre") || s.ask.says("a square metre")) || s.ask.has("year") { return None }
    let v = &b.v / &a.v;
    let show = Show(s);
    let mut o = out(v.clone(), one("$"), "For each square metre", vec![(both(a, b), format!("{} / {} = {}", num(&b.v), show.text(&a.v, &a.u), num(&v)))])?;
    o.notes.push("This is for one month, as the rent is.".into());
    Some(o)
}
/// "A pack of 8 rolls costs 2 euros. Tom needs 20 rolls": three packs, because nobody sells a half of one
pub fn whole_packs(s: &Story) -> Option<Out> {
    let [c, a] = &s.facts[..] else { return None };
    let (n, u) = c.link.as_ref()?;
    let pack = c.of.iter().chain(&c.label).find(|w| is(w, "pack packet box bag carton crate tray case sack"))?;
    if c.kind != Kind::Amount || c.u != one("$") || c.rel != 0 || c.verb != "cost" || !plain(a) || a.u != *u || n.is_zero() || super::solve::thing(u).is_none() || s.ask.u.as_ref() != Some(&c.u) || s.ask.has("each per one single") { return None }
    let q = &a.v / n;
    if q.is_int() || q < Rat::one() { return None }
    let k = &Rat::from(q.floor()) + &Rat::one();
    let v = &k * &c.v;
    let show = Show(s);
    let mut o = out(v.clone(), c.u.clone(), "Altogether", vec![(a.said.clone(), format!("{} × {} = {}, so {} times this {pack}", num(&k), show.text(n, u), show.text(&(&k * n), u), num(&k))), (c.said.clone(), format!("{} × {} = {}", num(&k), num(&c.v), show.text(&v, &c.u)))])?;
    o.notes.push(format!("{} would be needed exactly, and only whole ones are sold.", num(&q)));
    Some(o)
}
/// 750 g are needed, and there are packs of 500 g: nobody sells one and a half
fn packs(s: &Story) -> Option<Out> {
    if let Some(o) = whole_packs(s) { return Some(o) }
    let holds = |f: &Fact| f.u.iter().find(|x| *x.1 == -1).map(|x| x.0.clone()).filter(|n| super::parse::holds(n) && !f.u.contains_key("$"));
    let b = s.facts.iter().find(|f| holds(f).is_some())?;
    let n = &holds(b)?;
    // The price of a pack is told as one for each pack, or in a sentence about the pack
    let price = |f: &Fact| f.u == join(&one("$"), &one(n), -1) || f.u == one("$") && f.verb == "cost" && f.link.is_none() && (f.soft.as_ref() == Some(n) || f.label.contains(n));
    let c = s.facts.iter().find(|f| price(f))?;
    let mut rest = s.facts.iter().filter(|f| !std::ptr::eq(*f, b) && !std::ptr::eq(*f, c));
    let (a, None) = (rest.next()?, rest.next()) else { return None };
    // What one pen costs is a part of the price, and no whole pack
    if a.asks && a.v < b.v || !plain(a) || b.kind != Kind::Amount || c.kind != Kind::Amount || c.rel != 0 || c.asks || b.u != join(&a.u, &one(n), -1) || s.ask.u.as_ref() != Some(&one("$")) || s.ask.has("each per one single") || b.v.is_zero() { return None }
    let q = &a.v / &b.v;
    // Whole packs of a price for each pack are a product, which others know
    if q.is_int() && c.u != one("$") { return None }
    let k = if q.is_int() { q.clone() } else { &Rat::from(q.floor()) + &Rat::one() };
    let v = &k * &c.v;
    let show = Show(s);
    let mut o = out(v.clone(), one("$"), "Altogether", vec![(both(a, b), format!("{} packs of {} are {}", num(&k), show.text(&b.v, &a.u), show.text(&(&k * &b.v), &a.u))), (c.said.clone(), format!("{} × {} = {}", num(&k), num(&c.v), num(&v)))])?;
    if !q.is_int() { o.notes.push(format!("{} would be needed exactly, and only whole ones are sold.", num(&q))) }
    Some(o)
}
/// "Pens are sold in packs of 6. A pack costs 4 dollars. Tom has 30": seven packs, for nobody sells half of one
pub fn bought(s: &Story) -> Option<Out> {
    let coin = one("$");
    let purse = |f: &&Fact| money(f) && f.soft.is_none() && if f.asks { f.near[0].first().is_some_and(|w| is(w, "for with")) } else { f.verb == "be" && f.mentions("have has had") };
    // "He buys as many as he can" says no number
    let most = |f: &Fact| f.kind == Kind::Times && f.v.is_one() && f.verb == "buy" && ["as he can", "as she can", "as they can", "as possible"].iter().any(|t| f.said.to_lowercase().ends_with(t));
    let facts: Vec<&Fact> = s.facts.iter().filter(|f| !most(f)).collect();
    let all = facts.len() < s.facts.len();
    let m = facts.iter().copied().find(|f| purse(f))?;
    let rest: Vec<&Fact> = facts.iter().copied().filter(|f| !std::ptr::eq(*f, m)).collect();
    if rest.iter().any(|f| f.kind != Kind::Amount || f.rel != 0 || f.asks) || !(all || s.ask.mentions("buy get afford")) || s.ask.mentions("need needs more") { return None }
    let holds = |n: &str| super::parse::holds(n) || is(n, "case crate tray");
    // What a pack costs, how many are in it, and what both are called
    let (cost, size, pack, item, said) = match rest[..] {
        [c] => { let (n, u) = c.link.as_ref()?; let pack = c.of.iter().chain(&c.label).find(|w| holds(w))?; if c.u != coin || c.verb != "cost" { return None } (c.v.clone(), n.clone(), pack.clone(), thing(u)?.to_string(), vec![c]) }
        [a, b] => {
            let (c, p) = if a.u.contains_key("$") { (a, b) } else { (b, a) };
            let of = |f: &Fact| f.soft.clone().or_else(|| f.u.iter().find(|x| *x.1 == -1).map(|x| x.0.clone()));
            let pack = of(p).filter(|n| holds(n))?;
            let item = p.u.iter().find(|x| *x.1 == 1)?.0.clone();
            if c.u.get("$") != Some(&1) || c.link.is_some() || p.link.is_some() || of(c).as_ref() != Some(&pack) && !c.label.contains(&pack) || c.verb != "cost" || thing(&one(&item)).is_none() { return None }
            (c.v.clone(), p.v.clone(), pack, item, vec![p, c])
        }
        _ => return None,
    };
    if cost.is_zero() || !size.is_int() { return None }
    let q = &m.v / &cost;
    let k = Rat::from(q.floor());
    let show = Show(s);
    let packs = |k: &Rat| show.text(k, &one(&pack));
    let mut steps = vec![(format!("{}; {}", m.said, said[said.len() - 1].said), format!("{} / {} = {}{}", show.text(&m.v, &coin), show.text(&cost, &coin), num(&q), if q.is_int() { String::new() } else { format!(", so {}", packs(&k)) }))];
    let (v, u) = if s.ask.u.as_ref() == Some(&one(&item)) { let v = &k * &size; steps.push((said[0].said.clone(), format!("{} × {} = {}", num(&k), show.text(&size, &one(&item)), show.text(&v, &one(&item))))); (v, one(&item)) }
        else if s.ask.u.as_ref() == Some(&one(&pack)) { (k.clone(), one(&pack)) }
        else if all && s.ask.u.as_ref() == Some(&coin) && s.ask.mentions("left remain remains over change") { let v = &m.v - &(&k * &cost); steps.push((String::new(), format!("{} − {} × {} = {}", num(&m.v), num(&k), num(&cost), show.text(&v, &coin)))); (v, coin.clone()) } else { return None };
    // None at all is an answer too
    let mut o = Out { v, u, title: "Result".into(), steps, notes: vec![], round: 0 };
    if !q.is_int() { o.notes.push(format!("Only a whole {pack} is sold, and the money is not enough for {}.", packs(&(&k + &Rat::one())))) }
    Some(o)
}
/// "3 pizzas are cut into 8 slices each. 5 children eat 4 slices each. How many slices were eaten": what the question names as done,
/// and not what is there before or after it
fn deed(s: &Story) -> Option<Out> {
    let ask = &s.ask;
    let u = ask.u.clone().filter(|u| thing(u).is_some() || u == &one("$") || u == &one("l"))?;
    if ask.not || ask.mentions("left remain remains remaining still now more less fewer than before first each every rest others most per and") || s.facts.iter().any(|f| f.asks || f.rel != 0 || f.kind != Kind::Amount || f.link.is_some()) { return None }
    let verbs = super::solve::ask_verbs(ask);
    // What is spent goes for what is bought
    let coin = u == one("$") && verbs.iter().any(|v| is(v, "spend pay"));
    let does = |f: &Fact| f.sign != 0 && (verbs.contains(&f.verb) || coin && is(f.verb, "buy spend pay"));
    let mut own: Vec<Fact> = s.facts.iter().filter(|f| does(f)).cloned().collect();
    // What is off the bill, or came back, belongs to it
    if coin && s.facts.iter().any(|f| !does(f) && !(f.u.contains_key("$") && f.verb == "be" && f.mentions("have has had"))) { return None }
    // What there was of the same thing may be passed over, and the boxes it came in, but no number that speaks of something else
    let same = |f: &Fact| f.u.is_empty() || f.u.keys().any(|n| u.contains_key(n));
    if s.facts.iter().any(|f| !does(f) && !same(f) && !s.facts.iter().any(|g| !does(g) && same(g) && (f.u.keys().any(|n| g.u.contains_key(n)) || g.soft.as_ref().is_some_and(|n| f.u.contains_key(n))))) { return None }
    let first = own.first()?.clone();
    if own.len() == s.facts.len() || !coin && own.iter().any(|f| f.sign != first.sign) || coin && own.iter().any(|f| f.u.contains_key("$") && f.sign > 0) { return None }
    // Who did it, if more than one did something
    let who = |f: &Fact| super::settle::doer(f);
    let asked: Vec<&String> = ask.label.iter().filter(|l| s.facts.iter().any(|f| who(f).contains(l))).collect();
    let mut doers: Vec<String> = own.iter().flat_map(&who).collect();
    doers.dedup();
    let all = asked.is_empty() && ask.mentions("were was been they altogether total together") && !ask.mentions("he she");
    if doers.len() > 1 && !all || !doers.is_empty() && !asked.is_empty() && !asked.iter().any(|a| doers.contains(a)) { return None }
    // Adults and children, red ones and blue ones: only some of them may be asked for
    let n = u.keys().next()?;
    for l in ask.label.iter().filter(|l| !u.contains_key(*l) && !doers.contains(l)) {
        let said = |f: &Fact| f.label.contains(l) || f.soft.as_ref() == Some(l) || f.u.contains_key(l);
        // Children who eat four slices each stand beside the slices
        let with = |f: &Fact| said(f) || own.iter().any(|g| g.part == f.part && g.u.contains_key(l));
        if !own.iter().any(said) { if s.facts[0].label.contains(l) { continue } return None }
        // Hats and caps were bought, and only the hats are asked for
        let keep: Vec<Fact> = own.iter().filter(|f| with(f)).cloned().collect();
        if !keep.iter().any(|f| f.u.contains_key(n)) { return None }
        own = keep;
    }
    // How many are in a box may have been told before
    let known: Vec<Fact> = s.facts.iter().filter(|f| !does(f) && (f.soft.is_some() || f.rate()) && f.u.keys().any(|n| u.contains_key(n))).filter(|f| f.soft.iter().chain(f.u.keys()).any(|n| !u.contains_key(n) && own.iter().any(|g| g.u.contains_key(n)) && !own.iter().any(|g| g.rate() && g.u.contains_key(n)))).cloned().collect();
    own.extend(known);
    let show = Show(s);
    let mut steps = vec![];
    let items = super::solve::items(&own, &show, &mut steps)?;
    // What the story says of itself is no answer
    if items.iter().any(|i| i.u != u && !i.u.is_empty()) || items.len() == 1 && items[0].by.is_none() { return None }
    let v = items.iter().fold(Rat::zero(), |x, i| &x + &i.v);
    if items.len() > 1 { steps.push((first.said, format!("{} = {}", items.iter().map(|i| num(&i.v)).collect::<Vec<_>>().join(" + "), show.text(&v, &u)))) }
    let mut o = out(v, u, "Result", steps)?;
    o.notes.push("Only what the question asks for was added up. The other numbers of the story do not change it.".into());
    Some(o)
}
/// 54 % of 1200 votes
fn votes(s: &Story) -> Option<Out> {
    let [a, p] = &s.facts[..] else { return None };
    if !plain(a) || p.kind != Kind::Share || p.rel != 0 || p.sign != 0 || p.asks || a.said != p.said || p.v >= Rat::one() || !a.near[0].first().is_some_and(|w| is(w, "from of")) || s.ask.u.as_ref() != Some(&a.u) || !["were that", "is that", "are that", "was that", "are these", "were these"].iter().any(|t| s.ask.says(t)) { return None }
    let v = &a.v * &p.v;
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Result", vec![(a.said.clone(), format!("{} × {} = {}", num(&p.v), show.text(&a.v, &a.u), show.text(&v, &a.u)))])
}
/// 2000 a month and 5 % of what is sold
fn commission(s: &Story) -> Option<Out> {
    let [a, p, c] = &s.facts[..] else { return None };
    if a.kind != Kind::Amount || a.link.is_some() || !(a.u == one("$") || a.u == join(&one("$"), &one("month"), -1)) || p.kind != Kind::Share || p.rel != 0 || !p.than.iter().any(|t| is(t, "sale turnover revenue")) || !money(c) || !(c.verb == "sell" || c.has("sales turnover revenue")) || s.ask.u.as_ref() != Some(&one("$")) || s.ask.has("year week more") { return None }
    let x = &p.v * &c.v;
    let v = &a.v + &x;
    out(v.clone(), one("$"), "Altogether", vec![(both(p, c), format!("{} × {} = {}", num(&p.v), num(&c.v), num(&x))), (a.said.clone(), format!("{} + {} = {}", num(&a.v), num(&x), num(&v)))])
}
/// 12 minutes late, at 14:07
fn late(s: &Story) -> Option<Out> {
    let (t, c) = match &s.facts[..] { [a, b] if a.kind == Kind::Clock => (b, a), [a, b] if b.kind == Kind::Clock => (a, b), _ => return None };
    let early = t.said.contains("early");
    if !time(t) || t.u != one("s") || !(t.said.contains("late") || early) || !s.ask.has("should supposed scheduled planned timetable") || c.asks { return None }
    let d = &t.v / &Rat::from(60);
    let v = if early { &c.v + &d } else { &c.v - &d };
    if v.is_neg() || v >= Rat::from(1440) { return None }
    let face = super::special::face;
    out(v.clone(), one("clock"), "Time", vec![(both(t, c), format!("{} {} {} minutes = {}", face(&c.v), if early { "+" } else { "−" }, num(&d), face(&v)))])
}
/// 40 lamps bought for 600 and sold for 22 each
fn margin(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let (n, u) = a.link.as_ref()?;
    let coin = one("$");
    if !a.is_amount() || a.verb != "buy" || a.u != coin || thing(u).is_none() || b.kind != Kind::Amount || b.verb != "sell" || b.link.is_some() || b.rel != 0 || !(b.u == join(&coin, u, -1) || b.u == coin && b.soft.is_some()) || !s.ask.has("profit loss") || s.ask.has("percent percentage each per") { return None }
    let all = n * &b.v;
    let d = &all - &a.v;
    if d.is_neg() != s.ask.has("loss") { return None }
    let show = Show(s);
    out(d.abs(), coin.clone(), if d.is_neg() { "Loss" } else { "Profit" }, vec![(b.said.clone(), format!("{} × {} = {}", num(n), show.text(&b.v, &coin), show.text(&all, &coin))), (a.said.clone(), format!("{} − {} = {}", num(&all), num(&a.v), show.text(&d, &coin)))])
}
/// Every 12 minutes from 6:05 on: when the fourth one leaves
fn nth(s: &Story) -> Option<Out> {
    let f: Vec<&Fact> = s.facts.iter().filter(|f| !f.asks).collect();
    let (t, c) = match f[..] { [a, b] if a.kind == Kind::Clock => (b, a), [a, b] if b.kind == Kind::Clock => (a, b), _ => return None };
    let n = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"].iter().position(|w| s.ask.has(w)).filter(|n| *n > 0)? as i64;
    if !time(t) || t.u != one("s") || !t.has("every") || !c.said.to_lowercase().contains("first") || !(s.ask.has("when") || s.ask.says("what time")) { return None }
    let d = &(&t.v / &Rat::from(60)) * &Rat::from(n);
    let v = &c.v + &d;
    if v >= Rat::from(1440) { return None }
    let face = super::special::face;
    out(v.clone(), one("clock"), "Time", vec![(both(t, c), format!("{} + {n} × {} minutes = {}", face(&c.v), num(&(&t.v / &Rat::from(60))), face(&v)))])
}
/// A pool of 25 m and 30 lengths of it
fn lengths(s: &Story) -> Option<Out> {
    let [a, n] = &s.facts[..] else { return None };
    if !plain(a) || a.u != one("m") || a.verb != "be" || !plain(n) || n.asks || !thing(&n.u).is_some_and(|x| is(x, "length lap round")) || !is(n.verb, "swim run walk cycle ride do go") && !n.verb.is_empty() || s.ask.u.as_ref() != Some(&a.u) || s.ask.has("left still") || !a.has("long") { return None }
    let v = &a.v * &n.v;
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Way", vec![(both(a, n), format!("{} × {} = {}", num(&n.v), show.text(&a.v, &a.u), show.text(&v, &a.u)))])
}
/// Up by 25 to 575: what it was before
fn before(s: &Story) -> Option<Out> {
    let [x, y] = &s.facts[..] else { return None };
    let by = |f: &Fact| f.near[0].first().is_some_and(|w| w == "by");
    let to = |f: &Fact| f.near[0].first().is_some_and(|w| w == "to");
    let (b, a) = if by(x) && to(y) { (x, y) } else if by(y) && to(x) { (y, x) } else { return None };
    if a.part != b.part || !plain(a) || !plain(b) || a.u != b.u && !b.u.is_empty() && !a.u.is_empty() || a.asks || b.asks || !(s.ask.has("before original originally earlier previously") || s.ask.says("at first")) { return None }
    let up = is(a.verb, "rise increase grow climb raise") || b.has("up");
    if up == (is(a.verb, "fall drop sink decrease shrink reduce lower") || b.has("down")) { return None }
    let v = if up { &a.v - &b.v } else { &a.v + &b.v };
    let u = if a.u.is_empty() { b.u.clone() } else { a.u.clone() };
    let show = Show(s);
    out(v.clone(), u.clone(), "Before", vec![(a.said.clone(), format!("{} {} {} = {}", num(&a.v), if up { "−" } else { "+" }, num(&b.v), show.text(&v, &u)))])
}
/// A garden and a path through it
fn path(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let Kind::Shape(d) = &a.kind else { return None };
    let u = Units::from([("m".to_string(), 2)]);
    let [x, y] = &d[..] else { return None };
    if !plain(b) || b.u != u || b.asks || a.soft.is_some() || !s.ask.has("left remains remain over") || !s.ask.has("much") || s.ask.u.as_ref().is_some_and(|w| *w != u) { return None }
    let all = x * y;
    let v = &all - &b.v;
    let show = Show(s);
    out(v.clone(), u.clone(), "Left", vec![(a.said.clone(), format!("length × width = {}", show.text(&all, &u))), (b.said.clone(), format!("{} − {} = {}", show.text(&all, &u), show.text(&b.v, &u), show.text(&v, &u)))])
}
/// 85 for every pupil, and somebody gives 240 for all of them
fn still(s: &Story) -> Option<Out> {
    let [a, n, b] = &s.facts[..] else { return None };
    let coin = one("$");
    if !plain(n) || thing(&n.u).is_none() || a.kind != Kind::Amount || a.u != join(&coin, &n.u, -1) || !money(b) || !is(b.verb, "pay give donate") || !s.ask.has("each every") || !s.ask.has("still") || s.ask.u.as_ref() != Some(&coin) || b.asks || b.label.iter().any(|l| n.u.contains_key(l)) { return None }
    let less = &b.v / &n.v;
    let v = &a.v - &less;
    out(v.clone(), coin, "Each", vec![(both(b, n), format!("{} / {} = {}", num(&b.v), num(&n.v), num(&less))), (a.said.clone(), format!("{} − {} = {}", num(&a.v), num(&less), num(&v)))])
}
/// Three pieces, and two of them are known
fn third(s: &Story) -> Option<Out> {
    let [a, b, c] = &s.facts[..] else { return None };
    let (all, u) = a.link.as_ref()?;
    if a.v != Rat::from(3) || thing(&a.u).is_none() || !plain(b) || !plain(c) || b.u != *u || c.u != *u || !b.has("first") || !c.has("second") || !s.ask.has("third last") || !(s.ask.u.as_ref() == Some(u) || s.ask.or.as_ref() == Some(u)) { return None }
    let v = &(all - &b.v) - &c.v;
    let show = Show(s);
    out(v.clone(), u.clone(), "The third", vec![(a.said.clone(), show.text(all, u)), (both(b, c), format!("{} − {} − {} = {}", num(all), num(&b.v), num(&c.v), show.text(&v, u)))])
}
/// 500 voted, 285 of them for one
fn of_them(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let share = s.ask.noun.as_deref() == Some("share");
    if s.ask.noun.as_deref() != Some("percent") && !share || !plain(a) || thing(&a.u).is_none() || !plain(b) || !b.u.is_empty() || b.asks || !(b.near[1].first().is_some_and(|w| w == "of") && b.near[1].get(1).is_some_and(|w| w == "them") || a.said.starts_with("Of ") && s.ask.says("is that")) || b.v > a.v || s.ask.has("not other others rest") { return None }
    let v = &b.v / &a.v;
    out(v.clone(), if share { Units::new() } else { one("%") }, "Share", vec![(both(a, b), format!("{} / {} = {}", num(&b.v), num(&a.v), num(&v)))])
}
/// How many times heavier: 18 kg against 4.5 kg
fn times(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    if !plain(a) || !plain(b) || a.asks || b.asks || a.u != b.u || a.u.is_empty() || a.sign != 0 || b.sign != 0 || a.verb != b.verb || !s.ask.says("how many times") { return None }
    let most = s.ask.has("heavier longer bigger larger older taller faster dearer more higher heavy long big large old tall fast expensive much many");
    if !most || s.ask.has("less fewer lighter shorter smaller younger slower cheaper") { return None }
    let (x, y) = match (shares(a, &s.ask.label), shares(b, &s.ask.label)) { (true, false) => (a, b), (false, true) => (b, a), _ => { let p = |f: &Fact| s.ask.words.iter().position(|w| f.label.contains(w)); let (p, q) = (p(a)?, p(b)?); if p < q { (a, b) } else if q < p { (b, a) } else { return None } } };
    if x.v <= y.v { return None }
    let v = &x.v / &y.v;
    let show = Show(s);
    let mut o = out(v.clone(), Units::new(), "Times", vec![(both(a, b), format!("{} / {} = {}", show.text(&x.v, &x.u), show.text(&y.v, &y.u), num(&v)))])?;
    o.notes.push("Counted as how many times as much one is as the other.".into());
    Some(o)
}
/// 1.52 m now and 6 cm more than a year ago
fn ago(s: &Story) -> Option<Out> {
    let f: Vec<&Fact> = s.facts.iter().filter(|f| !f.asks).collect();
    let [a, b] = f[..] else { return None };
    let t = s.facts.iter().find(|f| f.asks);
    if !plain(a) || !plain(b) || a.u != b.u || a.verb != "be" || a.has("was were") || !is(b.verb, "grow gain lose shrink fall rise") || !s.ask.has("ago before") || !s.ask.has("was were did") { return None }
    // The same time: a year ago, and last year
    let same = |w: &str| b.said.contains(w) && s.ask.says(w);
    if t.is_some_and(|t| !time(t) || !t.unit.as_ref().is_some_and(|u| u.size == t.v)) || !["year", "month", "week"].iter().any(|w| same(w)) && t.is_some() { return None }
    let up = is(b.verb, "grow gain rise");
    let v = if up { &a.v - &b.v } else { &a.v + &b.v };
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Before", vec![(both(a, b), format!("{} {} {} = {}", show.text(&a.v, &a.u), if up { "−" } else { "+" }, show.text(&b.v, &b.u), show.text(&v, &a.u)))])
}
/// Sheets of 0.1 mm in a pile
fn pile(s: &Story) -> Option<Out> {
    let [a, n] = &s.facts[..] else { return None };
    if !plain(a) || a.u != one("m") || !a.said.to_lowercase().contains("thick") || !plain(n) || !n.asks || thing(&n.u).is_none() || !s.ask.has("pile stack high thick tall") || s.ask.u.as_ref() != Some(&a.u) { return None }
    let v = &a.v * &n.v;
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Height", vec![(both(a, n), format!("{} × {} = {}", num(&n.v), show.text(&a.v, &a.u), show.text(&v, &a.u)))])
}
/// 240 before noon and 160 in the afternoon, at 0.45 each
fn both_kinds(s: &Story) -> Option<Out> {
    let [a, b, p] = &s.facts[..] else { return None };
    if !plain(a) || thing(&a.u).is_none() || !plain(b) || !(b.u.is_empty() || b.u == a.u) || a.line != b.line || a.verb != b.verb || a.asks || b.asks || p.asks || p.kind != Kind::Amount || p.link.is_some() || p.rel != 0 || p.u != join(&one("$"), &a.u, -1) || s.ask.u.as_ref() != Some(&one("$")) || !(p.said.contains("each") || p.line != b.line) || s.ask.has("afternoon morning more") { return None }
    let n = &a.v + &b.v;
    let v = &n * &p.v;
    out(v.clone(), one("$"), "Altogether", vec![(both(a, b), format!("{} + {} = {}", num(&a.v), num(&b.v), num(&n))), (p.said.clone(), format!("{} × {} = {}", num(&n), num(&p.v), num(&v)))])
}
/// 24 bottles for 14.40 and a deposit of 3.60 for all of them
fn whole_box(s: &Story) -> Option<Out> {
    let [a, b, n] = &s.facts[..] else { return None };
    let (k, u) = a.link.as_ref()?;
    if !a.is_amount() || a.u != one("$") || !money(b) || b.line != a.line || !b.said.starts_with("plus") || !n.asks || !n.v.is_one() || n.u != *u || k.is_zero() || s.ask.has("without") || s.ask.u.as_ref() != Some(&a.u) { return None }
    let all = &a.v + &b.v;
    let v = &all / k;
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Each", vec![(both(a, b), format!("{} + {} = {}", num(&a.v), num(&b.v), num(&all))), (String::new(), format!("{} / {} = {}", num(&all), show.text(k, u), num(&v)))])
}
/// 9 lions, 3 fewer than tigers: how many tigers
fn other_way(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let u = s.ask.u.as_ref().and_then(thing)?;
    if !plain(a) || thing(&a.u).is_none() || a.asks || b.asks || a.line != b.line || a.sign != 0 || !b.is_amount() || b.link.is_some() || b.rel == 0 || b.than.len() != 1 || b.than[0] != u || a.u.contains_key(u) || !(b.said.starts_with("that") || b.said.starts_with("which") || b.label.is_empty()) || !s.ask.has("many") { return None }
    let v = if b.rel > 0 { &a.v - &b.v } else { &a.v + &b.v };
    let show = Show(s);
    out(v.clone(), one(u), "Result", vec![(both(a, b), format!("{} {} {} = {}", num(&a.v), if b.rel > 0 { "−" } else { "+" }, num(&b.v), show.text(&v, &one(u))))])
}
/// 3/8 of 240 pages are read, 15% of 60 fish are carp: how many are
fn part_asked(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    if !plain(a) || thing(&a.u).is_none() || a.asks || b.asks || b.kind != Kind::Share || b.rel != 0 || b.v >= Rat::one() || a.sign != 0 || !s.ask.has("many") || s.ask.not || s.ask.has("left remain remains still rest others other more fewer less before") { return None }
    let of = |w: &str| super::parse::verb(w) == Some(b.verb);
    let said = b.verb != "be" && !b.verb.is_empty() && s.ask.words.iter().any(|w| of(w)) && s.ask.u.as_ref() == Some(&a.u);
    let named = b.verb == "be" && b.said.contains("of them") && s.ask.noun.as_ref().is_some_and(|n| b.label.contains(n) && !a.u.contains_key(n));
    if !(said || named) || a.verb == "hold" { return None }
    let v = &a.v * &b.v;
    let u = if named { one(s.ask.noun.as_ref()?) } else { a.u.clone() };
    let show = Show(s);
    out(v.clone(), u.clone(), "Result", vec![(both(a, b), format!("{} × {} = {}", num(&b.v), num(&a.v), show.text(&v, &u)))])
}
/// From 7:30 to 16:15 with a break of 45 minutes
fn shift(s: &Story) -> Option<Out> {
    let [a, b, p] = &s.facts[..] else { return None };
    if a.kind != Kind::Clock || b.kind != Kind::Clock || b.v <= a.v || a.line != b.line || !a.said.to_lowercase().starts_with("from") || !plain(p) || p.u != one("s") || p.asks || !p.has("break pause") || s.ask.u.as_ref() != Some(&p.u) || !s.ask.has("long hours") || !s.ask.has("work") { return None }
    let all = &(&b.v - &a.v) * &Rat::from(60);
    let v = &all - &p.v;
    let show = Show(s);
    out(v.clone(), p.u.clone(), "Time", vec![(a.said.clone(), show.text(&all, &p.u)), (p.said.clone(), format!("{} − {} = {}", show.text(&all, &p.u), show.text(&p.v, &p.u), show.text(&v, &p.u)))])
}
/// 40 lamps bought for 15 each and sold for 24 each
fn trade(s: &Story) -> Option<Out> {
    let [n, a, b] = &s.facts[..] else { return None };
    if !plain(n) || thing(&n.u).is_none() || [a, b].iter().any(|f| f.kind != Kind::Amount || f.link.is_some() || f.rel != 0) || a.u != join(&one("$"), &n.u, -1) || b.u != a.u || a.verb != "buy" || b.verb != "sell" || n.verb != "buy" || !s.ask.has("profit earn gain") || !b.has("them") && !b.said.contains(" them ") { return None }
    let each = &b.v - &a.v;
    let v = &each * &n.v;
    let show = Show(s);
    out(v.clone(), one("$"), "Profit", vec![(both(a, b), format!("{} − {} = {}", num(&b.v), num(&a.v), num(&each))), (String::new(), format!("{} × {} = {}", num(&n.v), num(&each), show.text(&v, &one("$"))))])
}
/// A wall of 6 m by 2.5 m without the window in it
fn window(s: &Story) -> Option<Out> {
    let [w, a] = &s.facts[..] else { return None };
    let Kind::Shape(d) = &w.kind else { return None };
    let u = Units::from([("m".to_string(), 2)]);
    if d.len() != 2 || w.asks || a.asks || !w.has("wall") || !plain(a) || a.u != u || !a.has("window door opening") || s.ask.u.as_ref() != Some(&u) || !s.ask.has("paint painted wallpaper papered") { return None }
    let all = &d[0] * &d[1];
    let v = &all - &a.v;
    let show = Show(s);
    out(v.clone(), u.clone(), "Area", vec![(w.said.clone(), format!("{} × {} = {}", num(&d[0]), num(&d[1]), show.text(&all, &u))), (a.said.clone(), format!("{} − {} = {}", show.text(&all, &u), show.text(&a.v, &u), show.text(&v, &u)))])
}
/// The winner took 48 seconds, and the second 3.5 seconds longer
fn second(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    if !plain(a) || a.asks || b.asks || a.u != one("s") || b.u != a.u || !b.is_amount() || b.link.is_some() || b.rel == 0 || !b.than.is_empty() || a.line != b.line || a.verb != b.verb || s.ask.u.as_ref() != Some(&a.u) || a.label.iter().any(|l| s.ask.label.contains(l)) || !shares(b, &s.ask.label) || s.ask.has("together altogether both") { return None }
    let v = if b.rel > 0 { &a.v + &b.v } else { &a.v - &b.v };
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Time", vec![(both(a, b), format!("{} {} {} = {}", show.text(&a.v, &a.u), if b.rel > 0 { "+" } else { "−" }, show.text(&b.v, &a.u), show.text(&v, &a.u)))])
}
/// Room for 250 and 183 are there, 280 to pay and 135 saved, 400 km to go and 275 driven: what is still to come
fn gap(s: &Story) -> Option<Out> {
    if !(s.ask.says("how many more can") || s.ask.says("still need") || s.ask.says("still have to") || s.ask.says("still has to") || s.ask.says("still to") || s.ask.says("to the finish") || s.ask.says("to the end")) || s.facts.len() < 2 || s.facts.len() > 5 || s.ask.has("each every per day week month") { return None }
    let whole = |f: &Fact| f.verb == "cost" || f.verb == "be" && f.has("room space whole entire total trip way route distance long capacity") || is(f.verb, "run walk ride cycle") && f.has("race marathon course");
    let (all, done): (Vec<&Fact>, Vec<&Fact>) = s.facts.iter().partition(|f| whole(f) && !f.has("done covered"));
    let ([w], false) = (&all[..], done.is_empty()) else { return None };
    let u = &w.u;
    if u.is_empty() || !plain(w) || w.asks || s.ask.u.as_ref().is_some_and(|a| a != u && s.ask.or.as_ref() != Some(u)) { return None }
    if !done.iter().all(|f| plain(f) && !f.asks && (f.u == *u || f.u.is_empty() && thing(u).is_some()) && (is(f.verb, "save drive walk ride cycle hike run come arrive enter pay read") || f.has("done covered")) && !f.has("not")) { return None }
    let sum = done.iter().fold(Rat::zero(), |x, f| &x + &f.v);
    let v = &w.v - &sum;
    let show = Show(s);
    let pair = |v: &Rat| num(&show.pair(v, u, false).0);
    let mut steps = vec![];
    if done.len() > 1 { steps.push((done.iter().map(|f| f.said.clone()).collect::<Vec<_>>().join("; "), format!("{} = {}", done.iter().map(|f| pair(&f.v)).collect::<Vec<_>>().join(" + "), show.text(&sum, u)))) }
    steps.push((if done.len() > 1 { w.said.clone() } else { both(w, done[0]) }, format!("{} − {} = {}", pair(&w.v), pair(&sum), show.text(&v, u))));
    out(v, u.clone(), "Still to come", steps)
}
/// Three have 90 together, and what two of them have is known
fn rest_of(s: &Story) -> Option<Out> {
    let (a, others) = s.facts.split_first()?;
    let n = others.len();
    if !(1..=4).contains(&n) || !plain(a) || a.u.is_empty() || !a.has("together") || a.label.len() != n + 1 || a.asks { return None }
    if !others.iter().all(|f| plain(f) && !f.asks && f.verb == a.verb && f.sign == 0 && (f.u == a.u || f.u.is_empty()) && f.label.iter().filter(|l| a.label.contains(l)).count() == 1) { return None }
    let known: Vec<&String> = others.iter().flat_map(|f| f.label.iter().filter(|l| a.label.contains(l))).collect();
    let left: Vec<&String> = a.label.iter().filter(|l| !known.contains(l)).collect();
    let [who] = left[..] else { return None };
    if !s.ask.label.contains(who) || known.iter().any(|k| s.ask.label.contains(k)) || s.ask.has("more less fewer") || s.ask.u.as_ref().is_some_and(|u| *u != a.u) { return None }
    let v = others.iter().fold(a.v.clone(), |x, f| &x - &f.v);
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Result", vec![(s.facts.iter().map(|f| f.said.clone()).collect::<Vec<_>>().join("; "), format!("{} − {} = {}", num(&show.pair(&a.v, &a.u, false).0), others.iter().map(|f| num(&show.pair(&f.v, &a.u, false).0)).collect::<Vec<_>>().join(" − "), show.text(&v, &a.u)))])
}
/// 1.80 for one hour, from 9:30 to 13:00
fn clocked(s: &Story) -> Option<Out> {
    let c: Vec<&Fact> = s.facts.iter().filter(|f| f.kind == Kind::Clock).collect();
    let r: Vec<&Fact> = s.facts.iter().filter(|f| f.kind != Kind::Clock).collect();
    let ([a, b], [p]) = (&c[..], &r[..]) else { return None };
    let per = join(&one("$"), &one("s"), -1);
    let (price, hour) = match &p.link { Some((t, u)) if p.u == one("$") && *u == one("s") && !t.is_zero() => (&p.v / t, t.clone()), None if p.u == per => (p.v.clone(), p.per.as_ref()?.size.clone()), _ => return None };
    if p.kind != Kind::Amount || p.rel != 0 || p.asks || p.has("first started begun") || b.v <= a.v || a.line != b.line || !a.said.contains("from ") && !a.said.starts_with("From ") || s.ask.u.as_ref() != Some(&one("$")) { return None }
    let t = &(&b.v - &a.v) * &Rat::from(60);
    let v = &t * &price;
    let show = Show(s);
    let mut o = out(v.clone(), one("$"), "Price", vec![(a.said.clone(), show.text(&t, &one("s"))), (p.said.clone(), format!("{} × {} = {}", num(&(&t / &hour)), num(&(&price * &hour)), show.text(&v, &one("$"))))])?;
    if !(&t / &hour).is_int() { o.notes.push("Every minute is counted. Where whole hours are charged, it is more.".into()) }
    Some(o)
}
/// 1.5 km in a pool of 50 m
fn laps(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let n = s.ask.noun.as_deref().filter(|n| is(n, "length lap round"))?;
    if !plain(a) || a.asks || a.u != one("m") || a.verb != "be" || !plain(b) || !b.asks || b.u != a.u || b.v <= a.v { return None }
    let v = &b.v / &a.v;
    let show = Show(s);
    out(v.clone(), one(n), "Result", vec![(both(a, b), format!("{} / {} = {}", show.text(&b.v, &b.u), show.text(&a.v, &a.u), num(&v)))])
}
/// 340 came yesterday, and today 25 fewer
fn today(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let day = |t: &str| ["today", "tomorrow", "this year", "this week", "this month", "this time"].into_iter().find(|d| t.contains(d));
    let d = day(&b.said.to_lowercase())?;
    if !plain(a) || a.asks || b.asks || thing(&a.u).is_none() || day(&a.said.to_lowercase()).is_some() || !b.is_amount() || b.link.is_some() || b.rel == 0 || !b.than.is_empty() || !(b.u.is_empty() || b.u == a.u) || a.line != b.line || a.verb != b.verb || !s.ask.says(d) || s.ask.u.as_ref() != Some(&a.u) { return None }
    let v = if b.rel > 0 { &a.v + &b.v } else { &a.v - &b.v };
    let show = Show(s);
    out(v.clone(), a.u.clone(), "Result", vec![(both(a, b), format!("{} {} {} = {}", num(&a.v), if b.rel > 0 { "+" } else { "−" }, num(&b.v), show.text(&v, &a.u)))])
}
/// 54 seats in a coach, four in a tent: how many for 171
fn room_for(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let n = s.ask.noun.as_ref()?;
    let who = |u: &Units| thing(u).is_some_and(|w| is(w, "person friend child man woman boy girl pupil student passenger visitor guest scout tourist fan spectator player member employee worker"));
    let holds = a.u == one("seat") && a.verb == "be" || is(a.verb, "sleep seat hold carry take") && (a.u.is_empty() || who(&a.u));
    if a.kind != Kind::Amount || a.link.is_some() || a.rel != 0 || a.asks || !holds || a.soft.as_ref() != Some(n) || !plain(b) || !who(&b.u) || !s.ask.has("need needs needed required necessary") || !s.ask.has("many") || a.v.is_zero() || b.has("already") { return None }
    let v = &b.v / &a.v;
    Some(Out { round: 1, ..out(v.clone(), one(n), "Needed", vec![(both(a, b), format!("{} / {} = {}", num(&b.v), num(&a.v), num(&v)))])? })
}
/// 650 of rent, and 2600 are earned
fn part_of_pay(s: &Story) -> Option<Out> {
    let [a, b] = &s.facts[..] else { return None };
    let pay = "salary income pay wage wages earnings";
    let (r, e) = if b.verb == "earn" || b.has(pay) { (a, b) } else { (b, a) };
    if !money(r) || !money(e) || r.asks || e.asks || !(e.verb == "earn" || e.has(pay)) || r.verb == "earn" || r.has(pay) || !r.has("rent food travel savings insurance") || s.ask.noun.as_deref() != Some("percent") || !s.ask.has(pay) || !shares(r, &s.ask.words) || s.ask.has("left more not") || r.v > e.v { return None }
    let v = &r.v / &e.v;
    out(v.clone(), one("%"), "Share", vec![(both(r, e), format!("{} / {} = {}", num(&r.v), num(&e.v), num(&v)))])
}
/// 40 minutes, 6 days a week: in so many weeks
fn daily(s: &Story) -> Option<Out> {
    let [t, d, w] = &s.facts[..] else { return None };
    let day = Rat::from(86400);
    if !time(t) || t.u != one("s") || t.asks || t.v >= day || d.u != one("a day") || d.line != t.line || !w.asks || !time(w) || w.u != t.u || s.ask.u.as_ref() != Some(&t.u) || !(&w.v / &Rat::from(604800)).is_int() || !is(t.verb, "swim work run walk train read play practise practice study cycle ride sleep watch jog learn drive") { return None }
    let n = &d.v * &(&w.v / &day);
    let v = &t.v * &n;
    let show = Show(s);
    out(v.clone(), t.u.clone(), "Time", vec![(both(t, w), format!("{} × {} = {}", num(&n), show.text(&t.v, &t.u), show.text(&v, &t.u)))])
}
/// Three quarters of a number is 24
fn whole_number(s: &Story) -> Option<Out> {
    let [a, p] = &s.facts[..] else { return None };
    if !plain(a) || !a.u.is_empty() || p.kind != Kind::Share || p.rel != 0 || a.said != p.said || a.verb != "be" || !p.said.contains("of a number is") && !p.said.contains("of a certain number is") || p.v.is_zero() || !s.ask.says("the number") || s.ask.words.len() > 4 || s.ask.not { return None }
    let v = &a.v / &p.v;
    out(v.clone(), Units::new(), "The number", vec![(a.said.clone(), format!("{} / {} = {}", num(&a.v), num(&p.v), num(&v)))])
}
