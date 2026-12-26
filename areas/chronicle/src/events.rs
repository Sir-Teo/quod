//! Questions about one event, about two, about a day, a year or an age, and the picture of a line of time.
use crate::table::{all, between, cite, count, event, length, moment, note, nth, on, place, rule, said_time, show, time, when, year, years, Event, When, MONTHS};
use quod_area::{draw::Picture, Cx, No, Out, Say, R};
use quod_expr::Expr;

/// What an answer about an event says beside it: what it was, and what one should know.
fn said(cx: &mut Cx, e: &Event) {
    cite(cx);
    if !e.about.is_empty() { note(cx, format!("{}: {}", e.key, e.about)) } else { note(cx, e.key) }
    if !e.note.is_empty() { note(cx, e.note) }
    if e.days.contains("old style") { note(cx, "Old style is the day by the Julian calendar, as people there wrote it; ours is in brackets") } else if e.span().from.d > 0 && e.span().from.y < 1582 { note(cx, "By the Julian calendar, as in books of history") }
}
pub fn date(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    said(cx, e);
    Ok(Out::Done(Expr::str(e.days)))
}
pub fn began(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    said(cx, e);
    if e.span().one { note(cx, "It has one date in the table") } else { note(cx, format!("It ended {}", e.ends().1)) }
    Ok(Out::Done(Expr::str(e.ends().0)))
}
pub fn ended(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    if e.note.starts_with("Not over") { return cx.refuse(No::Undefined, Say::raw(format!("{} began {}. {}", e.key, e.days, e.note))) }
    said(cx, e);
    if e.span().one { note(cx, "It has one date in the table") } else { note(cx, format!("It began {}", e.ends().0)) }
    Ok(Out::Done(Expr::str(e.ends().1)))
}
pub fn lasted(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    let s = e.span();
    if e.note.starts_with("Not over") { return cx.refuse(No::Undefined, Say::raw(format!("{} began {}. {}", e.key, e.days, e.note))) }
    if s.one && matches!(e.sort, "treaty" | "state" | "age") { return cx.refuse(No::Undefined, Say::raw(format!("The table has only one date for {}, {}, and not how long it lasted", e.key, e.days))) }
    if s.one && s.from.d == 0 { return cx.refuse(No::Undefined, Say::raw(format!("The table has only {} for {}, and not how long it lasted", e.days, e.key))) }
    said(cx, e);
    note(cx, format!("{}{}", e.days, if s.from.d > 0 && s.to.d > 0 { ", with the first and the last day" } else { "" }));
    Ok(Out::Done(Expr::str(length(&s))))
}
/// From an event to a day: full years, and days if the event has its day.
pub fn since(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    let now = on(cx, &a[1])?;
    let s = e.span();
    let from = if a.get(2).and_then(Expr::as_str) == Some("end") { s.to } else { s.from };
    if from > now { return cx.refuse(No::Undefined, Say::raw(format!("{} began {}, after {}", e.key, e.ends().0, show(now)))) }
    said(cx, e);
    let ongoing = !s.one && s.to > now;
    let mut v = vec![rule("years", between(from, now)), rule("since", Expr::str(show(from)))];
    if from.d > 0 { v.push(rule("days", Expr::from(count(now) - count(from)))) }
    note(cx, format!("Up to {}{}", show(now), if s.one || ongoing { "" } else if from == s.to { ", from its end" } else { ", from its beginning" }));
    Ok(Out::Done(Expr::list(v)))
}
pub fn site(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    if e.place.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The table has no place for {}", e.key))) }
    said(cx, e);
    Ok(Out::Done(Expr::str(e.place)))
}
pub fn outcome(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    if e.result.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The table names no winner of {}: either there was none, or the result needs more than a word", e.key))) }
    said(cx, e);
    Ok(Out::Done(Expr::str(e.result.strip_prefix("won by ").unwrap_or(e.result))))
}
/// The list has no losers, and the winner alone would look like the answer.
pub fn loser(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    if let Some(w) = e.result.strip_prefix("won by ") { return cx.refuse(No::Undefined, Say::raw(format!("The table names only who won {}: {w}", e.key))) }
    if e.result.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The table does not say who lost {}", e.key))) }
    said(cx, e);
    Ok(Out::Done(Expr::str(e.result)))
}
pub fn card(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    cite(cx);
    if !e.note.is_empty() { note(cx, e.note) }
    let s = e.span();
    let mut v = vec![rule("date", Expr::str(e.days))];
    if !s.one { v.push(rule("length", Expr::str(length(&s)))) }
    for (n, t) in [("what", e.about), ("place", e.place), ("result", e.result)] {
        if !t.is_empty() { v.push(rule(n, Expr::str(t))) }
    }
    if !e.part.is_empty() { v.push(rule("part of", Expr::str(e.part.replace('|', ", ")))) }
    Ok(Out::Done(Expr::list(v)))
}
fn two(cx: &mut Cx, a: &[Expr]) -> R<[&'static Event; 2]> {
    let v = [event(cx, &a[0])?, event(cx, &a[1])?];
    if v[0].key == v[1].key { return cx.refuse(No::Input, "These are the same event") }
    cite(cx);
    for e in v { note(cx, format!("{}: {}", e.key, e.days)) }
    Ok(v)
}
/// Years from the end of the first to the beginning of the second.
pub fn apart(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = two(cx, a)?;
    v.sort_by(|a, b| place(a.span().from).total_cmp(&place(b.span().from)));
    let (s, t) = (v[0].span(), v[1].span());
    let (from, to) = (s.to, t.from);
    if place(from) >= place(to) && !(s.one && t.one) { return Ok(Out::Done(Expr::str(format!("none: {} began before {} was over", v[1].key, v[0].key)))) }
    if !s.one { note(cx, format!("Counted from the end of {}", v[0].key)) }
    let mut l = vec![rule("years", between(from, to))];
    if from.d > 0 && to.d > 0 { l.push(rule("days", Expr::from(count(to) - count(from)))) }
    Ok(Out::Done(Expr::list(l)))
}
pub fn first(cx: &mut Cx, a: &[Expr]) -> R {
    let v = two(cx, a)?;
    let (s, t) = (v[0].span(), v[1].span());
    // As far as the shorter of the two dates goes
    let cut = |w: When, o: When| (w.y, if o.m == 0 { 0 } else { w.m }, if o.d == 0 || w.d == 0 { 0 } else { w.d });
    let (p, q) = (cut(s.from, t.from), cut(t.from, s.from));
    if p == q { return cx.refuse(No::Undefined, "The dates in the table are not fine enough to tell which one was first") }
    if s.about || t.about { note(cx, "One of the dates is an estimate") }
    Ok(Out::Done(Expr::str(v[(p > q) as usize].key)))
}
pub fn anniversary(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    let now = on(cx, &a[1])?;
    let w = e.span().from;
    if w.d == 0 { return cx.refuse(No::Undefined, Say::raw(format!("The day of {} is not in the table, only {}", e.key, e.ends().0))) }
    said(cx, e);
    let y = if (w.m, w.d) >= (now.m, now.d) { now.y } else { now.y + 1 };
    let n = y - w.y - (w.y < 0) as i64;
    if n < 1 { return cx.refuse(No::Undefined, "It has not happened yet on this day") }
    Ok(Out::Done(Expr::list(vec![rule("next", Expr::str(show(When { y, ..w }))), rule("which", Expr::str(format!("{} anniversary", nth(n)))), rule("days until then", Expr::from(count(When { y, ..w }) - count(now)))])))
}

// ---------- moments and years ----------

pub fn between_years(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut p, mut q) = (moment(&a[0]), moment(&a[1]));
    if p.y == 0 || q.y == 0 { return cx.refuse(No::Input, "Two years or two days are needed") }
    let late = p > q;
    if late { std::mem::swap(&mut p, &mut q) }
    if p.y < 0 && q.y > 0 { note(cx, "There was no year 0: 1 BC was followed by the year 1") }
    let n = if p.m == 0 && q.m == 0 { Expr::from(years(p, q).1) } else { between(p, q) };
    note(cx, format!("From {} to {}{}", show(p), show(q), if late { ", the other way round than asked" } else { "" }));
    Ok(Out::Done(n))
}
pub fn ago(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, now) = (moment(&a[0]), on(cx, &a[1])?);
    if w.y == 0 { return cx.refuse(No::Input, "There was no year 0") }
    if w.y < 0 { note(cx, "There was no year 0: 1 BC was followed by the year 1") }
    if w.y == now.y && w.m == 0 { return Ok(Out::Done(Expr::from(0))) }
    if place(w) > place(now) {
        note(cx, format!("{} is still to come", show(w)));
        return Ok(Out::Done(Expr::str(format!("in {} years", if w.m == 0 { w.y - now.y } else { years(now, w).1 }))));
    }
    note(cx, format!("From {} to {}", show(w), show(now)));
    Ok(Out::Done(if w.m == 0 { Expr::from(years(w, When { m: 0, d: 0, ..now }).1) } else { between(w, now) }))
}
pub fn century(cx: &mut Cx, a: &[Expr]) -> R {
    let y = moment(&a[0]).y;
    if y == 0 { return cx.refuse(No::Input, "There was no year 0") }
    let c = (y.abs() + 99) / 100;
    let (from, to) = if y > 0 { (100 * c - 99, 100 * c) } else { (-100 * c, -100 * c + 99) };
    note(cx, format!("The {} century{} goes from {} to {}, because there was no year 0", nth(c), if y < 0 { " BC" } else { "" }, year(from), year(to)));
    Ok(Out::Done(Expr::str(format!("{} century{}", nth(c), if y < 0 { " BC" } else { "" }))))
}
pub fn century_years(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, q] = time(&a[0]);
    if p == q { return cx.refuse(No::Input, "A century or a decade is needed, such as the 19th century") }
    if q == p + 99 && p > 0 && p % 100 == 1 { note(cx, format!("{} belongs to it and {} does not, because there was no year 0. The {}s are {} to {}", q, p - 1, p - 1, p - 1, q - 1)) }
    Ok(Out::Done(Expr::str(format!("{} to {}", year(p), year(q)))))
}

// ---------- lists ----------

const MOST: usize = 20;
/// Whether an event belongs to a time: a state, an age or a war if it was there then, everything else if it began then.
fn within(e: &Event, sort: &str, [p, q]: [i64; 2]) -> bool {
    let s = e.span();
    match e.sort {
        x if sort == "all" && matches!(x, "state" | "age") => p == q && (s.from.y == p || s.to.y == p),
        "state" | "age" | "war" => s.from.y <= q && s.to.y >= p,
        _ => s.from.y <= q && s.to.y >= p && (s.from.y >= p || s.to.y <= q),
    }
}
pub fn of(cx: &mut Cx, a: &[Expr]) -> R {
    let t = time(&a[0]);
    let sort = a[1].as_str().unwrap_or("all");
    let mut v: Vec<&Event> = all().iter().filter(|e| (sort == "all" || e.sort == sort) && within(e, sort, t)).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The table of {} events has nothing of this kind for {}. That does not mean that nothing happened", all().len(), said_time(&a[0])))) }
    cite(cx);
    note(cx, if v.len() > MOST { format!("{} in the table; these {MOST} are written about in the most languages, in the order of time", v.len()) } else { format!("All that the table of {} events has, in the order of time; much more happened", all().len()) });
    if matches!(sort, "all" | "war") { note(cx, "Wars stand here as long as they lasted") }
    v.truncate(MOST);
    v.sort_by(|a, b| place(a.span().from).total_cmp(&place(b.span().from)));
    Ok(Out::Done(Expr::list(v.iter().map(|e| rule(e.key, Expr::str(e.days))).collect())))
}
fn day_list(cx: &mut Cx, m: i64, d: i64) -> R {
    let mut v: Vec<(i64, String, &Event)> = vec![];
    for e in all() {
        let s = e.span();
        if (s.from.m, s.from.d) == (m, d) { v.push((s.from.y, if s.one { String::new() } else { " begins".into() }, e)) } else if (s.to.m, s.to.d) == (m, d) { v.push((s.to.y, " ends".into(), e)) }
    }
    let day = format!("{d} {}", MONTHS[(m - 1).clamp(0, 11) as usize]);
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The table of {} events has none on {day}. That does not mean that nothing happened", all().len()))) }
    v.sort_by_key(|x| x.0);
    cite(cx);
    note(cx, format!("Events on {day} in the table of {}; days before 1582 by the Julian calendar", all().len()));
    Ok(Out::Done(Expr::list(v.iter().map(|(y, w, e)| rule(year(*y), Expr::str(format!("{}{w}", e.key)))).collect())))
}
pub fn on_day(cx: &mut Cx, a: &[Expr]) -> R {
    let w = moment(&a[0]);
    day_list(cx, w.y, w.m)
}
pub fn today(cx: &mut Cx, a: &[Expr]) -> R {
    let w = on(cx, &a[0])?;
    note(cx, format!("For {} {}", w.d, MONTHS[(w.m - 1).clamp(0, 11) as usize]));
    day_list(cx, w.m, w.d)
}
/// One day of one year: what happened then, and what was going on.
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let w = moment(&a[0]);
    let on = |e: &Event| { let s = e.span(); [s.from, s.to].iter().any(|x| x.y == w.y && x.m == w.m && (w.d == 0 || x.d == w.d)) };
    let v: Vec<&Event> = all().iter().filter(|e| on(e)).take(MOST).collect();
    let going: Vec<&str> = all().iter().filter(|e| e.sort == "war" && place(e.span().from) < place(w) && place(e.span().to) > place(w) && !on(e)).take(5).map(|e| e.key).collect();
    if !going.is_empty() { note(cx, format!("Wars at that time: {}", going.join(", "))) }
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The table of {} events has none for {}{}", all().len(), show(w), if going.is_empty() { String::new() } else { format!("; at that time there was {}", going.join(", ")) }))) }
    cite(cx);
    Ok(Out::Done(Expr::list(v.iter().map(|e| rule(e.key, Expr::str(e.days))).collect())))
}
fn inside(e: &Event) -> Vec<&'static Event> {
    let k = e.key.to_lowercase();
    let same: &[&str] = match e.key { "World War II" => &["second world war"], "World War I" => &["first world war"], _ => &[] };
    let mut v: Vec<&Event> = all().iter().filter(|x| x.key != e.key && x.part.split("; ").any(|p| { let p = p.to_lowercase(); p == k || same.contains(&&p[..]) })).collect();
    // What was a part of a part, such as a battle of a campaign
    let more: Vec<&Event> = all().iter().filter(|x| x.key != e.key && !v.iter().any(|y| y.key == x.key) && x.part.split("; ").next().is_some_and(|p| v.iter().any(|y| y.key.eq_ignore_ascii_case(p)))).collect();
    v.extend(more);
    v
}
pub fn parts(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    let sort = a[1].as_str().unwrap_or("all");
    let mut v: Vec<&Event> = inside(e).into_iter().filter(|x| sort == "all" || x.sort == sort).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The table has nothing of this kind that belongs to {}", e.key))) }
    cite(cx);
    note(cx, format!("{} in the table that belong to {}; the best known, in the order of time", v.len(), e.key));
    v.truncate(MOST);
    v.sort_by(|a, b| place(a.span().from).total_cmp(&place(b.span().from)));
    Ok(Out::Done(Expr::list(v.iter().map(|e| rule(e.key, Expr::str(if e.result.is_empty() { e.days.to_string() } else { format!("{}: {}", e.days, e.result) }))).collect())))
}
pub fn longest(cx: &mut Cx, a: &[Expr]) -> R {
    let sort = a[0].as_str().filter(|s| *s != "all").unwrap_or("war");
    let mut v: Vec<(&Event, i64)> = all().iter().filter(|e| e.sort == sort).map(|e| { let s = e.span(); (e, years(When { m: 0, d: 0, ..s.from }, When { m: 0, d: 0, ..s.to }).1) }).collect();
    v.sort_by_key(|x| -x.1);
    cite(cx);
    note(cx, format!("Of the {} in the table; the years are the last one minus the first one. What counts as one of them, with its pauses, is a matter of opinion", v.len()));
    Ok(Out::Done(Expr::list(v.iter().take(10).map(|(e, n)| rule(e.key, Expr::str(format!("{n} years, {}", e.days)))).collect())))
}

// ---------- people of the area `people` ----------

fn given(w: When) -> Expr {
    Expr::ints([w.y, w.m, w.d].into_iter().take_while(|x| *x != 0).collect())
}
pub fn age(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[1])?;
    let from = when(e.ends().0).map_or(When { y: 1, m: 0, d: 0 }, |w| w.0);
    note(cx, format!("{}: {}", e.key, e.days));
    Ok(Out::Eval(Expr::call("AgeInYear", vec![a[0].clone(), given(from)])))
}
pub fn holder(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[1])?;
    let [from, to] = [e.ends().0, e.ends().1].map(|t| given(when(t).map_or(When { y: 1, m: 0, d: 0 }, |w| w.0)));
    note(cx, format!("{}: {}", e.key, e.days));
    Ok(Out::Eval(if e.span().one { Expr::call("OfficeHolder", vec![a[0].clone(), from]) } else { Expr::call("OfficeDuring", vec![a[0].clone(), Expr::list(vec![from, to])]) }))
}

// ---------- pictures ----------

/// Bars for what lasted and dots for days, each on a line of its own. The whole time is 100 units wide and a line 6.5 high,
/// so the picture grows with the number of lines.
fn line(v: &[(String, f64, f64, String)], what: &str) -> R {
    let (from, to) = v.iter().fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(x.1), h.max(x.2)));
    let w = (to - from).max(0.5);
    let x = |t: f64| 100.0 * (t - from) / w;
    let step = [1.0 / 12.0, 0.25, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0].into_iter().find(|s| w / s <= 7.0).unwrap_or(1000.0);
    let high = 6.5 * v.len() as f64;
    let mut p = Picture::new([-33.0, 133.0], [-7.0, high + 1.0]);
    let mut t = (from / step).ceil() * step;
    while t <= to + 1e-9 {
        let y = (t + 1e-6).floor();
        let name = if step >= 1.0 { year(if y <= 0.0 { y as i64 - 1 } else { y as i64 }) } else { format!("{} {}", &MONTHS[((t - y) * 12.0).round() as usize % 12][..3], y as i64) };
        p = p.line([[x(t), 0.0], [x(t), high]], "faint", 1.0).text([x(t), -4.0], name, "dim", 0);
        t += step;
    }
    for (k, (n, a, b, d)) in v.iter().enumerate() {
        let (a, b, y) = (x(*a), x(*b), high - 3.25 - 6.5 * k as f64);
        p = if b - a > 2.0 { p.area([[a, y - 1.9], [b, y - 1.9], [b, y + 1.9], [a, y + 1.9]], ["series1", "series2"][k % 2]) } else { p.disc([(a + b) / 2.0, y], 1.3, "series3") }.mark(&format!("e{k}"), Say::raw(format!("{n}: {d}")), None);
        // The name stands on the side that has more room, in the bar if it fills the picture, and is cut where it would leave it
        let short: String = if n.chars().count() > 32 { n.chars().take(30).chain(['\u{2026}']).collect() } else { n.clone() };
        let y = y - 1.2;
        p = if b - a > 60.0 { p.text([(a + b) / 2.0, y], short, "ink", 0) } else if 100.0 - b >= a { p.text([b + 2.0, y], short, "ink", 1) } else { p.text([a - 2.0, y], short, "ink", -1) };
    }
    Ok(Out::Done(p.say(Say::raw(format!("{what}: {}", v.iter().map(|x| format!("{} {}", x.0, x.3)).collect::<Vec<_>>().join(", ")))).done()))
}
pub fn time_line(cx: &mut Cx, a: &[Expr]) -> R {
    let t = time(&a[0]);
    let sort = a[1].as_str().unwrap_or("all");
    let mut v: Vec<&Event> = all().iter().filter(|e| (e.sort == sort || sort == "all" && e.sort != "state" && e.sort != "age") && { let s = e.span(); s.from.y >= t[0] && s.to.y <= t[1] }).take(16).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The table has nothing of this kind for {}", said_time(&a[0])))) }
    v.sort_by(|a, b| place(a.span().from).total_cmp(&place(b.span().from)));
    cite(cx);
    note(cx, "The events of the table that are written about in the most languages; bars for what lasted, dots for days");
    draw(&v, &format!("Time line of {}", said_time(&a[0])))
}
fn draw(v: &[&Event], what: &str) -> R {
    let v: Vec<_> = v.iter().map(|e| { let s = e.span(); (e.key.to_string(), place(s.from), place(s.to), e.days.to_string()) }).collect();
    line(&v, what)
}
pub fn event_line(cx: &mut Cx, a: &[Expr]) -> R {
    let e = event(cx, &a[0])?;
    let mut v = inside(e);
    v.truncate(15);
    v.push(e);
    v.sort_by(|a, b| place(a.span().from).total_cmp(&place(b.span().from)));
    cite(cx);
    draw(&v, &format!("Time line: {}", e.key))
}
/// The holders of an office one after the other, as the area people lists them.
pub fn rulers(cx: &mut Cx, a: &[Expr]) -> R {
    let l = cx.value(&Expr::call("OfficeHolders", vec![a[0].clone()]))?;
    let mut v = vec![];
    for r in l.args() {
        let Some([n, d]) = r.args_of("Rule") else { continue };
        let (Some(n), Some(d)) = (n.as_str(), d.as_str()) else { continue };
        let d = d.split(',').next().unwrap_or(d);
        // Whoever is in office on the day of the table has no end yet
        if let Some(f) = d.strip_prefix("since ").and_then(when) {
            v.push((n.to_string(), place(f.0), 2026.98, format!("since {}", year(f.0.y))));
            continue;
        }
        let Some((f, t)) = d.split_once(" to ") else { continue };
        let (Some(f), Some(t)) = (when(f), when(t)) else { continue };
        v.push((n.to_string(), place(f.0), place(t.0), format!("{} to {}", year(f.0.y), year(t.0.y))));
    }
    if v.is_empty() { return cx.refuse(No::Unsupported, "The dates of this office cannot be drawn") }
    if v.len() > 50 { note(cx, format!("The first 50 of {}; the list has all of them", v.len())) }
    v.truncate(50);
    cite(cx);
    line(&v, &format!("Time line: {}", a[0].as_str().unwrap_or("")))
}
